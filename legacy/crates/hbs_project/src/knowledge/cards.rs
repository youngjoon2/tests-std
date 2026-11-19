//! On-demand cards, serialized with installation knowledge loading.
use super::{KnowledgeState, KnowledgeSupply, LoadedKnowledge};
use gpui::{AppContext, Context};
use hbs_catalog::Lookup;
use hbs_hilbench::{KbId, Query, Reply};
use std::{future::Future, pin::Pin, sync::Arc, time::SystemTime};

// The view can name these types without depending on an IO crate.
pub use hbs_hilbench::{
    Continuation, Error as CardQueryError, ErrorKind as CardQueryErrorKind, KbGet as CardReply,
};

/// ST-3: eight completed results per loaded Arc, including failures, in LRU order.
/// The single active query is separate and cannot be evicted. Each CLI reply has
/// the RPC 8 MiB capture bound; the cache retains no stdout copy on success.
/// A reload retires the cache; clients retaining snapshots own their lifetime.
pub const CARD_CACHE_LIMIT: usize = 8;

#[derive(Clone, Debug)]
pub struct CardQuery(KbId);
impl CardQuery {
    /// HC-162 is explicitly opted into here, never assembled in the model.
    pub fn for_command(name: &str) -> Self {
        Self(KbId::for_command(name))
    }

    pub fn requested_id(&self) -> &str {
        self.0.as_str()
    }

    pub(super) fn query(&self) -> Query {
        Query::KbGet { id: self.0.clone() }
    }

    /// Byte-only adapter for view fixtures without an IO-crate dependency.
    pub fn decode(
        &self,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        exit_code: Option<i64>,
    ) -> Result<CardReply, CardFailure> {
        self.finish(Ok(hbs_rpc::Output {
            stdout,
            stderr,
            exit: hbs_rpc::Exit { code: exit_code },
        }))
    }

    /// Process-free injection adapter; all wire interpretation stays in contact 7.
    pub fn finish(
        &self,
        output: Result<hbs_rpc::Output, hbs_rpc::RunError>,
    ) -> Result<CardReply, CardFailure> {
        self.finish_reply(self.query().finish(output))
    }

    pub(super) fn finish_reply(
        &self,
        reply: Result<Reply, hbs_hilbench::Error>,
    ) -> Result<CardReply, CardFailure> {
        match reply.map_err(CardFailure::from)? {
            Reply::KbGet(card) => Ok(card),
            _ => Err(CardFailure::UnexpectedReply),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardFailure {
    /// Original contact 7 kind, contracts and byte observations, without rewriting.
    Query(Arc<CardQueryError>),
    /// An injected backend has not implemented the additive card method.
    BackendUnsupported,
    UnexpectedReply,
}
impl From<hbs_hilbench::Error> for CardFailure {
    fn from(error: hbs_hilbench::Error) -> Self {
        Self::Query(Arc::new(error))
    }
}
pub type CardFuture = Pin<Box<dyn Future<Output = Result<CardReply, CardFailure>> + Send>>;

#[derive(Clone, Debug)]
pub struct CardSelection {
    pub knowledge: Arc<LoadedKnowledge>,
    pub input: Arc<str>,
}

#[derive(Clone, Debug)]
pub struct CardRequest {
    pub knowledge: Arc<LoadedKnowledge>,
    /// Original catalog name, never the alias or case-folded spelling.
    pub command: Arc<str>,
    // Only meaningful within this immutable knowledge Arc. Avoid comparing
    // arbitrarily long catalog strings on the foreground for cache/flight keys.
    command_index: usize,
}
impl CardRequest {
    fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.knowledge, &other.knowledge) && self.command_index == other.command_index
    }
}

#[derive(Debug)]
pub struct CardResult {
    pub request: CardRequest,
    /// Kept separately from outcome.card.id, even when they differ or id is absent.
    pub requested_id: String,
    pub outcome: Result<CardReply, CardFailure>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardState {
    Absent,
    /// Includes catalog resolution and waiting behind the active query.
    Querying,
    Received,
    Failed,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardUnavailable {
    NoKnowledge,
    KnowledgeReloading,
    KnowledgeChanged,
    Missing,
    Ambiguous,
}
impl CardUnavailable {
    pub fn description(self) -> &'static str {
        match self {
            Self::NoKnowledge => "사용 불가: 불러온 지식 없음",
            Self::KnowledgeReloading => "사용 불가: 지식을 다시 불러오는 중",
            Self::KnowledgeChanged => "사용 불가: 요청한 지식이 바뀌어 대기 요청을 폐기함",
            Self::Missing => "사용 불가: catalog에서 일치하는 명령 없음",
            Self::Ambiguous => "사용 불가: catalog에서 여러 명령이 일치함",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CardSnapshot {
    pub state: CardState,
    pub selection: Option<CardSelection>,
    pub result: Option<Arc<CardResult>>,
    pub unavailable: Option<CardUnavailable>,
    /// The selection/result belongs to a retired or reloading knowledge Arc.
    /// A stale received result must never be displayed as current knowledge.
    pub stale: bool,
    pub flight: Option<CardRequest>,
    pub started_at: Option<SystemTime>,
    pub queued: Option<CardRequest>,
}
impl Default for CardSnapshot {
    fn default() -> Self {
        Self {
            state: CardState::Absent,
            selection: None,
            result: None,
            unavailable: None,
            stale: false,
            flight: None,
            started_at: None,
            queued: None,
        }
    }
}

#[derive(Default)]
pub(super) struct Cards {
    pub snapshot: CardSnapshot,
    selection_generation: Arc<()>,
    desired: Option<CardRequest>,
    // Oldest use first. Completion and explicit selection both count as use.
    cache: Vec<Arc<CardResult>>,
}

impl KnowledgeSupply {
    pub fn card_snapshot(&self) -> &CardSnapshot {
        &self.cards.snapshot
    }

    /// Call only for an explicit UI selection. Resolves against the loaded Arc
    /// off the foreground. Cached failures need retry_card; an evicted name is
    /// a new lookup. Observation alone never issues a query.
    pub fn request_card(&mut self, input: impl Into<Arc<str>>, cx: &mut Context<Self>) {
        self.reconcile(cx);
        let input = input.into();
        let Some(knowledge) = self.snapshot.loaded.clone() else {
            self.card_unavailable(CardUnavailable::NoKnowledge, cx);
            return;
        };
        if self.snapshot.state != KnowledgeState::Loaded {
            self.card_unavailable(CardUnavailable::KnowledgeReloading, cx);
            return;
        }
        self.replace_card_selection(cx);
        self.cards.snapshot.state = CardState::Querying;
        self.cards.snapshot.selection = Some(CardSelection {
            knowledge: knowledge.clone(),
            input: input.clone(),
        });
        let generation = self.cards.selection_generation.clone();
        let task = cx.background_spawn(async move {
            let (command, command_index) = match knowledge.catalog.lookup(&input) {
                Lookup::Missing => return Err(CardUnavailable::Missing),
                Lookup::Ambiguous(_) => return Err(CardUnavailable::Ambiguous),
                Lookup::Unique(found) => {
                    (Arc::from(found.command.name.as_str()), found.command_index)
                }
            };
            Ok(CardRequest {
                knowledge,
                command,
                command_index,
            })
        });
        cx.spawn(async move |entity, cx| {
            let mut resolved = Some(task.await);
            let _ = entity.update(cx, |this, cx| {
                this.reconcile(cx);
                if Arc::ptr_eq(&generation, &this.cards.selection_generation)
                    && let Some(resolved) = resolved.take()
                {
                    match resolved {
                        Err(reason) => {
                            this.cards.snapshot.state = CardState::Unavailable;
                            this.cards.snapshot.unavailable = Some(reason);
                        }
                        Ok(request) => {
                            this.cards.desired = Some(request.clone());
                            if let Some(index) = this
                                .cards
                                .cache
                                .iter()
                                .position(|result| result.request.same(&request))
                            {
                                let result = this.cards.cache.remove(index);
                                this.cards.cache.push(result.clone());
                                this.publish_card(result);
                            } else if !this
                                .cards
                                .snapshot
                                .flight
                                .as_ref()
                                .is_some_and(|flight| flight.same(&request))
                            {
                                this.cards.snapshot.queued = Some(request);
                                this.start_card(cx);
                            }
                        }
                    }
                    cx.notify();
                }
            });
            cx.background_executor()
                .spawn(async move { drop(resolved) })
                .detach();
        })
        .detach();
        cx.notify();
    }

    /// Explicitly retry the current, non-stale failed card. Returns whether the
    /// request was accepted. A queued retry obeys the same latest-selection rule
    /// as a new card; its cached failure is kept until the query actually starts.
    /// Success, absence, stale results and already pending requests return false.
    pub fn retry_card(&mut self, cx: &mut Context<Self>) -> bool {
        self.reconcile(cx);
        if self.cards.snapshot.state != CardState::Failed
            || self.cards.snapshot.stale
            || self.snapshot.state != KnowledgeState::Loaded
        {
            return false;
        }
        let Some(result) = &self.cards.snapshot.result else {
            return false;
        };
        let request = result.request.clone();
        let selection = self.cards.snapshot.selection.clone();
        self.replace_card_selection(cx);
        self.cards.snapshot.selection = selection;
        self.cards.snapshot.state = CardState::Querying;
        self.cards.desired = Some(request.clone());
        self.cards.snapshot.queued = Some(request);
        self.start_card(cx);
        cx.notify();
        true
    }

    fn replace_card_selection(&mut self, cx: &mut Context<Self>) {
        self.cards.selection_generation = Arc::new(());
        let previous = (
            self.cards.snapshot.selection.take(),
            self.cards.snapshot.result.take(),
            self.cards.snapshot.queued.take(),
            self.cards.desired.take(),
        );
        cx.background_spawn(async move { drop(previous) }).detach();
        self.cards.snapshot.unavailable = None;
        self.cards.snapshot.stale = false;
    }

    fn card_unavailable(&mut self, reason: CardUnavailable, cx: &mut Context<Self>) {
        self.replace_card_selection(cx);
        self.cards.snapshot.state = CardState::Unavailable;
        self.cards.snapshot.unavailable = Some(reason);
        cx.notify();
    }

    pub(super) fn invalidate_cards(&mut self, cx: &mut Context<Self>) {
        self.cards.selection_generation = Arc::new(());
        self.cards.snapshot.stale = self.cards.snapshot.selection.is_some();
        if self.cards.snapshot.state == CardState::Querying
            && !self.cards.desired.as_ref().is_some_and(|desired| {
                self.cards
                    .snapshot
                    .flight
                    .as_ref()
                    .is_some_and(|flight| flight.same(desired))
            })
        {
            self.cards.snapshot.state = CardState::Unavailable;
            self.cards.snapshot.unavailable = Some(CardUnavailable::KnowledgeChanged);
        }
        let retired = (
            std::mem::take(&mut self.cards.cache),
            self.cards.snapshot.queued.take(),
        );
        cx.background_spawn(async move { drop(retired) }).detach();
        // Keep the last selection/result visibly stale, and let any issued
        // cooperative query finish. No pending name is rebound to new knowledge.
    }

    fn publish_card(&mut self, result: Arc<CardResult>) {
        self.cards.snapshot.unavailable = None;
        self.cards.snapshot.state = if result.outcome.is_ok() {
            CardState::Received
        } else {
            CardState::Failed
        };
        self.cards.snapshot.result = Some(result);
    }

    pub(super) fn start_card(&mut self, cx: &mut Context<Self>) {
        if self.pending || self.snapshot.flight.is_some() || self.cards.snapshot.flight.is_some() {
            return;
        }
        let Some(request) = self.cards.snapshot.queued.take() else {
            return;
        };
        // Remove a retried failure only when its query is issued: superseding a
        // queued retry must not turn an ordinary selection into a retry later.
        // Otherwise reserve room by evicting the least recently used completion.
        let retired = if let Some(index) = self
            .cards
            .cache
            .iter()
            .position(|result| result.request.same(&request))
        {
            Some(self.cards.cache.remove(index))
        } else if self.cards.cache.len() >= CARD_CACHE_LIMIT {
            Some(self.cards.cache.remove(0))
        } else {
            None
        };
        cx.background_spawn(async move { drop(retired) }).detach();
        self.cards.snapshot.flight = Some(request.clone());
        self.cards.snapshot.started_at = Some(SystemTime::now());
        let backend = self.backend.clone();
        let task = cx.background_spawn(async move {
            let query = CardQuery::for_command(&request.command);
            let requested_id = query.requested_id().to_owned();
            let outcome = backend.card(request.knowledge.source.clone(), query).await;
            Arc::new(CardResult {
                request,
                requested_id,
                outcome,
            })
        });
        cx.spawn(async move |entity, cx| {
            let result = task.await;
            let _ = entity.update(cx, |this, cx| {
                this.reconcile(cx);
                this.cards.snapshot.flight = None;
                this.cards.snapshot.started_at = None;
                if this
                    .cards
                    .desired
                    .as_ref()
                    .is_some_and(|desired| desired.same(&result.request))
                {
                    this.publish_card(result.clone());
                }
                if !this.cards.snapshot.stale
                    && this
                        .snapshot
                        .loaded
                        .as_ref()
                        .is_some_and(|loaded| Arc::ptr_eq(loaded, &result.request.knowledge))
                    && this.snapshot.state == KnowledgeState::Loaded
                {
                    this.cards.cache.push(result.clone());
                }
                // The supply's whole three-query batch has priority, without
                // inserting a card between its capabilities/catalog/status calls.
                this.start(cx);
                this.start_card(cx);
                cx.notify();
            });
            cx.background_executor()
                .spawn(async move { drop(result) })
                .detach();
        })
        .detach();
    }
}

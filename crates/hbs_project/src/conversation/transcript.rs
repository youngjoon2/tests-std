//! Incremental background preparation; published values contain no JSON work.
use super::*;
use acp::{DisplayContent, DisplayEvent};
use std::collections::VecDeque;

// ST-3: 256 visible entries and 2 MiB of retained payload per turn (also idle).
// Eight completed turns share the existing report lifetime. Small text pages
// bound copy-on-write work even if a view retains every published snapshot.
pub const DISPLAY_ITEM_LIMIT: usize = 256;
pub const DISPLAY_BYTE_LIMIT: usize = 2 * 1024 * 1024;
pub const TEXT_PAGE_BYTES: usize = 4096;
pub const CARD_PERMISSION_LIMIT: usize = 8;

#[derive(Clone, Debug, Default)]
pub struct ConversationDisplay {
    pub outside_turn: Arc<Transcript>,
    pub turns: BTreeMap<TurnId, Arc<Transcript>>,
    /// Latest usage report, including malformed reports; None is not zero.
    pub usage: Option<Arc<DisplayEvent>>,
}
#[derive(Clone, Debug, Default)]
pub struct Transcript {
    pub items: VecDeque<Arc<TranscriptItem>>,
    pub retained_bytes: usize,
    next_id: u64,
    last_chunk: Option<u64>,
    trimmed: Truncation,
}
#[derive(Clone, Debug)]
pub struct TranscriptItem {
    pub id: u64,
    pub content: TranscriptContent,
}
#[derive(Clone, Debug)]
pub enum TranscriptContent {
    Truncated(Truncation),
    User {
        text: TextPages,
        attachments: Arc<Vec<AttachmentInfo>>,
    },
    Text {
        speaker: acp::Speaker,
        message_id: Option<String>,
        text: TextPages,
        source: Arc<DisplayEvent>,
    },
    Content {
        speaker: acp::Speaker,
        message_id: Option<String>,
        block: Arc<acp::ContentBlock>,
        source: Arc<DisplayEvent>,
    },
    Tool(Arc<ToolCard>),
    Plan {
        entries: Arc<Vec<acp::PlanEntry>>,
        source: Arc<DisplayEvent>,
    },
    Notice {
        notice: Arc<acp::Notice>,
        source: Arc<DisplayEvent>,
    },
    Raw(Arc<DisplayEvent>),
    Result(Arc<TurnDisplayResult>),
}
/// Always rendered as "앞부분 잘림"; byte counts include retained raw sources.
#[derive(Clone, Debug, Default)]
pub struct Truncation {
    pub items: u64,
    pub bytes: u64,
    pub permissions: u64,
}
#[derive(Clone, Debug, Default)]
pub struct TextPages {
    pub pages: VecDeque<Arc<str>>,
    pub bytes: usize,
}
impl TextPages {
    fn append(&mut self, mut text: &str) {
        if let Some(last) = self.pages.back_mut() {
            let size = boundary(text, TEXT_PAGE_BYTES.saturating_sub(last.len()));
            if size > 0 {
                let mut tail = String::with_capacity(last.len() + size);
                tail.push_str(last);
                tail.push_str(&text[..size]);
                *last = tail.into();
                self.bytes += size;
                text = &text[size..];
            }
        }
        while !text.is_empty() {
            let size = boundary(text, TEXT_PAGE_BYTES);
            self.pages.push_back(Arc::from(&text[..size]));
            self.bytes += size;
            text = &text[size..];
        }
    }
    fn trim_front(&mut self, mut count: usize) -> usize {
        let before = self.bytes;
        while count > 0 {
            let Some(front) = self.pages.pop_front() else {
                break;
            };
            let mut cut = count.min(front.len());
            while !front.is_char_boundary(cut) {
                cut += 1;
            }
            self.bytes -= cut;
            count = count.saturating_sub(cut);
            if cut < front.len() {
                self.pages.push_front(Arc::from(&front[cut..]));
            }
        }
        before - self.bytes
    }
}
fn boundary(text: &str, size: usize) -> usize {
    let mut size = size.min(text.len());
    while !text.is_char_boundary(size) {
        size -= 1;
    }
    size
}
#[derive(Clone, Debug)]
pub struct Reported<T> {
    pub value: Arc<T>,
    pub source: Arc<DisplayEvent>,
}
#[derive(Clone, Debug)]
pub struct ToolCard {
    pub id: String,
    pub title: Option<Reported<String>>,
    pub kind: Option<Reported<acp::ToolKind>>,
    pub status: Option<Reported<acp::ToolStatus>>,
    pub content: Option<Reported<Vec<acp::ToolContent>>>,
    pub locations: Option<Reported<Vec<acp::ToolLocation>>>,
    pub permissions: VecDeque<Arc<PermissionDisplay>>,
}
#[derive(Clone, Debug)]
pub struct PermissionDisplay {
    pub permission: Arc<acp::Permission>,
    pub resolution: acp::Resolution,
    pub decision: Option<Arc<DecisionReceipt>>,
    pub cancellation: Option<acp::PermissionReply>,
}
#[derive(Clone, Debug)]
pub struct TurnDisplayResult {
    /// Retains preparation failures and absent prompt/collection, too.
    pub report: Option<Result<Arc<agent::TurnReport>, TurnFailure>>,
    pub cancellation: Option<CancelState>,
    pub cancellation_confirmed: bool,
    pub closed: bool,
}
impl ToolCard {
    fn new(id: String) -> Self {
        Self {
            id,
            title: None,
            kind: None,
            status: None,
            content: None,
            locations: None,
            permissions: VecDeque::new(),
        }
    }
    fn patch(&mut self, call: &acp::ToolCall, source: &Arc<DisplayEvent>) {
        fn set<T: Clone>(
            to: &mut Option<Reported<T>>,
            value: &Option<T>,
            source: &Arc<DisplayEvent>,
        ) {
            if let Some(value) = value {
                *to = Some(Reported {
                    value: Arc::new(value.clone()),
                    source: source.clone(),
                });
            }
        }
        set(&mut self.title, &call.title, source);
        set(&mut self.kind, &call.kind, source);
        set(&mut self.status, &call.status, source);
        set(&mut self.content, &call.content, source);
        set(&mut self.locations, &call.locations, source);
    }
}
impl ConversationDisplay {
    pub(super) fn transcript(&mut self, id: Option<TurnId>) -> &mut Transcript {
        Arc::make_mut(match id {
            Some(id) => self.turns.entry(id).or_default(),
            None => &mut self.outside_turn,
        })
    }
    pub(super) fn retain(
        &mut self,
        turns: &VecDeque<CompletedTurn>,
        active: Option<TurnId>,
        closed: Option<TurnId>,
    ) {
        self.turns.retain(|id, _| {
            Some(*id) == active || Some(*id) == closed || turns.iter().any(|t| t.id == *id)
        });
    }
}
impl Transcript {
    fn push(&mut self, content: TranscriptContent) -> u64 {
        self.next_id = self.next_id.saturating_add(1);
        let id = self.next_id;
        self.retained_bytes += weight(&content);
        self.items
            .push_back(Arc::new(TranscriptItem { id, content }));
        id
    }
    fn replace(&mut self, index: usize, content: TranscriptContent) {
        self.retained_bytes -= weight(&self.items[index].content);
        self.retained_bytes += weight(&content);
        let id = self.items[index].id;
        self.items[index] = Arc::new(TranscriptItem { id, content });
    }
    pub(super) fn user(&mut self, request: &BackendTurn) {
        let mut text = TextPages::default();
        text.append(&request.message);
        self.push(TranscriptContent::User {
            text,
            attachments: Arc::new(request.attachment_info.clone()),
        });
        self.enforce();
    }
    pub(super) fn event(&mut self, event: Arc<DisplayEvent>) {
        let previous = self.last_chunk.take();
        match &event.content {
            DisplayContent::Chunk(chunk) => match &chunk.content {
                acp::ContentBlock::Text(addition) => {
                    let index = self
                        .items
                        .back()
                        .filter(|i| Some(i.id) == previous)
                        .and_then(|item| match &item.content {
                            TranscriptContent::Text {
                                speaker,
                                message_id,
                                ..
                            } if *speaker == chunk.speaker && *message_id == chunk.message_id => {
                                Some(self.items.len() - 1)
                            }
                            _ => None,
                        });
                    let mut text = index
                        .and_then(|i| match &self.items[i].content {
                            TranscriptContent::Text { text, .. } => Some(text.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    text.append(addition);
                    let content = TranscriptContent::Text {
                        speaker: chunk.speaker,
                        message_id: chunk.message_id.clone(),
                        text,
                        source: event.clone(),
                    };
                    self.last_chunk = Some(match index {
                        Some(i) => {
                            self.replace(i, content);
                            self.items[i].id
                        }
                        None => self.push(content),
                    });
                }
                other => {
                    self.push(TranscriptContent::Content {
                        speaker: chunk.speaker,
                        message_id: chunk.message_id.clone(),
                        block: Arc::new(other.clone()),
                        source: event.clone(),
                    });
                }
            },
            DisplayContent::ToolCall(call) => {
                self.tool(&call.id, |card| card.patch(call, &event));
            }
            DisplayContent::Plan(entries) => {
                let content = TranscriptContent::Plan {
                    entries: Arc::new(entries.clone()),
                    source: event.clone(),
                };
                if let Some(i) = self
                    .items
                    .iter()
                    .position(|i| matches!(i.content, TranscriptContent::Plan { .. }))
                {
                    self.replace(i, content);
                } else {
                    self.push(content);
                }
            }
            DisplayContent::Notice(notice) => {
                self.push(TranscriptContent::Notice {
                    notice: Arc::new(notice.clone()),
                    source: event.clone(),
                });
            }
            DisplayContent::Usage(_) => {} // session-wide readout, not conversation text
            DisplayContent::Event => {
                if let acp::Event::Permission {
                    permission,
                    resolution,
                } = event.event.as_ref()
                {
                    let mut removed = 0;
                    self.tool(&permission.tool_call_id, |card| {
                        if card.permissions.len() == CARD_PERMISSION_LIMIT
                            && let Some(old) = card.permissions.pop_front()
                        {
                            removed = old.permission.request.raw().len();
                        }
                        card.permissions.push_back(Arc::new(PermissionDisplay {
                            permission: Arc::new(permission.clone()),
                            resolution: resolution.clone(),
                            decision: None,
                            cancellation: None,
                        }));
                    });
                    if removed > 0 {
                        self.trimmed.permissions += 1;
                        self.trimmed.bytes += removed as u64;
                    }
                    if let acp::Resolution::NoRejectOption { cancellation, .. } = resolution {
                        self.cancellation(cancellation);
                    }
                } else {
                    self.push(TranscriptContent::Raw(event.clone()));
                }
            }
            _ => {
                self.push(TranscriptContent::Raw(event.clone()));
            }
        }
        self.enforce();
    }
    fn tool(&mut self, id: &str, patch: impl FnOnce(&mut ToolCard)) {
        let index = self
            .items
            .iter()
            .position(|i| matches!(&i.content, TranscriptContent::Tool(c) if c.id == id));
        let mut card = index
            .and_then(|i| match &self.items[i].content {
                TranscriptContent::Tool(c) => Some((**c).clone()),
                _ => None,
            })
            .unwrap_or_else(|| ToolCard::new(id.into()));
        patch(&mut card);
        let content = TranscriptContent::Tool(Arc::new(card));
        if let Some(i) = index {
            self.replace(i, content);
        } else {
            self.push(content);
        }
    }
    pub(super) fn receipt(&mut self, receipt: Arc<DecisionReceipt>) {
        self.permission_change(|p| {
            if p.permission.token == receipt.token {
                p.decision = Some(receipt.clone());
            }
        });
    }
    pub(super) fn cancellation(&mut self, cancellation: &acp::Cancellation) {
        self.permission_change(|p| {
            if let Some(reply) = cancellation
                .permissions
                .iter()
                .find(|r| r.token == p.permission.token)
            {
                p.cancellation = Some(reply.clone());
            }
        });
    }
    fn permission_change(&mut self, change: impl Fn(&mut PermissionDisplay)) {
        for item in &mut self.items {
            if let TranscriptContent::Tool(card) = &mut Arc::make_mut(item).content {
                for permission in &mut Arc::make_mut(card).permissions {
                    change(Arc::make_mut(permission));
                }
            }
        }
    }
    pub(super) fn result(&mut self, result: TurnDisplayResult) {
        let content = TranscriptContent::Result(Arc::new(result));
        if let Some(i) = self
            .items
            .iter()
            .position(|i| matches!(i.content, TranscriptContent::Result(_)))
        {
            self.replace(i, content);
        } else {
            self.push(content);
        }
        self.last_chunk = None;
        self.enforce();
    }
    fn enforce(&mut self) {
        if self
            .items
            .front()
            .is_some_and(|i| matches!(i.content, TranscriptContent::Truncated(_)))
        {
            self.items.pop_front();
        }
        while self.items.len() > DISPLAY_ITEM_LIMIT || self.retained_bytes > DISPLAY_BYTE_LIMIT {
            let excess = self.retained_bytes.saturating_sub(DISPLAY_BYTE_LIMIT);
            let within_item_limit = self.items.len() <= DISPLAY_ITEM_LIMIT;
            let Some(front) = self.items.front_mut() else {
                break;
            };
            if within_item_limit && excess > 0 {
                let text = match &mut Arc::make_mut(front).content {
                    TranscriptContent::User { text, .. } | TranscriptContent::Text { text, .. } => {
                        Some(text)
                    }
                    _ => None,
                };
                if let Some(text) = text
                    && text.bytes > excess
                {
                    let cut = text.trim_front(excess);
                    self.retained_bytes -= cut;
                    self.trimmed.bytes += cut as u64;
                    continue;
                }
            }
            if let Some(old) = self.items.pop_front() {
                let bytes = weight(&old.content);
                self.retained_bytes -= bytes;
                self.trimmed.items += 1;
                self.trimmed.bytes += bytes as u64;
            }
        }
        if self.trimmed.items > 0 || self.trimmed.bytes > 0 || self.trimmed.permissions > 0 {
            self.items.push_front(Arc::new(TranscriptItem {
                id: 0,
                content: TranscriptContent::Truncated(self.trimmed.clone()),
            }));
        }
    }
}
fn source_bytes(source: &DisplayEvent) -> usize {
    match source.event.as_ref() {
        acp::Event::Update { message, .. }
        | acp::Event::ForeignSession { message, .. }
        | acp::Event::InvalidMessage { message, .. }
        | acp::Event::PolicyError { message, .. } => message.raw().len(),
        acp::Event::Permission { permission, .. } => permission.request.raw().len(),
        acp::Event::UnknownNotification(m)
        | acp::Event::InactiveMessage(m)
        | acp::Event::DuplicateRequest(m)
        | acp::Event::RequestLimit(m) => m.raw().len(),
        acp::Event::UnsupportedRequest { request, .. }
        | acp::Event::InactivePermission { request, .. } => request.raw().len(),
        acp::Event::Transport(rpc::Event::Message(m)) => m.raw().len(),
        _ => rpc::MAX_LINE_BYTES, // conservative accounting for transport evidence
    }
}
fn field_bytes<T>(field: &Option<Reported<T>>) -> usize {
    field.as_ref().map_or(0, |v| source_bytes(&v.source))
}
fn weight(content: &TranscriptContent) -> usize {
    match content {
        TranscriptContent::User { text, attachments } => {
            text.bytes
                + attachments
                    .iter()
                    .map(|a| {
                        a.name.len()
                            + match &a.scope {
                                PromptScope::WholeDocument => 0,
                                PromptScope::Selected(s) => {
                                    s.len() * std::mem::size_of::<ScopeItem>()
                                }
                            }
                    })
                    .sum::<usize>()
        }
        TranscriptContent::Text {
            text,
            message_id,
            source,
            ..
        } => text.bytes + message_id.as_ref().map_or(0, String::len) + source_bytes(source),
        TranscriptContent::Tool(card) => {
            card.id.len()
                + field_bytes(&card.title)
                + field_bytes(&card.kind)
                + field_bytes(&card.status)
                + field_bytes(&card.content)
                + field_bytes(&card.locations)
                + card
                    .permissions
                    .iter()
                    .map(|p| p.permission.request.raw().len())
                    .sum::<usize>()
        }
        TranscriptContent::Content { source, .. }
        | TranscriptContent::Plan { source, .. }
        | TranscriptContent::Notice { source, .. }
        | TranscriptContent::Raw(source) => source_bytes(source),
        TranscriptContent::Truncated(_) | TranscriptContent::Result(_) => 0, // result shares the existing report/control lifetime and bounds
    }
}

#[cfg(test)]
mod tests {
    // Fixture assertions intentionally fail on invalid setup.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn automatic_cancellation_updates_every_affected_permission_card() {
        let (updates, _changes) = Updates::channel();
        updates.begin(TurnId(1));
        let mut decoder = acp::ReplayDecoder::new("fake".into());
        let mut replies = Vec::new();
        for id in [1, 2] {
            let json = format!(
                r#"{{"jsonrpc":"2.0","id":{id},"method":"session/request_permission","params":{{"sessionId":"fake","toolCall":{{"toolCallId":"tool-{id}"}},"options":[]}}}}"#
            );
            let event = decoder.event(&json).unwrap();
            let acp::Event::Permission { permission, .. } = event else {
                panic!()
            };
            replies.push(acp::PermissionReply {
                token: permission.token,
                outcome: acp::PermissionOutcome::Cancelled,
                written: Ok(()),
            });
            let resolution = if id == 1 {
                acp::Resolution::AwaitingDecision
            } else {
                acp::Resolution::NoRejectOption {
                    reason: None,
                    cancellation: acp::Cancellation {
                        notification: Ok(()),
                        permissions: replies.clone(),
                    },
                }
            };
            updates.event(acp::Event::Permission {
                permission,
                resolution,
            });
        }
        let s = updates.snapshot();
        assert!(s.active.as_ref().unwrap().cancellation.requested());
        let t = &s.display.turns[&TurnId(1)];
        let cards: Vec<_> = t
            .items
            .iter()
            .filter_map(|i| match &i.content {
                TranscriptContent::Tool(c) => Some(c),
                _ => None,
            })
            .collect();
        assert_eq!(cards.len(), 2);
        for card in cards {
            assert!(
                matches!(&card.permissions[0].cancellation, Some(reply) if reply.outcome == acp::PermissionOutcome::Cancelled && reply.written.is_ok())
            );
        }
    }

    #[test]
    fn appending_shares_full_pages_and_unicode_trimming_preserves_valid_suffix() {
        let mut pages = TextPages::default();
        pages.append(&"x".repeat(TEXT_PAGE_BYTES));
        let old = pages.clone();
        pages.append("가나다");
        assert!(Arc::ptr_eq(&old.pages[0], &pages.pages[0]));
        assert_eq!(old.bytes, TEXT_PAGE_BYTES);
        assert_eq!(pages.trim_front(TEXT_PAGE_BYTES + 1), TEXT_PAGE_BYTES + 3);
        assert_eq!(pages.pages[0].as_ref(), "나다");
    }

    #[test]
    fn local_turn_failure_and_late_receipt_remain_on_the_completed_record() {
        let (updates, _changes) = Updates::channel();
        updates.begin(TurnId(1));
        let mut decoder = acp::ReplayDecoder::new("fake".into());
        let event=decoder.event(r#"{"jsonrpc":"2.0","id":1,"method":"session/request_permission","params":{"sessionId":"fake","toolCall":{"toolCallId":"t"},"options":[{"optionId":"no","name":"reject","kind":"reject_once"}]}}"#).unwrap();
        let acp::Event::Permission { permission, .. } = &event else {
            panic!()
        };
        let token = permission.token;
        updates.event(event);
        updates.finish(
            TurnId(1),
            Err(TurnFailure::Start(
                agent::TurnStartError::ConversationUnavailable,
            )),
        );
        updates.begin(TurnId(2));
        updates.decision(
            TurnId(1),
            token,
            Ok(acp::DecisionResult::Replied(acp::PermissionReply {
                token,
                outcome: acp::PermissionOutcome::Selected("no".into()),
                written: Ok(()),
            })),
        );
        let s = updates.snapshot();
        assert_eq!(s.active.as_ref().unwrap().id, TurnId(2));
        let t = &s.display.turns[&TurnId(1)];
        assert!(t.items.iter().any(|i|matches!(&i.content,TranscriptContent::Result(r) if matches!(r.report,Some(Err(TurnFailure::Start(_)))))));
        assert!(t.items.iter().any(|i|matches!(&i.content,TranscriptContent::Tool(c) if c.permissions[0].decision.is_some())));
    }
}

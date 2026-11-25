//! The plan replay of the run and debug panel (FX-REPLAY; FR-GAP-4, FR-UXB-2, FR-ALL-09).
//!
//! Without a run the debug keys walk a replay of the current plan of a test document
//! (`hbs_debug.md` 4.2, 5.3, 5.4; design 8: one position model, four sources). The host opens
//! the replay on the plan the workspace already made for that document and gives it to the panel
//! ([`ReplayStart`]); the panel holds it, as the results view holds the walk of a record. The
//! places and the answers are `hbs_debug`'s: the panel moves the replay on its background
//! executor, tells it what changed in its basis (`hbs_debug.md` 4.3) and words what it answers.
//! Its position's word is `계획` and its clock `상대` (`ux.md` 3).
use crate::{ActionState, RunPanel, RunPanelError, launch::error};
use gpui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, SharedString, Styled, div,
};
use hbs_runs::debug::{
    BasisChange, DebugCommand, DebugUnavailable, Freshness, Location, Replay, ReplayOutcome,
};
use hbs_schema::{Digest, StepRef};
use hbs_text::Revision;
use hbs_ui::{Button, icons::Icon};
use hbs_workspace::{AnalysisEvent, AnalysisKey, DocumentEvent, DocumentId};
use std::{path::Path, sync::Arc};

/// What a plan replay starts from: the replay the host opened on the plan of the analysis `key`
/// of the test document `document`, with the breakpoints that plan's documents resolve to.
#[derive(Clone, Debug)]
pub struct ReplayStart {
    pub document: DocumentId,
    /// The analysis whose plan the replay walks: a later key of the document makes it stale.
    pub key: AnalysisKey,
    pub replay: Replay,
    /// The basis of the replay (`hbs_debug.md` 4.3): each open document of a plan file, with
    /// its number in the plan's files and the revision the replay was opened on.
    pub files: Arc<[(DocumentId, u32, Revision)]>,
    /// The file of each input of the plan by its digest: the file of a place, which the
    /// position line names and the host reveals the place in.
    pub inputs: Arc<[(Digest, Arc<Path>)]>,
}

/// What the panel shows of its plan replay ([`RunPanel::replay`]), made when the replay or
/// the language changes, never while drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayFrame {
    pub document: DocumentId,
    /// The place the replay stands before, in its run form; `None` at the end of the plan and
    /// where the replay does not know its place.
    pub step: Option<StepRef>,
    /// The file of `step`: the one input of the plan with its digest. `None` when no input, or
    /// two with other paths, have those bytes.
    pub file: Option<Arc<Path>>,
    /// The replay is stale (`hbs_debug.md` 4.3): its place is no current place.
    pub stale: bool,
    /// `계획 재생 · 계획 · <파일> · 줄 <n>`, with `낡음` after `계획` when stale.
    pub position: SharedString,
    /// `계획 시간 · 상대 시계`: the place is in plan time, measured by no running clock.
    pub clock: SharedString,
    /// Continue, Pause, Step Over, Step In and Step Out, in the order of the debug toolbar.
    pub actions: [ActionState; 5],
    pub stop: ActionState,
}
impl ReplayFrame {
    /// What `command` is now: on, or off with the replay's reason.
    pub fn action(&self, command: DebugCommand) -> &ActionState {
        // The toolbar's order; the language does not change it.
        let at = crate::debug_controls::commands(hbs_ui::UiLanguage::English)
            .iter()
            .position(|(op, _, _)| *op == command);
        match at.and_then(|at| self.actions.get(at)) {
            Some(state) => state,
            None => &self.stop,
        }
    }
}

/// The panel's plan replay started, moved, went stale or ended: the host shows its place in the
/// document's views ([`RunPanel::replay`]; `None` once it ended).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplayChanged;
impl gpui::EventEmitter<ReplayChanged> for RunPanel {}

/// The screen label of the replay source (design 8: 계획 재생).
pub const PLAN_REPLAY: hbs_ui::UiPhrase = hbs_ui::UiPhrase::new("Plan replay", "계획 재생");
/// Why no operation is offered while a move of the replay runs on the background executor.
const LOCATING: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("Locating plan replay position", "계획 재생 위치를 찾는 중");
/// Why a replay operation was refused when there is no replay.
const NO_REPLAY: hbs_ui::UiPhrase = hbs_ui::UiPhrase::new("No plan replay", "계획 재생 없음");

/// The replay the panel holds.
pub(crate) struct Replaying {
    document: DocumentId,
    key: AnalysisKey,
    files: Arc<[(DocumentId, u32, Revision)]>,
    inputs: Arc<[(Digest, Arc<Path>)]>,
    /// `None` while a move runs on the background executor, which holds it.
    replay: Option<Replay>,
    /// Where the replay stands, and whether that is stale: kept while a move runs.
    location: Location,
    stale: bool,
    /// What each operation answers at `location` (`Replay::availability`), made with the move
    /// that arrived there; `None` while a move runs.
    answers: Option<Vec<(DebugCommand, Result<(), DebugUnavailable>)>>,
    /// The changes of the basis seen while a move ran: told to the replay when it comes back.
    pending: Vec<BasisChange>,
    /// The number of the move that runs, so that an answer of an ended replay is dropped.
    generation: u64,
}

impl Replaying {
    fn new(start: ReplayStart) -> Replaying {
        let position = start.replay.position();
        Replaying {
            document: start.document,
            key: start.key,
            files: start.files,
            inputs: start.inputs,
            location: position.location,
            stale: position.freshness == Freshness::Stale,
            replay: Some(start.replay),
            answers: None,
            pending: Vec::new(),
            generation: 0,
        }
    }

    /// Tells the replay that its basis changed, now or when its move comes back.
    fn observe(&mut self, change: BasisChange) -> bool {
        let Some(replay) = &mut self.replay else {
            self.pending.push(change);
            return false;
        };
        let was = self.stale;
        self.stale = replay.observe_basis(change) == Freshness::Stale;
        if self.stale && !was {
            // A stale replay answers by its table's `stale` row: no move is worked out.
            self.answers = Some(answers_of(replay));
            return true;
        }
        false
    }

    fn answer(&self, command: DebugCommand) -> Result<(), ReplayRefusal> {
        let answers = self.answers.as_ref().ok_or(ReplayRefusal::Locating)?;
        match answers.iter().find(|(op, _)| *op == command) {
            Some((_, Ok(()))) => Ok(()),
            Some((_, Err(reason))) => Err(ReplayRefusal::Reason(*reason)),
            None => Err(ReplayRefusal::Locating),
        }
    }

    fn frame(&self, lang: hbs_ui::UiLanguage) -> ReplayFrame {
        let plan = hbs_workspace::PLAN_POSITION.label_with(lang.labels());
        let source = PLAN_REPLAY.text(lang);
        let stale = self
            .stale
            .then(|| hbs_schema::language::StatusWord::Stale.label_with(lang.labels()));
        let head = match stale {
            Some(stale) => format!("{source} · {plan} · {stale}"),
            None => format!("{source} · {plan}"),
        };
        let (step, file, place) = match &self.location {
            Location::Before(step) | Location::Unplaced(step) => {
                let file = self.file_of(step);
                let name = file.as_deref().map_or_else(
                    || lang.label("File unknown", "파일 알 수 없음").to_owned(),
                    |path| {
                        path.file_name().map_or_else(
                            || path.display().to_string(),
                            |name| name.to_string_lossy().into_owned(),
                        )
                    },
                );
                let place =
                    hbs_ui::ui_format!(lang, "{name} · Line {}", "{name} · 줄 {}", step.line);
                (Some(step.clone()), file, place)
            }
            Location::End => (None, None, lang.label("End of plan", "계획 끝").to_owned()),
            Location::NotKnown => (
                None,
                None,
                lang.label(
                    "Position unknown · Iteration count unknown",
                    "위치 알 수 없음 · 반복 횟수 알 수 없음",
                )
                .to_owned(),
            ),
        };
        let clock = lang.label(
            hbs_workspace::PLAN_CLOCK.english,
            hbs_workspace::PLAN_CLOCK.korean,
        );
        let action = |command| match self.answer(command) {
            Ok(()) => ActionState::Enabled,
            Err(refusal) => ActionState::Unavailable(refusal.text(lang).into()),
        };
        ReplayFrame {
            document: self.document,
            step,
            file,
            stale: self.stale,
            position: format!("{head} · {place}").into(),
            clock: hbs_ui::ui_format!(
                lang,
                "Plan time · {clock} clock",
                "계획 시간 · {clock} 시계"
            )
            .into(),
            actions: crate::debug_controls::commands(lang).map(|(op, _, _)| action(op)),
            stop: action(DebugCommand::Stop),
        }
    }

    /// The file of a place: the one input path with the place's digest.
    fn file_of(&self, step: &StepRef) -> Option<Arc<Path>> {
        let mut paths = self
            .inputs
            .iter()
            .filter(|(digest, _)| *digest == step.input)
            .map(|(_, path)| path);
        let first = paths.next()?;
        paths.all(|path| path == first).then(|| first.clone())
    }
}

/// What each of the six operations answers now.
fn answers_of(replay: &Replay) -> Vec<(DebugCommand, Result<(), DebugUnavailable>)> {
    DebugCommand::ALL
        .iter()
        .map(|op| (*op, replay.availability(*op)))
        .collect()
}

/// Why a replay operation is not done now.
enum ReplayRefusal {
    Locating,
    Reason(DebugUnavailable),
}
impl ReplayRefusal {
    fn text(&self, lang: hbs_ui::UiLanguage) -> &'static str {
        match self {
            ReplayRefusal::Locating => LOCATING.text(lang),
            ReplayRefusal::Reason(reason) => crate::debug_controls::reason_text(lang, *reason),
        }
    }
}

impl RunPanel {
    /// The plan replay the panel holds now, as it shows it; `None` without one.
    pub fn replay(&self) -> Option<ReplayFrame> {
        self.replay_frame.clone()
    }

    /// Takes the plan replay its host opened (`hbs_debug.md` 4.2): the debug keys walk it until
    /// it ends. Refused while a run is in progress (its position is the run's) and while the
    /// panel holds another replay. A document of the basis already at another revision, or an
    /// analysis key that is no longer current, makes it stale at once.
    pub fn start_replay(
        &mut self,
        start: ReplayStart,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        if self.run_in_progress() {
            return Err(error(crate::words(|lang| {
                lang.label("Another run is in progress", "다른 실행이 진행 중임")
            })));
        }
        if self.replaying.is_some() {
            return Err(error(crate::words(|lang| {
                lang.label("A plan replay is open", "계획 재생이 열려 있음")
            })));
        }
        let mut replaying = Replaying::new(start);
        let documents = self.services.documents().read(cx);
        let changes: Vec<BasisChange> = replaying
            .files
            .iter()
            .filter_map(|(id, file, revision)| {
                let now = documents.snapshot(*id).map(|s| s.revision);
                match now {
                    Some(now) if now == *revision => None,
                    Some(now) => Some(BasisChange::Document {
                        file: *file,
                        revision: now,
                    }),
                    None => Some(BasisChange::Input),
                }
            })
            .collect();
        for change in changes {
            replaying.observe(change);
        }
        if let Some(change) = self.input_change(&replaying, cx) {
            replaying.observe(change);
        }
        self.replaying = Some(replaying);
        self.settle_replay(None, cx);
        Ok(())
    }

    /// Does `command` on the plan replay (`hbs_debug.md` 5.4): a move runs on the background
    /// executor; Stop ends the replay where it stands. Refused with the replay's reason.
    pub fn replay_command(
        &mut self,
        command: DebugCommand,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let Some(replaying) = &mut self.replaying else {
            return Err(error(crate::words(|lang| NO_REPLAY.text(lang))));
        };
        if let Err(refusal) = replaying.answer(command) {
            return Err(error(crate::words(|lang| refusal.text(lang))));
        }
        if command == DebugCommand::Stop {
            // The end of a replay is where it stands: nothing is worked out.
            if let Some(replay) = &mut replaying.replay
                && let ReplayOutcome::Unavailable(reason) = replay.execute(command)
            {
                return Err(error(crate::words(|lang| {
                    crate::debug_controls::reason_text(lang, reason)
                })));
            }
            self.end_replay(cx);
            return Ok(());
        }
        self.settle_replay(Some(command), cx);
        Ok(())
    }

    /// Ends the plan replay without a word: a run or a record walk took the debug keys
    /// (FX-REPLAY: the position is theirs now).
    pub fn end_replay(&mut self, cx: &mut Context<Self>) {
        if self.replaying.take().is_some() {
            self.replay_frame = None;
            let _ = self.show(self.snapshot.clone(), cx);
            cx.emit(ReplayChanged);
        }
    }

    /// Whether a run of the panel's model has not ended: its position is the run's.
    pub(crate) fn run_in_progress(&self) -> bool {
        self.snapshot
            .current
            .as_ref()
            .is_some_and(|run| run.phase != hbs_runs::Phase::Ended)
    }

    /// Moves the replay by `command` (none: only its answers) on the background executor.
    fn settle_replay(&mut self, command: Option<DebugCommand>, cx: &mut Context<Self>) {
        let Some(replaying) = &mut self.replaying else {
            return;
        };
        let Some(mut replay) = replaying.replay.take() else {
            return;
        };
        replaying.answers = None;
        replaying.generation += 1;
        let generation = replaying.generation;
        let work = cx.background_spawn(async move {
            let outcome = command.map(|command| replay.execute(command));
            let answers = answers_of(&replay);
            (replay, outcome, answers)
        });
        cx.spawn(async move |this, cx| {
            let (replay, outcome, answers) = work.await;
            let _ = this.update(cx, |panel, cx| {
                panel.replay_settled(generation, replay, outcome, answers, cx)
            });
        })
        .detach();
        // The place is the same until the move comes back: only the buttons wait for it.
        let _ = self.show(self.snapshot.clone(), cx);
    }

    fn replay_settled(
        &mut self,
        generation: u64,
        replay: Replay,
        outcome: Option<ReplayOutcome>,
        answers: Vec<(DebugCommand, Result<(), DebugUnavailable>)>,
        cx: &mut Context<Self>,
    ) {
        let Some(replaying) = self
            .replaying
            .as_mut()
            .filter(|r| r.generation == generation && r.replay.is_none())
        else {
            return;
        };
        let refused = match outcome {
            Some(ReplayOutcome::Unavailable(reason)) => Some(reason),
            _ => None,
        };
        let position = replay.position();
        replaying.location = position.location;
        replaying.stale = position.freshness == Freshness::Stale;
        replaying.answers = Some(answers);
        replaying.replay = Some(replay);
        for change in std::mem::take(&mut replaying.pending) {
            replaying.observe(change);
        }
        let _ = self.show(self.snapshot.clone(), cx);
        cx.emit(ReplayChanged);
        if let Some(reason) = refused {
            self.notice(
                crate::words(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Unavailable ({})",
                        "쓸 수 없음({})",
                        crate::debug_controls::reason_text(lang, reason)
                    )
                }),
                cx,
            );
        }
    }

    /// The analysis of the replay's document is not the one it was opened on: an input outside
    /// the revisions changed, or the text did.
    fn input_change(&self, replaying: &Replaying, cx: &gpui::App) -> Option<BasisChange> {
        let now = self.services.analysis().read(cx).now(replaying.document)?;
        let key = &replaying.key;
        if now.revision != key.revision {
            let file = replaying
                .files
                .iter()
                .find(|(id, _, _)| *id == replaying.document)
                .map_or(0, |(_, file, _)| *file);
            return Some(BasisChange::Document {
                file,
                revision: now.revision,
            });
        }
        (now.registry != key.registry || now.inputs != key.inputs || now.context != key.context)
            .then_some(BasisChange::Input)
    }

    pub(crate) fn replay_document_event(&mut self, event: &DocumentEvent, cx: &mut Context<Self>) {
        let Some(replaying) = &mut self.replaying else {
            return;
        };
        let change = match event {
            DocumentEvent::Changed { id, snapshot } => replaying
                .files
                .iter()
                .find(|(file_id, _, _)| file_id == id)
                .map(|(_, file, _)| BasisChange::Document {
                    file: *file,
                    revision: snapshot.revision,
                }),
            DocumentEvent::Closed { id } => replaying
                .files
                .iter()
                .any(|(file_id, _, _)| file_id == id)
                .then_some(BasisChange::Input),
            _ => None,
        };
        if let Some(change) = change
            && replaying.observe(change)
        {
            let _ = self.show(self.snapshot.clone(), cx);
            cx.emit(ReplayChanged);
        }
    }

    pub(crate) fn replay_analysis_event(&mut self, event: &AnalysisEvent, cx: &mut Context<Self>) {
        let id = match event {
            AnalysisEvent::Stale { id } | AnalysisEvent::Updated { id, .. } => *id,
            _ => return,
        };
        let Some(replaying) = &self.replaying else {
            return;
        };
        if id != replaying.document {
            return;
        }
        let Some(change) = self.input_change(replaying, cx) else {
            return;
        };
        if let Some(replaying) = &mut self.replaying
            && replaying.observe(change)
        {
            let _ = self.show(self.snapshot.clone(), cx);
            cx.emit(ReplayChanged);
        }
    }

    /// The replay's frame in `lang`, for `show`.
    pub(crate) fn replay_frame_in(&self, lang: hbs_ui::UiLanguage) -> Option<ReplayFrame> {
        self.replaying.as_ref().map(|r| r.frame(lang))
    }

    /// The replay's position, clock and buttons, in place of a run's debug toolbar.
    pub(super) fn replay_toolbar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let lang = self.appearance.read(cx).snapshot().language;
        let frame = self.replay_frame.as_ref()?;
        let mut controls = div().flex().flex_wrap();
        for (i, ((command, id, label), state)) in crate::debug_controls::commands(lang)
            .into_iter()
            .zip(frame.actions.iter())
            .enumerate()
        {
            let this = cx.weak_entity();
            controls = controls.child(
                Button::new(
                    id,
                    crate::panel::button_text(lang, label, Some(state)),
                    &self.focus[3 + i],
                    self.appearance.clone(),
                )
                .disabled(state != &ActionState::Enabled)
                .on_activate(move |_, cx| {
                    let _ = this.update(cx, |v, cx| {
                        if let Err(e) = v.replay_command(command, cx) {
                            v.notice(crate::words(|lang| e.text(lang)), cx);
                        }
                    });
                }),
            );
        }
        let icon = if frame.stale {
            Icon::Refresh
        } else {
            Icon::Info
        };
        Some(
            div()
                .flex()
                .flex_col()
                .child(crate::label(
                    lang,
                    frame.position.clone(),
                    icon,
                    &self.appearance,
                ))
                .child(frame.clock.clone())
                .child(controls)
                .into_any_element(),
        )
    }
}

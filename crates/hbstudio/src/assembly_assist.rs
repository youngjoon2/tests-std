//! User-facing session assembly. The sole document mutation is the explicit review action.
use super::Assembly;
use crate::{ConversationPlaces, NoticeLevel};
use gpui::{App, AppContext, Context, Entity, SharedString, Subscription, Window};
use hbs_assist::{
    AgentInputs, Assist, AttachmentId, Caption, CodexPaths, HostMessage, LaunchTicket, Phase, Turn,
    bench_attachment::{self, BenchAttachment},
    peer::{CopyAttachment, Peer, PeerCommand, PeerEvent},
    profile_attachment::ProfileAttachment,
    proposal::RedactedAttachment,
    proposal::ReviewKind,
    step_attachment::{StepAttachment, StepRange},
    unopened::UnopenedFile,
};
use hbs_view_conversation::{
    AttachmentChoice, CarriedCopy, ConversationAction, ConversationPanel, StepLabel,
};
use hbs_view_review::ReviewPanel;
use hbs_workspace::{
    DocumentId, DocumentSnapshot, Documents, FileKind, PathUse, ProjectState, ReviewContext,
    SettingKey, SettingState, SettingValue, kind_of,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

#[path = "assembly_assist_review.rs"]
mod review;
pub(super) const CONVERSATION: &str = "hbstudio.panel.conversation";
pub(super) const REVIEW: &str = "hbstudio.panel.review";

/// Shows the review and puts the focus where its keys are heard (package UXR-T2). A refused
/// activation (another overlay on screen) and an area without room move no focus: the shell
/// gives the area the focus under the same condition.
fn open_review(
    shell: &Entity<hbs_shell::Shell>,
    review: Option<Entity<ReviewPanel>>,
    window: &mut Window,
    cx: &mut App,
) -> Result<(), hbs_shell::ShellError> {
    shell.update(cx, |s, cx| s.activate_panel(REVIEW, true, window, cx))?;
    let s = shell.read(cx);
    let drawn = s
        .panel_region(REVIEW)
        .is_some_and(|region| s.layout().regions[region.index()].is_some());
    if drawn && let Some(review) = review {
        review.update(cx, |v, cx| v.take_focus(window, cx));
    }
    Ok(())
}

/// Where an attachment's bytes come from.
#[derive(Clone)]
enum Source {
    /// An open document.
    Open(DocumentId),
    /// A file of the open folder that no tab has open (FR-GAP-18): its folder relative to the
    /// open folder, and its bytes as the IO layer read them when it was attached (a bench file:
    /// when it was offered, to list its devices); `None` until then.
    Disk {
        path: Arc<Path>,
        folder: SharedString,
        read: Option<UnopenedFile>,
    },
}
/// A step the person picked in the source or the steps view (FR-GAP-18): where it was in the
/// revision it was picked in. The document changing after that makes it stale (`낡음`).
#[derive(Clone)]
struct Picked {
    revision: hbs_text::Revision,
    range: StepRange,
}
#[derive(Clone)]
struct Target {
    id: AttachmentId,
    source: Source,
    name: SharedString,
    device: Option<String>,
    kind: ReviewKind,
    chosen: bool,
    /// The keys the redacted copy leaves out, for its chip (FR-UXB-32); `None` when the
    /// document could not be read for them.
    hidden: Option<Arc<[SharedString]>>,
    /// The step range the attachment holds; `None` for the whole file.
    step: Option<Picked>,
    /// The number of the read of an unopened file that runs for this target; taking the target
    /// back before it ends drops its answer.
    reading: Option<u64>,
}
/// The open document whose path is `path`, if a tab has it open.
fn open_at(docs: &Documents, path: &Path) -> Option<Arc<DocumentSnapshot>> {
    docs.ids()
        .into_iter()
        .filter_map(|id| docs.snapshot(id))
        .find(|d| *d.path == *path)
}
/// The digest of an unopened file's bytes as its chip's base: `sha256:` and the first twelve
/// hex digits, then `…` (the copy and the review hold the whole digest).
fn short_digest(digest: &hbs_schema::Digest) -> SharedString {
    let hex = digest.hex();
    format!("sha256:{}…", &hex[..hex.len().min(12)]).into()
}
impl Target {
    fn project(
        &self,
        base: &Arc<hbs_text::TextDocument>,
    ) -> Result<Option<RedactedAttachment>, hbs_assist::proposal::ReviewRefusal> {
        match self.kind {
            ReviewKind::DutProfile => ProfileAttachment::new(base.clone())
                .map(RedactedAttachment::Profile)
                .map(Some),
            ReviewKind::RedactedBench => BenchAttachment::selected(
                base.clone(),
                self.device
                    .as_deref()
                    .ok_or(hbs_assist::proposal::ReviewRefusal::RedactedBench)?,
            )
            .map(RedactedAttachment::Bench)
            .map(Some),
            _ => Ok(None),
        }
    }
    fn choice(
        &self,
        revision: Option<SharedString>,
        stale: bool,
        carried: Option<CarriedCopy>,
    ) -> AttachmentChoice {
        AttachmentChoice {
            id: self.id,
            name: self.name.clone(),
            redacted: matches!(
                self.kind,
                ReviewKind::DutProfile | ReviewKind::RedactedBench
            ),
            selected: self.chosen,
            revision,
            hidden: self.hidden.clone(),
            step: self.step.as_ref().map(|p| StepLabel {
                test: p.range.test.as_ref().into(),
                step: p.range.step.as_deref().map(SharedString::from),
                first: p.range.first,
                last: p.range.last,
            }),
            unopened: match &self.source {
                Source::Disk { folder, .. } => Some(folder.clone()),
                Source::Open(_) => None,
            },
            stale,
            carried,
        }
    }
    /// The same attachment as `other`: one document (or unopened file), one device, one picked
    /// step in one revision.
    fn same(&self, other: &Target) -> bool {
        let source = match (&self.source, &other.source) {
            (Source::Open(a), Source::Open(b)) => a == b,
            (Source::Disk { path: a, .. }, Source::Disk { path: b, .. }) => a == b,
            _ => false,
        };
        let step = match (&self.step, &other.step) {
            (None, None) => true,
            (Some(a), Some(b)) => a.revision == b.revision && a.range == b.range,
            _ => false,
        };
        source && step && self.device == other.device
    }
}
/// One thing the attachment list offers, made off the foreground.
struct Offer {
    source: Source,
    kind: ReviewKind,
    name: String,
    device: Option<String>,
    hidden: Option<Arc<[SharedString]>>,
    step: Option<Picked>,
}
/// The bytes an attachment was sent with.
#[derive(Clone)]
struct Base {
    /// The open document they are of; `None` for a file no tab had open, until a tab opens it
    /// with the same bytes.
    doc: Option<DocumentId>,
    path: Arc<Path>,
    text: Arc<hbs_text::TextDocument>,
    revision: hbs_text::Revision,
    /// The base as the chip and the conversation name it: the document's revision, or the
    /// digest of an unopened file's bytes.
    label: SharedString,
}
impl Base {
    fn open(d: &DocumentSnapshot) -> Self {
        Self {
            doc: Some(d.id),
            path: d.path.clone(),
            text: d.text.clone(),
            revision: d.revision,
            label: d.revision.to_string().into(),
        }
    }
    /// The same base as `other` (FX-AI2): the same revision of the same open document, or the
    /// same bytes of a file no tab has open (a revision of a buffer read from disk means
    /// nothing outside that buffer).
    fn same(&self, other: &Base) -> bool {
        self.doc == other.doc
            && match self.doc {
                Some(_) => self.revision == other.revision,
                None => self.text.as_bytes() == other.text.as_bytes(),
            }
    }
}
#[derive(Clone)]
struct Attached {
    target: Target,
    base: Base,
    projection: Option<RedactedAttachment>,
    /// The step range's copy, which the collected copy is put back through (FR-GAP-18).
    step: Option<StepAttachment>,
    /// The bytes the agent's copy was given when the request was sent, as the copy holds them:
    /// the redacted copy, the step under its first line, or the document (FX-AI2).
    sent: Arc<hbs_text::TextDocument>,
    /// The turn whose copy this one carried on with, when that copy held changes the review
    /// still proposed; `None` for a copy made from the document (FX-AI2).
    carried: Option<u64>,
}
/// How a request makes the copy of one attachment (FX-AI2).
enum Plan {
    /// From the document: the first request with it, or an earlier copy that holds nothing the
    /// review still proposes.
    Fresh,
    /// On the copy the earlier turn `turn` left, with what the review still proposes of it.
    Carry {
        remaining: hbs_assist::Remaining,
        turn: u64,
    },
    /// From the document again, discarding the earlier copy: the document changed under it
    /// and the person sent the request a second time.
    Remake,
}
#[derive(Default)]
pub(super) struct Runtime {
    pub(super) choices: hbs_workspace::ConversationChoices,
    provider: Option<hbs_assist::Agent>,
    pending_option: Option<(String, String)>,
    restore: std::collections::VecDeque<(&'static str, (String, String))>,
    peer: Option<Peer>,
    targets: Vec<Target>,
    next: u64,
    /// The number of the last read of an unopened file started (FR-GAP-18).
    reads: u64,
    selected: Vec<Attached>,
    context: Option<ReviewContext>,
    editing: bool,
    rebasing: Vec<(DocumentId, hbs_text::Revision)>,
    /// The review and the request text the person was told a new request discards; sending
    /// that text again over that review sends it (FR-UXB-6, FX-AI2).
    discard_warned: Option<(Arc<hbs_assist::ReviewSnapshot>, SharedString)>,
    /// The turn whose review is shown, counted from 1 in its conversation: the copies that hold
    /// what it still proposes are that turn's (FX-AI2). 0 before the first review.
    reviewed_turn: u64,
    /// The review the request in flight began over, and the attachments whose copies it
    /// carried: what of that review stands again if the request fails before its own review
    /// (FX-AI2).
    before_turn: Option<(Arc<hbs_assist::ReviewSnapshot>, Vec<AttachmentId>)>,
    /// The analysis of each new file the review proposes (contract 59, 4.4 (b); package
    /// AIC-STALE): what it read, and whether one runs.
    new_files: Vec<review::NewFileAnalysis>,
    /// The number of the last analysis of a new file started.
    analyses: u64,
    /// The shell's answers to the review's question of [모두 거절] (package UXR-W3N).
    pub(super) review_answers: Option<Subscription>,
}
impl Runtime {
    fn choices_for(&mut self, agent: hbs_assist::Agent) -> &mut hbs_workspace::AgentChoices {
        match agent {
            hbs_assist::Agent::Claude => &mut self.choices.claude,
            hbs_assist::Agent::Codex => &mut self.choices.codex,
            hbs_assist::Agent::Copilot => &mut self.choices.copilot,
        }
    }
    fn start_config(&mut self, agent: hbs_assist::Agent) {
        let saved = self.choices_for(agent).clone();
        self.restore = [("model", saved.model), ("mode", saved.mode)]
            .into_iter()
            .filter_map(|(category, item)| item.map(|item| (category, item)))
            .collect();
        self.provider = Some(agent);
        self.pending_option = None;
    }
    fn acknowledged_config(&mut self, options: &[hbs_assist::acp::ConfigOption]) {
        let Some((id, value)) = self.pending_option.take() else {
            return;
        };
        let Some(agent) = self.provider else {
            return;
        };
        if let Some(option) = options.iter().find(|o| o.id == id)
            && let hbs_assist::acp::ConfigControl::Select { current, .. } = &option.control
            && current == &value
        {
            let saved = self.choices_for(agent);
            match option.category.as_deref() {
                Some("model") => saved.model = Some((id, value)),
                Some("mode") => saved.mode = Some((id, value)),
                _ => (),
            }
        }
    }
    fn next_restore(
        &mut self,
        options: &[hbs_assist::acp::ConfigOption],
    ) -> Option<(String, String)> {
        while let Some((category, (id, value))) = self.restore.pop_front() {
            if options.iter().any(|o|o.id==id && o.category.as_deref()==Some(category) &&
                matches!(&o.control,hbs_assist::acp::ConfigControl::Select{current,choices} if current!=&value && choices.iter().any(|c|c.value==value))) {return Some((id,value));}
        }
        None
    }
}
fn attach_kind(path: &Path) -> Option<ReviewKind> {
    Some(match kind_of(path) {
        FileKind::Test => ReviewKind::Script,
        FileKind::DutProfile => ReviewKind::DutProfile,
        FileKind::SimModel => ReviewKind::Simulation,
        FileKind::PackManifest => ReviewKind::PackManifest,
        FileKind::TypeFile | FileKind::DriverDescriptor => ReviewKind::Descriptor,
        FileKind::Bench => ReviewKind::RedactedBench,
        _ => return None,
    })
}
impl Assembly {
    pub fn conversation_panel(&self) -> Option<Entity<ConversationPanel>> {
        self.parts.conversation.borrow().clone()
    }
    pub fn review_panel(&self) -> Option<Entity<ReviewPanel>> {
        self.parts.review.borrow().clone()
    }
    /// The path of the attachment `id` (package UXR-W3N, [원문 줄로 가기]): its open document's,
    /// or the unopened file's; `None` for an attachment this conversation does not hold.
    pub(super) fn assist_target_path(&self, id: AttachmentId, cx: &App) -> Option<PathBuf> {
        let target = self.assist.targets.iter().find(|t| t.id == id)?;
        match &target.source {
            Source::Open(doc) => self
                .models
                .documents
                .read(cx)
                .snapshot(*doc)
                .map(|d| d.path.to_path_buf()),
            Source::Disk { path, .. } => Some(path.to_path_buf()),
        }
    }
    pub(super) fn show_assist(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        let shown = if id == REVIEW {
            open_review(&shell, self.review_panel(), w, cx)
        } else {
            shell.update(cx, |s, cx| s.activate_panel(id, true, w, cx))
        };
        if let Err(e) = shown {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
    }
    pub(super) fn assist_events(&self, cx: &mut Context<Self>) -> Vec<Subscription> {
        let docs = self.models.documents.clone();
        let mut subs = vec![
            cx.subscribe(&docs, |s, _, event: &hbs_workspace::DocumentEvent, cx| {
                match event {
                    hbs_workspace::DocumentEvent::Changed { .. }
                    | hbs_workspace::DocumentEvent::Closed { .. } => {
                        s.refresh_review_revisions(cx);
                        // A step range or an unopened file may have gone stale.
                        s.refresh_chips(cx);
                    }
                    // A tab opened a file that was attached unopened (FR-GAP-18).
                    hbs_workspace::DocumentEvent::Opened { id, .. } => s.bind_opened(*id, cx),
                    _ => {}
                }
                // An open test, or a DUT profile's unsaved text, that a new file's analysis
                // reads (package AIC-STALE).
                s.refresh_new_files(cx);
            }),
            // The DUT profile, the project's folder and scan, its saved bytes and the
            // registry that a new file's analysis reads (package AIC-STALE).
            cx.subscribe(
                &self.models.context,
                |s, _, _: &hbs_workspace::ContextEvent, cx| s.refresh_new_files(cx),
            ),
            cx.subscribe(
                &self.models.project,
                |s, _, _: &hbs_workspace::ProjectEvent, cx| s.refresh_new_files(cx),
            ),
        ];
        if let Some(registries) = self.models.registries() {
            subs.push(
                cx.subscribe(registries, |s, _, _: &hbs_workspace::RegistryEvent, cx| {
                    s.refresh_new_files(cx)
                }),
            );
        }
        // Whether a chip carries an earlier turn's copy follows the review: a turn's review, an
        // accepted or a rejected fragment (FX-AI2).
        subs.push(cx.subscribe(
            &self.models.assist,
            |s, _, event: &hbs_assist::AssistEvent, cx| match event {
                hbs_assist::AssistEvent::ReviewChanged => {
                    s.refresh_chips(cx);
                    // A new file the review no longer proposes is not analysed again.
                    s.forget_new_files(cx);
                }
                // Contract 59 (4.4 (b)): a new file is analysed as a review is.
                hbs_assist::AssistEvent::NewFileProposed { card } => s.review_new_file(*card, cx),
                // A card that ended (refused, withdrawn, its turn's end, a failure) lets go of
                // the import target it held unless its proposal is in the review (review
                // BB3-FN F4): the operations' snapshot changed with it.
                hbs_assist::AssistEvent::ConversationChanged => s.let_go_of_targets(cx),
            },
        ));
        self.update_agent_paths(cx);
        subs.push(cx.subscribe(
            &self.models.settings,
            |s, _, _: &hbs_workspace::SettingsEvent, cx| s.update_agent_paths(cx),
        ));
        if let Some(p) = self.conversation_panel() {
            subs.push(cx.subscribe(&p, |s, _, e: &ConversationAction, cx| {
                if let Err(e) = s.chat(e, cx) {
                    s.host_chat_notice(e, cx);
                }
            }));
        }
        if let Some(p) = self.review_panel() {
            subs.push(
                cx.subscribe(&p, |s, _, e: &hbs_view_review::ReviewAction, cx| {
                    s.review_action(e, cx)
                }),
            );
            // The question of [모두 거절] in the shell (package UXR-W3N).
            subs.push(
                cx.subscribe(&p, |s, panel, e: &hbs_view_review::ReviewPrompt, cx| {
                    s.ask_reject_all(panel, e, cx)
                }),
            );
        }
        subs
    }
    fn host_chat_notice(&mut self, message: HostMessage, cx: &mut Context<Self>) {
        self.translated_notice(
            NoticeLevel::Warning,
            |lang| message.text(crate::text::model_language(lang)).to_owned(),
            cx,
        );
        self.models.assist.update(cx, |m, cx| {
            m.host_note(
                Caption::new("Conversation notice", "대화 알림"),
                message,
                cx,
            )
        });
    }
    fn agent_inputs(&self, cx: &App) -> AgentInputs<HostMessage> {
        let settings = self.models.settings.read(cx).snapshot();
        let get = |key: SettingKey| {
            let i = key.index();
            match (&settings.values[i], &settings.paths[i]) {
                (SettingState::Set(SettingValue::Path(path)), PathUse::Usable) => {
                    Ok(PathBuf::from(path.as_ref()))
                }
                (_, use_state) => {
                    use hbs_workspace::PathReason;
                    // An empty, missing or wrong path is fixed in its setting: the next action
                    // of the reason opens it (package UXR-FLOW).
                    let fixable = matches!(
                        use_state,
                        PathUse::Unavailable(
                            PathReason::Empty | PathReason::Missing | PathReason::NotAFile
                        )
                    );
                    let why = match use_state {
                        PathUse::Unavailable(PathReason::Empty) => {
                            Caption::new("agent path is empty", "에이전트 경로가 비어 있음")
                        }
                        PathUse::Unavailable(PathReason::Missing) => {
                            Caption::new("agent file is missing", "에이전트 파일이 없음")
                        }
                        PathUse::Unavailable(PathReason::NotAFile) => {
                            Caption::new("agent path is not a file", "에이전트 경로가 파일이 아님")
                        }
                        PathUse::Unavailable(PathReason::Io(e)) => {
                            return Err(HostMessage::detail(
                                Caption::new("agent path check failed", "에이전트 경로 확인 실패"),
                                &e.message,
                            ));
                        }
                        PathUse::NotChecked => Caption::new(
                            "agent path has not been checked",
                            "에이전트 경로 확인 대기",
                        ),
                        _ => Caption::new("invalid agent path setting", "에이전트 경로 설정 오류"),
                    };
                    let message = HostMessage::new(why);
                    // A setting's index is a row of eleven: it fits a byte.
                    Err(match u8::try_from(key.index()) {
                        Ok(index) if fixable => message.with_setting(index),
                        _ => message,
                    })
                }
            }
        };
        AgentInputs {
            claude: get(SettingKey::ClaudePath),
            copilot: get(SettingKey::CopilotPath),
            codex: (|| {
                Ok(CodexPaths {
                    node: get(SettingKey::CodexNodePath)?,
                    entry: get(SettingKey::CodexEntryPath)?,
                    cli: get(SettingKey::CodexCliPath)?,
                })
            })(),
            local_app_data: self
                .folders
                .as_ref()
                .map_err(|_| {
                    HostMessage::new(Caption::new(
                        "local application folder unavailable",
                        "로컬 앱 폴더를 찾을 수 없음",
                    ))
                })
                .and_then(|f| {
                    f.local.parent().map(Path::to_owned).ok_or_else(|| {
                        HostMessage::new(Caption::new(
                            "missing parent application folder",
                            "상위 앱 폴더를 찾을 수 없음",
                        ))
                    })
                }),
        }
    }
    fn agent_line(
        &self,
        agent: hbs_assist::Agent,
        cx: &App,
    ) -> Result<hbs_assist::Line, HostMessage> {
        agent.resolve(self.agent_inputs(cx)).map_err(|e| match e {
            hbs_assist::LaunchUnavailable::Input(why) => why,
            hbs_assist::LaunchUnavailable::CodexCliExtension => HostMessage::new(Caption::new(
                "Codex CLI requires an .exe file",
                "Codex CLI에는 .exe 파일이 필요함",
            )),
            hbs_assist::LaunchUnavailable::InvalidMeta(raw) => HostMessage::detail(
                Caption::new("invalid agent session options", "에이전트 세션 선택지 오류"),
                &raw,
            ),
        })
    }
    fn update_agent_paths(&self, cx: &mut Context<Self>) {
        let paths = hbs_assist::Agent::ALL.map(|agent| self.agent_line(agent, cx).err());
        self.models
            .assist
            .update(cx, |m, cx| m.set_agent_availability(paths, cx));
    }
    fn review_context(&self, cx: &App) -> Result<ReviewContext, HostMessage> {
        self.models
            .analysis()
            .ok_or_else(|| {
                HostMessage::new(Caption::new(
                    "Registry unavailable",
                    "레지스트리를 쓸 수 없음",
                ))
            })?
            .read(cx)
            .review_context(cx)
            .map_err(|r| HostMessage::render(|lang| hbs_workspace::layer_reason_text_in(&r, lang)))
    }
    fn send_chat(&mut self, cmd: PeerCommand) -> Result<(), HostMessage> {
        self.assist
            .peer
            .as_mut()
            .ok_or_else(Self::no_conversation)?
            .send(cmd)
    }
    fn no_conversation() -> HostMessage {
        HostMessage::new(Caption::new(
            "Conversation unavailable",
            "대화를 쓸 수 없음",
        ))
    }
    fn chat(
        &mut self,
        action: &ConversationAction,
        cx: &mut Context<Self>,
    ) -> Result<(), HostMessage> {
        let model = self.models.assist.clone();
        match action {
            ConversationAction::Choose(agent) => match self.agent_line(*agent, cx) {
                Ok(line) => {
                    model.update(cx, |m, cx| m.ask_to_launch(line, cx));
                }
                Err(e) => model.update(cx, |m, cx| m.unavailable(e, cx)),
            },
            ConversationAction::Dismiss => model.update(cx, Assist::dismiss_launch),
            ConversationAction::Confirm(t) => self.open_chat(t, cx)?,
            ConversationAction::Close => {
                self.close_chat(cx);
            }
            ConversationAction::Review => {
                let review = self.review_panel();
                let result =
                    self.in_main_window(cx, |shell, w, cx| open_review(shell, review, w, cx));
                if let Some(Err(e)) = result {
                    return Err(HostMessage::render(|lang| {
                        e.text_in(match lang {
                            hbs_assist::Language::English => hbs_ui::UiLanguage::English,
                            hbs_assist::Language::Korean => hbs_ui::UiLanguage::Korean,
                        })
                    }));
                }
            }
            ConversationAction::ChooseAttachments => self.choose_attachments(cx),
            ConversationAction::ToggleAttachment(id) => self.toggle_attachment(*id, cx)?,
            ConversationAction::Submit(text) => self.submit_chat(text.clone(), cx)?,
            ConversationAction::SetOption(id, value) => {
                self.send_chat(PeerCommand::Configure(id.clone(), value.clone()))?;
                self.assist.restore.clear();
                self.assist.pending_option = Some((id.clone(), value.clone()));
            }
            ConversationAction::CancelTurn => {
                if let Some(turn) = model.read(cx).active_turn() {
                    self.send_chat(PeerCommand::Cancel(turn.clone()))?;
                    model.update(cx, |m, cx| m.request_cancel(&turn, cx));
                }
            }
            ConversationAction::Select(token, id) => {
                self.assist
                    .peer
                    .as_mut()
                    .ok_or_else(Self::no_conversation)?
                    .ready()?;
                if let Some(t) = model.read(cx).active_turn()
                    && let Some(d) = model.update(cx, |m, cx| m.decide(&t, *token, id, cx))
                {
                    self.send_chat(PeerCommand::Decide {
                        turn: t,
                        token: *token,
                        decision: d,
                    })?;
                }
            }
            ConversationAction::Reject(token) => {
                self.assist
                    .peer
                    .as_mut()
                    .ok_or_else(Self::no_conversation)?
                    .ready()?;
                if let Some(t) = model.read(cx).active_turn()
                    && let Some(d) = model.update(cx, |m, cx| m.reject(&t, *token, cx))
                {
                    self.send_chat(PeerCommand::Decide {
                        turn: t,
                        token: *token,
                        decision: d,
                    })?;
                }
            }
            ConversationAction::Rejected(reason) => {
                self.host_chat_notice(reason.host_message(), cx)
            }
            ConversationAction::InputRefused(e) => {
                return Err(HostMessage::render(|_| e.to_string()));
            }
            // Contract 59 (4.1): the person's answer on an operation card and [거두기] on the
            // conversation's allowed list go to the model as they are; the rest of the
            // operations' assembly is package AIC-P's.
            ConversationAction::AnswerOperation(card, answer) => model
                .update(cx, |m, cx| m.answer_card(*card, *answer, cx))
                .map_err(operate_refusal)?,
            ConversationAction::RevokeAllowed(operation) => model
                .update(cx, |m, cx| m.revoke_allowed(operation, cx))
                .map_err(operate_refusal)?,
            // The next action of a reason a setting fixes (package UXR-FLOW): the settings
            // window at that item; the person changes it.
            ConversationAction::OpenSetting(index) => {
                if let Some(item) = hbs_view_settings::SETTINGS_ITEMS
                    .iter()
                    .find(|item| item.key.index() == usize::from(*index))
                {
                    self.next_action(&crate::NextAction::Setting(item.key), cx);
                }
            }
            ConversationAction::OpenApprovalSetting => self.next_action(
                &crate::NextAction::Setting(SettingKey::AgentOperationsWithoutApproval),
                cx,
            ),
        }
        Ok(())
    }
    pub(super) fn close_chat(&mut self, cx: &mut Context<Self>) {
        let model = self.models.assist.clone();
        if self.assist.peer.take().is_some() {
            model.update(cx, Assist::closing);
        } else if !matches!(model.read(cx).conversation().phase, Phase::Closing) {
            model.update(cx, Assist::close);
        }
    }
    fn open_chat(&mut self, t: &LaunchTicket, cx: &mut Context<Self>) -> Result<(), HostMessage> {
        let model = self.models.assist.clone();
        let context = self.review_context(cx)?;
        let ConversationPlaces {
            knowledge_executable,
            operate_executable,
            conversations,
        } = self.models.conversation_places.clone().map_err(|e| {
            use crate::inputs::ConversationPlaceError::*;
            match e {
                UnknownInstallation => HostMessage::new(Caption::new(
                    "Installation folder unavailable",
                    "설치 폴더를 찾을 수 없음",
                )),
                AppFolders(_) => HostMessage::new(Caption::new(
                    "Application data folder unavailable",
                    "앱 데이터 폴더를 찾을 수 없음",
                )),
                RelativeLocalFolder(p) => HostMessage::detail(
                    Caption::new(
                        "Expected an absolute application data path",
                        "앱 데이터 폴더의 절대 경로 필요",
                    ),
                    &p.display().to_string(),
                ),
            }
        })?;
        let shown = model.read(cx).conversation();
        let Phase::Confirm { preview, .. } = &shown.phase else {
            return Ok(());
        };
        let resolved = self
            .agent_line(preview.agent(), cx)
            .map_err(|e| HostMessage::render(|lang| e.unavailable(lang)))?;
        if !preview.matches_launch(&resolved) {
            model.update(cx, |m, cx| m.ask_to_launch(resolved, cx));
            return Err(HostMessage::new(Caption::new(
                "Launch settings changed",
                "띄우기 설정이 바뀜",
            )));
        }
        let Some(line) = model.update(cx, |m, cx| m.accept_launch(t, cx)) else {
            return Ok(());
        };
        self.assist.start_config(line.details.agent);
        let mut bound = BTreeMap::new();
        let station = self.models.station.read(cx).snapshot();
        let selection = self.models.context.read(cx).snapshot();
        let matching = station.bench.files.as_ref().is_some_and(|f| {
            selection.bench.as_deref() == Some(Path::new(&f.bench.path))
                && selection.dut.as_deref() == f.profile_chain.first().map(|p| Path::new(&p.path))
        });
        if matching && let Some(obs) = station.bench.current_observation() {
            for ch in &obs.channels {
                if let Some(name) = ch.role.as_deref().and_then(hbs_schema::Name::new) {
                    bound.insert(name, true);
                }
            }
        }
        // A new conversation makes its copies from the documents (FX-AI2).
        self.assist.targets.clear();
        self.assist.selected.clear();
        self.assist.context = None;
        self.assist.discard_warned = None;
        self.assist.reviewed_turn = 0;
        self.assist.before_turn = None;
        self.refresh_chips(cx);
        let t = t.clone();
        let work = cx.background_spawn(async move {
            context.knowledge(&bound).map_err(|r| {
                HostMessage::render(|lang| hbs_workspace::layer_reason_text_in(&r, lang))
            })
        });
        cx.spawn(async move |this, cx| {
            let snapshot = work.await;
            let _ = this.update(cx, |s, cx| {
                if !model.read(cx).owns_session(&t) {
                    return;
                }
                let snapshot = match snapshot {
                    Ok(x) => x,
                    Err(e) => {
                        model.update(cx, |m, cx| {
                            m.opening_failed(
                                &t,
                                HostMessage::render(|lang| {
                                    format!(
                                        "{} · {}",
                                        lang.text(Caption::new(
                                            "Knowledge snapshot unavailable",
                                            "지식 스냅샷을 만들 수 없음"
                                        )),
                                        e.text(lang)
                                    )
                                }),
                                cx,
                            )
                        });
                        return;
                    }
                };
                // Contract 59 (6.1): the operation server after the knowledge server; its
                // channel comes to the model through the link.
                let (peer, mut events, work, link) = Peer::start_with_control(
                    t.clone(),
                    line,
                    conversations,
                    knowledge_executable,
                    snapshot,
                    operate_executable,
                );
                model.update(cx, |m, cx| m.attach_operations(&t, link, cx));
                s.assist.peer = Some(peer);
                cx.background_spawn(work).detach();
                cx.spawn(async move |this, cx| {
                    while let Some(e) = events.recv().await {
                        if this.update(cx, |s, cx| s.peer_event(&t, e, cx)).is_err() {
                            break;
                        }
                    }
                })
                .detach();
            });
        })
        .detach();
        Ok(())
    }
    /// Offers what can be attached (FR-GAP-18, UC-6.2 flow 1): the step of the shared
    /// selection when it is in a step of an open test, the open documents, and the files of
    /// the open folder that no tab has open, from the list the explorer shows. An unopened
    /// bench file is read here to list its devices; other unopened files are read when they are
    /// attached. A chosen step range or unopened file stays offered while the selection or the
    /// tabs change, so that opening the list never takes a chip away.
    fn choose_attachments(&mut self, cx: &mut Context<Self>) {
        let Some(ticket) = self.assist.peer.as_ref().map(|p| p.ticket.clone()) else {
            return;
        };
        let docs = self.models.documents.read(cx);
        let open: Vec<_> = docs
            .ids()
            .into_iter()
            .filter_map(|id| docs.snapshot(id))
            .collect();
        let selection = self.models.navigator().read(cx).selection();
        let at = selection.and_then(|s| {
            open.iter()
                .find(|d| d.id == s.document && kind_of(&d.path) == FileKind::Test)
                .map(|d| (d.clone(), s.line))
        });
        let entries: Vec<_> = open
            .iter()
            .filter_map(|doc| attach_kind(&doc.path).map(|k| (doc.clone(), k)))
            .collect();
        let project = self.models.project().read(cx).state();
        let unopened: Vec<_> = match &*project {
            ProjectState::Ready(snapshot)
            | ProjectState::Scanning {
                previous: Some(snapshot),
                ..
            } => snapshot
                .files()
                .iter()
                .filter_map(|file| {
                    let entry = snapshot.entries().get(file.entry as usize)?;
                    let path: Arc<Path> = snapshot.root().join(&entry.path).into();
                    let kind = attach_kind(&path)?;
                    (!open.iter().any(|d| *d.path == *path)).then(|| {
                        (
                            path,
                            SharedString::from(file.name.as_ref()),
                            SharedString::from(file.folder.as_ref()),
                            kind,
                        )
                    })
                })
                .collect(),
            _ => Vec::new(),
        };
        let work = cx.background_spawn(async move {
            let mut offers = Vec::new();
            let mut errors = Vec::new();
            // What a redacted copy leaves out, for the chip (FR-UXB-32).
            let hidden = |result: Result<Vec<String>, _>| -> Option<Arc<[SharedString]>> {
                result
                    .ok()
                    .map(|keys| keys.into_iter().map(SharedString::from).collect())
            };
            // The step of the selection first: it is what the person is looking at.
            if let Some((doc, line)) = at
                && let Some(range) = hbs_assist::step_attachment::step_at(&doc.text, line)
                && let Some(name) = doc.path.file_name().and_then(|n| n.to_str())
            {
                offers.push(Offer {
                    source: Source::Open(doc.id),
                    kind: ReviewKind::Script,
                    name: name.to_owned(),
                    device: None,
                    hidden: Some(Arc::from([])),
                    step: Some(Picked {
                        revision: doc.revision,
                        range,
                    }),
                });
            }
            for (doc, k) in entries {
                let Some(name) = doc.path.file_name().and_then(|n| n.to_str()) else {
                    errors.push(HostMessage::detail(
                        Caption::new("Invalid attachment name", "잘못된 첨부 이름"),
                        &doc.path.display().to_string(),
                    ));
                    continue;
                };
                if k == ReviewKind::RedactedBench {
                    match bench_attachment::devices(&doc.text) {
                        Ok(devices) => {
                            for d in devices {
                                let left = hidden(bench_attachment::hidden_fields(&doc.text, &d));
                                offers.push(Offer {
                                    source: Source::Open(doc.id),
                                    kind: k,
                                    name: format!("{name} · {d}"),
                                    device: Some(d),
                                    hidden: left,
                                    step: None,
                                });
                            }
                        }
                        Err(e) => errors.push(hbs_assist::refusal_message(&e).with_source(name)),
                    }
                } else {
                    let left = match k {
                        ReviewKind::DutProfile => {
                            hidden(hbs_assist::profile_attachment::hidden_fields(&doc.text))
                        }
                        _ => Some(Arc::from([])),
                    };
                    offers.push(Offer {
                        source: Source::Open(doc.id),
                        kind: k,
                        name: name.to_owned(),
                        device: None,
                        hidden: left,
                        step: None,
                    });
                }
            }
            for (path, name, folder, k) in unopened {
                let disk = |read| Source::Disk {
                    path: path.clone(),
                    folder: folder.clone(),
                    read,
                };
                if k == ReviewKind::RedactedBench {
                    let devices = hbs_assist::unopened::read_unopened(&path).and_then(|file| {
                        bench_attachment::devices(&file.text)
                            .map(|devices| (file, devices))
                            .map_err(|e| hbs_assist::refusal_message(&e))
                    });
                    match devices {
                        Ok((file, devices)) => {
                            for d in devices {
                                let left = hidden(bench_attachment::hidden_fields(&file.text, &d));
                                offers.push(Offer {
                                    source: disk(Some(file.clone())),
                                    kind: k,
                                    name: format!("{name} · {d}"),
                                    device: Some(d),
                                    hidden: left,
                                    step: None,
                                });
                            }
                        }
                        Err(e) => errors.push(e.with_source(&name)),
                    }
                } else {
                    // A profile's hidden keys are read with the file, when it is attached.
                    offers.push(Offer {
                        source: disk(None),
                        kind: k,
                        name: name.to_string(),
                        device: None,
                        hidden: (k != ReviewKind::DutProfile).then(|| Arc::from([])),
                        step: None,
                    });
                }
            }
            (offers, errors)
        });
        cx.spawn(async move |this, cx| {
            let (offers, errors) = work.await;
            let _ = this.update(cx, |s, cx| {
                if !s.models.assist.read(cx).owns_session(&ticket) {
                    return;
                }
                for e in errors {
                    s.host_chat_notice(e, cx);
                }
                let mut targets = Vec::new();
                for o in offers {
                    let new = Target {
                        id: AttachmentId(0),
                        source: o.source,
                        name: o.name.into(),
                        device: o.device,
                        kind: o.kind,
                        chosen: false,
                        hidden: o.hidden,
                        step: o.step,
                        reading: None,
                    };
                    if let Some(old) = s.assist.targets.iter().find(|t| t.same(&new)) {
                        // A chosen unopened file keeps the bytes it was attached with (and
                        // the hidden keys read from them); an open document's offer is new.
                        let attached_read = matches!(old.source, Source::Disk { .. })
                            && (old.chosen || old.reading.is_some());
                        targets.push(if attached_read {
                            old.clone()
                        } else {
                            Target {
                                id: old.id,
                                chosen: old.chosen,
                                reading: old.reading,
                                ..new
                            }
                        });
                        continue;
                    }
                    let Some(next) = s.assist.next.checked_add(1) else {
                        s.host_chat_notice(
                            HostMessage::new(Caption::new(
                                "Attachment numbers exhausted",
                                "첨부 번호 한도에 닿음",
                            )),
                            cx,
                        );
                        return;
                    };
                    s.assist.next = next;
                    targets.push(Target {
                        id: AttachmentId(next),
                        ..new
                    });
                }
                // A chosen step range or unopened file the list no longer offers (the
                // selection moved, a tab opened the file) stays, stale or not.
                for old in &s.assist.targets {
                    let kept = old.chosen
                        && (old.step.is_some() || matches!(old.source, Source::Disk { .. }));
                    if kept && !targets.iter().any(|t| t.id == old.id) {
                        targets.push(old.clone());
                    }
                }
                s.assist.targets = targets;
                s.refresh_chips(cx);
                if let Some(panel) = s.conversation_panel() {
                    let rows = s
                        .assist
                        .targets
                        .iter()
                        .map(|t| s.chip_of(t, false, cx))
                        .collect::<Vec<_>>()
                        .into();
                    s.in_main_window(cx, |_, w, cx| {
                        panel.update(cx, |p, cx| p.attachment_choices(rows, w, cx))
                    });
                }
            });
        })
        .detach();
    }
    /// Takes the attachment `id` or takes it back. An unopened file is read when it is taken
    /// (FR-GAP-18): its chip comes when the read ends, and a file over the limits of an open
    /// document is refused with the reason and not attached.
    fn toggle_attachment(
        &mut self,
        id: AttachmentId,
        cx: &mut Context<Self>,
    ) -> Result<(), HostMessage> {
        let ticket = self.assist.peer.as_ref().map(|p| p.ticket.clone());
        let entry = self
            .assist
            .targets
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| HostMessage::new(Caption::new("Attachment expired", "첨부가 만료됨")))?;
        if entry.chosen || entry.reading.is_some() {
            entry.chosen = false;
            entry.reading = None;
            // Taken again later, an unopened file is read again.
            if let Source::Disk { read, .. } = &mut entry.source
                && entry.device.is_none()
            {
                *read = None;
            }
            self.refresh_chips(cx);
            return Ok(());
        }
        let path = match &entry.source {
            Source::Disk {
                path, read: None, ..
            } => path.clone(),
            _ => {
                entry.chosen = true;
                self.refresh_chips(cx);
                return Ok(());
            }
        };
        let Some(ticket) = ticket else {
            return Err(Self::no_conversation());
        };
        self.assist.reads = self.assist.reads.wrapping_add(1);
        let number = self.assist.reads;
        entry.reading = Some(number);
        let profile = entry.kind == ReviewKind::DutProfile;
        let name = entry.name.clone();
        let work = cx.background_spawn(async move {
            let file = hbs_assist::unopened::read_unopened(&path)?;
            let hidden = if profile {
                hbs_assist::profile_attachment::hidden_fields(&file.text)
                    .ok()
                    .map(|keys| keys.into_iter().map(SharedString::from).collect())
            } else {
                Some(Arc::from([]))
            };
            Ok::<_, HostMessage>((file, hidden))
        });
        cx.spawn(async move |this, cx| {
            let read = work.await;
            let _ = this.update(cx, |s, cx| {
                if !s.models.assist.read(cx).owns_session(&ticket) {
                    return;
                }
                let Some(t) = s
                    .assist
                    .targets
                    .iter_mut()
                    .find(|t| t.id == id && t.reading == Some(number))
                else {
                    return;
                };
                t.reading = None;
                match read {
                    Ok((file, hidden)) => {
                        let path = match &mut t.source {
                            Source::Disk { read, path, .. } => {
                                *read = Some(file);
                                path.clone()
                            }
                            Source::Open(_) => return,
                        };
                        t.hidden = hidden;
                        t.chosen = true;
                        // A tab may have opened the file meanwhile.
                        let opened = open_at(s.models.documents.read(cx), &path);
                        if let Some(doc) = opened {
                            s.bind_opened(doc.id, cx);
                        }
                        s.refresh_chips(cx);
                    }
                    Err(why) => s.host_chat_notice(
                        HostMessage::render(|lang| {
                            format!(
                                "{} · {}",
                                lang.text(Caption::new("Not attached", "첨부하지 않음")),
                                why.with_source(&name).text(lang)
                            )
                        }),
                        cx,
                    ),
                }
            });
        })
        .detach();
        Ok(())
    }
    /// What the chip or the list row of `t` shows: its base (the revision of an open
    /// document, `captured` as the last request sent it, the revision a step was picked in, the
    /// digest of an unopened file's bytes) and whether it is stale.
    fn chip_of(&self, t: &Target, captured: bool, cx: &App) -> AttachmentChoice {
        let docs = self.models.documents.read(cx);
        let (revision, stale) = match (&t.source, &t.step) {
            (Source::Open(doc), Some(picked)) => (
                Some(picked.revision.to_string().into()),
                docs.snapshot(*doc)
                    .is_none_or(|d| d.revision != picked.revision),
            ),
            (Source::Open(doc), None) => {
                let sent = captured
                    .then(|| self.assist.selected.iter().find(|a| a.target.id == t.id))
                    .flatten()
                    .map(|a| a.base.revision);
                (
                    sent.or_else(|| docs.snapshot(*doc).map(|d| d.revision))
                        .map(|r| r.to_string().into()),
                    false,
                )
            }
            // A tab opened the file with other bytes: what was read is no longer the file.
            (Source::Disk { path, read, .. }, _) => (
                read.as_ref().map(|r| short_digest(&r.digest)),
                read.is_some() && open_at(docs, path).is_some(),
            ),
        };
        // The earlier turn's copy the next request carries on with, and whether the document
        // changed under it (FX-AI2).
        let carried = captured
            .then(|| self.assist.selected.iter().find(|a| a.target.id == t.id))
            .flatten()
            .and_then(|a| {
                let remaining = self.models.assist.read(cx).review().remaining(t.id)?;
                let now = sent_base(t, docs).ok();
                Some(CarriedCopy {
                    turn: self.assist.reviewed_turn,
                    stale: remaining.stale || now.is_none_or(|b| !a.base.same(&b)),
                })
            });
        t.choice(revision, stale, carried)
    }
    fn refresh_chips(&self, cx: &mut App) {
        if let Some(panel) = self.conversation_panel() {
            let list: Vec<_> = self
                .assist
                .targets
                .iter()
                .filter(|t| t.chosen)
                .map(|t| self.chip_of(t, true, cx))
                .collect();
            if *panel.read(cx).attached() != *list {
                panel.update(cx, |p, cx| p.attachment_labels(list, cx));
            }
        }
    }
    /// A tab opened the document `id`. An attachment that was read from that file while no
    /// tab had it open becomes an attachment of the document when the bytes are the same
    /// (FR-GAP-18): an offered or chosen one is from then on taken from the tab, and a sent
    /// one's review is measured in the document's revision, so that its fragments can be
    /// accepted. With other bytes it stays as it was read and is stale.
    fn bind_opened(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let Some(snapshot) = self.models.documents.read(cx).snapshot(id) else {
            return;
        };
        for t in &mut self.assist.targets {
            if let Source::Disk { path, read, .. } = &t.source
                && *path == snapshot.path
                && t.reading.is_none()
                && read
                    .as_ref()
                    .is_none_or(|r| r.text.as_bytes() == snapshot.text.as_bytes())
            {
                t.source = Source::Open(id);
            }
        }
        let mut bound = Vec::new();
        for a in &mut self.assist.selected {
            if a.base.doc.is_none()
                && a.base.path == snapshot.path
                && a.base.text.as_bytes() == snapshot.text.as_bytes()
            {
                a.base.doc = Some(id);
                a.base.revision = snapshot.revision;
                a.base.label = snapshot.revision.to_string().into();
                a.target.source = Source::Open(id);
                bound.push(a.target.id);
            }
        }
        if !bound.is_empty() {
            let assist = self.models.assist.clone();
            let basis = assist.read(cx).review();
            let mut next = (*basis).clone();
            next.files = next
                .files
                .iter()
                .map(|f| {
                    let mut f = f.clone();
                    if bound.contains(&f.id) {
                        f.comparison = f.comparison.map(|d| d.measured_in(snapshot.revision));
                    }
                    f
                })
                .collect();
            assist.update(cx, |m, cx| m.publish_review(&basis, next, cx));
        }
        self.refresh_review_revisions(cx);
        self.refresh_chips(cx);
    }
    /// Sends a request with the chosen attachments (FX-AI2). Where the earlier turn of the
    /// conversation left changes in a copy that the review still proposes, the agent works on
    /// that copy: the review's base with those changes, so a rejected change is not in it and an
    /// accepted one is in the document. Other copies are made from the documents. Proposals the
    /// request would drop are told first and nothing is sent: those of a copy whose document
    /// changed since its base (the copy is `낡음`), and those of a file no longer attached. The
    /// same request sent again over the same review drops them and makes those copies from the
    /// documents (FR-UXB-6).
    fn submit_chat(
        &mut self,
        text: SharedString,
        cx: &mut Context<Self>,
    ) -> Result<(), HostMessage> {
        // An accepted change is going into its document: the copies' bases are moving.
        if self.assist.editing {
            return Err(HostMessage::new(Caption::new(
                "The review is being applied",
                "검토를 반영하는 중",
            )));
        }
        let review = self.models.assist.read(cx).review();
        let docs = self.models.documents.read(cx);
        let chosen = self
            .assist
            .targets
            .iter()
            .filter(|t| t.chosen)
            .map(|t| sent_base(t, docs).map(|base| (t.clone(), base)))
            .collect::<Result<Vec<_>, _>>()?;
        let mut plans = Vec::with_capacity(chosen.len());
        let mut carried = Vec::new();
        let mut stale = Vec::new();
        for (t, base) in chosen {
            let earlier = self.assist.selected.iter().find(|a| a.target.id == t.id);
            let plan = match (earlier, review.remaining(t.id)) {
                (Some(a), Some(remaining)) if !remaining.stale && a.base.same(&base) => {
                    carried.push(t.id);
                    Plan::Carry {
                        remaining,
                        turn: self.assist.reviewed_turn,
                    }
                }
                (Some(a), Some(remaining)) => {
                    stale.push(StaleCopy {
                        name: t.name.clone(),
                        was: a.base.label.clone(),
                        now: base.label.clone(),
                        parts: remaining.units.len(),
                    });
                    Plan::Remake
                }
                _ => Plan::Fresh,
            };
            plans.push((t, base, plan));
        }
        let dropped = review
            .rows
            .iter()
            .filter(|r| {
                r.unit.is_some()
                    && !review
                        .files
                        .get(r.file)
                        .is_some_and(|f| carried.contains(&f.id))
            })
            .count();
        let remade: usize = stale.iter().map(|s| s.parts).sum();
        let detached = dropped.saturating_sub(remade);
        let warned = self
            .assist
            .discard_warned
            .as_ref()
            .is_some_and(|(basis, said)| Arc::ptr_eq(basis, &review) && *said == text);
        if (!stale.is_empty() || detached > 0) && !warned {
            self.assist.discard_warned = Some((review, text));
            self.models.assist.update(cx, |m, cx| {
                if !stale.is_empty() {
                    m.host_note(
                        Caption::new("Copy · Stale", "사본 · 낡음"),
                        stale_message(&stale, remade),
                        cx,
                    );
                }
                if detached > 0 {
                    m.host_note(
                        Caption::new("Unreviewed proposals remain", "검토하지 않은 제안이 남음"),
                        HostMessage::render(|lang| {
                            hbs_schema::human_format!(
                                lang,
                                "Proposed parts not accepted yet: {detached}. Their files are not attached to this request, so a new request discards them. Review them first, or send the same request again to discard them.",
                                "아직 수락하지 않은 제안 조각이 {detached}개 있다. 그 파일이 이번 요청에 붙지 않아 새 요청이 이 제안을 버린다. 먼저 검토하거나, 버리려면 같은 요청을 한 번 더 보내세요."
                            )
                        }),
                        cx,
                    );
                }
            });
            return Ok(());
        }
        self.assist.discard_warned = None;
        let context = self.review_context(cx)?;
        let model = self.models.assist.clone();
        let Some(turn) = model.update(cx, |m, cx| m.begin_prompt(text.clone(), cx)) else {
            return Ok(());
        };
        self.assist.before_turn = Some((review.clone(), carried));
        let work = cx.background_spawn(async move { prepare_copies(plans, &review) });
        cx.spawn(async move |this, cx| {
            let prepared = work.await;
            let _ = this.update(cx, |s, cx| {
                let m = s.models.assist.clone();
                if !m.read(cx).has_turn(&turn) {
                    return;
                }
                if matches!(m.read(cx).conversation().phase, Phase::Cancelling(_)) {
                    m.update(cx, |m, cx| {
                        m.finish_turn(&turn, &hbs_assist::acp::StopReason::Cancelled, cx)
                    });
                    s.restore_review(cx);
                    return;
                }
                let result = prepared.and_then(|(selected, files, told)| {
                    s.send_chat(PeerCommand::Submit {
                        turn: turn.clone(),
                        text: text.to_string(),
                        files,
                    })?;
                    s.assist.selected = selected;
                    s.refresh_chips(cx);
                    s.assist.context = Some(context);
                    Ok(told)
                });
                match result {
                    Ok(told) => {
                        // Which copies the agent works on, below the request (FX-AI2).
                        if !told.is_empty() {
                            m.update(cx, |m, cx| {
                                m.host_note(
                                    Caption::new("Copies sent", "보낸 사본"),
                                    HostMessage::render(|lang| {
                                        told.iter()
                                            .map(|line| line.text(lang))
                                            .collect::<Vec<_>>()
                                            .join("\n")
                                    }),
                                    cx,
                                )
                            });
                        }
                        if let Some(p) = s.conversation_panel() {
                            s.in_main_window(cx, |_, w, cx| {
                                p.update(cx, |p, cx| p.sent(&text, w, cx))
                            });
                        }
                    }
                    Err(e) => {
                        m.update(cx, |m, cx| m.failed_host_turn(&turn, e, cx));
                        s.restore_review(cx);
                    }
                }
            });
        })
        .detach();
        Ok(())
    }
    /// A request ended without its review (it failed or was cancelled before it went): what
    /// the review it began over proposed for the copies it carried stands again, as those copies
    /// still hold it (FX-AI2). Nothing the agent did in that turn is reviewed.
    fn restore_review(&mut self, cx: &mut Context<Self>) {
        let Some((before, kept)) = self.assist.before_turn.take() else {
            return;
        };
        let current = self.models.assist.read(cx).review();
        if !current.files.is_empty() || kept.is_empty() {
            return;
        }
        let restored = before.keeping(&kept);
        if restored.rows.is_empty() {
            return;
        }
        self.models
            .assist
            .update(cx, |m, cx| m.publish_review(&current, restored, cx));
        self.refresh_review_revisions(cx);
    }
    fn restore_chat_option(&mut self, choice: Option<(String, String)>, cx: &mut Context<Self>) {
        if let Some((id, value)) = choice
            && let Err(reason) = self.send_chat(PeerCommand::Configure(id, value))
        {
            self.host_chat_notice(reason, cx);
        }
    }
    fn peer_event(&mut self, t: &LaunchTicket, event: PeerEvent, cx: &mut Context<Self>) {
        let m = self.models.assist.clone();
        if !m.read(cx).owns_session(t) {
            if let PeerEvent::Closed(errors) = event {
                for e in errors {
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| e.text(crate::text::model_language(lang)).to_owned(),
                        cx,
                    );
                }
            }
            return;
        }
        match event {
            PeerEvent::Opened { session, options } => {
                let restore = self
                    .assist
                    .next_restore(options.as_deref().unwrap_or_default());
                m.update(cx, |m, cx| {
                    m.opened(t, cx);
                    m.configuration(t, options, cx);
                    m.note(Caption::new("Session", "세션"), session, cx);
                });
                self.restore_chat_option(restore, cx);
            }
            PeerEvent::Config(options) => {
                let declared = options.as_deref().unwrap_or_default();
                self.assist.acknowledged_config(declared);
                let restore = self.assist.next_restore(declared);
                m.update(cx, |m, cx| m.configuration(t, options, cx));
                self.restore_chat_option(restore, cx);
            }
            PeerEvent::Display(turn, event) => m.update(cx, |m, cx| {
                if let Some(turn) = turn {
                    m.observe_turn(&turn, &event, cx);
                } else {
                    m.session_display(t, &event, cx);
                }
            }),
            PeerEvent::TurnFailed(turn, e) => {
                let current = m.read(cx).has_turn(&turn);
                m.update(cx, |m, cx| m.failed_host_turn(&turn, e, cx));
                if current {
                    self.restore_review(cx);
                }
            }
            PeerEvent::Notice(e) => {
                self.assist.pending_option = None;
                self.host_chat_notice(e, cx);
            }
            PeerEvent::Finished(turn, report) => self.finish_chat(turn, *report, cx),
            PeerEvent::Closed(errors) => {
                self.assist.peer = None;
                if errors.is_empty() && matches!(m.read(cx).conversation().phase, Phase::Closing) {
                    m.update(cx, Assist::close);
                } else {
                    let reason = HostMessage::joined(&errors).unwrap_or_else(|| {
                        HostMessage::new(Caption::new("agent output ended", "에이전트 출력이 끝남"))
                    });
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| reason.unavailable(crate::text::model_language(lang)),
                        cx,
                    );
                    m.update(cx, |m, cx| m.unavailable(reason, cx));
                }
                self.check_quit(cx);
            }
        }
    }
}

#[cfg(test)]
mod remembered_tests {
    use super::*;
    use hbs_assist::acp::{ConfigChoice, ConfigControl, ConfigOption};
    #[test]
    fn reopening_an_agent_offers_only_still_declared_acknowledged_model_and_mode_choices() {
        let option = |id: &str, kind: &str, current: &str| ConfigOption {
            id: id.into(),
            category: Some(kind.into()),
            name: id.into(),
            description: None,
            control: ConfigControl::Select {
                current: current.into(),
                choices: ["a", "b"]
                    .into_iter()
                    .map(|v| ConfigChoice {
                        value: v.into(),
                        name: v.into(),
                        description: None,
                        group: None,
                    })
                    .collect(),
            },
        };
        let mut state = Runtime::default();
        state.start_config(hbs_assist::Agent::Codex);
        let ack = [option("m", "model", "b"), option("s", "mode", "a")];
        state.pending_option = Some(("m".into(), "b".into()));
        state.acknowledged_config(&ack);
        state.pending_option = Some(("s".into(), "a".into()));
        state.acknowledged_config(&ack);
        state.pending_option = Some(("m".into(), "a".into()));
        state.acknowledged_config(&ack);
        state.start_config(hbs_assist::Agent::Claude);
        assert!(state.next_restore(&ack).is_none());
        state.start_config(hbs_assist::Agent::Codex);
        assert_eq!(
            state.next_restore(&[option("m", "model", "a"), option("s", "mode", "b")]),
            Some(("m".into(), "b".into()))
        );
        assert!(state.next_restore(&[]).is_none());
        state.start_config(hbs_assist::Agent::Codex);
        assert_eq!(
            state.next_restore(&[option("m", "other", "a"), option("s", "mode", "b")]),
            Some(("s".into(), "a".into()))
        );
    }
}

/// The bytes `t` is sent with: the open document's, or what was read of an unopened file. A
/// closed document, a step range whose document changed since it was picked and an unopened
/// file a tab opened with other bytes are refused, stale (`낡음`), with the attachment's name:
/// the person picks them again (FR-GAP-18).
fn sent_base(t: &Target, docs: &Documents) -> Result<Base, HostMessage> {
    let stale = || {
        HostMessage::render(|lang| {
            format!(
                "{} · {}",
                lang.text(hbs_assist::StatusWord::Stale.phrase()),
                lang.text(Caption::new("attach it again", "다시 첨부하세요"))
            )
        })
        .with_source(&t.name)
    };
    match &t.source {
        Source::Open(doc) => {
            let d = docs.snapshot(*doc).ok_or_else(|| {
                HostMessage::new(Caption::new("Document closed", "문서가 닫힘"))
                    .with_source(&t.name)
            })?;
            if t.step.as_ref().is_some_and(|p| p.revision != d.revision) {
                return Err(stale());
            }
            Ok(Base::open(&d))
        }
        Source::Disk {
            path,
            read: Some(file),
            ..
        } => {
            if open_at(docs, path).is_some() {
                return Err(stale());
            }
            Ok(Base {
                doc: None,
                path: path.clone(),
                text: file.text.clone(),
                revision: file.revision,
                label: short_digest(&file.digest),
            })
        }
        Source::Disk { read: None, .. } => Err(HostMessage::new(Caption::new(
            "The file is still being read",
            "파일을 읽는 중",
        ))
        .with_source(&t.name)),
    }
}

/// A copy the document changed under since its base (FX-AI2): the attachment's name, its base
/// and the document's revision now, and the proposed parts of it the next request drops.
struct StaleCopy {
    name: SharedString,
    was: SharedString,
    now: SharedString,
    parts: usize,
}
/// What the conversation says before a request that would make stale copies again from the
/// documents (FX-AI2): the copies, then what the request does with them.
fn stale_message(stale: &[StaleCopy], parts: usize) -> HostMessage {
    HostMessage::render(|lang| {
        let names = stale
            .iter()
            .map(|s| {
                let (name, was, now) = (&s.name, &s.was, &s.now);
                hbs_schema::human_format!(
                    lang,
                    "{name} (base revision {was}, now {now})",
                    "{name}(기준 판 {was}, 지금 판 {now})"
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        hbs_schema::human_format!(
            lang,
            "{names} · The document changed between turns. A new request makes the copy again from the document and discards the proposed parts not yet reviewed ({parts}). To send it so, send the same request again.",
            "{names} · 턴 사이에 문서가 바뀌었다. 새 요청은 사본을 지금 문서에서 다시 만들고 검토하지 않은 제안 조각 {parts}개를 버린다. 그렇게 보내려면 같은 요청을 한 번 더 보내세요."
        )
    })
}
/// One line of `보낸 사본` (FX-AI2): the attachment, the turn whose copy it carries on with
/// (`None`: made again from the document) and the base.
fn told_line(name: &str, turn: Option<u64>, base: &str) -> HostMessage {
    HostMessage::render(|lang| match turn {
        Some(turn) => hbs_schema::human_format!(
            lang,
            "{name} · Copy of turn {turn} · Base revision {base}",
            "{name} · {turn}턴의 사본 · 기준 판 {base}"
        ),
        None => hbs_schema::human_format!(
            lang,
            "{name} · Copy made again from the document · Base revision {base}",
            "{name} · 지금 문서에서 다시 만든 사본 · 기준 판 {base}"
        ),
    })
}
type Prepared = (Vec<Attached>, Vec<CopyAttachment>, Vec<HostMessage>);
/// The copies of one request, off the foreground: for each attachment what the agent's copy
/// holds and what the assembly keeps of it, and the lines that say which copies carry on with
/// an earlier turn's or were made again from the document (FX-AI2). A carried copy is the
/// review's base with what the review still proposes (`ReviewSnapshot::copy_of`); a step
/// range's is cut from it under the step's first line (`StepAttachment::continued`).
fn prepare_copies(
    plans: Vec<(Target, Base, Plan)>,
    review: &hbs_assist::ReviewSnapshot,
) -> Result<Prepared, HostMessage> {
    let mut files = Vec::new();
    let mut selected = Vec::new();
    let mut told = Vec::new();
    let mut names = CopyNames::default();
    for (t, base, plan) in plans {
        let refused = |e: &hbs_assist::proposal::ReviewRefusal| {
            hbs_assist::refusal_message(e).with_source(&t.name)
        };
        let projection = t.project(&base.text).map_err(|e| refused(&e))?;
        let name = base
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| {
                HostMessage::detail(
                    Caption::new("Invalid attachment name", "잘못된 첨부 이름"),
                    &base.path.display().to_string(),
                )
            })?;
        // A step range's copy is its step under one first line (FR-GAP-18).
        let step = t
            .step
            .as_ref()
            .map(|p| StepAttachment::new(base.text.clone(), p.range.clone(), name))
            .transpose()
            .map_err(|e| refused(&e))?;
        let fresh = match (&projection, &step) {
            (Some(p), _) => p.copy().clone(),
            (None, Some(step)) => step.copy.clone(),
            (None, None) => base.text.clone(),
        };
        let (document, step, carried) = match &plan {
            Plan::Carry { remaining, turn } => {
                let held = review.copy_of(remaining).map_err(|e| refused(&e))?;
                let (document, step) = match step {
                    Some(step) => {
                        let step = step.continued(&held).map_err(|e| refused(&e))?;
                        (step.copy.clone(), Some(step))
                    }
                    None => (held, None),
                };
                let carried = (document.as_bytes() != fresh.as_bytes()).then_some(*turn);
                (document, step, carried)
            }
            Plan::Fresh | Plan::Remake => (fresh, step, None),
        };
        let copy = match &step {
            _ if t.device.is_some() => format!("device-{}.bench.toml", t.id.0),
            Some(step) => names.unique(
                &hbs_assist::step_attachment::copy_name(name, &step.range),
                &base.path,
            ),
            None => names.unique(name, &base.path),
        };
        match (&plan, carried) {
            (Plan::Carry { .. }, Some(turn)) => {
                told.push(told_line(&t.name, Some(turn), &base.label))
            }
            (Plan::Remake, _) => told.push(told_line(&t.name, None, &base.label)),
            _ => {}
        }
        files.push(CopyAttachment {
            id: t.id,
            name: copy,
            revision: base.revision,
            document: document.clone(),
        });
        selected.push(Attached {
            target: t,
            base,
            projection,
            step,
            sent: document,
            carried,
        });
    }
    Ok((selected, files, told))
}

/// The names of one turn's copies. The copy folder is flat and its names are compared without
/// case: two documents with the same file name (two packs' `pack.toml`, `smoke.hbt` of two
/// folders) get distinct names, the later one its parent folder's name in front (FR-FNB-19). The
/// host maps copies back by attachment, never by name.
#[derive(Default)]
struct CopyNames {
    used: std::collections::BTreeSet<String>,
}
impl CopyNames {
    fn unique(&mut self, name: &str, path: &Path) -> String {
        let parent = path
            .parent()
            .and_then(Path::file_name)
            .and_then(|n| n.to_str())
            .filter(|n| !n.is_empty());
        let mut candidate = name.to_owned();
        let mut n = 1_u32;
        while self.used.contains(&candidate.to_uppercase()) {
            n += 1;
            candidate = match (parent, n) {
                (Some(folder), 2) => format!("{folder}__{name}"),
                (Some(folder), _) => format!("{folder}__{n}__{name}"),
                (None, _) => format!("{n}__{name}"),
            };
        }
        self.used.insert(candidate.to_uppercase());
        candidate
    }
}
#[cfg(test)]
mod copy_name_tests {
    use super::*;
    #[test]
    fn documents_with_one_file_name_get_distinct_copy_names() {
        let mut names = CopyNames::default();
        let got = [
            ("pack.toml", r"C:\EXAMPLE\packs\alpha\pack.toml"),
            ("PACK.toml", r"C:\EXAMPLE\packs\beta\PACK.toml"),
            ("pack.toml", r"C:\EXAMPLE\other\beta\pack.toml"),
            ("smoke.hbt", r"C:\EXAMPLE\smoke.hbt"),
        ]
        .map(|(name, path)| names.unique(name, Path::new(path)));
        assert_eq!(
            got,
            [
                "pack.toml",
                "beta__PACK.toml",
                "beta__3__pack.toml",
                "smoke.hbt"
            ]
        );
        let folded: std::collections::BTreeSet<_> = got.iter().map(|n| n.to_uppercase()).collect();
        assert_eq!(folded.len(), got.len());
    }
}

/// Why the model did not take the person's answer on an operation card or a [거두기] (contract
/// 59, 4.1), in both languages: the conversation shows it as it shows its other refusals.
pub(super) fn operate_refusal(error: hbs_assist::operate::OperateError) -> HostMessage {
    use hbs_assist::operate::OperateError;
    match error {
        OperateError::UnknownCard(card) => HostMessage::render(|lang| {
            hbs_schema::human_format!(lang, "No operation card {card}", "조작 카드 {card} 없음")
        }),
        OperateError::NotAwaiting(card) => HostMessage::render(|lang| {
            hbs_schema::human_format!(
                lang,
                "Operation card {card} does not wait for this answer",
                "조작 카드 {card}: 이 답을 기다리지 않음"
            )
        }),
        OperateError::NotAllowed(operation) => HostMessage::render(|lang| {
            hbs_schema::human_format!(
                lang,
                "Not always allowed in this conversation: {operation}",
                "이 대화에서 늘 허용하지 않은 동작: {operation}"
            )
        }),
        // Contract 59 (4.4): the refusals of a new file's proposal.
        OperateError::NotProjectPath(path) => HostMessage::render(|lang| {
            hbs_schema::human_format!(
                lang,
                "Path outside the project {path}",
                "프로젝트 밖의 경로 {path}"
            )
        }),
        OperateError::NotATestFile(path) => HostMessage::render(|lang| {
            hbs_schema::human_format!(lang, "Not a test file {path}", "테스트 파일이 아님 {path}")
        }),
        OperateError::AlreadyProposed(path) => HostMessage::render(|lang| {
            hbs_schema::human_format!(
                lang,
                "New file already proposed {path}",
                "이미 제안된 새 파일 {path}"
            )
        }),
    }
}

#[cfg(test)]
mod operation_answer_tests {
    use super::*;
    use crate::AppInputs;
    use gpui::TestAppContext;
    use hbs_assist::operate::{CardAnswer, Operation};
    use hbs_workspace::AppFolders;

    /// Package AIC-V (fix round 1, V1) and AIC-A (fix round 1, A1): the panel's answer on an
    /// operation card and its [거두기] reach the model's `answer_card` and `revoke_allowed`, and
    /// what the model says back is told to the person in both languages, as the conversation's
    /// other refusals are. With no conversation the answer is the model's `UnknownCard` and the
    /// revoke its `NotAllowed`, two different words, so each arm is told by its own method's
    /// answer. Catches an arm that drops the action (nothing reaches the model, nothing is said),
    /// the two arms swapped or sent to one method (the words of the other), and a refusal told in
    /// one language only.
    #[gpui::test]
    fn an_operation_answer_and_a_revoke_reach_the_model_and_its_refusal_is_told(
        cx: &mut TestAppContext,
    ) {
        let root = hbs_testkit::scratch_dir("aic-v-answer");
        let folder = |name: &str| {
            let path = root.join(name);
            std::fs::create_dir(&path).unwrap();
            Arc::<Path>::from(path.as_path())
        };
        let folders = AppFolders {
            roaming: folder("roaming"),
            local: folder("local"),
        };
        let assembly = cx
            .update(|cx| Assembly::start(AppInputs::new(Ok(folders)), cx))
            .unwrap();
        cx.run_until_parked();
        let (model, panel) = cx.read(|cx| {
            let assembly = assembly.read(cx);
            (
                assembly.models().assist().clone(),
                assembly.conversation_panel().unwrap(),
            )
        });
        let notices = |cx: &mut TestAppContext| {
            model.read_with(cx, |m, _| {
                m.conversation()
                    .rows
                    .iter()
                    .filter(|row| row.caption.english == "Conversation notice")
                    .map(|row| {
                        (
                            row.body_in(hbs_assist::Language::English).to_string(),
                            row.body_in(hbs_assist::Language::Korean).to_string(),
                        )
                    })
                    .collect::<Vec<_>>()
            })
        };
        assert!(notices(cx).is_empty());
        let saving = Operation::SaveDocument {
            path: "welcome.hbt".into(),
        };
        for action in [
            ConversationAction::AnswerOperation(1, CardAnswer::Allow),
            ConversationAction::RevokeAllowed(saving.name()),
        ] {
            panel.update(cx, |_, cx| cx.emit(action));
            cx.run_until_parked();
        }
        assert_eq!(
            notices(cx),
            [
                (
                    "No operation card 1".to_owned(),
                    "조작 카드 1 없음".to_owned()
                ),
                (
                    "Not always allowed in this conversation: save_document".to_owned(),
                    "이 대화에서 늘 허용하지 않은 동작: save_document".to_owned(),
                ),
            ]
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}

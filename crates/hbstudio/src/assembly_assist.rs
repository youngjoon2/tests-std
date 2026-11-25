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
};
use hbs_view_conversation::{AttachmentChoice, ConversationAction, ConversationPanel};
use hbs_view_review::ReviewPanel;
use hbs_workspace::{
    DocumentId, DocumentSnapshot, FileKind, PathUse, ReviewContext, SettingKey, SettingState,
    SettingValue, kind_of,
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

#[derive(Clone)]
struct Target {
    id: AttachmentId,
    doc: DocumentId,
    name: SharedString,
    device: Option<String>,
    kind: ReviewKind,
    chosen: bool,
    /// The keys the redacted copy leaves out, for its chip (FR-UXB-32); `None` when the
    /// document could not be read for them.
    hidden: Option<Arc<[SharedString]>>,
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
    fn choice(&self, revision: Option<hbs_text::Revision>) -> AttachmentChoice {
        AttachmentChoice {
            id: self.id,
            name: self.name.clone(),
            redacted: matches!(
                self.kind,
                ReviewKind::DutProfile | ReviewKind::RedactedBench
            ),
            selected: self.chosen,
            revision: revision.map(|rev| rev.to_string().into()),
            hidden: self.hidden.clone(),
        }
    }
}
#[derive(Clone)]
struct Attached {
    target: Target,
    base: Arc<DocumentSnapshot>,
    projection: Option<RedactedAttachment>,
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
    selected: Vec<Attached>,
    context: Option<ReviewContext>,
    editing: bool,
    rebasing: Vec<(DocumentId, hbs_text::Revision)>,
    /// The review and the request text the person was told a new request discards; sending
    /// that text again over that review sends it (FR-UXB-6).
    discard_warned: Option<(Arc<hbs_assist::ReviewSnapshot>, SharedString)>,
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
    pub(super) fn show_assist(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(shell) = self.shell.clone()
            && let Err(e) = shell.update(cx, |s, cx| s.activate_panel(id, true, w, cx))
        {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
    }
    pub(super) fn assist_events(&self, cx: &mut Context<Self>) -> Vec<Subscription> {
        let docs = self.models.documents.clone();
        let mut subs =
            vec![
                cx.subscribe(&docs, |s, _, event: &hbs_workspace::DocumentEvent, cx| {
                    if matches!(
                        event,
                        hbs_workspace::DocumentEvent::Changed { .. }
                            | hbs_workspace::DocumentEvent::Closed { .. }
                    ) {
                        s.refresh_review_revisions(cx);
                    }
                }),
            ];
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
                    Err(HostMessage::new(why))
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
                if let Some(shell) = self.shell.clone() {
                    let result = self.in_main_window(cx, |_, w, cx| {
                        shell.update(cx, |s, cx| s.activate_panel(REVIEW, true, w, cx))
                    });
                    if let Some(Err(e)) = result {
                        return Err(HostMessage::render(|lang| {
                            e.text_in(match lang {
                                hbs_assist::Language::English => hbs_ui::UiLanguage::English,
                                hbs_assist::Language::Korean => hbs_ui::UiLanguage::Korean,
                            })
                        }));
                    }
                }
            }
            ConversationAction::ChooseAttachments => self.choose_attachments(cx),
            ConversationAction::ToggleAttachment(id) => {
                let entry = self
                    .assist
                    .targets
                    .iter_mut()
                    .find(|t| t.id == *id)
                    .ok_or_else(|| {
                        HostMessage::new(Caption::new("Attachment expired", "첨부가 만료됨"))
                    })?;
                entry.chosen = !entry.chosen;
                self.refresh_chips(cx);
            }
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
        self.assist.targets.clear();
        self.assist.selected.clear();
        self.assist.context = None;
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
                let (peer, mut events, work) = Peer::start(
                    t.clone(),
                    line,
                    conversations,
                    knowledge_executable,
                    snapshot,
                );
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
    fn choose_attachments(&mut self, cx: &mut Context<Self>) {
        let Some(ticket) = self.assist.peer.as_ref().map(|p| p.ticket.clone()) else {
            return;
        };
        let docs = self.models.documents.read(cx);
        let entries: Vec<_> = docs
            .ids()
            .into_iter()
            .filter_map(|id| docs.snapshot(id))
            .filter_map(|doc| attach_kind(&doc.path).map(|k| (doc, k)))
            .collect();
        let work = cx.background_spawn(async move {
            let mut choices = Vec::new();
            let mut errors = Vec::new();
            // What a redacted copy leaves out, for the chip (FR-UXB-32).
            let hidden = |result: Result<Vec<String>, _>| -> Option<Arc<[SharedString]>> {
                result
                    .ok()
                    .map(|keys| keys.into_iter().map(SharedString::from).collect())
            };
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
                                choices.push((doc.id, k, format!("{name} · {d}"), Some(d), left));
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
                    choices.push((doc.id, k, name.to_owned(), None, left));
                }
            }
            (choices, errors)
        });
        cx.spawn(async move |this, cx| {
            let (choices, errors) = work.await;
            let _ = this.update(cx, |s, cx| {
                if !s.models.assist.read(cx).owns_session(&ticket) {
                    return;
                }
                for e in errors {
                    s.host_chat_notice(e, cx);
                }
                let mut targets = Vec::new();
                for (doc, kind, name, device, hidden) in choices {
                    if let Some(old) = s
                        .assist
                        .targets
                        .iter()
                        .find(|t| t.doc == doc && t.device == device)
                    {
                        targets.push(Target {
                            hidden,
                            ..old.clone()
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
                        doc,
                        kind,
                        device,
                        name: name.into(),
                        chosen: false,
                        hidden,
                    });
                }
                s.assist.targets = targets;
                s.refresh_chips(cx);
                if let Some(panel) = s.conversation_panel() {
                    let rows = s
                        .assist
                        .targets
                        .iter()
                        .map(|t| {
                            t.choice(
                                s.models
                                    .documents
                                    .read(cx)
                                    .snapshot(t.doc)
                                    .map(|d| d.revision),
                            )
                        })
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
    fn refresh_chips(&self, cx: &mut App) {
        if let Some(panel) = self.conversation_panel() {
            let list = self
                .assist
                .targets
                .iter()
                .filter(|t| t.chosen)
                .map(|t| {
                    let captured = self
                        .assist
                        .selected
                        .iter()
                        .find(|a| a.target.id == t.id)
                        .map(|a| a.base.revision);
                    let revision = captured.or_else(|| {
                        self.models
                            .documents
                            .read(cx)
                            .snapshot(t.doc)
                            .map(|d| d.revision)
                    });
                    t.choice(revision)
                })
                .collect();
            panel.update(cx, |p, cx| p.attachment_labels(list, cx));
        }
    }
    fn submit_chat(
        &mut self,
        text: SharedString,
        cx: &mut Context<Self>,
    ) -> Result<(), HostMessage> {
        // A new request starts the agent's copies from the documents again and replaces the
        // review: proposals not yet accepted would go without a word. The first send says so
        // and sends nothing; the same request sent again over the same review goes (FR-UXB-6).
        let review = self.models.assist.read(cx).review();
        let unreviewed = review.rows.iter().filter(|r| r.unit.is_some()).count();
        if unreviewed > 0
            && !self
                .assist
                .discard_warned
                .as_ref()
                .is_some_and(|(basis, said)| Arc::ptr_eq(basis, &review) && *said == text)
        {
            self.assist.discard_warned = Some((review, text));
            self.models.assist.update(cx, |m, cx| {
                m.host_note(
                    Caption::new("Unreviewed proposals remain", "검토하지 않은 제안이 남음"),
                    HostMessage::render(|lang| {
                        hbs_schema::human_format!(
                            lang,
                            "{unreviewed} proposed parts are not accepted yet. A new request discards them and starts from the documents. Review them first, or send the same request again to discard them.",
                            "아직 수락하지 않은 제안 조각 {unreviewed}개가 있습니다. 새 요청은 이 제안을 버리고 문서에서 다시 시작합니다. 먼저 검토하거나, 버리려면 같은 요청을 한 번 더 보내세요."
                        )
                    }),
                    cx,
                )
            });
            return Ok(());
        }
        self.assist.discard_warned = None;
        let context = self.review_context(cx)?;
        let model = self.models.assist.clone();
        let docs = self.models.documents.read(cx);
        let chosen = self
            .assist
            .targets
            .iter()
            .filter(|t| t.chosen)
            .map(|t| {
                docs.snapshot(t.doc).map(|d| (t.clone(), d)).ok_or_else(|| {
                    HostMessage::new(Caption::new("Document closed", "문서가 닫힘"))
                        .with_source(&t.name)
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let Some(turn) = model.update(cx, |m, cx| m.begin_prompt(text.clone(), cx)) else {
            return Ok(());
        };
        let work = cx.background_spawn(async move {
            let mut files = Vec::new();
            let mut selected = Vec::new();
            let mut names = CopyNames::default();
            for (t, base) in chosen {
                let projection = t
                    .project(&base.text)
                    .map_err(|e| hbs_assist::refusal_message(&e).with_source(&t.name))?;
                let document = projection
                    .as_ref()
                    .map_or_else(|| base.text.clone(), |p| p.copy().clone());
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
                let name = if t.device.is_some() {
                    format!("device-{}.bench.toml", t.id.0)
                } else {
                    names.unique(name, &base.path)
                };
                files.push(CopyAttachment {
                    id: t.id,
                    name,
                    revision: base.revision,
                    document,
                });
                selected.push(Attached {
                    target: t,
                    base,
                    projection,
                });
            }
            Ok::<_, HostMessage>((selected, files))
        });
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
                    return;
                }
                let result = prepared.and_then(|(selected, files)| {
                    s.send_chat(PeerCommand::Submit {
                        turn: turn.clone(),
                        text: text.to_string(),
                        files,
                    })?;
                    s.assist.selected = selected;
                    s.refresh_chips(cx);
                    s.assist.context = Some(context);
                    Ok(())
                });
                match result {
                    Ok(()) => {
                        if let Some(p) = s.conversation_panel() {
                            s.in_main_window(cx, |_, w, cx| {
                                p.update(cx, |p, cx| p.sent(&text, w, cx))
                            });
                        }
                    }
                    Err(e) => {
                        m.update(cx, |m, cx| m.failed_host_turn(&turn, e, cx));
                    }
                }
            });
        })
        .detach();
        Ok(())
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
                    self.notice(
                        NoticeLevel::Warning,
                        e.text(self.models.settings.read(cx).snapshot().language())
                            .to_owned(),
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
                m.update(cx, |m, cx| m.failed_host_turn(&turn, e, cx))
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
                    self.notice(
                        NoticeLevel::Warning,
                        reason.unavailable(self.models.settings.read(cx).snapshot().language()),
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

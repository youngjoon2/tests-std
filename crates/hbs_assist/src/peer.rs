//! One background driver per explicitly confirmed session. Commands do not carry
//! document handles, run controls, or executable capabilities.
use crate::{Caption, HostMessage, LaunchTicket, Line, Turn, acp};
use futures::{
    FutureExt, StreamExt,
    channel::mpsc,
    future::{self, BoxFuture},
};
pub use hbs_agent::conversation::TurnReport as CopyReport;
pub use hbs_agent::{Attachment as CopyAttachment, DocumentResult};
use hbs_agent::{
    Attachment, SessionPlaces,
    conversation::{
        CloseReport, ControlFailure, Conversation, Open, OpenControl, OpenError, OpenFailure, Step,
        TurnReport,
    },
};
pub use hbs_wire::knowledge::Snapshot as Knowledge;
use std::{path::PathBuf, sync::Arc};

pub enum PeerCommand {
    Submit {
        turn: Turn,
        text: String,
        files: Vec<Attachment>,
    },
    Decide {
        turn: Turn,
        token: acp::PermissionToken,
        decision: acp::Decision,
    },
    Cancel(Turn),
    Configure(String, String),
}
pub enum PeerEvent {
    Opened {
        session: String,
        options: Option<Vec<acp::ConfigOption>>,
    },
    Display(Option<Turn>, Box<acp::DisplayEvent>),
    Config(Option<Vec<acp::ConfigOption>>),
    Finished(Turn, Box<TurnReport>),
    TurnFailed(Turn, HostMessage),
    Notice(HostMessage),
    Closed(Vec<HostMessage>),
}
pub struct PeerEvents(mpsc::Receiver<PeerEvent>);
impl PeerEvents {
    pub async fn recv(&mut self) -> Option<PeerEvent> {
        self.0.next().await
    }
}
pub struct Peer {
    pub ticket: LaunchTicket,
    commands: mpsc::Sender<PeerCommand>,
}
impl Peer {
    fn input_error(full: bool) -> HostMessage {
        HostMessage::new(if full {
            Caption::new("Conversation input is busy", "대화 입력 처리 중")
        } else {
            Caption::new("Conversation input closed", "대화 입력이 닫힘")
        })
    }
    pub fn ready(&mut self) -> Result<(), HostMessage> {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match self.commands.poll_ready(&mut context) {
            std::task::Poll::Ready(result) => result.map_err(|e| Self::input_error(e.is_full())),
            std::task::Poll::Pending => Err(Self::input_error(true)),
        }
    }
    pub fn send(&mut self, request: PeerCommand) -> Result<(), HostMessage> {
        self.commands
            .try_send(request)
            .map_err(|e| Self::input_error(e.is_full()))
    }
    /// Contract 59 (6.1, 6.2): opens the conversation with the operation server
    /// `operate_program` (`hbs_control_mcp.exe` beside the installed engine, as the assembly's
    /// places name it) after the knowledge server. The peer makes the conversation's channel
    /// (`hbs_control_mcp::host::Channel`: the pipe and the ticket) once the conversation's
    /// folder is made, writes the ticket there through `Conversation::open_with_control` and
    /// gives the channel to the model through the returned [`crate::operate::Link`]
    /// ([`crate::Assist::attach_operations`]). When the server is not there or the channel or
    /// its ticket cannot be made, the link says why (`AI 조작 · 쓸 수 없음(이유)`) and the
    /// conversation opens with the knowledge server only; no other program stands in.
    pub fn start_with_control(
        ticket: LaunchTicket,
        line: Arc<Line>,
        root: PathBuf,
        knowledge_program: PathBuf,
        knowledge: Knowledge,
        operate_program: PathBuf,
    ) -> (
        Self,
        PeerEvents,
        BoxFuture<'static, ()>,
        crate::operate::Link,
    ) {
        let (link, operations) = crate::operate::Link::pair();
        let control = Control {
            program: operate_program,
            link,
        };
        let (tx, rx) = mpsc::channel(8);
        let (output, events) = mpsc::channel(16);
        let work = serve(
            line,
            root,
            knowledge_program,
            knowledge,
            control,
            rx,
            output,
        )
        .boxed();
        (
            Self {
                ticket,
                commands: tx,
            },
            PeerEvents(events),
            work,
            operations,
        )
    }
}

/// The operation server of a conversation and the link its channel goes through.
struct Control {
    program: PathBuf,
    link: crate::operate::link::LinkSender,
}

/// Why the conversation has no operation channel, in the words of `ux.md` 3
/// (`AI 조작 · 쓸 수 없음(이유)`): the server's file is not there.
fn no_server(program: &std::path::Path) -> HostMessage {
    let path = program.display().to_string();
    HostMessage::render(|lang| {
        hbs_schema::human_format!(lang, "no operation server {path}", "조작 서버 없음 {path}")
    })
}

/// `통로를 만들지 못함: {시스템의 글}` (`ux.md` 3), with the system's text and what the opening
/// left of the ticket.
fn could_not_make(reasons: &[HostMessage]) -> HostMessage {
    HostMessage::render(|lang| {
        let text = reasons
            .iter()
            .map(|reason| reason.text(lang))
            .collect::<Vec<_>>()
            .join(" · ");
        hbs_schema::human_format!(
            lang,
            "could not make the channel: {text}",
            "통로를 만들지 못함: {text}"
        )
    })
}

/// Opens the conversation with the operation server, or without it when the server or the
/// channel cannot be (contract 59, 6.1). The link gets the channel once the agent was started
/// with the server; it gets nothing when the conversation itself did not open.
async fn open_operating(
    options: impl Fn() -> Open,
    control: Control,
    ticket_path: &std::path::Path,
) -> Result<hbs_agent::conversation::Opening, OpenError> {
    let Control { program, link } = control;
    let made = hbs_control_mcp::host::Channel::open()
        .map_err(|error| {
            vec![HostMessage::render(|lang| {
                crate::operate::link::channel_error_in(lang, &error)
            })]
        })
        .and_then(|(channel, ticket)| {
            // The channel's own ticket is of the form the codec writes; its refusal is told
            // by the codec's words.
            ticket
                .encode()
                .map(|bytes| (channel, bytes))
                .map_err(|cause| {
                    vec![HostMessage::render(|lang| {
                        crate::operate::link::codec_text_in(lang, &cause)
                    })]
                })
        });
    let (channel, bytes) = match made {
        Ok(made) => made,
        Err(reasons) => {
            link.send(Err(could_not_make(&reasons)));
            return Conversation::open(options()).await;
        }
    };
    let opened = Conversation::open_with_control(
        options(),
        OpenControl {
            executable: program.clone(),
            ticket_path: ticket_path.to_owned(),
            ticket: bytes,
        },
    )
    .await;
    match opened {
        Ok(opening) => {
            link.send(Ok(channel));
            Ok(opening)
        }
        Err(OpenError {
            cause: OpenFailure::Control(failure),
            cleanup: report,
        }) => {
            let reason = match &failure {
                ControlFailure::Executable(_) => no_server(&program),
                ControlFailure::Ticket(error) => {
                    let mut reasons = vec![workspace_error(error)];
                    reasons.extend(cleanup(&report));
                    could_not_make(&reasons)
                }
            };
            // Its pipe is closed here: the conversation opens without it.
            drop(channel);
            link.send(Err(reason));
            Conversation::open(options()).await
        }
        Err(error) => Err(error),
    }
}

type Rx = mpsc::Receiver<PeerCommand>;
type Tx = mpsc::Sender<PeerEvent>;
async fn emit(output: &mut Tx, event: PeerEvent) -> bool {
    future::poll_fn(|cx| output.poll_ready(cx)).await.is_ok() && output.try_send(event).is_ok()
}
pub fn workspace_error(error: &hbs_agent::WorkspaceError) -> HostMessage {
    HostMessage::detail_in(workspace_label(error), |lang| workspace_raw(error, lang))
}
/// The caption of a conversation workspace's error.
pub(crate) fn workspace_label(error: &hbs_agent::WorkspaceError) -> Caption {
    use hbs_agent::WorkspaceErrorKind::*;
    match &error.kind {
        InvalidRoot | InvalidName => Caption::new("Invalid workspace path", "작업 폴더 경로 오류"),
        DuplicateName | DuplicateDocument(_) => {
            Caption::new("Duplicate attachment", "첨부가 중복됨")
        }
        NotEmpty => Caption::new("Directory contains files", "폴더가 비어 있지 않음"),
        Link => Caption::new("Linked file or directory", "링크된 파일 또는 폴더"),
        NotDirectory => Caption::new("Path is not a directory", "폴더 경로가 아님"),
        NotFile => Caption::new("Path is not a file", "파일 경로가 아님"),
        NotOwned => Caption::new("Directory ownership changed", "폴더의 소유 표지가 바뀜"),
        CleanupIncomplete => {
            Caption::new("Directory cleanup incomplete", "폴더 정리를 마치지 못함")
        }
        Io(_) => Caption::new("Workspace I/O error", "작업 폴더 입출력 오류"),
    }
}
/// The words after the caption of a conversation workspace's error in `lang`: its path, and for
/// a failed step ` · ` and its cause (`io_cause_in`: the system's text, or `시스템의 글 없음` for
/// an error no system gave, judgment J85).
pub(crate) fn workspace_raw(error: &hbs_agent::WorkspaceError, lang: crate::Language) -> String {
    match &error.kind {
        hbs_agent::WorkspaceErrorKind::Io(failure) => format!(
            "{} · {}",
            error.path.display(),
            crate::host_message::io_cause_in(lang, failure)
        ),
        _ => error.path.display().to_string(),
    }
}
pub fn resync_error(error: &hbs_agent::ResyncError) -> HostMessage {
    use hbs_agent::ResyncErrorKind as Kind;
    let caption = match &error.kind {
        Kind::Directory => Caption::new("Attachment path is a directory", "첨부 경로가 폴더임"),
        Kind::Occupied => Caption::new("Attachment path is occupied", "첨부 경로가 이미 사용 중"),
        Kind::Changed => Caption::new("Attachment changed", "첨부가 바뀜"),
        Kind::Other => Caption::new("Unsupported attachment entry", "지원하지 않는 첨부 항목"),
        Kind::Workspace(kind) => {
            return workspace_error(&hbs_agent::WorkspaceError {
                path: error.path.clone(),
                kind: kind.clone(),
            });
        }
    };
    HostMessage::detail(caption, &error.path.display().to_string())
}
pub fn extra_messages(group: &hbs_agent::conversation::ExtraGroup) -> Vec<HostMessage> {
    use hbs_agent::EntryKind;
    let mut messages = Vec::new();
    for entry in &group.entries {
        let label = match entry.kind {
            EntryKind::File => Caption::new("File", "파일"),
            EntryKind::Directory => Caption::new("Directory", "폴더"),
            EntryKind::Link => Caption::new("Link", "링크"),
            EntryKind::Other => Caption::new("Other entry", "기타 항목"),
        };
        let path = group.path.display().to_string();
        let size = entry.size;
        messages.push(HostMessage::detail_in(label, |lang| match size {
            Some(bytes) => format!("{path} · {}", hbs_schema::byte_size(lang, bytes)),
            None => path.clone(),
        }));
    }
    messages.extend(group.errors.iter().map(workspace_error));
    messages.extend(group.preparation_failure.iter().map(resync_error));
    messages
}
pub fn collected_proposal(
    document: DocumentResult,
) -> Result<Option<crate::Proposal>, crate::proposal::ReviewRefusal> {
    use crate::proposal::ReviewRefusal;
    let (label, raw) = match document {
        DocumentResult::InvalidUtf8 { size, excerpt } => {
            return Err(ReviewRefusal::CopyNotUtf8 { size, excerpt });
        }
        DocumentResult::Missing => (Caption::new("Copy missing", "사본 없음"), String::new()),
        DocumentResult::TooLarge { size, limit } => {
            return Err(ReviewRefusal::CopyTooLarge { size, limit });
        }
        // Its words may hold a fixed word of each language (`시스템의 글 없음`): the refusal
        // keeps the error, and its words are made in the language they are shown in.
        DocumentResult::Unreadable(e) => return Err(ReviewRefusal::Workspace(Box::new(e))),
        DocumentResult::Unchanged => return Ok(None),
        DocumentResult::Proposal(proposal) => return Ok(Some(proposal)),
    };
    Err(ReviewRefusal::Explained(label, raw))
}
fn cleanup(report: &CloseReport) -> Vec<HostMessage> {
    let mut errors = Vec::new();
    macro_rules! check {
        ($step:expr,$path:expr,$error:expr) => {
            match &$step {
                Step::Finished(Err(e)) => errors.push(($error)(e)),
                Step::ProcessNotReaped => errors.push(HostMessage::detail(
                    Caption::new(
                        "Process reclamation unconfirmed",
                        "프로세스 회수를 확인하지 못함",
                    ),
                    &$path.display().to_string(),
                )),
                _ => {}
            }
        };
    }
    check!(report.process, report.workspace_path, |_: &acp::Error| {
        HostMessage::detail(
            Caption::new("Process cleanup failed", "프로세스 정리 실패"),
            &report.workspace_path.display().to_string(),
        )
    });
    check!(report.preparation, report.workspace_path, workspace_error);
    check!(
        report.workspace,
        report.workspace_path,
        |e: &hbs_agent::CleanupError| workspace_error(&e.cause)
    );
    check!(report.snapshot, report.snapshot_path, workspace_error);
    if let Some(ticket) = &report.ticket_path {
        check!(report.ticket, ticket, workspace_error);
    }
    errors
}
fn turn_error(error: hbs_agent::conversation::TurnStartError) -> HostMessage {
    use hbs_agent::conversation::TurnStartError::*;
    HostMessage::new(match error {
        TurnInProgress => Caption::new("A turn is in progress", "턴 진행 중"),
        NoPendingTurn => Caption::new("No pending turn", "대기 중인 턴 없음"),
        ConversationUnavailable => Caption::new("Conversation unavailable", "대화를 쓸 수 없음"),
    })
}
pub fn acp_message(error: &acp::Error) -> HostMessage {
    use acp::ErrorKind as K;
    let caption = match &error.kind {
        K::Transport(_) => Caption::new("Agent transport failed", "에이전트 통신 실패"),
        K::NoResponse(_) => Caption::new("Agent did not respond", "에이전트 응답 없음"),
        K::Rejected {
            authentication_required: true,
            ..
        } => Caption::new("Vendor CLI login required", "벤더 CLI에서 로그인 필요"),
        K::Rejected { .. } => Caption::new("Agent refused the request", "에이전트가 요청을 거부함"),
        K::VersionMismatch { .. } => {
            Caption::new("Incompatible ACP version", "호환되지 않는 ACP 판")
        }
        K::Invalid(_) | K::InvalidSessionOptions(_) | K::InvalidPrompt { .. } => {
            Caption::new("Invalid ACP data", "ACP 자료 오류")
        }
        K::WorkspaceNotUnicode => Caption::new(
            "Workspace path is not Unicode",
            "작업 폴더 경로가 유니코드가 아님",
        ),
        K::LaunchNotConfirmed => Caption::new("Launch confirmation required", "띄우기 확인 필요"),
        K::WrongPhase => Caption::new(
            "Request unavailable at this stage",
            "현재 단계에서 쓸 수 없는 요청",
        ),
        K::TurnInProgress => Caption::new("A turn is in progress", "턴 진행 중"),
        K::AlreadyCancelled => Caption::new("Cancellation already requested", "이미 취소를 요청함"),
        K::PermissionNotPending => {
            Caption::new("No pending permission request", "대기 중인 권한 요청 없음")
        }
        K::OptionNotSelectable => Caption::new("Option cannot be selected", "선택할 수 없는 항목"),
    };
    let raw = error.message.as_ref().map_or("", |message| message.raw());
    // The transport's fault and the end that took the answer, in `hbs_rpc`'s words of them
    // (`said`, package FU3-KIT K6), then the incoming message if there is one.
    let words = match &error.kind {
        K::Transport(fault) => HostMessage::transport(caption, fault),
        K::NoResponse(reason) => HostMessage::render(|lang| {
            format!("{} · {}", lang.text(caption), reason.said(lang.labels()))
        }),
        _ => return HostMessage::detail(caption, raw),
    };
    if raw.is_empty() {
        words
    } else {
        HostMessage::render(|lang| format!("{} · {raw}", words.text(lang)))
    }
}
fn failed(error: OpenError, line: &Line) -> (bool, Vec<HostMessage>) {
    let reaped = !matches!(
        error.cleanup.process,
        Step::Finished(Err(_)) | Step::ProcessNotReaped
    );
    let mut reasons = vec![];
    let cause = match &error.cause {
        OpenFailure::Closed => None,
        OpenFailure::ConfirmationRequired => Some(HostMessage::new(Caption::new(
            "Launch confirmation required",
            "띄우기 확인 필요",
        ))),
        OpenFailure::KnowledgeExecutable(e)
        | OpenFailure::Workspace(e)
        | OpenFailure::Snapshot(e)
        | OpenFailure::Control(ControlFailure::Executable(e) | ControlFailure::Ticket(e)) => {
            Some(workspace_error(e))
        }
        OpenFailure::SnapshotEncoding(_) => Some(HostMessage::new(Caption::new(
            "Could not encode the knowledge snapshot",
            "지식 스냅샷을 기록할 수 없음",
        ))),
        OpenFailure::Acp(e)
            if matches!(
                e.kind,
                acp::ErrorKind::Rejected {
                    authentication_required: true,
                    ..
                }
            ) =>
        {
            Some(HostMessage::login(
                line.details.agent,
                line.details.login.dedicated_home.as_deref(),
            ))
        }
        OpenFailure::Acp(e) => Some(acp_message(e)),
    };
    reasons.extend(cause);
    reasons.extend(cleanup(&error.cleanup));
    (reaped, reasons)
}
async fn serve(
    line: Arc<Line>,
    root: PathBuf,
    knowledge_program: PathBuf,
    knowledge: Knowledge,
    control: Control,
    mut commands: Rx,
    mut events: Tx,
) {
    if let Err(e) = line.check_home(true) {
        emit(&mut events, PeerEvent::Closed(vec![workspace_error(&e)])).await;
        return;
    }
    let places = match SessionPlaces::allocate(&root) {
        Ok(p) => p,
        Err(e) => {
            emit(
                &mut events,
                PeerEvent::Closed(e.iter().map(workspace_error).collect()),
            )
            .await;
            return;
        }
    };
    let options = || Open {
        launch: acp::Launch {
            executable: line.executable.clone(),
            args: line.args.clone(),
            environment: line.environment.clone(),
            workspace: places.edits.clone(),
            confirmation: Some(acp::LaunchConfirmation::UserConfirmedMcpInheritance),
        },
        knowledge_executable: knowledge_program.clone(),
        snapshot_path: places.snapshot.clone(),
        snapshot: knowledge.clone(),
        meta: line.meta.clone(),
    };
    let opened = open_operating(options, control, &places.ticket).await;
    let result = match opened {
        Err(e) => failed(e, &line),
        Ok(opening) => {
            let mut transport = opening.events.fuse();
            let mut done = opening.completion.fuse();
            let mut abort = Some(opening.abort);
            let result = loop {
                futures::select_biased! {
                    opt=commands.next().fuse()=>if abort.is_some(){
                        if opt.is_none(){if let Some(stop)=abort.take(){let _=stop.send(());}break done.await;}
                        emit(&mut events,PeerEvent::Notice(HostMessage::new(Caption::new("Session is opening","세션을 여는 중")))).await;
                    },
                    event=transport.select_next_some()=>{if !display(&mut events,None,event).await {if let Some(stop)=abort.take(){let _=stop.send(());}break done.await;}},
                    session=done=>break session,
                }
            };
            match result {
                Err(e) => failed(e, &line),
                Ok(mut conversation) => {
                    if emit(
                        &mut events,
                        PeerEvent::Opened {
                            session: conversation.session.id.clone(),
                            options: conversation.configuration(),
                        },
                    )
                    .await
                    {
                        idle(
                            &mut conversation,
                            &mut transport,
                            &mut commands,
                            &mut events,
                        )
                        .await;
                    }
                    let report = conversation.close().await;
                    (
                        matches!(report.process, Step::Finished(Ok(_))),
                        cleanup(&report),
                    )
                }
            }
        }
    };
    let (reaped, mut details) = result;
    if reaped {
        details.extend(places.cleanup().iter().map(workspace_error));
    }
    emit(&mut events, PeerEvent::Closed(details)).await;
}
type Transport = futures::stream::Fuse<acp::Events>;
async fn display(events: &mut Tx, turn: Option<&Turn>, event: acp::Event) -> bool {
    emit(
        events,
        PeerEvent::Display(
            turn.cloned(),
            Box::new(acp::DisplayEvent::decode(Arc::new(event))),
        ),
    )
    .await
}
async fn idle(c: &mut Conversation, transport: &mut Transport, commands: &mut Rx, events: &mut Tx) {
    loop {
        futures::select_biased! {
            command=commands.next().fuse()=>match command{
                None=>return,
                Some(PeerCommand::Submit{turn,text,files})=>{
                    let block=match hbs_agent::conversation::text_block(&text){Ok(b)=>b,Err(e)=>{emit(events,PeerEvent::TurnFailed(turn,HostMessage::detail(Caption::new("Cannot encode prompt","요청을 기록할 수 없음"), &e))).await;continue;}};
                    match c.turn(files,&[block]){
                        Ok(active)=>if !drive_turn(active,&turn,transport,commands,events).await{return;},
                        Err(e)=>{emit(events,PeerEvent::TurnFailed(turn,turn_error(e))).await;}
                    }
                }
                Some(PeerCommand::Configure(id,value))=>{
                    let reply=c.set_config(&id,&value).fuse();futures::pin_mut!(reply);
                    loop{futures::select_biased!{
                        command=commands.next().fuse()=>match command {
                            None=>return,
                            Some(PeerCommand::Submit{turn,..})=>{emit(events,PeerEvent::TurnFailed(turn,HostMessage::new(Caption::new("Waiting for the configuration response","설정 응답을 기다리는 중")))).await;},
                            Some(_)=>{emit(events,PeerEvent::Notice(HostMessage::new(Caption::new("Waiting for the configuration response","설정 응답을 기다리는 중")))).await;},
                        },
                        event=transport.select_next_some()=>if !display(events,None,event).await{return;},
                        result=reply=>{match result{Ok(config)=>{emit(events,PeerEvent::Config(config)).await;},Err(e)=>{emit(events,PeerEvent::Notice(acp_message(&e))).await;}}break;}
                    }}
                }
                Some(_)=>{emit(events,PeerEvent::Notice(HostMessage::new(Caption::new("The turn has ended","턴이 끝남")))).await;}
            },
            event=transport.next().fuse()=>match event{Some(event)=>if !display(events,None,event).await{return;},None=>{emit(events,PeerEvent::Notice(HostMessage::new(Caption::new("Agent output ended","에이전트 출력이 끝남")))).await;return;}},
        }
    }
}
async fn drive_turn(
    mut active: hbs_agent::conversation::Turn<'_>,
    turn: &Turn,
    transport: &mut Transport,
    commands: &mut Rx,
    events: &mut Tx,
) -> bool {
    loop {
        futures::select_biased! {
            command=commands.next().fuse()=>match command{
                None=>return false,
                Some(PeerCommand::Cancel(t)) if turn.same(&t)=>{
                    let result=match active.cancel(){Ok(reply)=>reply.await.notification.map_err(|fault|HostMessage::transport(Caption::new("Control message delivery failed","제어 메시지를 보내지 못함"), &fault)),Err(e)=>Err(acp_message(&e))};
                    if let Err(e)=result{emit(events,PeerEvent::Notice(e)).await;}
                }
                Some(PeerCommand::Decide{turn:t,token,decision}) if turn.same(&t)=>{
                    let result=match active.decide(token,decision){
                        Ok(reply)=>match reply.await{acp::DecisionResult::Replied(r)=>r.written,acp::DecisionResult::NoRejectOption(c)=>c.notification}.map_err(|fault|HostMessage::transport(Caption::new("Control message delivery failed","제어 메시지를 보내지 못함"), &fault)),Err(e)=>Err(acp_message(&e))};
                    if let Err(e)=result{emit(events,PeerEvent::Notice(e)).await;}
                }
                Some(_)=>{emit(events,PeerEvent::Notice(HostMessage::new(Caption::new("Request does not belong to this turn","이 턴에 속하지 않는 요청")))).await;}
            },
            event=transport.select_next_some()=>if !display(events,Some(turn),event).await{return false;},
            result=(&mut active).fuse()=>{return match result{
                Ok(report)=>{let usable=report.usable;emit(events,PeerEvent::Finished(turn.clone(),Box::new(report))).await && usable},
                Err(e)=>{emit(events,PeerEvent::TurnFailed(turn.clone(),turn_error(e))).await;false}
            };}
        }
    }
}

#[cfg(test)]
mod display_tests {
    use super::*;
    use hbs_agent::{
        EntryKind, ExtraEntry, ResyncError, ResyncErrorKind, WorkspaceError, WorkspaceErrorKind,
    };
    #[test]
    fn a_full_or_closed_conversation_keeps_its_own_reason_in_both_languages() {
        let (commands, receiver) = futures::channel::mpsc::channel(0);
        let mut peer = Peer {
            ticket: crate::LaunchTicket(Arc::new(()), "example"),
            commands,
        };
        peer.ready().unwrap();
        peer.send(PeerCommand::Configure("example".into(), "0".into()))
            .unwrap();
        let full = peer.ready().unwrap_err();
        assert_eq!(
            full.text(crate::Language::English),
            "Conversation input is busy"
        );
        assert_eq!(full.text(crate::Language::Korean), "대화 입력 처리 중");
        drop(receiver);
        let closed = peer
            .send(PeerCommand::Configure("example".into(), "1".into()))
            .unwrap_err();
        assert_eq!(
            closed.text(crate::Language::English),
            "Conversation input closed"
        );
        assert_eq!(closed.text(crate::Language::Korean), "대화 입력이 닫힘");
    }
    #[test]
    fn copy_notes_show_the_path_zero_length_and_each_failure_in_both_languages() {
        let path = PathBuf::from("example.txt");
        let group = hbs_agent::conversation::ExtraGroup {
            path: path.clone(),
            entries: vec![ExtraEntry {
                relative_path: path.clone(),
                kind: EntryKind::File,
                size: Some(0),
            }],
            errors: vec![WorkspaceError {
                path: path.clone(),
                kind: WorkspaceErrorKind::Link,
            }],
            preparation_failure: Some(ResyncError {
                path: path.clone(),
                kind: ResyncErrorKind::Changed,
            }),
        };
        let notes = extra_messages(&group);
        for (lang, expected) in [
            (
                crate::Language::English,
                [
                    "File · example.txt · 0 bytes",
                    "Linked file or directory · example.txt",
                    "Attachment changed · example.txt",
                ],
            ),
            (
                crate::Language::Korean,
                [
                    "파일 · example.txt · 0바이트",
                    "링크된 파일 또는 폴더 · example.txt",
                    "첨부가 바뀜 · example.txt",
                ],
            ),
        ] {
            assert_eq!(
                notes.iter().map(|n| n.text(lang)).collect::<Vec<_>>(),
                expected
            );
        }
        let bad = collected_proposal(DocumentResult::InvalidUtf8 {
            size: 3,
            excerpt: vec![0xFF, 0],
        })
        .unwrap_err();
        let shown = crate::refusal_message(&bad);
        assert_eq!(
            shown.text(crate::Language::English),
            "Invalid UTF-8 · 3 bytes · FF 00"
        );
        assert_eq!(
            shown.text(crate::Language::Korean),
            "UTF-8 오류 · 3바이트 · FF 00"
        );
        let key = crate::proposal::ReviewRefusal::ProtectedKey(vec!["DUT".into(), "사용자".into()]);
        let shown = crate::refusal_message(&key).with_source("EXAMPLE");
        assert_eq!(
            shown.text(crate::Language::English),
            "EXAMPLE · Protected profile key · DUT.사용자"
        );
        assert_eq!(
            shown.text(crate::Language::Korean),
            "EXAMPLE · 보호된 프로필 키 · DUT.사용자"
        );
    }

    /// Judgment J85 (package BB3-FIX-TAIL N4): a conversation workspace's failed step says the
    /// system's text when the system gave the error, and `시스템의 글 없음` in each language when
    /// it did not (the standard library's or this app's English), in the conversation's notes
    /// and in an unreadable copy's review row alike. Catches the error's own English (`entity
    /// not found`, an app's words) said where the system's text belongs, and the fixed word in
    /// one language only.
    /// Package UXR-L3 (`ux.md` 13.2): a size is its bytes in each language's form, `1 byte` at
    /// one, in the review row of a copy that is not UTF-8 or over the limit and in the left
    /// entries of a workspace. Catches a bare `{n} B` back, `1 bytes`, and one language's form
    /// in both.
    #[test]
    fn sizes_are_said_in_the_words_of_each_language() {
        use crate::Language::{English, Korean};
        let said = |document| {
            let row = crate::refusal_message(&collected_proposal(document).unwrap_err());
            [English, Korean].map(|lang| row.text(lang).to_owned())
        };
        assert_eq!(
            said(DocumentResult::TooLarge { size: 1, limit: 2 }),
            [
                "Copy exceeds size limit · 1 byte · limit 2 bytes",
                "사본 크기가 한도를 넘음 · 1바이트 · 한도 2바이트",
            ]
        );
        assert_eq!(
            said(DocumentResult::InvalidUtf8 {
                size: 3,
                excerpt: vec![0xff, 0x01],
            }),
            [
                "Invalid UTF-8 · 3 bytes · FF 01",
                "UTF-8 오류 · 3바이트 · FF 01"
            ]
        );
        let group = hbs_agent::conversation::ExtraGroup {
            path: PathBuf::from("left.txt"),
            entries: vec![hbs_agent::ExtraEntry {
                relative_path: PathBuf::from("left.txt"),
                kind: hbs_agent::EntryKind::File,
                size: Some(1),
            }],
            errors: Vec::new(),
            preparation_failure: None,
        };
        let left = extra_messages(&group);
        assert_eq!(
            [English, Korean].map(|lang| left[0].text(lang).to_owned()),
            ["File · left.txt · 1 byte", "파일 · left.txt · 1바이트"]
        );
    }

    #[test]
    fn a_workspace_failure_says_the_systems_text_or_no_system_text() {
        let path = PathBuf::from("example.txt");
        let io = |error: std::io::Error| WorkspaceError {
            path: path.clone(),
            kind: WorkspaceErrorKind::Io(error.into()),
        };
        let words = |error: &WorkspaceError| {
            let note = workspace_error(error);
            let row = crate::refusal_message(
                &collected_proposal(DocumentResult::Unreadable(error.clone())).unwrap_err(),
            );
            [crate::Language::English, crate::Language::Korean].map(|lang| {
                assert_eq!(note.text(lang), row.text(lang));
                note.text(lang).to_owned()
            })
        };
        let system = std::io::Error::from_raw_os_error(5).to_string();
        assert_eq!(
            words(&io(std::io::Error::from_raw_os_error(5))),
            [
                format!("Workspace I/O error · example.txt · OS raw text: {system}"),
                format!("작업 폴더 입출력 오류 · example.txt · 운영체제 원문: {system}"),
            ]
        );
        let rust = std::io::Error::from(std::io::ErrorKind::NotFound);
        let rust_text = rust.to_string();
        for error in [rust, std::io::Error::other("EXAMPLE words of the app")] {
            let said = words(&io(error));
            assert_eq!(
                said,
                [
                    "Workspace I/O error · example.txt · No system text",
                    "작업 폴더 입출력 오류 · example.txt · 시스템의 글 없음",
                ]
            );
            for text in said {
                assert!(
                    !text.contains(&rust_text) && !text.contains("EXAMPLE words"),
                    "{text}"
                );
            }
        }
        let link = WorkspaceError {
            path: path.clone(),
            kind: WorkspaceErrorKind::Link,
        };
        assert_eq!(
            words(&link),
            [
                "Linked file or directory · example.txt",
                "링크된 파일 또는 폴더 · example.txt"
            ]
        );
    }
}

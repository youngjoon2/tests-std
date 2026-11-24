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
    conversation::{CloseReport, Conversation, Open, OpenError, OpenFailure, Step, TurnReport},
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
    TurnFailed(Turn, String),
    Notice(String),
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
    pub fn ready(&mut self) -> Result<(), String> {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match self.commands.poll_ready(&mut context) {
            std::task::Poll::Ready(result) => result.map_err(|e| e.to_string()),
            std::task::Poll::Pending => Err("Conversation input is busy".into()),
        }
    }
    pub fn send(&mut self, request: PeerCommand) -> Result<(), String> {
        self.commands.try_send(request).map_err(|e| e.to_string())
    }
    pub fn start(
        ticket: LaunchTicket,
        line: Arc<Line>,
        root: PathBuf,
        knowledge_program: PathBuf,
        knowledge: Knowledge,
    ) -> (Self, PeerEvents, BoxFuture<'static, ()>) {
        let (tx, rx) = mpsc::channel(8);
        let (output, events) = mpsc::channel(16);
        let work = serve(line, root, knowledge_program, knowledge, rx, output).boxed();
        (
            Self {
                ticket,
                commands: tx,
            },
            PeerEvents(events),
            work,
        )
    }
}
type Rx = mpsc::Receiver<PeerCommand>;
type Tx = mpsc::Sender<PeerEvent>;
async fn emit(output: &mut Tx, event: PeerEvent) -> bool {
    future::poll_fn(|cx| output.poll_ready(cx)).await.is_ok() && output.try_send(event).is_ok()
}
fn workspace_error(error: &hbs_agent::WorkspaceError) -> HostMessage {
    use hbs_agent::WorkspaceErrorKind::*;
    let label = match &error.kind {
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
        Io(e) => {
            return HostMessage::detail(
                Caption::new("Workspace I/O error", "작업 폴더 입출력 오류"),
                &format!("{} · {}", error.path.display(), e.message),
            );
        }
    };
    HostMessage::detail(label, &error.path.display().to_string())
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
    errors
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
        | OpenFailure::Snapshot(e) => Some(workspace_error(e)),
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
        OpenFailure::Acp(e) => {
            let cause = match &e.kind {
                acp::ErrorKind::VersionMismatch { .. } => {
                    Caption::new("Incompatible ACP version", "ACP 판이 맞지 않음")
                }
                acp::ErrorKind::NoResponse(_) => {
                    Caption::new("Agent response ended", "에이전트 응답이 끊김")
                }
                acp::ErrorKind::Transport(_) => {
                    Caption::new("Agent transport failed", "에이전트 통신 실패")
                }
                _ => Caption::new("Agent session request failed", "에이전트 세션 요청 실패"),
            };
            let raw = e.message.as_ref().map_or("", |msg| msg.raw());
            Some(HostMessage::detail(cause, raw))
        }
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
    let options = Open {
        launch: acp::Launch {
            executable: line.executable.clone(),
            args: line.args.clone(),
            environment: line.environment.clone(),
            workspace: places.edits.clone(),
            confirmation: Some(acp::LaunchConfirmation::UserConfirmedMcpInheritance),
        },
        knowledge_executable: knowledge_program,
        snapshot_path: places.snapshot.clone(),
        snapshot: knowledge,
        meta: line.meta.clone(),
    };
    let result = match Conversation::open(options).await {
        Err(e) => failed(e, &line),
        Ok(opening) => {
            let mut transport = opening.events.fuse();
            let mut done = opening.completion.fuse();
            let mut abort = Some(opening.abort);
            let result = loop {
                futures::select_biased! {
                    opt=commands.next().fuse()=>if abort.is_some(){
                        if opt.is_none(){if let Some(stop)=abort.take(){let _=stop.send(());}break done.await;}
                        emit(&mut events,PeerEvent::Notice("Session is opening".into())).await;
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
                    let block=match hbs_agent::conversation::text_block(&text){Ok(b)=>b,Err(e)=>{emit(events,PeerEvent::TurnFailed(turn,e)).await;continue;}};
                    match c.turn(files,&[block]){
                        Ok(active)=>if !drive_turn(active,&turn,transport,commands,events).await{return;},
                        Err(e)=>{emit(events,PeerEvent::TurnFailed(turn,e.to_string())).await;}
                    }
                }
                Some(PeerCommand::Configure(id,value))=>{
                    let reply=c.set_config(&id,&value).fuse();futures::pin_mut!(reply);
                    loop{futures::select_biased!{
                        command=commands.next().fuse()=>match command {
                            None=>return,
                            Some(PeerCommand::Submit{turn,..})=>{emit(events,PeerEvent::TurnFailed(turn,"Waiting for the configuration response".into())).await;},
                            Some(_)=>{emit(events,PeerEvent::Notice("Waiting for the configuration response".into())).await;},
                        },
                        event=transport.select_next_some()=>if !display(events,None,event).await{return;},
                        result=reply=>{match result{Ok(config)=>{emit(events,PeerEvent::Config(config)).await;},Err(e)=>{emit(events,PeerEvent::Notice(e.to_string())).await;}}break;}
                    }}
                }
                Some(_)=>{emit(events,PeerEvent::Notice("The turn has ended".into())).await;}
            },
            event=transport.next().fuse()=>match event{Some(event)=>if !display(events,None,event).await{return;},None=>{emit(events,PeerEvent::Notice("Agent output ended".into())).await;return;}},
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
                    let result=match active.cancel(){Ok(reply)=>reply.await.notification.map_err(|e|e.to_string()),Err(e)=>Err(e.to_string())};
                    if let Err(e)=result{emit(events,PeerEvent::Notice(e)).await;}
                }
                Some(PeerCommand::Decide{turn:t,token,decision}) if turn.same(&t)=>{
                    let result=match active.decide(token,decision){
                        Ok(reply)=>match reply.await{acp::DecisionResult::Replied(r)=>r.written,acp::DecisionResult::NoRejectOption(c)=>c.notification}.map_err(|e|e.to_string()),Err(e)=>Err(e.to_string())};
                    if let Err(e)=result{emit(events,PeerEvent::Notice(e)).await;}
                }
                Some(_)=>{emit(events,PeerEvent::Notice("Request does not belong to this turn".into())).await;}
            },
            event=transport.select_next_some()=>if !display(events,Some(turn),event).await{return false;},
            result=(&mut active).fuse()=>{return match result{
                Ok(report)=>{let usable=report.usable;emit(events,PeerEvent::Finished(turn.clone(),Box::new(report))).await && usable},
                Err(e)=>{emit(events,PeerEvent::TurnFailed(turn.clone(),e.to_string())).await;false}
            };}
        }
    }
}

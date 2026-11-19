//! Local RESULT actions have independent availability and publication. They do
//! not enter the remote-action scheduler or infer a path from run artifacts.
use super::*;
use crate::run::ResultRequestError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultAction {
    Select,
    Reread,
    Relink,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultRejectionKind {
    ServiceNotOpen,
    MissingRun,
    NotChosen,
    NoReadBytes,
    Superseded,
    WrongModel,
    ServiceClosed,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultRejection {
    pub kind: ResultRejectionKind,
    pub description: String,
    pub original: Option<ResultRequestError>,
}
impl From<ResultRequestError> for ResultRejection {
    fn from(error: ResultRequestError) -> Self {
        let kind = match error {
            ResultRequestError::MissingRun(_) => ResultRejectionKind::MissingRun,
            ResultRequestError::NotChosen(_) => ResultRejectionKind::NotChosen,
            ResultRequestError::NoReadBytes(_) => ResultRejectionKind::NoReadBytes,
            ResultRequestError::Superseded => ResultRejectionKind::Superseded,
            ResultRequestError::WrongModel => ResultRejectionKind::WrongModel,
            ResultRequestError::ServiceClosed => ResultRejectionKind::ServiceClosed,
        };
        Self {
            kind,
            description: error.to_string(),
            original: Some(error),
        }
    }
}
impl std::fmt::Display for ResultRejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.description)
    }
}
impl std::error::Error for ResultRejection {}
pub type ResultAvailability = Result<(), ResultRejection>;

#[derive(Clone, Debug)]
pub struct ResultActions {
    pub id: RunId,
    pub select: ResultAvailability,
    pub reread: ResultAvailability,
    pub relink: ResultAvailability,
}
#[derive(Clone, Debug)]
pub struct ResultRequestId(Arc<()>);
impl PartialEq for ResultRequestId {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ResultRequestId {}
#[derive(Clone, Debug)]
pub enum ResultActionState {
    Waiting,
    Applied,
    Rejected(ResultRejection),
}
#[derive(Clone, Debug)]
pub struct ResultActionView {
    pub request: ResultRequestId,
    pub id: RunId,
    pub action: ResultAction,
    pub state: ResultActionState,
    pub description: String,
}
#[derive(Clone, Debug)]
pub struct ResultControlSnapshot {
    pub service: ResultAvailability,
    pub records: Vec<ResultActions>,
    /// Pending actions and outcomes since the last explicit RESULT action.
    pub operations: Vec<ResultActionView>,
    missing: ResultRejection,
}
impl ResultControlSnapshot {
    /// Missing/forgotten records and an unopened service have prepared reasons.
    pub fn record(&self, id: RunId) -> Result<&ResultActions, &ResultRejection> {
        self.service.as_ref()?;
        self.records
            .iter()
            .find(|r| r.id == id)
            .ok_or(&self.missing)
    }
    pub(super) fn prepare(
        open: bool,
        records: &[Arc<RunResult>],
        operations: Vec<ResultActionView>,
    ) -> Self {
        Self {
            service: if open { Ok(()) } else { Err(not_open()) },
            records: records.iter().map(|r| result_actions(r)).collect(),
            operations,
            missing: ResultRejection {
                kind: ResultRejectionKind::MissingRun,
                description: "실행 기록 없음".into(),
                original: None,
            },
        }
    }
}
fn not_open() -> ResultRejection {
    ResultRejection {
        kind: ResultRejectionKind::ServiceNotOpen,
        description: "실행 서비스 열기 전: RESULT 요청 사용 불가".into(),
        original: None,
    }
}
fn result_actions(result: &RunResult) -> ResultActions {
    let id = result.run.id;
    let reread = result
        .selected
        .as_ref()
        .map(|_| ())
        .ok_or_else(|| ResultRequestError::NotChosen(id).into());
    let relink = reread.clone().and_then(|()| {
        if result.selected.as_ref().is_some_and(|s| s.bytes.is_some()) {
            Ok(())
        } else {
            Err(ResultRequestError::NoReadBytes(id).into())
        }
    });
    ResultActions {
        id,
        select: Ok(()),
        reread,
        relink,
    }
}

enum ResultRequest {
    Select(PathBuf),
    Reread,
    Relink,
}

impl RunControlService {
    pub fn result_snapshot(&self) -> &Arc<ResultControlSnapshot> {
        &self.result_snapshot
    }

    /// The picker supplies its unmodified path. File errors remain in the result.
    pub fn select_result(
        &mut self,
        id: RunId,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> Result<Task<ResultAvailability>, ResultRejection> {
        self.result_action(id, ResultRequest::Select(path), cx)
    }
    pub fn reread_result(
        &mut self,
        id: RunId,
        cx: &mut Context<Self>,
    ) -> Result<Task<ResultAvailability>, ResultRejection> {
        self.result_action(id, ResultRequest::Reread, cx)
    }
    pub fn relink_result(
        &mut self,
        id: RunId,
        cx: &mut Context<Self>,
    ) -> Result<Task<ResultAvailability>, ResultRejection> {
        self.result_action(id, ResultRequest::Relink, cx)
    }
    fn result_action(
        &mut self,
        id: RunId,
        request: ResultRequest,
        cx: &mut Context<Self>,
    ) -> Result<Task<ResultAvailability>, ResultRejection> {
        self.reconcile(cx);
        let run = self.run.as_ref().ok_or_else(not_open)?;
        let result = run
            .read(cx)
            .result(id)
            .ok_or_else(|| ResultRejection::from(ResultRequestError::MissingRun(id)))?;
        let available = result_actions(result);
        let action = match &request {
            ResultRequest::Select(_) => {
                available.select?;
                ResultAction::Select
            }
            ResultRequest::Reread => {
                available.reread?;
                ResultAction::Reread
            }
            ResultRequest::Relink => {
                available.relink?;
                ResultAction::Relink
            }
        };
        let current = self.document.as_ref().and_then(|d| {
            let source = d.read(cx).snapshot();
            (source.disk.path() == result.run.source.path
                && !crate::authoring::is_authoring(source.disk.path()))
            .then(|| source.document.clone())
        });
        let receipt = match request {
            ResultRequest::Select(path) => run.read(cx).select_result(id, path, current, cx),
            ResultRequest::Reread => run.read(cx).reread_result(id, current, cx),
            ResultRequest::Relink => run.read(cx).relink_result(id, current, cx),
        };
        let request = ResultRequestId(Arc::new(()));
        self.result_operations
            .retain(|v| matches!(v.state, ResultActionState::Waiting));
        self.result_operations.push(ResultActionView {
            request: request.clone(),
            id,
            action,
            state: ResultActionState::Waiting,
            description: "RESULT 요청을 기다리는 중".into(),
        });
        self.publish(cx);
        let generation = self.generation.clone();
        let (send, receive) = oneshot::channel();
        // Dropping the caller's receipt must still publish errors. The old
        // RunService owns begin/finish, IO and late/superseded/forgotten handling.
        cx.spawn(async move |entity, cx| {
            let result = receipt.await.map_err(ResultRejection::from);
            let published = result.clone();
            let _ = entity.update(cx, |this, cx| {
                this.reconcile(cx);
                if this.generation != generation {
                    return;
                }
                if let Some(view) = this
                    .result_operations
                    .iter_mut()
                    .find(|v| v.request == request)
                {
                    match published {
                        Ok(()) => {
                            view.state = ResultActionState::Applied;
                            view.description = "RESULT 요청 반영: 파일 상태 확인".into();
                        }
                        Err(error) => {
                            view.description = error.description.clone();
                            view.state = ResultActionState::Rejected(error);
                        }
                    }
                }
                this.publish(cx);
            });
            let _ = send.send(result);
        })
        .detach();
        Ok(cx.spawn(async move |_, _| {
            receive
                .await
                .unwrap_or_else(|_| Err(ResultRequestError::ServiceClosed.into()))
        }))
    }
}

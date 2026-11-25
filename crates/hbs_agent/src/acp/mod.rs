//! ACP v1. Drive [`Events`] alongside all operation futures, even when idle.
//! No executor, retry, timeout, credential access or filesystem IO is installed.
use hbs_wire::acp::names as acp_names;
mod display;
mod events;
pub use display::*;
/// A fault of the agent's transport, as the transport recorded it (the fault of
/// [`TransportEvent::Fault`] and of a write's receipt).
pub use hbs_rpc::Error as TransportError;
pub use hbs_rpc::ErrorKind as TransportErrorKind;
pub use hbs_rpc::Event as TransportEvent;
pub use hbs_wire::acp::config::{ConfigChoice, ConfigControl, ConfigOption};
pub use wire::ReplayDecoder;
mod policy;
#[cfg(test)]
mod tests;
mod types;
mod wire;
pub use events::Events;
pub use types::*;

use futures::{
    FutureExt,
    future::{BoxFuture, Shared},
};
pub use hbs_rpc::EndReason;
use hbs_rpc::{
    Connection, Environment, Exit, Id, LaunchSpec, Message, Outcome, RawValue, Receipt,
    RequestError, Termination,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, MutexGuard, Weak},
};

// ST-3: eight pending decisions keep a cancellation batch (1 + 8 messages)
// below the transport's 16-slot outbound queue. Overflow is explicit denial.
pub const MAX_PENDING_PERMISSIONS: usize = 8;
// Bound in-flight requests/writes, not lifetime request history. A peer may
// reuse an ID after its earlier reply is written (JSON-RPC request correlation).
pub const MAX_PEER_REQUESTS: usize = 16;

type Response = Shared<BoxFuture<'static, Result<Message, RequestError>>>;
type WriteReceipt = Shared<BoxFuture<'static, Result<(), hbs_rpc::Error>>>;
type StateRef = Arc<Mutex<State>>;
type Observer = Weak<Mutex<State>>;
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    New,
    Initializing,
    Initialized,
    Opening,
    Ready,
    Failed,
    Closed,
}
struct Active {
    scopes: policy::TurnScopes,
    response: Response,
    cancelled: bool,
}
struct State {
    connection: Option<Connection>,
    phase: Phase,
    workspace: std::path::PathBuf,
    session: Option<SessionInfo>,
    opening_response: Option<Response>,
    config: Option<Vec<ConfigOption>>,
    config_stamp: Arc<()>,
    active: Option<Active>,
    turn_cancelled: bool,
    permissions: BTreeMap<PermissionToken, PendingPermission>,
    peer_ids: BTreeMap<Id, Option<WriteReceipt>>,
    next_token: u64,
}
fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
fn upgrade(observer: &Observer) -> Result<StateRef, Error> {
    observer
        .upgrade()
        .ok_or_else(|| Error::new(ErrorKind::NoResponse(Box::new(EndReason::OwnerDropped))))
}
impl State {
    fn connection(&mut self) -> Result<&mut Connection, Error> {
        self.connection
            .as_mut()
            .ok_or_else(|| Error::new(ErrorKind::WrongPhase))
    }
    // Poll a clone, never the caller's future. Even an unconsumed/dropped turn
    // future cannot make a late permission decision valid after the wire reply.
    fn refresh_turn(&mut self) {
        self.peer_ids.retain(|_, receipt| {
            receipt
                .as_ref()
                .is_none_or(|r| r.clone().now_or_never().is_none())
        });
        if self
            .active
            .as_ref()
            .is_some_and(|active| active.response.clone().now_or_never().is_some())
        {
            self.active = None;
            for (_, pending) in std::mem::take(&mut self.permissions) {
                self.peer_ids.remove(&pending.id);
            }
        }
    }
    fn track_reply(&mut self, id: Id, receipt: Result<Receipt, hbs_rpc::Error>) -> WriteReceipt {
        let receipt = receipt_result(receipt).boxed().shared();
        self.peer_ids.insert(id, Some(receipt.clone()));
        receipt
    }
    fn expected_session(&self) -> Option<String> {
        self.session.as_ref().map(|s| s.id.clone()).or_else(|| {
            // session/new may be followed immediately by updates. The caller
            // need not poll its response future before polling the event stream.
            self.opening_response
                .as_ref()?
                .clone()
                .now_or_never()?
                .ok()
                .and_then(|message| wire::session(message).ok())
                .map(|s| s.id)
        })
    }
}

/// Sole session owner. Dropping it drops hbs_rpc's owned-tree Job handle.
/// Call close().await to observe complete process/IO cleanup.
pub struct Client {
    state: StateRef,
    pid: u32,
}
impl Client {
    pub async fn launch(launch: Launch) -> Result<(Self, Events), Error> {
        if launch.confirmation.is_none() {
            return Err(Error::new(ErrorKind::LaunchNotConfirmed));
        }
        // Transport retains its original distinct path errors. No vendor lookup.
        let (connection, events) = hbs_rpc::connect(LaunchSpec {
            executable: launch.executable,
            args: launch.args,
            cwd: launch.workspace.clone(),
            environment: Environment::InheritAndOverride(launch.environment),
            termination: Termination::OwnedTree,
        })
        .await?;
        let pid = connection.pid();
        let state = Arc::new(Mutex::new(State {
            connection: Some(connection),
            phase: Phase::New,
            workspace: launch.workspace,
            session: None,
            opening_response: None,
            config: None,
            config_stamp: Arc::new(()),
            active: None,
            turn_cancelled: false,
            permissions: BTreeMap::new(),
            peer_ids: BTreeMap::new(),
            next_token: 1,
        }));
        let events = Events::new(Arc::downgrade(&state), events);
        Ok((Self { state, pid }, events))
    }
    pub fn pid(&self) -> u32 {
        self.pid
    }
    pub fn end_reason(&self) -> Option<EndReason> {
        lock(&self.state)
            .connection
            .as_ref()
            .and_then(Connection::end_reason)
    }
    /// The session is open and its transport has not ended. An active turn
    /// still prevents starting another prompt.
    pub fn is_usable(&self) -> bool {
        let state = lock(&self.state);
        state.phase == Phase::Ready
            && state
                .connection
                .as_ref()
                .is_some_and(|c| c.end_reason().is_none())
    }
    /// Cancellation of the current or most recently started prompt, including
    /// automatic policy cancellation. Reset only when a new prompt is queued.
    pub fn is_cancelled(&self) -> bool {
        lock(&self.state).turn_cancelled
    }
    pub fn initialize(
        &mut self,
    ) -> Result<BoxFuture<'static, Result<Initialization, Error>>, Error> {
        let mut state = lock(&self.state);
        if state.phase != Phase::New {
            return Err(Error::new(ErrorKind::WrongPhase));
        }
        let params = wire::initialize_params()?;
        state.phase = Phase::Initializing;
        let pending = state
            .connection()?
            .request(acp_names::INITIALIZE, Some(&params));
        let observer = Arc::downgrade(&self.state);
        let guard = StartupGuard {
            observer: observer.clone(),
            armed: true,
        };
        drop(state);
        Ok(async move {
            let mut guard = guard;
            let result = match pending {
                Ok(p) => receive(p.boxed().shared())
                    .await
                    .and_then(wire::initialization),
                Err(e) => Err(e.into()),
            };
            match result {
                Ok(info) => {
                    let shared = upgrade(&observer)?;
                    let mut state = lock(&shared);
                    if state.phase != Phase::Initializing {
                        return Err(Error::new(ErrorKind::WrongPhase));
                    }
                    state.phase = Phase::Initialized;
                    guard.armed = false;
                    Ok(info)
                }
                Err(error) => {
                    guard.armed = false;
                    Err(cleanup_error(&observer, error).await)
                }
            }
        }
        .boxed())
    }
    pub fn new_session(
        &mut self,
        options: SessionOptions,
    ) -> Result<BoxFuture<'static, Result<SessionInfo, Error>>, Error> {
        let mut state = lock(&self.state);
        if state.phase != Phase::Initialized {
            return Err(Error::new(ErrorKind::WrongPhase));
        }
        let cwd = state
            .workspace
            .to_str()
            .ok_or_else(|| Error::new(ErrorKind::WorkspaceNotUnicode))?;
        let params = wire::session_params(cwd, &options)?;
        state.phase = Phase::Opening;
        let open_stamp = state.config_stamp.clone();
        let pending = state
            .connection()?
            .request(acp_names::SESSION_NEW, Some(&params))
            .map(|p| p.boxed().shared());
        state.opening_response = pending.as_ref().ok().cloned();
        let observer = Arc::downgrade(&self.state);
        let guard = StartupGuard {
            observer: observer.clone(),
            armed: true,
        };
        drop(state);
        Ok(async move {
            let mut guard = guard;
            let result = match pending {
                Ok(p) => receive(p).await.and_then(wire::session),
                Err(e) => Err(e.into()),
            };
            match result {
                Ok(info) => {
                    let shared = upgrade(&observer)?;
                    let mut state = lock(&shared);
                    if state.phase != Phase::Opening {
                        return Err(Error::new(ErrorKind::WrongPhase));
                    }
                    if Arc::ptr_eq(&state.config_stamp, &open_stamp) {
                        state.config = info.config.clone();
                    }
                    state.session = Some(info.clone());
                    state.opening_response = None;
                    state.phase = Phase::Ready;
                    guard.armed = false;
                    Ok(info)
                }
                Err(error) => {
                    guard.armed = false;
                    Err(cleanup_error(&observer, error).await)
                }
            }
        }
        .boxed())
    }

    /// A session/update which arrived while the request was pending supersedes its result.
    pub async fn set_config(
        &mut self,
        id: &str,
        value: &str,
    ) -> Result<Option<Vec<ConfigOption>>, Error> {
        let (stamp, pending, offered) = {
            let mut state = lock(&self.state);
            state.refresh_turn();
            if state.phase != Phase::Ready || state.active.is_some() {
                return Err(Error::new(ErrorKind::WrongPhase));
            }
            if !state
                .config
                .as_ref()
                .is_some_and(|list| list.iter().any(|o| o.id == id && o.offers(value)))
            {
                return Err(Error::new(ErrorKind::OptionNotSelectable));
            }
            let session = state
                .session
                .as_ref()
                .ok_or_else(|| Error::new(ErrorKind::WrongPhase))?;
            let body = wire::value(hbs_wire::acp::config::select(&session.id, id, value))?;
            let stamp = Arc::new(());
            let pending = state
                .connection()?
                .request(hbs_wire::acp::config::SET, Some(&body))?
                .boxed()
                .shared();
            state.config_stamp = stamp.clone();
            // While the peer owns the request, old choices have no authority. Dropping
            // the future cannot revive them. A subsequent update supplies current choices.
            let offered = state.config.take();
            (stamp, pending, offered)
        };
        let message = receive(pending).await?;
        let fields = match wire::result(&message, Operation::SetConfig) {
            Err(error) => {
                if matches!(error.kind, ErrorKind::Rejected { .. }) {
                    let mut state = lock(&self.state);
                    if Arc::ptr_eq(&state.config_stamp, &stamp) {
                        state.config = offered;
                    }
                }
                return Err(error);
            }
            Ok(fields) => fields,
        };
        let raw = fields.get(hbs_wire::acp::config::OPTIONS).ok_or_else(|| {
            Error::new(ErrorKind::Invalid(wire::invalid(
                hbs_wire::acp::config::OPTIONS,
                InvalidKind::MissingField,
            )))
            .at(&message)
        })?;
        let options = hbs_wire::acp::config::decode(raw.get()).map_err(|_| {
            Error::new(ErrorKind::Invalid(wire::invalid(
                hbs_wire::acp::config::OPTIONS,
                InvalidKind::InvalidValue,
            )))
            .at(&message)
        })?;
        let mut state = lock(&self.state);
        if Arc::ptr_eq(&state.config_stamp, &stamp) {
            state.config = Some(options);
        }
        Ok(state.config.clone())
    }

    pub fn configuration(&self) -> Option<Vec<ConfigOption>> {
        lock(&self.state).config.clone()
    }
    pub fn session(&self) -> Option<SessionInfo> {
        lock(&self.state).session.clone()
    }
    pub fn prompt(
        &mut self,
        blocks: &[Box<RawValue>],
    ) -> Result<BoxFuture<'static, Result<TurnResult, Error>>, Error> {
        let mut state = lock(&self.state);
        state.refresh_turn();
        if state.phase != Phase::Ready {
            return Err(Error::new(ErrorKind::WrongPhase));
        }
        if state.active.is_some() {
            return Err(Error::new(ErrorKind::TurnInProgress));
        }
        let session = state
            .session
            .as_ref()
            .ok_or_else(|| Error::new(ErrorKind::WrongPhase))?;
        let params = wire::prompt(blocks, &session.id)?;
        let pending = state
            .connection()?
            .request(acp_names::SESSION_PROMPT, Some(&params))?
            .boxed()
            .shared();
        state.active = Some(Active {
            scopes: policy::TurnScopes::default(),
            response: pending.clone(),
            cancelled: false,
        });
        state.turn_cancelled = false;
        let observer = Arc::downgrade(&self.state);
        Ok(async move {
            let result = receive(pending).await.and_then(wire::turn);
            if let Some(shared) = observer.upgrade() {
                lock(&shared).refresh_turn();
            }
            match result {
                Err(error) if matches!(error.kind, ErrorKind::NoResponse(_)) => {
                    Err(cleanup_error(&observer, error).await)
                }
                result => result,
            }
        }
        .boxed())
    }
    pub fn decide(
        &mut self,
        token: PermissionToken,
        decision: Decision,
    ) -> Result<BoxFuture<'static, DecisionResult>, Error> {
        let mut state = lock(&self.state);
        state.refresh_turn();
        let permission = state
            .permissions
            .get(&token)
            .ok_or_else(|| Error::new(ErrorKind::PermissionNotPending))?;
        let selected = match decision {
            Decision::Select(id) => {
                let option = permission
                    .permission
                    .options
                    .iter()
                    .find(|o| o.id == id)
                    .ok_or_else(|| Error::new(ErrorKind::OptionNotSelectable))?;
                if !matches!(option.kind, OptionKind::AllowOnce | OptionKind::RejectOnce) {
                    return Err(Error::new(ErrorKind::OptionNotSelectable));
                }
                if option.kind == OptionKind::AllowOnce
                    && state.active.as_ref().is_none_or(|active| {
                        active
                            .scopes
                            .current_denial(&permission.permission.tool_call_id, &state.workspace)
                            .is_some()
                    })
                {
                    reject_option(&permission.permission)
                } else {
                    Some(id)
                }
            }
            Decision::Reject => reject_option(&permission.permission),
        };
        match selected {
            Some(id) => {
                let reply = reply_permission(&mut state, token, PermissionOutcome::Selected(id))?;
                Ok(async move { DecisionResult::Replied(reply.await) }.boxed())
            }
            None => {
                let cancellation = cancel(&mut state)?;
                Ok(async move { DecisionResult::NoRejectOption(cancellation.await) }.boxed())
            }
        }
    }
    pub fn cancel(&mut self) -> Result<BoxFuture<'static, Cancellation>, Error> {
        let mut state = lock(&self.state);
        state.refresh_turn();
        cancel(&mut state)
    }
    /// Consumes this session. Only its hbs_rpc OwnedTree is terminated; no ACP
    /// session/close is sent and no external process is searched for.
    pub async fn close(self) -> Result<Exit, Error> {
        let connection = take_connection(&self.state);
        match connection {
            Some(mut connection) => connection.terminate().await.map_err(Into::into),
            None => Err(Error::new(ErrorKind::WrongPhase)),
        }
    }
}
fn take_connection(shared: &StateRef) -> Option<Connection> {
    let mut state = lock(shared);
    state.phase = Phase::Closed;
    state.permissions.clear();
    state.peer_ids.clear();
    state.active = None;
    state.opening_response = None;
    state.connection.take()
}
async fn receive(pending: Response) -> Result<Message, Error> {
    pending.await.map_err(|RequestError::NoResponse(reason)| {
        Error::new(ErrorKind::NoResponse(Box::new(reason)))
    })
}
async fn cleanup_error(observer: &Observer, mut error: Error) -> Error {
    let connection = observer
        .upgrade()
        .and_then(|shared| take_connection(&shared));
    if let Some(mut connection) = connection {
        error.cleanup = Some(connection.terminate().await.map_err(Box::new));
    }
    error
}
struct StartupGuard {
    observer: Observer,
    armed: bool,
}
impl Drop for StartupGuard {
    fn drop(&mut self) {
        if self.armed
            && let Some(shared) = self.observer.upgrade()
        {
            let mut state = lock(&shared);
            state.phase = Phase::Failed;
            // Dropping startup does not retain a half-open, unusable owned tree.
            state.connection.take();
        }
    }
}
fn reject_option(permission: &Permission) -> Option<String> {
    permission
        .options
        .iter()
        .find(|o| o.kind == OptionKind::RejectOnce)
        .map(|o| o.id.clone())
}
fn reply_permission(
    state: &mut State,
    token: PermissionToken,
    outcome: PermissionOutcome,
) -> Result<BoxFuture<'static, PermissionReply>, Error> {
    let body = match &outcome {
        PermissionOutcome::Selected(id) => hbs_wire::acp::permission_reply(Some(id)),
        PermissionOutcome::Cancelled => hbs_wire::acp::permission_reply(None),
    };
    let body = wire::value(body)?;
    let pending = state
        .permissions
        .remove(&token)
        .ok_or_else(|| Error::new(ErrorKind::PermissionNotPending))?;
    // Reserve before enqueue: even a failed/partial write is never retried.
    let receipt = state
        .connection()?
        .respond(&pending.id, Outcome::Result(&body));
    let receipt = state.track_reply(pending.id, receipt);
    Ok(async move {
        PermissionReply {
            token,
            outcome,
            written: receipt.await,
        }
    }
    .boxed())
}
async fn receipt_result(receipt: Result<Receipt, hbs_rpc::Error>) -> Result<(), hbs_rpc::Error> {
    match receipt {
        Ok(receipt) => receipt.await,
        Err(error) => Err(error),
    }
}
fn cancel(state: &mut State) -> Result<BoxFuture<'static, Cancellation>, Error> {
    let active = state
        .active
        .as_mut()
        .ok_or_else(|| Error::new(ErrorKind::WrongPhase))?;
    if active.cancelled {
        return Err(Error::new(ErrorKind::AlreadyCancelled));
    }
    active.cancelled = true;
    state.turn_cancelled = true;
    let session = state
        .session
        .as_ref()
        .ok_or_else(|| Error::new(ErrorKind::WrongPhase))?;
    let body = wire::value(hbs_wire::acp::cancel(&session.id))?;
    let notification = state
        .connection()?
        .notify(acp_names::SESSION_CANCEL, Some(&body));
    let tokens: Vec<_> = state.permissions.keys().copied().collect();
    let mut replies = Vec::new();
    for token in tokens {
        replies.push(reply_permission(
            state,
            token,
            PermissionOutcome::Cancelled,
        )?);
    }
    Ok(async move {
        let notification = receipt_result(notification).await;
        let mut permissions = Vec::new();
        for reply in replies {
            permissions.push(reply.await);
        }
        Cancellation {
            notification,
            permissions,
        }
    }
    .boxed())
}

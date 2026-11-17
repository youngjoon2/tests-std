//! MCP over an existing stdio connection. Drive `McpEvents` concurrently with
//! response futures, including during initialization and while otherwise idle.
//! No executor, timer, retry, process launch or termination policy is added here.
#[cfg(all(test, windows))]
mod tests;
mod wire;

use crate::{
    Connection, EndReason, Error, Event, Events, Exit, Message, MessageKind, Outcome,
    PendingResponse, RawValue, Receipt, RequestError, queue::lock,
};
use futures::{Future, FutureExt, Stream, future::BoxFuture};
use std::{
    collections::BTreeSet,
    pin::Pin,
    sync::{Arc, Mutex, Weak},
    task::{Context, Poll},
};

// ST-3: limit both empty-page loops and retained payload/metadata, independently
// of the server's page size. These are local limits, not server guarantees.
pub const MAX_TOOL_PAGES: usize = 64;
pub const MAX_TOOL_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_TOOLS: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    Initialize,
    ListTools,
    CallTool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InvalidKind {
    MissingField,
    WrongType,
    InvalidValue,
    DuplicateKey { key: String },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaginationLimit {
    RepeatedCursor,
    Pages,
    Bytes,
    Tools,
}

#[derive(Clone, Debug)]
pub enum McpError {
    Transport(Error),
    NoResponse(EndReason),
    NotReady,
    InitializationAlreadyStarted,
    ToolsUnavailable {
        initialization: Box<Message>,
    },
    InvalidArguments {
        excerpt: Vec<u8>,
    },
    Rejected {
        operation: Operation,
        response: Box<Message>,
    },
    UnsupportedVersion {
        version: String,
        response: Box<Message>,
    },
    InvalidResult {
        operation: Operation,
        kind: InvalidKind,
        field: String,
        response: Box<Message>,
    },
    Pagination {
        limit: PaginationLimit,
        response: Box<Message>,
    },
}
impl std::fmt::Display for McpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MCP: {self:?}")
    }
}
impl std::error::Error for McpError {}
impl From<Error> for McpError {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}
impl From<RequestError> for McpError {
    fn from(error: RequestError) -> Self {
        let RequestError::NoResponse(reason) = error;
        Self::NoResponse(reason)
    }
}

/// Exact initialize response, including unrecognized fields. Accessors return
/// raw JSON fragments; absent instructions remain absent.
#[derive(Clone, Debug)]
pub struct ServerInfo {
    pub response: Message,
    revision: wire::Revision,
    capabilities: Box<RawValue>,
    implementation: Box<RawValue>,
    instructions: Option<Box<RawValue>>,
    tools: bool,
}
impl ServerInfo {
    pub fn protocol_version(&self) -> &str {
        self.revision.name()
    }
    pub fn capabilities(&self) -> &RawValue {
        &self.capabilities
    }
    pub fn server_info(&self) -> &RawValue {
        &self.implementation
    }
    pub fn instructions(&self) -> Option<&RawValue> {
        self.instructions.as_deref()
    }
}

#[derive(Debug)]
pub struct ToolList {
    pub tools: Vec<Box<RawValue>>,
    /// Complete responses also preserve page extensions and cursor spelling.
    pub pages: Vec<Message>,
}

#[derive(Clone, Debug)]
pub enum McpEvent {
    Transport(Event),
    /// Reply is a local write outcome, not proof that the server received it.
    ServerRequest {
        request: Message,
        reply: Result<(), Error>,
    },
    /// Terminal initialization/close means no more outbound messages.
    RequestAfterClose(Message),
    InvalidServerMessage {
        message: Message,
        field: &'static str,
    },
}

enum Phase {
    New,
    Initializing,
    Ready(ServerInfo),
    Failed,
    Closed,
}
struct Session {
    connection: Connection,
    phase: Phase,
}
type Shared = Arc<Mutex<Session>>;
type Observer = Weak<Mutex<Session>>;

/// Sole process owner. Events and pending operations do not extend its lifetime.
pub struct McpClient {
    session: Shared,
}
pub struct McpEvents {
    session: Observer,
    events: Events,
    reply: Option<(Message, Receipt)>,
}

impl McpClient {
    /// Transfer an unused T014 connection and its matching events. This does not
    /// launch a process or choose a termination policy. Call initialize once.
    pub fn new(connection: Connection, events: Events) -> (Self, McpEvents) {
        let session = Arc::new(Mutex::new(Session {
            connection,
            phase: Phase::New,
        }));
        let events = McpEvents {
            session: Arc::downgrade(&session),
            events,
            reply: None,
        };
        (Self { session }, events)
    }

    /// Enqueue initialize now; the returned future validates the reply and sends
    /// initialized exactly once. Dropping it closes stdin; it cannot be restarted.
    pub fn initialize(
        &mut self,
    ) -> Result<BoxFuture<'static, Result<ServerInfo, McpError>>, McpError> {
        let mut session = lock(&self.session);
        if !matches!(session.phase, Phase::New) {
            return Err(McpError::InitializationAlreadyStarted);
        }
        session.phase = Phase::Initializing;
        let observer = Arc::downgrade(&self.session);
        let guard = InitializationGuard {
            session: observer.clone(),
            armed: true,
        };
        let pending = wire::initialize(&mut session.connection);
        drop(session);
        let pending = pending?;
        Ok(async move {
            let mut guard = guard;
            let response = pending.await?;
            let info = wire::initialization(response)?;
            let receipt = {
                let shared = upgrade(&observer)?;
                let session = lock(&shared);
                if !matches!(session.phase, Phase::Initializing) {
                    return Err(McpError::NoResponse(EndReason::OwnerDropped));
                }
                wire::initialized(&session.connection)?
            };
            receipt.await?;
            {
                let shared = upgrade(&observer)?;
                let mut session = lock(&shared);
                if !matches!(session.phase, Phase::Initializing) {
                    return Err(McpError::NoResponse(EndReason::OwnerDropped));
                }
                session.phase = Phase::Ready(info.clone());
            }
            guard.armed = false;
            Ok(info)
        }
        .boxed())
    }

    pub fn server_info(&self) -> Option<ServerInfo> {
        match &lock(&self.session).phase {
            Phase::Ready(info) => Some(info.clone()),
            _ => None,
        }
    }

    /// A new explicit enumeration, never a retry. Pages use new opaque cursors.
    pub fn list_tools(
        &mut self,
    ) -> Result<BoxFuture<'static, Result<ToolList, McpError>>, McpError> {
        let mut session = lock(&self.session);
        let revision = ready_tools(&session)?;
        let first = wire::list(&mut session.connection, None)?;
        let observer = Arc::downgrade(&self.session);
        Ok(async move {
            let mut pending = first;
            let mut result = ToolList {
                tools: Vec::new(),
                pages: Vec::new(),
            };
            let mut cursors = BTreeSet::new();
            let mut bytes = 0;
            loop {
                let response = pending.await?;
                let page = wire::tool_page(revision, &response)?;
                bytes += response.raw().len();
                let limit = if bytes > MAX_TOOL_BYTES {
                    Some(PaginationLimit::Bytes)
                } else if result.tools.len() + page.tools.len() > MAX_TOOLS {
                    Some(PaginationLimit::Tools)
                } else if page
                    .cursor
                    .as_ref()
                    .is_some_and(|c| !cursors.insert(c.clone()))
                {
                    Some(PaginationLimit::RepeatedCursor)
                } else if page.cursor.is_some() && result.pages.len() + 1 >= MAX_TOOL_PAGES {
                    Some(PaginationLimit::Pages)
                } else {
                    None
                };
                if let Some(limit) = limit {
                    return Err(McpError::Pagination {
                        limit,
                        response: Box::new(response),
                    });
                }
                result.tools.extend(page.tools);
                result.pages.push(response);
                let Some(cursor) = page.cursor else {
                    return Ok(result);
                };
                let shared = upgrade(&observer)?;
                let mut session = lock(&shared);
                ready_tools(&session)?;
                pending = wire::list(&mut session.connection, Some(&cursor))?;
            }
        }
        .boxed())
    }

    /// Arguments must be a JSON object. Tool results (including isError=true)
    /// remain raw responses. No domain meaning or JSON Schema validation here.
    pub fn call_tool(
        &mut self,
        name: &str,
        arguments: &RawValue,
    ) -> Result<BoxFuture<'static, Result<Message, McpError>>, McpError> {
        let mut session = lock(&self.session);
        let revision = ready_tools(&session)?;
        let pending = wire::call(&mut session.connection, name, arguments)?;
        Ok(async move {
            let response = pending.await?;
            wire::tool_result(revision, &response)?;
            Ok(response)
        }
        .boxed())
    }

    pub fn close_stdin(&self) {
        let mut session = lock(&self.session);
        session.phase = Phase::Closed;
        session.connection.close_stdin();
    }
    pub fn wait(&self) -> impl Future<Output = Result<Exit, Error>> + use<> {
        lock(&self.session).connection.completion()
    }
    pub fn pid(&self) -> u32 {
        lock(&self.session).connection.pid()
    }
    pub fn end_reason(&self) -> Option<EndReason> {
        lock(&self.session).connection.end_reason()
    }
    /// The transport's independent termination signal, without MCP translation
    /// or any ownership of this client/session/process.
    pub fn termination(&self) -> crate::TerminationSignal {
        lock(&self.session).connection.termination()
    }
    pub fn close(&self) -> impl Future<Output = Result<Exit, Error>> + use<> {
        self.close_stdin();
        self.wait()
    }
}

fn upgrade(observer: &Observer) -> Result<Shared, McpError> {
    observer
        .upgrade()
        .ok_or(McpError::NoResponse(EndReason::OwnerDropped))
}
fn ready_tools(session: &Session) -> Result<wire::Revision, McpError> {
    let Phase::Ready(info) = &session.phase else {
        return Err(McpError::NotReady);
    };
    if !info.tools {
        return Err(McpError::ToolsUnavailable {
            initialization: Box::new(info.response.clone()),
        });
    }
    Ok(info.revision)
}
struct InitializationGuard {
    session: Observer,
    armed: bool,
}
impl Drop for InitializationGuard {
    fn drop(&mut self) {
        if self.armed
            && let Some(shared) = self.session.upgrade()
        {
            let mut session = lock(&shared);
            if matches!(session.phase, Phase::Initializing) {
                session.phase = Phase::Failed;
            }
            session.connection.close_stdin();
        }
    }
}

impl Stream for McpEvents {
    type Item = McpEvent;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if let Some((_, receipt)) = &mut self.reply {
            let reply = std::task::ready!(Pin::new(receipt).poll(cx));
            if let Some((request, _)) = self.reply.take() {
                return Poll::Ready(Some(McpEvent::ServerRequest { request, reply }));
            }
        }
        let Some(event) = std::task::ready!(Pin::new(&mut self.events).poll_next(cx)) else {
            return Poll::Ready(None);
        };
        let Event::Message(message) = event else {
            return Poll::Ready(Some(McpEvent::Transport(event)));
        };
        if let Some(field) = wire::invalid_server_message(&message) {
            return Poll::Ready(Some(McpEvent::InvalidServerMessage { message, field }));
        }
        let MessageKind::Request { ref id, ref method } = message.kind else {
            return Poll::Ready(Some(McpEvent::Transport(Event::Message(message))));
        };
        let Some(shared) = self.session.upgrade() else {
            return Poll::Ready(Some(McpEvent::RequestAfterClose(message)));
        };
        let session = lock(&shared);
        if matches!(session.phase, Phase::New | Phase::Failed | Phase::Closed) {
            return Poll::Ready(Some(McpEvent::RequestAfterClose(message)));
        }
        let reply = wire::server_reply(&session.connection, id, method);
        drop(session);
        match reply {
            Ok(receipt) => {
                self.reply = Some((message, receipt));
                // Poll the receipt immediately so its waker is registered.
                self.poll_next(cx)
            }
            Err(error) => Poll::Ready(Some(McpEvent::ServerRequest {
                request: message,
                reply: Err(error),
            })),
        }
    }
}

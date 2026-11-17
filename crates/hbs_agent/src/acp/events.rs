use super::*;
use futures::Stream;
use hbs_rpc::{MessageKind, Outcome};
use std::{
    pin::Pin,
    task::{Context, Poll},
};

/// Executor-independent stream. Poll continuously with request futures. Neither
/// this stream nor its reply futures retain the session's process ownership.
pub struct Events {
    observer: Observer,
    events: hbs_rpc::Events,
    replying: Option<BoxFuture<'static, Event>>,
}
impl Events {
    pub(super) fn new(observer: Observer, events: hbs_rpc::Events) -> Self {
        Self {
            observer,
            events,
            replying: None,
        }
    }
    fn handle(&mut self, message: Message) -> Result<Option<Event>, Error> {
        let Some(shared) = self.observer.upgrade() else {
            return Ok(Some(Event::InactiveMessage(message)));
        };
        let mut state = lock(&shared);
        state.refresh_turn();
        match &message.kind {
            MessageKind::Notification { method } if method == "session/update" => {
                let read = wire::session_id(&message)
                    .and_then(|id| wire::update(&message).map(|kind| (id, kind)));
                Ok(Some(match read {
                    Err(problem) => Event::InvalidMessage {
                        problem,
                        message,
                        reply: None,
                    },
                    Ok((received, kind)) => {
                        let expected = state.expected_session();
                        if expected.as_ref() != Some(&received) {
                            Event::ForeignSession {
                                expected,
                                received,
                                message,
                            }
                        } else {
                            Event::Update { kind, message }
                        }
                    }
                }))
            }
            MessageKind::Notification { .. } => Ok(Some(Event::UnknownNotification(message))),
            MessageKind::Request { id, method } => {
                if matches!(state.phase, Phase::Closed | Phase::Failed)
                    || state.connection.is_none()
                {
                    return Ok(Some(Event::InactiveMessage(message)));
                }
                if state.peer_ids.contains_key(id) {
                    return Ok(Some(Event::DuplicateRequest(message)));
                }
                if state.peer_ids.len() >= MAX_PEER_REQUESTS || state.next_token == u64::MAX {
                    state.phase = Phase::Failed;
                    if let Some(connection) = &state.connection {
                        connection.close_stdin();
                    }
                    return Ok(Some(Event::RequestLimit(message)));
                }
                state.peer_ids.insert(id.clone(), None);
                if method != "session/request_permission" {
                    let error = wire::value(json!({"code":-32601,"message":"Method not found"}))?;
                    let receipt = state.connection()?.respond(id, Outcome::Error(&error));
                    let receipt = state.track_reply(id.clone(), receipt);
                    self.replying = Some(
                        async move {
                            Event::UnsupportedRequest {
                                request: message,
                                written: receipt.await,
                            }
                        }
                        .boxed(),
                    );
                    return Ok(None);
                }
                let token = PermissionToken(state.next_token);
                state.next_token += 1;
                let read = wire::session_id(&message).and_then(|received| {
                    if state.expected_session().as_ref() != Some(&received) {
                        return Err(wire::invalid("params.sessionId", InvalidKind::InvalidValue));
                    }
                    wire::permission(&message, token)
                });
                let permission = match read {
                    Ok(permission) => permission,
                    Err(problem) => {
                        let error = wire::value(
                            json!({"code":-32602,"message":"Invalid permission parameters"}),
                        )?;
                        let receipt = state.connection()?.respond(id, Outcome::Error(&error));
                        let receipt = state.track_reply(id.clone(), receipt);
                        self.replying = Some(
                            async move {
                                Event::InvalidMessage {
                                    problem,
                                    message,
                                    reply: Some(receipt.await),
                                }
                            }
                            .boxed(),
                        );
                        return Ok(None);
                    }
                };
                let Some(active) = &state.active else {
                    // T046 decision 3: absence of a turn is an RPC failure,
                    // not the cancelled outcome reserved for turn cancellation.
                    let error = wire::value(
                        json!({"code":-32600,"message":"Permission request requires an active prompt turn"}),
                    )?;
                    let receipt = state.connection()?.respond(id, Outcome::Error(&error));
                    let receipt = state.track_reply(id.clone(), receipt);
                    self.replying = Some(
                        async move {
                            Event::InactivePermission {
                                request: message,
                                written: receipt.await,
                            }
                        }
                        .boxed(),
                    );
                    return Ok(None);
                };
                let cancelled = active.cancelled;
                let reason = policy::denial(&permission, &state.workspace).or_else(|| {
                    (state.permissions.len() >= MAX_PENDING_PERMISSIONS)
                        .then_some(Denial::PendingLimit)
                });
                state.permissions.insert(
                    token,
                    PendingPermission {
                        id: id.clone(),
                        permission: permission.clone(),
                    },
                );
                if cancelled {
                    let reply = reply_permission(&mut state, token, PermissionOutcome::Cancelled)?;
                    self.replying = Some(
                        async move {
                            Event::Permission {
                                permission,
                                resolution: Resolution::TurnCancelled(reply.await),
                            }
                        }
                        .boxed(),
                    );
                } else if let Some(reason) = reason {
                    match reject_option(&permission) {
                        Some(option) => {
                            let reply = reply_permission(
                                &mut state,
                                token,
                                PermissionOutcome::Selected(option),
                            )?;
                            self.replying = Some(
                                async move {
                                    Event::Permission {
                                        permission,
                                        resolution: Resolution::Rejected {
                                            reason,
                                            reply: reply.await,
                                        },
                                    }
                                }
                                .boxed(),
                            );
                        }
                        None => {
                            let cancellation = cancel(&mut state)?;
                            self.replying = Some(
                                async move {
                                    Event::Permission {
                                        permission,
                                        resolution: Resolution::NoRejectOption {
                                            reason: Some(reason),
                                            cancellation: cancellation.await,
                                        },
                                    }
                                }
                                .boxed(),
                            );
                        }
                    }
                } else {
                    return Ok(Some(Event::Permission {
                        permission,
                        resolution: Resolution::AwaitingDecision,
                    }));
                }
                Ok(None)
            }
            _ => Ok(Some(Event::Transport(hbs_rpc::Event::Message(message)))),
        }
    }
}
impl Stream for Events {
    type Item = Event;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Event>> {
        loop {
            if let Some(reply) = &mut self.replying {
                let event = std::task::ready!(reply.as_mut().poll(cx));
                self.replying = None;
                return Poll::Ready(Some(event));
            }
            let Some(event) = std::task::ready!(Pin::new(&mut self.events).poll_next(cx)) else {
                return Poll::Ready(None);
            };
            let hbs_rpc::Event::Message(message) = event else {
                return Poll::Ready(Some(Event::Transport(event)));
            };
            match self.handle(message.clone()) {
                Ok(Some(event)) => return Poll::Ready(Some(event)),
                Ok(None) => {}
                Err(error) => return Poll::Ready(Some(Event::PolicyError { error, message })),
            }
        }
    }
}

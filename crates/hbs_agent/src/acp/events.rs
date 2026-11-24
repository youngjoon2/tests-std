use super::*;
use futures::Stream;
use hbs_rpc::{MessageKind, Outcome};
use hbs_wire::acp::names as acp_names;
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
            MessageKind::Notification { method } if method == acp_names::SESSION_UPDATE => {
                let event = wire::update_event(message, state.expected_session());
                if let Event::Update {
                    kind: UpdateKind::Known(kind),
                    message,
                } = &event
                    && kind == hbs_wire::acp::config::UPDATE
                {
                    state.config_stamp = Arc::new(());
                    state.config = match wire::display(message) {
                        Ok(DisplayContent::Configuration(options)) => Some(options),
                        _ => None,
                    };
                }
                if let Event::Update {
                    kind: UpdateKind::Known(kind),
                    message,
                } = &event
                    && matches!(
                        kind.as_str(),
                        acp_names::TOOL_CALL_PATH | acp_names::TOOL_CALL_UPDATE
                    )
                    && let Some(active) = &mut state.active
                {
                    active.scopes.remember(wire::update_scope(message));
                }
                Ok(Some(event))
            }
            MessageKind::Notification { .. } => Ok(Some(Event::UnknownNotification(message))),
            MessageKind::Request { id, method } => {
                if matches!(state.phase, Phase::Closed | Phase::Failed)
                    || state.connection.is_none()
                {
                    return Ok(Some(Event::InactiveMessage(message)));
                }
                let next_token = state.next_token;
                if let Some(event) = register_request(&mut state.peer_ids, next_token, id, &message)
                {
                    if matches!(event, Event::RequestLimit(_)) {
                        state.phase = Phase::Failed;
                        if let Some(connection) = &state.connection {
                            connection.close_stdin();
                        }
                    }
                    return Ok(Some(event));
                }
                if method != acp_names::SESSION_REQUEST_PERMISSION {
                    let error = wire::value(hbs_wire::acp::failure(-32601, "Method not found"))?;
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
                        return Err(wire::invalid(
                            acp_names::PARAMS_SESSION_ID,
                            InvalidKind::InvalidValue,
                        ));
                    }
                    wire::permission(&message, token)
                });
                let mut permission = match read {
                    Ok(permission) => permission,
                    Err(problem) => {
                        let error = wire::value(hbs_wire::acp::failure(
                            -32602,
                            "Invalid permission parameters",
                        ))?;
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
                let Some(active) = &mut state.active else {
                    // T046 decision 3: absence of a turn is an RPC failure,
                    // not the cancelled outcome reserved for turn cancellation.
                    let error = wire::value(hbs_wire::acp::failure(
                        -32600,
                        "Permission request requires an active prompt turn",
                    ))?;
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
                let cached = active.scopes.permission(&mut permission);
                let reason = cached
                    .or_else(|| policy::denial(&permission, &state.workspace))
                    .or_else(|| {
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

fn register_request(
    ids: &mut BTreeMap<Id, Option<WriteReceipt>>,
    next_token: u64,
    id: &Id,
    message: &Message,
) -> Option<Event> {
    if ids.contains_key(id) {
        return Some(Event::DuplicateRequest(message.clone()));
    }
    if ids.len() >= MAX_PEER_REQUESTS || next_token == u64::MAX {
        return Some(Event::RequestLimit(message.clone()));
    }
    ids.insert(id.clone(), None);
    None
}
#[cfg(test)]
mod request_tests {
    use super::*;
    #[test]
    fn duplicate_requests_and_capacity_refusals_do_not_displace_an_active_id() {
        let message = Message::parse(include_bytes!(
            "../../../../fixtures/s6/acp/id-only-permission.json"
        ))
        .unwrap();
        let mut ids = BTreeMap::new();
        for i in 0..MAX_PEER_REQUESTS {
            assert!(register_request(&mut ids, 1, &Id::Number(i.to_string()), &message).is_none());
        }
        assert!(matches!(
            register_request(&mut ids, 1, &Id::Number("0".into()), &message),
            Some(Event::DuplicateRequest(_))
        ));
        assert!(matches!(
            register_request(&mut ids, 1, &Id::Number("100".into()), &message),
            Some(Event::RequestLimit(_))
        ));
        assert_eq!(ids.len(), MAX_PEER_REQUESTS);
        ids.remove(&Id::Number("0".into()));
        assert!(matches!(
            register_request(&mut ids, u64::MAX, &Id::Number("0".into()), &message),
            Some(Event::RequestLimit(_))
        ));
        assert!(register_request(&mut ids, 1, &Id::Number("0".into()), &message).is_none());
    }
}

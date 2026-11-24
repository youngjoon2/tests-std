//! Process-free fixture decoding. This does not execute ACP policy or send replies.
use crate::acp::{wire, *};
use hbs_rpc::Message;
use hbs_rpc::MessageKind;
use hbs_wire::acp::names as acp_names;

pub struct ReplayDecoder {
    session: String,
    next_token: u64,
}
impl ReplayDecoder {
    pub fn new(session: String) -> Self {
        Self {
            session,
            next_token: 1,
        }
    }
    /// Uses the same wire readers as Events. Permission resolution is supplied
    /// by the scripted backend, never evidence about a real agent or transport.
    pub fn event(&mut self, json: &str) -> Result<Event, hbs_rpc::Error> {
        let message = Message::parse(json.as_bytes())?;
        Ok(match &message.kind {
            MessageKind::Notification { method } if method == acp_names::SESSION_UPDATE => {
                wire::update_event(message, Some(self.session.clone()))
            }
            MessageKind::Notification { .. } => Event::UnknownNotification(message),
            MessageKind::Request { method, .. }
                if method == acp_names::SESSION_REQUEST_PERMISSION =>
            {
                let token = PermissionToken(self.next_token);
                let Some(next) = self.next_token.checked_add(1) else {
                    return Ok(Event::RequestLimit(message));
                };
                self.next_token = next;
                let read = wire::session_id(&message).and_then(|id| {
                    if id != self.session {
                        return Err(wire::invalid(
                            acp_names::PARAMS_SESSION_ID,
                            InvalidKind::InvalidValue,
                        ));
                    }
                    wire::permission(&message, token)
                });
                match read {
                    Ok(permission) => Event::Permission {
                        permission,
                        resolution: Resolution::AwaitingDecision,
                    },
                    Err(problem) => Event::InvalidMessage {
                        problem,
                        message,
                        reply: None,
                    },
                }
            }
            _ => Event::Transport(hbs_rpc::Event::Message(message)),
        })
    }
    pub fn initialization(json: &str) -> Result<Initialization, Error> {
        wire::initialization(Message::parse(json.as_bytes())?)
    }
    pub fn session(json: &str) -> Result<SessionInfo, Error> {
        wire::session(Message::parse(json.as_bytes())?)
    }
    pub fn turn(json: &str) -> Result<TurnResult, Error> {
        wire::turn(Message::parse(json.as_bytes())?)
    }
}

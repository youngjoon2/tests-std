//! Intake on a trusted code-command connection. Endpoint connections have their own policy.
use hbs_rpc::{Id, Intake, Message, MessageKind};
use hbs_wire::{command::Method, device::Direction};

/// Callback requests need an answer, including a refusal for an unknown method.
/// A flood of log notifications cannot consume their receive reserve.
pub fn classify(message: &Message) -> Intake {
    match message.kind {
        MessageKind::Request { .. } => Intake::Normal,
        _ => Intake::Lossy,
    }
}

/// Only a request in the adapter-to-host direction can enter callback dispatch.
pub fn callback(message: &Message) -> Option<(&Id, Method)> {
    let MessageKind::Request { id, method } = &message.kind else {
        return None;
    };
    let method = Method::parse(method)?;
    (method.direction() == Direction::AdapterToHost).then_some((id, method))
}

/// The correlation state of one admitted command pack's connection. The device
/// connection never shares this table. JSON-RPC ids in the two directions may coincide.
#[derive(Debug, Default)]
pub struct Exchange {
    active: Option<(hbs_engine::command::Invocation, Id)>,
    next: u64,
    pending: Option<(u64, Id)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallbackBody {
    Invoke(hbs_wire::command::Invoke),
    Wait(hbs_wire::command::Wait),
    Record(hbs_wire::command::Record),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub invocation: hbs_engine::command::Invocation,
    pub ticket: u64,
    pub body: CallbackBody,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub method: String,
    pub detail: String,
    pub raw: Option<String>,
}

impl Exchange {
    pub fn begin(
        &mut self,
        invocation: hbs_engine::command::Invocation,
        id: &Id,
    ) -> Result<(), Refused> {
        if self.active.is_some() || !matches!(id, Id::String(_)) {
            return Err(Refused {
                method: Method::Run.as_str().into(),
                detail: "command already active or parent id is not a string".into(),
                raw: None,
            });
        }
        self.active = Some((invocation, id.clone()));
        self.next = 0;
        self.pending = None;
        Ok(())
    }
    /// Clear both directions before the next invocation can begin. A late result
    /// for a previous request cannot retire its successor.
    pub fn end(&mut self, invocation: hbs_engine::command::Invocation) -> bool {
        if self
            .active
            .as_ref()
            .is_some_and(|(current, _)| *current == invocation)
        {
            self.active = None;
            self.pending = None;
            true
        } else {
            false
        }
    }
    pub fn receive(&mut self, message: &Message) -> Result<Request, Refused> {
        use hbs_wire::device::Body;
        let method = match &message.kind {
            MessageKind::Request { method, .. } => method.as_str(),
            _ => "",
        };
        let raw = message.field("params");
        let refuse = |detail: String| Refused {
            method: method.to_owned(),
            detail,
            raw: raw.map(|r| r.get().to_owned()),
        };
        let (id, method) = callback(message)
            .ok_or_else(|| refuse("unknown callback method or message direction".into()))?;
        let (invocation, Id::String(parent)) = self
            .active
            .as_ref()
            .ok_or_else(|| refuse("parent command is closed".into()))?
        else {
            return Err(refuse("parent id is not a string".into()));
        };
        let params = raw.ok_or_else(|| refuse("callback params missing".into()))?;
        macro_rules! decode {
            ($t:ty,$variant:ident) => {{
                let received = <$t>::decode(params).map_err(|e| refuse(format!("{e:?}")))?;
                if !received.unknown_fields.is_empty() || received.value.parent != *parent {
                    return Err(refuse("parent mismatch or unknown callback fields".into()));
                }
                CallbackBody::$variant(received.value)
            }};
        }
        let body = match method {
            Method::Invoke => decode!(hbs_wire::command::Invoke, Invoke),
            Method::Wait => decode!(hbs_wire::command::Wait, Wait),
            Method::Record => decode!(hbs_wire::command::Record, Record),
            Method::Run => return Err(refuse("command request from adapter".into())),
        };
        if self.pending.is_some() {
            return Err(refuse("a callback is already outstanding".into()));
        }
        self.next = self
            .next
            .checked_add(1)
            .ok_or_else(|| refuse("callback number exhausted".into()))?;
        self.pending = Some((self.next, id.clone()));
        Ok(Request {
            invocation: *invocation,
            ticket: self.next,
            body,
        })
    }
    pub fn take_reply(
        &mut self,
        invocation: hbs_engine::command::Invocation,
        ticket: u64,
    ) -> Option<Id> {
        if self.active.as_ref()?.0 != invocation || self.pending.as_ref()?.0 != ticket {
            return None;
        }
        self.pending.take().map(|(_, id)| id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use hbs_engine::command::Invocation;
    #[test]
    fn retired_parents_cannot_act_or_consume_a_new_callback_id() {
        let file = include_str!("../../../fixtures/s5/control/command.transcript");
        let requests = file
            .lines()
            .filter_map(|s| s.strip_prefix("< "))
            .map(|s| Message::parse(s.as_bytes()).unwrap())
            .filter(|m| matches!(m.kind, MessageKind::Request { .. }))
            .collect::<Vec<_>>();
        let mut exchange = Exchange::default();
        let parent = Id::String("rpc:1".into());
        let a = Invocation(1);
        let b = Invocation(2);
        assert!(exchange.receive(&requests[0]).is_err());
        exchange.begin(a, &parent).unwrap();
        let first = exchange.receive(&requests[0]).unwrap();
        assert!(matches!(first.body, CallbackBody::Invoke(_)));
        assert!(exchange.receive(&requests[1]).is_err());
        assert_eq!(exchange.take_reply(b, first.ticket), None);
        assert_eq!(exchange.take_reply(a, first.ticket), Some(parent.clone()));
        assert_eq!(exchange.take_reply(a, first.ticket), None);
        assert!(matches!(
            exchange.receive(&requests[1]).unwrap().body,
            CallbackBody::Wait(_)
        ));
        assert!(exchange.end(a));
        assert!(!exchange.end(a));
        exchange.begin(b, &Id::String("rpc:2".into())).unwrap();
        assert!(!exchange.end(a));
        assert!(exchange.receive(&requests[0]).is_err());
        assert_eq!(exchange.take_reply(a, 2), None);
    }
}

mod process;
pub use process::{CompletionError, PackProcess, PackProgram, ProcessEvent};

mod bind;
pub use bind::{MemoryCallbacks, bind_callback};

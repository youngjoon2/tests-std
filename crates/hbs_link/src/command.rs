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
    /// The active request runs a test (ADR 0076): it may send `test.ask` and nothing else, and
    /// a command may not send it.
    test: bool,
    next: u64,
    pending: Option<(u64, Id)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallbackBody {
    Invoke(hbs_wire::command::Invoke),
    Wait(hbs_wire::command::Wait),
    Record(hbs_wire::command::Record),
    /// A line of the running test.
    Ask(hbs_wire::program::Ask),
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
                detail: "invalid_parent".into(),
                raw: None,
            });
        }
        self.active = Some((invocation, id.clone()));
        self.test = false;
        self.next = 0;
        self.pending = None;
        Ok(())
    }
    /// The same for the run of a test.
    pub fn begin_test(
        &mut self,
        invocation: hbs_engine::command::Invocation,
        id: &Id,
    ) -> Result<(), Refused> {
        self.begin(invocation, id)?;
        self.test = true;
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
        let (id, method) = match &message.kind {
            MessageKind::Request { id, .. }
                if self.test && method == hbs_wire::program::Method::Ask.as_str() =>
            {
                (id, None)
            }
            _ => callback(message)
                .filter(|_| !self.test)
                .map(|(id, method)| (id, Some(method)))
                .ok_or_else(|| refuse("unknown_callback".into()))?,
        };
        let (invocation, Id::String(parent)) = self
            .active
            .as_ref()
            .ok_or_else(|| refuse("parent_closed".into()))?
        else {
            return Err(refuse("invalid_parent".into()));
        };
        let params = raw.ok_or_else(|| refuse("invalid_body".into()))?;
        macro_rules! decode {
            ($t:ty) => {{
                let received = <$t>::decode(params).map_err(|_| refuse("invalid_body".into()))?;
                if !received.unknown_fields.is_empty() {
                    return Err(refuse("unknown_field".into()));
                }
                if received.value.parent != *parent {
                    return Err(refuse("parent_mismatch".into()));
                }
                received.value
            }};
        }
        let body = match method {
            None => CallbackBody::Ask(decode!(hbs_wire::program::Ask)),
            Some(Method::Invoke) => {
                let call = decode!(hbs_wire::command::Invoke);
                // A callback's argument is a value: this host resolves no secret's marker.
                if call.args.iter().any(|(_, arg)| arg.value().is_none()) {
                    return Err(refuse("invalid_body".into()));
                }
                CallbackBody::Invoke(call)
            }
            Some(Method::Wait) => CallbackBody::Wait(decode!(hbs_wire::command::Wait)),
            Some(Method::Record) => CallbackBody::Record(decode!(hbs_wire::command::Record)),
            Some(Method::Run) => return Err(refuse("unknown_callback".into())),
        };
        if self.pending.is_some() {
            return Err(refuse("callback_pending".into()));
        }
        self.next = self
            .next
            .checked_add(1)
            .ok_or_else(|| refuse("callback_limit".into()))?;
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
    /// Package P3-N3W: a callback whose argument is a secret's marker is refused as a body this
    /// host does not read, and leaves no callback pending. Catches the marker let through to the
    /// device call, and a refused callback that blocks the next one.
    #[test]
    fn a_callback_with_a_marker_for_an_argument_is_refused() {
        use hbs_wire::device::Body;
        use hbs_wire::session::{ArgSlot, SecretMarker};
        let line = include_str!("../../../fixtures/s5/control/command.transcript")
            .lines()
            .filter_map(|line| line.strip_prefix("< "))
            .next()
            .unwrap();
        let plain = Message::parse(line.as_bytes()).unwrap();
        let params = plain.field("params").unwrap();
        let mut call = hbs_wire::command::Invoke::decode(params).unwrap().value;
        call.args.push((
            "key".to_owned(),
            ArgSlot::Marker(SecretMarker::Stored(
                hbs_schema::Name::new("diag_key").unwrap(),
            )),
        ));
        let marked = line.replace(params.get(), call.encode().unwrap().get());
        let marked = Message::parse(marked.as_bytes()).unwrap();
        let mut exchange = Exchange::default();
        exchange
            .begin(Invocation(1), &Id::String("rpc:2".into()))
            .unwrap();
        assert_eq!(
            exchange.receive(&marked).unwrap_err().detail,
            "invalid_body"
        );
        assert!(exchange.receive(&plain).is_ok());
    }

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
        let parent = Id::String("rpc:2".into());
        let a = Invocation(1);
        let b = Invocation(2);
        assert!(exchange.receive(&requests[0]).is_err());
        exchange.begin(a, &parent).unwrap();
        let first = exchange.receive(&requests[0]).unwrap();
        assert!(matches!(first.body, CallbackBody::Invoke(_)));
        assert!(exchange.receive(&requests[1]).is_err());
        assert_eq!(exchange.take_reply(b, first.ticket), None);
        assert_eq!(
            exchange.take_reply(a, first.ticket),
            Some(Id::String("rpc:1".into()))
        );
        assert_eq!(exchange.take_reply(a, first.ticket), None);
        assert!(matches!(
            exchange.receive(&requests[1]).unwrap().body,
            CallbackBody::Wait(_)
        ));
        assert!(exchange.end(a));
        assert!(!exchange.end(a));
        exchange.begin(b, &Id::String("rpc:3".into())).unwrap();
        assert!(!exchange.end(a));
        assert!(exchange.receive(&requests[0]).is_err());
        assert_eq!(exchange.take_reply(a, 2), None);
    }
}

/// A fault of a code command's connection (package FU3-ENG E3, E4). `detail` is what the run
/// host gives the engine, which keeps it as a call's detail in the record: the bytes of before,
/// whatever the console's language. `words` is the same fault for a person, in each language,
/// with no `Debug` form of another crate's value: what `hbs pack test` shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub detail: String,
    pub words: LocalizedText,
}

impl Fault {
    /// A fault whose detail is its English words.
    pub fn said(words: LocalizedText) -> Self {
        Self {
            detail: words.english.clone(),
            words,
        }
    }

    /// A fault whose detail stays `detail` while a person reads `words`.
    pub fn kept(detail: String, words: LocalizedText) -> Self {
        Self { detail, words }
    }

    /// A value the codec refused to encode: its `Debug` as the detail (the bytes the record kept
    /// before FU3-ENG), the codec's words for a person. The one maker of this fault, for the
    /// command connection and the run host's values (`hbs_cli`'s `packs/command/values.rs`);
    /// before BB3-FIX-FN each had its own copy.
    pub fn unencodable(error: &WireError) -> Self {
        Self::kept(
            format!("{error:?}"),
            LocalizedText::render(|lang| error.message_in(lang)),
        )
    }
}

use hbs_schema::language::LocalizedText;
use hbs_wire::WireError;

mod process;
pub use process::{CompletionError, PackProcess, PackProgram, ProcessEvent};

mod bind;
pub use bind::{MemoryCallbacks, bind_callback};

pub mod program;

//! Safety results and the append-only fault simulator journal (28.8, 29.2).

use hbs_rpc::Id;
use hbs_schema::Value;
use hbs_sim::{SimError, TwinReply};
use hbs_wire::device::SafeReasonKind;
use std::fs::File;
use std::io::Write;
use std::path::Path;

use crate::{faults::FaultStartError, serve, session::HostFault, text};

pub struct Journal(Option<Box<dyn Write>>);

struct JournalFile(File);

impl Write for JournalFile {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        // The fault gate watches size/last-write changes while this handle stays open.
        // File::flush does not flush cached Windows file data and metadata.
        self.0.sync_all()
    }
}

impl Journal {
    pub fn open(path: Option<&Path>) -> Result<Self, FaultStartError> {
        let file = path
            .map(|path| {
                File::create_new(path).map_err(|error| FaultStartError::Invalid {
                    path: path.to_owned(),
                    detail: format!("the new journal cannot be created: {error}"),
                })
            })
            .transpose()?;
        Ok(Self(
            file.map(|file| Box::new(JournalFile(file)) as Box<dyn Write>),
        ))
    }

    pub fn received(&mut self, raw: &str) {
        if self.0.is_some() {
            self.write_line("received ", raw);
        }
    }

    pub fn safe_line(&mut self, line: &str) {
        serve::note(line);
        self.write(line);
    }

    pub fn fault(&mut self, id: &Id, method: &str, fault: HostFault) {
        let kind = match fault {
            HostFault::None => return,
            HostFault::NoReply => "no_reply".to_owned(),
            HostFault::LateReply => "late_reply".to_owned(),
            HostFault::Exit(code) => format!("exit {code}"),
        };
        let id = match id {
            Id::String(value) => format!("string {value}"),
            Id::Number(value) => format!("number {value}"),
            Id::Null => "null".to_owned(),
        };
        self.write(&format!("fault {id}; {method}; {kind}"));
    }

    fn write(&mut self, line: &str) {
        if self.0.is_some() {
            self.write_line("", &text::one_line(line));
        }
    }

    fn write_line(&mut self, prefix: &str, line: &str) {
        let Some(file) = self.0.as_mut() else { return };
        let bytes = format!("hbs-sim: {prefix}{line}\n");
        if let Err(error) = file.write_all(bytes.as_bytes()).and_then(|()| file.flush()) {
            serve::note(&format!(
                "the journal cannot be written; no later line will be written: {error}"
            ));
            self.0 = None;
        }
    }
}

pub fn reason(reply: &Result<TwinReply, SimError>) -> Option<(SafeReasonKind, String)> {
    use SafeReasonKind::{DeviceRejected, Rejected, Unsupported, WorldError};
    Some(match reply {
        Ok(TwinReply::Done { .. }) => return None,
        Ok(TwinReply::Unsupported) => (Unsupported, "the twin does not model this verb".to_owned()),
        Ok(TwinReply::Rejected { detail }) => {
            (Rejected, format!("the twin refuses the call: {detail}"))
        }
        Ok(TwinReply::OutsideRating { detail }) => (
            DeviceRejected,
            format!("the twin's rating refuses the call: {detail}"),
        ),
        Ok(TwinReply::Refused { detail }) => (DeviceRejected, detail.clone()),
        Ok(other) => (
            WorldError,
            format!("the twin gave an unknown answer: {other:?}"),
        ),
        Err(error) => (
            WorldError,
            format!("the world has no answer: {}", text::sim_error(error)),
        ),
    })
}

pub fn value(value: &Value) -> Result<String, String> {
    Ok(match value {
        Value::Quantity(value) => value.to_string(),
        Value::Int(value) => value.to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Text(value) | Value::Path(value) => value.clone(),
        Value::Word(value) => value.as_str().to_owned(),
        Value::Address(value) => format!("0x{value:x}"),
        Value::Bytes(value) => {
            let mut out = String::from("hex\"");
            for byte in value {
                out.push_str(&format!("{byte:02x}"));
            }
            out.push('"');
            out
        }
        other => {
            return Err(format!(
                "the read returned a value without a model-text spelling: {other:?}"
            ));
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, io, rc::Rc};

    struct Fails {
        bytes: Rc<RefCell<Vec<u8>>>,
        flushes: Rc<RefCell<usize>>,
        fail_flush: bool,
    }
    impl Write for Fails {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if !self.fail_flush {
                return Err(io::Error::other("injected write failure"));
            }
            self.bytes.borrow_mut().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            *self.flushes.borrow_mut() += 1;
            Err(io::Error::other("injected flush failure"))
        }
    }

    #[test]
    fn the_first_failed_write_or_flush_disables_all_later_journal_lines() {
        for fail_flush in [false, true] {
            let bytes = Rc::new(RefCell::new(Vec::new()));
            let flushes = Rc::new(RefCell::new(0));
            let mut journal = Journal(Some(Box::new(Fails {
                bytes: bytes.clone(),
                flushes: flushes.clone(),
                fail_flush,
            })));
            journal.safe_line("eof-safe d1 no plan");
            journal.safe_line("eof-safe d2 empty plan");
            journal.safe_line("eof-safe end");
            assert_eq!(*flushes.borrow(), usize::from(fail_flush));
            assert_eq!(
                &*bytes.borrow(),
                if fail_flush {
                    b"hbs-sim: eof-safe d1 no plan\n".as_slice()
                } else {
                    &[]
                }
            );
            assert!(journal.0.is_none());
        }
    }

    #[test]
    fn eof_values_have_model_text_spellings_and_reason_kinds_are_distinct() {
        use hbs_schema::{Name, Quantity, UnitTable};
        let name = |text: &str| Name::new(text).unwrap();
        for (input, expected) in [
            (
                Value::Quantity(Quantity::parse("12 V", &UnitTable::product()).unwrap()),
                "12 V",
            ),
            (Value::Int(-4), "-4"),
            (Value::Bool(true), "true"),
            (Value::Bool(false), "false"),
            (Value::Word(name("off")), "off"),
            (Value::Address(0xabcdef), "0xabcdef"),
            (Value::Bytes(vec![0, 0xff]), "hex\"00ff\""),
            (Value::Text("x\r\ny".into()), "x\r\ny"),
            (Value::Path("../app.elf".into()), "../app.elf"),
        ] {
            assert_eq!(value(&input), Ok(expected.to_owned()));
        }
        for (reply, expected) in [
            (Ok(TwinReply::Unsupported), SafeReasonKind::Unsupported),
            (
                Ok(TwinReply::Rejected {
                    detail: "bad args".into(),
                }),
                SafeReasonKind::Rejected,
            ),
            (
                Ok(TwinReply::OutsideRating {
                    detail: "rating".into(),
                }),
                SafeReasonKind::DeviceRejected,
            ),
            (
                Ok(TwinReply::Refused {
                    detail: "fault".into(),
                }),
                SafeReasonKind::DeviceRejected,
            ),
            (
                Err(SimError::UnknownRole(name("absent"))),
                SafeReasonKind::WorldError,
            ),
        ] {
            assert_eq!(reason(&reply).map(|(kind, _)| kind), Some(expected));
        }
        assert_eq!(reason(&Ok(TwinReply::Done { values: Vec::new() })), None);
    }
}

//! Safety results and the append-only fault simulator journal (28.8, 29.2).

use hbs_rpc::Id;
use hbs_schema::language::{LocalizedText, RawSource};
use hbs_schema::{Value, human_text};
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
                    detail: crate::text::raw_after(
                        format!("the new journal cannot be created: {error}"),
                        "새 일지를 만들 수 없음",
                        RawSource::Os,
                        &error,
                    ),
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
            serve::say(&crate::text::raw_after(
                format!("the journal cannot be written; no later line will be written: {error}"),
                "일지에 쓸 수 없어 뒤의 줄은 쓰지 않음",
                RawSource::Os,
                &error,
            ));
            self.0 = None;
        }
    }
}

/// The reason word and the words of a safe entry the world did not carry out; `None` for one
/// it carried out. The words go out as the English half ([`text::on_wire`], [`text::on_console`]).
pub fn reason(reply: &Result<TwinReply, SimError>) -> Option<(SafeReasonKind, LocalizedText)> {
    use SafeReasonKind::{DeviceRejected, Rejected, Unsupported, WorldError};
    Some(match reply {
        Ok(TwinReply::Done { .. }) => return None,
        Ok(TwinReply::Unsupported) => (
            Unsupported,
            human_text!(
                "the twin does not model this verb",
                "쌍둥이가 이 동작을 모델링하지 않음"
            ),
        ),
        Ok(TwinReply::Rejected { detail }) => (
            Rejected,
            human_text!(
                |lang| "the twin refuses the call: {}",
                "쌍둥이가 호출을 거부함: {}",
                detail.text(lang)
            ),
        ),
        Ok(TwinReply::OutsideRating { detail }) => (
            DeviceRejected,
            human_text!(
                |lang| "the twin's rating refuses the call: {}",
                "쌍둥이의 정격이 호출을 거부함: {}",
                detail.text(lang)
            ),
        ),
        // The text the fault plan's `reject` fault wrote: outside text, as written.
        Ok(TwinReply::Refused { detail }) => (DeviceRejected, LocalizedText::raw(detail.clone())),
        // An answer a later contract adds (`TwinReply` is `#[non_exhaustive]`): its `Debug`
        // text is the value this version does not know (`ux.md` 3, 13.2).
        Ok(other) => (
            WorldError,
            LocalizedText {
                english: format!("the twin gave an unknown answer: {other:?}"),
                korean: format!("쌍둥이가 모르는 답을 줌: 이 버전이 모르는 값 {other:?}"),
            },
        ),
        Err(error) => (
            WorldError,
            human_text!(
                |lang| "the world has no answer: {}",
                "세계에 답이 없음: {}",
                text::sim_error(error).text(lang)
            ),
        ),
    })
}

/// A value of a confirming read in the model text's spelling (29.2), or why it has none.
pub fn value(value: &Value) -> Result<String, LocalizedText> {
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
        // The English keeps the `Debug` text it had; the Korean names the value in words.
        other => {
            let korean = match other {
                Value::Role(role) => format!("역할 {}", role.as_str()),
                Value::Unit(unit) => format!("단위 {}", unit.symbol),
                unknown => format!("이 버전이 모르는 값 {unknown:?}"),
            };
            return Err(LocalizedText {
                english: format!(
                    "the read returned a value without a model-text spelling: {other:?}"
                ),
                korean: format!("읽기가 모델 글의 철자가 없는 값을 돌려줌: {korean}"),
            });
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

    /// The twin's own words of a refusal, as `hbs_sim` pairs them (UXR-L1).
    fn twin_words(english: &str, korean: &str) -> LocalizedText {
        LocalizedText {
            english: english.to_owned(),
            korean: korean.to_owned(),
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
                    detail: twin_words("bad args", "잘못된 인자"),
                }),
                SafeReasonKind::Rejected,
            ),
            (
                Ok(TwinReply::OutsideRating {
                    detail: twin_words("rating", "정격"),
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

    /// The reasons of an entry not carried out and of a read without a spelling, in both
    /// languages: the Korean has no English prose, the twin's Korean words go into the Korean
    /// and its English words into the English, the fault plan's text stays as written in both,
    /// and the English is the text the wire and the EOF line carried before (`hbs_sim.md` 29.2,
    /// 30.4). The slips: the twin's English words in the Korean reason, a Korean template left as
    /// the English sentence, an English reason changed on its way to the pair.
    #[test]
    fn each_reason_is_said_in_both_languages_with_the_english_as_before() {
        use hbs_schema::{Name, UnitTable};
        let name = |text: &str| Name::new(text).unwrap();
        let reasons = [
            Ok(TwinReply::Unsupported),
            Ok(TwinReply::Rejected {
                detail: twin_words("bad args", "잘못된 인자"),
            }),
            Ok(TwinReply::OutsideRating {
                detail: twin_words("over 30 V", "30 V 넘음"),
            }),
            Err(SimError::UnknownRole(name("absent"))),
        ]
        .map(|reply| reason(&reply).unwrap().1);
        let english: Vec<&str> = reasons.iter().map(|text| text.english.as_str()).collect();
        assert_eq!(
            english,
            [
                "the twin does not model this verb",
                "the twin refuses the call: bad args",
                "the twin's rating refuses the call: over 30 V",
                "the world has no answer: role absent is not in the world",
            ]
        );
        for text in &reasons {
            crate::text::check::no_english_prose(&text.korean);
        }
        assert!(reasons[1].korean.ends_with(": 잘못된 인자"), "{reasons:?}");
        let refused = reason(&Ok(TwinReply::Refused {
            detail: "EXAMPLE refusal".to_owned(),
        }))
        .unwrap()
        .1;
        assert_eq!(refused, LocalizedText::raw("EXAMPLE refusal".to_owned()));
        let unit = UnitTable::product().lookup("V").unwrap().clone();
        let Err(no_spelling) = value(&Value::Unit(unit)) else {
            panic!("a unit value has a model-text spelling");
        };
        assert!(
            no_spelling
                .english
                .starts_with("the read returned a value without a model-text spelling: Unit("),
            "{no_spelling:?}"
        );
        assert!(no_spelling.korean.ends_with("단위 V"), "{no_spelling:?}");
        crate::text::check::no_english_prose(&no_spelling.korean);
    }
}

//! Bundle D on this process's stdin and stdout (`hbs_wire.md` 32 and "P2-C"; `hbs_catalog.md`,
//! "계산 코드 명령 팩 `calc`"): `initialize`, then `command.run` after `command.run`, each answered
//! in the order it came, until stdin ends.
//!
//! The program sends no request of its own: a computed command has no callback (ADR 0059 2).
//! Events are taken one at a time and every answer is written before the next request is taken,
//! so when the end of stdin is seen every request before it has its answer; then the output is
//! closed and the process ends with exit code 0 by itself (CALC-N2 acceptance 4). Exit code 1:
//! the connection broke (an answer could not be written or encoded, the input failed). There is
//! no other end, no setting and no environment variable.
//!
//! The waits have no limit (`block_on`, as `hbs-sim.exe` waits): the host bounds a command
//! process by its own real-time limit and ends its tree.

use std::io::Write;
use std::process::ExitCode;

use futures::StreamExt;
use futures::executor::block_on;
use hbs_rpc::{
    DevicePolicy, EndReason, Event, Events, Intake, Message, MessageKind, Outcome, RawValue, Server,
};
use hbs_schema::human_text;
use hbs_schema::language::{LocalizedText, RawSource};
use hbs_wire::command::{CommandOutput, ComputedValue, Finished, Method, Run};
use hbs_wire::device::{
    self, Body, ErrorData, ErrorKind, ErrorObject, Initialize, Initialized, PeerInfo, value_to_wire,
};
use hbs_wire::session::ArgSlot;
use hbs_wire::{Known, PROTOCOL, WireError};

use crate::calc::{self, Refusal, Stop};
use crate::text::{self, end_reason_korean, id_spelling, wire_fault};

/// `adapter.name` of the answer to `initialize` (the hand transcript `fixtures/s11/calc/`).
const PROGRAM_NAME: &str = "hbs-cmd-calc";

/// `adapter.version`: the package version of this build. The reference transcripts mask it.
const PROGRAM_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The one output every calc command declares.
const OUTPUT: &str = "value";

/// Every request is normal; a notification may be dropped (the host sends none to a command
/// program); a response pairs with nothing, since this program sends no request.
fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Notification { .. } => Intake::Lossy,
        MessageKind::Request { .. } | MessageKind::Response { .. } => Intake::Normal,
    }
}

/// Serves stdin and stdout until stdin ends (0) or the connection breaks (1).
pub fn run() -> ExitCode {
    let policy = DevicePolicy {
        classify,
        reserve: 0,
    };
    let (server, events) = match hbs_rpc::serve_stdio(policy) {
        Ok(served) => served,
        Err(error) => {
            say(&crate::text::raw_after(
                format!("stdin and stdout cannot be served: {error}"),
                "표준 입출력을 서빙할 수 없음",
                RawSource::Engine,
                &error,
            ));
            return ExitCode::from(1);
        }
    };
    let ended = serve(&server, events);
    // The answers already accepted are written, then the output closes.
    server.close_output();
    match ended {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            say(&why);
            ExitCode::from(1)
        }
    }
}

/// Answers the requests in the order they come until the end of stdin (`Ok`), or until the
/// connection breaks (`Err`, with why).
fn serve(server: &Server, mut events: Events) -> Result<(), LocalizedText> {
    let mut session = Session::default();
    loop {
        let Some(event) = block_on(events.next()) else {
            return Err(human_text!(
                "the event stream ended without an end reason",
                "사건 스트림이 끝난 까닭 없이 끝남"
            ));
        };
        match event {
            Event::Message(message) => match &message.kind {
                MessageKind::Request { id, method } => {
                    let body = match session.answer(method, message.field("params")) {
                        Ok(result) => Ok(result),
                        Err(refusal) => Err(error_body(&refusal).map_err(|error| {
                            human_text!(
                                |lang| "the error answer to {} cannot be encoded: {}",
                                "{}의 오류 답을 쓸 수 없음: {}",
                                method,
                                wire_fault(&error).text(lang)
                            )
                        })?),
                    };
                    let outcome = match &body {
                        Ok(result) => Outcome::Result(result),
                        Err(error) => Outcome::Error(error),
                    };
                    let receipt = server.respond(id, outcome).map_err(|error| {
                        crate::text::raw_after(
                            format!("the answer cannot be queued: {error}"),
                            "답을 큐에 넣을 수 없음",
                            RawSource::Engine,
                            &error,
                        )
                    })?;
                    block_on(receipt).map_err(|error| {
                        crate::text::raw_after(
                            format!("the answer cannot be written: {error}"),
                            "답을 쓸 수 없음",
                            RawSource::Engine,
                            &error,
                        )
                    })?;
                }
                MessageKind::Notification { method } => {
                    say(&human_text!(
                        "a notification {method} is not answered",
                        "답하지 않는 알림: {method}"
                    ));
                }
                MessageKind::Response { id, .. } => {
                    say(&LocalizedText {
                        english: format!("a response {id:?} pairs with no request of this program"),
                        korean: format!(
                            "이 프로그램의 요청과 짝이 없는 응답: id {}",
                            id_spelling(id)
                        ),
                    });
                }
            },
            Event::Fault(error) => say(&crate::text::raw_after(
                format!("a line is not taken: {error}"),
                "받지 않은 줄",
                RawSource::Engine,
                &error,
            )),
            Event::Dropped(count) => say(&dropped(count.messages, count.faults)),
            Event::Stderr(_) | Event::StderrDropped(_) => {
                say(&human_text!(
                    "an event of a launched child's stderr is not expected here",
                    "띄운 자식의 stderr 사건은 여기서 기대하지 않음"
                ));
            }
            Event::Ended(EndReason::InputClosed) => return Ok(()),
            // The English keeps the `Debug` text of the reason it had; the Korean says it in
            // words.
            Event::Ended(reason) => {
                return Err(LocalizedText {
                    english: format!("the connection ended: {reason:?}"),
                    korean: format!("연결이 끝남: {}", end_reason_korean(&reason)),
                });
            }
        }
    }
}

/// What the connection has agreed so far.
#[derive(Default)]
struct Session {
    /// Whether an `initialize` was answered.
    greeted: bool,
}

impl Session {
    /// The result body of one request, or the refusal its error answer says.
    fn answer(
        &mut self,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<Box<RawValue>, Refusal> {
        if method == device::Method::Initialize.as_str() {
            return self.initialize(params);
        }
        if method == Method::Run.as_str() {
            if !self.greeted {
                return Err(rejected(human_text!(
                    "command.run before initialize",
                    "initialize 전에 온 command.run"
                )));
            }
            return command(params);
        }
        Err(Refusal {
            kind: ErrorKind::Unsupported,
            detail: human_text!(
                "{method} is not a method of a code command program",
                "코드 명령 프로그램의 메서드가 아님: {method}"
            ),
        })
    }

    /// `initialize`: protocol 1, once. The answer echoes the pack digest the host greets with:
    /// this program does not read its pack's files.
    fn initialize(&mut self, params: Option<&RawValue>) -> Result<Box<RawValue>, Refusal> {
        let request: Initialize = read(params)?;
        if request.protocol != PROTOCOL {
            let given = request.protocol;
            return Err(rejected(human_text!(
                "protocol {given} is not protocol {PROTOCOL}",
                "받지 않는 프로토콜 {given}: 이 프로그램의 프로토콜은 {PROTOCOL}"
            )));
        }
        if self.greeted {
            return Err(rejected(human_text!(
                "initialize after initialize",
                "두 번째 initialize"
            )));
        }
        let body = Initialized {
            protocol: PROTOCOL,
            adapter: PeerInfo {
                name: PROGRAM_NAME.to_owned(),
                version: PROGRAM_VERSION.to_owned(),
            },
            manifest_sha256: request.manifest_sha256,
            eof_deadline_ms: None,
            latency_bound_ms: None,
        }
        .encode()
        .map_err(|error| {
            rejected(human_text!(
                |lang| "the answer cannot be encoded: {}",
                "답을 쓸 수 없음: {}",
                wire_fault(&error).text(lang)
            ))
        })?;
        self.greeted = true;
        Ok(body)
    }
}

/// `command.run`: the result of the calculation (`done` with its one output, or `failed` with
/// the reason's word in `detail`), or the refusal of the call.
fn command(params: Option<&RawValue>) -> Result<Box<RawValue>, Refusal> {
    let run: Run = read(params)?;
    if !run.roles.is_empty() {
        return Err(rejected(human_text!(
            "a calc command takes no role",
            "calc 명령은 역할을 받지 않음"
        )));
    }
    if run.artifact_dir.is_some() {
        return Err(rejected(human_text!(
            "a calc command makes no artifact",
            "calc 명령은 아티팩트를 만들지 않음"
        )));
    }
    let mut args = Vec::with_capacity(run.args.len());
    for (name, arg) in run.args {
        let ArgSlot::Value(value) = arg else {
            return Err(rejected(human_text!(
                "argument {name}: a secret's marker, not a value",
                "인자 {name}: 값이 아니라 비밀의 표지"
            )));
        };
        args.push((name, value));
    }
    let finished = match calc::run(&run.command, &args) {
        Ok(value) => {
            let spelled = value_to_wire(&value).map_err(|error| {
                rejected(human_text!(
                    |lang| "the value cannot be encoded: {}",
                    "값을 쓸 수 없음: {}",
                    wire_fault(&error).text(lang)
                ))
            })?;
            Finished {
                outcome: Known::Known(device::Outcome::Done),
                outputs: vec![(
                    OUTPUT.to_owned(),
                    CommandOutput::Computed(ComputedValue {
                        value: spelled.value,
                        unit: spelled.unit,
                        kind: spelled.kind,
                    }),
                )],
                detail: None,
                artifacts: None,
            }
        }
        Err(Stop::Failed(failure)) => Finished {
            outcome: Known::Known(device::Outcome::Failed),
            outputs: Vec::new(),
            detail: Some(failure.word().to_owned()),
            artifacts: None,
        },
        Err(Stop::Refused(refusal)) => return Err(refusal),
    };
    finished.encode().map_err(|error| {
        rejected(human_text!(
            |lang| "the result cannot be encoded: {}",
            "결과를 쓸 수 없음: {}",
            wire_fault(&error).text(lang)
        ))
    })
}

fn rejected(detail: LocalizedText) -> Refusal {
    Refusal {
        kind: ErrorKind::Rejected,
        detail,
    }
}

/// The params of a request as `T`: present, of its shape, with no member this version does not
/// know.
fn read<T: Body>(params: Option<&RawValue>) -> Result<T, Refusal> {
    let params = params.ok_or_else(|| {
        rejected(human_text!(
            "the request has no params",
            "요청에 `params` 없음"
        ))
    })?;
    let received = T::decode(params).map_err(|error| {
        rejected(human_text!(
            |lang| "the params are not understood: {}",
            "`params` 읽지 못함: {}",
            wire_fault(&error).text(lang)
        ))
    })?;
    if !received.unknown_fields.is_empty() {
        let unknown = received.unknown_fields.join(", ");
        return Err(rejected(human_text!(
            "the params hold members this program does not know: {unknown}",
            "`params` 안의 이 프로그램이 모르는 멤버: {unknown}"
        )));
    }
    Ok(received.value)
}

/// The error body of a refusal: its kind's code and spelling, and the English half of its text
/// as `detail` ([`text::on_wire`]).
fn error_body(refusal: &Refusal) -> Result<Box<RawValue>, WireError> {
    ErrorObject {
        code: refusal.kind.code(),
        message: refusal.kind.as_str().to_owned(),
        data: ErrorData {
            kind: Known::Known(refusal.kind),
            detail: Some(text::on_wire(&refusal.detail)),
        },
    }
    .encode()
}

/// The line of the lines `hbs_rpc` dropped: one notification, two malformed lines (singular at
/// 1, `ux.md` 13.3).
fn dropped(messages: u64, faults: u64) -> LocalizedText {
    let notifications = if messages == 1 {
        "notification"
    } else {
        "notifications"
    };
    let lines = if faults == 1 { "line" } else { "lines" };
    human_text!(
        "dropped {messages} {notifications} and {faults} malformed {lines}",
        "알림 {messages}개와 잘못된 줄 {faults}개를 버림"
    )
}

/// [`note`] of a paired text: its English half ([`text::on_console`]), since the program reads
/// no language setting.
fn say(text: &LocalizedText) {
    note(text::on_console(text));
}

/// One line on stderr, `hbs-cmd-calc: <text>`; a control character is written as its control
/// picture, so the line stays one line. A failed write to stderr leaves no place to report to.
fn note(text: &str) {
    let line: String = text
        .chars()
        .map(|letter| match u32::from(letter) {
            code @ 0..=0x1f => char::from_u32(0x2400 + code).unwrap_or(letter),
            0x7f => '\u{2421}',
            _ => letter,
        })
        .collect();
    let _ = writeln!(std::io::stderr().lock(), "{PROGRAM_NAME}: {line}");
}

#[cfg(test)]
mod tests {
    use hbs_rpc::RawValue;
    use hbs_wire::command::{Method, Run};
    use hbs_wire::device::{Body, ErrorKind, ErrorObject};
    use hbs_wire::session::{ArgSlot, SecretMarker};

    use super::{Session, dropped, error_body};
    use crate::text::check::no_english_prose;

    /// The refusals of a request, from the real session: a run before `initialize`, a method of
    /// no command program, params that are absent or not an object. Each says why in both
    /// languages; the Korean has no English prose outside its spellings, and the error answer
    /// carries exactly the English half, the bytes the hand transcript holds. The slips: a
    /// Korean template left as the English sentence, the Korean half sent on the wire, an
    /// English text changed on its way to the pair.
    #[test]
    fn a_refused_request_says_why_in_both_languages_and_the_wire_carries_the_english() {
        let mut session = Session::default();
        let not_object = RawValue::from_string("[]".to_owned()).unwrap();
        let cases = [
            (
                session.answer(Method::Run.as_str(), None),
                "command.run before initialize",
            ),
            (
                session.answer("device.open", None),
                "device.open is not a method of a code command program",
            ),
            (
                session.answer("initialize", None),
                "the request has no params",
            ),
            (
                session.answer("initialize", Some(&not_object)),
                "the params are not understood: NotObject",
            ),
        ];
        for (answer, english) in cases {
            let refusal = answer.err().unwrap();
            assert_eq!(refusal.detail.english, english);
            no_english_prose(&refusal.detail.korean);
            let body = error_body(&refusal).unwrap();
            let error = ErrorObject::decode(&body).unwrap().value;
            assert_eq!(error.data.detail.as_deref(), Some(english));
        }
    }

    /// Package P3-N3W: a run with a folder for artifacts or with a secret's marker for an argument
    /// is refused, in both languages. Catches the folder ignored, so that the command would seem
    /// to have made no artifact, and a marker left out of a calculation.
    #[test]
    fn a_run_with_a_folder_or_a_marker_is_refused() {
        let run = Run {
            command: "calc.difference@1".to_owned(),
            args: Vec::new(),
            roles: Vec::new(),
            deadline_ms: 1000,
            artifact_dir: None,
        };
        let name = hbs_schema::Name::new("diag_key").unwrap();
        let marker = ArgSlot::Marker(SecretMarker::Stored(name));
        for (run, english) in [
            (
                Run {
                    artifact_dir: Some(r"C:\EXAMPLE\cmd1".to_owned()),
                    ..run.clone()
                },
                "a calc command makes no artifact",
            ),
            (
                Run {
                    args: vec![("a".to_owned(), marker)],
                    ..run
                },
                "argument a: a secret's marker, not a value",
            ),
        ] {
            let mut session = Session { greeted: true };
            let params = run.encode().unwrap();
            let refusal = session
                .answer(Method::Run.as_str(), Some(&params))
                .err()
                .unwrap();
            assert_eq!(refusal.kind, ErrorKind::Rejected);
            assert_eq!(refusal.detail.english, english);
            no_english_prose(&refusal.detail.korean);
        }
    }

    /// The count line says one in the singular. The slips: `1 notifications`, `1 lines`, the
    /// English count line in the Korean.
    #[test]
    fn the_count_line_says_one_in_the_singular() {
        assert_eq!(
            dropped(1, 1).english,
            "dropped 1 notification and 1 malformed line"
        );
        let more = dropped(2, 0);
        assert_eq!(
            more.english,
            "dropped 2 notifications and 0 malformed lines"
        );
        assert_eq!(more.korean, "알림 2개와 잘못된 줄 0개를 버림");
    }
}

//! The control owner never waits for a device reply or writes the run record.
use crate::bench::service::{self, Command, Service};
use crate::run_bridge::{Diagnostics, RunBridge, Signal, Update};
use crate::{
    CliError, EngineCode, ExpectedInput, ExpectedRunDigest, HostLimits, ImageOverride, InputRef,
    Install, RunExpectations, RunRequest,
};
use futures::{Stream, future::poll_fn};
use hbs_record::ControlLoss;
use hbs_rpc::{Event, Events, Id, Intake, Message, MessageKind, Outcome, Server};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Digest, Name};
use hbs_wire::{
    Known, control as c,
    device::{Body, PeerInfo},
};
use std::{
    io::Write,
    path::PathBuf,
    pin::Pin,
    sync::Arc,
    task::Poll,
    time::{Duration, Instant},
};

const HEARTBEAT_LIMIT: Duration = Duration::from_millis(3000);
const FINAL_WRITE_LIMIT: Duration = Duration::from_secs(5);

pub(crate) fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Request { method, .. }
            if c::Method::parse(method)
                .is_some_and(|method| method.class() == hbs_wire::device::MessageClass::Urgent) =>
        {
            Intake::Urgent
        }
        _ => Intake::Normal,
    }
}

pub(crate) fn failure(words: LocalizedText) -> CliError {
    CliError::Control { words }
}

/// A fault of the control transport (`hbs_rpc`) in its own words after the engine's raw
/// marker ([`transport_words`]).
fn transport_fault(error: &hbs_rpc::Error) -> CliError {
    failure(transport_words(error))
}

/// A control message this version could not encode: the wire's words (`text::line_fault_in`).
fn unencodable(error: &hbs_wire::WireError) -> CliError {
    failure(hbs_schema::human_text!(
        |lang| "could not encode a control message: {}",
        "제어 메시지를 인코딩하지 못함: {}",
        crate::text::line_fault_in(lang, error)
    ))
}

/// The body of a control request or notification, or why its params are not one, in both
/// languages (FX-CLI3): no params, params the wire cannot read as this method's body (the
/// wire's own fault, `text::line_fault_in`), or members this version does not know. The line
/// received follows as it was received.
fn body_in<T: Body>(message: &Message) -> Result<T, LocalizedText> {
    let raw = message.field("params").ok_or_else(|| {
        hbs_schema::human_text!(
            "the message has no params: {}",
            "메시지에 params가 없다: {}",
            message.raw()
        )
    })?;
    let body = T::decode(raw).map_err(|error| {
        hbs_schema::human_text!(
            |lang| "the params are not the body of this method: {}: {}",
            "params가 이 메서드의 몸이 아니다: {}: {}",
            crate::text::line_fault_in(lang, &error),
            message.raw()
        )
    })?;
    if !body.unknown_fields.is_empty() {
        return Err(hbs_schema::human_text!(
            "the params hold members this version does not know ({}): {}",
            "params에 이 버전이 모르는 멤버가 있다({}): {}",
            body.unknown_fields.join(", "),
            message.raw()
        ));
    }
    Ok(body.value)
}

/// [`body_in`] with the English words as a control fault: they can reach the wire as a
/// refusal's detail, which stays the same whatever `--lang` chose.
fn body<T: Body>(message: &Message) -> Result<T, CliError> {
    body_in(message).map_err(failure)
}

/// The engine's diagnostic line of a notification whose params are not its body, in the
/// console's language (stderr only).
fn say_body_fault(err: &mut dyn Write, why: &LocalizedText) {
    crate::text::say(
        err,
        control_words(why).text(crate::presentation::language()),
    );
}

/// The words of a control fault in both languages, in the form of the `Control` row of
/// `hbs_cli.md` 22.3 (`hbs: Engine control: Unavailable (<why>)`).
fn control_words(why: &LocalizedText) -> LocalizedText {
    LocalizedText::render(|lang| error_message_in(lang, &CliError::Control { words: why.clone() }))
}

/// The wire form of words in both languages (`reason`, `{en, ko}`).
fn wire_words(words: LocalizedText) -> Box<c::ErrorReason> {
    Box::new(c::ErrorReason {
        english: words.english,
        korean: words.korean,
    })
}

fn respond<T: Body>(server: &Server, id: &Id, body: &T) -> Result<hbs_rpc::Receipt, CliError> {
    let raw = body.encode().map_err(|error| unencodable(&error))?;
    server
        .respond(id, Outcome::Result(&raw))
        .map_err(|error| transport_fault(&error))
}

fn notify<T: Body>(
    server: &Server,
    method: c::Method,
    body: &T,
) -> Result<hbs_rpc::Receipt, CliError> {
    let raw = body.encode().map_err(|error| unencodable(&error))?;
    server
        .notify(method.as_str(), Some(&raw))
        .map_err(|error| transport_fault(&error))
}

/// The answer to a bench run start (FR-FNB-14): without an open bench the refusal is
/// `invalid_request / no_open_bench` and nothing is dispatched; a refusal of the service keeps
/// its own kind (`io` for a closed work channel, `busy` for a request in progress) without that
/// detail.
fn start_refusal(
    connected: bool,
    dispatch: impl FnOnce() -> Result<(), c::ErrorKind>,
) -> Result<(), (c::ErrorKind, Option<String>)> {
    if !connected {
        return Err((
            c::ErrorKind::InvalidRequest,
            Some("no_open_bench".to_owned()),
        ));
    }
    dispatch().map_err(|kind| (kind, None))
}

fn reject(
    server: &Server,
    id: &Id,
    kind: c::ErrorKind,
    detail: Option<String>,
) -> Result<hbs_rpc::Receipt, CliError> {
    refuse(server, id, kind, detail, None)
}

/// An error reply with the host's two-language reason when it has one (FR-FNB-3).
fn refuse(
    server: &Server,
    id: &Id,
    kind: c::ErrorKind,
    detail: Option<String>,
    reason: Option<hbs_schema::language::LocalizedText>,
) -> Result<hbs_rpc::Receipt, CliError> {
    let object = c::ErrorObject {
        code: kind.code(),
        message: kind.as_str().to_owned(),
        data: c::ErrorData {
            kind: Known::Known(kind),
            detail,
            reason: reason.map(|reason| {
                Box::new(c::ErrorReason {
                    english: reason.english,
                    korean: reason.korean,
                })
            }),
        },
    };
    let raw = object.encode().map_err(|error| unencodable(&error))?;
    server
        .respond(id, Outcome::Error(&raw))
        .map_err(|error| transport_fault(&error))
}

/// Closes the control output after the answers already accepted and waits for the last of them,
/// `receipt`, to be written ([`written`]).
fn finish_output(server: &Server, receipt: hbs_rpc::Receipt) -> Result<(), CliError> {
    server.close_output();
    written(receipt)
}

/// Waits, within [`FINAL_WRITE_LIMIT`], for the frame of `receipt` to be written by an output
/// already closed. A write that failed is said in the transport's words after their caption, as
/// the engine says a fault of its channel ([`transport_words`]); before (BB3 FN-F2), in the
/// error's `Display`, whose kind is a `Debug` spelling.
fn written(mut receipt: hbs_rpc::Receipt) -> Result<(), CliError> {
    hbs_rpc::wait_until(&mut receipt, FINAL_WRITE_LIMIT)
        .map_err(|_| {
            failure(hbs_schema::human_text!(
                "control output did not finish before its deadline",
                "제어 출력이 기한 안에 끝나지 않음"
            ))
        })?
        .map_err(|error| transport_fault(&error))
}

/// A fault of the control channel in the transport's own words (`hbs_rpc`'s `said`, FU3-ENG F4)
/// after the engine's raw marker (`ux.md` 13.1, the named limit): `Engine raw text: <operation>
/// · <detail>…`.
fn transport_words(error: &hbs_rpc::Error) -> LocalizedText {
    crate::presentation::raw(crate::presentation::Raw::Engine, error.said())
}

/// The engine's line of an event of its control input that ends its reading, or `None` for the
/// end of the input by its close (`EndReason::InputClosed` and the other ends that are no
/// fault): a fault, the end of the input by a fault (a read that failed, a reader that stopped,
/// FN-F13 of BB3: before, that end said nothing), and an event the engine does not take.
fn loss_line(event: &Event) -> Option<String> {
    let reason = match event {
        Event::Fault(error) | Event::Ended(hbs_rpc::EndReason::Fault(error)) => {
            transport_words(error)
                .text(crate::presentation::language())
                .to_owned()
        }
        Event::Ended(_) => return None,
        other => other.said(crate::presentation::label),
    };
    Some(crate::console_format!(
        "hbs: Engine control: Unavailable ({reason})",
        "hbs: 엔진 제어: 쓸 수 없음({reason})"
    ))
}

/// The run request of a start, or why the start cannot be one in both languages (FX-CLI3).
/// The English text is the `usage` refusal's detail as before.
fn request(start: c::Start) -> Result<RunRequest, LocalizedText> {
    let target = match (&start.target, start.bench_session) {
        (Known::Known(c::Target::Simulated), None) => hbs_engine::RunTarget::Simulated,
        (Known::Known(c::Target::Bench), Some(_)) => hbs_engine::RunTarget::Bench,
        _ => {
            return Err(hbs_schema::human_text!(
                "run target and bench session do not agree",
                "실행 대상과 벤치 세션이 맞지 않는다"
            ));
        }
    };
    let file = |input: c::InputFile| -> Result<ExpectedInput, LocalizedText> {
        if input.path.is_empty() {
            return Err(hbs_schema::human_text!(
                "an input path is empty",
                "입력 경로가 비었다"
            ));
        }
        let digest = Digest::new(&format!("sha256:{}", input.sha256)).ok_or_else(|| {
            hbs_schema::human_text!(
                "invalid input digest: {}",
                "입력 다이제스트가 올바르지 않다: {}",
                input.sha256
            )
        })?;
        Ok(ExpectedInput {
            path: PathBuf::from(input.path),
            digest,
        })
    };
    let chain = start
        .profile_chain
        .into_iter()
        .map(file)
        .collect::<Result<Vec<_>, _>>()?;
    let Some(leaf) = chain.first() else {
        return Err(hbs_schema::human_text!(
            "profile chain is empty",
            "프로필 사슬이 비었다"
        ));
    };
    let dut = InputRef {
        path: leaf.path.clone(),
        expected: Some(leaf.digest.clone()),
    };
    let tests = start
        .tests
        .into_iter()
        .map(|input| {
            file(input).map(|file| InputRef {
                path: file.path,
                expected: Some(file.digest),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if tests.is_empty() || start.output_parent.is_empty() {
        return Err(hbs_schema::human_text!(
            "tests or output parent is empty",
            "테스트나 출력 부모 폴더가 비었다"
        ));
    }
    let tags = start
        .selection
        .tags
        .iter()
        .map(|tag| {
            Name::new(tag).ok_or_else(|| {
                hbs_schema::human_text!("invalid tag: {tag}", "태그가 올바르지 않다: {tag}")
            })
        })
        .collect::<Result<_, _>>()?;
    let run_digest = |hex: &str| {
        Digest::new(&format!("sha256:{hex}")).ok_or_else(|| {
            hbs_schema::human_text!(
                "invalid run input digest: {}",
                "실행 입력 다이제스트가 올바르지 않다: {}",
                hex
            )
        })
    };
    // The whole run's digest, or one per test file (FX-START); the wire gives exactly one form.
    let digest = match &start.input_sha256 {
        Some(hex) => ExpectedRunDigest::Whole(run_digest(hex)?),
        None => ExpectedRunDigest::PerTest(
            start
                .test_inputs
                .iter()
                .map(|hex| run_digest(hex))
                .collect::<Result<_, _>>()?,
        ),
    };
    // The image overrides are the command line's `--image <name>=<path>` (FX-START, FR-FNB-27).
    let images = start
        .images
        .into_iter()
        .map(|image| {
            let name = Name::new(&image.name).ok_or_else(|| {
                hbs_schema::human_text!(
                    "invalid image name: {}",
                    "이미지 이름이 올바르지 않다: {}",
                    image.name
                )
            })?;
            if image.path.is_empty() {
                return Err(hbs_schema::human_text!(
                    "the path of image {} is empty",
                    "이미지 {}의 경로가 비었다",
                    image.name
                ));
            }
            Ok(ImageOverride {
                name,
                path: PathBuf::from(image.path),
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(RunRequest {
        tests,
        dut,
        target,
        out: PathBuf::from(start.output_parent),
        selection: hbs_plan::Selection {
            tests: start.selection.tests,
            tags,
        },
        images,
        require: None,
        expected: Some(RunExpectations {
            profile_chain: chain,
            input_digest: digest,
        }),
        // A run suite's start (ADR 0058): the run reads the suite file at this path and checks
        // its digest, its entries, its selection and its profiles before any folder.
        suite: start.suite.map(file).transpose()?.map(|suite| InputRef {
            path: suite.path,
            expected: Some(suite.digest),
        }),
    })
}

fn refusal(error: &CliError) -> c::RefusalData {
    match error {
        CliError::Input(hbs_files::InputError::DigestMismatch {
            path,
            expected,
            actual,
        }) => c::RefusalData::DigestMismatch {
            path: Some(path.to_string_lossy().into_owned()),
            expected: expected.hex().to_owned(),
            actual: actual.hex().to_owned(),
        },
        CliError::InputDigest { expected, actual } => c::RefusalData::DigestMismatch {
            path: None,
            expected: expected.hex().to_owned(),
            actual: actual.hex().to_owned(),
        },
        CliError::Control { words } => c::RefusalData::Usage {
            detail: words.english.clone(),
        },
        // ADR 0058: the spelling of why a suite's start is not the suite's run.
        CliError::Suite { detail, .. } => c::RefusalData::Usage {
            detail: (*detail).to_owned(),
        },
        CliError::Input(hbs_files::InputError::Read { path, detail }) => c::RefusalData::Load {
            path: Some(path.to_string_lossy().into_owned()),
            detail: detail.clone(),
        },
        // An exceeded input limit (package FU-LIM): its detail is the limit's English words, the
        // same whatever `--lang` chose; the words of the refusal say it in each language.
        CliError::Input(hbs_files::InputError::Limit { path, exceeded }) => c::RefusalData::Load {
            path: Some(path.to_string_lossy().into_owned()),
            detail: exceeded.message_in(hbs_schema::language::Language::English),
        },
        // The detail is the cause in English, the same whatever `--lang` chose; the words of
        // the refusal say it in each language (FX-CLI5).
        CliError::ExpectedChain { detail } => c::RefusalData::Load {
            path: None,
            detail: detail.english.clone(),
        },
        // A start the engine can take, but not at real speed (FX-START): a usage of the
        // request, its cause in English; the words say it in each language.
        CliError::RealTime { detail } => c::RefusalData::Usage {
            detail: detail.english.clone(),
        },
        _ => c::RefusalData::Load {
            path: None,
            detail: format!("{error:?}"),
        },
    }
}

pub fn error_message_in(lang: hbs_schema::language::Language, error: &CliError) -> String {
    match error {
        CliError::ExpectedChain { detail } => {
            let detail = detail.text(lang);
            hbs_schema::human_format!(
                lang,
                "hbs: Profile chain: Unavailable ({detail})",
                "hbs: 프로필 사슬: 쓸 수 없음({detail})"
            )
        }
        CliError::InputDigest { expected, actual } => hbs_schema::human_format!(
            lang,
            "hbs: run input digest mismatch: expected {}, actual {}",
            "hbs: 실행 입력 다이제스트가 다르다: 기대 {}, 실제 {}",
            expected.as_str(),
            actual.as_str()
        ),
        CliError::Control { words } => {
            let detail = words.text(lang);
            hbs_schema::human_format!(
                lang,
                "hbs: Engine control: Unavailable ({detail})",
                "hbs: 엔진 제어: 쓸 수 없음({detail})"
            )
        }
        CliError::Suite { words, .. } => {
            let words = words.text(lang);
            hbs_schema::human_format!(
                lang,
                "hbs: Run suite: Unavailable ({words})",
                "hbs: 실행 묶음: 쓸 수 없음({words})"
            )
        }
        CliError::RealTime { detail } => {
            let detail = detail.text(lang);
            hbs_schema::human_format!(
                lang,
                "hbs: Real speed: Unavailable ({detail})",
                "hbs: 실제 속도: 쓸 수 없음({detail})"
            )
        }
        _ => crate::text::bench_error_in(lang, error),
    }
}
fn error_message(error: &CliError) -> String {
    error_message_in(crate::presentation::language(), error)
}
/// Whether a control loss is a fault of the channel, which ends the engine mode as `Errored`
/// (2, `hbs_cli.md` 22.4) whatever it cut off: a write that failed, and a line the engine control
/// cannot take (`protocol_fault`, BB-X-1).
fn errs(loss: ControlLoss) -> bool {
    matches!(loss, ControlLoss::OutputFailed | ControlLoss::ProtocolFault)
}

/// What decides the code the engine mode ends with once its control is lost (the lead's
/// judgment J73, `hbs_cli.md` 22.5 "엔진 모드의 종료 코드").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Ending {
    /// A fault of the channel was met ([`errs`]), or an `engine.initialize` of a protocol the
    /// engine does not speak ([`Ending::mismatched`]).
    fault: bool,
    /// The heartbeat expired: the control side did not close the session, its words stopped.
    expired: bool,
    /// The engine held what the loss cut off: a run (its start taken, its `run.finished` not yet
    /// sent) or an open bench connection. Its end is the loss's, not the control side's.
    held: bool,
    /// A run the loss cut off folded to exit code 4: an end state not confirmed or a record not
    /// complete (design 7: 4 before any other code); an internal failure whose own code is 4; or
    /// a run an internal failure cut off, whose end the engine did not read.
    unconfirmed: bool,
    /// An internal failure ended the session early ([`serve`]).
    failed: bool,
    /// The engine held a run (its start taken, its `run.finished` not yet sent) as the current
    /// turn of its session began ([`Ending::turn`]).
    running: bool,
    /// A loss was met while the engine held a start it had not yet answered ([`Ending::awaiting`]):
    /// whether that loss cut a run off is known when the start is answered. A run folder made
    /// for it ([`Ending::started`]) is a run the loss cut off; a start refused before its folder
    /// ([`Ending::rejected`]) held nothing (judgment J96 2, J73).
    awaiting: bool,
}

impl Ending {
    /// A turn of the session begins, the engine holding a run (`running`) or not.
    fn turn(&mut self, running: bool) {
        self.running = running;
    }

    /// The loss `loss`, met while the engine held a run or an open bench connection (`held`).
    fn lost(&mut self, loss: ControlLoss, held: bool) {
        self.fault |= errs(loss);
        self.expired |= loss == ControlLoss::HeartbeatExpired;
        self.held |= held;
    }

    /// A loss met while the engine held a start it had not yet answered: held only once that
    /// start's run folder comes.
    fn awaiting(&mut self) {
        self.awaiting = true;
    }

    /// The start held when a loss came was answered `started`: the loss cut its run off.
    fn started(&mut self) {
        self.held |= self.awaiting;
        self.awaiting = false;
    }

    /// The start held when a loss came was refused before its run folder: it held nothing.
    fn rejected(&mut self) {
        self.awaiting = false;
    }

    /// The `run.finished` of a run the loss cut off, with the exit code of its folded record.
    fn finished(&mut self, exit_code: u8) {
        self.unconfirmed |= exit_code == hbs_record::ExitCode::Unconfirmed as u8;
    }

    /// An `engine.initialize` of a protocol the engine does not speak: a control error
    /// (`hbs_cli.md` 22.4), the end of the session with 2.
    fn mismatched(&mut self) {
        self.fault = true;
    }

    /// An internal failure that ended the session, with its own exit code (`CliError::exit_code`).
    /// A run held as the failing turn began is cut off unread: the session ends without its
    /// `run.finished` and the fold of its record, so its end is not confirmed (A-F6, J73, J76).
    fn failed(&mut self, code: hbs_record::ExitCode) {
        self.failed = true;
        self.unconfirmed |= code == hbs_record::ExitCode::Unconfirmed || self.running;
    }

    /// The code: 4 for a run the loss cut off whose end is not confirmed, a run an internal
    /// failure cut off, or a failure whose own code is 4; 2 for a fault of the channel, an
    /// expired heartbeat, a loss that cut off a run or an open bench, or another failure; 0 for
    /// the end of the input while the engine held nothing (the control side closed the session).
    /// A start whose answer never came after the loss counts as held (the safe side; only an
    /// internal failure ends the session before that answer, and then the code is 4).
    fn code(self) -> EngineCode {
        if self.unconfirmed {
            EngineCode::Unconfirmed
        } else if self.fault || self.expired || self.held || self.awaiting || self.failed {
            EngineCode::Errored
        } else {
            EngineCode::Closed
        }
    }
}

/// Whether the engine holds a run or an open bench connection: what the heartbeat is measured
/// for (`hbs_cli.md` 22.5, J75), a start not yet answered included.
fn holds(active: &Option<Active>, bench: &Option<Service>) -> bool {
    active.is_some() || bench.as_ref().is_some_and(Service::connected)
}

/// Tells `ending` of the loss `loss` met now (J73, J75, J96 2): held is a run whose start was
/// answered or an open bench connection; a start not yet answered is [`Ending::awaiting`], held
/// only once its run folder comes.
fn lose(ending: &mut Ending, loss: ControlLoss, active: &Option<Active>, bench: &Option<Service>) {
    let answered = active.as_ref().is_some_and(|run| run.started.is_some());
    ending.lost(
        loss,
        answered || bench.as_ref().is_some_and(Service::connected),
    );
    if active.as_ref().is_some_and(|run| run.started.is_none()) {
        ending.awaiting();
    }
}

/// The control loss an end or a fault of the control channel is (`hbs_cli.md` 22.5, FR-FNB-13):
/// a write that failed is `output_failed`; an input that ended, by its EOF, a read that failed or
/// a last line cut off by its end, is `eof`; a line the engine control cannot take while the
/// input stays open (no JSON, no UTF-8, over its bound, a reply nothing asked for, a message of
/// no protocol) is `protocol_fault`. The diagnostic line names the same fault with its transport
/// text after the engine's raw marker ("Engine raw text: …").
fn control_loss(event: &Event) -> ControlLoss {
    match event {
        Event::Fault(error) | Event::Ended(hbs_rpc::EndReason::Fault(error)) => match error.kind {
            hbs_rpc::ErrorKind::Write => ControlLoss::OutputFailed,
            hbs_rpc::ErrorKind::Read | hbs_rpc::ErrorKind::UnterminatedLine => ControlLoss::Eof,
            _ => ControlLoss::ProtocolFault,
        },
        Event::Ended(_) => ControlLoss::Eof,
        Event::Message(_) | Event::Stderr(_) | Event::StderrDropped(_) | Event::Dropped(_) => {
            ControlLoss::ProtocolFault
        }
    }
}

/// The engine's words of a start it refuses before a run folder exists, in both languages
/// (FX-CLI3): a file's digest mismatch with the two hex digests, every other error as the
/// engine's diagnostic says it. The Korean text is `NotStarted.message` (bundle C).
fn refusal_words(error: &CliError) -> LocalizedText {
    if let CliError::Input(hbs_files::InputError::DigestMismatch {
        path,
        expected,
        actual,
    }) = error
    {
        return hbs_schema::human_text!(
            "hbs: {}: digest mismatch: expected {}, bytes read {}",
            "hbs: {}: 다이제스트가 다르다: 기대 {}, 읽은 바이트 {}",
            path.display(),
            expected.hex(),
            actual.hex()
        );
    }
    LocalizedText::render(|lang| error_message_in(lang, error))
}

/// The reply to a start the engine refuses before a run folder exists. The engine's words in
/// both languages go with a `usage` or `load` refusal, whose detail is the cause as the engine
/// met it; a `digest_mismatch` (the path and the two digests) or `busy` (the run) says why in
/// its data, and its bytes are those of bundle C (FX-CLI3, `hbs_wire.md`).
fn not_started(target: Known<c::Target>, error: &CliError, message: String) -> c::NotStarted {
    let reason = refusal(error);
    let words = matches!(
        reason,
        c::RefusalData::Usage { .. } | c::RefusalData::Load { .. }
    )
    .then(|| wire_words(refusal_words(error)));
    c::NotStarted {
        target,
        reason,
        message,
        words,
    }
}

struct Active {
    target: c::Target,
    bridge: Arc<RunBridge>,
    start_id: Option<Id>,
    started: Option<c::Started>,
    credit: bool,
}

type RunWorker = fn(
    &RunRequest,
    &Install,
    &str,
    &mut Diagnostics,
    Arc<RunBridge>,
) -> Result<hbs_record::ExitCode, CliError>;
fn simulated_worker(
    request: &RunRequest,
    install: &Install,
    version: &str,
    diagnostics: &mut Diagnostics,
    bridge: Arc<RunBridge>,
) -> Result<hbs_record::ExitCode, CliError> {
    crate::run::run_observed(
        request,
        install,
        &HostLimits::PRODUCT,
        version,
        &mut std::io::sink(),
        diagnostics,
        Some(bridge),
    )
}
fn launch(
    request: RunRequest,
    install: Install,
    version: String,
    id: Id,
    perform: RunWorker,
    bridge: Arc<RunBridge>,
) -> Result<Active, CliError> {
    let worker = bridge.clone();
    std::thread::Builder::new()
        .name("hbs-run".to_owned())
        .spawn(move || {
            let mut diagnostics = Diagnostics(worker.clone());
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut guard = crate::console::ConsoleGuard::install(worker.clone())?;
                let result = perform(
                    &request,
                    &install,
                    &version,
                    &mut diagnostics,
                    worker.clone(),
                );
                worker.complete();
                guard.close()?;
                result
            }))
            .unwrap_or_else(|_| {
                Err(failure(hbs_schema::human_text!(
                    "run worker panicked",
                    "실행 작업자가 비정상으로 끝남"
                )))
            });
            finish_run(&worker, result, &mut diagnostics);
        })
        .map_err(|error| {
            let text = error.to_string();
            failure(hbs_schema::human_text!(
                |lang| "run worker: {}",
                "실행 작업자: {}",
                crate::presentation::raw_in(lang, crate::presentation::Raw::Os, &text)
            ))
        })?;
    Ok(Active {
        target: c::Target::Simulated,
        bridge,
        start_id: Some(id),
        started: None,
        credit: true,
    })
}

pub(crate) fn finish_run(
    worker: &Arc<RunBridge>,
    result: Result<hbs_record::ExitCode, CliError>,
    diagnostics: &mut dyn Write,
) {
    if let Some(started) = worker.identity() {
        if let Err(error) = &result {
            let _unreported = writeln!(diagnostics, "{}", error_message(error));
        }
        let (exit_code, complete) =
            match hbs_run_store::fold_run(std::path::Path::new(&started.directory)) {
                Ok(folded) => (
                    hbs_record::exit_code(&folded.result) as u8,
                    folded.result.complete,
                ),
                Err(error) => {
                    let _unreported = writeln!(
                        diagnostics,
                        "{}",
                        crate::text::store(&error, std::path::Path::new(crate::text::RECORD_FILE))
                    );
                    (hbs_record::ExitCode::Unconfirmed as u8, false)
                }
            };
        worker.finished(c::Finished {
            target: started.target,
            run: started.run,
            directory: started.directory,
            exit_code,
            complete,
        });
    } else {
        let error = match result {
            Err(error) => error,
            Ok(_) => failure(hbs_schema::human_text!(
                "run returned without creating a folder",
                "실행이 폴더를 만들지 않고 끝남"
            )),
        };
        let message = refusal_words(&error).korean;
        worker.rejected(error, message);
    }
}

enum Ready {
    Control(Option<Event>),
    Run(Update),
    Bench(service::Update),
}

pub(crate) fn engine(
    install: &Install,
    pipe: (Server, Events),
    version: &str,
    err: &mut dyn Write,
) -> Result<EngineCode, CliError> {
    let places = hbs_files::app_places(install.sim_host());
    let root = hbs_machine_store::read::product_root(places.folders.as_ref())
        .map_err(|e| CliError::Machine(Box::new(e)))?;
    engine_at(install, pipe, version, err, root)
}

pub(crate) fn engine_at(
    install: &Install,
    pipe: (Server, Events),
    version: &str,
    err: &mut dyn Write,
    root: hbs_machine_store::read::StoreRoot,
) -> Result<EngineCode, CliError> {
    // The app's simulation runs read this PC's trust record as `hbs run` does (FR-FNB-4).
    let install = install.clone().with_machine_root(root.clone());
    serve(&install, pipe, version, err, simulated_worker, Some(root))
}
#[cfg(test)]
pub(crate) fn engine_with(
    install: &Install,
    pipe: (Server, Events),
    version: &str,
    err: &mut dyn Write,
    perform: RunWorker,
) -> Result<EngineCode, CliError> {
    serve(install, pipe, version, err, perform, None)
}

/// The engine mode: the session, then the code it ends with by the one judgment of J73
/// ([`Ending`]). An internal failure that ends the session early (a worker that failed, a run
/// update out of its order) is said on stderr, as `hbs.exe` says an error, and passes through
/// the same judgment: its own 4, the 4 of a run a loss cut off, and the 4 of a run the failure
/// itself cut off (the session ends without reading that run's end) come before any other code
/// (design 7, FU3-ENG F2, A-F6); otherwise it is 2, never a closed session. Like every other end,
/// it ends once the frames the output accepted are written (package LOAD-4N).
fn serve(
    install: &Install,
    pipe: (Server, Events),
    version: &str,
    err: &mut dyn Write,
    perform: RunWorker,
    root: Option<hbs_machine_store::read::StoreRoot>,
) -> Result<EngineCode, CliError> {
    let mut end = SessionEnd::default();
    if let Err(error) = serving(&mut end, install, pipe, version, &mut *err, perform, root) {
        crate::text::say(err, &error_message(&error));
        end.ending.failed(error.exit_code());
        // `serving` let its server go, which closes the output once the frames it accepted are
        // written (`hbs_rpc.md`, `Server`). Before LOAD-4N the engine did not wait for them: the
        // process could end first, and an answer the output had accepted was never written.
        end.last_written(err);
    }
    Ok(end.ending.code())
}

/// What outlives the turns of the engine's session: [`serve`] keeps it for the session's end,
/// also when an internal failure ends the session early.
#[derive(Default)]
struct SessionEnd {
    /// What the losses and the failure say of the code the engine ends with (J73).
    ending: Ending,
    /// The first loss of the control; once one was met, the control is not read any more.
    lost: Option<ControlLoss>,
    /// The receipt of the last answer or notification the output accepted.
    last_receipt: Option<hbs_rpc::Receipt>,
}

impl SessionEnd {
    /// The last answers must reach the control side: once the output is closed, waits for the
    /// last frame it accepted to be written. One that cannot be written is the output's fault, 2
    /// whatever the loss before it said (`hbs_cli.md` 22.5, J73; BB3 FN-F2: before, it was
    /// dropped, and the end of the input with nothing held ended with 0). A failure of an output
    /// already lost is that loss, said once.
    fn last_written(&mut self, err: &mut dyn Write) {
        if let Some(receipt) = self.last_receipt.take()
            && let Err(error) = written(receipt)
            && self.lost != Some(ControlLoss::OutputFailed)
        {
            crate::text::say(err, &error_message(&error));
            self.ending.lost(ControlLoss::OutputFailed, false);
        }
    }
}

/// The session of the engine mode until its end; what its losses say of the end goes to
/// `end.ending` (J73): once one was met, a later loss does not make the end a closed one.
fn serving(
    end: &mut SessionEnd,
    install: &Install,
    (server, mut events): (Server, Events),
    version: &str,
    err: &mut dyn Write,
    perform: RunWorker,
    root: Option<hbs_machine_store::read::StoreRoot>,
) -> Result<(), CliError> {
    let mut initialized = false;
    let mut bench_control = false;
    let mut bench: Option<Service> = None;
    let mut active: Option<Active> = None;
    let mut last_heartbeat = Instant::now();
    let mut run_first = false;
    loop {
        // An internal failure of this turn (a `?` below) cuts off the run held now (A-F6).
        end.ending.turn(active.is_some());
        if holds(&active, &bench)
            && end.lost.is_none()
            && last_heartbeat.elapsed() >= HEARTBEAT_LIMIT
        {
            end.lost = Some(ControlLoss::HeartbeatExpired);
            end.ending.lost(ControlLoss::HeartbeatExpired, true);
            if let Some(active) = &active {
                active
                    .bridge
                    .signal(Signal::Lost(ControlLoss::HeartbeatExpired));
            }
        }
        if let Some(loss) = end.lost
            && let Some(service) = &bench
        {
            service.lose(loss);
        }
        if end.lost.is_some() && active.is_none() && bench.is_none() {
            server.close_output();
            end.last_written(err);
            return Ok(());
        }
        let mut next = poll_fn(|cx| {
            // Give the control pipe a turn between batches of equipment and run events.
            if !run_first
                && end.lost.is_none()
                && let Poll::Ready(event) = Pin::new(&mut events).poll_next(cx)
            {
                return Poll::Ready(Ready::Control(event));
            }
            if let Some(active) = &active
                && let Poll::Ready(update) = active.bridge.poll_output(active.credit, cx)
            {
                return Poll::Ready(Ready::Run(update));
            }
            if let Some(service) = &bench
                && let Poll::Ready(update) = service.poll(cx)
            {
                return Poll::Ready(Ready::Bench(update));
            }
            if run_first
                && end.lost.is_none()
                && let Poll::Ready(event) = Pin::new(&mut events).poll_next(cx)
            {
                return Poll::Ready(Ready::Control(event));
            }
            Poll::Pending
        });
        let ready = if holds(&active, &bench) && end.lost.is_none() {
            match hbs_rpc::wait_until(
                &mut next,
                HEARTBEAT_LIMIT.saturating_sub(last_heartbeat.elapsed()),
            ) {
                Ok(ready) => ready,
                Err(_) => {
                    end.lost = Some(ControlLoss::HeartbeatExpired);
                    end.ending.lost(ControlLoss::HeartbeatExpired, true);
                    if let Some(active) = &active {
                        active
                            .bridge
                            .signal(Signal::Lost(ControlLoss::HeartbeatExpired));
                    }
                    continue;
                }
            }
        } else {
            futures::executor::block_on(next)
        };
        run_first = matches!(ready, Ready::Control(_));
        let sent = match ready {
            Ready::Control(Some(Event::Message(message))) => {
                let (id, method) = match &message.kind {
                    MessageKind::Request { id, method } => (Some(id), c::Method::parse(method)),
                    MessageKind::Notification { method } => (None, c::Method::parse(method)),
                    _ => {
                        crate::text::say(
                            err,
                            crate::presentation::label(
                                "hbs: Engine control: Unavailable (message is neither a request nor a notification)",
                                "hbs: 엔진 제어: 쓸 수 없음(요청이나 알림이 아닌 메시지)",
                            ),
                        );
                        continue;
                    }
                };
                if !initialized && method != Some(c::Method::Initialize) {
                    id.map(|id| {
                        reject(
                            &server,
                            id,
                            c::ErrorKind::InvalidRequest,
                            Some("initialize required".to_owned()),
                        )
                    })
                } else {
                    match (method, id) {
                        (Some(c::Method::Initialize), Some(id)) => {
                            match body::<c::Initialize>(&message) {
                                Ok(body)
                                    if !initialized && body.protocol == c::CONTROL_PROTOCOL =>
                                {
                                    if body.bench_control == Some(true)
                                        && let Some(root) = &root
                                    {
                                        bench = Some(Service::start(
                                            install.clone(),
                                            root.clone(),
                                            version.into(),
                                        )?);
                                    }
                                    bench_control = body.bench_control == Some(true);
                                    initialized = true;
                                    last_heartbeat = Instant::now();
                                    Some(respond(
                                        &server,
                                        id,
                                        &c::Initialized {
                                            protocol: c::CONTROL_PROTOCOL,
                                            engine: PeerInfo {
                                                name: "hbs".to_owned(),
                                                version: version.to_owned(),
                                            },
                                            targets: if bench.is_some() {
                                                vec![
                                                    Known::Known(c::Target::Simulated),
                                                    Known::Known(c::Target::Bench),
                                                ]
                                            } else {
                                                vec![Known::Known(c::Target::Simulated)]
                                            },
                                        },
                                    ))
                                }
                                Ok(body)
                                    if !initialized && body.protocol != c::CONTROL_PROTOCOL =>
                                {
                                    let receipt =
                                        reject(&server, id, c::ErrorKind::ProtocolMismatch, None)?;
                                    finish_output(&server, receipt)?;
                                    end.ending.mismatched();
                                    return Ok(());
                                }
                                other => Some(reject(
                                    &server,
                                    id,
                                    c::ErrorKind::InvalidRequest,
                                    Some(format!("{other:?}")),
                                )),
                            }
                        }
                        // UXR-W3I (`hbs_wire.md` "UXR-C4"): this PC's permits, listed and one
                        // revoked here at once, on the connection that takes `pack.manage` but not
                        // through the bench worker: a connected, armed or running bench neither
                        // waits for it nor is changed by it (a permit is checked when a run starts).
                        (Some(c::Method::PermitManage), Some(id)) => Some(match (&bench, &root) {
                            (Some(_), Some(root)) => match body::<c::PermitAction>(&message) {
                                Err(_) => reject(
                                    &server,
                                    id,
                                    c::ErrorKind::InvalidRequest,
                                    Some("invalid_body".into()),
                                ),
                                Ok(action) => {
                                    let now = crate::permits::now_utc(std::time::SystemTime::now());
                                    match crate::permits::manage(&action, root, now) {
                                        Ok(report) => respond(&server, id, &report),
                                        Err(refusal) => refuse(
                                            &server,
                                            id,
                                            refusal.kind,
                                            refusal.detail,
                                            refusal.reason,
                                        ),
                                    }
                                }
                            },
                            _ => reject(&server, id, c::ErrorKind::Unsupported, None),
                        }),
                        (
                            Some(
                                method @ (c::Method::ManagePack
                                | c::Method::Discover
                                | c::Method::Inspect
                                | c::Method::Connect
                                | c::Method::Arm
                                | c::Method::Keep
                                | c::Method::MakeSafe
                                | c::Method::CloseBench
                                | c::Method::Recover
                                | c::Method::Manual
                                | c::Method::Observe
                                | c::Method::IssuePermit),
                            ),
                            Some(id),
                        ) => match &bench {
                            None => Some(reject(&server, id, c::ErrorKind::Unsupported, None)),
                            Some(_)
                                if matches!(method, c::Method::Connect | c::Method::ManagePack)
                                    && active.is_some() =>
                            {
                                Some(reject(&server, id, c::ErrorKind::Busy, None))
                            }
                            Some(service) => {
                                let command = match method {
                                    c::Method::Manual => {
                                        body(&message).map(|req| Command::Manual(Box::new(req)))
                                    }
                                    c::Method::Observe => body(&message).map(Command::Observe),
                                    c::Method::ManagePack => {
                                        body(&message).map(|v| Command::ManagePack(Box::new(v)))
                                    }
                                    c::Method::Discover => body(&message).map(Command::Discover),
                                    c::Method::Inspect => body(&message).map(Command::Inspect),
                                    c::Method::Connect => body(&message).map(Command::Connect),
                                    c::Method::Arm => body(&message).map(Command::Arm),
                                    c::Method::Keep => body(&message).map(Command::Keep),
                                    c::Method::MakeSafe => body(&message).map(Command::Safe),
                                    c::Method::CloseBench => body(&message).map(Command::Close),
                                    c::Method::Recover => body(&message).map(Command::Recover),
                                    c::Method::IssuePermit => body(&message).map(Command::Permit),
                                    _ => unreachable!(),
                                };
                                match command {
                                    Err(_) => Some(reject(
                                        &server,
                                        id,
                                        c::ErrorKind::InvalidRequest,
                                        Some("invalid_body".into()),
                                    )),
                                    Ok(command) => match service.dispatch(id, command) {
                                        Ok(()) => {
                                            if method == c::Method::Connect {
                                                last_heartbeat = Instant::now();
                                            }
                                            None
                                        }
                                        Err(kind) => Some(reject(&server, id, kind, None)),
                                    },
                                }
                            }
                        },
                        (Some(c::Method::DebugStart | c::Method::DebugControl), Some(id))
                            if !bench_control =>
                        {
                            Some(reject(&server, id, c::ErrorKind::Unsupported, None))
                        }
                        (Some(method @ (c::Method::Start | c::Method::DebugStart)), Some(id)) => {
                            if let Some(active) = &active {
                                Some(match &active.started {
                                    Some(started) => respond(
                                        &server,
                                        id,
                                        // The run of `busy` says why (FX-CLI3): no words.
                                        &c::StartReply::NotStarted(c::NotStarted {
                                            target: started.target.clone(),
                                            reason: c::RefusalData::Busy {
                                                run: started.run.clone(),
                                            },
                                            message: "hbs: 실행 중인 테스트가 있다".to_owned(),
                                            words: None,
                                        }),
                                    ),
                                    None => reject(
                                        &server,
                                        id,
                                        c::ErrorKind::Busy,
                                        Some("start is pending".to_owned()),
                                    ),
                                })
                            } else {
                                let start = if method == c::Method::DebugStart {
                                    body_in::<c::DebugStart>(&message).map(|d| {
                                        (
                                            d.start,
                                            Some((d.breakpoints, d.pause_on_failure)),
                                            (d.inspect == Some(true), d.values == Some(true)),
                                        )
                                    })
                                } else {
                                    body_in::<c::Start>(&message).map(|s| (s, None, (false, false)))
                                };
                                match start {
                                    // The spelling of a bench method's body fault, and the
                                    // engine's words in both languages (FX-CLI3).
                                    Err(why) => Some(refuse(
                                        &server,
                                        id,
                                        c::ErrorKind::InvalidRequest,
                                        Some("invalid_body".to_owned()),
                                        Some(control_words(&why)),
                                    )),
                                    Ok((start, debug, (inspect, values))) => {
                                        // The inspection of each halt (FX-LIVE), for a debug
                                        // start that asked for it, simulated or bench.
                                        // The client is the run's channel to a person
                                        // (FX-ASK2): its person lines are asked of it.
                                        let bridge =
                                            RunBridge::configured(debug).with_person_channel();
                                        let bridge = if inspect {
                                            bridge.with_inspection()
                                        } else {
                                            bridge
                                        };
                                        // The names and the stopping verdict of each halt
                                        // (UXR-C4), asked for with the inspection only (the
                                        // wire refuses `values` without it).
                                        let bridge =
                                            if values { bridge.with_values() } else { bridge };
                                        // The client's subscription to the run's monitor
                                        // (FX-SIMMON); the wire takes it only on a simulated
                                        // start.
                                        let bridge = if start.monitor == Some(true) {
                                            bridge.with_monitor()
                                        } else {
                                            bridge
                                        };
                                        // Real speed (FX-START, FR-GAP-14): the wire takes it
                                        // only on a simulated start. The record is the same.
                                        let bridge = if start.real_time == Some(true) {
                                            bridge.with_real_time()
                                        } else {
                                            bridge
                                        };
                                        // Who started the run (contract 59, 8): the engine
                                        // writes it into the header as received.
                                        let bridge = Arc::new(
                                            bridge.with_started_by(start.requested_by.clone()),
                                        );
                                        let target = start.target.clone();
                                        let session = start.bench_session;
                                        match request(start) {
                                            Ok(request) if let Some(session) = session => {
                                                let service = bench.as_ref();
                                                match start_refusal(
                                                    service.is_some_and(Service::connected),
                                                    || {
                                                        service
                                                            .ok_or(c::ErrorKind::InvalidRequest)?
                                                            .dispatch(
                                                                id,
                                                                Command::Start {
                                                                    session,
                                                                    request,
                                                                    bridge: bridge.clone(),
                                                                },
                                                            )
                                                    },
                                                ) {
                                                    Ok(()) => {
                                                        active = Some(Active {
                                                            target: c::Target::Bench,
                                                            bridge,
                                                            start_id: Some(id.clone()),
                                                            started: None,
                                                            credit: true,
                                                        });
                                                        last_heartbeat = Instant::now();
                                                        None
                                                    }
                                                    Err((kind, detail)) => {
                                                        Some(reject(&server, id, kind, detail))
                                                    }
                                                }
                                            }
                                            Ok(_)
                                                if bench
                                                    .as_ref()
                                                    .is_some_and(Service::connected) =>
                                            {
                                                Some(reject(
                                                    &server,
                                                    id,
                                                    c::ErrorKind::Busy,
                                                    Some("bench_connected".into()),
                                                ))
                                            }
                                            Ok(request) => {
                                                match launch(
                                                    request,
                                                    install.clone(),
                                                    version.to_owned(),
                                                    id.clone(),
                                                    perform,
                                                    bridge,
                                                ) {
                                                    Ok(run) => {
                                                        active = Some(run);
                                                        last_heartbeat = Instant::now();
                                                        None
                                                    }
                                                    Err(error) => Some(reject(
                                                        &server,
                                                        id,
                                                        c::ErrorKind::Io,
                                                        Some(crate::text::bench_error(&error)),
                                                    )),
                                                }
                                            }
                                            Err(why) => {
                                                let words = control_words(&why);
                                                Some(respond(
                                                    &server,
                                                    id,
                                                    &c::StartReply::NotStarted(c::NotStarted {
                                                        target,
                                                        reason: c::RefusalData::Usage {
                                                            detail: why.english,
                                                        },
                                                        message: words.korean.clone(),
                                                        words: Some(wire_words(words)),
                                                    }),
                                                ))
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        (Some(c::Method::DebugControl), Some(id)) => {
                            let result = body::<c::DebugControl>(&message)
                                .map_err(|_| {
                                    (c::ErrorKind::InvalidRequest, "invalid_body".to_owned())
                                })
                                .and_then(|control| {
                                    active
                                        .as_ref()
                                        .ok_or_else(|| {
                                            (c::ErrorKind::InvalidRequest, "no_debug_run".into())
                                        })?
                                        .bridge
                                        .request_debug(id.clone(), control)
                                });
                            result
                                .err()
                                .map(|(kind, detail)| reject(&server, id, kind, Some(detail)))
                        }
                        // FX-ASK2: the client's person answers the asking open of the active
                        // run, simulated or bench. The reply comes once the run worker gave the
                        // engine the answer, or refused it.
                        (Some(c::Method::PersonAnswer), Some(id)) => {
                            let result = body::<c::PersonAnswer>(&message)
                                .map_err(|_| {
                                    (c::ErrorKind::InvalidRequest, "invalid_body".to_owned())
                                })
                                .and_then(|answer| {
                                    active
                                        .as_ref()
                                        .ok_or_else(|| {
                                            let none = c::PersonRefusal::NotAsking;
                                            (none.kind(), none.as_str().to_owned())
                                        })?
                                        .bridge
                                        .request_person(id.clone(), answer)
                                });
                            result
                                .err()
                                .map(|(kind, detail)| reject(&server, id, kind, Some(detail)))
                        }
                        (Some(c::Method::Stop), Some(id)) => match body::<c::Stop>(&message) {
                            Ok(stop)
                                if active
                                    .as_ref()
                                    .and_then(|run| run.started.as_ref())
                                    .is_some_and(|run| run.run == stop.run) =>
                            {
                                if let Some(active) = &active {
                                    active.bridge.signal(Signal::Stop);
                                }
                                Some(respond(&server, id, &c::StopRequested {}))
                            }
                            other => Some(reject(
                                &server,
                                id,
                                c::ErrorKind::InvalidRequest,
                                Some(format!("{other:?}")),
                            )),
                        },
                        (Some(c::Method::Heartbeat), None) => {
                            if body::<c::Heartbeat>(&message).is_ok() {
                                last_heartbeat = Instant::now();
                            } else {
                                crate::text::say(
                                    err,
                                    &crate::console_format!(
                                        "hbs: Engine control: Unavailable ({})",
                                        "hbs: 엔진 제어: 쓸 수 없음({})",
                                        message.raw()
                                    ),
                                );
                            }
                            None
                        }
                        (Some(c::Method::MonitorCredit), None) => {
                            if let Some(service) = &bench {
                                match body_in::<c::MonitorCredit>(&message) {
                                    Ok(credit) => service.monitor_credit(credit),
                                    Err(why) => say_body_fault(err, &why),
                                }
                            }
                            None
                        }
                        // A credit of the active run's monitor (FX-SIMMON); one of another run
                        // or of a run that ended has no effect.
                        (Some(c::Method::RunMonitorCredit), None) => {
                            match body_in::<c::MonitorCredit>(&message) {
                                Ok(credit) => {
                                    if let Some(active) = &active {
                                        active.bridge.monitor_credit(&credit);
                                    }
                                }
                                Err(why) => say_body_fault(err, &why),
                            }
                            None
                        }
                        (Some(c::Method::Credit), None) => {
                            match body_in::<c::Credit>(&message) {
                                Ok(credit) => {
                                    if let Some(active) = &mut active
                                        && active
                                            .started
                                            .as_ref()
                                            .is_some_and(|run| run.run == credit.run)
                                    {
                                        active.credit = true;
                                    }
                                }
                                Err(why) => say_body_fault(err, &why),
                            }
                            None
                        }
                        (Some(c::Method::Shutdown), Some(id)) => {
                            if active.is_some() || bench.as_ref().is_some_and(Service::busy) {
                                Some(reject(&server, id, c::ErrorKind::Busy, None))
                            } else if let Err(error) = body::<c::Shutdown>(&message) {
                                Some(reject(
                                    &server,
                                    id,
                                    c::ErrorKind::InvalidRequest,
                                    Some(format!("{error:?}")),
                                ))
                            } else {
                                finish_output(
                                    &server,
                                    respond(&server, id, &c::ShutdownAccepted {})?,
                                )?;
                                // The control side closed the session: no loss was met (a loss
                                // stops the reading of the control), so the judgment says 0.
                                return Ok(());
                            }
                        }
                        (_, Some(id)) => Some(reject(
                            &server,
                            id,
                            c::ErrorKind::Unsupported,
                            Some(message.raw().to_owned()),
                        )),
                        (_, None) => {
                            crate::text::say(
                                err,
                                &crate::console_format!(
                                    "hbs: Engine control: Unavailable ({})",
                                    "hbs: 엔진 제어: 쓸 수 없음({})",
                                    message.raw()
                                ),
                            );
                            None
                        }
                    }
                }
            }
            Ready::Control(None) => {
                lose(&mut end.ending, ControlLoss::Eof, &active, &bench);
                end.lost = Some(ControlLoss::Eof);
                if let Some(active) = &active {
                    active.bridge.signal(Signal::Lost(ControlLoss::Eof));
                }
                None
            }
            // Every other event ends the reading of the control: the end of the input, a fault,
            // an event the engine does not take. Its line is the transport's own words
            // (`hbs_rpc`'s `said`, FU3-ENG F4), the same as the app's and the conformance's; the
            // end of the input by its close has none ([`loss_line`]).
            Ready::Control(Some(event)) => {
                if let Some(line) = loss_line(&event) {
                    crate::text::say(err, &line);
                }
                let loss = control_loss(&event);
                lose(&mut end.ending, loss, &active, &bench);
                end.lost = Some(loss);
                if let Some(active) = &active {
                    active.bridge.signal(Signal::Lost(loss));
                }
                None
            }
            Ready::Bench(service::Update::Diagnostic(bytes)) => {
                err.write_all(&bytes).err().map(|e| {
                    let text = e.to_string();
                    Err(failure(hbs_schema::human_text!(
                        |lang| "bench diagnostic output: {}",
                        "벤치 진단 출력: {}",
                        crate::presentation::raw_in(lang, crate::presentation::Raw::Os, &text)
                    )))
                })
            }
            Ready::Bench(service::Update::DiagnosticFailed) => {
                Some(Err(failure(hbs_schema::human_text!(
                    "bench diagnostic queue is full",
                    "벤치 진단 대기열이 가득 참"
                ))))
            }
            Ready::Bench(service::Update::Reply(id, response)) => Some(match *response {
                service::Response::Manual(result) => respond(&server, &id, &result),
                service::Response::Monitoring(connection) => respond(&server, &id, &connection),
                service::Response::Pack(data) => respond(&server, &id, &*data),
                service::Response::Discovery(data) => respond(&server, &id, &data),
                service::Response::Observation(data) => respond(&server, &id, &data),
                service::Response::Recovery(data) => respond(&server, &id, &data),
                service::Response::Error(kind, detail, reason) => {
                    refuse(&server, &id, kind, detail, reason)
                }
            }),
            Ready::Bench(service::Update::Monitor(batch)) => {
                Some(notify(&server, c::Method::MonitorChanged, &*batch))
            }
            Ready::Bench(service::Update::Changed(report)) => {
                Some(notify(&server, c::Method::BenchChanged, &*report))
            }
            Ready::Bench(service::Update::Ended(result)) => {
                if let Some(mut service) = bench.take() {
                    service.join()?;
                }
                if let Err(e) = result {
                    return Err(failure(e));
                }
                None
            }
            Ready::Run(Update::Started(started)) => {
                let run = active.as_mut().ok_or_else(|| {
                    failure(hbs_schema::human_text!(
                        "started without active run",
                        "진행 중인 실행 없이 시작됨"
                    ))
                })?;
                run.started = Some(started.clone());
                // A loss met while this start was not yet answered cut its run off (J96 2).
                end.ending.started();
                let id = run.start_id.take().ok_or_else(|| {
                    failure(hbs_schema::human_text!("duplicate started", "시작이 두 번"))
                })?;
                Some(respond(&server, &id, &c::StartReply::Started(started)))
            }
            Ready::Run(Update::Rejected { error, message }) => {
                let run = active.take().ok_or_else(|| {
                    failure(hbs_schema::human_text!(
                        "rejection without active run",
                        "진행 중인 실행 없이 거부됨"
                    ))
                })?;
                let id = run.start_id.ok_or_else(|| {
                    failure(hbs_schema::human_text!(
                        "rejection after started",
                        "시작된 뒤에 거부됨"
                    ))
                })?;
                // A start refused before its run folder held nothing (J96 2, J73).
                end.ending.rejected();
                Some(respond(
                    &server,
                    &id,
                    &c::StartReply::NotStarted(not_started(
                        Known::Known(run.target),
                        &error,
                        message,
                    )),
                ))
            }
            Ready::Run(Update::Debug(changed)) => {
                Some(notify(&server, c::Method::DebugChanged, &*changed))
            }
            Ready::Run(Update::Inspection(again)) => {
                Some(notify(&server, c::Method::DebugInspection, &*again))
            }
            Ready::Run(Update::Monitor(batch)) => {
                Some(notify(&server, c::Method::RunMonitorChanged, &*batch))
            }
            Ready::Run(Update::DebugReply(id, result) | Update::PersonReply(id, result)) => {
                Some(match result {
                    Ok(()) => respond(&server, &id, &c::StopRequested {}),
                    Err((kind, detail)) => reject(&server, &id, kind, Some(detail)),
                })
            }
            Ready::Run(Update::Person(asked)) => {
                Some(notify(&server, c::Method::PersonAsked, &*asked))
            }
            Ready::Run(Update::PersonEnded(ended)) => {
                Some(notify(&server, c::Method::PersonEnded, &ended))
            }
            Ready::Run(Update::Progress(frames)) => {
                let active = active.as_mut().ok_or_else(|| {
                    failure(hbs_schema::human_text!(
                        "progress without active run",
                        "진행 중인 실행 없이 진행 알림"
                    ))
                })?;
                active.credit = false;
                let started = active.started.as_ref().ok_or_else(|| {
                    failure(hbs_schema::human_text!(
                        "progress before started",
                        "시작 전에 진행 알림"
                    ))
                })?;
                Some(notify(
                    &server,
                    c::Method::Progress,
                    &c::Progress {
                        target: started.target.clone(),
                        run: started.run.clone(),
                        frames,
                    },
                ))
            }
            Ready::Run(Update::Finished(finished)) => {
                active = None;
                // The run the loss cut off (no run starts once the control is lost): its folded
                // code 4 is the engine's (J73).
                if end.lost.is_some() {
                    end.ending.finished(finished.exit_code);
                }
                Some(notify(&server, c::Method::Finished, &finished))
            }
            Ready::Run(Update::Diagnostic(bytes)) => match err.write_all(&bytes) {
                Ok(()) => None,
                Err(error) => {
                    let text = error.to_string();
                    Some(Err(failure(hbs_schema::human_text!(
                        |lang| "engine diagnostic output: {}",
                        "엔진 진단 출력: {}",
                        crate::presentation::raw_in(lang, crate::presentation::Raw::Os, &text)
                    ))))
                }
            },
            Ready::Run(Update::DiagnosticFailed) => Some(Err(failure(hbs_schema::human_text!(
                "engine diagnostic queue is full",
                "엔진 진단 대기열이 가득 참"
            )))),
        };
        if let Some(sent) = sent {
            match sent {
                Ok(receipt) => end.last_receipt = Some(receipt),
                Err(error) => {
                    crate::text::say(err, &error_message(&error));
                    lose(&mut end.ending, ControlLoss::OutputFailed, &active, &bench);
                    end.lost = Some(ControlLoss::OutputFailed);
                    if let Some(active) = &active {
                        active
                            .bridge
                            .signal(Signal::Lost(ControlLoss::OutputFailed));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod ending_tests {
    //! The lead's judgment J73 (`hbs_cli.md` 22.5 "엔진 모드의 종료 코드") row by row. The
    //! process tests reach each row with the real engine: `tests/control` (a run cut off by the
    //! end of the input and by an expired heartbeat, the end of the input with no run),
    //! `tests/bench_run/interactive.rs` (an open bench), `tests/gate/rehearsal.rs` (a rehearsal
    //! whose end is not confirmed), `tests/bb_fn` (a line the engine cannot take, a protocol
    //! mismatch), [`serve_tests`](super::serve_tests) (an internal failure while a run is held).
    use super::*;

    /// FU3-ENG F2, A-F6: an internal failure passes through the same judgment. The slips: a
    /// failure's own 2 hiding the unconfirmed end of the run a loss cut off (2 where 4), a
    /// failure's 4 lost (2 where 4), a failure read as a closed session (0 where 2), the run the
    /// failure itself cut off ended as an interruption whose end was read (2 where 4), a run that
    /// had ended before the failing turn still taken as cut off (4 where 2).
    #[test]
    fn an_internal_failure_ends_by_the_same_judgment_and_4_comes_first() {
        use hbs_record::ExitCode::{Errored, Unconfirmed};
        let failed = |losses: &[(ControlLoss, bool)], folded: Option<u8>, running: bool, own| {
            let mut ending = Ending::default();
            for (loss, held) in losses {
                ending.lost(*loss, *held);
            }
            if let Some(code) = folded {
                ending.finished(code);
            }
            ending.turn(running);
            ending.failed(own);
            ending.code()
        };
        assert_eq!(failed(&[], None, false, Errored), EngineCode::Errored);
        assert_eq!(
            failed(&[], None, false, Unconfirmed),
            EngineCode::Unconfirmed
        );
        assert_eq!(
            failed(&[(ControlLoss::Eof, true)], Some(4), false, Errored),
            EngineCode::Unconfirmed
        );
        assert_eq!(
            failed(&[(ControlLoss::Eof, false)], None, false, Errored),
            EngineCode::Errored
        );
        assert_eq!(
            failed(
                &[(ControlLoss::ProtocolFault, true)],
                Some(2),
                false,
                Errored
            ),
            EngineCode::Errored
        );
        assert_eq!(failed(&[], None, true, Errored), EngineCode::Unconfirmed);
        assert_eq!(
            failed(
                &[(ControlLoss::HeartbeatExpired, true)],
                None,
                true,
                Errored
            ),
            EngineCode::Unconfirmed
        );
        // A turn that began with no run held: a run that ended before it is not cut off.
        let mut ending = Ending::default();
        ending.turn(true);
        ending.turn(false);
        ending.failed(Errored);
        assert_eq!(ending.code(), EngineCode::Errored);
    }

    fn after(losses: &[(ControlLoss, bool)], folded: Option<u8>) -> EngineCode {
        let mut ending = Ending::default();
        for (loss, held) in losses {
            ending.lost(*loss, *held);
        }
        if let Some(code) = folded {
            ending.finished(code);
        }
        ending.code()
    }

    /// The slips: the end of the input counted as the control side's close while a run or an
    /// open bench is held (0 where 2), an expired heartbeat read as a close (0 where 2), the
    /// unconfirmed end of the run the loss cut off hidden behind 2, a run's other codes taken
    /// as the engine's (1 or 3 where 2), a later loss making a fault's end a closed one.
    #[test]
    fn each_end_of_the_control_has_the_code_of_j73() {
        use ControlLoss::{Eof, HeartbeatExpired, OutputFailed, ProtocolFault};
        assert_eq!(after(&[(Eof, false)], None), EngineCode::Closed);
        assert_eq!(after(&[(Eof, true)], Some(2)), EngineCode::Errored);
        assert_eq!(after(&[(Eof, true)], None), EngineCode::Errored);
        assert_eq!(
            after(&[(HeartbeatExpired, true)], None),
            EngineCode::Errored
        );
        assert_eq!(
            after(&[(HeartbeatExpired, true)], Some(2)),
            EngineCode::Errored
        );
        assert_eq!(after(&[(Eof, true)], Some(4)), EngineCode::Unconfirmed);
        assert_eq!(
            after(&[(HeartbeatExpired, true)], Some(4)),
            EngineCode::Unconfirmed
        );
        for folded in [0, 1, 3] {
            assert_eq!(after(&[(Eof, true)], Some(folded)), EngineCode::Errored);
        }
        for fault in [OutputFailed, ProtocolFault] {
            assert_eq!(after(&[(fault, false)], None), EngineCode::Errored);
            assert_eq!(after(&[(fault, true)], Some(4)), EngineCode::Unconfirmed);
            assert_eq!(
                after(&[(fault, false), (Eof, false)], None),
                EngineCode::Errored
            );
        }
        assert_eq!(
            [
                EngineCode::Closed,
                EngineCode::Errored,
                EngineCode::Unconfirmed
            ]
            .map(|c| c as u8),
            [0, 2, 4]
        );
    }

    /// J96 2 (BB3-FIX-FN): a loss met while a start was not yet answered cut a run off only once
    /// that start's run folder came. The slips: a start refused before its folder taken as a held
    /// run (2 where 0, before the fix when the end of the input came first), a start that made
    /// its folder taken as nothing held (0 where 2), its unconfirmed end lost (2 where 4), a
    /// start answered before the loss counted again, and an unanswered start counted as nothing.
    #[test]
    fn a_loss_while_a_start_is_unanswered_waits_for_its_answer() {
        use ControlLoss::{Eof, HeartbeatExpired};
        let awaiting = |loss| {
            let mut ending = Ending::default();
            ending.lost(loss, false);
            ending.awaiting();
            ending
        };
        let mut refused = awaiting(Eof);
        refused.rejected();
        assert_eq!(refused.code(), EngineCode::Closed);
        let mut started = awaiting(Eof);
        started.started();
        assert_eq!(started.code(), EngineCode::Errored);
        started.finished(hbs_record::ExitCode::Unconfirmed as u8);
        assert_eq!(started.code(), EngineCode::Unconfirmed);
        assert_eq!(awaiting(Eof).code(), EngineCode::Errored);
        // An expired heartbeat is 2 whatever the start's answer (`hbs_cli.md` 22.5).
        let mut expired = awaiting(HeartbeatExpired);
        expired.rejected();
        assert_eq!(expired.code(), EngineCode::Errored);
        // A start answered before the loss: no later answer is awaited.
        let mut before = Ending::default();
        before.started();
        before.lost(Eof, false);
        before.rejected();
        assert_eq!(before.code(), EngineCode::Closed);
    }

    /// FN-F13 of BB3: the end of the control input by a fault (a read that failed, a reader that
    /// stopped) is said on stderr in the transport's words after their caption, as a fault event
    /// is; the end of the input by its close says nothing. Before, the arm of every end caught
    /// the end by a fault first and said nothing. The slips: that end said nothing again, a fault
    /// said in other words, the close said.
    #[test]
    fn the_end_of_the_input_by_a_fault_is_said_and_its_close_is_not() {
        crate::presentation::korean_transcript();
        let fault = |kind, operation: &str, detail: &str| hbs_rpc::Error {
            kind,
            operation: operation.into(),
            detail: detail.into(),
            path: None,
            excerpt: Vec::new(),
        };
        let stopped = fault(
            hbs_rpc::ErrorKind::Worker,
            "serve stdin",
            "the stdin reader stopped before the input ended",
        );
        let line = "hbs: 엔진 제어: 쓸 수 없음(엔진 원문: serve stdin · the stdin reader stopped before the input ended)";
        for event in [
            Event::Ended(hbs_rpc::EndReason::Fault(stopped.clone())),
            Event::Fault(stopped),
        ] {
            assert_eq!(loss_line(&event).as_deref(), Some(line), "{event:?}");
        }
        let read = fault(hbs_rpc::ErrorKind::Read, "stdin", "EXAMPLE system text");
        let ended = Event::Ended(hbs_rpc::EndReason::Fault(read));
        assert_eq!(
            loss_line(&ended).as_deref(),
            Some("hbs: 엔진 제어: 쓸 수 없음(엔진 원문: stdin · EXAMPLE system text)")
        );
        assert_eq!(control_loss(&ended), ControlLoss::Eof);
        for closed in [
            hbs_rpc::EndReason::InputClosed,
            hbs_rpc::EndReason::StdoutClosed,
            hbs_rpc::EndReason::OwnerDropped,
        ] {
            assert_eq!(loss_line(&Event::Ended(closed)), None);
        }
    }
}

#[cfg(test)]
mod serve_tests;

#[cfg(test)]
mod start_refusals {
    use super::*;

    /// FR-FNB-14: a bench start the service refuses keeps the service's kind and no
    /// `no_open_bench` detail; only a start without an open bench says `no_open_bench` and
    /// dispatches nothing. Before the fix every refusal carried `no_open_bench`.
    #[test]
    fn each_refusal_of_a_bench_start_names_its_own_cause() {
        let mut dispatched = false;
        assert_eq!(
            start_refusal(false, || {
                dispatched = true;
                Ok(())
            }),
            Err((
                c::ErrorKind::InvalidRequest,
                Some("no_open_bench".to_owned())
            ))
        );
        assert!(!dispatched);
        for kind in [c::ErrorKind::Busy, c::ErrorKind::Io] {
            assert_eq!(start_refusal(true, || Err(kind)), Err((kind, None)));
        }
        assert_eq!(start_refusal(true, || Ok(())), Ok(()));
    }
}

#[cfg(test)]
mod refusal_words_tests {
    //! FX-CLI3: the engine's words of a refused start in both languages. The process test
    //! (`tests/control`, `start_refusals_carry_the_engines_words_in_both_languages`) reaches
    //! every cause a client can send: an empty output folder, an empty input path, a tag that is
    //! no name, an unknown target, a missing test file, and params that are no start body, none
    //! or with unknown members. The other causes cannot come from a real client: the wire itself
    //! refuses an empty list, a digest that is not 64 hex digits and a known target that does not
    //! agree with its session before the engine sees them, and the run worker's other errors
    //! (a host refusal, a control fault) need a run that fails so before its folder. These tests
    //! hold the words of every cause of a start that is no request, and of those errors.

    use super::*;

    fn text(english: &str, korean: &str) -> LocalizedText {
        LocalizedText {
            english: english.to_owned(),
            korean: korean.to_owned(),
        }
    }

    fn start() -> c::Start {
        c::Start {
            bench_session: None,
            tests: vec![c::InputFile {
                path: "tests/example.hbt".into(),
                sha256: "0".repeat(64),
            }],
            profile_chain: vec![c::InputFile {
                path: "duts/example.dut.toml".into(),
                sha256: "1".repeat(64),
            }],
            input_sha256: Some("2".repeat(64)),
            test_inputs: vec![],
            target: Known::Known(c::Target::Simulated),
            selection: c::Selection {
                tests: vec![],
                tags: vec![],
            },
            output_parent: "runs".into(),
            monitor: None,
            images: vec![],
            real_time: None,
            requested_by: None,
            suite: None,
        }
    }

    /// Every cause of a start that is no run request has its words in both languages, and the
    /// English one stays the `usage` detail of before. The slips: one language for both, a
    /// language swapped, a cause said with another cause's words.
    #[test]
    fn every_cause_of_a_start_that_is_no_request_is_said_in_both_languages() {
        let mut cases: Vec<(c::Start, LocalizedText)> = Vec::new();
        let mut session = start();
        session.bench_session = Some(1);
        cases.push((
            session,
            text(
                "run target and bench session do not agree",
                "실행 대상과 벤치 세션이 맞지 않는다",
            ),
        ));
        let mut path = start();
        path.tests[0].path = String::new();
        cases.push((path, text("an input path is empty", "입력 경로가 비었다")));
        let mut digest = start();
        digest.profile_chain[0].sha256 = "EXAMPLE".into();
        cases.push((
            digest,
            text(
                "invalid input digest: EXAMPLE",
                "입력 다이제스트가 올바르지 않다: EXAMPLE",
            ),
        ));
        let mut chain = start();
        chain.profile_chain.clear();
        cases.push((
            chain,
            text("profile chain is empty", "프로필 사슬이 비었다"),
        ));
        let mut tests = start();
        tests.tests.clear();
        cases.push((
            tests,
            text(
                "tests or output parent is empty",
                "테스트나 출력 부모 폴더가 비었다",
            ),
        ));
        let mut tag = start();
        tag.selection.tags = vec!["fast run".into()];
        cases.push((
            tag,
            text("invalid tag: fast run", "태그가 올바르지 않다: fast run"),
        ));
        let mut input = start();
        input.input_sha256 = Some("EXAMPLE".into());
        cases.push((
            input,
            text(
                "invalid run input digest: EXAMPLE",
                "실행 입력 다이제스트가 올바르지 않다: EXAMPLE",
            ),
        ));
        for (start, expected) in cases {
            assert_eq!(request(start).err(), Some(expected.clone()));
            assert_eq!(
                control_words(&expected),
                LocalizedText {
                    english: format!("hbs: Engine control: Unavailable ({})", expected.english),
                    korean: format!("hbs: 엔진 제어: 쓸 수 없음({})", expected.korean),
                }
            );
        }
        assert!(request(start()).is_ok());
    }

    /// FX-START: a start's run digest of each test file, its image overrides and their
    /// refusals reach the run request as the command line's `--image` and the per-test
    /// expectation. The slips: the per-test digests dropped (the run checked against nothing) or
    /// taken as the whole run's, an image override lost or its name and path swapped, an image
    /// name that is no name or an empty path taken.
    #[test]
    fn the_run_digest_of_each_test_and_the_image_overrides_reach_the_run_request() {
        let mut two = start();
        two.tests.push(c::InputFile {
            path: "tests/other.hbt".into(),
            sha256: "3".repeat(64),
        });
        two.input_sha256 = None;
        two.test_inputs = vec!["4".repeat(64), "5".repeat(64)];
        two.images = vec![c::ImageInput {
            name: "app".into(),
            path: "images/app.elf".into(),
        }];
        let request = request(two.clone()).unwrap();
        assert_eq!(request.tests.len(), 2);
        assert_eq!(
            request.expected.unwrap().input_digest,
            ExpectedRunDigest::PerTest(vec![
                Digest::new(&format!("sha256:{}", "4".repeat(64))).unwrap(),
                Digest::new(&format!("sha256:{}", "5".repeat(64))).unwrap(),
            ])
        );
        assert_eq!(
            request.images,
            [ImageOverride {
                name: Name::new("app").unwrap(),
                path: PathBuf::from("images/app.elf"),
            }]
        );
        let whole = super::request(start()).unwrap();
        assert_eq!(
            whole.expected.unwrap().input_digest,
            ExpectedRunDigest::Whole(Digest::new(&format!("sha256:{}", "2".repeat(64))).unwrap())
        );
        assert!(whole.images.is_empty());
        let mut nameless = two.clone();
        nameless.images[0].name = "fast app".into();
        assert_eq!(
            super::request(nameless).err(),
            Some(text(
                "invalid image name: fast app",
                "이미지 이름이 올바르지 않다: fast app"
            ))
        );
        let mut pathless = two;
        pathless.images[0].path = String::new();
        assert_eq!(
            super::request(pathless).err(),
            Some(text(
                "the path of image app is empty",
                "이미지 app의 경로가 비었다"
            ))
        );
    }

    /// The words go with `usage` and `load` only: a digest mismatch and the run input's digest
    /// say why in their data, so their reply keeps the bytes of bundle C. Every message is the
    /// Korean words. The slips: words added to a refusal whose data says why, words left out of
    /// one whose detail does not, a host's reason said in one language.
    #[test]
    fn the_words_go_with_a_refusal_whose_data_does_not_say_why() {
        let a = Digest::new(&format!("sha256:{}", "a".repeat(64))).unwrap();
        let b = Digest::new(&format!("sha256:{}", "b".repeat(64))).unwrap();
        let target = || Known::Known(c::Target::Simulated);
        let file = CliError::Input(hbs_files::InputError::DigestMismatch {
            path: PathBuf::from("tests/example.hbt"),
            expected: a.clone(),
            actual: b.clone(),
        });
        let words = refusal_words(&file);
        assert_eq!(
            words,
            text(
                &format!(
                    "hbs: tests/example.hbt: digest mismatch: expected {}, bytes read {}",
                    a.hex(),
                    b.hex()
                ),
                &format!(
                    "hbs: tests/example.hbt: 다이제스트가 다르다: 기대 {}, 읽은 바이트 {}",
                    a.hex(),
                    b.hex()
                ),
            )
        );
        let refused = not_started(target(), &file, words.korean.clone());
        assert_eq!(refused.message, words.korean);
        assert_eq!(refused.words, None);
        let whole = CliError::InputDigest {
            expected: a.clone(),
            actual: b.clone(),
        };
        let refused = not_started(target(), &whole, refusal_words(&whole).korean);
        assert!(matches!(
            refused.reason,
            c::RefusalData::DigestMismatch { path: None, .. }
        ));
        assert_eq!(refused.words, None);
        let host = CliError::MachineHost {
            detail: text("EXAMPLE host reason", "EXAMPLE 호스트 이유"),
            control: None,
        };
        let read = CliError::Input(hbs_files::InputError::Read {
            path: PathBuf::from("tests/example.hbt"),
            detail: "EXAMPLE system words".into(),
        });
        let control = failure(text("EXAMPLE fault", "EXAMPLE 고장"));
        for (error, english, korean) in [
            (&host, "EXAMPLE host reason", "EXAMPLE 호스트 이유"),
            (
                &read,
                "hbs: tests/example.hbt: could not read file: OS raw text: EXAMPLE system words",
                "hbs: tests/example.hbt: 파일을 읽지 못했다: 운영체제 원문: EXAMPLE system words",
            ),
            (
                &control,
                "hbs: Engine control: Unavailable (EXAMPLE fault)",
                "hbs: 엔진 제어: 쓸 수 없음(EXAMPLE 고장)",
            ),
        ] {
            let refused = not_started(target(), error, refusal_words(error).korean);
            assert!(
                matches!(
                    refused.reason,
                    c::RefusalData::Usage { .. } | c::RefusalData::Load { .. }
                ),
                "{error:?}"
            );
            assert_eq!(refused.message, korean, "{error:?}");
            assert_eq!(
                refused.words,
                Some(Box::new(c::ErrorReason {
                    english: english.into(),
                    korean: korean.into(),
                })),
                "{error:?}"
            );
        }
    }

    /// FX-CLI5 (FX-CLI3 request 4, FX-GEN2 request 2): a refusal of the profile chain says its
    /// cause in each language of its words, the English one in English and the Korean one in
    /// Korean, and its detail is the English cause whatever the console language. The slips:
    /// the cause in the console's language inside the words of the other (the two-language
    /// refusal of before), a detail that follows `--lang`, the error's `Debug` form as the detail.
    #[test]
    fn a_profile_chain_refusal_says_its_cause_in_the_language_of_each_word() {
        let chain = CliError::ExpectedChain {
            detail: text("expected 2 files, read 1", "기대 2개, 읽은 1개"),
        };
        let english = "hbs: Profile chain: Unavailable (expected 2 files, read 1)";
        let korean = "hbs: 프로필 사슬: 쓸 수 없음(기대 2개, 읽은 1개)";
        assert_eq!(
            error_message_in(hbs_schema::language::Language::English, &chain),
            english
        );
        assert_eq!(
            error_message_in(hbs_schema::language::Language::Korean, &chain),
            korean
        );
        let refused = not_started(
            Known::Known(c::Target::Simulated),
            &chain,
            refusal_words(&chain).korean,
        );
        assert_eq!(
            refused.reason,
            c::RefusalData::Load {
                path: None,
                detail: "expected 2 files, read 1".into(),
            }
        );
        assert_eq!(refused.message, korean);
        assert_eq!(
            refused.words,
            Some(Box::new(c::ErrorReason {
                english: english.into(),
                korean: korean.into(),
            }))
        );
    }

    /// Package FU-LIM: a start refused for a file over its input limit is a load refusal with
    /// the file's path, its detail the limit's English words whatever the console language,
    /// and its words say the limit in each language. The slips: the error's `Debug` form as
    /// the detail and no path (the last arm of `refusal`), a detail that follows `--lang`, the
    /// limit in one language inside the words of the other (the words of before FU-LIM).
    #[test]
    fn a_file_over_its_input_limit_is_refused_with_its_path_and_the_limit_in_each_language() {
        let limit = CliError::Input(hbs_files::InputError::Limit {
            path: PathBuf::from("duts/base.dut.toml"),
            exceeded: hbs_files::InputLimitExceeded::Bytes {
                size: 2_097_153,
                limit: 2_097_152,
            },
        });
        let refused = not_started(
            Known::Known(c::Target::Simulated),
            &limit,
            refusal_words(&limit).korean,
        );
        assert_eq!(
            refused.reason,
            c::RefusalData::Load {
                path: Some("duts/base.dut.toml".into()),
                detail: "Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes".into(),
            }
        );
        let korean = "hbs: duts/base.dut.toml: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트";
        assert_eq!(refused.message, korean);
        assert_eq!(
            refused.words,
            Some(Box::new(c::ErrorReason {
                english: "hbs: duts/base.dut.toml: could not read file: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes".into(),
                korean: korean.into(),
            }))
        );
    }
}

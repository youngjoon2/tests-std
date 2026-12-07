//! The words of the bench session in the console language (FX-CLI request 4), through the real
//! `hbs.exe engine` with no `--lang`, `en` and `ko`.
//!
//! Only the requests that need no PC store write reach the real executable: its store is this
//! PC's (contract 51 section 2), which no test may write. They are a bench request while no bench
//! is open (`interactive.rs`), a preflight of a bench whose role has no wiring (`selection.rs`)
//! and a preflight with a manual session of a type no pack registers (`manual_scope.rs`); each
//! reads only the bench files, the install and this PC's trust record. The other words of the
//! session need an opened bench and are held by `sources` and the unit tests.

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::Duration;

use futures::{StreamExt, executor::block_on};
use hbs_rpc::{
    Connection, DevicePolicy, Event, Events, Intake, LaunchSpec, Message, Reaped, Termination,
    wait_until,
};
use hbs_wire::device::{Body, PeerInfo};
use hbs_wire::{Known, control as c};

use super::{LANGS, folder_for, pick, text, with_lang};
use crate::support::{self, Simulator, case_folder, supervised};

const LIMIT: Duration = Duration::from_secs(30);

/// One `hbs.exe engine` with bench control, its stderr gathered until it ends.
struct Engine {
    connection: Connection,
    events: Events,
}

impl Engine {
    fn start(case: &Path, lang: Option<&str>) -> Engine {
        let executable = support::install(&case.join("설치"), Simulator::Real);
        let (connection, events) = block_on(hbs_rpc::connect_device(
            LaunchSpec {
                executable,
                args: with_lang(lang, &[OsString::from("engine")]),
                cwd: case.to_path_buf(),
                environment: support::environment(),
                termination: Termination::SafeOnEof,
            },
            DevicePolicy {
                classify: |_| Intake::Normal,
                reserve: 1,
            },
        ))
        .unwrap();
        let mut engine = Engine { connection, events };
        let hello = engine.call(
            c::Method::Initialize,
            &c::Initialize {
                protocol: c::CONTROL_PROTOCOL,
                bench_control: Some(true),
                client: PeerInfo {
                    name: "hbstudio".into(),
                    version: "example".into(),
                },
            },
        );
        assert!(hello.field("result").is_some(), "{}", hello.raw());
        engine
    }

    fn call(&mut self, method: c::Method, body: &impl Body) -> Message {
        let params = body.encode().unwrap();
        let mut pending = self
            .connection
            .request(method.as_str(), Some(&params))
            .unwrap();
        wait_until(&mut pending, LIMIT).unwrap().unwrap()
    }

    /// The refusal of `method`.
    fn refused(&mut self, method: c::Method, body: &impl Body) -> c::ErrorData {
        let answer = self.call(method, body);
        let raw = answer
            .field("error")
            .unwrap_or_else(|| panic!("expected a refusal: {}", answer.raw()));
        c::ErrorObject::decode(raw).unwrap().value.data
    }

    /// Shuts the engine down and gives what it wrote on stderr, after it ended with 0.
    fn finish(mut self) -> String {
        let done = self.call(c::Method::Shutdown, &c::Shutdown {});
        assert!(done.field("result").is_some(), "{}", done.raw());
        self.connection.close_stdin();
        let mut stderr = Vec::new();
        loop {
            match wait_until(&mut self.events.next(), LIMIT).unwrap() {
                Some(Event::Stderr(bytes)) => stderr.extend(bytes),
                Some(Event::Ended(_)) | None => break,
                Some(Event::Message(message)) => panic!("{}", message.raw()),
                Some(other) => panic!("{other:?}"),
            }
        }
        assert!(matches!(
            self.connection.reap_within(LIMIT),
            Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
        ));
        text(&stderr)
    }
}

/// The input pin of the file at `path`.
fn pin(path: &Path) -> c::InputFile {
    c::InputFile {
        path: path.to_str().unwrap().to_owned(),
        sha256: hbs_files::digest(&fs::read(path).unwrap()).hex().to_owned(),
    }
}

/// A bench of one device that wires no role of `board_a`, and the profile `board_a` of stage 1,
/// in `folder`.
fn bench_files(folder: &Path, manual: Option<Box<c::ManualBinding>>) -> c::BenchFiles {
    let project = support::project(&folder.join("프로젝트"));
    let bench = folder.join("example_bench.bench.toml");
    fs::write(
        &bench,
        "schema = 1\nname = \"example_bench\"\n\n[device.supply]\ndriver = \"std.supply\"\naddress = \"tcp:192.0.2.1:5025\"\n",
    )
    .unwrap();
    c::BenchFiles {
        bench: pin(&bench),
        bench_local: None,
        profile_chain: vec![pin(&project.join("duts").join("board_a.dut.toml"))],
        manual,
    }
}

/// A bench request while no bench is open is refused with its spelling (`no_open_bench`) and no
/// reason of the host's in the reply; the engine's stderr says it in the chosen language. Before
/// the fix the stderr line was Korean in every language.
#[test]
fn a_bench_request_without_an_open_bench_is_said_in_the_chosen_language() {
    if supervised(
        "fx_cli2::bench_session::a_bench_request_without_an_open_bench_is_said_in_the_chosen_language",
    ) {
        return;
    }
    let case = case_folder();
    for lang in LANGS {
        let mut engine = Engine::start(&folder_for(&case, lang), lang);
        for method in [c::Method::Keep, c::Method::CloseBench] {
            let refused = engine.refused(method, &c::BenchConnection { session: 17 });
            assert_eq!(refused.kind, Known::Known(c::ErrorKind::InvalidRequest));
            assert_eq!(refused.detail.as_deref(), Some("no_open_bench"));
            assert!(refused.reason.is_none(), "{refused:?}");
        }
        let stderr = engine.finish();
        let said = pick(lang, "No open bench", "열린 벤치가 없음");
        assert_eq!(support::lf_lines(&stderr), [said, said], "{lang:?}");
    }
}

/// The preflight of a bench that wires no role of the profile is refused as `wiring_missing`; its
/// words name the role in the chosen language. A manual session of a type no pack registers is
/// refused before that with the host's reason in both languages in the reply, and in the chosen
/// one on stderr. Before the fix both were Korean in every language, and the reply's reason held
/// the Korean words under `english` too.
#[test]
fn a_bench_preflight_refusal_is_said_in_the_chosen_language() {
    if supervised(
        "fx_cli2::bench_session::a_bench_preflight_refusal_is_said_in_the_chosen_language",
    ) {
        return;
    }
    let case = case_folder();
    for lang in LANGS {
        let folder = folder_for(&case, lang);
        let unwired = bench_files(&folder.join("배선 없음"), None);
        let manual = bench_files(
            &folder.join("수동"),
            Some(Box::new(c::ManualBinding {
                role: "manual_role".into(),
                type_id: "nope@1".into(),
                safe_position: None,
                target: c::ManualTarget::Endpoint {
                    device: "supply".into(),
                    endpoint: "out".into(),
                    channel: "1".into(),
                    // The session's limit; the unknown type refuses the session before it.
                    limits: vec![c::ManualLimit {
                        kind: "voltage".into(),
                        max: hbs_wire::device::ArgValue {
                            value: hbs_wire::RawJson::new(
                                hbs_rpc::RawValue::from_string("\"5\"".into()).unwrap(),
                            ),
                            unit: Some("V".into()),
                            kind: None,
                        },
                        min: None,
                    }],
                },
            })),
        );
        let mut engine = Engine::start(&folder, lang);
        let refused = engine.refused(c::Method::Inspect, &unwired);
        assert_eq!(refused.kind, Known::Known(c::ErrorKind::InvalidRequest));
        assert_eq!(refused.detail.as_deref(), Some("wiring_missing"));
        assert!(refused.reason.is_none(), "{refused:?}");
        let refused = engine.refused(c::Method::Inspect, &manual);
        assert_eq!(refused.detail.as_deref(), Some("bench_request_refused"));
        let reason = refused.reason.unwrap();
        assert_eq!(
            reason.english,
            "The type of the manual session is not registered"
        );
        assert_eq!(reason.korean, "수동 세션 타입이 등록되지 않음");
        let stderr = engine.finish();
        assert_eq!(
            support::lf_lines(&stderr),
            [
                pick(lang, "Role main has no wiring", "역할 main 배선 없음"),
                pick(
                    lang,
                    "The type of the manual session is not registered",
                    "수동 세션 타입이 등록되지 않음"
                ),
            ],
            "{lang:?}"
        );
    }
}

/// The engine mode lists the permit of the PC store in the worker's own user folder (package
/// TEST-STORE). Catches an engine a test starts through `hbs_rpc` with the app data of the person
/// at this PC: `support::environment` without the user folder.
#[test]
fn the_engine_reads_the_pc_store_under_target() {
    if supervised("fx_cli2::bench_session::the_engine_reads_the_pc_store_under_target") {
        return;
    }
    // Seen before the engine starts: without it the engine would read this PC's store.
    let own = format!("{:?}", hbs_testkit::user_environment());
    assert!(format!("{:?}", support::environment()).contains(&own));
    let id = crate::app_data::hold_permit();
    let mut engine = Engine::start(&case_folder(), None);
    let answer = engine.call(
        c::Method::PermitManage,
        &c::PermitAction {
            operation: Known::Known(c::PermitOperation::List),
            permit: None,
        },
    );
    let report = c::PermitReport::decode(answer.field("result").unwrap())
        .unwrap()
        .value;
    let listed: Vec<&str> = report.permits.iter().map(|p| p.permit.as_str()).collect();
    assert_eq!(listed, [id]);
    engine.finish();
}

//! Package FX-SIMCMD (FR judgment 96, D-8 and the judgment on FX-ENG3's request 1): a simulation
//! run starts a code command that declares `sim = "host_only"`. The project is
//! `fixtures/s9/sim_command`: the std supply `main` and the project pack `acme` with the command
//! `acme.adc_read@1` in the form of design 14 (an `int` channel, a measured output in V, one role,
//! `host_only`). Its program `adc.exe` is the replay peer of `hbs_testkit` with a hand transcript;
//! it reads `psu.voltage` through the host (a callback the engine sends to the twin through the
//! guard), waits 2 ms of the run's clock (a callback the engine waits on the virtual clock) and
//! gives the reading back as its output.
//!
//! Admission reads the pack's permission from the PC store `hbs.exe` is given. The real
//! `hbs.exe` reads this PC's store, which no test may write (`AGENTS.md` 4), so the runs that
//! start the command call the library `hbs.exe` calls (`hbs_cli::run`, and `hbs_cli::engine_at`
//! in a process of this test executable for the app's engine mode), with a scratch store that
//! permits the pack; the simulator and the command are the real processes. The refusal that needs
//! no permission runs the real `hbs.exe`.
//!
//! Each case names the old answer it catches.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use hbs_catalog::PackPlace;
use hbs_cli::{HostLimits, Install};
use hbs_machine_store::read::{StoreRoot, TrustEntry, TrustRecord};
use hbs_record::{EventBody, ExitCode, LetSource, LineValue, NodePhase, ReadCause};
use hbs_rpc::{Id, Message, MessageKind};
use hbs_schema::{ClockName, Origin, Value, Verdict};
use hbs_wire::{Known, control as c, device::Body, device::PeerInfo};

use crate::support::{self, PROGRAM, Simulator, case_folder, supervised};

const READ: &str =
    include_str!("../../../../fixtures/s9/sim_command/transcripts/adc_read.transcript");
const STALL: &str =
    include_str!("../../../../fixtures/s9/sim_command/transcripts/adc_stall.transcript");

/// The test of `tests/adc.hbt` that judges the command's output in place.
const CALLED: &str = "ADC channel reads the rail";
/// The test of `tests/adc.hbt` that names the output (`let s = call …`) and copies the name.
const NAMED: &str = "Output named and copied";

/// The declaration line the variant without `host_only` leaves out.
const HOST_ONLY: &str = "sim = \"host_only\"\n";

/// The result line of a run whose profile names no model (the fixture's profile has none).
const NO_MODEL: &str = "[시뮬레이션 실행] DUT 모델 없음";

/// One case folder: the install (`hbs.exe`, the real `hbs-sim.exe`, the product packs), the
/// fixture project with `adc.exe` in its pack, and the scratch PC store that permits the pack.
struct Case {
    folder: PathBuf,
    exe: PathBuf,
    project: PathBuf,
    adc: PathBuf,
    root: StoreRoot,
    /// The pack digest, the `manifest_sha256` the host greets `adc.exe` with.
    digest: String,
}

impl Case {
    /// The case in `folder`, `adc.exe` answering `script`; without `host_only` in the command's
    /// declaration when `host_only` is false.
    fn new(folder: &Path, script: &str, host_only: bool) -> Case {
        let exe = support::install(&folder.join("install"), Simulator::Real);
        let project = folder.join("project");
        support::copy_tree(&support::in_repository("fixtures/s9/sim_command"), &project);
        let pack = project.join(".hbstudio").join("packs").join("acme");
        let manifest = fs::read_to_string(pack.join("pack.toml")).unwrap();
        assert_eq!(manifest.matches(HOST_ONLY).count(), 1, "{manifest}");
        let manifest = if host_only {
            manifest
        } else {
            manifest.replace(HOST_ONLY, "")
        };
        fs::write(pack.join("pack.toml"), &manifest).unwrap();
        let adc = pack.join("adc.exe");
        fs::copy(support::built("hbs-peer.exe"), &adc).unwrap();
        let digest = hbs_files::pack_digest(&[
            ("pack.toml".into(), hbs_files::digest(manifest.as_bytes())),
            (
                "adc.exe".into(),
                hbs_files::digest(&fs::read(&adc).unwrap()),
            ),
        ]);
        fs::write(
            hbs_testkit::peer::script_path(&adc),
            script.replace("@HASH@", digest.hex()),
        )
        .unwrap();
        let root = StoreRoot::new(folder.join("machine")).unwrap();
        hbs_machine_store::fixtures::write_trust(
            &root,
            &TrustRecord {
                entries: vec![TrustEntry {
                    pack: hbs_schema::fixtures::type_name("acme"),
                    version: hbs_bench::Version {
                        major: 1,
                        minor: 0,
                        patch: 0,
                    },
                    place: PackPlace::Project,
                    digest: digest.clone(),
                    interpreter: None,
                    development_folder: None,
                    listed_files: None,
                }],
            },
        )
        .unwrap();
        Case {
            folder: folder.to_path_buf(),
            exe,
            project,
            adc,
            root,
            digest: digest.hex().to_owned(),
        }
    }

    fn test_file(&self) -> PathBuf {
        self.project.join("tests").join("adc.hbt")
    }

    fn profile(&self) -> PathBuf {
        self.project.join("duts").join("adc_board.dut.toml")
    }

    /// The install `hbs.exe` forms for this case, without a PC store.
    fn install(&self) -> Install {
        Install::beside(&self.exe).with_user_packs(self.folder.join("user packs"))
    }

    /// `hbs run tests/adc.hbt --dut duts/adc_board.dut.toml --simulated --out <runs>` with the
    /// tests `chosen` (all when empty), through the library with this case's PC store: the exit
    /// code, the result lines, the error stream and the run folder.
    fn run(&self, chosen: &[&str]) -> (ExitCode, Vec<String>, String, PathBuf) {
        self.run_with(&self.install().with_machine_root(self.root.clone()), chosen)
    }

    /// [`Case::run`] with `install`.
    fn run_with(
        &self,
        install: &Install,
        chosen: &[&str],
    ) -> (ExitCode, Vec<String>, String, PathBuf) {
        let mut request = support::request(
            &self.test_file(),
            &self.profile(),
            &self.folder.join("runs"),
        );
        request.selection.tests = chosen.iter().map(|title| (*title).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = hbs_cli::run(
            &request,
            install,
            &HostLimits::PRODUCT,
            "example",
            &mut out,
            &mut err,
        );
        let err = String::from_utf8(err).unwrap();
        let Ok(code) = code else {
            panic!("{code:?}: {err}");
        };
        let folder = support::run_folder(&request.out);
        (code, support::lines_of(&out), err, folder)
    }

    /// What `adc.exe` received, masked as the transcripts are, and what `script` expects.
    fn journal(&self, script: &str) -> (Vec<String>, Vec<String>) {
        let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&self.adc)).unwrap();
        let received = support::lf_lines(&journal)
            .into_iter()
            .filter(|line| !line.starts_with(hbs_testkit::peer::JOURNAL_ARG_PREFIX))
            .map(|line| hbs_wire::device::mask_transcript_line(line).unwrap())
            .collect();
        let expected = script
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .map(|line| line.replace("@HASH@", &self.digest))
            .collect();
        (received, expected)
    }
}

/// The lines of the record in `folder`.
fn record(folder: &Path) -> Vec<EventBody> {
    hbs_run_store::read_run(folder)
        .unwrap()
        .events
        .into_iter()
        .map(|event| event.body)
        .collect()
}

/// `12 V`, the voltage the twin of `main` reads after `main.set voltage=12V` and `main.on`.
fn twelve_volts(value: &LineValue) -> bool {
    matches!(value, LineValue::Known(Value::Quantity(quantity))
        if quantity.value.to_string() == "12" && quantity.unit.symbol == "V")
}

/// What the record of a run of both tests holds: for each invocation, the callback's read of
/// `main.voltage` (a line read, from the twin, on the virtual clock) and the command's output
/// `value` (measured, 12 V, virtual); and the two verdicts, both passes.
fn assert_both_ran(lines: &[EventBody]) {
    let reads: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Read(read)
                if read.role.as_str() == "main" && read.reading.as_str() == "voltage" =>
            {
                Some(read)
            }
            _ => None,
        })
        .collect();
    assert_eq!(reads.len(), 2, "{lines:#?}");
    for read in &reads {
        assert_eq!(read.cause, ReadCause::Line, "{read:?}");
        assert_eq!(read.clock, Some(ClockName::Virtual), "{read:?}");
        assert!(
            read.values.len() == 1 && twelve_volts(&read.values[0].value),
            "{read:?}"
        );
    }
    let outputs: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::CommandValue(value) => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(outputs.len(), 2, "{lines:#?}");
    for output in &outputs {
        assert_eq!(output.command, "acme.adc_read@1");
        assert_eq!(output.label, "value");
        assert_eq!(output.origin, Some(Origin::Measured));
        assert_eq!(output.clock, ClockName::Virtual);
        assert!(twelve_volts(&output.value), "{output:?}");
    }
    let verdicts: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict.verdict),
            _ => None,
        })
        .collect();
    assert_eq!(verdicts, [Verdict::Pass, Verdict::Pass], "{lines:#?}");
    assert!(
        !lines
            .iter()
            .any(|line| matches!(line, EventBody::NodeError(_))),
        "{lines:#?}"
    );
}

/// Acceptance 1 and 4 of the brief (FR-FNA-16's command-line share): `hbs run --simulated` runs
/// `acme.adc_read` to its end in both tests of the file, on the pack's one connection: the host
/// greets the process with the pack digest, gives it `command.run` with the command's virtual
/// deadline, answers the `psu.voltage` callback with the twin's reading and the 2 ms wait with
/// the virtual clock's arrival, and judges and records its output. The second test names the
/// output (`let s = call …`) and copies the name (`let t = $s`), which its check reads, and the
/// record holds both `let` lines with their sources (FX-END, [`assert_named_and_copied`]). Exit 0.
/// Catches the old answer: preflight's `code-host-unavailable: acme.adc_read@1` (exit 2, no
/// process started); and a host that greets with another digest, answers a callback with
/// something else than the twin's value, or opens a second process for the second invocation
/// (the journal differs from the transcript).
#[test]
fn a_host_only_code_command_runs_to_its_verdict_and_record() {
    if supervised("fx_simcmd::a_host_only_code_command_runs_to_its_verdict_and_record") {
        return;
    }
    let case = Case::new(&case_folder(), READ, true);
    let (code, out, err, folder) = case.run(&[]);
    assert_eq!(code, ExitCode::Clean, "{err}");
    assert_eq!(
        out,
        support::result_lines(
            "adc_board",
            &[
                NO_MODEL,
                &format!("[시뮬레이션 실행] 통과: {CALLED}"),
                &format!("[시뮬레이션 실행] 통과: {NAMED}"),
            ],
            &folder,
        ),
        "{err}"
    );
    let (received, expected) = case.journal(READ);
    assert_eq!(received, expected, "{err}");
    let lines = record(&folder);
    assert_both_ran(&lines);
    assert_named_and_copied(&lines);
}

/// FX-END (FR judgment 96 on the FX-ENG4 request 2, FX-SIMCMD's remaining item): the second
/// test's two `let` lines through the real host. `let s = call …` (line 18) names the command's
/// output: the source `command` (the command's id as its `command_value` line spells it, the
/// output `value`), the output's value (12 V) and origin (measured), the command's interval on the
/// virtual clock. `let t = $s` (line 19) copies it: the source `from` (`s`), the same value and
/// origin, no interval of its own. Catches a host or an engine that leaves the named output or the
/// copy out of the record (their values were in no line before FX-ENG4), another source, another
/// value or origin.
fn assert_named_and_copied(lines: &[EventBody]) {
    let lets: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Let(binding) => Some(binding),
            _ => None,
        })
        .collect();
    let [named, copied] = lets.as_slice() else {
        panic!("two let lines: {lines:#?}");
    };
    assert_eq!(
        (named.name.as_str(), named.step.line, &named.source),
        (
            "s",
            18,
            &LetSource::Command {
                command: "acme.adc_read@1".to_owned(),
                output: hbs_schema::Name::new("value").unwrap(),
            }
        )
    );
    assert!(twelve_volts(&named.value), "{named:?}");
    assert_eq!(named.origin, Some(Origin::Measured));
    assert_eq!(named.clock, Some(ClockName::Virtual));
    assert!(named.evidence.is_some(), "{named:?}");
    assert_eq!(
        (copied.name.as_str(), copied.step.line, &copied.source),
        (
            "t",
            19,
            &LetSource::From(hbs_schema::Name::new("s").unwrap())
        )
    );
    assert_eq!(
        (&copied.value, copied.origin, copied.evidence, copied.clock),
        (&named.value, named.origin, None, None)
    );
}

/// Acceptance 2: the same command without `host_only`, run by the real `hbs.exe`, is
/// `cannot-simulate` on its line before the simulator or the command's process starts (exit 2,
/// a record of the refusal); the line says the fixed words of ux 3 with the spelling (FX-CLI5).
/// Catches a host that admits any code command in a simulation (the command would run) or that
/// says `code-host-unavailable` for it, and a line with the spelling alone.
#[test]
fn without_host_only_the_command_cannot_be_simulated() {
    if supervised("fx_simcmd::without_host_only_the_command_cannot_be_simulated") {
        return;
    }
    let case = Case::new(&case_folder(), READ, false);
    let out = case.folder.join("runs");
    let ran = support::run_hbs(
        &case.exe,
        &support::arguments(&case.test_file(), &case.profile(), &out),
        &case.project,
    );
    let err = String::from_utf8(ran.stderr.clone()).unwrap();
    assert_eq!(ran.exit_code, Some(2), "{err}");
    assert!(
        err.lines().any(|line| line
            == "hbs: [사전 점검] 시뮬레이션할 수 없음 · cannot-simulate: acme.adc_read@1")
            && !err.contains("code-host-unavailable"),
        "{err}"
    );
    assert!(
        !hbs_testkit::peer::journal_path(&case.adc).exists(),
        "the command's process started"
    );
    let lines = record(&support::run_folder(&out));
    assert!(
        lines
            .iter()
            .any(|line| matches!(line, EventBody::Refused(refused)
            if refused.preflight.iter().any(|refusal| refusal.kind == "cannot-simulate"
                && refusal.subject == "acme.adc_read@1"))),
        "{lines:#?}"
    );
}

/// PKX-N 3 (ADR 0060, DRAFT-2 3.6): a project pack that `hbs pack dev` recorded in development
/// keeps running its `host_only` command after its files changed since the grant (the run passes
/// both tests through the real simulator and command process), where an ordinary grant of the
/// same bytes before the edit is `허용 뒤 바뀜` and the run is refused before the process starts
/// (exit 2, `code-host-unavailable`). The engine refuses an unattended permit for a pack in
/// development (`hbs_engine`'s `a_human_can_arm_a_development_device_but_cannot_issue_a_permit_for_it`).
/// Catches `pack dev` writing an ordinary grant, and a development grant bound to its digest.
#[test]
fn a_pack_in_development_runs_its_host_only_command_after_an_edit() {
    if supervised("fx_simcmd::a_pack_in_development_runs_its_host_only_command_after_an_edit") {
        return;
    }
    let case = Case::new(&case_folder(), READ, true);
    let pack = case.project.join(".hbstudio").join("packs").join("acme");
    let manifest = pack.join("pack.toml");
    let current = fs::read(&manifest).unwrap();
    // The grant sees the manifest before an edit; the run sees it after (the bytes the hand
    // transcript greets with).
    let mut before = current.clone();
    before.extend_from_slice(b"# EXAMPLE before the edit\n");
    fs::write(&manifest, &before).unwrap();
    hbs_machine_store::fixtures::write_trust(&case.root, &TrustRecord { entries: vec![] }).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = hbs_cli::pack_develop(
        &hbs_cli::PackEnableRequest {
            folder: pack.clone(),
            interpreter: None,
        },
        &case.install(),
        &case.root,
        &mut std::io::Cursor::new(b"acme\n"),
        &mut out,
        &mut err,
    );
    assert_eq!(
        code.unwrap(),
        hbs_cli::PackEnableCode::Enabled,
        "{}",
        String::from_utf8_lossy(&err)
    );
    fs::write(&manifest, &current).unwrap();
    let (code, _, err, folder) = case.run(&[]);
    assert_eq!(code, ExitCode::Clean, "{err}");
    assert_both_ran(&record(&folder));
    // The same grant as an ordinary one: the edited pack is not permitted to run.
    let mut trust = hbs_machine_store::read::TrustReader::open(case.root.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    assert_eq!(trust.entries.len(), 1);
    assert_eq!(
        trust.entries[0].development_folder.as_deref(),
        Some(pack.as_path())
    );
    trust.entries[0].development_folder = None;
    hbs_machine_store::fixtures::write_trust(&case.root, &trust).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    let (code, _, err, _) = case.run(&[]);
    assert_eq!(code, ExitCode::Errored, "{err}");
    assert!(
        err.contains("code-host-unavailable: acme.adc_read@1"),
        "{err}"
    );
}

/// A library caller that gives the run no PC store: no pack permission can be read, so the
/// `host_only` command is `code-host-unavailable` with that reason on its refusal (exit 2), and
/// no process starts. Catches a refusal that does not say why, and a host that starts a command
/// of a pack whose permission it did not read.
#[test]
fn without_a_pc_store_the_command_is_refused_with_the_reason() {
    if supervised("fx_simcmd::without_a_pc_store_the_command_is_refused_with_the_reason") {
        return;
    }
    let case = Case::new(&case_folder(), READ, true);
    let (code, _, err, folder) = case.run_with(&case.install(), &[]);
    assert_eq!(code, ExitCode::Errored, "{err}");
    let reason = "실행에 PC 저장소가 주어지지 않아 팩 허용을 읽을 수 없음";
    assert!(
        err.contains(&format!("code-host-unavailable: acme.adc_read@1: {reason}")),
        "{err}"
    );
    assert!(
        !hbs_testkit::peer::journal_path(&case.adc).exists(),
        "the command's process started"
    );
    let lines = record(&folder);
    assert!(
        lines.iter().any(|line| matches!(line, EventBody::Refused(refused)
            if refused.preflight.iter().any(|refusal| refusal.kind == "code-host-unavailable"
                && refusal.subject == "acme.adc_read@1: the run was given no PC store, so no pack permission can be read"))),
        "{lines:#?}"
    );
}

/// Acceptance 3: a command process that takes its command and never answers is ended at its
/// real-time limit (5000 ms, the call deadline); the console says so, and the line's record is
/// an error whose cause is the deadline with that reason (exit 2). The host sent the process
/// nothing after `command.run`. Catches a host that waits on the process for ever (the
/// supervisor's case limit), and an end without its reason on the line.
#[test]
fn a_command_process_past_its_limit_is_ended_and_its_line_errs_with_the_reason() {
    if supervised(
        "fx_simcmd::a_command_process_past_its_limit_is_ended_and_its_line_errs_with_the_reason",
    ) {
        return;
    }
    let case = Case::new(&case_folder(), STALL, true);
    let started = Instant::now();
    let (code, out, err, folder) = case.run(&[CALLED]);
    assert!(started.elapsed() >= Duration::from_millis(5000));
    assert_eq!(code, ExitCode::Errored, "{err}");
    assert_eq!(
        out,
        support::result_lines(
            "adc_board",
            &[
                NO_MODEL,
                &format!("[시뮬레이션 실행] 오류: {CALLED}"),
                "[시뮬레이션 실행] 노드 오류: tests/adc.hbt:10 [file/test:1] (command: deadline · \
                 the command process did not end within 5000 ms of real time and was ended)",
            ],
            &folder,
        ),
        "{err}"
    );
    assert!(
        err.contains(
            "hbs: acme.adc_read@1: 명령 프로세스가 실제 시간 5000 ms 안에 끝나지 않아 끝냈다"
        ),
        "{err}"
    );
    let (received, expected) = case.journal(STALL);
    assert_eq!(received, expected, "{err}");
    let lines = record(&folder);
    let errors: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NodeError(error) => Some(error),
            _ => None,
        })
        .collect();
    assert_eq!(errors.len(), 1, "{lines:#?}");
    assert_eq!(errors[0].phase, NodePhase::Command);
    assert_eq!(errors[0].cause.kind, "deadline");
    assert_eq!(
        errors[0].cause.text.as_deref(),
        Some("the command process did not end within 5000 ms of real time and was ended")
    );
    assert!(
        !lines
            .iter()
            .any(|line| matches!(line, EventBody::CommandValue(_))),
        "{lines:#?}"
    );
}

/// The mark that makes [`engine_owner`] serve the engine; libtest's `--skip` with it skips no
/// test of this module.
const OWNER_MARK: &str = "EXAMPLE_SIMCMD_ENGINE_OWNER";

/// The app's engine (`hbs.exe engine`'s library) in a process of this test executable, in its
/// case folder, with the case's install and PC store. Only [`the_engine_mode_runs_the_command_too`]
/// starts it so.
#[test]
fn engine_owner() {
    if !std::env::args().any(|argument| argument == OWNER_MARK) {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let install = Install::beside(&folder.join("install").join("hbs.exe"))
        .with_user_packs(folder.join("user packs"));
    hbs_cli::engine_at(
        &install,
        hbs_cli::engine_stdio().unwrap(),
        "example",
        &mut std::io::stderr(),
        StoreRoot::new(folder.join("machine")).unwrap(),
    )
    .unwrap();
}

/// A client of the engine control over the started engine's pipes.
struct Client {
    child: hbs_testkit::Started,
    next_id: u32,
    next_heartbeat: Instant,
    finished: Option<c::Finished>,
}

impl Client {
    fn send(&mut self, method: c::Method, body: &impl Body) -> u32 {
        self.next_id += 1;
        let request = include_str!("../../../../fixtures/s4/control/interactive.request")
            .replace("REQUEST_ID", &self.next_id.to_string())
            .replace("REQUEST_METHOD", method.as_str())
            .replace("REQUEST_PARAMS", body.encode().unwrap().get());
        self.child.write(request.as_bytes());
        self.next_id
    }

    /// The next protocol message, the engine kept alive by heartbeats meanwhile. A finished note
    /// is kept. Progress is not credited: the client takes the first note only, and the engine
    /// sends `run.finished` without a credit (`run_bridge::poll_output`).
    fn read(&mut self) -> Message {
        loop {
            if Instant::now() >= self.next_heartbeat {
                self.child.write(include_bytes!(
                    "../../../../fixtures/s4/control/heartbeat.notification"
                ));
                self.next_heartbeat = Instant::now() + Duration::from_millis(500);
            }
            let Some(line) = self.child.read_line_before(self.next_heartbeat) else {
                continue;
            };
            if !line.starts_with(b"{") {
                continue;
            }
            let message = Message::parse(&line).unwrap();
            if let MessageKind::Notification { method } = &message.kind {
                match c::Method::parse(method) {
                    Some(c::Method::Progress) => {}
                    Some(c::Method::Finished) => {
                        self.finished = Some(
                            c::Finished::decode(message.field("params").unwrap())
                                .unwrap()
                                .value,
                        );
                    }
                    other => panic!("unexpected notification {other:?}: {}", message.raw()),
                }
            }
            return message;
        }
    }

    fn call(&mut self, method: c::Method, body: &impl Body) -> Message {
        let id = self.send(method, body);
        loop {
            let message = self.read();
            if let MessageKind::Response {
                id: Id::Number(number),
                ..
            } = &message.kind
            {
                assert_eq!(number, &id.to_string(), "{}", message.raw());
                return message;
            }
        }
    }

    fn start(&mut self, start: &c::Start) -> c::StartReply {
        let answer = self.call(c::Method::Start, start);
        c::StartReply::decode(answer.field("result").unwrap())
            .unwrap()
            .value
    }
}

/// Acceptance 5: the app's engine mode runs the same file the same way. The engine is the
/// library of `hbs.exe engine` (`engine_at`) in a process of this test executable with the case's
/// PC store, driven over its pipes as the app drives it: `engine.initialize`, `run.start` of a
/// simulated run (the first start's digest refusal names the run input digest, which the second
/// start pins), heartbeats and credits, then `run.finished`. Exit 0 and the same record as the
/// command line's. Catches an engine mode whose simulation admits no code command (preflight's
/// `code-host-unavailable`, exit 2).
#[test]
fn the_engine_mode_runs_the_command_too() {
    if supervised("fx_simcmd::the_engine_mode_runs_the_command_too") {
        return;
    }
    let folder = case_folder();
    let case = Case::new(&folder, READ, true);
    let mut client = Client {
        child: hbs_testkit::start_bounded(
            &std::env::current_exe().unwrap(),
            &[
                "--exact",
                "fx_simcmd::engine_owner",
                "--nocapture",
                "--quiet",
                "--skip",
                OWNER_MARK,
            ]
            .map(OsString::from),
            &folder,
            b"",
            PROGRAM,
        ),
        next_id: 0,
        next_heartbeat: Instant::now() + Duration::from_millis(500),
        finished: None,
    };
    let hello = client.call(
        c::Method::Initialize,
        &c::Initialize {
            protocol: c::CONTROL_PROTOCOL,
            client: PeerInfo {
                name: "hbstudio".into(),
                version: "example".into(),
            },
            bench_control: None,
        },
    );
    assert!(hello.field("result").is_some(), "{}", hello.raw());
    let pin = |path: &Path| c::InputFile {
        path: path.to_str().unwrap().to_owned(),
        sha256: hbs_files::digest(&fs::read(path).unwrap()).hex().to_owned(),
    };
    let mut start = c::Start {
        bench_session: None,
        tests: vec![pin(&case.test_file())],
        profile_chain: vec![pin(&case.profile())],
        input_sha256: Some("0".repeat(64)),
        test_inputs: Vec::new(),
        target: Known::Known(c::Target::Simulated),
        selection: c::Selection {
            tests: Vec::new(),
            tags: Vec::new(),
        },
        output_parent: folder.join("runs").to_str().unwrap().to_owned(),
        monitor: None,
        images: Vec::new(),
        real_time: None,
        requested_by: None,
        suite: None,
    };
    let c::StartReply::NotStarted(refused) = client.start(&start) else {
        panic!("a start with a run input digest of zeros started");
    };
    let c::RefusalData::DigestMismatch {
        path: None, actual, ..
    } = refused.reason
    else {
        panic!("{:?}", refused.reason);
    };
    start.input_sha256 = Some(actual);
    let c::StartReply::Started(started) = client.start(&start) else {
        panic!("the pinned start did not start");
    };
    while client.finished.is_none() {
        client.read();
    }
    let finished = client.finished.take().unwrap();
    assert_eq!(finished.run, started.run);
    assert_eq!((finished.exit_code, finished.complete), (0, true));
    let ended = client.child.finish();
    let (received, expected) = case.journal(READ);
    assert_eq!(
        received,
        expected,
        "{}",
        String::from_utf8_lossy(&ended.stderr)
    );
    assert_both_ran(&record(Path::new(&started.directory)));
}

/// FX-START (`fix.md` F1 (가)): real speed is refused for a run that calls a code command. Its
/// process is bounded in real time (5000 ms from its invocation), so at real speed a wait its
/// callbacks ask for (here 2 ms; a longer one past the bound) would take that much of the wall
/// clock and could end the command where the virtual clock does not: the record would not be the
/// same run's. The app's engine mode, as in [`the_engine_mode_runs_the_command_too`]: the start of
/// the same file with `real_time` is not started (`usage`, the command named, no run folder) and
/// the command's process does not start; the same start without `real_time` then runs. The slips:
/// a run at real speed that calls the command (its process starts, its journal exists), a
/// refusal after a folder was made, a refusal that does not name the command.
#[test]
fn the_engine_mode_refuses_real_speed_for_a_code_command() {
    if supervised("fx_simcmd::the_engine_mode_refuses_real_speed_for_a_code_command") {
        return;
    }
    let folder = case_folder();
    let case = Case::new(&folder, READ, true);
    let mut client = Client {
        child: hbs_testkit::start_bounded(
            &std::env::current_exe().unwrap(),
            &[
                "--exact",
                "fx_simcmd::engine_owner",
                "--nocapture",
                "--quiet",
                "--skip",
                OWNER_MARK,
            ]
            .map(OsString::from),
            &folder,
            b"",
            PROGRAM,
        ),
        next_id: 0,
        next_heartbeat: Instant::now() + Duration::from_millis(500),
        finished: None,
    };
    let hello = client.call(
        c::Method::Initialize,
        &c::Initialize {
            protocol: c::CONTROL_PROTOCOL,
            client: PeerInfo {
                name: "hbstudio".into(),
                version: "example".into(),
            },
            bench_control: None,
        },
    );
    assert!(hello.field("result").is_some(), "{}", hello.raw());
    let pin = |path: &Path| c::InputFile {
        path: path.to_str().unwrap().to_owned(),
        sha256: hbs_files::digest(&fs::read(path).unwrap()).hex().to_owned(),
    };
    let out = folder.join("runs");
    let mut start = c::Start {
        bench_session: None,
        tests: vec![pin(&case.test_file())],
        profile_chain: vec![pin(&case.profile())],
        input_sha256: Some("0".repeat(64)),
        test_inputs: Vec::new(),
        target: Known::Known(c::Target::Simulated),
        selection: c::Selection {
            tests: Vec::new(),
            tags: Vec::new(),
        },
        output_parent: out.to_str().unwrap().to_owned(),
        monitor: None,
        images: Vec::new(),
        real_time: Some(true),
        requested_by: None,
        suite: None,
    };
    let c::StartReply::NotStarted(refused) = client.start(&start) else {
        panic!("a start with a run input digest of zeros started");
    };
    let c::RefusalData::DigestMismatch {
        path: None, actual, ..
    } = refused.reason
    else {
        panic!("{:?}", refused.reason);
    };
    start.input_sha256 = Some(actual);
    let c::StartReply::NotStarted(refused) = client.start(&start) else {
        panic!("the start at real speed of a run that calls a code command started");
    };
    let c::RefusalData::Usage { detail } = &refused.reason else {
        panic!("{:?}", refused.reason);
    };
    assert!(detail.contains("acme.adc_read@1"), "{detail}");
    assert!(!out.exists(), "a run folder was made");
    assert!(
        !hbs_testkit::peer::journal_path(&case.adc).exists(),
        "the command's process started"
    );
    // Without real speed the same start runs.
    start.real_time = None;
    let c::StartReply::Started(started) = client.start(&start) else {
        panic!("the start at virtual speed did not start");
    };
    while client.finished.is_none() {
        client.read();
    }
    let finished = client.finished.take().unwrap();
    assert_eq!(finished.run, started.run);
    assert_eq!((finished.exit_code, finished.complete), (0, true));
    client.child.finish();
}

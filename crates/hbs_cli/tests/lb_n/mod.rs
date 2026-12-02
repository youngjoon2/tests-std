//! Package LB-N (contract change P2-C, ADR 0057; `hbs_cli.md` "P2-C · 로컬 벤치 층"): the bench
//! commands over a bench of two layers in a scratch project. Every device of these benches is
//! without an address, so no port, driver process or device is opened (the install has no
//! driver at all): what is checked is what the commands do before and instead of opening.

use crate::bench_run::Case;
use crate::support;
use hbs_cli::{ProbeCode, SafeCode};
use hbs_machine_store::{fixtures as f, write as m};
use hbs_record::{EventBody, ExitCode, InputKind};
use std::fs;
use std::path::{Path, PathBuf};

/// The test the runs select: one step of the role the bench wires to `fan`.
const START: &str = "uses demo.fan cooler\n\ntest Spin\n  cooler.start\n";

/// The shared layer of schema 2: `fan` has no address there.
const SHARED: &str = "schema = 2\nname = \"example\"\n\n[device.fan]\ndriver = \"demo.fan_ascii\"\n\n[wiring]\ncooler = \"fan\"\n";

/// A local layer that writes `fan`'s clues and no address.
const LOCAL: &str =
    "schema = 1\nbench = \"example\"\n\n[device.fan]\nexpect = { serial = \"EXAMPLE0001\" }\n";

fn write(path: &Path, text: &str) -> PathBuf {
    fs::write(path, text).unwrap();
    path.to_path_buf()
}

/// A bench run whose wired device neither layer gives an address is refused at preflight with
/// the contract's line, exit 2, after the first line naming the local layer; its record names
/// both layers as inputs after the profile and holds the refusal; nothing was locked and no
/// driver was looked for. Catches a run started without the device (a reduced run), another
/// address made up for it, the local layer missing from the record, and the first line written
/// after another.
#[test]
fn a_wired_device_without_an_address_refuses_the_bench_run_at_preflight() {
    let folder = hbs_testkit::scratch_dir("lb-n-run").join("두 층 벤치");
    let case = Case::new(&folder);
    let mut req = case.request(1, START, "no-address");
    req.bench = write(&case.project.join("example.bench.toml"), SHARED);
    let local = write(&case.project.join("example.bench.local.toml"), LOCAL);
    let (_, err) = case.run(&req, ExitCode::Errored);
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(
        lines.first().copied(),
        Some(format!("hbs: 벤치 로컬 층: {}", local.display()).as_str()),
        "{err}"
    );
    assert!(
        lines.contains(&"hbs: [사전 점검] fan: 쓸 수 없음(주소 없음)"),
        "{err}"
    );
    let run = support::run_folder(&req.run.out);
    let record = support::record_lines(&run);
    let events: Vec<hbs_record::Event> = record
        .iter()
        .map(|line| {
            hbs_wire::record::decode_line(line, &hbs_schema::UnitTable::product())
                .unwrap()
                .value
        })
        .collect();
    let EventBody::Header(header) = &events[0].body else {
        panic!("a record starts with its header");
    };
    assert_eq!(header.record, hbs_record::RECORD_VERSION);
    let kinds: Vec<InputKind> = header.inputs.iter().map(|input| input.kind).collect();
    let dut = kinds
        .iter()
        .position(|kind| *kind == InputKind::Dut)
        .unwrap();
    assert_eq!(
        kinds[dut + 1..dut + 3],
        [InputKind::Bench, InputKind::BenchLocal]
    );
    assert_eq!(
        header.inputs[dut + 1].input,
        hbs_files::digest(SHARED.as_bytes())
    );
    assert_eq!(
        header.inputs[dut + 2].input,
        hbs_files::digest(LOCAL.as_bytes())
    );
    let refusals: Vec<(&str, &str)> = events
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Refused(refused) => Some(refused),
            _ => None,
        })
        .flat_map(|refused| {
            assert_eq!(refused.stage, hbs_record::RefusalStage::Preflight);
            refused
                .preflight
                .iter()
                .map(|r| (r.kind.as_str(), r.subject.as_str()))
        })
        .collect();
    assert_eq!(refusals, [("no-address", "fan")], "{record:?}");
    let folded = hbs_run_store::fold_run(&run).unwrap();
    assert_eq!(hbs_record::exit_code(&folded.result), ExitCode::Errored);
    assert!(
        m::MachineStore::open_writer(case.root.clone())
            .unwrap()
            .device_locks()
            .unwrap()
            .is_empty()
    );
    assert!(!case.install.driver_std().exists());
    let _cleanup = fs::remove_dir_all(folder);
}

/// A local layer that cannot be read (a folder of its name) stops the bench run before
/// anything else: its contract line, exit 2, no run folder. Catches a run of the shared layer
/// alone (honesty 7).
#[test]
fn an_unreadable_local_layer_stops_the_bench_run() {
    let folder = hbs_testkit::scratch_dir("lb-n-unreadable").join("두 층 벤치");
    let case = Case::new(&folder);
    let mut req = case.request(1, START, "unreadable");
    req.bench = write(&case.project.join("example.bench.toml"), SHARED);
    let local = case.project.join("example.bench.local.toml");
    fs::create_dir_all(&local).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = hbs_cli::run_bench(
        &req,
        &case.install,
        &case.root,
        "example",
        &mut out,
        &mut err,
    );
    let Err(error) = result else {
        panic!("a bench run over an unreadable local layer");
    };
    assert_eq!(error.exit_code(), ExitCode::Errored);
    let said = hbs_cli::error_message_in(hbs_schema::language::Language::Korean, &error);
    assert!(
        said.starts_with(&format!(
            "hbs: 벤치 로컬 층 {}: 쓸 수 없음(파일을 읽지 못했다: ",
            local.display()
        )),
        "{said}"
    );
    assert!(err.is_empty(), "{}", String::from_utf8_lossy(&err));
    assert!(!req.run.out.exists());
    let _cleanup = fs::remove_dir_all(folder);
}

/// `hbs probe` writes the first line, then for a device without an address the contract's line
/// on its row and no query; the probe is answered, not unanswered (the device cannot be used).
/// Catches a query sent anyway, the device counted as an unanswered probe, and a default
/// address.
#[test]
fn a_probe_says_a_device_without_an_address_and_queries_nothing() {
    let folder = hbs_testkit::scratch_dir("lb-n-probe").join("두 층 벤치");
    let case = Case::new(&folder);
    let bench = write(&case.project.join("example.bench.toml"), SHARED);
    let request = hbs_cli::ProbeRequest {
        bench,
        redacted: false,
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        hbs_cli::probe(&request, &case.install, &case.root, &mut out, &mut err),
        Ok(ProbeCode::Answered),
        "{}",
        String::from_utf8_lossy(&err)
    );
    let err = String::from_utf8(err).unwrap();
    assert_eq!(
        err.lines().take(1).collect::<Vec<_>>(),
        ["hbs: 벤치 로컬 층: 없음"],
        "{err}"
    );
    assert!(
        err.lines()
            .any(|line| line == "hbs: fan 탐침: 쓸 수 없음(주소 없음)"),
        "{err}"
    );
    let out = String::from_utf8(out).unwrap();
    assert!(!out.contains("fan "), "{out}");
    assert!(!case.install.driver_std().exists());
    let _cleanup = fs::remove_dir_all(folder);
}

/// `hbs safe` matches no ledger entry to a device without an address: the device's line, and
/// the bench's energize entry stays unmatched (safety unconfirmed, exit 4), not matched to it
/// or to another device. Catches an entry matched by name or by a default address.
#[test]
fn safe_matches_no_ledger_entry_to_a_device_without_an_address() {
    let folder = hbs_testkit::scratch_dir("lb-n-safe").join("두 층 벤치");
    let case = Case::new(&folder);
    let bench = write(
        &case.project.join("example_bench.bench.toml"),
        "schema = 2\nname = \"example_bench\"\n\n[device.supply]\ndriver = \"example.supply\"\n",
    );
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    store
        .record_intent(
            f::channel(),
            &f::owner(),
            m::IntentKind::Energize,
            Some(f::recovery_plan()),
        )
        .unwrap();
    let request = hbs_cli::SafeRequest { bench };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        hbs_cli::safe(&request, &case.install, &case.root, &mut out, &mut err),
        Ok(SafeCode::Unconfirmed),
        "{}",
        String::from_utf8_lossy(&err)
    );
    let err = String::from_utf8(err).unwrap();
    assert_eq!(err.lines().next(), Some("hbs: 벤치 로컬 층: 없음"), "{err}");
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines.contains(&"supply: 쓸 수 없음(주소 없음)"), "{out}");
    assert!(
        lines.contains(&"supply output 1 · 안전 미확인 · 저장한 주소와 unit에 해당하는 장비 없음"),
        "{out}"
    );
    assert!(!case.install.driver_std().exists());
    let _cleanup = fs::remove_dir_all(folder);
}

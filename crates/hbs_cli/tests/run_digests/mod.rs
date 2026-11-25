//! The digest file of the stage-2 reference runs, `fixtures/s2/digests/runs.txt` (package S2-C3
//! row j3, `hbs_record.md` 16.6): every block is the SHA-256 of its hashed text, a `run <id>`
//! block is the run input digest (`hbs_files.md` 29.3) of exactly the files that run reads, and
//! a `types <profile>` block is the type-set digest (`registry_digest`, the `manifest_sha256` of
//! `initialize`) of the type files a run on that profile gives the simulator. The values were
//! hashed by hand with two tools (`sha256sum`, `Get-FileHash`); here `hbs_files` hashes the
//! texts and the input files again. S2-N16b holds the runs of `hbs run` against these values.

use hbs_catalog::fixtures::{
    TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_RELAY, TEXT_STD_SUPPLY,
};
use hbs_files::{
    InputFile, RunInputFiles, RunInputs, RunTestFiles, collect_run_inputs, digest, registry_digest,
    run_inputs_digest,
};
use hbs_record::fixtures::{
    run_input_digest_demo_fan, run_input_digest_demo_fan_limit, run_input_digest_pair,
    run_input_digest_s1_boot, run_input_digest_s2_flash, run_input_digest_s3_cycle,
    run_input_digest_stream_faults, run_input_digest_suite,
};
use hbs_schema::{Digest, TypeId};

const RUNS: &str = include_str!("../../../../fixtures/s2/digests/runs.txt");
const REGISTRY: &str = include_str!("../../../../fixtures/s2/digests/registry.txt");
const DEMO: &str = include_str!("../../../../fixtures/s2/digests/demo.txt");

// The stage-1 project, read unchanged by the re-issues `a_<id>`.
const PASS: &[u8] = include_bytes!("../../../../fixtures/s1/project/tests/pass.hbt");
const FAIL_CURRENT: &[u8] =
    include_bytes!("../../../../fixtures/s1/project/tests/fail_current.hbt");
const FAIL_TEARDOWN: &[u8] =
    include_bytes!("../../../../fixtures/s1/project/tests/fail_teardown.hbt");
const LIMIT_STATIC: &[u8] =
    include_bytes!("../../../../fixtures/s1/project/tests/limit_static.hbt");
const FOREIGN_SETPOINT: &[u8] =
    include_bytes!("../../../../fixtures/s1/project/tests/foreign_setpoint.hbt");
const NOTHING: &[u8] = include_bytes!("../../../../fixtures/s1/project/tests/nothing.hbt");
const NO_VERDICT: &[u8] = include_bytes!("../../../../fixtures/s1/project/tests/no_verdict.hbt");
const PEER_FAULTS: &[u8] = include_bytes!("../../../../fixtures/s1/project/tests/peer_faults.hbt");
const BOARD_A: &[u8] = include_bytes!("../../../../fixtures/s1/project/duts/board_a.dut.toml");
const BOARD_A_SIM: &[u8] = include_bytes!("../../../../fixtures/s1/project/duts/board_a.sim.toml");
const BOARD_A_FOREIGN: &[u8] =
    include_bytes!("../../../../fixtures/s1/project/duts/board_a_foreign.dut.toml");
const BOARD_A_FOREIGN_SIM: &[u8] =
    include_bytes!("../../../../fixtures/s1/project/duts/board_a_foreign.sim.toml");

// The example project (contract 23) and its scenarios (contracts 22 and 29).
const S1_BOOT: &[u8] = include_bytes!("../../../../fixtures/s2/example/tests/s1_boot.hbt");
const S2_FLASH: &[u8] = include_bytes!("../../../../fixtures/s2/example/tests/s2_flash.hbt");
const S3_CYCLE: &[u8] = include_bytes!("../../../../fixtures/s2/example/tests/s3_cycle.hbt");
const SUITE: &[u8] = include_bytes!("../../../../fixtures/s2/example/tests/suite.hbt");
const STREAM_FAULTS: &[u8] =
    include_bytes!("../../../../fixtures/s2/example/tests/stream_faults.hbt");
const PAIR_A: &[u8] = include_bytes!("../../../../fixtures/s2/example/tests/pair_a.hbt");
const PAIR_B: &[u8] = include_bytes!("../../../../fixtures/s2/example/tests/pair_b.hbt");
const ECU_A: &[u8] = include_bytes!("../../../../fixtures/s2/example/duts/ecu_a.dut.toml");
const ECU_A_SIM: &[u8] = include_bytes!("../../../../fixtures/s2/example/duts/ecu_a.sim.toml");
const ECU_B: &[u8] = include_bytes!("../../../../fixtures/s2/example/duts/ecu_b.dut.toml");

// The demo project (contract 30).
const FAN: &[u8] = include_bytes!("../../../../fixtures/s2/demo/tests/fan.hbt");
const FAN_LIMIT: &[u8] = include_bytes!("../../../../fixtures/s2/demo/tests/fan_limit.hbt");
const RIG_A: &[u8] = include_bytes!("../../../../fixtures/s2/demo/duts/rig_a.dut.toml");
const RIG_A_SIM: &[u8] = include_bytes!("../../../../fixtures/s2/demo/duts/rig_a.sim.toml");

// The type files the simulator gets: the stage-2 std pack, from the fixture of its owner
// (`hbs_catalog`) and not by a path in the product place, so the cutover S2-CX, which moved
// the pack there, changed nothing here (`fixtures/README.md`, addendum 1 of the rules), and the
// demo pack.
const SUPPLY: &[u8] = TEXT_STD_SUPPLY.as_bytes();
const RELAY: &[u8] = TEXT_STD_RELAY.as_bytes();
const DEBUGGER: &[u8] = TEXT_STD_DEBUGGER.as_bytes();
const CONSOLE: &[u8] = TEXT_STD_CONSOLE.as_bytes();
const CAN: &[u8] = TEXT_STD_CAN.as_bytes();
const FAN_TYPE: &[u8] =
    include_bytes!("../../../../fixtures/s2/demo/.hbstudio/packs/demo/types/fan.type.toml");

/// One block of a digest file with hashed texts (`hbs_files.md` 29.4).
struct Block {
    value: String,
    label: String,
    lines: Vec<String>,
}

fn blocks(name: &str, text: &str, version: u8) -> Vec<Block> {
    let Some(body) = text.strip_suffix('\n') else {
        panic!("{name}: no final LF");
    };
    let mut all = body.split('\n');
    let format_line = format!("hbs-digests {version}");
    assert_eq!(
        all.next(),
        Some(format_line.as_str()),
        "{name}: format line"
    );
    let mut out: Vec<Block> = Vec::new();
    for line in all {
        if let Some(hashed) = line.strip_prefix("  ") {
            let Some(last) = out.last_mut() else {
                panic!("{name}: a hashed line before the first block: {line}");
            };
            last.lines.push(hashed.to_owned());
        } else {
            let Some((value, label)) = line.split_once("  ") else {
                panic!("{name}: not a block line: {line}");
            };
            out.push(Block {
                value: value.to_owned(),
                label: label.to_owned(),
                lines: Vec::new(),
            });
        }
    }
    out
}

fn found<'a>(name: &str, all: &'a [Block], label: &str) -> &'a Block {
    match all.iter().find(|block| block.label == label) {
        Some(block) => block,
        None => panic!("{name}: no block `{label}`"),
    }
}

fn value_of(name: &str, all: &[Block], label: &str) -> Digest {
    let block = found(name, all, label);
    match Digest::new(&block.value) {
        Some(value) => value,
        None => panic!("{name}: `{label}`: not a digest: {}", block.value),
    }
}

/// The registry content digest a run reads, as the digest file of its owner gives it.
#[derive(Clone, Copy)]
enum Registry {
    /// `registry.txt`, `registry std`: the std pack alone, no project file (`a_<id>`).
    Std,
    /// `registry.txt`, `registry example`: the example project.
    Example,
    /// `demo.txt`, `registry demo`: the demo project.
    Demo,
}

impl Registry {
    fn digest(self) -> Digest {
        match self {
            Registry::Std => value_of(
                "registry.txt",
                &blocks("registry.txt", REGISTRY, 1),
                "registry std",
            ),
            Registry::Example => value_of(
                "registry.txt",
                &blocks("registry.txt", REGISTRY, 1),
                "registry example",
            ),
            Registry::Demo => value_of("demo.txt", &blocks("demo.txt", DEMO, 1), "registry demo"),
        }
    }
}

/// What one run reads (`hbs_cli.md` 20.8, the `inputs` without the type files): the test files
/// in argument order, the profile chain (one file each here), the model, the listed profiles.
struct Run {
    label: &'static str,
    tests: &'static [&'static [u8]],
    dut: &'static [u8],
    sim: &'static [u8],
    listed: &'static [&'static [u8]],
    registry: Registry,
    /// The value the reference record's fixture cites, where the record has a typed fixture.
    cited: Option<Digest>,
}

fn runs() -> Vec<Run> {
    use Registry::{Demo, Example, Std};
    vec![
        Run {
            label: "run s1_boot",
            tests: &[S1_BOOT],
            dut: ECU_A,
            sim: ECU_A_SIM,
            listed: &[],
            registry: Example,
            cited: Some(run_input_digest_s1_boot()),
        },
        Run {
            label: "run s2_flash",
            tests: &[S2_FLASH],
            dut: ECU_A,
            sim: ECU_A_SIM,
            listed: &[],
            registry: Example,
            cited: Some(run_input_digest_s2_flash()),
        },
        // `duts ecu_a ecu_b`: the listed chain of `ecu_b` is `ecu_b`, then `ecu_a` (leaf first).
        Run {
            label: "run s3_cycle",
            tests: &[S3_CYCLE],
            dut: ECU_A,
            sim: ECU_A_SIM,
            listed: &[ECU_B, ECU_A],
            registry: Example,
            cited: Some(run_input_digest_s3_cycle()),
        },
        Run {
            label: "run suite",
            tests: &[SUITE],
            dut: ECU_A,
            sim: ECU_A_SIM,
            listed: &[ECU_B, ECU_A],
            registry: Example,
            cited: Some(run_input_digest_suite()),
        },
        Run {
            label: "run stream_faults",
            tests: &[STREAM_FAULTS],
            dut: ECU_A,
            sim: ECU_A_SIM,
            listed: &[],
            registry: Example,
            cited: Some(run_input_digest_stream_faults()),
        },
        Run {
            label: "run pair",
            tests: &[PAIR_A, PAIR_B],
            dut: ECU_A,
            sim: ECU_A_SIM,
            listed: &[],
            registry: Example,
            cited: Some(run_input_digest_pair()),
        },
        Run {
            label: "run demo_fan",
            tests: &[FAN],
            dut: RIG_A,
            sim: RIG_A_SIM,
            listed: &[],
            registry: Demo,
            cited: Some(run_input_digest_demo_fan()),
        },
        Run {
            label: "run demo_fan_limit",
            tests: &[FAN_LIMIT],
            dut: RIG_A,
            sim: RIG_A_SIM,
            listed: &[],
            registry: Demo,
            cited: Some(run_input_digest_demo_fan_limit()),
        },
        stage_one("run a_pass", &[PASS], Std),
        stage_one("run a_fail_current", &[FAIL_CURRENT], Std),
        stage_one("run a_fail_teardown", &[FAIL_TEARDOWN], Std),
        stage_one("run a_limit_static", &[LIMIT_STATIC], Std),
        Run {
            label: "run a_foreign_setpoint",
            tests: &[FOREIGN_SETPOINT],
            dut: BOARD_A_FOREIGN,
            sim: BOARD_A_FOREIGN_SIM,
            listed: &[],
            registry: Std,
            cited: None,
        },
        stage_one("run a_nothing", &[NOTHING], Std),
        stage_one("run a_no_verdict", &[NO_VERDICT], Std),
        stage_one("run a_peer_faults", &[PEER_FAULTS], Std),
        // `sim_lost` runs `pass.hbt` (stage 1, plan 1.3).
        stage_one("run a_sim_lost", &[PASS], Std),
    ]
}

/// A re-issued stage-1 run on `board_a`: no record fixture cites its value (the record is the
/// stage-1 one with the stage-2 header, `hbs_wire`'s `tests/reissues/` holds the two).
fn stage_one(label: &'static str, tests: &'static [&'static [u8]], registry: Registry) -> Run {
    Run {
        label,
        tests,
        dut: BOARD_A,
        sim: BOARD_A_SIM,
        listed: &[],
        registry,
        cited: None,
    }
}

/// The type files of one type set: the type id and the file bytes.
type TypeFiles = Vec<(&'static str, &'static [u8])>;

/// The type files a run on a profile gives the simulator: one per type a role of the profile
/// uses (`hbs_cli.md` 20.4, A11).
fn type_sets() -> Vec<(&'static str, TypeFiles)> {
    vec![
        (
            "types ecu_a",
            vec![
                ("supply@1", SUPPLY),
                ("relay@1", RELAY),
                ("debugger@1", DEBUGGER),
                ("console@1", CONSOLE),
                ("can@1", CAN),
            ],
        ),
        (
            "types rig_a",
            vec![("demo.fan@1", FAN_TYPE), ("supply@1", SUPPLY)],
        ),
        ("types board_a", vec![("supply@1", SUPPLY)]),
    ]
}

fn hashed(lines: &[String]) -> Digest {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    digest(text.as_bytes())
}

// Slips: a block whose value is not the SHA-256 of its text (a slip of the hand hashing), a
// label left out, added or out of its order, a format line or block line of another shape.
#[test]
fn every_block_of_runs_txt_is_the_digest_of_its_text() {
    let all = blocks("runs.txt", RUNS, 1);
    let mut labels: Vec<&str> = runs().iter().map(|run| run.label).collect();
    labels.extend(type_sets().iter().map(|(label, _)| *label));
    assert_eq!(
        all.iter()
            .map(|block| block.label.as_str())
            .collect::<Vec<_>>(),
        labels
    );
    for block in &all {
        assert!(!block.lines.is_empty(), "{}", block.label);
        assert_eq!(
            Some(hashed(&block.lines)),
            Digest::new(&block.value),
            "{}",
            block.label
        );
    }
}

// Slips: a run block that names another file than the run reads (another test file, a profile
// of another project, a listed chain left out or not leaf first), the stage-1 type-set digest
// as the registry line, a value another than the reference record's fixture cites.
#[test]
fn every_run_block_hashes_the_files_its_run_reads() {
    let all = blocks("runs.txt", RUNS, 1);
    for run in runs() {
        let tests: Vec<Digest> = run.tests.iter().map(|bytes| digest(bytes)).collect();
        let dut = [digest(run.dut)];
        let sim = digest(run.sim);
        let listed: Vec<Digest> = run.listed.iter().map(|bytes| digest(bytes)).collect();
        let registry = run.registry.digest();
        let mut lines: Vec<String> = tests
            .iter()
            .map(|test| format!("test {}", test.as_str()))
            .collect();
        lines.push(format!("dut {}", dut[0].as_str()));
        lines.push(format!("sim {}", sim.as_str()));
        lines.extend(
            listed
                .iter()
                .map(|profile| format!("listed_dut {}", profile.as_str())),
        );
        lines.push(format!("registry {}", registry.as_str()));
        assert_eq!(
            found("runs.txt", &all, run.label).lines,
            lines,
            "{}",
            run.label
        );
        let computed = run_inputs_digest(&RunInputs {
            tests: &tests,
            dut: &dut,
            sim: Some(&sim),
            imports: &[],
            procedure: None,
            listed: &listed,
            registry: &registry,
        });
        let value = value_of("runs.txt", &all, run.label);
        assert_eq!(value, computed, "{}", run.label);
        if let Some(cited) = run.cited {
            assert_eq!(value, cited, "{}: the record fixture", run.label);
        }
    }
}

fn input_file(bytes: &[u8]) -> InputFile {
    InputFile {
        path: std::path::PathBuf::from("EXAMPLE/읽은 파일"),
        bytes: bytes.to_vec(),
        digest: digest(bytes),
    }
}

// CX-d: catches collection order changes in any of the seventeen frozen reference runs.
#[test]
fn the_common_collector_preserves_all_seventeen_run_blocks() {
    let all = blocks("runs.txt", RUNS, 1);
    let runs = runs();
    assert_eq!(runs.len(), 17);
    for run in runs {
        let tests: Vec<_> = run.tests.iter().map(|bytes| input_file(bytes)).collect();
        let tests: Vec<_> = tests
            .iter()
            .map(|test| RunTestFiles { test, imports: &[] })
            .collect();
        let dut = [input_file(run.dut)];
        let sim = input_file(run.sim);
        let listed: Vec<_> = run.listed.iter().map(|bytes| input_file(bytes)).collect();
        let registry = run.registry.digest();
        let collected = collect_run_inputs(RunInputFiles {
            tests: &tests,
            dut: &dut,
            sim: Some(&sim),
            procedure: None,
            listed: &[&listed],
            registry: &registry,
        });
        assert_eq!(
            run_inputs_digest(&collected.as_inputs()),
            value_of("runs.txt", &all, run.label),
            "{}",
            run.label
        );
    }
}

// A syntactically invalid import or a loader that omits its file must change the recorded inputs.
#[test]
fn the_common_collector_matches_the_hand_hashed_import_run() {
    use crate::support::{
        Simulator, arguments, case_folder, copy_tree, frozen_install as install, run_folder,
        run_hbs, supervised,
    };
    use hbs_record::InputKind;
    use std::fs;

    if supervised("run_digests::the_common_collector_matches_the_hand_hashed_import_run") {
        return;
    }
    const SHARED: &str = include_str!("../../../../fixtures/s3/digests/run-import.txt");
    let all = blocks("run-import.txt", SHARED, 2);
    assert_eq!(all.len(), 1);
    let case = case_folder();
    let hbs = install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    copy_tree(&hbs_files::fixtures::example_project(), &project);
    let test = project.join("tests/shared.hbt");
    let commands = project.join("tests/commands.hbt");
    fs::write(&test, b"import 'commands.hbt'\ntest Shared\n  wait 1 ms\n").unwrap();
    let imported: &[u8] = b"group pause\n  wait 1 ms\n";
    fs::write(&commands, imported).unwrap();

    let out = case.join("out");
    let dut = project.join("duts/ecu_a.dut.toml");
    let ran = run_hbs(&hbs, &arguments(&test, &dut, &out), &case);
    assert_eq!(
        ran.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let header = crate::scenarios::real::header(&run_folder(&out));
    assert_eq!(
        header.input_digest,
        value_of("run-import.txt", &all, "run shared_import")
    );
    let mut lines: Vec<_> = header
        .inputs
        .iter()
        .filter(|input| input.kind != InputKind::Type)
        .map(|input| format!("{} {}", input.kind.as_str(), input.input.as_str()))
        .collect();
    lines.push(format!("registry {}", header.registry.as_str()));
    assert_eq!(lines, all[0].lines);
    let input = header
        .inputs
        .iter()
        .find(|input| input.kind == InputKind::Import)
        .unwrap_or_else(|| panic!("run did not record the import"));
    // Under the project root, the header names the file from it (GEN-R-18).
    assert_eq!(input.path, "tests/commands.hbt");
    assert_eq!(
        hbs_run_store::read_input(&out, &input.input).unwrap(),
        imported
    );
}

// Slips: a type set that names a type file the run does not give the simulator (the stage-1
// `supply.type.toml`, a type of no role of the profile), lines out of byte order.
#[test]
fn every_type_set_block_hashes_the_type_files_of_its_profile() {
    let all = blocks("runs.txt", RUNS, 1);
    for (label, files) in type_sets() {
        let types: Vec<(TypeId, Digest)> = files
            .iter()
            .map(|(id, bytes)| match TypeId::parse(id) {
                Some(parsed) => (parsed, digest(bytes)),
                None => panic!("type id {id}"),
            })
            .collect();
        let mut lines: Vec<String> = files
            .iter()
            .map(|(id, bytes)| format!("type {id} {}", digest(bytes).as_str()))
            .collect();
        lines.sort_unstable();
        assert_eq!(found("runs.txt", &all, label).lines, lines, "{label}");
        assert_eq!(
            value_of("runs.txt", &all, label),
            registry_digest(&types),
            "{label}"
        );
    }
}

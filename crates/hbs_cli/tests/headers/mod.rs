//! The record header `hbs run` writes for every reference run of stage 2, without a simulator
//! (`hbs_cli.md` 20.7, 20.8; plan 7.4: the runs held against `runs.txt`). The install beside
//! `hbs.exe` has the product pack place and no `hbs-sim.exe`, so a run that reaches its launch
//! records the fault `launch_failed` after the header (6.4); a run whose plan or preflight
//! refuses it, or that has no test, writes its header too. The header is written before
//! anything else and does not depend on the simulator, so it is the reference record's first
//! line byte for byte after `mask_header`; the run input digest is the value of the run's block
//! in `fixtures/s2/digests/runs.txt`, and the block's hashed lines are the header's inputs but
//! the type files, then the registry content digest (`hbs_files.md` 29.3); the type files'
//! paths are the pack folders' files the registry was built from (20.8 `type`). The projects
//! are copied into folders whose names hold Hangul and a space (WU-4); the user pack place is a
//! scratch folder that holds nothing (contract change S3-CS: the header has no item of it).
//!
//! The slips these catch: an input left out, given twice where it is in one list, or in
//! another order (the several test files, the chain, the model, the imports, the listed
//! profiles and their chains, the type files of the profile's roles in profile order); a type
//! file of a type no role uses, or the bytes of another file; the type-set digest written as
//! the header's `registry`; a pack that was not selected in `packs`, an item of a user place
//! that was read and holds nothing, a place in another spelling; the pack units left out; the selection not written as
//! given (or written when none was given); an image hash of an image that was not present; and
//! a run input digest of other lines.

mod refusals;

use std::fs;
use std::path::{Path, PathBuf};

use hbs_cli::{HostLimits, InputRef, Install, run};
use hbs_files::fixtures::{demo_project, example_project};
use hbs_record::fixtures::{
    TEXT_RUN_DEMO_FAN, TEXT_RUN_DEMO_FAN_LIMIT, TEXT_RUN_PAIR, TEXT_RUN_S1_BOOT, TEXT_RUN_S2_FLASH,
    TEXT_RUN_S3_CYCLE, TEXT_RUN_STREAM_FAULTS, TEXT_RUN_SUITE,
};
use hbs_record::{EventBody, Header, InputKind};
use hbs_schema::{Name, UnitTable};
use hbs_testkit::scratch_dir;
use hbs_wire::record::{decode_line, mask_header};

use crate::scenarios::{
    RUN_FAIL_CURRENT, RUN_FAIL_TEARDOWN, RUN_FOREIGN_SETPOINT, RUN_LIMIT_STATIC, RUN_NO_VERDICT,
    RUN_NOTHING, RUN_PASS, RUN_PEER_FAULTS, RUN_SIM_LOST,
};
use crate::support::{
    copy_tree, frozen_packs, project, record_lines, request, run_folder, runs_block, text_of,
};

/// The project a reference run reads.
#[derive(Clone, Copy)]
enum Project {
    /// The example project of design 14 (`fixtures/s2/example/`).
    Example,
    /// The demo project of contract 30 (`fixtures/s2/demo/`), whose project place holds the pack
    /// `demo`.
    Demo,
    /// The stage-1 project (`fixtures/s1/project/`), no project file: the re-issues `a_<id>`.
    StageOne,
}

/// One reference run: its id, what it is given, and its reference record.
struct Reference {
    id: &'static str,
    project: Project,
    /// The test files, relative to the project's `tests` folder, in argument order.
    tests: &'static [&'static str],
    /// The profile, relative to the project's `duts` folder.
    dut: &'static str,
    /// The values of `--tag`, in order.
    tags: &'static [&'static str],
    record: &'static str,
}

const REFERENCES: &[Reference] = &[
    Reference {
        id: "s1_boot",
        project: Project::Example,
        tests: &["s1_boot.hbt"],
        dut: "ecu_a.dut.toml",
        tags: &[],
        record: TEXT_RUN_S1_BOOT,
    },
    Reference {
        id: "s2_flash",
        project: Project::Example,
        tests: &["s2_flash.hbt"],
        dut: "ecu_a.dut.toml",
        tags: &[],
        record: TEXT_RUN_S2_FLASH,
    },
    Reference {
        id: "s3_cycle",
        project: Project::Example,
        tests: &["s3_cycle.hbt"],
        dut: "ecu_a.dut.toml",
        tags: &[],
        record: TEXT_RUN_S3_CYCLE,
    },
    Reference {
        id: "suite",
        project: Project::Example,
        tests: &["suite.hbt"],
        dut: "ecu_a.dut.toml",
        tags: &[],
        record: TEXT_RUN_SUITE,
    },
    Reference {
        id: "stream_faults",
        project: Project::Example,
        tests: &["stream_faults.hbt"],
        dut: "ecu_a.dut.toml",
        tags: &[],
        record: TEXT_RUN_STREAM_FAULTS,
    },
    Reference {
        id: "pair",
        project: Project::Example,
        tests: &["pair_a.hbt", "pair_b.hbt"],
        dut: "ecu_a.dut.toml",
        tags: &["pair"],
        record: TEXT_RUN_PAIR,
    },
    Reference {
        id: "demo_fan",
        project: Project::Demo,
        tests: &["fan.hbt"],
        dut: "rig_a.dut.toml",
        tags: &[],
        record: TEXT_RUN_DEMO_FAN,
    },
    Reference {
        id: "demo_fan_limit",
        project: Project::Demo,
        tests: &["fan_limit.hbt"],
        dut: "rig_a.dut.toml",
        tags: &[],
        record: TEXT_RUN_DEMO_FAN_LIMIT,
    },
    Reference {
        id: "a_pass",
        project: Project::StageOne,
        tests: &["pass.hbt"],
        dut: "board_a.dut.toml",
        tags: &[],
        record: RUN_PASS,
    },
    Reference {
        id: "a_fail_current",
        project: Project::StageOne,
        tests: &["fail_current.hbt"],
        dut: "board_a.dut.toml",
        tags: &[],
        record: RUN_FAIL_CURRENT,
    },
    Reference {
        id: "a_fail_teardown",
        project: Project::StageOne,
        tests: &["fail_teardown.hbt"],
        dut: "board_a.dut.toml",
        tags: &[],
        record: RUN_FAIL_TEARDOWN,
    },
    Reference {
        id: "a_limit_static",
        project: Project::StageOne,
        tests: &["limit_static.hbt"],
        dut: "board_a.dut.toml",
        tags: &[],
        record: RUN_LIMIT_STATIC,
    },
    Reference {
        id: "a_foreign_setpoint",
        project: Project::StageOne,
        tests: &["foreign_setpoint.hbt"],
        dut: "board_a_foreign.dut.toml",
        tags: &[],
        record: RUN_FOREIGN_SETPOINT,
    },
    Reference {
        id: "a_nothing",
        project: Project::StageOne,
        tests: &["nothing.hbt"],
        dut: "board_a.dut.toml",
        tags: &[],
        record: RUN_NOTHING,
    },
    Reference {
        id: "a_no_verdict",
        project: Project::StageOne,
        tests: &["no_verdict.hbt"],
        dut: "board_a.dut.toml",
        tags: &[],
        record: RUN_NO_VERDICT,
    },
    Reference {
        id: "a_peer_faults",
        project: Project::StageOne,
        tests: &["peer_faults.hbt"],
        dut: "board_a.dut.toml",
        tags: &[],
        record: RUN_PEER_FAULTS,
    },
    Reference {
        id: "a_sim_lost",
        project: Project::StageOne,
        tests: &["pass.hbt"],
        dut: "board_a.dut.toml",
        tags: &[],
        record: RUN_SIM_LOST,
    },
];

/// One reference run done in a scratch folder: the install, the project, the run folder.
struct Ran {
    install: Install,
    project: PathBuf,
    folder: PathBuf,
    header: Header,
    /// The lines of the error stream.
    err: Vec<String>,
    root: PathBuf,
}

/// Runs `reference` with an install that has the product pack place and no simulator.
fn ran(reference: &Reference) -> Ran {
    ran_with(reference, &|_| {})
}

/// Runs `reference` as [`ran`] does, its project copy changed by `edit` first.
fn ran_with(reference: &Reference, edit: &dyn Fn(&Path)) -> Ran {
    let root = scratch_dir(&format!("cli-headers-{}", reference.id)).join("머리 시험");
    let installed = root.join("설치 폴더");
    frozen_packs(&installed);
    // The user pack place: a scratch folder that is not there (contract change S3-CS), the
    // answer of the references (a PC without user packs).
    let install = Install::beside(&installed.join("hbs.exe"))
        .with_user_packs(root.join("사용자 자리").join("packs"));
    let project_folder = root.join("프로젝트 폴더");
    match reference.project {
        Project::Example => copy_tree(&example_project(), &project_folder),
        Project::Demo => copy_tree(&demo_project(), &project_folder),
        Project::StageOne => {
            project(&project_folder);
        }
    }
    edit(&project_folder);
    let out = root.join("기록 폴더");
    let tests: Vec<PathBuf> = reference
        .tests
        .iter()
        .map(|test| project_folder.join("tests").join(test))
        .collect();
    let mut given = request(
        &tests[0],
        &project_folder.join("duts").join(reference.dut),
        &out,
    );
    given.tests = tests
        .iter()
        .map(|path| InputRef {
            path: path.clone(),
            expected: None,
        })
        .collect();
    given.selection.tags = reference
        .tags
        .iter()
        .map(|tag| Name::new(tag).unwrap())
        .collect();
    let (mut said, mut err) = (Vec::new(), Vec::new());
    let result = run(
        &given,
        &install,
        &HostLimits::PRODUCT,
        "0.0.0",
        &mut said,
        &mut err,
    );
    let err = String::from_utf8(err).unwrap();
    assert!(result.is_ok(), "{}: {result:?}\n{err}", reference.id);
    let folder = run_folder(&out);
    let lines = record_lines(&folder);
    // A header holds no quantity: any unit table reads it.
    let header = match decode_line(&lines[0], &UnitTable::product())
        .unwrap()
        .value
        .body
    {
        EventBody::Header(header) => header,
        other => panic!("{}: the first line is no header: {other:?}", reference.id),
    };
    Ran {
        install,
        project: project_folder,
        folder,
        header,
        err: err.lines().map(str::to_owned).collect(),
        root,
    }
}

#[test]
fn every_reference_run_writes_the_header_of_its_reference_record() {
    for reference in REFERENCES {
        let id = reference.id;
        let ran = ran(reference);
        let written = &record_lines(&ran.folder)[0];
        let expected = reference.record.lines().next().unwrap();
        assert_eq!(
            mask_header(written).unwrap(),
            crate::support::archived_header(expected),
            "{id}: the header"
        );
        // The run input digest is the value `runs.txt` holds for the run, and the lines it
        // hashes are the header's inputs but the type files, then the registry.
        let (value, hashed) = runs_block(&format!("run {id}"));
        assert_eq!(
            ran.header.input_digest.as_str(),
            value,
            "{id}: input_digest"
        );
        let mut lines: Vec<String> = ran
            .header
            .inputs
            .iter()
            .filter(|input| input.kind != InputKind::Type)
            .map(|input| format!("{} {}", input.kind.as_str(), input.input.as_str()))
            .collect();
        lines.push(format!("registry {}", ran.header.registry.as_str()));
        assert_eq!(lines, hashed, "{id}: the lines of the run input digest");
        // Every input is in the run folder's input store, as the simulator would read it.
        let out = ran.folder.parent().unwrap();
        for input in &ran.header.inputs {
            let stored = out.join("inputs").join(input.input.hex());
            assert_eq!(
                hbs_files::digest(&fs::read(&stored).unwrap()),
                input.input,
                "{id}: {}",
                stored.display()
            );
        }
        fs::remove_dir_all(ran.root.parent().unwrap()).unwrap();
    }
}

/// The paths of the type files (20.8 `type`): the file of the pack folder at the place the
/// registry found the pack in, `/` as `\`, in the order the profile's roles first use the
/// types; the other inputs from the project root with `/` (GEN-R-18), and a file outside the
/// project (the product's packs) as given. Slips: a type path of the stage-1 layout or of
/// another place, the types in plan order, a path under the project kept as the caller wrote it,
/// a path outside it cut.
#[test]
fn the_type_files_are_the_files_of_the_pack_folders_the_registry_was_built_from() {
    let pair = REFERENCES
        .iter()
        .find(|reference| reference.id == "pair")
        .unwrap();
    let ran_pair = ran(pair);
    let std = ran_pair.install.packs().join("std").join("types");
    let paths: Vec<(InputKind, String)> = ran_pair
        .header
        .inputs
        .iter()
        .map(|input| (input.kind, input.path.clone()))
        .collect();
    let std_file = |name: &str| {
        (
            InputKind::Type,
            text_of(&std.join(format!("{name}.type.toml"))),
        )
    };
    assert_eq!(
        paths,
        [
            (InputKind::Test, "tests/pair_a.hbt".to_owned()),
            (InputKind::Test, "tests/pair_b.hbt".to_owned()),
            (InputKind::Dut, "duts/ecu_a.dut.toml".to_owned()),
            (InputKind::Sim, "duts/ecu_a.sim.toml".to_owned()),
            // `ecu_a`'s roles, in profile order: main, ign, probe, uart, bus.
            std_file("supply"),
            std_file("relay"),
            std_file("debugger"),
            std_file("console"),
            std_file("can"),
        ]
    );
    fs::remove_dir_all(ran_pair.root.parent().unwrap()).unwrap();

    // The demo project: the pack `demo` of the project place first (`rig_a` names `cooler`
    // before `main`), then the std pack of the product place.
    let demo = REFERENCES
        .iter()
        .find(|reference| reference.id == "demo_fan")
        .unwrap();
    let ran_demo = ran(demo);
    let types: Vec<String> = ran_demo
        .header
        .inputs
        .iter()
        .filter(|input| input.kind == InputKind::Type)
        .map(|input| input.path.clone())
        .collect();
    assert_eq!(
        types,
        [
            ".hbstudio/packs/demo/types/fan.type.toml".to_owned(),
            text_of(
                &ran_demo
                    .install
                    .packs()
                    .join("std")
                    .join("types")
                    .join("supply.type.toml")
            ),
        ]
    );
    // The project pack's type file, named from the project root (GEN-R-18).
    assert!(ran_demo.project.join(&types[0]).is_file());
    fs::remove_dir_all(ran_demo.root.parent().unwrap()).unwrap();
}

/// FX-CLI5 (FR judgment 96 on the FX-GEN2 request 1, acceptance 1): every input of the header
/// says what its path is (`path_kind`, record version 3), read back through the codec from the
/// record the run wrote. A run whose inputs are inside and outside the project root holds both
/// kinds: in the example project the test files, the profile and its model are under the root
/// and written from it, the std type files of the product place are outside it and written as
/// received; in the demo project the type file of the project place is under the root and from
/// it, the product's std one as received. A stage-1 run has no project: every path is as
/// received, also those that read as written from a root. Catches: a kind left off an input,
/// a path from the root called received or the other way round, the kinds out of step with the
/// inputs, and a run without a project given a root.
#[test]
fn every_input_says_whether_its_path_is_from_the_root_or_as_received() {
    use hbs_record::PathKind::{AsReceived, FromRoot};
    let kinds = |ran: &Ran| -> Vec<(InputKind, Option<hbs_record::PathKind>)> {
        assert_eq!(ran.header.path_kinds.len(), ran.header.inputs.len());
        ran.header
            .inputs
            .iter()
            .enumerate()
            .map(|(index, input)| (input.kind, ran.header.path_kind(index)))
            .collect()
    };
    let find = |id: &str| {
        REFERENCES
            .iter()
            .find(|reference| reference.id == id)
            .unwrap()
    };

    let pair = ran(find("pair"));
    let from_root = Some(FromRoot);
    let received = Some(AsReceived);
    assert_eq!(
        kinds(&pair),
        [
            (InputKind::Test, from_root),
            (InputKind::Test, from_root),
            (InputKind::Dut, from_root),
            (InputKind::Sim, from_root),
            (InputKind::Type, received),
            (InputKind::Type, received),
            (InputKind::Type, received),
            (InputKind::Type, received),
            (InputKind::Type, received),
        ]
    );
    fs::remove_dir_all(pair.root.parent().unwrap()).unwrap();

    let demo = ran(find("demo_fan"));
    let types: Vec<_> = kinds(&demo)
        .into_iter()
        .filter(|(kind, _)| *kind == InputKind::Type)
        .collect();
    assert_eq!(
        types,
        [(InputKind::Type, from_root), (InputKind::Type, received)]
    );
    fs::remove_dir_all(demo.root.parent().unwrap()).unwrap();

    let stage_one = ran(find("a_pass"));
    let all = kinds(&stage_one);
    assert!(!all.is_empty());
    assert!(all.iter().all(|(_, kind)| *kind == received), "{all:?}");
    fs::remove_dir_all(stage_one.root.parent().unwrap()).unwrap();
}

/// A pack the registry did not select (a project pack whose `[pack]` pin it does not fit) was
/// not used: it is in no entry of the header's `packs` and not in the registry content digest
/// (`hbs_cli.md` 20.8, 20.15 item 13), so the header of `s2_flash` stays its reference's byte
/// for byte, and the registry's line says why. Slips: every pack of the registry in `packs`, the
/// content digest of every pack, the problem unsaid.
#[test]
fn a_pack_the_registry_did_not_select_is_in_no_entry_of_the_header() {
    let flash = REFERENCES
        .iter()
        .find(|reference| reference.id == "s2_flash")
        .unwrap();
    let ran = ran_with(flash, &|project| {
        let gamma = project.join(".hbstudio").join("packs").join("gamma");
        fs::create_dir_all(&gamma).unwrap();
        fs::write(
            gamma.join("pack.toml"),
            "id = \"gamma\"
version = \"1.0.0\"
host_api = \"^1\"
license = \"MIT\"
files = [\"pack.toml\"]
",
        )
        .unwrap();
        let file = project.join("hbstudio.toml");
        let text = fs::read_to_string(&file).unwrap();
        let pin = "\"acme.relay8\" = \"=0.1.0\"
";
        assert_eq!(text.matches(pin).count(), 1);
        fs::write(
            &file,
            text.replace(
                pin,
                &format!(
                    "{pin}gamma = \"=9.0.0\"
"
                ),
            ),
        )
        .unwrap();
    });
    let written = &record_lines(&ran.folder)[0];
    assert_eq!(
        mask_header(written).unwrap(),
        crate::support::archived_header(flash.record.lines().next().unwrap())
    );
    assert!(
        ran.err
            .contains(&"hbs: 팩 gamma: 고정 =9.0.0에 맞는 팩이 없다".to_owned()),
        "{:?}",
        ran.err
    );
    fs::remove_dir_all(ran.root.parent().unwrap()).unwrap();
}

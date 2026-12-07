//! Package CALC-N2 (ADR 0059 3; `hbs_cli.md`, "P2-C · 계산 코드 명령"; `conformance.md`, "손
//! 계산 벡터"): the product pack calc, the repository's `packs/calc/` with the real
//! `hbs-cmd-calc.exe` at its `bin/` (`support::calc_pack`), in the product place of an install.
//! `hbs pack test` passes its formal and hand vectors (acceptance 1), the calc test runs on it to
//! the hand record (acceptance 3), a hand case the program does not answer fails with the reason,
//! and a product calc whose declarations changed is not run. The pack tests call the library
//! `hbs.exe pack test` calls, with a scratch PC store: the real executable would write the store
//! of this PC.
//!
//! Each case names the old answer it catches.

use std::fs;
use std::path::Path;

use hbs_catalog::PackPlace;
use hbs_cli::{HostLimits, Install, PackTestCode, PackTestRequest, pack_test};
use hbs_machine_store::read::{StoreRoot, TrustEntry, TrustRecord};
use hbs_record::ExitCode;

use crate::calc::{TEST, assert_calc_record};
use crate::support::{self, Simulator, case_folder, supervised, supervised_alone};

const VECTORS: &str = include_str!("../../../../fixtures/s11/calc/calc.vectors.toml");

/// The twelve commands in the order of the manifest, by hand (`hbs_catalog.md`, the table).
const COMMANDS: [&str; 12] = [
    "calc.diff@1",
    "calc.sum@1",
    "calc.abs_diff@1",
    "calc.scale@1",
    "calc.ratio@1",
    "calc.power@1",
    "calc.resistance@1",
    "calc.from_count@1",
    "calc.bits@1",
    "calc.matches@1",
    "calc.capture_number@1",
    "calc.capture_int@1",
];

/// The commands of the hand vectors in the file's order, read from their `command = "…"` lines,
/// not through the reader under test.
fn vector_commands() -> Vec<&'static str> {
    VECTORS
        .lines()
        .filter_map(|line| line.strip_prefix("command = \"")?.strip_suffix('"'))
        .collect()
}

/// The pack digest of a calc pack folder: its three listed files.
fn digest_of(pack: &Path) -> hbs_schema::Digest {
    let file = |relative: &str| {
        (
            relative.to_owned(),
            hbs_files::digest(&fs::read(pack.join(relative)).unwrap()),
        )
    };
    hbs_files::pack_digest(&[
        file("pack.toml"),
        file("bin/hbs-cmd-calc.exe"),
        file("vectors/calc.vectors.toml"),
    ])
}

/// `hbs pack test <folder>` through the library with the PC store `store`: the code, the output
/// lines and the error stream.
fn pack_test_of(
    folder: &Path,
    install: &Install,
    store: &StoreRoot,
) -> (Result<PackTestCode, String>, Vec<String>, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = pack_test(
        &PackTestRequest {
            folder: folder.to_path_buf(),
        },
        install,
        store,
        &mut out,
        &mut err,
    )
    .map_err(|error| format!("{error:?}"));
    let out = String::from_utf8(out).unwrap();
    let lines = support::lf_lines(&out)
        .into_iter()
        .map(str::to_owned)
        .collect();
    (code, lines, String::from_utf8(err).unwrap())
}

/// Acceptance 1: `hbs pack test` of the product calc pack runs without a permission record (a
/// verified product pack runs as the run host starts it) and passes: the formal vector of each
/// of the twelve commands (with the arguments of its first hand case that expects a value, the
/// pack's stated input: a `quantity` or text parameter has no other) and then the 31 hand
/// computation vectors, one line each, in the file's order, on one connection. Catches: a
/// product pack refused for want of a permission record (before), a formal vector that cannot
/// choose a `quantity` argument, a hand vector skipped, a case line out of order.
#[test]
fn the_product_calc_pack_passes_its_formal_and_hand_vectors() {
    if supervised_alone("ahead::calc::the_product_calc_pack_passes_its_formal_and_hand_vectors") {
        return;
    }
    let root = case_folder();
    let layout = root.join("install");
    support::product_packs(&layout);
    let pack = support::calc_pack(&layout.join("packs"));
    let install = Install::beside(&layout.join("hbs.exe"));
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let (code, lines, err) = pack_test_of(&pack, &install, &store);
    assert_eq!(code, Ok(PackTestCode::Passed), "{lines:#?}\n{err}");
    let digest = digest_of(&pack);
    let mut expected: Vec<String> = COMMANDS
        .iter()
        .map(|command| {
            format!(
                "{command} {} passed · 메모리 적합성 · 장비 호출 모의 응답 0건 · 응답 유실 벡터 해당 없음",
                digest.as_str()
            )
        })
        .collect();
    let commands = vector_commands();
    assert_eq!(commands.len(), 31);
    expected.extend(
        commands
            .iter()
            .enumerate()
            .map(|(index, command)| format!("{command} 사례 {} 통과", index + 1)),
    );
    assert_eq!(lines, expected, "{err}");
    assert_eq!(err, "");
}

/// A hand case the program does not answer fails with its reason and the others pass: the
/// expected value `101` where the program answers `100` (the spelling, its unit), and the word
/// `overflow` where it answers `division_by_zero`. The pack is a copy in a project place with
/// those two cases changed, permitted by its digest. Exit 1. Catches: a check that compares
/// nothing (every case passes), a failure taken for any failure, one failed case failing the
/// rest, exit 0 with a failed case.
#[test]
fn a_hand_case_the_program_does_not_answer_fails_with_the_reason() {
    if supervised_alone(
        "ahead::calc::a_hand_case_the_program_does_not_answer_fails_with_the_reason",
    ) {
        return;
    }
    let root = case_folder();
    let layout = root.join("install");
    support::product_packs(&layout);
    let install = Install::beside(&layout.join("hbs.exe"));
    let project = root.join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(
        project.join("hbstudio.toml"),
        "schema = 1\n\n[pack]\ncalc = \"=1.0.0\"\n",
    )
    .unwrap();
    let pack = support::calc_pack(&project.join(".hbstudio").join("packs"));
    let changed = VECTORS
        .replacen(
            "outputs = { value = { value = \"100\", unit = \"mV\" } }",
            "outputs = { value = { value = \"101\", unit = \"mV\" } }",
            1,
        )
        .replacen(
            "args = { a = { value = \"1\", unit = \"V\" }, b = { value = \"0\", unit = \"V\" } }\nfailed = \"division_by_zero\"",
            "args = { a = { value = \"1\", unit = \"V\" }, b = { value = \"0\", unit = \"V\" } }\nfailed = \"overflow\"",
            1,
        );
    assert_ne!(changed, VECTORS);
    fs::write(pack.join("vectors").join("calc.vectors.toml"), &changed).unwrap();
    let store = StoreRoot::new(root.join("machine")).unwrap();
    hbs_machine_store::fixtures::write_trust(
        &store,
        &TrustRecord {
            entries: vec![TrustEntry {
                pack: hbs_schema::fixtures::type_name("calc"),
                version: hbs_bench::Version {
                    major: 1,
                    minor: 0,
                    patch: 0,
                },
                place: PackPlace::Project,
                digest: digest_of(&pack),
                interpreter: None,
                development_folder: None,
                listed_files: None,
            }],
        },
    )
    .unwrap();
    let (code, lines, err) = pack_test_of(&pack, &install, &store);
    assert_eq!(code, Ok(PackTestCode::Failed), "{lines:#?}\n{err}");
    let hand: Vec<&String> = lines
        .iter()
        .filter(|line| line.contains(" 사례 "))
        .collect();
    assert_eq!(hand.len(), 31, "{lines:#?}");
    assert_eq!(
        hand[0],
        "calc.diff@1 사례 1 실패 · 출력 value: 기대 \"101\" mV, 명령의 답: \"100\" mV"
    );
    assert_eq!(
        hand[10],
        "calc.ratio@1 사례 11 실패 · 기대: failed · overflow, 명령의 답: failed · division_by_zero"
    );
    let passed = hand.iter().filter(|line| line.ends_with(" 통과")).count();
    assert_eq!(passed, 29, "{lines:#?}");
}

/// A product calc pack whose declarations changed is no product of this build: its pack test is
/// refused before anything starts, with the state the check gave it. Catches: a product pack
/// run because of its place (a changed program would run without permission), the check of the
/// declarations skipped for a pack with a program.
#[test]
fn a_product_calc_pack_whose_declarations_changed_is_not_run() {
    // Not alone: refused before any program starts, so none of the product's deadlines bears on
    // the verdict (`support::supervised_alone`).
    if supervised("ahead::calc::a_product_calc_pack_whose_declarations_changed_is_not_run") {
        return;
    }
    let root = case_folder();
    let layout = root.join("install");
    support::product_packs(&layout);
    let pack = support::calc_pack(&layout.join("packs"));
    fs::write(
        pack.join("vectors").join("calc.vectors.toml"),
        format!("{VECTORS}\n"),
    )
    .unwrap();
    let install = Install::beside(&layout.join("hbs.exe"));
    let store = StoreRoot::new(root.join("machine")).unwrap();
    let (code, lines, err) = pack_test_of(&pack, &install, &store);
    assert!(code.is_err(), "{code:?} {lines:#?}");
    assert!(lines.is_empty(), "{lines:#?}");
    assert!(
        err.contains("제품 자리의 팩은 확인된 제품 팩으로만 실행한다 · product_unverified"),
        "{err}"
    );
}

/// Acceptance 3: the calc test runs with the product calc pack and the real `hbs-cmd-calc.exe`
/// (no permission record: a verified product pack) and the record is the hand record: the
/// header names calc `product` with the pack digest of its files and the std of the archived
/// product place, and every other line is the hand line byte for byte (the computed `0.1 V`
/// from the measured `$v`, its `let` and its verdict). Exit 0. Catches: a product calc that
/// needs a permission record, a computed value spelled otherwise than the record (`0.10`), a
/// device time on a computed value.
#[test]
fn the_calc_test_runs_on_the_product_pack_to_the_hand_record() {
    if supervised("ahead::calc::the_calc_test_runs_on_the_product_pack_to_the_hand_record") {
        return;
    }
    let folder = case_folder();
    let exe = support::frozen_install(&folder.join("install"), Simulator::Real);
    let pack = support::calc_pack(&folder.join("install").join("packs"));
    let project = folder.join("project");
    support::copy_tree(&support::in_repository("fixtures/s1/project"), &project);
    fs::write(project.join("tests").join("calc.hbt"), TEST).unwrap();
    let install = Install::beside(&exe)
        .with_user_packs(folder.join("user packs"))
        .with_machine_root(StoreRoot::new(folder.join("machine")).unwrap());
    let request = support::request(
        &project.join("tests").join("calc.hbt"),
        &project.join("duts").join("board_a.dut.toml"),
        &folder.join("runs"),
    );
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = hbs_cli::run(
        &request,
        &install,
        &HostLimits::PRODUCT,
        "example",
        &mut out,
        &mut err,
    );
    let err = String::from_utf8(err).unwrap();
    let Ok(code) = code else {
        panic!("{code:?}: {err}");
    };
    assert_eq!(code, ExitCode::Clean, "{err}");
    let run = support::run_folder(&request.out);
    assert_calc_record(&run, digest_of(&pack).hex(), "product");
}

//! CX-d: path construction and input collection, with hand-stated order and hash values.

use std::path::{Path, PathBuf};

use hbs_files::{
    InputFile, RunInputFiles, RunInputs, RunTestFiles, collect_run_inputs, engine_path,
    run_folder_place,
};
use hbs_schema::fixtures::digest as fake;

use crate::support::{remove, scratch};

fn file(letter: char) -> InputFile {
    InputFile {
        path: PathBuf::from("EXAMPLE/입력 파일"),
        bytes: b"bytes deliberately not rehashed".to_vec(),
        digest: fake(letter),
    }
}

#[test]
fn engine_and_run_places_are_only_formed_and_the_project_choice_is_shared() {
    assert_eq!(
        engine_path(Path::new(r"C:\EXAMPLE\설치 폴더\hbstudio.exe")),
        PathBuf::from(r"C:\EXAMPLE\설치 폴더\hbs.exe")
    );
    let (root, folder) = scratch("files-run-places");
    let install = folder.join("없는 설치");
    let opened = folder.join("연 폴더");
    let project = folder.join("프로젝트 폴더");
    let executable = install.join("hbstudio.exe");
    assert_eq!(engine_path(&executable), install.join("hbs.exe"));
    assert_eq!(
        engine_path(&project.join("example.exe")),
        project.join("hbs.exe")
    );
    assert_eq!(
        run_folder_place(&opened, Some(&project)),
        project.join(".hbstudio").join("runs")
    );
    assert_eq!(
        run_folder_place(&opened, None),
        opened.join(".hbstudio").join("runs")
    );
    assert!(!install.exists());
    assert!(!opened.exists());
    assert!(!project.exists());
    remove(&root);
}

#[test]
fn input_collection_keeps_request_closure_and_chain_order_and_all_repetitions() {
    let first = file('b');
    let second = file('a');
    let imports_first = [file('d'), file('c')];
    let imports_second = [file('d')];
    let dut = [file('f'), file('e')];
    let sim = file('0');
    let procedures = [file('1'), file('9')];
    let listed_first = [file('3'), file('2')];
    let listed_second = [file('4'), file('2')];
    let registry = fake('5');
    let tests = [
        RunTestFiles {
            test: &first,
            imports: &imports_first,
        },
        RunTestFiles {
            test: &second,
            imports: &imports_second,
        },
    ];
    let collected = collect_run_inputs(RunInputFiles {
        tests: &tests,
        dut: &dut,
        sim: Some(&sim),
        procedure: &procedures[..],
        listed: &[&listed_first, &listed_second],
        registry: &registry,
    });
    assert_eq!(
        collected.as_inputs(),
        RunInputs {
            tests: &[fake('b'), fake('a')],
            dut: &[fake('f'), fake('e')],
            sim: Some(&fake('0')),
            imports: &[fake('d'), fake('c'), fake('d')],
            procedure: Some(&[fake('1'), fake('9')]),
            listed: &[fake('3'), fake('2'), fake('4'), fake('2')],
            registry: &fake('5'),
        }
    );
    let empty = collect_run_inputs(RunInputFiles {
        tests: &[],
        dut: &[],
        sim: None,
        procedure: &[],
        listed: &[],
        registry: &registry,
    });
    assert_eq!(
        empty.as_inputs(),
        RunInputs {
            tests: &[],
            dut: &[],
            sim: None,
            imports: &[],
            procedure: None,
            listed: &[],
            registry: &fake('5'),
        }
    );
}

#[cfg(feature = "fixtures")]
#[test]
fn the_shared_import_reference_is_well_formed_and_hashes_its_hand_written_text() {
    let text = include_str!("../../../../fixtures/s3/digests/run-import.txt");
    assert!(text.ends_with('\n'));
    assert!(!text.contains('\r'));
    let blocks = crate::support::digest_blocks_version(text, 2);
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].label, "run shared_import");
    let kinds: Vec<_> = blocks[0]
        .text
        .lines()
        .map(|line| line.split_once(' ').expect("an input kind and digest").0)
        .collect();
    assert_eq!(kinds, ["test", "dut", "sim", "import", "registry"]);
    assert_eq!(
        hbs_files::digest(blocks[0].text.as_bytes()),
        blocks[0].digest
    );
}

/// FX-CLEAN (FR judgment 96 on the FX-CLI5 request 3): the procedure files of a run's profile
/// are a list of read files (`RunInputFiles::procedure: &[InputFile]`), with no name of their
/// own: the alias `ProcedureFiles` FX-CLI5 left for `lib.rs` to export again is gone from the
/// crate's source. Catches the alias and its export kept after the type it named was removed.
#[test]
fn the_procedure_files_have_no_name_of_their_own() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for name in ["lib.rs", "run_inputs.rs"] {
        let path = src.join(name);
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(!text.contains("ProcedureFiles"), "{}", path.display());
    }
}

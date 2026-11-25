//! A document whose path is not Unicode (`hbs_workspace.md` 27.42 item 2; package S2-RF-G,
//! the stage-wide review's honesty-2): its imports cannot be read, so the layers that would bind
//! it with them do not run and say why, and no finding is made up for a file that is there. The
//! same files under a Unicode folder bind as usual, and a document without an `import` line
//! binds whatever its path.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use gpui::TestAppContext;
use hbs_workspace::{CheckLayer, LayerReason, LayerState, ProcedureProblem, ProfileProblem};

use super::{bytes_of, open, published, text_of};
use crate::support::{Scratch, Services, product_place};

/// The two files of the example project (design 14) this test copies: `tests/boot.hbt`
/// imports `../commands/power.hbt` and calls the group `power_up` of that file.
const PAIR: [(&str, &str); 2] = [("tests", "boot.hbt"), ("commands", "power.hbt")];

/// Copies the two files of [`PAIR`] from the example project into `folder`, made here; answers
/// their two paths, the test first.
fn write_pair(folder: &Path) -> (PathBuf, PathBuf) {
    let example = hbs_files::fixtures::example_project();
    let mut written = Vec::new();
    for (inner, name) in PAIR {
        let place = folder.join(inner);
        if let Err(error) = std::fs::create_dir_all(&place) {
            panic!("creating a folder failed: {error}");
        }
        let path = place.join(name);
        if let Err(error) = std::fs::write(&path, bytes_of(&example.join(inner).join(name))) {
            panic!("writing a test file failed: {error}");
        }
        written.push(path);
    }
    (written.remove(0), written.remove(0))
}

/// The kinds of the findings of `layer`.
fn kinds(analysis: &hbs_workspace::DocumentAnalysis, layer: CheckLayer) -> Vec<&'static str> {
    analysis
        .findings
        .iter()
        .filter(|finding| finding.layer == layer)
        .map(|finding| finding.diagnostic.kind.0)
        .collect()
}

/// Catches a layer that binds such a document without its imports (a made-up `import-missing`
/// on a line whose file is there, the layer said to have run),
/// a reason other than the path's, and a rule that stops every document of such a folder
/// (one without an `import` line binds).
#[gpui::test]
fn a_document_whose_path_is_not_unicode_does_not_bind_without_its_imports(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-not-unicode");
    let packs = product_place(&scratch);
    // A folder whose name holds an unpaired surrogate: the files beside it are named by text.
    let odd = scratch
        .root()
        .join(OsString::from_wide(&[u16::from(b'a'), 0xD800]));
    let (odd_boot, odd_power) = write_pair(&odd);
    assert!(odd_boot.to_str().is_none(), "the path is not Unicode");
    let (boot, _) = write_pair(&scratch.root().join("유니코드"));
    let services = Services::new(&packs, cx);
    cx.run_until_parked();

    // The same files under a Unicode folder: the import is read and binds.
    let id = open(&services, &boot, cx);
    let analysis = published(&services, id, cx);
    assert_eq!(
        analysis.layers[CheckLayer::Registry.index()],
        LayerState::Done
    );
    let found = kinds(&analysis, CheckLayer::Registry);
    assert!(!found.contains(&"import-missing"), "{found:?}");
    assert!(!analysis.inputs.is_empty(), "the imported file was read");

    // Under the folder that is not Unicode: neither layer runs, for the path's reason.
    let id = open(&services, &odd_boot, cx);
    let analysis = published(&services, id, cx);
    let not_read = LayerState::Unavailable(LayerReason::PathNotUnicode);
    assert_eq!(
        analysis.layers,
        [LayerState::Done, not_read.clone(), not_read]
    );
    assert_eq!(kinds(&analysis, CheckLayer::Registry), Vec::<&str>::new());
    assert_eq!(kinds(&analysis, CheckLayer::Bench), Vec::<&str>::new());
    assert_eq!(
        kinds(&analysis, CheckLayer::Text),
        hbs_script::parse(&text_of(&services, id, cx))
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.kind.0)
            .collect::<Vec<_>>(),
        "the text layer is the parse's"
    );
    assert!(analysis.inputs.is_empty(), "nothing was read beside it");
    assert!(analysis.plan.is_none());

    // A document of that folder without an `import` line reads nothing beside it and binds.
    let id = open(&services, &odd_power, cx);
    let analysis = published(&services, id, cx);
    assert_eq!(
        analysis.layers[CheckLayer::Registry.index()],
        LayerState::Done
    );
    scratch.finish();
}

/// A procedure file is read with the closure of its imports (judgment D-22, package FX-GEN-W):
/// one whose path is not Unicode and that has an `import` line cannot be read so, and the
/// profile is not used without it, for that reason with the file's path (as a document's,
/// 27.42 item 2); the same file without an `import` line is used. Catches: a procedure file
/// bound without its imports (a made-up `import-missing`), the profile used without the file.
#[gpui::test]
fn a_procedure_file_whose_path_is_not_unicode_and_that_imports_is_its_own_reason(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("derived-procedures-not-unicode");
    let packs = product_place(&scratch);
    let odd = scratch
        .root()
        .join(OsString::from_wide(&[u16::from(b'p'), 0xD800]));
    if let Err(error) = std::fs::create_dir_all(&odd) {
        panic!("creating a folder failed: {error}");
    }
    let example = hbs_files::fixtures::example_project();
    let Ok(ecu_a) = String::from_utf8(bytes_of(&example.join("duts").join("ecu_a.dut.toml")))
    else {
        panic!("ecu_a is UTF-8");
    };
    let named = ecu_a.replacen(
        "sim = \"ecu_a.sim.toml\"\n",
        "sim = \"ecu_a.sim.toml\"\nprocedures = \"proc.hbt\"\n",
        1,
    );
    assert_ne!(named, ecu_a);
    let profile = odd.join("ecu_a.dut.toml");
    let procedures = odd.join("proc.hbt");
    let write = |path: &Path, bytes: &[u8]| {
        if let Err(error) = std::fs::write(path, bytes) {
            panic!("writing {} failed: {error}", path.display());
        }
    };
    write(&profile, named.as_bytes());
    write(&odd.join("family.hbt"), b"group settle\n  wait 1 ms\n");
    write(
        &procedures,
        b"import 'family.hbt'\n\ngroup reset_board\n  wait 1 s\n",
    );
    let test = scratch.write(
        &["시험", "reset.hbt"],
        b"uses supply main\ntest Reset\n  call dut.reset_board\n",
    );
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    super::set_profile(&services, Some(&profile), cx);
    let id = open(&services, &test, cx);
    let analysis = published(&services, id, cx);
    let LayerState::Unavailable(LayerReason::DutProfileNotLoaded(ProfileProblem::Procedures(
        ProcedureProblem::NotUnicode { path },
    ))) = &analysis.layers[CheckLayer::Bench.index()]
    else {
        panic!("not loaded for the path: {:?}", analysis.layers);
    };
    assert_eq!(**path, *procedures);
    assert!(analysis.plan.is_none());
    // The cause names the file and why, in both languages.
    let reason = &analysis.layers[CheckLayer::Bench.index()];
    let LayerState::Unavailable(reason) = reason else {
        panic!("the bench layer ran");
    };
    let shown = procedures.display();
    assert_eq!(
        hbs_workspace::layer_reason_with_cause_in(reason, hbs_workspace::Language::English),
        format!(
            "Could not read the DUT procedure file · {shown}: Could not read imported file: path is not Unicode"
        )
    );
    assert_eq!(
        hbs_workspace::layer_reason_with_cause_in(reason, hbs_workspace::Language::Korean),
        format!(
            "DUT 절차 파일을 읽지 못함 · {shown}: 들여올 파일을 읽지 못함: 경로가 유니코드가 아님"
        )
    );
    // Without its `import` line the file reads nothing beside it and the profile is used. The
    // file changed on disk: a new scan is a new input generation.
    write(&procedures, b"group reset_board\n  wait 1 s\n");
    super::open_folder(&services, scratch.root(), cx);
    let analysis = published(&services, id, cx);
    assert_eq!(
        analysis.layers[CheckLayer::Bench.index()],
        LayerState::Done,
        "{:?}",
        analysis.layers
    );
    scratch.finish();
}

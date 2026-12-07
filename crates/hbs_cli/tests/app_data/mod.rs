//! Package TEST-STORE: the real `hbs.exe` these tests start keeps its PC store and its user packs
//! in the worker's own user folder under `target\testkit\` (`hbs_testkit::user_folder`), never in
//! the app data of the person at this PC. The executable is the product's and computes its places
//! as it always does; what differs is what Windows answers it.
//!
//! The engine's half (`hbs engine` through `hbs_rpc`) is in `fx_cli2::bench_session`.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use crate::support::{self, Simulator, case_folder, in_repository, run_hbs, supervised};

/// One hand-written permit.
const PERMITS: &str = r#"{"store_revision":1,"grants":[
{"permit_name":"example_kept_permit","safety_fingerprint":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","bench_name":"example_bench","profile_name":"example_profile","identity_snapshot":[{"device_name":"supply","identity_check":{"identity_variant":"matched"},"identity_report":{"identity_variant":"fields","pairs":[["serial","EXAMPLE0001"]]}}],"test_bundle_digest":null,"expires_utc_seconds":0,"allow_without_watchdog":false}
]}"#;

/// Puts one permit into the PC store of the `hbs.exe` this worker starts: its id.
pub(crate) fn hold_permit() -> &'static str {
    let station = support::app_folders().local.join("station");
    fs::create_dir_all(&station).unwrap();
    fs::write(station.join("permits.json"), PERMITS).unwrap();
    "example_kept_permit"
}

/// The PC store and the user pack place of the real `hbs.exe` are under this worktree's `target`:
/// `hbs permit list` lists the permit a test put into that store, and `hbs pack list` the pack it
/// put into that pack place. Catches an `hbs.exe` a test starts that uses the app data of the
/// person at this PC (the supervisor's user folder taken away: nothing is started then), and one
/// that takes its store or its packs from anywhere but the folders of `hbs_files::app_places`.
#[test]
fn the_real_hbs_has_its_store_and_its_packs_under_target() {
    if supervised("app_data::the_real_hbs_has_its_store_and_its_packs_under_target") {
        return;
    }
    let case = case_folder();
    let folders = support::app_folders();
    let target = fs::canonicalize(in_repository("target")).unwrap();
    let parent = fs::canonicalize(folders.local.parent().unwrap()).unwrap();
    assert!(parent.starts_with(&target), "app data outside target");
    assert!(!folders.local.exists(), "the app data starts empty");
    let exe = support::install(&case.join("설치"), Simulator::Real);
    let hbs = |args: &[&str]| {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let ran = run_hbs(&exe, &args, &case);
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        let shown = String::from_utf8(ran.stdout).unwrap();
        assert_eq!(ran.exit_code, Some(0), "{args:?}: {shown}{said}");
        shown
    };

    let id = hold_permit();
    let listed = hbs(&["permit", "list", "--format", "csv"]);
    let rows: Vec<&str> = listed.lines().skip(1).collect();
    let [row] = rows.as_slice() else {
        panic!("one permit: {rows:?}");
    };
    assert!(row.starts_with(&format!("1,{id},")), "{row}");

    let pack = folders.user_packs.join("example").join("1.0.0");
    fs::create_dir_all(&pack).unwrap();
    fs::write(
        pack.join("pack.toml"),
        hbs_files::fixtures::zip::manifest(&["notes.bin"]),
    )
    .unwrap();
    fs::write(pack.join("notes.bin"), b"listed").unwrap();
    let project = case.join("프로젝트");
    fs::create_dir_all(hbs_files::project_pack_place(&project)).unwrap();
    fs::write(
        project.join("hbstudio.toml"),
        "schema = 1\n\n[pack]\nexample = \"=1.0.0\"\n",
    )
    .unwrap();
    let listed = hbs(&["pack", "list", &support::text_of(&project)]);
    assert!(
        listed
            .lines()
            .any(|line| line.starts_with("user example 1.0.0 ")),
        "{listed}"
    );
}

/// The `.rs` files below `folder`.
fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// A process with an empty environment finds the app data of the person at this PC, whatever its
/// parent was given: Windows has no `USERPROFILE` to form it from. So the tests of this crate
/// write the environment of an `hbs.exe` out in one place, `support::environment`; the two files
/// of `gate` start the adapter rig and the replay peer alone, which have no app data. Catches an `hbs.exe`
/// started with an environment of its own again, as every `hbs_rpc` launch here once was.
#[test]
fn only_the_support_module_writes_out_the_environment_of_an_hbs() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut files = Vec::new();
    sources(&folder, &mut files);
    // In two halves, so that this file does not hold them.
    let words = [["Explicit", "Only"].concat(), ["env", "_clear"].concat()];
    let mut found: Vec<String> = files
        .iter()
        .filter(|path| {
            let text = fs::read_to_string(path).unwrap();
            words.iter().any(|word| text.contains(word))
        })
        .map(|path| path.strip_prefix(&folder).unwrap())
        .map(|path| path.display().to_string().replace('\\', "/"))
        .collect();
    found.sort();
    assert_eq!(
        found,
        ["gate/crash.rs", "gate/orphans.rs", "support/mod.rs"]
    );
}

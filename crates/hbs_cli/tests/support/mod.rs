//! What the tests share: paths, the install layout a test builds, the project files, the run
//! folder and the record it holds.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hbs_cli::{InputRef, RunRequest};
use hbs_engine::RunTarget;
use hbs_testkit::{Limits, Role, supervise};
use hbs_wire::record::mask_header;

/// The repository root: two levels above this crate's manifest folder.
pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// A path in the repository from `/`-separated segments.
pub fn in_repository(relative: &str) -> PathBuf {
    let mut path = repository();
    for segment in relative.split('/') {
        path.push(segment);
    }
    path
}

/// Limits of every supervised test of this crate. Test constants: they only bound a broken
/// case, and nothing asserts on time (TS-14).
pub const LIMITS: Limits = Limits {
    case: Duration::from_secs(120),
    reap: Duration::from_secs(30),
};

/// Limits of one `hbs.exe` run with `run_bounded` inside a worker.
pub const PROGRAM: Limits = Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(10),
};

/// Put this first in a test that starts a process; `name` is the test's full libtest name.
/// True on the supervising side: the test returns at once.
pub fn supervised(name: &str) -> bool {
    supervise(name, LIMITS) == Role::Supervisor
}

/// The worker's working folder: its case folder, removed by the supervisor when the case
/// passes.
pub fn case_folder() -> PathBuf {
    std::env::current_dir().unwrap()
}

/// An executable cargo built beside `hbs.exe` (`CARGO_BIN_EXE_hbs`). The gate builds
/// `hbs-sim.exe` and `hbs-peer.exe` first; a run of this crate's tests alone needs
/// `hbs_simhost` and `hbs_testkit` built before.
pub fn built(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_BIN_EXE_hbs")).with_file_name(name);
    assert!(
        path.is_file(),
        "{} is missing beside hbs.exe: build the executables of hbs_simhost and hbs_testkit first",
        path.display()
    );
    path
}

/// What answers as `hbs-sim.exe` in an install a test builds.
pub enum Simulator<'a> {
    /// The simulator host cargo built.
    Real,
    /// The replay peer of `hbs_testkit` with this script (`hbs_testkit.md` 6).
    Peer(&'a str),
}

/// Builds the install layout of OD-7 in `folder` (created here): `hbs.exe`, `hbs-sim.exe`
/// and `packs\std\types\supply.type.toml`, the last copied from the repository. Returns the
/// path of `hbs.exe`.
pub fn install(folder: &Path, simulator: Simulator<'_>) -> PathBuf {
    let types = folder.join("packs").join("std").join("types");
    fs::create_dir_all(&types).unwrap();
    let hbs = folder.join("hbs.exe");
    fs::copy(built("hbs.exe"), &hbs).unwrap();
    let sim = folder.join("hbs-sim.exe");
    match simulator {
        Simulator::Real => {
            fs::copy(built("hbs-sim.exe"), &sim).unwrap();
        }
        Simulator::Peer(script) => {
            fs::copy(built("hbs-peer.exe"), &sim).unwrap();
            fs::write(hbs_testkit::peer::script_path(&sim), script).unwrap();
        }
    }
    fs::copy(
        in_repository("packs/std/types/supply.type.toml"),
        types.join("supply.type.toml"),
    )
    .unwrap();
    hbs
}

/// Copies the scenario project (`fixtures/s1/project`: `tests\*.hbt`, `duts\*`) into `folder`
/// and returns it.
pub fn project(folder: &Path) -> PathBuf {
    for part in ["tests", "duts"] {
        let to = folder.join(part);
        fs::create_dir_all(&to).unwrap();
        let from = in_repository(&format!("fixtures/s1/project/{part}"));
        for entry in fs::read_dir(&from).unwrap() {
            let entry = entry.unwrap();
            fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
    folder.to_path_buf()
}

/// The arguments of `hbs run <test> --dut <dut> --simulated --out <out>`.
pub fn arguments(test: &Path, dut: &Path, out: &Path) -> Vec<OsString> {
    vec![
        OsString::from("run"),
        test.as_os_str().to_os_string(),
        OsString::from("--dut"),
        dut.as_os_str().to_os_string(),
        OsString::from("--simulated"),
        OsString::from("--out"),
        out.as_os_str().to_os_string(),
    ]
}

/// The request of `hbs run <test> --dut <dut> --simulated --out <out>`.
pub fn request(test: &Path, dut: &Path, out: &Path) -> RunRequest {
    RunRequest {
        tests: vec![InputRef {
            path: test.to_path_buf(),
            expected: None,
        }],
        dut: InputRef {
            path: dut.to_path_buf(),
            expected: None,
        },
        target: RunTarget::Simulated,
        out: out.to_path_buf(),
    }
}

/// The one run folder in `out` (beside the shared `inputs`).
pub fn run_folder(out: &Path) -> PathBuf {
    let folders: Vec<PathBuf> = fs::read_dir(out)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().is_some_and(|name| name != "inputs"))
        .collect();
    let [folder] = folders.as_slice() else {
        panic!("one run folder in {}: {folders:?}", out.display());
    };
    folder.clone()
}

/// The lines of the record in a run folder, without their line ends. The file ends with a
/// line end.
pub fn record_lines(folder: &Path) -> Vec<String> {
    let text = fs::read_to_string(folder.join("run.jsonl")).unwrap();
    assert!(text.ends_with('\n'), "the record ends with a line end");
    text.lines().map(str::to_owned).collect()
}

/// The record in `folder` is the reference record `reference` (`fixtures/s1/runs/<id>.run.jsonl`)
/// byte for byte, its header masked (`hbs_wire.md` 8: the four masked fields and nothing else).
pub fn assert_record(folder: &Path, reference: &str, context: &str) {
    let written = record_lines(folder);
    let expected: Vec<&str> = reference.lines().collect();
    assert_eq!(
        written.len(),
        expected.len(),
        "{context}: lines of the record"
    );
    assert_eq!(
        mask_header(&written[0]).unwrap(),
        expected[0],
        "{context}: the header"
    );
    for (index, (line, reference)) in written.iter().zip(&expected).enumerate().skip(1) {
        assert_eq!(line, reference, "{context}: record line {}", index + 1);
    }
}

/// The lines of a stream's bytes, without their line ends. Every line ends with LF.
pub fn lines_of(bytes: &[u8]) -> Vec<String> {
    let text = std::str::from_utf8(bytes).unwrap();
    assert!(
        text.is_empty() || text.ends_with('\n'),
        "the stream ends with a line end: {text:?}"
    );
    text.lines().map(str::to_owned).collect()
}

/// The result lines `hbs run` writes: the lines of `hbs_cli.md` 10 before the folder line, and
/// the folder line.
pub fn result_lines(before: &[&str], folder: &Path) -> Vec<String> {
    before
        .iter()
        .map(|line| (*line).to_owned())
        .chain(std::iter::once(format!("기록: {}", folder.display())))
        .collect()
}

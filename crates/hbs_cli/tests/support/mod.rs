//! What the tests share: paths, the install layout a test builds, the project files, the run
//! folder and the record it holds.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hbs_cli::{InputRef, RunRequest};
use hbs_engine::RunTarget;
use hbs_files::fixtures::product_place;
use hbs_plan::Selection;
use hbs_record::{Header, InputKind};
use hbs_testkit::{Bounded, Limits, Role, run_bounded, supervise, supervise_alone};
use hbs_wire::record::mask_header;

mod control;
mod lease;
pub use control::{Client, OWNER_MARK, method_of};
pub use lease::{HEARTBEAT, Lease};

/// Hand-written response and journal fragments shared by the command process tests.
pub fn command_sample(key: &str) -> &'static str {
    let mut lines = include_str!("../../../../fixtures/s5/control/command-checks.lines").lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 command checks"));
    lines
        .filter_map(|s| s.split_once('|'))
        .find(|(k, _)| *k == key)
        .unwrap()
        .1
}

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
    assert_eq!(
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean),
        Ok(()),
        "Korean library transcript"
    );
    supervise(name, LIMITS) == Role::Supervisor
}

/// [`supervised`] for a test that runs `hbs pack test` (the conformance session of
/// `hbs_link`): its worker runs while no other supervised test of this binary runs
/// (`hbs_testkit::supervise_alone`, package FU3-CONF). The verdict of such a test rests on the
/// product's deadlines, which the run gives the driver and the command it tests: `device.open`
/// and the safety calls 5 s, every other call 4 s (`hbs_link`'s `conformance/connection.rs`,
/// `runner/calls.rs`), the code command's start, exchanges and end 5 s each
/// (`src/packs/command_test.rs`). The load of the other process tests of this binary made the
/// driver's exchanges overrun them (judgments J78, J82); those deadlines are the product's and
/// stay.
///
/// A pack test that is refused before it starts a driver or a command has no such deadline in its
/// verdict and uses [`supervised`], with that reason at its place: the changed product pack of
/// `calc/product.rs`, the template without a peer of `pack_commands/rsp.rs` (GATE-SPLIT).
pub fn supervised_alone(name: &str) -> bool {
    assert_eq!(
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean),
        Ok(()),
        "Korean library transcript"
    );
    turn_alone(name)
}

/// The turn of [`supervised_alone`] without its console language, for a case that selects
/// another in its worker.
///
/// The test is one of the module `ahead` (GATE-SPLIT): an alone turn waits until the supervised
/// cases that run are over, and no other starts meanwhile, so an alone case elsewhere in the
/// order of the names holds the whole process until the longest case beside it ends.
pub fn turn_alone(name: &str) -> bool {
    assert!(
        name.starts_with("ahead::"),
        "{name} runs alone: its file belongs to the module `ahead` (pack_commands/ahead.rs), or \
         the other cases wait for it once more"
    );
    supervise_alone(name, LIMITS) == Role::Supervisor
}

/// Runs the real `hbs.exe` at `hbs` with `args` in `cwd` (`run_bounded`, the limits of
/// [`PROGRAM`]), after holding the machine dependency of the process tests (contract change
/// S3-CS, ADR 0032 H, N plan 5.3 "남는 기계 의존" (2)): a real `hbs.exe` reads this PC's user
/// pack place, which no test can choose. The references are the answers of a PC whose place
/// holds nothing, so on a PC where it holds an entry every process test fails here, before the
/// run, with the place named; it is never hidden or skipped. The message names the place by its
/// form `%LOCALAPPDATA%\hbstudio\packs` and prints no path of this PC (AGENTS 4).
pub fn run_hbs(hbs: &Path, args: &[OsString], cwd: &Path) -> Bounded {
    assert_user_place_holds_nothing();
    run_bounded(hbs, &korean_args(args), cwd, b"", PROGRAM)
}

/// The user pack place of this PC (`hbs_files::app_places`, the one `hbs.exe` reads) holds no
/// entry, or is not there. Read only: nothing is written there.
pub(crate) fn assert_user_place_holds_nothing() {
    let place = match hbs_files::app_places(Path::new(r"C:\EXAMPLE\hbs.exe")).folders {
        Ok(folders) => folders.user_packs,
        Err(_) => panic!(
            "the user pack place %LOCALAPPDATA%\\hbstudio\\packs is not known: the known-folder \
             call failed, and a real hbs.exe stops without it (machine dependency of the process \
             tests)"
        ),
    };
    let holds = match fs::read_dir(&place) {
        Ok(mut entries) => entries.next().is_some(),
        Err(error) => error.kind() != ErrorKind::NotFound,
    };
    assert!(
        !holds,
        "this PC's user pack place %LOCALAPPDATA%\\hbstudio\\packs holds an entry (or cannot be \
         listed): a real hbs.exe reads it, and the process tests expect it to hold nothing \
         (machine dependency of the process tests, contract change S3-CS)"
    );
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

/// Copies the std pack of the product place of the tests into `<folder>\packs\std`, the product
/// pack place of an install there (`hbs_cli.md` 4, 20.4): the folder `std` of
/// `hbs_files::fixtures::product_place()`, which holds the std pack since the cutover S2-CX
/// (plan W-5). No test writes a path inside it.
///
/// Only std (package CALC-N2): the place's other pack, `calc`, lists its program
/// `bin/hbs-cmd-calc.exe`, which a build makes and the repository does not hold, so the folder
/// is the product's calc only with that program beside it ([`calc_pack`]). A test that runs calc
/// adds it; every other test has the product place it had before calc, whose hand records name
/// std alone.
pub fn product_packs(folder: &Path) {
    copy_tree(
        &product_place().join("std"),
        &folder.join("packs").join("std"),
    );
}

/// Copies the product pack calc into `<packs>\calc` with its program, as an app folder holds it
/// (`hbs_catalog.md`, "계산 코드 명령 팩 `calc`"): the repository's `packs/calc/` and the
/// `hbs-cmd-calc.exe` cargo built, at `bin\hbs-cmd-calc.exe`.
pub fn calc_pack(packs: &Path) -> PathBuf {
    let pack = packs.join("calc");
    copy_tree(&product_place().join("calc"), &pack);
    fs::create_dir_all(pack.join("bin")).unwrap();
    fs::copy(
        built("hbs-cmd-calc.exe"),
        pack.join("bin").join("hbs-cmd-calc.exe"),
    )
    .unwrap();
    pack
}

/// Copies the folder `from` with everything in it to `to`, made here.
pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// Builds the install layout of OD-7 in `folder` (created here): `hbs.exe`, `hbs-sim.exe`
/// and the product pack place `packs` ([`product_packs`]). Returns the path of `hbs.exe`.
pub fn install(folder: &Path, simulator: Simulator<'_>) -> PathBuf {
    product_packs(folder);
    programs(folder, simulator)
}
pub fn frozen_install(folder: &Path, simulator: Simulator<'_>) -> PathBuf {
    frozen_packs(folder);
    programs(folder, simulator)
}
pub fn frozen_packs(folder: &Path) {
    copy_tree(
        &hbs_files::fixtures::frozen_product_place(),
        &folder.join("packs"),
    );
}
/// `hbs.exe` and what answers as `hbs-sim.exe` in `folder`: the path of `hbs.exe`.
fn programs(folder: &Path, simulator: Simulator<'_>) -> PathBuf {
    fs::create_dir_all(folder).unwrap();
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
        selection: Selection::default(),
        images: Vec::new(),
        require: None,
        expected: None,
        suite: None,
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

/// The lines of `text`, split at LF only and without the LF; `text` is empty or ends with LF.
/// A CR stays in its line (`str::lines` would drop one before an LF): a line written with CRLF,
/// or with a CR more at its end, differs from the line of a reference and fails the comparison
/// (`hbs_cli.md` 8: every line ends with LF; S2-C decisions 51, F12). The slip the tests of this
/// module catch: lines split so that a CR before the LF goes unseen.
pub fn lf_lines(text: &str) -> Vec<&str> {
    assert!(
        text.is_empty() || text.ends_with('\n'),
        "the text ends with a line end: {text:?}"
    );
    let Some(body) = text.strip_suffix('\n') else {
        return Vec::new();
    };
    body.split('\n').collect()
}

/// The lines of the record in a run folder, without their LF ([`lf_lines`]: a CR stays). The
/// file ends with a line end.
pub fn record_lines(folder: &Path) -> Vec<String> {
    let text = fs::read_to_string(folder.join("run.jsonl")).unwrap();
    assert!(text.ends_with('\n'), "the record ends with a line end");
    lf_lines(&text).into_iter().map(str::to_owned).collect()
}

/// The record in `folder` is the reference record `reference` (`fixtures/s2/runs/<id>.run.jsonl`)
/// byte for byte, its header masked (`hbs_wire.md` 8: the masked fields and nothing else),
/// every line end the LF of the reference ([`lf_lines`] on both).
pub fn assert_record(folder: &Path, reference: &str, context: &str) {
    let written = record_lines(folder);
    let expected: Vec<&str> = lf_lines(reference);
    assert_eq!(
        written.len(),
        expected.len(),
        "{context}: lines of the record"
    );
    assert_eq!(
        mask_header(&written[0]).unwrap(),
        archived_header(expected[0]),
        "{context}: the header"
    );
    for (index, (line, reference)) in written.iter().zip(&expected).enumerate().skip(1) {
        assert_eq!(line, reference, "{context}: record line {}", index + 1);
    }
}

/// The run id and the start time of `header` have their forms (`hbs_cli.md` 6.1, 7): the first
/// id of an `out` that held no run, 8 hex digits; a UTC time `YYYYMMDDThhmmssZ` that can be; and
/// the two name the run folder `<started_utc>-<run>`.
pub fn assert_run_names(header: &Header, folder: &Path) {
    assert_eq!(header.run, "00000001");
    let utc = header.started_utc.as_str();
    let shape: String = utc
        .chars()
        .map(|c| if c.is_ascii_digit() { '9' } else { c })
        .collect();
    assert_eq!(shape, "99999999T999999Z", "started_utc {utc}");
    let number = |from: usize, to: usize| utc[from..to].parse::<u32>().unwrap();
    assert!((1..=12).contains(&number(4, 6)), "the month of {utc}");
    assert!((1..=31).contains(&number(6, 8)), "the day of {utc}");
    assert!(number(9, 11) < 24, "the hour of {utc}");
    assert!(number(11, 13) < 60, "the minute of {utc}");
    assert!(number(13, 15) < 60, "the second of {utc}");
    assert_eq!(
        folder.file_name().and_then(|name| name.to_str()),
        Some(format!("{utc}-{}", header.run).as_str())
    );
}

/// The kind and the path of each input of `header`, in order.
pub fn input_paths(header: &Header) -> Vec<(InputKind, String)> {
    header
        .inputs
        .iter()
        .map(|input| (input.kind, input.path.clone()))
        .collect()
}

/// A path's text, as a test wrote it.
pub fn text_of(path: &Path) -> String {
    path.to_str().unwrap().to_owned()
}

/// The lines of a stream's bytes (an output, an error stream, a peer's journal), without their
/// LF ([`lf_lines`]: a CR stays in its line). Every line ends with LF.
pub fn lines_of(bytes: &[u8]) -> Vec<String> {
    let text = std::str::from_utf8(bytes).unwrap();
    lf_lines(text).into_iter().map(str::to_owned).collect()
}

/// [`lf_lines`] keeps a CR that `str::lines` drops, at a line's end and before the last LF, and
/// gives no empty line for the final LF.
#[test]
fn a_cr_before_a_line_feed_stays_in_its_line() {
    assert_eq!(lf_lines(""), Vec::<&str>::new());
    assert_eq!(lf_lines("a\nb\n"), ["a", "b"]);
    assert_eq!(lf_lines("a\r\nb\r\r\n"), ["a\r", "b\r\r"]);
    assert_eq!(lf_lines("\n\n"), ["", ""]);
    assert_eq!(lines_of(b"x\r\n"), ["x\r"]);
}

/// The result lines `hbs run` writes: the lines of `hbs_cli.md` 10 before the folder line, and
/// the folder line.
pub fn result_lines(dut: &str, before: &[&str], folder: &Path) -> Vec<String> {
    std::iter::once(profile_line(dut))
        .chain(before.iter().map(|line| (*line).to_owned()))
        .chain(std::iter::once(format!("기록: {}", folder.display())))
        .collect()
}

/// The first result line of a simulated run (GEN-X-08's console share, FX-STOP): the DUT
/// profile the run used, by its name, once.
pub fn profile_line(dut: &str) -> String {
    format!("[시뮬레이션 실행] DUT 프로필: {dut}")
}

/// The digest file of the stage-2 reference runs (`fixtures/s2/digests/runs.txt`, package S2-C3
/// row j3).
const RUNS: &str = include_str!("../../../../fixtures/s2/digests/runs.txt");

/// The block of `runs.txt` labelled `label` (`run <id>`, `types <profile>`): its value and the
/// lines it hashes, without their indent.
pub fn runs_block(label: &str) -> (String, Vec<String>) {
    let mut found: Option<(String, Vec<String>)> = None;
    for line in RUNS.lines().skip(1) {
        if let Some(hashed) = line.strip_prefix("  ") {
            if let Some((_, hashed_lines)) = found.as_mut() {
                hashed_lines.push(hashed.to_owned());
            }
            continue;
        }
        if found.is_some() {
            break;
        }
        if let Some((value, at)) = line.split_once("  ")
            && at == label
        {
            found = Some((value.to_owned(), Vec::new()));
        }
    }
    found.unwrap_or_else(|| panic!("runs.txt has no block `{label}`"))
}

/// For a replay with the archived product folder all frozen header fields still have their
/// original bytes, with the historical std explicitly unverified by the current release.
pub fn archived_header(header: &str) -> String {
    let mut reference = include_str!("../../../../fixtures/s4/frozen-product/header.cases").lines();
    let (Some("hbs-product-header 1"), Some(then), Some(now), None) = (
        reference.next(),
        reference.next(),
        reference.next(),
        reference.next(),
    ) else {
        panic!("archived header fixture shape");
    };
    assert_eq!(
        header.matches(then).count(),
        1,
        "expected exactly the historical std pack"
    );
    reissued_header(&header.replacen(then, now, 1))
}

/// The masked header of a reference record of record version 1, 3, 4 or 5 as a writer of this
/// version writes it, masked (`hbs_wire.md` 8): the member `record` is the version this build
/// writes (`fixtures/s13/slot/record6/record-version.cases`, by hand; FX-STOP raised it to 2,
/// FX-GEN2 to 3, FX-ASK1 to 4, contract change P2-C to 5 once with CALC-N1 and LB-N, contract
/// change SLOT-C to 6 with SLOT-N2; the lines a record of an earlier version holds are written as
/// before), and every input has its `path_kind`,
/// masked as its path is (`fixtures/s7/paths/path-kind.cases`, by hand; FX-CLI5: the writer puts
/// it on every input). Nothing else of the header changes. A reference header whose inputs hold
/// no `path_kind` (`fixtures/s7/ports/`, FX-PORT: the records of version 3 a lost port cut, their
/// header the one of the record they widen with `record` 3) takes the masked `path_kind` alone.
pub fn reissued_header(header: &str) -> String {
    with_path_kinds(&reversioned(header))
}

/// `header`, a reference header of record version 1, 3, 4, 5 or of this version, with the
/// member `record` this build writes (`fixtures/s13/slot/record6/record-version.cases`, by hand;
/// FX-ASK1 raised it to 4, contract change P2-C to 5 once with CALC-N1 and LB-N, contract change
/// SLOT-C to 6 with SLOT-N2) and nothing else changed: for a reference of version 3 whose inputs
/// hold their `path_kind` already (FX-GEN2's `layers`).
pub fn reversioned(header: &str) -> String {
    let mut cases =
        include_str!("../../../../fixtures/s13/slot/record6/record-version.cases").lines();
    let (
        Some("hbs-record-version 2"),
        Some(first),
        Some(third),
        Some(fourth),
        Some(fifth),
        Some(now),
        None,
    ) = (
        cases.next(),
        cases.next(),
        cases.next(),
        cases.next(),
        cases.next(),
        cases.next(),
        cases.next(),
    )
    else {
        panic!("record version fixture shape");
    };
    assert_eq!(hbs_record::RECORD_VERSION, 6, "the fixture names version 6");
    if header.starts_with(now) {
        return header.to_owned();
    }
    let then = [first, third, fourth, fifth]
        .into_iter()
        .find(|then| header.starts_with(then))
        .unwrap_or_else(|| {
            panic!("a reference header of record version 1, 3, 4, 5 or of this version: {header}")
        });
    header.replacen(then, now, 1)
}

/// `header` with the masked `path_kind` of `fixtures/s7/paths/path-kind.cases` at the end of
/// every object of its inputs array, which has none: the opening of the array, its end (the
/// first after the opening: an input holds no array), and the end of one input before and after.
fn with_path_kinds(header: &str) -> String {
    let mut cases = include_str!("../../../../fixtures/s7/paths/path-kind.cases").lines();
    let (Some("hbs-input-path-kind 1"), Some(open), Some(close), Some(then), Some(now), None) = (
        cases.next(),
        cases.next(),
        cases.next(),
        cases.next(),
        cases.next(),
        cases.next(),
    ) else {
        panic!("path kind fixture shape");
    };
    assert_eq!(
        header.matches(open).count(),
        1,
        "one inputs array: {header}"
    );
    let Some(start) = header.find(open).map(|at| at + open.len()) else {
        panic!("no inputs array: {header}");
    };
    let Some(end) = header[start..].find(close).map(|at| start + at) else {
        panic!("an inputs array without its end: {header}");
    };
    let inputs = &header[start..end];
    assert!(!inputs.contains(now), "an input with a path kind: {header}");
    format!(
        "{}{}{}",
        &header[..start],
        inputs.replace(then, now),
        &header[end..]
    )
}

/// Select the language used by the original hand-written console transcripts.
pub(crate) fn korean_args(args: &[OsString]) -> Vec<OsString> {
    [OsString::from("--lang"), OsString::from("ko")]
        .into_iter()
        .chain(args.iter().cloned())
        .collect()
}

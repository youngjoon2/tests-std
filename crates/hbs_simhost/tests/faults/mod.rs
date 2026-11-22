//! The fault simulator and the product host in this stage (contracts 24 and 44 widened,
//! `hbs_sim.md` sections 28 and 29, contract row S3-C1 d).
//!
//! The fault simulator `hbs-sim-faults.exe` is placed as a test places it (28.5): copied into an
//! install layout under the file name `hbs-sim.exe`, with its fault plan beside it as
//! `hbs-sim.exe.faults`, both names written here by hand. It starts as the product host does,
//! then reads its plan, and applying the plan is the stage stub (28.1): code 2, nothing on
//! stdout, one stderr line that says the plan is not applied and that this is not in this
//! stage. Without its plan, or with an argument vector the product refuses, it fails before the
//! stub with that other reason. The product host placed the same way with a plan beside it
//! serves as without one, and at the end of stdin after a stored safe plan it still ends with 0
//! and writes nothing on stderr: its pinned answer until package S3-F1 (29.1, plan W-2 (a)).
//!
//! The session is the first requests of `a_pass` on the inputs of the re-issued sessions
//! (`hbs_wire.md` 21.1). Every run is `run_bounded` inside a supervised worker and is driven by
//! the end of stdin and the exit, not by time.

use hbs_testkit::{Bounded, run_bounded};
use std::fs;
use std::path::{Path, PathBuf};

use crate::support::{
    PROGRAM, board_a_stage_two, case_folder, exchanges, masked_lines, program, reply_lines,
    request_lines, store, supervised, transcript,
};

/// The fault simulator under test.
fn fault_program() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_hbs-sim-faults"))
}

/// A fault plan of every kind on the roles and members of `board_a`, as the description
/// document writes one (28.6). In this stage nothing reads past the bytes of the file.
const PLAN: &str = "schema = 1

[[fault]]
role = \"main\"
member = \"on\"
occurrence = 1
kind = \"no_reply\"

[[fault]]
role = \"main\"
member = \"current\"
occurrence = 2
kind = \"out_of_limit\"
field = \"current\"
value = \"5 A\"

[[fault]]
role = \"main\"
member = \"set\"
occurrence = 1
kind = \"reject\"
detail = \"fault plan: the supply refuses\"

[[fault]]
role = \"main\"
member = \"off\"
occurrence = 1
kind = \"late_reply\"

[[fault]]
role = \"main\"
member = \"output\"
occurrence = 3
kind = \"exit\"
code = 70
";

/// Copies `executable` into a new folder `<case>\<folder>` as `hbs-sim.exe`, with `plan` (when
/// given) beside it as `hbs-sim.exe.faults`, and returns the copy.
fn placed(case: &Path, folder: &str, executable: &Path, plan: Option<&str>) -> PathBuf {
    let layout = case.join(folder);
    fs::create_dir(&layout).unwrap();
    let copy = layout.join("hbs-sim.exe");
    fs::copy(executable, &copy).unwrap();
    if let Some(plan) = plan {
        fs::write(layout.join("hbs-sim.exe.faults"), plan).unwrap();
    }
    copy
}

/// The first `count` requests of `a_pass` as stdin, and their reply lines.
fn first_of_a_pass(count: usize) -> (Vec<u8>, Vec<String>) {
    let all = exchanges("a_pass", transcript("a_pass"));
    (request_lines(&all[..count]), reply_lines(&all[..count]))
}

fn stderr(run: &Bounded) -> String {
    String::from_utf8_lossy(&run.stderr).into_owned()
}

/// The host did not serve: code 2, no answer, exactly one line on stderr.
fn assert_not_served(run: &Bounded, case: &str) -> String {
    assert_eq!(run.exit_code, Some(2), "{case}: {}", stderr(run));
    assert!(
        run.stdout.is_empty(),
        "{case}: stdout {:?}",
        String::from_utf8_lossy(&run.stdout)
    );
    let text = stderr(run);
    assert_eq!(text.lines().count(), 1, "{case}: one stderr line: {text:?}");
    assert!(text.ends_with('\n'), "{case}: {text:?}");
    text
}

/// The fault simulator placed as `hbs-sim.exe` with its plan beside it starts, reads the plan,
/// and ends before serving with the stage stub (28.1): code 2, no answer to the requests on
/// stdin, the one stderr line of the stub, and no journal beside it. The slips it catches: a
/// fault simulator that serves without carrying its plan out (a gate test would take its
/// answers for faulted ones), and one that ends for another reason.
#[test]
fn the_fault_simulator_ends_before_serving_with_the_stage_stub() {
    if supervised("faults::the_fault_simulator_ends_before_serving_with_the_stage_stub") {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let copy = placed(&case, "layout", fault_program(), Some(PLAN));
    let (stdin, _) = first_of_a_pass(3);
    let run = run_bounded(&copy, &args, &case, &stdin, PROGRAM);
    let line = assert_not_served(&run, "with its plan");
    assert!(line.contains("not in this stage"), "{line:?}");
    assert!(line.contains("fault plan"), "{line:?}");
    assert!(
        !case.join("layout").join("hbs-sim.exe.journal").exists(),
        "no journal in this stage"
    );
}

/// Without a plan beside it the fault simulator does not serve either, and its line names the
/// plan file it looked for and is not the stage stub (28.6). The slips it catches: a fault
/// simulator that, missing its plan, serves as the product host (a gate test would run without
/// its faults), and a stub that is answered before the plan is read.
#[test]
fn without_its_plan_the_fault_simulator_names_the_plan_file_and_does_not_serve() {
    if supervised(
        "faults::without_its_plan_the_fault_simulator_names_the_plan_file_and_does_not_serve",
    ) {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let copy = placed(&case, "layout", fault_program(), None);
    let (stdin, _) = first_of_a_pass(1);
    let run = run_bounded(&copy, &args, &case, &stdin, PROGRAM);
    let line = assert_not_served(&run, "without its plan");
    assert!(line.contains("hbs-sim.exe.faults"), "{line:?}");
    assert!(!line.contains("not in this stage"), "{line:?}");
}

/// The fault simulator's start is the product's first (28.6): an empty argument vector is the
/// product's usage error, with its line, before the plan is looked at. The slip it catches: a
/// fault simulator whose start differs from the product's, so that a gate test with a wrong
/// argument vector would see the stub instead of the usage error.
#[test]
fn the_fault_simulator_starts_as_the_product_host_before_its_plan() {
    if supervised("faults::the_fault_simulator_starts_as_the_product_host_before_its_plan") {
        return;
    }
    let case = case_folder();
    let copy = placed(&case, "layout", fault_program(), Some(PLAN));
    let product = run_bounded(program(), &[], &case, b"", PROGRAM);
    let faulty = run_bounded(&copy, &[], &case, b"", PROGRAM);
    let product_line = assert_not_served(&product, "product, no argument");
    let fault_line = assert_not_served(&faulty, "fault simulator, no argument");
    assert_eq!(fault_line, product_line);
    assert!(!fault_line.contains("not in this stage"), "{fault_line:?}");
}

/// The product host placed as a test places the fault simulator, with a fault plan beside it,
/// serves exactly as without one: the replies of `a_pass`, code 0 at the end of stdin, nothing
/// on stderr (28.5: the only way to faults is the test-only executable). The slip it catches: a
/// product host that reads a fault plan beside it.
#[test]
fn the_product_host_reads_no_fault_plan_beside_it() {
    if supervised("faults::the_product_host_reads_no_fault_plan_beside_it") {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let copy = placed(&case, "layout", program(), Some(PLAN));
    let (stdin, replies) = first_of_a_pass(6);
    let run = run_bounded(&copy, &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    assert_eq!(masked_lines(&run.stdout), replies);
    assert!(run.stderr.is_empty(), "{}", stderr(&run));
}

/// The pinned answer of the end of stdin (29.1, plan W-2 (a)): after `device.safe_plan` stored
/// the plan of `main` and `on` turned its output on, the end of stdin ends the product host
/// with code 0 after the replies, and nothing is written on stderr. The safe plan of the end of
/// stdin and its lines are package S3-F1's; until then this answer stays. The slip it catches:
/// a product host whose end of stdin changes before its wave package.
#[test]
fn until_s3_f1_the_end_of_stdin_after_a_stored_plan_ends_with_0_and_writes_nothing_more() {
    if supervised(
        "faults::until_s3_f1_the_end_of_stdin_after_a_stored_plan_ends_with_0_and_writes_nothing_more",
    ) {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let (stdin, replies) = first_of_a_pass(6);
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    assert_eq!(masked_lines(&run.stdout), replies);
    assert!(run.stderr.is_empty(), "{}", stderr(&run));
}

/// The library's names of the files beside the fault simulator are those of the description
/// document (28.5), written here by hand. The slip it catches: a library that looks for the
/// plan or writes the journal under another name than the one tests and other crates place.
#[test]
fn the_files_beside_the_fault_simulator_have_the_names_of_the_document() {
    let program = Path::new(r"D:\layout\hbs-sim.exe");
    assert_eq!(
        hbs_simhost::faults_path(program),
        PathBuf::from(r"D:\layout\hbs-sim.exe.faults")
    );
    assert_eq!(
        hbs_simhost::journal_path(program),
        PathBuf::from(r"D:\layout\hbs-sim.exe.journal")
    );
    assert_eq!(hbs_simhost::FAULTS_SUFFIX, ".faults");
    assert_eq!(hbs_simhost::JOURNAL_SUFFIX, ".journal");
}

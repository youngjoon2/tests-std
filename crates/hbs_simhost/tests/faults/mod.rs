//! The fault simulator and the product host in this stage (contracts 24 and 44 widened,
//! `hbs_sim.md` sections 28 and 29, contract row S3-C1 d and its fix round).
//!
//! The fault simulator `hbs-sim-faults.exe` is placed as a test places it (28.5): copied into an
//! install layout under the file name `hbs-sim.exe`, with its fault plan beside it as
//! `hbs-sim.exe.faults`, both names written here by hand. It starts as the product host does,
//! then reads its plan, and applying the plan is the stage stub (28.1): code 2, nothing on
//! stdout, one stderr line that says the plan is not applied and that this is not in this
//! stage. Without its plan, or with an argument vector the product refuses, it fails before the
//! stub with that other reason. The product host placed the same way with a plan beside it
//! serves byte for byte as without one.
//!
//! Serving that ends without `shutdown`, by the end of stdin or by a broken transport, owes the
//! stored safe plans, the same on both ways (29.1). Until package S3-F1 both keep their pinned
//! answer (section 23, plan W-2 (a)): nothing of the safe plan is written. The tests of the end
//! assert what holds before and after S3-F1 (the lines of the safe plan are the same on every
//! way, a broken transport adds its one line last) and pin the rest; `hbs_sim.md` 31.3 says what
//! S3-F1 asserts in place of each pin.
//!
//! The sessions are the first requests of `a_pass` on the inputs of the re-issued sessions
//! (`hbs_wire.md` 21.1). Every run is `run_bounded` inside a supervised worker and is driven by
//! the end of stdin and the exit, not by time.

use hbs_rpc::{Id, MAX_LINE_BYTES, MessageKind};
use hbs_testkit::{Bounded, run_bounded};
use hbs_wire::device::{Method, SafePlanStored};
use std::fs;
use std::path::{Path, PathBuf};

use crate::support::sessions::{request_line, written};
use crate::support::{
    Exchange, PROGRAM, board_a_stage_two, case_folder, changed, exchanges, masked_lines, plan,
    program, reply_lines, request_lines, result, store, supervised, transcript,
};

/// How every line of the safe plan of section 29 starts on stderr (29.2), written here by hand.
const SAFE_PLAN_LINE: &str = "hbs-sim: eof-safe ";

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

/// The lines of a run's stderr without their line ends, split in their order into the lines of
/// the safe plan of section 29 (29.2) and the others. Every stderr line ends with a line end
/// (section 24).
fn stderr_lines(run: &Bounded, case: &str) -> (Vec<String>, Vec<String>) {
    let text = stderr(run);
    assert!(text.is_empty() || text.ends_with('\n'), "{case}: {text:?}");
    text.lines()
        .map(str::to_owned)
        .partition(|line| line.starts_with(SAFE_PLAN_LINE))
}

/// The request line of `exchange`, a request of `a_pass`, with its string `id` made a run of
/// `Z`s as long as makes the line exactly `MAX_LINE_BYTES` long, with its line end. The host
/// takes the line; its answer repeats the `id`.
fn with_an_id_as_long_as_a_line(exchange: &Exchange) -> Vec<u8> {
    let MessageKind::Request {
        id: Id::String(id), ..
    } = &exchange.request.kind
    else {
        panic!("{}: a request with a string id", exchange.context);
    };
    let line = exchange.request.raw();
    let from = format!("\"{id}\"");
    let length = MAX_LINE_BYTES - (line.len() - from.len()) - 2;
    let mut long = changed(line, &from, &format!("\"{}\"", "Z".repeat(length))).into_bytes();
    assert_eq!(long.len(), MAX_LINE_BYTES, "{}", exchange.context);
    long.push(b'\n');
    long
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
/// serves byte for byte as the same product placed without one: the same exit code, stdout and
/// stderr (28.5: the only way to faults is the test-only executable), and its answers are the
/// first six of `a_pass`, code 0 at the end of stdin. Nothing here counts the lines of the safe
/// plan at the end of stdin, so the test holds as written once package S3-F1 writes them
/// (`hbs_sim.md` 31.3, 6). The slip it catches: a product host that reads a fault plan beside it
/// (the plan's `reject` on `set` and `no_reply` on `on` change the fourth and the sixth answer; a
/// refused plan ends it with code 2).
#[test]
fn the_product_host_reads_no_fault_plan_beside_it() {
    if supervised("faults::the_product_host_reads_no_fault_plan_beside_it") {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let beside_a_plan = placed(&case, "with-plan", program(), Some(PLAN));
    let without_a_plan = placed(&case, "without-plan", program(), None);
    let (stdin, replies) = first_of_a_pass(6);
    let run = run_bounded(&beside_a_plan, &args, &case, &stdin, PROGRAM);
    let alone = run_bounded(&without_a_plan, &args, &case, &stdin, PROGRAM);
    assert_eq!(run, alone, "the product beside a plan and without one");
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    assert_eq!(masked_lines(&run.stdout), replies);
}

/// Serving that ends without `shutdown` ends alike for the safe plan whether stdin ends or the
/// transport breaks (29.1; review F1 of S3-C1 part 1): an engine that dies right after writing a
/// request leaves an answer that cannot be written, one that dies after reading the answer
/// leaves the end of stdin, and the safing does not depend on that moment.
///
/// Three sessions run the first six requests of `a_pass` (`device.open` of `main` as `d1`,
/// `device.safe_plan` storing the entry `off`, `set`, the reading `setpoint`, `on`), then:
/// stdin ends; the reading `setpoint` again, its `id` as long as a line takes, so that its answer
/// is longer than a line and cannot be written (section 23: a broken transport); a line longer
/// than the transport takes, so that stdin cannot be read (a broken transport). Each writes the
/// six answers. The lines of the safe plan on stderr (29.2) are the same in the three; a broken
/// transport ends with code 1 and its one line of section 24 right after them, as the last
/// stderr line (the unreadable input has the fault line of section 20 before them); the end of
/// stdin ends with code 0 and writes no other line.
///
/// Pinned until package S3-F1 (section 23, plan W-2 (a)): no session writes a line of the safe
/// plan. S3-F1 asserts in its place the lines of `d1`'s entry `off` and `end`, the same in the
/// three (`hbs_sim.md` 31.3, 5); the rest stays.
///
/// The slips it catches: a host whose end of stdin and broken transport differ in what of the
/// safe plan they write (once S3-F1 writes it); a broken transport that ends with code 0, writes
/// a line after its own, or loses an answer before it; an end of stdin that writes a line.
#[test]
fn the_end_of_stdin_and_a_broken_transport_end_alike_for_the_safe_plan() {
    if supervised("faults::the_end_of_stdin_and_a_broken_transport_end_alike_for_the_safe_plan") {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let all = exchanges("a_pass", transcript("a_pass"));
    assert_eq!(Method::parse(&all[2].method), Some(Method::DeviceSafePlan));
    assert_eq!(Method::parse(&all[5].method), Some(Method::DeviceInvoke));
    // The reading `setpoint` (`rpc:5`): its answer is longer than its request, so with an `id`
    // that fills a line the answer cannot fit one.
    let reading = &all[4];
    assert!(
        reading.request.raw().contains("\"setpoint\""),
        "{}",
        reading.context
    );
    assert!(reading.reply.raw().len() > reading.request.raw().len());
    let six = request_lines(&all[..6]);
    let replies = reply_lines(&all[..6]);
    let mut unwritable = six.clone();
    unwritable.extend_from_slice(&with_an_id_as_long_as_a_line(reading));
    let mut unreadable = six.clone();
    unreadable.extend(std::iter::repeat_n(b'a', MAX_LINE_BYTES + 1));
    unreadable.push(b'\n');

    let ended = run_bounded(program(), &args, &case, &six, PROGRAM);
    assert_eq!(ended.exit_code, Some(0), "{}", stderr(&ended));
    assert_eq!(masked_lines(&ended.stdout), replies, "the end of stdin");
    let (safe_plan, others) = stderr_lines(&ended, "the end of stdin");
    assert_eq!(
        others,
        Vec::<String>::new(),
        "the end of stdin writes no line of its own"
    );
    // Pinned until S3-F1: no line of the safe plan.
    assert_eq!(
        safe_plan,
        Vec::<String>::new(),
        "the pinned answer of section 23"
    );

    // (case, stdin, its lines that are not the safe plan's: the lines of section 20 serving
    // wrote, then the broken transport's own line of section 24)
    for (case_name, stdin, own) in [
        ("an answer that cannot be written", &unwritable, 1),
        // The line the transport does not take is a fault of section 20 first.
        ("an input that cannot be read", &unreadable, 2),
    ] {
        let broken = run_bounded(program(), &args, &case, stdin, PROGRAM);
        assert_eq!(
            broken.exit_code,
            Some(1),
            "{case_name}: {}",
            stderr(&broken)
        );
        assert_eq!(masked_lines(&broken.stdout), replies, "{case_name}");
        let (lines, others) = stderr_lines(&broken, case_name);
        assert_eq!(
            lines, safe_plan,
            "{case_name}: the same safe plan as at the end of stdin"
        );
        assert_eq!(others.len(), own, "{case_name}: {others:?}");
        // The last line is the broken transport's own, and the lines of the safe plan come
        // right before it (29.2), after the lines serving wrote.
        let text = stderr(&broken);
        let all_lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            all_lines.last().copied(),
            others.last().map(String::as_str),
            "{case_name}: its own line is the last"
        );
        let before_last = &all_lines[all_lines.len() - 1 - lines.len()..all_lines.len() - 1];
        assert_eq!(
            before_last,
            &lines[..],
            "{case_name}: the safe plan right before it"
        );
    }
}

/// Open devices with nothing to command at the end of stdin, and a session without devices
/// (29.1, 29.2; review F2 of S3-C1 part 1). Three sessions end at the end of stdin with code 0:
/// `initialize` only; then `device.open` of `main` as `d1` and no safe plan; then also a safe
/// plan without entries for `d1`, which is stored (21: an empty plan is taken).
///
/// Pinned until package S3-F1 (section 23, plan W-2 (a)): nothing is written on stderr. S3-F1
/// asserts in its place that `d1` is named, apart from the session without devices
/// (`hbs_sim.md` 31.3, 5): `hbs-sim: eof-safe end` alone; `hbs-sim: eof-safe d1 no plan` and
/// `end`; `hbs-sim: eof-safe d1 empty plan` and `end`.
///
/// The slips it catches: a host that refuses the empty plan or answers these sessions otherwise
/// than the transcript; an end of stdin of these sessions that changes before S3-F1.
#[test]
fn open_devices_with_nothing_to_command_at_the_end_of_stdin() {
    if supervised("faults::open_devices_with_nothing_to_command_at_the_end_of_stdin") {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let all = exchanges("a_pass", transcript("a_pass"));
    assert_eq!(Method::parse(&all[0].method), Some(Method::Initialize));
    assert_eq!(Method::parse(&all[1].method), Some(Method::DeviceOpen));
    let mut with_an_empty_plan = request_lines(&all[..2]);
    with_an_empty_plan
        .extend_from_slice(&request_line(Method::DeviceSafePlan, &plan("d1", 1, &[])));
    // (name, stdin, how many requests of `a_pass` it holds, whether the empty plan follows)
    let sessions = [
        ("no device", request_lines(&all[..1]), 1, false),
        ("d1 without a plan", request_lines(&all[..2]), 2, false),
        ("d1 with an empty plan", with_an_empty_plan, 2, true),
    ];
    for (name, stdin, transcribed, empty_plan) in &sessions {
        let run = run_bounded(program(), &args, &case, stdin, PROGRAM);
        assert_eq!(run.exit_code, Some(0), "{name}: {}", stderr(&run));
        let answers = masked_lines(&run.stdout);
        assert_eq!(
            answers.len(),
            transcribed + usize::from(*empty_plan),
            "{name}: one answer per request"
        );
        assert_eq!(
            answers[..*transcribed],
            reply_lines(&all[..*transcribed])[..],
            "{name}"
        );
        if *empty_plan {
            let stored: SafePlanStored = result(&written(&run.stdout)[*transcribed]);
            assert_eq!(stored.stored, 1, "{name}: the empty plan is stored");
        }
        // Pinned until S3-F1: nothing on stderr.
        assert!(run.stderr.is_empty(), "{name}: {}", stderr(&run));
    }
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

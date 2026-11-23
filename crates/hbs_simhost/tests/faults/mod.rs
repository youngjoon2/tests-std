//! Real fault-host start, product isolation and common EOF/transport-failure safety.
mod execution;
mod safety;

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
/// document writes one (28.6).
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

fn journal_details(bytes: &[u8]) -> Vec<u8> {
    std::str::from_utf8(bytes)
        .unwrap()
        .split_inclusive('\n')
        .filter(|line| !line.starts_with("hbs-sim: received "))
        .flat_map(str::bytes)
        .collect()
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

/// A valid fault plan serves and EOF writes the exact commanded and confirmed safety lines.
#[test]
fn the_fault_simulator_serves_and_journals_its_eof_safety() {
    if supervised("faults::the_fault_simulator_serves_and_journals_its_eof_safety") {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let copy = placed(&case, "layout", fault_program(), Some(PLAN));
    let (mut stdin, _) = first_of_a_pass(3);
    // A literal CR between tokens is valid JSON whitespace inside the framed request.
    assert_eq!(stdin.first(), Some(&b'{'));
    stdin.insert(1, b'\r');
    let run = run_bounded(&copy, &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    assert_eq!(masked_lines(&run.stdout), first_of_a_pass(3).1);
    let expected =
        b"hbs-sim: eof-safe d1 1 off commanded; output: output=off\nhbs-sim: eof-safe end\n";
    assert_eq!(run.stderr, expected);
    // The hand A-pass transcript supplies the exact request bytes, including id and member order.
    let mut expected_journal = Vec::new();
    for line in stdin.split_inclusive(|byte| *byte == b'\n') {
        expected_journal.extend_from_slice(b"hbs-sim: received ");
        expected_journal.extend_from_slice(line);
    }
    expected_journal.extend_from_slice(expected);
    assert_eq!(
        fs::read(case.join("layout/hbs-sim.exe.journal")).unwrap(),
        expected_journal
    );
}

/// Without a plan beside it the fault simulator does not serve either, and its line names the
/// plan file it looked for (28.6). The slips it catches: a fault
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
}

/// The fault simulator's start is the product's first (28.6): an empty argument vector is the
/// product's usage error, with its line, before the plan is looked at. The slip it catches: a
/// fault simulator whose start differs from the product's, so that a gate test with a wrong
/// argument vector would see a plan error instead of the usage error.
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
/// EOF and both transport failures run the same safety plan, before any final failure line.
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
    // The exact safety command and its declared confirming read.
    assert_eq!(
        safe_plan,
        [
            "hbs-sim: eof-safe d1 1 off commanded; output: output=off",
            "hbs-sim: eof-safe end"
        ]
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
/// No devices, an open device without a plan, and an empty plan remain distinguishable.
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
        // Every open device without commands is named.
        let expected = match *transcribed {
            1 => "hbs-sim: eof-safe end\n",
            _ if *empty_plan => "hbs-sim: eof-safe d1 empty plan\nhbs-sim: eof-safe end\n",
            _ => "hbs-sim: eof-safe d1 no plan\nhbs-sim: eof-safe end\n",
        };
        assert_eq!(stderr(&run), expected, "{name}");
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

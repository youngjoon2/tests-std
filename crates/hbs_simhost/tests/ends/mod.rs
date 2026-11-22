//! How a session ends and what is not a request (`hbs_sim.md` sections 20, 23 and 24): the
//! end of stdin, `shutdown`, lines that are not requests, notifications, responses, and a
//! broken input. The requests are the lines of the re-issued sessions `a_pass` and `a_sim_faults`
//! (on the stage-2 `supply.type.toml`, `hbs_wire.md` 21), written on stdin at once
//! (`run_bounded`), or typed requests one by one over `hbs_rpc` (notifications and responses,
//! which only `hbs_rpc` writes).
//!
//! Requests written at once wait in the host's receive queue, which holds
//! `hbs_rpc::EVENT_CAPACITY` messages: a parent that writes more requests ahead of their
//! answers overflows it, and that ends the session as a broken transport (section 23). So no
//! test here writes more than that many lines at once. `hbs.exe` writes one request and waits
//! for its answer.

use futures::executor::block_on;
use hbs_rpc::{EVENT_CAPACITY, Id, Outcome, RawValue};
use hbs_testkit::run_bounded;
use hbs_wire::device::{Body, DeviceOpened, Method};

use crate::support::{
    PROGRAM, Simulator, board_a, board_a_stage_two, case_folder, exchanges, masked_lines, opening,
    program, reply_lines, request_lines, result, store, supervised, transcript,
};

/// Every request before the end of stdin is answered, in order, and the host exits with 0.
/// The slip: a host that stops reading at the end of stdin before it answered what it had
/// read, that answers out of order, or that exits with another code.
#[test]
fn at_the_end_of_stdin_every_request_before_it_is_answered_and_the_code_is_0() {
    if supervised("ends::at_the_end_of_stdin_every_request_before_it_is_answered_and_the_code_is_0")
    {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let all = exchanges("a_pass", transcript("a_pass"));
    // The first requests of the session, up to what the receive queue holds; no shutdown.
    let before = &all[..EVENT_CAPACITY];
    assert!(
        before
            .iter()
            .all(|x| Method::parse(&x.method) != Some(Method::Shutdown))
    );
    let run = run_bounded(program(), &args, &case, &request_lines(before), PROGRAM);
    assert_eq!(run.exit_code, Some(0));
    assert_eq!(masked_lines(&run.stdout), reply_lines(before));
    // Stdin closed with nothing on it: no answer, code 0.
    let run = run_bounded(program(), &args, &case, b"", PROGRAM);
    assert_eq!(run.exit_code, Some(0));
    assert!(run.stdout.is_empty(), "{:?}", run.stdout);
}

/// After `shutdown` is answered the host exits with 0 and reads no later line. The slip: a
/// host that answers a request after `shutdown`, or that does not end there. The session is
/// `a_sim_faults`.
#[test]
fn after_shutdown_is_answered_no_later_line_is_read_and_the_code_is_0() {
    if supervised("ends::after_shutdown_is_answered_no_later_line_is_read_and_the_code_is_0") {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let all = exchanges("a_sim_faults", transcript("a_sim_faults"));
    assert_eq!(
        Method::parse(&all[all.len() - 1].method),
        Some(Method::Shutdown)
    );
    assert!(
        all.len() < EVENT_CAPACITY,
        "the lines fit the receive queue"
    );
    let mut stdin = request_lines(&all);
    // A request after `shutdown`: the open of the session, which would be answered.
    stdin.extend_from_slice(&request_lines(&all[1..2]));
    assert_eq!(
        Method::parse(&all[1].method),
        Some(Method::DeviceOpen),
        "{}",
        all[1].context
    );
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0));
    assert_eq!(masked_lines(&run.stdout), reply_lines(&all));
}

/// A line that is not a JSON-RPC message gets no answer: there is no id to answer. The host
/// writes a line on stderr and goes on serving. The slip: a host that answers such a line,
/// stops serving at it, or says nothing.
#[test]
fn a_line_that_is_not_a_message_gets_no_answer_and_serving_goes_on() {
    if supervised("ends::a_line_that_is_not_a_message_gets_no_answer_and_serving_goes_on") {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let all = exchanges("a_pass", transcript("a_pass"));
    let mut stdin = b"not a message\n[1]\n\n".to_vec();
    stdin.extend_from_slice(&request_lines(&all[..1]));
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0));
    assert_eq!(masked_lines(&run.stdout), reply_lines(&all[..1]));
    assert!(!run.stderr.is_empty(), "a line on stderr for each fault");
}

/// A line longer than the transport takes ends reading: that is a broken input, exit code 1
/// (section 23), after the request before it was answered. The slip: a host that treats a
/// broken input as the clean end of stdin (code 0), or that loses the answer before it.
#[test]
fn a_broken_input_ends_serving_with_code_1_after_the_answers_before_it() {
    if supervised("ends::a_broken_input_ends_serving_with_code_1_after_the_answers_before_it") {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let all = exchanges("a_pass", transcript("a_pass"));
    let mut stdin = request_lines(&all[..1]);
    stdin.extend(std::iter::repeat_n(b'a', hbs_rpc::MAX_LINE_BYTES + 1));
    stdin.push(b'\n');
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(1));
    assert_eq!(masked_lines(&run.stdout), reply_lines(&all[..1]));
    assert!(!run.stderr.is_empty(), "a line on stderr");
}

/// A notification gets no answer and changes nothing: the open it carries opens no device, so
/// the request after it opens `d1`. A response from the parent pairs with no request and gets
/// no answer either. Both leave a line on stderr; serving goes on. The slip: a host that
/// answers a notification (JSON-RPC answers none), carries it out, or stops serving.
#[test]
fn a_notification_and_a_response_get_no_answer_and_change_nothing() {
    if supervised("ends::a_notification_and_a_response_get_no_answer_and_change_nothing") {
        return;
    }
    let case = case_folder();
    let mut simulator = Simulator::on(&case, &board_a());
    let params = opening("main").encode().unwrap();
    simulator.notify(Method::DeviceOpen.as_str(), Some(&params));
    let empty = RawValue::from_string("{}".to_owned()).unwrap();
    block_on(
        simulator
            .connection()
            .respond(&Id::String("rpc:99".to_owned()), Outcome::Result(&empty))
            .unwrap(),
    )
    .unwrap();
    let reply = simulator.send(Method::DeviceOpen, &opening("main"));
    let opened: DeviceOpened = result(&reply);
    assert_eq!(opened.device, "d1");
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    let stderr = String::from_utf8_lossy(&finished.stderr()).into_owned();
    assert_eq!(
        stderr.lines().count(),
        4,
        "two diagnostic lines and EOF safety: {stderr}"
    );
    assert!(stderr.ends_with(&crate::support::eof_without_plans(&["d1"])));
    assert!(finished.unexpected().is_empty());
}

/// The stderr text, which must be exactly `count` lines: that many line feeds, the last at the
/// end, and no carriage return.
fn stderr_lines(stderr: &[u8], count: usize) -> String {
    let text = String::from_utf8(stderr.to_vec()).unwrap();
    assert_eq!(text.matches('\n').count(), count, "{text:?}");
    assert!(text.ends_with('\n'), "{text:?}");
    assert!(!text.contains('\r'), "{text:?}");
    text
}

/// A received text with line breaks stays on the one stderr line of its event (sections 20
/// and 24): a line that is not a message with a carriage return in it, and a notification
/// whose method holds a carriage return and a line feed. Each line break is written as its
/// control picture (U+240D, U+240A; the host's notation) and the text is all there. The slip:
/// writing the received text as it is, so that one event leaves more than one line.
#[test]
fn a_received_text_with_line_breaks_stays_on_the_one_stderr_line_of_its_event() {
    if supervised(
        "ends::a_received_text_with_line_breaks_stays_on_the_one_stderr_line_of_its_event",
    ) {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let all = exchanges("a_pass", transcript("a_pass"));
    // `hbs_rpc` writes no such line, so it goes on stdin as bytes.
    let mut stdin = b"not a\rmessage\n".to_vec();
    stdin.extend_from_slice(&request_lines(&all[..1]));
    let run = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    assert_eq!(run.exit_code, Some(0));
    assert_eq!(masked_lines(&run.stdout), reply_lines(&all[..1]));
    let stderr = stderr_lines(&run.stderr, 2);
    assert!(stderr.ends_with(&crate::support::eof_without_plans(&[])));
    assert!(stderr.contains("not a\u{240D}message"), "{stderr:?}");

    let folder = case.join("notification");
    std::fs::create_dir(&folder).unwrap();
    let mut simulator = Simulator::on(&folder, &board_a());
    simulator.notify("a\r\nb", None);
    // The answer to a request after it: the notification has been taken.
    let opened: DeviceOpened = result(&simulator.send(Method::DeviceOpen, &opening("main")));
    assert_eq!(opened.device, "d1");
    let finished = simulator.finish();
    assert_eq!(finished.code, Some(0));
    let stderr = stderr_lines(&finished.stderr(), 3);
    assert!(stderr.ends_with(&crate::support::eof_without_plans(&["d1"])));
    assert!(stderr.contains("a\u{240D}\u{240A}b"), "{stderr:?}");
}

//! The stage-2 reference sessions the real simulator answers (`hbs_sim.md` 26.1, `hbs_wire.md`
//! 20.10): `sim_streams`, the example project's scenario sessions on `ecu_a`, and the demo
//! project's `demo_fan` on `rig_a` (a pack type, its pack unit given as the units input of
//! section 18.1), replayed line by line as annex C 3.5.2 says (the method of S1-14): each `> `
//! line is sent, as a request or as a notification (`device.credit`), and the `< ` lines under
//! it are awaited in their order and compared byte for byte after the mask; a `rejected` error
//! is compared by its kind and a `detail` that is not empty (`hbs_wire.md` 20.6). A request
//! whose answer waits for credit (`sim_streams` `rpc:17`, V4) is answered under the credit line
//! that frees it.
//!
//! What the replay sees and what it does not. The messages reach the test in the connection's
//! events and each answer in the future of its request, two paths. By the receive order of
//! `hbs_rpc` (`hbs_rpc.md`, "받는 차례") every line written before an answer is among the events
//! once that answer is ready, so a message the session does not have is found after the
//! answer it came before, or at the latest in the count of the lines at the end. But the replay
//! does not see when a line is written against the host's lines, nor whether a request's
//! messages were written before its answer: a host that sends without credit, or that answers
//! before its messages, gives it the same lines.
//!
//! The slips these catch: any byte of a message or an answer (the open answer's groups,
//! channels and ratings, the channel `twin` of a type without channels in every place it
//! stands, a value in a pack unit, an item's time, clock, origin and data, `seq`, the watermark,
//! the early stop of `sim.advance`, `mark_seq`), a message the session does not have (also an
//! event of a stream nobody subscribed, or one that reaches a later subscription), a missing
//! message (the replay waits for it until the case limit), a `log`, a credit for an unknown
//! subscription that changes something or leaves no stderr line, and a session that does not
//! end with code 0 after `shutdown`. The order on stdout, written as the simulator wrote it, is
//! seen where stdout is read whole: here for the messages of a `device.invoke`
//! (`the_first_lines_of_s3_cycle_written_at_once_come_out_in_the_order_of_the_session`), in
//! `streams` for the wait for credit and the messages of `sim.advance`
//! (`the_end_of_stdin_while_a_message_waits_for_credit_...`,
//! `requests_that_come_while_a_message_waits_...`), and in `twins` for those of `device.safe`
//! (`a_safe_entry_that_overflows_...`).
//!
//! Determinism (`hbs_sim.md` 25 guarantee 9, V6): the same session run twice, and run once
//! more with all its credit granted ahead (each subscription gets plenty of credit right after
//! its answer and the session's credit lines are left out), gives the same lines at the same
//! places of the session, also the `detail` of a refusal, which is not compared with the
//! reference. When credit comes changes only when a line is written, not which lines; that it
//! does not change their order on stdout either is what the `streams` tests above read.

use hbs_testkit::run_bounded;
use hbs_wire::device::{Empty, Method};

use crate::support::sessions::{
    Block, Credits, Ended, Live, adapter_lines, blocks, host_lines, inputs_of, replay, session,
};
use crate::support::{
    PROGRAM, case_folder, masked_lines, panic_message, program, store, supervised,
};

/// Replays `name` on the inputs of its run in a new folder of the case.
fn replayed(name: &str, folder: &str, credits: Credits) -> Ended {
    let cwd = case_folder().join(folder);
    std::fs::create_dir(&cwd).unwrap();
    replay(name, session(name), &inputs_of(name), &cwd, credits)
}

/// The session ends with code 0 after `shutdown`, with `stderr_lines` lines on stderr, and the
/// simulator wrote as many lines as the session's `< ` lines.
fn assert_clean_end(name: &str, ended: &Ended, stderr_lines: usize) {
    assert_eq!(ended.code, Some(0), "{name}: {}", ended.stderr);
    let expected =
        "hbs-sim: a device.credit is not taken: subscription u9 is not live\n".repeat(stderr_lines);
    ended.stderr.assert_bytes(expected);
    assert_eq!(
        ended.received.len(),
        adapter_lines(&blocks(name, session(name))).len(),
        "{name}"
    );
}

fn as_written(name: &str, stderr_lines: usize) {
    let ended = replayed(name, "run", Credits::AsWritten);
    assert_clean_end(name, &ended, stderr_lines);
}

/// The simulator's own session: one stderr line, for the credit of the unknown `u9`.
#[test]
fn sim_streams() {
    if supervised("bundle_b::sim_streams") {
        return;
    }
    as_written("sim_streams", 1);
}

#[test]
fn s1_boot() {
    if supervised("bundle_b::s1_boot") {
        return;
    }
    as_written("s1_boot", 0);
}

#[test]
fn s2_flash() {
    if supervised("bundle_b::s2_flash") {
        return;
    }
    as_written("s2_flash", 0);
}

#[test]
fn s3_cycle() {
    if supervised("bundle_b::s3_cycle") {
        return;
    }
    as_written("s3_cycle", 0);
}

#[test]
fn suite() {
    if supervised("bundle_b::suite") {
        return;
    }
    as_written("suite", 0);
}

#[test]
fn pair() {
    if supervised("bundle_b::pair") {
        return;
    }
    as_written("pair", 0);
}

/// The demo project's session: the pack type `demo.fan` decodes only with the pack unit `rpm`
/// of the units input (`hbs_sim.md` 19.1 step 3), its endpoint carries its rating in `rpm` and
/// its channel `twin`, and its arguments and values are in `rpm`.
#[test]
fn demo_fan() {
    if supervised("bundle_b::demo_fan") {
        return;
    }
    as_written("demo_fan", 0);
}

/// Every session with a subscription, twice as written and once with its credit granted
/// ahead: the three runs give the same lines at the same places of the session, also the
/// `detail` of a refusal, which is not compared with the reference. What the replay does not
/// see (the module text: a line's order against an answer on the other path) is not shown here.
/// The slips: an output that depends on when credit comes (a message held back past its place,
/// messages reordered among themselves, an early stop moved), on the run (an address, a map
/// order, a `detail` text), or on credit beyond what a message needs.
#[test]
fn a_session_writes_the_same_lines_twice_and_whenever_its_credit_comes() {
    if supervised("bundle_b::a_session_writes_the_same_lines_twice_and_whenever_its_credit_comes") {
        return;
    }
    for name in ["sim_streams", "s1_boot", "s3_cycle", "suite", "demo_fan"] {
        let first = replayed(name, &format!("{name}_first"), Credits::AsWritten);
        let second = replayed(name, &format!("{name}_second"), Credits::AsWritten);
        let ahead = replayed(name, &format!("{name}_ahead"), Credits::Ahead(1_000));
        assert_eq!(first.received, second.received, "{name}: run twice");
        assert_eq!(first.received, ahead.received, "{name}: credit ahead");
        for ended in [&first, &second, &ahead] {
            assert_eq!(ended.code, Some(0), "{name}: {}", ended.stderr);
        }
    }
}

/// How many lines of `s3_cycle` are written at once: `rpc:1` to `rpc:13`, no more than the
/// receive queue holds (`hbs_rpc::EVENT_CAPACITY`, as in `streams`).
const S3_CYCLE_AT_ONCE: usize = 13;

/// The first lines of `s3_cycle`, written at once as one stdin, come out on stdout as the
/// session has them, read as the simulator wrote them: so the message of the boot frame that
/// `main.on` (`rpc:13`, a `device.invoke`) produced stands before that request's answer (V2),
/// which the replay above does not see. The slips: an answer written before the messages its
/// request produced, a message the session does not have, a line lost, a session that does not
/// end with code 0 at the end of stdin.
#[test]
fn the_first_lines_of_s3_cycle_written_at_once_come_out_in_the_order_of_the_session() {
    if supervised(
        "bundle_b::the_first_lines_of_s3_cycle_written_at_once_come_out_in_the_order_of_the_session",
    ) {
        return;
    }
    let all = blocks("s3_cycle", session("s3_cycle"));
    let written: Vec<&Block> = all.iter().take(S3_CYCLE_AT_ONCE).collect();
    assert!(written.len() <= hbs_rpc::EVENT_CAPACITY);
    let last = written[S3_CYCLE_AT_ONCE - 1];
    assert!(
        last.is_request() && last.adapter.len() == 2,
        "{}: a request with a message before its answer",
        last.context
    );
    let cwd = case_folder();
    let args = store(&cwd.join("inputs"), &inputs_of("s3_cycle"));
    let run = run_bounded(
        program(),
        &args,
        &cwd,
        &host_lines(written.iter().copied()),
        PROGRAM,
    );
    let stderr = String::from_utf8_lossy(&run.stderr).into_owned();
    assert_eq!(run.exit_code, Some(0), "{stderr}");
    let expected: Vec<String> = written
        .iter()
        .flat_map(|block| block.adapter.iter().map(|(_, line)| line.raw().to_owned()))
        .collect();
    assert_eq!(masked_lines(&run.stdout), expected);
    assert_eq!(
        stderr,
        "hbs-sim: eof-safe d1 1 off commanded; output: output=off\nhbs-sim: eof-safe d2 1 bus_off commanded; state: state=off\nhbs-sim: eof-safe end\n"
    );
}

/// A simulator that took the first `count` lines of `s3_cycle`, all requests, each answered; the
/// messages it wrote on its own are not read.
fn after_the_first_of_s3_cycle(folder: &str, count: usize) -> Live {
    let cwd = case_folder().join(folder);
    std::fs::create_dir(&cwd).unwrap();
    let mut live = Live::on(&cwd, &inputs_of("s3_cycle"));
    for block in blocks("s3_cycle", session("s3_cycle")).iter().take(count) {
        assert!(block.is_request(), "{}", block.context);
        let Some(method) = block.method() else {
            panic!("{}: a method of the wire", block.context);
        };
        let id = live.send(method.as_str(), block.host.field("params"));
        live.answer(&id);
    }
    live
}

/// Sends `shutdown` and waits for its answer.
fn shut_down(live: &mut Live) {
    let id = live.send_body(Method::Shutdown, &Empty {});
    let answer = live.answer(&id);
    assert!(answer.field("result").is_some(), "{}", answer.raw());
}

/// The simulator ends by itself once it answered `shutdown` (`hbs_sim.md` 23): its end is the
/// session's end, also when it came before the replay looks for what waits after that answer
/// (here: always, the exit is waited for first). The slip: that end taken as a fault, which
/// failed a replay whose thread was held up after the answer (GATE-TEST).
#[test]
fn an_end_that_came_after_the_answer_to_shutdown_is_the_end_of_the_session() {
    if supervised(
        "bundle_b::an_end_that_came_after_the_answer_to_shutdown_is_the_end_of_the_session",
    ) {
        return;
    }
    let mut live = after_the_first_of_s3_cycle("shutdown", 1);
    shut_down(&mut live);
    live.exited();
    live.settled("shutdown");
    let ended = live.finish();
    assert_eq!(ended.code, Some(0), "{}", ended.stderr);
    assert_eq!(ended.received.len(), 2, "{:?}", ended.received);
}

/// What the replay still fails on, whatever the timing: a simulator that ended though `shutdown`
/// was not sent (the exit is waited for first), and a message nobody read when `shutdown` was
/// answered (the boot frame of `main.on`, written before that request's answer, so it is among
/// the events once the answer came). The slips: the end taken as the session's whatever came
/// before it, and what waits after `shutdown` not looked at.
#[test]
fn an_end_without_shutdown_and_a_message_left_at_shutdown_fail_the_replay() {
    if supervised(
        "bundle_b::an_end_without_shutdown_and_a_message_left_at_shutdown_fail_the_replay",
    ) {
        return;
    }
    let mut live = after_the_first_of_s3_cycle("ended", 1);
    live.settled("running");
    live.close_input();
    live.exited();
    let message = panic_message(|| live.settled("ended"));
    assert!(
        message.contains("an event the simulator does not cause: Ended(StdoutClosed)"),
        "{message}"
    );

    let mut live = after_the_first_of_s3_cycle("message", S3_CYCLE_AT_ONCE);
    shut_down(&mut live);
    let message = panic_message(|| live.settled("left"));
    assert!(
        message.starts_with("left: a message the session does not have: "),
        "{message}"
    );
}

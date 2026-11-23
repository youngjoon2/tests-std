//! Faults are selected from the contract, and observed through the real stdio host.

use super::*;
use crate::support::call;
use hbs_wire::{
    Known,
    device::{Empty, Invoked, Outcome, Safe, SafeDone, SafeReasonKind},
};

fn fault(member: &str, occurrence: u32, kind: &str) -> String {
    format!(
        "[[fault]]\nrole = \"main\"\nmember = \"{member}\"\noccurrence = {occurrence}\nkind = \"{kind}\"\n"
    )
}

fn run(case: &Path, folder: &str, faults: &str, stdin: &[u8]) -> (Bounded, Vec<u8>) {
    let copy = placed(
        case,
        folder,
        fault_program(),
        Some(&format!("schema = 1\n{faults}")),
    );
    let args = store(&copy.parent().unwrap().join("inputs"), &board_a_stage_two());
    let run = run_bounded(&copy, &args, case, stdin, PROGRAM);
    let journal = fs::read(hbs_simhost::journal_path(&copy)).unwrap();
    (run, journal)
}

fn request(stdin: &mut Vec<u8>, method: Method, body: &impl hbs_wire::device::Body) {
    stdin.extend_from_slice(&request_line(method, body));
}

fn safe() -> Safe {
    Safe {
        device: "d1".into(),
        deadline_ms: 5000,
    }
}

#[test]
fn empty_fault_plan_is_byte_identical_and_existing_journal_is_never_opened() {
    if supervised(
        "faults::execution::empty_fault_plan_is_byte_identical_and_existing_journal_is_never_opened",
    ) {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let stdin = first_of_a_pass(6).0;
    let normal = run_bounded(program(), &args, &case, &stdin, PROGRAM);
    let copy = placed(
        &case,
        "empty",
        fault_program(),
        Some("schema = 1\nfault = []\n"),
    );
    let faulty = run_bounded(&copy, &args, &case, &stdin, PROGRAM);
    assert_eq!(normal, faulty);
    let journal = hbs_simhost::journal_path(&copy);
    assert_eq!(journal_details(&fs::read(&journal).unwrap()), faulty.stderr);
    fs::write(&journal, b"previous execution\n").unwrap();
    let again = run_bounded(&copy, &args, &case, &stdin, PROGRAM);
    assert!(assert_not_served(&again, "existing journal").contains("hbs-sim.exe.journal"));
    assert_eq!(fs::read(&journal).unwrap(), b"previous execution\n");
}

#[test]
fn malformed_fault_files_fail_before_serving_or_creating_a_journal() {
    if supervised(
        "faults::execution::malformed_fault_files_fail_before_serving_or_creating_a_journal",
    ) {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let mut plans = vec![
        String::new(),
        "schema = 2".into(),
        "schema = \"1\"".into(),
        "schema = 1\nextra = 0".into(),
        "schema = 1\nfault = 1".into(),
        "schema = 1\nfault = [1]".into(),
        "schema = 1\nfault = [".into(),
    ];
    let valid = fault("on", 1, "no_reply");
    for key in ["role", "member", "occurrence", "kind"] {
        plans.push(format!(
            "schema = 1\n{}",
            valid
                .lines()
                .filter(|line| !line.starts_with(key))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    for (from, to) in [
        ("\"main\"", "true"),
        ("\"main\"", "\"1bad\""),
        ("\"on\"", "\"absent\""),
        ("\"on\"", "false"),
        ("occurrence = 1", "occurrence = 0"),
        ("occurrence = 1", "occurrence = 4294967296"),
        ("occurrence = 1", "occurrence = \"1\""),
        ("\"no_reply\"", "\"unknown\""),
        ("\"no_reply\"", "0"),
    ] {
        plans.push(format!("schema = 1\n{}", valid.replace(from, to)));
    }
    for (kind, tail) in [
        ("no_reply", "detail = \"extra\""),
        ("late_reply", "code = 0"),
        ("reject", ""),
        ("reject", "detail = 1"),
        ("out_of_limit", "field = \"voltage\""),
        ("out_of_limit", "field = \"voltage\"\nvalue = 40"),
        ("exit", ""),
        ("exit", "code = -1"),
        ("exit", "code = 256"),
        ("exit", "code = \"1\""),
        ("exit", "code = 0\nvalue = \"extra\""),
    ] {
        plans.push(format!("schema = 1\n{}{tail}\n", fault("on", 1, kind)));
    }
    plans.push(format!("schema = 1\n{valid}{valid}"));
    plans.push(format!(
        "schema = 1\n{}field = \"voltage\"\nvalue = \"40 V\"",
        fault("on", 1, "out_of_limit")
    ));
    for (index, plan) in plans.iter().enumerate() {
        let copy = placed(&case, &format!("bad-{index}"), fault_program(), Some(plan));
        let run = run_bounded(&copy, &args, &case, &first_of_a_pass(1).0, PROGRAM);
        assert!(assert_not_served(&run, plan).contains("hbs-sim.exe.faults"));
        assert!(!hbs_simhost::journal_path(&copy).exists());
    }
}

#[test]
fn no_reply_and_late_reply_keep_the_world_effect_and_only_change_reply_order() {
    if supervised(
        "faults::execution::no_reply_and_late_reply_keep_the_world_effect_and_only_change_reply_order",
    ) {
        return;
    }
    let case = case_folder();
    let mut stdin = first_of_a_pass(6).0;
    request(&mut stdin, Method::DeviceInvoke, &call("d1", "output", &[]));
    request(&mut stdin, Method::Shutdown, &Empty {});
    for (kind, expected) in [("no_reply", 7), ("late_reply", 8)] {
        let (run, journal) = run(&case, kind, &fault("on", 1, kind), &stdin);
        assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
        assert!(run.stderr.is_empty());
        let replies = written(&run.stdout);
        assert_eq!(replies.len(), expected);
        assert_eq!(masked_lines(&run.stdout)[..5], first_of_a_pass(5).1);
        let output: Invoked = result(&replies[expected - 2]);
        assert_eq!(output.values[0].1.value.get(), "\"on\"");
        if kind == "late_reply" {
            let on: Invoked = result(&replies[5]);
            assert_eq!(on.outcome, Known::Known(Outcome::Done));
        }
        assert_eq!(
            journal_details(&journal),
            format!("hbs-sim: fault string rpc:6; device.invoke; {kind}\n").as_bytes()
        );
    }
}

#[test]
fn reject_and_out_of_limit_are_device_answers_and_faults_fire_only_once() {
    if supervised(
        "faults::execution::reject_and_out_of_limit_are_device_answers_and_faults_fire_only_once",
    ) {
        return;
    }
    let case = case_folder();
    let faults = format!(
        "{}detail = \"refused\"\n{}field = \"voltage\"\nvalue = \"40000 mV\"\n",
        fault("set", 1, "reject"),
        fault("setpoint", 2, "out_of_limit")
    );
    let mut stdin = first_of_a_pass(5).0;
    request(
        &mut stdin,
        Method::DeviceInvoke,
        &call("d1", "setpoint", &[]),
    );
    request(
        &mut stdin,
        Method::DeviceInvoke,
        &call("d1", "setpoint", &[]),
    );
    let (run, journal) = run(&case, "device-faults", &faults, &stdin);
    assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
    let replies = written(&run.stdout);
    let refused: Invoked = result(&replies[3]);
    assert_eq!(refused.outcome, Known::Known(Outcome::Rejected));
    assert!(refused.values.is_empty());
    for (index, value) in [(4, "\"0\""), (5, "\"40\""), (6, "\"0\"")] {
        let read: Invoked = result(&replies[index]);
        assert_eq!(read.values[0].1.value.get(), value);
        assert_eq!(read.values[0].1.unit.as_deref(), Some("V"));
        assert_eq!(read.values[1].1.value.get(), "\"0\"");
    }
    assert_eq!(journal_details(&journal), run.stderr);
}

#[test]
fn safe_fault_combinations_use_exit_then_no_reply_then_late_reply() {
    if supervised(
        "faults::execution::safe_fault_combinations_use_exit_then_no_reply_then_late_reply",
    ) {
        return;
    }
    let case = case_folder();
    for (index, first, second, winner) in [
        (0, "no_reply", "late_reply", "no_reply"),
        (1, "late_reply", "exit", "exit 71"),
        (2, "no_reply", "exit", "exit 71"),
        (3, "late_reply", "no_reply", "no_reply"),
    ] {
        let mut stdin = first_of_a_pass(2).0;
        request(
            &mut stdin,
            Method::DeviceSafePlan,
            &plan("d1", 1, &["on", "off", "on"]),
        );
        request(&mut stdin, Method::DeviceSafe, &safe());
        request(&mut stdin, Method::DeviceInvoke, &call("d1", "output", &[]));
        request(&mut stdin, Method::Shutdown, &Empty {});
        let faults = format!(
            "{}{}{}",
            fault("on", 1, first),
            fault("off", 1, second),
            if second == "exit" { "code = 71\n" } else { "" }
        );
        let (run, journal) = run(&case, &format!("combination-{index}"), &faults, &stdin);
        assert_eq!(
            run.exit_code,
            Some(if second == "exit" { 71 } else { 0 }),
            "{}",
            stderr(&run)
        );
        assert!(run.stderr.is_empty());
        assert!(
            String::from_utf8(journal_details(&journal))
                .unwrap()
                .ends_with(&format!("; device.safe; {winner}\n"))
        );
        let replies = written(&run.stdout);
        assert_eq!(replies.len(), if second == "exit" { 3 } else { 5 });
        if second != "exit" {
            let read: Invoked = result(&replies[3]);
            assert_eq!(
                read.values[0].1.value.get(),
                "\"on\"",
                "items after NoReply still run"
            );
        }
    }
}

#[test]
fn eof_discards_held_replies_and_ignores_host_faults_during_safety() {
    if supervised(
        "faults::execution::eof_discards_held_replies_and_ignores_host_faults_during_safety",
    ) {
        return;
    }
    let case = case_folder();
    for (index, held) in ["no_reply", "late_reply"].iter().enumerate() {
        let mut stdin = first_of_a_pass(2).0;
        let mut stored = plan("d1", 1, &["off"]);
        stored.plan[0].delay_ms = u64::MAX;
        stored.plan[0].grace_ms = u64::MAX;
        request(&mut stdin, Method::DeviceSafePlan, &stored);
        request(&mut stdin, Method::DeviceInvoke, &call("d1", "on", &[]));
        let faults = format!(
            "{}{}code = 72\n{}",
            fault("on", 1, held),
            fault("off", 1, "exit"),
            fault("output", 1, "no_reply")
        );
        let (run, journal) = run(&case, &format!("eof-{index}"), &faults, &stdin);
        assert_eq!(run.exit_code, Some(0), "{}", stderr(&run));
        assert_eq!(written(&run.stdout).len(), 3);
        let expected =
            b"hbs-sim: eof-safe d1 1 off commanded; output: output=off\nhbs-sim: eof-safe end\n";
        assert_eq!(run.stderr, expected);
        assert!(journal.ends_with(expected));
    }
}

#[test]
fn safe_failures_carry_the_same_reason_in_the_reply_and_eof_line() {
    if supervised(
        "faults::execution::safe_failures_carry_the_same_reason_in_the_reply_and_eof_line",
    ) {
        return;
    }
    let case = case_folder();
    let mut stdin = first_of_a_pass(3).0;
    request(&mut stdin, Method::DeviceSafe, &safe());
    let faults = format!(
        "{}detail = \"no\\r\\nnow\"\n{}detail = \"again\"\n",
        fault("off", 1, "reject"),
        fault("off", 2, "reject")
    );
    let (run, journal) = run(&case, "safe-refused", &faults, &stdin);
    assert_eq!(run.exit_code, Some(0));
    let replies = written(&run.stdout);
    let answer: SafeDone = result(&replies[3]);
    assert!(!answer.channels[0].commanded);
    let reason = answer.channels[0].reason.as_ref().unwrap();
    assert_eq!(reason.kind, Known::Known(SafeReasonKind::DeviceRejected));
    assert_eq!(reason.detail.as_deref(), Some("no\r\nnow"));
    assert_eq!(
        stderr(&run),
        "hbs-sim: eof-safe d1 1 off not commanded (device_rejected): again\nhbs-sim: eof-safe end\n"
    );
    assert_eq!(journal_details(&journal), run.stderr);
}

#[test]
fn eof_reports_unsupported_arguments_and_failed_confirmation_then_continues() {
    if supervised(
        "faults::execution::eof_reports_unsupported_arguments_and_failed_confirmation_then_continues",
    ) {
        return;
    }
    let case = case_folder();
    let mut stdin = first_of_a_pass(2).0;
    request(
        &mut stdin,
        Method::DeviceSafePlan,
        &plan("d1", 1, &["ramp", "set", "off", "kick"]),
    );
    let faults = format!(
        "{}detail = \"unreadable\\r\\nnow\"\n",
        fault("output", 1, "reject")
    );
    let (run, journal) = run(&case, "read-failed", &faults, &stdin);
    assert_eq!(run.exit_code, Some(0));
    let stderr = stderr(&run);
    let lines: Vec<_> = stderr.lines().collect();
    assert_eq!(lines.len(), 5);
    assert!(lines[0].starts_with("hbs-sim: eof-safe d1 1 ramp not commanded (unsupported):"));
    assert!(lines[1].starts_with("hbs-sim: eof-safe d1 2 set not commanded (rejected):"));
    assert_eq!(
        lines[2],
        "hbs-sim: eof-safe d1 3 off commanded; output: not read (unreadable␍␊now)"
    );
    assert_eq!(lines[3], "hbs-sim: eof-safe d1 4 kick commanded");
    assert_eq!(lines[4], "hbs-sim: eof-safe end");
    assert_eq!(journal_details(&journal), run.stderr);
}

#[test]
fn repeated_late_answers_and_direct_exits_are_deterministic_on_the_same_installation() {
    if supervised(
        "faults::execution::repeated_late_answers_and_direct_exits_are_deterministic_on_the_same_installation",
    ) {
        return;
    }
    let case = case_folder();
    let args = store(&case.join("inputs"), &board_a_stage_two());
    let faults = format!(
        "schema = 1\n{}{}",
        fault("on", 1, "late_reply"),
        fault("on", 2, "late_reply")
    );
    let copy = placed(&case, "late-chain", fault_program(), Some(&faults));
    let mut stdin = first_of_a_pass(6).0;
    request(&mut stdin, Method::DeviceInvoke, &call("d1", "on", &[]));
    request(&mut stdin, Method::DeviceInvoke, &call("d1", "output", &[]));
    request(&mut stdin, Method::Shutdown, &Empty {});
    let mut previous: Option<(Bounded, Vec<u8>)> = None;
    for _ in 0..2 {
        assert!(!hbs_simhost::journal_path(&copy).exists());
        let run = run_bounded(&copy, &args, &case, &stdin, PROGRAM);
        assert_eq!(run.exit_code, Some(0));
        assert!(run.stderr.is_empty());
        let lines = written(&run.stdout);
        assert_eq!(lines.len(), 9);
        for index in [5, 6] {
            let reply: Invoked = result(&lines[index]);
            assert!(reply.values.is_empty());
        }
        let read: Invoked = result(&lines[7]);
        assert_eq!(read.values[0].1.value.get(), "\"on\"");
        let journal = fs::read(hbs_simhost::journal_path(&copy)).unwrap();
        if let Some(expected) = &previous {
            assert_eq!(&run, &expected.0);
            assert_eq!(&journal, &expected.1);
        }
        previous = Some((run, journal));
        fs::remove_file(hbs_simhost::journal_path(&copy)).unwrap();
    }
    for code in [0, 255] {
        let (run, journal) = run(
            &case,
            &format!("exit-{code}"),
            &format!("{}code = {code}\n", fault("on", 1, "exit")),
            &first_of_a_pass(6).0,
        );
        assert_eq!(run.exit_code, Some(code));
        assert_eq!(masked_lines(&run.stdout), first_of_a_pass(5).1);
        assert!(run.stderr.is_empty());
        assert_eq!(
            journal_details(&journal),
            format!("hbs-sim: fault string rpc:6; device.invoke; exit {code}\n").as_bytes()
        );
    }
}

/// The frozen trace places set in preparation, off in cleanup, then device.safe.
/// EOF before a following request drops a held reply. With a following request a late
/// reply retains the original ID and payload, while a missing reply never reappears.
#[test]
fn preparation_cleanup_and_final_safety_keep_late_replies_with_their_request() {
    if supervised(
        "faults::execution::preparation_cleanup_and_final_safety_keep_late_replies_with_their_request",
    ) {
        return;
    }
    let case = case_folder();
    for (label, index, member, occurrence, method) in [
        ("prepare", 4, "set", 1, Method::DeviceInvoke),
        ("precondition", 5, "setpoint", 1, Method::DeviceInvoke),
        ("body_read", 7, "current", 1, Method::DeviceInvoke),
        ("cleanup", 34, "off", 1, Method::DeviceInvoke),
        ("final", 35, "off", 2, Method::DeviceSafe),
        ("confirmation", 36, "output", 2, Method::DeviceInvoke),
    ] {
        for kind in ["no_reply", "late_reply"] {
            let plan = fault(member, occurrence, kind);
            for extra in [0, 1] {
                let trace = exchanges("a_pass", transcript("a_pass"));
                let copy = placed(
                    &case,
                    &format!("{label}-{kind}-{extra}"),
                    fault_program(),
                    Some(&format!("schema = 1\n{plan}")),
                );
                let args = store(&copy.parent().unwrap().join("inputs"), &board_a_stage_two());
                let mut peer = hbs_testkit::start_bounded(&copy, &args, &case, &[], PROGRAM);
                for exchange in &trace[..index - 1] {
                    peer.write(&request_lines(std::slice::from_ref(exchange)));
                    assert_eq!(masked_lines(&peer.read_line()), [exchange.reply.raw()]);
                }
                peer.write(&request_lines(&trace[index - 1..index + extra]));
                let ran = peer.finish();
                let journal = fs::read(hbs_simhost::journal_path(&copy)).unwrap();
                let mut expected = reply_lines(&trace[..index + extra]);
                assert_eq!(ran.exit_code, Some(0), "{label}: {}", stderr(&ran));
                if kind == "no_reply" || extra == 0 {
                    expected.remove(index - 1);
                }
                assert_eq!(
                    masked_lines(&ran.stdout),
                    expected,
                    "{label} {kind} {extra}"
                );
                let line = format!(
                    "hbs-sim: fault string rpc:{index}; {}; {kind}",
                    method.as_str()
                );
                assert_eq!(
                    String::from_utf8(journal)
                        .unwrap()
                        .lines()
                        .filter(|l| *l == line)
                        .count(),
                    1
                );
            }
        }
    }
}

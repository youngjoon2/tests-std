//! The sessions of bundle A the simulator answers (`hbs_sim.md` sections 26 and 26.1): the five
//! stage-1 scenario sessions, which are sessions without a subscription and so the same bytes in
//! stage 2 (guarantee 8: a stage-1 type declares no group, rating or event), and `a_sim_faults`,
//! the re-issue of `sim_faults` on the stage-2 `supply@1` (`hbs_wire.md` 21.1). The stage-1
//! `sim_faults` retired here (plan W-5): its `device.subscribe` is a method of bundle B now, and
//! with `params` `{}` it is `rejected` (section 21.2). The input files are stored under their
//! digests as the input store does, `hbs-sim.exe` is launched with `hbs_rpc::connect_device`
//! (`Cooperative`, empty environment) as `hbs.exe` launches it, and every `> ` line is sent as
//! one request with its method and `params`. Each reply, masked with `mask_transcript_line`, is
//! the `< ` line under the request byte for byte. After `shutdown` the simulator exits with
//! code 0, wrote nothing on stderr and sent nothing of its own.
//!
//! The DUT profile is stored under its digest, not under a name of the form `<name>.dut.toml`:
//! the host serves it without the name rule (section 19, step 5).
//!
//! The slips these catch: any byte of any answer (member order, a value's spelling and unit,
//! its origin, the time and clock of a value, the order of the envelope keys, an error object
//! or a code), an answer the twin world gives wrongly (a rule's activation, the setpoint the
//! model starts with), a session that does not end with code 0 after `shutdown`, and a host
//! that cannot start from a profile named by its digest or in an empty environment. In
//! `a_sim_faults` also: the open answer of a twin with groups and ratings, a method of no
//! bundle answered other than `unsupported` without its params read, and a member the type
//! does not declare answered other than `unsupported` (S2-C decisions 39, C20).

use hbs_wire::device::mask_transcript_line;

use crate::support::{
    A_SIM_FAULTS, Input, Simulator, board_a, board_a_foreign, board_a_stage_two, case_folder,
    exchanges, supervised, transcript,
};

fn replay(name: &str, inputs: &[Input]) {
    replay_text(name, transcript(name), inputs);
}

fn replay_text(name: &str, text: &str, inputs: &[Input]) {
    let case = case_folder();
    let mut simulator = Simulator::on(&case, inputs);
    for exchange in exchanges(name, text) {
        let reply = simulator.request(&exchange.method, exchange.params());
        assert_eq!(
            mask_transcript_line(reply.raw()).unwrap(),
            exchange.reply.raw(),
            "{}",
            exchange.context
        );
    }
    let finished = simulator.finish();
    assert_eq!(
        finished.code,
        Some(0),
        "{name}: the exit code after shutdown"
    );
    assert!(
        finished.stderr().is_empty(),
        "{name}: stderr {:?}",
        String::from_utf8_lossy(&finished.stderr())
    );
    assert!(finished.unexpected().is_empty(), "{name}");
}

#[test]
fn pass() {
    if supervised("transcripts::pass") {
        return;
    }
    replay("pass", &board_a());
}

#[test]
fn fail_current() {
    if supervised("transcripts::fail_current") {
        return;
    }
    replay("fail_current", &board_a());
}

#[test]
fn fail_teardown() {
    if supervised("transcripts::fail_teardown") {
        return;
    }
    replay("fail_teardown", &board_a());
}

#[test]
fn foreign_setpoint() {
    if supervised("transcripts::foreign_setpoint") {
        return;
    }
    replay("foreign_setpoint", &board_a_foreign());
}

#[test]
fn no_verdict() {
    if supervised("transcripts::no_verdict") {
        return;
    }
    replay("no_verdict", &board_a());
}

#[test]
fn a_sim_faults() {
    if supervised("transcripts::a_sim_faults") {
        return;
    }
    replay_text("a_sim_faults", A_SIM_FAULTS, &board_a_stage_two());
}

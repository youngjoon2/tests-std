//! The re-issued stage-1 sessions the simulator answers (`hbs_sim.md` 26.1, `hbs_wire.md` 21.3):
//! `a_pass`, `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_no_verdict` and
//! `a_sim_faults`, on the stage-2 `supply.type.toml` and the stage-1 profiles and models. They
//! replace the stage-1 references of `fixtures/s1/transcripts/` here (plan W-5, R-6): the
//! stage-1 handshakes cite the stage-1 type set, and the stage-1 `sim_faults` holds a
//! `device.subscribe`, a method of bundle B that reads its `params` first and is `rejected`
//! (section 21.2). The input files are stored under their digests as the input store does,
//! `hbs-sim.exe` is launched with `hbs_rpc::connect_device` (`Cooperative`, empty environment)
//! as `hbs.exe` launches it, and every `> ` line is sent as one request with its method and
//! `params`. Each reply, masked with `mask_transcript_line`, is the `< ` line under the request
//! byte for byte. After `shutdown` the simulator exits with code 0, wrote nothing on stderr and
//! sent nothing of its own.
//!
//! The DUT profile is stored under its digest, not under a name of the form `<name>.dut.toml`:
//! the host serves it without the name rule (sections 19 and 19.1, step 5).
//!
//! The slips these catch: any byte of any answer (member order, a value's spelling and unit,
//! its origin, the time and clock of a value, the order of the envelope keys, an error object
//! or a code), the open answer of a twin with groups and ratings (the endpoint of `main` on the
//! stage-2 `supply@1`), an answer the twin world gives wrongly (a rule's activation, the
//! setpoint the model starts with), a session that does not end with code 0 after `shutdown`,
//! and a host that cannot start from a profile named by its digest or in an empty environment.
//! In `a_sim_faults` also: a method of no bundle answered other than `unsupported` without its
//! params read, and a member the type does not declare answered other than `unsupported` (S2-C
//! decisions 39, C19 and C20): that session is the reference that keeps "a member the type does
//! not have is `unsupported`" pinned in stage 2.

use hbs_wire::device::mask_transcript_line;

use crate::support::{
    Input, Simulator, board_a_foreign_stage_two, board_a_stage_two, case_folder, exchanges,
    supervised, transcript,
};

fn replay(name: &str, inputs: &[Input]) {
    let case = case_folder();
    let mut simulator = Simulator::on(&case, inputs);
    for exchange in exchanges(name, transcript(name)) {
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
fn a_pass() {
    if supervised("transcripts::a_pass") {
        return;
    }
    replay("a_pass", &board_a_stage_two());
}

#[test]
fn a_fail_current() {
    if supervised("transcripts::a_fail_current") {
        return;
    }
    replay("a_fail_current", &board_a_stage_two());
}

#[test]
fn a_fail_teardown() {
    if supervised("transcripts::a_fail_teardown") {
        return;
    }
    replay("a_fail_teardown", &board_a_stage_two());
}

#[test]
fn a_foreign_setpoint() {
    if supervised("transcripts::a_foreign_setpoint") {
        return;
    }
    replay("a_foreign_setpoint", &board_a_foreign_stage_two());
}

#[test]
fn a_no_verdict() {
    if supervised("transcripts::a_no_verdict") {
        return;
    }
    replay("a_no_verdict", &board_a_stage_two());
}

#[test]
fn a_sim_faults() {
    if supervised("transcripts::a_sim_faults") {
        return;
    }
    replay("a_sim_faults", &board_a_stage_two());
}

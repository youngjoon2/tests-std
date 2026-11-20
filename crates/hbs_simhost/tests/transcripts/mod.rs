//! The six sessions the simulator answers (`hbs_sim.md` section 26): the input files stored
//! under their digests as the input store does, `hbs-sim.exe` launched with
//! `hbs_rpc::connect_device` (`Cooperative`, empty environment) as `hbs.exe` launches it, and
//! every `> ` line sent as one request with its method and `params`. Each reply, masked with
//! `mask_transcript_line`, is the `< ` line under the request byte for byte. After `shutdown`
//! the simulator exits with code 0, wrote nothing on stderr and sent nothing of its own.
//!
//! The DUT profile is stored under its digest, not under a name of the form `<name>.dut.toml`:
//! the host serves it without the name rule (section 19, step 5).
//!
//! The slips these catch: any byte of any answer (member order, a value's spelling and unit,
//! its origin, the time and clock of a value, the order of the envelope keys, an error object
//! or a code), an answer the twin world gives wrongly (a rule's activation, the setpoint the
//! model starts with), a session that does not end with code 0 after `shutdown`, and a host
//! that cannot start from a profile named by its digest or in an empty environment.

use hbs_wire::device::mask_transcript_line;

use crate::support::{
    Input, Simulator, board_a, board_a_foreign, case_folder, exchanges, supervised, transcript,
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
fn sim_faults() {
    if supervised("transcripts::sim_faults") {
        return;
    }
    replay("sim_faults", &board_a());
}

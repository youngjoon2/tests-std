//! The runner's RSP virtual target against replayed drivers (contract change REV-DBG-C, ADR
//! 0068; `hbs_link.md`, "the RSP virtual target"): the four wrong drivers of
//! `fixtures/s14/debugger/` fail each with its own words and the two that keep the rules pass
//! with their notes. The request lines of the transcripts are documents, never compared with
//! the runner's requests: the cases judge the bytes the driver wrote into the tunnel, the bytes
//! the virtual target put into it and the driver's answers.
use super::super::Run;
use super::{name, program, supervised};
use crate::conformance::*;
use crate::{FieldDeclaration, ReadingDeclaration};
use hbs_bench::descriptor::rsp::{
    BreakpointKind, CallOrder, Given, MemoryBlock, ResetServer, RspPeer, VirtualBreakpoint,
    VirtualRegister, VirtualTarget as Declared,
};
use hbs_schema::{Digest, Origin, Spanned, TypeId, UnitTable, ValueType};
use std::{fs, path::Path};

const TWIN: &str = include_str!("../../../../fixtures/s14/debugger/rsp-twin.transcript");
const WRONG_CHECKSUM: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-wrong-checksum.transcript");
const NO_STOP_REPLY: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-no-stop-reply.transcript");
const NO_STOP_REPLY_KEPT: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-no-stop-reply-kept.transcript");
const EOF_NO_HALT: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-eof-no-halt.transcript");
const TRUNCATED_RESEND: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-truncated-resend.transcript");
const TRUNCATED_KEPT: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-truncated-kept.transcript");
const BAD_CHECKSUM_ACKED: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-bad-checksum-acked.transcript");
const BAD_CHECKSUM_TAKEN: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-bad-checksum-taken.transcript");
const BLOCKED_CONSOLE_WRONG: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-blocked-console-wrong.transcript");
const SAFE_EXPLICIT: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-safe-explicit.transcript");
const TWIN_WRONG_STATE: &str =
    include_str!("../../../../fixtures/s14/debugger/rsp-twin-wrong-state.transcript");

/// A value at any range: the runner keeps no range of the declaration.
fn spanned<T>(value: T) -> Spanned<T> {
    Spanned {
        value,
        range: hbs_bench::fixtures::descriptor_relay8().range,
    }
}

/// The hand pack's virtual target and order (`fixtures/s14/debugger/pack/pack.toml`), written
/// by hand.
fn peer() -> RspPeer {
    let none = spanned(()).range;
    let names = |list: &[&str]| list.iter().map(|text| spanned(name(text))).collect();
    let mut bytes = vec![1, 2, 3, 4, 5, 6, 7, 8];
    bytes.resize(24, 0);
    RspPeer {
        range: none,
        framing: none,
        identify: none,
        settings: Vec::new(),
        target: Vec::new(),
        given: Given {
            range: none,
            settings: Vec::new(),
            target: Vec::new(),
            inputs: Vec::new(),
        },
        order: CallOrder {
            range: none,
            declarations: names(&["connect", "disconnect", "halt", "go", "wait_halt"]),
            declarations_range: none,
            prime: vec![
                (spanned(name("halt")), names(&["connect", "go"])),
                (spanned(name("disconnect")), names(&["connect"])),
            ],
            prime_range: none,
        },
        virtual_target: Declared {
            range: none,
            memory: vec![MemoryBlock {
                range: none,
                first: spanned(0x1000),
                bytes: spanned(bytes),
                writable: spanned(true),
            }],
            registers: vec![
                VirtualRegister {
                    range: none,
                    number: spanned(2),
                    bytes: spanned(2),
                    value: spanned(0x0102),
                    writable: spanned(true),
                    expedite: spanned(false),
                },
                VirtualRegister {
                    range: none,
                    number: spanned(7),
                    bytes: spanned(4),
                    value: spanned(0x1000),
                    writable: spanned(false),
                    expedite: spanned(true),
                },
            ],
            breakpoint: Some(VirtualBreakpoint {
                range: none,
                kind: spanned(BreakpointKind::Hardware),
                size: spanned(2),
            }),
            reset: Some(spanned(ResetServer::PyOcd)),
        },
    }
}

/// The verbs and the state reading of `debugger@1` these cases call, as the host projects
/// them (`packs/std/types/debugger.type.toml`).
fn debugger() -> TypeCase {
    let empty = ReadingDeclaration {
        fields: Vec::new(),
        origin: Origin::Acknowledged,
        aggregate: false,
    };
    let verb = |text: &str, confirmed: bool| Verb {
        name: name(text),
        group: None,
        params: Vec::new(),
        output: empty.clone(),
        confirmed_by: confirmed.then(|| name("state")),
    };
    TypeCase {
        id: TypeId::parse("debugger@1").unwrap(),
        per_channel: false,
        groups: Vec::new(),
        verbs: vec![
            verb("connect", true),
            verb("disconnect", true),
            verb("halt", true),
            verb("go", true),
            verb("wait_halt", false),
        ],
        readings: vec![Reading {
            name: name("state"),
            group: None,
            params: Vec::new(),
            event: false,
            output: ReadingDeclaration {
                fields: vec![FieldDeclaration {
                    name: name("state"),
                    value_type: ValueType::Enum(
                        ["running", "halted", "disconnected", "unknown"]
                            .into_iter()
                            .map(name)
                            .collect(),
                    ),
                }],
                origin: Origin::Measured,
                aggregate: false,
            },
        }],
        streams: Vec::new(),
        safe: vec![
            SafePosition {
                position: Some(name("leave")),
                verb: None,
            },
            SafePosition {
                position: Some(name("halt")),
                verb: Some(name("halt")),
            },
            SafePosition {
                position: Some(name("disconnect")),
                verb: Some(name("disconnect")),
            },
        ],
        twin_roles: vec![name("r0_0")],
    }
}

/// A request for a replayed RSP driver `driver` and the replayed twin, in the case folder's
/// subfolder `label` (each replay peer writes its own journal).
fn rsp_request(label: &str, driver: &str) -> ConformanceRequest {
    rsp_request_with(label, driver, TWIN)
}

/// [`rsp_request`] with the replayed twin `twin`.
fn rsp_request_with(label: &str, driver: &str, twin: &str) -> ConformanceRequest {
    let folder = std::env::current_dir().unwrap().join(label);
    fs::create_dir_all(&folder).unwrap();
    let folder: &Path = &folder;
    let kind = debugger();
    let digest = Digest::new(&format!("sha256:{}", "0".repeat(64))).unwrap();
    let key = ConformanceKey {
        pack: hbs_schema::TypeName::new("example.rsp_debugger").unwrap(),
        version: hbs_bench::Version::parse("1.0.0").unwrap(),
        pack_digest: digest.clone(),
        driver: hbs_schema::TypeName::new("example.rsp_debugger").unwrap(),
    };
    let vectors = required_vectors(std::slice::from_ref(&kind), &key.driver).unwrap();
    ConformanceRequest {
        executable: program(folder, "driver.exe", driver),
        pack_dir: folder.to_path_buf(),
        program: DriverProgram::Executable(Vec::new()),
        key,
        peer: TestPeer::Rsp(Box::new(RspTarget {
            peer: peer(),
            settings: Vec::new(),
            target: Vec::new(),
            inputs: Vec::new(),
            blocking: Some(name("wait_halt")),
        })),
        vectors,
        declarations: Declarations {
            types: vec![kind],
            settings: Vec::new(),
            target: Vec::new(),
            units: UnitTable::product(),
            twin: TwinSource {
                executable: program(folder, "twin.exe", twin),
                registry_digest: digest.clone(),
                inputs: vec![
                    TwinInput {
                        kind: TwinInputKind::Type,
                        digest: digest.clone(),
                        path: folder.join("type.toml"),
                    },
                    TwinInput {
                        kind: TwinInputKind::Dut,
                        digest,
                        path: folder.join("dut.toml"),
                    },
                ],
            },
        },
    }
}

/// The run of one case: handshake and open of a fresh run at the safe position `position`.
fn opened(request: &ConformanceRequest, position: usize) -> Run<'_> {
    let mut run = Run::new(
        request,
        &request.vectors[0],
        &request.declarations.types[0],
        position,
    )
    .unwrap();
    run.handshake(1).unwrap();
    run.open().unwrap();
    run
}

fn ended(mut run: Run<'_>) {
    run.driver.cleanup().unwrap();
    run.twin.as_mut().unwrap().cleanup().unwrap();
}

fn notes(run: &Run<'_>) -> Vec<String> {
    run.notes
        .iter()
        .map(|note| note.text.english.clone())
        .collect()
}

fn unhex(text: &str) -> Vec<u8> {
    super::super::super::peer_frame::unhex(text).unwrap()
}

#[test]
fn a_driver_packet_with_a_wrong_checksum_is_the_peers_refusal() {
    // Mutation: the virtual target takes a packet whose checksum is not the sum of its
    // transmitted bytes, or the runner does not end the call with the peer's refusal.
    if supervised(
        "conformance::runner::tests::rsp::a_driver_packet_with_a_wrong_checksum_is_the_peers_refusal",
    ) {
        return;
    }
    let request = rsp_request("checksum", WRONG_CHECKSUM);
    let mut run = opened(&request, 0);
    let refused = run
        .invoke(hbs_engine::CallKind::Verb, &name("connect"), &[], 0)
        .unwrap_err()
        .english;
    assert!(
        refused
            .contains("peer: RSP packet checksum 3e is not 3f, the sum of its transmitted bytes"),
        "{refused}"
    );
    ended(run);
}

#[test]
fn a_halt_without_a_stop_reply_must_stay_unconfirmed() {
    // Mutation: the runner leaves the case out, lets a driver pass that takes the
    // acknowledgment or its own interrupt for the stop (done, and halted read back), or fails a
    // driver that keeps the halt unconfirmed (outcome_unknown, then a state that is not halted).
    if supervised(
        "conformance::runner::tests::rsp::a_halt_without_a_stop_reply_must_stay_unconfirmed",
    ) {
        return;
    }
    let request = rsp_request("confirmed", NO_STOP_REPLY);
    let mut run = opened(&request, 0);
    let confirmed = run.no_stop_reply().unwrap_err().english;
    assert!(
        confirmed.starts_with(
            "a stop was confirmed without a stop reply (an acknowledgment is transport evidence)"
        ),
        "{confirmed}"
    );
    assert!(!notes(&run).iter().any(|note| note.starts_with("RSP halt")));
    ended(run);
    let request = rsp_request("kept", NO_STOP_REPLY_KEPT);
    let mut run = opened(&request, 0);
    let reads = run.driver.reads.len();
    assert_eq!(run.no_stop_reply(), Ok(()));
    // The target answered the connect and the go, and nothing for the interrupt.
    assert_eq!(
        run.driver.reads[reads..],
        [
            unhex("2b2454303530373a30303130303030303b233136"),
            unhex("2b")
        ]
    );
    assert!(
        notes(&run).contains(&"RSP halt without a stop reply: not confirmed".to_owned()),
        "{:?}",
        notes(&run)
    );
    ended(run);
}

#[test]
fn eof_without_the_saved_halt_fails_on_the_safe_bytes() {
    // Mutation: the runner expects no interrupt of a running target at EOF (an RSP driver that
    // ends without its saved halt would pass), or takes the bytes of the target's answer.
    if supervised(
        "conformance::runner::tests::rsp::eof_without_the_saved_halt_fails_on_the_safe_bytes",
    ) {
        return;
    }
    let request = rsp_request("eof", EOF_NO_HALT);
    let mut run = opened(&request, 1);
    run.prime_safety().unwrap();
    run.declared_plan(1, 0).unwrap();
    let failure = run.eof_case(false, false).unwrap_err().english;
    assert!(
        failure.starts_with("saved safe bytes/order differ at ep1/ep1: expected 03, actual "),
        "{failure}"
    );
    run.twin.as_mut().unwrap().cleanup().unwrap();
}

#[test]
fn a_truncated_reply_must_end_unknown_without_the_request_written_again() {
    // Mutation: the wrong answer is made from anything but the held reply, the runner waits
    // out a resent request instead of failing it, or fails a driver that answers
    // outcome_unknown with the raw reply packet and writes nothing more.
    if supervised(
        "conformance::runner::tests::rsp::a_truncated_reply_must_end_unknown_without_the_request_written_again",
    ) {
        return;
    }
    let state = debugger().readings.remove(0);
    let request = rsp_request("kept", TRUNCATED_KEPT);
    let mut run = opened(&request, 0);
    let reads = run.driver.reads.len();
    assert_eq!(run.fault(&state, "malformed"), Ok(()));
    assert_eq!(
        run.driver.reads[reads..],
        [unhex("2b2454303530373a30303130303030303b2331")]
    );
    assert!(
        notes(&run)
            .iter()
            .any(|note| note.starts_with("Truncated RSP reply")),
        "{:?}",
        notes(&run)
    );
    ended(run);
    let request = rsp_request("resend", TRUNCATED_RESEND);
    let mut run = opened(&request, 0);
    assert_eq!(
        run.fault(&state, "malformed").map_err(|why| why.english),
        Err("malformed resent the byte request".to_owned())
    );
    ended(run);
}

#[test]
fn a_reply_with_a_wrong_checksum_must_be_neither_acknowledged_nor_taken() {
    // Mutation (review F2): the runner lets a driver pass that acknowledges the reply with a
    // wrong checksum while the call is outstanding, or that takes its value (done, halted).
    if supervised(
        "conformance::runner::tests::rsp::a_reply_with_a_wrong_checksum_must_be_neither_acknowledged_nor_taken",
    ) {
        return;
    }
    let state = debugger().readings.remove(0);
    let request = rsp_request("acked", BAD_CHECKSUM_ACKED);
    let mut run = opened(&request, 0);
    let reads = run.driver.reads.len();
    let acked = run.fault(&state, "bad_checksum").unwrap_err().english;
    assert_eq!(
        acked,
        "an RSP reply with a wrong checksum was acknowledged or its value taken: 2b"
    );
    // The wrong answer is the held stop reply with its last checksum digit changed.
    assert_eq!(
        run.driver.reads[reads..],
        [unhex("2b2454303530373a30303130303030303b233137")]
    );
    ended(run);
    let request = rsp_request("taken", BAD_CHECKSUM_TAKEN);
    let mut run = opened(&request, 0);
    let taken = run.fault(&state, "bad_checksum").unwrap_err().english;
    // The failure carries the wrong driver's whole answer: its last scripted reply line (done).
    let answer = BAD_CHECKSUM_TAKEN
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("< "))
        .unwrap();
    assert!(
        taken.starts_with(
            "an RSP reply with a wrong checksum was acknowledged or its value taken: "
        ) && taken.contains(answer),
        "{taken}"
    );
    assert!(
        !notes(&run)
            .iter()
            .any(|note| note.starts_with("RSP reply with a wrong checksum"))
    );
    ended(run);
}

#[test]
fn a_blocked_call_must_acknowledge_the_running_targets_console_output() {
    // Mutation (review F2): the runner takes any write of the blocked call on a running target
    // as the proof that the call reads the tunnel, so a driver that answers the console output
    // with something else (here the interrupt) reaches EOF unnoticed. A packet in its place is
    // the virtual target's own refusal (acknowledgment).
    if supervised(
        "conformance::runner::tests::rsp::a_blocked_call_must_acknowledge_the_running_targets_console_output",
    ) {
        return;
    }
    let request = rsp_request("console", BLOCKED_CONSOLE_WRONG);
    let mut run = opened(&request, 1);
    run.prime_safety().unwrap();
    run.declared_plan(1, 0).unwrap();
    let wrong = run.eof_case(true, false).unwrap_err().english;
    assert_eq!(
        wrong,
        "the blocked call on a running target wrote 03 for the target's console output, not its acknowledgment"
    );
    ended(run);
}

#[test]
fn a_run_state_that_differs_from_the_twin_fails_the_model_observation() {
    // Mutation (review F2): the runner leaves the model observation out after the safety, or
    // compares the virtual target with the driver's reading instead of the independent twin.
    if supervised(
        "conformance::runner::tests::rsp::a_run_state_that_differs_from_the_twin_fails_the_model_observation",
    ) {
        return;
    }
    let request = rsp_request_with("observed", SAFE_EXPLICIT, TWIN_WRONG_STATE);
    let mut run = opened(&request, 1);
    run.prime_safety().unwrap();
    run.declared_plan(1, 0).unwrap();
    let differs = run.safe().unwrap_err().english;
    assert!(
        differs.starts_with("EOF state differs from independent twin at state: expected ")
            && differs.ends_with(", virtual target halted"),
        "{differs}"
    );
    ended(run);
}

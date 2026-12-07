#![cfg(test)]
//! The RSP virtual target against the hand cases of contract change REV-DBG-C
//! (`fixtures/s14/debugger/rsp-peer.cases`, `rsp-safety.cases`; `conformance.md`, "RSP virtual
//! target"). The declared target is written here by hand from the comment of the cases (the
//! hand pack's `[virtual_target]`), never decoded by the code under test.
use super::*;
use hbs_bench::descriptor::rsp::{
    MemoryBlock, VirtualBreakpoint, VirtualRegister, VirtualTarget as Declared,
};
use hbs_schema::Spanned;

const CASES: &str = include_str!("../../../../fixtures/s14/debugger/rsp-peer.cases");
const SAFETY: &str = include_str!("../../../../fixtures/s14/debugger/rsp-safety.cases");
/// The head of a note of a packet outside the list, in English and in Korean (`conformance.md`).
const OUTSIDE: (&str, &str) = (
    "RSP packet outside the virtual target's list answered empty: ",
    "가상 타깃의 목록 밖 RSP 패킷에 빈 답을 했다: ",
);

/// A value at any range: the virtual target keeps no range of its declaration (the crate has
/// no `hbs_text` of its own, so the range of a hand fixture stands in).
fn spanned<T>(value: T) -> Spanned<T> {
    Spanned {
        value,
        range: hbs_bench::fixtures::descriptor_relay8().range,
    }
}

/// The virtual target of `fixtures/s14/debugger/pack/pack.toml`: memory 0x1000..0x1017
/// writable (01 … 08, then sixteen 00), register 2 of 2 bytes 0x0102 writable, register 7 of 4
/// bytes 0x1000 read-only and expedited, a hardware breakpoint of size 2, pyOCD.
fn declared() -> Declared {
    let none = spanned(()).range;
    let mut bytes = vec![1, 2, 3, 4, 5, 6, 7, 8];
    bytes.resize(24, 0);
    Declared {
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
    }
}

fn unhex(field: &str) -> Vec<u8> {
    if field.is_empty() {
        return Vec::new();
    }
    field
        .split(' ')
        .map(|pair| u8::from_str_radix(pair, 16).unwrap())
        .collect()
}

fn state(word: &str) -> RunState {
    match word {
        "halted" => RunState::Halted,
        "running" => RunState::Running,
        "detached" => RunState::Detached,
        other => panic!("{other}"),
    }
}

#[test]
fn the_virtual_target_answers_each_hand_case_line_by_line() {
    // Mutations caught, among others: a checksum over the unescaped body or of the wrong
    // bytes, a reply without the leading acknowledgment, the register bytes in the wrong
    // order or the stop reply without the expedited register, a write to a read-only register
    // or past a block taken, a breakpoint of another kind or size taken, an empty reply noted
    // for a declared kind, the interrupt of a halted target answered at once instead of on the
    // next resume, `-` not answered by the last packet, a pyOCD command of OpenOCD taken, a
    // refusal for the wrong cause or none, a note missing for a packet outside the list.
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-rsp-peer-cases 1"));
    let mut target = None;
    let (mut exchanges, mut notes, mut refusals, mut observations) = (0, 0, 0, 0);
    for line in lines.filter(|line| !line.starts_with('#')) {
        let fields = line.split('|').collect::<Vec<_>>();
        match fields.as_slice() {
            ["fresh"] => target = Some(VirtualTarget::new(&declared())),
            [kind @ ("exchange" | "note"), received, sent, after, _source] => {
                let target = target.as_mut().unwrap();
                let answer = target.receive(&unhex(received)).unwrap();
                assert_eq!(answer.unwrap_or_default(), unhex(sent), "{line}");
                assert_eq!(target.run_state(), state(after), "{line}");
                let taken = target.take_notes();
                if *kind == "note" {
                    assert_eq!(taken.len(), 1, "{line}");
                    assert!(
                        taken[0].english.starts_with(OUTSIDE.0)
                            && taken[0].korean.starts_with(OUTSIDE.1),
                        "{taken:?}"
                    );
                    notes += 1;
                } else {
                    assert!(taken.is_empty(), "{line}: {taken:?}");
                    exchanges += 1;
                }
            }
            ["refused", received, cause] => {
                let refused = target
                    .take()
                    .unwrap()
                    .receive(&unhex(received))
                    .unwrap_err();
                assert_eq!(refused.word, *cause, "{line}: {:?}", refused.text);
                // The words in the console language this process has (English, or Korean when
                // another test of the process selected it).
                assert!(
                    refused.text.english.starts_with("peer: ")
                        && refused.text.korean.starts_with("상대: "),
                    "{:?}",
                    refused.text
                );
                refusals += 1;
            }
            ["observe", run, word] => {
                let target = target.as_ref().unwrap();
                assert_eq!(target.run_state(), state(run), "{line}");
                assert_eq!(target.run_state().word(), *word, "{line}");
                observations += 1;
            }
            _ => panic!("{line}"),
        }
    }
    assert_eq!((exchanges, notes, refusals, observations), (72, 2, 7, 3));
}

#[test]
fn a_note_names_the_unescaped_body_and_a_new_connection_halts_the_target() {
    // Mutation: the note shows the transmitted escape instead of the body, a nonprintable byte
    // unquoted, or a new open keeps a running target, a waiting interrupt or a reply waiting
    // for its acknowledgment.
    let mut target = VirtualTarget::new(&declared());
    target
        .receive(&unhex("24 58 31 30 30 30 2c 31 3a 7d 03 23 33 30"))
        .unwrap();
    let notes = target.take_notes();
    assert!(
        matches!(notes.as_slice(), [note] if note.english == format!("{}X1000,1:#", OUTSIDE.0)
            && note.korean == format!("{}X1000,1:#", OUTSIDE.1)),
        "{notes:?}"
    );
    target.receive(b"+$c#63").unwrap();
    assert_eq!(target.run_state(), RunState::Running);
    target.opened();
    assert_eq!(target.run_state(), RunState::Halted);
    // A reply left unacknowledged before the open does not refuse the first packet after it.
    target.receive(b"$?#3f").unwrap();
    target.opened();
    assert_eq!(
        target.receive(b"$?#3f").unwrap().unwrap(),
        b"+$T0507:00100000;#16"
    );
    assert_eq!(printable(&[b'a', 3, 0x7f]), "a\\x03\\x7f");
}

#[test]
fn a_kept_reply_waits_for_no_acknowledgment_and_withheld_stops_leave_the_target_running() {
    // Mutation: a reply the runner held refuses the driver's next packet (the lost reply of a
    // blocked query before the disconnect of EOF), or the interrupt halts the target while its
    // stops are withheld (no_stop_reply).
    let mut target = VirtualTarget::new(&declared());
    assert!(target.receive(b"$?#3f").unwrap().is_some());
    target.kept();
    assert_eq!(target.receive(b"$D#44").unwrap().unwrap(), b"+$OK#9a");
    assert_eq!(target.run_state(), RunState::Detached);
    let mut target = VirtualTarget::new(&declared());
    target.receive(b"$c#63").unwrap();
    target.withhold_stops();
    assert_eq!(target.receive(&[3]).unwrap(), None);
    assert_eq!(target.run_state(), RunState::Running);
}

#[test]
fn the_safety_bytes_and_end_states_are_the_hand_safety_cases() {
    // Mutations caught: the interrupt expected of a halted target or the detach of a running
    // one, the acknowledgment of the target's answer expected after EOF (or left out of the
    // explicit safety), an end state or twin word other than the hand ones, the lost reply of
    // a blocked query refusing the detach after it.
    let mut lines = SAFETY.lines();
    assert_eq!(lines.next(), Some("hbs-rsp-safety-cases 1"));
    let mut seen = 0;
    for line in lines.filter(|line| !line.starts_with('#')) {
        let [vector, position, prime, blocked, written, end, word] =
            line.split('|').collect::<Vec<_>>()[..]
        else {
            panic!("{line}")
        };
        let mut target = VirtualTarget::new(&declared());
        // The driver's bytes of each primed verb as the hand byte vector writes them.
        for verb in prime.split(' ') {
            let bytes: &[u8] = match verb {
                "connect" => b"$?#3f",
                "go" => b"$c#63",
                other => panic!("{other}"),
            };
            target.receive(bytes).unwrap();
            if verb == "connect" {
                target.receive(b"+").unwrap();
            }
        }
        if let Some(query) = blocked.strip_prefix("wait_halt ") {
            assert!(target.receive(&unhex(query)).unwrap().is_some(), "{line}");
            target.kept();
        }
        let explicit = vector == "safe_explicit";
        let expected = target.safe_bytes(position, explicit).unwrap();
        assert_eq!(expected, unhex(written), "{line}");
        // The target takes the bytes; its answers reach the driver in the explicit case only.
        let without_ack = if explicit {
            &expected[..expected.len() - 1]
        } else {
            &expected[..]
        };
        target.receive(without_ack).unwrap();
        if explicit {
            target.receive(b"+").unwrap();
        } else {
            target.kept();
        }
        assert_eq!(target.run_state().as_str(), end, "{line}");
        assert_eq!(target.run_state().word(), word, "{line}");
        seen += 1;
    }
    assert_eq!(seen, 8);
    // A disconnect on a target that is not halted has no safe bytes (ADR 0068, decision 5).
    let mut running = VirtualTarget::new(&declared());
    running.receive(b"$c#63").unwrap();
    assert!(running.safe_bytes("disconnect", false).is_err());
    assert!(
        VirtualTarget::new(&declared())
            .safe_bytes("halt", false)
            .is_err()
    );
}

#[test]
fn a_running_target_sends_one_console_output_packet_that_waits_for_its_acknowledgment() {
    // Mutation: the barrier of a blocked call is sent by a halted target, framed with another
    // checksum, or leaves no acknowledgment due (the driver's `+` would prove nothing).
    let mut target = VirtualTarget::new(&declared());
    assert_eq!(target.console(), None);
    target.receive(b"$c#63").unwrap();
    assert_eq!(
        target.console().unwrap(),
        b"$O68627320636f6e666f726d616e63650a#03"
    );
    // The interrupt is no packet: the stop reply comes; the next packet needs the `+` first.
    assert!(target.receive(&[3]).unwrap().is_some());
    assert_eq!(target.receive(b"$?#3f").unwrap_err().word, "acknowledgment");
}

#[test]
fn a_raw_hash_after_the_escape_ends_the_packet_inside_its_escape() {
    // Mutation (review F5): the target takes a raw `#` after `}` as an escaped body byte and
    // reads on, so a driver that does not escape `#` passes whenever its checksum is right.
    // `$X}#d5` carries the sum of `X}` (0xd5); the packet ends at that `#`, inside the escape.
    let mut target = VirtualTarget::new(&declared());
    let refused = target.receive(b"$X}#d5").unwrap_err();
    assert_eq!(refused.word, "checksum", "{:?}", refused.text);
    // The escaped form `}` 0x03 is a body byte `#`.
    let mut target = VirtualTarget::new(&declared());
    assert!(target.receive(b"$X}\x03#d8").unwrap().is_some());
}

#[test]
fn frames_escape_and_sum_the_transmitted_bytes() {
    // Mutation: the checksum of the unescaped body, an escape left out, upper-case digits.
    assert_eq!(frame(b"?"), b"$?#3f");
    assert_eq!(frame(b"a#b"), b"$a}\x03b#43");
}

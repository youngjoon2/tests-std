//! The property of 3.4.4 (description document, section 16.15): for random interleavings of
//! `Stream` inputs between the effects of a run, an event `never` line passes only when the
//! watermark reached `je` and no gap and no item not understood came after its barrier.
//!
//! The run is a window of 1 s after a stimulus, with `never uart.line contains "PANIC"` and a
//! polled line beside it. A list of choices decides, before each answer, which messages come
//! (none to three: their `seq` step, their items, which never match, their watermark and its
//! clock, the instant they carry), whether a wait is answered early at the last message's
//! instant (V5), and whether a read is answered late, past `je`. The checker reads the record
//! alone: the `mark` line that armed the line, the `event` lines after it, the verdict line.

use std::cell::RefCell;
use std::rc::Rc;

use hbs_engine::{Input, ItemIn};
use hbs_record::{EventBody, LineThrough, StreamItemLine};
use hbs_schema::{ClockName, InconclusiveReason, Nanos, Verdict};
use proptest::prelude::*;
use proptest::test_runner::Config;

use super::streams::{line, message};
use super::{Case, MS};
use crate::harness::{Asked, Feed, Hooked};

/// The end of the judging interval, in ns.
const JE: u64 = 1000 * MS;

const TEXT: &str = "uses console uart\nuses supply main\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 1 s\n      never uart.line contains \"PANIC\"\n      always main.output == off\n";

/// The choices, taken one at a time; when they run out every choice is the plain one.
struct Choices {
    bytes: Vec<u8>,
    next: usize,
    seq: u64,
}

impl Choices {
    fn take(&mut self) -> u8 {
        let byte = self.bytes.get(self.next).copied().unwrap_or(0);
        self.next += 1;
        byte
    }

    /// The messages handed over at instants from `from` to `to` ns, in order, and the last
    /// instant one carried.
    fn messages(&mut self, from: u64, to: u64) -> (Vec<Input>, Option<u64>) {
        let count = self.take() % 4;
        let mut out = Vec::new();
        let mut at = from;
        for _ in 0..count {
            let choice = self.take();
            if to > at {
                at += u64::from(self.take()) * (to - at) / 255;
            }
            self.seq += if choice & 0b111 == 0 { 2 } else { 1 };
            let items = match (choice >> 3) & 0b11 {
                0 => Vec::new(),
                1 => vec![ItemIn::Raw("42".to_owned())],
                _ => vec![line("ok", at / MS)],
            };
            let ahead = u64::from(self.take() % 3) * 600 * MS;
            let through = match (choice >> 5) & 0b11 {
                0 => None,
                1 => Some(LineThrough::Understood {
                    ns: Nanos(at + ahead),
                    clock: ClockName::Adapter,
                }),
                _ => Some(LineThrough::Understood {
                    ns: Nanos(at + ahead),
                    clock: ClockName::Virtual,
                }),
            };
            let Input::Stream { stream, batch, .. } = message(1, self.seq, 0, items, through)
            else {
                continue;
            };
            out.push(Input::Stream {
                stream,
                batch,
                at: Nanos(at),
            });
        }
        let last = (!out.is_empty()).then_some(at);
        (out, last)
    }
}

/// What the record says of the `never` line: its verdict and watermark, and whether a gap of
/// `seq` or an item not understood came on its stream after the barrier that armed it and
/// before it was decided.
fn read_back(lines: &[EventBody]) -> (Verdict, Option<Nanos>, bool, bool) {
    let mut previous = 0;
    let mut mark_seq = None;
    let mut gap = false;
    let mut raw = false;
    for body in lines {
        match body {
            EventBody::Mark(mark) => mark_seq = mark.mark_seq,
            EventBody::Stream(event) => {
                if let Some(armed) = mark_seq {
                    gap |= event.seq != previous + 1;
                    raw |= event.seq > armed
                        && event
                            .items
                            .iter()
                            .any(|item| matches!(item, StreamItemLine::Raw(_)));
                }
                previous = event.seq;
            }
            EventBody::Verdict(verdict) if verdict.mode == hbs_record::Mode::Never => {
                return (verdict.verdict, verdict.through, gap, raw);
            }
            _ => {}
        }
    }
    panic!("no never line: {lines:#?}");
}

fn run(bytes: Vec<u8>) -> Vec<EventBody> {
    let choices = Rc::new(RefCell::new(Choices {
        bytes,
        next: 0,
        seq: 0,
    }));
    let feeding = Rc::clone(&choices);
    let late = Rc::clone(&choices);
    Case::ecu(&[TEXT])
        .hook(move |call, now| {
            if call.member.as_str() == "output" && late.borrow_mut().take() % 5 == 4 {
                Hooked::Late(now.0 + 150 * MS)
            } else {
                Hooked::Twin
            }
        })
        .feed(move |asked, now| {
            let mut choices = feeding.borrow_mut();
            match asked {
                Asked::Mark(_) | Asked::Call(_) => {
                    let (messages, _) = choices.messages(now.0, now.0);
                    Feed {
                        messages,
                        answer: None,
                    }
                }
                Asked::Wait(at) => {
                    let (messages, last) = choices.messages(now.0, at.0);
                    let early =
                        last.filter(|last| *last < at.0 && choices.take().is_multiple_of(2));
                    Feed {
                        messages,
                        answer: early.map(|last| Input::TimeReached { now: Nanos(last) }),
                    }
                }
                _ => Feed::default(),
            }
        })
        .run()
        .lines
}

proptest! {
    #![proptest_config(Config {
        cases: 256,
        failure_persistence: None,
        ..Config::default()
    })]

    /// The `never` line, which no item matches, passes exactly when its watermark reached `je`
    /// and no gap and no item not understood came after its barrier; otherwise it is
    /// inconclusive, and never fails. Catches: a pass without the watermark, over a gap, over a
    /// raw item; a watermark of another clock counted; an inconclusive over complete coverage.
    #[test]
    fn a_never_passes_only_on_complete_coverage(bytes in prop::collection::vec(any::<u8>(), 0..160)) {
        let lines = run(bytes);
        let (verdict, through, gap, raw) = read_back(&lines);
        let covered = through.is_some_and(|through| through.0 >= JE) && !gap && !raw;
        if covered {
            prop_assert_eq!(verdict, Verdict::Pass);
        } else {
            prop_assert!(
                matches!(
                    verdict,
                    Verdict::Inconclusive(
                        InconclusiveReason::ObservationGap | InconclusiveReason::NoSample
                    )
                ),
                "{:?}",
                verdict
            );
        }
    }
}

/// The two answers the property allows are both reached by the choices: without a message the
/// watermark reaches `je` and the line passes; a message numbered 2 right after the barrier is
/// a gap, and the line is inconclusive. Catches: a property that never sees one of its sides.
#[test]
fn the_property_meets_a_pass_and_a_gap() {
    let (verdict, through, gap, raw) = read_back(&run(Vec::new()));
    assert_eq!(
        (verdict, through, gap, raw),
        (Verdict::Pass, Some(Nanos(JE)), false, false)
    );
    let (verdict, _, gap, _) = read_back(&run(vec![0, 1, 0, 0]));
    assert_eq!(
        (verdict, gap),
        (
            Verdict::Inconclusive(InconclusiveReason::ObservationGap),
            true
        )
    );
}

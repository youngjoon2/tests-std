//! The property of 3.4.4 (description document, section 16.15): for random interleavings of
//! `Stream` inputs between the effects of a run, an event `never` line passes only when the
//! watermark reached `je` and no gap and no item not understood came after its barrier.
//!
//! The run is a window of 1 s after a stimulus, with `never uart.line contains "PANIC"` and a
//! polled line beside it. A list of choices decides, before each answer, which messages come
//! (none to three: their `seq` step, their items, which never match, their watermark and its
//! clock, the instant they carry), whether a wait is answered early at the last message's
//! instant (V5), and whether a read is answered late, past `je` (then no wait reaches `je`, so
//! the watermark is below it unless a message carried it there). The first choice makes half
//! the runs clean (no gap of `seq`, no item not understood: coverage rests on the watermark
//! alone) and half the runs behind (no message carries a watermark ahead of its instant), so
//! that a clean run behind whose last read is answered past `je` ends below it. The checker does not take the
//! line's word for its coverage: it reads the record (the `mark` line that armed the line, the
//! `event` lines with their watermarks and clocks, the verdict line) and the times the port
//! answered the waits with, which no line holds, and from them alone decides whether the
//! watermark reached `je` (B16).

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

/// In a clean run without messages, the choices taken before the one that makes the read at
/// 900 ms late: the barrier's and the stimulus's messages, the read at 0 (its messages and its
/// lateness), then per 100 ms the wait's messages, the read's messages and, but for the last,
/// its lateness.
const LATE_AT_900: usize = 30;

const TEXT: &str = "uses console uart\nuses supply main\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 1 s\n      never uart.line contains \"PANIC\"\n      always main.output == off\n";

/// The choices, taken one at a time; when they run out every choice is the plain one.
struct Choices {
    bytes: Vec<u8>,
    next: usize,
    seq: u64,
    /// No gap of `seq` and no item not understood.
    clean: bool,
    /// No watermark ahead of its message's instant.
    behind: bool,
    /// Per wait, in order: the engine clock when it was asked and the time it was answered
    /// with (`TimeReached`), in ns.
    waits: Vec<(u64, u64)>,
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
            self.seq += if !self.clean && choice & 0b111 == 0 {
                2
            } else {
                1
            };
            let items = match (choice >> 3) & 0b11 {
                0 => Vec::new(),
                1 if !self.clean => vec![ItemIn::Raw("42".to_owned())],
                _ => vec![line("ok", at / MS)],
            };
            let ahead = if self.behind {
                0
            } else {
                u64::from(self.take() % 3) * 600 * MS
            };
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

/// What the record says of the `never` line and of its stream before the line was decided.
struct ReadBack {
    /// The line's verdict and the watermark it wrote.
    verdict: Verdict,
    through: Option<Nanos>,
    /// A gap of `seq`, or an item not understood, after the barrier that armed the line.
    gap: bool,
    raw: bool,
    /// The highest watermark on the run clock (`virtual`) an `event` line holds (B16 (a)); a
    /// watermark on another clock does not count (B15).
    on_run_clock: Option<u64>,
}

fn read_back(lines: &[EventBody]) -> ReadBack {
    let mut previous = 0;
    let mut mark_seq = None;
    let mut gap = false;
    let mut raw = false;
    let mut on_run_clock = None;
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
                if let Some(LineThrough::Understood {
                    ns,
                    clock: ClockName::Virtual,
                }) = &event.through
                {
                    on_run_clock = on_run_clock.max(Some(ns.0));
                }
            }
            EventBody::Verdict(verdict) if verdict.mode == hbs_record::Mode::Never => {
                return ReadBack {
                    verdict: verdict.verdict,
                    through: verdict.through,
                    gap,
                    raw,
                    on_run_clock,
                };
            }
            _ => {}
        }
    }
    panic!("no never line: {lines:#?}");
}

/// The watermark of the line's subscription when the line was decided, from what the port
/// handed over (B16): the barrier's own, its instant 0 (b); every watermark on the run clock of
/// a message recorded before the verdict line (a); every time a wait asked before `je` was
/// answered with, which a simulated run counts for every subscription (c). A wait asked at `je`
/// or later came after the decision.
fn watermark(read: &ReadBack, waits: &[(u64, u64)]) -> u64 {
    let reached = waits
        .iter()
        .filter(|(asked, _)| *asked < JE)
        .map(|(_, reached)| *reached);
    read.on_run_clock
        .into_iter()
        .chain(reached)
        .fold(0, u64::max)
}

/// The record of one run of the choices, and the waits the port answered.
fn run(bytes: Vec<u8>) -> (Vec<EventBody>, Vec<(u64, u64)>) {
    let first = bytes.first().copied().unwrap_or(0);
    let choices = Rc::new(RefCell::new(Choices {
        bytes,
        next: 1,
        seq: 0,
        clean: first & 0b01 != 0,
        behind: first & 0b10 != 0,
        waits: Vec::new(),
    }));
    let feeding = Rc::clone(&choices);
    let late = Rc::clone(&choices);
    let lines = Case::ecu(&[TEXT])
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
                    // The twins answer a wait at the time asked for (`World::advance`).
                    choices.waits.push((now.0, early.unwrap_or(at.0)));
                    Feed {
                        messages,
                        answer: early.map(|last| Input::TimeReached { now: Nanos(last) }),
                    }
                }
                _ => Feed::default(),
            }
        })
        .run()
        .lines;
    let waits = choices.borrow().waits.clone();
    (lines, waits)
}

proptest! {
    #![proptest_config(Config {
        cases: 256,
        failure_persistence: None,
        ..Config::default()
    })]

    /// The `never` line, which no item matches, passes exactly when the watermark the port
    /// handed over reached `je` and no gap and no item not understood came after its barrier;
    /// otherwise it is inconclusive, and never fails. A pass writes that watermark. Catches: a
    /// pass without the watermark, over a gap, over a raw item; a watermark of another clock
    /// counted; the time a wait reached not counted; an inconclusive over complete coverage; a
    /// pass that writes another watermark than the one it was decided on.
    #[test]
    fn a_never_passes_only_on_complete_coverage(bytes in prop::collection::vec(any::<u8>(), 0..320)) {
        let (lines, waits) = run(bytes);
        let read = read_back(&lines);
        let reached = watermark(&read, &waits);
        let covered = reached >= JE && !read.gap && !read.raw;
        if covered {
            prop_assert_eq!(read.verdict, Verdict::Pass);
            prop_assert_eq!(read.through, Some(Nanos(reached)));
        } else {
            prop_assert!(
                matches!(
                    read.verdict,
                    Verdict::Inconclusive(
                        InconclusiveReason::ObservationGap | InconclusiveReason::NoSample
                    )
                ),
                "{:?}",
                read.verdict
            );
        }
    }
}

/// The answers the property allows are all reached by the choices: without a message the wait
/// for `je` brings the watermark there and the line passes; a message numbered 2 right after
/// the barrier is a gap, and the line is inconclusive; a clean run whose last read before `je`
/// is answered past it reaches `je` with the watermark of the last wait, and the line is
/// inconclusive. Catches: a property that never sees one of its sides, a pass without the
/// watermark at `je`.
#[test]
fn the_property_meets_a_pass_a_gap_and_a_short_watermark() {
    let (lines, waits) = run(Vec::new());
    let read = read_back(&lines);
    assert_eq!(
        (
            read.verdict,
            read.through,
            read.gap,
            read.raw,
            watermark(&read, &waits)
        ),
        (Verdict::Pass, Some(Nanos(JE)), false, false, JE)
    );
    let (lines, _) = run(vec![0, 0, 1, 0, 0]);
    let read = read_back(&lines);
    assert_eq!(
        (read.verdict, read.gap),
        (
            Verdict::Inconclusive(InconclusiveReason::ObservationGap),
            true
        )
    );
    let mut short = vec![1];
    short.extend([0; LATE_AT_900]);
    short.push(4);
    let (lines, waits) = run(short);
    let read = read_back(&lines);
    assert_eq!(
        (read.verdict, read.gap, read.raw, watermark(&read, &waits)),
        (
            Verdict::Inconclusive(InconclusiveReason::ObservationGap),
            false,
            false,
            900 * MS
        )
    );
}

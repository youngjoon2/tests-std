//! Generated values written and read back (AGENTS.md 12: the lossless round trip is checked
//! as a property). The crate has no property-test dependency, so the cases come from a small
//! deterministic generator with fixed seeds: the same cases on every run, nothing stored
//! between runs. For every body of bundle A and every kind of record line:
//! `decode(encode(x)) == x` with no unknown member, and writing the value read gives the same
//! bytes again. Strings are drawn from a pool that holds every character class the escaping
//! treats differently, and a string member is written exactly as `serde_json` writes it.
//! Generated decimals are `Decimal` values, so a generated line holds each in the text
//! `Decimal` writes, the only spelling a record line is read in; texts near the decimal
//! grammar, most of them other spellings, are generated apart and are refused or read back
//! as the same bytes.

use crate::support::raw;
use hbs_record::fixtures::TEXT_RUN_PASS;
use hbs_record::{
    ActionEvent, ActionOutcome, DutRef, EndState, EndStateEvent, Enter, Event, EventBody,
    FaultEvent, FaultKind, Flow, Header, InputKind, InputRef, Leave, LimitRefusal, LineOutcome,
    Mode, PreconditionCause, ReadCause, ReadEvent, ReadValue, RefusalError, RefusalStage, Refused,
    RefusedDiagnostic, RoleRef, SafeChannelLine, SafeEvent, SafePlanEvent, SafePlanLine, ScopeKind,
    Tool, UnboundNote, VerdictEvent, WaitEvent,
};
use hbs_schema::{
    ClockName, Decimal, Detail, Digest, EffectClass, InconclusiveReason, Layer, LimitNote, Name,
    Nanos, NotEvaluatedReason, Origin, Quantity, ScopeSeg, Severity, SkipReason, Source, StepRef,
    TimeInterval, TimeSpan, TypeId, TypeName, UnitTable, Value, Verdict,
};
use hbs_text::{ByteRange, Position};
use hbs_wire::device::{
    ArgValue, Body, Close, DeviceOpen, DeviceOpened, Empty, Endpoint, ErrorData, ErrorKind,
    ErrorObject, Initialize, Initialized, Invoke, Invoked, OpenMode, Outcome, PeerInfo, Safe,
    SafeChannel, SafeDone, SafePlan, SafePlanEntry, SafePlanStored, SimAdvance, SimAdvanced,
    ValueOut,
};
use hbs_wire::record::{decode_line, encode_line};
use hbs_wire::{Known, RawJson, WireError};
use std::fmt::Debug;

/// Cases per body kind and per seed.
const CASES: usize = 256;

/// SplitMix64: a fixed sequence of numbers from a seed.
struct Gen(u64);

impl Gen {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        let n = n as u64;
        (self.next() % n) as usize
    }

    fn flag(&mut self) -> bool {
        self.next() & 1 == 1
    }

    fn pick<T: Clone>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())].clone()
    }

    fn maybe<T>(&mut self, make: impl FnOnce(&mut Gen) -> T) -> Option<T> {
        if self.flag() { Some(make(self)) } else { None }
    }

    fn list<T>(&mut self, most: usize, mut make: impl FnMut(&mut Gen) -> T) -> Vec<T> {
        let count = self.below(most + 1);
        (0..count).map(|_| make(self)).collect()
    }

    /// A number at an edge of `u64` or anywhere in it.
    fn u64(&mut self) -> u64 {
        match self.below(4) {
            0 => self.pick(&[0, 1, u64::MAX, u64::MAX - 1, 1 << 53, (1 << 53) + 1]),
            1 => self.next() % 1000,
            _ => self.next(),
        }
    }

    fn u32(&mut self) -> u32 {
        (self.u64() % (u64::from(u32::MAX) + 1)) as u32
    }

    fn i64(&mut self) -> i64 {
        match self.below(3) {
            0 => self.pick(&[0, -1, i64::MIN, i64::MAX, -32_601]),
            _ => self.next() as i64,
        }
    }

    /// A string of characters from every class the JSON escaping treats differently.
    fn text(&mut self) -> String {
        const POOL: [char; 28] = [
            'a', 'Z', '0', ' ', '.', '"', '\\', '/', '\n', '\r', '\t', '\u{0}', '\u{1}', '\u{8}',
            '\u{b}', '\u{c}', '\u{1f}', '\u{7f}', '\u{80}', 'é', '한', '\u{2028}', '\u{fffd}',
            '😀', '{', ':', ',', '*',
        ];
        let length = self.below(10);
        (0..length).map(|_| self.pick(&POOL)).collect()
    }

    fn nonempty_text(&mut self) -> String {
        let mut text = self.text();
        text.push('x');
        text
    }

    /// A spelling from a closed table, or a text that table does not know.
    fn known<T: Clone>(&mut self, all: &[T], parse: impl Fn(&str) -> Option<T>) -> Known<T> {
        if self.below(4) == 0 {
            let text = format!("x-{}", self.text());
            assert!(parse(&text).is_none(), "{text}");
            Known::Unrecognized(text)
        } else {
            Known::Known(self.pick(all))
        }
    }

    fn json(&mut self) -> RawJson {
        let text = self.pick(&[
            "{}",
            r#"{"a":1}"#,
            r#"{"nested":{"deep":[{"k":"v"},null,true]}}"#,
            r#"[1,2.5e3,-0.0,null]"#,
            r#""text \"quoted\" é""#,
            "true",
            "null",
            "123456789012345678901234567890",
            r#"{"x":{"unit":"V","value":"1.0"}}"#,
        ]);
        RawJson::new(raw(text))
    }

    fn object_json(&mut self) -> RawJson {
        let text = self.pick(&[
            "{}",
            r#"{"model":"EXAMPLE","serial":"EXAMPLE0001"}"#,
            r#"{"a":[{}]}"#,
        ]);
        RawJson::new(raw(text))
    }

    fn interval(&mut self) -> TimeInterval {
        TimeInterval {
            earliest: self.maybe(|g| Nanos(g.u64())),
            latest: Nanos(self.u64()),
        }
    }

    fn span(&mut self) -> TimeSpan {
        TimeSpan {
            start: Nanos(self.u64()),
            end: Nanos(self.u64()),
        }
    }

    fn name(&mut self) -> Name {
        let stem = self.pick(&["main", "aux", "_x", "V2", "limit", "setpoint", "a_b_c"]);
        let text = format!("{stem}{}", self.below(100));
        match Name::new(&text) {
            Some(name) => name,
            None => panic!("not a name: {text}"),
        }
    }

    fn digest(&mut self) -> Digest {
        let hex: String = (0..64)
            .map(|_| self.pick(&['0', '9', 'a', 'f', '3', 'c']))
            .collect();
        match Digest::new(&format!("sha256:{hex}")) {
            Some(digest) => digest,
            None => panic!("not a digest: {hex}"),
        }
    }

    fn decimal(&mut self) -> Decimal {
        let mantissa = match self.below(3) {
            0 => self.pick(&[0, 1, -1, i128::MAX, i128::MIN, 12_000, -5]),
            1 => i128::from(self.i64()),
            _ => (i128::from(self.next()) << 64) | i128::from(self.next()),
        };
        let scale = self.below(31) as u8;
        match Decimal::from_parts(mantissa, scale) {
            Some(decimal) => decimal,
            None => panic!("scale {scale}"),
        }
    }

    fn quantity(&mut self) -> Quantity {
        let units = UnitTable::product();
        let unit = self.pick(units.units());
        Quantity {
            value: self.decimal(),
            unit,
        }
    }

    /// A value a record line can hold: a quantity or a word.
    fn value(&mut self) -> Value {
        if self.flag() {
            Value::Quantity(self.quantity())
        } else {
            Value::Word(self.name())
        }
    }
}

/// Names that differ from one another: `count` names with an index at the end.
fn distinct(g: &mut Gen, most: usize) -> Vec<String> {
    let count = g.below(most + 1);
    (0..count)
        .map(|index| format!("{}#{index}", g.text()))
        .collect()
}

fn distinct_names(g: &mut Gen, most: usize) -> Vec<Name> {
    let count = g.below(most + 1);
    (0..count)
        .map(|index| {
            let stem = g.name();
            match Name::new(&format!("{}_{index}", stem.as_str())) {
                Some(name) => name,
                None => panic!("not a name"),
            }
        })
        .collect()
}

fn round_trip<T: Body + PartialEq + Debug>(value: &T) {
    let written = match value.encode() {
        Ok(written) => written,
        Err(error) => panic!("{value:?}: {error:?}"),
    };
    let read = match T::decode(&written) {
        Ok(read) => read,
        Err(error) => panic!("{}: {error:?}", written.get()),
    };
    assert_eq!(&read.value, value, "{}", written.get());
    assert_eq!(
        read.unknown_fields,
        Vec::<String>::new(),
        "{}",
        written.get()
    );
    let again = match read.value.encode() {
        Ok(again) => again,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(again.get(), written.get());
}

#[test]
fn a_string_member_is_written_as_serde_json_writes_it_and_read_back() {
    let mut texts: Vec<String> = (0u32..=0x2FF)
        .filter_map(char::from_u32)
        .map(String::from)
        .collect();
    texts.extend(["\u{2028}\u{2029}", "😀", "\u{fffd}", "\u{10ffff}"].map(str::to_owned));
    let mut g = Gen(1);
    texts.extend((0..2000).map(|_| g.text()));
    for device in texts {
        let close = Close { device };
        let expected = match serde_json::to_string(&close.device) {
            Ok(text) => format!("{{\"device\":{text}}}"),
            Err(error) => panic!("{error}"),
        };
        let written = match close.encode() {
            Ok(written) => written,
            Err(error) => panic!("{error:?}"),
        };
        assert_eq!(written.get(), expected);
        round_trip(&close);
    }
}

fn peer(g: &mut Gen) -> PeerInfo {
    PeerInfo {
        name: g.text(),
        version: g.text(),
    }
}

const ORIGINS: [Origin; 6] = [
    Origin::Commanded,
    Origin::Acknowledged,
    Origin::CommandedUnconfirmed,
    Origin::SetpointReadback,
    Origin::Measured,
    Origin::Unknown,
];

const CLOCKS: [ClockName; 4] = [
    ClockName::Engine,
    ClockName::Adapter,
    ClockName::Device,
    ClockName::Virtual,
];

#[test]
fn every_generated_body_is_read_back_as_written() {
    let mut g = Gen(2);
    for _ in 0..CASES {
        round_trip(&Initialize {
            protocol: g.u32(),
            host: peer(&mut g),
            manifest_sha256: g.text(),
        });
        round_trip(&Initialized {
            protocol: g.u32(),
            adapter: peer(&mut g),
            manifest_sha256: g.text(),
        });
        round_trip(&DeviceOpen {
            instance: g.text(),
            driver: g.text(),
            address: g.text(),
            unit: g.maybe(Gen::text),
            settings: g.json(),
            target: g.maybe(Gen::json),
            mode: g.known(&[OpenMode::Normal, OpenMode::SafeOnly], OpenMode::parse),
            deadline_ms: g.u64(),
        });
        round_trip(&DeviceOpened {
            device: g.text(),
            identity: g.maybe(Gen::object_json),
            endpoints: g.list(3, |g| Endpoint {
                id: g.text(),
                type_id: g.text(),
                groups: g.list(3, Gen::text),
                channels: g.list(3, Gen::text),
                ratings: g.json(),
            }),
            sent: g.list(3, Gen::text),
        });
        round_trip(&SafePlan {
            device: g.text(),
            revision: g.u64(),
            plan: g.list(3, |g| SafePlanEntry {
                endpoint: g.text(),
                channel: g.text(),
                target: g.text(),
                delay_ms: g.u64(),
                grace_ms: g.u64(),
            }),
        });
        round_trip(&SafePlanStored { stored: g.u64() });
        let args = distinct(&mut g, 4)
            .into_iter()
            .map(|name| {
                let value = ArgValue {
                    value: g.text(),
                    unit: g.maybe(Gen::text),
                };
                (name, value)
            })
            .collect();
        round_trip(&Invoke {
            device: g.text(),
            endpoint: g.text(),
            call: g.text(),
            verb: g.text(),
            channel: g.maybe(Gen::text),
            args,
            deadline_ms: g.u64(),
        });
        let values = distinct(&mut g, 4)
            .into_iter()
            .map(|name| {
                let value = ValueOut {
                    value: g.json(),
                    unit: g.maybe(Gen::text),
                    origin: g.known(&ORIGINS, Origin::parse),
                    t: g.interval(),
                    clock: g.known(&CLOCKS, ClockName::parse),
                };
                (name, value)
            })
            .collect();
        round_trip(&Invoked {
            outcome: g.known(
                &[Outcome::Done, Outcome::Rejected, Outcome::Failed],
                Outcome::parse,
            ),
            values,
        });
        round_trip(&Safe {
            device: g.text(),
            deadline_ms: g.u64(),
        });
        round_trip(&SafeDone {
            channels: g.list(3, |g| SafeChannel {
                endpoint: g.text(),
                channel: g.text(),
                commanded: g.flag(),
            }),
        });
        round_trip(&Close { device: g.text() });
        round_trip(&Empty {});
        round_trip(&SimAdvance { to_ns: g.u64() });
        round_trip(&SimAdvanced {
            delivered_through_ns: g.u64(),
        });
        round_trip(&ErrorObject {
            code: g.i64(),
            message: g.text(),
            data: ErrorData {
                kind: g.known(&ErrorKind::ALL, ErrorKind::parse),
                detail: g.maybe(Gen::text),
            },
        });
    }
}

fn step(g: &mut Gen) -> StepRef {
    StepRef {
        input: g.digest(),
        line: g.u32(),
        path: g.list(4, |g| {
            let test = g.u32();
            g.pick(&[
                ScopeSeg::File,
                ScopeSeg::Test(test),
                ScopeSeg::Setup,
                ScopeSeg::Teardown,
            ])
        }),
    }
}

fn detail(g: &mut Gen) -> Option<Detail> {
    g.maybe(|g| Detail {
        kind: g.text(),
        text: g.maybe(Gen::nonempty_text),
    })
}

fn note(g: &mut Gen) -> LimitNote {
    LimitNote {
        limit: g.text(),
        limit_kind: g.name(),
        bound: g.quantity(),
        got: g.quantity(),
        from: g.text(),
    }
}

/// A time member and its clock, present together or absent together.
fn timed<T>(g: &mut Gen, make: impl FnOnce(&mut Gen) -> T) -> (Option<T>, Option<ClockName>) {
    match g.maybe(make) {
        Some(t) => (Some(t), Some(g.pick(&CLOCKS))),
        None => (None, None),
    }
}

const OUTCOMES: [LineOutcome; 6] = [
    LineOutcome::Done,
    LineOutcome::DeviceRejected,
    LineOutcome::AdapterRejected,
    LineOutcome::Failed,
    LineOutcome::Unknown,
    LineOutcome::NotSent,
];

fn verdicts() -> Vec<Verdict> {
    let mut all = vec![
        Verdict::Pass,
        Verdict::Fail,
        Verdict::Error,
        Verdict::Aborted,
        Verdict::NoVerdict,
    ];
    all.extend(
        [
            InconclusiveReason::PausedInWindow,
            InconclusiveReason::NoSample,
            InconclusiveReason::EdgeStraddle,
            InconclusiveReason::ObservationGap,
            InconclusiveReason::TooFewSamples,
            InconclusiveReason::WeakOrigin,
        ]
        .map(Verdict::Inconclusive),
    );
    all.extend(
        [
            NotEvaluatedReason::EarlierFailure,
            NotEvaluatedReason::EarlierError,
        ]
        .map(Verdict::NotEvaluated),
    );
    all.extend([SkipReason::NotApplicable, SkipReason::FeatureMissing].map(Verdict::Skipped));
    all
}

fn refusal(g: &mut Gen) -> RefusalError {
    match g.below(4) {
        0 => {
            let mut entries = g.list(3, |g| match g.below(3) {
                0 => LimitRefusal::AboveMax(note(g)),
                1 => LimitRefusal::Negative {
                    limit_kind: g.name(),
                    got: g.quantity(),
                    from: g.text(),
                },
                _ => LimitRefusal::Incomparable {
                    limit_kind: g.name(),
                    got: g.value(),
                    from: g.text(),
                },
            });
            if entries.is_empty() {
                entries.push(LimitRefusal::AboveMax(note(g)));
            }
            RefusalError::LimitRefused(entries)
        }
        1 => {
            let mut notes = g.list(3, |g| UnboundNote {
                limit_kind: g.name(),
                from: g.text(),
            });
            if notes.is_empty() {
                notes.push(UnboundNote {
                    limit_kind: g.name(),
                    from: g.text(),
                });
            }
            RefusalError::LimitUnbound(notes)
        }
        2 => RefusalError::PreconditionUnverified {
            reading: g.name(),
            cause: g.pick(&[
                PreconditionCause::ReadFailed,
                PreconditionCause::ReadRejected,
                PreconditionCause::ReadNotSent,
                PreconditionCause::ReadUnknown,
                PreconditionCause::FieldMissing,
                PreconditionCause::ValueUnreadable,
                PreconditionCause::OriginLowered,
            ]),
        },
        _ => RefusalError::EffectRefused {
            effect: g.pick(&[
                EffectClass::Observe,
                EffectClass::Setpoint,
                EffectClass::Stimulate,
                EffectClass::Energize,
                EffectClass::DeEnergize,
                EffectClass::Destructive,
                EffectClass::Unguarded,
            ]),
        },
    }
}

fn header(g: &mut Gen) -> Header {
    let source = g.pick(&[Source::Simulated, Source::Bench]);
    Header {
        record: g.u32(),
        protocol: g.u32(),
        tool: Tool {
            name: g.text(),
            version: g.text(),
        },
        run: g.text(),
        started_utc: g.text(),
        target: source,
        clock: g.pick(&CLOCKS),
        checked: g.list(3, Gen::text),
        dut: DutRef {
            name: g.name(),
            input: g.digest(),
        },
        sim_model: g.maybe(Gen::digest),
        registry: g.digest(),
        input_digest: g.digest(),
        inputs: g.list(4, |g| InputRef {
            kind: g.pick(&[
                InputKind::Test,
                InputKind::Dut,
                InputKind::Sim,
                InputKind::Type,
            ]),
            path: g.text(),
            input: g.digest(),
        }),
        roles: g.list(3, |g| {
            let name = match TypeName::new(&format!("{}.{}", g.name().as_str(), g.name().as_str()))
            {
                Some(name) => name,
                None => panic!("not a type name"),
            };
            RoleRef {
                role: g.name(),
                type_id: TypeId {
                    name,
                    major: g.u32(),
                },
                source,
                driver: g.maybe(Gen::text),
            }
        }),
        flags: g.list(2, Gen::text),
    }
}

fn body(g: &mut Gen, kind: usize) -> EventBody {
    match kind {
        0 => EventBody::Header(header(g)),
        1 => EventBody::Refused(Refused {
            stage: RefusalStage::Preflight,
            diagnostics: g.list(3, |g| RefusedDiagnostic {
                input: g.digest(),
                position: Position {
                    line: g.u64() as usize,
                    column: g.u64() as usize,
                },
                range: ByteRange {
                    start: g.u64() as usize,
                    end: g.u64() as usize,
                },
                severity: g.pick(&[Severity::Error, Severity::Warning, Severity::Unresolved]),
                layer: g.pick(&[Layer::Syntax, Layer::Structure, Layer::Binding]),
                kind: g.text(),
                exceeded: g.maybe(note),
            }),
        }),
        2 => {
            let (at, clock) = timed(g, |g| Nanos(g.u64()));
            EventBody::Fault(FaultEvent {
                kind: g.pick(&[
                    FaultKind::LaunchFailed,
                    FaultKind::HandshakeFailed,
                    FaultKind::OpenFailed,
                    FaultKind::PortLost,
                    FaultKind::SimNotExited,
                ]),
                detail: detail(g),
                at,
                clock,
            })
        }
        3 => EventBody::SafePlan(SafePlanEvent {
            role: g.name(),
            revision: g.u64(),
            plan: g.list(3, |g| SafePlanLine {
                channel: g.text(),
                target: g.name(),
                delay_ms: g.u64(),
                grace_ms: g.u64(),
            }),
            outcome: g.pick(&OUTCOMES),
            detail: detail(g),
        }),
        4 => EventBody::Enter(Enter {
            step: step(g),
            scope: ScopeKind::Test,
            title: g.text(),
            at: Nanos(g.u64()),
            clock: g.pick(&CLOCKS),
        }),
        5 => EventBody::Leave(Leave {
            step: step(g),
            scope: ScopeKind::Test,
            flow: g.pick(&[
                Flow::RanToEnd,
                Flow::StoppedOnFail,
                Flow::StoppedOnError,
                Flow::PortLost,
            ]),
            at: Nanos(g.u64()),
            clock: g.pick(&CLOCKS),
        }),
        6 => {
            let (t, clock) = timed(g, Gen::span);
            let args = distinct_names(g, 3)
                .into_iter()
                .map(|name| (name, g.value()))
                .collect();
            let (outcome, detail) = if g.flag() {
                (ActionOutcome::Issued(g.pick(&OUTCOMES)), detail(g))
            } else {
                (ActionOutcome::Refused(refusal(g)), None)
            };
            EventBody::Action(ActionEvent {
                step: step(g),
                role: g.name(),
                verb: g.name(),
                args,
                t,
                clock,
                outcome,
                below_min: g.list(2, note),
                detail,
            })
        }
        7 => {
            let (t, clock) = timed(g, Gen::span);
            let outcome = g.pick(&OUTCOMES);
            let values = if outcome == LineOutcome::Done {
                distinct_names(g, 3)
                    .into_iter()
                    .map(|field| ReadValue {
                        field,
                        value: g.value(),
                        origin: g.pick(&ORIGINS),
                        t: g.interval(),
                        clock: g.pick(&CLOCKS),
                    })
                    .collect()
            } else {
                Vec::new()
            };
            EventBody::Read(ReadEvent {
                step: g.maybe(step),
                role: g.name(),
                reading: g.name(),
                cause: g.pick(&[
                    ReadCause::Line,
                    ReadCause::Window,
                    ReadCause::Precondition,
                    ReadCause::SafeConfirm,
                ]),
                t,
                clock,
                outcome,
                values,
                detail: detail(g),
            })
        }
        8 => EventBody::Wait(WaitEvent {
            step: step(g),
            t: g.span(),
            clock: g.pick(&CLOCKS),
            late: g.u64(),
        }),
        9 => {
            let window = g.maybe(Gen::span);
            let evidence = g.maybe(Gen::interval);
            let clock = if window.is_some() || evidence.is_some() {
                Some(g.pick(&CLOCKS))
            } else {
                None
            };
            EventBody::Verdict(VerdictEvent {
                step: step(g),
                mode: g.pick(&[Mode::Expect, Mode::Always]),
                window,
                evidence,
                clock,
                value: g.maybe(Gen::value),
                origin: g.maybe(|g| g.pick(&ORIGINS)),
                samples: g.u32(),
                gap: g.maybe(Gen::u64),
                verdict: g.pick(&verdicts()),
            })
        }
        10 => {
            let (t, clock) = timed(g, Gen::span);
            EventBody::Safe(SafeEvent {
                role: g.name(),
                t,
                clock,
                outcome: g.pick(&OUTCOMES),
                channels: g.list(3, |g| SafeChannelLine {
                    channel: g.text(),
                    commanded: g.maybe(Gen::flag),
                }),
                detail: detail(g),
            })
        }
        11 => EventBody::EndState(EndStateEvent {
            role: g.name(),
            channel: g.text(),
            state: g.pick(&[
                EndState::Confirmed,
                EndState::Commanded,
                EndState::Failed,
                EndState::Unknown,
            ]),
        }),
        _ => EventBody::Tail,
    }
}

/// A text near the grammar of `Decimal::parse`: a sign or none, a whole part with zeros in
/// front or not, and digits after a point or not. Many are numbers in a spelling other than the
/// standard one, some are no number.
fn number_text(g: &mut Gen) -> String {
    const DIGITS: [char; 4] = ['0', '0', '1', '9'];
    let sign = g.pick(&["", "", "+", "-"]);
    let length = 1 + g.below(3);
    let whole: String = (0..length).map(|_| g.pick(&DIGITS)).collect();
    let fraction = g.maybe(|g| {
        let length = 1 + g.below(3);
        (0..length).map(|_| g.pick(&DIGITS)).collect::<String>()
    });
    match fraction {
        Some(fraction) => format!("{sign}{whole}.{fraction}"),
        None => format!("{sign}{whole}"),
    }
}

/// A record line holding a decimal in any spelling is either refused as `WrongType` or read
/// and written back as the same bytes; it is read exactly when the text is the one `Decimal`
/// writes for the number it reads (`hbs_record.md` 4.1).
#[test]
fn a_line_with_a_decimal_in_any_spelling_is_refused_or_written_back_as_itself() {
    let Some(set) = TEXT_RUN_PASS.lines().nth(3) else {
        panic!("pass.run.jsonl has no line 4");
    };
    let from = "{\"value\":\"12\",";
    assert_eq!(set.matches(from).count(), 1, "{set}");
    let mut g = Gen(4);
    let (mut read, mut refused) = (0, 0);
    for _ in 0..CASES * 8 {
        let text = number_text(&mut g);
        let line = set.replacen(from, &format!("{{\"value\":\"{text}\","), 1);
        let standard = Decimal::parse(&text).is_ok_and(|number| number.to_string() == text);
        match decode_line(&line) {
            Ok(received) => {
                assert!(standard, "read: {line}");
                assert_eq!(
                    encode_line(&received.value).as_deref(),
                    Ok(line.as_str()),
                    "{text}"
                );
                read += 1;
            }
            Err(error) => {
                assert!(!standard, "{error:?}: {line}");
                assert_eq!(error, WireError::WrongType { field: "value" }, "{text}");
                refused += 1;
            }
        }
    }
    // The generator reaches both sides.
    assert!(
        read > CASES && refused > CASES,
        "read {read}, refused {refused}"
    );
}

#[test]
fn every_generated_record_line_is_read_back_as_written() {
    let mut g = Gen(3);
    for _ in 0..CASES {
        for kind in 0..=12 {
            let event = Event {
                n: g.u64(),
                source: g.pick(&[Source::Simulated, Source::Bench]),
                body: body(&mut g, kind),
            };
            let line = match encode_line(&event) {
                Ok(line) => line,
                Err(error) => panic!("{event:?}: {error:?}"),
            };
            let read = match decode_line(&line) {
                Ok(read) => read,
                Err(error) => panic!("{line}: {error:?}"),
            };
            assert_eq!(read.value, event, "{line}");
            assert_eq!(read.unknown_fields, Vec::<String>::new(), "{line}");
            assert_eq!(encode_line(&read.value).as_deref(), Ok(line.as_str()));
        }
    }
}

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
//! as the same bytes. A header's `started_by` that this version does not read is a JSON text
//! kept as received, generated with drawn escapes and characters outside ASCII, and stands in
//! the line as those bytes.

mod bundle_e;
mod stage_three;
mod stage_two;

use crate::support::{json_string, raw};
use hbs_record::fixtures::{self as record, TEXT_RUN_PASS};
use hbs_record::started_by::{AgentApproval, AgentName, StartedBy, StartedByRecord};
use hbs_record::{
    ActionEvent, ActionOutcome, EndState, EventBody, FaultEvent, FaultKind, Flow, Header,
    InputKind, LimitRefusal, LineOutcome, Mode, PreconditionCause, ReadCause, ReadEvent,
    RefusalError, RefusalStage, RefusedDiagnostic, RoleRef, SafeChannelLine, SafeEvent,
    SafePlanEvent, ScopeKind, VerdictEvent,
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
            eof_deadline_ms: None,
            latency_bound_ms: None,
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
            received: None,
            control_lines: None,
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
                session_id: None,
            }),
        });
        round_trip(&SafePlanStored { stored: g.u64() });
        let args = distinct(&mut g, 4)
            .into_iter()
            .map(|name| {
                let value = ArgValue {
                    // An argument's value is a JSON string (`hbs_wire.md` 3).
                    value: json_string(&g.text()),
                    unit: g.maybe(Gen::text),
                    kind: None,
                };
                (name, value.into())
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
            artifact_dir: None,
        });
        let values = distinct(&mut g, 4)
            .into_iter()
            .map(|name| {
                let value = ValueOut {
                    value: g.json(),
                    unit: g.maybe(Gen::text),
                    kind: None,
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
            basis: None,
            artifacts: None,
        });
        round_trip(&Safe {
            device: g.text(),
            deadline_ms: g.u64(),
        });
        round_trip(&SafeDone {
            channels: g.list(3, |g| SafeChannel {
                reason: None,
                endpoint: g.text(),
                channel: g.text(),
                commanded: g.flag(),
            }),
            sessions: None,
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
            InconclusiveReason::SamplesLost,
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
                0 => LimitRefusal::AboveMax(note(g).into()),
                1 => LimitRefusal::Negative {
                    limit_kind: g.name(),
                    got: g.quantity().into(),
                    from: g.text(),
                },
                _ => LimitRefusal::Incomparable {
                    limit_kind: g.name(),
                    got: g.value().into(),
                    from: g.text(),
                },
            });
            if entries.is_empty() {
                entries.push(LimitRefusal::AboveMax(note(g).into()));
            }
            RefusalError::LimitRefused(entries)
        }
        1 => {
            let mut notes = g.list(3, |g| record::unbound_note(g.name(), g.text()));
            if notes.is_empty() {
                notes.push(record::unbound_note(g.name(), g.text()));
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

/// `text` as a JSON string, each character in a spelling JSON allows for it, drawn: as itself
/// where it may stand so, its short escape where it has one, or `\u` escapes (a surrogate pair
/// outside the first plane) with hex digits in either case. Most texts are not the spelling
/// `serde_json` writes, and the ones with characters outside ASCII hold them as such or escaped.
fn spelled(g: &mut Gen, text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        let short = match c {
            '"' => Some("\\\""),
            '\\' => Some("\\\\"),
            '/' => Some("\\/"),
            '\u{8}' => Some("\\b"),
            '\u{c}' => Some("\\f"),
            '\n' => Some("\\n"),
            '\r' => Some("\\r"),
            '\t' => Some("\\t"),
            _ => None,
        };
        let bare = c >= ' ' && c != '"' && c != '\\';
        match (g.below(3), short) {
            (0, _) if bare => out.push(c),
            (1, Some(short)) => out.push_str(short),
            _ => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units).iter() {
                    out.push_str("\\u");
                    for digit in format!("{unit:04x}").chars() {
                        out.push(if g.flag() {
                            digit.to_ascii_uppercase()
                        } else {
                            digit
                        });
                    }
                }
            }
        }
    }
    out.push('"');
    out
}

/// A spelling `known` does not hold: one of `stems` with a drawn text after it.
fn unknown_spelling(g: &mut Gen, stems: &[&str], known: impl Fn(&str) -> bool) -> String {
    let text = format!("{}{}", g.pick(stems), g.text());
    assert!(!known(&text), "{text}");
    text
}

/// The text of a `started_by` this version does not read, as another version may write it
/// (`hbs_wire.md` 「시작한 쪽」): a `by` it does not know, with an `agent` and an `approval` of
/// any JSON or none; or `by` `agent` with an agent it does not know, or a known agent and an
/// approval it does not know. Members of other names stand among them, all in a drawn order,
/// and every key and string is [`spelled`] with drawn escapes.
fn kept_started_by(g: &mut Gen) -> String {
    let unknown_agent = |g: &mut Gen| {
        unknown_spelling(g, &["gemini", "Claude", "claude ", ""], |text| {
            AgentName::parse(text).is_some()
        })
    };
    let unknown_approval = |g: &mut Gen| {
        unknown_spelling(g, &["maybe", "Asked", "none", ""], |text| {
            AgentApproval::parse(text).is_some()
        })
    };
    let mut members: Vec<(String, String)> = Vec::new();
    match g.below(3) {
        0 => {
            let by = unknown_spelling(g, &["robot", "person", "Agent", "agent ", ""], |text| {
                text == "agent"
            });
            members.push(("by".to_owned(), spelled(g, &by)));
            for key in ["agent", "approval"] {
                if g.flag() {
                    let value = if g.flag() {
                        let text = g.text();
                        spelled(g, &text)
                    } else {
                        g.json().get().to_owned()
                    };
                    members.push((key.to_owned(), value));
                }
            }
        }
        shape => {
            let (agent, approval) = if shape == 1 {
                let agent = unknown_agent(g);
                let approval = if g.flag() {
                    g.pick(&AgentApproval::ALL).as_str().to_owned()
                } else {
                    unknown_approval(g)
                };
                (agent, approval)
            } else {
                let agent = g.pick(&AgentName::ALL).as_str().to_owned();
                (agent, unknown_approval(g))
            };
            for (key, text) in [
                ("by", "agent"),
                ("agent", agent.as_str()),
                ("approval", approval.as_str()),
            ] {
                members.push((key.to_owned(), spelled(g, text)));
            }
        }
    }
    for key in distinct(g, 2) {
        members.push((key, g.json().get().to_owned()));
    }
    for at in (1..members.len()).rev() {
        members.swap(at, g.below(at + 1));
    }
    let members: Vec<String> = members
        .iter()
        .map(|(key, value)| format!("{}:{value}", spelled(g, key)))
        .collect();
    format!("{{{}}}", members.join(","))
}

/// Who started the run (contract 59, 8), in each form a header holds: none, a value this version
/// reads, or the member's text kept as received.
fn started_by(g: &mut Gen) -> Option<StartedByRecord> {
    match g.below(3) {
        0 => None,
        1 => Some(StartedByRecord::Read(StartedBy::Agent {
            agent: g.pick(&AgentName::ALL),
            approval: g.pick(&AgentApproval::ALL),
        })),
        _ => Some(StartedByRecord::Unrecognized(kept_started_by(g))),
    }
}

fn header(g: &mut Gen) -> Header {
    let source = g.pick(&[Source::Simulated, Source::Bench]);
    // Drawn in the order of the members, so the generator gives what it gave for a literal.
    let version = g.u32();
    let protocol = g.u32();
    let tool = record::tool(g.text(), g.text());
    let run = g.text();
    let started_utc = g.text();
    let clock = g.pick(&CLOCKS);
    let checked = g.list(3, Gen::text);
    let dut = record::dut_ref(g.name(), g.digest());
    let sim_model = g.maybe(Gen::digest);
    let registry = g.digest();
    let input_digest = g.digest();
    let inputs = g.list(4, |g| {
        record::input_ref(
            g.pick(&[
                InputKind::Test,
                InputKind::Dut,
                InputKind::Sim,
                InputKind::Type,
            ]),
            g.text(),
            g.digest(),
        )
    });
    let roles = g.list(3, |g| {
        let name = match TypeName::new(&format!("{}.{}", g.name().as_str(), g.name().as_str())) {
            Some(name) => name,
            None => panic!("not a type name"),
        };
        let role = g.name();
        let type_id = TypeId {
            name,
            major: g.u32(),
        };
        let driver = g.maybe(Gen::text);
        RoleRef {
            driver,
            ..record::role_ref(role, type_id, source)
        }
    });
    let flags = g.list(2, Gen::text);
    let started_by = started_by(g);
    Header {
        sim_model,
        started_by,
        ..record::header(
            version,
            protocol,
            tool,
            run,
            started_utc,
            source,
            clock,
            checked,
            dut,
            registry,
            input_digest,
            inputs,
            roles,
            flags,
        )
    }
}

/// One body of the line kind `kind`. The values are drawn in the order of the members of the
/// line, whatever order the builder of `hbs_record::fixtures` takes them in.
fn body(g: &mut Gen, kind: usize) -> EventBody {
    match kind {
        0 => EventBody::Header(header(g)),
        1 => EventBody::Refused(record::refused(
            RefusalStage::Preflight,
            g.list(3, |g| {
                let diagnostic = record::refused_diagnostic(
                    g.digest(),
                    Position {
                        line: g.u64() as usize,
                        column: g.u64() as usize,
                    },
                    ByteRange {
                        start: g.u64() as usize,
                        end: g.u64() as usize,
                    },
                    g.pick(&[Severity::Error, Severity::Warning, Severity::Unresolved]),
                    g.pick(&[Layer::Syntax, Layer::Structure, Layer::Binding]),
                    g.text(),
                );
                RefusedDiagnostic {
                    exceeded: g.maybe(note).map(Into::into),
                    ..diagnostic
                }
            }),
        )),
        2 => {
            let (at, clock) = timed(g, |g| Nanos(g.u64()));
            let kind = g.pick(&[
                FaultKind::LaunchFailed,
                FaultKind::HandshakeFailed,
                FaultKind::OpenFailed,
                FaultKind::PortLost,
                FaultKind::SimNotExited,
            ]);
            EventBody::Fault(FaultEvent {
                detail: detail(g),
                at,
                clock,
                ..record::fault_event(kind)
            })
        }
        3 => {
            let plan = record::safe_plan_event(
                g.name(),
                g.u64(),
                g.list(3, |g| {
                    record::safe_plan_line(g.text(), g.name(), g.u64(), g.u64())
                }),
                g.pick(&OUTCOMES),
            );
            EventBody::SafePlan(SafePlanEvent {
                detail: detail(g),
                ..plan
            })
        }
        4 => EventBody::Enter(record::enter(
            step(g),
            ScopeKind::Test,
            g.text(),
            Nanos(g.u64()),
            g.pick(&CLOCKS),
        )),
        5 => EventBody::Leave(record::leave(
            step(g),
            ScopeKind::Test,
            g.pick(&[
                Flow::RanToEnd,
                Flow::StoppedOnFail,
                Flow::StoppedOnError,
                Flow::PortLost,
            ]),
            Nanos(g.u64()),
            g.pick(&CLOCKS),
        )),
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
            let action =
                record::action_event(step(g), g.name(), g.name(), args, outcome, g.list(2, note));
            EventBody::Action(ActionEvent {
                t,
                clock,
                detail,
                ..action
            })
        }
        7 => {
            let (t, clock) = timed(g, Gen::span);
            let outcome = g.pick(&OUTCOMES);
            let values = if outcome == LineOutcome::Done {
                distinct_names(g, 3)
                    .into_iter()
                    .map(|field| {
                        record::read_value(
                            field,
                            g.value(),
                            g.pick(&ORIGINS),
                            g.interval(),
                            g.pick(&CLOCKS),
                        )
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let at_step = g.maybe(step);
            let read = record::read_event(
                g.name(),
                g.name(),
                g.pick(&[
                    ReadCause::Line,
                    ReadCause::Window,
                    ReadCause::Precondition,
                    ReadCause::SafeConfirm,
                ]),
                outcome,
                values,
            );
            EventBody::Read(ReadEvent {
                step: at_step,
                t,
                clock,
                detail: detail(g),
                ..read
            })
        }
        8 => EventBody::Wait(record::wait_event(
            step(g),
            g.span(),
            g.pick(&CLOCKS),
            g.u64(),
        )),
        9 => {
            let window = g.maybe(Gen::span);
            let evidence = g.maybe(Gen::interval);
            let clock = if window.is_some() || evidence.is_some() {
                Some(g.pick(&CLOCKS))
            } else {
                None
            };
            let at_step = step(g);
            let mode = g.pick(&[Mode::Expect, Mode::Always]);
            let value = g.maybe(Gen::value);
            let origin = g.maybe(|g| g.pick(&ORIGINS));
            let samples = g.u32();
            let gap = g.maybe(Gen::u64);
            let verdict = g.pick(&verdicts());
            EventBody::Verdict(VerdictEvent {
                window,
                evidence,
                clock,
                value: value.map(Into::into),
                origin,
                computed_from: None,
                gap,
                read_late: None,
                ..record::verdict_event(at_step, mode, samples, verdict)
            })
        }
        10 => {
            let (t, clock) = timed(g, Gen::span);
            let safe = record::safe_event(
                g.name(),
                g.pick(&OUTCOMES),
                g.list(3, |g| {
                    let line = record::safe_channel_line(g.text());
                    SafeChannelLine {
                        commanded: g.maybe(Gen::flag),
                        ..line
                    }
                }),
            );
            EventBody::Safe(SafeEvent {
                t,
                clock,
                detail: detail(g),
                ..safe
            })
        }
        11 => EventBody::EndState(record::end_state_event(
            g.name(),
            g.text(),
            g.pick(&[
                EndState::Confirmed,
                EndState::Commanded,
                EndState::Failed,
                EndState::Unknown,
            ]),
        )),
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
        match decode_line(&line, &UnitTable::product()) {
            Ok(received) => {
                assert!(standard, "read: {line}");
                assert_eq!(
                    encode_line(&received.value, &UnitTable::product()).as_deref(),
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

/// `text`, one JSON value, as `serde_json` writes it again (members in their order): the
/// spelling a writer that does not keep the text as received would give.
fn written_again(text: &str) -> String {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("{text}: {error}"),
    };
    match serde_json::to_string(&value) {
        Ok(again) => again,
        Err(error) => panic!("{text}: {error}"),
    }
}

/// Every kind of record line, generated, is read back as written with no unknown member and
/// written again as the same bytes. The header's `started_by` comes in its three forms (none, a
/// value this version reads, a text kept as received), and a kept text stands in the line byte
/// for byte. The slip it catches beyond the others: a kept text written again instead of as
/// received (`{"by":"röbot"}` as `{"by":"röbot"}`); the generator reaches kept texts that
/// `serde_json` writes in other bytes and kept texts with characters outside ASCII.
#[test]
fn every_generated_record_line_is_read_back_as_written() {
    let mut g = Gen(3);
    let (mut none, mut read_value, mut respelled, mut beyond_ascii) = (0, 0, 0, 0);
    for _ in 0..CASES {
        for kind in 0..=12 {
            let event = record::event(
                g.u64(),
                g.pick(&[Source::Simulated, Source::Bench]),
                body(&mut g, kind),
            );
            let line = match encode_line(&event, &UnitTable::product()) {
                Ok(line) => line,
                Err(error) => panic!("{event:?}: {error:?}"),
            };
            let read = match decode_line(&line, &UnitTable::product()) {
                Ok(read) => read,
                Err(error) => panic!("{line}: {error:?}"),
            };
            assert_eq!(read.value, event, "{line}");
            assert_eq!(read.unknown_fields, Vec::<String>::new(), "{line}");
            assert_eq!(
                encode_line(&read.value, &UnitTable::product()).as_deref(),
                Ok(line.as_str())
            );
            if let EventBody::Header(header) = &event.body {
                match &header.started_by {
                    None => none += 1,
                    Some(StartedByRecord::Read(_)) => read_value += 1,
                    Some(StartedByRecord::Unrecognized(text)) => {
                        assert!(
                            line.contains(&format!(",\"started_by\":{text},")),
                            "{text}: {line}"
                        );
                        if written_again(text) != *text {
                            respelled += 1;
                        }
                        if !text.is_ascii() {
                            beyond_ascii += 1;
                        }
                    }
                }
            }
        }
    }
    // The generator reaches every form, and kept texts that a writer writing them again changes.
    assert!(
        none > CASES / 8
            && read_value > CASES / 8
            && respelled > CASES / 8
            && beyond_ascii > CASES / 8,
        "none {none}, read {read_value}, respelled {respelled}, outside ASCII {beyond_ascii}"
    );
}

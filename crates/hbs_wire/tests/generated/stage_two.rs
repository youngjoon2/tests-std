//! Generated values of what contracts 29b and 29c added, written and read back (AGENTS.md 12,
//! as the stage-1 cases of the parent module): the bodies of bundle B, values with `as` in
//! `args`, `values` and `data`, the value conversions both ways for every kind of value, and the
//! record lines and members of part B, with values of every kind and quantities and unit values
//! kept as written. The same deterministic generator, fixed seeds, nothing stored between runs.

use super::{
    CLOCKS, Gen, ORIGINS, OUTCOMES, detail, distinct, distinct_names, round_trip, step, verdicts,
};
use hbs_record::fixtures as record;
use hbs_record::{
    ActionEvent, ActionOutcome, Enter, EventBody, FaultEvent, FaultKind, Flow, Header,
    IdentityCause, IdentityNote, ImageCause, ImageRef, InputKind, IterInfo, Leave, LetEvent,
    LetSource, LimitRefusal, LineLimitNote, LineOutcome, LineQuantity, LineThrough, LineValue,
    MarkEvent, Mode, PackItem, PackPlace, PackRef, PackUnit, PreconditionCause, PreflightRefusal,
    ReadCause, ReadEvent, ReadValue, RefusalError, RefusalStage, Refused, RefusedAbout,
    RefusedDiagnostic, RefusedPlace, RegionNote, ResourceEvent, ResourceOp, ResourceOutcome,
    RunSelection, SafeNothing, SafePlanEvent, ScopeKind, StreamEvent, StreamItemLine, StreamRef,
    SubscribeEvent, UnboundNote, UnfitArg, UnknownUnit, VerdictEvent, VerdictNote, WaitEvent,
};
use hbs_schema::{
    AddressRange, EffectClass, Layer, Name, Nanos, Origin, ScopeSeg, Severity, SkipReason, Source,
    StepRef, TypeName, UnitDecl, UnitTable, Value, ValueType,
};
use hbs_text::{ByteRange, Position};
use hbs_wire::device::{
    ArgValue, Credit, DataValue, Event, EventItem, Invoke, Invoked, Log, LogLevel, Mark, Marked,
    Outcome, Subscribe, Subscribed, Through, ValueKind, ValueOut, arg_from_wire, data_from_wire,
    data_to_wire, value_from_wire, value_out_to_wire, value_to_wire,
};
use hbs_wire::record::{decode_line, encode_line};
use hbs_wire::{Known, RawJson};

/// Symbols the product table does not hold: a quantity or a unit value in one is kept as
/// written.
const KEPT: [&str; 6] = ["rpm", "Volt", "v", "mV2", "x y", "\u{b0}C"];

impl Gen {
    /// A value of any kind this version spells.
    fn any_value(&mut self) -> Value {
        match self.below(10) {
            0 => Value::Quantity(self.quantity()),
            1 => Value::Word(self.name()),
            2 => Value::Int(self.decimal().mantissa()),
            3 => Value::Bool(self.flag()),
            4 => Value::Text(self.text()),
            5 => Value::Bytes((0..self.below(6)).map(|_| self.next() as u8).collect()),
            6 => Value::Address(self.u64()),
            7 => Value::Path(self.text()),
            8 => Value::Role(self.name()),
            _ => {
                let units = UnitTable::product();
                Value::Unit(self.pick(units.units()))
            }
        }
    }

    fn kept(&mut self) -> UnknownUnit {
        UnknownUnit {
            value: self.decimal(),
            symbol: self.pick(&KEPT).to_owned(),
        }
    }

    fn line_value(&mut self) -> LineValue {
        match self.below(5) {
            0 => LineValue::UnknownUnit(self.kept()),
            1 => LineValue::UnknownUnitValue {
                symbol: self.pick(&KEPT).to_owned(),
            },
            _ => LineValue::Known(self.any_value()),
        }
    }

    fn line_quantity(&mut self) -> LineQuantity {
        if self.flag() {
            LineQuantity::UnknownUnit(self.kept())
        } else {
            LineQuantity::Known(self.quantity())
        }
    }

    fn type_name(&mut self) -> TypeName {
        match TypeName::new(&format!(
            "{}.{}",
            self.name().as_str(),
            self.name().as_str()
        )) {
            Some(name) => name,
            None => panic!("not a type name"),
        }
    }

    fn kind(&mut self) -> Option<Known<ValueKind>> {
        self.maybe(|g| g.known(&ValueKind::ALL, ValueKind::parse))
    }
}

/// The declared type a value is read back with.
fn declared(value: &Value) -> ValueType {
    match value {
        Value::Quantity(quantity) => ValueType::Quantity(quantity.unit.dimension.clone()),
        Value::Word(word) => ValueType::Enum(vec![word.clone()]),
        Value::Int(_) => ValueType::Int,
        Value::Bool(_) => ValueType::Bool,
        Value::Text(_) => ValueType::Text,
        Value::Bytes(_) => ValueType::Bytes,
        Value::Address(_) => ValueType::Address,
        Value::Path(_) => ValueType::Path,
        Value::Role(_) => ValueType::Role(hbs_schema::fixtures::type_name("supply")),
        Value::Unit(_) => ValueType::Unit,
        other => panic!("a value the generator does not make: {other:?}"),
    }
}

/// Every value of every kind, spelled by the conversions of the three places and read back by
/// its declared type as itself (`hbs_wire.md` 4.1: one spelling, three places).
#[test]
fn every_generated_value_is_spelled_and_read_back_as_itself_in_the_three_places() {
    let units = UnitTable::product();
    let mut g = Gen(5);
    for _ in 0..CASES_VALUES {
        let value = g.any_value();
        let declared = declared(&value);
        let data = match data_to_wire(&value) {
            Ok(data) => data,
            Err(error) => panic!("{value:?}: {error:?}"),
        };
        assert_eq!(
            data_from_wire(&data, &declared, &units),
            Ok(value.clone()),
            "data {value:?}"
        );
        let arg = match value_to_wire(&value) {
            Ok(arg) => arg,
            Err(error) => panic!("{value:?}: {error:?}"),
        };
        assert_eq!(
            arg_from_wire(&arg, &declared, &units),
            Ok(value.clone()),
            "arg {value:?}"
        );
        let out = match value_out_to_wire(&value, g.pick(&ORIGINS), g.interval(), g.pick(&CLOCKS)) {
            Ok(out) => out,
            Err(error) => panic!("{value:?}: {error:?}"),
        };
        assert_eq!(
            value_from_wire(&out, &declared, &units),
            Ok(value.clone()),
            "value {value:?}"
        );
        // The three places spell it alike.
        assert_eq!(
            (data.value.get(), data.unit.as_ref(), data.kind.as_ref()),
            (arg.value.get(), arg.unit.as_ref(), arg.kind.as_ref())
        );
        round_trip(&Invoke {
            device: g.text(),
            endpoint: g.text(),
            call: g.text(),
            verb: g.text(),
            channel: None,
            args: vec![("v".to_owned(), arg.into())],
            deadline_ms: g.u64(),
            artifact_dir: None,
        });
        round_trip(&Invoked {
            outcome: Known::Known(Outcome::Done),
            values: vec![("v".to_owned(), out)],
            basis: None,
            artifacts: None,
        });
    }
}

const CASES_VALUES: usize = 2048;

fn data_value(g: &mut Gen) -> DataValue {
    DataValue {
        value: g.json(),
        unit: g.maybe(Gen::text),
        kind: g.kind(),
    }
}

/// An argument this version writes: a JSON string, or a JSON bool with `as`.
fn arg(g: &mut Gen) -> ArgValue {
    let kind = g.kind();
    let value = if kind.is_some() && g.flag() {
        RawJson::new(super::raw(if g.flag() { "true" } else { "false" }))
    } else {
        super::json_string(&g.text())
    };
    ArgValue {
        value,
        unit: g.maybe(Gen::text),
        kind,
    }
}

#[test]
fn every_generated_bundle_b_body_and_value_with_as_is_read_back_as_written() {
    let mut g = Gen(6);
    for _ in 0..super::CASES {
        round_trip(&Subscribe {
            device: g.text(),
            endpoint: g.text(),
            stream: g.text(),
            channel: g.maybe(Gen::text),
            credit: g.u64(),
        });
        round_trip(&Subscribed {
            subscription: g.text(),
        });
        round_trip(&Mark {
            subscription: g.text(),
        });
        round_trip(&Marked {
            mark_seq: g.u64(),
            t: g.interval(),
            clock: g.known(&CLOCKS, hbs_schema::ClockName::parse),
        });
        round_trip(&Credit {
            subscription: g.text(),
            credit: g.u64(),
        });
        let count = g.below(hbs_wire::device::EVENT_ITEMS_MAX + 1);
        let items = (0..count)
            .map(|_| EventItem {
                t: g.interval(),
                clock: g.known(&CLOCKS, hbs_schema::ClockName::parse),
                origin: g.known(&ORIGINS, Origin::parse),
                data: distinct(&mut g, 3)
                    .into_iter()
                    .map(|name| (name, data_value(&mut g)))
                    .collect(),
            })
            .collect();
        round_trip(&Event {
            subscription: g.text(),
            seq: g.u64(),
            items,
            through: g.maybe(|g| Through {
                ns: g.u64(),
                clock: g.known(&CLOCKS, hbs_schema::ClockName::parse),
            }),
        });
        round_trip(&Log {
            level: g.known(&LogLevel::ALL, LogLevel::parse),
            text: g.text(),
        });
        let args = distinct(&mut g, 4)
            .into_iter()
            .map(|name| (name, arg(&mut g).into()))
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
                    kind: g.kind(),
                    origin: g.known(&ORIGINS, Origin::parse),
                    t: g.interval(),
                    clock: g.known(&CLOCKS, hbs_schema::ClockName::parse),
                };
                (name, value)
            })
            .collect();
        round_trip(&Invoked {
            outcome: Known::Known(Outcome::Done),
            values,
            basis: None,
            artifacts: None,
        });
    }
}

fn named_values(g: &mut Gen, most: usize) -> Vec<(Name, LineValue)> {
    distinct_names(g, most)
        .into_iter()
        .map(|name| (name, g.line_value()))
        .collect()
}

fn line_note(g: &mut Gen) -> LineLimitNote {
    LineLimitNote {
        limit: g.text(),
        limit_kind: g.name(),
        bound: g.line_quantity(),
        got: g.line_quantity(),
        from: g.text(),
    }
}

/// A refusal of any kind this version writes, each with at least one entry where it lists them.
fn any_refusal(g: &mut Gen) -> RefusalError {
    match g.below(10) {
        0 => {
            let mut entries = g.list(3, |g| match g.below(3) {
                0 => LimitRefusal::AboveMax(line_note(g)),
                1 => LimitRefusal::Negative {
                    limit_kind: g.name(),
                    got: g.line_quantity(),
                    from: g.text(),
                },
                _ => LimitRefusal::Incomparable {
                    limit_kind: g.name(),
                    got: g.line_value(),
                    from: g.text(),
                },
            });
            entries.push(LimitRefusal::AboveMax(line_note(g)));
            RefusalError::LimitRefused(entries)
        }
        1 => RefusalError::LimitUnbound(vec![UnboundNote {
            limit_kind: g.name(),
            from: g.text(),
        }]),
        2 => RefusalError::PreconditionUnverified {
            reading: g.name(),
            cause: g.pick(&[
                PreconditionCause::ReadFailed,
                PreconditionCause::ReadRejected,
                PreconditionCause::ReadRefused,
                PreconditionCause::ReadNotSent,
                PreconditionCause::ReadUnknown,
                PreconditionCause::FieldMissing,
                PreconditionCause::ValueUnreadable,
                PreconditionCause::OriginLowered,
            ]),
        },
        3 => RefusalError::EffectRefused {
            effect: g.pick(&[EffectClass::Energize, EffectClass::Destructive]),
        },
        4 => RefusalError::GroupNotOffered { group: g.name() },
        5 => {
            let mut notes = g.list(2, |g| RegionNote {
                from: g.text(),
                range: AddressRange {
                    first: g.u64(),
                    last: g.u64(),
                },
            });
            notes.push(RegionNote {
                from: g.text(),
                range: AddressRange { first: 0, last: 0 },
            });
            RefusalError::OutsideRegion(notes)
        }
        6 => RefusalError::ImageUnavailable {
            from: g.text(),
            image: g.maybe(Gen::name),
            cause: g.pick(&[
                ImageCause::NoEntry,
                ImageCause::Missing,
                ImageCause::Unreadable,
                ImageCause::NoSegments,
            ]),
        },
        7 => RefusalError::IdentityMismatch(Box::new(IdentityNote {
            check: g.u32(),
            field: g.name(),
            expected: g.list(2, Gen::line_value),
            got: g.line_value(),
        })),
        8 => {
            let mut entries = g.list(2, |g| UnfitArg {
                from: g.text(),
                got: g.line_value(),
            });
            entries.push(UnfitArg {
                from: g.text(),
                got: g.line_value(),
            });
            RefusalError::ArgUnfit(entries)
        }
        _ => RefusalError::IdentityUnverified {
            check: g.u32(),
            cause: g.pick(&[
                IdentityCause::ReadFailed,
                IdentityCause::ReadRefused,
                IdentityCause::NotKnown,
                IdentityCause::OriginWeak,
                IdentityCause::ValueUnreadable,
            ]),
        },
    }
}

fn timed<T>(
    g: &mut Gen,
    make: impl FnOnce(&mut Gen) -> T,
) -> (Option<T>, Option<hbs_schema::ClockName>) {
    super::timed(g, make)
}

fn later_step(g: &mut Gen) -> StepRef {
    let mut at = step(g);
    let index = g.u32();
    at.path.push(g.pick(&[
        ScopeSeg::Step(index),
        ScopeSeg::Call(index),
        ScopeSeg::Iter(index),
    ]));
    at
}

fn header(g: &mut Gen) -> Header {
    let base = super::header(g);
    let packs = g.list(3, |g| {
        if g.flag() {
            PackItem::NotRead {
                place: g.pick(&[PackPlace::Product, PackPlace::User, PackPlace::Project]),
            }
        } else {
            PackItem::Pack(PackRef {
                id: g.type_name(),
                version: g.text(),
                digest: g.digest(),
                state: g.text(),
            })
        }
    });
    let units = g.list(3, |g| PackUnit {
        pack: g.type_name(),
        unit: UnitDecl {
            symbol: g.text(),
            dimension: g.text(),
            factor: g.decimal(),
        },
    });
    let selection = RunSelection {
        tests: g.list(2, Gen::text),
        tags: g.list(2, Gen::name),
    };
    let images = g.list(2, |g| ImageRef {
        name: g.name(),
        input: g.digest(),
    });
    let mut inputs = base.inputs.clone();
    for input in &mut inputs {
        input.kind = g.pick(&[
            InputKind::Test,
            InputKind::Import,
            InputKind::Procedure,
            InputKind::ListedDut,
        ]);
    }
    Header {
        inputs,
        packs,
        units,
        selection,
        images,
        ..base
    }
}

/// One body of the line kinds and members of part B, `kind` picking the line kind.
fn body(g: &mut Gen, kind: usize) -> EventBody {
    match kind {
        0 => EventBody::Header(header(g)),
        1 => {
            let diagnostics = g.list(3, |g| RefusedDiagnostic {
                input: g.digest(),
                position: Position {
                    line: g.u64() as usize,
                    column: g.u64() as usize,
                },
                range: ByteRange {
                    start: g.u64() as usize,
                    end: g.u64() as usize,
                },
                severity: g.pick(&[Severity::Error, Severity::Unresolved]),
                layer: g.pick(&[Layer::Syntax, Layer::Structure, Layer::Binding]),
                kind: g.text(),
                exceeded: g.maybe(line_note),
                about: g.maybe(|g| match g.below(3) {
                    0 => RefusedAbout::Profile(g.name()),
                    1 => RefusedAbout::SafeOrder {
                        profile: g.name(),
                        name: g.name(),
                    },
                    _ => RefusedAbout::File(g.digest()),
                }),
            });
            let preflight = g.list(3, |g| PreflightRefusal {
                kind: g.text(),
                subject: g.text(),
                place: g.maybe(|g| RefusedPlace {
                    input: g.digest(),
                    position: Position {
                        line: g.u64() as usize,
                        column: g.u64() as usize,
                    },
                    range: ByteRange {
                        start: g.u64() as usize,
                        end: g.u64() as usize,
                    },
                }),
            });
            EventBody::Refused(Refused {
                session: None,
                stage: RefusalStage::Preflight,
                diagnostics,
                preflight,
            })
        }
        2 => {
            let (at, clock) = timed(g, |g| Nanos(g.u64()));
            EventBody::Fault(FaultEvent {
                detail: detail(g),
                at,
                clock,
                ..record::fault_event(FaultKind::IdentityMismatch)
            })
        }
        3 => {
            let plan = g.list(1, |g| {
                record::safe_plan_line(g.text(), g.name(), g.u64(), g.u64())
            });
            let nothing = if plan.is_empty() {
                g.maybe(|g| {
                    if g.flag() {
                        SafeNothing::Position(g.name())
                    } else {
                        SafeNothing::NoneDeclared
                    }
                })
            } else {
                None
            };
            EventBody::SafePlan(SafePlanEvent {
                detail: detail(g),
                nothing,
                ..record::safe_plan_event(g.name(), g.u64(), plan, g.pick(&OUTCOMES))
            })
        }
        4 => {
            let scope = g.pick(&[
                ScopeKind::Test,
                ScopeKind::FileSetup,
                ScopeKind::FileTeardown,
                ScopeKind::Step,
                ScopeKind::Call,
                ScopeKind::Iteration,
            ]);
            let iter = if scope == ScopeKind::Iteration {
                g.maybe(|g| IterInfo {
                    index: g.u32(),
                    count: g.maybe(Gen::u32),
                    vars: named_values(g, 3),
                })
            } else {
                None
            };
            EventBody::Enter(Enter {
                step: later_step(g),
                scope,
                title: g.maybe(Gen::text),
                at: Nanos(g.u64()),
                clock: g.pick(&CLOCKS),
                iter,
            })
        }
        5 => {
            let flow = g.pick(&[
                Flow::RanToEnd,
                Flow::StoppedOnWatch,
                Flow::Skipped,
                Flow::FileSetupFailed,
            ]);
            let reason = if flow == Flow::Skipped {
                g.maybe(|g| g.pick(&[SkipReason::NotApplicable, SkipReason::FeatureMissing]))
            } else {
                None
            };
            EventBody::Leave(Leave {
                step: later_step(g),
                scope: ScopeKind::Step,
                flow,
                at: Nanos(g.u64()),
                clock: g.pick(&CLOCKS),
                reason,
            })
        }
        6 => {
            let (t, clock) = timed(g, Gen::span);
            let (outcome, detail) = if g.flag() {
                (ActionOutcome::Issued(g.pick(&OUTCOMES)), detail(g))
            } else {
                (ActionOutcome::Refused(any_refusal(g)), None)
            };
            EventBody::Action(ActionEvent {
                step: later_step(g),
                role: g.name(),
                verb: g.name(),
                args: named_values(g, 3),
                t,
                clock,
                outcome,
                below_min: g.list(2, line_note),
                detail,
                engine_release: g.flag(),
            })
        }
        7 => {
            let refused = g.flag();
            let (t, clock) = if refused {
                (None, None)
            } else {
                timed(g, Gen::span)
            };
            let outcome = if refused {
                ActionOutcome::Refused(any_refusal(g))
            } else {
                ActionOutcome::Issued(g.pick(&OUTCOMES))
            };
            let values = if outcome == ActionOutcome::Issued(LineOutcome::Done) {
                distinct_names(g, 3)
                    .into_iter()
                    .map(|field| ReadValue {
                        field,
                        value: g.line_value(),
                        origin: g.pick(&ORIGINS),
                        t: g.interval(),
                        clock: g.pick(&CLOCKS),
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let detail = if refused { None } else { detail(g) };
            EventBody::Read(ReadEvent {
                step: g.maybe(later_step),
                role: g.name(),
                reading: g.name(),
                cause: g.pick(&[
                    ReadCause::Watch,
                    ReadCause::Let,
                    ReadCause::WaitUntil,
                    ReadCause::Identity,
                ]),
                t,
                clock,
                outcome,
                values,
                detail,
                args: named_values(g, 3),
                handle: None,
                basis: None,
            })
        }
        8 => {
            let until_met = g.flag();
            let late = if until_met { None } else { g.maybe(Gen::u64) };
            EventBody::Wait(WaitEvent {
                step: later_step(g),
                t: g.span(),
                clock: g.pick(&CLOCKS),
                late,
                until_met,
            })
        }
        9 => {
            let window = g.maybe(Gen::span);
            let evidence = g.maybe(Gen::interval);
            let clock = if window.is_some() || evidence.is_some() {
                Some(g.pick(&CLOCKS))
            } else {
                None
            };
            EventBody::Verdict(VerdictEvent {
                unrun: None,
                step: later_step(g),
                mode: g.pick(&[
                    Mode::Never,
                    Mode::WatchAlways,
                    Mode::WatchNever,
                    Mode::Let,
                    Mode::WaitUntil,
                ]),
                ordinal: None,
                window,
                evidence,
                clock,
                value: g.maybe(Gen::line_value),
                origin: g.maybe(|g| g.pick(&ORIGINS)),
                computed_from: None,
                samples: g.u32(),
                gap: g.maybe(Gen::u64),
                read_late: None,
                verdict: g.pick(&verdicts()),
                hold: g.maybe(Gen::u64),
                through: g.maybe(|g| Nanos(g.u64())),
                notes: g.list(1, |_| VerdictNote::StimulusUnconfirmed),
                basis: None,
            })
        }
        10 => {
            let (t, clock) = timed(g, Gen::span);
            EventBody::Subscribe(SubscribeEvent {
                stream: StreamRef(g.u32()),
                role: g.name(),
                reading: g.name(),
                t,
                clock,
                outcome: g.pick(&OUTCOMES),
                detail: detail(g),
            })
        }
        11 => {
            let (t, clock) = timed(g, Gen::span);
            let outcome = g.pick(&OUTCOMES);
            let mark_seq = if outcome == LineOutcome::Done {
                g.maybe(Gen::u64)
            } else {
                None
            };
            EventBody::Mark(MarkEvent {
                stream: StreamRef(g.u32()),
                step: later_step(g),
                mark_seq,
                t,
                clock,
                outcome,
                detail: detail(g),
            })
        }
        12 => {
            let items = g.list(3, |g| {
                if g.flag() {
                    StreamItemLine::Raw(g.text())
                } else {
                    StreamItemLine::Understood {
                        t: g.interval(),
                        clock: g.pick(&CLOCKS),
                        origin: g.pick(&ORIGINS),
                        data: named_values(g, 3),
                    }
                }
            });
            let through = g.maybe(|g| {
                if g.flag() {
                    LineThrough::Understood {
                        ns: Nanos(g.u64()),
                        clock: g.pick(&CLOCKS),
                    }
                } else {
                    LineThrough::Raw {
                        ns: Nanos(g.u64()),
                        clock: g.text(),
                    }
                }
            });
            EventBody::Stream(StreamEvent {
                unknown_fields: Vec::new(),

                stream: StreamRef(g.u32()),
                seq: g.u64(),
                at: Nanos(g.u64()),
                clock: g.pick(&CLOCKS),
                items,
                through,
            })
        }
        13 => {
            let (evidence, clock) = timed(g, Gen::interval);
            // Every source of record version 2 (FX-ENG4): a copied name may lack its origin.
            let (source, origin) = match g.pick(&[0u8, 1, 2]) {
                0 => (
                    LetSource::Reading {
                        role: g.name(),
                        reading: g.name(),
                    },
                    Some(g.pick(&ORIGINS)),
                ),
                1 => (
                    LetSource::Command {
                        command: format!("{}@{}", g.name().as_str(), g.u64() % 4),
                        output: g.name(),
                    },
                    Some(g.pick(&ORIGINS)),
                ),
                _ => (LetSource::From(g.name()), g.maybe(|g| g.pick(&ORIGINS))),
            };
            EventBody::Let(LetEvent {
                step: later_step(g),
                name: g.name(),
                source,
                value: g.line_value(),
                origin,
                computed_from: None,
                evidence,
                clock,
            })
        }
        _ => {
            let op = g.pick(&[ResourceOp::Start, ResourceOp::Stop, ResourceOp::Attach]);
            EventBody::Resource(ResourceEvent {
                step: g.maybe(later_step),
                op,
                handle: g.name(),
                reading: if op == ResourceOp::Start {
                    g.maybe(|g| (g.name(), g.name()))
                } else {
                    None
                },
                outcome: g.pick(&[
                    ResourceOutcome::Done,
                    ResourceOutcome::NotStarted,
                    ResourceOutcome::Failed,
                ]),
                engine_release: g.flag(),
                path: if op == ResourceOp::Attach {
                    g.maybe(Gen::nonempty_text)
                } else {
                    None
                },
                items: if op == ResourceOp::Start {
                    None
                } else {
                    g.maybe(Gen::u64)
                },
                detail: detail(g),
                session: None,
            })
        }
    }
}

/// Every generated line of part B is written with the product table and read back as itself
/// with no unknown member, and written again as the same bytes; values of every kind and
/// quantities kept as written stand in every place.
#[test]
fn every_generated_part_b_line_is_read_back_as_written() {
    let units = UnitTable::product();
    let mut g = Gen(7);
    for _ in 0..super::CASES {
        for kind in 0..=14 {
            let event = record::event(
                g.u64(),
                g.pick(&[Source::Simulated, Source::Bench]),
                body(&mut g, kind),
            );
            let line = match encode_line(&event, &units) {
                Ok(line) => line,
                Err(error) => panic!("{event:?}: {error:?}"),
            };
            let read = match decode_line(&line, &units) {
                Ok(read) => read,
                Err(error) => panic!("{line}: {error:?}"),
            };
            assert_eq!(read.value, event, "{line}");
            assert_eq!(read.unknown_fields, Vec::<String>::new(), "{line}");
            assert_eq!(
                encode_line(&read.value, &units).as_deref(),
                Ok(line.as_str())
            );
        }
    }
}

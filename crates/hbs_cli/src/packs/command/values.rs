//! The values of a code command's messages, shared by the run host and `hbs pack test`. A fault
//! is a [`Fault`]: its detail is what the run host gives the engine and its record, the bytes of
//! before; its words say the same in each language for `hbs pack test`'s console (package
//! FU3-ENG E3).
use hbs_catalog::{CommandLookup, Registry};
use hbs_engine::{
    CallReply, Observed, UnknownCause,
    command::{self, Callback, Launch},
};
use hbs_link::command::{CallbackBody, Fault};
use hbs_schema::{ClockName, Detail, Name, Nanos, Origin, TimeInterval, Value};
use hbs_wire::{
    Known,
    command::{CommandOutput, Finished, Run},
    device::{self, Outcome},
};

/// A fault said in both languages, its English words the detail of before.
macro_rules! fault {
    ($english:literal, $korean:literal $(, $arg:expr)* $(,)?) => {
        Fault::said(hbs_schema::human_text!($english, $korean $(, $arg)*))
    };
}

pub(crate) fn run(launch: &Launch, now: Nanos) -> Result<Run, Fault> {
    let duration = launch
        .deadline
        .0
        .checked_sub(now.0)
        .filter(|n| *n > 0)
        .ok_or_else(|| fault!("command deadline elapsed", "명령의 기한이 지났다"))?;
    Ok(Run {
        command: launch.command.as_text(),
        deadline_ms: duration.div_ceil(1_000_000),
        roles: launch
            .roles
            .iter()
            .map(|(a, b)| (a.as_str().into(), b.as_str().into()))
            .collect(),
        args: launch
            .args
            .iter()
            .map(|(n, v)| {
                device::value_to_wire(v)
                    .map(|w| (n.as_str().into(), w.into()))
                    .map_err(|e| Fault::unencodable(&e))
            })
            .collect::<Result<_, _>>()?,
        artifact_dir: None,
    })
}
pub(crate) fn callback<'a>(
    body: CallbackBody,
    launch: &Launch,
    reg: &Registry,
    role_type: impl Fn(&Name) -> Option<&'a hbs_schema::TypeId>,
) -> Result<Callback, String> {
    hbs_link::command::bind_callback(body, launch, reg.units(), |actual, member, raw_args| {
        let actual_type = role_type(actual).ok_or("role_not_open")?;
        let kind = reg.type_by_id(actual_type).ok_or("unknown_type")?;
        let params = kind
            .verb(member)
            .map(|v| &v.params)
            .or_else(|| kind.reading(member).map(|r| &r.params))
            .ok_or("unknown_member")?;
        let mut args = Vec::new();
        for (key, raw) in raw_args {
            let p = params
                .iter()
                .find(|p| p.name.as_str() == key)
                .ok_or("unknown_parameter")?;
            let v = device::arg_from_wire(&raw, &p.value_type, reg.units())
                .map_err(|_| "invalid_value")?;
            args.push((p.name.clone(), v));
        }
        Ok(args)
    })
}
pub(crate) fn invoked(reply: &CallReply) -> Result<device::Invoked, Fault> {
    let (outcome, values) = match reply {
        CallReply::Done { values } | CallReply::Aggregate { values, .. } => {
            (Outcome::Done, values.as_slice())
        }
        CallReply::Failed { .. } => (Outcome::Failed, &[][..]),
        CallReply::DeviceRejected { .. } => (Outcome::Rejected, &[][..]),
        _ => {
            return Err(Fault::kept(
                format!("callback has no device outcome: {reply:?}"),
                hbs_schema::human_text!(
                    "the engine's answer to the callback has no device outcome",
                    "콜백에 준 엔진의 답에 장비 결과가 없다"
                ),
            ));
        }
    };
    Ok(device::Invoked {
        outcome: Known::Known(outcome),
        values: values
            .iter()
            .map(|v| {
                device::value_out_to_wire(&v.value, v.origin, v.t, v.clock)
                    .map(|w| (v.name.as_str().into(), w))
                    .map_err(|e| Fault::unencodable(&e))
            })
            .collect::<Result<_, _>>()?,
        // What an aggregate reading's values stand on goes with them.
        basis: reply.basis().map(|basis| hbs_wire::session::Basis {
            samples: basis.samples,
            lost: basis.lost,
            from_ns: basis.from.0,
            to_ns: basis.to.0,
            clock: Known::Known(basis.clock),
        }),
        artifacts: None,
    })
}
pub(crate) fn lost(cause: UnknownCause, detail: String) -> CallReply {
    CallReply::Unknown {
        cause,
        detail: Detail {
            kind: cause.as_str().into(),
            text: Some(detail),
        },
    }
}
/// The reply of a command's `finished` message, checked against its declaration and its callback
/// evidence, on the run clock `run_clock`: an output below `setpoint_readback` is stamped `now`
/// on it. A bench's clock is the engine's; a simulation's is virtual (FR judgment D-8), as is a
/// pack test's. A measured or read-back output keeps the instant and the clock of its callback
/// evidence. A computed output (contract change P2-C, ADR 0059) is held against the type and the
/// unit its declaration gives in this call (`hbs_engine::command::place_in_call`) and its origin
/// must be the declared `computed`; it has no device time, so it is stamped `now`, the moment the
/// engine took the result. The `detail` of an outcome that is not `done` is the pack's word for
/// why: it becomes the text of the reply's detail, the outcome its kind; without one the kind is
/// `command-outcome` and the text the outcome, as before.
pub(crate) fn finished_on(
    launch: &Launch,
    done: Finished,
    reg: &Registry,
    evidence: &[Observed],
    now: Nanos,
    run_clock: ClockName,
) -> Result<CallReply, Fault> {
    let CommandLookup::Found(def) = reg.command(&launch.command.name) else {
        return Err(fault!("command declaration missing", "명령의 선언이 없다"));
    };
    if def.id != launch.command {
        return Err(fault!(
            "command declaration changed",
            "명령의 선언이 바뀌었다"
        ));
    }
    if !matches!(done.outcome, Known::Known(Outcome::Done)) {
        if !done.outputs.is_empty() {
            return Err(fault!(
                "unsuccessful command returned outputs",
                "성공하지 않은 명령이 출력을 돌려주었다"
            ));
        }
        let outcome = match &done.outcome {
            Known::Known(k) => k.as_str().to_owned(),
            Known::Unrecognized(raw) => raw.clone(),
        };
        let d = match done.detail {
            Some(detail) => Detail {
                kind: outcome,
                text: Some(detail),
            },
            None => Detail {
                kind: "command-outcome".into(),
                text: Some(outcome),
            },
        };
        return match done.outcome {
            Known::Known(Outcome::Rejected) => Ok(CallReply::AdapterRejected { detail: d }),
            Known::Known(Outcome::Failed) => Ok(CallReply::Failed { detail: d }),
            _ => Err(fault!("unknown command outcome", "모르는 명령의 결과")),
        };
    }
    if done.outputs.len() != def.outputs.len()
        || def.outputs.iter().any(|f| {
            done.outputs
                .iter()
                .filter(|(n, _)| n == f.name.as_str())
                .count()
                != 1
        })
    {
        return Err(fault!(
            "output names differ from the declaration",
            "출력의 이름이 선언과 다르다"
        ));
    }
    let read_fault = |e: device::ValueFault| {
        Fault::kept(
            format!("{e:?}"),
            hbs_schema::language::LocalizedText::render(|lang| {
                hbs_link::words::value_fault_in(&e, lang)
            }),
        )
    };
    let mut values = Vec::new();
    for (key, raw) in done.outputs {
        let o = def
            .outputs
            .iter()
            .find(|o| o.name.as_str() == key)
            .ok_or_else(|| fault!("unexpected command output", "예상하지 않은 명령의 출력"))?;
        // The type and the unit the declaration gives this output in this call: a `like` or
        // `like_unit` output follows an argument (ADR 0059).
        let place =
            command::place_in_call(&o.value_type, &o.name, &launch.args).ok_or_else(|| {
                fault!(
                    "the call's arguments give the output no type",
                    "호출의 인자가 출력의 타입을 정하지 않는다"
                )
            })?;
        let unit = command::unit_in_call(o, &launch.args);
        let differs = |value: &Value| {
            unit.as_ref()
                .is_some_and(|u| !matches!(value, Value::Quantity(q) if &q.unit == u))
        };
        let raw = match raw {
            CommandOutput::Computed(computed) => {
                let value = device::computed_from_wire(&computed, &place, reg.units())
                    .map_err(read_fault)?;
                if o.origin != Some(Origin::Computed) || differs(&value) {
                    return Err(fault!(
                        "output origin or unit differs from the declaration",
                        "출력의 출처나 단위가 선언과 다르다"
                    ));
                }
                values.push(Observed {
                    name: o.name.clone(),
                    value,
                    origin: Origin::Computed,
                    t: TimeInterval {
                        earliest: None,
                        latest: now,
                    },
                    clock: run_clock,
                });
                continue;
            }
            CommandOutput::Observed(raw) => raw,
        };
        let Known::Known(origin) = raw.origin else {
            return Err(fault!("unknown output origin", "출력의 출처를 모른다"));
        };
        let Known::Known(clock) = raw.clock else {
            return Err(fault!("unknown output clock", "출력의 시계를 모른다"));
        };
        let value = device::value_from_wire(&raw, &place, reg.units()).map_err(read_fault)?;
        if o.origin.is_none_or(|ceiling| !origin.at_most(&ceiling)) || differs(&value) {
            return Err(fault!(
                "output origin or unit differs from the declaration",
                "출력의 출처나 단위가 선언과 다르다"
            ));
        }
        let observed = |v: &Observed| v.value == value && origin.at_most(&v.origin);
        let measured = matches!(
            (origin.rank(), Origin::SetpointReadback.rank()),
            (Some(rank), Some(readback)) if rank >= readback
        );
        let (t, clock) = if measured {
            let mut matches = evidence.iter().filter(|v| observed(v));
            let first = matches.next().ok_or_else(|| {
                fault!(
                    "reported measurement has no matching callback evidence",
                    "보고한 측정에 맞는 콜백의 증거가 없다"
                )
            })?;
            let actual = if matches.next().is_none() {
                first
            } else {
                let ambiguous = || {
                    fault!(
                        "ambiguous source observation",
                        "근거가 되는 관찰이 하나로 정해지지 않는다"
                    )
                };
                let mut exact = evidence
                    .iter()
                    .filter(|v| observed(v) && v.t == raw.t && v.clock == clock);
                let choice = exact.next().ok_or_else(ambiguous)?;
                if exact.next().is_some() {
                    return Err(ambiguous());
                }
                choice
            };
            (actual.t, actual.clock)
        } else {
            (
                TimeInterval {
                    earliest: None,
                    latest: now,
                },
                run_clock,
            )
        };
        values.push(Observed {
            name: o.name.clone(),
            value,
            origin,
            t,
            clock,
        });
    }
    Ok(CallReply::Done { values })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn launch(deadline: u64) -> Launch {
        Launch {
            invocation: hbs_engine::command::Invocation(7),
            pack: hbs_schema::TypeName::new("sample").unwrap(),
            command: hbs_catalog::CommandId {
                name: hbs_schema::TypeName::new("sample.spin_sample").unwrap(),
                major: Some(1),
            },
            args: Vec::new(),
            roles: Vec::new(),
            deadline: Nanos(deadline),
        }
    }

    #[test]
    fn command_timeout_is_the_remaining_positive_interval_rounded_up_in_milliseconds() {
        let launch = launch(3_000_001);
        for (now, ms) in [(0, 4), (1, 3), (1_000_000, 3), (3_000_000, 1)] {
            assert_eq!(run(&launch, Nanos(now)).unwrap().deadline_ms, ms);
        }
        assert!(run(&launch, launch.deadline).is_err());
    }

    /// FU3-ENG E3: a fault both hosts meet keeps, as the detail the run host gives the engine
    /// and its record, the bytes of before (the English text, and the `Debug` form where it was
    /// one), while its words for `hbs pack test` are in each language with no `Debug` form. The
    /// slips: the record's detail changed (a word, a language), the console's words left in
    /// English or showing the reply's `Debug` form.
    #[test]
    fn a_shared_fault_keeps_the_records_bytes_and_has_words_in_each_language() {
        let elapsed = run(&launch(3_000_001), Nanos(3_000_001)).unwrap_err();
        assert_eq!(elapsed.detail, "command deadline elapsed");
        assert_eq!(elapsed.words.english, "command deadline elapsed");
        assert_eq!(elapsed.words.korean, "명령의 기한이 지났다");
        let reply = CallReply::NotSent {
            detail: Detail {
                kind: "deadline".into(),
                text: None,
            },
        };
        let unanswerable = invoked(&reply).unwrap_err();
        assert_eq!(
            unanswerable.detail,
            format!("callback has no device outcome: {reply:?}")
        );
        assert_eq!(
            unanswerable.words.korean,
            "콜백에 준 엔진의 답에 장비 결과가 없다"
        );
        for words in [&unanswerable.words.english, &unanswerable.words.korean] {
            assert!(
                !words.contains("NotSent") && !words.contains('{'),
                "{words}"
            );
        }
        let missing = finished_on(
            &launch(3_000_001),
            Finished {
                outcome: Known::Known(Outcome::Done),
                outputs: Vec::new(),
                detail: None,
                artifacts: None,
            },
            &Registry::new(Vec::new(), hbs_schema::UnitTable::product()).unwrap(),
            &[],
            Nanos(0),
            ClockName::Virtual,
        )
        .unwrap_err();
        assert_eq!(missing.detail, "command declaration missing");
        assert_eq!(missing.words.korean, "명령의 선언이 없다");
    }

    fn spanned(text: &str) -> hbs_schema::Spanned<String> {
        hbs_schema::Spanned {
            value: text.to_owned(),
            range: hbs_text::ByteRange {
                start: 0,
                end: text.len(),
            },
        }
    }

    /// The pack `lab` with two commands of one output `value` in volts and no argument:
    /// `lab.peek@1` of the device origin `measured` and `lab.half@1` computed (ADR 0059).
    fn lab_registry() -> Registry {
        let command = |id: &str, origin: Origin| hbs_catalog::CodeDeclaration {
            id: spanned(id),
            roles: Vec::new(),
            params: Vec::new(),
            outputs: vec![hbs_catalog::CodeOutput {
                name: Name::new("value").unwrap(),
                kind: Some(hbs_catalog::CodeOutputKind::Unit("V".to_owned())),
                origin,
                class: spanned("level"),
            }],
            effects: Vec::new(),
            host_only: true,
            source: "host test declaration".into(),
        };
        let pack = hbs_catalog::PackPart {
            place: hbs_catalog::PackPlace::Project,
            folder: "lab".to_owned(),
            manifest: Some(hbs_catalog::ManifestPart {
                csv_map: None,
                id: hbs_schema::TypeName::new("lab").unwrap(),
                version: "1.0.0".to_owned(),
                license: "MIT".to_owned(),
                has_program_driver: false,
                code_commands: vec![
                    command("lab.peek@1", Origin::Measured),
                    command("lab.half@1", Origin::Computed),
                ],
                drivers: Vec::new(),
            }),
            state: hbs_catalog::PackState::Enabled,
            digest: hbs_schema::Digest::new(&format!("sha256:{}", "e".repeat(64))),
            pin: hbs_catalog::PinFit::NotPinned,
            types: Vec::new(),
            groups: Vec::new(),
            problems: Vec::new(),
        };
        let registry = Registry::build(
            hbs_catalog::RegistryParts {
                packs: vec![pack],
                vendor: Vec::new(),
                type_pins: Vec::new(),
                unmatched_pins: Vec::new(),
                not_read: Vec::new(),
                problems: Vec::new(),
            },
            hbs_schema::UnitTable::product(),
        );
        assert_eq!(registry.problems(), []);
        registry
    }

    /// The result of `command` with the one output `value` = 0.5 V, computed or with `origin`.
    fn finished_with(command: &str, output: Option<Origin>) -> Result<CallReply, Fault> {
        let volts = Value::Quantity(hbs_schema::Quantity {
            value: hbs_schema::Decimal::parse("0.5").unwrap(),
            unit: hbs_schema::UnitTable::product()
                .lookup("V")
                .unwrap()
                .clone(),
        });
        let t = TimeInterval {
            earliest: None,
            latest: Nanos(0),
        };
        let raw = device::value_out_to_wire(
            &volts,
            output.unwrap_or(Origin::Measured),
            t,
            ClockName::Virtual,
        )
        .unwrap();
        let value = match output {
            None => CommandOutput::Computed(hbs_wire::command::ComputedValue {
                value: raw.value,
                unit: raw.unit,
                kind: raw.kind,
            }),
            Some(_) => CommandOutput::Observed(raw),
        };
        let mut launch = launch(3_000_001);
        launch.pack = hbs_schema::TypeName::new("lab").unwrap();
        launch.command = hbs_catalog::CommandId {
            name: hbs_schema::TypeName::new(command).unwrap(),
            major: Some(1),
        };
        finished_on(
            &launch,
            Finished {
                outcome: Known::Known(Outcome::Done),
                outputs: vec![("value".to_owned(), value)],
                detail: None,
                artifacts: None,
            },
            &lab_registry(),
            &[],
            Nanos(0),
            ClockName::Virtual,
        )
    }

    /// The host holds an output's origin against its declaration (ADR 0059, review F3): a
    /// computed value from a command whose output is declared of a device origin is not
    /// understood, and so is a value of a device origin from a computed command; the computed
    /// value of the computed command is taken with the engine's instant and the run's clock.
    /// The slips: a computed value taken for a measurement (the device origin's arm not
    /// reached), a device's value taken for a computation.
    #[test]
    fn an_output_whose_origin_is_not_its_declarations_is_not_understood() {
        let differs = "output origin or unit differs from the declaration";
        let computed_for_measured = finished_with("lab.peek", None).unwrap_err();
        assert_eq!(computed_for_measured.detail, differs);
        let measured_for_computed = finished_with("lab.half", Some(Origin::Measured)).unwrap_err();
        assert_eq!(measured_for_computed.detail, differs);
        let Ok(CallReply::Done { values }) = finished_with("lab.half", None) else {
            panic!("the computed command's computed value is understood");
        };
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].origin, Origin::Computed);
        assert_eq!(values[0].clock, ClockName::Virtual);
    }
}

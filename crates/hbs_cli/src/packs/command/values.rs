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
                    .map(|w| (n.as_str().into(), w))
                    .map_err(|e| Fault::unencodable(&e))
            })
            .collect::<Result<_, _>>()?,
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
        CallReply::Done { values } => (Outcome::Done, values.as_slice()),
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
}

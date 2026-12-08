//! The guard (description document, section 6) on the process-free cases of section 11:
//! `limit_runtime`, `limit_rules`, `unbound_runtime`, `effect_refused` and the seven
//! `precondition_<cause>`, and the rules of the limit table, and their order, on arguments and
//! read-back fields.
//! The guard refuses and never trims: a refused call has no `Effect::Call`, so it is not in the
//! port's call log, and its action line has no time.

use hbs_bench::fixtures::{dut_board_a, dut_no_feeds};
use hbs_bench::{DutProfile, Rail, UnguardedRef};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::{registry_std, registry_with_destructive, supply_v1, verb};
use hbs_engine::{CallParts, CallReply, Input, UnknownCause};
use hbs_plan::fixtures::plan_limit_static;
use hbs_record::fixtures::unbound_note;
use hbs_record::{
    EventBody, Flow, LimitRefusal, LimitRule, LineOutcome, PreconditionCause, ReadCause,
    RefusalError,
};
use hbs_schema::fixtures::{amps, name, unit, volts};
use hbs_schema::{DiagnosticData, EffectClass, Nanos, Origin, Quantity, UnitTable, Value, Verdict};
use hbs_script::fixtures::TEXT_LIMIT_STATIC;

use crate::harness::{
    Hooked, Ran, Twin, detail as port_detail, drive, engine, observed, point, started,
};
use crate::lines::{
    In, a, actions, assert_lines, at, enter, leave, note, read, refused, runnable_of, safe_plan,
    safed, setpoint, span, tests_of, v, value, word,
};

const ON: &str = "uses supply main\n\ntest Switch on\n  main.on\n";
const SET: &str = "uses supply main\n\ntest Set\n  main.set voltage=12V limit=2A\n";
const ERASE: &str = "uses supply main\n\ntest Erase\n  main.erase\n";

/// The plan of `text` built with `built`, run with `run` on the twin; the setpoint read is
/// answered with `setpoint` when given.
fn run(
    text: &str,
    registry: &Registry,
    built: &DutProfile,
    run: &DutProfile,
    setpoint: Option<CallReply>,
) -> Ran {
    let plan = runnable_of(text, registry, built);
    let mut engine = engine(plan, registry, run);
    let twin = Twin::new(registry, run, None).on_call(move |call: &CallParts, now: Nanos| {
        match (&setpoint, call.member.as_str()) {
            (Some(reply), "setpoint") => Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: reply.clone(),
                at: point(now),
            }),
            _ => Hooked::Twin,
        }
    });
    let mut twin = twin;
    drive(&mut engine, started(&["main"]), &mut twin)
}

/// A record of one test whose one action line is refused: the safe plan, `enter`, the lines
/// before the refusal, the refused line, `leave` (stopped on error) and the end safing.
fn refused_record(title: &str, before: Vec<EventBody>, line: EventBody) -> Vec<EventBody> {
    let mut lines = vec![
        safe_plan("main", LineOutcome::Done, None),
        enter(at(3, In::Body(1)), title, 0),
    ];
    lines.extend(before);
    lines.push(line);
    lines.push(leave(at(3, In::Body(1)), Flow::StoppedOnError, 0));
    lines.extend(safed(0));
    lines
}

fn setpoint_done(voltage: Value, voltage_origin: Origin, limit: Option<Value>) -> CallReply {
    let mut values = vec![observed("voltage", voltage, voltage_origin, Nanos(0))];
    values.extend(limit.map(|limit| observed("limit", limit, Origin::SetpointReadback, Nanos(0))));
    CallReply::Done { values }
}

/// `board_a` with its rail changed.
fn board_a_with(change: impl FnOnce(&mut Rail)) -> DutProfile {
    let mut dut = dut_board_a();
    change(&mut dut.rails[0]);
    dut
}

/// `limit_runtime`: the body of `limit_static` built against a profile whose maximum allows
/// 20 V runs against `board_a`. The guard reads the limit from the profile it was given, not
/// from the plan, refuses the `set` with one `above_max` entry, and the call never reaches the
/// port. The test errs (its setup failed).
#[test]
fn limit_runtime_refuses_against_the_run_time_profile() {
    let wide = board_a_with(|rail| rail.max = volts(24, 0));
    let ran = run(
        TEXT_LIMIT_STATIC,
        &registry_std(),
        &wide,
        &dut_board_a(),
        None,
    );
    let above = note(
        "rail.vbat.max",
        "voltage",
        v(16, 0),
        v(20, 0),
        "arg:voltage",
    );
    let error = RefusalError::LimitRefused(vec![LimitRefusal::AboveMax(above.clone().into())]);
    let line = refused(
        at(5, In::Setup(1)),
        "set",
        vec![("voltage", v(20, 0)), ("limit", a(2, 0))],
        error,
    );
    let expected = refused_record(
        "Setpoint above the rail maximum is refused",
        Vec::new(),
        line,
    );
    assert_lines(&ran.lines, &expected, "limit_runtime");
    assert_eq!(ran.members(), ["output"]);
    assert_eq!(tests_of(&ran.lines), [(Verdict::Error, true, false)]);
    // The run-time entry names the limit the static check names for the same line.
    let static_note = plan_limit_static()
        .diagnostics()
        .iter()
        .find_map(|diagnostic| match &diagnostic.data {
            DiagnosticData::Limit(note) => Some(note.clone()),
            _ => None,
        });
    assert_eq!(static_note, Some(above));
}

/// Every argument a value refuses is listed, in the order the line wrote them, each with the
/// rule it broke.
#[test]
fn every_refused_argument_is_listed_in_line_order() {
    let narrow = board_a_with(|rail| {
        rail.max = volts(10, 0);
        rail.max_current = amps(1, 0);
    });
    let ran = run(SET, &registry_std(), &dut_board_a(), &narrow, None);
    let error = RefusalError::LimitRefused(vec![
        LimitRefusal::AboveMax(
            note(
                "rail.vbat.max",
                "voltage",
                v(10, 0),
                v(12, 0),
                "arg:voltage",
            )
            .into(),
        ),
        LimitRefusal::AboveMax(
            note(
                "rail.vbat.max_current",
                "current",
                a(1, 0),
                a(2, 0),
                "arg:limit",
            )
            .into(),
        ),
    ]);
    let line = refused(
        at(4, In::Body(1)),
        "set",
        vec![("voltage", v(12, 0)), ("limit", a(2, 0))],
        error,
    );
    assert_lines(
        &ran.lines,
        &refused_record("Set", Vec::new(), line),
        "two above_max",
    );
    assert_eq!(ran.members(), ["output"]);
}

/// An argument that cannot be compared with the binding (a voltage against a binding in A) is
/// `incomparable`, without the limit's name or bound.
#[test]
fn an_argument_that_cannot_be_compared_is_refused_as_incomparable() {
    let amps_for_volts = board_a_with(|rail| {
        rail.min = amps(1, 0);
        rail.max = amps(5, 0);
    });
    let ran = run(SET, &registry_std(), &dut_board_a(), &amps_for_volts, None);
    let error = RefusalError::LimitRefused(vec![LimitRefusal::Incomparable {
        limit_kind: name("voltage"),
        got: v(12, 0).into(),
        from: "arg:voltage".to_owned(),
    }]);
    let line = refused(
        at(4, In::Body(1)),
        "set",
        vec![("voltage", v(12, 0)), ("limit", a(2, 0))],
        error,
    );
    assert_lines(
        &ran.lines,
        &refused_record("Set", Vec::new(), line),
        "incomparable argument",
    );
}

fn millivolts(mantissa: i128) -> Value {
    Value::Quantity(Quantity {
        value: hbs_schema::fixtures::decimal(mantissa, 0),
        unit: unit("mV"),
    })
}

/// Another unit of the same dimension is a value that can be compared: `12000 mV` passes
/// against 16 V and goes to the twin as written.
#[test]
fn another_unit_of_the_same_dimension_is_compared_by_number() {
    let text = "uses supply main\n\ntest Set in millivolts\n  main.set voltage=12000mV limit=2A\n";
    let ran = run(text, &registry_std(), &dut_board_a(), &dut_board_a(), None);
    assert_eq!(ran.members(), ["set", "output"]);
    assert_eq!(ran.calls[0].args[0], (name("voltage"), millivolts(12000)));
    assert_eq!(
        actions(&ran.lines)[0].outcome,
        hbs_record::ActionOutcome::Issued(LineOutcome::Done)
    );
}

/// `limit_rules` (two cases): a read-back below zero is `negative` and a read-back that cannot
/// be compared with its binding is `incomparable`; neither entry names a limit or a bound, and
/// the `on` is not called.
#[test]
fn limit_rules_name_the_rule_a_read_back_value_broke() {
    let negative = setpoint_done(v(-5, 0), Origin::SetpointReadback, Some(a(2, 0)));
    let ran = run(
        ON,
        &registry_std(),
        &dut_board_a(),
        &dut_board_a(),
        Some(negative.clone()),
    );
    let read_line = read(
        Some(at(4, In::Body(1))),
        "setpoint",
        ReadCause::Precondition,
        Some(span(0, 0)),
        LineOutcome::Done,
        vec![
            value("voltage", v(-5, 0), Origin::SetpointReadback, 0),
            value("limit", a(2, 0), Origin::SetpointReadback, 0),
        ],
        None,
    );
    let entry = LimitRefusal::Negative {
        limit_kind: name("voltage"),
        got: volts(-5, 0).into(),
        from: "main.setpoint.voltage".to_owned(),
    };
    assert_eq!(entry.rule(), LimitRule::Negative);
    let line = refused(
        at(4, In::Body(1)),
        "on",
        Vec::new(),
        RefusalError::LimitRefused(vec![entry]),
    );
    assert_lines(
        &ran.lines,
        &refused_record("Switch on", vec![read_line], line),
        "negative",
    );
    assert_eq!(ran.members(), ["setpoint", "output"]);

    let current_in_volts = board_a_with(|rail| rail.max_current = volts(3, 0));
    let normal = setpoint_done(v(12, 0), Origin::SetpointReadback, Some(a(2, 0)));
    let ran = run(
        ON,
        &registry_std(),
        &dut_board_a(),
        &current_in_volts,
        Some(normal),
    );
    let entry = LimitRefusal::Incomparable {
        limit_kind: name("current"),
        got: a(2, 0).into(),
        from: "main.setpoint.limit".to_owned(),
    };
    assert_eq!(entry.rule(), LimitRule::Incomparable);
    let line = refused(
        at(4, In::Body(1)),
        "on",
        Vec::new(),
        RefusalError::LimitRefused(vec![entry]),
    );
    let read_line = setpoint(at(4, In::Body(1)), 0, v(12, 0), a(2, 0));
    assert_lines(
        &ran.lines,
        &refused_record("Switch on", vec![read_line], line),
        "incomparable",
    );
    assert_eq!(ran.members(), ["setpoint", "output"]);
}

/// The rules of the limit table are looked at in order: a value that cannot be compared with its
/// binding is `incomparable` even when it is below zero (section 15, 14). The read-back `-5 V`
/// meets a `voltage` binding in A: the entry is `incomparable`, not `negative`.
#[test]
fn a_value_below_zero_that_cannot_be_compared_is_incomparable() {
    let amps_for_volts = board_a_with(|rail| {
        rail.min = amps(1, 0);
        rail.max = amps(5, 0);
    });
    let below_zero = setpoint_done(v(-5, 0), Origin::SetpointReadback, Some(a(2, 0)));
    let ran = run(
        ON,
        &registry_std(),
        &dut_board_a(),
        &amps_for_volts,
        Some(below_zero),
    );
    let entry = LimitRefusal::Incomparable {
        limit_kind: name("voltage"),
        got: v(-5, 0).into(),
        from: "main.setpoint.voltage".to_owned(),
    };
    let line = refused(
        at(4, In::Body(1)),
        "on",
        Vec::new(),
        RefusalError::LimitRefused(vec![entry]),
    );
    let read_line = setpoint(at(4, In::Body(1)), 0, v(-5, 0), a(2, 0));
    assert_lines(
        &ran.lines,
        &refused_record("Switch on", vec![read_line], line),
        "incomparable before negative",
    );
    assert_eq!(ran.members(), ["setpoint", "output"]);
}

/// A read-back in another unit of the field's dimension is compared by number and recorded as
/// read: `20000 mV` is above 16 V, `12000 mV` is not.
#[test]
fn a_read_back_in_another_unit_is_compared_by_number() {
    let high = setpoint_done(millivolts(20000), Origin::SetpointReadback, Some(a(2, 0)));
    let ran = run(
        ON,
        &registry_std(),
        &dut_board_a(),
        &dut_board_a(),
        Some(high),
    );
    let entry = LimitRefusal::AboveMax(
        note(
            "rail.vbat.max",
            "voltage",
            v(16, 0),
            millivolts(20000),
            "main.setpoint.voltage",
        )
        .into(),
    );
    let error = RefusalError::LimitRefused(vec![entry]);
    assert_eq!(
        actions(&ran.lines)[0].outcome,
        hbs_record::ActionOutcome::Refused(error)
    );
    let fine = setpoint_done(millivolts(12000), Origin::SetpointReadback, Some(a(2, 0)));
    let ran = run(
        ON,
        &registry_std(),
        &dut_board_a(),
        &dut_board_a(),
        Some(fine),
    );
    assert_eq!(ran.members(), ["setpoint", "on", "output"]);
}

/// `unbound_runtime`: a plan built against `board_a` runs against a profile whose role no rail
/// feeds. The guard refuses with every limit kind that has no binding, before any read: no call
/// at all for the action (description document, 6.1 step 2 and section 15, 15).
#[test]
fn unbound_runtime_refuses_before_any_read() {
    let ran = run(ON, &registry_std(), &dut_board_a(), &dut_no_feeds(), None);
    let error = RefusalError::LimitUnbound(vec![
        unbound_note(name("voltage"), "main.setpoint.voltage".to_owned()),
        unbound_note(name("current"), "main.setpoint.limit".to_owned()),
    ]);
    let line = refused(at(4, In::Body(1)), "on", Vec::new(), error);
    assert_lines(
        &ran.lines,
        &refused_record("Switch on", Vec::new(), line),
        "unbound on",
    );
    assert_eq!(ran.members(), ["output"]);

    let ran = run(SET, &registry_std(), &dut_board_a(), &dut_no_feeds(), None);
    let error = RefusalError::LimitUnbound(vec![
        unbound_note(name("voltage"), "arg:voltage".to_owned()),
        unbound_note(name("current"), "arg:limit".to_owned()),
    ]);
    let line = refused(
        at(4, In::Body(1)),
        "set",
        vec![("voltage", v(12, 0)), ("limit", a(2, 0))],
        error,
    );
    assert_lines(
        &ran.lines,
        &refused_record("Set", Vec::new(), line),
        "unbound set",
    );
    assert_eq!(ran.members(), ["output"]);
}

/// `effect_refused`: a `destructive` verb, and an `unguarded` one, are refused on the simulated
/// target before anything else; no call. The `unguarded` plan is built against `board_a` with
/// `allow_unguarded = ["main.erase"]`, so the planner's `unguarded-not-allowed` (`hbs_plan.md`
/// 4.13.1) does not stop it from running; the engine runs it against `board_a` as it is, whose
/// `allow_unguarded` is empty, and refuses the call by its effect class.
#[test]
fn effect_refused_names_the_effect_class() {
    let ran = run(
        ERASE,
        &registry_with_destructive(),
        &dut_board_a(),
        &dut_board_a(),
        None,
    );
    let error = RefusalError::EffectRefused {
        effect: EffectClass::Destructive,
    };
    let line = refused(at(4, In::Body(1)), "erase", Vec::new(), error);
    assert_lines(
        &ran.lines,
        &refused_record("Erase", Vec::new(), line),
        "destructive",
    );
    assert_eq!(ran.members(), ["output"]);

    let mut kind = supply_v1();
    kind.verbs.push(verb(
        name("erase"),
        EffectClass::Unguarded,
        Vec::new(),
        Vec::new(),
    ));
    let unguarded = Registry::new(vec![kind], UnitTable::product()).unwrap();
    let mut allowed = dut_board_a();
    allowed.allow_unguarded.push(UnguardedRef {
        role: name("main"),
        vendor: None,
        verb: name("erase"),
    });
    let ran = run(ERASE, &unguarded, &allowed, &dut_board_a(), None);
    let error = RefusalError::EffectRefused {
        effect: EffectClass::Unguarded,
    };
    let line = refused(at(4, In::Body(1)), "erase", Vec::new(), error);
    assert_lines(
        &ran.lines,
        &refused_record("Erase", Vec::new(), line),
        "unguarded",
    );
    assert_eq!(ran.members(), ["output"]);
}

/// `precondition_<cause>` (seven): each answer to the setpoint read gives its cause; the read is
/// recorded before the action line as it came, and the `on` is not called.
#[test]
fn precondition_causes_name_why_the_read_back_cannot_be_used() {
    let rejected = |kind: &str| port_detail(kind, None);
    let mut cases = vec![
        (
            CallReply::Failed {
                detail: rejected("failed"),
            },
            PreconditionCause::ReadFailed,
        ),
        (
            CallReply::DeviceRejected {
                detail: rejected("rejected"),
            },
            PreconditionCause::ReadRejected,
        ),
        (
            CallReply::AdapterRejected {
                detail: port_detail("unsupported", Some("no setpoint here")),
            },
            PreconditionCause::ReadRejected,
        ),
        (
            CallReply::NotSent {
                detail: port_detail("not_sent", Some("port closed")),
            },
            PreconditionCause::ReadNotSent,
        ),
        (
            setpoint_done(v(12, 0), Origin::SetpointReadback, None),
            PreconditionCause::FieldMissing,
        ),
        (
            setpoint_done(word("on"), Origin::SetpointReadback, Some(a(2, 0))),
            PreconditionCause::ValueUnreadable,
        ),
        (
            setpoint_done(a(12, 0), Origin::SetpointReadback, Some(a(2, 0))),
            PreconditionCause::ValueUnreadable,
        ),
        (
            setpoint_done(v(12, 0), Origin::Commanded, Some(a(2, 0))),
            PreconditionCause::OriginLowered,
        ),
    ];
    for cause in [
        UnknownCause::Deadline,
        UnknownCause::ReplyLost,
        UnknownCause::AdapterSaidUnknown,
        UnknownCause::Io,
        UnknownCause::NotUnderstood,
    ] {
        let reply = CallReply::Unknown {
            cause,
            detail: port_detail(cause.as_str(), None),
        };
        cases.push((reply, PreconditionCause::ReadUnknown));
    }
    for (reply, cause) in cases {
        let ran = run(
            ON,
            &registry_std(),
            &dut_board_a(),
            &dut_board_a(),
            Some(reply.clone()),
        );
        let (outcome, values, read_detail) = match &reply {
            CallReply::Done { values } | CallReply::Aggregate { values, .. } => (
                LineOutcome::Done,
                values
                    .iter()
                    .map(|seen| value(seen.name.as_str(), seen.value.clone(), seen.origin, 0))
                    .collect(),
                None,
            ),
            CallReply::Session { .. } => panic!("no case is a session's answer"),
            CallReply::Failed { detail } => (LineOutcome::Failed, Vec::new(), Some(detail.clone())),
            CallReply::DeviceRejected { detail } => (
                LineOutcome::DeviceRejected,
                Vec::new(),
                Some(detail.clone()),
            ),
            CallReply::AdapterRejected { detail } => (
                LineOutcome::AdapterRejected,
                Vec::new(),
                Some(detail.clone()),
            ),
            CallReply::NotSent { detail } => {
                (LineOutcome::NotSent, Vec::new(), Some(detail.clone()))
            }
            CallReply::Unknown { detail, .. } => {
                (LineOutcome::Unknown, Vec::new(), Some(detail.clone()))
            }
        };
        let read_line = read(
            Some(at(4, In::Body(1))),
            "setpoint",
            ReadCause::Precondition,
            Some(span(0, 0)),
            outcome,
            values,
            read_detail,
        );
        let error = RefusalError::PreconditionUnverified {
            reading: name("setpoint"),
            cause,
        };
        let line = refused(at(4, In::Body(1)), "on", Vec::new(), error);
        let what = format!("{cause:?} from {reply:?}");
        assert_lines(
            &ran.lines,
            &refused_record("Switch on", vec![read_line], line),
            &what,
        );
        assert_eq!(ran.members(), ["setpoint", "output"], "{what}");
        assert_eq!(
            tests_of(&ran.lines),
            [(Verdict::Error, false, false)],
            "{what}"
        );
    }
}

/// A precondition read that passes lets the call through, and its fields below a minimum are
/// noted on the action line after the notes of the arguments.
#[test]
fn a_precondition_that_passes_lets_the_call_through() {
    let low = setpoint_done(v(5, 0), Origin::SetpointReadback, Some(a(2, 0)));
    let ran = run(
        ON,
        &registry_std(),
        &dut_board_a(),
        &dut_board_a(),
        Some(low),
    );
    assert_eq!(ran.members(), ["setpoint", "on", "output"]);
    let on = actions(&ran.lines)[0];
    assert_eq!(
        on.below_min,
        [note(
            "rail.vbat.min",
            "voltage",
            v(6, 0),
            v(5, 0),
            "main.setpoint.voltage"
        )
        .into()]
    );
    assert_eq!(on.t, Some(span(0, 0)));
    assert_eq!(on.detail, None);
    // The engine reads the setpoint before every `on`: there is no memory of freshness.
    let text =
        "uses supply main\n\ntest Twice\n  main.set voltage=12V limit=2A\n  main.on\n  main.on\n";
    let ran = run(text, &registry_std(), &dut_board_a(), &dut_board_a(), None);
    assert_eq!(
        ran.members(),
        ["set", "setpoint", "on", "setpoint", "on", "output"]
    );
}

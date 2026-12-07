//! What the host part (`hbs_sim.md` sections 17 to 27) rests on, checked between the re-issued
//! stage-1 sessions the simulator answers (`a_<id>`, `hbs_wire.md` 21) and the fixtures, without
//! the host. Each test names the slip it catches. No member of a body is written by name here
//! (`hbs_wire` is the only home of the field names): the tests use the envelope that `hbs_rpc`
//! parses, the method table of `hbs_wire`, and the `hbs_wire` codec.
//!
//! - The error replies: the host gives an error only for the requests section 22 names, of the
//!   kind section 22 gives, without a `detail` for `unsupported` and `out_of_range`. A
//!   transcript error elsewhere, of another kind or with a `detail`, or a request of those
//!   forms answered with a result, would contradict the table.
//! - The reading answers: every value the sessions give is a field the stage-2 `supply@1`
//!   (`std_supply_v1()`) declares, in its order, in its unit, of its words, with its origin
//!   (`value_from_wire` reads it against the declaration); every verb's arguments are its
//!   parameters, read against their types (`arg_from_wire`). If not, the twin world built from
//!   that type could not give these answers, or could not take these requests.
//!
//! The registry digest the sessions cite is checked in `reissues` (all eight `a_<id>`). The
//! facts of the sessions alone (each value's time is [now, now] on clock `virtual`, the four
//! errors of `a_sim_faults`, the changes from the stage-1 sessions) are checked in the tests of
//! `hbs_wire` (`tests/reissues/`).

use crate::support::{SIMULATOR, exchanges};
use hbs_catalog::fixtures::std_supply_v1;
use hbs_schema::{Name, UnitTable};
use hbs_wire::Known;
use hbs_wire::device::{
    Body, ErrorKind, ErrorObject, Invoke, Invoked, MessageKind, Method, Outcome, SafePlan,
    SimAdvance, arg_from_wire, value_from_wire,
};
use std::collections::BTreeMap;

/// Whether the method is a request the host takes from `hbs.exe` (`hbs_wire.md` 17.1): the
/// requests of bundles A and B; `None` for a name of no bundle.
fn served(method: &str) -> Option<Method> {
    Method::parse(method).filter(|method| method.kind() == MessageKind::Request)
}

/// The requests section 22 answers with an error in `a_sim_faults`, by method: a method of no
/// bundle (`fixture.no_such_method`, `hbs_wire.md` 21.1 item 5), a `sim.advance` below the time
/// reached, a `device.invoke` of a member the type does not have (`undeclared`, item 6), a
/// `device.safe_plan` with a stale revision.
const SIM_FAULTS_ERRORS: [Option<Method>; 4] = [
    None,
    Some(Method::SimAdvance),
    Some(Method::DeviceInvoke),
    Some(Method::DeviceSafePlan),
];

// Slips: a scenario session with an error reply, an error of `a_sim_faults` at another request,
// or a request of no bundle answered with a result (section 22: `unsupported`).
#[test]
fn only_a_sim_faults_holds_error_replies_and_they_answer_the_requests_of_the_table() {
    for (name, body) in SIMULATOR {
        let all = exchanges(name, body);
        let answered: Vec<Option<Method>> = all
            .iter()
            .filter(|x| x.is_error())
            .map(|x| Method::parse(&x.method))
            .collect();
        if name == "a_sim_faults" {
            assert_eq!(answered, SIM_FAULTS_ERRORS, "{name}");
        } else {
            assert!(
                answered.is_empty(),
                "{name}: the scenario sessions have no error reply, not {answered:?}"
            );
        }
        for x in &all {
            if served(&x.method).is_none() {
                assert!(x.is_error(), "{}: {} is in no bundle", x.context, x.method);
            }
        }
    }
}

/// Reads `T` from a body with the codec; the body holds no member this version does not know.
fn decoded<T: Body>(body: Option<&hbs_rpc::RawValue>, context: &str) -> T {
    let received = T::decode(body.unwrap_or_else(|| panic!("{context}: no body"))).unwrap();
    assert!(received.unknown_fields.is_empty(), "{context}");
    received.value
}

// Slips: a reading answer whose fields, order, units, words or origin the stage-2 `supply@1`
// does not declare, or a verb argument it does not take: the twin built from that type could
// not give the session.
#[test]
fn every_reading_answer_holds_the_fields_units_words_and_origin_that_the_stage_two_supply_declares()
{
    let supply = std_supply_v1();
    let units = UnitTable::product();
    let (mut readings, mut verbs) = (0, 0);
    for (name, body) in SIMULATOR {
        for x in exchanges(name, body) {
            if Method::parse(&x.method) != Some(Method::DeviceInvoke) || x.is_error() {
                continue;
            }
            let request: Invoke = decoded(x.request.field("params"), &x.context);
            let answer: Invoked = decoded(x.reply.field("result"), &x.context);
            assert_eq!(answer.outcome, Known::Known(Outcome::Done), "{}", x.context);
            let member = Name::new(&request.verb).unwrap();
            if let Some(reading) = supply.reading(&member) {
                assert!(
                    request.args.is_empty(),
                    "{}: a reading of supply@1 takes no argument",
                    x.context
                );
                let fields: Vec<&str> = answer
                    .values
                    .iter()
                    .map(|(field, _)| field.as_str())
                    .collect();
                let declared: Vec<&str> = reading
                    .fields
                    .iter()
                    .map(|field| field.name.as_str())
                    .collect();
                assert_eq!(
                    fields, declared,
                    "{}: the declared fields, in order",
                    x.context
                );
                for ((_, value), field) in answer.values.iter().zip(&reading.fields) {
                    assert!(
                        value_from_wire(value, &field.value_type, &units).is_ok(),
                        "{}: {:?} against {:?}",
                        x.context,
                        value,
                        field.value_type
                    );
                    let unit = field.unit.as_ref().map(|unit| unit.symbol.as_str());
                    assert_eq!(
                        value.unit.as_deref(),
                        unit,
                        "{}: the field's unit",
                        x.context
                    );
                    assert_eq!(value.origin, Known::Known(reading.origin), "{}", x.context);
                }
                readings += 1;
            } else {
                let Some(verb) = supply.verb(&member) else {
                    panic!("{}: {} is a member of supply@1", x.context, request.verb);
                };
                assert!(
                    answer.values.is_empty(),
                    "{}: a verb answers no value",
                    x.context
                );
                for (arg, value) in &request.args {
                    let Some(param) = verb.params.iter().find(|param| param.name.as_str() == arg)
                    else {
                        panic!("{}: {arg} is a parameter of {}", x.context, request.verb);
                    };
                    let Some(value) = value.value() else {
                        panic!("{}: {arg} is a marker", x.context);
                    };
                    assert!(
                        arg_from_wire(value, &param.value_type, &units).is_ok(),
                        "{}: {arg}",
                        x.context
                    );
                }
                verbs += 1;
            }
        }
    }
    // Every scenario session reads and calls the twin.
    assert!(
        readings > 0 && verbs > 0,
        "{readings} readings, {verbs} verbs"
    );
}

// Slips: an error of another kind than section 22 gives for its request, an error with a
// `detail` where the kind has none, or a request of those forms answered with a result.
#[test]
fn every_error_answer_has_the_kind_of_section_22_for_its_request_and_no_detail() {
    let supply = std_supply_v1();
    let mut errors = 0;
    for (name, body) in SIMULATOR {
        // What section 22 looks at: the stored revision per device and the time reached.
        let mut stored: BTreeMap<String, u64> = BTreeMap::new();
        let mut now = 0;
        for x in exchanges(name, body) {
            let expected = match served(&x.method) {
                // A method of no bundle (section 22, the table of contract 29e).
                None => Some(ErrorKind::Unsupported),
                Some(Method::SimAdvance) => {
                    let request: SimAdvance = decoded(x.request.field("params"), &x.context);
                    if request.to_ns < now {
                        Some(ErrorKind::OutOfRange)
                    } else {
                        now = request.to_ns;
                        None
                    }
                }
                Some(Method::DeviceSafePlan) => {
                    let request: SafePlan = decoded(x.request.field("params"), &x.context);
                    match stored.get(&request.device) {
                        Some(revision) if request.revision <= *revision => {
                            Some(ErrorKind::OutOfRange)
                        }
                        _ => {
                            stored.insert(request.device, request.revision);
                            None
                        }
                    }
                }
                Some(Method::DeviceInvoke) => {
                    let request: Invoke = decoded(x.request.field("params"), &x.context);
                    let member = Name::new(&request.verb).unwrap();
                    let known = supply.verb(&member).is_some() || supply.reading(&member).is_some();
                    (!known).then_some(ErrorKind::Unsupported)
                }
                Some(_) => None,
            };
            let Some(kind) = expected else {
                assert!(!x.is_error(), "{}: answered with an error", x.context);
                continue;
            };
            let error: ErrorObject = decoded(x.reply.field("error"), &x.context);
            assert_eq!(error.data.kind, Known::Known(kind), "{}", x.context);
            assert_eq!(error.code, kind.code(), "{}", x.context);
            assert_eq!(error.message, kind.as_str(), "{}", x.context);
            assert_eq!(error.data.detail, None, "{}: no detail", x.context);
            errors += 1;
        }
    }
    assert_eq!(errors, SIM_FAULTS_ERRORS.len());
}

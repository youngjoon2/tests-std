//! What the host part (`hbs_sim.md` sections 17 to 27) rests on, checked between hand-made
//! forms before the host has a body. Each test names the slip it catches.
//!
//! - The registry digest: `hbs-sim.exe` computes `manifest_sha256` from the type files it is
//!   given (section 19). If the transcripts cite another value, the host could never answer
//!   them byte for byte.
//! - The reading answers: the simulator attaches the type's declared origin and field units
//!   and the virtual instant (section 21). A transcript value with another origin, unit, field
//!   order, clock or time would freeze a reply the host part does not give.
//! - The error replies: the host gives `unsupported` and `out_of_range` for exactly the
//!   requests section 22 names, without `detail`. A transcript error elsewhere, or a request
//!   of those forms answered otherwise, would contradict the table.

use crate::support::{
    Exchange, SIMULATOR, advance_target, exchanges, members, quoted, text, unquoted,
};
use hbs_catalog::fixtures::{digest_supply_v1, supply_v1};
use hbs_schema::{ClockName, Name, ValueType};
use hbs_wire::device::{ErrorKind, Method};
use std::collections::BTreeSet;

#[test]
fn every_initialize_cites_the_registry_digest_of_the_type_files_on_both_sides() {
    let supply = supply_v1();
    let registry = hbs_files::registry_digest(&[(supply.id.clone(), digest_supply_v1())]);
    let hex = quoted(registry.hex());
    for (name, body) in SIMULATOR {
        let all = exchanges(name, body);
        let first = &all[0];
        assert_eq!(first.method, "initialize", "{}", first.context);
        assert_eq!(
            first.request.raw().matches(&hex).count(),
            1,
            "{}",
            first.context
        );
        assert_eq!(
            first.reply.raw().matches(&hex).count(),
            1,
            "{}",
            first.context
        );
        for later in &all[1..] {
            assert!(
                !later.request.raw().contains(registry.hex()),
                "{}",
                later.context
            );
            assert!(
                !later.reply.raw().contains(registry.hex()),
                "{}",
                later.context
            );
        }
    }
}

#[test]
fn every_reading_answer_carries_the_declarations_of_the_type_and_the_virtual_instant() {
    let supply = supply_v1();
    let mut seen = BTreeSet::new();
    for (name, body) in SIMULATOR {
        let mut now = 0u64;
        for x in exchanges(name, body) {
            let Some(result) = x.result() else {
                continue;
            };
            let c = &x.context;
            match x.method.as_str() {
                "sim.advance" => now = advance_target(&x),
                "device.invoke" => {
                    let member = member_name(&x);
                    assert_eq!(text(c, &result, "outcome"), quoted("done"), "{c}");
                    let values = text(c, &result, "values");
                    if supply.verb(&member).is_some() {
                        assert_eq!(values, "{}", "{c}: a verb answers no values");
                        continue;
                    }
                    let reading = supply
                        .reading(&member)
                        .unwrap_or_else(|| panic!("{c}: {member:?} is no member of the type"));
                    seen.insert(member.as_str().to_owned());
                    let raw = result.get("values").unwrap();
                    let answered = members(c, raw);
                    let declared: Vec<&str> =
                        reading.fields.iter().map(|f| f.name.as_str()).collect();
                    assert_eq!(
                        answered.keys().map(String::as_str).collect::<BTreeSet<_>>(),
                        declared.iter().copied().collect::<BTreeSet<_>>(),
                        "{c}: the fields of {}",
                        member.as_str()
                    );
                    let at: Vec<usize> = declared
                        .iter()
                        .map(|field| values.find(&format!("\"{field}\":")).unwrap())
                        .collect();
                    assert!(at.is_sorted(), "{c}: the fields in declared order");
                    for field in &reading.fields {
                        let value = members(c, answered[field.name.as_str()]);
                        let c = &format!("{c}: {}", field.name.as_str());
                        match &field.unit {
                            Some(unit) => {
                                assert_eq!(text(c, &value, "unit"), quoted(&unit.symbol), "{c}")
                            }
                            None => assert!(!value.contains_key("unit"), "{c}: no unit"),
                        }
                        let word = unquoted(c, text(c, &value, "value"));
                        if let ValueType::Enum(words) = &field.value_type {
                            assert!(
                                words.iter().any(|w| w.as_str() == word),
                                "{c}: {word} is a declared word"
                            );
                        }
                        assert_eq!(
                            text(c, &value, "origin"),
                            quoted(reading.origin.as_str()),
                            "{c}: the declared origin"
                        );
                        assert_eq!(text(c, &value, "t"), format!("[{now},{now}]"), "{c}");
                        assert_eq!(
                            text(c, &value, "clock"),
                            quoted(ClockName::Virtual.as_str()),
                            "{c}"
                        );
                    }
                }
                _ => {}
            }
        }
    }
    let all: BTreeSet<String> = supply
        .readings
        .iter()
        .map(|r| r.name.as_str().to_owned())
        .collect();
    assert_eq!(seen, all, "every reading of the type is answered somewhere");
}

/// The four requests section 22 answers with an error that is not `rejected`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Case {
    MethodOutsideBundle,
    MemberNotOfTheType,
    AdvanceBackwards,
    StaleRevision,
}

impl Case {
    fn kind(self) -> ErrorKind {
        match self {
            Case::MethodOutsideBundle | Case::MemberNotOfTheType => ErrorKind::Unsupported,
            Case::AdvanceBackwards | Case::StaleRevision => ErrorKind::OutOfRange,
        }
    }
}

#[test]
fn every_error_reply_answers_a_request_the_table_names_and_carries_no_detail() {
    let supply = supply_v1();
    let mut seen = BTreeSet::new();
    for (name, body) in SIMULATOR {
        let mut now = 0u64;
        let mut stored: Option<u64> = None;
        for x in exchanges(name, body) {
            let c = &x.context;
            let case = match Method::parse(&x.method) {
                None => Some(Case::MethodOutsideBundle),
                Some(Method::DeviceInvoke) => {
                    let member = member_name(&x);
                    (supply.verb(&member).is_none() && supply.reading(&member).is_none())
                        .then_some(Case::MemberNotOfTheType)
                }
                Some(Method::SimAdvance) => {
                    (advance_target(&x) < now).then_some(Case::AdvanceBackwards)
                }
                Some(Method::DeviceSafePlan) => {
                    let revision = revision(&x);
                    stored
                        .is_some_and(|s| revision <= s)
                        .then_some(Case::StaleRevision)
                }
                Some(_) => None,
            };
            match (x.error(), case) {
                (Some(error), Some(case)) => {
                    let kind = case.kind();
                    assert_eq!(
                        error.keys().map(String::as_str).collect::<Vec<_>>(),
                        ["code", "data", "message"],
                        "{c}"
                    );
                    assert_eq!(text(c, &error, "code"), kind.code().to_string(), "{c}");
                    assert_eq!(text(c, &error, "message"), quoted(kind.as_str()), "{c}");
                    let data = members(c, error["data"]);
                    assert_eq!(
                        data.keys().map(String::as_str).collect::<Vec<_>>(),
                        ["kind"],
                        "{c}: no detail"
                    );
                    assert_eq!(text(c, &data, "kind"), quoted(kind.as_str()), "{c}");
                    seen.insert(case);
                }
                (None, None) => match Method::parse(&x.method) {
                    Some(Method::SimAdvance) => now = advance_target(&x),
                    Some(Method::DeviceSafePlan) => stored = Some(revision(&x)),
                    _ => {}
                },
                (error, case) => panic!(
                    "{c}: the table gives {:?} for this request, the transcript {}",
                    case.map(Case::kind),
                    if error.is_some() {
                        "an error"
                    } else {
                        "a result"
                    }
                ),
            }
        }
    }
    assert_eq!(
        seen.into_iter().collect::<Vec<_>>(),
        [
            Case::MethodOutsideBundle,
            Case::MemberNotOfTheType,
            Case::AdvanceBackwards,
            Case::StaleRevision
        ],
        "each case is in the transcripts"
    );
}

/// The member a `device.invoke` asks for (its `verb`).
fn member_name(x: &Exchange) -> Name {
    let params = x.params();
    let verb = unquoted(&x.context, text(&x.context, &params, "verb"));
    Name::new(verb).unwrap_or_else(|| panic!("{}: {verb} is not a name", x.context))
}

/// The `revision` of a `device.safe_plan`.
fn revision(x: &Exchange) -> u64 {
    let params = x.params();
    let raw = text(&x.context, &params, "revision");
    raw.parse()
        .unwrap_or_else(|_| panic!("{}: {raw} is not a revision", x.context))
}

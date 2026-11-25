//! The hand form values of `hbs_plan::fixtures` (description document 18.8, rows F1 to F10 of
//! 18.3) against their test files (the line and every token), against the declarations of the
//! std pack 0.3.0 as `std_registry()` holds them and of the test file's group, against the
//! bindings of the DUT profiles, and against today's binding for the vendor action. And that
//! the values hold every field of a form at least once.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_bench::{BoundSource, DutProfile, LimitLookup};
use hbs_catalog::fixtures::std_registry;
use hbs_catalog::{CommandId, CommandOrigin, Param, Registry, TypeLookup, group_command};
use hbs_plan::fixtures::{
    TEXT_FORM_VENDOR, document_form_vendor, dut_check_roles, form_boot_reset, form_cycle_call,
    form_cycle_start, form_flash_load, form_suite_set, form_suite_set_without_profile,
    form_unbound_set, form_unknown_argument, form_unresolved_verb, form_vendor_action,
};
use hbs_plan::{
    DutInput, FieldLimit, Form, FormAnswer, FormCommand, FormField, PlanInput, PlanKind,
    SourceFile, WrittenArgument, build,
};
use hbs_schema::fixtures::{digest, name, type_name};
use hbs_schema::{Severity, ValueType};
use hbs_script::NodeKind;
use hbs_script::fixtures::{
    document_boot, document_s2_flash, document_s3_cycle, document_suite, line_id, script_s3_cycle,
};
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

const TEXT_UNRESOLVED_FAIL: &str =
    include_str!("../../../../fixtures/s2/checks/unresolved_fail.hbt");
const TEXT_ARG_UNKNOWN_FAIL: &str =
    include_str!("../../../../fixtures/s2/checks/arg_unknown_fail.hbt");
const TEXT_LIMIT_UNBOUND_FAIL: &str =
    include_str!("../../../../fixtures/s2/checks/limit_unbound_fail.hbt");

/// One hand value with its test file and line.
struct Case {
    row: &'static str,
    answer: FormAnswer,
    document: TextDocument,
    line: usize,
}

fn cases() -> Vec<Case> {
    let case = |row, answer, document, line| Case {
        row,
        answer,
        document,
        line,
    };
    vec![
        case("F1", form_suite_set(), document_suite(), 7),
        case("F2", form_suite_set_without_profile(), document_suite(), 7),
        case(
            "F3",
            form_unbound_set(),
            document_lf(TEXT_LIMIT_UNBOUND_FAIL),
            5,
        ),
        case(
            "F4",
            form_unknown_argument(),
            document_lf(TEXT_ARG_UNKNOWN_FAIL),
            5,
        ),
        case("F5", form_flash_load(), document_s2_flash(), 14),
        case("F6", form_boot_reset(), document_boot(), 22),
        case("F7", form_cycle_call(), document_s3_cycle(), 24),
        case("F8", form_cycle_start(), document_s3_cycle(), 20),
        case(
            "F9",
            form_unresolved_verb(),
            document_lf(TEXT_UNRESOLVED_FAIL),
            5,
        ),
        case("F10", form_vendor_action(), document_form_vendor(), 4),
    ]
}

#[test]
fn the_form_function_matches_every_current_hand_answer() {
    let registry = std_registry();
    for case in cases().into_iter().filter(|case| case.row != "F10") {
        let script = hbs_script::parse(&case.document);
        let digest = digest('f');
        let profile = if case.row == "F3" {
            dut_check_roles()
        } else {
            dut_ecu_a()
        };
        let files = [SourceFile::new(&case.document, &script, &digest)];
        let input = PlanInput {
            files: &files,
            registry: &registry,
            pack_groups: &[],
            listed: &[],
            dut: (case.row != "F2").then_some(DutInput {
                profile: &profile,
                procedures: None,
            }),
        };
        let line = line_id(case.row, &case.document, case.line);
        assert_eq!(
            hbs_plan::form(&input, hbs_plan::ProcedureLayers::default(), 0, line),
            Ok(case.answer),
            "{}",
            case.row
        );
    }
}

fn form_of<'a>(row: &str, answer: &'a FormAnswer) -> &'a Form {
    match answer {
        FormAnswer::Resolved(form) => form,
        other => panic!("{row}: not a resolved form: {other:?}"),
    }
}

/// Every argument a value holds, written in a field, extra, or of an unresolved line.
fn arguments(answer: &FormAnswer) -> Vec<&WrittenArgument> {
    match answer {
        FormAnswer::NotACommand => Vec::new(),
        FormAnswer::Unresolved { arguments, .. } => arguments.iter().collect(),
        FormAnswer::Resolved(form) => form
            .fields
            .iter()
            .filter_map(|field| field.written.as_ref())
            .chain(&form.extra)
            .collect(),
    }
}

/// Each value is of its line: the line id is that line's, and every token covers the name and
/// the value as written, inside that line, the name followed by `=` and the value.
#[test]
fn every_form_value_points_at_its_line_and_its_tokens() {
    for case in cases() {
        let line = match &case.answer {
            FormAnswer::Unresolved { line, .. } => *line,
            FormAnswer::Resolved(form) => form.line,
            other => panic!("{}: {other:?}", case.row),
        };
        assert_eq!(
            line,
            line_id(case.row, &case.document, case.line),
            "{}",
            case.row
        );
        let content = case.document.lines()[case.line - 1].content;
        for argument in arguments(&case.answer) {
            let value = &argument.value;
            assert!(
                content.start <= value.range.start && value.range.end <= content.end,
                "{}: {value:?}",
                case.row
            );
            assert_eq!(
                case.document.text(value.range),
                Some(value.value.as_str()),
                "{}",
                case.row
            );
            let Some(written) = &argument.name else {
                panic!("{}: every argument of these lines has a name", case.row);
            };
            assert_eq!(
                case.document.text(written.range),
                Some(written.value.as_str()),
                "{}",
                case.row
            );
            assert_eq!(
                written.range.end + 1,
                value.range.start,
                "{}: `name=value`",
                case.row
            );
        }
    }
}

/// The parameters of a verb of a type of `registry`.
fn verb_params(registry: &Registry, type_name_text: &str, verb: &str) -> Vec<Param> {
    let TypeLookup::Found(kind) = registry.lookup(&type_name(type_name_text)) else {
        panic!("the registry has the type {type_name_text}");
    };
    let Some(found) = kind.verbs.iter().find(|found| found.name == name(verb)) else {
        panic!("{type_name_text} has the verb {verb}");
    };
    found.params.clone()
}

/// A field is its parameter: the same name, type, required, primary place, default and range,
/// a limit exactly when the parameter is bound to a limit kind (of that kind), and the units
/// of the registry's table of the type's dimension.
fn assert_fields(row: &str, registry: &Registry, fields: &[FormField], params: &[Param]) {
    assert_eq!(fields.len(), params.len(), "{row}");
    for (field, param) in fields.iter().zip(params) {
        assert_eq!(field.name, param.name, "{row}");
        assert_eq!(field.value_type, param.value_type, "{row}");
        assert_eq!(field.required, param.required, "{row}");
        assert_eq!(field.primary, param.primary, "{row}");
        assert_eq!(field.default, param.default, "{row}");
        assert_eq!(field.range, param.range, "{row}");
        let kind = field.limit.as_ref().map(|limit| match limit {
            FieldLimit::Bound(bound) => bound.kind.clone(),
            FieldLimit::Unbound { kind }
            | FieldLimit::NoProfile { kind }
            | FieldLimit::AtCall { kind } => kind.clone(),
        });
        assert_eq!(kind, param.limit, "{row}");
        let units: Vec<_> = match &param.value_type {
            ValueType::Quantity(dimension) => {
                registry.units_of(dimension).into_iter().cloned().collect()
            }
            _ => Vec::new(),
        };
        assert_eq!(field.units, units, "{row}");
    }
}

/// The declarations the values carry are those of the std pack 0.3.0 (`std_registry()`, held
/// against `packs/std/` by `hbs_catalog`'s tests) and, for the group, of the test file's
/// `group` lines as `hbs_catalog::group_command` reads them.
#[test]
fn the_fields_are_the_declarations_they_stand_for() {
    let registry = std_registry();
    let actions = [
        ("F1", form_suite_set(), "supply", "set"),
        ("F2", form_suite_set_without_profile(), "supply", "set"),
        ("F3", form_unbound_set(), "supply", "set"),
        ("F4", form_unknown_argument(), "supply", "set"),
        ("F5", form_flash_load(), "debugger", "load"),
        ("F6", form_boot_reset(), "debugger", "reset"),
    ];
    for (row, answer, kind, verb) in actions {
        let form = form_of(row, &answer);
        let FormCommand::Action {
            type_id,
            verb: written,
            vendor,
            ..
        } = &form.command
        else {
            panic!("{row}: an action");
        };
        assert_eq!(type_id.name, type_name(kind), "{row}");
        assert_eq!(*written, name(verb), "{row}");
        assert_eq!(*vendor, None, "{row}");
        assert!(!form.vendor_specific, "{row}");
        assert_fields(
            row,
            &registry,
            &form.fields,
            &verb_params(&registry, kind, verb),
        );
    }
    // F8: the stream `log` of `can@1` declares no parameter.
    let start = form_cycle_start();
    let form = form_of("F8", &start);
    let TypeLookup::Found(can) = registry.lookup(&type_name("can")) else {
        panic!("the registry has can");
    };
    let Some(log) = can.stream(&name("log")) else {
        panic!("can@1 has the stream log");
    };
    assert_fields("F8", &registry, &form.fields, &log.params);
    // F7: the group of the test file.
    let call = form_cycle_call();
    let form = form_of("F7", &call);
    let script = script_s3_cycle();
    let document = document_s3_cycle();
    let Some(group) = script.nodes.iter().find(
        |node| matches!(&node.kind, NodeKind::Group(named) if named.value == name("power_cycle")),
    ) else {
        panic!("s3_cycle.hbt has the group power_cycle");
    };
    let definition = group_command(
        CommandId {
            name: type_name("power_cycle"),
            major: None,
        },
        group,
        &document,
        CommandOrigin::ProjectFile,
        &registry,
    )
    .unwrap_or_else(|error| panic!("F7: {error:?}"));
    assert_fields("F7", &registry, &form.fields, &definition.params);
}

/// The limit of a field is the binding of the profile, unchanged and named: the maximum and
/// its origin are the binding's (`max_from` the limit), the minimum too (`min_from` the limit
/// exactly when there is one), and without a rating there is no rating minimum. A role
/// without a binding is `Unbound`; a binding without a profile looks at none.
#[test]
fn the_limits_are_the_bindings_of_the_profile() {
    let check = |row: &str, answer: FormAnswer, profile: Option<&DutProfile>, role: &str| {
        let form = form_of(row, &answer);
        for field in &form.fields {
            let Some(limit) = &field.limit else {
                continue;
            };
            match (limit, profile) {
                (FieldLimit::Bound(bound), Some(profile)) => {
                    let LimitLookup::Bound(binding) = profile.limit(&name(role), &bound.kind)
                    else {
                        panic!("{row}: {role} is bound for {:?}", bound.kind);
                    };
                    assert_eq!(bound.max, binding.max, "{row}");
                    assert_eq!(bound.min, binding.min, "{row}");
                    assert_eq!(bound.origin, binding.origin, "{row}");
                    assert_eq!(bound.min_origin, binding.min_origin, "{row}");
                    assert_eq!(bound.max_from, BoundSource::Limit, "{row}");
                    assert_eq!(
                        bound.min_from,
                        binding.min.as_ref().map(|_| BoundSource::Limit),
                        "{row}"
                    );
                    assert_eq!(bound.rating_min, None, "{row}");
                }
                (FieldLimit::Unbound { kind }, Some(profile)) => {
                    assert_eq!(
                        profile.limit(&name(role), kind),
                        LimitLookup::Unbound,
                        "{row}"
                    );
                }
                (FieldLimit::NoProfile { .. }, None) => {}
                (other, _) => panic!("{row}: {other:?}"),
            }
        }
    };
    let ecu_a = dut_ecu_a();
    let check_roles = dut_check_roles();
    check("F1", form_suite_set(), Some(&ecu_a), "main");
    check("F2", form_suite_set_without_profile(), None, "main");
    check("F3", form_unbound_set(), Some(&check_roles), "aux");
    check("F4", form_unknown_argument(), Some(&ecu_a), "main");
}

/// Together the values hold every field of a form and every shape of an answer the
/// description document lists (18.3), each at least once: a resolved and an unresolved line,
/// an action, a call and a start, the vendor flag true and false, units, a declared default, a
/// declared range, an enumeration, a role parameter, each kind of limit, a written and an
/// unwritten argument, and an extra argument.
#[test]
fn the_values_hold_every_field_of_a_form() {
    let answers: Vec<FormAnswer> = cases().into_iter().map(|case| case.answer).collect();
    let forms: Vec<&Form> = answers
        .iter()
        .filter_map(|answer| match answer {
            FormAnswer::Resolved(form) => Some(form),
            _ => None,
        })
        .collect();
    let fields: Vec<&FormField> = forms.iter().flat_map(|form| &form.fields).collect();
    let has = |what: &str, found: bool| assert!(found, "no value holds {what}");
    has(
        "an unresolved line",
        answers
            .iter()
            .any(|answer| matches!(answer, FormAnswer::Unresolved { arguments, .. } if !arguments.is_empty())),
    );
    has(
        "an action",
        forms
            .iter()
            .any(|form| matches!(form.command, FormCommand::Action { .. })),
    );
    has(
        "a call",
        forms
            .iter()
            .any(|form| matches!(form.command, FormCommand::Call { .. })),
    );
    has(
        "a start",
        forms
            .iter()
            .any(|form| matches!(form.command, FormCommand::Start { .. })),
    );
    has(
        "the vendor flag",
        forms.iter().any(|form| form.vendor_specific),
    );
    has(
        "no vendor flag",
        forms.iter().any(|form| !form.vendor_specific),
    );
    has(
        "an extra argument",
        forms.iter().any(|form| !form.extra.is_empty()),
    );
    has("units", fields.iter().any(|field| !field.units.is_empty()));
    has(
        "a default",
        fields.iter().any(|field| field.default.is_some()),
    );
    has("a range", fields.iter().any(|field| field.range.is_some()));
    has(
        "an enumeration",
        fields
            .iter()
            .any(|field| matches!(field.value_type, ValueType::Enum(_))),
    );
    has(
        "a role parameter",
        fields
            .iter()
            .any(|field| matches!(field.value_type, ValueType::Role(_))),
    );
    has(
        "a required field",
        fields.iter().any(|field| field.required),
    );
    has(
        "an optional field",
        fields.iter().any(|field| !field.required),
    );
    has(
        "a written argument",
        fields.iter().any(|field| field.written.is_some()),
    );
    has(
        "an unwritten argument",
        fields.iter().any(|field| field.written.is_none()),
    );
    has(
        "a bound limit",
        fields
            .iter()
            .any(|field| matches!(field.limit, Some(FieldLimit::Bound(_)))),
    );
    has(
        "an unbound limit",
        fields
            .iter()
            .any(|field| matches!(field.limit, Some(FieldLimit::Unbound { .. }))),
    );
    has(
        "a limit without a profile",
        fields
            .iter()
            .any(|field| matches!(field.limit, Some(FieldLimit::NoProfile { .. }))),
    );
    has(
        "a limit with a minimum",
        fields.iter().any(
            |field| matches!(&field.limit, Some(FieldLimit::Bound(bound)) if bound.min.is_some()),
        ),
    );
    has("no limit", fields.iter().any(|field| field.limit.is_none()));
}

/// The vendor value (F10) is no answer of stage 3: today's binding does not resolve a vendor
/// action, so no stage-3 form has the vendor flag true (18.3, rule 6). The line binds with
/// `unresolved` on `VENDOR.VERB` and gives no node.
#[test]
fn the_vendor_action_line_does_not_resolve_in_stage_3() {
    let document = document_form_vendor();
    let script = hbs_script::parse(&document);
    let file = digest('b');
    let registry = std_registry();
    let profile = dut_ecu_a();
    let files = [SourceFile::new(&document, &script, &file)];
    let plan = build(&PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    });
    let found: Vec<(&str, Severity, Option<&str>)> = plan
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.kind.0,
                diagnostic.severity,
                document.text(diagnostic.range),
            )
        })
        .collect();
    assert_eq!(
        found,
        [(
            PlanKind::Unresolved.as_str(),
            Severity::Unresolved,
            Some("acme.blink")
        )]
    );
    assert!(plan.tests()[0].body.is_empty());
}

/// The two texts written in the fixtures are LF texts without a byte order mark, ending with a
/// line feed (TS-8): `document_lf` builds them, and a carriage return would make it panic.
#[test]
fn the_vendor_text_is_an_lf_text() {
    assert!(!TEXT_FORM_VENDOR.contains('\r'));
    assert!(!TEXT_FORM_VENDOR.starts_with('\u{feff}'));
    assert!(TEXT_FORM_VENDOR.ends_with('\n'));
    assert_eq!(document_form_vendor().lines().len(), 4);
}

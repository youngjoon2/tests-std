//! Package CALC-G (ADR 0059): the help card of a calc command in the command panel. The
//! parameters say the dimension they follow (`quantity`, `like:a`), the outputs their type and
//! origin (`like:a · 계산`), a command that declares no effect says so, and the argument form
//! takes a quantity of any unit at a place that follows (the analysis says whether its dimension
//! is the followed one). The form and its help are hand values in the shape the workspace gives
//! for `let dv = call calc.abs_diff a=12V b=11900mV`.
use super::*;
use hbs_catalog::{CommandId, Effects, Output, Param};
use hbs_plan::{CallOrigin, Form, FormCommand, FormField};
use hbs_schema::fixtures::{name, type_name};
use hbs_schema::{Origin, ValueType};
use hbs_view_command::FieldState;

const TEXT: &str = "test Calc\n  let dv = call calc.abs_diff a=12V b=11900mV\n";

fn field(field: &str, value_type: ValueType) -> FormField {
    FormField {
        name: name(field),
        value_type,
        units: Vec::new(),
        required: true,
        primary: false,
        default: None,
        range: None,
        limit: None,
        written: None,
    }
}

fn param(param: &str, value_type: ValueType, help: &str) -> Param {
    Param {
        name: name(param),
        value_type,
        limit: None,
        required: true,
        default: None,
        primary: false,
        range: None,
        filter: None,
        help: Some(help.to_owned()),
    }
}

/// The calc form and its help published for line 2, the argument form open.
fn open_calc(cx: &mut TestAppContext) -> crate::support::Harness<CommandView> {
    let mut harness = open(cx, TEXT.as_bytes());
    let snapshot = harness.snapshot();
    let line = snapshot.text.lines()[1].id;
    let id = CommandId {
        name: type_name("calc.abs_diff"),
        major: Some(1),
    };
    let value = form_at(
        PlanAnswer::Resolved(Form {
            line,
            command: FormCommand::Call {
                name: type_name("calc.abs_diff"),
                origin: CallOrigin::Code { id },
            },
            vendor_specific: false,
            vendor_sources: Vec::new(),
            fields: vec![
                field("a", ValueType::AnyQuantity),
                field("b", ValueType::Like(name("a"))),
            ],
            extra: Vec::new(),
        }),
        &snapshot.text,
        line,
        &[("a", "12V"), ("b", "11900mV")],
    );
    let analysis = analysis(&mut harness);
    let mut reply = (*given::form_reply(given::form_request(1), analysis.key, line, value)).clone();
    reply.help = Some(Arc::new(hbs_workspace::FormHelp {
        title: Some(Arc::from("Absolute difference")),
        description: Some(Arc::from(
            "The difference of two quantities without its sign",
        )),
        parameters: Arc::from([
            param("a", ValueType::AnyQuantity, "The first quantity"),
            param("b", ValueType::Like(name("a")), "The second quantity"),
        ]),
        effects: Some(Effects::Declared(Vec::new())),
        outputs: Arc::from([Output {
            name: name("value"),
            value_type: ValueType::Like(name("a")),
            unit: None,
            origin: Some(Origin::Computed),
            class: Some(hbs_catalog::ReadingClass::Level),
        }]),
    }));
    publish_reply(&mut harness, analysis, Arc::new(reply));
    harness
}

fn labels(harness: &mut crate::support::Harness<CommandView>) -> Vec<String> {
    harness.frame(|view, cx| {
        view.frame(cx)
            .rows
            .iter()
            .map(|row| row.label.to_string())
            .collect()
    })
}

/// The help card: the parameters with the dimension they follow, the output's type and origin
/// under its own heading, `선언 · 없음` for no declared effect, and a field type without a list
/// of units for a place that follows. Both languages. The slips: no output on the card (before
/// CALC-G), `선언 · ` with nothing after it, `단위: 단위 없음` claimed for a `quantity`.
#[gpui::test]
fn the_help_card_of_a_calc_command_says_what_its_arguments_follow_and_its_output(
    cx: &mut TestAppContext,
) {
    let mut harness = open_calc(cx);
    for (lang, wanted) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "효과: 선언 · 없음",
                "a · quantity · The first quantity",
                "b · like:a · The second quantity",
                "출력",
                "value · like:a · 계산",
                "타입: quantity",
                "타입: like:a",
            ],
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Effects: Declared · None",
                "a · quantity · The first quantity",
                "b · like:a · The second quantity",
                "Outputs",
                "value · like:a · Computed",
                "Type: quantity",
                "Type: like:a",
            ],
        ),
    ] {
        harness.set_language(lang);
        harness.draw();
        let shown = labels(&mut harness);
        for line in wanted {
            assert!(
                shown.iter().any(|row| row == line),
                "{lang:?} {line}: {shown:#?}"
            );
        }
        assert!(
            !shown
                .iter()
                .any(|row| row.contains("단위 없음") || row.contains("No unit")),
            "{lang:?}: {shown:#?}"
        );
    }
    harness.finish();
}

/// The argument form of a calc command: a quantity of any unit is previewed at a `quantity`
/// and at a `like:a` place (the analysis checks the followed dimension), a number without a
/// unit and a unit the table does not have are refused with the form's words. The slips: every
/// value refused at a place that follows (before CALC-G: `선언된 타입의 값이 아님`), a value
/// without a unit written.
#[gpui::test]
fn the_argument_form_of_a_calc_command_takes_a_quantity_of_any_unit(cx: &mut TestAppContext) {
    let mut harness = open_calc(cx);
    for (index, input) in [(0, "5 A"), (1, "3 mV")] {
        assert!(
            harness
                .update(|view, window, cx| view.set_field(index, input, window, cx))
                .is_ok()
        );
        harness.draw();
        let field = harness.frame(|view, cx| view.frame(cx).fields[index].clone());
        assert_eq!(field.preview.as_deref(), Some(input), "{field:?}");
        assert_eq!(field.state, FieldState::Set);
    }
    for (index, input, reason) in [
        (0, "5", "단위가 없는 양"),
        (1, "5 Q", "단위 표에 없는 철자"),
    ] {
        assert!(
            harness
                .update(|view, window, cx| view.set_field(index, input, window, cx))
                .is_ok()
        );
        harness.draw();
        let field = harness.frame(|view, cx| view.frame(cx).fields[index].clone());
        assert_eq!(field.preview, None);
        assert_eq!(field.state, FieldState::Refused(Arc::from(reason)));
    }
    harness.finish();
}

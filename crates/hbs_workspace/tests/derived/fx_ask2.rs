//! Package FX-ASK2 (ADR 0043, design 6.6): the person lines in the authoring list. `ask` and
//! `operator` are keywords of the list as the others are: each takes its question or instruction
//! as one quoted text, and the line written is the one the planner checks. No `hbs.exe` is
//! started.

use gpui::TestAppContext;
use hbs_script::WritePlace;
use hbs_workspace::{AuthorOp, AuthorValue};

use super::{open, open_folder, set_profile, text_of};
use crate::support::{Scratch, Services, example_project, product_place};

/// The slips: a person line missing from the list (before the package the list knew the 29
/// keywords only), its field another kind than a quoted text (the line written unquoted, or a
/// quote inside the text breaking the line), a line under a window offered as fit, the written
/// line refused by the check of the insertion.
#[gpui::test]
fn the_authoring_list_offers_the_person_lines_with_their_text(cx: &mut TestAppContext) {
    let scratch = Scratch::new("author-person-lines");
    let example = example_project(&scratch);
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    set_profile(&services, Some(&example.join("duts/ecu_a.dut.toml")), cx);
    let path = example.join("tests/person.hbt");
    let bytes = b"uses supply main\ntest Example\n  main.on\n";
    std::fs::write(&path, bytes).unwrap();
    let id = open(&services, &path, cx);
    let text = text_of(&services, id, cx);
    let place = WritePlace::Inside(text.lines()[1].id);
    let source = services
        .analysis
        .read_with(cx, |a, _| a.author_source(id))
        .unwrap();
    let rows = source.choices(place).unwrap();
    for (keyword, field, value, written) in [
        (
            "ask",
            "Question",
            r#"Is the "LED" green?"#,
            r#"  ask "Is the \"LED\" green?""#,
        ),
        (
            "operator",
            "Instruction",
            "Press the reset button",
            r#"  operator "Press the reset button""#,
        ),
    ] {
        let row = rows
            .iter()
            .find(|r| r.label == keyword)
            .unwrap_or_else(|| panic!("no {keyword} in the list"));
        assert!(row.disabled.is_none(), "{keyword}: {:?}", row.disabled);
        assert_eq!(row.fields.len(), 1, "{keyword}");
        assert_eq!(row.fields[0].name, field);
        assert!(matches!(
            row.fields[0].kind,
            AuthorValue::Typed(hbs_schema::ValueType::Text)
        ));
        let change = source
            .prepare(AuthorOp::Insert(place), Some(row), &[value.to_owned()])
            .unwrap_or_else(|reason| panic!("{keyword}: {reason:?}"));
        assert!(
            change.patches.iter().any(|p| p.text.contains(written)),
            "{keyword}: {change:?}"
        );
    }
    // The file's own depth takes no person line.
    let root = source.choices(WritePlace::Root).unwrap();
    for keyword in ["ask", "operator"] {
        assert!(
            root.iter()
                .find(|r| r.label == keyword)
                .is_none_or(|r| r.disabled.is_some()),
            "{keyword} offered at the file's depth"
        );
    }
    scratch.finish();
}

/// Fix round 1, item 3: the length of a person line has its own words, in the form of the other
/// unknown lengths, in both languages. The slips: the length written as `0 ms`, as the device's
/// action or a condition's wait, or in one language only.
#[test]
fn a_person_line_s_length_is_the_unknown_of_the_person_s_answer() {
    use hbs_plan::{Length, LengthUnknown};
    use hbs_workspace::{Language, PlanAnchor, plan_interval_text_in, plan_length_text_in};
    let person = Length::Unknown(LengthUnknown::Person);
    assert_eq!(
        plan_length_text_in(person, Language::Korean),
        "모름(사람의 답)"
    );
    assert_eq!(
        plan_length_text_in(person, Language::English),
        "Unknown (person's answer)"
    );
    assert_eq!(
        plan_interval_text_in(PlanAnchor::PreviousLine, person, Language::Korean),
        "계획 · 상대 · 기준 앞 줄 끝 · 길이 모름(사람의 답)"
    );
    let english = plan_interval_text_in(PlanAnchor::PreviousLine, person, Language::English);
    assert!(
        english.ends_with(" · Length Unknown (person's answer)"),
        "{english}"
    );
}

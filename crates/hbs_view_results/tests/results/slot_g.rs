//! Package SLOT-G (ADR 0067 decision 4, judgment J164; `hbs_view_results.md` 「SLOT-G」): a slot
//! that did not keep its time is a warning beside the verdict. The test's row says it and keeps
//! its verdict, a row under the test says each overrun with its amount and what was late, a slot
//! of the file scope is the file's warning, and a line's evidence says the place of a line of an
//! ordered expectation and how late an end read asked. The record is the hand pass record with
//! hand slot facts of record version 6 (`hbs_runs::fixtures::slot_overran_results`), in both
//! languages.

use hbs_runs::fixtures::slot_overran_results;
use hbs_ui::icons::Icon;
use std::collections::BTreeMap;

const TITLE: &str = "Power on draws nominal current";

/// Criterion 3: the test's row keeps its verdict (`통과`, its success icon) with the warning word
/// beside it, a warning row under it says the overrun `슬롯 시간 넘김 · 2 ms · 줄이 늦음` at the
/// place of its `slot` line, and the file's slot is the file's warning row. Catches an overrun
/// that changes the verdict or its icon, an overrun left out of the results (the screen before
/// SLOT-G said nothing of a slot without verdict lines), the amount or the cause dropped, and a
/// file scope's overrun lost.
#[gpui::test]
fn an_overran_slot_is_a_warning_beside_the_tests_verdict(cx: &mut gpui::TestAppContext) {
    use gpui::Focusable;
    let (mut visual, view, _) = crate::support::open(cx);
    super::show(&mut visual, &view, slot_overran_results());
    visual.update(|w, cx| view.read(cx).focus_handle(cx).focus(w, cx));
    let mut rows = BTreeMap::new();
    for key in ["home", "pagedown", "end"] {
        visual.simulate_keystrokes(key);
        super::draw(&mut visual);
        for row in visual
            .update(|_, cx| view.read(cx).frame().visible_rows)
            .iter()
        {
            if let Some(label) = &row.label {
                rows.insert(label.to_string(), (row.icon, row.detail.clone()));
            }
        }
    }
    let test = rows
        .iter()
        .find(|(label, _)| label.ends_with(&format!("· 통과 · {TITLE} · 슬롯 시간 넘김")))
        .unwrap_or_else(|| panic!("no test row with the warning: {rows:#?}"));
    assert_eq!(test.1.0, Some(Icon::Success));
    let warning = format!("{TITLE} · 슬롯 시간 넘김 · 2 ms · 줄이 늦음");
    let (icon, detail) = rows
        .get(&warning)
        .unwrap_or_else(|| panic!("no overrun row: {rows:#?}"));
    assert_eq!(*icon, Some(Icon::Warning));
    assert!(
        detail.as_deref().is_some_and(|d| d.ends_with("4줄")),
        "{detail:?}"
    );
    assert!(
        rows.iter().any(|(label, (icon, detail))| label
            .ends_with(" · 슬롯 시간 넘김 · 1.5 ms · 다음 슬롯 준비가 늦음")
            && *icon == Some(Icon::Warning)
            && detail.as_deref().is_some_and(|d| d.ends_with("2줄"))),
        "no file overrun row: {rows:#?}"
    );
}

/// Criterion 3: the evidence of a line of a slot says its place in an ordered expectation and
/// how late its end read asked, in both languages. Catches the record's `ordinal` and
/// `read_late` dropped from the screen, and the place said as the record line's number.
#[test]
fn a_lines_evidence_says_its_ordinal_and_its_end_reads_lateness() {
    let record = slot_overran_results();
    for (lang, ordinal, late) in [
        (
            hbs_ui::UiLanguage::Korean,
            "2번째 사건",
            "끝 읽기 · E 뒤 2 ms에 요청",
        ),
        (
            hbs_ui::UiLanguage::English,
            "Event 2",
            "End read · Requested 2 ms after E",
        ),
    ] {
        let evidence = hbs_view_results::tests_evidence_in(lang, &record);
        let first = &evidence[0][0];
        assert!(
            first.contains(&format!(" · {ordinal} · ")),
            "{lang:?}: {first}"
        );
        assert!(first.contains(late), "{lang:?}: {first}");
        // The other lines have no slot words (each row begins with its record line, `Event 22`).
        assert!(
            evidence[0][1..]
                .iter()
                .all(|e| !e.contains(&format!(" · {ordinal}")) && !e.contains(late)),
            "{evidence:?}"
        );
    }
}

//! Package SLOT-G (ADR 0067, criterion 1): the end read in the authoring list. A level reading
//! of a role gives the row `expect <reading> · at end`, which writes `expect C at end` and stands
//! directly under a `slot` line only (`at-end-needs-slot`). No `hbs.exe` is started.

use gpui::TestAppContext;
use hbs_script::WritePlace;
use hbs_workspace::AuthorOp;

use super::{open, open_folder, set_profile, text_of};
use crate::support::{Scratch, Services, example_project, product_place};

/// The slips: no end read in the list (only the window `expect` of a level), an end read offered
/// for an event reading (`at-end-needs-level`), offered at a place that is not directly under a
/// `slot` line (under the step, under a `within`), and the written line without its `at end` or
/// refused by the check of the insertion.
#[gpui::test]
fn the_authoring_list_offers_an_end_read_under_a_slot_only(cx: &mut TestAppContext) {
    let scratch = Scratch::new("author-end-read");
    let example = example_project(&scratch);
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    set_profile(&services, Some(&example.join("duts/ecu_a.dut.toml")), cx);
    let path = example.join("tests/end_read.hbt");
    let bytes = b"uses can bus\ntest Example\n  step One\n    slot 10 ms\n      expect bus.frame id=1\n    bus.send id=1 data=hex\"01\"\n      within 5 ms\n        expect bus.frame id=1\n";
    std::fs::write(&path, bytes).unwrap();
    let id = open(&services, &path, cx);
    let text = text_of(&services, id, cx);
    let source = services
        .analysis
        .read_with(cx, |a, _| a.author_source(id))
        .unwrap();
    let line = |number: usize| text.lines()[number - 1].id;
    // Under the `slot` line: the level `state` has an end read, the event `frame` none.
    let in_slot = WritePlace::Inside(line(4));
    let rows = source.choices(in_slot).unwrap();
    let end = rows
        .iter()
        .find(|r| r.label == "expect bus.state · at end")
        .unwrap_or_else(|| {
            let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
            panic!("no end read row: {labels:?}")
        });
    assert!(end.disabled.is_none(), "{:?}", end.disabled);
    assert!(
        rows.iter()
            .all(|r| !(r.label.starts_with("expect bus.frame") && r.label.ends_with("at end"))),
        "an end read of an event"
    );
    let values: Vec<String> = end
        .fields
        .iter()
        .map(|field| match field.name.as_str() {
            "Operator" => "==".to_owned(),
            "Value" => "on".to_owned(),
            _ => String::new(),
        })
        .collect();
    let change = source
        .prepare(AuthorOp::Insert(in_slot), Some(end), &values)
        .unwrap_or_else(|reason| panic!("end read: {reason:?}"));
    assert!(
        change
            .patches
            .iter()
            .any(|p| p.text.contains("      expect bus.state == on at end")),
        "{change:?}"
    );
    // After the slot's line, inside the step, and under a `within`: no end read.
    for place in [
        WritePlace::After(line(4)),
        WritePlace::Inside(line(3)),
        WritePlace::Inside(line(7)),
    ] {
        let rows = source.choices(place).unwrap();
        let end = rows
            .iter()
            .find(|r| r.label == "expect bus.state · at end")
            .unwrap_or_else(|| panic!("the row is listed at {place:?}"));
        assert!(end.disabled.is_some(), "end read offered at {place:?}");
    }
    // Before the slot's first child it is still directly under the slot.
    let rows = source.choices(WritePlace::Before(line(5))).unwrap();
    assert!(
        rows.iter()
            .any(|r| r.label == "expect bus.state · at end" && r.disabled.is_none())
    );
    scratch.finish();
}

//! Package SLOT-N1 (ADR 0067, `hbs_script.md` 32.5): the slot forms in the authoring list.
//! `slot` and `then` are keywords of the list as the others are, paired with
//! `hbs_catalog::KEYWORD_ENTRIES`: `slot` takes its length and stands at the first line of a
//! step only, `then` comes from the event readings of the roles and stands under an event
//! `expect` of a window only. No `hbs.exe` is started.

use gpui::TestAppContext;
use hbs_schema::{Dimension, ValueType};
use hbs_script::WritePlace;
use hbs_workspace::{AuthorOp, AuthorValue};

use super::{open, open_folder, set_profile, text_of};
use crate::support::{Scratch, Services, example_project, product_place};

/// The slips: `slot` or `then` missing from the list (the pair of `KEYWORD_ENTRIES` left
/// out), `slot` offered under a line that is not the first of a step (the insertion would be
/// `slot-not-first`), its length field another kind than a duration, `then` offered under an
/// `expect` outside a window, the written lines refused by the check of the insertion.
#[gpui::test]
fn the_authoring_list_offers_slot_and_then_at_their_places(cx: &mut TestAppContext) {
    let scratch = Scratch::new("author-slot-lines");
    let example = example_project(&scratch);
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    set_profile(&services, Some(&example.join("duts/ecu_a.dut.toml")), cx);
    let path = example.join("tests/slot.hbt");
    let bytes = b"uses can bus\ntest Example\n  step One\n    bus.send id=1 data=hex\"01\"\n      within 5 ms\n        expect bus.frame id=1\n    expect bus.state == on\n";
    std::fs::write(&path, bytes).unwrap();
    let id = open(&services, &path, cx);
    let text = text_of(&services, id, cx);
    let source = services
        .analysis
        .read_with(cx, |a, _| a.author_source(id))
        .unwrap();
    let line = |number: usize| text.lines()[number - 1].id;
    // `slot` before the first line of the step.
    let first = WritePlace::Before(line(4));
    let rows = source.choices(first).unwrap();
    let slot = rows
        .iter()
        .find(|r| r.label == "slot")
        .unwrap_or_else(|| panic!("no slot in the list"));
    assert!(slot.disabled.is_none(), "{:?}", slot.disabled);
    assert_eq!(slot.fields.len(), 1);
    assert!(matches!(
        slot.fields[0].kind,
        AuthorValue::Typed(ValueType::Quantity(Dimension::Duration))
    ));
    let change = source
        .prepare(AuthorOp::Insert(first), Some(slot), &["10 ms".to_owned()])
        .unwrap_or_else(|reason| panic!("slot: {reason:?}"));
    assert!(
        change
            .patches
            .iter()
            .any(|p| p.text.contains("    slot 10 ms")),
        "{change:?}"
    );
    // Not after the first line, nor inside the step at its end.
    for place in [WritePlace::After(line(4)), WritePlace::Inside(line(3))] {
        let rows = source.choices(place).unwrap();
        assert!(
            rows.iter()
                .find(|r| r.label == "slot")
                .is_none_or(|r| r.disabled.is_some()),
            "slot offered at {place:?}"
        );
    }
    // `then` under the event `expect` of the window, from the event reading `bus.frame` (its field `data`).
    let ordered = WritePlace::Inside(line(6));
    let rows = source.choices(ordered).unwrap();
    let then = rows
        .iter()
        .find(|r| r.label == "then bus.frame.data · occurs")
        .unwrap_or_else(|| {
            let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
            panic!("no then row: {labels:?}")
        });
    assert!(then.disabled.is_none(), "{:?}", then.disabled);
    let values: Vec<String> = then
        .fields
        .iter()
        .map(|field| match field.name.as_str() {
            "id" => "1".to_owned(),
            _ => String::new(),
        })
        .collect();
    let change = source
        .prepare(AuthorOp::Insert(ordered), Some(then), &values)
        .unwrap_or_else(|reason| panic!("then: {reason:?}"));
    assert!(
        change
            .patches
            .iter()
            .any(|p| p.text.contains("          then bus.frame.data id=1")),
        "{change:?}"
    );
    // Not under the `expect` outside a window.
    let rows = source.choices(WritePlace::Inside(line(7))).unwrap();
    assert!(
        rows.iter()
            .filter(|r| r.label.starts_with("then"))
            .all(|r| r.disabled.is_some()),
        "then offered outside a window"
    );
    scratch.finish();
}

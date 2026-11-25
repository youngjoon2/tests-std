use super::*;
use gpui::TestAppContext;
use hbs_view_command::{CommandEvent, FieldState};
use hbs_workspace::DocumentEvent;
use std::cell::RefCell;
use std::rc::Rc;

/// E1-E4/E7: catches normalization, patching neighboring bytes, implicit apply and split undo.
#[gpui::test]
fn token_edits_and_optional_insertion_preview_save_and_undo_exactly(cx: &mut TestAppContext) {
    let cases = [
        (
            "test Example\n  main.set voltage=12V limit=2A\n",
            "test Example\n  main.set voltage=13 V limit=2A\n",
            given::form_suite_set(),
            vec![("voltage", "12V"), ("limit", "2A")],
            0,
            "13 V",
            "13 V",
            "12V",
        ),
        (
            "test Example\n  probe.load image=$dut.image.app  # note\n",
            "test Example\n  probe.load image=$dut.image.app verify=false  # note\n",
            given::form_flash_load(),
            vec![("image", "$dut.image.app")],
            1,
            "false",
            " verify=false",
            "",
        ),
        (
            "test Example\n  probe.reset mode=halt # note\n",
            "test Example\n  probe.reset mode=run # note\n",
            given::form_boot_reset(),
            vec![("mode", "halt")],
            0,
            "run",
            "run",
            "halt",
        ),
        (
            "\u{feff}test 한글 제목\r\n  main.set voltage=12V limit=2A # 주석\r\n",
            "\u{feff}test 한글 제목\r\n  main.set voltage=13 V limit=2A # 주석\r\n",
            given::form_suite_set(),
            vec![("voltage", "12V"), ("limit", "2A")],
            0,
            "13 V",
            "13 V",
            "12V",
        ),
    ];
    for (before, after, template, args, index, input, preview, old) in cases {
        let mut harness = open(cx, before.as_bytes());
        let snapshot = harness.snapshot();
        let line = snapshot.text.lines()[1].id;
        let value = form_at(template, &snapshot.text, line, &args);
        publish(&mut harness, value);
        let changed = Rc::new(RefCell::new(Vec::new()));
        let sink = changed.clone();
        let documents = harness.services.documents.clone();
        let subscription = harness.cx.update(|_, cx| {
            cx.subscribe(&documents, move |_, event: &DocumentEvent, _| {
                if let DocumentEvent::Changed { snapshot, .. } = event {
                    sink.borrow_mut().push(snapshot.clone());
                }
            })
        });
        assert!(
            harness
                .update(|view, window, cx| view.set_field(index, input, window, cx))
                .is_ok()
        );
        harness.draw();
        assert_eq!(
            harness
                .frame(|view, cx| view.frame(cx).fields[index].preview.clone())
                .as_deref(),
            Some(preview)
        );
        if old.is_empty() {
            let frame = harness.frame(|v, cx| v.frame(cx));
            assert!(
                frame
                    .rows
                    .iter()
                    .any(|r| r.label.starts_with("필수: 아니요 · 기본값: "))
            );
            assert_eq!(frame.fields[index].state, FieldState::NotSet);
            assert!(
                frame
                    .rows
                    .iter()
                    .any(|r| r.label.as_ref() == "verify · 설정 안 함"
                        && r.icon == Some(hbs_ui::icons::Icon::Info))
            );
            assert!(
                frame
                    .rows
                    .iter()
                    .any(|r| r.label.as_ref() == "미리보기:  verify=false")
            );
        }
        assert_eq!(harness.snapshot(), snapshot);
        assert!(
            harness
                .update(|view, window, cx| view.apply_field(index, window, cx))
                .is_ok()
        );
        harness.draw();
        assert_eq!(harness.snapshot().text.as_bytes(), after.as_bytes());
        assert_eq!(changed.borrow().len(), 1);
        let old_range = if old.is_empty() {
            let end = span(&snapshot.text, "$dut.image.app").end;
            ByteRange { start: end, end }
        } else {
            span(&snapshot.text, old)
        };
        assert_eq!(changed.borrow()[0].last_change.unwrap().span.old, old_range);
        let id = harness.id;
        assert!(
            documents
                .update(&mut harness.cx, |documents, cx| documents.save(id, cx))
                .is_ok()
        );
        harness.draw();
        assert_eq!(std::fs::read(&harness.path).unwrap(), after.as_bytes());
        assert!(
            documents
                .update(&mut harness.cx, |documents, cx| documents.undo(id, cx))
                .is_ok()
        );
        assert_eq!(harness.snapshot().text.as_bytes(), before.as_bytes());
        drop(subscription);
        harness.finish();
    }
}

/// E5/E9: catches invented units, coerced enum/int values and argument/comment injection.
#[gpui::test]
fn invalid_tokens_keep_the_draft_with_one_notice_and_no_history(cx: &mut TestAppContext) {
    for (kind, input, reason) in [
        (
            hbs_schema::ValueType::Quantity(hbs_schema::Dimension::Voltage),
            "13",
            "단위가 없는 양",
        ),
        (
            hbs_schema::ValueType::Quantity(hbs_schema::Dimension::Voltage),
            "13 A",
            "선언된 타입의 값이 아님",
        ),
        (
            hbs_schema::ValueType::Enum(vec![hbs_schema::fixtures::name("halt")]),
            "run",
            "선언된 타입의 값이 아님",
        ),
        (
            hbs_schema::ValueType::Int,
            "word",
            "선언된 타입의 값이 아님",
        ),
        (
            hbs_schema::ValueType::Int,
            "$dut.x other=2",
            "원문의 한 값이 아님",
        ),
        (
            hbs_schema::ValueType::Int,
            "$dut.x # comment",
            "원문의 한 값이 아님",
        ),
    ] {
        let mut harness = open(cx, b"test Example\n  main.set voltage=12V limit=2A\n");
        let before = harness.snapshot();
        let mut value = form_at(
            given::form_suite_set(),
            &before.text,
            before.text.lines()[1].id,
            &[("voltage", "12V"), ("limit", "2A")],
        );
        if let PlanAnswer::Resolved(form) = &mut value {
            form.fields[0].value_type = kind;
        }
        publish(&mut harness, value);
        let notices = Rc::new(RefCell::new(Vec::new()));
        let sink = notices.clone();
        let view = harness.view.clone();
        let subscription = harness.cx.update(|_, cx| {
            cx.subscribe(&view, move |_, event: &CommandEvent, _| {
                sink.borrow_mut().push(event.clone())
            })
        });
        assert!(
            harness
                .update(|view, window, cx| view.set_field(0, input, window, cx))
                .is_ok()
        );
        harness.draw();
        let field = harness.frame(|view, cx| view.frame(cx).fields[0].clone());
        assert_eq!(field.text.as_ref(), input);
        assert_eq!(field.preview, None);
        assert_eq!(field.state, FieldState::Refused(Arc::from(reason)));
        let frame = harness.frame(|view, cx| view.frame(cx));
        assert!(
            frame
                .rows
                .iter()
                .any(|row| row.label.as_ref() == format!("voltage · {reason}")
                    && row.icon == Some(hbs_ui::icons::Icon::Error))
        );
        assert!(
            harness
                .update(|view, window, cx| view.apply_field(0, window, cx))
                .is_err()
        );
        assert_eq!(notices.borrow().len(), 1);
        assert_eq!(harness.snapshot(), before);
        assert!(!harness.snapshot().can_undo);
        drop(subscription);
        harness.finish();
    }
}

/// E6 (judgment 96 D-14, FR-UXA-11): catches a value above the DUT limit that the form writes
/// (the old OD-22), a clamp, and a refusal that drops the input. The limit of `voltage` is
/// `rail.vbat`, 16 V: `17 V` is refused with the structural editor's words, the text, revision
/// and history stay, and the input keeps `17 V`; `16 V` (the maximum) and `5 V` (below the
/// minimum 6 V, which the planner allows) are previewed.
#[gpui::test]
fn a_value_above_the_dut_limit_is_refused_and_nothing_is_written(cx: &mut TestAppContext) {
    let mut harness = open(
        cx,
        b"test Example
  main.set voltage=12V limit=2A
",
    );
    let before = harness.snapshot();
    publish(
        &mut harness,
        form_at(
            given::form_suite_set(),
            &before.text,
            before.text.lines()[1].id,
            &[("voltage", "12V"), ("limit", "2A")],
        ),
    );
    assert!(
        harness
            .update(|view, window, cx| view.set_field(0, "17 V", window, cx))
            .is_ok()
    );
    harness.draw();
    let field = harness.frame(|view, cx| view.frame(cx).fields[0].clone());
    assert_eq!(
        field.state,
        FieldState::Refused(Arc::from("값이 DUT 한계를 넘음"))
    );
    assert_eq!(field.text.as_ref(), "17 V");
    assert_eq!(field.preview, None);
    assert!(
        harness
            .update(|view, window, cx| view.apply_field(0, window, cx))
            .is_err()
    );
    harness.draw();
    assert_eq!(harness.snapshot(), before);
    assert_eq!(
        harness.frame(|view, cx| view.input(0).map(|input| input.read(cx).value().to_owned())),
        Some("17 V".to_owned())
    );
    for (value, preview) in [("16 V", "16 V"), ("5 V", "5 V")] {
        assert!(
            harness
                .update(|view, window, cx| view.set_field(0, value, window, cx))
                .is_ok()
        );
        harness.draw();
        assert_eq!(
            harness
                .frame(|view, cx| view.frame(cx).fields[0].preview.clone())
                .as_deref(),
            Some(preview),
            "{value}"
        );
    }
    harness.finish();
}

/// E6: catches diagnostics of a value written in the source silently replaced with a generic
/// state.
#[gpui::test]
fn the_supplied_diagnostic_of_a_written_value_is_visible(cx: &mut TestAppContext) {
    let mut harness = open(
        cx,
        b"test Example
  main.set voltage=17 V limit=2A
",
    );
    let after = harness.snapshot();
    let mut checked = (*analysis(&mut harness)).clone();
    checked.findings = Arc::from([hbs_workspace::Finding {
        diagnostic: hbs_schema::Diagnostic {
            severity: hbs_schema::Severity::Error,
            layer: hbs_schema::Layer::Binding,
            kind: hbs_schema::DiagnosticKind("limit-exceeded"),
            range: span(&after.text, "17 V"),
            message: "hand limit finding".into(),
            translation: None,
            data: hbs_schema::DiagnosticData::None,
        },
        layer: hbs_workspace::CheckLayer::Bench,
        fix: hbs_workspace::FixState::NoFixFunction,
    }]);
    let form = form_at(
        given::form_suite_set(),
        &after.text,
        after.text.lines()[1].id,
        &[("voltage", "17 V"), ("limit", "2A")],
    );
    let reply = given::form_reply(
        given::form_request(2),
        checked.key,
        after.text.lines()[1].id,
        form,
    );
    publish_reply(&mut harness, Arc::new(checked), reply);
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).fields[0].state.clone()),
        FieldState::Diagnosed {
            kind: Arc::from("limit-exceeded"),
            severity: hbs_schema::Severity::Error
        }
    );
    harness.finish();
}

#[gpui::test]
fn keyboard_form_edit_keeps_a_draft_until_the_apply_button_is_activated(cx: &mut TestAppContext) {
    use gpui::Focusable;
    let mut h = open(cx, b"test Keys\n  main.set voltage=12V limit=2A\n");
    let before = h.snapshot();
    let declared = form_at(
        given::form_suite_set(),
        &before.text,
        before.text.lines()[1].id,
        &[("voltage", "12V"), ("limit", "2A")],
    );
    publish(&mut h, declared);
    h.update(|v, w, cx| w.focus(&v.focus_handle(cx), cx));
    h.cx.simulate_keystrokes("tab");
    let handle = h.frame(|v, cx| v.input(0).unwrap().focus_handle(cx));
    assert!(h.cx.update(|w, _| handle.is_focused(w)));
    h.cx.simulate_keystrokes("ctrl-a");
    h.cx.simulate_input("13 V");
    h.draw();
    assert_eq!(h.snapshot().text.as_bytes(), before.text.as_bytes());
    assert!(h.frame(|v, cx| {
        v.frame(cx)
            .rows
            .iter()
            .any(|row| row.label.as_ref() == "미리보기: 13 V")
    }));
    h.cx.simulate_keystrokes("tab enter");
    h.draw();
    assert_eq!(
        h.snapshot().text.as_bytes(),
        b"test Keys\n  main.set voltage=13 V limit=2A\n"
    );
    let documents = h.services.documents.clone();
    let id = h.id;
    documents.update(&mut h.cx, |d, cx| d.undo(id, cx)).unwrap();
    assert_eq!(h.snapshot().text.as_bytes(), before.text.as_bytes());
    h.finish();
}

/// FR-UXA-9: catches a form that makes its field inputs again when the analysis of an applied
/// value comes, so focus stays on a dropped input and Tab goes nowhere. After `13 V` is applied
/// with Enter and the new form of the same line arrives, the voltage field is the same input
/// with focus, and Tab, Tab reaches the limit field.
#[gpui::test]
fn after_an_applied_value_the_inputs_stay_and_tab_goes_on(cx: &mut TestAppContext) {
    use gpui::Focusable;
    let mut h = open(cx, b"test Keys\n  main.set voltage=12V limit=2A\n");
    let before = h.snapshot();
    publish(
        &mut h,
        form_at(
            given::form_suite_set(),
            &before.text,
            before.text.lines()[1].id,
            &[("voltage", "12V"), ("limit", "2A")],
        ),
    );
    h.update(|v, w, cx| w.focus(&v.focus_handle(cx), cx));
    h.cx.simulate_keystrokes("tab");
    let first = h.frame(|v, _| v.input(0).unwrap());
    let handle = h.frame(|_, cx| first.focus_handle(cx));
    assert!(h.cx.update(|w, _| handle.is_focused(w)));
    h.cx.simulate_keystrokes("ctrl-a");
    h.cx.simulate_input("13 V");
    h.draw();
    h.cx.simulate_keystrokes("enter");
    h.draw();
    let after = h.snapshot();
    assert_eq!(
        after.text.as_bytes(),
        b"test Keys\n  main.set voltage=13 V limit=2A\n"
    );
    publish(
        &mut h,
        form_at(
            given::form_suite_set(),
            &after.text,
            after.text.lines()[1].id,
            &[("voltage", "13 V"), ("limit", "2A")],
        ),
    );
    h.draw();
    assert_eq!(h.frame(|v, _| v.input(0)), Some(first.clone()));
    assert!(h.cx.update(|w, _| handle.is_focused(w)));
    assert_eq!(
        h.frame(|v, cx| v.input(0).unwrap().read(cx).value().to_owned()),
        "13 V"
    );
    h.cx.simulate_keystrokes("tab tab");
    let limit = h.frame(|v, cx| v.input(1).unwrap().focus_handle(cx));
    assert!(h.cx.update(|w, _| limit.is_focused(w)));
    h.finish();
}

/// FR-UXA-10: catches a finding row and a refusal that keep one language. The finding of the
/// written voltage shows its sentence in the window's language, and a refused limit value gets
/// its reason again in the language the window changes to.
#[gpui::test]
fn findings_and_refusals_follow_the_window_language(cx: &mut TestAppContext) {
    let mut h = open(cx, b"test Example\n  main.set voltage=17 V limit=2A\n");
    let text = h.snapshot();
    let line = text.text.lines()[1].id;
    let mut checked = (*analysis(&mut h)).clone();
    checked.findings = Arc::from([hbs_workspace::Finding {
        diagnostic: hbs_schema::Diagnostic {
            severity: hbs_schema::Severity::Error,
            layer: hbs_schema::Layer::Binding,
            kind: hbs_schema::DiagnosticKind("limit-exceeded"),
            range: span(&text.text, "17 V"),
            message: "한계를 넘는 값".into(),
            translation: Some((
                hbs_schema::language::Language::English,
                "value above the limit".into(),
            )),
            data: hbs_schema::DiagnosticData::None,
        },
        layer: hbs_workspace::CheckLayer::Bench,
        fix: hbs_workspace::FixState::NoFixFunction,
    }]);
    let form = form_at(
        given::form_suite_set(),
        &text.text,
        line,
        &[("voltage", "17 V"), ("limit", "2A")],
    );
    let key = checked.key;
    publish_reply(
        &mut h,
        Arc::new(checked),
        given::form_reply(given::form_request(2), key, line, form),
    );
    h.draw();
    let rows = |h: &mut Harness<CommandView>| -> Vec<String> {
        h.frame(|v, cx| {
            v.frame(cx)
                .rows
                .iter()
                .map(|row| row.label.to_string())
                .collect()
        })
    };
    let shown = rows(&mut h);
    assert!(
        shown
            .iter()
            .any(|row| row.starts_with("limit-exceeded · ") && row.ends_with(" · 한계를 넘는 값")),
        "{shown:?}"
    );
    h.set_language(hbs_ui::UiLanguage::English);
    let shown = rows(&mut h);
    assert!(
        shown
            .iter()
            .any(|row| row.starts_with("limit-exceeded · ")
                && row.ends_with(" · value above the limit")),
        "{shown:?}"
    );
    assert!(
        !shown.iter().any(|row| row.contains("한계를 넘는 값")),
        "{shown:?}"
    );
    assert!(
        h.update(|view, window, cx| view.set_field(1, "5", window, cx))
            .is_ok()
    );
    h.draw();
    assert_eq!(
        h.frame(|view, cx| view.frame(cx).fields[1].state.clone()),
        FieldState::Refused(Arc::from("Quantity has no unit"))
    );
    h.set_language(hbs_ui::UiLanguage::Korean);
    assert_eq!(
        h.frame(|view, cx| view.frame(cx).fields[1].state.clone()),
        FieldState::Refused(Arc::from("단위가 없는 양"))
    );
    h.finish();
}

/// FX-DOC1 request 6a (judgment D-25; package FX-GEN-W2): the form takes a value below zero of a
/// field bound to a DUT limit as the planner and the guard take it, only when the limit's `min`
/// is written below zero. With the limit of `voltage` at `-2 V .. 16 V`, `-1 V` is previewed;
/// at `6 V .. 16 V` and with no minimum, `-1 V` is refused with the structural editor's words
/// and nothing is written. Catches: every value below zero refused whatever the minimum (the
/// code before FX-GEN-W2), a value below zero taken against a limit that does not take one.
#[gpui::test]
fn a_value_below_zero_is_taken_only_when_the_limits_minimum_is_below_zero(cx: &mut TestAppContext) {
    use hbs_plan::FieldLimit;
    let mut harness = open(
        cx,
        b"test Example
  main.set voltage=12V limit=2A
",
    );
    let before = harness.snapshot();
    let with_minimum = |min: Option<hbs_schema::Quantity>| {
        let mut answer = form_at(
            given::form_suite_set(),
            &before.text,
            before.text.lines()[1].id,
            &[("voltage", "12V"), ("limit", "2A")],
        );
        let PlanAnswer::Resolved(form) = &mut answer else {
            panic!("the fixture is a resolved form");
        };
        let Some(FieldLimit::Bound(limit)) = &mut form.fields[0].limit else {
            panic!("the fixture's voltage is bound to a limit");
        };
        limit.min_from = min.as_ref().map(|_| hbs_bench::BoundSource::Limit);
        limit.min_origin = min.as_ref().map(|_| "rail.vbat.min".to_owned());
        limit.min = min;
        answer
    };
    for (min, refused) in [
        (Some(hbs_schema::fixtures::volts(-2, 0)), false),
        (Some(hbs_schema::fixtures::volts(6, 0)), true),
        (None, true),
    ] {
        publish(&mut harness, with_minimum(min.clone()));
        assert!(
            harness
                .update(|view, window, cx| view.set_field(0, "-1 V", window, cx))
                .is_ok()
        );
        harness.draw();
        let field = harness.frame(|view, cx| view.frame(cx).fields[0].clone());
        if refused {
            assert_eq!(
                field.state,
                FieldState::Refused(Arc::from("선언 또는 인자가 올바르지 않음")),
                "{min:?}"
            );
            assert_eq!(field.preview, None, "{min:?}");
        } else {
            assert_eq!(field.preview.as_deref(), Some("-1 V"), "{min:?}");
        }
        assert_eq!(field.text.as_ref(), "-1 V", "{min:?}");
        assert_eq!(harness.snapshot(), before, "{min:?}");
    }
    harness.finish();
}

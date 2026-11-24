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

/// E6: catches range clamping and diagnostics silently replaced with a generic state.
#[gpui::test]
fn out_of_range_token_is_written_then_the_supplied_diagnostic_is_visible(cx: &mut TestAppContext) {
    let mut harness = open(cx, b"test Example\n  main.set voltage=12V limit=2A\n");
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
    assert!(
        harness
            .update(|view, window, cx| view.apply_field(0, window, cx))
            .is_ok()
    );
    harness.draw();
    assert_eq!(
        harness.snapshot().text.as_str(),
        "test Example\n  main.set voltage=17 V limit=2A\n"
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

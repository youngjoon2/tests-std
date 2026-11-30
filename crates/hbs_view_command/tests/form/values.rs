use super::*;
use gpui::{Focusable, TestAppContext};
use hbs_view_command::{FieldKind, FieldState, RangeNote};

/// The displayed command and help header must follow the current source and language.
#[gpui::test]
fn command_source_precedes_the_localized_help_at_ui14(cx: &mut TestAppContext) {
    for language in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let mut harness = Harness::open(
            cx,
            hbs_script::fixtures::TEXT_SUITE.as_bytes(),
            |_, services, appearance, window, cx| {
                appearance.update(cx, |a, cx| {
                    let font = hbs_ui::metrics::FontSize::new(14).unwrap();
                    a.set_fonts(font, font, cx);
                    a.set_language(language, cx);
                });
                create_command(
                    CommandServices::new(services.documents, services.navigator, services.analysis),
                    appearance,
                    0,
                    window,
                    cx,
                )
            },
        );
        let reply = publish(&mut harness, given::form_suite_set());
        let snapshot = harness.snapshot();
        let raw = snapshot
            .text
            .text(snapshot.text.line(reply.line).unwrap().content)
            .unwrap();
        let frame = harness.frame(|view, cx| view.frame(cx));
        let labels: Vec<_> = frame.rows.iter().map(|row| row.label.as_ref()).collect();
        assert_eq!(labels.first().copied(), Some(raw));
        assert_eq!(
            labels.get(1).copied(),
            Some(language.label("Command help", "명령 도움말"))
        );
        harness.finish();
    }
}

/// F1/F2: catches omitted extras/defaults/vendor flags, reordered fields and recalculated limits.
#[gpui::test]
fn all_ten_hand_forms_preserve_the_declared_fields_and_raw_arguments(cx: &mut TestAppContext) {
    let cases = [
        (hbs_script::fixtures::TEXT_SUITE, given::form_suite_set()),
        (
            hbs_script::fixtures::TEXT_SUITE,
            given::form_suite_set_without_profile(),
        ),
        (
            include_str!("../../../../fixtures/s2/checks/limit_unbound_fail.hbt"),
            given::form_unbound_set(),
        ),
        (
            include_str!("../../../../fixtures/s2/checks/arg_unknown_fail.hbt"),
            given::form_unknown_argument(),
        ),
        (
            hbs_script::fixtures::TEXT_S2_FLASH,
            given::form_flash_load(),
        ),
        (hbs_script::fixtures::TEXT_BOOT, given::form_boot_reset()),
        (
            hbs_script::fixtures::TEXT_S3_CYCLE,
            given::form_cycle_call(),
        ),
        (
            hbs_script::fixtures::TEXT_S3_CYCLE,
            given::form_cycle_start(),
        ),
        (
            include_str!("../../../../fixtures/s2/checks/unresolved_fail.hbt"),
            given::form_unresolved_verb(),
        ),
        (given::TEXT_FORM_VENDOR, given::form_vendor_action()),
    ];
    for (text, expected) in cases {
        let mut harness = open(cx, text.as_bytes());
        publish(&mut harness, expected.clone());
        let frame = harness.frame(|view, cx| view.frame(cx));
        match expected {
            PlanAnswer::Resolved(form) => {
                assert_eq!(frame.vendor_specific, form.vendor_specific);
                assert_eq!(frame.fields.len(), form.fields.len() + form.extra.len());
                for (index, expected) in form.fields.iter().enumerate() {
                    let actual = &frame.fields[index];
                    assert_eq!(actual.name.as_deref(), Some(expected.name.as_str()));
                    assert_eq!(
                        actual.kind,
                        FieldKind::Typed {
                            value_type: expected.value_type.clone(),
                            units: expected.units.clone().into()
                        }
                    );
                    assert_eq!(
                        actual.range,
                        Some(RangeNote {
                            declared: expected.range.clone(),
                            limit: expected.limit.clone()
                        })
                    );
                    assert_eq!(actual.required, expected.required);
                    assert_eq!(actual.default, expected.default);
                    assert_eq!(actual.written, expected.written);
                    if expected.written.is_none() {
                        assert_eq!(actual.state, FieldState::NotSet);
                        assert_eq!(actual.text.as_ref(), "");
                    }
                }
                for (actual, expected) in frame.fields[form.fields.len()..].iter().zip(form.extra) {
                    assert_eq!(actual.kind, FieldKind::Raw);
                    assert_eq!(actual.range, None);
                    assert_eq!(actual.text.as_ref(), expected.value.value);
                }
            }
            PlanAnswer::Unresolved { arguments, .. } => {
                assert!(frame.rows.iter().any(|r| r.label.as_ref() == "풀리지 않음"
                    && r.icon == Some(hbs_ui::icons::Icon::Unresolved)));
                assert_eq!(frame.fields.len(), arguments.len());
                for (actual, expected) in frame.fields.iter().zip(arguments) {
                    assert_eq!(actual.kind, FieldKind::Raw);
                    assert_eq!(actual.range, None);
                    assert_eq!(actual.text.as_ref(), expected.value.value);
                }
            }
            _ => panic!("hand case is a command"),
        }
        assert_eq!(frame.help, None);
        harness.finish();
    }

    let mut harness = open(cx, hbs_script::fixtures::TEXT_SUITE.as_bytes());
    let first = publish(&mut harness, given::form_suite_set());
    let mut second = (*first).clone();
    second.request = given::form_request(2);
    second.value = Ok(given::form_suite_set_without_profile());
    let checked = analysis(&mut harness);
    publish_reply(&mut harness, checked, Arc::new(second));
    assert!(matches!(
        &harness.frame(|view, cx| view.frame(cx)).fields[0]
            .range
            .as_ref()
            .unwrap()
            .limit,
        Some(hbs_plan::FieldLimit::NoProfile { .. })
    ));
    harness.finish();
}

/// E8/E9: catches raw-field suppression, reference expansion and quote normalization.
#[gpui::test]
fn raw_extra_and_reference_tokens_change_only_the_written_value(cx: &mut TestAppContext) {
    for (text, expected, template, args, index, input) in [
        (
            "test Example\n  main.set voltage=12V limit=2A slew=1V\n",
            "test Example\n  main.set voltage=12V limit=2A slew=$dut.slew\n",
            given::form_unknown_argument(),
            vec![("voltage", "12V"), ("limit", "2A"), ("slew", "1V")],
            2,
            "$dut.slew",
        ),
        (
            "test Example\n  main.boost voltage=12V limit=2A\n",
            "test Example\n  main.boost voltage=\"한글\" limit=2A\n",
            given::form_unresolved_verb(),
            vec![("voltage", "12V"), ("limit", "2A")],
            0,
            "\"한글\"",
        ),
        (
            "test Example\n  main.set voltage=12V limit=2A\n",
            "test Example\n  main.set voltage=$dut.rail.vbat.nominal limit=2A\n",
            given::form_suite_set(),
            vec![("voltage", "12V"), ("limit", "2A")],
            0,
            "$dut.rail.vbat.nominal",
        ),
    ] {
        let mut harness = open(cx, text.as_bytes());
        let before = harness.snapshot();
        publish(
            &mut harness,
            form_at(template, &before.text, before.text.lines()[1].id, &args),
        );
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
            Some(input)
        );
        assert!(
            harness
                .update(|view, window, cx| view.apply_field(index, window, cx))
                .is_ok()
        );
        harness.draw();
        assert_eq!(harness.snapshot().text.as_str(), expected);
        harness.finish();
    }
}

/// F7: catches eager input construction and a draft stored only in a discarded widget.
#[gpui::test]
fn large_schema_mounts_only_visible_inputs_and_retains_scrolled_drafts(cx: &mut TestAppContext) {
    let mut harness = open(cx, b"test Example\n  probe.load image=$dut.image.app\n");
    let before = harness.snapshot();
    let mut value = form_at(
        given::form_flash_load(),
        &before.text,
        before.text.lines()[1].id,
        &[("image", "$dut.image.app")],
    );
    if let PlanAnswer::Resolved(form) = &mut value {
        let sample = form.fields[1].clone();
        form.fields = (0..10_000)
            .map(|index| {
                let mut field = sample.clone();
                field.name = hbs_schema::fixtures::name(&format!("field_{index}"));
                field
            })
            .collect();
    }
    publish(&mut harness, value);
    assert!(harness.frame(|view, cx| view.frame(cx).rows_built) < 60);
    assert!(harness.frame(|view, _| view.input(0)).is_some());
    assert!(harness.frame(|view, _| view.input(9999)).is_none());
    assert!(
        harness
            .update(|view, window, cx| view.set_field(0, "false", window, cx))
            .is_ok()
    );
    harness.draw();
    let view = harness.view.clone();
    harness
        .cx
        .update(|window, cx| view.focus_handle(cx).focus(window, cx));
    harness.cx.simulate_keystrokes("end");
    harness.draw();
    assert!(harness.frame(|view, _| view.input(0)).is_none());
    assert!(harness.frame(|view, _| view.input(9999)).is_some());
    assert!(harness.frame(|view, cx| view.frame(cx).rows_built) < 60);
    harness.cx.simulate_keystrokes("home");
    harness.draw();
    assert_eq!(
        harness
            .frame(|view, cx| view.frame(cx).fields[0].text.clone())
            .as_ref(),
        "false"
    );
    let input = harness.frame(|view, _| view.input(0)).unwrap();
    assert_eq!(
        harness.cx.update(|_, cx| input.read(cx).value().to_owned()),
        "false"
    );
    assert_eq!(harness.snapshot(), before);
    harness.finish();
}

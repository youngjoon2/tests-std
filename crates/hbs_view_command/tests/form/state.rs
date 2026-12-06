use super::*;
use gpui::TestAppContext;
use hbs_view_command::{CommandTarget, DerivedState};
use hbs_workspace::{FindProjectError, LayerReason, LayerState, ProjectFileFault};

/// F4: catches accepting a reply by line alone, request alone, or a partial key.
#[gpui::test]
fn reversed_requests_and_every_changed_key_are_ignored(cx: &mut TestAppContext) {
    let mut harness = open(cx, hbs_script::fixtures::TEXT_SUITE.as_bytes());
    let first = publish(&mut harness, given::form_suite_set());
    let mut latest = (*first).clone();
    latest.request = given::form_request(2);
    latest.value = Ok(given::form_suite_set_without_profile());
    let latest = Arc::new(latest);
    assert!(
        harness
            .update(|view, _, cx| view.expect_form(latest.request, latest.key, latest.line, cx))
            .is_ok()
    );
    let waiting = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(waiting.state, DerivedState::Searching);
    assert!(matches!(waiting.target, CommandTarget::Pending { .. }));
    assert!(waiting.fields.is_empty() && waiting.help.is_none());
    assert!(
        harness
            .update(|view, window, cx| view.set_form(latest.clone(), now(latest.key), window, cx))
            .is_ok()
    );
    assert!(
        harness
            .update(|view, window, cx| view.set_form(first.clone(), now(first.key), window, cx))
            .is_ok()
    );
    harness.draw();
    let expected = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(expected.request, Some(latest.request));
    assert!(matches!(
        expected.fields[0].range.as_ref().unwrap().limit,
        Some(hbs_plan::FieldLimit::NoProfile { .. })
    ));
    let mut alternate = hbs_text::TextBuffer::new(hbs_text::TextDocument::parse(b"x").unwrap());
    alternate
        .apply(&[hbs_text::Patch {
            range: ByteRange { start: 0, end: 1 },
            text: "y".into(),
        }])
        .unwrap();
    assert_ne!(alternate.revision(), latest.key.revision);
    for dimension in 0..5 {
        let mut wrong = (*latest).clone();
        match dimension {
            0 => wrong.key.context += 1,
            1 => wrong.key.inputs += 1,
            2 => wrong.key.registry.as_mut().unwrap().0 += 1,
            3 => wrong.key.revision = alternate.revision(),
            _ => wrong.line = harness.snapshot().text.lines()[0].id,
        }
        assert!(
            harness
                .update(|view, window, cx| view.set_form(
                    Arc::new(wrong),
                    now(latest.key),
                    window,
                    cx
                ))
                .is_ok()
        );
        harness.draw();
        assert_eq!(harness.frame(|view, cx| view.frame(cx)), expected);
    }
    harness.finish();
}

/// F5: catches stale text being edited and unavailable reasons silently promoted to current.
#[gpui::test]
fn searching_stale_unavailable_and_current_keep_their_meanings(cx: &mut TestAppContext) {
    let mut harness = open(cx, hbs_script::fixtures::TEXT_SUITE.as_bytes());
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).state),
        DerivedState::Searching
    );
    assert!(
        harness
            .update(|view, window, cx| view.apply_field(0, window, cx))
            .is_err()
    );
    let reply = publish(&mut harness, given::form_suite_set());
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).state),
        DerivedState::Current
    );
    let checked = analysis(&mut harness);
    for dimension in 0..3 {
        let mut stale = now(reply.key);
        match dimension {
            0 => stale.context += 1,
            1 => stale.inputs += 1,
            _ => stale.registry.as_mut().unwrap().0 += 1,
        }
        assert!(
            harness
                .update(|view, window, cx| view.set_analysis(
                    Some(checked.clone()),
                    Some(stale),
                    window,
                    cx
                ))
                .is_ok()
        );
        assert_eq!(
            harness.frame(|view, cx| view.frame(cx).state),
            DerivedState::Stale
        );
        assert!(
            harness
                .update(|view, window, cx| view.apply_field(0, window, cx))
                .is_err()
        );
    }
    let mut registry = (*checked).clone();
    // The panel's state line keeps the short words: the cause the reason carries (FX-GEN-W) is
    // for the views that show one document's layers.
    registry.layers[1] = LayerState::Unavailable(LayerReason::ProjectFile(
        ProjectFileFault::Search(FindProjectError::ParentSegment),
    ));
    harness
        .update(|view, window, cx| {
            view.set_analysis(Some(Arc::new(registry)), Some(now(reply.key)), window, cx)
        })
        .unwrap();
    harness.cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:쓸 수 없음(프로젝트 파일에 문제가 있음)")
            .is_some()
    );
    let mut unavailable = (*checked).clone();
    unavailable.layers[2] = LayerState::Unavailable(LayerReason::NoDutProfile);
    assert!(
        harness
            .update(|view, window, cx| view.set_analysis(
                Some(Arc::new(unavailable)),
                Some(now(reply.key)),
                window,
                cx
            ))
            .is_ok()
    );
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).state),
        DerivedState::Current
    );
    let partial = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(
        partial.layer.as_deref(),
        Some("DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)")
    );
    assert!(!partial.fields.is_empty());
    assert!(
        harness
            .update(|view, window, cx| view.set_analysis(
                Some(checked),
                Some(now(reply.key)),
                window,
                cx
            ))
            .is_ok()
    );
    harness.draw();
    assert!(
        harness
            .update(|view, window, cx| view.set_field(0, "13 V", window, cx))
            .is_ok()
    );
    harness.draw();
    let before = harness.snapshot();
    let id = harness.id;
    let end = before.text.as_bytes().len();
    let documents = harness.services.documents.clone();
    assert!(
        documents
            .update(&mut harness.cx, |documents, cx| documents.edit(
                id,
                before.revision,
                &[hbs_text::Patch {
                    range: ByteRange { start: end, end },
                    text: "# external edit\n".into()
                }],
                hbs_workspace::EditMerge::NewStep,
                cx
            ))
            .is_ok()
    );
    let edited = harness.snapshot();
    assert!(
        harness
            .update(|view, window, cx| view.apply_field(0, window, cx))
            .is_err()
    );
    harness.cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        harness
            .cx
            .debug_bounds("status:refresh-cw.svg:낡음")
            .is_some()
    );
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:쓸 수 없음(현재 텍스트 분석이 필요함)")
            .is_some()
    );
    assert_eq!(harness.snapshot(), edited);
    harness.finish();
}

#[gpui::test]
fn form_failures_show_the_known_reason_and_help_failure_preserves_the_form(
    cx: &mut TestAppContext,
) {
    let mut harness = open(cx, hbs_script::fixtures::TEXT_SUITE.as_bytes());
    let accepted = publish(&mut harness, given::form_suite_set());
    let checked = analysis(&mut harness);
    let mut bad_help = (*accepted).clone();
    bad_help.help = None;
    bad_help.help_error = Some(Arc::new(hbs_schema::language::LocalizedText {
        english: "could not read the group parameter declaration · EXAMPLE.Group".into(),
        korean: "그룹 매개변수 선언을 읽지 못함".into(),
    }));
    publish_reply(&mut harness, checked.clone(), Arc::new(bad_help));
    let frame = harness.frame(|v, cx| v.frame(cx));
    assert!(frame.rows.iter().any(|row| row.label.as_ref()
        == "도움말: 쓸 수 없음(그룹 매개변수 선언을 읽지 못함)"
        && row.icon == Some(hbs_ui::icons::Icon::Warning)));
    assert!(!frame.fields.is_empty());
    // The help error is in both languages and the row follows a change (S7-LANG3).
    harness.set_language(hbs_ui::UiLanguage::English);
    let english = harness.frame(|v, cx| v.frame(cx));
    assert!(
        english.rows.iter().any(|row| row.label.as_ref()
            == "Help: Unavailable (could not read the group parameter declaration · EXAMPLE.Group)"),
        "{:?}",
        english.rows
    );
    harness.set_language(hbs_ui::UiLanguage::Korean);
    let mut failed = (*accepted).clone();
    failed.request = given::form_request(8);
    failed.value = Err(hbs_plan::FormError::SourceMismatch { line: failed.line });
    publish_reply(&mut harness, checked, Arc::new(failed));
    let frame = harness.frame(|v, cx| v.frame(cx));
    assert_eq!(
        frame.state,
        DerivedState::Unavailable(Arc::from("분석한 인자 범위와 원문이 다름"))
    );
    assert!(frame.fields.is_empty() && frame.help.is_none());
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:쓸 수 없음(분석한 인자 범위와 원문이 다름)")
            .is_some()
    );
    harness.finish();
}

/// F3: catches missing metadata replaced with guesses and help following the active file.
#[gpui::test]
fn selected_other_document_owns_help_and_non_command_state(cx: &mut TestAppContext) {
    let mut harness = open(cx, b"test First\n  wait 1 s\n");
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).target),
        CommandTarget::NoSelection
    );
    let path = harness.path.with_file_name("second.hbt");
    std::fs::write(&path, given::TEXT_FORM_VENDOR).unwrap();
    let documents = harness.services.documents.clone();
    documents
        .update(&mut harness.cx, |documents, cx| documents.open(&path, cx))
        .unwrap();
    harness.draw();
    let snapshot = harness.cx.update(|_, cx| {
        documents
            .read(cx)
            .ids()
            .into_iter()
            .filter_map(|id| documents.read(cx).snapshot(id))
            .find(|snapshot| snapshot.id != harness.id)
            .unwrap()
    });
    let navigator = harness.services.navigator.clone();
    let tag = navigator.update(&mut harness.cx, |navigator, _| navigator.new_tag());
    let line = snapshot.text.lines()[3].id;
    let focus_before = harness.cx.update(|window, cx| window.focused(cx));
    navigator.update(&mut harness.cx, |navigator, cx| {
        navigator.select(
            hbs_workspace::SelectionSnapshot {
                document: snapshot.id,
                line,
                range: None,
                revision: snapshot.revision,
                by: tag,
            },
            cx,
        )
    });
    harness.draw();
    let checked = given::projected_analysis(
        &snapshot,
        hbs_plan::Projection {
            file: 0,
            setup: vec![],
            tests: vec![],
            teardown: vec![],
        },
    );
    let mut reply = (*given::form_reply(
        given::form_request(9),
        checked.key,
        line,
        given::form_vendor_action(),
    ))
    .clone();
    let help = Arc::new(hbs_workspace::FormHelp {
        title: Some(Arc::from("Declared title")),
        description: None,
        parameters: Arc::from([hbs_catalog::Param {
            name: hbs_schema::fixtures::name("count"),
            value_type: hbs_schema::ValueType::Int,
            limit: None,
            required: false,
            default: Some(hbs_schema::Value::Int(3)),
            primary: false,
            range: Some((hbs_schema::Value::Int(1), hbs_schema::Value::Int(9))),
            filter: None,
            help: Some("Declared parameter help".to_owned()),
        }]),
        effects: Some(hbs_catalog::Effects::Declared(vec![
            hbs_schema::EffectClass::Observe,
        ])),
        outputs: Arc::from([]),
    });
    reply.help = Some(help.clone());
    publish_reply(&mut harness, checked.clone(), Arc::new(reply));
    let frame = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.help, Some(help));
    assert_eq!(
        frame.target,
        CommandTarget::Command {
            document: snapshot.id,
            line,
            resolved: true
        }
    );
    assert!(frame.vendor_specific);
    assert!(
        frame
            .rows
            .iter()
            .any(|row| row.label == "제목 · Declared title")
    );
    assert!(
        frame
            .rows
            .iter()
            .any(|row| row.label == "설명 · 제공 안 됨")
    );
    assert!(
        frame
            .rows
            .iter()
            .any(|r| r.label.as_ref() == "벤더 고유" && r.icon == Some(hbs_ui::icons::Icon::Info))
    );
    assert!(
        harness
            .cx
            .debug_bounds("status:info.svg:벤더 고유")
            .is_some()
    );
    assert_eq!(
        harness.cx.update(|window, cx| window.focused(cx)),
        focus_before
    );
    let mut foreign = (*given::form_reply(
        given::form_request(9),
        checked.key,
        line,
        PlanAnswer::NotACommand,
    ))
    .clone();
    foreign.key.document = harness.id;
    assert!(
        harness
            .update(|view, window, cx| view.set_form(
                Arc::new(foreign),
                now(checked.key),
                window,
                cx
            ))
            .is_ok()
    );
    assert_eq!(harness.frame(|view, cx| view.frame(cx)), frame);
    let reply = given::form_reply(
        given::form_request(10),
        checked.key,
        line,
        PlanAnswer::NotACommand,
    );
    publish_reply(&mut harness, checked, reply);
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).target),
        CommandTarget::NotACommand
    );
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).message.unwrap().to_string()),
        "명령 줄 아님"
    );
    harness.finish();
}

/// Package FU3-UI (owner check 3, the mock's Command panel `.help { padding: 12px 14px }`): the
/// panel's first line stands 14 DIP in from its side and 12 DIP below its top, at UI 14 and 18.
/// Catches the 7 DIP padding of before.
#[gpui::test]
fn the_panel_keeps_the_mocks_padding(cx: &mut TestAppContext) {
    let mut harness = open(cx, b"test First\n  wait 1 s\n");
    publish(&mut harness, PlanAnswer::NotACommand);
    for base in [14, 18] {
        harness.set_fonts(base);
        harness.draw();
        let panel = harness.cx.debug_bounds("command-panel").unwrap();
        let badge = harness
            .cx
            .debug_bounds("status:info.svg:명령 줄 아님")
            .unwrap();
        // The start line and the inset step above (package UXR-VIS, review L2).
        let step = |at_14: f32| gpui::px((at_14 * base as f32 / 14.).round());
        assert!(
            (badge.left() - panel.left() - step(12.)).abs() <= gpui::px(0.5),
            "{badge:?} in {panel:?}"
        );
        assert!(
            (badge.top() - panel.top() - step(12.)).abs() <= gpui::px(0.5),
            "{badge:?} in {panel:?}"
        );
    }
    harness.finish();
}

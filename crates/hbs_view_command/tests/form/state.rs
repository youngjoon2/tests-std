use super::*;
use gpui::TestAppContext;
use hbs_view_command::{CommandTarget, DerivedState};
use hbs_workspace::{LayerReason, LayerState};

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
    for dimension in 0..4 {
        let mut wrong = (*latest).clone();
        match dimension {
            0 => wrong.key.context += 1,
            1 => wrong.key.inputs += 1,
            2 => wrong.key.registry.as_mut().unwrap().0 += 1,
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
        DerivedState::Unavailable(Arc::from("DUT 프로필을 고르지 않음"))
    );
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
    assert_eq!(harness.snapshot(), edited);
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
        description: Some(Arc::from("Declared help")),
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

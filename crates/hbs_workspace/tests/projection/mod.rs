use crate::support::{Recorder, Scratch, Services, example_project, product_place};
use gpui::TestAppContext;
use hbs_workspace::{AnalysisError, AnalysisEvent, DocumentId, LayerReason};
use std::path::Path;
use std::sync::Arc;

fn open(s: &Services, path: &Path, cx: &mut TestAppContext) -> DocumentId {
    s.documents
        .update(cx, |docs, cx| docs.open(path, cx))
        .unwrap_or_else(|e| panic!("open {path:?}: {e:?}"));
    cx.run_until_parked();
    s.documents.read_with(cx, |docs, _| {
        docs.ids()
            .into_iter()
            .find(|id| docs.snapshot(*id).is_some_and(|d| d.path.as_ref() == path))
            .unwrap_or_else(|| panic!("missing opened document {path:?}"))
    })
}

#[gpui::test]
fn published_forms_and_projection_use_the_same_profile_sources_and_whole_key(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("projected-boot");
    let example = example_project(&scratch);
    let s = Services::new(&product_place(&scratch), cx);
    s.project
        .update(cx, |p, cx| p.open_folder(&example, cx))
        .unwrap();
    let id = open(&s, &example.join("tests/boot.hbt"), cx);
    let doc = s.documents.read_with(cx, |d, _| d.snapshot(id)).unwrap();
    let line = doc.text.lines()[21].id;
    let events = Recorder::<AnalysisEvent>::new(&s.analysis, cx);
    let profile = example.join("duts/ecu_a.dut.toml");
    s.context.update(cx, |c, cx| {
        c.set(Some(Arc::from(profile.as_path())), None, None, cx)
    });
    let pending = s
        .analysis
        .update(cx, |a, cx| a.form(id, doc.revision, line, cx));
    assert_eq!(pending, Err(AnalysisError::AnalysisPending));
    cx.run_until_parked();
    let current = s.analysis.read_with(cx, |a, _| a.snapshot(id)).unwrap();
    let projection = hbs_plan::project(current.plan.as_ref().unwrap(), 0).unwrap();
    assert_eq!(current.projection.as_deref(), Some(&projection));
    assert!(current.projection_error.is_none());
    let request = s
        .analysis
        .update(cx, |a, cx| a.form(id, doc.revision, line, cx))
        .unwrap();
    cx.run_until_parked();
    let answers = events
        .take()
        .into_iter()
        .filter_map(|e| {
            if let AnalysisEvent::Form(f) = e {
                Some(f)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(answers.len(), 1);
    let answer = &answers[0];
    assert_eq!(
        (answer.request, answer.key, answer.line),
        (request, current.key, line)
    );
    assert_eq!(
        answer.value,
        Ok(hbs_workspace::fixtures::projection::form_boot_reset())
    );
    assert_eq!(
        answer.help.as_ref().unwrap().parameters[0].name.as_str(),
        "mode"
    );

    let absent =
        hbs_text::TextDocument::parse("line\n".repeat(doc.text.lines().len() + 4).as_bytes())
            .unwrap();
    let unknown = absent.lines().last().unwrap().id;
    let second = s
        .analysis
        .update(cx, |a, cx| a.form(id, doc.revision, unknown, cx))
        .unwrap();
    assert_ne!(request, second);
    cx.run_until_parked();
    assert!(events.take().iter().any(|e|matches!(e, AnalysisEvent::Form(f) if f.request==second && f.value==Err(hbs_plan::FormError::LineUnknown {line:unknown}))));
    let stale = s
        .analysis
        .update(cx, |a, cx| a.form(id, doc.revision, line, cx))
        .unwrap();
    let missing = example.join("duts/missing.dut.toml");
    s.context.update(cx, |c, cx| {
        c.set(Some(Arc::from(missing.as_path())), None, None, cx)
    });
    cx.run_until_parked();
    assert!(
        !events
            .take()
            .iter()
            .any(|e| matches!(e,AnalysisEvent::Form(f) if f.request==stale))
    );
    let failed = s.analysis.read_with(cx, |a, _| a.snapshot(id)).unwrap();
    assert!(failed.projection.is_some() && failed.plan.is_none());
    assert!(
        matches!(&failed.layers[2],hbs_workspace::LayerState::Unavailable(LayerReason::DutProfileNotLoaded(hbs_workspace::ProfileProblem::Chain(hbs_workspace::ChainError::Input(hbs_workspace::InputError::Read{path,detail})))) if path==&missing && !detail.is_empty())
    );
    let request = s
        .analysis
        .update(cx, |a, cx| a.form(id, doc.revision, line, cx))
        .unwrap();
    cx.run_until_parked();
    let received = events.take();
    assert!(
        received
            .iter()
            .any(|e| matches!(e,AnalysisEvent::Form(a) if a.request==request && a.key==failed.key))
    );
    assert_eq!(
        s.documents
            .read_with(cx, |d, _| d.snapshot(id))
            .unwrap()
            .revision,
        doc.revision
    );
    scratch.finish();
}

#[gpui::test]
fn projection_without_a_chosen_profile_keeps_the_missing_bench_layer(cx: &mut TestAppContext) {
    let scratch = Scratch::new("projected-no-profile");
    let s = Services::new(&product_place(&scratch), cx);
    let path = scratch.write(&["time.hbt"], b"test Time\n  wait 2 ms\n");
    let id = open(&s, &path, cx);
    let a = s.analysis.read_with(cx, |a, _| a.snapshot(id)).unwrap();
    assert!(a.plan.is_none());
    let projection = a.projection.as_ref().unwrap();
    assert_eq!(projection.tests[0].title, "Time");
    assert!(matches!(
        projection.tests[0].body[0].kind,
        hbs_plan::ProjectedKind::Wait {
            length: hbs_plan::Length::Known(hbs_schema::Nanos(2_000_000))
        }
    ));
    assert_eq!(
        a.layers[2],
        hbs_workspace::LayerState::Unavailable(LayerReason::NoDutProfile)
    );
    scratch.finish();
}

fn form_at(
    s: &Services,
    id: DocumentId,
    line: usize,
    cx: &mut TestAppContext,
) -> Arc<hbs_workspace::FormAnswer> {
    let doc = s.documents.read_with(cx, |d, _| {
        d.snapshot(id)
            .unwrap_or_else(|| panic!("missing document {id:?}"))
    });
    let selected = doc.text.lines()[line - 1].id;
    let log = Recorder::<AnalysisEvent>::new(&s.analysis, cx);
    let request = s
        .analysis
        .update(cx, |a, cx| a.form(id, doc.revision, selected, cx))
        .unwrap_or_else(|e| panic!("form refused: {e:?}"));
    cx.run_until_parked();
    log.take()
        .into_iter()
        .find_map(|e| match e {
            AnalysisEvent::Form(answer) if answer.request == request => Some(answer),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing accepted form answer"))
}

#[gpui::test]
fn the_published_service_matches_all_nine_hand_forms_and_both_plans(cx: &mut TestAppContext) {
    use hbs_workspace::fixtures::projection as reference;
    let scratch = Scratch::new("projection-hand-cases");
    let example = example_project(&scratch);
    let s = Services::new(&product_place(&scratch), cx);
    s.project
        .update(cx, |p, cx| p.open_folder(&example, cx))
        .unwrap();
    let profile = example.join("duts/ecu_a.dut.toml");
    let suite = open(&s, &example.join("tests/suite.hbt"), cx);
    assert_eq!(
        form_at(&s, suite, 7, cx).value,
        Ok(reference::form_suite_set_without_profile())
    );
    s.context.update(cx, |c, cx| {
        c.set(Some(Arc::from(profile.as_path())), None, None, cx)
    });
    cx.run_until_parked();
    for (name, line, expected) in [
        ("suite.hbt", 7, reference::form_suite_set()),
        ("s2_flash.hbt", 14, reference::form_flash_load()),
        ("boot.hbt", 22, reference::form_boot_reset()),
        ("s3_cycle.hbt", 24, reference::form_cycle_call()),
        ("s3_cycle.hbt", 20, reference::form_cycle_start()),
    ] {
        let id = open(&s, &example.join("tests").join(name), cx);
        let result = form_at(&s, id, line, cx);
        assert_eq!(result.value, Ok(expected), "{name} {line}");
        assert!(result.help.is_some(), "{name} {line}");
    }
    for (name, expected) in [
        ("suite.hbt", reference::projection_suite()),
        ("s3_cycle.hbt", reference::projection_s3_cycle()),
    ] {
        let id = open(&s, &example.join("tests").join(name), cx);
        let published = s.analysis.read_with(cx, |a, _| a.snapshot(id).unwrap());
        assert_eq!(published.projection.as_deref(), Some(&expected), "{name}");
    }
    let checks = [
        (
            "unknown.hbt",
            include_bytes!("../../../../fixtures/s2/checks/arg_unknown_fail.hbt").as_slice(),
            reference::form_unknown_argument(),
        ),
        (
            "verb.hbt",
            include_bytes!("../../../../fixtures/s2/checks/unresolved_fail.hbt").as_slice(),
            reference::form_unresolved_verb(),
        ),
    ];
    for (name, bytes, expected) in checks {
        let path = scratch.write(&[name], bytes);
        let id = open(&s, &path, cx);
        assert_eq!(form_at(&s, id, 5, cx).value, Ok(expected));
    }
    let role = scratch.write(
        &["check_roles.dut.toml"],
        include_bytes!("../../../../fixtures/s2/checks/duts/check_roles.dut.toml"),
    );
    let file = scratch.write(
        &["unbound.hbt"],
        include_bytes!("../../../../fixtures/s2/checks/limit_unbound_fail.hbt"),
    );
    s.context.update(cx, |c, cx| {
        c.set(Some(Arc::from(role.as_path())), None, None, cx)
    });
    let id = open(&s, &file, cx);
    assert_eq!(
        form_at(&s, id, 5, cx).value,
        Ok(reference::form_unbound_set())
    );
    assert_eq!(
        form_at(&s, id, 1, cx).value,
        Ok(hbs_plan::FormAnswer::NotACommand)
    );
    let before = s.documents.read_with(cx, |d, _| d.snapshot(id).unwrap());
    let log = Recorder::<AnalysisEvent>::new(&s.analysis, cx);
    let pending = s
        .analysis
        .update(cx, |a, cx| {
            a.form(id, before.revision, before.text.lines()[4].id, cx)
        })
        .unwrap();
    s.documents.update(cx, |d, cx| d.close(id, cx)).unwrap();
    cx.run_until_parked();
    assert!(
        !log.take()
            .iter()
            .any(|e| matches!(e,AnalysisEvent::Form(f) if f.request==pending))
    );
    assert_eq!(
        s.analysis.update(cx, |a, cx| a.form(
            id,
            before.revision,
            before.text.lines()[4].id,
            cx
        )),
        Err(AnalysisError::UnknownDocument)
    );
    scratch.finish();
}

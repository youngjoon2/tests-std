mod flow;
mod fu3;
mod fx_gen_w2;
mod fx_prj;
mod fx_ui1b;
mod fx_ui3;
// Package UXR-FIN2: the rows' context menu.
mod uxr_fin2;

use crate::support::Harness;
use gpui::{Focusable, TestAppContext};
use hbs_schema::Severity;
use hbs_text::{ByteRange, Patch};
use hbs_view_problems::{
    LayerRecord, ProblemsFrame, ProblemsScope, ProblemsServices, ProblemsView, create_problems,
};
use hbs_workspace::{
    CheckLayer, DocumentAnalysis, EditMerge, Freshness, LayerReason, NavTarget, NavigatorEvent,
    Now, Target,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

fn open(cx: &mut TestAppContext) -> Harness<ProblemsView> {
    Harness::open(
        cx,
        &["tests/boot.hbt", "tests/suite.hbt"],
        |_, s, a, w, c| {
            create_problems(
                ProblemsServices::new(s.documents, s.navigator, s.analysis),
                a,
                0,
                w,
                c,
            )
        },
    )
}
fn frame(h: &mut Harness<ProblemsView>) -> ProblemsFrame {
    h.update(|v, _, cx| v.frame(cx))
}

// Empty and occupied status cells align the layer names in either scope.
fn assert_layer_alignment(h: &mut Harness<ProblemsView>, rows: &[hbs_ui::tree::TreeRowFrame]) {
    let mut left = |with_icon| {
        let Some(row) = rows
            .iter()
            .find(|row| row.depth == 1 && row.detail.is_none() && row.icon.is_some() == with_icon)
        else {
            panic!("missing layer with status icon = {with_icon}");
        };
        let selector = Box::leak(format!("tree-label-{}", row.index).into_boxed_str());
        let Some(bounds) = h.cx.debug_bounds(selector) else {
            panic!("missing layer label {}", row.index);
        };
        bounds.left()
    };
    assert_eq!(left(false), left(true));
}

#[gpui::test]
fn real_project_groups_open_files_and_preserves_location_on_enter(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let text = hbs_workspace::fixtures::ANALYSIS_TEXT;
    let docs = h.services.documents.clone();
    h.cx.update(|_, cx| {
        for id in &h.ids {
            let snapshot = docs
                .read(cx)
                .snapshot(*id)
                .unwrap_or_else(|| panic!("open document"));
            docs.update(cx, |d, cx| {
                d.edit(
                    *id,
                    snapshot.revision,
                    &[Patch {
                        range: ByteRange {
                            start: 0,
                            end: snapshot.text.as_bytes().len(),
                        },
                        text: text.to_owned(),
                    }],
                    EditMerge::NewStep,
                    cx,
                )
            })
            .unwrap_or_else(|e| panic!("edit: {e:?}"));
        }
    });
    h.draw();
    let initial = frame(&mut h);
    assert_eq!(initial.scope, ProblemsScope::OpenDocuments);
    assert!(initial.painted.iter().any(|r| r.label.as_deref()
        == Some("DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)")
        && r.icon == Some(hbs_ui::icons::Icon::Warning)));
    assert!(initial.files.as_ref().is_some_and(|files| {
        files.iter().flat_map(|f| f.rows.iter()).any(|finding| {
            finding.kind.as_ref() == "window-not-attached"
                && initial.painted.iter().any(|r| {
                    r.detail.as_deref()
                        == Some(format!("{}:{}", finding.line, finding.column).as_str())
                        && r.label.as_deref() == Some(finding.message.as_ref())
                        && r.icon == Some(hbs_ui::icons::Icon::Warning)
                })
        })
    }));
    let files = initial.files.unwrap_or_else(|| panic!("no file groups"));
    assert_eq!(files.len(), 2);
    for file in files.iter() {
        let warning = file
            .rows
            .iter()
            .find(|r| r.kind.as_ref() == "window-not-attached")
            .unwrap_or_else(|| panic!("{:?}", file.rows));
        assert_eq!(
            (warning.severity, warning.layer, warning.line),
            (Severity::Warning, CheckLayer::Text, 5)
        );
        assert!(warning.column > 0 && !warning.message.contains('\n'));
        assert!(
            file.rows
                .windows(2)
                .all(|pair| pair[0].range.start <= pair[1].range.start)
        );
        assert!(matches!(
            file.layers[CheckLayer::Bench.index()],
            LayerRecord::Unavailable {
                reason: LayerReason::NoDutProfile,
                freshness: Freshness::Current
            }
        ));
    }
    let first = &files[0];
    let row = &first.rows[0];
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    let nav = h.services.navigator.clone();
    let keep = h.cx.update(|_, cx| {
        cx.subscribe(&nav, move |_, event: &NavigatorEvent, _| {
            if let NavigatorEvent::Requested(r) = event {
                sink.borrow_mut().push(r.clone());
            }
        })
    });
    h.update(|view, window, cx| view.focus_handle(cx).focus(window, cx));
    // The first finding stands under its own layer's summary (review L8): after the header,
    // each earlier layer's summary and findings, then its layer's summary.
    let layer = row.layer.index();
    let before: usize = (0..layer)
        .map(|l| 1 + first.rows.iter().filter(|r| r.layer.index() == l).count())
        .sum();
    let downs = vec!["down"; 1 + before + 1].join(" ");
    h.cx.simulate_keystrokes(&format!("home {downs} enter"));
    h.draw();
    assert_eq!(events.borrow().len(), 1);
    assert_eq!(events.borrow()[0].path, first.path);
    assert_eq!(
        events.borrow()[0].target,
        NavTarget::Range {
            range: row.range,
            revision: Some(row.revision)
        }
    );
    // A fresh preparation of the same document cannot silently unselect its finding.
    h.update(|view, w, cx| {
        let analysis = view.services().analysis();
        let a = analysis.read(cx).snapshot(first.document);
        let now = analysis.read(cx).now(first.document);
        view.set_analysis(first.document, a, now, w, cx)
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    h.draw();
    assert!(frame(&mut h).painted.iter().any(|r| r.selected));
    h.cx.simulate_keystrokes("enter");
    h.draw();
    assert_eq!(events.borrow().len(), 2);
    assert_eq!(events.borrow()[0].target, events.borrow()[1].target);
    drop(keep);
}

#[gpui::test]
fn a_context_change_marks_the_previous_publication_and_a_new_key_restores_counts(
    cx: &mut TestAppContext,
) {
    let mut h = open(cx);
    let id = h.ids[0];
    let (old, profile) = h.update(|v, _, cx| {
        let snapshot = v
            .services()
            .documents()
            .read(cx)
            .snapshot(id)
            .unwrap_or_else(|| panic!("document"));
        let folder = snapshot
            .path
            .parent()
            .and_then(|p| p.parent())
            .unwrap_or_else(|| panic!("project"));
        let profile = Arc::from(folder.join("duts/ecu_a.dut.toml").as_path());
        let a = v
            .services()
            .analysis()
            .read(cx)
            .snapshot(id)
            .unwrap_or_else(|| panic!("analysis"));
        (a, profile)
    });
    let context = h.services.context.clone();
    h.cx.update(|_, cx| {
        context.update(cx, |c, cx| {
            c.set(Some(profile), None, Some(Target::Simulation), cx)
        })
    });
    assert_eq!(
        frame(&mut h).message.as_ref().map(|s| s.as_ref()),
        Some("낡음")
    );
    h.draw();
    let (new, now) = h.update(|v, _, cx| {
        let a = v.services().analysis();
        let a = a.read(cx);
        (
            a.snapshot(id).unwrap_or_else(|| panic!("new analysis")),
            a.now(id).unwrap_or_else(|| panic!("current key")),
        )
    });
    assert_ne!(old.key.context, new.key.context);
    h.update(|v, w, c| v.set_analysis(id, Some(old.clone()), Some(now), w, c))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let pending = frame(&mut h);
    // The rows shown stay while the new list is made (FR-UXA-49: before FX-UI1b the files
    // and the painted rows were emptied, so the panel blinked blank on every analysis).
    assert!(pending.files.is_some() && !pending.painted.is_empty());
    assert_eq!(pending.message_icon, Some(hbs_ui::icons::Icon::Refresh));
    h.draw();
    let stale = frame(&mut h);
    assert!(stale.painted.iter().any(|r| r.label.as_deref()
        == Some("DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음) · 낡음")
        && r.icon == Some(hbs_ui::icons::Icon::Refresh)));
    assert!(stale.painted.iter().any(|r| {
        r.label
            .as_deref()
            .is_some_and(|l| l.starts_with("텍스트 · ") && !l.contains("낡음"))
    }));
    // Hold the completed old bench layer to inspect its age against the actual new context.
    let mut before = (*new).clone();
    before.key.context = old.key.context;
    let last =
        before.findings.first().cloned().unwrap_or_else(|| {
            hbs_workspace::fixtures::analysis_example().done.findings[0].clone()
        });
    let mut stale = last;
    stale.layer = CheckLayer::Bench;
    before.findings = vec![stale].into();
    before.layers[CheckLayer::Bench.index()] = hbs_workspace::LayerState::Done;
    assert!(
        h.update(|v, w, c| v.set_analysis(id, Some(Arc::new(before)), Some(now), w, c))
            .is_ok()
    );
    h.draw();
    let files = frame(&mut h).files.unwrap_or_default();
    let f = files
        .iter()
        .find(|f| f.document == id)
        .unwrap_or_else(|| panic!("file"));
    assert!(matches!(
        &f.layers[2],
        LayerRecord::Counts {
            freshness: Freshness::Stale,
            ..
        }
    ));
    assert_eq!(f.rows[0].freshness, Freshness::Stale);
    assert!(
        h.update(|v, w, c| v.set_analysis(id, Some(new), Some(now), w, c))
            .is_ok()
    );
    h.draw();
    let files = frame(&mut h).files.unwrap_or_default();
    assert!(matches!(
        &files
            .iter()
            .find(|f| f.document == id)
            .unwrap_or_else(|| panic!("file"))
            .layers[2],
        LayerRecord::Counts {
            freshness: Freshness::Current,
            ..
        }
    ));
}
#[gpui::test]
fn ten_thousand_findings_preserve_every_result_and_construct_only_visible_rows(
    cx: &mut TestAppContext,
) {
    let mut h = open(cx);
    let id = h.ids[0];
    let mut a: DocumentAnalysis = h.update(|v, _, cx| {
        (*v.services()
            .analysis()
            .read(cx)
            .snapshot(id)
            .unwrap_or_else(|| panic!("analysis")))
        .clone()
    });
    let mut finding = hbs_workspace::fixtures::analysis_example().done.findings[0].clone();
    finding.diagnostic.range = ByteRange { start: 0, end: 0 };
    a.findings = vec![finding; 10_000].into();
    let now = Now {
        revision: a.key.revision,
        registry: a.key.registry,
        inputs: a.key.inputs,
        context: a.key.context,
    };
    assert!(
        h.update(|v, w, c| v.set_analysis(id, Some(Arc::new(a)), Some(now), w, c))
            .is_ok()
    );
    h.draw();
    let f = frame(&mut h);
    let files = f.files.unwrap_or_default();
    let file = files
        .iter()
        .find(|f| f.document == id)
        .unwrap_or_else(|| panic!("file"));
    assert_eq!(file.rows.len(), 10_000);
    assert!(
        matches!(&file.layers[0],LayerRecord::Counts{by_severity,..} if by_severity.contains(&(Severity::Warning,10_000)))
    );
    let count = f.rows_built.unwrap_or_default();
    assert!((1..100).contains(&count), "rows built: {count}");
    assert!(
        h.update(|v, w, c| v.set_analysis(id, None, None, w, c))
            .is_ok()
    );
    h.draw();
    let files = frame(&mut h).files.unwrap_or_default();
    let file = files
        .iter()
        .find(|f| f.document == id)
        .unwrap_or_else(|| panic!("file"));
    assert!(
        file.layers
            .iter()
            .all(|layer| *layer == LayerRecord::Searching)
    );
}

#[gpui::test]
fn scope_choices_and_check_project_stay_separate_at_ui14(cx: &mut TestAppContext) {
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let mut h = Harness::open(cx, &["tests/boot.hbt"], |_, s, a, w, c| {
            a.update(c, |look, cx| {
                let font = hbs_ui::metrics::FontSize::new(14).unwrap();
                look.set_fonts(font, font, cx);
                look.set_language(lang, cx);
            });
            create_problems(
                ProblemsServices::new(s.documents, s.navigator, s.analysis),
                a,
                0,
                w,
                c,
            )
        });
        h.draw();
        let mut end = gpui::px(0.);
        for id in [
            "problems-open-documents-label",
            "problems-project-label",
            "problems-check-project-label",
        ] {
            let b = h.cx.debug_bounds(id).unwrap();
            assert!(b.left() >= end && b.size.width > gpui::px(0.));
            end = b.right();
        }
    }
}

//! The workspace state and the navigator, whose bodies row a wrote (`hbs_workspace.md` 27.5
//! and 27.6): what `set`, `new_tag`, `select` and `go_to` change and emit.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_text::ByteRange;
use hbs_workspace::fixtures::snapshot_lf;
use hbs_workspace::{
    ContextEvent, ContextSnapshot, NavRequest, NavTarget, Navigator, NavigatorEvent, Restored,
    SelectionSnapshot, Target, TestKey, ViewTag, WorkspaceContext,
};

use super::{copied, hashed, shared_between_threads, value};
use crate::support::Recorder;

#[test]
fn the_context_and_navigator_types_are_comparable_values() {
    value::<Target>();
    value::<ContextSnapshot>();
    value::<ContextEvent>();
    value::<ViewTag>();
    value::<SelectionSnapshot>();
    value::<NavTarget>();
    value::<NavRequest>();
    value::<NavigatorEvent>();
    copied::<Target>();
    copied::<ViewTag>();
    hashed::<ViewTag>();
    shared_between_threads::<ContextSnapshot>();
    shared_between_threads::<SelectionSnapshot>();
}

/// Nothing chosen at first; every `set` replaces all three, raises the generation by one,
/// also with the values already held, and emits the new snapshot once.
#[gpui::test]
fn every_set_raises_the_generation_and_reports_the_new_snapshot(cx: &mut TestAppContext) {
    let context = cx.new(WorkspaceContext::new);
    let events = Recorder::<ContextEvent>::new(&context, cx);
    let start = context.read_with(cx, |context, _| context.snapshot());
    assert_eq!(
        *start,
        ContextSnapshot {
            generation: 0,
            dut: None,
            bench: None,
            target: None,
            restored: Restored::default(),
        }
    );
    assert!(Arc::ptr_eq(
        &start,
        &context.read_with(cx, |context, _| context.snapshot())
    ));

    let dut: Arc<Path> = Arc::from(Path::new(r"C:\hbs-fixture\보드 A.dut.toml"));
    let bench: Arc<Path> = Arc::from(Path::new(r"C:\hbs-fixture\desk.bench.toml"));
    for generation in 1..=2 {
        context.update(cx, |context, cx| {
            context.set(
                Some(Arc::clone(&dut)),
                Some(Arc::clone(&bench)),
                Some(Target::Simulation),
                cx,
            )
        });
        let now = context.read_with(cx, |context, _| context.snapshot());
        assert_eq!(
            *now,
            ContextSnapshot {
                generation,
                dut: Some(Arc::clone(&dut)),
                bench: Some(Arc::clone(&bench)),
                target: Some(Target::Simulation),
                restored: Restored::default(),
            }
        );
        match events.take().as_slice() {
            [ContextEvent::Changed(sent)] => assert!(Arc::ptr_eq(sent, &now)),
            other => panic!("set {generation}: {other:?}"),
        }
    }
    context.update(cx, |context, cx| context.set(None, None, None, cx));
    let cleared = context.read_with(cx, |context, _| context.snapshot());
    assert_eq!(
        *cleared,
        ContextSnapshot {
            generation: 3,
            dut: None,
            bench: None,
            target: None,
            restored: Restored::default(),
        }
    );
    assert_eq!(events.take().len(), 1);
}

/// Tags are never handed out twice by one navigator.
#[gpui::test]
fn every_new_tag_differs_from_the_ones_before(cx: &mut TestAppContext) {
    let navigator = cx.new(Navigator::new);
    let tags: Vec<ViewTag> = (0..100)
        .map(|_| navigator.update(cx, |navigator, _| navigator.new_tag()))
        .collect();
    let distinct: HashSet<ViewTag> = tags.iter().copied().collect();
    assert_eq!(distinct.len(), tags.len());
}

/// No selection at first; `select` makes it the selection and reports it, also when it equals
/// the one held; `go_to` reports the request and leaves the selection alone.
#[gpui::test]
fn select_and_go_to_report_what_they_were_given(cx: &mut TestAppContext) {
    let navigator = cx.new(Navigator::new);
    let events = Recorder::<NavigatorEvent>::new(&navigator, cx);
    assert_eq!(
        navigator.read_with(cx, |navigator, _| navigator.selection()),
        None
    );
    let document = snapshot_lf("uses supply main\n\ntest 전원\n  main.on\n");
    let by = navigator.update(cx, |navigator, _| navigator.new_tag());
    let selection = SelectionSnapshot {
        document: document.id,
        line: document.text.lines()[2].id,
        range: Some(ByteRange { start: 18, end: 23 }),
        revision: document.revision,
        by,
    };

    for _ in 0..2 {
        navigator.update(cx, |navigator, cx| navigator.select(selection.clone(), cx));
        let held = navigator
            .read_with(cx, |navigator, _| navigator.selection())
            .unwrap();
        assert_eq!(*held, selection);
        match events.take().as_slice() {
            [NavigatorEvent::SelectionChanged(sent)] => assert!(Arc::ptr_eq(sent, &held)),
            other => panic!("{other:?}"),
        }
    }

    let requests = [
        NavTarget::Start,
        NavTarget::Line(document.text.lines()[3].id),
        NavTarget::Range {
            range: ByteRange { start: 0, end: 4 },
            revision: Some(document.revision),
        },
        NavTarget::Test(TestKey::Title(Arc::from("전원"))),
    ];
    for target in requests {
        let request = NavRequest {
            path: Arc::clone(&document.path),
            target,
        };
        navigator.update(cx, |navigator, cx| navigator.go_to(request.clone(), cx));
        assert_eq!(events.take(), [NavigatorEvent::Requested(request)]);
    }
    assert_eq!(
        navigator
            .read_with(cx, |navigator, _| navigator.selection())
            .as_deref(),
        Some(&selection)
    );
}

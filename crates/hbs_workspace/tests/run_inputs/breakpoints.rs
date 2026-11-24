use super::*;
use hbs_workspace::{
    Breakpoint, BreakpointError, BreakpointTarget, DebugSelection, NotSettable,
    resolve_source_breakpoints,
};

#[gpui::test]
fn the_drawn_revision_resolves_heads_and_selection_to_distinct_executable_steps(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("debug-selected-lines");
    let project = example_project(&scratch);
    let services = Services::new(&product_place(&scratch), cx);
    let file=scratch.write(&["example","tests","debug.hbt"],b"test First\n  setup\n    wait 1 ms\n  step Go\n    wait 2 ms\n  teardown\n    wait 3 ms\ntest Second\n  wait 4 ms\n");
    services
        .project
        .update(cx, |p, cx| p.open_folder(&project, cx))
        .unwrap();
    services.context.update(cx, |c, cx| {
        c.set(
            Some(Arc::from(project.join("duts/ecu_a.dut.toml"))),
            None,
            None,
            cx,
        )
    });
    let id = open(&services, &file, cx);
    let State::Ready(saved) = state(&services, id, cx) else {
        panic!("missing saved inputs")
    };
    let doc = services
        .documents
        .read_with(cx, |d, _| d.snapshot(id).unwrap());
    let analysis = services
        .analysis
        .read_with(cx, |a, _| a.snapshot(id).unwrap());
    for row in [1, 2, 3, 6, 8] {
        services
            .documents
            .update(cx, |d, cx| d.toggle_breakpoint(id, doc.revision, row, cx))
            .unwrap();
    }
    let entries = services
        .documents
        .read_with(cx, |d, _| d.breakpoints(id).unwrap());
    let resolved = resolve_source_breakpoints(
        &doc,
        &analysis,
        &saved,
        entries.clone(),
        DebugSelection {
            tests: vec!["First".into()],
            tags: vec![],
        },
    )
    .unwrap();
    assert_eq!(
        resolved
            .steps
            .iter()
            .map(|step| step.line)
            .collect::<Vec<_>>(),
        [3, 5]
    );
    assert_eq!(
        resolved
            .rows
            .iter()
            .map(|r| r.target.clone())
            .collect::<Vec<_>>(),
        [
            BreakpointTarget::Moved { row: 2 },
            BreakpointTarget::Here,
            BreakpointTarget::Moved { row: 4 },
            BreakpointTarget::Cleanup,
            BreakpointTarget::Unavailable(NotSettable::NotSelected)
        ]
    );
    let other = resolve_source_breakpoints(
        &doc,
        &analysis,
        &saved,
        entries.clone(),
        DebugSelection {
            tests: vec!["Second".into()],
            tags: vec![],
        },
    )
    .unwrap();
    assert_eq!(other.steps.iter().map(|s| s.line).collect::<Vec<_>>(), [9]);
    append(&services, id, "# newer\n", cx);
    let newer = services
        .documents
        .read_with(cx, |d, _| d.snapshot(id).unwrap());
    assert_eq!(
        resolve_source_breakpoints(
            &newer,
            &analysis,
            &saved,
            entries,
            DebugSelection::default()
        ),
        Err(BreakpointError::Stale)
    );
    assert_eq!(
        services
            .documents
            .update(cx, |d, cx| d.toggle_breakpoint(id, doc.revision, 0, cx)),
        Err(BreakpointError::Stale)
    );
    scratch.finish();
}

#[gpui::test]
fn reload_moves_one_unique_line_and_keeps_an_ambiguous_breakpoint_lost(cx: &mut TestAppContext) {
    let scratch = Scratch::new("debug-reattach");
    let services = Services::new(&product_place(&scratch), cx);
    let file = scratch.write(
        &["debug.hbt"],
        b"# first\n# once\n# twice\n# twice\n# finish\n",
    );
    let id = open(&services, &file, cx);
    let old = services
        .documents
        .read_with(cx, |d, _| d.snapshot(id).unwrap());
    for row in [0, 1, 2] {
        services
            .documents
            .update(cx, |d, cx| d.toggle_breakpoint(id, old.revision, row, cx))
            .unwrap();
    }
    let original = services
        .documents
        .read_with(cx, |d, _| d.breakpoints(id).unwrap());
    std::fs::write(
        &file,
        b"# first\n# after\n# twice\n# once\n# twice\n# changed end\n",
    )
    .unwrap();
    services
        .documents
        .update(cx, |d, cx| d.reload(id, cx))
        .unwrap();
    cx.run_until_parked();
    let (new, marks) = services.documents.read_with(cx, |d, _| {
        (d.snapshot(id).unwrap(), d.breakpoints(id).unwrap())
    });
    assert_eq!(
        marks.entries(),
        &[
            Breakpoint::Set(new.text.lines()[0].id),
            Breakpoint::Set(new.text.lines()[3].id),
            Breakpoint::Lost(old.text.lines()[2].id)
        ]
    );
    assert_eq!(
        services
            .documents
            .update(cx, |d, cx| d.remove_breakpoint(id, &original, 2, cx)),
        Err(BreakpointError::Stale)
    );
    services
        .documents
        .update(cx, |d, cx| d.remove_breakpoint(id, &marks, 2, cx))
        .unwrap();
    assert_eq!(
        services
            .documents
            .read_with(cx, |d, _| d.breakpoints(id).unwrap().entries().len()),
        2
    );
    assert!(!new.dirty);
    scratch.finish();
}

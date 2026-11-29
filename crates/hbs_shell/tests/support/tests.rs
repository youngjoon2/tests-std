//! Tests of the harness itself, so a shell test that fails points at the shell.

use super::*;
use hbs_shell::{LayoutChanged, Panel, Region};

/// A harness with two registered center panels, and the views the shell built for them.
fn two_center_panels(cx: &mut TestAppContext) -> (ShellHarness, Vec<Entity<TestView>>) {
    let views = Rc::new(RefCell::new(Vec::new()));
    let made = views.clone();
    let harness = ShellHarness::new(cx, None, move |registry, _| {
        for (id, title) in [("first", "첫째"), ("second", "둘째")] {
            let made = made.clone();
            registry
                .add_panel(Panel::new(id, title, Region::Center, move |_, cx| {
                    let view = TestView::new(title, cx);
                    made.borrow_mut().push(view.clone());
                    view
                }))
                .unwrap();
        }
    });
    let views = views.borrow().clone();
    (harness, views)
}

#[gpui::test]
fn the_shell_is_built_with_the_registered_panels_and_takes_its_keys(cx: &mut TestAppContext) {
    let (mut h, views) = two_center_panels(cx);
    assert_eq!(views.len(), 2);
    let frame = h.frame();
    assert!(frame.regions[Region::Center.index()].is_some());
    assert_eq!(
        frame.active_panels[Region::Center.index()].as_deref(),
        Some("first")
    );
    assert!(h.bounds("tab-bar").is_some());
    let first = h.cx.update(|_, cx| views[0].focus_handle(cx));
    h.focus(&first);
    assert!(h.is_focused(&first) && h.contains_focus(&first));
    // A key nobody takes propagates and leaves focus where it was.
    assert!(h.key("f3"));
    assert!(h.is_focused(&first));
    // The region key is the shell's: it is taken and focus leaves the center panel.
    assert!(!h.key("ctrl-alt-right"));
    assert!(!h.contains_focus(&first));
    h.focus(&first);
    h.keys("ctrl-alt-right");
    assert!(!h.contains_focus(&first));
}

#[gpui::test]
fn layout_events_appearance_and_window_size_change_as_asked(cx: &mut TestAppContext) {
    let (mut h, _) = two_center_panels(cx);
    let shell = h.shell.clone();
    let changes = h.record::<Shell, LayoutChanged>(&shell);
    assert!(h.frame().regions[Region::Left.index()].is_some());
    h.update(|shell, window, cx| shell.set_open(Region::Left, false, window, cx));
    h.draw();
    let changes = changes.take();
    assert_eq!(changes.len(), 1);
    assert!(!changes[0].state.regions[Region::Left.index()].open);
    assert_eq!(h.read(|shell, _| shell.state()), changes[0].state);
    assert!(h.frame().regions[Region::Left.index()].is_none());
    h.fonts(24, 15);
    let style = h.style();
    assert_eq!(
        (
            style.metrics.rem_pixels(1.),
            style.metrics.content_font_size()
        ),
        (24., 15.)
    );
    h.mode(ThemeMode::Dark);
    assert_eq!(h.style().theme.name(), "One Dark");
    h.mode(ThemeMode::Light);
    assert_eq!(h.style().theme.name(), "One Light");
    assert!(!h.frame().too_small);
    h.resize(size(px(300.), px(200.)));
    assert!(h.frame().too_small);
}

#[test]
fn a_spec_table_is_read_with_escaped_bars_and_its_delimiter_left_out() {
    let document = "# 문서\n\n### 7.1 키\n\n앞 글.\n\n| 키 | 동작 |\n|---|:-:|\n| Ctrl-W / Ctrl-F4 | `a \\|\\| b` |\n|F1|열기|\n\n뒤 글.\n\n| 다른 | 표 |\n|---|---|\n";
    assert_eq!(
        spec_table(document, "### 7.1 키"),
        Ok(SpecTable {
            header: vec!["키".into(), "동작".into()],
            rows: vec![
                vec!["Ctrl-W / Ctrl-F4".into(), "`a || b`".into()],
                vec!["F1".into(), "열기".into()],
            ],
        })
    );
    assert_eq!(code_spans("`ctrl-w`, `ctrl-f4`"), ["ctrl-w", "ctrl-f4"]);
    assert_eq!(code_spans("없음"), Vec::<&str>::new());
    assert_eq!(code_spans("`닫힘` `열림"), ["닫힘"]);
    assert!(spec_table(document, "### 7.2 키").is_err());
    assert!(spec_table("### 2\n\n글뿐.\n\n### 3\n| a |\n|---|\n", "### 2").is_err());
    assert!(spec_table("### 2\n| a | b |\n| c | d |\n", "### 2").is_err());
    assert!(spec_table("### 2\n| a | b |\n|---|---|\n| c |\n", "### 2").is_err());
}

#[test]
fn the_key_tables_the_evidence_tests_read_have_the_expected_columns() {
    let ux = include_str!("../../../../docs/spec/ux.md");
    let table = spec_table(ux, "### 7.1 키 [요구]").unwrap();
    assert_eq!(table.header, ["키", "동작", "근거"]);
    assert!(table.rows.iter().any(|row| row[0] == "Ctrl-W / Ctrl-F4"));
    let reference = include_str!("../../../../docs/spec/zed-reference.md");
    for heading in ["### 9.9 Windows 기본 키", "### 10.7 Windows 기본 키"] {
        let table = spec_table(reference, heading).unwrap();
        assert_eq!(
            table.header,
            ["묶음(절)", "동작", "키", "문맥", "줄"],
            "{heading}"
        );
        assert!(!table.rows.is_empty(), "{heading}");
    }
}

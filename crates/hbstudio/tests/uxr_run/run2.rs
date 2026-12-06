//! Package UXR-RUN2 through the assembly: the editor tool bar's facts in the status bar's
//! document group (contract change UXR-C2, ADR 0071 decision 7, `ux.md` 1 「문서 묶음」, 4.8;
//! ACC-7.38).
use super::*;
use hbs_view_source::StripKind;

/// A selector that lives as long as the test (`debug_bounds` takes `&'static str`).
fn selector(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// ACC-7.38, the tool bar (package UXR-RUN2): with the boot file open, no DUT profile chosen
/// (one layer did not run) and a breakpoint set before any run, every fact the tool bar showed
/// stands in the status bar's document group, with the same words as the source view's strip:
/// each count as the status bar's count of its severity, each item of the check state and each
/// pack by its words, and the breakpoints' note; none of them in the tool bar, which keeps the
/// path and the scope. Catches a fact dropped on its way to the status bar (a layer's reason,
/// the breakpoints' note), a fact left in the tool bar, and words other than the strip's.
#[gpui::test]
fn the_toolbars_facts_stand_in_the_status_bars_document_group(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-run2-document-group");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    let doc = boot(&mut h, &scratch);
    let documents = h.read(|a, _| a.models().documents().clone());
    let revision = editor::snapshot(&h, doc).revision;
    let toggled = h.cx.update(|cx| {
        documents.update(cx, |documents, cx| {
            documents.toggle_breakpoint(doc, revision, 1, cx)
        })
    });
    assert_eq!(toggled, Ok(()));
    h.settle();
    let mut main = h.main_window();
    main.cx
        .simulate_resize(gpui::size(gpui::px(1400.), gpui::px(860.)));
    main.draw();
    let strip = editor::frame(&h, doc).strip().to_vec();
    let mut main = h.main_window();
    main.draw();
    let group = main
        .cx
        .debug_bounds("shell-status-document-facts")
        .unwrap_or_else(|| panic!("no document group"));
    let status = main.cx.debug_bounds("shell-status-scroll").unwrap();
    let toolbar = main.cx.debug_bounds("shell-editor-toolbar").unwrap();
    let inside = |bounds: gpui::Bounds<gpui::Pixels>, of: gpui::Bounds<gpui::Pixels>| {
        of.contains(&bounds.center())
    };
    let mut checked = 0;
    for (i, item) in strip.iter().enumerate() {
        match item.kind {
            StripKind::Count(severity) => {
                let (kind, always) = match severity {
                    hbs_schema::Severity::Error => ("Error", true),
                    hbs_schema::Severity::Warning => ("Warning", true),
                    hbs_schema::Severity::Unresolved => ("Unresolved", false),
                    hbs_schema::Severity::Hint => ("Hint", false),
                };
                let number = item
                    .text
                    .rsplit_once(' ')
                    .map(|(_, n)| n)
                    .unwrap_or_default();
                if !always && number == "0" {
                    continue;
                }
                let count = main
                    .cx
                    .debug_bounds(selector(format!("shell-status-diagnostic-{kind}")))
                    .unwrap_or_else(|| panic!("the count {} is not in the status bar", item.text));
                assert!(
                    inside(count, status) && !inside(count, toolbar),
                    "{}",
                    item.text
                );
                assert!(
                    main.cx
                        .debug_bounds(selector(format!("source-indicator-count-{i}")))
                        .is_none(),
                    "{}: a count in the tool bar",
                    item.text
                );
            }
            StripKind::Pack => {
                let pack = main
                    .cx
                    .debug_bounds(selector(format!("source-pack-{i}")))
                    .unwrap_or_else(|| panic!("the pack {} is not in the group", item.text));
                assert!(
                    inside(pack, group) && !inside(pack, toolbar),
                    "{}",
                    item.text
                );
            }
            _ => {
                let fact = main
                    .cx
                    .debug_bounds(selector(format!("source-indicator-{i}")))
                    .unwrap_or_else(|| panic!("the fact {} is not in the group", item.text));
                assert!(
                    inside(fact, group) && !inside(fact, toolbar),
                    "{}",
                    item.text
                );
                if item.kind != StripKind::VerifiedPack {
                    let words = main
                        .cx
                        .debug_bounds(selector(hbs_ui::text_selector(&item.text)))
                        .unwrap_or_else(|| panic!("the words {} are not drawn", item.text));
                    assert!(inside(words, group), "{}", item.text);
                }
            }
        }
        checked += 1;
    }
    assert!(
        strip
            .iter()
            .any(|item| matches!(item.kind, StripKind::Unavailable(_))),
        "the boot file without a DUT profile has a layer that did not run: {strip:?}"
    );
    assert!(checked >= 2, "{strip:?}");
    let note = main
        .cx
        .debug_bounds("source-breakpoint-note")
        .unwrap_or_else(|| panic!("the breakpoints' note is not in the group"));
    assert!(inside(note, group) && !inside(note, toolbar), "{note:?}");
    let scope_or_path = main
        .cx
        .debug_bounds("source-toolbar-breadcrumb")
        .unwrap_or_else(|| panic!("the tool bar's path"));
    assert!(inside(scope_or_path, toolbar));
    drop(main);
    drop(h);
    scratch.finish();
}

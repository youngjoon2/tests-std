//! Package UXR-FIN2 (contract tidy UXR-C3 6, a branch with no test): the context menu of the
//! problems panel's rows (`ux.md` 2.1.3 「행의 동작과 문맥 메뉴」).
use super::*;

/// A finding row's menu, asked with Shift+F10, holds `그 줄로 가기`, and choosing it goes to the
/// finding's range as Enter on the row does; a row with no action (the file's head) opens no
/// menu. Catches a menu that never opens, one whose item goes elsewhere than the row, and an
/// empty menu shown on a row with nothing to do.
#[gpui::test]
fn a_finding_rows_menu_goes_to_its_line(cx: &mut TestAppContext) {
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
    let files = frame(&mut h)
        .files
        .unwrap_or_else(|| panic!("no file groups"));
    let first = &files[0];
    let row = &first.rows[0];
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    let nav = h.services.navigator.clone();
    let _keep = h.cx.update(|_, cx| {
        cx.subscribe(&nav, move |_, event: &NavigatorEvent, _| {
            if let NavigatorEvent::Requested(r) = event {
                sink.borrow_mut().push(r.clone());
            }
        })
    });
    h.update(|view, window, cx| view.focus_handle(cx).focus(window, cx));
    // The file's head: no action, no menu.
    h.cx.simulate_keystrokes("home shift-f10");
    h.draw();
    assert!(
        h.cx.debug_bounds("menu-popup").is_none(),
        "no menu on the head"
    );
    // The first finding: after the head, each earlier layer's summary and findings, then its
    // layer's summary (as `real_project_groups_open_files_and_preserves_location_on_enter`).
    let layer = row.layer.index();
    let before: usize = (0..layer)
        .map(|l| 1 + first.rows.iter().filter(|r| r.layer.index() == l).count())
        .sum();
    let downs = vec!["down"; 1 + before + 1].join(" ");
    h.cx.simulate_keystrokes(&format!("home {downs} shift-f10"));
    h.draw();
    assert!(
        h.cx.debug_bounds("menu-popup").is_some(),
        "the finding's menu"
    );
    let entry = Box::leak(hbs_ui::text_selector("그 줄로 가기").into_boxed_str());
    assert!(h.cx.debug_bounds(entry).is_some(), "its item");
    assert!(events.borrow().is_empty(), "nothing before the choice");
    h.cx.simulate_keystrokes("enter");
    h.draw();
    assert!(h.cx.debug_bounds("menu-popup").is_none(), "the menu closed");
    assert_eq!(events.borrow().len(), 1);
    assert_eq!(events.borrow()[0].path, first.path);
    assert_eq!(
        events.borrow()[0].target,
        NavTarget::Range {
            range: row.range,
            revision: Some(row.revision)
        }
    );
}

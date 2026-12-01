//! The working functions and value types of the picker, the table, the tree, the modal and
//! the widened tab strip (row 1b of the contract package).
//!
//! Only what contract 46 delivers working is tested here, and only what stays true when the
//! wave package fills the parts: a frame record is read before the part was ever painted,
//! or for the tab strip, whose drawing works already.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::support::{Harness, WINDOW};
use gpui::{
    Entity, FocusHandle, Focusable, Modifiers, MouseButton, SharedString, TestAppContext, Window,
    div, prelude::*, px,
};
use hbs_ui::{
    UiAppearance,
    fixtures::{
        picker::{match_cases, order_cases},
        rows::{modal_specs_invalid, table_columns_invalid, table_columns_valid},
    },
    modal::{Modal, ModalError, ModalFrame, ModalSpec, overlay_layer},
    picker::{
        MatchRank, Picker, PickerContent, PickerError, PickerFrame, PickerItem, PickerItemFault,
        match_label,
    },
    table::{Table, TableColumns, TableError, TableFrame},
    tabs::{TabBar, TabIndexError, TabItem, TabItemError, TabSelectCause, TabSelected},
    tree::{Tree, TreeError, TreeFrame},
};
use std::{cell::Cell, collections::HashSet, rc::Rc};

/// A root with nothing in it, for parts that a test builds beside it and never paints.
struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn blank(cx: &mut TestAppContext) -> Harness<Blank> {
    Harness::new(cx, &[], |_, _, cx| cx.new(|_| Blank))
}

/// Each text is not empty, contains `index` and differs from the others.
/// The two screen languages, for the kit's errors that have no default language (S7-LANG4).
const LANGUAGES: [hbs_ui::UiLanguage; 2] =
    [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean];

fn assert_messages(texts: &[String], index: &str) {
    for text in texts {
        assert!(!text.is_empty() && text.contains(index), "{text:?}");
    }
    let distinct: HashSet<_> = texts.iter().collect();
    assert_eq!(distinct.len(), texts.len(), "{texts:?}");
}

// --- picker ----------------------------------------------------------------------------

#[test]
fn a_new_picker_item_has_only_an_id_and_a_label() {
    assert_eq!(
        PickerItem::new("cmd.save", "탭: 저장"),
        PickerItem {
            id: "cmd.save".into(),
            label: "탭: 저장".into(),
            detail: None,
            hint: None,
            matches: Vec::new(),
            disabled_reason: None,
        }
    );
}

#[test]
fn a_picker_item_error_names_the_item_and_its_fault() {
    let texts: Vec<String> = [
        PickerItemFault::Multiline,
        PickerItemFault::MissingDisabledReason,
        PickerItemFault::ReversedRange,
        PickerItemFault::OutsideLabel,
        PickerItemFault::CharacterBoundary,
        PickerItemFault::RangeOrder,
    ]
    .into_iter()
    .flat_map(|fault| LANGUAGES.map(|lang| PickerError::Item { index: 7, fault }.text_in(lang)))
    .collect();
    assert_messages(&texts, "7");
}

#[test]
fn match_label_answers_every_case_of_the_matcher_table() {
    for case in match_cases() {
        let answer = match_label(case.query, case.label).map(|found| (found.rank, found.ranges));
        assert_eq!(
            answer, case.expected,
            "{:?} in {:?}",
            case.query, case.label
        );
    }
}

#[test]
fn the_caller_order_of_every_order_case_follows_from_the_matcher() {
    for case in order_cases() {
        let order: Vec<&str> = if case.query.is_empty() {
            case.labels.clone()
        } else {
            let mut matched: Vec<_> = case
                .labels
                .iter()
                .enumerate()
                .filter_map(|(own, label)| {
                    let found = match_label(case.query, label)?;
                    // Where the first range starts, in scalars of the label (decision B3).
                    let start = found
                        .ranges
                        .first()
                        .map_or(0, |range| label[..range.start].chars().count());
                    Some((found.rank, start, label.chars().count(), own, *label))
                })
                .collect();
            matched.sort();
            matched.into_iter().map(|(.., label)| label).collect()
        };
        assert_eq!(order, case.order, "query {:?}", case.query);
    }
}

#[test]
fn match_ranks_order_best_first() {
    assert!(MatchRank::Prefix < MatchRank::WordStart);
    assert!(MatchRank::WordStart < MatchRank::Substring);
    assert!(MatchRank::Substring < MatchRank::Scattered);
}

#[gpui::test]
fn a_new_picker_is_idle_with_focus_in_its_field(cx: &mut TestAppContext) {
    let mut harness = blank(cx);
    let appearance = harness.appearance.clone();
    let picker = harness.cx.update(|window, cx| {
        cx.new(|cx| {
            Picker::new(
                appearance,
                "견본 명령 찾기",
                "일치하는 견본 없음",
                1,
                window,
                cx,
            )
        })
    });
    harness.cx.update(|_, cx| {
        let picker = picker.read(cx);
        let input = picker.input();
        assert_eq!(input.read(cx).value(), "");
        assert_eq!(input.read(cx).composition(), None);
        assert_eq!(picker.active_index(), None);
        assert_eq!(
            picker.frame(),
            PickerFrame {
                content: PickerContent::Searching,
                constructed: 0,
                rows: Vec::new(),
                bounds: None,
                viewport: None,
            }
        );
        assert!(picker.focus_handle(cx) == input.read(cx).focus_handle(cx));
    });
}

// --- table -----------------------------------------------------------------------------

#[test]
fn table_columns_keep_valid_columns_and_refuse_each_fault() {
    let valid = table_columns_valid();
    assert_eq!(
        TableColumns::new(valid.clone()).map(|columns| columns.as_slice().to_vec()),
        Ok(valid)
    );
    for case in table_columns_invalid() {
        assert_eq!(
            TableColumns::new(case.columns),
            Err(case.error),
            "{}",
            case.name
        );
    }
}

#[test]
fn a_table_error_names_its_column_or_row() {
    let columns: Vec<String> = [
        TableError::EmptyTitle { index: 4 },
        TableError::DuplicateColumn { index: 4 },
        TableError::Width { index: 4 },
        TableError::RowOutOfRange { row: 4, count: 3 },
    ]
    .iter()
    .flat_map(|error| LANGUAGES.map(|lang| error.message_in(lang)))
    .collect();
    assert_messages(&columns, "4");
    for lang in LANGUAGES {
        assert!(
            TableError::RowOutOfRange { row: 4, count: 3 }
                .message_in(lang)
                .contains('3')
        );
        assert!(!TableError::NoColumns.message_in(lang).is_empty());
    }
}

#[gpui::test]
fn a_new_table_holds_its_row_count_without_a_selection(cx: &mut TestAppContext) {
    let mut harness = blank(cx);
    let appearance = harness.appearance.clone();
    let columns = TableColumns::new(table_columns_valid()).unwrap();
    let table = harness.cx.update(|_, cx| {
        cx.new(|cx| {
            Table::new(
                columns,
                50_000,
                "행 없음",
                appearance,
                1,
                |row, column, _, _, _| div().child(format!("{row}:{column}")).into_any_element(),
                cx,
            )
        })
    });
    harness.cx.update(|_, cx| {
        let table = table.read(cx);
        assert_eq!(table.row_count(), 50_000);
        assert_eq!(table.selected(), None);
        assert_eq!(table.frame(), TableFrame::default());
    });
}

// --- tree ------------------------------------------------------------------------------

#[test]
fn a_tree_error_names_its_row() {
    let rows: Vec<String> = [
        TreeError::DuplicateId { index: 5 },
        TreeError::DepthJump { index: 5 },
        TreeError::EmptyLabel { index: 5 },
        TreeError::MissingRow { index: 5 },
        TreeError::WrongParent { index: 5 },
    ]
    .iter()
    .flat_map(|error| LANGUAGES.map(|lang| error.message_in(lang)))
    .collect();
    assert_messages(&rows, "5");
    for lang in LANGUAGES {
        assert!(!TreeError::UnknownId.message_in(lang).is_empty());
    }
}

#[gpui::test]
fn a_new_tree_has_no_selection(cx: &mut TestAppContext) {
    let mut harness = blank(cx);
    let appearance = harness.appearance.clone();
    let tree = harness
        .cx
        .update(|_, cx| cx.new(|cx| Tree::new("폴더 없음", appearance, 1, cx)));
    harness.cx.update(|_, cx| {
        let tree = tree.read(cx);
        assert_eq!(tree.selected(), None);
        assert_eq!(tree.frame(), TreeFrame::default());
    });
}

// --- modal -----------------------------------------------------------------------------

fn sample_spec() -> ModalSpec {
    ModalSpec::new(
        "견본 확인".into(),
        "견본 질문입니다.".into(),
        Some("견본 덧붙임입니다.".into()),
        vec!["첫째".into(), "둘째".into(), "취소".into()],
        1,
        2,
    )
    .unwrap()
}

#[test]
fn a_modal_spec_keeps_a_valid_content_and_refuses_each_fault() {
    let spec = sample_spec();
    assert_eq!(spec.title(), "견본 확인");
    assert_eq!(spec.message(), "견본 질문입니다.");
    assert_eq!(spec.detail(), Some("견본 덧붙임입니다."));
    assert_eq!(spec.choices(), ["첫째", "둘째", "취소"]);
    assert_eq!((spec.initial(), spec.cancel()), (1, 2));
    let one = ModalSpec::new(
        "견본".into(),
        "계속할까요?".into(),
        None,
        vec!["확인".into()],
        0,
        0,
    )
    .unwrap();
    assert_eq!((one.detail(), one.choices().len()), (None, 1));
    for case in modal_specs_invalid() {
        let answer = ModalSpec::new(
            case.title,
            case.message,
            case.detail,
            case.choices,
            case.initial,
            case.cancel,
        );
        assert_eq!(answer, Err(case.error), "{}", case.name);
    }
}

#[test]
fn every_modal_error_has_its_own_text() {
    let texts: Vec<String> = [
        ModalError::NoChoices,
        ModalError::TooManyChoices,
        ModalError::EmptyText,
        ModalError::IndexOutOfRange,
    ]
    .iter()
    .flat_map(|error| LANGUAGES.map(|lang| error.detail_in(lang)))
    .collect();
    assert_messages(&texts, "");
}

#[gpui::test]
fn a_new_modal_keeps_its_spec(cx: &mut TestAppContext) {
    let mut harness = blank(cx);
    let appearance = harness.appearance.clone();
    let modal = harness
        .cx
        .update(|window, cx| cx.new(|cx| Modal::new(sample_spec(), appearance, window, cx)));
    harness.cx.update(|_, cx| {
        let modal = modal.read(cx);
        assert_eq!(modal.spec(), &sample_spec());
        assert_eq!(modal.frame(), ModalFrame::default());
    });
}

/// A host with a clickable element under the place where the layer's box goes, and the
/// layer with a focusable child when `shown`. `outside` counts the layer's reports of a
/// press outside its box.
struct OverlayHost {
    appearance: Entity<UiAppearance>,
    shown: bool,
    clicks: Rc<Cell<usize>>,
    outside: Rc<Cell<usize>>,
    focus: FocusHandle,
}

impl Render for OverlayHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let clicks = self.clicks.clone();
        let outside = self.outside.clone();
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("under")
                    .debug_selector(|| "under".into())
                    .absolute()
                    .left_0()
                    .bottom_0()
                    .w(px(200.))
                    .h(px(40.))
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            )
            .when(self.shown, |root| {
                root.child(overlay_layer(
                    style,
                    div()
                        .id("overlay-child")
                        .debug_selector(|| "overlay-child".into())
                        .track_focus(&self.focus)
                        .w(px(120.))
                        .h(px(40.)),
                    move |_, _, _| outside.set(outside.get() + 1),
                ))
            })
    }
}

fn overlay_host(cx: &mut TestAppContext, outer_keys: &[&'static str]) -> Harness<OverlayHost> {
    Harness::new(cx, outer_keys, |appearance, _, cx| {
        cx.new(|cx| OverlayHost {
            appearance,
            shown: false,
            clicks: Rc::new(Cell::new(0)),
            outside: Rc::new(Cell::new(0)),
            focus: cx.focus_handle(),
        })
    })
}

#[gpui::test]
fn the_overlay_layer_occludes_centres_its_child_at_the_top_and_keeps_root_keys(
    cx: &mut TestAppContext,
) {
    let mut harness = overlay_host(cx, &["f5"]);
    let under = harness.bounds("under").unwrap();
    harness.click(under.center(), Modifiers::none());
    assert_eq!(harness.read(|host, _| host.clicks.get()), 1);
    harness.update(|host, _, cx| {
        host.shown = true;
        cx.notify();
    });
    harness.draw();
    harness.click(under.center(), Modifiers::none());
    assert_eq!(
        harness.read(|host, _| host.clicks.get()),
        1,
        "a click on the layer reaches nothing beneath it"
    );
    let layer = harness.bounds("overlay-layer").unwrap();
    let child = harness.bounds("overlay-child").unwrap();
    assert_eq!(layer.size, WINDOW, "the layer covers the host");
    assert!(
        (child.center().x - layer.center().x).abs() < px(0.5),
        "centred: {child:?} in {layer:?}"
    );
    assert!(
        child.top() > layer.top() && child.top() < layer.top() + layer.size.height / 4.,
        "at the top: {child:?} in {layer:?}"
    );
    let focus = harness.read(|host, _| host.focus.clone());
    harness.focus(&focus);
    assert!(!harness.key("f5"), "the host's binding takes the key");
    assert_eq!(harness.outer_actions(), 1);
}

#[gpui::test]
fn the_overlay_layer_reports_each_press_outside_its_box_and_none_inside(cx: &mut TestAppContext) {
    let mut harness = overlay_host(cx, &[]);
    let (clicks, outside) = harness.read(|host, _| (host.clicks.clone(), host.outside.clone()));
    let under = harness.bounds("under").unwrap();
    harness.click(under.center(), Modifiers::none());
    assert_eq!(outside.get(), 0, "no layer, no report");
    harness.update(|host, _, cx| {
        host.shown = true;
        cx.notify();
    });
    harness.draw();
    let child = harness.bounds("overlay-child").unwrap();
    harness.click(child.center(), Modifiers::none());
    assert_eq!(outside.get(), 0, "a press inside the box");
    harness.click(under.center(), Modifiers::none());
    assert_eq!(outside.get(), 1, "a left press outside the box");
    harness
        .cx
        .simulate_mouse_down(under.center(), MouseButton::Right, Modifiers::none());
    harness
        .cx
        .simulate_mouse_up(under.center(), MouseButton::Right, Modifiers::none());
    harness.draw();
    assert_eq!(
        outside.get(),
        2,
        "a press of another button outside the box"
    );
    assert_eq!(
        clicks.get(),
        1,
        "the presses on the layer reached nothing beneath it"
    );
}

// --- tabs ------------------------------------------------------------------------------

fn strip(cx: &mut TestAppContext, count: usize) -> Harness<TabBar> {
    let labels: Vec<SharedString> = (0..count).map(|i| format!("견본 {i}").into()).collect();
    let mut harness = Harness::new(cx, &[], move |appearance, _, cx| {
        cx.new(|cx| TabBar::new(labels, appearance, 1, cx))
    });
    // The first frame measures the strip; the second pages with its width.
    harness.draw();
    harness
}

#[test]
fn a_new_tab_item_is_clean_not_closable_and_without_a_tooltip() {
    assert_eq!(
        TabItem::new("견본.hbt"),
        TabItem {
            label: "견본.hbt".into(),
            tooltip: None,
            dirty: false,
            closable: false,
        }
    );
}

#[test]
fn a_tab_item_error_names_the_item() {
    for lang in LANGUAGES {
        assert!(
            TabItemError::EmptyLabel { index: 6 }
                .message_in(lang)
                .contains('6')
        );
    }
}

#[gpui::test]
fn a_strip_of_labels_holds_plain_items_and_records_the_painted_tabs(cx: &mut TestAppContext) {
    let mut harness = strip(cx, 3);
    let (items, frame, visible) =
        harness.read(|bar, _| (bar.items().to_vec(), bar.frame(), bar.visible_range()));
    assert_eq!(
        items,
        ["견본 0", "견본 1", "견본 2"].map(TabItem::new).to_vec()
    );
    assert_eq!(visible, 0..3);
    let marks: Vec<_> = frame
        .tabs
        .iter()
        .map(|tab| (tab.index, tab.selected, tab.dirty_mark, tab.close_mark))
        .collect();
    assert_eq!(
        marks,
        [
            (0, true, None, None),
            (1, false, None, None),
            (2, false, None, None)
        ]
    );
    assert!(!frame.dirty_before && !frame.dirty_after);
    let bar = harness.bounds("tab-bar").unwrap();
    for pair in frame.tabs.windows(2) {
        assert!(pair[0].bounds.right() <= pair[1].bounds.left(), "{pair:?}");
        assert_eq!(pair[0].bounds.size, pair[1].bounds.size, "{pair:?}");
    }
    for tab in &frame.tabs {
        assert!(
            tab.bounds.top() >= bar.top() && tab.bounds.bottom() <= bar.bottom(),
            "{tab:?} in {bar:?}"
        );
    }
}

#[gpui::test]
fn a_selection_names_its_cause_and_paging_keeps_its_focus(cx: &mut TestAppContext) {
    let mut harness = strip(cx, 20);
    let bar = harness.part.clone();
    let events = harness.record::<TabBar, TabSelected>(&bar);
    let strip_focus = harness.read(|bar, _| bar.focus_handle());
    let selected = |index, cause| {
        [TabSelected {
            index,
            cause,
            changed: true,
        }]
    };

    let second = harness.read(|bar, _| bar.frame().tabs[1].bounds);
    harness.click(second.center(), Modifiers::none());
    assert_eq!(events.take(), selected(1, TabSelectCause::Pointer));
    assert!(harness.is_focused(&strip_focus));

    assert!(!harness.key("right"));
    assert_eq!(events.take(), selected(2, TabSelectCause::Keyboard));
    assert!(!harness.key("home"));
    assert_eq!(events.take(), selected(0, TabSelectCause::Keyboard));
    assert!(harness.is_focused(&strip_focus));

    let page = harness.read(|bar, _| bar.visible_range());
    let next = harness.bounds("tabs-next").unwrap();
    harness.click(next.center(), Modifiers::none());
    assert_eq!(events.take(), selected(page.end, TabSelectCause::Paging));
    assert!(!harness.is_focused(&strip_focus));
    // `enter` pages on, so the paging control kept the focus.
    let page = harness.read(|bar, _| bar.visible_range());
    assert!(!harness.key("enter"));
    assert_eq!(events.take(), selected(page.end, TabSelectCause::Paging));

    harness
        .update(|bar, window, cx| bar.select(0, window, cx))
        .unwrap();
    assert_eq!(events.take(), selected(0, TabSelectCause::Program));
    assert!(harness.is_focused(&strip_focus));
}

#[gpui::test]
fn set_selected_moves_the_selection_without_focus_or_event(cx: &mut TestAppContext) {
    let mut harness = strip(cx, 3);
    let bar = harness.part.clone();
    let events = harness.record::<TabBar, TabSelected>(&bar);
    let root = harness.root_focus();
    harness.focus(&root);
    assert_eq!(harness.update(|bar, _, cx| bar.set_selected(2, cx)), Ok(()));
    harness.draw();
    assert_eq!(harness.read(|bar, _| bar.selected()), Some(2));
    let selected: Vec<_> = harness
        .read(|bar, _| bar.frame())
        .tabs
        .iter()
        .map(|tab| tab.selected)
        .collect();
    assert_eq!(selected, [false, false, true]);
    assert!(events.take().is_empty());
    assert!(harness.is_focused(&root));
    assert_eq!(
        harness.update(|bar, _, cx| bar.set_selected(3, cx)),
        Err(TabIndexError { index: 3, len: 3 })
    );
    assert_eq!(harness.read(|bar, _| bar.selected()), Some(2));
}

/// Package FU3-KIT K5, made a test of what the kit bundles (BB3-UI F12): every icon the kit draws
/// is its own bundled Lucide file (the bytes it draws are that file's, under the name its status
/// selectors and the notice use), the bundled folder holds no file that no icon draws, and the
/// kit's notice, which the app folder carries in `notices\`, counts the files the kit draws.
/// Catches an icon whose name is not the file it draws (two icons drawing one file, a renamed
/// file left under its old name), a bundled file no icon draws, and an icon added or removed
/// without the notice's count.
#[test]
fn every_icon_draws_its_own_bundled_file_and_the_notice_counts_them() {
    use hbs_ui::icons::Icon;
    const NOTICE: &str = include_str!("../../NOTICE.md");
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/lucide");
    let mut drawn = std::collections::BTreeSet::new();
    for icon in Icon::ALL {
        let name = icon.file_name();
        assert!(drawn.insert(name), "{name} is drawn by two icons");
        let bundled = std::fs::read(folder.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(bundled, icon.bytes(), "{name} draws other bytes");
        assert!(
            std::str::from_utf8(icon.bytes()).is_ok_and(|svg| svg.contains("<svg")),
            "{name} is no SVG document"
        );
    }
    let files: std::collections::BTreeSet<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".svg"))
        .collect();
    assert_eq!(
        files,
        drawn.iter().map(|name| name.to_string()).collect(),
        "the bundled files and the drawn icons differ"
    );
    assert!(
        NOTICE.contains(&format!("All {} SVG files", Icon::ALL.len())),
        "the notice does not count the {} drawn files",
        Icon::ALL.len()
    );
}

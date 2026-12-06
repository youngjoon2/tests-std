//! The finder overlay (contract 48; S2-CG plan 6.3 items 1 to 5; package S2-G4): items,
//! query, order and active item by the ranking rule, the empty query, more matches than
//! `FINDER_RESULTS_MAX`, a late batch above `FINDER_FOREGROUND_MAX` dropped, `pending` then
//! items, confirm and dismiss. The cases are the list of `hbs_shell.md` 48.15.
//!
//! Through the public surface: the picker the shell shows (`Shell::finder`), its frame
//! record, the keys, and the events. The rows' own texts (`더 있음`, `외 {n}개`) are seen by
//! the source tests of `shell_finder.rs`, because the picker does not give them back.
//! [`Seen`] is shared with the modules `window` and `prompt`.
//
// Headless GPUI fixture APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::support::{ShellHarness, ShellSlot, shell_command};
use crate::tabs::{Doc, open};
use gpui::{
    Bounds, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, Modifiers, Pixels,
    ScrollDelta, ScrollEvent, ScrollSource, SharedString, Subscription, TestAppContext, TouchPhase,
    point, px,
};
use hbs_shell::{
    FILE_FINDER, FINDER_FOREGROUND_MAX, FINDER_RESULTS_MAX, FinderEvent, FinderId, FinderItem,
    FinderSpec, OneLine, Shell, ShellError, ShellNotice, ShellOverlay, TabEvent,
};
use hbs_ui::{
    InputError,
    modal::ModalSpec,
    picker::{PICKER_MAX_ROWS, Picker, PickerContent},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

// --- shared with `window` and `prompt` -----------------------------------------------------

/// One event as a registrant saw it: the event, the overlay at that moment, and whether the
/// handle the test named had focus.
pub(crate) type SeenEvent<E> = (E, Option<ShellOverlay>, bool);

/// What a registrant saw when events of the shell reached it. Reading the shell there panics
/// while the shell's update runs, so an entry also says the update had ended.
pub(crate) struct Seen<E> {
    seen: Rc<RefCell<Vec<SeenEvent<E>>>>,
    _subscription: Subscription,
}

impl<E: Clone + 'static> Seen<E> {
    pub(crate) fn new(h: &mut ShellHarness, focus: &FocusHandle) -> Self
    where
        Shell: EventEmitter<E>,
    {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = seen.clone();
        let focus = focus.clone();
        let shell = h.shell.clone();
        let window = h.cx.update(|window, _| window.window_handle());
        let subscription = h.cx.update(|_, cx| {
            cx.subscribe(&shell, move |shell, event: &E, cx| {
                let overlay = shell.read(cx).overlay();
                let focused = window
                    .update(cx, |_, window, _| focus.is_focused(window))
                    .unwrap();
                sink.borrow_mut().push((event.clone(), overlay, focused));
            })
        });
        Self {
            seen,
            _subscription: subscription,
        }
    }

    pub(crate) fn take(&self) -> Vec<SeenEvent<E>> {
        std::mem::take(&mut *self.seen.borrow_mut())
    }
}

/// A question with three answers: `initial` is focused when it is shown, `cancel` is the one
/// `escape` chooses.
pub(crate) fn question(initial: usize, cancel: usize) -> ModalSpec {
    ModalSpec::new(
        "디스크의 파일이 바뀜".into(),
        "'가.hbt'이(가) 다른 프로그램에서 바뀌었습니다.".into(),
        None,
        ["다시 읽기", "덮어쓰기", "취소"]
            .map(SharedString::new_static)
            .to_vec(),
        initial,
        cancel,
    )
    .unwrap()
}

/// A finder spec with the id `id` and `items`; not pending, not cut.
pub(crate) fn spec(id: &str, items: Vec<FinderItem>) -> FinderSpec {
    FinderSpec {
        id: finder_id(id),
        placeholder: line("파일 이름"),
        empty: line("일치하는 파일 없음"),
        items: items.into(),
        pending: false,
        incomplete: None,
    }
}

/// Opens the finder `spec`, draws, and gives its picker.
pub(crate) fn show(h: &mut ShellHarness, spec: FinderSpec) -> Entity<Picker> {
    assert_eq!(
        h.update(|shell, window, cx| shell.open_finder(spec, window, cx)),
        Ok(())
    );
    h.draw();
    finder(h)
}

/// The picker of the finder that is shown.
pub(crate) fn finder(h: &mut ShellHarness) -> Entity<Picker> {
    h.read(|shell, _| shell.finder()).unwrap()
}

// --- helpers ----------------------------------------------------------------------------

fn line(text: &str) -> OneLine {
    OneLine::new(SharedString::from(text.to_owned())).unwrap()
}

fn finder_id(text: &str) -> FinderId {
    FinderId::new(SharedString::from(text.to_owned())).unwrap()
}

fn item(id: &str, label: &str, detail: Option<&str>) -> FinderItem {
    FinderItem {
        id: SharedString::from(id.to_owned()),
        label: line(label),
        detail: detail.map(line),
    }
}

/// `n` items `i0`, `i1`, ... labelled `boot{i}.hbt` in the folder `tests`.
fn many(n: usize) -> Vec<FinderItem> {
    (0..n)
        .map(|i| item(&format!("i{i}"), &format!("boot{i}.hbt"), Some("tests")))
        .collect()
}

fn overlay(h: &mut ShellHarness) -> Option<ShellOverlay> {
    h.read(|shell, _| shell.overlay())
}

fn shown(id: &str) -> Option<ShellOverlay> {
    Some(ShellOverlay::Finder { id: finder_id(id) })
}

fn focus_of(h: &mut ShellHarness, picker: &Entity<Picker>) -> FocusHandle {
    h.cx.update(|_, cx| picker.focus_handle(cx))
}

fn content(h: &mut ShellHarness, picker: &Entity<Picker>) -> PickerContent {
    h.read(|_, cx| picker.read(cx).frame().content)
}

fn active(h: &mut ShellHarness, picker: &Entity<Picker>) -> Option<usize> {
    h.read(|_, cx| picker.read(cx).active_index())
}

fn query(h: &mut ShellHarness, picker: &Entity<Picker>) -> String {
    h.read(|_, cx| picker.read(cx).input().read(cx).value().to_owned())
}

/// The rows of the last paint as `(index, disabled)`, in order.
fn listed(h: &mut ShellHarness, picker: &Entity<Picker>) -> Vec<(usize, bool)> {
    let mut rows: Vec<_> = h.read(|_, cx| {
        picker
            .read(cx)
            .frame()
            .rows
            .iter()
            .map(|row| (row.index, row.disabled))
            .collect()
    });
    rows.sort_unstable();
    rows
}

/// Types `text` at the caret of the finder's query field, as typed text or an input
/// method's result does, and draws.
fn type_text(h: &mut ShellHarness, text: &str) {
    let picker = finder(h);
    let input = h.cx.update(|_, cx| picker.read(cx).input());
    h.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, text, window, cx)
        })
    });
    h.draw();
}

/// Replaces the finder's query with `text` and runs nothing: no task, no frame.
fn set_query(h: &mut ShellHarness, text: &str) {
    let picker = finder(h);
    let input = h.cx.update(|_, cx| picker.read(cx).input());
    h.cx.update(|window, cx| input.update(cx, |input, cx| input.set_value(text, window, cx)))
        .unwrap();
}

/// Scrolls the finder's list to its end and draws.
fn scroll_to_end(h: &mut ShellHarness, picker: &Entity<Picker>) {
    let viewport: Bounds<Pixels> = h.read(|_, cx| picker.read(cx).frame().viewport.unwrap());
    h.cx.simulate_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-1_000_000.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::default(),
    });
    h.draw();
}

/// The ids the finder `spec` lists for `text`, in order, as the registrant learns them: for
/// each place, the finder opens, the query is typed, `down` moves there and `enter` chooses.
/// It stops where `down` moves no further.
fn walk(h: &mut ShellHarness, spec: &FinderSpec, text: &str) -> Vec<SharedString> {
    let shell = h.shell.clone();
    let events = h.record::<Shell, FinderEvent>(&shell);
    let mut ids = Vec::new();
    for place in 0.. {
        let picker = show(h, spec.clone());
        if !text.is_empty() {
            type_text(h, text);
        }
        for _ in 0..place {
            h.key("down");
        }
        if active(h, &picker) != Some(place) {
            assert!(!h.key("escape"));
            break;
        }
        assert!(!h.key("enter"));
        match events.take().as_slice() {
            [FinderEvent::Confirmed { item, .. }] => ids.push(item.clone()),
            other => panic!("{other:?}"),
        }
    }
    events.take();
    ids
}

/// The items of the ranking case: each comment says how it matches `boot`.
fn ranking_items() -> Vec<FinderItem> {
    vec![
        // The detail only, as a prefix: after every label match.
        item("detail", "notes.txt", Some("boot/docs")),
        // A substring of the label at scalar 2.
        item("substring", "reboot.hbt", None),
        // A word start at scalar 5 and byte 5.
        item("word-latin", "abcd boot.hbt", None),
        // A word start at scalar 3 and byte 7: first by scalars, second by bytes.
        item("word-hangul", "가나 boot.hbt", None),
        // A prefix, the longer label.
        item("prefix-long", "boot-sequence.hbt", None),
        // A prefix in another case, eight scalars.
        item("prefix-short", "BOOT.hbt", None),
        // A prefix, eight scalars too: after the one before by the registrant's order.
        item("prefix-same", "boot.cfg", Some("config")),
        // Matches nowhere.
        item("none", "power.hbt", Some("tests")),
        // Scattered in the label.
        item("scattered", "b_o_o_t.hbt", None),
    ]
}

// --- opening, listing and ranking -------------------------------------------------------

#[gpui::test]
fn the_finder_opens_over_the_content_with_focus_in_its_field_and_the_registrants_order(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    open(&mut h, "doc-a", "가.hbt", false);
    let picker = show(&mut h, spec("test.finder", many(5)));
    assert_eq!(overlay(&mut h), shown("test.finder"));
    let focus = focus_of(&mut h, &picker);
    assert!(h.is_focused(&focus));
    assert_eq!(
        h.frame().overlay,
        Some(hbs_shell::Rect::new(0., 0., 1280., 800.))
    );
    assert!(h.read(|shell, _| shell.palette()).is_none());
    assert!(h.read(|shell, _| shell.confirmation()).is_none());
    assert_eq!(content(&mut h, &picker), PickerContent::Items);
    assert_eq!(
        listed(&mut h, &picker),
        (0..5).map(|i| (i, false)).collect::<Vec<_>>()
    );
    assert_eq!(active(&mut h, &picker), Some(0));
    assert!(!h.key("escape"));
    let ids = walk(&mut h, &spec("test.finder", many(3)), "");
    assert_eq!(ids, ["i0", "i1", "i2"]);
}

#[gpui::test]
fn typed_text_ranks_by_rank_start_in_scalars_length_and_order_with_details_last(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let spec = spec("test.finder", ranking_items());
    let expected = [
        "prefix-short",
        "prefix-same",
        "prefix-long",
        "word-hangul",
        "word-latin",
        "substring",
        "scattered",
        "detail",
    ];
    assert_eq!(walk(&mut h, &spec, "boot"), expected);
    // Case does not matter.
    assert_eq!(walk(&mut h, &spec, "BoOt"), expected);
    // The empty query keeps the registrant's order, all of it.
    assert_eq!(
        walk(&mut h, &spec, ""),
        [
            "detail",
            "substring",
            "word-latin",
            "word-hangul",
            "prefix-long",
            "prefix-short",
            "prefix-same",
            "none",
            "scattered"
        ]
    );
    // Typing alone chose nothing; the best match is active after every list.
    let shell = h.shell.clone();
    let events = h.record::<Shell, FinderEvent>(&shell);
    let picker = show(&mut h, spec.clone());
    type_text(&mut h, "b");
    type_text(&mut h, "oot");
    assert_eq!(active(&mut h, &picker), Some(0));
    assert_eq!(events.take(), []);
    assert_eq!(overlay(&mut h), shown("test.finder"));
}

#[gpui::test]
fn no_match_shows_the_empty_text_and_a_cut_list_shows_its_last_row_instead(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let picker = show(&mut h, spec("test.finder", many(3)));
    type_text(&mut h, "zzz");
    // The picker shows its empty text, the spec's `empty`.
    assert_eq!(content(&mut h, &picker), PickerContent::Empty);
    assert_eq!(active(&mut h, &picker), None);
    assert!(!h.key("escape"));
    // The registrant's list is cut: whatever matched, the last row says so, and the list
    // never says that nothing matches.
    let mut cut = spec("test.finder", many(3));
    cut.incomplete = Some(line("폴더의 항목이 너무 많아 일부만 훑음"));
    let shell = h.shell.clone();
    let events = h.record::<Shell, FinderEvent>(&shell);
    let picker = show(&mut h, cut);
    assert_eq!(
        listed(&mut h, &picker),
        [(0, false), (1, false), (2, false), (3, true)]
    );
    type_text(&mut h, "zzz");
    assert_eq!(content(&mut h, &picker), PickerContent::Items);
    assert_eq!(listed(&mut h, &picker), [(0, true)]);
    assert_eq!(active(&mut h, &picker), None);
    // The last row cannot be chosen.
    assert!(!h.key("enter"));
    assert_eq!(events.take(), []);
    assert_eq!(overlay(&mut h), shown("test.finder"));
}

/// Catches a cut list whose last row or reason is drawn in one language only, or that keeps
/// the old words after a change of language while the finder is open (S7-LANG2): the
/// registrant's two-language reason (the assembly's `Too many entries; only some are shown`)
/// and the shell's `More` follow the window.
#[gpui::test]
fn a_cut_list_draws_its_last_row_in_the_window_language(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let reason = [
        "Too many entries; only some are shown",
        "항목이 너무 많아 일부만 보임",
    ];
    let mut cut = spec("test.finder", many(3));
    cut.incomplete = Some(OneLine::bilingual(reason[0], reason[1]).unwrap());
    let picker = show(&mut h, cut);
    let painted = |h: &mut ShellHarness, text: &str| {
        let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
        h.bounds(selector).is_some()
    };
    // The harness draws in Korean; then the window turns to English with the finder open.
    assert_eq!(listed(&mut h, &picker).last(), Some(&(3, true)));
    assert!(painted(&mut h, "더 있음") && painted(&mut h, reason[1]));
    assert!(!painted(&mut h, "More") && !painted(&mut h, reason[0]));
    let appearance = h.appearance.clone();
    h.cx.update(|_, cx| {
        appearance.update(cx, |look, cx| {
            look.set_language(hbs_ui::UiLanguage::English, cx)
        })
    });
    h.draw();
    assert_eq!(listed(&mut h, &picker).last(), Some(&(3, true)));
    assert!(painted(&mut h, "More") && painted(&mut h, reason[0]));
    assert!(!painted(&mut h, "더 있음") && !painted(&mut h, reason[1]));
}

#[gpui::test]
fn more_matches_than_the_bound_give_two_hundred_rows_then_the_last_row(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    for text in ["", "boot"] {
        let picker = show(&mut h, spec("test.finder", many(FINDER_RESULTS_MAX + 3)));
        if !text.is_empty() {
            type_text(&mut h, text);
        }
        // `down` stops at the last row that can be chosen.
        for _ in 0..FINDER_RESULTS_MAX / (PICKER_MAX_ROWS - 1) + 2 {
            h.key("pagedown");
        }
        assert_eq!(
            active(&mut h, &picker),
            Some(FINDER_RESULTS_MAX - 1),
            "{text:?}"
        );
        scroll_to_end(&mut h, &picker);
        let rows = listed(&mut h, &picker);
        assert_eq!(rows.last(), Some(&(FINDER_RESULTS_MAX, true)), "{text:?}");
        assert!(
            rows[..rows.len() - 1].iter().all(|(_, disabled)| !disabled),
            "{rows:?}"
        );
        assert!(!h.key("escape"));
    }
    // With a cut list as well: the count row, then the cut row.
    let mut cut = spec("test.finder", many(FINDER_RESULTS_MAX + 1));
    cut.incomplete = Some(line("일부만 훑음"));
    let picker = show(&mut h, cut);
    scroll_to_end(&mut h, &picker);
    let rows = listed(&mut h, &picker);
    assert_eq!(
        rows[rows.len() - 3..],
        [
            (FINDER_RESULTS_MAX - 1, false),
            (FINDER_RESULTS_MAX, true),
            (FINDER_RESULTS_MAX + 1, true)
        ]
    );
}

#[gpui::test]
fn fifty_thousand_items_are_ranked_in_the_background_and_a_frame_builds_the_visible_rows(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let items = many(50_000);
    assert_eq!(
        h.update(|shell, window, cx| shell.open_finder(spec("test.finder", items), window, cx)),
        Ok(())
    );
    // Nothing ran yet: the list says `찾는 중`.
    let picker = finder(&mut h);
    assert_eq!(content(&mut h, &picker), PickerContent::Searching);
    h.draw();
    for text in ["", "boot4"] {
        if !text.is_empty() {
            type_text(&mut h, text);
        }
        assert_eq!(content(&mut h, &picker), PickerContent::Items, "{text:?}");
        let frame = h.read(|_, cx| picker.read(cx).frame());
        assert!(!frame.rows.is_empty());
        assert!(
            frame.rows.len() <= PICKER_MAX_ROWS + 1,
            "{}",
            frame.rows.len()
        );
        assert!(
            frame.constructed <= frame.rows.len() + 4,
            "built {} for {} painted",
            frame.constructed,
            frame.rows.len()
        );
        // The list holds the two hundred best rows and the count row, no more.
        scroll_to_end(&mut h, &picker);
        let rows = listed(&mut h, &picker);
        assert_eq!(rows.last(), Some(&(FINDER_RESULTS_MAX, true)), "{text:?}");
        let frame = h.read(|_, cx| picker.read(cx).frame());
        assert!(frame.constructed <= frame.rows.len() + 4, "{frame:?}");
    }
}

#[gpui::test]
fn above_the_foreground_bound_only_the_current_querys_rows_are_shown(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let shell = h.shell.clone();
    let events = h.record::<Shell, FinderEvent>(&shell);
    let picker = show(
        &mut h,
        spec("test.finder", many(FINDER_FOREGROUND_MAX + 500)),
    );
    assert_eq!(content(&mut h, &picker), PickerContent::Items);
    // Every state the picker takes from now on.
    let states = Rc::new(RefCell::new(Vec::new()));
    let sink = states.clone();
    let _observed = h.cx.update(|_, cx| {
        cx.observe(&picker, move |picker, cx| {
            sink.borrow_mut().push(picker.read(cx).frame().content)
        })
    });
    // Two queries before the background ends: the first matches nothing, the second some.
    set_query(&mut h, "zzz");
    assert_eq!(content(&mut h, &picker), PickerContent::Searching);
    set_query(&mut h, "boot1");
    assert_eq!(content(&mut h, &picker), PickerContent::Searching);
    h.draw();
    // Only the rows of the current query were ever shown: never the empty answer of the
    // first query.
    assert_eq!(content(&mut h, &picker), PickerContent::Items);
    assert!(
        !states.borrow().contains(&PickerContent::Empty),
        "{:?}",
        states.borrow()
    );
    assert_eq!(states.borrow().last(), Some(&PickerContent::Items));
    // And they are the rows of `boot1`: its best match is active.
    assert!(!h.key("enter"));
    assert_eq!(
        events.take(),
        [FinderEvent::Confirmed {
            finder: finder_id("test.finder"),
            item: "i1".into()
        }]
    );
}

// --- the registrant's list --------------------------------------------------------------

#[gpui::test]
fn a_pending_list_says_searching_whatever_the_query_until_the_list_comes(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let mut pending = spec("test.finder", Vec::new());
    pending.pending = true;
    pending.incomplete = Some(line("일부만 훑음"));
    let picker = show(&mut h, pending);
    assert_eq!(content(&mut h, &picker), PickerContent::Searching);
    // A query: still searching, neither the empty text nor a last row.
    type_text(&mut h, "boot");
    assert_eq!(content(&mut h, &picker), PickerContent::Searching);
    assert_eq!(listed(&mut h, &picker), []);
    // The list comes: the current query is answered from it.
    let id = finder_id("test.finder");
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&id, many(3).into(), false, None, cx)),
        Ok(())
    );
    h.draw();
    assert_eq!(content(&mut h, &picker), PickerContent::Items);
    assert_eq!(
        listed(&mut h, &picker),
        [(0, false), (1, false), (2, false)]
    );
    assert_eq!(active(&mut h, &picker), Some(0));
    // The list becomes pending again (the folder is read anew): the finder says `찾는 중`
    // again, with the query kept and focus in the field.
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&id, Arc::new([]), true, None, cx)),
        Ok(())
    );
    h.draw();
    let again = finder(&mut h);
    assert_eq!(content(&mut h, &again), PickerContent::Searching);
    assert_eq!(query(&mut h, &again), "boot");
    let focus = focus_of(&mut h, &again);
    assert!(h.is_focused(&focus));
    assert_eq!(overlay(&mut h), shown("test.finder"));
    // Typing keeps it searching; the next list answers the query typed.
    type_text(&mut h, "1");
    assert_eq!(content(&mut h, &again), PickerContent::Searching);
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&id, many(12).into(), false, None, cx)),
        Ok(())
    );
    h.draw();
    // `boot1` matches `boot1.hbt`, `boot10.hbt` and `boot11.hbt`.
    assert_eq!(listed(&mut h, &again), [(0, false), (1, false), (2, false)]);
}

/// Starts a Hangul composition `text` at the caret of `picker`'s query field and draws.
fn compose(h: &mut ShellHarness, picker: &Entity<Picker>, text: &str) {
    let input = h.cx.update(|_, cx| picker.read(cx).input());
    h.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, text, Some(1..1), window, cx)
        })
    });
    h.draw();
}

/// What the query field of `picker` composes.
fn composition(h: &mut ShellHarness, picker: &Entity<Picker>) -> Option<String> {
    h.read(|_, cx| {
        picker
            .read(cx)
            .input()
            .read(cx)
            .composition()
            .map(str::to_owned)
    })
}

/// Ends the composition of `picker`'s query field with `text` in its place, as an input method
/// does (an empty text cancels it), and draws.
fn end_composition(h: &mut ShellHarness, picker: &Entity<Picker>, text: &str) {
    let input = h.cx.update(|_, cx| picker.read(cx).input());
    h.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, text, window, cx)
        })
    });
    h.draw();
}

/// Catches a pending list that replaces the picker while its query composes (the new field
/// would lose the composition: the review's tests-2), and earlier rows that stay, choosable and
/// without `찾는 중`, after a composition that ends without changing the query (ui-5; package
/// S2-RF-G, `hbs_shell.md` 48.20 item 1).
#[gpui::test]
fn a_pending_list_waits_for_the_composition_and_says_searching_when_it_ends_unchanged(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let picker = show(&mut h, spec("test.finder", many(3)));
    type_text(&mut h, "boot");
    assert_eq!(content(&mut h, &picker), PickerContent::Items);
    compose(&mut h, &picker, "ㅂ");
    let id = finder_id("test.finder");
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&id, Arc::new([]), true, None, cx)),
        Ok(())
    );
    h.draw();
    // While it composes: the same picker, its composition and its query.
    assert_eq!(finder(&mut h), picker);
    assert_eq!(composition(&mut h, &picker), Some("ㅂ".to_owned()));
    assert_eq!(query(&mut h, &picker), "boot");
    // The input method cancels: the query did not change, and the list says `찾는 중` now,
    // with the query kept and focus in the field.
    end_composition(&mut h, &picker, "");
    let again = finder(&mut h);
    assert_ne!(again, picker);
    assert_eq!(content(&mut h, &again), PickerContent::Searching);
    assert_eq!(listed(&mut h, &again), []);
    assert_eq!(query(&mut h, &again), "boot");
    let focus = focus_of(&mut h, &again);
    assert!(h.is_focused(&focus));
    // The next list answers the query.
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&id, many(3).into(), false, None, cx)),
        Ok(())
    );
    h.draw();
    assert_eq!(listed(&mut h, &again), [(0, false), (1, false), (2, false)]);
}

/// Catches a composition whose commit changes the query that leaves the earlier rows, or that
/// replaces the picker as well (package S2-RF-G, 48.20 item 1).
#[gpui::test]
fn a_composition_committed_while_the_list_is_pending_says_searching_in_the_same_picker(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let picker = show(&mut h, spec("test.finder", many(3)));
    type_text(&mut h, "boot");
    compose(&mut h, &picker, "ㅂ");
    let id = finder_id("test.finder");
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&id, Arc::new([]), true, None, cx)),
        Ok(())
    );
    h.draw();
    end_composition(&mut h, &picker, "부");
    assert_eq!(finder(&mut h), picker);
    assert_eq!(composition(&mut h, &picker), None);
    assert_eq!(query(&mut h, &picker), "boot부");
    assert_eq!(content(&mut h, &picker), PickerContent::Searching);
    assert_eq!(listed(&mut h, &picker), []);
}

#[gpui::test]
fn new_items_for_a_finder_that_is_not_shown_change_nothing(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a = finder_id("finder.a");
    let b = finder_id("finder.b");
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&a, many(3).into(), false, None, cx)),
        Err(ShellError::FinderNotShown(a.clone()))
    );
    h.draw();
    assert_eq!(overlay(&mut h), None);
    let picker = show(&mut h, spec("finder.a", many(2)));
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&b, many(5).into(), false, None, cx)),
        Err(ShellError::FinderNotShown(b))
    );
    h.draw();
    assert_eq!(listed(&mut h, &picker), [(0, false), (1, false)]);
    // Once the user closed it, the registrant's late list does not open it again.
    assert!(!h.key("escape"));
    assert_eq!(
        h.update(|shell, _, cx| shell.set_finder_items(&a, many(5).into(), false, None, cx)),
        Err(ShellError::FinderNotShown(a))
    );
    h.draw();
    assert_eq!(overlay(&mut h), None);
    assert!(h.read(|shell, _| shell.finder()).is_none());
}

#[gpui::test]
fn a_finder_while_another_overlay_is_shown_is_overlay_open(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    h.update(|shell, window, cx| shell.toggle_palette(window, cx))
        .unwrap();
    h.draw();
    assert_eq!(
        h.update(|shell, window, cx| shell.open_finder(spec("finder.a", many(2)), window, cx)),
        Err(ShellError::OverlayOpen)
    );
    h.draw();
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
    assert!(!h.key("escape"));
    show(&mut h, spec("finder.a", many(2)));
    assert_eq!(
        h.update(|shell, window, cx| shell.open_finder(spec("finder.b", many(2)), window, cx)),
        Err(ShellError::OverlayOpen)
    );
    h.draw();
    assert_eq!(overlay(&mut h), shown("finder.a"));
    assert!(!h.key("escape"));
    h.update(|shell, window, cx| shell.open_prompt("question", question(0, 2), window, cx))
        .unwrap();
    h.draw();
    assert_eq!(
        h.update(|shell, window, cx| shell.open_finder(spec("finder.b", many(2)), window, cx)),
        Err(ShellError::OverlayOpen)
    );
    assert_eq!(
        overlay(&mut h),
        Some(ShellOverlay::Prompt {
            id: "question".into()
        })
    );
}

// --- choosing and closing ---------------------------------------------------------------

#[gpui::test]
fn enter_and_a_press_choose_after_the_finder_closed_and_focus_went_back(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a: Doc = open(&mut h, "doc-a", "가.hbt", false);
    let seen = Seen::<FinderEvent>::new(&mut h, &a.focus);
    let id = finder_id("test.finder");
    // `enter` chooses the active row.
    show(&mut h, spec("test.finder", ranking_items()));
    type_text(&mut h, "boot");
    assert_eq!(seen.take(), []);
    assert!(!h.key("down"));
    assert!(!h.key("enter"));
    assert_eq!(
        seen.take(),
        [(
            FinderEvent::Confirmed {
                finder: id.clone(),
                item: "prefix-same".into()
            },
            None,
            true
        )]
    );
    assert_eq!(overlay(&mut h), None);
    assert!(h.is_focused(&a.focus));
    // A press on a row chooses it.
    let picker = show(&mut h, spec("test.finder", ranking_items()));
    let row = h.read(|_, cx| {
        picker
            .read(cx)
            .frame()
            .rows
            .iter()
            .find(|row| row.index == 2)
            .unwrap()
            .bounds
    });
    h.cx.simulate_click(row.center(), Modifiers::none());
    h.draw();
    assert_eq!(
        seen.take(),
        [(
            FinderEvent::Confirmed {
                finder: id,
                item: "word-latin".into()
            },
            None,
            true
        )]
    );
    assert!(h.is_focused(&a.focus));
}

#[gpui::test]
fn escape_a_press_outside_and_ctrl_p_close_the_file_finder_with_dismissed(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let tabs = h.record::<Shell, TabEvent>(&shell);
    let seen = Seen::<FinderEvent>::new(&mut h, &b.focus);
    let dismissed = (
        FinderEvent::Dismissed {
            finder: finder_id(FILE_FINDER),
        },
        None,
        true,
    );
    show(&mut h, spec(FILE_FINDER, many(3)));
    assert!(!h.key("escape"));
    assert_eq!(seen.take(), std::slice::from_ref(&dismissed));
    // A press outside the box closes it and reaches nothing beneath: here the first tab of
    // the center strip.
    show(&mut h, spec(FILE_FINDER, many(3)));
    let first_tab = h.center_tab(0).bounds.center();
    h.cx.simulate_click(first_tab, Modifiers::none());
    h.draw();
    assert_eq!(seen.take(), std::slice::from_ref(&dismissed));
    assert_eq!(h.read(|shell, _| shell.active_tab()), Some(b.id.clone()));
    assert_eq!(tabs.take(), []);
    // `ctrl-p` closes the file finder.
    show(&mut h, spec(FILE_FINDER, many(3)));
    assert!(!h.key("ctrl-p"));
    assert_eq!(seen.take(), [dismissed]);
    assert_eq!(overlay(&mut h), None);
    // It does not close another finder.
    show(&mut h, spec("test.finder", many(3)));
    h.key("ctrl-p");
    assert_eq!(overlay(&mut h), shown("test.finder"));
    assert_eq!(seen.take(), []);
    assert!(!h.contains_focus(&a.focus));
}

#[gpui::test]
fn ctrl_p_runs_the_registrants_command_which_opens_the_finder_and_ctrl_p_closes_it(
    cx: &mut TestAppContext,
) {
    let slot = ShellSlot::default();
    let runs = Rc::new(Cell::new(0));
    let (s, r) = (slot.clone(), runs.clone());
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        registry
            .add_command(shell_command(
                FILE_FINDER,
                "파일: 파일 찾기",
                &s,
                move |shell, window, cx| {
                    r.set(r.get() + 1);
                    shell
                        .open_finder(spec(FILE_FINDER, many(3)), window, cx)
                        .unwrap();
                },
            ))
            .unwrap();
    });
    slot.fill(&h);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    assert!(!h.key("ctrl-p"));
    assert_eq!(runs.get(), 1);
    assert_eq!(overlay(&mut h), shown(FILE_FINDER));
    let picker = finder(&mut h);
    let focus = focus_of(&mut h, &picker);
    assert!(h.is_focused(&focus));
    assert!(!h.key("ctrl-p"));
    assert_eq!(runs.get(), 1);
    assert_eq!(overlay(&mut h), None);
    assert!(h.is_focused(&a.focus));
    // With the palette shown `ctrl-p` runs nothing and closes nothing.
    h.update(|shell, window, cx| shell.toggle_palette(window, cx))
        .unwrap();
    h.draw();
    h.key("ctrl-p");
    assert_eq!(runs.get(), 1);
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
}

#[gpui::test]
fn while_the_finder_is_shown_the_palette_tab_region_and_menu_keys_do_nothing(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a = open(&mut h, "doc-a", "가.hbt", true);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let tabs = h.record::<Shell, TabEvent>(&shell);
    let picker = show(&mut h, spec(FILE_FINDER, many(3)));
    let focus = focus_of(&mut h, &picker);
    for key in [
        "ctrl-shift-p",
        "f1",
        "ctrl-,",
        "ctrl-s",
        "ctrl-w",
        "ctrl-f4",
        "ctrl-pagedown",
        "ctrl-pageup",
        "ctrl-alt-right",
        "ctrl-alt-left",
        "ctrl-alt-m",
        "tab",
        "shift-tab",
    ] {
        h.key(key);
        assert_eq!(overlay(&mut h), shown(FILE_FINDER), "{key}");
        assert!(h.is_focused(&focus), "{key}");
    }
    assert_eq!(tabs.take(), []);
    assert_eq!(h.read(|shell, _| shell.active_tab()), Some(b.id.clone()));
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Err(ShellError::OverlayOpen)
    );
    // A dirty tab cannot be asked about while the finder is shown; a tab opened now does not
    // take focus from it, and gets it when the finder closes.
    assert_eq!(
        h.update(|shell, window, cx| shell.request_close_tab(&a.id, window, cx)),
        Err(hbs_shell::TabError::OverlayOpen)
    );
    let c = open(&mut h, "doc-c", "다.hbt", false);
    assert!(h.is_focused(&focus));
    assert!(!h.key("escape"));
    assert!(h.is_focused(&c.focus));
}

#[gpui::test]
fn a_refused_query_of_the_finder_is_a_notice(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let shell = h.shell.clone();
    let notices = h.record::<Shell, ShellNotice>(&shell);
    let picker = show(&mut h, spec("test.finder", many(3)));
    type_text(&mut h, "줄\n바꿈");
    assert_eq!(
        notices.take(),
        [ShellNotice::QueryRejected(InputError::Multiline)]
    );
    // The finder stays, with its query unchanged.
    assert_eq!(overlay(&mut h), shown("test.finder"));
    assert_eq!(query(&mut h, &picker), "");
    assert_eq!(content(&mut h, &picker), PickerContent::Items);
}

// --- package UXR-NAV: `이름:줄` and 「줄로 가기」 ---------------------------------------------

/// `split_position` and `line_query` (`ux.md` 2.1.2 「`이름:줄`」, 4.9 「줄로 가기」): the last
/// `:` followed by a decimal number from 1 is a place; anything else is the name whole. Catches
/// a zero, a sign or a word taken as a line, and a name cut at a `:` that names no place.
#[test]
fn a_place_is_a_decimal_number_from_one_after_the_last_colon() {
    use hbs_shell::{FinderPosition, line_query, split_position};
    let at = |line, column| Some(FinderPosition { line, column });
    assert_eq!(split_position("boot.hbt:12"), ("boot.hbt", at(12, None)));
    assert_eq!(
        split_position("boot.hbt:12:3"),
        ("boot.hbt", at(12, Some(3)))
    );
    assert_eq!(split_position("a:b:12"), ("a:b", at(12, None)));
    assert_eq!(split_position("boot.hbt:0"), ("boot.hbt:0", None));
    assert_eq!(split_position("boot.hbt:x"), ("boot.hbt:x", None));
    assert_eq!(split_position("boot.hbt:+4"), ("boot.hbt:+4", None));
    assert_eq!(split_position("boot.hbt"), ("boot.hbt", None));
    assert_eq!(line_query("7"), at(7, None));
    assert_eq!(line_query("7:2"), at(7, Some(2)));
    assert_eq!(line_query("0"), None);
    assert_eq!(line_query("7:"), None);
    assert_eq!(line_query("seven"), None);
    assert_eq!(line_query(" 7"), None);
}

/// A finder whose query says `이름:줄` matches the name part only and reports the place with
/// the chosen item (`ConfirmedAt`); without a place the choice is `Confirmed`. Catches the
/// whole query matched against the names (no row for `boot.hbt:12`), a place lost.
#[gpui::test]
fn a_name_and_line_query_matches_the_name_and_reports_the_place(cx: &mut TestAppContext) {
    use hbs_shell::{FinderPosition, FinderQuery};
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a: Doc = open(&mut h, "doc-a", "가.hbt", false);
    let seen = Seen::<FinderEvent>::new(&mut h, &a.focus);
    let items = vec![
        item("a", "alpha.hbt", None),
        item("b", "boot.hbt", Some("tests")),
    ];
    let open_with = |h: &mut ShellHarness| {
        assert_eq!(
            h.update(|shell, window, cx| shell.open_finder_with(
                spec("test.finder", items.clone()),
                FinderQuery::NamesAt,
                window,
                cx
            )),
            Ok(())
        );
        h.draw();
    };
    open_with(&mut h);
    type_text(&mut h, "boot.hbt:12:3");
    let picker = finder(&mut h);
    assert_eq!(content(&mut h, &picker), PickerContent::Items);
    assert_eq!(active(&mut h, &picker), Some(0));
    assert!(!h.key("enter"));
    assert_eq!(
        seen.take(),
        [(
            FinderEvent::ConfirmedAt {
                finder: finder_id("test.finder"),
                item: "b".into(),
                at: FinderPosition {
                    line: 12,
                    column: Some(3)
                },
            },
            None,
            true
        )]
    );
    open_with(&mut h);
    type_text(&mut h, "alpha");
    assert!(!h.key("enter"));
    assert_eq!(
        seen.take(),
        [(
            FinderEvent::Confirmed {
                finder: finder_id("test.finder"),
                item: "a".into(),
            },
            None,
            true
        )]
    );
}

/// 「줄로 가기」: a place the text has is one row that `enter` chooses with the place; a line or
/// a column the text does not have, and a query that is no place, is one row that cannot be
/// chosen (the reason `가려는 자리가 글에 없음`), and `enter` does nothing; `escape` closes it
/// with nothing chosen. Catches a place cut to the last line, a column past the line's end
/// accepted, a word taken as line 1.
#[gpui::test]
fn go_to_line_offers_only_a_place_the_text_has(cx: &mut TestAppContext) {
    use hbs_shell::{FinderPosition, FinderQuery};
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a: Doc = open(&mut h, "doc-a", "가.hbt", false);
    let seen = Seen::<FinderEvent>::new(&mut h, &a.focus);
    // Three lines of 4, 0 and 10 scalars.
    let lines: Arc<[u32]> = Arc::from([4, 0, 10]);
    let open_lines = |h: &mut ShellHarness| {
        assert_eq!(
            h.update(|shell, window, cx| shell.open_finder_with(
                spec("test.line", Vec::new()),
                FinderQuery::Lines(lines.clone()),
                window,
                cx
            )),
            Ok(())
        );
        h.draw();
        finder(h)
    };
    for refused in ["4", "2:2", "1:6", "x", "0", "3:0"] {
        let picker = open_lines(&mut h);
        type_text(&mut h, refused);
        assert_eq!(listed(&mut h, &picker), [(0, true)], "{refused}");
        assert_eq!(active(&mut h, &picker), None, "{refused}");
        assert!(!h.key("enter"));
        assert_eq!(seen.take(), [], "{refused}");
        assert!(!h.key("escape"));
        assert!(matches!(
            seen.take().as_slice(),
            [(FinderEvent::Dismissed { .. }, None, true)]
        ));
    }
    let picker = open_lines(&mut h);
    type_text(&mut h, "3:11");
    assert_eq!(listed(&mut h, &picker), [(0, false)]);
    assert!(!h.key("enter"));
    assert_eq!(
        seen.take(),
        [(
            FinderEvent::ConfirmedAt {
                finder: finder_id("test.line"),
                item: "shell.finder.line".into(),
                at: FinderPosition {
                    line: 3,
                    column: Some(11)
                },
            },
            None,
            true
        )]
    );
    let picker = open_lines(&mut h);
    type_text(&mut h, "2");
    assert_eq!(listed(&mut h, &picker), [(0, false)]);
    assert!(!h.key("enter"));
    assert!(matches!(
        seen.take().as_slice(),
        [(
            FinderEvent::ConfirmedAt {
                at: FinderPosition {
                    line: 2,
                    column: None
                },
                ..
            },
            None,
            true
        )]
    ));
}

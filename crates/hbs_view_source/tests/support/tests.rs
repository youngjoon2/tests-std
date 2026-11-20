//! Tests of the means themselves: each helper does what it says, so a view test that fails
//! points at the view. A probe part records the keys that reach it. Nothing here depends on
//! what the source view does beyond reporting its document, so these tests hold before and
//! after package S2-G2.

use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{KeyDownEvent, div};
use hbs_text::ByteRange;
use hbs_ui::{InputTextStyle, TextInput};
use hbs_workspace::fixtures::DOC_LF;

use super::*;

/// What the probe emits for the recorder test.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Ping(u32);

/// A focusable part that records the key of every key-down event that reaches it and takes
/// only `enter`.
struct Probe {
    focus: FocusHandle,
    keys: Rc<RefCell<Vec<String>>>,
}

impl EventEmitter<Ping> for Probe {}

impl Focusable for Probe {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let keys = Rc::clone(&self.keys);
        div().track_focus(&self.focus).size_full().on_key_down(
            move |event: &KeyDownEvent, _, cx| {
                keys.borrow_mut().push(event.keystroke.key.clone());
                if event.keystroke.key == "enter" {
                    cx.stop_propagation();
                }
            },
        )
    }
}

fn probe(cx: &mut TestAppContext) -> (Harness<Probe>, Rc<RefCell<Vec<String>>>) {
    let keys = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&keys);
    let harness = Harness::new(cx, move |_, _, cx| {
        cx.new(|cx| Probe {
            focus: cx.focus_handle(),
            keys: seen,
        })
    });
    (harness, keys)
}

/// A flag that a background task sets, to see whether a helper ran background work.
fn background_flag(harness: &mut Harness<Probe>) -> Arc<AtomicBool> {
    let done = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&done);
    harness
        .cx
        .executor()
        .spawn(async move { flag.store(true, Ordering::SeqCst) })
        .detach();
    done
}

#[test]
fn scratch_writes_nested_files_under_its_folder_and_finish_removes_it() {
    let scratch = Scratch::new("vs-support-scratch");
    let path = scratch.write(&["한글 폴더", "a b.hbt"], b"x\r\n");
    assert!(path.is_absolute());
    assert!(path.starts_with(scratch.root()));
    assert!(path.ends_with(Path::new("한글 폴더").join("a b.hbt")));
    assert_eq!(read_file(&path), b"x\r\n");
    let root = scratch.root().to_path_buf();
    scratch.finish();
    assert!(!root.exists());
}

#[gpui::test]
fn press_sends_one_key_and_runs_no_background_work(cx: &mut TestAppContext) {
    let (mut harness, keys) = probe(cx);
    harness.focus_part();
    let done = background_flag(&mut harness);
    assert!(!harness.press("a"), "nothing takes `a`");
    assert_eq!(*keys.borrow(), ["a"]);
    assert!(!done.load(Ordering::SeqCst), "press ran background work");
    assert!(harness.press("enter"), "the probe takes `enter`");
    harness.park();
    assert!(done.load(Ordering::SeqCst), "park runs the background work");
    assert_eq!(*keys.borrow(), ["a", "enter"]);
}

#[gpui::test]
fn keys_and_type_text_send_each_key_and_run_the_pending_work(cx: &mut TestAppContext) {
    let (mut harness, keys) = probe(cx);
    harness.focus_part();
    let done = background_flag(&mut harness);
    harness.keys("b ctrl-c escape");
    assert_eq!(*keys.borrow(), ["b", "c", "escape"]);
    assert!(done.load(Ordering::SeqCst));
    keys.borrow_mut().clear();
    let done = background_flag(&mut harness);
    harness.type_text("가a 😀");
    assert_eq!(*keys.borrow(), ["가", "a", " ", "😀"], "one key per scalar");
    assert!(done.load(Ordering::SeqCst));
}

#[gpui::test]
fn typed_and_pressed_text_reaches_the_focused_input_handler(cx: &mut TestAppContext) {
    let mut harness = Harness::new(cx, |appearance, window, cx| {
        cx.new(|cx| TextInput::new(appearance, InputTextStyle::Content, 0, window, cx))
    });
    harness.focus_part();
    harness.type_text("가a 😀");
    assert_eq!(harness.read(|input, _| input.value().to_owned()), "가a 😀");
    assert!(harness.press("b"), "the input took the text of `b`");
    assert_eq!(harness.read(|input, _| input.value().to_owned()), "가a 😀b");
}

#[gpui::test]
fn focus_part_moves_focus_to_the_part(cx: &mut TestAppContext) {
    let (mut harness, keys) = probe(cx);
    assert!(!harness.part_focused());
    harness.keys("x");
    assert!(
        keys.borrow().is_empty(),
        "a key reached a part without focus"
    );
    harness.focus_part();
    assert!(harness.part_focused());
}

#[gpui::test]
fn the_clipboard_carries_line_breaks_as_written(cx: &mut TestAppContext) {
    let (mut harness, _) = probe(cx);
    assert_eq!(harness.clipboard(), None);
    harness.set_clipboard("첫 줄\r\n둘째\n셋째\r");
    assert_eq!(
        harness.clipboard().as_deref(),
        Some("첫 줄\r\n둘째\n셋째\r")
    );
}

#[gpui::test]
fn record_keeps_the_events_in_order_and_take_empties_it(cx: &mut TestAppContext) {
    let (mut harness, _) = probe(cx);
    let part = harness.part.clone();
    let recorder = harness.record::<Probe, Ping>(&part);
    harness.update(|_, _, cx| {
        cx.emit(Ping(1));
        cx.emit(Ping(2));
    });
    assert_eq!(recorder.take(), [Ping(1), Ping(2)]);
    assert!(recorder.take().is_empty());
}

#[gpui::test]
fn resize_changes_the_window_size(cx: &mut TestAppContext) {
    let (mut harness, _) = probe(cx);
    assert_eq!(
        harness.cx.update(|window, _| window.viewport_size()),
        WINDOW
    );
    let smaller = size(px(640.), px(480.));
    harness.resize(smaller);
    assert_eq!(
        harness.cx.update(|window, _| window.viewport_size()),
        smaller
    );
}

#[gpui::test]
fn open_reads_the_file_through_the_documents_service_and_builds_its_view(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-support-open", DOC_LF);
    assert!(harness.path.is_absolute());
    assert!(
        harness
            .path
            .ends_with(Path::new(FILE_NAMES[0]).join(FILE_NAMES[1]))
    );
    assert_eq!(harness.file_bytes(), DOC_LF);
    let snapshot = harness.snapshot();
    assert_eq!(snapshot.id, harness.id);
    assert_eq!(snapshot.text.as_bytes(), DOC_LF);
    assert!(!snapshot.dirty);
    let id = harness.id;
    assert_eq!(harness.ui.read(|view, _| view.document()), id);
    assert_eq!(harness.frame().document(), id);
    harness.finish();
}

#[gpui::test]
fn edit_outside_changes_the_service_text_and_save_writes_it(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-support-save", b"a\r\nb\r\n");
    let before = harness.snapshot().revision;
    let snapshot = harness.edit_outside(&[Patch {
        range: ByteRange { start: 3, end: 4 },
        text: "가".to_owned(),
    }]);
    assert_ne!(snapshot.revision, before);
    assert_eq!(snapshot.text.as_bytes(), "a\r\n가\r\n".as_bytes());
    assert!(snapshot.dirty);
    assert_eq!(
        harness.file_bytes(),
        b"a\r\nb\r\n",
        "an edit wrote the file"
    );
    assert_eq!(harness.save(), "a\r\n가\r\n".as_bytes());
    assert!(!harness.snapshot().dirty);
    harness.finish();
}

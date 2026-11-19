// Test-platform event patterns follow hbs_ui's existing tests. No real window,
// desktop input, clipboard, screenshot, or actual AI/hilbench process is used.
// Assertions and test fixture IO intentionally fail loudly.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use gpui::{
    Context, EntityInputHandler, FocusHandle, Focusable, Render, TestAppContext, VisualTestContext,
    prelude::*, px, size,
};
use hbs_doc::{Column, Edit, LineEnding, Span};
use hbs_project::{
    selection::{Presence, SelectionTarget},
    service::{DocumentCommand, DocumentEvent, DocumentSnapshot, OpenDocument, OperationResult},
};
use hbs_ui::{FocusRegion, InputTextStyle, TextInput, UiAppearance, focus_scope};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

#[test]
fn close_query_covers_draft_ime_hidden_and_pending_confirmation() {
    let mut f = Fixture::new("# original\n");
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.uncommitted_documents().is_empty())
    );
    f.select(0);
    f.key("enter");
    f.set_value("# edited");
    let input = f.input();
    f.cx.update(|w, cx| {
        input.update(cx, |i, cx| {
            i.replace_and_mark_text_in_range(None, "한", Some(1..1), w, cx);
        })
    });
    f.draw();
    assert_eq!(
        f.view.read_with(&f.cx, |v, _| v.uncommitted_documents()),
        vec![f.document()]
    );
    assert_eq!(
        input.read_with(&f.cx, |i, _| i.composition().map(str::to_owned)),
        Some("한".into())
    );
    f.with(|v, w, cx| v.hide_draft("시험: 숨겨진 입력", w, cx));
    assert_eq!(
        f.view.read_with(&f.cx, |v, _| v.uncommitted_documents()),
        vec![f.document()]
    );
    f.cx.update(|w, cx| input.update(cx, |i, cx| i.unmark_text(w, cx)));
    f.cx.update(|w, cx| {
        f.view.update(cx, |v, cx| {
            v.confirm("# confirmed".into(), w, cx);
            assert_eq!(
                v.uncommitted_documents().len(),
                1,
                "draft and pending result belong to one document"
            );
        })
    });
    f.draw();
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.uncommitted_documents().is_empty())
    );
    assert_eq!(f.text(), "# confirmed\n");
}

#[test]
fn close_query_retains_pending_confirmation_after_switching_documents() {
    let mut f = Fixture::new("# original\n");
    let original = f.document();
    f.select(0);
    f.key("enter");
    f.set_value("# submitted");
    f.cx.update(|w, cx| {
        f.view.update(cx, |v, cx| {
            v.confirm("# submitted".into(), w, cx);
            v.workspace.update(cx, |workspace, cx| {
                workspace.show_document(None, cx).unwrap()
            });
        })
    });
    // Apply only the foreground workspace change, before background edit work.
    f.cx.update(|w, cx| {
        f.view.update(cx, |v, cx| {
            assert_eq!(v.uncommitted_documents(), vec![original.clone()]);
            v.cancel(w, cx);
            assert_eq!(v.uncommitted_documents(), vec![original.clone()]);
        })
    });
    f.draw();
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.uncommitted_documents().is_empty())
    );
    assert!(original.read_with(&f.cx, |d, _| d.snapshot().dirty));
}

struct Tree(PathBuf);
impl Tree {
    fn new(text: &str) -> Self {
        static SERIAL: AtomicUsize = AtomicUsize::new(0);
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = loop {
            let candidate = target.join(format!(
                "t064-source-{time}-{}",
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("test directory: {error}"),
            }
        };
        fs::write(root.join("가짜 원문.csv"), text.as_bytes()).unwrap();
        Self(root)
    }
    fn path(&self) -> PathBuf {
        self.0.join("가짜 원문.csv")
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

struct Root {
    view: Entity<SourceView>,
    other: Entity<TextInput>,
    regions: [FocusRegion; 2],
    focus: FocusHandle,
    appearance: Entity<UiAppearance>,
}
impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        focus_scope("test-root", &self.focus, style)
            .size_full()
            .flex()
            .child(
                self.regions[0]
                    .element("source-region", style, self.view.clone())
                    .flex_1()
                    .h_full(),
            )
            .child(
                self.regions[1]
                    .element("sibling-region", style, self.other.clone())
                    .w(px(220.))
                    .h_full(),
            )
    }
}
struct Fixture {
    view: Entity<SourceView>,
    root: Entity<Root>,
    workspace: Entity<Workspace>,
    cx: VisualTestContext,
    tree: Tree,
}
impl Fixture {
    fn new(text: &str) -> Self {
        let tree = Tree::new(text);
        let mut app = TestAppContext::single();
        app.update(|cx| {
            install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let workspace = app.update(|cx| cx.new(|_| Workspace::default()));
        let model = workspace.clone();
        let window = app.open_window(size(px(1500.), px(1000.)), move |w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let view = create(model, appearance.clone(), w, cx);
            let other =
                cx.new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Content, 0, w, cx));
            Root {
                view,
                other,
                regions: [FocusRegion::new(0, cx), FocusRegion::new(1, cx)],
                focus: cx.focus_handle(),
                appearance,
            }
        });
        let root = window.root(&mut app).unwrap();
        let view = root.read_with(&app, |r, _| r.view.clone());
        let cx = VisualTestContext::from_window(window.into(), &app);
        let mut f = Self {
            view,
            root,
            workspace,
            cx,
            tree,
        };
        f.open(f.tree.path());
        f
    }
    fn open(&mut self, path: PathBuf) {
        self.cx.update(|_, cx| {
            self.workspace
                .update(cx, |w, cx| w.open_path(path, cx))
                .detach()
        });
        self.draw();
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|w, cx| w.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }
    fn with(&mut self, f: impl FnOnce(&mut SourceView, &mut Window, &mut Context<SourceView>)) {
        self.cx
            .update(|w, cx| self.view.update(cx, |v, cx| f(v, w, cx)));
        self.draw();
    }
    fn document(&self) -> Entity<OpenDocument> {
        self.view
            .read_with(&self.cx, |v, _| v.document.clone().unwrap())
    }
    fn snapshot(&self) -> DocumentSnapshot {
        self.document()
            .read_with(&self.cx, |d, _| d.snapshot().clone())
    }
    fn text(&self) -> String {
        self.snapshot().document.source().to_owned()
    }
    fn select(&mut self, index: usize) {
        self.with(|v, w, cx| {
            v.list.update(cx, |l, cx| l.select(index, cx)).unwrap();
            w.focus(&v.list.read(cx).focus_handle(cx), cx);
        });
    }
    fn key(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.draw();
    }
    fn input(&self) -> Entity<TextInput> {
        self.view.read_with(&self.cx, |v, _| v.input.clone())
    }
    fn set_value(&mut self, text: &str) {
        let input = self.input();
        self.cx
            .update(|w, cx| input.update(cx, |i, cx| i.set_value(text, w, cx).unwrap()));
        self.draw();
    }
    fn send(&mut self, command: DocumentCommand) {
        let doc = self.document();
        self.cx.update(|_, cx| drop(doc.read(cx).submit(command)));
        self.draw();
    }
    fn notice(&self) -> String {
        self.view.read_with(&self.cx, |v, _| {
            v.notice
                .as_ref()
                .map_or(String::new(), |n| n.text.to_string())
        })
    }
}

#[test]
fn factory_shares_appearance_and_repaints_list_and_input() {
    use hbs_ui::{
        metrics::FontSize,
        theme::{Theme, ThemeMode, Token},
    };
    let mut f = Fixture::new(&"# fake\n".repeat(100));
    let appearance = f.root.read_with(&f.cx, |r, _| r.appearance.clone());
    assert_eq!(
        f.view.read_with(&f.cx, |v, _| v.appearance.clone()),
        appearance,
        "T103 decision 3: create must retain the window's appearance entity"
    );
    f.cx.update(|_, cx| {
        appearance.update(cx, |a, cx| {
            a.set_mode(ThemeMode::Dark, cx);
            a.set_fonts(FontSize::new(20).unwrap(), FontSize::new(19).unwrap(), cx);
        });
    });
    f.draw();
    f.view.read_with(&f.cx, |v, cx| {
        // T103 acceptance 2: actual list/scrollbar paint uses the shared style.
        let list = v.list.read(cx);
        assert_eq!(list.frame().painted[0].1.size.height, px(40.));
        let bar = list.scrollbar_frame().unwrap();
        assert_eq!(bar.track.size.width, px(10.));
        assert_eq!(
            bar.thumb_background,
            Theme::Dark.color(Token::ScrollbarThumbBackground)
        );
    });
    f.select(0);
    f.key("enter");
    assert_eq!(
        f.input().read_with(&f.cx, |i, _| i.frame().font_size),
        px(19.)
    );
}

#[test]
fn scrollbar_page_keys_move_selection_without_changing_source_commands() {
    let original: String = (0..200).map(|i| format!("# line {i}\n")).collect();
    let mut f = Fixture::new(&original);
    f.select(0);
    let list = f.view.read_with(&f.cx, |v, _| v.list.clone());
    assert!(list.read_with(&f.cx, |l, _| l.scrollbar_frame().is_some()));
    f.key("pagedown");
    let first_page = list.read_with(&f.cx, |l, _| l.selected().unwrap());
    assert!(first_page > 1, "T103 decision 8: one page, not one row");
    assert!(list.read_with(&f.cx, |l, _| l.scrollbar_frame().unwrap().offset > 0.));
    f.key("pagedown");
    assert_eq!(
        list.read_with(&f.cx, |l, _| l.selected()),
        Some(first_page * 2)
    );
    f.key("pageup");
    assert_eq!(list.read_with(&f.cx, |l, _| l.selected()), Some(first_page));
    f.key("pageup");
    assert_eq!(list.read_with(&f.cx, |l, _| l.selected()), Some(0));
    assert_eq!(f.text(), original);
    f.key("down");
    assert_eq!(list.read_with(&f.cx, |l, _| l.selected()), Some(1));
    f.key("alt-up");
    assert!(f.text().starts_with("# line 1\n# line 0\n"));
    f.select(0);
    f.key("alt-down");
    assert_eq!(
        f.text(),
        original,
        "T103 decision 8: line movement is unchanged"
    );
}

#[test]
fn draws_exact_physical_lines_bom_endings_unknown_and_unresolved_kinds() {
    // Decisions 1,5 / DOC-5: even broken and quoted-newline candidates stay visible.
    let text = "\u{feff}# 주석\r\n\nTC#,Sequence,Command,Params,WindowTime,Description\r1,1,UnknownFake,,0,  끝 \r\nbroken\n1,2,Fake,\"open\n# not a comment\nlast";
    let mut f = Fixture::new(text);
    f.draw();
    let records = f.view.read_with(&f.cx, |v, _| v.painted_lines());
    let expected = [
        ("# 주석", "주석"),
        ("", "빈 줄"),
        ("TC#,Sequence,Command,Params,WindowTime,Description", "헤더"),
        ("1,1,UnknownFake,,0,  끝 ", "행"),
        ("broken", "행"),
        ("1,2,Fake,\"open", "미확정 행"),
        ("# not a comment", "미확정 행"),
        ("last", "미확정 행"),
    ];
    assert_eq!(records.len(), expected.len(), "{records:?}");
    for (i, (record, (text, kind))) in records.iter().zip(expected).enumerate() {
        assert_eq!(record.number, i + 1);
        assert_eq!(record.text, text);
        assert_eq!(record.kind, Some(kind));
    }
    assert!(records.iter().any(|r| r.diagnostics > 0));
    assert_eq!(f.text(), text);
}

#[test]
fn fifty_thousand_lines_construct_only_viewport_at_start_middle_end() {
    let mut f = Fixture::new(&"# fake\n".repeat(50_000));
    for index in [0, 25_000, 49_999] {
        f.select(index);
        f.view.read_with(&f.cx, |v, cx| {
            let frame = v.list.read(cx).frame();
            assert!(frame.constructed > 0);
            assert!(frame.constructed <= frame.painted.len() + 4);
            assert!(frame.constructed < 40, "{frame:?}");
            assert!(v.painted_lines().iter().any(|r| r.number == index + 1));
        });
    }
}

#[test]
fn long_line_preview_is_bounded_but_input_keeps_full_value() {
    let text = format!("# {}", "가".repeat(100_000));
    let mut f = Fixture::new(&text);
    let records = f.view.read_with(&f.cx, |v, _| v.painted_lines());
    assert_eq!(records.len(), 1);
    assert!(records[0].limited);
    assert_eq!(records[0].text.chars().count(), lines::PREVIEW_CHARACTERS);
    f.select(0);
    f.key("enter");
    assert_eq!(
        f.input().read_with(&f.cx, |i, _| i.value().to_owned()),
        text
    );
}

#[test]
fn line_confirm_cancel_noop_and_stale_preserve_bytes_and_input() {
    let original = "\u{feff}# before\r\n# old\n# after";
    let mut f = Fixture::new(original);
    f.select(1);
    f.key("enter");
    f.set_value("# 한글😀  ");
    f.key("enter");
    assert_eq!(f.text(), "\u{feff}# before\r\n# 한글😀  \n# after");
    assert!(f.snapshot().dirty);
    f.key("ctrl-z");
    assert_eq!(f.text(), original);
    assert!(!f.snapshot().dirty);
    let stamp = f.snapshot().stamp;
    let events = Rc::new(RefCell::new(0));
    let observed = events.clone();
    let document = f.document();
    let _subscription = f.cx.update(|_, cx| {
        cx.subscribe(&document, move |_, _: &DocumentEvent, _| {
            *observed.borrow_mut() += 1
        })
    });
    f.key("enter enter");
    assert_eq!(f.snapshot().stamp, stamp); // unchanged sends no command, not just changed=false
    assert_eq!(*events.borrow(), 0);
    f.key("enter");
    f.set_value("# cancelled");
    f.key("escape");
    assert_eq!(f.snapshot().stamp, stamp);
    assert_eq!(*events.borrow(), 0);
    f.key("enter");
    f.set_value("# retained");
    f.send(DocumentCommand::Edit {
        base: None,
        edits: vec![Edit::Replace {
            span: Span { start: 3, end: 3 },
            text: "# external\n".into(),
        }],
    });
    let before = f.text();
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.draft.as_ref().unwrap().hidden)
    );
    assert!(f.cx.update(|w, cx| f.view.read(cx).list.read(cx).focus_handle(cx).is_focused(w)));
    f.with(|v, w, cx| v.resume(w, cx));
    f.key("enter");
    assert_eq!(f.text(), before);
    assert!(f.notice().contains("Stale"));
    assert_eq!(
        f.input().read_with(&f.cx, |i, _| i.value().to_owned()),
        "# retained"
    );
}

#[test]
fn externally_removed_nonrow_keeps_draft_and_restores_list_focus() {
    let mut f = Fixture::new("# removed\n# remains\n");
    f.select(0);
    f.key("enter");
    f.set_value("# retained");
    let span = f.snapshot().document.lines()[0].span;
    f.send(DocumentCommand::Edit {
        base: None,
        edits: vec![Edit::Replace {
            span,
            text: String::new(),
        }],
    });
    assert_eq!(f.text(), "# remains\n");
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.draft.as_ref().unwrap().hidden)
    );
    assert!(f.cx.update(|w, cx| f.view.read(cx).list.read(cx).focus_handle(cx).is_focused(w)));
    assert_eq!(
        f.input().read_with(&f.cx, |i, _| i.value().to_owned()),
        "# retained"
    );
    f.with(|v, w, cx| v.resume(w, cx));
    f.key("enter");
    assert!(f.notice().contains("Stale"));
    assert_eq!(f.text(), "# remains\n");
}

#[test]
fn input_context_excludes_document_shortcuts_and_composition_actions() {
    let mut f = Fixture::new("# original\n");
    f.select(0);
    f.key("enter");
    f.set_value("# edited");
    let stamp = f.snapshot().stamp;
    assert!(f.notice().is_empty());
    for key in [
        "ctrl-z",
        "ctrl-y",
        "ctrl-s",
        "ctrl-enter",
        "ctrl-shift-enter",
        "alt-up",
        "alt-down",
        "ctrl-delete",
        "ctrl-shift-r",
    ] {
        f.key(key);
        // T064 v2 decision 8: the input is outside the document key context.
        // A command that runs then refuses the draft would leave a notice even
        // though its document stamp/bytes stayed unchanged (review F2).
        assert!(f.notice().is_empty(), "{key}: {}", f.notice());
        assert_eq!(f.snapshot().stamp, stamp, "{key}");
        assert_eq!(f.text(), "# original\n", "{key}");
        assert!(!f.snapshot().saving, "{key}");
        assert_eq!(
            f.input().read_with(&f.cx, |i, _| i.value().to_owned()),
            "# edited"
        );
    }
    let input = f.input();
    f.cx.update(|w, cx| {
        input.update(cx, |i, cx| {
            i.replace_and_mark_text_in_range(None, "한", Some(1..1), w, cx)
        })
    });
    f.draw();
    f.key("enter escape up down ctrl-s");
    assert_eq!(f.snapshot().stamp, stamp);
    assert!(f.view.read_with(&f.cx, |v, _| v.draft.is_some()));
    assert!(input.read_with(&f.cx, |i, _| i.composition().is_some()));
    f.cx.update(|w, cx| input.update(cx, |i, cx| i.unmark_text(w, cx)));
    f.draw();
    f.key("enter");
    assert!(f.snapshot().dirty);
}

#[test]
fn insert_above_below_empty_eof_choice_and_undo_are_single_transactions() {
    for (source, index, placement, value, expected) in [
        (
            "\u{feff}# one\r\n# two",
            0,
            lines::Placement::Above,
            "# new",
            "\u{feff}# new\r\n# one\r\n# two",
        ),
        (
            "# one\r\n# two",
            1,
            lines::Placement::Below,
            "",
            "# one\r\n# two\r\n\r\n",
        ),
        (
            "# one\r# two\n",
            0,
            lines::Placement::Below,
            "# new",
            "# one\r# new\r# two\n",
        ),
    ] {
        let mut f = Fixture::new(source);
        f.select(index);
        f.with(|v, w, cx| v.begin(Some(placement), w, cx));
        f.set_value(value);
        f.key("enter");
        assert_eq!(f.text(), expected);
        f.key("ctrl-z");
        assert_eq!(f.text(), source);
        assert!(!f.snapshot().can_undo);
    }
    let mut f = Fixture::new("# no newline");
    f.select(0);
    f.key("ctrl-enter enter");
    assert_eq!(f.text(), "# no newline");
    assert!(f.notice().contains("LF"));
    f.with(|v, w, cx| v.choose_ending(LineEnding::CrLf, w, cx));
    f.key("enter");
    assert_eq!(f.text(), "# no newline\r\n\r\n");
    f.key("ctrl-z");
    f.key("ctrl-enter escape");
    assert_eq!(f.text(), "# no newline");
}

#[test]
fn row_delete_move_selection_rejection_and_form_history() {
    let source = format!("{HEADER}1,1,Fake,,0,one\r\n2,1,Fake,,0,two\n");
    let mut f = Fixture::new(&source);
    f.select(1);
    let row = f.snapshot().document.rows()[0].id;
    f.key("alt-down");
    assert_eq!(f.snapshot().document.rows()[1].id, row);
    let selection = f.view.read_with(&f.cx, |v, cx| {
        v.selection
            .as_ref()
            .unwrap()
            .read(cx)
            .selection()
            .cloned()
            .unwrap()
    });
    assert_eq!(selection.target, SelectionTarget::Row(row));
    assert_eq!(selection.presence, Presence::Present);
    f.key("ctrl-z");
    assert_eq!(f.text(), source);
    f.send(DocumentCommand::Edit {
        base: Some(f.snapshot().stamp),
        edits: vec![Edit::SetCell {
            row,
            column: Column::Description,
            value: "form".into(),
        }],
    });
    f.select(1);
    f.key("enter");
    f.set_value("1,1,Fake,,0,source");
    f.key("enter");
    f.key("ctrl-z");
    assert!(f.text().contains(",form\r\n"));
    f.key("ctrl-z");
    assert_eq!(f.text(), source);
    f.select(1);
    f.key("ctrl-delete");
    assert!(!f.text().contains(",one"));
    f.key("ctrl-z");
    assert_eq!(f.text(), source);
    let broken = format!("{HEADER}1,1,Fake,\"open\n# ambiguous\n");
    let mut f = Fixture::new(&broken);
    f.select(1);
    f.key("ctrl-delete");
    assert_eq!(f.text(), broken);
    assert!(f.notice().contains("UnresolvedRowBoundary"));
    f.key("alt-down");
    assert_eq!(f.text(), broken);
    assert!(f.notice().contains("UnresolvedRowBoundary"));
}

#[test]
fn nonrow_moves_and_deletes_keep_bom_mixed_endings_and_one_undo() {
    for (source, index, up, expected) in [
        ("\u{feff}# a\r\n\n# b", 0, false, "\u{feff}\n# a\r\n# b"),
        ("# a\r\n# b", 1, true, "# b\r\n# a\r\n"),
        ("# a\n# b", 0, false, "# b\n# a\n"),
    ] {
        let mut f = Fixture::new(source);
        f.select(index);
        f.with(|v, w, cx| v.row_operation(Some(up), w, cx));
        assert_eq!(f.text(), expected);
        f.key("ctrl-z");
        assert_eq!(f.text(), source);
        assert!(!f.snapshot().can_undo);
        f.select(index);
        f.key("ctrl-delete");
        f.key("ctrl-z");
        assert_eq!(f.text(), source);
    }
}

#[test]
fn save_success_conflict_failure_and_activation_reload_confirmation() {
    let mut f = Fixture::new("# original\n");
    f.select(0);
    f.key("enter");
    f.set_value("# edited");
    f.key("enter");
    // Decision 7 / I9: the test executor can advance without any automatic save.
    f.cx.executor()
        .advance_clock(std::time::Duration::from_secs(600));
    f.draw();
    assert_eq!(fs::read_to_string(f.tree.path()).unwrap(), "# original\n");
    f.key("ctrl-s");
    assert_eq!(fs::read_to_string(f.tree.path()).unwrap(), "# edited\n");
    assert!(!f.snapshot().dirty);
    assert!(f.view.read_with(&f.cx, |v, _| {
        v.last_saves.values().any(|n| n.text.contains("저장됨"))
    }));
    f.key("enter");
    f.set_value("# local");
    f.key("enter");
    fs::write(f.tree.path(), "# external\n").unwrap();
    f.key("ctrl-s");
    assert!(f.snapshot().dirty);
    assert!(f.view.read_with(&f.cx, |v, _| {
        v.last_saves.values().any(|n| n.text.contains("충돌"))
    }));
    let events = Rc::new(RefCell::new(0));
    let count = events.clone();
    let doc = f.document();
    let _subscription = f.cx.update(|_, cx| {
        cx.subscribe(&doc, move |_, e: &DocumentEvent, _| {
            if matches!(e.0.result, OperationResult::Detected(_)) {
                *count.borrow_mut() += 1;
            }
        })
    });
    f.cx.update(|w, _| w.activate_window());
    f.draw();
    *events.borrow_mut() = 0;
    f.cx.deactivate_window();
    f.cx.update(|w, _| w.activate_window());
    f.draw();
    assert_eq!(*events.borrow(), 1);
    f.key("ctrl-shift-r");
    assert!(f.view.read_with(&f.cx, |v, _| v.reload_confirmation));
    assert!(f.text().contains("local"));
    assert!(f.cx.update(|w, cx| f.view.read(cx).buttons[10].is_focused(w)));
    f.with(|v, w, cx| v.dismiss_reload(w, cx));
    assert!(f.cx.update(|w, cx| f.view.read(cx).list.read(cx).focus_handle(cx).is_focused(w)));
    assert!(f.text().contains("local"));
    f.key("ctrl-shift-r");
    f.with(|v, w, cx| v.reload(true, w, cx));
    assert!(f.cx.update(|w, cx| f.view.read(cx).list.read(cx).focus_handle(cx).is_focused(w)));
    assert_eq!(f.text(), "# external\n");
    assert!(!f.snapshot().can_undo);
    f.select(0);
    f.key("enter");
    f.set_value("# cannot save");
    f.key("enter");
    // Win32 share-mode failure, without changing an ACL or requiring extra privileges.
    #[cfg(windows)]
    let _locked = {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(f.tree.path())
            .unwrap()
    };
    f.key("ctrl-s");
    assert!(f.snapshot().dirty);
    assert!(f.view.read_with(&f.cx, |v, _| {
        v.last_saves.values().any(|n| n.text.contains("실패"))
    }));
}

#[test]
fn workspace_switch_empty_error_and_missing_selection_are_visible() {
    let mut f = Fixture::new(&format!("{HEADER}1,1,Fake,,0,x\n"));
    f.select(1);
    let snapshot = f.snapshot();
    let row = snapshot.document.rows()[0].id;
    f.send(DocumentCommand::Edit {
        base: Some(snapshot.stamp),
        edits: vec![Edit::DeleteRow { row }],
    });
    assert!(f.view.read_with(&f.cx, |v, _| v.highlighted.is_none()));
    let second = f.tree.0.join("other.csv");
    fs::write(&second, "# other\n").unwrap();
    f.open(second);
    assert_eq!(f.text(), "# other\n");
    f.open(f.tree.0.join("missing.csv"));
    assert_eq!(f.text(), "# other\n");
    assert!(
        f.workspace
            .read_with(&f.cx, |w, _| w.open_error().is_some())
    );
    let document = f.document();
    let project = f
        .workspace
        .read_with(&f.cx, |w, _| w.project().unwrap().clone());
    f.cx.update(|_, cx| project.update(cx, |p, cx| p.close(&document, cx)));
    f.draw();
    assert!(f.view.read_with(&f.cx, |v, cx| v.snapshot.is_none()
        && v.list.read(cx).count() == 0));
}

#[test]
fn diagnostics_never_use_a_different_stamp_during_preparation() {
    let mut f = Fixture::new(&format!("{HEADER}broken\n"));
    f.select(1);
    let old = f.view.read_with(&f.cx, |v, _| v.prepared.clone().unwrap());
    f.key("enter");
    f.set_value("1,1,Fake,,0,ok");
    f.key("enter");
    // Decision 6: force the asynchronous gap, retaining the old result as an adversary.
    f.with(|v, _, cx| {
        v.prepared = Some(old);
        v.list.update(cx, |l, cx| l.set_count(l.count(), cx));
    });
    assert!(f.view.read_with(&f.cx, |v, _| v.current_index().is_none()));
    assert!(f.view.read_with(&f.cx, |v, _| {
        v.painted_lines()
            .iter()
            .all(|r| r.kind.is_none() && r.diagnostics == 0)
    }));
}

#[test]
fn sibling_input_regions_keep_tab_boundaries_and_hidden_draft_restores_focus() {
    let mut f = Fixture::new(&"# fake\n".repeat(100));
    f.select(0);
    f.key("enter");
    f.set_value("# retained");
    for _ in 0..22 {
        f.key("tab");
        assert!(f.cx.update(|w, cx| {
            f.root.read(cx).regions[0]
                .focus_handle()
                .contains_focused(w, cx)
        }));
    }
    let other = f.root.read_with(&f.cx, |r, _| r.other.clone());
    f.cx.update(|w, cx| w.focus(&other.read(cx).focus_handle(cx), cx));
    f.draw();
    f.key("tab shift-tab");
    assert!(f.cx.update(|w, cx| other.read(cx).focus_handle(cx).is_focused(w)));
    // A list scroll/selection hides the original row without destroying its draft.
    f.with(|v, _, cx| {
        v.list.update(cx, |l, cx| l.select(99, cx)).unwrap();
    });
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.draft.as_ref().unwrap().hidden)
    );
    f.with(|v, w, cx| v.resume(w, cx));
    assert_eq!(
        f.input().read_with(&f.cx, |i, _| i.value().to_owned()),
        "# retained"
    );
}

#[test]
fn pointer_double_click_buttons_and_wheel_preserve_hidden_input_and_focus() {
    use gpui::{
        Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ScrollDelta, ScrollEvent, point,
    };
    let mut f = Fixture::new(&"# fake\n".repeat(100));
    let bounds = f
        .view
        .read_with(&f.cx, |v, cx| v.list.read(cx).frame().painted[0].1);
    let position = bounds.center();
    f.cx.simulate_mouse_move(position, None, Modifiers::none());
    f.cx.simulate_event(MouseDownEvent {
        position,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 2,
        first_mouse: false,
    });
    f.cx.simulate_event(MouseUpEvent {
        position,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 2,
    });
    f.draw();
    assert!(f.view.read_with(&f.cx, |v, _| v.draft.is_some()));
    f.set_value("# retained by wheel");
    let viewport = f
        .view
        .read_with(&f.cx, |v, cx| v.list.read(cx).frame().viewport.unwrap());
    f.cx.simulate_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-2000.))),
        ..Default::default()
    });
    f.draw();
    assert!(
        f.view
            .read_with(&f.cx, |v, _| v.draft.as_ref().unwrap().hidden)
    );
    assert!(f.cx.update(|w, cx| f.view.read(cx).list.read(cx).focus_handle(cx).is_focused(w)));
    let resume = f.cx.debug_bounds("source-button-12").unwrap();
    f.cx.simulate_mouse_move(resume.center(), None, Modifiers::none());
    f.cx.simulate_click(resume.center(), Modifiers::none());
    f.draw();
    assert_eq!(
        f.input().read_with(&f.cx, |i, _| i.value().to_owned()),
        "# retained by wheel"
    );
    let confirm = f.cx.debug_bounds("source-button-10").unwrap();
    f.cx.simulate_mouse_move(confirm.center(), None, Modifiers::none());
    f.cx.simulate_click(confirm.center(), Modifiers::none());
    f.draw();
    assert!(f.text().starts_with("# retained by wheel\n"));
    assert!(f.cx.update(|w, cx| f.view.read(cx).list.read(cx).focus_handle(cx).is_focused(w)));
}

#[test]
fn shared_selection_navigates_to_row_and_nonrow_clears_it() {
    let text = format!("# comment\n{HEADER}1,1,Fake,,0,one\n2,1,Fake,,0,two\n");
    let mut f = Fixture::new(&text);
    let snapshot = f.snapshot();
    let row = snapshot.document.rows()[1].id;
    let selection = f.view.read_with(&f.cx, |v, _| v.selection.clone().unwrap());
    f.cx.update(|_, cx| {
        selection.update(cx, |s, cx| {
            s.select(
                snapshot.stamp,
                snapshot.document,
                SelectionTarget::Row(row),
                cx,
            )
        })
    });
    f.draw();
    assert_eq!(
        f.view.read_with(&f.cx, |v, cx| v.list.read(cx).selected()),
        Some(3)
    );
    assert!(f.view.read_with(&f.cx, |v, _| {
        v.painted_lines()
            .iter()
            .any(|r| r.number == 4 && r.highlighted)
    }));
    f.select(0);
    assert!(selection.read_with(&f.cx, |s, _| s.selection().is_none()));
}

#[test]
fn empty_document_can_insert_first_line_and_reject_multiline_without_changes() {
    let mut f = Fixture::new("\u{feff}");
    f.with(|v, w, cx| v.begin(Some(lines::Placement::Below), w, cx));
    f.with(|v, w, cx| v.choose_ending(LineEnding::Lf, w, cx));
    f.set_value("# first");
    f.key("enter");
    assert_eq!(f.text(), "\u{feff}# first\n");
    f.key("ctrl-z");
    assert_eq!(f.text(), "\u{feff}");
    f.with(|v, w, cx| v.begin(Some(lines::Placement::Above), w, cx));
    f.with(|v, w, cx| v.confirm("bad\ntext".into(), w, cx));
    assert_eq!(f.text(), "\u{feff}");
    assert!(f.notice().contains("줄바꿈"));
}

#[test]
fn compact_layout_keeps_input_visible_inside_normal_source_region() {
    let mut f = Fixture::new("# source\n");
    f.cx.simulate_resize(size(px(900.), px(520.)));
    f.draw();
    f.select(0);
    f.key("enter");
    let input = f.input().read_with(&f.cx, |i, _| i.frame().bounds.unwrap());
    assert!(
        input.top() >= px(0.) && input.bottom() <= px(520.),
        "{input:?}"
    );
    assert!(
        f.view.read_with(&f.cx, |v, cx| v
            .list
            .read(cx)
            .frame()
            .viewport
            .unwrap()
            .size
            .height)
            > px(0.)
    );
}

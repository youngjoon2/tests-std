// All windows and input below belong to GPUI TestPlatform, never the desktop.
#![allow(clippy::unwrap_used, clippy::expect_used)] // Test assertions and isolated fixture IO.
use super::*;
use gpui::{
    AppContext, Modifiers, TestAppContext, TestDispatcher, VisualTestContext, WindowHandle,
};
use hbs_shell::Shell;
use std::{
    cell::{Cell, RefCell},
    fs,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

#[path = "slot_tests.rs"]
mod slot;

struct Tree(PathBuf);
impl Tree {
    fn new() -> Self {
        static SERIAL: AtomicUsize = AtomicUsize::new(0);
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        loop {
            let path = target.join(format!(
                "t073-close-{time}-{}",
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("test tree: {e}"),
            }
        }
    }
    fn file(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, b"").unwrap();
        path
    }
    fn files(&self) -> usize {
        fs::read_dir(&self.0).unwrap().count()
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

struct Fixture {
    cx: VisualTestContext,
    dispatcher: TestDispatcher,
    window: WindowHandle<Shell>,
    workspace: Entity<Workspace>,
    guard: Entity<CloseGuard>,
    quit: Rc<Cell<usize>>,
    tree: Tree,
}
impl Fixture {
    fn new() -> Self {
        let dispatcher = TestDispatcher::new(0);
        let mut app = TestAppContext::build(dispatcher.clone(), None);
        let workspace = app.update(|cx| cx.new(|_| Workspace::default()));
        let quit = Rc::new(Cell::new(0));
        let count = quit.clone();
        let tree = Tree::new();
        let (window, guard) =
            crate::tests::start(&mut app, &tree.0, workspace.clone(), move |_| {
                count.set(count.get() + 1)
            });
        let cx = VisualTestContext::from_window(window.into(), &app);
        let mut fixture = Self {
            cx,
            dispatcher,
            window,
            workspace,
            guard,
            quit,
            tree,
        };
        fixture.draw();
        fixture
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        if !self.closed() {
            self.cx.update(|w, cx| w.draw(cx).clear(cx));
            self.cx.run_until_parked();
        }
    }
    fn closed(&self) -> bool {
        !self.cx.windows().contains(&self.window.into())
    }
    fn open(&mut self, path: PathBuf) -> Entity<OpenDocument> {
        self.cx.update(|_, cx| {
            self.workspace
                .update(cx, |w, cx| w.open_path(path, cx))
                .detach()
        });
        self.draw();
        self.cx
            .read(|cx| self.workspace.read(cx).visible().unwrap().clone())
    }
    fn button(&mut self, selector: &'static str) {
        let bounds = self.cx.debug_bounds(selector).unwrap();
        self.cx.simulate_click(bounds.center(), Modifiers::none());
        self.draw();
    }
    fn draft(&mut self) {
        // An empty CSV needs an explicit line ending choice before its first insert.
        self.button("source-button-4");
        self.button("source-button-12");
        self.cx.simulate_input("# 가짜 편집");
        self.draw();
        assert!(self.cx.debug_bounds("source-input").is_some());
    }
    fn edit(&mut self) {
        self.draft();
        self.cx.simulate_keystrokes("enter");
        self.draw();
        assert!(self.cx.read(|cx| {
            self.workspace
                .read(cx)
                .visible()
                .unwrap()
                .read(cx)
                .snapshot()
                .dirty
        }));
    }
    fn native_close(&mut self) {
        // simulate_close asks the real should-close callback. TestPlatform leaves
        // native removal to its caller, so emulate that only when it permits it.
        if self.cx.simulate_close() {
            self.cx.update(|w, _| w.remove_window());
        }
    }
    fn close(&mut self) {
        self.native_close();
        self.cx.run_until_parked();
    }
    fn answer(&mut self, answer: &str) {
        self.cx.simulate_prompt_answer(answer);
        self.draw();
    }
    fn detail(&self) -> String {
        self.cx.pending_prompt().unwrap().1
    }
    fn submit(&mut self, document: &Entity<OpenDocument>, command: DocumentCommand) {
        self.cx
            .update(|_, cx| drop(document.read(cx).submit(command)));
    }
    fn at_save_start(
        &mut self,
        document: &Entity<OpenDocument>,
        action: impl Fn(&Entity<OpenDocument>, &mut Window, &mut App) + 'static,
    ) -> Rc<RefCell<Vec<&'static str>>> {
        let events = Rc::new(RefCell::new(Vec::new()));
        let recorded = events.clone();
        let window = self.window;
        self.cx.update(|_, cx| {
            cx.subscribe(document, move |document, event: &DocumentEvent, cx| {
                match &event.0.result {
                    OperationResult::Saving => {
                        assert!(recorded.borrow().is_empty(), "duplicate save start");
                        recorded.borrow_mut().push("Saving");
                        // Interface 2, 10.2/10.7: a tick's latest snapshot may
                        // already be Saved. Act inside the ordered event callback
                        // and assert this scenario really precedes completion.
                        assert!(
                            document.read(cx).snapshot().saving,
                            "the save-start action must run before completion"
                        );
                        window
                            .update(cx, |_, window, cx| action(&document, window, cx))
                            .unwrap();
                    }
                    OperationResult::Saved(_) => {
                        assert_eq!(*recorded.borrow(), ["Saving"]);
                        recorded.borrow_mut().push("Saved");
                    }
                    OperationResult::Rejected(error) => panic!("rejected save: {error:?}"),
                    _ => {}
                }
            })
            .detach()
        });
        events
    }

    fn record_prompts(&mut self) -> RecordedPrompts {
        let prompts = RecordedPrompts::default();
        let recorded = prompts.clone();
        self.cx.update(|_, cx| {
            cx.set_prompt_builder(move |_, _, detail, answers, handle, window, cx| {
                let view = cx.new(|cx| PromptProbe(cx.focus_handle()));
                recorded.0.borrow_mut().push(RecordedPrompt {
                    detail: detail.unwrap_or_default().to_owned(),
                    answers: answers.iter().map(|b| b.label().to_string()).collect(),
                    view: view.clone(),
                });
                handle.with_view(view, window, cx)
            })
        });
        prompts
    }
}

struct RecordedPrompt {
    detail: String,
    answers: Vec<String>,
    view: Entity<PromptProbe>,
}

// Saving-event tests call the synchronous answer transition before Saved can
// publish. Keep the original prompt sender alive, so replacing that prompt does
// not also deliver a canceled asynchronous answer. Native prompt/answer wiring
// is covered by the other tests; result acknowledgements use real PromptResponse.
#[derive(Clone, Default)]
struct RecordedPrompts(Rc<RefCell<Vec<RecordedPrompt>>>);

impl RecordedPrompts {
    fn detail(&self) -> String {
        self.0.borrow().last().unwrap().detail.clone()
    }

    fn answer(&self, answer: &str, f: &mut Fixture) {
        let (view, index) = {
            let prompts = self.0.borrow();
            let prompt = prompts.last().unwrap();
            (
                prompt.view.clone(),
                prompt.answers.iter().position(|b| b == answer).unwrap(),
            )
        };
        f.cx.update(|_, cx| {
            view.update(cx, |_, cx| cx.emit(gpui::PromptResponse(index)));
        });
        f.draw();
    }
}

#[test]
fn empty_and_clean_workspaces_close_without_prompt_and_quit_once() {
    for open in [false, true] {
        let mut f = Fixture::new();
        if open {
            f.open(f.tree.file("가짜.csv"));
        }
        f.close();
        assert!(f.closed());
        assert!(!f.cx.has_pending_prompt());
        assert_eq!(f.quit.get(), 1);
    }
}

#[test]
fn dirty_cancel_discard_and_save_preserve_their_disk_contracts() {
    for answer in [CANCEL, DISCARD, SAVE] {
        let mut f = Fixture::new();
        let path = f.tree.file("가짜 원문.csv");
        let document = f.open(path.clone());
        f.edit();
        f.close();
        assert!(!f.closed());
        assert_eq!(f.quit.get(), 0);
        assert!(f.detail().contains("가짜 원문.csv"));
        f.answer(answer);
        assert_eq!(f.closed(), answer != CANCEL);
        assert_eq!(f.quit.get(), usize::from(answer != CANCEL));
        assert_eq!(
            fs::read(&path).unwrap(),
            if answer == SAVE {
                "# 가짜 편집\n".as_bytes()
            } else {
                b""
            }
        );
        assert_eq!(f.tree.files(), 1);
        assert_eq!(
            document.read_with(&f.cx, |d, _| d.snapshot().dirty),
            answer != SAVE
        );
    }
}

#[test]
fn hidden_document_is_included_and_repeated_close_has_one_prompt() {
    let mut f = Fixture::new();
    let first = f.open(f.tree.file("가짜 숨김.csv"));
    f.edit();
    f.open(f.tree.file("가짜 보임.csv"));
    f.close();
    assert!(f.detail().contains("가짜 숨김.csv"));
    assert!(!f.detail().contains("가짜 보임.csv"));
    f.close();
    f.answer(CANCEL);
    assert!(!f.cx.has_pending_prompt());
    assert!(!f.closed());
    assert!(first.read_with(&f.cx, |d, _| d.snapshot().dirty));
}

#[test]
fn menu_exit_uses_the_same_confirmation_and_last_window_quit() {
    let mut f = Fixture::new();
    let path = f.tree.file("가짜.csv");
    f.open(path.clone());
    f.edit();
    f.cx.simulate_keystrokes("ctrl-alt-m");
    f.draw();
    f.cx.simulate_keystrokes("end enter");
    f.draw();
    assert!(f.cx.has_pending_prompt());
    assert_eq!(f.quit.get(), 0);
    f.answer(DISCARD);
    assert!(f.closed());
    assert_eq!(f.quit.get(), 1);
    assert_eq!(fs::read(path).unwrap(), b"");
}

#[test]
fn read_only_and_external_conflict_keep_window_and_original_bytes() {
    for read_only in [true, false] {
        let mut f = Fixture::new();
        let path = f.tree.file("가짜 실패.csv");
        if read_only {
            let mut permissions = fs::metadata(&path).unwrap().permissions();
            permissions.set_readonly(true);
            fs::set_permissions(&path, permissions).unwrap();
        }
        let document = f.open(path.clone());
        f.edit();
        if !read_only {
            fs::write(&path, b"# external\n").unwrap();
        }
        f.close();
        f.answer(SAVE);
        assert!(!f.closed());
        let detail = f.detail();
        assert!(detail.contains("가짜 실패.csv"), "{detail}");
        assert!(
            detail.contains(if read_only {
                "ReadOnly"
            } else {
                "바깥 변경"
            }),
            "{detail}"
        );
        assert!(document.read_with(&f.cx, |d, _| d.snapshot().dirty));
        assert_eq!(
            fs::read(&path).unwrap(),
            if read_only {
                b"".as_slice()
            } else {
                b"# external\n"
            }
        );
        f.answer("확인");
        f.submit(&document, DocumentCommand::DetectChange);
        f.draw();
        f.close();
        assert!(f.detail().contains("마지막 저장"));
        f.answer(CANCEL);
        // Restore the exact permissions saved from the test directory's normal file.
        if read_only {
            let writable = f.tree.file("가짜 속성.csv");
            fs::set_permissions(&path, fs::metadata(writable).unwrap().permissions()).unwrap();
        }
        assert_eq!(f.quit.get(), 0);
    }
}

#[test]
fn discard_waits_for_inflight_save_and_does_not_leave_temporary_files() {
    let mut f = Fixture::new();
    let path = f.tree.file("가짜 저장중.csv");
    let document = f.open(path.clone());
    f.edit();
    let prompts = f.record_prompts();
    let guard = f.guard.clone();
    let quit = f.quit.clone();
    let events = f.at_save_start(&document, move |document, window, cx| {
        guard.update(cx, |guard, cx| {
            assert!(!guard.request(window, cx));
            assert!(prompts.detail().contains("저장 중"));
            guard.answer(Some(DISCARD), window, cx);
            assert!(matches!(&guard.phase, Phase::Waiting(closing)
                if !closing.save && closing.pending.contains(&document.entity_id())));
            assert!(document.read(cx).snapshot().saving);
            assert_eq!(quit.get(), 0);
            assert!(!guard.request(window, cx));
            assert_eq!(prompts.0.borrow().len(), 1);
        });
    });
    f.submit(&document, DocumentCommand::Save);
    f.cx.run_until_parked();
    assert_eq!(*events.borrow(), ["Saving", "Saved"]);
    assert!(f.closed());
    assert_eq!(f.quit.get(), 1);
    assert_eq!(fs::read(path).unwrap(), "# 가짜 편집\n".as_bytes());
    assert_eq!(f.tree.files(), 1);
}

#[test]
fn save_all_sends_once_per_dirty_document_and_reuses_inflight_save() {
    let mut f = Fixture::new();
    let first = f.open(f.tree.file("가짜 첫째.csv"));
    f.edit();
    let second = f.open(f.tree.file("가짜 둘째.csv"));
    f.edit();
    let prompts = f.record_prompts();
    let guard = f.guard.clone();
    let second_id = second.entity_id();
    let first_events = f.at_save_start(&first, move |first, window, cx| {
        guard.update(cx, |guard, cx| {
            assert!(!guard.request(window, cx));
            assert!(prompts.detail().contains("저장 중"));
            guard.answer(Some(SAVE), window, cx);
            assert!(matches!(&guard.phase, Phase::Waiting(closing)
                if closing.save && closing.pending.len() == 2
                    && closing.pending.contains(&first.entity_id())
                    && closing.pending.contains(&second_id)));
            assert!(first.read(cx).snapshot().saving);
        });
    });
    let second_events = f.at_save_start(&second, |_, _, _| {});
    f.submit(&first, DocumentCommand::Save);
    f.cx.run_until_parked();
    assert!(f.closed());
    assert_eq!(f.quit.get(), 1);
    assert_eq!(*first_events.borrow(), ["Saving", "Saved"]);
    assert_eq!(*second_events.borrow(), ["Saving", "Saved"]);
    for document in [&first, &second] {
        let path = document.read_with(&f.cx, |d, _| d.snapshot().disk.path().to_owned());
        assert_eq!(fs::read(path).unwrap(), "# 가짜 편집\n".as_bytes());
    }
    assert_eq!(f.tree.files(), 2);
}

#[test]
fn discard_reports_inflight_failure_before_closing_on_acknowledgement() {
    let mut f = Fixture::new();
    let path = f.tree.file("가짜 실패중.csv");
    let document = f.open(path.clone());
    f.edit();
    fs::write(&path, b"# external\n").unwrap();
    let prompts = f.record_prompts();
    let guard = f.guard.clone();
    let events = f.at_save_start(&document, move |document, window, cx| {
        guard.update(cx, |guard, cx| {
            assert!(!guard.request(window, cx));
            guard.answer(Some(DISCARD), window, cx);
            assert!(matches!(&guard.phase, Phase::Waiting(closing)
                if !closing.save && closing.pending.contains(&document.entity_id())));
            assert!(document.read(cx).snapshot().saving);
        });
    });
    f.submit(&document, DocumentCommand::Save);
    f.draw();
    assert_eq!(*events.borrow(), ["Saving", "Saved"]);
    assert!(!f.closed());
    assert_eq!(f.quit.get(), 0);
    assert_eq!(prompts.0.borrow().len(), 2);
    assert!(prompts.detail().contains("바깥 변경"));
    assert!(prompts.detail().contains("가짜 실패중.csv"));
    prompts.answer("확인", &mut f);
    assert!(f.closed());
    assert_eq!(f.quit.get(), 1);
    assert_eq!(fs::read(path).unwrap(), b"# external\n");
    assert_eq!(f.tree.files(), 1);
}

#[test]
fn discard_reports_save_failure_completed_while_confirmation_is_open() {
    let mut f = Fixture::new();
    let path = f.tree.file("가짜 확인중 실패.csv");
    let document = f.open(path.clone());
    f.edit();
    fs::write(&path, b"# external\n").unwrap();
    let prompts = f.record_prompts();
    let recorded = prompts.clone();
    let guard = f.guard.clone();
    let events = f.at_save_start(&document, move |document, window, cx| {
        guard.update(cx, |guard, cx| {
            assert!(!guard.request(window, cx));
            assert!(recorded.detail().contains("저장 중"));
            assert!(matches!(&guard.phase, Phase::Confirming { saving, .. }
                if saving.contains(&document.entity_id())));
        });
    });
    f.submit(&document, DocumentCommand::Save);
    // Let the save fail while the user is still reading the confirmation.
    // The completed failure must survive both collecting and choosing discard.
    f.cx.run_until_parked();
    assert_eq!(*events.borrow(), ["Saving", "Saved"]);
    assert!(document.read_with(&f.cx, |d, _| {
        !d.snapshot().saving
            && d.snapshot().dirty
            && d.last_operation().is_some_and(|receipt| {
                matches!(
                    receipt.result,
                    OperationResult::Saved(Err(SaveError::Conflict { .. }))
                )
            })
    }));
    assert_eq!(prompts.0.borrow().len(), 1);
    assert!(prompts.detail().contains("저장 중"));
    assert!(!f.closed());
    assert_eq!(f.quit.get(), 0);

    prompts.answer(DISCARD, &mut f);
    assert!(!f.closed(), "the save failure needs acknowledgement first");
    assert_eq!(f.quit.get(), 0);
    assert_eq!(prompts.0.borrow().len(), 2);
    assert!(prompts.detail().contains("가짜 확인중 실패.csv"));
    assert!(prompts.detail().contains("바깥 변경"));
    prompts.answer("확인", &mut f);
    assert!(f.closed());
    assert_eq!(f.quit.get(), 1);
    assert_eq!(fs::read(path).unwrap(), b"# external\n");
    assert_eq!(f.tree.files(), 1);
}

#[test]
fn discard_of_uncommitted_input_does_not_write_or_confirm_it() {
    let mut f = Fixture::new();
    let path = f.tree.file("가짜 미확정.csv");
    let document = f.open(path.clone());
    f.draft();
    f.close();
    assert!(f.detail().contains(DRAFT));
    assert!(f.detail().contains("가짜 미확정.csv"));
    f.answer(DISCARD);
    assert!(f.closed());
    assert_eq!(
        document.read_with(&f.cx, |d, _| d.snapshot().document.source().to_owned()),
        ""
    );
    assert_eq!(fs::read(path).unwrap(), b"");
    assert_eq!(f.tree.files(), 1);
}

// A custom TEST renderer lets us release the sender of a real GPUI prompt
// receiver. Native TestPlatform retains its sender until a button is answered.
struct PromptProbe(gpui::FocusHandle);
impl gpui::EventEmitter<gpui::PromptResponse> for PromptProbe {}
impl gpui::Focusable for PromptProbe {
    fn focus_handle(&self, _: &App) -> gpui::FocusHandle {
        self.0.clone()
    }
}
impl gpui::Render for PromptProbe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        gpui::div()
    }
}

#[test]
fn uncommitted_draft_actual_close_prompt_omits_save_button() {
    use std::cell::RefCell;
    let mut f = Fixture::new();
    let path = f.tree.file("가짜 입력 단추.csv");
    let document = f.open(path.clone());
    f.draft();
    let prompts = Rc::new(RefCell::new(Vec::new()));
    let recorded = prompts.clone();
    f.cx.update(|_, cx| {
        cx.set_prompt_builder(move |_, _, _, answers, handle, w, cx| {
            let view = cx.new(|cx| PromptProbe(cx.focus_handle()));
            recorded
                .borrow_mut()
                .push((answers.to_vec(), view.downgrade()));
            handle.with_view(view, w, cx)
        })
    });
    f.native_close();
    let probe = {
        let prompts = prompts.borrow();
        assert_eq!(prompts.len(), 1);
        let (buttons, probe) = &prompts[0];
        assert_eq!(
            buttons
                .iter()
                .map(|button| button.label().to_string())
                .collect::<Vec<_>>(),
            [CANCEL, DISCARD]
        );
        assert!(matches!(buttons[0], PromptButton::Cancel(_)));
        probe.upgrade().unwrap()
    };
    f.cx.update(|_, cx| probe.update(cx, |_, cx| cx.emit(gpui::PromptResponse(0))));
    f.draw();
    assert!(!f.closed());
    assert_eq!(f.quit.get(), 0);
    assert!(f.cx.debug_bounds("source-input").is_some());
    assert!(!document.read_with(&f.cx, |d, _| d.snapshot().dirty));
    assert_eq!(fs::read(path).unwrap(), b"");
    f.cx.update(|_, cx| cx.reset_prompt_builder());
}

#[test]
fn closed_prompt_channel_cancels_and_actual_prompt_has_safe_button_kinds() {
    use std::cell::RefCell;
    let mut f = Fixture::new();
    let path = f.tree.file("가짜 무응답.csv");
    let document = f.open(path.clone());
    f.edit();
    let probes = Rc::new(RefCell::new(Vec::new()));
    let buttons = Rc::new(RefCell::new(Vec::new()));
    let (recorded_probes, recorded_buttons) = (probes.clone(), buttons.clone());
    f.cx.update(|_, cx| {
        cx.set_prompt_builder(move |_, _, _, answers, handle, w, cx| {
            recorded_buttons.borrow_mut().push(answers.to_vec());
            let view = cx.new(|cx| PromptProbe(cx.focus_handle()));
            recorded_probes.borrow_mut().push(view.downgrade());
            handle.with_view(view, w, cx)
        })
    });
    f.native_close();
    assert!(matches!(buttons.borrow()[0][0], PromptButton::Ok(_)));
    assert!(matches!(buttons.borrow()[0][2], PromptButton::Cancel(_)));
    assert_eq!(
        buttons.borrow()[0]
            .iter()
            .map(|b| b.label().to_string())
            .collect::<Vec<_>>(),
        [SAVE, DISCARD, CANCEL]
    );
    // Replace the test-rendered dialog: the first prompt view is released and
    // its sender is dropped without sending any index to the receiver.
    let replacement = f.cx.update(|w, cx| {
        w.prompt(
            PromptLevel::Info,
            "시험 대화",
            None,
            &[PromptButton::cancel(CANCEL)],
            cx,
        )
    });
    f.cx.run_until_parked();
    assert!(probes.borrow()[0].upgrade().is_none());
    assert!(
        f.guard
            .read_with(&f.cx, |g, _| matches!(g.phase, Phase::Idle))
    );
    assert!(!f.closed());
    assert_eq!(f.quit.get(), 0);
    assert_eq!(fs::read(path).unwrap(), b"");
    assert!(document.read_with(&f.cx, |d, _| d.snapshot().dirty));
    let probe = probes.borrow()[1].upgrade().unwrap();
    f.cx.update(|_, cx| probe.update(cx, |_, cx| cx.emit(gpui::PromptResponse(0))));
    drop(replacement);
    f.cx.update(|_, cx| cx.reset_prompt_builder());
    f.close();
    assert!(
        f.cx.has_pending_prompt(),
        "a canceled close can be requested again"
    );
    f.answer(CANCEL);
}

#[test]
fn new_edit_during_save_keeps_the_window_and_reports_unsaved_changes() {
    let mut f = Fixture::new();
    let document = f.open(f.tree.file("가짜 새편집.csv"));
    f.edit();
    let changed_during_save = Rc::new(Cell::new(false));
    let recorded = changed_during_save.clone();
    f.cx.update(|_, cx| {
        cx.subscribe(&document, move |_, event: &DocumentEvent, _| {
            if matches!(event.0.result, OperationResult::Saved(Ok(_))) {
                recorded.set(event.0.source != event.0.current);
            }
        })
        .detach()
    });
    f.close();
    f.cx.simulate_prompt_answer(SAVE);
    // Stop just after the close choice submits Save, before the queued worker
    // runs. Submit Undo behind Save; the worker captures Save before applying it.
    // Waiting for snapshot.saving alone could miss coalesced publications.
    while f
        .guard
        .read_with(&f.cx, |g, _| matches!(g.phase, Phase::Confirming { .. }))
    {
        assert!(f.dispatcher.tick(false));
    }
    assert!(
        f.guard
            .read_with(&f.cx, |g, _| matches!(g.phase, Phase::Waiting(_)))
    );
    f.submit(&document, DocumentCommand::Undo);
    f.cx.run_until_parked();
    assert!(
        changed_during_save.get(),
        "the edit must precede save completion"
    );
    assert!(!f.closed());
    assert!(f.detail().contains("새 미저장"));
    assert!(document.read_with(&f.cx, |d, _| d.snapshot().dirty));
    f.answer("확인");
    assert!(!f.closed());
    assert!(!f.cx.has_pending_prompt());
    assert_eq!(f.quit.get(), 0);
}

#[test]
fn uncommitted_draft_cancel_preserves_text_and_discard_writes_nothing() {
    let mut f = Fixture::new();
    let path = f.tree.file("가짜 입력.csv");
    let document = f.open(path.clone());
    f.draft();
    f.close();
    assert!(f.detail().contains(DRAFT));
    assert!(f.detail().contains("가짜 입력.csv"));
    f.answer(CANCEL);
    assert!(f.cx.debug_bounds("source-input").is_some());
    assert!(!document.read_with(&f.cx, |d, _| d.snapshot().dirty));
    // Confirmation after cancel must preserve the original draft text.
    f.cx.simulate_keystrokes("enter");
    f.draw();
    assert_eq!(
        document.read_with(&f.cx, |d, _| d.snapshot().document.source().to_owned()),
        "# 가짜 편집\n"
    );
    f.close();
    f.answer(DISCARD);
    assert!(f.closed());
    assert_eq!(fs::read(path).unwrap(), b"");
    assert_eq!(f.tree.files(), 1);
}

#[test]
fn buttons_have_safe_defaults_and_cancel_kind() {
    let buttons = close_buttons(false);
    assert_eq!(
        buttons
            .iter()
            .map(|b| b.label().as_ref())
            .collect::<Vec<_>>(),
        [SAVE, DISCARD, CANCEL]
    );
    assert!(matches!(buttons[0], PromptButton::Ok(_)));
    assert!(matches!(buttons[2], PromptButton::Cancel(_)));
    let buttons = close_buttons(true);
    assert_eq!(
        buttons
            .iter()
            .map(|b| b.label().as_ref())
            .collect::<Vec<_>>(),
        [CANCEL, DISCARD]
    );
    assert!(matches!(buttons[0], PromptButton::Cancel(_)));
}

#[test]
fn duplicate_names_show_folders_and_long_lists_show_omitted_count() {
    let paths = [
        PathBuf::from("fake-a/same.csv"),
        PathBuf::from("fake-b/same.csv"),
        PathBuf::from("fake-c/unique.csv"),
    ];
    assert_eq!(document_label(&paths[0], &paths), "fake-a/same.csv");
    assert_eq!(document_label(&paths[1], &paths), "fake-b/same.csv");
    assert_eq!(document_label(&paths[2], &paths), "unique.csv");
    let rows: Vec<_> = (0..DOCUMENT_LIMIT + 2)
        .map(|i| format!("가짜 {i}.csv"))
        .collect();
    let text = limited_lines(&rows);
    assert!(text.contains(&rows[DOCUMENT_LIMIT - 1]));
    assert!(!text.contains(&rows[DOCUMENT_LIMIT]));
    assert!(text.ends_with("외 2개"));
}

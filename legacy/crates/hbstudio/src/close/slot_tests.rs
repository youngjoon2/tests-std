//! Close policy through the registered slot view on GPUI TestPlatform only.
use super::*;
use gpui::{Focusable, KeyDownEvent, Keystroke, PlatformInput, point, px, size};
use hbs_project::slots::SlotPreviewStatus;
use hbs_shell::Region;
use hbs_view_slot::PreviewPhase;

const ORIGINAL: &str =
    "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeAction,,100,original\n";
const INPUT: &str = "가짜 슬롯 입력";

impl Fixture {
    fn center_panel(&mut self, slot: bool) {
        // Center and Bottom both have a tab bar. Locate the center region's
        // tab strip from the shell's submitted geometry, never its shared ID.
        let (region, font) = self.cx.read(|cx| {
            let shell = self.window.read(cx).unwrap();
            let font = cx
                .global::<crate::assembly::Studio>()
                .views
                .appearance
                .as_ref()
                .unwrap()
                .read(cx)
                .snapshot()
                .metrics
                .ui_font_size();
            (shell.frame().regions[Region::Center.index()].unwrap(), font)
        });
        self.cx.simulate_click(
            point(px(region.x + font * 3.), px(region.y + font)),
            Modifiers::none(),
        );
        self.cx
            .simulate_keystrokes(if slot { "home right" } else { "home" });
        self.draw();
        assert_eq!(
            self.cx
                .read(|cx| self.window.read(cx).unwrap().frame().active_panels
                    [Region::Center.index()]
                .clone()),
            Some(if slot { "slot" } else { "source" }.into())
        );
    }

    fn slot(&self) -> Entity<SlotPanel> {
        self.guard
            .read_with(&self.cx, |guard, _| guard.slot.clone().unwrap())
    }

    fn slot_draft(&mut self) -> (PathBuf, Entity<OpenDocument>) {
        let path = self.tree.file("가짜 슬롯.csv");
        fs::write(&path, ORIGINAL).unwrap();
        let document = self.open(path.clone());
        self.cx.simulate_resize(size(px(1440.), px(1000.)));
        self.cx.update(|window, _| window.activate_window());
        self.draw();
        self.center_panel(true);
        let slot = self.slot();
        self.cx.update(|window, cx| {
            window.focus(&slot.read(cx).focus_handle(cx), cx);
        });
        self.draw();
        self.cx.simulate_keystrokes("home down down ctrl-f2");
        self.draw();
        assert!(slot.read_with(&self.cx, |panel, _| panel.editing_frame().input.is_some()));
        self.cx.simulate_keystrokes("ctrl-a");
        self.cx.simulate_input(INPUT);
        self.draw();
        assert_eq!(
            slot.read_with(&self.cx, |panel, _| panel.uncommitted_documents()),
            std::slice::from_ref(&document)
        );
        (path, document)
    }

    fn menu_close(&mut self) {
        self.cx.simulate_keystrokes("ctrl-alt-m");
        self.draw();
        self.cx.simulate_keystrokes("end enter");
        self.draw();
    }

    fn assert_slot_prompt(&self, prompts: &RecordedPrompts) {
        let recorded = prompts.0.borrow();
        let prompt = recorded.last().unwrap();
        assert_eq!(prompt.answers, [CANCEL, DISCARD]);
        assert!(prompt.detail.contains(DRAFT), "{}", prompt.detail);
        assert_eq!(prompt.detail.matches("가짜 슬롯.csv").count(), 1);
        assert!(prompt.detail.contains("확정 전 입력·미반영 미리보기"));
        assert!(!self.closed());
        assert_eq!(self.quit.get(), 0);
    }
}

#[test]
fn slot_draft_native_and_menu_close_preserve_cancel_and_discard_without_writes() {
    for menu in [false, true] {
        let mut f = Fixture::new();
        let (path, document) = f.slot_draft();
        let slot = f.slot();
        let prompts = f.record_prompts();
        if menu {
            f.menu_close();
        } else {
            f.close();
        }
        f.assert_slot_prompt(&prompts);
        prompts.answer(CANCEL, &mut f);
        assert!(!f.closed());
        assert!(slot.read_with(&f.cx, |panel, _| panel.editing_frame().input.is_some()));
        // Confirming after cancel proves the original text survived the dialog.
        f.button("slot-confirm-label");
        assert_eq!(
            slot.read_with(&f.cx, |panel, _| panel.preview_phase()),
            PreviewPhase::Ready
        );
        document.read_with(&f.cx, |document, _| {
            let SlotPreviewStatus::Ready(preview) = &document.slot_preview().unwrap().status else {
                panic!("confirmed draft must produce a ready preview");
            };
            assert_eq!(preview.cells()[0].after_value.as_deref(), Ok(INPUT));
            assert_eq!(document.snapshot().document.source(), ORIGINAL);
            assert!(!document.snapshot().dirty);
        });
        f.close();
        f.assert_slot_prompt(&prompts);
        prompts.answer(DISCARD, &mut f);
        assert!(f.closed());
        assert_eq!(f.quit.get(), 1);
        assert_eq!(fs::read(&path).unwrap(), ORIGINAL.as_bytes());
        assert_eq!(f.tree.files(), 1);
    }
}

#[test]
fn slot_draft_discard_never_confirms_or_writes_input() {
    let mut f = Fixture::new();
    let (path, document) = f.slot_draft();
    let prompts = f.record_prompts();
    f.close();
    f.assert_slot_prompt(&prompts);
    prompts.answer(DISCARD, &mut f);
    assert!(f.closed());
    assert_eq!(fs::read(path).unwrap(), ORIGINAL.as_bytes());
    document.read_with(&f.cx, |document, _| {
        assert_eq!(document.snapshot().document.source(), ORIGINAL);
        assert!(!document.snapshot().dirty);
        assert!(document.slot_preview().is_none());
    });
}

#[test]
fn slot_ready_preview_cancel_keeps_preview_and_menu_discard_keeps_file() {
    let mut f = Fixture::new();
    let (path, document) = f.slot_draft();
    let slot = f.slot();
    f.cx.simulate_keystrokes("enter");
    f.draw();
    assert_eq!(
        slot.read_with(&f.cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Ready
    );
    let preview = document.read_with(&f.cx, |document, _| {
        document.slot_preview().unwrap().id.clone()
    });
    let prompts = f.record_prompts();
    f.menu_close();
    f.assert_slot_prompt(&prompts);
    prompts.answer(CANCEL, &mut f);
    assert_eq!(
        slot.read_with(&f.cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Ready
    );
    assert_eq!(
        document.read_with(&f.cx, |document, _| document
            .slot_preview()
            .unwrap()
            .id
            .clone()),
        preview
    );
    assert_eq!(
        slot.read_with(&f.cx, |panel, _| panel.uncommitted_documents()),
        std::slice::from_ref(&document)
    );
    f.menu_close();
    f.assert_slot_prompt(&prompts);
    prompts.answer(DISCARD, &mut f);
    assert!(f.closed());
    assert_eq!(fs::read(path).unwrap(), ORIGINAL.as_bytes());
    assert_eq!(
        document.read_with(&f.cx, |document, _| document
            .snapshot()
            .document
            .source()
            .to_owned()),
        ORIGINAL
    );
}

#[test]
fn slot_calculating_preview_is_guarded_before_background_completion() {
    let mut f = Fixture::new();
    let (path, document) = f.slot_draft();
    let slot = f.slot();
    let prompts = f.record_prompts();
    // Dispatch just the test event. Do not tick the executor before requesting
    // close: the model publishes Calculating synchronously (interface 2 §14.2).
    f.cx.update(|window, cx| {
        window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: Keystroke::parse("enter").unwrap(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
    });
    assert_eq!(
        slot.read_with(&f.cx, |panel, _| panel.preview_phase()),
        PreviewPhase::Calculating
    );
    f.native_close();
    f.assert_slot_prompt(&prompts);
    prompts.answer(DISCARD, &mut f);
    assert!(f.closed());
    assert_eq!(fs::read(path).unwrap(), ORIGINAL.as_bytes());
    assert_eq!(
        document.read_with(&f.cx, |document, _| document
            .snapshot()
            .document
            .source()
            .to_owned()),
        ORIGINAL
    );
}

#[test]
fn source_and_slot_drafts_for_one_document_have_one_close_row() {
    let mut f = Fixture::new();
    let (path, document) = f.slot_draft();
    f.center_panel(false);
    // SourceView mirrors the public shared row selection. It does not expose
    // a Focusable handle; selecting the row makes its insertion button usable.
    f.cx.update(|_, cx| {
        let selection = f
            .workspace
            .read(cx)
            .project()
            .unwrap()
            .read(cx)
            .selection()
            .clone();
        let snapshot = document.read(cx).snapshot();
        let stamp = snapshot.stamp.clone();
        let source = snapshot.document.clone();
        let target = hbs_project::selection::SelectionTarget::Row(source.rows()[0].id);
        selection.update(cx, |selection, cx| {
            selection.select(stamp, source, target, cx)
        });
    });
    f.draw();
    f.button("source-button-4");
    f.cx.simulate_input("# 가짜 원문 입력");
    f.draw();
    f.guard.read_with(&f.cx, |guard, cx| {
        assert_eq!(
            guard
                .source
                .as_ref()
                .unwrap()
                .read(cx)
                .uncommitted_documents(),
            std::slice::from_ref(&document)
        );
        assert_eq!(
            guard
                .slot
                .as_ref()
                .unwrap()
                .read(cx)
                .uncommitted_documents(),
            std::slice::from_ref(&document)
        );
        assert_eq!(guard.drafts(cx), std::slice::from_ref(&document));
    });
    let prompts = f.record_prompts();
    f.close();
    f.assert_slot_prompt(&prompts);
    prompts.answer(CANCEL, &mut f);
    assert!(f.cx.debug_bounds("source-input").is_some());
    f.close();
    prompts.answer(DISCARD, &mut f);
    assert!(f.closed());
    assert_eq!(fs::read(path).unwrap(), ORIGINAL.as_bytes());
}

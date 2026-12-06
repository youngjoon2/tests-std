//! One test per function of the shell that contract 46 delivers working (marked `real` in S1-CG plan 3.6).
//!
//! Only what stays true when package S1-G2 fills the stubs is tested here: values, errors,
//! registration, the accessors of a shell that has opened nothing, the keymap and the
//! deferred menu callbacks. The functions of contract 48 are in `contract48` (S2-CGa row 2),
//! those of contract 55 in `contract55` (S3-CGa row a0).

mod contract48;
mod contract55;

use crate::support::{ShellHarness, ShellSlot, TestView};
use gpui::{Keystroke, SharedString, TestAppContext};
use hbs_shell::{
    Availability, Command, CommandContext, DocumentTab, KEYMAP, OneLine, Panel, Region,
    RegistrationError, Registry, SHELL_COMMANDS, ShellAction, ShellError, TabError, TabEvent,
    TabId, TabInfo, unsaved_confirm_message_in,
};
use hbs_ui::UiLanguage;
use std::{cell::Cell, collections::HashSet, rc::Rc};

fn tab_id(text: &str) -> TabId {
    TabId::new(SharedString::from(text.to_owned())).unwrap()
}

// --- keymap ---------------------------------------------------------------------------

/// Contract change KEY-C (`hbs_shell.md` KEY-C 2, 3): the shell's default keys, built by
/// `key_binding` from `default_decls` with the locked binding, are each bound once in their
/// context: the rows of `KEYMAP` in `Shell` (the make-safe row in `Shell` and in `HbsSettings`,
/// the locked binding) and the zoom keys in `Shell` and in `HbsSettings`; the declarations end with
/// the test format key and the debugger's six in `Shell`. The commands of a registrant run as
/// `RunCommand`. Catches a
/// default lost or bound twice, a context that is not the declared one, and an action of the
/// wrong owner.
#[gpui::test]
fn the_default_keys_bind_each_key_once_in_its_window_contexts(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::support::bind_shell_keys(cx);
        let keymap = cx.key_bindings();
        let keymap = keymap.borrow();
        let own = |name: &str| format!("hbs_shell::{name}");
        let command = own("RunCommand");
        let mut expected: Vec<(&str, String, &str)> = Vec::new();
        for (key, action) in KEYMAP {
            let name = match action {
                ShellAction::NextRegion => own("NextRegion"),
                ShellAction::PreviousRegion => own("PreviousRegion"),
                ShellAction::OpenMenu => own("OpenMenu"),
                ShellAction::TogglePalette => own("TogglePalette"),
                ShellAction::SaveTab => own("SaveTab"),
                ShellAction::CloseTab => own("CloseTab"),
                ShellAction::NextTab => own("NextTab"),
                ShellAction::PreviousTab => own("PreviousTab"),
                ShellAction::ToggleFileFinder => own("ToggleFileFinder"),
                ShellAction::MakeSafe => own("MakeSafe"),
                _ => command.clone(),
            };
            if action == ShellAction::MakeSafe {
                expected.push((key, name.clone(), "HbsSettings"));
            }
            expected.push((key, name, "Shell"));
        }
        for (key, action) in [
            ("ctrl-=", "ZoomIn"),
            ("ctrl-shift-=", "ZoomIn"),
            ("ctrl--", "ZoomOut"),
            ("ctrl-0", "ResetZoom"),
        ] {
            expected.push((key, own(action), "Shell"));
            expected.push((key, own(action), "HbsSettings"));
        }
        assert_eq!(keymap.bindings().len(), expected.len());
        for (key, action, context) in expected {
            let wanted = Keystroke::parse(key).unwrap();
            let bound: Vec<_> = keymap
                .bindings()
                .filter(|binding| {
                    binding
                        .keystrokes()
                        .iter()
                        .map(|keystroke| keystroke.inner())
                        .eq([&wanted])
                        && binding.predicate().map(|p| p.to_string()).as_deref() == Some(context)
                })
                .collect();
            assert_eq!(bound.len(), 1, "{key} in {context}");
            assert_eq!(bound[0].action().name(), action, "{key}");
        }
        let id = |text: &str| hbs_keymap::ActionId::new(text).unwrap();
        let decls = hbs_shell::default_decls(&id("test.review"), &id("test.switch")).unwrap();
        let tail: Vec<(&str, &str)> = decls[decls.len() - 7..]
            .iter()
            .map(|decl| (decl.keys.as_str(), decl.action.as_str()))
            .collect();
        let mut wanted = vec![(hbs_shell::TEST_FORMAT_KEY, "test.switch")];
        // Package UXR-RUN (contract change UXR-C2): `f5` is the key of F5's action, not of
        // `디버그: 계속`.
        wanted.extend(hbs_shell::DEBUG_COMMANDS.map(|(key, command, _)| {
            if command == hbs_shell::DEBUG_COMMANDS[0].1 {
                (key, hbs_shell::DEBUG_START_OR_CONTINUE)
            } else {
                (key, command)
            }
        }));
        assert_eq!(tail, wanted);
        assert!(decls.iter().all(|decl| !decl.fixed));
        assert!(
            decls
                .iter()
                .any(|decl| decl.keys == "ctrl-shift-r" && decl.action.as_str() == "test.review")
        );
    });
}
// --- values -----------------------------------------------------------------------------

#[test]
fn a_tab_id_is_any_text_that_is_not_blank() {
    for blank in ["", " ", "\t\n", "\u{3000}"] {
        assert_eq!(TabId::new(blank), None, "{blank:?}");
    }
    let id = tab_id("문서 1 / 경로가 아닌 글");
    assert_eq!(id.as_str(), "문서 1 / 경로가 아닌 글");
    assert_eq!(tab_id(" a "), tab_id(" a "));
    assert_ne!(tab_id("a"), tab_id("A"));
    let distinct: HashSet<_> = [tab_id("a"), tab_id("a"), tab_id("b")]
        .into_iter()
        .collect();
    assert_eq!(distinct.len(), 2);
}

#[test]
fn tab_info_command_context_and_availability_are_plain_values() {
    let info = TabInfo {
        id: tab_id("doc-1"),
        title: "벤치 시험 1.hbt".into(),
        dirty: true,
    };
    assert_eq!(info.clone(), info);
    assert_ne!(
        TabInfo {
            dirty: false,
            ..info.clone()
        },
        info
    );
    let context = CommandContext {
        active_tab: Some(tab_id("doc-1")),
        ..Default::default()
    };
    assert_ne!(
        context,
        CommandContext {
            active_tab: None,
            ..Default::default()
        }
    );
    assert_ne!(
        Availability::Available,
        Availability::Unavailable(one_line("이유"))
    );
}

fn one_line(text: &'static str) -> OneLine {
    OneLine::new(text).unwrap()
}

#[test]
fn one_line_refuses_blank_text_and_every_line_break() {
    for refused in [
        "", " ", "\t", "\u{3000}", "a\nb", "a\rb", "a\r\nb", "이유\n", "\n이유",
    ] {
        assert_eq!(OneLine::new(refused), None, "{refused:?}");
    }
    let kept = one_line(" 사본을 둘 폴더 없음 ");
    assert_eq!(kept.as_str(), " 사본을 둘 폴더 없음 ");
    assert_eq!(one_line("a\tb").as_str(), "a\tb");
    assert_ne!(one_line("a"), one_line("A"));
}

#[test]
fn every_error_has_its_own_message() {
    // The stage stubs are left out: package S1-G2 removes them, and their text is checked
    // in the modules `tabs` and `palette`, which that package rewrites.
    let registration_errors = [
        RegistrationError::EmptyName,
        RegistrationError::DuplicateId("doc.reload".into()),
        RegistrationError::StatusCapacity,
        RegistrationError::InvalidTitle,
    ]
    .map(|error| error.to_string());
    for lang in [UiLanguage::English, UiLanguage::Korean] {
        let tab_errors = [
            TabError::UnknownTab(tab_id("doc-1")),
            TabError::DuplicateId(tab_id("doc-1")),
            TabError::InvalidTitle,
            TabError::OverlayOpen,
        ]
        .map(|error| error.text_in(lang));
        let shell_errors = [
            ShellError::OverlayOpen,
            ShellError::UnknownCommand("doc.reload".into()),
            ShellError::Unavailable {
                id: "doc.reload".into(),
                reason: one_line("읽을 파일 없음"),
            },
        ]
        .map(|error| error.text_in(lang));
        for texts in [&tab_errors[..], &shell_errors[..], &registration_errors[..]] {
            let distinct: HashSet<_> = texts.iter().collect();
            assert_eq!(distinct.len(), texts.len(), "{texts:?}");
            assert!(texts.iter().all(|text| !text.is_empty()));
        }
        assert!(tab_errors[0].contains("doc-1") && tab_errors[1].contains("doc-1"));
        assert!(shell_errors[1].contains("doc.reload"));
        let unavailable = lang.label(
            "doc.reload: Unavailable (읽을 파일 없음)",
            "doc.reload: 쓸 수 없음(읽을 파일 없음)",
        );
        assert_eq!(shell_errors[2], unavailable);
    }
}

#[test]
fn the_title_error_names_the_tooltip_line_as_well() {
    // The lead's answer f to row 3: the first tooltip line of a tab follows the one-line rule
    // of its title and is refused with the same error, so the error's text names both.
    let text = TabError::InvalidTitle.text_in(UiLanguage::Korean);
    assert!(text.contains("제목"), "{text}");
    assert!(text.contains("툴팁 첫 줄"), "{text}");
}

#[test]
fn the_confirmation_message_names_the_title_as_given() {
    assert_eq!(
        unsaved_confirm_message_in(UiLanguage::Korean, "벤치 시험 1.hbt"),
        "'벤치 시험 1.hbt'의 변경 내용을 저장할까요?"
    );
    assert_eq!(
        unsaved_confirm_message_in(UiLanguage::Korean, "a'b"),
        "'a'b'의 변경 내용을 저장할까요?"
    );
}

#[gpui::test]
fn a_document_tab_keeps_its_view_alive_until_it_is_dropped(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let view = h.cx.update(|_, cx| TestView::new("문서", cx));
    let weak = view.downgrade();
    let tab = h.cx.update(|_, cx| {
        DocumentTab::new(tab_id("doc-1"), "벤치 시험 1.hbt", view, cx)
            .tooltip("견본 폴더 / 벤치 시험 1.hbt")
            .dirty(true)
    });
    h.cx.run_until_parked();
    assert!(weak.upgrade().is_some());
    drop(tab);
    h.cx.run_until_parked();
    assert!(weak.upgrade().is_none());
}

// --- commands and registration ------------------------------------------------------

/// A command whose run and check count their calls.
fn counted(
    id: &'static str,
    title: &'static str,
    runs: &Rc<Cell<usize>>,
    checks: &Rc<Cell<usize>>,
) -> Command {
    let runs = runs.clone();
    let checks = checks.clone();
    Command::new(id, title, move |_, _, _| runs.set(runs.get() + 1)).available_when(move |_, _| {
        checks.set(checks.get() + 1);
        Availability::Available
    })
}

#[test]
fn building_and_registering_a_command_calls_neither_run_nor_check() {
    let (runs, checks) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let mut registry = Registry::default();
    registry
        .add_command(
            counted("doc.reload", "문서: 다시 읽기", &runs, &checks)
                .description(one_line("디스크의 내용으로 다시 읽습니다")),
        )
        .unwrap();
    registry
        .add_command(Command::new(
            "view.zoom_in",
            "보기: 글꼴 키우기",
            |_, _, _| {},
        ))
        .unwrap();
    assert_eq!((runs.get(), checks.get()), (0, 0));
}

#[test]
fn add_command_refuses_a_blank_id_a_title_that_is_not_one_line_and_every_id_that_is_taken() {
    let mut registry = Registry::default();
    let none = |id: &'static str, title: &'static str| Command::new(id, title, |_, _, _| {});
    // The id is checked first: a blank id with a blank title is `EmptyName`.
    for (id, title) in [
        ("", "문서: 다시 읽기"),
        ("  ", "문서: 다시 읽기"),
        ("", " "),
    ] {
        assert_eq!(
            registry.add_command(none(id, title)),
            Err(RegistrationError::EmptyName),
            "{id:?} {title:?}"
        );
    }
    for title in ["", " ", "\u{3000}", "문서: 다시\n읽기", "문서: 다시 읽기\r"] {
        assert_eq!(
            registry.add_command(none("doc.reload", title)),
            Err(RegistrationError::InvalidTitle),
            "{title:?}"
        );
    }
    // The title is checked before the id is looked up: a shell id with a bad title.
    assert_eq!(
        registry.add_command(none(SHELL_COMMANDS[0].0, "a\nb")),
        Err(RegistrationError::InvalidTitle)
    );
    registry
        .add_command(none("doc.reload", "문서: 다시 읽기"))
        .unwrap();
    assert_eq!(
        registry.add_command(none("doc.reload", "문서: 다른 제목")),
        Err(RegistrationError::DuplicateId("doc.reload".into()))
    );
    for (id, title) in SHELL_COMMANDS {
        assert_eq!(
            registry.add_command(none(id, title.korean)),
            Err(RegistrationError::DuplicateId(id.into())),
            "{id}"
        );
    }
    // The same title under another id is a second command; panels have their own ids.
    registry
        .add_command(none("doc.reload_again", "문서: 다시 읽기"))
        .unwrap();
    registry
        .add_panel(Panel::new("doc.reload", "패널", Region::Left, |_, cx| {
            TestView::new("패널", cx)
        }))
        .unwrap();
}

// --- a shell that opened nothing ----------------------------------------------------

#[gpui::test]
fn a_new_shell_has_no_tab_no_overlay_and_runs_no_command(cx: &mut TestAppContext) {
    let (runs, checks) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let registered = (runs.clone(), checks.clone());
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        registry
            .add_panel(Panel::new("primary", "기본", Region::Center, |_, cx| {
                TestView::new("기본", cx)
            }))
            .unwrap();
        registry
            .add_command(counted(
                "doc.reload",
                "문서: 다시 읽기",
                &registered.0,
                &registered.1,
            ))
            .unwrap();
    });
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    h.draw();
    h.read(|shell, _| {
        assert!(shell.tabs().is_empty());
        assert_eq!(shell.active_tab(), None);
        assert_eq!(shell.overlay(), None);
        assert!(shell.palette().is_none());
        assert!(shell.confirmation().is_none());
    });
    let frame = h.frame();
    assert!(frame.tabs.is_empty());
    assert_eq!(frame.active_tab, None);
    assert_eq!(frame.overlay, None);
    assert_eq!(
        frame.active_panels[Region::Center.index()].as_deref(),
        Some("primary")
    );
    assert!(events.take().is_empty());
    assert_eq!((runs.get(), checks.get()), (0, 0));
}

// --- menu callbacks (GD-30) ---------------------------------------------------------

#[gpui::test]
fn a_menu_callback_runs_after_the_shell_update_and_may_update_the_shell(cx: &mut TestAppContext) {
    let slot = ShellSlot::default();
    let calls = Rc::new(Cell::new(0));
    let (menu_slot, menu_calls) = (slot.clone(), calls.clone());
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        registry
            .add_menu("왼쪽 닫기", move |window, cx| {
                menu_calls.set(menu_calls.get() + 1);
                // Inside the shell's own update this would panic: the entity is leased.
                menu_slot.update(cx, |shell, cx| {
                    shell.set_open(Region::Left, false, window, cx)
                });
            })
            .unwrap();
    });
    slot.fill(&h);
    assert!(h.read(|shell, _| shell.state()).regions[Region::Left.index()].open);
    for key in ["ctrl-alt-m", "escape", "enter", "enter"] {
        h.keys(key);
    }
    assert_eq!(calls.get(), 1);
    assert!(!h.read(|shell, _| shell.state()).regions[Region::Left.index()].open);
}

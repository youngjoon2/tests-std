//! Package FU-GB: the shell's keys that run the command a registrant binds to them
//! (`Command::bound_to`, `CommandKey`). The shell holds no command id of the registrant's: the
//! key finds its command by the binding, and so does the palette row's key.

use std::{cell::Cell, rc::Rc};

use gpui::TestAppContext;
use hbs_shell::{
    Availability, Command, CommandKey, OneLine, RegistrationError, Registry, ShellOverlay,
};
use hbs_ui::UiLanguage;

use crate::support::ShellHarness;
use crate::tabs::open;

/// The two keys, the binding each runs and the key's words in the palette, written by hand
/// (`ctrl-shift-r` of `KEYMAP`, `TEST_FORMAT_KEY`).
const BOUND: [(&str, CommandKey, &str); 2] = [
    ("ctrl-shift-r", CommandKey::OpenReview, "Ctrl+Shift+R"),
    ("ctrl-alt-v", CommandKey::SwitchTestFormat, "Ctrl+Alt+V"),
];

/// The ids the keys ran before package FU-GB: a command registered under one of them and bound
/// to nothing is no command of the keys.
const OLD_IDS: [&str; 2] = ["hbstudio.panel.review", "hbstudio.test.switch-format"];

/// A shell whose registry binds `example.review` and `example.switch` to the two keys and
/// registers the old ids unbound, each counting its runs (the bound two, then the old two);
/// `available` decides the bound commands' checks. The debugger's keys (`TEST_FORMAT_KEY`) are
/// installed, as the assembly installs them.
fn with_bound(cx: &mut TestAppContext, available: bool) -> (ShellHarness, Rc<[Cell<usize>; 4]>) {
    cx.update(hbs_shell::install_debug_keymap);
    let runs: Rc<[Cell<usize>; 4]> = Rc::new(Default::default());
    let counted = runs.clone();
    let h = ShellHarness::new(cx, None, move |registry: &mut Registry, _| {
        let bound = [
            ("example.review", "검토: 변경 열기", CommandKey::OpenReview),
            (
                "example.switch",
                "테스트 형식 전환",
                CommandKey::SwitchTestFormat,
            ),
        ];
        for (index, (id, title, key)) in bound.into_iter().enumerate() {
            let counted = counted.clone();
            registry
                .add_command(
                    Command::new(id, title, move |_, _, _| {
                        counted[index].set(counted[index].get() + 1)
                    })
                    .available_when(move |_, _| {
                        if available {
                            Availability::Available
                        } else {
                            Availability::Unavailable(OneLine::new("탭 없음").unwrap())
                        }
                    })
                    .bound_to(key),
                )
                .unwrap();
        }
        for (index, id) in OLD_IDS.into_iter().enumerate() {
            let counted = counted.clone();
            registry
                .add_command(Command::new(
                    id,
                    format!("옛 명령 {index}"),
                    move |_, _, _| counted[2 + index].set(counted[2 + index].get() + 1),
                ))
                .unwrap();
        }
    });
    (h, runs)
}

fn counts(runs: &[Cell<usize>; 4]) -> [usize; 4] {
    [runs[0].get(), runs[1].get(), runs[2].get(), runs[3].get()]
}

/// Catches a key that runs a command by an id the shell holds (the old ids are registered and
/// run nothing), a key that runs another key's command or runs it twice, and a key that is not
/// taken. Focus is in a document tab's view, as while a test is edited.
#[gpui::test]
fn each_key_runs_the_command_bound_to_it_once(cx: &mut TestAppContext) {
    let (mut h, runs) = with_bound(cx, true);
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let mut expected = [0; 4];
    for (index, (key, _, _)) in BOUND.into_iter().enumerate() {
        assert!(!h.key(key), "{key} is taken");
        expected[index] += 1;
        assert_eq!(counts(&runs), expected, "{key}");
        assert_eq!(h.read(|shell, _| shell.overlay()), None, "{key}");
        assert!(h.is_focused(&doc.focus), "{key}");
    }
}

/// Catches a bound key that runs its command while it cannot run or while the palette is shown,
/// and a key that runs a command by an id when none is bound to it.
#[gpui::test]
fn a_key_runs_nothing_while_its_command_cannot_run_or_the_palette_is_shown(
    cx: &mut TestAppContext,
) {
    let (mut h, runs) = with_bound(cx, false);
    open(&mut h, "doc-1", "시험.hbt", false);
    for (key, _, _) in BOUND {
        assert!(!h.key(key), "{key}");
    }
    assert_eq!(counts(&runs), [0; 4]);

    let mut cx2 = cx.new_app();
    let (mut h, runs) = with_bound(&mut cx2, true);
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    for (key, _, _) in BOUND {
        h.key(key);
    }
    assert_eq!(counts(&runs), [0; 4]);
    assert_eq!(
        h.read(|shell, _| shell.overlay()),
        Some(ShellOverlay::Palette)
    );
}

/// Catches a key with no command bound to it that runs a command by an old id: with only the
/// old ids registered, both keys are taken and run nothing.
#[gpui::test]
fn a_key_with_no_command_bound_runs_nothing(cx: &mut TestAppContext) {
    cx.update(hbs_shell::install_debug_keymap);
    let ran = Rc::new(Cell::new(0));
    let counted = ran.clone();
    let mut h = ShellHarness::new(cx, None, move |registry: &mut Registry, _| {
        for id in OLD_IDS {
            let counted = counted.clone();
            registry
                .add_command(Command::new(id, "옛 명령", move |_, _, _| {
                    counted.set(counted.get() + 1)
                }))
                .unwrap();
        }
    });
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    for (key, _, _) in BOUND {
        assert!(!h.key(key), "{key}");
        assert!(h.is_focused(&doc.focus), "{key}");
    }
    assert_eq!(ran.get(), 0);
}

/// Catches a palette row of a bound command without its key, with another key's, and a key
/// shown on an old id's row that no key runs.
#[gpui::test]
fn the_palette_shows_the_key_a_command_is_bound_to(cx: &mut TestAppContext) {
    let (mut h, _) = with_bound(cx, true);
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    h.focus(&doc.focus);
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    let picker = h.read(|shell, _| shell.palette()).unwrap();
    let hints = h.read(|_, cx| {
        picker
            .read(cx)
            .items()
            .iter()
            .map(|item| {
                (
                    item.id.to_string(),
                    item.hint.as_ref().map(|hint| hint.to_string()),
                )
            })
            .collect::<Vec<_>>()
    });
    let hint = |id: &str| {
        hints
            .iter()
            .find(|(row, _)| row == id)
            .unwrap_or_else(|| panic!("no row {id}: {hints:?}"))
            .1
            .clone()
    };
    for ((_, _, words), id) in BOUND.into_iter().zip(["example.review", "example.switch"]) {
        assert_eq!(hint(id).as_deref(), Some(words), "{id}");
    }
    for id in OLD_IDS {
        assert_eq!(hint(id), None, "{id}");
    }
}

/// Catches two commands bound to one key taken (which would run is hidden), a refusal that
/// names another command, a refusal of a command bound to the other key or to none, and the
/// id checked after the key. The words name the refused command in both languages.
#[test]
fn a_second_command_bound_to_one_key_is_refused() {
    let none = |id: &'static str| Command::new(id, "명령: 하나", |_, _, _| {});
    let mut registry = Registry::default();
    registry
        .add_command(none("a.first").bound_to(CommandKey::OpenReview))
        .unwrap();
    assert_eq!(
        registry.add_command(none("a.second").bound_to(CommandKey::OpenReview)),
        Err(RegistrationError::DuplicateKey("a.second".into()))
    );
    // A taken id is still `DuplicateId`, also when its key is taken too.
    assert_eq!(
        registry.add_command(none("a.first").bound_to(CommandKey::OpenReview)),
        Err(RegistrationError::DuplicateId("a.first".into()))
    );
    registry
        .add_command(none("a.third").bound_to(CommandKey::SwitchTestFormat))
        .unwrap();
    registry.add_command(none("a.fourth")).unwrap();
    registry.add_command(none("a.fifth")).unwrap();
    let refused = RegistrationError::DuplicateKey("a.second".into());
    assert_eq!(
        refused.text_in(UiLanguage::English),
        "shell key already bound to another command: a.second"
    );
    assert_eq!(
        refused.text_in(UiLanguage::Korean),
        "셸 키가 이미 다른 명령에 묶임: a.second"
    );
    assert_eq!(refused.to_string(), refused.text_in(UiLanguage::English));
}

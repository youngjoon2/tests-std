//! Contract change KEY-C, the shell's part (`hbs_shell.md` KEY-C 9; package KEY-G1): a key of a
//! command runs it as the palette does, the keys the screen shows are the registered table's,
//! and the pending-key item follows gpui's wait (its clock is the test executor's, no sleep).
//! Also the conformance of the key names with gpui's keystrokes (`hbs_keymap.md` 3.1).

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{Keystroke, OperatingSystem, TestAppContext};
use hbs_keymap::{KEY_NAMES, KeyContext, KeySequence, Modifiers};
use hbs_shell::{Availability, Command, KeyWait, OneLine, Registry};
use hbs_ui::UiLanguage;

use crate::support::{ShellHarness, default_key, free_command, key_table};

/// The test commands: a chord whose prefix has no binding, a prefix with a binding and its
/// longer chord, and a command that cannot run.
const CHORD: &str = "test.chord.run";
const PREFIX: &str = "test.prefix.run";
const LONG: &str = "test.prefix.long";
const OFF: &str = "test.off.run";

/// A shell with the four test commands registered (each counting its runs; `OFF` never
/// available) and the table of the shell's defaults with `ctrl-k ctrl-r` → `CHORD`, `ctrl-j`
/// → `PREFIX`, `ctrl-j ctrl-l` → `LONG` and `ctrl-alt-o` → `OFF`, registered and shown.
fn keyed(cx: &mut TestAppContext) -> (ShellHarness, Rc<[Cell<usize>; 4]>) {
    let runs: Rc<[Cell<usize>; 4]> = Rc::new(Default::default());
    let counted = runs.clone();
    let mut h = ShellHarness::new(cx, None, move |registry: &mut Registry, _| {
        for (index, id) in [CHORD, PREFIX, LONG, OFF].into_iter().enumerate() {
            let counted = counted.clone();
            let command = Command::new(id, format!("시험: {id}"), move |_, _, _| {
                counted[index].set(counted[index].get() + 1)
            });
            let command = if id == OFF {
                command.available_when(|_, _| {
                    Availability::Unavailable(OneLine::new("시험 이유").unwrap())
                })
            } else {
                command
            };
            registry.add_command(command).unwrap();
        }
    });
    let keys = key_table(
        [CHORD, PREFIX, LONG, OFF].map(free_command).to_vec(),
        vec![
            default_key("ctrl-k ctrl-r", CHORD, KeyContext::Shell),
            default_key("ctrl-j", PREFIX, KeyContext::Shell),
            default_key("ctrl-j ctrl-l", LONG, KeyContext::Shell),
            default_key("ctrl-alt-o", OFF, KeyContext::Shell),
        ],
    );
    h.apply_keys(keys);
    (h, runs)
}

fn counts(runs: &[Cell<usize>; 4]) -> [usize; 4] {
    std::array::from_fn(|i| runs[i].get())
}

fn wait(h: &mut ShellHarness) -> KeyWait {
    h.read(|shell, _| shell.key_wait().clone())
}

/// KEY-C 3 and 9: a key of a command runs it once, deferred as the palette does; the key of a
/// command that cannot run runs nothing, and no key of a command runs while an overlay is shown.
/// Catches a key that runs its command twice or past its check, and a key that acts under the
/// palette.
#[gpui::test]
fn a_command_key_runs_it_once_as_the_palette_does(cx: &mut TestAppContext) {
    let (mut h, runs) = keyed(cx);
    h.key("ctrl-alt-o");
    assert_eq!(
        counts(&runs),
        [0, 0, 0, 0],
        "an unavailable command does not run"
    );
    h.keys("ctrl-k ctrl-r");
    assert_eq!(counts(&runs), [1, 0, 0, 0]);
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    h.keys("ctrl-k ctrl-r");
    assert_eq!(counts(&runs), [1, 0, 0, 0], "nothing runs under an overlay");
}

/// KEY-C 6 (`hbs_keymap.md` 9.4): after the first key of a chord whose prefix has no binding
/// the item says `다음 키 대기: Ctrl+K` and lists what may complete it, with no wait's line;
/// the second key runs the chord once and the item clears. Catches an item that stays, misses
/// a continuation or counts a wait the prefix does not have.
#[gpui::test]
fn a_chord_waits_lists_its_continuations_and_runs_once(cx: &mut TestAppContext) {
    let (mut h, runs) = keyed(cx);
    h.key("ctrl-k");
    let shown = wait(&mut h);
    assert_eq!(
        shown.text_in(UiLanguage::Korean).as_deref(),
        Some("다음 키 대기: Ctrl+K")
    );
    let tooltip = shown.tooltip_in(UiLanguage::English).unwrap();
    assert_eq!(tooltip, format!("Ctrl+K Ctrl+R · {CHORD} · Shell"));
    assert_eq!(counts(&runs), [0, 0, 0, 0]);
    h.key("ctrl-r");
    assert_eq!(counts(&runs), [1, 0, 0, 0]);
    assert_eq!(wait(&mut h), KeyWait::Idle);
}

/// KEY-C 6: a key that continues no binding runs nothing of the chord and the item says
/// `묶인 동작 없음: Ctrl+K Ctrl+Q` until the next key, which clears it. Catches a missed chord
/// shown as idle, and an item cleared by a timer instead of the next key.
#[gpui::test]
fn a_key_that_continues_no_binding_is_said_until_the_next_key(cx: &mut TestAppContext) {
    let (mut h, runs) = keyed(cx);
    h.key("ctrl-k");
    h.key("ctrl-q");
    assert_eq!(counts(&runs), [0, 0, 0, 0]);
    assert_eq!(
        wait(&mut h).text_in(UiLanguage::Korean).as_deref(),
        Some("묶인 동작 없음: Ctrl+K Ctrl+Q")
    );
    h.cx.executor().advance_clock(Duration::from_secs(5));
    h.draw();
    assert!(
        matches!(wait(&mut h), KeyWait::Unbound { .. }),
        "no timer clears it"
    );
    h.key("f2");
    assert_eq!(wait(&mut h), KeyWait::Idle);
}

/// KEY-C 6 with a bound prefix: the item names what runs after the wait; before the clock
/// passes one second nothing runs, after it the prefix's command runs once and the item clears;
/// the long chord typed in time runs once and the prefix does not. Catches a prefix that runs at
/// once, twice, or with its chord.
#[gpui::test]
fn a_bound_prefix_runs_after_the_wait_and_the_item_says_so(cx: &mut TestAppContext) {
    let (mut h, runs) = keyed(cx);
    h.key("ctrl-j");
    let tooltip = wait(&mut h).tooltip_in(UiLanguage::Korean).unwrap();
    assert!(
        tooltip.ends_with(&format!("대기 1초 뒤 {PREFIX}")),
        "{tooltip}"
    );
    h.cx.executor().advance_clock(Duration::from_millis(900));
    h.draw();
    assert_eq!(counts(&runs), [0, 0, 0, 0]);
    h.cx.executor().advance_clock(Duration::from_millis(200));
    h.draw();
    assert_eq!(counts(&runs), [0, 1, 0, 0]);
    assert_eq!(wait(&mut h), KeyWait::Idle);
    h.key("ctrl-j");
    h.key("ctrl-l");
    h.cx.executor().advance_clock(Duration::from_secs(2));
    h.draw();
    assert_eq!(counts(&runs), [0, 1, 1, 0]);
}

/// KEY-C 5 (`hbs_keymap.md` 9.3): the palette's rows show the registered table's key of their
/// command, and nothing else: a command the table does not bind has no key, a default the table
/// was given without has an empty place, the shell's tab commands show theirs. Catches a key
/// shown from a table apart from the bindings (the removed `Command::key`).
#[gpui::test]
fn the_shown_keys_are_the_registered_tables(cx: &mut TestAppContext) {
    let (mut h, _) = keyed(cx);
    let shown = |h: &mut ShellHarness, id: &str| h.read(|shell, _| shell.shown_key(id));
    assert_eq!(shown(&mut h, CHORD).as_deref(), Some("Ctrl+K Ctrl+R"));
    assert_eq!(
        shown(&mut h, hbs_shell::COMMAND_TAB_SAVE).as_deref(),
        Some("Ctrl+S")
    );
    assert_eq!(shown(&mut h, hbs_shell::RUN_START).as_deref(), Some("F4"));
    // A table without the chord: its command shows no key.
    let keys = key_table(
        [CHORD, PREFIX, LONG, OFF].map(free_command).to_vec(),
        Vec::new(),
    );
    h.apply_keys(keys);
    assert_eq!(shown(&mut h, CHORD), None);
    h.keys("ctrl-k ctrl-r");
    assert_eq!(shown(&mut h, hbs_shell::RUN_START).as_deref(), Some("F4"));
}

/// `hbs_keymap.md` 3.1 (KEY-G1's conformance): every name of `KEY_NAMES` with each of the eight
/// combinations of the three modifiers, in the canonical spelling, is read by gpui as the same
/// modifiers and key, and back; and no two canonical keystrokes are the same gpui keystroke.
/// Catches a key name gpui spells otherwise (`pagedown`, `-`, `menu`) and a modifier order that
/// changes the meaning.
#[test]
fn every_key_name_is_one_gpui_keystroke_with_the_same_meaning() {
    let mut seen = std::collections::HashMap::new();
    for name in KEY_NAMES {
        for bits in 0..8u8 {
            let modifiers = Modifiers {
                ctrl: bits & 1 != 0,
                shift: bits & 2 != 0,
                alt: bits & 4 != 0,
            };
            let Some(stroke) = hbs_keymap::Keystroke::new(modifiers, name) else {
                panic!("{name} is a key name");
            };
            let Some(sequence) = KeySequence::from_strokes(vec![stroke]) else {
                panic!("one stroke is a sequence");
            };
            let canonical = sequence.canonical();
            let parsed = Keystroke::parse_with_os(&canonical, OperatingSystem::Windows)
                .unwrap_or_else(|error| panic!("{canonical}: {error}"));
            assert_eq!(parsed.key, name, "{canonical}");
            assert_eq!(
                (
                    parsed.modifiers.control,
                    parsed.modifiers.shift,
                    parsed.modifiers.alt,
                    parsed.modifiers.platform,
                    parsed.modifiers.function
                ),
                (modifiers.ctrl, modifiers.shift, modifiers.alt, false, false),
                "{canonical}"
            );
            assert_eq!(
                hbs_shell::gpui_sequence(std::slice::from_ref(&parsed)),
                Some(sequence.clone()),
                "{canonical}"
            );
            if let Some(other) =
                seen.insert(parsed.unparse(OperatingSystem::Windows), canonical.clone())
            {
                panic!("{canonical} and {other} are one gpui keystroke");
            }
        }
    }
    assert_eq!(seen.len(), KEY_NAMES.len() * 8);
}

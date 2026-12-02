// NoAction/keymap API usage: https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/{keymap.rs,keymap/binding.rs,platform/keystroke.rs} (Apache-2.0).
// See ../NOTICE.md. T058 v2 decision 10 requires application bindings FIRST.
//! The kit's input protection and the one way the app's key bindings change (contract change
//! KEY-C 1 and 2, `hbs_ui.md`; package KEY-G1): [`replace_key_bindings`] clears every binding,
//! binds the app's in the given order and builds the protection anew over them, in one call.
use crate::editor::{EDITOR_CONTEXT, EDITOR_KEYMAP, LANGUAGE_KEYMAP};
use gpui::{App, KeyBinding, NoAction, SharedString};
use std::collections::BTreeSet;

pub const TEXT_INPUT_CONTEXT: &str = "HbsTextInput";
pub const TEXT_INPUT_COMPOSING_CONTEXT: &str = "HbsTextInput && composing";
pub const TEXT_AREA_CONTEXT: &str = "HbsTextArea";
/// The keys a text area holds as its own beyond [`EDIT_KEYS`] (`hbs_keymap.md` 10: a binding of
/// them in `Shell` is shadowed inside a text area; the key editor says so, package KEY-G2).
pub const AREA_EDIT_KEYS: [&str; 5] = [
    "shift-enter",
    "ctrl-home",
    "ctrl-end",
    "ctrl-shift-home",
    "ctrl-shift-end",
];
/// The keys a text field holds as its own (`NoAction` in `HbsTextInput`): a binding of them in
/// `Shell` is shadowed inside a text field (`hbs_keymap.md` 10; the key editor says so, package
/// KEY-G2).
pub const EDIT_KEYS: [&str; 24] = [
    "enter",
    "escape",
    "left",
    "right",
    "up",
    "down",
    "home",
    "end",
    "backspace",
    "delete",
    "shift-left",
    "shift-right",
    "shift-up",
    "shift-down",
    "shift-home",
    "shift-end",
    "ctrl-a",
    "ctrl-c",
    "ctrl-x",
    "ctrl-v",
    "tab",
    "shift-tab",
    "shift-delete",
    "shift-insert",
];

/// Why [`replace_key_bindings`] changed nothing (`hbs_ui.md`, contract change KEY-C 1). The
/// texts are of a start that may fail before any window and before the settings are read, so
/// they are in the default language, English (ADR 0037 A.2), as the kit's earlier `String`
/// errors were.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeymapReplaceError {
    /// An app binding without a context: the protection could not keep it out of a text field.
    NoContext { keys: String },
    /// A key of `passing` that gpui does not read as a keystroke.
    PassingNotUnderstood { key: SharedString, detail: String },
    /// A key of `passing` that is not one keystroke of an app binding.
    PassingWithoutBinding { key: SharedString },
    /// A protection binding gpui did not take.
    Protection { keys: String, detail: String },
}

impl KeymapReplaceError {
    /// The text of the refusal (English, see the type).
    pub fn text(&self) -> String {
        match self {
            Self::NoContext { keys } => {
                format!("Every application key binding needs a context ({keys})")
            }
            Self::PassingNotUnderstood { key, detail } => {
                format!("Passing key not understood ({key}): {detail}")
            }
            Self::PassingWithoutBinding { key } => {
                format!("Passing key has no application binding of one keystroke ({key})")
            }
            Self::Protection { keys, detail } => {
                format!("Input protection key not registered ({keys}): {detail}")
            }
        }
    }
}

impl std::fmt::Display for KeymapReplaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text())
    }
}

/// Replaces every key binding of the app with `app` and the kit's protection over them, in one
/// call (contract change KEY-C 1, `hbs_ui.md`; ADR 0064 decision 12). Nothing is changed when it
/// answers `Err`: the bindings before stay as they were.
///
/// First the checks: every binding of `app` has a context; each key of `passing` (written as
/// gpui parses it, `ctrl-shift-f12`) is one keystroke of a binding of `app`; every protection
/// binding can be made. Then, in the same call: every binding is cleared, `app` is bound in the
/// given order, and the protection after it: each key of an app binding and each of its
/// prefixes as `NoAction` in `HbsTextInput && composing` (the whole keys of `passing` left out:
/// their binding still runs while a field composes), the edit keys of the text fields as
/// `NoAction` in `HbsTextInput` and `HbsTextArea`, and until package KEY-G3 the rows of the
/// editor's key tables as `NoAction` in `HbsEditor`. No key gets an exception of its own: the
/// protection bindings are ordinary bindings that `cx.key_bindings()` lists after the app's.
///
/// The app's key bindings change only through this call (the assembly's apply function); a view
/// binds nothing in its constructor or its render.
pub fn replace_key_bindings(
    cx: &mut App,
    app: Vec<KeyBinding>,
    passing: &[SharedString],
) -> Result<(), KeymapReplaceError> {
    let os = cx.platform_info().os;
    let spelled = |binding: &KeyBinding| {
        binding
            .keystrokes()
            .iter()
            .map(|key| key.unparse(os))
            .collect::<Vec<_>>()
            .join(" ")
    };
    if let Some(binding) = app.iter().find(|binding| binding.predicate().is_none()) {
        return Err(KeymapReplaceError::NoContext {
            keys: spelled(binding),
        });
    }
    let mut protected = BTreeSet::new();
    for binding in &app {
        let mut prefix = String::new();
        for key in binding.keystrokes() {
            if !prefix.is_empty() {
                prefix.push(' ');
            }
            prefix.push_str(&key.unparse(os));
            protected.insert(prefix.clone());
        }
    }
    for key in passing {
        let parsed = gpui::Keystroke::parse_with_os(key, os).map_err(|error| {
            KeymapReplaceError::PassingNotUnderstood {
                key: key.clone(),
                detail: error.to_string(),
            }
        })?;
        let whole = parsed.unparse(os);
        let bound = app
            .iter()
            .any(|binding| matches!(binding.keystrokes(), [only] if only.unparse(os) == whole));
        if !bound {
            return Err(KeymapReplaceError::PassingWithoutBinding { key: key.clone() });
        }
        // The same key may pass for two contexts (the locked binding's two windows).
        protected.remove(&whole);
    }
    // Also protect complete multi-key bindings, so their first key does not
    // become pending input. Prefixes alone cannot disable a longer binding.
    let predicate =
        KeyBinding::new("enter", NoAction {}, Some(TEXT_INPUT_COMPOSING_CONTEXT)).predicate();
    let mut protection = Vec::new();
    for keys in protected {
        let binding = KeyBinding::load(
            &keys,
            Box::new(NoAction {}),
            predicate.clone(),
            false,
            None,
            cx,
        )
        .map_err(|error| KeymapReplaceError::Protection {
            keys: keys.clone(),
            detail: error.to_string(),
        })?;
        protection.push(binding);
    }
    // Local editing belongs to the widget in both states; while marked its
    // listener delegates to native IME instead of stopping propagation.
    protection
        .extend(EDIT_KEYS.map(|key| KeyBinding::new(key, NoAction {}, Some(TEXT_INPUT_CONTEXT))));
    protection.extend(
        AREA_EDIT_KEYS.map(|key| KeyBinding::new(key, NoAction {}, Some(TEXT_AREA_CONTEXT))),
    );
    // Contract 46: the document editor's text carries `HbsTextInput HbsEditor`, so the keys
    // above protect it too; the other rows of its key table are protected in `HbsEditor`.
    // Contract 28 adds the language keys; the menu keys are all rows of the editor table.
    // Until KEY-G3 the editor's keys are its own tables, not the effective table.
    protection.extend(
        EDITOR_KEYMAP
            .iter()
            .chain(LANGUAGE_KEYMAP.iter())
            .filter(|(key, _)| !EDIT_KEYS.contains(key))
            .map(|(key, _)| KeyBinding::new(key, NoAction {}, Some(EDITOR_CONTEXT))),
    );
    cx.clear_key_bindings();
    cx.bind_keys(app);
    cx.bind_keys(protection);
    Ok(())
}

/// The shorthand of the kit's own tests, the gallery and the tests of the views (not of the
/// app, whose keys change only through the assembly's apply function): the bindings bound so
/// far with `bind_keys`, without the kit's protection of an earlier call, are given to
/// [`replace_key_bindings`] with no passing key. So calling it again after more `bind_keys`
/// protects those too.
pub fn install_text_input_keymap(cx: &mut App) -> Result<(), KeymapReplaceError> {
    let app: Vec<KeyBinding> = cx
        .key_bindings()
        .borrow()
        .bindings()
        .filter(|binding| !gpui::is_no_action(binding.action()))
        .cloned()
        .collect();
    replace_key_bindings(cx, app, &[])
}

#[cfg(test)]
// Assertions deliberately fail the test.
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    //! Contract change KEY-C 1 and 2 (`hbs_ui.md` KEY-C 5; package KEY-G1).
    use super::*;
    use gpui::{
        Context, FocusHandle, IntoElement, Render, TestAppContext, VisualTestContext, Window,
        actions, div, prelude::*, px, size,
    };
    use std::{cell::Cell, rc::Rc};

    actions!(input_keymap_tests, [Chord, Save]);

    /// A window whose focused element is a text field in `Shell`, composing when `composing`.
    struct Field {
        focus: FocusHandle,
        composing: bool,
    }
    impl Render for Field {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().key_context("Shell").size_full().child(
                div()
                    .key_context(if self.composing {
                        "HbsTextInput composing"
                    } else {
                        "HbsTextInput"
                    })
                    .track_focus(&self.focus)
                    .size_full(),
            )
        }
    }

    fn field(cx: &mut TestAppContext, composing: bool) -> VisualTestContext {
        let window = cx.open_window(size(px(200.), px(100.)), |_, cx| Field {
            focus: cx.focus_handle(),
            composing,
        });
        let field = window.root(cx).unwrap();
        let mut v = VisualTestContext::from_window(window.into(), cx);
        v.update(|w, cx| {
            w.activate_window();
            let focus = field.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.draw(cx).clear(cx);
        });
        v
    }

    fn app(cx: &App) -> Vec<KeyBinding> {
        let _ = cx;
        vec![
            KeyBinding::new("ctrl-k ctrl-s", Chord, Some("Shell")),
            KeyBinding::new("ctrl-s", Save, Some("Shell")),
        ]
    }

    /// The protection made anew over a new table: while a field composes the first key of the
    /// table's chord does not wait (its prefix is `NoAction` there) and a passing key runs; the
    /// protection's bindings are listed by `key_bindings` after the app's; a refused replacement
    /// changes nothing. Catches a protection built once and never again, a chord that waits while
    /// a field composes, a passing key swallowed, and a refusal that leaves half a table.
    #[gpui::test]
    fn the_protection_follows_each_replacement(cx: &mut TestAppContext) {
        let saves = Rc::new(Cell::new(0));
        let counted = saves.clone();
        cx.update(|cx| {
            cx.on_action(move |_: &Save, _| counted.set(counted.get() + 1));
            let bindings = app(cx);
            replace_key_bindings(cx, bindings, &["ctrl-s".into()]).unwrap();
        });
        let listed = cx.update(|cx| {
            let keymap = cx.key_bindings();
            let keymap = keymap.borrow();
            keymap
                .bindings()
                .filter(|b| {
                    gpui::is_no_action(b.action())
                        && b.predicate().map(|p| p.to_string()).as_deref()
                            == Some("HbsTextInput && composing")
                })
                .map(|b| b.keystrokes().len())
                .collect::<Vec<_>>()
        });
        assert_eq!(listed, [1, 2], "ctrl-k and ctrl-k ctrl-s; ctrl-s passes");
        let mut composing = field(cx, true);
        composing.simulate_keystrokes("ctrl-k");
        assert!(composing.update(|w, _| w.pending_input_keystrokes().is_none()));
        composing.simulate_keystrokes("ctrl-s");
        assert_eq!(
            saves.get(),
            1,
            "the passing key runs while the field composes"
        );
        let mut plain = field(cx, false);
        plain.simulate_keystrokes("ctrl-k");
        assert!(plain.update(|w, _| w.pending_input_keystrokes().is_some()));
        // A refused replacement (a binding without a context) changes nothing.
        let before = cx.update(|cx| cx.key_bindings().borrow().bindings().len());
        let refused = cx.update(|cx| {
            replace_key_bindings(cx, vec![KeyBinding::new("ctrl-j", Chord, None)], &[])
        });
        assert!(matches!(refused, Err(KeymapReplaceError::NoContext { .. })));
        assert_eq!(
            cx.update(|cx| cx.key_bindings().borrow().bindings().len()),
            before
        );
        let refused = cx.update(|cx| {
            let bindings = app(cx);
            replace_key_bindings(cx, bindings, &["ctrl-q".into()])
        });
        assert!(matches!(
            refused,
            Err(KeymapReplaceError::PassingWithoutBinding { .. })
        ));
        assert_eq!(
            cx.update(|cx| cx.key_bindings().borrow().bindings().len()),
            before
        );
    }
}

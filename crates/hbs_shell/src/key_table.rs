//! The registered key table the shell shows, and the pending-key item of the status bar
//! (contract change KEY-C, `hbs_shell.md` KEY-C 5 and 6; `hbs_keymap.md` 9.3 and 9.4).
//!
//! The assembly gives the table its apply function registered ([`KeyTable`]); a table the apply
//! function refused never comes here. What the palette rows, the menu and the panel switches
//! show is computed from it once, when it comes ([`KeyTable::shown_keys`]), never in a render.
//! The pending-key item reads gpui's pending keys and lists, with
//! [`hbs_keymap::continuations`], the bindings that may still complete them.
use std::collections::HashMap;
use std::sync::Arc;

use gpui::SharedString;
use hbs_keymap::{
    ActionId, Catalog, EffectiveTable, KeyContext, KeySequence, Keystroke, Modifiers,
};
use hbs_ui::{UiLanguage, UiPhrase};

/// The key table the assembly registered, with what the shell needs to show it.
#[derive(Clone)]
pub struct KeyTable {
    /// The effective table the apply function registered (`hbs_keymap.md` 9.1).
    pub table: Arc<EffectiveTable>,
    /// The catalog the table was computed with (for `shows_key_of`).
    pub catalog: Arc<Catalog>,
    /// The title of each action of the catalog, as the palette and the key list name it.
    pub titles: Arc<HashMap<ActionId, UiPhrase>>,
}

impl KeyTable {
    /// The key each action of the catalog shows in `context`, as the reader writes it
    /// (`Ctrl+K Ctrl+S`), by the action's id: the table's shown key (`hbs_keymap.md` 9.3, the
    /// key that runs the action, the user's first, `shows_key_of` followed once). An action with
    /// no shown key has no entry: its place stays empty.
    pub fn shown_keys(&self, context: KeyContext) -> HashMap<SharedString, SharedString> {
        self.catalog
            .actions()
            .iter()
            .filter_map(|decl| {
                let keys = self.table.shown_key(&self.catalog, &decl.id, context)?;
                Some((
                    SharedString::from(decl.id.as_str().to_owned()),
                    SharedString::from(hbs_ui::key_label(&keys.canonical())),
                ))
            })
            .collect()
    }

    /// The title of `id` in `lang`; the id itself for an action without a title (it is shown as
    /// its value, never dropped).
    fn title_in(&self, id: &ActionId, lang: UiLanguage) -> String {
        self.titles.get(id).map_or_else(
            || id.as_str().to_owned(),
            |title| title.text(lang).to_owned(),
        )
    }
}

/// One binding that may still complete the pending keys: its keys as the reader writes them,
/// its action's title and its context's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Continuation {
    pub keys: SharedString,
    pub title: [String; 2],
    pub context: &'static str,
}

/// What the pending-key item of the status bar shows (`hbs_shell.md` KEY-C 6, `ux.md` 3
/// 「키의 낱말」).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KeyWait {
    /// No key is pending and the last keys did not miss.
    #[default]
    Idle,
    /// Keys are pending: what may still complete them and, when the pending keys are bound
    /// themselves, the title of what runs after gpui's wait of one second.
    Waiting {
        keys: SharedString,
        continuations: Vec<Continuation>,
        after_wait: Option<[String; 2]>,
    },
    /// The next key continued no binding: shown until the next key.
    Unbound { keys: SharedString },
}

impl KeyWait {
    /// The item's one line in `lang`; `None` while idle.
    pub fn text_in(&self, lang: UiLanguage) -> Option<String> {
        match self {
            KeyWait::Idle => None,
            KeyWait::Waiting { keys, .. } => Some(hbs_ui::ui_format!(
                lang,
                "Waiting for next key: {keys}",
                "다음 키 대기: {keys}"
            )),
            KeyWait::Unbound { keys } => Some(hbs_ui::ui_format!(
                lang,
                "No binding: {keys}",
                "묶인 동작 없음: {keys}"
            )),
        }
    }

    /// The item's tooltip in `lang`, one line per binding that may still complete the keys
    /// (`{키} · {동작의 제목} · {문맥}`), then the wait's line when the pending keys are bound
    /// themselves; `None` while idle. No remaining time is counted.
    pub fn tooltip_in(&self, lang: UiLanguage) -> Option<String> {
        let pick = |pair: &[String; 2]| match lang {
            UiLanguage::English => pair[0].clone(),
            UiLanguage::Korean => pair[1].clone(),
        };
        match self {
            KeyWait::Idle => None,
            KeyWait::Unbound { .. } => self.text_in(lang),
            KeyWait::Waiting {
                continuations,
                after_wait,
                ..
            } => {
                let mut lines: Vec<String> = continuations
                    .iter()
                    .map(|line| format!("{} · {} · {}", line.keys, pick(&line.title), line.context))
                    .collect();
                if let Some(title) = after_wait {
                    let title = pick(title);
                    lines.push(hbs_ui::ui_format!(
                        lang,
                        "After 1 s wait: {title}",
                        "대기 1초 뒤 {title}"
                    ));
                }
                Some(lines.join("\n"))
            }
        }
    }
}

/// The key sequence of gpui's keystrokes `strokes`, when each is a keystroke of
/// `hbs_keymap.md` 3 (the modifiers `ctrl`, `shift`, `alt` and a key of `KEY_NAMES`) and there
/// are one or two; `None` otherwise.
pub fn gpui_sequence(strokes: &[gpui::Keystroke]) -> Option<KeySequence> {
    let strokes = strokes
        .iter()
        .map(|stroke| {
            let m = &stroke.modifiers;
            if m.platform || m.function {
                return None;
            }
            Keystroke::new(
                Modifiers {
                    ctrl: m.control,
                    shift: m.shift,
                    alt: m.alt,
                },
                &stroke.key,
            )
        })
        .collect::<Option<Vec<_>>>()?;
    KeySequence::from_strokes(strokes)
}

/// The label of gpui's keystrokes as the reader writes them: the canonical spelling when they
/// are a key sequence of `hbs_keymap.md` 3, else gpui's own spelling, so an unknown key is
/// still shown.
pub(crate) fn strokes_label(strokes: &[gpui::Keystroke]) -> SharedString {
    let spelled = match gpui_sequence(strokes) {
        Some(sequence) => sequence.canonical(),
        None => strokes
            .iter()
            .map(|stroke| stroke.unparse(gpui::OperatingSystem::Windows))
            .collect::<Vec<_>>()
            .join(" "),
    };
    hbs_ui::key_label(&spelled).into()
}

/// The item for the pending keys `pending` where the contexts `active` are active.
pub(crate) fn waiting(
    keys: &KeyTable,
    pending: &[gpui::Keystroke],
    active: &[KeyContext],
) -> KeyWait {
    let label = strokes_label(pending);
    let Some(sequence) = gpui_sequence(pending) else {
        return KeyWait::Waiting {
            keys: label,
            continuations: Vec::new(),
            after_wait: None,
        };
    };
    let continuations = hbs_keymap::continuations(&keys.table, &sequence, active)
        .into_iter()
        .map(|binding| Continuation {
            keys: hbs_ui::key_label(&binding.keys.canonical()).into(),
            title: [UiLanguage::English, UiLanguage::Korean]
                .map(|lang| keys.title_in(&binding.action, lang)),
            context: binding.context.name(),
        })
        .collect();
    let after_wait = running(keys, &sequence, active)
        .map(|id| [UiLanguage::English, UiLanguage::Korean].map(|lang| keys.title_in(&id, lang)));
    KeyWait::Waiting {
        keys: label,
        continuations,
        after_wait,
    }
}

/// The action the keys `typed` run where `active` is active: of the table's bindings with
/// exactly these keys in an active context, the one of the deepest context, the later at the
/// same depth (gpui's order, `hbs_keymap.md` 4 and 9.1).
pub(crate) fn running(
    keys: &KeyTable,
    typed: &KeySequence,
    active: &[KeyContext],
) -> Option<ActionId> {
    keys.table
        .bindings()
        .iter()
        .filter(|binding| binding.keys == *typed && active.contains(&binding.context))
        .fold(None::<(usize, &hbs_keymap::Binding)>, |best, binding| {
            let depth = binding.context.ancestors().len();
            match best {
                Some((best_depth, _)) if best_depth > depth => best,
                _ => Some((depth, binding)),
            }
        })
        .map(|(_, binding)| binding.action.clone())
}

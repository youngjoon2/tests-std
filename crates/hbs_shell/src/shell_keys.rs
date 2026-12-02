//! The registered key table in the shell and the pending-key item (contract change KEY-C,
//! `hbs_shell.md` KEY-C 5 and 6).
//!
//! A child module of `shell`, so it reads the shell's private fields. The gpui calls are the
//! pending-input observer and the keystroke interceptor of the Apache-2.0 sources listed in
//! ../NOTICE.md; the item's rules are `hbs_keymap.md` 9.4: no remaining time is counted and no
//! timer redraws it.

use super::Shell;
use crate::key_table::{running, strokes_label, waiting};
use crate::{KeyTable, KeyWait, gpui_sequence};
use gpui::{Context, SharedString, Subscription, Window};
use hbs_keymap::KeyContext;
use std::sync::Arc;

impl Shell {
    /// The key table the assembly registered (`hbs_shell.md` KEY-C 5): the palette rows, the
    /// menu, the panel switches and the pending-key item read it from now on. The key each
    /// action shows is computed here, once (`hbs_keymap.md` 9.3); a table the apply function
    /// refused is never given.
    pub fn set_key_table(&mut self, keys: KeyTable, cx: &mut Context<Self>) {
        self.shown_keys = Arc::new(keys.shown_keys(KeyContext::Shell));
        self.keys = Some(keys);
        self.sync_menu_later(cx);
        let window = self.window;
        let shell = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                shell.update(cx, |shell, cx| shell.rebuild_open_palette(window, cx))
            });
        });
        cx.notify();
    }

    /// The registered key table; `None` until the assembly gave one.
    pub fn key_table(&self) -> Option<&KeyTable> {
        self.keys.as_ref()
    }

    /// The key the action `id` shows in the main window, as the reader writes it; `None` when
    /// the registered table runs it with no key (or there is no table yet).
    pub fn shown_key(&self, id: &str) -> Option<SharedString> {
        self.shown_keys.get(id).cloned()
    }

    /// What the status bar's pending-key item shows now.
    pub fn key_wait(&self) -> &KeyWait {
        &self.key_wait
    }

    /// The two watches of the pending-key item: gpui's pending keys of this window, and each
    /// keystroke the window receives (before it is dispatched).
    pub(super) fn watch_keys(window: &mut Window, cx: &mut Context<Self>) -> [Subscription; 2] {
        let pending = cx.observe_pending_input(window, |shell, window, cx| {
            shell.pending_changed(window, cx)
        });
        let handle = window.window_handle();
        let shell = cx.weak_entity();
        let strokes = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() != handle {
                return;
            }
            let stroke = event.keystroke.clone();
            let _ = shell.update(cx, |shell, cx| shell.stroke_received(stroke, cx));
        });
        [pending, strokes]
    }

    /// A keystroke reached the window: it is the one that ends the wait, if keys are pending;
    /// an item that said no binding continued the keys clears (`hbs_keymap.md` 9.4: until the
    /// next key).
    fn stroke_received(&mut self, stroke: gpui::Keystroke, cx: &mut Context<Self>) {
        self.last_stroke = Some(stroke);
        if matches!(self.key_wait, KeyWait::Unbound { .. }) {
            self.key_wait = KeyWait::Idle;
            cx.notify();
        }
    }

    /// gpui's pending keys of the window may have changed. Keys pending: the item lists what may
    /// still complete them. No keys pending after some were: when a keystroke ended the wait
    /// and the keys it completed run no binding where the focus is, the item says so until the
    /// next key; when they ran one, or the wait ran out (no keystroke came), the item clears.
    fn pending_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = window.pending_input_keystrokes().map(<[_]>::to_vec);
        if now == self.pending_keys {
            return;
        }
        let before = std::mem::replace(&mut self.pending_keys, now.clone());
        let stroke = self.last_stroke.take();
        let active = crate::active_contexts(&window.context_stack());
        self.key_wait = match (now, before) {
            (Some(pending), _) => match &self.keys {
                Some(keys) => waiting(keys, &pending, &active),
                None => KeyWait::Waiting {
                    keys: strokes_label(&pending),
                    continuations: Vec::new(),
                    after_wait: None,
                },
            },
            (None, Some(mut before)) => match stroke {
                Some(stroke) => {
                    before.push(stroke);
                    let ran = self
                        .keys
                        .as_ref()
                        .zip(gpui_sequence(&before))
                        .is_some_and(|(keys, typed)| running(keys, &typed, &active).is_some());
                    if ran {
                        KeyWait::Idle
                    } else {
                        KeyWait::Unbound {
                            keys: strokes_label(&before),
                        }
                    }
                }
                None => KeyWait::Idle,
            },
            (None, None) => KeyWait::Idle,
        };
        cx.notify();
    }
}

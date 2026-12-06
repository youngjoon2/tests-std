//! The tab switcher and the close of the other tabs (package UXR-FIN2; ADR 0071 decision 5;
//! `ux.md` 2.1.1 「탭 전환기와 탭 묶음 동작」).
//!
//! A child module of `shell`, so it reads the shell's private fields. The switcher is the kit's
//! picker on the overlay layer, as the palette is; the close of the other tabs asks with the
//! window-close confirmation's words and answers. The shell asks and reports; it saves nothing
//! itself: the registrant saves on `TabEvent::SaveRequested` and reports as for a window close.
//
// The modifiers listener is gpui's `on_modifiers_changed` (Apache-2.0 sources listed in
// ../NOTICE.md). The recency order and the confirm on `Ctrl`'s release follow the reference's
// `tab_switcher` (§9.9, §28.2); the rules are original.

use super::{CenterItem, Layer, LayerKind, Shell};
use crate::{
    Availability, CLOSE_WINDOW_CANCEL, CLOSE_WINDOW_CHOICES, CLOSE_WINDOW_TITLE,
    COMMAND_TAB_CLOSE_OTHERS, COMMAND_TAB_SWITCHER, COMMAND_TAB_SWITCHER_BACK, CommandContext,
    OneLine, ShellError, TabEvent, TabId, close_window_message_in,
};
use gpui::{AppContext, Context, Entity, Focusable, Modifiers, SharedString, Window};
use hbs_ui::{
    UiLanguage, UiPhrase,
    modal::{Modal, ModalChosen, ModalSpec},
    picker::{Picker, PickerEvent, PickerItem, match_label},
};

/// The answer `모두 저장` of the confirmation: its index in `CLOSE_WINDOW_CHOICES`.
const ANSWER_SAVE_ALL: usize = 0;
/// The answer `저장 안 함`.
const ANSWER_DISCARD: usize = 1;

/// The placeholder of the switcher's query field.
pub(super) const SWITCHER_PLACEHOLDER: UiPhrase = UiPhrase::new("Tab switcher", "탭 전환기");
/// What the switcher's list shows when no entry matches the query.
pub(super) const SWITCHER_EMPTY: UiPhrase = UiPhrase::new("No matching tabs", "일치하는 탭 없음");

/// The tab switcher while it is shown: its picker, the center entries in the order they were
/// last active (the latest first) as they were when it opened, the entries the list shows now
/// (indices of `entries`, by the query), and whether `Ctrl` was held when it opened.
pub(super) struct SwitcherLayer {
    pub(super) picker: Entity<Picker>,
    entries: Vec<(CenterItem, PickerItem)>,
    shown: Vec<usize>,
    ctrl: bool,
}

/// Whether the tab command `id` can run in `context` (`ux.md` 2.1.1): the switcher needs two
/// entries in the center strip (`쓸 수 없음(옮겨 갈 탭 없음)`), the close of the other tabs an
/// active document tab and another one (`쓸 수 없음(닫을 다른 탭 없음)`). `None` for another id.
pub fn tab_availability(id: &str, context: &CommandContext) -> Option<Availability> {
    let (can, reason) = match id {
        COMMAND_TAB_SWITCHER | COMMAND_TAB_SWITCHER_BACK => {
            (context.strip_entries >= 2, OneLine::no_other_tab())
        }
        COMMAND_TAB_CLOSE_OTHERS => (
            context.active_tab.is_some() && context.document_tabs >= 2,
            OneLine::no_tab_to_close(),
        ),
        _ => return None,
    };
    Some(if can {
        Availability::Available
    } else {
        Availability::Unavailable(reason)
    })
}

impl Shell {
    /// Runs the tab command `id` as its registration does ([`crate::TAB_COMMANDS`]): its
    /// availability is asked now, with the shell's context, and a command that cannot run is
    /// `Unavailable` with its reason and changes nothing; another overlay shown is
    /// `OverlayOpen`; an id that is none of them is `UnknownCommand`.
    pub fn run_tab_command(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        match tab_availability(id, &self.command_context()) {
            None => Err(ShellError::UnknownCommand(id.to_owned().into())),
            Some(Availability::Unavailable(reason)) => Err(ShellError::Unavailable {
                id: id.to_owned().into(),
                reason,
            }),
            Some(Availability::Available) if self.layer.is_some() => Err(ShellError::OverlayOpen),
            Some(Availability::Available) => {
                match id {
                    COMMAND_TAB_CLOSE_OTHERS => self.close_others(window, cx),
                    _ => self.open_switcher(id == COMMAND_TAB_SWITCHER_BACK, window, cx),
                }
                Ok(())
            }
        }
    }

    /// The center entries, the latest active first, each once: the history, then the entries
    /// never active in strip order.
    fn recent_entries(&self) -> Vec<CenterItem> {
        let mut entries: Vec<CenterItem> = self.history.iter().rev().cloned().collect();
        let strip = (0..self.panels[super::CENTER].len())
            .map(CenterItem::Panel)
            .chain(
                self.documents
                    .iter()
                    .map(|tab| CenterItem::Tab(tab.info.id.clone())),
            );
        for item in strip {
            if !entries.contains(&item) {
                entries.push(item);
            }
        }
        entries
    }

    /// The row of `item`: the strip's label (a document tab's title with its mark), and the
    /// unsaved mark's words as the row's note for a dirty tab.
    fn switcher_row(&self, index: usize, item: &CenterItem, lang: UiLanguage) -> PickerItem {
        match item {
            CenterItem::Panel(at) => PickerItem::new(
                index.to_string(),
                self.panels[super::CENTER][*at].title.clone(),
            ),
            CenterItem::Tab(id) => {
                let Some(tab) = self.position(id).map(|at| &self.documents[at]) else {
                    return PickerItem::new(index.to_string(), id.as_str().to_owned());
                };
                let label: SharedString = match &tab.mark {
                    Some(mark) => format!("{} · {mark}", tab.info.title).into(),
                    None => tab.info.title.clone(),
                };
                let mut row = PickerItem::new(index.to_string(), label);
                if tab.info.dirty {
                    row.hint = Some(hbs_ui::tabs::TAB_DIRTY_TOOLTIP.text(lang).into());
                }
                row
            }
        }
    }

    /// Shows the switcher (`ux.md` 2.1.1): the entry active before the active one is the active
    /// row, or with `back` the oldest. Nothing in the center changes until a row is confirmed.
    fn open_switcher(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let appearance = self.appearance.clone();
        let lang = appearance.read(cx).snapshot().language;
        let entries: Vec<(CenterItem, PickerItem)> = self
            .recent_entries()
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let row = self.switcher_row(index, &item, lang);
                (item, row)
            })
            .collect();
        let picker = cx.new(|cx| {
            Picker::new(
                appearance,
                SWITCHER_PLACEHOLDER.text(lang),
                SWITCHER_EMPTY.text(lang),
                0,
                window,
                cx,
            )
        });
        let shown: Vec<usize> = (0..entries.len()).collect();
        super::palette::offer(
            &picker,
            "",
            entries.iter().map(|(_, row)| row.clone()).collect(),
            cx,
        );
        let first = if back {
            entries.len().saturating_sub(1)
        } else {
            1.min(entries.len().saturating_sub(1))
        };
        picker.update(cx, |picker, cx| picker.activate_index(first, cx));
        let events = cx.subscribe_in(&picker, window, Self::switcher_event);
        let focus = picker.focus_handle(cx);
        self.open_layer(
            LayerKind::Switcher(SwitcherLayer {
                picker,
                entries,
                shown,
                ctrl: window.modifiers().control,
            }),
            Some(events),
            focus,
            window,
            cx,
        );
    }

    fn switcher(&self) -> Option<&SwitcherLayer> {
        match &self.layer {
            Some(Layer {
                kind: LayerKind::Switcher(switcher),
                ..
            }) => Some(switcher),
            _ => None,
        }
    }

    /// The switcher's picker while it is shown.
    pub fn tab_switcher(&self) -> Option<Entity<Picker>> {
        self.switcher().map(|switcher| switcher.picker.clone())
    }

    fn switcher_event(
        &mut self,
        picker: &Entity<Picker>,
        event: &PickerEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.switcher().is_none_or(|shown| shown.picker != *picker) {
            return;
        }
        match event {
            PickerEvent::QueryChanged(query) => self.filter_switcher(query, cx),
            PickerEvent::Confirmed { index, .. } => self.confirm_switcher(*index, window, cx),
            PickerEvent::Dismissed => self.close_layer(window, cx),
            PickerEvent::Rejected(error) => cx.emit(crate::ShellNotice::QueryRejected(*error)),
            PickerEvent::RenderFailed(text) => {
                cx.emit(crate::ShellNotice::RenderFailed(text.clone()))
            }
        }
    }

    /// The rows whose label matches `query`, in the order of recency, with their matches.
    fn filter_switcher(&mut self, query: &str, cx: &mut Context<Self>) {
        let Some(Layer {
            kind: LayerKind::Switcher(switcher),
            ..
        }) = self.layer.as_mut()
        else {
            return;
        };
        let mut items = Vec::new();
        switcher.shown.clear();
        for (index, (_, row)) in switcher.entries.iter().enumerate() {
            if let Some(found) = match_label(query, &row.label) {
                switcher.shown.push(index);
                items.push(PickerItem {
                    matches: found.ranges,
                    ..row.clone()
                });
            }
        }
        super::palette::offer(&switcher.picker, query, items, cx);
    }

    /// The row `index` of the list confirmed: the switcher closes and its entry becomes the
    /// active one, focused (46.4).
    fn confirm_switcher(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.switcher().and_then(|switcher| {
            let entry = *switcher.shown.get(index)?;
            Some(switcher.entries.get(entry)?.0.clone())
        }) else {
            return;
        };
        self.close_layer(window, cx);
        // An entry that closed while the switcher was shown is gone; nothing changes then.
        let open = match &item {
            CenterItem::Panel(at) => *at < self.panels[super::CENTER].len(),
            CenterItem::Tab(id) => self.position(id).is_some(),
        };
        if open {
            self.activate(item, window, cx);
        }
    }

    /// The switcher's keys while it is shown (`ux.md` 2.1.1): `Ctrl+Tab` moves its active row
    /// down and `Ctrl+Shift+Tab` up, around at the ends. `false` when the switcher is not shown
    /// or `id` is no switcher command.
    pub(super) fn switcher_key(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let down = match id {
            COMMAND_TAB_SWITCHER => true,
            COMMAND_TAB_SWITCHER_BACK => false,
            _ => return false,
        };
        let Some(picker) = self.switcher().map(|switcher| switcher.picker.clone()) else {
            return false;
        };
        picker.update(cx, |picker, cx| {
            let rows = picker.items().len();
            if let (Some(active), true) = (picker.active_index(), rows > 0) {
                let next = if down {
                    (active + 1) % rows
                } else {
                    (active + rows - 1) % rows
                };
                picker.activate_index(next, cx);
            }
        });
        true
    }

    /// `Ctrl` let go while the switcher opened with it held: the active row is confirmed
    /// ([출발점], as the reference's switcher does).
    pub(super) fn switcher_modifiers(
        &mut self,
        modifiers: Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(switcher) = self.switcher() else {
            return;
        };
        if !switcher.ctrl || modifiers.control {
            return;
        }
        match switcher.picker.read(cx).active_index() {
            Some(index) => self.confirm_switcher(index, window, cx),
            None => self.close_layer(window, cx),
        }
    }

    /// The close of the other tabs (`ux.md` 2.1.1): every document tab but the active one.
    /// With none of them unsaved they close at once; else the window-close confirmation's
    /// question is asked once, about the unsaved ones.
    fn close_others(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(active) = self.active_tab.clone() else {
            return;
        };
        let tabs: Vec<TabId> = self
            .documents
            .iter()
            .map(|tab| tab.info.id.clone())
            .filter(|id| *id != active)
            .collect();
        let titles: Vec<SharedString> = self
            .documents
            .iter()
            .filter(|tab| tab.info.id != active && tab.info.dirty)
            .map(|tab| tab.info.title.clone())
            .collect();
        if titles.is_empty() {
            self.close_tabs(&tabs, false, window, cx);
            return;
        }
        let titles: Vec<&str> = titles.iter().map(SharedString::as_ref).collect();
        let pair = |phrase: UiPhrase| {
            [
                SharedString::new_static(phrase.english),
                SharedString::new_static(phrase.korean),
            ]
        };
        let spec = ModalSpec::bilingual(
            pair(CLOSE_WINDOW_TITLE),
            [UiLanguage::English, UiLanguage::Korean]
                .map(|language| close_window_message_in(&titles, language).into()),
            None,
            CLOSE_WINDOW_CHOICES.into_iter().map(pair).collect(),
            CLOSE_WINDOW_CANCEL,
            CLOSE_WINDOW_CANCEL,
        );
        let spec = match spec {
            Ok(spec) => spec,
            Err(error) => panic!("the fixed close-others confirmation: {error:?}"),
        };
        let appearance = self.appearance.clone();
        let modal = cx.new(|cx| Modal::new(spec, appearance, window, cx));
        let events = cx.subscribe_in(&modal, window, Self::close_others_chosen);
        let focus = modal.focus_handle(cx);
        self.open_layer(
            LayerKind::CloseOthers { modal, tabs },
            Some(events),
            focus,
            window,
            cx,
        );
    }

    /// Closes the tabs `tabs` that are still open; with `clean_only` only those not dirty.
    fn close_tabs(
        &mut self,
        tabs: &[TabId],
        clean_only: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for id in tabs {
            if let Some(index) = self.position(id)
                && !(clean_only && self.documents[index].info.dirty)
            {
                self.close_tab(index, window, cx);
            }
        }
    }

    /// An answer of the confirmation: `취소` (also `escape`) changes nothing; `저장 안 함` closes
    /// the tabs; `모두 저장` closes those not dirty now and asks the dirty ones to save, each to
    /// close when its save is reported written (`report_saved`).
    fn close_others_chosen(
        &mut self,
        modal: &Entity<Modal>,
        event: &ModalChosen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tabs = match &self.layer {
            Some(Layer {
                kind: LayerKind::CloseOthers { modal: shown, tabs },
                ..
            }) if shown == modal => tabs.clone(),
            _ => return,
        };
        self.close_layer(window, cx);
        match event.index {
            ANSWER_DISCARD => self.close_tabs(&tabs, false, window, cx),
            ANSWER_SAVE_ALL => {
                self.close_tabs(&tabs, true, window, cx);
                for id in tabs {
                    if self.position(&id).is_some() && !self.pending_others.contains(&id) {
                        self.pending_others.push(id.clone());
                        cx.emit(TabEvent::SaveRequested {
                            id,
                            then_close: false,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    /// The registrant reported the save of `id` written (`report_saved`): a tab of a close of
    /// the other tabs closes after this update when it is not dirty, and stays when it is (it
    /// was edited while it was written).
    pub(super) fn others_saved(&mut self, id: &TabId, dirty: bool, cx: &mut Context<Self>) {
        let Some(at) = self.pending_others.iter().position(|tab| tab == id) else {
            return;
        };
        self.pending_others.remove(at);
        if dirty {
            return;
        }
        let window = self.window;
        let shell = cx.weak_entity();
        let id = id.clone();
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                shell.update(cx, |shell, cx| shell.close_tabs(&[id], true, window, cx))
            });
        });
    }
}

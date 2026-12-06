//! Document tabs in the center strip, focus after a change of the active entry, the overlay
//! layer, and the unsaved-changes confirmation (contract 46; `hbs_shell.md` 46.3 to 46.7).
//!
//! A child module of `shell`, so it reads the shell's private fields. The shell knows a tab
//! as an id, a title, a tooltip line, a dirty flag and an opaque view; it never saves.
//
// The overlay layer, the modal and the strip are kit parts (`hbs_ui.md` 46.19, 46.20); the
// gpui calls are the subscription, focus and defer API of the Apache-2.0 sources listed in
// ../NOTICE.md. The tab rules are original.

use super::subview::TabSubviews;
use super::{
    CENTER, CenterItem, Layer, LayerKind, OpenBody, OpenTab, OpenToolbar, Shell, ShellOverlay,
};
use crate::{
    DocumentTab, OneLine, TabError, TabEvent, TabId, TabInfo, UNSAVED_CONFIRM_CANCEL,
    UNSAVED_CONFIRM_CHOICES, UNSAVED_CONFIRM_DETAIL, UNSAVED_CONFIRM_TITLE, document_tab::TabBody,
    unsaved_confirm_message_in,
};
use gpui::{
    Context, Entity, EventEmitter, FocusHandle, Focusable, SharedString, Subscription, Window,
    prelude::*,
};
use hbs_ui::{
    modal::{Modal, ModalChosen, ModalSpec},
    picker::Picker,
    tabs::{TabCloseRequested, TabItem, TabSelectCause, TabSelected},
};
use std::sync::Arc;

/// The answer `저장` of the confirmation: its index in `UNSAVED_CONFIRM_CHOICES`.
const ANSWER_SAVE: usize = 0;
/// The answer `저장 안 함`.
const ANSWER_DISCARD: usize = 1;

impl EventEmitter<TabEvent> for Shell {}

/// The rule of a tab title and of a first tooltip line: one line, not empty, not only white
/// space; the rule of a command title and of `OneLine` (the lead's answers to row 2 and to
/// row 3, f).
fn one_line(text: &SharedString) -> bool {
    OneLine::new(text.clone()).is_some()
}

impl Shell {
    /// The open document tabs in strip order (after the registered center panels, which
    /// are not in it), as one shared slice prepared when a tab opens, closes or changes its
    /// title or dirty flag (contract 46).
    pub fn tabs(&self) -> Arc<[TabInfo]> {
        self.document_tabs.clone()
    }

    /// The active document tab; `None` while a registered panel or nothing is active.
    pub fn active_tab(&self) -> Option<TabId> {
        self.active_tab.clone()
    }

    /// What the overlay layer shows; `None` when it is hidden.
    pub fn overlay(&self) -> Option<ShellOverlay> {
        self.layer.as_ref().map(|layer| match &layer.kind {
            LayerKind::Palette { .. } => ShellOverlay::Palette,
            LayerKind::Confirm { tab, .. } => ShellOverlay::UnsavedConfirm { tab: tab.clone() },
            LayerKind::Finder(finder) => ShellOverlay::Finder {
                id: finder.id.clone(),
            },
            LayerKind::BenchClose { .. } => ShellOverlay::BenchCloseConfirm,
            LayerKind::CloseWindow { .. } => ShellOverlay::CloseWindowConfirm,
            LayerKind::Prompt { id, .. } => ShellOverlay::Prompt { id: id.clone() },
            LayerKind::Dialog { id, .. } => ShellOverlay::Dialog { id: id.clone() },
            LayerKind::Switcher(_) => ShellOverlay::TabSwitcher,
            LayerKind::CloseOthers { .. } => ShellOverlay::CloseOthersConfirm,
        })
    }

    /// The palette's picker while the palette is shown.
    /// The app menu of the title bar.
    pub fn menu(&self) -> Entity<hbs_ui::menu::Menu> {
        self.menu.clone()
    }

    pub fn palette(&self) -> Option<Entity<Picker>> {
        match &self.layer {
            Some(Layer {
                kind: LayerKind::Palette { picker, .. },
                ..
            }) => Some(picker.clone()),
            _ => None,
        }
    }

    /// The box of the question layer that is shown: the unsaved-changes confirmation, the
    /// window-close confirmation, the confirmation of the close of the other tabs or a
    /// registrant's question (48.3); `overlay()` says which.
    pub fn confirmation(&self) -> Option<Entity<Modal>> {
        match &self.layer {
            Some(Layer {
                kind:
                    LayerKind::Confirm { modal, .. }
                    | LayerKind::BenchClose { modal, .. }
                    | LayerKind::CloseWindow { modal }
                    | LayerKind::CloseOthers { modal, .. }
                    | LayerKind::Prompt { modal, .. },
                ..
            }) => Some(modal.clone()),
            _ => None,
        }
    }

    /// Appends `tab` to the center strip, activates it, focuses its view (not while the
    /// overlay is shown), and emits `Opened` then `Activated`; a tab with subviews shows and
    /// focuses its first one (contract 55). A title, or a tooltip line given with
    /// `DocumentTab::tooltip`, that is empty, only white space or holds a line break is
    /// `InvalidTitle` (the tooltip line: the lead's answer f to row 3); then an id that is open
    /// already is `DuplicateId`; then two subviews with one id are `DuplicateSubview`. Nothing
    /// changes on an error.
    pub fn open_tab(
        &mut self,
        tab: DocumentTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        let DocumentTab {
            id,
            title,
            tooltip,
            dirty,
            body,
            toolbar,
        } = tab;
        if !one_line(&title) || tooltip.as_ref().is_some_and(|line| !one_line(line)) {
            return Err(TabError::InvalidTitle);
        }
        if self.position(&id).is_some() {
            return Err(TabError::DuplicateId(id));
        }
        let body = match body {
            TabBody::View { view, focus } => OpenBody::View { view, focus },
            TabBody::Subviews(subviews) => OpenBody::Subviews(TabSubviews::new(subviews, cx)?),
        };
        self.documents.push(OpenTab {
            mark: None,
            info: TabInfo {
                id: id.clone(),
                title,
                dirty,
            },
            tooltip,
            body,
            toolbar: toolbar.map(|(content, command)| OpenToolbar {
                content,
                run: command.map(|id| (id, hbs_ui::focus_handle(0, cx))),
            }),
        });
        self.prepare_tabs();
        self.sync_strip(window, cx);
        cx.emit(TabEvent::Opened { id: id.clone() });
        self.activate(CenterItem::Tab(id.clone()), window, cx);
        if dirty {
            self.close_sees_dirty(&id, cx);
        }
        Ok(())
    }

    /// Activates the document tab `id`, focuses its view (not while the overlay is shown) and
    /// emits `Activated`, also when it is active already.
    pub fn activate_tab(
        &mut self,
        id: &TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        self.position(id)
            .ok_or_else(|| TabError::UnknownTab(id.clone()))?;
        self.activate(CenterItem::Tab(id.clone()), window, cx);
        Ok(())
    }

    /// Sets the title and the first tooltip line of the document tab `id`. An id that is not
    /// open is `UnknownTab`; then the title and a given tooltip line follow the rule of
    /// `open_tab` (`InvalidTitle`). `None` lets the tooltip start with the title.
    pub fn set_tab_title(
        &mut self,
        id: &TabId,
        title: SharedString,
        tooltip: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        let index = self
            .position(id)
            .ok_or_else(|| TabError::UnknownTab(id.clone()))?;
        if !one_line(&title) || tooltip.as_ref().is_some_and(|line| !one_line(line)) {
            return Err(TabError::InvalidTitle);
        }
        let tab = &mut self.documents[index];
        tab.info.title = title;
        tab.tooltip = tooltip;
        self.prepare_tabs();
        self.sync_strip_later(cx);
        cx.notify();
        Ok(())
    }

    /// Sets whether the document tab `id` is dirty (`저장 안 됨`). The registrant feeds it
    /// from its document; the shell decides nothing about it, except that a tab becoming dirty
    /// ends a pending close of the window (48.6, 5).
    pub fn set_tab_dirty(
        &mut self,
        id: &TabId,
        dirty: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        let index = self
            .position(id)
            .ok_or_else(|| TabError::UnknownTab(id.clone()))?;
        if self.documents[index].info.dirty != dirty {
            self.documents[index].info.dirty = dirty;
            self.prepare_tabs();
            self.sync_strip_later(cx);
            cx.notify();
            if dirty {
                self.close_sees_dirty(id, cx);
            }
        }
        Ok(())
    }

    /// Sets the mark the strip shows after the title of the document tab `id`
    /// (`<title> · <mark>`; package CSVD-G: a CSV draft's `초안(변환 안 된 줄 <n>)`), or takes it
    /// away (`None`). The registrant feeds it; the title, the tooltip line and what the other
    /// calls read of the tab (`tabs`, `TabInfo`) stay the title alone. An id that is not open is
    /// `UnknownTab`; a mark that is empty, only white space or holds a line break is
    /// `InvalidTitle`. Nothing changes on an error.
    pub fn set_tab_mark(
        &mut self,
        id: &TabId,
        mark: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        let index = self
            .position(id)
            .ok_or_else(|| TabError::UnknownTab(id.clone()))?;
        if mark.as_ref().is_some_and(|mark| !one_line(mark)) {
            return Err(TabError::InvalidTitle);
        }
        if self.documents[index].mark != mark {
            self.documents[index].mark = mark;
            self.sync_strip_later(cx);
            cx.notify();
        }
        Ok(())
    }

    /// The mark of the document tab `id` (`set_tab_mark`); `None` when it has none or is not
    /// open.
    pub fn tab_mark(&self, id: &TabId) -> Option<SharedString> {
        self.documents[self.position(id)?].mark.clone()
    }

    /// Asks to close the document tab `id`: a clean tab closes at once (`Closed`), also while
    /// the overlay is shown; a dirty tab stays and the unsaved-changes confirmation is shown,
    /// or, while the overlay is shown, the request is `OverlayOpen`. The tab is not activated.
    pub fn request_close_tab(
        &mut self,
        id: &TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        let index = self
            .position(id)
            .ok_or_else(|| TabError::UnknownTab(id.clone()))?;
        self.close_request(index, window, cx)
    }

    /// Closes the document tab `id` without asking, also a dirty one, and emits `Closed`.
    pub fn discard_tab(
        &mut self,
        id: &TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        let index = self
            .position(id)
            .ok_or_else(|| TabError::UnknownTab(id.clone()))?;
        self.close_tab(index, window, cx);
        Ok(())
    }

    /// The position of the open document tab `id` in `documents`.
    pub(super) fn position(&self, id: &TabId) -> Option<usize> {
        self.documents.iter().position(|tab| &tab.info.id == id)
    }

    /// The active center entry: the active document tab, else the active registered panel.
    pub(super) fn active_item(&self) -> Option<CenterItem> {
        match &self.active_tab {
            Some(id) => Some(CenterItem::Tab(id.clone())),
            None => self.active[CENTER].map(CenterItem::Panel),
        }
    }

    /// The active document tab with its view.
    pub(super) fn active_document(&self) -> Option<&OpenTab> {
        let id = self.active_tab.as_ref()?;
        self.documents.iter().find(|tab| &tab.info.id == id)
    }

    /// The number of entries of the center strip.
    pub(super) fn strip_len(&self) -> usize {
        self.panels[CENTER].len() + self.documents.len()
    }

    /// The entry at `index` of the center strip.
    fn item_at(&self, index: usize) -> Option<CenterItem> {
        let panels = self.panels[CENTER].len();
        if index < panels {
            Some(CenterItem::Panel(index))
        } else {
            self.documents
                .get(index - panels)
                .map(|tab| CenterItem::Tab(tab.info.id.clone()))
        }
    }

    /// The index of `item` in the center strip.
    fn strip_index(&self, item: &CenterItem) -> Option<usize> {
        match item {
            CenterItem::Panel(index) => Some(*index),
            CenterItem::Tab(id) => self
                .position(id)
                .map(|position| self.panels[CENTER].len() + position),
        }
    }

    /// Prepares the shared slice of `tabs()` from the open tabs.
    fn prepare_tabs(&mut self) {
        self.document_tabs = self.documents.iter().map(|tab| tab.info.clone()).collect();
    }

    /// Geometry of the center tabs as the kit painted them, for the windowless fixture.
    #[cfg(feature = "fixtures")]
    pub fn center_strip_frame(&self, cx: &gpui::App) -> hbs_ui::tabs::TabStripFrame {
        self.center_strip.read(cx).frame()
    }

    /// The items of the center strip: the registered panels (neither dirty nor closable), then
    /// the document tabs (closable, with their tooltip line and dirty flag).
    fn strip_items(&self) -> Vec<TabItem> {
        self.panels[CENTER]
            .iter()
            .map(|panel| TabItem::new(panel.title.clone()))
            .chain(self.documents.iter().map(|tab| TabItem {
                label: match &tab.mark {
                    Some(mark) => format!("{} · {mark}", tab.info.title).into(),
                    None => tab.info.title.clone(),
                },
                tooltip: tab.tooltip.clone(),
                dirty: tab.info.dirty,
                closable: true,
            }))
            .collect()
    }

    /// Gives the center strip its items and its selection.
    pub(super) fn sync_strip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = self.strip_items();
        let selected = self.active_item().and_then(|item| self.strip_index(&item));
        self.center_strip.update(cx, |strip, cx| {
            if let Err(error) = strip.set_items(items, window, cx) {
                panic!("checked center strip labels: {error:?}");
            }
            if let Some(index) = selected
                && let Err(error) = strip.set_selected(index, cx)
            {
                panic!("an entry of the center strip: {error}");
            }
        });
    }

    /// `sync_strip` after the current update, for the calls that get no window
    /// (`set_tab_title`, `set_tab_dirty`). The strip is the shell's child; with the shell
    /// or its window gone there is no strip to update.
    fn sync_strip_later(&self, cx: &mut Context<Self>) {
        let window = self.window;
        let shell = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                shell.update(cx, |shell, cx| shell.sync_strip(window, cx))
            });
        });
    }

    /// Moves the center strip's selection to the active entry, without focus or event.
    pub(super) fn select_in_strip(&mut self, cx: &mut Context<Self>) {
        if let Some(index) = self.active_item().and_then(|item| self.strip_index(&item)) {
            self.center_strip.update(cx, |strip, cx| {
                if let Err(error) = strip.set_selected(index, cx) {
                    panic!("an entry of the center strip: {error}");
                }
            });
        }
    }

    /// The center strip before the first frame: its items, the selection of the active
    /// registered panel, the history that starts with it, and the two subscriptions.
    pub(super) fn start_center_strip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.history
            .extend(self.active[CENTER].map(CenterItem::Panel));
        self.sync_strip(window, cx);
        cx.subscribe_in(
            &self.center_strip,
            window,
            |this, _, event: &TabSelected, window, cx| this.center_selected(*event, window, cx),
        )
        .detach();
        cx.subscribe_in(
            &self.center_strip,
            window,
            |this, _, event: &TabCloseRequested, window, cx| {
                if let Some(CenterItem::Tab(id)) = this.item_at(event.index)
                    && let Some(index) = this.position(&id)
                {
                    // The overlay layer occludes the strip, so no press on the close mark
                    // comes while it is shown, and `OverlayOpen` cannot come from here.
                    let _ = this.close_request(index, window, cx);
                }
            },
        )
        .detach();
    }

    /// A selection the user made in the center strip (`hbs_shell.md` 46.4): a press on a
    /// document tab focuses its view; every other cause, and every cause for a registered
    /// panel, leaves focus where the strip put it (the strip, or its paging control).
    fn center_selected(&mut self, event: TabSelected, window: &mut Window, cx: &mut Context<Self>) {
        let TabSelected {
            index,
            cause,
            changed: _,
        } = event;
        let Some(item) = self.item_at(index) else {
            return;
        };
        let focus_view = cause == TabSelectCause::Pointer && matches!(item, CenterItem::Tab(_));
        self.make_active(item, cx);
        if focus_view && self.layer.is_none() {
            self.focus_active(window, cx);
        }
    }

    /// Makes `item` the active center entry: the layout state follows a registered panel
    /// (and reports the change), a document tab emits `Activated`, and the history records it.
    fn make_active(&mut self, item: CenterItem, cx: &mut Context<Self>) {
        if self.enter_item(item, cx) {
            self.changed(cx);
        }
    }

    /// `make_active` without the report of the layout state: whether the state's active
    /// center panel changed is the answer, for a caller that reports one change for more
    /// (`activate_panel`, 55.6).
    pub(super) fn enter_item(&mut self, item: CenterItem, cx: &mut Context<Self>) -> bool {
        let mut changed = false;
        match &item {
            CenterItem::Panel(index) => {
                self.active[CENTER] = Some(*index);
                self.active_tab = None;
                let id = self.panels[CENTER][*index].id.to_string();
                if self.state.regions[CENTER].active_panel.as_ref() != Some(&id) {
                    self.state.regions[CENTER].active_panel = Some(id);
                    changed = true;
                }
            }
            CenterItem::Tab(id) => {
                self.active_tab = Some(id.clone());
                cx.emit(TabEvent::Activated { id: id.clone() });
            }
        }
        self.history.retain(|entry| *entry != item);
        self.history.push(item);
        self.sync_menu_later(cx);
        cx.notify();
        changed
    }

    /// Activates `item` as `open_tab`, `activate_tab`, the next and previous keys do: the
    /// strip follows, and focus goes to the entry unless the overlay is shown (46.4, 46.6).
    pub(super) fn activate(
        &mut self,
        item: CenterItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.make_active(item, cx);
        self.select_in_strip(cx);
        if self.layer.is_none() {
            self.focus_active(window, cx);
        }
    }

    /// The entry after (`forward`) or before the active one in the center strip; nothing at
    /// the ends and when nothing is active.
    pub(super) fn step(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(current) = self.active_item().and_then(|item| self.strip_index(&item)) else {
            return;
        };
        let target = if forward {
            current + 1
        } else if let Some(target) = current.checked_sub(1) {
            target
        } else {
            return;
        };
        if let Some(item) = self.item_at(target) {
            self.activate(item, window, cx);
        }
    }

    /// Where focus goes for the active entry: the view of a document tab (the shown subview of
    /// a tab with subviews), the center region for a registered panel or an empty center, the
    /// status bar while the center is hidden.
    pub(super) fn focus_target(&self) -> FocusHandle {
        if self.layout.regions[CENTER].is_none() {
            self.status_focus.focus_handle()
        } else if let Some(tab) = self.active_document() {
            tab.shown_focus().clone()
        } else {
            self.regions[CENTER].focus_handle()
        }
    }

    pub(super) fn focus_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.focus_target();
        window.focus(&target, cx);
    }

    /// The close request of the tab at `index` of `documents`.
    pub(super) fn close_request(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        if !self.documents[index].info.dirty {
            self.close_tab(index, window, cx);
            return Ok(());
        }
        if self.layer.is_some() {
            return Err(TabError::OverlayOpen);
        }
        self.show_confirmation(index, window, cx);
        Ok(())
    }

    /// Removes the tab at `index` of `documents` and emits `Closed`. When it was active, the
    /// entry active before it becomes active, and focus goes there unless the overlay is
    /// shown; a confirmation that asks about it closes with it. A document tab that becomes
    /// active emits `Activated` after `Closed`.
    pub(super) fn close_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let closed = self.documents.remove(index);
        let id = closed.info.id.clone();
        let entry = CenterItem::Tab(id.clone());
        self.history.retain(|item| *item != entry);
        let was_active = self.active_tab.as_ref() == Some(&id);
        let next = if was_active {
            // The last entry of the history is the one active before; a registered panel
            // there is `active[CENTER]` already.
            self.active_tab = match self.history.last() {
                Some(CenterItem::Tab(next)) => Some(next.clone()),
                _ => None,
            };
            self.active_tab.clone()
        } else {
            None
        };
        self.prepare_tabs();
        self.sync_strip(window, cx);
        self.sync_menu(window, cx);
        let asked = matches!(
            &self.layer,
            Some(Layer { kind: LayerKind::Confirm { tab, .. }, .. }) if *tab == id
        );
        if asked {
            self.close_layer(window, cx);
        } else if self.layer.is_none() {
            if was_active {
                self.focus_active(window, cx);
            } else {
                let target = self.focus_target();
                closed.release_focus(&target, window, cx);
            }
        }
        cx.emit(TabEvent::Closed { id: id.clone() });
        if let Some(next) = next {
            cx.emit(TabEvent::Activated { id: next });
        }
        self.close_sees_closed(&id, cx);
        cx.notify();
    }

    /// Shows the overlay layer with `kind`: closes the app menu (its popup is drawn above
    /// every layer), remembers where focus is and which center entry is active, and moves
    /// focus to `focus`. `events` is the subscription to the layer's part, if it has one.
    pub(super) fn open_layer(
        &mut self,
        kind: LayerKind,
        events: Option<Subscription>,
        focus: FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu.update(cx, |menu, cx| menu.close(window, cx));
        self.layer = Some(Layer {
            kind,
            return_focus: window.focused(cx),
            return_item: self.active_item(),
            _events: events,
        });
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Hides the overlay layer. Focus goes back to where it was when the layer opened if the
    /// active center entry is still the one of that moment; otherwise to the active entry
    /// (46.6, the lead's answer to row 2, request 2).
    pub(super) fn close_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(layer) = self.layer.take() else {
            return;
        };
        match layer.return_focus {
            Some(focus) if layer.return_item == self.active_item() => window.focus(&focus, cx),
            _ => self.focus_active(window, cx),
        }
        cx.notify();
    }

    /// The unsaved-changes confirmation for the tab at `index` of `documents` (46.7).
    fn show_confirmation(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let tab = &self.documents[index];
        let id = tab.info.id.clone();
        let pair = |phrase: hbs_ui::UiPhrase| {
            [
                SharedString::new_static(phrase.english),
                SharedString::new_static(phrase.korean),
            ]
        };
        let spec = ModalSpec::bilingual(
            pair(UNSAVED_CONFIRM_TITLE),
            [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                .map(|language| unsaved_confirm_message_in(language, &tab.info.title).into()),
            Some(pair(UNSAVED_CONFIRM_DETAIL)),
            UNSAVED_CONFIRM_CHOICES.into_iter().map(pair).collect(),
            UNSAVED_CONFIRM_CANCEL,
            UNSAVED_CONFIRM_CANCEL,
        );
        let spec = match spec {
            Ok(spec) => spec,
            Err(error) => panic!("the fixed confirmation for a checked title: {error:?}"),
        };
        let appearance = self.appearance.clone();
        let modal = cx.new(|cx| Modal::new(spec, appearance, window, cx));
        let events = cx.subscribe_in(&modal, window, Self::confirmation_chosen);
        let focus = modal.focus_handle(cx);
        self.open_layer(
            LayerKind::Confirm { tab: id, modal },
            Some(events),
            focus,
            window,
            cx,
        );
    }

    /// An answer of the confirmation: `저장` closes it and asks the registrant to save, then
    /// to close again (`SaveRequested { then_close: true }`); `저장 안 함` closes the tab;
    /// `취소` (also `escape`) only closes the confirmation.
    fn confirmation_chosen(
        &mut self,
        modal: &Entity<Modal>,
        event: &ModalChosen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tab = match &self.layer {
            Some(Layer {
                kind: LayerKind::Confirm { tab, modal: shown },
                ..
            }) if shown == modal => tab.clone(),
            _ => return,
        };
        match event.index {
            ANSWER_SAVE => {
                self.close_layer(window, cx);
                cx.emit(TabEvent::SaveRequested {
                    id: tab,
                    then_close: true,
                });
            }
            ANSWER_DISCARD => match self.position(&tab) {
                Some(index) => self.close_tab(index, window, cx),
                None => self.close_layer(window, cx),
            },
            _ => self.close_layer(window, cx),
        }
    }
}

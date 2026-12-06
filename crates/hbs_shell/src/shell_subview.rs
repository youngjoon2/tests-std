//! The subviews of a document tab (contract 55; `hbs_shell.md` 55.4): the switch strip at the
//! top of the tab's body, choosing the subview a tab shows, and reading which one it shows.
//!
//! A child module of `shell`, so it reads the shell's private fields. The shell knows a subview
//! as the id and the one-line label the registrant gave it and an opaque focusable view; it
//! does not know what a subview shows (G plan G-23).
//
// The strip's buttons are the kit's `Button` (`hbs_ui`); the gpui calls are the focus and
// element API of the Apache-2.0 sources listed in ../NOTICE.md. The subview rules are original.

use super::{CenterItem, OpenBody, OpenTab, Probe, Shell, probe};
use crate::{Subview, SubviewId, TabError, TabEvent, TabId};
use gpui::{App, Context, Div, FocusHandle, SharedString, WeakEntity, Window, div, prelude::*, px};
use hbs_ui::{Button, UiStyle, focus_handle, theme::Token};

/// The subviews of an open tab: every one kept alive until the tab closes (55.4 item 7), the
/// focus handle of each one's button in the switch strip, in the same order, and the one shown.
pub(super) struct TabSubviews {
    subviews: Vec<Subview>,
    pub(super) buttons: Vec<FocusHandle>,
    active: usize,
}

impl TabSubviews {
    /// The subviews of a tab that opens, the first one shown. The first subview, in strip
    /// order, whose id an earlier one has is `DuplicateSubview` (55.4 item 2).
    pub(super) fn new(subviews: Vec<Subview>, cx: &mut App) -> Result<TabSubviews, TabError> {
        for (index, subview) in subviews.iter().enumerate() {
            if subviews[..index]
                .iter()
                .any(|earlier| earlier.id == subview.id)
            {
                return Err(TabError::DuplicateSubview(subview.id.clone()));
            }
        }
        // A button is a tab stop in strip order, so the keyboard reaches it with `tab`.
        let buttons = subviews.iter().map(|_| focus_handle(0, cx)).collect();
        Ok(TabSubviews {
            subviews,
            buttons,
            active: 0,
        })
    }

    /// The subview the tab shows.
    pub(super) fn active(&self) -> &Subview {
        &self.subviews[self.active]
    }

    fn position(&self, id: &SubviewId) -> Option<usize> {
        self.subviews.iter().position(|subview| subview.id == *id)
    }
}

impl Shell {
    /// Makes `subview` the subview the open tab `tab` shows, moves focus to it and then emits
    /// `TabEvent::SubviewChanged` (55.4); a tab that is not active is activated first, as
    /// `activate_tab` does. The subview shown already gets focus and no event. In this order: a
    /// tab that is not open is `UnknownTab`; a subview the tab does not have, also any subview
    /// of a tab without subviews, is `UnknownSubview`; while an overlay is shown it is
    /// `OverlayOpen`. Nothing changes on an error.
    pub fn set_subview(
        &mut self,
        tab: &TabId,
        subview: &SubviewId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        let position = self
            .position(tab)
            .ok_or_else(|| TabError::UnknownTab(tab.clone()))?;
        let index = match &self.documents[position].body {
            OpenBody::Subviews(subviews) => subviews.position(subview),
            OpenBody::View { .. } => None,
        }
        .ok_or_else(|| TabError::UnknownSubview {
            tab: tab.clone(),
            subview: subview.clone(),
        })?;
        // The shell takes no focus from a layer (46.6) and `SubviewChanged` comes after focus
        // moved, so a choice while a layer is shown is refused (55.4 item 5).
        if self.layer.is_some() {
            return Err(TabError::OverlayOpen);
        }
        if self.active_tab.as_ref() != Some(tab) {
            self.activate(CenterItem::Tab(tab.clone()), window, cx);
        }
        let OpenBody::Subviews(subviews) = &mut self.documents[position].body else {
            return Ok(());
        };
        let changed = subviews.active != index;
        subviews.active = index;
        // Focus goes where it goes for the active tab: the subview's view, or the status bar
        // while the center is hidden (46.4).
        self.focus_active(window, cx);
        if changed {
            cx.emit(TabEvent::SubviewChanged {
                id: tab.clone(),
                subview: subview.clone(),
            });
        }
        cx.notify();
        Ok(())
    }

    /// The subview the open tab `tab` shows; `None` when the tab is not open or has no
    /// subviews.
    pub fn subview(&self, tab: &TabId) -> Option<SubviewId> {
        match &self.documents[self.position(tab)?].body {
            OpenBody::Subviews(subviews) => Some(subviews.active().id.clone()),
            OpenBody::View { .. } => None,
        }
    }

    /// The opaque active body for headless frame inspection.
    #[cfg(feature = "fixtures")]
    pub fn subview_body_for_test(&self, tab: &TabId) -> Option<gpui::AnyView> {
        match &self.documents[self.position(tab)?].body {
            OpenBody::Subviews(views) => Some(views.active().view.clone()),
            OpenBody::View { .. } => None,
        }
    }

    /// The body of the active tab `tab` with subviews (55.4 item 3): the switch strip at the
    /// top, one kit button per subview in strip order, the shown one selected; below it the
    /// shown subview alone. The hidden subviews are not drawn. Both parts carry the probes of
    /// `ShellFrame::subview`.
    pub(super) fn subview_body(
        &self,
        tab: &OpenTab,
        style: UiStyle,
        shell: &WeakEntity<Self>,
        cx: &App,
    ) -> Div {
        let metrics = style.metrics;
        let strip = div()
            .debug_selector(|| "shell-editor-toolbar".into())
            .relative()
            .flex()
            .min_w_0()
            .flex_shrink_0()
            .items_center()
            // The path stands on the start line of the center region, under the tab labels
            // (review L2).
            .pl(metrics.start_line())
            .pr(metrics.gap(hbs_ui::metrics::Space::Gap))
            .gap(metrics.gap(hbs_ui::metrics::Space::Gap))
            .h(px(metrics.header_height()))
            .overflow_hidden()
            .bg(style.theme.color(Token::ToolbarBackground));
        let mut choices = style.segment_group().flex_shrink_0();
        let (body, subviews) = match &tab.body {
            OpenBody::Subviews(s) => (s.active().view.clone(), Some(s)),
            OpenBody::View { view, .. } => (view.clone(), None),
        };
        if let Some(subviews) = subviews {
            for (index, (subview, button)) in
                subviews.subviews.iter().zip(&subviews.buttons).enumerate()
            {
                let (shell, tab, id) = (shell.clone(), tab.info.id.clone(), subview.id.clone());
                choices = choices.child(
                    // The label in the language the shell draws with (a registrant's bilingual
                    // `OneLine`); a one-language label is the same in both.
                    Button::new(
                        ("subview-button", index),
                        SharedString::from(subview.label.text_in(style.language).to_owned()),
                        button,
                        self.appearance.clone(),
                    )
                    .kind(hbs_ui::ButtonKind::Segment)
                    .selected(index == subviews.active)
                    .on_activate(move |window, cx| {
                        // The press or the key comes from the last frame, which drew this strip for
                        // the active tab with no layer over it. A tab closed or a layer opened since
                        // then refuses the choice, and nothing changes; there is nothing to tell.
                        let _ =
                            shell.update(cx, |shell, cx| shell.set_subview(&tab, &id, window, cx));
                    }),
                );
            }
        }
        let mut strip = strip.child(
            div()
                .debug_selector(|| "shell-editor-toolbar-content".into())
                .min_w_0()
                .flex_1()
                .overflow_hidden()
                .children(tab.toolbar.as_ref().map(|tools| tools.content.clone())),
        );
        if subviews.is_some() {
            strip = strip.child(choices);
        }
        if let Some((id, focus)) = tab.toolbar.as_ref().and_then(|tools| tools.run.as_ref()) {
            let id = *id;
            let shell = shell.clone();
            let reason = self.command_refusal(id, style.language, cx);
            let label = style.language.label("Start run · F4", "실행 시작 · F4");
            strip = strip.child(
                div()
                    .flex_shrink_0()
                    .debug_selector(|| "shell-editor-run".into())
                    .child(
                        Button::new("editor-start-run", label, focus, self.appearance.clone())
                            .icon_only(hbs_ui::icons::Icon::Run)
                            .unavailable(reason)
                            .on_activate(move |window, cx| {
                                let _ = shell.update(cx, |s, cx| s.run_command(id, window, cx));
                            }),
                    ),
            );
        }
        let strip = strip.child(probe(self.frame.clone(), Probe::SubviewStrip));
        div().flex().flex_col().size_full().child(strip).child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .overflow_hidden()
                .child(body)
                .child(probe(self.frame.clone(), Probe::SubviewBody)),
        )
    }
}

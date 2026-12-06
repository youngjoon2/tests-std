//! Showing a registered panel (contract 55; `hbs_shell.md` 55.6): the assembly makes a
//! registered panel the active one of its region and shows it.
//!
//! A child module of `shell`, so it reads the shell's private fields. The panel is one the
//! registry gave the shell; this makes no panel and is no channel between panels.

use super::{CENTER, CenterItem, Shell};
use crate::{Region, ShellError};
use gpui::{Context, SharedString, Window};

impl Shell {
    /// The visible panel's real header menu, for assembled-window fixtures.
    #[cfg(feature = "fixtures")]
    pub fn active_panel_menu_for_test(
        &self,
        region: Region,
    ) -> Option<gpui::Entity<hbs_ui::menu::Menu>> {
        let i = region.index();
        self.layout.regions[i]?;
        let id = self.state.regions[i].active_panel.as_deref()?;
        self.panels[i]
            .iter()
            .find(|panel| panel.id.as_ref() == id)
            .map(|panel| panel.more.clone())
    }

    /// The status bar's own focus handle, for fixtures that put the focus outside every area.
    #[cfg(feature = "fixtures")]
    pub fn status_focus_for_test(&self) -> gpui::FocusHandle {
        self.status_focus.focus_handle()
    }

    /// Opens the region of the registered panel `id` when it is closed, makes the panel the
    /// active entry of its region and, with `focus`, moves focus to that region (55.6). An id
    /// no panel has is `UnknownPanel`; while an overlay is shown it is `OverlayOpen`. Nothing
    /// changes on an error. A change of the layout state (the region opened, its active panel)
    /// sends one `LayoutChanged`. A region hidden for want of space stays open and hidden, and
    /// focus does not move. The assembly is the only caller (contract 4, `interfaces.md` 4.4).
    pub fn activate_panel(
        &mut self,
        id: &str,
        focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        let (region, index) = Region::ALL
            .into_iter()
            .find_map(|region| {
                self.panels[region.index()]
                    .iter()
                    .position(|panel| panel.id.as_ref() == id)
                    .map(|index| (region, index))
            })
            .ok_or_else(|| ShellError::UnknownPanel(SharedString::from(id.to_owned())))?;
        if self.layer.is_some() {
            return Err(ShellError::OverlayOpen);
        }
        let r = region.index();
        // A panel of another area than the maximized one ends the maximize (package UXR-WORK).
        let unmaximized = self.end_maximized_for(region);
        let opened = !self.state.regions[r].open;
        self.state.regions[r].open = true;
        // The document tab that stops being shown when a center panel becomes active.
        let hidden = self.active_tab.clone().filter(|_| r == CENTER);
        let chosen = if r == CENTER {
            // The panel's entry of the center strip, also over an active document tab, and
            // the end of the history (46.3).
            let chosen = self.enter_item(CenterItem::Panel(index), cx);
            self.select_in_strip(cx);
            chosen
        } else {
            let panel = self.panels[r][index].id.to_string();
            let chosen = self.state.regions[r].active_panel.as_ref() != Some(&panel);
            if chosen && let Some(before) = self.active[r] {
                self.shown_before[r] = Some(self.panels[r][before].id.clone());
            }
            self.active[r] = Some(index);
            self.state.regions[r].active_panel = Some(panel);
            chosen
        };
        if opened || unmaximized {
            self.refresh(window, cx, None);
        }
        if opened || chosen {
            self.changed(cx);
        }
        let shown = self.layout.regions[r].is_some();
        let region_focus = self.regions[r].focus_handle();
        let replacing_focused_panel =
            chosen && r != CENTER && region_focus.contains_focused(window, cx);
        if shown && (focus || replacing_focused_panel) {
            window.focus(&region_focus, cx);
        } else if let Some(position) = hidden.and_then(|tab| self.position(&tab)) {
            // Focus stays, unless it was in the document tab no longer drawn (46.4).
            let target = self.focus_target();
            self.documents[position].release_focus(&target, window, cx);
        }
        cx.notify();
        Ok(())
    }
}

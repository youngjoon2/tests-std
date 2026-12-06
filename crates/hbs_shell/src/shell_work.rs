//! The workbench of package UXR-WORK (ADR 0071 decision 5; `ux.md` 1 「패널 옮기기와 영역
//! 최대화」; `hbs_shell.md` 「꾸러미 UXR-WORK」): moving a panel between the left, the right and
//! the bottom region, and maximizing the focused area.
//!
//! A child module of `shell`, so it reads the shell's private fields. A move is a place of the
//! layout state (`LayoutState::places`) and is kept; the maximized area is not.

use super::{CENTER, Shell, status::StatusCell};
use crate::{Availability, CommandContext, OneLine, PanelPlace, Region, ShellError};
use gpui::{Context, SharedString, Window};

/// The labels of the moves in a panel's More menu, by target region (`ux.md` 1).
const MOVE_LABELS: [(Region, hbs_ui::UiPhrase); 3] = [
    (
        Region::Left,
        hbs_ui::UiPhrase::new("Move to the left", "왼쪽으로 옮기기"),
    ),
    (
        Region::Right,
        hbs_ui::UiPhrase::new("Move to the right", "오른쪽으로 옮기기"),
    ),
    (
        Region::Bottom,
        hbs_ui::UiPhrase::new("Move to the bottom", "아래로 옮기기"),
    ),
];

/// The region a move command moves to; `None` for an id that is no move.
fn move_target(id: &str) -> Option<Region> {
    match id {
        crate::PANEL_MOVE_LEFT => Some(Region::Left),
        crate::PANEL_MOVE_RIGHT => Some(Region::Right),
        crate::PANEL_MOVE_BOTTOM => Some(Region::Bottom),
        _ => None,
    }
}

/// Whether the workbench's command `id` (`WORKBENCH_COMMANDS`) can run in `context`; `None` for
/// an id that is none of them. A move needs a movable panel in focus (`쓸 수 없음(옮길 패널에
/// 포커스 없음)`) in another region than the target (`쓸 수 없음(이미 이 영역에 있음)`); the
/// maximize needs an area in focus (`쓸 수 없음(최대화할 영역에 포커스 없음)`) unless one is
/// maximized, which it ends (`ux.md` 1).
pub fn workbench_availability(id: &str, context: &CommandContext) -> Option<Availability> {
    if id == crate::AREA_MAXIMIZE {
        return Some(
            if context.maximized_area.is_some() || context.focused_area.is_some() {
                Availability::Available
            } else {
                Availability::Unavailable(OneLine::no_area_focus())
            },
        );
    }
    let to = move_target(id)?;
    Some(match &context.movable_panel {
        None => Availability::Unavailable(OneLine::no_panel_focus()),
        Some((_, region)) if *region == to => Availability::Unavailable(OneLine::same_region()),
        Some(_) => Availability::Available,
    })
}

impl Shell {
    /// Runs the workbench's command `id` as its registration does (`WORKBENCH_COMMANDS`): its
    /// availability is asked now, with the shell's context, and a command that cannot run is
    /// `Unavailable` with its reason and changes nothing; an id that is none of them is
    /// `UnknownCommand`.
    pub fn run_workbench_command(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        let context = self.command_context();
        match workbench_availability(id, &context) {
            None => Err(ShellError::UnknownCommand(id.to_owned().into())),
            Some(Availability::Unavailable(reason)) => Err(ShellError::Unavailable {
                id: id.to_owned().into(),
                reason,
            }),
            Some(Availability::Available) => {
                if let Some(to) = move_target(id) {
                    match context.movable_panel {
                        Some((panel, _)) => self.move_panel(&panel, to, window, cx),
                        None => Ok(()),
                    }
                } else {
                    self.toggle_maximized_area(window, cx);
                    Ok(())
                }
            }
        }
    }

    /// The region and the index in it of the panel `id`; `None` for an id no panel has.
    pub(super) fn locate(&self, id: &str) -> Option<(Region, usize)> {
        Region::ALL.into_iter().find_map(|region| {
            self.panels[region.index()]
                .iter()
                .position(|panel| panel.id.as_ref() == id)
                .map(|index| (region, index))
        })
    }

    /// The region the registered panel `id` is in now; `None` for an id no panel has.
    pub fn panel_region(&self, id: &str) -> Option<Region> {
        self.locate(id).map(|(region, _)| region)
    }

    /// The places of the layout state: every panel of a movable region that is in another
    /// movable region than its own, in the order of the regions and of the panels in them.
    pub(super) fn places_now(&self) -> Vec<PanelPlace> {
        Region::MOVABLE
            .into_iter()
            .flat_map(|region| {
                self.panels[region.index()]
                    .iter()
                    .filter(move |panel| panel.home.is_movable() && panel.home != region)
                    .map(move |panel| PanelPlace {
                        panel: panel.id.to_string(),
                        region,
                    })
            })
            .collect()
    }

    /// Watches the focus of the status bar's cells: a focused cell scrolls into view. Made
    /// anew with the cells.
    pub(super) fn watch_cells(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cell_watch = self
            .cells
            .iter()
            .enumerate()
            .map(|(i, cell)| {
                cx.on_focus_in(&cell.focus, window, move |shell, _, cx| {
                    shell.status_scroll.scroll_to_item(i);
                    cx.notify();
                })
            })
            .collect();
    }

    /// The panel that has the focus when it is one a person can move: the active panel of the
    /// last focused region, a movable region, when that region is drawn and the panel's own
    /// region is movable too.
    pub(super) fn movable_focused_panel(&self) -> Option<SharedString> {
        let region = self.area_focus?;
        let i = region.index();
        if !region.is_movable() || self.layout.regions[i].is_none() {
            return None;
        }
        let panel = self.panels[i].get(self.active[i]?)?;
        panel.home.is_movable().then(|| panel.id.clone())
    }

    /// The button of the maximized area's header, drawn selected (`ux.md` 1: "최대화한 영역의
    /// 머리에 켜진 모양의 같은 단추"): a press goes back to the normal layout. `None` while
    /// `region` is not the maximized area.
    pub(super) fn maximized_button(
        &self,
        region: Region,
        language: hbs_ui::UiLanguage,
        shell: &gpui::WeakEntity<Self>,
    ) -> Option<gpui::AnyElement> {
        use gpui::prelude::*;
        if self.maximized_area != Some(region) {
            return None;
        }
        let title = crate::WORKBENCH_COMMANDS
            .iter()
            .find(|(id, _)| *id == crate::AREA_MAXIMIZE)
            .map_or(crate::AREA_MAXIMIZE, |(_, title)| title.text(language));
        let shell = shell.clone();
        Some(
            gpui::div()
                .flex_shrink_0()
                .debug_selector(|| "shell-maximized-button".into())
                .child(
                    hbs_ui::Button::new(
                        "maximized-area",
                        title,
                        &self.maximize_focus,
                        self.appearance.clone(),
                    )
                    .icon_only(hbs_ui::icons::Icon::Square)
                    .selected(true)
                    .on_activate(move |window, cx| {
                        let _ = shell.update(cx, |shell, cx| {
                            if shell.layer.is_none() && shell.maximized_area.is_some() {
                                shell.toggle_maximized_area(window, cx);
                            }
                        });
                    }),
                )
                .into_any_element(),
        )
    }

    /// The maximized area; `None` while the layout is the normal one.
    pub fn maximized_area(&self) -> Option<Region> {
        self.maximized_area
    }

    /// Maximizes the last focused area, or goes back to the normal layout while one is
    /// maximized (`ux.md` 1 「영역 최대화」). The title bar and the status bar stay. Nothing is
    /// kept: the layout state does not change and no `LayoutChanged` is sent.
    pub(super) fn toggle_maximized_area(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.maximized_area = match self.maximized_area {
            Some(_) => None,
            None => self.area_focus,
        };
        self.refresh(window, cx, None);
        if let Some(region) = self.maximized_area {
            let focus = self.regions[region.index()].focus_handle();
            if !focus.contains_focused(window, cx) {
                window.focus(&focus, cx);
            }
        }
    }

    /// Ends the maximized area when one other than `region` is maximized: showing a panel of
    /// another area shows the normal layout (`ux.md` 1). `true` when it ended.
    pub(super) fn end_maximized_for(&mut self, region: Region) -> bool {
        if self.maximized_area.is_some_and(|area| area != region) {
            self.maximized_area = None;
            true
        } else {
            false
        }
    }

    /// Moves the registered panel `id` to the region `to` (`ux.md` 1 「패널 옮기기와 영역
    /// 최대화」): it is shown there, last among that region's panels, with the focus; the region
    /// it left shows the panel it showed before, or its first, or closes when none is left. The status bar's switch of
    /// the panel stands with that region's. The place is part of the layout state, which sends
    /// one `LayoutChanged`. A maximized area ends.
    ///
    /// Refused, with nothing changed: an id no panel has (`UnknownPanel`), an overlay shown
    /// (`OverlayOpen`), a panel of the center or of the auxiliary region or a target that is
    /// neither the left, the right nor the bottom (`PanelNotMovable`), the region the panel is
    /// in (`Unavailable` with the move's command id and `이미 이 영역에 있음`).
    pub fn move_panel(
        &mut self,
        id: &str,
        to: Region,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        let id: SharedString = id.to_owned().into();
        let (from, index) = self
            .locate(&id)
            .ok_or_else(|| ShellError::UnknownPanel(id.clone()))?;
        if self.layer.is_some() {
            return Err(ShellError::OverlayOpen);
        }
        if !from.is_movable()
            || !to.is_movable()
            || !self.panels[from.index()][index].home.is_movable()
        {
            return Err(ShellError::PanelNotMovable(id));
        }
        if from == to {
            let command = match to {
                Region::Left => crate::PANEL_MOVE_LEFT,
                Region::Right => crate::PANEL_MOVE_RIGHT,
                _ => crate::PANEL_MOVE_BOTTOM,
            };
            return Err(ShellError::Unavailable {
                id: command.into(),
                reason: OneLine::same_region(),
            });
        }
        let (f, t) = (from.index(), to.index());
        // Focus inside the panel's view stays on it; focus on the region it left goes with it.
        let left_focus = self.regions[f].focus_handle();
        let region_focused = left_focus.is_focused(window);
        let view_focused = !region_focused
            && self.active[f] == Some(index)
            && left_focus.contains_focused(window, cx);
        let panel = self.panels[f].remove(index);
        // The region shows the panel it showed before the moved one, or its first.
        let before = self.shown_before[f]
            .take()
            .and_then(|id| self.panels[f].iter().position(|panel| panel.id == id));
        self.active[f] = match self.active[f] {
            Some(active) if active == index => {
                before.or_else(|| (!self.panels[f].is_empty()).then_some(0))
            }
            Some(active) if active > index => Some(active - 1),
            other => other,
        };
        match self.active[f] {
            Some(active) => {
                self.state.regions[f].active_panel = Some(self.panels[f][active].id.to_string());
            }
            None => {
                self.state.regions[f].active_panel = None;
                self.state.regions[f].open = false;
            }
        }
        if let Some(shown) = self.active[t] {
            self.shown_before[t] = Some(self.panels[t][shown].id.clone());
        }
        self.panels[t].push(panel);
        self.active[t] = Some(self.panels[t].len() - 1);
        self.state.regions[t].active_panel = Some(id.to_string());
        self.state.regions[t].open = true;
        self.state.places = self.places_now();
        self.maximized_area = None;
        self.cells = StatusCell::for_panels(&self.panels, self.status.len(), cx);
        self.watch_cells(window, cx);
        self.refresh(window, cx, None);
        self.changed(cx);
        if self.layout.regions[t].is_some() && !view_focused {
            window.focus(&self.regions[t].focus_handle(), cx);
        }
        Ok(())
    }

    /// The moves of the More menu of the panel at `index` of `region`, for a movable panel:
    /// one per movable region, the one it is in off with `쓸 수 없음(이미 이 영역에 있음)`
    /// (`ux.md` 1). None for a panel of the center or of the auxiliary region.
    pub(super) fn move_rows(
        &self,
        region: Region,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Vec<crate::PanelMenuItem> {
        let panel = &self.panels[region.index()][index];
        if region.index() == CENTER || !region.is_movable() || !panel.home.is_movable() {
            return Vec::new();
        }
        let shell = cx.weak_entity();
        MOVE_LABELS
            .iter()
            .filter_map(|(to, label)| {
                let entry = hbs_ui::menu::MenuEntry::new(label.korean)
                    .with_english(Some(label.english.into()));
                let entry = if *to == region {
                    let reason = OneLine::same_region();
                    let [en, ko] =
                        [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "Unavailable ({})",
                                "쓸 수 없음({})",
                                reason.text_in(lang)
                            )
                        });
                    // An entry whose reason cannot be made is left out: never drawn on
                    // without its reason.
                    entry.disabled_in(en, ko).ok()?
                } else {
                    entry
                };
                let to = *to;
                let id = panel.id.clone();
                let shell = shell.clone();
                Some(crate::PanelMenuItem::new(entry, move |_, window, cx| {
                    // The entry is on only for a move that can run when the menu opened; a
                    // refusal after (an overlay opened meanwhile) changes nothing.
                    let _ = shell.update(cx, |s, cx| s.move_panel(&id, to, window, cx));
                }))
            })
            .collect()
    }
}

//! Panel switches and document indicators in the status bar. The fixed safety action
//! remains visible while the rest of the bar scrolls in a narrow window.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Panel(Region, usize),
    Diagnostic(usize),
    Spacer,
    Item(usize),
    Caret,
    Bench,
    Choice(usize),
}

pub(super) struct StatusCell {
    pub kind: Slot,
    pub focus: FocusHandle,
}

impl StatusCell {
    pub fn for_panels(panels: &[Vec<Content>; 5], items: usize, cx: &mut App) -> Vec<Self> {
        let mut kinds = Vec::new();
        let buttons = |r: Region| (0..panels[r.index()].len()).map(move |i| Slot::Panel(r, i));
        kinds.extend(buttons(Region::Left));
        kinds.extend([Slot::Diagnostic(0), Slot::Diagnostic(1), Slot::Spacer]);
        kinds.extend((0..items).map(Slot::Item));
        kinds.extend([Slot::Caret, Slot::Bench]);
        kinds.extend((0..3).map(Slot::Choice));
        for r in [Region::Bottom, Region::Right, Region::Auxiliary] {
            kinds.extend(buttons(r));
        }
        kinds
            .into_iter()
            .enumerate()
            .map(|(i, kind)| Self {
                kind,
                // A registered item supplies its own focusable control; the shell's
                // wrapping handle groups and reveals it without creating another stop.
                focus: if matches!(kind, Slot::Item(_)) {
                    cx.focus_handle()
                } else {
                    focus_handle(i as isize + 1, cx)
                },
            })
            .collect()
    }
}

impl Shell {
    /// Current source-view values prepared by the assembly. Missing diagnostics or a
    /// missing caret occupy no space. A zero can only come from a completed check.
    pub fn set_document_indicators(
        &mut self,
        diagnostics: [Option<SharedString>; 2],
        caret: Option<(usize, usize)>,
        cx: &mut Context<Self>,
    ) {
        if self.diagnostics != diagnostics || self.caret != caret {
            self.diagnostics = diagnostics;
            self.caret = caret;
            cx.notify();
        }
    }

    fn status_cell(
        &self,
        i: usize,
        cell: &StatusCell,
        style: UiStyle,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let wrap = div()
            .id(("status-cell", i))
            .flex_shrink_0()
            .flex()
            .items_center()
            .h_full();
        let lang = style.language;
        match cell.kind {
            Slot::Panel(r, index) => {
                let panel = &self.panels[r.index()][index];
                let id = panel.id.clone();
                let active = self.active[r.index()] == Some(index);
                let visibility = self.layout.visibility[r.index()];
                let selected = active && visibility == Visibility::Open;
                let limited = active && visibility == Visibility::SpaceLimited;
                let mut label = panel.title.to_string();
                if let Some(key) = panel.shortcut {
                    label.push_str("  ");
                    label.push_str(key);
                }
                if limited {
                    label.push_str(lang.label(" · Limited space", " · 공간 부족"));
                }
                let button = Button::new(
                    ("dock-button", i),
                    label,
                    &cell.focus,
                    self.appearance.clone(),
                )
                .icon_only(panel.icon)
                .selected(selected)
                .on_activate({
                    let weak = cx.weak_entity();
                    let id = id.clone();
                    move |window, cx| {
                        let _ = weak.update(cx, |shell, cx| {
                            if shell.layer.is_some() {
                                return;
                            }
                            if shell.active[r.index()] == Some(index)
                                && shell.state.regions[r.index()].open
                            {
                                shell.set_open(r, false, window, cx);
                            } else {
                                // The id and index come from this shell's registration.
                                let _ = shell.activate_panel(&id, false, window, cx);
                            }
                        });
                    }
                });
                let button = div()
                    .when(selected, |d| {
                        let id = id.clone();
                        d.debug_selector(move || format!("shell-dock-selected-{id}"))
                    })
                    .child(button);
                wrap.debug_selector(move || format!("shell-dock-button-{id}"))
                    .child(button)
                    .when(limited, |row| {
                        row.text_size(px(style.metrics.secondary_size()))
                            .text_color(style.theme.color(Token::TextMuted))
                            .child(hbs_ui::painted_text(
                                lang.label("Limited space", "공간 부족"),
                            ))
                    })
                    .into_any_element()
            }
            Slot::Diagnostic(n) => {
                let icon = [Icon::Error, Icon::Warning][n];
                wrap.children(
                    self.active_tab
                        .as_ref()
                        .and(self.diagnostics[n].as_ref())
                        .map(|label| {
                            Button::new(
                                ("status-diagnostic", n),
                                label.clone(),
                                &cell.focus,
                                self.appearance.clone(),
                            )
                            .status_item()
                            .icon(icon)
                            .on_activate(|window, cx| {
                                window.dispatch_action(Box::new(ShowProblems), cx)
                            })
                        }),
                )
                .into_any_element()
            }
            Slot::Spacer => div()
                .flex_1()
                .min_w(px(style.metrics.space()))
                .into_any_element(),
            Slot::Item(index) => wrap
                .track_focus(&cell.focus)
                .tab_index(i as isize + 1)
                .tab_stop(false)
                .tab_group()
                .child(self.status[index].clone())
                .into_any_element(),
            Slot::Caret => wrap
                .text_size(px(style.metrics.secondary_size()))
                .text_color(style.theme.color(Token::TextMuted))
                .children(
                    self.active_tab
                        .as_ref()
                        .and(self.caret)
                        .map(|(line, column)| {
                            hbs_ui::painted_text(hbs_ui::ui_format!(
                                lang,
                                "Ln {line}, Col {column}",
                                "{line}줄, {column}칸"
                            ))
                        }),
                )
                .into_any_element(),
            Slot::Bench => {
                if let Some(label) = &self.bench_status {
                    let label = label.clone();
                    let selector = format!("bench-status-{label}");
                    wrap.debug_selector(move || selector.clone())
                        .children(
                            hbs_ui::StatusLabel::new(
                                label,
                                self.bench_style.icon,
                                self.bench_style.tone,
                                self.appearance.clone(),
                            )
                            .ok(),
                        )
                        .into_any_element()
                } else {
                    wrap.into_any_element()
                }
            }
            Slot::Choice(index) => {
                let (choice, id) = [
                    (ContextChoice::Dut, "status-pick-dut"),
                    (ContextChoice::Bench, "status-pick-bench"),
                    (ContextChoice::Target, "status-pick-target"),
                ][index];
                wrap.children(self.choice_labels.as_ref().map(|(labels, enabled)| {
                    let weak = cx.weak_entity();
                    Button::new(
                        id,
                        context_label(&labels[index], self.choice_restored[index], lang),
                        &cell.focus,
                        self.appearance.clone(),
                    )
                    .status_item()
                    .disabled(!*enabled)
                    .on_activate(move |_, cx| {
                        let _ = weak.update(cx, |_, cx| cx.emit(choice));
                    })
                }))
                .into_any_element()
            }
        }
    }

    pub(super) fn status_bar(
        &self,
        style: UiStyle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let focused_item = self
            .cells
            .iter()
            .position(|cell| cell.focus.contains_focused(window, cx));
        let mut row = div()
            .id("status-scroll")
            .debug_selector(|| "shell-status-scroll".into())
            .flex()
            .min_w_0()
            .flex_1()
            .h_full()
            .items_center()
            .overflow_x_scroll()
            .track_scroll(&self.status_scroll);
        for (i, cell) in self.cells.iter().enumerate() {
            row = row.child(self.status_cell(i, cell, style, cx));
        }
        let mut content = div()
            .flex()
            .items_center()
            .size_full()
            .border_t_1()
            .border_color(style.theme.color(Token::BorderVariant));
        if self.safety_drawn() {
            content = content.child(
                div()
                    .debug_selector(|| "shell-safe-first".into())
                    .flex_shrink_0()
                    .child(
                        Button::new(
                            "bench-safe",
                            style.language.label("Make safe", "안전 상태로"),
                            &self.safety_focus,
                            self.appearance.clone(),
                        )
                        .unavailable(self.safety_reason.as_ref().map(|reason| {
                            SharedString::from(hbs_ui::ui_format!(
                                style.language,
                                "Unavailable ({reason})",
                                "쓸 수 없음({reason})"
                            ))
                        }))
                        .on_activate(|window, cx| {
                            window.dispatch_action(Box::new(crate::MakeSafe), cx)
                        }),
                    ),
            );
        }
        let scroll = self.status_scroll.clone();
        let weak = cx.weak_entity();
        place(
            self.status_focus
                .element("status", style, content.child(row))
                .bg(style.theme.color(Token::StatusBarBackground))
                .child(probe(self.frame.clone(), Probe::Status))
                .child(
                    canvas(
                        |_, _, _| {},
                        move |_, _, _, cx| {
                            // A resize can clip the focused item without a new focus event.
                            let Some((index, item)) = focused_item
                                .and_then(|i| scroll.bounds_for_item(i).map(|b| (i, b)))
                            else {
                                return;
                            };
                            let viewport = scroll.bounds();
                            let left = item.left() + scroll.offset().x;
                            let right = item.right() + scroll.offset().x;
                            let clipped = if item.size.width > viewport.size.width {
                                (left - viewport.left()).abs() > px(0.01)
                            } else {
                                left < viewport.left() - px(0.01)
                                    || right > viewport.right() + px(0.01)
                            };
                            if clipped {
                                scroll.scroll_to_item(index);
                                let _ = weak.update(cx, |_, cx| cx.notify());
                            }
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                ),
            self.layout.status,
        )
    }

    pub(super) fn dock_header(
        &self,
        region: Region,
        index: usize,
        style: UiStyle,
        shell: &WeakEntity<Self>,
    ) -> impl IntoElement {
        let panel = &self.panels[region.index()][index];
        let key = panel.id.clone();
        let header = div()
            .debug_selector(move || format!("shell-dock-header-{key}"))
            .flex()
            .items_center()
            .flex_shrink_0()
            .min_w_0()
            .h(px(style.metrics.tab_height()))
            .px(px(style.metrics.padding()))
            .gap(px(style.metrics.space()))
            .border_b_1()
            .border_color(style.theme.color(Token::BorderVariant))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(div().min_w_0().flex_1().child(TruncatedLabel::new(
                ("dock-title", region.index()),
                panel.title.clone(),
                self.appearance.clone(),
            )));
        let close = shell.clone();
        header
            .children(panel.menu_group.and_then(|group| {
                self.header_menus
                    .iter()
                    .find(|(g, _)| *g == group)
                    .map(|(_, menu)| {
                        let id = panel.id.clone();
                        div()
                            .flex_shrink_0()
                            .debug_selector(move || format!("shell-panel-menu-{id}"))
                            .child(menu.clone())
                    })
            }))
            .child(
                Button::new(
                    ("dock-close", region.index()),
                    hbs_ui::ui_format!(
                        style.language,
                        "Close {} panel",
                        "{} 패널 닫기",
                        panel.title
                    ),
                    &self.header_focus[region.index()],
                    self.appearance.clone(),
                )
                .icon_only(Icon::Close)
                .on_activate(move |window, cx| {
                    let _ = close.update(cx, |shell, cx| shell.set_open(region, false, window, cx));
                }),
            )
    }

    pub(super) fn watch_header_menus(&self, window: &mut Window, cx: &mut Context<Self>) {
        for (group, menu) in &self.header_menus {
            let group = *group;
            let header = menu.clone();
            cx.observe_in(&self.menu, window, move |_, bar, window, cx| {
                if let Some(range) = group_range(bar.read(cx), group) {
                    let entries = &bar.read(cx).entries()[range];
                    if entries != header.read(cx).entries() {
                        let entries = entries.to_vec();
                        header.update(cx, |menu, cx| {
                            if menu.is_open() {
                                menu.refresh_open_entries(entries, cx);
                            } else {
                                menu.set_entries(entries, window, cx);
                            }
                        });
                    }
                }
            })
            .detach();
            cx.subscribe_in(menu, window, |shell, _, _: &MenuOpened, window, cx| {
                shell.sync_open_menu(window, cx);
            })
            .detach();
            // The title bar's initial entries may already be current.
            if let Some(range) = group_range(self.menu.read(cx), group) {
                let entries = self.menu.read(cx).entries()[range].to_vec();
                menu.update(cx, |menu, cx| menu.set_entries(entries, window, cx));
            }
            cx.subscribe_in(
                menu,
                window,
                move |shell, _, event: &MenuSelected, window, cx| {
                    if let Some(range) = group_range(shell.menu.read(cx), group) {
                        let index = range.start + event.index;
                        if range.contains(&index) {
                            shell.choose_menu_entry(index, event.child, window, cx);
                        }
                    }
                },
            )
            .detach();
        }
    }
}
fn group_range(menu: &Menu, group: hbs_ui::UiPhrase) -> Option<std::ops::Range<usize>> {
    let groups = menu.groups();
    let index = groups.iter().position(|(g, _)| *g == group)?;
    let start = groups[index].1;
    let end = groups
        .get(index + 1)
        .map_or(menu.entries().len(), |(_, first)| *first);
    (start <= end && end <= menu.entries().len()).then_some(start..end)
}

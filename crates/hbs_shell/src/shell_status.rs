//! Panel switches and document indicators in the status bar. The fixed safety action
//! remains visible while the rest of the bar scrolls in a narrow window.
use super::*;

/// How far a focused item may stand past the status bar's edge before the bar scrolls it into
/// view: a rounding tolerance, not a dimension.
const CLIP_TOLERANCE: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Panel(Region, usize),
    Diagnostic(usize),
    /// The rest of the document group after the counts: the check state, the packs and the
    /// breakpoints' note of the active document (contract change UXR-C2, `ux.md` 1 「문서 묶음」;
    /// package UXR-RUN2), the view the assembly gives.
    DocumentFacts,
    Spacer,
    /// The pending-key item (contract change KEY-C, `hbs_shell.md` KEY-C 6).
    Keys,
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
        kinds.extend((0..hbs_ui::icons::DiagnosticKind::ALL.len()).map(Slot::Diagnostic));
        kinds.extend([Slot::DocumentFacts, Slot::Spacer, Slot::Keys]);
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
    /// The view of the active document's facts the document group shows after its counts (the
    /// check state, the packs, the breakpoints' note: contract change UXR-C2, `ux.md` 1 「문서
    /// 묶음」; package UXR-RUN2), or `None` when the active tab has none. The shell only places
    /// it, and only while a document tab is active.
    pub fn set_document_facts(&mut self, facts: Option<gpui::AnyView>, cx: &mut Context<Self>) {
        let same = match (&self.document_facts, &facts) {
            (Some(a), Some(b)) => a.entity_id() == b.entity_id(),
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.document_facts = facts;
            cx.notify();
        }
    }

    /// Current source-view values prepared by the assembly. Missing diagnostics or a
    /// missing caret occupy no space. A zero can only come from a completed check.
    pub fn set_document_indicators(
        &mut self,
        diagnostics: [Option<DiagnosticCount>; 4],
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
        // The button already contributes its own border and padding at each edge.
        let button_gap = style.metrics.gap(hbs_ui::metrics::Space::Hair);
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
                // The key the registered table runs the panel's action with (KEY-C 5).
                if let Some(key) = panel.key_of.and_then(|id| self.shown_keys.get(id)) {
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
                .status_item()
                .selected(selected)
                .on_activate({
                    let weak = cx.weak_entity();
                    let id = id.clone();
                    move |window, cx| {
                        let _ = weak.update(cx, |shell, cx| {
                            if shell.layer.is_some() {
                                return;
                            }
                            // A panel behind the maximized area is shown, not closed: the
                            // switch ends the maximize (`ux.md` 1, package UXR-WORK).
                            if shell.active[r.index()] == Some(index)
                                && shell.state.regions[r.index()].open
                                && shell.layout.visibility[r.index()] != Visibility::BehindMaximized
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
                wrap.mr(button_gap)
                    .debug_selector(move || format!("shell-dock-button-{id}"))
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
                let kind = hbs_ui::icons::DiagnosticKind::ALL[n];
                let count = self
                    .active_tab
                    .as_ref()
                    .and(self.diagnostics[n].as_ref())
                    .filter(|count| count.number.as_ref() != "0" || kind.shows_zero());
                wrap.when_some(count, |wrap, indicator| {
                    let zero = indicator.number.as_ref() == "0";
                    wrap.mr(button_gap)
                        .debug_selector(move || format!("shell-status-diagnostic-{kind:?}"))
                        .child(
                            Button::new(
                                ("status-diagnostic", n),
                                indicator.number.clone(),
                                &cell.focus,
                                self.appearance.clone(),
                            )
                            .status_item()
                            .tooltip_label(indicator.tooltip.clone())
                            .icon(kind.icon())
                            .icon_color(if zero { Token::TextMuted } else { kind.color() })
                            .on_activate(|window, cx| {
                                window.dispatch_action(
                                    Box::new(crate::RunCommand {
                                        id: crate::PROBLEMS_SHOW.into(),
                                    }),
                                    cx,
                                )
                            }),
                        )
                })
                .into_any_element()
            }
            // A name of the group gives its room first, down to its least width; its state icons
            // and words stay whole: the group shrinks no further than that, and the bar scrolls
            // (`ux.md` 1 「문서 묶음」).
            Slot::DocumentFacts => wrap
                .flex_shrink(1.)
                .debug_selector(|| "shell-status-document-facts".into())
                .children(
                    self.active_tab
                        .as_ref()
                        .and(self.document_facts.clone())
                        .map(|facts| div().ml(button_gap).flex().child(facts)),
                )
                .into_any_element(),
            Slot::Spacer => div()
                .flex_1()
                .min_w(px(style.metrics.space()))
                .into_any_element(),
            // The keys pending in this window, or the keys no binding continued, until the
            // next key (`hbs_keymap.md` 9.4): what `pending_changed` worked out, not computed
            // here. No remaining time is counted.
            Slot::Keys => wrap
                .debug_selector(|| "shell-status-keys".into())
                .children(self.key_wait.text_in(lang).map(|text| {
                    let tooltip = self.key_wait.tooltip_in(lang).unwrap_or_default();
                    wrap_label(text, tooltip, self.appearance.clone())
                }))
                .into_any_element(),
            Slot::Item(index) => wrap
                .track_focus(&cell.focus)
                .tab_index(i as isize + 1)
                .tab_stop(false)
                .tab_group()
                .child(self.status[index].clone())
                .into_any_element(),
            // A press runs the registrant's `줄로 가기` (package UXR-NAV's last item, UXR-FIN), as
            // its key does: the command judges and refuses as the key's way.
            Slot::Caret => wrap
                .debug_selector(|| "shell-status-caret".into())
                .children(
                    self.active_tab
                        .as_ref()
                        .and(self.caret)
                        .map(|(line, column)| {
                            Button::new(
                                "status-caret",
                                hbs_ui::ui_format!(
                                    lang,
                                    "Ln {line}, Col {column}",
                                    "{line}줄, {column}칸"
                                ),
                                &cell.focus,
                                self.appearance.clone(),
                            )
                            .status_item()
                            .tooltip_label(lang.label("Go to line", "줄로 가기"))
                            .on_activate(|window, cx| {
                                window.dispatch_action(
                                    Box::new(crate::RunCommand {
                                        id: crate::EDITOR_GO_TO_LINE.into(),
                                    }),
                                    cx,
                                )
                            })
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
                            .ok()
                            .map(hbs_ui::StatusLabel::status_bar),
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
                // A name shortens before the bar scrolls (review L11); the whole name stays in
                // the tooltip.
                wrap.flex_shrink(1.)
                    .min_w_0()
                    .when_some(self.choice_labels.as_ref(), |wrap, (labels, reason)| {
                        let weak = cx.weak_entity();
                        wrap.mr(button_gap).child(
                            Button::new(
                                id,
                                context_label(&labels[index], self.choice_restored[index], lang),
                                &cell.focus,
                                self.appearance.clone(),
                            )
                            .status_item()
                            .shrink_label()
                            .disabled_reason(reason.clone())
                            .on_activate(move |_, cx| {
                                let _ = weak.update(cx, |_, cx| cx.emit(choice));
                            }),
                        )
                    })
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
        let right_first = if self.panels[Region::Right.index()].is_empty() {
            Region::Auxiliary
        } else {
            Region::Right
        };
        for (i, cell) in self.cells.iter().enumerate() {
            // The bottom panels' switches and the right ones' are two groups (review L19).
            let start_group = matches!(
                cell.kind,
                Slot::Diagnostic(0) | Slot::Choice(0) | Slot::Panel(Region::Bottom, 0)
            ) || cell.kind == Slot::Panel(right_first, 0);
            let choice = matches!(cell.kind, Slot::Choice(_));
            let facts = cell.kind == Slot::DocumentFacts;
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .when(!choice && !facts, |cell| cell.flex_shrink_0())
                    .when(choice, |cell| cell.flex_shrink(1.).min_w_0())
                    .when(facts, |cell| cell.flex_shrink(1.))
                    .when(cell.kind == Slot::Spacer, |spacer| spacer.flex_1())
                    .when(start_group, |group| {
                        group.child(
                            div()
                                .w(px(style.metrics.line()))
                                .h(px(style.metrics.icon_size()))
                                .mx(
                                    (style.metrics.status_group_gap() - px(style.metrics.line()))
                                        / 2.,
                                )
                                .bg(style.theme.color(Token::BorderVariant)),
                        )
                    })
                    .child(self.status_cell(i, cell, style, cx)),
            );
        }
        let mut content = div()
            .px(style.metrics.gap(hbs_ui::metrics::Space::Gap))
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
                .element(
                    "status",
                    style,
                    // Items wider than the bar scroll it with the kit's bar (BB3-UI F1).
                    content.child(
                        div()
                            .relative()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(row)
                            .child(self.status_bar.element(style)),
                    ),
                )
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
                                (left - viewport.left()).abs() > px(CLIP_TOLERANCE)
                            } else {
                                left < viewport.left() - px(CLIP_TOLERANCE)
                                    || right > viewport.right() + px(CLIP_TOLERANCE)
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
        maximized: Option<AnyElement>,
    ) -> impl IntoElement {
        let panel = &self.panels[region.index()][index];
        let key = panel.id.clone();
        let title_id = panel.id.clone();
        let subtitle_id = panel.id.clone();
        let menu_id = panel.id.clone();
        let parts = panel.header.as_ref();
        let tools = parts.and_then(|header| header.tools.as_ref());
        let gap = style.metrics.gap(hbs_ui::metrics::Space::Tight);
        let names = div()
            .min_w_0()
            .flex_1()
            .flex()
            .items_center()
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
            .overflow_hidden()
            .child(
                div()
                    .debug_selector(move || format!("shell-panel-title-{title_id}"))
                    .min_w_0()
                    .child(
                        hbs_ui::TruncatedLabel::new(
                            "panel-header-title",
                            panel.title.to_uppercase(),
                            self.appearance.clone(),
                        )
                        // In the text colour, not muted: a Korean title has no capitals to
                        // stand out by, and is not weaker than its subtitle (review L20).
                        .heading()
                        .color(Token::Text),
                    ),
            )
            .child(
                div()
                    .debug_selector(move || format!("shell-panel-subtitle-{subtitle_id}"))
                    .min_w_0()
                    .flex_1()
                    .overflow_hidden()
                    .text_size(px(style.metrics.body_size()))
                    .text_color(style.theme.color(Token::TextMuted))
                    .children(parts.and_then(|p| p.subtitle.clone())),
            );
        div()
            .debug_selector(move || format!("shell-dock-header-{key}"))
            .flex()
            .items_center()
            .flex_shrink_0()
            .min_w_0()
            .h(px(style.metrics.header_height()))
            // The title stands on the region's start line (review L2).
            .pl(style.metrics.start_line())
            .pr(style.metrics.gap(hbs_ui::metrics::Space::Tight))
            .gap(gap)
            .border_b_1()
            .border_color(style.theme.color(Token::BorderVariant))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .relative()
                    .flex()
                    .items_center()
                    .gap(gap)
                    .child(names)
                    .children(tools.map(|tools| {
                        // No scroll in a header (review L11): the tools' row
                        // (`UiStyle::header_tools`) hides the whole controls that do not fit,
                        // and every one of them is also in the panel's More menu.
                        let id = panel.id.clone();
                        div()
                            .id(("panel-header-tools", region.index()))
                            .debug_selector(move || format!("shell-panel-tools-{id}"))
                            .min_w_0()
                            .flex()
                            .overflow_hidden()
                            .child(tools.view.clone())
                    })),
            )
            .children(maximized)
            .child(
                div()
                    .flex_shrink_0()
                    .debug_selector(move || format!("shell-panel-menu-{menu_id}"))
                    .child(panel.more.clone()),
            )
    }

    /// Watches the More menu of every panel. The watch names the panel by its id, not by its
    /// place, so a moved panel's menu still finds it (package UXR-WORK).
    pub(super) fn watch_header_menus(&self, window: &mut Window, cx: &mut Context<Self>) {
        for region in Region::ALL {
            for panel in &self.panels[region.index()] {
                let id = panel.id.clone();
                cx.subscribe_in(
                    &panel.more,
                    window,
                    move |shell, _, _: &MenuOpened, window, cx| {
                        shell.sync_open_menu(window, cx);
                        if let Some((region, index)) = shell.locate(&id) {
                            shell.populate_header_menu(region, index, cx);
                        }
                    },
                )
                .detach();
                let id = panel.id.clone();
                cx.subscribe_in(
                    &panel.more,
                    window,
                    move |shell, _, event: &MenuSelected, window, cx| {
                        let Some((region, index)) = shell.locate(&id) else {
                            return;
                        };
                        let panel = &shell.panels[region.index()][index];
                        if let Some(item) = panel.menu_rows.get(event.index) {
                            let choose = item.choose.clone();
                            let child = event.child;
                            window.defer(cx, move |w, cx| choose(child, w, cx));
                        } else if event.index == panel.menu_rows.len() {
                            shell.set_open(region, false, window, cx);
                        }
                    },
                )
                .detach();
            }
        }
    }

    fn populate_header_menu(&mut self, region: Region, index: usize, cx: &mut Context<Self>) {
        let panel = &self.panels[region.index()][index];
        let mut rows = panel
            .header
            .as_ref()
            .and_then(|parts| parts.more.as_ref())
            .map_or_else(Vec::new, |items| items(cx));
        // The registered commands the header names (package UXR-RUN), judged now as the
        // palette judges them.
        let commands = panel
            .header
            .as_ref()
            .map(|parts| parts.commands.clone())
            .unwrap_or_default();
        for (label, id) in commands {
            let entry =
                hbs_ui::menu::MenuEntry::new(label.korean).with_english(Some(label.english.into()));
            let entry = match self.command_reason(id, cx) {
                Some(reason) => {
                    let [en, ko] =
                        [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "Unavailable ({})",
                                "쓸 수 없음({})",
                                reason.text_in(lang)
                            )
                        });
                    // An entry whose reason cannot be made is left out: it is never drawn on
                    // without its reason (fix round 2).
                    match entry.disabled_in(en, ko) {
                        Ok(off) => off,
                        Err(_) => continue,
                    }
                }
                None => entry,
            };
            let target = cx.weak_entity();
            rows.push(crate::PanelMenuItem::new(entry, move |_, window, cx| {
                let _ = target.update(cx, |s, cx| s.menu_command(id, window, cx));
            }));
        }
        let panel = &self.panels[region.index()][index];
        if let Some((group, commands)) = panel.menu_group
            && let Some(range) = group_range(self.menu.read(cx), group)
        {
            let shell = cx.weak_entity();
            let indices: Vec<_> = if commands.is_empty() {
                range.collect()
            } else {
                commands
                    .iter()
                    .filter_map(|id| {
                        range
                            .clone()
                            .find(|&i| self.menu_items[i].command.as_deref() == Some(*id))
                    })
                    .collect()
            };
            for i in indices {
                let target = shell.clone();
                rows.push(crate::PanelMenuItem::new(
                    self.menu.read(cx).entries()[i].clone(),
                    move |child, window, cx| {
                        let _ =
                            target.update(cx, |s, cx| s.choose_menu_entry(i, child, window, cx));
                    },
                ));
            }
        }
        // The moves of a movable panel, before Close (package UXR-WORK, `ux.md` 1).
        rows.extend(self.move_rows(region, index, cx));
        let panel = &self.panels[region.index()][index];
        let mut entries: Vec<_> = rows.iter().map(|r| r.entry.clone()).collect();
        entries.push(close_entry());
        panel
            .more
            .update(cx, |m, cx| m.refresh_open_entries(entries, cx));
        self.panels[region.index()][index].menu_rows = rows;
    }
}

pub(super) fn close_entry() -> hbs_ui::menu::MenuEntry {
    let hbs_ui::UiPhrase { english, korean } = hbs_ui::UiPhrase::new("Close panel", "패널 닫기");
    hbs_ui::menu::MenuEntry::new(korean).with_english(Some(english.into()))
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

/// The pending-key item's label with its tooltip.
fn wrap_label(
    text: String,
    tooltip: String,
    appearance: gpui::Entity<hbs_ui::UiAppearance>,
) -> AnyElement {
    TruncatedLabel::new("status-keys", text, appearance)
        .with_tooltip(tooltip)
        .into_any_element()
}

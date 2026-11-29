//! The virtual card rail shares its selected source line with Rows and Timeline.
use super::*;
use hbs_ui::theme::Token;

impl StepsView {
    pub(super) fn cards_view(&self, style: UiStyle, cx: &Context<Self>) -> AnyElement {
        let built = self.built.clone();
        let count = built
            .as_ref()
            .map_or(0, |b| b.local_cards.len() + b.skipped.len());
        let chosen = self.selected_card();
        let look = self.appearance.clone();
        let weak = cx.weak_entity();
        let size = style.metrics;
        #[cfg(feature = "fixtures")]
        let painted = self.painted_slots.clone();
        #[cfg(feature = "fixtures")]
        painted.borrow_mut().clear();
        div()
            .id("slot-navigation")
            .track_focus(&self.slot_focus)
            .flex_1()
            .min_h_0()
            .on_key_down(cx.listener(Self::card_key))
            .child(
                gpui::uniform_list("slot-cards", count, move |range, _, _| {
                    let Some(built) = &built else {
                        return Vec::new();
                    };
                    range
                        .map(|i| {
                            if i >= built.local_cards.len() {
                                let row = &built.rows[built.skipped[i - built.local_cards.len()]];
                                let title = row.label.clone();
                                let detail = row.detail.clone();
                                return div()
                                    .id(("skipped-test", i))
                                    .w_full()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .debug_selector(move || {
                                        format!(
                                            "slot-skipped:{title}:{}",
                                            detail.as_deref().unwrap_or("")
                                        )
                                    })
                                    .h(px(size.rem_pixels(5.)))
                                    .p(px(size.padding()))
                                    .border_1()
                                    .border_color(style.theme.color(Token::Border))
                                    .bg(style.theme.color(Token::EditorBackground))
                                    .child(hbs_ui::TruncatedLabel::new(
                                        ("skipped-title", i),
                                        row.label.clone(),
                                        look.clone(),
                                    ))
                                    .children(row.detail.clone().map(|reason| {
                                        hbs_ui::TruncatedLabel::new(
                                            ("skipped-reason", i),
                                            reason,
                                            look.clone(),
                                        )
                                    }));
                            }
                            let previous = i
                                .checked_sub(1)
                                .and_then(|n| built.local_cards.get(n))
                                .and_then(|n| built.slots[*n].group.as_ref());
                            let i = built.local_cards[i];
                            let slot = &built.slots[i];
                            let line = slot.number.map(|_| built.cards[i].source.line);
                            let weak = weak.clone();
                            let title = slot.title.clone();
                            let counts = slot.counts.clone();
                            let hint = slot
                                .number
                                .map(|n| hbs_ui::ui_format!(style.language, "Line {n}", "{n}줄"));
                            let card = div()
                                .id(("slot-card", i))
                                .w_full()
                                .min_w_0()
                                .overflow_hidden()
                                .debug_selector(move || format!("slot-card:{i}"))
                                .h(px(size.rem_pixels(5.)))
                                .px(px(size.padding()))
                                .py(px(size.space()))
                                .flex()
                                .flex_col()
                                .justify_between()
                                .border_1()
                                .bg(style.theme.color(Token::EditorBackground))
                                .border_color(style.theme.color(Token::Border))
                                .when(line.is_some() && line == chosen, |row| {
                                    row.border_color(style.theme.color(Token::BorderFocused))
                                })
                                .on_click(move |_, window, cx| {
                                    let _ = weak.update(cx, |view, cx| {
                                        window.focus(&view.slot_focus, cx);
                                        if let Some(line) = line {
                                            let _ = view.select_line(line, window, cx);
                                        }
                                    });
                                })
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(size.space()))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .debug_selector(move || {
                                                    format!("slot-title:{title}")
                                                })
                                                .child(hbs_ui::TruncatedLabel::new(
                                                    ("slot-title", i),
                                                    slot.title.clone(),
                                                    look.clone(),
                                                )),
                                        )
                                        .when(built.cards[i].unresolved, |row| {
                                            row.child(hbs_ui::painted_text(
                                                hbs_schema::language::StatusWord::Unresolved
                                                    .text(crate::model_language(style.language)),
                                            ))
                                        })
                                        .children(hint.map(|words| {
                                            div()
                                                .flex_shrink_0()
                                                .text_size(px(size.secondary_size()))
                                                .text_color(style.theme.color(Token::TextMuted))
                                                .child(hbs_ui::painted_text(words))
                                        })),
                                )
                                .child(
                                    div()
                                        .id(("slot-counts", i))
                                        .min_w_0()
                                        .flex()
                                        .items_center()
                                        .gap(px(size.space()))
                                        .text_size(px(size.secondary_size()))
                                        .text_color(style.theme.color(Token::TextMuted))
                                        .debug_selector({
                                            let counts = counts.clone();
                                            move || format!("slot-counts:{counts}")
                                        })
                                        .tooltip({
                                            let appearance = look.clone();
                                            move |_, cx| {
                                                cx.new(|cx| {
                                                    hbs_ui::Tooltip::new(
                                                        counts.clone(),
                                                        appearance.clone(),
                                                        cx,
                                                    )
                                                })
                                                .into()
                                            }
                                        })
                                        .children(slot.counters.iter().map(|(icon, count)| {
                                            div()
                                                .flex()
                                                .items_center()
                                                .child(icon.draw(
                                                    style.theme,
                                                    match icon {
                                                        hbs_ui::icons::Icon::Run => {
                                                            Token::SyntaxFunction
                                                        }
                                                        hbs_ui::icons::Icon::Search => {
                                                            Token::SyntaxString
                                                        }
                                                        _ => Token::TextAccent,
                                                    },
                                                    size,
                                                ))
                                                .child(hbs_ui::painted_text(count.clone()))
                                        })),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(size.rem_pixels(1.15)))
                                        .border_1()
                                        .border_color(style.theme.color(Token::BorderVariant))
                                        .when(slot.preview.is_none(), |d| {
                                            d.flex().items_center().gap(px(size.space())).children(
                                                slot.counters
                                                    .iter()
                                                    .filter(|(icon, _)| {
                                                        *icon == hbs_ui::icons::Icon::Run
                                                    })
                                                    .flat_map(|(_, n)| {
                                                        (0..n.parse::<usize>().unwrap_or(0).min(20))
                                                            .map(|_| {
                                                                div()
                                                                    .w(px(size.line()))
                                                                    .h(px(size.space() * 2.))
                                                                    .bg(style
                                                                        .theme
                                                                        .color(Token::TextAccent))
                                                            })
                                                    }),
                                            )
                                        })
                                        .when_some(slot.preview, |d, shape| {
                                            d.child(hbs_ui::lane::lane_track(
                                                format!("slot-preview-{i}").into(),
                                                shape,
                                                style,
                                            ))
                                        }),
                                );
                            #[cfg(feature = "fixtures")]
                            let card = {
                                let painted = painted.clone();
                                let selected = line.is_some() && line == chosen;
                                card.relative().child(
                                    gpui::canvas(
                                        |_, _, _| {},
                                        move |bounds, _, _, _| {
                                            painted.borrow_mut().push(PaintedSlot {
                                                index: i,
                                                bounds,
                                                selected,
                                            });
                                        },
                                    )
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full(),
                                )
                            };
                            div()
                                .id(("slot-group-row", i))
                                .w_full()
                                .h(px(size.rem_pixels(6.8)))
                                .flex()
                                .flex_col()
                                .justify_end()
                                .pb(px(size.space()))
                                .when_some(
                                    slot.group.clone().filter(|g| Some(g) != previous),
                                    |d, g| d.child(style.section(g)),
                                )
                                .child(card)
                        })
                        .collect()
                })
                .track_scroll(&self.slot_scroll)
                .size_full(),
            )
            .into_any_element()
    }

    fn card_key(&mut self, e: &gpui::KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers != gpui::Modifiers::default() {
            return;
        }
        let Some(built) = &self.built else { return };
        let Some(last) = built.local_cards.len().checked_sub(1) else {
            return;
        };
        let line = self.selected_card();
        let current = line.and_then(|l| {
            built
                .local_cards
                .binary_search(built.card_lines.get(&l)?)
                .ok()
        });
        let key = e.keystroke.key.as_str();
        let index = match key {
            "pageup" | "pagedown" => {
                let metrics = self.appearance.read(cx).snapshot().metrics;
                let visible =
                    (f32::from(self.slot_scroll.0.borrow().base_handle.bounds().size.height)
                        / metrics.rem_pixels(5.))
                    .floor() as usize;
                let current = current.unwrap_or(0);
                if key == "pageup" {
                    current.saturating_sub(visible.max(1))
                } else {
                    current.saturating_add(visible.max(1)).min(last)
                }
            }
            "left" | "right" | "enter" | "space" => {
                if e.is_held && matches!(key, "enter" | "space") {
                    cx.stop_propagation();
                    return;
                }
                if let Some(l) = line
                    && built
                        .lines
                        .get(&l)
                        .is_some_and(|i| built.rows[*i].container)
                {
                    let _ = self.set_folded(
                        l,
                        key == "left"
                            || (matches!(key, "enter" | "space")
                                && !self.folded.contains(&FoldKey::Line(l))),
                        w,
                        cx,
                    );
                    cx.stop_propagation();
                }
                return;
            }
            "up" => current.map_or(last, |i| i.saturating_sub(1)),
            "down" => current.map_or(0, |i| (i + 1).min(last)),
            "home" => 0,
            "end" => last,
            _ => return,
        };
        let _ = self.select_line(built.cards[built.local_cards[index]].source.line, w, cx);
        cx.stop_propagation();
    }
}

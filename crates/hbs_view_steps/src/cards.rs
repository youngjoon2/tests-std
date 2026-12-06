//! The virtual card rail shares its selected source line with Rows and Timeline.
use super::*;
use hbs_ui::theme::Token;

impl StepsView {
    pub(super) fn cards_view(&self, style: UiStyle, cx: &Context<Self>) -> AnyElement {
        let built = self.built.clone();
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
            .relative()
            .track_focus(&self.slot_focus)
            .flex_1()
            .min_h_0()
            .bg(style.theme.color(Token::PanelBackground))
            .px(size.gap(hbs_ui::metrics::Space::Gap))
            .pt(size.gap(hbs_ui::metrics::Space::Gap))
            .on_key_down(cx.listener(Self::card_key))
            .child(
                gpui::list(self.slot_scroll.clone(), move |i, _, _| {
                    let Some(built) = &built else {
                        return div().id(("absent-slot", i)).into_any_element();
                    };
                    {
                        if i >= built.local_cards.len() {
                            let row = &built.rows[built.skipped[i - built.local_cards.len()]];
                            let title = row.label.clone();
                            let detail = row.detail.as_ref().map(|detail| detail.text.clone());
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
                                .h(px(size.rem_pixels(CARD_HEIGHT_REM)))
                                .p(px(size.padding()))
                                .border_1()
                                .border_color(style.theme.color(Token::Border))
                                .bg(style.theme.color(Token::EditorBackground))
                                .child(hbs_ui::TruncatedLabel::new(
                                    ("skipped-title", i),
                                    row.label.clone(),
                                    look.clone(),
                                ))
                                .children(
                                    row.detail.as_ref().map(|reason| reason.text.clone()).map(
                                        |reason| {
                                            hbs_ui::TruncatedLabel::new(
                                                ("skipped-reason", i),
                                                reason,
                                                look.clone(),
                                            )
                                        },
                                    ),
                                )
                                .into_any_element();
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
                            .map(|n| hbs_ui::ui_format!(style.language, "line {n}", "{n}줄"));
                        let card = div()
                            .id(("slot-card", i))
                            .w_full()
                            .min_w_0()
                            .overflow_hidden()
                            .debug_selector(move || format!("slot-card:{i}"))
                            .h(px(size.rem_pixels(CARD_HEIGHT_REM)))
                            .px(px(size.padding()))
                            .py(px(size.space()))
                            .flex()
                            .flex_col()
                            .justify_between()
                            .border_1()
                            .bg(style.theme.color(Token::EditorBackground))
                            .border_color(style.theme.color(Token::BorderVariant))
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
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .debug_selector(move || format!("slot-title:{title}"))
                                            .id(("slot-title", i))
                                            .text_ellipsis()
                                            .whitespace_nowrap()
                                            .child(hbs_ui::painted_text(slot.title.clone()))
                                            .tooltip({
                                                let look = look.clone();
                                                let title = slot.title.clone();
                                                move |_, cx| {
                                                    cx.new(|cx| {
                                                        hbs_ui::Tooltip::new(
                                                            title.clone(),
                                                            look.clone(),
                                                            cx,
                                                        )
                                                    })
                                                    .into()
                                                }
                                            }),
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
                                            .gap(size.gap(hbs_ui::metrics::Space::Tight))
                                            .child(icon.draw(
                                                style.theme,
                                                crate::slots::kind_color(*icon),
                                                size,
                                            ))
                                            .child(hbs_ui::painted_text(count.clone()))
                                    }))
                                    // The slot length chip of a step with `slot W` (design
                                    // 6.10 「카드」, package SLOT-G): its nominal span.
                                    .children(slot.slot_chip.clone().map(|chip| {
                                        div()
                                            .flex_1()
                                            .flex()
                                            .justify_end()
                                            .min_w_0()
                                            .overflow_hidden()
                                            .debug_selector({
                                                let chip = chip.clone();
                                                move || format!("slot-chip:{i}:{chip}")
                                            })
                                            .child(hbs_ui::lane::length_chip(chip, style))
                                    })),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h(px(size.rem_pixels(PREVIEW_TRACK_REM)))
                                    .border_1()
                                    .border_color(style.theme.color(Token::BorderVariant))
                                    .relative()
                                    .overflow_hidden()
                                    // A wait for a condition up to a known limit is its dashed
                                    // box over the track (견본 6판 `.mk.waitc`, the diagram's
                                    // `Wait until (up to)`).
                                    .when(slot.preview.is_none() && slot.preview_wait, |d| {
                                        d.child(
                                            div()
                                                .debug_selector(move || {
                                                    format!("slot-preview-wait:{i}")
                                                })
                                                .absolute()
                                                .left(size.scaled_px(WAIT_INSET_X))
                                                .right(size.scaled_px(WAIT_INSET_X))
                                                .top(size.scaled_px(WAIT_INSET_Y))
                                                .bottom(size.scaled_px(WAIT_INSET_Y))
                                                .border_1()
                                                .border_dashed()
                                                .border_color(style.theme.color(Token::Warning))
                                                .bg(style.theme.color(Token::Warning).opacity(0.1)),
                                        )
                                    })
                                    .when(slot.preview.is_none() && !slot.preview_wait, |d| {
                                        let actions = slot.action_ticks;
                                        d.child(
                                            gpui::canvas(
                                                |_, _, _| {},
                                                move |b, _, w, _| {
                                                    let mut x = b.left();
                                                    while x < b.right() {
                                                        w.paint_quad(gpui::fill(
                                                            gpui::Bounds::new(
                                                                gpui::point(x, b.center().y),
                                                                gpui::size(
                                                                    (b.right() - x)
                                                                        .min(size.scaled_px(DASH)),
                                                                    px(size.line()),
                                                                ),
                                                            ),
                                                            style.theme.color(Token::TextMuted),
                                                        ));
                                                        x += size.scaled_px(DASH_PITCH);
                                                    }
                                                    for n in 0..actions.min(20) {
                                                        let x = b.left()
                                                            + size.scaled_px(TICK_START)
                                                            + size.scaled_px(TICK_PITCH) * n as f32;
                                                        if x >= b.right() {
                                                            break;
                                                        }
                                                        w.paint_quad(gpui::fill(
                                                            gpui::Bounds::new(
                                                                gpui::point(
                                                                    x,
                                                                    b.top() + px(size.line()),
                                                                ),
                                                                gpui::size(
                                                                    size.scaled_px(TICK_WIDTH),
                                                                    b.size.height
                                                                        - px(2. * size.line()),
                                                                ),
                                                            ),
                                                            style.theme.color(Token::TextAccent),
                                                        ));
                                                    }
                                                },
                                            )
                                            .size_full(),
                                        )
                                    })
                                    .when_some(slot.preview, |d, shape| {
                                        let reading = slot.preview_reading;
                                        let hold = slot.preview_hold;
                                        d.child(hbs_ui::lane::lane_track(
                                            format!("slot-preview-{i}").into(),
                                            shape,
                                            style,
                                        ))
                                        .child(
                                            gpui::canvas(
                                                |_, _, _| {},
                                                move |b, _, w, _| {
                                                    let at = |n| {
                                                        b.left()
                                                            + b.size.width
                                                                * (f32::from(n)
                                                                    / f32::from(
                                                                        hbs_ui::lane::TRACK,
                                                                    ))
                                                    };
                                                    let y =
                                                        b.bottom() - size.scaled_px(READING_RISE);
                                                    let green =
                                                        style.theme.color(Token::SyntaxString);
                                                    if reading {
                                                        let start = at(if shape.lead {
                                                            shape.origin
                                                        } else {
                                                            shape.start
                                                        });
                                                        w.paint_quad(gpui::fill(
                                                            gpui::Bounds::new(
                                                                gpui::point(start, y),
                                                                gpui::size(
                                                                    at(shape.end) - start,
                                                                    size.scaled_px(READING_BAR),
                                                                ),
                                                            ),
                                                            green,
                                                        ));
                                                    }
                                                    if let Some(span) = hold {
                                                        let start = at(span.start);
                                                        let end = at(span.end);
                                                        w.paint_quad(gpui::fill(
                                                            gpui::Bounds::new(
                                                                gpui::point(start, y),
                                                                gpui::size(
                                                                    end - start,
                                                                    px(size.line()),
                                                                ),
                                                            ),
                                                            green,
                                                        ));
                                                        for x in [start, end] {
                                                            w.paint_quad(gpui::fill(
                                                                gpui::Bounds::new(
                                                                    gpui::point(
                                                                        x,
                                                                        y - size
                                                                            .scaled_px(HOLD_TICK)
                                                                            * 0.5,
                                                                    ),
                                                                    gpui::size(
                                                                        px(size.line()),
                                                                        size.scaled_px(HOLD_TICK),
                                                                    ),
                                                                ),
                                                                green,
                                                            ));
                                                        }
                                                    }
                                                },
                                            )
                                            .absolute()
                                            .top_0()
                                            .left_0()
                                            .size_full(),
                                        )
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
                        // Cards stand 8 DIP apart on the rail's panel (견본 6판 `.slots3 .list`).
                        div()
                            .id(("slot-group-row", i))
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(size.space()))
                            .pb(size.gap(hbs_ui::metrics::Space::Gap))
                            .when_some(
                                slot.group.clone().filter(|g| Some(g) != previous),
                                |d, g| {
                                    d.child(
                                        div()
                                            .w_full()
                                            .min_w_0()
                                            .flex()
                                            .items_center()
                                            .gap(px(size.space()))
                                            .px(px(size.padding()))
                                            .min_h(px(size.header_height()))
                                            .bg(style.theme.color(Token::TabBarBackground))
                                            .child(
                                                div().flex_1().min_w_0().child(
                                                    hbs_ui::TruncatedLabel::new(
                                                        ("slot-block", i),
                                                        g.name,
                                                        look.clone(),
                                                    )
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .with_tooltip(g.tooltip),
                                                ),
                                            )
                                            .child(
                                                hbs_ui::painted_text(g.place)
                                                    .flex_shrink_0()
                                                    .whitespace_nowrap()
                                                    .text_size(px(size.secondary_size()))
                                                    .text_color(
                                                        style.theme.color(Token::TextMuted),
                                                    ),
                                            ),
                                    )
                                },
                            )
                            .child(card)
                            .into_any_element()
                    }
                })
                .size_full(),
            )
            .child(self.slot_bar.element(style))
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
                let viewport = self.slot_scroll.viewport_bounds();
                let first = self.slot_scroll.logical_scroll_top().item_ix;
                let visible = (first..=last)
                    .map_while(|i| self.slot_scroll.bounds_for_item(i))
                    .take_while(|bounds| bounds.top() < viewport.bottom())
                    .count();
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

/// The marks of a card's preview track at the default UI size: the track's height in rem, the
/// inset of a wait's dashed box, the dash and its pitch of an empty track, an action tick's first
/// place, pitch and width, and a reading's bar, its rise and a hold's end ticks. Mark geometry,
/// not spacing steps.
const PREVIEW_TRACK_REM: f32 = 1.15;
const WAIT_INSET_X: f32 = 4.;
const WAIT_INSET_Y: f32 = 2.;
const DASH: f32 = 4.;
const DASH_PITCH: f32 = 8.;
const TICK_START: f32 = 4.;
const TICK_PITCH: f32 = 7.;
const TICK_WIDTH: f32 = 2.;
const READING_RISE: f32 = 4.;
const READING_BAR: f32 = 2.;
const HOLD_TICK: f32 = 4.;

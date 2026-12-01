//! The widths and labels of the attached copies, prepared once per attachment, font
//! or language change. The horizontal viewport builds only the chips it intersects.
use super::{AttachmentChoice, ConversationPanel, state_line, word};
use gpui::{
    AnyElement, AvailableSpace, Context, Pixels, ScrollHandle, SharedString, WindowTextSystem,
    canvas, div, point, prelude::*, px, size,
};
use hbs_ui::{
    TextFrame, UiLanguage, UiStyle,
    icons::Icon,
    metrics::{FONT_FAMILY, UiMetrics},
    scrollbar::{ScrollAxis, Scrollbar},
    theme::Token,
};
use std::sync::Arc;

/// New chips measured on the spot, in the update that attaches them, rather than in the
/// background (BB3-UI F8): the first attachment and the usual one or two more are drawn in the
/// frame after the change. Each chip is at most seven short lines shaped (its name, scope,
/// unopened folder, carried turn, base revision, `낡음` and hidden fields).
const CHIPS_MEASURED_AT_ONCE: usize = 4;

#[derive(Clone)]
struct Chip {
    start: Pixels,
    end: Pixels,
    words: Vec<SharedString>,
    stale: bool,
    hidden: Option<SharedString>,
}

impl Chip {
    /// This chip at `start`, its width kept.
    fn at(&self, start: Pixels) -> Self {
        Self {
            start,
            end: start + (self.end - self.start),
            ..self.clone()
        }
    }

    fn prepare(
        copy: &AttachmentChoice,
        start: Pixels,
        lang: UiLanguage,
        metrics: UiMetrics,
        text: &WindowTextSystem,
    ) -> Self {
        let scope = copy.step_text(lang).unwrap_or_else(|| {
            if copy.redacted {
                lang.label("Redacted copy", "가린 사본").into()
            } else {
                lang.label("Whole file", "파일 전체").into()
            }
        });
        let mut words = vec![copy.name.clone(), scope.into()];
        words.extend(copy.unopened_text(lang).map(Into::<SharedString>::into));
        words.extend(copy.carried_text(lang).map(Into::<SharedString>::into));
        if let Some(rev) = &copy.revision {
            words.push(format!("{} {rev}", lang.label("Base revision", "기준 판")).into());
        }
        let stale = copy.shows_stale();
        let hidden = copy.hidden_text(lang).map(SharedString::from);
        let width = |s: &SharedString| {
            s.split('\n')
                .map(|line| {
                    let run = gpui::TextRun {
                        len: line.len(),
                        font: gpui::font(FONT_FAMILY),
                        ..Default::default()
                    };
                    text.layout_line(line, px(metrics.secondary_size()), &[run], None)
                        .width
                        .ceil()
                })
                .fold(px(0.), Pixels::max)
        };
        let gap = px(metrics.space());
        let mut extent = px(2. * (metrics.padding() + metrics.line()));
        for part in &words {
            extent += width(part) + gap;
        }
        extent -= gap;
        if stale {
            extent += gap * 2.
                + px(metrics.icon_size())
                + width(&word(lang, hbs_assist::StatusWord::Stale).into());
        }
        if let Some(hidden) = &hidden {
            extent += gap + width(hidden);
        }
        Self {
            start,
            end: start + extent,
            words,
            stale,
            hidden,
        }
    }

    fn element(&self, style: UiStyle, painted: &TextFrame) -> AnyElement {
        div()
            .flex()
            .items_center()
            .whitespace_nowrap()
            .h_full()
            .w(self.end - self.start)
            .border_1()
            .border_color(style.theme.color(Token::Border))
            .px(px(style.metrics.padding()))
            .font_family(FONT_FAMILY)
            .text_size(px(style.metrics.secondary_size()))
            .gap(px(style.metrics.space()))
            .children(self.words.iter().cloned().map(hbs_ui::painted_text))
            .when(self.stale, |row| {
                row.child(state_line(
                    painted,
                    word(style.language, hbs_assist::StatusWord::Stale),
                    Icon::Refresh,
                    &style,
                ))
            })
            .children(self.hidden.clone().map(hbs_ui::painted_text))
            .into_any_element()
    }
}

pub(super) struct ChipStrip {
    rows: Arc<[Chip]>,
    /// The copy each row was made from, in the rows' order.
    basis: Arc<[AttachmentChoice]>,
    /// The language and size the rows were measured at; `None` for no rows.
    measured: Option<(UiLanguage, UiMetrics)>,
    scroll: ScrollHandle,
    bar: Scrollbar,
    preparing: Option<gpui::Task<()>>,
}

impl ChipStrip {
    pub(super) fn new() -> Self {
        let scroll = ScrollHandle::new();
        Self {
            rows: Arc::default(),
            basis: Arc::default(),
            measured: None,
            bar: Scrollbar::new(ScrollAxis::Horizontal, scroll.clone()),
            scroll,
            preparing: None,
        }
    }

    /// For each of `copies`, its chip as drawn now: `None` when it is not drawn. With `measured`,
    /// only a chip measured at that language and size counts. One pass over the drawn chips and
    /// one over the copies.
    fn drawn_chips(
        &self,
        copies: &[AttachmentChoice],
        measured: Option<(UiLanguage, UiMetrics)>,
    ) -> Vec<Option<Chip>> {
        if measured.is_some() && self.measured != measured {
            return vec![None; copies.len()];
        }
        let at: std::collections::BTreeMap<_, _> = self
            .basis
            .iter()
            .enumerate()
            .map(|(index, copy)| (copy.id, index))
            .collect();
        copies
            .iter()
            .map(|copy| {
                let index = *at.get(&copy.id)?;
                (self.basis.get(index) == Some(copy))
                    .then(|| self.rows.get(index).cloned())
                    .flatten()
            })
            .collect()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub(super) fn element(&self, style: UiStyle, painted: TextFrame) -> impl gpui::IntoElement {
        let rows = self.rows.clone();
        let extent = rows.last().map_or(px(0.), |chip| chip.end);
        let height = px(style.metrics.row_height());
        let contents = canvas(
            move |bounds, window, cx| {
                let clip = window.content_mask().bounds;
                let left = clip.left() - bounds.left();
                let right = clip.right() - bounds.left();
                let first = rows.partition_point(|chip| chip.end <= left);
                rows[first..]
                    .iter()
                    .take_while(|chip| chip.start < right)
                    .map(|chip| {
                        let mut element = chip.element(style, &painted);
                        element.prepaint_as_root(
                            point(bounds.left() + chip.start, bounds.top()),
                            size(
                                AvailableSpace::Definite(chip.end - chip.start),
                                AvailableSpace::Definite(height),
                            ),
                            window,
                            cx,
                        );
                        element
                    })
                    .collect::<Vec<_>>()
            },
            |_, elements, window, cx| {
                for mut element in elements {
                    element.paint(window, cx);
                }
            },
        )
        .w(extent)
        .h(height)
        .flex_none();
        div()
            .relative()
            .w_full()
            .min_w_0()
            .h(height)
            .flex_none()
            .child(
                div()
                    .id("attached-copies")
                    .size_full()
                    .overflow_x_scroll()
                    .track_scroll(&self.scroll)
                    .child(contents),
            )
            .child(self.bar.element(style))
    }
}

impl ConversationPanel {
    /// Makes the chips of the attached copies, so that the strip is the attachments in the frame
    /// after a change (BB3-UI F8). A copy whose chip is drawn at the same language and size keeps
    /// its width; at most [`CHIPS_MEASURED_AT_ONCE`] new chips are measured here, so the first
    /// attachment is drawn at once and a removed copy's chip leaves at once. More new chips (a
    /// change of the language or the size of many) are measured on the background executor; till
    /// then the chips drawn of the copies still attached stay (B-F3 of the independent review of
    /// FU3) and a removed copy's chip does not. No copy attached empties the strip at once.
    pub(super) fn prepare_chip_strip(&mut self, cx: &mut Context<Self>) {
        self.chip_strip.preparing = None;
        if self.chips.is_empty() {
            self.chip_strip.rows = Arc::default();
            self.chip_strip.basis = Arc::default();
            self.chip_strip.measured = None;
            self.chip_strip.bar.clear();
            return;
        }
        let style = self.appearance.read(cx).snapshot();
        let (lang, metrics) = (style.language, style.metrics);
        let basis = self.chips.clone();
        let measured = self.chip_strip.drawn_chips(&basis, Some((lang, metrics)));
        let missing = measured.iter().filter(|chip| chip.is_none()).count();
        let gap = px(metrics.space());
        if missing <= CHIPS_MEASURED_AT_ONCE {
            let mut text = None;
            let mut next = px(0.);
            let rows = basis
                .iter()
                .zip(measured)
                .map(|(copy, kept)| {
                    let chip = match kept {
                        Some(kept) => kept.at(next),
                        None => {
                            let text = text.get_or_insert_with(|| {
                                WindowTextSystem::new(cx.text_system().clone())
                            });
                            Chip::prepare(copy, next, lang, metrics, text)
                        }
                    };
                    next = chip.end + gap;
                    chip
                })
                .collect::<Arc<[_]>>();
            self.chip_strip.rows = rows;
            self.chip_strip.basis = basis;
            self.chip_strip.measured = Some((lang, metrics));
            return;
        }
        // Till the background measurement ends: the chips drawn of the copies still attached,
        // in their new order, each its width; a removed copy's chip is gone.
        let mut next = px(0.);
        let mut kept = Vec::new();
        let mut rows = Vec::new();
        for (copy, chip) in basis.iter().zip(self.chip_strip.drawn_chips(&basis, None)) {
            if let Some(chip) = chip {
                let chip = chip.at(next);
                next = chip.end + gap;
                rows.push(chip);
                kept.push(copy.clone());
            }
        }
        self.chip_strip.rows = rows.into();
        self.chip_strip.basis = kept.into();
        if self.chip_strip.rows.is_empty() {
            self.chip_strip.bar.clear();
        }
        let source = basis.clone();
        let fonts = cx.text_system().clone();
        let prepare = cx.background_spawn(async move {
            let text = WindowTextSystem::new(fonts);
            let mut next = px(0.);
            source
                .iter()
                .map(|copy| {
                    let chip = Chip::prepare(copy, next, lang, metrics, &text);
                    next = chip.end + px(metrics.space());
                    chip
                })
                .collect::<Arc<[_]>>()
        });
        self.chip_strip.preparing = Some(cx.spawn(async move |view, cx| {
            let rows = prepare.await;
            let _ = view.update(cx, |view, cx| {
                let style = view.appearance.read(cx).snapshot();
                if Arc::ptr_eq(&view.chips, &basis)
                    && style.language == lang
                    && style.metrics == metrics
                {
                    view.chip_strip.rows = rows;
                    view.chip_strip.basis = basis;
                    view.chip_strip.measured = Some((lang, metrics));
                    cx.notify();
                }
            });
        }));
    }
}

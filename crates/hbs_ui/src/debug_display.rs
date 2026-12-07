//! Domain-independent gutter marks and break-separated strip samples.
use crate::theme::Token;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GutterMark {
    Breakpoint,
    Relocated,
    /// A breakpoint whose location is lost.
    Unresolved,
    Pending,
    Unavailable,
    /// A breakpoint turned off: the empty mark (package UXR-T1, `ux.md` 7.2).
    Off,
    Position,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GutterError {
    RowOutsideDocument,
    InvalidBreakpoint,
}

impl GutterMark {
    /// Text shapes remain distinguishable in monochrome.
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Breakpoint => "●",
            Self::Relocated => "◈",
            Self::Unresolved => "?",
            Self::Pending => "…",
            Self::Unavailable => "×",
            Self::Off => "○",
            Self::Position => "▶",
        }
    }
    pub fn token(self) -> Token {
        match self {
            Self::Breakpoint => Token::Error,
            Self::Relocated => Token::Warning,
            Self::Unresolved | Self::Pending | Self::Unavailable | Self::Off => Token::Hint,
            Self::Position => Token::IconAccent,
        }
    }
}
pub const STRIP_SAMPLES_MAX: usize = 4096;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StripSample {
    Gap,
    Level(f64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripError {
    TooManySamples,
    NonFinite,
}
/// Coordinates in sample order, from the top left of the plotted area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StripStroke {
    pub from: gpui::Point<f32>,
    pub to: gpui::Point<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StripSeries {
    samples: Arc<[StripSample]>,
    strokes: Arc<[StripStroke]>,
}
impl StripSeries {
    pub fn new(samples: Arc<[StripSample]>) -> Result<Self, StripError> {
        if samples.len() > STRIP_SAMPLES_MAX {
            return Err(StripError::TooManySamples);
        }
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for sample in samples.iter() {
            if let StripSample::Level(value) = *sample {
                if !value.is_finite() {
                    return Err(StripError::NonFinite);
                }
                low = low.min(value);
                high = high.max(value);
            }
        }
        let mut strokes = Vec::new();
        let width = samples.len().saturating_sub(1) as f32;
        let scale = if (high - low).is_infinite() { 0.5 } else { 1.0 };
        let mut previous = None;
        for (index, sample) in samples.iter().enumerate() {
            let StripSample::Level(value) = *sample else {
                previous = None;
                continue;
            };
            let x = if width == 0. {
                0.5
            } else {
                index as f32 / width
            };
            let y = if low == high {
                0.5
            } else {
                ((high * scale - value * scale) / (high * scale - low * scale)) as f32
            };
            let here = gpui::point(x, y);
            if let Some(from) = previous {
                strokes.push(StripStroke { from, to: here });
            } else if !matches!(samples.get(index + 1), Some(StripSample::Level(_))) {
                strokes.push(StripStroke {
                    from: here,
                    to: here,
                });
            }
            previous = Some(here);
        }
        Ok(Self {
            samples,
            strokes: strokes.into(),
        })
    }
    pub fn samples(&self) -> &[StripSample] {
        &self.samples
    }
}

use gpui::{Bounds, IntoElement, Path, Pixels, Point, Styled, canvas, point, px};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Debug, PartialEq)]
pub struct StripFrame {
    pub bounds: Bounds<Pixels>,
    pub strokes: Arc<[StripStroke]>,
    pub token: Token,
}

/// Build once per monitor snapshot. The paint and the headless frame use the
/// same prepared segments. Gaps never produce a segment.
#[derive(Clone)]
pub struct StripChart {
    series: StripSeries,
    frame: Rc<RefCell<Option<StripFrame>>>,
}
impl StripChart {
    pub fn new(series: StripSeries) -> Self {
        Self {
            series,
            frame: Rc::default(),
        }
    }
    pub fn frame(&self) -> Option<StripFrame> {
        self.frame.borrow().clone()
    }
    pub fn element(&self, style: crate::UiStyle) -> impl IntoElement + use<> {
        let strokes = self.series.strokes.clone();
        let frame = self.frame.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let line = px(style.metrics.line())
                    .min(bounds.size.width)
                    .min(bounds.size.height);
                if line <= px(0.) {
                    *frame.borrow_mut() = None;
                    return;
                }
                let half = line * 0.5;
                let screen = |p: Point<f32>| {
                    point(
                        bounds.left() + half + (bounds.size.width - line) * p.x,
                        bounds.top() + half + (bounds.size.height - line) * p.y,
                    )
                };
                let token = Token::IconAccent;
                if !strokes.is_empty() {
                    let mut path = Path::new(screen(strokes[0].from));
                    for stroke in strokes.iter() {
                        let (a, b) = (screen(stroke.from), screen(stroke.to));
                        let delta = b - a;
                        let length = f32::from(delta.x).hypot(f32::from(delta.y));
                        let (p, q, r, s) = if length == 0. {
                            (
                                point(a.x - half, a.y - half),
                                point(a.x + half, a.y - half),
                                point(a.x + half, a.y + half),
                                point(a.x - half, a.y + half),
                            )
                        } else {
                            let normal = point(
                                half * (-f32::from(delta.y) / length),
                                half * (f32::from(delta.x) / length),
                            );
                            (a + normal, a - normal, b - normal, b + normal)
                        };
                        path.move_to(p);
                        path.line_to(q);
                        path.line_to(r);
                        path.line_to(s);
                    }
                    window.paint_path(path, style.theme.color(token));
                }
                *frame.borrow_mut() = Some(StripFrame {
                    bounds,
                    strokes: strokes.clone(),
                    token,
                });
            },
        )
        .size_full()
    }
}
/// Status wording for manual operations in the monitor, bench and recorded walk, in the
/// window's language `lang`.
pub fn manual_outcome_in(lang: crate::UiLanguage, word: &str) -> String {
    match word {
        "done" => lang.label("Acknowledged", "응답 확인"),
        "failed" => lang.label("Failed", "실패"),
        "unknown" => lang.label("Unknown", "알 수 없음"),
        "not_sent" => lang.label("Unavailable (could not send)", "쓸 수 없음(보내지 못함)"),
        "device_rejected" => lang.label("Unavailable (device refused)", "쓸 수 없음(장비 거부)"),
        "adapter_rejected" => {
            lang.label("Unavailable (driver refused)", "쓸 수 없음(드라이버 거부)")
        }
        "refused" => lang.label("Unavailable (guard refused)", "쓸 수 없음(가드 거부)"),
        raw => {
            return crate::ui_format!(
                lang,
                "Value unknown to this version {raw}",
                "이 버전이 모르는 값 {raw}"
            );
        }
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_missing_sample_breaks_a_strip_and_every_gutter_state_has_a_distinct_shape() {
        use StripSample::*;
        let chart = StripSeries::new([Level(0.), Gap, Level(0.)].into()).unwrap();
        assert_eq!(chart.samples(), [Level(0.), Gap, Level(0.)]);
        assert_eq!(
            StripSeries::new([Level(f64::NAN)].into()),
            Err(StripError::NonFinite)
        );
        assert_eq!(
            StripSeries::new(vec![Gap; STRIP_SAMPLES_MAX + 1].into()),
            Err(StripError::TooManySamples)
        );
        let shapes = [
            GutterMark::Breakpoint,
            GutterMark::Relocated,
            GutterMark::Unresolved,
            GutterMark::Pending,
            GutterMark::Unavailable,
            GutterMark::Off,
            GutterMark::Position,
        ]
        .map(GutterMark::glyph);
        // On, moved, lost, pending, refused, turned off, the position: no two alike, so the
        // three states of a breakpoint (on, off, lost) are told apart without colour.
        assert_eq!(shapes, ["●", "◈", "?", "…", "×", "○", "▶"]);
    }
}

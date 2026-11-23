//! Domain-independent gutter marks and break-separated strip samples.
use crate::theme::Token;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GutterMark {
    Breakpoint,
    Relocated,
    Unresolved,
    Position,
}
impl GutterMark {
    /// Text shapes remain distinguishable in monochrome.
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Breakpoint => "●",
            Self::Relocated => "◈",
            Self::Unresolved => "○",
            Self::Position => "▶",
        }
    }
    pub fn token(self) -> Token {
        match self {
            Self::Breakpoint => Token::Error,
            Self::Relocated => Token::Warning,
            Self::Unresolved => Token::Hint,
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
#[derive(Clone, Debug, PartialEq)]
pub struct StripSeries(Arc<[StripSample]>);
impl StripSeries {
    pub fn new(samples: Arc<[StripSample]>) -> Result<Self, StripError> {
        if samples.len() > STRIP_SAMPLES_MAX {
            return Err(StripError::TooManySamples);
        }
        if samples
            .iter()
            .any(|v| matches!(v,StripSample::Level(value) if !value.is_finite()))
        {
            return Err(StripError::NonFinite);
        }
        Ok(Self(samples))
    }
    pub fn samples(&self) -> &[StripSample] {
        &self.0
    }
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
            GutterMark::Position,
        ]
        .map(GutterMark::glyph);
        assert_eq!(shapes, ["●", "◈", "○", "▶"]);
    }
}

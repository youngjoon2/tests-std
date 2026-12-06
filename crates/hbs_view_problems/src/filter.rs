//! The panel's filter (package UXR-FLOW, review P12): the severities shown and a text the
//! finding must hold, letter for letter. It hides finding rows only: a file's header and its
//! three layer summaries stay, with their counts of every finding (`0` and `쓸 수 없음(이유)`
//! included), and the panel says how many findings the filter hides while it is on.

use std::sync::Arc;

use crate::SEVERITIES;

/// Which findings the rows keep. The default keeps every finding: the filter is off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProblemFilter {
    text: Arc<str>,
    /// Whether the severity at each place of [`SEVERITIES`] is shown.
    shown: [bool; SEVERITIES.len()],
}

impl Default for ProblemFilter {
    fn default() -> Self {
        Self {
            text: Arc::from(""),
            shown: [true; SEVERITIES.len()],
        }
    }
}

impl ProblemFilter {
    /// The filter text: a finding is kept when its message or its kind holds it, compared
    /// letter for letter (no pattern, no case folding). Empty keeps every finding.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the severity at `index` of [`SEVERITIES`] is shown. A place past them (a
    /// severity this version does not know) is shown while every severity is.
    pub fn shows(&self, index: usize) -> bool {
        self.shown
            .get(index)
            .copied()
            .unwrap_or_else(|| self.shown.iter().all(|shown| *shown))
    }

    /// Whether the filter hides anything it could: some text, or a severity not shown.
    pub fn is_on(&self) -> bool {
        !self.text.is_empty() || self.shown.iter().any(|shown| !shown)
    }

    pub(crate) fn with_text(&self, text: &str) -> Self {
        Self {
            text: Arc::from(text),
            shown: self.shown,
        }
    }

    pub(crate) fn with_shown(&self, index: usize, shown: bool) -> Self {
        let mut next = self.clone();
        if let Some(slot) = next.shown.get_mut(index) {
            *slot = shown;
        }
        next
    }

    /// Whether a finding of the severity at `severity` of [`SEVERITIES`] with `message` and
    /// `kind` is kept.
    pub(crate) fn keeps(&self, severity: usize, message: &str, kind: &str) -> bool {
        self.shows(severity)
            && (self.text.is_empty()
                || message.contains(self.text.as_ref())
                || kind.contains(self.text.as_ref()))
    }
}

/// The line the panel shows while the filter is on: that it is on and how many findings it
/// hides, `0` included (no hidden thing looks absent).
pub fn filter_line_in(lang: hbs_ui::UiLanguage, hidden: usize) -> String {
    hbs_ui::ui_format!(
        lang,
        "Filter on · {hidden} hidden",
        "거름 켬 · 숨은 진단 {hidden}건"
    )
}

/// The placeholder of the filter's text field.
pub const FILTER_PLACEHOLDER: (&str, &str) = ("Filter by text", "글로 거르기");

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches a filter that folds case or reads a pattern, a severity turned off that still
    /// keeps its findings, and an off filter that says it is on.
    #[test]
    fn the_filter_keeps_by_severity_and_text_letter_for_letter() {
        let off = ProblemFilter::default();
        assert!(!off.is_on());
        assert!(off.keeps(0, "anything", "kind"));
        let text = off.with_text("Window");
        assert!(text.is_on());
        assert!(text.keeps(1, "Window not attached", "k"));
        assert!(!text.keeps(1, "window not attached", "k"));
        assert!(text.keeps(1, "other", "Window-kind"));
        assert!(!off.with_text("W.ndow").keeps(1, "Window", "k"));
        let no_warnings = off.with_shown(1, false);
        assert!(no_warnings.is_on());
        assert!(!no_warnings.keeps(1, "x", "k"));
        assert!(no_warnings.keeps(0, "x", "k"));
        assert_eq!(
            filter_line_in(hbs_ui::UiLanguage::Korean, 0),
            "거름 켬 · 숨은 진단 0건"
        );
        assert_eq!(
            filter_line_in(hbs_ui::UiLanguage::English, 3),
            "Filter on · 3 hidden"
        );
    }
}

// Composition overlay and strict UTF-16 conversion adapted from our T004 spike:
// task/T004-ime-input, 83c7f252988538014955ff788bc7954438a1b53b,
// spikes/ime/src/buffer.rs (original project code). See ../NOTICE.md.
// Selection now has an anchor and a caret. Editing uses Unicode scalar boundaries.
use std::{borrow::Cow, ops::Range};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    InvalidRange,
    SplitSurrogate,
    NotCharBoundary,
    Multiline,
    Disabled,
    Composing,
    CompositionRange,
    TooLarge { limit: usize },
}

impl InputError {
    /// The same input fault used as a clause in a disabled control.
    pub fn unavailable_reason_in(&self, lang: crate::UiLanguage) -> String {
        let mut text = self.message_in(lang);
        if lang == crate::UiLanguage::English
            && !matches!(self, Self::SplitSurrogate)
            && let Some(first) = text.get_mut(..1)
        {
            first.make_ascii_lowercase();
        }
        text
    }

    pub fn message_in(&self, lang: crate::UiLanguage) -> String {
        match self {
            Self::InvalidRange => lang.label(
                "Input range is reversed or out of bounds",
                "입력 범위가 뒤집혔거나 값 밖에 있습니다",
            ),
            Self::SplitSurrogate => lang.label(
                "UTF-16 range splits a surrogate pair",
                "UTF-16 범위가 surrogate 쌍을 나눕니다",
            ),
            Self::NotCharBoundary => lang.label(
                "Input range splits a character",
                "범위가 UTF-8 문자 경계가 아닙니다",
            ),
            Self::Multiline => lang.label("Input requires a single line", "줄바꿈은 넣을 수 없음"),
            Self::Disabled => lang.label("Input is disabled", "비활성 입력창은 편집할 수 없습니다"),
            Self::Composing => lang.label(
                "Composition is active",
                "조합 중에는 이 편집을 할 수 없습니다",
            ),
            Self::CompositionRange => lang.label(
                "Invalid composition range",
                "기존 조합과 다른 범위의 조합 요청입니다",
            ),
            Self::TooLarge { limit } => {
                return crate::ui_format!(
                    lang,
                    "Input exceeds the limit of {limit}",
                    "입력은 {limit}바이트를 넘을 수 없습니다"
                );
            }
        }
        .into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Composition {
    range: Range<usize>,
    original: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct InputBuffer {
    text: String,
    anchor: usize,
    caret: usize,
    composition: Option<Composition>,
    // None retains the original single-line contract. Multiline callers choose
    // a fixed code limit; both committed text and the displayed preedit fit it.
    max_bytes: Option<usize>,
}

impl InputBuffer {
    pub fn multiline(max_bytes: usize) -> Self {
        Self {
            max_bytes: Some(max_bytes),
            ..Self::default()
        }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn value(&self) -> String {
        let mut value = self.text.clone();
        if let Some(mark) = &self.composition {
            value.replace_range(mark.range.clone(), &mark.original);
        }
        value
    }
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }
    pub fn caret(&self) -> usize {
        self.caret
    }
    pub fn reversed(&self) -> bool {
        self.caret < self.anchor
    }
    pub fn mark_range(&self) -> Option<Range<usize>> {
        self.composition.as_ref().map(|mark| mark.range.clone())
    }
    pub fn composing(&self) -> bool {
        self.composition.is_some()
    }
    pub fn range_from_utf16(&self, range: Range<usize>) -> Result<Range<usize>, InputError> {
        utf16_range(&self.text, range)
    }
    pub fn range_to_utf16(&self, range: Range<usize>) -> Result<Range<usize>, InputError> {
        self.validate_bytes(&range)?;
        Ok(self.text[..range.start].encode_utf16().count()
            ..self.text[..range.end].encode_utf16().count())
    }
    pub fn selected_utf16(&self) -> Range<usize> {
        let range = self.selection();
        self.text[..range.start].encode_utf16().count()
            ..self.text[..range.end].encode_utf16().count()
    }
    pub fn marked_utf16(&self) -> Option<Range<usize>> {
        self.mark_range().map(|range| {
            self.text[..range.start].encode_utf16().count()
                ..self.text[..range.end].encode_utf16().count()
        })
    }
    pub fn select_utf16(&mut self, range: Range<usize>) -> Result<(), InputError> {
        let range = self.range_from_utf16(range)?;
        self.anchor = range.start;
        self.caret = range.end;
        Ok(())
    }
    pub fn set_value(&mut self, text: &str) -> Result<(), InputError> {
        let text = self.prepare(text)?;
        self.anchor = text.len();
        self.caret = text.len();
        self.text = text.into_owned();
        self.composition = None;
        Ok(())
    }
    fn target(&self, range: Option<Range<usize>>) -> Result<Range<usize>, InputError> {
        match range {
            Some(range) => self.range_from_utf16(range),
            None => Ok(self.mark_range().unwrap_or_else(|| self.selection())),
        }
    }
    pub fn replace(&mut self, range: Option<Range<usize>>, text: &str) -> Result<(), InputError> {
        let text = self.prepare(text)?;
        let target = self.target(range)?;
        self.check_replacement_size(&target, text.len())?;
        self.text.replace_range(target.clone(), &text);
        self.caret = target.start + text.len();
        self.anchor = self.caret;
        self.composition = None;
        Ok(())
    }
    pub fn mark(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
    ) -> Result<(), InputError> {
        // Native selection offsets refer to the supplied (not normalized)
        // preedit. Validate UTF-16 first, then translate any collapsed CRLF.
        let prepared = self.prepare(text)?;
        let target = self.target(range)?;
        let selected = match selected {
            Some(range) => utf16_range(text, range)?,
            None => text.len()..text.len(),
        };
        let selected = if self.max_bytes.is_some() {
            normalized_len(&text[..selected.start])..normalized_len(&text[..selected.end])
        } else {
            selected
        };
        let text = prepared;
        self.check_replacement_size(&target, text.len())?;
        let original = match &self.composition {
            Some(mark) if mark.range == target => mark.original.clone(),
            Some(_) => return Err(InputError::CompositionRange),
            None => self.text[target.clone()].to_owned(),
        };
        self.text.replace_range(target.clone(), &text);
        self.anchor = target.start + selected.start;
        self.caret = target.start + selected.end;
        self.composition = Some(Composition {
            range: target.start..target.start + text.len(),
            original,
        });
        // Windows can send an empty COMPSTR with no subsequent unmark (T004 G2).
        if text.is_empty() {
            self.unmark();
        }
        Ok(())
    }
    pub fn unmark(&mut self) {
        self.composition = None;
    }
    /// The document editor's row buffer (contract 46): `text` as it is, a lone carriage return
    /// included, with the selection `anchor..caret` in bytes of `text`. The caller gives char
    /// boundaries of `text`. Single-line rules still apply to everything replaced or marked
    /// later, so a line break never enters through the input handler.
    pub(crate) fn load_row(text: &str, anchor: usize, caret: usize) -> Self {
        Self {
            text: text.to_owned(),
            anchor,
            caret,
            ..Self::default()
        }
    }
    /// The byte range of `text` a replace or mark with `range` targets: the UTF-16 `range`
    /// converted and checked, or the composition, or the selection.
    pub(crate) fn target_bytes(
        &self,
        range: Option<Range<usize>>,
    ) -> Result<Range<usize>, InputError> {
        self.target(range)
    }
    /// The text the composition stands in for, kept apart from the composing string.
    pub(crate) fn mark_original(&self) -> Option<&str> {
        self.composition.as_ref().map(|mark| mark.original.as_str())
    }
    /// The selection end that is not the caret.
    pub(crate) fn anchor(&self) -> usize {
        self.anchor
    }
    pub fn cursor(&mut self, byte: usize, extend: bool) -> Result<(), InputError> {
        self.validate_bytes(&(byte..byte))?;
        self.caret = byte;
        if !extend {
            self.anchor = byte;
        }
        Ok(())
    }
    pub fn move_cursor(&mut self, key: &str, extend: bool) {
        let selected = self.selection();
        let target = match key {
            "left" if !extend && !selected.is_empty() => selected.start,
            "right" if !extend && !selected.is_empty() => selected.end,
            "left" => self.previous(self.caret),
            "right" => self.next(self.caret),
            "home" => 0,
            "end" => self.text.len(),
            _ => self.caret,
        };
        self.caret = target;
        if !extend {
            self.anchor = target;
        }
    }
    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.caret = self.text.len();
    }
    pub fn delete(&mut self, backward: bool) {
        let mut range = self.selection();
        if range.is_empty() {
            if backward {
                range.start = self.previous(range.start);
            } else {
                range.end = self.next(range.end);
            }
        }
        self.text.replace_range(range.clone(), "");
        self.anchor = range.start;
        self.caret = range.start;
    }
    fn previous(&self, byte: usize) -> usize {
        self.text[..byte]
            .char_indices()
            .next_back()
            .map_or(byte, |(offset, _)| offset)
    }
    fn next(&self, byte: usize) -> usize {
        self.text[byte..]
            .chars()
            .next()
            .map_or(byte, |ch| byte + ch.len_utf8())
    }
    fn validate_bytes(&self, range: &Range<usize>) -> Result<(), InputError> {
        if range.start > range.end || range.end > self.text.len() {
            return Err(InputError::InvalidRange);
        }
        if !self.text.is_char_boundary(range.start) || !self.text.is_char_boundary(range.end) {
            return Err(InputError::NotCharBoundary);
        }
        Ok(())
    }

    fn check_replacement_size(
        &self,
        target: &Range<usize>,
        added: usize,
    ) -> Result<(), InputError> {
        if let Some(limit) = self.max_bytes
            && added > limit.saturating_sub(self.text.len() - target.len())
        {
            return Err(InputError::TooLarge { limit });
        }
        Ok(())
    }

    fn prepare<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, InputError> {
        let Some(limit) = self.max_bytes else {
            single_line(text)?;
            return Ok(Cow::Borrowed(text));
        };
        let len = normalized_len(text);
        if len > limit {
            return Err(InputError::TooLarge { limit });
        }
        if !text.contains('\r') {
            return Ok(Cow::Borrowed(text));
        }
        // Check the normalized size before allocating; a rejected clipboard
        // payload never causes an allocation proportional to its raw size.
        let mut normalized = String::with_capacity(len);
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\r' {
                normalized.push('\n');
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
            } else {
                normalized.push(ch);
            }
        }
        Ok(Cow::Owned(normalized))
    }
}

fn normalized_len(text: &str) -> usize {
    text.len()
        - text
            .as_bytes()
            .windows(2)
            .filter(|pair| *pair == b"\r\n")
            .count()
}

pub(crate) fn single_line(text: &str) -> Result<(), InputError> {
    if text.contains(['\r', '\n']) {
        Err(InputError::Multiline)
    } else {
        Ok(())
    }
}
fn utf16_range(text: &str, range: Range<usize>) -> Result<Range<usize>, InputError> {
    if range.start > range.end {
        return Err(InputError::InvalidRange);
    }
    Ok(utf16_to_byte(text, range.start)?..utf16_to_byte(text, range.end)?)
}
fn utf16_to_byte(text: &str, requested: usize) -> Result<usize, InputError> {
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        if units == requested {
            return Ok(byte);
        }
        units += ch.len_utf16();
        if units > requested {
            return Err(InputError::SplitSurrogate);
        }
    }
    if units == requested {
        Ok(text.len())
    } else {
        Err(InputError::InvalidRange)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "test assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::*;

    #[test]
    fn multiline_normalizes_only_line_endings_and_checks_result_size() {
        let mut b = InputBuffer::multiline(12);
        b.set_value("A\r\n한\r😀\t\0").unwrap();
        assert_eq!(b.text(), "A\n한\n😀\t\0");
        assert_eq!(b.value().len(), 12);
        assert_eq!(b.selected_utf16(), 8..8);
        let saved = b.clone();
        assert_eq!(
            b.replace(None, "X"),
            Err(InputError::TooLarge { limit: 12 })
        );
        assert_eq!(b, saved);
        assert_eq!(
            b.set_value("abcdefghijkl\r\n"),
            Err(InputError::TooLarge { limit: 12 })
        );
        assert_eq!(b, saved);
        // The replacement removes the selected byte count before applying the
        // limit. CRLF contributes one byte, not the two bytes in the payload.
        b.replace(Some(0..1), "\r\n").unwrap();
        assert_eq!(b.value(), "\n\n한\n😀\t\0");
        b.set_value("\r\n".repeat(12).as_str()).unwrap();
        assert_eq!(b.value(), "\n".repeat(12));
    }

    #[test]
    fn multiline_preedit_maps_native_selection_after_lf_normalization() {
        let mut b = InputBuffer::multiline(64);
        b.set_value("abc\nA😀한Z").unwrap();
        b.mark(Some(7..8), "글\r\n😀", Some(3..5)).unwrap();
        assert_eq!(b.text(), "abc\nA😀글\n😀Z");
        assert_eq!(b.value(), "abc\nA😀한Z");
        assert_eq!(b.marked_utf16(), Some(7..11));
        assert_eq!(b.selected_utf16(), 9..11);
        let saved = b.clone();
        assert_eq!(
            b.mark(None, "글\r\n😀", Some(4..5)),
            Err(InputError::SplitSurrogate)
        );
        assert_eq!(b, saved);
        b.mark(None, "한", Some(1..1)).unwrap();
        assert_eq!(b.marked_utf16(), Some(7..8));
        assert_eq!(b.selected_utf16(), 8..8);
        b.unmark();
        b.unmark();
        assert_eq!(b.value(), "abc\nA😀한Z");
        b.mark(Some(8..8), "글", None).unwrap();
        b.mark(None, "", None).unwrap();
        assert!(!b.composing());
        assert_eq!(b.value(), "abc\nA😀한Z");
    }

    #[test]
    fn multiline_size_errors_preserve_preedit_selection_and_value() {
        let mut b = InputBuffer::multiline(12);
        b.set_value("abc\n한").unwrap();
        b.mark(Some(4..5), "😀", Some(0..2)).unwrap();
        let saved = b.clone();
        for text in ["한한한", "😀😀x", "abcdefghi", "\r\n".repeat(9).as_str()] {
            assert_eq!(
                b.replace(None, text),
                Err(InputError::TooLarge { limit: 12 })
            );
            assert_eq!(b, saved);
            assert_eq!(
                b.mark(None, text, None),
                Err(InputError::TooLarge { limit: 12 })
            );
            assert_eq!(b, saved);
        }
        b.replace(None, "😀😀").unwrap();
        assert_eq!(b.value().len(), 12);
        assert_eq!(b.value(), "abc\n😀😀");
    }

    #[test]
    fn multiline_ranges_round_trip_and_failed_edits_are_atomic() {
        for text in ["", "\n", "한\n😀", "A\r\n한\r😀Z", "\r\n\r\n"] {
            let mut base = InputBuffer::multiline(16);
            base.set_value(text).unwrap();
            for byte in 0..=base.text().len() {
                if base.text().is_char_boundary(byte) {
                    let utf16 = base.range_to_utf16(byte..byte).unwrap();
                    assert_eq!(base.range_from_utf16(utf16), Ok(byte..byte));
                }
            }
            let offsets: Vec<_> = (0..=base.text().encode_utf16().count() + 1)
                .chain([usize::MAX])
                .collect();
            for &start in &offsets {
                for &end in &offsets {
                    for inserted in ["글\r\n😀", "\r", "abcdefghijklmnopq"] {
                        let mut b = base.clone();
                        if b.replace(Some(start..end), inserted).is_err() {
                            assert_eq!(b, base);
                        }
                        let mut b = base.clone();
                        if b.mark(Some(start..end), inserted, Some(start..end))
                            .is_err()
                        {
                            assert_eq!(b, base);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn utf16_overlay_rejection_and_idempotent_commit() {
        // WU-5/6, T004 model: astral chars occupy two UTF-16 units.
        let mut b = InputBuffer::default();
        b.set_value("A😀한Z").unwrap();
        b.mark(Some(3..4), "글😀", Some(1..3)).unwrap();
        assert_eq!(b.value(), "A😀한Z");
        assert_eq!(b.text(), "A😀글😀Z");
        assert_eq!(b.selected_utf16(), 4..6);
        assert_eq!(b.marked_utf16(), Some(3..6));
        let saved = b.clone();
        assert_eq!(b.replace(Some(2..3), "X"), Err(InputError::SplitSurrogate));
        assert_eq!(b.cursor(2, false), Err(InputError::NotCharBoundary));
        assert_eq!(
            b.mark(None, "😀", Some(1..1)),
            Err(InputError::SplitSurrogate)
        );
        assert_eq!(b.replace(None, "\r\n"), Err(InputError::Multiline));
        assert_eq!(b, saved);
        b.unmark();
        b.unmark();
        assert_eq!(b.value(), "A😀글😀Z");
        b.replace(Some(3..6), "글😀").unwrap();
        assert_eq!(b.value(), "A😀글😀Z");
        b.set_value("").unwrap();
        b.replace(None, "한").unwrap();
        b.replace(None, "한").unwrap();
        assert_eq!(b.value(), "한한"); // Normal repeated input must remain.
    }

    #[test]
    fn a_loaded_row_keeps_a_lone_carriage_return_and_still_refuses_line_breaks() {
        // Contract 46: the document editor loads one row as it is.
        let mut b = InputBuffer::load_row("a\rb😀", 1, 2);
        assert_eq!(b.text(), "a\rb😀");
        assert_eq!((b.anchor(), b.caret(), b.selection()), (1, 2, 1..2));
        assert_eq!(b.selected_utf16(), 1..2);
        assert_eq!(b.target_bytes(None), Ok(1..2));
        assert_eq!(b.target_bytes(Some(3..5)), Ok(3..7));
        assert_eq!(b.target_bytes(Some(4..4)), Err(InputError::SplitSurrogate));
        let saved = b.clone();
        assert_eq!(b.replace(None, "\r"), Err(InputError::Multiline));
        assert_eq!(b, saved);
        b.mark(None, "한", Some(1..1)).unwrap();
        assert_eq!(b.mark_original(), Some("\r"));
        assert_eq!(b.target_bytes(None), Ok(1..4));
        assert_eq!(b.value(), "a\rb😀");
        b.unmark();
        assert_eq!(b.mark_original(), None);
        assert_eq!(b.text(), "a한b😀");
    }

    #[test]
    fn small_generated_ranges_are_atomic_and_round_trip_at_scalar_boundaries() {
        // WU-5, ER-5: bounded exhaustive property test, no new test dependency.
        // 1 + 5 + 25 + 125 short values, every nearby/reversed range and two extreme offsets.
        let alphabet = ["a", "한", "😀", "ᄀ", "\u{301}"];
        let mut values = vec![String::new()];
        for _ in 0..3 {
            let previous = values.clone();
            for prefix in previous {
                for ch in alphabet {
                    values.push(format!("{prefix}{ch}"));
                }
            }
        }
        values.sort();
        values.dedup();
        for value in values {
            let mut base = InputBuffer::default();
            base.set_value(&value).unwrap();
            for byte in 0..=value.len() {
                if value.is_char_boundary(byte) {
                    let utf16 = base.range_to_utf16(byte..byte).unwrap();
                    assert_eq!(base.range_from_utf16(utf16), Ok(byte..byte));
                }
            }
            let offsets: Vec<_> = (0..=value.encode_utf16().count() + 1)
                .chain([usize::MAX - 1, usize::MAX])
                .collect();
            for &start in &offsets {
                for &end in &offsets {
                    let range = start..end;
                    for text in ["", "글", "😀", "\n"] {
                        let mut b = base.clone();
                        if b.replace(Some(range.clone()), text).is_err() {
                            assert_eq!(b, base);
                        }
                        let mut b = base.clone();
                        if b.mark(Some(range.clone()), text, Some(range.clone()))
                            .is_err()
                        {
                            assert_eq!(b, base);
                        }
                        let mut b = base.clone();
                        if b.select_utf16(range.clone()).is_err() {
                            assert_eq!(b, base);
                        }
                    }
                }
            }
        }
    }
}

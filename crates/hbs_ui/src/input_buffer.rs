// Composition overlay and strict UTF-16 conversion adapted from our T004 spike:
// task/T004-ime-input, 83c7f252988538014955ff788bc7954438a1b53b,
// spikes/ime/src/buffer.rs (original project code). See ../NOTICE.md.
// Selection now has an anchor and a caret. Editing uses Unicode scalar boundaries.
use std::{fmt, ops::Range};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    InvalidRange,
    SplitSurrogate,
    NotCharBoundary,
    Multiline,
    Disabled,
    Composing,
    CompositionRange,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidRange => "입력 범위가 뒤집혔거나 값 밖에 있습니다",
            Self::SplitSurrogate => "UTF-16 범위가 surrogate 쌍을 나눕니다",
            Self::NotCharBoundary => "범위가 UTF-8 문자 경계가 아닙니다",
            Self::Multiline => "줄바꿈은 넣을 수 없음",
            Self::Disabled => "비활성 입력창은 편집할 수 없습니다",
            Self::Composing => "조합 중에는 이 편집을 할 수 없습니다",
            Self::CompositionRange => "기존 조합과 다른 범위의 조합 요청입니다",
        })
    }
}
impl std::error::Error for InputError {}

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
}

impl InputBuffer {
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
        single_line(text)?;
        self.text = text.to_owned();
        self.composition = None;
        self.anchor = text.len();
        self.caret = text.len();
        Ok(())
    }
    fn target(&self, range: Option<Range<usize>>) -> Result<Range<usize>, InputError> {
        match range {
            Some(range) => self.range_from_utf16(range),
            None => Ok(self.mark_range().unwrap_or_else(|| self.selection())),
        }
    }
    pub fn replace(&mut self, range: Option<Range<usize>>, text: &str) -> Result<(), InputError> {
        single_line(text)?;
        let target = self.target(range)?;
        self.text.replace_range(target.clone(), text);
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
        single_line(text)?;
        let target = self.target(range)?;
        let selected = match selected {
            Some(range) => utf16_range(text, range)?,
            None => text.len()..text.len(),
        };
        let original = match &self.composition {
            Some(mark) if mark.range == target => mark.original.clone(),
            Some(_) => return Err(InputError::CompositionRange),
            None => self.text[target.clone()].to_owned(),
        };
        self.text.replace_range(target.clone(), text);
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
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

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

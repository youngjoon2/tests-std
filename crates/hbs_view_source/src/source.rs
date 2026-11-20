//! The widget's source over the text of one document revision (`hbs_view_source.md` 3.1
//! item 1): the physical lines of `hbs_text` as they are, found by a binary search over the
//! line table, never by reading the text.

use std::sync::Arc;

use hbs_text::{ByteRange, LineEnding, TextDocument};
use hbs_ui::editor::{EditorSource, SourceLine};

/// The text of one revision of a document as the widget's source. It holds the snapshot's
/// `Arc<TextDocument>` and nothing else, so making one copies no text.
pub(crate) struct DocumentText(Arc<TextDocument>);

impl DocumentText {
    pub(crate) fn new(text: Arc<TextDocument>) -> DocumentText {
        DocumentText(text)
    }
}

impl EditorSource for DocumentText {
    fn len(&self) -> usize {
        self.0.as_bytes().len()
    }

    fn line_count(&self) -> usize {
        self.0.lines().len()
    }

    fn line(&self, index: usize) -> Option<SourceLine<'_>> {
        let line = self.0.lines().get(index)?;
        let ending = ByteRange {
            start: line.content.end,
            end: line.range.end,
        };
        Some(SourceLine {
            start: line.content.start,
            text: self.0.text(line.content)?,
            ending: self.0.text(ending)?,
        })
    }

    fn line_at(&self, offset: usize) -> Option<usize> {
        if offset > self.len() {
            return None;
        }
        let lines = self.0.lines();
        match lines.last() {
            // An empty text has no line; its only offset is the end row's.
            None => Some(0),
            // The end of a text whose last line has an ending is the end row (46.5).
            Some(last) if offset == self.len() && last.ending != LineEnding::None => {
                Some(lines.len())
            }
            // The line whose range holds the offset; the first one also holds the byte order
            // mark.
            Some(_) => Some(
                lines
                    .partition_point(|line| line.range.start <= offset)
                    .saturating_sub(1),
            ),
        }
    }
}

/// The source of a view whose document the service does not hold (3.1 item 2): no byte.
pub(crate) struct NoText;

impl EditorSource for NoText {
    fn len(&self) -> usize {
        0
    }

    fn line_count(&self) -> usize {
        0
    }

    fn line(&self, _: usize) -> Option<SourceLine<'_>> {
        None
    }

    fn line_at(&self, offset: usize) -> Option<usize> {
        (offset == 0).then_some(0)
    }
}

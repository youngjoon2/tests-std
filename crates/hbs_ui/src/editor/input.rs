// InputHandler API patterns adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/examples/input.rs and
// crates/gpui/src/{input.rs,window.rs} (Apache-2.0), as in ../text_input.rs. See ../../NOTICE.md.
//! The document editor's input handler (`hbs_ui.md` 46.10): every UTF-16 range is counted from
//! the content start of the row of the selection head, over that row's text with the composing
//! string in place, and goes through the kit's one `InputBuffer`.
use super::{
    Composing, DocumentEditor, EditKind, EditorError, EditorEvent, Run, Selection, rules, text,
};
use crate::input_buffer::{InputBuffer, single_line};
use gpui::{
    Bounds, ClipboardItem, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window,
    point, px,
};
use std::ops::Range;

impl DocumentEditor {
    /// The kit buffer the handler works on: the composition's, or the row of the selection
    /// head with the part of the selection inside that row. Also the row and its start.
    fn ime_buffer(&self) -> (InputBuffer, usize, usize) {
        let source = self.source.as_ref();
        if let Some(composing) = &self.composition {
            let row = text::row_of(source, composing.row_start);
            return (composing.buffer.clone(), composing.row_start, row);
        }
        let row = text::row_of(source, self.selection.head);
        let start = text::row_start(source, row);
        let content = text::row_text(source, row);
        let local = |offset: usize| offset.clamp(start, start + content.len()) - start;
        (
            InputBuffer::load_row(
                content,
                local(self.selection.anchor),
                local(self.selection.head),
            ),
            start,
            row,
        )
    }

    fn reject(&mut self, error: crate::InputError, cx: &mut Context<Self>) {
        cx.emit(EditorEvent::Rejected(EditorError::Input(error)));
    }

    /// The source edit that ends a composition: `target` is the range the call replaced in
    /// the buffer text with the composing string, `after` the buffer text afterwards. `None`
    /// when the replaced text does not lie on scalar boundaries of `after`.
    fn composition_edit(
        &self,
        composing: &Composing,
        target: Range<usize>,
        after: &str,
    ) -> Option<(Range<usize>, String)> {
        let mark = composing.mark.clone();
        let original = composing.original;
        let to_source_start = |at: usize| {
            if at <= mark.start {
                at
            } else if at >= mark.end {
                at - mark.len() + original
            } else {
                mark.start
            }
        };
        let to_source_end = |at: usize| {
            if at <= mark.start {
                at
            } else if at >= mark.end {
                at - mark.len() + original
            } else {
                mark.start + original
            }
        };
        let row_len = composing.buffer.text().len() - mark.len() + original;
        let start = mark.start.min(to_source_start(target.start));
        let end = (mark.start + original).max(to_source_end(target.end));
        let replaced_end = after.len().checked_sub(row_len - end)?;
        let inserted = after.get(start..replaced_end)?.to_owned();
        Some((
            composing.row_start + start..composing.row_start + end,
            inserted,
        ))
    }
}

impl EntityInputHandler for DocumentEditor {
    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        self.pending.is_none()
    }

    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        *adjusted = None;
        let (buffer, _, _) = self.ime_buffer();
        match buffer.range_from_utf16(range.clone()) {
            Ok(bytes) => {
                *adjusted = Some(range);
                buffer.text().get(bytes).map(str::to_owned)
            }
            Err(error) => {
                self.reject(error, cx);
                None
            }
        }
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let (buffer, _, _) = self.ime_buffer();
        Some(UTF16Selection {
            range: buffer.selected_utf16(),
            reversed: buffer.reversed(),
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.composition
            .as_ref()
            .and_then(|composing| composing.buffer.marked_utf16())
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        let (buffer, _, _) = self.ime_buffer();
        Some(buffer.text().encode_utf16().count())
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(composing) = &mut self.composition {
            if let Err(error) = composing.buffer.select_utf16(range) {
                self.reject(error, cx);
            }
            cx.notify();
            return;
        }
        let (mut buffer, start, _) = self.ime_buffer();
        match buffer.select_utf16(range) {
            Ok(()) => {
                let selection = Selection {
                    anchor: start + buffer.anchor(),
                    head: start + buffer.caret(),
                };
                self.run = None;
                self.preferred_x = None;
                self.set_selection_internal(selection, cx);
            }
            Err(error) => self.reject(error, cx),
        }
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_local(window, cx);
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A result during a handover must still reach the composition it ends.
        if let Some(composing) = self.composition.take() {
            let mut after = composing.buffer.clone();
            let target = match composing.buffer.target_bytes(range.clone()) {
                Ok(target) => target,
                Err(error) => {
                    self.composition = Some(composing);
                    self.reject(error, cx);
                    return;
                }
            };
            if let Err(error) = after.replace(range, new_text) {
                self.composition = Some(composing);
                self.reject(error, cx);
                return;
            }
            let Some((place, inserted)) = self.composition_edit(&composing, target, after.text())
            else {
                self.composition = Some(composing);
                self.reject(crate::InputError::NotCharBoundary, cx);
                return;
            };
            let caret = composing.row_start + after.caret();
            self.send_commit(place, inserted, Selection::caret(caret), window, cx);
            cx.notify();
            return;
        }
        if let Err(error) = single_line(new_text) {
            self.reject(error, cx);
            return;
        }
        let target = match range {
            None => self.selection.range(),
            Some(range) => {
                let (buffer, start, _) = self.ime_buffer();
                match buffer.target_bytes(Some(range)) {
                    Ok(bytes) => start + bytes.start..start + bytes.end,
                    Err(error) => {
                        self.reject(error, cx);
                        return;
                    }
                }
            }
        };
        let plan = rules::replace(self.source.as_ref(), target, new_text, EditKind::Typing);
        self.send_plan(plan, window, cx);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(composing) = self.composition.take() {
            let mut after = composing.buffer.clone();
            let target = composing.buffer.target_bytes(range.clone());
            match (target, after.mark(range, new_text, new_selected_range)) {
                (Ok(target), Ok(())) => {
                    if after.composing() {
                        self.composition = Composing::new(after, composing.row_start);
                    } else if let Some((place, inserted)) =
                        self.composition_edit(&composing, target, after.text())
                    {
                        // An empty composing string ends the composition (46.10).
                        let caret = composing.row_start + after.caret();
                        self.send_commit(place, inserted, Selection::caret(caret), window, cx);
                    } else {
                        self.composition = Some(composing);
                        self.reject(crate::InputError::NotCharBoundary, cx);
                    }
                }
                (Err(error), _) | (_, Err(error)) => {
                    self.composition = Some(composing);
                    self.reject(error, cx);
                }
            }
            cx.notify();
            return;
        }
        // The same checks of the text and its selection as the kit's buffer makes, before the
        // widget deletes anything for this composition.
        if let Err(error) = InputBuffer::default().mark(None, new_text, new_selected_range.clone())
        {
            self.reject(error, cx);
            return;
        }
        let source = self.source.as_ref();
        let selection = self.selection.range();
        if range.is_none()
            && !selection.is_empty()
            && text::row_of(source, selection.start) != text::row_of(source, selection.end)
        {
            // A selection across rows is deleted first; the commit joins that step (46.10).
            let Some(plan) = rules::replace(source, selection, "", EditKind::Delete) else {
                return;
            };
            if !self.send(plan, window, cx) {
                return;
            }
            self.run = Some(Run::BeforeComposition {
                caret: self.selection.head,
            });
        }
        let (mut buffer, start, _) = self.ime_buffer();
        let target = match buffer.target_bytes(range.clone()) {
            Ok(target) => target,
            Err(error) => {
                self.reject(error, cx);
                return;
            }
        };
        if let Err(error) = buffer.mark(range, new_text, new_selected_range) {
            self.reject(error, cx);
            return;
        }
        if buffer.composing() {
            self.composition = Composing::new(buffer, start);
        } else {
            // An empty composing string over selected text deletes it at once.
            let place = start + target.start..start + target.end;
            self.send_commit(
                place,
                String::new(),
                Selection::caret(start + target.start),
                window,
                cx,
            );
        }
        cx.notify();
    }

    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut Context<Self>) {
        if self.composition.is_some() || self.pending.is_some() {
            self.reject(crate::InputError::Composing, cx);
            return;
        }
        if let Some(clipboard) = item.text() {
            let plan = rules::paste(
                self.source.as_ref(),
                &self.options,
                self.selection,
                &clipboard,
            );
            self.send_plan(plan, window, cx);
        }
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let (buffer, _, row) = self.ime_buffer();
        let bytes = match buffer.range_from_utf16(range_utf16) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.reject(error, cx);
                return None;
            }
        };
        if !self.view.painted {
            return None;
        }
        let text_bounds = self.view.text?;
        let metrics = self.view.metrics?;
        let (left, right) = match self.view.cached(row) {
            Some(cached) => (
                cached.layout.x_for(bytes.start),
                cached.layout.x_for(bytes.end),
            ),
            None => (px(0.), px(0.)),
        };
        let top = self.view.origin.y + metrics.row_height * row as f32;
        let clamp_x = |x: Pixels| {
            (self.view.origin.x + x).clamp(
                text_bounds.left(),
                (text_bounds.right() - px(1.)).max(text_bounds.left()),
            )
        };
        let clamp_y = |y: Pixels| y.clamp(text_bounds.top(), text_bounds.bottom());
        let left = clamp_x(left);
        let right = if bytes.is_empty() {
            left
        } else {
            clamp_x(right)
        };
        Some(Bounds::from_corners(
            point(left, clamp_y(top)),
            point(right, clamp_y(top + metrics.row_height)),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, element_bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        if !self.view.painted || !self.view.text?.contains(&position) {
            return None;
        }
        let metrics = self.view.metrics?;
        let (buffer, _, row) = self.ime_buffer();
        let pointed = ((position.y - self.view.origin.y) / metrics.row_height).floor();
        if pointed < 0. || pointed as usize != row {
            return None;
        }
        let local = self
            .view
            .cached(row)?
            .layout
            .offset_for(position.x - self.view.origin.x);
        buffer
            .range_to_utf16(local..local)
            .ok()
            .map(|range| range.start)
    }
}

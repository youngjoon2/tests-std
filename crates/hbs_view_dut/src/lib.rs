//! A derived DUT form edits revision-bound spans in the workspace document.
mod fields;
pub use fields::{ProfileField, ProfileFields};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, Render, Window, div, prelude::*, px, uniform_list,
};
use hbs_schema::{Quantity, QuantityParseError, UnitTable};
use hbs_station::{BenchPhase, BenchSnapshot, Known, Station, StationEvent};
use hbs_text::{Patch, Revision};
use hbs_ui::{UiAppearance, focus_handle, focus_scope};
use hbs_workspace::{DocumentEvent, DocumentId, Documents, EditFailure, EditMerge, SaveError};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileEditError {
    ReadOnly,
    UnknownField,
    Quantity(QuantityParseError),
    WrongDimension,
    Edit(EditFailure),
}

fn may_edit(bench: &BenchSnapshot) -> bool {
    if bench.stale || bench.pending.is_some() {
        return false;
    }
    match bench.connection {
        None => true,
        Some(id) => bench
            .observation
            .as_ref()
            .is_some_and(|r| r.session == id && r.state == Known::Known(BenchPhase::Disarmed)),
    }
}

pub struct DutView {
    documents: Entity<Documents>,
    document: DocumentId,
    station: Entity<Station>,
    fields: Option<Arc<ProfileFields>>,
    look: Entity<UiAppearance>,
    focus: FocusHandle,
}
impl Focusable for DutView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl DutView {
    pub fn new(
        documents: Entity<Documents>,
        document: DocumentId,
        station: Entity<Station>,
        look: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&look, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&station, |_, _, event: &StationEvent, cx| {
            if matches!(event, StationEvent::Changed(_)) {
                cx.notify()
            }
        })
        .detach();
        cx.subscribe(&documents,move |_,_,event:&DocumentEvent,cx| {
            if matches!(event,DocumentEvent::Changed{id,..} | DocumentEvent::Saved{id,..} | DocumentEvent::SaveFailed{id,..} | DocumentEvent::Closed{id} if *id==document) {cx.notify();}
        }).detach();
        Self {
            documents,
            document,
            station,
            fields: None,
            look,
            focus: focus_handle(tab_index, cx),
        }
    }
    pub fn present(&mut self, fields: Arc<ProfileFields>, cx: &mut Context<Self>) {
        if fields.document == self.document
            && self
                .documents
                .read(cx)
                .snapshot(self.document)
                .is_some_and(|s| s.revision == fields.revision)
        {
            self.fields = Some(fields);
            cx.notify();
        }
    }
    pub fn replace_quantity(
        &mut self,
        index: usize,
        text: &str,
        units: &UnitTable,
        cx: &mut Context<Self>,
    ) -> Result<(), ProfileEditError> {
        if !may_edit(&self.station.read(cx).snapshot().bench) {
            return Err(ProfileEditError::ReadOnly);
        }
        let data = self.fields.as_ref().ok_or(ProfileEditError::UnknownField)?;
        let field = data.rows.get(index).ok_or(ProfileEditError::UnknownField)?;
        let range = field.local_quantity.ok_or(ProfileEditError::ReadOnly)?;
        let value = Quantity::parse(text, units).map_err(ProfileEditError::Quantity)?;
        if value.unit.dimension != field.quantity.unit.dimension {
            return Err(ProfileEditError::WrongDimension);
        }
        let snapshot = self
            .documents
            .read(cx)
            .snapshot(self.document)
            .ok_or(ProfileEditError::Edit(EditFailure::UnknownDocument))?;
        if snapshot.revision != data.revision {
            return Err(ProfileEditError::Edit(EditFailure::StaleBase {
                base: data.revision,
                current: snapshot.revision,
            }));
        }
        let raw = snapshot
            .text
            .text(range)
            .ok_or(ProfileEditError::ReadOnly)?;
        let quote = raw.as_bytes().first().copied();
        if raw.len() < 2
            || !matches!(quote, Some(b'"' | b'\''))
            || raw.as_bytes().last().copied() != quote
        {
            return Err(ProfileEditError::ReadOnly);
        }
        let replacement = value.to_string();
        if replacement
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '"' | '\'' | '\\'))
        {
            return Err(ProfileEditError::ReadOnly);
        }
        let range = hbs_text::ByteRange {
            start: range.start + 1,
            end: range.end - 1,
        };
        self.documents
            .update(cx, |doc, cx| {
                doc.edit(
                    self.document,
                    data.revision,
                    &[Patch {
                        range,
                        text: replacement,
                    }],
                    EditMerge::NewStep,
                    cx,
                )
            })
            .map_err(ProfileEditError::Edit)?;
        Ok(())
    }
    pub fn save(&mut self, cx: &mut Context<Self>) -> Result<Revision, SaveError> {
        self.documents
            .update(cx, |doc, cx| doc.save(self.document, cx))
    }
}
impl Render for DutView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let fields = self.fields.clone();
        let count = fields.as_ref().map_or(0, |f| f.rows.len());
        let height = px(style.metrics.row_height());
        let document = self.documents.read(cx).snapshot(self.document);
        let stale = fields
            .as_ref()
            .is_some_and(|f| document.as_ref().is_none_or(|d| d.revision != f.revision));
        let editable = may_edit(&self.station.read(cx).snapshot().bench);
        focus_scope("dut-profile", &self.focus, style)
            .flex()
            .flex_col()
            .size_full()
            .when(stale, |this| this.child("낡음"))
            .when(!editable, |this| this.child("안전 항목 읽기 전용"))
            .child(
                uniform_list("dut-fields", count, move |range, _, _| {
                    let Some(fields) = &fields else {
                        return Vec::new();
                    };
                    range
                        .map(|i| {
                            let field = &fields.rows[i];
                            div()
                                .flex()
                                .h(height)
                                .gap(px(style.metrics.space()))
                                .child(field.path.clone())
                                .child(field.value.clone())
                                .children(field.inherited_from.clone())
                        })
                        .collect()
                })
                .flex_1()
                .min_h_0(),
            )
    }
}

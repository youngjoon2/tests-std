//! One local edit target and one explicit model preview. All document mutations
//! use slots/DocumentCommand; no CSV edits are constructed by this view.
use super::*;
use crate::{
    candidates,
    presentation::{SlotRow, SlotRowKind},
    preview,
};
use gpui::{canvas, px};
use hbs_doc::{Document, RowId};
use hbs_project::{
    derived::CatalogGeneration,
    revision::RevisionStamp,
    service::{DocumentCommand, OperationReceipt, OperationResult, ServiceError},
    slots::{ParamCommand, RowField, SlotCommand, SlotPreviewId, SlotPreviewStatus},
};
use hbs_ui::{
    InputTextStyle, TextInput, TextInputEvent, TruncatedLabel,
    combobox::{ComboBox, ComboBoxCandidate, ComboBoxEvent},
};

#[path = "structure.rs"]
mod structure;
use structure::StructureDraft;
pub(crate) use structure::{StructureIntent, StructurePosition};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviewPhase {
    #[default]
    None,
    Calculating,
    Ready,
    Stale,
    Failed,
    Submitted,
    Applied,
}

/// Submitted widget text only; this never inspects native windows or pixels.
#[derive(Clone, Debug, Default)]
pub struct EditFrame {
    pub phase: PreviewPhase,
    pub status: Option<SharedString>,
    pub input: Option<SharedString>,
    pub candidates_status: Option<SharedString>,
    pub preview_rows: Vec<(usize, SharedString)>,
    pub can_apply: bool,
    pub position: Option<SharedString>,
    pub preview_summary: Option<SharedString>,
}

#[derive(Clone, Copy)]
pub(crate) enum EditIntent {
    Primary,
    Secondary,
    Description,
    Insert,
    Append,
    Remove,
}
#[derive(Clone, Copy)]
enum Target {
    Row(RowId, RowField),
    Window(SlotKey),
    Value(RowId, usize),
    Key(RowId, usize),
    Insert(RowId, usize),
}
impl Target {
    fn is_command(self) -> bool {
        matches!(self, Self::Row(_, RowField::Command))
    }
    fn is_pair(self) -> bool {
        matches!(self, Self::Insert(..))
    }
    fn command(self, value: String, key: String) -> SlotCommand {
        match self {
            Self::Row(row, field) => SlotCommand::SetRow { row, field, value },
            Self::Window(slot) => SlotCommand::SetWindow { slot, value },
            Self::Value(row, index) => SlotCommand::Param {
                row,
                command: ParamCommand::SetValue { index, value },
            },
            Self::Key(row, index) => SlotCommand::Param {
                row,
                command: ParamCommand::Rename { index, key: value },
            },
            Self::Insert(row, index) => SlotCommand::Param {
                row,
                command: ParamCommand::Insert { index, key, value },
            },
        }
    }
}
struct Draft {
    document: Entity<OpenDocument>,
    stamp: RevisionStamp,
    generation: CatalogGeneration,
    target: Target,
    label: SharedString,
}
struct ActivePreview {
    document: Entity<OpenDocument>,
    id: SlotPreviewId,
    source: Arc<Document>,
    command: SlotCommand,
    stamp: RevisionStamp,
    generation: CatalogGeneration,
    newline_required: bool,
    preparing: bool,
    prepared: bool,
}

pub(crate) struct Editing {
    pub(crate) combo: Entity<ComboBox>,
    pub(crate) value: Entity<TextInput>,
    pub(crate) key: Entity<TextInput>,
    pub(crate) structure_description: Entity<TextInput>,
    draft: Option<Draft>,
    structure: Option<StructureDraft>,
    active: Option<ActivePreview>,
    pending: Vec<(Entity<OpenDocument>, SlotPreviewId)>,
    candidate_token: Arc<()>,
    candidate_task: Option<Task<()>>,
    candidates: Arc<Vec<ComboBoxCandidate>>,
    pub(crate) candidate_status: Option<SharedString>,
    discarded_input: bool,
    preview_task: Option<Task<()>>,
    rows: Rc<RefCell<Arc<preview::PreviewRows>>>,
    pub(crate) list: Entity<VirtualList>,
    pub(crate) phase: PreviewPhase,
    pub(crate) status: Option<SharedString>,
    frame: Rc<RefCell<EditFrame>>,
    buttons: [FocusHandle; 10],
    structure_buttons: [FocusHandle; 15],
}

impl Editing {
    pub(super) fn structure_open(&self) -> bool {
        self.structure.is_some()
    }

    pub(super) fn new(
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<SlotPanel>,
    ) -> Self {
        let combo =
            cx.new(|cx| ComboBox::new(appearance.clone(), InputTextStyle::Content, 20, window, cx));
        let key = cx
            .new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Content, 20, window, cx));
        let value = cx
            .new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Content, 21, window, cx));
        let structure_description = cx
            .new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Content, 22, window, cx));
        // The kit's ComboBox normally consumes the first Escape to close its
        // popup. T105 cancels the entire edit on that same public input event.
        // Composition is still guarded inside TextInput; no raw key listener.
        cx.subscribe_in(
            &combo.read(cx).input(),
            window,
            |this, _, event: &TextInputEvent, window, cx| {
                if matches!(event, TextInputEvent::Cancelled) && this.command_input_open() {
                    this.discard_edit(window, cx);
                }
            },
        )
        .detach();
        cx.subscribe_in(
            &combo,
            window,
            |this, _, event: &ComboBoxEvent, window, cx| {
                if !this.command_input_open() {
                    return;
                }
                match event {
                    ComboBoxEvent::Changed(value) => this.search_commands(value.clone(), cx),
                    ComboBoxEvent::Confirmed(_) => this.confirm_edit(window, cx),
                    ComboBoxEvent::Selected { index, id } => {
                        let chosen = this
                            .edit
                            .candidates
                            .get(*index)
                            .filter(|c| &c.id == id)
                            .map(|c| c.label.clone());
                        if let Some(chosen) = chosen {
                            let input = this.edit.combo.read(cx).input();
                            match input.update(cx, |input, cx| input.set_value(&chosen, window, cx))
                            {
                                Ok(()) => this.confirm_edit(window, cx),
                                Err(error) => this.edit_error(error.to_string(), cx),
                            }
                        }
                    }
                    ComboBoxEvent::Cancelled => this.discard_edit(window, cx),
                    ComboBoxEvent::Rejected(error) => this.edit_error(error.to_string(), cx),
                    ComboBoxEvent::RenderFailed(error) => this.edit_error(error.to_string(), cx),
                    ComboBoxEvent::OpenChanged(_) => {}
                }
            },
        )
        .detach();
        for input in [&key, &value, &structure_description] {
            cx.subscribe_in(
                input,
                window,
                |this, _, event: &TextInputEvent, window, cx| {
                    if this.edit.structure.is_none()
                        && this
                            .edit
                            .draft
                            .as_ref()
                            .is_none_or(|d| d.target.is_command())
                    {
                        return;
                    }
                    match event {
                        TextInputEvent::Confirmed(_) => this.confirm_edit(window, cx),
                        TextInputEvent::Cancelled => this.discard_edit(window, cx),
                        TextInputEvent::Rejected(error) => this.edit_error(error.to_string(), cx),
                        TextInputEvent::RenderFailed(error) => {
                            this.edit_error(error.to_string(), cx)
                        }
                        TextInputEvent::Changed(_) => {}
                    }
                },
            )
            .detach();
        }
        let rows = Rc::new(RefCell::new(Arc::new(preview::PreviewRows {
            changed: false,
            rows: Vec::new(),
            summary: None,
        })));
        let frame = Rc::new(RefCell::new(EditFrame::default()));
        let data = rows.clone();
        let painted = frame.clone();
        let row_appearance = appearance.clone();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                "미리보기 셀 없음",
                appearance,
                30,
                move |index, _, _, _| {
                    let Some(row) = data.borrow().rows.get(index).cloned() else {
                        return div().into_any_element();
                    };
                    let text = row.text;
                    let tone = if matches!(row.kind, preview::PreviewRowKind::Impact(_)) {
                        Token::TextAccent
                    } else {
                        Token::Text
                    };
                    let recorded = text.clone();
                    let painted = painted.clone();
                    div()
                        .relative()
                        .size_full()
                        .min_w_0()
                        .overflow_hidden()
                        .child(
                            TruncatedLabel::new(
                                ("slot-preview-row", index),
                                text,
                                row_appearance.clone(),
                            )
                            .content_style(true)
                            .color(tone),
                        )
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |_, _, _, _| {
                                    painted
                                        .borrow_mut()
                                        .preview_rows
                                        .push((index, recorded.clone()))
                                },
                            )
                            .absolute()
                            .size_full(),
                        )
                        .into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        Self {
            combo,
            value,
            key,
            structure_description,
            draft: None,
            structure: None,
            active: None,
            pending: Vec::new(),
            candidate_token: Arc::new(()),
            candidate_task: None,
            candidates: Arc::new(Vec::new()),
            candidate_status: None,
            discarded_input: false,
            preview_task: None,
            rows,
            list,
            phase: PreviewPhase::None,
            status: None,
            frame,
            // Fixed controls, independent of document/preview row count (PF-2).
            // Keep T077's list/fold Tab cycle. The persistent toolbar has the
            // same commands as the documented shortcuts; transient edit and
            // preview controls join Tab order only while they are visible.
            buttons: std::array::from_fn(|index| {
                focus_handle(index as isize + 2, cx).tab_stop(index >= 7)
            }),
            structure_buttons: std::array::from_fn(|index| {
                focus_handle(index as isize + 40, cx).tab_stop(index >= 8)
            }),
        }
    }
}

impl SlotPanel {
    /// Drafts (including composition), calculating/ready previews, and submitted
    /// operations until their receipt arrives. Each document is returned once.
    /// Submitted documents remain tracked after switching the visible document.
    /// Composition must connect this query to CloseGuard; this view never closes
    /// a document or confirms input on behalf of that consumer (T105 decision 9).
    pub fn uncommitted_documents(&self) -> Vec<Entity<OpenDocument>> {
        let mut documents = Vec::new();
        for (document, _) in &self.edit.pending {
            if !documents.contains(document) {
                documents.push(document.clone());
            }
        }
        if let Some(draft) = &self.edit.draft
            && !documents.contains(&draft.document)
        {
            documents.push(draft.document.clone());
        }
        if let Some(draft) = &self.edit.structure
            && !documents.contains(&draft.document)
        {
            documents.push(draft.document.clone());
        }
        if (matches!(
            self.edit.phase,
            PreviewPhase::Calculating
                | PreviewPhase::Ready
                | PreviewPhase::Stale
                | PreviewPhase::Submitted
        ) || self
            .edit
            .active
            .as_ref()
            .is_some_and(|active| active.newline_required))
            && let Some(active) = &self.edit.active
            && !documents.contains(&active.document)
        {
            documents.push(active.document.clone());
        }
        documents
    }
    pub fn editing_frame(&self) -> EditFrame {
        self.edit.frame.borrow().clone()
    }
    pub fn preview_phase(&self) -> PreviewPhase {
        self.edit.phase
    }
    pub(crate) fn has_draft(&self) -> bool {
        self.edit.draft.is_some() || self.edit.structure.is_some()
    }
    fn edit_error(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.edit.status = Some(text.into());
        cx.notify();
    }
    fn cursor_row(&self, cx: &App) -> Option<Arc<SlotRow>> {
        self.list.read(cx).selected().and_then(|index| {
            self.display
                .borrow()
                .visible
                .as_ref()?
                .rows
                .get(index)
                .cloned()
        })
    }
    pub(crate) fn toggle_params(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.current(cx) {
            self.edit_error("현재 계획을 기다린 뒤 Params를 펼치세요", cx);
            return;
        }
        let Some(row) = self.cursor_row(cx) else {
            return;
        };
        if let Some(editable) = &row.editable {
            self.folds.push(FoldChange::Params(editable.row));
            self.start_job(window, cx);
            self.update_status();
            cx.notify();
        } else {
            self.edit_error("Params를 펼칠 데이터 행을 고르세요", cx);
        }
    }
    pub(crate) fn edit_selected(
        &mut self,
        intent: EditIntent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.has_draft() {
            self.edit_error("먼저 입력을 확정하거나 취소하세요", cx);
            return;
        }
        if !self.current(cx) {
            self.edit_error("현재 계획을 기다린 뒤 편집하세요", cx);
            return;
        }
        let Some(row) = self.cursor_row(cx) else {
            self.edit_error("먼저 편집할 행이나 슬롯을 고르세요", cx);
            return;
        };
        if row.kind == SlotRowKind::Slot
            && matches!(intent, EditIntent::Primary | EditIntent::Secondary)
        {
            if let Some(slot) = row.slot {
                // Input W is deliberately empty. A plan observation is not a
                // stored common cell value (document 03 §1 L14–22).
                self.begin_target(
                    Target::Window(slot),
                    String::new(),
                    format!(
                        "TC {} / Sequence {} · 모든 행의 WindowTime에 쓸 W",
                        slot.tc, slot.sequence
                    ),
                    window,
                    cx,
                );
            }
            return;
        }
        let Some(data) = &row.editable else {
            self.edit_error("이 항목에는 편집할 칸이 없습니다", cx);
            return;
        };
        let pair = row
            .param_index
            .filter(|index| *index < data.params.pairs.len());
        let (target, value, label) = match intent {
            EditIntent::Primary if row.kind == SlotRowKind::Param => {
                let Some(index) = pair else {
                    return;
                };
                (
                    Target::Value(data.row, index),
                    data.params.pairs[index].value.to_string(),
                    "Params 값",
                )
            }
            EditIntent::Secondary if row.kind == SlotRowKind::Param => {
                let Some(index) = pair else {
                    return;
                };
                (
                    Target::Key(data.row, index),
                    data.params.pairs[index].key.to_string(),
                    "Params 키",
                )
            }
            EditIntent::Insert | EditIntent::Append => {
                if let Some(reason) = &data.params.unavailable {
                    self.edit_error(reason.clone(), cx);
                    return;
                }
                let index = if matches!(intent, EditIntent::Append) {
                    data.params.pairs.len()
                } else if let Some(index) = row.param_index {
                    index
                } else {
                    self.edit_error(
                        "앞에 넣을 Params 쌍을 고르세요 · 끝에 넣기는 Ctrl+Insert",
                        cx,
                    );
                    return;
                };
                (
                    Target::Insert(data.row, index),
                    String::new(),
                    "Params 쌍 넣기 · 키 / 값",
                )
            }
            EditIntent::Primary if row.kind == SlotRowKind::ParamEnd => {
                self.edit_selected(EditIntent::Append, window, cx);
                return;
            }
            EditIntent::Remove => {
                if let Some(reason) = &data.params.unavailable {
                    self.edit_error(reason.clone(), cx);
                    return;
                }
                let Some(index) = pair else {
                    self.edit_error("뺄 Params 쌍을 고르세요", cx);
                    return;
                };
                self.request_preview(
                    SlotCommand::Param {
                        row: data.row,
                        command: ParamCommand::Remove { index },
                    },
                    window,
                    cx,
                );
                return;
            }
            EditIntent::Primary if row.kind == SlotRowKind::Row => (
                Target::Row(data.row, RowField::Command),
                data.command.as_deref().unwrap_or("").to_owned(),
                "Command",
            ),
            EditIntent::Secondary if row.kind == SlotRowKind::Row => (
                Target::Row(data.row, RowField::WindowTime),
                data.window_time.as_deref().unwrap_or("").to_owned(),
                "WindowTime",
            ),
            EditIntent::Description if row.kind == SlotRowKind::Row => (
                Target::Row(data.row, RowField::Description),
                data.description.as_deref().unwrap_or("").to_owned(),
                "Description",
            ),
            _ => {
                self.edit_error("데이터 행 또는 편집할 Params 쌍을 고르세요", cx);
                return;
            }
        };
        let unreadable = match target {
            Target::Row(_, RowField::Command) => data.command.is_none(),
            Target::Row(_, RowField::WindowTime) => data.window_time.is_none(),
            Target::Row(_, RowField::Description) => data.description.is_none(),
            _ => false,
        };
        let label = if let Target::Insert(_, index) = target {
            if index == data.params.pairs.len() {
                format!("줄 {} · Params 끝에 쌍 넣기 · 키 / 값", data.line)
            } else {
                format!(
                    "줄 {} · Params 쌍 {} 앞에 넣기 · 키 / 값",
                    data.line,
                    index + 1
                )
            }
        } else if unreadable {
            format!(
                "줄 {} · {label} · 기존 칸 읽기 불가 · 새 값 입력",
                data.line
            )
        } else {
            format!("줄 {} · {label}", data.line)
        };
        self.begin_target(target, value, label, window, cx);
    }
    fn begin_target(
        &mut self,
        target: Target,
        value: String,
        label: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.document.as_ref().and_then(WeakEntity::upgrade) else {
            return;
        };
        let snapshot = document.read(cx).snapshot();
        let draft = Draft {
            stamp: snapshot.stamp.clone(),
            generation: document
                .read(cx)
                .derived()
                .read(cx)
                .catalog_generation()
                .clone(),
            document,
            target,
            label: label.into(),
        };
        let input = if target.is_command() {
            self.edit.combo.read(cx).input()
        } else {
            self.edit.value.clone()
        };
        if let Err(error) = input.update(cx, |input, cx| input.set_value(&value, window, cx)) {
            self.edit_error(error.to_string(), cx);
            return;
        }
        if target.is_pair()
            && let Err(error) = self
                .edit
                .key
                .update(cx, |input, cx| input.set_value("", window, cx))
        {
            self.edit_error(error.to_string(), cx);
            return;
        }
        self.edit.draft = Some(draft);
        self.edit.discarded_input = false;
        self.edit.status = None;
        self.edit.candidate_status = None;
        if target.is_command() {
            self.search_commands(value.into(), cx);
        }
        window.focus(
            &if target.is_pair() {
                self.edit.key.read(cx).focus_handle(cx)
            } else {
                input.read(cx).focus_handle(cx)
            },
            cx,
        );
        cx.notify();
    }
    fn search_commands(&mut self, value: SharedString, cx: &mut Context<Self>) {
        let token = Arc::new(());
        self.edit.candidate_token = token.clone();
        let catalog = self
            .workspace
            .read(cx)
            .project()
            .and_then(|project| project.read(cx).catalog().cloned());
        let query = value.clone();
        let work = cx.background_executor().spawn(async move {
            let prepared = candidates::prepare_candidates(catalog.as_deref(), &value);
            let stored = Arc::new(prepared.candidates.clone());
            (prepared, stored)
        });
        self.edit.candidate_task = Some(cx.spawn(async move |this, cx| {
            let (prepared, stored) = work.await;
            let mut pending = Some((prepared, stored));
            let _ = this.update(cx, |panel, cx| {
                if !Arc::ptr_eq(&panel.edit.candidate_token, &token) || !panel.command_input_open()
                {
                    return;
                }
                if let Some((document, stamp, generation)) = panel.draft_context() {
                    let doc = document.read(cx);
                    if stamp.freshness(&doc.snapshot().stamp) != Freshness::Current
                        || generation != doc.derived().read(cx).catalog_generation()
                    {
                        return;
                    }
                }
                let Some((prepared, stored)) = pending.take() else {
                    return;
                };
                match panel.edit.combo.update(cx, |combo, cx| {
                    combo.set_candidates(query, prepared.candidates, cx)
                }) {
                    Ok(true) => {
                        let old = std::mem::replace(&mut panel.edit.candidates, stored);
                        cx.background_executor()
                            .spawn(async move { drop(old) })
                            .detach();
                        panel.edit.candidate_status = prepared.status;
                    }
                    Ok(false) => {}
                    Err(error) => {
                        panel.edit.status = Some(format!("명령 후보 표시 실패: {error}").into())
                    }
                }
                cx.notify();
            });
            cx.background_executor()
                .spawn(async move { drop(pending) })
                .detach();
        }));
    }
    pub(crate) fn confirm_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.structure.is_some() {
            self.confirm_structure(window, cx);
            return;
        }
        let Some(draft) = &self.edit.draft else {
            return;
        };
        if self.workspace.read(cx).visible() != Some(&draft.document) {
            self.clear_draft(window, cx);
            self.edit_error("보이는 문서가 바뀌어 확정 전 입력을 버렸습니다", cx);
            return;
        }
        let input = if draft.target.is_command() {
            self.edit.combo.read(cx).input()
        } else {
            self.edit.value.clone()
        };
        if input.read(cx).composition().is_some()
            || (draft.target.is_pair() && self.edit.key.read(cx).composition().is_some())
        {
            return;
        }
        if draft
            .stamp
            .freshness(&draft.document.read(cx).snapshot().stamp)
            != Freshness::Current
            || &draft.generation
                != draft
                    .document
                    .read(cx)
                    .derived()
                    .read(cx)
                    .catalog_generation()
        {
            self.clear_draft(window, cx);
            self.edit_error("보이는 문서나 결과가 바뀌어 확정 전 입력을 버렸습니다", cx);
            return;
        }
        let command = draft.target.command(
            input.read(cx).value().to_owned(),
            self.edit.key.read(cx).value().to_owned(),
        );
        self.clear_draft(window, cx);
        self.request_preview(command, window, cx);
    }
    fn clear_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let destination = self.list.read(cx).focus_handle(cx);
        for handle in [
            self.edit.combo.read(cx).focus_handle(cx),
            self.edit.value.read(cx).focus_handle(cx),
            self.edit.key.read(cx).focus_handle(cx),
            self.edit.structure_description.read(cx).focus_handle(cx),
        ] {
            restore_hidden_focus(&handle, &destination, window, cx);
        }
        restore_hidden_focus(&self.edit.buttons[7], &destination, window, cx);
        self.edit.draft = None;
        self.edit.structure = None;
        for handle in &self.edit.structure_buttons[8..] {
            restore_hidden_focus(handle, &destination, window, cx);
        }
        self.edit.candidate_token = Arc::new(());
        self.edit.candidate_task = None;
        self.edit.candidate_status = None;
        self.edit.combo.update(cx, |combo, cx| combo.close(cx));
    }
    fn clear_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        restore_hidden_focus(
            &self.edit.list.read(cx).focus_handle(cx),
            &self.list.read(cx).focus_handle(cx),
            window,
            cx,
        );
        for handle in &self.edit.buttons[8..] {
            restore_hidden_focus(handle, &self.list.read(cx).focus_handle(cx), window, cx);
        }
        for handle in &self.edit.structure_buttons[13..] {
            restore_hidden_focus(handle, &self.list.read(cx).focus_handle(cx), window, cx);
        }
        self.edit.preview_task = None;
        let source = self.edit.active.take().map(|active| active.source);
        let rows = std::mem::replace(
            &mut *self.edit.rows.borrow_mut(),
            Arc::new(preview::PreviewRows {
                changed: false,
                rows: Vec::new(),
                summary: None,
            }),
        );
        cx.background_executor()
            .spawn(async move {
                drop((source, rows));
            })
            .detach();
        self.edit.list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(0, cx);
        });
        self.edit.phase = PreviewPhase::None;
    }
    pub(crate) fn discard_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_draft(window, cx);
        let submitted = self.edit.phase == PreviewPhase::Submitted;
        self.clear_preview(window, cx);
        self.edit.status = Some(
            if submitted {
                "이미 보낸 반영 요청은 취소되지 않음 · 결과를 기다리는 중"
            } else {
                "입력과 미리보기를 버렸습니다"
            }
            .into(),
        );
        cx.notify();
    }
    pub(super) fn leave_edit_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let discarded = self.has_draft();
        self.clear_draft(window, cx);
        self.clear_preview(window, cx);
        self.edit.discarded_input = discarded;
        self.edit.status =
            discarded.then(|| "보이는 문서가 바뀌어 확정 전 입력을 버렸습니다".into());
    }
    pub(crate) fn request_preview(
        &mut self,
        command: SlotCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.document.as_ref().and_then(WeakEntity::upgrade) else {
            return;
        };
        let snapshot = document.read(cx).snapshot().clone();
        let generation = document
            .read(cx)
            .derived()
            .read(cx)
            .catalog_generation()
            .clone();
        self.clear_preview(window, cx);
        let id = document.update(cx, |document, cx| {
            document.request_slot_preview(snapshot.stamp.clone(), command.clone(), cx)
        });
        self.edit.active = Some(ActivePreview {
            document,
            id,
            source: snapshot.document,
            command,
            stamp: snapshot.stamp,
            generation,
            newline_required: false,
            preparing: false,
            prepared: false,
        });
        self.refresh_edit(window, cx);
    }
    pub(super) fn refresh_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let invalid_draft = self
            .draft_context()
            .is_some_and(|(document, stamp, generation)| {
                let doc = document.read(cx);
                stamp.freshness(&doc.snapshot().stamp) != Freshness::Current
                    || generation != doc.derived().read(cx).catalog_generation()
            });
        if invalid_draft {
            self.clear_draft(window, cx);
            self.edit.discarded_input = true;
            self.edit.status = Some("보이는 문서나 결과가 바뀌어 확정 전 입력을 버렸습니다".into());
        }
        let Some(active) = &mut self.edit.active else {
            return;
        };
        let doc = active.document.read(cx);
        let Some(state) = doc.slot_preview().filter(|state| state.id == active.id) else {
            active.newline_required = false;
            self.edit.phase = PreviewPhase::Failed;
            self.edit.status = Some("다른 미리보기 요청으로 대체됨 · 다시 요청하세요".into());
            return;
        };
        // The explicit separator choice retains the user's command and values;
        // include that unfinished choice in the close query until discarded.
        active.newline_required = matches!(
            state.status,
            SlotPreviewStatus::Failed(hbs_project::slots::SlotError::NewlineRequired)
        );
        // Submitted takes precedence over staleness: no successful mutation is
        // claimed until the receipt is returned (project interface §14.4).
        let (phase, status) = match &state.status {
            SlotPreviewStatus::Submitted(_) => (
                PreviewPhase::Submitted,
                "반영 요청을 보냄 · 결과를 기다리는 중".to_owned(),
            ),
            SlotPreviewStatus::Failed(error) => (
                PreviewPhase::Failed,
                preview::slot_command_error(error, Some(&active.source), &active.command),
            ),
            _ if doc.slot_preview_freshness(cx) == Some(Freshness::Stale) => (
                PreviewPhase::Stale,
                "문서가 바뀌어 다시 계산해야 함 · 반영할 수 없음".to_owned(),
            ),
            SlotPreviewStatus::Calculating => {
                (PreviewPhase::Calculating, "미리보기 계산 중".to_owned())
            }
            SlotPreviewStatus::Ready(_) if !active.prepared => (
                PreviewPhase::Calculating,
                "미리보기 표시 준비 중".to_owned(),
            ),
            SlotPreviewStatus::Ready(_) => (
                PreviewPhase::Ready,
                if self.edit.rows.borrow().changed {
                    "미리보기 · 계획(Studio 계산) · 반영 전"
                } else {
                    "바뀌는 것 없음 · 계획(Studio 계산)"
                }
                .to_owned(),
            ),
        };
        self.edit.phase = phase;
        self.edit.status = Some(if self.edit.discarded_input {
            format!("보이는 문서나 결과가 바뀌어 확정 전 입력을 버렸습니다 · {status}").into()
        } else {
            status.into()
        });
        if let SlotPreviewStatus::Ready(preview) = &state.status
            && !active.preparing
            && !active.prepared
        {
            active.preparing = true;
            let preview = preview.clone();
            let source = active.source.clone();
            let id = active.id.clone();
            let document = active.document.clone();
            let work = cx
                .background_executor()
                .spawn(async move { Arc::new(preview::prepare(&preview, &source)) });
            self.edit.preview_task = Some(cx.spawn_in(window, async move |this, cx| {
                let rows = work.await;
                let _ = this.update_in(cx, |panel, window, cx| {
                    if let Some(active) = &mut panel.edit.active
                        && active.id == id
                        && active.document == document
                    {
                        active.preparing = false;
                        active.prepared = true;
                        let count = rows.rows.len();
                        let old =
                            std::mem::replace(&mut *panel.edit.rows.borrow_mut(), rows.clone());
                        cx.background_executor()
                            .spawn(async move { drop(old) })
                            .detach();
                        panel
                            .edit
                            .list
                            .update(cx, |list, cx| list.set_count(count, cx));
                        panel.refresh_edit(window, cx);
                        cx.notify();
                    }
                });
                cx.background_executor()
                    .spawn(async move { drop(rows) })
                    .detach();
            }));
        }
        cx.notify();
    }
    pub(crate) fn can_apply(&self, cx: &App) -> bool {
        if self.has_draft() || self.edit.phase != PreviewPhase::Ready {
            return false;
        }
        self.edit.active.as_ref().is_some_and(|active| {
            let doc = active.document.read(cx);
            self.workspace.read(cx).visible() == Some(&active.document)
                && active.prepared
                && doc.slot_preview_freshness(cx) == Some(Freshness::Current)
                && doc.slot_preview().is_some_and(|state| {
                    state.id == active.id && matches!(state.status, SlotPreviewStatus::Ready(_))
                })
        })
    }
    pub(crate) fn apply_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_apply(cx) {
            return;
        }
        let Some(active) = &self.edit.active else {
            return;
        };
        let document = active.document.clone();
        let id = active.id.clone();
        let source = active.source.clone();
        match document.update(cx, |doc, cx| doc.apply_slot_preview(&id, cx)) {
            Err(error) => {
                self.edit.phase = PreviewPhase::Failed;
                self.edit_error(preview::slot_error(&error, Some(&source)), cx);
            }
            Ok(operation) => {
                self.edit.pending.push((document.clone(), id.clone()));
                self.refresh_edit(window, cx);
                cx.spawn_in(window, async move |this, cx| {
                    let receipt = operation.await;
                    // Error details can include source excerpts; prepare off-thread.
                    let result = cx
                        .background_executor()
                        .spawn(async move { receipt_message(receipt, &source) })
                        .await;
                    let _ = this.update_in(cx, |panel, window, cx| {
                        panel.finish_apply(document, id, result, window, cx)
                    });
                })
                .detach();
            }
        }
    }
    pub(crate) fn finish_apply(
        &mut self,
        document: Entity<OpenDocument>,
        id: SlotPreviewId,
        result: Result<SharedString, SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.refresh_edit(window, cx);
        self.edit
            .pending
            .retain(|(doc, request)| doc != &document || request != &id);
        if self
            .edit
            .active
            .as_ref()
            .is_some_and(|active| active.id == id && active.document == document)
        {
            self.clear_preview(window, cx);
            self.edit.phase = if result.is_ok() {
                PreviewPhase::Applied
            } else {
                PreviewPhase::Failed
            };
            let message = match result {
                Ok(message) | Err(message) => message,
            };
            self.edit.status = Some(self.with_discard_notice(message));
        } else if let Err(error) = result {
            // A switched/dismissed view must still disclose a submitted failure.
            self.edit.status = Some(
                format!(
                    "이전 문서의 반영 실패: {} · {error}",
                    document.read(cx).snapshot().disk.path().display()
                )
                .into(),
            );
        }
        cx.notify();
    }
    pub(crate) fn document_command(
        &mut self,
        command: DocumentCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.has_draft() {
            self.edit_error("편집 중인 입력을 먼저 확정하거나 취소하세요", cx);
            return;
        }
        let Some(document) = self.document.as_ref().and_then(WeakEntity::upgrade) else {
            return;
        };
        let source = document.read(cx).snapshot().document.clone();
        let operation = document.read(cx).submit(command);
        cx.spawn_in(window, async move |this, cx| {
            let receipt = operation.await;
            let result = cx
                .background_executor()
                .spawn(async move { receipt_message(receipt, &source) })
                .await;
            let _ = this.update_in(cx, |panel, window, cx| {
                // Completion belongs to the original document; it is never
                // translated into an edit of the newly visible document.
                if panel
                    .document
                    .as_ref()
                    .is_some_and(|d| d.entity_id() == document.entity_id())
                {
                    panel.refresh_edit(window, cx);
                    let message = match result {
                        Ok(message) | Err(message) => message,
                    };
                    panel.edit.status = Some(
                        if panel.edit.active.is_some()
                            && let Some(state) = &panel.edit.status
                        {
                            format!("{message} · {state}").into()
                        } else {
                            panel.with_discard_notice(message)
                        },
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }
    fn with_discard_notice(&self, message: SharedString) -> SharedString {
        if self.edit.discarded_input {
            format!("보이는 문서나 결과가 바뀌어 확정 전 입력을 버렸습니다 · {message}").into()
        } else {
            message
        }
    }
    pub(super) fn editing_controls(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let style = self.appearance.read(cx).snapshot();
        let mut bar = div().flex().flex_wrap().flex_shrink_0();
        for (index, label, intent) in [
            (0, "명령·값·대표 시간 (F2)", EditIntent::Primary),
            (1, "시간·키 (Shift+F2)", EditIntent::Secondary),
            (2, "설명 (Ctrl+F2)", EditIntent::Description),
            (3, "쌍 앞에 넣기 (Insert)", EditIntent::Insert),
            (4, "쌍 끝에 넣기 (Ctrl+Insert)", EditIntent::Append),
            (5, "쌍 빼기 (Delete)", EditIntent::Remove),
        ] {
            let owner = cx.weak_entity();
            bar = bar.child(
                Button::new(
                    ("slot-edit", index),
                    label,
                    &self.edit.buttons[index],
                    self.appearance.clone(),
                )
                .disabled(self.has_draft() || self.state != SlotState::Current)
                .on_activate(move |window, cx| {
                    let _ = owner.update(cx, |panel, cx| panel.edit_selected(intent, window, cx));
                }),
            );
        }
        let owner = cx.weak_entity();
        bar.child(
            Button::new(
                "slot-params",
                "Params 펼침 (Alt+P)",
                &self.edit.buttons[6],
                self.appearance.clone(),
            )
            .on_activate(move |window, cx| {
                let _ = owner.update(cx, |panel, cx| panel.toggle_params(window, cx));
            }),
        )
        .bg(style.theme.color(Token::ToolbarBackground))
        .into_any_element()
    }
    pub(super) fn retire_edit_buffers(&mut self, cx: &mut App) {
        let rows = std::mem::take(&mut *self.edit.rows.borrow_mut());
        let candidates = std::mem::take(&mut self.edit.candidates);
        let source = self.edit.active.take().map(|active| active.source);
        cx.background_executor()
            .spawn(async move {
                drop((rows, candidates, source));
            })
            .detach();
    }
    pub(super) fn editing_area(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let style = self.appearance.read(cx).snapshot();
        let can_apply = self.can_apply(cx);
        *self.edit.frame.borrow_mut() = EditFrame {
            phase: self.edit.phase,
            status: self.edit.status.clone(),
            input: self.edit.draft.as_ref().map(|d| d.label.clone()),
            candidates_status: self.edit.candidate_status.clone(),
            can_apply,
            preview_rows: Vec::new(),
            position: self
                .edit
                .structure
                .as_ref()
                .and_then(|draft| draft.position.clone()),
            preview_summary: self.edit.rows.borrow().summary.clone(),
        };
        if let Some(draft) = &self.edit.structure {
            self.edit.frame.borrow_mut().input = Some(draft.label.clone());
        }
        let mut area = div()
            .flex()
            .flex_col()
            .min_h_0()
            .flex_shrink_0()
            .bg(style.theme.color(Token::EditorSubheaderBackground));
        if let Some(status) = &self.edit.status {
            area = area.child(status_label(status.clone(), self.appearance.clone()));
        }
        if let Some(summary) = &self.edit.rows.borrow().summary {
            area = area.child(status_label(summary.clone(), self.appearance.clone()));
        }
        if self.edit.structure.is_some() {
            area = area.child(self.structure_fields(cx));
        }
        if self.newline_choice_available(cx) {
            area = area.child(self.newline_controls(cx));
        }
        if let Some(draft) = &self.edit.draft {
            area = area.child(status_label(draft.label.clone(), self.appearance.clone()));
            let mut fields = div().flex().min_w_0().w_full();
            if draft.target.is_command() {
                fields = fields.child(div().flex_1().min_w_0().child(self.edit.combo.clone()));
            } else {
                if draft.target.is_pair() {
                    fields = fields.child(div().flex_1().min_w_0().child(self.edit.key.clone()));
                }
                fields = fields.child(div().flex_1().min_w_0().child(self.edit.value.clone()));
            }
            area = area.child(fields);
            if let Some(status) = &self.edit.candidate_status {
                area = area.child(status_label(status.clone(), self.appearance.clone()));
            }
            let owner = cx.weak_entity();
            area = area.child(
                Button::new(
                    "slot-confirm",
                    "미리보기 요청 (Enter)",
                    &self.edit.buttons[7],
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    let _ = owner.update(cx, |panel, cx| panel.confirm_edit(window, cx));
                }),
            );
        }
        if self.edit.structure.is_some() {
            let owner = cx.weak_entity();
            area = area.child(
                Button::new(
                    "slot-confirm",
                    "미리보기 요청 (Enter / Ctrl+Shift+Enter)",
                    &self.edit.buttons[7],
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    let _ = owner.update(cx, |panel, cx| panel.confirm_edit(window, cx));
                }),
            );
        }
        if self.edit.active.is_some() || self.has_draft() {
            let apply = cx.weak_entity();
            let cancel = cx.weak_entity();
            area = area.child(
                div()
                    .flex()
                    .child(
                        Button::new(
                            "slot-apply",
                            "반영 (Ctrl+Enter)",
                            &self.edit.buttons[8],
                            self.appearance.clone(),
                        )
                        .disabled(!can_apply)
                        .on_activate(move |window, cx| {
                            let _ = apply.update(cx, |panel, cx| panel.apply_preview(window, cx));
                        }),
                    )
                    .child(
                        Button::new(
                            "slot-discard",
                            "버리기 (Escape)",
                            &self.edit.buttons[9],
                            self.appearance.clone(),
                        )
                        .on_activate(move |window, cx| {
                            let _ = cancel.update(cx, |panel, cx| panel.discard_edit(window, cx));
                        }),
                    ),
            );
        }
        if self.edit.list.read(cx).count() > 0 {
            let painted = self.edit.frame.clone();
            // Six fixed-height rows leave the card list usable. All remaining
            // cells and impact details scroll in the kit list (PF-2, ST-3).
            area = area.child(
                div()
                    .relative()
                    .h(px(style.metrics.row_height() * 6.))
                    .min_h_0()
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |_, _, _, _| painted.borrow_mut().preview_rows.clear(),
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(self.edit.list.clone()),
            );
        }
        area.into_any_element()
    }
}

pub(crate) fn receipt_message(
    receipt: Result<Arc<OperationReceipt>, ServiceError>,
    source: &Document,
) -> Result<SharedString, SharedString> {
    match receipt {
        Ok(receipt) => match &receipt.result {
            OperationResult::Edited(Ok(outcome)) => Ok(if outcome.changed {
                "문서에 반영됨"
            } else {
                "바뀌는 것 없음"
            }
            .into()),
            OperationResult::Edited(Err(error)) | OperationResult::Rejected(error) => {
                Err(preview::service_error(error, Some(source)).into())
            }
            OperationResult::Saved(Ok(saved)) => Ok(match &saved.remaining_backup {
                Some(error) => format!("저장됨 · 백업 파일 정리 실패: {error}").into(),
                None => "저장됨".into(),
            }),
            OperationResult::Saved(Err(hbs_project::SaveError::Conflict {
                observed,
                cleanup_errors,
            })) => Err(format!(
                "바깥에서 파일이 바뀌어 저장하지 못함: {} · 정리 오류 {}개",
                observed.path().display(),
                cleanup_errors.len()
            )
            .into()),
            OperationResult::Saved(Err(hbs_project::SaveError::Failed {
                cause,
                original_path,
                cleanup_errors,
            })) => Err(format!(
                "저장 실패: {cause} · 원본 {} · 정리 오류 {}개",
                original_path.display(),
                cleanup_errors.len()
            )
            .into()),
            _ => Err("예상하지 못한 문서 요청 결과 · 다시 보내지 않았습니다".into()),
        },
        Err(error) => Err(preview::service_error(&error, Some(source)).into()),
    }
}

//! Structural forms are literal SlotCommands. Locations come from the cursor;
//! only the model decides membership, boundaries, separators and affected rows.
use super::*;
use hbs_project::{
    selection::SelectionTarget,
    slots::{
        DocumentPosition, NewRow, Newline, NumberChange, NumberTarget, Numbers, SlotError,
        SlotPosition,
    },
};

#[derive(Clone, Copy)]
pub(crate) enum StructureIntent {
    InsertBefore,
    InsertEnd,
    Delete,
    Duplicate,
    Renumber,
    Move,
    NewSlot,
    NewTestCase,
}

#[derive(Clone, Copy)]
pub(crate) enum StructurePosition {
    Before,
    After,
    End,
}

pub(super) struct StructureDraft {
    pub(super) document: Entity<OpenDocument>,
    stamp: RevisionStamp,
    generation: CatalogGeneration,
    command: SlotCommand,
    pub(super) label: SharedString,
    pub(super) position: Option<SharedString>,
    keep_tc: bool,
    keep_sequence: bool,
}

impl SlotPanel {
    pub(super) fn command_input_open(&self) -> bool {
        self.edit
            .draft
            .as_ref()
            .is_some_and(|draft| draft.target.is_command())
            || self
                .edit
                .structure
                .as_ref()
                .is_some_and(|draft| matches!(draft.command, SlotCommand::InsertRow { .. }))
    }

    pub(super) fn draft_context(
        &self,
    ) -> Option<(&Entity<OpenDocument>, &RevisionStamp, &CatalogGeneration)> {
        if let Some(draft) = &self.edit.draft {
            Some((&draft.document, &draft.stamp, &draft.generation))
        } else {
            self.edit
                .structure
                .as_ref()
                .map(|draft| (&draft.document, &draft.stamp, &draft.generation))
        }
    }

    pub(crate) fn structure_selected(
        &mut self,
        intent: StructureIntent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.has_draft() {
            self.edit_error("먼저 입력을 확정하거나 취소하세요", cx);
            return;
        }
        if !self.current(cx) {
            self.edit_error("현재 계획을 기다린 뒤 구조를 편집하세요", cx);
            return;
        }
        let cursor = self.cursor_row(cx);
        if cursor
            .as_ref()
            .is_some_and(|row| matches!(row.kind, SlotRowKind::Param | SlotRowKind::ParamEnd))
            && !matches!(
                intent,
                StructureIntent::NewSlot | StructureIntent::NewTestCase
            )
        {
            self.edit_error(
                "구조를 바꿀 데이터 행·슬롯·TC를 고르세요 · Params 쌍 편집은 기존 키를 사용하세요",
                cx,
            );
            return;
        }
        let target = cursor.as_ref().map(|row| row.target);
        let row_id = match target {
            Some(SelectionTarget::Row(id)) => Some(id),
            _ => None,
        };
        let slot = cursor.as_ref().and_then(|row| row.slot);
        let numbers = || Numbers {
            tc: String::new(),
            sequence: String::new(),
        };
        let command = match intent {
            StructureIntent::NewSlot => SlotCommand::NewSlot {
                numbers: numbers(),
                at: DocumentPosition::End,
                newline: None,
            },
            StructureIntent::NewTestCase => SlotCommand::NewTestCase {
                numbers: numbers(),
                at: DocumentPosition::End,
                newline: None,
            },
            StructureIntent::InsertBefore | StructureIntent::InsertEnd => {
                let (Some(row), Some(slot)) = (row_id, slot) else {
                    self.edit_error("넣을 슬롯의 데이터 행을 고르세요", cx);
                    return;
                };
                SlotCommand::InsertRow {
                    slot,
                    at: if matches!(intent, StructureIntent::InsertBefore) {
                        SlotPosition::Before(row)
                    } else {
                        SlotPosition::End
                    },
                    row: NewRow::default(),
                    newline: None,
                }
            }
            StructureIntent::Move => {
                let (Some(row), Some(slot)) = (row_id, slot) else {
                    self.edit_error("옮길 슬롯의 데이터 행을 고르세요", cx);
                    return;
                };
                SlotCommand::MoveRow {
                    slot,
                    row,
                    at: SlotPosition::End,
                    newline: None,
                }
            }
            StructureIntent::Delete => match target {
                Some(SelectionTarget::Row(row)) => SlotCommand::DeleteRow { row },
                Some(SelectionTarget::Slot(slot)) => SlotCommand::DeleteSlot {
                    slot: plan_slot(slot),
                },
                Some(SelectionTarget::TestCase(tc)) => SlotCommand::DeleteTestCase { tc },
                None => {
                    self.edit_error("지울 행·슬롯·TC를 고르세요", cx);
                    return;
                }
            },
            StructureIntent::Duplicate => match target {
                Some(SelectionTarget::Row(row)) => SlotCommand::DuplicateRow { row, newline: None },
                Some(SelectionTarget::Slot(slot)) => SlotCommand::DuplicateSlot {
                    slot: plan_slot(slot),
                    numbers: numbers(),
                    newline: None,
                },
                Some(SelectionTarget::TestCase(tc)) => SlotCommand::DuplicateTestCase {
                    tc,
                    new_tc: String::new(),
                    newline: None,
                },
                None => {
                    self.edit_error("복제할 행·슬롯·TC를 고르세요", cx);
                    return;
                }
            },
            StructureIntent::Renumber => {
                let target = match target {
                    Some(SelectionTarget::Row(row)) => NumberTarget::Row(row),
                    Some(SelectionTarget::Slot(slot)) => NumberTarget::Slot(plan_slot(slot)),
                    Some(SelectionTarget::TestCase(tc)) => NumberTarget::TestCase(tc),
                    None => {
                        self.edit_error("번호를 바꿀 행·슬롯·TC를 고르세요", cx);
                        return;
                    }
                };
                SlotCommand::Renumber {
                    target,
                    numbers: NumberChange::default(),
                }
            }
        };
        if matches!(
            command,
            SlotCommand::DeleteRow { .. }
                | SlotCommand::DeleteSlot { .. }
                | SlotCommand::DeleteTestCase { .. }
                | SlotCommand::DuplicateRow { .. }
        ) {
            self.request_preview(command, window, cx);
            return;
        }
        let Some(document) = self.document.as_ref().and_then(WeakEntity::upgrade) else {
            return;
        };
        for input in [
            self.edit.combo.read(cx).input(),
            self.edit.key.clone(),
            self.edit.value.clone(),
            self.edit.structure_description.clone(),
        ] {
            if let Err(error) = input.update(cx, |input, cx| input.set_value("", window, cx)) {
                self.edit_error(error.to_string(), cx);
                return;
            }
        }
        let source = &document.read(cx).snapshot().document;
        let position = structure_position_label(&command, source).map(Into::into);
        let label = match structure_target_label(&command, source) {
            Some(target) => format!("{} · 대상: {target}", structure_label(&command)),
            None => structure_label(&command).to_owned(),
        };
        self.edit.structure = Some(StructureDraft {
            stamp: document.read(cx).snapshot().stamp.clone(),
            generation: document
                .read(cx)
                .derived()
                .read(cx)
                .catalog_generation()
                .clone(),
            document,
            command,
            label: label.into(),
            position,
            keep_tc: true,
            keep_sequence: true,
        });
        self.edit.status = None;
        self.edit.discarded_input = false;
        self.edit.candidate_status = None;
        let focus = if self.command_input_open() {
            self.search_commands("".into(), cx);
            self.edit.combo.read(cx).focus_handle(cx)
        } else if matches!(intent, StructureIntent::Move | StructureIntent::Renumber) {
            self.edit.buttons[7].clone()
        } else {
            self.edit.key.read(cx).focus_handle(cx)
        };
        window.focus(&focus, cx);
        cx.notify();
    }

    pub(super) fn confirm_structure(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = &self.edit.structure else {
            return;
        };
        if self.workspace.read(cx).visible() != Some(&draft.document)
            || draft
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
        if [
            self.edit.combo.read(cx).input(),
            self.edit.key.clone(),
            self.edit.value.clone(),
            self.edit.structure_description.clone(),
        ]
        .iter()
        .any(|input| input.read(cx).composition().is_some())
        {
            return;
        }
        let mut command = draft.command.clone();
        let key = self.edit.key.read(cx).value().to_owned();
        let value = self.edit.value.read(cx).value().to_owned();
        match &mut command {
            SlotCommand::InsertRow { row, .. } => {
                *row = NewRow {
                    command: self.edit.combo.read(cx).input().read(cx).value().to_owned(),
                    params: key,
                    window_time: value,
                    description: self.edit.structure_description.read(cx).value().to_owned(),
                };
            }
            SlotCommand::Renumber { numbers, .. } => {
                *numbers = NumberChange {
                    tc: (!draft.keep_tc).then_some(key),
                    sequence: (!draft.keep_sequence).then_some(value),
                };
            }
            SlotCommand::DuplicateSlot { numbers, .. }
            | SlotCommand::NewSlot { numbers, .. }
            | SlotCommand::NewTestCase { numbers, .. } => {
                *numbers = Numbers {
                    tc: key,
                    sequence: value,
                }
            }
            SlotCommand::DuplicateTestCase { new_tc, .. } => *new_tc = key,
            _ => {}
        }
        self.clear_draft(window, cx);
        self.request_preview(command, window, cx);
    }

    pub(crate) fn structure_position(
        &mut self,
        position: StructurePosition,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cursor = self.cursor_row(cx);
        let row = cursor.as_ref().and_then(|row| match row.target {
            SelectionTarget::Row(id) => Some(id),
            _ => None,
        });
        let Some(draft) = &mut self.edit.structure else {
            return;
        };
        match &mut draft.command {
            SlotCommand::InsertRow { at, .. } | SlotCommand::MoveRow { at, .. } => {
                *at = match (position, row) {
                    (StructurePosition::Before, Some(row)) => SlotPosition::Before(row),
                    (StructurePosition::End, _) => SlotPosition::End,
                    (StructurePosition::After, _) => {
                        self.edit_error("슬롯 안 자리는 다른 행 앞 또는 슬롯 끝입니다", cx);
                        return;
                    }
                    _ => {
                        self.edit_error("앞에 둘 기준 데이터 행을 목록에서 고르세요", cx);
                        return;
                    }
                };
            }
            SlotCommand::NewSlot { at, .. } | SlotCommand::NewTestCase { at, .. } => {
                *at = match (position, row) {
                    (StructurePosition::Before, Some(row)) => DocumentPosition::Before(row),
                    (StructurePosition::After, Some(row)) => DocumentPosition::After(row),
                    (StructurePosition::End, _) => DocumentPosition::End,
                    _ => {
                        self.edit_error("앞·뒤의 기준 데이터 행을 목록에서 고르세요", cx);
                        return;
                    }
                };
            }
            _ => return,
        };
        draft.position =
            structure_position_label(&draft.command, &draft.document.read(cx).snapshot().document)
                .map(Into::into);
        window.focus(&self.edit.buttons[7], cx);
        cx.notify();
    }

    pub(crate) fn toggle_structure_number(
        &mut self,
        tc: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(draft) = &mut self.edit.structure else {
            return;
        };
        if !matches!(draft.command, SlotCommand::Renumber { .. }) {
            return;
        }
        let keep = if tc {
            &mut draft.keep_tc
        } else {
            &mut draft.keep_sequence
        };
        *keep = !*keep;
        let handle = if *keep {
            self.edit.buttons[7].clone()
        } else if tc {
            self.edit.key.read(cx).focus_handle(cx)
        } else {
            self.edit.value.read(cx).focus_handle(cx)
        };
        window.focus(&handle, cx);
        cx.notify();
    }

    pub(super) fn newline_choice_available(&self, cx: &App) -> bool {
        !self.has_draft()
            && self.edit.active.as_ref().is_some_and(|active| {
                active
                    .document
                    .read(cx)
                    .slot_preview()
                    .is_some_and(|state| {
                        state.id == active.id
                            && matches!(
                                state.status,
                                SlotPreviewStatus::Failed(SlotError::NewlineRequired)
                            )
                    })
            })
    }

    pub(crate) fn retry_structure_newline(
        &mut self,
        newline: Newline,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.newline_choice_available(cx) {
            return;
        }
        let Some(active) = &self.edit.active else {
            return;
        };
        if self.workspace.read(cx).visible() != Some(&active.document)
            || active
                .stamp
                .freshness(&active.document.read(cx).snapshot().stamp)
                != Freshness::Current
            || &active.generation
                != active
                    .document
                    .read(cx)
                    .derived()
                    .read(cx)
                    .catalog_generation()
        {
            self.edit_error(
                "문서나 결과가 바뀌어 줄바꿈을 다시 요청할 수 없음 · 편집을 다시 여세요",
                cx,
            );
            return;
        }
        let mut command = active.command.clone();
        match &mut command {
            SlotCommand::InsertRow {
                newline: choice, ..
            }
            | SlotCommand::DuplicateRow {
                newline: choice, ..
            }
            | SlotCommand::MoveRow {
                newline: choice, ..
            }
            | SlotCommand::DuplicateSlot {
                newline: choice, ..
            }
            | SlotCommand::DuplicateTestCase {
                newline: choice, ..
            }
            | SlotCommand::NewSlot {
                newline: choice, ..
            }
            | SlotCommand::NewTestCase {
                newline: choice, ..
            } => *choice = Some(newline),
            _ => return,
        }
        self.request_preview(command, window, cx);
    }

    pub(crate) fn structure_controls(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut bar = div().flex().flex_wrap().flex_shrink_0();
        for (index, label, intent) in [
            (0, "행 앞에 넣기 (Alt+I)", StructureIntent::InsertBefore),
            (1, "행 끝에 넣기 (Alt+Shift+I)", StructureIntent::InsertEnd),
            (2, "선택 삭제 (Alt+Delete)", StructureIntent::Delete),
            (3, "선택 복제 (Alt+D)", StructureIntent::Duplicate),
            (4, "번호 바꾸기 (Alt+R)", StructureIntent::Renumber),
            (5, "행 이동 (Alt+M)", StructureIntent::Move),
            (6, "새 슬롯 (Alt+N)", StructureIntent::NewSlot),
            (7, "새 TC (Alt+Shift+N)", StructureIntent::NewTestCase),
        ] {
            let owner = cx.weak_entity();
            bar = bar.child(
                Button::new(
                    ("slot-structure", index),
                    label,
                    &self.edit.structure_buttons[index],
                    self.appearance.clone(),
                )
                .disabled(self.has_draft() || self.state != SlotState::Current)
                .on_activate(move |window, cx| {
                    let _ =
                        owner.update(cx, |panel, cx| panel.structure_selected(intent, window, cx));
                }),
            );
        }
        bar.bg(self
            .appearance
            .read(cx)
            .snapshot()
            .theme
            .color(Token::ToolbarBackground))
            .into_any_element()
    }

    pub(super) fn structure_fields(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(draft) = &self.edit.structure else {
            return div().into_any_element();
        };
        let mut area = div().flex().flex_col().min_w_0();
        area = area.child(status_label(draft.label.clone(), self.appearance.clone()));
        if let Some(position) = &draft.position {
            area = area.child(status_label(position.clone(), self.appearance.clone()));
            area = area.child(status_label(
                "목록에서 기준 행을 고른 뒤 자리 단추 또는 Alt+B/A/E · Ctrl+Shift+Enter로 미리보기"
                    .into(),
                self.appearance.clone(),
            ));
            let mut positions = div().flex().flex_wrap();
            for (index, label, position) in [
                (8, "현재 행 앞 (Alt+B)", StructurePosition::Before),
                (9, "현재 행 뒤 (Alt+A)", StructurePosition::After),
                (10, "끝 (Alt+E)", StructurePosition::End),
            ] {
                let owner = cx.weak_entity();
                let slot_after = index == 9
                    && matches!(
                        draft.command,
                        SlotCommand::InsertRow { .. } | SlotCommand::MoveRow { .. }
                    );
                positions = positions.child(
                    Button::new(
                        ("slot-position", index),
                        label,
                        &self.edit.structure_buttons[index],
                        self.appearance.clone(),
                    )
                    .disabled(slot_after)
                    .on_activate(move |window, cx| {
                        let _ = owner.update(cx, |panel, cx| {
                            panel.structure_position(position, window, cx)
                        });
                    }),
                );
            }
            area = area.child(positions);
        }
        match &draft.command {
            SlotCommand::InsertRow { .. } => {
                area = area
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .child(self.structure_field("Command", self.edit.combo.clone()))
                            .child(self.structure_field("Params", self.edit.key.clone())),
                    )
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .child(self.structure_field("WindowTime", self.edit.value.clone()))
                            .child(self.structure_field(
                                "Description",
                                self.edit.structure_description.clone(),
                            )),
                    );
                if let Some(status) = &self.edit.candidate_status {
                    area = area.child(status_label(status.clone(), self.appearance.clone()));
                }
            }
            SlotCommand::Renumber { .. } => {
                let mut fields = div().flex().min_w_0();
                for (index, tc, keep, input) in [
                    (11, true, draft.keep_tc, self.edit.key.clone()),
                    (12, false, draft.keep_sequence, self.edit.value.clone()),
                ] {
                    let owner = cx.weak_entity();
                    let label = format!(
                        "{}: {} (Alt+{})",
                        if tc { "TC#" } else { "Sequence" },
                        if keep {
                            "그대로"
                        } else {
                            "새 글자 · 빈 값은 비움"
                        },
                        if tc { 1 } else { 2 }
                    );
                    let mut field = div().flex().flex_col().flex_1().min_w_0().child(
                        Button::new(
                            ("slot-number-mode", index),
                            label,
                            &self.edit.structure_buttons[index],
                            self.appearance.clone(),
                        )
                        .on_activate(move |window, cx| {
                            let _ = owner.update(cx, |panel, cx| {
                                panel.toggle_structure_number(tc, window, cx)
                            });
                        }),
                    );
                    if !keep {
                        field = field.child(input);
                    }
                    fields = fields.child(field);
                }
                area = area.child(fields);
            }
            SlotCommand::DuplicateSlot { .. }
            | SlotCommand::NewSlot { .. }
            | SlotCommand::NewTestCase { .. } => {
                area = area.child(
                    div()
                        .flex()
                        .min_w_0()
                        .child(self.structure_field("새 TC# 글자", self.edit.key.clone()))
                        .child(self.structure_field("새 Sequence 글자", self.edit.value.clone())),
                );
            }
            SlotCommand::DuplicateTestCase { .. } => {
                area =
                    area.child(self.structure_field(
                        "새 TC# 글자 · Sequence는 원문 유지",
                        self.edit.key.clone(),
                    ));
            }
            _ => {}
        }
        area.into_any_element()
    }

    fn structure_field(&self, label: &'static str, input: impl IntoElement) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(status_label(label.into(), self.appearance.clone()))
            .child(input)
            .into_any_element()
    }

    pub(super) fn newline_controls(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut bar = div().flex().flex_wrap();
        for (index, label, newline) in [
            (13, "LF로 다시 요청 (Alt+L)", Newline::Lf),
            (14, "CRLF로 다시 요청 (Alt+C)", Newline::CrLf),
        ] {
            let owner = cx.weak_entity();
            bar = bar.child(
                Button::new(
                    ("slot-newline", index),
                    label,
                    &self.edit.structure_buttons[index],
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    let _ = owner.update(cx, |panel, cx| {
                        panel.retry_structure_newline(newline, window, cx)
                    });
                }),
            );
        }
        bar.into_any_element()
    }
}

fn plan_slot(slot: hbs_doc::SlotKey) -> SlotKey {
    SlotKey {
        tc: slot.tc,
        sequence: slot.sequence,
    }
}

fn row_label(row: RowId, source: &Document) -> String {
    match source.row(row) {
        Some(row) => format!("물리 줄 {}", row.line),
        None => "행을 찾을 수 없음".to_owned(),
    }
}

fn structure_target_label(command: &SlotCommand, source: &Document) -> Option<String> {
    match command {
        SlotCommand::InsertRow { slot, .. }
        | SlotCommand::DuplicateSlot { slot, .. }
        | SlotCommand::Renumber {
            target: NumberTarget::Slot(slot),
            ..
        } => Some(format!("TC {} / Sequence {}", slot.tc, slot.sequence)),
        SlotCommand::MoveRow { row, slot, .. } => Some(format!(
            "{} · TC {} / Sequence {}",
            row_label(*row, source),
            slot.tc,
            slot.sequence,
        )),
        SlotCommand::Renumber {
            target: NumberTarget::Row(row),
            ..
        } => Some(row_label(*row, source)),
        SlotCommand::DuplicateTestCase { tc, .. }
        | SlotCommand::Renumber {
            target: NumberTarget::TestCase(tc),
            ..
        } => Some(format!("TC {tc}")),
        _ => None,
    }
}

fn structure_position_label(command: &SlotCommand, source: &Document) -> Option<String> {
    match command {
        SlotCommand::InsertRow { slot, at, .. } | SlotCommand::MoveRow { slot, at, .. } => {
            let destination = match at {
                SlotPosition::Before(row) => format!("{} 앞", row_label(*row, source)),
                SlotPosition::End => "원래 슬롯의 끝".to_owned(),
            };
            Some(format!(
                "자리: {destination} · 원래 슬롯 TC {} / Sequence {}",
                slot.tc, slot.sequence
            ))
        }
        SlotCommand::NewSlot { at, .. } | SlotCommand::NewTestCase { at, .. } => Some(match at {
            DocumentPosition::Before(row) => format!("자리: {} 앞", row_label(*row, source)),
            DocumentPosition::After(row) => format!("자리: {} 뒤", row_label(*row, source)),
            DocumentPosition::End => "자리: 문서 끝".to_owned(),
        }),
        _ => None,
    }
}

fn structure_label(command: &SlotCommand) -> &'static str {
    match command {
        SlotCommand::InsertRow { .. } => "행 넣기 · 네 칸의 글자를 그대로 사용",
        SlotCommand::MoveRow { .. } => "행 이동 · 번호는 그대로 · 같은 슬롯의 다른 행 앞 또는 끝",
        SlotCommand::Renumber {
            target: NumberTarget::Row(_),
            ..
        } => "행 번호 바꾸기 · 그대로/새 글자를 각각 선택 · 번호 충돌 검사 없음",
        SlotCommand::Renumber {
            target: NumberTarget::Slot(_),
            ..
        } => "슬롯 번호 바꾸기 · 떨어진 행 포함 · 번호 충돌 검사 없음",
        SlotCommand::Renumber {
            target: NumberTarget::TestCase(_),
            ..
        } => "TC 번호 바꾸기 · 떨어진 행 포함 · 번호 충돌 검사 없음",
        SlotCommand::DuplicateSlot { .. } => "슬롯 복제 · 새 번호 글자 · 번호 충돌 검사 없음",
        SlotCommand::DuplicateTestCase { .. } => "TC 복제 · 새 TC 글자 · 번호 충돌 검사 없음",
        SlotCommand::NewSlot { .. } => {
            "새 슬롯 · 번호만 지정 · Command 등 네 칸이 빈 행 하나 · 번호 충돌 검사 없음"
        }
        SlotCommand::NewTestCase { .. } => {
            "새 TC · 번호만 지정 · Command 등 네 칸이 빈 행 하나 · 번호 충돌 검사 없음"
        }
        _ => "구조 편집",
    }
}

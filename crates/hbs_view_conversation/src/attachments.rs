use super::*;
use hbs_project::{
    revision::RevisionStamp,
    selection::{Presence, SelectionSnapshot, SelectionTarget},
    service::OpenDocument,
};

pub(crate) struct Chip {
    pub id: AttachmentId,
    pub text: SharedString,
    pub focus: FocusHandle,
}

/// Check the published selection, never infer a row's TC or slot.
pub(crate) fn selected_item(
    selection: &SelectionSnapshot,
    stamp: &RevisionStamp,
) -> Result<ScopeItem, String> {
    if &selection.stamp != stamp {
        return Err("선택과 문서의 revision이 다릅니다. 다시 선택하세요".into());
    }
    match selection.presence {
        Presence::Checking => return Err("선택 범위를 확인 중입니다".into()),
        Presence::Missing => return Err("선택 범위가 문서에 없습니다".into()),
        Presence::Present => {}
    }
    match selection.target {
        SelectionTarget::TestCase(tc) => Ok(ScopeItem::TestCase(tc)),
        SelectionTarget::Slot(slot) => Ok(ScopeItem::Slot(slot)),
        SelectionTarget::Row(_) => {
            Err("행 선택은 붙일 수 없습니다. TC 또는 슬롯을 선택하세요".into())
        }
    }
}
impl ConversationPanel {
    pub(super) fn refresh_labels(&mut self, cx: &App) {
        let service = self.service.read(cx);
        let snapshot = service.snapshot();
        let mut retained = BTreeSet::new();
        let project = self.workspace.read(cx).project().map(|p| p.read(cx));
        let infos = snapshot
            .display
            .turns
            .values()
            .chain(std::iter::once(&snapshot.display.outside_turn))
            .flat_map(|transcript| transcript.items.iter())
            .filter_map(|item| match &item.content {
                TranscriptContent::User { attachments, .. } => Some(attachments),
                _ => None,
            })
            .flat_map(|attachments| attachments.iter())
            .chain(self.attachments.iter().map(|a| a.info()))
            .chain(
                service
                    .queued()
                    .into_iter()
                    .flat_map(|draft| draft.attachments.iter().map(|a| a.info())),
            );
        for info in infos {
            retained.insert(info.id);
            self.pending_names.remove(&info.id);
            if let std::collections::btree_map::Entry::Vacant(entry) =
                self.view.names.entry(info.id)
                && let Some(document) = project.and_then(|project| {
                    project.documents().iter().find(|d| {
                        d.read(cx).snapshot().stamp.document_id() == info.stamp.document_id()
                    })
                })
            {
                let path = document.read(cx).snapshot().disk.path();
                entry.insert(
                    format!(
                        "{} · 경로: {}",
                        path.file_name().map_or_else(
                            || "파일 이름 제공 안 됨".into(),
                            |name| name.to_string_lossy()
                        ),
                        path.display()
                    )
                    .into(),
                );
            }
        }
        if matches!(
            snapshot.stage,
            Stage::Closed | Stage::Ended | Stage::OpenFailed(_)
        ) {
            self.pending_names.clear();
        }
        self.view
            .names
            .retain(|id, _| retained.contains(id) || self.pending_names.contains(id));
        self.view.expanded.retain(|(turn, id)| {
            let transcript = match turn {
                Some(turn) => snapshot.display.turns.get(turn),
                None => Some(&snapshot.display.outside_turn),
            };
            transcript.is_some_and(|t| {
                t.items.iter().any(|item| {
                    item.id == *id && matches!(item.content, TranscriptContent::Tool(_))
                })
            })
        });
    }
    pub(crate) fn attach(&mut self, cx: &mut Context<Self>) {
        let result = self
            .workspace
            .read(cx)
            .visible()
            .cloned()
            .ok_or_else(|| Rejection::DocumentClosed.to_string())
            .and_then(|document| {
                self.capture_document(document, PromptScope::WholeDocument, None, cx)
            });
        self.attachment_result(result, cx);
    }
    fn selected(&self, cx: &App) -> Result<(Entity<OpenDocument>, ScopeItem), String> {
        let project = self
            .workspace
            .read(cx)
            .project()
            .ok_or_else(|| Rejection::ProjectNotOpen.to_string())?
            .read(cx);
        let selection = project
            .selection()
            .read(cx)
            .selection()
            .ok_or("선택한 범위가 없습니다")?;
        let document = project.documents().iter().find(|document| {
            document.read(cx).snapshot().stamp.document_id() == selection.stamp.document_id()
        });
        let Some(document) = document else {
            if project.authoring_documents().iter().any(|document| {
                document.read(cx).snapshot().stamp.document_id() == selection.stamp.document_id()
            }) {
                return Err(Rejection::FormatUndecided.to_string());
            }
            return Err("선택한 문서가 현재 프로젝트의 열린 CSV가 아닙니다".into());
        };
        let snapshot = document.read(cx).snapshot();
        if snapshot.stamp.source_revision().is_some() {
            return Err(Rejection::FormatUndecided.to_string());
        }
        Ok((document.clone(), selected_item(selection, &snapshot.stamp)?))
    }
    pub(crate) fn attach_selection(&mut self, cx: &mut Context<Self>) {
        let result = self.selected(cx).and_then(|(document, item)| {
            let index = self.attachments.iter().position(|a| {
                a.info().stamp.document_id() == document.read(cx).snapshot().stamp.document_id()
            });
            let mut items = if let Some(index) = index {
                match &self.attachments[index].info().scope {
                    PromptScope::WholeDocument => {
                        return Err(
                            "이미 문서 전체를 붙였습니다. 범위로 바꾸려면 그 첨부를 떼세요".into(),
                        );
                    }
                    PromptScope::Selected(items) => items.clone(),
                }
            } else {
                vec![]
            };
            if items.contains(&item) {
                return Err(format!(
                    "이미 붙인 범위입니다: {}",
                    scope_item_description(&item)
                ));
            }
            for existing in &items {
                let overlap = match (existing, &item) {
                    (ScopeItem::TestCase(tc), ScopeItem::Slot(slot))
                    | (ScopeItem::Slot(slot), ScopeItem::TestCase(tc)) => *tc == slot.tc,
                    _ => false,
                };
                if overlap {
                    return Err(format!(
                        "범위가 겹칩니다: {} · {}. 기존 항목을 먼저 빼세요",
                        scope_item_description(existing),
                        scope_item_description(&item)
                    ));
                }
            }
            items.push(item);
            self.capture_document(document, PromptScope::Selected(items), index, cx)
        });
        self.attachment_result(result, cx);
    }
    pub(crate) fn remove_selection(&mut self, cx: &mut Context<Self>) {
        let result = self.selected(cx).and_then(|(document, item)| {
            let index = self
                .attachments
                .iter()
                .position(|a| {
                    a.info().stamp.document_id() == document.read(cx).snapshot().stamp.document_id()
                })
                .ok_or("선택한 문서의 첨부가 없습니다")?;
            let PromptScope::Selected(items) = &self.attachments[index].info().scope else {
                return Err("문서 전체 첨부입니다. 칩의 떼기를 사용하세요".into());
            };
            if !items.contains(&item) {
                return Err("선택한 범위가 이 첨부에 없습니다".into());
            }
            let remaining: Vec<_> = items
                .iter()
                .copied()
                .filter(|value| *value != item)
                .collect();
            if remaining.is_empty() {
                self.attachments.remove(index);
                Ok(())
            } else {
                self.capture_document(document, PromptScope::Selected(remaining), Some(index), cx)
            }
        });
        self.attachment_result(result, cx);
    }
    fn capture_document(
        &mut self,
        document: Entity<OpenDocument>,
        scope: PromptScope,
        replace: Option<usize>,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        if replace.is_none() {
            if self.attachments.iter().any(|a| {
                a.info().stamp.document_id() == document.read(cx).snapshot().stamp.document_id()
            }) {
                return Err(Rejection::DuplicateDocument.to_string());
            }
            if self.attachments.len() == ATTACHMENT_LIMIT {
                return Err(Rejection::AttachmentLimit.to_string());
            }
        }
        let path = document.read(cx).snapshot().disk.path().to_owned();
        let attachment = self
            .service
            .update(cx, |service, cx| {
                service.capture(&OpenedSource::Csv(document), scope, cx)
            })
            .map_err(|e| e.to_string())?;
        self.view.names.insert(
            attachment.info().id,
            format!(
                "{} · 경로: {}",
                path.file_name().map_or_else(
                    || "파일 이름 제공 안 됨".into(),
                    |name| name.to_string_lossy()
                ),
                path.display()
            )
            .into(),
        );
        match replace {
            Some(index) => self.attachments[index] = attachment,
            None => self.attachments.push(attachment),
        }
        Ok(())
    }
    fn attachment_result(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
        self.notice = result.err().unwrap_or_default().into();
        self.refresh_chips(cx);
        cx.notify();
    }
    pub(crate) fn remove_chip(
        &mut self,
        id: AttachmentId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(chip) = self.chips.iter().find(|c| c.id == id) {
            restore_hidden_focus(&chip.focus, &self.buttons[5], window, cx);
        }
        self.attachments.retain(|a| a.info().id != id);
        self.refresh_chips(cx);
        cx.notify();
    }
    pub(super) fn refresh_chips(&mut self, cx: &mut Context<Self>) {
        self.refresh_labels(cx);
        let old = std::mem::take(&mut self.chips);
        self.chips = self
            .attachments
            .iter()
            .map(|attachment| {
                let info = attachment.info();
                let name = self
                    .view
                    .names
                    .get(&info.id)
                    .map_or("사용자 문서 경로 제공 안 됨", |s| s.as_ref());
                Chip {
                    id: info.id,
                    text: format!("{} · {name}", presentation::attachment(info)).into(),
                    focus: old
                        .iter()
                        .find(|c| c.id == info.id)
                        .map_or_else(|| focus_handle(17, cx), |c| c.focus.clone()),
                }
            })
            .collect();
    }
}

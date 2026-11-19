use crate::lines::{self, LineIndex, Placement};
use gpui::{
    App, AppContext, Context, Entity, EntityId, FocusHandle, Focusable, SharedString, Subscription,
    Task, Window,
};
use hbs_doc::{Edit, LineEnding, RowId, Span};
use hbs_project::{
    Detection, DiskState, SaveError,
    revision::Freshness,
    selection::{Presence, SelectionModel, SelectionTarget},
    service::{
        DocumentCommand, DocumentEvent, DocumentSnapshot, OpenDocument, OperationReceipt,
        OperationResult, ServiceError,
    },
    workspace::Workspace,
};
use hbs_ui::{
    InputTextStyle, TextInput, TextInputEvent, UiAppearance, focus_handle,
    icons::Icon,
    list::{ListSelection, VirtualList},
    restore_hidden_focus,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};

#[derive(Clone)]
pub(crate) struct Notice {
    pub icon: Icon,
    pub text: SharedString,
}
impl Notice {
    pub fn new(icon: Icon, text: impl Into<SharedString>) -> Self {
        Self {
            icon,
            text: text.into(),
        }
    }
}
pub(crate) enum DraftKind {
    Replace {
        span: Span,
        original: String,
    },
    Insert {
        placement: Placement,
        ending: Option<LineEnding>,
    },
}
pub(crate) struct Draft {
    // A late completion must not close a newer draft after switching away/back.
    token: Arc<()>,
    pub snapshot: DocumentSnapshot,
    pub index: usize,
    pub kind: DraftKind,
    pub hidden: bool,
    pub pending: bool,
}
#[derive(Clone, Debug)]
pub struct DrawnLine {
    pub number: usize,
    pub text: String,
    pub kind: Option<&'static str>,
    pub diagnostics: usize,
    pub limited: bool,
    pub highlighted: bool,
}

pub struct SourceView {
    pub(crate) workspace: Entity<Workspace>,
    pub(crate) appearance: Entity<UiAppearance>,
    pub(crate) document: Option<Entity<OpenDocument>>,
    pub(crate) snapshot: Option<DocumentSnapshot>,
    pub(crate) prepared: Option<Arc<LineIndex>>,
    preparation: Option<Task<()>>,
    observations: Vec<Subscription>,
    pub(crate) selection: Option<Entity<SelectionModel>>,
    pub(crate) highlighted: Option<RowId>,
    mirrored_selection: Option<usize>,
    pub(crate) list: Entity<VirtualList>,
    pub(crate) diagnostics: Entity<VirtualList>,
    pub(crate) input: Entity<TextInput>,
    pub(crate) draft: Option<Draft>,
    pending_edits: Vec<Entity<OpenDocument>>,
    pub(crate) notice: Option<Notice>,
    pub(crate) reload_confirmation: bool,
    pub(crate) filename: SharedString,
    pub(crate) disk_notice: Option<Notice>,
    pub(crate) disk_changed: bool,
    pub(crate) last_saves: HashMap<EntityId, Notice>,
    // ST-3: fixed controls, not one focus handle per document line.
    pub(crate) buttons: [FocusHandle; 15],
    pub(crate) painted: Rc<RefCell<Vec<DrawnLine>>>,
}
impl SourceView {
    /// Documents with hidden/visible drafts (including IME composition) or
    /// submitted confirmations whose results have not arrived. Each entity is
    /// returned once, including after switching the visible document. This query
    /// never confirms input or changes the document.
    pub fn uncommitted_documents(&self) -> Vec<Entity<OpenDocument>> {
        let mut documents = Vec::new();
        for document in self
            .pending_edits
            .iter()
            .chain(self.document.iter().filter(|_| self.draft.is_some()))
        {
            if !documents.contains(document) {
                documents.push(document.clone());
            }
        }
        documents
    }

    /// Last frame's submitted physical lines; bounded by the visible list range.
    pub fn painted_lines(&self) -> Vec<DrawnLine> {
        self.painted.borrow().clone()
    }
    pub fn new(
        workspace: Entity<Workspace>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let owner = cx.weak_entity();
        let row_owner = owner.clone();
        let list = cx.new(|cx| {
            VirtualList::new(
                0,
                "빈 문서 · 위/아래에 넣기로 첫 줄 만들기",
                appearance.clone(),
                20,
                move |index, style, window, cx| {
                    super::render::line_element(&row_owner, index, style, window, cx)
                },
                cx,
            )
        });
        list.update(cx, |list, cx| list.set_scrollbar(true, cx));
        let diagnostic_owner = owner.clone();
        let diagnostics = cx.new(|cx| {
            VirtualList::new(
                0,
                "선택한 줄의 진단 없음",
                appearance.clone(),
                22,
                move |index, style, _, cx| {
                    super::render::diagnostic_element(&diagnostic_owner, index, style, cx)
                },
                cx,
            )
        });
        let input = cx
            .new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Content, 21, window, cx));
        cx.observe_in(&workspace, window, |this, _, window, cx| {
            this.sync_workspace(window, cx)
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&list, window, |this, _, event: &ListSelection, _, cx| {
            this.select_line(event.index, cx)
        })
        .detach();
        cx.subscribe_in(
            &input,
            window,
            |this, _, event: &TextInputEvent, window, cx| match event {
                TextInputEvent::Confirmed(value) => this.confirm(value.to_string(), window, cx),
                TextInputEvent::Cancelled => this.cancel(window, cx),
                TextInputEvent::Rejected(error) => this.set_error(error.to_string(), cx),
                TextInputEvent::RenderFailed(error) => this.set_error(error.clone(), cx),
                TextInputEvent::Changed(_) => {}
            },
        )
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.submit(DocumentCommand::DetectChange, window, cx);
            }
        })
        .detach();
        let mut this = Self {
            workspace,
            appearance,
            document: None,
            snapshot: None,
            prepared: None,
            preparation: None,
            observations: Vec::new(),
            selection: None,
            highlighted: None,
            mirrored_selection: None,
            list,
            diagnostics,
            input,
            draft: None,
            pending_edits: Vec::new(),
            notice: None,
            reload_confirmation: false,
            filename: "열린 문서 없음".into(),
            disk_notice: None,
            disk_changed: false,
            last_saves: HashMap::new(),
            buttons: std::array::from_fn(|i| focus_handle(i as isize, cx)),
            painted: Rc::new(RefCell::new(Vec::new())),
        };
        this.sync_workspace(window, cx);
        this
    }

    pub(crate) fn set_error(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.notice = Some(Notice::new(Icon::Error, text));
        cx.notify();
    }
    fn sync_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.workspace.read(cx).visible().cloned();
        if visible == self.document {
            cx.notify();
            return;
        }
        if self.draft.is_some() {
            // The already submitted operation still belongs to the old document.
            if let Some(draft) = &mut self.draft {
                draft.pending = false;
            }
            self.cancel(window, cx);
            self.notice = Some(Notice::new(
                Icon::Warning,
                "보이는 문서가 바뀌어 확정 전 입력을 버렸습니다",
            ));
        }
        self.observations.clear();
        self.preparation = None;
        self.retire_prepared(cx);
        self.document = visible.clone();
        self.snapshot = None;
        self.highlighted = None;
        self.mirrored_selection = None;
        self.selection = self
            .workspace
            .read(cx)
            .project()
            .map(|project| project.read(cx).selection().clone());
        self.disk_notice = None;
        self.disk_changed = false;
        self.dismiss_reload(window, cx);
        self.list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(0, cx);
        });
        self.diagnostics
            .update(cx, |list, cx| list.set_count(0, cx));
        self.filename = "열린 문서 없음".into();
        if let Some(document) = visible {
            self.observations
                .push(cx.observe_in(&document, window, |this, _, window, cx| {
                    this.sync_document(window, cx)
                }));
            self.observations.push(cx.subscribe(
                &document,
                |this, document, event: &DocumentEvent, cx| {
                    this.observe_result(document.entity_id(), &event.0, cx);
                },
            ));
            if let Some(selection) = self.selection.clone() {
                self.observations.push(
                    cx.observe_in(&selection, window, |this, _, _, cx| this.sync_selection(cx)),
                );
            }
            self.sync_document(window, cx);
            if let Some(receipt) = document.read(cx).disk_observation().cloned() {
                self.observe_result(document.entity_id(), &receipt, cx);
            }
            self.submit(DocumentCommand::DetectChange, window, cx);
        }
        cx.notify();
    }
    fn retire_prepared(&mut self, cx: &App) {
        if let Some(retired) = self.prepared.take() {
            cx.background_executor()
                .spawn(async move {
                    drop(retired);
                })
                .detach();
        }
    }
    fn sync_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = &self.document else {
            return;
        };
        let snapshot = document.read(cx).snapshot().clone();
        let changed = self
            .snapshot
            .as_ref()
            .is_none_or(|old| old.stamp != snapshot.stamp);
        self.filename = snapshot
            .disk
            .path()
            .file_name()
            .map_or_else(
                || snapshot.disk.path().display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            )
            .into();
        if changed {
            self.preparation = None;
            self.retire_prepared(cx);
            self.highlighted = None;
            let stamp = snapshot.stamp.clone();
            let source = snapshot.document.clone();
            let calculation = cx
                .background_executor()
                .spawn(async move { Arc::new(LineIndex::prepare(stamp, &source)) });
            self.preparation = Some(cx.spawn(async move |entity, cx| {
                let prepared = calculation.await;
                let _ =
                    entity.update(cx, |this, cx| {
                        if this.snapshot.as_ref().is_some_and(|s| {
                            prepared.stamp.freshness(&s.stamp) == Freshness::Current
                        }) {
                            this.prepared = Some(prepared);
                            this.refresh_diagnostics(cx);
                            this.sync_selection(cx);
                            this.list
                                .update(cx, |list, cx| list.set_count(list.count(), cx));
                            cx.notify();
                        }
                    });
            }));
            // Physical lines (including comments/headers) have no stable IDs.
            // Do not guess whether an external revision moved or deleted the line.
            if self
                .draft
                .as_ref()
                .is_some_and(|draft| !draft.pending && draft.snapshot.stamp != snapshot.stamp)
            {
                self.hide_draft(
                    "문서가 바뀌었습니다. 이전 위치의 입력을 보관했습니다",
                    window,
                    cx,
                );
            }
            self.list.update(cx, |list, cx| {
                list.set_count(snapshot.document.lines().len(), cx)
            });
            self.diagnostics
                .update(cx, |list, cx| list.set_count(0, cx));
        }
        let retired = self.snapshot.replace(snapshot);
        cx.background_executor()
            .spawn(async move {
                drop(retired);
            })
            .detach();
        cx.notify();
    }
    pub(crate) fn current_index(&self) -> Option<&LineIndex> {
        self.prepared.as_deref().filter(|prepared| {
            self.snapshot
                .as_ref()
                .is_some_and(|s| prepared.stamp.freshness(&s.stamp) == Freshness::Current)
        })
    }
    fn select_line(&mut self, index: usize, cx: &mut Context<Self>) {
        self.refresh_diagnostics(cx);
        if self.mirrored_selection.take() == Some(index) {
            return;
        }
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        let Some(selection) = self.selection.clone() else {
            return;
        };
        // LineKind is already indexed in Document; no traversal while preparation runs.
        let row = snapshot
            .document
            .lines()
            .get(index)
            .and_then(|line| match line.kind {
                hbs_doc::LineKind::Data(row) | hbs_doc::LineKind::Unresolved { row, .. } => {
                    Some(row)
                }
                _ => None,
            });
        selection.update(cx, |selection, cx| match row {
            Some(row) => selection.select(
                snapshot.stamp.clone(),
                snapshot.document.clone(),
                SelectionTarget::Row(row),
                cx,
            ),
            None => selection.clear(cx),
        });
        cx.notify();
    }
    fn sync_selection(&mut self, cx: &mut Context<Self>) {
        self.highlighted = None;
        let missing = self
            .snapshot
            .as_ref()
            .zip(self.selection.as_ref())
            .is_some_and(|(snapshot, selection)| {
                selection.read(cx).selection().is_some_and(|selected| {
                    selected.stamp.freshness(&snapshot.stamp) == Freshness::Current
                        && selected.presence == Presence::Missing
                })
            });
        if missing {
            self.mirrored_selection = None;
            self.list.update(cx, |list, cx| list.clear_selection(cx));
        }
        if let (Some(snapshot), Some(selection)) = (&self.snapshot, &self.selection)
            && let Some(selected) = selection.read(cx).selection()
            && selected.presence == Presence::Present
            && selected.stamp.freshness(&snapshot.stamp) == Freshness::Current
            && let SelectionTarget::Row(row) = selected.target
            && let Some(found) = snapshot.document.row(row)
        {
            self.highlighted = Some(row);
            let index = found.line - 1;
            if self.list.read(cx).selected() != Some(index) {
                self.mirrored_selection = Some(index);
                if let Err(error) = self.list.update(cx, |list, cx| list.select(index, cx)) {
                    self.set_error(error.to_string(), cx);
                }
            }
        }
        self.list
            .update(cx, |list, cx| list.set_count(list.count(), cx));
        self.refresh_diagnostics(cx);
        cx.notify();
    }
    fn refresh_diagnostics(&mut self, cx: &mut Context<Self>) {
        let count = self
            .list
            .read(cx)
            .selected()
            .and_then(|i| self.current_index()?.lines.get(i))
            .map_or(0, |info| info.diagnostics.len());
        self.diagnostics.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(count, cx);
        });
    }

    pub(crate) fn begin(
        &mut self,
        placement: Option<Placement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.draft.is_some() {
            self.set_error("먼저 입력을 확정하거나 취소하세요", cx);
            return;
        }
        let Some(snapshot) = self.snapshot.clone() else {
            return;
        };
        let index = match self.list.read(cx).selected() {
            Some(index) => index,
            None if placement.is_some() && snapshot.document.lines().is_empty() => 0,
            None => {
                self.set_error("먼저 줄을 고르세요", cx);
                return;
            }
        };
        let line = snapshot.document.lines().get(index);
        let (kind, value) = match placement {
            Some(placement) => (
                DraftKind::Insert {
                    placement,
                    ending: lines::insertion_ending(&snapshot.document, index),
                },
                String::new(),
            ),
            None => {
                let Some(line) = line else {
                    return;
                };
                let Some(original) = snapshot.document.text(line.content) else {
                    self.set_error("줄 내용 범위가 유효하지 않습니다", cx);
                    return;
                };
                (
                    DraftKind::Replace {
                        span: line.content,
                        original: original.to_owned(),
                    },
                    original.to_owned(),
                )
            }
        };
        if let Err(error) = self
            .input
            .update(cx, |input, cx| input.set_value(&value, window, cx))
        {
            self.set_error(error.to_string(), cx);
            return;
        }
        self.draft = Some(Draft {
            token: Arc::new(()),
            snapshot,
            index,
            kind,
            hidden: false,
            pending: false,
        });
        self.dismiss_reload(window, cx);
        self.notice = None;
        window.focus(&self.input.read(cx).focus_handle(cx), cx);
        cx.notify();
    }
    pub(crate) fn choose_ending(
        &mut self,
        ending: LineEnding,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(Draft {
            kind: DraftKind::Insert { ending: choice, .. },
            pending: false,
            ..
        }) = &mut self.draft
        {
            *choice = Some(ending);
        }
        window.focus(&self.input.read(cx).focus_handle(cx), cx);
        cx.notify();
    }
    pub(crate) fn confirm(&mut self, value: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = &self.draft else {
            return;
        };
        if draft.pending {
            return;
        }
        if value.contains(['\r', '\n']) {
            self.set_error("줄바꿈은 넣을 수 없음", cx);
            return;
        }
        let edit = match &draft.kind {
            DraftKind::Replace { span, original } => {
                if original == &value {
                    self.cancel(window, cx);
                    return;
                }
                Edit::Replace {
                    span: *span,
                    text: value,
                }
            }
            DraftKind::Insert { placement, ending } => {
                let Some(ending) = ending else {
                    self.set_error("새 줄의 LF 또는 CRLF를 고르세요", cx);
                    return;
                };
                match lines::insert(
                    &draft.snapshot.document,
                    draft.index,
                    *placement,
                    *ending,
                    &value,
                ) {
                    Ok(edit) => edit,
                    Err(error) => {
                        self.set_error(error, cx);
                        return;
                    }
                }
            }
        };
        let base = draft.snapshot.stamp.clone();
        let token = draft.token.clone();
        let Some(document) = self.document.clone() else {
            return;
        };
        let operation = document.read(cx).submit(DocumentCommand::Edit {
            base: Some(base),
            edits: vec![edit],
        });
        if let Some(draft) = &mut self.draft {
            draft.pending = true;
        }
        self.input
            .update(cx, |input, cx| input.set_disabled(true, window, cx));
        self.pending_edits.push(document.clone());
        cx.spawn_in(window, async move |entity, cx| {
            let result = operation.await;
            let _ = entity.update_in(cx, |this, window, cx| {
                if let Some(index) = this
                    .pending_edits
                    .iter()
                    .position(|pending| pending == &document)
                {
                    this.pending_edits.remove(index);
                }
                cx.notify();
                if this.document.as_ref() != Some(&document)
                    || !this
                        .draft
                        .as_ref()
                        .is_some_and(|draft| Arc::ptr_eq(&draft.token, &token))
                {
                    return;
                }
                this.input
                    .update(cx, |input, cx| input.set_disabled(false, window, cx));
                if let Some(draft) = &mut this.draft {
                    draft.pending = false;
                }
                match result {
                    Ok(receipt) if matches!(receipt.result, OperationResult::Edited(Ok(_))) => {
                        this.cancel(window, cx)
                    }
                    Ok(receipt) => {
                        let reason = match &receipt.result {
                            OperationResult::Edited(Err(ServiceError::Stale { .. }))
                            | OperationResult::Rejected(ServiceError::Stale { .. }) => {
                                "편집을 시작한 뒤 문서가 바뀌었습니다 (Stale)".to_owned()
                            }
                            OperationResult::Edited(Err(error))
                            | OperationResult::Rejected(error) => error.to_string(),
                            other => format!("예상하지 못한 편집 응답: {other:?}"),
                        };
                        this.set_error(format!("편집 거절: {reason} · 입력을 보관했습니다"), cx);
                    }
                    Err(error) => {
                        this.set_error(format!("편집 실패: {error} · 입력을 보관했습니다"), cx)
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }
    pub(crate) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.draft.as_ref().is_some_and(|draft| draft.pending) {
            return;
        }
        restore_hidden_focus(
            &self.input.read(cx).focus_handle(cx),
            &self.list.read(cx).focus_handle(cx),
            window,
            cx,
        );
        for handle in &self.buttons[10..14] {
            restore_hidden_focus(handle, &self.list.read(cx).focus_handle(cx), window, cx);
        }
        if let Some(retired) = self.draft.take() {
            cx.background_executor()
                .spawn(async move {
                    drop(retired);
                })
                .detach();
        }
        self.input
            .update(cx, |input, cx| input.set_disabled(false, window, cx));
        self.notice = None;
        cx.notify();
    }
    pub(crate) fn hide_draft(
        &mut self,
        reason: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(draft) = &mut self.draft {
            if draft.hidden {
                return;
            }
            draft.hidden = true;
        } else {
            return;
        }
        restore_hidden_focus(
            &self.input.read(cx).focus_handle(cx),
            &self.list.read(cx).focus_handle(cx),
            window,
            cx,
        );
        for handle in &self.buttons[10..14] {
            restore_hidden_focus(handle, &self.list.read(cx).focus_handle(cx), window, cx);
        }
        self.notice = Some(Notice::new(Icon::Warning, reason));
        cx.notify();
    }
    pub(crate) fn resume(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(draft) = &mut self.draft {
            draft.hidden = false;
            if self
                .snapshot
                .as_ref()
                .is_some_and(|s| s.stamp == draft.snapshot.stamp)
                && !draft.snapshot.document.lines().is_empty()
            {
                let index = draft.index;
                if let Err(error) = self.list.update(cx, |list, cx| list.select(index, cx)) {
                    self.set_error(error.to_string(), cx);
                }
            }
            window.focus(&self.input.read(cx).focus_handle(cx), cx);
        }
        cx.notify();
    }
    pub(crate) fn row_operation(
        &mut self,
        direction: Option<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.draft.is_some() {
            self.set_error("먼저 입력을 확정하거나 취소하세요", cx);
            return;
        }
        let Some(index) = self.list.read(cx).selected() else {
            self.set_error("먼저 줄을 고르세요", cx);
            return;
        };
        let (Some(snapshot), Some(prepared)) = (&self.snapshot, self.current_index()) else {
            self.set_error("줄 정보 준비 중입니다", cx);
            return;
        };
        let edits = match direction {
            Some(up) => lines::move_line(&snapshot.document, prepared, index, up),
            None => prepared
                .lines
                .get(index)
                .ok_or("선택한 줄이 없습니다")
                .and_then(|info| lines::delete(&snapshot.document, info, index)),
        };
        match edits {
            Ok(edits) => self.submit(
                DocumentCommand::Edit {
                    base: Some(snapshot.stamp.clone()),
                    edits,
                },
                window,
                cx,
            ),
            Err(error) => self.set_error(error, cx),
        }
    }
    pub(crate) fn history(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.draft.is_some() {
            self.set_error("먼저 입력을 확정하거나 취소하세요", cx);
            return;
        }
        self.submit(
            if redo {
                DocumentCommand::Redo
            } else {
                DocumentCommand::Undo
            },
            window,
            cx,
        );
    }
    pub(crate) fn reload(&mut self, confirmed: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.draft.is_some() {
            self.set_error("먼저 입력을 확정하거나 취소하세요", cx);
            return;
        }
        if !confirmed && self.snapshot.as_ref().is_some_and(|s| s.dirty) {
            self.reload_confirmation = true;
            window.focus(&self.buttons[10], cx);
            cx.notify();
            return;
        }
        self.dismiss_reload(window, cx);
        self.submit(DocumentCommand::Reload, window, cx);
    }
    pub(crate) fn dismiss_reload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.reload_confirmation {
            self.reload_confirmation = false;
            for handle in &self.buttons[10..12] {
                restore_hidden_focus(handle, &self.list.read(cx).focus_handle(cx), window, cx);
            }
            cx.notify();
        }
    }
    pub(crate) fn submit(
        &mut self,
        command: DocumentCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.draft.is_some() && !matches!(command, DocumentCommand::DetectChange) {
            return;
        }
        let Some(document) = self.document.clone() else {
            return;
        };
        if !matches!(command, DocumentCommand::DetectChange) {
            self.notice = None;
            cx.notify();
        }
        let operation = document.read(cx).submit(command);
        cx.spawn_in(window, async move |entity, cx| {
            let result = operation.await;
            let _ = entity.update_in(cx, |this, _, cx| match result {
                Ok(receipt) => {
                    if matches!(receipt.result, OperationResult::Saved(_)) {
                        this.last_saves
                            .insert(document.entity_id(), save_notice(&receipt));
                    }
                    if this.document.as_ref() == Some(&document) {
                        match &receipt.result {
                            OperationResult::Edited(Err(error))
                            | OperationResult::Rejected(error) => {
                                this.set_error(format!("조작 거절: {error}"), cx)
                            }
                            OperationResult::Reloaded(Err(error)) => {
                                this.set_error(format!("다시 읽기 실패: {error}"), cx)
                            }
                            _ => {}
                        }
                        cx.notify();
                    }
                }
                Err(error) if this.document.as_ref() == Some(&document) => {
                    this.set_error(error.to_string(), cx)
                }
                Err(_) => {} // The source document has been closed/replaced.
            });
        })
        .detach();
    }
    fn observe_result(&mut self, id: EntityId, receipt: &OperationReceipt, cx: &mut Context<Self>) {
        match &receipt.result {
            OperationResult::Saved(_) => {
                self.last_saves.insert(id, save_notice(receipt));
                match &receipt.result {
                    OperationResult::Saved(Ok(_)) => {
                        self.disk_changed = false;
                        self.disk_notice = Some(Notice::new(Icon::Info, "디스크: 저장됨"));
                    }
                    OperationResult::Saved(Err(SaveError::Conflict { observed, .. })) => {
                        self.disk_changed = true;
                        self.disk_notice = Some(Notice::new(
                            Icon::Warning,
                            format!("디스크 충돌: {}", disk_state(observed.state())),
                        ));
                    }
                    _ => {}
                }
            }
            OperationResult::Detected(detection) => {
                let (changed, text) = match detection {
                    Detection::Unchanged(_) => (false, "디스크: 변경 없음".to_owned()),
                    Detection::Changed(_) => (true, "디스크에서 파일이 바뀌었습니다".into()),
                    Detection::Deleted(_) => (true, "디스크에서 파일이 삭제되었습니다".into()),
                    Detection::KindChanged(disk) => (
                        true,
                        format!("디스크 종류 변경: {}", disk_state(disk.state())),
                    ),
                    Detection::Unreadable(error) => (true, format!("디스크 감지 실패: {error}")),
                };
                self.disk_changed = changed;
                self.disk_notice = Some(Notice::new(
                    if changed { Icon::Warning } else { Icon::Info },
                    text,
                ));
            }
            OperationResult::Reloaded(Ok(())) => {
                self.disk_changed = false;
                self.disk_notice = Some(Notice::new(Icon::Info, "다시 읽음 · 새 편집 이력"));
            }
            _ => {}
        }
        cx.notify();
    }
}
fn disk_state(state: &DiskState) -> String {
    match state {
        DiskState::Missing => "파일 없음".into(),
        DiskState::Other { kind, .. } => format!("파일 아님: {kind:?}"),
        DiskState::File { contents, .. } => format!("파일 · {}바이트", contents.bytes.len()),
    }
}
fn save_notice(receipt: &OperationReceipt) -> Notice {
    match &receipt.result {
        OperationResult::Saved(Ok(saved)) => Notice::new(
            Icon::Info,
            match &saved.remaining_backup {
                Some(error) => format!("저장됨 · 백업 정리 실패: {error}"),
                None => "저장됨".into(),
            },
        ),
        OperationResult::Saved(Err(SaveError::Conflict {
            observed,
            cleanup_errors,
        })) => Notice::new(
            Icon::Warning,
            format!(
                "저장 충돌 · {} · 정리 오류: {cleanup_errors:?}",
                disk_state(observed.state())
            ),
        ),
        OperationResult::Saved(Err(SaveError::Failed {
            cause,
            original_path,
            cleanup_errors,
        })) => Notice::new(
            Icon::Error,
            format!(
                "저장 실패: {cause} · 원본: {} · 정리 오류: {cleanup_errors:?}",
                original_path.display()
            ),
        ),
        _ => Notice::new(Icon::Info, "저장 결과 없음"),
    }
}

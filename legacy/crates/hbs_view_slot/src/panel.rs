use crate::{
    SlotFrame, drawing,
    presentation::{self, PreparedSlots, VisibleSlots},
};
use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, Focusable, KeyBinding, Render, SharedString,
    Subscription, Task, WeakEntity, Window, actions, div, prelude::*,
};
use hbs_plan::SlotKey;
use hbs_project::{
    derived::DerivedResult,
    revision::Freshness,
    selection::{Presence, SelectionModel, SelectionSnapshot},
    service::OpenDocument,
    workspace::Workspace,
};
use hbs_ui::{
    Button, FocusRegion, StatusLabel, StatusTone, UiAppearance, focus_handle, icons::Icon,
    list::VirtualList, restore_hidden_focus, theme::Token,
};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashSet},
    rc::Rc,
    sync::Arc,
};

pub(crate) mod editing;
use editing::{EditIntent, Editing, StructureIntent, StructurePosition};

actions!(
    hbs_view_slot,
    [
        Choose,
        ToggleCard,
        NextSlot,
        PreviousSlot,
        NextCase,
        PreviousCase,
        EditPrimary,
        EditSecondary,
        EditDescription,
        ToggleParams,
        InsertParam,
        AppendParam,
        RemoveParam,
        ApplyPreview,
        DiscardPreview,
        Undo,
        Redo,
        Save,
        InsertRowBefore,
        InsertRowEnd,
        DeleteStructure,
        DuplicateStructure,
        RenumberStructure,
        MoveStructure,
        NewSlotStructure,
        NewCaseStructure,
        PositionBefore,
        PositionAfter,
        PositionEnd,
        ToggleTcNumber,
        ToggleSequenceNumber,
        ChooseLf,
        ChooseCrLf,
        ConfirmStructure
    ]
);
pub const SLOT_CONTEXT: &str = "HbsSlot";
// T077 decision 12: contextual keys; shell Ctrl-Alt and playback F keys stay free.
pub const KEYMAP: [&str; 18] = [
    "enter",
    "alt-enter",
    "alt-down",
    "alt-up",
    "alt-pagedown",
    "alt-pageup",
    "f2",
    "shift-f2",
    "ctrl-f2",
    "alt-p",
    "insert",
    "ctrl-insert",
    "delete",
    "ctrl-enter",
    "escape",
    "ctrl-z",
    "ctrl-y",
    "ctrl-s",
];
/// T112 structural shortcuts are separate from the unchanged T077/T105 keys.
pub const STRUCTURE_KEYMAP: [&str; 16] = [
    "alt-i",
    "alt-shift-i",
    "alt-delete",
    "alt-d",
    "alt-r",
    "alt-m",
    "alt-n",
    "alt-shift-n",
    "alt-b",
    "alt-a",
    "alt-e",
    "alt-1",
    "alt-2",
    "alt-l",
    "alt-c",
    "ctrl-shift-enter",
];
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(KEYMAP[0], Choose, Some("HbsSlotList")),
        KeyBinding::new(KEYMAP[1], ToggleCard, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[2], NextSlot, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[3], PreviousSlot, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[4], NextCase, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[5], PreviousCase, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[6], EditPrimary, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[7], EditSecondary, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[8], EditDescription, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[9], ToggleParams, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[10], InsertParam, Some("HbsSlotList")),
        KeyBinding::new(KEYMAP[11], AppendParam, Some("HbsSlotList")),
        KeyBinding::new(KEYMAP[12], RemoveParam, Some("HbsSlotList")),
        KeyBinding::new(KEYMAP[13], ApplyPreview, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[14], DiscardPreview, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[15], Undo, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[16], Redo, Some(SLOT_CONTEXT)),
        KeyBinding::new(KEYMAP[17], Save, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[0], InsertRowBefore, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[1], InsertRowEnd, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[2], DeleteStructure, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[3], DuplicateStructure, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[4], RenumberStructure, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[5], MoveStructure, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[6], NewSlotStructure, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[7], NewCaseStructure, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[8], PositionBefore, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[9], PositionAfter, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[10], PositionEnd, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[11], ToggleTcNumber, Some(SLOT_CONTEXT)),
        KeyBinding::new(
            STRUCTURE_KEYMAP[12],
            ToggleSequenceNumber,
            Some(SLOT_CONTEXT),
        ),
        KeyBinding::new(STRUCTURE_KEYMAP[13], ChooseLf, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[14], ChooseCrLf, Some(SLOT_CONTEXT)),
        KeyBinding::new(STRUCTURE_KEYMAP[15], ConfirmStructure, Some(SLOT_CONTEXT)),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotState {
    NoDocument,
    Calculating,
    Current,
    Stale,
}

#[derive(Default)]
struct Displayed {
    prepared: Option<Arc<PreparedSlots>>,
    visible: Option<Arc<VisibleSlots>>,
    collapsed: Arc<BTreeSet<SlotKey>>,
    highlighted: Option<usize>,
}
enum FoldChange {
    Toggle(SlotKey),
    Params(hbs_doc::RowId),
    #[cfg(test)]
    All(bool),
}

pub struct SlotPanel {
    workspace: Entity<Workspace>,
    appearance: Entity<UiAppearance>,
    document: Option<WeakEntity<OpenDocument>>,
    selection: Option<Entity<SelectionModel>>,
    observations: Vec<Subscription>,
    region: FocusRegion,
    toggle_focus: FocusHandle,
    pub(crate) list: Entity<VirtualList>,
    display: Rc<RefCell<Displayed>>,
    frame: Rc<RefCell<SlotFrame>>,
    bound: Option<DerivedResult>,
    requested: Option<DerivedResult>,
    task: Option<Task<()>>,
    working: bool,
    folds: Vec<FoldChange>,
    fold_state: Arc<BTreeSet<SlotKey>>,
    expanded_params: Arc<HashSet<hbs_doc::RowId>>,
    pub(crate) edit: Editing,
    token: Arc<()>,
    state: SlotState,
    status: Vec<SharedString>,
    selection_status: Option<SharedString>,
    mirrored: Option<SelectionSnapshot>,
    error: Option<SharedString>,
}

impl Focusable for SlotPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.read(cx).focus_handle(cx)
    }
}

impl SlotPanel {
    pub fn new(
        workspace: Entity<Workspace>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let display = Rc::new(RefCell::new(Displayed::default()));
        let frame = Rc::new(RefCell::new(SlotFrame::default()));
        let data = display.clone();
        let painted = frame.clone();
        let row_appearance = appearance.clone();
        let owner = cx.weak_entity();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                "표시할 슬롯 행 없음",
                appearance.clone(),
                0,
                move |index, style, _, _| {
                    let data = data.borrow();
                    let Some(visible) = &data.visible else {
                        return div().into_any_element();
                    };
                    let Some(row) = visible.rows.get(index).cloned() else {
                        return div().into_any_element();
                    };
                    let original = Arc::downgrade(visible);
                    let collapsed = row.slot.is_some_and(|key| data.collapsed.contains(&key));
                    let content = drawing::row(
                        index,
                        row,
                        style,
                        row_appearance.clone(),
                        painted.clone(),
                        (data.highlighted == Some(index), collapsed),
                        owner.clone(),
                    );
                    let owner = owner.clone();
                    div()
                        .id(("slot-item", index))
                        .size_full()
                        .child(content)
                        .on_click(move |_, window, cx| {
                            let _ = owner.update(cx, |panel: &mut Self, cx| {
                                let same = panel.display.borrow().visible.as_ref().is_some_and(
                                    |current| {
                                        original
                                            .upgrade()
                                            .is_some_and(|old| Arc::ptr_eq(&old, current))
                                    },
                                );
                                if same {
                                    panel.choose_index(index, window, cx);
                                }
                            });
                        })
                        .into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        cx.observe_in(&workspace, window, |this, _, window, cx| {
            this.sync_workspace(window, cx)
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        // Large immutable preparation/projection buffers are also retired off the UI thread.
        cx.on_release(|this, cx| {
            this.retire_edit_buffers(cx);
            let old = std::mem::take(&mut *this.display.borrow_mut());
            let retired = (
                old.prepared,
                old.visible,
                old.collapsed,
                this.bound.take(),
                this.requested.take(),
                std::mem::take(&mut this.fold_state),
                std::mem::take(&mut this.expanded_params),
            );
            cx.background_executor()
                .spawn(async move { drop(retired) })
                .detach();
        })
        .detach();
        let edit = Editing::new(appearance.clone(), window, cx);
        let mut this = Self {
            workspace,
            appearance,
            document: None,
            selection: None,
            observations: Vec::new(),
            region: FocusRegion::new(0, cx),
            toggle_focus: focus_handle(1, cx),
            list,
            display,
            frame,
            bound: None,
            requested: None,
            task: None,
            working: false,
            folds: Vec::new(),
            fold_state: Arc::new(BTreeSet::new()),
            expanded_params: Arc::new(HashSet::new()),
            edit,
            token: Arc::new(()),
            state: SlotState::NoDocument,
            status: Vec::new(),
            selection_status: None,
            mirrored: None,
            error: None,
        };
        this.sync_workspace(window, cx);
        this
    }

    pub fn state(&self) -> SlotState {
        self.state
    }
    pub fn prepared(&self) -> Option<Arc<PreparedSlots>> {
        self.display.borrow().prepared.clone()
    }
    pub fn visible(&self) -> Option<Arc<VisibleSlots>> {
        self.display.borrow().visible.clone()
    }
    pub fn frame(&self) -> SlotFrame {
        self.frame.borrow().clone()
    }
    pub fn highlighted(&self) -> Option<usize> {
        self.display.borrow().highlighted
    }

    fn sync_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.workspace.read(cx).visible().cloned();
        if visible.as_ref().map(Entity::entity_id)
            == self.document.as_ref().map(|document| document.entity_id())
        {
            self.update_status();
            cx.notify();
            return;
        }
        self.observations.clear();
        self.leave_edit_document(window, cx);
        self.task = None;
        self.working = false;
        self.token = Arc::new(());
        let old = std::mem::take(&mut *self.display.borrow_mut());
        let retired = (
            old.prepared,
            old.visible,
            old.collapsed,
            self.bound.take(),
            self.requested.take(),
            std::mem::take(&mut self.folds),
            std::mem::take(&mut self.fold_state),
            std::mem::take(&mut self.expanded_params),
        );
        cx.background_executor()
            .spawn(async move { drop(retired) })
            .detach();
        self.document = visible.as_ref().map(Entity::downgrade);
        self.selection = self
            .workspace
            .read(cx)
            .project()
            .map(|p| p.read(cx).selection().clone());
        self.error = None;
        self.selection_status = None;
        self.mirrored = None;
        self.list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(0, cx);
        });
        if let Some(document) = visible {
            let derived = document.read(cx).derived().clone();
            self.observations
                .push(cx.observe_in(&document, window, |this, _, window, cx| {
                    this.refresh(window, cx)
                }));
            self.observations
                .push(cx.observe_in(&derived, window, |this, _, window, cx| {
                    this.refresh(window, cx)
                }));
            if let Some(selection) = &self.selection {
                self.observations
                    .push(cx.observe_in(selection, window, |this, _, window, cx| {
                        this.sync_selection(window, cx)
                    }));
            }
            self.refresh(window, cx);
        } else {
            self.state = SlotState::NoDocument;
            self.update_status();
            cx.notify();
        }
    }

    fn current(&self, cx: &App) -> bool {
        let Some(document) = self.document.as_ref().and_then(WeakEntity::upgrade) else {
            return false;
        };
        if self.workspace.read(cx).visible() != Some(&document) {
            return false;
        }
        let document = document.read(cx);
        let derived = document.derived().read(cx);
        self.bound.as_ref().is_some_and(|bound| {
            bound.stamp.freshness(&document.snapshot().stamp) == Freshness::Current
                && bound.stamp.freshness(derived.input_stamp()) == Freshness::Current
                && &bound.catalog_generation == derived.catalog_generation()
        })
    }

    pub(crate) fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.document.as_ref().and_then(WeakEntity::upgrade) else {
            self.sync_workspace(window, cx);
            return;
        };
        let latest = document.read(cx).derived().read(cx).last_applied().cloned();
        self.refresh_edit(window, cx);
        if let Some(latest) = latest
            && !same_result(self.requested.as_ref(), Some(&latest))
        {
            let old = self.requested.replace(latest);
            cx.background_executor()
                .spawn(async move { drop(old) })
                .detach();
        }
        self.state = if self.bound.is_none() {
            SlotState::Calculating
        } else if self.current(cx) {
            SlotState::Current
        } else {
            SlotState::Stale
        };
        self.start_job(window, cx);
        self.sync_selection(window, cx);
        self.update_status();
        cx.notify();
    }

    // One preparation/projection worker. Fold events arriving during work are
    // queued, never lost; a newer Analysis is coalesced into requested. No scan,
    // BTreeSet clone, sorting or prepared row destruction occurs on this path.
    fn start_job(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.working {
            return;
        }
        let Some(bound) = self.requested.clone() else {
            return;
        };
        let same = same_result(self.bound.as_ref(), Some(&bound));
        if same && self.folds.is_empty() {
            return;
        }
        let prepared = if same { self.prepared() } else { None };
        let collapsed = self.fold_state.clone();
        let expanded = self.expanded_params.clone();
        let reset_expanded = self
            .bound
            .as_ref()
            .is_some_and(|previous| previous.stamp.editor_id() != bound.stamp.editor_id());
        let changes = std::mem::take(&mut self.folds);
        let token = self.token.clone();
        let calculation_bound = bound.clone();
        self.working = true;
        let work = cx.background_executor().spawn(async move {
            let prepared = prepared.unwrap_or_else(|| {
                Arc::new(presentation::prepare_analysis(&calculation_bound.analysis))
            });
            let mut collapsed = (*collapsed).clone();
            // Reopened/reloaded editors own a different RowId space even if
            // the numeric IDs happen to coincide (project interface §10.4).
            let mut expanded = if reset_expanded {
                HashSet::new()
            } else {
                (*expanded).clone()
            };
            for change in changes {
                match change {
                    FoldChange::Toggle(key) => {
                        if !collapsed.remove(&key) {
                            collapsed.insert(key);
                        }
                    }
                    FoldChange::Params(row) => {
                        if !reset_expanded && !expanded.remove(&row) {
                            expanded.insert(row);
                        }
                    }
                    #[cfg(test)]
                    FoldChange::All(value) => {
                        collapsed.clear();
                        if value {
                            collapsed.extend(prepared.rows.iter().filter_map(|r| r.slot));
                        }
                    }
                }
            }
            let visible = Arc::new(prepared.project_with_params(&collapsed, &expanded));
            (prepared, visible, Arc::new(collapsed), Arc::new(expanded))
        });
        self.task = Some(cx.spawn_in(window, async move |this, cx| {
            let (prepared, visible, collapsed, expanded) = work.await;
            let _ = cx.update(|window, cx| {
                this.update(cx, |panel, cx| {
                    if !Arc::ptr_eq(&panel.token, &token) {
                        return;
                    }
                    panel.working = false;
                    // Retain fold events even when a newer result arrived. The
                    // next worker applies the next batch to these keyed states.
                    let old_collapsed = std::mem::replace(&mut panel.fold_state, collapsed.clone());
                    let old_expanded =
                        std::mem::replace(&mut panel.expanded_params, expanded.clone());
                    cx.background_executor()
                        .spawn(async move { drop((old_collapsed, old_expanded)) })
                        .detach();
                    if same_result(panel.requested.as_ref(), Some(&bound)) {
                        panel.apply(prepared.clone(), visible.clone(), bound.clone(), window, cx);
                    }
                    panel.start_job(window, cx);
                    panel.update_status();
                    cx.notify();
                })
            });
            cx.background_executor()
                .spawn(async move { drop((prepared, visible, collapsed, expanded, bound)) })
                .detach();
        }));
    }

    fn apply(
        &mut self,
        prepared: Arc<PreparedSlots>,
        visible: Arc<VisibleSlots>,
        bound: DerivedResult,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selected = self.list.read(cx).selected().and_then(|index| {
            self.display.borrow().visible.as_ref().and_then(|data| {
                data.rows
                    .get(index)
                    .map(|r| (r.target, r.kind, r.param_index))
            })
        });
        let same_editor = self.bound.as_ref().is_some_and(|old| {
            old.stamp.document_id() == bound.stamp.document_id()
                && old.stamp.editor_id() == bound.stamp.editor_id()
        });
        let index = selected
            .filter(|_| same_editor)
            .and_then(|(target, kind, param)| {
                visible
                    .index_of_item(target, kind, param)
                    .or_else(|| visible.index_of(target))
            });
        if selected.is_some() && index.is_none() {
            // Rows share the list handle; future M2-C editors restore here too.
            let list_focus = self.list.read(cx).focus_handle(cx);
            restore_hidden_focus(&list_focus, &list_focus, window, cx);
        }
        let retired = {
            let mut display = self.display.borrow_mut();
            (
                display.prepared.replace(prepared),
                display.visible.replace(visible.clone()),
                std::mem::replace(&mut display.collapsed, self.fold_state.clone()),
                self.bound.replace(bound),
            )
        };
        cx.background_executor()
            .spawn(async move { drop(retired) })
            .detach();
        self.list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(visible.rows.len(), cx);
        });
        if let Some(index) = index {
            self.select_cursor(index, cx);
        }
        self.state = if self.current(cx) {
            SlotState::Current
        } else {
            SlotState::Stale
        };
        self.sync_selection(window, cx);
        self.update_status();
    }

    fn select_cursor(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Err(error) = self.list.update(cx, |list, cx| list.select(index, cx)) {
            self.error = Some(format!("항목 이동 실패: {error}").into());
        }
    }
    pub(crate) fn choose_index(
        &mut self,
        index: usize,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_cursor(index, cx);
        if !self.current(cx) {
            return;
        }
        let target = self
            .display
            .borrow()
            .visible
            .as_ref()
            .and_then(|v| v.rows.get(index))
            .map(|r| r.target);
        if let (Some(target), Some(selection), Some(document)) = (
            target,
            &self.selection,
            self.document.as_ref().and_then(WeakEntity::upgrade),
        ) {
            let snapshot = document.read(cx).snapshot();
            let stamp = snapshot.stamp.clone();
            let source = snapshot.document.clone();
            selection.update(cx, |selection, cx| {
                selection.select(stamp, source, target, cx)
            });
            // A pair shares its source row's selection but retains its own
            // local cursor, so clicking it then F2 edits that pair's value.
            if matches!(target, hbs_project::selection::SelectionTarget::Row(_)) {
                self.mirrored = selection.read(cx).selection().cloned();
            }
        }
    }
    fn sync_selection(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.display.borrow_mut().highlighted = None;
        self.selection_status = None;
        let selection = self
            .selection
            .as_ref()
            .and_then(|s| s.read(cx).selection())
            .cloned();
        let reveal = selection != self.mirrored;
        if selection
            .as_ref()
            .is_none_or(|s| s.presence != Presence::Present)
        {
            self.mirrored = None;
        }
        if let Some(selection) = selection
            && let Some(document) = self.document.as_ref().and_then(WeakEntity::upgrade)
            && selection.stamp.document_id() == document.read(cx).snapshot().stamp.document_id()
        {
            match selection.presence {
                Presence::Checking | Presence::Missing => {
                    self.selection_status = Some(
                        if selection.presence == Presence::Checking {
                            "공유 선택 확인 중"
                        } else {
                            "공유 선택의 항목이 없음"
                        }
                        .into(),
                    );
                    self.list.update(cx, |list, cx| list.clear_selection(cx));
                }
                Presence::Present
                    if self.current(cx)
                        && self
                            .bound
                            .as_ref()
                            .is_some_and(|b| b.stamp == selection.stamp) =>
                {
                    let index = self.visible().and_then(|v| v.index_of(selection.target));
                    self.display.borrow_mut().highlighted = index;
                    if reveal && let Some(index) = index {
                        self.select_cursor(index, cx);
                    }
                    self.mirrored = Some(selection);
                }
                Presence::Present => {}
            }
        }
        self.list.update(cx, |_, cx| cx.notify());
        cx.notify();
    }
    pub(crate) fn toggle_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let slot = self.list.read(cx).selected().and_then(|index| {
            self.display
                .borrow()
                .visible
                .as_ref()
                .and_then(|v| v.rows.get(index))
                .and_then(|r| r.slot)
        });
        if let Some(slot) = slot {
            self.folds.push(FoldChange::Toggle(slot));
            self.start_job(window, cx);
            self.update_status();
            cx.notify();
        }
    }
    #[cfg(test)]
    pub(crate) fn fold_all(&mut self, value: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.folds.push(FoldChange::All(value));
        self.start_job(window, cx);
    }
    fn jump(&mut self, cases: bool, forward: bool, cx: &mut Context<Self>) {
        let cursor = self.list.read(cx).selected();
        let index = self.visible().and_then(|data| {
            let headings = if cases { &data.cases } else { &data.slots };
            if forward {
                headings
                    .get(cursor.map_or(0, |i| headings.partition_point(|j| *j <= i)))
                    .copied()
            } else {
                cursor
                    .map_or(headings.len(), |i| headings.partition_point(|j| *j < i))
                    .checked_sub(1)
                    .and_then(|i| headings.get(i))
                    .copied()
            }
        });
        if let Some(index) = index {
            self.select_cursor(index, cx);
        }
    }
    fn update_status(&mut self) {
        // Fixed vocabulary: T077 decisions 8–9; ux §3; document 03 §1/§5.
        let mut status = vec!["계획(Studio 계산)".into()];
        match self.state {
            SlotState::NoDocument => status.push("보일 문서 없음".into()),
            SlotState::Calculating => status.push("계산 중".into()),
            SlotState::Stale => {
                if let Some(bound) = &self.bound {
                    status.push(
                        format!(
                            "낡음(갱신 중) · 기준 {:?} · 이전 결과는 공유 선택을 보내지 않음",
                            bound.stamp.revision()
                        )
                        .into(),
                    );
                }
            }
            SlotState::Current => {}
        }
        if self.working && self.bound.is_some() {
            status.push("표시 갱신 중".into());
        }
        if let Some(data) = &self.display.borrow().prepared {
            status.extend(data.status.iter().cloned());
        }
        self.status = status;
    }
}

fn same_result(a: Option<&DerivedResult>, b: Option<&DerivedResult>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.stamp == b.stamp && a.catalog_generation == b.catalog_generation,
        _ => false,
    }
}
impl Render for SlotPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        // Fixed header, control and list only. Item work is bounded by viewport.
        *self.frame.borrow_mut() = SlotFrame {
            status: self
                .status
                .iter()
                .chain(self.selection_status.iter())
                .chain(self.error.iter())
                .cloned()
                .collect(),
            rows: Vec::new(),
        };
        let mut header = div().flex().flex_col().flex_shrink_0().overflow_hidden();
        for text in self
            .status
            .iter()
            .chain(self.selection_status.iter())
            .chain(self.error.iter())
        {
            header = header.child(status_label(text.clone(), self.appearance.clone()));
        }
        let owner = cx.weak_entity();
        let painted = self.frame.clone();
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(style.theme.color(Token::EditorBackground))
            .child(header)
            .child(
                Button::new(
                    "slot-fold",
                    "선택 카드 접기/펴기 (Alt+Enter) · 슬롯 Alt+↑/↓ · TC Alt+PageUp/PageDown",
                    &self.toggle_focus,
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    let _ = owner.update(cx, |panel, cx| panel.toggle_selected(window, cx));
                }),
            )
            .child(self.editing_controls(cx))
            .child(self.structure_controls(cx))
            .child(drawing::columns(style, self.appearance.clone()))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(
                        gpui::canvas(
                            |_, _, _| {},
                            move |_, _, _, _| painted.borrow_mut().rows.clear(),
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(
                        div()
                            .key_context("HbsSlotList")
                            .flex_1()
                            .min_h_0()
                            .child(self.list.clone()),
                    ),
            )
            .child(self.editing_area(cx));
        self.region
            .element("slot-panel", style, content)
            .size_full()
            .key_context(SLOT_CONTEXT)
            .on_action(cx.listener(|this, _: &Choose, window, cx| {
                if let Some(index) = this.list.read(cx).selected() {
                    this.choose_index(index, window, cx);
                }
            }))
            .on_action(
                cx.listener(|this, _: &ToggleCard, window, cx| this.toggle_selected(window, cx)),
            )
            .on_action(cx.listener(|this, _: &NextSlot, _, cx| this.jump(false, true, cx)))
            .on_action(cx.listener(|this, _: &PreviousSlot, _, cx| this.jump(false, false, cx)))
            .on_action(cx.listener(|this, _: &NextCase, _, cx| this.jump(true, true, cx)))
            .on_action(cx.listener(|this, _: &PreviousCase, _, cx| this.jump(true, false, cx)))
            .on_action(cx.listener(|this, _: &EditPrimary, w, cx| {
                this.edit_selected(EditIntent::Primary, w, cx)
            }))
            .on_action(cx.listener(|this, _: &EditSecondary, w, cx| {
                this.edit_selected(EditIntent::Secondary, w, cx)
            }))
            .on_action(cx.listener(|this, _: &EditDescription, w, cx| {
                this.edit_selected(EditIntent::Description, w, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleParams, w, cx| this.toggle_params(w, cx)))
            .on_action(cx.listener(|this, _: &InsertParam, w, cx| {
                this.edit_selected(EditIntent::Insert, w, cx)
            }))
            .on_action(cx.listener(|this, _: &AppendParam, w, cx| {
                this.edit_selected(EditIntent::Append, w, cx)
            }))
            .on_action(cx.listener(|this, _: &RemoveParam, w, cx| {
                this.edit_selected(EditIntent::Remove, w, cx)
            }))
            .on_action(cx.listener(|this, _: &ApplyPreview, w, cx| this.apply_preview(w, cx)))
            .on_action(cx.listener(|this, _: &DiscardPreview, w, cx| this.discard_edit(w, cx)))
            .on_action(cx.listener(|this, _: &Undo, w, cx| {
                this.document_command(hbs_project::service::DocumentCommand::Undo, w, cx)
            }))
            .on_action(cx.listener(|this, _: &Redo, w, cx| {
                this.document_command(hbs_project::service::DocumentCommand::Redo, w, cx)
            }))
            .on_action(cx.listener(|this, _: &Save, w, cx| {
                this.document_command(hbs_project::service::DocumentCommand::Save, w, cx)
            }))
            .on_action(cx.listener(|this, _: &InsertRowBefore, w, cx| {
                this.structure_selected(StructureIntent::InsertBefore, w, cx)
            }))
            .on_action(cx.listener(|this, _: &InsertRowEnd, w, cx| {
                this.structure_selected(StructureIntent::InsertEnd, w, cx)
            }))
            .on_action(cx.listener(|this, _: &DeleteStructure, w, cx| {
                this.structure_selected(StructureIntent::Delete, w, cx)
            }))
            .on_action(cx.listener(|this, _: &DuplicateStructure, w, cx| {
                this.structure_selected(StructureIntent::Duplicate, w, cx)
            }))
            .on_action(cx.listener(|this, _: &RenumberStructure, w, cx| {
                this.structure_selected(StructureIntent::Renumber, w, cx)
            }))
            .on_action(cx.listener(|this, _: &MoveStructure, w, cx| {
                this.structure_selected(StructureIntent::Move, w, cx)
            }))
            .on_action(cx.listener(|this, _: &NewSlotStructure, w, cx| {
                this.structure_selected(StructureIntent::NewSlot, w, cx)
            }))
            .on_action(cx.listener(|this, _: &NewCaseStructure, w, cx| {
                this.structure_selected(StructureIntent::NewTestCase, w, cx)
            }))
            .on_action(cx.listener(|this, _: &PositionBefore, w, cx| {
                this.structure_position(StructurePosition::Before, w, cx)
            }))
            .on_action(cx.listener(|this, _: &PositionAfter, w, cx| {
                this.structure_position(StructurePosition::After, w, cx)
            }))
            .on_action(cx.listener(|this, _: &PositionEnd, w, cx| {
                this.structure_position(StructurePosition::End, w, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleTcNumber, w, cx| {
                this.toggle_structure_number(true, w, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleSequenceNumber, w, cx| {
                this.toggle_structure_number(false, w, cx)
            }))
            .on_action(cx.listener(|this, _: &ChooseLf, w, cx| {
                this.retry_structure_newline(hbs_project::slots::Newline::Lf, w, cx)
            }))
            .on_action(cx.listener(|this, _: &ChooseCrLf, w, cx| {
                this.retry_structure_newline(hbs_project::slots::Newline::CrLf, w, cx)
            }))
            .on_action(cx.listener(|this, _: &ConfirmStructure, w, cx| {
                if this.edit.structure_open() {
                    this.confirm_edit(w, cx);
                }
            }))
    }
}
fn status_label(text: SharedString, appearance: Entity<UiAppearance>) -> AnyElement {
    match StatusLabel::new(text, Icon::Info, StatusTone::Info, appearance) {
        Ok(label) => label.into_any_element(),
        Err(error) => div()
            .child(format!("상태 문구 오류: {error}"))
            .into_any_element(),
    }
}

use crate::{
    data::{self, DirectoryState, SearchResult, TcIndex, TreeRow},
    navigation::NavigationDisplay,
};
use gpui::{
    App, AppContext, Context, Entity, EntityId, FocusHandle, Focusable, SharedString, Subscription,
    Task, WeakEntity, Window,
};
use hbs_project::{
    EntryKind,
    revision::{Freshness, RevisionStamp},
    selection::{OwnedReference, Presence, SelectionModel, SelectionTarget},
    service::{DocumentSnapshot, OpenDocument, Project},
    workspace::{FolderStatus, Workspace},
};
use hbs_ui::list::{ListSelection, VirtualList};
use hbs_ui::{
    InputTextStyle, TextInput, TextInputEvent, UiAppearance, focus_handle, restore_hidden_focus,
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
};

pub(crate) struct DocumentRow {
    pub document: WeakEntity<OpenDocument>,
    pub id: EntityId,
    pub name: SharedString,
    pub path: SharedString,
    pub dirty: bool,
    pub saving: bool,
    pub visible: bool,
}
pub(crate) struct CloseConfirmation {
    document: WeakEntity<OpenDocument>,
    stamp: RevisionStamp,
}

pub struct ExplorerView {
    pub(crate) workspace: Entity<Workspace>,
    pub(crate) appearance: Entity<UiAppearance>,
    project: Option<Entity<Project>>,
    pub(crate) snapshot: Option<DocumentSnapshot>,
    project_observation: Option<Subscription>,
    document_observations: Vec<Subscription>,
    selection_observation: Option<Subscription>,
    pub(crate) selection: Option<Entity<SelectionModel>>,
    pub(crate) documents: Vec<DocumentRow>,
    pub(crate) directories: HashMap<PathBuf, DirectoryState>,
    pub(crate) expanded: HashSet<PathBuf>,
    reads: HashMap<PathBuf, Task<()>>,
    pub(crate) tree_rows: Arc<Vec<TreeRow>>,
    tree_anchor: Option<PathBuf>,
    tree_preparation: Option<Task<()>>,
    tree_token: Arc<()>,
    pub(crate) tree_pending: bool,
    pub(crate) tc: Option<Arc<TcIndex>>,
    tc_task: Option<Task<()>>,
    pub(crate) search: Option<Arc<SearchResult>>,
    search_task: Option<Task<()>>,
    pub(crate) search_token: Arc<()>,
    pub(crate) search_pending: bool,
    pub(crate) navigation: Arc<NavigationDisplay>,
    pub(crate) navigation_task: Option<Task<()>>,
    navigation_token: Arc<()>,
    pub(crate) lists: [Entity<VirtualList>; 5],
    pub(crate) confirmation_list: Entity<VirtualList>,
    pub(crate) confirmation_names: Arc<Vec<SharedString>>,
    pub(crate) close_confirmation: Option<CloseConfirmation>,
    pub(crate) confirmation_label: Option<SharedString>,
    pub(crate) inputs: [Entity<TextInput>; 4],
    pub(crate) buttons: [FocusHandle; 12],
    pub(crate) page: usize,
    pub(crate) notice: Option<SharedString>,
    pub(crate) folder_notice: Option<SharedString>,
    pub(crate) folder_name: SharedString,
    pub(crate) tc_status: SharedString,
    pub(crate) search_status: SharedString,
    pub(crate) navigation_status: SharedString,
    pub(crate) highlighted: Option<SelectionTarget>,
    pub(crate) presence: Option<Presence>,
    #[cfg(test)]
    pub(crate) read_count: usize,
}

impl ExplorerView {
    pub fn new(
        workspace: Entity<Workspace>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let lists = std::array::from_fn(|page| {
            let owner = cx.weak_entity();
            cx.new(|cx| {
                VirtualList::new(
                    0,
                    [
                        "열린 폴더 없음",
                        "열린 문서 없음",
                        "TC 없음",
                        "검색 결과 없음",
                        "위치 조회 결과 없음",
                    ][page],
                    appearance.clone(),
                    20,
                    move |index, style, _, cx| crate::render::row(&owner, page, index, style, cx),
                    cx,
                )
            })
        });
        let owner = cx.weak_entity();
        let confirmation_list = cx.new(|cx| {
            VirtualList::new(
                0,
                "확인할 문서 없음",
                appearance.clone(),
                30,
                move |index, style, _, cx| {
                    crate::render::confirmation_row(&owner, index, style, cx)
                },
                cx,
            )
        });
        let inputs = std::array::from_fn(|i| {
            cx.new(|cx| {
                TextInput::new(
                    appearance.clone(),
                    InputTextStyle::Ui,
                    10 + i as isize,
                    window,
                    cx,
                )
            })
        });
        for (page, list) in lists.iter().enumerate() {
            cx.subscribe_in(
                list,
                window,
                move |this, _, event: &ListSelection, w, cx| {
                    // File-tree arrows only move focus. Pointer and keyboard both use
                    // the explicit Open/Expand button or Enter for activation.
                    if page != 0 {
                        this.activate_index(page, event.index, w, cx);
                    }
                },
            )
            .detach();
        }
        for (index, input) in inputs.iter().enumerate() {
            cx.subscribe_in(
                input,
                window,
                move |this, _, event: &TextInputEvent, w, cx| match event {
                    TextInputEvent::Changed(_) if index == 0 => this.start_search(cx),
                    TextInputEvent::Confirmed(_) if index == 0 => {
                        this.start_search(cx);
                        w.focus(&this.lists[3].read(cx).focus_handle(cx), cx);
                    }
                    TextInputEvent::Confirmed(_) => this.navigate(cx),
                    TextInputEvent::Rejected(error) => this.error(error.to_string(), cx),
                    TextInputEvent::RenderFailed(error) => this.error(error.clone(), cx),
                    _ => {}
                },
            )
            .detach();
        }
        cx.observe_in(&workspace, window, |this, _, w, cx| {
            this.sync_workspace(w, cx)
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let mut this = Self {
            workspace,
            appearance,
            project: None,
            snapshot: None,
            project_observation: None,
            document_observations: Vec::new(),
            selection_observation: None,
            selection: None,
            documents: Vec::new(),
            directories: HashMap::new(),
            expanded: HashSet::new(),
            reads: HashMap::new(),
            tree_rows: Arc::new(Vec::new()),
            tree_anchor: None,
            tree_preparation: None,
            tree_token: Arc::new(()),
            tree_pending: false,
            tc: None,
            tc_task: None,
            search: None,
            search_task: None,
            search_token: Arc::new(()),
            search_pending: false,
            navigation: Arc::new(NavigationDisplay::default()),
            navigation_task: None,
            navigation_token: Arc::new(()),
            lists,
            confirmation_list,
            confirmation_names: Arc::new(Vec::new()),
            close_confirmation: None,
            confirmation_label: None,
            inputs,
            buttons: std::array::from_fn(|i| focus_handle(i as isize, cx)),
            page: 0,
            notice: None,
            folder_notice: None,
            folder_name: "열린 폴더 없음".into(),
            tc_status: "열린 문서 없음".into(),
            search_status: "검색어를 입력하세요 · 대소문자 구분".into(),
            navigation_status: "열린 문서 없음".into(),
            highlighted: None,
            presence: None,
            #[cfg(test)]
            read_count: 0,
        };
        this.sync_workspace(window, cx);
        this
    }

    pub(crate) fn error(&mut self, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.notice = Some(message.into());
        cx.notify();
    }
    pub(crate) fn choose_page(&mut self, page: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == page {
            return;
        }
        let old = self.lists[self.page].read(cx).focus_handle(cx);
        let target = self.lists[page].read(cx).focus_handle(cx);
        restore_hidden_focus(&old, &target, window, cx);
        for input in &self.inputs {
            restore_hidden_focus(&input.read(cx).focus_handle(cx), &target, window, cx);
        }
        self.page = page;
        cx.notify();
    }

    fn sync_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let project = self.workspace.read(cx).project().cloned();
        if self.project != project {
            self.reads.clear();
            self.directories.clear();
            self.expanded.clear();
            self.tree_preparation = None;
            self.tree_token = Arc::new(());
            retire(
                Some(std::mem::replace(&mut self.tree_rows, Arc::new(Vec::new()))),
                cx,
            );
            self.tree_anchor = None;
            self.tree_pending = false;
            self.lists[0].update(cx, |l, cx| {
                l.clear_selection(cx);
                l.set_count(0, cx);
            });
            self.project_observation = None;
            self.selection_observation = None;
            self.close_confirmation = None;
            self.project = project.clone();
            self.selection = project.as_ref().map(|p| p.read(cx).selection().clone());
            self.folder_name = project
                .as_ref()
                .map(|p| data::path_name(p.read(cx).root()))
                .unwrap_or_else(|| "열린 폴더 없음".into());
            if let Some(p) = &project {
                self.project_observation =
                    Some(cx.observe_in(p, window, |this, _, w, cx| this.sync_project(w, cx)));
                if let Some(selection) = &self.selection {
                    self.selection_observation =
                        Some(cx.observe_in(selection, window, |this, _, w, cx| {
                            this.sync_selection(w, cx)
                        }));
                }
            }
            self.sync_project(window, cx);
        } else {
            self.sync_documents(window, cx);
        }
        self.sync_confirmation(window, cx);
        cx.notify();
    }

    fn sync_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let root = self
            .project
            .as_ref()
            .and_then(|p| p.read(cx).directory().cloned());
        if !self.reads.contains_key(&PathBuf::new()) {
            if let Some(result) = root {
                let changed = match (self.directories.get(&PathBuf::new()), &result) {
                    (Some(DirectoryState::Ready(old)), Ok(new)) => !Arc::ptr_eq(old, new),
                    (Some(DirectoryState::Failed(old)), Err(new)) => {
                        old.as_ref() != new.to_string()
                    }
                    _ => true,
                };
                if changed {
                    self.directories.insert(
                        PathBuf::new(),
                        match result {
                            Ok(list) => DirectoryState::Ready(list),
                            Err(e) => DirectoryState::Failed(e.to_string().into()),
                        },
                    );
                    self.prepare_tree(cx);
                }
            } else if self.project.is_some() {
                self.read_folder(PathBuf::new(), cx);
            }
        }
        self.sync_documents(window, cx);
        cx.notify();
    }

    fn sync_documents(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let docs = self
            .project
            .as_ref()
            .map(|p| p.read(cx).documents().to_vec())
            .unwrap_or_default();
        let visible = self.workspace.read(cx).visible().cloned();
        let ids: Vec<_> = docs.iter().map(Entity::entity_id).collect();
        if !self.documents.iter().map(|d| d.id).eq(ids) {
            self.document_observations.clear();
            for doc in &docs {
                self.document_observations
                    .push(cx.observe_in(doc, window, |this, _, w, cx| {
                        this.sync_documents(w, cx);
                        this.sync_confirmation(w, cx);
                    }));
            }
            self.lists[1].update(cx, |l, cx| l.clear_selection(cx));
        }
        self.documents = docs
            .iter()
            .map(|doc| {
                let s = doc.read(cx).snapshot();
                DocumentRow {
                    document: doc.downgrade(),
                    id: doc.entity_id(),
                    name: data::path_name(s.disk.path()),
                    path: s.disk.path().display().to_string().into(),
                    dirty: s.dirty,
                    saving: s.saving,
                    visible: visible.as_ref() == Some(doc),
                }
            })
            .collect();
        self.lists[1].update(cx, |l, cx| l.set_count(self.documents.len(), cx));
        let snapshot = visible.as_ref().map(|d| d.read(cx).snapshot().clone());
        let changed =
            self.snapshot.as_ref().map(|s| &s.stamp) != snapshot.as_ref().map(|s| &s.stamp);
        let retired = std::mem::replace(&mut self.snapshot, snapshot);
        retire(retired, cx);
        if changed {
            self.tc_task = None;
            retire(self.tc.take(), cx);
            self.highlighted = None;
            self.lists[2].update(cx, |l, cx| {
                l.clear_selection(cx);
                l.set_count(0, cx);
            });
            self.tc_status = if self.snapshot.is_some() {
                "TC 목록 준비 중"
            } else {
                "열린 문서 없음"
            }
            .into();
            if let Some(s) = &self.snapshot {
                let stamp = s.stamp.clone();
                let doc = s.document.clone();
                let task = cx
                    .background_executor()
                    .spawn(async move { Arc::new(data::prepare_tc(stamp, &doc)) });
                self.tc_task = Some(cx.spawn(async move |entity, cx| {
                    let prepared = task.await;
                    let _ = entity.update(cx, |this, cx| {
                        if this.current(&prepared.stamp) {
                            this.tc_status = format!(
                                "파일에서 처음 나온 순서 · 색인에 없는 행 {}개",
                                prepared.unindexed
                            )
                            .into();
                            this.lists[2].update(cx, |l, cx| l.set_count(prepared.rows.len(), cx));
                            this.tc = Some(prepared);
                            cx.notify();
                        }
                    });
                }));
            }
            self.start_search(cx);
            self.sync_selection(window, cx);
        }
        cx.notify();
    }

    pub(crate) fn current(&self, stamp: &RevisionStamp) -> bool {
        self.snapshot
            .as_ref()
            .is_some_and(|s| stamp.freshness(&s.stamp) == Freshness::Current)
    }
    pub(crate) fn read_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.reads.contains_key(&path) {
            return;
        }
        let Some(project) = self.project.clone() else {
            return;
        };
        #[cfg(test)]
        {
            self.read_count += 1;
        }
        self.directories
            .insert(path.clone(), DirectoryState::Loading);
        let root_task = if path.as_os_str().is_empty() {
            Some(project.update(cx, |p, cx| p.refresh_directory(cx)))
        } else {
            None
        };
        let child_task = if root_task.is_none() {
            Some(project.update(cx, |p, cx| p.read_subdirectory(path.clone(), cx)))
        } else {
            None
        };
        let key = path.clone();
        let task = cx.spawn(async move |entity, cx| {
            let result = match (root_task, child_task) {
                (Some(task), _) => task.await.map_err(|e| e.to_string()),
                (_, Some(task)) => task.await.map_err(|e| e.to_string()),
                _ => return,
            };
            let _ = entity.update(cx, |this, cx| {
                if this.project.as_ref() != Some(&project) {
                    return;
                }
                this.reads.remove(&path);
                this.directories.insert(
                    path,
                    match result {
                        Ok(list) => DirectoryState::Ready(list),
                        Err(e) => DirectoryState::Failed(e.into()),
                    },
                );
                this.prepare_tree(cx);
            });
        });
        self.reads.insert(key, task);
        self.prepare_tree(cx);
    }
    fn prepare_tree(&mut self, cx: &mut Context<Self>) {
        let directories = self.directories.clone();
        let expanded = self.expanded.clone();
        if let Some(row) = self.lists[0]
            .read(cx)
            .selected()
            .and_then(|i| self.tree_rows.get(i))
        {
            self.tree_anchor = Some(row.path.clone());
        }
        let anchor = self.tree_anchor.clone();
        let token = Arc::new(());
        self.tree_token = token.clone();
        self.tree_pending = true;
        self.lists[0].update(cx, |l, cx| {
            l.clear_selection(cx);
            l.set_count(0, cx);
        });
        let task = cx.background_executor().spawn(async move {
            let rows = Arc::new(data::flatten_tree(&directories, &expanded));
            let selected = anchor.and_then(|path| {
                rows.iter()
                    .position(|row| row.kind.is_some() && row.path == path)
            });
            (rows, selected)
        });
        self.tree_preparation = Some(cx.spawn(async move |entity, cx| {
            let (rows, selected) = task.await;
            let _ = entity.update(cx, |this, cx| {
                if Arc::ptr_eq(&this.tree_token, &token) {
                    this.tree_pending = false;
                    let retired = std::mem::replace(&mut this.tree_rows, rows);
                    retire(Some(retired), cx);
                    this.lists[0].update(cx, |l, cx| l.set_count(this.tree_rows.len(), cx));
                    if let Some(selected) = selected {
                        let _ = this.lists[0].update(cx, |l, cx| l.select(selected, cx));
                    } else {
                        this.tree_anchor = None;
                    }
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.project.is_none() {
            self.error("열린 폴더 없음", cx);
            return;
        }
        let mut paths: Vec<_> = self.expanded.iter().cloned().collect();
        paths.push(PathBuf::new());
        for path in paths {
            self.read_folder(path, cx);
        }
    }
    pub(crate) fn expand(&mut self, expand: bool, cx: &mut Context<Self>) {
        let Some(row) = self.lists[0]
            .read(cx)
            .selected()
            .and_then(|i| self.tree_rows.get(i))
        else {
            return;
        };
        if row.kind != Some(EntryKind::Directory) {
            return;
        }
        let path = row.path.clone();
        if expand {
            self.expanded.insert(path.clone());
            if !self.directories.contains_key(&path) {
                self.read_folder(path, cx);
                return;
            }
        } else {
            self.expanded.remove(&path);
        }
        self.prepare_tree(cx);
    }
    pub(crate) fn activate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.lists[self.page].read(cx).selected() {
            self.activate_index(self.page, index, window, cx);
        }
    }
    fn activate_index(
        &mut self,
        page: usize,
        index: usize,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.project.as_ref() != self.workspace.read(cx).project() {
            self.error("프로젝트가 바뀌었습니다. 목록 준비를 기다리세요", cx);
            return;
        }
        match page {
            0 => {
                let Some(row) = self.tree_rows.get(index) else {
                    return;
                };
                match row.kind {
                    Some(EntryKind::Directory) => {
                        self.expand(!self.expanded.contains(&row.path), cx)
                    }
                    Some(EntryKind::File) => {
                        let path = row.path.clone();
                        self.workspace
                            .update(cx, |w, cx| w.open_entry(path, cx))
                            .detach();
                    }
                    _ => self.error("이 항목은 펼치거나 열 수 없습니다", cx),
                }
            }
            1 => {
                if let Some(doc) = self.documents.get(index).and_then(|d| d.document.upgrade())
                    && let Err(e) = self
                        .workspace
                        .update(cx, |w, cx| w.show_document(Some(doc), cx))
                {
                    self.error(e.to_string(), cx);
                }
            }
            2 => {
                if let Some(tc) = &self.tc
                    && self.current(&tc.stamp)
                    && let Some(row) = tc.rows.get(index)
                {
                    self.select(row.target, tc.stamp.clone(), cx);
                }
            }
            3 => {
                if let Some(result) = &self.search
                    && self.current(&result.stamp)
                    && result.query == self.inputs[0].read(cx).value()
                    && let Some(row) = result.rows.get(index)
                {
                    if let Some(id) = row.row {
                        self.select(SelectionTarget::Row(id), result.stamp.clone(), cx);
                    } else {
                        self.error(
                            format!("{}줄 · {}은 공유 선택 대상이 없습니다", row.line, row.kind),
                            cx,
                        );
                    }
                }
            }
            4 => {
                if let Some(stamp) = self.navigation.stamp.clone()
                    && self.current(&stamp)
                    && let Some(row) = self.navigation.rows.get(index).and_then(|r| r.target)
                {
                    self.select(SelectionTarget::Row(row), stamp, cx);
                }
            }
            _ => {}
        }
    }
    fn select(&mut self, target: SelectionTarget, stamp: RevisionStamp, cx: &mut Context<Self>) {
        let snapshot = self
            .workspace
            .read(cx)
            .visible()
            .map(|d| d.read(cx).snapshot().clone());
        let Some(snapshot) = snapshot.filter(|s| s.stamp == stamp) else {
            self.error("문서가 바뀌었습니다. 현재 목록에서 다시 고르세요", cx);
            return;
        };
        if let Some(selection) = &self.selection {
            selection.update(cx, |m, cx| m.select(stamp, snapshot.document, target, cx));
        }
    }
    pub(crate) fn start_search(&mut self, cx: &mut Context<Self>) {
        self.search_task = None;
        retire(self.search.take(), cx);
        let token = Arc::new(());
        self.search_token = token.clone();
        self.search_pending = false;
        self.lists[3].update(cx, |l, cx| {
            l.clear_selection(cx);
            l.set_count(0, cx);
        });
        let query = self.inputs[0].read(cx).value().to_owned();
        let Some(s) = &self.snapshot else {
            self.search_status = "열린 문서 없음".into();
            cx.notify();
            return;
        };
        if query.is_empty() {
            self.search_status = "검색어를 입력하세요 · 대소문자 구분".into();
            cx.notify();
            return;
        }
        self.search_status = "찾는 중".into();
        self.search_pending = true;
        let stamp = s.stamp.clone();
        let doc = s.document.clone();
        let task = cx
            .background_executor()
            .spawn(async move { Arc::new(data::search(stamp, &doc, query)) });
        self.search_task = Some(cx.spawn(async move |entity, cx| {
            let result = task.await;
            let _ = entity.update(cx, |this, cx| this.publish_search(token, result, cx));
        }));
        cx.notify();
    }
    pub(crate) fn publish_search(
        &mut self,
        token: Arc<()>,
        result: Arc<SearchResult>,
        cx: &mut Context<Self>,
    ) {
        if !Arc::ptr_eq(&self.search_token, &token)
            || !self.current(&result.stamp)
            || result.query != self.inputs[0].read(cx).value()
        {
            return;
        }
        self.search_pending = false;
        self.search_status = format!(
            "{}줄 일치{} · 대소문자 구분",
            result.rows.len(),
            if result.truncated {
                " · 결과 한도 4,096줄 초과"
            } else {
                ""
            }
        )
        .into();
        self.lists[3].update(cx, |l, cx| l.set_count(result.rows.len(), cx));
        self.search = Some(result);
        cx.notify();
    }
    pub(crate) fn navigate(&mut self, cx: &mut Context<Self>) {
        let snapshot = self
            .workspace
            .read(cx)
            .visible()
            .map(|d| d.read(cx).snapshot().clone());
        let (Some(s), Some(selection)) = (snapshot, &self.selection) else {
            self.error("열린 문서 없음 · 위치로 이동할 수 없습니다", cx);
            return;
        };
        let command = self.inputs[3].read(cx).value().to_owned();
        let reference = OwnedReference {
            tc: self.inputs[1].read(cx).value().to_owned(),
            sequence: self.inputs[2].read(cx).value().to_owned(),
            command: (!command.is_empty()).then_some(command),
        };
        selection.update(cx, |m, cx| {
            m.navigate(s.stamp.clone(), s.document.clone(), reference, cx)
        });
    }
    fn sync_selection(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.highlighted = None;
        self.presence = None;
        if let Some(selection) = &self.selection
            && let Some(selected) = selection.read(cx).selection()
            && self.current(&selected.stamp)
        {
            self.presence = Some(selected.presence);
            if selected.presence == Presence::Present {
                self.highlighted = Some(selected.target);
            }
        }
        self.lists[2].update(cx, |l, cx| {
            if self.presence == Some(Presence::Missing) {
                l.clear_selection(cx);
            }
            l.set_count(l.count(), cx);
        });
        let navigation = self
            .selection
            .as_ref()
            .and_then(|s| s.read(cx).navigation().cloned());
        let snapshot = self.snapshot.clone();
        let token = Arc::new(());
        self.navigation_token = token.clone();
        self.navigation_status = if navigation.is_some() {
            "위치 조회 표시 준비 중"
        } else if snapshot.is_some() {
            "TC와 Sequence를 입력하세요"
        } else {
            "열린 문서 없음"
        }
        .into();
        self.lists[4].update(cx, |l, cx| {
            l.clear_selection(cx);
            l.set_count(0, cx);
        });
        let task = cx.background_executor().spawn(async move {
            Arc::new(NavigationDisplay::prepare(
                navigation.as_ref(),
                snapshot.as_ref(),
            ))
        });
        self.navigation_task = Some(cx.spawn(async move |entity, cx| {
            let display = task.await;
            let _ = entity.update(cx, |this, cx| {
                if Arc::ptr_eq(&this.navigation_token, &token) {
                    this.navigation_task = None;
                    this.navigation_status = display.status.clone();
                    this.lists[4].update(cx, |l, cx| l.set_count(display.rows.len(), cx));
                    let old = std::mem::replace(&mut this.navigation, display);
                    retire(Some(old), cx);
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }
    pub(crate) fn close_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.project.as_ref() != self.workspace.read(cx).project() {
            self.error("프로젝트가 바뀌었습니다. 목록 준비를 기다리세요", cx);
            return;
        }
        let Some(doc) = self.lists[1]
            .read(cx)
            .selected()
            .and_then(|i| self.documents.get(i))
            .and_then(|d| d.document.upgrade())
        else {
            self.error("닫을 문서를 고르세요", cx);
            return;
        };
        let snapshot = doc.read(cx).snapshot();
        if snapshot.saving {
            self.error("저장 중인 문서는 닫을 수 없습니다", cx);
            return;
        }
        if snapshot.dirty {
            self.close_confirmation = Some(CloseConfirmation {
                document: doc.downgrade(),
                stamp: snapshot.stamp.clone(),
            });
            self.sync_confirmation(window, cx);
        } else {
            self.close_document(doc, window, cx);
        }
    }
    fn close_document(
        &mut self,
        doc: Entity<OpenDocument>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(project) = &self.project {
            project.update(cx, |p, cx| p.close(&doc, cx));
        }
        if self.workspace.read(cx).visible() == Some(&doc) {
            let _ = self.workspace.update(cx, |w, cx| w.show_document(None, cx));
        }
        self.close_confirmation = None;
        self.sync_confirmation(window, cx);
        self.sync_documents(window, cx);
    }
    pub(crate) fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(confirm) = &self.close_confirmation {
            let Some(doc) = confirm.document.upgrade() else {
                self.cancel_confirmation(window, cx);
                return;
            };
            let snapshot = doc.read(cx).snapshot();
            if snapshot.saving {
                self.error("저장 중인 문서는 닫을 수 없습니다", cx);
                return;
            }
            if snapshot.stamp != confirm.stamp {
                self.close_confirmation = Some(CloseConfirmation {
                    document: doc.downgrade(),
                    stamp: snapshot.stamp.clone(),
                });
                self.error("확인하는 동안 문서가 바뀌었습니다. 다시 확인하세요", cx);
                return;
            }
            self.close_document(doc, window, cx);
        } else {
            self.workspace
                .update(cx, |w, cx| w.confirm_folder_change(cx));
        }
    }
    pub(crate) fn cancel_confirmation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.close_confirmation.take().is_none() {
            self.workspace
                .update(cx, |w, cx| w.cancel_folder_change(cx));
        }
        self.sync_confirmation(window, cx);
    }
    fn sync_confirmation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let had = self.confirmation_label.is_some();
        self.folder_notice = None;
        let mut names = Vec::new();
        self.confirmation_label = None;
        let closing = self
            .close_confirmation
            .as_ref()
            .and_then(|confirm| confirm.document.upgrade());
        if closing.is_none() {
            self.close_confirmation = None;
        }
        if let Some(change) = self.workspace.read(cx).folder_change() {
            match &change.status {
                FolderStatus::Reading => self.folder_notice = Some("폴더 목록 읽는 중".into()),
                FolderStatus::Failed(reason) => self.folder_notice = Some(reason.clone().into()),
                FolderStatus::Confirmation(_) if closing.is_some() => {
                    self.folder_notice =
                        Some("문서 닫기 확인을 마친 뒤 폴더 바꾸기를 확인하세요".into());
                }
                FolderStatus::Confirmation(documents) => {
                    self.confirmation_label = Some("바꾸기(저장하지 않은 편집을 잃음)".into());
                    names.extend(
                        documents
                            .iter()
                            .map(|d| d.path.display().to_string().into()),
                    );
                }
            }
        }
        if let Some(doc) = closing {
            names.push(
                doc.read(cx)
                    .snapshot()
                    .disk
                    .path()
                    .display()
                    .to_string()
                    .into(),
            );
            self.confirmation_label = Some("닫기(저장하지 않은 편집을 잃음)".into());
        }
        self.confirmation_names = Arc::new(names);
        self.confirmation_list
            .update(cx, |l, cx| l.set_count(self.confirmation_names.len(), cx));
        if had && self.confirmation_label.is_none() {
            let target = self.lists[self.page].read(cx).focus_handle(cx);
            for handle in [
                &self.buttons[10],
                &self.buttons[11],
                &self.confirmation_list.read(cx).focus_handle(cx),
            ] {
                restore_hidden_focus(handle, &target, window, cx);
            }
        }
        cx.notify();
    }
}

fn retire<T: Send + 'static>(value: Option<T>, cx: &App) {
    if let Some(value) = value {
        cx.background_executor()
            .spawn(async move {
                drop(value);
            })
            .detach();
    }
}

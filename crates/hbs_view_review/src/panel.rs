use crate::{Accept, AcceptAll, CONTEXT, Reject, RejectAll, presentation::*};
use gpui::{
    App, Context, Entity, EntityId, FocusHandle, Focusable, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use hbs_project::{
    conversation::*,
    proposal_review::{apply_result_description, availability_description},
    workspace::Workspace,
};
use hbs_ui::{
    Button, FocusRegion, UiAppearance, focus_handle, icons::Icon, list::VirtualList, theme::Token,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

#[derive(Clone, Copy)]
pub(crate) enum Command {
    Previous,
    Next,
    Expand,
    Accept,
    Reject,
    Clear,
    AcceptAll,
    RejectAll,
    Apply,
    PageUp,
    PageDown,
}
const BUTTONS: [(Command, &str); 11] = [
    (Command::Previous, "이전 단위"),
    (Command::Next, "다음 단위"),
    (Command::Expand, "원문 펼침·접기"),
    (Command::Accept, "수락"),
    (Command::Reject, "거절"),
    (Command::Clear, "표시 지우기"),
    (Command::AcceptAll, "전체 수락"),
    (Command::RejectAll, "전체 거절"),
    (Command::Apply, "반영"),
    (Command::PageUp, "앞쪽 보기"),
    (Command::PageDown, "뒤쪽 보기"),
];
struct Rows {
    data: Display,
    handles: BTreeMap<UnitKey, FocusHandle>,
}

pub struct ReviewPanel {
    workspace: Entity<Workspace>,
    service: Entity<ConversationService>,
    appearance: Entity<UiAppearance>,
    region: FocusRegion,
    pub(crate) buttons: [FocusHandle; 11],
    pub(crate) list: Entity<VirtualList>,
    rows: Rc<RefCell<Rows>>,
    pub(crate) cache: Cache,
    pub(crate) selections: BTreeMap<Key, Selection>,
    pub(crate) current: Option<UnitKey>,
    current_label: SharedString,
    enabled: [bool; 11],
    documents: BTreeMap<EntityId, Subscription>,
    project_observation: Option<(EntityId, Subscription)>,
    desired: Option<Input>,
    building: bool,
    fake: bool,
    #[cfg(test)]
    pub(crate) submissions: Vec<(Key, Vec<usize>)>,
    #[cfg(test)]
    pub(crate) renders: usize,
}
impl Focusable for ReviewPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.region.focus_handle()
    }
}
impl ReviewPanel {
    pub fn new(
        workspace: Entity<Workspace>,
        service: Entity<ConversationService>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let rows = Rc::new(RefCell::new(Rows {
            data: Display {
                rows: vec![],
                units: vec![],
            },
            handles: BTreeMap::new(),
        }));
        let display = rows.clone();
        let owner = cx.weak_entity();
        let row_appearance = appearance.clone();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                "완료된 턴의 변경 제안 없음",
                appearance.clone(),
                20,
                move |index, style, _, _| {
                    let display = display.borrow();
                    let Some(row) = display.data.rows.get(index) else {
                        return div().into_any_element();
                    };
                    let mut content = div()
                        .flex()
                        .size_full()
                        .min_w_0()
                        .items_center()
                        .child(Icon::Info.draw(
                            style.theme,
                            if row.marker {
                                Token::Warning
                            } else {
                                Token::IconMuted
                            },
                            style.metrics,
                        ))
                        .child(crate::text::label(
                            ("review-text", index),
                            row.text.clone(),
                            row_appearance.clone(),
                        ));
                    if row.raw {
                        content = content.child(crate::text::label(
                            ("review-notation", index),
                            row.notation.clone(),
                            row_appearance.clone(),
                        ));
                    }
                    if let Some(unit) = row.unit
                        && let Some(focus) = display.handles.get(&unit)
                    {
                        let owner = owner.clone();
                        content = content.child(
                            Button::new(
                                ("review-unit", index),
                                "선택·펼침",
                                focus,
                                row_appearance.clone(),
                            )
                            .on_activate(move |_, cx| {
                                let _ = owner.update(cx, |panel, cx| {
                                    panel.current = Some(unit);
                                    panel.command(Command::Expand, cx);
                                });
                            }),
                        );
                    }
                    content.into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        cx.subscribe(&list, |this, _, event: &hbs_ui::list::ListSelection, cx| {
            let unit = this
                .rows
                .borrow()
                .data
                .rows
                .get(event.index)
                .and_then(|r| r.unit);
            if let Some(unit) = unit {
                this.current = Some(unit);
                this.controls(cx);
                cx.notify();
            }
        })
        .detach();
        cx.observe(&service, |this, _, cx| this.sync(cx)).detach();
        cx.observe(&workspace, |this, _, cx| this.sync(cx)).detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let mut panel = Self {
            workspace,
            service,
            appearance,
            region: FocusRegion::new(0, cx),
            buttons: std::array::from_fn(|i| focus_handle(i as isize, cx)),
            list,
            rows,
            cache: Cache::default(),
            selections: BTreeMap::new(),
            current: None,
            current_label: "검토 단위 선택 안 됨".into(),
            enabled: [false; 11],
            documents: BTreeMap::new(),
            project_observation: None,
            desired: None,
            building: false,
            fake: false,
            #[cfg(test)]
            submissions: vec![],
            #[cfg(test)]
            renders: 0,
        };
        let _ = window;
        panel.sync(cx);
        panel
    }
    pub fn mark_as_fixture(&mut self, cx: &mut Context<Self>) {
        self.fake = true;
        cx.notify();
    }
    fn sync(&mut self, cx: &mut Context<Self>) {
        let project = self.workspace.read(cx).project().cloned();
        if project.as_ref().map(Entity::entity_id)
            != self.project_observation.as_ref().map(|(id, _)| *id)
        {
            self.project_observation = project.as_ref().map(|project| {
                (
                    project.entity_id(),
                    cx.observe(project, |this, _, cx| this.sync(cx)),
                )
            });
        }
        let docs = project
            .as_ref()
            .map(|p| p.read(cx).documents().to_vec())
            .unwrap_or_default();
        self.documents
            .retain(|id, _| docs.iter().any(|d| d.entity_id() == *id));
        for doc in &docs {
            self.documents
                .entry(doc.entity_id())
                .or_insert_with(|| cx.observe(doc, |this, _, cx| this.sync(cx)));
        }
        let service = self.service.read(cx);
        let snapshot = service.snapshot().clone();
        let mut names = BTreeMap::new();
        let mut availability = BTreeMap::new();
        for turn in &snapshot.turns {
            if let Some(draft) = service.draft(turn.id) {
                for attached in &draft.attachments {
                    let info = attached.info();
                    let doc = docs.iter().find(|d| {
                        d.read(cx).snapshot().stamp.document_id() == info.stamp.document_id()
                    });
                    let name = match doc {
                        Some(doc) => format!(
                            "사용자 문서: {}",
                            doc.read(cx).snapshot().disk.path().display()
                        ),
                        None => format!("문서 닫힘 · 작업공간 이름: {}", info.name),
                    };
                    names.insert((turn.id, info.id), name.into());
                }
            }
            for attachment in turn.proposals.keys() {
                let key = (turn.id, *attachment);
                let text = service
                    .proposal_availability(key.0, key.1, cx)
                    .map_or_else(|e| e.to_string(), |a| availability_description(&a).into());
                availability.insert(key, text.into());
            }
        }
        self.selections.retain(|key, _| {
            snapshot
                .turns
                .iter()
                .any(|t| t.id == key.0 && t.proposals.contains_key(&key.1))
        });
        self.desired = Some(Input {
            snapshot,
            names,
            availability,
            selections: self.selections.clone(),
        });
        self.controls(cx);
        self.build(cx);
        cx.notify();
    }
    fn build(&mut self, cx: &mut Context<Self>) {
        if self.building {
            return;
        }
        let Some(input) = self.desired.take() else {
            return;
        };
        self.building = true;
        let cache = self.cache.clone();
        let executor = cx.background_executor().clone();
        let worker = executor
            .clone()
            .spawn(async move { crate::presentation::prepare(input, cache, executor).await });
        cx.spawn(async move |this, cx| {
            let (cache, display) = worker.await;
            let _ = this.update(cx, |this, cx| {
                this.cache = cache;
                this.building = false;
                for (key, data) in &this.cache.proposals {
                    this.selections.entry(*key).or_insert_with(|| Selection {
                        marks: vec![Mark::Undecided; data.units.len()],
                        expanded: vec![false; data.units.len()],
                        ..Default::default()
                    });
                }
                if this.desired.is_none() {
                    let mut rows = this.rows.borrow_mut();
                    let retained: BTreeSet<_> = display.units.iter().map(|(key, _)| *key).collect();
                    rows.handles.retain(|key, _| retained.contains(key));
                    for (key, _) in &display.units {
                        rows.handles
                            .entry(*key)
                            .or_insert_with(|| focus_handle(21, cx));
                    }
                    if !display
                        .units
                        .iter()
                        .any(|(key, _)| Some(*key) == this.current)
                    {
                        this.current = display.units.first().map(|(key, _)| *key);
                    }
                    let count = display.rows.len();
                    rows.data = display;
                    drop(rows);
                    this.list.update(cx, |list, cx| {
                        list.clear_selection(cx);
                        list.set_count(count, cx);
                    });
                    this.controls(cx);
                    cx.notify();
                }
                this.build(cx);
            });
        })
        .detach();
    }
    fn is_current(&self, key: Key, cx: &App) -> bool {
        matches!(
            self.service
                .read(cx)
                .proposal_availability(key.0, key.1, cx),
            Ok(ProposalAvailability::Current)
        )
    }
    fn can_apply(&self, key: Key, cx: &App) -> bool {
        self.is_current(key, cx)
            && self
                .selections
                .get(&key)
                .is_some_and(|s| !s.pending && s.marks.contains(&Mark::Accepted))
    }
    fn controls(&mut self, cx: &App) {
        self.enabled = [false; 11];
        self.enabled[9] = true;
        self.enabled[10] = true;
        let Some((key, index)) = self.current else {
            self.current_label = "검토 단위 선택 안 됨".into();
            return;
        };
        let Some(data) = self.cache.proposals.get(&key) else {
            return;
        };
        let Some(unit) = data.review.units().get(index) else {
            return;
        };
        self.current_label = format!(
            "턴 {} · 첨부 {} · 검토 단위 {index} (0부터)",
            key.0.0, key.1.0
        )
        .into();
        self.enabled = [true; 11];
        let pending = self.selections.get(&key).is_some_and(|s| s.pending);
        for i in 3..=7 {
            self.enabled[i] = !pending;
        }
        self.enabled[3] &= unit.blocked_reason().is_none();
        self.enabled[8] = self.can_apply(key, cx);
    }
    pub(crate) fn command(&mut self, command: Command, cx: &mut Context<Self>) {
        match command {
            Command::Previous | Command::Next => {
                let rows = self.rows.borrow();
                let units = &rows.data.units;
                if units.is_empty() {
                    return;
                }
                let at = units
                    .iter()
                    .position(|(key, _)| Some(*key) == self.current)
                    .unwrap_or(0);
                let at = if matches!(command, Command::Next) {
                    (at + 1).min(units.len() - 1)
                } else {
                    at.saturating_sub(1)
                };
                let (key, index) = units[at];
                drop(rows);
                self.current = Some(key);
                self.list.update(cx, |list, cx| {
                    let _ = list.select(index, cx);
                });
                self.controls(cx);
                cx.notify();
                return;
            }
            Command::PageUp | Command::PageDown => {
                self.list.update(cx, |list, cx| {
                    if list.count() == 0 {
                        return;
                    }
                    let at = list.selected().unwrap_or(0);
                    let page = list.frame().painted.len().saturating_sub(2).max(1);
                    let next = if matches!(command, Command::PageDown) {
                        (at + page).min(list.count() - 1)
                    } else {
                        at.saturating_sub(page)
                    };
                    let _ = list.select(next, cx);
                });
                return;
            }
            Command::Apply => {
                self.apply(cx);
                return;
            }
            _ => {}
        }
        let Some((key, index)) = self.current else {
            return;
        };
        let Some(data) = self.cache.proposals.get(&key) else {
            return;
        };
        let Some(state) = self.selections.get_mut(&key) else {
            return;
        };
        if state.pending && !matches!(command, Command::Expand) {
            return;
        }
        match command {
            Command::Expand => {
                if let Some(value) = state.expanded.get_mut(index) {
                    *value = !*value;
                }
            }
            Command::Accept if data.review.units()[index].blocked_reason().is_none() => {
                state.marks[index] = Mark::Accepted
            }
            Command::Reject => state.marks[index] = Mark::Rejected,
            Command::Clear => {
                state.marks.fill(Mark::Undecided);
                state.notice = "표시 지움 · 문서 변경 없음".into();
            }
            Command::AcceptAll => {
                let mut skipped = 0;
                for (mark, unit) in state.marks.iter_mut().zip(data.review.units()) {
                    if unit.blocked_reason().is_some() {
                        skipped += 1;
                    } else {
                        *mark = Mark::Accepted;
                    }
                }
                state.notice = format!("전체 수락 · 미확정 검토 단위 {skipped}개 건너뜀").into();
            }
            Command::RejectAll => state.marks.fill(Mark::Rejected),
            _ => {}
        }
        self.sync(cx);
    }
    fn apply(&mut self, cx: &mut Context<Self>) {
        let Some((key, _)) = self.current else {
            return;
        };
        if !self.can_apply(key, cx) {
            return;
        }
        let Some(data) = self.cache.proposals.get(&key).cloned() else {
            return;
        };
        let Some(state) = self.selections.get_mut(&key) else {
            return;
        };
        let mut selected = vec![];
        state.submitted.clear();
        for (index, (mark, unit)) in state.marks.iter().zip(data.review.units()).enumerate() {
            if *mark == Mark::Accepted && unit.blocked_reason().is_none() {
                state.submitted.push(index);
                selected.extend_from_slice(&unit.changes);
            }
        }
        selected.sort_unstable();
        selected.dedup();
        if selected.is_empty() {
            return;
        }
        state.pending = true;
        #[cfg(test)]
        self.submissions.push((key, selected.clone()));
        let task = self
            .service
            .update(cx, |s, cx| s.apply(key.0, key.1, selected, cx));
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let text = executor
                .spawn(async move { apply_result_description(&result, Some(&data.review)) })
                .await;
            let _ = this.update(cx, |this, cx| this.result(key, text.into(), cx));
        })
        .detach();
        self.sync(cx);
    }
    pub(crate) fn result(&mut self, key: Key, text: SharedString, cx: &mut Context<Self>) {
        if let Some(state) = self.selections.get_mut(&key) {
            state.pending = false;
            state.result = Some(text);
        }
        self.sync(cx);
    }
    #[cfg(test)]
    pub(crate) fn rows(&self) -> Vec<Row> {
        self.rows.borrow().data.rows.clone()
    }
}
impl Render for ReviewPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        {
            self.renders += 1;
        }
        let style = self.appearance.read(cx).snapshot();
        let heading = |id, text: SharedString| {
            div()
                .flex()
                .flex_shrink_0()
                .h(px(style.metrics.row_height()))
                .child(crate::text::label(id, text, self.appearance.clone()))
        };
        let mut controls = div().flex().flex_wrap().flex_shrink_0();
        for (index, (command, label)) in BUTTONS.iter().copied().enumerate() {
            let owner = cx.weak_entity();
            controls = controls.child(
                Button::new(
                    ("review-control", index),
                    label,
                    &self.buttons[index],
                    self.appearance.clone(),
                )
                .disabled(!self.enabled[index])
                .on_activate(move |_, cx| {
                    let _ = owner.update(cx, |this, cx| this.command(command, cx));
                }),
            );
        }
        let listing = if self.building && self.rows.borrow().data.rows.is_empty() {
            div().flex_1().min_h_0().child("검토 자료 준비 중")
        } else {
            div().flex_1().min_h_0().child(self.list.clone())
        };
        let content = div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .bg(style.theme.color(Token::PanelBackground))
            .when(self.fake, |content| {
                content.child("가짜 자료 · 개발용 견본 · 실제 에이전트 연동 미검증")
            })
            .child(heading("review-heading", HEADING.into()))
            .child(heading("review-numbering", NUMBERING.into()))
            .child(heading("review-current", self.current_label.clone()))
            .child(controls)
            .child(listing);
        self.region
            .element("review-panel", style, content)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &Accept, _, cx| this.command(Command::Accept, cx)))
            .on_action(cx.listener(|this, _: &Reject, _, cx| this.command(Command::Reject, cx)))
            .on_action(
                cx.listener(|this, _: &AcceptAll, _, cx| this.command(Command::AcceptAll, cx)),
            )
            .on_action(
                cx.listener(|this, _: &RejectAll, _, cx| this.command(Command::RejectAll, cx)),
            )
            .size_full()
    }
}

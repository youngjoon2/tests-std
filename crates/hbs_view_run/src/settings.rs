use crate::{
    ActionState, BENCH_UNAVAILABLE, ConfirmState, RunPanelError, RunServices, RunSettingsEvent,
    RunSettingsFrame, STAGE, ScopeChoice, WorkStep,
    launch::{self, Launch, LaunchEvent, error},
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, Subscription,
    Window, div, prelude::*,
};
use hbs_runs::RunScope;
use hbs_schema::Name;
use hbs_ui::{
    Button, FocusRegion, UiAppearance, focus_handle,
    icons::Icon,
    tree::{Tree, TreeEvent, TreeRow, TreeSource},
};
use hbs_workspace::{
    AnalysisEvent, ContextEvent, DocumentAnalysis, DocumentEvent, DocumentId, DocumentSnapshot,
    FileIndex, FileKind, NavigatorEvent, ProjectEvent, ProjectState, SelectionSnapshot, Tags,
    Target,
};
use std::{collections::HashSet, path::Path, rc::Rc, sync::Arc};

#[derive(Default, Clone)]
struct Choices {
    lang: hbs_ui::UiLanguage,
    scopes: Arc<[ScopeChoice]>,
    profiles: Arc<[Arc<Path>]>,
    generation: u64,
    selected: Option<RunScope>,
    dut: Option<Arc<Path>>,
    selected_target: Option<Target>,
    connected: bool,
    debug: bool,
    pause_on_failure: bool,
}
impl TreeSource for Choices {
    fn len(&self) -> usize {
        self.scopes.len() + self.profiles.len() + 4
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        let lang = self.lang;
        let (label, detail, icon) = if let Some(c) = self.scopes.get(i) {
            let detail = match &c.availability {
                ActionState::Unavailable(reason) => Some(
                    hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
                        .into(),
                ),
                ActionState::Enabled if self.selected.is_some() && c.scope == self.selected => {
                    Some(lang.label("Selected", "선택됨").into())
                }
                _ => None,
            };
            (c.title.to_string(), detail, Icon::File)
        } else if let Some(p) = self.profiles.get(i.checked_sub(self.scopes.len())?) {
            (
                hbs_ui::ui_format!(lang, "DUT profile · {}", "DUT 프로필 · {}", p.display()),
                (self.dut.as_ref() == Some(p)).then(|| lang.label("Selected", "선택됨").into()),
                Icon::File,
            )
        } else if i >= self.scopes.len() + self.profiles.len() + 2 {
            let (label, selected) = match i - self.scopes.len() - self.profiles.len() {
                2 => (lang.label("Debug run", "디버그 실행"), self.debug),
                3 => (
                    lang.label(
                        "Pause before cleanup on failure or error",
                        "실패나 오류가 나면 정리 전에 멈춤",
                    ),
                    self.pause_on_failure,
                ),
                _ => return None,
            };
            (
                label.to_owned(),
                Some(if selected {
                    lang.label("Selected", "선택됨").into()
                } else {
                    lang.label("Not selected", "선택 안 됨").into()
                }),
                Icon::Info,
            )
        } else {
            let target = match i.checked_sub(self.scopes.len() + self.profiles.len())? {
                0 => Target::Simulation,
                1 => Target::Bench,
                _ => return None,
            };
            let label = if target == Target::Bench {
                lang.label("Target · Bench run", "대상 · 벤치 실행")
            } else {
                lang.label("Target · Simulation run", "대상 · 시뮬레이션 실행")
            };
            let detail = if target == Target::Bench && !self.connected {
                Some(
                    lang.label("Unavailable (no connected bench)", BENCH_UNAVAILABLE)
                        .into(),
                )
            } else if self.selected_target == Some(target) {
                Some(lang.label("Selected", "선택됨").into())
            } else {
                None
            };
            (label.to_owned(), detail, Icon::Info)
        };
        Some(TreeRow {
            id: format!("{}:{i}", self.generation).into(),
            label: label.into(),
            icon: Some(icon),
            detail,
            depth: 0,
            expanded: None,
        })
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
    fn position(&self, id: &str) -> Option<usize> {
        let (g, i) = id.split_once(':')?;
        if g.parse().ok() != Some(self.generation) {
            return None;
        }
        i.parse::<usize>().ok().filter(|n| *n < self.len())
    }
}
fn option(title: impl Into<Arc<str>>, scope: RunScope) -> ScopeChoice {
    ScopeChoice {
        title: title.into(),
        scope: Some(scope),
        availability: ActionState::Enabled,
    }
}
fn no(title: &str, reason: &str) -> ScopeChoice {
    ScopeChoice {
        title: title.into(),
        scope: None,
        availability: ActionState::Unavailable(reason.into()),
    }
}
/// The name that selects exactly the test `key` names among `tests` (title, design 6.7 name)
/// of one file: its `id` when it has one, else its title (decision D-16). The engine selects a
/// test whose title or `id` is the name, so a name that is also another test's title or `id`
/// would run that test too: it is refused with the reason, and no first match is taken.
fn one_test(
    lang: hbs_ui::UiLanguage,
    tests: &[(Arc<str>, hbs_workspace::TestKey)],
    key: &hbs_workspace::TestKey,
) -> Result<Arc<str>, String> {
    use hbs_workspace::TestKey;
    let name = match key {
        TestKey::Id(id) | TestKey::Title(id) => id.clone(),
    };
    let named = tests
        .iter()
        .filter(|(title, key)| **title == *name || matches!(key, TestKey::Id(id) if **id == *name))
        .count();
    if named == 1 {
        Ok(name)
    } else {
        Err(hbs_ui::ui_format!(
            lang,
            "Name also selects another test · {name}",
            "다른 테스트도 고르는 이름 · {name}"
        ))
    }
}
fn choices(
    lang: hbs_ui::UiLanguage,
    project: &ProjectState,
    doc: Option<&DocumentSnapshot>,
    analysis: Option<&DocumentAnalysis>,
    selection: Option<&SelectionSnapshot>,
) -> (Arc<[ScopeChoice]>, Arc<[Arc<Path>]>) {
    let mut profiles = Vec::new();
    let mut saved = None;
    if let ProjectState::Ready(p) = project {
        for f in p.files().iter() {
            let Some(entry) = p.entries().get(f.entry as usize) else {
                continue;
            };
            let path = p.root().join(&entry.path);
            if p.kind(f.entry) == Some(FileKind::DutProfile) {
                profiles.push(Arc::from(path.as_path()));
            }
            if doc.is_some_and(|d| d.path.as_ref() == path && !d.dirty) {
                saved = p.index(f.entry);
            }
        }
    }
    let current = match (doc, analysis) {
        (None, _) => Err(lang.label("No open test document", "열린 테스트 문서 없음")),
        (Some(_), Some(a)) if a.kind != FileKind::Test => {
            Err(lang.label("Not a test file", "테스트 파일이 아님"))
        }
        (Some(d), Some(a)) if a.key.revision == d.revision => Ok((d, a)),
        (Some(_), Some(_)) => Err(lang.label("Stale analysis", "분석이 낡음")),
        (Some(_), None) => Err(lang.label("No current analysis", "현재 분석이 없음")),
    };
    let (doc, a) = match current {
        Ok(pair) => pair,
        Err(reason) => {
            return (
                [
                    hbs_schema::language::StatusWord::File.label_with(lang.labels()),
                    lang.label("Test", "테스트"),
                    lang.label("Tag", "태그"),
                    lang.label("Test at cursor", "커서 위치의 테스트"),
                ]
                .map(|title| no(title, reason))
                .into(),
                profiles.into(),
            );
        }
    };
    let mut items = vec![option(
        hbs_ui::ui_format!(lang, "File · {}", "파일 · {}", doc.path.display()),
        RunScope::File,
    )];
    let tests: Vec<_> = a
        .outline
        .iter()
        .filter_map(|e| Some((e.title.clone()?, e.test.clone()?)))
        .collect();
    for (title, key) in &tests {
        let label = hbs_ui::ui_format!(lang, "Test · {title}", "테스트 · {title}");
        items.push(match one_test(lang, &tests, key) {
            Ok(name) => option(label, RunScope::Test(name)),
            Err(reason) => no(&label, &reason),
        });
    }
    if items.len() == 1 {
        items.push(no(
            lang.label("Test", "테스트"),
            lang.label("No tests to select", "고를 테스트 없음"),
        ));
    }
    let mut tags = Vec::new();
    let mut unique = HashSet::new();
    let mut unknown = false;
    if let Some(plan) = &a.plan {
        for t in plan.tests() {
            for n in &t.tags {
                if unique.insert(n.clone()) {
                    tags.push(n.clone());
                }
            }
        }
    } else if let Some(FileIndex::Tests(tests)) = saved {
        for test in tests.iter() {
            match &test.tags {
                Tags::Known(values) => {
                    for v in values.iter() {
                        if let Some(n) = Name::new(v)
                            && unique.insert(n.clone())
                        {
                            tags.push(n);
                        }
                    }
                }
                Tags::Unknown => unknown = true,
            }
        }
    } else {
        unknown = true;
    }
    if tags.is_empty() || unknown {
        items.push(no(
            lang.label("Tag", "태그"),
            if unknown {
                lang.label("Cannot verify the tag", "태그를 확인할 수 없음")
            } else {
                lang.label("No tags to select", "고를 태그 없음")
            },
        ));
    }
    for n in tags {
        items.push(option(
            hbs_ui::ui_format!(lang, "Tag · {}", "태그 · {}", n.as_str()),
            RunScope::Tag(n),
        ));
    }
    let cursor = selection
        .filter(|s| s.document == doc.id)
        .and_then(|s| doc.text.line(s.line))
        .and_then(|line| {
            let entry = a
                .outline
                .iter()
                .rfind(|e| e.depth == 0 && e.range.start <= line.content.end)?;
            let found = (entry.title.clone()?, entry.test.clone()?);
            let mut last = a
                .script
                .as_ref()?
                .nodes
                .iter()
                .find(|n| n.line == entry.line)?;
            while let Some(child) = last.children.last() {
                last = child;
            }
            (line.content.start <= last.range.end).then_some(found)
        });
    items.push(match cursor {
        Some((t, key)) => {
            let label =
                hbs_ui::ui_format!(lang, "Test at cursor · {t}", "커서 위치의 테스트 · {t}");
            match one_test(lang, &tests, &key) {
                Ok(name) => option(label, RunScope::Test(name)),
                Err(reason) => no(&label, &reason),
            }
        }
        None => no(
            lang.label("Test at cursor", "커서 위치의 테스트"),
            lang.label("Cursor outside a test", "커서가 테스트 밖에 있음"),
        ),
    });
    (items.into(), profiles.into())
}

pub struct RunSettingsView {
    services: RunServices,
    appearance: Entity<UiAppearance>,
    tree: Entity<Tree>,
    focus: [FocusHandle; 2],
    region: FocusRegion,
    launch: Entity<Launch>,
    document: Option<DocumentId>,
    frame: RunSettingsFrame,
    choices: Rc<Choices>,
    generation: u64,
    _subscriptions: Vec<Subscription>,
}
pub fn create_run_settings(
    document: Option<DocumentId>,
    s: RunServices,
    a: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<RunSettingsView> {
    let lang = a.read(cx).snapshot().language;
    let launch = s.launch(cx);
    cx.new(|cx| {
        let tree =
            cx.new(|cx| Tree::new(lang.label("Searching", "찾는 중"), a.clone(), tab_index, cx));
        let subs = vec![
            cx.observe(&a, |v: &mut RunSettingsView, look, cx| {
                let lang = look.read(cx).snapshot().language;
                if lang != v.frame.language {
                    v.tree.update(cx, |tree, cx| {
                        tree.set_empty_label(lang.label("Searching", "찾는 중"), cx)
                    });
                    v.refresh(cx);
                }
            }),
            cx.subscribe_in(&tree, window, RunSettingsView::tree_event),
            cx.subscribe(
                &s.station,
                |this: &mut RunSettingsView, _, event: &hbs_station::StationEvent, cx| {
                    if matches!(event, hbs_station::StationEvent::Changed(_)) {
                        this.refresh(cx);
                    }
                },
            ),
            cx.subscribe(
                &s.analysis,
                |this: &mut RunSettingsView, _, e: &AnalysisEvent, cx| match e {
                    AnalysisEvent::Updated { id, .. }
                    | AnalysisEvent::Stale { id }
                    | AnalysisEvent::UnsavedInputs { id, .. }
                        if Some(*id) == this.document =>
                    {
                        this.refresh(cx)
                    }
                    _ => {}
                },
            ),
            cx.subscribe(
                &s.project,
                |this: &mut RunSettingsView, _, _: &ProjectEvent, cx| this.refresh(cx),
            ),
            cx.subscribe(
                &s.context,
                |this: &mut RunSettingsView, _, _: &ContextEvent, cx| this.refresh(cx),
            ),
            cx.subscribe(
                &s.documents,
                |this: &mut RunSettingsView, _, _: &DocumentEvent, cx| this.refresh(cx),
            ),
            cx.subscribe(
                &s.navigator,
                |this: &mut RunSettingsView, _, e: &NavigatorEvent, cx| {
                    if matches!(e, NavigatorEvent::SelectionChanged(_)) {
                        this.refresh(cx);
                    }
                },
            ),
            cx.subscribe_in(
                &launch,
                window,
                |this: &mut RunSettingsView, _, e: &LaunchEvent, window, cx| {
                    match e {
                        LaunchEvent::State(w) => {
                            if *w == WorkStep::Review && !this.launch.read(cx).review_for_rerun {
                                this.focus[1].focus(window, cx);
                            }
                            this.frame.confirm = Some(ConfirmState::Working(w.clone()))
                        }
                        LaunchEvent::Started => cx.emit(RunSettingsEvent::Close),
                        LaunchEvent::Failed(reason) => {
                            this.frame.message = Some(
                                reason
                                    .text(crate::model_language(
                                        this.appearance.read(cx).snapshot().language,
                                    ))
                                    .to_owned()
                                    .into(),
                            );
                            this.refresh(cx);
                        }
                        LaunchEvent::Idle => this.refresh(cx),
                    }
                    cx.notify();
                },
            ),
        ];
        let mut view = RunSettingsView {
            document,
            services: s,
            tree,
            appearance: a,
            launch,
            region: FocusRegion::new(tab_index, cx),
            focus: [
                focus_handle(tab_index + 1, cx),
                focus_handle(tab_index + 2, cx),
            ],
            frame: RunSettingsFrame {
                language: lang,
                debug: false,
                pause_on_failure: false,
                choices: None,
                scope: None,
                profiles: None,
                dut: None,
                target: lang.label("Simulation run", STAGE),
                bench: lang.label("Unavailable (no connected bench)", BENCH_UNAVAILABLE),
                confirm: None,
                message: None,
                saves: Arc::from([]),
            },
            choices: Rc::default(),
            generation: 0,
            _subscriptions: subs,
        };
        view.refresh(cx);
        view
    })
}
impl RunSettingsView {
    pub fn frame(&self) -> RunSettingsFrame {
        self.frame.clone()
    }
    pub fn services(&self) -> &RunServices {
        &self.services
    }
    pub fn document(&self) -> Option<DocumentId> {
        self.document
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        self.frame.language = lang;
        self.generation += 1;
        let generation = self.generation;
        let p = self.services.project.read(cx).state();
        let selection = self.services.navigator.read(cx).selection();
        let doc = self
            .document
            .and_then(|id| self.services.documents.read(cx).snapshot(id));
        let analysis = self
            .document
            .and_then(|id| self.services.analysis.read(cx).snapshot(id));
        let context = self.services.context.read(cx).snapshot();
        let connected = self
            .services
            .station
            .read(cx)
            .snapshot()
            .bench
            .connection
            .is_some();
        let selected = context.target;
        self.frame.target = if selected == Some(Target::Bench) {
            hbs_schema::language::StatusWord::BenchRun.label_with(lang.labels())
        } else {
            lang.label("Simulation run", STAGE)
        };
        self.frame.bench = if connected {
            lang.label("Bench connection", "벤치 연결")
        } else {
            lang.label("Unavailable (no connected bench)", BENCH_UNAVAILABLE)
        };
        self.frame.dut = context.dut.clone();
        self.set_confirm(cx);
        let task = cx.background_spawn(async move {
            choices(
                lang,
                &p,
                doc.as_deref(),
                analysis.as_deref(),
                selection.as_deref(),
            )
        });
        cx.spawn(async move |this, cx| {
            let (scopes, profiles) = task.await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                if !scopes
                    .iter()
                    .any(|c| c.scope.is_some() && c.scope == this.frame.scope)
                {
                    this.frame.scope = scopes.iter().find_map(|c| c.scope.clone());
                }
                this.frame.choices = Some(scopes.clone());
                this.frame.profiles = Some(profiles.clone());
                this.publish(
                    Choices {
                        lang,
                        scopes,
                        profiles,
                        generation,
                        selected: this.frame.scope.clone(),
                        debug: this.frame.debug,
                        pause_on_failure: this.frame.pause_on_failure,
                        dut: this.frame.dut.clone(),
                        selected_target: selected,
                        connected,
                    },
                    cx,
                );
                this.set_confirm(cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
    fn publish(&mut self, choices: Choices, cx: &mut Context<Self>) {
        self.choices = Rc::new(choices);
        self.tree
            .update(cx, |t, cx| t.set_source(self.choices.clone(), cx));
        cx.notify();
    }
    fn set_confirm(&mut self, cx: &Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        let state = if let Some(w) = &self.launch.read(cx).work {
            ConfirmState::Working(w.clone())
        } else if self.choices.generation != self.generation {
            ConfirmState::Working(WorkStep::Inputs)
        } else if let Some(id) = self.document
            && self.frame.scope.is_some()
        {
            match launch::authorized_target(
                self.services.station.read(cx),
                &self.services.context.read(cx).snapshot(),
            ) {
                Ok(_) => {
                    let inputs = self.services.analysis.read(cx).run_inputs(id);
                    // The documents [Save and run] writes are named beside it (FR-UXB-27).
                    self.frame.saves = match &inputs {
                        hbs_workspace::RunInputsState::Unavailable(
                            hbs_workspace::RunInputsReason::Unsaved(paths),
                        ) => paths.clone(),
                        _ => Arc::from([]),
                    };
                    launch::confirm_state(lang, inputs)
                }
                Err(RunPanelError::Unavailable(reason)) => {
                    ConfirmState::Unavailable(reason.text(crate::model_language(lang)).into())
                }
            }
        } else {
            ConfirmState::Unavailable(
                lang.label("No test scope selected", "고른 테스트 범위 없음")
                    .into(),
            )
        };
        self.frame.confirm = Some(state);
    }
    pub fn select_scope(
        &mut self,
        scope: RunScope,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let lang = self.appearance.read(cx).snapshot().language;
        if self.launch.read(cx).work.is_some() {
            return Err(error(crate::words(|lang| {
                lang.label("Preparing to start the run", "실행 시작을 준비하는 중")
            })));
        }
        if self.generation != self.choices.generation {
            return Err(error(crate::words(|lang| {
                lang.label("Searching", "찾는 중")
            })));
        }
        if !self
            .choices
            .scopes
            .iter()
            .any(|c| c.scope.as_ref() == Some(&scope) && c.availability == ActionState::Enabled)
        {
            return Err(error(crate::words(|lang| {
                lang.label("Scope unavailable", "고를 수 없는 범위")
            })));
        }
        if let Some(doc) = self.document {
            self.services.documents.update(cx, |docs, cx| {
                docs.select_debug_scope(doc, launch::debug_selection(&scope), cx)
            });
        }
        self.frame.scope = Some(scope.clone());
        self.publish(
            Choices {
                lang,
                selected: Some(scope),
                ..self.choices.as_ref().clone()
            },
            cx,
        );
        self.set_confirm(cx);
        Ok(())
    }
    pub fn select_dut(
        &mut self,
        profile: Arc<Path>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        if self.launch.read(cx).work.is_some() {
            return Err(error(crate::words(|lang| {
                lang.label("Preparing to start the run", "실행 시작을 준비하는 중")
            })));
        }
        if self.generation != self.choices.generation {
            return Err(error(crate::words(|lang| {
                lang.label("Searching", "찾는 중")
            })));
        }
        if !self.choices.profiles.contains(&profile) {
            return Err(error(crate::words(|lang| {
                lang.label(
                    "DUT profile outside this project",
                    "프로젝트에 없는 DUT 프로필",
                )
            })));
        }
        if self
            .services
            .runs
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .is_some_and(|r| r.phase != hbs_runs::Phase::Ended)
        {
            return Err(error(crate::words(|lang| {
                hbs_schema::language::StatusWord::Running.label_with(lang.labels())
            })));
        }
        let context = self.services.context.read(cx).snapshot();
        if context.dut.as_ref() != Some(&profile)
            && !self
                .services
                .station
                .read(cx)
                .snapshot()
                .bench
                .outgoing_wiring_confirmed()
        {
            return Err(error(crate::words(|lang| {
                lang.label(
                    "Outgoing wiring safety unconfirmed · Confirm the DUT change in the status bar",
                    "나가는 배선의 안전 미확인 · 상태 표시줄에서 DUT 변경을 확인하세요",
                )
            })));
        }
        self.services.context.update(cx, |s, cx| {
            s.set(
                Some(profile),
                context.bench.clone(),
                context.target.or(Some(Target::Simulation)),
                cx,
            )
        });
        Ok(())
    }
    pub fn select_target(
        &mut self,
        target: Target,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        if self.launch.read(cx).work.is_some()
            || self
                .services
                .runs
                .read(cx)
                .snapshot()
                .current
                .as_ref()
                .is_some_and(|r| r.phase != hbs_runs::Phase::Ended)
        {
            return Err(error(crate::words(|lang| {
                hbs_schema::language::StatusWord::Running.label_with(lang.labels())
            })));
        }
        let connected = self
            .services
            .station
            .read(cx)
            .snapshot()
            .bench
            .connection
            .is_some();
        if (target == Target::Bench) != connected {
            return Err(error(crate::words(|lang| {
                if connected {
                    lang.label(
                        "Close bench connection before simulation",
                        "시뮬레이션 전에 벤치 연결을 닫아야 함",
                    )
                } else {
                    lang.label("No connected bench", "연결된 벤치 없음")
                }
            })));
        }
        let current = self.services.context.read(cx).snapshot();
        self.services.context.update(cx, |s, cx| {
            s.set(current.dut.clone(), current.bench.clone(), Some(target), cx)
        });
        Ok(())
    }
    pub fn confirm(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        if self.generation != self.choices.generation {
            return Err(error(crate::words(|lang| {
                lang.label("Searching", "찾는 중")
            })));
        }
        let doc = self.document.ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label("No open test document", "열린 테스트 문서 없음")
            }))
        })?;
        let scope = self.frame.scope.clone().ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label("No scope selected", "고른 범위 없음")
            }))
        })?;
        self.frame.message = None;
        self.launch.update(cx, |l, cx| {
            l.confirm(
                doc,
                scope,
                self.frame.debug.then_some(self.frame.pause_on_failure),
                cx,
            )
        })
    }
    fn traverse_controls(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key == "escape" && modifiers == gpui::Modifiers::default() {
            self.launch
                .update(cx, |launch, cx| launch.dismiss_review(cx));
            cx.emit(RunSettingsEvent::Close);
            cx.stop_propagation();
            return;
        }
        if event.keystroke.key != "tab"
            || modifiers.control
            || modifiers.alt
            || modifiers.platform
            || modifiers.function
        {
            return;
        }
        let choices = self.tree.focus_handle(cx);
        let confirm = &self.focus[0];
        let close = &self.focus[1];
        let can_confirm = matches!(
            self.frame.confirm,
            Some(ConfirmState::Run | ConfirmState::SaveAndRun)
        );
        let next = if choices.is_focused(window) {
            if modifiers.shift || !can_confirm {
                close
            } else {
                confirm
            }
        } else if confirm.is_focused(window) {
            if modifiers.shift { &choices } else { close }
        } else if modifiers.shift && can_confirm {
            confirm
        } else {
            &choices
        };
        window.focus(next, cx);
        cx.stop_propagation();
    }
    fn tree_event(
        &mut self,
        _: &Entity<Tree>,
        e: &TreeEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lang = self.appearance.read(cx).snapshot().language;
        let TreeEvent::Activated { id } = e else {
            return;
        };
        let Some(i) = self.choices.position(id) else {
            return;
        };
        let result = if let Some(c) = self.choices.scopes.get(i) {
            match &c.scope {
                Some(scope) => self.select_scope(scope.clone(), cx),
                None => Err(error(crate::words(|lang| match &c.availability {
                    ActionState::Unavailable(r) => r.clone(),
                    _ => lang.label("Scope unavailable", "고를 수 없는 범위").into(),
                }))),
            }
        } else if let Some(p) = self.choices.profiles.get(i - self.choices.scopes.len()) {
            self.select_dut(p.clone(), cx)
        } else if i >= self.choices.scopes.len() + self.choices.profiles.len() + 2 {
            if self.launch.read(cx).work.is_some() {
                Err(error(crate::words(|lang| {
                    lang.label("Preparing run", "실행 준비 중")
                })))
            } else {
                if i == self.choices.scopes.len() + self.choices.profiles.len() + 2 {
                    self.frame.debug = !self.frame.debug;
                    if !self.frame.debug {
                        self.frame.pause_on_failure = false;
                    }
                } else {
                    self.frame.pause_on_failure = !self.frame.pause_on_failure;
                    if self.frame.pause_on_failure {
                        self.frame.debug = true;
                    }
                }
                self.publish(
                    Choices {
                        lang,
                        debug: self.frame.debug,
                        pause_on_failure: self.frame.pause_on_failure,
                        ..(*self.choices).clone()
                    },
                    cx,
                );
                Ok(())
            }
        } else {
            let target = if i == self.choices.scopes.len() + self.choices.profiles.len() {
                Target::Simulation
            } else {
                Target::Bench
            };
            self.select_target(target, cx)
        };
        if let Err(e) = result {
            let lang = self.appearance.read(cx).snapshot().language;
            self.frame.message = Some(e.text(lang).into());
            cx.notify();
        }
    }
}
impl EventEmitter<RunSettingsEvent> for RunSettingsView {}
impl Focusable for RunSettingsView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}
impl RunSettingsFrame {
    /// The words of the confirm button: the operation it runs (`Run`, `Save and run`), or why
    /// it cannot run in the form `쓸 수 없음(이유)`. While the operation works, or before the
    /// choices are known, the button is off and still names the operation; what it is doing
    /// is [`RunSettingsFrame::confirm_status`] beside it. A state word never names the button
    /// (ux.md 3: a button is an operation, a state word is a state).
    pub fn confirm_label(&self) -> String {
        let lang = self.language;
        match &self.confirm {
            Some(ConfirmState::SaveAndRun | ConfirmState::Working(WorkStep::Saving)) => {
                lang.label("Save and run", "저장하고 실행").into()
            }
            Some(ConfirmState::Unavailable(r)) => {
                hbs_ui::ui_format!(lang, "Unavailable ({r})", "쓸 수 없음({r})")
            }
            Some(ConfirmState::Run | ConfirmState::Working(_)) | None => {
                lang.label("Run", "실행").into()
            }
        }
    }

    /// The documents [Save and run] saves before it runs, beside the button (FR-UXB-27): the
    /// test, its imports and the DUT profile, whichever are unsaved. `None` when the button
    /// saves nothing.
    pub fn save_list(&self) -> Option<String> {
        let lang = self.language;
        if !matches!(
            self.confirm,
            Some(ConfirmState::SaveAndRun | ConfirmState::Working(WorkStep::Saving))
        ) || self.saves.is_empty()
        {
            return None;
        }
        let names = self
            .saves
            .iter()
            .map(|p| {
                p.file_name().map_or_else(
                    || p.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        Some(hbs_ui::ui_format!(
            lang,
            "Documents to save · {names}",
            "저장할 문서 · {names}"
        ))
    }

    /// What the confirm operation is doing, beside its button: the review it waits for, the
    /// state words `저장 중` and `세션 시작 중` (ux.md 3, from their declared pairs), or the
    /// message `찾는 중` while an answer has not come; `None` while it is not working.
    pub fn confirm_status(&self) -> Option<String> {
        let lang = self.language;
        let model = crate::model_language(lang);
        Some(match &self.confirm {
            Some(ConfirmState::Working(w)) => match w {
                WorkStep::Review => lang
                    .label("Review accepted lines", "수락한 변경 줄 확인")
                    .to_owned(),
                WorkStep::Saving => hbs_schema::language::StatusWord::Saving
                    .text(model)
                    .to_owned(),
                WorkStep::Analysis | WorkStep::Inputs => {
                    lang.label("Searching", "찾는 중").to_owned()
                }
                WorkStep::Session => hbs_schema::language::StatusWord::OpeningSession
                    .text(model)
                    .to_owned(),
            },
            None => lang.label("Searching", "찾는 중").to_owned(),
            Some(_) => return None,
        })
    }
}
impl Render for RunSettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.appearance.read(cx).snapshot().language;
        let style = self.appearance.read(cx).snapshot();
        if let Some(surface) = crate::review::surface(
            false,
            &self.launch,
            &self.appearance,
            &self.focus[0],
            &self.focus[1],
            cx,
        ) {
            return surface;
        }
        let weak = cx.weak_entity();
        let confirm = Button::new(
            "run-confirm",
            self.frame.confirm_label(),
            &self.focus[0],
            self.appearance.clone(),
        )
        .disabled(!matches!(
            self.frame.confirm,
            Some(ConfirmState::Run | ConfirmState::SaveAndRun)
        ))
        .on_activate(move |w, cx| {
            let _ = weak.update(cx, |v, cx| {
                if let Err(e) = v.confirm(w, cx) {
                    let lang = v.appearance.read(cx).snapshot().language;
                    v.frame.message = Some(e.text(lang).into());
                    cx.notify();
                }
            });
        });
        let weak = cx.weak_entity();
        let close = Button::new(
            "run-close",
            lang.label("Close", "닫기"),
            &self.focus[1],
            self.appearance.clone(),
        )
        .on_activate(move |_, cx| {
            let _ = weak.update(cx, |_, cx| cx.emit(RunSettingsEvent::Close));
        });
        let body =
            div()
                .on_key_down(cx.listener(Self::traverse_controls))
                .size_full()
                .min_h_0()
                .flex()
                .flex_col()
                .child(crate::label(
                    lang,
                    self.frame.target,
                    Icon::Info,
                    &self.appearance,
                ))
                .child(crate::label(
                    lang,
                    self.frame.bench,
                    Icon::Warning,
                    &self.appearance,
                ))
                .child(
                    self.frame
                        .dut
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| {
                            lang.label("No DUT profile selected", "DUT 프로필을 고르지 않음")
                                .into()
                        }),
                )
                .child(div().min_h_0().flex_1().child(self.tree.clone()))
                .children(
                    self.frame
                        .message
                        .clone()
                        .map(|text| crate::label(lang, text, Icon::Warning, &self.appearance)),
                )
                .child(
                    div()
                        .flex()
                        .child(confirm)
                        .child(close)
                        .children(self.frame.confirm_status().map(|status| {
                            crate::label(lang, status, Icon::Refresh, &self.appearance)
                        }))
                        .children(self.frame.save_list().map(hbs_ui::painted_text)),
                );
        self.region
            .element("run-settings", style, body)
            .size_full()
            .into_any_element()
    }
}

#[cfg(test)]
mod confirm_words {
    //! The confirm button's words while it works (S7-LANG2, ux.md 3 and 7.1): the button names
    //! its operation and the state word beside it is the declared pair.
    use super::*;
    use hbs_schema::language::{Language, StatusWord};

    fn frame(language: hbs_ui::UiLanguage, step: WorkStep) -> RunSettingsFrame {
        RunSettingsFrame {
            language,
            debug: false,
            pause_on_failure: false,
            choices: None,
            scope: None,
            profiles: None,
            dut: None,
            target: "",
            bench: "",
            confirm: Some(ConfirmState::Working(step)),
            message: None,
            saves: Arc::from([]),
        }
    }

    /// Catches a confirm button named `Saving` or `Opening session` (a state word) while it
    /// saves or opens a session, or a state beside it that is not its declared pair.
    #[test]
    fn the_button_names_its_operation_and_the_state_stands_beside_it() {
        for (kit, language) in [
            (hbs_ui::UiLanguage::English, Language::English),
            (hbs_ui::UiLanguage::Korean, Language::Korean),
        ] {
            for (step, operation, state) in [
                (
                    WorkStep::Saving,
                    kit.label("Save and run", "저장하고 실행"),
                    StatusWord::Saving,
                ),
                (
                    WorkStep::Session,
                    kit.label("Run", "실행"),
                    StatusWord::OpeningSession,
                ),
            ] {
                let words = frame(kit, step);
                assert_eq!(words.confirm_label(), operation);
                assert_ne!(words.confirm_label(), state.text(language));
                assert_eq!(
                    words.confirm_status().as_deref(),
                    Some(state.text(language))
                );
            }
        }
    }
}

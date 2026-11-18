//! Fake specimen. Built by gate, opened only by the user.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod support;
use gpui::{
    Bounds, Context, Entity, FocusHandle, Render, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_doc::{Column, Edit};
use hbs_project::{
    inspection::InspectionService,
    selection::SelectionTarget,
    service::{DocumentCommand, Project},
    workspace::Workspace,
};
use hbs_ui::{
    Button, TruncatedLabel, UiAppearance, focus_handle, focus_scope, install_text_input_keymap,
};
use hbs_view_problems::ProblemsPanel;
use std::{
    cell::Cell,
    path::PathBuf,
    process::ExitCode,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

const TITLE: &str = "가짜 자료 · 검사 패널 개발용 견본";
struct Specimen {
    panel: Entity<ProblemsPanel>,
    workspace: Entity<Workspace>,
    inspections: Entity<InspectionService>,
    scenario: Arc<AtomicUsize>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    buttons: [FocusHandle; 3],
    error: String,
    selection: String,
}
impl Specimen {
    fn new(
        root: PathBuf,
        backend: support::Backend,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let scenario = backend.scenario.clone();
        let workspace = cx.new(|_| Workspace::default());
        let project = cx.new(|cx| Project::new(root.clone(), cx));
        let selection = project.read(cx).selection().clone();
        cx.observe(&selection, |this, selection, cx| {
            this.selection = selection.read(cx).selection().map_or_else(
                || "공유 선택 없음".into(),
                |selected| {
                    let position = match selected.target {
                        SelectionTarget::Row(row) => this
                            .workspace
                            .read(cx)
                            .visible()
                            .and_then(|d| d.read(cx).snapshot().document.row(row))
                            .map_or_else(|| "행 없음".into(), |row| format!("줄 {}", row.line)),
                        target => format!("{target:?}"),
                    };
                    format!(
                        "공유 선택: {position} · {} · {:?}",
                        selected.stamp.revision(),
                        selected.presence
                    )
                },
            );
            cx.notify();
        })
        .detach();
        let catalog = fake_catalog();
        let error = match catalog {
            Ok(catalog) => {
                project.update(cx, |p, cx| p.set_catalog(Some(Arc::new(catalog)), cx));
                String::new()
            }
            Err(error) => format!("가짜 지식 준비 실패: {error}"),
        };
        workspace.update(cx, |w, cx| w.set_project(Some(project), cx));
        let inspections = cx.new(|cx| InspectionService::with_backend(Arc::new(backend), cx));
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let panel = cx.new(|cx| {
            ProblemsPanel::for_fixture(
                workspace.clone(),
                appearance.clone(),
                inspections.clone(),
                window,
                cx,
            )
        });
        let open = workspace.update(cx, |w, cx| w.open_path(root.join("fake.csv"), cx));
        cx.spawn(async move |this, cx| {
            if let Err(error) = open.await {
                let _ = this.update(cx, |s, cx| {
                    s.error = error.to_string();
                    cx.notify();
                });
            }
        })
        .detach();
        Self {
            panel,
            workspace,
            inspections,
            scenario,
            appearance,
            focus: cx.focus_handle(),
            buttons: [
                focus_handle(0, cx),
                focus_handle(1, cx),
                focus_handle(2, cx),
            ],
            error,
            selection: "공유 선택 없음".into(),
        }
    }
    fn edit(&mut self, reload: bool, cx: &mut Context<Self>) {
        let Some(document) = self.workspace.read(cx).visible().cloned() else {
            return;
        };
        let snapshot = document.read(cx).snapshot();
        let Some(row) = snapshot.document.rows().first() else {
            return;
        };
        let command = if reload {
            DocumentCommand::Reload
        } else {
            DocumentCommand::Edit {
                base: Some(snapshot.stamp.clone()),
                edits: vec![Edit::SetCell {
                    row: row.id,
                    column: Column::Description,
                    value: "fake changed".into(),
                }],
            }
        };
        let operation = document.read(cx).submit(command);
        cx.spawn(async move |this, cx| {
            let result = operation.await;
            let _ = this.update(cx, |s, cx| {
                s.error = format!("가짜 문서 조작: {result:?}");
                cx.notify();
            });
        })
        .detach();
    }
}

fn fake_catalog() -> Result<Catalog, hbs_catalog::InvalidContractId> {
    let mut command = Command::new("FakeWait", Evidence::unverified(ContractId::new("HC-159")?));
    command.kind = Knowledge::unverified(CommandKind::Wait, ContractId::new("HC-154")?);
    Ok(Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![command],
    ))
}
impl Render for Specimen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let edit = owner.clone();
        let reload = owner.clone();
        let index = self.scenario.load(Ordering::Relaxed);
        focus_scope("specimen",&self.focus,self.appearance.read(cx).snapshot()).size_full().flex().flex_col()
            .child(div().flex().flex_shrink_0()
                .child(Button::new("scenario",support::NAMES[index],&self.buttons[0],self.appearance.clone()).on_activate(move |_,cx| { let _ = owner.update(cx, |s,cx| {
                    s.scenario.store((s.scenario.load(Ordering::Relaxed)+1)%support::NAMES.len(),Ordering::Relaxed);
                    if let Some(d) = s.workspace.read(cx).visible() { let id = d.read(cx).snapshot().stamp.document_id().clone(); s.inspections.update(cx,|s,cx| s.refresh(&id,cx)); }
                    cx.notify();
                }); }))
                .child(Button::new("fake-edit","가짜 문서 편집",&self.buttons[1],self.appearance.clone()).on_activate(move |_,cx| { let _ = edit.update(cx,|s,cx| s.edit(false,cx)); }))
                .child(Button::new("fake-reload","가짜 문서 다시 읽기",&self.buttons[2],self.appearance.clone()).on_activate(move |_,cx| { let _ = reload.update(cx,|s,cx| s.edit(true,cx)); })))
            .child(div().flex_shrink_0().child("시나리오 선택 뒤 ‘hilbench 검사’. 모호한 오류를 고른 뒤 후보를 선택. 모든 자료는 가짜입니다."))
            .child(div().flex_1().min_h_0().child(self.panel.clone()))
            .child(TruncatedLabel::new("sample-selection", self.selection.clone(), self.appearance.clone()))
            .child(div().flex_shrink_0().child(self.error.clone()))
    }
}

fn main() -> ExitCode {
    let (root, backend) = match support::prepare() {
        Ok(v) => v,
        Err(error) => {
            eprintln!("specimen: {error}");
            return ExitCode::FAILURE;
        }
    };
    let failed = Rc::new(Cell::new(false));
    let failure = failed.clone();
    gpui_platform::application().run(move |cx| {
        if let Err(error) = install_text_input_keymap(cx) {
            eprintln!("specimen: {error}");
            failure.set(true);
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        if let Err(error) = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1300.), px(800.)),
                    cx,
                ))),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title(TITLE);
                cx.new(|cx| Specimen::new(root, backend, window, cx))
            },
        ) {
            eprintln!("specimen: {error:#}");
            failure.set(true);
            cx.quit();
        }
    });
    if failed.get() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

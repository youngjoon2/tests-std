//! First-launch actions and the setup page use the same workspace and engine as the editor.
use super::Assembly;
use crate::NoticeLevel;
use gpui::{AppContext, Context, Entity, PathPromptOptions};
use hbs_view_bench::{BenchEditorServices, BenchSetupWizard, SetupWizardEvent};
use hbs_view_dut::{NewProjectEvent, NewProjectWizard};
use hbs_view_welcome::{WelcomeAction, WelcomeView};
use hbs_workspace::{NavTarget, Target};
use std::{path::Path, sync::Arc};
impl Assembly {
    pub fn welcome_view(&self) -> Option<Entity<WelcomeView>> {
        self.parts.welcome.borrow().clone()
    }
    fn workspace_available(&mut self, cx: &mut Context<Self>) -> bool {
        if self.welcome_busy(cx) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Unavailable (bench connected or run in progress)",
                        "쓸 수 없음(벤치 연결 또는 실행 중)",
                    )
                },
                cx,
            );
            return false;
        }
        true
    }
    pub(super) fn welcome_action(&mut self, action: WelcomeAction, cx: &mut Context<Self>) {
        if action == WelcomeAction::OpenFolder {
            self.choose_folder(cx);
            return;
        }
        if !self.workspace_available(cx) {
            return;
        }
        // The OS window shows the prompt as given, so it is chosen in the window's language
        // when the window opens.
        let prompt = match action {
            WelcomeAction::OpenExample => hbs_ui::UiPhrase::new(
                "Choose a folder for the new example project",
                "새 예제 프로젝트를 만들 폴더 선택",
            ),
            WelcomeAction::NewProject => hbs_ui::UiPhrase::new(
                "Choose the folder to make the new project in",
                "새 프로젝트를 만들 폴더 선택",
            ),
            _ => hbs_ui::UiPhrase::new(
                "Choose a folder for the bench settings file",
                "벤치 설정 파일을 만들 폴더 선택",
            ),
        }
        .text(self.parts.look().language);
        let response = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            let response = match response.await {
                Ok(s) => s.map_err(|e| e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            let path = match response {
                Ok(Some(paths)) => paths.into_iter().next(),
                Ok(None) => None,
                Err(e) => {
                    let _ = this.update(cx, |this, cx| this.notice(NoticeLevel::Error, e, cx));
                    return;
                }
            };
            let Some(path) = path else {
                return;
            };
            if action == WelcomeAction::SetUpBench {
                let _ = this.update(cx, |this, cx| this.setup_at(&path, cx));
                return;
            }
            if action == WelcomeAction::NewProject {
                let _ = this.update(cx, |this, cx| this.new_project_at(&path, cx));
                return;
            }
            // A run or a bench connection that began while the folder was chosen: nothing is
            // written (FR-UXA-38 (b)).
            if !this
                .update(cx, |this, cx| this.workspace_available(cx))
                .unwrap_or(false)
            {
                return;
            }
            let result = cx
                .background_executor()
                .spawn(async move { hbs_workspace::create_welcome_example(&path) })
                .await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(p) => {
                    if let Err((level, why)) = this.open_example_project(&p, cx) {
                        this.translated_notice(
                            level,
                            move |lang| lang.select(why.en.as_str(), why.ko.as_str()).to_owned(),
                            cx,
                        );
                    }
                }
                Err(why) => this.translated_notice(
                    NoticeLevel::Error,
                    |lang| why.text(crate::text::model_language(lang)).to_owned(),
                    cx,
                ),
            });
        })
        .detach();
    }
    /// Why the welcome page's actions do not change the workspace now, in both languages
    /// (`welcome_busy`, the words of its notice): the AI operations `open_example` and
    /// `new_project` give the same (contract 59, 3.2).
    pub(super) fn example_reason(&self, cx: &gpui::App) -> Option<hbs_assist::operate::Words> {
        self.welcome_busy(cx).then(|| {
            super::operate::phrase(
                "bench connected or run in progress",
                "벤치 연결 또는 실행 중",
            )
        })
    }
    /// Opens the example made at `p` (FR-UXA-38): its folder, its DUT profile with the
    /// simulation as the target, and its document. One made while a run or a bench connection
    /// began is there and not opened, and the words say so.
    pub(super) fn open_example_project(
        &mut self,
        p: &hbs_workspace::ExampleProject,
        cx: &mut Context<Self>,
    ) -> Result<(), (NoticeLevel, hbs_assist::operate::Words)> {
        if self.welcome_busy(cx) {
            let root = p.root.display().to_string();
            return Err((
                NoticeLevel::Warning,
                super::operate::render(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Example project created at {root} and not opened: Unavailable (bench connected or run in progress)",
                        "예제 프로젝트를 {root}에 만들었고 열지 않음: 쓸 수 없음(벤치 연결 또는 실행 중)"
                    )
                }),
            ));
        }
        if let Err(e) = self.open_folder(&p.root, cx) {
            return Err((
                NoticeLevel::Error,
                super::operate::render(|lang| {
                    crate::text::folder_refused_text_in(lang, &p.root, &e)
                }),
            ));
        }
        let profile = p.profile.clone();
        self.models.context.update(cx, |c, cx| {
            c.set(Some(profile.into()), None, Some(Target::Simulation), cx)
        });
        self.open_document(&p.document, NavTarget::Start, cx);
        self.start_guide(&p.document, cx);
        Ok(())
    }
    /// The new project wizard (FX-NEWPRJ, FR-GAP-3) with `folder` in its folder field. Nothing is
    /// written until its last step; a project it made is opened at once: the folder, its DUT
    /// profile with the simulation as the target, and its start test. The wizard, or `None`
    /// when it did not open (a notice says why).
    pub(super) fn new_project_at(
        &mut self,
        folder: &Path,
        cx: &mut Context<Self>,
    ) -> Option<Entity<NewProjectWizard>> {
        if !self.workspace_available(cx) {
            return None;
        }
        let Some(registries) = self.models.registries().cloned() else {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| lang.label("Unavailable (no registry)", "쓸 수 없음(레지스트리 없음)"),
                cx,
            );
            return None;
        };
        let id = hbs_shell::DialogId::new("hbstudio.new_project")?;
        let look = self.main_appearance.clone()?;
        let folder = folder.to_path_buf();
        let result = self.in_main_window(cx, |shell, w, cx| {
            let view = cx.new(|cx| NewProjectWizard::new(registries, &folder, look, w, cx));
            shell
                .update(cx, |s, cx| s.open_dialog(id.clone(), view.clone(), w, cx))
                .map(|_| view)
        });
        match result {
            Some(Ok(v)) => {
                cx.subscribe(&v, move |this, _, e: &NewProjectEvent, cx| {
                    let closed = this.in_main_window(cx, |s, w, cx| {
                        s.update(cx, |s, cx| s.close_dialog(&id, w, cx))
                    });
                    if let Some(Err(e)) = closed {
                        this.error_notice(NoticeLevel::Warning, &e, cx);
                    }
                    if let NewProjectEvent::Created(made) = e {
                        this.open_new_project(made, cx);
                    }
                })
                .detach();
                Some(v)
            }
            Some(Err(e)) => {
                self.error_notice(NoticeLevel::Error, &e, cx);
                None
            }
            None => None,
        }
    }
    /// Opens a project the wizard made, as the example is opened: its folder, its DUT profile
    /// with the simulation as the target, and its start test. A run or a bench connection that
    /// began while it was written leaves it there, not opened, and the notice says so.
    fn open_new_project(&mut self, made: &hbs_workspace::CreatedProject, cx: &mut Context<Self>) {
        if self.welcome_busy(cx) {
            let root = made.root.clone();
            self.translated_notice(
                NoticeLevel::Warning,
                move |lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Project created at {} and not opened: Unavailable (bench connected or run in progress)",
                        "프로젝트를 {}에 만들었고 열지 않음: 쓸 수 없음(벤치 연결 또는 실행 중)",
                        root.display()
                    )
                },
                cx,
            );
            return;
        }
        if let Err(e) = self.open_folder(&made.root, cx) {
            let root = made.root.clone();
            self.translated_notice(
                NoticeLevel::Error,
                move |lang| crate::text::folder_refused_text_in(lang, &root, &e),
                cx,
            );
            return;
        }
        let profile = made.profile.clone();
        self.models.context.update(cx, |c, cx| {
            c.set(Some(profile.into()), None, Some(Target::Simulation), cx)
        });
        self.open_document(&made.test, NavTarget::Start, cx);
    }
    pub(super) fn setup_at(&mut self, path: &Path, cx: &mut Context<Self>) {
        if !self.workspace_available(cx) {
            return;
        }
        let Some(registries) = self.models.registries().cloned() else {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| lang.label("Unavailable (no registry)", "쓸 수 없음(레지스트리 없음)"),
                cx,
            );
            return;
        };
        if let Err(e) = self.open_folder(path, cx) {
            self.translated_notice(
                NoticeLevel::Error,
                |lang| crate::text::folder_refused_text_in(lang, path, &e),
                cx,
            );
            return;
        }
        let Some(id) = hbs_shell::DialogId::new("hbstudio.setup") else {
            return;
        };
        let Some(look) = self.main_appearance.clone() else {
            return;
        };
        let services = BenchEditorServices {
            documents: self.models.documents.clone(),
            registries,
            station: self.models.station.clone(),
        };
        let folder: Arc<Path> = Arc::from(path);
        let result = self.in_main_window(cx, |shell, w, cx| {
            let view = cx.new(|cx| BenchSetupWizard::new(services, folder, look, w, cx));
            shell
                .update(cx, |s, cx| s.open_dialog(id.clone(), view.clone(), w, cx))
                .map(|_| view)
        });
        match result {
            Some(Ok(v)) => cx
                .subscribe(&v, move |this, _, e: &SetupWizardEvent, cx| {
                    let closed = this.in_main_window(cx, |s, w, cx| {
                        s.update(cx, |s, cx| s.close_dialog(&id, w, cx))
                    });
                    if let Some(Err(e)) = closed {
                        this.error_notice(NoticeLevel::Warning, &e, cx);
                        return;
                    }
                    if let SetupWizardEvent::Saved { dut, bench } = e {
                        this.models.context.update(cx, |c, cx| {
                            c.set(
                                Some(dut.clone().into()),
                                Some(bench.clone().into()),
                                Some(Target::Bench),
                                cx,
                            )
                        });
                        this.open_document(bench, NavTarget::Start, cx);
                    }
                })
                .detach(),
            Some(Err(e)) => self.error_notice(NoticeLevel::Error, &e, cx),
            None => (),
        }
    }
}

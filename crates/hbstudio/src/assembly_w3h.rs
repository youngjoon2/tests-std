//! Package UXR-W3H (contract change UXR-C4, ADR 0072 decision 1, `ux.md` 2.3): the bench setup
//! wizard as one flow, through the assembly.
//!
//! - The wizard is the shell's dialog `hbstudio.setup`, of a new bench or of a device added to
//!   the bench and DUT profile the status bar chose (`벤치: 장비 더하기…`).
//! - The shell shows one overlay at a time (`hbs_shell.md` 46.6): the close question and the
//!   pack manager's allow flow take the wizard's place while they are answered, and the wizard
//!   comes back as it was. Nothing of it is lost while it is away.
//! - [Place in project] goes through the pack manager's request (`pack.manage` `template`), the
//!   answer back to the wizard's row. [Allow…] opens the pack manager's own allow flow: the
//!   folder inspected, the pack id typed by the person, the confirmation answered by the person.
//! - The end screen's [Choose as bench], [Run preflight] and the conformance test close the
//!   wizard and do what the status bar, the bench panel and the pack manager do. Nothing is
//!   placed, allowed, chosen, checked or armed without a person's press.
use super::Assembly;
use super::register::Fixed;
use crate::{NextAction, NoticeLevel};
use gpui::{App, AppContext, Context, Entity, Subscription, WeakEntity};
use hbs_schema::human_text;
use hbs_shell::{Availability, OneLine};
use hbs_ui::UiPhrase;
use hbs_view_bench::{
    AddDeviceRefusal, BenchEditor, BenchEditorServices, BenchPageChoice, BenchSetupWizard,
    SetupMode, SetupWizardEvent,
};
use hbs_workspace::DocumentId;
use std::{path::Path, sync::Arc};

/// `벤치: 장비 더하기…`: the setup wizard's add branch over the chosen bench and DUT profile.
pub(super) const ADD_DEVICE: &str = "hbstudio.bench.add_device";
/// The commands of this file, registered after those of package UXR-W3N.
pub(super) const COMMANDS: [(&str, UiPhrase); 1] = [(
    ADD_DEVICE,
    UiPhrase::new("Bench: Add device…", "벤치: 장비 더하기…"),
)];
/// The shell's dialog id of the setup wizard.
const SETUP_DIALOG: &str = "hbstudio.setup";
/// The id of the question of a close that would discard roles or values.
pub(super) const CLOSE_PROMPT: &str = "hbstudio.setup.close";

/// The wizard while it lives: its view, whether the shell shows it, and its events.
pub(super) struct SetupDialog {
    pub(super) view: Entity<BenchSetupWizard>,
    /// The close question or the pack manager's allow flow has its place.
    hidden: bool,
    /// Off the layer for the question of [Choose as bench]'s wiring change: back once it is
    /// answered.
    choosing: bool,
    _events: [Subscription; 2],
}

/// Why a device cannot be added to a bench now, and the next action that fixes it when a choice
/// does (`ux.md` 2.3): no bench file or DUT profile chosen, a bench connected or a run in
/// progress. The target is the bench the status bar chose, so from the page of another bench
/// file (`page`) nothing is added: the reason names the chosen one (package UXR-T2).
fn add_refusal(models: &super::Models, page: Option<&Path>, cx: &App) -> Option<AddDeviceRefusal> {
    let context = models.context.read(cx).snapshot();
    let busy = models
        .station
        .read(cx)
        .snapshot()
        .bench
        .connection
        .is_some()
        || models
            .runs
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .is_some_and(|r| r.phase != hbs_runs::Phase::Ended);
    let unchosen = |next| {
        let why = human_text!(
            "choose the bench file and the DUT profile first",
            "벤치 파일과 DUT 프로필을 먼저 고르세요"
        );
        (why, Some(next))
    };
    let (why, next) = match (&context.bench, page) {
        (None, _) => unchosen(BenchPageChoice::BenchFile),
        (Some(chosen), Some(page)) if chosen.as_ref() != page => {
            // Two benches of one file name are told apart by their folders.
            let name = if chosen.file_name() == page.file_name() {
                chosen.display().to_string()
            } else {
                crate::next_action::file_name(chosen)
            };
            let why = human_text!(
                "not the chosen bench · chosen bench {name}",
                "고른 벤치가 아님 · 고른 벤치 {name}"
            );
            (why, Some(BenchPageChoice::BenchFile))
        }
        (Some(_), _) if context.dut.is_none() => unchosen(BenchPageChoice::DutProfile),
        (Some(_), _) if busy => (
            human_text!(
                "bench connected or run in progress",
                "벤치 연결 또는 실행 중"
            ),
            None,
        ),
        (Some(_), _) if models.registries().is_none() => {
            (human_text!("no registry", "레지스트리 없음"), None)
        }
        (Some(_), _) => return None,
    };
    Some(AddDeviceRefusal { why, next })
}

/// The next action of a page's choice.
fn choice_action(choice: BenchPageChoice) -> NextAction {
    match choice {
        BenchPageChoice::BenchFile => NextAction::PickBenchFile,
        BenchPageChoice::DutProfile => NextAction::PickDutProfile,
    }
}

/// Whether a command of this file can run now, with the reason; `None` for another id.
pub(super) fn availability(
    id: &str,
    models: &super::Models,
    fixed: &Fixed,
    cx: &App,
) -> Option<Availability> {
    if id != ADD_DEVICE {
        return None;
    }
    Some(match add_refusal(models, None, cx) {
        None => Availability::Available,
        Some(refusal) => Availability::Unavailable(
            OneLine::bilingual_shared(refusal.why.english.into(), refusal.why.korean.into())
                .unwrap_or_else(|| fixed.pending.clone()),
        ),
    })
}

impl Assembly {
    /// The bench setup wizard while it lives, shown or waiting behind the close question or
    /// the allow flow.
    pub fn setup_wizard(&self) -> Option<Entity<BenchSetupWizard>> {
        self.setup.as_ref().map(|s| s.view.clone())
    }
    /// The next action of `벤치: 장비 더하기…` while it is off, for the notice of its key or its
    /// menu entry (`ux.md` 2.3): the window of the choice that is missing. `None` for another
    /// command or a reason without one.
    pub(super) fn add_device_next_action(&self, id: &str, cx: &App) -> Option<NextAction> {
        let refusal = (id == ADD_DEVICE)
            .then(|| add_refusal(&self.models, None, cx))
            .flatten()?;
        refusal.next.map(choice_action)
    }
    /// A device that cannot be added now, with the choice that fixes it.
    fn add_refused(&mut self, refusal: AddDeviceRefusal, cx: &mut Context<Self>) {
        let AddDeviceRefusal { why, next } = refusal;
        self.acting_notice(
            NoticeLevel::Warning,
            |lang| {
                let why = lang.select(&why.english, &why.korean);
                hbs_ui::ui_format!(lang, "Unavailable ({why})", "쓸 수 없음({why})")
            },
            next.map(choice_action),
            cx,
        );
    }
    /// A bench page was made: it is told whether a device can be added to its file now and
    /// after every change ([`Self::refresh_bench_pages`]).
    pub(super) fn bench_page_made(&mut self, page: WeakEntity<BenchEditor>, cx: &mut App) {
        self.bench_pages.push(page);
        self.refresh_bench_pages(cx);
    }
    /// What each bench page's [Add device…] can do now: the status bar's choices, the bench's
    /// connection or the run changed.
    pub(super) fn refresh_bench_pages(&mut self, cx: &mut App) {
        self.bench_pages.retain(|page| page.upgrade().is_some());
        for page in &self.bench_pages {
            let Some(page) = page.upgrade() else { continue };
            let document = page.read(cx).document();
            let Some(path) = self.document_path(document, cx) else {
                continue;
            };
            let state = add_refusal(&self.models, Some(path.as_ref()), cx).map_or(Ok(()), Err);
            page.update(cx, |page, cx| page.set_add_device(state, cx));
        }
    }
    fn document_path(&self, document: DocumentId, cx: &App) -> Option<Arc<Path>> {
        let documents = self.models.documents.read(cx);
        documents.snapshot(document).map(|d| d.path.clone())
    }
    /// A bench page's [Add device…] (`ux.md` 2.3): the command, only while the page's file is
    /// the bench the status bar chose. Nothing is chosen for the person.
    pub(super) fn page_add_device(&mut self, document: DocumentId, cx: &mut Context<Self>) {
        let Some(path) = self.document_path(document, cx) else {
            return;
        };
        match add_refusal(&self.models, Some(path.as_ref()), cx) {
            None => self.run_entry(ADD_DEVICE, cx),
            Some(refusal) => self.add_refused(refusal, cx),
        }
    }
    /// A bench page's next action beside an off [Add device…]: the choice's window.
    pub(super) fn page_choose(&mut self, choice: BenchPageChoice, cx: &mut Context<Self>) {
        self.next_action(&choice_action(choice), cx);
    }
    /// Runs a command of this file; `false` for another id.
    pub(super) fn w3h_command(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        if id != ADD_DEVICE {
            return false;
        }
        if let Some(refusal) = add_refusal(&self.models, None, cx) {
            self.add_refused(refusal, cx);
            return true;
        }
        let context = self.models.context.read(cx).snapshot();
        let (Some(dut), Some(bench)) = (context.dut.clone(), context.bench.clone()) else {
            return true;
        };
        let folder = super::folder_root(&self.models.project.read(cx).state())
            .cloned()
            .or_else(|| bench.parent().map(Arc::from));
        if let Some(folder) = folder {
            let mode = SetupMode::Add {
                dut: Arc::from(dut.as_ref()),
                bench: Arc::from(bench.as_ref()),
            };
            // The command runs inside the main window's update: the dialog opens right after
            // it, as the bench panel's [Bench setup] does by its event.
            cx.spawn(async move |this, cx| {
                let _ = this.update(cx, |this, cx| this.open_setup(mode, &folder, cx));
            })
            .detach();
        }
        true
    }

    /// The wizard of `mode` over the project folder `folder` on the shell's dialog layer. A
    /// wizard that waits behind the close question or the allow flow comes back instead.
    pub(super) fn open_setup(&mut self, mode: SetupMode, folder: &Path, cx: &mut Context<Self>) {
        if let Some(setup) = &self.setup {
            // A wizard that waits off the layer is never replaced: it comes back, and one of
            // another branch says to close it first (its close asks before anything is lost).
            let other = setup.view.read(cx).mode() != &mode;
            if setup.hidden {
                self.show_setup(cx);
            }
            if other {
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        lang.label(
                            "Unavailable (close the open bench setup first)",
                            "쓸 수 없음(열려 있는 벤치 설정을 먼저 닫아야 함)",
                        )
                    },
                    cx,
                );
            }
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
        let (Some(look), Some(id)) = (
            self.main_appearance.clone(),
            hbs_shell::DialogId::new(SETUP_DIALOG),
        ) else {
            return;
        };
        let services = BenchEditorServices {
            documents: self.models.documents.clone(),
            registries,
            station: self.models.station.clone(),
        };
        let folder: Arc<Path> = Arc::from(folder);
        let result = self.in_main_window(cx, |shell, w, cx| {
            let view =
                cx.new(|cx| BenchSetupWizard::with_mode(services, folder, mode, look, w, cx));
            shell
                .update(cx, |s, cx| s.open_dialog(id.clone(), view.clone(), w, cx))
                .map(|_| view)
        });
        match result {
            Some(Ok(view)) => {
                let events = cx.subscribe(&view, |this, _, e: &SetupWizardEvent, cx| {
                    this.setup_event(e.clone(), cx)
                });
                // The end screen's preflight follows the status bar's choice of the bench.
                let chosen = self.models.context.read(cx).snapshot().bench.clone();
                view.update(cx, |w, cx| w.set_chosen_bench(chosen, cx));
                let choices = cx.subscribe(
                    &self.models.context,
                    |this, _, e: &hbs_workspace::ContextEvent, cx| {
                        let hbs_workspace::ContextEvent::Changed(snapshot) = e;
                        if let Some(setup) = &this.setup {
                            let bench = snapshot.bench.clone();
                            setup.view.update(cx, |w, cx| w.set_chosen_bench(bench, cx));
                        }
                    },
                );
                self.setup = Some(SetupDialog {
                    view,
                    hidden: false,
                    choosing: false,
                    _events: [events, choices],
                });
            }
            Some(Err(e)) => self.error_notice(NoticeLevel::Error, &e, cx),
            None => (),
        }
    }

    /// The wizard back on the dialog layer, as it was.
    fn show_setup(&mut self, cx: &mut Context<Self>) {
        let Some(setup) = self.setup.as_mut().filter(|s| s.hidden) else {
            return;
        };
        let (view, Some(id)) = (setup.view.clone(), hbs_shell::DialogId::new(SETUP_DIALOG)) else {
            return;
        };
        let shown = self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.open_dialog(id, view, w, cx))
        });
        match shown {
            Some(Ok(())) => {
                if let Some(setup) = self.setup.as_mut() {
                    setup.hidden = false;
                }
            }
            Some(Err(e)) => self.error_notice(NoticeLevel::Warning, &e, cx),
            None => (),
        }
    }

    /// Takes the wizard off the dialog layer and keeps it.
    fn hide_setup(&mut self, cx: &mut Context<Self>) {
        let Some(id) = hbs_shell::DialogId::new(SETUP_DIALOG) else {
            return;
        };
        if self.setup.as_ref().is_none_or(|s| s.hidden) {
            return;
        }
        let closed = self.in_main_window(cx, |s, w, cx| {
            s.update(cx, |s, cx| s.close_dialog(&id, w, cx))
        });
        if let Some(Err(e)) = closed {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
        if let Some(setup) = self.setup.as_mut() {
            setup.hidden = true;
        }
    }

    /// Closes the wizard: it is gone.
    fn close_setup(&mut self, cx: &mut Context<Self>) {
        self.hide_setup(cx);
        self.setup = None;
    }

    fn setup_event(&mut self, event: SetupWizardEvent, cx: &mut Context<Self>) {
        match event {
            SetupWizardEvent::Cancel => self.close_setup(cx),
            SetupWizardEvent::AskClose { roles } => self.ask_close(roles, cx),
            // The end screen stays: the person chooses what comes next.
            SetupWizardEvent::Saved { .. } => {}
            SetupWizardEvent::PlaceTemplate { folder } => self.place_template(folder, cx),
            SetupWizardEvent::Allow { folder } => self.allow_pack(folder, cx),
            // Both files in one change under the one wiring confirmation; the wizard steps off
            // the layer for that question and comes back, its preflight then of this bench.
            SetupWizardEvent::ChooseBench { dut, bench } => {
                self.hide_setup(cx);
                let asked = self.change_dut_and_bench(Arc::from(dut), Arc::from(bench), cx)
                    && self.bench_change_waits();
                match self.setup.as_mut() {
                    Some(setup) if asked => setup.choosing = true,
                    _ => self.show_setup(cx),
                }
            }
            // Only the saved bench, chosen: never another (the wizard's button is off until then).
            SetupWizardEvent::Preflight => {
                let saved = self
                    .setup
                    .as_ref()
                    .and_then(|s| s.view.read(cx).saved_bench().map(Path::to_path_buf));
                let chosen = self.models.context.read(cx).snapshot().bench.clone();
                if saved.is_none() || saved.as_deref() != chosen.as_deref() {
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            lang.label(
                                "Run preflight · Unavailable (the saved bench is not chosen)",
                                "사전 점검 시작 · 쓸 수 없음(저장한 벤치를 고르지 않음)",
                            )
                        },
                        cx,
                    );
                    return;
                }
                self.close_setup(cx);
                self.bench_command(hbs_view_bench::BenchAction::Preflight, cx);
            }
            SetupWizardEvent::OpenPackManager { pack: _ } => {
                let saved = self.setup.as_ref().is_some_and(|s| s.view.read(cx).saved());
                if saved {
                    self.close_setup(cx);
                } else {
                    self.hide_setup(cx);
                }
                self.show_packs(cx);
            }
        }
    }

    /// The close question (`ux.md` 2.3 「닫기」): [Cancel] first and on Escape; [Close] discards.
    fn ask_close(&mut self, roles: usize, cx: &mut Context<Self>) {
        let body = hbs_schema::language::LocalizedText::render(|lang| match roles {
            1 => lang
                .label(
                    "1 applied role and the typed values are discarded",
                    "적용한 역할 1개와 입력한 값을 버림",
                )
                .to_owned(),
            n => hbs_schema::human_format!(
                lang,
                "Applied roles {} and the typed values are discarded",
                "적용한 역할 {}개와 입력한 값을 버림",
                n
            ),
        });
        let spec = hbs_ui::modal::ModalSpec::bilingual(
            ["Close bench setup".into(), "벤치 설정을 닫음".into()],
            [body.english.into(), body.korean.into()],
            None,
            vec![
                ["Cancel".into(), "취소".into()],
                ["Close".into(), "닫기".into()],
            ],
            0,
            0,
        );
        let spec = match spec {
            Ok(spec) => spec,
            Err(e) => {
                let text = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                    .map(|lang| e.text_in(lang).to_owned());
                self.translated_notice(
                    NoticeLevel::Warning,
                    move |lang| lang.select(&text[0], &text[1]).clone(),
                    cx,
                );
                return;
            }
        };
        self.hide_setup(cx);
        let opened = self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.open_prompt(CLOSE_PROMPT, spec, w, cx))
        });
        if !matches!(opened, Some(Ok(()))) {
            // The question could not be asked: the wizard comes back, nothing discarded.
            self.show_setup(cx);
        }
    }

    /// The answer of the close question; `false` for another question.
    pub(super) fn setup_answer(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
        if id != CLOSE_PROMPT {
            return false;
        }
        if choice == 1 {
            self.setup = None;
        } else {
            self.show_setup(cx);
        }
        true
    }

    /// After the wiring change's question was answered: a wizard that waited behind it comes
    /// back.
    pub(super) fn after_wiring_question(&mut self, cx: &mut Context<Self>) {
        if self.setup.as_ref().is_some_and(|s| s.choosing) {
            if let Some(setup) = self.setup.as_mut() {
                setup.choosing = false;
            }
            self.show_setup(cx);
        }
    }

    /// After the pack manager's confirmation was answered: a wizard that waited behind the
    /// allow flow comes back on its step.
    pub(super) fn after_pack_confirmation(&mut self, cx: &mut Context<Self>) {
        self.show_setup(cx);
    }

    /// [Place in project]: the pack manager's template request; its answer, or why nothing
    /// was asked, back to the wizard's row.
    fn place_template(&mut self, folder: Arc<Path>, cx: &mut Context<Self>) {
        let asked = match self.packs_panel() {
            Some(panel) => panel.update(cx, |p, cx| p.place_template(folder.clone(), cx)),
            None => Err(hbs_schema::language::LocalizedText {
                english: "no pack manager".into(),
                korean: "팩 관리자 없음".into(),
            }),
        };
        if let Err(why) = asked
            && let Some(setup) = &self.setup
        {
            setup
                .view
                .update(cx, |w, cx| w.template_answer(&folder, Err(why), cx));
        }
    }

    /// The pack manager's answer to a template request, to the wizard.
    pub(super) fn template_answered(
        &mut self,
        answer: &hbs_view_packs::TemplateAnswer,
        cx: &mut Context<Self>,
    ) {
        if let Some(setup) = &self.setup {
            setup.view.update(cx, |w, cx| {
                w.template_answer(&answer.folder, answer.answer.clone(), cx)
            });
        }
    }

    /// [Allow…]: the wizard waits; the pack manager shows the folder's inspection and its id
    /// field. The person types the id and answers the confirmation (`ux.md` 2.4).
    fn allow_pack(&mut self, folder: Arc<Path>, cx: &mut Context<Self>) {
        let Some(panel) = self.packs_panel() else {
            return;
        };
        self.hide_setup(cx);
        self.show_packs(cx);
        self.in_main_window(cx, |_, w, cx| {
            panel.update(cx, |p, cx| p.allow_folder(folder, w, cx))
        });
    }

    /// The pack manager on screen.
    pub(super) fn show_packs(&mut self, cx: &mut Context<Self>) {
        let shown = self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel(super::stage5::PACKS, true, w, cx)
            })
        });
        if let Some(Err(e)) = shown {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
    }

    /// The pack manager's allow flow reached its id field: the focus goes there, when the pack
    /// manager is what the center shows.
    pub(super) fn allow_ready(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = self.packs_panel().filter(|_| self.packs_shown(cx)) else {
            return;
        };
        self.in_main_window(cx, |_, w, cx| {
            panel.update(cx, |p, cx| p.focus_identity(w, cx))
        });
    }
}

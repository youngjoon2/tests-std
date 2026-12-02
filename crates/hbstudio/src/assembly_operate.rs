//! AI operations on the person's path (contract 59; `hbstudio.md` 「AI 조작의 조립」, ADR 0045).
//!
//! The model (`hbs_assist`) holds the conversation's channel, the cards and the approvals; it
//! asks the assembly to check an operation (`OperateEvent::Check`) and, once approved, to
//! perform it (`OperateEvent::Perform`). The assembly answers with the same availability the
//! person's command has (one function, two callers), then the arguments (the paths of 4.4), then
//! does the same model work the command does, and ends the card with the facts of what the
//! screen shows (`hbs_assist::operate::performed`).
//!
//! - `paths`: the paths' rules (4.4), checked on the background executor.
//! - `look`: the facts of the look operations.
//! - `check`: the facts of the problems panel's rows and of the derived plan.
//! - `act`: the change operations.
//! - `run`: the run, bench and safe-side operations and the person's windows they open (4.3).
//!
//! One card at a time: the model opens at most one, so the assembly holds at most one ([`Held`]).
//! A card the model ends while the assembly holds it (`OperateEvent::Ended`: the turn was
//! cancelled, the conversation closed) goes no further: a window only it opened closes, and its
//! run does not start.

#[path = "assembly_operate_act.rs"]
mod act;
#[path = "assembly_operate_check.rs"]
mod check;
#[path = "assembly_operate_look.rs"]
pub(super) mod look;
#[path = "assembly_operate_paths.rs"]
mod paths;
#[path = "assembly_operate_run.rs"]
mod run;

use super::Assembly;
use gpui::{App, AppContext, Context, Entity, Subscription};
use hbs_assist::operate::{
    AgentApproval, AgentName, Approval, Facts, FactsError, OperateError, OperateEvent, Operation,
    Outcome, StartedBy, Text, Words, performed,
};
use hbs_schema::language::{LocalizedText, StatusWord};
use hbs_shell::{Availability, CommandContext, OneLine};
use hbs_ui::UiLanguage;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use paths::{PathArg, PathKind, PathRules};
pub(super) use run::BenchPress;

/// The card the assembly holds, and what it waits for.
pub(super) struct Held {
    pub(super) card: u64,
    pub(super) operation: Arc<Operation>,
    /// The approval it performs with; `None` while its availability is checked.
    pub(super) approval: Option<Approval>,
    pub(super) wait: Wait,
    pub(super) files: Vec<Option<Arc<hbs_workspace::HeldPath>>>,
    /// The workspace's names of the checked paths (`paths::Checked::names`), in the arguments'
    /// order: what the operation's model work is given (a run's request file among them).
    pub(super) names: Vec<PathBuf>,
}

/// What a held card waits for.
pub(super) enum Wait {
    /// The arguments' check on the background executor.
    Checking,
    /// Nothing outside the assembly: the card is being performed now.
    Performing,
    /// The save of this document (`save_document`).
    Saving(hbs_workspace::DocumentId),
    /// The tab of this open request (`open_document`).
    Opening(hbs_workspace::OpenRequest),
    /// The created document at this path (`new_test`).
    Creating(PathBuf),
    /// A background write (`export_test`, `export_record`, `open_example`).
    Writing,
    /// A look's facts made on the background executor (`get_diagnostics`, `get_plan`), or a
    /// record read for its export (`export_record`).
    Looking,
    /// The project check `get_diagnostics` runs, with the subscription to its changes.
    ProjectCheck { _changed: Subscription },
    /// A run's start (`start_simulation`, `start_bench_run`), and its run once the model has it.
    Starting(run::Starting),
    /// One of the person's windows (4.3), with the subscription to its answer.
    Window {
        window: run::Window,
        _answer: Option<Subscription>,
    },
    /// A bench request's answer (`bench_connect`, `bench_preflight`, `bench_close`,
    /// `bench_discover`, `make_safe`).
    Bench(run::BenchWait),
}

/// Where a proposed file belongs in the workspace, and the parent held until review ends: held
/// from the `import_test` card's check while the card has not ended or a row of its proposal is
/// in the review, let go once neither holds, however the card ended (refused, withdrawn, its
/// turn's end, a failure: review BB3-FN F4; `forget_new_files`).
pub(super) struct ProposalTarget {
    pub(super) root: PathBuf,
    pub(super) workspace_path: Arc<Path>,
    pub(super) selected: Arc<hbs_workspace::HeldPath>,
}

/// The assembly's part of the operations.
#[derive(Default)]
pub(super) struct Runtime {
    pub(super) held: Option<Held>,
    pub(super) proposal_targets: std::collections::BTreeMap<u64, ProposalTarget>,
    /// Setting 11 as last given to the model.
    given: Option<bool>,
    /// The document an `open_document` opens had a tab already.
    pub(super) opened_before: bool,
}

/// A run start supplies separate screen and protocol wording from its original judgment.
enum OperationRefusal {
    Words(Words),
    RunStart(hbs_view_run::RunStartBlock),
}

/// Both languages of `text`.
pub(super) fn localized(text: &LocalizedText) -> Words {
    Words {
        en: text.english.clone(),
        ko: text.korean.clone(),
    }
}

/// Why a card reached a handling that is not its operation's (no branch answers otherwise):
/// said, never left without an answer.
pub(super) fn misrouted() -> Words {
    phrase(
        "The operation reached another kind's handling",
        "다른 갈래의 처리에 닿은 조작",
    )
}

/// Both languages of a fixed phrase.
pub(super) fn phrase(english: &str, korean: &str) -> Words {
    Words {
        en: english.to_owned(),
        ko: korean.to_owned(),
    }
}

/// Both languages of a status word.
pub(super) fn word(word: StatusWord) -> Words {
    let phrase = word.phrase();
    Words {
        en: phrase.english.to_owned(),
        ko: phrase.korean.to_owned(),
    }
}

/// Both languages of a palette line (a line given in one language stands in both).
pub(super) fn one_line(line: &OneLine) -> Words {
    render(|lang| line.text_in(lang).to_owned())
}

/// Both languages, each made by `make`.
pub(super) fn render(make: impl Fn(UiLanguage) -> String) -> Words {
    let [en, ko] = [UiLanguage::English, UiLanguage::Korean].map(make);
    Words { en, ko }
}

/// Both languages of the schema's words, each made by `make`.
pub(super) fn spoken(make: impl Fn(hbs_schema::language::Language) -> String) -> Words {
    let [en, ko] = hbs_schema::language::Language::ALL.map(make);
    Words { en, ko }
}

/// A station's refusal of a bench request as an operation's reason: the person's notice's words
/// made with each location by its place in the open project `root` (`StationError::
/// message_with_paths`, `hbs_view_run::engine_place`: the engine's file and the folder it is
/// started in are in the install; any other location, `벤치 입력`; contract 59, 7).
pub(super) fn station_words(error: &hbs_station::StationError, root: Option<&Path>) -> Words {
    spoken(|lang| {
        error.message_with_paths(lang, &|path| {
            let engine = hbs_view_run::station_engine(error);
            hbs_view_run::engine_place(lang, root, engine, path, paths::role::BENCH_INPUT)
        })
    })
}

/// A bench inspection's input file (the bench file, a DUT profile of its chain) as an
/// operation's words name it: its path from the open project's root, else `벤치 입력` (7).
pub(super) fn bench_input_place(
    lang: hbs_schema::language::Language,
    root: Option<&Path>,
    path: &Path,
) -> String {
    paths::place_in(lang, root, path, paths::role::BENCH_INPUT)
}

/// `경로를 확인하지 못함 {path}: {까닭}` for a step on `path` that failed with `error` (contract 59,
/// 4.4; judgment J85): the cause is the system's text, or `시스템의 글 없음` for an error no system
/// gave, never a Rust error kind's words. The words of the operations' path check, which the
/// review's analysis of a new file says too.
pub(super) fn not_checked(path: &str, error: &std::io::Error) -> Words {
    paths::not_checked(path, error)
}

/// The availability of a command as an operation's reason.
pub(super) fn reason_of(available: Availability) -> Result<(), Words> {
    match available {
        Availability::Available => Ok(()),
        Availability::Unavailable(line) => Err(one_line(&line)),
    }
}

/// A text value of the facts; an empty one is an unknown value and has no `Text` (7).
pub(super) fn text(value: impl Into<String>) -> Option<Text> {
    Text::new(value)
}

/// The record's agent of the conversation's agent.
fn agent_name(agent: hbs_assist::Agent) -> AgentName {
    match agent {
        hbs_assist::Agent::Claude => AgentName::Claude,
        hbs_assist::Agent::Codex => AgentName::Codex,
        hbs_assist::Agent::Copilot => AgentName::Copilot,
    }
}

/// The conversation's agent, while it is open.
pub(super) fn conversation_agent(
    cx: &App,
    assist: &Entity<hbs_assist::Assist>,
) -> Option<hbs_assist::Agent> {
    match assist.read(cx).conversation().phase {
        hbs_assist::Phase::Ready(agent)
        | hbs_assist::Phase::Prompt(agent)
        | hbs_assist::Phase::Cancelling(agent) => Some(agent),
        _ => None,
    }
}

/// Who started a run an operation starts (contract 59, 8).
pub(super) fn started_by(agent: hbs_assist::Agent, approval: Approval) -> Option<StartedBy> {
    let approval = match approval {
        Approval::None => return None,
        Approval::Asked => AgentApproval::Asked,
        Approval::KindAllowed => AgentApproval::KindAllowed,
        Approval::WithoutApproval => AgentApproval::WithoutApproval,
    };
    Some(StartedBy::Agent {
        agent: agent_name(agent),
        approval,
    })
}

/// The words of the run row that says who started it (contract 59, 8; ux 3), the results'.
pub(super) fn started_by_row(
    run: &hbs_runs::RunView,
    lang: UiLanguage,
) -> Option<(gpui::SharedString, hbs_ui::icons::Icon)> {
    run.started_by().map(|by| started_by_words(by, lang))
}

/// The row of `by` in `lang`: the words of `hbs_record`'s `StartedBy::text_in`, the one wording
/// the results view and `hbs export` share (package FU-GB), Info, and Warning when the operation
/// proceeded without approval (`StartedBy::warns`), as the results view draws its row.
fn started_by_words(by: StartedBy, lang: UiLanguage) -> (gpui::SharedString, hbs_ui::icons::Icon) {
    use hbs_ui::icons::Icon;
    let icon = if by.warns() {
        Icon::Warning
    } else {
        Icon::Info
    };
    (by.text_in(crate::text::model_language(lang)).into(), icon)
}

/// `결과가 줄 한도를 넘음 ({n}바이트)`: facts that cannot be cut and do not fit (P4, 7).
fn too_long(bytes: usize) -> Words {
    render(|lang| {
        hbs_ui::ui_format!(
            lang,
            "The result exceeds the line bound ({bytes} bytes)",
            "결과가 줄 한도를 넘음 ({bytes}바이트)"
        )
    })
}

/// `사실을 쓰지 못함: {detail}`: a value the screen holds that the facts cannot carry (an empty
/// name, a name that is not Unicode, a line 0), or the codec's refusal of the facts. Said, never
/// filled with a guess or left out of a list (7). A member whose name is a wire field of its own
/// (`tools/policy/wire-fields.txt`) is named with what holds it (`record.started_utc`,
/// `breakpoint.stops_at`), never by that bare name: the wire's names stay in `hbs_wire`.
pub(super) fn unwritable(detail: &str) -> Words {
    render(|lang| {
        hbs_ui::ui_format!(
            lang,
            "The facts could not be written: {detail}",
            "사실을 쓰지 못함: {detail}"
        )
    })
}

/// How a model call on a card was refused, as the conversation's notice says it.
fn refusal_text(error: OperateError) -> hbs_assist::HostMessage {
    super::assist::operate_refusal(error)
}

fn facts_outcome(card: u64, operation: &Operation, approval: Approval, facts: &Facts) -> Outcome {
    match performed(operation, card, approval, facts) {
        Ok(outcome) => outcome,
        Err(error) => Outcome::CouldNotPerform {
            card,
            approval,
            reason: fact_error_words(error),
        },
    }
}

fn fact_error_words(error: FactsError) -> Words {
    match error {
        FactsError::LineTooLong { bytes } => too_long(bytes),
        other => unwritable(&other.to_string()),
    }
}

impl Assembly {
    /// The subscriptions of the operations, made with the window's.
    pub(super) fn operate_events(&mut self, cx: &mut Context<Self>) -> Vec<Subscription> {
        self.give_setting_11(cx);
        let mut subscriptions = vec![
            cx.subscribe(&self.models.assist, |this, _, event: &OperateEvent, cx| {
                this.operate_event(event.clone(), cx)
            }),
            cx.subscribe(
                &self.models.settings,
                |this, _, _: &hbs_workspace::SettingsEvent, cx| this.give_setting_11(cx),
            ),
            cx.subscribe(
                &self.models.documents,
                |this, _, event: &hbs_workspace::DocumentEvent, cx| {
                    this.operate_document(event, cx)
                },
            ),
            cx.subscribe(
                &self.models.runs,
                |this, _, event: &hbs_runs::RunsEvent, cx| this.operate_runs(event, cx),
            ),
            cx.subscribe(
                &self.models.station,
                |this, _, event: &hbs_station::StationEvent, cx| {
                    if let hbs_station::StationEvent::Changed(_) = event {
                        this.operate_station(cx)
                    }
                },
            ),
        ];
        if let Some(panel) = self.parts.run.borrow().clone() {
            subscriptions.push(
                cx.subscribe(&panel, |this, _, step: &hbs_view_run::OperationStep, cx| {
                    this.operate_launch(step, cx)
                }),
            );
            let words: hbs_view_run::StartedByWords = std::rc::Rc::new(started_by_row);
            panel.update(cx, |p, cx| p.set_started_by_words(words, cx));
        }
        subscriptions
    }

    /// Setting 11 (4.2) to the model, whenever the settings snapshot changes: an invalid value
    /// and an unreadable file are off.
    fn give_setting_11(&mut self, cx: &mut Context<Self>) {
        let on = self
            .models
            .settings
            .read(cx)
            .snapshot()
            .agent_operations_without_approval();
        if self.operate.given == Some(on) {
            return;
        }
        self.operate.given = Some(on);
        let given = self
            .models
            .assist
            .update(cx, |m, cx| m.set_operations_without_approval(on, cx));
        if let Err(error) = given {
            self.host_operate_notice(error, cx);
        }
    }

    fn host_operate_notice(&mut self, error: OperateError, cx: &mut Context<Self>) {
        let message = refusal_text(error);
        self.models.assist.update(cx, |m, cx| {
            m.host_note(
                hbs_assist::Caption::new("Conversation notice", "대화 알림"),
                message,
                cx,
            )
        });
    }

    fn operate_event(&mut self, event: OperateEvent, cx: &mut Context<Self>) {
        match event {
            OperateEvent::Check { card, operation } => self.begin_check(card, operation, None, cx),
            OperateEvent::Perform {
                card,
                operation,
                approval,
            } => self.begin_check(card, operation, Some(approval), cx),
            OperateEvent::Ended { card } => self.card_ended(card, cx),
        }
    }

    /// The held card `card`, when it is held and waits as `waits` says.
    pub(super) fn held(&self, card: u64) -> Option<&Held> {
        self.operate.held.as_ref().filter(|held| held.card == card)
    }

    /// Checks the card's availability on the person's path and its arguments, then answers
    /// the check (`card_available`) or performs it with `approval`. Asked again right before it
    /// performs, as the palette asks again (4.1).
    fn begin_check(
        &mut self,
        card: u64,
        operation: Arc<Operation>,
        approval: Option<Approval>,
        cx: &mut Context<Self>,
    ) {
        self.operate.held = Some(Held {
            card,
            operation: operation.clone(),
            approval,
            wait: Wait::Checking,
            files: Vec::new(),
            names: Vec::new(),
        });
        if let Err(reason) = self.operation_available(&operation, cx) {
            self.finish_refusal(card, reason, cx);
            return;
        }
        let args = path_args(&operation);
        let rules = PathRules {
            project: self.project_root(cx).map(|root| root.to_path_buf()),
            conversations: self
                .models
                .conversation_places
                .as_ref()
                .ok()
                .map(|places| places.conversations.clone()),
            recent: matches!(*operation, Operation::OpenFolder { .. }).then(|| {
                self.recent_folders
                    .iter()
                    .map(|f| f.to_path_buf())
                    .collect()
            }),
        };
        let save = matches!(*operation, Operation::SaveDocument { .. });
        let checked = cx.background_spawn(async move { paths::check(&args, &rules, save) });
        cx.spawn(async move |this, cx| {
            let checked = checked.await;
            let _ = this.update(cx, |this, cx| this.checked(card, checked, cx));
        })
        .detach();
    }

    /// The arguments' check of `card` ended.
    fn checked(
        &mut self,
        card: u64,
        checked: Result<paths::Checked, Words>,
        cx: &mut Context<Self>,
    ) {
        let Some(held) = self
            .held(card)
            .filter(|held| matches!(held.wait, Wait::Checking))
        else {
            return;
        };
        let (operation, approval) = (held.operation.clone(), held.approval);
        // The availability again: the check ran in the background. Every reason of the
        // arguments themselves is said here, before any approval (contract 59, 3, 4.1).
        let ready = self
            .operation_available(&operation, cx)
            .and(checked.map_err(OperationRefusal::Words))
            .and_then(|paths| {
                paths::same_project(&paths, self.project_root(cx).as_deref())
                    .map_err(OperationRefusal::Words)?;
                self.argument_state(&operation, &paths, cx)
                    .map_err(OperationRefusal::Words)?;
                Ok(paths)
            });
        let paths = match ready {
            Ok(paths) => paths,
            Err(reason) => {
                self.finish_refusal(card, reason, cx);
                return;
            }
        };
        // An import's target is held from its check for the review's row of its proposal; the
        // card's end lets it go when no row of it is in the review (`forget_new_files`).
        if let Operation::ImportTest { .. } = &*operation
            && let (Some(root), Some(Some(target)), Some(name)) =
                (&paths.project, paths.files.get(1), paths.names.get(1))
        {
            self.operate.proposal_targets.insert(
                card,
                ProposalTarget {
                    root: root.clone(),
                    workspace_path: Arc::from(name.as_path()),
                    selected: target.clone(),
                },
            );
        }
        match approval {
            None => {
                self.operate.held = None;
                let answered = self
                    .models
                    .assist
                    .update(cx, |m, cx| m.card_available(card, cx));
                if let Err(error) = answered {
                    self.host_operate_notice(error, cx);
                }
            }
            Some(approval) => {
                if let Some(held) = &mut self.operate.held {
                    held.wait = Wait::Performing;
                    held.files = paths.files;
                    held.names.clone_from(&paths.names);
                }
                self.perform(card, &operation, approval, paths.names, cx);
            }
        }
    }

    /// The model ended the held card (`OperateEvent::Ended`): no more of it (4.3, 5).
    fn card_ended(&mut self, card: u64, cx: &mut Context<Self>) {
        let Some(held) = self.operate.held.take_if(|held| held.card == card) else {
            return;
        };
        match held.wait {
            Wait::Window { window, .. } => self.close_card_window(window, cx),
            Wait::Starting(starting) if starting.review => {
                let panel = self.parts.run.borrow().clone();
                if let Some(panel) = panel {
                    panel.update(cx, |p, cx| p.cancel_operation_review(cx));
                }
            }
            _ => {}
        }
    }

    /// The `import_test` cards whose target the assembly holds now ([`ProposalTarget`], in card
    /// order): the hidden state review BB3-FN F4 found kept, for the tests that see it let go.
    #[cfg(feature = "fixtures")]
    pub fn held_import_targets(&self) -> Vec<u64> {
        self.operate.proposal_targets.keys().copied().collect()
    }

    fn finish_refusal(&mut self, card: u64, refusal: OperationRefusal, cx: &mut Context<Self>) {
        match refusal {
            OperationRefusal::Words(reason) => {
                self.finish(card, Outcome::Unavailable { card, reason }, cx)
            }
            OperationRefusal::RunStart(cause) => {
                // The locations it names by their places: the engine's file and its folder are
                // in the install, outside the project (7).
                let root = self.project_root(cx);
                let place = |language: UiLanguage, path: &Path| {
                    hbs_view_run::engine_place(
                        crate::text::model_language(language),
                        root.as_deref(),
                        cause.engine(),
                        path,
                        paths::role::RUN_INPUT,
                    )
                };
                let answer = render(|language| {
                    cause.answer_with_paths(language, &|path| place(language, path))
                });
                let clause = render(|language| {
                    cause.clause_with_paths(language, &|path| place(language, path))
                });
                let result = self
                    .models
                    .assist
                    .update(cx, |m, cx| m.finish_unavailable(card, answer, clause, cx));
                if let Err(error) = result {
                    self.host_operate_notice(error, cx);
                }
            }
        }
    }

    /// Ends the held card `card` with `outcome`.
    pub(super) fn finish(&mut self, card: u64, outcome: Outcome, cx: &mut Context<Self>) {
        if self.held(card).is_some() {
            self.operate.held = None;
        }
        let answered = self
            .models
            .assist
            .update(cx, |m, cx| m.finish_operation(card, outcome, cx));
        if let Err(error) = answered {
            self.host_operate_notice(error, cx);
        }
    }

    /// Ends the held card with the facts of what it did.
    pub(super) fn finish_facts(
        &mut self,
        card: u64,
        operation: &Operation,
        approval: Approval,
        facts: Facts,
        cx: &mut Context<Self>,
    ) {
        let outcome = facts_outcome(card, operation, approval, &facts);
        self.finish(card, outcome, cx);
    }

    /// Ends the held card as not performed, with `reason`.
    pub(super) fn could_not(&mut self, card: u64, reason: Words, cx: &mut Context<Self>) {
        let approval = self
            .held(card)
            .and_then(|held| held.approval)
            .unwrap_or(Approval::None);
        self.finish(
            card,
            Outcome::CouldNotPerform {
                card,
                approval,
                reason,
            },
            cx,
        );
    }

    fn selected_file(&self, card: u64, index: usize) -> Option<Arc<hbs_workspace::HeldPath>> {
        self.held(card)?.files.get(index)?.clone()
    }

    /// The open project's root.
    pub(super) fn project_root(&self, cx: &App) -> Option<Arc<Path>> {
        super::folder_root(&self.models.project.read(cx).state()).cloned()
    }

    /// The places an AI operation's words name a host location of the engine's own words by
    /// (judgment J91): the open project, this PC's store, the installed engine.
    fn host_places(&self, cx: &App) -> paths::HostPlaces {
        paths::HostPlaces {
            root: self.project_root(cx).map(|root| root.to_path_buf()),
            store: self
                .models
                .machine_root
                .as_ref()
                .and_then(|root| root.as_ref().ok())
                .map(|root| root.as_path().to_path_buf()),
            engine: self
                .models
                .station
                .read(cx)
                .snapshot()
                .engine
                .as_ref()
                .ok()
                .map(|place| place.path().to_path_buf()),
        }
    }

    /// The command's availability `id` in a context of no tab and no panel: an operation names
    /// what it acts on by its arguments (3).
    pub(super) fn command_availability(&self, id: &str, cx: &App) -> Availability {
        super::register::availability(
            id,
            &CommandContext::default(),
            &self.models,
            &self.fixed,
            &self.parts,
            cx,
        )
    }

    /// The command's availability `id` in `context`.
    pub(super) fn command_availability_in(
        &self,
        id: &str,
        context: &CommandContext,
        cx: &App,
    ) -> Availability {
        super::register::availability(id, context, &self.models, &self.fixed, &self.parts, cx)
    }

    /// The context a command of a tab has when the open document at `path` is the active tab:
    /// its tab and the subview it shows (no tab when the document is not open).
    fn document_context(&self, file: Option<&hbs_workspace::HeldPath>, cx: &App) -> CommandContext {
        let tab = self
            .selected_document(file, cx)
            .and_then(|doc| self.tab_of(doc.id));
        let active_subview = match (&tab, &self.shell) {
            (Some(tab), Some(shell)) => shell.read(cx).subview(tab),
            _ => None,
        };
        CommandContext {
            active_tab: tab,
            active_subview,
            focused_panel: None,
        }
    }

    /// Whether the operation can run now: the same judgment as its command (3; `plan.md`
    /// 「가용성 판단의 자리」).
    fn operation_available(&self, operation: &Operation, cx: &App) -> Result<(), OperationRefusal> {
        use Operation as O;
        match operation {
            O::GetState | O::GetRun | O::GetRecord { .. } => Ok(()),
            O::ListTests { .. } | O::ListProfiles | O::ListBenches | O::ListRecords { .. } => {
                reason_of(super::register::folder_availability(
                    &self.models,
                    &self.fixed,
                    cx,
                ))
            }
            O::GetDiagnostics { file: None } => reason_of(
                self.command_availability(super::commands::prj::COMMAND_PROBLEMS_CHECK_PROJECT, cx),
            ),
            O::GetDiagnostics { file: Some(_) } | O::GetPlan { .. } => {
                match self.models.analysis() {
                    Some(_) => Ok(()),
                    None => Err(one_line(&self.fixed.no_packs)),
                }
            }
            O::ListPacks => reason_of(self.command_availability(super::stage5::PACKS, cx)),
            O::OpenFolder { .. } => {
                reason_of(self.command_availability(crate::COMMAND_OPEN_FOLDER, cx))
            }
            O::NewProject { .. } => reason_of(
                self.command_availability(super::commands::newprj::COMMAND_NEW_PROJECT, cx),
            ),
            O::OpenExample { .. } => self.example_reason(cx).map_or(Ok(()), Err),
            O::OpenDocument { .. } => reason_of(super::register::folder_availability(
                &self.models,
                &self.fixed,
                cx,
            )),
            O::NewTest { .. } => self.new_test_reason(cx).map_or(Ok(()), Err),
            O::SaveDocument { .. } => Ok(()),
            O::ImportTest { .. } => {
                reason_of(self.command_availability(super::test_file::IMPORT, cx))
            }
            O::ExportTest { .. } => Ok(()),
            O::ExportRecord { .. } => Ok(()),
            O::SetSetting { .. } => self.setting_reason(cx),
            O::ChooseDut { .. } => {
                reason_of(self.command_availability(crate::COMMAND_PICK_DUT, cx))
            }
            O::ChooseBench { .. } => {
                reason_of(self.command_availability(crate::COMMAND_PICK_BENCH, cx))
            }
            O::ChooseTarget { .. } => {
                reason_of(self.command_availability(crate::COMMAND_PICK_TARGET, cx))
            }
            O::StartSimulation(_) | O::StartBenchRun(_) => return self.start_available(cx),
            O::DebugControl { action } => {
                reason_of(self.command_availability(run::debug_command(*action), cx))
            }
            O::PauseRun => reason_of(self.command_availability(hbs_shell::DEBUG_COMMANDS[1].1, cx)),
            // F9's and the debug key's judgments are of a tab: they are asked with the file's
            // document as the active tab once its path is checked (`argument_state`, package
            // AIC-F fix round 1, G8).
            O::SetBreakpoint { .. } | O::ReplayPlan { .. } => Ok(()),
            O::BenchDiscover { .. } => self.bench_reason(hbs_view_bench::BenchAction::Discover, cx),
            O::BenchConnect => self.bench_reason(hbs_view_bench::BenchAction::Connect, cx),
            O::BenchPreflight => self.bench_reason(hbs_view_bench::BenchAction::Preflight, cx),
            O::BenchClose => self.bench_reason(hbs_view_bench::BenchAction::Close, cx),
            O::MakeSafe => self.bench_reason(hbs_view_bench::BenchAction::MakeSafe, cx),
            O::StopRun => self.stop_available(cx),
        }
        .map_err(OperationRefusal::Words)
    }

    /// `set_setting` (3.2): the settings window's controls are off while the file is not read
    /// or cannot be used (`controls_unavailable_in`, the window's own judgment); the reason
    /// inside its `쓸 수 없음(…)`.
    fn setting_reason(&self, cx: &App) -> Result<(), Words> {
        let file = self.models.settings.read(cx).snapshot().file.clone();
        let inner = |lang: UiLanguage| {
            let text = hbs_view_settings::controls_unavailable_in(lang, &file)?;
            let model = crate::text::model_language(lang);
            let wrapped = StatusWord::Unavailable.text(model);
            let head = wrapped.split_once('(').map_or(wrapped, |(head, _)| head);
            Some(
                text.strip_prefix(head)
                    .and_then(|rest| rest.strip_prefix('('))
                    .and_then(|rest| rest.strip_suffix(')'))
                    .map_or_else(|| text.clone(), str::to_owned),
            )
        };
        match [UiLanguage::English, UiLanguage::Korean].map(inner) {
            [Some(en), Some(ko)] => Err(Words { en, ko }),
            _ => Ok(()),
        }
    }

    /// Why the bench action `action` cannot run: the bench panel's, the palette's (FR-GAP-17).
    fn bench_reason(&self, action: hbs_view_bench::BenchAction, cx: &App) -> Result<(), Words> {
        match action.unavailable(&self.models.station.read(cx).snapshot().bench) {
            None => Ok(()),
            Some(reason) => Err(Words {
                en: crate::status::one_line(&reason.english),
                ko: crate::status::one_line(&reason.korean),
            }),
        }
    }

    /// What the arguments say once the paths were checked: the state they need (a saved file
    /// of the project, an open document, a name the project holds).
    fn argument_state(
        &self,
        operation: &Operation,
        checked: &paths::Checked,
        cx: &App,
    ) -> Result<(), Words> {
        let paths = &checked.names;
        let selected = checked.first_file();
        use Operation as O;
        match operation {
            O::StartSimulation(start) => {
                self.run_file_state(&start.file, checked, cx)?;
                self.start_state(operation, cx)
            }
            O::StartBenchRun(start) => {
                self.run_file_state(&start.file, checked, cx)?;
                self.start_state(operation, cx)
            }
            O::ChooseDut { profile } => self.file_choice(profile, true, cx).map(|_| ()),
            O::ChooseBench { bench } => self.file_choice(bench, false, cx).map(|_| ()),
            O::SetSetting { key, value } => act::setting_change(*key, value).map(|_| ()),
            // `hbstudio.test.export`'s judgment by the argument (plan AIC-P): only a test file of
            // the project has the export; another file's tab is `이 탭에 해당 보기가 없음`.
            O::ExportTest { source, .. } if !source.to_ascii_lowercase().ends_with(".hbt") => {
                Err(one_line(&self.fixed.no_such_view))
            }
            // The arguments' own reasons, before any approval (3, 4.1; review BB3-FN F5): a
            // source that is not there (unless its document is open: the export converts the
            // open document), a target that is no CSV file by its name, a target that is there
            // already (an export never replaces).
            O::ExportTest { source, target } => {
                let source_file = checked.files.first().and_then(Option::as_deref);
                if source_file.is_some_and(|f| !f.is_file())
                    && self.selected_document(source_file, cx).is_none()
                {
                    return Err(paths::with_path(StatusWord::NoSuchFileInTheProject, source));
                }
                let root = self.project_root(cx);
                act::export_test_target(checked.files.get(1), target, root.as_deref())
            }
            O::ImportTest { source, target } => {
                act::import_state(source, target, checked, self.project_root(cx).as_deref())
            }
            O::OpenDocument { path } => match selected {
                Some(at) if !at.is_file() && self.selected_document(selected, cx).is_none() => {
                    Err(paths::with_path(StatusWord::NoSuchFileInTheProject, path))
                }
                _ => Ok(()),
            },
            // The debug key's judgment with the file's tab active (G8): a plan replay where the
            // key opens one; then the run's inputs as a run's (4.4).
            O::ReplayPlan { file, profile } => {
                let context = self.document_context(selected, cx);
                reason_of(self.command_availability_in(
                    hbs_shell::DEBUG_COMMANDS[0].1,
                    &context,
                    cx,
                ))?;
                self.run_file_state(file, checked, cx)?;
                self.chosen_profile(profile.as_deref(), cx)?;
                match self.selected_document(selected, cx) {
                    Some(_) => Ok(()),
                    None => Err(word(StatusWord::DocumentIsNotOpen)),
                }
            }
            // F9's judgment with the file's tab active (G8): a test document's source.
            O::SetBreakpoint { .. } => {
                let context = self.document_context(selected, cx);
                reason_of(self.command_availability_in(
                    hbs_shell::DEBUG_COMMANDS[2].1,
                    &context,
                    cx,
                ))
            }
            O::SaveDocument { .. } => match self.selected_document(selected, cx) {
                None => Err(word(StatusWord::DocumentIsNotOpen)),
                // The save of the document that runs has not ended.
                Some(doc) if doc.saving.is_some() => Err(word(StatusWord::Saving)),
                Some(_) => Ok(()),
            },
            O::GetDiagnostics { file: Some(_) } => match self.selected_document(selected, cx) {
                Some(_) => Ok(()),
                None => Err(word(StatusWord::DocumentIsNotOpen)),
            },
            // `get_plan` (3.1): the plan of the workspace's DUT profile, the one the steps view
            // and the diagram derive; the profile it names is that one.
            O::GetPlan { profile, .. } => {
                if self.selected_document(selected, cx).is_none() {
                    return Err(word(StatusWord::DocumentIsNotOpen));
                }
                self.chosen_profile(profile.as_deref(), cx)
            }
            O::ListTests { file: Some(file) } => self.test_file_state(file, paths, cx),
            O::ExportRecord { id, path, .. } => match self.record_folder(id, cx) {
                Some(_) => act::target_free(checked.files.first(), path),
                None => Err(act::no_record(id)),
            },
            O::NewTest { path } => match selected {
                Some(at) if at.existing() => Err(render(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "File already exists {path}",
                        "파일이 이미 있음 {path}"
                    )
                })),
                _ => Ok(()),
            },
            // Whether the folder is there was asked by the check, off the foreground.
            O::OpenFolder { path } => match checked.folders.first() {
                Some(false) => Err(render(|lang| {
                    hbs_ui::ui_format!(lang, "No such folder {path}", "폴더 없음 {path}")
                })),
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    }

    /// The DUT profile an operation names: none (the workspace's), or the workspace's own by its
    /// name. The workspace has to have one.
    fn chosen_profile(&self, named: Option<&str>, cx: &App) -> Result<(), Words> {
        let context = self.models.context.read(cx).snapshot();
        let Some(dut) = context.dut.as_deref() else {
            return Err(phrase(
                "No DUT profile selected",
                "DUT 프로필을 고르지 않음",
            ));
        };
        match named {
            Some(name) if look::chosen_name(dut, ".dut.toml").as_deref() != Some(name) => {
                Err(phrase(
                    "The chosen DUT profile is not the workspace's",
                    "고른 DUT 프로필이 작업공간의 것이 아님",
                ))
            }
            _ => Ok(()),
        }
    }

    /// `list_tests`' file (3.1): a test file of the explorer's scan, or why it is none.
    fn test_file_state(&self, given: &str, paths: &[PathBuf], cx: &App) -> Result<(), Words> {
        let Some(at) = paths.first() else {
            return Err(paths::with_path(StatusWord::NoSuchFileInTheProject, given));
        };
        let listed = self.scanned(cx).and_then(|snapshot| {
            (0u32..)
                .zip(snapshot.entries())
                .find(|(_, entry)| snapshot.root().join(&entry.path) == *at)
                .map(|(number, _)| snapshot.kind(number))
        });
        match listed {
            Some(Some(hbs_workspace::FileKind::Test)) => Ok(()),
            Some(_) => Err(render(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "Not a test file {given}",
                    "테스트 파일이 아님 {given}"
                )
            })),
            None => Err(paths::with_path(StatusWord::NoSuchFileInTheProject, given)),
        }
    }

    /// Find the tab by the physical location retained by the document model.
    pub(super) fn selected_document(
        &self,
        file: Option<&hbs_workspace::HeldPath>,
        cx: &App,
    ) -> Option<Arc<hbs_workspace::DocumentSnapshot>> {
        let docs = self.models.documents.read(cx);
        docs.snapshot(docs.selected_document(file?)?)
    }

    /// A run's file (4.4): a saved test file of the project, without unsaved edits.
    fn run_file_state(&self, given: &str, checked: &paths::Checked, cx: &App) -> Result<(), Words> {
        checked.require_run_file(given)?;
        if self
            .selected_document(checked.first_file(), cx)
            .is_some_and(|d| d.dirty)
        {
            return Err(render(|lang| {
                hbs_ui::ui_format!(lang, "Unsaved edits {given}", "저장 안 된 편집 {given}")
            }));
        }
        let context = self.models.context.read(cx).snapshot();
        if context.dut.is_none() {
            return Err(phrase(
                "No DUT profile selected",
                "DUT 프로필을 고르지 않음",
            ));
        }
        // Judgment C4 (contract 59, 4.4): an AI operation's run saves nothing for the person. A
        // run input with unsaved edits (the DUT profile, the bench file, a simulation model of
        // the project) is not available, as the test file's are.
        let root = self.project_root(cx);
        let docs = self.models.documents.read(cx);
        for doc in docs.ids().into_iter().filter_map(|id| docs.snapshot(id)) {
            let input = context.dut.as_deref() == Some(&*doc.path)
                || context.bench.as_deref() == Some(&*doc.path)
                || doc
                    .path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.to_ascii_lowercase().ends_with(".sim.toml"));
            if input && doc.dirty {
                // A file outside the project is named by its file name (3: no absolute path).
                let shown =
                    look::project_path_of(root.as_deref(), &doc.path).unwrap_or_else(|| {
                        let name = doc.path.file_name().and_then(|n| n.to_str());
                        name.unwrap_or_default().to_owned()
                    });
                return Err(render(|lang| {
                    hbs_ui::ui_format!(lang, "Unsaved edits {shown}", "저장 안 된 편집 {shown}")
                }));
            }
        }
        Ok(())
    }

    /// Performs the approved card `card` with its checked `paths`.
    fn perform(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        paths: Vec<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        use Operation as O;
        match &**operation {
            O::GetDiagnostics { .. } | O::GetPlan { .. } => {
                self.perform_check(card, operation, approval, cx)
            }
            O::GetState
            | O::ListTests { .. }
            | O::GetRun
            | O::ListRecords { .. }
            | O::GetRecord { .. }
            | O::ListPacks
            | O::ListProfiles
            | O::ListBenches => self.perform_look(card, operation, approval, &paths, cx),
            O::StartSimulation(_)
            | O::StartBenchRun(_)
            | O::DebugControl { .. }
            | O::SetBreakpoint { .. }
            | O::ReplayPlan { .. }
            | O::BenchDiscover { .. }
            | O::BenchConnect
            | O::BenchPreflight
            | O::BenchClose
            | O::StopRun
            | O::PauseRun
            | O::MakeSafe => self.perform_run(card, operation, approval, &paths, cx),
            _ => self.perform_change(card, operation, approval, &paths, cx),
        }
    }
}

/// The path arguments of an operation, in its order (4.4 (a)).
fn path_args(operation: &Operation) -> Vec<PathArg> {
    use Operation as O;
    let arg = |kind, given: &str| PathArg {
        kind,
        given: given.to_owned(),
    };
    match operation {
        O::ListTests { file: Some(file) }
        | O::GetDiagnostics { file: Some(file) }
        | O::GetPlan { file, .. }
        | O::SetBreakpoint { file, .. }
        | O::ReplayPlan { file, .. } => vec![arg(PathKind::Project, file)],
        O::StartSimulation(start) => vec![arg(PathKind::Project, &start.file)],
        O::StartBenchRun(start) => vec![arg(PathKind::Project, &start.file)],
        O::OpenFolder { path } => vec![arg(PathKind::Absolute, path)],
        O::NewProject { folder, .. } | O::OpenExample { folder } => {
            vec![arg(PathKind::Absolute, folder)]
        }
        O::OpenDocument { path } | O::NewTest { path } | O::SaveDocument { path } => {
            vec![arg(PathKind::Project, path)]
        }
        O::ImportTest { source, target } => vec![
            arg(PathKind::Either, source),
            arg(PathKind::Project, target),
        ],
        O::ExportTest { source, target } => vec![
            arg(PathKind::Project, source),
            arg(PathKind::Either, target),
        ],
        O::ExportRecord { path, .. } => vec![arg(PathKind::Either, path)],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_assist::operate::OPERATIONS;

    /// Contract 59, 3.6 (`plan.md` AIC-P acceptance 3): no operation answers a person's window
    /// or does a person-only action. Catches a tool added to the table for the arming dialog,
    /// the bench run confirmation, the review's acceptance, the pre-run confirmation, the pack
    /// install or trust, the permit, keep armed, extend pause, record removal, a manual verb, the
    /// second stop, the wizard's create, the agent paths or setting 11.
    #[test]
    fn no_operation_is_a_persons_answer() {
        let forbidden = [
            "arm",
            "approval",
            "confirm",
            "accept",
            "install",
            "trust",
            "permit",
            "keep",
            "extend",
            "remove",
            "delete",
            "manual",
            "second",
            "create",
            "agent_path",
            "approve",
            "answer",
            "allow",
        ];
        for spec in OPERATIONS.iter() {
            for word in forbidden {
                assert!(
                    !spec.name.contains(word),
                    "{} names a person-only action ({word})",
                    spec.name
                );
            }
        }
        // The setting keys an operation takes are the four look settings only (ADR 0045 B 10).
        assert_eq!(
            hbs_assist::operate::LookSetting::SPELLINGS,
            [
                "theme_mode",
                "ui_font_size",
                "content_font_size",
                "language"
            ]
        );
    }

    /// Catches a path argument left out of the 4.4 check, or checked with the wrong kind.
    #[test]
    fn every_path_argument_is_checked_with_its_kind() {
        let kinds = |operation: Operation| {
            path_args(&operation)
                .into_iter()
                .map(|a| (a.kind, a.given))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            kinds(Operation::ImportTest {
                source: "a.csv".into(),
                target: "t.hbt".into()
            }),
            [
                (PathKind::Either, "a.csv".to_owned()),
                (PathKind::Project, "t.hbt".to_owned())
            ]
        );
        assert_eq!(
            kinds(Operation::OpenFolder {
                path: r"C:\EXAMPLE".into()
            }),
            [(PathKind::Absolute, r"C:\EXAMPLE".to_owned())]
        );
        assert_eq!(
            kinds(Operation::ExportRecord {
                id: "r".into(),
                format: hbs_assist::operate::RecordFormat::Csv,
                path: "out.csv".into()
            }),
            [(PathKind::Either, "out.csv".to_owned())]
        );
        assert!(kinds(Operation::GetState).is_empty());
    }

    /// Package FU-GB: the run panel's row of who started the run, which the assembly gives the
    /// panel (`StartedByWords`), keeps its words and icon now that `hbs_record` makes the words:
    /// for each agent and approval, in both languages, written by hand as the row was before
    /// (ux 3 「시작 · AI 에이전트」 and the AI operation approval axis). Catches: the row in the
    /// other language, an approval in another word or its spelling, the agent's record spelling
    /// for its name, and the Warning icon lost or put on an approval that asked.
    #[test]
    fn the_run_panels_started_by_row_keeps_its_words_and_icon() {
        use hbs_ui::icons::Icon;
        let names = [
            (AgentName::Claude, "Claude"),
            (AgentName::Codex, "Codex"),
            (AgentName::Copilot, "Copilot"),
        ];
        let approvals = [
            (AgentApproval::Asked, ("Allowed", "허용됨"), Icon::Info),
            (
                AgentApproval::KindAllowed,
                ("Always allowed (this conversation)", "늘 허용(이 대화)"),
                Icon::Info,
            ),
            (
                AgentApproval::WithoutApproval,
                ("Proceeded without approval", "승인 없이 진행"),
                Icon::Warning,
            ),
        ];
        for (agent, name) in names {
            for (approval, (english, korean), icon) in approvals {
                let by = StartedBy::Agent { agent, approval };
                let (shown, drawn) = started_by_words(by, UiLanguage::English);
                assert_eq!(
                    (shown.as_ref(), drawn),
                    (
                        format!("Started · AI agent · {name} · {english}").as_str(),
                        icon
                    ),
                    "{by:?}"
                );
                let (shown, drawn) = started_by_words(by, UiLanguage::Korean);
                assert_eq!(
                    (shown.as_ref(), drawn),
                    (
                        format!("시작 · AI 에이전트 · {name} · {korean}").as_str(),
                        icon
                    ),
                    "{by:?}"
                );
            }
        }
    }
}

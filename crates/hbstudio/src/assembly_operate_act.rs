//! The change operations (contract 59, 3.2): the model work the person's command does, with
//! the operation's arguments in place of its path window or picker.
use super::paths::{place_in, role};
use super::{Wait, look::chosen_name, phrase, render, text};
use crate::assembly::Assembly;
use gpui::{AppContext, Context};
use hbs_assist::operate::{Approval, Facts, NewFileProposal, Operation, Words};
use hbs_workspace::{NavTarget, scenario_file::Format};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `대상이 이미 있음 {target}`: an export never replaces a file (ADR 0045 D 24).
fn target_exists(target: &str) -> Words {
    render(|lang| {
        hbs_ui::ui_format!(
            lang,
            "Target already exists {target}",
            "대상이 이미 있음 {target}"
        )
    })
}

/// `기록 없음 {id}`: no record of the history has that id (3.2).
pub(super) fn no_record(id: &str) -> Words {
    render(|lang| hbs_ui::ui_format!(lang, "No record {id}", "기록 없음 {id}"))
}

/// An export's target (`export_test`'s `target`, `export_record`'s `path`) once checked: free,
/// or `대상이 이미 있음 {target}` when a file is there already, before any approval (3, 3.2,
/// 4.1). The check held it on the background executor, so whether it is there is no call of
/// the file system here. A file made after the check is the write's to refuse: it never
/// replaces one.
pub(super) fn target_free(
    held: Option<&Option<Arc<hbs_workspace::HeldPath>>>,
    target: &str,
) -> Result<(), Words> {
    match held {
        Some(Some(file)) if file.existing() => Err(target_exists(target)),
        _ => Ok(()),
    }
}

/// `export_test`'s target once checked (3.2, 4.1; review BB3-FN F5): a CSV file by its name, or
/// the write's own file error of the name (a letter case of `.csv` it does not take, another
/// format), then free ([`target_free`]); each before any approval.
pub(super) fn export_test_target(
    held: Option<&Option<Arc<hbs_workspace::HeldPath>>>,
    target: &str,
    root: Option<&Path>,
) -> Result<(), Words> {
    if let Some(Some(file)) = held {
        let given = [(file.path(), target)];
        match hbs_workspace::scenario_file::format_of(file.path()) {
            Ok(Format::Csv) => {}
            Ok(_) => {
                let refused = hbs_workspace::scenario_file::FileError::Format;
                return Err(file_error(&refused, &given, root));
            }
            Err(error) => return Err(file_error(&error, &given, root)),
        }
    }
    target_free(held, target)
}

/// `import_test`'s arguments once checked (3.2, 4.1; review BB3-FN F5), the reasons of the
/// arguments themselves before any approval: a source that is no test file by its name (the
/// conversion's file error), a source that is not there (`프로젝트에 없는 파일 {source}` for a
/// project path; for an absolute one the system's own "not found" its read would answer, in the
/// read's words), a target that is there already (`파일이 이미 있음 {target}`).
pub(super) fn import_state(
    source: &str,
    target: &str,
    checked: &super::paths::Checked,
    root: Option<&Path>,
) -> Result<(), Words> {
    if let Some(Some(from)) = checked.files.first() {
        let given = [(from.path(), source)];
        hbs_workspace::scenario_file::format_of(from.path())
            .map_err(|error| file_error(&error, &given, root))?;
        if !from.existing() {
            if !Path::new(source).is_absolute() {
                return Err(super::paths::with_path(
                    hbs_schema::language::StatusWord::NoSuchFileInTheProject,
                    source,
                ));
            }
            if let Err(error) = from.reader() {
                let read = hbs_workspace::scenario_file::FileError::Read(
                    hbs_workspace::InputError::Read {
                        path: from.path().to_owned(),
                        detail: error.to_string(),
                    },
                );
                return Err(file_error(&read, &given, root));
            }
        }
    }
    match checked.files.get(1) {
        Some(Some(file)) if file.existing() => Err(render(|lang| {
            hbs_ui::ui_format!(
                lang,
                "File already exists {target}",
                "파일이 이미 있음 {target}"
            )
        })),
        _ => Ok(()),
    }
}

/// The file error of a test file's conversion, in both languages, with each file it names as
/// the operation names it: a selected file by the argument it was given (`given`, the selected
/// file's final name and the argument), any other by its place in the open project, a temporary
/// file a failed write left (contract 59, 3's paths and 7).
fn file_error(
    error: &hbs_workspace::scenario_file::FileError,
    given: &[(&Path, &str)],
    root: Option<&Path>,
) -> Words {
    super::spoken(|lang| {
        error.message_with_paths(lang, &|path| {
            named(lang, path, given, root, role::TEMPORARY_FILE)
        })
    })
}

/// An export's failure as `export_record` gives it (3's paths, 7): the chosen file (`target`,
/// its final name) by the argument it was given, the record's store (the record's `folder` and
/// the input copies beside it) by its place in the open project with the role `실행 기록`, a
/// temporary file left by its place with the role `임시 파일`.
fn export_failure(
    error: &hbs_runs::ExportFailure,
    target: &Path,
    given: &str,
    folder: &Path,
    root: Option<&Path>,
) -> Words {
    let store = folder.parent();
    super::spoken(|lang| {
        error.message_with_paths(lang, &|path| {
            let in_store = store.is_some_and(|store| {
                path == store || hbs_workspace::relative_in(store, path).is_some()
            });
            if path == target {
                given.to_owned()
            } else if in_store {
                place_in(lang, root, path, role::RUN_RECORD)
            } else {
                place_in(lang, root, path, role::TEMPORARY_FILE)
            }
        })
    })
}

/// `open_example`'s failure as the operation is told it (contract 59, 7; judgment J96 6): the
/// example's folder and its files, which the app made below the folder the operation gave
/// (`given`, joined as `Path::join` joins it), by their paths from that folder, never by the
/// absolute path the app joined; the folder itself by the argument as it was given. The
/// person's notice keeps the paths.
fn example_words(words: &Words, given: &str) -> Words {
    let probe = Path::new(given).join("_").display().to_string();
    let below = probe.strip_suffix('_').unwrap_or(&probe);
    Words {
        en: words.en.replace(below, ""),
        ko: words.ko.replace(below, ""),
    }
}

/// How an operation's words name `path`: by the argument it was given when it is one of the
/// files `given` selected for it (its final name and the argument), else by its place in the
/// open project with `other` as its role.
fn named(
    lang: hbs_schema::language::Language,
    path: &Path,
    given: &[(&Path, &str)],
    root: Option<&Path>,
    other: [&'static str; 2],
) -> String {
    match given.iter().find(|(selected, _)| *selected == path) {
        Some((_, argument)) => (*argument).to_owned(),
        None => place_in(lang, root, path, other),
    }
}

impl Assembly {
    pub(super) fn perform_change(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        paths: &[PathBuf],
        cx: &mut Context<Self>,
    ) {
        let path = paths.first().cloned().unwrap_or_default();
        match &**operation {
            Operation::OpenFolder { .. } => match self.open_folder(&path, cx) {
                Ok(()) => {
                    let name = path.file_name().and_then(|n| n.to_str()).and_then(text);
                    match name {
                        Some(project) => self.finish_facts(
                            card,
                            operation,
                            approval,
                            Facts::OpenFolder { project },
                            cx,
                        ),
                        None => self.could_not(card, super::unwritable("project.name"), cx),
                    }
                }
                Err(error) => self.could_not(
                    card,
                    render(|lang| crate::text::folder_refused_text_in(lang, &path, &error)),
                    cx,
                ),
            },
            Operation::NewProject {
                project, profile, ..
            } => self.open_wizard_for(card, &path, project, profile, cx),
            Operation::OpenExample { folder } => {
                self.open_example_for(card, path, folder.clone(), cx)
            }
            Operation::OpenDocument { path: given } => {
                let Some(selected) = self.selected_file(card, 0) else {
                    self.could_not(card, super::misrouted(), cx);
                    return;
                };
                let already_open = self.selected_document(Some(&selected), cx).is_some();
                self.live_line.supersede();
                self.line_navigation.latest = None;
                match self.open(
                    &path,
                    NavTarget::Start,
                    crate::assembly::Purpose::Navigate,
                    Some(selected),
                    cx,
                ) {
                    Ok(request) => {
                        if let Some(held) = &mut self.operate.held {
                            held.wait = Wait::Opening(request);
                        }
                        self.operate.opened_before = already_open;
                    }
                    // The file by the project path the operation gave (3's paths).
                    Err(error) => self.could_not(
                        card,
                        render(|lang| {
                            crate::text::open_failed_text_in(lang, Path::new(given), &error)
                        }),
                        cx,
                    ),
                }
            }
            Operation::NewTest { path: given } => {
                let Some(selected) = self.selected_file(card, 0) else {
                    self.could_not(card, super::misrouted(), cx);
                    return;
                };
                if let Some(held) = &mut self.operate.held {
                    held.wait = Wait::Creating(path.clone());
                }
                // The person's notice names the file by its path; the reason, by the project
                // path the operation gave (3's paths).
                if let Err(error) = self.create_document(&path, true, Some(selected), cx) {
                    let reason = render(|lang| {
                        crate::text::create_refused_text_in(lang, Path::new(given), &error)
                    });
                    self.could_not(card, reason, cx);
                }
            }
            Operation::SaveDocument { .. } => {
                let selected = self.selected_file(card, 0);
                let Some(doc) = self.selected_document(selected.as_deref(), cx) else {
                    self.could_not(
                        card,
                        super::word(hbs_schema::language::StatusWord::DocumentIsNotOpen),
                        cx,
                    );
                    return;
                };
                let Some(tab) = self.tab_of(doc.id) else {
                    self.could_not(
                        card,
                        super::word(hbs_schema::language::StatusWord::DocumentIsNotOpen),
                        cx,
                    );
                    return;
                };
                if let Some(held) = &mut self.operate.held {
                    held.wait = Wait::Saving(doc.id);
                }
                self.save_selected_tab(&tab, false, selected, cx);
                // A save refused at once said why in a notice and wrote nothing.
                let saving = self
                    .models
                    .documents
                    .read(cx)
                    .snapshot(doc.id)
                    .is_some_and(|d| d.saving.is_some());
                if !saving
                    && self
                        .held(card)
                        .is_some_and(|h| matches!(h.wait, Wait::Saving(_)))
                {
                    self.could_not(
                        card,
                        phrase("Could not save", crate::STATUS_SAVE_FAILED),
                        cx,
                    );
                }
            }
            Operation::ImportTest { source, target } => {
                self.import_for(card, source.clone(), target.clone(), cx)
            }
            Operation::ExportTest { source, target } => {
                self.export_test_for(card, source.clone(), target.clone(), cx)
            }
            Operation::ExportRecord {
                id,
                format,
                path: given,
            } => self.export_record_for(card, id, *format, given.clone(), cx),
            Operation::SetSetting { key, value } => {
                self.set_setting_for(card, operation, approval, *key, value, cx)
            }
            Operation::ChooseDut { profile } => {
                self.choose_file_for(card, operation, approval, profile, true, cx)
            }
            Operation::ChooseBench { bench } => {
                self.choose_file_for(card, operation, approval, bench, false, cx)
            }
            Operation::ChooseTarget { target } => {
                use hbs_assist::operate::RunTargetChoice;
                let next = match target {
                    RunTargetChoice::Simulated => hbs_workspace::Target::Simulation,
                    RunTargetChoice::Bench => hbs_workspace::Target::Bench,
                };
                if next == hbs_workspace::Target::Simulation
                    && self
                        .models
                        .station
                        .read(cx)
                        .snapshot()
                        .bench
                        .connection
                        .is_some()
                {
                    // The person's choice refuses it so (the target prompt's answer).
                    self.could_not(
                        card,
                        phrase(
                            "Close the bench connection before simulation",
                            "시뮬레이션 전에 벤치 연결을 닫아야 함",
                        ),
                        cx,
                    );
                    return;
                }
                self.choose_target(next, cx);
                self.finish_facts(
                    card,
                    operation,
                    approval,
                    Facts::ChooseTarget { target: *target },
                    cx,
                );
            }
            _ => self.could_not(card, super::misrouted(), cx),
        }
    }

    /// `new_project` (3.2): the wizard at its first step with the three fields filled in; the
    /// card waits until the person creates the project or closes the wizard (4.3).
    fn open_wizard_for(
        &mut self,
        card: u64,
        folder: &Path,
        project: &str,
        profile: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(wizard) = self.new_project_at(folder, cx) else {
            self.could_not(card, phrase("Wizard not opened", "마법사를 열지 못함"), cx);
            return;
        };
        self.in_main_window(cx, |_, window, cx| {
            wizard.update(cx, |w, cx| w.fill_names(project, profile, window, cx))
        });
        let subscription = cx.subscribe(
            &wizard,
            move |this, _, event: &hbs_view_dut::NewProjectEvent, cx| {
                this.wizard_answered(card, event, cx)
            },
        );
        self.card_waits(
            card,
            hbs_assist::operate::CardWait::Wizard,
            super::run::Window::Wizard,
            Some(subscription),
            cx,
        );
    }

    fn wizard_answered(
        &mut self,
        card: u64,
        event: &hbs_view_dut::NewProjectEvent,
        cx: &mut Context<Self>,
    ) {
        let Some(held) = self.held(card) else {
            return;
        };
        let (operation, approval) = (
            held.operation.clone(),
            held.approval.unwrap_or(Approval::None),
        );
        match event {
            hbs_view_dut::NewProjectEvent::Cancel => {
                self.could_not(card, phrase("Wizard closed", "마법사를 닫음"), cx)
            }
            hbs_view_dut::NewProjectEvent::Created(made) => {
                if !self.card_resumes(card, cx) {
                    return;
                }
                let project = made
                    .root
                    .file_name()
                    .and_then(|n| n.to_str())
                    .and_then(text);
                let profile = chosen_name(&made.profile, ".dut.toml").and_then(text);
                match project.zip(profile) {
                    Some((project, profile)) => self.finish_facts(
                        card,
                        &operation,
                        approval,
                        Facts::NewProject { project, profile },
                        cx,
                    ),
                    None => self.could_not(card, super::unwritable("project, profile"), cx),
                }
            }
        }
    }

    /// `open_example` (3.2): the welcome page's example, made in a new folder under `folder`
    /// (the argument `given`). Its failure names what it made below `folder` from there
    /// ([`example_words`]).
    fn open_example_for(
        &mut self,
        card: u64,
        folder: PathBuf,
        given: String,
        cx: &mut Context<Self>,
    ) {
        if let Some(held) = &mut self.operate.held {
            held.wait = Wait::Writing;
        }
        let made =
            cx.background_spawn(async move { hbs_workspace::create_welcome_example(&folder) });
        cx.spawn(async move |this, cx| {
            let made = made.await;
            let _ = this.update(cx, |this, cx| {
                let Some(held) = this.held(card) else {
                    return;
                };
                let (operation, approval) = (
                    held.operation.clone(),
                    held.approval.unwrap_or(Approval::None),
                );
                match made {
                    Ok(example) => match this.open_example_project(&example, cx) {
                        Ok(()) => match example
                            .root
                            .file_name()
                            .and_then(|n| n.to_str())
                            .and_then(text)
                        {
                            Some(project) => this.finish_facts(
                                card,
                                &operation,
                                approval,
                                Facts::OpenExample { project },
                                cx,
                            ),
                            None => this.could_not(card, super::unwritable("project.name"), cx),
                        },
                        Err((_, reason)) => {
                            this.could_not(card, example_words(&reason, &given), cx)
                        }
                    },
                    Err(why) => {
                        let reason = example_words(&super::localized(&why), &given);
                        this.could_not(card, reason, cx)
                    }
                }
            });
        })
        .detach();
    }

    /// `import_test` (3.2, 4.4 (b)): the person's import's conversion, proposed as a new file in
    /// the review; nothing is written until the person accepts it. The arguments' own reasons
    /// were said before the approval ([`import_state`]).
    fn import_for(&mut self, card: u64, source: String, target: String, cx: &mut Context<Self>) {
        let Some(from) = self.selected_file(card, 0) else {
            self.could_not(card, super::misrouted(), cx);
            return;
        };
        let root = self.project_root(cx);
        if let Some(held) = &mut self.operate.held {
            held.wait = Wait::Writing;
        }
        let registry = self.format_registry(cx);
        let argument = source.clone();
        let read = cx.background_spawn(async move {
            let (bytes, _) = hbs_workspace::scenario_file::read_held(
                &from,
                Format::Hbt,
                registry.as_ref().map(|r| r.registry.as_ref()),
            )
            .map_err(|e| file_error(&e, &[(from.path(), argument.as_str())], root.as_deref()))?;
            hbs_text::TextDocument::parse(&bytes).map(Arc::new).map_err(
                |hbs_text::TextError::InvalidUtf8 { valid_up_to, .. }| {
                    render(|lang| {
                        let valid = hbs_schema::byte_size(
                            crate::text::model_language(lang),
                            valid_up_to as u64,
                        );
                        hbs_ui::ui_format!(
                            lang,
                            "The converted text is not UTF-8 (valid up to {valid})",
                            "변환한 글이 UTF-8이 아님 ({valid}까지 유효)"
                        )
                    })
                },
            )
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            let _ = this.update(cx, |this, cx| {
                let Some(held) = this.held(card) else {
                    return;
                };
                let (operation, approval) = (
                    held.operation.clone(),
                    held.approval.unwrap_or(Approval::None),
                );
                let converted = match read {
                    Ok(text) => text,
                    Err(reason) => {
                        this.could_not(card, reason, cx);
                        return;
                    }
                };
                let proposal = NewFileProposal {
                    card,
                    target: target.clone(),
                    text: converted,
                    source,
                };
                let proposed = this
                    .models
                    .assist
                    .update(cx, |m, cx| m.propose_new_file(proposal, cx));
                match proposed {
                    Ok(()) => match text(target) {
                        Some(target) => this.finish_facts(
                            card,
                            &operation,
                            approval,
                            Facts::ImportTest { target },
                            cx,
                        ),
                        None => this.could_not(card, super::unwritable("target"), cx),
                    },
                    Err(error) => {
                        let message = super::refusal_text(error);
                        this.could_not(
                            card,
                            render(|lang| {
                                message.text(crate::text::model_language(lang)).to_owned()
                            }),
                            cx,
                        )
                    }
                }
            });
        })
        .detach();
    }

    /// `export_test` (3.2): the person's export's conversion and write; never over a file. The
    /// arguments' own reasons were said before the approval (a target there already among them).
    fn export_test_for(
        &mut self,
        card: u64,
        source: String,
        target: String,
        cx: &mut Context<Self>,
    ) {
        let (Some(input), Some(output)) =
            (self.selected_file(card, 0), self.selected_file(card, 1))
        else {
            self.could_not(card, super::misrouted(), cx);
            return;
        };
        let open = self.selected_document(Some(&input), cx);
        let registry = self.format_registry(cx);
        let root = self.project_root(cx);
        if let Some(held) = &mut self.operate.held {
            held.wait = Wait::Writing;
        }
        let given = target.clone();
        let wrote = cx.background_spawn(async move {
            let selected = registry.as_ref().map(|r| r.registry.as_ref());
            let made = match &open {
                Some(doc) => hbs_workspace::scenario_file::format_of(&doc.path).and_then(|from| {
                    hbs_workspace::scenario_file::prepare(from, &doc.text, Format::Csv, selected)
                }),
                None => hbs_workspace::scenario_file::read_held(&input, Format::Csv, selected),
            };
            made.and_then(|(bytes, _)| {
                hbs_workspace::scenario_file::publish(output.path(), Format::Csv, &bytes)
            })
            .map_err(|error| {
                // The two files by their arguments, a temporary file left by its place (7).
                let named = [
                    (input.path(), source.as_str()),
                    (output.path(), given.as_str()),
                ];
                file_error(&error, &named, root.as_deref())
            })
        });
        cx.spawn(async move |this, cx| {
            let wrote = wrote.await;
            let _ = this.update(cx, |this, cx| {
                let Some(held) = this.held(card) else {
                    return;
                };
                let (operation, approval) = (
                    held.operation.clone(),
                    held.approval.unwrap_or(Approval::None),
                );
                // The chosen file by the argument it was given (7): an absolute path as the
                // agent wrote it, inside the project or not, and a project path as it is.
                match (wrote, text(target)) {
                    (Ok(()), Some(target)) => this.finish_facts(
                        card,
                        &operation,
                        approval,
                        Facts::ExportTest { target },
                        cx,
                    ),
                    (Ok(()), None) => this.could_not(card, super::unwritable("target"), cx),
                    (Err(reason), _) => this.could_not(card, reason, cx),
                }
            });
        })
        .detach();
    }

    /// `export_record` (3.2): the results' export of one record of the history, never over a
    /// file: the record read on the background executor as the results view reads it
    /// (`RunResults::read_from`, without opening it in the results view), the export's judgment
    /// of the results view for that record (`ResultsView::export_reason`), then
    /// `Runs::export_record` without `replace`. A target there already was the check's reason,
    /// before the approval ([`target_free`]).
    fn export_record_for(
        &mut self,
        card: u64,
        id: &str,
        format: hbs_assist::operate::RecordFormat,
        given: String,
        cx: &mut Context<Self>,
    ) {
        let Some(folder) = self.record_folder(id, cx) else {
            let reason = no_record(id);
            self.finish(
                card,
                hbs_assist::operate::Outcome::Unavailable { card, reason },
                cx,
            );
            return;
        };
        if let Some(held) = &mut self.operate.held {
            held.wait = Wait::Looking;
        }
        let kind = match format {
            hbs_assist::operate::RecordFormat::Junit => {
                hbs_runs::ExportKind::Report(hbs_runs::ExportFormat::Junit)
            }
            hbs_assist::operate::RecordFormat::Csv => {
                hbs_runs::ExportKind::Report(hbs_runs::ExportFormat::Csv)
            }
            hbs_assist::operate::RecordFormat::Lines => hbs_runs::ExportKind::Lines,
        };
        let id = id.to_owned();
        let root = self.project_root(cx);
        let read = cx.background_spawn(async move {
            let physical = super::paths::record_directory(&folder, &id)?;
            // The record's places in the open project (7; judgment J84).
            let record = hbs_runs::RunResults::read_from(&physical).map_err(|error| {
                super::spoken(|lang| {
                    error.message_with_paths(lang, |path| {
                        place_in(lang, root.as_deref(), path, role::RUN_RECORD)
                    })
                })
            })?;
            Ok((Arc::from(physical), record))
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            let _ = this.update(cx, |this, cx| {
                this.export_read_record(card, kind, given, read, cx)
            });
        })
        .detach();
    }

    /// The record `export_record` exports was read: the results view's judgment of its export,
    /// then the write that never replaces a file.
    fn export_read_record(
        &mut self,
        card: u64,
        kind: hbs_runs::ExportKind,
        given: String,
        read: Result<(Arc<Path>, Arc<hbs_runs::RunResults>), Words>,
        cx: &mut Context<Self>,
    ) {
        let Some(held) = self
            .held(card)
            .filter(|held| matches!(held.wait, Wait::Looking))
        else {
            return;
        };
        let (operation, approval) = (
            held.operation.clone(),
            held.approval.unwrap_or(Approval::None),
        );
        let (folder, results) = match read {
            Ok(read) => read,
            Err(reason) => {
                self.could_not(card, reason, cx);
                return;
            }
        };
        // The results view's export judgment, called for this one record (3.2).
        let refused = match self.results_view() {
            Some(view) => view.read(cx).export_reason(Some(&results)),
            None => Some(hbs_ui::UiPhrase::new(
                "No record selected",
                "고른 기록 없음",
            )),
        };
        if let Some(why) = refused {
            let reason = phrase(why.english, why.korean);
            self.finish(
                card,
                hbs_assist::operate::Outcome::Unavailable { card, reason },
                cx,
            );
            return;
        }
        let Some(selected) = self.selected_file(card, 0) else {
            self.could_not(card, super::misrouted(), cx);
            return;
        };
        let target: Arc<Path> = Arc::from(selected.path());
        let wrote = self.models.runs.update(cx, |runs, cx| {
            runs.export_record(folder.clone(), results, kind, target.clone(), None, cx)
        });
        cx.spawn(async move |this, cx| {
            let wrote = wrote.await;
            drop(selected);
            let _ = this.update(cx, |this, cx| {
                if this
                    .held(card)
                    .is_none_or(|held| !matches!(held.wait, Wait::Looking))
                {
                    return;
                }
                // The chosen file by the argument it was given (7), as `export_test`'s.
                match (wrote, text(given.clone())) {
                    (Ok(()), Some(path)) => this.finish_facts(
                        card,
                        &operation,
                        approval,
                        Facts::ExportRecord { path },
                        cx,
                    ),
                    (Ok(()), None) => this.could_not(card, super::unwritable("path"), cx),
                    // Never over a file (3.2): a file made meanwhile is the target's.
                    (Err(hbs_runs::ExportFailure::Exists { .. }), _) => {
                        this.could_not(card, target_exists(&given), cx)
                    }
                    (Err(error), _) => {
                        let root = this.project_root(cx);
                        let reason =
                            export_failure(&error, &target, &given, &folder, root.as_deref());
                        this.could_not(card, reason, cx)
                    }
                }
            });
        })
        .detach();
    }

    /// The run folder of the history's record `id` (its folder's name), as the results panel
    /// lists it.
    pub(super) fn record_folder(&self, id: &str, cx: &gpui::App) -> Option<Arc<Path>> {
        let runs = self.models.runs.read(cx).snapshot();
        match &runs.history {
            hbs_runs::HistoryState::Ready(entries) => entries
                .iter()
                .find(|entry| entry.folder.file_name().and_then(|n| n.to_str()) == Some(id))
                .map(|entry| entry.folder.clone()),
            _ => None,
        }
    }

    /// `set_setting` (3.2): the settings window's item, the same checks in the same order:
    /// the file, the field's input check, the workspace's write and its refusal.
    fn set_setting_for(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        key: hbs_assist::operate::LookSetting,
        value: &hbs_assist::operate::SettingInput,
        cx: &mut Context<Self>,
    ) {
        use hbs_view_settings::SettingChange;
        let refused = |refusal: &hbs_view_settings::FieldRefusal| {
            render(|lang| hbs_view_settings::refused_text_in(lang, refusal))
        };
        let (setting, change) = match setting_change(key, value) {
            Ok(made) => made,
            Err(reason) => {
                self.finish(
                    card,
                    hbs_assist::operate::Outcome::Unavailable { card, reason },
                    cx,
                );
                return;
            }
        };
        let written = self.models.settings.update(cx, |s, cx| match change {
            SettingChange::Set(value) => s.set(setting.key(), value, cx),
            SettingChange::Reset => s.reset(setting.key(), cx),
        });
        match written {
            Ok(()) => self.finish_facts(
                card,
                operation,
                approval,
                Facts::SetSetting {
                    key,
                    value: value.clone(),
                },
                cx,
            ),
            Err(error) => {
                let refusal = hbs_view_settings::field_refusal(&error);
                self.finish(
                    card,
                    hbs_assist::operate::Outcome::Unavailable {
                        card,
                        reason: refused(&refusal),
                    },
                    cx,
                );
            }
        }
    }

    /// `choose_dut`, `choose_bench` (3.2): the status bar's choice of a file of the project's
    /// list by its name.
    fn choose_file_for(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        name: &str,
        dut: bool,
        cx: &mut Context<Self>,
    ) {
        let path = match self.file_choice(name, dut, cx) {
            Ok(path) => path,
            Err(reason) => {
                self.finish(
                    card,
                    hbs_assist::operate::Outcome::Unavailable { card, reason },
                    cx,
                );
                return;
            }
        };
        let kind = if dut {
            hbs_shell::ContextChoice::Dut
        } else {
            hbs_shell::ContextChoice::Bench
        };
        self.change_wiring(kind, path.clone(), cx);
        let context = self.models.context.read(cx).snapshot();
        let chosen = if dut {
            context.dut.clone()
        } else {
            context.bench.clone()
        };
        if chosen.as_deref() != Some(&*path) {
            // The person's own prompt (the outgoing wiring is not confirmed safe) answers it.
            self.could_not(card, phrase("Change wiring", "배선 변경"), cx);
            return;
        }
        let Some(named) = text(name) else {
            self.could_not(card, super::unwritable("name"), cx);
            return;
        };
        let facts = if dut {
            Facts::ChooseDut { profile: named }
        } else {
            Facts::ChooseBench { bench: named }
        };
        self.finish_facts(card, operation, approval, facts, cx);
    }

    /// The files of the open project's scan, as absolute paths.
    pub(super) fn project_files(&self, cx: &gpui::App) -> Vec<Arc<Path>> {
        let state = self.models.project.read(cx).state();
        let snapshot = match &*state {
            hbs_workspace::ProjectState::Ready(snapshot)
            | hbs_workspace::ProjectState::Scanning {
                previous: Some(snapshot),
                ..
            } => snapshot.clone(),
            _ => return Vec::new(),
        };
        snapshot
            .files()
            .iter()
            .filter_map(|file| {
                let entry = snapshot.entries().get(file.entry as usize)?;
                Some(Arc::from(snapshot.root().join(&entry.path)))
            })
            .collect()
    }

    /// The document events an operation waits for: its tab opened, its file made, its save.
    pub(super) fn operate_document(
        &mut self,
        event: &hbs_workspace::DocumentEvent,
        cx: &mut Context<Self>,
    ) {
        use hbs_workspace::DocumentEvent as E;
        let Some(held) = &self.operate.held else {
            return;
        };
        let card = held.card;
        let (operation, approval) = (
            held.operation.clone(),
            held.approval.unwrap_or(Approval::None),
        );
        let given = match &*operation {
            Operation::OpenDocument { path }
            | Operation::NewTest { path }
            | Operation::SaveDocument { path } => path.clone(),
            _ => return,
        };
        let named = || text(given.clone());
        match (&held.wait, event) {
            (Wait::Opening(waiting), E::Opened { request, .. }) if waiting == request => {
                let already_open = self.operate.opened_before;
                match named() {
                    Some(path) => self.finish_facts(
                        card,
                        &operation,
                        approval,
                        Facts::OpenDocument { path, already_open },
                        cx,
                    ),
                    None => self.could_not(card, super::unwritable("path"), cx),
                }
            }
            (
                Wait::Opening(waiting),
                E::OpenFailed {
                    request,
                    path,
                    error,
                },
            ) if waiting == request => {
                // The file by the project path the operation gave (3's paths).
                let error = error.clone();
                let given = Path::new(&given);
                self.could_not(
                    card,
                    render(|lang| crate::text::open_failed_text_in(lang, given, &error)),
                    cx,
                )
            }
            (Wait::Creating(at), E::Created { id, .. })
                if self
                    .models
                    .documents
                    .read(cx)
                    .snapshot(*id)
                    .is_some_and(|d| *d.path == **at) =>
            {
                match named() {
                    Some(path) => {
                        self.finish_facts(card, &operation, approval, Facts::NewTest { path }, cx)
                    }
                    None => self.could_not(card, super::unwritable("path"), cx),
                }
            }
            (Wait::Creating(at), E::CreateFailed { path, failure, .. }) if **path == **at => {
                let failure = failure.clone();
                let given = Path::new(&given);
                self.could_not(
                    card,
                    render(|lang| crate::text::create_failed_text_in(lang, given, &failure)),
                    cx,
                )
            }
            (Wait::Saving(doc), E::Saved { id, .. }) if id == doc => match named() {
                Some(path) => {
                    self.finish_facts(card, &operation, approval, Facts::SaveDocument { path }, cx)
                }
                None => self.could_not(card, super::unwritable("path"), cx),
            },
            (Wait::Saving(doc), E::SaveFailed { id, error, .. }) if id == doc => {
                // A temporary file the save left, by its place in the open project (7).
                let error = error.clone();
                let root = self.project_root(cx);
                self.could_not(
                    card,
                    render(|lang| {
                        let model = crate::text::model_language(lang);
                        crate::text::save_error_text_with_paths(lang, &error, &|path| {
                            place_in(model, root.as_deref(), path, role::TEMPORARY_FILE)
                        })
                    }),
                    cx,
                )
            }
            _ => {}
        }
    }
}

/// The settings window's own reading of a setting operation's value (AIC-S's order:
/// `appearance_change`): the setting and its change, or the window's refusal.
pub(super) fn setting_change(
    key: hbs_assist::operate::LookSetting,
    value: &hbs_assist::operate::SettingInput,
) -> Result<
    (
        hbs_view_settings::AppearanceSetting,
        hbs_view_settings::SettingChange,
    ),
    Words,
> {
    use hbs_assist::operate::{LookSetting, SettingInput};
    use hbs_view_settings::AppearanceSetting;
    let setting = match key {
        LookSetting::ThemeMode => AppearanceSetting::ThemeMode,
        LookSetting::UiFontSize => AppearanceSetting::UiFontSize,
        LookSetting::ContentFontSize => AppearanceSetting::ContentFontSize,
        LookSetting::Language => AppearanceSetting::Language,
    };
    let typed = match value {
        SettingInput::Text(text) => text.clone(),
        SettingInput::Integer(n) => n.to_string(),
    };
    hbs_view_settings::appearance_change(setting, &typed)
        .map(|change| (setting, change))
        .map_err(|refusal| render(|lang| hbs_view_settings::refused_text_in(lang, &refusal)))
}

impl Assembly {
    /// The file of the project's list the status bar's picker chooses for `name` (3.2), or the
    /// operation's reason: `프로젝트에 없는 DUT 프로필 {name}` / `프로젝트에 없는 벤치 파일 {name}`.
    pub(super) fn file_choice(
        &self,
        name: &str,
        dut: bool,
        cx: &gpui::App,
    ) -> Result<Arc<Path>, Words> {
        let suffix = if dut { ".dut.toml" } else { ".bench.toml" };
        self.project_files(cx)
            .into_iter()
            .find(|path| chosen_name(path, suffix).is_some_and(|n| n == name))
            .ok_or_else(|| {
                if dut {
                    render(|lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "No such DUT profile in the project {name}",
                            "프로젝트에 없는 DUT 프로필 {name}"
                        )
                    })
                } else {
                    render(|lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "No such bench file in the project {name}",
                            "프로젝트에 없는 벤치 파일 {name}"
                        )
                    })
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review FU3 A-F1 (`export_record`'s `InsideRecord`, `Write`, `Input`): an export's failure
    /// names the chosen file by the argument given, the record and its input copies by their
    /// place in the open project (`실행 기록` outside it), a temporary file left by its place
    /// (`임시 파일` outside it). The open folder is a subfolder of the project, so the record
    /// store beside the project file above it is outside. Catches a final name (`\\?\…`), the
    /// record folder or the store written by its path, and the chosen file named by its link's
    /// destination.
    #[test]
    fn an_export_failure_names_the_target_by_its_argument_and_the_store_by_its_place() {
        let store = Path::new(r"\\?\C:\EXAMPLE\project\.hbstudio\runs");
        let folder = store.join("r1");
        let target = Path::new(r"\\?\C:\EXAMPLE\linked-destination\out.csv");
        let left = Path::new(r"\\?\C:\EXAMPLE\linked-destination\.out.tmp");
        let root = Path::new(r"C:\EXAMPLE\project\opened");
        let failures = [
            hbs_runs::ExportFailure::InsideRecord {
                path: folder.join("out.csv").into(),
                folder: folder.as_path().into(),
            },
            hbs_runs::ExportFailure::Write {
                path: target.into(),
                step: hbs_runs::ExportStep::Replace,
                detail: "EXAMPLE system".into(),
                leftover: Some((left.to_owned(), "EXAMPLE system".into())),
            },
            hbs_runs::ExportFailure::Input {
                digest: hbs_schema::Digest::new(&format!("sha256:{}", "0".repeat(64))).unwrap(),
                cause: Some(hbs_runs::ResultsError::Read {
                    path: store.into(),
                    detail: hbs_schema::human_text!("EXAMPLE system", "EXAMPLE system"),
                }),
            },
        ];
        for failure in &failures {
            let words = export_failure(failure, target, "out.csv", &folder, Some(root));
            for message in [&words.en, &words.ko] {
                assert!(!message.contains(r"C:\EXAMPLE"), "{message}");
            }
            let wanted = match failure {
                hbs_runs::ExportFailure::Write { .. } => ["out.csv", "Temporary file"],
                _ => ["Run record", "Run record"],
            };
            for want in wanted {
                assert!(words.en.contains(want), "{}", words.en);
            }
        }
        let inside = export_failure(
            &failures[2],
            target,
            "out.csv",
            &folder,
            Some(Path::new(r"C:\EXAMPLE\project")),
        );
        assert!(inside.en.contains(r".hbstudio\runs"), "{}", inside.en);
    }

    /// Judgment J96 6 (contract 59, 7's 「모든 글」): `open_example`'s failure names what the app
    /// made below the folder the operation gave from that folder, the folder as given with or
    /// without its last separator, and never by the absolute path the app joined; a real failure
    /// (the example's folder there already) is told so too. Catches the joined absolute path in
    /// the operation's words, and another location's words cut.
    #[test]
    fn an_examples_failure_names_what_it_made_from_the_given_folder() {
        for given in [r"C:\EXAMPLE\parent", r"C:\EXAMPLE\parent\"] {
            let at = r"C:\EXAMPLE\parent\hbstudio-example";
            let words = Words {
                en: format!(
                    r"{at}\welcome.hbt · EXAMPLE system · Remaining folder {at}: EXAMPLE system · C:\EXAMPLE\other"
                ),
                ko: format!(r"{at}\welcome.hbt · EXAMPLE system · 남은 폴더 {at}: EXAMPLE system"),
            };
            assert_eq!(
                example_words(&words, given),
                Words {
                    en: r"hbstudio-example\welcome.hbt · EXAMPLE system · Remaining folder hbstudio-example: EXAMPLE system · C:\EXAMPLE\other".into(),
                    ko: r"hbstudio-example\welcome.hbt · EXAMPLE system · 남은 폴더 hbstudio-example: EXAMPLE system".into(),
                },
                "{given}"
            );
        }
        let scratch = hbs_testkit::scratch_dir("operate-example-EXAMPLE");
        let made = hbs_workspace::create_welcome_example(&scratch).unwrap();
        let Err(refused) = hbs_workspace::create_welcome_example(&scratch) else {
            panic!("a second example in the same folder is refused");
        };
        let given = scratch.display().to_string();
        let told = example_words(&super::super::localized(&refused), &given);
        for message in [&told.en, &told.ko] {
            assert!(message.starts_with("hbstudio-example · "), "{message}");
            assert!(!message.contains(&given), "{message}");
        }
        assert!(made.root.is_dir());
        std::fs::remove_dir_all(scratch).unwrap();
    }

    /// Review BB3-FN F5 (contract 59, 3, 4.1): `import_test`'s and the exports' arguments whose
    /// own reason the check knows: a source that is no test file by its name, a source that is
    /// not there (a project path `프로젝트에 없는 파일`; an absolute one by the argument with the
    /// system's own "not found"), a target there already (`파일이 이미 있음`, `대상이 이미 있음`).
    /// Catches each let through to the approval, the selection's final name in a reason, and the
    /// words other than `ux.md`'s.
    #[cfg(windows)]
    #[test]
    fn an_imports_and_an_exports_arguments_are_judged_before_the_approval() {
        let project = hbs_testkit::scratch_dir("operate-import-EXAMPLE");
        for name in ["old.csv", "old.txt", "t.hbt"] {
            std::fs::write(project.join(name), b"EXAMPLE").unwrap();
        }
        let held = |name: &str| {
            Some(Arc::new(
                hbs_workspace::HeldPath::open(&project.join(name), false).unwrap(),
            ))
        };
        let checked = |source: &str, target: &str| super::super::paths::Checked {
            files: vec![held(source), held(target)],
            ..Default::default()
        };
        let words = |en: &str, ko: &str| Words {
            en: en.into(),
            ko: ko.into(),
        };
        assert_eq!(
            import_state("old.txt", "new.hbt", &checked("old.txt", "new.hbt"), None),
            Err(words(
                "Choose a .hbt or CSV test file",
                "테스트 .hbt 또는 CSV 파일을 고르세요"
            ))
        );
        assert_eq!(
            import_state(
                "missing.csv",
                "new.hbt",
                &checked("missing.csv", "new.hbt"),
                None
            ),
            Err(words(
                "No such file in the project missing.csv",
                "프로젝트에 없는 파일 missing.csv"
            ))
        );
        let gone = project.join("gone.csv").display().to_string();
        let refused =
            import_state(&gone, "new.hbt", &checked("gone.csv", "new.hbt"), None).unwrap_err();
        let rust = std::io::Error::from(std::io::ErrorKind::NotFound).to_string();
        for message in [&refused.en, &refused.ko] {
            assert!(message.contains(&gone), "{message}");
            assert!(!message.contains(r"\\?\"), "{message}");
            assert!(!message.contains(&rust), "{message}");
        }
        assert_eq!(
            import_state("old.csv", "t.hbt", &checked("old.csv", "t.hbt"), None),
            Err(words("File already exists t.hbt", "파일이 이미 있음 t.hbt"))
        );
        assert_eq!(
            import_state("old.csv", "new.hbt", &checked("old.csv", "new.hbt"), None),
            Ok(())
        );
        let export = checked("old.csv", "t.hbt");
        assert_eq!(
            target_free(export.files.get(1), "t.hbt"),
            Err(words(
                "Target already exists t.hbt",
                "대상이 이미 있음 t.hbt"
            ))
        );
        assert!(target_free(export.files.first(), "old.csv").is_err());
        let free = checked("old.csv", "new.csv");
        assert_eq!(target_free(free.files.get(1), "new.csv"), Ok(()));
        drop((export, free));
        std::fs::remove_dir_all(project).unwrap();
    }

    /// Review FU3 A-F1 (`import_test`, `export_test`): a test file's read failure names the
    /// selected file by the argument given, never by the final name the selection was held at
    /// (a link's destination the agent did not give), and a temporary file left outside the
    /// project by its role. Catches `\\?\…` names and the link's destination in the reason.
    #[test]
    fn a_file_error_names_the_selection_by_its_argument() {
        use hbs_workspace::scenario_file::FileError;
        let held = Path::new(r"\\?\C:\EXAMPLE\linked-destination\a.csv");
        let read = FileError::Read(hbs_workspace::InputError::Read {
            path: held.to_owned(),
            detail: "EXAMPLE system".into(),
        });
        let words = file_error(&read, &[(held, r"C:\EXAMPLE\link\a.csv")], None);
        for message in [&words.en, &words.ko] {
            assert!(message.contains(r"C:\EXAMPLE\link\a.csv"), "{message}");
            assert!(!message.contains("linked-destination"), "{message}");
            assert!(message.contains("EXAMPLE system"), "{message}");
        }
    }
}

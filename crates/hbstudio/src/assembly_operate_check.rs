//! The look operations of the checks (contract 59, 3.1): `get_diagnostics`, the problems panel's
//! rows of an open document or of the project check, and `get_plan`, the plan the steps view and
//! the diagram derive. The facts are made of the same values the panel and the views draw: the
//! document's published analysis of its current revision, the project check's report, the
//! analysis' plan. Work in proportion to a document's size runs on the background executor.
use super::paths::{place_in, role};
use super::{Held, Wait, phrase, text, unwritable, word};
use crate::assembly::Assembly;
use gpui::{AppContext, Context};
use hbs_assist::operate::{
    Approval, DiagnosticFact, DiagnosticScope, DiagnosticsFacts, Facts, Freshness, Operation,
    PlanFacts, Severity, Words,
};
use hbs_schema::language::StatusWord;
use hbs_text::TextDocument;
use hbs_workspace::{CheckLayer, DocumentAnalysis, LayerReason, LayerState};
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::Arc;

/// The wire's severity of a diagnostic's (3.1: the problems panel's four).
fn severity(severity: hbs_schema::Severity) -> Severity {
    match severity {
        hbs_schema::Severity::Error => Severity::Error,
        hbs_schema::Severity::Warning => Severity::Warning,
        hbs_schema::Severity::Unresolved => Severity::Unresolved,
        hbs_schema::Severity::Hint => Severity::Hint,
    }
}

/// One diagnostic of `text` at the project path `path`, placed as the problems panel places it:
/// its 1-based line and column (Unicode scalars) of the start of its range, and the source of its
/// range as it is (contract 41's excerpt).
fn diagnostic(
    path: &hbs_assist::operate::Text,
    text: &TextDocument,
    found: &hbs_schema::Diagnostic,
) -> Result<DiagnosticFact, Words> {
    let place = text
        .position(found.range.start)
        .ok_or_else(|| unwritable("diagnostics[].line"))?;
    let line = u32::try_from(place.line)
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or_else(|| unwritable("diagnostics[].line"))?;
    let column = u32::try_from(place.column)
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or_else(|| unwritable("diagnostics[].column"))?;
    Ok(DiagnosticFact {
        path: path.clone(),
        line,
        column,
        severity: severity(found.severity),
        kind: text_of(found.kind.0, "diagnostics[].kind")?,
        excerpt: text
            .text(found.range)
            .ok_or_else(|| unwritable("diagnostics[].excerpt"))?
            .to_owned(),
    })
}

fn text_of(value: &str, member: &str) -> Result<hbs_assist::operate::Text, Words> {
    text(value).ok_or_else(|| unwritable(member))
}

/// The problems panel's line of a check layer that did not run, `{layer}: 쓸 수 없음({이유})`
/// (with the cause of a profile that could not be used), or `{layer}: 찾는 중` before the
/// analysis of the document's revision came; the bench layer names its DUT profile. A location
/// the cause names is a file of the open project by its path from the project's root, any other
/// by its role, `프로젝트 파일` or `프로필 입력` (contract 59, 7; judgment J84).
fn layer_line(
    layer: CheckLayer,
    reason: Option<&LayerReason>,
    profile: Option<&Path>,
    root: Option<&Path>,
) -> Words {
    let (_, english, korean) = hbs_view_problems::LAYERS[layer.index()];
    super::render(|lang| {
        let name = lang.label(english, korean);
        let label = match (layer, profile.and_then(Path::file_name)) {
            (CheckLayer::Bench, Some(file)) => format!("{name} · {}", file.to_string_lossy()),
            _ => name.to_owned(),
        };
        match reason {
            None => hbs_ui::ui_format!(lang, "{label}: Searching", "{label}: 찾는 중"),
            Some(reason) => {
                let language = crate::text::model_language(lang);
                let role = match reason {
                    LayerReason::ProjectFile(_) => role::PROJECT_FILE,
                    _ => role::PROFILE_INPUT,
                };
                let why = hbs_schema::language::unavailable(
                    language,
                    &hbs_workspace::layer_reason_with_paths(reason, language, &|path| {
                        place_in(language, root, path, role)
                    }),
                );
                format!("{label}: {why}")
            }
        }
    })
}

/// What the problems panel shows of one checked text: its rows in source order (the panel's
/// order: the range, then the layer) and the lines of its layers that did not run.
fn checked(
    path: &hbs_assist::operate::Text,
    text: &TextDocument,
    findings: &[hbs_workspace::Finding],
    layers: &[LayerState; 3],
    profile: Option<&Path>,
    root: Option<&Path>,
) -> Result<(Vec<DiagnosticFact>, Vec<Words>), Words> {
    let mut ordered: Vec<&hbs_workspace::Finding> = findings.iter().collect();
    ordered.sort_by_key(|f| {
        (
            f.diagnostic.range.start,
            f.diagnostic.range.end,
            f.layer.index(),
        )
    });
    let mut diagnostics = Vec::with_capacity(ordered.len());
    for found in ordered {
        diagnostics.push(diagnostic(path, text, &found.diagnostic)?);
    }
    let not_run = hbs_view_problems::LAYERS
        .iter()
        .filter_map(|(layer, _, _)| match &layers[layer.index()] {
            LayerState::Done => None,
            LayerState::Unavailable(reason) => {
                Some(layer_line(*layer, Some(reason), profile, root))
            }
        })
        .collect();
    Ok((diagnostics, not_run))
}

/// `Stale` when one of `ages` is (3.1: one freshness for the facts).
fn freshness_of(ages: &[hbs_workspace::Freshness]) -> Freshness {
    if ages.contains(&hbs_workspace::Freshness::Stale) {
        Freshness::Stale
    } else {
        Freshness::Current
    }
}

/// What a check look needs of the open document at a path: its text, its project path, and the
/// analysis of its current revision with the freshness of its layers (`None` before it came).
struct Looked {
    path: hbs_assist::operate::Text,
    text: Arc<TextDocument>,
    analysis: Option<(Arc<DocumentAnalysis>, [hbs_workspace::Freshness; 3])>,
    /// The open project's root: the words of a layer name its files from it.
    root: Option<Arc<Path>>,
}

impl Assembly {
    /// The open document at `path` as the problems panel and the views read it.
    fn looked(&self, card: u64, given: &str, cx: &gpui::App) -> Result<Looked, Words> {
        let doc = self
            .selected_document(self.selected_file(card, 0).as_deref(), cx)
            .ok_or_else(|| word(StatusWord::DocumentIsNotOpen))?;
        let shown = text_of(given, "path")?;
        let analysis = self.models.analysis().and_then(|analysis| {
            let analysis = analysis.read(cx);
            let published = analysis
                .snapshot(doc.id)
                .filter(|a| a.key.revision == doc.revision)?;
            let ages = analysis
                .now(doc.id)
                .map(|now| hbs_workspace::freshness(&published.key, &now))
                .unwrap_or([hbs_workspace::Freshness::Stale; 3]);
            Some((published, ages))
        });
        Ok(Looked {
            path: shown,
            text: doc.text.clone(),
            analysis,
            root: self.project_root(cx),
        })
    }

    pub(super) fn perform_check(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        cx: &mut Context<Self>,
    ) {
        match &**operation {
            Operation::GetDiagnostics { file: None } => self.check_project_for(card, cx),
            Operation::GetDiagnostics { file: Some(file) } | Operation::GetPlan { file, .. } => {
                let looked = match self.looked(card, file, cx) {
                    Ok(looked) => looked,
                    Err(reason) => {
                        self.could_not(card, reason, cx);
                        return;
                    }
                };
                let plan = matches!(**operation, Operation::GetPlan { .. });
                if let Some(held) = &mut self.operate.held {
                    held.wait = Wait::Looking;
                }
                let made = cx.background_spawn(async move {
                    if plan {
                        plan_facts(looked).map(Facts::GetPlan)
                    } else {
                        document_facts(looked).map(Facts::GetDiagnostics)
                    }
                });
                let operation = operation.clone();
                cx.spawn(async move |this, cx| {
                    let made = made.await;
                    let _ = this.update(cx, |this, cx| {
                        if this
                            .held(card)
                            .is_none_or(|held| !matches!(held.wait, Wait::Looking))
                        {
                            return;
                        }
                        match made {
                            Ok(facts) => this.finish_facts(card, &operation, approval, facts, cx),
                            Err(reason) => this.could_not(card, reason, cx),
                        }
                    });
                })
                .detach();
            }
            _ => self.could_not(card, super::misrouted(), cx),
        }
    }

    /// `get_diagnostics` without a file (3.1): the project check, as `hbstudio.problems.
    /// check_project` runs it (the problems panel comes forward without the focus and shows its
    /// project section), then the facts of its report once the check ended.
    fn check_project_for(&mut self, card: u64, cx: &mut Context<Self>) {
        let (Some(analysis), Some(view)) = (self.models.analysis().cloned(), self.problems_view())
        else {
            self.could_not(card, super::one_line(&self.fixed.no_packs), cx);
            return;
        };
        let check = analysis.read(cx).project_check();
        let started = self.in_main_window(cx, |shell, w, cx| {
            shell
                .update(cx, |shell, cx| {
                    shell.activate_panel(crate::PANEL_PROBLEMS, false, w, cx)
                })
                .map(|()| view.update(cx, |view, cx| view.check_project(w, cx)))
        });
        match started {
            None => self.could_not(card, phrase("No window", "창 없음"), cx),
            // The panel could not come forward: the command's notice says so and checks nothing.
            Some(Err(error)) => self.could_not(card, super::render(|lang| error.text_in(lang)), cx),
            Some(Ok(Err(refusal))) => self.could_not(
                card,
                super::render(|lang| hbs_view_problems::project_refusal_text_in(lang, &refusal)),
                cx,
            ),
            Some(Ok(Ok(()))) => {
                let changed = cx.subscribe(
                    &check,
                    move |this, _, event: &hbs_workspace::ProjectCheckEvent, cx| {
                        let hbs_workspace::ProjectCheckEvent::Changed(snapshot) = event;
                        this.project_checked(card, snapshot.clone(), cx)
                    },
                );
                if let Some(held) = self.operate.held.as_mut().filter(|h| h.card == card) {
                    held.wait = Wait::ProjectCheck { _changed: changed };
                }
                // A check that ended at once (no test file) changed before the subscription.
                let snapshot = check.read(cx).snapshot();
                self.project_checked(card, snapshot, cx);
            }
        }
    }

    /// The project check changed while the held card waits for it: its report once it ended, or
    /// the panel's refusal.
    fn project_checked(
        &mut self,
        card: u64,
        snapshot: Arc<hbs_workspace::ProjectCheckSnapshot>,
        cx: &mut Context<Self>,
    ) {
        let Some(Held {
            operation,
            approval,
            wait: Wait::ProjectCheck { .. },
            ..
        }) = self.held(card)
        else {
            return;
        };
        let (operation, approval) = (operation.clone(), approval.unwrap_or(Approval::None));
        match &snapshot.phase {
            hbs_workspace::ProjectCheckPhase::Running => {}
            hbs_workspace::ProjectCheckPhase::Refused(refusal) => {
                let refusal = refusal.clone();
                self.could_not(
                    card,
                    super::render(|lang| {
                        hbs_view_problems::project_refusal_text_in(lang, &refusal)
                    }),
                    cx,
                );
            }
            hbs_workspace::ProjectCheckPhase::Idle => {
                let Some(report) = snapshot.report.clone() else {
                    self.could_not(card, word(StatusWord::OutcomeUnknown), cx);
                    return;
                };
                let root = self.project_root(cx);
                let freshness = snapshot.freshness;
                if let Some(held) = &mut self.operate.held {
                    held.wait = Wait::Looking;
                }
                let made = cx.background_spawn(async move {
                    project_facts(&report, root.as_deref(), freshness)
                });
                cx.spawn(async move |this, cx| {
                    let made = made.await;
                    let _ = this.update(cx, |this, cx| {
                        if this
                            .held(card)
                            .is_none_or(|held| !matches!(held.wait, Wait::Looking))
                        {
                            return;
                        }
                        match made {
                            Ok(facts) => this.finish_facts(
                                card,
                                &operation,
                                approval,
                                Facts::GetDiagnostics(facts),
                                cx,
                            ),
                            Err(reason) => this.could_not(card, reason, cx),
                        }
                    });
                })
                .detach();
            }
        }
    }
}

/// `get_diagnostics` of an open document (3.1, scope `document`): the problems panel's group of
/// it. Before the analysis of its revision came the panel's layers say `찾는 중` and it has no
/// row; nothing of it is current.
fn document_facts(looked: Looked) -> Result<DiagnosticsFacts, Words> {
    let Some((analysis, ages)) = &looked.analysis else {
        return Ok(DiagnosticsFacts {
            scope: DiagnosticScope::Document,
            freshness: Freshness::Stale,
            diagnostics: Vec::new(),
            not_run: hbs_view_problems::LAYERS
                .iter()
                .map(|(layer, _, _)| layer_line(*layer, None, None, None))
                .collect(),
        });
    };
    let (diagnostics, not_run) = checked(
        &looked.path,
        &looked.text,
        &analysis.findings,
        &analysis.layers,
        analysis.profile.as_deref(),
        looked.root.as_deref(),
    )?;
    Ok(DiagnosticsFacts {
        scope: DiagnosticScope::Document,
        freshness: freshness_of(ages),
        diagnostics,
        not_run,
    })
}

/// `get_diagnostics` of the project (3.1, scope `project`): the rows of the project check's
/// report, file by file in its order, with the lines of each file's layers that did not run
/// and of each file it could not read, then the files past its bound.
fn project_facts(
    report: &hbs_workspace::ProjectCheckReport,
    root: Option<&Path>,
    freshness: Option<hbs_workspace::Freshness>,
) -> Result<DiagnosticsFacts, Words> {
    let mut diagnostics = Vec::new();
    let mut not_run = Vec::new();
    for file in report.files.iter() {
        let path = super::look::project_path_of(root, &file.path)
            .and_then(text)
            .ok_or_else(|| unwritable("diagnostics[].path"))?;
        match &file.check {
            hbs_workspace::FileCheck::Checked {
                text,
                findings,
                layers,
                profile,
            } => {
                let (rows, lines) =
                    checked(&path, text, findings, layers, profile.as_deref(), root)?;
                diagnostics.extend(rows);
                not_run.extend(lines.into_iter().map(|line| Words {
                    en: format!("{} · {}", path.as_str(), line.en),
                    ko: format!("{} · {}", path.as_str(), line.ko),
                }));
            }
            hbs_workspace::FileCheck::NotRead(error) => {
                let line = super::render(|lang| hbs_view_problems::not_read_text_in(lang, error));
                not_run.push(Words {
                    en: format!("{} · {}", path.as_str(), line.en),
                    ko: format!("{} · {}", path.as_str(), line.ko),
                });
            }
        }
    }
    if report.left > 0 {
        not_run.push(super::render(|lang| {
            hbs_view_problems::over_limit_text_in(lang, report.limit, report.left)
        }));
    }
    Ok(DiagnosticsFacts {
        scope: DiagnosticScope::Project,
        // A report without its freshness is of nothing current.
        freshness: freshness.map_or(Freshness::Stale, |f| freshness_of(&[f])),
        diagnostics,
        not_run,
    })
}

/// `get_plan` (3.1): the plan the analysis of the document's current revision derived with the
/// workspace's DUT profile (the plan the steps view and the diagram are made of), written as the
/// standard plan text (`hbs_plan::render`, contract 41's `plan`), with its diagnostics. No plan:
/// the problems panel's lines of the layers that did not run say why.
fn plan_facts(looked: Looked) -> Result<PlanFacts, Words> {
    let Some((analysis, ages)) = &looked.analysis else {
        return Err(phrase("Searching", "찾는 중"));
    };
    let Some(plan) = analysis.plan.as_ref() else {
        let (_, lines) = checked(
            &looked.path,
            &looked.text,
            &[],
            &analysis.layers,
            analysis.profile.as_deref(),
            looked.root.as_deref(),
        )?;
        if lines.is_empty() {
            return Err(word(StatusWord::OutcomeUnknown));
        }
        let en: Vec<&str> = lines.iter().map(|line| line.en.as_str()).collect();
        let ko: Vec<&str> = lines.iter().map(|line| line.ko.as_str()).collect();
        return Err(Words {
            en: en.join(" · "),
            ko: ko.join(" · "),
        });
    };
    let profile = plan
        .profile()
        .and_then(|name| text(name.as_str()))
        .ok_or_else(|| unwritable("profile"))?;
    let mut diagnostics = Vec::with_capacity(plan.diagnostics().len());
    for found in plan.diagnostics() {
        diagnostics.push(diagnostic(&looked.path, &looked.text, found)?);
    }
    Ok(PlanFacts {
        path: looked.path.clone(),
        profile,
        freshness: freshness_of(ages),
        basis: hbs_assist::operate::Basis::Document,
        plan: hbs_plan::render(plan),
        diagnostics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_search_failure_reaches_diagnostics_with_its_role_and_cause() {
        use hbs_workspace::{
            CheckedFile, CheckedText, FileCheck, FindProjectError, ProjectCheckKey,
            ProjectCheckReport, ProjectFileFault, ScanState,
        };
        let root = Path::new(r"C:\EXAMPLE\ancestor\project");
        let candidate = root.parent().unwrap().join("hbstudio.toml");
        let cause = std::io::Error::from_raw_os_error(5).to_string();
        let reason = LayerReason::ProjectFile(ProjectFileFault::Search(FindProjectError::Read {
            path: candidate.clone(),
            detail: cause.clone(),
        }));
        let local = hbs_workspace::layer_reason_with_cause_in(
            &reason,
            hbs_schema::language::Language::English,
        );
        assert!(local.contains(candidate.to_str().unwrap()) && local.contains(&cause));
        let report = ProjectCheckReport {
            folder: root.into(),
            key: ProjectCheckKey {
                inputs: 1,
                registry: None,
                context: 1,
            },
            dut: None,
            limit: 1,
            left: 0,
            scan: ScanState::Complete,
            left_out: Arc::from([]),
            files: Arc::from([CheckedFile {
                path: root.join("sample.hbt").into(),
                source: CheckedText::Disk,
                check: FileCheck::Checked {
                    text: Arc::new(TextDocument::parse(b"").unwrap()),
                    findings: Arc::from([]),
                    layers: Box::new([
                        LayerState::Done,
                        LayerState::Done,
                        LayerState::Unavailable(reason),
                    ]),
                    profile: None,
                },
            }]),
        };
        let facts = project_facts(&report, Some(root), None).unwrap();
        let [line] = facts.not_run.as_slice() else {
            panic!("one unavailable layer")
        };
        for (message, role) in [(&line.en, "Project file"), (&line.ko, "프로젝트 파일")] {
            assert!(
                message.contains("sample.hbt")
                    && message.contains(role)
                    && message.contains(&cause),
                "{message}"
            );
            assert!(!message.contains("ancestor"), "{message}");
        }
    }

    #[test]
    fn a_host_diagnostic_names_the_project_file_role_and_keeps_the_system_cause() {
        let reason = LayerReason::ProjectFile(hbs_workspace::ProjectFileFault::File {
            path: Path::new(r"C:\EXAMPLE\outside\hbstudio.toml").into(),
            problem: hbs_workspace::ProjectFileProblem::Unreadable(hbs_workspace::IoFailure {
                kind: std::io::ErrorKind::PermissionDenied,
                os_code: Some(5),
                message: "EXAMPLE access denied".into(),
            }),
        });
        let line = layer_line(CheckLayer::Bench, Some(&reason), None, None);
        for (message, role) in [(line.en, "Project file"), (line.ko, "프로젝트 파일")] {
            assert!(
                message.contains(role) && message.contains("EXAMPLE access denied"),
                "{message}"
            );
            assert!(!message.contains("outside"), "{message}");
        }
    }

    /// Review FU3 A-F4 (a) and C-F19: a layer's cause names a file of the open project by its
    /// path from the project's root, the project file at the root and a profile's parent in the
    /// project alike, and one outside the project (the project's parent, the folder above the
    /// open one) by its role, `프로필 입력` or `프로젝트 파일`, keeping the system's text. Catches the
    /// profile branch written with its path (`p.display()`: an absolute path in `not_run`), a
    /// file of the project named only by its role, and a role for the wrong kind of reason.
    #[test]
    fn a_layers_cause_names_project_files_from_the_root_and_others_by_role() {
        use hbs_workspace::{ChainError, InputError};
        let root = Path::new(r"C:\EXAMPLE\opened");
        let read = |path: &Path| InputError::Read {
            path: path.to_owned(),
            detail: "EXAMPLE system text".into(),
        };
        let profile = |path: &Path| {
            LayerReason::DutProfileNotLoaded(hbs_workspace::ProfileProblem::Chain(
                ChainError::Input(read(path)),
            ))
        };
        let project_file = |path: &Path| {
            LayerReason::ProjectFile(hbs_workspace::ProjectFileFault::File {
                path: path.into(),
                problem: hbs_workspace::ProjectFileProblem::Unreadable(hbs_workspace::IoFailure {
                    kind: std::io::ErrorKind::PermissionDenied,
                    os_code: Some(5),
                    message: "EXAMPLE system text".into(),
                }),
            })
        };
        let cases = [
            (
                profile(&root.join("duts").join("base.dut.toml")),
                r"duts\base.dut.toml",
            ),
            (
                profile(&root.join("..").join("base.dut.toml")),
                "Profile input",
            ),
            (
                profile(Path::new(r"C:\EXAMPLE\base.dut.toml")),
                "Profile input",
            ),
            (project_file(&root.join("hbstudio.toml")), "hbstudio.toml"),
            (
                project_file(Path::new(r"C:\EXAMPLE\hbstudio.toml")),
                "Project file",
            ),
        ];
        for (reason, shown) in cases {
            let line = layer_line(CheckLayer::Bench, Some(&reason), None, Some(root));
            assert!(
                line.en.contains(shown) && line.en.contains("EXAMPLE system text"),
                "{}",
                line.en
            );
            for message in [&line.en, &line.ko] {
                assert!(!message.contains(r"C:\EXAMPLE"), "{message}");
            }
        }
        let outside = layer_line(
            CheckLayer::Bench,
            Some(&profile(Path::new(r"C:\EXAMPLE\base.dut.toml"))),
            None,
            Some(root),
        );
        assert!(outside.ko.contains("프로필 입력"), "{}", outside.ko);
    }
}

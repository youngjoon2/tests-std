//! Incremental, off-foreground reads for both live completions and reopened records.
use super::*;
use gpui::AppContext;
use hbs_record::{EventBody, ResourceEvent, ResourceOp, ResourceOutcome};
use hbs_schema::Source;
use std::collections::HashMap;

pub(super) fn store_reason(
    error: &hbs_run_store::StoreError,
) -> hbs_schema::language::LocalizedText {
    store_reason_with_paths(error, &|p, _| p.display().to_string())
}

/// The store's reason in both languages, each location named as `show` names it in that
/// language (a name of the words' own language for a place the words call by a word: review
/// BB3-FN F14, [`record_member`]).
pub(super) fn store_reason_with_paths(
    error: &hbs_run_store::StoreError,
    show: &dyn Fn(&Path, hbs_schema::language::Language) -> String,
) -> hbs_schema::language::LocalizedText {
    match error {
        hbs_run_store::StoreError::MissingLf { number, raw } => {
            hbs_schema::human_text!(
                |lang| "Line {number} · missing final LF · {}",
                "{number}행 · 끝 LF 없음 · {}",
                hbs_schema::byte_size(lang, raw.len() as u64)
            )
        }
        hbs_run_store::StoreError::LineTooLong { number, limit } => {
            hbs_schema::human_text!(
                "Line {number} · exceeds {limit} bytes",
                "{number}행 · 기록 줄 {limit}바이트 초과"
            )
        }
        hbs_run_store::StoreError::Fold { error } => {
            use hbs_record::FoldError::*;
            match error {
                NoHeader => hbs_schema::human_text!("No record header", "기록 머리 없음"),
                UnknownRecordVersion { record } => hbs_schema::human_text!(
                    "Record version unknown to this version {record}",
                    "이 버전이 모르는 기록 판 {record}"
                ),
                TooManyLines { n, limit } => hbs_schema::human_text!(
                    "Event {n} · record exceeds {limit} lines",
                    "사건 {n} · 기록 줄 한도 {limit} 초과"
                ),
                OutOfOrder { n } => {
                    hbs_schema::human_text!("Event out of order · {n}", "사건 순번 불일치 · {n}")
                }
                AfterTail { n } => hbs_schema::human_text!(
                    "Event after record tail · {n}",
                    "기록 끝 뒤의 사건 · {n}"
                ),
                MixedSource { n } => hbs_schema::human_text!(
                    "Event source differs from header · {n}",
                    "기록 머리와 원천이 다른 사건 · {n}"
                ),
                Misplaced { n } => {
                    hbs_schema::human_text!("Misplaced event · {n}", "잘못된 위치의 사건 · {n}")
                }
                TooDeep { n } => hbs_schema::human_text!(
                    "Scope depth exceeded · event {n}",
                    "범위 깊이 한도 초과 · 사건 {n}"
                ),
            }
        }
        // The store's detail is the system's text (`hbs_run_store::StoreError`): after its
        // place, the OS raw marker (`ux.md` 13.1).
        hbs_run_store::StoreError::Create { path, detail }
        | hbs_run_store::StoreError::Read { path, detail }
        | hbs_run_store::StoreError::Write { path, detail } => {
            hbs_schema::language::LocalizedText::render(|lang| {
                format!(
                    "{} · {}",
                    show(path, lang),
                    hbs_schema::language::RawSource::Os.marked_in(lang, detail)
                )
            })
        }
        hbs_run_store::StoreError::TooManyLines { path, limit } => {
            hbs_schema::human_text!(
                |lang| "{} · exceeds {limit} lines",
                "{} · {limit}줄 한도 초과",
                show(path, lang)
            )
        }
        // The codec's fault in each language by its own words (`hbs_wire`'s
        // `WireError::message_in`, a value this crate holds without naming its crate; package
        // FU-LANG: before, its `Debug` spelling).
        hbs_run_store::StoreError::Line {
            number,
            error: fault,
        } => hbs_schema::human_text!(
            |lang| "Line {number} · Not a record line ({})",
            "{number}행 · 기록 줄이 아님({})",
            fault.message_in(lang)
        ),
        hbs_run_store::StoreError::Exists { path } => {
            hbs_schema::human_text!(
                |lang| "Path already exists · {}",
                "이미 있는 경로 · {}",
                show(path, lang)
            )
        }
        hbs_run_store::StoreError::UnknownFields { number, fields } => {
            hbs_schema::human_text!(
                "Line {number} · unrecognized members {}",
                "{number}행 · 이 버전이 모르는 멤버 {}",
                fields.join(", ")
            )
        }
        hbs_run_store::StoreError::SourceMismatch => {
            hbs_schema::human_text!("Record header source mismatch", "기록 머리의 원천이 다름")
        }
        hbs_run_store::StoreError::InvalidName { name } => hbs_schema::human_text!(
            "Invalid run record name · {name}",
            "실행 기록 이름 오류 · {name}"
        ),
        hbs_run_store::StoreError::DigestMismatch { expected, actual } => hbs_schema::human_text!(
            "Input digest mismatch · {} · {}",
            "입력 다이제스트가 다름 · {} · {}",
            expected.as_str(),
            actual.as_str()
        ),
    }
}
/// How a reason about the record folder `folder` names `path` in `lang`: a file below it by its
/// name from there, the folder itself (or a place outside it) by the word for the record in the
/// words' own language, `record` / `기록` (review BB3-FN F14: the same English word in both
/// languages before).
pub(super) fn record_member(
    folder: &Path,
    path: &Path,
    lang: hbs_schema::language::Language,
) -> String {
    path.strip_prefix(folder)
        .ok()
        .filter(|p| !p.as_os_str().is_empty())
        .map_or_else(
            || lang.label("record", "기록").to_owned(),
            |p| p.display().to_string(),
        )
}

fn failure(path: &Path, error: hbs_run_store::StoreError) -> ResultsError {
    match error {
        hbs_run_store::StoreError::MissingLf { number, raw } => ResultsError::MissingLf {
            path: path.join("run.jsonl").into(),
            number,
            raw: raw.into(),
        },
        hbs_run_store::StoreError::LineTooLong { number, limit } => ResultsError::LineTooLong {
            path: path.join("run.jsonl").into(),
            number,
            limit,
        },
        other => ResultsError::Read {
            path: path.into(),
            detail: store_reason_with_paths(&other, &|p, lang| record_member(path, p, lang)),
        },
    }
}

fn attachment(folder: &Path, n: u64, source: Source, resource: &ResourceEvent) -> AttachmentView {
    let mut issues = Vec::<hbs_schema::language::LocalizedText>::new();
    let mut lines = Vec::new();
    let expected_path = format!("attachments/{}.jsonl", resource.handle.as_str());
    let path = resource.path.as_deref();
    if resource.outcome != ResourceOutcome::Done {
        issues.push(hbs_schema::human_text!(
            "Attachment outcome {}",
            "첨부 결과 {}",
            resource.outcome.as_str()
        ));
    } else if path.is_none() {
        issues.push(hbs_schema::human_text!(
            "No attachment path recorded",
            "기록에 첨부 경로 없음"
        ));
    } else if path != Some(expected_path.as_str()) {
        issues.push(hbs_schema::human_text!(
            "Recorded attachment path differs from handle path {expected_path}",
            "기록의 첨부 경로가 핸들의 경로 {expected_path}에 맞지 않음"
        ));
    } else {
        match hbs_run_store::read_attachment_lines(folder, &resource.handle) {
            Err(error) => issues.push(store_reason(&error)),
            Ok(items) => {
                if let Some(count) = resource.items
                    && count != items.len() as u64
                {
                    issues.push(hbs_schema::human_text!(
                        "Record declares attachment lines: {count}, read {}",
                        "기록의 첨부 줄 수 {count}, 읽은 수 {}",
                        items.len()
                    ));
                }
                for (index, line) in items.into_iter().enumerate() {
                    let event = line.event.map_err(|e| store_reason(&e));
                    match &event {
                        Ok(value) => {
                            if value.n != index as u64 {
                                issues.push(hbs_schema::human_text!(
                                    "Attachment line {} has number {}, expected {index}",
                                    "첨부 {}번째 줄의 번호 {}, 기대 {index}",
                                    index + 1,
                                    value.n
                                ));
                            }
                            if value.source != source {
                                issues.push(hbs_schema::human_text!(
                                    "Attachment line {} has source {}, recorded source {}",
                                    "첨부 {}번째 줄의 원천 {}, 기록 원천 {}",
                                    index + 1,
                                    value.source.as_str(),
                                    source.as_str()
                                ));
                            }
                        }
                        Err(reason) => issues.push(reason.clone()),
                    }
                    lines.push(AttachmentLine {
                        raw: line.raw.into(),
                        event,
                    });
                }
            }
        }
    }
    AttachmentView {
        path: path.map(Arc::from),
        source,
        declaration: resource.clone(),
        record_line: n,
        lines: lines.into(),
        issues: issues.into(),
    }
}

impl RunResults {
    /// Read one saved record on the caller's background worker, without changing the results view.
    pub fn read_from(folder: &Path) -> Result<Arc<Self>, ResultsError> {
        record(folder)
    }
}

pub(super) fn record(folder: &Path) -> Result<Arc<RunResults>, ResultsError> {
    read_record(folder, hbs_run_store::read_input)
}

enum CachedInput {
    Text(Arc<TextDocument>),
    InvalidText(hbs_schema::language::LocalizedText),
    Unreadable(ResultsError),
}

fn read_record(
    folder: &Path,
    mut read_input: impl FnMut(&Path, &Digest) -> Result<Vec<u8>, hbs_run_store::StoreError>,
) -> Result<Arc<RunResults>, ResultsError> {
    let mut verdicts = Vec::new();
    let mut end_states = Vec::new();
    let mut problems = Vec::new();
    let mut refusal = None;
    let mut attachments = Vec::new();
    let mut control_loss = None;
    let mut manual_intervention = false;
    let mut manual = Vec::new();
    let mut lets = Vec::new();
    let mut recorder = crate::debug::Recorder::default();
    // The judging and measurement lines the line report reads (FX-MEAS2), as `hbs export`
    // gathers them.
    let mut lines = hbs_record::RecordLines::new();
    let mut asking: Option<(hbs_schema::StepRef, hbs_record::OperatorAnswer)> = None;
    // A last line cut without its LF ends the fold instead of failing it (judgment D-11): the
    // whole lines before it are the result, which has no tail and so is incomplete.
    let folded = hbs_run_store::fold_run_to_torn(folder, |event| {
        recorder.observe(event);
        lines.push(event);
        match &event.body {
            EventBody::ControlLost(loss) => {
                control_loss.get_or_insert(loss.reason);
            }
            EventBody::Manual(e) => {
                manual_intervention |= e.is_intervention();
                manual.push((event.n, event.source, e.clone()));
            }
            // FX-ASK2: the answer an `ask` gave its judging line, which follows it.
            EventBody::Ask(asked) => asking = Some((asked.step.clone(), asked.answer)),
            EventBody::Verdict(value) => verdicts.push(RecordedVerdict {
                number: event.n,
                source: event.source,
                judgement: value.clone(),
                answer: asking
                    .take()
                    .filter(|(step, _)| value.mode == hbs_record::Mode::Ask && *step == value.step)
                    .map(|(_, answer)| answer),
            }),
            EventBody::EndState(channel) => end_states.push(RecordedEndState {
                number: event.n,
                source: event.source,
                channel: channel.clone(),
            }),
            EventBody::Refused(value) => refusal = Some(Arc::new(value.clone())),
            EventBody::NodeError(value) => problems.push(RecordedProblem::NodeError {
                number: event.n,
                source: event.source,
                event: value.clone(),
            }),
            EventBody::Action(action) => {
                if let hbs_record::ActionOutcome::Refused(why) = &action.outcome {
                    problems.push(RecordedProblem::Refused {
                        number: event.n,
                        source: event.source,
                        action: action.clone(),
                        refusal: why.clone(),
                    });
                }
            }
            EventBody::Let(binding) => lets.push(RecordedLet {
                number: event.n,
                source: event.source,
                event: binding.clone(),
            }),
            // A session's `attach` (record version 7) names no file of its own: its artifacts are
            // lines of their own, which the fold makes attachments.
            EventBody::Resource(resource)
                if resource.op == ResourceOp::Attach && resource.session.is_none() =>
            {
                attachments.push(attachment(folder, event.n, event.source, resource));
            }
            _ => {}
        }
    })
    .map_err(|e| failure(folder, e))?;
    let mut inputs = Vec::with_capacity(folded.header.inputs.len());
    let mut by_digest = HashMap::new();
    let out = folder.parent();
    for input in &folded.header.inputs {
        let cached = by_digest.entry(&input.input).or_insert_with(|| {
            let Some(out) = out else {
                return CachedInput::Unreadable(ResultsError::Read {
                    path: folder.into(),
                    detail: hbs_schema::human_text!(
                        "Record has no output parent",
                        "기록의 출력 부모가 없음"
                    ),
                });
            };
            match read_input(out, &input.input) {
                Ok(bytes) => match TextDocument::parse(&bytes) {
                    Ok(doc) => CachedInput::Text(Arc::new(doc)),
                    Err(hbs_text::TextError::InvalidUtf8 {
                        valid_up_to,
                        error_len,
                    }) => {
                        let why = match error_len {
                            Some(length) => {
                                hbs_schema::human_text!(
                                    "Invalid UTF-8 · byte offset {valid_up_to} · length {length}",
                                    "UTF-8 오류 · 바이트 위치 {valid_up_to} · 길이 {length}"
                                )
                            }
                            None => hbs_schema::human_text!(
                                "Truncated UTF-8 · byte offset {valid_up_to}",
                                "UTF-8 입력 끊김 · 바이트 위치 {valid_up_to}"
                            ),
                        };
                        CachedInput::InvalidText(why)
                    }
                },
                Err(error) => CachedInput::Unreadable(failure(out, error)),
            }
        });
        let text = match cached {
            CachedInput::Text(doc) => Ok(doc.clone()),
            CachedInput::InvalidText(detail) => Err(ResultsError::Read {
                path: Path::new(&input.path).into(),
                detail: detail.clone(),
            }),
            CachedInput::Unreadable(error) => Err(error.clone()),
        };
        inputs.push(StoredText {
            digest: input.input.clone(),
            text,
        });
    }
    drop(by_digest);
    let details = RecordedDetails {
        verdicts: verdicts.into(),
        end_states: end_states.into(),
        refusal,
        problems: problems.into(),
    };
    let walk = recorder.finish(folded.header.target, folded.header.clock);
    let torn = folded.torn.map(|line| TornRecordLine {
        path: folder.join("run.jsonl").into(),
        number: line.number,
        raw: line.raw.into(),
    });
    let mut results = RunResults::new(
        Arc::new(folded.header),
        Arc::new(folded.result),
        details,
        attachments.into(),
        inputs.into(),
    );
    results.control_loss = control_loss;
    results.manual_intervention |= manual_intervention;
    results.manual = manual.into();
    results.lets = lets.into();
    results.lines = Some(Arc::new(lines));
    results.walk = Some(walk);
    results.torn = torn;
    results.project = record_project(folder);
    Ok(Arc::new(results))
}

/// The project file of design 2 (`hbs_files::PROJECT_FILE`; this crate does not depend on
/// `hbs_files`).
const PROJECT_FILE: &str = "hbstudio.toml";
/// The folders of the run folder place below a project (`hbs_files::run_folder_place`).
const RUN_FOLDER_PLACE: [&str; 2] = [".hbstudio", "runs"];

/// The project a record folder is in (FX-MRG2), the root its header paths are written from: P
/// when `folder` is `P\.hbstudio\runs\<run>`, the run folder place of P, and P holds a file
/// named `hbstudio.toml` now. The folder must be absolute without a `..` segment, as the
/// project of a test file is looked for (`hbs_files::find_project`). The place is also that
/// of an opened folder with no project, so a P without the project file is no project; so is
/// one whose project file cannot be looked at. Nothing is guessed beyond that: `None`.
fn record_project(folder: &Path) -> Option<Arc<Path>> {
    if !folder.is_absolute()
        || folder
            .components()
            .any(|part| part == std::path::Component::ParentDir)
    {
        return None;
    }
    let runs = folder.parent()?;
    let place = runs.parent()?;
    let project = place.parent()?;
    let named = |path: &Path, name: &str| path.file_name().and_then(|n| n.to_str()) == Some(name);
    if !(named(place, RUN_FOLDER_PLACE[0]) && named(runs, RUN_FOLDER_PLACE[1])) {
        return None;
    }
    std::fs::metadata(project.join(PROJECT_FILE))
        .ok()
        .filter(std::fs::Metadata::is_file)?;
    Some(project.into())
}

fn history(out: Arc<Path>) -> HistoryState {
    // A project that never ran has no record folder yet: its history is empty, not an error
    // (`실행 이력 없음`). Any other failure to look is the folder's error.
    if let Err(error) = std::fs::symlink_metadata(&out)
        && error.kind() == std::io::ErrorKind::NotFound
    {
        return HistoryState::Ready(Arc::from([]));
    }
    // A folder whose name is not a run folder's is one unreadable entry with its reason; the
    // other runs stay listed (judgment D-12). Only a root that cannot be read fails the history.
    match hbs_run_store::list_run_folders(&out) {
        Err(error) => HistoryState::Failed {
            detail: history_reason(&out, &error),
            out,
        },
        Ok(listed) => HistoryState::Ready(
            listed
                .into_iter()
                .map(|listed| {
                    let entry = match listed {
                        hbs_run_store::ListedRun::Run(entry) => entry,
                        hbs_run_store::ListedRun::Unreadable { folder, error } => {
                            return unlisted(folder, &error);
                        }
                    };
                    let mut target = None;
                    let mut source = None;
                    let mut refusal = None;
                    let mut head = None;
                    // A torn last line leaves the whole lines before it: an incomplete record
                    // (judgment D-11), not an unreadable one.
                    let folded = hbs_run_store::fold_run_to_torn(&entry.folder, |event| {
                        if let EventBody::Header(header) = &event.body {
                            target = Some(header.target);
                            source = Some(event.source);
                            head = Some(Arc::new(header.clone()));
                        } else if let EventBody::Refused(r) = &event.body {
                            refusal = Some(r.stage);
                        }
                    });
                    let (state, verdicts, tests) = match folded {
                        Ok(mut folded) => {
                            folded.result.complete &= folded.torn.is_none();
                            let complete = folded.result.complete;
                            let verdicts =
                                complete.then(|| HistoryVerdicts::from_result(&folded.result));
                            let tests = head.as_deref().map_or_else(
                                || Arc::from([]),
                                |header| super::recorded::recorded_tests(header, &folded.result),
                            );
                            (
                                EntryState::Recorded {
                                    complete,
                                    exit: hbs_record::exit_code(&folded.result),
                                },
                                verdicts,
                                tests,
                            )
                        }
                        Err(error) => (
                            EntryState::Unreadable(failure(&entry.folder, error)),
                            None,
                            Arc::from([]),
                        ),
                    };
                    let owned_bytes = hbs_run_store::select_run(&out, &entry)
                        .and_then(|s| s.owned_bytes())
                        .map_err(|e| {
                            let cause = super::removal::failure(e);
                            hbs_schema::language::LocalizedText::render(|lang| {
                                cause.message_in(lang)
                            })
                        });
                    RunEntry {
                        owned_bytes,
                        folder: entry.folder.into(),
                        started_utc: Some(entry.started_utc.into()),
                        target,
                        refusal,
                        source,
                        header: head,
                        verdicts,
                        tests,
                        state,
                    }
                })
                .collect::<Vec<_>>()
                .into(),
        ),
    }
}
/// Why the record folder `out` could not be listed, without `out` itself: whoever shows the
/// failure names the folder beside it ([`HistoryState::Failed`]'s `out`), a screen by its path
/// and an AI operation by its place (contract 59, 7). What below it failed is named from it.
fn history_reason(
    out: &Path,
    error: &hbs_run_store::StoreError,
) -> hbs_schema::language::LocalizedText {
    match error {
        hbs_run_store::StoreError::Read { path, detail } if path.as_path() == out => {
            hbs_schema::language::LocalizedText::raw_marked(
                hbs_schema::language::RawSource::Os,
                detail,
            )
        }
        other => store_reason_with_paths(other, &|p, lang| record_member(out, p, lang)),
    }
}

/// The entry of a folder of the record folder that cannot be listed as a run folder (judgment
/// D-12: its name is not a run folder's, or its kind could not be read): the store's reason,
/// and nothing it would take a record to know. It has no start, no target, no source and no
/// known size, and it is not a record Studio deletes ([`Runs::select_removal`] refuses it).
fn unlisted(folder: std::path::PathBuf, error: &hbs_run_store::StoreError) -> RunEntry {
    let detail = store_reason_with_paths(error, &|p, lang| record_member(&folder, p, lang));
    RunEntry {
        owned_bytes: Err(detail.clone()),
        folder: folder.as_path().into(),
        started_utc: None,
        target: None,
        refusal: None,
        source: None,
        header: None,
        verdicts: None,
        tests: Arc::from([]),
        state: EntryState::Unreadable(ResultsError::Read {
            path: folder.into(),
            detail,
        }),
    }
}
impl Runs {
    pub fn read_history(&mut self, out: &Path, cx: &mut Context<Self>) -> Result<(), RunError> {
        self.history_generation = self.history_generation.checked_add(1).ok_or_else(|| {
            RunError::InvalidInput(hbs_schema::human_text!(
                "History read identifiers exhausted",
                "이력 읽기 번호를 모두 사용함"
            ))
        })?;
        let generation = self.history_generation;
        self.history_root = Some(out.into());
        Arc::make_mut(&mut self.snapshot).history = HistoryState::Reading;
        self.changed(cx);
        let out = Arc::from(out);
        let work = cx.background_spawn(async move { history(out) });
        cx.spawn(async move |this, cx| {
            let read = work.await;
            let _ = this.update(cx, |s, cx| {
                if generation == s.history_generation {
                    let history = match read {
                        HistoryState::Ready(list) if !s.interrupted_removals.is_empty() => {
                            let mut entries = list.to_vec();
                            for (folder, (pending, _)) in &s.interrupted_removals {
                                if folder.parent() == s.history_root.as_deref() {
                                    if let Some(entry) =
                                        entries.iter_mut().find(|e| e.folder == *folder)
                                    {
                                        *entry = pending.clone();
                                    } else {
                                        entries.push(pending.clone());
                                    }
                                }
                            }
                            // The runs in their order, then the folders not listed as runs, as
                            // the store lists them.
                            entries.sort_by(|a, b| {
                                (a.started_utc.is_none(), &a.started_utc, &a.folder).cmp(&(
                                    b.started_utc.is_none(),
                                    &b.started_utc,
                                    &b.folder,
                                ))
                            });
                            HistoryState::Ready(entries.into())
                        }
                        other => other,
                    };
                    Arc::make_mut(&mut s.snapshot).history = history;
                    s.changed(cx);
                }
            });
        })
        .detach();
        Ok(())
    }
    pub fn open_record(&mut self, folder: &Path, cx: &mut Context<Self>) -> Result<(), RunError> {
        let folder = Arc::<Path>::from(folder);
        let requested = folder.clone();
        let work = cx.background_spawn(async move { record(&requested) });
        cx.spawn(async move |this, cx| {
            let results = work.await;
            let _ = this.update(cx, |_, cx| cx.emit(RunsEvent::Opened { folder, results }));
        })
        .detach();
        Ok(())
    }
}

#[cfg(test)]
#[path = "../tests/results/input_reads.rs"]
mod input_reads;
#[cfg(test)]
#[path = "../tests/results/record_paths.rs"]
mod record_paths;

#[cfg(test)]
mod history_failure {
    use super::*;

    /// Review FU3 A-F1 (`list_records`): a record folder that cannot be listed fails the history
    /// with the system's words of that folder, and the folder is not named in them again: its
    /// shower names it beside them (the screen by its path, an AI operation by its place).
    /// Catches the folder's absolute path inside the reason, and the system's text lost.
    #[test]
    fn a_record_folder_that_cannot_be_listed_is_not_named_in_its_reason() {
        let scratch = hbs_testkit::scratch_dir("runs-history-unlisted-EXAMPLE");
        let out = scratch.join("runs");
        std::fs::write(&out, b"EXAMPLE not a folder").unwrap();
        let HistoryState::Failed {
            out: failed,
            detail,
        } = history(Arc::from(out.as_path()))
        else {
            panic!("the history of a file reads");
        };
        assert_eq!(&*failed, out.as_path());
        for lang in hbs_schema::language::Language::ALL {
            let text = detail.text(lang);
            assert!(!text.is_empty());
            assert!(!text.contains("runs-history-unlisted"), "{text}");
        }
        std::fs::remove_dir_all(scratch).unwrap();
    }

    /// Review BB3-FN F14: a reason about a record folder names the folder itself (and a place
    /// outside it) by the word of each language, `record` / `기록`, and a file below it by its
    /// name from there, in the history's row of a folder it could not read and in a removal's
    /// reason alike. Catches the English word in the Korean words.
    #[test]
    fn a_record_folders_reason_names_it_in_the_words_language() {
        let folder = Path::new(r"C:\EXAMPLE\runs\r1");
        let read = |path: &Path| hbs_run_store::StoreError::Read {
            path: path.to_owned(),
            detail: "EXAMPLE system".into(),
        };
        let row = unlisted(folder.to_owned(), &read(folder));
        let EntryState::Unreadable(ResultsError::Read { detail, .. }) = &row.state else {
            panic!("{:?}", row.state);
        };
        assert_eq!(detail.english, "record · OS raw text: EXAMPLE system");
        assert_eq!(detail.korean, "기록 · 운영체제 원문: EXAMPLE system");
        let below = store_reason_with_paths(&read(&folder.join("run.jsonl")), &|p, lang| {
            record_member(folder, p, lang)
        });
        assert_eq!(below.english, "run.jsonl · OS raw text: EXAMPLE system");
        assert_eq!(below.korean, "run.jsonl · 운영체제 원문: EXAMPLE system");
        let outside = store_reason_with_paths(&read(Path::new(r"C:\EXAMPLE\other")), &|p, lang| {
            record_member(folder, p, lang)
        });
        assert_eq!(outside.korean, "기록 · 운영체제 원문: EXAMPLE system");
    }
}

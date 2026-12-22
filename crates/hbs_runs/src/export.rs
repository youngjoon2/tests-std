//! A record's export from the results screen to a file the person chose (FX-RES, judgment 97;
//! FR-UXB-34, FR-GAP-10 (1); OD-7.1 widened). The bytes are those `hbs export` writes for the
//! record's folder: `hbs_record::export_report` over the record's header and fold, the judging
//! and measurement lines gathered as it was read (the line report, FX-MEAS2), and the run's
//! input copies, which the read of the record already verified. The file is written by the store
//! (`hbs_run_store::write_export`) on the background executor.
use super::*;
use gpui::{AppContext, Task};
use hbs_record::{ExportError, ExportSource};
pub use hbs_record::{ExportFormat, ExportKind};
pub use hbs_run_store::{ExportStep, ExportVersion};

/// Why a record was not exported, with what the person needs to see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportFailure {
    /// A file is at the chosen path (or changed since it was seen): nothing was written. The
    /// person is asked; `version` replaces exactly that file.
    Exists {
        path: Arc<Path>,
        version: ExportVersion,
    },
    /// The chosen path is inside the run's own folder: the store owns what is there, and a
    /// file of another kind would keep the run from being deleted (`hbs_run_store.md` 5단계).
    InsideRecord { path: Arc<Path>, folder: Arc<Path> },
    /// The run's copy of the input `digest` is not in the record as read: the cause, or `None`
    /// when the record has no copy of it.
    Input {
        digest: Digest,
        cause: Option<ResultsError>,
    },
    /// The export function refused the record (`hbs_record.md`, "내보내기 판 1").
    Bytes(ExportError),
    /// The line report of a record whose lines were not gathered: one built without a read
    /// ([`RunResults::record_lines`] is `None`, FX-MEAS2). Nothing is made of what is not there.
    LinesNotRead,
    /// The file could not be written at `step`; `detail` is the system's text and `leftover` a
    /// temporary file left beside it.
    Write {
        path: Arc<Path>,
        step: ExportStep,
        detail: String,
        leftover: Option<(std::path::PathBuf, String)>,
    },
}

impl ExportFailure {
    /// The failure in `lang`, with the path and the cause.
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        self.message_with_paths(lang, &|path| path.display().to_string())
    }

    /// [`ExportFailure::message_in`] with each location it names (the chosen file, the record's
    /// folder, a run's input copy, a temporary file left) as `show` names it: an AI operation's
    /// words name a place in the open project by its path from the project's root and any other
    /// by its role (contract 59, 7; judgment J84).
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        match self {
            Self::Exists { path, .. } => hbs_schema::human_format!(
                lang,
                "A file is already at {}",
                "{}에 이미 파일이 있음",
                show(path)
            ),
            Self::InsideRecord { path, folder } => hbs_schema::human_format!(
                lang,
                "Export failed · {} · inside the run record folder {}",
                "내보내기 실패 · {} · 실행 기록 폴더 {} 안",
                show(path),
                show(folder)
            ),
            Self::Input { digest, cause } => {
                let why = match cause {
                    Some(cause) => cause.message_with_paths(lang, show),
                    None => lang
                        .label("not in the record's inputs", "기록의 입력에 없음")
                        .to_owned(),
                };
                hbs_schema::human_format!(
                    lang,
                    "Export failed · input {} · {why}",
                    "내보내기 실패 · 입력 {} · {why}",
                    digest.as_str()
                )
            }
            Self::Bytes(error) => hbs_schema::human_format!(
                lang,
                "Export failed · {}",
                "내보내기 실패 · {}",
                export_reason_in(lang, error)
            ),
            Self::LinesNotRead => lang
                .label(
                    "Export failed · the record's lines were not read",
                    "내보내기 실패 · 기록의 줄을 읽지 않음",
                )
                .to_owned(),
            Self::Write {
                path,
                step,
                detail,
                leftover,
            } => {
                let step = match step {
                    ExportStep::Compare => {
                        lang.label("reading the file already there", "있던 파일 읽기")
                    }
                    ExportStep::WriteTemporary => {
                        lang.label("writing the temporary file", "임시 파일 쓰기")
                    }
                    ExportStep::Replace => {
                        lang.label("putting the file in place", "파일을 제자리에 두기")
                    }
                };
                let mut text = hbs_schema::human_format!(
                    lang,
                    "Export failed · {} · {step} · {detail}",
                    "내보내기 실패 · {} · {step} · {detail}",
                    show(path)
                );
                if let Some((left, why)) = leftover {
                    text.push_str(&hbs_schema::human_format!(
                        lang,
                        " · temporary file left · {} · {why}",
                        " · 남은 임시 파일 · {} · {why}",
                        show(left)
                    ));
                }
                text
            }
        }
    }
}

/// The export function's refusal in `lang` (its own `Display` is English only).
fn export_reason_in(lang: hbs_schema::language::Language, error: &ExportError) -> String {
    match error {
        ExportError::SourceMismatch => lang
            .label("Record source mismatch", "기록의 원천이 일치하지 않음")
            .to_owned(),
        ExportError::InputUnavailable { digest, detail } => hbs_schema::human_format!(
            lang,
            "input {} · {detail}",
            "입력 {} · {detail}",
            digest.as_str()
        ),
        ExportError::DigestMismatch { expected, actual } => hbs_schema::human_format!(
            lang,
            "input digest mismatch · expected {} · found {}",
            "입력 다이제스트 불일치 · 기대 {} · 읽음 {}",
            expected.as_str(),
            actual.as_str()
        ),
        ExportError::MissingTest { digest, line } => hbs_schema::human_format!(
            lang,
            "no test at {}:{line}",
            "{}의 {line}행에 테스트 없음",
            digest.as_str()
        ),
        ExportError::AmbiguousId { digest, line } => hbs_schema::human_format!(
            lang,
            "several test IDs at {}:{line}",
            "{}의 {line}행에 테스트 ID가 여러 개임",
            digest.as_str()
        ),
        ExportError::InvalidXmlCharacter(c) => format!("XML 1.0 · U+{:04X}", u32::from(*c)),
    }
}

impl RunResults {
    /// The id of the test whose `test` line is `step`, as the CSV export names it
    /// (`hbs_record::test_ids` of the run's copy of its input): the name of its `id` line, `None`
    /// for a test without one. A copy the record does not have is [`ExportFailure::Input`]; a test
    /// the copy does not hold or names twice is [`ExportFailure::Bytes`] (package AIC-F fix round
    /// 2, H1: `get_record`'s `tests[].id`).
    pub fn test_id(
        &self,
        step: &hbs_schema::StepRef,
    ) -> Result<Option<hbs_schema::Name>, ExportFailure> {
        self.test_id_lookup()(step)
    }

    /// A lookup for a group of record tests. Each distinct input copy on this page is indexed once.
    pub fn test_id_lookup(
        &self,
    ) -> impl FnMut(&hbs_schema::StepRef) -> Result<Option<hbs_schema::Name>, ExportFailure> + '_
    {
        let mut inputs = std::collections::HashMap::new();
        move |step| {
            let ids = match inputs.entry(step.input.clone()) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let digest = entry.key();
                    let document = match self.input_text(digest) {
                        Ok(Some(document)) => document,
                        Ok(None) => {
                            return Err(ExportFailure::Input {
                                digest: digest.clone(),
                                cause: None,
                            });
                        }
                        Err(cause) => {
                            return Err(ExportFailure::Input {
                                digest: digest.clone(),
                                cause: Some(cause),
                            });
                        }
                    };
                    let ids =
                        hbs_record::input_test_ids(self.header(), digest, &document)
                            .map_err(ExportFailure::Bytes)?;
                    entry.insert(ids)
                }
            };
            ids.get(&step.line).cloned().ok_or_else(|| {
                ExportFailure::Bytes(hbs_record::ExportError::MissingTest {
                    digest: step.input.clone(),
                    line: step.line,
                })
            })
        }
    }

    /// The export of this record as `kind` (a report of export version 2 in a format, or the line
    /// report, FX-MEAS2): the bytes `hbs export <its folder> --format <kind>` writes, made by
    /// `hbs_record::export_report` from the header, the fold, the lines the read gathered and the
    /// run's input copies the read kept (their digests were verified when they were read). A copy
    /// the record does not have is [`ExportFailure::Input`]; the line report of a record built
    /// without a read is [`ExportFailure::LinesNotRead`].
    pub fn export(&self, kind: impl Into<ExportKind>) -> Result<String, ExportFailure> {
        let kind = kind.into();
        let none = hbs_record::RecordLines::new();
        let lines = match (kind, self.record_lines()) {
            (_, Some(lines)) => lines,
            (ExportKind::Lines, None) => return Err(ExportFailure::LinesNotRead),
            // A report of version 2 reads no gathered line.
            (ExportKind::Report(_), None) => &none,
        };
        let mut missing = None;
        let exported = hbs_record::export_report(
            self.header(),
            self.result(),
            lines,
            kind,
            |digest| match self.input_text(digest) {
                Ok(Some(document)) => Ok(ExportSource {
                    digest: digest.clone(),
                    document: (*document).clone(),
                }),
                other => {
                    missing.get_or_insert((digest.clone(), other.err()));
                    Err(ExportError::InputUnavailable {
                        digest: digest.clone(),
                        detail: String::new(),
                    })
                }
            },
        );
        exported.map_err(|error| match (error, missing) {
            (ExportError::InputUnavailable { .. }, Some((digest, cause))) => {
                ExportFailure::Input { digest, cause }
            }
            (error, _) => ExportFailure::Bytes(error),
        })
    }
}

impl Runs {
    /// Writes the export `format` of `results` (a report of export version 2 or the line report,
    /// [`RunResults::export`]), the record of the run folder `folder`, to `path` on the
    /// background executor. Without `replace` a file at `path` is left as it is and the answer
    /// is [`ExportFailure::Exists`]; with the version that answer gave, exactly that file is
    /// replaced. A path inside `folder` is refused before anything is made.
    pub fn export_record(
        &self,
        folder: Arc<Path>,
        results: Arc<RunResults>,
        format: impl Into<ExportKind>,
        path: Arc<Path>,
        replace: Option<ExportVersion>,
        cx: &Context<Self>,
    ) -> Task<Result<(), ExportFailure>> {
        let format = format.into();
        cx.background_spawn(async move {
            if path.starts_with(&folder) {
                return Err(ExportFailure::InsideRecord { path, folder });
            }
            let bytes = results.export(format)?;
            hbs_run_store::write_export(&path, bytes.as_bytes(), replace.as_ref()).map_err(
                |error| match error {
                    hbs_run_store::ExportWriteError::Exists { version } => {
                        ExportFailure::Exists { path, version }
                    }
                    hbs_run_store::ExportWriteError::Write {
                        path,
                        step,
                        detail,
                        leftover,
                    } => ExportFailure::Write {
                        path: path.into(),
                        step,
                        detail,
                        leftover,
                    },
                },
            )
        })
    }
}

#[cfg(test)]
mod shown_paths {
    use super::*;

    /// Review FU3 A-F1 (`export_record`, `get_record`'s test ids): an export's failure names the
    /// chosen file, the record's folder, the run's input copy and a temporary file left as the
    /// caller's `show` names them, in both languages, and keeps the system's text; so does a
    /// refusal's input path in a run's end words. Catches a branch that writes a path itself:
    /// an AI operation's reason would carry an absolute path.
    #[test]
    fn export_failures_and_run_ends_name_their_files_by_the_callers_words() {
        let outside = |name: &str| std::path::PathBuf::from(r"\\?\C:\EXAMPLE\outside").join(name);
        let digest = Digest::new(&format!("sha256:{}", "0".repeat(64))).unwrap();
        let failures = [
            ExportFailure::InsideRecord {
                path: outside("r1\\out.csv").into(),
                folder: outside("r1").into(),
            },
            ExportFailure::Input {
                digest,
                cause: Some(ResultsError::Read {
                    path: outside("inputs").into(),
                    detail: hbs_schema::human_text!("EXAMPLE system", "EXAMPLE system"),
                }),
            },
            ExportFailure::Write {
                path: outside("out.csv").into(),
                step: ExportStep::Replace,
                detail: "EXAMPLE system".into(),
                leftover: Some((outside(".out.tmp"), "EXAMPLE system".into())),
            },
        ];
        let refused = RunOutcome {
            cause: EndCause::Refused(hbs_engine_client::NotStarted {
                target: Known::Unrecognized("EXAMPLE".into()),
                reason: hbs_engine_client::RefusalData::DigestMismatch {
                    expected: "e".into(),
                    actual: "a".into(),
                    path: Some(outside("a.hbt").display().to_string()),
                },
                message: "EXAMPLE".into(),
                words: None,
            }),
            exit: None,
            results: Err(ResultsError::NoRecord),
        };
        for lang in hbs_schema::language::Language::ALL {
            let show = |_: &Path| "SHOWN".to_owned();
            for failure in &failures {
                let shown = failure.message_with_paths(lang, &show);
                assert!(shown.contains("SHOWN"), "{shown}");
                assert!(!shown.contains("outside"), "{shown}");
                if !matches!(failure, ExportFailure::InsideRecord { .. }) {
                    assert!(shown.contains("EXAMPLE system"), "{shown}");
                }
            }
            let shown = refused.message_with_paths(lang, &show);
            assert!(
                shown.contains("SHOWN") && !shown.contains("outside"),
                "{shown}"
            );
        }
    }
}

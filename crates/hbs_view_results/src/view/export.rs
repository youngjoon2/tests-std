//! A record's export from the results view to a file the person chooses (FX-RES, judgment 97;
//! FR-UXB-34, FR-GAP-10 (1); OD-7.1 widened). The bytes are the model's (`hbs_runs`, the same as
//! `hbs export` writes for the record's folder); the person chooses the file in the system path
//! window; a file already there is replaced only after the person says so, and then only the
//! file the person was asked about. While a bench is connected the view says first that the
//! make-safe key does nothing while that window is open, as the host does before its own.
//! FX-MEAS2: the line report (line CSV, `hbs export --format csv-lines`) is exported the same way.
use super::*;
use crate::RemovalPrompt;
use hbs_runs::{ExportFailure, ExportFormat, ExportKind, ExportVersion};

/// An export under way: the record and its folder as they were when it was asked for, so that
/// choosing another record meanwhile does not change what is exported.
pub(super) struct Export {
    folder: Arc<Path>,
    record: Arc<RunResults>,
    format: ExportKind,
    step: Step,
}

enum Step {
    /// The warning before the system path window is open: its question.
    Warning(gpui::SharedString),
    /// The system path window is open.
    Choosing,
    /// The bytes are being made and written.
    Writing,
    /// A file is at `path`: the question whether to replace it is open.
    Replace {
        id: gpui::SharedString,
        path: Arc<Path>,
        version: ExportVersion,
    },
}

/// The name of a format in the view's words: JUnit XML and CSV are the same in both languages,
/// the line report is `line CSV` / `줄 단위 CSV` (FX-MEAS2).
fn format_name(lang: hbs_ui::UiLanguage, format: ExportKind) -> &'static str {
    match format {
        ExportKind::Report(ExportFormat::Junit) => "JUnit XML",
        ExportKind::Report(ExportFormat::Csv) => "CSV",
        ExportKind::Lines => lang.label("line CSV", "줄 단위 CSV"),
    }
}

/// What an export says after its path of a record that did not end (BB-X-2, the screen's
/// share): ` · 기록 미완` when the record has no tail, and after it the row of its torn last line
/// when it has one, the words the record's own rows show (`Incomplete record`, `Torn last line
/// · …`). Empty for a record that ended. The exported bytes are the same either way, and the
/// line CSV carries no such fact, so the screen says it.
fn incomplete_words(lang: hbs_ui::UiLanguage, record: &RunResults) -> String {
    let mut words = String::new();
    if !record.result().complete {
        words.push_str(" · ");
        words.push_str(lang.label("Incomplete record", crate::RECORD_INCOMPLETE));
    }
    if let Some(torn) = record.torn_line() {
        words.push_str(" · ");
        words.push_str(&crate::words::torn_line(lang, torn));
    }
    words
}

/// The end of the file name the system path window offers after the run folder's name.
fn offered_end(format: ExportKind) -> &'static str {
    match format {
        ExportKind::Report(ExportFormat::Junit) => ".xml",
        ExportKind::Report(ExportFormat::Csv) => ".csv",
        // Beside the CSV of the same record, not in its place.
        ExportKind::Lines => "-lines.csv",
    }
}

impl ResultsView {
    /// The host's answer to whether a system path window would leave the make-safe key without
    /// effect now (a bench is connected). Without it the view does not ask.
    pub fn set_path_guard(&mut self, guard: crate::PathGuard) {
        self.path_guard = Some(guard);
    }
    /// The next question's id `<prefix>.<n>`; `None` when the numbers are used up.
    pub(super) fn next_prompt_id(&mut self, prefix: &str) -> Option<gpui::SharedString> {
        let next = self.next_prompt.checked_add(1)?;
        self.next_prompt = next;
        Some(format!("{prefix}.{next}").into())
    }
    /// Starts the export of the selected record as `format`: the warning when a bench is
    /// connected, then the system path window offering `<run folder name>.xml`, `.csv` or
    /// `-lines.csv` in the record's project (or beside the run folders).
    pub(super) fn ask_export(
        &mut self,
        format: impl Into<ExportKind>,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        let format = format.into();
        let (Some(folder), Some(record)) = (self.wanted.clone(), self.record.clone()) else {
            return Err(ResultsViewError::Unavailable(crate::said(|lang| {
                super::actions::NO_RECORD.text(lang).to_owned()
            })));
        };
        self.export = Some(Export {
            folder,
            record,
            format,
            step: Step::Choosing,
        });
        if !self.path_guard.as_ref().is_some_and(|guard| guard(cx)) {
            self.choose_export_path(cx);
            return Ok(());
        }
        let spec = hbs_ui::modal::ModalSpec::bilingual(
            ["System path dialog".into(), "시스템 경로 창".into()],
            [
                "The make-safe shortcut (Ctrl+Shift+F12) is unavailable while the system path dialog is open.".into(),
                "시스템 경로 창이 열린 동안에는 안전 상태로 키(Ctrl+Shift+F12)를 쓸 수 없다.".into(),
            ],
            None,
            vec![
                ["Cancel".into(), "취소".into()],
                ["Open path dialog".into(), "경로 창 열기".into()],
            ],
            0,
            0,
        );
        self.ask_export_question(spec, "hbstudio.export-record.path", Step::Warning, cx);
        Ok(())
    }
    /// Opens `spec` as the export's question `<prefix>.<n>`, the export then at `step`.
    fn ask_export_question(
        &mut self,
        spec: Result<hbs_ui::modal::ModalSpec, hbs_ui::modal::ModalError>,
        prefix: &str,
        step: impl FnOnce(gpui::SharedString) -> Step,
        cx: &mut Context<Self>,
    ) {
        let spec = match spec {
            Ok(spec) => spec,
            Err(e) => {
                self.export = None;
                self.notice(|lang| e.text_in(lang).to_owned(), cx);
                return;
            }
        };
        let Some(id) = self.next_prompt_id(prefix) else {
            self.export = None;
            self.notice(
                |lang| {
                    lang.label("Confirmation IDs exhausted", "확인 번호를 모두 사용함")
                        .to_owned()
                },
                cx,
            );
            return;
        };
        if let Some(export) = &mut self.export {
            export.step = step(id.clone());
        }
        cx.emit(RemovalPrompt { id, spec });
        cx.notify();
    }
    /// Opens the system path window for the export under way.
    fn choose_export_path(&mut self, cx: &mut Context<Self>) {
        let Some(export) = &mut self.export else {
            return;
        };
        export.step = Step::Choosing;
        let directory = export
            .record
            .project_root()
            .or_else(|| export.folder.parent())
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let end = offered_end(export.format);
        let name = export.folder.file_name().map_or_else(
            || format!("record{end}"),
            |name| format!("{}{end}", name.to_string_lossy()),
        );
        let answer = cx.prompt_for_new_path(&directory, Some(&name));
        cx.spawn(async move |this, cx| {
            let chosen = match answer.await {
                Ok(Ok(chosen)) => Ok(chosen),
                Ok(Err(error)) => Err(error.to_string()),
                Err(canceled) => Err(canceled.to_string()),
            };
            let _ = this.update(cx, |v, cx| v.export_path_chosen(chosen, cx));
        })
        .detach();
        cx.notify();
    }
    fn export_path_chosen(
        &mut self,
        chosen: Result<Option<std::path::PathBuf>, String>,
        cx: &mut Context<Self>,
    ) {
        match chosen {
            Ok(Some(path)) => self.write_export(path.into(), None, cx),
            // The window was closed without a choice: nothing happens.
            Ok(None) => {
                self.export = None;
                cx.notify();
            }
            Err(error) => {
                self.export = None;
                self.notice(
                    |lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "Export failed · system path dialog · {error}",
                            "내보내기 실패 · 시스템 경로 창 · {error}"
                        )
                    },
                    cx,
                );
            }
        }
    }
    /// Makes and writes the export at `path`; `replace` is the version of the file the person
    /// agreed to replace there.
    fn write_export(
        &mut self,
        path: Arc<Path>,
        replace: Option<ExportVersion>,
        cx: &mut Context<Self>,
    ) {
        let Some(export) = &mut self.export else {
            return;
        };
        export.step = Step::Writing;
        let (folder, record, format) =
            (export.folder.clone(), export.record.clone(), export.format);
        let written = path.clone();
        let task = self.services.runs.update(cx, |runs, cx| {
            runs.export_record(folder, record, format, path, replace, cx)
        });
        cx.spawn(async move |this, cx| {
            let answer = task.await;
            let _ = this.update(cx, |v, cx| v.export_written(written, answer, cx));
        })
        .detach();
        cx.notify();
    }
    fn export_written(
        &mut self,
        path: Arc<Path>,
        answer: Result<(), ExportFailure>,
        cx: &mut Context<Self>,
    ) {
        let Some(format) = self.export.as_ref().map(|export| export.format) else {
            return;
        };
        match answer {
            Ok(()) => {
                // The record exported is the one asked for, whatever is chosen now.
                let record = self.export.take().map(|export| export.record);
                let incomplete = |lang: hbs_ui::UiLanguage| {
                    record
                        .as_ref()
                        .map(|record| incomplete_words(lang, record))
                        .unwrap_or_default()
                };
                let icon = if incomplete(hbs_ui::UiLanguage::English).is_empty() {
                    Icon::Info
                } else {
                    Icon::Warning
                };
                self.say(icon, |lang| {
                    let incomplete = incomplete(lang);
                    hbs_ui::ui_format!(
                        lang,
                        "Exported · {} · {}{incomplete}",
                        "내보냄 · {} · {}{incomplete}",
                        format_name(lang, format),
                        path.display()
                    )
                });
                cx.notify();
            }
            // A file is there: the person is asked, and only that file is replaced.
            Err(ExportFailure::Exists { path, version }) => {
                let shown: gpui::SharedString = path.display().to_string().into();
                let spec = hbs_ui::modal::ModalSpec::bilingual(
                    ["Replace file".into(), "파일 바꾸기".into()],
                    [
                        "A file is already at this path. Replace it with the export?".into(),
                        "이 경로에 이미 파일이 있다. 내보낸 내용으로 바꿀까요?".into(),
                    ],
                    Some([shown.clone(), shown]),
                    vec![
                        ["Cancel".into(), "취소".into()],
                        ["Replace".into(), "바꾸기".into()],
                    ],
                    0,
                    0,
                );
                self.ask_export_question(
                    spec,
                    "hbstudio.export-record.replace",
                    move |id| Step::Replace { id, path, version },
                    cx,
                );
            }
            Err(failure) => {
                self.export = None;
                self.notice(|lang| failure.message_in(crate::model_language(lang)), cx);
            }
        }
    }
    /// The answer to a question of the export under way; `false` for another question.
    pub(super) fn export_answer(
        &mut self,
        id: &str,
        choice: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(export) = &self.export else {
            return false;
        };
        match &export.step {
            Step::Warning(asked) if asked.as_ref() == id => {
                if choice == 1 {
                    self.choose_export_path(cx);
                } else {
                    self.export = None;
                }
            }
            Step::Replace {
                id: asked,
                path,
                version,
            } if asked.as_ref() == id => {
                if choice == 1 {
                    let (path, version) = (path.clone(), version.clone());
                    self.write_export(path, Some(version), cx);
                } else {
                    self.export = None;
                }
            }
            _ => return false,
        }
        cx.notify();
        true
    }
}

#[cfg(test)]
mod offered {
    //! The name the system path window offers (FX-MEAS2), which the windowless platform does not
    //! show a test, and the format's words.
    use super::{ExportFormat, ExportKind, format_name, offered_end};
    use hbs_ui::UiLanguage::{English, Korean};

    /// The line report is offered as `<run folder>-lines.csv`, beside the record's `.csv` and
    /// `.xml`, and named `line CSV` / `줄 단위 CSV`. Catches: the line report offered under the
    /// CSV's name (choosing it would replace the other report), a format named in one language.
    #[test]
    fn the_line_report_is_offered_beside_the_records_csv_and_named_in_both_languages() {
        assert_eq!(offered_end(ExportKind::Lines), "-lines.csv");
        assert_eq!(offered_end(ExportFormat::Csv.into()), ".csv");
        assert_eq!(offered_end(ExportFormat::Junit.into()), ".xml");
        assert_eq!(format_name(English, ExportKind::Lines), "line CSV");
        assert_eq!(format_name(Korean, ExportKind::Lines), "줄 단위 CSV");
        for lang in [English, Korean] {
            assert_eq!(format_name(lang, ExportFormat::Csv.into()), "CSV");
            assert_eq!(format_name(lang, ExportFormat::Junit.into()), "JUnit XML");
        }
    }
}

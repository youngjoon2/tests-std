//! Numbered navigation from an immutable record through the document service (49.4).
use super::Assembly;
use gpui::{AppContext, Context};
use hbs_schema::language::LocalizedText;
use hbs_text::{ByteRange, LineId, LineLink, Revision, TextDocument, compare_lines};
use hbs_workspace::{DocumentId, NavRequestId, NavTarget, OpenRequest};
use std::{collections::HashMap, path::Path, sync::Arc};

#[derive(Default)]
pub(super) struct LineNavigation {
    pub(super) latest: Option<NavRequestId>,
    pub(super) opening: HashMap<OpenRequest, RecordedLine>,
}
pub(super) struct RecordedLine {
    pub(super) number: NavRequestId,
    recorded: Arc<TextDocument>,
    line: u32,
}
/// Why a numbered navigation did not reach its line. The answer carries the text in both
/// languages (review I9): the panel that asked shows the half of the window's language of the
/// moment, also after the language changed. The fixed words
/// are the declared pairs of `ux.md` 3 (the axis of the record's line, `쓸 수 없음(이유)`).
#[derive(Clone, Copy, Debug)]
enum LineMiss {
    Superseded,
    DocumentClosed,
    Changed,
    NotInRecord,
    OverLimit { old_lines: usize, new_lines: usize },
    NotInDocument,
    Gone,
    NoSourceTab,
    NotRevealed,
}

impl LineMiss {
    fn text(self, lang: hbs_ui::UiLanguage) -> String {
        let model = crate::text::model_language(lang);
        match self {
            Self::Superseded => lang
                .label(
                    "A newer navigation request exists",
                    "더 최근의 탐색 요청이 있음",
                )
                .to_owned(),
            Self::DocumentClosed => lang
                .label(
                    "The document closed while navigating",
                    "탐색 중 문서가 닫힘",
                )
                .to_owned(),
            Self::Changed => lang
                .label(
                    "The document changed while lines were compared",
                    "줄을 비교하는 동안 문서가 바뀜",
                )
                .to_owned(),
            Self::NotInRecord => lang
                .label("The record has no such line", "기록에 해당 줄이 없음")
                .to_owned(),
            Self::OverLimit {
                old_lines,
                new_lines,
            } => format!(
                "{} · {old_lines} × {new_lines}",
                hbs_schema::language::unavailable(
                    model,
                    lang.label("Comparison limit", "비교 한도")
                )
            ),
            Self::NotInDocument => lang
                .label(
                    "The matched line is not in the current document",
                    "맞춘 줄이 현재 문서에 없음",
                )
                .to_owned(),
            Self::Gone => hbs_schema::language::StatusWord::Gone
                .text(model)
                .to_owned(),
            Self::NoSourceTab => lang
                .label("The source tab is unavailable", "원문 탭을 사용할 수 없음")
                .to_owned(),
            Self::NotRevealed => lang
                .label(
                    "The source did not move to the requested line",
                    "원문에서 요청한 줄로 이동하지 못함",
                )
                .to_owned(),
        }
    }
}

/// A navigation that did not reach its line: its own reason, or why the document was not
/// shown.
enum Missed {
    Line(LineMiss),
    Shown(super::tabs::ShowFailed),
}

impl From<LineMiss> for Missed {
    fn from(miss: LineMiss) -> Missed {
        Missed::Line(miss)
    }
}

impl Missed {
    fn into_text(self) -> LocalizedText {
        use crate::notices::NoticeError;
        match self {
            Missed::Line(miss) => both(|lang| miss.text(lang)),
            Missed::Shown(failed) => both(|lang| failed.notice_text(lang)),
        }
    }
}

/// A text of the answer in both languages, `make` in each.
fn both(make: impl Fn(hbs_ui::UiLanguage) -> String) -> LocalizedText {
    LocalizedText::render(|language| {
        make(match language {
            hbs_schema::language::Language::English => hbs_ui::UiLanguage::English,
            hbs_schema::language::Language::Korean => hbs_ui::UiLanguage::Korean,
        })
    })
}

/// Why opening `path` for a numbered navigation failed, in both languages.
pub(super) fn open_failed(path: &Path, error: &hbs_workspace::OpenError) -> LocalizedText {
    both(|lang| crate::text::open_failed_text_in(lang, path, error))
}

fn resolve(
    recorded: &TextDocument,
    current: &TextDocument,
    line: u32,
) -> Result<(LineId, ByteRange), LineMiss> {
    let index = usize::try_from(line)
        .ok()
        .and_then(|line| line.checked_sub(1))
        .filter(|&i| i < recorded.lines().len())
        .ok_or(LineMiss::NotInRecord)?;
    let links = compare_lines(recorded, current).map_err(
        |hbs_text::CompareError::OverLimit {
             old_lines,
             new_lines,
         }| LineMiss::OverLimit {
            old_lines,
            new_lines,
        },
    )?;
    match links.get(index) {
        Some(LineLink::Same(id) | LineLink::Moved(id)) => current
            .line(*id)
            .map(|line| (*id, line.content))
            .ok_or(LineMiss::NotInDocument),
        Some(LineLink::Gone) => Err(LineMiss::Gone),
        None => Err(LineMiss::NotInRecord),
    }
}
impl Assembly {
    pub(super) fn open_recorded_line(
        &mut self,
        number: NavRequestId,
        path: &Path,
        recorded: Arc<TextDocument>,
        line: u32,
        cx: &mut Context<Self>,
    ) {
        self.line_navigation.latest = Some(number);
        let open = self.models.documents.update(cx, |d, cx| d.open(path, cx));
        match open {
            Ok(request) => {
                self.line_navigation.opening.insert(
                    request,
                    RecordedLine {
                        number,
                        recorded,
                        line,
                    },
                );
            }
            Err(e) => self.answer_line(number, Err(open_failed(path, &e)), cx),
        }
    }
    pub(super) fn match_recorded_line(
        &mut self,
        request: RecordedLine,
        id: DocumentId,
        cx: &mut Context<Self>,
    ) {
        let number = request.number;
        if self.line_navigation.latest != Some(number) {
            let miss = Missed::Line(LineMiss::Superseded).into_text();
            self.answer_line(number, Err(miss), cx);
            return;
        }
        let Some(snapshot) = self.models.documents.read(cx).snapshot(id) else {
            let miss = Missed::Line(LineMiss::DocumentClosed).into_text();
            self.answer_line(number, Err(miss), cx);
            return;
        };
        let revision = snapshot.revision;
        let work =
            cx.background_spawn(
                async move { resolve(&request.recorded, &snapshot.text, request.line) },
            );
        cx.spawn(async move |this, cx| {
            let result = work.await;
            // Once the assembly is dropped there is no navigator left to answer.
            let _ = this.update(cx, |this, cx| {
                let result = this
                    .reveal_recorded_line(number, id, revision, result, cx)
                    .map_err(Missed::into_text);
                this.answer_line(number, result, cx);
            });
        })
        .detach();
    }
    fn reveal_recorded_line(
        &mut self,
        number: NavRequestId,
        id: DocumentId,
        revision: Revision,
        matched: Result<(LineId, ByteRange), LineMiss>,
        cx: &mut Context<Self>,
    ) -> Result<(DocumentId, LineId), Missed> {
        if self.line_navigation.latest != Some(number) {
            return Err(LineMiss::Superseded.into());
        }
        let snapshot = self
            .models
            .documents
            .read(cx)
            .snapshot(id)
            .ok_or(LineMiss::DocumentClosed)?;
        if snapshot.revision != revision {
            return Err(LineMiss::Changed.into());
        }
        let (line, content) = matched?;
        self.try_show_document(id, &NavTarget::Line(line), true, cx)
            .map_err(Missed::Shown)?;
        let view = self.tabs.get(&id).ok_or(LineMiss::NoSourceTab)?;
        let frame = view.view.read(cx).frame(cx);
        if frame.revision() != Some(revision)
            || !(content.start..=content.end).contains(&frame.selection().head)
        {
            return Err(LineMiss::NotRevealed.into());
        }
        Ok((id, line))
    }
    pub(super) fn answer_line(
        &mut self,
        number: NavRequestId,
        result: Result<(DocumentId, LineId), LocalizedText>,
        cx: &mut Context<Self>,
    ) {
        if self.line_navigation.latest == Some(number) {
            self.line_navigation.latest = None;
        }
        self.models
            .navigator
            .update(cx, |n, cx| n.answer_line(number, result, cx));
    }
}

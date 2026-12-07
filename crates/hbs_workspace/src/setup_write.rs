//! A confirmed setup writes exactly the files of its plan through Documents: a new file is
//! created (nothing may be at its path), a file that is there is opened and changed only while
//! its text is the one the plan was made from and it has no unsaved edit. Only after every
//! file is ready do we change any; a partial save keeps each file's own result.
use crate::{
    CreateRequest, DocumentEvent, DocumentId, Documents, EditMerge, OpenRequest, SetupFileChange,
    SetupPlan,
};
use gpui::{Context, Entity, EventEmitter};
use hbs_schema::language::{Language, LocalizedText, StatusWord};
use hbs_text::{ByteRange, Patch, Revision};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupWriteEvent {
    Changed,
    /// Every file of the plan was written; the paths in the plan's order.
    Saved {
        files: Vec<PathBuf>,
    },
}
#[derive(Clone, Debug)]
enum FileState {
    New,
    Creating(CreateRequest),
    Opening(OpenRequest),
    /// The document to write into: a created one (empty) or an opened one (its text checked
    /// in [`SetupWrite::advance`]).
    Draft(DocumentId),
    Prepared(DocumentId, Revision),
    Writing(DocumentId, Revision),
    Saved,
    Failed(LocalizedText, Option<(DocumentId, Revision)>),
}

/// A failure reason from fixed words in both languages.
fn reason(english: &str, korean: &str) -> LocalizedText {
    LocalizedText {
        english: english.to_owned(),
        korean: korean.to_owned(),
    }
}
struct Part {
    path: PathBuf,
    text: String,
    /// The text the plan was made from, for a file that is there; `None` for a new file.
    before: Option<String>,
    state: FileState,
}
pub struct SetupWrite {
    documents: Entity<Documents>,
    parts: Vec<Part>,
    started: bool,
}
impl EventEmitter<SetupWriteEvent> for SetupWrite {}
impl SetupWrite {
    pub fn new(documents: Entity<Documents>, plan: SetupPlan, cx: &mut Context<Self>) -> Self {
        cx.subscribe(&documents, |this, _, event: &DocumentEvent, cx| {
            this.event(event, cx)
        })
        .detach();
        Self {
            documents,
            parts: plan
                .files
                .into_iter()
                .map(|f| Part {
                    path: f.path,
                    text: f.text,
                    before: match f.change {
                        SetupFileChange::New => None,
                        SetupFileChange::Changed { before, .. } => Some(before),
                    },
                    state: FileState::New,
                })
                .collect(),
            started: false,
        }
    }
    pub fn begin(&mut self, cx: &mut Context<Self>) {
        if self.started && !self.can_retry() {
            return;
        }
        self.started = true;
        if self.parts.is_empty() || self.parts.iter().any(|p| !p.path.is_absolute()) {
            for part in &mut self.parts {
                part.state = FileState::Failed(
                    reason("An absolute file path is required", "파일의 절대 경로 필요"),
                    None,
                );
            }
            self.changed(cx);
            return;
        }
        for part in &mut self.parts {
            match part.state {
                FileState::New | FileState::Failed(_, None) => (),
                FileState::Failed(_, Some((id, rev))) => {
                    part.state = FileState::Prepared(id, rev);
                    continue;
                }
                _ => continue,
            }
            part.state = if part.before.is_some() {
                match self.documents.update(cx, |d, cx| d.open(&part.path, cx)) {
                    Ok(request) => FileState::Opening(request),
                    Err(e) => FileState::Failed(
                        LocalizedText::render(|lang| {
                            crate::document_words::open_error_system_text_in(lang, &e)
                        }),
                        None,
                    ),
                }
            } else {
                match self.documents.update(cx, |d, cx| d.create(&part.path, cx)) {
                    Ok(request) => FileState::Creating(request),
                    Err(e) => FileState::Failed(
                        LocalizedText::render(|lang| {
                            crate::document_words::create_refused_cause_in(lang, &e)
                        }),
                        None,
                    ),
                }
            };
        }
        self.advance(cx);
        self.changed(cx);
    }
    pub fn can_retry(&self) -> bool {
        self.parts
            .iter()
            .any(|p| matches!(p.state, FileState::Failed(..)))
            && !self.parts.iter().any(|p| {
                matches!(
                    p.state,
                    FileState::Creating(_) | FileState::Opening(_) | FileState::Writing(..)
                )
            })
    }
    /// Whether every file of the plan was written.
    pub fn saved(&self) -> bool {
        self.parts
            .iter()
            .all(|p| matches!(p.state, FileState::Saved))
    }
    /// The state of each file in `lang`, in the plan's order. `저장 중` and `저장됨` are the
    /// declared pairs (`ux.md` 3); the paths are the files' own.
    pub fn states_in(&self, lang: Language) -> Vec<(Arc<Path>, String)> {
        self.parts
            .iter()
            .map(|p| {
                (
                    Arc::from(p.path.as_path()),
                    match &p.state {
                        FileState::New => lang.label("Before writing", "작성 전").into(),
                        FileState::Creating(_) | FileState::Opening(_) => {
                            lang.label("Checking file", "파일 확인 중").into()
                        }
                        FileState::Draft(_) | FileState::Prepared(..) => {
                            lang.label("Before save", "저장 전").into()
                        }
                        FileState::Writing(..) => StatusWord::Saving.text(lang).into(),
                        FileState::Saved => StatusWord::Saved.text(lang).into(),
                        FileState::Failed(why, _) => hbs_schema::human_format!(
                            lang,
                            "Could not save · {}",
                            "저장하지 못함 · {}",
                            why.text(lang)
                        ),
                    },
                )
            })
            .collect()
    }
    fn changed(&self, cx: &mut Context<Self>) {
        cx.emit(SetupWriteEvent::Changed);
        cx.notify();
    }
    fn event(&mut self, event: &DocumentEvent, cx: &mut Context<Self>) {
        let mut changed = false;
        for part in &mut self.parts {
            let next = match (&part.state, event) {
                (FileState::Creating(p), DocumentEvent::Created { request, id })
                    if p == request =>
                {
                    FileState::Draft(*id)
                }
                (
                    FileState::Creating(p),
                    DocumentEvent::CreateFailed {
                        request, failure, ..
                    },
                ) if p == request => FileState::Failed(
                    LocalizedText::render(|lang| {
                        crate::document_words::create_failed_system_cause_in(lang, failure)
                    }),
                    None,
                ),
                (FileState::Opening(p), DocumentEvent::Opened { request, id }) if p == request => {
                    FileState::Draft(*id)
                }
                (FileState::Opening(p), DocumentEvent::OpenFailed { request, error, .. })
                    if p == request =>
                {
                    FileState::Failed(
                        LocalizedText::render(|lang| {
                            crate::document_words::open_error_system_text_in(lang, error)
                        }),
                        None,
                    )
                }
                (FileState::Writing(p, r), DocumentEvent::Saved { id, revision })
                    if p == id && r == revision =>
                {
                    FileState::Saved
                }
                (
                    FileState::Writing(p, r),
                    DocumentEvent::SaveFailed {
                        id,
                        revision,
                        error,
                    },
                ) if p == id && r == revision => FileState::Failed(
                    LocalizedText::render(|lang| {
                        crate::document_words::save_cause_system_text_in(lang, error)
                    }),
                    Some((*p, *r)),
                ),
                (FileState::Draft(p), DocumentEvent::Closed { id }) if p == id => {
                    FileState::Failed(reason("Document closed", "문서가 닫힘"), None)
                }
                _ => continue,
            };
            part.state = next;
            changed = true;
        }
        if !changed {
            return;
        }
        self.advance(cx);
        if self.saved() {
            cx.emit(SetupWriteEvent::Saved {
                files: self.parts.iter().map(|p| p.path.clone()).collect(),
            });
        }
        self.changed(cx);
    }
    fn advance(&mut self, cx: &mut Context<Self>) {
        if !self.parts.iter().all(|p| {
            matches!(
                p.state,
                FileState::Draft(_) | FileState::Prepared(..) | FileState::Saved
            )
        }) {
            return;
        }
        // Check every document in the same foreground update before changing any: a created
        // one is still empty and unedited; an opened one has no unsaved edit and holds the text
        // the plan was made from.
        for p in &mut self.parts {
            match p.state {
                FileState::Draft(id) => {
                    let snapshot = self.documents.read(cx).snapshot(id);
                    let why = match (&p.before, snapshot) {
                        (_, None) => Some(reason("Document closed", "문서가 닫힘")),
                        (None, Some(s)) if !s.text.as_bytes().is_empty() || s.can_undo => {
                            Some(reason(
                                "The document was edited after it was created",
                                "문서를 만든 뒤 다른 편집이 있음",
                            ))
                        }
                        (Some(_), Some(s)) if s.dirty => Some(LocalizedText::render(|lang| {
                            hbs_schema::human_format!(
                                lang,
                                "Unavailable (unsaved edits {})",
                                "쓸 수 없음(저장 안 된 편집 {})",
                                p.path.display()
                            )
                        })),
                        (Some(before), Some(s)) if s.text.as_bytes() != before.as_bytes() => {
                            Some(reason(
                                "The file changed after the plan was made",
                                "편집안을 지은 뒤 파일이 바뀜",
                            ))
                        }
                        _ => None,
                    };
                    if let Some(why) = why {
                        p.state = FileState::Failed(why, None);
                    }
                }
                FileState::Prepared(id, rev)
                    if self
                        .documents
                        .read(cx)
                        .snapshot(id)
                        .is_none_or(|s| s.revision != rev) =>
                {
                    p.state = FileState::Failed(
                        reason(
                            "The revision of the document to save changed",
                            "저장할 문서의 판이 달라짐",
                        ),
                        None,
                    );
                }
                _ => (),
            }
        }
        if self.can_retry() {
            return;
        }
        for p in &mut self.parts {
            if let FileState::Draft(id) = p.state {
                let before = p.before.as_deref().unwrap_or("");
                let result = self.documents.update(cx, |d, cx| {
                    let initial = d.snapshot(id).ok_or(crate::EditFailure::UnknownDocument)?;
                    d.edit(
                        id,
                        initial.revision,
                        &[narrowest(before, &p.text)],
                        EditMerge::NewStep,
                        cx,
                    )
                });
                p.state = match result {
                    Ok(s) => FileState::Prepared(id, s.revision),
                    Err(e) => FileState::Failed(
                        LocalizedText::render(|lang| {
                            crate::edit_failure_text_in(&e, lang).to_owned()
                        }),
                        None,
                    ),
                };
            }
        }
        if self.can_retry() {
            return;
        }
        for p in &mut self.parts {
            if let FileState::Prepared(id, revision) = p.state {
                p.state = match self.documents.update(cx, |d, cx| d.save(id, cx)) {
                    Ok(r) => FileState::Writing(id, r),
                    Err(e) => FileState::Failed(
                        LocalizedText::render(|lang| {
                            crate::document_words::save_cause_system_text_in(lang, &e)
                        }),
                        Some((id, revision)),
                    ),
                };
            }
        }
    }
}
/// The one patch that turns `before` into `after`: the bytes between their common start and
/// their common end (on character boundaries), so the edit touches only what changed.
fn narrowest(before: &str, after: &str) -> Patch {
    let mut start = before
        .bytes()
        .zip(after.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    while !before.is_char_boundary(start) || !after.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = before[start..]
        .bytes()
        .rev()
        .zip(after[start..].bytes().rev())
        .take_while(|(a, b)| a == b)
        .count();
    while !before.is_char_boundary(before.len() - end) || !after.is_char_boundary(after.len() - end)
    {
        end -= 1;
    }
    Patch {
        range: ByteRange {
            start,
            end: before.len() - end,
        },
        text: after[start..after.len() - end].to_owned(),
    }
}

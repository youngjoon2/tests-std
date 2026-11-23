//! A confirmed setup writes exactly the two new documents through Documents. Only after
//! both creation checks succeed do we submit writes. A partial save retains its own result.
use crate::{CreateRequest, DocumentEvent, DocumentId, Documents, EditMerge, SetupTexts};
use gpui::{Context, Entity, EventEmitter};
use hbs_text::{ByteRange, Patch, Revision};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupWriteEvent {
    Changed,
    Saved { dut: PathBuf, bench: PathBuf },
}
#[derive(Clone, Debug)]
enum FileState {
    New,
    Creating(CreateRequest),
    Draft(DocumentId),
    Prepared(DocumentId, Revision),
    Writing(DocumentId, Revision),
    Saved,
    Failed(String, Option<(DocumentId, Revision)>),
}
struct Part {
    path: PathBuf,
    text: String,
    state: FileState,
}
pub struct SetupWrite {
    folder: PathBuf,
    documents: Entity<Documents>,
    parts: [Part; 2],
    started: bool,
}
impl EventEmitter<SetupWriteEvent> for SetupWrite {}
impl SetupWrite {
    pub fn new(
        documents: Entity<Documents>,
        folder: &Path,
        texts: SetupTexts,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe(&documents, |this, _, event: &DocumentEvent, cx| {
            this.event(event, cx)
        })
        .detach();
        Self {
            folder: folder.to_owned(),
            documents,
            parts: [
                Part {
                    path: folder.join(texts.dut_file),
                    text: texts.dut,
                    state: FileState::New,
                },
                Part {
                    path: folder.join(texts.bench_file),
                    text: texts.bench,
                    state: FileState::New,
                },
            ],
            started: false,
        }
    }
    pub fn begin(&mut self, cx: &mut Context<Self>) {
        if self.started && !self.can_retry() {
            return;
        }
        self.started = true;
        if !self.folder.is_absolute()
            || self
                .parts
                .iter()
                .any(|p| p.path.parent() != Some(self.folder.as_path()))
        {
            for part in &mut self.parts {
                part.state = FileState::Failed("선택한 폴더 안의 파일 이름 필요".into(), None);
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
            part.state = match self.documents.update(cx, |d, cx| d.create(&part.path, cx)) {
                Ok(request) => FileState::Creating(request),
                Err(e) => FileState::Failed(crate::document_words::create_refused_cause(&e), None),
            };
        }
        self.advance(cx);
        self.changed(cx);
    }
    pub fn can_retry(&self) -> bool {
        self.parts
            .iter()
            .any(|p| matches!(p.state, FileState::Failed(..)))
            && !self
                .parts
                .iter()
                .any(|p| matches!(p.state, FileState::Creating(_) | FileState::Writing(..)))
    }
    pub fn states(&self) -> [(Arc<Path>, String); 2] {
        self.parts.each_ref().map(|p| {
            (
                Arc::from(p.path.as_path()),
                match &p.state {
                    FileState::New => "작성 전".into(),
                    FileState::Creating(_) => "파일 확인 중".into(),
                    FileState::Draft(_) | FileState::Prepared(..) => "저장 전".into(),
                    FileState::Writing(..) => "저장 중".into(),
                    FileState::Saved => "저장됨".into(),
                    FileState::Failed(why, _) => format!("저장 실패 · {why}"),
                },
            )
        })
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
                ) if p == request => {
                    FileState::Failed(crate::document_words::create_failed_cause(failure), None)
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
                    crate::document_words::save_cause_text(error),
                    Some((*p, *r)),
                ),
                (FileState::Draft(p), DocumentEvent::Closed { id }) if p == id => {
                    FileState::Failed("문서가 닫힘".into(), None)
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
        if self
            .parts
            .iter()
            .all(|p| matches!(p.state, FileState::Saved))
        {
            cx.emit(SetupWriteEvent::Saved {
                dut: self.parts[0].path.clone(),
                bench: self.parts[1].path.clone(),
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
        // Validate both documents in the same foreground update before changing either one.
        for p in &mut self.parts {
            match p.state {
                FileState::Draft(id)
                    if self
                        .documents
                        .read(cx)
                        .snapshot(id)
                        .is_none_or(|s| !s.text.as_bytes().is_empty() || s.can_undo) =>
                {
                    p.state = FileState::Failed("문서를 만든 뒤 다른 편집이 있음".into(), None);
                }
                FileState::Prepared(id, rev)
                    if self
                        .documents
                        .read(cx)
                        .snapshot(id)
                        .is_none_or(|s| s.revision != rev) =>
                {
                    p.state = FileState::Failed("저장할 문서의 판이 달라짐".into(), None);
                }
                _ => (),
            }
        }
        if self.can_retry() {
            return;
        }
        for p in &mut self.parts {
            if let FileState::Draft(id) = p.state {
                let result = self.documents.update(cx, |d, cx| {
                    let initial = d.snapshot(id).ok_or(crate::EditFailure::UnknownDocument)?;
                    d.edit(
                        id,
                        initial.revision,
                        &[Patch {
                            range: ByteRange { start: 0, end: 0 },
                            text: p.text.clone(),
                        }],
                        EditMerge::NewStep,
                        cx,
                    )
                });
                p.state = match result {
                    Ok(s) => FileState::Prepared(id, s.revision),
                    Err(e) => FileState::Failed(crate::edit_failure_text(&e).into(), None),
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
                        crate::document_words::save_cause_text(&e),
                        Some((id, revision)),
                    ),
                };
            }
        }
    }
}

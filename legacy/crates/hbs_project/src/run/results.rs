use super::*;
use crate::results::{ResultFileState, RunResult, SelectedResult, link_selected};
use crate::{FileError, FileErrorKind, observe_file};
use gpui::{BackgroundExecutor, Task};

pub(super) struct SelectionEntry {
    generation: Arc<()>,
    pub value: Arc<SelectedResult>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultRequestError {
    MissingRun(RunId),
    NotChosen(RunId),
    NoReadBytes(RunId),
    Superseded,
    WrongModel,
    ServiceClosed,
}
impl std::fmt::Display for ResultRequestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingRun(id) => write!(f, "실행 기록 없음: {}", id.0),
            Self::NotChosen(id) => write!(f, "RESULT 고르지 않음: 실행 {}", id.0),
            Self::NoReadBytes(id) => write!(f, "읽은 RESULT 바이트 없음: 실행 {}", id.0),
            Self::Superseded => f.write_str("나중 RESULT 요청에 밀림"),
            Self::WrongModel => f.write_str("다른 실행 모델의 RESULT 응답"),
            Self::ServiceClosed => f.write_str("실행 서비스가 닫힘"),
        }
    }
}
impl std::error::Error for ResultRequestError {}

/// An owned, local file operation. Completion never borrows the run/session.
pub struct PendingResult {
    id: RunId,
    owner: Arc<()>,
    generation: Arc<()>,
    run: Arc<RunRecord>,
    selected: SelectedResult,
    read_disk: bool,
}
pub struct ResultReply {
    id: RunId,
    owner: Arc<()>,
    generation: Arc<()>,
    selected: Arc<SelectedResult>,
}
impl PendingResult {
    /// Reading, interpretation and linking run only in background tasks.
    pub fn complete(
        self,
        executor: &BackgroundExecutor,
        current: Option<Arc<Document>>,
    ) -> Task<ResultReply> {
        let linking = executor.clone();
        executor.spawn(async move {
            let Self {
                id,
                owner,
                generation,
                run,
                mut selected,
                read_disk,
            } = self;
            if read_disk {
                read_selected(&mut selected);
            }
            link_selected(&linking, run, &mut selected, current).await;
            ResultReply {
                id,
                owner,
                generation,
                selected: Arc::new(selected),
            }
        })
    }
}

fn read_selected(selected: &mut SelectedResult) {
    let observed = if selected.path.is_absolute() {
        // The sole read. No stem/path derivation, search, detect_change, or retry.
        observe_file(&selected.path)
    } else {
        Err(FileError {
            path: selected.path.clone(),
            operation: "read selected RESULT",
            kind: FileErrorKind::InvalidPath,
        })
    };
    match observed {
        Err(error) => selected.state = ResultFileState::ReadFailed(error),
        Ok(disk) => {
            let kind = match disk.state() {
                DiskState::File { contents, .. } => {
                    selected.bytes = Some(contents.bytes.clone());
                    None
                }
                DiskState::Missing => Some(FileErrorKind::Missing),
                DiskState::Other { kind, .. } => Some(FileErrorKind::NotFile(*kind)),
            };
            if let Some(kind) = kind {
                selected.state = ResultFileState::ReadFailed(FileError {
                    path: selected.path.clone(),
                    operation: "read selected RESULT",
                    kind,
                });
            }
            selected.observation = Some(Arc::new(disk));
        }
    }
}

impl RunModel {
    /// Explicit user-selected absolute path only. Reading does not require a
    /// terminal job, summary, connection, or writable run-record storage.
    pub fn request_result(
        &mut self,
        id: RunId,
        path: PathBuf,
    ) -> Result<PendingResult, ResultRequestError> {
        let selected = SelectedResult::new(path, ResultFileState::Reading);
        self.begin_result(id, selected, true)
    }
    pub fn reread_result(&mut self, id: RunId) -> Result<PendingResult, ResultRequestError> {
        let path = self.selected_result(id)?.path.clone();
        self.request_result(id, path)
    }
    /// Explicit linking request using retained bytes; never reopens the file.
    pub fn relink_result(&mut self, id: RunId) -> Result<PendingResult, ResultRequestError> {
        let mut selected = self.selected_result(id)?.as_ref().clone();
        if selected.bytes.is_none() {
            return Err(ResultRequestError::NoReadBytes(id));
        }
        selected.state = ResultFileState::Reading;
        selected.prepare_text();
        self.begin_result(id, selected, false)
    }
    fn selected_result(&self, id: RunId) -> Result<&Arc<SelectedResult>, ResultRequestError> {
        if self.record(id).is_none() {
            return Err(ResultRequestError::MissingRun(id));
        }
        self.selected_results
            .get(&id.0)
            .map(|entry| &entry.value)
            .ok_or(ResultRequestError::NotChosen(id))
    }
    fn begin_result(
        &mut self,
        id: RunId,
        selected: SelectedResult,
        read_disk: bool,
    ) -> Result<PendingResult, ResultRequestError> {
        let run = Arc::new(
            self.record(id)
                .ok_or(ResultRequestError::MissingRun(id))?
                .clone(),
        );
        let generation = Arc::new(());
        self.selected_results.insert(
            id.0,
            SelectionEntry {
                generation: generation.clone(),
                value: Arc::new(selected.clone()),
            },
        );
        self.publish();
        Ok(PendingResult {
            id,
            owner: self.owner.clone(),
            generation,
            run,
            selected,
            read_disk,
        })
    }
    pub fn finish_result(&mut self, reply: ResultReply) -> Result<(), ResultRequestError> {
        if !Arc::ptr_eq(&self.owner, &reply.owner) {
            return Err(ResultRequestError::WrongModel);
        }
        if self.record(reply.id).is_none() {
            return Err(ResultRequestError::MissingRun(reply.id));
        }
        let Some(entry) = self.selected_results.get_mut(&reply.id.0) else {
            return Err(ResultRequestError::Superseded);
        };
        if !Arc::ptr_eq(&entry.generation, &reply.generation) {
            return Err(ResultRequestError::Superseded);
        }
        entry.value = reply.selected;
        self.publish();
        Ok(())
    }
    pub(super) fn result_snapshots(&self) -> Vec<Arc<RunResult>> {
        self.records
            .iter()
            .map(|record| {
                let selected = self
                    .selected_results
                    .get(&record.id.0)
                    .map(|entry| entry.value.clone());
                Arc::new(RunResult::assemble(Arc::new(record.clone()), selected))
            })
            .collect()
    }
}

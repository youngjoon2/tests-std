//! A history entry is inspected before the view asks for confirmation. The
//! store rechecks the selected directory and each file before removing them.
use super::*;
use gpui::{AppContext, Task};
use hbs_run_store::{CleanupError, RunSelection};

#[derive(Debug)]
pub struct SelectedRemoval {
    store: Arc<RunSelection>,
    owner: Arc<()>,
    generation: u64,
    pub(crate) folder: Arc<Path>,
}
impl SelectedRemoval {
    pub fn owned_bytes(&self) -> Result<u64, RunError> {
        self.store.owned_bytes().map_err(failure)
    }
    pub fn folder(&self) -> &Path {
        &self.folder
    }
    pub fn started_utc(&self) -> &str {
        &self.store.entry().started_utc
    }
}
pub(super) fn failure(e: CleanupError) -> RunError {
    RunError::InvalidInput(failure_reason(&e))
}
fn failure_reason(e: &CleanupError) -> hbs_schema::language::LocalizedText {
    match e {
        CleanupError::OutsideSelection => {
            hbs_schema::human_text!("Entry outside selected history", "이력의 삭제 대상과 다름")
        }
        CleanupError::UnexpectedEntry(p) => hbs_schema::human_text!(
            "Entry is not owned by the run · {}",
            "실행 기록이 소유하지 않는 항목 · {}",
            p.display()
        ),
        CleanupError::IdentityChanged(p) => hbs_schema::human_text!(
            "Selected entry changed · {}",
            "삭제 대상을 고른 뒤 바뀜 · {}",
            p.display()
        ),
        CleanupError::Pending { folder, cause } => {
            let why = failure_reason(cause);
            hbs_schema::human_text!(
                |lang| "Cleanup interrupted · {} · {}",
                "정리 중단 · {} · {}",
                folder.display(),
                why.text(lang)
            )
        }
        CleanupError::Access { path, detail } => {
            hbs_schema::language::LocalizedText::same(format!("{} · {detail}", path.display()))
        }
        CleanupError::Record(e) => {
            let why = super::load::store_reason(e);
            hbs_schema::human_text!(
                |lang| "Record verification error · {}",
                "기록 확인 오류 · {}",
                why.text(lang)
            )
        }
    }
}
impl Runs {
    fn removable(&self, folder: &Path) -> Result<&RunEntry, RunError> {
        if self.removing.is_some() {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "Deleting the selected record",
                "선택한 기록을 삭제하는 중"
            )));
        }
        if let Some(r) = self
            .snapshot
            .current
            .as_ref()
            .filter(|r| r.phase != Phase::Ended)
            && (r.folder.as_deref() == Some(folder)
                || r.folder.is_none() && folder.parent() == Some(r.request.out.as_ref()))
        {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "Active run record",
                "진행 중인 실행 기록"
            )));
        }
        let HistoryState::Ready(list) = &self.snapshot.history else {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "Reading run history",
                "실행 이력을 읽는 중"
            )));
        };
        let entry = list
            .iter()
            .find(|entry| entry.folder.as_ref() == folder)
            .ok_or_else(|| {
                RunError::InvalidInput(hbs_schema::human_text!(
                    "Run missing from current history",
                    "현재 이력에 없는 실행 기록"
                ))
            })?;
        // A folder the store could not list as a run (judgment D-12) is shown, not deleted:
        // Studio deletes only what it can show to be a run record.
        if entry.started_utc.is_none() {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "Folder not listed as a run record",
                "실행 기록으로 나열되지 않은 폴더"
            )));
        }
        Ok(entry)
    }
    pub fn select_removal(
        &self,
        folder: &Path,
        cx: &Context<Self>,
    ) -> Result<Task<Result<SelectedRemoval, RunError>>, RunError> {
        let entry = self.removable(folder)?.clone();
        let root: Arc<Path> = folder
            .parent()
            .ok_or_else(|| {
                RunError::InvalidInput(hbs_schema::human_text!(
                    "Run record folder has no parent",
                    "실행 기록 폴더의 상위 경로 없음"
                ))
            })?
            .into();
        let generation = self.history_generation;
        let owner = self.removal_owner.clone();
        if let Some((_, store)) = self.interrupted_removals.get(folder) {
            let selected = SelectedRemoval {
                store: store.clone(),
                owner,
                generation,
                folder: entry.folder,
            };
            return Ok(Task::ready(Ok(selected)));
        }
        Ok(cx.background_spawn(async move {
            // Another folder that is not a run's does not stop this one being deleted (D-12).
            let list = hbs_run_store::list_run_folders(&root).map_err(|e| failure(e.into()))?;
            let observed = list
                .into_iter()
                .filter_map(|listed| match listed {
                    hbs_run_store::ListedRun::Run(entry) => Some(entry),
                    hbs_run_store::ListedRun::Unreadable { .. } => None,
                })
                .find(|e| {
                    e.folder == entry.folder.as_ref()
                        && entry.started_utc.as_deref() == Some(e.started_utc.as_str())
                })
                .ok_or_else(|| {
                    RunError::InvalidInput(hbs_schema::human_text!(
                        "Run record changed after listing",
                        "목록을 읽은 뒤 실행 기록이 바뀜"
                    ))
                })?;
            let store = hbs_run_store::select_run(&root, &observed).map_err(failure)?;
            Ok(SelectedRemoval {
                folder: entry.folder,
                generation,
                owner,
                store: Arc::new(store),
            })
        }))
    }
    /// Consumes the confirmation. A second viewer cannot start a second removal
    /// while this one is reserved. The filesystem task continues if its viewer closes.
    pub fn confirm_removal(
        &mut self,
        selected: SelectedRemoval,
        cx: &mut Context<Self>,
    ) -> Result<(), RunError> {
        if !Arc::ptr_eq(&selected.owner, &self.removal_owner)
            || selected.generation != self.history_generation
        {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "History changed after selection",
                "삭제 대상을 고른 뒤 이력이 바뀜"
            )));
        }
        let mut entry = self.removable(&selected.folder)?.clone();
        let folder = selected.folder.clone();

        self.removing = Some(folder.clone());
        let store = selected.store;
        let work = cx.background_spawn(async move {
            let answer = hbs_run_store::delete_selected(&store);
            (store, answer)
        });
        cx.spawn(async move |this, cx| {
            let (store, result) = work.await;
            let _ = this.update(cx, |model, cx| {
                model.removing = None;
                let interrupted = matches!(result, Err(CleanupError::Pending { .. }));
                let answer = result.map_err(failure);
                if interrupted && let Err(cause) = &answer {
                    entry.state = EntryState::Unreadable(ResultsError::Read {
                        path: folder.clone(),
                        detail: hbs_schema::language::LocalizedText::render(|lang| {
                            cause.message_in(lang)
                        }),
                    });
                    model
                        .interrupted_removals
                        .insert(folder.clone(), (entry, store));
                } else if answer.is_ok() {
                    model.interrupted_removals.remove(&folder);
                }
                if (answer.is_ok() || interrupted)
                    && let Some(parent) = folder.parent()
                    && Some(parent) == model.history_root.as_deref()
                    && let Err(e) = model.read_history(parent, cx)
                {
                    Arc::make_mut(&mut model.snapshot).history = HistoryState::Failed {
                        out: parent.into(),
                        detail: hbs_schema::language::LocalizedText::render(|lang| {
                            e.message_in(lang)
                        }),
                    };
                    model.changed(cx);
                }
                cx.emit(RunsEvent::RemovalFinished {
                    folder,
                    result: answer,
                });
            });
        })
        .detach();
        Ok(())
    }
}

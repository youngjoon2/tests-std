//! A history entry is inspected before the view asks for confirmation. The
//! store rechecks the selected directory and each file before removing them.
use super::*;
use gpui::{AppContext, Task};
use hbs_run_store::{CleanupError, RunSelection};

/// What a deletion of several history records found before its confirmation (FX-RES, judgment
/// 97 4): the records it can delete, each inspected as one deletion inspects it, and the ones
/// it leaves out with why. Holding it deletes nothing.
#[derive(Debug, Default)]
pub struct SelectedRemovals {
    pub chosen: Vec<SelectedRemoval>,
    pub excluded: Vec<(Arc<Path>, RunError)>,
}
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
    failure_with_paths(e, &|p, _| p.display().to_string())
}

/// The cleanup's reason in both languages, each location named as `show` names it in that
/// language ([`super::load::record_member`]).
fn failure_with_paths(
    e: &CleanupError,
    show: &dyn Fn(&Path, hbs_schema::language::Language) -> String,
) -> hbs_schema::language::LocalizedText {
    match e {
        CleanupError::OutsideSelection => {
            hbs_schema::human_text!("Entry outside selected history", "이력의 삭제 대상과 다름")
        }
        CleanupError::UnexpectedEntry(p) => hbs_schema::human_text!(
            |lang| "Entry is not owned by the run · {}",
            "실행 기록이 소유하지 않는 항목 · {}",
            show(p, lang)
        ),
        CleanupError::IdentityChanged(p) => hbs_schema::human_text!(
            |lang| "Selected entry changed · {}",
            "삭제 대상을 고른 뒤 바뀜 · {}",
            show(p, lang)
        ),
        CleanupError::Pending { folder, cause } => {
            let why = failure_with_paths(cause, show);
            hbs_schema::human_text!(
                |lang| "Cleanup interrupted · {} · {}",
                "정리 중단 · {} · {}",
                show(folder, lang),
                why.text(lang)
            )
        }
        CleanupError::Access { path, detail } => {
            hbs_schema::language::LocalizedText::render(|lang| {
                format!("{} · {detail}", show(path, lang))
            })
        }
        CleanupError::Record(e) => {
            let why = super::load::store_reason_with_paths(e, show);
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
                "deleting the selected record",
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
                "active run record",
                "진행 중인 실행 기록"
            )));
        }
        let HistoryState::Ready(list) = &self.snapshot.history else {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "reading run history",
                "실행 이력을 읽는 중"
            )));
        };
        let entry = list
            .iter()
            .find(|entry| entry.folder.as_ref() == folder)
            .ok_or_else(|| {
                RunError::InvalidInput(hbs_schema::human_text!(
                    "run missing from current history",
                    "현재 이력에 없는 실행 기록"
                ))
            })?;
        // A folder the store could not list as a run (judgment D-12) is shown, not deleted:
        // Studio deletes only what it can show to be a run record.
        if entry.started_utc.is_none() {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "folder not listed as a run record",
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
        let root = removal_root(folder)?;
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
            let listed = hbs_run_store::list_run_folders(&root).map_err(|e| failure(e.into()));
            inspect(&root, &listed, entry, generation, owner)
        }))
    }
    /// The deletion of several records of the history (FX-RES, judgment 97 4): each folder is
    /// checked as [`Self::select_removal`] checks one, on the background executor, with one
    /// listing of each record folder. A folder that cannot be deleted (the record of the
    /// running run, a folder not listed as a run, one that changed or cannot be inspected) is
    /// left out with its reason; the rest are chosen, in the order given. Nothing is written.
    pub fn select_removals(
        &self,
        folders: &[Arc<Path>],
        cx: &Context<Self>,
    ) -> Task<SelectedRemovals> {
        let generation = self.history_generation;
        let owner = self.removal_owner.clone();
        let mut chosen = Vec::new();
        let mut excluded = Vec::new();
        let mut inspected = Vec::new();
        for folder in folders {
            let entry = match self.removable(folder) {
                Ok(entry) => entry.clone(),
                Err(error) => {
                    excluded.push((folder.clone(), error));
                    continue;
                }
            };
            match self.interrupted_removals.get(folder.as_ref()) {
                Some((_, store)) => chosen.push(SelectedRemoval {
                    store: store.clone(),
                    owner: owner.clone(),
                    generation,
                    folder: entry.folder,
                }),
                None => inspected.push(entry),
            }
        }
        cx.background_spawn(async move {
            type Listing = Result<Vec<hbs_run_store::ListedRun>, RunError>;
            let mut listings: Vec<(Arc<Path>, Listing)> = Vec::new();
            for entry in inspected {
                let folder = entry.folder.clone();
                let root = match removal_root(&folder) {
                    Ok(root) => root,
                    Err(error) => {
                        excluded.push((folder, error));
                        continue;
                    }
                };
                let at = match listings.iter().position(|(listed, _)| *listed == root) {
                    Some(at) => at,
                    None => {
                        let listed =
                            hbs_run_store::list_run_folders(&root).map_err(|e| failure(e.into()));
                        listings.push((root.clone(), listed));
                        listings.len() - 1
                    }
                };
                match inspect(&root, &listings[at].1, entry, generation, owner.clone()) {
                    Ok(selected) => chosen.push(selected),
                    Err(error) => excluded.push((folder, error)),
                }
            }
            SelectedRemovals { chosen, excluded }
        })
    }
    /// Consumes the confirmation. A second viewer cannot start a second removal
    /// while this one is reserved. The filesystem task continues if its viewer closes.
    pub fn confirm_removal(
        &mut self,
        selected: SelectedRemoval,
        cx: &mut Context<Self>,
    ) -> Result<(), RunError> {
        let entry = self.confirmed(&selected)?;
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
                let (answer, reread) = model.removed(entry, &folder, store, result);
                if reread {
                    model.reread_after_removal(&folder, cx);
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
    /// Deletes the records of one confirmation of several (FX-RES, judgment 97 4), one after the
    /// other on the background executor, as [`Self::confirm_removal`] deletes one. A record that
    /// can no longer be deleted (the history changed, its run started) is not deleted and its
    /// reason is its answer. [`RunsEvent::RemovalsFinished`] answers once for all, in the order
    /// given, and the history is read again once. Refused while another deletion is under way.
    pub fn confirm_removals(
        &mut self,
        chosen: Vec<SelectedRemoval>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunError> {
        if self.removing.is_some() {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "deleting the selected record",
                "선택한 기록을 삭제하는 중"
            )));
        }
        let mut answers: Pending = Vec::new();
        let mut work = Vec::new();
        for selected in chosen {
            let folder = selected.folder.clone();
            match self.confirmed(&selected) {
                Ok(entry) => {
                    answers.push((folder, None));
                    work.push((entry, selected));
                }
                Err(error) => answers.push((folder, Some(Err(error)))),
            }
        }
        let Some((_, first)) = work.first() else {
            cx.emit(RunsEvent::RemovalsFinished {
                results: finished(answers),
            });
            return Ok(());
        };
        self.removing = Some(first.folder.clone());
        let deletions = cx.background_spawn(async move {
            work.into_iter()
                .map(|(entry, selected)| {
                    let answer = hbs_run_store::delete_selected(&selected.store);
                    (entry, selected.folder, selected.store, answer)
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let done = deletions.await;
            let _ = this.update(cx, |model, cx| {
                model.removing = None;
                let mut reread = None;
                let mut done = done.into_iter();
                for (_, answer) in answers.iter_mut().filter(|(_, answer)| answer.is_none()) {
                    let Some((entry, folder, store, result)) = done.next() else {
                        break;
                    };
                    let (result, again) = model.removed(entry, &folder, store, result);
                    if again {
                        reread = Some(folder);
                    }
                    *answer = Some(result);
                }
                if let Some(folder) = reread {
                    model.reread_after_removal(&folder, cx);
                }
                cx.emit(RunsEvent::RemovalsFinished {
                    results: finished(answers),
                });
            });
        })
        .detach();
        Ok(())
    }
    /// The history entry of a confirmation that may still be carried out: the same model and
    /// history as its selection, and the record still deletable.
    fn confirmed(&self, selected: &SelectedRemoval) -> Result<RunEntry, RunError> {
        if !Arc::ptr_eq(&selected.owner, &self.removal_owner)
            || selected.generation != self.history_generation
        {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "History changed after selection",
                "삭제 대상을 고른 뒤 이력이 바뀜"
            )));
        }
        Ok(self.removable(&selected.folder)?.clone())
    }
    /// What the store answered for one deletion: its answer, kept as an interrupted removal
    /// when the cleanup stopped part way, and whether the history is to be read again.
    fn removed(
        &mut self,
        mut entry: RunEntry,
        folder: &Arc<Path>,
        store: Arc<RunSelection>,
        result: Result<(), CleanupError>,
    ) -> (Result<(), RunError>, bool) {
        let interrupted = matches!(result, Err(CleanupError::Pending { .. }));
        if let Err(cause @ CleanupError::Pending { .. }) = &result {
            entry.state = EntryState::Unreadable(ResultsError::Read {
                path: folder.clone(),
                detail: failure_with_paths(cause, &|p, lang| {
                    super::load::record_member(folder, p, lang)
                }),
            });
            self.interrupted_removals
                .insert(folder.clone(), (entry, store));
        } else if result.is_ok() {
            self.interrupted_removals.remove(folder);
        }
        let answer = result.map_err(failure);
        let reread = answer.is_ok() || interrupted;
        (answer, reread)
    }
    /// Reads the history again after a deletion in its folder.
    fn reread_after_removal(&mut self, folder: &Path, cx: &mut Context<Self>) {
        if let Some(parent) = folder.parent()
            && Some(parent) == self.history_root.as_deref()
            && let Err(e) = self.read_history(parent, cx)
        {
            Arc::make_mut(&mut self.snapshot).history = HistoryState::Failed {
                out: parent.into(),
                detail: hbs_schema::language::LocalizedText::render(|lang| e.message_in(lang)),
            };
            self.changed(cx);
        }
    }
}

/// The records of a confirmation of several, each with its answer once it has one.
type Pending = Vec<(Arc<Path>, Option<Result<(), RunError>>)>;

/// The answers of a confirmation of several, each one given.
fn finished(answers: Pending) -> RemovalAnswers {
    answers
        .into_iter()
        .filter_map(|(folder, answer)| Some((folder, answer?)))
        .collect()
}

/// The record folder a run folder is listed in.
fn removal_root(folder: &Path) -> Result<Arc<Path>, RunError> {
    Ok(folder
        .parent()
        .ok_or_else(|| {
            RunError::InvalidInput(hbs_schema::human_text!(
                "Run record folder has no parent",
                "실행 기록 폴더의 상위 경로 없음"
            ))
        })?
        .into())
}

/// The store's selection of `entry` from its record folder's listing `listed`: the folder found
/// again as the same run, then inspected by the store.
fn inspect(
    root: &Path,
    listed: &Result<Vec<hbs_run_store::ListedRun>, RunError>,
    entry: RunEntry,
    generation: u64,
    owner: Arc<()>,
) -> Result<SelectedRemoval, RunError> {
    let observed = listed
        .as_ref()
        .map_err(Clone::clone)?
        .iter()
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
    let store = hbs_run_store::select_run(root, observed).map_err(failure)?;
    Ok(SelectedRemoval {
        folder: entry.folder,
        generation,
        owner,
        store: Arc::new(store),
    })
}

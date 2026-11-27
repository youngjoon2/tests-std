//! Session allocation and cleanup. Only empty directories created by this allocator
//! are reclaimed here; the copy workspace and snapshot keep their own ownership rules.
use super::*;
use std::sync::atomic::{AtomicU64, Ordering};
static NEXT: AtomicU64 = AtomicU64::new(0);

#[cfg(windows)]
#[derive(Debug)]
struct Created {
    path: PathBuf,
    id: [u8; 24],
}
#[cfg(windows)]
impl Created {
    fn new(parent: &Path, name: &str) -> Result<Self, WorkspaceError> {
        let guard = DirectoryGuard::acquire_with_root_sharing(parent, false, true)?;
        let path = parent.join(name);
        let file = windows::create_directory(guard.root_file(parent)?, OsStr::new(name))
            .map_err(|e| WorkspaceError::io(&path, e))?;
        let id = windows::identity(&file).map_err(|e| WorkspaceError::io(&path, e))?;
        Ok(Self { path, id })
    }
    fn remove(self) -> Result<(), WorkspaceError> {
        let path = &self.path;
        let parent = path
            .parent()
            .ok_or_else(|| error(path, WorkspaceErrorKind::InvalidRoot))?;
        let guard = DirectoryGuard::acquire_with_root_sharing(parent, false, true)?;
        let name = path
            .file_name()
            .ok_or_else(|| error(path, WorkspaceErrorKind::InvalidName))?;
        let file = match windows::open_directory(guard.root_file(parent)?, name, true, true, false)
        {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(WorkspaceError::io(path, e)),
        };
        check_directory(&file, path)?;
        if windows::identity(&file).map_err(|e| WorkspaceError::io(path, e))? != self.id {
            return Err(error(path, WorkspaceErrorKind::CleanupIncomplete));
        }
        snapshot::dispose_created(file, path, &guard)
    }
}
#[derive(Debug)]
pub struct SessionPlaces {
    pub edits: PathBuf,
    pub snapshot: PathBuf,
    /// `<conversation folder>\control\ticket.json` (contract 59, 6.2): where the operation
    /// channel's ticket is written when the conversation opens with the operation server. The
    /// folder is made with the others; the file is written by `Conversation::open_with_control`.
    pub ticket: PathBuf,
    #[cfg(windows)]
    created: Vec<Created>,
}
impl SessionPlaces {
    /// The supplied conversations and application directories may be new.
    pub fn allocate(root: &Path) -> Result<Self, Vec<WorkspaceError>> {
        #[cfg(windows)]
        {
            let app = root
                .parent()
                .ok_or_else(|| vec![error(root, WorkspaceErrorKind::InvalidRoot)])?;
            let base = app
                .parent()
                .ok_or_else(|| vec![error(root, WorkspaceErrorKind::InvalidRoot)])?;
            let names = [app, root].map(|p| {
                p.file_name()
                    .and_then(OsStr::to_str)
                    .ok_or_else(|| vec![error(root, WorkspaceErrorKind::InvalidRoot)])
            });
            let [app_name, root_name] = names;
            persistent_directory(base, &[app_name?, root_name?], true).map_err(|e| vec![e])?;
            let seq = NEXT
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                .map_err(|_| {
                    vec![WorkspaceError::io(
                        root,
                        std::io::Error::other("session number exhausted"),
                    )]
                })?;
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| vec![WorkspaceError::io(root, std::io::Error::other(e))])?
                .as_nanos();
            let container =
                Created::new(root, &format!("session-{stamp:x}-{seq:x}")).map_err(|e| vec![e])?;
            let mut result = Self {
                edits: container.path.join("edits"),
                snapshot: container.path.join("knowledge").join("snapshot.json"),
                ticket: container.path.join("control").join("ticket.json"),
                created: vec![container],
            };
            for child in ["edits", "knowledge", "control"] {
                match Created::new(&result.created[0].path, child) {
                    Ok(directory) => result.created.push(directory),
                    Err(e) => {
                        let mut errors = vec![e];
                        errors.extend(result.cleanup());
                        return Err(errors);
                    }
                }
            }
            Ok(result)
        }
        #[cfg(not(windows))]
        {
            let _ = root;
            Err(vec![WorkspaceError::io(
                root,
                std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "Windows session directories required",
                ),
            )])
        }
    }
    pub fn cleanup(self) -> Vec<WorkspaceError> {
        #[cfg(windows)]
        {
            self.created
                .into_iter()
                .rev()
                .filter_map(|d| d.remove().err())
                .collect()
        }
        #[cfg(not(windows))]
        {
            vec![]
        }
    }
}

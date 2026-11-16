#[cfg(windows)]
#[path = "windows.rs"]
mod implementation;

#[cfg(not(windows))]
mod implementation {
    use crate::{Error, ErrorKind, Termination};
    use std::process::{Child, Command};
    pub(crate) struct Owner;
    impl Owner {
        pub(crate) fn termination_task(&self) -> Result<fn() -> Result<(), Error>, Error> {
            Err(Error::new(
                ErrorKind::ForceForbidden,
                "terminate",
                "cooperative process",
            ))
        }
        pub(crate) fn on_exit(&self) -> impl FnOnce() -> Result<(), Error> + Send + 'static {
            || Ok(())
        }
    }
    pub(crate) fn spawn(
        command: &mut Command,
        policy: Termination,
    ) -> Result<(Child, Owner), Error> {
        if policy == Termination::OwnedTree {
            return Err(Error::new(
                ErrorKind::UnsupportedTreeTermination,
                "spawn",
                "owned trees are implemented on Windows only",
            ));
        }
        command
            .spawn()
            .map(|c| (c, Owner))
            .map_err(|e| Error::new(ErrorKind::Spawn, "spawn", e))
    }
}
pub(crate) use implementation::{Owner, spawn};

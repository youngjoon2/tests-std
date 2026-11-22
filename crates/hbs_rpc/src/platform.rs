#[cfg(windows)]
#[path = "windows.rs"]
mod implementation;

#[cfg(not(windows))]
mod implementation {
    use crate::{Error, ErrorKind, rpc::Sink};
    use std::{
        io::{self, Write},
        process::{Child, Command},
    };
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
    /// Launch `command`; `owned_tree` is the policy `OwnedTree`, otherwise
    /// `Cooperative` (`LaunchSpec::spawn` refuses `SafeOnEof` before this).
    pub(crate) fn spawn(command: &mut Command, owned_tree: bool) -> Result<(Child, Owner), Error> {
        if owned_tree {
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
    /// Not verified on other operating systems (contract 10): std's handles
    /// are used as they are.
    pub(crate) fn check_served_stdio() -> Result<(), Error> {
        Ok(())
    }
    /// This process's stdout through std's lock. Std offers no way to close
    /// the descriptor without leaving `print!` a number another file may get,
    /// so here closing the output only stops the writes; the descriptor
    /// closes when the process exits.
    pub(crate) struct ServedOutput;
    impl Write for ServedOutput {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            io::stdout().lock().write(bytes)
        }
        fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
            let mut out = io::stdout().lock();
            out.write_all(bytes)?;
            out.flush()
        }
        fn flush(&mut self) -> io::Result<()> {
            io::stdout().lock().flush()
        }
    }
    impl Sink for ServedOutput {
        fn finish(mut self) -> io::Result<()> {
            self.flush()
        }
    }
}
pub(crate) use implementation::{Owner, ServedOutput, check_served_stdio, spawn};

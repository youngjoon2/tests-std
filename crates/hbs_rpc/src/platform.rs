#[cfg(windows)]
#[path = "windows.rs"]
mod implementation;

#[cfg(windows)]
pub(crate) use implementation::system_root;

#[cfg(not(windows))]
mod implementation {
    use crate::{Containment, Error, ErrorKind, ProcessStamp, Recorded, Termination, rpc::Sink};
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
    pub(crate) fn spawn(
        command: &mut Command,
        termination: Termination,
    ) -> Result<(Child, Owner), Error> {
        if termination != Termination::Cooperative {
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
    fn unsupported(operation: &str) -> Error {
        Error::new(
            ErrorKind::OperatingSystem,
            operation,
            "process and job observations are implemented on Windows only",
        )
    }
    pub(crate) fn containment() -> Containment {
        Containment {
            in_job: Err(unsupported("containment")),
            kill_on_close: Err(unsupported("containment")),
            breakaway: Err(unsupported("containment")),
        }
    }
    pub(crate) fn own_stamp() -> Result<ProcessStamp, Error> {
        Err(unsupported("own_stamp"))
    }
    pub(crate) fn child_stamp(_: &Child) -> Result<ProcessStamp, Error> {
        Err(unsupported("child_stamp"))
    }
    pub(crate) fn end_recorded(_: ProcessStamp) -> Result<Recorded, Error> {
        Err(unsupported("end_recorded"))
    }
    pub(crate) fn recorded_life(_: ProcessStamp) -> Result<crate::RecordedLife, Error> {
        Err(unsupported("recorded_life"))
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
pub(crate) use implementation::{
    Owner, ServedOutput, check_served_stdio, child_stamp, containment, end_recorded, own_stamp,
    recorded_life, spawn,
};

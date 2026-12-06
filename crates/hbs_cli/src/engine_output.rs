//! The executable's stderr cannot hold the control owner or its heartbeat clock.
//! One bounded queue feeds a separate OS writer; failure returns to the engine as output loss.
use crate::CliError;
use std::{
    io::{self, Write},
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

const CHUNKS: usize = 16;
const CHUNK_BYTES: usize = hbs_rpc::MAX_LINE_BYTES;
const FINISH_LIMIT: Duration = Duration::from_secs(5);

pub struct EngineDiagnostics {
    send: Option<mpsc::SyncSender<Vec<u8>>>,
    done: mpsc::Receiver<io::Result<()>>,
    failed: Arc<Mutex<Option<String>>>,
}

impl EngineDiagnostics {
    /// The process entry point uses this nonblocking writer as `engine`'s error stream.
    pub fn open() -> Result<Self, CliError> {
        Self::with_writer(Box::new(io::stderr()))
    }

    fn with_writer(mut writer: Box<dyn Write + Send>) -> Result<Self, CliError> {
        let (send, receive) = mpsc::sync_channel::<Vec<u8>>(CHUNKS);
        let (complete, done) = mpsc::channel();
        let failed = Arc::new(Mutex::new(None));
        let failure = failed.clone();
        std::thread::Builder::new()
            .name("engine stderr".into())
            .spawn(move || {
                let result = (|| {
                    while let Ok(bytes) = receive.recv() {
                        writer.write_all(&bytes)?;
                    }
                    writer.flush()
                })();
                if let Err(error) = &result {
                    *failure.lock().unwrap_or_else(|poison| poison.into_inner()) =
                        Some(error.to_string());
                }
                let _owner_ended = complete.send(result);
            })
            .map_err(|error| {
                let text = error.to_string();
                crate::engine_control::failure(hbs_schema::human_text!(
                    |lang| "diagnostic writer: {}",
                    "진단 기록자: {}",
                    crate::presentation::raw_in(lang, crate::presentation::Raw::Os, &text)
                ))
            })?;
        Ok(Self {
            send: Some(send),
            done,
            failed,
        })
    }

    /// Called after the run is safe and control ended. This never waits without a bound.
    pub fn finish(mut self) -> Result<(), CliError> {
        self.send.take();
        self.done
            .recv_timeout(FINISH_LIMIT)
            .map_err(|error| {
                crate::engine_control::failure(match error {
                    mpsc::RecvTimeoutError::Timeout => hbs_schema::human_text!(
                        "diagnostic writer completion: the writer did not end in time",
                        "진단 기록자 완료: 기록자가 제때 끝나지 않음"
                    ),
                    mpsc::RecvTimeoutError::Disconnected => hbs_schema::human_text!(
                        "diagnostic writer completion: the writer ended without an answer",
                        "진단 기록자 완료: 기록자가 답 없이 끝남"
                    ),
                })
            })?
            .map_err(|error| {
                let text = error.to_string();
                crate::engine_control::failure(hbs_schema::human_text!(
                    |lang| "diagnostic writer: {}",
                    "진단 기록자: {}",
                    crate::presentation::raw_in(lang, crate::presentation::Raw::Os, &text)
                ))
            })
    }
}

impl Write for EngineDiagnostics {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if let Some(error) = self
            .failed
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .as_ref()
        {
            return Err(io::Error::other(error.clone()));
        }
        let count = bytes.len().min(CHUNK_BYTES);
        let Some(send) = &self.send else {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "diagnostic output closed",
            ));
        };
        send.try_send(bytes[..count].to_vec())
            .map_err(|error| match error {
                mpsc::TrySendError::Full(_) => {
                    io::Error::new(io::ErrorKind::WouldBlock, "diagnostic output queue full")
                }
                mpsc::TrySendError::Disconnected(_) => {
                    io::Error::new(io::ErrorKind::BrokenPipe, "diagnostic writer ended")
                }
            })?;
        Ok(count)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Held {
        entered: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl Write for Held {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.entered.send(()).unwrap();
            self.release.recv().unwrap();
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Catches a diagnostic pipe blocking the control owner or allowing an unbounded buffer.
    #[test]
    fn a_blocked_os_writer_leaves_bounded_nonblocking_admission() {
        let (entered, ready) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let mut output = EngineDiagnostics::with_writer(Box::new(Held {
            entered,
            release: wait,
        }))
        .unwrap();
        output.write_all(b"first").unwrap();
        ready.recv_timeout(FINISH_LIMIT).unwrap();
        for _ in 0..CHUNKS {
            output.write_all(b"queued").unwrap();
        }
        assert_eq!(
            output.write(b"full").unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        for _ in 0..=CHUNKS {
            release.send(()).unwrap();
        }
        output.finish().unwrap();
    }
}

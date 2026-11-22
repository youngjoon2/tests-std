//! A bounded, full-duplex in-memory channel. No peer process, port or worker thread.

use std::{
    collections::VecDeque,
    sync::{Arc, Condvar, Mutex, MutexGuard},
    time::Instant,
};

use crate::{
    Channel, ControlLines, MAX_TRANSFER_BYTES, TransportError, TransportErrorKind, check_deadline,
    check_size,
};

struct State {
    received: [VecDeque<u8>; 2],
    closed: [bool; 2],
}

struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

pub struct MemoryChannel {
    shared: Arc<Shared>,
    side: usize,
}

pub fn pair() -> (MemoryChannel, MemoryChannel) {
    let shared = Arc::new(Shared {
        state: Mutex::new(State {
            received: [VecDeque::new(), VecDeque::new()],
            closed: [false; 2],
        }),
        changed: Condvar::new(),
    });
    (
        MemoryChannel {
            shared: Arc::clone(&shared),
            side: 0,
        },
        MemoryChannel { shared, side: 1 },
    )
}

impl MemoryChannel {
    fn lock(&self, op: &'static str) -> Result<MutexGuard<'_, State>, TransportError> {
        self.shared
            .state
            .lock()
            .map_err(|_| TransportError::new(TransportErrorKind::Poisoned, op))
    }

    fn wait<'a>(
        &self,
        state: MutexGuard<'a, State>,
        deadline: Instant,
        op: &'static str,
    ) -> Result<MutexGuard<'a, State>, TransportError> {
        let Some(remaining) = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
        else {
            return Err(TransportError::new(TransportErrorKind::Timeout, op));
        };
        self.shared
            .changed
            .wait_timeout(state, remaining)
            .map(|(state, _)| state)
            .map_err(|_| TransportError::new(TransportErrorKind::Poisoned, op))
    }

    fn take(
        &self,
        buffer: &mut [u8],
        deadline: Instant,
        wait: bool,
    ) -> Result<usize, TransportError> {
        check_size(buffer.len(), "memory read")?;
        let mut state = self.lock("memory read")?;
        loop {
            check_deadline(deadline, "memory read")?;
            if state.closed[self.side] {
                return Err(TransportError::new(
                    TransportErrorKind::Closed,
                    "memory read",
                ));
            }
            if buffer.is_empty() {
                return Ok(0);
            }
            let queue = &mut state.received[self.side];
            if !queue.is_empty() {
                let count = buffer.len().min(queue.len());
                for (dest, byte) in buffer[..count].iter_mut().zip(queue.drain(..count)) {
                    *dest = byte;
                }
                self.shared.changed.notify_all();
                return Ok(count);
            }
            if state.closed[1 - self.side] {
                return Err(TransportError::new(
                    TransportErrorKind::Closed,
                    "memory read",
                ));
            }
            if !wait {
                return Ok(0);
            }
            state = self.wait(state, deadline, "memory read")?;
        }
    }
}

impl Channel for MemoryChannel {
    fn write_all(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), TransportError> {
        check_size(bytes.len(), "memory write")?;
        let mut state = self.lock("memory write")?;
        loop {
            check_deadline(deadline, "memory write")?;
            if state.closed[0] || state.closed[1] {
                return Err(TransportError::new(
                    TransportErrorKind::Closed,
                    "memory write",
                ));
            }
            let queue = &mut state.received[1 - self.side];
            if bytes.len() <= MAX_TRANSFER_BYTES - queue.len() {
                queue.extend(bytes);
                self.shared.changed.notify_all();
                return Ok(());
            }
            state = self.wait(state, deadline, "memory write")?;
        }
    }

    fn read(&mut self, buffer: &mut [u8], deadline: Instant) -> Result<usize, TransportError> {
        self.take(buffer, deadline, true)
    }

    fn read_available(
        &mut self,
        buffer: &mut [u8],
        deadline: Instant,
    ) -> Result<usize, TransportError> {
        self.take(buffer, deadline, false)
    }

    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError> {
        check_deadline(deadline, "memory purge")?;
        let mut state = self.lock("memory purge")?;
        if state.closed[self.side] {
            return Err(TransportError::new(
                TransportErrorKind::Closed,
                "memory purge",
            ));
        }
        state.received[self.side].clear();
        self.shared.changed.notify_all();
        Ok(())
    }

    fn close(&mut self) -> Result<(), TransportError> {
        let mut state = self.lock("memory close")?;
        state.closed[self.side] = true;
        state.received[self.side].clear();
        self.shared.changed.notify_all();
        Ok(())
    }

    fn control_lines(&mut self, deadline: Instant) -> Result<ControlLines, TransportError> {
        check_deadline(deadline, "memory control lines")?;
        Err(TransportError::new(
            TransportErrorKind::Unsupported,
            "memory control lines",
        ))
    }
}

impl Drop for MemoryChannel {
    fn drop(&mut self) {
        // Poison stays visible to all IO calls. During destruction still mark this end
        // closed and wake waiters; nobody treats the poisoned state as successful IO.
        let mut state = match self.shared.state.lock() {
            Ok(state) => state,
            Err(poison) => poison.into_inner(),
        };
        state.closed[self.side] = true;
        state.received[self.side].clear();
        self.shared.changed.notify_all();
    }
}

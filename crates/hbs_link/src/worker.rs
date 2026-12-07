//! One bounded, priority dispatch queue per endpoint. Jobs only queue RPC writes;
//! waiting for a device reply happens outside this worker.
use std::{
    collections::VecDeque,
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

use futures::channel::oneshot;
use hbs_rpc::{
    Connection, Error, ErrorKind, Exit, Id, Lane, Outcome, PendingResponse, ProcessStamp, RawValue,
    Reaped, Receipt, TerminationSignal, wait_until,
};

const DISPATCH_LIMIT: Duration = Duration::from_secs(10);
const END_LIMIT: Duration = Duration::from_secs(5);
const CAPACITY: [usize; 4] = [1, hbs_rpc::KICK_SEND_SLOTS, hbs_rpc::FLOW_SEND_SLOTS, 16];
type Job = Box<dyn FnOnce(&mut Connection) + Send>;
type ExitWait = Box<dyn Fn(Duration) -> Option<Exit> + Send + Sync>;

#[derive(Default)]
struct Queues {
    lanes: [VecDeque<Job>; 4],
    closed: bool,
    ending: bool,
}

#[derive(Default)]
struct Shared {
    queues: Mutex<Queues>,
    changed: Condvar,
}

pub(crate) struct Worker {
    shared: Arc<Shared>,
    termination: TerminationSignal,
    stamp: Result<ProcessStamp, Error>,
    exit: ExitWait,
}

pub(crate) fn error(kind: ErrorKind, detail: impl Into<String>) -> Error {
    Error {
        kind,
        operation: "endpoint dispatch".to_owned(),
        detail: detail.into(),
        path: None,
        excerpt: Vec::new(),
    }
}

fn index(lane: Lane) -> Result<usize, Error> {
    match lane {
        Lane::Urgent => Ok(0),
        Lane::Kick => Ok(1),
        Lane::Flow => Ok(2),
        Lane::Normal => Ok(3),
        _ => Err(error(ErrorKind::Worker, "unknown dispatch lane")),
    }
}

impl Shared {
    fn push(&self, lane: Lane, end: bool, job: Job) -> Result<(), Error> {
        let mut queues = self
            .queues
            .lock()
            .map_err(|_| error(ErrorKind::Worker, "poisoned endpoint queue"))?;
        if queues.closed || queues.ending {
            return Err(error(ErrorKind::Closed, "endpoint dispatcher is closed"));
        }
        let slot = index(lane)?;
        if queues.lanes[slot].len() >= CAPACITY[slot] {
            return Err(error(
                ErrorKind::QueueFull,
                format!("{lane:?} endpoint queue is full"),
            ));
        }
        queues.ending = end;
        queues.lanes[slot].push_back(job);
        self.changed.notify_one();
        Ok(())
    }

    fn pop(&self) -> Option<Job> {
        let mut queues = self.queues.lock().ok()?;
        loop {
            if queues.closed {
                return None;
            }
            for lane in &mut queues.lanes {
                if let Some(job) = lane.pop_front() {
                    return Some(job);
                }
            }
            queues = self.changed.wait(queues).ok()?;
        }
    }
}

impl Worker {
    pub(crate) fn new(mut connection: Connection) -> Result<Self, Error> {
        let termination = connection.termination();
        let stamp = connection.stamp();
        let exit = connection.process_exit();
        let shared = Arc::new(Shared::default());
        let running = Arc::clone(&shared);
        thread::Builder::new()
            .name("hbs-link-endpoint".to_owned())
            .spawn(move || {
                while let Some(job) = running.pop() {
                    job(&mut connection);
                }
                // SafeOnEof: dropping the connection closes stdin, without killing.
            })
            .map_err(|cause| error(ErrorKind::Worker, cause.to_string()))?;
        Ok(Self {
            shared,
            termination,
            stamp,
            exit: Box::new(move |limit| wait_until(&mut exit.clone(), limit).ok()?.ok()),
        })
    }

    fn submit<T: Send + 'static>(
        &self,
        lane: Lane,
        end: bool,
        run: impl FnOnce(&mut Connection) -> T + Send + 'static,
    ) -> Result<oneshot::Receiver<T>, Error> {
        let (send, receive) = oneshot::channel();
        self.shared.push(
            lane,
            end,
            Box::new(move |connection| {
                // A dropped receiver belongs to a host which already stopped waiting.
                let _receiver_gone = send.send(run(connection));
            }),
        )?;
        Ok(receive)
    }

    fn dispatch<T: Send + 'static>(
        &self,
        lane: Lane,
        run: impl FnOnce(&mut Connection) -> Result<T, Error> + Send + 'static,
    ) -> Result<T, Error> {
        let mut receive = self.submit(lane, false, run)?;
        match wait_until(&mut receive, DISPATCH_LIMIT) {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(error(
                ErrorKind::Closed,
                "endpoint worker ended before dispatch",
            )),
            Err(_) => Err(error(
                ErrorKind::Worker,
                "endpoint dispatch deadline elapsed",
            )),
        }
    }

    pub(crate) fn request_in(
        &self,
        lane: Lane,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<PendingResponse, Error> {
        let method = method.to_owned();
        let params = params.map(ToOwned::to_owned);
        self.dispatch(lane, move |connection| {
            connection.request_in(lane, &method, params.as_deref())
        })
    }

    pub(crate) fn notify_in(
        &self,
        lane: Lane,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<Receipt, Error> {
        let method = method.to_owned();
        let params = params.map(ToOwned::to_owned);
        self.dispatch(lane, move |connection| {
            connection.notify_in(lane, &method, params.as_deref())
        })
    }

    pub(crate) fn respond(&self, id: &Id, outcome: Outcome<'_>) -> Result<Receipt, Error> {
        let id = id.clone();
        let (is_error, value) = match outcome {
            Outcome::Result(value) => (false, value.to_owned()),
            Outcome::Error(value) => (true, value.to_owned()),
        };
        self.dispatch(Lane::Normal, move |connection| {
            connection.respond(
                &id,
                if is_error {
                    Outcome::Error(&value)
                } else {
                    Outcome::Result(&value)
                },
            )
        })
    }

    pub(crate) fn termination(&self) -> TerminationSignal {
        self.termination.clone()
    }
    pub(crate) fn stamp(&self) -> Result<ProcessStamp, Error> {
        self.stamp.clone()
    }

    pub(crate) fn finish(&self, limit: Duration) -> Reaped {
        let queued = self.submit(Lane::Normal, false, move |connection| {
            connection.close_stdin();
            connection.reap_within(limit)
        });
        let mut receive = match queued {
            Ok(receive) => receive,
            Err(error) => return Reaped::Failed(error),
        };
        match wait_until(&mut receive, limit.saturating_add(DISPATCH_LIMIT)) {
            Ok(Ok(reaped)) => reaped,
            Ok(Err(_)) => Reaped::Failed(error(
                ErrorKind::Closed,
                "endpoint worker ended before reaping",
            )),
            // The dispatcher did not get to the wait: only the process's own exit is known.
            Err(_) => match self.exited(Duration::ZERO) {
                Some(exit) => Reaped::Unsettled {
                    exit,
                    failure: None,
                },
                None => Reaped::StillRunning,
            },
        }
    }

    /// The exit of the process itself, when it was seen within `limit`.
    pub(crate) fn exited(&self, limit: Duration) -> Option<Exit> {
        (self.exit)(limit)
    }

    /// Called only by the host's EndAdapter branch. No other route kills a process.
    pub(crate) fn end(&self) -> Result<oneshot::Receiver<Result<Exit, Error>>, Error> {
        self.submit(Lane::Urgent, true, |connection| {
            let mut ending = Box::pin(connection.terminate());
            match wait_until(&mut ending, END_LIMIT) {
                Ok(result) => result,
                Err(_) => Err(error(
                    ErrorKind::Worker,
                    "adapter termination deadline elapsed",
                )),
            }
        })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        if let Ok(mut queues) = self.shared.queues.lock() {
            queues.closed = true;
            // Dispatch jobs not yet accepted by RPC do not survive the owner.
            for lane in &mut queues.lanes {
                lane.clear();
            }
        }
        self.shared.changed.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dropped(u8, Arc<Mutex<Vec<u8>>>);
    impl Drop for Dropped {
        fn drop(&mut self) {
            self.1.lock().unwrap().push(self.0);
        }
    }

    fn job(label: u8, seen: &Arc<Mutex<Vec<u8>>>) -> Job {
        let dropped = Dropped(label, Arc::clone(seen));
        Box::new(move |_| drop(dropped))
    }

    #[test]
    fn urgent_kick_flow_and_normal_have_independent_bounds_and_priority() {
        let shared = Shared::default();
        let seen = Arc::new(Mutex::new(Vec::new()));
        for (lane, count, label) in [
            (Lane::Normal, 16, 3),
            (Lane::Flow, 8, 2),
            (Lane::Kick, 8, 1),
            (Lane::Urgent, 1, 0),
        ] {
            for _ in 0..count {
                shared.push(lane, false, job(label, &seen)).unwrap();
            }
            assert_eq!(
                shared.push(lane, false, job(9, &seen)).unwrap_err().kind,
                ErrorKind::QueueFull
            );
        }
        seen.lock().unwrap().clear();
        for _ in 0..33 {
            drop(shared.pop().unwrap());
        }
        assert_eq!(
            *seen.lock().unwrap(),
            [vec![0], vec![1; 8], vec![2; 8], vec![3; 16]].concat()
        );
    }

    #[test]
    fn an_accepted_end_refuses_further_work_before_the_rpc_queue() {
        let shared = Shared::default();
        shared.push(Lane::Urgent, true, Box::new(|_| {})).unwrap();
        assert_eq!(
            shared
                .push(Lane::Flow, false, Box::new(|_| {}))
                .unwrap_err()
                .kind,
            ErrorKind::Closed
        );
    }
}

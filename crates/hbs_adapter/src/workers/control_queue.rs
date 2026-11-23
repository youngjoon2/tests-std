use super::{Completion, Control};
use crate::{AdapterExit, dispatch::Dispatch};
use std::{
    sync::{Arc, Condvar, Mutex},
    time::Instant,
};

struct Queue {
    work: Vec<Control>,
    closed: bool,
}
pub(super) struct Receiver {
    queue: Mutex<Queue>,
    ready: Condvar,
}
pub(crate) struct ControlSender(Arc<Receiver>);

pub(super) fn channel() -> (ControlSender, Arc<Receiver>) {
    let receive = Arc::new(Receiver {
        queue: Mutex::new(Queue {
            work: Vec::new(),
            closed: false,
        }),
        ready: Condvar::new(),
    });
    (ControlSender(receive.clone()), receive)
}
impl ControlSender {
    pub(crate) fn try_send(&self, work: Control) -> Result<(), &'static str> {
        let mut queue = self
            .0
            .queue
            .lock()
            .map_err(|_| "control queue lock poisoned")?;
        if queue.closed {
            return Err("control queue is closed");
        }
        if queue.work.len() >= hbs_rpc::EVENT_CAPACITY {
            return Err("control queue is full");
        }
        queue.work.push(work);
        self.0.ready.notify_all();
        Ok(())
    }
}
impl Drop for ControlSender {
    fn drop(&mut self) {
        // A poisoned queue already caused a visible loss; wake its worker to exit too.
        match self.0.queue.lock() {
            Ok(mut queue) => queue.closed = true,
            Err(poison) => poison.into_inner().closed = true,
        }
        self.0.ready.notify_all();
    }
}
fn priority(work: &Control) -> u8 {
    match work {
        Control::Kick(..) => 0,
        Control::Cancel(..) => 1,
        Control::Health(..) | Control::Tunnel(..) => 2,
    }
}
impl Receiver {
    #[cfg(test)]
    pub(super) fn next(&self, dispatch: &Dispatch<Completion>) -> Option<Control> {
        self.next_in(dispatch, None)
    }
    pub(super) fn next_lane(&self, dispatch: &Dispatch<Completion>, lane: u8) -> Option<Control> {
        self.next_in(dispatch, Some(lane))
    }
    fn next_in(&self, dispatch: &Dispatch<Completion>, lane: Option<u8>) -> Option<Control> {
        let fail = || {
            dispatch.lose(
                AdapterExit::Io,
                "control queue lock poisoned",
                Instant::now(),
            )
        };
        let mut queue = match self.queue.lock() {
            Ok(queue) => queue,
            Err(_) => {
                fail();
                return None;
            }
        };
        loop {
            if let Some(index) = queue
                .work
                .iter()
                .enumerate()
                .filter(|(_, work)| lane.is_none_or(|lane| control_lane(work) == lane))
                .min_by_key(|(index, work)| (priority(work), *index))
                .map(|(index, _)| index)
            {
                return Some(queue.work.remove(index));
            }
            if queue.closed {
                return None;
            }
            queue = match self.ready.wait(queue) {
                Ok(queue) => queue,
                Err(_) => {
                    fail();
                    return None;
                }
            };
        }
    }
}
fn control_lane(work: &Control) -> u8 {
    match work {
        Control::Cancel(..) => 0,
        Control::Kick(..) => 1,
        Control::Health(..) => 2,
        Control::Tunnel(..) => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pending_kick_and_cancel_overtake_normal_control_without_reordering_their_peers() {
        let (send, receive) = channel();
        let dispatch = Dispatch::new();
        let now = Instant::now();
        send.try_send(Control::Health(hbs_rpc::Id::Null, "EXAMPLE".into(), now))
            .unwrap();
        send.try_send(Control::Cancel("c1".into())).unwrap();
        send.try_send(Control::Kick("EXAMPLE".into(), now)).unwrap();
        send.try_send(Control::Cancel("c2".into())).unwrap();
        assert!(matches!(receive.next(&dispatch), Some(Control::Kick(..))));
        assert!(matches!(receive.next(&dispatch), Some(Control::Cancel(call)) if call == "c1"));
        assert!(matches!(receive.next(&dispatch), Some(Control::Cancel(call)) if call == "c2"));
        assert!(matches!(receive.next(&dispatch), Some(Control::Health(..))));
        drop(send);
        assert!(receive.next(&dispatch).is_none());
    }
}

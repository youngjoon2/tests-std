//! Bounded ingress shared by the independent readers and the dispatcher. No device lock.
use crate::{AdapterExit, DeviceError, DispatchPriority, DriverOutput, OutputSender};
use futures::{future::poll_fn, task::AtomicWaker};
use hbs_rpc::{Intake, Message, MessageKind};
use hbs_wire::device::{ErrorKind, Method};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, MutexGuard},
    task::Poll,
    time::Instant,
};

pub(crate) struct Incoming {
    pub(crate) message: Message,
    pub(crate) received: Instant,
    pub(crate) round: Option<Instant>,
    priority: DispatchPriority,
    order: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;
    use hbs_wire::{
        Known,
        device::{Log, LogLevel, TunnelAddress, TunnelWrite},
    };

    #[test]
    fn safety_round_hand_cases_use_the_ingress_clock_for_requests_and_eof() {
        use std::time::Duration;
        let base = Instant::now();
        let at = |s: &str| base + Duration::from_millis(s.parse().unwrap());
        let mut lines = include_str!("../../../fixtures/s3/adapter/safety-round.cases").lines();
        assert_eq!(lines.next(), Some("hbs-safety-round 1"));
        let mut dispatch = Dispatch::<()>::new();
        let mut observed = None;
        for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
            let fields: Vec<_> = line.split_whitespace().collect();
            match fields.as_slice() {
                ["case", _] => {
                    assert!(observed.is_none());
                    dispatch = Dispatch::new();
                }
                ["receive", ms, operation, args @ ..] => {
                    assert!(observed.is_none());
                    let received = at(ms);
                    let origin = if *operation == "eof" {
                        dispatch.lose(AdapterExit::Io, "hand EOF", received);
                        let Signal::Loss(loss) = block_on(dispatch.next(true)) else {
                            panic!("{line}")
                        };
                        Some(loss.round)
                    } else {
                        let method = match *operation {
                            "safe" => Method::DeviceSafe,
                            "kick" => Method::DeviceKick,
                            "cancel" => Method::DeviceCancel,
                            "credit" => Method::DeviceCredit,
                            "invoke" => Method::DeviceInvoke,
                            _ => panic!("unknown operation {line}"),
                        };
                        let intake = include_str!("../tests/contract/data/intake.lines");
                        let session = include_str!(
                            "../../../fixtures/s2/transcripts/a_fail_current.transcript"
                        );
                        let message = intake
                            .lines()
                            .skip(1)
                            .chain(session.lines().filter_map(|line| line.strip_prefix("> ")))
                            .map(|line| Message::parse(line.as_bytes()).unwrap())
                            .find(|message| match &message.kind {
                                MessageKind::Request { method: name, .. } => {
                                    name == method.as_str()
                                        && method.kind() == hbs_wire::device::MessageKind::Request
                                }
                                MessageKind::Notification { method: name } => {
                                    name == method.as_str()
                                        && method.kind()
                                            == hbs_wire::device::MessageKind::Notification
                                }
                                _ => false,
                            })
                            .expect("hand transcript with the requested envelope");
                        dispatch.push(message, received);
                        let Signal::Incoming(incoming) = block_on(dispatch.next(true)) else {
                            panic!("{line}")
                        };
                        incoming.round
                    };
                    if let Some(origin) = origin {
                        let delay = match args {
                            [_, delay] => delay.parse().unwrap(),
                            [] if *operation == "eof" => 0,
                            _ => panic!("bad safety input {line}"),
                        };
                        let due = crate::plans::item_due(origin, delay).unwrap().max(received);
                        observed = Some((origin, due));
                    }
                }
                ["expect", origin, earliest] => {
                    assert_eq!(observed.take(), Some((at(origin), at(earliest))), "{line}")
                }
                _ => panic!("bad hand row {line}"),
            }
        }
        assert!(observed.is_none());
    }

    fn tunnel() -> DriverOutput {
        DriverOutput::Tunnel(TunnelWrite {
            tunnel: TunnelAddress::parse("tunnel:EXAMPLE").unwrap(),
            bytes: vec![0, 255],
        })
    }
    fn log() -> DriverOutput {
        DriverOutput::Log(Log {
            level: Known::Known(LogLevel::Info),
            text: "EXAMPLE".into(),
        })
    }

    #[test]
    fn completed_io_does_not_hide_its_final_tunnel_output_from_shutdown() {
        let dispatch = Dispatch::<()>::new();
        dispatch.output_sender().try_send(tunnel()).unwrap();
        dispatch.complete(());
        assert!(matches!(
            block_on(dispatch.next(false)),
            Signal::Complete(())
        ));
        assert!(!dispatch.output_drained());
        assert!(matches!(block_on(dispatch.next(false)), Signal::Output(_)));
        assert!(dispatch.output_drained());
    }

    #[test]
    fn output_handoff_has_an_atomic_mark_boundary_and_lossless_overflow_is_independent_of_ignored_errors()
     {
        let dispatch = Dispatch::<()>::new();
        let send = dispatch.output_sender();
        send.try_send(tunnel()).unwrap();
        let first = dispatch.mark_outputs();
        assert_eq!(first, [tunnel()]);
        send.try_send(tunnel()).unwrap();
        assert_eq!(dispatch.mark_outputs(), [tunnel()]);
        for _ in 0..crate::DRIVER_OUTPUT_SLOTS {
            send.try_send(tunnel()).unwrap();
        }
        assert!(send.try_send(tunnel()).is_err());
        assert!(matches!(
            block_on(dispatch.next(false)),
            Signal::Loss(Loss {
                exit: AdapterExit::Io,
                ..
            })
        ));
        assert_eq!(dispatch.mark_outputs().len(), crate::DRIVER_OUTPUT_SLOTS);
    }

    #[test]
    fn log_flood_keeps_four_output_slots_and_loss_keeps_the_first_round_and_highest_exit() {
        let dispatch = Dispatch::<()>::new();
        let send = dispatch.output_sender();
        for _ in 0..100 {
            send.try_send(log()).unwrap();
        }
        assert_eq!(dispatch.dropped_logs(), 88);
        for _ in 0..crate::RECEIVE_RESERVE {
            send.try_send(tunnel()).unwrap();
        }
        assert_eq!(dispatch.mark_outputs().len(), 16);
        let first = Instant::now();
        dispatch.begin_round(first);
        dispatch.lose(AdapterExit::Io, "write failed", first);
        dispatch.lose(
            AdapterExit::SafetyIncomplete,
            "item refused",
            first + std::time::Duration::from_millis(1),
        );
        assert!(!dispatch.output_drained());
        let Signal::Loss(loss) = block_on(dispatch.next(false)) else {
            panic!("loss expected");
        };
        assert_eq!(loss.at, first);
        assert_eq!(loss.round, first);
        assert_eq!(loss.exit, AdapterExit::SafetyIncomplete);
        assert_eq!(loss.details, ["write failed", "item refused"]);
        assert_eq!(
            merge_exit(loss.exit, AdapterExit::Deadline),
            AdapterExit::Deadline
        );
        assert_eq!(
            merge_exit(AdapterExit::NoSafePlan, AdapterExit::Io),
            AdapterExit::NoSafePlan
        );
    }
}

#[derive(Clone)]
pub(crate) struct Loss {
    pub(crate) at: Instant,
    pub(crate) round: Instant,
    pub(crate) exit: AdapterExit,
    pub(crate) details: Vec<String>,
    pub(crate) omitted: u64,
}

pub(crate) enum Signal<C> {
    Loss(Loss),
    Incoming(Incoming),
    Output(DriverOutput),
    Complete(C),
}

struct State<C> {
    incoming: Vec<Incoming>,
    output: VecDeque<(u64, DriverOutput)>,
    completed: VecDeque<C>,
    loss: Option<Loss>,
    loss_changed: bool,
    round: Option<Instant>,
    order: u64,
    stopped: bool,
    dropped_logs: u64,
}

pub(crate) struct Dispatch<C> {
    state: Mutex<State<C>>,
    wake: AtomicWaker,
}

pub(crate) fn merge_exit(left: AdapterExit, right: AdapterExit) -> AdapterExit {
    let rank = |exit| match exit {
        AdapterExit::Done => 0,
        AdapterExit::Protocol => 1,
        AdapterExit::Io => 2,
        AdapterExit::NoSafePlan => 3,
        AdapterExit::SafetyIncomplete => 4,
        AdapterExit::Deadline => 5,
    };
    if rank(left) >= rank(right) {
        left
    } else {
        right
    }
}

impl<C> State<C> {
    fn lose(&mut self, exit: AdapterExit, detail: String, at: Instant) {
        let round = *self.round.get_or_insert(at);
        let loss = self.loss.get_or_insert_with(|| Loss {
            at,
            round,
            exit,
            details: Vec::new(),
            omitted: 0,
        });
        loss.exit = merge_exit(loss.exit, exit);
        if !loss.details.contains(&detail) {
            if loss.details.len() < hbs_rpc::EVENT_CAPACITY {
                loss.details.push(detail);
            } else {
                loss.omitted = loss.omitted.saturating_add(1);
            }
        }
        self.loss_changed = true;
    }

    fn next_order(&mut self, now: Instant) -> Option<u64> {
        match self.order.checked_add(1) {
            Some(next) => {
                self.order = next;
                Some(next)
            }
            None => {
                self.lose(
                    AdapterExit::Protocol,
                    "dispatch order space exhausted".into(),
                    now,
                );
                None
            }
        }
    }

    fn count_log_loss(&mut self) {
        // A saturated diagnostic count is explicitly a lower bound when reported.
        self.dropped_logs = self.dropped_logs.saturating_add(1);
    }
}

impl<C: Send + 'static> Dispatch<C> {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State {
                incoming: Vec::new(),
                output: VecDeque::new(),
                completed: VecDeque::new(),
                loss: None,
                loss_changed: false,
                round: None,
                order: 0,
                stopped: false,
                dropped_logs: 0,
            }),
            wake: AtomicWaker::new(),
        })
    }

    fn lock(&self) -> MutexGuard<'_, State<C>> {
        match self.state.lock() {
            Ok(state) => state,
            Err(poison) => {
                let mut state = poison.into_inner();
                state.lose(
                    AdapterExit::Io,
                    "adapter dispatch lock was poisoned".into(),
                    Instant::now(),
                );
                self.state.clear_poison();
                state
            }
        }
    }

    pub(crate) fn lose(&self, exit: AdapterExit, detail: impl Into<String>, at: Instant) {
        self.lock().lose(exit, detail.into(), at);
        self.wake.wake();
    }

    pub(crate) fn push(&self, message: Message, received: Instant) {
        let mut state = self.lock();
        if state.stopped {
            return;
        }
        let intake = (crate::policy().classify)(&message);
        let method = match &message.kind {
            MessageKind::Request { method, .. } | MessageKind::Notification { method } => {
                Method::parse(method)
            }
            _ => None,
        };
        if state.loss.is_some()
            && !matches!(
                (&message.kind, method),
                (
                    MessageKind::Notification { .. },
                    Some(Method::TunnelRead | Method::DeviceCancel)
                )
            )
        {
            return;
        }
        let priority = match (method, intake) {
            (Some(Method::DeviceSafe), Intake::Urgent) => DispatchPriority::Safe,
            (Some(Method::DeviceSafe), _) => DispatchPriority::Normal,
            (Some(method), _) => crate::priority(method),
            (None, Intake::Lossy) => DispatchPriority::Log,
            _ => DispatchPriority::Normal,
        };
        let ordinary = state
            .incoming
            .iter()
            .filter(|item| item.priority != DispatchPriority::Safe)
            .count();
        if intake == Intake::Lossy && ordinary >= hbs_rpc::EVENT_CAPACITY - crate::RECEIVE_RESERVE {
            state.count_log_loss();
            return;
        }
        let full = if priority == DispatchPriority::Safe {
            state
                .incoming
                .iter()
                .any(|item| item.priority == DispatchPriority::Safe)
        } else {
            ordinary >= hbs_rpc::EVENT_CAPACITY
        };
        if full {
            state.lose(
                AdapterExit::Protocol,
                "adapter receive queue exceeded its lossless capacity".into(),
                received,
            );
        } else if let Some(order) = state.next_order(received) {
            let round = if let MessageKind::Request { method: text, .. } = &message.kind {
                if method == Some(Method::DeviceSafe) {
                    Some(*state.round.get_or_insert(received))
                } else {
                    if text.starts_with("device.") {
                        state.round = None;
                    }
                    None
                }
            } else {
                None
            };
            state.incoming.push(Incoming {
                message,
                received,
                round,
                priority,
                order,
            });
            state
                .incoming
                .sort_by_key(|item| (item.priority, item.order));
        }
        drop(state);
        self.wake.wake();
    }

    pub(crate) fn output_sender(self: &Arc<Self>) -> OutputSender {
        let shared = self.clone();
        OutputSender::new(move |output| shared.output(output))
    }

    fn output(&self, output: DriverOutput) -> Result<(), DeviceError> {
        let mut state = self.lock();
        let now = Instant::now();
        let fail = |detail: &str| DeviceError {
            kind: ErrorKind::Io,
            detail: Some(detail.into()),
            received: None,
        };
        if state.stopped {
            return Err(fail("adapter output is closed"));
        }
        if matches!(output, DriverOutput::Log(_))
            && state.output.len() >= crate::DRIVER_OUTPUT_SLOTS - crate::RECEIVE_RESERVE
        {
            state.count_log_loss();
            return Ok(());
        }
        if state.output.len() >= crate::DRIVER_OUTPUT_SLOTS {
            state.lose(
                AdapterExit::Io,
                "lossless driver output queue overflow".into(),
                now,
            );
            drop(state);
            self.wake.wake();
            return Err(fail("lossless driver output queue overflow"));
        }
        let Some(order) = state.next_order(now) else {
            drop(state);
            self.wake.wake();
            return Err(fail("dispatch order space exhausted"));
        };
        state.output.push_back((order, output));
        drop(state);
        self.wake.wake();
        Ok(())
    }

    pub(crate) fn complete(&self, completion: C) {
        let mut state = self.lock();
        if state.stopped {
            return;
        }
        // All safety items plus the bounded normal/control completions can be retained.
        let capacity = 2 * crate::MAX_DEVICES * crate::MAX_SAFE_ITEMS_PER_DEVICE
            + 2 * hbs_rpc::EVENT_CAPACITY
            + 8;
        if state.completed.len() >= capacity {
            state.lose(
                AdapterExit::Io,
                "adapter completion queue overflow".into(),
                Instant::now(),
            );
        } else {
            state.completed.push_back(completion);
        }
        drop(state);
        self.wake.wake();
    }

    pub(crate) fn notice(&self, notice: C) {
        let mut state = self.lock();
        if state.stopped {
            return;
        }
        if state.completed.len() >= hbs_rpc::EVENT_CAPACITY - crate::RECEIVE_RESERVE {
            state.count_log_loss();
        } else {
            state.completed.push_back(notice);
        }
        drop(state);
        self.wake.wake();
    }

    /// Atomically fixes the mark boundary: sends that already succeeded are in this batch;
    /// later sends are left for the next dispatch and cannot extend this barrier forever.
    pub(crate) fn mark_outputs(&self) -> Vec<DriverOutput> {
        self.lock().output.drain(..).map(|(_, item)| item).collect()
    }

    /// IO completion can precede delivery of the output it queued. A drained stdout
    /// alone therefore cannot authorize process exit.
    pub(crate) fn output_drained(&self) -> bool {
        let state = self.lock();
        state.output.is_empty() && !state.loss_changed
    }

    pub(crate) fn stop(&self) {
        self.lock().stopped = true;
        self.wake.wake();
    }
    pub(crate) fn dropped_logs(&self) -> u64 {
        self.lock().dropped_logs
    }
    pub(crate) fn begin_round(&self, now: Instant) -> Instant {
        *self.lock().round.get_or_insert(now)
    }

    pub(crate) async fn next(&self, ordinary_allowed: bool) -> Signal<C> {
        poll_fn(|cx| {
            self.wake.register(cx.waker());
            let mut state = self.lock();
            if state.loss_changed {
                state.loss_changed = false;
                if let Some(loss) = &state.loss { return Poll::Ready(Signal::Loss(loss.clone())); }
            }
            if let Some(completion) = state.completed.pop_front() { return Poll::Ready(Signal::Complete(completion)); }
            let incoming = state.incoming.iter().position(|item| ordinary_allowed || item.priority < DispatchPriority::Normal
                || matches!(&item.message.kind, MessageKind::Notification { method } if Method::parse(method) == Some(Method::TunnelRead)));
            let output_index = state.output.iter().position(|(_, item)| !matches!(item, DriverOutput::Log(_)));
            if let Some(index) = incoming {
                let item = &state.incoming[index];
                let prior_output = item.priority >= DispatchPriority::Normal && output_index.is_some_and(|index| state.output[index].0 < item.order);
                if !prior_output { return Poll::Ready(Signal::Incoming(state.incoming.remove(index))); }
            }
            if let Some(index) = output_index && let Some((_, output)) = state.output.remove(index) { return Poll::Ready(Signal::Output(output)); }
            if let Some(index) = incoming { return Poll::Ready(Signal::Incoming(state.incoming.remove(index))); }
            if let Some((_, output)) = state.output.pop_front() { return Poll::Ready(Signal::Output(output)); }
            Poll::Pending
        }).await
    }
}

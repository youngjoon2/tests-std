//! Served side of contract 20: an adapter or simulator answers its parent's
//! requests on its own stdin and stdout. The rules are in
//! `docs/interfaces/hbs_rpc.md`, section "장비용 추가 (계약 20)"; sending
//! notifications (contract 29a) is in its section "묶음 B의 추가 (계약 29a)".
use crate::{
    DevicePolicy, EndReason, Error, ErrorKind, Events, Id, Lane, Outcome, RawValue, Receipt,
    TerminationSignal, platform, queue,
    rpc::{Core, Writer, method_message, response_message, worker},
};
use std::sync::{
    Arc, Weak,
    atomic::{AtomicBool, Ordering},
};

/// Set once a call takes this process's stdio for a server: the process has
/// one stdin and one stdout. Cleared only by a call that failed before its
/// stdin reader started, so that a later call may try again.
static SERVING: AtomicBool = AtomicBool::new(false);

/// This process's stdio as the served end of one connection. Not `Clone`.
/// Two host threads: the stdin reader, which sees EOF independently of the
/// caller's work, and the stdout writer.
pub struct Server {
    core: Arc<Core>,
    writer: Arc<Writer>,
}

/// Serve this process's stdin and stdout. Succeeds once per process. A policy
/// whose `reserve` is not taken is refused first (`DevicePolicy::admit`),
/// before the once-only mark is looked at or set, so that refusal comes also
/// in a process that already serves and leaves a later call free to serve.
/// Then a call with a taken policy after the first success is
/// `AlreadyServing`.
pub fn serve_stdio(policy: DevicePolicy) -> Result<(Server, Events), Error> {
    policy.admit("serve_stdio")?;
    if SERVING
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Err(Error::new(
            ErrorKind::AlreadyServing,
            "serve_stdio",
            "this process already serves its stdin and stdout",
        ));
    }
    start(policy).map_err(|Refused { error, consumed }| {
        // Only a call that took nothing leaves stdio to a later call. Once
        // the reader runs, stdin is consumed even though this call failed.
        if !consumed {
            SERVING.store(false, Ordering::SeqCst);
        }
        error
    })
}

/// A failed start, and whether it already took this process's stdin.
struct Refused {
    error: Error,
    consumed: bool,
}

fn start(policy: DevicePolicy) -> Result<(Server, Events), Refused> {
    let refused = |error| Refused {
        error,
        consumed: false,
    };
    platform::check_served_stdio().map_err(refused)?;
    let (events, receive) = queue::channel(policy.reserve);
    let writer = Arc::new(Writer::new("stdout"));
    // No writer in the core: the end of the input (EOF, a read fault, a full
    // receive queue) leaves the output open for the answers still to come.
    let core = Arc::new(Core::new(events, Weak::new(), Some(policy)));
    {
        let core = core.clone();
        worker("rpc-serve-stdin", move || {
            // Ends the event stream after the last read, also when the
            // reader unwinds (a panicking classify function, for example).
            struct Finish(Arc<Core>);
            impl Drop for Finish {
                fn drop(&mut self) {
                    self.0.end(EndReason::Fault(Error::new(
                        ErrorKind::Worker,
                        "serve stdin",
                        "the stdin reader stopped before the input ended",
                    )));
                    self.0.finish();
                }
            }
            let finish = Finish(core.clone());
            core.read(std::io::stdin().lock(), "stdin", EndReason::InputClosed);
            drop(finish);
        })
        .map_err(refused)?;
    }
    {
        let core = core.clone();
        let writer = writer.clone();
        worker("rpc-serve-stdout", move || {
            writer.run(platform::ServedOutput, &core)
        })
        .map_err(|error| Refused {
            error,
            consumed: true,
        })?;
    }
    Ok((Server { core, writer }, Events(receive)))
}

impl Server {
    /// Ask the parent while serving one of its requests. Inbound request ids and
    /// outbound pending ids are independent, even when they have the same spelling.
    pub fn request(
        &self,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<crate::PendingResponse, Error> {
        self.core
            .request(&self.writer, Lane::Normal, method, params)
    }

    /// Answer the parent's request `id`, in call order. Works after
    /// `EndReason::InputClosed` until the output is closed.
    pub fn respond(&self, id: &Id, outcome: Outcome<'_>) -> Result<Receipt, Error> {
        self.writer
            .push(response_message(id, outcome)?, Lane::Normal)
    }
    /// Send one notification to the parent (contract 29a), through the same
    /// send queue as `respond` (the normal lane) and in call order with it.
    /// Like `respond` it works after `EndReason::InputClosed`; it is refused
    /// with `Closed` once the output is closed (`close_output`, a failed
    /// write) and with `QueueFull` when the send queue is full.
    pub fn notify(&self, method: &str, params: Option<&RawValue>) -> Result<Receipt, Error> {
        self.writer
            .push(method_message(None, method, params)?, Lane::Normal)
    }
    /// Write the responses already accepted, then close the output. Later
    /// `respond` calls are refused with `Closed`.
    pub fn close_output(&self) {
        self.writer.close(false);
    }
    /// The first end reason, as `Connection::end_reason`.
    pub fn end_reason(&self) -> Option<EndReason> {
        self.core.end_reason()
    }
    /// The first end reason as an independent signal, as
    /// `Connection::termination`. EOF of stdin is published by the reader.
    pub fn termination(&self) -> TerminationSignal {
        self.core.termination()
    }
}
impl Drop for Server {
    /// Nobody can answer any more: as `close_output`, the accepted answers
    /// are written and the output is closed. The input keeps being read to
    /// its end for the events still held by the caller.
    fn drop(&mut self) {
        self.writer.close(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // The writer's test outputs are those of `rpc`'s tests: the crate keeps one of each.
    use crate::rpc::tests::{Broken, Recorded};
    use crate::{Intake, Message, queue::lock};
    use futures::executor::block_on;

    fn classify(_: &Message) -> Intake {
        Intake::Normal
    }

    /// The core and the writer `start` gives a server, without this
    /// process's stdio: nothing is read, and nothing is written until the
    /// test runs the writer. The receiver keeps the event stream open.
    fn served() -> (Server, queue::Receiver) {
        let (events, receive) = queue::channel(0);
        let writer = Arc::new(Writer::new("stdout"));
        let core = Arc::new(Core::new(
            events,
            Weak::new(),
            Some(DevicePolicy {
                classify,
                reserve: 0,
            }),
        ));
        (Server { core, writer }, receive)
    }

    fn raw(text: &str) -> Box<RawValue> {
        match RawValue::from_string(text.into()) {
            Ok(value) => value,
            Err(error) => panic!("test JSON {text}: {error}"),
        }
    }

    #[test]
    fn notifications_and_answers_are_written_in_call_order_and_refused_after_close_output() {
        // Contract 29a: `notify` goes through the same send queue as
        // `respond`, in call order with it. The end of the input leaves the
        // output open for both; after `close_output` both are `Closed` and
        // nothing more is written.
        let (server, _receive) = served();
        server.core.end(EndReason::InputClosed);
        let first = Id::String("a".into());
        let second = Id::Number("7".into());
        let receipts = [
            server.notify("note", Some(&raw("[0]"))),
            server.respond(&first, Outcome::Result(&raw("1"))),
            server.notify("note", Some(&raw("[1]"))),
            server.respond(&second, Outcome::Error(&raw(r#"{"code":1,"message":"m"}"#))),
            server.notify("note", None),
        ];
        server.close_output();
        let closed = server.notify("late", None).err().unwrap();
        assert_eq!(
            (
                closed.kind,
                closed.operation.as_str(),
                closed.detail.as_str()
            ),
            (ErrorKind::Closed, "queue write", "stdout closed")
        );
        let closed = server
            .respond(&first, Outcome::Result(&raw("2")))
            .err()
            .unwrap();
        assert_eq!(closed.kind, ErrorKind::Closed);
        let out = Recorded::default();
        server.writer.run(out.clone(), &server.core);
        assert_eq!(
            String::from_utf8_lossy(&lock(&out.0)),
            concat!(
                "{\"jsonrpc\":\"2.0\",\"method\":\"note\",\"params\":[0]}\n",
                "{\"id\":\"a\",\"jsonrpc\":\"2.0\",\"result\":1}\n",
                "{\"jsonrpc\":\"2.0\",\"method\":\"note\",\"params\":[1]}\n",
                "{\"error\":{\"code\":1,\"message\":\"m\"},\"id\":7,\"jsonrpc\":\"2.0\"}\n",
                "{\"jsonrpc\":\"2.0\",\"method\":\"note\"}\n",
            )
        );
        for receipt in receipts {
            block_on(receipt.unwrap()).unwrap();
        }
    }

    #[test]
    fn an_invalid_reserve_is_refused_before_this_process_s_stdio_is_taken() {
        // Contract 31: a reserve not below EVENT_CAPACITY is refused for good;
        // neither invalid value takes stdio, so a later call may still serve. No
        // other test of this crate's library calls `serve_stdio`.
        for (reserve, kind) in [
            (crate::EVENT_CAPACITY, ErrorKind::InvalidReserve),
            (usize::MAX, ErrorKind::InvalidReserve),
        ] {
            let refused = serve_stdio(DevicePolicy { classify, reserve })
                .err()
                .unwrap();
            assert_eq!(
                (refused.kind, refused.operation.as_str()),
                (kind, "serve_stdio")
            );
            assert!(!SERVING.load(Ordering::SeqCst));
        }
        // In a process that already serves, the reserve's refusal still comes
        // first, and only a policy that is taken is `AlreadyServing`
        // (hbs_rpc.md, "받는 쪽 연결"). The mark is set by hand, so nothing
        // takes this test process's stdio; it is cleared after.
        SERVING.store(true, Ordering::SeqCst);
        for (reserve, kind) in [
            (1, ErrorKind::AlreadyServing),
            (crate::EVENT_CAPACITY - 1, ErrorKind::AlreadyServing),
            (crate::EVENT_CAPACITY, ErrorKind::InvalidReserve),
            (0, ErrorKind::AlreadyServing),
        ] {
            let refused = serve_stdio(DevicePolicy { classify, reserve })
                .err()
                .unwrap();
            assert_eq!(
                (refused.kind, refused.operation.as_str()),
                (kind, "serve_stdio")
            );
        }
        SERVING.store(false, Ordering::SeqCst);
    }

    #[test]
    fn a_notification_is_refused_before_queueing_in_a_full_queue_and_after_a_failed_write() {
        // The send queue's sixteen slots are those of `respond`; a write
        // failure closes the output, and a later `notify` is `Closed`.
        let (server, _receive) = served();
        for index in 0..crate::EVENT_CAPACITY {
            server
                .notify("note", Some(&raw(&format!("[{index}]"))))
                .unwrap();
        }
        let full = server.notify("note", None).err().unwrap();
        assert_eq!(
            (full.kind, full.detail.as_str()),
            (ErrorKind::QueueFull, "outbound queue is full")
        );
        let full = server
            .respond(&Id::String("b".into()), Outcome::Result(&raw("1")))
            .err()
            .unwrap();
        assert_eq!(full.kind, ErrorKind::QueueFull);
        server.writer.run(Broken { writes: false }, &server.core);
        let Some(EndReason::Fault(failed)) = server.end_reason() else {
            panic!("expected the write failure as the end reason")
        };
        assert_eq!(
            (failed.kind, failed.operation.as_str()),
            (ErrorKind::Write, "stdout")
        );
        let closed = server.notify("note", None).err().unwrap();
        assert_eq!(
            (closed.kind, closed.detail.as_str()),
            (ErrorKind::Closed, "stdout closed")
        );
    }
}

//! Steps 10 to 13 of `hbs run` (`hbs_cli.md` 6.1, 6.4 to 6.6): launch the simulator, greet it,
//! open the roles, drive the engine against it, and end the session.
//!
//! The engine is a state machine (OD-1): each list of effects it gives ends with one exchange
//! for the host, whose answer is the next input. The host's time `now` starts at 0 and moves
//! only when the simulator delivered a time (`TimeReached`); calls take no time (the virtual time
//! rule, `hbs_wire.md` 6). The record lines the engine gives are appended as they come; the host
//! adds its own faults (`launch_failed`, `handshake_failed`, `open_failed`, `sim_not_exited`)
//! and the tail.

use std::io::Write;
use std::sync::Arc;

use hbs_bench::DutProfile;
use hbs_catalog::{Reading, Registry};
use hbs_engine::{
    CallKind, Effect, Engine, Input, OpenedRole, Outstanding, RunConfig, RunEnd, RunTarget,
    UnknownCause,
};
use hbs_plan::{PlanRole, RunnablePlan};
use hbs_record::{EventBody, FaultEvent, FaultKind};
use hbs_rpc::{Message, Reaped};
use hbs_run_store::{RunStore, StoreError};
use hbs_schema::{Detail, Name, Nanos, TimeSpan};

use crate::error::CliError;
use crate::limits::{CALL_DEADLINE_MS, HostLimits};
use crate::link::{Answer, Link};
use crate::reply::{self, Closing};
use crate::text::{self, RECORD_FILE, say};
use crate::why::Why;

/// What a session is run with.
pub(crate) struct Launch<'a> {
    pub target: RunTarget,
    pub sim_host: &'a std::path::Path,
    pub args: Vec<std::ffi::OsString>,
    /// The 64 hex digits of the registry digest (`manifest_sha256`).
    pub manifest: &'a str,
    pub tool_version: &'a str,
}

/// The host of one run: its record, its error stream and its limits.
pub(crate) struct Host<'a, 'b> {
    pub store: RunStore,
    pub err: &'a mut (dyn Write + 'b),
    pub limits: HostLimits,
}

impl Host<'_, '_> {
    /// Appends a line to the record.
    pub(crate) fn append(&mut self, body: &EventBody) -> Result<(), StoreError> {
        self.store.append(body).map(drop)
    }

    /// The tail.
    pub(crate) fn tail(&mut self) -> Result<(), CliError> {
        self.append(&EventBody::Tail)
            .map_err(|error| self.store_failed(error))
    }

    /// A store error once the run folder exists: its message and the line that says the
    /// record is incomplete (`hbs_cli.md` 8.3).
    pub(crate) fn store_failed(&mut self, error: StoreError) -> CliError {
        let folder = self.store.folder().to_path_buf();
        say(self.err, &text::store(&error, &folder.join(RECORD_FILE)));
        say(self.err, &text::incomplete(&folder));
        CliError::Store(error)
    }

    /// A fault of the host itself, before or after the engine ran: no time of the engine.
    fn fault(&mut self, kind: FaultKind, detail: Option<Detail>) -> Result<(), StoreError> {
        self.append(&EventBody::Fault(FaultEvent {
            kind,
            detail,
            at: None,
            clock: None,
        }))
    }

    /// The input after the simulator was lost: the port-lost message, and the detail of the
    /// actual reason (`hbs_record.md` 5.4) for the engine to record.
    fn lost(&mut self, why: &Why, now: Nanos, outstanding: Outstanding) -> Input {
        say(
            self.err,
            &text::port_lost(&why.reason(self.limits.sim_reply)),
        );
        Input::PortLost {
            detail: why.detail(),
            now,
            outstanding,
        }
    }

    /// The input of an exchange: `reply` makes it of the reply; without one the simulator is
    /// lost (`hbs_cli.md` 6.5): the request was refused before it was written, the connection
    /// ended before the reply, or the limit passed.
    fn answered(
        &mut self,
        answer: Answer,
        now: Nanos,
        reply: impl FnOnce(&mut Self, Message) -> Input,
    ) -> Input {
        match answer {
            Answer::Reply(message) => reply(self, message),
            Answer::NotWritten(why) => self.lost(&why, now, Outstanding::NotWritten),
            Answer::Lost(why) => {
                self.lost(&why, now, Outstanding::Written(UnknownCause::ReplyLost))
            }
            Answer::Elapsed => self.lost(
                &Why::Deadline,
                now,
                Outstanding::Written(UnknownCause::Deadline),
            ),
        }
    }

    /// Says how a request to end the session (`device.close`, `shutdown`) went (`hbs_cli.md`
    /// 6.6, 8.5): an error reply or a reply not understood is said, and the session goes on. Its
    /// reply is not recorded. `false` when it got no reply: no further request is sent.
    fn closing(&mut self, answer: Answer) -> bool {
        let Some(message) = self.replied(answer) else {
            return false;
        };
        match reply::closed(&message) {
            Closing::Done => {}
            Closing::Answered { kind, detail } => {
                say(self.err, &text::closing_error(kind, detail.as_deref()));
            }
            Closing::NotUnderstood(raw) => {
                say(self.err, &text::closing_not_understood(&raw));
            }
        }
        true
    }

    /// The reply of a request that ends the session, whose answer is not recorded; without
    /// one, why is said and there is none: the limit passed, or the request was refused before
    /// it was written or the connection ended before the reply. The record already holds its
    /// end, so the second case is the line of ending, not a fault line (`hbs_cli.md` 6.6, the
    /// lead's decision on F4 of the review of S1-15).
    fn replied(&mut self, answer: Answer) -> Option<Message> {
        match answer {
            Answer::Reply(message) => Some(message),
            Answer::Elapsed => {
                say(self.err, &text::closing_no_answer(self.limits.sim_reply));
                None
            }
            Answer::NotWritten(why) | Answer::Lost(why) => {
                say(
                    self.err,
                    &text::closing_lost(&why.reason(self.limits.sim_reply)),
                );
                None
            }
        }
    }

    /// `device.close` for every opened role in the order they were opened, then `shutdown`,
    /// as long as each got a reply. Nothing when a request already went unanswered within the
    /// limit ([`Link::stalled`]).
    fn close_all(&mut self, link: &mut Link) {
        if link.stalled() {
            return;
        }
        let roles: Vec<Name> = link.opened().iter().map(|(role, _)| role.clone()).collect();
        for role in &roles {
            let answer = link.close(role, self.err);
            if !self.closing(answer) {
                return;
            }
        }
        let answer = link.shutdown(self.err);
        self.closing(answer);
    }

    /// Closes the simulator's stdin and waits for it to exit (`hbs_cli.md` 6.6, 4): a simulator
    /// that did not exit within `reap` is `sim_not_exited` and is not killed; a wait that failed
    /// is `sim_not_exited` with the error. `record` is false when the record takes no more
    /// lines.
    fn finish(&mut self, link: Link, record: bool) -> Result<(), StoreError> {
        let reap = self.limits.reap;
        match link.finish(reap, self.err) {
            Reaped::Exited(_) => Ok(()),
            Reaped::StillRunning => {
                say(self.err, &text::sim_not_exited(reap));
                if record {
                    self.fault(FaultKind::SimNotExited, None)
                } else {
                    Ok(())
                }
            }
            Reaped::Failed(error) => {
                let text = error.to_string();
                say(self.err, &text::sim_reap_failed(&text));
                if record {
                    self.fault(
                        FaultKind::SimNotExited,
                        Some(Detail {
                            kind: "reap".to_owned(),
                            text: Some(text),
                        }),
                    )
                } else {
                    Ok(())
                }
            }
        }
    }

    /// After a store error or an engine error while the simulator runs: make it safe as far as
    /// it goes (`device.safe` for every opened role, then `device.close` for each, `shutdown`,
    /// as long as each got a reply and none went unanswered before), then [`Host::give_up`]
    /// (`hbs_cli.md` 6.1). The replies are neither recorded nor judged: the run has already
    /// failed.
    fn abort(&mut self, mut link: Link, error: CliError) -> CliError {
        let roles: Vec<Name> = link.opened().iter().map(|(role, _)| role.clone()).collect();
        let mut going = !link.stalled();
        for role in &roles {
            if going {
                let (_, answer) = link.safe(role, self.err);
                going = self.replied(answer).is_some();
            }
        }
        if going {
            self.close_all(&mut link);
        }
        self.give_up(link, error)
    }

    /// The end of a run that failed while the simulator runs, with no request sent: stdin
    /// closed and the bounded wait, writing nothing more to the record; then the error's message
    /// and the line that says the record is incomplete (`hbs_cli.md` 6.1).
    fn give_up(&mut self, link: Link, error: CliError) -> CliError {
        // Nothing more is recorded, so the end of the wait has nothing to add to the record.
        let _nothing = self.finish(link, false);
        let folder = self.store.folder().to_path_buf();
        match &error {
            CliError::Store(error) => say(self.err, &text::store(error, &folder.join(RECORD_FILE))),
            CliError::Engine(error) => say(self.err, &text::engine(error)),
            other => unreachable!("only store and engine errors stop a running session: {other:?}"),
        }
        say(self.err, &text::incomplete(&folder));
        error
    }
}

/// Steps 10 to 13 and the tail. `Err` only when the record could not be written or the engine
/// refused the host: every message has been written then.
pub(crate) fn run(
    host: &mut Host<'_, '_>,
    launch: Launch<'_>,
    plan: RunnablePlan,
    registry: Arc<Registry>,
    profile: Arc<DutProfile>,
) -> Result<(), CliError> {
    let limits = host.limits;
    // 10: launch.
    let mut link = match Link::launch(
        launch.sim_host,
        launch.args,
        host.store.folder(),
        limits.sim_reply,
    ) {
        Ok(link) => link,
        Err(why) => {
            say(
                host.err,
                &text::launch_failed(launch.sim_host, &why.reason(limits.sim_reply)),
            );
            host.fault(FaultKind::LaunchFailed, Some(why.detail()))
                .map_err(|error| host.store_failed(error))?;
            return host.tail();
        }
    };

    // 11: greet, then open the roles in the plan's order. A greeting that does not come within
    // the limit means the simulator did not start serving: `launch_failed` (`hbs_cli.md` 5).
    let reason = |why: &Why| why.reason(limits.sim_reply);
    let failed = match link.initialize(launch.manifest, launch.tool_version, host.err) {
        Answer::Reply(message) => reply::initialized(&message, launch.manifest)
            .err()
            .map(|why| {
                (
                    FaultKind::HandshakeFailed,
                    text::handshake_failed(&reason(&why)),
                    why,
                )
            }),
        Answer::Elapsed => Some((
            FaultKind::LaunchFailed,
            text::launch_failed(launch.sim_host, &reason(&Why::Deadline)),
            Why::Deadline,
        )),
        Answer::NotWritten(why) | Answer::Lost(why) => Some((
            FaultKind::HandshakeFailed,
            text::handshake_failed(&reason(&why)),
            why,
        )),
    };
    if let Some((kind, message, why)) = failed {
        say(host.err, &message);
        return end_early(host, link, kind, why, false);
    }
    let roles: Vec<PlanRole> = plan.plan().roles().to_vec();
    for role in &roles {
        let answer = link.open(&role.role, host.err);
        let opened = match answer {
            Answer::Reply(message) => reply::opened(&message, &role.type_id),
            Answer::Elapsed => Err(Why::Deadline),
            Answer::NotWritten(why) | Answer::Lost(why) => Err(why),
        };
        match opened {
            Ok(opened) => link.keep(role.role.clone(), opened),
            Err(why) => {
                say(
                    host.err,
                    &text::open_failed(role.role.as_str(), &why.reason(limits.sim_reply)),
                );
                return end_early(host, link, FaultKind::OpenFailed, why, true);
            }
        }
    }

    // 12: the engine, driven to its end.
    let config = RunConfig {
        target: launch.target,
        call_deadline_ms: CALL_DEADLINE_MS,
    };
    let mut engine = match Engine::new(plan, registry.clone(), profile, config) {
        Ok(engine) => engine,
        Err(error) => {
            return Err(host.abort(link, CliError::Engine(error)));
        }
    };
    let end = match drive(host, &mut link, &mut engine, &roles, &registry) {
        Ok(end) => end,
        Err(error) => return Err(host.abort(link, error)),
    };

    // 13: end the session, then the tail.
    if end == RunEnd::Completed {
        host.close_all(&mut link);
    }
    host.finish(link, true)
        .map_err(|error| host.store_failed(error))?;
    host.tail()
}

/// A session that ends before the engine ran (`hbs_cli.md` 6.6, 3): the fault, the roles
/// opened so far closed and `shutdown` when `close` (after `open_failed`, unless the open went
/// unanswered within the limit), the bounded wait, the tail. After a failed greeting (`close`
/// false) no request is sent, also when its fault could not be stored.
fn end_early(
    host: &mut Host<'_, '_>,
    mut link: Link,
    kind: FaultKind,
    why: Why,
    close: bool,
) -> Result<(), CliError> {
    if let Err(error) = host.fault(kind, Some(why.detail())) {
        let error = CliError::Store(error);
        return Err(if close {
            host.abort(link, error)
        } else {
            host.give_up(link, error)
        });
    }
    if close {
        host.close_all(&mut link);
    }
    host.finish(link, true)
        .map_err(|error| host.store_failed(error))?;
    host.tail()
}

/// The declaration of reading `member` of the type of `role`.
fn reading<'r>(
    roles: &[PlanRole],
    registry: &'r Registry,
    role: &Name,
    member: &Name,
) -> Option<&'r Reading> {
    let type_id = &roles.iter().find(|planned| planned.role == *role)?.type_id;
    registry
        .types()
        .iter()
        .find(|kind| kind.id == *type_id)?
        .readings
        .iter()
        .find(|reading| reading.name == *member)
}

/// Feeds the engine until it finishes (`hbs_cli.md` 6.5): every effect in order, one exchange
/// outstanding at a time.
fn drive(
    host: &mut Host<'_, '_>,
    link: &mut Link,
    engine: &mut Engine,
    roles: &[PlanRole],
    registry: &Registry,
) -> Result<RunEnd, CliError> {
    let mut now = Nanos(0);
    let opened = link
        .opened()
        .iter()
        .map(|(role, device)| OpenedRole {
            role: role.clone(),
            channels: vec![device.channel.clone()],
        })
        .collect();
    let mut input = Input::Started { now, opened };
    loop {
        let mut next = None;
        for effect in engine.handle(input).map_err(CliError::Engine)? {
            // Calls take no time on the virtual clock: the interval of an answer is [now, now].
            let at = TimeSpan {
                start: now,
                end: now,
            };
            next = Some(match effect {
                Effect::Record(body) => {
                    host.append(&body).map_err(CliError::Store)?;
                    continue;
                }
                Effect::Finished(end) => return Ok(end),
                Effect::Call { call, deadline_ms } => {
                    let (parts, answer) = link.invoke(call, deadline_ms, host.err);
                    host.answered(answer, now, |_, message| {
                        let declared = match parts.kind {
                            CallKind::Reading => {
                                reading(roles, registry, &parts.role, &parts.member)
                            }
                            CallKind::Verb => None,
                        };
                        Input::Reply {
                            serial: parts.serial,
                            reply: reply::invoked(&message, parts.kind, declared, registry.units()),
                            at,
                        }
                    })
                }
                Effect::StoreSafePlan {
                    role,
                    revision,
                    entries,
                } => {
                    let answer = link.safe_plan(&role, revision, &entries, host.err);
                    host.answered(answer, now, |_, message| Input::SafePlanResult {
                        outcome: reply::stored(&message, revision),
                        role,
                        revision,
                    })
                }
                Effect::Safe { role } => {
                    let (device, answer) = link.safe(&role, host.err);
                    host.answered(answer, now, |_, message| {
                        let (outcome, channels) =
                            reply::safe_done(&message, &device.endpoint, &device.channel);
                        Input::SafeResult {
                            role,
                            outcome,
                            channels,
                            at,
                        }
                    })
                }
                Effect::WaitUntil { at: to } => {
                    let answer = link.advance(to.0, host.err);
                    let input = host.answered(answer, now, |host, message| {
                        match reply::advanced(&message, to.0) {
                            Ok(()) => Input::TimeReached { now: to },
                            // The simulator's clock cannot be trusted: it is lost, and no
                            // request of its is outstanding (`hbs_cli.md` 11.2).
                            Err(why) => host.lost(&why, now, Outstanding::None),
                        }
                    });
                    if matches!(input, Input::TimeReached { .. }) {
                        now = to;
                    }
                    input
                }
                other => unreachable!("an effect this host does not know: {other:?}"),
            });
        }
        input = match next {
            Some(input) => input,
            None => unreachable!(
                "every list of effects ends with an exchange or the end (hbs_engine.md 4.1)"
            ),
        };
    }
}

#[cfg(test)]
mod tests {
    //! The end of a session whose simulator does not exit within `reap` (`hbs_cli.md` 6.6, 4):
    //! the fault `sim_not_exited` without a detail and its line of 8.5, and nothing recorded
    //! when the record takes no more lines. The peer is this executable's own (`crate::peer`):
    //! the replay peer always exits at the end of its input. The slips these catch: the fault
    //! not recorded, recorded with a detail or a time, recorded when the record is closed, and
    //! its line missing or in other words.

    use std::time::Duration;

    use hbs_record::{EventBody, FaultEvent, FaultKind};
    use hbs_run_store::{create_run, read_run};
    use hbs_schema::Source;

    use super::Host;
    use crate::limits::HostLimits;
    use crate::peer::{LINGER, launch, supervised};

    #[test]
    fn a_simulator_that_does_not_exit_is_sim_not_exited_and_is_left_running() {
        if supervised(
            "session::tests::a_simulator_that_does_not_exit_is_sim_not_exited_and_is_left_running",
        ) {
            return;
        }
        let case = std::env::current_dir().unwrap();
        let reap = Duration::from_millis(200);
        let limits = HostLimits {
            sim_reply: Duration::from_secs(30),
            reap,
        };
        for (run, record) in [("00000001", true), ("00000002", false)] {
            let store = create_run(&case, "20261120T010203Z", run, Source::Simulated).unwrap();
            let folder = store.folder().to_path_buf();
            let mut err = Vec::new();
            let mut host = Host {
                store,
                err: &mut err,
                limits,
            };
            let link = launch(LINGER, limits.sim_reply);
            assert_eq!(host.finish(link, record), Ok(()));
            drop(host);
            // Before it, the lines libtest wrote on the peer's stdout, which the host could not
            // read.
            let said = String::from_utf8(err).unwrap();
            let line = "hbs: 시뮬레이터가 200 ms 안에 끝나지 않았다. 끝내지 않는다";
            assert_eq!(said.lines().last(), Some(line), "{said}");
            assert_eq!(said.matches(line).count(), 1, "{said}");
            let written: Vec<EventBody> = read_run(&folder)
                .unwrap()
                .events
                .into_iter()
                .map(|event| event.body)
                .collect();
            let expected = if record {
                vec![EventBody::Fault(FaultEvent {
                    kind: FaultKind::SimNotExited,
                    detail: None,
                    at: None,
                    clock: None,
                })]
            } else {
                vec![]
            };
            assert_eq!(written, expected, "record {record}");
        }
    }
}

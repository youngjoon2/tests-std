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
    CallKind, Effect, Engine, ExchangeOutcome, Input, OpenedRole, Outstanding, RunConfig, RunEnd,
    RunTarget, UnknownCause, roles_to_open,
};
use hbs_plan::{PlanRole, RunnablePlan};
use hbs_record::{EventBody, FaultEvent, FaultKind};
use hbs_rpc::{Message, Reaped};
use hbs_run_store::{RunStore, StoreError};
use hbs_schema::{Detail, Name, Nanos, TimeSpan};

use crate::error::CliError;
use crate::limits::{CALL_DEADLINE_MS, HostLimits};
use crate::link::{Answer, Link};
use crate::reply::{self, Closing, Opened};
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
    /// (`hbs_cli.md` 6.1). The `device.safe` requests go in the order of the stored safe plan
    /// (20.7): the opened roles `safe_order` names, in its order, then the other opened roles
    /// in the order they were opened; `device.close` goes in open order. Nothing more is
    /// recorded: the run has already failed. How the safing went is said instead (AGENTS 2.2,
    /// 2.6, HB-17): a reply that is not done or does not say the role's channel was commanded
    /// ([`Host::safed`]), and then every opened channel that no reply said was commanded, with
    /// its end state unknown. That holds too for a role whose `device.safe` got no reply or was
    /// not sent.
    fn abort(&mut self, mut link: Link, error: CliError, safe_order: &[Name]) -> CliError {
        let opened = safing_order(link.opened(), safe_order);
        let mut going = !link.stalled();
        for (role, device) in &opened {
            let commanded = if going {
                let (_, answer) = link.safe(role, self.err);
                match self.replied(answer) {
                    Some(message) => self.safed(role, device, &message),
                    None => {
                        going = false;
                        false
                    }
                }
            } else {
                false
            };
            if !commanded {
                say(
                    self.err,
                    &text::safe_unconfirmed(role.as_str(), &device.channel),
                );
            }
        }
        if going {
            self.close_all(&mut link);
        }
        self.give_up(link, error)
    }

    /// The reply to the `device.safe` that [`Host::abort`] sent for `role`, opened as `device`:
    /// true when it is done and says the role's channel was commanded. Otherwise it is said
    /// with the messages of `crate::text` for this safing: an error reply by its kind and
    /// `detail`, a reply not understood, and a done reply that does not say the channel was
    /// commanded, by the text received. It is not recorded.
    fn safed(&mut self, role: &Name, device: &Opened, message: &Message) -> bool {
        let role = role.as_str();
        let (outcome, channels) = reply::safe_done(message, &device.endpoint, &device.channel);
        match outcome {
            ExchangeOutcome::Done => {
                let commanded = channels
                    .iter()
                    .any(|entry| entry.channel == device.channel && entry.commanded == Some(true));
                if !commanded {
                    say(
                        self.err,
                        &text::safe_not_commanded(role, &reply::received(message)),
                    );
                }
                commanded
            }
            ExchangeOutcome::Unknown {
                cause: UnknownCause::NotUnderstood,
                ..
            } => {
                say(
                    self.err,
                    &text::safe_not_understood(role, &reply::received(message)),
                );
                false
            }
            ExchangeOutcome::AdapterRejected { detail }
            | ExchangeOutcome::NotSent { detail }
            | ExchangeOutcome::Unknown { detail, .. } => {
                say(
                    self.err,
                    &text::safe_error(role, &detail.kind, detail.text.as_deref()),
                );
                false
            }
        }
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

/// The opened roles in the order of the stored safe plan (`hbs_cli.md` 20.7, `hbs_engine.md`
/// 16.12): those `safe_order` names, in its order and each once, then the others in the order
/// they were opened. The host does not know the order the run powered the roles in; this is
/// the order the engine stored and the simulator would run.
fn safing_order(opened: &[(Name, Opened)], safe_order: &[Name]) -> Vec<(Name, Opened)> {
    let mut order: Vec<(Name, Opened)> = Vec::new();
    for role in safe_order {
        if let Some(entry) = opened.iter().find(|(opened, _)| opened == role)
            && !order.iter().any(|(known, _)| known == role)
        {
            order.push(entry.clone());
        }
    }
    for entry in opened {
        if !order.iter().any(|(known, _)| *known == entry.0) {
            order.push(entry.clone());
        }
    }
    order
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

    // 11: greet, then open the roles the run opens (20.7). A greeting that does not come within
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
    let safe_order: Vec<Name> = profile.safe_order.clone().unwrap_or_default();
    if let Some((kind, message, why)) = failed {
        say(host.err, &message);
        return end_early(host, link, kind, why, false, &safe_order);
    }
    // The roles the run opens (`hbs_cli.md` 20.7 step 11): `roles_to_open`, in its order. A
    // plan it does not take is the error `Engine::new` gives, and no role is opened.
    let roles: Vec<PlanRole> = plan.plan().roles().to_vec();
    let to_open = match roles_to_open(&plan, &registry, &profile) {
        Ok(names) => names,
        Err(error) => return Err(host.abort(link, CliError::Engine(error), &safe_order)),
    };
    for name in &to_open {
        let Some(role) = roles.iter().find(|role| role.role == *name) else {
            unreachable!("roles_to_open names a role of the plan: {}", name.as_str())
        };
        let Some(kind) = registry.type_by_id(&role.type_id) else {
            unreachable!("roles_to_open fits the role {} to its type", name.as_str())
        };
        let answer = link.open(&role.role, host.err);
        let opened = match answer {
            Answer::Reply(message) => reply::opened(&message, kind, registry.units()),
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
                return end_early(host, link, FaultKind::OpenFailed, why, true, &safe_order);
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
            return Err(host.abort(link, CliError::Engine(error), &safe_order));
        }
    };
    let end = match drive(host, &mut link, &mut engine, &roles, &registry) {
        Ok(end) => end,
        Err(error) => return Err(host.abort(link, error, &safe_order)),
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
    safe_order: &[Name],
) -> Result<(), CliError> {
    if let Err(error) = host.fault(kind, Some(why.detail())) {
        let error = CliError::Store(error);
        return Err(if close {
            host.abort(link, error, safe_order)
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
    // Contract 29d: `ratings` and `groups` are what the endpoint reported, typed from the open
    // reply (`hbs_cli.md` 11.3, `reply::opened`): an empty list is an endpoint that reported
    // none (S2-C decisions 39 item 9).
    let opened = link
        .opened()
        .iter()
        .map(|(role, device)| OpenedRole {
            role: role.clone(),
            channels: vec![device.channel.clone()],
            ratings: device.ratings.clone(),
            groups: device.groups.clone(),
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

#[cfg(test)]
mod aborted {
    //! A run that fails after it launched the simulator (`hbs_cli.md` 6.1, 18 #14, 20.7). The
    //! simulator is the replay peer of `hbs_testkit`, and what the host sent is its journal.
    //!
    //! - An engine error before a role is opened: the session is given a registry without the
    //!   plan's type, so `roles_to_open` refuses the plan as `Engine::new` would (20.7 step 11:
    //!   no role is opened). `run` cannot reach this (its plan and registry come from the same
    //!   load), so the test drives the session itself, with the plan the loader makes of the
    //!   pack and the files of the loader's cases (`crate::loader_cases`). The slips it catches: a role opened
    //!   before the engine's answer, a `device.safe` sent for a role that was not opened, no
    //!   `shutdown`, something recorded, an exit code other than 4, the engine's message unsaid.
    //! - The safing of roles that were opened (S1-F3's path), driven on [`Host::abort`]: the
    //!   `device.safe` requests in the order of the stored safe plan, the opened roles the
    //!   profile's `safe_order` names first and in its order, then `device.close` in open order
    //!   and `shutdown` (20.7, `hbs_engine.md` 16.12). The slips it catches: the safing in open
    //!   order (or in reverse), `safe_order` read for the close, a role safed twice or left out,
    //!   a request after `shutdown`.

    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::Duration;

    use hbs_catalog::{DeviceType, Registry, decode_type};
    use hbs_engine::{EngineError, RunTarget};
    use hbs_record::ExitCode;
    use hbs_rpc::Message;
    use hbs_run_store::{StoreError, create_run, read_run};
    use hbs_schema::{Name, Source, UnitTable};
    use hbs_testkit::peer::{journal_path, script_path};
    use hbs_wire::device::mask_transcript_line;

    use super::{Host, Launch, run};
    use crate::error::CliError;
    use crate::limits::HostLimits;
    use crate::link::{Answer, Link};
    use crate::loader_cases::{Case, DUT, TEST};
    use crate::peer::{replay_peer, supervised};
    use crate::reply;

    const PASS: &str = include_str!("../../../fixtures/s2/transcripts/a_pass.transcript");
    const PAIR: &str = include_str!("../../../fixtures/s2/transcripts/pair.transcript");

    /// The type-set digest the `initialize` reply of `a_pass` names: the host is given it, so
    /// the greeting matches.
    const MANIFEST: &str = "2a591c5e1f077cdeab28fed2447c6bc177568a6b489a0f99f40d2136b0c1cde5";

    /// The type-set digest the `initialize` reply of `pair` names.
    const PAIR_MANIFEST: &str = "701a1e6faff6ae19f43c9b60370e603b9fcfeef375797546f6bcb05dea832a47";

    /// A type that declares only what an open reply is read against: its id and whether it has
    /// channels (`reply::opened`). Written by hand, as the loader's cases write their types.
    fn declared(id: &str, per_channel: bool) -> DeviceType {
        let text = format!(
            "type = \"{id}\"
per_channel = {per_channel}
safe = \"none\"

[verb.spin]
effect = \"energize\"

[twin]
"
        );
        let tree = hbs_files::parse_toml(text.as_bytes()).unwrap();
        decode_type(&tree, &UnitTable::product()).value.unwrap()
    }

    /// The line of `transcript` that starts with `prefix` (`> ` or `< `) and holds `text`:
    /// there is one.
    fn line_with<'t>(transcript: &'t str, prefix: &str, text: &str) -> &'t str {
        let found: Vec<&str> = transcript
            .lines()
            .filter(|line| line.starts_with(prefix) && line.contains(text))
            .collect();
        let [line] = found.as_slice() else {
            panic!("{prefix}{text}: {found:?}");
        };
        line
    }

    /// A script line with the id of its message replaced by `rpc:<to>`: the replay peer answers
    /// by position, and the host numbers its requests in the order it sends them.
    fn renumbered(line: &str, to: u32) -> String {
        let (prefix, text) = line.split_at(2);
        let id = Message::parse(text.as_bytes())
            .unwrap()
            .field("id")
            .unwrap()
            .get()
            .to_owned();
        assert_eq!(text.matches(&id).count(), 1, "{line}");
        format!("{prefix}{}", text.replace(&id, &format!("\"rpc:{to}\"")))
    }

    /// The replay peer installed as `hbs-sim.exe` in `case` with `script`.
    fn peer(case: &Path, script: &str) -> PathBuf {
        let sim = case.join("설치 폴더").join("hbs-sim.exe");
        fs::create_dir_all(sim.parent().unwrap()).unwrap();
        fs::copy(replay_peer(), &sim).unwrap();
        fs::write(script_path(&sim), script).unwrap();
        sim
    }

    /// The requests the peer received, masked, and the ones the script expects.
    fn journal(sim: &Path, script: &str) -> (Vec<String>, Vec<String>) {
        let journal = fs::read_to_string(journal_path(sim)).unwrap();
        let received = journal
            .lines()
            .map(|line| mask_transcript_line(line).unwrap())
            .collect();
        let sent = script
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .map(str::to_owned)
            .collect();
        (received, sent)
    }

    fn limits() -> HostLimits {
        HostLimits {
            sim_reply: Duration::from_secs(30),
            reap: Duration::from_secs(30),
        }
    }

    #[test]
    fn an_engine_error_before_a_role_is_opened_ends_the_session_without_safing() {
        if supervised(
            "session::aborted::an_engine_error_before_a_role_is_opened_ends_the_session_without_safing",
        ) {
            return;
        }
        let case = std::env::current_dir().unwrap();
        // The greeting of `a_pass`, then the `shutdown` that follows the engine's error: the
        // last request of the session (`rpc:38`) and its reply.
        let shutdown = "\"rpc:38\"";
        assert!(
            PASS.lines()
                .rev()
                .find(|line| line.starts_with("> "))
                .is_some_and(|line| line.contains(shutdown))
        );
        let script = [
            PASS.lines().take(3).collect::<Vec<_>>().join("\n"),
            renumbered(line_with(PASS, "> ", shutdown), 2),
            renumbered(line_with(PASS, "< ", shutdown), 2),
        ]
        .join("\n")
            + "\n";
        let sim = peer(&case, &script);

        // The test file of the loader's cases on its profile (the role `dev` of `acme.x`), read
        // as `run` reads it.
        let files = Case::standard("cli-session-aborted");
        let loaded = files.load(&[TEST], DUT);
        let loaded = loaded.loaded();
        let Ok(plan) = loaded.plan.clone().into_runnable() else {
            panic!("the plan of the case is refused");
        };
        let out = case.join("기록 폴더");
        fs::create_dir_all(&out).unwrap();
        let store = create_run(&out, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let mut err = Vec::new();
        let mut host = Host {
            store,
            err: &mut err,
            limits: limits(),
        };
        let launch = Launch {
            target: RunTarget::Simulated,
            sim_host: &sim,
            args: Vec::new(),
            manifest: MANIFEST,
            tool_version: "9.8.7-test",
        };
        // No type: the plan's role does not fit, and `roles_to_open` refuses it.
        let empty = Registry::new(Vec::new(), UnitTable::product()).unwrap();
        let result = run(
            &mut host,
            launch,
            plan,
            Arc::new(empty),
            Arc::new(loaded.inputs.profile.clone()),
        );
        drop(host);

        assert_eq!(
            result,
            Err(CliError::Engine(EngineError::ContextMismatch {
                role: Name::new("dev").unwrap()
            }))
        );
        assert_eq!(result.unwrap_err().exit_code(), ExitCode::Unconfirmed);
        // The greeting, then `shutdown`, and nothing else: no role was opened, so none is safed.
        let (received, sent) = journal(&sim, &script);
        assert_eq!(received, sent);
        assert_eq!(received.len(), 2);
        // Nothing was recorded.
        assert!(read_run(&folder).unwrap().events.is_empty());
        let said = String::from_utf8(err).unwrap();
        assert_eq!(
            said.lines().collect::<Vec<_>>(),
            [
                "hbs: 내부 결함: 계획의 역할 dev이 선언과 맞지 않는다".to_owned(),
                format!("hbs: 기록이 미완이다: {}", folder.display()),
            ]
        );
    }

    #[test]
    fn the_safing_of_an_aborted_run_follows_the_stored_safe_plan() {
        if supervised("session::aborted::the_safing_of_an_aborted_run_follows_the_stored_safe_plan")
        {
            return;
        }
        let case = std::env::current_dir().unwrap();
        // The greeting and the two opens of `pair` (`main` as `d1`, then `ign` as `d2`); then the
        // safing: `device.safe` for `d2`, then `d1` (the profile's `safe_order` is `ign`,
        // `main`), `device.close` for `d1`, then `d2` (open order), `shutdown`.
        let pair: Vec<&str> = PAIR.lines().collect();
        let script = [
            pair[..7].join("\n"),
            renumbered(line_with(PAIR, "> ", "\"rpc:14\""), 4),
            renumbered(line_with(PAIR, "< ", "\"rpc:14\""), 4),
            renumbered(line_with(PAIR, "> ", "\"rpc:16\""), 5),
            renumbered(line_with(PAIR, "< ", "\"rpc:16\""), 5),
            renumbered(line_with(PAIR, "> ", "\"rpc:18\""), 6),
            renumbered(line_with(PAIR, "< ", "\"rpc:18\""), 6),
            renumbered(line_with(PAIR, "> ", "\"rpc:19\""), 7),
            renumbered(line_with(PAIR, "< ", "\"rpc:19\""), 7),
            renumbered(line_with(PAIR, "> ", "\"rpc:20\""), 8),
            renumbered(line_with(PAIR, "< ", "\"rpc:20\""), 8),
        ]
        .join("\n")
            + "\n";
        let sim = peer(&case, &script);
        let out = case.join("기록 폴더");
        fs::create_dir_all(&out).unwrap();
        let store = create_run(&out, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let mut err = Vec::new();
        let mut host = Host {
            store,
            err: &mut err,
            limits: limits(),
        };
        let limits = limits();
        let mut link = Link::launch(&sim, Vec::new(), &folder, limits.sim_reply).unwrap();
        let Answer::Reply(greeting) = link.initialize(PAIR_MANIFEST, "9.8.7-test", host.err) else {
            panic!("no greeting");
        };
        reply::initialized(&greeting, PAIR_MANIFEST).unwrap();
        let units = UnitTable::product();
        for (role, kind) in [
            ("main", declared("supply@1", true)),
            ("ign", declared("relay@1", true)),
        ] {
            let role = Name::new(role).unwrap();
            let Answer::Reply(message) = link.open(&role, host.err) else {
                panic!("no reply to the open of {}", role.as_str());
            };
            let opened = reply::opened(&message, &kind, &units).unwrap();
            link.keep(role, opened);
        }
        let error = StoreError::Write {
            path: folder.join("run.jsonl"),
            detail: "locked".to_owned(),
        };
        let safe_order = [Name::new("ign").unwrap(), Name::new("main").unwrap()];
        let returned = host.abort(link, CliError::Store(error.clone()), &safe_order);
        drop(host);

        assert_eq!(returned, CliError::Store(error));
        let (received, sent) = journal(&sim, &script);
        assert_eq!(received, sent);
        let said = String::from_utf8(err).unwrap();
        assert_eq!(
            said.lines().collect::<Vec<_>>(),
            [
                format!(
                    "hbs: {}: 쓰지 못했다: locked",
                    folder.join("run.jsonl").display()
                ),
                format!("hbs: 기록이 미완이다: {}", folder.display()),
            ]
        );
    }
}

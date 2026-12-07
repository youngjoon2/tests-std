//! The calls of a world's sessions and aggregate readings (`hbs_sim.md`, "P3-C1"). None of them
//! moves the time, and none produces an event: a session works only at its ticks, which
//! [`World::advance`] passes.

use hbs_catalog::session::SessionState;
use hbs_schema::language::LocalizedText;
use hbs_schema::{Name, Value, human_text};

use super::World;
use crate::arguments::{range_refusal, refusal, update_refusal};
use crate::expr::unknown;
use crate::run::{delay, due};
use crate::session::live::Running;
use crate::session::{SessionError, SessionHandle, TwinAggregateReply, TwinSessionReply};

impl World {
    /// Starts the session `session` of the twin of `role` with `args`, at the current virtual
    /// time. The twin must declare the session (`Unsupported` otherwise); its arguments fit what
    /// the session declares, their ranges included, and fewer than `max_live` sessions of it run
    /// in this role (`Rejected` otherwise). The answer has the new handle, `running` and the
    /// fields of that moment; the first tick comes one period later.
    pub fn session_start(
        &mut self,
        role: &Name,
        session: &Name,
        args: &[(Name, Value)],
    ) -> Result<TwinSessionReply, SessionError> {
        let World { setup, live, .. } = self;
        let twin = setup.twin_or_unknown(role)?;
        let Some(entry) = twin.session(session) else {
            return Ok(TwinSessionReply::Unsupported);
        };
        let params = &entry.declared.params;
        if let Some(detail) = refusal(session, params, &entry.uses, args) {
            return Ok(TwinSessionReply::Rejected { detail });
        }
        if let Some(detail) = range_refusal(params, args) {
            return Ok(TwinSessionReply::Rejected { detail });
        }
        let now = live.now;
        let mut instants = [None, None];
        for (instant, expr) in instants.iter_mut().zip([&entry.every, &entry.lasts]) {
            if let Some(expr) = expr {
                match entry.time(expr, args) {
                    Ok(time) => *instant = due(now, time),
                    Err(detail) => return Ok(TwinSessionReply::Rejected { detail }),
                }
            }
        }
        let [next, ends] = instants;
        let max_live = entry.declared.max_live;
        if live.sessions.live(role, session) as u64 >= u64::from(max_live) {
            return Ok(TwinSessionReply::Rejected {
                detail: human_text!(
                    "as many sessions of `{0}` run as its `max_live` {1} lets",
                    "`{0}` 세션이 이미 `max_live` {1}개만큼 돌고 있다",
                    session.as_str(),
                    max_live
                ),
            });
        }
        let Some(handle) = live.sessions.next_handle() else {
            return Ok(TwinSessionReply::Rejected {
                detail: human_text!(
                    "every session handle of the world was given",
                    "이 세계가 줄 수 있는 세션 핸들을 모두 주었다"
                ),
            });
        };
        let running = Running {
            handle,
            role: role.clone(),
            session: session.clone(),
            args: entry.kept(args),
            last: now,
            next,
            ends,
            ticks: 0,
        };
        let values = setup.session_values(&live.standing, &running)?;
        live.sessions.start(running);
        Ok(TwinSessionReply::Done {
            handle,
            state: SessionState::Running,
            values,
        })
    }

    /// Changes the arguments `args` of a running session: each an argument the session updates,
    /// of its type and inside its declared range; when one is not, `Rejected`, and none of them
    /// changed. The ticks from the next one on
    /// use them. Another period moves the next tick to the last tick (the start before the
    /// first) plus that period, or, when that is not after now, to now plus it.
    pub fn session_update(
        &mut self,
        handle: SessionHandle,
        args: &[(Name, Value)],
    ) -> Result<TwinSessionReply, SessionError> {
        let World { setup, live, .. } = self;
        let Some(running) = live.sessions.running_mut(handle) else {
            return Ok(TwinSessionReply::Rejected {
                detail: human_text!(
                    "no session with the handle {0} runs",
                    "핸들이 {0}인 세션은 돌고 있지 않다",
                    handle.0
                ),
            });
        };
        let (_, entry) = setup.session_of(running)?;
        if let Some(detail) = update_refusal(entry, args) {
            return Ok(TwinSessionReply::Rejected { detail });
        }
        if let Some(detail) = range_refusal(&entry.declared.params, args) {
            return Ok(TwinSessionReply::Rejected { detail });
        }
        let mut changed = running.clone();
        for (name, value) in entry.kept(args) {
            match changed.args.iter_mut().find(|(known, _)| *known == name) {
                Some((_, slot)) => *slot = value,
                None => changed.args.push((name, value)),
            }
        }
        if let Some(every) = &entry.every {
            match entry.time(every, &changed.args) {
                Ok(period) if entry.time(every, &running.args) != Ok(period) => {
                    changed.next = changed.tick_after_update(period, live.now);
                }
                Ok(_) => {}
                Err(detail) => return Ok(TwinSessionReply::Rejected { detail }),
            }
        }
        let values = setup.session_values(&live.standing, &changed)?;
        *running = changed;
        Ok(TwinSessionReply::Done {
            handle,
            state: SessionState::Running,
            values,
        })
    }

    /// The state of a session. `None` for a handle no start gave. A host asks it after each change
    /// instant to know the sessions that ended by themselves.
    pub fn session_state(&self, handle: SessionHandle) -> Option<SessionState> {
        self.live.sessions.state(handle)
    }

    /// The state of a session and, while it runs, its fields in declared order, those that have
    /// a value. A handle no start gave is `Rejected`.
    pub fn session_read(&self, handle: SessionHandle) -> Result<TwinSessionReply, SessionError> {
        let Some(state) = self.live.sessions.state(handle) else {
            return Ok(TwinSessionReply::Rejected {
                detail: no_session(handle),
            });
        };
        let values = match self.live.sessions.running(handle) {
            Some(running) => self.setup.session_values(&self.live.standing, running)?,
            None => Vec::new(),
        };
        Ok(TwinSessionReply::Done {
            handle,
            state,
            values,
        })
    }

    /// Stops a running session: no tick of it comes any more. A finished or stopped session
    /// stays what it is and answers so. A handle no start gave is `Rejected`.
    pub fn session_stop(
        &mut self,
        handle: SessionHandle,
    ) -> Result<TwinSessionReply, SessionError> {
        let sessions = &mut self.live.sessions;
        sessions.end(SessionState::Stopped, |running| running.handle == handle);
        Ok(match sessions.state(handle) {
            Some(state) => TwinSessionReply::Done {
                handle,
                state,
                values: Vec::new(),
            },
            None => TwinSessionReply::Rejected {
                detail: no_session(handle),
            },
        })
    }

    /// The aggregate reading `reading` of the twin of `role` with `args`, over the events the
    /// twin produced in the window the reading's `over` argument gives, up to now. The basis
    /// says what the answer covers; an answer that covers less than its window says so in
    /// `from`. `Unsupported` for a reading the twin gives no primitives for; `Rejected` for
    /// arguments that do not fit what the reading declares, their ranges included, and for a
    /// window that is not a time above zero.
    pub fn aggregate(
        &self,
        role: &Name,
        reading: &Name,
        args: &[(Name, Value)],
    ) -> Result<TwinAggregateReply, SessionError> {
        let twin = self.setup.twin_or_unknown(role)?;
        let Some(entry) = twin.aggregate(reading) else {
            return Ok(TwinAggregateReply::Unsupported);
        };
        let over = std::slice::from_ref(&entry.over);
        let params = &entry.declared.params;
        if let Some(detail) = refusal(reading, params, over, args) {
            return Ok(TwinAggregateReply::Rejected { detail });
        }
        if let Some(detail) = range_refusal(params, args) {
            return Ok(TwinAggregateReply::Rejected { detail });
        }
        let window = args
            .iter()
            .find(|(name, _)| *name == entry.over)
            .and_then(|(_, value)| delay(value));
        let Some(window) = window else {
            return Ok(TwinAggregateReply::Rejected {
                detail: human_text!(
                    "the window `{0}` must be a time above zero, in whole `ns` the virtual clock holds",
                    "`{0}` 창은 0보다 크고 가상 시계가 담는 `ns`의 정수배인 시간이어야 한다",
                    entry.over.as_str()
                ),
            });
        };
        // `World::new` gave the event reading of every aggregate a history.
        let history = self
            .histories
            .iter()
            .find(|history| history.is_of(role, &entry.of))
            .ok_or_else(|| unknown(role, &entry.of))?;
        let (basis, values) = history.answer(entry, args, window, self.live.now)?;
        Ok(TwinAggregateReply::Done { basis, values })
    }
}

fn no_session(handle: SessionHandle) -> LocalizedText {
    human_text!(
        "no session has the handle {0}",
        "핸들이 {0}인 세션은 없다",
        handle.0
    )
}

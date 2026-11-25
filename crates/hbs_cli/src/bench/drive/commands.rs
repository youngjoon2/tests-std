//! The bench's side of the run's code command host (`packs::command::host`, the one a
//! simulation run uses too; FX-CLI5). Code packs use an owned process tree, separate from
//! equipment. The bench loop polls its control and safety lanes while a pack starts, runs or
//! waits; an invocation is bounded by the deadline the engine gave it ([`Bound::Deadline`]).
use super::{CliError, Drive, Output, error};
use crate::packs::command::Program;
use crate::packs::command::host::{Bound, Host, Wake, Woke};
use hbs_engine::RunTarget;
use hbs_engine::command::{Answer, Effect, Terminal};
use hbs_schema::{Detail, Nanos};

/// The host of a bench run's admitted programs, on the bench's run clock (the engine's).
pub(super) fn host(programs: Vec<Program>) -> Host {
    Host::new(programs, Bound::Deadline, RunTarget::Bench.clock())
}

impl Drive<'_, '_, '_> {
    /// One command effect of the engine. After the record failed, no command is launched and a
    /// callback's empty answer becomes the final refusal `record_failed`, which ends its parent.
    pub(super) fn command_effect(&mut self, effect: Effect, now: Nanos) -> Result<(), CliError> {
        let effect = match effect {
            Effect::Launch(_) if self.record_error.is_some() => return Ok(()),
            Effect::Answer {
                invocation,
                ticket,
                answer: Answer::Empty,
            } if self.record_error.is_some() => Effect::Answer {
                invocation,
                ticket,
                answer: Answer::Final(Terminal::NotSent(Detail {
                    kind: "record_failed".into(),
                    text: None,
                })),
            },
            effect => effect,
        };
        match self.commands.effect(effect, now) {
            Some(input) => self.input(input),
            None => Ok(()),
        }
    }

    /// The running invocation past the deadline the engine gave it: the engine settles the
    /// outstanding callback and enqueues its terminal reply before the process that owns that
    /// request is retired.
    pub(super) fn command_expired(&mut self, now: Nanos) -> Result<(), CliError> {
        let woke = self.commands.expire(now).ok_or_else(|| {
            error(hbs_schema::human_text!(
                "No code command to expire",
                "만료할 코드 명령 없음"
            ))
        })?;
        self.woken(woke)
    }

    pub(super) fn command_event(&mut self, wake: Wake, now: Nanos) -> Result<(), CliError> {
        let routes = &self.bound.routes;
        let woke = self.commands.wake(wake, now, self.registry, |name| {
            routes
                .iter()
                .find(|route| &route.role == name)
                .map(|route| &route.type_id)
        });
        self.woken(woke)
    }

    /// What the host gave: its lines on the bench's diagnostics (a line that cannot be written
    /// fails the drive, as every line the bench writes), then its input to the engine.
    fn woken(&mut self, woke: Woke) -> Result<(), CliError> {
        for said in woke.said {
            let writer: &mut dyn std::io::Write = match &mut self.host {
                Output::Cli(h) => h.err,
                Output::Live(l) => &mut l.diagnostics,
            };
            crate::bench::line(writer, said)?;
        }
        match woke.input {
            Some(input) => self.input(input),
            None => Ok(()),
        }
    }
}

//! The host of the process that runs a file's tests in a simulation run (ADR 0076). The engine
//! says which test to run; every line the test asks for goes to the engine, and its answer back.
//! One process runs the tests of the file, one after another; a test that died, that did not
//! answer or that the engine ended takes the process with it, and the next one gets a new one.
//!
//! The virtual clock does not move while the test's own code runs, so that is bounded in real
//! time: [`PROCESS_LIMIT`] from the start of the test, and again from each answer.

use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use futures::future::BoxFuture;
use hbs_engine::Input;
use hbs_engine::command::Invocation;
use hbs_engine::program::{self, Effect, End, ProgramId};
use hbs_link::command::program::{answered, bind_ask, ended};
use hbs_link::command::{CallbackBody, Fault, PackProcess, ProcessEvent};
use hbs_schema::{Detail, Nanos};
use hbs_wire::device::Body;
use hbs_wire::program::Run;

use super::Launcher;
use crate::packs::command::host::{PROCESS_LIMIT, Woke};
use crate::text::millis;

/// What a run starts for each test of its plan.
#[derive(Debug)]
pub(crate) struct Programs {
    pub(crate) launcher: Launcher,
    /// Each test's run and its line, by its place in the plan.
    pub(crate) tests: Vec<(Run, u32)>,
}

type Opening = BoxFuture<'static, Result<PackProcess, Fault>>;

struct Active {
    id: ProgramId,
    test: usize,
    /// The last line it asked from; its test's before that.
    line: u32,
    /// The real instant its own code must ask or end by; `None` while the engine does a line.
    due: Option<Instant>,
}

pub(crate) enum Wake {
    Opened(Result<PackProcess, Fault>),
    Process(ProcessEvent),
}

pub(crate) struct Host {
    programs: Option<Programs>,
    process: Option<PackProcess>,
    opening: Option<Opening>,
    active: Option<Active>,
}

impl Host {
    pub(crate) fn new(programs: Option<Programs>) -> Host {
        Host {
            programs,
            process: None,
            opening: None,
            active: None,
        }
    }

    /// The real instant past which the running test is ended; `None` when the engine waits for
    /// no test.
    pub(crate) fn due(&self) -> Option<Instant> {
        self.active.as_ref().and_then(|active| active.due)
    }

    /// Carries out one effect of the engine. `Some` is the end of the test when it could not
    /// be.
    pub(crate) fn effect(&mut self, effect: Effect, now: Nanos) -> Option<Input> {
        let done = match effect {
            Effect::Launch { id, test } => self.start(id, test),
            Effect::Answer { id, ticket, answer } => {
                let active = self.active.as_mut().filter(|active| active.id == id)?;
                active.due = Instant::now().checked_add(PROCESS_LIMIT);
                match (&mut self.process, answered(&answer).encode()) {
                    (Some(process), Ok(body)) => process
                        .answer(Invocation(id.0), ticket, Ok(&body))
                        .map_err(|fault| fault.detail),
                    (None, _) => Err("the test's process is closed".to_owned()),
                    (_, Err(error)) => Err(format!("{error:?}")),
                }
            }
            Effect::Cancel(id) => {
                if self.active.as_ref().is_some_and(|active| active.id == id) {
                    self.end();
                }
                return None;
            }
        };
        done.err()
            .and_then(|why| self.failed("test_process", why, now))
    }

    fn start(&mut self, id: ProgramId, test: usize) -> Result<(), String> {
        let line = self
            .programs
            .as_ref()
            .and_then(|programs| programs.tests.get(test))
            .map_or(1, |(_, line)| *line);
        self.active = Some(Active {
            id,
            test,
            line,
            due: Instant::now().checked_add(PROCESS_LIMIT),
        });
        if self.process.is_some() {
            return self.send();
        }
        let programs = self
            .programs
            .as_ref()
            .ok_or("the run has no test process")?;
        self.opening = Some(Box::pin(PackProcess::open(
            programs.launcher.program.clone(),
        )));
        Ok(())
    }

    /// Starts the running test on the open process.
    fn send(&mut self) -> Result<(), String> {
        let (Some(programs), Some(process), Some(active)) =
            (&self.programs, &mut self.process, &self.active)
        else {
            return Err("no test process is open".to_owned());
        };
        let (run, _) = programs
            .tests
            .get(active.test)
            .ok_or("the plan's test has no program")?;
        process
            .start_test(Invocation(active.id.0), run)
            .map_err(|fault| fault.detail)
    }

    pub(crate) fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Wake> {
        if let Some(open) = &mut self.opening
            && let Poll::Ready(result) = open.as_mut().poll(cx)
        {
            self.opening = None;
            return Poll::Ready(Wake::Opened(result));
        }
        match &mut self.process {
            Some(process) => process.poll(cx).map(Wake::Process),
            None => Poll::Pending,
        }
    }

    /// What `wake` means at the instant `now` of the run's clock.
    pub(crate) fn wake(&mut self, wake: Wake, now: Nanos) -> Woke {
        let input = match wake {
            Wake::Opened(Ok(process)) => {
                self.process = Some(process);
                match self.send() {
                    Ok(()) => None,
                    Err(why) => self.failed("test_process", why, now),
                }
            }
            Wake::Opened(Err(fault)) => self.failed("test_process", fault.detail, now),
            Wake::Process(ProcessEvent::Closed(fault)) => {
                self.process = None;
                self.failed("test_process", fault.detail, now)
            }
            // What the test prints.
            Wake::Process(ProcessEvent::Diagnostic(text)) => {
                return Woke {
                    input: None,
                    said: text
                        .lines()
                        .filter(|line| !line.is_empty())
                        .map(|line| format!("test: {line}"))
                        .collect(),
                };
            }
            Wake::Process(ProcessEvent::Detail(fault)) => {
                return Woke {
                    input: None,
                    said: vec![format!("test: {}", fault.detail)],
                };
            }
            Wake::Process(ProcessEvent::Callback(request)) => {
                let Some(active) = self
                    .active
                    .as_mut()
                    .filter(|active| Invocation(active.id.0) == request.invocation)
                else {
                    return Woke::default();
                };
                let bound = match request.body {
                    CallbackBody::Ask(asked) => {
                        active.line = asked.line;
                        bind_ask(asked.want)
                    }
                    _ => Err("unknown_callback".to_owned()),
                };
                match bound {
                    Ok(ask) => {
                        active.due = None;
                        Some(Input::Program(program::Input::Ask {
                            id: active.id,
                            ticket: request.ticket,
                            line: active.line,
                            ask: Box::new(ask),
                            now,
                        }))
                    }
                    Err(why) => self.failed("line_refused", why, now),
                }
            }
            Wake::Process(ProcessEvent::Ended { result, .. }) => match result {
                Ok(how) => self.active.take().map(|active| {
                    Input::Program(program::Input::Ended {
                        id: active.id,
                        end: ended(how),
                        now,
                    })
                }),
                Err(error) => {
                    let why = error.words().english;
                    self.failed("test_process", why, now)
                }
            },
            // The host asked for neither.
            Wake::Process(ProcessEvent::Finished { .. } | ProcessEvent::Outlined { .. }) => None,
        };
        Woke {
            input,
            said: Vec::new(),
        }
    }

    /// The running test past its limit: its process is ended, a line says so, and the engine is
    /// told.
    pub(crate) fn expire(&mut self, now: Nanos) -> Option<Woke> {
        let line = self.active.as_ref()?.line;
        let limit = millis(PROCESS_LIMIT);
        let input = self.failed(
            "test_not_answering",
            format!("the test's code asked for nothing within {limit} of real time and was ended"),
            now,
        );
        Some(Woke {
            input,
            said: vec![crate::console_format!(
                "hbs: the test's code asked for nothing within {limit} of real time after line {line} and was ended",
                "hbs: 테스트 코드가 {line}줄 뒤 실제 시간 {limit} 안에 아무것도 부르지 않아 끝냈다"
            )],
        })
    }

    /// The running test ends by a fault of its code or its process, which is ended with it.
    fn failed(&mut self, kind: &str, text: String, now: Nanos) -> Option<Input> {
        let active = self.end()?;
        Some(Input::Program(program::Input::Ended {
            id: active.id,
            end: End::Failed {
                line: active.line,
                why: Detail {
                    kind: kind.to_owned(),
                    text: Some(text),
                },
            },
            now,
        }))
    }

    /// The running test, no longer run: its process tree is ended.
    fn end(&mut self) -> Option<Active> {
        self.opening = None;
        if let Some(mut process) = self.process.take() {
            process.close();
        }
        self.active.take()
    }

    /// The end of the run: the process is given the end of its input and awaited up to `reap`.
    pub(crate) fn finish(mut self, reap: Duration) {
        self.opening = None;
        if let Some(mut process) = self.process.take() {
            process.close();
            process.reap_closed(reap);
        }
    }
}

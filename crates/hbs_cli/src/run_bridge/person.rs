//! FX-ASK2 (ADR 0043, `hbs_cli.md` 「엔진 제어의 사람의 줄」): the engine of a run of the engine
//! mode asks the client's person each person line (`run.person_asked`), takes that person's answer
//! (`run.person_answer`) and says when it no longer asks (`run.person_ended`). The run worker owns
//! the asking; the control owner carries the answer to it as a signal, as a debug control.
use super::*;
use control::{PersonAnswer, PersonAsked, PersonEnded, PersonLine, PersonReply};
use hbs_engine::{Effect, Engine, EngineError, PersonRequest};
use hbs_rpc::Id;

/// The asking the run worker waits on: its token and its line.
struct Open {
    token: u64,
    line: PersonLine,
}

/// What the client is told of the askings, in the order the run made them.
enum Out {
    Asked(Box<PersonAsked>),
    Ended(PersonEnded),
}

#[derive(Default)]
pub(super) struct State {
    /// The last token given: the askings of a run are numbered from 1.
    last: u64,
    open: Option<Open>,
    /// At most an end and an asking: an asking ended before it was sent is not sent.
    out: VecDeque<Out>,
    pending: Option<(Id, u64, PersonReply)>,
    reply: Option<(Id, super::DebugReply)>,
}

impl State {
    pub(super) fn next(&mut self) -> Option<Update> {
        if let Some((id, result)) = self.reply.take() {
            return Some(Update::PersonReply(id, result));
        }
        self.out.pop_front().map(|out| match out {
            Out::Asked(asked) => Update::Person(asked),
            Out::Ended(ended) => Update::PersonEnded(ended),
        })
    }

    /// The open asking ends: the client is told, unless it was never told of it.
    fn close(&mut self, run: &str) -> bool {
        let Some(open) = self.open.take() else {
            return false;
        };
        if matches!(self.out.back(), Some(Out::Asked(asked)) if asked.token == open.token) {
            self.out.pop_back();
        } else {
            self.out.push_back(Out::Ended(PersonEnded {
                run: run.to_owned(),
                token: open.token,
            }));
        }
        true
    }

    /// The run ended: no asking is open, and an answer not yet taken is refused.
    pub(super) fn ended(&mut self, run: Option<&str>) {
        if let Some(run) = run {
            self.close(run);
        }
        if let Some((id, _, _)) = self.pending.take() {
            self.reply = Some((
                id,
                Err((
                    control::ErrorKind::InvalidRequest,
                    "person_run_ended".into(),
                )),
            ));
        }
    }
}

/// Whether `answer` answers `line`: a person answers an `ask` yes or no, an `operator` with its
/// confirmation, and either with the timeout the client measured. `none` is the engine's own
/// answer when no channel to a person is open: a client that answers has one.
fn fits(line: PersonLine, answer: PersonReply) -> bool {
    match answer {
        PersonReply::Yes | PersonReply::No => line == PersonLine::Ask,
        PersonReply::Confirmed => line == PersonLine::Operator,
        PersonReply::Timeout => true,
        PersonReply::NoOperator => false,
    }
}

impl RunBridge {
    /// The engine asks `request` at `now` on the run's `clock` (the run worker, at the engine's
    /// [`Effect::Person`]): a new asking for the client, any asking before it ended.
    pub(crate) fn ask(&self, request: &PersonRequest, now: Nanos, clock: hbs_schema::ClockName) {
        let mut s = self.state();
        let Some(run) = s.identity.as_ref().map(|started| started.run.clone()) else {
            return;
        };
        s.person.close(&run);
        s.person.last += 1;
        let token = s.person.last;
        let line = match request.line {
            hbs_engine::PersonLine::Ask => PersonLine::Ask,
            hbs_engine::PersonLine::Operator => PersonLine::Operator,
        };
        s.person.open = Some(Open { token, line });
        s.person.out.push_back(Out::Asked(Box::new(PersonAsked {
            run,
            token,
            line: Known::Known(line),
            step: request.step.clone(),
            text: request.text.clone(),
            limit_ms: request.limit_ms,
            at: (Known::Known(clock), now),
            until: request.until,
        })));
        drop(s);
        self.to_owner.wake();
    }

    /// Whether the engine asks a person now (the run worker waits for the answer).
    pub(crate) fn asking(&self) -> bool {
        self.state().person.open.is_some()
    }

    /// The engine no longer asks (the run worker): it gave another exchange, holds the run,
    /// finished, or wrote the person line. Nothing when no asking is open.
    pub(crate) fn person_closed(&self) {
        let mut s = self.state();
        let Some(run) = s.identity.as_ref().map(|started| started.run.clone()) else {
            return;
        };
        if s.person.close(&run) {
            drop(s);
            self.to_owner.wake();
        }
    }

    /// The client's answer (the control owner): taken for the run worker when it answers the
    /// asking open now, with an answer of that line; else refused with its reason.
    pub(crate) fn request_person(
        &self,
        id: Id,
        request: PersonAnswer,
    ) -> Result<(), (control::ErrorKind, String)> {
        use control::ErrorKind::{Busy, InvalidRequest, Unsupported};
        let mut s = self.state();
        if s.completed
            || s.identity
                .as_ref()
                .is_none_or(|started| started.run != request.run)
        {
            return Err((InvalidRequest, "no_person_asking".into()));
        }
        let Some(open) = s.person.open.as_ref().filter(|o| o.token == request.token) else {
            return Err((InvalidRequest, "no_person_asking".into()));
        };
        let answer = match request.answer {
            Known::Known(answer) => answer,
            Known::Unrecognized(raw) => return Err((Unsupported, raw)),
        };
        if !fits(open.line, answer) {
            return Err((InvalidRequest, "answer_unfit".into()));
        }
        if s.person.pending.is_some() || s.person.reply.is_some() || s.signals.len() >= SIGNALS_MAX
        {
            return Err((Busy, "person_answer_pending".into()));
        }
        s.person.pending = Some((id, request.token, answer));
        s.signals.push_back(Signal::Person);
        drop(s);
        self.to_run.wake();
        Ok(())
    }

    /// The answer taken, given to the engine at `now` (the run worker, at its signal). The asking
    /// may have ended since it was taken (a stop or a pause came first, or the wait reached its
    /// limit on a real clock): the answer is then refused and the engine is not given it. An
    /// answer the engine refuses leaves the engine as it was (`Engine::handle` takes an input on a
    /// copy): the run goes on, and the client has the refusal.
    pub(super) fn apply_person(
        &self,
        now: Nanos,
        engine: &mut Engine,
    ) -> Result<Vec<Effect>, EngineError> {
        let Some((id, answer)) = self.answer_of_open() else {
            return Ok(Vec::new());
        };
        self.answered(id, engine.handle(Input::Person { now, answer }))
    }

    /// The answer taken, when it still answers the asking open now. One that no longer does is
    /// refused here (only the run worker opens and ends an asking, so the asking stays as it is
    /// until the engine took the answer).
    fn answer_of_open(&self) -> Option<(Id, PersonReply)> {
        let mut s = self.state();
        let (id, token, answer) = s.person.pending.take()?;
        if s.person
            .open
            .as_ref()
            .is_some_and(|open| open.token == token)
        {
            return Some((id, answer));
        }
        s.person.reply = Some((
            id,
            Err((
                control::ErrorKind::InvalidRequest,
                "no_person_asking".into(),
            )),
        ));
        drop(s);
        self.to_owner.wake();
        None
    }

    /// What the engine made of the answer `id`: taken (the asking ends), refused as an input
    /// (the engine is as it was, the run goes on), or an engine error, which ends the run.
    fn answered(
        &self,
        id: Id,
        result: Result<Vec<Effect>, EngineError>,
    ) -> Result<Vec<Effect>, EngineError> {
        let mut s = self.state();
        let effects = match result {
            Ok(effects) => {
                s.person.reply = Some((id, Ok(())));
                if let Some(run) = s.identity.as_ref().map(|started| started.run.clone()) {
                    s.person.close(&run);
                }
                Ok(effects)
            }
            Err(EngineError::UnexpectedInput { .. }) => {
                s.person.reply = Some((
                    id,
                    Err((
                        control::ErrorKind::InvalidRequest,
                        "person_answer_refused".into(),
                    )),
                ));
                Ok(Vec::new())
            }
            Err(error) => {
                s.person.reply = Some((
                    id,
                    Err((control::ErrorKind::OutcomeUnknown, "engine_error".into())),
                ));
                Err(error)
            }
        };
        drop(s);
        self.to_owner.wake();
        effects
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bridge() -> RunBridge {
        let bridge = RunBridge::default();
        bridge.started(control::Started {
            target: Known::Known(control::Target::Simulated),
            run: "00000001".into(),
            directory: "runs/x".into(),
            started_utc: "20260101T000000Z".into(),
        });
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(matches!(
            bridge.poll_output(false, &mut cx),
            Poll::Ready(Update::Started(_))
        ));
        bridge
    }

    fn request(line: hbs_engine::PersonLine) -> PersonRequest {
        PersonRequest {
            step: hbs_schema::StepRef {
                input: hbs_schema::Digest::new(&format!("sha256:{}", "a".repeat(64)))
                    .unwrap_or_else(|| panic!("digest")),
                line: 8,
                path: vec![hbs_schema::ScopeSeg::File, hbs_schema::ScopeSeg::Test(1)],
            },
            line,
            text: "Is the LED green?".into(),
            until: Nanos(60_000_000_000),
            limit_ms: 60_000,
        }
    }

    fn sent(bridge: &RunBridge) -> Vec<String> {
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let mut seen = Vec::new();
        while let Poll::Ready(update) = bridge.poll_output(false, &mut cx) {
            seen.push(match update {
                Update::Person(asked) => format!("asked {}", asked.token),
                Update::PersonEnded(ended) => format!("ended {}", ended.token),
                Update::PersonReply(_, result) => format!("reply {result:?}"),
                _ => "other".into(),
            });
        }
        seen
    }

    fn id(n: u32) -> Id {
        Id::String(format!("rpc:{n}"))
    }

    fn answer(token: u64, answer: PersonReply) -> PersonAnswer {
        PersonAnswer {
            run: "00000001".into(),
            token,
            answer: Known::Known(answer),
        }
    }

    /// The client is told of each asking and of its end in order, an asking ended before it was
    /// sent is never sent, and the run's end ends the asking. The slips: an end without its
    /// asking, a second asking before the first one's end, an asking left open past the run.
    #[test]
    fn each_asking_is_told_and_ended_in_order() {
        let bridge = bridge();
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Virtual,
        );
        assert_eq!(sent(&bridge), ["asked 1"]);
        bridge.ask(
            &request(hbs_engine::PersonLine::Operator),
            Nanos(0),
            hbs_schema::ClockName::Virtual,
        );
        bridge.person_closed();
        // The second asking ended before the owner took it: only the first one's end goes.
        assert_eq!(sent(&bridge), ["ended 1"]);
        bridge.person_closed();
        assert!(sent(&bridge).is_empty());
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Virtual,
        );
        assert_eq!(sent(&bridge), ["asked 3"]);
        bridge.finished(control::Finished {
            target: Known::Known(control::Target::Simulated),
            run: "00000001".into(),
            exit_code: 0,
            complete: true,
            directory: "runs/x".into(),
        });
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(matches!(
            bridge.poll_output(false, &mut cx),
            Poll::Ready(Update::PersonEnded(PersonEnded { token: 3, .. }))
        ));
        assert!(matches!(
            bridge.poll_output(false, &mut cx),
            Poll::Ready(Update::Finished(_))
        ));
    }

    /// An answer is taken only for the asking open now and only when it fits its line; one at a
    /// time. The slips: an answer of an older asking taken for the new one, `confirmed` for an
    /// `ask`, `yes` for an `operator`, `none` taken from a client, a second answer queued.
    #[test]
    fn an_answer_is_taken_only_for_the_open_asking_and_its_line() {
        let bridge = bridge();
        let refused = |token, reply| bridge.request_person(id(9), answer(token, reply)).err();
        assert_eq!(
            refused(1, PersonReply::Yes),
            Some((
                control::ErrorKind::InvalidRequest,
                "no_person_asking".into()
            ))
        );
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Virtual,
        );
        for reply in [PersonReply::Confirmed, PersonReply::NoOperator] {
            assert_eq!(
                refused(1, reply),
                Some((control::ErrorKind::InvalidRequest, "answer_unfit".into()))
            );
        }
        assert_eq!(
            refused(2, PersonReply::Yes),
            Some((
                control::ErrorKind::InvalidRequest,
                "no_person_asking".into()
            ))
        );
        assert_eq!(refused(1, PersonReply::No), None);
        assert_eq!(
            refused(1, PersonReply::Yes),
            Some((control::ErrorKind::Busy, "person_answer_pending".into()))
        );
        bridge.ask(
            &request(hbs_engine::PersonLine::Operator),
            Nanos(0),
            hbs_schema::ClockName::Virtual,
        );
        let unknown = PersonAnswer {
            answer: Known::Unrecognized("maybe".into()),
            ..answer(2, PersonReply::Yes)
        };
        assert_eq!(
            bridge.request_person(id(10), unknown).err(),
            Some((control::ErrorKind::Unsupported, "maybe".into()))
        );
        // The answer taken for the first asking finds the second one open: refused, never given
        // to the engine as the second one's. (The first asking, never sent, is not ended.)
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert_eq!(sent(&bridge), ["asked 2"]);
        assert!(matches!(
            bridge.poll_signal(&mut cx),
            Poll::Ready(Signal::Person)
        ));
        assert!(bridge.answer_of_open().is_none());
        assert_eq!(
            sent(&bridge),
            [r#"reply Err((InvalidRequest, "no_person_asking"))"#]
        );
        assert!(bridge.asking());
        assert!(fits(PersonLine::Operator, PersonReply::Confirmed));
        assert!(fits(PersonLine::Operator, PersonReply::Timeout));
        assert!(!fits(PersonLine::Operator, PersonReply::Yes));
    }

    /// What the engine made of an answer: taken, the asking ends after the reply; refused as an
    /// input, the asking stays open and the run goes on; an engine error ends the run. The slips:
    /// a refused answer that ends the asking (the client shows no question the engine still
    /// asks) or stops the run, a taken answer whose asking stays open.
    #[test]
    fn a_taken_answer_ends_the_asking_and_a_refused_one_leaves_it_open() {
        let bridge = bridge();
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Engine,
        );
        let _ = sent(&bridge);
        let refusal = EngineError::UnexpectedInput {
            detail: "a timeout before the end of the person line's wait".into(),
        };
        assert_eq!(bridge.answered(id(1), Err(refusal)), Ok(Vec::new()));
        assert!(bridge.asking());
        assert_eq!(
            sent(&bridge),
            [r#"reply Err((InvalidRequest, "person_answer_refused"))"#]
        );
        assert_eq!(bridge.answered(id(2), Ok(Vec::new())), Ok(Vec::new()));
        assert!(!bridge.asking());
        assert_eq!(sent(&bridge), ["reply Ok(())", "ended 1"]);
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Engine,
        );
        assert_eq!(
            bridge.answered(id(3), Err(EngineError::AlreadyFinished)),
            Err(EngineError::AlreadyFinished)
        );
    }
}

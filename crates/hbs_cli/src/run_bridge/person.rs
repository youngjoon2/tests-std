//! FX-ASK2 (ADR 0043, `hbs_cli.md` 「엔진 제어의 사람의 줄」): the engine of a run of the engine
//! mode asks the client's person each person line (`run.person_asked`), takes that person's answer
//! (`run.person_answer`) and says when it no longer asks (`run.person_ended`). The run worker owns
//! the asking; the control owner carries the answer to it as a signal, as a debug control.
use super::*;
use control::{PersonAnswer, PersonAsked, PersonEnded, PersonLine, PersonRefusal, PersonReply};
use hbs_engine::{Effect, Engine, EngineError, PersonRequest};
use hbs_rpc::Id;

/// The asking the run worker waits on: its token, its line and its step, and the answer the
/// engine itself gave the line while it was asked (FX-ASK3: its wait reached its limit on a real
/// clock), which its end names.
struct Open {
    token: u64,
    line: PersonLine,
    step: hbs_schema::StepRef,
    took: Option<PersonReply>,
}

/// A refusal of the client's answer with its reason (`hbs_wire.md` 25.1.2).
fn refusal(reason: PersonRefusal) -> (control::ErrorKind, String) {
    (reason.kind(), reason.as_str().to_owned())
}

/// The person line `effects` write, if any: the line of the asking that an input ended.
fn person_line(effects: &[Effect]) -> Option<&hbs_record::PersonEvent> {
    effects.iter().find_map(|effect| match effect {
        Effect::Record(EventBody::Ask(line) | EventBody::Operator(line)) => Some(line),
        _ => None,
    })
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
                answer: open.took.map(Known::Known),
            }));
        }
        true
    }

    /// The run ended: no asking is open, and an answer not yet taken is refused: the run's end
    /// ended its asking (`person_run_ended`).
    pub(super) fn ended(&mut self, run: Option<&str>) {
        if let Some(run) = run {
            self.close(run);
        }
        if let Some((id, _, _)) = self.pending.take() {
            self.reply = Some((id, Err(refusal(PersonRefusal::RunEnded))));
        }
    }

    /// A line the record accepted (FX-ASK3): the person line of the asking open now is the
    /// engine's own end of it, no answer of the client's having been taken (a taken answer
    /// closes the asking before its line is written): its end names that answer.
    pub(super) fn recorded(&mut self, body: &EventBody) {
        if let (EventBody::Ask(line) | EventBody::Operator(line), Some(open)) =
            (body, &mut self.open)
            && line.step == open.step
        {
            open.took = Some(line.answer);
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
        s.person.open = Some(Open {
            token,
            line,
            step: request.step.clone(),
            took: None,
        });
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
        let mut s = self.state();
        // A run that completed ended its asking too: no asking is open.
        if s.completed
            || s.identity
                .as_ref()
                .is_none_or(|started| started.run != request.run)
        {
            return Err(refusal(PersonRefusal::NotAsking));
        }
        let Some(open) = s.person.open.as_ref().filter(|o| o.token == request.token) else {
            return Err(refusal(PersonRefusal::NotAsking));
        };
        let answer = match request.answer {
            Known::Known(answer) => answer,
            Known::Unrecognized(raw) => return Err((control::ErrorKind::Unsupported, raw)),
        };
        if !fits(open.line, answer) {
            return Err(refusal(PersonRefusal::Unfit));
        }
        if s.person.pending.is_some() || s.person.reply.is_some() || s.signals.len() >= SIGNALS_MAX
        {
            return Err(refusal(PersonRefusal::Pending));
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
        self.answered(id, answer, engine.handle(Input::Person { now, answer }))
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
        s.person.reply = Some((id, Err(refusal(PersonRefusal::NotAsking))));
        drop(s);
        self.to_owner.wake();
        None
    }

    /// What the engine made of the answer `id` (`given`): taken (the asking ends), refused as an
    /// input (the engine is as it was, the run goes on), or an engine error, which ends the run.
    /// FX-ASK3 (C2): on a real clock the engine does not take an answer that came at the limit
    /// or after it, and writes the line with another answer (`timeout`). The client is told
    /// that its answer was not taken (`person_answer_late`) and the asking's end names the
    /// engine's answer: the client shows no answer the record does not hold.
    fn answered(
        &self,
        id: Id,
        given: PersonReply,
        result: Result<Vec<Effect>, EngineError>,
    ) -> Result<Vec<Effect>, EngineError> {
        let mut s = self.state();
        let effects = match result {
            Ok(effects) => {
                let took = person_line(&effects)
                    .map(|line| line.answer)
                    .filter(|answer| *answer != given);
                s.person.reply = Some((
                    id,
                    match took {
                        Some(_) => Err(refusal(PersonRefusal::Late)),
                        None => Ok(()),
                    },
                ));
                if let Some(open) = &mut s.person.open {
                    open.took = took;
                }
                if let Some(run) = s.identity.as_ref().map(|started| started.run.clone()) {
                    s.person.close(&run);
                }
                Ok(effects)
            }
            Err(EngineError::UnexpectedInput { .. }) => {
                s.person.reply = Some((id, Err(refusal(PersonRefusal::Refused))));
                Ok(Vec::new())
            }
            Err(error) => {
                s.person.reply = Some((id, Err(refusal(PersonRefusal::EngineError))));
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
                // An end names the engine's own answer of the line when it gave one (FX-ASK3).
                Update::PersonEnded(ended) => match &ended.answer {
                    None => format!("ended {}", ended.token),
                    Some(Known::Known(answer)) => {
                        format!("ended {} {}", ended.token, answer.as_str())
                    }
                    Some(Known::Unrecognized(raw)) => format!("ended {} {raw}", ended.token),
                },
                Update::PersonReply(_, result) => format!("reply {result:?}"),
                Update::Finished(_) => "finished".into(),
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
        let refused = EngineError::UnexpectedInput {
            detail: "a timeout before the end of the person line's wait".into(),
        };
        assert_eq!(
            bridge.answered(id(1), PersonReply::Timeout, Err(refused)),
            Ok(Vec::new())
        );
        assert!(bridge.asking());
        assert_eq!(
            sent(&bridge),
            [r#"reply Err((InvalidRequest, "person_answer_refused"))"#]
        );
        assert_eq!(
            bridge.answered(id(2), PersonReply::Yes, Ok(Vec::new())),
            Ok(Vec::new())
        );
        assert!(!bridge.asking());
        assert_eq!(sent(&bridge), ["reply Ok(())", "ended 1"]);
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Engine,
        );
        assert_eq!(
            bridge.answered(id(3), PersonReply::Yes, Err(EngineError::AlreadyFinished)),
            Err(EngineError::AlreadyFinished)
        );
    }

    /// The person line the engine writes for the asking open now (the test's step), with `answer`.
    fn line_of(answer: PersonReply) -> hbs_record::PersonEvent {
        hbs_record::PersonEvent {
            step: request(hbs_engine::PersonLine::Ask).step,
            text: "Is the LED green?".into(),
            answer,
            t: hbs_schema::TimeSpan {
                start: Nanos(0),
                end: Nanos(60_000_000_000),
            },
            clock: hbs_schema::ClockName::Engine,
        }
    }

    /// FX-ASK3 (C2): on a real clock an answer that reached the engine at the limit or after it
    /// is not taken: the engine writes the line `timeout`. The client's reply says the answer was
    /// late, and the end names the engine's answer; an answer the engine took as given is taken,
    /// its end without an answer. The slips: a late answer replied as taken (the app shows an
    /// answer the record does not hold), the end not naming `timeout`, an answer the line took
    /// refused.
    #[test]
    fn a_late_answer_is_refused_and_its_end_names_the_engines_answer() {
        let bridge = bridge();
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Engine,
        );
        let _ = sent(&bridge);
        let late = || {
            vec![Effect::Record(EventBody::Ask(line_of(
                PersonReply::Timeout,
            )))]
        };
        assert_eq!(
            bridge.answered(id(1), PersonReply::Yes, Ok(late())),
            Ok(late())
        );
        assert!(!bridge.asking());
        assert_eq!(
            sent(&bridge),
            [
                r#"reply Err((InvalidRequest, "person_answer_late"))"#,
                "ended 1 timeout"
            ]
        );
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Engine,
        );
        let _ = sent(&bridge);
        let taken = || vec![Effect::Record(EventBody::Ask(line_of(PersonReply::No)))];
        assert_eq!(
            bridge.answered(id(2), PersonReply::No, Ok(taken())),
            Ok(taken())
        );
        assert_eq!(sent(&bridge), ["reply Ok(())", "ended 2"]);
    }

    /// FX-ASK3 (F1): the engine ends the asking open by itself (its wait reached its limit on a
    /// real clock): the record takes its line while the asking is open, and its end names that
    /// answer. A line of another step does not end it, and a line written after the asking
    /// closed names nothing. The slips: the engine's own end told as one without an answer (the
    /// app cannot say the line's end), another line's answer taken for the asking's.
    #[test]
    fn the_engines_own_end_of_an_asking_names_its_answer() {
        let bridge = bridge();
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Engine,
        );
        let _ = sent(&bridge);
        let mut other = line_of(PersonReply::Confirmed);
        other.step.line = 9;
        bridge.recorded(&EventBody::Operator(other));
        bridge.recorded(&EventBody::Ask(line_of(PersonReply::Timeout)));
        bridge.person_closed();
        assert_eq!(sent(&bridge), ["ended 1 timeout"]);
        // Written while no asking is open: the next asking's end names nothing of it.
        bridge.recorded(&EventBody::Ask(line_of(PersonReply::Timeout)));
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Engine,
        );
        assert_eq!(sent(&bridge), ["asked 2"]);
        bridge.person_closed();
        assert_eq!(sent(&bridge), ["ended 2"]);
    }

    /// FX-ASK3 (F4 (c)): an answer taken for the run worker but not yet given to the engine when
    /// the run ends is refused as the run's end (`person_run_ended`), before the asking's end and
    /// `run.finished`; an answer after the run's end finds no asking (`no_person_asking`). The
    /// slips: the pending answer left without a reply (the client waits for it forever), replied
    /// as taken, or refused after `run.finished`.
    #[test]
    fn an_answer_pending_at_the_runs_end_is_refused_as_the_runs_end() {
        let bridge = bridge();
        bridge.ask(
            &request(hbs_engine::PersonLine::Ask),
            Nanos(0),
            hbs_schema::ClockName::Virtual,
        );
        assert_eq!(sent(&bridge), ["asked 1"]);
        assert_eq!(
            bridge.request_person(id(5), answer(1, PersonReply::Yes)),
            Ok(())
        );
        bridge.finished(control::Finished {
            target: Known::Known(control::Target::Simulated),
            run: "00000001".into(),
            exit_code: 3,
            complete: true,
            directory: "runs/x".into(),
        });
        assert_eq!(
            sent(&bridge),
            [
                r#"reply Err((InvalidRequest, "person_run_ended"))"#,
                "ended 1",
                "finished"
            ]
        );
        assert_eq!(
            bridge.request_person(id(6), answer(1, PersonReply::No)),
            Err((
                control::ErrorKind::InvalidRequest,
                "no_person_asking".into()
            ))
        );
        assert!(bridge.answer_of_open().is_none());
    }
}

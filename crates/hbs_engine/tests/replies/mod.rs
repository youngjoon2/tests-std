//! `reply_<kind>` (description document, section 11, and section 7): every variant of
//! `CallReply` on an action becomes the line's result as it is, with the detail as the host gave
//! it. `unknown` is never recorded as `failed` or `done`. An action that did not end `done` stops
//! the body.

use hbs_bench::fixtures::dut_board_a;
use hbs_catalog::fixtures::registry_std;
use hbs_engine::{CallParts, CallReply, Input, UnknownCause};
use hbs_record::{Flow, LineOutcome, Mode, ReadCause};
use hbs_schema::{Nanos, NotEvaluatedReason, Origin, Verdict};

use crate::harness::{Hooked, Twin, detail as port_detail, drive, engine, point, started};
use crate::lines::{
    In, a, assert_lines, at, checked, enter, issued, leave, not_evaluated, read_one, runnable_of,
    safe_plan, safed, span, tests_of, v, word,
};

const SET_THEN_CHECK: &str = "\
uses supply main

test Set
  main.set voltage=12V limit=2A
  expect main.output == off
";

#[test]
fn every_reply_becomes_the_line_result_as_it_is() {
    let causes = [
        UnknownCause::Deadline,
        UnknownCause::ReplyLost,
        UnknownCause::AdapterSaidUnknown,
        UnknownCause::Io,
        UnknownCause::NotUnderstood,
    ];
    let mut cases = vec![
        (CallReply::Done { values: Vec::new() }, LineOutcome::Done),
        (
            CallReply::DeviceRejected {
                detail: port_detail("rejected", None),
            },
            LineOutcome::DeviceRejected,
        ),
        (
            CallReply::Failed {
                detail: port_detail("failed", Some("over temperature")),
            },
            LineOutcome::Failed,
        ),
        (
            CallReply::AdapterRejected {
                detail: port_detail("out_of_range", Some("voltage")),
            },
            LineOutcome::AdapterRejected,
        ),
        (
            CallReply::NotSent {
                detail: port_detail("not_sent", Some("port closed")),
            },
            LineOutcome::NotSent,
        ),
    ];
    for cause in causes {
        let reply = CallReply::Unknown {
            cause,
            detail: port_detail(cause.as_str(), Some("raw")),
        };
        cases.push((reply, LineOutcome::Unknown));
    }
    let registry = registry_std();
    let dut = dut_board_a();
    for (reply, outcome) in cases {
        let plan = runnable_of(SET_THEN_CHECK, &registry, &dut);
        let mut engine = engine(plan, &registry, &dut);
        let answer = reply.clone();
        let twin = Twin::new(&registry, &dut, None).on_call(move |call: &CallParts, now: Nanos| {
            if call.member.as_str() != "set" {
                return Hooked::Twin;
            }
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: answer.clone(),
                at: point(now),
            })
        });
        let mut twin = twin;
        let ran = drive(&mut engine, started(&["main"]), &mut twin);
        let detail = match &reply {
            CallReply::Done { .. } | CallReply::Aggregate { .. } | CallReply::Session { .. } => {
                None
            }
            CallReply::DeviceRejected { detail }
            | CallReply::Failed { detail }
            | CallReply::AdapterRejected { detail }
            | CallReply::NotSent { detail }
            | CallReply::Unknown { detail, .. } => Some(detail.clone()),
        };
        let args = vec![("voltage", v(12, 0)), ("limit", a(2, 0))];
        let mut expected = vec![
            safe_plan("main", LineOutcome::Done, None),
            enter(at(3, In::Body(1)), "Set", 0),
            issued(
                at(4, In::Body(1)),
                "set",
                args,
                Some(span(0, 0)),
                outcome,
                detail,
            ),
        ];
        if outcome == LineOutcome::Done {
            expected.extend([
                read_one(
                    Some(at(5, In::Body(1))),
                    "output",
                    ReadCause::Line,
                    0,
                    word("off"),
                    Origin::SetpointReadback,
                ),
                checked(
                    at(5, In::Body(1)),
                    0,
                    word("off"),
                    Origin::SetpointReadback,
                    Verdict::Pass,
                ),
                leave(at(3, In::Body(1)), Flow::RanToEnd, 0),
            ]);
        } else {
            expected.extend([
                not_evaluated(
                    at(5, In::Body(1)),
                    Mode::Expect,
                    Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
                ),
                leave(at(3, In::Body(1)), Flow::StoppedOnError, 0),
            ]);
        }
        expected.extend(safed(0));
        assert_lines(&ran.lines, &expected, &format!("{reply:?}"));
        let verdict = if outcome == LineOutcome::Done {
            Verdict::Pass
        } else {
            Verdict::Error
        };
        assert_eq!(tests_of(&ran.lines), [(verdict, false, false)], "{reply:?}");
    }
}

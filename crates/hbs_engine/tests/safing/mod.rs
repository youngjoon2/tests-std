//! The safe plans and the end safing (description document, sections 5.1 and 5.7):
//! `end_state_<cell>` for every cell of the end-state table, `two_roles` (the reverse of the
//! order the roles were powered), and a run that goes on when its safe plan was not stored.

use hbs_bench::fixtures::{dut_board_a, dut_two_roles};
use hbs_catalog::fixtures::registry_std;
use hbs_engine::{
    CallCause, CallParts, CallReply, ExchangeOutcome, Input, Observed, SafeChannelResult,
    UnknownCause,
};
use hbs_record::{EndState, EventBody, LineOutcome, ReadCause};
use hbs_schema::{Name, Nanos, Origin};

use crate::harness::{
    Asked, Hooked, Ran, Twin, detail as port_detail, drive, engine, observed, point, started,
};
use crate::lines::{
    In, assert_lines, at, done, end_state, enter, kinds, leave, read, runnable_of, safe, safe_plan,
    span, v, value, word,
};

const OFF: &str = "uses supply main\n\ntest Off\n  main.off\n";

/// Runs `OFF` with the safe request answered by `outcome` and `channels`, and the confirm read
/// by `confirm`.
fn safed_with(
    outcome: ExchangeOutcome,
    channels: Vec<SafeChannelResult>,
    confirm: CallReply,
) -> Ran {
    let registry = registry_std();
    let dut = dut_board_a();
    let plan = runnable_of(OFF, &registry, &dut);
    let mut engine = engine(plan, &registry, &dut);
    let twin = Twin::new(&registry, &dut, None)
        .on_safe(move |role: &Name, now: Nanos| {
            Some(Input::SafeResult {
                sessions: Vec::new(),
                role: role.clone(),
                outcome: outcome.clone(),
                channels: channels.clone(),
                at: point(now),
            })
        })
        .on_call(move |call: &CallParts, now: Nanos| {
            if call.cause != CallCause::SafeConfirm {
                return Hooked::Twin;
            }
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: confirm.clone(),
                at: point(now),
            })
        });
    let mut twin = twin;
    drive(&mut engine, started(&["main"]), &mut twin)
}

fn said(commanded: Option<bool>) -> Vec<SafeChannelResult> {
    vec![SafeChannelResult {
        channel: "1".to_owned(),
        commanded,
    }]
}

fn output(value: hbs_schema::Value, origin: Origin) -> CallReply {
    CallReply::Done {
        values: vec![observed("output", value, origin, Nanos(0))],
    }
}

/// `end_state_<cell>`: the end state comes from the confirm read. A read that can be used gives
/// confirmed or failed whatever the adapter said; a read that cannot be used gives commanded
/// (unconfirmed) only when the safe request ended `done` and the adapter said it commanded the
/// channel, and unknown otherwise. Every cell writes its `safe` line, the confirm read and the
/// `end_state` line.
#[test]
fn every_cell_of_the_end_state_table() {
    let usable = [
        (
            output(word("off"), Origin::SetpointReadback),
            Some(EndState::Confirmed),
        ),
        (
            output(word("on"), Origin::SetpointReadback),
            Some(EndState::Failed),
        ),
    ];
    let unusable = [
        CallReply::Failed {
            detail: port_detail("failed", None),
        },
        CallReply::NotSent {
            detail: port_detail("not_sent", None),
        },
        CallReply::Unknown {
            cause: UnknownCause::NotUnderstood,
            detail: port_detail("not_understood", Some("{}")),
        },
        output(word("off"), Origin::Commanded),
        output(word("off"), Origin::Unknown),
        CallReply::Done { values: Vec::new() },
        output(v(12, 0), Origin::SetpointReadback),
    ];
    let reads = usable
        .into_iter()
        .chain(unusable.into_iter().map(|reply| (reply, None)));
    let safes = [
        (ExchangeOutcome::Done, said(Some(true)), true),
        (ExchangeOutcome::Done, said(Some(false)), false),
        (ExchangeOutcome::Done, said(None), false),
        (ExchangeOutcome::Done, Vec::new(), false),
        (
            ExchangeOutcome::AdapterRejected {
                detail: port_detail("rejected", None),
            },
            said(Some(true)),
            false,
        ),
        (
            ExchangeOutcome::Unknown {
                cause: UnknownCause::Io,
                detail: port_detail("io", None),
            },
            said(Some(true)),
            false,
        ),
    ];
    for (reply, judged) in reads {
        for (outcome, channels, commanded) in safes.clone() {
            let ran = safed_with(outcome.clone(), channels.clone(), reply.clone());
            let state = judged.unwrap_or(if commanded {
                EndState::Commanded
            } else {
                EndState::Unknown
            });
            let (line_outcome, safe_detail) = match &outcome {
                ExchangeOutcome::Done => (LineOutcome::Done, None),
                ExchangeOutcome::AdapterRejected { detail } => {
                    (LineOutcome::AdapterRejected, Some(detail.clone()))
                }
                ExchangeOutcome::NotSent { detail } => (LineOutcome::NotSent, Some(detail.clone())),
                ExchangeOutcome::Unknown { detail, .. } => {
                    (LineOutcome::Unknown, Some(detail.clone()))
                }
            };
            let said_channels: Vec<(&str, Option<bool>)> = channels
                .iter()
                .map(|channel| (channel.channel.as_str(), channel.commanded))
                .collect();
            let (read_outcome, values, read_detail) = match &reply {
                CallReply::Done { values } => (
                    LineOutcome::Done,
                    values
                        .iter()
                        .map(|seen: &Observed| value("output", seen.value.clone(), seen.origin, 0))
                        .collect(),
                    None,
                ),
                CallReply::Failed { detail } => {
                    (LineOutcome::Failed, Vec::new(), Some(detail.clone()))
                }
                CallReply::NotSent { detail } => {
                    (LineOutcome::NotSent, Vec::new(), Some(detail.clone()))
                }
                CallReply::Unknown { detail, .. } => {
                    (LineOutcome::Unknown, Vec::new(), Some(detail.clone()))
                }
                other => panic!("no such case: {other:?}"),
            };
            let expected = vec![
                safe_plan("main", LineOutcome::Done, None),
                enter(at(3, In::Body(1)), "Off", 0),
                done(at(4, In::Body(1)), "off", Vec::new(), 0),
                leave(at(3, In::Body(1)), hbs_record::Flow::RanToEnd, 0),
                safe(
                    "main",
                    Some(span(0, 0)),
                    line_outcome,
                    said_channels,
                    safe_detail,
                ),
                read(
                    None,
                    "output",
                    ReadCause::SafeConfirm,
                    Some(span(0, 0)),
                    read_outcome,
                    values,
                    read_detail,
                ),
                end_state("main", state),
            ];
            let what = format!("{reply:?} after {outcome:?} {channels:?}");
            assert_lines(&ran.lines, &expected, &what);
        }
    }
}

const TWO_ON: &str = "\
uses supply main
uses supply aux

test Two supplies
  main.set voltage=12V limit=2A
  main.on
  aux.set voltage=5V limit=1A
  aux.on
";

const MAIN_ON: &str = "\
uses supply main
uses supply aux

test One supply
  main.set voltage=12V limit=2A
  main.on
";

fn two_roles(text: &str, opened: &[&str], on_fails: bool) -> Ran {
    let registry = registry_std();
    let dut = dut_two_roles();
    let plan = runnable_of(text, &registry, &dut);
    let mut engine = engine(plan, &registry, &dut);
    let twin = Twin::new(&registry, &dut, None).on_call(move |call: &CallParts, now: Nanos| {
        if on_fails && call.member.as_str() == "on" {
            return Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Failed {
                    detail: port_detail("failed", None),
                },
                at: point(now),
            });
        }
        Hooked::Twin
    });
    let mut twin = twin;
    drive(&mut engine, started(opened), &mut twin)
}

/// The safe requests and the safe-plan stores of a run, by role, in order.
fn safes(ran: &Ran) -> (Vec<&str>, Vec<&str>) {
    let mut stores = Vec::new();
    let mut safes = Vec::new();
    for asked in &ran.asked {
        match asked {
            Asked::Store(role, _, _) => stores.push(role.as_str()),
            Asked::Safe(role) => safes.push(role.as_str()),
            _ => {}
        }
    }
    (stores, safes)
}

/// `two_roles`: the safe plans are stored in open order; at the end the role powered last is
/// made safe first; each role gets its safe line, its confirm read and its end state, in that
/// order.
#[test]
fn two_roles_are_made_safe_in_the_reverse_order_of_power() {
    let ran = two_roles(TWO_ON, &["main", "aux"], false);
    assert_eq!(safes(&ran), (vec!["main", "aux"], vec!["aux", "main"]));
    let end: Vec<(&str, &str)> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Safe(safe) => Some(("safe", safe.role.as_str())),
            EventBody::Read(read) if read.cause == ReadCause::SafeConfirm => {
                Some(("read", read.role.as_str()))
            }
            EventBody::EndState(end) => Some(("end_state", end.role.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        end,
        [
            ("safe", "aux"),
            ("read", "aux"),
            ("end_state", "aux"),
            ("safe", "main"),
            ("read", "main"),
            ("end_state", "main"),
        ]
    );
    assert_eq!(
        kinds(&ran.lines)[..2],
        ["safe_plan", "safe_plan"],
        "the safe plans come first"
    );
}

/// A role an `energize` call was made for comes first, whatever the open order; the other
/// roles follow in open order. An `energize` call counts once it was made, whatever its answer
/// (section 15, 16).
#[test]
fn the_powered_roles_come_first_then_the_open_order() {
    let ran = two_roles(MAIN_ON, &["aux", "main"], false);
    assert_eq!(safes(&ran), (vec!["aux", "main"], vec!["main", "aux"]));
    let ran = two_roles(MAIN_ON, &["aux", "main"], true);
    assert_eq!(safes(&ran), (vec!["aux", "main"], vec!["main", "aux"]));
    let none_on = "uses supply main\nuses supply aux\n\ntest None\n  main.off\n";
    let ran = two_roles(none_on, &["aux", "main"], false);
    assert_eq!(safes(&ran), (vec!["aux", "main"], vec!["aux", "main"]));
}

/// A safe plan that was not stored is recorded with its result and the run goes on (section 15,
/// 9).
#[test]
fn the_run_goes_on_when_the_safe_plan_was_not_stored() {
    let registry = registry_std();
    let dut = dut_board_a();
    let plan = runnable_of(OFF, &registry, &dut);
    let mut engine = engine(plan, &registry, &dut);
    let mut twin = Twin::new(&registry, &dut, None).on_store(|role: &Name, _| {
        Some(Input::SafePlanResult {
            role: role.clone(),
            revision: 1,
            outcome: ExchangeOutcome::AdapterRejected {
                detail: port_detail("unsupported", Some("no safe plans")),
            },
        })
    });
    let ran = drive(&mut engine, started(&["main"]), &mut twin);
    assert_eq!(
        ran.lines[0],
        safe_plan(
            "main",
            LineOutcome::AdapterRejected,
            Some(port_detail("unsupported", Some("no safe plans")))
        )
    );
    assert_eq!(ran.members(), ["off", "output"]);
    assert_eq!(
        *ran.lines.last().unwrap(),
        end_state("main", EndState::Confirmed)
    );
}

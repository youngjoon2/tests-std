//! Contract change P3-C1 (ADR 0061; `hbs_sim.md`, "P3-C1"): the twin's session and aggregate
//! calls before package P3-N2 gives them bodies, and the hand timeline checked against the rules
//! it was written from (fixtures rule 8: two hand forms of one thing are compared early).

use hbs_schema::fixtures::name;
use hbs_schema::{Nanos, UnitTable, Value};
use hbs_sim::World;
use hbs_sim::session::{SessionError, SessionHandle, TwinBasis};

const TIMELINE: &str = include_str!("../../../../fixtures/s15/session/twin/session.timeline");

/// Every session and aggregate call answers `NotInThisStage`. Catches a skeleton that answers a
/// made-up state or value; package P3-N2 replaces this test with the cases of the timeline.
#[test]
fn the_session_calls_are_skeletons() {
    let mut world = match World::new(&[], None, &UnitTable::product()) {
        Ok(world) => world,
        Err(error) => panic!("an empty world: {error:?}"),
    };
    let args = [(name("id"), Value::Int(256))];
    let skeleton = Err(SessionError::NotInThisStage);
    assert_eq!(
        world.session_start(&name("bus"), &name("periodic"), &args),
        skeleton
    );
    assert_eq!(world.session_update(SessionHandle(1), &args), skeleton);
    assert_eq!(world.session_read(SessionHandle(1)), skeleton);
    assert_eq!(world.session_stop(SessionHandle(1)), skeleton);
    assert_eq!(
        world.aggregate(&name("bus"), &name("rate"), &args),
        Err(SessionError::NotInThisStage)
    );
    let basis = TwinBasis {
        samples: 0,
        lost: 0,
        from: Nanos(0),
        to: Nanos(0),
    };
    assert_eq!(basis.lost, 0);
}

/// One case of the timeline: its lines in order, as cells.
fn cases() -> Vec<(String, Vec<Vec<String>>)> {
    let mut lines = TIMELINE.lines();
    assert_eq!(lines.next(), Some("hbs-session-twin 1"));
    let mut cases: Vec<(String, Vec<Vec<String>>)> = Vec::new();
    for line in lines.filter(|line| !line.starts_with('#')) {
        let cells: Vec<String> = line.split('|').map(str::to_owned).collect();
        if cells[0] == "case" {
            cases.push((cells[1].clone(), Vec::new()));
        } else {
            let Some((_, rows)) = cases.last_mut() else {
                panic!("a line before the first case: {line}");
            };
            rows.push(cells);
        }
    }
    cases
}

fn number(text: &str) -> u64 {
    text.parse()
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// The value of the `name=value` cell `key` of a line.
fn value<'a>(cells: &'a [String], key: &str) -> Option<&'a str> {
    cells
        .iter()
        .find_map(|cell| cell.strip_prefix(key)?.strip_prefix('='))
}

/// A duration cell in ns (`10ms`, `1s`).
fn nanos(text: &str) -> u64 {
    if let Some(ms) = text.strip_suffix("ms") {
        number(ms) * 1_000_000
    } else if let Some(s) = text.strip_suffix('s') {
        number(s) * 1_000_000_000
    } else {
        panic!("a duration: {text}")
    }
}

/// The timeline keeps its own rules: every line follows the one before in time; a session's
/// `sent` is the number of its ticks (events) before the call; and an aggregate's basis and
/// fields are those of the events listed before it whose `id` is the call's, over
/// [max(0, at - window), at]: `count` is their number and `max_gap` the longest time between the
/// window's start, the events and its end. Catches a hand number counted otherwise than the rule
/// the contract writes, which package P3-N2 would then have to follow.
#[test]
fn the_hand_timeline_keeps_its_rules() {
    let cases = cases();
    assert_eq!(cases.len(), 6);
    for (case, rows) in &cases {
        let mut now = 0;
        let mut events: Vec<(u64, Option<String>)> = Vec::new();
        let mut last_call: Option<&Vec<String>> = None;
        for row in rows {
            match row[0].as_str() {
                "call" => {
                    let at = number(&row[1]);
                    assert!(at >= now, "{case}: {row:?}");
                    now = at;
                    last_call = Some(row);
                }
                "event" => {
                    let at = number(&row[1]);
                    assert!(at >= now, "{case}: {row:?}");
                    events.push((at, value(row, "id").map(str::to_owned)));
                }
                "answer" => {
                    let Some(call) = last_call else {
                        panic!("{case}: an answer before a call");
                    };
                    if let Some(sent) = value(row, "sent") {
                        let ticks = events.iter().filter(|(at, _)| *at <= now).count();
                        assert_eq!(number(sent), ticks as u64, "{case}: {row:?}");
                    }
                    if let Some(basis) = value(row, "basis") {
                        let parts: Vec<u64> = basis.split(',').map(number).collect();
                        let [samples, lost, from, to] = parts.as_slice() else {
                            panic!("{case}: {basis}");
                        };
                        let window = nanos(value(call, "window").unwrap_or_default());
                        let id = value(call, "id").map(str::to_owned);
                        assert_eq!((*lost, *from, *to), (0, now.saturating_sub(window), now));
                        let mut times: Vec<u64> = events
                            .iter()
                            .filter(|(at, item)| *item == id && *at >= *from && *at <= *to)
                            .map(|(at, _)| *at)
                            .collect();
                        assert_eq!(*samples, times.len() as u64, "{case}: {row:?}");
                        assert_eq!(value(row, "count").map(number), Some(*samples));
                        times.insert(0, *from);
                        times.push(*to);
                        let gap = times.windows(2).map(|pair| pair[1] - pair[0]).max();
                        assert_eq!(
                            value(row, "max_gap").map(nanos),
                            gap,
                            "{case}: {row:?}"
                        );
                    }
                }
                other => panic!("{case}: no line `{other}`"),
            }
        }
    }
}

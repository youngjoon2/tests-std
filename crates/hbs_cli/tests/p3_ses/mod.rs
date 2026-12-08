//! Package P3-SES (ADR 0061): tests that start sessions run through the real `hbs.exe` and
//! simulator. The hand project is `fixtures/s15/session/run`, on the hand type `rig.bus@1` of
//! `fixtures/s15/session/pack`. Each run is awaited to its exit.

use hbs_record::version7::SessionWord;
use hbs_record::{EventBody, LineOutcome, ResourceOp, ResourceOutcome};
use hbs_schema::Verdict;

use crate::p3_agg::{Ran, prepared, run_of};
use crate::support::{self, supervised};

const FILES: [&str; 2] = ["tests/sessions.hbt", "duts/rig.dut.toml"];

/// The lines of the sessions, in record order: what was done, how it ended, the state after it and
/// whether the engine did it.
fn sessions(ran: &Ran) -> Vec<(ResourceOp, ResourceOutcome, Option<SessionWord>, bool)> {
    ran.lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Resource(line) => {
                let state = line.session.as_ref()?.state;
                Some((line.op, line.outcome, state, line.engine_release))
            }
            _ => None,
        })
        .collect()
}

/// The sessions each stored plan stops, and whether the plan was stored.
fn plans(ran: &Ran) -> Vec<(Vec<&str>, bool)> {
    ran.lines
        .iter()
        .filter_map(|line| match line {
            EventBody::SafePlan(stored) => {
                let entries = stored.plan.iter();
                let named = entries.filter_map(|entry| entry.session_id.as_deref());
                Some((named.collect(), stored.outcome == LineOutcome::Done))
            }
            _ => None,
        })
        .collect()
}

/// A session started, changed, read and stopped; one that ends by itself and is waited for; and
/// two the test leaves running, which the engine stops, newest first. Each run passes with its
/// exit code and leaves no session end. Catches a start sent before its plan was stored, a plan
/// that keeps a session that ended, an end the engine does not learn (the wait would time out),
/// and a session left running.
#[test]
fn sessions_run_in_the_simulator() {
    if supervised("p3_ses::sessions_run_in_the_simulator") {
        return;
    }
    use ResourceOp::{Ended, Start, Stop, Update};
    use SessionWord::{Finished, Running, Stopped};
    let case = support::case_folder();
    let pack = "fixtures/s15/session/pack";
    let (hbs, project) = prepared(&case, "fixtures/s15/session/run", pack);
    let done = |op, state, engine| (op, ResourceOutcome::Done, Some(state), engine);
    let runs = [
        (
            "Started, changed, read and stopped",
            5,
            vec![
                done(Start, Running, false),
                done(Update, Running, false),
                done(Stop, Stopped, false),
            ],
            vec![vec![], vec!["r1"], vec![]],
        ),
        (
            "Ends by itself",
            1,
            vec![
                done(Start, Running, false),
                done(Ended, Finished, false),
                done(Stop, Finished, false),
            ],
            vec![vec![], vec!["r1"], vec![]],
        ),
        (
            "Left running",
            1,
            vec![
                done(Start, Running, false),
                done(Start, Running, false),
                done(Stop, Stopped, true),
                done(Stop, Stopped, true),
            ],
            vec![vec![], vec!["r1"], vec!["r2", "r1"], vec!["r1"], vec![]],
        ),
    ];
    for (place, (title, checks, lines, stored)) in (1..).zip(runs) {
        let ran = run_of(&hbs, &project, FILES, title, place);
        assert_eq!(ran.code, Some(0), "{title}: {}", ran.out);
        let verdicts: Vec<Verdict> = ran.verdicts().iter().map(|line| line.verdict).collect();
        assert_eq!(verdicts, vec![Verdict::Pass; checks], "{title}");
        assert_eq!(sessions(&ran), lines, "{title}");
        let stored: Vec<_> = stored.into_iter().map(|named| (named, true)).collect();
        assert_eq!(plans(&ran), stored, "{title}");
        assert!(!ran.out.contains("세션 끝"), "{title}: {}", ran.out);
    }
}

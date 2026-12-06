//! Fix round 1, G6 and G8: `set_breakpoint` is F9's model work on the file's document and its
//! `stops_at` is where the breakpoint list says the run stops; `set_breakpoint` and `replay_plan`
//! are judged by F9's and the debug key's own judgments with the file's tab active, so they give
//! the commands' reasons in the same state.
use super::{facts, hand, same_reason, settled};
use crate::aic_p::{LIMITS, Operated, operated, script};
use gpui::TestAppContext;
use hbs_workspace::BreakpointTarget;

fn supervised(name: &str) -> bool {
    hbs_testkit::supervise(name, LIMITS) == hbs_testkit::Role::Supervisor
}

/// The breakpoint list's row of welcome.hbt's 0-based row `row`, as the run panel holds it.
fn listed(o: &Operated, row: usize) -> Option<BreakpointTarget> {
    o.h.read(|a, cx| {
        let list = a.run_panel().unwrap().read(cx).breakpoints();
        list.read(cx)
            .rows()
            .iter()
            .find(|r| r.row == Some(row))
            .map(|r| r.target.clone())
    })
}

/// welcome.hbt in its source tab: `set_breakpoint` on line 3 sets the breakpoint F9 sets (the
/// document's set holds it, the breakpoint list shows it) and answers the line the list says the
/// run stops at; asking it on again changes nothing; off clears it and answers `null`, and the
/// list has no row of it. Catches a breakpoint set without F9's model work, a `stops_at` that is
/// not the list's, a second `on` that clears it, and a clear answered with a line.
#[gpui::test]
async fn a_breakpoint_stops_where_the_list_says(cx: &mut TestAppContext) {
    if supervised("aic_f::breakpoints::a_breakpoint_stops_where_the_list_says") {
        return;
    }
    let mut o = operated(cx, "aic-f-breakpoint", b"language = 'ko'\n", None).await;
    o.h.main_window().draw();
    o.h.settle();
    o.send(&hand(
        "c-breakpoint",
        &[("N", "2"), ("LINE", "3"), ("ON", "true")],
    ));
    let outcome = settled(&mut o, 1, true).await.unwrap();
    o.h.main_window().draw();
    o.h.settle();
    let target = listed(&o, 2).expect("the list's row of line 3");
    let at = match target {
        BreakpointTarget::Here => "3".to_owned(),
        BreakpointTarget::Moved { row } => (row + 1).to_string(),
        other => panic!("a breakpoint on a wait line stops: {other:?}"),
    };
    assert_eq!(
        facts(&outcome),
        hand("f-stops", &[("LINE", "3"), ("AT", &at)])
    );
    // On again: nothing changes.
    o.send(&hand(
        "c-breakpoint",
        &[("N", "3"), ("LINE", "3"), ("ON", "true")],
    ));
    let outcome = settled(&mut o, 2, true).await.unwrap();
    assert_eq!(
        facts(&outcome),
        hand("f-stops", &[("LINE", "3"), ("AT", &at)])
    );
    // Off: cleared.
    o.send(&hand(
        "c-breakpoint",
        &[("N", "4"), ("LINE", "3"), ("ON", "false")],
    ));
    let outcome = settled(&mut o, 3, true).await.unwrap();
    assert_eq!(
        facts(&outcome),
        hand("f-stops", &[("LINE", "3"), ("AT", "null")])
    );
    o.h.main_window().draw();
    o.h.settle();
    assert_eq!(
        listed(&o, 2),
        None,
        "the list holds no breakpoint of line 3"
    );
    o.finish();
}

/// G8: with welcome.hbt's tab showing its steps view, F9 has no source test tab and
/// `set_breakpoint` of that file gives F9's reason; while a run that is no debug run is in
/// progress, `디버그: 계획 재생` on welcome.hbt's tab cannot open a replay and `replay_plan` of it
/// gives that command's reason. Catches an operation judged without the tab the command is judged with.
#[gpui::test]
async fn breakpoints_and_replays_are_judged_as_their_keys(cx: &mut TestAppContext) {
    if supervised("aic_f::breakpoints::breakpoints_and_replays_are_judged_as_their_keys") {
        return;
    }
    let engine = script("held-run.script");
    let mut o = operated(cx, "aic-f-keys", b"language = 'ko'\n", Some(&engine)).await;
    super::command(&mut o, hbstudio::COMMAND_VIEW_STEPS).unwrap();
    same_reason(
        &mut o,
        1,
        &hand("s-breakpoint", &[("N", "10")]),
        hbs_shell::DEBUG_COMMANDS[2].1,
    )
    .await;
    super::command(&mut o, hbstudio::COMMAND_VIEW_SOURCE).unwrap();
    o.send(&hand("c-start-welcome", &[]));
    let outcome = settled(&mut o, 2, true).await;
    assert!(
        matches!(
            outcome,
            Some(hbs_assist::operate::Outcome::Performed { .. })
        ),
        "{outcome:?}"
    );
    same_reason(
        &mut o,
        3,
        &hand("s-replay", &[("N", "11")]),
        // Package UXR-RUN (contract change UXR-C2): the replay's judgment is its own command's.
        "hbstudio.debug.plan_replay",
    )
    .await;
    o.send(&hand("c-stop", &[]));
    settled(&mut o, 4, false).await;
    o.leave();
}

//! `look.operate` (ACC-7.9): a look operation's facts are the screen's snapshots.
use super::{lines, masked_eq, operated, reference};
use gpui::TestAppContext;
use hbs_assist::operate::{Approval, CardState, Outcome};

/// The tool list is the operation table's (the server's), and `get_state` answers with the
/// facts the status bar, the tabs and the panels show: the hand bytes of `look.operate`
/// (project `example`, the tab `welcome.hbt` active and saved, the DUT profile `board`, no
/// bench, the simulation, the bench disconnected, no run, approval on, turn 1). The card is
/// checked, performed without approval and ends performed. Catches a fact made of other state
/// than the screen's (a tab left out or another's path, a choice's file name with its double
/// extension, a bench word of another axis), a look card that waits for approval, and an answer
/// that is not the app's bytes.
#[gpui::test]
async fn the_state_is_what_the_screen_shows(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::look::the_state_is_what_the_screen_shows",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(cx, "aic-p-look", b"language = 'ko'\n", None).await;
    let look = reference("look.operate");
    let agent = lines(&look, "a> ");
    let answers = lines(&look, "a< ");
    // The tool list (the server's), then the look operation.
    o.server.write(format!("{}\n", agent[2]).as_bytes());
    let listed = super::next_line(&mut o.server);
    assert!(masked_eq(answers[1], &listed), "{listed}");
    o.server.write(format!("{}\n", agent[3]).as_bytes());
    let (outcome, answered) = o.ended(1).await;
    assert!(
        matches!(
            outcome,
            Outcome::Performed {
                approval: Approval::None,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(masked_eq(answers[2], &answered), "{answered}");
    assert!(matches!(o.card(1), Some(CardState::Ended(_))));
    o.finish();
}

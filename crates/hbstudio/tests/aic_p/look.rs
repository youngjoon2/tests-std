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
    // The conversation panel draws the real model's ended card: its state line `수행함` with
    // its icon (judgment 5, AIC-V), the panel brought forward as the palette's show does.
    let selector: &'static str = Box::leak(
        format!("status:{}:수행함", hbs_ui::icons::Icon::Info.file_name()).into_boxed_str(),
    );
    let shell = o.h.read(|a, _| a.shell().unwrap());
    o.h.main_window()
        .update(|w, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel("hbstudio.panel.conversation", true, w, cx)
            })
        })
        .unwrap();
    o.h.settle();
    let mut main = o.h.main_window();
    main.draw();
    assert!(
        main.cx.debug_bounds(selector).is_some(),
        "no drawn {selector}"
    );
    drop(main);
    o.finish();
}

/// Judgment 5, AIC-S: a value of setting 11 that is not a boolean is the settings item's
/// problem in the status bar, and the setting is off: a change card waits for the person's
/// answer. Catches an invalid value taken as on, and one left out of the status bar.
#[gpui::test]
async fn an_invalid_setting_11_is_in_the_status_bar_and_is_off(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::look::an_invalid_setting_11_is_in_the_status_bar_and_is_off",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(
        cx,
        "aic-p-setting",
        b"language = 'ko'\nagent_operations_without_approval = \"yes\"\n",
        None,
    )
    .await;
    let line = o.h.status().settings;
    assert!(
        line.as_ref()
            .is_some_and(|l| l.kind == hbstudio::StatusKind::SettingsInvalid),
        "{line:?}"
    );
    let refused = reference("refused.operate");
    o.send(super::tool_calls(&refused)[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(1, hbs_assist::operate::CardAnswer::Refuse);
    o.ended(1).await;
    o.finish();
}

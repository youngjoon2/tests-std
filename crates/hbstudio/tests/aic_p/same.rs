//! Criterion 8 of `plan.md` AIC-P and ACC-7.16's discovery: an operation and the person's command
//! give the same reason in the same state, and the operations change the screen as the commands
//! do. The person's command runs as the palette runs it (`Shell::run_command`).
use super::{Operated, hand, operated, operated_with, script};
use gpui::TestAppContext;
use hbs_assist::operate::{CardAnswer, CardState, Outcome};
use hbs_station::{SessionState, StationEvent};
use std::path::{Path, PathBuf};

/// The command `id` as the person runs it in the main window.
fn command(o: &mut Operated, id: &str) -> Result<(), hbs_shell::ShellError> {
    let shell = o.h.read(|a, _| a.shell().unwrap());
    let result =
        o.h.main_window()
            .update(|w, cx| shell.update(cx, |s, cx| s.run_command(id, w, cx)));
    o.h.settle();
    result
}

/// The card `card` once it no longer checks: ended, or waiting for the person's answer, which
/// it gets when `allow`.
async fn settled(o: &mut Operated, card: u64, allow: bool) -> Option<(Outcome, String)> {
    o.until(card, |s| {
        matches!(s, CardState::AwaitingApproval | CardState::Ended(_))
    })
    .await;
    if matches!(o.card(card), Some(CardState::AwaitingApproval)) {
        if !allow {
            return None;
        }
        o.answer(card, CardAnswer::Allow);
    }
    Some(o.ended(card).await)
}

/// The open folder's root.
fn root(o: &Operated) -> Option<PathBuf> {
    o.h.read(|a, cx| match &*a.models().project().read(cx).state() {
        hbs_workspace::ProjectState::Ready(snapshot) => Some(snapshot.root().to_path_buf()),
        hbs_workspace::ProjectState::Scanning { root, .. }
        | hbs_workspace::ProjectState::Failed { root, .. } => Some(root.to_path_buf()),
        hbs_workspace::ProjectState::NoFolder => None,
    })
}

/// In the state the app opens in (no run, no bench session), each operation whose command is
/// off is unavailable with the command's own reason: the run panel's stop, the debug key's
/// pause, the bench panel's close (its connect and preflight are on here, for both: one
/// function, `BenchAction::unavailable`). (The continue key with a test tab
/// active starts a new plan replay, `replay_plan`'s work; `debug_control` acts only on a run or
/// the panel's replay, so the two are not judged in the same state.) Catches an operation
/// judged by a judgment of its own (another reason, or available while its command is off).
#[gpui::test]
async fn the_operations_give_their_commands_reasons(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::same::the_operations_give_their_commands_reasons",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(cx, "aic-p-same", b"language = 'ko'\n", None).await;
    let cases = [
        ("c8-stop", hbs_shell::RUN_STOP),
        ("c8-pause", hbs_shell::DEBUG_COMMANDS[1].1),
        ("c8-close", hbstudio::COMMAND_BENCH_CLOSE),
    ];
    for (card, (line, id)) in (1..).zip(cases) {
        o.send(&hand(line, &[]));
        let outcome = settled(&mut o, card, false).await;
        let Some((Outcome::Unavailable { reason, .. }, _)) = outcome else {
            panic!("{line}: {outcome:?}");
        };
        let refused = command(&mut o, id);
        let Err(hbs_shell::ShellError::Unavailable {
            reason: line_of, ..
        }) = refused
        else {
            panic!("{id}: {refused:?}");
        };
        assert_eq!(
            reason.ko,
            line_of.text_in(hbs_ui::UiLanguage::Korean),
            "{line} and {id}"
        );
    }
    o.finish();
}

/// The operations change the screen as the person's commands do: `open_document` opens and
/// activates the file's tab, `choose_dut` makes the profile the workspace's DUT, `open_folder`
/// of a recent folder opens it, and `list_records` gives the results panel's history (none
/// here). Catches an operation that answers performed and leaves the screen as it was, or
/// changes another part of it.
#[gpui::test]
async fn the_operations_change_the_screen_as_the_commands_do(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::same::the_operations_change_the_screen_as_the_commands_do",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let other: &[u8] = b"schema = 1\nname = \"other\"\n";
    let mut o = operated_with(
        cx,
        "aic-p-screen",
        b"language = 'ko'\n",
        None,
        &[("other.dut.toml", other)],
        None,
    )
    .await;
    // open_document: the tab of board.dut.toml opens and is the active one.
    o.send(&hand("c8-open-board", &[]));
    let outcome = settled(&mut o, 1, true).await;
    assert!(
        matches!(outcome, Some((Outcome::Performed { .. }, _))),
        "{outcome:?}"
    );
    let active = o.h.read(|a, cx| {
        let shell = a.shell().unwrap().read(cx);
        let active = shell.active_tab();
        shell
            .tabs()
            .iter()
            .find(|t| Some(&t.id) == active.as_ref())
            .map(|t| t.title.to_string())
    });
    assert_eq!(active.as_deref(), Some("board.dut.toml"));
    // choose_dut: the workspace's DUT is the project's other.dut.toml.
    o.send(&hand("c8-pick-other", &[]));
    let outcome = settled(&mut o, 2, true).await;
    assert!(
        matches!(outcome, Some((Outcome::Performed { .. }, _))),
        "{outcome:?}"
    );
    let dut =
        o.h.read(|a, cx| a.models().context().read(cx).snapshot().dut.clone());
    assert_eq!(
        dut.as_deref(),
        Some(o.project.join("other.dut.toml").as_path())
    );
    // open_folder: the person opened another folder; the operation opens the recent one.
    let elsewhere = o.scratch.root().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    o.h.update(|a, cx| a.open_folder(&elsewhere, cx)).unwrap();
    o.h.settle();
    assert_eq!(root(&o).as_deref(), Some(elsewhere.as_path()));
    let project = o.project.display().to_string();
    o.send(&hand("c8-open-project", &[("PROJECT", &project)]));
    let outcome = settled(&mut o, 3, true).await;
    assert!(
        matches!(outcome, Some((Outcome::Performed { .. }, _))),
        "{outcome:?}"
    );
    assert_eq!(root(&o).as_deref(), Some(Path::new(&o.project)));
    // list_records: the results panel's history, which holds no run.
    o.send(&hand("c8-records", &[]));
    let (outcome, answered) = settled(&mut o, 4, true).await.unwrap();
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    assert!(answered.contains(&hand("f-total-zero", &[])), "{answered}");
    o.finish();
}

/// ACC-7.16: `bench_discover` runs the bench panel's discovery for the driver and transport it
/// names and answers how many it found, and nothing of what it found (no address, no
/// identity). Catches a discovery answered with its addresses or serials, and a count of
/// another discovery.
#[gpui::test]
async fn a_discovery_answers_only_how_many_it_found(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::same::a_discovery_answers_only_how_many_it_found",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = script("discover.script");
    let mut o = operated_with(
        cx,
        "aic-p-discover",
        b"language = 'ko'\n",
        Some(&engine),
        &[
            (
                "hbstudio.toml",
                include_bytes!("../../../../fixtures/s3/demo/hbstudio.toml"),
            ),
            (
                ".hbstudio/packs/demo/pack.toml",
                include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/pack.toml"),
            ),
            (
                ".hbstudio/packs/demo/fan.driver.toml",
                include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml"),
            ),
            (
                ".hbstudio/packs/demo/types/fan.type.toml",
                include_bytes!(
                    "../../../../fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml"
                ),
            ),
            (
                ".hbstudio/packs/demo/commands/fan.hbt",
                include_bytes!(
                    "../../../../fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt"
                ),
            ),
        ],
        Some(include_bytes!(
            "../../../../fixtures/s3/demo/store/trust.json"
        )),
    )
    .await;
    let station = o.h.read(|a, _| a.models().station().unwrap().clone());
    station
        .update(&mut o.h.cx, |s, cx| s.start_session(cx))
        .unwrap();
    station
        .condition::<StationEvent>(&o.h.cx, |s, _| s.snapshot().session == SessionState::Ready)
        .await;
    o.send(&hand("c-discover", &[]));
    let (outcome, answered) = settled(&mut o, 1, true).await.unwrap();
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    assert!(answered.contains(&hand("f-found-two", &[])), "{answered}");
    assert!(!answered.contains("EXAMPLE"), "{answered}");
    o.leave();
}

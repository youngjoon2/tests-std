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

/// Fix round 4's F6, F12 and C4 (contract 59, 4.1): an operation whose arguments or state make it
/// unavailable ends `쓸 수 없음(이유)` while it is checked, before any approval is asked (setting
/// 11 is off, so a card that asked would wait): a profile the project does not hold, a setting
/// value the settings window refuses, a bench run with the simulation target, an export of a
/// file that is no test (`hbstudio.test.export`'s reason), and a simulation whose DUT profile
/// has unsaved edits (the run saves nothing for the person). Catches a card that waits for the
/// person's [허용] and only then says the operation cannot be done, and a run input saved for
/// the person.
#[gpui::test]
async fn unavailable_arguments_end_before_any_approval(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::same::unavailable_arguments_end_before_any_approval",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(cx, "aic-p-before", b"language = 'ko'\n", None).await;
    for (card, line, reason) in [
        (1, "c6-pick-missing", "프로젝트에 없는 DUT 프로필 missing"),
        (3, "c6-bench-run", "대상 · 시뮬레이션 실행"),
        (4, "c6-export-profile", "이 탭에 해당 보기가 없음"),
    ] {
        o.send(&hand(line, &[]));
        let outcome = settled(&mut o, card, false).await;
        let Some((Outcome::Unavailable { reason: got, .. }, _)) = outcome else {
            panic!("{line}: {outcome:?}");
        };
        assert_eq!(got.ko, reason, "{line}");
        if card == 1 {
            // Card 2: the settings window's refusal of the value, before any approval.
            o.send(&hand("c6-setting-bad", &[]));
            let outcome = settled(&mut o, 2, false).await;
            assert!(
                matches!(outcome, Some((Outcome::Unavailable { .. }, _))),
                "{outcome:?}"
            );
        }
    }
    // C4: the DUT profile has unsaved edits; the run is not available and nothing is saved.
    let board = o.project.join("board.dut.toml");
    o.h.update(|a, cx| a.open_document(&board, hbs_workspace::NavTarget::Start, cx));
    o.h.settle();
    let docs = o.h.read(|a, _| a.models().documents().clone());
    let id = docs.read_with(&o.h.cx, |d, _| {
        d.ids()
            .into_iter()
            .find(|id| d.snapshot(*id).is_some_and(|s| *s.path == *board))
            .unwrap()
    });
    docs.update(&mut o.h.cx, |d, cx| {
        let revision = d.snapshot(id).unwrap().revision;
        d.edit(
            id,
            revision,
            &[hbs_text::Patch {
                range: hbs_text::ByteRange { start: 0, end: 0 },
                text: "# edited\n".into(),
            }],
            hbs_workspace::EditMerge::NewStep,
            cx,
        )
    })
    .unwrap();
    o.h.settle();
    let saved = std::fs::read(&board).unwrap();
    o.send(&hand("c6-start-sim", &[]));
    let outcome = settled(&mut o, 5, false).await;
    let Some((Outcome::Unavailable { reason, .. }, _)) = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(reason.ko, "저장 안 된 편집 board.dut.toml");
    assert_eq!(std::fs::read(&board).unwrap(), saved, "nothing saved");
    o.finish();
}

/// Fix round 4's F2: `list_records` gives what the results panel shows of a recorded run: its
/// exit code and whether it is complete, never `null` for a record that holds them. The run is
/// the installed engine's simulation (the simulator twin, no device). Catches the exit code and
/// the completeness left out (`null`) of a recorded run.
#[gpui::test]
async fn a_recorded_run_is_listed_with_its_exit_and_completeness(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::same::a_recorded_run_is_listed_with_its_exit_and_completeness",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let mut o = operated(cx, "aic-p-records", b"language = 'ko'\n", None).await;
    let allowed = super::reference("allowed-simulation.operate");
    o.send(super::tool_calls(&allowed)[0]);
    let outcome = settled(&mut o, 1, true).await;
    assert!(
        matches!(outcome, Some((Outcome::Performed { .. }, _))),
        "{outcome:?}"
    );
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        let s = r.snapshot();
        s.current
            .as_ref()
            .is_some_and(|run| run.phase == hbs_runs::Phase::Ended)
            && matches!(&s.history, hbs_runs::HistoryState::Ready(entries) if !entries.is_empty())
    })
    .await;
    o.send(&hand("c2-records", &[]));
    let (outcome, answered) = settled(&mut o, 2, true).await.unwrap();
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    assert!(answered.contains(&hand("f-recorded", &[])), "{answered}");
    o.leave();
}

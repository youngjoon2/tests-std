//! Acceptance 1 and 2: the facts of the operations AIC-F closed are the values the screen shows in
//! the same state: the document tabs (`get_state`), the explorer's test rows (`list_tests`), the
//! problems panel's rows (`get_diagnostics`), the plan the steps view derives (`get_plan`), the
//! record of the history (`export_record`), the run panel's replay band (`replay_plan`) and its
//! debug band and verdict count (`get_run`). The engine is the installed one with the simulator
//! twin; nothing opens a device.
use super::{facts, hand, hand_raw, json_text, settled};
use crate::aic_p::{LIMITS, Operated, Setup, WELCOME, operated, operated_as, unavailable_ko};
use gpui::TestAppContext;
use hbs_assist::operate::Outcome;
use hbs_workspace::NavTarget;
use std::fs;

fn supervised(name: &str) -> bool {
    hbs_testkit::supervise(name, LIMITS) == hbs_testkit::Role::Supervisor
}

/// A case whose real engine holds the run on its real-time lease while the test works: it runs
/// while no other supervised case of the test process runs (package LOAD-8, as LOAD-3's four in
/// `run::stage_five` and `fx_simmon`), since the heartbeat goes from this test thread's foreground,
/// which the other cases can starve.
fn supervised_alone(name: &str) -> bool {
    hbs_testkit::supervise_alone(name, LIMITS) == hbs_testkit::Role::Supervisor
}

/// The app of AIC-P's project with the files `extra` written into it.
async fn with_files(cx: &mut TestAppContext, name: &str, extra: &[(&str, &[u8])]) -> Operated {
    operated_as(
        cx,
        Setup {
            name,
            settings: b"language = 'ko'\n",
            script: None,
            extra,
            trust: None,
            open: true,
            packs: true,
        },
    )
    .await
}

/// Acceptance 2: a tab of a file outside the project is counted in `get_state`, never named:
/// the shell has two tabs, the facts one document (welcome.hbt) and `documents_outside` 1, and no
/// path of the outside file. Catches the outside tab left out without a count (the screen shows
/// a tab the facts do not), and its absolute path given as a fact.
#[gpui::test]
async fn the_tabs_outside_the_project_are_counted_not_named(cx: &mut TestAppContext) {
    if supervised("aic_f::facts::the_tabs_outside_the_project_are_counted_not_named") {
        return;
    }
    let mut o = operated(cx, "aic-f-outside", b"language = 'ko'\n", None).await;
    let outside = o.scratch.root().join("outside.hbt");
    fs::write(&outside, WELCOME).unwrap();
    o.h.update(|a, cx| a.open_document(&outside, NavTarget::Start, cx));
    o.h.settle();
    let tabs = o.h.read(|a, cx| a.shell().unwrap().read(cx).tabs().len());
    assert_eq!(tabs, 2, "the screen's tabs");
    o.send(&hand("c-state", &[]));
    let (outcome, _) = o.ended(1).await;
    let shown = facts(&outcome);
    assert!(shown.contains(&hand("f-outside-one", &[])), "{shown}");
    assert!(!shown.contains("outside.hbt"), "{shown}");
    o.finish();
}

/// Acceptance 1, `list_tests`: the explorer's test rows of the saved bytes (the test index), in
/// the explorer's order, each with the line of its `test` line, its id (or `null` for a test named
/// by its title) and its tags, the tags of a test with a line the parser could not type not known
/// (the explorer's `태그를 읽지 못함`); one file when one is named; a file that is no test file is
/// not available. The index's titles are the facts' titles. Catches a 0-based or another test's
/// line, a test without an id given its title as id, tags not known written as no tags, a
/// filtered list that keeps other files, and a profile listed as a test file.
#[gpui::test]
async fn the_tests_are_the_explorers_rows_with_their_lines(cx: &mut TestAppContext) {
    if supervised("aic_f::facts::the_tests_are_the_explorers_rows_with_their_lines") {
        return;
    }
    let two: &[u8] = b"test First\n  id one\n  tags smoke power\n\ntest Second\n  frobnicate now\n";
    let mut o = with_files(cx, "aic-f-tests", &[("tests/two.hbt", two)]).await;
    // The explorer's source: the index of the saved bytes holds the two titles.
    let titles = o.h.read(|a, cx| {
        let state = a.models().project().read(cx).state();
        let hbs_workspace::ProjectState::Ready(snapshot) = &*state else {
            panic!("not scanned");
        };
        let entry = (0u32..)
            .zip(snapshot.entries())
            .find(|(_, e)| e.path.ends_with("two.hbt"))
            .map(|(n, _)| n)
            .unwrap();
        match snapshot.index(entry) {
            Some(hbs_workspace::FileIndex::Tests(tests)) => tests
                .iter()
                .map(|t| t.title.to_string())
                .collect::<Vec<_>>(),
            other => panic!("{other:?}"),
        }
    });
    assert_eq!(titles, ["First", "Second"]);
    o.send(&hand("c-tests", &[]));
    let (outcome, _) = o.ended(1).await;
    let shown = facts(&outcome);
    let two_at = shown.find(&hand("f-tests-two", &[]));
    let welcome_at = shown.find(&hand("f-tests-welcome", &[]));
    assert!(
        two_at.is_some() && welcome_at.is_some() && two_at < welcome_at,
        "{shown}"
    );
    o.send(&hand("c-tests-two", &[]));
    let (outcome, _) = o.ended(2).await;
    let shown = facts(&outcome);
    assert!(shown.starts_with(&hand("f-tests-one", &[])), "{shown}");
    assert!(!shown.contains("welcome.hbt"), "{shown}");
    o.send(&hand("c-tests-profile", &[]));
    let (outcome, _) = o.ended(3).await;
    assert_eq!(
        unavailable_ko(&outcome),
        "테스트 파일이 아님 board.dut.toml"
    );
    o.finish();
}

/// Acceptance 1, `get_diagnostics`: the rows of the open document `bad.hbt` are the problems
/// panel's rows of it, each its line, column, severity, kind and the text of its range; without a
/// file the project check runs as the palette's command runs it and the facts are its report's
/// rows (the project section's). Catches a 0-based place, rows of another document or of no
/// current analysis, a scope or a freshness not the panel's, and a project check that is not
/// run.
#[gpui::test]
async fn the_diagnostics_are_the_problems_panels_rows(cx: &mut TestAppContext) {
    if supervised("aic_f::facts::the_diagnostics_are_the_problems_panels_rows") {
        return;
    }
    let bad: &[u8] = b"test Bad\n  frobnicate now\n";
    let mut o = with_files(cx, "aic-f-diagnostics", &[("bad.hbt", bad)]).await;
    let path = o.project.join("bad.hbt");
    o.h.update(|a, cx| a.open_document(&path, NavTarget::Start, cx));
    o.h.settle();
    o.h.main_window().draw();
    o.h.settle();
    let (rows, text) = o.h.read(|a, cx| {
        let frame = a.problems_view().unwrap().read(cx).frame(cx);
        let group = frame
            .files
            .as_ref()
            .and_then(|files| files.iter().find(|f| *f.path == *path).cloned())
            .expect("the panel's group of bad.hbt");
        let docs = a.models().documents().read(cx);
        let text = docs
            .ids()
            .into_iter()
            .filter_map(|id| docs.snapshot(id))
            .find(|d| *d.path == *path)
            .unwrap()
            .text
            .clone();
        (group.rows.clone(), text)
    });
    assert!(!rows.is_empty(), "bad.hbt has a finding");
    let fragment = |row: &hbs_view_problems::ProblemRecord| {
        let line = row.line.to_string();
        let column = row.column.to_string();
        let excerpt = json_text(text.text(row.range).unwrap());
        hand_raw(
            "f-diagnostic",
            &[
                ("LINE", &line),
                ("COLUMN", &column),
                ("SEVERITY", row.severity.as_str()),
                ("KIND", &json_text(&row.kind)),
                ("EXCERPT", &excerpt),
            ],
        )
    };
    o.send(&hand("c-diagnostics-bad", &[]));
    let (outcome, _) = o.ended(1).await;
    let shown = facts(&outcome);
    assert!(shown.starts_with(&hand("f-scope-document", &[])), "{shown}");
    for row in rows.iter() {
        assert!(shown.contains(&fragment(row)), "{shown}");
    }
    o.send(&hand("c-diagnostics", &[]));
    let (outcome, _) = o.ended(2).await;
    let shown = facts(&outcome);
    let project =
        o.h.read(|a, cx| a.problems_view().unwrap().read(cx).frame(cx).project);
    let file = project
        .files
        .as_ref()
        .and_then(|files| files.iter().find(|f| *f.path == *path).cloned())
        .expect("the project section's file bad.hbt");
    assert!(shown.starts_with(&hand("f-scope-project", &[])), "{shown}");
    for row in file.rows.iter() {
        let line = row.line.to_string();
        let column = row.column.to_string();
        let excerpt = json_text(text.text(row.range).unwrap());
        let expected = hand_raw(
            "f-diagnostic",
            &[
                ("LINE", &line),
                ("COLUMN", &column),
                ("SEVERITY", row.severity.as_str()),
                ("KIND", &json_text(&row.kind)),
                ("EXCERPT", &excerpt),
            ],
        );
        assert!(shown.contains(&expected), "{shown}");
    }
    o.finish();
}

/// Acceptance 1, `get_plan`, and acceptance 4's `could_not_perform` of a result over the line
/// bound (AIC-P round 2's P4): the plan of welcome.hbt is the plan the analysis derived with the
/// workspace's DUT profile `board` (the one the steps view and the diagram are made of), as its
/// standard text, current, of the document; another profile than the workspace's is not
/// available; the plan of a test of many thousand lines does not fit one line and the card does
/// not perform, with the bound's reason. Catches a plan of another profile or another revision, a
/// text that is not the standard plan text, and a result over the bound cut or answered.
#[gpui::test]
async fn the_plan_is_the_one_the_steps_view_derives(cx: &mut TestAppContext) {
    if supervised("aic_f::facts::the_plan_is_the_one_the_steps_view_derives") {
        return;
    }
    let mut long = String::from("test Long\n");
    for _ in 0..12_000 {
        long.push_str("  wait 1 ms\n");
    }
    let mut o = with_files(cx, "aic-f-plan", &[("long.hbt", long.as_bytes())]).await;
    o.h.main_window().draw();
    o.h.settle();
    let welcome = o.project.join("welcome.hbt");
    let plan = o.h.read(|a, cx| {
        let docs = a.models().documents().read(cx);
        let id = docs
            .ids()
            .into_iter()
            .find(|id| docs.snapshot(*id).is_some_and(|d| *d.path == *welcome))
            .unwrap();
        let analysis = a
            .models()
            .analysis()
            .unwrap()
            .read(cx)
            .snapshot(id)
            .unwrap();
        hbs_plan::render(analysis.plan.as_ref().expect("the derived plan"))
    });
    o.send(&hand("c-plan", &[]));
    let (outcome, _) = o.ended(1).await;
    let shown = facts(&outcome);
    let expected = format!("{}\"{}\"", hand("f-plan-head", &[]), json_text(&plan));
    assert!(shown.starts_with(&expected), "{shown}");
    o.send(&hand("c-plan-other", &[]));
    let (outcome, _) = o.ended(2).await;
    assert_eq!(
        unavailable_ko(&outcome),
        "고른 DUT 프로필이 작업공간의 것이 아님"
    );
    let path = o.project.join("long.hbt");
    o.h.update(|a, cx| a.open_document(&path, NavTarget::Start, cx));
    o.h.settle();
    o.h.main_window().draw();
    o.h.settle();
    o.send(&hand("c-plan-long", &[]));
    let (outcome, _) = o.ended(3).await;
    let reason = crate::aic_p::could_not_ko(&outcome);
    assert!(
        reason.starts_with("결과가 줄 한도를 넘음 (") && reason.ends_with("바이트)"),
        "{reason}"
    );
    o.finish();
}

/// Acceptance 1, `export_record`: the record of the history the operation names is exported as
/// the results' export writes it (the bytes of `RunResults::export` of the run's own record), the
/// facts naming the target as given (review BB3-FN F3: an absolute target outside the open
/// project and one inside it in its final name's spelling too, as the agent wrote them); a second
/// export to the same target is not available before any approval and leaves the file (never over
/// a file, review BB3-FN F5); a record the history does not hold is not available. Catches an
/// export of another record or format, an export that replaces a file, a target there already
/// found only after the person's approval, a made-up place for an absolute target, and a record
/// that is not there taken for one.
#[gpui::test]
async fn an_export_is_the_records_and_never_over_a_file(cx: &mut TestAppContext) {
    if supervised("aic_f::facts::an_export_is_the_records_and_never_over_a_file") {
        return;
    }
    let mut o = operated(cx, "aic-f-export", b"language = 'ko'\n", None).await;
    o.send(&hand("c-start-welcome", &[]));
    let outcome = settled(&mut o, 1, true).await;
    assert!(
        matches!(outcome, Some(Outcome::Performed { .. })),
        "{outcome:?}"
    );
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        let s = r.snapshot();
        s.current.as_ref().is_some_and(|run| {
            run.phase == hbs_runs::Phase::Ended
                && run
                    .outcome
                    .as_ref()
                    .is_some_and(|outcome| outcome.results.is_ok())
        }) && matches!(&s.history, hbs_runs::HistoryState::Ready(entries) if !entries.is_empty())
    })
    .await;
    let (id, expected) = o.h.read(|a, cx| {
        let s = a.models().runs().unwrap().read(cx).snapshot();
        let run = s.current.clone().unwrap();
        let folder = run.folder.clone().unwrap();
        let results = run.outcome.as_ref().unwrap().results.clone().unwrap();
        (
            folder.file_name().unwrap().to_str().unwrap().to_owned(),
            results.export(hbs_runs::ExportFormat::Csv).unwrap(),
        )
    });
    o.send(&hand("c-export", &[("N", "3"), ("ID", &id)]));
    let outcome = settled(&mut o, 2, true).await.unwrap();
    assert_eq!(facts(&outcome), hand("f-exported", &[]));
    let target = o.project.join("out.csv");
    assert_eq!(fs::read_to_string(&target).unwrap(), expected);
    o.send(&hand("c-export", &[("N", "4"), ("ID", &id)]));
    let outcome = settled(&mut o, 3, false).await.unwrap();
    assert_eq!(unavailable_ko(&outcome), "대상이 이미 있음 out.csv");
    assert_eq!(fs::read_to_string(&target).unwrap(), expected, "untouched");
    o.send(&hand("c-export", &[("N", "5"), ("ID", "missing")]));
    let outcome = settled(&mut o, 4, false).await.unwrap();
    assert_eq!(unavailable_ko(&outcome), "기록 없음 missing");
    let outside = o.scratch.root().join("outside");
    fs::create_dir_all(&outside).unwrap();
    let paths = [
        outside.join("out.csv").display().to_string(),
        format!(r"\\?\{}", o.project.join("final.csv").display()),
    ];
    for (card, path) in (5u64..).zip(&paths) {
        let n = (card + 1).to_string();
        o.send(&hand(
            "c-export-to",
            &[
                ("N", n.as_str()),
                ("ID", id.as_str()),
                ("PATH", path.as_str()),
            ],
        ));
        let outcome = settled(&mut o, card, true).await.unwrap();
        assert_eq!(
            facts(&outcome),
            hand("f-exported-to", &[("PATH", path.as_str())]),
            "{path}"
        );
    }
    assert_eq!(
        fs::read_to_string(outside.join("out.csv")).unwrap(),
        expected
    );
    assert_eq!(
        fs::read_to_string(o.project.join("final.csv")).unwrap(),
        expected
    );
    o.leave();
}

/// The real engine holds the operation's run on a lease of 3 s of real time: the lease and the
/// test clock's pulse are taken before the run's session (package LOAD-8, as `run::real::launch`
/// since LOAD-3), so the heartbeat goes each half second of real time whenever the foreground
/// runs, also while the test and the operation server talk over the held run. Before, it went
/// only when the test clock moved (`advance_clock` at two points of the test, or a park).
fn keep_lease(o: &mut Operated) {
    o.h.keep_lease();
    o.h.pulse();
}

/// Acceptance 1 and 5's halt, acceptance 2's verdict spelling and acceptance 4's `debug_control`:
/// a breakpoint the person set on welcome.hbt's line 3 (F9's model path) holds the operation's
/// debug run there; `get_run`'s `halt` is the run panel's debug band (`일시 정지 · 중단점`, line 3);
/// the operation's continue is the debug key's and answers `requested`; once the run ended
/// without a halt, its verdicts carry the verdict axis' spelling of the results panel's count.
/// Catches a halt of another state or line, a halt left `null` while the band shows one, a
/// continue that does not reach the run, and a verdict word without its spelling.
#[gpui::test]
async fn a_held_debug_run_gives_its_halt_and_its_verdicts_spelling(cx: &mut TestAppContext) {
    if supervised_alone("aic_f::facts::a_held_debug_run_gives_its_halt_and_its_verdicts_spelling") {
        return;
    }
    let mut o = operated(cx, "aic-f-halt", b"language = 'ko'\n", None).await;
    keep_lease(&mut o);
    let welcome = o.project.join("welcome.hbt");
    let docs = o.h.read(|a, _| a.models().documents().clone());
    docs.update(&mut o.h.cx, |d, cx| {
        let id = d
            .ids()
            .into_iter()
            .find(|id| d.snapshot(*id).is_some_and(|s| *s.path == *welcome))
            .unwrap();
        let revision = d.snapshot(id).unwrap().revision;
        d.toggle_breakpoint(id, revision, 2, cx)
    })
    .unwrap();
    o.h.settle();
    o.send(&hand("c-start-debug", &[]));
    let outcome = settled(&mut o, 1, true).await;
    assert!(
        matches!(outcome, Some(Outcome::Performed { .. })),
        "{outcome:?}"
    );
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        r.snapshot().current.as_ref().is_some_and(|run| {
            run.debug.as_ref().is_some_and(|d| {
                d.state == hbs_runs::Known::Known(hbs_runs::DebugState::AtBreakpoint)
            })
        })
    })
    .await;
    o.h.settle();
    let band = o.h.read(|a, cx| {
        let frame = a.run_panel().unwrap().read(cx).frame();
        let debug = frame.debug.expect("the run panel's debug band");
        debug.observation.step.as_ref().map(|s| s.line)
    });
    assert_eq!(band, Some(3), "the band's line");
    o.send(&hand("c-get-run", &[("N", "3")]));
    let (outcome, _) = o.ended(2).await;
    let shown = facts(&outcome);
    assert!(shown.contains(&hand("f-halt", &[])), "{shown}");
    o.h.settle();
    o.send(&hand("c-continue", &[]));
    let outcome = settled(&mut o, 3, true).await.unwrap();
    assert_eq!(facts(&outcome), hand("f-requested", &[]));
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        r.snapshot().current.as_ref().is_some_and(|run| {
            run.phase == hbs_runs::Phase::Ended
                && run.outcome.as_ref().is_some_and(|o| o.results.is_ok())
        })
    })
    .await;
    let counts = o.h.read(|a, cx| {
        let s = a.models().runs().unwrap().read(cx).snapshot();
        let results = s
            .current
            .as_ref()
            .unwrap()
            .outcome
            .as_ref()
            .unwrap()
            .results
            .clone();
        let results = results.unwrap();
        let [en, ko] = hbs_schema::language::Language::ALL
            .map(|lang| hbs_runs::verdict_counts_in(lang, results.result()));
        en.into_iter().zip(ko).collect::<Vec<_>>()
    });
    assert!(!counts.is_empty(), "the results panel's count");
    o.send(&hand("c-get-run", &[("N", "5")]));
    let (outcome, _) = o.ended(4).await;
    let shown = facts(&outcome);
    assert!(shown.contains(&hand("f-no-halt", &[])), "{shown}");
    for (en, ko) in counts {
        let count = en.count.to_string();
        let expected = hand_raw(
            "f-verdict",
            &[
                ("SPELLING", en.kind.as_str()),
                ("EN", &json_text(&en.word)),
                ("KO", &json_text(&ko.word)),
                ("COUNT", &count),
            ],
        );
        assert!(shown.contains(&expected), "{shown}");
    }
    o.leave();
}

/// Acceptance 4's `pause_run`: a debug run of a test that waits for the person's answer runs, and
/// the operation's pause is the debug key's (F6) and answers `requested` without any approval;
/// the first stop then ends the run. Catches a pause that waits for an approval, that is not
/// the key's, or that answers before it went.
#[gpui::test]
async fn a_running_debug_run_is_paused_as_f6_pauses_it(cx: &mut TestAppContext) {
    if supervised_alone("aic_f::facts::a_running_debug_run_is_paused_as_f6_pauses_it") {
        return;
    }
    let ask: &[u8] = b"test Ask\n  ask \"Ready?\"\n";
    let mut o = with_files(cx, "aic-f-pause", &[("ask.hbt", ask)]).await;
    keep_lease(&mut o);
    o.send(&hand("c-start-ask", &[]));
    let outcome = settled(&mut o, 1, true).await;
    assert!(
        matches!(outcome, Some(Outcome::Performed { .. })),
        "{outcome:?}"
    );
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        r.snapshot()
            .current
            .as_ref()
            .is_some_and(|run| run.person.is_some())
    })
    .await;
    o.h.settle();
    o.send(&hand("c-pause", &[]));
    let outcome = settled(&mut o, 2, false).await.unwrap();
    assert!(
        matches!(
            outcome,
            Outcome::Performed {
                approval: hbs_assist::operate::Approval::None,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert_eq!(facts(&outcome), hand("f-requested", &[]));
    o.send(&hand("c-stop", &[]));
    let outcome = settled(&mut o, 3, false).await.unwrap();
    assert_eq!(facts(&outcome), hand("f-requested", &[]));
    o.leave();
}

/// Acceptance 1, `replay_plan`: the plan replay of welcome.hbt opens on the run panel as the debug
/// key on its tab opens it, and the facts' freshness is the replay band's. Catches a replay that
/// does not open, and a freshness that is not the band's.
#[gpui::test]
async fn a_replay_opens_on_the_panel_with_its_freshness(cx: &mut TestAppContext) {
    if supervised("aic_f::facts::a_replay_opens_on_the_panel_with_its_freshness") {
        return;
    }
    let mut o = operated(cx, "aic-f-replay", b"language = 'ko'\n", None).await;
    o.h.main_window().draw();
    o.h.settle();
    o.send(&hand("c-replay", &[]));
    let outcome = settled(&mut o, 1, true).await.unwrap();
    let band = o.h.read(|a, cx| a.run_panel().unwrap().read(cx).replay());
    let band = band.expect("the run panel's replay band");
    let freshness = if band.stale { "stale" } else { "current" };
    assert_eq!(
        facts(&outcome),
        hand("f-replayed", &[("FRESHNESS", freshness)])
    );
    o.finish();
}

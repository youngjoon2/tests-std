//! Package AIC-STALE (contract 59, 4.4 (b); `hbs_view_review.md` 「AI 조작: 새 파일의 제안」):
//! a new file an AI operation proposes is analysed over what the analysis reads (the DUT
//! profile, the registry, the project's folder and saved files, the open tests and the unsaved
//! DUT profiles); once that changes its row is `낡음` until it is analysed again, and an accept
//! writes only the analysis its row showed. The conversation and its channel are those of
//! `aic_a` (the test is the operation server on the real pipe); the analysis is the review's
//! own over the open project (the std pack, the DUT profile `ecu_a`).

use crate::aic_a::{importing, notices, operating};
use crate::scenario::run_title;
use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_assist::{Assist, AssistEvent, NewFileRow, ReviewSnapshot};
use hbs_view_review::{ReviewAction, ReviewPanel};
use hbs_workspace::Target;
use std::{cell::RefCell, fs, path::Path, rc::Rc, sync::Arc, time::Duration};

/// A converted test file of two tests that energize the supply; the second needs the feature
/// `deep_sleep`, which `ecu_a` does not declare, so with `ecu_a` it is skipped and only the first
/// energizes.
const DEEP: &[u8] = b"uses supply main\n\ntest Supply on\n  step Power\n    main.set voltage=12V limit=1A\n    main.on\n  teardown\n    main.off\n\ntest Deep sleep\n  needs deep_sleep\n  step Power\n    main.set voltage=12V limit=1A\n    main.on\n  teardown\n    main.off\n";
/// A converted test that only waits.
const QUIET: &[u8] = b"test Quiet\n  step Wait\n    wait 1 ms\n";

/// How many energizing lines the analysis a row shows found.
fn energizing(file: &NewFileRow) -> usize {
    file.notes
        .iter()
        .filter(|(note, _)| note.english == "More energizing actions")
        .count()
}

/// The DUT profile `dut` and the bench file `bench` chosen, the target the simulation, as the
/// pickers choose them; runs no pending work.
fn choose(h: &mut AppHarness, dut: &Path, bench: Option<&Path>) {
    h.update(|a, cx| {
        a.models().context().update(cx, |c, cx| {
            c.set(
                Some(dut.into()),
                bench.map(Into::into),
                Some(Target::Simulation),
                cx,
            )
        })
    });
}

fn review(h: &AppHarness, model: &Entity<Assist>) -> Arc<ReviewSnapshot> {
    model.read_with(&h.cx, |m, _| m.review())
}

/// The person's accept of the new file `index` of the review `basis`, as the panel sends it.
fn accept(
    h: &mut AppHarness,
    panel: &Entity<ReviewPanel>,
    basis: &Arc<ReviewSnapshot>,
    index: usize,
    confirmed: bool,
) {
    let action = ReviewAction::Accept {
        basis: basis.clone(),
        row: basis.rows.len() + index,
        confirmed,
    };
    panel.update(&mut h.cx, |_, cx| cx.emit(action));
}

/// Acceptance 1 to 4. Two new files are proposed and analysed with `ecu_a`: the two-test file
/// needs the person's own confirmation (one energizing line, the second test skipped), the quiet
/// one is in "모두 수락".
///
/// - Choosing a bench file, which the analysis does not read, leaves the review as it was: the
///   same snapshot, no row stale, nothing analysed again (3).
/// - Choosing another DUT profile makes both rows `낡음` at once: drawn with their icon, the notes
///   of the analysis they show kept, neither acceptable nor in "모두 수락"; the accept of one and
///   "모두 수락" write nothing and the accept is told `낡음` (1). The next analysis then shows
///   (the profile is not there: `쓸 수 없음(검사할 수 없음)`) and the rows are current (2).
/// - Two choices in a row, `ecu_a` and then another missing profile: the analysis of `ecu_a`,
///   asked first, ends after the second choice and is never shown; only the last choice's is
///   (2).
/// - With `ecu_a` again the row shows one energizing line. The profile on disk then gains the
///   feature, which the app does not see: the row is current. The person confirms the row as it
///   shows; the accept's analysis finds two energizing lines, so nothing is written, the person
///   is told `검토 기준이 바뀜` and the row shows the two. Confirming that writes the file (4).
///
/// Catches a row left acceptable, or in "모두 수락", after what its analysis read changed; a
/// row made stale by a choice its analysis does not read; a stale row that is not drawn as one
/// or that drops the analysis it shows; a next analysis that does not come or leaves the row
/// stale; an analysis of an earlier choice shown over a later one; and an accept that writes an
/// analysis the person did not see, or leaves the row showing the one it no longer is.
#[gpui::test]
async fn a_new_file_row_goes_stale_with_what_its_analysis_reads(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_stale::a_new_file_row_goes_stale_with_what_its_analysis_reads",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("aic-stale");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let project = scratch.root().join("stale-project");
    scratch.write(&project.join("example.hbt"), QUIET);
    let (source, unreadable) = crate::aic_a::UNREADABLE_SOURCE;
    scratch.write(&project.join(source), unreadable);
    fs::create_dir_all(project.join("tests")).unwrap();
    let dut = project.join("ecu_a.dut.toml");
    for name in ["ecu_a.dut.toml", "ecu_a.sim.toml"] {
        scratch.write(
            &project.join(name),
            &fs::read(scratch.project_path(&format!("duts/{name}"))).unwrap(),
        );
    }
    let bench = project.join("desk3.bench.toml");
    scratch.write(
        &bench,
        &fs::read(scratch.project_path("benches/desk3.bench.toml")).unwrap(),
    );
    let missing = project.join("missing.dut.toml");
    let other = project.join("other.dut.toml");
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|s, cx| s.open_folder(&project, cx)).unwrap();
    h.settle();
    choose(&mut h, &dut, None);
    h.settle();
    let (panel, model) = h.read(|a, _| (a.review_panel().unwrap(), a.models().assist().clone()));
    let mut server = operating(&mut h, &model).await;
    importing(
        &mut h,
        &model,
        &mut server,
        1,
        "tests/deep.hbt",
        DEEP,
        || {},
    )
    .await;
    importing(
        &mut h,
        &model,
        &mut server,
        2,
        "tests/quiet.hbt",
        QUIET,
        || {},
    )
    .await;
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            m.review().new_files.iter().all(|f| f.analysed)
        })
        .await;
    h.settle();
    let deep_path = project.join("tests").join("deep.hbt");
    let quiet_path = project.join("tests").join("quiet.hbt");
    let first = review(&h, &model);
    let (deep, quiet) = (&first.new_files[0], &first.new_files[1]);
    assert!(
        deep.selectable && deep.individual && !deep.stale,
        "{:?}",
        deep.notes
    );
    assert_eq!(energizing(deep), 1, "{:?}", deep.notes);
    assert!(quiet.selectable && !quiet.individual && !quiet.stale);
    assert!(first.bulk_available);
    run_title(&mut h, "검토: 변경 열기");
    h.settle();
    let mut window = h.main_window();

    // 3: a bench file, which the analysis does not read.
    choose(&mut h, &dut, Some(&bench));
    assert!(
        Arc::ptr_eq(&first, &review(&h, &model)),
        "no row went stale"
    );
    h.settle();
    assert!(
        Arc::ptr_eq(&first, &review(&h, &model)),
        "nothing analysed again"
    );
    assert_eq!(
        h.read(|a, cx| a.models().context().read(cx).snapshot().bench.clone()),
        Some(bench.as_path().into())
    );

    // 1: another DUT profile. Stale at once, before the next analysis ends.
    choose(&mut h, &missing, Some(&bench));
    let stale = review(&h, &model);
    for (now, before) in stale.new_files.iter().zip(first.new_files.iter()) {
        assert!(
            now.stale && !now.selectable && !now.individual,
            "{:?}",
            now.notes
        );
        assert_eq!(now.notes, before.notes, "the analysis it shows stays");
    }
    assert!(!stale.bulk_available);
    window.draw_now();
    let drawn: &'static str = Box::leak(
        format!("status:{}:낡음", hbs_ui::icons::Icon::Refresh.file_name()).into_boxed_str(),
    );
    assert!(
        window.cx.debug_bounds(drawn).is_some(),
        "a stale row is drawn as one"
    );
    let told = notices(&h, &model).len();
    accept(&mut h, &panel, &stale, 1, false);
    assert_eq!(
        notices(&h, &model).get(told).map(String::as_str),
        Some("낡음")
    );
    panel.update(&mut h.cx, |_, cx| {
        cx.emit(ReviewAction::AcceptAll {
            basis: stale.clone(),
        })
    });
    // 2: the next analysis, of the profile that is not there.
    h.settle();
    assert!(
        !quiet_path.exists() && !deep_path.exists(),
        "a stale row is not written"
    );
    let next = review(&h, &model);
    for file in next.new_files.iter() {
        assert!(
            file.analysed && !file.stale && !file.selectable,
            "{:?}",
            file.notes
        );
        assert_eq!(file.notes[0].0.korean, "쓸 수 없음(검사할 수 없음)");
    }

    // 2: two choices in a row; only the last one's analysis is shown.
    let shown = Rc::new(RefCell::new(Vec::new()));
    let seen = shown.clone();
    let recording = h.cx.update(|cx| {
        cx.subscribe(&model, move |model, event: &AssistEvent, cx| {
            if matches!(event, AssistEvent::ReviewChanged)
                && let Some(file) = model.read(cx).review().new_files.first()
            {
                seen.borrow_mut().push(file.clone());
            }
        })
    });
    choose(&mut h, &dut, Some(&bench));
    choose(&mut h, &other, Some(&bench));
    h.settle();
    drop(recording);
    let last = review(&h, &model).new_files[0].clone();
    assert!(
        last.analysed && !last.stale && !last.selectable,
        "{:?}",
        last.notes
    );
    assert_eq!(last.notes[0].0.korean, "쓸 수 없음(검사할 수 없음)");
    let current: Vec<_> = shown
        .borrow()
        .iter()
        .filter(|f| !f.stale && f.selectable)
        .map(|f| f.notes.clone())
        .collect();
    assert!(
        current.is_empty(),
        "the analysis of ecu_a was shown after the later choice: {current:?}"
    );

    // 4: the accept's analysis is not the one the row showed.
    choose(&mut h, &dut, Some(&bench));
    h.settle();
    let basis = review(&h, &model);
    assert!(basis.new_files[0].individual && !basis.new_files[0].stale);
    assert_eq!(energizing(&basis.new_files[0]), 1);
    let profile = fs::read_to_string(&dut).unwrap();
    let featured = profile.replace(
        "features = [\"sleep_mode\"]",
        "features = [\"sleep_mode\", \"deep_sleep\"]",
    );
    assert_ne!(profile, featured, "the profile declares its features");
    fs::write(&dut, featured).unwrap();
    assert!(
        !review(&h, &model).new_files[0].stale,
        "the app did not see it"
    );
    accept(&mut h, &panel, &basis, 0, true);
    h.settle();
    assert!(
        !deep_path.exists(),
        "an analysis the person did not see is not written"
    );
    assert_eq!(
        notices(&h, &model).last().map(String::as_str),
        Some("검토 기준이 바뀜")
    );
    let seen = review(&h, &model);
    let row = &seen.new_files[0];
    assert!(
        row.selectable && row.individual && !row.stale,
        "{:?}",
        row.notes
    );
    assert_eq!(energizing(row), 2, "{:?}", row.notes);
    accept(&mut h, &panel, &seen, 0, true);
    h.settle();
    assert_eq!(fs::read(&deep_path).unwrap(), DEEP);
    drop(server);
    drop(window);
    drop(h);
    scratch.finish();
}

//! Acceptance 4 (judgment AIC-P round 3, request 1): an operation and the person's command give
//! the same reason in the same state, for the operations AIC-P's `same` did not judge; the screen
//! of `save_document`; the record the results panel cannot read is listed with its reason
//! (acceptance 5's `unreadable`). The person's command runs as the palette runs it.
use super::{facts, hand, hand_raw, json_text, same_reason, settled};
use crate::aic_p::{LIMITS, Setup, operated, operated_as};
use gpui::TestAppContext;
use hbs_assist::operate::Outcome;
use hbs_workspace::NavTarget;

fn supervised(name: &str) -> bool {
    hbs_testkit::supervise(name, LIMITS) == hbs_testkit::Role::Supervisor
}

/// No folder open: the operations that read the project's files are unavailable with the reason
/// of the command whose judgment they share: `list_tests` the file finder's, `list_profiles` and
/// `list_benches` the status bar's pickers' and `get_diagnostics` the project check's. Catches an operation judged by a judgment of
/// its own (another reason, or available while its command is off).
#[gpui::test]
async fn without_a_folder_the_operations_give_their_commands_reasons(cx: &mut TestAppContext) {
    if supervised("aic_f::same::without_a_folder_the_operations_give_their_commands_reasons") {
        return;
    }
    let mut o = operated_as(
        cx,
        Setup {
            name: "aic-f-no-folder",
            settings: b"language = 'ko'\n",
            script: None,
            extra: &[],
            trust: None,
            open: false,
            packs: true,
        },
    )
    .await;
    let cases = [
        ("s-list-tests", hbs_shell::FILE_FINDER),
        ("s-list-profiles", hbstudio::COMMAND_PICK_DUT),
        ("s-list-benches", hbstudio::COMMAND_PICK_BENCH),
        ("s-diagnostics", "hbstudio.problems.check_project"),
    ];
    for (card, (line, id)) in (1..).zip(cases) {
        let n = (card + 10).to_string();
        same_reason(&mut o, card, &hand(line, &[("N", &n)]), id).await;
    }
    o.finish();
}

/// In the open project with a DUT profile's tab active (no test tab, no run): `export_test` of a
/// file that is no test is `hbstudio.test.export`'s reason, `debug_control` the debug key's, and
/// `make_safe` the status bar's [안전 상태로]'s. Catches an operation judged by a judgment of its
/// own.
#[gpui::test]
async fn in_the_project_the_operations_give_their_commands_reasons(cx: &mut TestAppContext) {
    if supervised("aic_f::same::in_the_project_the_operations_give_their_commands_reasons") {
        return;
    }
    let mut o = operated(cx, "aic-f-same", b"language = 'ko'\n", None).await;
    let board = o.project.join("board.dut.toml");
    o.h.update(|a, cx| a.open_document(&board, NavTarget::Start, cx));
    o.h.settle();
    let cases = [
        ("s-export-test", "hbstudio.test.export"),
        ("s-step-over", hbs_shell::DEBUG_COMMANDS[3].1),
        ("s-make-safe", hbstudio::COMMAND_BENCH_SAFE),
    ];
    for (card, (line, id)) in (1..).zip(cases) {
        let n = (card + 10).to_string();
        same_reason(&mut o, card, &hand(line, &[("N", &n)]), id).await;
    }
    o.finish();
}

/// An install without pack places has no analysis and no registry: `list_packs` is the pack
/// manager's reason and `get_plan` the steps view's (`팩 자리를 받지 않음`). Catches an operation
/// that reads a plan or a registry that is not there.
#[gpui::test]
async fn without_packs_the_operations_give_their_commands_reasons(cx: &mut TestAppContext) {
    if supervised("aic_f::same::without_packs_the_operations_give_their_commands_reasons") {
        return;
    }
    let mut o = operated_as(
        cx,
        Setup {
            name: "aic-f-no-packs",
            settings: b"language = 'ko'\n",
            script: None,
            extra: &[],
            trust: None,
            open: true,
            packs: false,
        },
    )
    .await;
    let cases = [
        ("s-list-packs", "hbstudio.panel.packs"),
        ("s-get-plan", hbstudio::COMMAND_VIEW_STEPS),
    ];
    for (card, (line, id)) in (1..).zip(cases) {
        let n = (card + 10).to_string();
        same_reason(&mut o, card, &hand(line, &[("N", &n)]), id).await;
    }
    o.finish();
}

/// `save_document` changes the screen as `shell.tab.save` does: the edited tab of welcome.hbt is
/// saved, the document is no longer dirty, the status bar no longer says `저장 안 됨`, and the
/// file holds the edit. Catches a save answered performed that leaves the tab unsaved.
#[gpui::test]
async fn a_saved_document_is_saved_on_the_screen(cx: &mut TestAppContext) {
    if supervised("aic_f::same::a_saved_document_is_saved_on_the_screen") {
        return;
    }
    let mut o = operated(cx, "aic-f-save", b"language = 'ko'\n", None).await;
    let welcome = o.project.join("welcome.hbt");
    let docs = o.h.read(|a, _| a.models().documents().clone());
    let id = docs.read_with(&o.h.cx, |d, _| {
        d.ids()
            .into_iter()
            .find(|id| d.snapshot(*id).is_some_and(|s| *s.path == *welcome))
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
    let unsaved = |o: &crate::aic_p::Operated| {
        o.h.status()
            .document
            .iter()
            .any(|line| line.text.contains("저장 안 됨"))
    };
    assert!(unsaved(&o), "the status bar says the tab is unsaved");
    o.send(&hand("c-save", &[]));
    let outcome = settled(&mut o, 1, true).await.unwrap();
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    o.h.settle();
    let dirty = docs.read_with(&o.h.cx, |d, _| d.snapshot(id).unwrap().dirty);
    assert!(!dirty, "the document is saved");
    assert!(!unsaved(&o), "the status bar no longer says unsaved");
    let saved = std::fs::read(&welcome).unwrap();
    assert!(saved.starts_with(b"# edited\n"), "the file holds the edit");
    o.finish();
}

/// Acceptance 5's `unreadable`: a folder of the record folder that is no run's is the results
/// panel's history row of a record it could not read; `list_records` lists it with that reason
/// (the history's), its header's values not known, and no exit code or completeness. Catches a
/// record left out of the page, and its unknown values written as values.
#[gpui::test]
async fn an_unreadable_record_is_listed_with_its_reason(cx: &mut TestAppContext) {
    if supervised("aic_f::same::an_unreadable_record_is_listed_with_its_reason") {
        return;
    }
    let stray: &[u8] = b"not a record\n";
    let mut o = operated_as(
        cx,
        Setup {
            name: "aic-f-unreadable",
            settings: b"language = 'ko'\n",
            script: None,
            extra: &[(".hbstudio/runs/not-a-run/stray.txt", stray)],
            trust: None,
            open: true,
            packs: true,
        },
    )
    .await;
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        matches!(&r.snapshot().history, hbs_runs::HistoryState::Ready(_))
    })
    .await;
    let reason = o.h.read(|a, cx| {
        let s = a.models().runs().unwrap().read(cx).snapshot();
        let hbs_runs::HistoryState::Ready(entries) = &s.history else {
            panic!("no history");
        };
        let entry = entries
            .iter()
            .find(|e| e.folder.ends_with("not-a-run"))
            .expect("the history's row of the folder");
        match &entry.state {
            hbs_runs::EntryState::Unreadable(error) => {
                hbs_schema::language::Language::ALL.map(|lang| error.message_in(lang))
            }
            other => panic!("{other:?}"),
        }
    });
    // The reason written by hand (review BB3-FN F16): the results panel's row names the folder
    // by its path, the operation's fact by its path from the open project.
    let words = |folder: &str| {
        [
            format!("Unavailable ({folder}: Invalid run record name · not-a-run)"),
            format!("쓸 수 없음({folder}: 실행 기록 이름 오류 · not-a-run)"),
        ]
    };
    let relative = std::path::Path::new(".hbstudio")
        .join("runs")
        .join("not-a-run");
    let absolute = o.project.join(&relative);
    assert_eq!(reason, words(&absolute.display().to_string()));
    o.send(&hand("c-records", &[]));
    let outcome = settled(&mut o, 1, false).await.unwrap();
    let shown = facts(&outcome);
    let [en, ko] = words(&relative.display().to_string());
    let expected = hand_raw(
        "f-unreadable",
        &[
            ("ID", "not-a-run"),
            ("EN", &json_text(&en)),
            ("KO", &json_text(&ko)),
        ],
    );
    assert!(shown.contains(&expected), "{shown}");
    o.finish();
}

#[cfg(windows)]
#[gpui::test]
async fn linked_document_operations_use_the_same_editor(cx: &mut TestAppContext) {
    if supervised("aic_f::same::linked_document_operations_use_the_same_editor") {
        return;
    }
    use std::{fs, os::windows::fs::symlink_dir};
    let mut o = operated(cx, "aic-f-linked-document", b"language = 'en'\n", None).await;
    let folder = o.project.join("physical");
    let alias = o.project.join("alias");
    fs::create_dir(&folder).unwrap();
    let file = folder.join("sample.hbt");
    let disk = b"test 1\n  step 1\n    wait 12 ms\n";
    fs::write(&file, disk).unwrap();
    symlink_dir(&folder, &alias).unwrap();
    let shown = alias.join("sample.hbt");
    o.h.update(|a, cx| a.open_document(&shown, NavTarget::Start, cx));
    o.h.settle();
    let docs = o.h.read(|a, _| a.models().documents().clone());
    let id = docs.read_with(&o.h.cx, |d, _| {
        d.ids()
            .into_iter()
            .find(|id| d.snapshot(*id).unwrap().path.as_ref() == shown)
            .unwrap()
    });
    let replace = |o: &mut crate::aic_p::Operated, body: &str| {
        docs.update(&mut o.h.cx, |d, cx| {
            let snap = d.snapshot(id).unwrap();
            d.edit(
                id,
                snap.revision,
                &[hbs_text::Patch {
                    range: hbs_text::ByteRange {
                        start: 0,
                        end: snap.text.as_bytes().len(),
                    },
                    text: body.into(),
                }],
                hbs_workspace::EditMerge::NewStep,
                cx,
            )
            .unwrap();
        });
        o.h.settle();
    };
    replace(&mut o, "test 1\n  frobnicate now\n");
    o.send(&hand("alias-diagnostics", &[]));
    let diagnostics = facts(&settled(&mut o, 1, false).await.unwrap());
    assert!(
        diagnostics.contains("frobnicate") && diagnostics.contains("alias/sample.hbt"),
        "{diagnostics}"
    );
    // A CSV test goes on after a failure (ADR 0067): the export needs `on fail continue`.
    let edited = "test 1\n  on fail continue\n  step 1\n    wait 37 ms\n";
    replace(&mut o, edited);
    o.send(&hand("alias-export", &[]));
    let exported = settled(&mut o, 2, true).await.unwrap();
    assert!(
        matches!(exported, Outcome::Performed { .. }),
        "{exported:?}"
    );
    let csv = fs::read_to_string(o.project.join("edited.csv")).unwrap();
    assert!(
        csv.contains("waitTime=37") && !csv.contains("waitTime=12"),
        "{csv}"
    );
    assert_eq!(fs::read(&file).unwrap(), disk);
    o.send(&hand("alias-save", &[]));
    let saved = settled(&mut o, 3, true).await.unwrap();
    assert!(matches!(saved, Outcome::Performed { .. }), "{saved:?}");
    assert_eq!(fs::read(&file).unwrap(), edited.as_bytes());
    assert!(!docs.read_with(&o.h.cx, |d, _| d.snapshot(id).unwrap().dirty));
    fs::remove_dir(&alias).unwrap();
    o.finish();
}

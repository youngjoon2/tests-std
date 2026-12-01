//! Review FU3 A-F1 and judgment J84: the words an AI operation gives name a host location in
//! the open project (the folder the app opened) by its path from that folder, any other by its
//! role, and a file the operation was given by the argument it was given; the system's text
//! stays. The open folder here is the folder `sub` of a project whose project file and records
//! are in the folder above it (the project file is found upward): those are outside the open
//! project. The operations run on the person's path, through the real operation server.
use super::{facts, hand_raw, settled};
use crate::aic_p::{Above, LIMITS, Operated, Setup, operated_below, operated_with};
use gpui::TestAppContext;
use hbs_assist::operate::Outcome;

fn supervised(name: &str) -> bool {
    hbs_testkit::supervise(name, LIMITS) == hbs_testkit::Role::Supervisor
}

/// The project file above the open folder.
const PROJECT_FILE: &[u8] = b"schema = 1\n";

/// The app over the folder `sub` of a project above it, with `extra` in the open folder and
/// `above` beside the project file.
async fn below(
    cx: &mut TestAppContext,
    name: &str,
    extra: &[(&str, &[u8])],
    above: &[(&str, &[u8])],
) -> Operated {
    operated_below(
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
        Above {
            project_file: PROJECT_FILE,
            files: above,
        },
    )
    .await
}

/// The agent sends the hand line `line` (one tool call) as card `card`; the person allows it
/// when it asks. Its outcome.
async fn call(o: &mut Operated, card: u64, line: &str) -> Outcome {
    o.send(&hand_raw(line, &[]));
    settled(o, card, true).await.unwrap()
}

/// The reason of an outcome that did not perform, in both languages.
fn reason(outcome: &Outcome) -> [String; 2] {
    match outcome {
        Outcome::CouldNotPerform { reason, .. } | Outcome::Unavailable { reason, .. } => {
            [reason.en.clone(), reason.ko.clone()]
        }
        other => panic!("not refused: {other:?}"),
    }
}

/// No text of `words` names the scratch's folders by an absolute path (the project above, the
/// open folder below it) or a final name (`\\?\…`), as written or escaped in a JSON string, and
/// each holds `named`.
fn placed(o: &Operated, words: &[String], named: &[&str]) {
    let top = o.project.parent().unwrap().display().to_string();
    let forbidden = [
        top.clone(),
        top.replace('\\', r"\\"),
        r"\\?\".to_owned(),
        r"\\\\?\\".to_owned(),
    ];
    for (message, named) in words.iter().zip(named) {
        assert!(message.contains(named), "{named}: {message}");
        for path in &forbidden {
            assert!(!message.contains(path.as_str()), "{path}: {message}");
        }
    }
}

/// `list_records`, `get_record` and `export_record` of a record folder beside the project file
/// above the open folder: the record is `Run record` / `실행 기록` in every reason, its absolute
/// path in none, the system's file below it (`run.jsonl`) named from the record. Catches the
/// record's absolute path, or a final name of it, in any of the three.
#[gpui::test]
async fn the_records_above_the_open_folder_are_named_by_their_role(cx: &mut TestAppContext) {
    if supervised("aic_f::places::the_records_above_the_open_folder_are_named_by_their_role") {
        return;
    }
    let stray: &[u8] = b"not a record\n";
    let mut o = below(
        cx,
        "aic-f-places-records",
        &[],
        &[(".hbstudio/runs/not-a-run/stray.txt", stray)],
    )
    .await;
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        matches!(&r.snapshot().history, hbs_runs::HistoryState::Ready(entries) if !entries.is_empty())
    })
    .await;
    let listed = facts(&call(&mut o, 1, "p-records").await);
    let roles = [
        hand_raw("f-record-role-en", &[]),
        hand_raw("f-record-role-ko", &[]),
    ];
    placed(
        &o,
        &[listed.clone(), listed],
        &[roles[0].as_str(), roles[1].as_str()],
    );
    let read = reason(&call(&mut o, 2, "p-record").await);
    placed(&o, &read, &["Run record", "실행 기록"]);
    placed(&o, &read, &["run.jsonl", "run.jsonl"]);
    let exported = reason(&call(&mut o, 3, "p-export-record").await);
    placed(&o, &exported, &["Run record", "실행 기록"]);
    assert!(!o.project.join("out.csv").exists());
    o.finish();
}

/// The files an operation was given, named by the arguments it was given: `import_test` and
/// `export_test` of a source that is not there (the system's own "not found", not a Rust error
/// kind's words), `open_document` of a file that is not there, and `start_simulation` of a file
/// that is not UTF-8 (the run panel's words of its start); an approved `new_test` whose folder
/// is not there is refused with `상위 폴더 없음` and makes nothing (review FU3 C-F21). Catches
/// the selected file's final name (`\\?\…`) or the open folder's absolute path in a reason, the
/// run panel's words with the file's absolute path, and the missing folder's check left out.
#[gpui::test]
async fn the_files_an_operation_names_are_named_by_their_arguments(cx: &mut TestAppContext) {
    if supervised("aic_f::places::the_files_an_operation_names_are_named_by_their_arguments") {
        return;
    }
    let bad: &[u8] = b"test 1\n  step \xff\n";
    let mut o = below(cx, "aic-f-places-files", &[("bad.hbt", bad)], &[]).await;
    let rust = std::io::Error::from(std::io::ErrorKind::NotFound).to_string();
    let imported = reason(&call(&mut o, 1, "p-import").await);
    placed(&o, &imported, &["missing.csv", "missing.csv"]);
    assert!(!imported[0].contains(&rust), "{}", imported[0]);
    let exported = reason(&call(&mut o, 2, "p-export-test").await);
    placed(&o, &exported, &["missing.hbt", "missing.hbt"]);
    let opened = reason(&call(&mut o, 3, "p-open").await);
    placed(
        &o,
        &opened,
        &["Could not open missing.hbt: ", "열지 못함: missing.hbt: "],
    );
    let started = reason(&call(&mut o, 4, "p-start-bad").await);
    placed(&o, &started, &["bad.hbt · ", "bad.hbt · "]);
    let made = reason(&call(&mut o, 5, "p-new-nodir").await);
    assert_eq!(
        made,
        [
            "Could not check the path nodir/new.hbt: Parent folder missing".to_owned(),
            "경로를 확인하지 못함 nodir/new.hbt: 상위 폴더 없음".to_owned(),
        ]
    );
    assert!(!o.project.join("nodir").exists());
    o.finish();
}

/// The app over the folder `sub` of a project above it (as [`below`]), its engine the replay peer
/// of the hand script `engine`, and this PC's pack trust record `trust` when one is given.
async fn below_engine(
    cx: &mut TestAppContext,
    name: &str,
    engine: &str,
    trust: Option<&[u8]>,
) -> Operated {
    operated_below(
        cx,
        Setup {
            name,
            settings: b"language = 'ko'\n",
            script: Some(engine),
            extra: &[],
            trust,
            open: true,
            packs: true,
        },
        Above {
            project_file: PROJECT_FILE,
            files: &[],
        },
    )
    .await
}

/// The run's state words in `get_state` and `get_run` (cards `card` and `card + 1`) once the run
/// ended: both hold `words` in each language, by their places.
async fn run_end_words(o: &mut Operated, card: u64, words: &[String; 2]) {
    let id = |card: u64| (card + 10).to_string();
    for (line, card) in [("c-state-n", card), ("c-get-run", card + 1)] {
        o.send(&hand_raw(line, &[("N", &id(card))]));
        let shown = facts(&settled(o, card, true).await.unwrap());
        placed(o, &[shown.clone(), shown], &[&words[0], &words[1]]);
    }
}

/// Review FU3 lens A re-review R-F2 and judgment J91: the engine's words of a start it refused at
/// its load (its detail and its two languages' words) name the host locations they hold by their
/// places in an AI operation's words: the record folder the start sent (beside the project file
/// above the open folder) as `Run record`, the test file it sent by its final name as its path
/// from the open folder; the system's text stays. This PC's trust record cannot be read here: the
/// app's registry keeps that problem and the start still goes to the engine (its refusal is the
/// answer). The same words are the run's state in `get_state` and `get_run`. Catches the
/// engine's words given with the record folder's absolute path or the file's final name, the
/// system's text lost, and an app that stops the start itself (no engine words at all).
#[gpui::test]
async fn an_engines_load_refusal_names_its_host_locations_by_their_places(cx: &mut TestAppContext) {
    if supervised("aic_f::places::an_engines_load_refusal_names_its_host_locations_by_their_places")
    {
        return;
    }
    let engine = super::script("refused-load.script");
    let trust: &[u8] = b"EXAMPLE not a trust record\n";
    let mut o = below_engine(cx, "aic-f-places-load", &engine, Some(trust)).await;
    let refused = reason(&call(&mut o, 1, "c-start-welcome").await);
    let expected = [
        "Engine detail · Run record: EXAMPLE system text · Engine text · hbs: Run record: could not create: EXAMPLE system text · welcome.hbt".to_owned(),
        "엔진 세부 원문 · 실행 기록: EXAMPLE system text · 엔진 원문 · hbs: 실행 기록: 만들지 못했다: EXAMPLE system text · welcome.hbt".to_owned(),
    ];
    assert_eq!(refused, expected);
    placed(&o, &refused, &["welcome.hbt", "welcome.hbt"]);
    run_end_words(&mut o, 2, &expected).await;
    o.finish();
}

/// Review FU3 lens A re-review R-F1 and judgment J91: a start the engine refused for a digest
/// mismatch of the test file names that file in neither language by the final name the start
/// sent (`\\?\…`): by its path from the open folder, in the refusal's data and in the engine's
/// Korean words both; the digests stay. The same words are the run's state in `get_state` and
/// `get_run`. Catches the engine's Korean message given as written (the final name, the user's
/// folders), which the hand message `EXAMPLE` of the earlier test did not hold.
#[gpui::test]
async fn an_engines_digest_refusal_names_the_file_by_its_project_path(cx: &mut TestAppContext) {
    if supervised("aic_f::places::an_engines_digest_refusal_names_the_file_by_its_project_path") {
        return;
    }
    let engine = super::script("refused-digest.script");
    let mut o = below_engine(cx, "aic-f-places-digest", &engine, None).await;
    let refused = reason(&call(&mut o, 1, "c-start-welcome").await);
    let (expected, actual) = (
        "a".repeat(64),
        "5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc",
    );
    let words = [
        format!("Input digest mismatch · welcome.hbt · {expected} / {actual}"),
        format!(
            "입력 해시 불일치 · welcome.hbt · {expected} / {actual} · 엔진 원문 · hbs: welcome.hbt: 다이제스트가 다르다: 기대 {expected}, 읽은 바이트 {actual}"
        ),
    ];
    assert_eq!(refused, words);
    placed(&o, &refused, &["welcome.hbt", "welcome.hbt"]);
    run_end_words(&mut o, 2, &words).await;
    o.finish();
}

/// Judgment C4 (contract 59, 4.4; fix round 2, J89 N1): a run an AI operation starts saves
/// nothing for the person. `start_simulation` of a test file whose imported file is open with
/// unsaved edits is unavailable with `저장 안 된 편집 lib.hbt` (the file by its project path); the
/// file on disk and its unsaved edits stay, and nothing starts. Catches the run panel saving the
/// person's edit before the run (its start of a person's run), and the edit's absolute path in
/// the reason.
#[gpui::test]
async fn an_operations_run_saves_no_unsaved_input_of_the_person(cx: &mut TestAppContext) {
    if supervised("aic_f::places::an_operations_run_saves_no_unsaved_input_of_the_person") {
        return;
    }
    let main: &[u8] = b"import 'lib.hbt'\ntest Main\n  step Wait\n    wait 1 ms\n";
    let lib: &[u8] = b"group idle\n  step Wait\n    wait 1 ms\n";
    let mut o = operated_with(
        cx,
        "aic-f-places-unsaved",
        b"language = 'ko'\n",
        None,
        &[("main.hbt", main), ("lib.hbt", lib)],
        None,
    )
    .await;
    let path = o.project.join("lib.hbt");
    o.h.update(|a, cx| a.open_document(&path, hbs_workspace::NavTarget::Start, cx));
    o.h.settle();
    let docs = o.h.read(|a, _| a.models().documents().clone());
    let id = docs.read_with(&o.h.cx, |d, _| {
        d.ids()
            .into_iter()
            .find(|id| d.snapshot(*id).is_some_and(|s| *s.path == *path))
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
    let outcome = call(&mut o, 1, "p-start-main").await;
    let Outcome::Unavailable { reason, .. } = &outcome else {
        panic!("not unavailable: {outcome:?}");
    };
    assert_eq!(reason.en, "Unsaved edits lib.hbt");
    assert_eq!(reason.ko, "저장 안 된 편집 lib.hbt");
    assert_eq!(std::fs::read(&path).unwrap(), lib, "the file on disk stays");
    assert!(docs.read_with(&o.h.cx, |d, _| d.snapshot(id).unwrap().dirty));
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    assert!(
        runs.read_with(&o.h.cx, |r, _| r.snapshot().current.is_none()),
        "nothing started"
    );
    o.finish();
}

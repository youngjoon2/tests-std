//! Review FU3 A-F1 and judgment J84: the words an AI operation gives name a host location in
//! the open project (the folder the app opened) by its path from that folder, any other by its
//! role, and a file the operation was given by the argument it was given; the system's text
//! stays. The open folder here is the folder `sub` of a project whose project file and records
//! are in the folder above it (the project file is found upward): those are outside the open
//! project. The operations run on the person's path, through the real operation server.
use super::{facts, hand_raw, settled};
use crate::aic_p::{Above, LIMITS, Operated, Setup, operated_below, operated_with};
use gpui::TestAppContext;
use hbs_assist::operate::{CardAnswer, CardState, Outcome};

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

/// The agent sends the hand line `line` as card `card`, which ends unavailable without asking the
/// person (contract 59, 3, 4.1): its reason, in both languages.
async fn unasked(o: &mut Operated, card: u64, line: &str) -> [String; 2] {
    o.send(&hand_raw(line, &[]));
    match settled(o, card, false).await {
        Some(Outcome::Unavailable { reason, .. }) => [reason.en, reason.ko],
        other => panic!("{line}: not unavailable before any approval: {other:?}"),
    }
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
/// `export_test` of a source that is not there and `open_document` of a file that is not there
/// are `프로젝트에 없는 파일` before any approval (contract 59, 3, 4.1; review BB3-FN F5), and
/// `start_simulation` of a file that is not UTF-8 says the run panel's words of its start; a
/// `new_test` whose folder is not there is unavailable before any approval with judgment J85's
/// `경로에 상위 폴더가 없음` and makes nothing (review FU3 C-F21, BB3-FN F5). Catches the selected
/// file's final name (`\\?\…`) or the open folder's absolute path in a reason, the run panel's
/// words with the file's absolute path, an argument's own reason found only after the person's
/// approval, and words outside `ux.md`'s fixed ones.
#[gpui::test]
async fn the_files_an_operation_names_are_named_by_their_arguments(cx: &mut TestAppContext) {
    if supervised("aic_f::places::the_files_an_operation_names_are_named_by_their_arguments") {
        return;
    }
    let bad: &[u8] = b"test 1\n  step \xff\n";
    let mut o = below(cx, "aic-f-places-files", &[("bad.hbt", bad)], &[]).await;
    assert_eq!(
        unasked(&mut o, 1, "p-import").await,
        [
            "No such file in the project missing.csv",
            "프로젝트에 없는 파일 missing.csv"
        ]
    );
    assert_eq!(
        unasked(&mut o, 2, "p-export-test").await,
        [
            "No such file in the project missing.hbt",
            "프로젝트에 없는 파일 missing.hbt"
        ]
    );
    assert_eq!(
        unasked(&mut o, 3, "p-open").await,
        [
            "No such file in the project missing.hbt",
            "프로젝트에 없는 파일 missing.hbt"
        ]
    );
    let started = reason(&call(&mut o, 4, "p-start-bad").await);
    placed(&o, &started, &["bad.hbt · ", "bad.hbt · "]);
    assert_eq!(
        unasked(&mut o, 5, "p-new-nodir").await,
        [
            "Could not check the path nodir/new.hbt: The path has no parent folder",
            "경로를 확인하지 못함 nodir/new.hbt: 경로에 상위 폴더가 없음",
        ]
    );
    assert!(!o.project.join("nodir").exists());
    o.finish();
}

/// Review BB3-FN F5 (contract 59, 3, 4.1): the other arguments whose own reason is known once
/// the paths are checked are said before any approval: an export (`export_test`) or an import
/// (`import_test`) whose target is there already, an import whose source is no test file by its
/// name, an import whose target's folder is not there, and an export whose target is no CSV file
/// by its name (`.CSV`); nothing is written or proposed and the file there keeps its bytes.
/// Catches any of them asking the person first and then not performing, and an export that
/// replaces a file.
#[gpui::test]
async fn an_arguments_own_reason_is_said_before_any_approval(cx: &mut TestAppContext) {
    if supervised("aic_f::places::an_arguments_own_reason_is_said_before_any_approval") {
        return;
    }
    let there: &[u8] = b"EXAMPLE there already\n";
    let old: &[u8] = b"TC#,Sequence,Command,Params,WindowTime,Description\n";
    let mut o = below(
        cx,
        "aic-f-places-unasked",
        &[
            ("there.csv", there),
            ("there.hbt", there),
            ("legacy/old.csv", old),
            ("legacy/old.txt", old),
        ],
        &[],
    )
    .await;
    assert_eq!(
        unasked(&mut o, 1, "p-export-there").await,
        [
            "Target already exists there.csv",
            "대상이 이미 있음 there.csv"
        ]
    );
    assert_eq!(std::fs::read(o.project.join("there.csv")).unwrap(), there);
    assert_eq!(
        unasked(&mut o, 2, "p-import-there").await,
        [
            "File already exists there.hbt",
            "파일이 이미 있음 there.hbt"
        ]
    );
    assert_eq!(
        unasked(&mut o, 3, "p-import-txt").await,
        [
            "Choose a .hbt or CSV test file",
            "테스트 .hbt 또는 CSV 파일을 고르세요"
        ]
    );
    assert_eq!(
        unasked(&mut o, 4, "p-import-nodir").await,
        [
            "Could not check the path nodir/old.hbt: The path has no parent folder",
            "경로를 확인하지 못함 nodir/old.hbt: 경로에 상위 폴더가 없음",
        ]
    );
    assert_eq!(
        unasked(&mut o, 5, "p-export-upper").await,
        [
            "Not a test file: the extension .CSV is not lowercase .hbt or .csv",
            "테스트 파일이 아님: 소문자 .hbt나 .csv가 아닌 확장자 .CSV",
        ]
    );
    assert!(!o.project.join("upper.CSV").exists());
    let review = o.model.read_with(&o.h.cx, |m, _| m.review());
    assert!(review.new_files.is_empty(), "nothing is proposed");
    assert_eq!(std::fs::read(o.project.join("there.hbt")).unwrap(), there);
    o.finish();
}

/// The `import_test` cards whose target (the folders its `HeldPath` holds) the app holds now.
fn held(o: &Operated) -> Vec<u64> {
    o.h.read(|a, _| a.held_import_targets())
}

/// The `import_test` card `card` (request `card + 40`) of `legacy/<source>` to `dir/t.hbt`, once
/// it waits for the person's approval with its target held.
async fn import_waits(o: &mut Operated, card: u64, source: &str) {
    let id = (card + 40).to_string();
    o.send(&hand_raw(
        "p-import-dir",
        &[("N", id.as_str()), ("SOURCE", source)],
    ));
    o.until(card, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    assert_eq!(
        held(o),
        [card],
        "card {card} holds its target while it waits"
    );
}

/// Review BB3-FN F4 (contract 59, 4.4; `AGENTS.md` 9's hidden state): an `import_test` card holds
/// its target from its check, and lets go of it however it ends without a proposal in the
/// review: the person refuses it, the agent withdraws it, its turn ends, its conversion fails
/// after the approval; a card that proposed holds it until its row goes (the person rejects it).
/// Catches a held target kept by a card that ended (until another review change or the app's
/// end), and a proposal's target let go while its row is in the review.
#[gpui::test]
async fn an_import_lets_go_of_its_target_however_its_card_ends(cx: &mut TestAppContext) {
    if supervised("aic_f::places::an_import_lets_go_of_its_target_however_its_card_ends") {
        return;
    }
    let old: &[u8] =
        b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Wait,waitTime=12,0,\n";
    let bad: &[u8] = b"\xff\xfe EXAMPLE not UTF-8\n";
    let keep: &[u8] = b"EXAMPLE\n";
    let mut o = operated_with(
        cx,
        "aic-f-places-held",
        b"language = 'ko'\n",
        None,
        &[
            ("legacy/old.csv", old),
            ("legacy/bad.csv", bad),
            ("dir/keep.txt", keep),
        ],
        None,
    )
    .await;
    assert!(held(&o).is_empty(), "nothing is held before any import");
    // The person refuses it.
    import_waits(&mut o, 1, "old.csv").await;
    o.answer(1, CardAnswer::Refuse);
    let (outcome, _) = o.ended(1).await;
    assert!(matches!(outcome, Outcome::Refused { .. }), "{outcome:?}");
    assert!(held(&o).is_empty(), "a refused card lets go");
    // The agent withdraws it (the server answers a cancelled call not at all).
    import_waits(&mut o, 2, "old.csv").await;
    o.send(&hand_raw("p-cancel", &[("N", "42")]));
    o.until(2, |s| matches!(s, CardState::Ended(_))).await;
    assert!(
        matches!(o.card(2), Some(CardState::Ended(ref end)) if matches!(**end, Outcome::Withdrawn { .. })),
        "{:?}",
        o.card(2)
    );
    assert!(held(&o).is_empty(), "a withdrawn card lets go");
    // Its turn ends without a cancel.
    import_waits(&mut o, 3, "old.csv").await;
    let turn = o.model.read_with(&o.h.cx, |m, _| m.active_turn().unwrap());
    o.model.update(&mut o.h.cx, |m, cx| {
        assert!(m.finish_turn(&turn, &hbs_assist::acp::StopReason::EndTurn, cx))
    });
    o.h.settle();
    let (outcome, _) = o.ended(3).await;
    assert!(matches!(outcome, Outcome::Refused { .. }), "{outcome:?}");
    assert!(held(&o).is_empty(), "a card its turn's end refused lets go");
    o.model.update(&mut o.h.cx, |m, cx| {
        m.begin_prompt("operate".into(), cx).unwrap()
    });
    o.h.settle();
    // Its conversion fails after the approval.
    import_waits(&mut o, 4, "bad.csv").await;
    o.answer(4, CardAnswer::Allow);
    let (outcome, _) = o.ended(4).await;
    assert!(
        matches!(outcome, Outcome::CouldNotPerform { .. }),
        "{outcome:?}"
    );
    assert!(held(&o).is_empty(), "a card that failed lets go");
    // A proposal holds it for its row, until the person rejects the row.
    import_waits(&mut o, 5, "old.csv").await;
    o.answer(5, CardAnswer::Allow);
    let (outcome, _) = o.ended(5).await;
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    assert_eq!(held(&o), [5], "the proposal's row holds its target");
    o.model.update(&mut o.h.cx, |m, cx| {
        let review = m.review();
        assert!(m.reject_review(&review, None, cx));
    });
    o.h.settle();
    assert!(held(&o).is_empty(), "a rejected proposal lets go");
    assert!(!o.project.join("dir").join("t.hbt").exists());
    o.finish();
}

/// Review BB3-FN F3 = BB3-UI F2 (contract 59, 7: a file the operation chose by its argument is
/// named by that argument): `export_test`'s fact names its target as the agent gave it, whether it
/// is outside the open project (absolute), inside it in another spelling than the root's (its
/// final name `\\?\…`, its letters in other case), inside it as the root spells it, or a project
/// path; each file is written where the argument says. Catches the made-up `export destination`,
/// a path from the root in place of the absolute argument, and an export written elsewhere.
#[gpui::test]
async fn an_exports_target_is_named_by_the_argument_it_was_given(cx: &mut TestAppContext) {
    if supervised("aic_f::places::an_exports_target_is_named_by_the_argument_it_was_given") {
        return;
    }
    // A test the CSV form holds: its test and step titles are the TC# and Sequence numbers, and
    // it goes on after a failure (ADR 0067).
    let num: &[u8] = b"test 1\n  on fail continue\n  step 1\n    wait 12 ms\n";
    let mut o = below(cx, "aic-f-places-export", &[("num.hbt", num)], &[]).await;
    let outside = o.scratch.root().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let targets = [
        outside.join("out1.csv").display().to_string(),
        format!(r"\\?\{}", o.project.join("out2.csv").display()),
        format!(
            r"{}\out3.csv",
            o.project.display().to_string().to_uppercase()
        ),
        o.project.join("out4.csv").display().to_string(),
        "out5.csv".to_owned(),
    ];
    for (card, target) in (1u64..).zip(&targets) {
        let id = (card + 30).to_string();
        o.send(&super::hand(
            "p-export-to",
            &[("N", id.as_str()), ("TARGET", target.as_str())],
        ));
        let outcome = settled(&mut o, card, true).await.unwrap();
        assert_eq!(
            super::facts(&outcome),
            super::hand("f-export-target", &[("TARGET", target.as_str())]),
            "{target}"
        );
    }
    assert!(outside.join("out1.csv").is_file());
    for name in ["out2.csv", "out3.csv", "out4.csv", "out5.csv"] {
        assert!(o.project.join(name).is_file(), "{name}");
    }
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
        "Engine raw text: Run record: EXAMPLE system text · Engine raw text: hbs: Run record: could not create: EXAMPLE system text · welcome.hbt".to_owned(),
        "엔진 원문: 실행 기록: EXAMPLE system text · 엔진 원문: hbs: 실행 기록: 만들지 못했다: EXAMPLE system text · welcome.hbt".to_owned(),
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
            "입력 다이제스트 불일치 · welcome.hbt · {expected} / {actual} · 엔진 원문: hbs: welcome.hbt: 다이제스트가 다르다: 기대 {expected}, 읽은 바이트 {actual}"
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

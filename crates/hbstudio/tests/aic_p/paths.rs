//! `unavailable.operate`, `import-proposal.operate` and contract 59 4.4 (ACC-7.9, ACC-7.15).
use super::{could_not_ko, hand, operated, script, unavailable_ko};
use gpui::TestAppContext;
use hbs_assist::operate::{CardAnswer, CardState, Outcome};
use std::fs;

/// In the order of the references: a path into the conversation folders (absolute, and a
/// project path through a directory link the test makes) and a folder the person never opened
/// are not available and the card asks for no approval; a project path outside the project is
/// not either; an export over a file that is there does not perform; an import proposes its
/// converted test and writes no file, so a run of that path is `프로젝트에 없는 파일`; a run the
/// operation started holds the run panel, so the next start is the panel's
/// `다른 실행이 진행 중임`. Catches a path compared as written instead of its final path, a
/// recent-folder check skipped, a `..` taken into the project, an export that replaces, an
/// import that writes, and a start judged otherwise than the run panel's [시작].
#[gpui::test]
async fn unavailable_operations_say_the_reason_of_their_command_and_of_their_paths(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "aic_p::paths::unavailable_operations_say_the_reason_of_their_command_and_of_their_paths",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    // The replay engine of one start that runs on until its first stop: the start of
    // `agent-start.transcript`, then the stop's answer and the run's end, then the session's end.
    let engine = script("held-run.script");
    let mut o = operated(cx, "aic-p-paths", b"language = 'ko'\n", Some(&engine)).await;
    let conversations = o.scratch.folders().local.join("conversations");
    let edits = conversations.join("session-1-1").join("edits");
    fs::create_dir_all(&edits).unwrap();
    fs::write(
        edits.join("new.csv"),
        b"TC#,Sequence,Command,Params,WindowTime,Description\n",
    )
    .unwrap();
    let elsewhere = o.scratch.root().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    let linked = o.project.join("linked");
    if let Err(error) = std::os::windows::fs::symlink_dir(&conversations, &linked) {
        panic!(
            "the directory link to the conversation folders could not be made (the symbolic-link privilege or Windows developer mode): {error}"
        );
    }
    fs::write(o.project.join("welcome.csv"), b"EXAMPLE there already\n").unwrap();
    fs::create_dir_all(o.project.join("legacy")).unwrap();
    fs::create_dir_all(o.project.join("tests")).unwrap();
    fs::write(
        o.project.join("legacy").join("old.csv"),
        b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Wait,waitTime=12,0,\n",
    )
    .unwrap();
    let inside = edits.join("new.csv").display().to_string();

    // A CSV the agent wrote in its edit copy (absolute), and the same through a link.
    o.send(&hand("c-import-inside", &[("INSIDE", &inside)]));
    let (outcome, _) = o.ended(1).await;
    assert_eq!(
        unavailable_ko(&outcome),
        format!("대화 폴더 안의 경로 {inside}")
    );
    o.send(&hand(
        "c-open-elsewhere",
        &[("ELSEWHERE", &elsewhere.display().to_string())],
    ));
    let (outcome, _) = o.ended(2).await;
    assert_eq!(
        unavailable_ko(&outcome),
        format!("최근 폴더가 아님 {}", elsewhere.display())
    );
    o.send(&hand("c-import-linked", &[]));
    let (outcome, _) = o.ended(3).await;
    assert_eq!(
        unavailable_ko(&outcome),
        "대화 폴더 안의 경로 linked/session-1-1/edits/new.csv"
    );
    o.send(&hand("c-open-outside", &[]));
    let (outcome, _) = o.ended(4).await;
    assert_eq!(
        unavailable_ko(&outcome),
        "프로젝트 밖의 경로 ../outside.hbt"
    );

    // An export over a file that is there: approved, not performed, the file as it was.
    o.send(&hand("c-export-over", &[]));
    o.until(5, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(5, CardAnswer::Allow);
    let (outcome, _) = o.ended(5).await;
    assert_eq!(could_not_ko(&outcome), "대상이 이미 있음 welcome.csv");
    assert_eq!(
        fs::read(o.project.join("welcome.csv")).unwrap(),
        b"EXAMPLE there already\n"
    );

    // The import proposes and writes nothing; a run of its path is of no file.
    o.send(&hand("c-import-old", &[]));
    o.until(6, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(6, CardAnswer::Allow);
    let (outcome, answered) = o.ended(6).await;
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    assert!(
        super::masked_eq(&hand("r-import-old", &[]), &answered),
        "{answered}"
    );
    assert!(!o.project.join("tests").join("old.hbt").exists());
    let review = o.model.read_with(&o.h.cx, |m, _| m.review());
    assert_eq!(review.new_files.len(), 1);
    assert_eq!(review.new_files[0].target.as_ref(), "tests/old.hbt");
    o.send(&hand("c-start-old", &[]));
    let (outcome, _) = o.ended(7).await;
    assert_eq!(
        unavailable_ko(&outcome),
        "프로젝트에 없는 파일 tests/old.hbt"
    );

    // A run the operation started is in progress: the next start is the panel's reason.
    o.send(&hand("c-start-welcome", &[]));
    o.until(8, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(8, CardAnswer::Allow);
    let (outcome, _) = o.ended(8).await;
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    o.send(&hand("c-start-again", &[]));
    let (outcome, answered) = o.ended(9).await;
    assert_eq!(unavailable_ko(&outcome), "다른 실행이 진행 중임");
    assert!(
        super::masked_eq(&hand("r-start-again", &[]), &answered),
        "{answered}"
    );
    o.model.read_with(&o.h.cx, |model, _| {
        let snapshot = model.operations();
        let card = snapshot.cards.iter().find(|card| card.number == 9).unwrap();
        let clause = card.unavailable_clause.as_ref().unwrap();
        assert_eq!(clause.en, "another run is in progress");
        assert_eq!(clause.ko, "다른 실행이 진행 중임");
    });
    // While it runs, the choices are off with their commands' reason (criterion 8): the
    // palette's DUT profile and target pickers.
    for (card, line, id) in [
        (10, "c8-pick-board", hbstudio::COMMAND_PICK_DUT),
        (11, "c8-pick-bench", hbstudio::COMMAND_PICK_TARGET),
    ] {
        o.send(&hand(line, &[]));
        let (outcome, _) = o.ended(card).await;
        let shell = o.h.read(|a, _| a.shell().unwrap());
        let refused =
            o.h.main_window()
                .update(|w, cx| shell.update(cx, |s, cx| s.run_command(id, w, cx)));
        let Err(hbs_shell::ShellError::Unavailable { reason, .. }) = refused else {
            panic!("{id}: {refused:?}");
        };
        assert_eq!(
            unavailable_ko(&outcome),
            reason.text_in(hbs_ui::UiLanguage::Korean),
            "{line} and {id}"
        );
    }
    // The first stop ends the run (the safe side asks no approval).
    o.send(&hand("c-stop", &[]));
    let (outcome, _) = o.ended(12).await;
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    o.leave();
}

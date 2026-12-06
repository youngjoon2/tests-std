//! `allowed-simulation.operate`, `without-approval.operate` (ACC-7.10, ACC-7.12): the run panel's
//! start of an operation says who started it, and the first stop is the panel's [정지].
use super::{
    hand, lines, masked_eq, operated, reference, script, tool_calls, tool_results, without_digests,
};
use gpui::TestAppContext;
use hbs_assist::operate::{Approval, CardAnswer, CardState, Outcome};
use std::fs;
use std::path::Path;

/// The requests the replay engine received, masked, without the heartbeats; none before it ran.
pub(crate) fn journal(program: &Path) -> Vec<String> {
    let journal = match fs::read_to_string(hbs_testkit::peer::journal_path(program)) {
        Ok(journal) => journal,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => panic!("{error}"),
    };
    let heartbeat = hbs_station::ControlMethod::Heartbeat.as_str();
    journal
        .lines()
        .skip(1)
        .filter(|line| !line.contains(heartbeat))
        .map(|line| hbs_station::fixtures::mask_transcript_line(line).unwrap())
        .collect()
}

/// `allowed-simulation.operate`: the card waits for the person's [허용] in the conversation
/// panel, then the run starts on the run panel's path and the engine receives the start of
/// `agent-start.transcript` (its `requested_by` the agent Claude and `asked`); the answer is
/// the reference's, and the run panel says who started the run. Catches a start before the
/// person's answer, an answer sent to the model's revoke instead of its answer, a start that
/// does not say who started it or says another approval, and a run panel without the row.
#[gpui::test]
async fn an_allowed_run_starts_on_the_panels_path_and_says_who_started_it(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::runs::an_allowed_run_starts_on_the_panels_path_and_says_who_started_it",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    // The replay engine: `agent-start.transcript` with the heartbeats aside.
    let transcript = reference("agent-start.transcript");
    let engine = script("allowed.script");
    assert_eq!(
        lines(&engine, "> "),
        lines(&transcript, "> "),
        "the script's requests are the reference's"
    );
    let mut o = operated(cx, "aic-p-allowed", b"language = 'ko'\n", Some(&engine)).await;
    let allowed = reference("allowed-simulation.operate");
    o.send(tool_calls(&allowed)[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    assert!(
        journal(&o.engine).is_empty(),
        "no start before the person's answer"
    );
    o.answer(1, CardAnswer::Allow);
    let (outcome, answered) = o.ended(1).await;
    assert!(
        matches!(
            outcome,
            Outcome::Performed {
                approval: Approval::Asked,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(
        masked_eq(tool_results(&allowed)[0], &answered),
        "{answered}"
    );
    let row =
        o.h.read(|a, cx| a.run_panel().unwrap().read(cx).started_by_line());
    assert_eq!(
        row.map(|(text, _)| text.to_string()).as_deref(),
        Some("시작 · AI 에이전트 · Claude · 허용됨")
    );
    o.h.settle();
    let got = journal(&o.engine);
    assert_eq!(
        without_digests(&got[1]),
        without_digests(lines(&transcript, "> ")[1]),
        "the start the engine received: {got:?}"
    );
    // `get_run` of that run (the replay engine writes no record) says who started it as the
    // start said (fix round 3, Q2).
    o.send(&hand("c-get-run", &[]));
    let (outcome, answered) = o.ended(2).await;
    assert!(matches!(outcome, Outcome::Performed { .. }), "{outcome:?}");
    assert!(answered.contains(&hand("f-started-by", &[])), "{answered}");
    o.leave();
}

/// `without-approval.operate`: with setting 11 on the run card does not wait and its start
/// says `without_approval`; the safe side's `stop_run` asks no approval and is the run panel's
/// first stop. Catches setting 11 not given to the model, a start that carries another
/// approval, and a stop that waits or sends another stop than the first.
#[gpui::test]
async fn without_approval_the_run_proceeds_and_the_stop_is_the_first(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::runs::without_approval_the_run_proceeds_and_the_stop_is_the_first",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    // The replay engine: the start of `agent-start.transcript` with its approval
    // `without_approval`, the stop's answer and the run's end, then the session's end.
    let transcript = reference("agent-start.transcript");
    let engine = script("without-approval.script");
    let requests = lines(&engine, "> ");
    let start = requests[1];
    assert_ne!(start, lines(&transcript, "> ")[1]);
    let mut o = operated(
        cx,
        "aic-p-without",
        b"language = 'ko'\nagent_operations_without_approval = true\n",
        Some(&engine),
    )
    .await;
    let reference = reference("without-approval.operate");
    let agent = tool_calls(&reference);
    let answers = tool_results(&reference);
    o.send(agent[0]);
    let (outcome, answered) = o.ended(1).await;
    assert!(
        matches!(
            outcome,
            Outcome::Performed {
                approval: Approval::WithoutApproval,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(masked_eq(answers[0], &answered), "{answered}");
    o.send(agent[1]);
    let (outcome, answered) = o.ended(2).await;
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
    assert!(masked_eq(answers[1], &answered), "{answered}");
    o.h.settle();
    let got = journal(&o.engine);
    assert_eq!(without_digests(&got[1]), without_digests(start), "{got:?}");
    assert_eq!(got[2], requests[2], "the stop the engine received: {got:?}");
    o.leave();
}

/// The palette's or the panel's `shell.run.start` as the person runs it, in the main window.
fn person_runs(o: &mut super::Operated, id: &str) -> Result<(), hbs_shell::ShellError> {
    let shell = o.h.read(|a, _| a.shell().unwrap());
    let result =
        o.h.main_window()
            .update(|w, cx| shell.update(cx, |s, cx| s.run_command(id, w, cx)));
    o.h.settle();
    result
}

/// ACC-7.13: while the card of an operation's start waits for approval, the person starts a run
/// of their own; the person's [허용] then meets the availability asked again right before the
/// start, `쓸 수 없음(다른 실행이 진행 중임)`, and no second start goes to the engine. Catches a
/// start judged only before the approval, and a second run started over the person's.
#[gpui::test]
async fn a_persons_start_meanwhile_makes_the_allowed_start_unavailable(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::runs::a_persons_start_meanwhile_makes_the_allowed_start_unavailable",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = script("held-run.script");
    let mut o = operated(cx, "aic-p-meanwhile", b"language = 'ko'\n", Some(&engine)).await;
    o.send(&hand("c-start-welcome", &[]));
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    // The person's start: `shell.run.start` opens the run settings, the person confirms.
    person_runs(&mut o, hbs_shell::RUN_START).unwrap();
    let view = o.h.read(|a, _| a.run_settings().unwrap());
    view.update(&mut o.h.cx, |v, cx| {
        v.select_scope(hbs_runs::RunScope::File, cx)
    })
    .unwrap();
    o.h.main_window()
        .update(|w, cx| view.update(cx, |v, cx| v.confirm(w, cx)))
        .unwrap();
    o.h.settle();
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        r.snapshot()
            .current
            .as_ref()
            .is_some_and(|run| run.engine_run.is_some())
    })
    .await;
    let started = journal(&o.engine).len();
    o.answer(1, CardAnswer::Allow);
    let (outcome, _) = o.ended(1).await;
    assert_eq!(super::unavailable_ko(&outcome), "다른 실행이 진행 중임");
    o.h.settle();
    assert_eq!(journal(&o.engine).len(), started, "no second start");
    person_runs(&mut o, hbs_shell::RUN_STOP).unwrap();
    o.leave();
}

/// Judgment on UXR-RUN's request 2 (package UXR-RUN2): while the person's direct start is being
/// prepared (its review of an accepted energizing line waits on the run panel; no run is in
/// progress), the panel's [시작], the palette's start commands and an AI operation's start all say
/// the one fact `실행 시작을 준비하는 중` / `Preparing to start the run`, never `다른 실행이 진행
/// 중임`, and no start goes to the engine. Catches a start being prepared told as another run in
/// progress, and one of the three places saying other words than the others.
#[gpui::test]
async fn a_start_being_prepared_says_so_on_the_panel_the_palette_and_to_the_agent(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "aic_p::runs::a_start_being_prepared_says_so_on_the_panel_the_palette_and_to_the_agent",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = script("allowed.script");
    let mut o = operated(cx, "aic-p-preparing", b"language = 'ko'\n", Some(&engine)).await;
    accept_energizing(&mut o);
    let panel = o.h.read(|a, _| a.run_panel().unwrap());
    let file: std::sync::Arc<Path> = std::sync::Arc::from(o.project.join("welcome.hbt").as_path());
    let started =
        o.h.cx
            .update(|cx| panel.update(cx, |p, cx| p.start_direct(file, None, false, cx)));
    assert!(started.is_ok(), "{started:?}");
    o.h.settle();
    assert!(
        o.h.read(|a, cx| a
            .models()
            .runs()
            .unwrap()
            .read(cx)
            .snapshot()
            .current
            .is_none()),
        "no run is in progress: the start waits for its review"
    );
    // The panel's judgment, in both languages.
    let reason =
        o.h.read(|_, cx| panel.read(cx).start_reason(cx))
            .unwrap_or_else(|| panic!("the panel's start is on while a start is prepared"));
    assert_eq!(reason.korean, "실행 시작을 준비하는 중");
    assert_eq!(reason.english, "Preparing to start the run");
    // The palette's start commands, as the person runs them.
    for id in ["hbstudio.debug.start", hbs_shell::RUN_START] {
        let Err(hbs_shell::ShellError::Unavailable { reason, .. }) = person_runs(&mut o, id) else {
            panic!("{id} ran while a start is prepared");
        };
        assert_eq!(
            reason.text_in(hbs_ui::UiLanguage::Korean),
            "실행 시작을 준비하는 중",
            "{id}"
        );
    }
    // An AI operation's start: its card ends with the same words, asking no approval.
    o.send(&hand("c-start-preparing", &[]));
    let (outcome, answered) = o.ended(1).await;
    assert_eq!(super::unavailable_ko(&outcome), "실행 시작을 준비하는 중");
    assert!(
        masked_eq(&hand("r-start-preparing", &[]), &answered),
        "{answered}"
    );
    o.h.settle();
    assert!(journal(&o.engine).len() < 2, "no start went to the engine");
    o.leave();
}

/// The person accepted the welcome test's third line as energizing (the review's record, as
/// `Runs::note_reviewed` keeps it after the review's acceptance).
pub(crate) fn accept_energizing(o: &mut super::Operated) {
    let file = hbs_runs::RunInputFile {
        path: o.project.join("welcome.hbt").as_path().into(),
        digest: hbs_schema::Digest::new(WELCOME_SHA256).unwrap(),
    };
    let accepted = hbs_runs::reviewed_input::ReviewedRunInput {
        file: file.clone(),
        lines: std::sync::Arc::from([hbs_runs::reviewed_input::ReviewedLine {
            file,
            line: std::num::NonZeroU32::new(3).unwrap(),
            text: "    wait 1 ms".into(),
            impact: hbs_runs::reviewed_input::RunImpact::Energize,
        }]),
    };
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.update(&mut o.h.cx, |r, cx| r.note_reviewed(accepted, cx));
    o.h.settle();
}
/// The digest of [`super::WELCOME`], by hand (`sha256` of its bytes).
const WELCOME_SHA256: &str =
    "sha256:b2a7d4db3cf875ac6c54f2454a504faf67b1401ddf0409f1f600a28a949394b5";

/// ACC-7.12, fix round 4's F1: a line the person accepted from a review as energizing makes the
/// next run of its file ask the pre-run confirmation, setting 11 does not skip it, and it is shown
/// to the person on the run panel (drawn with no settings window open): the card waits
/// (`실행 전 확인 기다림`) and no start goes; the person's [취소] ends it `수행하지 못함(실행 전 확인
/// 취소)` with no start; on the next card the person's [확인하고 실행] starts the run. Catches
/// setting 11 taken for the person's confirmation, a confirmation drawn nowhere (the person
/// cannot answer it), a start before the answer, and a cancel taken for a start.
#[gpui::test]
async fn an_accepted_energizing_line_asks_before_the_run_even_without_approval(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "aic_p::runs::an_accepted_energizing_line_asks_before_the_run_even_without_approval",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = script("allowed.script");
    let mut o = operated(
        cx,
        "aic-p-prerun",
        b"language = 'ko'\nagent_operations_without_approval = true\n",
        Some(&engine),
    )
    .await;
    accept_energizing(&mut o);

    let allowed = reference("allowed-simulation.operate");
    // Card 1: the person cancels the confirmation the panel shows.
    o.send(tool_calls(&allowed)[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingPreRun(_)))
        .await;
    assert!(journal(&o.engine).len() < 2, "no start before the answer");
    // The panel came forward with the review's focus: Escape is its [취소].
    crate::scenario::press(&mut o.h, "escape");
    o.h.settle();
    let (outcome, _) = o.ended(1).await;
    assert_eq!(super::could_not_ko(&outcome), "실행 전 확인 취소");
    o.h.settle();
    assert!(journal(&o.engine).len() < 2, "no start after the cancel");
    // Card 2: the person confirms it; the run starts.
    accept_energizing(&mut o);
    o.send(&hand("c-start-welcome", &[]));
    o.until(2, |s| {
        matches!(s, CardState::AwaitingPreRun(_) | CardState::Ended(_))
    })
    .await;
    // The first focus is [취소]; Tab goes to [확인하고 실행], Enter presses it.
    crate::scenario::press(&mut o.h, "tab");
    crate::scenario::press(&mut o.h, "enter");
    o.h.settle();
    let (outcome, _) = o.ended(2).await;
    assert!(
        matches!(
            outcome,
            Outcome::Performed {
                approval: Approval::WithoutApproval,
                ..
            }
        ),
        "{outcome:?}"
    );
    o.h.settle();
    assert_eq!(
        journal(&o.engine).len(),
        lines(&engine, "> ").len(),
        "the start (and the session's end) after the person's answer"
    );
    o.leave();
}

//! `allowed-simulation.operate`, `without-approval.operate` (ACC-7.10, ACC-7.12): the run panel's
//! start of an operation says who started it, and the first stop is the panel's [정지].
use super::{
    lines, masked_eq, operated, reference, script, tool_calls, tool_results, without_digests,
};
use gpui::TestAppContext;
use hbs_assist::operate::{Approval, CardAnswer, CardState, Outcome};
use std::fs;
use std::path::Path;

/// The requests the replay engine received, masked, without the heartbeats; none before it ran.
fn journal(program: &Path) -> Vec<String> {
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
    o.server
        .write(format!("{}\n", tool_calls(&allowed)[0]).as_bytes());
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
    o.server.write(format!("{}\n", agent[0]).as_bytes());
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
    o.server.write(format!("{}\n", agent[1]).as_bytes());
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

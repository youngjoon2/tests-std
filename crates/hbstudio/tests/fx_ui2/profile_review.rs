//! FR-ALL-04 end to end: an AI proposal that changes only the DUT profile can raise what the
//! test does (here it adds the feature a skipped test needs, so the test's `main.on` and its
//! setpoint run). Once the person accepts it, the next run that uses those profile bytes lists
//! the test's raised lines for confirmation. The agent is the scripted peer of stage 6; the test
//! writes the agent's copy as the agent would.
use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_assist::{Agent, AssistEvent, Phase};
use hbs_runs::reviewed_input::{InputMatch, RunImpact};
use hbs_view_conversation::{ConversationAction as Chat, ConversationPanel};
use hbs_view_review::ReviewAction;
use hbs_workspace::{NavTarget, Target};
use std::{fs, path::Path, sync::Arc, time::Duration};

const TEST: &[u8] = b"uses supply main\n\ntest Sleep supply\n  needs deep_sleep\n  step Power\n    main.set voltage=12V limit=1A\n    main.on\n  teardown\n    main.off\n";

fn send(h: &mut AppHarness, p: &Entity<ConversationPanel>, e: Chat) {
    p.update(&mut h.cx, |_, cx| cx.emit(e));
    h.settle();
}

#[gpui::test]
async fn an_accepted_profile_change_lists_the_tests_raised_lines_before_the_next_run(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "fx_ui2::profile_review::an_accepted_profile_change_lists_the_tests_raised_lines_before_the_next_run",
        hbs_testkit::Limits {
            case: Duration::from_secs(65),
            reap: Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-ui2-profile-review");
    let inputs = crate::support::engine::install(&scratch);
    let binary = std::env::current_exe().unwrap();
    let built = binary.parent().and_then(Path::parent).unwrap();
    let agent = scratch.root().join("example-agent.exe");
    fs::copy(built.join("hbs-peer.exe"), &agent).unwrap();
    fs::copy(
        built.join("hbs_knowledge_mcp.exe"),
        scratch.root().join("install").join("hbs_knowledge_mcp.exe"),
    )
    .unwrap();
    let settings = format!("copilot_path = '{}'\n", agent.display());
    scratch.write(&scratch.settings_file(), settings.as_bytes());
    scratch.write(
        &hbs_testkit::peer::script_path(&agent),
        include_bytes!("../../../../fixtures/s6/scenario/review.script"),
    );
    let project = scratch.root().join("review-project");
    let path = project.join("example.hbt");
    scratch.write(&path, TEST);
    let dut = project.join("ecu_a.dut.toml");
    for name in ["ecu_a.dut.toml", "ecu_a.sim.toml"] {
        scratch.write(
            &project.join(name),
            &fs::read(scratch.project_path(&format!("duts/{name}"))).unwrap(),
        );
    }
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|s, cx| s.open_folder(&project, cx)).unwrap();
    h.settle();
    h.update(|a, cx| {
        a.models().context().update(cx, |c, cx| {
            c.set(
                Some(dut.as_path().into()),
                None,
                Some(Target::Simulation),
                cx,
            )
        });
        a.open_document(&dut, NavTarget::Start, cx);
        a.open_document(&path, NavTarget::Start, cx);
    });
    h.settle();
    let (panel, review, model, docs, runs) = h.read(|a, _| {
        (
            a.conversation_panel().unwrap(),
            a.review_panel().unwrap(),
            a.models().assist().clone(),
            a.models().documents().clone(),
            a.models().runs().unwrap().clone(),
        )
    });
    let id_of = |h: &AppHarness, at: &Path| {
        h.cx.read(|cx| {
            let docs = docs.read(cx);
            docs.ids()
                .into_iter()
                .find(|id| docs.snapshot(*id).is_some_and(|s| s.path.as_ref() == at))
                .unwrap()
        })
    };
    let (dut_id, test_id) = (id_of(&h, &dut), id_of(&h, &path));
    send(&mut h, &panel, Chat::Choose(Agent::Copilot));
    let ticket = model.read_with(&h.cx, |m, _| match &m.conversation().phase {
        Phase::Confirm { ticket, .. } => ticket.clone(),
        other => panic!("{other:?}"),
    });
    send(&mut h, &panel, Chat::Confirm(ticket));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Ready(_) => true,
            Phase::Unavailable(e) => panic!("{}", e.text(hbs_assist::Language::English)),
            _ => false,
        })
        .await;
    send(&mut h, &panel, Chat::ChooseAttachments);
    panel
        .condition::<Chat>(&h.cx, |p, _| p.offered_attachments().is_some())
        .await;
    let profile = panel.read_with(&h.cx, |p, _| {
        p.offered_attachments()
            .unwrap()
            .iter()
            .find(|c| c.name.ends_with(".dut.toml") && c.redacted)
            .unwrap()
            .id
    });
    send(&mut h, &panel, Chat::ToggleAttachment(profile));
    send(&mut h, &panel, Chat::Submit("review".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| !m.conversation().permissions.is_empty())
        .await;
    // The agent adds the feature the skipped test needs; the test itself does not change.
    let root = scratch.root().join("local").join("conversations");
    let session = fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
    let copy = session.join("edits").join("ecu_a.dut.toml");
    let text = fs::read_to_string(&copy).unwrap();
    let before = "\"features\" = [\"sleep_mode\"]";
    assert!(text.contains(before), "{text}");
    fs::write(
        &copy,
        text.replace(before, "\"features\" = [\"sleep_mode\", \"deep_sleep\"]"),
    )
    .unwrap();
    let token = model.read_with(&h.cx, |m, _| m.conversation().permissions[0].token);
    send(&mut h, &panel, Chat::Select(token, "once".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            !m.review().rows.is_empty() || matches!(m.conversation().phase, Phase::Unavailable(_))
        })
        .await;
    let basis = model.read_with(&h.cx, |m, _| m.review());
    let row = basis
        .rows
        .iter()
        .position(|r| r.selectable && r.individual)
        .unwrap_or_else(|| {
            panic!(
                "the raising change asks for its own confirmation: {:?}",
                basis.rows
            )
        });
    review.update(&mut h.cx, |_, cx| {
        cx.emit(ReviewAction::Accept {
            basis: basis.clone(),
            row,
            confirmed: true,
        })
    });
    model
        .condition::<AssistEvent>(&h.cx, |m, _| !Arc::ptr_eq(&m.review(), &basis))
        .await;
    h.settle();
    let (profile_text, test_text) = docs.read_with(&h.cx, |d, _| {
        (
            d.snapshot(dut_id).unwrap().text.clone(),
            d.snapshot(test_id).unwrap().text.clone(),
        )
    });
    assert!(
        std::str::from_utf8(profile_text.as_bytes())
            .unwrap()
            .contains("deep_sleep")
    );
    assert_eq!(test_text.as_bytes(), TEST, "the test did not change");
    // The next run uses the test as saved and the profile as accepted (it saves it first).
    let file = |at: &Path, text: &hbs_text::TextDocument| hbs_runs::RunInputFile {
        path: at.into(),
        digest: hbs_assist::proposal::digest(text),
    };
    let request = hbs_runs::RunRequest {
        target: hbs_runs::RunTarget::Simulated,
        file: file(&path, &test_text),
        scope: hbs_runs::RunScope::File,
        profile_chain: Arc::from([file(&dut, &profile_text)]),
        inputs: Arc::from([file(&path, &test_text), file(&dut, &profile_text)]),
        input_digest: hbs_assist::proposal::digest(&test_text),
        out: project.join("runs").into(),
    };
    let shown = runs
        .update(&mut h.cx, |r, _| r.run_review(&request, false))
        .unwrap_or_else(|| {
            panic!("the next run skipped the review of the accepted profile change")
        });
    assert_eq!(shown.entries.len(), 1);
    let (entry, matched) = &shown.entries[0];
    assert_eq!(*matched, InputMatch::SameBytes);
    assert_eq!(entry.file.path.as_ref(), dut.as_path());
    let lines: Vec<_> = entry
        .lines
        .iter()
        .map(|l| {
            (
                l.file.path.as_ref() == path.as_path(),
                l.line.get(),
                l.text.as_ref(),
                l.impact,
            )
        })
        .collect();
    assert!(
        lines.contains(&(true, 7, "    main.on", RunImpact::Energize)),
        "{lines:?}"
    );
    send(&mut h, &panel, Chat::Close);
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            matches!(m.conversation().phase, Phase::Closed)
        })
        .await;
    drop(h);
    scratch.finish();
}

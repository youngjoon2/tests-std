//! End-to-end from a normal Studio panel event through the scripted ACP process.
use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_assist::{Agent, AssistEvent, Phase};
use hbs_view_conversation::{ConversationAction as Chat, ConversationPanel};
use hbs_view_review::ReviewAction;
use hbs_workspace::{NavTarget, Target};
use std::{fs, path::Path, sync::Arc, time::Duration};
const BEFORE: &[u8] = include_bytes!("../../../../fixtures/s6/scenario/before.hbt");
const ELIGIBLE: &[u8] = include_bytes!("../../../../fixtures/s6/scenario/eligible.hbt");
const PROPOSED: &[u8] = include_bytes!("../../../../fixtures/s6/scenario/proposed.hbt");
fn send(h: &mut AppHarness, p: &Entity<ConversationPanel>, e: Chat) {
    p.update(&mut h.cx, |_, cx| cx.emit(e));
    h.settle();
}
#[gpui::test]
async fn a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "stage6::a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation",
        hbs_testkit::Limits {
            case: Duration::from_secs(65),
            reap: Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("conversation-review");
    let inputs = crate::support::engine::install(&scratch);
    let binary = std::env::current_exe().unwrap();
    let built = binary.parent().and_then(Path::parent).unwrap();
    let agent = scratch.root().join("example-agent.exe");
    fs::copy(built.join("hbs-peer.exe"), &agent).unwrap();
    fs::copy(
        built.join("hbs_knowledge_mcp.exe"),
        scratch.root().join("install/hbs_knowledge_mcp.exe"),
    )
    .unwrap();
    scratch.write(
        &scratch.settings_file(),
        format!("copilot_path = '{}'\n", agent.display()).as_bytes(),
    );
    scratch.write(
        &hbs_testkit::peer::script_path(&agent),
        include_bytes!("../../../../fixtures/s6/scenario/review.script"),
    );
    let project = scratch.root().join("review-project");
    let path = project.join("example.hbt");
    scratch.write(&path, BEFORE);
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
    let (panel, review, model, docs, station, runs) = h.read(|a, _| {
        (
            a.conversation_panel().unwrap(),
            a.review_panel().unwrap(),
            a.models().assist().clone(),
            a.models().documents().clone(),
            a.models().station().unwrap().clone(),
            a.models().runs().unwrap().clone(),
        )
    });
    model.read_with(&h.cx, |m, _| {
        let why = m.unavailable_agent(hbs_assist::Agent::Claude).unwrap();
        assert_eq!(
            why.unavailable(hbs_assist::Language::Korean),
            "쓸 수 없음(에이전트 경로가 비어 있음)"
        );
        assert!(m.unavailable_agent(hbs_assist::Agent::Copilot).is_none());
    });
    let id = h.cx.read(|cx| {
        let docs = docs.read(cx);
        docs.ids()
            .into_iter()
            .find(|id| docs.snapshot(*id).is_some_and(|s| s.path.as_ref() == path))
            .unwrap()
    });
    assert!(!hbs_testkit::peer::journal_path(&agent).exists());
    send(&mut h, &panel, Chat::Choose(Agent::Copilot));
    let ticket = model.read_with(&h.cx, |m, _| match &m.conversation().phase {
        Phase::Confirm { ticket, .. } => ticket.clone(),
        other => panic!("{other:?}"),
    });
    assert!(!hbs_testkit::peer::journal_path(&agent).exists());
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
    let file = panel.read_with(&h.cx, |p, _| {
        let choices = p.offered_attachments().unwrap();
        assert!(
            choices
                .iter()
                .any(|c| c.name.ends_with(".dut.toml") && c.redacted)
        );
        assert!(
            choices
                .iter()
                .any(|c| c.name == "example.hbt" && !c.redacted)
        );
        p.offered_attachments()
            .unwrap()
            .iter()
            .find(|r| r.name == "example.hbt")
            .unwrap()
            .id
    });
    send(&mut h, &panel, Chat::ToggleAttachment(file));
    send(&mut h, &panel, Chat::Submit("review".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| !m.conversation().permissions.is_empty())
        .await;
    let root = scratch.root().join("local/conversations");
    let session = fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
    let copy = session.join("edits/example.hbt");
    assert_eq!(fs::read(&copy).unwrap(), BEFORE);
    fs::write(&copy, PROPOSED).unwrap();
    assert_eq!(fs::read(&path).unwrap(), BEFORE);
    let token = model.read_with(&h.cx, |m, _| m.conversation().permissions[0].token);
    send(&mut h, &panel, Chat::Select(token, "once".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            !m.review().rows.is_empty() || matches!(m.conversation().phase, Phase::Unavailable(_))
        })
        .await;
    let basis = model.read_with(&h.cx, |m, _| m.review());
    assert_eq!(
        basis
            .rows
            .iter()
            .map(|r| (r.selectable, r.individual))
            .collect::<Vec<_>>(),
        [(true, false), (true, true)],
        "{:?}",
        basis.rows
    );
    assert_eq!(
        docs.read_with(&h.cx, |d, _| d.snapshot(id).unwrap().text.clone())
            .as_bytes(),
        BEFORE
    );
    review.update(&mut h.cx, |_, cx| {
        cx.emit(ReviewAction::AcceptAll {
            basis: basis.clone(),
        })
    });
    model
        .condition::<AssistEvent>(&h.cx, |m, _| !Arc::ptr_eq(&m.review(), &basis))
        .await;
    assert_eq!(
        docs.read_with(&h.cx, |d, _| d.snapshot(id).unwrap().text.clone())
            .as_bytes(),
        ELIGIBLE
    );
    let next = model.read_with(&h.cx, |m, _| m.review());
    assert_eq!(next.rows.len(), 1);
    assert!(next.rows[0].individual);
    review.update(&mut h.cx, |_, cx| {
        cx.emit(ReviewAction::Accept {
            basis: next.clone(),
            row: 0,
            confirmed: true,
        })
    });
    model
        .condition::<AssistEvent>(&h.cx, |m, _| !Arc::ptr_eq(&m.review(), &next))
        .await;
    assert_eq!(
        docs.read_with(&h.cx, |d, _| d.snapshot(id).unwrap().text.clone())
            .as_bytes(),
        PROPOSED
    );
    assert_eq!(fs::read(&path).unwrap(), BEFORE);
    assert_eq!(station.read_with(&h.cx, |s, _| s.snapshot().generation), 0);
    assert!(runs.read_with(&h.cx, |r, _| r.snapshot().last.is_none()));
    assert_eq!(
        docs.update(&mut h.cx, |d, cx| d.undo(id, cx))
            .unwrap()
            .text
            .as_bytes(),
        ELIGIBLE
    );
    assert_eq!(
        docs.update(&mut h.cx, |d, cx| d.redo(id, cx))
            .unwrap()
            .text
            .as_bytes(),
        PROPOSED
    );
    h.settle();
    crate::scenario::focus_view(&mut h, id);
    crate::scenario::press(&mut h, "f4");
    h.settle();
    let dialog = h.read(|a, _| a.run_settings().unwrap());
    dialog
        .update(&mut h.cx, |v, cx| {
            v.select_scope(hbs_runs::RunScope::File, cx)
        })
        .unwrap();
    let mut w = h.main_window();
    w.update(|w, cx| dialog.update(cx, |d, cx| d.confirm(w, cx)))
        .unwrap();
    h.settle();
    assert_eq!(
        dialog.read_with(&h.cx, |v, _| v.frame().confirm),
        Some(hbs_view_run::ConfirmState::Working(
            hbs_view_run::WorkStep::Review
        ))
    );
    assert_eq!(station.read_with(&h.cx, |s, _| s.snapshot().generation), 0);
    crate::scenario::press(&mut h, "tab");
    crate::scenario::press(&mut h, "enter");
    runs.condition::<hbs_runs::RunsEvent>(&h.cx, |r, _| {
        r.snapshot()
            .current
            .as_ref()
            .is_some_and(|v| v.phase == hbs_runs::Phase::Ended)
    })
    .await;
    let completed = runs.read_with(&h.cx, |r, _| r.snapshot().current.clone().unwrap());
    assert_eq!(completed.request.target, hbs_runs::RunTarget::Simulated);
    assert!(completed.folder.is_some(), "{:?}", completed.outcome);
    assert_eq!(fs::read(&path).unwrap(), PROPOSED);
    send(&mut h, &panel, Chat::Close);
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Closed => true,
            Phase::Unavailable(e) => panic!("{}", e.text(hbs_assist::Language::English)),
            _ => false,
        })
        .await;
    assert_eq!(
        fs::read_dir(root).unwrap().count(),
        0,
        "session directories must be reaped"
    );
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&agent)).unwrap();
    assert!(journal.contains("session/prompt"));
    assert!(journal.contains("selected"));
    assert!(journal.contains("hbs_knowledge_mcp.exe"));
    drop(h);
    scratch.finish();
}

mod author;

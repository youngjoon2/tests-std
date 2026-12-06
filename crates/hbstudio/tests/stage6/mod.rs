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
/// Activates the tab of the document `id` and focuses its view, so that a key reaches the
/// shell's key context through that view (FX-BRK request 3, package FX-GEN-W2): which of two
/// documents opened at once ends active depends on the order the background work ends in, and
/// a key pressed into a view whose tab is not shown reaches nothing.
fn show(h: &mut AppHarness, id: hbs_workspace::DocumentId) {
    let tab = h.read(|a, _| a.tab_of(id)).unwrap();
    let shell = crate::scenario::shell(h);
    h.main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.activate_tab(&tab, w, cx)))
        .unwrap();
    h.settle();
    crate::scenario::focus_view(h, id);
}
#[gpui::test]
async fn a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation(
    cx: &mut TestAppContext,
) {
    review_scenario(
        cx,
        Agent::Copilot,
        "stage6::a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation",
    )
    .await;
}
#[gpui::test]
async fn codex_confirmation_matches_the_actual_child_arguments_and_environment(
    cx: &mut TestAppContext,
) {
    review_scenario(
        cx,
        Agent::Codex,
        "stage6::codex_confirmation_matches_the_actual_child_arguments_and_environment",
    )
    .await;
}
async fn review_scenario(cx: &mut TestAppContext, selected: Agent, case: &str) {
    if hbs_testkit::supervise(
        case,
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
        scratch.root().join("install").join("hbs_knowledge_mcp.exe"),
    )
    .unwrap();
    let entry = scratch.root().join("example-env-probe.js");
    let cli = scratch.root().join("example-cli.exe");
    scratch.write(&entry, b"test-only argument");
    scratch.write(&cli, b"test-only path");
    let settings = format!(
        "copilot_path = '{}'\ncodex_node_path = '{}'\ncodex_entry_path = '{}'\ncodex_cli_path = '{}'\n",
        agent.display(),
        agent.display(),
        entry.display(),
        cli.display()
    );
    scratch.write(&scratch.settings_file(), settings.as_bytes());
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
    // The profile's tab active, as the two opens above leave it when the background work ends in
    // the other order (FX-BRK request 3): the keys below reach the shell through `show`.
    let profile_id = h.cx.read(|cx| {
        let docs = docs.read(cx);
        docs.ids()
            .into_iter()
            .find(|id| docs.snapshot(*id).is_some_and(|s| s.path.as_ref() == dut))
            .unwrap()
    });
    show(&mut h, profile_id);
    assert!(!hbs_testkit::peer::journal_path(&agent).exists());
    send(&mut h, &panel, Chat::Choose(selected));
    let (ticket, preview) = model.read_with(&h.cx, |m, _| match &m.conversation().phase {
        Phase::Confirm { ticket, preview } => (ticket.clone(), preview.clone()),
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
        // The redacted profile names what its copy hides, from the profile's own keys
        // (FR-UXB-32): never the two it carries.
        let profile = choices
            .iter()
            .find(|c| c.name.ends_with(".dut.toml") && c.redacted)
            .unwrap();
        let hidden = profile
            .hidden
            .as_deref()
            .unwrap_or_else(|| panic!("the hidden fields of {} were not read", profile.name));
        assert!(
            !hidden.is_empty()
                && hidden.iter().any(|k| k.as_ref() == "name")
                && hidden
                    .iter()
                    .all(|k| k.as_ref() != "features" && k.as_ref() != "var"),
            "{hidden:?}"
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
    let root = scratch.root().join("local").join("conversations");
    let session = fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
    let copy = session.join("edits/example.hbt");
    assert_eq!(fs::read(&copy).unwrap(), BEFORE);
    fs::write(&copy, PROPOSED).unwrap();
    let extra = copy.with_file_name("extra-example.txt");
    fs::write(&extra, b"").unwrap();
    assert_eq!(fs::read(&path).unwrap(), BEFORE);
    let token = model.read_with(&h.cx, |m, _| m.conversation().permissions[0].token);
    send(&mut h, &panel, Chat::Select(token, "once".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            !m.review().rows.is_empty() || matches!(m.conversation().phase, Phase::Unavailable(_))
        })
        .await;
    model.read_with(&h.cx, |m, _| {
        let state = m.conversation();
        let row = state
            .rows
            .iter()
            .find(|row| {
                row.caption.english == "Copy collection" && row.body.contains("extra-example.txt")
            })
            .expect("collected extra file");
        assert_eq!(
            row.body_in(hbs_assist::Language::English).as_ref(),
            format!("File · {} · 0 bytes", extra.display())
        );
        assert_eq!(
            row.body_in(hbs_assist::Language::Korean).as_ref(),
            format!("파일 · {} · 0바이트", extra.display())
        );
    });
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
    if selected == Agent::Copilot {
        let before = model.read_with(&h.cx, |m, _| m.conversation().rows.len());
        review.update(&mut h.cx, |_, cx| {
            cx.emit(ReviewAction::Accept {
                basis: basis.clone(),
                row: 1,
                confirmed: false,
            })
        });
        model
            .condition::<AssistEvent>(&h.cx, |m, _| {
                m.conversation()
                    .rows
                    .iter()
                    .skip(before)
                    .any(|row| row.caption.english == "Conversation notice")
            })
            .await;
        model.read_with(&h.cx, |m, _| {
            let state = m.conversation();
            let row = state
                .rows
                .iter()
                .skip(before)
                .find(|row| row.caption.english == "Conversation notice")
                .unwrap();
            assert_eq!(
                row.body_in(hbs_assist::Language::English).as_ref(),
                "Individual confirmation required"
            );
            assert_eq!(
                row.body_in(hbs_assist::Language::Korean).as_ref(),
                "개별 확인 필요"
            );
            assert!(Arc::ptr_eq(&basis, &m.review()));
        });
    }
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
    // The person confirms the next fragment once the accepted edit is analysed: a review
    // whose inputs are still being analysed is refused as changed (`Review inputs changed`).
    h.settle();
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
    show(&mut h, id);
    crate::scenario::press(&mut h, "f4");
    h.settle();
    crate::scenario::press(&mut h, "escape");
    h.settle();
    assert!(h.read(|a, _| a.run_settings().is_none()));
    show(&mut h, id);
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
    assert_eq!(Path::new(preview.executable.as_ref()), agent);
    let args: Vec<_> = journal
        .lines()
        .filter_map(|l| l.strip_prefix(hbs_testkit::peer::JOURNAL_ARG_PREFIX))
        .collect();
    assert_eq!(
        args,
        preview
            .arguments
            .iter()
            .map(|a| a.as_str())
            .collect::<Vec<_>>()
    );
    let vars: Vec<_> = journal
        .lines()
        .filter_map(|l| l.strip_prefix("# env "))
        .collect();
    assert_eq!(
        vars,
        preview
            .options
            .iter()
            .map(|a| a.as_str())
            .collect::<Vec<_>>()
    );
    if selected == Agent::Codex {
        assert_eq!(args, [entry.to_str().unwrap()]);
        assert_eq!(vars.len(), 2);
    } else {
        assert_eq!(args, ["--acp"]);
    }
    // Windows paths cannot contain a quote or a control character in these fixtures.
    let quoted = |p: &Path| format!("\"{}\"", p.to_str().unwrap().replace('\\', "\\\\"));
    let expected = include_str!("../../../../fixtures/s6/scenario/review.script")
        .replace("%EDIT_DIR%", &quoted(&session.join("edits")))
        .replace(
            "%SNAPSHOT%",
            &quoted(&session.join("knowledge").join("snapshot.json")),
        )
        .replace(
            "%SERVER%",
            &quoted(&scratch.root().join("install").join("hbs_knowledge_mcp.exe")),
        );
    assert_eq!(
        journal
            .lines()
            .filter(|l| !l.starts_with('#'))
            .collect::<Vec<_>>(),
        expected
            .lines()
            .filter_map(|l| l.strip_prefix("> "))
            .collect::<Vec<_>>()
    );
    drop(h);
    scratch.finish();
}

mod author;

#[test]
fn a_conversation_keeps_its_first_knowledge_snapshot_after_disk_replacement() {
    let limits = hbs_testkit::Limits {
        case: Duration::from_secs(30),
        reap: Duration::from_secs(5),
    };
    if hbs_testkit::supervise(
        "stage6::a_conversation_keeps_its_first_knowledge_snapshot_after_disk_replacement",
        limits,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("knowledge-snapshot");
    let snapshot = scratch.root().join("conversation-snapshot.json");
    scratch.write(
        &snapshot,
        include_bytes!("../../../../fixtures/s6/knowledge/snapshot-v2.json"),
    );
    let exe = std::env::current_exe().unwrap();
    let server = exe
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .join("hbs_knowledge_mcp.exe");
    let mut child = hbs_testkit::start_bounded(
        &server,
        &["--snapshot".into(), snapshot.as_os_str().into()],
        scratch.root(),
        b"",
        limits,
    );
    let script = include_str!("../../../../fixtures/s6/knowledge/read-only-v2.jsonl");
    for (i, line) in script.lines().take(5).enumerate() {
        let request = format!("{line}\n");
        child.write(request.as_bytes());
        if i == 2 {
            continue;
        }
        let first = child.read_line();
        if i == 4 {
            assert!(String::from_utf8_lossy(&first).contains("850 rpm"));
            scratch.write(&snapshot, b"changed after initialization");
            child.write(request.as_bytes());
            assert_eq!(child.read_line(), first);
        }
    }
    child.close_input();
    assert_eq!(child.finish().exit_code, Some(0));
}

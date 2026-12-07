//! Package UXR-W3N (contract change UXR-C4, ADR 0072 decision 3, `ux.md` 8.2 and 11; ACC-7.48,
//! ACC-7.49) in the app: the review's source line and the question of [모두 거절] in the shell,
//! the way to the waiting card, the closed conversations kept in memory only, the settings
//! window's [찾아보기…] and the commands' palette rows. The conversation is driven by the
//! scripted stand-in agent `fixtures/s6/scenario/review.script`, as `fx_ai2` drives it; no real
//! AI agent runs.

use crate::scenario::{self as editor, caret, line_of, run_title};
use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, Focusable, TestAppContext};
use hbs_assist::{Agent, AgentInputs, Assist, AssistEvent, CodexPaths, Language, Phase};
use hbs_view_conversation::{ConversationAction as Chat, ConversationPanel};
use hbs_view_settings::SettingsViewEvent;
use hbs_workspace::{NavTarget, SettingKey, SettingState, SettingValue, Target};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

const BEFORE: &[u8] = include_bytes!("../../../../fixtures/s6/scenario/before.hbt");
const ONE_TURN: &[u8] = include_bytes!("../../../../fixtures/s6/scenario/review.script");
/// The agent's edit: step `Delay` waits 2 ms (line 5), step `Power` waits 4 ms (line 8).
const BOTH: &[u8] = b"uses supply main\n\ntest Review\n  step Delay\n    wait 2 ms\n  step Power\n    main.set voltage=12V limit=1A\n    wait 4 ms\n  teardown\n    main.off\n";

fn send(h: &mut AppHarness, p: &Entity<ConversationPanel>, e: Chat) {
    p.update(&mut h.cx, |_, cx| cx.emit(e));
    h.settle();
}

/// The palette's reason for the row `title`; `None` when it is on.
fn reason(h: &mut AppHarness, title: &str) -> Option<String> {
    crate::fx_ui3::palette::reason(h, title)
}

/// A launch line of `agent` the model takes (its paths are not run: the model opens nothing).
fn line(agent: Agent) -> hbs_assist::Line {
    let root = Path::new(r"C:\EXAMPLE");
    agent
        .resolve(AgentInputs::<()> {
            claude: Ok(root.join("example.exe")),
            copilot: Ok(root.join("example.exe")),
            codex: Ok(CodexPaths {
                node: root.join("node.exe"),
                entry: root.join("entry.js"),
                cli: root.join("codex.exe"),
            }),
            local_app_data: Ok(root.join("local")),
        })
        .unwrap()
}

/// Every file under `root` but those under `except`, recursively.
fn files_under(root: &Path, except: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.starts_with(except) {
            continue;
        }
        if path.is_dir() {
            files_under(&path, except, out);
        } else {
            out.push(path);
        }
    }
}

/// ACC-7.49 (closed conversations, and the operation channel): a conversation followed by a new
/// one is in the palette's list `대화: 닫은 대화 열기` and is read there; nothing of it is
/// written outside the conversations' folder, and an app started again has none. The palette
/// rows of the three new commands say why they are off. The AI operation table holds its
/// thirty-five operations. Catches a closed conversation kept on disk or across a start, a
/// command on with nothing to do, and an operation added for the new commands.
#[gpui::test]
fn closed_conversations_are_read_in_this_run_only(
    cx_a: &mut TestAppContext,
    cx_b: &mut TestAppContext,
) {
    const NOTE: &str = "EXAMPLE-CLOSED-NOTE";
    let scratch = ScratchApp::new("uxr-w3n-closed");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = crate::start::launch(cx_a, &scratch);
    h.main_window().draw();
    assert_eq!(
        reason(&mut h, "대화: 닫은 대화 열기").as_deref(),
        Some("쓸 수 없음(닫은 대화 없음)")
    );
    assert_eq!(
        reason(&mut h, "대화: 기다리는 카드로 가기").as_deref(),
        Some("쓸 수 없음(기다리는 카드 없음)")
    );
    assert_eq!(
        reason(&mut h, "검토: 원문 줄로 가기").as_deref(),
        Some("쓸 수 없음(검토 조각을 고르세요)")
    );
    let (model, panel) =
        h.read(|a, _| (a.models().assist().clone(), a.conversation_panel().unwrap()));
    model.update(&mut h.cx, |m, cx| {
        let ticket = m.ask_to_launch(line(Agent::Claude), cx).unwrap();
        m.accept_launch(&ticket, cx).unwrap();
        m.note(
            hbs_assist::Caption::new("Agent", "에이전트"),
            NOTE.into(),
            cx,
        );
        m.close(cx);
        let ticket = m.ask_to_launch(line(Agent::Copilot), cx).unwrap();
        m.accept_launch(&ticket, cx).unwrap();
    });
    h.settle();
    assert_eq!(reason(&mut h, "대화: 닫은 대화 열기"), None);
    run_title(&mut h, "대화: 닫은 대화 열기");
    h.settle();
    h.main_window().draw();
    editor::press(&mut h, "enter");
    h.settle();
    let read = panel.read_with(&h.cx, |p, _| p.reading().cloned());
    let read = read.unwrap_or_else(|| panic!("no closed conversation is read"));
    assert_eq!(read.agent, "Claude");
    assert!(read.rows.iter().any(|row| row.body.as_ref() == NOTE));
    assert_eq!(hbs_assist::operate::OPERATIONS.len(), 35);
    let mut main = h.main_window();
    assert!(!main.simulate_close());
    drop(main);
    h.settle();
    drop(h);
    let mut files = Vec::new();
    files_under(
        scratch.root(),
        &scratch.root().join("local").join("conversations"),
        &mut files,
    );
    for file in files {
        let bytes = fs::read(&file).unwrap_or_default();
        assert!(
            !bytes.windows(NOTE.len()).any(|w| w == NOTE.as_bytes()),
            "the closed conversation's text in {}",
            file.display()
        );
    }
    let mut again = AppHarness::start(cx_b, crate::support::engine::install(&scratch))
        .unwrap_or_else(|error| panic!("restarting: {error:?}"));
    again.settle();
    let closed = again.read(|a, cx| a.models().assist().read(cx).closed_conversations());
    assert!(closed.conversations.is_empty());
    again.main_window().draw();
    assert_eq!(
        reason(&mut again, "대화: 닫은 대화 열기").as_deref(),
        Some("쓸 수 없음(닫은 대화 없음)")
    );
    drop(again);
    scratch.finish();
}

/// ACC-7.49 (the settings window's [찾아보기…]): it opens the system's window for one file with
/// the words `파일 선택`; the chosen path is written to its key as a typed path is; a window
/// closed without a choice changes nothing. Catches a window for folders or several files, a
/// chosen path that is not written, and a closed window that writes.
#[gpui::test]
fn the_browse_button_writes_the_chosen_file_and_a_closed_window_changes_nothing(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("uxr-w3n-browse");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = crate::start::launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-,");
    drop(main);
    h.settle();
    h.settings_window().draw();
    let view = h.read(|a, _| a.settings_view()).unwrap();
    let chosen = scratch.root().join("agents").join("example-agent.exe");
    view.update(&mut h.cx, |_, cx| {
        cx.emit(SettingsViewEvent::BrowseRequested(SettingKey::ClaudePath))
    });
    h.settle();
    assert!(h.cx.did_prompt_for_paths());
    let path = chosen.clone();
    h.cx.simulate_path_prompt_response(move |options| {
        assert!(options.files && !options.directories && !options.multiple);
        assert_eq!(
            options.prompt.as_ref().map(|p| p.as_ref()),
            Some("파일 선택")
        );
        Some(vec![path])
    });
    h.settle();
    let value = |h: &AppHarness| {
        h.read(|a, cx| {
            a.models().settings().read(cx).snapshot().values[SettingKey::ClaudePath.index()].clone()
        })
    };
    let written = chosen.to_str().unwrap();
    assert!(
        matches!(&value(&h), SettingState::Set(SettingValue::Path(p)) if p.as_ref() == written),
        "{:?}",
        value(&h)
    );
    let file = String::from_utf8(scratch.read(&scratch.settings_file()).unwrap()).unwrap();
    assert!(file.contains("claude_path"), "{file}");
    // Closed without a choice: nothing changes.
    view.update(&mut h.cx, |_, cx| {
        cx.emit(SettingsViewEvent::BrowseRequested(SettingKey::ClaudePath))
    });
    h.settle();
    assert!(h.cx.did_prompt_for_paths());
    h.cx.simulate_path_prompt_response(|_| None);
    h.settle();
    assert!(
        matches!(&value(&h), SettingState::Set(SettingValue::Path(p)) if p.as_ref() == written)
    );
    assert_eq!(
        String::from_utf8(scratch.read(&scratch.settings_file()).unwrap()).unwrap(),
        file
    );
    drop(h);
    scratch.finish();
}

/// Starts a conversation with Claude (the stand-in) and waits until it is ready.
async fn converse(h: &mut AppHarness, panel: &Entity<ConversationPanel>, model: &Entity<Assist>) {
    send(h, panel, Chat::Choose(Agent::Claude));
    let ticket = model.read_with(&h.cx, |m, _| match &m.conversation().phase {
        Phase::Confirm { ticket, .. } => ticket.clone(),
        other => panic!("{other:?}"),
    });
    send(h, panel, Chat::Confirm(ticket));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Ready(_) => true,
            Phase::Unavailable(e) => panic!("{}", e.text(Language::English)),
            _ => false,
        })
        .await;
}

/// The focus in the review's list, where its keys are bound.
fn focus_review(h: &mut AppHarness, review: &Entity<hbs_view_review::ReviewPanel>) {
    h.main_window().draw();
    h.main_window()
        .update(|w, cx| review.read(cx).focus_handle(cx).focus(w, cx));
    h.settle();
}

/// The active document's file name and the line of its caret.
fn where_now(h: &AppHarness) -> (String, usize) {
    let id = h
        .read(|a, cx| {
            let tab = a.shell()?.read(cx).active_tab()?;
            let documents = a.models().documents().read(cx);
            documents
                .ids()
                .into_iter()
                .find(|id| a.tab_of(*id) == Some(tab.clone()))
        })
        .unwrap_or_else(|| panic!("no active document"));
    let path = editor::snapshot(h, id).path.clone();
    let name = Path::new(&*path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    (name, line_of(&editor::text(h, id), caret(h, id)))
}

/// ACC-7.48 and ACC-7.49 with the stand-in agent: while its permission request waits,
/// `대화: 기다리는 카드로 가기` shows the card and answers nothing (the card has no refusing
/// choice, so no allowing one takes the focus). The review of its edit opens on its first
/// fragment; `검토: 원문 줄로 가기` goes to the document's line 5 as a jump (`보기: 뒤로` comes
/// back); [모두 거절]'s key asks in the shell with the counts and `escape` discards nothing; the
/// confirmed question discards both fragments. The ended session's rows stay in the panel.
/// Catches a way to the card that answers it, a source line of the copy or of the proposal, a
/// move kept out of the history, a discard without the question, and a closed panel emptied.
#[gpui::test]
async fn the_review_and_the_waiting_card_with_a_stand_in_agent(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "uxr_w3n::the_review_and_the_waiting_card_with_a_stand_in_agent",
        hbs_testkit::Limits {
            case: Duration::from_secs(120),
            reap: Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("uxr-w3n-review");
    let inputs = crate::support::engine::install(&scratch);
    let binary = std::env::current_exe().unwrap();
    let built = binary.parent().and_then(Path::parent).unwrap();
    let agent = scratch.root().join("example-agent.exe");
    fs::copy(built.join("hbs-peer.exe"), &agent).unwrap();
    scratch.write(&hbs_testkit::peer::script_path(&agent), ONE_TURN);
    fs::copy(
        built.join("hbs_knowledge_mcp.exe"),
        scratch.root().join("install").join("hbs_knowledge_mcp.exe"),
    )
    .unwrap();
    let settings = format!("language = 'ko'\nclaude_path = '{}'\n", agent.display());
    scratch.write(&scratch.settings_file(), settings.as_bytes());
    let project = scratch.root().join("ai-project");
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
        a.open_document(&path, NavTarget::Start, cx);
    });
    h.settle();
    let (panel, model, review) = h.read(|a, _| {
        (
            a.conversation_panel().unwrap(),
            a.models().assist().clone(),
            a.review_panel().unwrap(),
        )
    });
    run_title(&mut h, "대화: 열기");
    converse(&mut h, &panel, &model).await;
    // Attach the whole open `example.hbt`.
    send(&mut h, &panel, Chat::ChooseAttachments);
    panel
        .condition::<Chat>(&h.cx, |p, _| p.offered_attachments().is_some())
        .await;
    let id = panel.read_with(&h.cx, |p, _| {
        p.offered_attachments()
            .unwrap()
            .iter()
            .find(|c| c.name == "example.hbt" && c.step.is_none() && c.unopened.is_none())
            .unwrap()
            .id
    });
    send(&mut h, &panel, Chat::ToggleAttachment(id));
    send(&mut h, &panel, Chat::Submit("review".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Unavailable(e) => panic!("{}", e.text(Language::English)),
            _ => !m.conversation().permissions.is_empty(),
        })
        .await;
    // The way to the waiting card opens the closed area of the panel and shows the card;
    // nothing is answered.
    let shell = editor::shell(&h);
    let shown = |h: &mut AppHarness| {
        h.main_window().draw();
        let frame = h.cx.read(|cx| shell.read(cx).frame());
        let right = hbs_shell::Region::Right.index();
        frame.regions[right].is_some()
            && frame.active_panels[right].as_deref() == Some("hbstudio.panel.conversation")
    };
    assert!(shown(&mut h));
    run_title(&mut h, "보기: 오른쪽 영역 열고 닫기");
    h.settle();
    assert!(!shown(&mut h));
    assert_eq!(reason(&mut h, "대화: 기다리는 카드로 가기"), None);
    run_title(&mut h, "대화: 기다리는 카드로 가기");
    h.settle();
    assert!(shown(&mut h));
    assert_eq!(
        model.read_with(&h.cx, |m, _| m.conversation().permissions.len()),
        1
    );
    assert!(matches!(
        model.read_with(&h.cx, |m, _| m.conversation().phase.clone()),
        Phase::Prompt(_)
    ));
    // The agent edits its copy; the person allows.
    let session = fs::read_dir(scratch.root().join("local").join("conversations"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(session.join("edits").join("example.hbt"), BOTH).unwrap();
    let token = model.read_with(&h.cx, |m, _| m.conversation().permissions[0].token);
    send(&mut h, &panel, Chat::Select(token, "once".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            matches!(m.conversation().phase, Phase::Ready(_)) && m.review().rows.len() == 2
        })
        .await;
    h.settle();
    // The review opens on its first fragment; from its tab the source line is a jump that
    // leaves the document's caret in the history.
    assert_eq!(where_now(&h), ("example.hbt".to_owned(), 1));
    run_title(&mut h, "검토: 열기");
    h.settle();
    assert_eq!(
        review.read_with(&h.cx, |p, cx| p.list().read(cx).selected()),
        Some(0)
    );
    run_title(&mut h, "검토: 원문 줄로 가기");
    h.settle();
    assert_eq!(where_now(&h), ("example.hbt".to_owned(), 5));
    editor::press(&mut h, "alt-left");
    h.settle();
    assert_eq!(where_now(&h), ("example.hbt".to_owned(), 1));
    // [모두 거절]'s key asks in the shell; `escape` discards nothing.
    run_title(&mut h, "검토: 열기");
    h.settle();
    focus_review(&mut h, &review);
    editor::press(&mut h, "shift-alt-z");
    h.settle();
    h.main_window().draw();
    let shell = editor::shell(&h);
    let said = crate::start::notices(&h);
    let spec = h.cx.read(|cx| {
        shell
            .read(cx)
            .confirmation()
            .unwrap_or_else(|| panic!("no question before rejecting all: {said:?}"))
            .read(cx)
            .spec()
            .clone()
    });
    assert_eq!(spec.title(), "제안을 모두 버림");
    assert_eq!(spec.message(), "조각 2개를 버린다. 되돌릴 수 없다.");
    assert_eq!((spec.initial(), spec.cancel()), (0, 0));
    assert_eq!(model.read_with(&h.cx, |m, _| m.review().rows.len()), 2);
    editor::press(&mut h, "escape");
    h.settle();
    assert_eq!(model.read_with(&h.cx, |m, _| m.review().rows.len()), 2);
    run_title(&mut h, "검토: 열기");
    h.settle();
    focus_review(&mut h, &review);
    editor::press(&mut h, "shift-alt-z");
    h.settle();
    h.main_window().draw();
    editor::press(&mut h, "right");
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(model.read_with(&h.cx, |m, _| m.review().entries()), 0);
    // The session closes: its rows stay.
    let rows = model.read_with(&h.cx, |m, _| m.conversation().rows.len());
    send(&mut h, &panel, Chat::Close);
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            matches!(m.conversation().phase, Phase::Closed)
        })
        .await;
    assert_eq!(
        model.read_with(&h.cx, |m, _| m.conversation().rows.len()),
        rows
    );
    drop(h);
    scratch.finish();
}

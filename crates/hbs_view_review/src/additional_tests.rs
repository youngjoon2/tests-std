use super::*;
use std::sync::{Arc, Mutex};

// The public script does not validate prompt scope. Inject a declared failure
// through Updates; this checks presentation, not real-agent behavior.
struct FailingScript {
    backend: Arc<script::ScriptBackend>,
    updates: Mutex<Option<Updates>>,
}
impl ConversationBackend for FailingScript {
    fn run(
        &self,
        input: BackendOpen,
        commands: futures::channel::mpsc::UnboundedReceiver<BackendCommand>,
        updates: Updates,
        executor: gpui::BackgroundExecutor,
    ) -> futures::future::BoxFuture<'static, ()> {
        *self.updates.lock().unwrap() = Some(updates.clone());
        self.backend.run(input, commands, updates, executor)
    }
}

#[test]
fn idle_clock_and_keys_outside_the_panel_do_not_change_marks_or_render() {
    let mut scene = Scene::new(BASE);
    scene.target(TARGET);
    let mut ui = Ui::new(&mut scene);
    ui.cx.run_until_parked();
    let renders = ui.cx.update(|_, cx| ui.panel.read(cx).renders);
    ui.cx
        .executor()
        .advance_clock(std::time::Duration::from_secs(120));
    ui.cx.run_until_parked();
    assert_eq!(ui.cx.update(|_, cx| ui.panel.read(cx).renders), renders);
    let outside = ui.cx.update(|w, cx| {
        let f = cx.focus_handle();
        w.focus(&f, cx);
        f
    });
    ui.key("alt-y ctrl-alt-z shift-alt-y shift-alt-z");
    assert!(ui.state().marks.iter().all(|m| *m == Mark::Undecided));
    drop(outside);
    ui.focus();
    ui.key("alt-y");
    assert!(ui.state().marks[0] == Mark::Accepted);
    drop(ui);
    scene.close();
}

#[test]
fn multiple_attachments_use_user_paths_and_keep_apply_result_at_the_right_proposal() {
    let mut scene = Scene::new(BASE);
    scene.target(TARGET);
    let first = scene.document.clone();
    let path = scene.h.tree.0.join("FAKE-second.csv");
    std::fs::write(&path, BASE).unwrap();
    let open = scene
        .h
        .cx
        .update(|cx| scene.h.project.update(cx, |p, cx| p.open(path, cx)));
    scene.h.cx.run_until_parked();
    let second = open.now_or_never().unwrap().unwrap();
    let a = scene.h.attach(&first, PromptScope::WholeDocument);
    let b = scene.h.attach(&second, PromptScope::WholeDocument);
    let id = b.info().id;
    let turn = scene
        .h
        .send(Draft {
            message: "FAKE two attachments".into(),
            attachments: vec![a, b],
        })
        .unwrap()
        .unwrap();
    scene.h.cx.run_until_parked();
    scene
        .control
        .push(script::ScriptStep::Collect {
            response: fixture::RESPONSE.into(),
            edits: vec![script::ScriptEdit::WriteAttachment {
                id,
                bytes: TARGET.as_bytes().to_vec(),
            }],
        })
        .unwrap();
    scene.h.cx.run_until_parked();
    let mut ui = Ui::new(&mut scene);
    ui.painted("original.csv");
    ui.painted("FAKE-second.csv");
    ui.painted("바뀌지 않음");
    ui.painted("수집 결과: 첨부 2개");
    assert_eq!(
        ui.cx.update(|_, cx| ui.panel.read(cx).current.unwrap().0),
        (turn, id)
    );
    ui.choose(1);
    ui.command(Command::Accept);
    ui.command(Command::Apply);
    ui.painted(&format!("턴 {} · 첨부 {} · 반영 결과", turn.0, id.0));
    assert_eq!(
        ui.cx
            .update(|_, cx| first.read(cx).snapshot().document.source().to_owned()),
        BASE
    );
    assert_eq!(
        ui.cx
            .update(|_, cx| second.read(cx).snapshot().document.source().to_owned()),
        BASE.replace("first", "FIRST").replace("second", "SECOND")
    );
    let states = ui.cx.update(|_, cx| ui.panel.read(cx).selections.clone());
    assert_eq!(states.values().filter(|s| s.result.is_some()).count(), 1);
    assert!(
        states[&(turn, id)]
            .result
            .as_ref()
            .unwrap()
            .contains("반영됨")
    );
    drop(ui);
    scene.close();
}

#[test]
fn failed_turn_and_uncollected_listing_are_painted_without_inventing_documents() {
    let (backend, control) = script::ScriptBackend::new(script::OpeningScript {
        initialization:
            r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1,"agentCapabilities":{}}}"#
                .into(),
        session: r#"{"jsonrpc":"2.0","id":2,"result":{"sessionId":"FAKE-review"}}"#.into(),
    });
    let failure = Arc::new(FailingScript {
        backend,
        updates: Mutex::new(None),
    });
    let h = fixture::Harness::new(Some(failure.clone()));
    h.load(false);
    h.open(h.request(), true).unwrap();
    h.cx.run_until_parked();
    let document = h.document(BASE);
    let attached = h.attach(&document, PromptScope::WholeDocument);
    let attachment = attached.info().id;
    let turn = h
        .send(Draft {
            message: "FAKE first".into(),
            attachments: vec![attached],
        })
        .unwrap()
        .unwrap();
    h.cx.run_until_parked();
    let mut scene = Scene {
        h,
        control,
        document,
        attachment,
        turn,
    };
    scene
        .control
        .push(script::ScriptStep::Finish(fixture::RESPONSE.into()))
        .unwrap();
    scene.h.cx.run_until_parked();
    let attached = scene.h.attach(
        &scene.document,
        PromptScope::Selected(vec![ScopeItem::TestCase(99)]),
    );
    let id = attached.info().id;
    let turn = scene
        .h
        .send(Draft {
            message: "FAKE missing TC".into(),
            attachments: vec![attached],
        })
        .unwrap()
        .unwrap();
    scene.h.cx.run_until_parked();
    failure.updates.lock().unwrap().as_ref().unwrap().finish(
        turn,
        Err(TurnFailure::Context(Arc::new(
            agent::ContextTurnError::Prompt(PromptError::UnknownTestCase { id, tc: 99 }),
        ))),
    );
    scene.h.cx.run_until_parked();
    let mut ui = Ui::new(&mut scene);
    ui.painted("TC 99가 없습니다");
    ui.painted("수집하지 않음");
    ui.painted("제안 밖 목록 수집 안 됨");
    ui.painted(EXTRA_NOTICE);
    ui.painted(EXTRA_ORIGIN);
    drop(ui);
    // Neither memory-only Finish nor the injected failure creates a workspace.
    // Scene::close is for Collect scenes and requires a real cleanup operation.
    let root = scene
        .h
        .snapshot()
        .opened
        .as_ref()
        .unwrap()
        .workspace
        .clone();
    assert!(!root.exists());
    scene.h.close();
    scene.h.cx.run_until_parked();
    assert!(matches!(scene.h.snapshot().stage, Stage::Ended));
    assert!(!root.exists());
}

#[test]
fn dropped_turn_count_and_newest_first_order_survive_service_notifications() {
    let mut scene = Scene::new(BASE);
    scene.target(TARGET);
    for _ in 0..9 {
        let attached = scene.h.attach(&scene.document, PromptScope::WholeDocument);
        scene.attachment = attached.info().id;
        scene.turn = scene
            .h
            .send(Draft {
                message: "FAKE next turn".into(),
                attachments: vec![attached],
            })
            .unwrap()
            .unwrap();
        scene.h.cx.run_until_parked();
        scene.target(TARGET);
    }
    let latest = scene.turn.0;
    let mut ui = Ui::new(&mut scene);
    ui.painted("앞부분 잘림 · 완료 턴 2개");
    let headings: Vec<_> = ui
        .rows()
        .into_iter()
        .filter(|r| r.text.starts_with("턴 "))
        .map(|r| r.text)
        .collect();
    assert_eq!(headings.len(), 8);
    assert_eq!(headings[0], format!("턴 {latest}"));
    drop(ui);
    scene.close();
}

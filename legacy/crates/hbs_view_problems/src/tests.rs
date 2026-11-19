//! GPUI's test platform only; no desktop window, input, process or network APIs.
#![allow(clippy::unwrap_used, clippy::expect_used)] // Test failures must be explicit.
use super::*;
use crate::{
    panel::List,
    presentation::{Action, Input, Prepared},
};
use futures::FutureExt;
use gpui::{Focusable, TestAppContext, VisualTestContext, px, size};
use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_doc::{Column, Edit, SlotKey};
use hbs_project::{
    inspection::*,
    knowledge::LoadedKnowledge,
    run::{ConnectionSnapshot, ConnectionState, RunError},
    selection::SelectionTarget,
    service::{DocumentCommand, OpenDocument, Project},
};
use std::{fs, path::PathBuf, sync::Arc};

#[path = "../../hbs_project/fixtures/inspection.rs"]
#[allow(dead_code)] // Shared fixture also contains authoring cases outside this CSV view.
mod fixture;

struct Tree(PathBuf);
impl Tree {
    fn new(bytes: &[u8]) -> Self {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        for serial in 0u64.. {
            let path = base.join(format!("t104-problems-{}-{serial}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => {
                    fs::write(path.join("fake.csv"), bytes).unwrap();
                    return Self(path);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("fixture directory: {e}"),
            }
        }
        unreachable!()
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

struct Model {
    project: Entity<Project>,
    document: Entity<OpenDocument>,
    workspace: Entity<Workspace>,
    service: Entity<InspectionService>,
    peer: fixture::Injected,
}
impl Model {
    fn new(tree: &Tree, cx: &mut TestAppContext) -> Self {
        let project = cx.new(|cx| Project::new(tree.0.clone(), cx));
        let task = project.update(cx, |p, cx| p.open("fake.csv".into(), cx));
        cx.run_until_parked();
        let document = task.now_or_never().unwrap().unwrap();
        let workspace = cx.new(|_| Workspace::default());
        workspace.update(cx, |w, cx| {
            w.set_project(Some(project.clone()), cx);
            w.show_document(Some(document.clone()), cx).unwrap();
        });
        let peer = fixture::Injected::default();
        let service = cx.new(|cx| InspectionService::with_backend(Arc::new(peer.clone()), cx));
        Self {
            project,
            document,
            workspace,
            service,
            peer,
        }
    }
    fn panel<'a>(
        &self,
        cx: &'a mut TestAppContext,
    ) -> (Entity<ProblemsPanel>, &'a mut VisualTestContext) {
        cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
        let (panel, cx) = cx.add_window_view(|w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            let panel = ProblemsPanel::for_fixture(
                self.workspace.clone(),
                appearance,
                self.service.clone(),
                w,
                cx,
            );
            w.focus(&panel.focus_handle(cx), cx);
            panel
        });
        cx.simulate_resize(size(px(1280.), px(720.)));
        cx.run_until_parked();
        (panel, cx)
    }
    fn reply(&self, bytes: &[u8], cx: &mut VisualTestContext) {
        self.peer.0.lock().unwrap().replies.respond(bytes);
        cx.run_until_parked();
    }
    fn requests(&self) -> usize {
        self.peer.0.lock().unwrap().replies.paths.len()
    }
    fn command(&self, command: DocumentCommand, cx: &mut VisualTestContext) {
        let operation = self.document.read_with(cx, |d, _| d.submit(command));
        cx.run_until_parked();
        assert!(operation.now_or_never().unwrap().is_ok());
    }
    fn edit(&self, cx: &mut VisualTestContext) {
        let row = self
            .document
            .read_with(cx, |d, _| d.snapshot().document.rows()[0].id);
        self.command(
            DocumentCommand::Edit {
                base: None,
                edits: vec![Edit::SetCell {
                    row,
                    column: Column::Description,
                    value: "fake changed".into(),
                }],
            },
            cx,
        );
    }
    fn selection(&self, cx: &VisualTestContext) -> Option<SelectionTarget> {
        self.project.read_with(cx, |p, cx| {
            p.selection().read(cx).selection().map(|s| s.target)
        })
    }
    fn refresh(&self, cx: &mut VisualTestContext) {
        let id = self
            .document
            .read_with(cx, |d, _| d.snapshot().stamp.document_id().clone());
        self.service.update(cx, |s, cx| s.refresh(&id, cx));
        cx.run_until_parked();
    }
}
fn data(panel: &Entity<ProblemsPanel>, cx: &VisualTestContext) -> Arc<Prepared> {
    panel.read_with(cx, |p, _| p.display.borrow().clone())
}
fn text(data: &Prepared) -> String {
    data.hilbench
        .iter()
        .map(|r| format!("{} {}", r.text, r.location))
        .collect::<Vec<_>>()
        .join("\n")
}
fn request(panel: &Entity<ProblemsPanel>, cx: &mut VisualTestContext, save: bool) {
    panel.update_in(cx, |p, w, cx| p.request(save, w, cx));
    cx.run_until_parked();
}
fn choose(panel: &Entity<ProblemsPanel>, cx: &mut VisualTestContext, kind: List, index: usize) {
    panel.update_in(cx, |p, w, cx| p.choose(kind, index, w, cx));
    cx.run_until_parked();
}

#[gpui::test]
fn source_lists_preserve_order_duplicates_candidates_and_current_selection(
    cx: &mut TestAppContext,
) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    request(&panel, cx, false);
    assert_eq!(m.requests(), 1);
    request(&panel, cx, false);
    assert_eq!(m.requests(), 1);
    m.reply(fixture::MIXED, cx);
    let result = data(&panel, cx);
    assert!(
        result
            .studio
            .iter()
            .any(|r| r.text == "hilbench의 판단이 아님")
    );
    assert!(text(&result).contains("잘림: 보고된 오류 목록이 잘림"));
    assert!(text(&result).contains("제한된 정적 검사"));
    assert!(text(&result).contains("보낸 뒤 hilbench가 읽기 전"));
    let errors = result
        .hilbench
        .iter()
        .filter(|r| !r.location.is_empty())
        .map(|r| r.text.as_ref())
        .collect::<Vec<_>>();
    assert_eq!(errors.len(), 5);
    assert_eq!(errors[0], "fake text");
    assert_eq!(errors[4], "fake text");
    assert!(errors[1].contains("repeat"));
    assert!(errors[2].contains("missing coordinates"));
    let ambiguous = result
        .hilbench
        .iter()
        .position(|r| matches!(r.action, Action::Candidates(1)))
        .unwrap();
    assert!(m.selection(cx).is_none());
    let bounds = panel.read_with(cx, |p, cx| {
        p.lists[1]
            .read(cx)
            .frame()
            .painted
            .iter()
            .find(|(index, _)| *index == ambiguous)
            .unwrap()
            .1
    });
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    assert!(m.selection(cx).is_none());
    let candidates = data(&panel, cx);
    assert_eq!(candidates.candidates.len(), 2);
    assert_eq!(candidates.candidates[0].text, "1,1,Fake,,,first\n");
    assert_eq!(candidates.candidates[1].text, "1,1,Fake,,,second\n");
    assert!(candidates.candidates[0].location.contains("줄 4"));
    assert!(candidates.candidates[1].location.contains("줄 5"));
    let bounds = panel.read_with(cx, |p, cx| {
        p.lists[2]
            .read(cx)
            .frame()
            .painted
            .iter()
            .find(|(index, _)| *index == 1)
            .unwrap()
            .1
    });
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    let ids = m.document.read_with(cx, |d, _| {
        d.snapshot()
            .document
            .rows()
            .iter()
            .map(|r| r.id)
            .collect::<Vec<_>>()
    });
    assert_eq!(m.selection(cx), Some(SelectionTarget::Row(ids[1])));
    let exact = data(&panel, cx)
        .hilbench
        .iter()
        .position(|r| matches!(r.action,Action::Select(SelectionTarget::Row(row)) if row == ids[2]))
        .unwrap();
    choose(&panel, cx, List::Hilbench, exact);
    assert_eq!(m.selection(cx), Some(SelectionTarget::Row(ids[2])));
    let missing = data(&panel, cx)
        .hilbench
        .iter()
        .position(|r| r.location.contains("TC#·Sequence 제공 안 됨"))
        .unwrap();
    choose(&panel, cx, List::Hilbench, missing);
    assert_eq!(m.selection(cx), Some(SelectionTarget::Row(ids[2])));
    request(&panel, cx, false);
    m.reply(fixture::MIXED, cx);
    assert!(data(&panel, cx).candidates.is_empty());
    assert!(data(&panel, cx).chosen.is_none());
    assert_eq!(m.selection(cx), Some(SelectionTarget::Row(ids[2])));
}

#[gpui::test]
fn edits_reload_and_stale_clicks_never_relookup_current_rows(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    request(&panel, cx, false);
    m.reply(fixture::MIXED, cx);
    let old = data(&panel, cx);
    let exact = old
        .hilbench
        .iter()
        .position(|r| matches!(r.action, Action::Select(_)))
        .unwrap();
    m.edit(cx);
    let changed = data(&panel, cx);
    assert!(changed.hilbench_status.contains("낡음(기준 r0)"));
    assert!(text(&changed).contains("지금 문서와 다름: 검사 당시 행만"));
    let historical = changed
        .hilbench
        .iter()
        .position(|r| r.diagnostic == Some(3))
        .unwrap();
    choose(&panel, cx, List::Hilbench, historical);
    assert_eq!(data(&panel, cx).candidates[0].text, "2,1,Other,,,third\n");
    assert!(data(&panel, cx).candidates[0].location.contains("줄 6"));
    assert!(
        changed
            .hilbench
            .iter()
            .all(|r| !matches!(r.action, Action::Select(_)))
    );
    panel.update_in(cx, |p, w, cx| {
        *p.display.borrow_mut() = old.clone();
        p.choose(List::Hilbench, exact, w, cx);
    });
    assert!(m.selection(cx).is_none());
    m.command(DocumentCommand::Reload, cx);
    let reloaded = data(&panel, cx);
    assert!(reloaded.hilbench_status.contains("다시 읽기 전 결과"));
    assert!(reloaded.hilbench_status.contains("낡음"));
    // Same bytes permit newly linked current IDs, never IDs from the old editor.
    let exact = reloaded
        .hilbench
        .iter()
        .position(|r| matches!(r.action, Action::Select(_)))
        .unwrap();
    choose(&panel, cx, List::Hilbench, exact);
    let current = m
        .document
        .read_with(cx, |d, _| d.snapshot().document.rows()[2].id);
    assert_eq!(m.selection(cx), Some(SelectionTarget::Row(current)));
}

#[gpui::test]
fn buttons_send_once_and_save_success_precedes_inspection(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    cx.simulate_keystrokes("enter space enter");
    cx.run_until_parked();
    assert_eq!(m.requests(), 1);
    assert!(data(&panel, cx).hilbench_status.contains("진행 중"));
    m.reply(fixture::NOT_TRUNCATED, cx);
    m.edit(cx);
    assert!(
        data(&panel, cx)
            .availability
            .contains("저장하지 않은 편집 있음: 저장 후 검사")
    );
    request(&panel, cx, false);
    assert_eq!(m.requests(), 1);
    cx.simulate_keystrokes("tab space");
    cx.run_until_parked();
    assert_eq!(m.requests(), 2);
    assert!(
        String::from_utf8(fs::read(tree.0.join("fake.csv")).unwrap())
            .unwrap()
            .contains("fake changed")
    );
    m.reply(fixture::UNKNOWN_TRUNCATION, cx);
    assert!(text(&data(&panel, cx)).contains("잘림 여부 미확정"));
    // All visible controls (including disabled buttons) stay in the region.
    let start = panel.read_with(cx, |p, _| p.buttons[0].clone());
    cx.update(|w, cx| w.focus(&start, cx));
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    let last = panel.read_with(cx, |p, cx| p.lists[1].read(cx).focus_handle(cx));
    assert!(cx.update(|window, _| last.is_focused(window)));
    cx.simulate_keystrokes("tab");
    assert!(cx.update(|window, _| start.is_focused(window)));
}

#[gpui::test]
fn save_conflict_does_not_send_and_shows_original_cause(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    m.edit(cx);
    // Change disk after availability, so Save itself must report the conflict.
    fs::write(tree.0.join("fake.csv"), b"fake external replacement").unwrap();
    request(&panel, cx, true);
    assert_eq!(m.requests(), 0);
    assert!(panel.read_with(cx, |p, _| p.notice.contains("저장 실패·충돌")));
    m.refresh(cx);
    assert!(data(&panel, cx).availability.contains("저장하지 않은 편집"));
}

#[gpui::test]
fn all_response_branches_and_original_payloads_remain_distinct(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    // Raw expansion is a real kit button with no view/application binding.
    cx.simulate_keystrokes("tab tab enter");
    cx.run_until_parked();
    for (response, expected) in [
        (fixture::MIXED, "잘림: 보고된 오류 목록이 잘림"),
        (fixture::NOT_TRUNCATED, "잘림 없음(완전함을 보장하지 않음)"),
        (fixture::UNKNOWN_TRUNCATION, "잘림 여부 미확정"),
        (fixture::BUSY, "envelope · code=busy"),
        (fixture::UNKNOWN_CODE, "fake_future_code"),
        (fixture::TOOL_FAILURE, "검사 도구 실패(isError)"),
        (fixture::INVALID, "검사 응답 형태 오류"),
    ] {
        request(&panel, cx, false);
        m.reply(response, cx);
        let result = data(&panel, cx);
        assert!(text(&result).contains(expected), "{}", text(&result));
        assert!(!result.hilbench_status.contains("결과 불명"));
        let raw_at = result
            .hilbench
            .iter()
            .position(|r| r.text == "응답 원문")
            .unwrap();
        let raw = result.hilbench[raw_at + 1..]
            .iter()
            .map(|r| r.text.as_ref())
            .collect::<String>();
        assert_eq!(raw.as_bytes(), response);
    }
    request(&panel, cx, false);
    m.peer.0.lock().unwrap().replies.reject();
    cx.run_until_parked();
    assert!(text(&data(&panel, cx)).contains("MCP 거절"));
    assert!(!data(&panel, cx).hilbench_status.contains("결과 불명"));
    request(&panel, cx, false);
    m.peer.0.lock().unwrap().replies.close();
    cx.run_until_parked();
    assert!(data(&panel, cx).hilbench_status.contains("결과 불명"));
    assert!(text(&data(&panel, cx)).contains("응답 없음"));
}

#[gpui::test]
fn workspace_switch_close_and_project_replacement_release_tracking(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    fs::write(tree.0.join("other.csv"), fixture::CSV).unwrap();
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    let first = m
        .document
        .read_with(cx, |d, _| d.snapshot().stamp.document_id().clone());
    request(&panel, cx, false);
    m.reply(fixture::MIXED, cx);
    let opening = m.project.update(cx, |p, cx| p.open("other.csv".into(), cx));
    cx.run_until_parked();
    let other = opening.now_or_never().unwrap().unwrap();
    let second = other.read_with(cx, |d, _| d.snapshot().stamp.document_id().clone());
    m.workspace.update(cx, |w, cx| {
        w.show_document(Some(other.clone()), cx).unwrap()
    });
    cx.run_until_parked();
    assert!(data(&panel, cx).result.is_none());
    assert!(m.service.read_with(cx, |s, _| s.state(&first).is_some()
        && s.state(&second).is_some()));
    m.workspace.update(cx, |w, cx| {
        w.show_document(Some(m.document.clone()), cx).unwrap()
    });
    cx.run_until_parked();
    assert!(data(&panel, cx).result.is_some());
    m.project.update(cx, |p, cx| p.close(&other, cx));
    cx.run_until_parked();
    assert!(m.service.read_with(cx, |s, _| s.state(&second).is_none()));
    m.project.update(cx, |p, cx| p.close(&m.document, cx));
    cx.run_until_parked();
    assert_eq!(data(&panel, cx).studio_status, "보일 문서 없음");
    assert!(m.service.read_with(cx, |s, _| s.state(&first).is_none()));
    let replacement = cx.new(|cx| Project::new(tree.0.clone(), cx));
    m.workspace
        .update(cx, |w, cx| w.set_project(Some(replacement), cx));
    cx.run_until_parked();
    assert!(data(&panel, cx).current.is_none());
}

#[gpui::test]
fn production_without_run_never_creates_service(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = cx.add_window_view(|w, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        ProblemsPanel::new(m.workspace.clone(), appearance, w, cx)
    });
    cx.run_until_parked();
    assert_eq!(
        data(&panel, cx).availability,
        "사용 불가(실행 서비스가 열리지 않음)"
    );
    request(&panel, cx, false);
    request(&panel, cx, true);
    assert!(m.project.read_with(cx, |p, _| p.run().is_none()));
    assert_eq!(m.requests(), 0);
}

#[gpui::test]
fn unavailable_reasons_are_visible_and_disable_both_actions(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    for (error, label) in [
        (
            InspectionUnavailable::Connection(Box::new(ConnectionSnapshot {
                state: ConnectionState::Dormant,
                events: vec![],
                discarded_events: 0,
            })),
            "사용 불가(연결): 연결 안 됨",
        ),
        (
            InspectionUnavailable::Client(Box::new(Unavailable {
                reason: Box::new(UnavailableReason::ToolAbsent),
                workspace: "C:/fake".into(),
                requested_path: Some("C:/fake/case.csv".into()),
                tool_list: None,
                contracts: &[],
            })),
            "사용 불가(도구·경로): 검사 도구 제공 안 됨",
        ),
        (InspectionUnavailable::InProgress, "사용 불가(진행 중)"),
        (InspectionUnavailable::NotTracked, "사용 불가(등록 안 됨)"),
        (
            InspectionUnavailable::ServiceClosed,
            "사용 불가(서비스 닫힘)",
        ),
        (
            InspectionUnavailable::Source(Box::new(RunError::ScriptMismatch)),
            "사용 불가(원천): 요청 파일과 열린 문서가 다름",
        ),
    ] {
        m.peer.0.lock().unwrap().unavailable = Some(error);
        m.refresh(cx);
        assert_eq!(data(&panel, cx).availability, label);
        if label.starts_with("사용 불가(연결)") {
            assert!(text(&data(&panel, cx)).contains("상태 표시줄의 hilbench 항목에서 연결"));
        }
        if label.starts_with("사용 불가(도구·경로)") {
            let details = text(&data(&panel, cx));
            assert!(details.contains("요청 경로: C:/fake/case.csv"));
            assert!(details.contains("작업공간: C:/fake"));
            assert!(!details.contains("Some(\""));
        }
        request(&panel, cx, false);
        request(&panel, cx, true);
        assert_eq!(m.requests(), 0);
    }
    m.peer.0.lock().unwrap().unavailable = None;
    fs::write(tree.0.join("fake.csv"), b"fake changed on disk").unwrap();
    m.refresh(cx);
    assert!(
        data(&panel, cx)
            .availability
            .contains("사용 불가(바깥 변경)")
    );
}

#[gpui::test]
fn ten_thousand_diagnostics_construct_only_viewport_rows(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    let response = format!(
        r#"{{"jsonrpc":"2.0","id":7,"result":{{"content":[{{"type":"text","text":"{{\"schema_version\":1,\"ok\":true,\"data\":{{\"errors\":[{}]}}}}"}}]}}}}"#,
        std::iter::repeat_n(r#"\"fake error\""#, 10_000)
            .collect::<Vec<_>>()
            .join(",")
    );
    request(&panel, cx, false);
    m.reply(response.as_bytes(), cx);
    assert_eq!(
        data(&panel, cx)
            .hilbench
            .iter()
            .filter(|r| r.text == "fake error")
            .count(),
        10_000
    );
    for index in [0, 5000, 10_000] {
        panel.update(cx, |p, cx| {
            p.lists[1].update(cx, |l, cx| l.select(index, cx).unwrap())
        });
        cx.run_until_parked();
        let frame = panel.read_with(cx, |p, cx| p.lists[1].read(cx).frame());
        assert!(
            frame.constructed > 0 && frame.constructed < 60,
            "{}",
            frame.constructed
        );
        assert!(frame.painted.iter().any(|(i, _)| *i == index));
        assert!(panel.read_with(cx, |p, cx| p.lists[1].read(cx).scrollbar_frame().is_some()));
    }
}

#[gpui::test]
fn studio_applies_undetermined_counts_and_reload_guard(cx: &mut TestAppContext) {
    let tree = Tree::new(b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeWait,waitTime=0,0,bad\n1,2,FakeWait,waitTime=5,0,valid\n2,1,Unknown,waitTime=1,0,unknown\n");
    let m = Model::new(&tree, cx);
    let mut command = Command::new(
        "FakeWait",
        Evidence::unverified(ContractId::new("HC-159").unwrap()),
    );
    command.kind = Knowledge::unverified(CommandKind::Wait, ContractId::new("HC-154").unwrap());
    let catalog = Arc::new(Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![command],
    ));
    m.project
        .update(cx, |p, cx| p.set_catalog(Some(catalog), cx));
    cx.run_until_parked();
    let (panel, cx) = m.panel(cx);
    let old = data(&panel, cx);
    assert!(old.studio.iter().any(|r| {
        r.text
            .contains("명시한 waitTime: 해당 1 · 해당 안 됨 1 · 판정할 수 없음 1")
    }));
    assert!(
        old.studio
            .iter()
            .any(|r| r.text.contains("판정할 수 없음(미확정)"))
    );
    let index = old
        .studio
        .iter()
        .position(|r| matches!(r.action, Action::Select(_)))
        .unwrap();
    choose(&panel, cx, List::Studio, index);
    let row = m
        .document
        .read_with(cx, |d, _| d.snapshot().document.rows()[0].id);
    assert_eq!(m.selection(cx), Some(SelectionTarget::Row(row)));
    m.command(DocumentCommand::Reload, cx);
    m.project
        .read_with(cx, |p, _| p.selection().clone())
        .update(cx, |s, cx| s.clear(cx));
    panel.update_in(cx, |p, w, cx| {
        *p.display.borrow_mut() = old.clone();
        p.choose(List::Studio, index, w, cx);
    });
    assert!(m.selection(cx).is_none());
    assert!(panel.read_with(cx, |p, _| p.notice.contains("다시 읽기 전 결과")));
}

fn diagnostic_response(errors: &str) -> Vec<u8> {
    let body = format!(r#"{{"schema_version":1,"ok":true,"data":{{"errors":{errors}}}}}"#)
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    format!(
        r#"{{"jsonrpc":"2.0","id":7,"result":{{"content":[{{"type":"text","text":"{body}"}}]}}}}"#
    )
    .into_bytes()
}

#[gpui::test]
fn slot_only_not_found_and_unreadable_do_not_promote_partial_matches(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    request(&panel, cx, false);
    m.reply(
        &diagnostic_response(r#"[{"tc":1,"sequence":1},{"tc":99,"sequence":1,"command":"Fake"}]"#),
        cx,
    );
    let rows = data(&panel, cx);
    let slot = rows
        .hilbench
        .iter()
        .position(|r| r.location.starts_with("슬롯까지"))
        .unwrap();
    choose(&panel, cx, List::Hilbench, slot);
    assert_eq!(
        m.selection(cx),
        Some(SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 }))
    );
    let absent = rows
        .hilbench
        .iter()
        .position(|r| r.location.starts_with("없음:"))
        .unwrap();
    choose(&panel, cx, List::Hilbench, absent);
    assert_eq!(
        m.selection(cx),
        Some(SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 }))
    );
    // A malformed identity produces a partial observation, never an exact jump.
    let malformed = b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,known\nx,1,Fake,,,unknown TC\n";
    fs::write(tree.0.join("fake.csv"), malformed).unwrap();
    m.command(DocumentCommand::Reload, cx);
    request(&panel, cx, false);
    m.reply(
        &diagnostic_response(r#"[{"tc":1,"sequence":1,"command":"Fake"}]"#),
        cx,
    );
    let result = data(&panel, cx);
    let unreadable = result
        .hilbench
        .iter()
        .position(|r| r.location.starts_with("읽지 못함:"))
        .unwrap();
    let before = m.selection(cx);
    choose(&panel, cx, List::Hilbench, unreadable);
    assert_eq!(m.selection(cx), before);
}

#[gpui::test]
fn slot_only_different_bytes_preserves_selection_and_inspected_rows(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    request(&panel, cx, false);
    m.reply(
        &diagnostic_response(r#"[{"tc":1,"sequence":1},{"tc":2,"sequence":1,"command":"Other"}]"#),
        cx,
    );
    let rows = data(&panel, cx);
    let slot = rows
        .hilbench
        .iter()
        .position(|r| r.diagnostic == Some(0))
        .unwrap();
    assert!(rows.hilbench[slot].location.starts_with("슬롯까지"));
    choose(&panel, cx, List::Hilbench, slot);
    assert_eq!(
        m.selection(cx),
        Some(SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 }))
    );
    let exact = rows
        .hilbench
        .iter()
        .position(|r| r.diagnostic == Some(1))
        .unwrap();
    choose(&panel, cx, List::Hilbench, exact);
    let other_row = m
        .document
        .read_with(cx, |d, _| d.snapshot().document.rows()[2].id);
    let before = Some(SelectionTarget::Row(other_row));
    assert_eq!(m.selection(cx), before);

    // Decision 7: a description edit keeps TC#/Sequence intact, but the old
    // inspection must not select that slot in the current document (FB-4).
    m.edit(cx);
    let current = m.document.read_with(cx, |d, _| d.snapshot().stamp.clone());
    m.service.read_with(cx, |s, _| {
        let links = s
            .state(current.document_id())
            .unwrap()
            .current_links(&current)
            .expect("current links must be ready, not merely pending");
        assert_eq!(
            links.source.current_state,
            hbs_project::rowlink::CurrentDocument::DifferentBytes
        );
    });
    let changed = data(&panel, cx);
    assert_eq!(changed.current.as_ref(), Some(&current));
    assert!(changed.hilbench_status.contains("낡음(기준 r0)"));
    assert!(text(&changed).contains("지금 문서와 다름: 검사 당시 행만"));
    let slot = changed
        .hilbench
        .iter()
        .position(|r| r.diagnostic == Some(0))
        .unwrap();
    assert!(changed.hilbench[slot].location.starts_with("슬롯까지"));
    assert_eq!(m.selection(cx), before);
    choose(&panel, cx, List::Hilbench, slot);
    assert_eq!(m.selection(cx), before);
    assert_eq!(changed.hilbench[slot].action, Action::None);
    let details = data(&panel, cx);
    assert_eq!(details.candidates.len(), 2);
    for (index, raw) in ["1,1,Fake,,,first\n", "1,1,Fake,,,second\n"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(details.candidates[index].text, raw);
        assert!(
            details.candidates[index]
                .location
                .contains(&format!("줄 {}", index + 4))
        );
        assert_eq!(details.candidates[index].action, Action::None);
        choose(&panel, cx, List::Candidates, index);
        assert_eq!(m.selection(cx), before);
    }
    assert_eq!(m.requests(), 1);
}

#[derive(Clone)]
struct Located(fixture::Injected);
impl InspectionBackend for Located {
    fn availability(
        &self,
        target: InspectionTarget,
    ) -> futures::future::BoxFuture<'static, Result<(), InspectionUnavailable>> {
        self.0.availability(target)
    }
    fn request(
        &self,
        target: InspectionTarget,
        knowledge: Option<Arc<LoadedKnowledge>>,
    ) -> futures::future::BoxFuture<'static, Result<PendingInspection, InspectionUnavailable>> {
        let request = self.0.request(target, knowledge);
        Box::pin(async move {
            let mut pending = request.await?;
            pending.support = InspectionLocatorSupport::Assessed(SourceLocatorAvailability {
                raw: None,
                result: Ok(SourceLocatorCapability {
                    attached: vec!["inspect".into()],
                }),
            });
            Ok(pending)
        })
    }
}

#[gpui::test]
fn p4_selects_physical_row_and_failures_never_use_lookup(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let mut m = Model::new(&tree, cx);
    m.service = cx.new(|cx| InspectionService::with_backend(Arc::new(Located(m.peer.clone())), cx));
    let (panel, cx) = m.panel(cx);
    request(&panel, cx, false);
    m.reply(fixture::LOCATED, cx);
    let result = data(&panel, cx);
    let index = result
        .hilbench
        .iter()
        .position(|r| r.location.contains("정확(P4 줄 번호)"))
        .unwrap();
    choose(&panel, cx, List::Hilbench, index);
    let row = m
        .document
        .read_with(cx, |d, _| d.snapshot().document.rows()[1].id);
    assert_eq!(m.selection(cx), Some(SelectionTarget::Row(row)));
    let mismatched = String::from_utf8(fixture::LOCATED.to_vec())
        .unwrap()
        .replace(
            "d2f2c63e6533dddd2edf30cfd3642507938f033973e849ef7f1def46585f2e58",
            &"0".repeat(64),
        );
    let outside = String::from_utf8(fixture::LOCATED.to_vec())
        .unwrap()
        .replace("source_line\\\":5", "source_line\\\":99999");
    for (response, reason) in [
        (mismatched.as_bytes(), "HashMismatch"),
        (outside.as_bytes(), "SourceLineOutOfRange"),
        (fixture::MIXED, "HashMissing"),
    ] {
        request(&panel, cx, false);
        m.reply(response, cx);
        let result = data(&panel, cx);
        let failed = result
            .hilbench
            .iter()
            .position(|r| r.location.contains(reason))
            .unwrap();
        assert!(
            result
                .hilbench
                .iter()
                .all(|r| !matches!(r.action, Action::Candidates(_) | Action::Select(_)))
        );
        choose(&panel, cx, List::Hilbench, failed);
        assert_eq!(m.selection(cx), Some(SelectionTarget::Row(row)));
    }
}

#[gpui::test]
fn studio_stale_and_updating_are_projected_without_recalculating(cx: &mut TestAppContext) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let derived = m.document.read_with(cx, |d, cx| {
        d.derived().read(cx).last_applied().unwrap().clone()
    });
    let operation = m.document.read_with(cx, |d, _| {
        d.submit(DocumentCommand::Edit {
            base: None,
            edits: vec![Edit::SetCell {
                row: d.snapshot().document.rows()[0].id,
                column: Column::Description,
                value: "fake".into(),
            }],
        })
    });
    cx.run_until_parked();
    operation.now_or_never().unwrap().unwrap();
    let current = m.document.read_with(cx, |d, _| d.snapshot().stamp.clone());
    let prepared = presentation::prepare(Input {
        current: Some(current),
        derived: Some(derived),
        studio_freshness: Some(hbs_project::revision::Freshness::Stale),
        updating: true,
        inspection: None,
        expanded: false,
        chosen: None,
        previous: Arc::new(Prepared::default()),
    });
    assert_eq!(prepared.studio_status, "낡음(기준 r0) · 갱신 중");
}

#[gpui::test]
fn previous_studio_text_stays_stale_until_new_catalog_projection_is_published(
    cx: &mut TestAppContext,
) {
    let tree = Tree::new(fixture::CSV);
    let m = Model::new(&tree, cx);
    let (panel, cx) = m.panel(cx);
    let previous = data(&panel, cx);
    let catalog = Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![],
    );
    m.project
        .update(cx, |p, cx| p.set_catalog(Some(Arc::new(catalog)), cx));
    cx.run_until_parked();
    // The model has completed the new generation, but the displayed text still
    // represents the old one. Assert before its asynchronous replacement runs.
    panel.update_in(cx, |p, w, cx| {
        *p.display.borrow_mut() = previous;
        p.refresh(w, cx);
        assert!(p.studio_status.starts_with("낡음(기준 r0)"));
    });
    cx.run_until_parked();
    assert_eq!(data(&panel, cx).studio_status, "현재(기준 r0)");
}

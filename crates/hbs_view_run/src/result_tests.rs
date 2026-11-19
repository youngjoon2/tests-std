#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::tests::fixture;
use futures::FutureExt;
use gpui::{VisualTestContext, size};
use hbs_project::{FileError, FileErrorKind, results::*, run::*, service::DocumentCommand};
#[allow(dead_code)]
#[path = "../../hbs_project/fixtures/results.rs"]
mod samples;
use fixture::Harness;

struct Test {
    h: Harness,
    visual: VisualTestContext,
    panel: Entity<ResultPanel>,
    id: RunId,
}
impl Test {
    fn new(source: &[u8]) -> Self {
        let h = Harness::default();
        h.ready();
        h.open("FAKE-source.csv", source);
        let id = h.running();
        h.stop().unwrap();
        h.cx.run_until_parked();
        Self::with(h, id)
    }
    fn with(mut h: Harness, id: RunId) -> Self {
        let w = h.workspace.clone();
        let c = h.control.clone();
        h.cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
        let window =
            h.cx.open_window(size(px(760.), px(700.)), move |window, cx| {
                let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
                let mut panel = ResultPanel::new(w, c, appearance, window, cx);
                let generation = panel.workspace.read(cx).project_generation().clone();
                panel.set_record(Some(id), &generation, cx);
                panel
            });
        let panel = window.root(&mut h.cx).unwrap();
        let visual = VisualTestContext::from_window(window.into(), &h.cx);
        let mut t = Self {
            h,
            visual,
            panel,
            id,
        };
        t.visual.update(|w, _| w.activate_window());
        t.draw();
        t
    }
    fn draw(&mut self) {
        self.visual.run_until_parked();
        PAINTED.with(|p| p.borrow_mut().clear());
        self.visual.update(|w, cx| w.draw(cx).clear(cx));
        self.visual.run_until_parked();
    }
    fn key(&mut self, key: &str) {
        self.visual.simulate_keystrokes(key);
        self.draw();
    }
    fn button(&mut self, i: usize, key: &str) {
        self.visual.update(|w, cx| {
            let focus = self.panel.read(cx).buttons[i].clone();
            w.focus(&focus, cx);
        });
        self.key(key);
    }
    fn pick(&mut self, path: Option<PathBuf>) {
        self.button(0, "enter");
        assert!(self.h.cx.did_prompt_for_paths());
        self.h.cx.simulate_path_prompt_response(|o| {
            assert!(o.files && !o.directories && !o.multiple);
            path.map(|p| vec![p])
        });
        self.draw();
    }
    fn selected(&self) -> Arc<SelectedResult> {
        self.h
            .snapshot()
            .records
            .iter()
            .find(|r| r.id == self.id)
            .unwrap()
            .result
            .selected
            .clone()
            .unwrap()
    }
    fn prepared(&self) -> Arc<Prepared> {
        self.visual.read(|cx| {
            self.panel
                .read(cx)
                .display
                .borrow()
                .prepared
                .clone()
                .unwrap()
        })
    }
    fn list(&mut self, kind: usize, index: usize) {
        self.visual.update(|w, cx| {
            let list = self.panel.read(cx).lists[kind].clone();
            w.focus(&list.focus_handle(cx), cx);
            list.update(cx, |l, cx| l.select(index, cx).unwrap());
        });
        self.draw();
    }
    fn part(&mut self, index: usize) {
        let i = self.prepared().parts.start + index;
        self.list(0, i);
    }
    fn chosen(&self) -> Option<hbs_project::selection::SelectionSnapshot> {
        self.visual.read(|cx| {
            self.h
                .workspace
                .read(cx)
                .project()
                .unwrap()
                .read(cx)
                .selection()
                .read(cx)
                .selection()
                .cloned()
        })
    }
    fn assert_painted(&self, name: &str, value: &str) {
        PAINTED.with(|p| {
            assert!(
                p.borrow()
                    .iter()
                    .any(|f| f.name == name && f.value == value),
                "missing painted {name}: {value}"
            )
        });
    }
    fn edit(&mut self, text: &str) {
        let task = self.visual.read(|cx| {
            let d = self.h.workspace.read(cx).visible().unwrap().read(cx);
            let len = d.snapshot().document.as_bytes().len();
            d.submit(DocumentCommand::Edit {
                base: None,
                edits: vec![hbs_doc::Edit::Replace {
                    span: hbs_doc::Span {
                        start: len,
                        end: len,
                    },
                    text: text.into(),
                }],
            })
        });
        self.draw();
        task.now_or_never().unwrap().unwrap();
    }
}

#[test]
fn picker_cancel_single_exact_path_missing_file_and_disconnected_read() {
    let mut t = Test::new(samples::SOURCE);
    let before = t.h.remote_counts();
    t.pick(None);
    assert!(t.h.snapshot().records[0].result.selected.is_none());
    assert!(t.h.result_snapshot().operations.is_empty());
    t.h.disconnect();
    t.draw();
    let path =
        t.h.result_path("FAKE 한글 결과 data.bin", samples::MIXED_LINES);
    t.pick(Some(path.clone()));
    assert_eq!(t.selected().path, path);
    assert_eq!(t.selected().text.kind, ResultFileDisplay::Read);
    assert_eq!(t.h.result_snapshot().operations.len(), 1);
    assert_eq!(t.h.remote_counts(), before);
    t.button(0, "space");
    t.assert_painted("result-association", ASSOCIATION_NOTICE);
    t.h.cx
        .simulate_path_prompt_response(|_| Some(vec![t.h.tree.0.join("FAKE absent.csv")]));
    t.draw();
    assert_eq!(t.selected().text.kind, ResultFileDisplay::ReadFailed);
    assert!(matches!(
        t.h.result_snapshot().operations[0].state,
        ResultActionState::Applied
    ));
    let a = t.h.result_snapshot();
    assert!(a.record(t.id).unwrap().reread.is_ok());
    assert!(
        a.record(t.id)
            .unwrap()
            .relink
            .as_ref()
            .unwrap_err()
            .description
            .starts_with("읽은 RESULT 바이트 없음")
    );
    t.button(2, "enter space");
    assert_eq!(t.h.result_snapshot().operations.len(), 1);
}

#[test]
fn picker_retains_record_and_rejects_replaced_project_and_forgotten_record() {
    let mut t = Test::new(samples::SOURCE);
    let path = t.h.result_path("FAKE.csv", samples::RESULT);
    t.button(0, "enter");
    t.button(0, "enter"); // one pending native dialog only
    t.h.project("replacement");
    t.h.cx
        .simulate_path_prompt_response(|_| Some(vec![path.clone()]));
    t.draw();
    assert!(t.h.result_snapshot().operations.is_empty());
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).notice.contains("프로젝트가 바뀜"))
    );
    t.h.project("workspace");
    t.visual.update(|_, cx| {
        let g = t.h.workspace.read(cx).project_generation().clone();
        t.panel.update(cx, |p, cx| p.set_record(Some(t.id), &g, cx));
    });
    t.draw();
    t.button(0, "space");
    t.h.forget(t.id).unwrap();
    t.h.cx.run_until_parked();
    t.h.cx.simulate_path_prompt_response(|_| Some(vec![path]));
    t.draw();
    assert!(t.h.snapshot().records.is_empty());
    assert!(t.h.result_snapshot().operations.is_empty());
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).notice.starts_with("실행 기록 없음"))
    );
}

#[test]
fn stages_reasons_original_evidence_and_association_are_painted_in_model_order() {
    let mut t = Test::new(samples::SOURCE);
    t.h.peer.reply(Feature::Get, fixture::CANCELLED);
    t.h.peer.reply(
        Feature::Summary,
        std::str::from_utf8(samples::PASSED_ZERO).unwrap(),
    );
    t.h.resume(t.id).unwrap();
    t.draw();
    let path = t.h.result_path("FAKE.csv", samples::MIXED_LINES);
    t.pick(Some(path));
    let prepared = t.prepared();
    assert!(prepared.stages.windows(2).all(|w| w[0] < w[1]));
    for (name, index) in STAGES.into_iter().zip(prepared.stages) {
        t.list(0, index);
        t.assert_painted(name, "");
    }
    for i in 0..prepared.count() {
        let fact = prepared.fact(i);
        t.list(0, i);
        t.assert_painted(&fact.name, &fact.value);
    }
    for (i, reason) in prepared.result.text.reasons.iter().enumerate() {
        t.list(3, i);
        t.assert_painted(reason.source_text, &reason.description);
    }
    assert_eq!(prepared.result.text.timing.notice, "미확인(받는 길 없음)");
    assert!(
        prepared
            .before
            .iter()
            .any(|f| f.value == std::str::from_utf8(samples::PASSED_ZERO).unwrap())
    );
    assert!(
        prepared
            .after
            .iter()
            .any(|f| f.name == "fake_absent" && f.value == "없음")
    );
    t.button(0, "enter");
    t.assert_painted("result-association", ASSOCIATION_NOTICE);
    t.h.cx.simulate_path_prompt_response(|_| None);
    t.draw();
}

#[test]
fn all_lookup_outcomes_original_cells_candidates_and_shared_selection() {
    let mut t = Test::new(samples::SOURCE);
    let bytes = String::from_utf8(samples::MIXED_LINES.to_vec())
        .unwrap()
        .replace(",Fail,", ",FAKE_OK,");
    let path = t.h.result_path("FAKE.csv", bytes.as_bytes());
    t.pick(Some(path));
    for (part, label) in [
        (4, "모호(후보 목록)"),
        (5, "정확"),
        (6, "슬롯까지"),
        (7, "없음"),
    ] {
        t.part(part);
        t.assert_painted(
            label,
            match t.prepared().part(part).unwrap() {
                PartText::Line(l) => &l.raw,
                _ => panic!(),
            },
        );
    }
    t.part(4);
    assert!(t.chosen().is_none());
    assert!(t.visual.read(|cx| t.panel.read(cx).candidate.is_none()));
    let ids = t
        .visual
        .read(|cx| match &t.panel.read(cx).display.borrow().rows {
            Rows::Many { ids, .. } => ids.clone(),
            _ => panic!(),
        });
    assert_eq!(ids.len(), 2);
    t.list(2, 1);
    assert!(t.chosen().is_none());
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).source_raw.contains("second"))
    );
    t.button(12, "enter");
    let expected = t
        .prepared()
        .links()
        .unwrap()
        .source
        .row(ids[1])
        .unwrap()
        .current_row
        .unwrap();
    assert_eq!(t.chosen().unwrap().target, SelectionTarget::Row(expected));
    t.part(5);
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).source_number.contains('6'))
    );
    t.button(12, "space");
    assert_ne!(t.chosen().unwrap().target, SelectionTarget::Row(expected));
    t.part(6);
    t.button(12, "enter");
    assert_eq!(
        t.chosen().unwrap().target,
        SelectionTarget::Slot(hbs_doc::SlotKey { tc: 2, sequence: 1 })
    );
    for part in [0, 1, 2, 3, 8, 9] {
        t.part(part);
        let d = t
            .visual
            .read(|cx| t.panel.read(cx).display.borrow().details.clone());
        assert!(
            d.iter()
                .any(|f| f.name == "연결 설명" && !f.value.is_empty())
        );
    }
    t.part(5);
    let d = t
        .visual
        .read(|cx| t.panel.read(cx).display.borrow().details.clone());
    assert!(d.iter().any(|f| f.value == "\"FAKE quoted\""));
    assert!(d.iter().any(|f| f.value == "FAKE_OK"));
}

#[test]
fn edit_reload_other_document_missing_document_and_unknown_origin_block_selection() {
    let mut t = Test::new(samples::SOURCE);
    let path = t.h.result_path("FAKE.csv", samples::MIXED_LINES);
    t.pick(Some(path.clone()));
    t.part(5);
    t.button(12, "enter");
    let original = t.chosen().unwrap();
    t.edit("2,1,Other,,,FAKE new row\n");
    t.part(5);
    t.button(12, "enter");
    assert_eq!(t.chosen().unwrap().target, original.target);
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).selection_reason.contains("편집"))
    );
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).source_raw.contains("third"))
    );
    t.button(2, "enter");
    t.part(5);
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).selection_reason.contains("다름"))
    );
    t.h.open("FAKE-other.csv", samples::SOURCE);
    t.draw();
    t.part(5);
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).selection_reason.contains("다른 문서"))
    );
    t.h.cx
        .update(|cx| t.h.workspace.update(cx, |w, cx| w.show_document(None, cx)))
        .unwrap();
    t.draw();
    t.part(5);
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).selection_reason.contains("제공 안 됨"))
    );
    t.h.open("FAKE-source.csv", samples::SOURCE);
    t.draw();
    t.h.finish_result(t.h.select_result(t.id, path).unwrap())
        .unwrap();
    t.draw();
    t.part(5);
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).selection_reason.contains("이 패널"))
    );
    t.button(12, "enter");
    assert_eq!(t.chosen().unwrap().target, original.target);
}

#[test]
fn reread_is_explicit_relink_retains_deleted_file_bytes_and_job_updates_reuse_rows() {
    let mut t = Test::new(samples::SOURCE);
    let path = t.h.result_path("FAKE.csv", samples::MIXED_LINES);
    t.pick(Some(path.clone()));
    let selected = t.selected();
    let operation = t.h.result_snapshot().operations[0].request.clone();
    std::fs::write(&path, samples::OPEN_QUOTE).unwrap();
    t.edit("# FAKE edit\n");
    t.h.peer.reply(Feature::Get, fixture::RUNNING);
    t.h.resume(t.id).unwrap();
    t.draw();
    assert!(Arc::ptr_eq(&selected, &t.selected()));
    assert_eq!(t.h.result_snapshot().operations[0].request, operation);
    t.h.stop().unwrap();
    t.draw();
    t.h.advance(3600);
    assert!(Arc::ptr_eq(&selected, &t.selected()));
    let before = t.h.remote_counts();
    t.button(1, "space");
    assert_eq!(t.selected().bytes.as_deref(), Some(samples::OPEN_QUOTE));
    std::fs::remove_file(path).unwrap();
    t.button(2, "enter");
    assert_eq!(t.selected().bytes.as_deref(), Some(samples::OPEN_QUOTE));
    t.button(1, "enter");
    assert_eq!(t.selected().text.kind, ResultFileDisplay::ReadFailed);
    assert_eq!(t.h.remote_counts(), before);
}

#[test]
fn waiting_superseded_late_missing_and_immediate_rejections_keep_descriptions() {
    let mut t = Test::new(samples::SOURCE);
    let one = t.h.result_path("FAKE-one.csv", samples::MIXED_LINES);
    let two = t.h.result_path("FAKE-two.csv", samples::OPEN_QUOTE);
    let release = t.h.hold_run_queue();
    t.pick(Some(one.clone()));
    assert!(matches!(
        t.h.result_snapshot().operations[0].state,
        ResultActionState::Waiting
    ));
    t.list(4, 0);
    t.assert_painted(
        &format!("기록 {} · RESULT 고르기", t.id.0),
        "RESULT 요청을 기다리는 중",
    );
    t.pick(Some(two.clone()));
    release.send(()).unwrap();
    t.draw();
    assert_eq!(t.selected().path, two);
    assert!(
        t.h.result_snapshot()
            .operations
            .iter()
            .any(|o| o.description == "나중 RESULT 요청에 밀림")
    );
    let release = t.h.hold_run_queue();
    t.pick(Some(one));
    t.h.forget(t.id).unwrap();
    release.send(()).unwrap();
    t.draw();
    assert!(t.h.snapshot().records.is_empty());
    let operations = t.h.result_snapshot();
    let i = operations.operations.iter().position(|o| matches!(&o.state, ResultActionState::Rejected(e) if e.kind == ResultRejectionKind::MissingRun)).unwrap();
    t.list(4, i);
    t.assert_painted(
        &format!("기록 {} · RESULT 고르기", t.id.0),
        &operations.operations[i].description,
    );
}

#[test]
fn ten_thousand_parts_are_virtual_and_keep_the_model_arc() {
    let mut t = Test::new(samples::SOURCE);
    let mut bytes = samples::HEADER_ONLY.to_vec();
    for _ in 0..10_000 {
        bytes.extend_from_slice(b"2,1,Other,,,FAKE,,FAKE_OK,FAKE_REASON\n");
    }
    let path = t.h.result_path("FAKE-large.csv", &bytes);
    t.pick(Some(path));
    let prepared = t.prepared();
    t.part(5000);
    let frame = t
        .visual
        .read(|cx| t.panel.read(cx).lists[0].read(cx).frame());
    assert!(frame.constructed > 0 && frame.constructed < 20);
    assert!(frame.painted.len() <= 9);
    assert!(Arc::ptr_eq(
        prepared.result.text.result.as_ref().unwrap(),
        &t.selected().text
    ));
    let before = t.h.remote_counts();
    let paints = PAINTED.with(|p| p.borrow().len());
    t.h.advance(3600);
    assert_eq!(t.h.remote_counts(), before);
    assert_eq!(PAINTED.with(|p| p.borrow().len()), paints);
    assert!(Arc::ptr_eq(
        prepared.result.text.result.as_ref().unwrap(),
        t.prepared().result.text.result.as_ref().unwrap()
    ));
}

#[test]
fn overlapping_requests_require_relink_before_current_selection() {
    let mut t = Test::new(samples::SOURCE);
    let path = t.h.result_path("FAKE.csv", samples::MIXED_LINES);
    let release = t.h.hold_run_queue();
    t.pick(Some(path.clone()));
    t.pick(Some(path));
    release.send(()).unwrap();
    t.draw();
    t.part(5);
    t.button(12, "enter");
    assert!(t.chosen().is_none());
    t.button(2, "enter");
    t.part(5);
    t.button(12, "enter");
    assert!(t.chosen().is_some());
}

#[test]
fn stale_button_token_does_not_send_to_new_snapshot_or_project() {
    let mut t = Test::new(samples::SOURCE);
    let token = t.visual.read(|cx| t.panel.read(cx).painted_token());
    t.h.refresh();
    t.draw();
    t.visual
        .update(|_, cx| t.panel.update(cx, |p, cx| p.activate(0, token, cx)));
    assert!(!t.h.cx.did_prompt_for_paths());
    let token = t.visual.read(|cx| t.panel.read(cx).painted_token());
    t.h.project("replacement");
    t.visual
        .update(|_, cx| t.panel.update(cx, |p, cx| p.activate(0, token, cx)));
    assert!(!t.h.cx.did_prompt_for_paths());
    assert!(t.h.result_snapshot().operations.is_empty());
}

#[test]
fn tab_enter_space_reach_actions_parts_candidates_and_current_selection() {
    let mut t = Test::new(samples::SOURCE);
    let path = t.h.result_path("FAKE.csv", samples::MIXED_LINES);
    t.pick(Some(path));
    t.button(0, "tab space"); // reread
    assert_eq!(
        t.h.result_snapshot().operations[0].action,
        ResultAction::Reread
    );
    t.key("tab enter"); // relink
    assert_eq!(
        t.h.result_snapshot().operations[0].action,
        ResultAction::Relink
    );
    t.button(8, "space"); // first part (header)
    for _ in 0..4 {
        t.button(9, "enter");
    }
    assert_eq!(t.visual.read(|cx| t.panel.read(cx).part), Some(4));
    assert!(t.chosen().is_none());
    t.button(11, "space");
    assert_eq!(t.visual.read(|cx| t.panel.read(cx).candidate), Some(0));
    t.key("tab enter");
    assert!(t.chosen().is_some());
}

#[test]
fn reload_never_reuses_matching_row_numbers_and_pending_edits_keep_old_source() {
    let mut t = Test::new(samples::SOURCE);
    let path = t.h.result_path("FAKE.csv", samples::MIXED_LINES);
    let release = t.h.hold_run_queue();
    t.pick(Some(path));
    t.edit("# FAKE edited while reading\n");
    release.send(()).unwrap();
    t.draw();
    t.part(5);
    t.button(12, "enter");
    assert!(t.chosen().is_none());
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).selection_reason.contains("편집"))
    );
    let document = t
        .visual
        .read(|cx| t.h.workspace.read(cx).visible().unwrap().clone());
    let reload = t
        .visual
        .read(|cx| document.read(cx).submit(DocumentCommand::Reload));
    t.draw();
    reload.now_or_never().unwrap().unwrap();
    t.part(5);
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).selection_reason.contains("다시 읽음"))
    );
    t.button(2, "enter");
    t.part(5);
    t.button(12, "space");
    let first = t.chosen().unwrap();
    std::fs::write(t.h.tree.0.join("workspace/FAKE-source.csv"), b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,unrelated\n2,1,Other,,,different\n").unwrap();
    let reload = t
        .visual
        .read(|cx| document.read(cx).submit(DocumentCommand::Reload));
    t.draw();
    reload.now_or_never().unwrap().unwrap();
    t.part(5);
    t.button(12, "enter");
    assert_eq!(t.chosen().unwrap().origin, first.origin);
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).source_raw.contains("third"))
    );
    assert!(
        t.visual
            .read(|cx| t.panel.read(cx).selection_reason.contains("다시 읽음"))
    );
}

#[test]
fn restored_unconnected_results_and_non_data_shapes_remain_inspectable() {
    let h = Harness::default();
    h.ready();
    let id = h.running();
    h.stop().unwrap();
    h.cx.run_until_parked();
    h.disconnect();
    h.project("replacement");
    h.project("workspace");
    let mut t = Test::with(h, id);
    let before = t.h.remote_counts();
    for bytes in [
        samples::UNBOUND,
        samples::OPEN_QUOTE,
        samples::NON_UTF8,
        samples::BOM_CRLF,
    ] {
        let path = t.h.result_path("FAKE.csv", bytes);
        t.pick(Some(path));
        assert_eq!(t.selected().bytes.as_deref(), Some(bytes));
        let p = t.prepared();
        for i in 0..p.parts.len() {
            t.part(i);
            let details = t
                .visual
                .read(|cx| t.panel.read(cx).display.borrow().details.clone());
            assert!(!details.is_empty());
        }
    }
    assert_eq!(t.h.remote_counts(), before);
    assert!(t.h.snapshot().next_query_at.is_none());
}

#[test]
fn unchosen_and_failed_file_actions_have_model_availability_in_the_view() {
    let mut t = Test::new(samples::SOURCE);
    let before = t.h.result_snapshot();
    t.button(1, "enter space");
    t.button(2, "enter space");
    assert_eq!(
        t.h.result_snapshot().operations.len(),
        before.operations.len()
    );
    let token = t.visual.read(|cx| t.panel.read(cx).painted_token());
    t.visual
        .update(|_, cx| t.panel.update(cx, |p, cx| p.activate(1, token, cx)));
    t.draw();
    assert_eq!(
        t.visual.read(|cx| t.panel.read(cx).notice.clone()).as_ref(),
        format!("RESULT 고르지 않음: 실행 {}", t.id.0)
    );
    assert!(t.h.result_snapshot().operations.is_empty());
}

//! Only GPUI TestPlatform input/paint; no native desktop access.
#![allow(clippy::unwrap_used, clippy::expect_used)] // Contract assertions.
use super::*;
use crate::{panel::Command, presentation::*};
use futures::FutureExt;
use gpui::{Focusable, VisualTestContext, px, size};
use hbs_doc::{Edit, Span};
use hbs_project::{conversation::*, proposal_review::*, service::*};
#[path = "../../hbs_project/fixtures/proposal_review.rs"]
mod fixture;
use fixture::{BASE, HEADER, Scene, TARGET};
#[path = "additional_tests.rs"]
mod additional;

struct Ui<'a> {
    panel: Entity<ReviewPanel>,
    cx: &'a mut VisualTestContext,
}
impl<'a> Ui<'a> {
    fn new(scene: &'a mut Scene) -> Self {
        scene.h.cx.update(|cx| {
            install_keymap(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let workspace = scene.h.workspace.clone();
        let service = scene.h.service.clone();
        let (panel, cx) = scene.h.cx.add_window_view(|w, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
            ReviewPanel::new(workspace, service, appearance, w, cx)
        });
        cx.simulate_resize(size(px(1400.), px(800.)));
        let mut ui = Self { panel, cx };
        ui.draw();
        ui
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|w, cx| w.draw(cx).clear(cx));
    }
    fn act(&mut self, action: impl FnOnce(&mut ReviewPanel, &mut gpui::Context<ReviewPanel>)) {
        self.cx.update(|_, cx| self.panel.update(cx, action));
        self.draw();
    }
    fn command(&mut self, command: Command) {
        self.act(|p, cx| p.command(command, cx));
    }
    fn choose(&mut self, index: usize) {
        self.act(|p, _| {
            p.current = p.current.map(|(key, _)| (key, index));
        });
    }
    fn key(&mut self, key: &str) {
        self.cx.simulate_keystrokes(key);
        self.draw();
    }
    fn focus(&mut self) {
        self.cx.update(|w, cx| {
            let f = self.panel.focus_handle(cx);
            w.focus(&f, cx);
        });
        self.draw();
    }
    fn button(&mut self, index: usize, key: &str) {
        self.cx.update(|w, cx| {
            let f = self.panel.read(cx).buttons[index].clone();
            w.focus(&f, cx);
        });
        self.draw();
        self.key(key);
    }
    fn rows(&mut self) -> Vec<Row> {
        self.cx.update(|_, cx| self.panel.read(cx).rows())
    }
    fn painted(&mut self, needle: &str) {
        let rows = self.rows();
        if let Some(index) = rows
            .iter()
            .position(|r| r.text.contains(needle) || r.notation.contains(needle))
        {
            self.act(|p, cx| p.list.update(cx, |l, cx| l.select(index, cx).unwrap()));
        }
        crate::text::take_painted();
        self.cx
            .update(|_, cx| self.panel.update(cx, |_, cx| cx.notify()));
        self.cx.update(|w, cx| w.draw(cx).clear(cx));
        let painted = crate::text::take_painted();
        assert!(
            painted
                .iter()
                .any(|(source, actual, bounds)| source.contains(needle)
                    && !actual.is_empty()
                    && source.split(['\r', '\n']).next().is_some_and(|line| {
                        let drawn = actual.split(['\r', '\n']).next().unwrap_or_default();
                        if let Some(prefix) = drawn.strip_suffix('…') {
                            !prefix.is_empty() && line.starts_with(prefix)
                        } else {
                            drawn == line
                        }
                    })
                    && bounds.size.width > px(0.)
                    && bounds.size.height > px(0.)),
            "text was not painted: {needle}"
        );
    }
    fn state(&mut self) -> Selection {
        self.cx.update(|_, cx| {
            let p = self.panel.read(cx);
            p.selections[&p.current.unwrap().0].clone()
        })
    }
}

#[test]
fn rendered_units_keep_model_numbers_slots_raw_reasons_and_block_buttons_and_keys() {
    let mut scene = Scene::new(BASE);
    scene.target(TARGET);
    let document = scene.document.clone();
    let service = scene.h.service.clone();
    let mut ui = Ui::new(&mut scene);
    for text in [
        HEADING,
        NUMBERING,
        "변경 제안: 슬롯 7개, 행 9개",
        "현재: 지금 문서에 대한 제안",
        "검토 단위 0",
        "슬롯 없음",
        "기준·대상 · TC 1 / Sequence 1",
        "여러 슬롯에 걸친",
        "기준 · TC 1 / Sequence 4",
        "대상 · TC 1 / Sequence 5",
        "⚠ 대상 물리 행 11 · 구간 5",
        "  \"\"FAKE\"\"  ",
        "깨진 미확정 표시",
        UNCONFIRMED,
    ] {
        ui.painted(text);
    }
    let before = ui
        .cx
        .update(|_, cx| document.read(cx).snapshot().stamp.clone());
    ui.choose(4);
    ui.command(Command::Expand);
    ui.button(3, "enter");
    ui.focus();
    ui.key("alt-y");
    assert!(ui.state().marks.iter().all(|m| *m == Mark::Undecided));
    ui.painted("⚠ 미확정 표시 원문");
    ui.key("shift-alt-y");
    assert_eq!(
        ui.state()
            .marks
            .iter()
            .filter(|m| **m == Mark::Accepted)
            .count(),
        6
    );
    assert!(ui.state().marks[4] == Mark::Undecided);
    ui.painted("미확정 검토 단위 1개 건너뜀");
    assert_eq!(
        ui.cx
            .update(|_, cx| document.read(cx).snapshot().stamp.clone()),
        before
    );
    assert!(
        ui.cx
            .update(|_, cx| service.read(cx).last_apply().is_none())
    );
    ui.key("ctrl-alt-z");
    assert!(ui.state().marks[4] == Mark::Rejected);
    ui.key("shift-alt-z");
    assert!(ui.state().marks.iter().all(|m| *m == Mark::Rejected));
    ui.button(5, "space");
    assert!(ui.state().marks.iter().all(|m| *m == Mark::Undecided));
    drop(ui);
    scene.close();
}

#[test]
fn two_units_submit_once_sorted_preserve_rejected_bytes_and_one_document_undo() {
    let mut scene = Scene::new(BASE);
    scene.target(TARGET);
    let doc = scene.document.clone();
    let mut ui = Ui::new(&mut scene);
    ui.button(8, "enter");
    assert!(
        ui.cx
            .update(|_, cx| ui.panel.read(cx).submissions.is_empty())
    );
    ui.choose(1);
    ui.command(Command::Accept);
    ui.choose(3);
    ui.command(Command::Reject);
    ui.choose(5);
    ui.command(Command::Accept);
    ui.act(|p, cx| {
        p.command(Command::Apply, cx);
        p.command(Command::Apply, cx);
    });
    ui.cx.update(|_, cx| {
        let p = ui.panel.read(cx);
        assert_eq!(p.submissions.len(), 1);
        assert_eq!(p.submissions[0].1, vec![1, 2, 6]);
    });
    assert_eq!(
        ui.cx
            .update(|_, cx| doc.read(cx).snapshot().document.source().to_owned()),
        BASE.replace("first", "FIRST")
            .replace("second", "SECOND")
            .replace("safe", "SAFE")
    );
    for text in [
        "반영됨: 이번 반영",
        UNDO,
        "반영 요청한 검토 단위(0부터): 1, 5",
        "낡음: 제안의 기준 이후 문서가 바뀜",
        "나머지 단위는 같은 제안으로",
    ] {
        ui.painted(text);
    }
    ui.button(8, "space");
    assert_eq!(ui.cx.update(|_, cx| ui.panel.read(cx).submissions.len()), 1);
    let undo = ui
        .cx
        .update(|_, cx| doc.read(cx).submit(DocumentCommand::Undo));
    ui.draw();
    undo.now_or_never().unwrap().unwrap();
    assert_eq!(
        ui.cx
            .update(|_, cx| doc.read(cx).snapshot().document.source().to_owned()),
        BASE
    );
    assert!(!ui.cx.update(|_, cx| doc.read(cx).snapshot().can_undo));
    drop(ui);
    scene.close();
}

#[test]
fn unconfirmed_result_text_uses_exact_model_unit_mapping_and_stays_at_its_proposal() {
    let mut scene = Scene::new(BASE);
    scene.target(TARGET);
    let key = (scene.turn, scene.attachment);
    let service = scene.h.service.clone();
    let mut ui = Ui::new(&mut scene);
    let request = ui
        .cx
        .update(|_, cx| service.update(cx, |s, cx| s.apply(key.0, key.1, vec![5], cx)));
    ui.draw();
    let result = request.now_or_never().unwrap();
    let review = ui
        .cx
        .update(|_, cx| ui.panel.read(cx).cache.proposals[&key].review.clone());
    assert_eq!(review.unit_for_change(5), Some(4));
    let text = apply_result_description(&result, Some(&review));
    assert_eq!(text, "미확정값으로 반영 전체 거절 · 구간 5 (검토 단위 4)");
    ui.act(|p, cx| p.result(key, text.clone().into(), cx));
    ui.painted(&text);
    ui.painted("턴 1 · 첨부 1 · 반영 결과");
    ui.painted("검토 단위 4");
    ui.choose(4);
    ui.command(Command::Expand);
    ui.painted("구간 5 · ~ 변경");
    drop(ui);
    scene.close();
}

#[test]
fn edit_reload_close_and_project_replacement_invalidate_without_timers() {
    for action in 0..4 {
        let mut scene = Scene::new(BASE);
        scene.target(TARGET);
        let doc = scene.document.clone();
        let project = scene.h.project.clone();
        let workspace = scene.h.workspace.clone();
        let path = scene.h.tree.0.join("original.csv");
        let mut ui = Ui::new(&mut scene);
        ui.command(Command::AcceptAll);
        match action {
            0 | 1 => {
                let command = if action == 0 {
                    DocumentCommand::Edit {
                        base: None,
                        edits: vec![Edit::Replace {
                            span: Span { start: 0, end: 0 },
                            text: "# FAKE edit\n".into(),
                        }],
                    }
                } else {
                    std::fs::write(path, format!("# FAKE reload\n{BASE}")).unwrap();
                    DocumentCommand::Reload
                };
                let op = ui.cx.update(|_, cx| doc.read(cx).submit(command));
                ui.draw();
                op.now_or_never().unwrap().unwrap();
                ui.painted("낡음: 제안의 기준 이후 문서가 바뀜");
            }
            2 => {
                ui.cx
                    .update(|_, cx| project.update(cx, |p, cx| p.close(&doc, cx)));
                ui.draw();
                ui.painted("반영 불가: 문서가 닫힘");
                ui.painted("문서 닫힘 · 작업공간 이름: document-1.csv");
            }
            _ => {
                ui.cx
                    .update(|_, cx| workspace.update(cx, |w, cx| w.set_project(None, cx)));
                ui.draw();
                ui.painted("반영 불가: 문서가 닫힘");
            }
        }
        ui.button(8, "enter");
        assert!(
            ui.cx
                .update(|_, cx| ui.panel.read(cx).submissions.is_empty())
        );
        ui.painted("검토 단위 1");
        drop(ui);
        scene.close();
    }
}

#[test]
fn collection_outcomes_extras_and_cancelled_proposal_are_painted() {
    for case in 0..6 {
        let mut scene = Scene::new(BASE);
        let edits = match case {
            0 => vec![],
            1 => vec![script::ScriptEdit::RemoveAttachment {
                id: scene.attachment,
            }],
            2 => vec![script::ScriptEdit::WriteAttachment {
                id: scene.attachment,
                bytes: vec![0xff, 0x80, 0, 0x41],
            }],
            3 => vec![script::ScriptEdit::ResizeAttachment {
                id: scene.attachment,
                size: 1_048_577,
            }],
            4 => vec![
                script::ScriptEdit::ExtraFile {
                    name: "FAKE-extra.txt".into(),
                    bytes: b"FAKE".to_vec(),
                },
                script::ScriptEdit::ExtraDirectory {
                    name: "FAKE-folder".into(),
                },
            ],
            _ => vec![script::ScriptEdit::WriteAttachment {
                id: scene.attachment,
                bytes: TARGET.as_bytes().to_vec(),
            }],
        };
        if case == 5 {
            scene
                .h
                .cx
                .update(|cx| scene.h.service.update(cx, |s, cx| s.cancel(cx)))
                .unwrap();
            scene
                .control
                .push(script::ScriptStep::Collect {
                    response: fixture::RESPONSE.replace("end_turn", "cancelled"),
                    edits,
                })
                .unwrap();
            scene.h.cx.run_until_parked();
        } else {
            scene.collect(edits);
        }
        let mut ui = Ui::new(&mut scene);
        ui.painted("사용자 문서:");
        ui.painted("original.csv");
        ui.painted(EXTRA_NOTICE);
        ui.painted(EXTRA_ORIGIN);
        match case {
            0 => ui.painted("바뀌지 않음"),
            1 => ui.painted("없어짐: 문서 전체 삭제 제안이 아님"),
            2 => {
                ui.painted("UTF-8 아님: 4바이트");
                ui.painted("FF 80 00 41");
            }
            3 => ui.painted("크기 한도 초과: 1048577바이트 · 한도 1048576바이트"),
            4 => {
                ui.painted("제안 밖 수집 목록: 2개");
                ui.painted("FAKE-extra.txt · 파일");
                ui.painted("FAKE-folder · 폴더");
                assert_eq!(
                    ui.rows()
                        .iter()
                        .filter(|r| r.text.contains("FAKE-extra.txt · 파일"))
                        .count(),
                    1
                );
            }
            _ => {
                ui.painted("취소됨 · 제안 자동 수락 없음");
                assert!(ui.state().marks.iter().all(|m| *m == Mark::Undecided));
            }
        }
        drop(ui);
        scene.close();
    }
}

#[test]
fn raw_source_slices_keep_crlf_bom_quotes_whitespace_and_marker_locations() {
    let base = format!("{HEADER}1,1,Fake,,,  old  \r\n# keep\n");
    let target = format!("\u{feff}{HEADER}1,1,Fake,,,\"  ⟦미확정: \"\"FAKE\"\" ⟧  \"\r\n# keep\n");
    let mut scene = Scene::new(&base);
    scene.target(&target);
    let mut ui = Ui::new(&mut scene);
    ui.choose(0);
    ui.command(Command::Expand);
    ui.choose(1);
    ui.command(Command::Expand);
    ui.painted("[BOM]");
    ui.painted("[CR][LF]");
    ui.painted("⚠ 미확정 표시 원문");
    let raw: String = ui
        .rows()
        .iter()
        .filter(|r| r.raw)
        .map(|r| r.text.as_ref())
        .collect();
    assert_eq!(
        raw,
        "\u{feff}1,1,Fake,,,  old  \r\n1,1,Fake,,,\"  ⟦미확정: \"\"FAKE\"\" ⟧  \"\r\n"
    );
    for row in ui
        .rows()
        .into_iter()
        .filter(|r| r.raw && !r.text.trim().is_empty() && r.text.as_ref() != "\u{feff}")
    {
        ui.painted(&row.text);
    }
    assert_eq!(
        ui.rows()
            .iter()
            .filter(|r| r.raw && r.marker)
            .map(|r| r.text.as_ref())
            .collect::<String>(),
        "⟦미확정: \"\"FAKE\"\" ⟧"
    );
    drop(ui);
    scene.close();
}

#[test]
fn ten_thousand_lines_virtualize_and_same_arc_is_prepared_once() {
    let mut base = HEADER.to_owned();
    for i in 1..=10_000 {
        base.push_str(&format!("{i},1,Fake,,,FAKE\n"));
    }
    let mut scene = Scene::new(&base);
    scene.target(HEADER);
    let mut ui = Ui::new(&mut scene);
    ui.command(Command::Expand);
    assert!(ui.rows().len() > 20_000);
    let count = ui.rows().len();
    for index in [0, count / 2, count - 1] {
        ui.act(|p, cx| p.list.update(cx, |l, cx| l.select(index, cx).unwrap()));
        ui.cx.update(|_, cx| {
            let frame = ui.panel.read(cx).list.read(cx).frame();
            assert!(frame.constructed > 0 && frame.constructed < 100);
            assert!(frame.painted.iter().any(|(i, _)| *i == index));
        });
    }
    ui.command(Command::AcceptAll);
    ui.command(Command::Clear);
    ui.command(Command::Expand);
    assert_eq!(ui.cx.update(|_, cx| ui.panel.read(cx).cache.prepared), 1);
    drop(ui);
    scene.close();
}

#[test]
fn tab_enter_space_reaches_navigation_marks_expand_apply_and_pages() {
    let mut scene = Scene::new(BASE);
    scene.target(TARGET);
    let mut ui = Ui::new(&mut scene);
    ui.focus();
    ui.key("tab tab enter"); // Next unit.
    assert_eq!(
        ui.cx.update(|_, cx| ui.panel.read(cx).current.unwrap().1),
        1
    );
    ui.key("tab space");
    assert!(ui.state().expanded[1]);
    ui.key("tab enter");
    assert!(ui.state().marks[1] == Mark::Accepted);
    ui.key("tab space");
    assert!(ui.state().marks[1] == Mark::Rejected);
    ui.key("tab enter");
    assert!(ui.state().marks.iter().all(|m| *m == Mark::Undecided));
    ui.key("tab space");
    assert_eq!(
        ui.state()
            .marks
            .iter()
            .filter(|m| **m == Mark::Accepted)
            .count(),
        6
    );
    ui.key("tab tab enter"); // Skip reject all and confirm.
    assert_eq!(ui.cx.update(|_, cx| ui.panel.read(cx).submissions.len()), 1);
    ui.key("tab tab space");
    ui.painted(UNDO);
    drop(ui);
    scene.close();
}

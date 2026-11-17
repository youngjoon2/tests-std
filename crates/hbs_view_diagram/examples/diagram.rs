//! Fake development specimen. Built by the developer; opened only by the user.
//! GPUI public window APIs, zed e8bc16acee5ae1937600d571d441c4b5d7b0d288,
//! crates/gpui/src/app.rs (Apache-2.0); implementation written here, not copied.
#![cfg_attr(windows, windows_subsystem = "windows")]

use gpui::{
    Bounds, Context, Entity, FocusHandle, Focusable, Render, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, size,
};
use hbs_catalog::{
    Catalog, Command, CommandKind, ContractId, Evidence, EvidenceKind, Knowledge, Versions,
    WaitBehavior,
};
use hbs_doc::Document;
use hbs_plan::{Analysis, calculate_analysis};
use hbs_ui::{
    Button, FocusRegion, UiAppearance, focus_handle, focus_scope, install_text_input_keymap,
};
use hbs_view_diagram::{DiagramPanel, install_diagram_keymap};
use std::{cell::Cell, process::ExitCode, rc::Rc, sync::Arc};

const TITLE: &str = "가짜 명령 지식 — 개발용 견본";
// 문서 03 §1 L19–20 / §3 L45–46, fake evidence kinds under §4 L55–59.
const PLAN: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,FakeAction,,100,첫 Action\n",
    "1,1,FakeAction,,300,공유 창을 정한 Action\n",
    "1,1,FakeReceive,,1000,수신 관측\n",
    "1,1,FakeState,,1000,상태 확보\n",
    "1,1,FakeStored,,1000,저장 결과 검사\n",
    "1,2,Wait,waitTime=50,100,직접 대기와 공유 창 분리\n",
    "1,3,Wait,waitTime=100,0,zero-cycle도 inline 동작 수행\n",
    "1,4,FakeConditional,maximum=250,0,조건 대기 계획 상한\n",
    "2,1,FakeReceive,,120,Expect-only\n",
    "2,2,FakeAction,,0,zero-cycle\n",
    "2,3,FakeUnknown,,0,분류 제공 안 됨\n",
    "2,4,\"  FakeAction  \",,0,\"  한글 설명과 인용된 값, 둘레 공백을 보존하는 아주 긴 Description입니다. 툴팁에서 전체 원문을 확인하세요.  \"\n",
);
// 문서 02 §3 L51–55: original CSV, without file IO or number rewriting.
const CONTEXT: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,SetContextValue,key=counter;value=3,0,저장\n",
    "1,1,ExpectContextValue,contextVar=counter;expected=3;op=EQ,0,확인\n",
    "1,2,Wait,waitTime=100,0,100ms 직접 대기\n",
);

fn fake_catalog() -> Result<Catalog, hbs_catalog::InvalidContractId> {
    let name = ContractId::new("HC-159")?;
    let classification = ContractId::new("HC-154")?;
    let mut commands = Vec::new();
    for (name_text, kind, evidence) in [
        ("FakeAction", CommandKind::Action, None),
        ("Wait", CommandKind::Wait, None),
        ("FakeConditional", CommandKind::Action, None),
        (
            "FakeReceive",
            CommandKind::Expect,
            Some(EvidenceKind::ReceptionWindow),
        ),
        (
            "FakeState",
            CommandKind::Expect,
            Some(EvidenceKind::StateCapture),
        ),
        (
            "FakeStored",
            CommandKind::Expect,
            Some(EvidenceKind::StoredResult),
        ),
        ("SetContextValue", CommandKind::Action, None),
        (
            "ExpectContextValue",
            CommandKind::Expect,
            Some(EvidenceKind::StateCapture),
        ),
    ] {
        let mut command = Command::new(name_text, Evidence::unverified(name.clone()));
        command.kind = Knowledge::unverified(kind, classification.clone());
        if let Some(evidence) = evidence {
            command.evidence_kind = Knowledge::unverified(evidence, ContractId::new("HC-190")?);
        }
        if name_text == "FakeConditional" {
            command.wait_behavior = Knowledge::unverified(
                WaitBehavior::Conditional {
                    timeout_param: "maximum".into(),
                },
                ContractId::new("HC-213")?,
            );
        }
        commands.push(command);
    }
    commands.push(Command::new("FakeUnknown", Evidence::unverified(name)));
    Ok(Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    ))
}

struct Specimen {
    panel: Entity<DiagramPanel>,
    analyses: [Arc<Analysis>; 2],
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    buttons: [FocusHandle; 2],
}
impl Specimen {
    fn new(analyses: [Arc<Analysis>; 2], window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let region = FocusRegion::new(0, cx);
        let panel = cx.new(|cx| {
            DiagramPanel::from_analysis(
                analyses[0].clone(),
                TITLE,
                appearance.clone(),
                region,
                window,
                cx,
            )
        });
        window.focus(&panel.read(cx).focus_handle(cx), cx);
        Self {
            panel,
            analyses,
            appearance,
            focus: cx.focus_handle(),
            buttons: [focus_handle(0, cx), focus_handle(1, cx)],
        }
    }
}
impl Render for Specimen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut toolbar = div().flex().flex_shrink_0();
        for (index, title) in ["문서 03 · 관측·증거·대기", "문서 02 · context 예시"]
            .into_iter()
            .enumerate()
        {
            let panel = self.panel.clone();
            let analysis = self.analyses[index].clone();
            toolbar = toolbar.child(
                Button::new(
                    ("sample", index),
                    title,
                    &self.buttons[index],
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    panel.update(cx, |panel, cx| {
                        panel.set_analysis(analysis.clone(), TITLE, window, cx)
                    })
                }),
            );
        }
        focus_scope("specimen", &self.focus, self.appearance.read(cx).snapshot())
            .size_full()
            .flex()
            .flex_col()
            .child(toolbar)
            .child(div().flex_1().min_h_0().child(self.panel.clone()))
    }
}

fn main() -> ExitCode {
    let catalog = match fake_catalog() {
        Ok(catalog) => catalog,
        Err(error) => {
            eprintln!("specimen: {error}");
            return ExitCode::FAILURE;
        }
    };
    // Fixed, tiny in-memory inputs before the GUI event loop. No file IO.
    let analyses = [
        Arc::new(calculate_analysis(
            &Document::from_text(PLAN),
            Some(&catalog),
        )),
        Arc::new(calculate_analysis(
            &Document::from_text(CONTEXT),
            Some(&catalog),
        )),
    ];
    let failed = Rc::new(Cell::new(false));
    let failure = failed.clone();
    gpui_platform::application().run(move |cx| {
        install_diagram_keymap(cx);
        if let Err(error) = install_text_input_keymap(cx) {
            eprintln!("specimen: {error}");
            failure.set(true);
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let opened = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1440.), px(900.)),
                    cx,
                ))),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title(TITLE);
                cx.new(|cx| Specimen::new(analyses, window, cx))
            },
        );
        if let Err(error) = opened {
            eprintln!("specimen: {error:#}");
            failure.set(true);
            cx.quit();
        }
    });
    if failed.get() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // Fixture failures must fail the headless test.
mod tests {
    use super::*;
    use gpui::TestAppContext;
    #[gpui::test]
    fn fake_title_and_both_document_examples_are_drawn(cx: &mut TestAppContext) {
        cx.update(|cx| {
            install_diagram_keymap(cx);
            install_text_input_keymap(cx).unwrap();
        });
        let catalog = fake_catalog().unwrap();
        let analyses = [
            Arc::new(calculate_analysis(
                &Document::from_text(PLAN),
                Some(&catalog),
            )),
            Arc::new(calculate_analysis(
                &Document::from_text(CONTEXT),
                Some(&catalog),
            )),
        ];
        let (view, cx) = cx.add_window_view(|window, cx| {
            window.set_window_title(TITLE);
            Specimen::new(analyses, window, cx)
        });
        cx.simulate_resize(size(px(1440.), px(900.)));
        cx.run_until_parked();
        assert_eq!(cx.window_title().as_deref(), Some(TITLE));
        view.read_with(cx, |view, cx| {
            assert!(
                view.panel
                    .read(cx)
                    .frame()
                    .status
                    .iter()
                    .any(|text| text.as_ref() == TITLE)
            );
        });
        // 문서 02 §3 L52–58: fixed source remains original and yields 5ms.
        assert!(CONTEXT.contains("1,1,SetContextValue,key=counter;value=3,0,저장"));
        assert!(
            hbs_view_diagram::prepare_analysis(&calculate_analysis(
                &Document::from_text(CONTEXT),
                Some(&catalog)
            ))
            .rows
            .iter()
            .any(|row| row.annotation.contains("계획 공유 관측 5 ms"))
        );
    }
}

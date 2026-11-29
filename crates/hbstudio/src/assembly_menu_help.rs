//! App-internal help. Shortcut rows come from the same fixed bindings as dispatch.
use super::{Assembly, menu};
use gpui::{AppContext, Context, Entity, Render, Window, div, prelude::*, px};
use hbs_shell::ShellAction as A;
use hbs_ui::{
    UiAppearance, UiPhrase,
    editor::{EDITOR_KEYMAP, EditorAction as E, LANGUAGE_KEYMAP},
    modal::{Modal, ModalSpec},
    theme::Token,
};

struct KeyList {
    rows: Vec<(UiPhrase, String)>,
    appearance: Entity<UiAppearance>,
}

fn shortcut_rows() -> Vec<(UiPhrase, String)> {
    let mut rows: Vec<_> = hbs_shell::KEYMAP
        .into_iter()
        .map(|(key, action)| {
            let (en, ko) = match action {
                A::NextRegion => ("Next area", "다음 영역"),
                A::PreviousRegion => ("Previous area", "이전 영역"),
                A::OpenMenu => ("Menu bar", "메뉴 막대"),
                A::TogglePalette => ("Command palette", "명령 팔레트"),
                A::SaveTab => ("Save", "저장"),
                A::CloseTab => ("Close tab", "탭 닫기"),
                A::NextTab => ("Next tab", "다음 탭"),
                A::PreviousTab => ("Previous tab", "이전 탭"),
                A::ToggleFileFinder => ("File finder", "파일 찾기"),
                A::OpenSettings => ("Settings", "설정"),
                A::RunStart => ("Start run", "실행 시작"),
                A::RunStop => ("Stop", "정지"),
                A::RunRerun => ("Rerun last", "마지막 실행 다시"),
                A::ShowProblems => ("Show problems", "문제 보이기"),
                A::OpenReview => ("Open review", "검토 열기"),
                A::MakeSafe => ("Make safe", "안전 상태로"),
            };
            (UiPhrase::new(en, ko), hbs_ui::key_label(key))
        })
        .collect();
    rows.extend(hbs_shell::DEBUG_COMMANDS.map(|(key, _, title)| (title, hbs_ui::key_label(key))));
    rows.extend(hbs_shell::ZOOM_KEYS.map(|(key, id)| {
        let label = match id {
            hbs_shell::ZOOM_IN => UiPhrase::new("Zoom In", "확대"),
            hbs_shell::ZOOM_OUT => UiPhrase::new("Zoom Out", "축소"),
            _ => UiPhrase::new("Reset Zoom", "원래 크기"),
        };
        (label, hbs_ui::key_label(key))
    }));
    rows.push((
        UiPhrase::new("Switch test format", "테스트 형식 전환"),
        hbs_ui::key_label(hbs_shell::TEST_FORMAT_KEY),
    ));
    for &(key, action) in EDITOR_KEYMAP.iter().chain(&LANGUAGE_KEYMAP) {
        let (en, ko) = match action {
            E::Undo => ("Undo", "실행 취소"),
            E::Redo => ("Redo", "다시 실행"),
            E::Cut => ("Cut", "잘라내기"),
            E::Copy => ("Copy", "복사"),
            E::Paste => ("Paste", "붙여넣기"),
            E::OpenFind => ("Find", "찾기"),
            E::OpenReplace => ("Replace", "바꾸기"),
            E::ShowCompletions => ("Show completions", "완성 보이기"),
            E::ShowQuickFixes => ("Quick fix", "빠른 수정"),
            E::NextDiagnostic => ("Next diagnostic", "다음 진단"),
            E::PreviousDiagnostic => ("Previous diagnostic", "이전 진단"),
            _ => continue,
        };
        rows.push((UiPhrase::new(en, ko), hbs_ui::key_label(key)));
    }
    rows
}

impl Render for KeyList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let height = (f32::from(window.viewport_size().height) * 0.52).max(1.);
        let row_height = px(style.metrics.tree_row_height());
        gpui::uniform_list(
            "shortcuts",
            self.rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, _| {
                range
                    .map(|i| {
                        let (name, key) = &this.rows[i];
                        div()
                            .h(row_height)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .border_b_1()
                            .border_color(style.theme.color(Token::BorderVariant))
                            .child(hbs_ui::painted_text(name.text(style.language)))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(style.theme.color(Token::TextMuted))
                                    .child(hbs_ui::painted_text(key.clone())),
                            )
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .w_full()
        .h(px(height))
    }
}
impl Assembly {
    pub(super) fn show_help(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(shell), Some(look)) = (self.shell.clone(), self.main_appearance.clone()) else {
            return;
        };
        let keys = id == menu::KEYS;
        let (title, message) = if keys {
            (
                UiPhrase::new("Keyboard shortcuts", "키 목록"),
                UiPhrase::new("Studio and editor commands", "스튜디오와 편집기 명령"),
            )
        } else {
            (
                UiPhrase::new("About hbstudio", "hbstudio 정보"),
                UiPhrase::new(
                    "Embedded board bench testing studio",
                    "임베디드 보드 벤치 테스트 스튜디오",
                ),
            )
        };
        let detail = (!keys).then(|| {
            let version = env!("CARGO_PKG_VERSION");
            [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                .map(|lang| hbs_ui::ui_format!(lang, "Version {version}", "버전 {version}").into())
        });
        let spec = ModalSpec::bilingual(
            [title.english.into(), title.korean.into()],
            [message.english.into(), message.korean.into()],
            detail,
            vec![["Close".into(), "닫기".into()]],
            0,
            0,
        );
        let spec = match spec {
            Ok(s) => s,
            Err(e) => {
                self.error_notice(crate::NoticeLevel::Error, &e, cx);
                return;
            }
        };
        let modal = cx.new(|cx| {
            let mut modal = Modal::new(spec, look.clone(), window, cx);
            if keys {
                let list = cx.new(|cx| {
                    cx.observe(&look, |_, _, cx| cx.notify()).detach();
                    KeyList {
                        rows: shortcut_rows(),
                        appearance: look,
                    }
                });
                modal = modal.with_content(list);
            }
            modal
        });
        let id = if keys { menu::KEYS } else { menu::ABOUT };
        if let Err(e) = shell.update(cx, |s, cx| s.open_prompt_modal(id, modal, window, cx)) {
            self.error_notice(crate::NoticeLevel::Warning, &e, cx);
        }
    }
}

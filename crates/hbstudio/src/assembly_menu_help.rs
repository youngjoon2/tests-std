//! App-internal help. The key list is the registered key table (contract change KEY-C,
//! `hbstudio.md` KEY-C 5): every binding that runs, with its action's title, its keys and its
//! source, made when the list opens; nothing of a table apart from the registered one.
use super::{Assembly, menu};
use crate::KeyListRow;
use gpui::{AppContext, Context, Entity, Render, Window, div, prelude::*, px};
use hbs_ui::{
    UiAppearance, UiPhrase,
    modal::{Modal, ModalSpec},
    theme::Token,
};

/// The answer of the key list that opens the key editor (its second button).
pub(super) const OPEN_KEY_EDITOR: usize = 1;

struct KeyList {
    rows: Vec<KeyListRow>,
    appearance: Entity<UiAppearance>,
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
                        let row = &this.rows[i];
                        let name = style.language.select(&row.title[0], &row.title[1]).clone();
                        let key = format!("{} · {}", row.keys, row.source.text(style.language));
                        div()
                            .h(row_height)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                            .border_b_1()
                            .border_color(style.theme.color(Token::BorderVariant))
                            .child(hbs_ui::painted_text(name))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(style.theme.color(Token::TextMuted))
                                    .child(hbs_ui::painted_text(key)),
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
            if keys {
                vec![
                    ["Close".into(), "닫기".into()],
                    ["Open key editor".into(), "키 편집기 열기".into()],
                ]
            } else {
                vec![["Close".into(), "닫기".into()]]
            },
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
                let rows = self.key_list_rows();
                let list = cx.new(|cx| {
                    cx.observe(&look, |_, _, cx| cx.notify()).detach();
                    KeyList {
                        rows,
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

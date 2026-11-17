use crate::{view::ExplorerView, *};
use gpui::{
    AnyElement, App, AppContext, Context, IntoElement, Render, SharedString, WeakEntity, Window,
    div, prelude::*, px,
};
use hbs_project::selection::Presence;
use hbs_ui::{Button, Tooltip, TruncatedLabel, UiStyle, icons::Icon, theme::Token};

impl ExplorerView {
    fn button(
        &self,
        index: usize,
        label: impl Into<SharedString>,
        icon: Icon,
        disabled: bool,
        cx: &Context<Self>,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let owner = cx.weak_entity();
        Button::new(
            ("explorer-button", index),
            label,
            &self.buttons[index],
            self.appearance.clone(),
        )
        .icon(icon)
        .disabled(disabled)
        .selected(index < 5 && self.page == index)
        .on_activate(move |window, cx| {
            let _ = owner.update(cx, |this, cx| action(this, window, cx));
        })
    }
}
impl Render for ExplorerView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let confirm = self.confirmation_label.is_some();
        let mut root =
            div()
                .id("explorer")
                .size_full()
                .flex()
                .flex_col()
                .min_h_0()
                .overflow_hidden()
                .key_context(if confirm {
                    "Explorer ExplorerConfirmation"
                } else {
                    "Explorer"
                })
                .bg(style.theme.color(Token::PanelBackground))
                .text_color(style.theme.color(Token::Text))
                .font_family(hbs_ui::metrics::FONT_FAMILY)
                .text_size(px(style.metrics.ui_font_size()))
                .on_action(cx.listener(|this, _: &OpenFolder, w, cx| {
                    prompt_open(this.workspace.clone(), w, cx)
                }))
                .on_action(cx.listener(|this, _: &Refresh, _, cx| this.refresh(cx)))
                .on_action(cx.listener(|this, _: &Cancel, w, cx| this.cancel_confirmation(w, cx)))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .flex_shrink_0()
                        .child(self.button(
                            5,
                            "폴더 열기",
                            Icon::FolderOpen,
                            false,
                            cx,
                            |t, w, cx| prompt_open(t.workspace.clone(), w, cx),
                        ))
                        .child(self.button(
                            6,
                            "다시 읽기",
                            Icon::Refresh,
                            false,
                            cx,
                            |t, _, cx| t.refresh(cx),
                        )),
                )
                .child(TruncatedLabel::new(
                    "folder-name",
                    self.folder_name.clone(),
                    self.appearance.clone(),
                ));
        if let Some(message) = &self.folder_notice {
            root = root.child(notice(Icon::Info, message.clone(), style));
        }
        if let Some(message) = &self.notice {
            root = root.child(notice(Icon::Warning, message.clone(), style));
        }
        if self.workspace.read(cx).is_opening() {
            root = root.child(notice(Icon::Info, "파일 여는 중", style));
        }
        if let Some(error) = self.workspace.read(cx).open_error() {
            root = root.child(notice(Icon::Error, error.to_string(), style));
        }
        if let Some(label) = &self.confirmation_label {
            root = root
                .child(notice(
                    Icon::Warning,
                    "미저장 문서 · 아래 모두의 편집을 잃습니다",
                    style,
                ))
                .child(
                    div()
                        .h(px(style.metrics.row_height() * 3.))
                        .flex_shrink_0()
                        .child(self.confirmation_list.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_shrink_0()
                        .child(self.button(
                            10,
                            label.clone(),
                            Icon::Warning,
                            false,
                            cx,
                            |t, w, cx| t.confirm(w, cx),
                        ))
                        .child(self.button(11, "취소", Icon::Close, false, cx, |t, w, cx| {
                            t.cancel_confirmation(w, cx)
                        })),
                );
        }
        let mut tabs = div().flex().flex_wrap().flex_shrink_0();
        for (index, (name, icon)) in [
            ("파일", Icon::Folder),
            ("열린 문서", Icon::File),
            ("TC", Icon::Down),
            ("검색", Icon::Search),
            ("위치", Icon::Next),
        ]
        .into_iter()
        .enumerate()
        {
            tabs = tabs.child(self.button(index, name, icon, false, cx, move |t, w, cx| {
                t.choose_page(index, w, cx)
            }));
        }
        root = root.child(tabs);
        let mut content = div().flex().flex_col().flex_1().min_h_0().overflow_hidden();
        match self.page {
            0 => {
                content = content.child(notice(
                    Icon::Info,
                    "읽은 때의 목록 · 변경은 다시 읽기로 확인",
                    style,
                ));
                if self.tree_pending {
                    content = content.child(notice(Icon::Info, "나무 준비 중", style));
                }
                content = content.child(self.button(
                    7,
                    "열기 / 펼침·접힘",
                    Icon::FolderOpen,
                    self.tree_pending,
                    cx,
                    |t, w, cx| t.activate(w, cx),
                ));
            }
            1 => {
                content = content.child(self.button(
                    8,
                    "선택한 문서 닫기",
                    Icon::Close,
                    false,
                    cx,
                    |t, w, cx| t.close_selected(w, cx),
                ));
            }
            2 => {
                content = content.child(notice(Icon::Info, self.tc_status.clone(), style));
                if self.presence == Some(Presence::Checking) {
                    content = content.child(notice(Icon::Info, "선택 확인 중", style));
                }
                if self.presence == Some(Presence::Missing) {
                    content = content.child(notice(Icon::Warning, "선택한 위치 없음", style));
                }
            }
            3 => {
                content = content
                    .child(notice(Icon::Search, "보이는 문서에서 찾기", style))
                    .child(self.inputs[0].clone())
                    .child(notice(Icon::Info, self.search_status.clone(), style));
            }
            4 => {
                for (index, name) in [(1, "TC"), (2, "Sequence"), (3, "Command (선택)")] {
                    content = content
                        .child(div().flex_shrink_0().child(name))
                        .child(self.inputs[index].clone());
                }
                content = content
                    .child(self.button(
                        9,
                        "위치로 이동",
                        Icon::Next,
                        self.snapshot.is_none(),
                        cx,
                        |t, _, cx| t.navigate(cx),
                    ))
                    .child(TruncatedLabel::new(
                        "navigation-request",
                        self.navigation.request.clone(),
                        self.appearance.clone(),
                    ))
                    .child(notice(Icon::Info, self.navigation_status.clone(), style));
            }
            _ => {}
        }
        let context = match self.page {
            0 => "ExplorerList ExplorerTree",
            1 => "ExplorerList ExplorerDocuments",
            _ => "ExplorerList",
        };
        // An unfinished calculation is not an empty result. Keep only its
        // progress label until the revision-bound list has been published.
        let ready = match self.page {
            0 => !self.tree_pending,
            2 => self.tc.is_some(),
            3 => !self.search_pending && self.search.is_some(),
            4 => self.navigation_task.is_none() && !self.navigation.pending,
            _ => true,
        };
        if !ready {
            return root.child(content);
        }
        content = content.child(
            div()
                .flex_1()
                .min_h_0()
                .key_context(context)
                .on_action(cx.listener(|t, _: &Activate, w, cx| t.activate(w, cx)))
                .on_action(cx.listener(|t, _: &Expand, _, cx| t.expand(true, cx)))
                .on_action(cx.listener(|t, _: &Collapse, _, cx| t.expand(false, cx)))
                .on_action(cx.listener(|t, _: &CloseDocument, w, cx| t.close_selected(w, cx)))
                .child(self.lists[self.page].clone()),
        );
        root.child(content)
    }
}

fn notice(icon: Icon, text: impl Into<SharedString>, style: UiStyle) -> impl IntoElement {
    div()
        .flex()
        .flex_shrink_0()
        .items_start()
        .gap(px(style.metrics.space()))
        .child(icon.draw(style.theme, Token::Icon, style.metrics))
        .child(text.into())
}

pub(crate) fn row(
    owner: &WeakEntity<ExplorerView>,
    page: usize,
    index: usize,
    style: UiStyle,
    cx: &mut App,
) -> AnyElement {
    let Some(owner) = owner.upgrade() else {
        return div().into_any_element();
    };
    let this = owner.read(cx);
    let mut element = div()
        .id(("explorer-row", index))
        .w_full()
        .h_full()
        .flex()
        .items_center()
        .min_w_0()
        .gap(px(style.metrics.space()));
    let label =
        match page {
            0 => {
                let Some(row) = this.tree_rows.get(index) else {
                    return element.into_any_element();
                };
                element = element
                    .pl(px(row.depth as f32 * style.metrics.padding()))
                    .child(row.icon.draw(style.theme, Token::Icon, style.metrics));
                let target = owner.downgrade();
                let path = row.path.clone();
                element = element.on_click(move |_, window, cx| {
                    let _ = target.update(cx, |this, cx| {
                        if this
                            .tree_rows
                            .get(index)
                            .is_some_and(|row| row.path == path)
                        {
                            let _ = this.lists[0].update(cx, |l, cx| l.select(index, cx));
                            this.activate(window, cx);
                            cx.stop_propagation();
                        }
                    });
                });
                row.label.clone()
            }
            1 => {
                let Some(row) = this.documents.get(index) else {
                    return element.into_any_element();
                };
                let appearance = this.appearance.clone();
                let path = row.path.clone();
                element = element.tooltip(move |_, cx| {
                    cx.new(|cx| Tooltip::new(path.clone(), appearance.clone(), cx))
                        .into()
                });
                element = element.child(if row.dirty { Icon::Warning } else { Icon::File }.draw(
                    style.theme,
                    Token::Icon,
                    style.metrics,
                ));
                format!(
                    "{}{}{}{}",
                    row.name,
                    if row.visible {
                        " · 보이는 문서"
                    } else {
                        ""
                    },
                    if row.dirty { " · 미저장" } else { "" },
                    if row.saving { " · 저장 중" } else { "" }
                )
                .into()
            }
            2 => {
                let Some(tc) = this.tc.as_ref().filter(|tc| this.current(&tc.stamp)) else {
                    return element.into_any_element();
                };
                let Some(row) = tc.rows.get(index) else {
                    return element.into_any_element();
                };
                let highlighted = this.highlighted == Some(row.target);
                element = element
                    .pl(px(row.depth as f32 * style.metrics.padding()))
                    .child(Icon::Down.draw(style.theme, Token::Icon, style.metrics));
                if highlighted {
                    element = element
                        .bg(style.theme.color(Token::GhostSelected))
                        .child("선택 · ");
                }
                row.label.clone()
            }
            3 => {
                let Some(result) = this.search.as_ref().filter(|r| {
                    this.current(&r.stamp) && r.query == this.inputs[0].read(cx).value()
                }) else {
                    return element.into_any_element();
                };
                let Some(row) = result.rows.get(index) else {
                    return element.into_any_element();
                };
                // Scalar coordinates are presented in text; byte ranges only slice
                // the already bounded UTF-8 excerpt at verified character boundaries.
                let appearance = this.appearance.clone();
                let detail: SharedString = format!(
                    "{}줄 · {} · {}회 · {}자부터 · {}{}{}",
                    row.line,
                    row.kind,
                    row.matches,
                    row.first_scalar + 1,
                    if row.truncated_before {
                        "[앞 잘림] "
                    } else {
                        ""
                    },
                    row.excerpt,
                    if row.truncated_after {
                        " [뒤 잘림]"
                    } else {
                        ""
                    }
                )
                .into();
                element = element.tooltip(move |_, cx| {
                    cx.new(|cx| Tooltip::new(detail.clone(), appearance.clone(), cx))
                        .into()
                });
                element = element
                    .child(Icon::Search.draw(style.theme, Token::Icon, style.metrics))
                    .child(format!("{}줄 {} {}회 · ", row.line, row.kind, row.matches));
                if row.truncated_before {
                    element = element.child("…[앞 잘림]");
                }
                let mut offset = 0;
                for range in &row.highlights {
                    element = element
                        .child(row.excerpt[offset..range.start].to_owned())
                        .child(
                            div()
                                .bg(style.theme.color(Token::SearchMatchBackground))
                                .child(row.excerpt[range.clone()].to_owned()),
                        );
                    offset = range.end;
                }
                element = element.child(row.excerpt[offset..].to_owned());
                if row.truncated_after {
                    element = element.child("…[뒤 잘림]");
                }
                return element.into_any_element();
            }
            4 => {
                let Some(row) = this.navigation.rows.get(index) else {
                    return element.into_any_element();
                };
                element = element.child(Icon::Info.draw(style.theme, Token::Icon, style.metrics));
                row.label.clone()
            }
            _ => return element.into_any_element(),
        };
    // One bounded visible row. Tooltip text preserves the whole prepared label.
    if page == 1 {
        // The row's tooltip is the full path. A nested TruncatedLabel tooltip
        // would replace it with only the filename. File names are bounded by
        // the filesystem; VirtualList clips this ordinary row text to its width.
        return element.child(label).into_any_element();
    }
    element
        .child(TruncatedLabel::new(
            ("explorer-label", index),
            label,
            this.appearance.clone(),
        ))
        .into_any_element()
}

pub(crate) fn confirmation_row(
    owner: &WeakEntity<ExplorerView>,
    index: usize,
    style: UiStyle,
    cx: &mut App,
) -> AnyElement {
    let Some(owner) = owner.upgrade() else {
        return div().into_any_element();
    };
    let this = owner.read(cx);
    let Some(name) = this.confirmation_names.get(index) else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .flex()
        .child(Icon::Warning.draw(style.theme, Token::Icon, style.metrics))
        .child(TruncatedLabel::new(
            ("discard-name", index),
            name.clone(),
            this.appearance.clone(),
        ))
        .into_any_element()
}

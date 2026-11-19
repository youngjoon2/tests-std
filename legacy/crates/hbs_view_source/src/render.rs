use crate::{
    lines::Placement,
    view::{DraftKind, DrawnLine, Notice},
    *,
};
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Render, SharedString, WeakEntity, Window,
    canvas, div, prelude::*, px,
};
use hbs_doc::LineEnding;
use hbs_project::service::DocumentCommand;
use hbs_ui::{Button, TruncatedLabel, UiStyle, icons::Icon, theme::Token};

impl SourceView {
    fn button(
        &self,
        index: usize,
        label: &'static str,
        disabled: bool,
        cx: &Context<Self>,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let entity = cx.weak_entity();
        let button = Button::new(
            ("source-button", index),
            label,
            &self.buttons[index],
            self.appearance.clone(),
        )
        .disabled(disabled)
        .on_activate(move |window, cx| {
            let _ = entity.update(cx, |this, cx| action(this, window, cx));
        });
        div()
            .id(("source-control", index))
            .debug_selector(move || format!("source-button-{index}"))
            .flex()
            .flex_shrink_0()
            .child(button)
    }
}
impl Render for SourceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let no_document = self.snapshot.is_none();
        let editing = self.draft.is_some();
        let disabled = editing || no_document;
        let mut root = div()
            .id("source-panel")
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_hidden()
            .key_context(if editing {
                "SourceEditing"
            } else {
                "SourceCommands"
            })
            .bg(style.theme.color(Token::EditorBackground))
            .text_color(style.theme.color(Token::Text))
            .on_action(
                cx.listener(|this, _: &InsertAbove, w, cx| {
                    this.begin(Some(Placement::Above), w, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &InsertBelow, w, cx| {
                    this.begin(Some(Placement::Below), w, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &DeleteLine, w, cx| this.row_operation(None, w, cx)))
            .on_action(cx.listener(|this, _: &MoveUp, w, cx| this.row_operation(Some(true), w, cx)))
            .on_action(
                cx.listener(|this, _: &MoveDown, w, cx| this.row_operation(Some(false), w, cx)),
            )
            .on_action(cx.listener(|this, _: &Undo, w, cx| this.history(false, w, cx)))
            .on_action(cx.listener(|this, _: &Redo, w, cx| this.history(true, w, cx)))
            .on_action(
                cx.listener(|this, _: &Save, w, cx| this.submit(DocumentCommand::Save, w, cx)),
            )
            .on_action(cx.listener(|this, _: &Reload, w, cx| this.reload(false, w, cx)));
        let toolbar = div()
            .flex()
            .flex_wrap()
            .gap(px(style.metrics.space()))
            .flex_shrink_0()
            .bg(style.theme.color(Token::ToolbarBackground))
            .child(self.button(
                0,
                "저장",
                disabled || self.snapshot.as_ref().is_some_and(|s| s.saving),
                cx,
                |t, w, c| t.submit(DocumentCommand::Save, w, c),
            ))
            .child(self.button(
                1,
                "되돌리기",
                disabled || self.snapshot.as_ref().is_none_or(|s| !s.can_undo),
                cx,
                |t, w, c| t.history(false, w, c),
            ))
            .child(self.button(
                2,
                "되살리기",
                disabled || self.snapshot.as_ref().is_none_or(|s| !s.can_redo),
                cx,
                |t, w, c| t.history(true, w, c),
            ))
            .child(self.button(8, "줄 편집", disabled, cx, |t, w, c| t.begin(None, w, c)))
            .child(self.button(3, "위에 넣기", disabled, cx, |t, w, c| {
                t.begin(Some(Placement::Above), w, c)
            }))
            .child(self.button(4, "아래에 넣기", disabled, cx, |t, w, c| {
                t.begin(Some(Placement::Below), w, c)
            }))
            .child(self.button(5, "지우기", disabled, cx, |t, w, c| {
                t.row_operation(None, w, c)
            }))
            .child(self.button(6, "위로", disabled, cx, |t, w, c| {
                t.row_operation(Some(true), w, c)
            }))
            .child(self.button(7, "아래로", disabled, cx, |t, w, c| {
                t.row_operation(Some(false), w, c)
            }));
        root = root.child(toolbar);
        let file_status = match &self.snapshot {
            Some(s) => format!(
                "{} · {}{}",
                self.filename,
                if s.dirty {
                    "미저장"
                } else {
                    "미저장 편집 없음"
                },
                if s.saving { " · 저장 중" } else { "" }
            ),
            None => "열린 문서 없음".into(),
        };
        root = root.child(notice_row(
            "file-status",
            &Notice::new(
                if self.snapshot.as_ref().is_some_and(|s| s.dirty) {
                    Icon::Warning
                } else {
                    Icon::Info
                },
                file_status,
            ),
            self.appearance.clone(),
            style,
        ));
        if let Some(document) = &self.document
            && let Some(notice) = self.last_saves.get(&document.entity_id())
        {
            root = root.child(notice_row(
                "save-result",
                notice,
                self.appearance.clone(),
                style,
            ));
        }
        if let Some(notice) = &self.disk_notice {
            root = root.child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .child(notice_row(
                        "disk-status",
                        notice,
                        self.appearance.clone(),
                        style,
                    ))
                    .when(self.disk_changed, |row| {
                        row.child(self.button(
                            9,
                            "다시 읽기 Ctrl+Shift+R",
                            disabled,
                            cx,
                            |t, w, c| t.reload(false, w, c),
                        ))
                    }),
            );
        }
        if self.workspace.read(cx).is_opening() {
            root = root.child(notice_row(
                "opening",
                &Notice::new(Icon::Info, "파일 여는 중"),
                self.appearance.clone(),
                style,
            ));
        }
        if let Some(error) = self.workspace.read(cx).open_error() {
            root = root.child(notice_row(
                "open-error",
                &Notice::new(Icon::Error, error.to_string()),
                self.appearance.clone(),
                style,
            ));
        }
        if let Some(notice) = &self.notice {
            root = root.child(notice_row(
                "operation-notice",
                notice,
                self.appearance.clone(),
                style,
            ));
        }
        if self.reload_confirmation {
            root = root
                .child(notice_row(
                    "reload-warning",
                    &Notice::new(
                        Icon::Warning,
                        "미저장 편집과 되돌리기 이력을 버리고 다시 읽을까요?",
                    ),
                    self.appearance.clone(),
                    style,
                ))
                .child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .child(self.button(
                            10,
                            "편집 버리고 다시 읽기",
                            false,
                            cx,
                            |t, w, c| t.reload(true, w, c),
                        ))
                        .child(self.button(11, "계속 편집", false, cx, |t, w, c| {
                            t.dismiss_reload(w, c)
                        })),
                );
        }
        if !no_document && self.current_index().is_none() {
            root = root.child(notice_row(
                "preparing",
                &Notice::new(Icon::Info, "줄 정보 준비 중 · 원문과 줄 번호만 표시"),
                self.appearance.clone(),
                style,
            ));
        }
        let reset = self.painted.clone();
        let owner = cx.weak_entity();
        // Paint observations, not OS window/screen reads. Both canvases are layout
        // neutral. The final canvas defers only an actual hidden-input transition.
        root = root.child(div().relative().flex_1().min_h_0().w_full()
            .key_context(if editing { "SourceEditingList" } else { "SourceList" })
            .on_action(cx.listener(|this, _: &EditLine, w, cx| this.begin(None,w,cx)))
            .child(canvas(|_,_,_|{}, move |_,_,_,_| reset.borrow_mut().clear()).absolute().size_full())
            .when(!no_document, |area| area.child(self.list.clone()))
            .when(no_document, |area| area.child(div().size_full().flex().items_center().justify_center().child("열린 문서 없음")))
            .child(canvas(|_,_,_|{}, move |_,_,window,cx| {
                let Some(entity) = owner.upgrade() else { return; };
                let view = entity.read(cx);
                let hidden = view.draft.as_ref().is_some_and(|draft| !draft.hidden && !draft.pending
                    && !draft.snapshot.document.lines().is_empty()
                    && view.snapshot.as_ref().is_some_and(|s| s.stamp == draft.snapshot.stamp)
                    && { let frame = view.list.read(cx).frame(); !frame.painted.iter().any(|(index, bounds)| *index == draft.index
                        && frame.viewport.is_some_and(|viewport| bounds.bottom() > viewport.top() && bounds.top() < viewport.bottom())) });
                if hidden {
                    let owner = owner.clone();
                    window.defer(cx, move |w,cx| { let _ = owner.update(cx, |t,cx| t.hide_draft("편집하던 줄이 화면 밖으로 나갔습니다. 입력을 보관했습니다",w,cx)); });
                }
            }).absolute().size_full()));
        if let Some(draft) = &self.draft {
            if draft.hidden {
                root = root.child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .child(self.button(12, "보관한 입력 열기", false, cx, |t, w, c| {
                            t.resume(w, c)
                        }))
                        .child(self.button(
                            11,
                            "입력 버리기",
                            draft.pending,
                            cx,
                            |t, w, c| t.cancel(w, c),
                        )),
                );
            } else {
                let detail = match &draft.kind {
                    DraftKind::Replace { .. } => {
                        format!("{}줄 편집 · Enter 확정 / Esc 취소", draft.index + 1)
                    }
                    DraftKind::Insert { ending, .. } => format!(
                        "새 줄 · Enter 확정 / Esc 취소 · 줄바꿈: {}",
                        match ending {
                            Some(LineEnding::Lf) => "LF",
                            Some(LineEnding::CrLf) => "CRLF",
                            Some(LineEnding::Cr) => "CR",
                            _ => "LF 또는 CRLF를 고르세요",
                        }
                    ),
                };
                root = root.child(notice_row(
                    "draft-label",
                    &Notice::new(Icon::Info, detail),
                    self.appearance.clone(),
                    style,
                ));
                if matches!(draft.kind, DraftKind::Insert { ending: None, .. }) {
                    root = root.child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            .child(self.button(12, "LF", false, cx, |t, w, c| {
                                t.choose_ending(LineEnding::Lf, w, c)
                            }))
                            .child(self.button(13, "CRLF", false, cx, |t, w, c| {
                                t.choose_ending(LineEnding::CrLf, w, c)
                            })),
                    );
                }
                root = root
                    .child(
                        div()
                            .id("source-input")
                            .debug_selector(|| "source-input".into())
                            .flex_shrink_0()
                            .w_full()
                            .child(self.input.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            .child(self.button(10, "확정", draft.pending, cx, |t, w, c| {
                                if t.input.read(c).composition().is_some() {
                                    t.set_error("조합을 마친 뒤 확정하세요", c);
                                    return;
                                }
                                let value = t.input.read(c).value().to_owned();
                                t.confirm(value, w, c);
                            }))
                            .child(
                                self.button(11, "취소", draft.pending, cx, |t, w, c| {
                                    t.cancel(w, c)
                                }),
                            ),
                    );
            }
        }
        if !editing && self.diagnostics.read(cx).count() > 0 {
            root = root
                .child(notice_row(
                    "diagnostics-label",
                    &Notice::new(Icon::Warning, "선택한 줄의 Studio 문서 진단 · 연동 미검증"),
                    self.appearance.clone(),
                    style,
                ))
                // ST-3: two fixed rows, with the kit's keyboard/scroll access to all diagnostics.
                .child(
                    div()
                        .h(px(style.metrics.row_height() * 2.))
                        .flex_shrink_0()
                        .child(self.diagnostics.clone()),
                );
        }
        root.child(notice_row("source-help", &Notice::new(Icon::Info, "…는 잘림 · Enter로 전체 보기 · 행 이동은 데이터 후보 행 사이 · 주석·빈 줄·헤더는 이웃 줄과 이동"), self.appearance.clone(), style))
    }
}

fn notice_row(
    id: &'static str,
    notice: &Notice,
    appearance: Entity<hbs_ui::UiAppearance>,
    style: UiStyle,
) -> AnyElement {
    div()
        .id(id)
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .flex_shrink_0()
        .h(px(style.metrics.row_height()))
        .max_h(px(style.metrics.row_height()))
        .gap(px(style.metrics.space()))
        .child(notice.icon.draw(style.theme, Token::Icon, style.metrics))
        .child(TruncatedLabel::new(
            (id, 0usize),
            notice.text.clone(),
            appearance,
        ))
        .into_any_element()
}

pub(crate) fn line_element(
    owner: &WeakEntity<SourceView>,
    index: usize,
    style: UiStyle,
    _: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Some(entity) = owner.upgrade() else {
        return div().into_any_element();
    };
    let view = entity.read(cx);
    let Some(line) = view
        .snapshot
        .as_ref()
        .and_then(|s| s.document.lines().get(index))
    else {
        return div().into_any_element();
    };
    let Some(source) = view
        .snapshot
        .as_ref()
        .and_then(|s| s.document.text(line.content))
    else {
        return div().child("줄 내용 범위 오류").into_any_element();
    };
    let (text, limited) = lines::preview(source);
    let info = view
        .current_index()
        .and_then(|prepared| prepared.lines.get(index));
    let record = DrawnLine {
        number: line.number,
        text: text.clone(),
        kind: info.map(|info| info.kind),
        diagnostics: info.map_or(0, |info| info.diagnostics.len()),
        limited,
        highlighted: info.is_some_and(|info| info.row.is_some() && info.row == view.highlighted),
    };
    let painted = view.painted.clone();
    let click_owner = owner.clone();
    let mut row = div()
        .id(("source-line", index))
        .relative()
        .flex()
        .items_center()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .when(record.highlighted, |row| {
            row.bg(style.theme.color(Token::EditorHighlightedLineBackground))
        })
        .child(
            div()
                .flex_shrink_0()
                .text_color(style.theme.color(Token::EditorLineNumber))
                .child(format!("{} ", line.number)),
        )
        .on_click(move |event, w, cx| {
            if event.click_count() == 2 {
                let _ = click_owner.update(cx, |view, cx| {
                    match view.list.update(cx, |list, cx| list.select(index, cx)) {
                        Ok(()) => view.begin(None, w, cx),
                        Err(error) => view.set_error(error.to_string(), cx),
                    }
                });
                cx.stop_propagation();
            }
        });
    if let Some(info) = info {
        row = row
            .child(Icon::Info.draw(style.theme, Token::IconMuted, style.metrics))
            .child(
                div()
                    .flex_shrink_0()
                    .text_color(style.theme.color(Token::TextMuted))
                    .child(info.kind),
            );
        if !info.diagnostics.is_empty() {
            row = row
                .child(Icon::Warning.draw(style.theme, Token::Warning, style.metrics))
                .child(format!("진단 {} ", info.diagnostics.len()));
            if let Some(text) = view
                .current_index()
                .and_then(|prepared| prepared.diagnostics.get(info.diagnostics[0]))
            {
                row = row.child(TruncatedLabel::new(
                    ("diagnostic-preview", index),
                    text.clone(),
                    view.appearance.clone(),
                ));
            }
        }
    }
    row = row.child(
        TruncatedLabel::new(
            ("source-text", index),
            SharedString::from(text),
            view.appearance.clone(),
        )
        .content_style(true),
    );
    if limited {
        row = row.child(div().flex_shrink_0().child("… 잘림"));
    }
    row.child(
        canvas(
            |_, _, _| {},
            move |_, _, _, _| painted.borrow_mut().push(record.clone()),
        )
        .absolute()
        .size_full(),
    )
    .into_any_element()
}

pub(crate) fn diagnostic_element(
    owner: &WeakEntity<SourceView>,
    index: usize,
    style: UiStyle,
    cx: &mut App,
) -> AnyElement {
    let Some(entity) = owner.upgrade() else {
        return div().into_any_element();
    };
    let view = entity.read(cx);
    let text = view.list.read(cx).selected().and_then(|line| {
        let prepared = view.current_index()?;
        let id = *prepared.lines.get(line)?.diagnostics.get(index)?;
        prepared.diagnostics.get(id).cloned()
    });
    match text {
        Some(text) => notice_row(
            "line-diagnostic",
            &Notice::new(Icon::Warning, text),
            view.appearance.clone(),
            style,
        ),
        None => div().into_any_element(),
    }
}

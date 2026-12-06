use crate::{CommandError, CommandView, FieldState};
use gpui::{
    AnyElement, AppContext, Context, Entity, FocusHandle, SharedString, Subscription, Window, div,
    prelude::*,
};
use hbs_schema::language::LocalizedText;
use hbs_text::Patch;
use hbs_ui::{Button, InputTextStyle, TextInput, TextInputEvent, UiStyle, focus_handle};
use hbs_workspace::{EditMerge, Freshness, freshness};
use std::sync::Arc;

pub(crate) enum Change {
    Field(usize, Arc<str>),
    Findings,
}
type PreviewResult = Option<(usize, Result<Arc<[Patch]>, String>)>;
pub(crate) struct Mounted {
    pub(crate) input: Entity<TextInput>,
    apply: FocusHandle,
    /// The field text the input was last given; a value other than it is the user's draft.
    shown: Arc<str>,
    _subscription: Subscription,
}
impl CommandView {
    pub fn set_field(
        &mut self,
        index: usize,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        let Some(field) = self.frame.fields.get(index) else {
            return self.refuse("argument field missing", "인자 칸이 없음", cx);
        };
        if field.text.as_ref() == text
            && field.preview.is_some()
            && !self.busy
            && self.pending.is_empty()
        {
            return Ok(());
        }
        if let Some(input) = self.input(index) {
            if input.read(cx).composition().is_some() {
                return self.refuse("composing input", "입력 조합 중", cx);
            }
            if input.read(cx).value() != text
                && let Err(error) = input.update(cx, |input, cx| input.set_value(text, window, cx))
            {
                // The kit emits Rejected; its subscription supplies the single notice.
                return Err(CommandError::Unavailable(crate::said(|lang| {
                    error.message_in(lang)
                })));
            }
        }
        self.patches.remove(&index);
        if !self.pending.iter().any(|change| matches!(change, Change::Field(found, value) if *found == index && value.as_ref() == text)) {
            self.pending.push_back(Change::Field(index, Arc::from(text)));
        }
        self.start_change(cx);
        Ok(())
    }
    pub(crate) fn start_change(&mut self, cx: &mut Context<Self>) {
        let lang = self.language;
        if self.busy {
            return;
        }
        let Some(change) = self.pending.pop_front() else {
            return;
        };
        let Some(answer) = self.answer.clone() else {
            return;
        };
        let Some(snapshot) = self
            .services
            .documents()
            .read(cx)
            .snapshot(answer.key.document)
        else {
            return;
        };
        let mut fields = self.frame.fields.clone();
        let analysis = self
            .analysis
            .clone()
            .filter(|analysis| analysis.key == answer.key);
        let generation = self.generation;
        self.busy = true;
        let task = cx.background_spawn(async move {
            let result: PreviewResult = match change {
                Change::Field(index, text) => (index < fields.len()).then(|| {
                    let field = &mut Arc::make_mut(&mut fields)[index];
                    (
                        index,
                        crate::editing::preview(
                            lang,
                            field,
                            &text,
                            &snapshot.text,
                            answer.line,
                            &answer.units,
                        ),
                    )
                }),
                Change::Findings => {
                    crate::rows::diagnose(Arc::make_mut(&mut fields), analysis.as_deref());
                    None
                }
            };
            let rows =
                crate::rows::build(lang, &answer, &fields, analysis.as_deref(), Some(&snapshot));
            (fields, rows, result)
        });
        cx.spawn(async move |view, cx| {
            let (fields, rows, result) = task.await;
            view.update(cx, |view, cx| {
                if generation != view.generation {
                    cx.background_spawn(async move {
                        drop((fields, rows, result));
                    })
                    .detach();
                    return;
                }
                view.replace_fields(fields, rows, cx);
                if let Some((index, result)) = result {
                    match result {
                        Ok(patches) => {
                            view.patches.insert(index, patches);
                        }
                        Err(_) => {
                            view.patches.remove(&index);
                        }
                    }
                }
                view.busy = false;
                view.start_change(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
    pub fn apply_field(
        &mut self,
        index: usize,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), CommandError> {
        let lang = self.language;
        if self
            .input(index)
            .is_some_and(|input| input.read(cx).composition().is_some())
        {
            return self.refuse("composing input", "입력 조합 중", cx);
        }
        let Some(answer) = self.answer.clone() else {
            return self.refuse(
                "current text analysis required",
                "현재 텍스트 분석이 필요함",
                cx,
            );
        };
        let current =
            self.analysis
                .as_ref()
                .zip(self.now.as_ref())
                .is_some_and(|(analysis, now)| {
                    analysis.key == answer.key
                        && !freshness(&answer.key, now).contains(&Freshness::Stale)
                })
                && self
                    .services
                    .documents()
                    .read(cx)
                    .snapshot(answer.key.document)
                    .is_some_and(|snapshot| snapshot.revision == answer.key.revision)
                && self.expected == Some((answer.request, answer.key, answer.line));
        if !current {
            return self.refuse(
                "current text analysis required",
                "현재 텍스트 분석이 필요함",
                cx,
            );
        }
        if self.busy || !self.pending.is_empty() {
            return self.refuse("preparing preview", "미리보기 준비 중", cx);
        }
        let Some(field) = self.frame.fields.get(index) else {
            return self.refuse("argument field missing", "인자 칸이 없음", cx);
        };
        if let FieldState::Refused(_) = &field.state
            && let Some(snapshot) = self
                .services
                .documents()
                .read(cx)
                .snapshot(answer.key.document)
        {
            // The field's reason in both languages, as its row says it in each (review I9).
            let [english, korean] =
                [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
                    let mut probe = field.clone();
                    let text = probe.text.clone();
                    crate::editing::preview(
                        lang,
                        &mut probe,
                        &text,
                        &snapshot.text,
                        answer.line,
                        &answer.units,
                    )
                    .err()
                });
            if let (Some(english), Some(korean)) = (english, korean) {
                return self.refuse_with(LocalizedText { english, korean }, cx);
            }
        }
        let Some(patches) = self.patches.get(&index).cloned() else {
            return self.refuse("no preview", "미리보기 없음", cx);
        };
        match self.services.documents().update(cx, |documents, cx| {
            documents.edit(
                answer.key.document,
                answer.key.revision,
                &patches,
                EditMerge::NewStep,
                cx,
            )
        }) {
            Ok(_) => {
                self.patches.clear();
                self.frame.state = hbs_workspace::DerivedState::Stale;
                self.say(
                    hbs_schema::language::StatusWord::Stale
                        .label_with(lang.labels())
                        .into(),
                );
                cx.notify();
                Ok(())
            }
            Err(error) => self.refuse_with(
                crate::said(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Document edit · {}",
                        "문서 편집 · {}",
                        hbs_workspace::edit_failure_text_in(&error, crate::model_language(lang))
                    )
                }),
                cx,
            ),
        }
    }
    /// An input kept from the form before (FR-UXA-9) follows the field text of the new one:
    /// an input that shows the text it was given takes the new text; one that holds a draft
    /// keeps it, and the draft is previewed against the new form (deferred: this runs while a
    /// row is built).
    fn follow_record(
        &mut self,
        field: usize,
        text: Arc<str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mounted) = self.mounted.get_mut(&field) else {
            return;
        };
        let input = mounted.input.read(cx);
        if input.composition().is_some() {
            return;
        }
        let value: Arc<str> = Arc::from(input.value());
        if value == text {
            mounted.shown = text;
        } else if value == mounted.shown {
            mounted.shown = text.clone();
            let input = mounted.input.clone();
            // Rejected is observed by the subscription.
            let _ = input.update(cx, |input, cx| input.set_value(&text, window, cx));
        } else if self
            .frame
            .fields
            .get(field)
            .is_some_and(|record| record.text != value)
        {
            cx.defer_in(window, move |view, window, cx| {
                let _ = view.set_field(field, &value, window, cx);
            });
        }
    }
    pub(crate) fn row(
        &mut self,
        index: usize,
        style: UiStyle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let lang = self.language;
        if !self.cleanup_scheduled {
            self.cleanup_scheduled = true;
            cx.defer_in(window, |view, _, cx| {
                let painted = view.list.read(cx).frame().painted;
                let offset = view.summary_prefix();
                view.painted.borrow_mut().retain(|i, _| {
                    *i < offset || painted.iter().any(|(position, _)| *i == position + offset)
                });
                let fields: std::collections::HashSet<_> = painted
                    .iter()
                    .filter_map(|(index, _)| match view.rows.get(index + offset) {
                        Some(crate::rows::Row::Input(field)) => Some(*field),
                        _ => None,
                    })
                    .collect();
                view.mounted.retain(|index, _| fields.contains(index));
                view.cleanup_scheduled = false;
            });
        }
        let item = self.rows.get(index).cloned();
        let frame = match &item {
            Some(
                crate::rows::Row::Text(text)
                | crate::rows::Row::Section(text)
                | crate::rows::Row::Source(text),
            ) => Some(crate::CommandRowFrame {
                label: text.clone(),
                icon: None,
            }),
            Some(crate::rows::Row::Status(text, icon, _)) => Some(crate::CommandRowFrame {
                label: text.clone(),
                icon: Some(*icon),
            }),
            Some(crate::rows::Row::Heading(title, kind, line)) => Some(crate::CommandRowFrame {
                label: match line {
                    Some(n) => hbs_ui::ui_format!(
                        lang,
                        "{title} · {kind} · line {n}",
                        "{title} · {kind} · {n}줄"
                    ),
                    None => format!("{title} · {kind}"),
                }
                .into(),
                icon: None,
            }),
            Some(crate::rows::Row::Pair(k, v)) => Some(crate::CommandRowFrame {
                label: format!("{k} · {v}").into(),
                icon: None,
            }),
            _ => None,
        };
        // A section's header, its key/value rows and its code rows are one closed group in the
        // list (review L5); the other rows stand on the panel's start line.
        let member = |row: Option<&crate::rows::Row>| {
            matches!(
                row,
                Some(crate::rows::Row::Pair(..) | crate::rows::Row::Source(_))
            )
        };
        let first = matches!(item, Some(crate::rows::Row::Section(_)));
        let grouped = first || member(item.as_ref());
        let element = match item {
            Some(crate::rows::Row::Heading(title, kind, line)) => div()
                .border_b_1()
                .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
                .flex()
                .size_full()
                .items_center()
                .gap(gpui::px(style.metrics.space()))
                .child(
                    div()
                        .font_family(hbs_ui::metrics::CODE_FONT_FAMILY)
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_size(gpui::px(style.metrics.title_size()))
                        .text_color(style.theme.color(hbs_ui::theme::Token::SyntaxKeyword))
                        .child(title),
                )
                .child(
                    div()
                        .border_1()
                        .px(gpui::px(style.metrics.space()))
                        .border_color(style.theme.color(hbs_ui::theme::Token::Border))
                        .text_size(gpui::px(style.metrics.secondary_size()))
                        .child(kind),
                )
                .children(line.map(|n| {
                    div()
                        .flex_1()
                        .text_right()
                        .text_size(gpui::px(style.metrics.secondary_size()))
                        .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                        .child(hbs_ui::ui_format!(lang, "line {n}", "{n}줄"))
                }))
                .into_any_element(),
            Some(crate::rows::Row::Pair(k, v)) => style
                .section_row_with_label_width(
                    k,
                    hbs_ui::TruncatedLabel::new(
                        ("command-value", index),
                        v,
                        self.appearance.clone(),
                    )
                    .code(),
                    hbs_ui::metrics::KeyWidth::Narrow,
                )
                .h_full()
                .min_h_0()
                .py(gpui::px(0.))
                .into_any_element(),
            Some(crate::rows::Row::Source(text)) => div()
                .size_full()
                .min_w_0()
                .flex()
                .items_center()
                .px(style.section_text_inset())
                .bg(style.theme.color(hbs_ui::theme::Token::EditorBackground))
                .child(
                    hbs_ui::TruncatedLabel::new(
                        ("command-source", index),
                        text,
                        self.appearance.clone(),
                    )
                    .content_style(true),
                )
                .into_any_element(),
            Some(crate::rows::Row::Section(text)) => {
                let args = !self.editing && text == lang.label("Arguments", "인자");
                style
                    .section_header(text, None)
                    .size_full()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .when(args, |d| {
                        d.child(
                            div()
                                .text_size(gpui::px(style.metrics.secondary_size()))
                                .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                                .child(lang.label("on this line", "이 줄의 인자")),
                        )
                    })
                    .into_any_element()
            }
            Some(crate::rows::Row::Text(text)) => div()
                .size_full()
                .overflow_hidden()
                .child(hbs_ui::TruncatedLabel::new(
                    ("command-text", index),
                    text,
                    self.appearance.clone(),
                ))
                .into_any_element(),
            Some(crate::rows::Row::Status(text, icon, tone)) => div()
                .size_full()
                .overflow_hidden()
                .children(hbs_ui::StatusLabel::new(text, icon, tone, self.appearance.clone()).ok())
                .into_any_element(),
            Some(crate::rows::Row::Input(field)) => {
                if !self.mounted.contains_key(&field) {
                    let Some(record) = self.frame.fields.get(field) else {
                        return div().into_any_element();
                    };
                    let text = record.text.clone();
                    let appearance = self.appearance.clone();
                    let tab_index = self.tab_index + 2 + field as isize * 2;
                    let input = cx.new(|cx| {
                        TextInput::new(appearance, InputTextStyle::Ui, tab_index, window, cx)
                    });
                    let subscription =
                        cx.subscribe_in(&input, window, move |view, input, event, window, cx| {
                            match event {
                                TextInputEvent::Changed(text) => {
                                    if input.read(cx).composition().is_none()
                                        && view.frame.fields.get(field).is_some_and(|record| {
                                            record.text.as_ref() != text.as_ref()
                                        })
                                    {
                                        let _ = view.set_field(field, text, window, cx);
                                    }
                                }
                                TextInputEvent::Confirmed(_) => {
                                    let _ = view.apply_field(field, window, cx);
                                }
                                TextInputEvent::Rejected(error) => {
                                    let reason = crate::said(|lang| error.message_in(lang));
                                    view.notice(CommandError::Unavailable(reason), cx)
                                }
                                // The kit gives these words in one language, the window's
                                // of the moment, and again after a change of it (review I9:
                                // left one-language, the kit's `TextInputEvent` is outside
                                // this package).
                                TextInputEvent::RenderFailed(error) => {
                                    let words = error.to_string();
                                    let reason = LocalizedText::render(|_| words.clone());
                                    view.notice(CommandError::Unavailable(reason), cx)
                                }
                                TextInputEvent::Cancelled => {}
                            }
                        });
                    // Rejected is observed by the subscription, including initial values.
                    let _ = input.update(cx, |input, cx| input.set_value(&text, window, cx));
                    self.mounted.insert(
                        field,
                        Mounted {
                            input,
                            apply: focus_handle(tab_index + 1, cx),
                            shown: text,
                            _subscription: subscription,
                        },
                    );
                } else if let Some(record) = self.frame.fields.get(field) {
                    self.follow_record(field, record.text.clone(), window, cx);
                }
                let Some(mounted) = self.mounted.get(&field) else {
                    return div().into_any_element();
                };
                let input = mounted.input.clone();
                let weak = cx.entity().downgrade();
                let button = Button::new(
                    SharedString::from(format!("apply-{field}")),
                    lang.label("Apply", "적용"),
                    &mounted.apply,
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    let _ = weak.update(cx, |view, cx| view.apply_field(field, window, cx));
                });
                div()
                    .size_full()
                    .flex()
                    .gap(gpui::px(style.metrics.space()))
                    .child(div().flex_1().min_w_0().child(input))
                    .child(button)
                    .into_any_element()
            }
            None => div().into_any_element(),
        };
        let element = if grouped {
            let last = !member(self.rows.get(index + 1));
            style
                .section_list_row(element, first, last)
                .into_any_element()
        } else {
            div()
                .size_full()
                .px(style.metrics.start_line())
                .child(element)
                .into_any_element()
        };
        let painted = self.painted.clone();
        div()
            .relative()
            .size_full()
            .child(element)
            .child(
                gpui::canvas(
                    |_, _, _| {},
                    move |_, _, _, _| {
                        if let Some(frame) = frame {
                            painted.borrow_mut().insert(index, frame);
                        } else {
                            painted.borrow_mut().remove(&index);
                        }
                    },
                )
                .absolute()
                .size_full()
                .top_0()
                .left_0(),
            )
            .into_any_element()
    }
}

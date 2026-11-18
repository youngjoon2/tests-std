//! Settings panel and status item, assembled from the shared UI kit.
//! No filesystem work, JSON parsing, or binding registration occurs in render.
mod presentation;
use gpui::{
    App, Context, Div, ElementId, Entity, FocusHandle, Focusable, IntoElement, Render, RenderOnce,
    ScrollHandle, SharedString, Window, div, prelude::*, px,
};
use hbs_project::settings::*;
use hbs_ui::{
    Button, FocusRegion, InputTextStyle, TextInput, TextInputEvent, TruncatedLabel, UiAppearance,
    focus_handle,
    icons::Icon,
    list::VirtualList,
    metrics::{FONT_FAMILY, FontSize},
    theme::{ThemeMode, Token},
};
use presentation::{Notice, Presentation};

/// Retain this connection even when the panel is hidden. The integration task
/// can create it before the panel. Model defaults are the explicit M4 exception.
pub struct SettingsAppearance {
    service: Entity<SettingsService>,
    appearance: Entity<UiAppearance>,
}
impl SettingsAppearance {
    pub fn new(
        service: Entity<SettingsService>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&service, |this, _, cx| this.apply(cx)).detach();
        let this = Self {
            service,
            appearance,
        };
        this.apply(cx);
        this
    }
    fn apply(&self, cx: &mut Context<Self>) {
        let snapshot = self.service.read(cx).snapshot();
        let mode = match snapshot.theme() {
            SettingsTheme::System => ThemeMode::System,
            SettingsTheme::Light => ThemeMode::Light,
            SettingsTheme::Dark => ThemeMode::Dark,
        };
        let ui = FontSize::new(snapshot.font(SettingKey::UiFont));
        let content = FontSize::new(snapshot.font(SettingKey::ContentFont));
        // Only validated model values reach here; a broken cross-package range
        // contract is a programming error, covered by the boundary test.
        let (Ok(ui), Ok(content)) = (ui, content) else {
            panic!("settings/font kit contract mismatch")
        };
        self.appearance.update(cx, |appearance, cx| {
            let current = appearance.snapshot();
            if appearance.mode() != mode {
                appearance.set_mode(mode, cx);
            }
            if current.metrics.ui_font() != ui || current.metrics.content_font() != content {
                appearance.set_fonts(ui, content, cx);
            }
        });
    }
}

pub struct SettingsPanel {
    service: Entity<SettingsService>,
    appearance: Entity<UiAppearance>,
    _appearance_link: Entity<SettingsAppearance>,
    inputs: [Entity<TextInput>; SettingKey::PATHS.len()],
    dirty: [bool; SettingKey::PATHS.len()],
    input_base: [SharedString; SettingKey::PATHS.len()],
    focus: Vec<FocusHandle>,
    region: FocusRegion,
    scroll: ScrollHandle,
    unknown: Entity<VirtualList>,
    presentation: Presentation,
    banner: SharedString,
    input_error: Option<Notice>,
}

impl Focusable for SettingsPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.region.focus_handle()
    }
}

impl SettingsPanel {
    /// Caller owns startup/open-time Reload. Construction never writes or reads
    /// settings. Banner is for the example's permanent isolation disclosure.
    pub fn new(
        service: Entity<SettingsService>,
        appearance: Entity<UiAppearance>,
        banner: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let appearance_link =
            cx.new(|cx| SettingsAppearance::new(service.clone(), appearance.clone(), cx));
        let inputs = std::array::from_fn(|i| {
            cx.new(|cx| {
                TextInput::new(
                    appearance.clone(),
                    InputTextStyle::Ui,
                    30 + i as isize * 2,
                    window,
                    cx,
                )
            })
        });
        let focus: Vec<_> = (0..11 + SettingKey::PATHS.len() as isize)
            .map(|i| focus_handle(if i < 11 { i } else { 31 + (i - 11) * 2 }, cx))
            .collect();
        let list_service = service.clone();
        let list_appearance = appearance.clone();
        let unknown = cx.new(|cx| {
            VirtualList::new(
                0,
                "모르는 설정 없음",
                appearance.clone(),
                50,
                move |index, style, _, cx| {
                    let snapshot = list_service.read(cx).snapshot();
                    let mut row = div()
                        .flex()
                        .items_center()
                        .w_full()
                        .gap(px(style.metrics.space()));
                    if let Some(item) = snapshot.unknown.get(index) {
                        row = row
                            .child(Icon::Warning.draw(style.theme, Token::Warning, style.metrics))
                            .child(TruncatedLabel::new(
                                ("unknown-key", index),
                                SharedString::from(item.key.clone()),
                                list_appearance.clone(),
                            ))
                            .child(TruncatedLabel::new(
                                ("unknown-value", index),
                                SharedString::from(item.raw.clone()),
                                list_appearance.clone(),
                            ));
                    }
                    row.into_any_element()
                },
                cx,
            )
        });
        let presentation = Presentation::new(service.read(cx).snapshot());
        let mut this = Self {
            service,
            appearance,
            _appearance_link: appearance_link,
            inputs,
            dirty: [false; SettingKey::PATHS.len()],
            input_base: std::array::from_fn(|_| "".into()),
            focus,
            region: FocusRegion::new(0, cx),
            scroll: ScrollHandle::new(),
            unknown,
            presentation,
            banner: banner.into(),
            input_error: None,
        };
        for i in 0..SettingKey::PATHS.len() {
            cx.subscribe_in(
                &this.inputs[i],
                window,
                move |this, _, event: &TextInputEvent, window, cx| {
                    match event {
                        TextInputEvent::Changed(value) => {
                            this.dirty[i] = value != &this.input_base[i]
                        }
                        TextInputEvent::Confirmed(_) => this.commit_input(i, cx),
                        TextInputEvent::Cancelled => {
                            this.dirty[i] = false;
                            this.reset_input(i, window, cx);
                        }
                        TextInputEvent::Rejected(error) => {
                            this.input_error = Some(Notice::error(error.to_string()))
                        }
                        TextInputEvent::RenderFailed(error) => {
                            this.input_error = Some(Notice::error(error.clone()))
                        }
                    }
                    cx.notify();
                },
            )
            .detach();
            let handle = this.inputs[i].read(cx).focus_handle(cx);
            cx.on_blur(&handle, window, move |_, _, cx| {
                // The kit commits composition on blur first. Defer our read
                // until all blur callbacks and Changed events have completed.
                let entity = cx.weak_entity();
                cx.defer(move |cx| {
                    let _ = entity.update(cx, |this, cx| this.commit_input(i, cx));
                });
            })
            .detach();
            cx.on_focus(&handle, window, move |this, _, cx| {
                this.scroll.scroll_to_item(i + 4);
                cx.notify();
            })
            .detach();
        }
        for (i, handle) in this.focus.iter().enumerate() {
            cx.on_focus(handle, window, move |this, _, cx| {
                let row = match i {
                    0 => return,
                    1..=4 => 1,
                    5..=7 => 2,
                    8..=10 => 3,
                    _ => i - 7,
                };
                this.scroll.scroll_to_item(row);
                cx.notify();
            })
            .detach();
        }
        cx.observe_in(&this.service, window, |this, _, window, cx| {
            this.refresh(window, cx)
        })
        .detach();
        cx.observe(&this.appearance, |_, _, cx| cx.notify())
            .detach();
        this.refresh(window, cx);
        this
    }
    fn request(&mut self, command: SettingsCommand, cx: &mut Context<Self>) {
        self.input_error = None;
        let result = self.service.read(cx).submit(command);
        cx.spawn(async move |entity, cx| {
            if let Err(problem) = result.await {
                let _ = entity.update(cx, |this, cx| {
                    this.input_error = Some(Notice::error(problem.description()));
                    cx.notify();
                });
            }
        })
        .detach();
    }
    fn commit_input(&mut self, i: usize, cx: &mut Context<Self>) {
        if !self.dirty[i] || !self.service.read(cx).snapshot().editable() {
            return;
        }
        let input = self.inputs[i].read(cx);
        if input.composition().is_some() {
            return;
        }
        let value: SharedString = input.value().to_owned().into();
        self.dirty[i] = false;
        let value = if value.is_empty() {
            None
        } else {
            Some(SettingValue::Path(value.to_string()))
        };
        self.request(SettingsCommand::Set(SettingKey::PATHS[i], value), cx);
    }
    fn reset_input(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let snapshot = self.service.read(cx).snapshot();
        let text = match snapshot.item(SettingKey::PATHS[i]) {
            ItemState::Value(SettingValue::Path(value)) => value.clone(),
            _ => String::new(),
        };
        if self.inputs[i].read(cx).composition().is_none() {
            self.input_base[i] = text.clone().into();
            let result = self.inputs[i].update(cx, |input, cx| input.set_value(&text, window, cx));
            if let Err(error) = result {
                self.input_error = Some(Notice::error(error.to_string()));
            }
            self.dirty[i] = false;
        }
    }
    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let snapshot = self.service.read(cx).snapshot().clone();
        self.presentation = Presentation::new(&snapshot);
        self.unknown
            .update(cx, |list, cx| list.set_count(snapshot.unknown.len(), cx));
        for i in 0..SettingKey::PATHS.len() {
            self.inputs[i].update(cx, |input, cx| {
                input.set_disabled(!snapshot.editable(), window, cx)
            });
            let invalid_submission = matches!(&snapshot.item_save[SettingKey::PATHS[i].index()], SaveState::NotSaved(problem) if matches!(problem.kind, ProblemKind::InvalidPath | ProblemKind::InvalidValue));
            if !self.dirty[i] && !invalid_submission {
                self.reset_input(i, window, cx);
            }
        }
        cx.notify();
    }
    fn button(
        &self,
        id: usize,
        label: impl Into<SharedString>,
        disabled: bool,
        command: SettingsCommand,
        cx: &Context<Self>,
    ) -> Button {
        let entity = cx.weak_entity();
        Button::new(
            ("settings-action", id),
            label,
            &self.focus[id],
            self.appearance.clone(),
        )
        .disabled(disabled)
        .on_activate(move |_, cx| {
            let _ = entity.update(cx, |this, cx| this.request(command.clone(), cx));
        })
    }
    fn default_button(&self, key: SettingKey, id: usize, cx: &Context<Self>) -> Button {
        self.button(
            id,
            if self.presentation.editable {
                "기본값으로"
            } else {
                "기본값으로 · 파일 오류/읽는 중"
            },
            !self.presentation.editable,
            SettingsCommand::Set(key, None),
            cx,
        )
    }
    fn row(&self, key: SettingKey) -> Div {
        div()
            .debug_selector(move || format!("settings-row-{}", key.name()))
            .flex()
            .flex_col()
            .min_w_0()
            .gap_1()
            .child(key.label())
            .child(
                self.presentation.items[key.index()]
                    .render(("item-status", key.index()), self.appearance.clone()),
            )
            .child(
                TruncatedLabel::new(
                    ("item-value", key.index()),
                    self.presentation.values[key.index()].clone(),
                    self.appearance.clone(),
                )
                .content_style(true),
            )
    }
}
impl Render for SettingsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let mut header = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(TruncatedLabel::new(
                "settings-banner",
                self.banner.clone(),
                self.appearance.clone(),
            ))
            .child(TruncatedLabel::new(
                "settings-file-path",
                self.presentation.path.clone(),
                self.appearance.clone(),
            ))
            .child(
                self.presentation
                    .file
                    .render("settings-file-state", self.appearance.clone()),
            )
            .child(
                self.presentation
                    .save
                    .render("settings-save-state", self.appearance.clone()),
            )
            .child(self.button(0, "파일 다시 읽기", false, SettingsCommand::Reload, cx));
        if let Some(error) = &self.input_error {
            header = header.child(error.render("settings-input-error", self.appearance.clone()));
        }
        let mut theme = self.row(SettingKey::Theme);
        let mut choices = div().flex().gap_1();
        for (i, mode) in [
            SettingsTheme::System,
            SettingsTheme::Light,
            SettingsTheme::Dark,
        ]
        .into_iter()
        .enumerate()
        {
            choices = choices.child(
                self.button(
                    i + 1,
                    mode.text(),
                    !self.presentation.editable,
                    SettingsCommand::Set(SettingKey::Theme, Some(SettingValue::Theme(mode))),
                    cx,
                )
                .selected(self.service.read(cx).snapshot().theme() == mode),
            );
        }
        theme = theme.child(choices.child(self.default_button(SettingKey::Theme, 4, cx)));
        let mut body = div()
            .id("settings-scroll")
            .flex()
            .flex_col()
            .gap(px(style.metrics.padding()))
            .p(px(style.metrics.padding()))
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child("모양")
            .child(theme);
        for (key, start) in [(SettingKey::UiFont, 5), (SettingKey::ContentFont, 8)] {
            let snapshot = self.service.read(cx).snapshot();
            let valid = matches!(
                snapshot.item(key),
                ItemState::Empty | ItemState::Value(SettingValue::Font(_))
            );
            let size = snapshot.font(key);
            let mut controls = div().flex().gap_1();
            for (j, delta) in [-1, 1].into_iter().enumerate() {
                let allowed =
                    self.presentation.editable && valid && FontSize::new(size + delta).is_ok();
                let label = match (delta, allowed, valid) {
                    (-1, true, _) => "− 1px",
                    (1, true, _) => "+ 1px",
                    (_, false, false) => "기본값으로 먼저 복구",
                    (-1, _, _) => "최소 12px · 줄일 수 없음",
                    _ => "최대 24px · 늘릴 수 없음",
                };
                controls = controls.child(self.button(
                    start + j,
                    label,
                    !allowed,
                    SettingsCommand::StepFont(key, delta),
                    cx,
                ));
            }
            body = body.child(self.row(key).child(controls.child(self.default_button(
                key,
                start + 2,
                cx,
            ))));
        }
        for (i, key) in SettingKey::PATHS.into_iter().enumerate() {
            let mut row = self.row(key);
            if i == 0 {
                row = div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child("연동 · 읽기/변경 때 확인한 상태")
                    .child(row);
            }
            row = row
                .child(TruncatedLabel::new(
                    ("path-help", i),
                    presentation::path_help(key),
                    self.appearance.clone(),
                ))
                .child(
                    self.presentation.paths[i].render(("path-status", i), self.appearance.clone()),
                )
                .child(
                    div()
                        .flex()
                        .gap_1()
                        .child(div().flex_1().min_w_0().child(self.inputs[i].clone()))
                        .child(self.default_button(key, i + 11, cx)),
                );
            body = body.child(row);
        }
        body = body
            .child(
                self.presentation
                    .codex
                    .render("codex-state", self.appearance.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(px(style.metrics.rem_pixels(10.)))
                    .flex_shrink_0()
                    .child("이 버전이 모르는 설정 · 원문 보존")
                    .child(div().flex_1().min_h_0().child(self.unknown.clone())),
            );
        self.region
            .element(
                "settings-region",
                style,
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id("settings-header")
                            .debug_selector(|| "settings-header".into())
                            .flex_shrink_0()
                            .p(px(style.metrics.padding()))
                            .child(header),
                    )
                    .child(body),
            )
            .size_full()
            .min_h_0()
            .font_family(FONT_FAMILY)
            .text_size(px(style.metrics.ui_font_size()))
            .text_color(style.theme.color(Token::Text))
            .bg(style.theme.color(Token::PanelBackground))
    }
}

pub struct SettingsStatus {
    service: Entity<SettingsService>,
    appearance: Entity<UiAppearance>,
    notice: Notice,
}
impl SettingsStatus {
    pub fn new(
        service: Entity<SettingsService>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&service, |this, _, cx| {
            this.notice = Presentation::status(this.service.read(cx).snapshot());
            cx.notify();
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let notice = Presentation::status(service.read(cx).snapshot());
        Self {
            service,
            appearance,
            notice,
        }
    }
    pub fn text(&self) -> &str {
        &self.notice.text
    }
}
impl Render for SettingsStatus {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.notice
            .render("settings-status", self.appearance.clone())
    }
}

#[cfg(test)]
mod tests;

use super::*;
use gpui::{App, Div, FocusHandle, Focusable, KeyBinding, ScrollHandle, actions};
use hbs_ui::{
    Button, FocusRegion, InputTextStyle, TextInput, TextInputEvent, focus_handle,
    list::VirtualList,
    menu::{Menu, MenuEntry, MenuSelected},
    restore_hidden_focus,
    scrollbar::{ScrollAxis, Scrollbar},
};

actions!(
    hbs_settings,
    [DismissSettings, CloseSettings, SearchSettings]
);

/// Register before `hbs_ui::install_text_input_keymap`, once at app startup.
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", DismissSettings, Some("HbsSettings")),
        KeyBinding::new("ctrl-w", CloseSettings, Some("HbsSettings")),
        KeyBinding::new("ctrl-f", SearchSettings, Some("HbsSettings")),
    ]);
}

const INPUT_KEYS: [SettingKey; 8] = [
    SettingKey::UiFont,
    SettingKey::ContentFont,
    SettingKey::Hilbench,
    SettingKey::Claude,
    SettingKey::CodexNode,
    SettingKey::CodexEntry,
    SettingKey::CodexCli,
    SettingKey::Copilot,
];
const MODES: [SettingsTheme; 3] = [
    SettingsTheme::System,
    SettingsTheme::Light,
    SettingsTheme::Dark,
];
const APPEARANCE_KEYS: [SettingKey; 3] = [
    SettingKey::Theme,
    SettingKey::UiFont,
    SettingKey::ContentFont,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    Appearance,
    Integration,
    File,
}
impl Category {
    const ALL: [Self; 3] = [Self::Appearance, Self::Integration, Self::File];
    fn label(self) -> &'static str {
        match self {
            Self::Appearance => "모양",
            Self::Integration => "연동",
            Self::File => "파일과 모르는 설정",
        }
    }
    fn keys(self) -> &'static [SettingKey] {
        match self {
            Self::Appearance => &APPEARANCE_KEYS,
            Self::Integration => &SettingKey::PATHS,
            Self::File => &[],
        }
    }
}

fn help(key: SettingKey) -> &'static str {
    match key {
        SettingKey::Theme => {
            "즉시 반영 · system은 OS 밝기, light는 One Light, dark는 One Dark · 기본 system"
        }
        SettingKey::UiFont => {
            "즉시 반영 · UI 글자와 간격 · 12~24 정수 px · 기본 16px · Enter 또는 포커스 이동으로 확정"
        }
        SettingKey::ContentFont => {
            "즉시 반영 · 원문 줄 목록과 셀 값 · 12~24 정수 px · 기본 15px · Enter 또는 포커스 이동으로 확정"
        }
        _ => presentation::path_help(key),
    }
}

fn input_order(i: usize) -> isize {
    20 + i as isize * 10
}

pub struct SettingsPanel {
    service: Entity<SettingsService>,
    appearance: Entity<UiAppearance>,
    _appearance_link: Entity<SettingsAppearance>,
    search: Entity<TextInput>,
    query: SharedString,
    search_text: [String; SettingKey::ALL.len()],
    category: Category,
    visible: Vec<SettingKey>,
    navigation: [FocusHandle; 3],
    inputs: [Entity<TextInput>; INPUT_KEYS.len()],
    dirty: [bool; INPUT_KEYS.len()],
    input_base: [SharedString; INPUT_KEYS.len()],
    after_blur: [Vec<SettingsCommand>; INPUT_KEYS.len()],
    defaults: [FocusHandle; SettingKey::ALL.len()],
    steps: [FocusHandle; 4],
    step_allowed: [bool; 4],
    step_labels: [&'static str; 4],
    theme: Entity<Menu>,
    reload: FocusHandle,
    region: FocusRegion,
    scroll: ScrollHandle,
    scrollbar: Scrollbar,
    unknown: Entity<VirtualList>,
    presentation: Presentation,
    summary: Notice,
    banner: SharedString,
    input_error: Option<Notice>,
    closing: bool,
}

impl Focusable for SettingsPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.region.focus_handle()
    }
}

impl SettingsPanel {
    /// Caller owns startup/open-time Reload. Construction never requests IO.
    pub fn new(
        service: Entity<SettingsService>,
        appearance: Entity<UiAppearance>,
        banner: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let appearance_link =
            cx.new(|cx| SettingsAppearance::new(service.clone(), appearance.clone(), cx));
        let search =
            cx.new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Ui, 0, window, cx));
        let inputs = std::array::from_fn(|i| {
            cx.new(|cx| {
                TextInput::new(
                    appearance.clone(),
                    InputTextStyle::Ui,
                    input_order(i),
                    window,
                    cx,
                )
            })
        });
        let defaults = std::array::from_fn(|i| {
            let key = SettingKey::ALL[i];
            let order = INPUT_KEYS
                .iter()
                .position(|input| *input == key)
                .map_or(11, |i| input_order(i) + if i < 2 { 3 } else { 1 });
            focus_handle(order, cx)
        });
        let theme = cx.new(|cx| {
            Menu::new(
                "테마 고르기",
                MODES
                    .into_iter()
                    .map(|mode| MenuEntry::new(mode.text()))
                    .collect(),
                appearance.clone(),
                10,
                cx,
            )
        });
        let list_service = service.clone();
        let list_appearance = appearance.clone();
        let unknown = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                "모르는 설정 없음",
                appearance.clone(),
                101,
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
            );
            list.set_scrollbar(true, cx);
            list
        });
        let presentation = Presentation::new(service.read(cx).snapshot());
        let summary = Presentation::status(service.read(cx).snapshot());
        let scroll = ScrollHandle::new();
        let mut this = Self {
            service,
            appearance,
            _appearance_link: appearance_link,
            search,
            query: "".into(),
            search_text: std::array::from_fn(|i| {
                let key = SettingKey::ALL[i];
                format!("{} {}", key.label(), help(key)).to_ascii_lowercase()
            }),
            category: Category::Appearance,
            visible: APPEARANCE_KEYS.to_vec(),
            navigation: std::array::from_fn(|i| focus_handle(1 + i as isize, cx)),
            inputs,
            dirty: [false; INPUT_KEYS.len()],
            input_base: std::array::from_fn(|_| "".into()),
            after_blur: std::array::from_fn(|_| Vec::new()),
            defaults,
            steps: std::array::from_fn(|i| {
                focus_handle(input_order(i / 2) + 1 + (i % 2) as isize, cx)
            }),
            step_allowed: [false; 4],
            step_labels: [""; 4],
            theme,
            reload: focus_handle(100, cx),
            region: FocusRegion::new(0, cx),
            scrollbar: Scrollbar::new(ScrollAxis::Vertical, scroll.clone()),
            scroll,
            unknown,
            presentation,
            summary,
            banner: banner.into(),
            input_error: None,
            closing: false,
        };
        cx.subscribe_in(&this.search, window, |this, _, event, window, cx| {
            match event {
                TextInputEvent::Changed(value) => {
                    this.query = value.clone();
                    this.filter(window, cx);
                }
                TextInputEvent::Cancelled if !this.query.is_empty() => {
                    this.clear_search(window, cx)
                }
                TextInputEvent::Cancelled => this.close(window),
                TextInputEvent::Rejected(error) => {
                    this.input_error = Some(Notice::error(error.to_string()))
                }
                TextInputEvent::RenderFailed(error) => {
                    this.input_error = Some(Notice::error(error.clone()))
                }
                TextInputEvent::Confirmed(_) => {}
            }
            cx.notify();
        })
        .detach();
        cx.subscribe(&this.theme, |this, _, event: &MenuSelected, cx| {
            if let Some(mode) = MODES.get(event.index) {
                this.request(
                    SettingsCommand::Set(SettingKey::Theme, Some(SettingValue::Theme(*mode))),
                    cx,
                );
            }
        })
        .detach();
        for (i, key) in INPUT_KEYS.into_iter().enumerate() {
            cx.subscribe_in(
                &this.inputs[i],
                window,
                move |this, _, event, window, cx| {
                    match event {
                        TextInputEvent::Changed(value) => {
                            this.dirty[i] = value != &this.input_base[i]
                        }
                        TextInputEvent::Confirmed(_) => this.commit_input(i, cx),
                        TextInputEvent::Cancelled => {
                            // A rejected submission still differs from the committed model.
                            if this.inputs[i].read(cx).value() != this.input_base[i].as_ref() {
                                this.reset_input(i, window, cx);
                            } else {
                                this.close(window);
                            }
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
                // Read after the kit's blur composition commit and Changed events.
                let entity = cx.weak_entity();
                cx.defer(move |cx| {
                    let _ = entity.update(cx, |this, cx| {
                        let commands = std::mem::take(&mut this.after_blur[i]);
                        if commands.is_empty() {
                            this.commit_input(i, cx);
                        } else {
                            for command in commands {
                                this.activate(command, cx);
                            }
                        }
                    });
                });
            })
            .detach();
            this.follow_row_focus(&handle, key, window, cx);
        }
        for key in SettingKey::ALL {
            this.follow_row_focus(&this.defaults[key.index()], key, window, cx);
        }
        for (i, handle) in this.steps.iter().enumerate() {
            this.follow_row_focus(handle, INPUT_KEYS[i / 2], window, cx);
        }
        this.follow_row_focus(
            &this.theme.read(cx).focus_handle(),
            SettingKey::Theme,
            window,
            cx,
        );
        cx.observe_in(&this.service, window, |this, _, window, cx| {
            this.refresh(window, cx)
        })
        .detach();
        cx.observe(&this.appearance, |_, _, cx| cx.notify())
            .detach();
        this.refresh(window, cx);
        this
    }

    fn follow_row_focus(
        &self,
        handle: &FocusHandle,
        key: SettingKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.on_focus(handle, window, move |this, _, cx| {
            if let Some(row) = this.visible.iter().position(|visible| *visible == key) {
                this.scroll.scroll_to_item(row);
                cx.notify();
            }
        })
        .detach();
    }

    fn close(&mut self, window: &mut Window) {
        self.closing = true;
        self.dirty.fill(false);
        window.remove_window();
    }
    fn close_menu(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.theme.update(cx, |menu, cx| menu.close(window, cx));
    }
    fn dismiss(&mut self, _: &DismissSettings, window: &mut Window, cx: &mut Context<Self>) {
        if self.theme.read(cx).is_open() {
            self.close_menu(window, cx);
        } else {
            self.close(window);
        }
    }
    fn focus_search(&mut self, _: &SearchSettings, window: &mut Window, cx: &mut Context<Self>) {
        self.close_menu(window, cx);
        window.focus(&self.search.read(cx).focus_handle(cx), cx);
    }
    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = self
            .search
            .update(cx, |input, cx| input.set_value("", window, cx))
        {
            self.input_error = Some(Notice::error(error.to_string()));
            return;
        }
        self.query = "".into();
        self.filter(window, cx);
    }
    fn select_category(&mut self, category: Category, window: &mut Window, cx: &mut Context<Self>) {
        self.category = category;
        self.clear_search(window, cx);
        cx.notify();
    }
    fn filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Nine fixed metadata strings only. Unknown entries and values are not searched.
        let query = self.query.to_ascii_lowercase();
        let next: Vec<_> = if query.is_empty() {
            self.category.keys().to_vec()
        } else {
            APPEARANCE_KEYS
                .iter()
                .chain(SettingKey::PATHS.iter())
                .copied()
                .filter(|key| self.search_text[key.index()].contains(&query))
                .collect()
        };
        self.close_menu(window, cx);
        let destination = self.search.read(cx).focus_handle(cx);
        for key in &self.visible {
            if !next.contains(key) {
                restore_hidden_focus(&self.defaults[key.index()], &destination, window, cx);
                if let Some(i) = INPUT_KEYS.iter().position(|input| input == key) {
                    restore_hidden_focus(
                        &self.inputs[i].read(cx).focus_handle(cx),
                        &destination,
                        window,
                        cx,
                    );
                    if i < 2 {
                        for step in &self.steps[i * 2..i * 2 + 2] {
                            restore_hidden_focus(step, &destination, window, cx);
                        }
                    }
                } else {
                    restore_hidden_focus(
                        &self.theme.read(cx).focus_handle(),
                        &destination,
                        window,
                        cx,
                    );
                }
            }
        }
        if !query.is_empty() || self.category != Category::File {
            restore_hidden_focus(&self.reload, &destination, window, cx);
            restore_hidden_focus(
                &self.unknown.read(cx).focus_handle(cx),
                &destination,
                window,
                cx,
            );
        }
        self.visible = next;
        self.scroll.set_offset(gpui::point(px(0.), px(0.)));
        cx.notify();
    }
    fn request(&mut self, command: SettingsCommand, cx: &mut Context<Self>) {
        if self.closing {
            return;
        }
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
    fn activate(&mut self, command: SettingsCommand, cx: &mut Context<Self>) {
        let key = match &command {
            SettingsCommand::Set(key, None) | SettingsCommand::StepFont(key, _) => Some(*key),
            _ => None,
        };
        if let Some(i) = key.and_then(|key| INPUT_KEYS.iter().position(|input| *input == key)) {
            // A click can precede the paint that delivers blur. Let the kit
            // finish composition, then run the button commands in event order.
            // No view calls an input handler or interprets native IME events.
            if self.inputs[i].read(cx).composition().is_some() {
                self.after_blur[i].push(command);
                return;
            }
            match &command {
                SettingsCommand::Set(_, None) => self.dirty[i] = false,
                SettingsCommand::StepFont(_, _) => self.commit_input(i, cx),
                _ => {}
            }
        }
        self.request(command, cx);
    }
    fn commit_input(&mut self, i: usize, cx: &mut Context<Self>) {
        if self.closing || !self.dirty[i] || !self.presentation.editable {
            return;
        }
        let input = self.inputs[i].read(cx);
        if input.composition().is_some() {
            return;
        }
        let raw = input.value().to_owned();
        self.dirty[i] = false;
        let value = if INPUT_KEYS[i].is_path() {
            if raw.is_empty() {
                None
            } else {
                Some(SettingValue::Path(raw))
            }
        } else {
            // The existing model only exposes typed commands. Preserve non-integer
            // text as a string value so the model rejects its type; never invent a
            // numeric sentinel or clamp the user's value into the accepted range.
            Some(match raw.parse::<i32>() {
                Ok(value) => SettingValue::Font(value),
                Err(_) => SettingValue::Path(raw),
            })
        };
        self.request(SettingsCommand::Set(INPUT_KEYS[i], value), cx);
    }
    fn reset_input(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let snapshot = self.service.read(cx).snapshot();
        let key = INPUT_KEYS[i];
        let text = match snapshot.item(key) {
            ItemState::Value(SettingValue::Path(value)) => value.clone(),
            ItemState::Value(SettingValue::Font(value)) => value.to_string(),
            ItemState::Empty if !key.is_path() => snapshot.font(key).to_string(),
            _ => String::new(),
        };
        if self.inputs[i].read(cx).composition().is_none() {
            self.input_base[i] = text.clone().into();
            if let Err(error) =
                self.inputs[i].update(cx, |input, cx| input.set_value(&text, window, cx))
            {
                self.input_error = Some(Notice::error(error.to_string()));
            }
            self.dirty[i] = false;
        }
    }
    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let snapshot = self.service.read(cx).snapshot().clone();
        if !snapshot.editable() {
            self.close_menu(window, cx);
            let destination = self.search.read(cx).focus_handle(cx);
            restore_hidden_focus(
                &self.theme.read(cx).focus_handle(),
                &destination,
                window,
                cx,
            );
            for input in &self.inputs {
                restore_hidden_focus(&input.read(cx).focus_handle(cx), &destination, window, cx);
            }
        }
        self.presentation = Presentation::new(&snapshot);
        self.summary = Presentation::status(&snapshot);
        self.unknown
            .update(cx, |list, cx| list.set_count(snapshot.unknown.len(), cx));
        for (i, key) in INPUT_KEYS.into_iter().enumerate() {
            self.inputs[i].update(cx, |input, cx| {
                input.set_disabled(!snapshot.editable(), window, cx)
            });
            let invalid = matches!(&snapshot.item_save[key.index()], SaveState::NotSaved(problem)
                if matches!(problem.kind, ProblemKind::InvalidPath | ProblemKind::InvalidValue));
            if !self.dirty[i] && !invalid {
                self.reset_input(i, window, cx);
            }
        }
        for (i, key) in INPUT_KEYS[..2].iter().enumerate() {
            let valid = matches!(
                snapshot.item(*key),
                ItemState::Empty | ItemState::Value(SettingValue::Font(_))
            );
            for (j, delta) in [-1, 1].into_iter().enumerate() {
                let allowed = snapshot.editable()
                    && valid
                    && FontSize::new(snapshot.font(*key) + delta).is_ok();
                let index = i * 2 + j;
                self.step_allowed[index] = allowed;
                self.step_labels[index] = match (delta, allowed, valid, snapshot.editable()) {
                    (_, _, _, false) => "파일 오류/읽는 중",
                    (-1, true, _, _) => "− 1px",
                    (1, true, _, _) => "+ 1px",
                    (_, false, false, _) => "기본값으로 먼저 복구",
                    (-1, _, _, _) => "최소 12px · 줄일 수 없음",
                    _ => "최대 24px · 늘릴 수 없음",
                };
            }
        }
        cx.notify();
    }
    fn button(
        &self,
        id: impl Into<ElementId>,
        handle: &FocusHandle,
        label: impl Into<SharedString>,
        disabled: bool,
        command: SettingsCommand,
        cx: &Context<Self>,
    ) -> Button {
        let entity = cx.weak_entity();
        Button::new(id, label, handle, self.appearance.clone())
            .disabled(disabled)
            .on_activate(move |_, cx| {
                let _ = entity.update(cx, |this, cx| this.activate(command.clone(), cx));
            })
    }
    fn default_button(&self, key: SettingKey, cx: &Context<Self>) -> Button {
        self.button(
            ("settings-default", key.index()),
            &self.defaults[key.index()],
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
    fn row(&self, key: SettingKey, cx: &Context<Self>) -> Div {
        let mut row = div()
            .debug_selector(move || format!("settings-row-{}", key.name()))
            .flex()
            .flex_col()
            .min_w_0()
            .flex_shrink_0()
            .gap_1()
            .child(key.label())
            .child(TruncatedLabel::new(
                ("setting-help", key.index()),
                help(key),
                self.appearance.clone(),
            ))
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
            );
        let mut controls = div().flex().items_center().gap_1().min_w_0().flex_wrap();
        if key == SettingKey::Theme {
            if self.presentation.editable {
                controls = controls.child(self.theme.clone());
            }
        } else if let Some(i) = INPUT_KEYS.iter().position(|input| *input == key) {
            if self.presentation.editable {
                let input = div().min_w_0().child(self.inputs[i].clone());
                controls = controls.child(if key.is_path() {
                    input.flex_1()
                } else {
                    input.w(px(self
                        .appearance
                        .read(cx)
                        .snapshot()
                        .metrics
                        .rem_pixels(5.)))
                });
            }
            if i < 2 {
                for (j, delta) in [-1, 1].into_iter().enumerate() {
                    let index = i * 2 + j;
                    controls = controls.child(self.button(
                        ("font-step", index),
                        &self.steps[index],
                        self.step_labels[index],
                        !self.step_allowed[index],
                        SettingsCommand::StepFont(key, delta),
                        cx,
                    ));
                }
            } else {
                row = row.child(
                    self.presentation.paths[i - 2]
                        .render(("path-status", i), self.appearance.clone()),
                );
            }
        }
        row.child(controls.child(self.default_button(key, cx)))
    }
}

impl Render for SettingsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let mut header = div()
            .id("settings-header")
            .debug_selector(|| "settings-header".into())
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_1()
            .p(px(style.metrics.padding()))
            .child(TruncatedLabel::new(
                "settings-banner",
                self.banner.clone(),
                self.appearance.clone(),
            ))
            .child("설정 검색 · 이름과 설명 · Ctrl+F")
            .child(self.search.clone())
            .child(
                div()
                    .id("settings-warning")
                    .debug_selector(|| "settings-warning".into())
                    .bg(style.theme.color(Token::ToolbarBackground))
                    .p(px(style.metrics.space()))
                    .child(
                        self.summary
                            .render("settings-summary", self.appearance.clone()),
                    ),
            );
        if let Some(error) = &self.input_error {
            header = header.child(error.render("settings-input-error", self.appearance.clone()));
        }
        let mut navigation = div()
            .id("settings-categories")
            .debug_selector(|| "settings-categories".into())
            .flex()
            .flex_col()
            .gap_1()
            .flex_shrink_0()
            .w(px(style.metrics.rem_pixels(14.)))
            .p(px(style.metrics.padding()))
            .border_r_1()
            .border_color(style.theme.color(Token::BorderVariant));
        for (i, category) in Category::ALL.into_iter().enumerate() {
            let entity = cx.weak_entity();
            navigation = navigation.child(
                Button::new(
                    ("settings-category", i),
                    category.label(),
                    &self.navigation[i],
                    self.appearance.clone(),
                )
                .selected(self.query.is_empty() && self.category == category)
                .on_activate(move |window, cx| {
                    let _ =
                        entity.update(cx, |this, cx| this.select_category(category, window, cx));
                }),
            );
        }
        let mut body = div()
            .id("settings-scroll")
            .flex()
            .flex_col()
            .gap(px(style.metrics.padding()))
            .p(px(style.metrics.padding()))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        for key in &self.visible {
            body = body.child(self.row(*key, cx));
        }
        if self.visible.iter().any(|key| {
            matches!(
                key,
                SettingKey::CodexNode | SettingKey::CodexEntry | SettingKey::CodexCli
            )
        }) {
            body = body.child(
                self.presentation
                    .codex
                    .render("codex-state", self.appearance.clone()),
            );
        }
        if !self.query.is_empty() && self.visible.is_empty() {
            body = body.child(
                div()
                    .debug_selector(|| "settings-no-results".into())
                    .child("일치하는 설정 없음"),
            );
        }
        let content = if self.query.is_empty() && self.category == Category::File {
            self.scrollbar.clear();
            div()
                .id("settings-file")
                .flex()
                .flex_col()
                .size_full()
                .gap_1()
                .p(px(style.metrics.padding()))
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
                .child(self.button(
                    "settings-reload",
                    &self.reload,
                    "파일 다시 읽기",
                    false,
                    SettingsCommand::Reload,
                    cx,
                ))
                .child("이 버전이 모르는 설정 · 원문 보존 · 검색 대상 아님")
                .child(div().flex_1().min_h_0().child(self.unknown.clone()))
                .into_any_element()
        } else {
            div()
                .relative()
                .size_full()
                .child(body)
                .child(self.scrollbar.element(style))
                .into_any_element()
        };
        self.region
            .element(
                "settings-region",
                style,
                div().size_full().flex().flex_col().child(header).child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .child(navigation)
                        .child(div().flex_1().min_w_0().child(content)),
                ),
            )
            .key_context("HbsSettings")
            .on_action(cx.listener(Self::dismiss))
            .on_action(cx.listener(|this, _: &CloseSettings, window, _| this.close(window)))
            .on_action(cx.listener(Self::focus_search))
            .size_full()
            .min_h_0()
            .bg(style.theme.color(Token::PanelBackground))
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

//! The settings view entity (S2-CG plan 7.3; `hbs_view_settings.md` 49.3 to 49.9).
//!
//! The view holds the last settings snapshot it received, the kit's controls (a search field,
//! a combo box for language, segmented controls for theme and depth, inputs for the font sizes and
//! the paths, the kit's toggle for setting 11, the buttons) and what the next render
//! draws. Everything it draws is prepared when an event or an input arrives
//! (`prepare`); `render` draws the prepared values and records them (PF-1). Every write goes
//! through `Settings::set` and `Settings::reset`; the view never touches the settings file and
//! never applies appearance.

mod keyboard;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use hbs_ui::combobox::{ComboBox, ComboBoxCandidate, ComboBoxEvent};
use hbs_ui::icons::Icon;
use hbs_ui::list::VirtualList;
use hbs_ui::scrollbar::{ScrollAxis, Scrollbar};
use hbs_ui::theme::Token;
use hbs_ui::{
    Button, ButtonKind, InputError, InputTextStyle, StatusLabel, StatusTone, TextInput,
    TextInputEvent, Toggle, Tooltip, TruncatedLabel, UiAppearance, UiStyle, focus_handle,
    focus_scope,
};
use hbs_workspace::{
    ButtonDepthSetting, FONT_PX_MAX, FONT_PX_MIN, SettingKey, SettingState, SettingValue, Settings,
    SettingsEvent, SettingsSnapshot, Stored, UnknownSetting, WriteRefusal,
};

use crate::frame::{
    BannerButton, BannerFrame, CategoryFrame, FieldFrame, ItemButton, ItemFrame, SettingsFrame,
    UnknownListFrame, UnknownRowFrame,
};
use crate::items::{
    SETTINGS_CATEGORIES, SETTINGS_ITEMS, SettingsCategory, SettingsControl, SettingsItem,
};
use crate::keymap::{Close, FocusSearch, SETTINGS_CONTEXT};
use crate::prepare::{
    ItemState, SettingChange, banners, field_change, field_refusal, file_off, font_in_use,
    item_frame, placeholder, shown_text, toggle_change, visible_items,
};
use crate::text::{
    SETTINGS_NO_MATCH, SETTINGS_OPEN_FILE, SETTINGS_RELOAD, SETTINGS_RESET,
    SETTINGS_SEARCH_PLACEHOLDER, SETTINGS_STEP_DOWN, SETTINGS_STEP_UP, SETTINGS_UNKNOWN_HEADING,
    field_failure_text, unknown_row_text,
};

/// The model entities the view reads and asks.
#[derive(Clone)]
pub struct SettingsServices {
    pub settings: Entity<Settings>,
}

/// What the view asks of the assembly.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SettingsViewEvent {
    MakeSafe,
    /// `escape` or `ctrl-w` in the settings window: close the window.
    CloseRequested,
    /// The button `설정 파일 열기`: open the settings file as a document in the main window.
    OpenFileRequested,
    /// A field of the window (the search field, a text field, the theme mode's combo box) did
    /// not take an edit of the user (the kit's `Rejected`; the field is as it was). The text
    /// says which field and why: [`field_failure_text`] of the field's name and the kit's text
    /// (`hbs_view_settings.md` 49.16; package S2-RF-G), `[English, Korean]` (ADR 0037 A), so
    /// the assembly shows the notice in the language of the window and after a change of it.
    FieldRejected([SharedString; 2]),
    /// A field of the window could not draw its text (the kit's `RenderFailed`), in the same
    /// form. The kit's own text is given once and stands in both. The assembly shows it as a
    /// notice.
    RenderFailed([SharedString; 2]),
    /// The key editor asks for these changes of the key file (contract change KEY-C,
    /// `hbs_view_settings.md` KEY-C 2): the assembly gives them to `Keymap::write`. The view
    /// judged them against the input it was given; the model judges them again.
    KeysWrite(Vec<hbs_workspace::KeymapEdit>),
    /// [키 파일 열기]: the key file as a document in the main window (the command
    /// `키: 키 파일 열기`).
    KeyFileOpenRequested,
    /// The category 키보드 was chosen, or the key editor's `다시 읽기` pressed: the key file is read
    /// again (`hbs_keymap.md` 7.1: 키 편집기를 열 때).
    KeysReloadRequested,
    /// [찾아보기…] beside the path of this key (contract change UXR-C4, `ux.md` 11): the assembly
    /// opens the system's open window for one file and gives the chosen path back with
    /// [`SettingsView::browsed`]. A window closed without a choice changes nothing.
    BrowseRequested(SettingKey),
}

/// The words of the path items' [찾아보기…] (`ux.md` 11).
pub const SETTINGS_BROWSE: hbs_ui::UiPhrase = hbs_ui::UiPhrase::new("Browse…", "찾아보기…");

/// The name of the search field in notices: its placeholder in both languages.
const SEARCH_FIELD: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("Search settings", SETTINGS_SEARCH_PLACEHOLDER);

/// `[English, Korean]` of [`field_failure_text`] for the field named `field` and the kit's
/// words `kit` in each language.
fn field_failure_texts(
    field: hbs_ui::UiPhrase,
    kit: impl Fn(hbs_ui::UiLanguage) -> String,
) -> [SharedString; 2] {
    [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
        .map(|language| field_failure_text(field.text(language), &kit(language)).into())
}

// The Tab order of the window (49.3 item 4) [ours]: the search field, the two categories,
// each item's control and its buttons in the order of `SETTINGS_ITEMS`, the banner buttons,
// and last the list of unknown keys (the kit's list is a tab stop). Only what is drawn takes
// part, so the order of the visible items is that of the window.
const TAB_SEARCH: isize = 1;
const TAB_CATEGORIES: isize = 2;
const TAB_ITEMS: isize = 10;
/// Tab stops per item: the control, `-`, `+`, `기본값으로`.
const TAB_PER_ITEM: isize = 5;
const TAB_OPEN_FILE: isize = TAB_ITEMS + SETTINGS_ITEMS.len() as isize * TAB_PER_ITEM;
const TAB_RELOAD: isize = TAB_OPEN_FILE + 1;
const TAB_UNKNOWN: isize = TAB_RELOAD + 1;

/// The rows the list of unknown keys shows at once: the list has this fixed height and builds
/// only the rows it shows (49.7, PF-2) [ours].
const UNKNOWN_ROWS_SHOWN: usize = 8;
/// The navigation column in the confirmed settings layout, bounded on narrow screens.
const LEFT_COLUMN_WIDTH: f32 = 220.;

/// The kit's widget of an item's control.
enum Widget {
    /// A text field: the theme mode's and the language's are the kit's combo box around its
    /// input.
    Field {
        combo: Option<Entity<ComboBox>>,
        input: Entity<TextInput>,
    },
    /// The toggle of setting 11: the kit's toggle with this focus handle (package AIC-TGL). It
    /// has no text field.
    Toggle(FocusHandle),
    Segments {
        choices: Vec<(SettingValue, hbs_ui::UiPhrase, FocusHandle)>,
        selected: Option<usize>,
    },
}

/// One item's control and what the view holds for it.
struct Control {
    item: &'static SettingsItem,
    widget: Widget,
    step_down: Option<FocusHandle>,
    step_up: Option<FocusHandle>,
    reset: FocusHandle,
    /// The focus of [찾아보기…] of a path item; `None` for the other items.
    browse: Option<FocusHandle>,
    /// The text the view last placed into the field from a snapshot. A change of the field to
    /// another text is the user's.
    placed: SharedString,
    state: ItemState,
    /// Refusals of the field's text the view's own calls got and handled from their `Result`
    /// (a value the one-line field cannot hold): the kit also emits each as `Rejected`, which
    /// is then not the user's and is no notice (`hbs_ui.md` 277: the `Result` or the event).
    own_refusals: usize,
}

impl Control {
    /// The text input of a field; `None` for the toggle.
    fn input(&self) -> Option<&Entity<TextInput>> {
        match &self.widget {
            Widget::Field { input, .. } => Some(input),
            Widget::Toggle(_) | Widget::Segments { .. } => None,
        }
    }

    /// The combo box of the theme mode and of the language.
    fn combo(&self) -> Option<&Entity<ComboBox>> {
        match &self.widget {
            Widget::Field { combo, .. } => combo.as_ref(),
            Widget::Toggle(_) | Widget::Segments { .. } => None,
        }
    }

    /// The field's text now; the toggle has none.
    fn text(&self, cx: &App) -> SharedString {
        self.input().map_or_else(SharedString::default, |input| {
            SharedString::from(input.read(cx).value().to_owned())
        })
    }
}

/// The content of the settings window: the categories on the left, the items of the chosen
/// category (or of the search) on the right, banners on top. A gpui entity that emits
/// [`SettingsViewEvent`].
pub struct SettingsView {
    /// The bench's state words, drawn as a label with `bench_style` (`ux.md` 3, FR-UXA-24).
    bench_status: Option<SharedString>,
    bench_style: (Icon, hbs_ui::StatusTone),
    /// Why the safety button cannot send now, in the window's language (FX-UI2 request 4).
    safety_reason: Option<SharedString>,
    /// Whether the safety button is drawn: when the main window's status bar draws its own
    /// (FX-SAFE3).
    safety_drawn: bool,
    bench_focus: FocusHandle,
    services: SettingsServices,
    appearance: Entity<UiAppearance>,
    /// The last snapshot of the settings service (49.3 item 5).
    snapshot: Arc<SettingsSnapshot>,
    /// The handle of the window's focus scope; no tab stop.
    scope: FocusHandle,
    search: Entity<TextInput>,
    category: SettingsCategory,
    /// The confirmed value of the search field (49.8).
    query: SharedString,
    categories: [FocusHandle; 3],
    /// The key editor of the category 키보드 (`keyboard`).
    keys: keyboard::KeyEditor,
    items_scroll: gpui::ScrollHandle,
    items_bar: Scrollbar,
    /// One per item of `SETTINGS_ITEMS`, in its order.
    controls: Vec<Control>,
    open_file: FocusHandle,
    reload: FocusHandle,
    unknown: Entity<VirtualList>,
    /// The unknown keys the list draws its rows from.
    unknown_source: Rc<RefCell<Arc<[UnknownSetting]>>>,
    /// The rows the list built in the last render (49.7: the record of the built rows).
    unknown_rows: Rc<RefCell<Vec<UnknownRowFrame>>>,
    /// The indices into `controls` of the items the right column shows.
    visible: Vec<usize>,
    /// What the next render draws.
    prepared: SettingsFrame,
    prepared_language: hbs_ui::UiLanguage,
    /// The record of the last render; empty until a render records it.
    frame: SettingsFrame,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<SettingsViewEvent> for SettingsView {}

impl Focusable for SettingsView {
    /// The search field's handle (49.3 item 4): the assembly gives it focus when it opens the
    /// window.
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.search.read(cx).focus_handle(cx)
    }
}

/// The language candidates: each language by its own name whatever the window's language
/// (`ux.md` 13.2, ADR 0070 B.5), with the file's code (`en`, `ko`) as the candidate's id, which
/// a choice writes. Before UXR-L2 the names were in the window's language (`en 영어`).
fn word_candidates() -> Vec<ComboBoxCandidate> {
    hbs_workspace::Language::ALL
        .into_iter()
        .map(|language| ComboBoxCandidate::new(language.code(), language_name(language)))
        .collect()
}

fn segment_choices(control: SettingsControl) -> Vec<(SettingValue, hbs_ui::UiPhrase)> {
    use hbs_ui::UiPhrase;
    use hbs_workspace::ThemeModeSetting;
    if control == SettingsControl::Mode {
        return vec![
            (
                SettingValue::Mode(ThemeModeSetting::Dark),
                UiPhrase::new("One Dark", "One Dark"),
            ),
            (
                SettingValue::Mode(ThemeModeSetting::Light),
                UiPhrase::new("One Light", "One Light"),
            ),
            (
                SettingValue::Mode(ThemeModeSetting::System),
                UiPhrase::new("System", "시스템"),
            ),
        ];
    }
    ButtonDepthSetting::ALL
        .into_iter()
        .map(|depth| {
            let label = match depth {
                ButtonDepthSetting::Flat => UiPhrase::new("Flat", "평평"),
                ButtonDepthSetting::Bevel => UiPhrase::new("Bevel", "베벨"),
                ButtonDepthSetting::SoftShadow => UiPhrase::new("Soft shadow", "은은한 그림자"),
                ButtonDepthSetting::Gradient => UiPhrase::new("Gradient", "그라데이션"),
            };
            (SettingValue::Depth(depth), label)
        })
        .collect()
}

/// Each screen language's name in English and its own name, in the order of
/// `hbs_workspace::Language::ALL`.
const LANGUAGE_NAMES: [(&str, &str); 2] = [("English", "English"), ("Korean", "한국어")];

/// A language's own name (`ux.md` 13.2): `English`, `한국어`, the same in both window
/// languages. A proper name of one form (`ux.md` 13.1).
pub(crate) fn language_name(language: hbs_workspace::Language) -> &'static str {
    let (_, own) = match language {
        hbs_workspace::Language::English => LANGUAGE_NAMES[0],
        hbs_workspace::Language::Korean => LANGUAGE_NAMES[1],
    };
    own
}

/// A kit call with a fixed text of this crate (a placeholder, the mode words): the kit refuses
/// only a text with a line break, which these have none of (the settings tests draw every
/// one of them).
fn fixed<T, E: std::fmt::Debug>(result: Result<T, E>, what: &str) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("the kit refused the settings view's fixed {what}: {error:?}"),
    }
}

impl SettingsView {
    /// The bench's state words; `None` draws none. The safety button beside them is drawn by
    /// [`Self::set_safety_drawn`], with or without them (FX-SAFE3).
    pub fn set_bench_status(&mut self, status: Option<SharedString>, cx: &mut Context<Self>) {
        if self.bench_status != status {
            self.bench_status = status;
            cx.notify();
        }
    }
    /// The icon and tone the bench's state label is drawn with (FR-UXA-24); `Info` until a
    /// first call.
    pub fn set_bench_status_style(
        &mut self,
        icon: Icon,
        tone: hbs_ui::StatusTone,
        cx: &mut Context<Self>,
    ) {
        if self.bench_style != (icon, tone) {
            self.bench_style = (icon, tone);
            cx.notify();
        }
    }
    /// Why the safety button cannot send now, in the window's language: the button is drawn
    /// disabled with `쓸 수 없음({reason})` and a press still asks, so the main window's notice
    /// says why nothing was sent. `None` while a request can go.
    pub fn set_safety_unavailable(&mut self, reason: Option<SharedString>, cx: &mut Context<Self>) {
        if self.safety_reason != reason {
            self.safety_reason = reason;
            cx.notify();
        }
    }
    /// Whether the window draws the safety button `안전 상태로`, with or without the bench's
    /// state words: the assembly gives the main window's status bar's condition (a connected
    /// bench, or something a press makes safe or cannot know without one; FX-SAFE3), so both
    /// windows draw it at the same time. A press emits [`SettingsViewEvent::MakeSafe`]. When
    /// it stops being drawn, focus on it goes to the search field (49.15 item 12). `false`
    /// until a first call.
    pub fn set_safety_drawn(&mut self, drawn: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.safety_drawn == drawn {
            return;
        }
        self.safety_drawn = drawn;
        if !drawn && self.bench_focus.is_focused(window) {
            let search = self.search.read(cx).focus_handle(cx);
            window.focus(&search, cx);
        }
        cx.notify();
    }
    /// A view over `services`, drawn with `appearance` (the settings window's own). It does
    /// not fail (plan G-7). The assembly builds it when it opens the settings window. It asks
    /// the service to read the file again once (49.3 item 2).
    pub fn new(
        services: SettingsServices,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let settings = services.settings.clone();
        let snapshot = settings.read(cx).snapshot();
        let search = cx.new(|cx| {
            TextInput::new(
                appearance.clone(),
                InputTextStyle::Ui,
                TAB_SEARCH,
                window,
                cx,
            )
            .with_leading_icon(Icon::Search)
        });
        let language = appearance.read(cx).snapshot().language;
        fixed(
            search.update(cx, |input, cx| {
                input.set_placeholder(
                    language.label("Search settings", SETTINGS_SEARCH_PLACEHOLDER),
                    window,
                    cx,
                )
            }),
            "placeholder",
        );
        // Events, not `observe` (OD-15).
        let mut subscriptions = vec![
            cx.observe_in(&appearance, window, |this: &mut Self, _, window, cx| {
                let language = this.appearance.read(cx).snapshot().language;
                if this.prepared_language != language {
                    this.prepare(window, cx);
                }
            }),
            cx.subscribe_in(&settings, window, Self::on_settings_event),
            cx.subscribe_in(&search, window, Self::on_search_event),
        ];
        let mut controls = Vec::with_capacity(SETTINGS_ITEMS.len());
        for (index, item) in SETTINGS_ITEMS.iter().enumerate() {
            let tab = TAB_ITEMS + TAB_PER_ITEM * index as isize;
            let widget = match item.control {
                SettingsControl::Depth | SettingsControl::Mode => Widget::Segments {
                    selected: None,
                    choices: segment_choices(item.control)
                        .into_iter()
                        .enumerate()
                        .map(|(i, (value, label))| {
                            (value, label, focus_handle(tab + i as isize, cx))
                        })
                        .collect(),
                },
                SettingsControl::Language => {
                    let combo = cx.new(|cx| {
                        ComboBox::new(appearance.clone(), InputTextStyle::Ui, tab, window, cx)
                    });
                    fixed(
                        combo.update(cx, |combo, cx| {
                            combo.set_candidates("", word_candidates(), cx)
                        }),
                        "language codes",
                    );
                    subscriptions.push(cx.subscribe_in(
                        &combo,
                        window,
                        move |this, _, event: &ComboBoxEvent, window, cx| {
                            this.on_combo_event(index, event, window, cx)
                        },
                    ));
                    let input = combo.read(cx).input();
                    Widget::Field {
                        combo: Some(combo),
                        input,
                    }
                }
                SettingsControl::FontSize | SettingsControl::Path => {
                    let field_tab = if item.control == SettingsControl::FontSize {
                        tab + 1
                    } else {
                        tab
                    };
                    let input = cx.new(|cx| {
                        let field = TextInput::new(
                            appearance.clone(),
                            InputTextStyle::Ui,
                            field_tab,
                            window,
                            cx,
                        );
                        if item.control == SettingsControl::FontSize {
                            field.inline_number()
                        } else {
                            field
                        }
                    });
                    subscriptions.push(cx.subscribe_in(
                        &input,
                        window,
                        move |this, _, event: &TextInputEvent, window, cx| {
                            this.on_input_event(index, event, window, cx)
                        },
                    ));
                    let focus = input.read(cx).focus_handle(cx);
                    subscriptions.push(cx.on_blur(&focus, window, move |this, window, cx| {
                        this.on_field_blur(index, window, cx)
                    }));
                    Widget::Field { combo: None, input }
                }
                SettingsControl::Toggle => Widget::Toggle(focus_handle(tab, cx)),
            };
            let steps = item.control == SettingsControl::FontSize;
            controls.push(Control {
                item,
                widget,
                step_down: steps.then(|| focus_handle(tab, cx)),
                step_up: steps.then(|| focus_handle(tab + 2, cx)),
                reset: focus_handle(tab + TAB_PER_ITEM - 1, cx),
                browse: (item.control == SettingsControl::Path).then(|| focus_handle(tab + 1, cx)),
                placed: SharedString::default(),
                state: ItemState::default(),
                own_refusals: 0,
            });
        }
        let unknown_source: Rc<RefCell<Arc<[UnknownSetting]>>> =
            Rc::new(RefCell::new(Arc::from([])));
        let unknown_rows = Rc::new(RefCell::new(Vec::new()));
        let unknown = {
            let source = Rc::clone(&unknown_source);
            let rows = Rc::clone(&unknown_rows);
            let row_appearance = appearance.clone();
            cx.new(|cx| {
                let mut list = VirtualList::new(
                    0,
                    SharedString::default(),
                    appearance.clone(),
                    TAB_UNKNOWN,
                    move |index, _, _, _| {
                        let source = source.borrow();
                        let Some(setting) = source.get(index) else {
                            // The list's count is set with its source; no such row is asked.
                            return div().into_any_element();
                        };
                        rows.borrow_mut().push(UnknownRowFrame {
                            index,
                            key: SharedString::from(Arc::clone(&setting.key)),
                            raw: SharedString::from(Arc::clone(&setting.raw)),
                        });
                        TruncatedLabel::new(
                            ("settings-unknown-row", index),
                            unknown_row_text(&setting.key, &setting.raw),
                            row_appearance.clone(),
                        )
                        .content_style(true)
                        .into_any_element()
                    },
                    cx,
                );
                // More unknown keys than the list's height scroll with the kit's bar (BB3-UI F1).
                list.set_scrollbar(true, cx);
                list
            })
        };
        let items_scroll = gpui::ScrollHandle::new();
        let keys = keyboard::KeyEditor::new(&appearance, cx);
        subscriptions.push(keys.watch(window, cx));
        // The recording window and [키로 찾기] take keystrokes before the bindings of this window
        // (`keyboard`); the locked keystroke always goes on to its binding.
        let handle = window.window_handle();
        let weak = cx.weak_entity();
        subscriptions.push(cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() != handle {
                return;
            }
            let Some(view) = weak.upgrade() else {
                return;
            };
            let stop = view.update(cx, |view, cx| {
                view.intercepted(&event.keystroke, window, cx)
            });
            if stop {
                cx.stop_propagation();
            }
        }));
        let mut view = SettingsView {
            bench_status: None,
            bench_style: (Icon::Info, hbs_ui::StatusTone::Info),
            safety_reason: None,
            safety_drawn: false,
            bench_focus: focus_handle(0, cx),
            services,
            appearance,
            snapshot,
            scope: cx.focus_handle(),
            search,
            category: SETTINGS_CATEGORIES[0].0,
            query: SharedString::default(),
            categories: [
                focus_handle(TAB_CATEGORIES, cx),
                focus_handle(TAB_CATEGORIES + 1, cx),
                focus_handle(TAB_CATEGORIES + 2, cx),
            ],
            keys,
            items_bar: Scrollbar::new(ScrollAxis::Vertical, items_scroll.clone()),
            items_scroll,
            controls,
            open_file: focus_handle(TAB_OPEN_FILE, cx),
            reload: focus_handle(TAB_RELOAD, cx),
            unknown,
            unknown_source,
            unknown_rows,
            visible: Vec::new(),
            prepared: SettingsFrame::default(),
            prepared_language: language,
            frame: SettingsFrame::default(),
            _subscriptions: subscriptions,
        };
        view.place_snapshot(None, window, cx);
        settings.update(cx, |settings, cx| settings.reload(cx));
        view
    }

    /// The record of the last render: empty (no categories) until a render records it. The
    /// rows of the list of unknown keys are those the list built in that render.
    pub fn frame(&self, _cx: &App) -> SettingsFrame {
        let mut frame = self.frame.clone();
        if let Some(unknown) = &mut frame.unknown {
            let rows = self.unknown_rows.borrow();
            unknown.constructed = rows.len();
            unknown.rows = rows.clone();
        }
        frame
    }

    /// The bar of the list of unknown keys as last painted (BB3-UI F1): `None` while the keys
    /// fit its rows or no list is shown.
    pub fn unknown_scrollbar(&self, cx: &App) -> Option<hbs_ui::scrollbar::ScrollbarFrame> {
        self.unknown.read(cx).scrollbar_frame()
    }

    fn on_settings_event(
        &mut self,
        _: &Entity<Settings>,
        event: &SettingsEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let SettingsEvent::Changed(snapshot) = event;
        let old = std::mem::replace(&mut self.snapshot, Arc::clone(snapshot));
        self.place_snapshot(Some(&old), window, cx);
    }

    /// Brings every control to the current snapshot and prepares what to draw. `old` is the
    /// snapshot before it, `None` at the start.
    fn place_snapshot(
        &mut self,
        old: Option<&SettingsSnapshot>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for index in 0..self.controls.len() {
            self.sync_control(index, old, window, cx);
        }
        let unknown = Arc::clone(&self.snapshot.unknown);
        if !Arc::ptr_eq(&self.unknown_source.borrow(), &unknown) {
            let count = unknown.len();
            *self.unknown_source.borrow_mut() = unknown;
            self.unknown
                .update(cx, |list, cx| list.set_count(count, cx));
        }
        self.prepare(window, cx);
    }

    /// Brings one control to the current snapshot (49.5): its refusal ends when its value
    /// changed; the field keeps a refused text, and the user's text while it has focus;
    /// otherwise it shows the snapshot's value. A value that is not known is never shown and
    /// its control is off. The toggle has no field: its state is prepared from the snapshot.
    fn sync_control(
        &mut self,
        index: usize,
        old: Option<&SettingsSnapshot>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let snapshot = Arc::clone(&self.snapshot);
        let settings = self.services.settings.clone();
        let control = &mut self.controls[index];
        let key = control.item.key;
        let value = &snapshot.values[key.index()];
        if old.is_none_or(|old| old.values[key.index()] != *value) {
            control.state.refused = None;
        }
        // The second cause of a failed write, read in the handling of the snapshot that
        // refuses the key (`hbs_workspace.md` 27.27 item 3).
        control.state.failure = match &snapshot.stored[key.index()] {
            Stored::No(WriteRefusal::Io(failure)) => settings
                .read(cx)
                .write_failure(key)
                .filter(|full| full.failure == *failure)
                .cloned(),
            _ => None,
        };
        let off = file_off(&snapshot.file).is_some();
        if let Widget::Segments { choices, selected } = &mut control.widget {
            *selected = choices.iter().position(|(choice, _, _)| {
                !matches!(value, SettingState::Unknown)
                    && match choice {
                        SettingValue::Mode(mode) => *mode == snapshot.theme_mode(),
                        SettingValue::Depth(depth) => *depth == snapshot.button_depth(),
                        _ => false,
                    }
            });
        }
        let Some(input) = control.input().cloned() else {
            return;
        };
        let shown = shown_text(value);
        let (focused, composing) = {
            let field = input.read(cx);
            (
                field.focus_handle(cx).is_focused(window),
                field.composition().is_some(),
            )
        };
        let keep = shown.is_some()
            && (control.state.refused.is_some()
                || (focused && (control.state.edit.is_some() || composing)));
        if off {
            // Before the value is placed: turning the field off ends a composition in it.
            input.update(cx, |field, cx| field.set_disabled(true, window, cx));
        }
        if !keep {
            control.state.edit = None;
            control.state.refused = None;
            control.state.unshowable = None;
            let text = shown.clone().unwrap_or_default();
            // A field that already holds the text keeps its caret and selection.
            let placed = if input.read(cx).value() == text.as_ref() {
                Ok(())
            } else {
                input.update(cx, |field, cx| field.set_value(&text, window, cx))
            };
            match placed {
                Ok(()) => control.placed = text,
                Err(error) => {
                    // The kit's single-line field cannot hold the value (a path with a line
                    // break): the field is emptied and the control says why it is off. The
                    // kit's `Rejected` of this call is the view's, not the user's.
                    control.own_refusals += 1;
                    control.state.unshowable = Some(error);
                    control.placed = SharedString::default();
                    if let Err(error) =
                        input.update(cx, |field, cx| field.set_value("", window, cx))
                    {
                        control.own_refusals += 1;
                        control.state.unshowable = Some(error);
                    }
                }
            }
        }
        let disabled = off || control.state.unshowable.is_some();
        input.update(cx, |field, cx| field.set_disabled(disabled, window, cx));
        let hint = if shown.is_some() {
            placeholder(control.item).unwrap_or_default()
        } else {
            SharedString::default()
        };
        fixed(
            input.update(cx, |field, cx| field.set_placeholder(hint, window, cx)),
            "placeholder",
        );
    }

    /// Prepares what the next render draws (49.3 item 5) and asks for a frame.
    fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let language = self.appearance.read(cx).snapshot().language;
        if self.prepared_language != language {
            let text = language.label("Search settings", SETTINGS_SEARCH_PLACEHOLDER);
            fixed(
                self.search
                    .update(cx, |field, cx| field.set_placeholder(text, window, cx)),
                "placeholder",
            );
            self.prepared_language = language;
            self.keys_language(language);
            // The language candidates are the languages' own names (`ux.md` 13.2): a change of
            // the window's language leaves them as they are.
        }
        let keyboard = self.category == SettingsCategory::Keyboard;
        // The category 키보드 shows the key editor and no item; its search filters the keys.
        self.visible = if keyboard {
            Vec::new()
        } else {
            visible_items(self.category, &self.query)
        };
        let items: Vec<ItemFrame> = self
            .visible
            .iter()
            .map(|&index| {
                let control = &self.controls[index];
                let text = match control.input() {
                    Some(input) => input.read(cx).value(),
                    None => "",
                };
                item_frame(language, control.item, &self.snapshot, &control.state, text)
            })
            .collect();
        let empty = (!keyboard && !self.query.is_empty() && items.is_empty())
            .then(|| SharedString::from(language.label("No matching settings", SETTINGS_NO_MATCH)));
        let banners = banners(language, &self.snapshot);
        let unknown = (!self.snapshot.unknown.is_empty()).then(|| UnknownListFrame {
            count: self.snapshot.unknown.len(),
            constructed: 0,
            rows: Vec::new(),
        });
        // Focus on a button or a list that is no longer drawn goes to the search field.
        let has_button = |button| banners.iter().any(|banner| banner.button == Some(button));
        let lost = (!has_button(BannerButton::OpenFile) && self.open_file.is_focused(window))
            || (!has_button(BannerButton::Reload) && self.reload.is_focused(window))
            || (unknown.is_none() && self.unknown.read(cx).focus_handle(cx).is_focused(window));
        if lost {
            let search = self.search.read(cx).focus_handle(cx);
            window.focus(&search, cx);
        }
        self.prepared = SettingsFrame {
            categories: SETTINGS_CATEGORIES
                .iter()
                .map(|(category, label)| CategoryFrame {
                    category: *category,
                    label: SharedString::from(label.text(language)),
                    chosen: *category == self.category,
                })
                .collect(),
            query: self.query.clone(),
            banners,
            items,
            empty,
            unknown,
            theme: None,
            metrics: None,
            keys: keyboard.then(|| self.prepare_keys(language, window)),
        };
        cx.notify();
    }

    fn on_search_event(
        &mut self,
        _: &Entity<TextInput>,
        event: &TextInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            // The value excludes a composition, so composing does not filter (49.8).
            TextInputEvent::Changed(value) if *value != self.query => {
                self.query = value.clone();
                if self.category == SettingsCategory::Keyboard {
                    self.refilter_keys(window, cx);
                } else {
                    self.prepare(window, cx);
                }
            }
            TextInputEvent::Cancelled => cx.emit(SettingsViewEvent::CloseRequested),
            // A refused edit of the user, or the refused emptying of a category chosen while the
            // field composes (`choose`): a notice (49.16).
            TextInputEvent::Rejected(error) => {
                let texts =
                    field_failure_texts(SEARCH_FIELD, |language| error.message_in(language));
                cx.emit(SettingsViewEvent::FieldRejected(texts));
            }
            TextInputEvent::RenderFailed(message) => {
                let texts = field_failure_texts(SEARCH_FIELD, |_| message.to_string());
                cx.emit(SettingsViewEvent::RenderFailed(texts));
            }
            // `Enter` searches nothing more.
            TextInputEvent::Changed(_) | TextInputEvent::Confirmed(_) => {}
        }
    }

    /// The kit refused an edit of the field of item `index` (49.16): a refusal the view's own
    /// call got and handled is not the user's; any other is a notice with the item's name.
    fn field_rejected(&mut self, index: usize, error: InputError, cx: &mut Context<Self>) {
        let control = &mut self.controls[index];
        if control.own_refusals > 0 {
            control.own_refusals -= 1;
            return;
        }
        let texts = field_failure_texts(control.item.name(), |language| error.message_in(language));
        cx.emit(SettingsViewEvent::FieldRejected(texts));
    }

    /// The field of item `index` could not draw its text (49.16): a notice with the item's name.
    fn field_render_failed(&mut self, index: usize, message: &str, cx: &mut Context<Self>) {
        let texts = field_failure_texts(self.controls[index].item.name(), |_| message.to_owned());
        cx.emit(SettingsViewEvent::RenderFailed(texts));
    }

    /// The user's change of a field's text: it is the user's edit unless it is what the view
    /// placed, and it ends a refusal of another text (49.5).
    fn field_changed(&mut self, index: usize, value: &SharedString) {
        let control = &mut self.controls[index];
        control.state.edit = (*value != control.placed).then(|| value.clone());
        if control
            .state
            .refused
            .as_ref()
            .is_some_and(|(_, text)| text != value)
        {
            control.state.refused = None;
        }
    }

    fn on_input_event(
        &mut self,
        index: usize,
        event: &TextInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextInputEvent::Changed(value) => {
                self.field_changed(index, value);
                self.prepare(window, cx);
            }
            TextInputEvent::Confirmed(value) => self.send(index, value.clone(), window, cx),
            // `escape` in a field is the field's key (the kit's edit keys,
            // `install_text_input_keymap`): the field says so and the view asks for the
            // window to close, as the binding does elsewhere (49.9).
            TextInputEvent::Cancelled => cx.emit(SettingsViewEvent::CloseRequested),
            // A refused edit leaves the field as it was and sends nothing; it and a failed paint
            // are notices (49.16).
            TextInputEvent::Rejected(error) => self.field_rejected(index, *error, cx),
            TextInputEvent::RenderFailed(message) => self.field_render_failed(index, message, cx),
        }
    }

    fn on_combo_event(
        &mut self,
        index: usize,
        event: &ComboBoxEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(combo) = self.controls[index].combo().cloned() else {
            return;
        };
        match event {
            ComboBoxEvent::Changed(value) => {
                let placed = *value == self.controls[index].placed;
                fixed(
                    combo.update(cx, |combo, cx| {
                        let answered = combo.set_candidates(value.clone(), word_candidates(), cx);
                        // A text the view placed opens no list.
                        if placed {
                            combo.close(cx);
                        }
                        answered
                    }),
                    "language codes",
                );
                self.field_changed(index, value);
                self.prepare(window, cx);
            }
            ComboBoxEvent::Selected { id, .. } => self.select_language(index, id, window, cx),
            ComboBoxEvent::Confirmed(value) => self.send(index, value.clone(), window, cx),
            // `escape` with the list open only closes the list, in the kit, and comes here as
            // no event ("Escape, 열림: 목록만 닫음"); with the list closed it is the field's
            // `escape` (`on_input_event`).
            ComboBoxEvent::Cancelled => cx.emit(SettingsViewEvent::CloseRequested),
            // As for the other fields (`on_input_event`): the combo box passes on its field's.
            ComboBoxEvent::Rejected(error) => self.field_rejected(index, *error, cx),
            ComboBoxEvent::RenderFailed(message) => self.field_render_failed(index, message, cx),
            ComboBoxEvent::OpenChanged(_) => {}
        }
    }

    /// Focus leaves a text field: its text is sent (49.5 "보내기"). The theme mode is sent by
    /// choosing or by `Enter` only.
    /// The path the system's open window chose for `key` (contract change UXR-C4, `ux.md` 11):
    /// it goes into the field and is written as a typed path is (`Enter`), so a refusal stays in
    /// the field with its reason. Nothing while the control is off.
    pub fn browsed(
        &mut self,
        key: SettingKey,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self
            .controls
            .iter()
            .position(|c| c.item.key == key && c.item.control == SettingsControl::Path)
        else {
            return;
        };
        if file_off(&self.snapshot.file).is_some()
            || self.controls[index].state.unshowable.is_some()
        {
            return;
        }
        let Some(input) = self.controls[index].input().cloned() else {
            return;
        };
        // A path of the system's window has no line break; a refusal is the kit's event.
        if input
            .update(cx, |field, cx| field.set_value(path, window, cx))
            .is_err()
        {
            return;
        }
        self.send(index, SharedString::from(path.to_owned()), window, cx);
    }

    fn on_field_blur(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.controls[index].text(cx);
        self.send(index, text, window, cx);
    }

    /// Sends a field's text when it differs from the value it showed (49.5): an empty text
    /// resets the key; a text the view does not take, or the workspace refuses, stays in the
    /// field with its reason.
    fn send(
        &mut self,
        index: usize,
        text: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let item = self.controls[index].item;
        let key = item.key;
        if file_off(&self.snapshot.file).is_some()
            || self.controls[index].state.unshowable.is_some()
        {
            // The control is off.
            return;
        }
        let Some(shown) = shown_text(&self.snapshot.values[key.index()]) else {
            return;
        };
        if text == shown {
            self.controls[index].state.edit = None;
            self.prepare(window, cx);
            return;
        }
        let answer = field_change(key, &text).and_then(|change| self.ask(key, change, cx));
        self.answered(index, answer, text, window, cx);
    }

    /// Asks the settings service to set or reset `key`; its refusal as the view words it.
    fn ask(
        &mut self,
        key: SettingKey,
        change: SettingChange,
        cx: &mut Context<Self>,
    ) -> Result<(), crate::text::FieldRefusal> {
        self.services
            .settings
            .update(cx, |settings, cx| match change {
                SettingChange::Set(value) => settings.set(key, value, cx),
                SettingChange::Reset => settings.reset(key, cx),
            })
            .map_err(|error| field_refusal(&error))
    }

    /// Places the answer to a sent value: taken, the field follows the snapshot from now on;
    /// refused, `text` stays in the field with the reason (49.5 "거부").
    fn answered(
        &mut self,
        index: usize,
        answer: Result<(), crate::text::FieldRefusal>,
        text: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let state = &mut self.controls[index].state;
        match answer {
            Ok(()) => {
                state.edit = None;
                state.refused = None;
            }
            Err(refusal) => {
                state.edit = Some(text.clone());
                state.refused = Some((refusal, text));
            }
        }
        self.prepare(window, cx);
    }

    /// Choosing a language applies its code immediately.
    fn select_language(
        &mut self,
        index: usize,
        id: &SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if file_off(&self.snapshot.file).is_some() {
            return;
        }
        let key = self.controls[index].item.key;
        let Ok(change @ SettingChange::Set(_)) = field_change(key, id) else {
            return;
        };
        let text = self.controls[index].text(cx);
        let answer = self.ask(key, change, cx);
        self.answered(index, answer, text, window, cx);
    }

    /// A press of the toggle of setting 11: the other state is set at once (`true` or
    /// `false`; `hbs_workspace.md` 「AI 조작의 승인」). An unset or invalid value is off, so the
    /// press turns it on. Nothing while the control is off.
    fn toggle(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if file_off(&self.snapshot.file).is_some() {
            return;
        }
        let key = self.controls[index].item.key;
        let Some(change) = toggle_change(&self.snapshot) else {
            return;
        };
        let answer = self.ask(key, change, cx);
        self.answered(index, answer, SharedString::default(), window, cx);
    }

    /// `-` or `+`: one less or one more than the size in use (49.5).
    fn step(&mut self, index: usize, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        let key = self.controls[index].item.key;
        if file_off(&self.snapshot.file).is_some() {
            return;
        }
        let Some(size) = font_in_use(key, &self.snapshot.values[key.index()]) else {
            return;
        };
        let target = match up {
            true if size < FONT_PX_MAX => size + 1,
            false if size > FONT_PX_MIN => size - 1,
            // The button is off at the end.
            _ => return,
        };
        let text = self.controls[index].text(cx);
        let answer = self.ask(key, SettingChange::Set(SettingValue::Px(target)), cx);
        self.answered(index, answer, text, window, cx);
    }

    /// `기본값으로`: the key is reset; it ends a refusal (49.5).
    fn reset(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let key = self.controls[index].item.key;
        if file_off(&self.snapshot.file).is_some()
            || crate::prepare::equals_default(key, &self.snapshot.values[key.index()])
        {
            return;
        }
        let text = self.controls[index].text(cx);
        let answer = self.ask(key, SettingChange::Reset, cx);
        self.answered(index, answer, text, window, cx);
    }

    /// A category is chosen: the search field is emptied (49.3 item 3).
    fn choose(&mut self, category: SettingsCategory, window: &mut Window, cx: &mut Context<Self>) {
        let opened = category == SettingsCategory::Keyboard && self.category != category;
        self.category = category;
        // A composition in the search field refuses the change and keeps its query; the
        // record shows the query in effect, and the kit's `Rejected` of the change is a notice
        // that says why the query stayed (49.16).
        if self
            .search
            .update(cx, |input, cx| input.set_value("", window, cx))
            .is_ok()
        {
            self.query = SharedString::default();
        }
        if category == SettingsCategory::Keyboard {
            self.refilter_keys(window, cx);
        } else {
            self.prepare(window, cx);
        }
        // Opening the key editor reads the key file (`hbs_keymap.md` 7.1).
        if opened {
            cx.emit(SettingsViewEvent::KeysReloadRequested);
        }
    }

    /// Shows the item of `key` (package UXR-FLOW: the next action of a reason that names a
    /// setting): its category is chosen and the search field holds the item's name in the
    /// window's language, so the item is shown; focus goes to the search field. Nothing is
    /// changed: the person changes the value.
    pub fn show_item(
        &mut self,
        key: hbs_workspace::SettingKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let item = crate::settings_item(key);
        let label = item.label_in(self.appearance.read(cx).snapshot().language);
        self.choose(item.category, window, cx);
        // A composition in the field refuses the value; the kit's `Rejected` is a notice.
        let _ = self
            .search
            .update(cx, |input, cx| input.set_value(label, window, cx));
        self.focus_search(window, cx);
    }

    fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let search = self.search.read(cx).focus_handle(cx);
        window.focus(&search, cx);
    }

    /// The action `Close` (`ctrl-w` anywhere in the window, `escape` outside a text field):
    /// the view asks for the window to close (49.9).
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A dialog of the key editor closes first; the window stays (`keyboard`).
        if self.close_key_dialog(window, cx) {
            return;
        }
        cx.emit(SettingsViewEvent::CloseRequested);
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.services
            .settings
            .update(cx, |settings, cx| settings.reload(cx));
    }

    /// A callback of a kit button that runs `press` on this view.
    fn on_press(
        cx: &Context<Self>,
        press: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl Fn(&mut Window, &mut App) + 'static {
        let view = cx.weak_entity();
        move |window, cx| {
            if let Some(view) = view.upgrade() {
                view.update(cx, |this, cx| press(this, window, cx));
            }
        }
    }

    fn banner_element(
        &self,
        index: usize,
        banner: &BannerFrame,
        style: UiStyle,
        cx: &Context<Self>,
    ) -> AnyElement {
        let metrics = style.metrics;
        let mut line = div()
            .flex()
            .items_center()
            .gap(px(metrics.space()))
            .child(status(
                ("settings-banner", index),
                &banner.text,
                banner.kind.icon(),
                &self.appearance,
            ));
        if let Some(button) = banner.button {
            let (label, focus): (&str, &FocusHandle) = match button {
                BannerButton::OpenFile => (
                    style
                        .language
                        .label("Open settings file", SETTINGS_OPEN_FILE),
                    &self.open_file,
                ),
                BannerButton::Reload => (
                    style.language.label("Reload", SETTINGS_RELOAD),
                    &self.reload,
                ),
            };
            line = line.child(
                Button::new(
                    ("settings-banner-button", index),
                    label,
                    focus,
                    self.appearance.clone(),
                )
                .on_activate(Self::on_press(cx, move |this, _, cx| match button {
                    BannerButton::OpenFile => cx.emit(SettingsViewEvent::OpenFileRequested),
                    BannerButton::Reload => this.reload(cx),
                })),
            );
        }
        let mut column = div()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .px(px(metrics.padding()))
            .py(px(metrics.space()))
            .border_b(px(metrics.line()))
            .border_color(style.theme.color(Token::Border))
            .child(line);
        for (part, text, content) in [
            ("settings-banner-detail", &banner.detail, false),
            ("settings-banner-excerpt", &banner.excerpt, true),
        ] {
            if let Some(text) = text {
                column = column.child(
                    div().flex().w_full().child(
                        TruncatedLabel::new((part, index), text.clone(), self.appearance.clone())
                            .content_style(content),
                    ),
                );
            }
        }
        column.into_any_element()
    }

    fn item_element(
        &self,
        index: usize,
        frame: &ItemFrame,
        style: UiStyle,
        cx: &Context<Self>,
    ) -> AnyElement {
        let metrics = style.metrics;
        let theme = style.theme;
        let control = &self.controls[index];
        let field: AnyElement = match &control.widget {
            Widget::Field {
                combo: Some(combo), ..
            } => {
                let code = match &frame.field {
                    FieldFrame::Text(value) => Some(value),
                    FieldFrame::Empty { placeholder } => placeholder.as_ref(),
                    _ => None,
                };
                let language = code.and_then(|word| {
                    hbs_workspace::Language::ALL
                        .into_iter()
                        .find(|lang| lang.code() == word.as_ref())
                });
                div()
                    .relative()
                    .child(combo.clone())
                    .when_some(language, |field, language| {
                        field.child(
                            div()
                                .absolute()
                                .left(px(metrics.rem_pixels(LANGUAGE_CODE_INSET_REM)))
                                .top_0()
                                .h_full()
                                .flex()
                                .items_center()
                                .text_size(px(metrics.body_size()))
                                .text_color(theme.color(Token::TextMuted))
                                .child(hbs_ui::painted_text(language_name(language))),
                        )
                    })
                    .into_any_element()
            }
            Widget::Field { combo: None, input } => input.clone().into_any_element(),
            Widget::Segments { choices, selected } => {
                let mut group = style.segment_group().flex_wrap();
                for (n, (value, label, focus)) in choices.iter().enumerate() {
                    let value = value.clone();
                    group = group.child(
                        Button::new(
                            ("settings-choice", index * 4 + n),
                            label.text(style.language),
                            focus,
                            self.appearance.clone(),
                        )
                        .kind(ButtonKind::Segment)
                        .selected(*selected == Some(n))
                        .unavailable(frame.disabled.clone())
                        .disabled(frame.disabled.is_some())
                        .on_activate(Self::on_press(
                            cx,
                            move |this, window, cx| {
                                let key = this.controls[index].item.key;
                                let answer = this.ask(key, SettingChange::Set(value.clone()), cx);
                                this.answered(index, answer, SharedString::default(), window, cx);
                            },
                        )),
                    );
                }
                group.into_any_element()
            }
            Widget::Toggle(focus) => match &frame.field {
                // The kit's toggle in the prepared state, with the item's name. A press writes
                // the other state of the snapshot it was drawn from (`toggle`), the state the
                // toggle asks for.
                FieldFrame::Toggle { on, text } => {
                    let press =
                        Self::on_press(cx, move |this, window, cx| this.toggle(index, window, cx));
                    Toggle::new(
                        ("settings-toggle", index),
                        text.clone(),
                        *on,
                        focus,
                        self.appearance.clone(),
                    )
                    .disabled(frame.disabled.is_some())
                    .on_toggle(move |_, window, cx| press(window, cx))
                    .into_any_element()
                }
                // A value not known has no state to show, neither on nor off (49.5): the name
                // alone on an inert button in the toggle's place and Tab stop.
                _ => Button::new(
                    ("settings-toggle", index),
                    SharedString::from(control.item.label_in(style.language)),
                    focus,
                    self.appearance.clone(),
                )
                .disabled(true)
                .into_any_element(),
            },
        };
        // The four depth choices need the most room. Let the description wrap beside them;
        // if even two ems of text cannot fit, the whole control group moves to the next line.
        let label_min_width = px(metrics.rem()
            * if control.item.control == SettingsControl::Depth {
                LABEL_MIN_DEPTH_REM
            } else {
                LABEL_MIN_REM
            });
        let label = div()
            .debug_selector(move || format!("settings-info-{index}"))
            .flex()
            .flex_col()
            .flex_1()
            .min_w(label_min_width)
            .text_size(px(metrics.body_size()))
            .child(hbs_ui::painted_text(control.item.label_in(style.language)))
            .child(
                div()
                    .text_size(px(metrics.secondary_size()))
                    .text_color(theme.color(Token::TextMuted))
                    .child(hbs_ui::painted_text(control.item.note_in(style.language))),
            );
        let field = div()
            .min_w_0()
            .when(control.item.control == SettingsControl::FontSize, |s| {
                s.w(px(metrics.rem_pixels(FONT_SIZE_FIELD_REM)))
            })
            .when(control.item.control == SettingsControl::Language, |s| {
                s.w(metrics.scaled_px(LANGUAGE_FIELD_WIDTH))
                    .max_w_full()
                    .debug_selector(|| "settings-language-field".into())
            })
            .when(control.item.control == SettingsControl::Path, |s| {
                s.flex_1().min_w(px(metrics.rem_pixels(PATH_FIELD_MIN_REM)))
            })
            .child(field);
        let mut field = Some(field);
        let mut actions = div()
            .debug_selector(move || format!("settings-actions-{index}"))
            .flex()
            .flex_shrink_0()
            .max_w_full()
            .items_center()
            .gap(px(metrics.space()))
            .when(control.item.control == SettingsControl::Path, |group| {
                group
                    .flex_1()
                    .min_w(px(metrics.rem_pixels(PATH_ACTIONS_MIN_REM)))
            });
        for button in &frame.buttons {
            let (label, focus, id) = match button.button {
                ItemButton::StepDown => (
                    SETTINGS_STEP_DOWN,
                    control.step_down.as_ref(),
                    "settings-step-down",
                ),
                ItemButton::StepUp => (
                    SETTINGS_STEP_UP,
                    control.step_up.as_ref(),
                    "settings-step-up",
                ),
                ItemButton::Reset => (
                    style.language.label("Reset", SETTINGS_RESET),
                    Some(&control.reset),
                    "settings-reset",
                ),
            };
            let Some(focus) = focus else {
                continue;
            };
            let kind = button.button;
            // Place the numeric field between its two step buttons; every item ends with Reset.
            if kind != ItemButton::StepDown {
                actions = actions.children(field.take());
            }
            // A path's [찾아보기…] after its field (contract change UXR-C4): off while the control
            // is, with its reason.
            if kind == ItemButton::Reset
                && let Some(browse) = control.browse.as_ref()
            {
                let key = control.item.key;
                actions = actions.child(
                    Button::new(
                        ("settings-browse", index),
                        style
                            .language
                            .label(SETTINGS_BROWSE.english, SETTINGS_BROWSE.korean),
                        browse,
                        self.appearance.clone(),
                    )
                    .disabled_reason(frame.disabled.clone())
                    .on_activate(Self::on_press(cx, move |_, _, cx| {
                        cx.emit(SettingsViewEvent::BrowseRequested(key))
                    })),
                );
            }
            actions = actions.child(
                Button::new((id, index), label, focus, self.appearance.clone())
                    .unavailable(button.disabled.clone())
                    .disabled(button.disabled.is_some())
                    .on_activate(Self::on_press(cx, move |this, window, cx| match kind {
                        ItemButton::StepDown => this.step(index, false, window, cx),
                        ItemButton::StepUp => this.step(index, true, window, cx),
                        ItemButton::Reset => this.reset(index, window, cx),
                    })),
            );
        }
        let mut column = div()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .p(px(metrics.padding()))
            .border_b_1()
            .border_color(theme.color(Token::BorderVariant))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(metrics.space()))
                    .child(label)
                    .child(actions),
            );
        if let Some(reason) = &frame.disabled {
            column = column.child(
                div()
                    .text_size(px(metrics.secondary_size()))
                    .text_color(theme.color(Token::TextMuted))
                    .child(reason.clone()),
            );
        }
        for (number, line) in frame.lines.iter().enumerate() {
            column = column.child(status(
                ("settings-line", index * 8 + number),
                &line.text,
                line.kind.icon(),
                &self.appearance,
            ));
        }
        column.into_any_element()
    }
}

/// The kit's status tone for an icon of this view [ours].
fn tone(icon: Icon) -> StatusTone {
    match icon {
        Icon::Error => StatusTone::Error,
        Icon::Warning => StatusTone::Warning,
        _ => StatusTone::Info,
    }
}

/// A status label (icon and words, `ux.md` 3) clipped to its place, with its whole text in a
/// tooltip: a line can hold a raw value, a path or a system's text.
fn status(
    id: (&'static str, usize),
    text: &SharedString,
    icon: Icon,
    appearance: &Entity<UiAppearance>,
) -> AnyElement {
    let label = match StatusLabel::new(text.clone(), icon, tone(icon), appearance.clone()) {
        Ok(label) => label.into_any_element(),
        // The kit refuses only a blank text, which shows nothing either way; every prepared
        // text has words.
        Err(_) => div().into_any_element(),
    };
    let tip = text.clone();
    let appearance = appearance.clone();
    div()
        .id(id)
        .flex()
        .min_w_0()
        .overflow_hidden()
        .tooltip(move |_, cx| {
            cx.new(|cx| Tooltip::new(tip.clone(), appearance.clone(), cx))
                .into()
        })
        .child(label)
        .into_any_element()
}

impl Render for SettingsView {
    /// Draws the prepared values and records them; it computes nothing (49.3 item 5).
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.frame = self.prepared.clone();
        self.unknown_rows.borrow_mut().clear();
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        self.frame.theme = Some(theme);
        self.frame.metrics = Some(metrics);
        let mut left = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .debug_selector(|| "settings-navigation".into())
            .w(metrics.scaled_px(LEFT_COLUMN_WIDTH))
            .max_w(gpui::relative(0.38))
            .bg(theme.color(Token::PanelBackground))
            .gap(metrics.gap(hbs_ui::metrics::Space::Tight))
            .p(metrics.start_line())
            .border_r(px(metrics.line()))
            .border_color(theme.color(Token::Border))
            .child(
                div()
                    .debug_selector(|| "settings-search-field".into())
                    .w_full()
                    .child(self.search.clone()),
            );
        for (index, category) in self.prepared.categories.iter().enumerate() {
            let chosen = category.category;
            left = left.child(
                hbs_ui::action_row(
                    ("settings-category", index),
                    &self.categories[index],
                    self.appearance.clone(),
                    category.label.clone(),
                    !category.chosen,
                    cx,
                    Self::on_press(cx, move |this, window, cx| this.choose(chosen, window, cx)),
                )
                .debug_selector(move || format!("settings-category-{index}"))
                .when(category.chosen, |row| {
                    row.bg(style.selected_row_color())
                        .border_color(theme.color(Token::BorderFocused))
                        .cursor_pointer()
                })
                .child(
                    div()
                        .debug_selector(move || format!("settings-category-label-{index}"))
                        .child(hbs_ui::painted_text(category.label.clone())),
                ),
            );
        }
        let mut right = div()
            .id("settings-items")
            .debug_selector(|| "settings-items".into())
            .flex()
            .flex_col()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.items_scroll)
            .gap(metrics.gap(hbs_ui::metrics::Space::Wide))
            .px(metrics.start_line())
            .py(metrics.gap(hbs_ui::metrics::Space::Inset));
        for (category, heading) in SETTINGS_CATEGORIES {
            let mut rows = self
                .prepared
                .items
                .iter()
                .zip(&self.visible)
                .filter(|(_, i)| SETTINGS_ITEMS[**i].category == category)
                .peekable();
            if rows.peek().is_some() {
                let mut section = style
                    .section(heading.text(style.language))
                    .debug_selector(move || format!("settings-section-{category:?}"))
                    .flex_shrink_0();
                for (frame, &index) in rows {
                    section = section.child(self.item_element(index, frame, style, cx));
                }
                right = right.child(section);
            }
        }
        if let Some(empty) = &self.prepared.empty {
            right = right.child(
                div()
                    .py(px(metrics.padding()))
                    .text_color(theme.color(Token::TextMuted))
                    .child(empty.clone()),
            );
        }
        if let Some(unknown) = &self.prepared.unknown {
            let rows = unknown.count.min(UNKNOWN_ROWS_SHOWN) as f32;
            right =
                right
                    .child(
                        div()
                            .pt(px(metrics.padding()))
                            .text_color(theme.color(Token::Text))
                            .child(style.language.label(
                                "Settings unknown to this version",
                                SETTINGS_UNKNOWN_HEADING,
                            )),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .w_full()
                            .h(px(rows * metrics.row_height() + 2. * metrics.line()))
                            .child(self.unknown.clone()),
                    );
        }
        let root = focus_scope("settings", &self.scope, style)
            .key_context(SETTINGS_CONTEXT)
            .on_action(
                cx.listener(|this, _: &FocusSearch, window, cx| this.focus_search(window, cx)),
            )
            .on_action(cx.listener(|this, _: &Close, window, cx| this.close(window, cx)))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                this.key_editor_key(event, window, cx)
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.color(Token::ElevatedSurfaceBackground))
            .text_color(theme.color(Token::Text));
        let mut body = div().flex().flex_col().size_full().min_h_0();
        for (index, banner) in self.prepared.banners.iter().enumerate() {
            body = body.child(self.banner_element(index, banner, style, cx));
        }
        let right_column = match &self.prepared.keys {
            Some(keys) => div()
                .relative()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .child(self.keys_element(keys, style, cx)),
            None => div()
                .relative()
                .flex_1()
                .min_w_0()
                .child(right)
                .child(self.items_bar.element(style)),
        };
        body = body.child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .child(left)
                .child(right_column),
        );
        let heading = style
            .language
            .label("Settings — hbstudio", "설정 — hbstudio");
        let bench_title = style.language.label("Bench state:", "벤치 상태:");
        let defaults = style.language.label(
            "Defaults: One Dark · Soft shadow · UI 14",
            "기본값: One Dark · 은은한 그림자 · UI 14",
        );
        let muted = theme.color(Token::TextMuted);
        let mut frame = hbs_ui::modal::DialogFrame::new(
            style,
            heading,
            body,
            Self::on_press(cx, |this, window, cx| this.close(window, cx)),
        )
        .standalone()
        .status(bench_title)
        .right(
            hbs_ui::painted_text(defaults)
                .text_size(px(metrics.secondary_size()))
                .text_color(muted),
        );
        if let Some(status) = &self.bench_status {
            let (icon, tone) = self.bench_style;
            let label = status.clone();
            frame = frame.left(
                div()
                    .debug_selector(move || format!("bench-status-{label}"))
                    .children(
                        StatusLabel::new(status.clone(), icon, tone, self.appearance.clone())
                            .ok()
                            .map(StatusLabel::status_bar),
                    ),
            );
        } else {
            frame = frame.left(
                hbs_ui::painted_text(style.language.label("Unknown", "알 수 없음"))
                    .text_size(px(metrics.secondary_size()))
                    .text_color(muted),
            );
        }
        if self.safety_drawn {
            let weak = cx.weak_entity();
            frame = frame.left(
                Button::new(
                    "settings-bench-safe",
                    style.language.label("Make safe", "안전 상태로"),
                    &self.bench_focus,
                    self.appearance.clone(),
                )
                .unavailable(self.safety_reason.as_ref().map(|reason| {
                    SharedString::from(hbs_ui::ui_format!(
                        style.language,
                        "Unavailable ({reason})",
                        "쓸 수 없음({reason})"
                    ))
                }))
                .on_activate(move |_, cx| {
                    let _ = weak.update(cx, |_, cx| cx.emit(SettingsViewEvent::MakeSafe));
                }),
            );
        }
        let overlay = self
            .prepared
            .keys
            .as_ref()
            .and_then(|keys| self.keys_overlay(keys, style, cx));
        root.relative().child(frame).children(overlay)
    }
}

/// Field widths of the settings rows in rem or at the default UI size: the language code's place
/// in its field, the font size's field, the language field, a path's least width and its
/// buttons' least width. Widths, not spacing steps.
const LANGUAGE_CODE_INSET_REM: f32 = 2.5;
const FONT_SIZE_FIELD_REM: f32 = 2.;
const LANGUAGE_FIELD_WIDTH: f32 = 170.;
const PATH_FIELD_MIN_REM: f32 = 8.;
const PATH_ACTIONS_MIN_REM: f32 = 12.;
/// A setting's description's least width in rem beside the depth choices and beside any other
/// control: text widths, not spacing steps.
const LABEL_MIN_DEPTH_REM: f32 = 2.;
const LABEL_MIN_REM: f32 = 4.;

#[cfg(test)]
mod language_candidate_tests {
    use super::*;

    /// ACC-7.28 (`ux.md` 13.2, ADR 0070 B.5), FR-UXA-51: each language candidate is the
    /// language's own name, `English` and `한국어`, in both window languages, and its id is the
    /// file's code. Catches a name in the window's language (`영어`, `Korean`, as before
    /// UXR-L2), a code shown as the name (`en`, as before FX-UI1b), or a candidate that writes
    /// its name instead of the code.
    #[test]
    fn each_language_candidate_has_its_own_name_in_both_window_languages() {
        // The candidates take no window language: the drawn list in both languages is
        // `hbstudio`'s `tests/lang/windows.rs`.
        let named: Vec<_> = word_candidates()
            .into_iter()
            .map(|c| (c.id.to_string(), c.label.to_string(), c.detail))
            .collect();
        assert_eq!(
            named,
            [
                ("en".to_owned(), "English".to_owned(), None),
                ("ko".to_owned(), "한국어".to_owned(), None)
            ]
        );
    }
}

// Window startup/shutdown adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/{hello_world,on_window_close_quit}.rs (Apache-2.0).
// Scroll-area handle/event usage follows crates/gpui/src/{elements/div.rs,
// window.rs} from the same repository, commit and license. The action binding of
// the page key follows crates/gpui/examples/on_window_close_quit.rs (same commit
// and license).
// See ../../NOTICE.md. This example is built by developers and opened only by users.
//
// Pages (S1-CG plan 1.4): the page strip at the top chooses one page at a time. The
// page `기본` is the gallery of contract 3. Every other page is one entry file of this
// folder with `TITLE` and `build`; a package fills only its own entry file. Contract 28
// adds the entries `decorations` and `completion` after the six of contract 46 (S2-CG
// plan 5.2). Package FU-GA adds the entry `toggle` after them: the kit's `Toggle` (package
// AIC-TGL).
#![cfg_attr(windows, windows_subsystem = "windows")]

/// The language of the kit's messages the pages show beside their own words. The gallery is
/// a developer's page written in Korean, not a product screen, so it names its language
/// rather than following the window's (S7-LANG4).
const PAGE_LANGUAGE: hbs_ui::UiLanguage = hbs_ui::UiLanguage::Korean;

mod completion;
mod decorations;
mod editor;
mod modal;
mod picker;
mod table;
mod tabs;
mod toggle;
mod tree;

use gpui::{prelude::*, *};
use hbs_ui::{
    Button, InputTextStyle, StatusLabel, StatusTone, TextArea, TextAreaEvent, TextInput,
    TextInputEvent, TruncatedLabel, UiAppearance,
    combobox::{ComboBox, ComboBoxCandidate, ComboBoxEvent},
    focus_handle, focus_scope,
    icons::Icon,
    install_text_input_keymap,
    list::VirtualList,
    menu::{Menu, MenuEntry, MenuSelected},
    metrics::FontSize,
    restore_hidden_focus,
    scrollbar::{ScrollAxis, Scrollbar},
    split::{SplitAxis, SplitChanged, SplitExtent, Splitter},
    tabs::{TabBar, TabSelected},
    theme::{ThemeMode, Token},
};
use std::{cell::Cell, process::ExitCode, rc::Rc};

actions!(gallery, [FocusPageStrip]);

/// The key context of the page area. The page key is bound in it.
const PAGE_CONTEXT: &str = "GalleryPage";
/// Moves focus from anywhere inside a page back to the page strip. `tab` stays inside
/// the document editor, so a caller of the editor gives a key that leaves it (plan 3.1,
/// "Caller duties"). This key is the gallery's own; it is in none of the kit's, the
/// shell's or `ux.md`'s key tables.
const PAGE_STRIP_KEY: &str = "ctrl-alt-p";
/// The first page shows the gallery of contract 3.
const BASE_TITLE: &str = "기본";
/// The entry pages in strip order: title and the function that builds the page.
type BuildEntry = fn(Entity<UiAppearance>, isize, &mut Window, &mut App) -> AnyView;
const ENTRIES: [(&str, BuildEntry); 9] = [
    (editor::TITLE, editor::build),
    (picker::TITLE, picker::build),
    (table::TITLE, table::build),
    (tree::TITLE, tree::build),
    (modal::TITLE, modal::build),
    (tabs::TITLE, tabs::build),
    (decorations::TITLE, decorations::build),
    (completion::TITLE, completion::build),
    (toggle::TITLE, toggle::build),
];
const PAGE_COUNT: usize = ENTRIES.len() + 1;
/// The base page uses tab indices below 100. Entry `i` owns the hundred indices from
/// `ENTRY_TAB_SPAN * (i + 1)`.
const ENTRY_TAB_SPAN: isize = 100;
/// After the toolbar buttons and before the base page's tab strip, so that `tab` from
/// the window still reaches the menu first, as before the pages existed.
const PAGE_STRIP_TAB_INDEX: isize = 19;

/// Binds the gallery's own key. Call before `install_text_input_keymap` (the kit's
/// caller duty: every application binding has a context and comes first).
fn bind_gallery_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        PAGE_STRIP_KEY,
        FocusPageStrip,
        Some(PAGE_CONTEXT),
    )]);
}

struct Gallery {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    controls: Vec<FocusHandle>,
    menu: Entity<Menu>,
    tabs: Entity<TabBar>,
    list: Entity<VirtualList>,
    splitter: Entity<Splitter>,
    first_rem: f32,
    message: SharedString,
    inputs: [Entity<TextInput>; 3],
    input_labels: [SharedString; 2],
    areas: [Entity<TextArea>; 2],
    area_labels: [SharedString; 2],
    area_actions: [SharedString; 2],
    area_counts: [(usize, usize); 2],
    area_controls: [FocusHandle; 3],
    combo: Entity<ComboBox>,
    combo_choice: Option<SharedString>,
    scroll_example: Entity<ScrollExample>,
    pages: Entity<TabBar>,
    page: usize,
    /// One handle per page, tracked by the page area, so that focus inside a page that
    /// is no longer shown can be found and moved to the strip.
    page_focus: [FocusHandle; PAGE_COUNT],
    entries: [AnyView; ENTRIES.len()],
}

struct ScrollExample {
    appearance: Entity<UiAppearance>,
    scroll: ScrollHandle,
    bars: [Scrollbar; 2],
    focus: FocusHandle,
}

impl ScrollExample {
    fn new(appearance: Entity<UiAppearance>, cx: &mut Context<Self>) -> Self {
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let scroll = ScrollHandle::new();
        Self {
            appearance,
            bars: [
                Scrollbar::new(ScrollAxis::Vertical, scroll.clone()),
                Scrollbar::new(ScrollAxis::Horizontal, scroll.clone()),
            ],
            scroll,
            focus: focus_handle(54, cx),
        }
    }
}

impl Render for ScrollExample {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let rem = style.metrics.rem_pixels(1.);
        div().relative().size_full()
            .border_1().border_color(style.theme.color(if self.focus.is_focused(window) { Token::BorderFocused } else { Token::Border }))
            .child(div().id("scroll-area").track_focus(&self.focus).size_full()
                .overflow_scroll().track_scroll(&self.scroll)
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    let modifiers = event.keystroke.modifiers;
                    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function || modifiers.shift { return; }
                    let mut offset = this.scroll.offset();
                    let step = px(this.appearance.read(cx).snapshot().metrics.row_height());
                    match event.keystroke.key.as_str() {
                        "left" => offset.x += step,
                        "right" => offset.x -= step,
                        "up" => offset.y += step,
                        "down" => offset.y -= step,
                        "pageup" => offset.y += this.scroll.bounds().size.height,
                        "pagedown" => offset.y -= this.scroll.bounds().size.height,
                        "home" => offset = point(px(0.), px(0.)),
                        "end" => offset = -this.scroll.max_offset(),
                        _ => return,
                    }
                    this.scroll.set_offset(offset);
                    window.refresh();
                    cx.stop_propagation();
                }))
                .child(div().w(px(rem * 70.)).h(px(rem * 24.)).flex().flex_col()
                    .children((0..12).map(|index| div().h(px(rem * 2.)).flex_shrink_0()
                        .child(format!("일반 영역 {index:02} — 가로로 긴 견본 · ←→ / ↑↓ / PageUp·Down / Home·End"))))))
            .child(self.bars[0].element(style))
            .child(self.bars[1].element(style))
    }
}

// This example owns its search policy. ASCII folding preserves byte positions in
// the mixed Korean/English labels; the kit only receives validated match ranges.
fn fruit_candidates(value: &str) -> Vec<ComboBoxCandidate> {
    const FRUITS: [&str; 20] = [
        "사과 Apple",
        "배 Pear",
        "복숭아 Peach",
        "포도 Grape",
        "딸기 Strawberry",
        "수박 Watermelon",
        "참외 Melon",
        "귤 Mandarin",
        "오렌지 Orange",
        "레몬 Lemon",
        "라임 Lime",
        "바나나 Banana",
        "파인애플 Pineapple",
        "망고 Mango",
        "키위 Kiwi",
        "체리 Cherry",
        "자두 Plum",
        "살구 Apricot",
        "블루베리 Blueberry",
        "무화과 Fig",
    ];
    let query = value.to_ascii_lowercase();
    (0..200)
        .filter_map(|index| {
            let label = format!(
                "{} {:02}",
                FRUITS[index % FRUITS.len()],
                index / FRUITS.len() + 1
            );
            let start = label.to_ascii_lowercase().find(&query)?;
            let mut candidate = ComboBoxCandidate::new(label.clone(), label);
            candidate.detail =
                Some(format!("과일 이름 견본 · 묶음 {}", index / FRUITS.len() + 1).into());
            if !query.is_empty() {
                candidate.matches.push(start..start + query.len());
            }
            if index % FRUITS.len() == 3 {
                candidate.disabled_reason = Some("선택 불가 견본".into());
            }
            Some(candidate)
        })
        .collect()
}

impl Gallery {
    fn new(extent: SplitExtent, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let menu = cx.new(|cx| {
            Menu::new(
                "메뉴 Menu",
                (0..200)
                    .map(|i| MenuEntry::new(format!("선택 항목 {} — 이름", i + 1)))
                    .collect(),
                appearance.clone(),
                1,
                cx,
            )
        });
        cx.subscribe(&menu, |this, _, event: &MenuSelected, cx| {
            this.message = format!("메뉴 항목 {} 선택", event.index + 1).into();
            cx.notify();
        })
        .detach();
        let tabs = cx.new(|cx| {
            TabBar::new(
                (0..20)
                    .map(|i| format!("탭 {} — 한글 English 긴 이름", i + 1).into())
                    .collect(),
                appearance.clone(),
                20,
                cx,
            )
        });
        let list_appearance = appearance.clone();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                50_000,
                "항목 없음",
                appearance.clone(),
                30,
                move |i, _, _, _| {
                    TruncatedLabel::new(
                        ("name", i),
                        format!("항목 {:05} — 한글 English 이름", i + 1),
                        list_appearance.clone(),
                    )
                    .content_style(true)
                    .into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        let first_rem = extent.first_rem();
        let splitter =
            cx.new(|cx| Splitter::new(SplitAxis::Horizontal, extent, appearance.clone(), 40, cx));
        cx.subscribe(&splitter, |this, _, event: &SplitChanged, cx| {
            this.first_rem = event.first_rem;
            cx.notify();
        })
        .detach();
        let inputs = std::array::from_fn(|i| {
            cx.new(|cx| {
                TextInput::new(
                    appearance.clone(),
                    if i == 1 {
                        InputTextStyle::Content
                    } else {
                        InputTextStyle::Ui
                    },
                    50 + i as isize,
                    window,
                    cx,
                )
            })
        });
        for (i, input) in inputs.iter().enumerate() {
            cx.subscribe(input, |this, _, event: &TextInputEvent, cx| {
                this.message = match event {
                    TextInputEvent::Changed(_) => "입력 값 변경 (조합 중 글자는 제외)".into(),
                    TextInputEvent::Confirmed(_) => "입력 확정 사건".into(),
                    TextInputEvent::Cancelled => "입력 취소 사건 (값 변경은 호출자가 결정)".into(),
                    TextInputEvent::Rejected(error) => error.message_in(PAGE_LANGUAGE).into(),
                    TextInputEvent::RenderFailed(error) => error.clone(),
                };
                cx.notify();
            })
            .detach();
            if i < 2 {
                cx.observe(input, move |this, input, cx| {
                    let input = input.read(cx);
                    this.input_labels[i] = format!(
                        "확정 값: {:?} / 조합: {:?}",
                        input.value(),
                        input.composition()
                    )
                    .into();
                    cx.notify();
                })
                .detach();
            }
            input.update(cx, |input, cx| {
                // Constant single-line labels. Any rejection is displayed by the subscription.
                let _ = input.set_placeholder(
                    [
                        "A: 한글을 입력하세요 (UI)",
                        "B: 한글을 입력하세요 (내용)",
                        "비활성 입력창",
                    ][i],
                    window,
                    cx,
                );
                if i == 2 {
                    input.set_disabled(true, window, cx);
                }
            });
        }
        let combo =
            cx.new(|cx| ComboBox::new(appearance.clone(), InputTextStyle::Ui, 53, window, cx));
        cx.subscribe_in(
            &combo,
            window,
            |this, combo, event: &ComboBoxEvent, window, cx| {
                match event {
                    ComboBoxEvent::Changed(value) => {
                        let picked = this.combo_choice.take().as_ref() == Some(value);
                        let result = combo.update(cx, |combo, cx| {
                            let result =
                                combo.set_candidates(value.clone(), fruit_candidates(value), cx);
                            // The caller applies a choice through TextInput::set_value. Its resulting
                            // Changed event supplies the new batch but keeps the completed choice shut.
                            if picked {
                                combo.close(cx);
                            }
                            result
                        });
                        if let Err(error) = result {
                            this.message = error.to_string().into();
                        }
                    }
                    ComboBoxEvent::Selected { index, id } => {
                        let input = combo.read(cx).input();
                        this.combo_choice =
                            (input.read(cx).value() != id.as_ref()).then(|| id.clone());
                        let result = input.update(cx, |input, cx| input.set_value(id, window, cx));
                        this.message = match result {
                            Ok(()) => {
                                format!("과일 후보 {} 선택 · 호출자가 입력 값에 반영", index + 1)
                                    .into()
                            }
                            Err(error) => error.message_in(PAGE_LANGUAGE).into(),
                        };
                    }
                    ComboBoxEvent::Confirmed(value) => {
                        this.message = format!("과일 입력 그대로 확정: {value}").into();
                    }
                    ComboBoxEvent::Cancelled => this.message = "과일 입력 취소 사건".into(),
                    ComboBoxEvent::OpenChanged(_) => {}
                    ComboBoxEvent::Rejected(error) => {
                        this.message = error.message_in(PAGE_LANGUAGE).into()
                    }
                    ComboBoxEvent::RenderFailed(error) => this.message = error.clone(),
                }
                cx.notify();
            },
        )
        .detach();
        combo.read(cx).input().update(cx, |input, cx| {
            let _ = input.set_placeholder("과일 찾기: 한글 / English · ↓로 열기", window, cx);
        });
        let combo_result = combo.update(cx, |combo, cx| {
            // This initial batch is validated just like batches returned after typing.
            combo.set_candidates("", fruit_candidates(""), cx)
        });
        let scroll_example = cx.new(|cx| ScrollExample::new(appearance.clone(), cx));
        let areas = std::array::from_fn(|i| {
            cx.new(|cx| {
                TextArea::new(
                    appearance.clone(),
                    if i == 0 {
                        InputTextStyle::Ui
                    } else {
                        InputTextStyle::Content
                    },
                    55 + i as isize,
                    window,
                    cx,
                )
            })
        });
        for (i, area) in areas.iter().enumerate() {
            cx.observe(area, move |this, area, cx| {
                let area = area.read(cx);
                // Prepare the full escaped value on change, never during render.
                this.area_labels[i] = format!(
                    "확정 값 ({} bytes, LF {}, CR {}): {:?} / 조합: {:?}",
                    area.value().len(),
                    area.value().bytes().filter(|byte| *byte == b'\n').count(),
                    area.value().bytes().filter(|byte| *byte == b'\r').count(),
                    area.value(),
                    area.composition(),
                )
                .into();
                cx.notify();
            })
            .detach();
            cx.subscribe(area, move |this, area, event: &TextAreaEvent, cx| {
                let action = match event {
                    TextAreaEvent::Changed(_) => return,
                    TextAreaEvent::Submitted(value) => {
                        this.area_counts[i].0 += 1;
                        format!("마지막 보내기 값: {value:?}")
                    }
                    TextAreaEvent::Cancelled => {
                        this.area_counts[i].1 += 1;
                        format!("마지막 취소 때 값: {:?}", area.read(cx).value())
                    }
                    TextAreaEvent::Rejected(error) => {
                        format!("거절: {}", error.message_in(PAGE_LANGUAGE))
                    }
                    TextAreaEvent::RenderFailed(error) => format!("그리기 오류: {error}"),
                };
                this.area_actions[i] = format!(
                    "보내기 {}회 / 취소 {}회 · {action}",
                    this.area_counts[i].0, this.area_counts[i].1,
                )
                .into();
                cx.notify();
            })
            .detach();
            area.update(cx, |area, cx| {
                let _ = area.set_placeholder(
                    if i == 0 {
                        "여러 줄 UI · Enter 보내기 / Shift+Enter 줄바꿈"
                    } else {
                        "여러 줄 내용 · 한글 조합 중 Enter는 조합만 확정"
                    },
                    window,
                    cx,
                );
            });
        }
        let pages = cx.new(|cx| {
            TabBar::new(
                std::iter::once(BASE_TITLE)
                    .chain(ENTRIES.iter().map(|(title, _)| *title))
                    .map(SharedString::from)
                    .collect(),
                appearance.clone(),
                PAGE_STRIP_TAB_INDEX,
                cx,
            )
        });
        cx.subscribe_in(
            &pages,
            window,
            |this, pages, event: &TabSelected, window, cx| {
                let hidden = this.page_focus[this.page].clone();
                this.page = event.index;
                restore_hidden_focus(&hidden, &pages.read(cx).focus_handle(), window, cx);
                cx.notify();
            },
        )
        .detach();
        // Every entry is built once, with the gallery, so that no entry function is dead
        // code and every page keeps its state while another page is shown.
        let entries = std::array::from_fn(|i| {
            let (_, build) = ENTRIES[i];
            build(
                appearance.clone(),
                ENTRY_TAB_SPAN * (i as isize + 1),
                window,
                cx,
            )
        });
        Self {
            appearance,
            focus,
            controls: (2..19)
                .chain([41, 42, 43])
                .map(|i| focus_handle(i, cx))
                .collect(),
            menu,
            tabs,
            list,
            splitter,
            first_rem,
            message: match combo_result {
                Ok(_) => "모든 값은 견본이며 저장하지 않습니다".into(),
                Err(error) => error.to_string().into(),
            },
            inputs,
            input_labels: [
                "확정 값: 빈 값 / 조합: 없음".into(),
                "확정 값: 빈 값 / 조합: 없음".into(),
            ],
            areas,
            area_labels: std::array::from_fn(|_| "확정 값: 빈 값 / 조합: 없음".into()),
            area_actions: std::array::from_fn(|_| "보내기 0회 / 취소 0회 · 아직 사건 없음".into()),
            area_counts: [(0, 0); 2],
            area_controls: std::array::from_fn(|i| focus_handle(57 + i as isize, cx)),
            combo,
            combo_choice: None,
            scroll_example,
            pages,
            page: 0,
            page_focus: std::array::from_fn(|_| cx.focus_handle()),
            entries,
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let mut toolbar = div()
            .flex()
            .flex_wrap()
            .gap(px(metrics.space()))
            .child(self.menu.clone());
        for (i, mode) in [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark]
            .into_iter()
            .enumerate()
        {
            let appearance = self.appearance.clone();
            toolbar = toolbar.child(
                Button::new(
                    ("mode", i),
                    mode.label(),
                    &self.controls[i],
                    appearance.clone(),
                )
                .selected(self.appearance.read(cx).mode() == mode)
                .on_activate(move |_, cx| {
                    appearance.update(cx, |appearance, cx| appearance.set_mode(mode, cx))
                }),
            );
        }
        for (i, size) in [12, 14, 16, 18, 24].into_iter().enumerate() {
            let appearance = self.appearance.clone();
            toolbar = toolbar.child(
                Button::new(
                    ("size", i),
                    format!("UI {size}"),
                    &self.controls[i + 3],
                    appearance.clone(),
                )
                .selected(metrics.rem_pixels(1.) == size as f32)
                .on_activate(move |_, cx| {
                    if let Ok(size) = FontSize::new(size) {
                        appearance.update(cx, |appearance, cx| {
                            let content = appearance.snapshot().metrics.content_font();
                            appearance.set_fonts(size, content, cx)
                        });
                    }
                }),
            );
        }
        for (i, size) in [
            FontSize::MIN,
            FontSize::CONTENT_DEFAULT,
            FontSize::UI_DEFAULT,
            FontSize::MAX,
        ]
        .into_iter()
        .enumerate()
        {
            let appearance = self.appearance.clone();
            toolbar = toolbar.child(
                Button::new(
                    ("content-size", i),
                    format!("내용 {}", size.value()),
                    &self.controls[14 + i],
                    appearance.clone(),
                )
                .selected(metrics.content_font() == size)
                .on_activate(move |_, cx| {
                    appearance.update(cx, |appearance, cx| {
                        let ui = appearance.snapshot().metrics.ui_font();
                        appearance.set_fonts(ui, size, cx);
                    })
                }),
            );
        }
        let page = match self.page.checked_sub(1) {
            None => self.base_page(window, cx).into_any_element(),
            Some(entry) => self.entries[entry].clone().into_any_element(),
        };
        let pages = self.pages.clone();
        focus_scope("gallery", &self.focus, style)
            .size_full()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .p(px(metrics.padding()))
            .bg(style.theme.color(Token::Background))
            .child("위젯 키트 견본 — 사용자 확인 필요")
            .child(toolbar)
            .child(format!(
                "{} → {} / UI {}px / 내용 {}px · 쪽 띠로: Ctrl+Alt+P",
                self.appearance.read(cx).mode().label(),
                style.theme.name(),
                metrics.rem_pixels(1.),
                metrics.content_font_size()
            ))
            .child(self.pages.clone())
            .child(
                div()
                    .id("gallery-page")
                    .debug_selector(|| "gallery-page".into())
                    .key_context(PAGE_CONTEXT)
                    .track_focus(&self.page_focus[self.page])
                    .on_action(move |_: &FocusPageStrip, window, cx| {
                        window.focus(&pages.read(cx).focus_handle(), cx);
                    })
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(page),
            )
    }
}

impl Gallery {
    /// The page `기본`: the gallery of contract 3 as it was before the pages.
    fn base_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let total = (f32::from(window.viewport_size().width)
            - metrics.padding() * 2.
            - metrics.splitter_hit())
            / metrics.rem_pixels(1.);
        let extent = SplitExtent::new(total, self.first_rem.min(total - 8.).max(8.), 8., 8.);
        if let Ok(extent) = extent {
            self.splitter
                .update(cx, |splitter, cx| splitter.set_extent(extent, cx));
        }
        let mut list_tools = div().flex().flex_wrap().gap(px(metrics.space()));
        for (i, (label, index)) in [("처음", 0), ("가운데", 25_000), ("끝", 49_999)]
            .into_iter()
            .enumerate()
        {
            let list = self.list.clone();
            list_tools = list_tools.child(
                Button::new(
                    ("jump", i),
                    label,
                    &self.controls[i + 8],
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    list.update(cx, |list, cx| {
                        if list.count() > 0 {
                            let _ = list.select(index, cx);
                        }
                        window.focus(&list.focus_handle(cx), cx);
                    });
                }),
            );
        }
        let list = self.list.clone();
        list_tools = list_tools.child(
            Button::new(
                "empty",
                "빈 목록 / 5만",
                &self.controls[11],
                self.appearance.clone(),
            )
            .on_activate(move |_, cx| {
                list.update(cx, |list, cx| {
                    list.set_count(if list.count() == 0 { 50_000 } else { 0 }, cx)
                });
            }),
        );
        let mut examples = div()
            .id("examples")
            .debug_selector(|| "examples".into())
            .size_full()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(metrics.space()))
            .p(px(metrics.padding()));
        for i in 0..2 {
            examples = examples
                .child(self.inputs[i].clone())
                .child(TruncatedLabel::new(
                    ("input-value", i),
                    self.input_labels[i].clone(),
                    self.appearance.clone(),
                ));
        }
        examples = examples
            .child(self.inputs[2].clone())
            .child("한글 IME: Tab·클릭 이동 / 다른 창 복귀의 중복 여부는 사용자 확인 필요");
        for (i, label) in ["긴 예시 값 (1만 글자)", "입력 비우기"]
            .into_iter()
            .enumerate()
        {
            let inputs = self.inputs.clone();
            examples = examples.child(
                Button::new(
                    ("input-example", i),
                    label,
                    &self.controls[18 + i],
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    let value = if i == 0 {
                        "한글abc".repeat(2000)
                    } else {
                        String::new()
                    };
                    for input in inputs.iter().take(2) {
                        input.update(cx, |input, cx| {
                            let _ = input.set_value(&value, window, cx);
                        });
                    }
                }),
            );
        }
        examples = examples
            .child("여러 줄 입력 · 최소 4줄 / 최대 12줄 뒤 세로 스크롤 · 보내기 뒤에도 값 유지");
        for (i, label) in ["여러 줄 A (UI 글꼴)", "여러 줄 B (내용 글꼴)"]
            .into_iter()
            .enumerate()
        {
            examples = examples
                .child(label)
                .child(self.areas[i].clone())
                .child(TruncatedLabel::new(
                    ("area-value", i),
                    self.area_labels[i].clone(),
                    self.appearance.clone(),
                ))
                .child(TruncatedLabel::new(
                    ("area-action", i),
                    self.area_actions[i].clone(),
                    self.appearance.clone(),
                ));
        }
        examples = examples.child(
            "확정 값의 줄바꿈은 \\n, CR은 \\r로 표시합니다. 긴 기록의 전체 값은 툴팁으로 확인하세요.",
        );
        for (i, label) in [
            "여러 줄 견본 넣기",
            "여러 줄 비우기",
            "여러 줄 활성 / 비활성",
        ]
        .into_iter()
        .enumerate()
        {
            let areas = self.areas.clone();
            examples = examples.child(
                Button::new(
                    ("area-example", i),
                    label,
                    &self.area_controls[i],
                    self.appearance.clone(),
                )
                .on_activate(move |window, cx| {
                    let value = if i == 0 {
                        "한글 abc A😀한Z\r\n".repeat(16)
                    } else {
                        String::new()
                    };
                    for area in &areas {
                        area.update(cx, |area, cx| {
                            if i == 2 {
                                area.set_disabled(!area.is_disabled(), window, cx);
                            } else {
                                let _ = area.set_value(&value, window, cx);
                            }
                        });
                    }
                }),
            );
        }
        for (icon, tone, text) in [
            (Icon::Error, StatusTone::Error, "오류 견본"),
            (Icon::Warning, StatusTone::Warning, "주의 견본"),
            (Icon::Success, StatusTone::Success, "성공 견본"),
            (Icon::Info, StatusTone::Info, "정보 견본"),
        ] {
            if let Ok(label) = StatusLabel::new(text, icon, tone, self.appearance.clone()) {
                examples = examples.child(label);
            }
        }
        let owner = cx.weak_entity();
        examples = examples
            .child(
                Button::new(
                    "info-icon",
                    "아이콘 버튼 설명",
                    &self.controls[12],
                    self.appearance.clone(),
                )
                .icon_only(Icon::Info)
                .on_activate(move |_, cx| {
                    let _ = owner.update(cx, |this, cx| {
                        this.message = "아이콘 버튼 선택".into();
                        cx.notify();
                    });
                }),
            )
            .child(
                Button::new(
                    "disabled",
                    "비활성 견본",
                    &self.controls[13],
                    self.appearance.clone(),
                )
                .disabled(true),
            )
            .child(TruncatedLabel::new(
                "mixed",
                "한글 각 English 혼합된 매우 긴 이름 — 전체 이름은 툴팁에서 보입니다",
                self.appearance.clone(),
            ))
            .child("과일 콤보박스 · 200개 견본 (포도는 선택 불가)")
            .child(self.combo.clone())
            .child("↑↓·PageUp/Down: 후보 강조 · Enter: 강조 후보 / 입력 그대로 확정 · Esc: 닫기")
            .child(
                "창 높이를 줄이거나 이 영역을 넘겨 아래 공간이 적을 때 위로 열리는지 확인하세요.",
            )
            .child("일반 영역의 세로·가로 막대 — 내용을 클릭한 뒤 방향키·PageUp/Down·Home/End")
            .child(
                div()
                    .h(px(metrics.rem_pixels(9.)))
                    .flex_shrink_0()
                    .child(self.scroll_example.clone()),
            )
            .child(
                "분할선: 끌기 또는 방향키. 목록: 위·아래·PageUp/Down·Home·End. 탭: 좌·우·Home·End.",
            )
            .child(self.message.clone());
        let mut body = div().flex().flex_1().min_h_0().w_full();
        if total < 16. {
            restore_hidden_focus(
                &self.list.read(cx).focus_handle(cx),
                &self.focus,
                window,
                cx,
            );
            restore_hidden_focus(
                &self.splitter.read(cx).focus_handle(cx),
                &self.focus,
                window,
                cx,
            );
            for handle in &self.controls[8..14] {
                restore_hidden_focus(handle, &self.focus, window, cx);
            }
            for input in &self.inputs {
                restore_hidden_focus(&input.read(cx).focus_handle(cx), &self.focus, window, cx);
            }
            for area in &self.areas {
                restore_hidden_focus(&area.read(cx).focus_handle(cx), &self.focus, window, cx);
            }
            for handle in &self.area_controls {
                restore_hidden_focus(handle, &self.focus, window, cx);
            }
            restore_hidden_focus(
                &self.combo.read(cx).focus_handle(cx),
                &self.focus,
                window,
                cx,
            );
            let scroll_focus = self.scroll_example.read(cx).focus.clone();
            restore_hidden_focus(&scroll_focus, &self.focus, window, cx);
            for handle in &self.controls[18..20] {
                restore_hidden_focus(handle, &self.focus, window, cx);
            }
            body = body.child("공간 부족: 창을 넓혀 주세요");
        } else {
            let first = self.splitter.read(cx).extent().first_rem();
            body = body
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .w(px(metrics.rem_pixels(first)))
                        .min_h_0()
                        .bg(style.theme.color(Token::PanelBackground))
                        .child(list_tools)
                        .child(div().flex_1().min_h_0().child(self.list.clone())),
                )
                .child(self.splitter.clone())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .bg(style.theme.color(Token::EditorBackground))
                        .child(examples),
                );
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap(px(metrics.space()))
            .child(self.tabs.clone())
            .child(body)
    }
}

fn main() -> ExitCode {
    let extent = match SplitExtent::new(60., 28., 8., 8.) {
        Ok(extent) => extent,
        Err(error) => {
            eprintln!("gallery: {error}");
            return ExitCode::FAILURE;
        }
    };
    let failed = Rc::new(Cell::new(false));
    let failure = failed.clone();
    gpui_platform::application().run(move |cx| {
        if let Err(error) = hbs_ui::install_fonts(cx) {
            eprintln!("gallery: {}", error.message_in(PAGE_LANGUAGE));
            failure.set(true);
            cx.quit();
            return;
        }
        bind_gallery_keys(cx);
        if let Err(error) = install_text_input_keymap(cx) {
            eprintln!("gallery: {error}");
            failure.set(true);
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let opened = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1120.), px(760.)),
                    cx,
                ))),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("위젯 키트 견본");
                cx.new(|cx| Gallery::new(extent, window, cx))
            },
        );
        if let Err(error) = opened {
            eprintln!("gallery: {error:#}");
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
// These are in-memory layout assertions, not native window operations.
#[allow(
    clippy::unwrap_used,
    reason = "test setup and assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::{FontSize, Gallery, SplitExtent};
    use gpui::{Focusable, TestAppContext, VisualTestContext, px, size};

    #[gpui::test]
    fn gallery_records_multiline_events_values_and_recovers_area_focus(cx: &mut TestAppContext) {
        cx.update(|cx| super::install_text_input_keymap(cx).unwrap());
        let extent = SplitExtent::new(60., 28., 8., 8.).unwrap();
        let window = cx.open_window(size(px(1120.), px(760.)), |window, cx| {
            Gallery::new(extent, window, cx)
        });
        let view = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        for i in 0..2 {
            // The widget's keyboard/IME pipeline has its own fixture. Here the
            // public events exercise the gallery's recording subscription.
            cx.update(|window, cx| {
                let area = view.read(cx).areas[i].clone();
                area.update(cx, |area, cx| {
                    area.set_value("한\r\n글\rA😀한Z", window, cx).unwrap();
                    cx.emit(super::TextAreaEvent::Submitted(area.value().into()));
                    cx.emit(super::TextAreaEvent::Cancelled);
                });
            });
            cx.run_until_parked();
            cx.update(|_, cx| {
                let gallery = view.read(cx);
                assert_eq!(gallery.area_counts[i], (1, 1));
                assert!(gallery.area_actions[i].contains("보내기 1회 / 취소 1회"));
                assert!(gallery.area_actions[i].contains("한\\n글\\nA😀한Z"));
                assert!(gallery.area_labels[i].contains("LF 2, CR 0"));
                assert!(gallery.area_labels[i].contains("한\\n글\\nA😀한Z"));
                assert_eq!(gallery.areas[i].read(cx).value(), "한\n글\nA😀한Z");
            });
            cx.simulate_resize(size(px(1120.), px(760.)));
            cx.run_until_parked();
            cx.update(|window, cx| {
                window.draw(cx).clear(cx);
                let focus = view.read(cx).areas[i].read(cx).focus_handle(cx);
                window.focus(&focus, cx);
                assert!(focus.is_focused(window));
            });
            // At the default UI16, 300 DIP still fits the 16rem body. This
            // width crosses the actual hide threshold for the current font.
            cx.simulate_resize(size(px(240.), px(760.)));
            cx.run_until_parked();
            cx.update(|window, cx| window.draw(cx).clear(cx));
            cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
        }
    }

    #[gpui::test]
    fn gallery_keeps_list_bounded_at_font_extremes_and_recovers_hidden_focus(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| super::install_text_input_keymap(cx).unwrap());
        let extent = SplitExtent::new(60., 28., 8., 8.).unwrap();
        let window = cx.open_window(size(px(1120.), px(760.)), |window, cx| {
            Gallery::new(extent, window, cx)
        });
        let view = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        for (ui, content) in [
            (FontSize::MIN, FontSize::MAX),
            (FontSize::MAX, FontSize::MIN),
        ] {
            cx.update(|_, cx| {
                let appearance = view.read(cx).appearance.clone();
                appearance.update(cx, |appearance, cx| appearance.set_fonts(ui, content, cx));
            });
            cx.run_until_parked();
            cx.update(|window, cx| window.draw(cx).clear(cx));
            cx.update(|_, cx| {
                let frame = view.read(cx).list.read(cx).frame();
                assert!(frame.viewport.unwrap().size.height > px(0.));
                assert!(frame.constructed < 80);
                assert!(!frame.painted.is_empty());
            });
            let examples = cx.debug_bounds("examples").unwrap();
            assert!(examples.size.height > px(0.));
            assert!(examples.bottom() <= px(760.));
        }
        cx.update(|window, cx| {
            let focus = view.read(cx).list.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
        });
        cx.simulate_resize(size(px(300.), px(760.)));
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
        cx.simulate_keystrokes("tab");
        cx.update(|window, cx| {
            assert!(
                view.read(cx)
                    .menu
                    .read(cx)
                    .focus_handle()
                    .is_focused(window)
            )
        });
        for target in 0..6 {
            cx.simulate_resize(size(px(1120.), px(760.)));
            cx.run_until_parked();
            cx.update(|window, cx| {
                window.draw(cx).clear(cx);
                let gallery = view.read(cx);
                let focus = if target < 3 {
                    gallery.inputs[target].read(cx).focus_handle(cx)
                } else if target < 5 {
                    gallery.controls[18 + target - 3].clone()
                } else {
                    gallery.combo.read(cx).focus_handle(cx)
                };
                window.focus(&focus, cx);
            });
            cx.simulate_resize(size(px(300.), px(760.)));
            cx.run_until_parked();
            cx.update(|window, cx| window.draw(cx).clear(cx));
            cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
        }
    }
}

#[cfg(test)]
// The pages of S1-CG plan 1.4. In-memory frames only; no native window is opened. The
// event tests of an entry live in that entry's own file.
#[allow(
    clippy::unwrap_used,
    reason = "test setup and assertions unwrap on purpose: a value that is not there fails the test"
)]
mod page_tests {
    use super::{FontSize, Gallery, PAGE_COUNT, PAGE_STRIP_KEY, SplitExtent, ThemeMode};
    use gpui::{
        Entity, EntityInputHandler, Focusable, TestAppContext, VisualTestContext, px, size,
    };

    fn open(cx: &mut TestAppContext) -> (Entity<Gallery>, VisualTestContext) {
        cx.update(|cx| {
            super::bind_gallery_keys(cx);
            super::install_text_input_keymap(cx).unwrap();
        });
        let extent = SplitExtent::new(60., 28., 8., 8.).unwrap();
        let window = cx.open_window(size(px(1120.), px(760.)), |window, cx| {
            Gallery::new(extent, window, cx)
        });
        let view = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, _| window.activate_window());
        draw(&mut cx);
        (view, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }

    fn show(view: &Entity<Gallery>, page: usize, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            let pages = view.read(cx).pages.clone();
            pages
                .update(cx, |pages, cx| pages.select(page, window, cx))
                .unwrap();
        });
        draw(cx);
    }

    fn strip_focused(view: &Entity<Gallery>, cx: &mut VisualTestContext) -> bool {
        cx.update(|window, cx| {
            view.read(cx)
                .pages
                .read(cx)
                .focus_handle()
                .is_focused(window)
        })
    }

    #[gpui::test]
    fn every_page_draws_inside_the_window_at_three_font_sizes_in_both_themes(
        cx: &mut TestAppContext,
    ) {
        let (view, mut cx) = open(cx);
        for page in 0..PAGE_COUNT {
            show(&view, page, &mut cx);
            for (mode, theme) in [
                (ThemeMode::Light, "One Light"),
                (ThemeMode::Dark, "One Dark"),
            ] {
                for font in [12, 16, 24] {
                    cx.update(|_, cx| {
                        let appearance = view.read(cx).appearance.clone();
                        appearance.update(cx, |appearance, cx| {
                            let font = FontSize::new(font).unwrap();
                            appearance.set_mode(mode, cx);
                            appearance.set_fonts(font, font, cx);
                        });
                    });
                    draw(&mut cx);
                    draw(&mut cx);
                    let at = format!("page {page}, {theme}, font {font}");
                    let (shown, selected, visible, style) = cx.update(|_, cx| {
                        let gallery = view.read(cx);
                        let pages = gallery.pages.read(cx);
                        (
                            gallery.page,
                            pages.selected(),
                            pages.visible_range(),
                            gallery.appearance.read(cx).snapshot(),
                        )
                    });
                    assert_eq!(shown, page, "{at}");
                    assert_eq!(selected, Some(page), "{at}");
                    assert!(visible.contains(&page), "{at}: strip shows {visible:?}");
                    assert_eq!(style.theme.name(), theme, "{at}");
                    assert_eq!(style.metrics.rem_pixels(1.), font as f32, "{at}");
                    assert_eq!(style.metrics.content_font_size(), font as f32, "{at}");
                    let area = cx.debug_bounds("gallery-page").unwrap();
                    assert!(
                        area.size.width > px(0.) && area.size.height > px(0.),
                        "{at}: {area:?}"
                    );
                    assert!(
                        area.right() <= px(1120.) && area.bottom() <= px(760.),
                        "{at}: {area:?}"
                    );
                    // Only the page shown is drawn: the contract-3 examples belong to `기본`.
                    assert_eq!(cx.debug_bounds("examples").is_some(), page == 0, "{at}");
                }
            }
        }
    }

    #[gpui::test]
    fn the_page_key_returns_focus_to_the_page_strip_from_every_page(cx: &mut TestAppContext) {
        let (view, mut cx) = open(cx);
        for page in 0..PAGE_COUNT {
            show(&view, page, &mut cx);
            cx.update(|window, cx| {
                let focus = view.read(cx).page_focus[page].clone();
                window.focus(&focus, cx);
            });
            draw(&mut cx);
            assert!(!strip_focused(&view, &mut cx), "page {page}");
            cx.simulate_keystrokes(PAGE_STRIP_KEY);
            draw(&mut cx);
            assert!(strip_focused(&view, &mut cx), "page {page}");
        }
        // From inside a kit input of the base page the key still reaches the gallery,
        // because the kit protects only its editing keys outside a composition.
        show(&view, 0, &mut cx);
        let input = cx.update(|_, cx| view.read(cx).inputs[0].clone());
        cx.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
        draw(&mut cx);
        cx.simulate_keystrokes(PAGE_STRIP_KEY);
        draw(&mut cx);
        assert!(strip_focused(&view, &mut cx));
        // During a composition the kit's protection blocks every application key, this
        // one included, so focus stays in the input.
        cx.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
        draw(&mut cx);
        cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "ㅎ", Some(1..1), window, cx)
            })
        });
        cx.simulate_keystrokes(PAGE_STRIP_KEY);
        draw(&mut cx);
        assert!(!strip_focused(&view, &mut cx));
        cx.update(|window, cx| {
            assert!(input.read(cx).focus_handle(cx).is_focused(window));
            assert_eq!(input.read(cx).composition(), Some("ㅎ"));
        });
    }

    #[gpui::test]
    fn changing_the_page_moves_focus_out_of_the_page_that_is_hidden(cx: &mut TestAppContext) {
        let (view, mut cx) = open(cx);
        let list = cx.update(|_, cx| view.read(cx).list.clone());
        cx.update(|window, cx| window.focus(&list.read(cx).focus_handle(cx), cx));
        draw(&mut cx);
        // A caller that changes the page without the strip's own focus (`select` focuses
        // the strip; this test takes focus back into the page first).
        cx.update(|window, cx| {
            let pages = view.read(cx).pages.clone();
            pages
                .update(cx, |pages, cx| pages.select(1, window, cx))
                .unwrap();
            window.focus(&list.read(cx).focus_handle(cx), cx);
        });
        draw(&mut cx);
        assert_eq!(cx.update(|_, cx| view.read(cx).page), 1);
        cx.update(|window, cx| {
            assert!(!list.read(cx).focus_handle(cx).is_focused(window));
        });
        assert!(strip_focused(&view, &mut cx));
    }
}

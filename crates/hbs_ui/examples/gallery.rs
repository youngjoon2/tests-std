// Window startup/shutdown adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/{hello_world,on_window_close_quit}.rs (Apache-2.0).
// See ../NOTICE.md. This example is built by developers and opened only by users.
#![cfg_attr(windows, windows_subsystem = "windows")]

use gpui::{prelude::*, *};
use hbs_ui::{
    Button, InputTextStyle, StatusLabel, StatusTone, TextInput, TextInputEvent, TruncatedLabel,
    UiAppearance, focus_handle, focus_scope,
    icons::Icon,
    install_text_input_keymap,
    list::VirtualList,
    menu::{Menu, MenuEntry, MenuSelected},
    metrics::FontSize,
    restore_hidden_focus,
    split::{SplitAxis, SplitChanged, SplitExtent, Splitter},
    tabs::TabBar,
    theme::{ThemeMode, Token},
};
use std::{cell::Cell, process::ExitCode, rc::Rc};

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
            VirtualList::new(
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
            )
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
                    TextInputEvent::Rejected(error) => error.to_string().into(),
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
            message: "모든 값은 견본이며 저장하지 않습니다".into(),
            inputs,
            input_labels: [
                "확정 값: 빈 값 / 조합: 없음".into(),
                "확정 값: 빈 값 / 조합: 없음".into(),
            ],
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let total = (f32::from(window.viewport_size().width)
            - metrics.padding() * 2.
            - metrics.splitter_hit())
            / metrics.ui_font_size();
        let extent = SplitExtent::new(total, self.first_rem.min(total - 8.).max(8.), 8., 8.);
        if let Ok(extent) = extent {
            self.splitter
                .update(cx, |splitter, cx| splitter.set_extent(extent, cx));
        }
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
                .selected(metrics.ui_font_size() == size as f32)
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
            .child("분할선: 끌기 또는 방향키. 목록: 위·아래·Home·End. 탭: 좌·우·Home·End.")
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
                "{} → {} / UI {}px / 내용 {}px",
                self.appearance.read(cx).mode().label(),
                style.theme.name(),
                metrics.ui_font_size(),
                metrics.content_font_size()
            ))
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
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{FontSize, Gallery, SplitExtent};
    use gpui::{Focusable, TestAppContext, VisualTestContext, px, size};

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
        for target in 0..5 {
            cx.simulate_resize(size(px(1120.), px(760.)));
            cx.run_until_parked();
            cx.update(|window, cx| {
                window.draw(cx).clear(cx);
                let gallery = view.read(cx);
                let focus = if target < 3 {
                    gallery.inputs[target].read(cx).focus_handle(cx)
                } else {
                    gallery.controls[18 + target - 3].clone()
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

//! The probe of S2-CG plan 9 check 3 (`hbstudio.md` 49.18): can a second window be opened and
//! driven in `TestAppContext` beside the main window? The answer decides OD-17: (a) the
//! settings screen is a second window, else (b) a tab.
//!
//! The probe builds what the assembly builds, from public parts only: the main window with a
//! shell over the fixed keymaps and the kit's protection, opened with the prepared layout's
//! window options; then, from an update of the application as a command would, a second
//! window with its own appearance and a kit text input as its root (the settings view's root
//! is a stage stub until S2-G6, so the probe does not use it).

use gpui::{
    AppContext, Bounds, Focusable, Point, TestAppContext, WindowBounds, WindowOptions, px, size,
};
use hbs_shell::{PreparedLayout, Rect, Registry, Shell, ShellOverlay};
use hbs_ui::{InputTextStyle, TextInput, TextInputEvent, UiAppearance};

use crate::support::{WindowDriver, record};

/// The one display the main window's layout is prepared for.
const DISPLAY: Rect = Rect::new(0., 0., 1920., 1080.);

/// Check 3: yes. Catches a test platform (or a gpui pin) on which a second window cannot be
/// opened from the application, does not get its own focus, its typed text and its keys, lets
/// a key typed in one window act in the other, or cannot be closed by the app while the main
/// window stays.
#[gpui::test]
fn probe_check_3_a_second_window_opens_and_is_driven_beside_the_main_window(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        // The app's keys as the assembly's start registers them (contract change KEY-C).
        let keys = hbstudio::key_catalog().unwrap();
        let table = std::sync::Arc::new(hbs_keymap::effective(&keys.catalog, None));
        let registration = keys.registration(table, cx).unwrap();
        assert_eq!(
            hbstudio::apply_registration(cx, &registration, None),
            hbstudio::KeysApplied::Applied
        );
    });
    let prepared = PreparedLayout::prepare(None, &[DISPLAY]).unwrap();
    let options = prepared.window_options();
    let main = cx
        .update(|cx| {
            cx.open_window(options, |window, cx| {
                let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
                cx.new(|cx| Shell::new(Registry::default(), appearance, prepared, window, cx))
            })
        })
        .unwrap();
    let shell = main.root(cx).unwrap();
    let mut main_window = WindowDriver::new(main.into(), cx);
    main_window.draw();

    let second_options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: Point::new(px(80.), px(60.)),
            size: size(px(900.), px(640.)),
        })),
        ..Default::default()
    };
    let second = cx
        .update(|cx| {
            cx.open_window(second_options, |window, cx| {
                let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
                cx.new(|cx| TextInput::new(appearance, InputTextStyle::Ui, 0, window, cx))
            })
        })
        .unwrap();
    let input = second.root(cx).unwrap();
    assert_eq!(cx.windows().len(), 2);
    assert_ne!(main.window_id(), second.window_id());

    // The second window takes focus, typed text and its own keys.
    let mut second_window = WindowDriver::new(second.into(), cx);
    second_window.draw();
    let handle = second_window.update(|_, cx| input.focus_handle(cx));
    second_window.focus(&handle);
    assert!(second_window.is_focused(&handle));
    let events = record::<TextInput, TextInputEvent>(cx, &input);
    second_window.keys("a b c");
    assert_eq!(
        second_window.update(|_, cx| input.read(cx).value().to_owned()),
        "abc"
    );
    assert_eq!(events.take().len(), 3);

    // A shell key typed in the second window does not reach the main window's shell.
    second_window.keys("ctrl-shift-p");
    assert_eq!(main_window.update(|_, cx| shell.read(cx).overlay()), None);
    assert_eq!(
        second_window.update(|_, cx| input.read(cx).value().to_owned()),
        "abc"
    );

    // The main window is still driven: the same key opens its palette there, and text typed
    // there does not reach the second window's input.
    main_window.update(|window, _| window.activate_window());
    main_window.draw();
    main_window.keys("ctrl-shift-p");
    assert_eq!(
        main_window.update(|_, cx| shell.read(cx).overlay()),
        Some(ShellOverlay::Palette)
    );
    main_window.keys("x");
    assert_eq!(
        second_window.update(|_, cx| input.read(cx).value().to_owned()),
        "abc"
    );
    main_window.keys("escape");
    assert_eq!(main_window.update(|_, cx| shell.read(cx).overlay()), None);

    // One application: an entity of one window is read from the other window's context.
    main_window.update(|_, cx| assert_eq!(input.read(cx).value(), "abc"));

    // The app closes the second window; the main window and its shell stay.
    second_window.update(|window, _| window.remove_window());
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
    assert_eq!(cx.windows()[0].window_id(), main.window_id());
    main_window.draw();
    assert_eq!(main_window.update(|_, cx| shell.read(cx).overlay()), None);
    drop(events);
}

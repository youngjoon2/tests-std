//! Review I9 (ACC-7.25): what the run settings said at an event follows the window's language.
use super::draw;
use gpui::{Entity, TestAppContext, VisualTestContext};
use hbs_ui::UiAppearance;
use hbs_view_run::{RunSettingsView, create_run_settings};
use hbs_workspace::Target;
use std::{cell::RefCell, path::Path, rc::Rc, sync::Arc};

/// The detail of the image row that says why there is no image to choose.
fn image_reason(v: &mut VisualTestContext, view: &Entity<RunSettingsView>) -> Option<String> {
    v.update(|_, cx| view.read(cx).row_words())
        .into_iter()
        .find(|(title, _)| title == "Image" || title == "이미지")
        .and_then(|(_, detail)| detail)
}

/// Enter on the target row with no connected bench refuses the bench run and says so; the
/// first chosen DUT profile is a file that is not named as one, so its images are not known.
/// After the window's language changes both are said in the new language. Catches the
/// refusal kept as the text of the language of the moment it came, and the reason of the
/// images read once and reused in the old language (the cache of the declared images keyed
/// without the language).
#[gpui::test]
fn the_settings_say_a_refusal_and_the_image_reason_again_in_the_new_language(
    cx: &mut TestAppContext,
) {
    let look: Rc<RefCell<Option<Entity<UiAppearance>>>> = Rc::default();
    let kept = look.clone();
    let (mut v, view, services) = crate::support::open(cx, move |id, s, a, w, c| {
        *kept.borrow_mut() = Some(a.clone());
        create_run_settings(Some(id), s, a, 0, w, c)
    });
    let Some(look) = look.borrow_mut().take() else {
        panic!("the settings were made with a look");
    };
    let root = v.update(|_, cx| {
        let state = services.project().read(cx).state();
        match state.as_ref() {
            hbs_workspace::ProjectState::Ready(p) => p.root().to_path_buf(),
            _ => panic!("the scratch project is not ready"),
        }
    });
    let plain: Arc<Path> = Arc::from(root.join("plain.toml").as_path());
    v.update(|_, cx| {
        services.context().update(cx, |c, cx| {
            c.set(Some(plain.clone()), None, Some(Target::Simulation), cx)
        })
    });
    draw(&mut v);
    let shown = plain.display().to_string();
    assert_eq!(
        image_reason(&mut v, &view),
        Some(format!(
            "쓸 수 없음(DUT 프로필의 파일 이름이 아님 · {shown})"
        ))
    );
    // From the last row: pause on failure, debug, real speed, the image row, the target.
    let focus = v.update(|_, cx| gpui::Focusable::focus_handle(view.read(cx), cx));
    v.update(|w, cx| focus.focus(w, cx));
    v.simulate_keystrokes("end up up up up enter");
    draw(&mut v);
    let message = |v: &mut VisualTestContext| {
        v.update(|_, cx| view.read(cx).frame().message.map(|m| m.to_string()))
    };
    assert_eq!(
        message(&mut v).as_deref(),
        Some("쓸 수 없음(연결된 벤치 없음)")
    );
    v.update(|_, cx| look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx)));
    draw(&mut v);
    assert_eq!(
        message(&mut v).as_deref(),
        Some("Unavailable (No connected bench)")
    );
    assert_eq!(
        image_reason(&mut v, &view),
        Some(format!(
            "Unavailable (not the file name of a DUT profile · {shown})"
        ))
    );
}

//! The constructor, the frame record's kinds and the events (S2-CG plan 7.3, G-7).
//!
//! Only what stays true when package S2-G6 writes the view is tested here: a view built
//! outside a window's tree has an empty frame (nothing rendered it), the icons of the kinds
//! (G-3 copies), and the values of the surface.

use crate::support::SettingsHarness;
use gpui::{AppContext, TestAppContext};
use hbs_ui::icons::Icon;
use hbs_view_settings::{
    BannerKind, ItemLine, ItemLineKind, SettingsFrame, SettingsServices, SettingsView,
    SettingsViewEvent,
};
use std::collections::HashSet;

#[gpui::test]
fn a_view_that_no_render_drew_has_an_empty_frame(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    let services = SettingsServices {
        settings: h.settings.clone(),
    };
    let appearance = h.appearance.clone();
    // A second view over the same service, never put into a window's tree.
    let view =
        h.cx.update(|window, cx| cx.new(|cx| SettingsView::new(services, appearance, window, cx)));
    h.draw();
    let frame = h.cx.update(|_, cx| view.read(cx).frame(cx));
    assert_eq!(frame, SettingsFrame::default());
    assert!(frame.categories.is_empty() && frame.items.is_empty() && frame.banners.is_empty());
    assert_eq!(frame.unknown, None);
    h.finish();
}

#[test]
fn every_banner_and_line_kind_has_its_icon() {
    // The hand-written copy of the icons ([ours], `hbs_view_settings.md` "그리기").
    let banners = [
        (BannerKind::NotRead, Icon::Refresh),
        (BannerKind::FileNotUsable, Icon::Error),
        (BannerKind::ChangedOnDisk, Icon::Warning),
        (BannerKind::InvalidValues, Icon::Warning),
    ];
    for (kind, icon) in banners {
        assert_eq!(kind.icon(), icon, "{kind:?}");
    }
    let lines = [
        (ItemLineKind::Invalid, Icon::Warning),
        (ItemLineKind::DrawnWithDefault, Icon::Info),
        // Setting 11 (package AIC-S): its invalid value's line in the place of the default's,
        // and the line `AI 조작 · 승인 없이 진행(설정 11)` with the Warning icon
        // (`hbs_view_settings.md`; the words since package AIC-TGL).
        (ItemLineKind::TreatedAsOff, Icon::Info),
        (ItemLineKind::WithoutApproval, Icon::Warning),
        (ItemLineKind::Refused, Icon::Error),
        (ItemLineKind::Writing, Icon::Refresh),
        (ItemLineKind::NotStored, Icon::Error),
        (ItemLineKind::PathChecking, Icon::Refresh),
        (ItemLineKind::PathUnavailable, Icon::Warning),
        (ItemLineKind::NextAgent, Icon::Info),
    ];
    for (kind, icon) in lines {
        assert_eq!(kind.icon(), icon, "{kind:?}");
    }
    let kinds: HashSet<_> = lines.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(kinds.len(), 10);
}

#[test]
fn an_item_line_holds_its_kind_and_text() {
    let line = ItemLine::new(ItemLineKind::Writing, "저장 중");
    assert_eq!(line.kind, ItemLineKind::Writing);
    assert_eq!(line.text.as_ref(), "저장 중");
    assert_eq!(line.clone(), line);
    assert_ne!(line, ItemLine::new(ItemLineKind::NotStored, "저장 중"));
}

#[test]
fn the_events_are_plain_values() {
    let events: HashSet<_> = [
        SettingsViewEvent::CloseRequested,
        SettingsViewEvent::OpenFileRequested,
        SettingsViewEvent::CloseRequested,
        // Package S2-RF-G: the kit's refusal and failed paint, each with its text.
        SettingsViewEvent::FieldRejected(["a".into(), "설정 찾기: 줄바꿈은 넣을 수 없음".into()]),
        SettingsViewEvent::RenderFailed(["a".into(), "설정 찾기: 줄바꿈은 넣을 수 없음".into()]),
        SettingsViewEvent::FieldRejected(["b".into(), "테마 모드: 줄바꿈은 넣을 수 없음".into()]),
        SettingsViewEvent::FieldRejected(["a".into(), "설정 찾기: 줄바꿈은 넣을 수 없음".into()]),
    ]
    .into_iter()
    .collect();
    assert_eq!(events.len(), 5);
}

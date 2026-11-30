//! Package FX-UI1b: the bench layer names the profile it checked (GEN-R-7), a file whose
//! findings were made from saved bytes says so (FR-UXA-43), and a message of several lines is
//! read whole (FR-UXA-32).

use super::frame;
use crate::support::Harness;
use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch};
use hbs_view_problems::{ProblemsServices, ProblemsView, create_problems};
use hbs_workspace::{EditMerge, Target};
use std::path::Path;
use std::sync::Arc;

fn open_with_profile(
    cx: &mut TestAppContext,
) -> (Harness<ProblemsView>, gpui::Entity<hbs_ui::UiAppearance>) {
    let mut appearance = None;
    let h = Harness::open(
        cx,
        &["tests/boot.hbt", "duts/ecu_a.dut.toml"],
        |_, s, a, w, c| {
            appearance = Some(a.clone());
            create_problems(
                ProblemsServices::new(s.documents, s.navigator, s.analysis),
                a,
                0,
                w,
                c,
            )
        },
    );
    let Some(appearance) = appearance else {
        panic!("the problem view fixture did not receive the window appearance");
    };
    (h, appearance)
}

fn labels(h: &mut Harness<ProblemsView>) -> Vec<(Option<String>, Option<String>)> {
    frame(h)
        .painted
        .iter()
        .map(|r| {
            (
                r.label.as_deref().map(str::to_owned),
                r.detail.as_deref().map(str::to_owned),
            )
        })
        .collect()
}

/// Catches a bench layer summary that does not say which profile it is of, and a file whose
/// findings were made from the saved bytes of an open, edited profile shown as if current
/// (GEN-R-7, FR-UXA-43: before FX-UI1b the layer was `DUT 프로필과 벤치` alone and the file
/// row said nothing).
#[gpui::test]
fn the_bench_layer_names_its_profile_and_saved_bytes_are_said(cx: &mut TestAppContext) {
    let (mut h, _) = open_with_profile(cx);
    let profile_id = h.ids[1];
    let profile: Arc<Path> = h.update(|v, _, cx| {
        let snapshot = v.services().documents().read(cx).snapshot(profile_id);
        match snapshot {
            Some(snapshot) => snapshot.path.clone(),
            None => panic!("the profile document"),
        }
    });
    let context = h.services.context.clone();
    h.cx.update(|_, cx| {
        context.update(cx, |c, cx| {
            c.set(Some(profile.clone()), None, Some(Target::Simulation), cx)
        })
    });
    h.draw();
    let shown = labels(&mut h);
    assert!(
        shown.iter().any(|(label, _)| label
            .as_deref()
            .is_some_and(|l| l == "DUT 프로필과 벤치 · ecu_a.dut.toml · 0")),
        "{shown:?}"
    );
    // An unsaved edit of the profile: the test's findings are of its saved bytes.
    let documents = h.services.documents.clone();
    h.cx.update(|_, cx| {
        let Some(snapshot) = documents.read(cx).snapshot(profile_id) else {
            panic!("the profile document");
        };
        let end = snapshot.text.as_bytes().len();
        let edited = documents.update(cx, |d, cx| {
            d.edit(
                profile_id,
                snapshot.revision,
                &[Patch {
                    range: ByteRange { start: end, end },
                    text: "# unsaved\n".to_owned(),
                }],
                EditMerge::NewStep,
                cx,
            )
        });
        assert!(edited.is_ok(), "{edited:?}");
    });
    h.draw();
    let shown = labels(&mut h);
    assert!(
        shown
            .iter()
            .any(|(label, detail)| label.as_deref() == Some("tests/boot.hbt")
                && detail.as_deref() == Some("0 · 저장된 내용 기준: ecu_a.dut.toml")),
        "{shown:?}"
    );
}

/// Catches a finding whose message is cut to its first line, so that its second line is read
/// nowhere (FR-UXA-32), or a location rendered behind the message or at a fixed device width.
#[gpui::test]
fn a_message_of_two_lines_is_read_whole(cx: &mut TestAppContext) {
    let (mut h, appearance) = open_with_profile(cx);
    let id = h.ids[0];
    // The text with findings of the analysis fixture.
    let documents = h.services.documents.clone();
    h.cx.update(|_, cx| {
        let Some(snapshot) = documents.read(cx).snapshot(id) else {
            panic!("boot.hbt");
        };
        let replaced = documents.update(cx, |d, cx| {
            d.edit(
                id,
                snapshot.revision,
                &[Patch {
                    range: ByteRange {
                        start: 0,
                        end: snapshot.text.as_bytes().len(),
                    },
                    text: hbs_workspace::fixtures::ANALYSIS_TEXT.to_owned(),
                }],
                EditMerge::NewStep,
                cx,
            )
        });
        assert!(replaced.is_ok(), "{replaced:?}");
    });
    h.draw();
    let (analysis, now) = h.update(|v, _, cx| {
        let entity = v.services().analysis();
        let service = entity.read(cx);
        (service.snapshot(id), service.now(id))
    });
    let Some(analysis) = analysis else {
        panic!("the analysis of boot.hbt");
    };
    let mut changed = (*analysis).clone();
    let mut findings = changed.findings.to_vec();
    let Some(first) = findings
        .iter_mut()
        .find(|f| f.diagnostic.kind.0 == "window-not-attached")
    else {
        panic!("boot.hbt has a finding");
    };
    first.diagnostic.message = "첫째 줄\n둘째 줄".to_owned();
    first.diagnostic.translation = Some((
        hbs_schema::language::Language::English,
        "first line\nsecond line".into(),
    ));
    let start = hbs_workspace::fixtures::ANALYSIS_TEXT
        .find("within")
        .unwrap();
    first.diagnostic.range = ByteRange {
        start,
        end: start + "within".len(),
    };
    changed.findings = findings.into();
    let changed = Arc::new(changed);
    use gpui::{Modifiers, px};
    use hbs_ui::{UiLanguage::*, metrics::FontSize};
    for (lang, font, message, tooltip) in [
        (
            English,
            12,
            "first line / second line",
            "Warning · Text · window-not-attached · 5:3 · first line / second line · Current",
        ),
        (
            Korean,
            18,
            "첫째 줄 / 둘째 줄",
            "경고 · 텍스트 · window-not-attached · 5:3 · 첫째 줄 / 둘째 줄 · 현재",
        ),
    ] {
        h.cx.update(|_, cx| {
            appearance.update(cx, |a, cx| {
                a.set_language(lang, cx);
                a.set_fonts(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT, cx);
            })
        });
        h.draw();
        h.update(|v, w, c| v.set_analysis(id, Some(changed.clone()), now, w, c))
            .unwrap();
        h.draw();
        let painted = frame(&mut h).painted;
        super::assert_layer_alignment(&mut h, &painted);
        let row = painted
            .into_iter()
            .find(|r| r.label.as_deref() == Some(message))
            .unwrap();
        assert_eq!(row.detail.as_deref(), Some("5:3"));
        let mut bounds = |part| {
            h.cx.debug_bounds(Box::leak(
                format!("tree-{part}-{}", row.index).into_boxed_str(),
            ))
            .unwrap()
        };
        let place = bounds("detail");
        let body = bounds("label");
        assert!(
            (place.size.width - px(52. * font as f32 / 14.)).abs() <= px(1.),
            "{place:?}"
        );
        assert!(
            place.right() < body.left() && body.right() <= row.bounds.right(),
            "{place:?}, {body:?}"
        );
        for at in [place, body] {
            h.cx.simulate_mouse_move(at.center(), None, Modifiers::none());
            h.draw();
            h.cx.executor()
                .advance_clock(std::time::Duration::from_secs(1));
            h.draw();
            let selector = Box::leak(hbs_ui::text_selector(tooltip).into_boxed_str());
            assert!(h.cx.debug_bounds(selector).is_some(), "{tooltip}");
        }
    }
}

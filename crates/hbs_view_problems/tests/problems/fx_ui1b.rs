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

fn open_with_profile(cx: &mut TestAppContext) -> Harness<ProblemsView> {
    Harness::open(
        cx,
        &["tests/boot.hbt", "duts/ecu_a.dut.toml"],
        |_, s, a, w, c| {
            create_problems(
                ProblemsServices::new(s.documents, s.navigator, s.analysis),
                a,
                0,
                w,
                c,
            )
        },
    )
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
    let mut h = open_with_profile(cx);
    let (boot, profile_id) = (h.ids[0], h.ids[1]);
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
            .is_some_and(|l| l.starts_with("DUT 프로필과 벤치 · ecu_a.dut.toml: "))),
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
    let boot_path = h.update(|v, _, cx| {
        v.services()
            .documents()
            .read(cx)
            .snapshot(boot)
            .map(|s| s.path.display().to_string())
    });
    let shown = labels(&mut h);
    assert!(
        shown.iter().any(|(label, detail)| *label == boot_path
            && detail.as_deref() == Some("저장된 내용 기준: ecu_a.dut.toml")),
        "{shown:?}"
    );
}

/// Catches a finding whose message is cut to its first line, so that its second line is read
/// nowhere (FR-UXA-32): a message of two lines is the row's detail with both, joined by ` / `.
#[gpui::test]
fn a_message_of_two_lines_is_read_whole(cx: &mut TestAppContext) {
    let mut h = open_with_profile(cx);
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
    let Some(first) = findings.first_mut() else {
        panic!("boot.hbt has a finding");
    };
    first.diagnostic.message = "first line\nsecond line".to_owned();
    first.diagnostic.translation = None;
    changed.findings = findings.into();
    let changed = Arc::new(changed);
    h.update(|v, w, c| v.set_analysis(id, Some(changed), now, w, c))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.draw();
    let shown = labels(&mut h);
    assert!(
        shown.iter().any(|(label, detail)| {
            [label, detail].iter().any(|t| {
                t.as_deref()
                    .is_some_and(|t| t.contains("first line / second line"))
            })
        }),
        "{shown:?}"
    );
}

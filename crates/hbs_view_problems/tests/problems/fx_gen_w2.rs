//! Package FX-GEN-W2 (FX-DOC1 request 6b): a finding row names the DUT profile its data says it
//! was found against.

use super::frame;
use crate::support::Harness;
use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch};
use hbs_view_problems::{ProblemsServices, create_problems};
use hbs_workspace::{EditMerge, Target};
use std::path::Path;
use std::sync::Arc;

/// `tests/boot.hbt` checked against `ecu_a`, with `call dut.nothing` added under the test whose
/// `duts` line names `ecu_a` and `ecu_b`: the run's profile says it on the line with no profile
/// in the data, and the listed `ecu_b` says it with `Profile { ecu_b }`. The row of the second
/// names `DUT 프로필 ecu_b` after its place; the first does not. Catches: a row that shows no
/// profile of its data (the code before FX-GEN-W2), a profile named on a row whose data names
/// none.
#[gpui::test]
fn a_finding_of_a_listed_profile_names_it_on_its_row(cx: &mut TestAppContext) {
    let mut h = Harness::open(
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
    );
    let (boot, profile_id) = (h.ids[0], h.ids[1]);
    let documents = h.services.documents.clone();
    let profile: Arc<Path> =
        h.cx.update(|_, cx| match documents.read(cx).snapshot(profile_id) {
            Some(snapshot) => snapshot.path.clone(),
            None => panic!("the profile document"),
        });
    let context = h.services.context.clone();
    h.cx.update(|_, cx| {
        context.update(cx, |c, cx| {
            c.set(Some(profile.clone()), None, Some(Target::Simulation), cx)
        })
    });
    h.cx.update(|_, cx| {
        let Some(snapshot) = documents.read(cx).snapshot(boot) else {
            panic!("boot.hbt");
        };
        let line = "  duts ecu_a ecu_b\n";
        let Some(at) = snapshot.text.as_str().find(line) else {
            panic!("the duts line of boot.hbt");
        };
        let end = at + line.len();
        let edited = documents.update(cx, |d, cx| {
            d.edit(
                boot,
                snapshot.revision,
                &[Patch {
                    range: ByteRange { start: end, end },
                    text: "  call dut.nothing\n".to_owned(),
                }],
                EditMerge::NewStep,
                cx,
            )
        });
        assert!(edited.is_ok(), "{edited:?}");
    });
    h.draw();
    let rows: Vec<String> = frame(&mut h)
        .painted
        .iter()
        .filter(|row| {
            row.detail
                .as_deref()
                .is_some_and(|place| place.starts_with("20:"))
        })
        .filter_map(|row| row.label.as_deref().map(str::to_owned))
        .collect();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(
        rows.iter()
            .filter(|label| label.ends_with(" · DUT 프로필 ecu_b"))
            .count(),
        1,
        "{rows:?}"
    );
    assert!(
        rows.iter().all(|label| !label.contains("DUT 프로필 ecu_a")),
        "{rows:?}"
    );
}

//! A build whose registry problems changed while its content and project file did not
//! publishes a new value with a new generation (S2-CG decisions 28 item 1, the contract change
//! of package S2-G11 to `hbs_workspace.md` 27.30 item 6): a pack's manifest broken in a new way
//! shows its new problem.

use gpui::TestAppContext;
use hbs_catalog::{PackPlace, PartProblem, RegistryProblem};
use hbs_workspace::{RegistryReady, RegistryState, excerpt};

use super::{open, open_folder, save};
use crate::support::{Scratch, Services, example_project, product_place};

/// The registry the supply published; it must be ready.
fn ready(services: &Services, cx: &mut TestAppContext) -> RegistryReady {
    let state = services
        .registries
        .read_with(cx, |registries, _| registries.state());
    match &*state {
        RegistryState::Ready(ready) => ready.clone(),
        other => panic!("not ready: {other:?}"),
    }
}

/// The line of the excerpt of the `NotToml` problem of the pack folder `broken` of the project
/// place, with the manifest's text the problem carries.
fn broken(ready: &RegistryReady) -> (Option<usize>, String) {
    let problem = ready
        .snapshot()
        .registry
        .problems()
        .iter()
        .find_map(|problem| match problem {
            RegistryProblem::Pack {
                place: PackPlace::Project,
                folder,
                problem,
            } if folder == "broken" => Some(problem),
            _ => None,
        });
    let Some(PartProblem::NotToml {
        range: Some(range),
        text,
        ..
    }) = problem
    else {
        panic!(
            "the broken pack's problem: {:?}",
            ready.snapshot().registry.problems()
        );
    };
    let line = excerpt(text.as_bytes(), *range).map(|shown| shown.line);
    (line, text.clone())
}

/// A pack that is left out because its manifest is no TOML, saved broken in another way: the
/// selected packs and the pins are the same, so the content digest is; the problems are not, so
/// the build is a new value with the next generation, and its problem is the new one.
#[gpui::test]
fn a_build_whose_problems_changed_is_a_new_value(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-problems");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let manifest = scratch.write(
        &["example", ".hbstudio", "packs", "broken", "pack.toml"],
        b"id = \"broken\"\nversion = \n",
    );
    assert!(manifest.starts_with(&example));
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let before = ready(&services, cx);
    assert_eq!(
        broken(&before),
        (Some(2), "id = \"broken\"\nversion = \n".to_owned())
    );
    let id = open(&services, &manifest, cx);
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    let Some(snapshot) = snapshot else {
        panic!("the manifest is open");
    };
    let edited = services.documents.update(cx, |documents, cx| {
        documents.edit(
            id,
            snapshot.revision,
            &[hbs_text::Patch {
                range: hbs_text::ByteRange { start: 0, end: 0 },
                text: "[\n".to_owned(),
            }],
            hbs_workspace::EditMerge::NewStep,
            cx,
        )
    });
    assert!(edited.is_ok(), "{edited:?}");
    save(&services, id, cx);
    let after = ready(&services, cx);
    assert_eq!(
        broken(&after),
        (Some(1), "[\nid = \"broken\"\nversion = \n".to_owned())
    );
    assert_eq!(after.snapshot().content, before.snapshot().content);
    assert_eq!(after.project_file(), before.project_file());
    assert_eq!(
        after.snapshot().generation.0,
        before.snapshot().generation.0 + 1
    );
    scratch.finish();
}

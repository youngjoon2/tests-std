//! The fixture `product_place` (S2-C plan W-5): the folder `fixtures/s2/packs` of the
//! repository that holds this crate, as an absolute path, until the cutover package S2-CX.

use std::path::Path;

use hbs_files::fixtures::product_place;

#[test]
fn the_product_place_is_the_staged_folder_of_this_repository() {
    let place = product_place();
    // Not a path relative to the folder the test runs in.
    assert!(place.is_absolute(), "{}", place.display());
    assert!(
        place.ends_with(Path::new("fixtures").join("s2").join("packs")),
        "{}",
        place.display()
    );
    // The folder above it is the stage-2 fixture folder of the repository that holds this
    // crate: it has the digest file of the test corpus, and the repository has this manifest.
    let Some(stage_2) = place.parent() else {
        panic!("{} has no parent", place.display());
    };
    assert!(stage_2.join("digests").join("tests.txt").is_file());
    let Some(repository) = stage_2.parent().and_then(Path::parent) else {
        panic!("{} has no repository above it", place.display());
    };
    assert!(
        repository
            .join("crates")
            .join("hbs_files")
            .join("Cargo.toml")
            .is_file()
    );
}

#[test]
fn the_product_place_is_the_same_on_every_call() {
    assert_eq!(product_place(), product_place());
}

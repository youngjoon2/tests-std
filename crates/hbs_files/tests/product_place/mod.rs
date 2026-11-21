//! The fixture `product_place` (S2-C plan W-5): the folder `packs` of the repository that
//! holds this crate, as an absolute path (from the cutover package S2-CX on).

use hbs_files::fixtures::product_place;

#[test]
fn the_product_place_is_the_packs_folder_of_this_repository() {
    let place = product_place();
    // Not a path relative to the folder the test runs in.
    assert!(place.is_absolute(), "{}", place.display());
    assert!(place.ends_with("packs"), "{}", place.display());
    // The folder above it is the repository that holds this crate: it has this manifest.
    let Some(repository) = place.parent() else {
        panic!("{} has no parent", place.display());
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

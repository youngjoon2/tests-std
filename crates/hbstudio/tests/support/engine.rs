//! A scratch install of the real engine and example, for the windowless end-to-end scenario.
use super::ScratchApp;
use hbs_workspace::{PackPlaceInputs, StoreRoot};
use hbstudio::{AppInputs, EnginePlace};
use std::{fs, io, path::Path};

pub(crate) fn copy_folder(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            assert!(
                kind.is_file(),
                "unexpected fixture entry {}",
                entry.path().display()
            );
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
/// File copying only. No process is opened by this setup.
pub fn install(scratch: &ScratchApp) -> AppInputs {
    install_with_packs(scratch, &hbs_workspace::fixtures::product_place())
}

pub(crate) fn install_with_packs(scratch: &ScratchApp, packs: &Path) -> AppInputs {
    let install = scratch.root().join("install");
    copy_folder(packs, &install.join("packs"))
        .unwrap_or_else(|error| panic!("copying product packs into the scratch install: {error}"));
    copy_folder(
        &hbs_workspace::fixtures::example_project(),
        scratch.project_root(),
    )
    .unwrap_or_else(|error| panic!("copying the example into the scratch project: {error}"));
    let built = Path::new(env!("CARGO_BIN_EXE_hbstudio"));
    for name in ["hbs.exe", "hbs-sim.exe"] {
        let source = built.with_file_name(name);
        fs::copy(&source, install.join(name)).unwrap_or_else(|error| {
            panic!("copying built {name} for the supervised engine scenario: {error}")
        });
    }
    let user = scratch.root().join("user-packs");
    fs::create_dir_all(&user)
        .unwrap_or_else(|error| panic!("creating scratch user pack folder: {error}"));
    let places = PackPlaceInputs::new(install.join("packs").into())
        .with_user(user.into())
        .with_trust_root(StoreRoot::new(scratch.root().join("station")));
    scratch.inputs().with_pack_places(places).with_engine(
        EnginePlace::new(install.join("hbs.exe"))
            .unwrap_or_else(|| panic!("scratch engine path is not absolute")),
    )
}

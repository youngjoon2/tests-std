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
    copy_folder(
        &hbs_workspace::fixtures::example_project(),
        scratch.project_root(),
    )
    .unwrap_or_else(|error| panic!("copying the example into the scratch project: {error}"));
    install_programs(scratch, packs, REAL_ENGINE)
}

const REAL_ENGINE: &[(&str, &str)] = &[("hbs.exe", "hbs.exe"), ("hbs-sim.exe", "hbs-sim.exe")];

/// Operation tests create their own project. Install only the engine they will run:
/// a replay peer never invokes the simulation host or needs a copy of the real engine.
pub fn operation_install(scratch: &ScratchApp, replay: Option<&str>) -> AppInputs {
    let packs = hbs_workspace::fixtures::product_place();
    match replay {
        None => install_programs(scratch, &packs, REAL_ENGINE),
        Some(script) => {
            let inputs = install_programs(scratch, &packs, &[("hbs-peer.exe", "hbs.exe")]);
            let engine = inputs.engine().unwrap().path();
            fs::write(hbs_testkit::peer::script_path(engine), script).unwrap();
            inputs
        }
    }
}

fn install_programs(scratch: &ScratchApp, packs: &Path, programs: &[(&str, &str)]) -> AppInputs {
    let install = scratch.root().join("install");
    copy_folder(packs, &install.join("packs"))
        .unwrap_or_else(|error| panic!("copying product packs into the scratch install: {error}"));
    let built = Path::new(env!("CARGO_BIN_EXE_hbstudio"));
    for &(program, name) in programs {
        let source = built.with_file_name(program);
        fs::copy(&source, install.join(name)).unwrap_or_else(|error| {
            panic!("copying built {program} for the supervised engine scenario: {error}")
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

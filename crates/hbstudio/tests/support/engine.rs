//! A scratch install of the engine and the example, for the windowless end-to-end scenario.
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
    install_programs(scratch, packs, engine_programs())
}

/// The real engine and its simulator in a supervised worker, whose app data is a test's
/// (`hbs_testkit::user_folder`, package TEST-STORE). Any other test gets the replay peer without
/// a script in the engine's place: it starts no engine, and one that would does not reach the PC
/// store and the packs of the person at this PC.
fn engine_programs() -> &'static [(&'static str, &'static str)] {
    if hbs_testkit::in_worker() {
        &[("hbs.exe", "hbs.exe"), ("hbs-sim.exe", "hbs-sim.exe")]
    } else {
        &[("hbs-peer.exe", "hbs.exe")]
    }
}

/// Operation tests create their own project. Install only the engine they will run:
/// a replay peer never invokes the simulation host or needs a copy of the real engine.
pub fn operation_install(scratch: &ScratchApp, replay: Option<&str>) -> AppInputs {
    let packs = hbs_workspace::fixtures::product_place();
    match replay {
        None => install_programs(scratch, &packs, engine_programs()),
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

/// Catches the real engine put into an unsupervised test, which would start it with the PC store
/// and the packs of the person at this PC.
#[test]
fn an_unsupervised_test_gets_the_replay_peer_for_an_engine() {
    let scratch = ScratchApp::new("test-store-engine");
    let inputs = [install(&scratch), operation_install(&scratch, None)];
    let built = Path::new(env!("CARGO_BIN_EXE_hbstudio"));
    let peer = fs::read(built.with_file_name("hbs-peer.exe")).unwrap();
    for inputs in inputs {
        assert!(fs::read(inputs.engine().unwrap().path()).unwrap() == peer);
    }
    scratch.finish();
}

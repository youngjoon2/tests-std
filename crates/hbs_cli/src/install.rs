//! Where `hbs.exe` finds the simulator host and the product pack place: beside its own
//! executable (decision OD-7, `hbs_cli.md` section 4); and the user pack place it is given
//! (contract change S3-CS: `main` gives the one `hbs_files::app_places` forms in the local
//! `hbstudio\` folder). No PATH search, no option, no environment variable. Which type files a
//! run loads is the registry's (the pack manifests the loader of 20.4 reads), not a list of the
//! install.

use std::path::{Path, PathBuf};

use hbs_files::PRODUCT_PACKS;

/// The file name of the simulator host beside `hbs.exe`.
const SIM_HOST: &str = "hbs-sim.exe";

/// The install layout of one `hbs.exe`: the simulator host, the product pack place, and the
/// user pack place when one is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Install {
    sim_host: PathBuf,
    driver_std: PathBuf,
    templates: PathBuf,
    packs: PathBuf,
    user_packs: Option<PathBuf>,
    machine_root: Option<hbs_machine_store::read::StoreRoot>,
}

impl Install {
    /// The layout beside `executable`, the path of the running `hbs.exe`
    /// (`std::env::current_exe`), without a user pack place: the loader then reads none and the
    /// registry says so (`PlaceNotRead { User }`, `hbs_files.md` 29.1). The paths are formed,
    /// not checked: a missing file is reported where it is read or launched.
    pub fn beside(executable: &Path) -> Install {
        // The product pack place is `hbs_files`' (`PRODUCT_PACKS`, the place `app_places`
        // forms too), so the two executables read one place (package S2-C3 row i3, request 11).
        Install {
            sim_host: executable.with_file_name(SIM_HOST),
            driver_std: executable.with_file_name("hbs-driver-std.exe"),
            templates: executable.with_file_name("templates"),
            packs: executable.with_file_name(PRODUCT_PACKS),
            user_packs: None,
            machine_root: None,
        }
    }

    /// The same layout with this PC's store `root` (FR-FNB-4): a simulation run then reads the
    /// trust record of its user and project packs, so that the header names the state each pack
    /// was used in and marks a pack in development. `hbs.exe` gives the product root; a library
    /// caller gives one of its own (a test gives a scratch root). Formed, not looked at. Without
    /// it a simulation run reads no trust record and a user or project pack is `not_enabled`.
    pub fn with_machine_root(self, root: hbs_machine_store::read::StoreRoot) -> Install {
        Install {
            machine_root: Some(root),
            ..self
        }
    }

    /// The store root [`Install::with_machine_root`] gave.
    pub fn machine_root(&self) -> Option<&hbs_machine_store::read::StoreRoot> {
        self.machine_root.as_ref()
    }

    /// The same layout with the user pack place `place` (contract change S3-CS, `hbs_cli.md`
    /// 4): `hbs.exe` gives `hbs_files::AppFolders::user_packs`; a library caller gives a place
    /// of its own (a test gives a scratch folder, never this PC's). Formed, not looked at.
    pub fn with_user_packs(self, place: PathBuf) -> Install {
        Install {
            user_packs: Some(place),
            ..self
        }
    }

    /// The simulator host `hbs-sim.exe` beside `hbs.exe`.
    pub fn sim_host(&self) -> &Path {
        &self.sim_host
    }

    /// The installed descriptor driver; no search or fallback.
    pub fn driver_std(&self) -> &Path {
        &self.driver_std
    }

    /// Product templates beside the executable. Missing data remains a load error.
    pub fn templates(&self) -> &Path {
        &self.templates
    }

    /// The product pack place beside `hbs.exe`, `<folder>\packs` (design 4, `hbs_cli.md`
    /// 20.4): the place the loader gives `hbs_files::load_registry`, spelled by
    /// `hbs_files::PRODUCT_PACKS`. Formed, not looked at.
    pub fn packs(&self) -> &Path {
        &self.packs
    }

    /// The user pack place the loader gives `hbs_files::load_registry`, `None` when none was
    /// given.
    pub fn user_packs(&self) -> Option<&Path> {
        self.user_packs.as_deref()
    }
}

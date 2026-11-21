//! Where `hbs.exe` finds the simulator host and the product pack place: beside its own
//! executable (decision OD-7, `hbs_cli.md` section 4). No PATH search, no option, no
//! environment variable. Which type files a run loads is the registry's (the pack manifests
//! the loader of 20.4 reads), not a list of the install.

use std::path::{Path, PathBuf};

use hbs_files::PRODUCT_PACKS;

/// The file name of the simulator host beside `hbs.exe`.
const SIM_HOST: &str = "hbs-sim.exe";

/// The install layout of one `hbs.exe`: the simulator host and the product pack place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Install {
    sim_host: PathBuf,
    packs: PathBuf,
}

impl Install {
    /// The layout beside `executable`, the path of the running `hbs.exe`
    /// (`std::env::current_exe`). The paths are formed, not checked: a missing file is
    /// reported where it is read or launched.
    pub fn beside(executable: &Path) -> Install {
        // The product pack place is `hbs_files`' (`PRODUCT_PACKS`, the place `app_places`
        // forms too), so the two executables read one place (package S2-C3 row i3, request 11).
        Install {
            sim_host: executable.with_file_name(SIM_HOST),
            packs: executable.with_file_name(PRODUCT_PACKS),
        }
    }

    /// The simulator host `hbs-sim.exe` beside `hbs.exe`.
    pub fn sim_host(&self) -> &Path {
        &self.sim_host
    }

    /// The product pack place beside `hbs.exe`, `<folder>\packs` (design 4, `hbs_cli.md`
    /// 20.4): the place the loader gives `hbs_files::load_registry`, spelled by
    /// `hbs_files::PRODUCT_PACKS`. Formed, not looked at.
    pub fn packs(&self) -> &Path {
        &self.packs
    }
}

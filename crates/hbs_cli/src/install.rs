//! Where `hbs.exe` finds the simulator host and the std pack: beside its own executable
//! (decision OD-7, `hbs_cli.md` section 4). No PATH search, no option, no environment
//! variable.

use std::path::{Path, PathBuf};

use hbs_files::PRODUCT_PACKS;

/// The file name of the simulator host beside `hbs.exe`.
const SIM_HOST: &str = "hbs-sim.exe";

/// The folder of the std pack in the product pack place.
const STD_PACK: &str = "std";

/// The type files `hbs run` loads in stage 1, relative to the std pack, as path segments. A
/// fixed list until the pack manifest of contracts 23 and 24 replaces it (OD-7,
/// `hbs_catalog.md` 8).
const STD_TYPE_FILES: [[&str; 2]; 1] = [["types", "supply.type.toml"]];

/// The install layout of one `hbs.exe`: the simulator host and the type files it loads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Install {
    sim_host: PathBuf,
    type_files: Vec<PathBuf>,
    packs: PathBuf,
}

impl Install {
    /// The layout beside `executable`, the path of the running `hbs.exe`
    /// (`std::env::current_exe`). The paths are formed, not checked: a missing file is
    /// reported where it is read or launched.
    pub fn beside(executable: &Path) -> Install {
        // The product pack place is `hbs_files`' (`PRODUCT_PACKS`, the place `app_places`
        // forms too), so the two executables read one place (package S2-C3 row i3, request 11).
        let packs = executable.with_file_name(PRODUCT_PACKS);
        let pack = packs.join(STD_PACK);
        let type_files = STD_TYPE_FILES
            .iter()
            .map(|segments| {
                let mut file = pack.clone();
                for segment in segments {
                    file.push(segment);
                }
                file
            })
            .collect();
        Install {
            sim_host: executable.with_file_name(SIM_HOST),
            type_files,
            packs,
        }
    }

    /// The simulator host `hbs-sim.exe` beside `hbs.exe`.
    pub fn sim_host(&self) -> &Path {
        &self.sim_host
    }

    /// The type files of the std pack, in load order.
    pub fn type_files(&self) -> &[PathBuf] {
        &self.type_files
    }

    /// The product pack place beside `hbs.exe`, `<folder>\packs` (design 4, `hbs_cli.md`
    /// 20.4): the place the loader of stage 2 gives `hbs_files::load_registry`, spelled by
    /// `hbs_files::PRODUCT_PACKS`. Formed, not looked at.
    pub fn packs(&self) -> &Path {
        &self.packs
    }
}

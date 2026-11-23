//! The installed example is embedded in the application. Materialise a new project
//! in the selected directory. Existing project files are never replaced.
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub struct ExampleProject {
    pub root: PathBuf,
    pub document: PathBuf,
    pub profile: PathBuf,
}
pub fn create_welcome_example(parent: &Path) -> Result<ExampleProject, String> {
    if !parent.is_absolute() {
        return Err("절대 폴더 경로 필요".into());
    }
    let root = parent.join("hbstudio-example");
    fs::create_dir(&root).map_err(|e| format!("{} · {e}", root.display()))?;
    let files: [(&str, &[u8]); 4] = [
        (
            "hbstudio.toml",
            include_bytes!("../../../templates/welcome/hbstudio.toml"),
        ),
        (
            "board.dut.toml",
            include_bytes!("../../../templates/welcome/board.dut.toml"),
        ),
        (
            "board.sim.toml",
            include_bytes!("../../../templates/welcome/board.sim.toml"),
        ),
        (
            "welcome.hbt",
            include_bytes!("../../../templates/welcome/welcome.hbt"),
        ),
    ];
    for (name, bytes) in files {
        let path = root.join(name);
        let write = || -> io::Result<()> {
            let mut file = fs::File::create_new(&path)?;
            file.write_all(bytes)?;
            file.sync_all()
        };
        write().map_err(|e| format!("{} · {e}", path.display()))?;
    }
    Ok(ExampleProject {
        document: root.join("welcome.hbt"),
        profile: root.join("board.dut.toml"),
        root,
    })
}

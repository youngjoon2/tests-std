//! The build the numbers come from (`quality-rules.md` 1: the report states the build): the
//! profile as the compiler's switches show it, and the commit of the worktree's HEAD read
//! from git's own files. No process is started (design 11, rule 3) and no environment
//! variable is read at run time.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The profile, read from what the compiler was told. Cargo gives an example no profile name,
/// so the name is read from two switches; [`PROFILE_READING`] says so in the report.
pub fn profile() -> &'static str {
    // `cfg(test)` is set when cargo builds the example as a test harness (`test = true`):
    // `cargo test` uses the test profile, `cargo test --release` the release profile.
    match (cfg!(test), cfg!(debug_assertions)) {
        (true, true) => "test (시험 하네스 빌드, debug_assertions 켜짐)",
        (true, false) => "release (시험 하네스 빌드, debug_assertions 꺼짐)",
        (false, true) => "dev (예 빌드, debug_assertions 켜짐)",
        (false, false) => "release (예 빌드, debug_assertions 꺼짐)",
    }
}

/// How [`profile`] reads the name.
pub const PROFILE_READING: &str = "프로필 이름은 cargo가 예에 주지 않아 시험 하네스 빌드인지와 \
    debug_assertions에서 읽었다. 이 작업공간의 test 프로필은 dev를 그대로 물려받는다";

/// The commit HEAD names when the example runs, or why it could not be read.
pub fn commit() -> Result<String, String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(root) = manifest.parent().and_then(Path::parent) else {
        return Err("작업공간 폴더가 크레이트의 두 단계 위에 없다".to_owned());
    };
    let dot_git = root.join(".git");
    // A package worktree has a `.git` file that points at its folder in the main repository;
    // a main checkout has a `.git` folder (gitrepository-layout).
    let git_dir = if dot_git.is_dir() {
        dot_git
    } else {
        let pointer = read(&dot_git, ".git")?;
        match pointer.trim_end().strip_prefix("gitdir: ") {
            Some(dir) => root.join(dir),
            None => return Err(".git 파일의 첫 줄이 gitdir 줄이 아니다".to_owned()),
        }
    };
    // Branch refs live in the common folder that `commondir` names; HEAD is the worktree's.
    let common = match fs::read_to_string(git_dir.join("commondir")) {
        Ok(text) => git_dir.join(text.trim_end()),
        Err(error) if error.kind() == ErrorKind::NotFound => git_dir.clone(),
        Err(error) => return Err(format!("commondir을 읽지 못했다: {error}")),
    };
    let head = read(&git_dir.join("HEAD"), "HEAD")?;
    let head = head.trim_end();
    let Some(name) = head.strip_prefix("ref: ") else {
        return object_name(head);
    };
    // A ref is a file under the common folder or a line of `packed-refs`; the file wins
    // (git-pack-refs).
    match fs::read_to_string(ref_path(&common, name)) {
        Ok(text) => return object_name(text.trim_end()),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{name}을(를) 읽지 못했다: {error}")),
    }
    let packed = read(&common.join("packed-refs"), "packed-refs")?;
    packed
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find(|(_, packed_name)| *packed_name == name)
        .map_or_else(
            || Err(format!("{name}이(가) 파일에도 packed-refs에도 없다")),
            |(object, _)| object_name(object),
        )
}

fn ref_path(common: &Path, name: &str) -> PathBuf {
    name.split('/')
        .fold(common.to_path_buf(), |path, part| path.join(part))
}

fn read(path: &Path, what: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{what}을(를) 읽지 못했다: {error}"))
}

/// A full object name: 40 (SHA-1) or 64 (SHA-256) lowercase hex digits.
fn object_name(text: &str) -> Result<String, String> {
    let hex = text
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if hex && (text.len() == 40 || text.len() == 64) {
        Ok(text.to_owned())
    } else {
        Err(format!("{text:?}은(는) 커밋의 이름이 아니다"))
    }
}

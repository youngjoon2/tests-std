//! Package WIN-CORNER (ADR 0049): every window the product code opens goes through the one
//! place that asks Windows 11 not to round its outer corners (`app_window::open` in
//! `crates/hbstudio/src/app_window.rs`). The value of the request and the window without a
//! Win32 handle are that module's unit tests; the corners on a real desktop are the owner's
//! check (the test platform has no Win32 window).

use std::path::{Path, PathBuf};

/// The text of every `.rs` file under `dir`, by path.
fn sources(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.expect("a folder entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            out.push((path, text));
        }
    }
}

/// Every call of gpui's `open_window` in the crate's source (`src/`: the library, the
/// executable and the fixtures) is the one in `app_window.rs`, so every window the product
/// opens (the main window and the settings window today, any window added later) gets the
/// corner request first. Catches a window opened with `cx.open_window(...)` anywhere else,
/// for example the settings window put back to its own call: on Windows 11 its outer corners
/// would stay rounded.
#[test]
fn every_window_the_product_opens_goes_through_the_one_place_that_squares_its_corners() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut texts = Vec::new();
    sources(&src, &mut texts);
    let calls: Vec<(String, usize)> = texts
        .iter()
        .filter_map(|(path, text)| {
            let count = text.matches("open_window(").count();
            (count > 0).then(|| {
                let name = path
                    .strip_prefix(&src)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .replace('\\', "/");
                (name, count)
            })
        })
        .collect();
    assert_eq!(calls, [("app_window.rs".to_owned(), 1)]);
}

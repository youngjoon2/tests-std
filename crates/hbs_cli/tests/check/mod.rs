//! `hbs check` and `hbs plan` (`hbs_cli.md` 20.5, 20.6): what the two commands do with the
//! loader of 20.4, called in this process (`calls`), and the acceptance of annex A 5 run as
//! `hbs.exe` under the bounded supervisor (`acceptance`): the error corpus with the lines of
//! `boot.diag` in the words of `boot.messages`, and the reference plan of every scenario.
//!
//! Every file is written into a folder whose name holds Hangul and a space (WU-4). The product
//! pack place holds the stage-2 std pack, written from the fixture of its owner (`hbs_catalog`)
//! and not from a path in the repository's product place (`fixtures/README.md`, addendum 1 of
//! the rules). No
//! simulator is installed: neither command starts one. The user pack place is not read
//! (OD-62 (a)).

mod acceptance;
mod calls;
mod chain;
mod limits;

use std::fs;
use std::path::Path;

use hbs_catalog::fixtures::{
    TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_MANIFEST, TEXT_STD_RAW,
    TEXT_STD_RELAY, TEXT_STD_SUPPLY,
};

/// The usage lines of `hbs_cli.md` 20.3 (`check`: `--dut` once or more and the bench form since
/// FX-PROF, judgment D-28 and GEN-V-13).
pub const CHECK_USAGE: &str = "사용법: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id 또는 제목>]... [--tag <태그>]... | --bench <파일> | --suite <묶음 파일> [--dut <file.dut.toml>]...";
pub const PLAN_USAGE: &str = "사용법: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id 또는 제목>]... [--tag <태그>]... | --suite <묶음 파일> [--dut <file.dut.toml>]";

/// The start of every registry problem line about a pack place (`hbs_cli.md` 20.9). Since the
/// contract change S3-CS a load reads the user place it is given and writes no line for a place
/// that holds nothing: the stage-2 line of the unread user place is gone.
pub const PLACE_LINE: &str = "hbs: 팩 자리";

/// Writes the stage-2 std pack into the product pack place `packs` (created): its manifest and
/// its six type files, at the places the manifest lists.
pub fn std_pack(packs: &Path) {
    let std = packs.join("std");
    let types = std.join("types");
    fs::create_dir_all(&types).unwrap();
    fs::write(std.join("pack.toml"), TEXT_STD_MANIFEST).unwrap();
    for (file, text) in [
        ("supply.type.toml", TEXT_STD_SUPPLY),
        ("relay.type.toml", TEXT_STD_RELAY),
        ("debugger.type.toml", TEXT_STD_DEBUGGER),
        ("console.type.toml", TEXT_STD_CONSOLE),
        ("can.type.toml", TEXT_STD_CAN),
        ("raw.type.toml", TEXT_STD_RAW),
    ] {
        fs::write(types.join(file), text).unwrap();
    }
}

/// Copies the folder `from` and everything in it into `to`, which must not exist yet.
pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

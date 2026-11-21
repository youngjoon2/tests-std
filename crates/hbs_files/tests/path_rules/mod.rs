//! The path rules (`hbs_files.md` 5 and 32): `resolve_sibling`, `profile_name_of` and
//! `profile_beside`, a case per branch. Paths are compared as written (`as_os_str`), because
//! `Path` equality would hide a `.` segment.

use std::path::{Path, PathBuf};

use hbs_files::{InputError, profile_beside, profile_name_of, resolve_sibling};
use hbs_schema::Name;

fn path_form(text: &str) -> InputError {
    InputError::PathForm {
        text: text.to_owned(),
    }
}

fn same(resolved: Result<PathBuf, InputError>, expected: PathBuf) {
    match resolved {
        Ok(path) => assert_eq!(path.as_os_str(), expected.as_os_str()),
        Err(error) => panic!("{} was refused: {error:?}", expected.display()),
    }
}

/// The profile's `sim` is found next to the profile.
#[test]
fn a_file_name_is_found_in_the_folder_of_the_file_it_is_written_in() {
    same(
        resolve_sibling(Path::new("duts/board_a.dut.toml"), "board_a.sim.toml"),
        Path::new("duts").join("board_a.sim.toml"),
    );
    same(
        resolve_sibling(
            Path::new("프로젝트 폴더/duts/보드 A.dut.toml"),
            "모델 A.sim.toml",
        ),
        Path::new("프로젝트 폴더/duts").join("모델 A.sim.toml"),
    );
}

/// Segments are appended one by one; `.` and `..` are appended as written, not resolved.
#[test]
fn segments_are_appended_as_written() {
    let base = Path::new("project/duts/board_a.dut.toml");
    let folder = Path::new("project/duts");
    same(
        resolve_sibling(base, "models/a.sim.toml"),
        folder.join("models").join("a.sim.toml"),
    );
    same(
        resolve_sibling(base, "./a.sim.toml"),
        folder.join(".").join("a.sim.toml"),
    );
    same(
        resolve_sibling(base, "../shared/a.sim.toml"),
        folder.join("..").join("shared").join("a.sim.toml"),
    );
    same(resolve_sibling(base, ".."), folder.join(".."));
}

/// A file name without a folder: the result is relative as well.
#[test]
fn without_a_parent_folder_the_result_is_relative() {
    same(
        resolve_sibling(Path::new("board_a.dut.toml"), "board_a.sim.toml"),
        PathBuf::from("board_a.sim.toml"),
    );
    same(
        resolve_sibling(Path::new("board_a.dut.toml"), "models/x.toml"),
        Path::new("models").join("x.toml"),
    );
}

/// The texts the rule does not take, each returned as written.
#[test]
fn texts_that_would_leave_the_folder_or_have_an_empty_segment_are_refused() {
    let base = Path::new("duts/board_a.dut.toml");
    for text in [
        "",
        "models\\a.sim.toml",
        "/a.sim.toml",
        "/",
        "C:/a.sim.toml",
        "C:a.sim.toml",
        "a.sim.toml:stream",
        "models//a.sim.toml",
        "models/",
        "a/b/",
    ] {
        assert_eq!(
            resolve_sibling(base, text),
            Err(path_form(text)),
            "{text:?}"
        );
    }
}

/// Other characters are not looked at, and whether the path exists is not either.
#[test]
fn other_characters_are_not_looked_at() {
    same(
        resolve_sibling(Path::new("duts/b.dut.toml"), "모델 *?<>|.sim.toml"),
        Path::new("duts").join("모델 *?<>|.sim.toml"),
    );
}

#[test]
fn the_profile_name_is_the_file_name_without_the_suffix() {
    assert_eq!(
        profile_name_of(Path::new("duts/board_a.dut.toml")),
        Ok("board_a".to_owned())
    );
    assert_eq!(
        profile_name_of(Path::new("board_a.dut.toml")),
        Ok("board_a".to_owned())
    );
    assert_eq!(
        profile_name_of(Path::new("프로젝트 폴더/보드 A.dut.toml")),
        Ok("보드 A".to_owned())
    );
    // Only the last suffix counts; what stands before it is not looked at.
    assert_eq!(
        profile_name_of(Path::new("x.dut.toml.dut.toml")),
        Ok("x.dut.toml".to_owned())
    );
}

/// Another suffix, another letter case, nothing before the suffix, no file name: the path
/// text as given.
#[test]
fn other_file_names_are_refused_with_the_path_text() {
    for text in [
        "duts/board_a.sim.toml",
        "duts/board_a.DUT.toml",
        "duts/board_a.dut.TOML",
        "duts/board_a.toml",
        "duts/board_a.dut.toml.bak",
        "duts/.dut.toml",
        ".dut.toml",
        "duts/..",
        "",
    ] {
        assert_eq!(
            profile_name_of(Path::new(text)),
            Err(path_form(text)),
            "{text:?}"
        );
    }
}

/// A file name that is not Unicode is refused and shown with U+FFFD; a folder that is not
/// Unicode does not matter.
#[cfg(windows)]
#[test]
fn a_file_name_that_is_not_unicode_is_refused() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    let wide = |text: &str, lone: u16| {
        let mut units: Vec<u16> = Vec::new();
        for unit in text.encode_utf16() {
            if unit == u16::from(b'#') {
                units.push(lone);
            } else {
                units.push(unit);
            }
        }
        PathBuf::from(OsString::from_wide(&units))
    };
    let file = wide("duts/b#.dut.toml", 0xD800);
    assert_eq!(
        profile_name_of(&file),
        Err(path_form("duts/b\u{FFFD}.dut.toml"))
    );
    let folder = wide("d#/b.dut.toml", 0xDC00);
    assert_eq!(profile_name_of(&folder), Ok("b".to_owned()));
}

/// The profile a `duts` line lists, and the one an `extends` names, is `<name>.dut.toml` in the
/// folder of the profile that names it (`hbs_files.md` 32, plan OD-69 (a)), and its file name
/// gives that name back. The slips this catches: another suffix or letter case, the name put
/// beside the old file name instead of in its place, another folder (the folder above, or none
/// for a profile in a folder), a folder made up for a bare file name.
#[test]
fn a_named_profile_is_the_file_of_that_name_beside_the_naming_profile() {
    let ecu_a = Name::new("ecu_a").unwrap();
    let cases = [
        (
            Path::new(r"C:\프로젝트 폴더\duts\ecu_b.dut.toml"),
            PathBuf::from(r"C:\프로젝트 폴더\duts\ecu_a.dut.toml"),
        ),
        (
            Path::new("프로젝트 폴더/duts/보드 B.dut.toml"),
            Path::new("프로젝트 폴더/duts").join("ecu_a.dut.toml"),
        ),
        (Path::new("ecu_b.dut.toml"), PathBuf::from("ecu_a.dut.toml")),
    ];
    for (profile, expected) in cases {
        let beside = profile_beside(profile, &ecu_a);
        assert_eq!(
            beside.as_os_str(),
            expected.as_os_str(),
            "{}",
            profile.display()
        );
        assert_eq!(profile_name_of(&beside), Ok("ecu_a".to_owned()));
    }
}

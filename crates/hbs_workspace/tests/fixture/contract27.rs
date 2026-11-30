//! The properties of the fixtures of contract 27 row a (`hbs_workspace.md` 27.10): the
//! invented project holds what S2-CG plan 4.5 names and `snapshot_small` is what a scan of it
//! lists; each settings text has its named property and its snapshot agrees with a plain model
//! of the read rules of 27.7 over the stage-1 TOML tree. The models are small and independent
//! of the crate; they check the hand-written values, they do not make them.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_files::parse_toml;
use hbs_schema::{TreeKind, TreeValue};
use hbs_workspace::fixtures::{
    PROJECT_EMPTY_FOLDERS, PROJECT_FILES, PROJECT_ROOT, SETTINGS_ALL_KEYS,
    SETTINGS_COMMENTS_UNKNOWN, SETTINGS_DUPLICATE_KEY, SETTINGS_FONT_OUT_OF_RANGE,
    SETTINGS_INVALID_MODE, SETTINGS_SYNTAX_ERROR, SETTINGS_WRONG_TYPES, settings_cases,
    snapshot_not_read, snapshot_small,
};
use hbs_workspace::{
    EntryKind, FileListItem, PathReason, PathUse, SETTING_KEYS, ScanState, SettingFault,
    SettingKey, SettingState, SettingValue, SettingsFile, Stored, THEME_MODE_WORDS, UnknownSetting,
};

fn text(bytes: &[u8]) -> &str {
    match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => panic!("not UTF-8: {error}"),
    }
}

/// Every text is UTF-8 with LF line endings only and a final line break.
fn assert_lf_text(name: &str, bytes: &[u8]) {
    let text = text(bytes);
    assert!(!text.contains('\r'), "{name}");
    assert!(text.ends_with('\n'), "{name}");
    assert!(!text.starts_with('\u{feff}'), "{name}");
}

#[test]
fn the_project_files_are_the_invented_project_of_the_plan() {
    let paths: Vec<&str> = PROJECT_FILES.iter().map(|(path, _)| *path).collect();
    for (path, bytes) in PROJECT_FILES {
        assert!(path.split('/').all(|segment| !segment.is_empty()), "{path}");
        assert!(!path.contains('\\') && !path.contains(':'), "{path}");
        assert_lf_text(path, bytes);
    }
    let folders: BTreeSet<&str> = paths
        .iter()
        .flat_map(|path| {
            let segments: Vec<&str> = path.split('/').collect();
            segments[..segments.len() - 1].to_vec()
        })
        .collect();
    assert!(
        folders.contains("전원 시험"),
        "a folder with Hangul and a space"
    );
    assert!(folders.iter().any(|folder| folder.starts_with('.')));
    assert!(folders.contains("target"));
    assert!(paths.iter().any(|path| path.starts_with("tests/runs/")));
    let tests: Vec<&str> = PROJECT_FILES
        .iter()
        .filter(|(path, _)| path.ends_with(".hbt"))
        .map(|(_, bytes)| text(bytes))
        .collect();
    assert_eq!(tests.len(), 2);
    let headed = |text: &str, word: &str| {
        text.lines()
            .any(|line| line.trim_start().starts_with(&format!("{word} ")))
    };
    assert_eq!(
        tests
            .iter()
            .filter(|text| headed(text, "id") && headed(text, "tags"))
            .count(),
        1
    );
    assert_eq!(
        tests
            .iter()
            .filter(|text| !headed(text, "id") && !headed(text, "tags"))
            .count(),
        1
    );
    for folder in PROJECT_EMPTY_FOLDERS {
        assert!(
            paths
                .iter()
                .all(|path| !path.starts_with(&format!("{folder}/"))),
            "{folder} is not empty"
        );
    }
}

/// The plain model of the listing rule of 27.4: every folder and file of the project except
/// under a folder whose name starts with `.` or is `target` or `runs`, and the empty folders.
fn listed() -> HashSet<(PathBuf, EntryKind)> {
    let hidden =
        |segment: &str| segment.starts_with('.') || segment == "target" || segment == "runs";
    let mut listed = HashSet::new();
    for (path, _) in PROJECT_FILES {
        let segments: Vec<&str> = path.split('/').collect();
        if segments[..segments.len() - 1]
            .iter()
            .any(|segment| hidden(segment))
        {
            continue;
        }
        for depth in 1..segments.len() {
            listed.insert((segments[..depth].iter().collect(), EntryKind::Folder));
        }
        listed.insert((segments.iter().collect(), EntryKind::File));
    }
    for folder in PROJECT_EMPTY_FOLDERS {
        listed.insert((PathBuf::from(folder), EntryKind::Folder));
    }
    listed
}

#[test]
fn snapshot_small_lists_what_a_scan_of_the_project_lists() {
    let snapshot = snapshot_small();
    assert_eq!(snapshot.root().as_ref(), Path::new(PROJECT_ROOT));
    assert_eq!(snapshot.generation(), 1);
    assert_eq!(snapshot.scan(), ScanState::Complete);
    let entries: HashSet<(PathBuf, EntryKind)> = snapshot
        .entries()
        .iter()
        .map(|entry| (entry.path.to_path_buf(), entry.kind))
        .collect();
    assert_eq!(entries, listed());
    assert_eq!(entries.len(), snapshot.entries().len());
    assert!(snapshot.entries().iter().all(|entry| entry.issue.is_none()));
    let item = |entry: u32, name: &str, folder: &str| FileListItem {
        entry,
        name: Arc::from(name),
        folder: Arc::from(folder),
    };
    assert_eq!(
        snapshot.files().as_ref(),
        [
            item(3, "power cycle.hbt", "tests/전원 시험"),
            item(4, "boot.hbt", "tests"),
            item(5, "README.md", ""),
        ]
    );
}

#[test]
fn the_settings_texts_have_their_named_properties() {
    let texts = [
        ("all_keys", SETTINGS_ALL_KEYS),
        ("comments_unknown", SETTINGS_COMMENTS_UNKNOWN),
        ("invalid_mode", SETTINGS_INVALID_MODE),
        ("font_out_of_range", SETTINGS_FONT_OUT_OF_RANGE),
        ("wrong_types", SETTINGS_WRONG_TYPES),
        ("duplicate_key", SETTINGS_DUPLICATE_KEY),
        ("syntax_error", SETTINGS_SYNTAX_ERROR),
    ];
    for (name, bytes) in texts {
        assert_lf_text(name, bytes);
    }
    let names: Vec<&str> = settings_cases().iter().map(|case| case.name).collect();
    let listed: Vec<&str> = texts.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, listed);
    for (case, (_, bytes)) in settings_cases().iter().zip(texts) {
        assert_eq!(case.text, bytes, "{}", case.name);
    }

    let all = parse_toml(SETTINGS_ALL_KEYS).unwrap();
    let keys: Vec<&str> = all
        .root
        .entries
        .iter()
        .map(|entry| entry.key.as_str())
        .collect();
    let file_keys: Vec<&str> = SETTING_KEYS.iter().map(|(_, key, _)| *key).collect();
    assert_eq!(keys, file_keys, "all the keys in table order");

    let comments = text(SETTINGS_COMMENTS_UNKNOWN);
    assert!(comments.lines().any(|line| line.starts_with('#')));
    assert!(
        comments
            .lines()
            .any(|line| !line.starts_with('#') && line.contains(" # "))
    );
    assert!(comments.lines().any(str::is_empty));
    let unknown = parse_toml(SETTINGS_COMMENTS_UNKNOWN).unwrap();
    assert!(
        unknown
            .root
            .entries
            .iter()
            .any(|entry| !file_keys.contains(&entry.key.as_str()))
    );

    let duplicate: Vec<&str> = text(SETTINGS_DUPLICATE_KEY)
        .lines()
        .map(|line| line.split(" = ").next().unwrap())
        .collect();
    assert_eq!(duplicate.len(), 2);
    assert_eq!(duplicate[0], duplicate[1]);
    assert!(parse_toml(SETTINGS_DUPLICATE_KEY).is_err());
    assert_eq!(text(SETTINGS_SYNTAX_ERROR).matches('"').count(), 1);
    assert!(parse_toml(SETTINGS_SYNTAX_ERROR).is_err());
}

/// The text of the bytes of `value`'s range.
fn raw(bytes: &[u8], value: &TreeValue) -> Arc<str> {
    Arc::from(text(&bytes[value.range.start..value.range.end]))
}

/// The plain model of 27.7 for one key's value.
fn decoded(key: SettingKey, bytes: &[u8], value: &TreeValue) -> SettingState {
    let invalid = |fault| SettingState::Invalid {
        raw: raw(bytes, value),
        fault,
    };
    match (key, &value.kind) {
        (SettingKey::ButtonDepth, TreeKind::Text(word)) => {
            let depth = match word.as_str() {
                "flat" => hbs_workspace::ButtonDepthSetting::Flat,
                "bevel" => hbs_workspace::ButtonDepthSetting::Bevel,
                "soft_shadow" => hbs_workspace::ButtonDepthSetting::SoftShadow,
                "gradient" => hbs_workspace::ButtonDepthSetting::Gradient,
                _ => return invalid(SettingFault::UnknownDepth),
            };
            SettingState::Set(SettingValue::Depth(depth))
        }
        (SettingKey::Language, TreeKind::Text(word)) => match word.as_str() {
            "en" => SettingState::Set(SettingValue::Language(hbs_workspace::Language::English)),
            "ko" => SettingState::Set(SettingValue::Language(hbs_workspace::Language::Korean)),
            _ => invalid(SettingFault::UnknownLanguage),
        },
        (SettingKey::ThemeMode, TreeKind::Text(word)) => {
            match THEME_MODE_WORDS
                .iter()
                .find(|(_, listed)| *listed == word.as_str())
            {
                Some((mode, _)) => SettingState::Set(SettingValue::Mode(*mode)),
                None => invalid(SettingFault::UnknownWord),
            }
        }
        (SettingKey::UiFontSize | SettingKey::ContentFontSize, TreeKind::Integer(size)) => {
            if (12..=24).contains(size) {
                SettingState::Set(SettingValue::Px(*size as u32))
            } else {
                invalid(SettingFault::OutOfRange { min: 12, max: 24 })
            }
        }
        (SettingKey::AgentOperationsWithoutApproval, TreeKind::Bool(flag)) => {
            SettingState::Set(SettingValue::Flag(*flag))
        }
        (key, TreeKind::Text(path)) if key.is_path() => {
            if Path::new(path).is_absolute() {
                SettingState::Set(SettingValue::Path(Arc::from(path.as_str())))
            } else {
                invalid(SettingFault::NotAbsolutePath)
            }
        }
        _ => invalid(SettingFault::WrongType),
    }
}

/// Each case's snapshot is what the model of 27.7 gives for its text: values, path uses
/// before the path questions, unknown keys in file order, nothing waiting to be stored; a
/// broken text gives every value unknown.
#[test]
fn each_settings_snapshot_agrees_with_its_text() {
    for case in settings_cases() {
        let expected = &case.expected;
        assert!(!expected.changed_on_disk, "{}", case.name);
        assert!(expected.stored.iter().all(|stored| *stored == Stored::Yes));
        match parse_toml(case.text) {
            Ok(tree) => {
                assert_eq!(expected.file, SettingsFile::Read, "{}", case.name);
                for (key, file_key, _) in SETTING_KEYS {
                    let state = match tree.root.get(file_key) {
                        None => SettingState::Unset,
                        Some(entry) => decoded(key, case.text, &entry.value),
                    };
                    assert_eq!(expected.values[key.index()], state, "{} {key:?}", case.name);
                    let path = match (&state, key.is_path()) {
                        (_, false) => PathUse::NotAPathKey,
                        (SettingState::Set(_), true) => PathUse::NotChecked,
                        (SettingState::Unset, true) => PathUse::Unavailable(PathReason::Empty),
                        (_, true) => PathUse::Unavailable(PathReason::SettingError),
                    };
                    assert_eq!(expected.paths[key.index()], path, "{} {key:?}", case.name);
                }
                let unknown: Vec<UnknownSetting> = tree
                    .root
                    .entries
                    .iter()
                    .filter(|entry| SETTING_KEYS.iter().all(|(_, key, _)| *key != entry.key))
                    .map(|entry| UnknownSetting {
                        key: Arc::from(entry.key.as_str()),
                        raw: raw(case.text, &entry.value),
                    })
                    .collect();
                assert_eq!(
                    expected.unknown.as_ref(),
                    unknown.as_slice(),
                    "{}",
                    case.name
                );
            }
            Err(_) => {
                assert!(
                    matches!(expected.file, SettingsFile::Broken(_)),
                    "{}",
                    case.name
                );
                assert!(
                    expected
                        .values
                        .iter()
                        .all(|value| *value == SettingState::Unknown)
                );
                for (key, _, _) in SETTING_KEYS {
                    let path = if key.is_path() {
                        PathUse::Unavailable(PathReason::SettingError)
                    } else {
                        PathUse::NotAPathKey
                    };
                    assert_eq!(expected.paths[key.index()], path, "{} {key:?}", case.name);
                }
                assert!(expected.unknown.is_empty());
            }
        }
    }
}

/// The cases cover every `SettingState` but `Unknown` of a read file, every fault, and both
/// kinds of broken file.
#[test]
fn the_settings_cases_cover_every_state_and_fault() {
    let cases = settings_cases();
    let states: Vec<&SettingState> = cases
        .iter()
        .flat_map(|case| case.expected.values.iter())
        .collect();
    let faults: BTreeSet<String> = states
        .iter()
        .filter_map(|state| match state {
            SettingState::Invalid { fault, .. } => Some(format!("{fault:?}")),
            _ => None,
        })
        .map(|fault| fault.split([' ', '{']).next().unwrap().to_owned())
        .collect();
    assert_eq!(
        faults,
        ["NotAbsolutePath", "OutOfRange", "UnknownWord", "WrongType"]
            .map(str::to_owned)
            .into_iter()
            .collect()
    );
    for value in [
        SettingValue::Mode(hbs_workspace::ThemeModeSetting::Dark),
        SettingValue::Mode(hbs_workspace::ThemeModeSetting::Light),
        SettingValue::Px(18),
    ] {
        assert!(states.contains(&&SettingState::Set(value)));
    }
    assert!(states.contains(&&SettingState::Unset));
    assert!(cases.iter().any(|case| !case.expected.unknown.is_empty()));
    assert_eq!(
        cases
            .iter()
            .filter(|case| matches!(case.expected.file, SettingsFile::Broken(_)))
            .count(),
        2
    );
}

#[test]
fn snapshot_not_read_holds_every_value_unknown() {
    let snapshot = snapshot_not_read();
    assert_eq!(snapshot.file, SettingsFile::NotRead);
    assert!(!snapshot.changed_on_disk);
    assert!(
        snapshot
            .values
            .iter()
            .all(|value| *value == SettingState::Unknown)
    );
    assert!(snapshot.stored.iter().all(|stored| *stored == Stored::Yes));
    for (key, _, _) in SETTING_KEYS {
        let path = if key.is_path() {
            PathUse::NotChecked
        } else {
            PathUse::NotAPathKey
        };
        assert_eq!(snapshot.paths[key.index()], path, "{key:?}");
    }
    assert!(snapshot.unknown.is_empty());
}

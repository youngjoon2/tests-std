use super::*;
use std::fs;
fn ask(path: &Path) -> PackAction {
    PackAction {
        operation: Known::Known(Op::Inspect),
        folder: path.to_str().unwrap().into(),
        project: None,
        interpreter: None,
        expected: None,
        confirmation: None,
        revoke: None,
    }
}
fn source(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("pack.toml"),"id = \"example\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"notes.bin\"]\n").unwrap();
    fs::write(dir.join("notes.bin"), b"listed").unwrap();
    fs::write(dir.join("outside.bin"), b"kept").unwrap();
}
#[test]
fn installed_version_contains_only_pinned_files_and_explicit_permission_survives_only_its_content()
{
    let tmp = hbs_testkit::scratch_dir("pack-management");
    let install = Install::beside(&tmp.join("hbs.exe")).with_user_packs(tmp.join("user"));
    let root = StoreRoot::new(tmp.join("store")).unwrap();
    let dir = tmp.join("example");
    source(&dir);
    let mut act = ask(&dir);
    let inspected = apply(&act, &install, &root).unwrap();
    assert_eq!(inspected.place, Known::Known(ReportPlace::Input));
    assert!(
        inspected.inspection.as_ref().unwrap().commands.is_empty()
            && !inspected.inspection.as_ref().unwrap().sandbox
    );
    assert_eq!(inspected.inspection.as_ref().unwrap().files.len(), 2);
    act.expected = Some(inspected.pin.clone());
    act.operation = Known::Known(Op::Install);
    fs::write(dir.join("notes.bin"), b"changed").unwrap();
    assert!(apply(&act, &install, &root).is_err());
    assert!(!tmp.join("user").exists());
    fs::write(dir.join("notes.bin"), b"listed").unwrap();
    let installed = apply(&act, &install, &root).unwrap();
    let folder = Path::new(&installed.folder);
    assert_eq!(installed.pin, inspected.pin);
    assert_eq!(installed.state, Known::Known(ReportState::NotEnabled));
    assert_eq!(fs::read(folder.join("notes.bin")).unwrap(), b"listed");
    assert!(!folder.join("outside.bin").exists());
    assert!(apply(&act, &install, &root).is_err());
    assert_eq!(fs::read(folder.join("notes.bin")).unwrap(), b"listed");
    act.folder = installed.folder.clone();
    act.operation = Known::Known(Op::Enable);
    act.confirmation = Some("other".into());
    assert!(apply(&act, &install, &root).is_err());
    assert!(
        TrustReader::open(root.clone())
            .unwrap()
            .read_trust()
            .unwrap()
            .entries
            .is_empty()
    );
    act.confirmation = Some("example".into());
    assert_eq!(
        apply(&act, &install, &root).unwrap().state,
        Known::Known(ReportState::Enabled)
    );
    fs::write(folder.join("notes.bin"), b"edit").unwrap();
    let next = apply(&ask(folder), &install, &root).unwrap();
    assert_eq!(next.state, Known::Known(ReportState::Changed));
    assert_ne!(next.pin, installed.pin);
    act.operation = Known::Known(Op::Disable);
    assert!(apply(&act, &install, &root).is_err());
    act.expected = Some(next.pin);
    act.revoke = next.grant;
    assert_eq!(
        apply(&act, &install, &root).unwrap().state,
        Known::Known(ReportState::NotEnabled)
    );
    act.operation = Known::Known(Op::Develop);
    assert!(apply(&act, &install, &root).is_err());
    let manifest = dir.join("pack.toml");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest)
            .unwrap()
            .replace("1.0.0", "1.1.0"),
    )
    .unwrap();
    let next = apply(&ask(&dir), &install, &root).unwrap();
    let install_next = PackAction {
        operation: Known::Known(Op::Install),
        expected: Some(next.pin),
        ..ask(&dir)
    };
    let newer = apply(&install_next, &install, &root).unwrap();
    assert_eq!(Path::new(&newer.folder), tmp.join("user/example/1.1.0"));
    assert_eq!(fs::read(folder.join("notes.bin")).unwrap(), b"edit");
    assert!(apply(&install_next, &install, &root).is_err());
    let zip = tmp.join("input.zip");
    fs::write(&zip, b"PK").unwrap();
    assert!(
        format!("{:?}", apply(&ask(&zip), &install, &root).unwrap_err())
            .contains("compressed input is not supported")
    );
    fs::remove_dir_all(tmp).unwrap();
}

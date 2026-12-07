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
        expected_digest: None,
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
    // An archive without its expected digest is refused with the fixed words (ADR 0060).
    let zip = tmp.join("input.zip");
    fs::write(&zip, b"PK").unwrap();
    assert_eq!(
        words(apply(&ask(&zip), &install, &root).unwrap_err()),
        "Unavailable (no expected digest)"
    );
    fs::remove_dir_all(tmp).unwrap();
}

/// The English words of a pack refusal.
fn words(error: CliError) -> String {
    match error {
        CliError::Pack { detail, .. } => detail.english,
        other => panic!("not a pack refusal: {other:?}"),
    }
}
/// What the scratch folder holds besides the inputs: the user place and any staging folder.
fn left(tmp: &Path) -> Vec<String> {
    fs::read_dir(tmp)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n == "user" || n.starts_with(".hbs-"))
        .collect()
}

/// ADR 0060, PKX-N 4: a folder's stated digest is its pack digest. A different one refuses the
/// inspection and the install with both values and installs nothing; the same one is said in
/// the report (`digest_match`, subject `pack`) and the install keeps it. Catches the stated
/// digest ignored, compared with another digest, or checked after the publication.
#[test]
fn a_folders_stated_digest_is_checked_before_anything_is_written() {
    use hbs_wire::control::{DigestMatch, DigestSubject};
    let tmp = hbs_testkit::scratch_dir("pack-stated-digest");
    let install = Install::beside(&tmp.join("hbs.exe")).with_user_packs(tmp.join("user"));
    let root = StoreRoot::new(tmp.join("store")).unwrap();
    let dir = tmp.join("example");
    source(&dir);
    let actual = apply(&ask(&dir), &install, &root).unwrap().pin;
    let other = hbs_files::digest(b"EXAMPLE");
    let stated = |digest: &str, op: Op| PackAction {
        operation: Known::Known(op),
        expected: Some(actual.clone()),
        expected_digest: Some(digest.into()),
        ..ask(&dir)
    };
    for op in [Op::Inspect, Op::Install] {
        assert_eq!(
            words(apply(&stated(other.as_str(), op), &install, &root).unwrap_err()),
            format!(
                "Digest mismatch: expected {}, actual {}",
                other.as_str(),
                actual.digest
            )
        );
        assert!(left(&tmp).is_empty(), "{op:?}");
    }
    let same = DigestMatch {
        subject: Known::Known(DigestSubject::Pack),
        digest: actual.digest.clone(),
    };
    let seen = apply(&stated(&actual.digest, Op::Inspect), &install, &root).unwrap();
    assert_eq!(seen.digest_match.as_ref(), Some(&same));
    let installed = apply(&stated(&actual.digest, Op::Install), &install, &root).unwrap();
    assert_eq!(installed.digest_match, Some(same));
    assert_eq!(Path::new(&installed.folder), tmp.join("user/example/1.0.0"));
    assert_eq!(installed.state, Known::Known(ReportState::NotEnabled));
    fs::remove_dir_all(tmp).unwrap();
}

/// The zip of `fixtures/s10/pack_archive`, as Windows PowerShell 5.1's `Compress-Archive` wrote it
/// from the folder beside it (pack `example` 1.0.0 in one top folder, `\` between names, DEFLATE).
/// Test code reads the data file; the fixture code of `hbs_files` is for its own `tests/` only.
const COMPRESSED: &[u8] =
    include_bytes!("../../../../../fixtures/s10/pack_archive/compress-archive.zip");

/// ADR 0060: an archive is inspected and installed with its SHA-256. Without it, or with
/// another, nothing is read further and nothing is left; a refused zip leaves no staging folder
/// and no user place; with it the inspection names the archive (place `input`, subject
/// `archive`), the install publishes the listed files in the user place, and the staging folder
/// is gone after each. A permission is for the installed folder, never the archive. Catches a
/// staging folder left behind, an archive installed without its digest, the report naming the
/// gone staging folder, and an archive permitted.
#[test]
fn an_archive_is_inspected_and_installed_only_with_its_digest_and_leaves_no_staging() {
    use hbs_wire::control::{DigestMatch, DigestSubject};
    let tmp = hbs_testkit::scratch_dir("pack-archive");
    let install = Install::beside(&tmp.join("hbs.exe")).with_user_packs(tmp.join("user"));
    let root = StoreRoot::new(tmp.join("store")).unwrap();
    let archive = tmp.join("example-1.0.0.zip");
    fs::write(&archive, COMPRESSED).unwrap();
    let digest = hbs_files::digest(COMPRESSED);
    let stated = |op: Op, digest: Option<&str>| PackAction {
        operation: Known::Known(op),
        expected_digest: digest.map(str::to_owned),
        ..ask(&archive)
    };
    for op in [Op::Inspect, Op::Install] {
        assert_eq!(
            words(apply(&stated(op, None), &install, &root).unwrap_err()),
            "Unavailable (no expected digest)"
        );
    }
    let other = hbs_files::digest(b"EXAMPLE");
    assert_eq!(
        words(apply(&stated(Op::Inspect, Some(other.as_str())), &install, &root).unwrap_err()),
        format!(
            "Digest mismatch: expected {}, actual {}",
            other.as_str(),
            digest.as_str()
        )
    );
    assert!(left(&tmp).is_empty());
    let seen = apply(&stated(Op::Inspect, Some(digest.as_str())), &install, &root).unwrap();
    assert_eq!(seen.folder, archive.to_str().unwrap());
    assert_eq!(seen.place, Known::Known(ReportPlace::Input));
    assert_eq!(seen.state, Known::Known(ReportState::NotEnabled));
    let same = DigestMatch {
        subject: Known::Known(DigestSubject::Archive),
        digest: digest.as_str().into(),
    };
    assert_eq!(seen.digest_match.as_ref(), Some(&same));
    assert_eq!(seen.inspection.as_ref().unwrap().files.len(), 3);
    assert!(left(&tmp).is_empty(), "{:?}", left(&tmp));
    for op in [Op::Enable, Op::Develop, Op::Disable] {
        let mut asked = stated(op, Some(digest.as_str()));
        asked.expected = Some(seen.pin.clone());
        asked.confirmation = Some("example".into());
        assert_eq!(
            words(apply(&asked, &install, &root).unwrap_err()),
            "an archive is inspected and installed; permit the installed folder"
        );
    }
    let mut asked = stated(Op::Install, Some(digest.as_str()));
    asked.expected = Some(seen.pin.clone());
    let installed = apply(&asked, &install, &root).unwrap();
    let folder = tmp.join("user/example/1.0.0");
    assert_eq!(Path::new(&installed.folder), folder);
    assert_eq!(installed.pin, seen.pin);
    assert_eq!(installed.digest_match, Some(same));
    assert_eq!(
        fs::read(folder.join("sub/data.txt")).unwrap(),
        b"EXAMPLE0001\n"
    );
    assert_eq!(left(&tmp), ["user"]);
    // A refused zip, its digest stated: nothing more in the user place, no staging folder. The
    // same bytes with the encryption flag of the first central record, then cut short.
    let central = COMPRESSED
        .windows(4)
        .position(|w| w == b"PK\x01\x02")
        .unwrap();
    let mut encrypted = COMPRESSED.to_vec();
    encrypted[central + 8] |= 1;
    for (case, bytes) in [
        ("encrypted", encrypted),
        ("cut", COMPRESSED[..COMPRESSED.len() - 30].to_vec()),
    ] {
        fs::write(&archive, &bytes).unwrap();
        let digest = hbs_files::digest(&bytes);
        let error =
            words(apply(&stated(Op::Inspect, Some(digest.as_str())), &install, &root).unwrap_err());
        assert!(
            error.starts_with("pack archive refused: "),
            "{case}: {error}"
        );
        assert_eq!(left(&tmp), ["user"], "{case}");
        assert_eq!(fs::read_dir(tmp.join("user/example")).unwrap().count(), 1);
    }
    fs::remove_dir_all(tmp).unwrap();
}

/// F2 of the PKX review: the engine's refusal of an archive whose entry name holds an escape
/// sequence and 60 000 bytes more fits the control line (`hbs_rpc::MAX_LINE_BYTES`, 256 KiB)
/// with room to spare, and neither language of its reason holds the escape byte: the name is
/// said in its escaped form and cut with its length. The zip is written by hand here, one central
/// record and the end record: it is refused at the name, before any local record is read.
/// Catches a refusal that grows with the name (the reply the channel would cut) and an escape
/// byte sent to the app's screen.
#[test]
fn an_archive_refusal_of_a_long_name_fits_the_control_line() {
    let name = [b"\x1b[2J".as_slice(), &[b'a'; 60_000]].concat();
    let mut bytes = 0x0201_4b50u32.to_le_bytes().to_vec();
    // Made by and needed (20), flags, method, time, date, CRC and the two sizes: all 0.
    bytes.extend_from_slice(&[20, 0, 20, 0]);
    bytes.extend_from_slice(&[0; 20]);
    bytes.extend_from_slice(&(name.len() as u16).to_le_bytes());
    // Extra, comment, disk, internal and external attributes, local offset: all 0.
    bytes.extend_from_slice(&[0; 16]);
    bytes.extend_from_slice(&name);
    let size = bytes.len() as u32;
    bytes.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    bytes.extend_from_slice(&[0, 0, 0, 0, 1, 0, 1, 0]);
    bytes.extend_from_slice(&size.to_le_bytes());
    bytes.extend_from_slice(&[0; 6]);
    let tmp = hbs_testkit::scratch_dir("pack-archive-name");
    let install = Install::beside(&tmp.join("hbs.exe")).with_user_packs(tmp.join("user"));
    let root = StoreRoot::new(tmp.join("store")).unwrap();
    let archive = tmp.join("long.zip");
    fs::write(&archive, &bytes).unwrap();
    let asked = PackAction {
        expected_digest: Some(hbs_files::digest(&bytes).as_str().into()),
        ..ask(&archive)
    };
    let error = apply(&asked, &install, &root).unwrap_err();
    let crate::bench::service::Response::Error(kind, detail, Some(reason)) =
        crate::bench::service::Response::refusal(&error)
    else {
        panic!("{error:?}");
    };
    for text in [&reason.english, &reason.korean] {
        assert!(!text.contains('\u{1b}'), "{text}");
        assert!(text.len() < 4 * 1024, "{}", text.len());
        assert!(text.contains("⟨U+001B⟩[2Jaaa"), "{text}");
    }
    assert!(reason.english.contains("(cut: the name has 60004 bytes)"));
    assert!(reason.korean.contains("(잘림: 이름은 60004바이트)"));
    let object = hbs_wire::control::ErrorObject {
        code: kind.code(),
        message: kind.as_str().to_owned(),
        data: hbs_wire::control::ErrorData {
            kind: Known::Known(kind),
            detail,
            reason: Some(Box::new(hbs_wire::control::ErrorReason {
                english: reason.english,
                korean: reason.korean,
            })),
        },
    };
    let line = object.encode().unwrap();
    assert!(
        line.get().len() < hbs_rpc::MAX_LINE_BYTES / 16,
        "{}",
        line.get().len()
    );
    assert!(left(&tmp).is_empty(), "{:?}", left(&tmp));
    fs::remove_dir_all(tmp).unwrap();
}

/// Package REV-HINT (R-11): the refusals of `pack.manage` the person can fix say the next step,
/// after the reason they had, with the places this engine uses: a folder in no place names the
/// user place's `<id>\<version>` and the chosen project's pack place, or that place's form when
/// no project is chosen; the same version installed again names the installed folder; a wrong
/// confirmation names the id; `develop` of a user-place pack names the project place; an
/// interpreter path for a pack that declares none says to give none. A disable of a folder in no
/// place has nothing to revoke and no next step. Catches a hint with another place than the code uses, a hint on a refusal
/// nothing can fix, and a changed reason.
#[test]
fn refusals_a_person_can_fix_name_the_next_step() {
    let tmp = hbs_testkit::scratch_dir("pack-next-step");
    let user = tmp.join("user");
    let install = Install::beside(&tmp.join("hbs.exe")).with_user_packs(user.clone());
    let root = StoreRoot::new(tmp.join("store")).unwrap();
    let dir = tmp.join("example");
    source(&dir);
    let project = tmp.join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(hbs_files::PROJECT_FILE), "schema = 1\n").unwrap();
    let pin = apply(&ask(&dir), &install, &root).unwrap().pin;
    let act = |op: Op, folder: &Path, chosen: Option<&Path>| PackAction {
        operation: Known::Known(op),
        expected: Some(pin.clone()),
        confirmation: Some("example".into()),
        project: chosen.map(|p| p.to_str().unwrap().into()),
        ..ask(folder)
    };
    let refused = |action: &PackAction| words(apply(action, &install, &root).unwrap_err());
    let installed_at = user.join("example").join("1.0.0");
    let reason = "a user or project pack location is required";
    assert_eq!(
        refused(&act(Op::Enable, &dir, Some(&project))),
        format!(
            "{reason} · Next step: install it in the user pack location (hbs pack digest {d}, then hbs pack install {d} --expect <that digest>) and run hbs pack enable {u}, or copy it to the project pack location {p} and run hbs pack enable {p}",
            d = shown(&dir),
            u = shown(&installed_at),
            p = shown(&hbs_files::project_pack_place(&project).join("example"))
        )
    );
    assert_eq!(
        refused(&act(Op::Develop, &dir, None)),
        format!(
            r"{reason} · Next step: copy it to the project pack location <project folder>\.hbstudio\packs\example and run hbs pack dev <project folder>\.hbstudio\packs\example"
        )
    );
    // A disable has nothing to revoke there: the reason alone.
    assert_eq!(refused(&act(Op::Disable, &dir, None)), reason);
    // The same version installed twice: the installed folder.
    apply(&act(Op::Install, &dir, None), &install, &root).unwrap();
    assert_eq!(
        refused(&act(Op::Install, &dir, None)),
        format!(
            "conflicts with an installed version of the pack · Next step: installed version: {i}; permit that folder (hbs pack enable {i}), or raise the version in pack.toml to install changed files",
            i = shown(&installed_at)
        )
    );
    let wrong = PackAction {
        confirmation: Some("other".into()),
        ..act(Op::Enable, &installed_at, None)
    };
    assert_eq!(
        refused(&wrong),
        "type the pack id exactly to permit it · Next step: enter the pack id exactly: example"
    );
    assert_eq!(
        refused(&act(Op::Develop, &installed_at, Some(&project))),
        format!(
            "marking a pack in development needs a pack folder of the current project · Next step: permit this folder as it is (hbs pack enable {i}), or copy it to the project pack location {p} and run hbs pack dev {p}",
            i = shown(&installed_at),
            p = shown(&hbs_files::project_pack_place(&project).join("example"))
        )
    );
    let interpreter = PackAction {
        interpreter: Some(tmp.join("python.exe").to_str().unwrap().into()),
        ..act(Op::Enable, &installed_at, None)
    };
    assert_eq!(
        refused(&interpreter),
        format!(
            "the interpreter declaration and the given absolute path must agree · Next step: the pack declares no interpreter: run hbs pack enable {} without --interpreter",
            shown(&installed_at)
        )
    );
    // Nothing was permitted on the way.
    assert!(
        TrustReader::open(root.clone())
            .unwrap()
            .read_trust()
            .unwrap()
            .entries
            .is_empty()
    );
    fs::remove_dir_all(tmp).unwrap();
}

/// A path as the next step writes it in a command: quoted when it holds a space.
fn shown(path: &Path) -> String {
    let text = path.display().to_string();
    if text.contains(' ') {
        format!("\"{text}\"")
    } else {
        text
    }
}

/// Package UXR-W3H (`hbs_wire.md` "UXR-C4", `template`): a template directly below the
/// installation's own `templates\` is placed in the project's pack place with its listed files
/// and answered with the inspection of the placed folder (`project`, `not_enabled`), no trust
/// written; the same place again is refused naming the folder and changes nothing; a folder
/// outside `templates\`, a request without a project, one with another member, and a template
/// whose manifest does not read are refused with nothing written. Catches the received path
/// trusted, a place over an existing folder, a placed template allowed, and a refusal that left
/// a folder behind.
#[test]
fn a_shipped_template_is_placed_in_the_project_once_and_is_not_allowed() {
    let tmp = hbs_testkit::scratch_dir("pack-template");
    let install = Install::beside(&tmp.join("hbs.exe")).with_user_packs(tmp.join("user"));
    let root = StoreRoot::new(tmp.join("store")).unwrap();
    let shipped = install.templates().join("example");
    source(&shipped);
    let project = tmp.join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(hbs_files::PROJECT_FILE), "schema = 1\n").unwrap();
    let place = hbs_files::project_pack_place(&project);
    let template = |folder: &Path, project: Option<&Path>| PackAction {
        operation: Known::Known(Op::Template),
        project: project.map(|p| p.to_str().unwrap().into()),
        ..ask(folder)
    };
    let trust = || {
        TrustReader::open(root.clone())
            .unwrap()
            .read_trust()
            .unwrap()
            .entries
    };
    // Refused before anything is written.
    let outside = tmp.join("example");
    source(&outside);
    assert_eq!(
        words(apply(&template(&outside, Some(&project)), &install, &root).unwrap_err()),
        "not a template folder of this installation"
    );
    let around = install.templates().join("..").join("example");
    assert!(apply(&template(&around, Some(&project)), &install, &root).is_err());
    assert!(
        apply(
            &template(install.templates(), Some(&project)),
            &install,
            &root
        )
        .is_err()
    );
    assert_eq!(
        words(apply(&template(&shipped, None), &install, &root).unwrap_err()),
        "a project is required to place a template"
    );
    let stated = PackAction {
        confirmation: Some("example".into()),
        ..template(&shipped, Some(&project))
    };
    assert_eq!(
        words(apply(&stated, &install, &root).unwrap_err()),
        "a template is placed with its folder and the project only"
    );
    let broken = install.templates().join("broken");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("pack.toml"), "id = \n").unwrap();
    assert!(apply(&template(&broken, Some(&project)), &install, &root).is_err());
    assert!(!place.exists(), "a refusal left the project pack location");
    // Placed: the listed files, the report of the placed folder, no permission.
    let placed = apply(&template(&shipped, Some(&project)), &install, &root).unwrap();
    let folder = place.join("example");
    assert_eq!(Path::new(&placed.folder), folder);
    assert_eq!(placed.place, Known::Known(ReportPlace::Project));
    assert_eq!(placed.state, Known::Known(ReportState::NotEnabled));
    assert!(placed.grant.is_none());
    assert_eq!(fs::read(folder.join("notes.bin")).unwrap(), b"listed");
    assert_eq!(
        fs::read(folder.join("pack.toml")).unwrap(),
        fs::read(shipped.join("pack.toml")).unwrap()
    );
    assert!(!folder.join("outside.bin").exists());
    assert!(trust().is_empty());
    // Never over what is there.
    fs::write(folder.join("notes.bin"), b"edited").unwrap();
    let again = apply(&template(&shipped, Some(&project)), &install, &root).unwrap_err();
    let CliError::Pack { path, detail } = again else {
        panic!("not a pack refusal")
    };
    assert_eq!(path, folder);
    assert_eq!(
        (detail.english.as_str(), detail.korean.as_str()),
        (
            "already in the project pack location",
            "프로젝트 팩 자리에 이미 있음"
        )
    );
    assert_eq!(fs::read(folder.join("notes.bin")).unwrap(), b"edited");
    assert!(trust().is_empty());
    fs::remove_dir_all(tmp).unwrap();
}

fn pack_toml(files: &[&str]) -> String {
    let files = files
        .iter()
        .map(|f| format!("\"{f}\""))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "id = \"example\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [{files}]\n"
    )
}

/// Package UXR-W3O (ACC-7.50): allowing keeps each listed file's digest, and a pack changed since
/// says which files were modified, added and removed with both digests, the files of now in the
/// manifest's order and then the ones gone. A grant without file digests (one of before) says
/// nothing of the files, and allowing again ends the list. Catches the digests not kept by a
/// grant, a change of the wrong kind or with the digests swapped, an unchanged file listed, the
/// files of an old grant made up (every file "added"), and a list beside another state.
#[test]
fn a_changed_pack_names_the_files_changed_since_it_was_allowed() {
    let tmp = hbs_testkit::scratch_dir("pack-changed-files");
    let install = Install::beside(&tmp.join("hbs.exe")).with_user_packs(tmp.join("user"));
    let root = StoreRoot::new(tmp.join("store")).unwrap();
    let folder = tmp.join("user/example/1.0.0");
    fs::create_dir_all(&folder).unwrap();
    let then = pack_toml(&["pack.toml", "kept.bin", "edited.bin", "gone.bin"]);
    let write = |name: &str, bytes: &[u8]| fs::write(folder.join(name), bytes).unwrap();
    write("pack.toml", then.as_bytes());
    for name in ["kept.bin", "edited.bin", "gone.bin"] {
        write(name, name.as_bytes());
    }
    let enable = || {
        let seen = apply(&ask(&folder), &install, &root).unwrap();
        apply(
            &PackAction {
                operation: Known::Known(Op::Enable),
                expected: Some(seen.pin),
                confirmation: Some("example".into()),
                ..ask(&folder)
            },
            &install,
            &root,
        )
        .unwrap()
    };
    let allowed = enable();
    assert_eq!(allowed.state, Known::Known(ReportState::Enabled));
    assert_eq!(allowed.changes, None);
    let now = pack_toml(&["pack.toml", "added.bin", "kept.bin", "edited.bin"]);
    write("pack.toml", now.as_bytes());
    write("edited.bin", b"edited");
    write("added.bin", b"added");
    let digest = |bytes: &[u8]| Some(hbs_files::digest(bytes).as_str().to_owned());
    let change =
        |path: &str, change, granted: Option<String>, current: Option<String>| FileChange {
            path: path.into(),
            change: Known::Known(change),
            granted,
            current,
        };
    let seen = apply(&ask(&folder), &install, &root).unwrap();
    assert_eq!(seen.state, Known::Known(ReportState::Changed));
    assert_eq!(seen.grant.as_ref().unwrap().pin, allowed.pin);
    assert_eq!(
        seen.changes,
        Some((
            vec![
                change(
                    "pack.toml",
                    FileChangeKind::Modified,
                    digest(then.as_bytes()),
                    digest(now.as_bytes()),
                ),
                change("added.bin", FileChangeKind::Added, None, digest(b"added")),
                change(
                    "edited.bin",
                    FileChangeKind::Modified,
                    digest(b"edited.bin"),
                    digest(b"edited"),
                ),
                change(
                    "gone.bin",
                    FileChangeKind::Removed,
                    digest(b"gone.bin"),
                    None
                ),
            ],
            0
        ))
    );
    // The same grant as a record of before the member.
    let entry = TrustReader::open(root.clone())
        .unwrap()
        .read_trust()
        .unwrap()
        .entries
        .remove(0);
    assert!(entry.listed_files.is_some());
    MachineStore::open_writer(root.clone())
        .unwrap()
        .enable_pack(TrustEntry {
            listed_files: None,
            ..entry
        })
        .unwrap();
    let old = apply(&ask(&folder), &install, &root).unwrap();
    assert_eq!(old.state, Known::Known(ReportState::Changed));
    assert_eq!(old.changes, None);
    let again = enable();
    assert_eq!(again.state, Known::Known(ReportState::Enabled));
    assert_eq!(again.changes, None);
    // Past the bound the files are counted.
    let names = (0..FILE_CHANGES_MAX + 3)
        .map(|i| format!("more-{i}.bin"))
        .collect::<Vec<_>>();
    for name in &names {
        write(name, b"more");
    }
    let mut listed = vec!["pack.toml"];
    listed.extend(names.iter().map(String::as_str));
    write("pack.toml", pack_toml(&listed).as_bytes());
    let (files, omitted) = apply(&ask(&folder), &install, &root)
        .unwrap()
        .changes
        .unwrap();
    // pack.toml, the new files, and the three that are listed no more.
    assert_eq!(files.len(), FILE_CHANGES_MAX);
    assert_eq!(omitted, 1 + 3 + 3);
    fs::remove_dir_all(tmp).unwrap();
}

/// A report too long for the control reply's line counts what it cannot list instead of being
/// refused: the conformance failure of the most bytes first, so that the others stay listed.
/// Catches a long failure that makes the whole answer (and the verdict with it) fail, a failure
/// dropped uncounted, and the short ones dropped for the long one.
#[test]
fn a_report_too_long_for_its_line_counts_the_failures_it_drops() {
    use hbs_wire::control::{
        ConformanceDetail, ConformanceFailure, ConformanceResult, ConformanceVerdict,
    };
    let tmp = hbs_testkit::scratch_dir("pack-long-report");
    let install = Install::beside(&tmp.join("hbs.exe"));
    let root = StoreRoot::new(tmp.join("store")).unwrap();
    let dir = tmp.join("example");
    source(&dir);
    let mut report = apply(&ask(&dir), &install, &root).unwrap();
    let failure = |vector: &str, bytes: usize| ConformanceFailure {
        driver: "example".into(),
        device_type: "relay@1".into(),
        capability: "base".into(),
        vector: vector.into(),
        step: 0,
        detail: ConformanceDetail {
            kind: "conformance_failed".into(),
            text: LocalizedText::raw("EXAMPLE".into()),
        },
        sent: Some(vec![0; bytes]),
        received: None,
    };
    report.conformance = Some(ConformanceResult {
        verdict: Known::Known(ConformanceVerdict::Failed),
        failures: vec![
            failure("first", 3),
            failure("long", hbs_rpc::MAX_LINE_BYTES),
            failure("last", 3),
        ],
        failures_omitted: 2,
        notes: vec![],
    });
    fit(&mut report, &dir).unwrap();
    let found = report.conformance.unwrap();
    assert_eq!(
        found
            .failures
            .iter()
            .map(|f| f.vector.as_str())
            .collect::<Vec<_>>(),
        ["first", "last"]
    );
    assert_eq!(found.failures_omitted, 3);
    fs::remove_dir_all(tmp).unwrap();
}

/// Fix round 1, F3: the conformance test starts the interpreter of the permission record, so a
/// request that names another one is refused with both paths, in both languages, before anything
/// runs; the recorded one, or none, goes on to the test's own checks (here a driver without an
/// independent peer). Catches a test run with the recorded interpreter whose answer shows the
/// typed one, and a refusal of the recorded path.
#[test]
fn a_conformance_test_refuses_another_interpreter_than_the_permitted() {
    let tmp = hbs_testkit::scratch_dir("pack-test-interpreter");
    let install = Install::beside(&tmp.join("hbs.exe")).with_user_packs(tmp.join("user"));
    let root = StoreRoot::new(tmp.join("store")).unwrap();
    let folder = tmp.join("user/example/1.0.0");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("pack.toml"),
        format!(
            "{}\n[[driver]]\nid = \"example.relay\"\nimplements = [\"relay@1\"]\ntransports = [\"tcp\"]\nidentify = \"none\"\nrun = {{ interpreter = \"python\", args = [\"adapter.py\"] }}\n",
            pack_toml(&["pack.toml", "adapter.py"])
        ),
    )
    .unwrap();
    fs::write(folder.join("adapter.py"), b"# example\n").unwrap();
    let seen = apply(&ask(&folder), &install, &root).unwrap();
    assert!(seen.inspection.as_ref().unwrap().needs_interpreter);
    let permitted = tmp.join("permitted.exe");
    let other = tmp.join("other.exe");
    MachineStore::open_writer(root.clone())
        .unwrap()
        .enable_pack(TrustEntry {
            pack: hbs_schema::TypeName::new("example").unwrap(),
            version: hbs_bench::Version {
                major: 1,
                minor: 0,
                patch: 0,
            },
            place: PackPlace::User,
            digest: Digest::new(&seen.pin.digest).unwrap(),
            interpreter: Some(permitted.clone()),
            development_folder: None,
            listed_files: None,
        })
        .unwrap();
    let test = |interpreter: Option<&Path>| {
        let refused = apply(
            &PackAction {
                operation: Known::Known(Op::Test),
                expected: Some(seen.pin.clone()),
                interpreter: interpreter.map(|p| p.to_str().unwrap().into()),
                ..ask(&folder)
            },
            &install,
            &root,
        )
        .unwrap_err();
        let CliError::Pack { detail, .. } = refused else {
            panic!("not a pack refusal: {refused:?}")
        };
        detail
    };
    let refused = test(Some(&other));
    for text in [&refused.english, &refused.korean] {
        assert!(
            text.contains(&permitted.display().to_string())
                && text.contains(&other.display().to_string()),
            "{text}"
        );
    }
    assert!(
        refused
            .english
            .starts_with("the given interpreter differs from the permission record's")
            && refused
                .korean
                .starts_with("준 인터프리터가 허용 기록과 다름"),
        "{refused:?}"
    );
    for same in [Some(permitted.as_path()), None] {
        let refused = test(same);
        assert!(
            refused
                .english
                .contains("no independent conformance peer declared"),
            "{refused:?}"
        );
    }
    fs::remove_dir_all(tmp).unwrap();
}

/// Fix round 1, F4: a grant keeps the digests of up to 1024 listed files and none of a pack of
/// more, so that no pack's list fills the trust file to its limit. Catches the bound dropped or
/// moved, and a list cut at it (files left out would read as added later).
#[test]
fn a_grant_keeps_the_digests_of_at_most_1024_files() {
    let files = |n: usize| {
        (0..n)
            .map(|i| {
                let file = hbs_files::InputFile {
                    path: PathBuf::from("EXAMPLE"),
                    bytes: Vec::new(),
                    digest: hbs_files::digest(b"EXAMPLE"),
                };
                (format!("file-{i}.bin"), file)
            })
            .collect::<Vec<_>>()
    };
    let kept = |n: usize| crate::packs::granted_files(&files(n)).map(|kept| kept.len());
    assert_eq!(kept(0), Some(0));
    assert_eq!(kept(1024), Some(1024));
    assert_eq!(kept(1025), None);
}

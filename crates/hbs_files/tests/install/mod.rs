use hbs_files::executable_pack::{Files, INSTALL_BYTES_MAX, INSTALL_MEMBERS_MAX};
use std::{fs, path::Path};
fn manifest(folder: &Path, paths: &[String]) -> std::io::Result<()> {
    let mut members = String::from("\"pack.toml\"");
    for p in paths {
        members.push_str(&format!(",\"{p}\""));
    }
    fs::write(
        folder.join("pack.toml"),
        format!(
            "id = \"example\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [{members}]\n"
        ),
    )
}
#[test]
fn install_rejects_count_and_size_before_reading_the_member_bodies() {
    let root = hbs_testkit::scratch_dir("install-budget");
    let many = (0..INSTALL_MEMBERS_MAX)
        .map(|i| format!("member{i}"))
        .collect::<Vec<_>>();
    manifest(&root, &many).unwrap();
    assert!(
        Files::for_install(&root)
            .unwrap_err()
            .contains("install list exceeds its limit")
    );
    let names = (0..4).map(|i| format!("part{i}")).collect::<Vec<_>>();
    manifest(&root, &names).unwrap();
    for name in &names {
        fs::File::create(root.join(name))
            .unwrap()
            .set_len(INSTALL_BYTES_MAX / 4)
            .unwrap();
    }
    // Lock bytes while allowing metadata reads. Moving the total-size check after
    // payload loading would return a read error instead of the installation limit.
    let locked = fs::File::open(root.join(&names[0])).unwrap();
    locked.try_lock().unwrap();
    assert!(
        Files::for_install(&root)
            .unwrap_err()
            .contains("exceeds its total byte limit")
    );
    drop(locked);
    manifest(&root, &names[..1]).unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(root.join(&names[0]))
        .unwrap()
        .set_len(hbs_files::PACK_PAYLOAD_LIMITS.bytes + 1)
        .unwrap();
    assert!(
        Files::for_install(&root)
            .unwrap_err()
            .contains("limit 67108864 bytes")
    );
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn install_refuses_windows_aliases_and_directory_traversal_before_opening_the_member() {
    let root = hbs_testkit::scratch_dir("install-paths");
    for name in [
        "../outside",
        "C:/example/outside",
        "notes.",
        "sub/NUL.txt",
        "sub/COM1",
        "sub/LPT¹.log",
        "notes:other",
        "sub/file ",
    ] {
        manifest(&root, &[name.into()]).unwrap();
        let error = Files::for_install(&root).unwrap_err();
        assert!(!error.contains("pin pack path"), "{name}: {error}");
    }
    manifest(&root, &["Part.txt".into(), "part.txt".into()]).unwrap();
    assert!(
        Files::for_install(&root)
            .unwrap_err()
            .contains("file path that cannot be installed")
    );
    fs::remove_dir_all(root).unwrap();
}

#[cfg(windows)]
#[test]
fn pack_publication_preserves_each_aligned_unicode_destination_and_refuses_collisions() {
    let root = hbs_testkit::scratch_dir("install-unicode");
    let source = root.join("example");
    fs::create_dir(&source).unwrap();
    manifest(&source, &["notes.bin".into()]).unwrap();
    fs::write(source.join("notes.bin"), b"listed").unwrap();
    let pack = Files::for_install(&source).unwrap();
    for n in 0..4 {
        let user = root.join(format!("사용자🧪{}", "x".repeat(n)));
        let target = user.join("example").join("1.0.0");
        assert_eq!(pack.install_to(&user).unwrap(), target);
        let member = target.join("notes.bin");
        assert_eq!(fs::read(&member).unwrap(), b"listed");
        fs::write(&member, b"existing").unwrap();
        assert!(pack.install_to(&user).is_err());
        assert_eq!(fs::read(&member).unwrap(), b"existing");
    }
    drop(pack);
    fs::remove_dir_all(root).unwrap();
}

/// Package FU-LIM, judgment 1: an exceeded limit became a value (`InputError::Limit`), and these
/// English words keep their bytes, the limit's English words as the `detail` of a `Read`, since
/// they reach a run's record (a code command's `code-host-unavailable` subject, a driver's words
/// of its failed start). Written by hand. Catches the words following the new value's `Debug`
/// form (`Limit { .., exceeded: Bytes { .. } }`), which would change a record's bytes.
#[test]
fn a_pack_manifest_and_a_vendor_library_over_their_limits_keep_the_words_of_before() {
    use hbs_files::executable_pack::VendorLibrary;
    let root = hbs_testkit::scratch_dir("install-limit-words");
    fs::write(root.join("pack.toml"), vec![b'#'; 1_048_577]).unwrap();
    assert_eq!(
        Files::read(&root).unwrap_err(),
        format!(
            "pack manifest: Read {{ path: {:?}, detail: \"Unavailable (input limit): size 1048577 bytes, limit 1048576 bytes\" }}",
            root.join("pack.toml")
        )
    );
    let library = root.join("vendor.dll");
    fs::File::create(&library)
        .unwrap()
        .set_len(hbs_files::PACK_PAYLOAD_LIMITS.bytes + 1)
        .unwrap();
    let expected = hbs_files::digest(b"EXAMPLE");
    let Err(words) = VendorLibrary::pin(&library, &expected) else {
        panic!("a library over its limit is pinned");
    };
    assert_eq!(
        words,
        format!(
            "vendor DLL identity: Read {{ path: {library:?}, detail: \"Unavailable (input limit): size 67108865 bytes, limit 67108864 bytes\" }}"
        )
    );
    fs::remove_dir_all(root).unwrap();
}

#[cfg(windows)]
#[test]
fn inspection_pins_directory_names_and_refuses_links_at_the_pack_and_member_parents() {
    use std::os::windows::fs::{OpenOptionsExt, symlink_dir};
    let root = hbs_testkit::scratch_dir("install-guards");
    let source = root.join("source");
    let actual = root.join("files");
    fs::create_dir(&source).unwrap();
    fs::create_dir(&actual).unwrap();
    fs::write(actual.join("member.bin"), b"fixture").unwrap();
    manifest(&source, &["sub/member.bin".into()]).unwrap();
    let sub = source.join("sub");
    symlink_dir(&actual, &sub).unwrap();
    assert!(Files::for_install(&source).unwrap_err().contains("linked"));
    fs::remove_dir(&sub).unwrap();
    fs::rename(&actual, &sub).unwrap();
    let alias = root.join("alias");
    symlink_dir(&source, &alias).unwrap();
    assert!(Files::for_install(&alias).unwrap_err().contains("linked"));
    fs::remove_dir(&alias).unwrap();
    let selection = Files::for_install(&source).unwrap();
    for path in [&source, &sub] {
        let error = fs::OpenOptions::new()
            .access_mode(0x10000)
            .share_mode(7)
            .custom_flags(0x02000000)
            .open(path)
            .unwrap_err();
        assert_eq!(error.raw_os_error(), Some(32));
    }
    drop(selection);
    assert_eq!(fs::read(sub.join("member.bin")).unwrap(), b"fixture");
    fs::remove_dir_all(root).unwrap();
}

/// Package UXR-W3H: a pack folder placed in a project's pack place lands at `<place>\<id>`, no
/// version level, every listed file with its bytes and nothing else; a second place is refused
/// with the folder named and changes nothing; a folder whose install list cannot be installed
/// places nothing. Catches a version level added, an unlisted file copied, an existing folder
/// replaced or merged into, and a refused list that left a folder behind.
#[cfg(windows)]
#[test]
fn a_pack_is_placed_in_the_project_pack_place_once_and_never_replaced() {
    use hbs_files::executable_pack::InstallRefusal;
    let root = hbs_testkit::scratch_dir("place-project");
    let source = root.join("template");
    fs::create_dir(&source).unwrap();
    manifest(&source, &["notes.bin".into(), "sub/more.bin".into()]).unwrap();
    fs::write(source.join("notes.bin"), b"listed").unwrap();
    fs::create_dir(source.join("sub")).unwrap();
    fs::write(source.join("sub").join("more.bin"), b"more").unwrap();
    fs::write(source.join("unlisted.bin"), b"not listed").unwrap();
    let place = root.join("project").join(".hbstudio").join("packs");
    let pack = Files::for_install(&source).unwrap();
    let target = place.join("example");
    assert_eq!(pack.place_in_project(&place).unwrap(), target);
    assert_eq!(
        fs::read(target.join("pack.toml")).unwrap(),
        fs::read(source.join("pack.toml")).unwrap()
    );
    assert_eq!(fs::read(target.join("notes.bin")).unwrap(), b"listed");
    assert_eq!(
        fs::read(target.join("sub").join("more.bin")).unwrap(),
        b"more"
    );
    assert!(!target.join("unlisted.bin").exists());
    let mut names: Vec<_> = fs::read_dir(&place)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["example"]);
    // Nothing of the staging is left beside the place.
    let beside: Vec<_> = fs::read_dir(place.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(beside, ["packs"]);
    fs::write(target.join("notes.bin"), b"edited").unwrap();
    match pack.place_in_project(&place) {
        Err(InstallRefusal::Placed { folder }) => assert_eq!(folder, target),
        other => panic!("placed twice: {other:?}"),
    }
    assert_eq!(fs::read(target.join("notes.bin")).unwrap(), b"edited");
    assert_eq!(
        InstallRefusal::Placed {
            folder: target.clone()
        }
        .text()
        .korean,
        "프로젝트 팩 자리에 이미 있음"
    );
    drop(pack);
    // A relative place is refused before anything is made.
    let other = root.join("other");
    fs::create_dir(&other).unwrap();
    manifest(&other, &[]).unwrap();
    let small = Files::for_install(&other).unwrap();
    assert!(
        small
            .place_in_project(Path::new(r"project\.hbstudio\packs"))
            .is_err()
    );
    drop(small);
    fs::remove_dir_all(root).unwrap();
}

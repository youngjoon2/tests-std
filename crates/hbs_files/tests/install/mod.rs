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
    assert!(Files::for_install(&root).unwrap_err().contains("목록 상한"));
    let names = (0..4).map(|i| format!("part{i}")).collect::<Vec<_>>();
    manifest(&root, &names).unwrap();
    for name in &names {
        fs::File::create(root.join(name))
            .unwrap()
            .set_len(INSTALL_BYTES_MAX / 4)
            .unwrap();
    }
    assert!(
        Files::for_install(&root)
            .unwrap_err()
            .contains("전체 바이트 상한")
    );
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
            .contains("한도 67108864바이트")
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
    assert!(Files::for_install(&root).unwrap_err().contains("파일 경로"));
    fs::remove_dir_all(root).unwrap();
}

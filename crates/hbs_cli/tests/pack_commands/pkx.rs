//! Package PKX (ADR 0060, DRAFT-2 3.6 PKX-N): `hbs pack digest | install --expect | dev |
//! disable`, through the functions `hbs.exe` calls, with a PC store below the case folder (the
//! real `hbs.exe` writes this PC's store, which no test may write). The console language is
//! Korean, as the other tests of this executable select it.
use super::support;
use hbs_cli::{
    Install, PackDigestCode, PackDigestRequest, PackDisableCode, PackDisableRequest,
    PackEnableCode, PackEnableRequest, PackInstallCode, PackInstallRequest, PackListCode,
    PackListRequest, pack_develop, pack_digest, pack_disable, pack_install, pack_list,
};
use hbs_files::fixtures::zip::{ZipEntry, manifest, zip};
use hbs_machine_store::read::{StoreRoot, TrustReader};
use std::{
    fs,
    io::Cursor,
    path::{Path, PathBuf},
};

fn korean() {
    hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
}

struct Case {
    root: PathBuf,
    install: Install,
    store: StoreRoot,
    project: PathBuf,
}

impl Case {
    fn new(name: &str) -> Self {
        korean();
        let root = hbs_testkit::scratch_dir(name);
        let installed = root.join("installed");
        support::product_packs(&installed);
        let project = root.join("project");
        support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
        Self {
            install: Install::beside(&installed.join("hbs.exe")).with_user_packs(root.join("user")),
            store: StoreRoot::new(root.join("machine")).unwrap(),
            project,
            root,
        }
    }
    fn digest(&self, source: &Path) -> (Result<PackDigestCode, String>, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = pack_digest(
            &PackDigestRequest {
                source: source.to_path_buf(),
            },
            &mut out,
            &mut err,
        )
        .map_err(|e| format!("{e:?}"));
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }
    fn install(
        &self,
        source: &Path,
        expected: &hbs_schema::Digest,
    ) -> (PackInstallCode, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = match pack_install(
            &PackInstallRequest {
                source: source.to_path_buf(),
                expected: expected.clone(),
            },
            &self.install,
            &self.store,
            &mut out,
            &mut err,
        ) {
            Ok(code) => code,
            Err(_) => PackInstallCode::Errored,
        };
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }
    fn develop(&self, folder: &Path, typed: &[u8]) -> (PackEnableCode, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = match pack_develop(
            &PackEnableRequest {
                folder: folder.to_path_buf(),
                interpreter: None,
            },
            &self.install,
            &self.store,
            &mut Cursor::new(typed),
            &mut out,
            &mut err,
        ) {
            Ok(code) => code,
            Err(_) => PackEnableCode::Errored,
        };
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }
    fn list(&self) -> String {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(
            pack_list(
                &PackListRequest {
                    project: Some(self.project.clone()),
                },
                &self.install,
                &self.store,
                &mut out,
                &mut err,
            )
            .unwrap(),
            PackListCode::Listed
        );
        String::from_utf8(out).unwrap()
    }
    /// The project's pack `demo`.
    fn demo(&self) -> PathBuf {
        hbs_files::project_pack_place(&self.project).join("demo")
    }
    /// What the case folder holds that an install makes: the user place, any staging folder.
    fn made(&self) -> Vec<String> {
        fs::read_dir(&self.root)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|n| n == "user" || n.starts_with(".hbs-"))
            .collect()
    }
}

/// A pack folder `example` 1.0.0 with one listed file, and its zip.
fn example(root: &Path) -> (PathBuf, PathBuf, Vec<u8>) {
    let folder = root.join("source").join("example");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("pack.toml"), manifest(&["notes.bin"])).unwrap();
    fs::write(folder.join("notes.bin"), b"listed").unwrap();
    let bytes = zip(&[
        ZipEntry::stored("pack.toml", &manifest(&["notes.bin"])),
        ZipEntry::deflated("notes.bin", b"listed"),
    ]);
    let archive = root.join("source").join("example-1.0.0.zip");
    fs::write(&archive, &bytes).unwrap();
    (folder, archive, bytes)
}

/// PKX-N 4 (ADR 0060): `pack digest` gives the folder's pack digest and the zip's SHA-256, one
/// line each; `pack install --expect` with another value is exit 1 with both values and leaves no
/// user place and no staging folder; with the printed value it installs the listed files in the
/// user place, says `다이제스트 일치` and that it is no signature, and that installing is not
/// permitting. Catches an install that ignores `--expect`, compares it with the other digest, or
/// leaves files behind on a mismatch.
#[test]
fn the_stated_digest_binds_what_is_installed_and_a_mismatch_leaves_nothing() {
    let case = Case::new("pkx-install");
    let (folder, archive, bytes) = example(&case.root);
    let (code, printed, err) = case.digest(&folder);
    assert_eq!(code, Ok(PackDigestCode::Printed), "{err}");
    let pack = hbs_schema::Digest::new(printed.trim_end()).unwrap();
    assert_eq!(printed, format!("{}\n", pack.as_str()));
    let (code, printed, err) = case.digest(&archive);
    assert_eq!(code, Ok(PackDigestCode::Printed), "{err}");
    assert_eq!(printed, format!("{}\n", hbs_files::digest(&bytes).as_str()));
    let other = hbs_files::digest(b"EXAMPLE");
    for (source, actual) in [
        (&folder, pack.clone()),
        (&archive, hbs_files::digest(&bytes)),
    ] {
        let (code, out, err) = case.install(source, &other);
        assert_eq!(code, PackInstallCode::DigestMismatch, "{err}");
        assert!(out.is_empty(), "{out}");
        assert_eq!(
            err,
            format!(
                "hbs: 팩 {}: 쓸 수 없음(다이제스트 불일치: 기대 {}, 실제 {})\n",
                source.display(),
                other.as_str(),
                actual.as_str()
            )
        );
        assert!(case.made().is_empty(), "{:?}", case.made());
    }
    let (code, out, err) = case.install(&archive, &hbs_files::digest(&bytes));
    assert_eq!(code, PackInstallCode::Installed, "{err}");
    let installed = case.root.join("user").join("example").join("1.0.0");
    assert_eq!(fs::read(installed.join("notes.bin")).unwrap(), b"listed");
    assert_eq!(
        out,
        format!(
            "팩 example 1.0.0\n다이제스트 일치: {}\n받은 바이트가 이 값의 바이트라는 뜻이다. 누가 만들었는지는 말하지 않는다. 서명이 아니다.\n설치함: {}\n상태: 허용 안 됨 (설치는 허용이 아니다: hbs pack enable {})\n",
            hbs_files::digest(&bytes).as_str(),
            installed.display(),
            installed.display()
        )
    );
    assert_eq!(case.made(), ["user"]);
    // Installing is not permitting: the PC store is not even made.
    assert!(!case.store.as_path().exists());
    // The same version again is refused and the installed bytes stay.
    let (code, _, err) = case.install(&folder, &pack);
    assert_eq!(code, PackInstallCode::Errored, "{err}");
    assert_eq!(fs::read(installed.join("notes.bin")).unwrap(), b"listed");
    fs::remove_dir_all(&case.root).unwrap();
}

/// PKX-N 1 and 2 (ADR 0060): `pack dev` records the folder in development only for a pack
/// folder of a project and only on the exact id; another id or the end of the input writes
/// nothing; a user-place pack and a folder outside both places are refused and write nothing.
/// Catches the development grant written for any folder, or on a wrong confirmation.
#[test]
fn development_is_recorded_only_for_a_project_pack_on_its_exact_id() {
    let case = Case::new("pkx-develop");
    let demo = case.demo();
    for typed in [b"wrong\n".as_slice(), b"demo".as_slice(), b"".as_slice()] {
        let (code, out, _) = case.develop(&demo, typed);
        assert_eq!(code, PackEnableCode::IdMismatch);
        assert!(out.contains("개발 중: "), "{out}");
        assert!(!case.store.as_path().exists());
    }
    // A user-place pack and a folder in no place.
    let (folder, archive, bytes) = example(&case.root);
    let (code, _, err) = case.install(&archive, &hbs_files::digest(&bytes));
    assert_eq!(code, PackInstallCode::Installed, "{err}");
    let user = case.root.join("user").join("example").join("1.0.0");
    for outside in [&user, &folder] {
        let (code, out, err) = case.develop(outside, b"example\n");
        assert_eq!(code, PackEnableCode::Errored, "{}", outside.display());
        assert!(out.is_empty(), "{out}");
        assert!(
            err.starts_with(&format!("hbs: 팩 {}: 쓸 수 없음(", outside.display())),
            "{err}"
        );
        assert!(!case.store.as_path().exists());
    }
    let (code, out, err) = case.develop(&demo, b"demo\r\n");
    assert_eq!(code, PackEnableCode::Enabled, "{err}");
    assert!(
        out.ends_with(&format!("개발 중 기록: {}\n", demo.display())),
        "{out}"
    );
    let trust = TrustReader::open(case.store.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    assert_eq!(trust.entries.len(), 1);
    assert_eq!(
        trust.entries[0].development_folder.as_deref(),
        Some(demo.as_path())
    );
    fs::remove_dir_all(&case.root).unwrap();
}

/// PKX-N 3, its record share (ADR 0060): a pack in development stays `개발 중` after its files
/// change (the ordinary grant of the same bytes becomes `허용 뒤 바뀜`), and `pack disable <id>`
/// takes every grant of the pack away, saying each, then nothing is left to take (exit 1). The
/// run of a `host_only` command of an edited pack in development is `fx_simcmd`'s, and the engine
/// refuses an unattended permit for a pack in development (`hbs_engine`'s
/// `a_human_can_arm_a_development_device_but_cannot_issue_a_permit_for_it`). Catches the
/// development grant bound to the digest, and a disable that leaves one grant.
#[test]
fn development_survives_an_edit_and_disable_takes_every_grant_away() {
    let case = Case::new("pkx-disable");
    let demo = case.demo();
    let (code, _, err) = case.develop(&demo, b"demo\n");
    assert_eq!(code, PackEnableCode::Enabled, "{err}");
    let file = demo.join("fan.driver.toml");
    let mut bytes = fs::read(&file).unwrap();
    bytes.extend_from_slice(b"\n# EXAMPLE edit\n");
    fs::write(&file, bytes).unwrap();
    let listed = case.list();
    assert!(listed.contains("project demo 0.2.0 개발 중 "), "{listed}");
    let disable = |id: &str| {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = pack_disable(
            &PackDisableRequest {
                id: hbs_schema::fixtures::type_name(id),
            },
            &case.store,
            &mut out,
            &mut err,
        )
        .unwrap();
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    };
    let (code, out, _) = disable("demo");
    assert_eq!(code, PackDisableCode::Disabled);
    assert_eq!(
        out,
        format!("허용 해제: demo 0.2.0 · 개발 중 · {}\n", demo.display())
    );
    assert!(
        TrustReader::open(case.store.clone())
            .unwrap()
            .read_trust()
            .unwrap()
            .entries
            .is_empty()
    );
    let listed = case.list();
    assert!(
        listed.contains("project demo 0.2.0 허용 안 됨 "),
        "{listed}"
    );
    let (code, out, err) = disable("demo");
    assert_eq!(code, PackDisableCode::NothingRecorded);
    assert!(out.is_empty());
    assert_eq!(err, "hbs: 팩 demo: 이 PC에 허용 기록 없음\n");
    fs::remove_dir_all(&case.root).unwrap();
}

/// F4 of the PKX review: an archive the folder install refuses after the stage (a listed type
/// file with a line over the text line limit) and an archive whose install fails after the folder install (the
/// same version is installed already) each leave no staging folder beside the user place; and
/// the refusal of an entry name says it escaped and cut with its length (F2). Catches a staging
/// folder left behind on either failure, and an escape byte written to the console.
#[test]
fn a_failed_archive_install_leaves_no_staging_and_says_a_name_safely() {
    let case = Case::new("pkx-fails");
    let typed = b"id = \"example\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"types/x.type.toml\"]\n\n[[type]]\nfile = \"types/x.type.toml\"\n";
    let long_line = format!("#{}\n", "a".repeat(hbs_files::TEXT_INPUT_LINE_MAX));
    let bytes = zip(&[
        ZipEntry::stored("pack.toml", typed),
        ZipEntry::stored("types/x.type.toml", long_line.as_bytes()),
    ]);
    let archive = case.root.join("typed.zip");
    fs::write(&archive, &bytes).unwrap();
    let (code, out, err) = case.install(&archive, &hbs_files::digest(&bytes));
    assert_eq!(code, PackInstallCode::Errored, "{err}");
    assert!(out.is_empty(), "{out}");
    assert!(
        err.starts_with(&format!("hbs: 팩 {}: ", archive.display())),
        "{err}"
    );
    assert!(case.made().is_empty(), "{:?}", case.made());
    let (_, archive, bytes) = example(&case.root);
    let (code, _, err) = case.install(&archive, &hbs_files::digest(&bytes));
    assert_eq!(code, PackInstallCode::Installed, "{err}");
    let (code, _, err) = case.install(&archive, &hbs_files::digest(&bytes));
    assert_eq!(code, PackInstallCode::Errored, "{err}");
    assert!(
        err.contains("conflicts with an installed version of the pack"),
        "{err}"
    );
    assert_eq!(case.made(), ["user"]);
    let name = format!("\u{1b}[2J{}", "a".repeat(60_000));
    let bytes = zip(&[
        ZipEntry::stored("pack.toml", &manifest(&["notes.bin"])),
        ZipEntry::stored(&name, b"x"),
    ]);
    let archive = case.root.join("named.zip");
    fs::write(&archive, &bytes).unwrap();
    let (code, _, err) = case.install(&archive, &hbs_files::digest(&bytes));
    assert_eq!(code, PackInstallCode::Errored);
    assert!(!err.contains('\u{1b}'));
    assert!(err.len() < 4 * 1024, "{}", err.len());
    assert!(err.contains("⟨U+001B⟩[2Jaaa"), "{err}");
    assert!(err.contains("…(잘림: 이름은 60004바이트)"), "{err}");
    assert_eq!(case.made(), ["user"]);
    fs::remove_dir_all(&case.root).unwrap();
}

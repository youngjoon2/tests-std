//! Package REV-HINT (review R-11): a refusal of `hbs pack test`, `enable` and `dev` that the
//! person can fix says the next step after its reason, with the places the code uses and the
//! commands `hbs.exe` has. The process test runs the real `hbs.exe`: its user pack place is this
//! PC's (`support::run_hbs` holds it empty, and the comparisons mask it so no path of this PC is
//! printed), its project pack place a project in the case folder. The library tests give the
//! user place as a scratch folder.
use super::support;
use hbs_cli::{CliError, Install, PackEnableRequest, pack_develop, pack_enable, presentation};
use hbs_machine_store::read::StoreRoot;
use hbs_schema::language::{Language, LocalizedText};
use std::{
    ffi::OsString,
    fs,
    io::Cursor,
    path::{Path, PathBuf},
};

/// A path as the next step writes it in a command: quoted when it holds a space.
fn shown(path: &Path) -> String {
    let text = path.display().to_string();
    if text.contains(' ') {
        format!("\"{text}\"")
    } else {
        text
    }
}

/// The reference adapter template copied to `folder`, with a line added to its adapter so that its
/// digest is this copy's own (no permission of this PC can hold it).
fn template_copy(folder: &Path) {
    support::copy_tree(&support::in_repository("templates/python_relay"), folder);
    let adapter = folder.join("adapter.py");
    let mut bytes = fs::read(&adapter).unwrap();
    bytes.extend_from_slice(b"\n# EXAMPLE copy of package REV-HINT\n");
    fs::write(&adapter, bytes).unwrap();
}

/// The user pack place `hbs.exe` reads on this PC (`hbs_files::app_places`), read only.
fn this_pc_user_place() -> PathBuf {
    // The error is not printed: it may name a path of this PC.
    match hbs_files::app_places(Path::new(r"C:\EXAMPLE\hbs.exe")).folders {
        Ok(folders) => folders.user_packs,
        Err(_) => panic!("the known-folder call of the user pack place failed"),
    }
}

/// R-11, both cases of the review, through the real `hbs.exe` in both languages: the template
/// folder copied into a project (not its pack place) is refused for `pack test` with the user
/// place's `<id>\<version>` and the project's own pack place, each with its `enable` command and
/// the interpreter the template declares; moved to the project's pack place it is refused for
/// want of a permission, with `enable` and then `pack test` again, or `dev` while editing. Exit
/// code 2 and the reasons are as before. Catches a hint missing from the console, a place other
/// than the one `hbs.exe` uses, and a changed reason or exit code.
#[test]
fn a_code_driver_template_s_refusals_name_the_place_and_the_permission() {
    if support::supervised(
        "pack_commands::hint::a_code_driver_template_s_refusals_name_the_place_and_the_permission",
    ) {
        return;
    }
    let root = support::case_folder();
    let hbs = support::install(&root.join("installed"), support::Simulator::Real);
    let project = root.join("project");
    support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
    let template = project.join("templates").join("python_relay");
    template_copy(&template);
    let user = this_pc_user_place();
    let installed = user.join("example.python_relay").join("1.0.0");
    let place = hbs_files::project_pack_place(&project).join("example.python_relay");
    let mask = |text: &str| {
        text.replace(
            &user.display().to_string(),
            "%LOCALAPPDATA%\\hbstudio\\packs",
        )
    };
    let test = |folder: &Path, lang: &str| {
        support::assert_user_place_holds_nothing();
        let run = hbs_testkit::run_bounded(
            &hbs,
            &[
                OsString::from("--lang"),
                lang.into(),
                "pack".into(),
                "test".into(),
                folder.as_os_str().to_os_string(),
            ],
            &root,
            b"",
            support::PROGRAM,
        );
        assert_eq!(run.exit_code, Some(2), "{lang}");
        assert!(run.stdout.is_empty(), "{lang}");
        String::from_utf8(run.stderr).unwrap()
    };
    let (t, ts, us, ps) = (
        template.display(),
        shown(&template),
        shown(&installed),
        shown(&place),
    );
    let ko = " --interpreter <인터프리터 python의 절대 경로>";
    let en = " --interpreter <absolute path of interpreter python>";
    assert_eq!(
        mask(&test(&template, "ko")),
        mask(&format!(
            "hbs: 팩 {t}: 쓸 수 없음(사용자 또는 프로젝트 팩 자리에 설치된 폴더가 아님 · 다음 할 일: 사용자 팩 자리에 설치(hbs pack digest {ts}, 그 값으로 hbs pack install {ts} --expect <다이제스트>)한 뒤 hbs pack enable {us}{ko}, 또는 프로젝트 팩 자리 {ps}에 복사한 뒤 hbs pack enable {ps}{ko})\n"
        ))
    );
    assert_eq!(
        mask(&test(&template, "en")),
        mask(&format!(
            "hbs: Pack {t}: Unavailable (Folder is outside the user and project pack locations · Next step: install it in the user pack location (hbs pack digest {ts}, then hbs pack install {ts} --expect <that digest>) and run hbs pack enable {us}{en}, or copy it to the project pack location {ps} and run hbs pack enable {ps}{en})\n"
        ))
    );
    template_copy(&place);
    let p = place.display();
    assert_eq!(
        test(&place, "ko"),
        format!(
            "hbs: 팩 {p}: 쓸 수 없음(실행 드라이버·코드 명령 적합성에는 현재 팩의 허용 기록이 필요함 · 다음 할 일: 이 PC에 지금 파일의 허용을 기록(hbs pack enable {ps}{ko})한 뒤 다시 hbs pack test {ps}(파일을 고치는 동안에는 hbs pack dev {ps}{ko}))\n"
        )
    );
    assert_eq!(
        test(&place, "en"),
        format!(
            "hbs: Pack {p}: Unavailable (conformance of an executable driver or a code command needs the permission record of the current pack · Next step: record this PC's permission of the current files (hbs pack enable {ps}{en}), then run hbs pack test {ps} again (while you edit the files: hbs pack dev {ps}{en}))\n"
        )
    );
}

struct Case {
    root: PathBuf,
    user: PathBuf,
    install: Install,
    store: StoreRoot,
}

impl Case {
    fn new(name: &str) -> Self {
        presentation::select(Language::Korean).unwrap();
        let root = hbs_testkit::scratch_dir(name);
        let installed = root.join("installed");
        support::product_packs(&installed);
        let user = root.join("user");
        Self {
            install: Install::beside(&installed.join("hbs.exe")).with_user_packs(user.clone()),
            store: StoreRoot::new(root.join("machine")).unwrap(),
            user,
            root,
        }
    }

    /// The refusal of `pack enable` (or `pack dev`) of `folder`, typed `id`: its words.
    fn refusal(&self, folder: &Path, interpreter: Option<PathBuf>, dev: bool) -> LocalizedText {
        let request = PackEnableRequest {
            folder: folder.to_path_buf(),
            interpreter,
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut typed = Cursor::new(b"EXAMPLE\n".as_slice());
        let result = if dev {
            pack_develop(
                &request,
                &self.install,
                &self.store,
                &mut typed,
                &mut out,
                &mut err,
            )
        } else {
            pack_enable(
                &request,
                &self.install,
                &self.store,
                &mut typed,
                &mut out,
                &mut err,
            )
        };
        assert!(out.is_empty(), "{}", String::from_utf8_lossy(&out));
        match result {
            Err(CliError::Pack { detail, .. }) => {
                assert_eq!(
                    String::from_utf8(err).unwrap(),
                    format!(
                        "hbs: 팩 {}: 쓸 수 없음({})\n",
                        folder.display(),
                        detail.korean
                    )
                );
                detail
            }
            other => panic!("not a pack refusal: {other:?}"),
        }
    }
}

/// R-11 for `pack enable` and `pack dev` (AC 2): a folder in no project names the user place given
/// and the project place by its form (`dev`: that one alone); a user-place pack marked in
/// development names `enable` of it or the project place with `dev`; an interpreter missing or
/// given against the declaration names the command that agrees. Nothing is written to the store.
/// Catches the user place offered to `dev`, an invented project path, and an interpreter hint
/// that contradicts the declaration.
#[test]
fn enable_and_dev_refusals_name_the_next_step() {
    let case = Case::new("rev-hint-enable");
    let loose = case.root.join("loose").join("python_relay");
    template_copy(&loose);
    let installed = case.user.join("example.python_relay").join("1.0.0");
    let (l, u) = (shown(&loose), shown(&installed));
    let form = r"<project folder>\.hbstudio\packs\example.python_relay";
    let python = " --interpreter <absolute path of interpreter python>";
    assert_eq!(
        case.refusal(&loose, None, false).english,
        format!(
            "Folder is outside the user and project pack locations · Next step: install it in the user pack location (hbs pack digest {l}, then hbs pack install {l} --expect <that digest>) and run hbs pack enable {u}{python}, or copy it to the project pack location {form} and run hbs pack enable {form}{python}"
        )
    );
    assert_eq!(
        case.refusal(&loose, None, true).korean,
        r"사용자 또는 프로젝트 팩 자리에 설치된 폴더가 아님 · 다음 할 일: 프로젝트 팩 자리 <프로젝트 폴더>\.hbstudio\packs\example.python_relay에 복사한 뒤 hbs pack dev <프로젝트 폴더>\.hbstudio\packs\example.python_relay --interpreter <인터프리터 python의 절대 경로>"
    );
    // A project with the template in its pack place, and the demo pack beside it.
    let project = case.root.join("project");
    support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
    let relay = hbs_files::project_pack_place(&project).join("example.python_relay");
    template_copy(&relay);
    assert_eq!(
        case.refusal(&relay, None, false).english,
        format!(
            "A declared interpreter requires one explicit absolute path. A pack without an interpreter declaration accepts no path · Next step: the pack declares interpreter python: give its absolute path, hbs pack enable {}{python}",
            shown(&relay)
        )
    );
    let demo = hbs_files::project_pack_place(&project).join("demo");
    assert_eq!(
        case.refusal(&demo, Some(case.root.join("python.exe")), true)
            .english,
        format!(
            "A declared interpreter requires one explicit absolute path. A pack without an interpreter declaration accepts no path · Next step: the pack declares no interpreter: run hbs pack dev {} without --interpreter",
            shown(&demo)
        )
    );
    // The demo pack in the user place, marked in development.
    let user_demo = case.user.join("demo").join("0.2.0");
    support::copy_tree(&demo, &user_demo);
    assert_eq!(
        case.refusal(&user_demo, None, true).english,
        format!(
            r"marking a pack in development needs a pack folder of a project · Next step: permit this folder as it is (hbs pack enable {}), or copy it to the project pack location <project folder>\.hbstudio\packs\demo and run hbs pack dev <project folder>\.hbstudio\packs\demo",
            shown(&user_demo)
        )
    );
    assert!(!case.store.as_path().exists());
    fs::remove_dir_all(&case.root).unwrap();
}

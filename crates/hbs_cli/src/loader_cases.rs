//! The loader of contract 50 (`hbs_cli.md` 20.4) on files written in scratch folders with
//! Hangul and spaces in their paths (WU-4): the pack places, the registry and its problem
//! lines, the profile chain, the listed profiles (read, missing, a chain error; per test file),
//! the projects of several test files, the model, the procedure file and the imports, the pack
//! groups, the images, the order of the lines of the error stream and what counts against a
//! check, and the requests A0 refuses. The texts of the rows are held in `load_text`'s tests;
//! here a line is compared as a whole where the contract fixes it, by its head where a system's
//! text ends it.
//!
//! The slip each case catches is named on it.

use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use hbs_catalog::{Generation, PackPlace};
use hbs_files::{InputError, digest, pack_digest, registry_content_digest};
use hbs_plan::{ImageFact, ImageState};
use hbs_schema::{AddressRange, Name, TypeName};
use hbs_testkit::scratch_dir;

use crate::command::InputRef;
use crate::error::CliError;
use crate::install::Install;
use crate::loader::{Inputs, Loaded, Request, Tests, load};
use crate::run_inputs::for_simulator;

/// A type file the registry decodes without a finding: `acme.x@1`, one channel-less device with
/// a safe verb and a level reading.
pub(crate) const TYPE_X: &str = "type = \"acme.x@1\"\nper_channel = false\nsafe = { verb = \"off\", confirm = \"state == off\" }\n\n[verb.off]\neffect = \"de_energize\"\nconfirmed_by = \"state\"\n\n[reading.state]\nclass = \"level\"\nvalues = [\"on\", \"off\"]\norigin = \"setpoint_readback\"\npoll_period = \"100 ms\"\n\n[twin]\nstate = { state = \"off\" }\n\n[twin.verb.off]\nset = { state = \"off\" }\n\n[twin.reading.state]\nvalue = \"state\"\n";

/// The group command `acme.go@1` of the pack `acme`.
pub(crate) const GROUP_GO: &str = "group go\n  param dev acme.x\n  dev.off\n";

/// The product place, the project folder, relative to the root of a case.
pub(crate) const PRODUCT: &str = "설치 폴더/packs";
/// The user pack place of the cases: a scratch folder given as a value (contract change S3-CS),
/// never this PC's. It is not there unless a case writes into it.
pub(crate) const USER: &str = "사용자 자리/packs";
pub(crate) const PROJECT: &str = "프로젝트 폴더";
pub(crate) const PROJECT_PACKS: &str = "프로젝트 폴더/.hbstudio/packs";
pub(crate) const TEST: &str = "프로젝트 폴더/tests/t 1.hbt";
pub(crate) const DUT: &str = "프로젝트 폴더/duts/board.dut.toml";

/// A test file that binds the type of the pack `acme`.
pub(crate) const TEST_TEXT: &str = "uses acme.x dev\n\ntest First\n  dev.off\n";

/// A profile that binds the role of [`TEST_TEXT`] and names no model.
pub(crate) const DUT_TEXT: &str = "schema = 1\nname = \"board\"\n\n[role.dev]\ntype = \"acme.x\"\n";

/// One case: a root folder with Hangul and a space, the install beside `hbs.exe` in it.
pub(crate) struct Case {
    pub(crate) root: PathBuf,
    pub(crate) install: Install,
}

/// What one load gave: its answer and the lines of its error stream.
pub(crate) struct Load {
    pub(crate) result: Result<Loaded, CliError>,
    pub(crate) err: Vec<String>,
}

impl Load {
    pub(crate) fn loaded(&self) -> &Loaded {
        match &self.result {
            Ok(loaded) => loaded,
            Err(error) => panic!("the load stopped: {error:?}\n{}", self.err.join("\n")),
        }
    }

    pub(crate) fn error(&self) -> &CliError {
        match &self.result {
            Ok(_) => panic!("the load finished:\n{}", self.err.join("\n")),
            Err(error) => error,
        }
    }

    /// The lines that start with `head`.
    pub(crate) fn lines_at(&self, head: &str) -> Vec<&str> {
        self.err
            .iter()
            .filter(|line| line.starts_with(head))
            .map(String::as_str)
            .collect()
    }
}

impl Case {
    pub(crate) fn new(prefix: &str) -> Case {
        crate::presentation::korean_transcript();
        let root = scratch_dir(prefix).join("적재 시험");
        let install = Install::beside(&root.join("설치 폴더").join("hbs.exe")).with_user_packs(
            USER.split('/')
                .fold(root.clone(), |path, part| path.join(part)),
        );
        fs::create_dir_all(install.packs()).unwrap();
        Case { root, install }
    }

    /// The path of `relative` (`/` between segments) in the root.
    pub(crate) fn path(&self, relative: &str) -> PathBuf {
        relative
            .split('/')
            .fold(self.root.clone(), |path, segment| path.join(segment))
    }

    /// The path's text, as the lines show it.
    pub(crate) fn shown(&self, relative: &str) -> String {
        self.path(relative).display().to_string()
    }

    pub(crate) fn write(&self, relative: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    /// The pack `id` in the place `place`: its manifest lists itself and `files`, then holds
    /// `tables`; the files are written.
    pub(crate) fn pack(&self, place: &str, id: &str, files: &[(&str, &str)], tables: &str) {
        let mut listed = vec!["\"pack.toml\"".to_owned()];
        listed.extend(files.iter().map(|(file, _)| format!("\"{file}\"")));
        self.write(
            &format!("{place}/{id}/pack.toml"),
            format!(
                "id = \"{id}\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [{}]\n{tables}",
                listed.join(", ")
            ),
        );
        for (file, text) in files {
            self.write(&format!("{place}/{id}/{file}"), text);
        }
    }

    /// The pack `acme` with the type `acme.x@1` and the group `acme.go@1`, in `place`.
    pub(crate) fn acme(&self, place: &str) {
        self.pack(
            place,
            "acme",
            &[
                ("types/x.type.toml", TYPE_X),
                ("commands/go 명령.hbt", GROUP_GO),
            ],
            "\n[[type]]\nfile = \"types/x.type.toml\"\n\n[[command]]\nid = \"acme.go@1\"\nfile = \"commands/go 명령.hbt\"\n",
        );
    }

    /// The pack `acme` in the product place, a project file, the test file and the profile.
    pub(crate) fn standard(prefix: &str) -> Case {
        let case = Case::new(prefix);
        case.acme(PRODUCT);
        case.write(&format!("{PROJECT}/hbstudio.toml"), "schema = 1\n");
        case.write(TEST, TEST_TEXT);
        case.write(DUT, DUT_TEXT);
        case
    }

    pub(crate) fn given(&self, relative: &str) -> InputRef {
        InputRef {
            path: self.path(relative),
            expected: None,
        }
    }

    /// The load of the test files `tests` (`build_run`) on the profile `dut`.
    pub(crate) fn load(&self, tests: &[&str], dut: &str) -> Load {
        let tests: Vec<InputRef> = tests.iter().map(|test| self.given(test)).collect();
        self.load_given(Tests::Run(&tests), &self.given(dut))
    }

    /// The load of the one test file `test` (`build`) on the profile `dut`.
    pub(crate) fn load_one(&self, test: &str, dut: &str) -> Load {
        self.load_given(Tests::One(&self.given(test)), &self.given(dut))
    }

    pub(crate) fn load_given(&self, tests: Tests<'_>, dut: &InputRef) -> Load {
        self.load_selected(tests, dut, &hbs_plan::Selection::default())
    }

    /// [`Case::load_given`] of a request with `selection` (judgment D-20).
    pub(crate) fn load_selected(
        &self,
        tests: Tests<'_>,
        dut: &InputRef,
        selection: &hbs_plan::Selection,
    ) -> Load {
        let mut err = Vec::new();
        let request = Request {
            tests,
            dut,
            selection,
            out: None,
            suite: None,
        };
        let result = load(&request, &self.install, &mut err);
        let text = String::from_utf8(err).unwrap();
        assert!(
            text.is_empty() || text.ends_with('\n'),
            "the stream ends with a line end"
        );
        Load {
            result,
            err: text.lines().map(str::to_owned).collect(),
        }
    }
}

/// The places the registry was loaded from, each once in the order of its first pack folder:
/// the place and the folder its pack folders are in.
fn places(inputs: &Inputs) -> Vec<(PackPlace, PathBuf)> {
    let mut places: Vec<(PackPlace, PathBuf)> = Vec::new();
    for pack in &inputs.packs {
        let folder = pack.folder.parent().unwrap().to_path_buf();
        if !places.contains(&(pack.place, folder.clone())) {
            places.push((pack.place, folder));
        }
    }
    places
}

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

fn type_name(text: &str) -> TypeName {
    TypeName::new(text).unwrap()
}

// A3: the places and the registry.

/// The registry is built from the product place and the project place, generation 1, with the
/// content digest of the selected packs (not of a pack the project's pin leaves out) and the
/// type pins; the user place that is not there is no line (contract change S3-CS). Slips: the
/// project place not given, a pack of a place left out, another generation, a content digest of
/// every pack or without the pins, an absent user place said unreadable.
#[test]
fn the_registry_comes_from_the_product_and_the_project_place() {
    let case = Case::standard("cli-loader-places");
    let beta = "type = \"beta.y@1\"\nper_channel = false\nsafe = \"none\"\n\n[verb.spin]\neffect = \"stimulate\"\n\n[twin]\n";
    case.pack(
        PROJECT_PACKS,
        "beta",
        &[("types/y.type.toml", beta)],
        "\n[[type]]\nfile = \"types/y.type.toml\"\n",
    );
    case.pack(
        PROJECT_PACKS,
        "gamma",
        &[("types/z.type.toml", &beta.replace("beta.y", "gamma.z"))],
        "\n[[type]]\nfile = \"types/z.type.toml\"\n",
    );
    case.write(
        &format!("{PROJECT}/hbstudio.toml"),
        "schema = 1\n\n[pack]\ngamma = \"=9.0.0\"\n\n[type]\n\"acme.x\" = 1\n",
    );
    let load = case.load(&[TEST], DUT);
    let inputs = &load.loaded().inputs;
    assert_eq!(
        places(inputs),
        [
            (PackPlace::Product, case.path(PRODUCT)),
            (PackPlace::Project, case.path(PROJECT_PACKS)),
        ]
    );
    let snapshot = &inputs.snapshot;
    assert_eq!(snapshot.generation, Generation(1));
    let ids: Vec<(&str, bool)> = snapshot
        .registry
        .packs()
        .iter()
        .map(|pack| (pack.id.as_str(), pack.selected))
        .collect();
    assert_eq!(ids, [("acme", true), ("beta", true), ("gamma", false)]);
    let digest_of = |relative: &str| digest(&fs::read(case.path(relative)).unwrap());
    let acme = pack_digest(&[
        (
            "pack.toml".to_owned(),
            digest_of(&format!("{PRODUCT}/acme/pack.toml")),
        ),
        ("types/x.type.toml".to_owned(), digest(TYPE_X.as_bytes())),
        (
            "commands/go 명령.hbt".to_owned(),
            digest(GROUP_GO.as_bytes()),
        ),
    ]);
    let beta = pack_digest(&[
        (
            "pack.toml".to_owned(),
            digest_of(&format!("{PROJECT_PACKS}/beta/pack.toml")),
        ),
        ("types/y.type.toml".to_owned(), digest(beta.as_bytes())),
    ]);
    assert_eq!(
        snapshot.content,
        registry_content_digest(
            &[
                (type_name("acme"), "1.0.0".to_owned(), acme),
                (type_name("beta"), "1.0.0".to_owned(), beta),
            ],
            &[(type_name("acme.x"), 1)]
        )
    );
    assert_eq!(load.lines_at("hbs: 팩 자리"), Vec::<&str>::new());
    assert_eq!(
        load.err.last().map(String::as_str),
        Some("hbs: 팩 gamma: 고정 =9.0.0에 맞는 팩이 없다")
    );
}

/// The user place of the install is read (contract change S3-CS, `hbs_cli.md` 20.4 A3): a pack
/// the project pins with `[pack]` is in the registry from its `<id>\<version>` folder, the pin
/// chooses its version, and a pack it does not pin is one line and no part of the content
/// digest; without a user place given (`Install::beside`) the registry says it was not read.
/// Slips: the user place not given to the loader, an unpinned user pack loaded or left unsaid,
/// the version folder read as a version, the content digest over the unpinned pack.
#[test]
fn the_user_place_gives_the_packs_the_project_pins() {
    let case = Case::standard("cli-loader-user");
    let beta = "type = \"beta.y@1\"\nper_channel = false\nsafe = \"none\"\n\n[verb.spin]\neffect = \"stimulate\"\n\n[twin]\n";
    case.write(&format!("{USER}/beta/판 하나/types/y.type.toml"), beta);
    case.write(
        &format!("{USER}/beta/판 하나/pack.toml"),
        "id = \"beta\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"types/y.type.toml\"]\n\n[[type]]\nfile = \"types/y.type.toml\"\n",
    );
    case.write(
        &format!("{USER}/gamma/2.0.0/pack.toml"),
        "id = \"gamma\"\nversion = \"2.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\"]\n",
    );
    case.write(
        &format!("{PROJECT}/hbstudio.toml"),
        "schema = 1\n\n[pack]\nbeta = \"=1.0.0\"\n",
    );
    let load = case.load(&[TEST], DUT);
    let inputs = &load.loaded().inputs;
    let user: Vec<(PackPlace, PathBuf)> = inputs
        .packs
        .iter()
        .filter(|pack| pack.place == PackPlace::User)
        .map(|pack| (pack.place, pack.folder.clone()))
        .collect();
    assert_eq!(
        user,
        [(PackPlace::User, case.path(&format!("{USER}/beta/판 하나")))]
    );
    let ids: Vec<(&str, bool)> = inputs
        .snapshot
        .registry
        .packs()
        .iter()
        .map(|pack| (pack.id.as_str(), pack.selected))
        .collect();
    assert_eq!(ids, [("acme", true), ("beta", true)]);
    assert_eq!(
        load.lines_at("hbs: 팩 자리"),
        ["hbs: 팩 자리 user: gamma\\2.0.0: 쓸 수 없음(프로젝트가 고정하지 않은 팩)"]
    );
    let with_gamma = inputs.snapshot.content.clone();
    fs::remove_dir_all(case.path(&format!("{USER}/gamma"))).unwrap();
    let load = case.load(&[TEST], DUT);
    assert_eq!(load.loaded().inputs.snapshot.content, with_gamma);
    assert_eq!(load.lines_at("hbs: 팩 자리"), Vec::<&str>::new());

    let unread = Case {
        root: case.root.clone(),
        install: Install::beside(&case.path("설치 폴더").join("hbs.exe")),
    };
    let load = unread.load(&[TEST], DUT);
    assert_eq!(
        load.lines_at("hbs: 팩 자리"),
        ["hbs: 팩 자리 user: 쓸 수 없음(읽지 않음)"]
    );
}

/// A project without `.hbstudio\packs` gives the product place only (S2-C decisions 32 item
/// 2); a test file outside every project gives no project at all. Slip: the project place given
/// when it is not there (a problem line `팩 자리 project` follows).
#[test]
fn a_project_without_its_pack_folder_and_no_project_give_the_product_place_only() {
    let case = Case::standard("cli-loader-noplace");
    let load = case.load(&[TEST], DUT);
    assert_eq!(
        places(&load.loaded().inputs),
        [(PackPlace::Product, case.path(PRODUCT))]
    );
    assert_eq!(load.lines_at("hbs: 팩 자리"), Vec::<&str>::new());

    case.write("밖 폴더/t 2.hbt", TEST_TEXT);
    case.write("밖 폴더/board.dut.toml", DUT_TEXT);
    let load = case.load(&["밖 폴더/t 2.hbt"], "밖 폴더/board.dut.toml");
    assert_eq!(
        places(&load.loaded().inputs),
        [(PackPlace::Product, case.path(PRODUCT))]
    );
}

/// A product place that is not there is a problem line, and the load goes on (S2-C decisions
/// 32 item 2). Slip: the load stops, or the place is left out without a word.
#[test]
fn a_missing_product_place_is_a_problem_line_and_the_load_goes_on() {
    let case = Case::standard("cli-loader-noproduct");
    fs::remove_dir_all(case.path(PRODUCT)).unwrap();
    let load = case.load(&[TEST], DUT);
    load.loaded();
    let head = format!(
        "hbs: 팩 자리 product: {}: 읽지 못했다: ",
        case.shown(PRODUCT)
    );
    assert_eq!(load.lines_at(&head).len(), 1, "{:?}", load.err);
}

// A4 and A8: the profile chain and the listed profiles.

/// A chain error of the run's profile stops the load with its message and the excerpt line.
/// Slips: no excerpt line, another place, another error.
#[test]
fn a_chain_error_of_the_run_s_profile_stops_with_its_excerpt() {
    let case = Case::standard("cli-loader-cycle");
    case.write(DUT, "schema = 1\nname = \"board\"\nextends = \"board\"\n");
    let load = case.load(&[TEST], DUT);
    assert!(
        matches!(
            load.error(),
            CliError::Chain(hbs_files::ChainError::Cycle { .. })
        ),
        "{:?}",
        load.error()
    );
    let tail = &load.err[load.err.len() - 2..];
    assert_eq!(
        tail,
        [
            format!(
                "hbs: {}:3:11: 프로필 사슬이 돈다: board → board",
                case.shown(DUT)
            ),
            "  3 | extends = \"board\"".to_owned(),
        ]
    );
}

/// The listed profiles: a profile that is read is given to the plan; one that is not there is
/// left out of it, so the plan says `dut-profile-unknown` (missing); one whose chain does not
/// read is `NotLoaded` with the first line of the message its failure writes, without `hbs: `
/// (`dut-profile-unreadable`). Both are warnings that do not count (judgment D-21). The run's
/// own profile is not read again. Slips: the run's profile read as a listed one, a failure
/// that stops the load or counts, another reason, the excerpt line in the reason, the two
/// causes told alike.
#[test]
fn the_listed_profiles_are_read_beside_the_run_s_profile() {
    let case = Case::standard("cli-loader-listed");
    case.write(
        TEST,
        "uses acme.x dev\n\ntest Listed\n  duts board board_a board_c board_d\n  dev.off\n",
    );
    case.write(
        "프로젝트 폴더/duts/board_a.dut.toml",
        "schema = 1\nname = \"board_a\"\n\n[role.dev]\ntype = \"acme.x\"\n",
    );
    case.write(
        "프로젝트 폴더/duts/board_d.dut.toml",
        "schema = 1\nname = \"board_d\"\nextends = \"board_d\"\n",
    );
    let load = case.load(&[TEST], DUT);
    let loaded = load.loaded();
    let listed: Vec<Vec<PathBuf>> = loaded
        .inputs
        .listed
        .iter()
        .map(|chain| chain.iter().map(|file| file.path.clone()).collect())
        .collect();
    assert_eq!(listed, [[case.path("프로젝트 폴더/duts/board_a.dut.toml")]]);
    assert!(!loaded.findings, "{:?}", load.err);
    assert_eq!(
        load.lines_at(&format!("{}:4:22 ", case.shown(TEST))),
        [format!(
            "{}:4:22 warning[dut-profile-unknown] DUT 프로필 없음: `board_c`(이 이름의 프로필이 없다). 이 테스트는 이 줄의 다른 프로필로 돈다.",
            case.shown(TEST)
        )]
    );
    assert_eq!(
        load.lines_at(&format!("{}:4:30 ", case.shown(TEST))),
        [format!(
            "{}:4:30 warning[dut-profile-unreadable] DUT 프로필 `board_d` 파일을 읽지 못했다: {}:3:11: 프로필 사슬이 돈다: board_d → board_d. 이 테스트는 이 줄의 다른 프로필로 돈다.",
            case.shown(TEST),
            case.shown("프로젝트 폴더/duts/board_d.dut.toml")
        )]
    );
}

/// Each test file is given the listed profiles its own `duts` lines name (A10): the second
/// file's missing profile is a warning of that file only (judgment D-21). Slips: the names of
/// the first file only looked at, the finding on the first file.
#[test]
fn each_test_file_gets_the_listed_profiles_it_names() {
    let case = Case::standard("cli-loader-listedtwo");
    case.write(
        TEST,
        "uses acme.x dev\n\ntest One\n  duts board_a\n  dev.off\n",
    );
    case.write(
        "프로젝트 폴더/tests/t 2.hbt",
        "uses acme.x dev\n\ntest Two\n  duts board_c\n  dev.off\n",
    );
    case.write(
        "프로젝트 폴더/duts/board_a.dut.toml",
        "schema = 1\nname = \"board_a\"\n\n[role.dev]\ntype = \"acme.x\"\n",
    );
    let load = case.load(&[TEST, "프로젝트 폴더/tests/t 2.hbt"], DUT);
    let loaded = load.loaded();
    assert_eq!(loaded.inputs.listed.len(), 1);
    // FX-START: the first file's run alone has the listed profile it read; the second names
    // only one that is missing. Slips: every listed profile given to every file, none at all.
    assert_eq!(loaded.inputs.listed_of_tests, [vec![0], vec![]]);
    // A run of each file alone has a digest of its own, and neither is the whole run's (which
    // holds both files).
    let each = crate::run_inputs::test_digests(&loaded.inputs);
    let whole = crate::run_inputs::input_digest(&loaded.inputs);
    assert_eq!(each.len(), 2);
    assert_ne!(each[0], each[1]);
    assert!(!each.contains(&whole));
    let second = format!(
        "{}:4:8 warning[dut-profile-unknown] ",
        case.shown("프로젝트 폴더/tests/t 2.hbt")
    );
    assert_eq!(load.lines_at(&second).len(), 1, "{:?}", load.err);
    assert!(
        load.lines_at(&case.shown(TEST)).is_empty(),
        "{:?}",
        load.err
    );
}

// A2: the project of several test files.

/// Test files in different projects, or one in a project and one in none, stop the load:
/// `ProjectsDiffer` with the first file and the first that differs. Files of one project load.
/// Slips: a project chosen, only the presence of a project compared, the files named the other
/// way round.
#[test]
fn test_files_of_different_projects_stop_the_load() {
    let case = Case::standard("cli-loader-projects");
    case.write("밖 폴더/t 2.hbt", TEST_TEXT);
    case.write("다른 프로젝트/hbstudio.toml", "schema = 1\n");
    case.write("다른 프로젝트/t 3.hbt", TEST_TEXT);
    case.write("프로젝트 폴더/더 깊이/t 4.hbt", TEST_TEXT);
    for (first, other) in [
        (TEST, "밖 폴더/t 2.hbt"),
        ("밖 폴더/t 2.hbt", TEST),
        (TEST, "다른 프로젝트/t 3.hbt"),
    ] {
        let load = case.load(&[first, other], DUT);
        assert_eq!(
            load.error(),
            &CliError::ProjectsDiffer {
                first: case.path(first),
                other: case.path(other),
            }
        );
        assert_eq!(
            load.err.last(),
            Some(&format!(
                "hbs: {}: 테스트 파일의 프로젝트가 첫 테스트 파일 {}의 것과 다르다",
                case.shown(other),
                case.shown(first)
            ))
        );
    }
    let load = case.load(&[TEST, "프로젝트 폴더/더 깊이/t 4.hbt"], DUT);
    assert_eq!(load.loaded().inputs.tests.len(), 2);
}

/// A project file that does not decode stops the load with its diagnostics and the `Decode`
/// row. Slip: the project's findings dropped, or the load going on without its pins.
#[test]
fn a_project_file_that_does_not_decode_stops_the_load() {
    let case = Case::standard("cli-loader-projectfile");
    case.write(
        &format!("{PROJECT}/hbstudio.toml"),
        "schema = 1\nextra = 2\n",
    );
    let load = case.load(&[TEST], DUT);
    let file = case.path(&format!("{PROJECT}/hbstudio.toml"));
    assert_eq!(load.error(), &CliError::Decode { path: file.clone() });
    let shown = file.display();
    assert_eq!(
        load.lines_at(&format!("{shown}:2:1 error[key-unknown] "))
            .len(),
        1,
        "{:?}",
        load.err
    );
    assert_eq!(
        load.err.last(),
        Some(&format!(
            "hbs: {shown}: 내용을 쓸 수 없다(문제 진단 1개, 위에 적었다)"
        ))
    );
}

// A5 and A6: the model and the procedure file, beside the layer that wrote them.

/// The model an ancestor names is read beside that ancestor, and a path the rule refuses is
/// told at the place of the ancestor's `sim` value. Slips: the leaf's file in the message or
/// its position, the model of the ancestor not read.
#[test]
fn the_model_an_ancestor_names_is_its_and_its_path_is_told_in_its_file() {
    let case = Case::standard("cli-loader-model");
    let leaf = "프로젝트 폴더/duts/board_b.dut.toml";
    let ancestor = "프로젝트 폴더/duts/board.dut.toml";
    case.write(
        leaf,
        "schema = 1\nname = \"board_b\"\nextends = \"board\"\n",
    );
    case.write(
        ancestor,
        "schema = 1\nname = \"board\"\nsim = \"모델/a b.sim.toml\"\n\n[role.dev]\ntype = \"acme.x\"\n",
    );
    case.write("프로젝트 폴더/duts/모델/a b.sim.toml", "");
    let load = case.load(&[TEST], leaf);
    let inputs = &load.loaded().inputs;
    assert_eq!(
        inputs.model.as_ref().map(|(model, _)| model.path.clone()),
        Some(case.path("프로젝트 폴더/duts/모델/a b.sim.toml"))
    );
    let chain: Vec<PathBuf> = inputs.dut.iter().map(|file| file.path.clone()).collect();
    assert_eq!(chain, [case.path(leaf), case.path(ancestor)]);
    assert_eq!(inputs.profile.name, name("board_b"));

    case.write(
        ancestor,
        "schema = 1\nname = \"board\"\nsim = \"모델\\\\a.sim.toml\"\n\n[role.dev]\ntype = \"acme.x\"\n",
    );
    let load = case.load(&[TEST], leaf);
    assert_eq!(
        load.error(),
        &CliError::Input(InputError::PathForm {
            text: "모델\\a.sim.toml".to_owned()
        })
    );
    assert_eq!(
        load.err.last(),
        Some(&format!(
            "hbs: {}:3:7: 쓸 수 없는 모델 경로 모델\\a.sim.toml: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다",
            case.shown(ancestor)
        ))
    );
}

/// The procedure file is read and given to the plan, so `call dut.<name>` binds; a path the
/// rule refuses is told at the place of `procedures`. Slips: the procedure file not given to
/// the plan (`unresolved`), the 8.2 model words for it.
#[test]
fn the_procedure_file_is_read_and_given_to_the_plan() {
    let case = Case::standard("cli-loader-procedure");
    case.write(
        DUT,
        "schema = 1\nname = \"board\"\nprocedures = \"절차/dut 절차.hbt\"\n\n[role.dev]\ntype = \"acme.x\"\n",
    );
    case.write(
        "프로젝트 폴더/duts/절차/dut 절차.hbt",
        "group pause\n  wait 1 ms\n",
    );
    case.write(TEST, "uses acme.x dev\n\ntest First\n  call dut.pause\n");
    let load = case.load(&[TEST], DUT);
    let loaded = load.loaded();
    assert_eq!(
        loaded
            .inputs
            .procedures
            .iter()
            .map(|file| file.path.clone())
            .collect::<Vec<_>>(),
        [case.path("프로젝트 폴더/duts/절차/dut 절차.hbt")]
    );
    assert!(
        load.err.iter().all(|line| !line.contains("unresolved")),
        "{:?}",
        load.err
    );

    case.write(
        DUT,
        "schema = 1\nname = \"board\"\nprocedures = \"절차\\\\a.hbt\"\n\n[role.dev]\ntype = \"acme.x\"\n",
    );
    let load = case.load(&[TEST], DUT);
    assert_eq!(
        load.err.last(),
        Some(&format!(
            "hbs: {}:3:14: 쓸 수 없는 절차 파일 경로 절차\\a.hbt: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다",
            case.shown(DUT)
        ))
    );
}

// A7 and A10: the imports and the pack groups.

/// The files a test file's imports reach are read, given to the plan, and kept for the run; an
/// import that names no file is the plan's finding. Slips: the closure not given (the `call`
/// is unresolved), its files not kept, a missing import stopping the load.
#[test]
fn the_imports_of_a_test_file_are_read_and_given_to_the_plan() {
    let case = Case::standard("cli-loader-imports");
    case.write(
        TEST,
        "import '공통/명령 a.hbt'\nuses acme.x dev\n\ntest First\n  call pause\n",
    );
    case.write(
        "프로젝트 폴더/tests/공통/명령 a.hbt",
        "group pause\n  wait 1 ms\n",
    );
    let load = case.load(&[TEST], DUT);
    let loaded = load.loaded();
    let imports: Vec<PathBuf> = loaded.inputs.tests[0]
        .1
        .iter()
        .map(|file| file.path.clone())
        .collect();
    assert_eq!(imports, [case.path("프로젝트 폴더/tests/공통/명령 a.hbt")]);
    assert!(
        load.err.iter().all(|line| !line.contains("unresolved")),
        "{:?}",
        load.err
    );

    case.write(
        TEST,
        "import '없는 파일.hbt'\nuses acme.x dev\n\ntest First\n  dev.off\n",
    );
    let load = case.load(&[TEST], DUT);
    assert!(load.loaded().inputs.tests[0].1.is_empty());
    assert_eq!(
        load.lines_at(&format!("{}:1:8 error[import-missing] ", case.shown(TEST)))
            .len(),
        1,
        "{:?}",
        load.err
    );
}

/// A `call` of a pack group binds with the command file the registry read; a group the
/// registry does not hold is unresolved. Slips: `pack_groups` not given (both unresolved), a
/// group of the registry missed.
#[test]
fn a_pack_group_binds_with_its_command_file() {
    let case = Case::standard("cli-loader-groups");
    case.write(
        TEST,
        "uses acme.x dev\n\ntest First\n  call acme.go dev=dev\n  call acme.none\n",
    );
    let load = case.load(&[TEST], DUT);
    let unresolved: Vec<&String> = load
        .err
        .iter()
        .filter(|line| line.contains("unresolved"))
        .collect();
    assert_eq!(unresolved.len(), 1, "{:?}", load.err);
    assert!(
        unresolved[0].starts_with(&format!("{}:5:", case.shown(TEST))),
        "{unresolved:?}"
    );
}

/// A warning of a pack's command file is written once, though the plan and the registry both
/// hold it (20.5 item 2). Slip: the line written twice.
#[test]
fn a_finding_of_a_command_file_is_written_once() {
    let case = Case::new("cli-loader-once");
    case.pack(
        PRODUCT,
        "acme",
        &[
            ("types/x.type.toml", TYPE_X),
            (
                "commands/go.hbt",
                "group go\n  param dev acme.x\n  dev.off\n  within 1 s\n    expect dev.state == off\n",
            ),
        ],
        "\n[[type]]\nfile = \"types/x.type.toml\"\n\n[[command]]\nid = \"acme.go@1\"\nfile = \"commands/go.hbt\"\n",
    );
    case.write(&format!("{PROJECT}/hbstudio.toml"), "schema = 1\n");
    case.write(
        TEST,
        "uses acme.x dev\n\ntest First\n  call acme.go dev=dev\n",
    );
    case.write(DUT, DUT_TEXT);
    let load = case.load(&[TEST], DUT);
    load.loaded();
    let warned: Vec<&String> = load
        .err
        .iter()
        .filter(|line| line.contains("window-not-attached"))
        .collect();
    assert_eq!(warned.len(), 1, "{:?}", load.err);
    assert!(
        warned[0].starts_with(&format!(
            "{}:4:",
            case.shown("설치 폴더/packs/acme/commands/go.hbt")
        )),
        "{warned:?}"
    );
}

// A9: the images.

/// The fact of each image, in the profile's order: read with its segments, not there, there
/// and not readable, a path the rule refuses, and bytes `image_segments` refuses, with the
/// format the entry declares (a raw binary only where `format = "binary"` declares it, stage 3
/// OD-34 (a)): a declared binary without its base, bytes of no declared format that are neither
/// ELF nor Intel HEX, and a declared format the content is not. Slips: a missing file told as
/// unreadable or the other way round, an image left out, the words of another fact, the
/// declared format not given to `image_segments`.
#[test]
fn each_image_of_the_profile_has_its_fact() {
    let case = Case::standard("cli-loader-images");
    case.write(
        DUT,
        "schema = 1\nname = \"board\"\n\n[role.dev]\ntype = \"acme.x\"\n\n[image]\npresent = { path = \"이미지/app 1.bin\", base = 0x08000000, format = \"binary\" }\nmissing = \"이미지/없음.bin\"\nfolder = \"이미지/폴더\"\nform = \"이미지\\\\a.bin\"\nempty = { path = \"이미지/빈.bin\", base = 0 }\nnobase = { path = \"이미지/app 1.bin\", format = \"binary\" }\nunknown = { path = \"이미지/app 1.bin\", base = 0x08000000 }\nmismatch = { path = \"이미지/app 1.bin\", format = \"elf\" }\n",
    );
    let bytes = b"\x00\x80\x00\x20\x41\x00\x00\x08\x45\x43\x55\x5F\x41\x00\x00\x00";
    case.write("프로젝트 폴더/duts/이미지/app 1.bin", bytes);
    case.write("프로젝트 폴더/duts/이미지/빈.bin", b"");
    fs::create_dir_all(case.path("프로젝트 폴더/duts/이미지/폴더")).unwrap();
    let load = case.load(&[TEST], DUT);
    let images = &load.loaded().inputs.images;
    let fact = |image: &str, state: ImageState| ImageFact {
        name: name(image),
        state,
    };
    assert_eq!(images.len(), 8);
    assert_eq!(
        images[0],
        fact(
            "present",
            ImageState::Present {
                digest: digest(bytes),
                segments: vec![AddressRange {
                    first: 0x0800_0000,
                    last: 0x0800_000F
                }],
            }
        )
    );
    assert_eq!(images[1], fact("missing", ImageState::Missing));
    match &images[2].state {
        ImageState::Unreadable { detail } if images[2].name == name("folder") => {
            assert!(detail.starts_with("읽지 못했다: "), "{detail}");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        images[3],
        fact(
            "form",
            ImageState::Unreadable {
                detail: "쓸 수 없는 경로 이미지\\a.bin".to_owned()
            }
        )
    );
    assert_eq!(
        images[4],
        fact(
            "empty",
            ImageState::Unreadable {
                detail: "빈 파일".to_owned()
            }
        )
    );
    assert_eq!(
        images[5],
        fact(
            "nobase",
            ImageState::Unreadable {
                detail: "이진 파일에 base가 없다".to_owned()
            }
        )
    );
    assert_eq!(
        images[6],
        fact(
            "unknown",
            ImageState::Unreadable {
                detail:
                    "형식을 알 수 없다: ELF도 Intel HEX도 아니고 프로필이 이진을 선언하지 않았다"
                        .to_owned()
            }
        )
    );
    assert_eq!(
        images[7],
        fact(
            "mismatch",
            ImageState::Unreadable {
                detail: "선언한 형식과 내용이 다르다(선언: ELF, 내용: ELF도 Intel HEX도 아님)"
                    .to_owned()
            }
        )
    );
}

// A3: one case of each registry problem row of 20.9, made in the pack places.

/// A line the registry problems of a load must hold: as a whole, or by its head where the
/// system's text ends it; or the message of a file that is not TOML, whose parser's text may
/// hold line breaks (8.2): its first line by its head, and its excerpt line last.
enum Want {
    Is(String),
    Head(String),
    Excerpt { head: String, last: String },
}

/// The registry problem lines of a load of the standard test file and profile: every line but
/// those of the test file and the profile (the case's packs break what the test file binds).
fn problem_lines(case: &Case) -> Vec<String> {
    let load = case.load(&[TEST], DUT);
    load.loaded();
    let (test, dut) = (case.shown(TEST), case.shown(DUT));
    load.err
        .into_iter()
        .filter(|line| !line.starts_with(&test) && !line.starts_with(&dut))
        .collect()
}

/// A type file of the pack `pack` with unit declarations `units` (TOML tables) and nothing
/// that uses them.
fn unit_type(pack: &str, units: &str) -> String {
    format!(
        "type = \"{pack}.m@1\"\nper_channel = false\nsafe = \"none\"\n\n[verb.spin]\neffect = \"stimulate\"\n{units}\n[twin]\n"
    )
}

/// One pack of the place `place` with the type file `types/t.type.toml` of `text`.
fn typed_pack(case: &Case, place: &str, id: &str, text: &str) {
    case.pack(
        place,
        id,
        &[("types/t.type.toml", text)],
        "\n[[type]]\nfile = \"types/t.type.toml\"\n",
    );
}

/// A pack of the product place with command files: `(group id, file, text)`.
fn group_pack(case: &Case, id: &str, groups: &[(&str, &str, &str)]) {
    let files: Vec<(&str, &str)> = groups
        .iter()
        .map(|(_, file, text)| (*file, *text))
        .collect();
    let tables: String = groups
        .iter()
        .map(|(group, file, _)| format!("\n[[command]]\nid = \"{group}\"\nfile = \"{file}\"\n"))
        .collect();
    case.pack(PRODUCT, id, &files, &tables);
}

/// The registry problem rows of 20.9 of stage 2 that a load of the product and the project
/// place can meet, one case each, in scratch folders with Hangul and spaces: each case's lines
/// are the problem lines of its load, the given user place (absent) adding none. Not made here:
/// `DimensionTaken`, because no pack place gives it (`Registry::build` gives `with_units` one
/// entry per selected pack, and two selected packs never share an id, `hbs_schema.md` 4.6 item
/// 3), a problem this build does not know (`RegistryProblem` is `#[non_exhaustive]`), and the
/// rows contract change S3-CS added: `ReleaseUnfit`, `Linked` (a link is not made by these
/// tests), `NotPinnedTooMany`, `PinFitUnknown`, `PackPinAmbiguous` and the file's `Linked`.
/// Their words are held by `load_text`'s tests; `NotPinned` is also shown by a load in
/// `the_user_place_gives_the_packs_the_project_pins`. Slips: a row's words, the path of a pack
/// file, a problem dropped or stopping the load.
#[test]
fn each_registry_problem_row_shows_its_line() {
    let project_packs = |case: &Case| case.shown(PROJECT_PACKS);
    #[expect(
        clippy::type_complexity,
        reason = "a table of cases: each makes its packs and gives the lines it wants"
    )]
    let cases: Vec<(&str, Box<dyn Fn(&Case) -> Vec<Want>>)> = vec![
        (
            "cli-problem-unread",
            Box::new(|case: &Case| {
                fs::remove_dir_all(case.path(PRODUCT)).unwrap();
                vec![Want::Head(format!(
                    "hbs: 팩 자리 product: {}: 읽지 못했다: ",
                    case.shown(PRODUCT)
                ))]
            }),
        ),
        (
            "cli-problem-nomanifest",
            Box::new(|case: &Case| {
                fs::create_dir_all(case.path(&format!("{PRODUCT}/빈 팩"))).unwrap();
                vec![Want::Is(
                    "hbs: 팩 자리 product: 빈 팩: pack.toml이 없다".to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-toomany",
            Box::new(|case: &Case| {
                for index in 0..=hbs_files::PLACE_PACKS_MAX {
                    fs::create_dir_all(case.path(&format!("{PROJECT_PACKS}/팩 {index}"))).unwrap();
                }
                vec![Want::Is(
                    "hbs: 팩 자리 project: 팩 폴더가 256개보다 많다. 어느 것도 읽지 않았다"
                        .to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-toolarge",
            Box::new(|case: &Case| {
                let mut text = "id = \"big\"\n".to_owned();
                text.push_str(&"#".repeat(1 << 20));
                case.write(&format!("{PROJECT_PACKS}/big/pack.toml"), text);
                vec![Want::Is(
                    "hbs: 팩 자리 project: big: pack.toml이 1048576바이트보다 크다".to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-manifest",
            Box::new(move |case: &Case| {
                case.write(
                    &format!("{PROJECT_PACKS}/wrong/pack.toml"),
                    "id = \"other\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\"]\n",
                );
                vec![Want::Head(format!(
                    "{}\\wrong\\pack.toml:1:6 error[name-mismatch] ",
                    project_packs(case)
                ))]
            }),
        ),
        (
            "cli-problem-nottoml",
            Box::new(move |case: &Case| {
                case.write(&format!("{PROJECT_PACKS}/bad/pack.toml"), "id = \n");
                vec![Want::Excerpt {
                    head: format!("hbs: {}\\bad\\pack.toml:1:", project_packs(case)),
                    last: "  1 | id = ".to_owned(),
                }]
            }),
        ),
        (
            "cli-problem-nottext",
            Box::new(move |case: &Case| {
                case.write(
                    &format!("{PROJECT_PACKS}/bin/pack.toml"),
                    b"id = \"\xFF\"\n",
                );
                vec![Want::Is(format!(
                    "hbs: {}\\bin\\pack.toml:1:7: UTF-8이 아니다: \\xFF\\x22\\x0A",
                    project_packs(case)
                ))]
            }),
        ),
        (
            "cli-problem-missing",
            Box::new(move |case: &Case| {
                typed_pack(case, PROJECT_PACKS, "gone", TYPE_X);
                fs::remove_file(case.path(&format!("{PROJECT_PACKS}/gone/types/t.type.toml")))
                    .unwrap();
                vec![Want::Is(format!(
                    "hbs: {}\\gone\\types\\t.type.toml: 팩이 나열한 파일이 없다",
                    project_packs(case)
                ))]
            }),
        ),
        (
            "cli-problem-unreadable",
            Box::new(move |case: &Case| {
                typed_pack(case, PROJECT_PACKS, "dir", TYPE_X);
                let file = case.path(&format!("{PROJECT_PACKS}/dir/types/t.type.toml"));
                fs::remove_file(&file).unwrap();
                fs::create_dir_all(&file).unwrap();
                vec![Want::Head(format!(
                    "hbs: {}\\dir\\types\\t.type.toml: 파일을 읽지 못했다: ",
                    project_packs(case)
                ))]
            }),
        ),
        (
            "cli-problem-findings",
            Box::new(|case: &Case| {
                typed_pack(
                    case,
                    PRODUCT,
                    "fx",
                    "type = \"fx.t@1\"\nper_channel = false\nsafe = \"none\"\nbogus = 1\n\n[verb.spin]\neffect = \"energize\"\n\n[twin]\n",
                );
                vec![Want::Head(format!(
                    "{}\\fx\\types\\t.type.toml:4:1 error[key-unknown] ",
                    case.shown(PRODUCT)
                ))]
            }),
        ),
        (
            "cli-static-driver",
            Box::new(|case: &Case| {
                case.pack(
                    PROJECT_PACKS,
                    "coded",
                    &[("bin/x.exe", "not run")],
                    "\n[[driver]]\nid = \"coded.run\"\nimplements = [\"relay@1\"]\nrun = { program = \"bin/x.exe\" }\n",
                );
                // Registry inspection reads static declarations without launching or trusting the dummy executable.
                Vec::new()
            }),
        ),
        (
            "cli-problem-conflict",
            Box::new(|case: &Case| {
                case.acme(PROJECT_PACKS);
                case.write(
                    &format!("{PROJECT_PACKS}/acme/types/x.type.toml"),
                    TYPE_X.replace("100 ms", "200 ms"),
                );
                vec![Want::Is(
                    "hbs: 팩 acme: 자리 product, project의 바이트가 같지 않다. 어느 쪽도 쓰지 않는다"
                        .to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-packpin",
            Box::new(|case: &Case| {
                case.write(
                    &format!("{PROJECT}/hbstudio.toml"),
                    "schema = 1\n\n[pack]\nacme = \"=9.0.0\"\n",
                );
                vec![Want::Is(
                    "hbs: 팩 acme: 고정 =9.0.0에 맞는 팩이 없다".to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-typepin",
            Box::new(|case: &Case| {
                case.write(
                    &format!("{PROJECT}/hbstudio.toml"),
                    "schema = 1\n\n[type]\n\"acme.y\" = 1\n",
                );
                vec![Want::Is(
                    "hbs: 타입 acme.y: 고정한 major를 낸 팩이 없다: 1".to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-symbol",
            Box::new(|case: &Case| {
                typed_pack(
                    case,
                    PRODUCT,
                    "u",
                    &unit_type(
                        "u",
                        "\n[unit.\"r p m\"]\ndimension = \"u.speed\"\nfactor = \"1\"\n",
                    ),
                );
                vec![Want::Is(
                    "hbs: 팩 u: 단위 r p m: 기호가 이름이 아니다".to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-factor",
            Box::new(|case: &Case| {
                typed_pack(
                    case,
                    PRODUCT,
                    "u",
                    &unit_type(
                        "u",
                        "\n[unit.rpm]\ndimension = \"u.speed\"\nfactor = \"0\"\n",
                    ),
                );
                vec![Want::Is(
                    "hbs: 팩 u: 단위 rpm: 배율이 0보다 크지 않다".to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-dimension",
            Box::new(|case: &Case| {
                typed_pack(
                    case,
                    PRODUCT,
                    "u",
                    &unit_type(
                        "u",
                        "\n[unit.rpm]\ndimension = \"beta.speed\"\nfactor = \"1\"\n",
                    ),
                );
                vec![Want::Is(
                    "hbs: 팩 u: 단위 rpm: 모르는 차원 beta.speed".to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-taken",
            Box::new(|case: &Case| {
                typed_pack(
                    case,
                    PRODUCT,
                    "u",
                    &unit_type("u", "\n[unit.V]\ndimension = \"voltage\"\nfactor = \"1\"\n"),
                );
                vec![Want::Is(
                    "hbs: 단위 V: 이미 있거나 여러 팩이 함께 선언했다(u). 어느 쪽도 쓰지 않는다"
                        .to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-base",
            Box::new(|case: &Case| {
                typed_pack(
                    case,
                    PRODUCT,
                    "u",
                    &unit_type(
                        "u",
                        "\n[unit.krpm]\ndimension = \"u.speed\"\nfactor = \"1000\"\n",
                    ),
                );
                vec![Want::Is(
                    "hbs: 팩 u: 차원 u.speed에 배율이 1인 단위가 없다".to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-twin",
            Box::new(|case: &Case| {
                typed_pack(
                    case,
                    PROJECT_PACKS,
                    "port",
                    "type = \"port.p@1\"\nper_channel = false\nsafe = \"none\"\ntwin = \"none\"\n\n[verb.send]\neffect = \"unguarded\"\n",
                );
                vec![Want::Is(
                    "hbs: 팩 port: types/t.type.toml: 타입 port.p@1에 쌍둥이가 없다. 그것은 제품 팩만 할 수 있다"
                        .to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-duptype",
            Box::new(|case: &Case| {
                let fan = "type = \"dup.t@1\"\nper_channel = false\nsafe = \"none\"\n\n[verb.spin]\neffect = \"stimulate\"\n\n[twin]\n";
                // Two packs of the name space `dup` (GEN-R-15: a type id is of its pack's).
                typed_pack(case, PRODUCT, "dup", fan);
                typed_pack(case, PRODUCT, "dup.two", fan);
                vec![Want::Is(
                    "hbs: 타입 dup.t@1: 여러 팩이 함께 선언했다(dup, dup.two). 어느 쪽도 쓰지 않는다"
                        .to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-groupline",
            Box::new(|case: &Case| {
                group_pack(
                    case,
                    "g",
                    &[("g.absent@1", "commands/c.hbt", "group other\n")],
                );
                vec![Want::Is(
                    "hbs: 팩 g: commands/c.hbt: 그룹 g.absent@1의 group 줄이 하나가 아니다(없음)"
                        .to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-dupcommand",
            Box::new(|case: &Case| {
                group_pack(
                    case,
                    "acme.x",
                    &[(
                        "acme.x.off@1",
                        "commands/off.hbt",
                        "group off\n  wait 1 ms\n",
                    )],
                );
                vec![Want::Is(
                    "hbs: 명령 acme.x.off@1: 여러 팩이 함께 선언했다(acme, acme.x). 어느 쪽도 쓰지 않는다"
                        .to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-recursion",
            Box::new(|case: &Case| {
                let text = "group loop_a\n  call r.loop_b\ngroup loop_b\n  call r.loop_a\n";
                group_pack(
                    case,
                    "r",
                    &[
                        ("r.loop_a@1", "commands/loop.hbt", text),
                        ("r.loop_b@1", "commands/loop.hbt", text),
                    ],
                );
                vec![Want::Is(
                    "hbs: 그룹이 서로를 부른다: r.loop_a@1 → r.loop_b@1 → r.loop_a@1".to_owned(),
                )]
            }),
        ),
        (
            "cli-problem-deep",
            Box::new(|case: &Case| {
                let deepest = hbs_catalog::MAX_CALL_DEPTH + 1;
                let mut text = String::new();
                for level in 0..deepest {
                    text.push_str(&format!("group g{level}\n  call d.g{}\n", level + 1));
                }
                text.push_str(&format!("group g{deepest}\n  wait 1 ms\n"));
                let ids: Vec<String> = (0..=deepest).map(|level| format!("d.g{level}@1")).collect();
                let groups: Vec<(&str, &str, &str)> = ids
                    .iter()
                    .map(|id| (id.as_str(), "commands/deep.hbt", text.as_str()))
                    .collect();
                group_pack(case, "d", &groups);
                vec![Want::Is("hbs: 그룹 d.g0@1: 호출이 8겹보다 깊다".to_owned())]
            }),
        ),
    ];
    for (prefix, make) in cases {
        let case = Case::standard(prefix);
        let wanted = make(&case);
        let lines = problem_lines(&case);
        let rest = &lines[..];
        match wanted.as_slice() {
            [Want::Excerpt { head, last }] => {
                assert!(rest.len() >= 2, "{prefix}: {lines:?}");
                assert!(rest[0].starts_with(head.as_str()), "{prefix}: {lines:?}");
                assert_eq!(rest.last(), Some(last), "{prefix}");
            }
            _ => {
                assert_eq!(rest.len(), wanted.len(), "{prefix}: {lines:?}");
                for (line, want) in rest.iter().zip(&wanted) {
                    match want {
                        Want::Is(text) => assert_eq!(line, text, "{prefix}"),
                        Want::Head(head) => {
                            assert!(line.starts_with(head.as_str()), "{prefix}: {line} / {head}");
                        }
                        Want::Excerpt { .. } => panic!("{prefix}: an excerpt is the only line"),
                    }
                }
            }
        }
    }
}

// A10: the pack groups a test file reaches.

/// Only the command files a test file's calls reach are in its plan input, and a group a
/// reached group calls is reached too (the reference plan `demo_fan_limit` has no command file:
/// its test calls none). Slips: every command file of the registry given, the calls of a reached
/// command file not followed, a reached file given twice.
#[test]
fn a_plan_input_holds_the_command_files_its_calls_reach_and_no_other() {
    let case = Case::standard("cli-loader-reach");
    group_pack(
        &case,
        "chain",
        &[
            (
                "chain.outer@1",
                "commands/outer.hbt",
                "group outer\n  call chain.inner\n",
            ),
            (
                "chain.inner@1",
                "commands/inner.hbt",
                "group inner\n  wait 1 ms\n",
            ),
            (
                "chain.other@1",
                "commands/other.hbt",
                "group other\n  wait 2 ms\n",
            ),
        ],
    );
    let plain = case.load_one(TEST, DUT);
    assert_eq!(plain.loaded().plan.files(), [digest(TEST_TEXT.as_bytes())]);
    let calling = "uses acme.x dev\n\ntest First\n  call chain.outer\n  call chain.outer\n";
    case.write(TEST, calling);
    let load = case.load_one(TEST, DUT);
    assert_eq!(
        load.loaded().plan.files(),
        [
            digest(calling.as_bytes()),
            digest("group outer\n  call chain.inner\n".as_bytes()),
            digest("group inner\n  wait 1 ms\n".as_bytes()),
        ]
    );
    assert!(
        load.err.iter().all(|line| !line.contains("unresolved")),
        "{:?}",
        load.err
    );
}

// A10: the plan.

/// The files of a plan input, by the plan's file numbers: the test file, the files its imports
/// reach, the procedure file, the command files of the pack groups (A10), and `build` of the one
/// file (`hbs plan`) gives the plan `build_run` gives of it. Slips: another order, the
/// procedure file or the command files not given, `build_run` and `build` disagreeing.
#[test]
fn a_plan_input_holds_the_test_file_its_closure_the_procedure_and_the_command_files() {
    let case = Case::standard("cli-loader-files");
    case.write(
        TEST,
        "import '공통/명령 a.hbt'\nuses acme.x dev\n\ntest First\n  call pause\n  call dut.rest\n  call acme.go dev=dev\n",
    );
    case.write(
        "프로젝트 폴더/tests/공통/명령 a.hbt",
        "group pause\n  wait 1 ms\n",
    );
    case.write(
        DUT,
        "schema = 1\nname = \"board\"\nprocedures = \"절차.hbt\"\n\n[role.dev]\ntype = \"acme.x\"\n",
    );
    case.write("프로젝트 폴더/duts/절차.hbt", "group rest\n  wait 2 ms\n");
    let one = case.load_one(TEST, DUT);
    let plan = &one.loaded().plan;
    let digest_of = |relative: &str| digest(&fs::read(case.path(relative)).unwrap());
    assert_eq!(
        plan.files(),
        [
            digest_of(TEST),
            digest_of("프로젝트 폴더/tests/공통/명령 a.hbt"),
            digest_of("프로젝트 폴더/duts/절차.hbt"),
            digest(GROUP_GO.as_bytes()),
        ]
    );
    let titles: Vec<&str> = plan
        .tests()
        .iter()
        .map(|test| test.title.as_str())
        .collect();
    assert_eq!(titles, ["First"]);
    assert!(
        one.err.iter().all(|line| !line.contains("unresolved")),
        "{:?}",
        one.err
    );
    let run = case.load(&[TEST], DUT);
    assert_eq!(&run.loaded().plan, plan);
    assert_eq!(run.err, one.err);
}

// The lines of the error stream and what counts.

/// The order of 20.5 item 2 when the load finishes: the plan's diagnostics of the test file,
/// the run's profile chain, the listed profiles' chains, then the registry problem lines (the
/// user place's first, then the places', then the diagnostics of a pack's type file). An error
/// of the plan counts; warnings and registry problems (an error of a type file among them) do
/// not. Slips: another order, a part left out, a registry problem counted, a warning counted.
#[test]
fn a_finished_load_writes_its_lines_in_the_order_of_20_5() {
    let case = Case::standard("cli-loader-order");
    fs::create_dir_all(case.path(&format!("{PRODUCT}/빈 팩"))).unwrap();
    typed_pack(
        &case,
        PRODUCT,
        "fx",
        "type = \"fx.t@1\"\nper_channel = false\nsafe = \"none\"\nbogus = 1\n\n[verb.spin]\neffect = \"energize\"\n\n[twin]\n",
    );
    case.write(
        TEST,
        "uses acme.x dev\n\ntest First\n  duts board board_a\n  dev.off\n  within 1 s\n    expect dev.state == off\n",
    );
    case.write(
        "프로젝트 폴더/duts/board_a.dut.toml",
        "schema = 1\nname = \"board_a\"\n\n[role.dev]\ntype = \"acme.x\"\n",
    );
    let load = case.load(&[TEST], DUT);
    assert!(!load.loaded().findings, "{:?}", load.err);
    let place = |line: &String| {
        if line.starts_with(&case.shown(TEST)) {
            "test"
        } else if line.starts_with(&case.shown(DUT)) {
            "dut"
        } else if line.starts_with(&case.shown("프로젝트 폴더/duts/board_a.dut.toml")) {
            "listed"
        } else if line.starts_with("hbs: 팩 자리") || line.starts_with(&case.shown(PRODUCT)) {
            "registry"
        } else {
            "other"
        }
    };
    let mut places: Vec<&str> = load.err.iter().map(place).collect();
    places.dedup();
    assert_eq!(
        places,
        ["test", "dut", "listed", "registry"],
        "{:?}",
        load.err
    );
    let registry: Vec<&String> = load
        .err
        .iter()
        .filter(|line| place(line) == "registry")
        .collect();
    assert_eq!(registry.len(), 2, "{:?}", load.err);
    assert_eq!(registry[0], "hbs: 팩 자리 product: 빈 팩: pack.toml이 없다");
    assert!(
        registry[1].starts_with(&format!(
            "{}:4:1 error[key-unknown] ",
            case.shown(&format!("{PRODUCT}/fx/types/t.type.toml"))
        )),
        "{:?}",
        load.err
    );
    assert!(
        load.err
            .iter()
            .any(|line| line.starts_with(&case.shown(DUT))
                && line.contains(" warning[sim-model-missing] ")),
        "{:?}",
        load.err
    );

    case.write(
        TEST,
        "uses acme.x dev\nuses acme.nothing box\n\ntest First\n  dev.off\n",
    );
    let load = case.load(&[TEST], DUT);
    assert!(load.loaded().findings);
    let places: Vec<&str> = load.err.iter().map(place).collect();
    assert_eq!(places.first(), Some(&"test"), "{:?}", load.err);
}

/// A load that stops writes the diagnostics of the files read so far (the test file's script,
/// the profile chain, the model) and the registry problem lines, then its message (20.4).
/// Slips: a part of what was read left out, the message before them, the plan's diagnostics
/// of a plan that was not built.
#[test]
fn a_load_that_stops_writes_what_it_read_then_its_message() {
    let case = Case::standard("cli-loader-stop");
    case.write(TEST, "uses acme.x dev\n\ntest First\n  dev.off\tnow\n");
    case.write(
        DUT,
        "schema = 1\nname = \"board\"\nsim = \"board.sim.toml\"\n\n[role.dev]\ntype = \"acme.x\"\n",
    );
    case.write("프로젝트 폴더/duts/board.sim.toml", "unknown = 1\n");
    let load = case.load(&[TEST], DUT);
    let model = case.path("프로젝트 폴더/duts/board.sim.toml");
    assert_eq!(
        load.error(),
        &CliError::Decode {
            path: model.clone()
        }
    );
    let n = load.err.len();
    assert!(n >= 3, "{:?}", load.err);
    assert!(load.err[0].starts_with(&case.shown(TEST)), "{:?}", load.err);
    assert!(
        load.err[n - 2].starts_with(&format!("{}:1:1 error[", model.display())),
        "{:?}",
        load.err
    );
    assert_eq!(
        load.err[n - 1],
        format!(
            "hbs: {}: 내용을 쓸 수 없다(문제 진단 1개, 위에 적었다)",
            model.display()
        )
    );
}

// A0.

/// No test file is `TestCount { count: 0 }` with the words of 20.9 (from S2-N16b on; the words
/// of 8.2 before); the paths are checked Unicode in the order of A0: the test files, the
/// profile, the product place. Slips: another order, a lossy text standing in for the path,
/// the stage-1 words.
#[test]
fn a0_checks_the_count_and_the_paths_before_anything_is_read() {
    let case = Case::standard("cli-loader-a0");
    let load = case.load(&[], DUT);
    assert_eq!(load.error(), &CliError::TestCount { count: 0 });
    assert_eq!(load.err, ["hbs: 테스트 파일이 없다"]);

    let lone = |base: &Path, file: &str| {
        let mut units: Vec<u16> = base.as_os_str().encode_wide_units();
        units.push(u16::from(b'\\'));
        units.push(0xD800);
        units.extend(file.encode_utf16());
        PathBuf::from(OsString::from_wide(&units))
    };
    let odd_test = lone(&case.path("프로젝트 폴더/tests"), ".hbt");
    let odd_dut = lone(&case.path("프로젝트 폴더/duts"), ".dut.toml");
    let given = |path: &Path| InputRef {
        path: path.to_path_buf(),
        expected: None,
    };
    let load = case.load_given(Tests::Run(&[given(&odd_test)]), &given(&odd_dut));
    assert_eq!(load.error(), &CliError::NotUnicode { path: odd_test });
    let load = case.load_given(Tests::Run(&[case.given(TEST)]), &given(&odd_dut));
    assert_eq!(load.error(), &CliError::NotUnicode { path: odd_dut });

    let installed = lone(&case.path("설치 폴더"), "");
    let odd_install = Case {
        root: case.root.clone(),
        install: Install::beside(&installed.join("hbs.exe")),
    };
    let load = odd_install.load(&[TEST], DUT);
    assert_eq!(
        load.error(),
        &CliError::NotUnicode {
            path: odd_install.install.packs().to_path_buf()
        }
    );
}

/// A0 of `hbs run` (`hbs_cli.md` 20.4, 6.1 step 0): its `out` is checked Unicode after the
/// product place and made absolute (`std::path::absolute`, nothing on disk looked at), and one
/// that cannot be is `OutPath` with the words of 8.2; nothing is read before. `check` and
/// `plan` give no `out`. Slips: `out` checked before the product place, a lossy text for it, an
/// `out` kept relative, a test file read before the refusal.
#[test]
fn a0_of_run_checks_its_out_after_the_product_place_and_makes_it_absolute() {
    let case = Case::standard("cli-loader-a0-run");
    let run = |case: &Case, out: &Path| {
        let tests = [case.given(TEST)];
        let dut = case.given(DUT);
        let mut err = Vec::new();
        let result = load(
            &Request {
                tests: Tests::Run(&tests),
                dut: &dut,
                selection: &hbs_plan::Selection::default(),
                out: Some(out),
                suite: None,
            },
            &case.install,
            &mut err,
        );
        (result, String::from_utf8(err).unwrap())
    };
    let (result, _) = run(&case, Path::new(r"기록 폴더"));
    let loaded = result.unwrap();
    assert_eq!(
        loaded.out,
        Some(std::path::absolute(Path::new(r"기록 폴더")).unwrap())
    );
    assert!(loaded.out.as_ref().unwrap().is_absolute());
    assert_eq!(case.load(&[TEST], DUT).loaded().out, None);

    let (result, err) = run(&case, Path::new(""));
    let Err(CliError::OutPath { path, detail }) = result else {
        panic!("{err}");
    };
    assert_eq!(path, PathBuf::new());
    assert_eq!(
        err,
        format!(
            "hbs: --out : 절대 경로로 만들지 못했다: 운영체제 원문: {detail}
"
        )
    );

    let mut units: Vec<u16> = "기록".encode_utf16().collect();
    units.push(0xD800);
    let odd_out = PathBuf::from(OsString::from_wide(&units));
    let (result, err) = run(&case, &odd_out);
    assert_eq!(
        result.unwrap_err(),
        CliError::NotUnicode {
            path: odd_out.clone()
        }
    );
    assert_eq!(err.lines().count(), 1, "{err}");
    // The product place comes first.
    let mut installed: Vec<u16> = case.path("설치 폴더").as_os_str().encode_wide_units();
    installed.push(0xD800);
    let odd_install = Case {
        root: case.root.clone(),
        install: Install::beside(&PathBuf::from(OsString::from_wide(&installed)).join("hbs.exe")),
    };
    let (result, _) = run(&odd_install, &odd_out);
    assert_eq!(
        result.unwrap_err(),
        CliError::NotUnicode {
            path: odd_install.install.packs().to_path_buf()
        }
    );
}

/// The UTF-16 units of a path (`OsStr::encode_wide`).
trait WideUnits {
    fn encode_wide_units(&self) -> Vec<u16>;
}

impl WideUnits for std::ffi::OsStr {
    fn encode_wide_units(&self) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        self.encode_wide().collect()
    }
}

// A11: the types the simulator is given (S2-C decisions 51 C3).

/// A role of the profile that no `uses` line names, whose type the registry does not find, or
/// finds in two majors (the project pack `beta` declares `beta.y@1` and `beta.y@2`), stops A11
/// when the plan passed its checks, with the role and the type named; when the plan did not
/// pass, the roles are not looked at (the refused plan starts no simulator) and the simulator's
/// types are those found. Slips: the role skipped (the simulator would be launched without its
/// type), the role a `uses` line binds named instead, `Missing` and `Ambiguous` swapped, the
/// load stopped for a refused plan (its record would not be written).
#[test]
fn a_role_no_line_names_whose_type_the_registry_does_not_find_stops_a11() {
    let case = Case::standard("cli-loader-role-type");
    let beta = |major: u32| {
        format!(
            "type = \"beta.y@{major}\"\nper_channel = false\nsafe = \"none\"\n\n[verb.spin]\neffect = \"stimulate\"\n\n[twin]\n"
        )
    };
    let (first, second) = (beta(1), beta(2));
    case.pack(
        PROJECT_PACKS,
        "beta",
        &[
            ("types/y1.type.toml", &first),
            ("types/y2.type.toml", &second),
        ],
        "\n[[type]]\nfile = \"types/y1.type.toml\"\n\n[[type]]\nfile = \"types/y2.type.toml\"\n",
    );
    let spare = name("spare");
    for (written, error, message) in [
        (
            "acme.nosuch",
            CliError::RoleTypeMissing {
                role: spare.clone(),
                type_name: type_name("acme.nosuch"),
            },
            "hbs: 프로필의 역할 spare의 타입 acme.nosuch: 쓸 수 있는 팩 가운데 주는 것이 없다. 시뮬레이터를 띄우지 않았다",
        ),
        (
            "beta.y",
            CliError::RoleTypeAmbiguous {
                role: spare.clone(),
                type_name: type_name("beta.y"),
            },
            "hbs: 프로필의 역할 spare의 타입 beta.y: major가 레지스트리에 둘 이상이다. 시뮬레이터를 띄우지 않았다",
        ),
    ] {
        case.write(
            DUT,
            format!("{DUT_TEXT}\n[role.spare]\ntype = \"{written}\"\n"),
        );
        let load = case.load(&[TEST], DUT);
        let inputs = &load.loaded().inputs;
        let Err(stopped) = for_simulator(inputs, true) else {
            panic!("{written}: A11 did not stop");
        };
        assert_eq!(stopped.error, error);
        assert_eq!(stopped.message, message);
        let Ok(found) = for_simulator(inputs, false) else {
            panic!("{written}: A11 stopped for a plan that did not pass");
        };
        let ids: Vec<String> = found.types.iter().map(|(id, _)| id.to_string()).collect();
        assert_eq!(ids, ["acme.x@1"], "{written}");
    }
}

/// S3-CX a: bounded reads precede image parsing, and the inclusive bound is accepted.
#[test]
fn image_budget_is_an_unreadable_fact_and_does_not_clip_the_image() {
    let case = Case::standard("cli-loader-image-budget");
    case.write(
        DUT,
        format!(
            "{DUT_TEXT}\n[image]\napp = {{ path = \"image.bin\", format = \"binary\", base = 0 }}\n"
        ),
    );
    let path = case.write("프로젝트 폴더/duts/image.bin", b"");
    let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_len(67_108_865).unwrap();
    drop(file);
    let load = case.load(&[TEST], DUT);
    assert_eq!(
        load.loaded().inputs.images,
        [ImageFact {
            name: name("app"),
            state: ImageState::Unreadable {
                detail: format!(
                    "읽지 못했다: {}: 쓸 수 없음(입력 한도): 크기 67108865바이트, 한도 67108864바이트",
                    path.display()
                ),
            },
        }]
    );
    let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_len(67_108_864).unwrap();
    drop(file);
    let load = case.load(&[TEST], DUT);
    assert!(matches!(&load.loaded().inputs.images[0].state,
        ImageState::Present { segments, .. } if segments == &[AddressRange { first: 0, last: 67_108_863 }]));
    fs::remove_dir_all(case.root.parent().unwrap()).unwrap();
}

//! `hbs convert <test.csv> <new.hbt> [--draft]` (ADR 0038 and 0056, `hbs_cli.md` 23): its
//! arguments, and the command called in this process on files written in a scratch folder with
//! Hangul and a space. The registry is the one at the new file's place: a project whose pack
//! `example` has a CSV map of version 2 beside the stage-2 std pack in the product place.
//!
//! The slip each case catches is named on it.

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use hbs_cli::{Command, ConvertCode, ConvertRequest, Install, UsageError, convert, parse_args};
use hbs_testkit::scratch_dir;

use crate::check::std_pack;

/// The CSV map of the project pack: version 2, a wait under the name `Pause`. The stage-2 std pack
/// of the product place has no map.
const MAP: &str = "version = 2\n\n[[command]]\nnames = [\"Pause\"]\nkind = \"wait\"\nmember = \"wait\"\nrole = \"none\"\nparams = { ms = \"duration_ms\" }\n";

const MANIFEST: &str = "id = \"example\"\nversion = \"0.1.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"csv-map.toml\"]\n";

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description";

/// One case: the install with the std pack in its product place, a project with the pack
/// `example`, and the folder `tests` of the project for the new files.
struct Case {
    root: PathBuf,
    install: Install,
}

/// What one call gave.
struct Called {
    code: ConvertCode,
    out: String,
    err: Vec<String>,
}

impl Case {
    fn new(prefix: &str) -> Case {
        let root = scratch_dir(prefix).join("변환 시험");
        let install = Install::beside(&root.join("설치 폴더").join("hbs.exe"))
            .with_user_packs(root.join("사용자 자리").join("packs"));
        std_pack(install.packs());
        let case = Case { root, install };
        case.write("프로젝트/hbstudio.toml", "schema = 1\n");
        case.write("프로젝트/.hbstudio/packs/example/pack.toml", MANIFEST);
        case.write("프로젝트/.hbstudio/packs/example/csv-map.toml", MAP);
        fs::create_dir_all(case.path("프로젝트/tests")).unwrap();
        case
    }

    fn path(&self, relative: &str) -> PathBuf {
        relative
            .split('/')
            .fold(self.root.clone(), |path, segment| path.join(segment))
    }

    fn write(&self, relative: &str, text: &str) -> PathBuf {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    fn convert(&self, source: &str, destination: &str, draft: bool) -> Called {
        let request = ConvertRequest {
            source: self.path(source),
            destination: self.path(destination),
            draft,
        };
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = convert(&request, &self.install, &mut out, &mut err)
            .unwrap_or_else(|e| panic!("stopped: {e:?}\n{}", String::from_utf8_lossy(&err)));
        Called {
            code,
            out: String::from_utf8(out).unwrap(),
            err: String::from_utf8(err)
                .unwrap()
                .lines()
                .map(str::to_owned)
                .collect(),
        }
    }
}

/// The library transcript of this binary is Korean (support::supervised).
fn korean() {
    assert_eq!(
        hbs_cli::presentation::select(hbs_schema::language::Language::Korean),
        Ok(())
    );
}

fn args(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

/// `hbs_cli.md` 23.1: the CSV file, then the new `.hbt` file, `--draft` once anywhere. The
/// slips these catch: the two files swapped, `--draft` taken twice or not at all, a third file
/// taken, a new file that is no `.hbt`, an unknown option taken.
#[test]
fn convert_takes_a_csv_a_new_hbt_and_draft_once() {
    let request = |draft| {
        Ok(Command::Convert(ConvertRequest {
            source: PathBuf::from("a b.csv"),
            destination: PathBuf::from("새 파일.hbt"),
            draft,
        }))
    };
    assert_eq!(
        parse_args(&args(&["convert", "a b.csv", "새 파일.hbt"])),
        request(false)
    );
    assert_eq!(
        parse_args(&args(&["convert", "--draft", "a b.csv", "새 파일.hbt"])),
        request(true)
    );
    assert_eq!(
        parse_args(&args(&["convert", "a b.csv", "새 파일.hbt", "--draft"])),
        request(true)
    );
    for (words, error) in [
        (
            vec!["convert"],
            UsageError::Missing {
                option: "<test.csv>",
            },
        ),
        (
            vec!["convert", "a.csv"],
            UsageError::Missing {
                option: "<new.hbt>",
            },
        ),
        (
            vec!["convert", "a.csv", "b.hbt", "--draft", "--draft"],
            UsageError::Repeated { option: "--draft" },
        ),
        (
            vec!["convert", "a.csv", "b.hbt", "c.hbt"],
            UsageError::Unknown {
                argument: "c.hbt".into(),
            },
        ),
        (
            vec!["convert", "a.csv", "b.txt"],
            UsageError::NotHbt {
                argument: "b.txt".into(),
            },
        ),
        (
            vec!["convert", "a.csv", ".hbt"],
            UsageError::NotHbt {
                argument: ".hbt".into(),
            },
        ),
        (
            vec!["convert", "--strict", "a.csv", "b.hbt"],
            UsageError::Unknown {
                argument: "--strict".into(),
            },
        ),
        (
            vec!["convert", "", "b.hbt"],
            UsageError::Missing {
                option: "<test.csv>",
            },
        ),
    ] {
        assert_eq!(parse_args(&args(&words)), Err(error), "{words:?}");
    }
}

/// `hbs_cli.md` 23.2 and 23.3: the strict conversion of a CSV whose rows all convert makes the
/// new file with the conversion's bytes and ends with 0; one with a row that does not convert
/// makes nothing, writes each refusal after the CSV's path and ends with 2; the draft of that
/// CSV makes the draft, says its one line and ends with 1. The project pack's map of version 2
/// is read. The slips these catch: a file made of a refused conversion, a draft written as if
/// it converted, the project's map not read.
#[test]
fn convert_makes_the_strict_conversion_or_the_draft() {
    korean();
    let case = Case::new("cli-convert");
    let good = format!("{HEADER}\n1,1,Pause,ms=5,0,쉼\n1,2,Pause,ms=7,0,\n");
    case.write("밖/좋은 파일.csv", &good);
    let made = case.convert("밖/좋은 파일.csv", "프로젝트/tests/좋은 파일.hbt", false);
    assert_eq!(made.code, ConvertCode::Converted, "{:?}", made.err);
    assert!(made.out.is_empty());
    assert_eq!(
        fs::read_to_string(case.path("프로젝트/tests/좋은 파일.hbt")).unwrap(),
        "test 1\n  on fail continue\n  step 1\n    # 쉼\n    wait 5 ms\n  step 2\n    wait 7 ms\n"
    );
    let partial = format!("{HEADER}\n1,1,Pause,ms=5,0,\n1,2,PowerCycle,count=3,0,설명\n");
    let source = case.write("밖/일부.csv", &partial);
    let refused = case.convert("밖/일부.csv", "프로젝트/tests/일부.hbt", false);
    assert_eq!(refused.code, ConvertCode::Errored);
    assert!(!case.path("프로젝트/tests/일부.hbt").exists());
    let shown = source.display().to_string();
    assert_eq!(
        refused.err,
        [
            format!(
                "{shown}:3 · 변환할 수 없음(풀리지 않음: PowerCycle) · 1,2,PowerCycle,count=3,0,설명"
            ),
            format!("hbs: {shown}: 변환하지 않았다(위에 적은 1개). 아무것도 쓰지 않았다"),
        ]
    );
    let drafted = case.convert("밖/일부.csv", "프로젝트/tests/일부.hbt", true);
    assert_eq!(drafted.code, ConvertCode::Unconverted, "{:?}", drafted.err);
    let destination = case.path("프로젝트/tests/일부.hbt");
    assert_eq!(
        fs::read_to_string(&destination).unwrap(),
        "test 1\n  on fail continue\n  step 1\n    wait 5 ms\n  step 2\n    unconverted unresolved '1,2,PowerCycle,count=3,0,설명'\n"
    );
    assert_eq!(
        drafted.out,
        format!(
            "초안(변환 안 된 줄 1) · {} · 바뀐 행 1 · 풀리지 않음 1\n",
            destination.display()
        )
    );
    // The draft of a CSV whose rows all convert is the strict conversion, and ends with 0.
    let again = case.convert("밖/좋은 파일.csv", "프로젝트/tests/초안.hbt", true);
    assert_eq!(again.code, ConvertCode::Converted);
    assert_eq!(
        again.out,
        format!(
            "초안(변환 안 된 줄 0) · {} · 바뀐 행 2\n",
            case.path("프로젝트/tests/초안.hbt").display()
        )
    );
    assert_eq!(
        fs::read(case.path("프로젝트/tests/초안.hbt")).unwrap(),
        fs::read(case.path("프로젝트/tests/좋은 파일.hbt")).unwrap()
    );
}

/// `hbs_cli.md` 23.3: a new file that is there already is not written over, a CSV that is not
/// there or does not read has no conversion; each ends with 2 and makes nothing. The slips
/// these catch: a file written over, a draft made of a CSV whose rows do not read.
#[test]
fn convert_writes_over_nothing_and_needs_a_csv_that_reads() {
    korean();
    let case = Case::new("cli-convert-refusals");
    let good = format!("{HEADER}\n1,1,Pause,ms=5,0,\n");
    case.write("밖/a.csv", &good);
    let there = case.write("프로젝트/tests/있음.hbt", "# 그대로\n");
    let refused = case.convert("밖/a.csv", "프로젝트/tests/있음.hbt", true);
    assert_eq!(refused.code, ConvertCode::Errored);
    assert_eq!(
        refused.err,
        [format!(
            "hbs: {}: 파일이 이미 있다. 쓰지 않았다",
            there.display()
        )]
    );
    assert_eq!(fs::read_to_string(&there).unwrap(), "# 그대로\n");
    let missing = case.convert("밖/없음.csv", "프로젝트/tests/b.hbt", false);
    assert_eq!(missing.code, ConvertCode::Errored);
    assert_eq!(missing.err.len(), 1, "{:?}", missing.err);
    assert!(!case.path("프로젝트/tests/b.hbt").exists());
    case.write("밖/깨짐.csv", &format!("{HEADER}\n1,1,Pause,ms,0,\n"));
    let broken = case.convert("밖/깨짐.csv", "프로젝트/tests/c.hbt", true);
    assert_eq!(broken.code, ConvertCode::Errored);
    assert!(!case.path("프로젝트/tests/c.hbt").exists());
    assert!(broken.err[0].contains("매개변수 오류"), "{:?}", broken.err);
}

/// The hand CSVs of the review's conversion experiment (`fixtures/s7/csv/external/`, ADR 0066)
/// with a pack that has a CSV map and no type: its map names `can@1` of the product's std pack
/// (version 3 with `[roles]`). The header `Timeout` and the numbers 0 are read, and the rows of
/// `a2`, `b` and `c` go on to the slot rules, where an action's window of 10 ms is its slot
/// (ADR 0067): the strict conversion and the draft make the restated `.hbt`
/// (`fixtures/s13/slot/csv/restated/external/`). `c`'s spelling `BUS-A` is the role `BUS_A` of
/// the table. `e` converts. The pack list names the type of the other pack and its pack. The
/// slips these catch: `Timeout` or 0 still refused, the alias not said, the header line said for
/// a `WindowTime` CSV, an action's window refused as before ADR 0067, a map entry of another
/// pack's type refused, the spelling not read through `[roles]`, and a map line without the pack
/// that gives the type.
#[test]
fn external_csv_conventions_and_a_map_of_another_pack_s_type_convert() {
    korean();
    let case = Case::new("cli-convert-external");
    case.write("프로젝트/hbstudio.toml", "schema = 1\n\n[type]\ncan = 1\n");
    case.write(
        "프로젝트/.hbstudio/packs/maponly/pack.toml",
        "id = \"maponly\"\nversion = \"0.1.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"csv-map.toml\"]\n",
    );
    case.write(
        "프로젝트/.hbstudio/packs/maponly/csv-map.toml",
        include_str!("../../../../fixtures/s7/csv/external/maponly-map.toml"),
    );
    let sources = [
        (
            "a2_header_only",
            include_str!("../../../../fixtures/s7/csv/external/a2_header_only.csv"),
            include_str!("../../../../fixtures/s13/slot/csv/restated/external/a2_header_only.hbt"),
        ),
        (
            "b_zero_number",
            include_str!("../../../../fixtures/s7/csv/external/b_zero_number.csv"),
            include_str!("../../../../fixtures/s13/slot/csv/restated/external/b_zero_number.hbt"),
        ),
        (
            "c_hyphen_name",
            include_str!("../../../../fixtures/s7/csv/external/c_hyphen_name.csv"),
            include_str!("../../../../fixtures/s13/slot/csv/restated/external/c_hyphen_name.hbt"),
        ),
    ];
    for (name, csv, hbt) in sources {
        let source = case.write(&format!("밖/{name}.csv"), csv);
        let shown = source.display().to_string();
        let alias = if name == "a2_header_only" {
            format!("{shown} · 머리 Timeout을 WindowTime으로 읽음\n")
        } else {
            String::new()
        };
        let strict = case.convert(
            &format!("밖/{name}.csv"),
            &format!("프로젝트/tests/{name}.hbt"),
            false,
        );
        assert_eq!(
            strict.code,
            ConvertCode::Converted,
            "{name}: {:?}",
            strict.err
        );
        assert_eq!(strict.out, alias, "{name}");
        let destination = case.path(&format!("프로젝트/tests/{name}.hbt"));
        assert_eq!(fs::read_to_string(&destination).unwrap(), hbt, "{name}");
        let made = case.convert(
            &format!("밖/{name}.csv"),
            &format!("프로젝트/tests/{name} 초안.hbt"),
            true,
        );
        assert_eq!(made.code, ConvertCode::Converted, "{name}: {:?}", made.err);
        let drafted = case.path(&format!("프로젝트/tests/{name} 초안.hbt"));
        assert_eq!(fs::read_to_string(&drafted).unwrap(), hbt, "{name}");
        assert_eq!(
            made.out,
            format!(
                "{alias}초안(변환 안 된 줄 0) · {} · 바뀐 행 1\n",
                drafted.display()
            ),
            "{name}"
        );
    }
    case.write(
        "밖/e_split_slot.csv",
        include_str!("../../../../fixtures/s7/csv/external/e_split_slot.csv"),
    );
    let split = case.convert(
        "밖/e_split_slot.csv",
        "프로젝트/tests/e_split_slot.hbt",
        false,
    );
    assert_eq!(split.code, ConvertCode::Converted, "{:?}", split.err);
    assert!(split.out.is_empty());
    assert_eq!(
        fs::read_to_string(case.path("프로젝트/tests/e_split_slot.hbt")).unwrap(),
        include_str!("../../../../fixtures/s13/slot/csv/restated/external/e_split_slot.hbt")
    );
    let store = hbs_machine_store::read::StoreRoot::new(case.root.join("machine")).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    hbs_cli::pack_list(
        &hbs_cli::PackListRequest {
            project: Some(case.path("프로젝트")),
        },
        &case.install,
        &store,
        &mut out,
        &mut err,
    )
    .unwrap();
    let listed = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = listed.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.starts_with("project maponly 0.1.0 "))
        .unwrap_or_else(|| panic!("{listed}"));
    assert_eq!(
        lines[at + 1],
        "  대응표: 명령 2개 · 바깥 타입: can@1(std)",
        "{listed}"
    );
    let example = lines
        .iter()
        .position(|line| line.starts_with("project example 0.1.0 "))
        .unwrap_or_else(|| panic!("{listed}"));
    assert_eq!(lines[example + 1], "  대응표: 명령 1개", "{listed}");
}

/// The slot fixtures through the command (ADR 0067, `fixtures/s13/slot/csv/`): a project pack
/// whose map file is `slot-map.toml` (version 4, std `can@1` and `supply@1`) converts each of the
/// five hand CSVs to its hand `.hbt`, and refuses the one whose waits fill its window with the
/// contract's detail. A map file of the absence that maps `expected`, and a version 3 map with an
/// absence, refuse every conversion with the declaration error that names the cause. The slips
/// these catch: version 4 not read from the file, `absent` not read as an observation, a map that
/// does not read leaving conversions working.
#[test]
fn the_slot_csv_files_convert_with_the_version_4_map() {
    korean();
    let case = Case::new("cli-convert-slots");
    case.write(
        "프로젝트/hbstudio.toml",
        "schema = 1\n\n[type]\ncan = 1\nsupply = 1\n",
    );
    case.write(
        "프로젝트/.hbstudio/packs/slots/pack.toml",
        "id = \"slots\"\nversion = \"0.1.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"csv-map.toml\"]\n",
    );
    let map = "프로젝트/.hbstudio/packs/slots/csv-map.toml";
    case.write(
        map,
        include_str!("../../../../fixtures/s13/slot/csv/slot-map.toml"),
    );
    let pairs = [
        (
            "d_same_slot",
            include_str!("../../../../fixtures/s13/slot/csv/d_same_slot.csv"),
            include_str!("../../../../fixtures/s13/slot/csv/d_same_slot.hbt"),
        ),
        (
            "g_action_window",
            include_str!("../../../../fixtures/s13/slot/csv/g_action_window.csv"),
            include_str!("../../../../fixtures/s13/slot/csv/g_action_window.hbt"),
        ),
        (
            "same_key",
            include_str!("../../../../fixtures/s13/slot/csv/same_key.csv"),
            include_str!("../../../../fixtures/s13/slot/csv/same_key.hbt"),
        ),
        (
            "level_end",
            include_str!("../../../../fixtures/s13/slot/csv/level_end.csv"),
            include_str!("../../../../fixtures/s13/slot/csv/level_end.hbt"),
        ),
        (
            "absent",
            include_str!("../../../../fixtures/s13/slot/csv/absent.csv"),
            include_str!("../../../../fixtures/s13/slot/csv/absent.hbt"),
        ),
    ];
    for (name, csv, hbt) in pairs {
        case.write(&format!("밖/{name}.csv"), csv);
        let made = case.convert(
            &format!("밖/{name}.csv"),
            &format!("프로젝트/tests/{name}.hbt"),
            false,
        );
        assert_eq!(made.code, ConvertCode::Converted, "{name}: {:?}", made.err);
        assert_eq!(
            fs::read_to_string(case.path(&format!("프로젝트/tests/{name}.hbt"))).unwrap(),
            hbt,
            "{name}"
        );
    }
    let over = include_str!("../../../../fixtures/s13/slot/csv/wait_over_window.csv");
    let source = case.write("밖/wait_over_window.csv", over);
    let refused = case.convert(
        "밖/wait_over_window.csv",
        "프로젝트/tests/wait_over_window.hbt",
        false,
    );
    assert_eq!(refused.code, ConvertCode::Errored);
    let shown = source.display().to_string();
    let rows: Vec<&str> = over.lines().skip(1).collect();
    assert_eq!(
        refused.err,
        [
            format!(
                "{shown}:2 · 변환할 수 없음(관측 시각 불일치: 직접 대기가 슬롯의 창을 채움) · {}",
                rows[0]
            ),
            format!(
                "{shown}:3 · 변환할 수 없음(관측 시각 불일치: 직접 대기가 슬롯의 창을 채움) · {}",
                rows[1]
            ),
            format!("hbs: {shown}: 변환하지 않았다(위에 적은 2개). 아무것도 쓰지 않았다"),
        ]
    );
    for (file, cause) in [
        (
            include_str!("../../../../fixtures/s13/slot/csv/absent-expected-map.toml"),
            "csv-map.toml · 명령 1의 잘못된 선언 · absent / expected",
        ),
        (
            include_str!("../../../../fixtures/s13/slot/csv/absent-v3-map.toml"),
            "csv-map.toml · 명령 1의 잘못된 선언 · kind / observe",
        ),
    ] {
        fs::write(case.path(map), file).unwrap();
        let destination = format!("프로젝트/tests/{}.hbt", cause.len());
        let refused = case.convert("밖/absent.csv", &destination, false);
        assert_eq!(refused.code, ConvertCode::Errored, "{cause}");
        assert!(
            refused
                .err
                .iter()
                .any(|line| line.contains(&format!("변환할 수 없음(팩 선언 오류: {cause})"))),
            "{cause}: {:?}",
            refused.err
        );
        assert!(!case.path(&destination).exists());
    }
}

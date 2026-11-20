# S1-7 보고
- rev: 14 | package: S1-7 | status: done
- branch: pkg/S1-7 | commit: 886f4a3cb70759711a8e07d9d4cb6df0c36c9f7b | gate: PASS

(D:\hbstudio-wt\coord\packages\S1-7\report.md에 쓰려 했지만 이 하네스가 파일 쓰기를 막았다. 지시대로 같은 내용을 여기에 싣는다.)

## 변경 요약

- `crates/hbs_files/src/codec.rs`: `parse_toml`을 구현했다. 먼저 UTF-8인지 보고(`std::str::from_utf8`의 `valid_up_to`), `toml_edit::ImDocument::parse`(기능 `parse`만)로 읽은 뒤, 해석기가 낸 표·키·값을 `hbs_schema::Tree`로 옮긴다. 범위는 `hbs_schema.md` 10절의 규칙 여덟을 따른다. 해석기의 자료가 규칙과 다른 다섯 곳(`hbs_files.md` 3.3)은 원문에서 맞춰 구한다. 거부는 `Syntax { range: 해석기의 span, detail: 해석기의 message() }`다.
- `crates/hbs_files/src/input.rs`: `read_input`, `resolve_sibling`, `profile_name_of`를 구현했다.
- `TomlError::NotInThisStage`와 `InputError::NotInThisStage`를 없앴다. 이제 `hbs_files`에 `NotInThisStage`는 0건이다. 공개 표면(시그니처, 파생 trait, 나머지 갈래)은 바꾸지 않았다.
- `lib.rs`의 크레이트 문서에서 골격 문구를 걷었다.
- 시험
  - `tests/skeleton/`을 지우고 동작 시험 모듈을 더했다: `trees`, `rules`, `values`, `refusals`, `robustness`, `input_files`, `path_rules`, 그리고 공용 도우미 `support`.
  - `fixture_files`에 `types.txt` 확인을 더했다.
  - 통합 시험 대상은 여전히 하나(`tests/hbs_files.rs`)다. 시험 65개가 모두 통과한다.

## 수용 기준별 근거

### 1. 계약 문서 11절 항목

- **트리의 같음, 파일 다섯**: `trees::each_file_reads_into_its_tree_fixture`. DUT 파일 넷은 `hbs_bench::fixtures`, 타입 파일은 `hbs_catalog::fixtures::tree_supply_v1()`와 견준다. `hbs_bench.md` 11.1이 인용한 범위는 `trees::the_quoted_ranges_of_the_profile_are_found`가 확인한다.
- **`hbs_schema.md` 10절의 바이트 예 여섯과 `[a]` 없는 변형**: `rules::example_*` 일곱. 3.3절 5번은 `rules::example_rule_8_parent_with_a_later_header`다. 기대 트리는 모두 손으로 센 범위로 쓴 구조체 리터럴(`tests/support`)이다.
- **CRLF로 바꾼 파일**
  - `trees::crlf_files_read_into_the_same_trees_moved_by_one_byte_per_line`: 다섯 파일의 트리가 fixture의 모든 범위를 앞선 줄바꿈 수만큼 민 것과 같다.
  - `trees::crlf_profile_ranges_counted_by_hand`: 185바이트, `sim` 값 `36..54`, `[role.main]` `139..150`.
- **BOM이 붙은 파일**
  - `trees::files_with_a_byte_order_mark_read_into_the_same_trees_moved_by_three`: 다섯 파일, 범위 +3, 뿌리 `0..len+3`.
  - `trees::bom_profile_ranges_counted_by_hand`.
  - `rules::the_root_spans_every_byte`: `\u{feff}name = "x"`의 `name`이 `3..7`, BOM뿐인 문서의 뿌리가 `0..3`, 빈 문서.
- **겹친 키**
  - `refusals::a_key_written_twice_is_refused_at_the_second_key`: `a = 1␊b = 2␊a = 3␊`가 `Syntax`이고 범위가 `Some(12..13)`이다. 손으로 적은 값이다.
  - `refusals::every_repeated_key_or_table_is_refused`: 그 밖의 겹침 열두 꼴(따옴표 키와 맨 키, 점 키, 인라인 표, 두 번 정의한 표, 값이자 표, 표 배열과 표, 점 키로 만든 표에 머리).
- **UTF-8이 아닌 바이트**: `refusals::bytes_that_are_not_utf8_are_refused_before_parsing`. 사례 여섯이고 `valid_up_to`는 손으로 셌다. TOML로도 틀린 글이 `Syntax`가 아니라 `InvalidUtf8`로 거부되는 사례가 들어 있다.
- **부동소수와 날짜**: `values::floats_and_dates_are_other_values_kept_as_written`(`inf`, `nan`, 지수, `_`, 날짜와 시각 넷, 공백으로 구분한 시각). 같은 모듈에 정수의 모든 꼴, 글(탈출, 리터럴, 여러 줄), 참거짓, 배열과 인라인 표의 중첩, 키의 꼴이 있다.
- **`read_input`** (`input_files`)
  - `hbs_testkit::scratch_dir` 아래 `입력 파일 폴더/보드 A.dut.toml`에서 정확한 바이트와 `digest_dut_board_a()`를 얻는다.
  - 기대 다이제스트가 맞을 때는 통과하고, 다를 때는 `DigestMismatch`이고 바이트를 돌려주지 않는다.
  - 없는 파일과 폴더는 `Read`이고 경로는 준 그대로다.
  - BOM, CRLF, UTF-8이 아닌 바이트를 바꾸지 않는다.
  - `.` 조각이 든 경로를 준 그대로 돌려준다.
- **`resolve_sibling`과 `profile_name_of`** (`path_rules`): 5절의 갈래마다 사례가 있다. 경로는 `as_os_str()`로 견준다(`Path`의 같음은 `.` 조각을 숨긴다).
  - `resolve_sibling`: 형제 파일, 한글과 공백, 여러 조각, `.`과 `..`을 그대로 붙임, 부모가 없는 파일 이름, 거부하는 글 열 가지, 그 밖의 글자는 보지 않음.
  - `profile_name_of`: 끝맺음의 대소문자, 앞이 빈 이름, 파일 이름 없음, 유니코드가 아닌 파일 이름은 U+FFFD로 보임, 유니코드가 아닌 폴더는 상관없음.
- **다이제스트 파일**
  - `fixture_files`가 `tests.txt`, `types.txt`, `duts.txt`의 모든 줄을 `digest(파일 글)`과 주인의 Rust 다이제스트 fixture로 견준다.
  - `input_files::the_files_listed_in_the_digest_files_read_with_their_listed_digests`는 세 파일에 적힌 경로 13개를 디스크에서 `read_input(경로, Some(적힌 값))`으로 읽는다.
  - `runs.txt`는 "계약과 다른 점, 남은 것" 1에 적었다.
- **골격 시험**: `tests/skeleton/`을 위의 동작 시험으로 바꿨다.
- **속성 시험**: `proptest`가 이 크레이트의 dev 의존에 없고 매니페스트는 범위 밖이다. 그래서 보장 7.1~7.3은 `robustness`의 열거 시험으로 확인한다.
  - 입력: 파일 다섯과 예 아홉의 모든 잘라낸 앞부분, 모든 바이트 하나 지우기, 모든 자리의 바이트를 표시 바이트 열둘로 바꾸기. 약 3만 3천 입력이다.
  - 모든 입력에서 확인하는 것: panic하지 않는다. 두 번 읽으면 같은 답이다.
  - 트리가 나오면: 뿌리 `0..len`, 한 표에 같은 키 없음, 키가 쓰인 순서, 맨 키의 글이 키와 같음, 표 값과 표의 범위가 같음, 스칼라·배열·인라인 표·머리 표·부모 표의 범위 꼴, `Other`의 `raw`가 원문과 같음.
  - `InvalidUtf8`이면 값이 `std`의 값과 같다. `Syntax`이면 범위가 문서 안에 있다.
  - 뽑지 않고 열거하므로 실패 기록 파일이 생기지 않는다. 기준 1의 `failure_persistence: None`과 목적이 같다.

### 2. `NotInThisStage`

`hbs_files`에 0건이다. gate의 scans 줄이 세는 33건은 다른 크레이트의 것이다. 이것을 확인하던 `tests/skeleton/`은 지웠고, 위의 동작 시험이 그 자리를 맡는다.

### 3. 핵심 gate

PASS다. 선택은 `hbs_files`와 범위 파일의 `crate hbs_run_store`다.

### 4. `toml_edit`

매니페스트 그대로 `default-features = false, features = ["parse"]`다. 해석기의 `span()`이 규칙 4~7과 다른 곳과 3.3절 5번은 원문에서 맞춰 구한다(설계 결정 2, 3). 기능을 넓힐 필요는 없었다.

### 5. 다섯 파일과 다이제스트 파일

다섯 TOML 파일의 트리가 fixture와 같고 겹친 키는 거부된다. 있는 다이제스트 파일 셋의 값이 모두 맞는다.

### 시험이 잡는 변이 (대표)

- 항목 정렬을 빼면 `rules::example_rule_8_parent_with_a_later_header`가 실패한다. 이 변이는 실제로 적용해 실패를 확인했다. `robustness`도 키 순서를 불변식으로 보지만, 이 변이에서 돌려 보지는 않았다.
- 아래는 코드를 읽고 실패를 예상한 것이고 돌려 보지는 않았다.
  - 머리 표의 범위를 해석기의 `span()`으로 두면 `rules::example_rules_4_5`와 `trees::*`가 실패한다.
  - 3.3절 5번의 키를 해석기의 키로 두면 `example_rule_8_*`가 실패한다.
  - 같은 경로 글을 하나의 키 범위로 묶으면 `rules::a_parent_in_each_element_keeps_the_key_written_in_that_element`가 실패한다.
  - 따옴표 키 안의 `]`를 닫는 괄호로 읽으면 `rules::a_bracket_inside_a_quoted_key_or_a_comment_does_not_end_the_header`가 실패한다.
  - 뿌리 범위에서 BOM을 빼면 BOM 시험들이 실패한다.
  - `expected`를 대조하지 않으면 `input_files::another_expected_digest_is_a_mismatch`가 실패한다.
  - `.`을 풀면 `path_rules::segments_are_appended_as_written`가 실패한다.

## 설계 결정과 이유

1. **구조는 해석기에서, 범위는 규칙에서.**
   - 무엇이 TOML이고 값이 무엇인지는 `toml_edit`이 정한다. 거부도 해석기의 것이다.
   - 표, 배열, 값, 키는 `ImDocument`의 나무를 그대로 따라 옮기므로 해석기와 구조가 어긋날 수 없다.
   - 범위만 규칙에 맞춘다: 값과 키/값 줄의 키는 해석기의 `span()`, 점 키의 부모는 그 키의 범위(규칙 5), 머리 표와 표 배열 원소는 자기 머리(규칙 4, 6), 뿌리는 `0..len`(규칙 7).
   - 항목은 마지막에 키 범위의 시작으로 정렬한다. 키 범위가 "처음 쓰인 곳"이므로 이 정렬이 곧 규칙 8이다.
2. **머리가 이름 짓는 표의 키는, 그 표 아래 머리 가운데 가장 먼저 쓰인 머리의 그 깊이 조각이다.**
   - 이런 표(머리 표, 머리의 부모로만 있는 표, 표 배열)는 처음에 머리에서 이름이 불린다. 그 이름을 부르는 머리는 모두 그 표의 아래에 있다.
   - 그래서 재귀가 아래에서 가장 이른 머리를 올려 보내고, 위에서 그 머리의 조각을 키 범위로 쓴다.
   - 3.3절 5번(해석기가 키를 `[a]`의 것으로 바꾼 경우)과, 표 배열의 원소마다 같은 경로 글이 다른 표를 가리키는 경우(`[[r]]␊[r.s.t]␊[[r]]␊[r.s.t]␊[r.s]␊`)가 같은 규칙으로 맞는다.
   - 경로 글을 열쇠로 쓰는 방식은 뒤의 경우에서 틀린다.
3. **머리는 원문에서 다시 읽는다.**
   - 해석기는 머리 표의 시작(`[`나 `[[`)을 표의 `span().start`로 준다. 닫는 괄호의 자리와, 5번에서 앞 머리의 조각 범위는 주지 않는다.
   - 작은 읽개 `read_header`가 그 시작부터 `[`, 공백과 탭, 키 조각(맨 키, 기본 글, 리터럴 글), `.`, `]`를 TOML 1.0 문법대로 지나간다.
   - 키의 글(탈출을 푼 것)은 해석기의 것을 쓰고, 읽개는 범위만 낸다. 기본 글의 탈출은 백슬래시와 ASCII 한 글자라서 탈출을 풀지 않고도 넘을 수 있다.
4. **깨진 내부 불변식은 `unreachable!` 한 곳.**
   - 해석기가 받은 문서인데 범위가 없거나, 머리가 그 자리에 없거나, 조각이 모자라면, 그것은 입력의 잘못이 아니라 해석기와 이 코드의 불일치다(ER-5).
   - 그때 오류 갈래를 지어내지 않고 `broken()` 한 곳에서 멈춘다.
   - `robustness`가 약 3만 3천 입력에서 이 길에 닿지 않음을 확인한다.
5. **`detail`은 `TomlError::message()`다.**
   - `Display`는 줄, 칸, 발췌를 덧붙인 글이다. 계약이 관찰한 글(``duplicate key `a` in document root``)은 `message()`다.
   - 해석기의 글은 비어 있을 수 있다(예: `schema =`에서 끊긴 문서). 그래서 시험은 `detail`을 보지 않는다.
6. **`resolve_sibling`**
   - 부모 폴더(`Path::parent`, 없으면 빈 경로)에 `/`로 나눈 조각을 `PathBuf::push`로 차례로 붙인다.
   - 거부는 한 식으로 판단한다: 빈 글, `\`, `:`, 빈 조각(`/`로 시작하거나 끝남, `//`).
   - `:`, `\`, 첫 `/`를 거부하므로 `push`가 기준 폴더를 바꾸는 일(절대 경로나 드라이브 조각)이 없다.
7. **`profile_name_of`**: `file_name()` → `to_str()` → `strip_suffix(".dut.toml")` → 빈 글 거부. 어느 단계든 실패하면 `PathForm { text: path.to_string_lossy() }`다.
8. **`read_input`**: `fs::read` 한 번, 다이제스트, `expected`가 있으면 대조. 경로는 준 그대로 돌려준다. `Read::detail`은 `io::Error`의 글 그대로다.
9. **시험의 기대값**
   - 바이트 예와 추가 범위 사례는 손으로 센 구조체 리터럴이다.
   - 값 종류 사례는 `hbs_schema::fixtures::TreeBuilder`로 지었다. 이 빌더는 글을 읽지 않고, 선언한 토큰의 범위만 가져온다.
   - CRLF와 BOM 변형은 주인의 트리 fixture를 앞선 바이트 수만큼 민 것이다. 몇 자리는 손으로 다시 셌다.
   - 시험 대상 코드의 출력을 기대값으로 옮긴 곳은 없다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n4 scope=D:\hbstudio-wt\coord\packages\S1-7\scope.txt base=0cd8e3db33da9c1b7b0a66bad11c891e7e38bf33; 14 changed path(s)
[gate] policy from D:\hbstudio-wt\n4\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 14 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 102 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 396 files outside legacy/ (396 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 33 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_files]; crate entries [hbs_run_store]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 163 file(s) from 13 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
test result: ok. 65 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.38s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전, 커밋한 것과 같은 내용(색인)에서 돌았다. 커밋 뒤에 고친 것은 없고, 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

1. **`runs.txt` 항목은 닫지 못했다.**
   - 계약 문서 11절은 `runs.txt`의 레지스트리 다이제스트와 실행 입력 다이제스트가 `registry_digest`, `run_input_digest`의 결과, 그리고 `hbs_record::fixtures`의 값과 같은지 닫으라고 적었다.
   - base(`0cd8e3d`)에는 `fixtures/s1/digests/runs.txt`가 없고 `hbs_record::fixtures`는 비어 있다. 계약 19는 S1-C 2부다.
   - 세 다이제스트 함수 자체는 계약 시점에 손으로 계산한 기대값 시험(`tests/digests/`)이 그대로 확인한다.
   - 지시의 기준 5("`fixtures/s1/digests/*.txt`의 값이 모두 맞는다")는 있는 세 파일로 닫았다.
2. **속성 시험 대신 열거 시험이다.** `proptest`가 dev 의존에 없고 `Cargo.toml`은 범위 밖이다. 디버그 빌드에서 약 11초 걸린다.
3. **`Syntax::detail`은 빈 글일 수 있다.**
   - 해석기의 `message()` 그대로라서, 문서 끝에서 끊긴 경우 같은 곳에서 비어 있다. `range`는 있다.
   - 계약은 `detail`의 내용을 정하지 않으므로 계약 위반은 아니다. 다만 계약 21(`hbs_cli.md`)의 사용자 글은 `detail`에 기대면 안 된다.
4. **`hbs_files.md`의 골격 문구가 사실과 다르다.** 첫머리의 "상태: 골격", 2절 골격 표, 9절의 첫 줄이다. 범위 밖이라 고치지 않았다.

## 의존성과 lock 변경

없음. `toml_edit`(기능 `parse`)과 `sha2`는 계약의 매니페스트 그대로이고, `Cargo.toml`과 `Cargo.lock`은 바뀌지 않았다.

## 리드에게 요청

1. **`runs.txt` 항목을 닫을 꾸러미를 정해 주기를 요청한다.** 계약 19가 병합되어 `runs.txt`와 `hbs_record::fixtures`의 두 다이제스트가 생기면 `hbs_files`의 시험 하나로 닫힌다: `registry_digest(타입 목록)`이 `runs.txt`의 값, `hbs_record::fixtures`의 값과 같은지 보고, `run_input_digest`도 같은 식으로 본다.
2. **`hbs_files.md` 정리를 요청한다.** 골격 문구를 걷고, 3.4절에 "`detail`은 빌 수 있다"를 더하는 것이다.
3. **`proptest`를 쓰려면 매니페스트 변경이 필요하다.** `hbs_files`의 dev 의존에 `proptest.workspace = true`를 더하면 된다. 지금의 열거 시험으로 충분하다고 본다.

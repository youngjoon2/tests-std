# S1-4 보고
- rev: 14 | package: S1-4 | status: blocked
- branch: pkg/S1-4 | commit: 74ff984d7018e23e658ab1e08ac8744641be7ff2 | gate: FAIL

(`D:\hbstudio-wt\coord\packages\S1-4\report.md`에 쓰려 했으나 도구가 쓰기를 거부했다. brief의 "파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다"에 따라 보고서 전체를 여기 싣는다. 파일은 아직 없다.)

막힌 곳은 하나다. 수용 기준 2대로 `hbs_script`에서 `NotInThisStage` 갈래를 없애면, 범위 밖 파일 `crates/hbs_bench/tests/kind/mod.rs`의 79번 줄이 `hbs_script::ScriptKind::NotInThisStage`를 이름으로 불러 `hbs_bench`의 시험 대상이 컴파일되지 않는다. 그래서 핵심 gate가 clippy 둘째 패스에서 멈춘다(수용 기준 3). 그 밖의 일은 모두 끝냈고 근거는 아래에 있다. 결정할 것은 "리드에게 요청" 1번이다.

## 변경 요약

`crates/hbs_script/src/`
- `parse.rs`: `parse` 본문이다. 줄을 위에서 아래로 한 번 읽으며 다음을 한다.
  - 빈 줄, 주석 줄, 노드 줄을 가른다(3.1).
  - 들여쓰기 단위를 정한다(4.1).
  - 자리를 찾는다(4.2의 1~5번: 묶인 줄, 줄 머리의 탭, 배수 아님, 깊이와 부모, 꼴).
  - `indent-jump`와 `orphan-indent`(4.3), 자리가 받는 줄(4.4), 구획 순서(4.5), 제목 중복(4.6)을 본다.
  - 줄의 꼴(5.1, 5.4)을 읽고 진단(7)을 낸다.
  - 노드는 평평한 목록에 자식 색인과 함께 쌓고, 끝에서 뒤부터 나무로 모은다.
- `condition.rs`: `parse_condition` 본문과, `.hbt`의 `expect`·`always` 줄이 같이 쓰는 `read`(6절).
- `scan.rs`(새 파일): 토큰, 따옴표 구간(`\` 탈출, `''`, 닫히지 않은 구간), 토큰 머리의 `#` 주석, 코드 범위(3.2), 명령 줄의 `=` 조각(5.3), 5.2절의 글자 검사.
- `value.rs`(새 파일): 값(5.3). 수 꼴 조각, 붙인 단위와 띄운 단위, 낱말, 뒤 계약의 값 꼴, `+-`를 읽는다. 수는 `Decimal::parse`로 담는다.
- `kind.rs`: `ScriptKind::NotInThisStage`와 `stage_stub`를 없앴다. 종류마다의 층(7절 표)과 한국어 문구, `diagnostic`을 더했다.
- `lib.rs`: 모듈 둘을 더하고, 크레이트 설명의 "골격" 문장을 지금에 맞게 고쳤다.

`crates/hbs_script/tests/`
- `skeleton/`을 지우고 동작 시험을 더했다: `scripts_read/`, `reference/`, `conditions_read/`, `rules/`, `properties/`.
- `kind/`: 이름 표에서 `NotInThisStage`를 빼 16개가 됐다.
- `diag/`: 그 갈래를 쓰던 시험과 머리 주석을 고쳤다.
- `lossless/`: 머리 주석을 고치고, 두 바이트 사례를 실제 바이트의 `TextDocument::parse`로 읽게 바꿨다.
- `support/`: `line_of`, `moved`, `moved_condition`을 더했다.
- `hbs_script.rs`: 모듈 목록과 머리 주석을 고쳤다.

## 수용 기준별 근거

### 1. 13절의 항목이 모두 시험으로 닫혀 있다

- **같음 시험(열두 fixture).** `scripts_read::every_scenario_test_file_reads_as_its_script`가 시나리오 여덟을, `scripts_read::the_lf_byte_cases_and_primary_value_read_as_their_scripts`가 넷을 맡는다. 진단 없음과 `indent_unit`까지 견준다.
- **CRLF·BOM 두 파일.** `lossless::bom_crlf_reads_from_its_real_bytes_as_its_script`와 `lossless::mixed_endings_reads_from_its_real_bytes_as_its_script`. 문서는 `TextDocument::parse(TEXT_….as_bytes())`다.
- **기준 진단.** `reference::every_case_of_the_corpus_gives_its_reference_diagnostics`. 22개 사례마다 12.1절 형식으로 쓴 진단이 `.diag`와 바이트로 같다. 문서는 `document_lf(case.text)`다. 첫 실행부터 22개 모두 같았다.
- **속성 시험.** 모두 `properties/`에 있고, `failure_persistence: None`으로 각 512회 돈다.
  - `a_document_of_hbt_words_reads_with_every_line_once_and_exact_ranges`와 `any_text_reads_with_every_line_once_and_exact_ranges`. 생성기는 HBT 낱말로 된 줄(BOM, LF/CRLF, 끝 줄바꿈 유무, 탭과 공백 들여쓰기, 따옴표, 주석)과 임의 문자다. 확인하는 것:
    - 8.1: panic 없음.
    - 9절 덮음: 줄 번호를 시험이 손으로 다시 센다.
    - 3.3절 노드 범위.
    - 토큰 범위: 줄 순서, 겹침 없음, 노드 안, 쓴 글 그대로.
    - 8.8: 두 번 읽으면 같다.
    - `Uninterpreted`의 부모와 자식.
    - 7절의 줄마다 진단 수.
  - `any_condition_text_reads_or_is_refused_with_one_finding`과 `any_text_as_a_condition_reads_or_is_refused_with_one_finding`: 8.9.
  - `a_condition_reads_the_same_alone_and_on_a_line`: 8.10.
- **깨진 줄 하나에 진단 하나, 줄 머리의 탭은 파일당 하나.** 속성 시험의 `check_findings`, `rules::a_line_broken_in_several_ways_has_the_finding_of_the_first`, `rules::a_tab_at_the_head_of_lines_is_one_finding_per_file`, `rules::the_lines_under_a_broken_head_are_uninterpreted_side_by_side`, 기준 진단의 `tab_in_indent`와 `broken_head`.
- **`parse_condition`.**
  - 계획 1.2절의 조건 넷과 fixture의 같음: `conditions_read::the_four_conditions_of_the_plan_read_as_their_fixtures`.
  - 6절 표의 갈래마다 시험이 있다.

    | 갈래 | 시험 |
    |---|---|
    | `Ok` | `every_operator_reads_as_its_comparison` 외 |
    | `not-supported-yet` | `every_form_of_a_later_contract_is_not_supported_yet_over_all_tokens`(꼴 여섯 가지 모두) |
    | `number-invalid` | `a_refused_number_is_number_invalid_on_its_piece` |
    | `line-invalid` | `anything_else_is_line_invalid_over_all_tokens`, `a_text_without_a_token_is_line_invalid_at_zero` |
    | 5.2절 글자 | `a_letter_a_line_may_not_hold_is_refused_at_that_letter` |

  - `.hbt` 줄과 같은 결과: `a_condition_reads_the_same_alone_and_on_a_line`(`expect`·`always`), `a_comment_after_a_condition_on_a_line_is_not_part_of_it`, 그리고 위의 속성 시험.
- **바이트 사례의 줄바꿈과 BOM이 범위 밖이다.**
  - `lossless::the_ranges_of_bom_crlf_are_those_of_the_real_bytes`: `hbt` `3..6`, 노드 `3..8`, 수 `7..8`.
  - `the_ranges_of_mixed_endings_are_those_of_the_real_bytes`: 7번 줄 108, 8번 줄 138, CR은 173.
  - `check_no_range_holds_a_mark_or_an_ending`: 두 파일의 모든 노드와 토큰.
- **골격 시험.** `tests/skeleton/`은 위의 동작 시험으로 바뀌었다. `tests/kind/`의 이름 표와 `tests/diag/`의 `every_kind_has_the_case_named_after_it`도 함께 고쳤다.

### 2. `hbs_script`에 `NotInThisStage`가 없다

`grep -rn "NotInThisStage\|not-in-this-stage\|stage_stub" crates/hbs_script/`의 결과가 없다.

### 3. 핵심 gate: FAIL

- clippy 둘째 패스가 `hbs_bench`의 시험 대상을 컴파일하지 못했다.
- 그 앞의 단계는 모두 통과했다: inputs, toolchain, paths(17개 모두 범위 안), format, layers, scans, dependencies, clippy 첫째 패스.
- 같은 커밋에서 따로 돌린 결과:
  - `clippy -p hbs_script --all-features --all-targets -D warnings`: 경고 없음.
  - `test -p hbs_script -p hbs_catalog -p hbs_plan --all-features --locked`: hbs_script 162개 통과, hbs_catalog 36개 통과. hbs_plan은 이 base에 시험이 없다.
- 확인용 실험(커밋하지 않고 되돌림): 갈래를 잠시 되살리면 `test -p hbs_bench --all-features --locked`가 42개 모두 통과한다. 되돌린 뒤 작업 트리는 깨끗하다.

### 4. 결정 7절의 27

`.diag` 22개가 15절의 21가지 읽기를 담고 있고, 모두 바이트로 같다. 두 바이트 사례는 1번대로 실제 바이트로 읽는다. `tests/lossless/mod.rs`의 머리 주석도 고쳤다.

### 5. `expect` 표시와 문구

`parse_condition`의 `#[expect(clippy::result_large_err, …)]`는 그대로다. `message`는 종류마다 고정된 한국어 문장이다(`kind.rs`).

## 설계 결정과 이유

- **스캐너와 해석기는 하나씩이다.** `.hbt`와 `parse_condition`이 같은 `Scan::read`(주석만 켜고 끔), `condition::read`, `value::read`를 쓴다. 그래서 8.10이 구조로 성립한다.
- **나무를 재귀 없이 모은다.** 평평한 목록의 뒤부터 모으면 자식이 늘 부모보다 먼저 만들어진다. 깊이에 비례하는 재귀가 없다.
- **들여쓰기 단위는 같은 한 번의 읽기에서 정한다.** 빈 줄이 아니고 공백만으로 들여쓴 첫 줄이 정한다(주석 줄, 묶인 줄 포함). 결과는 미리 훑는 것과 같다.
- **4.3의 주석 찾기.** 공백만으로 들여쓴 주석 줄을 들여쓰기 폭별로 모으고 이분 탐색한다.
- **수의 용량.** 형식 검사 뒤 `Decimal::parse`에 맡긴다. `TooPrecise`와 `Overflow`는 `number-invalid`가 된다.
- **줄의 꼴은 `Result<Typed, Untyped>`다.** 열거 하나로 두면 clippy `large_enum_variant`에 걸린다. 상자에 담지 않으려고 이렇게 했다.
- **컬렉션은 `BTreeMap`과 `BTreeSet`만 쓴다.** 새 의존성은 없다.
- **진단 정렬.** 끝에 (시작, 끝)으로 한 번 정렬한다. 같은 바이트에서 시작하는 진단 두 개가 없다는 것은 속성 시험이 확인한다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_script]; crate entries [hbs_catalog, hbs_bench, hbs_plan]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[tokens] slot-1 of 2 taken; free space 619.7 GB
> cargo clippy -j 2 -p hbs_script -p hbs_catalog -p hbs_bench -p hbs_plan --lib --bins --examples --all-features --locked --message-format=json -- -D warnings -F clippy::disallowed_methods -F clippy::disallowed_types -F clippy::disallowed_macros -F clippy::unwrap_used -F clippy::expect_used -F clippy::dbg_macro -F clippy::todo
    Checking hbs_text v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_text)
    Checking hbs_schema v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_schema)
    Checking hbs_script v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_script)
    Checking hbs_bench v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_bench)
    Checking hbs_catalog v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_catalog)
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_plan)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.40s
[gate] Clippy pass: all targets
[tokens] slot-1 of 2 taken; free space 619.7 GB
> cargo clippy -j 2 -p hbs_script -p hbs_catalog -p hbs_bench -p hbs_plan --all-targets --all-features --locked --message-format=json -- -D warnings -F clippy::disallowed_methods -F clippy::disallowed_types -F clippy::disallowed_macros -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbs_text v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_text)
    Checking hbs_schema v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_schema)
    Checking hbs_script v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_script)
    Checking hbs_catalog v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_catalog)
    Checking hbs_bench v0.1.0 (D:\hbstudio-wt\n3\crates\hbs_bench)
error: could not compile `hbs_bench` (test "hbs_bench") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error[E0599]: no variant, associated function, or constant named `NotInThisStage` found for enum `hbs_script::ScriptKind` in the current scope
  --> crates\hbs_bench\tests\kind\mod.rs:79:33
   |
79 |         hbs_script::ScriptKind::NotInThisStage.as_str()
   |                                 ^^^^^^^^^^^^^^ variant, associated function, or constant not found in `hbs_script::ScriptKind`
For more information about this error, try `rustc --explain E0599`.
[gate] FAIL [clippy]: cargo clippy (all targets) failed (exit 101)
```

같은 실행의 앞 단계 요약:
- `[gate] Paths: 17 changed path(s) authorized (committed since base, index, working tree, untracked)`
- `[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 104 file(s) outside tests/ and src/fixtures/`
- `[gate] Scans: 395 files outside legacy/ (395 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 40 time(s)`
- `licenses ok, sources ok`

전체 출력은 `D:\hbstudio-wt\n3\target\gate-s1-4.txt`에 있다.

## 계약과 다른 점, 남은 것

공개 표면은 계약 그대로다(갈래 하나만 없앴다). fixture, 말뭉치, 계약 문서는 고치지 않았다. 아래 R1~R4는 계약 문서에서 규칙과 "결과" 문장이 서로 갈리거나, 문서가 정하지 않은 곳이다. 모두 규칙의 글자를 따랐고 시험으로 고정했다. 확인이 필요하다.

- **R1. 깊이를 모르는 줄의 자리.**
  - 규칙(4.2): 이런 줄은 가장 깊은 열린 줄의 자식이 된다. 그 줄은 `Unsupported`일 수 있다.
  - 갈리는 문장: "`Unsupported`·`Broken`의 자식은 `Uninterpreted`뿐이다."
  - 예: `test t\n  repeat 3\n main.on\n`에서 3번 줄은 `repeat 3`의 자식이 되고 `indent-not-multiple`을 받는다. 15절 9번의 뜻으로 "아래"는 아니므로 8.5는 어기지 않는다.
  - 시험: `rules::a_line_without_a_depth_stands_under_the_deepest_open_line_even_an_unsupported_one`.
- **R2. 깊이를 아는 줄의 부모가 `Unsupported`일 때.**
  - 깊이를 모르는 줄이 묶는 머리를 가져간 뒤에만 생긴다. 4.4 표에는 이런 부모의 행이 없다.
  - "아무 줄도 받지 않는다"로 읽어 `child-not-allowed`를 냈다.
  - 예: `test t\n  repeat 3\n\tmain.on\n    main.off\n`에서 4번 줄이 `child-not-allowed`다.
  - 다른 읽기는 `Uninterpreted`로 두는 것이다. 그러면 2절과 10절에는 맞지만 4.2의 5번("꼴을 읽는다")과 어긋난다.
  - 시험: `rules::a_line_under_an_unsupported_open_line_is_not_taken`.
- **R3. 닫히지 않은 따옴표와 줄 끝 공백.**
  - 3.2의 규칙대로면 코드가 줄 끝의 공백까지 간다. 3.3의 "그래서 … 줄 끝의 공백이 들지 않는다"와 이 경우만 갈린다.
  - 3.2를 따랐다. 속성 시험은 "노드가 공백으로 끝나면 닫히지 않은 따옴표가 내용 끝까지 간 경우뿐"인지 확인한다.
- **R4. `hbt`의 "첫 노드 줄".**
  - 3.1의 정의대로 `Broken`·`Unsupported` 줄도 노드 줄로 셌다. 그래서 `tset x\nhbt 1\n`의 `hbt`는 `section-order`를 받는다.
  - 4.5의 "순서에 끼지 않는다"는 다르게 읽을 수도 있다.
  - 시험: `rules::the_version_line_stands_first`.
- **글자대로 읽어서 생기는 작은 결과.**
  - 띄운 단위의 조건은 `<=` 같은 조각도 단위로 받는다. `a < 5 <=`는 양이다.
  - `1..2`는 `number-invalid`다(시험 있음).
  - `0x` 뒤에 16진 숫자가 없으면 수 0과 단위 `x…`다.
  - `+-`는 값을 끝까지 읽은 뒤 판정한다. 그래서 `a == "x" +-`는 `line-invalid`이고, `a == 1 +- 012`는 `number-invalid`다.
- **사고 보고(쓰기 범위).**
  - PowerShell에서 .NET `File::ReadAllText`/`WriteAllText`에 상대 경로를 한 번 넘겼다. 경로가 프로세스의 현재 디렉터리인 주 체크아웃으로 풀렸다.
  - 그래서 `D:\hbstudio\crates\hbs_script\src\parse.rs`를 읽고 같은 바이트로 다시 썼다. 바꿀 글이 그 파일에 없어 내용은 그대로였고, `git -C D:\hbstudio status --short`는 깨끗하다.
  - 곧바로 절대 경로로 다시 했고, 그 뒤로는 내 worktree 밖에 쓰지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **(막힘)** `crates/hbs_bench/tests/kind/mod.rs`의 `the_subset_boundary_is_spelled_as_in_the_script_crate`(76~79번 줄)가 `BenchKind::NotInThisStage.as_str() == hbs_script::ScriptKind::NotInThisStage.as_str()`를 단언한다. 이 파일을 고치지 않으면 수용 기준 2와 3을 함께 지킬 수 없다. 고를 길은 셋이다.
   - (a) `scope.txt`에 `path crates/hbs_bench/tests/kind/mod.rs`를 더한다. 그러면 S1-4가 둘째 `assert_eq!` 넉 줄만 지운다. `NotSupportedYet` 철자를 견주는 첫 단언은 남는다.
   - (b) 주도 세션이 그 넉 줄을 직접 지운다.
   - (c) `hbs_bench` 구현 꾸러미가 자기 갈래를 없앨 때까지 `ScriptKind::NotInThisStage`를 둔다. 이 길은 수용 기준 2와 어긋난다.

   근거: 갈래를 잠시 되살리면 hbs_bench 시험 42개가 모두 통과한다. (a)나 (b) 뒤에는 핵심 gate를 다시 돌리면 된다.
2. **R1~R4의 읽기를 확인해 달라.** 특히 R2는 계약 문서의 두 문장 가운데 하나를 고르는 일이다. 바뀌면 고칠 곳은 `parse.rs`의 `accepts`(R2), `place_without_depth`(R1), `in_section_order`(R4)와 `rules/`의 해당 시험이다. 기준 `.diag` 22개는 이 경우들을 담고 있지 않아 영향이 없다.

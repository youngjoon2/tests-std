# S1-4 보고
- rev: 14 | package: S1-4 | status: done
- branch: pkg/S1-4 | commit: 99f89c88c836f9d148c73aae4649b4b7d9708c53 | gate: PASS

(`D:\hbstudio-wt\coord\packages\S1-4\report.md`에 쓰려 했지만 이번에도 도구가 쓰기를 거부했다. brief의 "파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다"에 따라 보고서 전체를 여기에 싣는다. 지금 그 파일에 있는 것은 첫 회차 보고다.)

이 보고는 수정 회차 1(`fix.md`)의 보고다. 첫 회차 커밋은 `74ff984d7018e23e658ab1e08ac8744641be7ff2`다. 이번 회차에 커밋 `99f89c88c836f9d148c73aae4649b4b7d9708c53` 하나를 더했다. 첫 회차의 본문, 근거, 결정, R1~R4는 그대로 두고 바뀐 곳만 고쳤다.

## 이번 회차에 고친 것 (fix.md 1)

- `crates/hbs_bench/tests/kind/mod.rs`의 `the_subset_boundary_is_spelled_as_in_the_script_crate`에서 둘째 `assert_eq!` 넉 줄을 지웠다. 커밋 전 77~80번 줄이고, `BenchKind::NotInThisStage.as_str()`를 `hbs_script::ScriptKind::NotInThisStage.as_str()`와 견주던 단언이다.
- `NotSupportedYet` 철자를 견주는 첫 단언은 남겼다. 그 파일의 다른 곳은 고치지 않았다. diff는 4줄 삭제뿐이다.
- 이제 `crates/` 어디에도 `ScriptKind::NotInThisStage`를 부르는 곳이 없다.
- 핵심 gate가 통과한다.

## 변경 요약

`crates/hbs_script/src/`
- `parse.rs`: `parse` 본문이다. 줄을 위에서 아래로 한 번 읽으며 다음을 한다.
  - 빈 줄, 주석 줄, 노드 줄을 가른다(3.1).
  - 들여쓰기 단위를 정한다(4.1).
  - 자리를 찾는다. 4.2의 1~5번(묶인 줄, 줄 머리의 탭, 배수 아님, 깊이와 부모, 꼴)이다.
  - `indent-jump`와 `orphan-indent`(4.3), 자리가 받는 줄(4.4), 구획 순서(4.5), 제목 중복(4.6)을 본다.
  - 줄의 꼴(5.1, 5.4)을 읽고 진단(7)을 낸다.
  - 노드는 평평한 목록에 자식 색인과 함께 쌓고, 끝에서 뒤부터 나무로 모은다.
- `condition.rs`: `parse_condition` 본문이다. `.hbt`의 `expect`·`always` 줄이 같이 쓰는 `read`(6절)도 여기 있다.
- `scan.rs`(새 파일): 토큰, 따옴표 구간(`\` 탈출, `''`, 닫히지 않은 구간), 토큰 머리의 `#` 주석, 코드 범위(3.2), 명령 줄의 `=` 조각(5.3), 5.2절의 글자 검사.
- `value.rs`(새 파일): 값(5.3)을 읽는다. 수 꼴 조각, 붙인 단위와 띄운 단위, 낱말, 뒤 계약의 값 꼴, `+-`다. 수는 `Decimal::parse`로 담는다.
- `kind.rs`: `ScriptKind::NotInThisStage`와 `stage_stub`를 없앴다. 종류마다의 층(7절 표), 한국어 문구, `diagnostic`을 더했다.
- `lib.rs`: 모듈 둘을 더했다. 크레이트 설명의 "골격" 문장을 지금에 맞게 고쳤다.

`crates/hbs_script/tests/`
- `skeleton/`을 지우고 동작 시험을 더했다: `scripts_read/`, `reference/`, `conditions_read/`, `rules/`, `properties/`.
- `kind/`: 이름 표에서 `NotInThisStage`를 빼서 16개가 됐다.
- `diag/`: 그 갈래를 쓰던 시험과 머리 주석을 고쳤다.
- `lossless/`: 머리 주석을 고쳤다. 두 바이트 사례를 실제 바이트의 `TextDocument::parse`로 읽게 바꿨다.
- `support/`: `line_of`, `moved`, `moved_condition`을 더했다.
- `hbs_script.rs`: 모듈 목록과 머리 주석을 고쳤다.

`crates/hbs_bench/tests/kind/mod.rs`(수정 회차 1에 `scope.txt`에 더해진 파일)
- 위의 넉 줄 삭제뿐이다.

## 수용 기준별 근거

### 1. 13절의 항목이 모두 시험으로 닫혀 있다

- **같음 시험(열두 fixture).**
  - `scripts_read::every_scenario_test_file_reads_as_its_script`가 시나리오 여덟을 맡는다.
  - `scripts_read::the_lf_byte_cases_and_primary_value_read_as_their_scripts`가 넷을 맡는다.
  - 진단이 없음과 `indent_unit`까지 견준다.
- **CRLF·BOM 두 파일.** `lossless::bom_crlf_reads_from_its_real_bytes_as_its_script`와 `lossless::mixed_endings_reads_from_its_real_bytes_as_its_script`다. 문서는 `TextDocument::parse(TEXT_….as_bytes())`다.
- **기준 진단.** `reference::every_case_of_the_corpus_gives_its_reference_diagnostics`다.
  - 22개 사례마다 12.1절 형식으로 쓴 진단이 `.diag`와 바이트로 같다. 문서는 `document_lf(case.text)`다.
  - 첫 실행부터 22개가 모두 같았다.
- **속성 시험.** 모두 `properties/`에 있다. `failure_persistence: None`으로 각 512회 돈다.
  - `a_document_of_hbt_words_reads_with_every_line_once_and_exact_ranges`와 `any_text_reads_with_every_line_once_and_exact_ranges`
    - 생성기는 두 가지다. HBT 낱말로 된 줄(BOM, LF/CRLF, 끝 줄바꿈 유무, 탭과 공백 들여쓰기, 따옴표, 주석)과 임의 문자다.
    - 8.1: panic이 없다.
    - 9절 덮음: 줄 번호를 시험이 손으로 다시 센다.
    - 3.3절 노드 범위.
    - 토큰 범위: 줄 순서, 겹침 없음, 노드 안, 쓴 글 그대로.
    - 8.8: 두 번 읽으면 같다.
    - `Uninterpreted`의 부모와 자식.
    - 7절의 줄마다 진단 수.
  - `any_condition_text_reads_or_is_refused_with_one_finding`과 `any_text_as_a_condition_reads_or_is_refused_with_one_finding`: 8.9.
  - `a_condition_reads_the_same_alone_and_on_a_line`: 8.10.
- **깨진 줄 하나에 진단 하나, 줄 머리의 탭은 파일당 하나.**
  - 속성 시험의 `check_findings`
  - `rules::a_line_broken_in_several_ways_has_the_finding_of_the_first`
  - `rules::a_tab_at_the_head_of_lines_is_one_finding_per_file`
  - `rules::the_lines_under_a_broken_head_are_uninterpreted_side_by_side`
  - 기준 진단의 `tab_in_indent`와 `broken_head`
- **`parse_condition`.**
  - 계획 1.2절의 조건 넷이 fixture와 같다: `conditions_read::the_four_conditions_of_the_plan_read_as_their_fixtures`.
  - 6절 표의 갈래마다 시험이 있다.

    | 갈래 | 시험 |
    |---|---|
    | `Ok` | `every_operator_reads_as_its_comparison` 외 |
    | `not-supported-yet` | `every_form_of_a_later_contract_is_not_supported_yet_over_all_tokens`(꼴 여섯 가지 모두) |
    | `number-invalid` | `a_refused_number_is_number_invalid_on_its_piece` |
    | `line-invalid` | `anything_else_is_line_invalid_over_all_tokens`, `a_text_without_a_token_is_line_invalid_at_zero` |
    | 5.2절 글자 | `a_letter_a_line_may_not_hold_is_refused_at_that_letter` |

  - `.hbt` 줄과 결과가 같다: `a_condition_reads_the_same_alone_and_on_a_line`(`expect`·`always`), `a_comment_after_a_condition_on_a_line_is_not_part_of_it`, 위의 속성 시험.
- **바이트 사례의 줄바꿈과 BOM은 범위 밖이다.**
  - `lossless::the_ranges_of_bom_crlf_are_those_of_the_real_bytes`: `hbt` `3..6`, 노드 `3..8`, 수 `7..8`.
  - `the_ranges_of_mixed_endings_are_those_of_the_real_bytes`: 7번 줄 108, 8번 줄 138, CR 173.
  - `check_no_range_holds_a_mark_or_an_ending`: 두 파일의 모든 노드와 토큰.
- **골격 시험.** `tests/skeleton/`은 위의 동작 시험으로 바뀌었다. `tests/kind/`의 이름 표와 `tests/diag/`의 `every_kind_has_the_case_named_after_it`도 함께 고쳤다.

### 2. `hbs_script`에 `NotInThisStage`가 없다

- `grep -rn "NotInThisStage\|not-in-this-stage\|stage_stub" crates/hbs_script/`는 결과가 없다.
- 이번 회차부터는 다른 크레이트에도 `ScriptKind::NotInThisStage`를 부르는 곳이 없다. 확인: `grep -rn "ScriptKind::NotInThisStage" crates/`는 결과가 없다.
- gate의 stage-stub 표지 수는 40에서 38로 줄었다. 남은 것은 다른 크레이트의 골격이다.

### 3. 핵심 gate: PASS

- 이번 회차의 변경이 든 작업 트리에서 돌렸고, 통과한 그대로 `99f89c88c836f9d148c73aae4649b4b7d9708c53`으로 커밋했다.
- 선택: `owners of changed files [hbs_bench, hbs_script]; crate entries [hbs_catalog, hbs_bench, hbs_plan]`.
- 시험 결과:
  - `hbs_bench` 42개 통과
  - `hbs_catalog` 36개 통과
  - `hbs_script` 162개 통과
  - `hbs_plan`은 이 base에 시험이 없다(0개).
- 전체 출력: `D:\hbstudio-wt\n3\target\gate-s1-4-fix1.txt`

### 4. 결정 7절의 27

- `.diag` 22개가 15절의 21가지 읽기를 담고 있고, 모두 바이트로 같다.
- 두 바이트 사례는 기준 1에 적은 대로 실제 바이트로 읽는다.
- `tests/lossless/mod.rs`의 머리 주석도 고쳤다.

### 5. `expect` 표시와 문구

- `parse_condition`의 `#[expect(clippy::result_large_err, …)]`는 그대로다.
- `message`는 종류마다 고정된 한국어 문장이다(`kind.rs`).

## 설계 결정과 이유

- **스캐너와 해석기는 하나씩이다.** `.hbt`와 `parse_condition`이 같은 `Scan::read`(주석만 켜고 끔), `condition::read`, `value::read`를 쓴다. 그래서 8.10이 구조로 성립한다.
- **나무를 재귀 없이 모은다.** 평평한 목록의 뒤부터 모으면 자식이 늘 부모보다 먼저 만들어진다. 깊이에 비례하는 재귀가 없다.
- **들여쓰기 단위는 같은 한 번의 읽기에서 정한다.** 빈 줄이 아니고 공백만으로 들여쓴 첫 줄이 정한다. 주석 줄과 묶인 줄도 포함한다. 결과는 미리 훑는 것과 같다.
- **4.3의 주석 찾기.** 공백만으로 들여쓴 주석 줄을 들여쓰기 폭별로 모으고 이분 탐색한다.
- **수의 용량.** 형식 검사 뒤 `Decimal::parse`에 맡긴다. `TooPrecise`와 `Overflow`는 `number-invalid`가 된다.
- **줄의 꼴은 `Result<Typed, Untyped>`다.** 열거 하나로 두면 clippy `large_enum_variant`에 걸린다. 상자에 담지 않으려고 이렇게 했다.
- **컬렉션은 `BTreeMap`과 `BTreeSet`만 쓴다.** 새 의존성은 없다.
- **진단 정렬.** 끝에서 (시작, 끝)으로 한 번 정렬한다. 같은 바이트에서 시작하는 진단이 둘 생기지 않는다는 것은 속성 시험이 확인한다.
- **수정 회차 1.** `fix.md`가 정한 대로 둘째 단언만 지웠다. 첫 단언(`NotSupportedYet` 철자)이 그 시험의 목적을 계속 확인한다. 목적은 계획 C-7, 곧 단계 1 부분집합 경계의 철자가 크레이트마다 같은 것이다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S1-4\scope.txt base=0cd8e3db33da9c1b7b0a66bad11c891e7e38bf33; 18 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 18 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 104 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 395 files outside legacy/ (395 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 38 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_script]; crate entries [hbs_catalog, hbs_bench, hbs_plan]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 262 file(s) from 13 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
     Running tests\hbs_bench.rs (target\debug\deps\hbs_bench-50b9cf53506e7573.exe)
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\hbs_catalog.rs (target\debug\deps\hbs_catalog-ca9b5d0b73975ca4.exe)
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\hbs_script.rs (target\debug\deps\hbs_script-ec59a8187cacbf67.exe)
test result: ok. 162 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

`[gate]` 줄은 원문 그대로다. 시험 실행 줄은 시험이 있는 대상 셋만 옮겼다. 시험이 0개인 unittests와 doc-tests 대상은 모두 `ok. 0 passed`다.

## 계약과 다른 점, 남은 것

공개 표면은 계약 그대로다. 갈래 하나만 없앴다. fixture, 말뭉치, 계약 문서는 고치지 않았다.

`fix.md`는 보고한 R1~R4의 읽기를 모두 받아들였다(규칙의 글자대로다). 코드와 시험이 이미 그 읽기대로 고정되어 있어서 이번 회차에 바꾼 것은 없다. 계약 문서의 어긋나는 문장은 주도 세션이 계약 22를 쓸 때 맞춘다고 했다. 기록으로 남긴다.

- **R1. 깊이를 모르는 줄의 자리.** 가장 깊은 열린 줄의 자식이 된다. 그 줄이 `Unsupported`여도 같다. 시험: `rules::a_line_without_a_depth_stands_under_the_deepest_open_line_even_an_unsupported_one`.
- **R2. 깊이를 아는 줄의 부모가 `Unsupported`일 때.** `child-not-allowed`다. 시험: `rules::a_line_under_an_unsupported_open_line_is_not_taken`.
- **R3. 닫히지 않은 따옴표와 줄 끝 공백.** 코드가 줄 끝 공백까지 간다(3.2). 속성 시험이 확인한다. 노드가 공백으로 끝나는 것은 닫히지 않은 따옴표가 내용 끝까지 간 경우뿐이다.
- **R4. `hbt`의 "첫 노드 줄".** `Broken`·`Unsupported` 줄도 노드 줄로 센다. 그래서 `tset x\nhbt 1\n`의 `hbt`는 `section-order`다. 시험: `rules::the_version_line_stands_first`.
- **글자대로 읽어서 생기는 작은 결과.** 첫 회차 보고와 같다.
  - 띄운 단위의 조건은 `<=` 같은 조각도 단위로 받는다. 그래서 `a < 5 <=`는 양이다.
  - `1..2`는 `number-invalid`다(시험 있음).
  - `0x` 뒤에 16진 숫자가 없으면 수 0과 단위 `x…`가 된다.
  - `+-`는 값을 끝까지 읽은 뒤에 판정한다. 그래서 `a == "x" +-`는 `line-invalid`이고, `a == 1 +- 012`는 `number-invalid`다.
- **첫 회차의 쓰기 범위 사고.**
  - 첫 회차 보고에 적은 대로다. 주 체크아웃의 `crates\hbs_script\src\parse.rs`를 같은 바이트로 다시 썼다.
  - `fix.md`가 main이 깨끗하다고 확인했다. 이번 회차의 `git -C D:\hbstudio status --short`도 깨끗하다.
  - 이번 회차에 쓴 것은 내 worktree의 파일 하나와 gate 출력(`target\` 아래)뿐이다. 보고서 쓰기는 도구가 거부했다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 보고서 파일 쓰기가 이번에도 막혔다. 이 메시지의 내용을 `D:\hbstudio-wt\coord\packages\S1-4\report.md`에 옮겨 달라. 지금 그 파일에 있는 것은 첫 회차(blocked) 보고다.

작업 트리는 깨끗하다(`git status --short` 결과 없음).

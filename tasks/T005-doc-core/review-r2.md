# T005 r2 리뷰
- task: T005-doc-core | round: 2 | reviewed_commit: c6ddb5989e0dee030878380ab3c5479f1f33724a
- main_at_review: 77ecbcac72d0b715c82483aa9f8b8305d02a16e0 | merge_tree: f15574d3bbe47483e2e72ecc0ada3f83f1444026
- gate_on_merge: PASS | verdict: PASS

## 수행한 검증

### 0~4단계: 시험 병합

- review worktree `git status --porcelain` 출력 없음.
- main = 77ecbca(메시지와 같다). r1 리뷰 뒤로 main에 들어온 것은 문서·ops 커밋 셋(b1390ac 가정 목록, f62b9e7 역할 문서, 77ecbca 개발자 넷)이다.
- 커밋 c6ddb59의 부모는 r1 커밋 4e0f999다(다시 쓰지 않음). `task/T005-doc-core` = c6ddb59.
- `git switch --detach 77ecbca` 뒤 `git merge --no-ff --no-edit c6ddb59`: 충돌 없음. 병합 커밋 6af3154(버리는 커밋), `HEAD^{tree}` = f15574d3bbe47483e2e72ecc0ada3f83f1444026.
- 바뀐 경로:
  - r1→r2 변경은 7개 파일이다: `crates/hbs_doc/src/{csv,lib,model,params}.rs`, `tests/{properties,read_contract}.rs`, `docs/interfaces/hbs_doc.md`.
  - 매니페스트, lock, fixture는 바뀌지 않았다.
  - main...c6ddb59 전체는 22개 파일이고 모두 지시서의 수정 가능 경로 안이다.

### 5단계: gate (main의 사본)

```
Set-Location D:\hbstudio-wt\review; D:\hbstudio\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio\tools\gate.ps1 -Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T005-doc-core\brief.md -ChangeBase 77ecbcac72d0b715c82483aa9f8b8305d02a16e0
```

종료 코드 0. 테스트는 속성 5, 계약 32, doctest 2(그 가운데 하나는 compile-fail)다. 외부 패키지 16개가 `licenses ok, sources ok`였다. 임시 metadata 파일은 남지 않았다. 출력은 맨 아래에 있다.

### 바뀐 부분 읽기

- F1:
  - `params.rs`의 `lookup`이 질의 키와 저장 키를 대소문자 후보 형태로 비교한다(`case_candidate_key`, 대문자→소문자). 철자가 다른 일치가 하나라도 있으면 `Unresolved { reason: ParamKeyCase, candidates, diagnostics }`를 준다. Unique나 Missing은 주지 않는다.
  - 해석 쪽은 대소문자 후보가 같은 키를 묶는다. 철자가 모두 같으면 `DuplicateParamKey`, 아니면 `ParamKeyCase`로 해당 쌍과 Params 입력을 미확정으로 두고 쌍마다 진단을 낸다.
  - 키 원문은 바꾸지 않는다.
- F2:
  - 열린 인용이 감지되면 그 행부터 파일 끝까지 `LineKind::Unresolved { reason: QuotedLineBreak, row }`이고 줄마다 미확정 진단이 붙는다. 이 판정은 주석·빈 행 판별보다 먼저 적용된다. 뒤쪽 줄은 셀로 나누지 않는다.
  - `read_row`의 열 수 진단은 모호성 문맥이 없을 때만 낸다(`lib.rs` `context.is_none()`).
- F3: TC#·Sequence 둘레 공백은 `SurroundingWhitespace`(미확정)다. 공백만 있는 행은 `LineKind::Unresolved { reason: WhitespaceOnlyLine }`다.
- F4: `RowId`에서 `PartialOrd, Ord`를 뺐다. `a < b`가 컴파일되면 실패하는 compile-fail doctest가 있다. 설명 문서 2절에 "ID에는 파일 순서·실행 순서의 의미가 없다"가 들어갔다.
- 매니저 결정 1: `Assumption::Hc186Utf8Only`, `Hc187WindowTimeDigits`가 생겼고, `contract_id()`가 모든 가정에 등록 ID를 준다(반환형이 `&'static str`로 바뀜). 설명 문서 5절 표도 HC-186·HC-187로 바뀌었다.
- 매니저 결정 2: `csv.rs`에서 인용 안 `#`의 미확정 처리를 없앴다(`HashInsideQuotes` 제거). 열린 인용 뒤 줄 머리의 `#`는 F2의 미확정에 든다.
- 보류 결정(주석 앞 공백의 범위): 바뀌지 않았다. 설명 문서 3절 2번에 현재 범위(Rust `trim_start`, 탭·U+3000 포함)와 "문서가 정하지 않았다"가 적혔고 테스트가 고정한다.

### 리뷰어 재현 입력으로 본 관찰 (임시 통합 테스트로 공개 API만 사용. 커밋하지 않았고 리뷰 뒤 지웠다)

| 입력 | r1 | r2 |
|---|---|---|
| Params `Key=one;key=two` | input Value, 진단 0, `lookup("KEY")` Missing | input `Unresolved(ParamKeyCase)`, 쌍 진단 2. `Key`·`key`·`KEY` 조회 모두 `Unresolved(ParamKeyCase, 후보 2, 진단 2)` |
| Params `WaitTime=100`, `lookup("waitTime")` | Missing | `Unresolved(ParamKeyCase, 후보 1, 진단 1)`. `lookup("WaitTime")` Unique, `lookup("other")` Missing |
| r1 F2 입력(헤더 + 5행) | 2·5행 ColumnCount Error, 3행 Comment, 4행 Blank | 2~6행 모두 `Unresolved{QuotedLineBreak}`, 진단 5개 모두 Unresolved, Error 0, TC 0 |
| TC# ` 1`, `1 ` | `NonDecimalInteger` Error | `SurroundingWhitespace` Unresolved |
| 공백만 있는 행 `   ` | 데이터 행, ColumnCount Error | `Unresolved{WhitespaceOnlyLine}`, 진단 Unresolved |
| 모든 셀을 인용한 헤더 `"TC#",…` | `HashInsideQuotes`, MissingHeader, 구조 없음 | Canonical, 진단 0, 구조 조회됨(개발자 테스트와 같은 입력으로 확인) |

추가 경계 입력:
- 첫 줄(헤더 자리)에서 인용이 열림: 헤더 없음. 1·2행 모두 `Unresolved{QuotedLineBreak}`이고 MissingHeader는 나지 않는다. 헤더인지 아닌지 모르므로 맞는 동작으로 봤다.
- 헤더 앞 공백 행: 그 행은 `WhitespaceOnlyLine` 미확정이다. 뒤의 헤더는 Canonical이고 슬롯이 조회된다.
- 열린 인용 뒤 EOF의 `#x`(줄바꿈 없음): `QuotedLineBreak` 미확정이다. Error나 Comment가 아니다.
- Description `"#1 first"`(인용 안 줄 머리가 아닌 `#`): 진단 없음, 슬롯 조회. 줄 머리가 `"`인 `"#",1,…`: Comment가 아니다. TC# 셀 값 `#`는 정수가 아니어서 `NonDecimalInteger` Error다(HC-149에 맞음).
- Params 키 대소문자 후보:
  - `ß=1;SS=2`와 `σ=1;ς=2`는 `ParamKeyCase` 미확정이다. 모든 철자의 조회가 Unresolved다.
  - `Key=1` 하나만 있으면 `lookup("KEY")`는 Unresolved, `lookup("Key")`는 Unique다.
  - `Key=1;key='x`도 Unresolved다.
  - `waittime=1;WaitTime=2`인 행은 Params만 미확정이고 행은 슬롯에 남는다.

### TS-1: 구현을 틀리게 바꿨을 때 테스트가 실패하는가

review worktree의 `crates/hbs_doc/src`를 하나씩 바꾸고 `cargo test --locked -p hbs_doc --no-fail-fast`를 돌린 뒤 매번 되돌렸다. 16개 가운데 15개가 테스트에 걸렸다.

| 변이 | 결과 |
|---|---|
| 열린 인용 뒤 줄을 다시 독립 행으로 해석 | 걸림(multiline_review_reproduction…, quoted_line_break…) |
| 모호성 문맥에서도 열 수 진단 | 걸림(위 둘 + whitespace_only_lines…) |
| 공백만 있는 행을 미확정으로 두지 않음 | 걸림 |
| 번호 둘레 공백을 미확정으로 두지 않음 | 걸림 |
| 열린 인용 시작 행을 문맥 없이 읽음 | 걸림 |
| 조회가 대소문자만 다른 일치를 확정 | 걸림(case_only_query…, case_variant_keys…) |
| 해석이 정확한 철자로만 묶음 | 걸림 |
| `DuplicateParamKey`와 `ParamKeyCase` 사유를 맞바꿈 | 걸림 |
| HC-186의 ID를 틀리게 | 걸림 |
| 인용 안 `#`를 다시 문제로 | 걸림(quoted_csv_values…, non_line_initial_hashes…) |
| `RowId`에 `PartialOrd, Ord`를 되돌림 | 걸림(compile-fail doctest) |
| r1의 변이 넷(CRLF 정규화, 마지막 `=`, 첫 글자 `#`만 주석, 빈 WindowTime→0) | 모두 걸림 |
| 대소문자 후보를 "대문자→소문자"에서 "소문자만"으로 | **살아남음**(F5) |

### 측정 재현

`cargo run --release --locked -p hbs_doc --example measure`를 두 번 돌렸다(측정 전후 CPU 부하 표본 16%, 10%. 측정 직후 rustc·cargo·link 프로세스 1개). 결과는 `parse_us median=12310`, `13549`이다. r1 리뷰 때의 같은 측정(12386)과 같은 규모다.

보고서의 r2 값(중앙값 24.256ms)은 이 PC에서 재현되지 않았다. 측정 당시의 다른 부하로 보이며, r2의 대소문자 후보 처리로 생긴 회귀는 관찰되지 않았다.

## 수용 기준 대조

1~12. 확인됨. r1에서 확인한 근거가 그대로 통과한다(gate의 테스트, r1 변이 재검사). 12는 HC-187(앞자리 0 포함)로 등록된 가정 ID를 드러낸다.

13. **확인됨(r1 미충족 → 해결).**
    - 키 대소문자(HC-150 미정)는 입력·조회 모두 미확정이다. 단독 키의 다른 철자 조회도 Missing이 아니다.
    - 인용 안 줄바꿈(HC-146 미정)의 범위에는 Error·Comment·Blank 판정이 없다.
    - 작은따옴표, 공백, 끝 `;`·빈 쌍, 같은 키 반복, 앞자리 0·음수 번호는 r1대로 미확정이다.

14·15. 확인됨. 바뀌지 않았다. 모든 셀을 인용한 헤더가 이제 Canonical로 읽힌다(수정된 HC-146).

16. 확인됨. 행 ID는 같은 내용에서도 다르다. 순서 비교가 공개 표면에서 막혔다(F4).

17. 확인됨. 설명 문서가 고친 동작에 맞춰졌다. 2절의 조회 설명과 RowId 순서, 3절의 열린 인용·공백 행·`#`, 5절의 HC-186·HC-187과 HC-146 범위다. r1에서 동작과 어긋난 2절 문장은 고쳐졌다.

18. 확인됨. fixture 11개는 r1 바이트 그대로다.

19. 확인됨. 일반 의존 0, main의 gate PASS.

20. 확인됨. 보고서에 값과 방법이 있다. 재현 값은 위 "측정 재현".

## 결함

F5 [경미] crates/hbs_doc/src/params.rs:198-200(`case_candidate_key`의 "Upper then lower also catches … sharp-s vs SS" 주석과 그 동작), crates/hbs_doc/tests/read_contract.rs:522-528(대소문자 후보 테스트의 입력 목록). 어긴 요구: quality-rules.md TS-1(동작이 깨지면 실패하는 테스트). r2에서 새로 생긴 코드다.
   실패 방식: `case_candidate_key`를 `key.to_lowercase()`로 바꿔도 `cargo test -p hbs_doc`가 모두 통과한다. 그렇게 바꾸면 `ß=1;SS=2`(`ß`의 소문자는 `ß`, `SS`의 소문자는 `ss`)나 `σ=1;ς=2`가 대소문자 후보로 묶이지 않는다. 그 결과 HC-150이 미정으로 둔 키 대소문자를 다시 "서로 다른 키"로 확정하게 된다.

   지금 구현은 이 두 입력을 `ParamKeyCase` 미확정으로 처리한다(위 경계 입력에서 확인). 다만 그 동작을 고정한 테스트가 없다. 테스트 입력은 `É`/`é`처럼 소문자 변환만으로도 묶이는 경우뿐이다.

## 이전 결함의 상태

- F1 [주요] 해결. 재현 입력 두 개 모두 미확정이 되고 진단이 원문 위치를 가리킨다(위 표). 설명 문서 2절의 어긋난 문장도 고쳐졌다.
- F2 [주요] 해결. 재현 입력의 2~6행이 모두 `QuotedLineBreak` 미확정이고 Error·Comment·Blank 판정이 없다.
- F3 [경미] 해결. 번호 둘레 공백과 공백만 있는 행이 Error가 아니라 미확정이다.
- F4 [경미] 해결. `RowId`의 순서 비교가 컴파일되지 않고 설명 문서에 순서 의미가 없음이 적혔다.
- 매니저 결정 1(HC-186·HC-187)과 2(HC-146의 `#` 범위): 반영됐다. 모든 셀을 인용한 헤더가 Canonical로 읽히고, 인용 안 줄 머리가 아닌 `#`는 진단을 만들지 않는다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 실제 hilbench가 같은 문법을 받는지: 이 PC에 없다. 모든 읽기는 HC-146~HC-150, HC-186, HC-187의 가정 위에 있다(연동 미검증).
- 대소문자 후보 비교는 Rust의 Unicode 기본 대소문자 대응을 쓴다. 터키어 `İ`/`i`처럼 이 대응으로 묶이지 않는 쌍이 있을 수 있다. 그런 쌍은 "다른 키"로 남는다. hilbench의 키 비교 규칙(HC-150 미정)이 정해지기 전에는 어느 쪽이 맞는지 판단할 수 없다.
- 열린 인용이 첫 줄에 있으면 헤더를 찾지 않고 MissingHeader도 내지 않는다. 그 줄이 헤더인지 알 수 없으니 맞는 동작으로 봤다. 화면이 "헤더 없음"과 "헤더 미확정"을 구분해 보여 줄지는 뷰 작업의 일이다.
- 주석 앞 공백의 범위(탭, U+3000 등)는 매니저 보류 결정대로 이번 범위 밖이다.
- 편집 쪽 보장은 T006의 범위다. 실제 창, IME는 해당 없음.

## gate 출력

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
> git merge-base --is-ancestor e10b0e7a48157c6a78d3da78a9a0d714dac6dbcf HEAD
> git merge-base --is-ancestor 77ecbcac72d0b715c82483aa9f8b8305d02a16e0 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T005-doc-core\brief.md; change-base=77ecbcac72d0b715c82483aa9f8b8305d02a16e0
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbs_doc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_doc)
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\review\crates\hbs_plan)
    Checking hbs_debug v0.1.0 (D:\hbstudio-wt\review\crates\hbs_debug)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.82s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review\target
   Compiling hbs_doc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_doc)
   Compiling hbs_plan v0.1.0 (D:\hbstudio-wt\review\crates\hbs_plan)
   Compiling hbs_debug v0.1.0 (D:\hbstudio-wt\review\crates\hbs_debug)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.72s
     Running unittests src\lib.rs (target\debug\deps\hbs_agent-ddb213f97c9c8b7c.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_catalog-919cee1b7e64148b.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_debug-15d62dd5c6cc0a47.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_doc-76ada85363dbea87.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\properties.rs (target\debug\deps\properties-319adc42f018591c.exe)

running 5 tests
test quoted_csv_values_decode_without_normalization ... ok
test arbitrary_bytes_never_panic_and_reject_exactly_non_utf8 ... ok
test arbitrary_utf8_is_lossless ... ok
test generated_records_have_expected_cells_params_and_grouping ... ok
test csv_shaped_utf8_is_lossless ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.59s

     Running tests\read_contract.rs (target\debug\deps\read_contract-fc2016313fd1156c.exe)

running 32 tests
test absent_header_does_not_consume_the_first_data_row ... ok
test all_six_input_states_remain_distinct ... ok
test broken_rows_are_retained_without_invented_slot_membership ... ok
test comments_and_empty_document_are_preserved_without_data ... ok
test case_only_query_mismatch_is_not_absence_and_carries_a_source_diagnostic ... ok
test conflicting_time_columns_are_an_error_and_wait_time_is_not_a_column ... ok
test case_variant_keys_are_unresolved_in_input_and_all_related_queries ... ok
test document_02_section_1_structure_and_values ... ok
test document_02_section_3_context_structure ... ok
test duplicate_keys_do_not_choose_a_value ... ok
test exact_bom_crlf_and_comment_positions ... ok
test ids_are_unique_for_identical_and_broken_rows_and_not_serialized ... ok
test invalid_pairs_leave_valid_neighbors_and_source_locations ... ok
test identity_notations_with_undefined_meaning_are_unresolved ... ok
test invalid_utf8_is_typed_and_no_replacement_character_is_inserted ... ok
test every_shared_fixture_roundtrips ... ok
test mixed_endings_no_bom_and_no_final_newline ... ok
test fixtures_reject_private_looking_values ... ok
test multiline_review_reproduction_does_not_assert_errors_comments_or_blanks ... ok
test non_line_initial_hashes_and_fully_quoted_records_are_readable ... ok
test nonadjacent_slots_and_test_cases_keep_first_occurrence_order ... ok
     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-57c1a61d1fd0f79f.exe)
test noncanonical_headers_are_diagnosed_without_positional_guessing ... ok
test params_first_equal_and_quoted_delimiters ... ok
test quoted_line_break_does_not_gain_unverified_semantics ... ok
test raw_cell_decoded_csv_and_params_are_three_distinct_views ... ok
test registered_assumptions_are_exposed_with_their_hc_ids ... ok
test timeout_is_recognized_but_its_meaning_is_not_assumed ... ok
test surrounding_identity_whitespace_is_unresolved_not_a_decimal_error ... ok
test unicode_params_diagnostics_point_into_original_quoted_csv ... ok
test whitespace_only_lines_have_their_own_unresolved_classification ... ok
test undefined_params_forms_remain_unresolved ... ok
test window_time_is_only_a_digit_reading_not_an_execution_rule ... ok

test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-512f359aa4c9a9db.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_agent

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_catalog

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_debug

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_doc

running 1 test
test crates\hbs_doc\src\lib.rs - (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s


running 1 test
test crates\hbs_doc\src\model.rs - model::RowId (line 173) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

all doctests ran in 1.65s; merged doctests compilation took 0.83s
   Doc-tests hbs_hilbench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_plan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_rpc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-546b2abfc28d4a11b2933c2262d2cdc7.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 22 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

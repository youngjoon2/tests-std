# T005 r2 보고
- Instruction-Rev: 4
- task: T005-doc-core | round: 2 | status: done
- branch: task/T005-doc-core | commit: c6ddb5989e0dee030878380ab3c5479f1f33724a | gate: PASS

## 변경 요약

F1~F4와 매니저 결정 1·2를 반영했다. Params 키의 대소문자 모호성을 조회 결과와 원문 위치 진단으로 드러내고, 열린 인용 이후의 물리 행과 공백만 있는 행을 미확정으로 분류한다. 번호 둘레 공백은 오류로 확정하지 않는다. RowId의 순서 비교를 제거했다. HC-186·HC-187을 등록 ID로 노출하며, 줄 머리가 아닌 `#`와 모든 필드를 인용한 헤더를 읽는다.

r1 커밋 `4e0f999c8c79529b78cdc87b5addf1e67fe123aa`를 부모로 새 커밋 하나를 쌓았다. rebase나 기존 커밋 수정은 없다. 변경은 hbs_doc 소스 4개, 테스트 2개, 접점 설명 문서 1개뿐이다. 매니페스트, lock, 정책, 도구, 기존 fixture는 바꾸지 않았다.

## 수용 기준별 근거

### r2 결함별 재현 결과

| 항목 | 리뷰 입력에서 바뀐 관찰 | 회귀 검증 |
|---|---|---|
| F1, 기준 13 | `Key=one;key=two`는 `Params.input`과 두 쌍의 값이 `Unresolved(ParamKeyCase)`다. 문서에 해당 쌍의 원문 범위를 가리키는 미확정 진단 2개가 생긴다. `Key`, `key`, `KEY` 세 조회 모두 후보 2개와 진단을 가진 Unresolved이며 Unique/Missing이 아니다. 역순, 같은 철자의 중복과 대소문자 변형의 혼합, Unicode 대소문자도 검사한다. | `case_variant_keys_are_unresolved_in_input_and_all_related_queries` |
| F1, 기준 13 | `WaitTime=100`만 있을 때 `lookup("waitTime")`는 후보 `WaitTime`과 `ParamKeyCase` 진단을 포함한 Unresolved다. 진단은 물리 행 2, 원문 `WaitTime=100` 범위다. 정확한 철자 조회 `WaitTime`은 Unique이고 무관한 키는 Missing이다. 입력 자체의 충돌과 조회 키 사이의 모호성을 구분한다. | `case_only_query_mismatch_is_not_absence_and_carries_a_source_diagnostic` |
| F2, 기준 13 | 지시서의 헤더 포함 6행 입력에서 2~6행 모두 `LineKind::Unresolved { reason: QuotedLineBreak, row }`다. 3행의 `# looks like comment`는 Comment가 아니고 4행의 빈 줄은 Blank가 아니다. Error와 ColumnCount 진단은 모두 0개이며 TC/슬롯을 만들지 않는다. 원문과 직렬화 바이트는 같다. 열린 인용의 후속 줄이 EOF에서 다시 열린 인용처럼 보여도 독립 행의 인용 오류로 판정하지 않는다. | `multiline_review_reproduction_does_not_assert_errors_comments_or_blanks`, `quoted_line_break_does_not_gain_unverified_semantics` |
| F3, 기준 13 | TC# 또는 Sequence가 ` 1`, `1 `이면 `SurroundingWhitespace` 미확정이며 NonDecimalInteger Error가 아니다. 탭·U+3000 둘레 공백도 원문을 유지하고 슬롯을 만들지 않는다. | `surrounding_identity_whitespace_is_unresolved_not_a_decimal_error` |
| F3, 기준 6·7·13 | 물리 행 `   `는 `LineKind::Unresolved { reason: WhitespaceOnlyLine, row }`와 미확정 진단으로 남는다. Blank나 ColumnCount Error가 아니다. 실제 빈 행·주석, 뒤의 정상 데이터는 각각 기존 분류와 구조 조회를 유지한다. | `whitespace_only_lines_have_their_own_unresolved_classification` |
| F4, 기준 16·17 | RowId의 PartialOrd/Ord를 제거하고 문서에서 파일·실행 순서 의미가 없음을 명시했다. 유일성 검증은 HashSet을 사용한다. 파일 순서는 `Document::rows()`와 `Slot::rows`로 얻는다. | `model::RowId` compile-fail doctest는 `a < b`가 컴파일되면 실패한다. `ids_are_unique_for_identical_and_broken_rows_and_not_serialized`, `nonadjacent_slots_and_test_cases_keep_first_occurrence_order`도 통과. |

### 매니저 결정

- HC-186·HC-187: 공개 `Assumption::Hc186Utf8Only`, `Assumption::Hc187WindowTimeDigits`와 `contract_id()`가 등록 ID를 반환한다. BOM 보존·비 UTF-8 거절과 WindowTime `001`의 10진 값 1을 `registered_assumptions_are_exposed_with_their_hc_ids`로 확인했다. 부호·소수·공백·접미사·범위 초과의 미확정, 빈 WindowTime을 0으로 만들지 않는 기존 검증도 통과한다.
- HC-146: 줄 머리가 아닌 `#`는 인용 안팎에서 내용으로 남는다. 모든 셀을 인용한 canonical 헤더와 데이터 2행이 TC 1개·슬롯 1개·행 2개로 조회되고 진단이 없다. Params의 중첩 인용 값에 들어 있는 `#`, `;`, `=`도 검사한다. 근거 테스트는 `non_line_initial_hashes_and_fully_quoted_records_are_readable`이다. 인용 셀 속성 테스트도 `#`를 생성 대상에 포함한다.
- 보류 결정: 주석 앞 공백 판별은 기존 `str::trim_start()`의 Unicode whitespace 범위를 유지했다. 탭·U+3000 등도 포함한다는 현황을 접점 설명 문서 3절에 적었고 관련 테스트로 고정했다. hilbench의 확정 규칙으로 주장하지 않는다.

### r1 수용 기준의 유지

| 기준 | 현재 검증 근거 |
|---|---|
| 1·2 | `arbitrary_utf8_is_lossless`, `csv_shaped_utf8_is_lossless`, `arbitrary_bytes_never_panic_and_reject_exactly_non_utf8`, `invalid_utf8_is_typed_and_no_replacement_character_is_inserted` |
| 3 | `every_shared_fixture_roundtrips`, `exact_bom_crlf_and_comment_positions`, `mixed_endings_no_bom_and_no_final_newline`, `fixtures_reject_private_looking_values`. 공유 fixture 11개는 r1 바이트 그대로다. |
| 4·5 | 문서 02 §1·§3 구조 테스트, `nonadjacent_slots_and_test_cases_keep_first_occurrence_order`, `generated_records_have_expected_cells_params_and_grouping` |
| 6·7 | 주석·빈 입력 보존, 오류 행의 보존과 슬롯 배제 테스트 및 위 F2·F3 회귀 검증 |
| 8·9·10 | `raw_cell_decoded_csv_and_params_are_three_distinct_views`, `params_first_equal_and_quoted_delimiters`, `invalid_pairs_leave_valid_neighbors_and_source_locations`, `unicode_params_diagnostics_point_into_original_quoted_csv`, `quoted_csv_values_decode_without_normalization` |
| 11·12·13 | `all_six_input_states_remain_distinct`, `window_time_is_only_a_digit_reading_not_an_execution_rule`, `identity_notations_with_undefined_meaning_are_unresolved`, `undefined_params_forms_remain_unresolved`, `duplicate_keys_do_not_choose_a_value` 및 위 r2 회귀 검증 |
| 14·15 | `timeout_is_recognized_but_its_meaning_is_not_assumed`, `conflicting_time_columns_are_an_error_and_wait_time_is_not_a_column`, `noncanonical_headers_are_diagnosed_without_positional_guessing`, `absent_header_does_not_consume_the_first_data_row` |
| 16·17·18 | ID 테스트·compile-fail doctest, `docs/interfaces/hbs_doc.md`의 읽기 보장·다음 작업·호출 금지 가정·fixture 사용 설명, 공개 접점 사용 doctest |
| 19 | 일반 의존 0개 유지. gate의 아키텍처·라이선스·출처 검사 통과. |
| 20 | 아래 release 측정. 시간으로 통과/실패를 판정하는 테스트는 없다. |

최종 gate에서 계약 테스트 32개, 속성 테스트 5개, doctest 2개로 총 39개가 통과했다. 속성 테스트는 고정 seed로 각 512회, 총 2,560개 생성 사례를 검사한다. 일반 오류의 기존 검증도 유지되어 열 수 불일치나 명백한 비정수 입력의 오류 진단을 일괄 삭제하지 않았다.

측정 명령은 환경 확인 뒤 `cargo run --release --locked -p hbs_doc --example measure`다. Rust 1.98.1 MSVC release에서 메모리의 가짜 데이터 10,000행(528,452바이트), warmup 1회 뒤 31회씩 std::time::Instant와 black_box로 측정했다. 해석에는 UTF-8 확인·원문 소유 복사·파생 셀과 구조 생성이, 직렬화에는 소유 Vec 바이트 복사가 포함된다. 입력 생성·문서 소멸·파일 IO·계획·화면 그리기는 제외했다.

```text
rows=10000 bytes=528452 samples=31 warmup=1
parse_us min=13591 median=24256 max=30590
serialize_copy_us min=84 median=141 max=291
```

중앙값은 해석 24.256ms, 직렬화 복사 0.141ms다. r1 보고 중앙값 11.469ms·0.090ms보다 높게 관찰됐다. 이 측정만으로 원인을 확정하거나 열기+해석+계획 전체의 100ms 목표 달성을 주장하지 않는다. 원본 로그는 `target/T005-r2-measure.log`다.

## 설계 결정과 이유

1. 키 대소문자는 값을 선택하는 규칙으로 사용하지 않는다. Rust의 Unicode 대문자→소문자 대응으로 관련 후보를 탐지한 뒤 미확정을 반환한다. 원문 키를 정규화하지 않으며 어느 쪽 값도 선택하지 않는다. 동일 철자만 반복되는 기존 입력은 Ambiguous와 DuplicateParamKey 미확정을 유지한다.
2. 단독 `WaitTime=100`의 `Params.input`은 입력 자체에 충돌이 없으므로 Value다. `waitTime` 조회에 생기는 모호성은 `ParamLookup::Unresolved`의 사유·후보·진단으로 반환한다. 불변 Document의 진단 목록에 조회할 때마다 진단을 추가하지 않는다. 호출자는 조회 결과의 Unresolved를 Missing이나 기본값으로 바꾸면 안 된다. 이 차이는 문서 2절에 명시했다.
3. 열린 인용이 물리 행을 넘으면 종료 지점을 확정할 문법이 없으므로 시작 행부터 EOF까지 미확정으로 남긴다. 주석·빈 행 판별보다 먼저 이 상태를 적용하고 후속 행을 다시 CSV로 해석하지 않는다. 시작 행의 부분 셀과 모든 행의 원문 범위는 보존한다. 오류가 없는 정상 레코드로 인정한다는 뜻은 아니다.
4. 공백만 있는 행은 빈 행으로 바꾸지 않고 별도 미확정 후보로 남긴다. 번호 둘레 공백도 trim해서 값으로 읽지 않는다. RowId는 동등성·해시만 제공하여 위치에 의존하는 사용을 공개 API에서 막는다.

## gate 출력

명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T005-doc-core\brief.md
```

최종 실행의 테스트 요약 원문:

```text
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.67s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
```

마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-14e6c8c009034348a0bfdb079c3d7f72.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 22 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실패 부분: 없음. 원본 로그는 `target/T005-r2-gate.log`다. paths의 22개는 brief 기준 커밋부터의 r1+r2 전체 변경이며 이번 커밋은 7개 파일이다. 커밋 전 `git diff --cached --check`를 통과했고 커밋 후 작업 트리는 깨끗하다.

## 접점

제안 문서는 `docs/interfaces/hbs_doc.md`다. 읽기 접점은 아직 리뷰·병합 전이며 이번 수정에 맞춰 다음 공개 표면을 바꿨다.

- `ParamLookup::Unresolved { reason, candidates, diagnostics }`: 관련 후보와 조회 시점의 원문 위치 진단을 함께 반환한다.
- `LineKind::Unresolved { row, reason }`, `Uncertainty::WhitespaceOnlyLine`, `Uncertainty::ParamKeyCase`: 확정된 Comment/Blank/Error와 구분한다.
- `RowId`: PartialOrd/Ord를 제거했다. PartialEq/Eq/Hash는 유지한다.
- `Assumption::Hc186Utf8Only`, `Assumption::Hc187WindowTimeDigits`: 미등록 제안 이름을 대체했다. 모두 등록되어 `contract_id() -> &'static str`를 제공한다. 폐기된 `HashInsideQuotes` 사유는 제거했다.

공유 fixture 위치는 `crates/hbs_doc/fixtures/`이며 `hbs_doc::fixtures::ALL`의 이름과 정적 바이트를 `Document::parse`에 넘기면 된다. r1의 11개 fixture는 변경하지 않았다. 추가 재현 입력은 파일 IO 없이 `tests/read_contract.rs`의 문자열 입력으로 확인한다. 상대 트랙이나 다른 모듈의 접점은 수정하지 않았다.

## 지시서와 다른 점, 남은 것

없음. r2가 허용한 F1~F4와 매니저 결정만 반영했다. main의 가정 목록 변경은 fix-r2.md에 인용된 내용을 근거로 적용했고 이 브랜치의 오래된 `docs/contracts/assumed-contract.md` 사본은 수정하지 않았다.

편집·undo/redo·revision·행 비교·외부 참조 찾기, 파일 IO, 실행 의미는 원래 범위대로 다음 작업이다. 주석 앞 Unicode 공백의 최종 범위는 매니저가 정하기로 한 후속 사항이다. 실제 hilbench와의 연동 검증은 수행하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

r2 의존성·매니페스트·lock 변경 없음. 일반 의존은 0개다. r1의 테스트 전용 proptest `=1.12.0`(`default-features = false`, `features = ["std"]`) 설정을 유지했다. 외부 코드 반입 없음. gate가 기존 외부 패키지 16개의 라이선스와 출처를 검사해 통과했다.

## "연동 미검증"으로 둔 가정

기존 HC-146~HC-150의 가정과 새로 등록된 HC-186·HC-187은 모두 실제 hilbench 연동으로 확인되지 않았다. 공개 Assumption ID와 접점 문서에서 이를 드러낸다. 이번 회차의 신규 등록 제안은 없다.

키 대소문자 동등성, 인용 안 줄바꿈, 열린 인용 안 줄 머리 `#`, 번호 둘레 공백, 공백만 있는 행을 정상/오류나 기본값으로 확정하지 않는다. HC-186의 비 UTF-8 거절과 HC-187의 숫자 표기 해석은 fix-r2.md의 등록 문장에 따른다. 주석 앞 Unicode 공백 처리는 보류 결정에 따라 현황만 문서화했다.

## 매니저에게 요청

없음. 결함에 대한 이의, 의존성 추가 요청, 다른 접점 변경 요청은 없다.

## 사용자 지시

> [dev-a] T005 r2: D:\hbstudio-wt\coord\tasks\T005-doc-core\fix-r2.md를 읽고 수행

# T005 r1 보고
- Instruction-Rev: 4
- task: T005-doc-core | round: 1 | status: done
- branch: task/T005-doc-core | commit: 4e0f999c8c79529b78cdc87b5addf1e67fe123aa | gate: PASS

## 변경 요약

지정 기준 `e10b0e7a48157c6a78d3da78a9a0d714dac6dbcf`에서 브랜치를 만들고 Instruction-Rev 4를 다시 읽었다. UTF-8 원문을 소유하는 읽기 전용 `hbs_doc`과 문서 접점 제안, 공유 fixture 11개, 기준 테스트 25개, 속성 테스트 5개, 공개 사용 예제 1개, release 측정 예제를 구현했다.

UTF-8이 아닌 입력만 typed error로 문서 생성을 거부한다. 나머지는 원문과 진단을 남기며, 직렬화는 보관한 바이트를 그대로 복사한다. 구조·CSV 셀·Params의 읽힌 값과 미확정 사유, 가정의 HC ID를 공개한다. TC·슬롯은 첫 등장 순서, 슬롯의 행은 파일 순서다. 잘못된 번호에서 슬롯을 지어내지 않는다.

변경 22개 파일은 `crates/hbs_doc/**`, `docs/interfaces/hbs_doc.md`, `Cargo.lock` 안이다. 일반 의존은 0개이며 proptest만 dev 의존으로 추가했다. 루트 Cargo.toml, 다른 모듈, tools, deny.toml, ops는 변경하지 않았다. 편집·undo/redo·revision·diff·외부 참조 행 찾기는 구현하지 않았다.

## 수용 기준별 근거

테스트 이름은 `crates/hbs_doc/tests/read_contract.rs`를 기준으로 하고, 속성 테스트는 `tests/properties.rs`에 있다. 각 기대값 옆에 문서 절·행 또는 HC ID를 주석으로 적었다.

| 기준 | 확인 근거 |
|---|---|
| 1. 임의 UTF-8 무손실 | `arbitrary_utf8_is_lossless`, `csv_shaped_utf8_is_lossless`. 각 512회. 임의 문자와 CSV 형태 생성기를 별도로 사용하며 BOM, 짝 맞음/미종결 인용, CR/LF/CRLF, 끝 개행 유무, 구분자, 한글·BMP 밖 문자를 포함한다. |
| 2. 비 UTF-8 오류, 임의 바이트 panic 없음 | `arbitrary_bytes_never_panic_and_reject_exactly_non_utf8` 512회. 표준 UTF-8 검증과 성공/오류 위치를 대조한다. `invalid_utf8_is_typed_and_no_replacement_character_is_inserted`가 잘못된 바이트와 잘린 코드포인트를 구분한다. |
| 3. fixture round-trip 및 바이트 성질 | `every_shared_fixture_roundtrips`, `exact_bom_crlf_and_comment_positions`, `mixed_endings_no_bom_and_no_final_newline`. 11개 fixture, BOM/줄바꿈 개수/마지막 문자 자체를 검사한다. `fixtures_reject_private_looking_values`도 통과. |
| 4. 문서 예시 구조 | `document_02_section_1_structure_and_values`: 헤더 1, TC 1, 슬롯 1, 행 2. `document_02_section_3_context_structure`: TC 1, 슬롯별 행 2/1. 문서 02 §1 L9~L11, §3 L51~L54에서 기대값을 정했다. |
| 5. 떨어진 슬롯과 파일 순서 | `nonadjacent_slots_and_test_cases_keep_first_occurrence_order`, `generated_records_have_expected_cells_params_and_grouping` 512회. TC 순서 9→2, TC 9의 슬롯 4→1, 반복 행의 원래 순서 유지. HC-149. |
| 6. 주석·빈 행 위치 | `exact_bom_crlf_and_comment_positions`, `comments_and_empty_document_are_preserved_without_data`. 주석·빈 행을 데이터 수에서 제외하고 원문 범위와 줄바꿈은 남긴다. |
| 7. 오류 행 보존 | `broken_rows_are_retained_without_invented_slot_membership`. 부족·초과 열, 비정수 번호, 미종결 인용은 원문과 typed 진단으로 남는다. 번호를 읽을 수 있는 Params 오류 행은 슬롯 내 오류 행으로 남는다. |
| 8. 원문 셀과 CSV 값 | `raw_cell_decoded_csv_and_params_are_three_distinct_views`. L36의 셀 원문, `command="echo a; echo b"`, Params 값 `echo a; echo b`를 각각 확인. `quoted_csv_values_decode_without_normalization` 512회도 통과. |
| 9. Params 인용 구분자 | 위 테스트와 `params_first_equal_and_quoted_delimiters`: 인용 내 세미콜론/등호를 값으로 보존한다. |
| 10. 첫 = 및 오류 쌍 | `params_first_equal_and_quoted_delimiters`, `invalid_pairs_leave_valid_neighbors_and_source_locations`. 키/= 누락을 구분하고 정상 이웃 쌍을 유지. `unicode_params_diagnostics_point_into_original_quoted_csv`로 원본 위치 변환도 확인. |
| 11. 입력 상태·dash | `all_six_input_states_remain_distinct`: Missing, 빈 값, ZeroLiteral, FalseLiteral, 빈 셀, DashAsEmpty를 구분. HC-148 적용 컬럼과 미정 컬럼도 구분. |
| 12. 정수 읽기·시간 기본값 금지 | `identity_notations_with_undefined_meaning_are_unresolved`, `window_time_is_only_a_digit_reading_not_an_execution_rule`. u64로 읽을 수 있는 값과 빈 셀/범위 초과/표기 미정을 구분. WindowTime 빈 셀은 0으로 변환하지 않는다. |
| 13. 미정 문법 | `undefined_params_forms_remain_unresolved`, `duplicate_keys_do_not_choose_a_value_and_lookup_does_not_casefold`, `quoted_line_break_and_hash_do_not_gain_unverified_semantics`, 번호 표기 테스트. 작은따옴표·공백·끝 ;/빈 쌍·중복·인용 내 줄바꿈·앞자리 0·음수가 미확정으로 남는다. |
| 14. 시간 헤더 | `timeout_is_recognized_but_its_meaning_is_not_assumed`, `conflicting_time_columns_are_an_error_and_wait_time_is_not_a_column`. Timeout 원문은 조회되지만 시간 의미는 미확정, 동시 헤더는 Error, WaitTime은 시간 컬럼이 아니다. |
| 15. 비정형/누락 헤더 | `noncanonical_headers_are_diagnosed_without_positional_guessing`, `absent_header_does_not_consume_the_first_data_row`. 대소문자·순서·누락·추가·중복을 진단하며 아래 행의 의미 컬럼을 추정하지 않는다. 헤더 없는 첫 데이터의 Command 값이 헤더 이름과 같아도 행을 버리지 않는다. |
| 16. 독립 행 ID | `ids_are_unique_for_identical_and_broken_rows_and_not_serialized`. 같은 내용과 오류 행도 ID가 다르고 원문에 ID를 쓰지 않는다. |
| 17. 접점 문서 | `docs/interfaces/hbs_doc.md`에 4.1 보장별 현재/다음 작업, 호출자 제약, 표현 선택, 편집 확장 방향, 가정/미확정 목록을 적었다. |
| 18. 공유 fixture 사용 | `hbs_doc::fixtures::ALL`로 이름과 정적 바이트를 제공. 내부 모듈에 접근하지 않는 통합 테스트와 crate 공개 사용 예제 doctest가 통과했다. |
| 19. 일반 의존 0, gate | `cargo tree -p hbs_doc -e normal --locked`는 hbs_doc 한 줄만 출력. gate 전체 PASS, 외부 패키지 16개의 license/source 검사 PASS. |
| 20. 1만 행 측정 | 아래 release 측정. 시간 기반 테스트 없음. |

속성 테스트는 고정 seed `0x543030355f7231`, 그룹별 512회로 총 2,560개의 생성 사례를 실행했다. round-trip 외에도 원문 범위의 UTF-8 경계, 행 범위의 전체 입력 분할, 행 ID 중복 없음, 슬롯 번호·소속·파일 순서를 검사한다. 임의 바이트 테스트에서 오류 문자열을 비교하지 않는다.

release 측정 명령:

```powershell
. .\ops\env.ps1
cargo run --release --locked -p hbs_doc --example measure
```

Windows 11, Rust 1.98.1 MSVC의 기본 release 최적화 빌드다. 헤더 1행과 가짜 데이터 10,000행(100 TC × 100 슬롯, 528,452바이트, CRLF)을 메모리에서 만든다. 준비 1회 후 31회 측정하며 `Instant`와 `black_box`를 쓴다. `Document::parse`의 UTF-8 검사·원문 소유·파생 구조/값 생성까지 포함한다. 직렬화는 대여가 아니라 `serialize()`의 새 Vec 바이트 복사다. 각 측정의 파괴 비용은 시간 구간 밖이다.

| 항목 | 최소 | 중앙값 | 최대 |
|---|---:|---:|---:|
| 해석 | 10.526ms | 11.469ms | 16.809ms |
| 직렬화 복사 | 0.071ms | 0.090ms | 0.123ms |

열기+해석+계획의 목표 100ms와 비교할 **해석 부분의 측정값**이다. 파일 IO·실행 계획 생성·화면 그리기는 측정하지 않았으므로 전체 목표 달성을 주장하지 않는다.

## 설계 결정과 이유

1. 원본 String 하나와 읽기 전용 파생 상태를 둔다. 재생성 serializer 없이 원문을 복사하므로 잘못된 CSV도 원문을 잃지 않는다. 셀·진단·Params는 원문의 바이트 범위로 연결한다. 인용 셀에는 인용 해제 전후 위치 대응을 보관하여 오류 위치가 한글이나 중첩 인용 때문에 어긋나지 않게 했다.
2. 문서·행·셀·Params의 해석 가능 범위를 나눈다. 컬럼 수/CSV 경계/헤더가 불명확하면 의미 컬럼을 붙이지 않는다. Params만 오류인 경우 다른 쌍과 읽힌 행 번호는 유지한다. 기준 없는 기본값은 없다.
3. 인용이 물리 행 경계를 넘으면 여러 줄 레코드를 가정하지 않는다. 그 위치와 이후 데이터 후보를 미확정으로 남기고 이후 슬롯 소속 계산을 중단한다. 다음 줄이 새 행인지 인용 연속인지 알 수 없어서다. 원문과 물리 위치는 계속 조회된다.
4. 헤더는 정확한 이름으로만 연결한다. 헤더 이름의 대소문자 차이는 오탈자 진단용 후보 판별에만 쓰고 역할 바인딩에는 쓰지 않는다. 순서가 바뀐 헤더도 이번에는 진단 후 raw 셀만 제공한다. 첫 셀에서 헤더 후보를 정하여 데이터의 명령/설명 텍스트 때문에 행을 소비하지 않는다.
5. 구조는 BTreeMap으로 위치를 찾되 결과 Vec에는 첫 등장 순서대로 쌓는다. map의 정렬 순서가 실행 순서인 것처럼 밖에 나오지 않는다. 독립 ID는 문서를 읽을 때 발급하고 공개 원문에 넣지 않는다.
6. 가정은 enum과 HC ID로, 미확정은 사유 enum으로 드러낸다. Params 키 조회는 정확한 문자열 조회일 뿐 hilbench의 키 대소문자 의미를 확정하지 않는다. 숫자/불리언처럼 보이는 Params도 타입을 추론하지 않는다.
7. 편집·revision 공개 타입을 미리 넣지 않았다. 후속 작업은 원문 범위 치환, 전후 바이트 이력, 별도의 행 ID 대응, 새 원문/색인의 원자적 공개를 바탕으로 설계할 수 있다. 현재 읽기 표현이 편집 안정성·편집 성능까지 이미 보장한다고 주장하지 않는다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T005-doc-core\brief.md
```

최종 gate exit 0. 전체 출력은 `D:\hbstudio-wt\dev-a\target\T005-gate.log`에 보관했다. 테스트 그룹과 마지막 요약의 출력 그대로:

```text
running 5 tests
test quoted_csv_values_decode_without_normalization ... ok
test arbitrary_bytes_never_panic_and_reject_exactly_non_utf8 ... ok
test arbitrary_utf8_is_lossless ... ok
test generated_records_have_expected_cells_params_and_grouping ... ok
test csv_shaped_utf8_is_lossless ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.49s
```

```text
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```text
   Doc-tests hbs_doc

running 1 test
test crates\hbs_doc\src\lib.rs - (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-4e5cf0377d6a4c77aac7d3a4ee0c9c22.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 22 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

최종 실패 부분: 없음. 구현 중 발견한 clippy의 중첩 if 경고와 속성 테스트의 Vec/참조 비교 컴파일 오류는 고친 뒤 전체 gate를 다시 실행했다. 정책 파일을 바꾸거나 실패 단계를 건너뛰지 않았다.

측정 출력(`target/T005-measure.log`, exit 0):

```text
rows=10000 bytes=528452 samples=31 warmup=1
parse_us min=10526 median=11469 max=16809
serialize_copy_us min=71 median=90 max=123
```

## 접점

제안 문서: `docs/interfaces/hbs_doc.md`. 컴파일되는 공개 표면은 `Document`, `Span`, `Line`/`LineKind`, `Header`/`HeaderStatus`, `RowId`/`Row`, `TestCase`/`Slot`, `Cell`, `Reading`/`Input`, `Params`/`ParamPair`/`ParamLookup`/`ParamValue`, `Assumption`/`Uncertainty`, `Diagnostic`/`DiagnosticKind`/`Severity`, `ParseError`다.

공유 fixture는 `crates/hbs_doc/fixtures/`, 런타임 파일 IO 없는 진입점은 `hbs_doc::fixtures::ALL`이다. 문서 예시, 중첩 인용, alias/순서/반복 행, 오류 행, 입력 상태, BOM·CRLF, 혼합·끝 개행 없음, 인용 줄바꿈, 한글·공백 파일명, 미정 Params fixture 11개다. 내부 모듈 없이 바로 Document를 만들 수 있다. 접점은 이번 제안이며 확정됐다고 표시하지 않았다.

## 지시서와 다른 점, 남은 것

요청 범위 변경 없음. 편집 국소성·undo/redo·revision·행 비교·외부 참조 찾기는 다음 작업이며 현재 테스트 통과에 포함하지 않는다. 실제 hilbench의 문법 수용 여부는 미검증이다. 단독 CR, 혼합 줄바꿈, 인용 줄바꿈과 기타 가정의 미정 부분을 정상/오류로 임의 확정하지 않았다.

초기 fixture 작성 명령에서 PowerShell 파이프 인코딩 때문에 한글이 물음표로 바뀌는 문제가 발생했다. 커밋 전에 ASCII로 이스케이프한 JSON을 Python에서 UTF-8 바이트로 써서 11개 모두 다시 생성했다. 이후 한글/BMP 밖 문자 기대값과 BOM·줄바꿈 속성 테스트를 통과한 바이트를 커밋했다. 생성 스크립트나 사용자 경로를 fixture에 넣지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

`hbs_doc`의 dev 의존으로 **proptest =1.12.0**, `default-features = false`, `features = ["std"]`만 추가했다. 생성기와 표준 테스트 실행에 필요한 기능만 사용하며 fork·timeout·bit-set 기능은 켜지 않았다. 루트 Cargo.toml은 변경하지 않았다.

Cargo.lock에 proptest를 포함한 외부 16개 패키지가 추가되었다. 모두 gate의 licenses/sources 검사를 통과했다. 일반 의존 그래프에는 외부 패키지가 없고 제품 코드에 proptest를 참조하지 않는다. 라이선스는 MIT OR Apache-2.0이며 [proptest 1.12.0 공식 크레이트 문서](https://docs.rs/proptest/1.12.0/proptest/)와 `cargo info proptest`로 버전·기능을 확인했다. 외부 코드를 복사하지 않았다.

## "연동 미검증"으로 둔 가정

HC-146~HC-150의 가정은 접점에 ID로 드러나며 해당 문법을 실제 hilbench로 검증한 것은 아니다. Timeout 시간 의미는 가정 목록 14.4대로 미확정이다. 새로 번호를 임의 배정하거나 가정 목록 파일을 수정하지 않았다. 다음 두 행을 가정 목록에 추가할 것을 제안한다.

| 제안 내용 | 이유 / 코드 표시 | 미정 | 틀렸을 때 영향 |
|---|---|---|---|
| 가정: Studio 문서는 UTF-8만 연다. BOM은 보존한다. | I1과 이번 기준 2의 경계. `Assumption::Utf8Only`, 비 UTF-8은 `ParseError::InvalidUtf8`. | hilbench가 받는 다른 인코딩과 그 판별/변환 계약. | 실제로 지원되는 파일을 Studio가 열지 못할 수 있다. 임의 변환으로 조용히 바꾸지는 않는다. |
| 가정: WindowTime은 ASCII 0~9만으로 된 셀만 정수로 읽는다. 읽기 결과 표현은 u64이며 초과는 읽히지 않음으로 둔다. | 이번 기준 12가 지정한 임시 해석 범위. `Assumption::WindowTimeDigitsProposal`. 빈 셀·dash는 별도 상태다. | hilbench가 허용하는 부호·소수·앞자리 0·공백·숫자 범위. | 실제 유효 표기를 미확정으로 표시하거나 숫자로 읽은 앞자리 0 표기가 실제와 다를 수 있다. 원문 바이트와 실행 모델의 빈 값 의미는 변경하지 않는다. |

이 두 항목에는 아직 HC ID가 없어 `contract_id()`가 None을 주고 enum 이름으로 식별된다. WindowTime 숫자 읽기는 실행 모델의 0 처리·관측 창 계산과 별개다. 인용 줄바꿈 등 미정 입력을 복구하는 Studio 정책은 hilbench 동작 가정으로 올리지 않고 접점 문서에 한계를 명시했다.

## 매니저에게 요청

문서 접점 제안 검토와 위 두 가정 행의 등록을 요청한다. 추가 의존성·수정 범위·다른 모듈 접점 변경 요청은 없다. 편집과 모델/뷰 작업에서는 이번 제안이 리뷰·병합으로 확정된 뒤 사용할 수 있다.

## 사용자 지시

> [dev-a] T005 r1: D:\hbstudio-wt\coord\tasks\T005-doc-core\brief.md를 읽고 수행

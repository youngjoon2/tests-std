# T083 r1 보고
- Instruction-Rev: 13
- task: T083-generated-row-ids | round: 1 | status: done
- branch: task/T083-generated-row-ids | commit: 18a04f30a2137da614145b24448605d497b52a04 | gate: PASS

## 변경 요약

- 지정 기준 `8fb66577a2be3044b82d2908387734cd1f6b069c`에서 지정 브랜치를 만들었다. T082 r1의 변경을 포함하지 않았다.
- `GeneratedDocument<K>`와 `GeneratedDocumentError`를 추가했다. 생성 바이트와 모든 물리 줄의 `Option<K>` 대응을 받아 실제 Document의 RowId를 유지·발급한다. `K`는 호출자의 안정 원천 줄 키이며 Clone/Eq/Hash만 요구한다.
- 같은 키의 후보는 내용·순서가 바뀌어도 ID를 유지한다. 동일 바이트인 공백 raw 두 줄도 키를 옮기면 실제 ID가 교환된다. 신규·대응 없는 후보에는 새 ID를 주며 폐기한 ID는 다시 발급하지 않는다.
- 잘못된 UTF-8, 대응표 길이, 중복 키, ID 발급 한도는 명시적 오류다. 실패 시 현재 스냅샷·대응·발급 상태는 그대로다. 성공 시 행·LineKind·row 조회 색인·슬롯 참조를 함께 갱신한다.
- 공용 fixture, 계약 시험 9개, 속성 시험 3그룹(각 256회), 발급 한도 단위 시험 1개, 실행 가능한 문서 예제 1개를 추가했다. 접점 1 설명 문서 §10에 계약·한계·소비 방법을 적었다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `shared_fixture_preserves_unchanged_changed_moved_rows_and_allocates_new_row`: 같은 바이트 재생성·내용 변경·이동·신규 ID, 실제 슬롯 참조와 기존 스냅샷 보존. `shared_slot_window_change_keeps_every_source_row_and_reclassifies_without_new_ids`: 두 행의 공통 창 300→400 변경 및 Data↔Unresolved에서도 모두 유지. `identical_raw_move_changes_actual_ids_without_changing_bytes_or_edit_rejections`, `changed_raw_rows_and_open_quote_candidates_keep_keys_and_diagnostics`: 동일/상이 raw 이동. `deleted_keys_and_reappearing_keys_never_reuse_retired_ids`: 삭제·다른 키 신규·같은 키 재등장·빈 문서 경유에도 폐기 ID 미재사용 |
| 2 | `unmapped_candidates_always_get_new_ids_and_non_rows_have_none`: 대응 없는 raw·깨진 후보는 매번 새 ID, 헤더/주석/빈 줄에는 ID 없음. `losing_mapping_or_row_classification_retires_identity`: 대응 해제와 비후보 전환 후 재등장. `invalid_mapping_and_encoding_reject_atomically_with_specific_errors`: 부족/초과/중복/비데이터 줄 중복/UTF-8 거절 및 스냅샷 동일성. `physical_lines_count_bom_and_endings_without_a_phantom_line`: 빈 입력/BOM/CRLF/CR/LF/EOF. 내부 `exhaustion_is_atomic_and_existing_ids_need_no_allocation`: 부분 발급 후 실패와 마지막 ID·고갈 처리 |
| 3 | `tests/generated_properties.rs`의 3그룹: 임의 UTF-8와 부분 대응에서 무손실·유일성, 임의 바이트에서 정확한 오류, 최대 8단계의 임의 생성 바이트/대응에서 키 유지·폐기 ID 미재사용·원자적 거절. 모든 성공 문서는 독립 재파싱과 원문·구조·진단을 비교하고 실제 RowId 조회/LineKind/슬롯 참조도 확인 |
| 4 | 기존 해석·편집 소스와 기존 시험 기대값은 변경하지 않았다. 전체 gate의 기존 시험이 통과했다. 추가 raw 이동 시험에서도 `Editor::MoveRow`는 기존 `UnresolvedRowBoundary { reason: WhitespaceOnlyLine }`로 거절하며 원문·revision·이력을 보존 |
| 5 | `docs/interfaces/hbs_doc.md` §10.1~10.4: 공개 표면, 전체 물리 줄 대응, ID 수명, 오류, 호출자 책임, 보장하지 않는 범위, 비용과 fixture/시험 |
| 6 | 아래 gate 원문. 전체 워크스페이스 format/clippy/tests/dependencies/paths 통과 |

## 설계 결정과 이유

- 기존 Document·Editor·RowId의 공개 서명이나 의미를 바꾸지 않고 별도 소유 타입을 더했다. 원천 줄 정체성은 CSV 글자로 판단할 수 없으므로 diff나 MoveRow를 우회하지 않는다. 기존 파싱과 비공개 `assign_ids`를 재사용하며 구조 해석 코드를 복제하지 않는다.
- 한 물리 줄당 Option 키 한 개를 받는다. 데이터 행만 받으면 raw·열린 인용 뒤 미확정 후보를 놓치므로 헤더/주석/빈 줄도 위치를 차지한다. 모든 Some 키의 중복은 비데이터 줄에서도 거절한다. 줄 번호를 별도 입력받지 않아 0/범위 밖/같은 위치 중복의 별도 모호함을 만들지 않았다.
- ID의 값은 내부 발급기만 만든다. 키의 문자열이나 숫자를 RowId 값으로 변환하지 않는다. 새로운 API에서 hbs_script에 의존하지 않으며 모델은 그 모듈의 불투명 LineId를 그대로 K로 사용할 수 있다.
- 직전 성공 스냅샷의 후보 키→ID와 단조 발급 상한만 유지한다. 대응 소멸/None/비후보 전환 시 ID를 폐기하고 같은 키의 재등장에도 새 ID를 준다. 과거 키 전체를 보관하지 않아 편집 횟수만큼 별도 대응 이력이 쌓이지 않는다. 거절은 성공 기준이나 발급 상한을 바꾸지 않는다.
- Arc 스냅샷은 불변이다. 새 문서와 대응을 지역 값으로 완성한 뒤 한 번 교체한다. 같은 바이트라도 원천 대응이 다르면 실제 ID가 바뀌므로 바이트 동일성을 무변경으로 간주하지 않는다.
- 생성 세션 자체에는 undo/revision이 없다. 원천 undo로 삭제된 키가 재등장해도 재생성은 새 ID 정책이며, 보관한 이전 스냅샷은 기존 ID로 계속 읽을 수 있다. 원천/생성 stamp와 선택 복원은 모델이 조율한다. 키의 진위·낡음·다른 원천 수명 혼입은 이 모듈이 검증할 수 없음을 문서화했다.
- 새 대응 작업의 메모리는 현재/다음 입력과 줄 수에 비례하고, 보관된 과거 스냅샷은 호출자의 Arc 수명에 따른다. 성능 측정은 이번 수용 기준에 없으며 실행 시간 상한을 주장하지 않는다.

## gate 출력

실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T083-generated-row-ids\brief.md`. gate 스크립트는 변경하지 않았고 cargo는 gate가 지정한 `-j 2`로 한 번에 하나씩 실행했다. 종료 코드 0.

추가 계약·속성 시험 출력 원문:

```text
running 1 test
test generated::tests::exhaustion_is_atomic_and_existing_ids_need_no_allocation ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 9 tests
test deleted_keys_and_reappearing_keys_never_reuse_retired_ids ... ok
test invalid_mapping_and_encoding_reject_atomically_with_specific_errors ... ok
test losing_mapping_or_row_classification_retires_identity ... ok
test changed_raw_rows_and_open_quote_candidates_keep_keys_and_diagnostics ... ok
test physical_lines_count_bom_and_endings_without_a_phantom_line ... ok
test identical_raw_move_changes_actual_ids_without_changing_bytes_or_edit_rejections ... ok
test unmapped_candidates_always_get_new_ids_and_non_rows_have_none ... ok
test shared_slot_window_change_keeps_every_source_row_and_reclassifies_without_new_ids ... ok
test shared_fixture_preserves_unchanged_changed_moved_rows_and_allocates_new_row ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 3 tests
test arbitrary_bytes_are_exact_or_an_atomic_utf8_error ... ok
test arbitrary_utf8_with_partial_correspondence_is_lossless_and_unique ... ok
test arbitrary_generation_sequences_keep_active_keys_and_never_reissue_retired_ids ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s
test crates\hbs_doc\src\generated.rs - generated::GeneratedDocument (line 56) ... ok
```

gate 마지막 요약 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-5ac071d0bff84b98bab00337f8e7ce2f.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실패 부분: 없음.

## 접점

- 제안 표면: `GeneratedDocument<K>::new / regenerate / document / snapshot`, `GeneratedDocumentError::{Parse, MappingLength, DuplicateSource, IdentityExhausted}`. 실제 RowId를 가진 기존 `&Document`/`Arc<Document>`를 반환하므로 계획·공유 선택이 별도 ID 우회표를 쓰지 않아도 된다.
- 설명: `docs/interfaces/hbs_doc.md` §10. 리뷰·병합 전에는 확정 접점이 아니다.
- 소비자용 fixture: `crates/hbs_doc/src/fixtures.rs`의 공개 `hbs_doc::fixtures::generated::{BASE, BASE_SOURCES, TARGET, TARGET_SOURCES}`. 모두 명백한 가짜 값이며 BOM·혼합 줄바꿈·EOF·동일 raw 두 줄을 명시적 바이트로 구성했다. `tests/generated_contract.rs`가 정확한 바이트와 기대 ID를 고정한다.
- T082 모델 연결 시 생성기의 전체 `csv_to_source` 표를 생성 당시 원천 `line_id`에 연결한다. 원천 대응이 있는데 ID가 없으면 모델에서 불일치로 처리해야 하며 None으로 대체하지 않는다.

## 지시서와 다른 점, 남은 것

없음. 수정은 `crates/hbs_doc/**`와 `docs/interfaces/hbs_doc.md`에만 있다. T082 모델 적용은 지시서대로 다음 회차에 남겼다. UI·실제 hilbench·실제 AI 에이전트 실행이나 화면 읽기/입력은 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 모든 Cargo.toml·Cargo.lock은 그대로다. 일반 외부 의존은 없고 속성 시험은 기존 승인된 proptest를 사용했다. 외부 코드 반입은 없으며 기존 crate 내부 파싱·ID 색인 함수를 재사용했다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 CSV 해석의 HC-146 등은 그대로 연동 미검증이다. 이 변경은 Studio의 원천 물리 줄→생성 후보 ID 대응만 다루며 hilbench의 실행 행 정체성·의미·수용 여부를 주장하지 않는다.

## 매니저에게 요청

새 의존성·범위 확대 요청 없음. 접점 1 추가를 리뷰·병합한 뒤 T082 재개 기준으로 전달할 수 있다. T082에서는 §10의 생성 수명·재등장 ID 정책과 원천 stamp 검증을 사용해야 한다.

## 사용자 지시

> [dev-a] T083 r1: D:\hbstudio-wt\coord\tasks\T083-generated-row-ids\brief.md를 읽고 수행

# T006 r1 보고
- Instruction-Rev: 5
- task: T006-doc-edit | round: 1 | status: done
- branch: task/T006-doc-edit | commit: 52b62741980fde368d1cf48ef8f87e038d82df81 | gate: PASS

## 변경 요약

- 원문 Replace, 셀 편집, Params 값/키/쌍 편집, 행 추가/삭제/복제/이동을 구현했다. 모든 변경은 원문 범위 치환으로 귀결되고 나머지 바이트를 보존한다.
- 불변 Document를 소유하는 Editor에 원자적 묶음, 공통 undo/redo, 단조 Revision, 내용 동등성, 독립 행 ID 유지와 복원을 구현했다.
- 미정인 CSV/Params 표기, 불확실한 컬럼/쌍, 잘못된 범위와 목적지를 typed EditError로 거절한다. 실패한 묶음은 이력과 revision도 바꾸지 않는다.
- T005 r2 F5의 ß/SS 및 σ/ς 대소문자 후보 경계 입력을 기존 계약 테스트에 추가했다.
- 접점 설명, 공개 API 계약 테스트 12개, 편집 속성 테스트 4개(각 512회), release 편집 측정 예제를 추가했다. 최종 gate는 기존 읽기 테스트까지 53개와 doctest 2개를 통과했다.

## 수용 기준별 근거

기준 테스트: `crates/hbs_doc/tests/edit_contract.rs`(아래 C). 속성 테스트: `crates/hbs_doc/tests/edit_properties.rs`(아래 P). 기대값 옆에 문서 02 절/행, HC-146/150, interfaces 4.1, I1/I2, T006 기준 번호를 적었다.

| 기준 | 근거 |
|---|---|
| 1 | P `arbitrary_raw_edits_are_local_keep_untouched_ids_and_reparse`: 임의 UTF-8 범위·삽입·삭제를 독립 문자열 치환 기대값과 비교. |
| 2 | C `cells_replace_only_the_target_and_read_back_exact_values`, `params_preserve_other_pairs_and_distinguish_empty_from_removal`, `row_operations_preserve_source_numbers_endings_and_identity`. 다섯 셀, Params 값/키/추가/제거, 네 행 조작. |
| 3 | C `shared_history_atomic_batches_revision_content_and_noops`, `unresolved_notation_and_bad_targets_are_typed_atomic_errors`: 여러 원문/폼 편집이 한 undo, 후속 실패 시 앞선 변경도 원상 보존. 미완료 상태는 공개되지 않는 API다. |
| 4 | P의 원문/폼/Params 지역성 세 테스트. 원문은 접두/접미 바이트 비교, 폼은 셀 밖 비교, Params는 같은 셀의 다른 쌍 원문 비교. C의 BOM·CRLF/LF·빈 행·EOF 수동 fixture. |
| 5 | C 셀/Params 계약 테스트와 P `generated_form_edits_are_local_and_read_back`, `generated_params_edits_preserve_other_pairs`: 쉼표·큰따옴표 Description, ;/= Params, 한글/BMP 밖 문자를 넣은 그대로 조회. HC-146/150. |
| 6 | C `unresolved_notation_and_bad_targets_are_typed_atomic_errors`, `row_forms_reject_unknown_destination_and_invalid_notation_atomically`: 큰따옴표 Params와 줄바꿈 셀의 거절 사유를 구분, 상태 유지. 작은따옴표·주변 공백·중복/대소문자 후보 충돌도 검사. |
| 7 | 접점 6.2절에 호출자 지정 LF/CRLF, 원본 행 ending 유지, EOF 무개행 경계 삽입 정책. C `row_operations_preserve_source_numbers_endings_and_identity`로 정확한 바이트 기대값 확인. |
| 8 | P `assert_reparsed`: 모든 생성 편집 뒤 새 파싱과 BOM·물리 행·헤더·셀·Params·번호·시간·진단·TC/슬롯 구성을 비교(행 ID 제외). |
| 9 | P `random_mixed_edit_sequences_restore_every_snapshot_and_redo`: 임의 원문/폼 편집 열의 모든 상태를 역방향/정방향으로 원문과 ID까지 확인. TS-2 ③. |
| 10 | C 공통 이력 테스트의 분기 이후 redo 제거. 접점 6.3절: 이력에 자동 한도 없음, 살아 있는 Editor의 전체 이력 보장과 메모리 비용 명시. |
| 11 | P 임의 편집 열과 C 공통 이력 테스트: 편집/undo/redo마다 revision 증가. 실패/무변경은 예외 정책대로 유지. |
| 12 | C 공통 이력 테스트: undo 후 revision은 다르고 `same_content`는 true. 스냅샷 원문 동일성으로 판별. |
| 13 | C `semantic_noops_preserve_redundant_quotes`, 공통 이력 테스트: 같은 값·빈 치환·빈 묶음·원상 복귀 묶음은 revision/redo 불변. 기존 불필요한 인용도 보존. 동일 바이트 행 이동으로 ID 위치가 바뀌는 경우는 변경으로 취급. |
| 14 | C 행/셀/Params 테스트, `identical_rows_move_by_id_and_noop_moves_preserve_revision`, `deleting_a_cell_prefix_keeps_its_row_id`; P 원문 지역성. 신규/복제/분기 신규 ID는 삭제된 ID를 재사용하지 않음. |
| 15 | C 행 삭제 undo 및 P 임의 열에서 각 상태의 ID 벡터를 복원. |
| 16 | 접점 6.4절 및 C `raw_split_merge_replace_and_whole_line_delete_have_defined_identity`: 첫 영향 행, 분할 새 ID, 병합, 전체 교체, 삭제 후 다음 행으로 ID 넘기지 않음, 행 앞 삽입. |
| 17 | C `broken_rows_and_unknown_headers_accept_raw_repairs_without_guessing_columns`: 짧은 행·열린 인용·모르는 헤더를 원문으로 수리하면 같은 행 ID가 구조로 복귀, 불확실한 폼은 거절. |
| 18 | `docs/interfaces/hbs_doc.md` 1절 보장 표, 6.1~6.5절 편집 API/사용 예/규칙/거절/호출자 주의, 7절 fixture·검증·측정 갱신. |
| 19 | Cargo.toml/lock 변경 없음, 일반 의존 0개 유지. gate dependencies/R1 및 전체 gate PASS. |
| 20 | 아래 release 측정 결과 및 `examples/measure_edit.rs`. |
| 21 | `tests/read_contract.rs::case_variant_keys_are_unresolved_in_input_and_all_related_queries`에 ß=1;SS=2, σ=1;ς=2와 관련 조회를 추가. `key.to_lowercase()`로 바꾸면 첫 Params.input의 ParamKeyCase 기대값부터 실패하는 입력이다. |

## 설계 결정과 이유

1. 기존 Document의 불변 읽기 접점을 유지하고 Editor에 편집 세션 상태를 넣었다. Editor가 원문을 치환한 뒤 전체 파싱과 ID 연결을 끝낸 Document만 공개한다. 폼용 두 번째 가변 모델이나 serializer는 없다(I1).
2. 이력은 Arc<Document> 스냅샷을 공유한다. 원문·파생 구조·ID를 같은 상태로 복원해 undo 재파싱을 없앴다. 전체 이력을 보장하지만 메모리 비용은 유지한 상태 수와 문서 크기에 비례한다.
3. 행 대응은 번역된 물리 원문 범위와 명시적인 이동 대응으로 결정한다. 텍스트/TC/Sequence 일치로 매칭하지 않아 동일 내용 행끼리도 식별자가 섞이지 않는다. 원문 분할/병합의 정책은 접점 6.4절에 고정했다.
4. Params는 인용 해제 좌표에서 변경 범위를 계산하고 기존 source map으로 원문 범위를 찾는다. 이미 인용된 CSV 셀의 다른 쌍을 재생성하지 않는다. 바깥 CSV 인용이 새로 필요할 때만 그 셀의 범위까지 넓힌다(HC-146/150).
5. 새 행 경계의 줄바꿈은 LF/CRLF를 호출자가 명시한다. 다른 행의 ending이나 BOM을 바꾸지 않고, 번호도 자동 변경하지 않는다(HC-027).
6. 같은 내용/ID의 무변경에는 revision을 낭비하지 않는다. 동일 바이트여도 ID 위치가 바뀐 이동은 변경이다. 저장 여부는 revision 동등성이 아니라 정확한 바이트 동등성으로 판단한다.
7. 개발 중 생성 테스트가 발견한 빈 TC# 편집의 ID 손실을 수정하고 고정 회귀 테스트를 추가했다. 행 전체 삭제와 행 앞부분만 삭제하는 경우를 구분한다.

### release 측정

명령: 환경 확인 뒤 `cargo run --release --locked -p hbs_doc --example measure_edit`.

Rust 1.98.1 MSVC release 빌드. 메모리에서 만든 가짜 10,000행, 528,452바이트, CRLF 문서의 5,001번째 데이터 행 Description을 `fake`에서 `changed fake`로 바꾼 뒤 undo한다. 초기 파싱은 측정 밖이다. 워밍업 1회 후 31회, `Instant`와 `black_box` 사용. apply는 원문 치환, 전체 파싱, 구조/ID 색인 갱신, 이력과 redo 정리를 포함한다. undo는 불변 스냅샷 교체다. 파일 IO, 실행 계획, 패널 그리기는 포함하지 않는다.

실제 출력:

```text
rows=10000 bytes=528452 samples=31 warmup=1 target_row=5001
edit_ns min=18013400 median=20172900 max=30470100
undo_ns min=100 median=200 max=300
```

| 항목 | 최소 | 중앙값 | 최대 |
|---|---:|---:|---:|
| 편집 | 18.0134 ms | 20.1729 ms | 30.4701 ms |
| undo | 0.1 µs | 0.2 µs | 0.3 µs |

undo는 타이머 해상도에 가까운 짧은 구간이다. 편집은 전체 재파싱 때문에 문서 크기에 비례한다. quality-rules 1장의 한 프레임 목표는 ms 기준 자체가 미정이고, 위 수치에 그리기가 없으므로 목표 달성으로 주장하지 않는다. 모델 통합 시 PF-3의 1ms 초과 작업 배치와 성능 검토가 필요하다. 이번 지시서의 측정은 통과 기준이 아니다.

## gate 출력

최종 명령:

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T006-doc-edit\brief.md
```

최종 로그: 작업 worktree의 `target/t006-gate-r1.log`(미커밋 생성물). 최종 실행 exit 0, 실패 부분 없음. 마지막 검사 출력 그대로:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-a0efe4f41ccf4b72aef4605890df035b.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

개발 중 gate의 테스트 보조 함수 type_complexity 경고는 관찰 타입을 명명한 구조체로 바꿔 해결했다. 생성 테스트의 최소 실패 입력 `prefix = "", suffix = "", quoted = false, which = 0, value = []`는 위 TC# 앞부분 삭제 ID 수정으로 해결했고, 이후 전체 gate가 통과했다. 최종 커밋 전 `git diff --cached --check`도 오류 없음.

## 접점

- 제안: 공개 `Editor`, `Edit`, `EditOutcome`, `EditError`, `Revision`, `RowPosition`; Document snapshot/공통 편집/undo/redo/내용 동등성.
- 기존 읽기 서명/반환 계약은 바꾸지 않았다. `Document::same_content`를 추가했다. 내부 `row(id)` 구현만 ID 숫자에서 Vec 위치를 산출하던 방식에서 ID→현재 위치 색인으로 바꿨다. 이동/삭제 후에도 같은 ID를 조회하기 위해 필요하다.
- CSV source map의 역좌표 조회는 crate 내부 메서드이며 읽기 공개 표면을 확장하지 않는다.
- 소비 트랙은 기존 `hbs_doc::fixtures::ALL`을 Editor로 감싸 쓸 수 있다. 공개 API 사용 예와 수동 바이트 fixture는 `tests/edit_contract.rs`, 호출 예와 거절/무변경/줄바꿈/ID 정책은 접점 문서 6~7절에 있다.
- 읽기 쪽 확정 상태와 T006 편집 쪽 제안 상태를 문서에서 구분했다.

## 지시서와 다른 점, 남은 것

- 수정 가능 경로 8파일만 변경했다. 지정 base에서 지정 브랜치를 만들고, 분기 후 Instruction-Rev 5를 다시 읽었다.
- 범위 이탈 없음. 행 diff, 외부 참조의 행 찾기, IO/저장, 선택/화면, 실행 의미/영향 안내는 구현하지 않았다.
- 전체 재파싱과 스냅샷 이력의 시간/메모리 비용은 위 측정과 접점에 명시했다. UI의 한 프레임 성능을 입증하지 않았다.
- 실제 hilbench·장비·AI 프로세스 실행이나 데스크톱 입력 합성은 하지 않았다.
- 커밋 후 worktree는 깨끗하다. 보고서는 지정된 조율 폴더의 자기 보고서 파일에만 작성한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

일반/dev 의존성 추가 없음. Cargo.toml, Cargo.lock 변경 없음. 기존 proptest를 재사용했다. 외부 코드를 가져오지 않았고 GPL Zed 크레이트를 열거나 사용하지 않았다.

## "연동 미검증"으로 둔 가정

HC-146의 CSV 인용, HC-150의 Params 구분/인용만 쓰기에 사용하며 실제 hilbench 연동으로 검증하지 않았다. 기존 읽기 쪽 HC-147/148/149/186/187 표시는 그대로다. 미정 표기법은 거절하거나 원문 입력과 미확정 상태로 남긴다. 새로운 hilbench 계약 가정 제안은 없다. ID/줄바꿈 삽입/이력 정책은 Studio 내부 편집 정책이며 hilbench의 해석 규칙으로 주장하지 않는다.

## 매니저에게 요청

편집 접점 제안의 리뷰·확정. 새 의존성/보호 경로/다른 모듈 수정 요청이나 진행을 막는 질문은 없다. 후속 모델 통합에서 위 1만 행 측정과 PF-3을 고려해 편집 준비 및 공개 경로를 배치해야 한다.

## 사용자 지시

> [dev-a] T006 r1: D:\hbstudio-wt\coord\tasks\T006-doc-edit\brief.md를 읽고 수행

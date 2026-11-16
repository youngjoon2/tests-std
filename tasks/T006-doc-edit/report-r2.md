# T006 r2 보고
- Instruction-Rev: 6
- task: T006-doc-edit | round: 2 | status: done
- branch: task/T006-doc-edit | commit: 2a72c46426d97efdf899c03587384a0a645eb802 | gate: PASS

## 변경 요약

- F1 해결: Delete/Move/Duplicate 원본 행과 Insert/Move/Duplicate 목적지에서 미확정 행 경계와 CSV 셀 경계를 검사한다. 열린 인용의 시작 행, 뒤의 데이터/주석/빈 행처럼 보이는 줄, EOF를 `UnresolvedRowBoundary { row, reason }`으로 거절한다. 끝 줄바꿈 없는 미종결 인용도 포함한다. 원문 Replace는 유지했다.
- Move/Duplicate 결과의 행 대응도 물리 시작 위치뿐 아니라 확정된 경계인지 확인한다. 접점 6.2·6.5절을 실제 거절 동작과 맞췄다.
- F2 해결: 첫 TC 값의 앞 공백과 `#`를 SetCell/InsertRow가 인용해 행과 값을 보존하는 시험, 한 행 전체와 다음 행의 한 바이트를 지우는 원문 삭제에서 남은 행의 ID를 유지하는 시험을 추가했다. 기존 인용/ID 로직은 바꾸지 않았다.
- 수용 기준 4·8 보강: 행 추가/삭제/복제/이동 및 Params 추가/제거/키 변경/값 변경의 생성 시험을 추가했다. 정확한 기대 원문, 다른 쌍의 바이트, 행 ID, 독립 재파싱, undo/redo 복원을 검사한다.
- r1 커밋 위에 새 커밋 하나를 쌓았다. 수정한 파일은 `crates/hbs_doc/src/edit.rs`, `tests/edit_contract.rs`, `tests/edit_properties.rs`, `docs/interfaces/hbs_doc.md` 네 개다. 작업 트리는 깨끗하다.

## 수용 기준별 근거

아래 C는 `crates/hbs_doc/tests/edit_contract.rs`, P는 `crates/hbs_doc/tests/edit_properties.rs`다. r1에서 유지한 시험도 이번 gate에서 모두 실행했다.

| 기준 | 근거 |
|---|---|
| 1 | P `arbitrary_raw_edits_are_local_keep_untouched_ids_and_reparse`: 임의 UTF-8 범위를 독립 문자열 치환 기대값과 비교한다. |
| 2 | 기존 C 셀/Params/행 계약 시험과 새 P `generated_row_operations_preserve_all_other_bytes_ids_and_reparse`, `generated_param_operations_preserve_untouched_pairs_and_reparse`가 폼 편집 종류 전체를 다룬다. |
| 3 | C `shared_history_atomic_batches_revision_content_and_noops`, `unresolved_notation_and_bad_targets_are_typed_atomic_errors`; 새 `row_forms_reject_unresolved_sources_and_destinations_without_changing_history`는 앞서 복제로 ID를 발급한 묶음도 후속 행 조작 거절 시 공개 상태가 변하지 않는지 확인한다. |
| 4 | 기존 원문/셀/Params 값의 P에 행 네 종류와 Params 추가/제거/키 변경을 더했다. 행은 원문 조각 목록의 독립 삽입/삭제/이동으로 전체 기대 바이트를 만들고, Params는 기존 쌍 표기와 편집할 쌍만 바꿔 전체 기대 원문을 만든다. 다른 쌍의 실제 원문 범위도 별도로 비교한다. |
| 5 | 기존 C/P read-back 시험, 새 행/Params 생성 시험에서 넣은 셀·키·값을 조회한다. C `comment_like_tc_values_remain_cells_for_set_and_insert`는 `#x`, 공백/탭/U+3000 뒤 `#x`를 각각 SetCell과 InsertRow로 넣어 주석이 되지 않고 값을 그대로 읽는지 확인한다(문서 02 §1 L27, HC-146). 미확정 목적지에는 성공을 반환하지 않는다. |
| 6 | C `unresolved_notation_and_bad_targets_are_typed_atomic_errors`, `row_forms_reject_unknown_destination_and_invalid_notation_atomically`의 큰따옴표 Params, 줄바꿈 셀, 모르는 표기 거절을 유지했다. |
| 7 | 접점 6.2절과 기존 C 행 조작 시험. 새 P는 LF/CRLF 요청, 원본 LF/CRLF/CR, 마지막 개행 유무, BOM·주석·빈 행을 조합해 정확한 바이트를 확인한다. |
| 8 | P `assert_reparsed`를 새 행/Params 생성 시험의 모든 적용과 undo/redo 뒤에도 호출한다. 새 파싱과 BOM·줄·헤더·셀·Params·진단·TC/슬롯을 비교하며 ID 값은 제외하고 해당 행의 위치 대응으로 비교한다. |
| 9 | P `random_mixed_edit_sequences_restore_every_snapshot_and_redo` 유지. 새 행/Params P는 각각의 편집도 undo/redo로 원문과 ID를 복원한다. |
| 10 | 기존 C 이력 분기 시험과 접점 6.3절 유지. 새 거절 시험은 undo/redo 양쪽에 이력이 있을 때 거절 후 redo의 실제 내용까지 확인한다. |
| 11 | 기존 P 편집 열과 C 이력 시험의 revision 단조성 유지. 새 거절 시험에서 revision 불변을 확인한다. |
| 12 | 기존 C 공통 이력 시험의 undo 후 다른 revision/같은 내용 확인 유지. |
| 13 | 기존 C `semantic_noops_preserve_redundant_quotes`, `identical_rows_move_by_id_and_noop_moves_preserve_revision` 유지. 새 행 P에 제자리 이동을 포함하고, 미확정 행은 제자리 이동이어도 경계 검사에서 거절한다. |
| 14 | 새 행 P의 독립 원문 조각에 기존 ID를 붙여 삭제/삽입/복제/이동 뒤 순서를 확인한다. 새 행/복제는 기존 ID와 다르고, 생존한 행과 이동 행은 원래 ID와 셀 값을 유지한다. Params P는 전체 ID 벡터가 그대로다. |
| 15 | 새 행/Params P의 `assert_history_roundtrip`이 undo/redo에서 원문과 전체 ID 벡터를 검사한다. 기존 C/P도 유지했다. |
| 16 | C `raw_deletion_across_a_whole_row_and_next_prefix_keeps_the_survivor_id`: `1,1,Fake,,0,a\n22,1,Fake,,0,b\n`에서 첫 행 전체와 다음 `2` 한 바이트를 삭제한다. 남은 `2,1,Fake,,0,b\n`의 ID가 두 번째 행의 ID인지 확인하고 undo/redo도 검사한다(접점 6.4(3)). 기존 분할/병합/전체 교체 시험 유지. |
| 17 | 새 C `row_forms_reject_unresolved_sources_and_destinations_without_changing_history`: 열린 인용 원본과 Before/End 목적지, 데이터/주석/빈 줄처럼 보이는 후속 줄, EOF의 미종결 인용을 구분 가능한 오류로 거절하고 문서 스냅샷·revision·이력을 보존한다. 같은 구역을 원문 Replace로 수리하면 셀 조회가 복귀한다. `established_rows_before_an_open_quote_can_still_be_reordered`는 확정된 앞 구역의 행 이동을 허용함을 확인한다. |
| 18 | 접점 문서의 제안 회차, 목적지 경계 검사, 새 오류, 실패의 원자성, 생성 시험 범위를 갱신했다. 읽기 공개 표면은 그대로다. |
| 19 | 일반 의존 0개 유지, 매니페스트/lock 변경 없음. gate 전체 PASS. |
| 20 | 수정 전달의 보류 지시에 따라 다시 측정하지 않았다. r1 release 측정은 아래에 구분해 기록했다. |
| 21 | r1의 `tests/read_contract.rs::case_variant_keys_are_unresolved_in_input_and_all_related_queries`를 변경 없이 재실행했다. ß/SS, σ/ς의 ParamKeyCase 미확정 시험이 통과했다. |

새 생성 시험도 기존 고정 seed `0x543030365f7231`, 각 512사례다. 행 생성은 최대 8행, 각 임의 셀 문자열은 최대 24문자다. Params는 최대 6쌍, 원래 값 최대 16문자/변경 값 최대 20문자다. 각 사례에서 행 네 종류와 가능한 Params 네 종류를 각각 새 Editor에 적용하고 그 사례 안에서 이력을 해제한다. 문서 크기를 키우는 시험이나 이력을 사례 사이에 누적하는 시험을 추가하지 않았다. 최종 결과는 편집 계약 16개, 편집 속성 6개, 읽기 계약 32개, 읽기 속성 5개, doctest 2개 통과다.

### r1의 release 측정 재인용

이번 회차에서 재측정한 값이 아니다. `report-r1.md`와 기존 `examples/measure_edit.rs`의 결과다. Rust 1.98.1 MSVC release, 가짜 10,000행/528,452바이트의 가운데 Description 셀 수정과 undo, 워밍업 1회 뒤 31회였다. apply에는 전체 파싱·구조/ID 색인·이력 갱신이 들어가며 IO·계획·화면 그리기는 없다.

```text
rows=10000 bytes=528452 samples=31 warmup=1 target_row=5001
edit_ns min=18013400 median=20172900 max=30470100
undo_ns min=100 median=200 max=300
```

편집 중앙값 20.1729 ms, undo 중앙값 0.2 µs. 한 프레임 목표 달성을 주장하지 않는다. 편집 비용과 Editor별 revision 범위는 수정 전달대로 이번 회차에서 바꾸지 않았다.

## 설계 결정과 이유

1. 기존 물리 Span 조회에 확정 여부 검사를 묶었다. 모든 행 조작이 같은 원본/목적지 검사 경로를 사용하므로 데이터처럼 보이는 미확정 후보만 빠지는 일이 없다. `LineKind::Unresolved` 및 CSV 셀 해석 오류의 기존 사유를 그대로 반환하며 새로운 CSV 해석이나 복구 가정을 만들지 않는다.
2. End는 마지막 물리 줄의 데이터 후보도 검사한다. EOF라는 바이트 위치와 CSV 레코드 경계는 같지 않을 수 있다(HC-146). 마지막 줄바꿈이 없는 열린 인용도 줄바꿈을 삽입해 확정된 행처럼 만들지 않는다.
3. 경계 거절은 `UnresolvedRowBoundary { row, reason }`, 결과에서 행 대응을 잃는 경우는 기존 `RowUnavailableAtDestination`이다. 원본과 목적지에 대한 요청 정보는 호출자가 이미 가지고 있고, 오류는 실제 경계 검사가 실패한 행과 사유를 제공한다. 원문 Replace는 이 검사 경로를 사용하지 않는다.
4. 생성 시험의 기대값은 편집기를 호출해 얻지 않는다. 행은 원문 조각 목록, Params는 가정에 따라 만든 쌍의 원래 표기로 기대값을 구성한다. 독립 재파싱 비교만으로 바이트 훼손을 놓치지 않도록 전체 원문·다른 쌍 원문·ID를 별도로 비교한다.
5. 이미 올바른 F2의 인용/ID 보존 코드는 그대로 두고 실패 방식에 직접 맞는 고정 입력을 추가했다. 요청된 변경 범위를 넘는 편집 성능·revision 재설계는 하지 않았다.

## gate 출력

명령:

```text
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T006-doc-edit\brief.md
```

최종 exit 0. 전체 로그는 자기 worktree의 `target/t006-gate-r2.log`에 있다(미커밋 생성물). 최종 마지막 출력 그대로:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-c8f7233c3c2846e6937b320e4a2b3bdb.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

8 paths는 지시서 base부터 누적된 r1+r2 변경 경로 수이며 r2 자체는 4개다. 첫 gate 실행은 새 시험의 불필요한 clone을 지적해 clippy에서 실패했다. 실패 부분:

```text
error: unnecessary use of `clone` to create a slice from a reference
   --> crates\hbs_doc\tests\edit_contract.rs:658:35
    |
658 |             assert_eq!(edit.apply(&[command.clone()]), Err(error.clone()));
    |                                   ^^^^^^^^^^^^^^^^^^ help: try: `std::slice::from_ref(&command)`
```

```text
error: could not compile `hbs_doc` (test "edit_contract") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

`std::slice::from_ref`로 수정한 뒤 전체 gate를 다시 실행해 통과했다. 시험 실패는 없었다. 커밋 전에 `git diff --check`와 `git diff --cached --check`도 오류 없이 통과했다.

## 접점

- 읽기 쪽 확정 공개 표면은 변경 없음.
- 편집 쪽 제안 `EditError`에 `UnresolvedRowBoundary { row: RowId, reason: Uncertainty }` 추가. 행 조작은 미확정 원본/목적지를 성공으로 다루지 않는다. 기존 Edit·Editor·Revision 서명은 그대로다.
- 소비자가 쓸 예제/fixture는 기존 `hbs_doc::fixtures::ALL`, 공개 API만 사용하는 `tests/edit_contract.rs`, 접점 문서 6~7절이다. r2의 열린 인용·`#` 값·삭제 범위 사례도 계약 시험에서 바로 확인할 수 있다.

## 지시서와 다른 점, 남은 것

- 범위 이탈 없음. T006 r1 커밋 `52b62741980fde368d1cf48ef8f87e038d82df81`의 직후 커밋으로 추가했고 rebase/amend하지 않았다. T008 브랜치와 커밋은 변경하지 않았다.
- 사용자가 제공한 Instruction-Rev 6을 적용했다. T006 브랜치의 AGENTS.md는 Rev 5이며 다시 읽었지만 보호 파일이므로 수정하지 않았다.
- 수정 전달에서 리뷰어 몫으로 둔 변이 시험은 실행하지 않았다. 편집 비용과 Editor별 revision 범위도 보류 지시대로 유지했다.
- 실제 hilbench 연동, 장비, AI 프로세스, 데스크톱 입력/화면 읽기는 사용하지 않았다. 이번 범위에 필요한 사용자 수동 확인은 없음.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 의존성과 lock 변경 없음. 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

새 가정 제안 없음. HC-146/HC-150의 기존 연동 미검증 표기만 사용하며, 여러 줄 셀의 미정 상태를 행 조작의 경계 검사에도 적용했다. 시험 성공은 실제 hilbench 수용을 뜻하지 않는다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T006 r2: D:\hbstudio-wt\coord\tasks\T006-doc-edit\fix-r2.md를 읽고 수행

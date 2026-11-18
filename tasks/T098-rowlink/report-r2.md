# T098 r2 보고
- Instruction-Rev: 13
- task: T098-rowlink | round: 2 | status: done
- branch: task/T098-rowlink | commit: b269ef0cbe60de1ccbb2c9dc0b4ea80957a6d5b8 | gate: PASS

## 변경 요약

RESULT 행과 hilbench 검사 위치를 실행·검사 당시 CSV 바이트에 연결하는 백그라운드 표면을 추가했다. P4는 입력 전체의 판정과 해시 일치에 따라 줄 번호를 쓰고, P4가 없는 곳은 재사용 조회 색인을 쓴다. 원문·오류·모호한 후보·슬롯까지만 찾은 상태를 유지한다. 현재 문서 RowId는 바이트가 같을 때만 해당 스냅샷의 물리 줄에서 가져온다.

hbs_doc에 공유 결과를 반환하는 RowLookupIndex를 추가했다. 기존 단일 조회의 표면·의미와 기존 시험 파일은 유지했다. r1의 전체 행 반복 순회 문제를 해소했다. 새 공개 접점 문서 두 절과 소비자용 가짜 바이트 fixture를 추가했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1. 범위·의존·기존 시험 | 최종 gate의 paths/dependencies/tests, Cargo.toml의 sha2 한 줄과 lock의 hbs_project 의존 한 줄. 기존 시험 파일 변경 없음 |
| 2. 행 찾기 갈래 | lookup_preserves_all_branches_and_reference_whitespace; inspection_lookup_never_uses_legacy_line_or_fills_missing_positions; source_parse_errors_and_partial_lookup_are_not_complete_matches |
| 3. P4 갈래 | p4_chooses_one_repeated_row_and_retains_identity_disagreement; mismatching_hash_blocks_every_row_without_lookup; missing_and_failed_summary_causes_are_distinct_and_retained; p4_physical_line_failure_reasons_remain_distinct; inspection_p4_uses_source_line_and_reports_hash_and_line_absence |
| 4. 잇지 않는 입력 | broken_unbound_nonrow_and_non_utf8_result_keep_original_problems; invalid_and_rejected_inspections_do_not_expose_partial_links |
| 5. 현재 문서 | current_rows_use_snapshot_ids_only_when_every_byte_matches: 보관본과 다른 ID를 가진 현재 스냅샷을 만들고 바이트 일치/한 바이트 차이를 확인. 검사 쪽은 inspection_keeps_partial_identity_text_and_p4_disagreement |
| 6. 해시 | public_sha256_vector_and_exact_bom_crlf_bytes; p4_hashes_bom_crlf_source_without_normalizing_and_rejects_unresolved_lines |
| 7. 근거 | public_entry_points_schedule_background_work_and_keep_evidence_unverified: HC-123·225·236·240 및 ROW_LOOKUP_ASSUMPTIONS, 미검증 상태 확인 |
| 8. 문서 | docs/interfaces/hbs_doc.md 새 12절, docs/interfaces/hbs_project.md 새 18절. 앞 절의 바이트는 유지 |
| 9. 검증 | 아래 최종 gate 출력과 시험 수·시간 |
| r2 추가: 기존 조회와 동일 | indexed_matches_original_for_small_structured_and_broken_inputs, indexed_matches_original_for_arbitrary_utf8: 각각 고정 seed 256사례. partial_identities_and_unreadable_names_merge_in_file_order, repeated_ambiguous_queries_share_candidates_without_materializing |

추가로 capability_selects_one_route_and_header_per_place는 Results/Inspect의 판정 분리와 기대 헤더가 같은 판정에서 나온다는 것을 검증한다. p4_keeps_unreadable_source_identity_separate_from_line_accuracy는 줄 번호로 정확한 경우에도 깨진 원본 셀의 식별 값을 일치로 만들지 않음을 검증한다.

## 설계 결정과 이유

1. 기존 Document::lookup과 새 색인은 참조 필드 읽기 함수를 공유한다. 번호나 둘레 공백 규칙을 모델에 복제하지 않았다. 기존 단일 조회는 그대로 전체 순회하며, 여러 참조를 처리하는 새 표면만 색인을 쓴다.
2. 색인은 슬롯·ASCII 이름별 행 목록과 세 가지 부분 번호 목록을 원본에서 한 번 준비한다. 부분 번호 목록은 명령 참조 유무의 두 사유 목록을 보관한다. 참조마다 최대 네 개의 공유 목록을 연결하고, 후보 전체의 파일 순서 병합은 열거할 때 수행한다. 모호·미확정 목록을 매 결과마다 복사하지 않는다.
3. 표준 HashMap의 기대·상각 비용으로 준비는 원본 바이트에 선형이고 조회 합계는 참조 바이트에 선형이다. 모든 후보를 실제 열거하거나 materialize하는 비용은 출력량에 비례한다. N*M개 후보를 표시하는 경우의 출력 비용을 입력 선형이라고 주장하지 않는다. 해시 충돌의 엄격한 최악 선형 보장도 주장하지 않는다.
4. ResultLinks/InspectionLinks는 각각 원래 입력, 새 해석 결과, 연결 경로와 이유, 독립 원본문서, 근거를 함께 보관한다. P4 실패에서 조회 색인을 만들지 않는다. 해시·SourceLine 누락과 오류를 결과 순서·기존 line·TC/Sequence로 보충하지 않는다.
5. P4의 원본 식별 셀도 준비 때 한 번 읽어 공유한다. 열 수가 깨진 넓은 원본 행을 여러 결과가 가리켜도 전체 셀 목록을 참조마다 재순회하지 않는다. Data 행의 위치 정확성과 식별 글자의 어긋남/판독 불가를 분리한다.
6. 현재 문서 비교는 전체 바이트 비교 한 번이다. 동일할 때만 같은 물리 줄에서 현재 문서의 RowId를 가져온다. 다른 문서의 ID를 비교하지 않으며 기존 revision freshness나 공유 선택 모델을 바꾸지 않는다.
7. API 진입점은 GPUI BackgroundExecutor에 계산을 보낸다. 파일 IO나 연동 호출은 없고 반환된 Task의 결과 게시·선택 연결은 호출자가 맡는다.

## gate 출력

실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T098-rowlink\brief-v2.md`.

최종 gate PASS, 종료 코드 0. 전체 시험 1,196개 통과, 실패·무시 0개. 추가한 시험 함수는 21개(조회 색인 4개, 행 연결 17개)이며 속성 시험 두 개는 각각 256사례다. libtest가 출력한 각 시험 묶음 시간 합계 241.57초(묶음 간 준비·컴파일 시간 제외), 최종 gate 전체 시간 394.95초다.

개발 중 선별 실행은 색인 4개/0.27초, 당시 행 연결 16개/0.01초였다. 마지막으로 추가한 1개를 포함한 행 연결 17개는 최종 전체 gate에서 모두 통과했다. 초기 gate도 PASS/513.77초였으나 비용 보완 전 검사 단계가 포함되어 최종 근거로 사용하지 않았다. 위 394.95초 실행은 최종 소스 전체를 다시 검사한 결과다.

마지막 요약부 원문(최종 gate 실패 부분 없음):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-9a9b1af9793a4d9a9ed33fedbbc61e30.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 접점 1 추가: Document::lookup_index, RowLookupIndex::lookup, IndexedRowLookup/IndexedLookupError/IndexedUnresolved. 기존 DTO로의 명시적 materialize 제공. 문서 12절.
- 접점 2 추가: rowlink::link_results/ResultLinkRequest/ResultLinks, link_inspection/InspectionLinkRequest/InspectionLinks, LinkSource/RowLink/LinkRoute/HashStatus와 이유·근거 타입. 문서 18절.
- 소비자 fixture: crates/hbs_project/fixtures/rowlink.rs. 모두 손으로 정한 가짜 데이터이며 SOURCE/RESULT/LOCATED_RESULT/CAPABILITIES와 독립 계산한 SOURCE_HASH를 제공한다. 단위 시험에서 이 파일을 포함하여 공개 백그라운드 진입점에 전달한다.
- 리뷰·병합 전에는 제안 접점이다. 기존 확정 접점을 삭제하거나 시그니처를 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

커밋 명령 실행 중 Git이 `Auto packing the repository in background for optimum performance.` 안내를 출력했다. 별도의 git gc/prune 명령을 직접 실행하지 않았으며, 자동 packing의 완료 상태는 확인하지 않았다. 공유 Git 설정·다른 worktree·main에 추가 개입하지 않았다. 커밋 성공과 작업 트리 깨끗함은 확인했다. AGENTS.md의 gc 금지와 관련된 관찰로 남긴다.

기능 범위의 차이는 없다. brief-v2.md의 남아 있는 v1 범위 밖/보고 문구보다 fix-r2.md의 명시적인 hbs_doc 허용과 report-r2·brief-v2 gate 지시를 적용했다. rebase하지 않았고 r1 빈 커밋에 이어 커밋했다.

범위 밖인 RESULT 취득, 검사 호출·보관 서비스, 화면·선택 이동, 진행/P1 연결, 형식 원천 줄 연결은 추가하지 않았다. 실제 hilbench·장비 확인도 하지 않았다. 화면이 없는 모델 작업이므로 별도의 사용자 화면 확인은 필요하지 않다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 sha2 =0.10.9 기본 기능을 hbs_project 일반 의존에 한 줄 추가했다. Cargo.lock은 hbs_project 의존 목록의 sha2 한 줄만 바뀌었으며 패키지가 추가되지 않았다. sha2는 MIT OR Apache-2.0이며 최종 gate의 cargo-deny로 확인했다. hbs_doc의 일반 의존은 계속 0개다. 외부 구현 코드는 가져오지 않았다.

SHA-256 abc 기대값은 [NIST NSRL Test Data](https://www.nist.gov/itl/ai/ai-standards-and-guidelines-group/nsrl-test-data)의 공개 벡터(FIPS 180-2 B.1)에서 확인했다. 작은 고정 TC·BOM/CRLF·열린 인용·넓은 깨진 행의 해시는 별개인 .NET System.Security.Cryptography.SHA256으로 계산하고 상수로 기록했다. 그 독립 계산기도 abc 공개 벡터에 맞음을 확인했다. 제품 sha2 출력에서 기대값을 복사하지 않았다.

## "연동 미검증"으로 둔 가정

HC-123(문서 05 §5), RESULT 읽기의 HC-175·225 및 T092 근거, P4 HC-181·236·237·240, 원본 CSV 읽기의 HC-146·147·186, ROW_LOOKUP_ASSUMPTIONS(HC-146·147·149·188·191)를 해당 경로의 근거로 유지했다. 실행 귀속의 한계는 HC-122·177과 별도 notice로 드러낸다. 상태는 DocumentedUnverified/AssumedUnverified/ProposedUnverified뿐이고 Confirmed는 없다.

P4 지원·필드 의미, 여러 줄 셀·Batch/include/FUNC의 식별 의미, RESULT의 실행 귀속과 동일 실행 파일 여부는 확인하지 않았다. 새 hilbench 가정 대장 항목 제안은 없다.

## 매니저에게 요청

추가 범위·의존 요청 없음. 접점 1·2의 추가 제안을 reviewer-hbstudio-2의 전체 리뷰로 검토하면 된다. 의존 대장의 sha2 행에 남은 "미도입" 표시는 이번 수정 가능 경로 밖이므로 병합 때 매니저가 정리해 달라.

## 사용자 지시

> [dev-a] T098 r2: D:\hbstudio-wt\coord\tasks\T098-rowlink\fix-r2.md를 읽고 수행

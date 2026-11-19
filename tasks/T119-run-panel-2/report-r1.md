# T119 r1 보고
- Instruction-Rev: 13
- task: T119-run-panel-2 | round: 1 | status: done
- branch: task/T119-run-panel-2 | commit: 8d012a63972e74102ee2fa14cfd0e9587734e7ca | gate: PASS

## 변경 요약

선택 기록 아래에 Job → Summary → Result → Timing → Evidence 가상 목록과 단계 이동 단추를 추가했다. RESULT 고르기·다시 읽기·다시 잇기, 원문/셀/문제 상세, 실행 당시 행/모호 후보, 현재 문서 공유 선택, 이유와 요청 상태를 표시한다. 모델·공유 fixture·접점 문서·실행 파일은 바꾸지 않았다.

기존 T115 시험 13개의 뜻과 단정을 유지했다. 시작·취소·해소 제출 안내의 정확한 문자열과 머리 안내의 실제 레이아웃 관찰을 추가해 F1/F2를 닫았다. 결과 소비자 시험 14개와 내장 패널 시험 1개를 추가했다. 견본 메뉴는 기존 14개에서 20개로 늘렸고 결과 파일, 문서 편집/파일 삭제 조작, 공유 선택 표시를 추가했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 경계 | gate paths/dependencies, git diff --check. 제품 src(시험 제외)에서 hbs_rpc/hbs_hilbench/Debug 서식/파일 IO 검색 결과 없음. 변경은 hbs_view_run 및 lock의 해당 항목뿐 |
| 2 다섯 단계 | stages_reasons_original_evidence_and_association_are_painted_in_model_order: 단계와 모든 준비 값/이유를 순서대로 실제 paint 관찰과 대조. active 기록에서 RESULT 선택. 연관 안내 paint가 없으면 실패 |
| 3 고르기 | picker_cancel_single_exact_path_missing_file_and_disconnected_read, picker_retains_record_and_rejects_replaced_project_and_forgotten_record: 시험 대화상자의 옵션·취소·한글/공백 경로·파일 오류·프로젝트 교체·해소·요청 수 |
| 4 명시 동작 | reread_is_explicit_relink_retains_deleted_file_bytes_and_job_updates_reuse_rows, restored_unconnected_results_and_non_data_shapes_remain_inspectable, unchosen_and_failed_file_actions_have_model_availability_in_the_view: 원문/Arc 유지, 파일 삭제 뒤 재잇기, 복원/연결 없음, 즉시 거절 |
| 5 대기/거절 | waiting_superseded_late_missing_and_immediate_rejections_keep_descriptions: hold_run_queue, 밀림, 앞 결과의 뒤 선택 덮어쓰기 방지, 해소 뒤 늦은 거절, 기록/동작/description paint. overlapping_requests_require_relink_before_current_selection: 겹친 요청 뒤 공유 선택 차단과 재잇기 후 재개 |
| 6 행/증거 | all_lookup_outcomes_original_cells_candidates_and_shared_selection: 네 연결, FAKE_OK, 후보 순서/명시 선택, 원문/셀/슬롯 선택. edit_reload_other_document_missing_document_and_unknown_origin_block_selection 및 reload_never_reuses_matching_row_numbers_and_pending_edits_keep_old_source: 편집/재로드/다른 문서/문서 부재/외부 요청/대기 중 편집 차단과 실행 당시 원문 유지 |
| 7 비용 | ten_thousand_parts_are_virtual_and_keep_the_model_arc: 1만 줄에서 생성 행 <20, paint 행 ≤9, 가짜 1시간 뒤 paint/원격 요청 불변. job 게시 뒤 모델 줄 Arc 재사용 시험 |
| 8 키보드 | tab_enter_space_reach_actions_parts_candidates_and_current_selection, embedded_result_actions_are_reachable_in_a_short_panel. 기존 T115 Tab 시험 유지. 앱 바인딩 추가 없음 |
| 9 기존 동작 | T115 13개 시험 유지. stale_button_token_does_not_send_to_new_snapshot_or_project: 옛 결과 단추 토큰 거부. 기존 시험의 좌표·개수 단정은 변경하지 않음 |
| 10 F1/F2 | empty_defaults_and_only_enter_confirmed_values_are_sent_once, cancellation_is_single_request_and_acceptance_is_not_terminal, stop_resume_and_confirmed_forget_are_local_and_keyboard_reachable에서 ‘조작 제출됨(완료를 뜻하지 않음)’ 단정. lost_start_retains_unknown_and_notices_without_resending에서 머리 안내 debug_bounds의 실제 너비/높이 단정 |
| 11 견본 | every_menu_scene_uses_the_model_and_restored_scene_reads_saved_intent 및 기존 손작성 응답 동등성 시험. 메뉴 수 단정만 14→20으로 갱신(여섯 결과 장면 추가) |
| 12 수동 확인 | README에 실제 대화상자·긴 줄/툴팁·후보·재읽기/재잇기·DPI/좁은 패널 10분 점검표. 사용자 확인 필요 |
| 13 보고 | 이 보고서, 아래 최종 gate 출력과 커밋 |

## 설계 결정과 이유

결과를 별도 자식 엔터티로 두어 T115 실행 조작과 결과 탐색의 포커스·스크롤을 분리했다. 단계/RESULT 목록, 선택 줄 상세, 후보/슬롯 행, 이유, 요청 목록은 각각 가상 목록이다. 단계 이동과 이전/다음 줄·후보 단추로 Tab·Enter·Space만으로 탐색한다. 실행 패널 안의 자식 포커스에 맞춰 바깥 스크롤도 이동한다.

작은 단계 메타데이터는 백그라운드에서 준비한다. 대량 RESULT 줄은 모델의 SelectedResultText Arc를 그대로 보관하고 보이는 행만 빌린다. 후보 RowId 배열도 Arc를 공유하며 원문은 links.source.row에서 읽는다. 선택한 후보/슬롯 행의 물리 번호와 원문은 별도 줄에 표시한다. 문서가 없어도 보관 원문을 유지한다. render에서 IO·정렬·전체 줄 복제·서식 조립을 하지 않는다. 타이머와 폴링을 추가하지 않았다.

| 화면 문구 | 근거/원천 |
|---|---|
| 다섯 단계의 상태·원문·한계·계약 | 접점 2 §20.6, RunResult.text.stages() |
| 연관 안내·고른 경로·파일 상태 | SelectedResultText와 result_status. 연관 안내는 단계 목록 밖에도 표시 |
| 이유 | text.reasons의 source_text/description, 원래 순서와 중복 유지 |
| 네 연결 | 지시서 결정 6: 정확 / 모호(후보 목록) / 슬롯까지 / 없음. 모델의 기존 네 이름은 표시하지 않음 |
| 불완전/P4/잇지 않은 이유 | 부분 관찰을 선택으로 쓰지 않음. P4와 잇지 않은 줄의 추가 설명은 LineText.link 원문 |
| 세 단추와 요청 상태 | 접점 2 §22.7: ResultAvailability/ResultRejection.description, operations의 id/action/description |
| 응답/파일 증거 | EvidenceText와 보관 응답 원문, SUMMARY files 이름·존재·원문, 획득 불가 문구 |

공유 선택은 요청 호출과 같은 시점의 RevisionStamp를 보관하고, 요청 반영 게시와 새로운 선택 Arc를 확인한 뒤에만 그 Arc에 연결한다. 요청 완료 Task와 준비 스냅샷의 게시 시차를 고려해 새 Applied 조작을 확인한다. 대기 요청이 겹쳐 스냅샷 소유를 확정하지 못하면 현재 선택을 보수적으로 막고 명시적인 재잇기로 다시 확보한다. 현재 보이는 문서가 같은 문서·Editor·revision이고 SameBytes/current_row(슬롯은 SlotKey)가 있을 때만 SelectionModel에 현재 stamp/document를 넘긴다. 문서 편집·재로드·프로젝트 교체·외부 결과 교체로 이전 연결을 재사용하지 않는다. 모호는 사용자가 후보를 고르기 전까지 현재 선택이 없다.

파일 대화상자는 파일 하나/폴더 불가/다중 불가이며 초기 폴더나 이름을 주지 않는다. 열린 동안 추가 대화상자를 막는다. 취소는 무요청, 오류는 원인 표시, 경로는 받은 그대로 원래 기록으로 한 번 전달한다. 프로젝트 세대가 다르면 제출하지 않고, 해소된 기록은 모델의 즉시 거절을 표시한다. 파일 읽기 실패는 요청 오류로 바꾸지 않는다.

## gate 출력

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-60932d0912bd4e39b29c0a289a4df4e1.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

```text
hbs_view_run:
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.84s

example run:
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.12s

gate elapsed: 140.58 seconds
```

첫 전체 시험에서 실행 패널은 25/26 통과였다. 단일 파일 대화상자에 두 경로를 주입한 시험이 GPUI 시험 플랫폼에서 거부되어 실패했다. 실제로 불가능한 주입을 제거했고, 단일 파일 옵션 단정과 취소/실제 경로/거절 시험은 유지했다. 당시 마지막 실패 출력:

```text
test result: FAILED. 25 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.05s
error: test failed, to rerun pass `-p hbs_view_run --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

공개 생성 함수 `hbs_view_run::create(workspace, control, appearance, window, cx)`는 그대로다. 접점 변경/새 공유 fixture는 없다. 기존 hbs_project fixtures/run_control.rs와 results.rs를 경로 참조로 소비하며 원본을 바꾸지 않았다. 조립 5차가 실행 조작 서비스를 생성·보관하고 실행 패널을 하단에 등록해야 한다. 키트의 기존 텍스트 입력 키맵 설치 의무도 그대로다.

## 지시서와 다른 점, 남은 것

P4 견본은 추가하지 않았다. 현재 RunService RESULT 경로는 availability=None으로 잇고 공개 Backend로 P4를 활성화할 수 없다(접점 2 §20.4). SourceLine 분기의 표시와 행 선택은 구현했다. 읽는 중 장면은 1만 줄 가짜 파일을 실제로 읽는 일시 상태이며 지속 시간을 인위적으로 고정하지 않는다.

실제 창/대화상자/데스크톱 입력/스크린샷/창 상태 읽기는 사용하지 않았고 견본을 실행하지 않았다. 눈으로 보는 배치·DPI·툴팁·실제 경로 대화상자는 사용자 확인 필요다. 실행 파일 등록 후 점검은 조립 5차 이후다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 `hbs_doc.workspace = true`를 일반 의존에 추가했다. Cargo.lock은 hbs_view_run 항목의 hbs_doc 한 줄만 추가했다. 새 외부 패키지/설정은 없다. 외부 코드를 가져오지 않았다. 기존 저장소 위젯/시험 fixture/견본 패턴과 승인된 GPUI(Apache-2.0) 공개 API를 사용했다.

## "연동 미검증"으로 둔 가정

추가 가정 제안 없음. HC-122·177의 사용자 선택 연관 안내, HC-236~240의 해시/실행 검증 한계를 모델 문구대로 유지한다. Result·Details·ReasonCode·passed를 종합 판정이나 색·아이콘으로 해석하지 않는다(문서 05 §4~§7). 타이밍·외부 증거 획득 불가는 준비 문구 그대로다. 기존 연동 미검증/MCP mock 안내를 유지한다(문서 04 §5).

## 매니저에게 요청

접점·의존 추가 요청 없음. 조립 5차에서 패널 등록/서비스 보관을 이어가고, README의 수동 점검표는 사용자 확인으로 수행해 주기 바란다.

## 사용자 지시

> [dev-b] T119 r1: D:\hbstudio-wt\coord\tasks\T119-run-panel-2\brief.md를 읽고 수행

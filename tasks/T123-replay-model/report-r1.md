# T123 r1 보고
- Instruction-Rev: 13
- task: T123-replay-model | round: 1 | status: done
- branch: task/T123-replay-model | commit: fc2ee78eab42cc750b221fae663978ee07079eb5 | gate: PASS

> r2 수정 전달에 따라 아래 접점 참조 번호만 현재의 24절로 갱신했다. r1 커밋 당시에는 23절이었으며, r1 커밋·검증 기록은 그대로 보존한다.

## 변경 요약

- Project가 소유하는 ReplayModel과 Workspace → Project → replay 경로를 추가했다. 문서 게시·catalog 교체·닫기를 동기로 연결하며 기존 Project::new 서명, 선택·실행 모델·뷰는 바꾸지 않았다.
- 현재 파생 계획을 사용자 동작으로만 시작한다. 계획 복제·색인·행/gap/슬롯 설명·최초 스냅샷·breakpoint 해소는 백그라운드에서 준비한다.
- 프로젝트마다 한 재생 세션과 문서마다의 메모리 breakpoint 집합을 갖는다. 같은 Editor에서 편집·undo·redo를 따라가며 재읽기 때 새 계보로 옮기지 않는다.
- 전체 stamp와 공급 catalog 세대로 즉시 낡음을 판정한다. 위치는 남기고 진행은 거절하며 stop은 허용한다.
- 공유 DebugLocation과 준비된 사람 문구, 11개 공개 소비자 시험·6개 크레이트 안 시험, 공유 fixture와 접점 2의 새 24절을 추가했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 경계 | gate의 brief 경로 검사와 diff. lib.rs는 모듈 선언 한 줄, service.rs는 엔터티 소유·전달·문서 게시/닫기 연결만. 기존 문서 바이트를 prefix로 보존하고 24절만 추가했다. 매니페스트·lock·뷰·순수 계층 변경 없음. 소비자 시험/fixture의 금지 이름·Debug 포맷 검색 결과 없음. |
| 2 닿는 길·선택 분리 | two_observers_share_steps_breakpoints_and_leave_selection_unchanged. Workspace에서 같은 엔터티에 닿고 두 observe가 같은 stamp·위치·breakpoint를 읽는다. 공유 선택은 불변이다. debug_location과 snapshot의 위치 동일성도 검증한다. |
| 3 시작 | first_document_publication_refuses_start_before_plan_is_ready, workspace_start_refusals_have_distinct_human_reasons: 프로젝트/문서 없음, 형식, NoPlan, 갱신 중을 실제 상태로 만든다. malformed_plan_causes_are_owned_and_have_distinct_messages는 중복 행 Plan으로 제품 준비 함수를 거절시키고 InvalidPlan 여덟 원인의 문구를 확인한다. empty_and_unplaced_documents_start_at_plan_end_with_reasons 및 input_change_during_background_start_is_sticky. |
| 4 조작·출처·미확정 | two_observers_share_steps_breakpoints_and_leave_selection_unchanged, all_step_variants_follow_boundaries_commands_and_slot_ends. 손으로 정한 기대값 옆에 문서 03 §1 L8~L9와 ux §7 근거를 뒀다. coarse_breakpoints_stop_together_and_skips_keep_original_reasons는 같은 경계의 hit 두 행, 미확정 슬롯과 원래 Issue를 확인한다. model_labels_describe_plan_order_without_result_or_clock_terms. |
| 5 breakpoint | breakpoint_ids_follow_edit_undo_redo_but_not_reload, coarse_breakpoints_stop_together_and_skips_keep_original_reasons: 다섯 해소 갈래, 거친 해소 이유, 현재/옛 stamp, 삽입·삭제·undo·redo·reload. pending_toggles_keep_their_lineage_across_reload_and_close는 준비 중 토글도 원래 계보에만 남는지 확인한다. |
| 6 낡음 | edits_stale_immediately_and_undo_does_not_revive_or_move_selection은 DocumentEvent에서 파생 갱신 중인 그 게시에 낡음이 이미 보이는지 확인한다. r0_reload_catalog_generation_and_close_each_stale_without_restarting은 동일 바이트 r0 재읽기, 같은/다른 catalog Arc, 원래 Arc로 복귀, 닫기와 stop을 확인한다. |
| 7 프로젝트 교체 | changing_visible_document_retains_session_but_project_replacement_is_isolated, late_start_cannot_publish_after_project_replacement_even_if_old_project_returns. 보이는 문서 변경은 유지하고 프로젝트 교체는 격리한다. 시작 중 A→B→A도 늦은 게시를 폐기한다. |
| 8 비용·유휴 | ten_thousand_rows_reuse_prepared_data_and_idle_has_no_publications. 1만 행에서 여러 조작·breakpoint 변경 뒤 data·rows·관측 목록의 Arc 동일성, 가짜 시각 진행 후 게시 수 불변. prepare.rs의 준비는 background_executor 한 번이며 매 조작은 큰 목록을 복사하지 않는다. |
| 9 문서·보고 | docs/interfaces/hbs_project.md 24절, 이 보고서, 최종 gate 결과. |

## 검증 수와 시간

- 추가 시험 17개 통과: 공개 소비자 시험 11개(최종 gate에서 0.30초), 크레이트 안 시험 6개(hbs_project 단위 시험 275개 묶음, 5.55초에 포함). 6개의 개별 시간은 최종 gate에서 따로 측정하지 않았다.
- 최종 cargo test 결과 합산: 1,602 passed / 0 failed / 0 ignored. 기존 hbs_project와 hbs_debug 시험도 의미 변경 없이 통과했다.
- 최종 gate: 312.38초, PASS. 최초 gate는 449.19초 PASS였으며, 초기 게시의 백그라운드 준비와 공유 DebugLocation 보완 뒤 전체 gate를 다시 수행했다.
- 최종 gate 이후 제품·시험·접점 문서 변경 없이 같은 트리를 커밋했다.

## 설계 결정과 이유

### 엔터티와 게시

ReplayModel은 Project 하나가 소유한다. OpenDocument가 같은 엔터티를 받아 문서 게시와 catalog 입력 교체에서 observe_document를 부른다. Project::close는 집합을 해제하고 세션에 닫힘을 알린다. 뷰나 다른 서비스의 동작 변경 없이 입력이 바뀐 시점에 반영하기 위한 연결이다.

ReplaySnapshot은 시작 stamp·catalog 세대, 상태·낡은 이유, Position, 조작 가능 여부, 마지막 결과, 세션 breakpoint 해소와 Arc<ReplayData>를 갖는다. 큰 원문/행 설명/관측/이유 목록은 한 번 준비해 공유한다. 현재 위치 조회의 행·슬롯 검색은 HashMap이다. 최초 스냅샷과 해소 목록도 백그라운드에서 만든다. 준비 중 실제 토글이 있었을 때만 게시 직전 그 집합을 다시 해소한다.

새 시작은 앞 재생을 놓는다. 요청 토큰과 Workspace 프로젝트 세대를 함께 검사하므로 이전 준비가 새 세션이나 새 프로젝트에 게시되지 않는다. 문서가 바뀌어도 자동 재시작하지 않는다. 시작 가능 여부 갱신에는 Workspace와 보이는 문서의 DerivedModel을 관찰하고, 세션과 breakpoint는 ReplayModel을 관찰한다. start_error는 마지막 요청 오류이며 현재 가능 여부와 구별한다.

### 화면의 갈래와 문구

근거: ux §3·§7, hbs_debug.md §4~§6. 화면은 replay의 갈래와 순수 키를 사용하고 hbs_debug의 빌린 DTO나 Debug 문자열을 해석하지 않는다.

| 갈래 | 사람 문구/자료 |
|---|---|
| 출처·방식·단위 | 계획 / 계획 재생 / 명령 |
| Location | 슬롯 경계 / 명령 / 슬롯 끝 / 계획 끝, TC#·Sequence, 원문 행, 관측 목록 |
| RowKind | 걸음 / 관측 / 분류 미확정 / 순서 미확정 / 미배치 |
| StaleReason | 낡음: revision 변경 / 다시 읽기의 계보 변경 / 공급 지식 변경 / 문서 닫힘 |
| StartErrorKind | 사용 불가: 열린 프로젝트 없음 / 보이는 문서 없음 / 형식 문서 미지원 / 게시된 계획 없음 / 현재 계획 갱신 중 / 계획 구조 오류. 구조 원인은 별도 typed kind·행/슬롯·문구로 제공 |
| UnavailableKind | 세션 없음 / 시작 중 / 멈출 대상 없음 / 끝낸 세션 / 낡음 / 걸을 슬롯 없음 / 계획 끝 / 슬롯 순서 미확정. 원래 gaps·issues를 공유 |
| BreakpointKind | 명령에 해소 / 관측이라 더 거친 경계 / 순서 미확정이라 더 거친 경계 / 미배치로 해소 안 됨 / 계획에 없어 해소 안 됨 |
| IssueDetail | 원래 Issue·원인 행과 준비한 사람 문구. 원문 토큰은 ReplayRow.raw와 original에 보존 |

걸음은 순서이며 슬롯 끝을 관측 창의 끝으로 해석하지 않는다. 미배치가 있는 계획 끝의 불완전함을 유지한다(문서 03 §1·§3~§6). 새로운 실행 의미를 계산하지 않고 hbs_debug 결과를 옮긴다.

### 낡음과 breakpoint 계보

RevisionStamp 전체와 DerivedModel의 CatalogGeneration을 비교한다. hbs_debug::observe_inputs의 revision 숫자 비교를 모델의 판정으로 사용하지 않는다. 실제 문서 게시마다 동기로 비교하므로 새 계산을 기다리지 않고, 이미 낡아진 상태는 되살리지 않는다. 닫힘은 별도 이유로 드러낸다.

문서 저장소는 현재 stamp와 그 Editor의 행 ID 집합이다. 같은 계보의 삭제된 ID도 보존한다. 재읽기 때는 새 집합을 비우고 이전 stamp·개수·연결하지 않았다는 문구를 남긴다. 과거 세션의 계획·해소는 과거 stamp에 묶인 상태로 남으며 새 계보의 토글을 받지 않는다. 닫으면 문서 저장소를 제거하고, 외부에서 계속 가진 닫힌 OpenDocument의 게시로 다시 생기지 않는다.

### 후속 소비자와 live 확장

- DBG-1b: starting/start_error, snapshot.operations, last_operation, data.gaps/rows, breakpoint 해소와 각 message/label.
- DBG-1c: 같은 엔터티의 debug_location(), DebugOrigin의 stamp·낡은 이유, can_highlight(current_stamp), 문서별 breakpoints의 stamp·rows. 선택을 변경하지 않는다.
- DBG-2: DebugLocation/DebugOrigin/Location은 기존 소비자가 non_exhaustive로 읽는 공통 표면이다. 실제 live를 더할 때 별도 origin에 실행 복사본/job 정체성을 둘 수 있어 가짜 문서 stamp가 필요 없다. 현재는 실제 사용하는 PlanReplay origin만 있다. 문서별 breakpoint의 stamp와 rows를 화면 밖 모델이 읽을 수 있다. live 시작·교체에 연결하지는 않았다.

## gate 출력

최종 실행의 마지막 요약부를 그대로 옮긴다. 실패 부분은 없다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-3fddd174a4514e8198267b1bd9e0888b.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

접점 2의 새 24절 제안. 공유 fixture: crates/hbs_project/fixtures/replay.rs. 접점 8의 기존 FAKE 문서·catalog를 포함하고, 공개 Workspace/Project/ReplayModel 호출만 사용하는 Harness를 제공한다. 소비자 시험은 crates/hbs_project/tests/replay_consumer.rs다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. 초기 실패 시험의 가짜 fixture 폴더 10개(target/FAKE-T123-8384-0~9)는 남아 있다. 자기 생성물만 정리하도록 경로를 확인한 PowerShell 삭제가 도구의 자동 승인 검토에서 `blocked by policy`로 거절되었으며 상세 사유는 없었다. 우회하거나 재시도하지 않았다. TS-12가 허용한 실패 자료로 두며 커밋 대상이 아니다.

뷰, 키 등록, .hbtc 계획 재생, live 연결, breakpoint 영속화는 지시서대로 범위 밖이다. 화면 확인을 요구하는 작업은 하지 않았다. 실제 입력/화면 검증은 후속 뷰·조립 작업의 사용자 확인 대상이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·manifest·lock 변경 없음. 외부 소스를 복사하지 않았다. 기존 저장소의 접점과 GPUI 사용 패턴을 사용하고 hbs_debug의 기존 공유 FAKE fixture를 재사용했다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 실제 hilbench·HW 연동을 검증하지 않았다. 계획의 Wait 배치 등 기존 접점의 가정(HC-153 등)은 순수 세션의 기존 의미 그대로이며, 이 작업은 이를 실제 실행 사실로 확정하지 않는다.

## 매니저에게 요청

접점 2의 새 24절과 fixture 리뷰·확정. T121과 병합 시 예정된 절 번호/모듈 선언 정리가 필요하면 수정 전달의 rebase 회차를 따른다. 새 의존성이나 범위 밖 접점 변경 요청은 없다.

## 사용자 지시

> [dev-a] T123 r1: D:\hbstudio-wt\coord\tasks\T123-replay-model\brief.md를 읽고 수행


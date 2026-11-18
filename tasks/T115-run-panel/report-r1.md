# T115 r1 보고
- Instruction-Rev: 13
- task: T115-run-panel | round: 1 | status: done
- branch: task/T115-run-panel | commit: 78481db1553802d424c458b2a9dc2a631e229bce | gate: PASS

## 변경 요약

새 hbs_view_run 패키지에 M6-1 실행 패널을 추가했다. 현재 보이는 저장 CSV의 mock 실행, Enter로 확정하는 선택 입력 셋, 실행 기록의 가상 목록과 선택 기록의 상세, 취소 한 번, 관찰 멈춤, 해소 확인, 보관 job 다시 관찰을 제공한다. 두 안내는 패널 머리에 항상 표시한다.

모델·다른 뷰·실행 파일·키트·셸·접점 문서를 변경하지 않았다. 수정은 새 패키지의 8개 파일과 루트 members/lock, 총 10개 파일이다. 기준 커밋은 지시서의 298fc41090bcfd9f28e0ca3d4b52f8105cd19e23이다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 경계 | gate paths/dependencies, staged diff 검사. 새 패키지 소스의 금지된 IO 크레이트 두 이름과 Debug 표시 패턴 검색 0건. 외부 패키지 추가 없음. |
| 2 시작 | every_start_rejection_keeps_model_description_and_connection_guidance: 11개 시작 거절 갈래의 비활성·모델 문구·연결 안내를 검증하고, 문서 없음·연결 없음·형식 문서에서는 실제 키 입력으로 시작 0회 확인. empty_defaults_and_only_enter_confirmed_values_are_sent_once: 초기 None 셋, 한글 경로, 확정 전후 값 분리, 공백 보존, 빈 글 확정/확정 지우기, Peer 시작 정확히 1회. explicit_refresh_detects_external_change_and_failure_is_visible: 명시적 재확인·거절·실패 문구. 견본의 Unsaved 장면도 실제 모델의 거절을 확인. |
| 3 기록 | lost_start_retains_unknown_and_notices_without_resending, cancellation_is_single_request_and_acceptance_is_not_terminal, numeric_hundred_remains_raw_while_reporting_is_still_watching, summary_wait_missing_rejected_and_unknown_use_model_text. busy·시작 불명·active·terminal·찾지 못함·관찰 멈춤·취소 큐/대기/수락/불명과 요약 문구를 검증. 1e2/100/reporting/01/002 및 None을 보존. 요약 enum 8갈래의 문구 직접 전달도 단정. |
| 4 동작 | stop_resume_and_confirmed_forget_are_local_and_keyboard_reachable, cancellation_is_single_request_and_acceptance_is_not_terminal, restored_record_requires_connection_then_resumes_exact_job_without_connecting. 취소 중복 비활성·수락 후 Watching·terminal cancelled 별도 관측, 원격 취소 없는 멈춤/해소, 연결 전 재관찰 비활성·연결 후 정확한 job 재조회·연결 수 불변. obsolete_project_controls_cannot_act_on_reused_local_record_ids는 프로젝트 교체 직후 옛 조작을 차단하고 기록이 남음을 확인. |
| 5 조작 대기 | pending_query_exposes_queued_cancel_and_unknown_without_retry: hold한 조회 Waiting, 뒤 취소 Queued, 응답 해제 후 취소 1회와 불명. 관찰 멈춤 뒤 가짜 시각 3600초에 요청 수와 패널 render 수 불변. 다른 시험에서 active 예약 있음·terminal/멈춤 예약 없음을 확인. |
| 6 안내 | lost_start_retains_unknown_and_notices_without_resending의 문구 단정, render의 고정 머리. 선택 기록에도 result_notice를 표시. |
| 7 비용 | ten_thousand_records_build_only_visible_rows_and_tab_visits_inputs: 실제 fixture 기록을 투영용으로 1만 개 확장한 목록의 중간 위치에서도 constructed < 15, painted <= 7. 전체 기록의 문구는 변경 때 백그라운드에서 준비. |
| 8 키보드 | 위 동작 시험의 Enter/Space, 입력·기록 동선의 Tab, narrow_panel_tabs_reveal_actions_and_forget_confirmation_without_native_input의 340×300 시험 플랫폼. 해소 확인과 시작 단추의 그려진 경계가 화면 안에 있음을 확인. 새 앱 바인딩 없음. |
| 9 견본 | examples/run.rs, examples/support/mod.rs. handwritten_payloads_match_the_shared_contract_fixture와 every_menu_scene_uses_the_model_and_restored_scene_reads_saved_intent. 메뉴 14개 장면이 실제 모델을 거치며 복원 장면은 가짜 보관 파일을 다시 읽음. test=true로 gate에서 컴파일·시험. |
| 10 사용자 점검 | 실제 창을 띄우지 않았다. 패키지 README 끝에 10분 점검표를 기록. 높은 DPI·외관·툴팁·IME의 실제 환경 확인은 사용자 확인 필요. 실행 파일 점검은 조립 4차 뒤. |
| 11 보고 | 이 보고서와 README에 생성 함수, 배치, 문구 표, 입력/해소 규칙, 차례, 후속 범위 및 검증 시간을 기록. |

시험 수와 시간:
- 새 패키지 시험 13개: 0.50초. 견본 시험 2개: 1.63초. 새 시험 합계 15개, 실패·ignore 없음.
- 최종 전체 gate: 143개 결과 묶음에서 1,506 passed, 0 failed, 0 ignored(0개 묶음과 doctest 포함).
- 최종 gate 129.0304709초(약 2분 9초). 직전 전체 gate도 PASS였고 222.838783초였다.
- 기존 실행 조작 소비자 17개와 연결 소비자 23개, 실행 모델 시험을 수정 없이 통과했다.

## 설계 결정과 이유

1. **배치**: 고정 머리(두 안내), 스크롤 본문(읽기 전용 대상 → 입력 셋 → 시작/재확인 → 조건/대기/오류 → 가상 기록 목록 → 선택 기록의 상세/조작). 낮은 패널에서도 Tab 포커스가 도달한 조작을 스크롤로 드러낸다. 목록은 최근 기록부터다. 기존 선택은 ID로 유지하고 처음에는 최신 기록을 선택한다. 이전/다음 기록 단추로 방향키 없이도 전체 목록을 순회한다.
2. **입력**: Enter로만 확정한다. 초기 셋 모두 None. 빈 글을 확정하면 경로·report 모두 None이고, 공백뿐인 글은 그대로 Some이다. trim·경로 정규화·파일 존재 확인을 하지 않는다. ‘확정 지우기’는 확정만 지우고 편집 글은 남긴다. 새 편집이 미확정이면 실행에 이전 확정 값만 쓴다는 안내를 표시한다. OS 경로 대화상자는 두지 않았다.
3. **해소**: ‘해소’ → 패널 안 ‘기록 지우기 확인’의 두 단계. ‘돌아가기’로 철회한다. 설명은 ‘기록에서 지움(원격 취소 아님)’이다. 선택·프로젝트가 바뀌면 확인을 해제한다.
4. **정직성**: 상태는 모델 문구로만 읽는다. 취소 수락·Started·passed·100/reporting·요약 수신을 종합 판정으로 바꾸지 않는다(문서 04 §5, 문서 05 §4). 진행 원문을 위치나 완료로 해석하지 않는다. 결과 내부와 Rejection.original을 가르거나 Debug로 표시하지 않는다.
5. **비용과 수명**: 서비스 observe로 문구 투영을 백그라운드에서 준비하고 Arc를 교체한다. render는 준비된 값과 보이는 행만 사용한다. 별도 시계·폴링·카운트다운이 없다. 모델 스냅샷과 프로젝트 세대가 달라진 옛 표시의 조작을 막는다. 숨어진 단추의 포커스는 남아 있는 단추로 돌린다.
6. **견본**: 공개 Backend와 손작성 MCP JSON을 사용한다. 프로젝트와 상태는 견본 실행 파일 옆의 새 fake-run-* 폴더 아래 별도 하위 폴더다. 실제 1초 조회는 메모리 상대에만 간다. 테스트는 가짜 시각이며 성공한 자기 폴더를 지운다. 복원은 별도 가짜 실행 모델이 기록을 저장하고 해제한 다음 연결 서비스가 그 보관 파일을 다시 여는 방식이다.

문구 표(근거: 접점 2 §22.2·22.5):

| 화면 | 사용하는 값 |
|---|---|
| 시작/기록 동작 불가 | Rejection.description. NotConnected/ConnectionBusy일 때만 상태 표시줄 연결 안내 추가 |
| 시작/job/관찰/조회/취소/요약 | start_text/job_text/observation_text/query_text/cancel_text/summary_text 그대로 |
| job status와 진행 넷 | 원문 문자열. None만 ‘제공 안 됨’ |
| 마지막 조회 경과 | last_query_elapsed의 게시 때 값, ms 단위. None은 ‘제공 안 됨’ |
| 조작 대기 | ActionProgress.description 그대로 |
| 다음 조회 | next_query_at 존재 여부로 ‘다음 조회 예약 있음/없음’ |
| 마지막 오류 | failure.description |
| 머리와 기록 안내 | integration_notice, result_notice |

## gate 출력

지정된 PowerShell gate, MSVC Rust 1.98.1, -j 2를 사용했다. 초기 gate는 불필요한 return에 대한 clippy 경고로 중단되어 수정했다. 이후 전체 gate가 통과했고, 마지막 표시 아이콘 위치 수정 뒤 아래 최종 gate를 다시 실행했다.

최종 시험 결과와 마지막 요약부 원문:
```text
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.63s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 24 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-23a4ab2546594ee58a26cbe45e7c065d.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T115 gate seconds: 129.0304709
```

## 접점

제안하거나 바꾼 모델 접점 없음.

공개 생성 함수:
```rust
hbs_view_run::create(
    workspace: Entity<Workspace>,
    control: Entity<RunControlService>,
    appearance: Entity<UiAppearance>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<RunPanel>
```

조립 4차는 같은 창의 Workspace/ConnectionService로 RunControlService를 하나 만들어 별도로 보관하고, 위 함수에 그 엔터티와 모양 객체를 넘겨 하단 패널로 등록한다. 앱 키맵 뒤에 키트 입력 키맵을 설치한다. 뷰는 서비스·연결을 만들지 않는다. for_fixture는 같은 경로에 가짜 자료 머리만 추가하는 견본 진입점이다.

소비자 시험은 기존 crates/hbs_project/fixtures/run_control.rs를 path 모듈로 사용한다. 공유 fixture와 모델 파일은 수정하지 않았다.

## 지시서와 다른 점, 남은 것

범위 변경 없음. 가상 목록과 선택 기록 상세를 나누는 배치, 빈 글=None, 두 단계 해소, 최근 기록 우선은 지시서가 위임한 설계 선택이다.

M6-2: 다섯 결과 단계, RESULT 선택·다시 읽기·다시 잇기, 결과 이유의 모델 문구, 실행 당시 행·증거 이동.
조립 4차: 실행 파일 등록과 실행 조작 서비스 보관·전달.

실제 견본 실행, 데스크톱 입력, 창 목록·스크린샷·화면 읽기를 하지 않았다. 새 시험과 견본은 메모리 상대만 사용했다. 전체 gate에 원래 있던 대역/가짜 서버 프로세스 시험은 변경 없이 실행했다. 실제 hilbench·실장비 연동은 검증하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 새 패키지 의존만 추가했다. 일반 의존 gpui/hbs_ui/hbs_project, dev 의존 gpui test-support/gpui_platform/futures =0.3.34(std, async-await, executor). Cargo.toml members 한 줄, Cargo.lock 새 hbs_view_run 항목만 변경했다. 새 외부 패키지는 없다.

외부 코드를 가져오지 않았다. 견본의 메모리 상대는 저장소 T111 fixture를 기반으로 작성했다. 위젯은 저장소 hbs_ui를 사용한다. ScrollHandle과 포커스 동작을 확인할 때 읽은 외부 소스는 승인된 GPUI(Apache-2.0)의 공개 API 구현뿐이다.

## "연동 미검증"으로 둔 가정

기존 HC-097·169·215~224와 접점 2 §22의 경계를 유지한다. 새 가정 제안 없음. 메모리 상대 통과는 실제 job 도구 동작의 검증이 아니다. 화면에 ‘연동 미검증’ 및 ‘MCP mock 결과(실장비 결과 아님)’을 유지한다.

## 매니저에게 요청

추가 의존성·범위·접점 변경 요청 없음. 조립 4차와 M6-2는 예정된 후속 작업이다. README의 실제 화면 점검표는 사용자 확인 필요다.

## 사용자 지시

> [dev-b] T115 r1: D:\hbstudio-wt\coord\tasks\T115-run-panel\brief.md를 읽고 수행


# T117 r1 보고
- Instruction-Rev: 13
- task: T117-assembly-4 | round: 1 | status: done
- branch: task/T117-assembly-4 | commit: d7b528ebe95b4908f22e2127fa13984a7852fd22 | gate: PASS

## 변경 요약

`hbstudio`의 보조 영역에 AI 대화를 등록하고, 문서 닫기 결정 뒤 대화 닫기·Ended 관찰·정리 결과 확인을 잇는다. 설정 Reload 뒤 기존 지식 공급·연결 서비스와 같은 Workspace·설정·SettingsLocations로 대화·실행 줄 서비스를 만든다. 실제 창이나 에이전트를 띄우지 않았다.

| id | 영역 | 제목 | 생성 함수 |
|---|---|---|---|
| explorer | 왼쪽 | 탐색 | hbs_view_explorer::create |
| source | 중앙 | 원문 | hbs_view_source::create |
| slot | 중앙 | 슬롯 | hbs_view_slot::create |
| diagram | 중앙 | 다이어그램 | hbs_view_diagram::create |
| command | 오른쪽 | 명령 설명 | hbs_view_command::create |
| problems | 아래 | 검사 | hbs_view_problems::create |
| conversation | 보조 | AI 대화 | hbs_view_conversation::create |

메뉴는 폴더 열기… / 파일 열기… / 종료, 상태 항목은 settings / knowledge / connection 그대로다. 실행 패널은 등록하지 않았다.

## 수용 기준별 근거

아래 새 시험은 `crates/hbstudio/src/conversation_tests.rs`에 있으며 기존 조립 시험의 시작 도우미를 거친다.

| 기준 | 근거 |
|---|---|
| 1 경계 | git diff와 gate paths. crates/hbstudio/** 및 Cargo.lock의 hbstudio 의존 목록 한 줄만 변경 |
| 2 등록·공유 | startup_registers_auxiliary_without_opening_querying_or_creating_agent_folders; registered_picker_opens_workspace_service_with_sibling_knowledge_executable; picker_observes_the_launch_service_retained_by_studio. Workspace가 반환한 서비스의 상태가 실제 패널 조작으로 바뀐다. Studio의 실행 줄 서비스만 refresh했을 때 패널이 Codex 전용 폴더의 오류·해소를 따라가므로 별도 서비스로 대체되면 실패한다 |
| 3 경로 | registered_picker_opens_workspace_service_with_sibling_knowledge_executable에서 실제 패널이 backend에 전달한 LaunchRequest 경로를 current_exe 부모와 비교. executable_resolution_preserves_cause_and_never_checks_sibling_existence는 OS 오류·부모 부재·없는 위치를 검사. 존재 확인·PATH·환경 변수·대체 경로 없음은 코드 확인 |
| 4 시작 | startup_registers_auxiliary_without_opening_querying_or_creating_agent_folders: 설정 없는 상태의 실제 등록·그리기, backend 열기 0회, 지식 조회 0회, local 폴더 부재. conversation_creation_rejection_is_startup_failure_with_original_cause: 생성 오류가 원인을 보존하며 창을 열지 않음 |
| 5 닫기 | native_and_menu_close_send_once_and_wait_for_ended_without_extra_confirmation; panel_close_is_not_resent_by_window_close; incomplete_cleanup_and_missing_report_require_acknowledgement; documents_cancel_discard_and_save_precede_conversation_close; document_save_failure_keeps_conversation_open_until_later_discard; repeated_close_can_keep_waiting_or_leave_without_claiming_cleanup; ended_during_repeat_prompt_never_stacks_dialogs_and_respects_leave; opening_and_unusable_are_closed_once; nonlive_conversation_stages_preserve_synchronous_close; repeated_close_prompt_has_safe_buttons_and_dropped_response_keeps_waiting; settings_window_stays_until_conversation_teardown_allows_main_close. 보조 영역 숨김은 registered_picker 시험에서 Open 유지 확인 |
| 6 키 | permission_shortcut_uses_registered_conversation_context_once: 실제 등록 패널 포커스에서 Shift+Alt+A 두 번에 대기 권한 하나가 한 번 허용됨. conversation_keymap_is_installed_once_before_ime_protection: 일반 문맥 바인딩 각 1개, 조합 문맥·셸 단독 문맥에는 없음 |
| 7 기존 시험 | 기존 tests.rs / assembly_tests.rs / assembly_panel_tests.rs / close/tests.rs / close/slot_tests.rs / settings_window/tests.rs의 단정 유지. 기존 호출부의 주입 인자와 조립 시험 도우미만 확장. 기존 선택자는 바꾸지 않음 |
| 8 사용자 확인 | README의 AI 대화 사용자 확인 필요 10분: 빌드·인접 exe, 3분 배치/DPI/키, 2분 선택/확인/취소, 5분 문서 우선 닫기·대화 종료·정리 결과. 실제 열기는 사용자 선택 |
| 9 보고·검증 | 아래 설계·문구·상태 그림과 gate 출력. 새 시험 18개, hbstudio 단위 시험 62개와 영역 시험 3개 통과; 전체 1,530개 통과. 최종 gate 155.9547215초. |

## 설계 결정과 이유

### 시작과 소유권

설정 위치 → SettingsService / Reload 완료 → KnowledgeSupply → ConnectionService → Workspace의 ConversationService → LaunchService → 키 등록과 창/패널 생성 순서다. 지식 통로 경로는 Reload 뒤 한 번 얻는다. Workspace가 대화를 소유하고 Studio의 `_launch`가 실행 줄 서비스를 보관한다. 내부 `ConversationAssembly` 값으로 대화 서비스·실행 줄 서비스·지식 통로 경로를 함께 패널 생성부로 전달한다.

`initialize`는 대화 factory 인자를 하나 더 받는다. 제품 factory는 Workspace::conversation, 시험 factory는 conversation_with_backend를 호출한다. 서비스 생성 Err는 `대화 서비스 시작 실패: <원래 Rejection 문구>`다. 생성은 파일/프로세스 일을 하지 않는다. 실행 줄 상태의 파일 관찰은 기존 LaunchService의 백그라운드 작업이다.

### 지식 통로 경로

`std::env::current_exe()` → parent → 고정 상수 `hbs_knowledge_mcp.exe`. 경로 오류는 `현재 실행 파일 위치를 얻지 못했습니다: <원인>` 또는 `현재 실행 파일의 부모 폴더를 얻지 못했습니다: <경로>`다. 파일 존재를 검사하지 않고, 열기 때 hbs_agent의 원래 검사가 처리한다. 워크스페이스 build는 두 exe를 같은 폴더에 만들고 `-p hbstudio` 단독 build는 지식 통로를 만들지 않는다고 README에 적었다.

### 닫기 상태

문서 CloseGuard의 기존 경로는 유지하고, 동기 닫기 허용 또는 remove_window 직전의 두 접점만 대화 단계로 연결했다. 대화 관찰은 guard.attach에서 한 번 등록한다.

```text
문서 확인·저장·저장 결과
 ├ 취소 / 저장 실패 → 창 유지, 대화 닫기 0회
 └ 닫기 결정
    ├ Closed / Unavailable / Ended / OpenFailed → 동기 닫기 가능
    └ Opening / Open / Unusable → close 1회
       Closing → 다시 보내지 않음
       ConversationWaiting
        ├ Ended + 정리 확인 → 창 닫음
        ├ Ended + 실패·미회수·미제거·보고 없음
        │  → ConversationReporting → 확인 → 창 닫음
        └ 다시 X / 종료 → 대기 선택 대화 1개
           ├ 기다리기 / 응답 채널 소멸 → 관찰 유지
           └ 기다리지 않고 닫기 → 결과 확인 없이 닫음
```

대기 선택 중 Ended가 도착하면 선택 결과를 먼저 처리한다. 기다리기는 정리 결과 단계로 가고, 기다리지 않기는 결과 대화 없이 닫힌다. 타이머·폴링·timeout·자동 재시도·강제 종료가 없다. 결과 대화의 응답 채널 소멸은 확인이 아니므로 창을 유지하고 다음 닫기 요청에서 보고를 다시 보여 준다. 닫기 명령 자체가 거절되면 원인을 보이고 창을 유지한다.

| 대화 | 제목 / 본문 | 단추 |
|---|---|---|
| 기존 문서 | 저장하지 않은 편집이 있습니다. / 기존 문서별 미저장·저장중·확정 전 입력과 원래 안내 | 기존 저장/버림/취소 규칙 유지 |
| 기존 저장 결과 | 닫기 전 저장 결과 / 원래 저장 결과·원인 | 확인 |
| 대기 재요청 | 대화 닫기를 기다리고 있습니다 / 대화를 닫는 중입니다. 정리 결과를 아직 모릅니다. 기다리지 않고 닫으면 정리 결과를 확인하지 않고 창을 닫습니다. | 기다리기(첫 단추, Cancel), 기다리지 않고 닫기 |
| 정리 결과 | 닫기 전 대화 정리 결과 / close_summary 원문 | 확인 |
| 보고 없음 | 같은 제목 / 닫기 결과 제공 안 됨(정리 완료 아님) | 확인 |
| 닫기 요청 거절 | 같은 제목 / 대화 닫기 요청 실패: <원인> + 정리 결과를 확인하지 못했습니다. 창을 닫지 않았습니다. | 확인 후 창 유지 |

CloseReport의 실패·ProcessNotReaped를 확인하고, workspace/snapshot이 Finished(Ok)가 아니면 경로 제거 증거가 없으므로 표시한다. NotNeeded를 삭제 증거로 합치지 않는다. process의 Exit 코드로 TC 성공을 판정하지 않는다.

## gate 출력

검증 명령: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T117-assembly-4\brief.md`.

최종 실행은 155.9547215초, exit 0이다. hbstudio 단위 시험 62개(기존 44 + 새 18), 영역 포커스 시험 3개가 통과했다. 전체 gate 로그의 test result 합계는 1,530개 통과 / 0개 실패(요약 143개)다. 단위 시험 시간은 14.29초이며 영역 시험 시간은 아래 원문에 있다.

```text
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.29s

Running tests\region_focus.rs (target\debug\deps\region_focus-d5ae41dcaefee108.exe)

running 3 tests
test shift_tab_wraps_inside_the_current_region ... ok
test tab_wraps_inside_the_current_region ... ok
test dynamic_and_empty_regions_do_not_need_a_copied_handle_list ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 24 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-b18ce8e2b92841959ab5f41fb1c2cbe8.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
gate_exit=0 seconds=155.9547215
```

초기 두 실행은 clippy에서 멈췄다. 미사용 import·공유 fixture 중복 포함·DecisionReceipt 필드 오독·접힌 if·시험 enum 크기를 수정했다. 세 번째 실행은 229.8870924초에 PASS(당시 hbstudio 60개, 15.71초)였다. 그 실행 뒤 재요청 기본 단추/응답 채널 소멸·설정 창 종료 순서 시험 2개와 시험 폴더 해제 처리를 더했으므로 위 최종 gate를 다시 돌렸다. 아래는 초기 실패 부분 원문이다.

```text
error: unused imports: `DocumentCommand` and `self`
 --> crates\hbstudio\src\conversation_tests.rs:5:20
  |
5 |     conversation::{self, *},
  |                    ^^^^
6 |     service::{DocumentCommand, DocumentEvent, OpenDocument, OperationResult},
  |               ^^^^^^^^^^^^^^^
  |
  = note: `-D unused-imports` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(unused_imports)]`

error: file is loaded as a module multiple times: `crates\hbstudio\src\..\..\hbs_project\fixtures\knowledge.rs`
  |
  = help: replace all but one `mod` item with `use` items
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#duplicate_mod
  = note: `-D clippy::duplicate-mod` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(clippy::duplicate_mod)]`

error: this `if` statement can be collapsed
   --> crates\hbstudio\src\close.rs:411:16
    |
411 |           } else if may_close {
    |  ________________^
412 | |             if self.close_conversation(window, cx) {
413 | |                 window.remove_window();
414 | |             }
415 | |         }
    | |_________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#collapsible_if
    = note: `-D clippy::collapsible-if` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::collapsible_if)]`
help: collapse nested if block
    |
411 ~         } else if may_close
412 ~             && self.close_conversation(window, cx) {
413 |                 window.remove_window();
414 ~             }
    |

error: could not compile `hbstudio` (bin "hbstudio") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error[E0609]: no field `decision` on type `std::sync::Arc<hbs_project::conversation::DecisionReceipt>`
   --> crates\hbstudio\src\conversation_tests.rs:564:47
    |
564 |         assert!(matches!(&active.decisions[0].decision, acp::Decision::Select(id) if id == "yes"));
    |                                               ^^^^^^^^ unknown field
    |
    = note: available fields are: `token`, `result`

For more information about this error, try `rustc --explain E0609`.
error: could not compile `hbstudio` (bin "hbstudio" test) due to 3 previous errors
[gate] FAIL [clippy]: cargo failed (exit 101)

error: large size difference between variants
  --> crates\hbstudio\src\conversation_tests.rs:17:1
   |
17 | / enum Reply {
18 | |     Stage(Stage),
   | |     ------------ the second-largest variant contains at least 64 bytes
19 | |     End(Option<agent::CloseReport>),
   | |     ------------------------------- the largest variant contains at least 400 bytes
20 | | }
   | |_^ the entire enum is at least 400 bytes
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#large_enum_vari
ant
   = note: `-D clippy::large-enum-variant` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::large_enum_variant)]`
help: consider boxing the large fields or introducing indirection in some other way to reduce the total size of the enu
m
   |
19 -     End(Option<agent::CloseReport>),
19 +     End(Box<Option<agent::CloseReport>>),
   |

error: could not compile `hbstudio` (bin "hbstudio" test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

## 접점

새 공개 접점·변경 없음. 기존 Workspace 대화, ConversationBackend/Updates, LaunchService, close_summary, 패널 생성·키 등록, 셸 보조 영역을 소비했다. 시험 backend는 hbstudio 내부의 Manual이며 공개 Updates는 백그라운드 run에서만 호출한다. 권한 시험은 공개 ScriptBackend를 쓴다.

## 지시서와 다른 점, 남은 것

범위 차이 없음. 기존 시험 단정과 선택자를 바꾸지 않았다. 실제 Windows 배치·DPI·IME·실제 에이전트 왕복은 사용자 확인 필요이며 README에 점검표를 남겼다. 실제 실행 파일을 띄우거나 입력/화면 도구를 사용하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 `hbs_view_conversation = { path = "../hbs_view_conversation" }` 한 줄과 Cargo.lock의 hbstudio 의존 목록 한 줄뿐이다. 새 외부 패키지·dev 의존 변경 없음. GPL 소스나 외부 코드를 가져오지 않았다. 기존 저장소의 조립 시험·메모리 backend·GPUI prompt 시험 패턴과 공유 knowledge/connection fixture, glyph 기록기를 재사용했다. GPUI API는 기존 NOTICE.md가 기록한 Apache-2.0 고정 의존이다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 메모리 backend의 완료는 실제 에이전트·MCP 통로·격리·MCP 상속 차단 검증이 아니다. 기존 화면의 연동 미검증 표시를 유지했다. 대화 폴더 정리 증거는 CloseReport만 쓰며 Drop이나 앱 종료로 대신하지 않는다.

## 매니저에게 요청

없음. 실행 패널 등록과 실제 사용자 점검은 지시서의 후속 범위다.

## 사용자 지시

> [dev-b] T117 r1: D:\hbstudio-wt\coord\tasks\T117-assembly-4\brief.md를 읽고 수행

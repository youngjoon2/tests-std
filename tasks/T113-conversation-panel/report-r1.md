# T113 r1 보고
- Instruction-Rev: 13
- task: T113-conversation-panel | round: 1 | status: done
- branch: task/T113-conversation-panel | commit: 3fc01353b31247a60e527d5535ac15f6e6290201 | gate: PASS

## 변경 요약

새 `hbs_view_conversation` 패키지에 에이전트 선택·요청 준비·매번 확인·열기 결과, CSV 전체 첨부 하나, TextArea 입력, 보내기·대기 글 편집/삭제·지금 보내기·정지, 턴별 가상 기록과 권한 선택, 사용량, 닫기 결과를 구현했다. 실행 파일에는 아직 등록하지 않았다.

모델에는 OpenFailure/LocationError/TurnFailure/InputProblem의 Display와 Unavailable 설명 함수, CloseReport·권한·취소의 사람용 요약만 추가했다. 기존 오류의 Display 문구를 그대로 포함하고 모델의 동작과 기존 시험은 바꾸지 않았다. 접점 2 문서는 17.8절에 문구 표면 한 줄만 추가했다.

## 수용 기준별 근거

시험 이름은 별도 표시가 없으면 새 패키지의 `src/tests.rs`다.

| 기준 | 근거 |
|---|---|
| 1 경계 | 지정 기준에서 새 브랜치 생성. 최종 gate paths와 dependencies PASS. 새 소스에서 금지된 IO 패키지 이름·Debug 오류 표시가 검색되지 않음. Cargo.lock은 새 패키지 한 항목뿐 |
| 2 새 대화 | `confirmation_is_consumed_once_cancel_does_not_open_and_reprepare_reads_current_settings`, `keyboard_only_picker_confirmation_input_buttons_and_tab_cycle`. 취소 후 Closed 유지, 설정 변경 후 재선택 판정, 확인 소비와 닫기 후 새 준비 |
| 3 열기 결과 | `login_requirement_and_missing_knowledge_are_original_failures`: Codex 인증 필요, 전용 폴더와 원래 실패, 지식 거절. `changed_knowledge_marks_the_opening_snapshot_without_replacing_it`는 다시 불러온 지식이 달라도 열 때의 출처를 보존하고 다름 문구를 표시함 |
| 4 첨부·입력 | `attachment_chip_keeps_snapshot_and_closed_or_authoring_documents_are_rejected`, `enter_ime_queue_edit_delete_and_send_now_use_the_service`. 이름/revision/전체 범위, 같은 문서의 중복과 다른 문서의 한 개 첨부 제한 구분, 기존 칩 보존, 닫힘·형식 거절, IME 중 Enter 미전송, Shift+Enter, QueueFull 시 입력 보존, edit/delete/send_now |
| 5 정지 | 위 대기열 시험과 `disconnect_after_cancel_never_becomes_confirmed_cancellation`. 요청 쓰기와 완료 응답 구분. 다음 턴에 앞 턴의 정지 잠금이 남지 않음 |
| 6 기록 | `display_covers_streams_tools_plans_notices_raw_usage_and_results`, `all_stop_reasons_and_unknown_keep_raw_values`, `unknown_tool_and_status_remain_visible_with_the_original_values`, `usage_absent_numeric_cost_and_malformed_are_not_interchangeable`, `fragments_preserve_page_text_without_joining_or_dropping_lines`. 공유 fixture의 항목/원문/숫자 부재와 형태 오류. `long_reply_builds_only_visible_rows_and_preserves_scrolled_position`은 1만 줄에서 실제 생성 요소 100개 미만과 위로 이동/끝 복귀를 단정 |
| 7 권한 | `permission_keys_target_first_pending_and_disable_remembered_unknown_choices`, `permission_button_and_reject_without_option_keep_actual_decision_results`, `truncated_history_keeps_current_permissions_and_reports_missing_front`. 키·단추·선택지 name/kind, 항상/미지 비활성, 조합 중 권한 키 보호, reject_once 부재의 실제 취소 결과와 이후 중복 정지 방지, 기록 잘림 뒤 현재 대기 권한 보존 |
| 8 닫기 | 확인·키보드 시험에서 반복 닫기 호출과 Ended/회수 요약, 닫기 후 새 확인 카드. 실제 ScriptBackend는 단일 세션 대본이므로 견본의 새 장면은 새 서비스로 만듦 |
| 9 모델 문구 | `hbs_project/tests/conversation_display.rs`의 추가 4개 시험: `added_error_displays_preserve_original_causes_and_paths`, `launch_descriptions_cover_each_variant_without_losing_invalid_setting_text`, `close_summary_distinguishes_not_needed_finished_error_and_unreaped`, `control_descriptions_preserve_write_failures_and_historical_resolution` |
| 10 키·견본 | 문맥 HbsConversation, 명시적 install_keymap, TextArea 보호를 마지막에 설치. 실제 키보드 동선 시험. 견본의 `specimen_prepares_fake_settings_and_every_menu_scene_without_processes`는 13개 메뉴 장면의 설정/지식/Closed 상태를 시험 |
| 11 사용자 확인 | 실제 창·입력·화면 읽기 없음. README의 15분 점검표는 전부 사용자 확인 필요 |
| 12 보고 | 이 보고서, 아래 최종 gate 출력, 커밋과 깨끗한 작업 트리 확인 |

## 설계 결정과 이유

### 배치·키·포커스

머리에는 단계·세션·열 때의 지식·확인 대기·닫기 결과가 있고, 가운데는 가상 기록, 아래는 대기 글·첨부·입력·사용량·조작 단추다. 머리의 긴 값과 좁은 폭의 기록 조각은 전체 값 툴팁을 유지한다. 상태 라벨에는 정보 아이콘과 문구를 함께 둔다.

| 키 | 동작 |
|---|---|
| Tab / Shift+Tab | 패널 영역의 현재 보이는 조작 자리 순환 |
| Enter / Space | 단추 활성화 |
| 입력란 Enter | 비조합 상태에서 send 또는 edit_queued |
| Shift+Enter | 키트의 줄바꿈 |
| 조합 중 Enter | 키트의 native 조합 경로, 전송 없음 |
| 입력란 Escape | 대기 글 편집 종료, 입력 보존 |
| 기록 방향키/Home/End/PageUp/PageDown | 키트의 가상 기록 이동 |
| Shift+Alt+A / Shift+Alt+X | 현재 active.pending_permissions의 첫 요청에 한 번 허용/거절 |

여러 권한이면 머리에 첫 대기 도구 ID를 표시하고, 그 한 요청만 처리한다. 과거 AwaitingDecision은 현재 조작 권한이 아니다. 단추와 키 모두 동일한 서비스 decide로 가며 턴/토큰을 다시 검증한다. 항상/미지 선택지는 이유 있는 비활성이고, reject_once가 없으면 Reject의 실제 취소 결과를 표시한다. 확인 단추에서 요청을 take하므로 한 번만 open한다. 선택기→확인 단추→입력, 취소→선택기로 포커스를 돌린다.

### 문구 표

원문 값과 다음 한국어를 함께 보인다. 근거는 조율 폴더 ACP v1 발췌이며 코드 상수의 주석에도 절을 적었다. 원문 title/name은 에이전트가 쓴 글이고 Studio의 검증 사실이 아니다.

| 갈래 | 원문 → 설명 | 근거 |
|---|---|---|
| 정지 | end_turn → 추가 도구 요청 없이 응답 종료; max_tokens → 토큰 상한에 도달; max_turn_requests → 한 턴의 모델 요청 상한 초과; refusal → 계속하기를 거절함, 이번 사용자 글과 이후 내용은 다음 프롬프트에 포함되지 않음; cancelled → 에이전트가 보고한 턴 취소 | §4.2 |
| 선택지 | allow_once → 한 번 허용; reject_once → 한 번 거절; allow_always → 항상 허용; reject_always → 항상 거절 | §5.1 |
| 도구 | read → 읽기; edit → 편집; delete → 삭제; move → 이동; search → 검색; execute → 실행; think → 생각; fetch → 가져오기; switch_mode → 모드 변경; other → 기타 도구 | §5 |
| 도구 상태 | pending → 시작 전 대기; in_progress → 진행 중; completed → 도구 완료 보고; failed → 도구 실패 보고 | §5 |
| 모르는 값 | 원문 + 이 버전이 모르는 값 | FB-2 |

항상 선택지 이유는 “에이전트 쪽에 기억되어 Studio가 보거나 되돌릴 수 없음”이다. end_turn을 TC 성공으로 쓰지 않는다. `CancelState::requested()`에 해당하는 성공 쓰기만 ‘취소 요청됨’, 완료 결과의 `cancellation_confirmed`가 참일 때만 ‘취소됨’이다. 닫기 요약의 NotNeeded는 ‘필요 없음(삭제 증거 아님)’이며 미회수/실패와 제거가 확인되지 않은 경로를 남긴다.

### 기록과 비용

준비는 render 밖의 백그라운드 작업 하나와 최신 대기 스냅샷 하나로 합친다. 오래된 준비 결과는 게시하지 않는다. TextPages를 하나의 String으로 합치지 않고 페이지 차례로 최대 80 scalar 또는 LF까지의 표시 조각을 준비한다. 원문은 버리지 않으며 좁은 폭의 조각은 툴팁으로 전체를 읽는다. Raw 미리보기는 160 scalar이며 잘림을 표시한다. 숫자는 Studio 표시 정책이고 ACP 한도가 아니다.

VirtualList는 보이는 행과 측정용 소수 요소만 만든다. 게시 직전 마지막 그리기에서 이전 마지막 행의 아래끝이 뷰포트 안(1 DIP 이내)에 있거나 목록이 비었을 때만 마지막으로 이동한다. 위로 올린 상태는 유지하고, End로 끝을 다시 보면 이후 게시부터 따라간다. 한도에 밀린 카드에도 현재 pending 권한이 남아 있으면 ‘앞선 카드 기록 잘림·현재 권한 요청’으로 표시한다.

### 조립·후속

`create(workspace, conversation, launch, knowledge_executable, appearance, window, cx)`에 창의 기존 엔터티와 지식 통로 경로를 넘긴다. 앱 바인딩들과 `install_keymap`을 먼저, `install_text_input_keymap`을 마지막에 호출한다. 뷰는 서비스 생성이나 키 등록을 생성자/render에서 하지 않는다. 창 닫기는 조립이 close → Ended/CloseReport 관찰 → 실패·남은 경로 표시 → 소유권 해제 순서로 잇는 것을 제안한다.

1c-2로 남긴 것은 TC/슬롯·여러 첨부, 도구 content/diff/locations/source 상세, 전체 원문 사건, 열 때 지식 상세다. 변경 제안·반영·모델·모드·알림·실행 파일 등록도 이번 범위 밖이다.

## gate 출력

이번에 추가한 시험은 21개다(새 뷰 16개, 견본 1개, 모델 문구 4개). 최종 gate에서 뷰 16개는 1.56초, 견본 1개는 0.42초, 기존 시험을 포함한 모델 문구 파일 8개는 0.29초에 통과했다. 중간 gate도 통과했으며 908.706초였다. 아래는 마지막 보완까지 포함한 최종 gate 결과다.

최종 gate: PASS, 400.891초. 전체 시험 1,459개 통과, 실패 0개, 무시 0개. 커밋 후 작업 트리는 깨끗하다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 23 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-f25719391480452cb206698af5fcd952.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
exit=0; seconds=400.8905192
```

## 접점

- 새 뷰 생성/키 등록 함수: `crates/hbs_view_conversation/src/lib.rs`, 사용 절차와 키·비용 계약: 같은 패키지 README.
- 모델 사람용 표면: 접점 2 문서 17.8절에 추가한 한 줄. 타입의 동작 변경 없음.
- 재사용 시험: 공유 `crates/hbs_project/fixtures/conversation_display.rs`; 새 장면 자료 `crates/hbs_view_conversation/fixtures/scenes.rs`; 조립 예 `examples/conversation.rs`.

## 지시서와 다른 점, 남은 것

허용 경로·의존·제품 범위 차이 없음. 내부 IO 값을 뷰가 나누지 않도록 요청된 오류/CloseReport 요약 외에 CancelState, DecisionReceipt, PermissionDisplay의 사람용 요약도 허용된 types.rs에 추가했다. 실제 프로세스/격리/로그인/IME와 시각 품질은 미검증이다.

사용자 확인 필요(15분): 견본 메뉴의 고르기·확인·로그인 안내, 긴 답 스크롤과 끝 따라가기, 도구/권한 카드와 Shift+Alt+A/X, 취소 요청/완료, 대기 글 편집·삭제·지금 보내기, 사용량 부재, 닫기 결과. 한글 조합 중 Enter, Shift+Enter, 붙여넣기, 높은 DPI와 좁은 패널을 직접 확인해야 한다. 견본을 실제로 띄우지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 gpui/hbs_ui/hbs_project 일반 의존과 gpui test-support/gpui_platform/futures dev 의존만 사용했다. 워크스페이스 members 한 줄과 lock의 새 패키지 항목만 추가했고 새 외부 패키지는 없다. 외부 코드는 가져오지 않았다. 기존 T104 패널·견본과 T110 입력 시험 패턴을 사용했다. GPUI는 저장소의 고정 커밋에 있는 Apache-2.0 API다. GPL 소스 열람·복사 없음.

## "연동 미검증"으로 둔 가정

실제 에이전트, MCP 상속 차단, 격리 옵션의 효과, 인증/실제 CLI 왕복은 확인하지 않았다. 대본의 쓰기·닫기 결과는 가짜 자료이며 실제 회수/장비/TC 성공의 증거가 아니다. 새 hilbench 동작 가정이나 assumed-contract 추가 제안 없음.

## 매니저에게 요청

새 뷰 생성·키 등록 표면과 모델 사람용 문구 추가를 리뷰해 조립 작업에 전달해 주십시오. 추가 의존성이나 경로 확장 요청은 없다.

## 사용자 지시

> [dev-a] T113 r1: D:\hbstudio-wt\coord\tasks\T113-conversation-panel\brief.md를 읽고 수행
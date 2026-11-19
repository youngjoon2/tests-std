# T118 r1 보고
- Instruction-Rev: 13
- task: T118-conversation-panel-2 | round: 1 | status: done
- branch: task/T118-conversation-panel-2 | commit: 4f501d88566761c720f80427f46ccfd6ca6f0caa | gate: PASS

## 변경 요약

- 공유 TC·슬롯 선택 첨부, 같은 문서의 범위 추가·제거와 현재 revision 재캡처, 서로 다른 문서 8개 첨부와 칩별 떼기를 구현했다. 칩과 보낸 글은 사용자 파일 이름·경로, 에이전트 첨부 이름, 기준 revision과 실제 범위를 표시한다.
- 도구 카드를 고정 높이 가상 행으로 펼친다. content의 모든 갈래, locations, 필드별 출처 사건을 표시하고 받은 원문 전체로 이동한다. diff는 에이전트 보고이며 변경 제안이 아니고 적용하지 않는다고 표시한다.
- Text·Content·Tool 필드·Plan·Notice·Raw의 원문 전체와 열 때 지식 상세를 기존 가상 목록에서 읽는다. 새 앱 키는 없다.
- Rejection 전체 갈래의 Display를 사람 문구로 바꾸고, 모델에 턴 실패·준비·문서별 준비·수집·턴 응답의 화면용 설명 함수를 더했다. TurnFailure 및 원래 오류의 Display와 모델 동작은 유지했다.
- 대본 장면 4개와 시험 13개(뷰 8, 모델 문구 4, 견본 1)를 추가했다. T113 권한 시험을 두 결함의 변이에서 실패하도록 보강했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 경계 | gate paths: 승인 경로 15개. 매니페스트/lock은 hbs_doc dev 의존 1줄씩, 접점 문서는 17.8 기존 문구 문단 1줄만 변경. 뷰 src에서 hbs_agent·hbs_rpc 및 Debug 출력 형식 검색 결과 없음. 생성 함수·키 등록 함수 서명 유지. |
| 2 범위 첨부 | selected_ranges_merge_recapture_remove_and_keep_names_in_sent_history: TC/슬롯 추가, 중복·겹침 거절, 미저장 편집 후 범위 추가의 revision 갱신, 제거와 기록 검증. invalid_selection_states_never_become_a_scope: 행·Checking·Missing·다른 stamp·형식 문서 거절. scripted_missing_tc_and_preparation_collection_response_errors_are_human_readable: 없는 TC 99의 명시적 대본 결과. |
| 3 여러 첨부 | each_document_has_its_own_chip_and_limit_is_visible: 8개·초과·중복·개별 떼기. selected_ranges_merge_recapture_remove_and_keep_names_in_sent_history: 서로 다른 두 문서의 칩과 보낸 글의 사용자 이름·범위. 기존 attachment_chip_keeps_snapshot_and_closed_or_authoring_documents_are_rejected도 통과. |
| 4 도구 상세 | tool_details_preserve_contents_locations_and_each_fields_original_event: 글·Other·diff 이전/새 글·새 파일·터미널·미지 갈래·줄 있음/없음·필드 부재·필드별 독립 출처 사건과 원문. |
| 5 원문 | every_event_entry_opens_verbatim_raw_and_large_raw_is_virtual: 모든 진입점, Text 최신 조각, 전송 사건 원문 없음, 받은 문자열과 원문 행 연결의 동일성. 공백/개행 1만 줄에서 실제 생성 행 100개 미만. |
| 6 사람 문구 | conversation_rejections_use_human_words_for_every_variant, prompt_and_start_descriptions_cover_all_kinds_without_changing_display, workspace_and_resync_descriptions_keep_paths_and_causes, turn_response_descriptions_cover_every_acp_kind_and_preserve_evidence. 기존 TurnFailure Display 단정은 수정 없이 통과. 뷰 결과 시험은 준비·문서별 준비·수집·턴 응답·없는 TC 오류까지 확인. |
| 7 지식 상세 | knowledge_detail_uses_opening_snapshot_and_remembered_options_are_disabled: 실행 파일/root/기본 위치/프로필/명령 수/대역/계약/판 부재/연동 미검증과 지식 변경 후 열 때 자료 보존. |
| 8 T113 경미 결함 | 기존 permission_keys_target_first_pending_and_disable_remembered_unknown_choices와 새 지식 상세 시험이 실제 Button::disabled에 쓰는 selectable을 확인한다. 항상 선택지를 켜는 변이에서 2개 실패. 과거 카드를 확인 대기로 바꾸는 변이에서 기존 시험 1개 실패. 변이 코드는 모두 복구했다. |
| 9 키·비용 | headless 버튼에 포커스를 주고 Enter/Space로 범위 첨부·제거·상세·출처·복귀를 실행한다. 모든 새 버튼에 기존 FocusRegion의 tab stop을 부여했다. large_diff_expands_into_virtual_rows_without_calculating_a_change_set: 1만 diff 행, 실제 생성 행 100개 미만. 준비는 background executor, render는 준비된 행을 소비한다. |
| 10 견본 | 17개 메뉴 장면 전체를 specimen_prepares_fake_settings_and_every_menu_scene_without_processes에서 준비한다. specimen_range_controls_and_missing_tc_result_use_only_the_script가 TC/슬롯/다른 문서 선택과 없는 TC 결과를 확인한다. gate가 test=true 예제를 컴파일·시험했다. |
| 11 사용자 점검표 | README의 사용자 확인 필요 15분 점검표: 범위/다중 칩 3분, 겹침/없는 TC 2분, 도구 상세 3분, 원문/지식/키보드 3분, 좁은 패널/높은 DPI/실제 IME 4분. 실제 창은 띄우거나 읽지 않았다. |
| 12 보고 | 아래 설계·문구 표·변경 단정·시험 수/시간·gate 출력과 커밋으로 보고한다. |

## 설계 결정과 이유

### 첨부 조건, 이름과 재캡처

공유 선택의 문서 ID로 현재 프로젝트의 열린 CSV를 찾는다. 선택 stamp와 현재 문서 stamp가 같고 presence가 Present이며 target이 TC 또는 Slot일 때만 그 값을 그대로 ScopeItem에 넣는다. 행으로부터 슬롯/TC를 추정하지 않는다. 형식 문서나 생성 CSV의 source_revision은 거절한다.

한 문서의 Selected 항목 추가·제거는 목록을 만든 뒤 그 문서의 현재 스냅샷으로 capture한다. 칩의 AttachmentId·revision·바이트를 함께 교체하므로 서로 다른 revision의 범위를 한 칩에 섞지 않는다. 중복 항목과 TC/하위 슬롯 겹침은 이유를 표시하고 기존 칩을 유지한다. 전체 첨부는 먼저 떼어야 범위 첨부로 바꿀 수 있다. 마지막 범위를 빼면 칩을 제거한다.

사용자 파일 이름·경로는 AttachmentId에 묶은 뷰 자료로 보관한다. 에이전트 첨부 이름을 바꾸지 않고, 모델에 사용자 경로를 추가하지 않는다. 현재 칩·대기 글·기록이 참조하는 이름을 보존한다. 칩의 전체 문자열에는 경로 툴팁이 있으며, 보낸 글의 이름·경로·revision·범위는 가상 행으로 표시한다. 범위는 안내이고 파일 전체가 붙는다는 문구를 둔다.

### 상세와 원문 배치·키·비용

도구 상세는 같은 기록 목록에 펼친다. 원문과 열 때 지식은 그 목록의 상세 화면으로 이동한다. 출처 키는 턴 ID·항목 ID·필드로 구분하므로 title과 content가 다른 사건에서 갱신되어도 각각의 사건을 연다. 열린 원문은 그때 선택한 Arc<DisplayEvent>를 유지한다. 복귀하면 원래 단추를 다시 보이고 포커스를 돌린다.

기존 VirtualList와 고정 행 높이를 사용한다. 글은 LF 또는 80 Unicode scalar까지 조각으로 나누며 받은 문자와 공백을 유지한다. 원문·diff 나누기 및 결과 문구 준비는 render 밖의 백그라운드에서 한다. 1만 줄 시험은 행 준비와 보이는 요소 생성 비용을 구분해 확인한다. 새 버튼은 Tab/Shift+Tab과 Enter/Space를 사용한다. 기존 앱 단축키와 생성/키 등록 접점은 유지했다.

### 화면 문구 표

근거: 접점 2 §17.8, ACP 발췌 §5, ux §3·§8.1. 실제 에이전트 또는 hilbench 동작을 새로 가정하지 않는다.

| 표시 자료 | 문구·구분 |
|---|---|
| 범위 | 문서 전체 / TC n / TC n / Sequence m. 파일 전체가 붙고 범위는 안내. |
| 도구 상세 | 도구 상세 · 모든 값은 에이전트 보고 |
| diff | 에이전트 보고 · 변경 제안 아님 · Studio가 적용하지 않음. 이전 글 / 새 파일 / 새 글을 별도로 표시. |
| Terminal | ID · 터미널 출력 제공 안 됨 |
| 미지 ToolContent | 원문 종류 · 이 버전이 모르는 값 · 원문 |
| locations | 보고한 경로와 줄, 줄이 없으면 줄 제공 안 됨. Studio 행으로 연결하지 않음. |
| 필드와 출처 | 제공 안 됨 / 출처 사건 제공 안 됨. 보고한 빈 배열은 보고한 항목 없음. |
| 원문 | 받은 원문 · 글자·공백·줄바꿈 그대로. 전송 사건 · 원문 메시지 제공 안 됨. |
| 지식 | 열 때의 지식(지금 불러온 지식과 다름), 대역 시나리오 제공 안 됨, runner/catalog/KB 판 제공 안 됨, 연동 미검증 |

### 모델 문구 접점 표

| 접점 | 다루는 갈래·보존하는 값 |
|---|---|
| Rejection Display | 22개 enum 갈래 전부. 열린/닫힌 상태, 확인 필요, 공급·프로젝트 변경, 형식·닫힌 문서, 8개 한도·중복·다른 대화 첨부, 식별 번호 고갈, 대기 글, 턴/취소/권한/제안 오류. Knowledge는 상태와 failure.description. |
| TurnFailure::description | Context(Prompt/Start)와 Start를 화면 설명으로 연결. 원래 Display는 그대로. |
| turn_start_description | 진행 중인 턴 / 결과를 기다리는 턴 없음 / 연결을 다시 쓸 수 없음. |
| scope_item_description | TC 번호와 슬롯의 TC/Sequence를 사람 문구로 표현. |
| prompt_error_description | 중복/잘못된 이름/없는 첨부, 중복/없는/빈 범위, 없는 TC·슬롯, 중복·겹침, MissingRow, 크기 한도, 인코딩. 첨부 번호·이름·TC·Sequence·size/limit·원인을 보존. 불투명 RowId는 Debug로 바꾸지 않고 색인 행 부재를 설명. |
| workspace_error_description | 루트/이름/중복/빈 폴더/링크/파일 종류/소유권/회수/IO의 모든 갈래. 경로·IO 원인·존재하는 OS 오류 번호 보존. |
| resync_error_description | Directory/Occupied/Changed/Other/Workspace 전부. 준비 결과의 경로와 원인 보존. |
| acp_error_description | Transport/NoResponse/Rejected/VersionMismatch/Invalid/InvalidPrompt/WorkspaceNotUnicode/LaunchNotConfirmed/InvalidSessionOptions/WrongPhase/TurnInProgress/AlreadyCancelled/PermissionNotPending/OptionNotSelectable. 응답 원문과 존재하는 회수 결과를 함께 표시. |
| 내부 RPC/Invalid 설명 | 뷰는 분기하지 않는다. 모델에서 전송 오류 종류를 설명하고 operation/detail/path, 잘못된 필드·중복 키 등 원인을 보존한다. |

### 바뀐 기존 단정

| 지시서의 기존 단정 | 변경과 이유 |
|---|---|
| QueueFull 포함 | 대기 글이 이미 있습니다 포함. Rejection Display의 사람 문구 요구. |
| 첫 DuplicateDocument 포함 | 같은 문서를 두 번 포함. 동일 문서 중복 거절의 뜻은 유지. |
| 하나만 지원 포함 | 알림이 비어 있음. 두 번째 서로 다른 문서가 허용되는 계약. |
| 둘째 DuplicateDocument 미포함 | 같은 문서를 두 번 미포함. 두 번째 문서는 중복이 아님. |

추가로 지시서 목록에 빠진 두 단정을 현재 요구에 맞췄다. 같은 두 번째 문서 흐름의 attachments.len()은 1에서 2로 바꿨다. 연결 종료 오류의 NoResponse 포함은 응답 없이 연결 종료 포함 및 NoResponse 미포함으로 바꿨다. 각각 여러 첨부와 사람 문구 수용 기준에 직접 따르는 변경이다. 다른 T113 유효 계약은 유지했고 모델의 원래 Display 단정은 손대지 않았다.

## gate 출력

검증 명령: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T118-conversation-panel-2\brief.md` (먼저 `ops\env.ps1`). cargo는 동시에 실행하지 않았으며 gate와 변이 시험 모두 -j 2다.

| 검증 | 결과 | 시간 |
|---|---|---|
| 최종 gate 전체 | PASS, 전체 1,525 passed / 0 failed / 0 ignored | 148.300초 (벽시계) |
| 전체 시험 실행 시간 합계 | 각 test result의 finished 시간 합 | 109.56초 (빌드·검사 시간 제외) |
| hbs_view_conversation lib | 24 passed / 0 failed / 0 ignored | 1.09초 |
| conversation 예제 | 2 passed / 0 failed / 0 ignored | 0.52초 |
| hbs_project conversation_display | 12 passed / 0 failed / 0 ignored | 0.16초 |
| 항상 선택지 활성화 변이 | 0 passed / 2 failed (의도한 실패) | 시험 0.19초, 빌드 24.22초 |
| 과거 카드 확인 대기 변이 | 0 passed / 1 failed (의도한 실패) | 시험 0.28초, 빌드 4.56초 |

최종 gate의 기존 hbs_agent·hbs_project 대화/launch 시험도 포함하여 전부 통과했다. 추가 시험은 13개이며 무시한 시험은 없다. 커밋 후 작업 트리는 깨끗하다.

최종 gate 마지막 출력:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 24 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-29a8725f3362424caece14229411d53b.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

개발 중 gate 1~3회는 clippy/컴파일 오류에서 멈췄다. 각각 Chip 가시성, 새 시험의 import/Edit API/borrow, 불투명 Revision 생성자를 수정했다. 4회는 PASS(377.580초)였고, 마지막 두 시험 및 선택 거절 보강 뒤 최종 gate를 실행했다. 아래는 각 실패 출력의 해당 부분을 그대로 붙인 것이다.

```text
error: type `panel::attachments::Chip` is more private than the item `panel::ConversationPanel::chips`
  --> crates\hbs_view_conversation\src\panel.rs:66:5
   |
66 |     pub(crate) chips: Vec<Chip>,
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ field `panel::ConversationPanel::chips` is reachable at visibility `pub(crate)`
   |
note: but type `panel::attachments::Chip` is only usable at visibility `pub(in crate::panel)`
  --> crates\hbs_view_conversation\src\attachments.rs:8:1
   |
 8 | pub(super) struct Chip {
   | ^^^^^^^^^^^^^^^^^^^^^^
   = note: `-D private-interfaces` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(private_interfaces)]`

error: could not compile `hbs_view_conversation` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

```text
error: unused imports: `Detail` and `ViewState`
 --> crates\hbs_view_conversation\src\detail_tests.rs:2:31
  |
2 | use crate::details::{Command, Detail, ViewState};
  |                               ^^^^^^  ^^^^^^^^^
  |
  = note: `-D unused-imports` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(unused_imports)]`

error: unused import: `std::sync::Arc`
 --> crates\hbs_view_conversation\src\detail_tests.rs:8:5
  |
8 | use std::sync::Arc;
  |     ^^^^^^^^^^^^^^

error[E0599]: no variant, associated function, or constant named `new` found for enum `hbs_doc::Edit` in the current sc
ope
   --> crates\hbs_view_conversation\src\detail_tests.rs:100:31
    |
100 |             edits: vec![Edit::new(0..0, "# fake edit\n")],
    |                               ^^^ variant, associated function, or constant not found in `hbs_doc::Edit`

error[E0502]: cannot borrow `*cx` as mutable because it is also borrowed as immutable
  --> crates\hbs_view_conversation\src\detail_tests.rs:30:29
   |
30 |             .update(|w, cx| w.focus(&self.panel.read(cx).buttons[index], cx));
   |                             ^^-----^^^^^^^^^^^^^^^^^^--^^^^^^^^^^^^^^^^^^^^^
   |                             | |                      |
   |                             | |                      immutable borrow occurs here
   |                             | immutable borrow later used by call
   |                             mutable borrow occurs here

Some errors have detailed explanations: E0502, E0599.
For more information about an error, try `rustc --explain E0502`.
error: could not compile `hbs_view_conversation` (lib test) due to 4 previous errors
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

```text
error: could not compile `hbs_view_conversation` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

변이 시험(모두 원복):

```text
running 2 tests
test tests::permission_keys_target_first_pending_and_disable_remembered_unknown_choices ... FAILED
test tests::detail_tests::knowledge_detail_uses_opening_snapshot_and_remembered_options_are_disabled ... FAILED

failures:

---- tests::permission_keys_target_first_pending_and_disable_remembered_unknown_choices stdout ----

thread 'tests::permission_keys_target_first_pending_and_disable_remembered_unknown_choices' (4992) panicked at crates\hbs_view_conversation\src\tests.rs:348:13:
assertion failed: !row.choice.as_ref().unwrap().selectable
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- tests::detail_tests::knowledge_detail_uses_opening_snapshot_and_remembered_options_are_disabled stdout ----

thread 'tests::detail_tests::knowledge_detail_uses_opening_snapshot_and_remembered_options_are_disabled' (20896) panicked at crates\hbs_view_conversation\src\detail_tests.rs:504:13:
assertion failed: !row.choice.as_ref().unwrap().selectable


failures:
    tests::detail_tests::knowledge_detail_uses_opening_snapshot_and_remembered_options_are_disabled
    tests::permission_keys_target_first_pending_and_disable_remembered_unknown_choices

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 22 filtered out; finished in 0.19s

error: test failed, to rerun pass `-p hbs_view_conversation --lib`

running 1 test
test tests::permission_keys_target_first_pending_and_disable_remembered_unknown_choices ... FAILED

failures:

---- tests::permission_keys_target_first_pending_and_disable_remembered_unknown_choices stdout ----

thread 'tests::permission_keys_target_first_pending_and_disable_remembered_unknown_choices' (6892) panicked at crates\hbs_view_conversation\src\tests.rs:380:5:
assertion failed: ui.text().contains("권한 · 과거 기록")
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::permission_keys_target_first_pending_and_disable_remembered_unknown_choices

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 23 filtered out; finished in 0.28s

error: test failed, to rerun pass `-p hbs_view_conversation --lib`
```

## 접점

접점 2 §17.8의 사람 문구 문단만 확장했다. 위 표의 함수들은 기존 conversation 재내보내기로 사용할 수 있다. create(...), ConversationPanel::new(...), install_keymap(...)의 이름·인자·반환값은 변경하지 않아 동시 조립 T117이 같은 접점을 사용한다. 접점 문서 20·22절은 변경하지 않았다.

상대 트랙이 사용할 대본은 `crates/hbs_view_conversation/fixtures/scenes.rs`의 NAMES·steps·TOOL_DETAIL·ScriptResults이고, 동작 견본은 `examples/conversation.rs`다. ScriptResults는 기존 ScriptBackend에 명시적 결과 주입만 더한 시험 보조이며 실제 범위 검사기나 실제 에이전트가 아니다.

## 지시서와 다른 점, 남은 것

- 기존 단정 넷 외에 위의 NoResponse·첨부 개수 단정 둘도 바꿨다. 기존 동작과 새 수용 기준의 충돌을 새 요구에 맞춘 것이다. 수정 가능 경로 안의 시험이며 다른 모델/IO 시험의 뜻은 바꾸지 않았다.
- 필독이 공유 선택을 9절로 가리키지만 실제 공개 표면은 문서의 공유 선택 절과 selection.rs를 대조해 사용했다.
- 원래 ScriptBackend는 범위 검사 결과를 만들어 주지 않으므로 없는 TC·준비·수집 실패는 ScriptResults에 명시적으로 정한 결과를 주입했다. 실제 검증/연동 증거로 주장하지 않는다.
- 실제 창 실행, 화면/창 상태 읽기, 데스크톱 입력, 실제 에이전트·지식 통로·hilbench 실행은 하지 않았다. 좁은 폭·DPI·실제 IME·시각적 배치는 README의 15분 사용자 확인 필요 항목이다.
- 실행 파일 조립, 제안 검토·반영, Studio diff 계산, 터미널 출력, locations 연결, 기록 보관은 작업 범위 밖으로 남긴다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 hbs_doc.workspace = true를 hbs_view_conversation의 dev-dependencies에 1줄 추가했다. 슬롯 선택을 만드는 시험과 견본에서 SlotKey를 사용한다. Cargo.lock은 해당 패키지 의존 목록의 hbs_doc 1줄뿐이다. 일반 의존·워크스페이스 매니페스트·새 외부 패키지는 변경하지 않았다.

외부 코드를 가져오지 않았다. 기존 저장소의 가상 목록·Button·툴팁·TestPlatform·ScriptBackend를 사용했다. 허용된 GPUI API 밖의 Zed 소스를 열거나 복사하지 않았다. fixture의 값과 경로는 명백한 FAKE 값이고 시험 생성물은 자기 target 아래의 가짜 자리만 사용한다.

## "연동 미검증"으로 둔 가정

실제 에이전트, MCP 상속, hilbench 연동은 미검증이다. 도구의 모든 값은 에이전트 보고이며 Studio 확인 결과/변경 제안/HW 결과로 격상하지 않는다. 지식 판·미제공 필드·전송 사건의 원문 부재를 기본값으로 채우지 않는다. hilbench 계약을 새로 가정하지 않았으므로 assumed-contract 추가 제안은 없다.

## 매니저에게 요청

실제 견본의 15분 사용자 확인 필요 항목을 확인해 달라. 다른 접점·새 외부 의존·범위 밖 변경 요청은 없다.

## 사용자 지시

> [dev-a] T118 r1: D:\hbstudio-wt\coord\tasks\T118-conversation-panel-2\brief.md를 읽고 수행

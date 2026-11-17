# T046 r1 보고
- Instruction-Rev: 10
- task: T046-agent-turns | round: 1 | status: done
- branch: task/T046-agent-turns | commit: 1c37d59bbb10edb6c08e34a81282145a9f680e6c | gate: PASS

## 변경 요약

- `hbs_agent::conversation`이 대화의 작업공간·지식 스냅샷·ACP 세션을 소유하고, 준비 → 프롬프트 → 사건/권한 결정 → 응답 → 수집을 연결한다.
- 첨부는 첫 턴부터 같은 Workspace의 resync로 맞춘다. 준비 실패는 전송·수집을 막고 Resync 두 목록과 원인을 그대로 반환한다. 이전 이름의 Directory 제거 실패만 경고로 진행한다.
- 취소 뒤에도 응답 또는 전송 종료를 본 뒤 수집한다. 제안은 턴 시작 revision에 묶이며 자동 적용하지 않는다.
- 확인 없는 실행을 막고 호출자의 환경 덮어쓰기와 raw _meta를 전달한다. 지식 통로 stdio 항목 하나를 session/new에 넣는다.
- 턴 밖 권한 요청에 원인이 있는 JSON-RPC 오류를 한 번 답하고, Windows 장치 이름 구성요소를 고정 거절한다.
- 프로세스 회수, 작업공간, 스냅샷의 정리 결과를 분리한다. 스냅샷은 생성 handle로만 지우며 기존 파일·작업공간 내부·부모 junction은 거절한다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `open_two_turns_keep_one_workspace_revision_and_snapshot`: peer 시작 시 빈 첨부/표시·스냅샷 존재, cwd, initialize→session/new 순서, 빈 능력, 지식 통로 한 항목과 server_args, raw _meta. `session_options_and_environment_preserve_caller_values_without_defaults`: 환경 전달 및 생략 |
| 2 | `absent_confirmation_or_invalid_startup_inputs_leave_no_launched_peer`: 확인 없음·상대/없는 실행 파일·내부/기존 스냅샷·비어 있지 않은 루트·encode 한도 실패에서 journal/probe/새 소유물 없음 |
| 3 | `initialization_and_session_rejections_reap_and_report_original_error`: 원문 오류와 단계별 정리 결과, 작업공간·스냅샷 제거, 요청 1회 |
| 4 | `open_two_turns_keep_one_workspace_revision_and_snapshot`: peer의 실제 파일 변경, 기준 revision 제안, workspace/attachment 경로와 Resync |
| 5 | 같은 시험의 루트·하위 폴더 extras 및 `preparation_errors_skip_prompt_and_collection_and_preserve_extra_origin`; 실제 resync 쓰기 실패는 기존 `resync_write_failure_excludes_failed_baseline_and_continues_other_documents`, WriteZero 원인의 표시 묶음은 `extras_preserve_entry_error_and_case_aliased_preparation_failure` |
| 6 | `permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes`: 응답 대기, 일회 결정, 항상/중복 거절, TurnInProgress로 다음 resync 차단. 기존 고정 정책 시험 및 새 장치 이름 시험 |
| 7 | 같은 시험: 취소 1회, 미결정 둘 모두 cancelled, 취소 뒤 편집의 제안, 자동 NoRejectOption 취소 표시 |
| 8 | `preparation_errors_skip_prompt_and_collection_and_preserve_extra_origin`, `retired_locked_file_blocks_but_retired_directory_warns_and_continues`, `prompt_rejection_is_reusable_but_response_loss_reaps_and_disables`, `collection_and_workspace_cleanup_failure_do_not_hide_snapshot_cleanup`. `only_directory_retirement_failure_can_proceed`는 Changed/Other/IO 등 차단 구분 |
| 9 | 두 턴 시험: 사용자 편집 후 다음 프롬프트가 새 바이트·revision을 보고 앞 제안은 Stale |
| 10 | `permission_between_turns_gets_one_rpc_error_and_no_cancellation`: 턴 밖 요청에 오류 1회, cancel 없음 |
| 11 | `extras_preserve_entry_error_and_case_aliased_preparation_failure`: 동일 경로 Directory+Link 오류 및 쓰기 실패 원인 동시 보존, 원본 목록/잘림 불변 |
| 12 | 대화 정상/시작 실패/EOF/소유 표시 손상 시험의 단계별 정리·자기 PID 종료·잔여 경로. snapshot의 `failed_snapshot_disposal_keeps_the_cause_and_the_remaining_name`, `snapshot_write_failure_retains_owned_handle_for_ordered_cleanup`, `empty_preparation_write_failure_removes_only_its_created_marker`는 readonly/실제 byte-range lock 실패와 잔여 확인 |
| 13 | `device_name_components_are_denied_without_caller_decision`: NUL, sub\\nul, COM1, CON.txt 모두 거절; lexical 단위 시험에 LPT¹도 포함 |
| 14 | 기존 ACP 작은 손상 입력 시험과 작업공간 결정적 시험 유지. 새 시험은 손으로 쓴 대본/조건 장벽, 무타이머 제품 구조. 정상·오류 대본에서 원인 구분과 원문 보존 |
| 15 | `docs/interfaces/hbs_agent.md` ACP 절 갱신 및 11절: 표면·순서·실패·결정 2~13·금지 가정 열 가지 |
| 16 | 일반 의존과 lock에 hbs_knowledge_mcp 연결 하나만 추가. 전체 gate PASS |

## 설계 결정과 이유

- Open은 먼저 소유물 준비와 프로세스 실행을 끝내고 Opening을 반환한다. 호출자는 completion과 Events를 함께 구동해 초기화 중 역방향 요청도 처리한다. 실행기나 무제한 사건 버퍼를 설치하지 않는다.
- Turn은 Conversation을 가변으로 빌린다. 따라서 작업공간 조작의 중첩을 타입으로 막으면서 Turn 자체에 decide/cancel을 둔다. Turn을 놓아도 응답은 대화에 남고 resume_turn으로 이어 받는다. 다음 턴은 TurnInProgress이며 재전송하지 않는다.
- 결과는 준비·ACP 응답·수집·취소·사용 가능 여부를 별도로 담는다. 로컬 프롬프트 거절은 수집하지 않고, 실제 전송 후 응답/전송 끝을 본 턴은 취소·원격 거절·NoResponse여도 수집한다.
- extras 원본을 보존하고 경로별 별도 묶음을 제공한다. 준비 실패 이력은 같은 이름의 최근 실패 하나이며 성공한 교체/제거 때 지운다. Windows ordinal 이름 비교로 대소문자 별칭에도 실패 표시를 잇는다. 에이전트가 만들었다고 추론하지 않는다.
- 스냅샷은 FILE_CREATE와 부모 handle 상대 생성으로 만들고 생성 handle과 조상 고정을 보유한다. READ/WRITE는 공유하고 DELETE는 공유하지 않는다. 생성 후 조상 종류를 다시 확인한 뒤 쓰며, 삭제는 그 생성 handle에만 지정한다. 기존 이름과 링크 대상은 삭제하지 않는다.
- 빈 준비의 표시 쓰기 실패는 공개 prepare만으로 정리할 수 없는 부분 표시를 남길 수 있다. 기존 준비 검증/표시 초기화 helper를 공유하는 비공개 대화 진입점에서 이번 생성 handle만 제거하고 원래 오류와 정리 결과를 함께 보존했다. 공개 T033 표면/부분 실패 계약은 바꾸지 않았다.
- 회수 실패 뒤 살아 있을 수 있는 작업공간은 삭제하지 않고 ProcessNotReaped로 나타낸다. 스냅샷 정리는 계속 시도한다. 작업공간 정리 실패도 마지막 스냅샷 정리를 막지 않는다.
- 남는 위험: 권한 응답과 cwd는 sandbox가 아니다. 스냅샷 바이트와 작업공간은 에이전트가 계속 바꿀 수 있다. 시간 상한·원복·실제 격리는 보장하지 않는다.

실행 맥락: Windows PowerShell 도구에서 직접 gate 실행. MSVC Rust 1.98.1. 무결성 수준 High Mandatory Level, SeBackupPrivilege Disabled, SeRestorePrivilege Disabled. 권한·설정은 변경하지 않았다.

시험 종료 확인: 정상 대화 시험이 자체 PID handle의 종료와 작업공간·스냅샷 부재를 단정한다. 시작/응답 실패도 회수 결과를 확인하고, 정리 실패 시험은 남은 원인·경로를 먼저 단정한 뒤 T040/T056 감독이 자기 시험 폴더를 정리한다. 화면·창·다른 프로세스 열거는 하지 않았다. 최종 성공 실행의 conversation-tests 작업 폴더와 t046-snapshot 폴더는 남지 않았다. 앞선 단정 실패의 진단 폴더 1개는 TS-12에 따라 target 아래에 보존했다. 그 실패 역시 감독의 자기 트리 회수 범위에서 종료됐다.

## gate 출력

최종 실행의 마지막 요약부 그대로:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 12 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-f84642bb09d340968e4394776dcce638.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 19 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

hbs_agent 결과: 단위 시험 48개, ACP 20개, conversation 10개(대화 시험 8개와 peer entry 2개), workspace contract 14개, resync 2개, safety 13개 통과. 구현 중 manifest 상속 키 누락은 허용된 로컬 path 의존으로 수정했고 clippy 지적을 정리했다. 첫 대화 fixture의 현재 폴더 단정은 Windows verbatim 접두사 표시 차이를 허용하도록 실제 폴더 canonical 경로를 비교하게 수정했다. 최종 gate는 그 수정들을 포함한다.

## 접점

| 접점 | 전 | 후 |
|---|---|---|
| T032 Launch | executable/args/workspace, 환경 덮어쓰기 없음 | environment 쌍과 대화별 confirmation 추가. 확인 없으면 LaunchNotConfirmed로 실행 전 거절 |
| T032 new_session | 인자 없음, 빈 mcpServers | SessionOptions의 stdio MCP 목록과 선택적 raw meta 전달 |
| T032 턴 밖 권한 | InactiveRequest, 답 없음 | InactivePermission에 원문·JSON-RPC 오류 쓰기 결과. cancelled나 취소 알림을 보내지 않음 |
| T032 소유자 종료 사건 | InactiveRequest | InactiveMessage로 이름을 명확히 분리 |
| T032 관찰 | session/pid/end_reason | is_usable/is_cancelled 추가. 정책 자동 취소도 응답 뒤 관찰 가능 |
| T033/T047 공개 표면 | prepare/resync/collect/Proposal::apply/cleanup | 변경 없음. 대화 시작용 빈 준비와 부분 표시 정리는 crate 비공개 |
| 접점 9 대화·턴 | 없음 | conversation 모듈의 Open/Opening/Conversation/Turn/TurnReport/CloseReport/ExtraGroup |

상대 트랙이 사용할 컴파일되는 예시는 `crates/hbs_agent/tests/conversation.rs`다. 지식 통로 스냅샷/argv 계약과 T033/T047 결과는 그대로 사용한다.

## 지시서와 다른 점, 남은 것

공개 Workspace::prepare(empty)와 같은 검증·표시 초기화 helper를 공유하되, 대화 시작에는 표시 쓰기 실패를 생성 handle로 정리하는 비공개 진입점을 사용했다. 목적은 새 대화 준비 실패에서 자기 부분 파일의 원인과 정리 결과를 숨기지 않는 것이다. 공개 작업공간 접점과 resync 조작은 변경하지 않았다.

UI, 프롬프트 구성, 미확정값 표시, 벤더 실행 줄/격리 값, 실제 에이전트 왕복, 재시작 잔여물 탐색은 지시서대로 범위 밖이다. 화면 확인이 필요한 변경은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

`hbs_agent/Cargo.toml`에 `hbs_knowledge_mcp = { path = "../hbs_knowledge_mcp" }` 한 줄과 Cargo.lock의 hbs_agent 연결 한 줄을 추가했다. 기준 루트의 workspace.dependencies에는 해당 키가 없어 승인된 패키지 manifest 안에서 명시적 로컬 path를 사용했다. 새 외부 패키지나 외부 코드 복사는 없다. 기존 저장소의 NtCreateFile/소유 handle 삭제 wrapper와 T040/T056 감독을 재사용했다. API 근거는 기존 문서 7절·10.3절의 Microsoft 공개 문서이며 새 외부 FFI 의존은 없다.

## "연동 미검증"으로 둔 가정

실제 에이전트 실행, 사용자 MCP 상속 차단, 격리 옵션 효과, 지식 서버 초기화 실패가 실제 에이전트를 거쳐 표시되는지는 모두 연동 미검증이다. 스냅샷은 대화 중 갱신하지 않는다. hilbench의 새로운 동작·필드·실행 가정은 추가하지 않았으며 가정 대장 추가 제안은 없다.

## 매니저에게 요청

없음. 리뷰 시 지시서의 두 실행 맥락 검증을 따른다.

## 사용자 지시

> [dev-b] T046 r1: D:\hbstudio-wt\coord\tasks\T046-agent-turns\brief.md를 읽고 수행


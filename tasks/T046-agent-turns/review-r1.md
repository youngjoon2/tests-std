# T046 r1 리뷰
- task: T046-agent-turns | round: 1 | reviewed_commit: 1c37d59bbb10edb6c08e34a81282145a9f680e6c
- main_at_review: dd96b087e3326d3832296889a40244bcdff51460 | merge_tree: c7a2d1809e68b968625f67832a75e07e5f8839cb | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (경미 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)

실제 에이전트는 띄우지 않았다. 시험의 에이전트는 T032의 가짜 에이전트다.

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다.
   - `switch --detach dd96b08`, `merge --no-ff --no-edit 1c37d59`. 충돌은 없다. 시험 병합 커밋은 `e27e9cd`, 트리는 `c7a2d180`이다.
   - main의 gate 사본으로 돌렸다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 12개
     - Paths 19개 승인
     - 통과한 시험 645개
     - 14:31:38~14:33:56(138초), 최소 여유 commit 11.5 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**
   - 19개(+2444 −48): `crates/hbs_agent/**`, 설명 문서, `Cargo.lock`의 `hbs_agent` 항목 한 줄
   - 매니페스트에 `hbs_knowledge_mcp = { path = "../hbs_knowledge_mcp" }` 한 줄이 들었다. 루트의 workspace.dependencies에 그 키가 없어서다.
   - 새 외부 패키지는 없다.

## 두 실행 맥락(지시서 "그 밖의 제약", WU-10)

| 맥락 | 무결성, 권한 | `cargo test -p hbs_agent` |
|---|---|---|
| PowerShell 도구 직접(gate) | High. SeBackupPrivilege·SeRestorePrivilege Disabled | lib 48, acp 20, conversation 10, workspace_contract 14, workspace_resync 2, workspace_safety 13. 모두 ok |
| Git Bash에서 띄운 `powershell.exe` | High. 두 권한 "사용"(`C:\Windows\System32\whoami.exe /priv /fo csv`의 셋째 칸) | 같은 수, 모두 ok(14:35:41~14:36:02) |

- 결과가 갈리지 않는다. 개발자가 보고한 수와도 같다.
- 그 맥락에서는 PATH의 `whoami`가 MSYS의 것이다. 권한은 System32의 실행 파일로 읽었다.

## 스냅샷이 잡는 handle(WU-10의 "밖의 파일 작업을 막지 않는다")

- `OwnedSnapshot`은 대화 내내 다음을 쥔다.
  - 생성 handle(DELETE, 공유 READ|WRITE)
  - 드라이브 루트부터 부모까지의 조상 handle(공유 READ|WRITE, DELETE 공유 없음)
- 이 쥐기가 다른 프로그램을 얼마나 막는지 보려고 탐침 시험을 하나 잠시 넣어 돌렸다(`snapshot.rs`의 시험 모듈. 커밋하지 않고 되돌렸다). 스냅샷이 살아 있는 동안의 결과는 다음과 같다.
  - **된다**: 기준 폴더, 조부모, 부모 안에서 파일 만들기·이름 바꾸기·지우기, 폴더 만들기·지우기
  - **안 된다**: 부모와 조부모 폴더 자체의 이름 바꾸기(오류 32)
- 비교하려고 같은 자리에 보통 파일 하나를 `File::open`으로 열어만 두고 시험했다. 그때도 부모와 조부모의 이름 바꾸기는 안 된다(오류 5). 아무것도 열지 않으면 된다.
- 따라서 스냅샷을 대화 내내 쥐는 것은 열린 파일 하나와 같은 정도만 막는다. 조상 폴더 안의 작업은 막지 않는다. 결함으로 보지 않는다(관찰 2).

## 지시서의 결정과 기준

- **결정 11·기준 2**
  - `Conversation::open`이 확인부터 본다. `Client::launch`도 따로 `LaunchNotConfirmed`로 거절한다(이중 확인).
  - 확인을 기억하는 상태는 없다.
- **결정 12·기준 1**
  - `_meta`는 호출자의 원문을 그대로 이어 붙인다(중복 키 보존 시험 있음).
  - 환경 덮어쓰기는 `Environment::InheritAndOverride(launch.environment)`다.
  - 지식 통로 항목은 하나이고 `env`는 빈 목록이다.
  - 가짜 에이전트가 받은 원문으로 단정한다.
- **결정 3·기준 10**: 턴 밖 권한 요청에는 `-32600` 오류로 한 번 답한다. cancel은 보내지 않는다. 시험은 답 1개, 코드, `is_cancelled` 거짓을 단정한다.
- **결정 4·10, 기준 8**
  - 준비 실패면 프롬프트를 보내지 않고 거두지도 않는다.
  - 앞 이름의 `Directory` 제거 실패만 진행한다(`prepared`).
  - 응답이나 전송 끝을 본 턴은 취소·거절·NoResponse여도 거둔다.
- **결정 6·기준 12**
  - 정리 순서는 프로세스 회수 → 작업공간 → 스냅샷이다.
  - 회수가 증명되지 않으면 작업공간은 `ProcessNotReaped`이고 지우지 않는다. 스냅샷 정리는 계속한다.
  - 스냅샷은 생성 handle로만 지운다.
- **결정 7·기준 13**: `NUL`, `sub\nul`, `COM1`, `CON.txt`(와 `LPT¹`)가 고정 거절된다.
- **결정 13·기준 11**
  - extras 원본을 바꾸지 않는다.
  - 경로별 묶음에 항목, 오류, 준비 실패를 함께 둔다.
  - 대소문자 별칭도 같은 이름으로 본다.
- **기준 15**: 설명 문서 11절(11.1~11.6)에 표면, 순서, 실패 갈래가 있고, 가정 금지 열 가지가 있다.
- **TS-11·TS-12**: 새 대화 시험 8개 모두 `bounded::supervise` 아래에서 돈다. 실패 시험의 케이스 폴더는 남는다(아래 변이에서 확인).

## 변이 시험

`cargo test -p hbs_agent -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 14:38:21~14:41:35). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| A1 | 앞 이름의 모든 제거 실패를 진행으로 | 잡힘: `only_directory_retirement_failure_can_proceed`, `retired_locked_file_blocks…` |
| A2 | 준비 실패여도 프롬프트를 보냄 | 잡힘: `preparation_errors_skip_prompt…`, `retired_locked_file_blocks…` |
| A3 | `Client::launch`의 확인 검사를 뺌 | 잡힘: `launch_requires_confirmation_before_any_process_validation` |
| A4 | `Conversation::open`의 확인 검사를 뺌 | 잡힘: `absent_confirmation_or_invalid_startup_inputs_leave_no_launched_peer` |
| A5 | 준비 실패 이름을 기록하지 않음 | 잡힘: `preparation_errors_skip_prompt_and_collection_and_preserve_extra_origin` |
| A6 | 회수되지 않았어도 작업공간을 정리 | **살아남음**(관찰 1) |
| A7 | 새 프롬프트 때 취소 표시를 지우지 않음 | **살아남음**(F1) |
| A8 | `NUL`을 장치 이름에서 뺌 | 잡힘: 정책 단위 시험, `device_name_components_are_denied_without_caller_decision` |
| A9 | `_meta`를 버림 | 잡힘: `session_options_and_environment…`, 두 턴 시험 |
| A10 | 작업공간 안의 스냅샷을 허용 | 잡힘: `existing_snapshot_and_workspace_descendant_are_refused…`, 시작 입력 시험 |
| A11 | 응답 뒤 거두기를 오류로 바꿈 | 잡힘: 대화 시험 6개 |

- 변이 실행이 남긴 실패 케이스 폴더(`target\conversation-tests`, `target\acp-tests`의 16개, `t046-snapshot-*` 하나)는 확인한 뒤 지웠다.
- 그보다 오래된 `acp-tests`의 폴더들(앞 조사의 것)은 그대로 두었다.

## 결함

**F1 [경미] 취소 뒤의 턴이 "취소된 턴"으로 보이지 않는다는 것을 지키는 시험이 없다.** `crates/hbs_agent/src/acp/mod.rs`의 `prompt`가 `state.turn_cancelled = false;`로 표시를 지운다.
- 실패 방식
  - 이 줄이 빠져도(변이 A7) `hbs_agent`의 시험이 모두 통과한다.
  - 그러면 한 턴을 취소한 뒤 다음 정상 턴(`end_turn`)의 `TurnReport.cancelled`도 참이 된다. 그 턴의 제안이 "취소된 턴"(결정 4)으로 보인다.
  - 지금 코드는 맞다. 이 줄이 빠지는 회귀를 막을 시험이 없다는 것이다.
- 지금 시험이 잡지 못하는 이유
  - `permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes`는 취소 전의 턴만 `!cancelled`로 단정한다.
  - 취소 뒤의 두 턴은 둘 다 취소된 턴이다(직접 취소, 자동 NoRejectOption 취소).
- 동작은 지금 맞으므로 막는 결함은 아니다. 대화 단위로 이어지는 상태라서 회귀 방지가 있어야 할 자리다.

## 관찰

1. **`ProcessNotReaped`의 갈래는 시험이 없다**(변이 A6).
   - 회수 실패를 만들 길이 T032 표면에 없어서, 그 갈래는 코드를 읽어서만 확인했다.
   - 기준 12의 "프로세스 트리가 회수된 뒤에만 작업공간을 정리한다"는 정상 경로에서는 시험된다(종료 확인 뒤 정리).
2. **대화 동안 스냅샷의 부모와 그 조상 폴더는 이름을 바꿀 수 없다**(위 탐침).
   - 열린 파일 하나와 같은 정도이고, 조상 폴더 안의 작업은 막지 않는다.
   - 사용자가 Studio의 데이터 폴더를 옮기려 하면 대화를 끝내야 한다. 11.6에 적어 둘 만하다.
3. `LaunchConfirmation::UserConfirmedMcpInheritance`는 호출자가 그냥 쓸 수 있는 값이다. 모듈은 화면이 실제로 확인을 받았는지 알 수 없다(결정 11이 "확인을 받는 모양은 네가 정한다"고 허용했다). 화면 쪽 작업에서 그 값을 확인 대화에서만 만들도록 하는 것이 남는다.
4. 지식 통로 실행 파일은 `.exe` 확장자도 요구한다(`validate_executable`). 확장자가 다를 때의 오류 종류는 `InvalidRoot`다.
5. **스냅샷 입력의 표면**(매니저 질문. 막다른 표면이 아니다)
   - `Open.snapshot`은 완성된 `hbs_knowledge_mcp::Snapshot { catalog, surrogate }`다. 두 필드는 공개다. `hbs_agent`는 그것을 `encode_snapshot`으로 바꿔 쓰기만 하고 `Catalog`를 다루지 않는다. 그래서 일반 의존에 `hbs_catalog`가 없어도 된다.
   - 결정 6의 "이 모듈이 스냅샷 파일을 만든다"와 접점 11 1절의 `encode_snapshot(&Snapshot)`에 맞는다.
   - 실제 호출자인 모델 계층(`hbs_project`)은 gate의 의존 표(main의 `tools\gate.ps1` 131줄)에서 순수 계층(`hbs_catalog` 포함), `hbs_agent`, `hbs_knowledge_mcp`에 의존할 수 있다. 따라서 `Catalog`로 `Snapshot`을 만들어 넘길 수 있다.
   - 다만 `hbs_agent`는 `Snapshot`을 다시 내보내지 않는다. 호출자는 `hbs_knowledge_mcp`를 직접 의존해야 한다. 지금 `hbs_project`의 매니페스트에는 그 둘이 없으므로, 대화를 붙이는 작업이 두 의존을 승인 목록에 넣어야 한다.
   - 이 작업의 시험은 `Snapshot`을 `decode_snapshot`(손으로 쓴 바이트)으로만 만든다. `Catalog`에서 만드는 길은 T043의 시험이 다룬다.

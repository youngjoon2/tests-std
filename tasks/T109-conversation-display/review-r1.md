# T109 r1 리뷰
- task: T109-conversation-display | round: 1 | reviewed_commit: 59b2d45f52b8a0bc4192145ede7ff1fab2767baf
- main_at_review: fc25a8b324852e1f91744b0085a3bb3c4a64295c | merge_tree: 073529946b81c12c201e034812806af72ede7cdf | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 매니저의 REVIEW-REQUEST로 시작했다(19:18, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 19:18:57에 여유 commit 11.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 fc25a8b다(T107·T108 병합 뒤). 매니저가 지정한 main이다.
   - `merge-tree`로 먼저 확인했다. `merge --no-ff --no-edit 59b2d45`. 충돌은 없다. 시험 병합 커밋은 `b3f4897`, 트리는 `07352994`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase fc25a8b`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 22개
     - Paths 17개 승인
     - 통과한 시험 1402개
     - 19:18:58~19:26:47, 최소 여유 commit 6.8 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 대화 시험이 대본 peer를 띄우고 작업공간 파일을 쓴다.

   | 맥락 | 권한 | `hbs_agent` + `hbs_project` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 434개 ok, 실패 0(19:31:36~19:33:26) |

5. **바뀐 경로**: 17개(+2324/−66)
   - `hbs_agent`: 새 `src\acp\display.rs`·`src\acp\wire\display.rs`·`src\acp\wire\replay.rs`, `src\acp\{events,mod,wire}.rs`, 새 `tests\display.rs`
   - `hbs_project`: 새 `src\conversation\{script,transcript}.rs`, `src\conversation\{backend,mod,types}.rs`, 새 `fixtures\conversation_display.rs`, `fixtures\conversation.rs`, 새 `tests\conversation_display.rs`
   - 접점 9·2 문서
   - 매니페스트와 lock은 바뀌지 않았다. 뷰·키트·셸·실행 파일은 바뀌지 않았다(결정 1).

## ACP 글자의 자리(결정 3)

- ACP 필드 이름(`toolCallId`, `messageId`, `sessionUpdate`, `oldText`·`newText`, `terminalId`, `locations`, `priority`, `used` 등)은 시험 밖 코드에서 `hbs_agent\src\acp\wire.rs`와 `wire\display.rs`에만 있다.
- `hbs_project\src\conversation\transcript.rs`의 `toolCallId` 두 곳은 그 파일의 `#[cfg(test)] mod tests`(507행부터) 안의 대본 JSON이다. 제품 줄은 JSON을 읽지 않는다.
- 공유 fixture `fixtures\conversation_display.rs`에는 `hbs_agent`·`hbs_rpc` 글자가 없다. 사건은 ACP JSON 글이다(결정 5).

## 지시서의 결정(골라 본 것)

- **결정 3: 해석**
  - 알려진 갈래를 읽기 전용 타입으로 준다. `kind`·`status`·심각도의 모르는 값은 `Unknown(원문)`이다.
  - diff의 `oldText`가 null이면 `NewFile`이다. 필수 필드가 없거나 타입이 틀리면 형태 오류다.
- **결정 4: 턴별 기록**
  - 글과 생각 조각은 같은 화자이고 `message_id`가 같을 때만 합친다.
  - 도구 카드는 `toolCallId`로 합치고, 갱신에 온 필드만 바꾼다(`patch`의 `set`은 `Some`일 때만 덮음).
  - plan은 마지막 값으로 바꾼다.
  - 한도는 항목 256개, 2 MiB, 글 쪽 4 KiB, 카드당 권한 8개다. 넘으면 `Truncated` 항목("앞부분 잘림")이 남는다.
- **결정 5: 대본**: `ScriptBackend`의 사건은 JSON 글로 들어와 `acp::ReplayDecoder`(제품의 해석 길)를 지난다. 시험이 해석된 값을 손으로 짓지 않는다.

## 변이 시험

`cargo test -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다. M3은 `-p hbs_agent`, 나머지는 `-p hbs_project`다(`cpus=14,15`, 19:27:02~19:31:09. 시작 전 같은 확인을 다시 했다: 여유 commit 11.7 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 남은 `t074-tests`의 3개는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| M1 | `messageId`가 바뀌어도 같은 화자의 조각을 합침 | 잡힘: `streaming_merges_messages_tool_patches_permissions_and_last_plan` |
| M2 | 도구 카드의 `title` 갱신을 버림 | 잡힘: 같은 시험 |
| M3 | `oldText`의 null을 새 파일로 알아보지 않음 | 잡힘: `tool_fields_patch_absence_and_content_variants_are_explicit` |
| M5 | plan을 바꾸지 않고 하나 더 넣음 | 잡힘: `streaming_merges_messages_tool_patches_permissions_and_last_plan` |

## 결함

없음.

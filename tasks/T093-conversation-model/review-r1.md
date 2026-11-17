# T093 r1 리뷰
- task: T093-conversation-model | round: 1 | reviewed_commit: 086e93cb85a11eab6874727833f56330f05ba050
- main_at_review: a97c71d737804fa179c4dac5e9e877436207916e | merge_tree: bfd0d7cb406f16298d6eabdeea4e8e7924ba5ad0 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(07:50, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 07:50:48에 여유 commit 11.1 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 a97c71d다.
   - `merge --no-ff --no-edit 086e93c`. 충돌은 없다. 시험 병합 커밋은 `e1ee17b`, 트리는 `bfd0d7cb`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase a97c71d`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 12개 승인
     - 통과한 시험 1147개
     - 07:50:49~07:57:39, 최소 여유 commit 7.1 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 대화 폴더를 만들고, 시험이 대본 ACP peer를 띄운다.

   | 맥락 | 권한 | `hbs_project` 단위 / 대화 통합 / 계약 |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 217 / 7 / 4 ok(08:01:01~08:01:20) |

5. **바뀐 경로**: 12개(+2726)
   - `hbs_project`: `src\conversation\{mod,backend,types,tests}.rs`, `src\{knowledge,lib,workspace}.rs`, `fixtures\conversation.rs`, `tests\conversation.rs`
   - 접점 2 문서
   - `Cargo.toml`의 `hbs_knowledge_mcp` 한 줄과 그 lock 연결. 승인된 의존이고, 역방향(R7)은 생기지 않는다.

## 실제 에이전트와 프로세스

- 새 코드에 Claude·Codex·Copilot 이름, `Command::new`, 환경 변수 읽기가 없다. `spawn`은 모두 비동기 작업이다.
- 시험은 실제 에이전트를 띄우지 않는다.
  - 에이전트 실행 파일 자리에 시험 실행 파일 자신(`current_exe()`)을 두고, `hbs_agent`의 대본 ACP peer(`hbs_agent\tests\acp_support`)를 쓴다. T046 이후의 방식이다.
  - 지식 통로 실행 파일은 가짜 경로(`FAKE-b.exe`)다.
- 프로세스는 `hbs_agent`의 `Conversation::open`(→ `hbs_rpc`)으로만 띄운다.

## 지시서의 결정(골라 본 것)

- **결정 2·3: 열기의 순서**
  - `open`은 다음 순서로 거른다: 열린 대화가 있음 → 확인 값 없음(`ConfirmationRequired`) → 같은 Workspace의 공급에서 `KnowledgeState::Loaded`와 불러온 지식이 함께 있는지. 그 뒤에야 백그라운드 작업이 폴더를 정하고 띄운다.
  - 확인 값은 그 요청으로 소비되고, 보관하지 않는다.
  - 지식이 없거나, 조회 중이거나, 실패면 사용 불가와 그 상태·실패다. 빈 Catalog나 앞 지식으로 대신하지 않는다.
  - 스냅샷은 불러온 Catalog와 대역 표시를 그대로 옮긴다. 크기 한도는 `hbs_agent`가 열 때 확인한다(시험 `unavailable_locations_failed_knowledge_and_oversized_snapshot_never_launch`).
- **결정 4: 자리**
  - 호출자가 준 Local AppData가 절대 경로의 폴더인지 확인한다.
  - `hbstudio\conversations\<나노초>-<순번>` 폴더를 `create_dir`로 새로 만들고(있으면 실패, 덮지 않음), 같은 부모에 `<이름>.json`을 스냅샷 경로로 둔다.
  - 환경 변수를 읽지 않고 다른 임시 경로로 대신하지 않는다.
- **결정 5: 턴**
  - 첨부는 이 프로젝트에 열린 CSV 문서의 게시된 스냅샷이다.
  - 형식 원천, source revision이 있는 stamp, 형식 문서가 만든 CSV는 `FormatUndecided`로 거절한다.
  - 대기열은 하나다. 둘째는 `QueueFull`이다.
- **결정 7: 권한과 취소**
  - 선택은 기다리는 요청의 `AllowOnce`·`RejectOnce`만 받는다. "항상"은 `OptionNotSelectable`다.
  - 취소는 턴마다 한 번이다.
- **결정 8**: 반영은 `DocumentCommand::ApplyProposal`만 쓴다.
- **결정 11**: 접점 2 문서에 새 절이 있다.

## 변이 시험

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(07:58:00~08:00:18. 시작 전 같은 확인을 다시 했다: 여유 commit 11.2 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다. 실패 시험이 남긴 시험 폴더(`t074-tests`의 4개, `t093-conversation-tests`의 2개)는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| N1 | 지식 상태가 Loaded가 아니어도 불러온 지식이 있으면 염 | 잡힘: `unavailable_locations_failed_knowledge_and_oversized_snapshot_never_launch` |
| N3 | 형식 문서가 만든 CSV를 붙일 수 있음 | 잡힘: `scripted_scope_format_idle_permission_cancelled_proposal_and_fresh_directory` |
| N4 | "항상" 선택지도 고를 수 있음 | 잡힘: `scripted_conversation_snapshot_unsaved_proposals_permissions_queue_and_cleanup` |
| N5 | 모델의 두 번째 취소 거절(`AlreadyCancelling`)을 뺌 | 살아남음. 같은 뜻의 변이다(아래) |
| N6 | 대기열이 차도 거절하지 않음 | 잡힘: `process_free_injection_gates_confirmation_knowledge_and_queue` |

**N5는 같은 뜻의 변이다.** 백엔드의 턴 고리(`backend.rs` 348~349행)가 지금 턴의 취소 상태가 `NotRequested`가 아니면 다음 취소 명령을 건너뛴다(`continue`). 그래서 모델의 거절을 빼도 `hbs_agent`의 취소는 한 번만 불린다. 모델의 검사는 두 번째 보호다.

## 결함

없음.

## 관찰

1. **시험이 다른 패키지의 시험 파일을 쓴다.** `tests\conversation.rs`가 `hbs_agent\tests\acp_support\*.rs`를 `#[path]`로 가져온다. T090의 대역 시험과 같은 성격의 결합이다(보드의 후속 후보와 같이 볼 수 있다).

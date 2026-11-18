# T107 r1 리뷰
- task: T107-connect-model | round: 1 | reviewed_commit: 003ceb595e568b9a5d9feef19ae6674ca628e84a
- main_at_review: 5562b1b8c19177fc0a29dc1a58292e905a034089 | merge_tree: 77829ff89d063de2231c0e3baa2919673fc4850e | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(18:18, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 18:19:04에 여유 commit 11.4 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드는 1개였다(규칙의 한도 안).
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 5562b1b다. 지시서의 기준 0884b7d 뒤에 T106(`hbs_view_settings`)이 병합된 main이고, 이 작업과 경로가 겹치지 않는다.
   - `merge --no-ff --no-edit 003ceb5`. 충돌은 없다. 시험 병합 커밋은 `b4b0cd8`, 트리는 `77829ff8`이다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 5562b1b`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 22개
     - Paths 10개 승인
     - 통과한 시험 1378개
     - 18:19:05~18:29:21, 최소 여유 commit 6.0 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 시험이 상태 폴더와 실행 기록을 만든다.

   | 맥락 | 권한 | `hbs_project` 단위 / 통합 일곱 |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 257 / 4·17·7·1·6·4 ok(18:35:46~18:36:48) |

   이 실행은 아래 변이 실행이 멈춘 뒤 따로 한 것이다(전경, 시작 전 여유 commit 11.9 GiB, 다른 빌드 0개).
5. **바뀐 경로**: 10개(+1848/−13)
   - `hbs_project`: 새 `src\connection.rs`, `src\{lib,service,run_service}.rs`, `src\run\{mod,backend}.rs`, `src\inspection\service.rs`, 새 `fixtures\connection.rs`, 새 `tests\connection_consumer.rs`
   - 접점 2 문서
   - 매니페스트와 lock은 바뀌지 않았다. `hbstudio`, 뷰, `hbs_hilbench`, `hbs_rpc`, 대역도 바뀌지 않았다(결정 1).

## 지시서의 결정(골라 본 것)

- **결정 2·3: 상태 폴더와 열기**
  - 상태 폴더는 `local_app_data`에서 `hbstudio\run-state`로 만든다. Local AppData가 없으면 그 원인으로 사용 불가다. 환경 변수를 읽지 않는다.
  - `Project`와 `Workspace`는 스스로 열지 않는다. 연결 모델이 `open_run(Some(상태 폴더))`를 부른다.
- **결정 4: 연결 전 조건**
  - `precondition`이 다음 갈래를 차례로 따로 낸다: 프로젝트 없음, 위치 오류, 열기 실패, 여는 중, 진행 중, 저장소 오류, 설정 1 확인 중, 설정 1 사용 불가(경로·이유·원래 항목), 설정 없음.
  - 그 밖일 때만 `connect`를 한 번 큐에 넣는다.
- **결정 5: 상태**
  - 상태는 `RunService::connection()`에서 읽는다. 따로 추정하지 않는다.
  - 처음 상태는 `Dormant`이고, `Disconnected`는 세션이 있은 뒤에만 생긴다. 그래서 "끊김"은 연결을 본 뒤에만 나온다.
- **결정 6: 대역 표시**
  - 세션의 실행 파일과 같은 지식만 대역 표시를 바꾼다(`Declared`/`NotDeclared`). 다른 실행 파일의 지식은 그대로 둔다.
  - 새 연결이나 세션 실행 파일이 바뀌면 `Unchecked`("대역 여부 확인 안 됨")다.
- **결정 7**: 연결된 동안 설정 1이 세션 실행 파일과 다르거나 사용 불가면 `applies_on_reconnect`다. 다시 연결하지 않는다.
- **결정 8**: 끊기는 `close()` 한 번을 큐에 넣고, 끝날 때까지 "끊는 중"이다.
- **결정 9**: `forward_knowledge`가 검사 서비스의 `set_knowledge`와 디버그의 `set_debug_knowledge`에 지금 값(None 포함)을 넘긴다.
- **결정 10: 주입 길**
  - 실행 모델의 `Backend`를 공개하고, `RunService::open_with_backend`·`Project::open_run_with_backend`를 더했다. 소비자 시험 전용이라고 문서에 적었다. 지시서가 맡긴 선택이다.
  - 소비자 fixture와 공개 표면만 쓰는 시험(`tests\connection_consumer.rs`)이 있다.

## 변이 시험

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(18:29:36부터. 시작 전 여유 commit 11.2 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개).

- **변이 실행은 K4 도중 멈췄다.** 시스템 메모리가 부족해 Claude Code가 이 세션의 백그라운드 실행을 멈췄다(18:3x). 하네스 안내와 매니저의 결정대로 다시 돌리지 않았다.
- 멈춘 뒤의 정리
  - review worktree의 변이된 파일을 `git checkout`으로 되돌렸다. 남은 프로세스는 없었다.
  - 실패 시험이 남긴 `t107-tests` 폴더 4개는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| K1 | 다른 실행 파일의 지식으로도 대역 표시를 바꿈 | 잡힘: `surrogate_is_scoped_to_session_executable_and_retained_across_other_knowledge` 등 |
| K2 | "다시 연결하면 적용"을 늘 거짓으로 | 잡힘: 같은 시험 |
| K3 | 설정 1 확인 중에도 연결을 허용 | 잡힘: `no_project_opening_checking_and_bad_setting_reject_without_connecting` |
| K4 | 디버그에 지식을 넘기지 않음 | 돌리지 못함. 코드로 확인(아래) |
| K5 | 상태 폴더 이름을 다르게 | 돌리지 못함. 코드로 확인(아래) |
| K6 | 진행 중에도 연결을 허용 | 돌리지 못함. 코드로 확인(아래) |

**K4~K6은 실행하지 않았다. 시험이 그 동작을 단정하는지 코드를 읽어 확인했다.**
- K4: `knowledge_some_other_some_none_reaches_inspection_and_debug`가 지식이 바뀔 때마다 실행 스냅샷의 `debug_support`를 단정한다(625~661행).
- K5: 시험이 상태 폴더를 `FAKE-local/hbstudio/run-state`로 정확히 견준다(286행).
- K6: 진행 중의 연결·끊기가 `ConnectionUnavailable::InProgress(…)`로 거절되는지 단정한다(312·459·465행).

## 결함

없음.

## 관찰

1. 실행 모델 `run` 모듈이 이제 `hbs_rpc`의 타입(`EndReason`, 전송 오류·사건, `ToolList`)과 `hbs_hilbench`의 타입 몇을 다시 내보낸다. 주입 길의 `Backend`가 그 타입을 쓰기 때문이다. gate의 의존 방향 검사는 통과한다. 화면이 이 다시 내보낸 타입을 직접 쓰면 IO 계층의 꼴에 묶인다(R4의 뜻). C2에서 볼 만하다.

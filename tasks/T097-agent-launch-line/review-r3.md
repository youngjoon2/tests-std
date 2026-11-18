# T097 r3 리뷰
- task: T097-agent-launch-line | round: 3 | reviewed_commit: fa99ab1d096c6f38fe756221af616705dfcc52fd
- main_at_review: ec7886d5cb1c40eca90c74453dee98d40c0129f0 | merge_tree: 6621b10d6afd435b0e760262f12d35d70b3cc645 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운(fix-r3). 보고를 보고 스스로 시작했다(10:55, START 보냄). 지시서는 `brief-v2.md`다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 10:55:35에 여유 commit 11.7 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 ec7886d다.
   - `merge --no-ff --no-edit fa99ab1`. 충돌은 없다. 시험 병합 커밋은 `c5d2948`, 트리는 `6621b10d`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Brief brief-v2.md`, `-Tree` review-2, `-ChangeBase ec7886d`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 15개 승인
     - 통과한 시험 1175개
     - 10:55:36~11:01:58, 최소 여유 commit 8.6 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **r3의 diff**(`git diff 90d220a fa99ab1`): 1개 파일(+78/−7), `crates\hbs_project\tests\agent_launch.rs`다. 제품 코드는 바뀌지 않았다.

## r2 결함의 처리

**F1 [주요] 열기 실패가 인증 필요가 아닐 때 "로그인 필요"가 나오지 않는다는 것을 시험하지 않는다** → **고쳐짐.**

- 새 시험 `location_and_missing_executable_open_failures_have_no_login_requirement`
  - Claude와 Codex 각각, 유효한 설정으로 요청을 먼저 만든 뒤 두 가지 열기 실패를 낸다. 자리 오류(`OpenFailure::Location`)와, 실행 파일을 지운 뒤의 시작 실패(`MissingExecutable`)다.
  - 실패의 종류를 확인하고, 그 실패에서 `login_requirement(&prepared.details)`가 `None`인지 본다.
- 기존 시험 `native_argv_environment_meta_and_session_auth_errors_reach_conversation`
  - 열기 오류를 셋으로 늘렸다: 없음, `-32000`, `-32001`. `-32001`은 메시지가 같은 "Authentication required"다.
  - `-32000`이면 로그인 자료가 있고 그 에이전트와 전용 폴더가 맞는지 본다. `-32001`이면 `None`인지 본다.
  - 두 경우 모두 `authentication_required` 표시가 코드에 따라 갈리는지 본다. 메시지 글자로 판정하지 않는다는 것을 함께 지킨다.
- 변이(`cargo test -p hbs_agent -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`, `cpus=14,15`, 11:02:16~11:03:23. 시작 전 여유 commit 12.1 GiB, 다른 빌드 0개). `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 남은 시험 폴더(`t074-tests`·`t097-launch-tests`의 각 2개)는 지웠다.

  | 변이 | 바꾼 것 | 결과 |
  |---|---|---|
  | A5 | `login_requirement`가 어떤 열기 실패에도 로그인 자료를 줌 | 잡힘: 위 두 시험 |

## 결함

없음.

## 후속 후보(r2에서 그대로)

1. `tests\agent_launch.rs`는 빌드된 `examples\agent_launch_peer.exe`를 복사한다. 시험 하나만 고른 실행(`--test agent_launch`)에서는 cargo가 examples를 빌드하지 않는다. 이번 회차와 무관하다.

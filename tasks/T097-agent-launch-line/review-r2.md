# T097 r2 리뷰
- task: T097-agent-launch-line | round: 2 | reviewed_commit: 90d220a579d4b60506ca20bb5fc777c00eef0781
- main_at_review: ec7886d5cb1c40eca90c74453dee98d40c0129f0 | merge_tree: e2b7e81f0433137603c844431a6cca30c9b2141c | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(10:22, START 보냄). r1은 `blocked`라 리뷰하지 않았다(BLOCKED 보냄). 지시서는 `brief-v2.md`, 수정 전달은 `fix-r2.md`다. 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 10:22:30에 여유 commit 11.7 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 ec7886d다.
   - `merge --no-ff --no-edit 90d220a`(r1 `d3b8b76`과 r2 커밋). 충돌은 없다. 시험 병합 커밋은 `3c9326e`, 트리는 `e2b7e81f`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Brief brief-v2.md`, `-Tree` review-2, `-ChangeBase ec7886d`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 15개 승인
     - 통과한 시험 1174개
     - 10:22:31~10:29:42, 최소 여유 commit 7.8 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 시험이 전용 폴더를 만들고, 가짜 실행 파일을 자기 예약 폴더로 복사해 띄운다.

   | 맥락 | 권한 | `hbs_agent` lib / acp / conversation / workspace 셋 · `hbs_project` lib / agent_launch / conversation / 계약 |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 65 / 20 / 12 / 14·2·13 · 223 / 3 / 7 / 4 ok(10:37:09~10:38:02) |

5. **바뀐 경로**: 15개(+1127/−33)
   - `hbs_agent`: 새 `src\launch_line.rs`, `src\{filesystem,lib}.rs`, `src\filesystem\attack_tests.rs`
   - `hbs_project`: 새 `src\conversation\launch.rs`, `src\conversation\{mod,types}.rs`, `src\settings\{document,tests}.rs`, 새 `tests\agent_launch.rs`, 새 `examples\agent_launch_peer.rs`
   - `hbs_view_settings`: `src\tests.rs`(r2, `brief-v2.md`가 허용)
   - 접점 9·2·설정 문서
   - 매니페스트와 lock은 바뀌지 않았다. `ContractId` 의존은 더하지 않고 근거 행을 글자로 둔다.

## 실제 에이전트, 프로세스, 환경

- 제품 코드의 새 줄에 `Command::new`, 환경 변수 읽기, `authenticate`·`login` 호출이 없다.
- 에이전트 이름으로 나누는 곳(`Agent::Claude` 등)은 `hbs_agent\src\launch_line.rs`뿐이다(결정 1).
- 시험은 벤더 에이전트를 띄우지 않는다. `examples\agent_launch_peer.rs`는 개발용 가짜 ACP 실행 파일이다.
  - 시험이 그 exe를 자기 예약 폴더로 복사하고, 같은 이름의 JSON 대본을 옆에 둔다.
  - 그 exe가 읽는 환경 변수는 시험이 넣은 `CODEX_PATH`·`CODEX_HOME` 둘뿐이다. 다른 이름은 오류다. 받은 값과 argv를 기록 파일에 쓴다.
- `local_app_data`는 시험 폴더다. 실제 사용자 폴더를 쓰지 않는다.

## 지시서의 결정(골라 본 것)

- **결정 3·4·5: 실행 줄**
  - Claude: 설정 2의 파일 하나, 인자 없음, 환경 쌍 없음, `meta`는 `strictMcpConfig`이다. CLI 규칙은 "연동 미검증"과 함께 표시 자료로 둔다.
  - Codex: 실행 파일은 설정 3, 인자는 `[설정 4]`, 환경은 `CODEX_PATH`=설정 9와 `CODEX_HOME`=`<local_app_data>\hbstudio\codex-home` 둘뿐이다.
  - Codex를 쓸 수 있는지는 T096의 `codex_availability()`만으로 정한다. 실패하면 그 판정이 준 칸 모두와 원래 항목 값이 이유에 든다.
  - Copilot은 설정 5가 있어도 `Undetermined`(HC-244)이고 요청이 없다.
  - 값마다 판과 출처와 근거 행(HC-241~244)이 있다(결정 2).
- **결정 4: 전용 폴더**
  - `persistent_directory`는 기존 `DirectoryGuard`(부모 핸들에서 한 성분씩 열고 폴더인지 확인. T033)로 조상과 각 단계를 고정한다. 없는 단계만 `create_dir`로 만든다.
  - 안을 나열하거나 지우지 않는다.
  - 상태 계산(`refresh`)은 `create=false`로 확인만 하고, 요청을 만들 때(`prepare`)만 만든다. 둘 다 백그라운드다.
  - 그 자리의 파일, reparse 잎과 조상은 사용 불가와 원인이다(시험 `home_failure_is_visible_without_alternate_location_or_login_probe`, `persistent_home_rejects_reparse_leaf_and_ancestor_without_following`).
- **결정 4-1**(r2)
  - 설정 9만의 확장자 갈래(`document.rs`)를 지웠다. `.cmd`는 값으로 저장되고, 경로 상태가 다른 칸과 같은 "사용 불가"다.
  - `hbs_view_settings`의 시험은 그 기대만 바뀌었다. 저장됨, 경로 상태, Codex 판정의 이유, 설정 오류 아님, Escape가 저장된 `.cmd`로 돌아감이다.
- **결정 7**: `prepare`는 그때의 설정 snapshot을 다시 읽어 요청을 만든다. `knowledge_executable`은 호출자가 준다.
- **fix-r2 2**
  - `attack_tests`의 `Tree`는 이제 `reserve_directory`(`create_dir`가 성공한 이름만 소유)로 기준 폴더를 잡는다. 이전 실행의 폴더를 열거나 다시 쓰지 않는다(TS-12).
  - 설정 접점 하단의 옛 A4·M1 서술을 고쳤다.

## 변이 시험

`cargo test -p hbs_agent -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(`cpus=14,15`, 10:29:58~10:35:38. 시작 전 같은 확인을 다시 했다: 여유 commit 11.8 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 실패 시험이 남긴 시험 폴더(`t074-tests`의 8개, `t097-launch-tests`의 2개)는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| A1 | Codex의 `CODEX_HOME` 쌍을 넘기지 않음 | 잡힘: `status_observes_settings_and_preparation_uses_current_snapshot`, `native_argv_environment_meta_and_session_auth_errors_reach_conversation` |
| A2 | Codex 인자에 하나를 더함 | 잡힘: `status_observes_settings_and_preparation_uses_current_snapshot` |
| A3 | 상태 계산이 전용 폴더를 만듦 | 잡힘: 위 시험, `home_failure_is_visible_without_alternate_location_or_login_probe` |
| A4 | 요청을 만들 때 전용 폴더를 확인·생성하지 않음 | 잡힘: 위 세 시험 |
| A5 | `login_requirement`가 어떤 열기 실패에도 로그인 자료를 줌 | **살아남음**(F1) |

## 결함

### F1 [주요] 열기 실패가 인증 필요가 아닐 때 "로그인 필요"가 나오지 않는다는 것을 시험하지 않는다

- 위치: `crates\hbs_project\src\conversation\types.rs` 113~119행

  ```rust
  /// Opening errors only. Ordinary prompt errors never become a login hint.
  pub fn login_requirement<'a>(
      &self,
      details: &'a hbs_agent::launch_line::LaunchDetails,
  ) -> Option<&'a hbs_agent::launch_line::LoginContext> {
      self.authentication_required().then_some(&details.login)
  }
  ```

- 근거
  - 결정 6: 로그인 필요는 열기 뒤의 인증 필요(`authentication_required()`)일 때만 이어 준다. 열기 전에 짐작하지 않는다.
  - `AGENTS.md` 2절 4·5: 상태를 섞지 않고, 없는 것을 있다고 보이지 않는다.
  - `AGENTS.md` 9절: 시험은 동작이 깨지면 실패해야 한다.
- 이 메서드를 부르는 시험은 `tests\agent_launch.rs` 331행 하나다. `-32000`으로 열기가 실패한 경우이고 `unwrap()`으로 자료가 있음만 본다.
- 인증 필요가 아닌 열기 실패에서 `None`인지 보는 시험이 없다. 그런 실패는 자리 오류(`OpenFailure::Location`), 프로세스 시작 실패, `authentication_required`가 아닌 ACP 오류다.
  - 358행은 턴 오류에 대해 자유 함수 `authentication_required`를 본다. 이 메서드가 아니다.
- 실패 방식: 변이 A5(`then_some` 판정을 빼고 늘 `Some(&details.login)`)에서 모든 시험이 통과했다. 이 메서드가 인증 필요를 가리지 않게 바뀌어도 시험이 잡지 못한다. 그러면 화면은 실행 파일이 없거나 자리를 정할 수 없는 열기 실패에도 "벤더 CLI에서 로그인 필요"와 Codex 전용 폴더의 자리를 보인다. 원인이 다른 실패가 로그인 문제로 보인다.

## 후속 후보

1. **가짜 실행 파일이 그 시험만 돌릴 때는 다시 빌드되지 않는다.**
   - `tests\agent_launch.rs` 248~260행은 `current_exe()`의 위 폴더에서 `examples\agent_launch_peer.exe`를 찾아 복사한다.
   - cargo는 대상을 고르지 않은 `cargo test`에서만 examples를 빌드한다. `cargo test -p hbs_project --test agent_launch`처럼 시험 하나만 고르면 빌드하지 않는다.
   - 그래서 예제를 고친 뒤 그 시험만 돌리면 옛 exe로 돌고, 새 target 폴더에서는 복사가 실패한다.
   - gate와 이 리뷰는 대상을 고르지 않아 해당이 없다.
   - cargo의 대상 선택 규칙에서 읽은 것이고, 실행해 확인하지는 않았다.

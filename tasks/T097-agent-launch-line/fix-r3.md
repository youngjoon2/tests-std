# T097 r3 수정 전달
- task: T097-agent-launch-line | round: 3 | based_on: review-r2.md (reviewed_commit 90d220a579d4b60506ca20bb5fc777c00eef0781)
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운
- 지시서: `brief-v2.md`(범위와 수용 기준 그대로)
- rebase: 필요 없음. 브랜치의 r2 커밋(90d220a579d4b60506ca20bb5fc777c00eef0781)에 이어서 커밋한다. 리뷰 때와 보낼 때 main은 모두 ec7886d다.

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
  - 결정 6: 로그인 필요는 열기 뒤의 인증 필요일 때만 이어 준다. 열기 전에 짐작하지 않는다.
  - `AGENTS.md` 2절 4·5와 9절.
- 이 메서드를 부르는 시험은 `tests\agent_launch.rs` 331행(`-32000`으로 열기 실패, `unwrap()`) 하나다.
- 인증 필요가 아닌 열기 실패에서 로그인 자료가 없음을 보는 시험이 없다. 그런 실패는 자리 오류, 프로세스 시작 실패, `authentication_required`가 아닌 ACP 오류다.
- 실패 방식: 이 메서드가 늘 `Some(&details.login)`을 돌려주게 바꿔도 `hbs_agent`·`hbs_project`의 모든 시험이 통과했다(리뷰 r2 변이 A5). 그렇게 깨지면 화면이 실행 파일 없음이나 자리 오류 같은 열기 실패에도 "벤더 CLI에서 로그인 필요"와 Codex 전용 폴더의 자리를 보이는데, 시험이 잡지 못한다.

## 후속 후보(이번 회차에 고치지 않아도 된다)

1. `tests\agent_launch.rs` 248~260행은 빌드된 `examples\agent_launch_peer.exe`를 찾아 복사한다. cargo는 시험 하나만 고른 실행(`--test agent_launch`)에서 examples를 빌드하지 않는다. 그래서 예제를 고친 뒤 그 시험만 돌리면 옛 exe로 돌고, 새 target 폴더에서는 복사가 실패한다. gate처럼 대상을 고르지 않은 실행에는 해당이 없다.

## 기각하거나 보류한 것과 이유

- 기각: 없음.
- 보류: 후속 후보 1(시험이 빌드된 examples exe를 복사해, 그 시험만 돌리면 옛 exe일 수 있다)은 이번에 고치지 않는다. T090 관찰 2, T093 관찰과 같은 꼴이라 한 후속 작업으로 함께 다룬다.
- 리뷰 깊이: 가벼운(시험을 더하는 회차다. 고친 결함마다 변이 하나).

## 범위

F1만 고친다. 그 밖의 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 `brief-v2.md` 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\report-r3.md(형식은 r2와 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\brief-v2.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T097 r3 <커밋> gate=PASS|FAIL`

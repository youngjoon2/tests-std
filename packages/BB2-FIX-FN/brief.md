# BB2-FIX-FN 두 번째 블랙박스 검토의 고침: 기능 쪽 (Codex w1:p8)

- **너.** 구현 에이전트다(`AGENTS.md` 8절).
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/BB2-FIX-FN`, base main `66de98ec3643a2cb5a395f34b236bf008c437ae1`이다.
- **범위.** `scope.txt`의 경로다.

## 고칠 것

- **판정을 먼저 읽는다.** `D:\hbstudio-wt\coord\packages\BB2\judgment.md` 전체를 읽는다. 네 몫은 3절의 BB2-FIX-FN 줄이다.
  - **FN-F1~F6.** 검토 `D:\hbstudio-wt\coord\packages\BB2-FN\review.md`의 「결함」에 있다.
  - **UI-F8.** 검토 `D:\hbstudio-wt\coord\packages\BB2-UI\review.md`의 「결함」에 있다.
  - **계약 59의 두 줄.** 판정 2절의 마지막 두 줄이다(`docs/interfaces/hbs_control_mcp.md`).
- **차단 셋(FN-F1, FN-F2, UI-F8)이 먼저다.**
  - 고친 차이를 다른 Codex 세션(BB2-UI를 한 쪽)이 따로 검토한다. 그 셋은 커밋을 따로 내서 차이가 작게 읽히게 한다.
  - 커밋 해시는 `report.md`에 적는다.
- **방법은 네가 정한다.** 판정은 목표만 적었다.
  - 판정과 다르게 해야 하는 까닭이 있으면 고치지 말고 보고한다.
  - 계약 문서와 설명서는 바뀐 동작에 맞춘다. 코드 지도와 기능 사양서도 바뀐 곳이 있으면 맞춘다.

## 끝

- **시험.** 결함마다 그 결함을 잡는 시험을 둔다(AGENTS 12절). 고치기 전에는 실패하고, 고친 뒤에는 통과해야 한다.
- **gate.** 핵심 gate를 PASS까지 돌린다.
  `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\BB2-FIX-FN\scope.txt`
- **보고.** `D:\hbstudio-wt\coord\packages\BB2-FIX-FN\report.md`에 AGENTS 8절의 형식으로 쓴다.
  - 「변경 요약」 맨 앞에 결함 번호마다 다음을 적는다: 고침 또는 이의, 근거, 커밋, 시험 이름.
  - 마지막 줄은 `REPORT BB2-FIX-FN <커밋> gate=PASS|FAIL`이다.
- **커밋 메시지.** `BB2-FIX-FN: <요약>`. 영어로 핵심만 쓰고, 귀속 줄을 넣지 않는다.

## 하지 않는 것

- 실장비, 포트, 바깥 네트워크, 실제 AI 에이전트는 쓰지 않는다.
- 소유자의 앱 자료(`%APPDATA%`, `%LOCALAPPDATA%`의 hbstudio 폴더)에 쓰지 않는다.
- GUI 프로그램을 띄우지 않는다.
- 판정 1절 밖의 줄은 고치지 않는다.

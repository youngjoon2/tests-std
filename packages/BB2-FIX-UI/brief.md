# BB2-FIX-UI 두 번째 블랙박스 검토의 고침: 화면 쪽 (Codex w1:p2)

- **너.** 구현 에이전트다(`AGENTS.md` 8절).
- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/BB2-FIX-UI`, base main `66de98ec3643a2cb5a395f34b236bf008c437ae1`이다.
- **범위.** `scope.txt`의 경로다. `docs/design/10-ui.md`는 판정 2절의 화면 대응표 한 곳만 고친다.

## 고칠 것

- **판정을 먼저 읽는다.** `D:\hbstudio-wt\coord\packages\BB2\judgment.md` 전체를 읽는다. 네 몫은 3절의 BB2-FIX-UI 줄이다.
- **UI-F1~F7, F9~F13.** 검토 `D:\hbstudio-wt\coord\packages\BB2-UI\review.md`의 「결함」에 있다. UI-F12에는 `D:\hbstudio-wt\coord\packages\UIX\owner-check.md` R4의 두 곳도 든다.
- **문서 넷.** 판정 2절의 앞 네 줄이다:
  - FS-DUT-10과 설계 10장
  - FS-DUT-6과 설명서(코드가 실제로 하는 것을 확인하고 맞춘다)
  - UX §2.1.2
  - 설명서의 CSV 보기 설명
- **방법은 네가 정한다.** 판정은 목표만 적었다. 판정과 다르게 해야 하는 까닭이 있으면 고치지 말고 보고한다.
- **합치기.** 주도 세션이 BB2-FIX-FN을 먼저 main에 병합한다. 그 뒤 주도 세션이 알리면 main을 네 가지에 합친다(`--no-ff`, 충돌은 네가 푼다). 다시 gate를 돌린 뒤 보고한다.
- **다른 쪽 검토.** 주도 세션이 BB2-FIX-FN의 차단 셋(FN-F1, FN-F2, UI-F8) 커밋을 알리면 그 차이만 읽고 검토한다. 결과는 `D:\hbstudio-wt\coord\packages\BB2-FIX-FN\review.md`에 AGENTS 9절의 형식으로 쓴다. 이 검토 동안에는 아무것도 고치지 않는다.

## GUI 실물 확인

BB2-UI와 같은 조건이다. `D:\hbstudio-wt\coord\packages\BB2-UI\brief.md`의 같은 이름의 절을 따른다. 바뀐 화면의 장면을 장면 도구로 찍어 고침을 확인한다.

## 끝

- **시험.** 결함마다 그 결함을 잡는 시험을 둔다(AGENTS 12절). 고치기 전에는 실패하고, 고친 뒤에는 통과해야 한다.
- **gate.** 핵심 gate를 PASS까지 돌린다.
  `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\BB2-FIX-UI\scope.txt`
- **보고.** `D:\hbstudio-wt\coord\packages\BB2-FIX-UI\report.md`에 AGENTS 8절의 형식으로 쓴다.
  - 「변경 요약」 맨 앞에 결함 번호마다 다음을 적는다: 고침 또는 이의, 근거, 확인한 그림이나 시험 이름.
  - 마지막 줄은 `REPORT BB2-FIX-UI <커밋> gate=PASS|FAIL`이다.
- **커밋 메시지.** `BB2-FIX-UI: <요약>`. 영어로 핵심만 쓰고, 귀속 줄을 넣지 않는다.

## 하지 않는 것

- 실장비, 포트, 바깥 네트워크, 실제 AI 에이전트는 쓰지 않는다.
- 소유자의 앱 자료에 쓰지 않는다.
- 판정 1절 밖의 줄은 고치지 않는다.

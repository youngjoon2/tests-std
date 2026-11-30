# FU3-REVIEW 독립 리뷰 (검토 에이전트, 렌즈별)

- **소유자 요청(2026-12-01, 말 그대로).** "남은 것 모두 진행, 그리고 문서정리해주고, 독립 리뷰 진행해줘"
- **너.** 검토 에이전트다(`AGENTS.md` 9절). 이 범위의 어느 것도 구현하지 않았다. 아무것도 고치지 않는다.
- **볼 것.** main `66de98ec3643a2cb5a395f34b236bf008c437ae1`부터 검토할 커밋(띄우는 글에 있다)까지의 차이 전체다.
  - 그 사이의 병합: 두 번째 블랙박스 검토의 고침(BB2-FIX-FN, BB2-FIX-UI), 남은 후속의 정리(FU3-UI, FU3-PLAN, FU3-TOOL, FU3-ENG, FU3-KIT, FU3-LIC), 문서 정리(FU3-DOC).
  - 꾸러미마다의 지시와 보고는 조율 가지의 `packages/<id>/`에 있다. 판정은 `packages/BB2/judgment.md`와 `packages/FR/judgment.md`의 「BB2」, 「FU3」 절이다.
  - 보고와 판정은 무엇을 했다고 주장하는지 알기 위해 읽는다. 근거는 코드와 시험이다.
- **worktree.** 띄우는 글에 있다(읽기만).
  - git은 읽는 명령(diff, log, show, grep)만 쓴다.
  - cargo, gate, 시험은 돌리지 않는다. 예외는 렌즈 B의 「GUI 실물 확인」뿐이다.

## 렌즈 (띄우는 글이 하나를 준다)

| 렌즈 | 보는 것 |
|---|---|
| A 안전·정직성·계약 | 엔진과 명령줄(`hbs_cli`, `hbs_engine_client`, `hbs_link`, `hbs_rpc`, `hbs_driver_std`), AI 조작 통로와 프로젝트 경로(`hbs_assist`, `hbs_control_mcp`, `hbs_workspace`, `hbs_files`, `hbstudio`의 `assembly_operate*`), 그 계약 문서. 장비 안전(`AGENTS.md` 3절), 정직성(2절), private 값, 끝 코드와 제어 상실, 경로의 경계, 기록 바이트, 삼킨 오류, 기본값 채우기, 재시도, fallback, 새 설정 |
| B 화면 | 키트·셸·뷰·조립(`hbs_ui`, `hbs_shell`, `hbs_view_*`, `hbstudio`). render 안의 일(IO, 해석, 정렬, 문서 크기에 비례하는 할당), 가상화, 스냅샷 비용, 고정 어휘(`docs/spec/ux.md` 3절), 확정 견본(조율 가지 `packages/UIX/ui-mock.html`)과 ADR 0046·0050·0053·0054, 두 언어, 확대·축소 |
| C 시험의 질과 도구 | 바뀌거나 새로 생긴 시험 모두: 그 시험이 잡을 변이 하나를 이름 붙인다. 못 대면 결함이다. 실시간 기한·sleep·스레드 순서에 기대는 시험, 감독기 밖의 프로세스 시험, 시험 대상이 만든 fixture도 본다. 그리고 gate와 운영 스크립트의 변경(`tools/`, `ops/`, `third-party/`): 규칙이 약해졌는지, 검사가 무엇을 못 보는지, PowerShell 5.1과 ASCII, `.cmd`의 CRLF |
| D 문서와 코드 | 설명서, 기능 사양서, 실행 구조, 코드 지도, 이어받기 안내, 계약 문서(`docs/interfaces/`), `docs/spec/ux.md`, 설계 목차. 문서가 말하는 동작과 이름(파일, 함수, 타입, 시험, 낱말, 끝 코드)이 검토할 커밋의 코드와 같은가. 낡은 줄, 서로 어긋나는 문서, 빠진 것 |

- 렌즈 밖에서 차단급을 보면 적는다. 그 밖의 렌즈 밖 일은 적지 않는다.

## GUI 실물 확인 (렌즈 B만)

ADR 0051 결정 3과 `AGENTS.md` 4절의 예외다. 조건은 조율 가지 `packages/FU3/common.md`의 같은 이름의 절이다.

- 너의 worktree에서 개발용 장면 도구(`crates\hbstudio\examples\uix\capture.ps1`)로 찍는다.
- 빌드는 그 도구가 한다. cargo를 따로 돌리지 않는다.
- 찍은 그림은 그 worktree의 `target\` 아래에 둔다. 띄운 창은 모두 닫는다.

## 보고

- `AGENTS.md` 9절의 `review.md` 형식이다. 머리 줄의 `base`는 `66de98ec…`, `reviewed_commit`은 검토할 커밋이다.
- 결함마다 다음을 적는다:
  - 렌즈 글자와 번호(예: `A-F1`)
  - 등급: 차단, 주요, 경미
  - 위치: 파일과 행, 또는 문서와 절
  - 어긴 요구
  - 실패 방식: 어떤 입력이나 상태에서 무엇이 관찰되고 무엇이 기대되는가
- 고치는 방법은 쓰지 않는다.
- 「확인하지 못한 것」을 빠뜨리지 않는다.
- 본문은 마지막 메시지로 낸다. 조율 폴더에는 쓰지 못한다. 주도 세션이 `packages/FU3-REVIEW/review-<렌즈>.md`로 옮긴다.
- 사용자 경로와 이름을 쓰지 않는다.
- 마지막 줄은 `REVIEW FU3-REVIEW-<렌즈> <커밋> verdict=<판정>`이다.

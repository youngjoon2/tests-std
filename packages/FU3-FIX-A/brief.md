# FU3-FIX-A 독립 리뷰의 고침: AI 조작의 경로 글, 경로 경계, 실행 파일 이름, 계약 표면 (구현 에이전트, g1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. 이 꾸러미는 GUI를 띄우지 않는다.
- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/FU3-FIX-A`, base main `baf777ae1c651f362e49959613a56c718b08ebd2`.
- **판정.** `D:\hbstudio-wt\coord\packages\FU3-REVIEW\judgment.md`를 끝까지 읽는다. 네 몫은 그 「나눔」의 FU3-FIX-A 줄과 J84, J85다.
- **결함의 글.** 같은 폴더의 `review-A.md`(A-F1~F5), `review-C.md`(C-F18~F21, C-F25, 「확인하지 못한 것」의 `save_selected` 줄), `review-D.md`(D-F1)다. 결함과 실패 방식은 거기에 있다. 고치는 방법은 네가 정한다.
- **별도 검토.** A-F1은 차단(private 값)이다. 고친 뒤 다른 에이전트가 그 차이를 검토한다.

## 목표 (판정의 요지)

- **A-F1.** AI 조작이 짓는 모든 글에 열린 프로젝트(J84: 앱이 연 폴더) 밖의 절대 경로가 실리지 않는다. 프로젝트 안은 상대 경로, 밖은 역할 이름이다. 시스템 원인은 그대로 둔다.
  - 글의 종류: 성공 사실, 이유, 거부, 진단.
  - 리뷰가 든 길 모두가 대상이다:
    - `get_record`
    - 테스트 id 조회
    - `export_record`의 `InsideRecord`, `Write`, `Input`
    - `import_test`, `export_test`의 읽기 실패와 연결 대상의 물리 이름
  - 같은 꼴을 더 찾아 함께 고친다.
  - 길마다 그것을 보는 시험이 있다. 열린 폴더가 프로젝트의 하위 폴더인 경우를 포함한다.
- **A-F2.** 판정 J85대로다. 거부의 까닭이 두 언어의 사람 글이다.
- **A-F3.** AI가 시작한 실행(벤치 포함)의 요청 파일은 작업공간 이름이다. `get_run`의 `file`이 프로젝트 경로다. 물리 이름은 엔진에 넘길 때만 쓴다. 시험이 있다.
- **A-F4.** `get_diagnostics`의 층 이유는 프로젝트 안의 입력을 상대 경로로, 밖을 역할 이름으로 말한다. 유니코드가 아닌 경로의 갈래도 절대 경로를 싣지 않는다.
- **A-F5, D-F1.** 새 공개 표면과 그 규칙을 그 크레이트의 계약 문서에 적는다. 낡은 줄(`saved_bench_devices`, `OperationStart`, `RunChoices` 같은 것)을 코드에 맞춘다. 대상:
  - `hbs_files.md`, `hbs_workspace.md`, `hbs_runs.md`, `hbs_wire.md`, `hbs_view_run.md`
  - 계약 59(`hbs_control_mcp.md`)의 J84·J85
- **C-F18~F21.** 리뷰가 이름 붙인 변이를 잡는 시험을 둔다.
- **C-F25.** gate가 장면 행렬의 예제 시험을 돌린다. 그 시험이 창 없이 도는지 확인한다.
- **`save_selected(.., SaveBaseline::Replace)`.** 공개 함수가 받은 값에서 panic하지 않는다. 받을 수 없는 값이면 타입이나 오류로 드러낸다.

## 수용 기준

1. 위 결함마다 고침과 그것을 잡는 시험이 보고에 있다. 시험은 고치기 전에는 실패하고 고친 뒤에는 통과한다(`AGENTS.md` 12절).
2. AI 조작이 짓는 글을 짓는 곳을 모두 훑은 목록이 보고에 있다. 각 길에서 절대 경로가 나가지 않음을 보는 시험의 이름도 있다.
3. 계약 문서의 골격과 표면이 코드와 같다.
4. 핵심 gate PASS(기본 설정).

## 하지 않는 것

- `scope.txt` 밖(엔진과 명령줄, 화면, 설명서와 지도 문서)은 고치지 않는다. 그 몫은 FU3-FIX-B, FU3-FIX-C, FU3-FIX-D다. 문서 몫은 「문서에 고칠 것」에 적는다.

## 보고

공통의 「보고」대로. 보고 본문은 마지막 메시지로 낸다(주도 세션이 옮긴다). 마지막 줄은 `REPORT FU3-FIX-A <커밋> gate=PASS|FAIL`.

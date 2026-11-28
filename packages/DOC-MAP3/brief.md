# DOC-MAP3 코드 지도: 모델 크레이트, UI 크레이트, 앱 조립 (글만, N)

## 문제

공통 판단 `D:\hbstudio-wt\coord\packages\DOC-SET\common.md`의 "무엇이 이미 있고 무엇이 없는가"를 본다. gpui를 쓰는 크레이트 스물셋(약 18만 줄)이 어떤 파일로 나뉘고 어디서 무엇을 하는지 적은 문서가 없다. 특히 조립 크레이트 `hbstudio`(파일 마흔다섯, 약 2만 줄)는 화면의 동작과 모델을 잇는 자리가 많아, 어떤 사람의 동작(메뉴, 단추, 키, AI 조작)이 어느 파일에서 처리되는지 찾기 어렵다.

## 목표

`docs/architecture/code-map/app.md`를 새로 쓴다.

1. **크레이트 스물셋.** 모델: `hbs_workspace`, `hbs_station`, `hbs_runs`, `hbs_assist`. UI: `hbs_ui`, `hbs_shell`, 뷰 열여섯(`hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_explorer`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_settings`, `hbs_view_bench`, `hbs_view_dut`, `hbs_view_packs`, `hbs_view_monitor`, `hbs_view_run`, `hbs_view_results`, `hbs_view_conversation`, `hbs_view_review`, `hbs_view_welcome`), 조립 `hbstudio`. 꼴은 공통 판단의 "코드 지도의 꼴"이다.
2. **뷰마다 더할 것:** 어느 패널이나 창이고 어디(dock 자리, 모달, 창)에 놓이는지, 그리는 스냅샷이 어느 모델에서 오는지, 내는 사건이나 동작이 무엇인지.
3. **`hbs_ui` 키트의 부품 표:** 부품마다 파일, 쓰는 뷰. 테마와 치수(`UiMetrics` 등)와 아이콘·글꼴의 자리, 두 언어의 화면 문구가 어디에 있고 새 문구를 어떻게 더하는지(코드가 하는 방식 그대로).
4. **`hbstudio` 조립의 동작 색인:** 셸의 명령(팔레트와 키맵에 등록된 동작)마다 등록하는 파일과 처리하는 파일. AI 조작(계약 59의 동작)이 조립의 어느 파일에서 사람의 명령과 같은 길로 가는지. 시작할 때의 순서(`main`에서 창이 뜨기까지 무엇을 만들고 잇는지).

파일 머리에 모델·UI 계층의 공통 사항을 짧게 둔다: 이 계층이 지키는 것(뷰는 스냅샷으로 그리고 render 안에서 계산하지 않음, 1 ms를 넘는 일은 백그라운드, 가상화한 고정 높이 행, 뷰끼리 서로 모름, 새 패널은 뷰 크레이트 하나와 등록 한 줄), 스물셋 크레이트의 의존 그림(Mermaid, 사각 노드).

## 판단 (주도 세션)

1. 공통 판단 1~10을 따른다.
2. 다른 계층의 크레이트는 이 파일에서 이름과 링크로만 부른다. 그 절은 `pure.md`(DOC-MAP1)와 `io.md`(DOC-MAP2)가 쓴다. 링크는 `io.md#hbs_engine_client`처럼 걸어 둔다(같은 때 다른 꾸러미가 쓰는 파일이다).
3. 프로세스 사이의 흐름과 사용자 동작의 처음부터 끝까지의 흐름은 `docs/architecture/runtime.md`(DOC-RUN)가 쓴다. 이 파일은 그 흐름의 코드가 어느 파일에 있는지를 쓴다.
4. 화면의 모양과 낱말은 `docs/spec/ux.md`가 규범이다. 옮겨 적지 않고 절로 링크한다.
5. 화면을 띄우거나 읽지 않는다(AGENTS.md 4절). 코드와 창 없는 시험만 읽는다.

## 필독

- `AGENTS.md`(Rev 18), 공통 판단 `DOC-SET\common.md`
- `docs/design/10-ui.md`, `docs/design/11-modules.md`, `docs/architecture/overview.md`
- `docs/architecture/interfaces.md`의 표, 스물셋 크레이트의 계약 문서(`docs/interfaces/hbs_ui.md`, `hbs_shell.md`, `hbstudio.md`, `hbs_view_*.md`, 모델 넷), `docs/interfaces/hbs_control_mcp.md`(동작 목록)
- `docs/spec/ux.md`의 목차와 1~3절
- 스물셋 크레이트의 `Cargo.toml`, `src/`, `tests/`

## 범위

`scope.txt`의 경로 하나다. 코드와 다른 문서는 읽기만 한다.

## 수용 기준

1. `docs/architecture/code-map/app.md`가 있고 스물셋 크레이트마다 공통 꼴의 절 여섯 칸이 있다. 뷰 열여섯마다 목표 2의 셋이 있다. 키트의 부품 표와 조립의 동작 색인이 있다.
2. 각 크레이트의 모듈 표가 그 크레이트 `src/`의 `.rs` 파일을 빠짐없이 다룬다(폴더로 묶었으면 그 파일이 모두 그 줄에 든다). 조립의 동작 색인이 셸에 등록된 동작을 빠짐없이 다룬다. 확인 방법과 결과를 보고에 적는다.
3. 문서의 경로와 식별자가 모두 기준 트리에 있다(공통 판단 2). 상대 링크가 모두 저장소의 파일과 절을 가리킨다. 아직 없는 다른 문서(`pure.md`, `io.md`, `README.md`, `runtime.md`)로 가는 링크는 예외로 적는다.
4. 규범과 코드가 다른 곳을 찾았으면 보고에 적었다(공통 판단 3).
5. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-MAP3\report.md`

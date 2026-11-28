# DOC-RUN 실행 구조: 지금 트리가 실제로 도는 방식 (글만, N)

## 문제

공통 판단 `D:\hbstudio-wt\coord\packages\DOC-SET\common.md`의 "무엇이 이미 있고 무엇이 없는가"를 본다. `docs/architecture/overview.md`는 지켜야 할 규칙만 적고, 설계 7장과 9장, 계약 문서들은 각자의 몫만 적는다. 앱이 돌 때 어떤 프로세스가 떠 있고, 그것들이 어떤 통로로 무엇을 주고받고, 사용자의 동작 하나가 어느 크레이트들을 어떤 차례로 지나고, 무엇이 디스크의 어디에 남는지를 한데 적은 문서가 없다.

## 목표

`docs/architecture/runtime.md`를 새로 쓴다. 다루는 것:

1. **프로세스와 실행 파일.** `hbstudio.exe`, `hbs.exe`(엔진과 명령줄), `hbs-sim.exe`, 드라이버 실행 파일, AI 에이전트 프로세스, 지식 MCP 서버, 조작 MCP 서버. 누가 누구를 띄우는지, 무엇을 인자로 넘기는지(argv의 꼴), stdio를 어떻게 쓰는지, 수명과 끝(상대가 죽거나 EOF가 오면 각 쪽이 하는 일). 그림 하나(Mermaid, 사각 노드).
2. **통로와 프로토콜.** 앱과 엔진 사이의 제어 통로, 엔진과 어댑터 사이의 장비 프로토콜(묶음 A~D), 지식 MCP, 조작 MCP와 이름 있는 파이프, 에이전트와의 ACP. 통로마다: 양 끝의 크레이트, 바이트의 꼴(줄 단위 JSON-RPC 같은 것), 흐름 제어와 한도, 계약 문서와 기준 대화록의 자리.
3. **스레드와 실행기.** 프로세스마다 어떤 스레드가 있고 무엇을 하는지(gpui의 포그라운드와 백그라운드 실행기, 엔진과 어댑터의 스레드, 통로마다의 스레드). 비동기 런타임이 없다는 것과 그 대신 쓰는 것.
4. **주요 흐름.** 사용자의 동작 하나가 처음부터 끝까지 지나는 크레이트와 그 차례(그림이나 번호 목록): 폴더 열기와 분석, 편집과 저장, 검사(문제 패널과 `hbs check`), 시뮬레이션 실행, 벤치 실행(무장, 가드, 안전 계획, 정지와 두 번째 정지), 디버그 세션, 모니터, 결과와 기록 읽기와 내보내기, 팩 설치와 허용과 적합성, AI 대화 한 턴과 변경 검토, AI 조작 한 건(승인 카드와 설정 11, 벤치 실행의 사람 확인). 흐름마다 그 규범(설계 절, 계약)으로 링크한다.
5. **디스크 위의 상태.** 프로젝트 폴더에 무엇이 있는지(테스트, 프로필, 벤치, 팩, 기록 폴더), 실행 기록 하나의 폴더 구성, PC 단위 저장(`%LOCALAPPDATA%\hbstudio\…`의 신뢰 기록, 허가, 장비 잠금, 통전 기록부, 사용자 팩 자리), 설정과 세션 복원의 파일, AI 대화의 사본 폴더. 무엇을 누가 쓰고 누가 읽는지.
6. **빌드와 설치 배치.** 무엇을 빌드하면 어떤 실행 파일이 어디에 생기는지, 앱이 곁에서 찾는 것(엔진, 시뮬레이터, 드라이버, `packs`)과 찾는 규칙, 두 셸(PowerShell, cmd.exe)의 준비와 빌드 입구. 소스 빌드에서 앱 실행 폴더를 만드는 길이 있는지 없는지를 코드대로 적는다.
7. **시간과 시계.** 가상 시계와 벽시계가 어디서 쓰이는지, 기록의 시각에 붙는 시계 이름.

## 판단 (주도 세션)

1. 공통 판단 1~10을 따른다.
2. 흐름의 코드 위치는 크레이트와 대표 파일까지만 적는다. 크레이트 안의 파일마다의 지도는 `docs/architecture/code-map/`의 `pure.md`, `io.md`, `app.md`(같은 때 다른 꾸러미가 쓴다)가 쓴다. 링크는 `code-map/io.md#hbs_link`처럼 걸어 둔다.
3. 규칙(DR, I 번호)은 `overview.md`가 규범이다. 흐름이 그 규칙을 어디서 지키는지만 번호로 가리킨다.
4. 프로세스를 띄우거나 앱을 실행해 보지 않는다(AGENTS.md 3·4절). 코드, 시험, 기준 대화록을 읽어서 쓴다.

## 필독

- `AGENTS.md`(Rev 18), 공통 판단 `DOC-SET\common.md`
- `docs/architecture/overview.md`, `docs/design/07-engine.md`, `docs/design/08-debugging.md`, `docs/design/09-ai.md`, `docs/design/04-packs.md`의 수명주기와 신뢰
- `docs/architecture/interfaces.md`의 표와 묶음 동결 절, 계약 문서 `hbs_rpc.md`, `hbs_wire.md`, `hbs_link.md`, `hbs_engine_client.md`, `hbs_cli.md`, `hbs_simhost.md`가 있으면 그것, `hbs_agent.md`, `hbs_knowledge_mcp.md`, `hbs_control_mcp.md`, `hbs_assist.md`, `hbs_run_store.md`, `hbs_machine_store.md`, `hbs_files.md`, `hbstudio.md`
- `docs/process/setup.md`, `tools/README.md`의 처음 절들, `ops\`
- 그 크레이트들의 `src/`(특히 `main.rs`와 프로세스를 띄우는 자리)

## 범위

`scope.txt`의 경로 하나다. 코드와 다른 문서는 읽기만 한다.

## 수용 기준

1. `docs/architecture/runtime.md`가 있고 목표 1~7의 절이 있다. 목표 4의 흐름 열하나가 모두 있다.
2. 프로세스마다 띄우는 쪽의 코드 자리(크레이트와 파일)가 적혔다. 통로마다 양 끝의 크레이트와 계약 문서가 적혔다.
3. 문서의 경로와 식별자가 모두 기준 트리에 있다(공통 판단 2). 상대 링크가 모두 저장소의 파일과 절을 가리킨다. 아직 없는 코드 지도 파일로 가는 링크는 예외로 적는다.
4. 규범과 코드가 다른 곳을 찾았으면 보고에 적었다(공통 판단 3).
5. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-RUN\report.md`

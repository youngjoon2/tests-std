# DOC-MAP2 코드 지도: IO 크레이트, 창 없는 실행 파일, 시험 도구, 데이터 폴더 (글만, N)

## 문제

공통 판단 `D:\hbstudio-wt\coord\packages\DOC-SET\common.md`의 "무엇이 이미 있고 무엇이 없는가"를 본다. IO 계층 열둘, 창 없는 실행 파일 다섯, 개발 전용 `hbs_testkit`(약 15만 줄)이 어떤 파일로 나뉘고 어디서 무엇을 하는지 적은 문서가 없다. 시험과 실행이 읽는 데이터 폴더(`packs/`, `templates/`, `conformance/`, `fixtures/`)에도 지도가 없다.

## 목표

`docs/architecture/code-map/io.md`를 새로 쓴다.

1. **크레이트 열여덟.** IO: `hbs_rpc`, `hbs_wire`, `hbs_files`, `hbs_run_store`, `hbs_machine_store`, `hbs_link`, `hbs_engine_client`, `hbs_adapter`, `hbs_transport`, `hbs_agent`, `hbs_knowledge_mcp`, `hbs_control_mcp`. 실행 파일: `hbs_cli`(`hbs.exe`), `hbs_simhost`(`hbs-sim.exe`와 그 밖의 바이너리), `hbs_driver_std`, `hbs_driver_gdb`, `hbs_driver_t32`. 개발 전용: `hbs_testkit`. 꼴은 공통 판단의 "코드 지도의 꼴"이다. 실행 파일은 `Cargo.toml`의 `[[bin]]`마다 이름, 진입점, 하위 명령이나 인자의 표를 더한다(`hbs.exe`의 하위 명령은 모두, 각 하위 명령을 구현하는 파일과 함께).
2. **데이터 폴더.** `packs/std`(팩의 구조, 타입 파일, `csv-map.toml`), `templates/`(폴더마다 한 줄, 누가 어디에 싣는지), `conformance/`(벡터 파일마다 한 줄, 누가 읽는지), `fixtures/`(`s1`~`s10` 폴더마다 무엇이 들었고 어느 크레이트의 시험이 쓰는지. 규칙은 `fixtures/README.md`로 링크). 각 폴더를 고칠 때의 규칙(기준 파일을 다시 만드는 것은 계약 변경 꾸러미뿐이라는 것 같은)을 적는다.

파일 머리에 IO 계층과 실행 파일의 공통 사항을 짧게 둔다: 이 계층이 지키는 것, 프로세스 띄우기와 장비 통신이 허락된 크레이트(DR-3), 전송 필드 이름의 자리(DR-5), 열여덟 크레이트의 의존 그림(Mermaid, 사각 노드).

## 판단 (주도 세션)

1. 공통 판단 1~10을 따른다.
2. 다른 계층의 크레이트는 이 파일에서 이름과 링크로만 부른다. 그 절은 `pure.md`(DOC-MAP1)와 `app.md`(DOC-MAP3)가 쓴다. 링크는 `pure.md#hbs_engine`처럼 걸어 둔다(같은 때 다른 꾸러미가 쓰는 파일이다).
3. 프로세스 사이의 흐름(누가 누구를 띄우고 어떤 통로로 말하는지)은 `docs/architecture/runtime.md`(DOC-RUN)가 쓴다. 이 파일은 그 흐름의 코드가 어느 파일에 있는지를 쓴다.
4. 계약 문서를 읽고, 모듈이 계약의 어느 절을 구현하는지 가리킨다. 계약의 글을 옮겨 적지 않는다. 전송 필드의 목록(`tools/policy/wire-fields.txt`, `wire-keys.txt`)을 옮겨 적지 않고 가리킨다.

## 필독

- `AGENTS.md`(Rev 18), 공통 판단 `DOC-SET\common.md`
- `docs/design/11-modules.md`, `docs/architecture/overview.md`
- `docs/architecture/interfaces.md`의 표, 열여덟 크레이트의 계약 문서, `docs/interfaces/conformance.md`, `docs/interfaces/demo-pack.md`
- `docs/interfaces/hbs_cli.md`(하위 명령), `fixtures/README.md`
- `tools/README.md`의 "Layer policy", "Forbidden APIs", "Scans" 절, `tools/policy/layers.json`
- 열여덟 크레이트의 `Cargo.toml`, `src/`, `tests/`. `packs/`, `templates/`, `conformance/`, `fixtures/`

## 범위

`scope.txt`의 경로 하나다. 코드와 다른 문서는 읽기만 한다.

## 수용 기준

1. `docs/architecture/code-map/io.md`가 있고 열여덟 크레이트마다 공통 꼴의 절 여섯 칸이 있다. 실행 파일은 바이너리 표가 있고, `hbs.exe`의 하위 명령이 모두 구현 파일과 함께 있다.
2. 각 크레이트의 모듈 표가 그 크레이트 `src/`의 `.rs` 파일을 빠짐없이 다룬다(폴더로 묶었으면 그 파일이 모두 그 줄에 든다). 데이터 폴더 넷의 첫 단 하위 폴더와 파일이 모두 다뤄진다. 확인 방법과 결과를 보고에 적는다.
3. 문서의 경로와 식별자가 모두 기준 트리에 있다(공통 판단 2). 상대 링크가 모두 저장소의 파일과 절을 가리킨다. 아직 없는 다른 문서(`pure.md`, `app.md`, `README.md`, `runtime.md`)로 가는 링크는 예외로 적는다.
4. 규범과 코드가 다른 곳을 찾았으면 보고에 적었다(공통 판단 3).
5. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-MAP2\report.md`

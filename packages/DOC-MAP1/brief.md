# DOC-MAP1 코드 지도: 순수 크레이트 (글만, N)

## 문제

공통 판단 `D:\hbstudio-wt\coord\packages\DOC-SET\common.md`의 "무엇이 이미 있고 무엇이 없는가"를 본다. 순수 계층 크레이트 열(약 10만 줄)이 어떤 파일로 나뉘고 어디서 무엇을 하는지 적은 문서가 없다. 설계 11장은 크레이트마다 책임 한 줄뿐이다.

## 목표

`docs/architecture/code-map/pure.md`를 새로 쓴다. 다루는 크레이트는 순수 계층 열이다: `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_sim`, `hbs_debug`(순서는 `AGENTS.md` 5절 1번의 의존 순서). 꼴은 공통 판단의 "코드 지도의 꼴"이다.

파일 머리에 순수 계층의 공통 사항을 짧게 둔다: 이 계층이 지키는 것(외부 크레이트, IO, 시계, 스레드 없음, 금지 API가 시험 코드에도 적용됨), 그것을 보는 gate 규칙의 위치(`tools/policy/layers.json`, `tools/README.md`의 해당 절), 열 크레이트의 의존 그림(Mermaid, 사각 노드).

## 판단 (주도 세션)

1. 공통 판단 1~10을 따른다.
2. 다른 계층의 크레이트는 이 파일에서 이름과 링크로만 부른다. 그 크레이트의 절은 `io.md`(DOC-MAP2)와 `app.md`(DOC-MAP3)가 쓴다. 링크는 `io.md#hbs_wire`처럼 걸어 둔다(같은 때 다른 꾸러미가 쓰는 파일이다).
3. 계약 문서(`docs/interfaces/hbs_<크레이트>.md`)를 읽고, 코드의 모듈이 계약의 어느 절을 구현하는지 가리킨다. 계약의 글을 옮겨 적지 않는다.

## 필독

- `AGENTS.md`(Rev 18), 공통 판단 `DOC-SET\common.md`
- `docs/design/11-modules.md`, `docs/architecture/overview.md`
- `docs/architecture/interfaces.md`의 표, 열 크레이트의 계약 문서
- `tools/README.md`의 "Layer policy"와 "Forbidden APIs" 절, `tools/policy/layers.json`
- 열 크레이트의 `Cargo.toml`, `src/`, `tests/`

## 범위

`scope.txt`의 경로 하나다. 코드와 다른 문서는 읽기만 한다.

## 수용 기준

1. `docs/architecture/code-map/pure.md`가 있고 열 크레이트마다 공통 꼴의 절 여섯 칸이 있다.
2. 각 크레이트의 모듈 표가 그 크레이트 `src/`의 `.rs` 파일을 빠짐없이 다룬다(큰 폴더를 한 줄로 묶었으면 그 폴더의 파일이 모두 그 줄에 든다). 확인 방법과 결과를 보고에 적는다.
3. 문서의 경로와 식별자가 모두 기준 트리에 있다(공통 판단 2). 상대 링크가 모두 저장소의 파일과 절을 가리킨다. 아직 없는 다른 지도 파일(`io.md`, `app.md`, `README.md`)로 가는 링크는 예외로 적는다.
4. 규범과 코드가 다른 곳을 찾았으면 보고에 적었다(공통 판단 3).
5. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-MAP1\report.md`

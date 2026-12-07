# 접점 등록부

크레이트 사이의 계약 목록이다. 이행 계획은 단계를 시작하기 전에 그 단계의 계약을 먼저 병합하고, 그 뒤에 병렬로 구현한다([설계 12장](../design/12-migration.md)). 이 문서는 어떤 계약이 어느 단계 앞에 있어야 하는지, 설명 문서가 어디에 사는지, 지금 상태가 무엇인지를 적는다. 주도 세션이 고치고, 계약이 병합되거나 동결될 때마다 상태를 바꾼다.

## 1. 계약이란

계약(접점)은 한 크레이트가 다른 크레이트에 내보이는 약속이다. 계약 하나는 세 가지로 이뤄진다.

| 구성 | 내용 |
|---|---|
| 설명 문서 | `docs\interfaces\<이름>.md`. 무엇을 보장하는지, 호출자가 가정하면 안 되는 것, 설계의 어느 절에서 왔는지 |
| 컴파일되는 골격 | 타입과 trait뿐이다. 본문이 필요한 곳은 "이 단계에 없음"이라는 타입 있는 오류 하나를 돌려준다. 전체 gate가 단계 끝에서 그 오류를 금지한다 |
| fixture | 손으로 만든 값이다. 빌더로 만들고 상류 로직을 부르지 않는다. 그래서 하류 꾸러미의 시험이 상류 구현을 기다리지 않는다 |

규칙:

- 계약의 초안은 에이전트가 쓰고 주도 세션이 수락한다.
- 계약을 병합하는 커밋이 그 크레이트를 뿌리 매니페스트, lock 파일, gate의 계층 정책에 넣는다. 병렬 worktree는 그 파일들을 건드리지 않는다.
- 그 파일들(뿌리 `Cargo.toml`, `Cargo.lock`, `tools\policy\layers.json`)을 크레이트를 들일 때 고치는 것은 계약 꾸러미의 에이전트다. 그 꾸러미의 범위 파일이 이 파일들을 `protected`로 정확히 적는다. 주도 세션은 수락하고 병합한다. 그런 꾸러미는 한 번에 하나만 돈다. 크레이트를 들이지 않는 정책 조정은 주도 세션이 직접 커밋한다([lead.md](../process/lead.md) 10절).
- 계약이 병합되기 전에는 그 계약에 기대는 꾸러미를 시작하지 않는다.
- 병합된 계약을 바꾸는 일은 계약 변경 꾸러미로만 한다. 기능 꾸러미 안에 계약 변경을 끼워 넣지 않는다. 기준 파일을 다시 만드는 것도 계약 변경 꾸러미뿐이다.
- 프로토콜 계약의 규범은 손으로 쓴 기준 대화록과 타입별 적합성 벡터다. 전송 필드 이름은 `hbs_wire`에만 있다([overview.md](overview.md) DR-5).
- 남의 계약에서 바꿀 것이 있으면 직접 고치지 않고 보고서에 요청한다.

## 2. 상태

| 상태 | 뜻 |
|---|---|
| 계획 | 이행 계획이 이름을 적었다. 문서와 골격이 아직 없다 |
| 골격 병합 | 설명 문서, 컴파일되는 골격, fixture가 main에 있다. 하류 꾸러미를 시작할 수 있다. 실제 소비자가 써 보는 동안 계약 변경 꾸러미로 고칠 수 있다 |
| 동결 | 실제 소비자가 써 본 뒤 굳혔다. 바꾸려면 계약 변경 꾸러미와 주도 세션의 결정이 필요하다. 기준 파일의 판 필드가 오른다 |

## 3. 계약 목록

번호는 다시 쓰지 않는다. 59는 7단계 뒤의 AI 조작(3.7절)이다. 2단계 개선(3.8절), 키보드 단축키(3.9절), 슬롯 기준 시간(3.10절), 디버거 팩의 적합성 상대(3.11절), 그 밖의 개선 물결의 넓힘(3.12절)은 새 번호 없이 앞 계약을 넓힌다. 1~12는 피벗 전 등록부의 번호다. 3, 4, 10만 남았고 나머지 크레이트는 `legacy\`로 갔다가 3단계 끝에 지웠다. 6단계가 셋(`hbs_agent`, `hbs_knowledge_mcp`, `hbs_view_conversation`)을 새 계약으로 가져왔고 `legacy\`는 7단계에 없어졌다(원천은 태그 `pre-pivot`). 새 계약은 13부터다. 43~47은 1단계의 계약이지만 나중에 더해서 번호가 뒤다(ADR 0024). 48~50은 2단계의 계약이고 같은 까닭으로 번호가 뒤다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)의 F). 51~58은 3단계의 계약이고 같은 까닭으로 번호가 뒤다([ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 B). "문서" 칸은 `docs\interfaces\` 아래의 파일이고, 계약이 병합될 때 생긴다.

### 3.1 유지한 계약

| # | 계약 | 크레이트 | 문서 | 상태 | 쓰는 쪽 |
|---|---|---|---|---|---|
| 3 | 위젯 키트와 테마 | `hbs_ui` | [hbs_ui.md](../interfaces/hbs_ui.md) | 동결(피벗 전에 병합한 표면). 보장은 4.3절 | 셸, 모든 뷰 |
| 4 | 셸과 패널 등록 | `hbs_shell` | [hbs_shell.md](../interfaces/hbs_shell.md) | 동결(피벗 전에 병합한 표면). 보장은 4.4절 | 모든 뷰, 실행 파일 |
| 10 | 프로세스, 줄 단위 JSON-RPC, stdio MCP 클라이언트 | `hbs_rpc` | [hbs_rpc.md](../interfaces/hbs_rpc.md) | 동결(피벗 전에 병합한 표면). 보장은 4.10절. 계약 20과 29a가 넓혔고 3단계의 31(단위 33a의 kick 칸 포함)이 넓힌다 | 일반 의존으로 쓰는 여덟: 엔진 호스트(`hbs_cli`, `hbs_link`), 엔진 클라이언트(`hbs_engine_client`), 시뮬레이터 호스트(`hbs_simhost`), 어댑터 런타임(`hbs_adapter`), 에이전트 백엔드(`hbs_agent`), 지식 통로(`hbs_knowledge_mcp`), AI 조작 통로(`hbs_control_mcp`) |

세 계약은 아래의 새 계약(20, 28, 29a, 31과 33a, 46, 48, 55)으로 넓어진다. 넓히는 꾸러미는 같은 문서를 고친다.

### 3.2 1단계 앞: 창 없는 최소 줄기

| # | 계약 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 13 | `hbs_text`의 표면과 id 보장 | `hbs_text` | `hbs_text.md` | 골격 병합 |
| 14 | 단위와 값 | `hbs_schema` | `hbs_schema.md` | 골격 병합 |
| 15 | 문법 부분집합, 조건 문법, 말뭉치 | `hbs_script` | `hbs_script.md` | 골격 병합 |
| 16 | DUT 프로필과 시뮬레이션 모델 스키마의 부분집합 | `hbs_bench`, `hbs_files` | `hbs_bench.md` | 골격 병합 |
| 17 | 쌍둥이가 든 `supply@1` 타입 파일 | `hbs_catalog`, `std` 팩 | `hbs_catalog.md` | 골격 병합 |
| 18 | 프로토콜 묶음 A와 가상 시간 규약 | `hbs_wire` | `hbs_wire.md` | 동결(2026-11-21, 1단계 끝) |
| 19 | 기록 핵심과 가릴 머리 필드 목록 | `hbs_record`, `hbs_run_store` | `hbs_record.md` | 동결(2026-11-21, 1단계 끝) |
| 20 | 장비용 `hbs_rpc`: 서버 루프, 기한 있는 대기, 한도 있는 회수, 우선순위 칸, 스레드 모델 | `hbs_rpc` | `hbs_rpc.md`(계약 10을 넓힌다) | 골격 병합 |
| 21 | 입력 전달 규칙: 실행은 저장된 파일의 경로와 다이제스트로 받는다 | `hbs_cli`, `hbs_engine` | `hbs_cli.md` | 골격 병합 |
| 43 | 계획 IR의 부분집합 | `hbs_plan` | `hbs_plan.md` | 골격 병합 |
| 44 | 쌍둥이 모델과 시뮬레이션 호스트의 부분집합 | `hbs_sim`, `hbs_simhost` | `hbs_sim.md` | 골격 병합 |
| 45 | 작업공간 서비스의 문서 부분 | `hbs_workspace` | `hbs_workspace.md` | 골격 병합 |
| 46 | 편집기 최소 기능의 위젯 몫, 문서 탭, 명령 팔레트 | `hbs_ui`, `hbs_shell` | `hbs_ui.md`, `hbs_shell.md`(계약 3과 4를 넓힌다). 기능 목록은 [ux.md](../spec/ux.md) 4절 | 골격 병합 |
| 47 | 한도 있는 감독기 | `hbs_testkit` | `hbs_testkit.md` | 골격 병합 |

- 크레이트는 계약 커밋으로만 작업공간에 들어온다. 그래서 1단계의 꾸러미가 만드는 크레이트마다 그것을 들이는 1단계 계약이 있다: text 13, schema 14, script 15, bench와 files 16, catalog 17, wire 18, record와 run_store 19, rpc 20, cli와 engine 21, plan 43, sim과 simhost 44, workspace 45, ui와 shell 46, testkit 47.
- 2단계에서 계약 24가 17과 44를, 25가 43을, 27이 45를, 48이 4와 46을, 50이 21의 명령줄 몫을 넓힌다. 계약 13은 줄을 옮겨도 `LineId`를 지키는 추가로 넓어진다(꾸러미 S2-C의 계획 OD-35). 편집기 최소 기능의 나머지(완성, 진단, outline)는 계약 28에 남는다.
- 1단계 물결 1의 프로세스 시험은 계약 47의 감독기 아래에서 돈다.
- `std` 팩의 자리는 계약 17이 정했다([hbs_catalog.md](../interfaces/hbs_catalog.md) 8절).
- 1단계의 G 차선 꾸러미를 시작하기 전에 Zed 기준 참고서에 에디터, 문서 탭, 명령 팔레트의 절을 더했다([zed-reference.md](../spec/zed-reference.md) 8~11절).
- 1단계가 끝나 묶음 A(계약 18)와 기록 핵심(계약 19)을 동결했다(2026-11-21). 그 뒤에 자라는 규칙은 5절에 있다.

### 3.3 2단계 앞: 언어 전체와 첫 실행 가능한 앱

| # | 계약 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 22 | 문법 전체와 6.6절의 의미 표. 말뭉치: 시나리오 S1~S3, 14장 예제, 오류 말뭉치 | `hbs_script` | `hbs_script.md`(15를 넓힌다) | 골격 병합(S2-C1) |
| 23 | TOML 스키마 전체 | `hbs_bench`, `hbs_files` | `hbs_bench.md`, `hbs_files.md` | 골격 병합(S2-C2) |
| 24 | 쌍둥이가 든 타입 파일 전부 | `hbs_catalog`, `hbs_sim`, `std` 팩 | `hbs_catalog.md`, `hbs_sim.md`(17과 44를 넓힌다) | 골격 병합(S2-C2). `hbs_sim.md` 17~27절(시뮬레이터 호스트 몫)은 S2-C3 |
| 25 | 계획 IR 전체 | `hbs_plan` | `hbs_plan.md`(43을 넓힌다) | 골격 병합(S2-C3 3a, 행 h1). 검사 fixture(행 h2)는 3b |
| 26 | 레지스트리 스냅샷 | `hbs_catalog` | `hbs_catalog.md` | 골격 병합(S2-C2) |
| 27 | 작업공간 서비스 전체 | `hbs_workspace` | `hbs_workspace.md`(45를 넓힌다) | 행 a 골격 병합(S2-CGb1), 행 a2 골격 병합(S2-CGb2). 행 b 골격 병합(S2-CGb3) |
| 28 | 편집기 최소 기능의 나머지: 완성, 진단, outline(`hbs_view_source`) | `hbs_ui`, `hbs_view_source` | `hbs_ui.md`(계약 3을 넓힌다). 목록은 [ux.md](../spec/ux.md) 4절 | 키트 몫 골격 병합(S2-CGa). 뷰 몫 1부 골격 병합(S2-CGc1), 2부 골격 병합(S2-CGc2) |
| 29 | 프로토콜 묶음 B | `hbs_wire`, `hbs_rpc`(29a), `hbs_record`·`hbs_run_store`(29c), `hbs_engine`, `hbs_simhost`, `hbs_cli` | `hbs_wire.md`, `hbs_rpc.md` | 동결(2026-11-22, 2단계 끝) |
| 30 | 바깥 팩 fixture 1부(`demo` 팩: 이름공간 타입과 쌍둥이, 그룹 명령) | 없음(팩 파일 폴더) | `demo-pack.md` | 골격 병합(S2-C2) |
| 48 | 셸의 2단계 추가분: 파일 찾기의 겹창, 창 닫기 확인, 질문, 알림, 키 둘(`ctrl-p`, `ctrl-,`), 활성 탭을 다시 누를 때의 포커스, 배치 상태의 글 | `hbs_shell` | `hbs_shell.md`(계약 4와 46을 넓힌다) | 골격 병합 |
| 49 | 첫 실행 가능한 앱: 프로젝트 트리, 설정 창, 조립 | `hbs_view_explorer`, `hbs_view_settings`, `hbstudio` | `hbs_view_explorer.md`, `hbs_view_settings.md`, `hbstudio.md` | 1부 골격 병합(S2-CGc1), 2부 골격 병합(S2-CGc2) |
| 50 | 2단계의 명령줄과 적재: `hbs fmt`, `hbs check`, `hbs plan`, 여러 테스트 파일과 `--test`·`--tag`를 받는 `hbs run`, 팩 위치와 레지스트리의 적재, 시뮬레이터에 주는 입력 | `hbs_cli` | `hbs_cli.md`(계약 21의 명령줄 몫을 넓힌다) | 골격 병합(S2-C3) |

- 48~50의 번호는 [ADR 0028](../adr/0028-stage-2-contract-decisions.md)의 F가 정했다. 두 계약 계획이 작업 번호 48을 서로 다른 계약에 썼고, G 차선의 48과 49가 그대로 서고 N 차선의 명령줄 계약이 50이 됐다. 모든 지시와 문서가 이 번호를 쓴다.
- 계약 50은 시뮬레이터를 띄우는 인자(계약 29의 `hbs_sim.md` 몫)와 실행 입력 다이제스트의 줄(계약 26의 `hbs_files.md` 몫)을 가리키고 쓰지 않는다. 시뮬레이터 호스트와 `hbs_cli`가 스트림을 다루는 몫은 계약 29에 있다.
- 계약 30은 팩 파일이 든 폴더이고 크레이트가 아니다. `hbs_testkit`의 것이 아니다. testkit은 어떤 `hbs_` 크레이트에도 의존하지 않고 제품 지식을 갖지 않는다. 폴더의 자리는 2단계의 계약 꾸러미가 정한다. 계약 17이 1단계에서 `std` 팩의 자리를 정하는 것과 같은 규칙이다.
- G 차선의 첫 계약 꾸러미(S2-CGa) 앞에 Zed 기준 참고서([zed-reference.md](../spec/zed-reference.md))에 2단계 화면의 절 여섯을 더했다: 완성, 편집기 안의 진단, outline, 프로젝트 패널의 트리, 파일 찾기, 세션 복원과 경로 창(참고서 12~17절, 2단계 G 차선과의 대응은 18절, 꾸러미 S2-Z1). 그 꾸러미가 키 표와 파일 찾기의 규칙을 정했기 때문이다. 에디터, 문서 탭, 명령 팔레트의 절은 1단계의 G 차선 꾸러미 앞에 더했다(3.2절). 참고서는 접점 문서가 아니라 화면의 근거 자료다.
- 2단계 끝에 묶음 B를 동결했다(2026-11-22, 5절).

### 3.4 3단계 앞: 엔진 완성과 안전 관문

| # | 계약 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 31 | `SafeOnEof` 종료 정책과 장비 연결의 넓힘(감싼 Job의 확인, 프로세스 신원, B8의 여유 칸, 보내는 쪽 거절의 두 갈래). 단위 33a(kick 칸)를 함께 쓴다 | `hbs_rpc` | `hbs_rpc.md`(계약 10과 20을 넓힌다) | 골격 병합(3단계, main `ed33cd2`) |
| 32 | 장비, 시계, 통신의 trait. 단위 셋: 32a 엔진의 3단계 표면(세 세션 모양, 무장, 사다리, 관문 목록), 32b 어댑터 호스팅, 32c 통신 | `hbs_engine`(32a), `hbs_link`(32b), `hbs_transport`(32c) | `hbs_engine.md`와 `safety-gate.md`(32a), `hbs_link.md`(32b), `hbs_transport.md`(32c) | 골격 병합(3단계, main `5e0d66c`) |
| 33 | 제어 메시지와 장비 쪽 묶음 C. 단위: 33b 장비 쪽, 33c 제어, 33d 엔진 클라이언트, 33e 기준(대화록과 대본). 디버그 메시지와 `driver.discover`는 3단계에 없다(5절) | `hbs_wire`, `hbs_engine_client` | `hbs_wire.md`, `hbs_engine_client.md` | 동결(2026-11-23, 3단계 끝. 기록은 `hbs_wire.md` 14.2절) |
| 34 | 적합성 벡터와 제품 어댑터 런타임. 단위: 34r 런타임, 34c 적합성(벡터 모델과 복호, 판정, 능력별 수준, 보고서. 실행기와 `[sim]` 상대와 함께), 벡터 데이터 | `hbs_adapter`(34r), `hbs_link`(34c) | `hbs_adapter.md`, `conformance.md` | 골격 병합(3단계, main `5e0d66c`) |
| 35 | 기술 파일 모델과 템플릿 언어 | `hbs_bench`, `hbs_driver_std`, 그리고 `hbs_files`(파일 종류), `hbs_plan`(타입에 대는 검사), `hbs_catalog`(벤더 동작)의 몫 | `hbs_driver_std.md`, `hbs_bench.md`·`hbs_plan.md`·`hbs_catalog.md`의 새 절 | 골격 병합(3단계, main `5e0d66c`) |
| 36 | `hbs_station`과 `hbs_runs`의 표면(시뮬레이션 대상, 결과 몫 포함) | `hbs_station`, `hbs_runs` | `hbs_station.md`, `hbs_runs.md` | 골격 병합(3단계, main `5e0d66c`) |
| 51 | PC 단위 저장: 신뢰 기록, 적합성 결과, 허가(읽기), 장비 잠금, 통전 기록부. 앱이 부르는 읽기 전용 표면 | `hbs_machine_store` | `hbs_machine_store.md` | 골격 병합(3단계, main `5e0d66c`) |
| 52 | 3단계 명령줄: 엔진 모드, `pack test`·`enable`·`list`, `probe`, `safe`, `--bench`, `--arm`, `--image`, `--require`, 관문 전 거부 | `hbs_cli` | `hbs_cli.md`의 새 절 | 골격 병합(3단계, main `5e0d66c`) |
| 53 | 3단계 기록 몫과 arch-3: 무장·플래그·일시 정지 줄, 벤치 머리의 꼴, 묶음 B 한계 4·5·8·9를 닫는 낱말과 줄, 흐르는 fold와 기록 줄 상한, 결과의 파일 범위, 실행 폴더 나열과 입력 저장소 읽기. 계약 19와 29c를 5절의 자라는 규칙으로 넓힌다 | `hbs_record`, `hbs_wire`(기록 몫), `hbs_run_store` | `hbs_record.md`, `hbs_wire.md`의 기록 절, `hbs_run_store.md`의 새 절 | 골격 병합(3단계, main `5e0d66c`) |
| 54 | 디버그 모델: 중단점, 위치 모델 하나, 재생 표, 실행 중 조작 표 | `hbs_debug` | `hbs_debug.md` | 골격 병합(3단계, main `dd35e93`) |
| 55 | 셸의 3단계 추가분: 문서 탭의 하위 보기와 전환 컨트롤, 등록한 쪽의 대화 상자 층, 등록 패널을 보이고 활성으로 하기, 고정 키 넷(`F4`, `Shift-F5`, `Ctrl-Shift-F5`, `Ctrl-Shift-M`), 그린 글꼴 크기의 기록 | `hbs_shell` | `hbs_shell.md`(계약 4, 46, 48을 넓힌다) | 골격 병합(3단계, main `877cc8d`) |
| 56 | 단계 카드, 인자 폼과 명령 도움말. 계약 27의 4부(투영과 폼 묻기)를 함께 | `hbs_view_steps`, `hbs_view_command`, `hbs_workspace` | `hbs_view_steps.md`, `hbs_view_command.md`, `hbs_workspace.md`의 새 절 | 골격 병합(3단계, main `5e0d66c`) |
| 57 | 문제 패널과 다이어그램 | `hbs_view_problems`, `hbs_view_diagram` | `hbs_view_problems.md`, `hbs_view_diagram.md` | 골격 병합(3단계, main `5e0d66c`) |
| 58 | 실행 패널과 결과 | `hbs_view_run`, `hbs_view_results` | `hbs_view_run.md`, `hbs_view_results.md` | 골격 병합(3단계, main `5e0d66c`) |

- 51~58은 두 계약 계획의 작업 번호였고 [ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 B가 정했다. 단위 이름(32a~32c, 33a~33e, 34r, 34c)도 같다. 모든 지시와 문서가 이 번호를 쓴다.
- **넓힘(번호 없음).** 13: `hbs_text`의 줄 비교(`hbs_text.md`의 새 절, S3-C4 행 t). 24·44: `hbs_sim`과 `hbs_simhost`의 결함 모드, EOF의 안전 계획, `device.cancel`(`hbs_sim.md`의 새 절, S3-C1 행 d). 25: `hbs_plan`의 폼 값, 카드·타임라인 투영, 닿는 팩 그룹 파일(`hbs_plan.md`의 새 절, S3-C4 행 p). 27: 작업공간 5부, 3단계 G의 넘김(`hbs_workspace.md`의 새 절, S3-CGd 행 d1. 4부는 56과 함께). 28·49: 조립 3부, 원문 뷰와 설정 창의 넓힘(`hbstudio.md`, `hbs_view_source.md`, `hbs_view_settings.md`, S3-CGb 행 b2). 49: 조립 4부(`hbstudio.md`, S3-CGd 행 d2). 30: 바깥 팩 fixture 2부(`demo-pack.md`의 2부 절, S3-C3b 행 f). 47: `hbs_testkit`의 결함 상대, 루프백 상대, 재생 상대의 심장박동 지시(`hbs_testkit.md` 12절, S3-C1 행 c).
- **계약 변경.** S3-CS: std 팩 개정(판 0.3.0), std가 지나야 하는 규칙(안전 동작, 놓는 동작, 쓰기 너비, 이미지 형식, 인자를 단 `start`의 거부), std 확인의 기대 표, 사용자 팩 자리, 1·2단계 기준의 재발행(`hbs_catalog.md`, `hbs_files.md`, `fixtures\README.md`. 기준 바이트를 바꾼다). S3-CB: `hbs_bench`의 순수 규칙(주소의 꼴과 정규화, 장비 신원 상태, `settings`·`target` 검사, `min_from`. `hbs_bench.md`. 기준 바이트를 바꾸지 않는다). S3-CX: 입력 한도 표, 저장 하나, import 매핑 하나, 앱 자리(`hbs_files.md`, `hbs_cli.md`의 한 문장. `hbs_workspace`의 채택은 G 차선).
- **크레이트를 들이는 일.** 3단계의 새 크레이트 열다섯(N 일곱, G 여덟)은 비계 꾸러미 S3-C0 하나가 단계 첫머리에 빈 골격으로 들이고 홀로 병합한다. 1절의 "계약을 병합하는 커밋이 그 크레이트를 넣는다"와 3.2절의 1단계 방식과 다르다([ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 A). 그 뒤의 계약 행은 뿌리 매니페스트, lock 파일, 계층 정책을 고치지 않는다.
- 3단계 끝에 묶음 C를 동결했다(2026-11-23, 5절). 4단계와 5단계가 자라는 규칙으로 더하는 멤버는 그 단계 끝에 동결한다.

### 3.5 4단계 앞: 벤치 화면과 실장비 도달

| # | 계약 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 37 | `hbs_station`과 `hbs_runs`의 전체 표면과 장벽-future 가짜 | `hbs_station`, `hbs_runs` | `hbs_station.md`, `hbs_runs.md`(36을 넓힌다) | 골격 병합(4단계, main `a216431`) |
| 38 | 상태 낱말과 4단계 화면(하위 항목: `hbs_view_bench`, `hbs_view_dut`, `hbs_view_welcome`, S3-C 판정 75절의 2). 4단계는 46·48·49도 넓혔다(모달 내용, 안전 키 `ctrl-shift-f12`, 상태 표시줄 첫 자리, 닫기 물음) | 모델 크레이트와 뷰 | [ux.md](../spec/ux.md) 3절, [glossary.md](../spec/glossary.md) 3·4장, `hbs_view_bench.md`, `hbs_view_dut.md`, `hbs_view_welcome.md` | 골격 병합(4단계, main `a216431`) |

- 같은 때에 Zed 기준 참고서에 Extensions 쪽, 환영 쪽, picker, 디버거 패널 배치의 절을 더한다. 프로젝트 패널 트리의 절은 2단계 앞에 더했다(참고서 15절, 3.3절).

### 3.6 5~7단계

설계는 5단계부터의 계약 목록을 따로 적지 않았다. 아래는 그 단계의 꾸러미 내용에서 읽은 것이고, 단계 앞의 계약 꾸러미에서 주도 세션이 확정한다.

| # | 계약 | 크레이트 | 문서 | 단계 | 상태 |
|---|---|---|---|---|---|
| 39 | 코드 명령: `command.run`과 호스트 콜백(묶음 D), Python 참조 어댑터 | `hbs_wire`, `hbs_link` | `hbs_wire.md` 32·33절 | 5 | 동결(2026-11-24, 5단계 끝. 기록은 `hbs_wire.md` 33절) |
| 40 | 디버거 드라이버: GDB RSP, TRACE32 | `hbs_driver_gdb`, `hbs_driver_t32` | `hbs_driver_gdb.md`, `hbs_driver_t32.md` | 5 | 병합(5단계, main `26af609`) |
| 41 | 지식 스냅샷 v2와 `check`, `plan` 도구 | `hbs_knowledge_mcp`, `hbs_wire` | `hbs_knowledge_mcp.md` | 6 | 병합(6단계, main `4863b65`) |
| 42 | 에이전트 백엔드(피벗 전 크레이트를 6단계에 가져왔다)와 제안 검토 | `hbs_agent`, `hbs_assist` | `hbs_agent.md`, `hbs_assist.md` | 6 | 병합(6단계, main `4863b65`) |

- 5단계 끝에 묶음 D를 동결했다(2026-11-24, 수정 회차 끝 `c388fe3`, S3-C 판정 80절의 12). 7단계에는 새 번호의 계약이 없고 앞 계약을 넓혔다: 계약 50에 더한 테스트 CSV 형식(`scenario-csv.md`, ADR 0038), 기록의 JUnit·CSV 내보내기와 `hbs export`(`hbs_record.md`, `hbs_cli.md`), 사용자 명세 `docs/spec/scenario-and-export.md`. 병합(7단계, main `fe3a27d`). 공개 안정 선언이 남았다(5장).
- 5단계는 계약 목록에 새 번호 없이 앞 계약을 넓혔다: 36·37(`hbs_station`, `hbs_runs`: 디버그 위치, 모니터, 수동 조작, 기록 삭제), 38(새 화면 `hbs_view_monitor`, `hbs_view_packs`와 ux 3절의 5단계 낱말), 46·48·49(디버거 키 여섯과 결과 패널의 기록 걷기, 팩 관리자 탭, 조립), 33의 제어 통로(디버그·모니터·수동·팩 관리 멤버, `hbs_wire.md` 33절), 51(개발 중 허용과 신원 기록), 53(정리와 격리의 기록 몫), 54(`hbs_debug`의 표는 엔진 상태 기계의 투영, 판정 80절의 7). 근거는 `D:\hbstudio-wt\coord\packages\S47-X\plan-5.md`와 판정 75~80절이다.

### 3.7 7단계 뒤: AI 조작 ([ADR 0045](../adr/0045-ai-agent-operates-the-app.md))

| # | 계약 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 59 | AI 조작 통로: 동작 표 서른다섯(등급, 같은 길, 인자, 결과, 쓸 수 없는 이유), 승인과 설정 11과 늘 허용 목록, AI 벤치 실행마다의 사람 확인, 사람이 수락했거나 쓴 내용으로만 실행(경로와 내용의 규칙), 통로(stdio MCP 서버, 이름 있는 파이프, 표, 인사, 메시지, 끝), 기록의 시작한 쪽, 돌려주는 사실의 꼴과 언어. 손 기준 `fixtures/s10/control/` | `hbs_control_mcp`(새), `hbs_wire`(`operate`, `run.start`의 `requested_by`, 머리의 `started_by`), `hbs_record`(`started_by`), `hbs_agent`(둘째 서버와 표), `hbs_assist`(카드와 승인, 새 파일의 제안), `hbstudio`(같은 길), `hbs_workspace`·`hbs_view_settings`(설정 11), `hbs_view_conversation`(카드), `hbs_view_results`·`hbs_runs`(시작한 쪽), `hbs_view_bench`(벤치 실행 확인), `hbs_view_dut`(마법사 열기), `hbs_view_review`(새 파일의 제안) | `hbs_control_mcp.md`(원문), 각 크레이트 문서의 「AI 조작」 절(`hbs_view_dut.md`와 `hbs_view_review.md`의 절은 그 일을 맡은 구현 꾸러미가 쓴다) | 골격 병합(AIC-C, main `e50fbff`). 구현 병합(AIC-W, AIC-S, AIC-M, AIC-M2, AIC-V, AIC-R, AIC-R2, AIC-A, AIC-P, AIC-F, 문서 AIC-DOC, main `5ef0d50`). 후속 병합(AIC-CLI, AIC-STALE, AIC-TGL, 문서 AIC-DOC2, AIC-CLOSE, main `01eb4ec`). 별도 검토: AIC-C, AIC-M, AIC-R, AIC-P, AIC-CLOSE |

- 계약 41의 규칙(지식 서버에는 프로세스, 네트워크, 쓰기가 없다)은 그대로다. 조작은 따로 둔 서버다.
- 계약 42의 "앱에는 AI를 위한 연결·무장·실행 호출 표면이 없다"는 계약 59가 바꾼다: AI의 조작은 사람의 명령과 같은 길이고, 무장 확인, AI 벤치 실행마다의 확인, 수락은 사람만이다. 모델 계층(`hbs_assist`)은 지금처럼 엔진에 닿지 않는다.
- 계약 33(엔진 제어)의 `run.start`에 선택 멤버 `requested_by`, 계약 53(기록)의 머리에 선택 멤버 `started_by`를 자라는 규칙(5장)으로 더한다. `PROTOCOL`과 `RECORD_VERSION`은 오르지 않는다.

### 3.8 2단계 개선: 벤치의 로컬 층, 실행 묶음, 계산 코드 명령 ([ADR 0057](../adr/0057-local-bench-layer.md)~[0059](../adr/0059-calc-code-commands.md))

새 번호 없이 앞 계약을 넓힌다. 계약은 계약 변경 꾸러미 P2-C 하나가 썼고, 구현은 로컬 층 LB-N(별도 검토)·LB-G, 실행 묶음 SUITE-N1(별도 검토)·SUITE-N2·SUITE-G, 계산 코드 명령 CALC-N1(별도 검토)·CALC-N2·CALC-G다. 손 기준은 `fixtures/s11/`이다.

| 넓히는 계약 | 무엇 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 23, 35 | 벤치의 로컬 층: 공용 층 `schema = 2`(주소 선택), 로컬 층 `<이름>.bench.local.toml`의 복호와 두 층의 합침, 진단 종류 `local-key-not-allowed`·`local-device-unknown`, 두 층의 읽기 | `hbs_bench`(`local`), `hbs_files`(`bench_layers`) | `hbs_bench.md` 33절, `hbs_files.md` 41절 | 골격(P2-C). 구현 병합(LB-N, main `41d2bc0`) |
| 23 | 실행 묶음 파일 `<이름>.suite.toml`의 복호, 파일 종류, 실행 입력 다이제스트의 줄 `suite`·`suite_scope` | `hbs_bench`(`suite`), `hbs_files` | `hbs_bench.md` 34절, `hbs_files.md` 41절 | 골격(P2-C). 구현 병합(SUITE-N1, main `fd6dc87`) |
| 24, 26, 35 | 넓힌 코드 명령 선언: 인자 `quantity`·`like:<인자>`, 출력 `type`·`like`·`like_unit`, 출처 `computed`, `command_vectors` | `hbs_bench`(매니페스트), `hbs_catalog` | `hbs_bench.md` 35절, `hbs_catalog.md`의 「넓힌 코드 명령」 | 계약(P2-C). 구현 병합(CALC-N1, main `fe88813`) |
| 25 | 묶음 범위의 계획 노드(경로 마디 `suite`, `suite-scope-test`, `suite-entry-empty`), 따르는 차원과 계산 출처의 정적 검사 | `hbs_plan` | `hbs_plan.md`의 P2-C 두 절 | 계약(P2-C). 구현 병합(CALC-N1 `fe88813`, SUITE-N1 `fd6dc87`) |
| 32a | 중단 정책(`StopOn`)과 묶음 범위의 실행, 계산 코드 명령의 실행(약한 근원은 판정 불가) | `hbs_engine` | `hbs_engine.md`의 P2-C 두 절 | 계약(P2-C). 구현 병합(CALC-N1 `fe88813`, SUITE-N1 `fd6dc87`) |
| 33, 39 | 엔진 제어의 `bench_local`, 근거 출처 `bench_local`, `no_address`, `run.start`의 `suite`, 묶음 D의 계산 출력(시각 없음)과 `detail`, 계산 명령의 콜백 거부 | `hbs_wire` | `hbs_wire.md`의 「P2-C」 | 골격(P2-C). 구현 병합(CALC-N1 `fe88813`, LB-N `41d2bc0`, SUITE-N1 `fd6dc87`) |
| 53 | 기록 판 5: 두 층의 입력과 장비마다의 층, 묶음 머리와 `suite_stop` 줄, 근원 `from`·`computed_from`, 출처 `computed` | `hbs_record`, `hbs_wire`(기록 몫) | `hbs_record.md`의 「기록 판 5」 | 골격(P2-C). 구현 병합(판 5를 처음 쓴 CALC-N1 `fe88813`, LB-N `41d2bc0`, SUITE-N1 `fd6dc87`) |
| 50, 52 | 명령줄: `--suite`, 로컬 층의 진단 줄, 사전 점검의 주소 없음, 여러 폴더의 내보내기 | `hbs_cli` | `hbs_cli.md`의 P2-C 세 절 | 계약(P2-C). 구현 병합(LB-N `41d2bc0`, SUITE-N2 `9b230f7`) |
| 39 | 계산 코드 명령 팩 `calc`(명령 열둘, 실패의 까닭 여덟)와 그 프로그램, 손 계산 벡터 | `hbs_cmd_calc`(CALC-N2가 만들었다), `packs\calc` | `hbs_catalog.md`의 「계산 코드 명령 팩 `calc`」, `conformance.md`의 「손 계산 벡터」 | 계약(P2-C). 구현(CALC-N2: 프로그램, 손 계산 벡터, 제품 자리의 확인, 앱 실행 폴더의 `packs\calc\bin\`) |
| 36, 37, 38 | 상태 낱말(출처 `계산`, 근거의 출처 `벤치 로컬 층`, `묶음 중단`, `묶음 준비 실패`, `주소 없음`)과 라벨(`BenchLayer`, `StopOn`), 모델과 화면의 몫 | `hbs_schema`, `hbs_station`, `hbs_runs`, `hbs_view_bench`, `hbs_view_run`, `hbs_view_results`, `hbs_view_explorer` | [ux.md](../spec/ux.md) 3절, [glossary.md](../spec/glossary.md), 각 크레이트 문서의 P2-C 절 | 골격(P2-C: `hbs_schema`의 낱말과 라벨), 모델과 화면은 계약. 구현 병합(LB-G `bb8e327`, SUITE-G `2c6cec2`, CALC-G `b5cd2fa`) |

- "골격"은 설명 문서와 컴파일되는 골격(몸은 「이 단계에 없음」)과 fixture가 있는 행이고, "계약"은 설명 문서와 fixture만 있는 행이다. 골격의 「이 단계에 없음」은 구현 꾸러미가 지운다.

### 3.9 키보드 단축키: 사용자 키맵, 키 편집기, 키와 장비 안전 ([ADR 0064](../adr/0064-user-keymap-and-key-editor.md), [0065](../adr/0065-keys-and-bench-safety.md))

새 번호 없이 앞 계약(3, 4, 27, 49와 그 넓힘)을 넓히고 새 크레이트 `hbs_keymap`을 들인다. 계약은 계약 변경 꾸러미 KEY-C 하나가 썼다(뿌리 매니페스트, lock, 계층 정책도 그 꾸러미가 고쳤다). 구현은 KEY-N1(별도 검토: 입력 검증), KEY-N2, KEY-G1(별도 검토: 안전 렌즈), KEY-G2, KEY-G3이다. 손 기준은 `fixtures/s12/keymap/`이다.

| 넓히는 계약 | 무엇 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 새 | 키 차례의 문법과 정규형, 닫힌 문맥 아홉, 동작과 키 정책, 카탈로그와 잠긴 묶음, 키 파일의 행, 행의 판정, 유효 표와 충돌, 동작 id 표와 명령의 키 정책 표와 기본 표 | `hbs_keymap`(새, 순수) | [hbs_keymap.md](../interfaces/hbs_keymap.md) | 골격(KEY-C). 구현 병합(KEY-N1, main `635f655`. 등록 차례의 넓힘 9.1·10절은 KEY-G3 `a63e169`) |
| 23 | 키 파일의 `[[표]]` 행을 더하고, 지우고, 값을 바꾸는 범위 패치 | `hbs_files` | [hbs_files.md](../interfaces/hbs_files.md) 42절 | 계약(KEY-C). 구현 병합(KEY-N2, main `4bea6f1`) |
| 27 | 키 파일의 모델 `Keymap`(읽는 때, 쓰기, 스냅샷, 사건) | `hbs_workspace` | [hbs_workspace.md](../interfaces/hbs_workspace.md)의 KEY-C 절 | 계약(KEY-C). 구현 병합(읽기 KEY-G1 `ac3e79c`, 쓰기 KEY-G2 `5ee40f0`) |
| 3, 46, 28 | 키트의 보호를 다시 만들기, 편집기·찾기 막대·완성의 키를 유효 표로(동작 id와 문맥) | `hbs_ui` | [hbs_ui.md](../interfaces/hbs_ui.md)의 KEY-C 절 | 계약(KEY-C). 구현 병합(보호 KEY-G1 `ac3e79c`, 편집기·찾기 막대·완성의 키 KEY-G3 `a63e169`) |
| 4, 46, 48, 55 | 유효 표의 등록, 동작 id, 명령 키의 일반화(`Command::key`와 `CommandKey`를 없앰), 메뉴·팔레트·툴팁의 키, 대기 표시 | `hbs_shell` | [hbs_shell.md](../interfaces/hbs_shell.md)의 KEY-C 절 | 계약(KEY-C). 구현 병합(KEY-G1, main `ac3e79c`) |
| 49 | 설정 창의 범주 「키보드」(키 편집기), 설정 창의 키의 동작 id | `hbs_view_settings` | [hbs_view_settings.md](../interfaces/hbs_view_settings.md)의 KEY-C 절 | 계약(KEY-C). 구현 병합(키 편집기 KEY-G2, main `5ee40f0`) |
| 49 | 시작의 차례, 카탈로그를 짓기, 적용 함수, Help의 키 목록, 새 명령 셋 | `hbstudio` | [hbstudio.md](../interfaces/hbstudio.md)의 KEY-C 절 | 계약(KEY-C). 구현 병합(KEY-G1 `ac3e79c`, KEY-G2 `5ee40f0`, KEY-G3 `a63e169`) |
| 42 | 검토와 대화의 키의 동작 id와 정책 | `hbs_view_review`, `hbs_view_conversation` | [hbs_view_review.md](../interfaces/hbs_view_review.md), [hbs_view_conversation.md](../interfaces/hbs_view_conversation.md)의 KEY-C 절 | 계약(KEY-C). 구현 병합(KEY-G1, main `ac3e79c`) |

- 4.4절의 「키맵은 고정이다」는 이 계약이 바꿨다(4.4절).
- 셸은 여전히 등록한 쪽의 명령 id를 글자로 갖지 않는다: 명령 키의 id는 조립이 준 유효 표에서 온다.
- `PROTOCOL`, `CONTROL_PROTOCOL`, 팩의 `host_api`(`^1`)는 오르지 않는다. 묶음 D의 동결(5장)을 고친다: 계산 출력에는 `t`와 `clock`이 없고 답에 `detail?`이 있다. 앞 판의 호스트는 그 답을 알아듣지 못한 답으로 받는다. 기록 판은 판 5의 멤버를 처음 쓰는 구현 꾸러미가 올린다.

### 3.10 슬롯 기준 시간과 순서 기대 ([ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md))

새 번호 없이 앞 계약을 넓힌다. 계약은 계약 변경 꾸러미 SLOT-C 하나가 썼고(골격과 손 기준 `fixtures/s13/slot/`), 구현은 SLOT-N1(G 차선), SLOT-N2(별도 검토), SLOT-N3, SLOT-G다.

| 넓히는 계약 | 무엇 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 15, 22 | 머리 줄 `slot W`, 자식 줄 `then C`, 끝 읽기 `expect C at end`, 구조 진단 셋, 키워드 33개 | `hbs_script`(`slot`), `hbs_catalog`(키워드 항목), `hbs_workspace`(작성 목록의 짝) | [hbs_script.md](../interfaces/hbs_script.md) 32절, [hbs_catalog.md](../interfaces/hbs_catalog.md)의 「SLOT-C」 | 골격(SLOT-C). 구현 병합(SLOT-N1, main `ff0cd7d`. 작성 목록과 완성의 화면은 SLOT-G `e69884a`) |
| 25, 43 | 계획의 슬롯·순서 기대·끝 읽기, 보는 열쇠, 결합 진단 일곱, 시간선의 슬롯 | `hbs_plan`(`step_slot`) | [hbs_plan.md](../interfaces/hbs_plan.md)의 「SLOT-C」 | 골격(SLOT-C). 구현 병합(SLOT-N1, main `ff0cd7d`) |
| 21, 29d | 기준점과 격자, 앞선 준비, 유지, 끝 읽기, 넘김의 경고, 자리 대기, 슬롯 안의 실패 뒤 | `hbs_engine`(`slot`) | [hbs_engine.md](../interfaces/hbs_engine.md)의 「SLOT-C」 | 골격(SLOT-C). 구현 병합(SLOT-N2, main `db58e7d`, 별도 검토. 슬롯 줄의 오류는 미루지 않는다: 판정 J192) |
| 19, 53 | 기록 판 6(`slot` 줄, `ordinal`, `read_late`, `expect_at_end`, `slot_overrun`), 내보내기 판 3, 줄 단위 판 2 | `hbs_record`(`version6`), `hbs_wire`(기록 몫) | [hbs_record.md](../interfaces/hbs_record.md)의 「기록 판 6」, [hbs_wire.md](../interfaces/hbs_wire.md)의 「SLOT-C」 | 골격(SLOT-C). 구현 병합(SLOT-N2, main `db58e7d`) |
| 50 | CSV 변환의 슬롯 꼴, `on fail continue`, 대응표 판 4(`absent`), 가정 A1~A8 | `hbs_plan`(`scenario_csv`), `hbs_catalog`(대응표) | [scenario-csv.md](../interfaces/scenario-csv.md)의 「슬롯 시간과 순서 기대, 대응표 판 4」 | 계약(SLOT-C). 구현 병합(SLOT-N3, main `9a3d3bd`) |

- `PROTOCOL`과 팩의 `host_api`는 오르지 않는다. 엔진이 호스트에 내는 대기는 그대로 `WaitUntil`이다.
- 새 고정 낱말(「슬롯 시간 넘김」과 기준점·늦은 것의 낱말)은 `ux.md` 3절의 「슬롯 시간의 낱말」이고, `StatusWord`와 3절의 표에 옮기는 것은 SLOT-N2다(병합 `db58e7d`).
- 화면(단계 보기와 다이어그램의 명목 구간·칩·레인, 결과 보기와 실행 패널의 넘김)은 SLOT-G가 했다(main `e69884a`). 계약 fixture `fixtures/s13/slot/csv/reverse.refusals`의 줄 번호도 그 꾸러미가 고쳤다(판정 J188, J198).

### 3.11 디버거 팩의 적합성 상대 ([ADR 0068](../adr/0068-debugger-conformance-peer.md))

새 번호 없이 앞 계약을 넓힌다. 계약은 계약 변경 꾸러미 REV-DBG-C가 썼고(골격과 손 기준 `fixtures/s14/debugger/`), 구현은 REV-DBG-N(별도 검토)이다.

| 넓히는 계약 | 무엇 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 35 | 실행 드라이버 `test_peer`의 RSP 가상 타깃 꼴(`framing = { kind = "rsp" }`, `[given]`, `[order]`, `[virtual_target]`), 구조·binding 진단 | `hbs_bench`(`descriptor::rsp`), `hbs_plan`(binding) | [hbs_bench.md](../interfaces/hbs_bench.md) 36절 | 골격(REV-DBG-C). 구현 병합(REV-DBG-N, main `f7a3bc4`) |
| 34c | RSP 가상 타깃 상대(닫힌 패킷 목록, 거부, 노트, 상한), 쌍둥이 견줌, `rsp`의 오류 사례 둘과 안전 기대, 한계 L-CONF-RSP-PEER·RESET·RUN | `hbs_link`(`conformance`) | [conformance.md](../interfaces/conformance.md)의 「RSP 가상 타깃 상대」, [hbs_link.md](../interfaces/hbs_link.md)의 「적합성 상대의 RSP 가상 타깃」 | 계약(REV-DBG-C). 구현 병합(REV-DBG-N, main `f7a3bc4`, 별도 검토) |
| 40 | gdb 드라이버의 적합성 터널 통로, 잃은 대응 뒤의 `disconnect`. TRACE32는 상대 없이 관찰만 | `hbs_driver_gdb`, `hbs_driver_t32`(문서만) | [hbs_driver_gdb.md](../interfaces/hbs_driver_gdb.md), [hbs_driver_t32.md](../interfaces/hbs_driver_t32.md)의 「REV-DBG-C」 | 계약(REV-DBG-C). 구현 병합(REV-DBG-N, main `f7a3bc4`. 잘린 답의 원문은 벤치 TCP 길에서도 `outcome_unknown`과 함께 남는다: 판정 J190) |
| 52 | `pack test`의 상대 복호 고르기와 투영(`[given]`, 쌍둥이의 `Sim` 입력), 상대 없는 실행 드라이버의 거부 글 | `hbs_cli`(`packs`) | [hbs_cli.md](../interfaces/hbs_cli.md)의 「꾸러미 REV-DBG-C」 | 계약(REV-DBG-C). 구현 병합(REV-DBG-N, main `f7a3bc4`) |

- `PROTOCOL`과 팩의 `host_api`는 오르지 않는다. 적합성 결과의 저장 꼴(능력별 수준 둘)과 검증 수준의 낱말은 그대로다.
- 손 바이트 벡터 `rsp_hand_bytes`는 `conformance/debugger@1.vectors`의 둘째 벡터다. REV-DBG-N이 `fixtures/s14/debugger/rsp-bytes.vectors`에서 옮겼고, 그 파일을 통째로 읽던 `hbs_driver_t32`, `hbs_simhost`, `hbs_driver_gdb`의 시험은 첫 벡터 `debugger_state`만 읽는다. 템플릿 다이제스트 기준(`fixtures/s4/transport/templates.digests`)은 그 해시만 바뀌었다.

### 3.12 그 밖의 넓힘: 개선 물결의 나머지 (판정 J114~J198)

개선 계획(조율 가지 `coord`의 `packages/IMP/plan.md`)의 꾸러미 가운데 3.8~3.11절 밖에서 앞 계약을 넓힌 것이다. 새 번호는 없다. 계약 문서는 그 꾸러미가 범위 안에서 고쳤다.

| 꾸러미 | 무엇 | 문서 | 상태 |
|---|---|---|---|
| CSVD, CSVD-G | CSV 초안 가져오기: 줄 `unconverted`, 계획의 거부 `unconverted-line`, 대응표 판 2, `hbs convert --draft`, 앱의 가져오기 물음과 다시 변환([ADR 0056](../adr/0056-csv-draft-import.md)) | [hbs_script.md](../interfaces/hbs_script.md) 31절, [hbs_plan.md](../interfaces/hbs_plan.md) 4.12절, [scenario-csv.md](../interfaces/scenario-csv.md), [hbs_cli.md](../interfaces/hbs_cli.md) 23절, [hbs_view_source.md](../interfaces/hbs_view_source.md)와 [hbstudio.md](../interfaces/hbstudio.md)의 CSVD-G 절 | 병합(CSVD `5a2a8dd`, CSVD-G `d3d2298`) |
| PKX | 팩 설치 UX와 zip 설치, 기대 다이제스트, `hbs pack digest`·`install --expect`·`dev`·`disable`([ADR 0060](../adr/0060-pack-install-ux-and-zip.md)) | [hbs_files.md](../interfaces/hbs_files.md), [hbs_cli.md](../interfaces/hbs_cli.md)의 「꾸러미 PKX」, [hbs_wire.md](../interfaces/hbs_wire.md) | 병합(`e4715f8`, 보안 별도 검토) |
| REV-CSV1 | 외부 CSV의 관례(머리 `Timeout`, 번호 0·`0x`), 대응표 판 3의 `[roles]`, 다른 팩의 타입([ADR 0066](../adr/0066-external-csv-conventions.md)) | [scenario-csv.md](../interfaces/scenario-csv.md), [hbs_catalog.md](../interfaces/hbs_catalog.md) | 병합(`a3393e9`) |
| ENG-LATE | 늦은 안전 재시작 결과의 기록(판 5의 철자 넷), 늦게 열린 어댑터는 닫기만, 끝난 접속점의 무장 거부 | [hbs_engine.md](../interfaces/hbs_engine.md) 17.9.1, [hbs_record.md](../interfaces/hbs_record.md), [hbs_wire.md](../interfaces/hbs_wire.md), [hbs_cli.md](../interfaces/hbs_cli.md), [hbs_link.md](../interfaces/hbs_link.md), [hbs_testkit.md](../interfaces/hbs_testkit.md), [safety-gate.md](../interfaces/safety-gate.md) G5 | 병합(`7cd6f42`, 안전 별도 검토) |
| REV-HINT, PKG-HINT-G | 팩 거부의 다음 할 일. 글의 원천 `hbs_schema::next_step`을 명령줄, 엔진, 팩 관리자가 함께 쓴다 | [hbs_cli.md](../interfaces/hbs_cli.md), [hbs_schema.md](../interfaces/hbs_schema.md), [hbs_view_packs.md](../interfaces/hbs_view_packs.md)의 그 절 | 병합(REV-HINT `d29a2b4`, PKG-HINT-G `404381c`) |
| MON-FIX, MON-FIX2 | 모니터의 행은 그것을 연 실행 모니터의 것이다(`MonitorSnapshot`의 `opened`·`finished`, `Runs::start`의 첫 인자, `RunFacts`·`RunView`의 `monitor_from`) | [hbs_station.md](../interfaces/hbs_station.md), [hbs_runs.md](../interfaces/hbs_runs.md), [hbs_view_run.md](../interfaces/hbs_view_run.md), [hbstudio.md](../interfaces/hbstudio.md) | 병합(MON-FIX `e1bda05`, MON-FIX2 `d7f6669`) |
| LOAD, LOAD-2, LOAD-5 | 계약 47의 시험 표면: `start_unread_stdout`·`Unread`(`run_unread_stdout`을 대신함), 루프백 상대의 `close_later_connections`·`later_connections`, 재생 상대의 머리 지시 `! ready`(`DIRECTIVE_READY`, 일지 `JOURNAL_READY`). ENG-LATE가 `hold_later_connections`·`wait_later_connections`를 더했다 | [hbs_testkit.md](../interfaces/hbs_testkit.md) | 병합(LOAD `09a8b37`, LOAD-2 `ef97896`, LOAD-5 `916ccfc`) |

### 3.13 3단계 계약 1: 세션 자원, 집계, 아티팩트, 비밀의 선언과 언어 ([ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md), [ADR 0062](../adr/0062-secrets-and-masking.md))

새 번호 없이 앞 계약을 넓힌다. 계약은 계약 변경 꾸러미 P3-C1이 썼고(골격과 손 기준 `fixtures/s15/session/`), 전송·기록·호스트의 몫은 P3-C2, 적합성은 P3-C3, 제어 통로·비밀 저장소·`ux.md`는 P3-C4가 쓴다. 구현은 P3-N1(G 차선)부터다.

| 넓히는 계약 | 무엇 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 14 | 값 타입 `Secret`(낱말 `secret`) | `hbs_schema` | [hbs_schema.md](../interfaces/hbs_schema.md)의 「P3-C1」 | 골격(P3-C1: 갈래와 낱말) |
| 15, 22 | 줄 머리 `update HANDLE ARGS`(키워드 34개), 핸들 읽기는 `역할.읽기` 꼴 그대로, 참조 `$secret.<이름>` | `hbs_script`(`session`), `hbs_catalog`(키워드 항목), `hbs_workspace`(작성 목록의 짝) | [hbs_script.md](../interfaces/hbs_script.md) 33절, [hbs_catalog.md](../interfaces/hbs_catalog.md)의 「P3-C1」 | 골격(P3-C1). 구현은 P3-N1 |
| 17, 24, 26 | 세션(넷째 멤버), 집계 읽기, 아티팩트, 민감한 읽기, `secret`·`table` 인자, 스트림의 `max_rate`, 쌍둥이의 세션과 집계 원시, 진단 둘(`session-stop-unfit`, `aggregate-invalid`), `DeviceType::resources` | `hbs_catalog`(`session`) | [hbs_catalog.md](../interfaces/hbs_catalog.md)의 「P3-C1」 | 골격(P3-C1). 구현은 P3-N1 |
| 25, 43 | 세션의 `start`, `update`, 핸들 읽기, 비밀의 흐름, 표 파일, 결합 진단 열하나, 차례의 검사, 잡기의 어림, 단계 거부 | `hbs_plan`(`session`) | [hbs_plan.md](../interfaces/hbs_plan.md)의 「P3-C1」 | 골격(P3-C1). 구현은 P3-N1 |
| 24, 44 | 쌍둥이 세션(틱, 갱신, 스스로 끝남, `max_live`, 멈추는 동작)과 집계 원시(이력, 창, 거르기, 근거) | `hbs_sim`(`session`) | [hbs_sim.md](../interfaces/hbs_sim.md)의 「P3-C1」 | 골격(P3-C1). 구현은 P3-N2(별도 검토) |

- `PROTOCOL`과 팩의 `host_api`는 이 꾸러미에서 오르지 않는다. 전송 묶음 E, `basis`, `artifact_dir`·`artifacts`, 기록 판 7, 비밀의 표지, 팩 프로세스의 시작(J199)은 3.14절(P3-C2)이다.
- 새 고정 낱말(세션 상태, 집계, 아티팩트 결과, 가림)은 P3-C4가 `ux.md` 3절에 적는다.

### 3.14 3단계 계약 2: 묶음 E, 집계의 근거, 아티팩트, 기록 판 7, 엔진의 세션 몫 ([ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md), [ADR 0062](../adr/0062-secrets-and-masking.md))

새 번호 없이 앞 계약을 넓힌다. 계약은 계약 변경 꾸러미 P3-C2가 썼다(골격과 손 기준 `fixtures/s15/bundle_e/`, `record7/`, `aggregate/`, `artifacts/`, `secret/`). `PROTOCOL`(1)과 팩의 `host_api`는 오르지 않는다: 묶음 E는 더하기만이다.

| 넓히는 계약 | 무엇 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 18, 29b, 33b, 39 | 묶음 E(`device.session_start/update/read/stop`, `device.session_event`), 안전 계획의 세션 항목과 안전의 답 `sessions`, 집계의 근거 `basis`, `artifact_dir`·`artifacts`, 시뮬레이션의 비밀 표지, 표 인자의 꼴, 가상 시간 V7·V8, 기록 판 7의 바이트, 가림 | `hbs_wire`(`session`, `secret`) | [hbs_wire.md](../interfaces/hbs_wire.md)의 「P3-C2」 | 골격(P3-C2: 자료와 철자, `redact`). 코덱은 P3-N3, 가림은 P3-N4 |
| 19, 53 | 기록 판 7: 세션의 `resource` 줄, `artifact` 줄과 결과 여섯, `read`·`verdict`의 `basis`, `safe`의 `sessions`, 머리의 `secrets`와 입력 `table`, 표지, `redacted`, 접기 | `hbs_record`(`version7`) | [hbs_record.md](../interfaces/hbs_record.md)의 「기록 판 7」 | 골격(P3-C2: 자료와 철자). 판을 올리는 것은 P3-N3 |
| 21, 29d, 32a | 세션의 가드, 시작 전 안전 계획의 저장, 세션 항목이 먼저인 계획, 해제와 모든 종료 경로, `unknown`, `h.state`, 집계의 판정 불가 `samples_lost` | `hbs_engine`(`resources`) | [hbs_engine.md](../interfaces/hbs_engine.md)의 「P3-C2」 | 골격(P3-C2: `SessionSerial`, `aggregate_cover`). 구현은 P3-N2(별도 검토) |
| 19(저장) | 실행 폴더의 `artifacts\<call>\`, 호스트의 잼과 결과의 차례, 실행의 합 | `hbs_run_store`(`artifacts`) | [hbs_run_store.md](../interfaces/hbs_run_store.md)의 「P3-C2」 | 골격(P3-C2). 잼은 P3-N4, 정리는 P3-N3 |
| 32b, 39 | 세션 호출의 호스팅, 사건의 받기, 팩 프로세스의 시작(`PACK_START_DEADLINE_MS`, J199) | `hbs_link` | [hbs_link.md](../interfaces/hbs_link.md)의 「P3-C2」 | 상수(P3-C2). 구현은 P3-N4(별도 검토) |
| 34r | 어댑터 런타임의 세션 표, 처리 차례 `SessionStop`, EOF의 세션 먼저와 일지 줄 | `hbs_adapter` | [hbs_adapter.md](../interfaces/hbs_adapter.md)의 「P3-C2」 | 계약만. 구현은 P3-N4 |
| 50 | 팩 프로세스를 실행 시작에, 표 파일의 입력과 다이제스트 줄, 아티팩트의 자리와 드라이브의 여유, 비밀의 풀기와 가림, 시뮬레이터 호스트 | `hbs_cli`, `hbs_simhost` | [hbs_cli.md](../interfaces/hbs_cli.md)의 「P3-C2」 | 계약만. 구현은 P3-N4, P3-N6, P3-N2 |

- 묶음 E의 메서드를 `device::Method`에 더하는 것과 그 짝(`hbs_adapter`의 표, 호스트의 분류)은 한 변경이다(P3-N3).
- 새 고정 낱말(세션 상태, 집계, 아티팩트 결과 여섯, 가림·비밀 없음)은 P3-C4가 `ux.md` 3절에 적는다.

### 3.15 UI/UX 리뷰 물결 3: 첫 벤치 흐름과 허가, 디버그 깊이, AI 검토·조작, 팩 관리 ([ADR 0072](../adr/0072-ui-review-wave-3.md))

새 번호 없이 앞 계약을 넓힌다. 계약은 계약 변경 꾸러미 UXR-C4가 썼고 꾸러미 UXR-W3H~UXR-W3O와 UXR-T1, UXR-T2가 구현했다(2026-12-07~08). 손 기준은 구현 꾸러미가 계약 글대로 손으로 쓴 `fixtures/s16/`이다. 실장비와 실제 AI 에이전트로는 확인하지 않았다. `PROTOCOL`(1), `CONTROL_PROTOCOL`(1), `RECORD_VERSION`은 오르지 않는다: 전송은 더하기만이고 기록의 줄은 바뀌지 않는다.

| 넓히는 계약 | 무엇 | 크레이트 | 문서 | 상태 |
|---|---|---|---|---|
| 33c, 33d, 39 곁의 제어 통로(5단계에 동결한 디버그·수동·팩 관리) | `run.debug_start`의 `values`, 들여다보기의 `bindings`·`bindings_omitted`·`stopped_by`, `bench.manual`의 `values`와 답의 `readings`, 새 메서드 `permit.manage`(`list`, `revoke`), `pack.manage`의 작업 `template`·`test`와 검사 결과의 `changes`·`changes_omitted`·`conformance` | `hbs_wire`, `hbs_engine_client` | [hbs_wire.md](../interfaces/hbs_wire.md)의 「UXR-C4」, [hbs_engine_client.md](../interfaces/hbs_engine_client.md)의 「계약 변경 UXR-C4」 | 구현됨(UXR-W3H, UXR-W3I, UXR-W3J, UXR-W3L, UXR-W3O). 동결은 아직이고 주도 세션이 정한다 |
| 21, 39의 디버그 제어 | 멈춤의 `Inspection`에 이름(`bindings`)과 멈춘 까닭(`stopped_by`) | `hbs_engine` | [hbs_engine.md](../interfaces/hbs_engine.md)의 「UXR-C4」 | 구현됨(UXR-W3J, 별도 검토와 수정 회차 둘) |
| 54 | 꺼 둔 중단점(`Breakpoint::Off`, `Resolution::Off`), 걸을 것의 차례의 둘째가 열린 기록 걷기 | `hbs_debug` | [hbs_debug.md](../interfaces/hbs_debug.md)의 「계약 변경 UXR-C4」 | 구현됨(UXR-W3M, UXR-W3K) |
| 19, 53 | 바뀌지 않는다. 새 화면이 기대는 기록의 사실을 적었다 | `hbs_record` | [hbs_record.md](../interfaces/hbs_record.md)의 「계약 변경 UXR-C4」 | 바뀐 것 없음 |
| 36, 37의 Station | 이 PC의 허가 목록과 거두기 요청, 수동 결과의 목록, 콘솔의 밀려난 줄 수, 팩의 새 작업을 옮김 | `hbs_station` | [hbs_station.md](../interfaces/hbs_station.md)의 「계약 변경 UXR-C4」 | 구현됨(UXR-W3I, UXR-W3L. 팩의 새 작업은 표면이 그대로다) |
| 16, 23 | 벤치 설정 마법사가 쓰는 두 층의 키와 성질(표면과 복호는 그대로) | `hbs_bench`(쓰는 것은 `hbs_workspace`) | [hbs_bench.md](../interfaces/hbs_bench.md)의 「계약 변경 UXR-C4」 | 구현됨(UXR-W3H, 별도 검토: 안전 렌즈) |
| 32b, 34 | 앱의 적합성 시험은 명령줄과 같은 러너와 같은 기한. 실패의 글과 노트는 두 언어 | `hbs_link`(부르는 것은 `hbs_cli`) | [hbs_link.md](../interfaces/hbs_link.md)의 「계약 변경 UXR-C4」 | 구현됨(UXR-W3O, 별도 검토: 안전 렌즈) |
| 59 | 동작 표는 서른다섯 그대로. 사람만에 허가 거두기, 템플릿 두기, 장비 더하기. 적합성 시험과 새 화면 명령은 도구 없음. `set_breakpoint`와 꺼 둔 중단점 | `hbs_control_mcp`(표면은 그대로) | [hbs_control_mcp.md](../interfaces/hbs_control_mcp.md)의 「계약 변경 UXR-C4」 | 그대로임을 시험이 본다(UXR-W3I, UXR-W3N, UXR-W3O) |
| 42의 뷰, 팩 관리자 | 검토의 선택·목록 줄·원문으로 가기·모두 거절의 물음, 대화의 기다리는 카드로 가기·끊긴 세션의 기록·닫은 대화, 팩의 검사에서 허용까지·바뀐 파일·적합성 시험 | `hbs_view_review`, `hbs_view_conversation`, `hbs_view_packs` | 각 문서의 「계약 변경 UXR-C4」 | 구현됨(UXR-W3N, UXR-W3O) |

- 계약 변경 UXR-C4가 글을 두지 않은 크레이트(`hbs_workspace`, `hbs_view_bench`, `hbs_view_run`, `hbs_view_results`, `hbs_view_monitor`, `hbs_view_source`, `hbs_view_settings`, `hbs_runs`, `hbs_keymap`, `hbs_machine_store`, `hbs_cli`, `hbs_assist`, `hbs_schema`, `hbstudio`)의 글은 그 일을 맡은 구현 꾸러미가 각 문서의 「꾸러미 UXR-W3…」와 「꾸러미 UXR-T1」 절에 썼다(UXR-T2의 몫은 그 절들 안에 적었다).
- 3.14절의 구현 꾸러미(P3-N2, P3-N3, P3-N4, P3-N6)와 같은 크레이트를 고쳤다. 그 꾸러미들은 물결 3이 든 main에서 시작한다. P3-C4(제어 통로, 비밀 저장소, `ux.md` 3절의 낱말)가 민감한 값의 표지를 정하면 멈춘 자리의 이름의 `sensitive`도 그 낱말을 쓴다.

### 3.16 3단계 계약 2의 보완: 세션을 멈추는 안전의 빈자리 ([ADR 0075](../adr/0075-session-stop-safety.md))

새 번호 없이 3.14절을 넓힌다. 계약은 계약 변경 꾸러미 P3-C2A가 썼다(문서와 손 기준만). `PROTOCOL`(1), 묶음 A~E의 바이트, 「P3-C2」의 손 기준, `RECORD_VERSION`은 그대로다. 규칙마다 주인 문서가 하나이고 나머지는 그것을 가리킨다. 구현은 3단계의 다음 조각(시뮬레이터 호스트, 엔진, 어댑터와 링크)이다.

| 넓히는 계약 | 무엇 | 주인 문서 |
|---|---|---|
| 21, 32b | 한 채널에 동작 항목이 여럿인 계획의 `device.safe` 답을 저장한 계획에 대어 받는다(SR) | [hbs_cli.md](../interfaces/hbs_cli.md)의 「P3-C2A」 |
| 21, 32a | 엔진이 한 채널의 원소들을 가장 나쁜 원소로 접는다. 확인 읽기가 읽지 않는 항목이 있는 채널은 `confirmed`가 되지 않는다 | [hbs_engine.md](../interfaces/hbs_engine.md)의 「P3-C2A」 |
| 34r | 세션의 정지와 안전화와 진행 중인 IO의 차례, 앞질린 시작과 갱신, 안전 뒤의 정지, 저장 계획의 세션 항목의 몫(SO) | [hbs_adapter.md](../interfaces/hbs_adapter.md)의 「P3-C2A」 |
| 32b, 20 | 한 세션에 사건 하나, 제 자리가 있는 받는 칸, 한 연결의 세션 수의 상한(SE). `hbs_rpc`의 받는 쪽 분류의 넷째 갈래 | [hbs_link.md](../interfaces/hbs_link.md)와 [hbs_rpc.md](../interfaces/hbs_rpc.md)의 「P3-C2A」 |

- 가리키는 글: [hbs_wire.md](../interfaces/hbs_wire.md)(바이트는 그대로, 이름 붙은 한계 L-SAFE-FOLD), [hbs_record.md](../interfaces/hbs_record.md)(`safe` 줄, 「세션 끝」의 규칙의 글), [hbs_sim.md](../interfaces/hbs_sim.md)의 「P3-C2A」.
- 손 사례는 `fixtures/s15/bundle_e/`의 `safe-reply.cases`, `stop-order.cases`, `session-events.cases`다.
- 앞 동작의 바뀜 둘: 세션 없이도 한 채널에 동작 항목이 둘인 계획(안전 위치의 동작과 다른 놓는 동작)의 안전 결과가 `unknown`에서 그 채널의 나쁜 쪽으로 바뀐다. 한 세션의 사건은 하나다.

## 4. 유지한 계약의 보장

피벗 전 등록부의 4.3, 4.4, 4.10절을 옮겼다. 절 번호를 그대로 둔 것은 코드 주석과 접점 문서가 이 번호를 인용하기 때문이다. 4.1, 4.2, 4.5~4.9, 4.11~4.12는 없다. 그 크레이트들은 3단계 끝에 지웠다(원천은 태그 `pre-pivot`). 6단계가 가져온 셋은 3장의 새 계약으로 다시 썼다. 1단계의 계약 46은 4.3과 4.4를, 계약 20은 4.10을 넓혔다. 2단계의 계약 28(키트 몫)은 4.3을, 계약 48은 4.4를, 계약 29a는 4.10을 넓혔다. 넓힌 보장은 각 절의 끝에 그 계약의 이름으로 있고, 원문은 그 계약의 설명 문서다.

구현은 아래 보장을 시험으로 보여야 한다. 보장을 지킬 수 없으면 구현하지 말고 보고한다.

### 4.3 위젯 키트와 테마

- 텍스트 편집의 핵심은 하나이고 IME에 맞게 동작한다: 조합 중인 문자열을 값으로 내보내지 않는다. 포커스가 떠나면 조합 중인 음절이 확정된다. IME가 소비한 키에는 자동 완성과 키 바인딩이 반응하지 않는다.
- 모든 컨트롤은 키보드로 조작할 수 있고 포커스가 보인다.
- 목록류의 비용은 보이는 항목 수에 비례한다.
- 색과 치수는 테마 토큰에서만 나온다. 상태를 나타내는 부품은 아이콘과 문구를 함께 요구한다. 색만으로 구분하지 않는다. 이름 붙은 예외 하나는 아래 계약 46의 줄에 있다.
- gpui의 입력 처리, 텍스트 시스템, 플랫폼 API를 직접 만지는 곳은 키트(와 다이어그램의 캔버스)로 한정된다. gpui 고정 커밋을 올릴 때의 영향이 여기서 흡수된다.
- 다른 `hbs_*` 크레이트를 참조하지 않는다. 도메인 개념(테스트, 역할, 명령)을 모른다.

계약 46이 넓힌 보장(문서 편집기, 고르기 목록, 표, 트리, 모달과 겹침 층, 탭 막대. 원문은 [hbs_ui.md](../interfaces/hbs_ui.md) 46.13, 46.16, 46.19, 46.20, 46.22):

- 문서 편집기는 키트의 하나의 텍스트 편집 핵을 쓴다. UTF-16 변환은 모두 그 핵을 거치고, 조합 중인 문자열은 확정되기 전에 편집 요청에 들어가지 않는다. 조합 중에는 부품의 키가 반응하지 않는다.
- 편집기는 글을 갖지 않고 스스로 글을 바꾸지 않는다. 모든 변경은 글의 주인에게 보낸 요청이거나 주인이 준 원본이다. 요청의 범위는 올바르고, 차례대로이고, 겹치지 않고, 스칼라 경계 위다. BOM과 CRLF의 두 바이트는 쪼개지지 않는다. 거부된 요청은 원본, 선택, 스크롤을 그대로 두고 거부를 알린다.
- 이전 원본의 찾기 일치와 개수는 지금 것으로 보이지 않는다. 답이 오기 전은 `찾는 중`이고 `일치 없음`이 아니다. 고르기 목록은 늦은 항목을 지금 것으로 보이지 않고, 글자를 치는 것만으로 항목을 고르지 않는다.
- 편집기의 한 프레임의 일은 보이는 줄 수에 비례하고 글의 크기에 비례하지 않는다. 고르기 목록, 표, 트리는 보이는 행만 만든다.
- 키보드: 편집기, 찾기 막대, 고르기 목록의 키는 제품 상수의 키 표 하나씩이고, 찾기 막대의 단추마다 키가 있다. 문서 편집기의 글에서 `tab`과 `shift-tab`은 들여쓰기와 내어쓰기이고 포커스를 옮기지 않는다. 편집기에서 나가는 키는 호출자가 준다.
- 겹침 층은 그 아래 내용의 포인터 사건을 막지만, 포커스가 그 안에 있어도 호스트의 뿌리 수준 키 묶음을 막지 않는다. 그래서 어떤 모달도 "안전 상태로"의 키를 삼키지 못한다([ux.md](../spec/ux.md) 2.2절). 모달은 스스로 닫히지 않는다.
- 이름 붙은 예외: 탭 막대에서 `저장 안 됨`은 표시만 늘 보이고 낱말은 그 탭의 툴팁에 있다. 그 대신 낱말은 활성 문서의 상태 표시줄 항목에 늘 보인다. 그 항목은 2단계의 조립이 둔다([ADR 0025](../adr/0025-stage-1-screen-decisions.md)). 그 밖의 상태 표시는 아이콘과 문구를 함께 갖는다.
- 편집기는 `hbs_text`의 타입을 모르고 원본과 주인의 trait으로 받는다. 부품은 문서와 파일도 모른다.

계약 28(키트 몫)이 넓힌 보장(장식, 완성과 빠른 수정의 메뉴, 진단 사이의 이동, 옵션, 줄 옮기기의 행, 이미 고른 탭을 다시 누름. 원문은 [hbs_ui.md](../interfaces/hbs_ui.md) 28.2~28.12):

- 위젯은 언어도 심각도도 모른다. 장식(토큰 색 여섯 가지와 진단 표시)과 메뉴의 내용은 글의 주인이 주고, 위젯은 지금 세대에 받은 것만 그린다. 글에서 색이나 표시를 스스로 만들지 않는다. 지금 세대가 아닌 장식과 메뉴는 아무것도 바꾸지 않는다.
- 앞 세대의 표시는 낡은 것으로 그리거나 그리지 않고, 지금의 진단으로 보이지 않는다. 마지막 장식 뒤의 편집은 위젯이 옮긴다: 편집이 닿은 범위는 닿지 않은 부분만 그리거나 그리지 않고, 표시는 낡은 것으로 그린다. 기억한 편집이 상한을 넘거나 원본이 통째로 바뀌면 장식을 버린다.
- 한 프레임의 장식 일은 그리는 줄에 비례하고 글의 크기에 비례하지 않는다. 메뉴는 가상 목록이다.
- 색만으로 구분하지 않는다: 캐럿 아래의 표시는 메시지 띠에 아이콘, 낱말, 메시지로 보이고, 낡음은 `낡음`, 메뉴 항목의 메모는 아이콘과 글이다. 메시지는 그 표시 없이 자르지 않는다.
- 메뉴는 포커스를 가져가지 않는다. 키는 글에 포커스가 있을 때만 메뉴로 간다. 글자를 치는 것만으로 항목을 고르지 않는다.
- 줄 옮기기 요청만 옮긴 줄과 방향(`line_move`)을 싣는다. 바이트는 다른 요청과 같은 규칙이다.
- 이미 고른 탭을 포인터로 다시 누르면 선택이 바뀌지 않았다는 사건이 온다. 셸은 그것으로 그 문서의 보기에 포커스를 준다(계약 48).
- 호출자가 가정하면 안 되는 것(계약 28): 위젯이 메뉴 항목을 거르거나 정렬한다. 표시의 메시지나 낱말을 뜻으로 검사한다. 장식이 원본의 통째 바뀜이나 상한보다 많은 편집 뒤에도 남는다. 항목을 받은 것이 글을 바꿨다. 위젯이 낡음을 판정한다. 키트의 토큰 종류가 언어의 부류다.

### 4.4 셸과 패널 등록

- 영역은 고정이다: 왼쪽, 가운데, 오른쪽, 아래, 보조.
- 패널은 실행 파일이 등록한다. 패널은 서로를 지목할 수 없다. 패널 사이의 연동은 모델 계층의 공유 상태로만 한다.
- 새 패널은 새 뷰 크레이트 하나와 등록 한 줄로 추가된다.
- 키는 기본 표와 사용자 키 파일이다(계약 변경 KEY-C, [ADR 0064](../adr/0064-user-keymap-and-key-editor.md)). 기본 표를 바꾸는 것은 계약 변경이다([ux.md](../spec/ux.md) 7.1절). 사람은 키 파일로 그 위의 차이를 적고, 셸은 조립이 준 유효 표를 등록한다([hbs_keymap.md](../interfaces/hbs_keymap.md) 9절). 수식 없는 F5, F6, F9, F10, F11은 디버거의 기본 키다. 셸의 상수 표 `KEYMAP`은 KEY-C 때 열여덟 줄이었다(앞에 이 줄이 "열여섯"이라 적은 것은 틀렸다): 계약 4의 셋(다음과 이전 영역, 앱 메뉴), 계약 46의 일곱(명령 팔레트 둘, 저장, 탭 닫기 둘, 다음과 이전 탭), 계약 48의 둘(파일 찾기 `Ctrl+P`, 설정 열기 `Ctrl+,`), 계약 55의 넷(실행 시작 `F4`, 정지 `Shift+F5`, 다시 실행 `Ctrl+Shift+F5`, 문제 보이기 `Ctrl+Shift+M`), 4단계의 안전 상태로 `Ctrl+Shift+F12`, 6단계의 검토 열기 `Ctrl+Shift+R`. 그 밖의 앱 키는 확대 넷, 형식 전환 하나, 디버그 여섯, 검토 다섯, 대화 둘, 설정 창 셋이다(모두 39줄).
- 안전 상태로의 `Ctrl+Shift+F12`는 잠긴 묶음이다: 어떤 키 파일도 없애거나 옮기거나 다른 동작에 주거나 차례의 어느 자리에 쓰거나 둘째 키를 더하지 못한다([ADR 0065](../adr/0065-keys-and-bench-safety.md)).
- 창 배치는 자동 저장되는 UI 상태다. 설정이 아니다.
- 셸은 특정 패널이나 도메인 타입을 모른다.

계약 46이 넓힌 보장(가운데 띠의 문서 탭, 닫기 확인, 명령 팔레트. 원문은 [hbs_shell.md](../interfaces/hbs_shell.md) 46.3, 46.6, 46.8, 46.11):

- 셸은 문서의 종류를 모른다. 문서 탭은 등록한 쪽이 고른 ID, 제목, 저장 안 됨 여부, 불투명한 보기뿐이다. 셸은 저장하지 않는다. 저장과 닫기는 셸이 등록한 쪽에 알리는 요청이다.
- 저장 안 된 탭은 확인의 `저장 안 함`이라는 답이나 등록한 쪽이 부른 `discard_tab` 없이는 사라지지 않는다. 닫기는 언제나 `TabEvent::Closed` 하나로 끝난다.
- 명령의 실행과 메뉴 콜백은 셸이 갱신되는 동안 돌지 않는다(미뤄서 돈다).
- 지금 쓸 수 없는 명령은 팔레트에서 숨기지 않고 `쓸 수 없음(이유)`와 함께 꺼 둔다. 쓸 수 있는지는 팔레트를 열 때와 실행 바로 전에 묻는다.
- 팔레트와 닫기 확인은 겹침 층에 한 번에 하나만 뜨고, 뿌리 수준의 키 묶음을 막지 않는다. 층이 떠 있는 동안 탭 키, 영역 키, 메뉴 키는 동작하지 않는다.
- 탭 키는 포커스가 어느 영역에 있든 가운데 띠에 동작한다. 문서 편집기의 글에서는 Tab이 영역 안을 순환하지 않으므로 편집기에서 나가는 길은 영역 키다.
- 열린 탭의 목록은 바뀔 때 준비하고 render에서 만들지 않는다. 창 배치 상태는 판 1 그대로이고 문서 탭을 담지 않는다.

계약 48이 넓힌 보장(겹침 층, 파일 찾기, 창 닫기, 등록한 쪽의 물음, 두 키, 배치의 글. 원문은 [hbs_shell.md](../interfaces/hbs_shell.md) 48.3~48.6, 48.10, 48.11, 48.14, 꾸러미 S2-CG의 결정 8절):

- **겹침 층.** 층은 다섯(팔레트, 저장 안 된 변경 확인, 찾기, 창 닫기 확인, 등록한 쪽의 물음)이고 한 번에 하나만 뜬다. 어느 층도 뿌리 수준의 키 묶음을 막지 않는다. 떠 있는 동안 탭 키, 영역 키, 메뉴 키는 동작하지 않는다. 고르기 층(팔레트, 찾기)은 바깥 누르기로 닫히고 물음 층은 닫히지 않는다. 어느 쪽이든 누르기는 층 아래에 닿지 않는다.
- **두 키.** 키는 등록한 쪽의 명령(`FILE_FINDER`, `SETTINGS_OPEN`)을 팔레트처럼 돌린다. 그 명령이 없거나 지금 쓸 수 없으면, 또는 다른 층이 떠 있으면 키는 아무 일도 하지 않는다. `Ctrl+P`는 떠 있는 파일 찾기를 닫는다. 셸은 키를 갖고 화면(파일 목록, 설정 창)은 갖지 않는다.
- **찾기.** 셸은 파일, 폴더, 문서를 모른다. 찾기의 항목은 등록한 쪽이 준 id와 한 줄 글 둘(`label`, `detail`)이고, 셸이 거르고 순위를 매기고 자른다.
  - 모르는 것을 없음으로 보이지 않는다: 목록을 모르는 동안(`pending`)은 검색어와 상관없이 `찾는 중`이고 맞는 것이 없다는 문구가 없다. 잘린 목록에는 고를 수 없는 마지막 줄 `더 있음`이 맞은 것이 없어도 있다. 상한을 넘은 결과에는 `더 있음`과 줄이 되지 못한 수의 줄이 있다.
  - 검색어 하나에 picker가 받는 줄은 맞은 줄 `FINDER_RESULTS_MAX`(200)개와 마지막 줄 둘까지다. 한 프레임에 만드는 줄은 보이는 영역에 비례한다. 항목이 `FINDER_FOREGROUND_MAX`(2,000)개보다 많으면 거르기, 순위, 자르기는 백그라운드에서 한 번에 하나만 돌고, 늦은 결과는 지금 것으로 보이지 않는다. render에서 거르거나 정렬하지 않는다.
  - 글자를 치는 것만으로 아무것도 고르지 않는다. `Confirmed`와 `Dismissed`는 찾기가 닫히고 포커스가 돌아간 뒤에 온다.
- **창 닫기.** 창의 닫기 단추와 시스템의 닫기는 gpui의 should-close 콜백으로 셸에 온다. 셸은 언제나 "지금은 닫지 않음"으로 답하고, 창을 닫는 것은 `CloseConfirmed`를 받은 등록한 쪽이다.
  - 저장 안 된 탭이 없으면 곧바로 `CloseRequested`와 `CloseConfirmed`다. 있으면 다른 층이 없을 때 확인을 한 번 띄우고(탭마다 묻지 않는다), 다른 층이 떠 있으면 아무 일도 없다. 저장 안 된 탭은 그 확인의 `저장 안 함`이라는 답 없이는 사라지지 않는다.
  - `모두 저장` 뒤의 걸린 닫기는 묶음의 모든 탭에 `report_saved`가 오고 묶음의 어느 탭도 저장 안 됨이 아닐 때만 확정된다. 쓰이지 않은 저장 뒤에 `CloseConfirmed`가 오는 일은 없다. 걸린 닫기는 등록한 쪽이 받은 `SaveRequested`마다 `report_saved`나 `report_save_failed` 하나를 하는 한 언제나 끝나고, 그 동안 둘째 확인은 뜨지 않는다.
- **물음.** 등록한 쪽의 물음은 같은 겹침 층에 뜨고 층의 규칙을 지킨다. `Answered`는 물음이 닫히고 포커스가 돌아간 뒤에 온다. 창이 먼저 닫히면 답이 오지 않는다.
- **배치의 글.** 유한한 판 1의 값을 잃지 않는다: `layout_from_text(&layout_to_text(&s)) == Ok(s)`. 읽히지 않거나 거절된 글은 등록한 쪽이 버리지 않고 다음 저장에도 그대로 쓴다.
- 호출자가 가정하면 안 되는 것(계약 48): 셸이 파일을 열거나 어느 항목이 파일인지 안다. 셸이 저장하거나 창을 닫는다. `CloseRequested` 뒤에 언제나 `CloseConfirmed`가 온다. 저장 안 됨이 아니게 된 탭은 저장되었다. 찾기의 목록이 항목 전부를 보인다. 물음은 언제나 답을 보낸다. `set_finder_items`가 닫힌 찾기를 다시 연다.

### 4.10 프로세스와 줄 단위 JSON-RPC

- 자식 프로세스는 argv로만 띄운다. `.cmd`와 `.bat`, PATH 탐색, 셸 문자열은 없다. 자식의 콘솔 창은 보이지 않는다.
- 표준 입출력으로 줄 단위 JSON-RPC를 주고받는다. 받은 값은 바꾸지 않고 넘긴다. 어긋난 입력은 버리지 않고 구분되는 오류로 올린다. 예외는 둘이다: 자식의 stderr(아래 줄)와, 계약 20이 장비 연결에만 둔 받는 쪽 분류(이 절 끝의 "장비 연결의 받기")다.
- 사건 큐의 한도는 16개다. stderr는 큐 길이가 15 미만일 때만 넣는다. 넘길 수 없는 stderr 바이트는 버리고 그 양을 센다. 버린 양은 그 뒤에 넘기는 어느 사건보다도 먼저 알린다. 메시지와 오류 사건은 큐가 넘치면 연결을 끝낸다. stderr는 사건 스트림을 놓거나 전송이 끝난 뒤에도 EOF나 읽기 실패까지 비운다. 스트림으로 알릴 수 없었던 누락도 연결의 누적값으로 조회할 수 있다. 계수가 범위를 넘으면 정확한 값이 아니라 하한임을 구분한다.
- 연결의 종료 이유가 처음 정해지면, 사건 스트림·자식 회수·대기 요청과 독립된 복제 가능한 종료 신호가 관측자를 깨운다. 값은 `end_reason`과 같고, 늦게 기다려도 같은 이유를 받으며, 한 관측자를 놓아도 다른 관측자에 영향이 없다. 신호는 연결·세션·프로세스의 소유를 늘리지 않고 폴링·타이머·새 스레드를 만들지 않는다. MCP 클라이언트는 이 신호를 그대로 넘긴다.
- 받은 JSON-RPC 메시지 객체나 그 `error` 객체 안에 같은 키가 두 번 이상 있으면 그 줄은 형식이 틀린 입력이다. 같은 키인지는 JSON 문자열의 escape를 푼 값으로 본다. 어느 값도 고르지 않는다. 그 줄은 원문과 함께 구분되는 오류로 올라가고, 요청·응답·알림 어느 것으로도 다루지 않는다. 기다리던 요청은 그 줄로 끝나지 않고 연결은 이어진다.
- 어떤 메시지도 다시 보내지 않는다. 응답 없이 끝난 요청은 오류 응답과도 성공과도 구분된다.
- 강제로 끝낼 수 있는 프로세스(`OwnedTree`)와 강제로 끝내지 않는 프로세스(`Cooperative`)는 띄울 때 구분된다. 뒤의 것은 이 계층의 어떤 경로로도 강제 종료되지 않는다.
- 상대에 관한 지식(이름, 인자, 환경 변수 이름, JSON 필드, 종료 코드의 뜻)은 이 크레이트에 없다. 재시도와 재연결은 없다. 기한 있는 대기(`wait_until`)와 한도 있는 회수(`reap_within`)는 계약 20이 더했다. 기한이 지나도 요청은 대기 중이고, 취소하거나 다시 보내지 않는다.
- 환경 변수를 읽지 않는다. 자식의 환경은 호출자가 정한다.
- 호출자가 가정하면 안 되는 것: 응답이 반드시 온다. stdout에는 JSON만 나온다. 자식은 stdin이 닫히면 끝난다. 종료 코드에 정해진 뜻이 있다. stderr가 모두 전해진다. stderr의 누락 알림이 연결의 오류나 종료다. stderr 누락이 없으면 사건을 늦게 비워도 된다. 종료 신호가 오면 프로세스가 끝났다. 종료 신호 뒤에 `Ended`가 곧 온다. 종료 신호가 오면 사건을 모두 받았다.
- MCP 클라이언트(stdio): `initialize` 절차를 쓰는 계열만 다룬다. 받아들이는 개정 목록과 개정별 차이는 한 곳에 있다. 목록 밖의 개정과 거절된 `initialize`는 원문이 붙은 구분되는 오류이고, 그 뒤 아무것도 새로 보내지 않는다.
- MCP의 연결을 여는 메시지와 도구 호출은 각각 한 번만 나간다. 도구 목록과 도구 결과는 원문 그대로 넘긴다. 결과의 뜻은 해석하지 않는다.
- MCP 층이 읽는 객체에 같은 키가 두 번 이상 있으면 그 요청은 원문이 붙은 형태 오류로 끝나고 성공 값으로 나오지 않는다. 원문 그대로 넘기는 값의 안쪽은 읽지 않으므로 해당하지 않는다. 읽는 객체의 목록은 `hbs_rpc.md`에 있다.
- 서버의 `ping`에는 답하고, 그 밖의 서버 요청에는 오류로 답하며 사건으로 알린다.
- MCP 규격의 타임아웃, 주기적 ping, 재연결, 강제 종료 권고는 따르지 않는다.
- MCP에서 호출자가 가정하면 안 되는 것: 연결이 열리면 기대한 도구가 있다. `isError`가 없거나 false면 도구의 도메인 성공이다.

계약 20이 넓힌 보장(장비용 `hbs_rpc`. 원문은 [hbs_rpc.md](../interfaces/hbs_rpc.md)의 "장비용 추가 (계약 20)", 결정 OD-37):

- **장비 연결의 받기.** 호출자의 분류표(`DevicePolicy`)를 준 연결(`connect_device`, `serve_stdio`)에만 있는, 계약 10 보장의 개정이다. 받은 요청과 알림마다 분류표가 `Urgent`, `Normal`, `Lossy` 가운데 하나를 고른다. 압력 아래에서, 곧 받는 큐에 정해진 여유 칸이 비어 있지 않으면, `Lossy`로 분류한 메시지와 형식이 틀린 줄(프로토콜 메시지가 아닌 줄)의 사건은 버리고 센다. 버림은 연결의 끝이 아니다. 버린 수는 그 뒤에 넘기는 어느 사건보다 먼저 알리고(`Dropped`), 연결의 누적값(`dropped()`)으로도 조회한다. 설계 4장이 요구한다: 형식 위반 줄, `log`, stderr가 safe와 cancel을 굶기지 못하게 한다.
- `Urgent`로 분류한 메시지는 받는 큐의 16칸 밖에 예약 칸 하나를 따로 가진다. `Normal`로 분류한 메시지, 해석된 메시지에 대한 사건, 읽기와 쓰기를 끝내는 사건은 계약 10과 같다: 16칸이 넘치면 연결이 끝난다. 자식의 stderr도 계약 10과 같다. 분류는 도착 순서를 바꾸지 않는다: 예약 칸에 든 `Urgent` 메시지도 그 앞에 온 사건 뒤에 온다.
- `connect`로 만든 연결은 계약 10의 보장을 그대로 지킨다: 아무것도 버리지 않고, `dropped()`는 늘 0이며, `Dropped` 사건이 없다.
- 보내는 쪽에서 `Urgent` 요청은 송신 대기열 16칸 밖의 칸 하나와 대기 요청 한도(32) 밖의 대기 칸 하나를 따로 가지며 먼저 쓰인다. 그래서 `Normal` 요청이 대기열과 한도를 채워도 긴급 요청 하나는 나간다. 긴급 칸이 차 있으면 다음 긴급 요청은 보내기 전에 거절된다. 이 칸은 `connect`의 연결에도 있다.
- 받는 쪽 연결(`serve_stdio`)에서는 표준 입력의 EOF를 그 입력을 읽는 스레드가 본다. 호출자의 스레드가 장비 IO에 막혀 있어도 종료 신호가 깨어난다.
- 호출자가 가정하면 안 되는 것(계약 20): 장비 연결에서 `Lossy` 메시지나 형식 위반 줄이 모두 사건으로 온다. `Dropped`가 연결의 오류나 끝이다. 기한이 무언가를 취소한다. EOF가 프로세스를 끝낸다.

계약 29a가 넓힌 보장(묶음 B의 받는 쪽 알림, `Flow` 칸, 받는 차례. 원문은 [hbs_rpc.md](../interfaces/hbs_rpc.md)의 "묶음 B의 추가 (계약 29a)"와 "받는 쪽 분류"의 "받는 차례", 꾸러미 S2-C의 결정 9절 행 a의 6과 7, 18절):

- 이 크레이트는 여전히 메서드 이름을 모른다. 어느 메시지를 어느 칸에 보낼지, credit을 얼마나 줄지는 호출자가 정한다.
- **받는 쪽이 보내는 알림.** 받는 쪽 연결(`serve_stdio`)은 `Server::notify`로 부모에게 알림을 보낸다. 알림은 `respond`와 같은 송신 대기열(`Normal`의 16칸)에 들고, `respond`와 `notify`는 부른 차례대로 쓰인다. 출력이 닫힌 뒤(`close_output()`, 쓰기 실패)에는 보내기 전에 `Closed`이고 아무것도 쓰지 않는다. 입력이 끝난 뒤(`InputClosed`)에도 출력이 닫힐 때까지 받는다. 거절의 차례는 `respond`와 같다.
- **`Flow` 칸.** `Lane::Flow`는 `Urgent`와 `Normal` 사이의 칸이고 송신 칸 `FLOW_SEND_SLOTS`(8)를 따로 가진다. 칸은 서로의 자리를 쓰지 않는다. 쓰는 스레드는 프레임 사이에서 `Urgent`, `Flow`, `Normal`의 차례로 꺼내고 한 칸 안에서는 넣은 순서다. 이미 쓰고 있는 프레임은 끊지 않는다. 그래서 흐름 조절 알림이 대기열의 일반 요청 뒤에 묶이지 않는다. 칸이 차 있으면 보내기 전에 `QueueFull`이고 기다렸다 보내거나 다시 보내지 않는다.
  - `notify_in(lane, ..)`의 거절 차례는 어느 칸에서나 계약 10의 `notify`와 같다: 프레임, 끝난 전송(`Closed`), 그 칸의 송신 칸(`QueueFull`). 알림은 id와 대기 칸을 쓰지 않는다. `Urgent` 알림은 긴급 송신 칸 하나를 쓰므로, 그 칸에 프레임이 있으면 긴급 요청도 `QueueFull`이다.
  - `request_in(Lane::Flow, ..)`은 `Flow`의 송신 칸으로 보내고 대기 한도(32)를 `Normal` 요청과 함께 센다. 긴급 대기 칸은 쓰지 않는다. 어떤 거절도 id와 대기 칸을 쓰지 않는다.
- **받는 차례.** 받은 줄은 읽기 스레드 하나가 읽은 차례대로 다룬다. 요청의 future가 그 응답으로 준비되는 것은, 그 응답보다 먼저 읽은 줄의 사건이 모두 `Events`에 들었거나 버린 수로 세어진 뒤다. 이 보장은 분류표가 없는 `connect`의 연결에도 있다. stderr는 다른 파이프라 이 차례 밖이다.
  - 호출자의 의무: 이 차례에 기대는 호출자는 응답의 future가 준비되면 기다리지 않고 `Events`를 비운다. 그러면 상대가 그 응답보다 먼저 쓴 메시지를 모두 사건으로 받거나 버린 수로 안다(꾸러미 S2-C의 결정 18절).
- 호출자가 가정하면 안 되는 것(계약 29a): 알림을 상대가 받았다(`Receipt`의 성공은 쓰기가 끝났다는 것뿐이다). `Flow` 프레임이 이미 쓰고 있는 프레임이나 `Urgent` 프레임을 앞지른다. 받는 쪽이 요청을 보낼 수 있다(묶음 D, 계약 39의 일이다). 이 크레이트가 credit을 세거나 스트림을 안다. 받는 차례의 보장이 stderr에도 있다.

계약 31이 넓힌 보장(장비용 프로세스의 종료와 확인. 원문은 [hbs_rpc.md](../interfaces/hbs_rpc.md)의 계약 31 절, 꾸러미 S3-C의 판정 26, 27절):

- **종료 정책 `SafeOnEof`.** 강제로 끝낼 수 있는 `OwnedTree`, 강제로 끝내지 않는 `Cooperative`에 더해, 어댑터와 시뮬레이터는 `SafeOnEof`로 띄운다. 그 자식은 부모와의 연결을 잃으면 저장한 안전 계획을 하고 스스로 끝난다. 이 계층은 그 자식을 강제로 끝내지 않는다. 그 자식의 자손을 남기지 않는 것은 연결을 쥔 엔진이 살아 있는 동안뿐이다. 연결이 없을 때의 자손은 이름 붙은 한계다.
- **`end_recorded`.** 이 계층이 자기가 띄우지 않은 프로세스를 끝내는 길은 이것 하나다. 다음 시작(`hbs_cli`)이 기록된 고아의 신원(PID와 생성 시각)으로 그 프로세스 하나만 끝낸다(뒤에 바뀜, main `5e0d66c`: 그 "시작"은 엔진 프로세스가 뜰 때가 아니라 장비를 잠그기 전의 길(벤치 연결, 탐침, 연결 없는 안전화, 명령줄 벤치 실행)이 모두 지나는 `hbs_cli`의 `src/bench/mod.rs`의 `before_lock`이다. [ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md)). 자손은 끝내지 않는다. 대상은 `SafeOnEof`로 띄운 프로세스의 기록된 신원뿐이고, `Cooperative`로 띄운 엔진의 신원을 주지 않는 것이 호출자의 의무다. 그래서 "`Cooperative`는 이 계층의 어떤 경로로도 강제 종료되지 않는다"는 그대로 선다. `hbs_rpc`와 `hbs_cli` 밖에서 이 함수를 부르지 못하게 gate의 `api` 규칙(`end-recorded-cli-only`)이 본다.
- **확인.** 감싼 Job의 확인(`containment()`)은 바로 위의 Job만 본다. 중첩 Job은 이름 붙은 한계다. 세 답(Job 안, kill-on-close, breakaway)은 각각 확인됨, 아님, 확인할 수 없음으로 갈린다.
- **칸.** 받는 쪽 연결의 여유 칸(`reserve`)과 보내는 쪽의 kick 칸(`KICK_SEND_SLOTS`)이 있다. 칸이 차면 보내기 전에 거절되고 기다렸다 보내거나 다시 보내지 않는다.
- 호출자가 가정하면 안 되는 것(계약 31): `end_recorded`가 자손까지 끝낸다. 중첩 Job의 바깥을 확인했다. `SafeOnEof`의 자식이 연결 없이도 자손을 남기지 않는다.

## 5. 프로토콜 묶음과 동결 시점

프로토콜은 메시지 묶음별로 동결한다. 실제 소비자가 써 본 뒤다. 메시지의 모양은 [설계 4장](../design/04-packs.md)의 프로토콜 v1 스케치에서 시작한다.

| 묶음 | 담는 것 | 골격을 병합하는 때 | 동결하는 때 |
|---|---|---|---|
| A | 열기, 호출, 안전 계획, 안전, 기록 핵심 | 1단계 앞(계약 18, 19) | 1단계 뒤 |
| B | 스트림, credit, 장벽, 워터마크 | 2단계 앞(계약 29) | 2단계 뒤 |
| C | 제어 메시지와 장비 쪽 멤버 가운데 3단계에 실제 소비자가 있는 것(취소, kick, 건강 점검, 적합성의 터널, 탐침의 제어선 보고, 선택 멤버). 디버그 메시지는 5단계, `driver.discover`와 벤치 세션의 제어는 4단계에 자라는 규칙으로 더한다 | 3단계 앞(계약 33) | 3단계의 안전 관문 뒤. 뒤에 더한 멤버는 그 단계 끝 |
| D | `command.run` | 5단계 앞(계약 39) | 5단계 뒤 |

- 프로토콜의 공개 안정 선언은 소유자의 실장비 검증 뒤다: 장비가 생긴 뒤, 실장비 확인표(ACC-7.3)와 탐침 보고 뒤에 한다(ACC-7.4. 처음에는 7단계였다. 7단계는 장비 없이 끝났고 선언은 아직 하지 않았다, [ADR 0035](../adr/0035-stages-4-to-7-in-one-codex-session.md)의 결정 8).
- 묶음 A와 기록 핵심은 1단계 끝에 동결했다(2026-11-21, 계약 18과 19).
- 묶음 B를 2단계 끝에 동결했다(2026-11-22, 계약 29). 이름 붙인 한계는 `hbs_wire.md` 14절이다.
- 묶음 C를 3단계 끝에 동결했다(2026-11-23, 계약 33). 덮는 것, 이름 붙인 한계, 자라는 규칙은 `hbs_wire.md` 14.2절이다.
- 4단계가 묶음 C에 더한 것(벤치 제어, 후보 조회, 벤치 관찰 알림)은 4단계 끝에 동결했다(2026-11-24). 기록은 `hbs_wire.md` 29~31절이다. 3단계 동결 바이트는 클라이언트가 `bench_control`을 밝히지 않으면 그대로다(S3-C 판정 77절의 6).
- 묶음 D(계약 39: `command.run`, `host.invoke`, `host.wait`, `host.record`)와 5단계가 제어 통로에 더한 것(디버그, 모니터, 수동 조작, 팩 관리)은 5단계 끝에 동결했다(2026-11-24, S3-C 판정 80절의 10·12). 기록은 `hbs_wire.md` 32·33절이고 손 대화록은 `fixtures\s5\`다. 앞 묶음의 동결 바이트는 그대로다. 2단계 개선이 묶음 D를 고친다(계산 출력과 `detail`, [ADR 0059](../adr/0059-calc-code-commands.md), `hbs_wire.md`의 「P2-C」, 3.8절). 32절의 요청과 앞의 답은 바이트 그대로다.
- 묶음 C는 3단계에 실제 소비자가 있는 멤버만 정의한다. 프로세스를 지나지 못한 멤버는 동결 기록에 이름 붙은 한계로 적는다(묶음 B 14.1절 전례). 제어 메시지 "안전 상태로"는 3단계에 두지 않고 4단계에 자라는 규칙으로 더한다([ADR 0032](../adr/0032-stage-3-contract-decisions.md) I의 4).
- 묶음 B 한계 4와 8을 닫아 바뀌는 기록 바이트는 아래 자라는 규칙의 이름 붙은 예외다. `RECORD_VERSION`과 판 줄은 오르지 않고, 바뀐 사례의 기준은 `fixtures\s3\runs\`에 새로 쓰며 1·2단계 파일은 얼린 기준으로 남는다(ADR 0032의 K).
- 동결한 묶음의 메시지를 바꾸면 기준 대화록과 기준 파일의 판 필드가 함께 바뀐다.
- **동결한 묶음이 자라는 규칙.** 동결한 묶음의 메시지와 기록의 줄은 바뀌지 않는다. 뒤의 묶음은 메서드, 줄, 선택 멤버를 더한다. 더하는 것은 바꾸는 것이 아니어서 `PROTOCOL`, `RECORD_VERSION`, 판 줄이 오르지 않는다. 줄 함수(`decode_line`, `encode_line`)의 단위 표 인자는 Rust 표면이고 바이트가 아니다. 그 표는 그 기록 자기의 머리로 만들고 살아 있는 레지스트리로 만들지 않는다. 근거는 [ADR 0028](../adr/0028-stage-2-contract-decisions.md)의 E(꾸러미 S2-C의 계획 OD-9)다.
- UI/UX 리뷰 물결 3이 5단계에 동결한 제어 통로에 자라는 규칙으로 더한다([ADR 0072](../adr/0072-ui-review-wave-3.md), 3.15절, `hbs_wire.md`의 「UXR-C4」): 선택 멤버, `pack.manage`의 작업 둘, 메서드 `permit.manage`. 앞 묶음의 동결 바이트와 손 기준은 그대로이고 판은 오르지 않는다. 지금은 계약 글뿐이고, 구현 꾸러미가 손 기준(`fixtures\s16\`)과 소비자를 등록한 뒤에 동결한다.
- 묶음은 한 타입만 보고 얼리지 않는다. 바깥 팩 fixture(`demo` 팩)가 2, 3, 5단계에서 창 없이 적재, 검사, 실행, 기록까지 통과해야 한다.

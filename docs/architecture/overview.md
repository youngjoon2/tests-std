# 아키텍처 개요

hbstudio 구조에서 모든 꾸러미가 지켜야 하는 것만 한 장에 적는다: 하나뿐인 경로, 계층, 의존 규칙 여덟(DR-1~DR-8), 불변식(I1~I15). 크레이트별 책임과 이유는 [설계 11장](../design/11-modules.md)에 있고 여기서 되풀이하지 않는다. 이 문서는 주도 세션이 고친다.

## 1. 경로는 하나다

테스트가 장비에 닿는 길은 이것 하나다. 제품 밖의 어떤 것도 테스트를 해석하지 않는다([설계 0·1장](../design/01-product-and-principles.md)).

```text
텍스트        .hbt, *.dut.toml, *.bench.toml, pack.toml       hbs_text, hbs_script, hbs_files
   ↓
레지스트리    타입, 동작, 명령, 팩, 단위의 불변 스냅샷        hbs_catalog, hbs_bench
   ↓
계획          테스트 + 레지스트리 + DUT 프로필(+ 배선)        hbs_plan
   ↓
엔진          가드, 관측자, 판정, 안전 계획 (hbs.exe)         hbs_engine, hbs_link, hbs_cli
   ↓
어댑터        접속점마다 프로세스 하나. 시뮬레이션은 hbs-sim.exe 하나
   ↓                                                          hbs_adapter, hbs_driver_*, hbs_simhost
장비          TCP, 시리얼, HID, 벤더 DLL                      hbs_transport
```

- 엔진은 일어난 일을 기록(`run.jsonl`)으로 쓴다. 결과는 기록의 투영이다(`hbs_record`, `hbs_run_store`).
- 프로세스는 셋으로 나뉜다. GUI(`hbstudio.exe`)는 엔진(`hbs.exe engine`)을 stdio 제어 통로로 부린다. 엔진은 어댑터를 장비 프로토콜(줄 단위 JSON-RPC, stdio)로 부린다. GUI는 장비에 닿지 않는다([설계 7장](../design/07-engine.md)).
- 같은 엔진 실행 파일이 CI 실행기다. GUI와 엔진은 같은 바이트로 각자 계획을 만들고 입력 다이제스트를 견준다.
- AI 에이전트가 시키는 앱의 조작은 새 경로가 아니다. 에이전트가 띄우는 조작 서버(`hbs_control_mcp`)는 대화의 이름 있는 파이프로 GUI에 닿을 뿐이고, GUI가 사람의 명령과 같은 길로 위의 경로를 탄다([ADR 0045](../adr/0045-ai-agent-operates-the-app.md), 계약 59).

## 2. 계층

의존은 UI → 모델 → IO → 순수 방향으로만 향한다. 크레이트의 책임은 [설계 11장](../design/11-modules.md)의 표다.

| 계층 | 정의 | 크레이트 |
|---|---|---|
| 순수 | 외부 크레이트, IO, 시계, 스레드가 없다. 입력이 같으면 결과가 같다 | `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_keymap`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_sim`, `hbs_debug` |
| IO | 파일, 프로세스, 프로토콜, 통신을 다룬다. gpui를 쓰지 않는다 | `hbs_rpc`, `hbs_wire`, `hbs_files`, `hbs_run_store`, `hbs_machine_store`, `hbs_link`, `hbs_engine_client`, `hbs_adapter`, `hbs_transport`, `hbs_agent`, `hbs_knowledge_mcp`, `hbs_control_mcp` |
| 실행 파일(창 없음) | 엔진과 CLI, 시뮬레이터 호스트, 드라이버, 제품 팩 `calc`의 계산 코드 명령 | `hbs_cli`(`hbs.exe`), `hbs_simhost`(`hbs-sim.exe`), `hbs_driver_std`, `hbs_driver_gdb`, `hbs_driver_t32`, `hbs_cmd_calc`(`hbs-cmd-calc.exe`) |
| 모델 | 화면이 쓰는 상태와 서비스. gpui를 쓰지만 그리지 않는다 | `hbs_workspace`, `hbs_station`, `hbs_runs`, `hbs_assist` |
| UI | 그린다 | `hbs_ui`, `hbs_shell`, `hbs_view_*` |
| 실행 파일(앱 창) | 조립만. 모델과 UI를 묶어 창을 띄운다. gpui를 쓴다(`tools/policy/layers.json`의 `layer: exe`, `gpui: all`) | `hbstudio`(`hbstudio.exe`) |
| 개발 전용 | 시험 도구. 제품에 들어가지 않는다 | `hbs_testkit` |
| 도구 | 네이티브 gate. 제품에 들어가지 않고, 다른 `hbs_*`에 의존하지 않으며 어느 크레이트도 그것에 닿지 않는다([ADR 0069](../adr/0069-native-gate-for-allsigned-pcs.md)) | `hbs_gate`(`hbs-gate.exe`) |

지금 작업공간에 있는 것은 뿌리 `Cargo.toml`의 `members` 목록이다(54개). 위 표의 크레이트는 모두 들어왔다. 크레이트는 단계마다 계약과 함께 들어왔고, 7단계 뒤의 `hbs_control_mcp`도 계약 59와 함께, `hbs_keymap`은 계약 변경 KEY-C([ADR 0064](../adr/0064-user-keymap-and-key-editor.md))와 함께, `hbs_cmd_calc`는 꾸러미 CALC-N2([ADR 0059](../adr/0059-calc-code-commands.md))와 함께, `hbs_gate`는 계약 꾸러미 E-C([ADR 0069](../adr/0069-native-gate-for-allsigned-pcs.md))와 함께 들어왔다([interfaces.md](interfaces.md)). 피벗 전 크레이트는 3단계 끝에 지웠고, 6단계가 셋(`hbs_agent`, `hbs_knowledge_mcp`, `hbs_view_conversation`)을 새 계약으로 가져왔다. `legacy\` 폴더는 7단계에 없어졌다(원천은 태그 `pre-pivot`).

## 3. 의존 규칙

gate가 기계로 검사한다. gate가 보지 못하는 부분은 "확인" 칸에 검토로 적었다. "금지 API"는 `layers` 단계의 소스 훑기와 `clippy` 단계의 금지 목록이다([quality-rules.md](quality-rules.md)의 "확인 칸의 뜻"). 번호는 [설계 11장](../design/11-modules.md)의 의존 규칙 1~8과 같다.

| ID | 규칙 | 확인 |
|---|---|---|
| DR-1 | 순수 크레이트에는 외부 크레이트, IO, 시계가 없다. 순서는 text → schema → script, catalog, bench, keymap → plan → record, engine, sim, debug다. `hbs_script`는 catalog와 plan에 의존하지 않는다 | gate(계층): 의존 순서, 외부 의존 0건(dev 의존은 `proptest`만). gate(금지 API): 소스 훑기(파일, 네트워크, 프로세스, 스레드, 환경 변수, 시계 읽기, stdio. 시험 코드 포함)와 순수 크레이트의 크레이트별 clippy 목록 |
| DR-2 | gpui는 모델과 UI 크레이트에만 나온다(조립 `hbstudio`도 쓴다: 위 표의 실행 파일(앱 창)이고 `tools/policy/layers.json`의 `layer: exe`, `gpui: all`이다. [AGENTS.md](../../AGENTS.md) 5절 규칙 2와 같다). 뷰는 `hbs_ui`, 모델 크레이트, 순수 크레이트에만 의존한다. 다른 뷰나 IO에는 의존하지 않는다 | gate(계층) |
| DR-3 | 프로세스를 띄우는 일은 `hbs_rpc`에만 있다. 장비 통신은 `hbs_transport`에만 있고 드라이버 실행 파일만 링크한다 | gate(금지 API): 프로세스 띄우기는 소스 훑기와 clippy 목록(`hbs_rpc`와 개발 전용 `hbs_testkit`만 예외), 장비 통신 API는 소스 훑기(`hbs_transport`와 `hbs_testkit`만 예외). gate(계층): `hbs_transport`에 닿는 것은 드라이버 크레이트뿐이다. 검토: 훑기가 못 보는 길(파일 API로 포트 이름을 여는 것) |
| DR-4 | `hbs_link`는 `hbs_cli`만 링크한다. 모델 크레이트는 `hbs_engine_client`로만 엔진에 닿는다 | gate(계층) |
| DR-5 | 전송 필드 이름은 `hbs_wire`에만 있다. 기준 대화록은 명세에서 손으로 쓴다. `hbs_testkit`의 상대 하나는 코덱 없이 원문 fixture 줄로 답한다 | gate(전송 필드 훑기): 목록에 적힌 이름만 본다. 전송 필드 목록은 `tools\policy\wire-fields.txt`와 `wire-keys.txt`에 있다. gate(계층): `hbs_testkit`이 `hbs_wire`에 닿지 않는다. 손으로 썼는지는 검토 |
| DR-6 | `hbs_sim`과 `hbs_simhost`는 드라이버에 의존하지 않고, 쌍둥이 쪽은 기술 파일을 해석하지 않는다(ADR 0032의 O, P) | gate(계층): 드라이버 크레이트 어느 것에도 닿지 않는다. `hbs_bench`의 기술 파일·템플릿 파서 모듈에 닿지 않는 것은 `api` 규칙 `twins-no-descriptor-parsing`이 본다(3단계 끝에 주도 세션이 두었다, main `b9fdab0`). `[sim]` 상대가 템플릿 해석을 함께 쓰는 한계는 ADR 0032의 P |
| DR-7 | `hbs_knowledge_mcp`에는 프로세스 띄우기, 네트워크, 쓰기가 없다 | gate(금지 API): 소스 훑기(프로세스와 `hbs_rpc`의 띄우기 API, 네트워크, 나열한 파일 쓰기 API)와 공통의 프로세스 띄우기 clippy 목록. 이 크레이트만의 clippy 목록은 없다. gate(계층): `hbs_agent`, 모델, UI 크레이트에 닿지 않는다. 검토: 훑기가 이름을 대지 못하는 타입으로 하는 쓰기 |
| DR-8 | `hbs_control_mcp`(AI 조작 통로)에는 프로세스 띄우기와 네트워크가 없고 `hbs_rpc`, `hbs_wire`에만 의존한다. 엔진, 장비, 에이전트, 모델, UI 크레이트에 닿지 않는다. 앱 쪽에서 그것을 쓰는 것은 `hbs_assist`뿐이고 조작은 조립이 사람의 명령과 같은 길로 한다([ADR 0045](../adr/0045-ai-agent-operates-the-app.md)) | gate(금지 API): `api` 규칙 `control-mcp`(`std::process`, `hbs_rpc`의 띄우기 API, `std::net`)와 공통의 spawn·ffi·device 규칙. gate(계층): 크레이트 행의 의존(`hbs_rpc`, `hbs_wire`, 시험의 `hbs_record`)과 `reach` 규칙(엔진, 장비, 에이전트, 지식 서버, 모델, UI 크레이트에 닿지 않음). 검토: 앱 쪽 끝이 판단하지 않고 옮기기만 하는지, 조작이 사람의 명령과 같은 가용성 함수를 지나는지 |

보충:

- `hbs_ui`는 다른 `hbs_*` 크레이트를 모른다. `hbs_shell`은 특정 패널이나 도메인 타입을 모른다. 등록한 쪽의 명령 id도 모른다: 셸 키가 돌리는 등록한 쪽의 명령은 그쪽이 `Command::bound_to`로 그 키에 묶는다(꾸러미 FU-GB, main `af19d08`). 새 패널은 새 뷰 크레이트 하나와 등록 한 줄이다.
- 매니페스트, lock 파일, gate의 계층 정책은 보호 경로다. 크레이트를 작업공간에 넣는 것은 계약을 병합하는 커밋이고, 병렬 worktree는 그 파일들을 건드리지 않는다([설계 12장](../design/12-migration.md)). 그 파일들(뿌리 `Cargo.toml`, `Cargo.lock`, `tools\policy\layers.json`)을 크레이트를 들일 때 고치는 것은 계약 꾸러미의 에이전트다. 그 꾸러미의 범위 파일이 이 파일들을 `protected`로 정확히 적는다. 주도 세션은 수락하고 병합한다. 그런 꾸러미는 한 번에 하나만 돈다. 크레이트를 들이지 않는 정책 조정은 주도 세션이 직접 커밋한다([lead.md](../process/lead.md) 10절).
- gate에 분류되지 않은 새 크레이트는 gate가 거부한다.

## 4. 불변식

어느 꾸러미도 깨면 안 된다. 깨야 할 이유가 생기면 구현하지 말고 보고서에 적는다. I1~I9는 피벗 전의 번호를 그대로 쓴다. 코드 주석이 이 번호를 인용한다.

| # | 불변식 | 근거 |
|---|---|---|
| I1 | **텍스트가 원천이고 무손실이다.** 테스트, 벤치, DUT 프로필, 팩은 텍스트다. 어떤 UTF-8 입력이든 `직렬화(해석(바이트)) == 바이트`이고 편집은 건드린 바이트만 바꾼다. 카드, 폼, 다이어그램은 투영이고 두 번째 가변 모델이 없다. UTF-8이 아니면 명시적 오류다 | [1장](../design/01-product-and-principles.md), [6.10절](../design/06-script-format.md) |
| I2 | **줄 식별자는 안정이다.** 줄마다 `LineId`가 있고 편집과 되돌리기를 넘어 유지된다. 줄의 내용에서 만들지 않는다 | [6.10절](../design/06-script-format.md) |
| I3 | **파생한 것은 자기 판을 안다.** 계획, 검사, 제안, 디버그 위치는 만들어진 판과 작업공간 상태(DUT 프로필, 벤치, 대상)를 달고 "현재 / 낡음"으로 보인다. 낡은 것을 현재처럼 보이지 않는다 | [2장](../design/02-domain-model.md) |
| I4 | **모르는 것은 값이다.** 풀리지 않은 명령, 해석 못 한 값, 상태를 모르는 장비는 원문과 함께 그대로 보인다. 이름에서 뜻을 추론하지 않는다. 그런 줄이 든 계획은 사전 점검에서 거부한다 | [1장](../design/01-product-and-principles.md) |
| I5 | **섞지 않는다.** 단계(저장됨 / 정적 검사 / 사전 점검 / 시뮬레이션 실행 / 벤치 실행), 위치(계획 / 실행 중 / 측정 / 기록), 출처, 원천은 서로 다른 것이다. 모든 시각에는 시계 이름이 붙는다 | [1장](../design/01-product-and-principles.md) |
| I6 | **한 기능에 한 경로.** 대체 드라이버, 고르지 않은 시뮬레이션, 빠진 한계·단위·배선의 기본값이 없다. 경로가 죽으면 그 기능은 "쓸 수 없음(이유)"이고 다른 것으로 대신하지 않는다 | [1장](../design/01-product-and-principles.md) |
| I7 | **한 번만 보낸다.** 요청을 재전송하지 않는다. 호출은 끝남 / 실패 / 알 수 없음으로 끝나고, 알 수 없는 것은 엔진이 읽어서 확인한다. 낡은 제어 요청은 가드 토큰이 막는다 | [4장](../design/04-packs.md), [8장](../design/08-debugging.md) |
| I8 | **종료는 정책이고 EOF는 강제 종료가 아니다.** `Cooperative`로 띄운 프로세스(엔진)는 어느 경로로도 강제 종료하지 않는다. 어댑터는 `SafeOnEof`로 띄우고 stdin이 닫히면 저장된 안전 계획을 실행한다. 어댑터를 끝내는 것은 엔진의 내리기 절차와 사다리뿐이다 | [7장](../design/07-engine.md) |
| I9 | **검사와 실행은 저장된 파일이 대상이다.** 숨은 자동 저장은 없다. 기록은 실행한 바이트를 품는다 | [7장](../design/07-engine.md) |
| I10 | (없앰. 옛 실행 도구의 실행 방식에 관한 것이었다. 번호는 다시 쓰지 않는다) | |
| I11 | **테스트는 역할을 부르고 벤치가 묶는다.** 테스트와 명령 스키마에는 장비 모델, 포트, 주소가 나오지 않는다. 배선은 벤치 파일에 명시적으로 있다. 실행 한 번에는 DUT 프로필이 하나다 | [1장](../design/01-product-and-principles.md), [2장](../design/02-domain-model.md) |
| I12 | **가드는 플러그인 층 아래에 있다.** 테스트, 그룹, 코드 명령의 콜백, 수동 조작, 디버그 중의 동작이 모두 가드를 지난다. 가드만 `CheckedCall`을 만들고 장비 링크는 그것만 받는다. 한계를 넘는 호출은 거부하고 깎지 않는다 | [4장](../design/04-packs.md), [7장](../design/07-engine.md) |
| I13 | **시뮬레이션은 어디서나 라벨을 단다.** 기록의 모든 줄, 모든 보기, 내보내기, 종료 코드에서 대상이 유지된다. 시뮬레이션 통과는 드라이버를 증명하지 않는다 | [7장](../design/07-engine.md), [13장](../design/13-risks-and-exclusions.md) |
| I14 | **계약은 하나고 뒷문은 없다.** 제품에 실린 드라이버, 쌍둥이, 표준 명령은 사용자 팩과 같은 매니페스트, 프로토콜, 적합성 시험을 쓴다 | [1장](../design/01-product-and-principles.md) |
| I15 | **안전은 읽어서 확인한다.** 모든 종료 경로가 안전 계획을 실행한다. 도달 여부는 엔진이 장비의 상태를 읽어 확인하고, 확인하지 못한 것은 그렇게 이름을 부른다. 팩이 말한 것을 사실로 기록하지 않는다 | [7장](../design/07-engine.md) |

## 5. 상태가 흐르는 방식

Rust 코드는 Zed의 방식을 따른다([quality-rules.md](quality-rules.md) 11장).

- 모델 서비스는 gpui entity다. 불변 `Arc` 스냅샷을 내고 사건을 보낸다.
- 뷰는 스냅샷으로 그린다. render 안에서 계산하지 않는다.
- 상태 변경은 포그라운드에서만 한다. IO와 1 ms를 넘는 일은 백그라운드 executor로 간다. 늦게 온 결과는 입력이 이미 바뀌었으면 적용하지 않는다.
- 엔진과 어댑터는 스레드를 쓴다. 비동기 런타임은 없다.
- 선택과 "위치로 이동"은 패널이 공유하는 상태이고 모델 계층 한 곳에 있다.

## 6. 관련 문서

| 문서 | 내용 |
|---|---|
| [설계](../design/11-modules.md) | 크레이트별 책임, 의존 규칙의 이유, Rust 방식 |
| [runtime.md](runtime.md) | 실행 구조: 프로세스와 띄우는 자리, 통로, 스레드, 주요 흐름, 디스크 위의 상태, 빌드와 설치 배치, 시계 |
| [code-map/README.md](code-map/README.md) | 코드 지도의 색인: 뿌리 폴더, 크레이트 54개의 표, 기능에서 코드로, 고치는 법. 크레이트마다의 파일 지도는 [pure.md](code-map/pure.md), [io.md](code-map/io.md), [app.md](code-map/app.md) |
| [interfaces.md](interfaces.md) | 단계마다 먼저 병합하는 계약의 목록과 상태 |
| [quality-rules.md](quality-rules.md) | 규칙 목록과 확인 방법 |
| [dependencies.md](dependencies.md) | 허용 의존성과 요청 절차 |
| [requirements.md](../spec/requirements.md), [ux.md](../spec/ux.md), [glossary.md](../spec/glossary.md) | 요구, 화면 기준, 용어 |
| [functional-spec.md](../spec/functional-spec.md) | 기능 사양서: 구현된 기능마다 입구, 규칙과 한계, 검증 수준, 크레이트 |
| [handover.md](../process/handover.md) | 이어받기 안내: 지금 상태, 열린 일, 처음 할 일 |

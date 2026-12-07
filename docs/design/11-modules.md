# 11. 모듈 지도

목차와 확정된 결정은 [README](README.md)에 있다.

**크레이트 표.** 기존 크레이트를 어떻게 하는지는 [부록 A](appendix-a-reuse-map.md)에 있다.

| 계층 | 크레이트 | 책임 |
|---|---|---|
| 순수 | `hbs_text` | 무손실 핵: 소유한 원문, 물리 줄, 패치와 재해석, `LineId`, 상한 있는 스냅샷 이력, 판, 줄 비교와 조각별 반영 |
| 순수 | `hbs_schema` | 정확한 십진수, 단위와 차원, 값과 인자 타입, 효과 등급, 출처, 판정 |
| 순수 | `hbs_script` | `.hbt` 구문: 명령 지식 없이 구조와 토큰을 코드 상수의 깊이 상한(`MAX_DEPTH`)까지 해석. 상한에 닿은 줄은 진단 `depth-limit`과 함께 깨진 줄로 남는다. 조건 문법(시뮬레이션 규칙과 공용). 구조 편집 |
| 순수 | `hbs_catalog` | 레지스트리: 타입, 동작, 명령, 팩, 단위의 타입 있는 모델과 검색. 세대 id |
| 순수 | `hbs_bench` | 벤치, DUT 프로필(`extends`), 시뮬레이션 모델, 매니페스트, 기술 파일의 모델, 복호기, 템플릿 파서. 역할 해석, 한계, 안전 지문 |
| 순수 | `hbs_keymap` | 키 차례의 문법과 정규형, 닫힌 키 문맥, 동작과 키 정책, 카탈로그와 잠긴 묶음, 사용자 키 파일의 행(트리에서), 행의 판정, 유효 표와 충돌([ADR 0064](../adr/0064-user-keymap-and-key-editor.md), [ADR 0065](../adr/0065-keys-and-bench-safety.md)). `hbs_text`와 `hbs_schema`에만 의존한다. 계약 변경 KEY-C가 골격으로 들이고 KEY-N1이 채운다 |
| 순수 | `hbs_plan` | 결합과 계획: 스키마에 인자 묶기, 바이트 범위 진단, 계획 IR, 정적 검사, 자원 관계, 편집 영향 |
| 순수 | `hbs_engine` | IO 없는 실행 핵: 가드, 관측자, 판정 규칙, 자원, 안전 계획과 사다리, 디버그 제어 |
| 순수 | `hbs_record` | 사건 모델, 판정 접기, 내보내기 |
| 순수 | `hbs_sim` | 쌍둥이 해석기, DUT 규칙, 가상 시간 |
| 순수 | `hbs_debug` | 중단점, 조작, 재생 표, 실행 중 위치의 거울 |
| IO | `hbs_rpc` | 자식 프로세스 규칙, 줄 단위 JSON-RPC, MCP 연결. 추가: 서버 루프, 기한 있는 대기, 한도 있는 회수, 우선순위 칸, `SafeOnEof` |
| IO | `hbs_wire` | 장비 프로토콜, 제어 프로토콜, 기록 줄, 지식 스냅샷의 타입 있는 모양. 전송 필드 이름은 여기에만 있다 |
| IO | `hbs_files` | TOML 코덱(범위 포함), 팩 발견, 다이제스트, 이미지 구간 판독기 |
| IO | `hbs_run_store` | 프로젝트의 기록 폴더 |
| IO | `hbs_machine_store` | PC 단위 저장: 신뢰 기록, 허가, 장비 잠금, 통전 기록부 |
| IO | `hbs_link` | 어댑터 호스팅. `CheckedCall`만 받는다. 적합성 세션(터널로만 연다)과 그 판정 |
| IO | `hbs_engine_client` | 모델 계층이 엔진에 닿는 유일한 길 |
| IO | `hbs_adapter` | 제품 어댑터 런타임(EOF 감시, 시각 찍기, credit) |
| IO | `hbs_transport` | TCP, 시리얼, HID, DLL 적재. 얇은 통신 trait. 순수 크레이트 `hbs_bench`(주소의 모양)와 `hbs_schema`(원문 표지의 낱말, 꾸러미 UXR-FIN)에만 의존한다. 3단계의 1부는 TCP, 시리얼 열기, 메모리 쌍이고 DLL 적재는 5단계 `hbs_driver_t32`와 함께 온다 |
| IO | `hbs_agent`, `hbs_knowledge_mcp` | ACP 클라이언트와 변경 제안, 조회 전용 지식 통로 |
| IO | `hbs_control_mcp` | AI 조작 통로: 에이전트가 띄우는 stdio MCP 서버(실행 파일)와, 대화마다 앱이 여는 이름 있는 파이프의 앱 쪽 끝(`hbs_assist`가 쓴다). 판단은 앱이 한다([ADR 0045](../adr/0045-ai-agent-operates-the-app.md), 계약 59) |
| 실행 파일 | `hbs_cli`(`hbs.exe`), `hbs_simhost`(`hbs-sim.exe`), `hbs_driver_std`, `hbs_driver_gdb`, `hbs_driver_t32` | 엔진과 CLI, 시뮬레이터 호스트, 기술 파일 실행기, GDB RSP 드라이버, TRACE32 드라이버 |
| 실행 파일 | `hbs_cmd_calc`(`hbs-cmd-calc.exe`) | 제품 팩 `calc`의 계산 코드 명령 프로그램. 묶음 D를 stdio로 말하고 인자만으로 값을 낸다. 장비, 엔진, 저장소, 모델, UI에 닿지 않는다. 정규식 크레이트는 이 크레이트에만 있다([ADR 0059](../adr/0059-calc-code-commands.md)). 계층 표에는 계약 P2-C가 넣었고 크레이트는 꾸러미 CALC-N2가 만들었다 |
| 모델 | `hbs_workspace` | 문서, 판, 선택, 파일 IO, 파생 계획, 레지스트리 공급, 설정 |
| 모델 | `hbs_station` | 엔진 세션, 장비, 무장, 모니터, 수동 조작 |
| 모델 | `hbs_runs` | 실행 제어, 결과, 디버그 연결 |
| 모델 | `hbs_assist` | 대화, 제안 검토 |
| UI | `hbs_ui` | 위젯 키트와 테마. 추가: 문서 편집기 위젯(`editor::DocumentEditor`), picker(`Picker`), 표(`Table`), 트리(`Tree`), 토글(`Toggle`), 모달(`Modal`), 메뉴(`Menu`), 콤보 상자(`ComboBox`), 띠 그래프(`debug_display::StripChart`) |
| UI | `hbs_shell` | 창, dock, 패널 등록, 키맵(셸 동작의 기본 키와 유효 표의 등록, 키 대기 표시). 추가: 문서 탭, 명령 팔레트, 배치 저장 |
| UI | `hbs_view_source`, `_steps`, `_diagram`, `_explorer`, `_command`, `_problems`, `_settings`, `_bench`, `_dut`, `_packs`, `_monitor`, `_run`, `_results`, `_conversation`, `_review`, `_welcome` | 패널 하나에 하나 |
| 실행 파일 | `hbstudio` | 조립만 |
| 개발 전용 | `hbs_testkit` | 한도 있는 감독기, 원문 fixture로 답하는 결함 상대, 가짜 GDB 상대, 대역 디버거 DLL |
| 도구 | `hbs_gate`(`hbs-gate.exe`) | 네이티브 gate: `tools\gate.ps1`의 단계가 꾸러미마다 옮겨 오고 `tools\gate.cmd`가 지어 돌린다. 옮기지 않은 단계가 남아 있는 동안은 `[gate] INCOMPLETE`로 끝나고 PASS를 내지 않는다. 제품이 아니다: 앱 실행 폴더에 없고, 다른 `hbs_*`에 의존하지 않으며, 어느 크레이트도 그것에 의존하지 않는다([ADR 0069](../adr/0069-native-gate-for-allsigned-pcs.md). 계약 꾸러미 E-C가 비계로 들였다) |

계약 32(장비, 시계, 통신의 trait)는 세 크레이트에 단위로 나뉜다: 32a `hbs_engine`, 32b `hbs_link`, 32c `hbs_transport`([ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 B). 적합성 세션의 `device.invoke`는 가드를 지나지 않고, 주소를 받지 않으며 터널로만 지어지는 둘째 타입으로 나간다. `device.invoke`를 짓는 타입은 `CheckedCall`과 그것 둘뿐이다(ADR 0032의 N, 품질 규칙 HB-11).

**의존 규칙.** gate가 기계로 검사한다. 리뷰어의 눈에 맡기지 않는다.

1. 순수 크레이트에는 외부 크레이트, IO, 시계가 없다. 순서는 text → schema → script, catalog, bench, keymap → plan → record, engine, sim, debug다. `hbs_script`는 catalog와 plan에 의존하지 않는다. 크레이트별 clippy 금지 목록(`std::fs`, `std::net`, `std::process`, 시간 원천, 스레드)이 이것을 강제한다.
2. gpui는 모델과 UI 크레이트에만 나온다(조립 `hbstudio`도 쓴다: 위 표의 실행 파일이지만 앱 창을 띄우므로 `tools/policy/layers.json`의 `layer: exe`, `gpui: all`이다. [AGENTS.md](../../AGENTS.md) 5절 규칙 2와 같다). 뷰는 `hbs_ui`, 모델 크레이트, 순수 크레이트에만 의존한다. 다른 뷰나 IO에는 의존하지 않는다.
3. 프로세스를 띄우는 일은 `hbs_rpc`에만 있다(예외 하나: 도구 계층, 규칙 10). 장비 통신은 `hbs_transport`에만 있고 드라이버 실행 파일만 링크한다. 이것은 옛 "프로세스와 네트워크는 `hbs_rpc`에만" 규칙을 고친 것이다.
4. `hbs_link`는 `hbs_cli`만 링크한다. 모델 크레이트는 `hbs_engine_client`로 엔진에 닿는다.
5. 전송 필드 이름은 `hbs_wire`에만 있다(gate가 훑는다). 기준 대화록은 명세에서 손으로 쓴다. 시험 대상 코덱이 뱉은 것을 쓰지 않는다. `hbs_testkit`의 상대 하나는 코덱 없이 원문 fixture 줄로 답한다.
6. `hbs_sim`과 `hbs_simhost`는 `hbs_driver_std`에 의존하지 않고, 쌍둥이 쪽은 기술 파일을 해석하지 않는다(`hbs_bench`의 기술 파일·템플릿 파서 모듈에 닿지 않는다). 둘은 `hbs_bench`에 의존하므로 크레이트 간선이 아니라 `api` 규칙이 이것을 본다. 그 규칙은 기술 파일 계약(35)의 행이 병합될 때 들어온다([ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 O).
7. `hbs_knowledge_mcp`는 규칙을 그대로 지킨다: 프로세스, 네트워크, 쓰기가 없다.
8. `hbs_control_mcp`에는 프로세스 띄우기와 네트워크가 없다. 엔진, 장비, 에이전트, 모델, UI 크레이트에 닿지 않고, 앱에 닿는 길은 그 대화의 조작 통로(이름 있는 파이프)뿐이다. 앱 쪽에서 그것을 쓰는 것은 `hbs_assist`뿐이고, 조작을 하는 것은 사람의 명령과 같은 길의 조립이다([ADR 0045](../adr/0045-ai-agent-operates-the-app.md)). gate의 `reach` 규칙과 `api` 규칙 `control-mcp`가 본다.
9. `hbs_cmd_calc`는 `hbs_text`, `hbs_schema`, `hbs_rpc`, `hbs_wire`, `hbs_adapter`(제품 어댑터 런타임: EOF 감시)에만 의존하고 장비, 엔진, 링크, 저장소, 모델, UI 크레이트에 닿지 않는다(`reach` 규칙). 정규식 크레이트 `regex`는 이 크레이트만 쓴다(`api` 규칙 `regex-only-in-calc`, [ADR 0059](../adr/0059-calc-code-commands.md)).
10. 도구 계층의 `hbs_gate`는 다른 `hbs_*`에 의존하지 않고, 어느 크레이트도 그것에 닿지 않는다(`reach` 규칙). gpui가 없고 장비 통신과 외부 함수 선언이 없다(`device`, `ffi` 규칙). 규칙 3의 명시 예외로 gate가 돌리는 프로그램(cargo, git, cargo-deny, 빌드 자리 도우미)을 argv로 띄운다: `api` 규칙 `spawn`이 `@tool`을 뺀다. `.cmd`를 띄우거나 셸 문자열을 짓지 않는다([ADR 0069](../adr/0069-native-gate-for-allsigned-pcs.md)).

**Rust 방식(Zed를 따른다).** `AGENTS.md` 11절에 적는다. 별도 검토가 붙는 꾸러미(장비 안전과 프로토콜에 닿는 크레이트)에서는 검토 에이전트가 확인하고, 그 밖의 꾸러미는 단계 끝마다 두는 단계 전체의 검토가 본다([ADR 0026](../adr/0026-light-process-and-stage-3-first.md)).

- 모델 서비스는 gpui entity다. 불변 `Arc` 스냅샷을 내고 사건을 보낸다. 스냅샷은 싸게 복제된다.
- 뷰는 스냅샷으로 그리고 render 안에서 계산하지 않는다.
- 1 ms를 넘는 일은 백그라운드 executor로 간다. 엔진과 어댑터는 스레드를 쓰고 tokio는 쓰지 않는다.
- 행은 높이가 고정이고 가상화한다. 할당은 보이는 항목 수에 비례한다.
- 상한은 코드 상수다. 크레이트는 작고 한 가지 일을 한다.

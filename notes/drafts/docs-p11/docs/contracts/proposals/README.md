# hilbench 제안서

hbstudio가 hilbench 소유자에게 내는 인터페이스 요청 11건의 초안이다. 결정 D1(디버거는 계획 재생 + 디버그 제어 계약, 계약은 매니저가 설계해 hilbench에 제안)과 계획 4장 "hilbench에 낼 제안"에 따라 hbstudio 매니저가 작성하고 유지한다. hilbench 쪽에 전달하는 것은 제품 책임자(사용자)다.

## 무엇이고 무엇이 아닌가

- 제안서는 **요청**이다. 여기 적힌 도구·필드·값·오류 코드·capability 이름은 현재 hilbench에 없다. 다른 문서나 지시서에서 인용할 때는 반드시 "제안"이라고 적는다.
- hilbench의 현재 동작은 `docs\01`~`05`에서만 가져왔고 (문서 NN §N)으로 표시했다. 그 밖은 "가정"이라고 적었다.
- 문서 01~05에 있는 인터페이스의 빠진 세부(JSON 필드 등)를 어떻게 가정했는지는 여기가 아니라 가정 목록(`docs\contracts\assumed-contract.md`)에 둔다. 제안서는 "지금 없는 것을 새로 요청"할 때만 쓴다.
- 제안서는 hbstudio의 내부 설계를 정하지 않는다. "hbstudio가 하는 일"은 화면에서 관찰되는 동작만 적는다(결정 D7).

## 용어

| 용어 | 뜻 |
|---|---|
| capability | hilbench `capabilities` 조회가 알려 주는 지원 기능 항목. 버전이 아니라 이것으로 지원을 판단한다(문서 04 §1) |
| 대역 | 개발 전용 hilbench 시험용 대체 실행 파일. 가정한 계약(과 제안 계약)대로 응답한다. 제품에 들어가지 않는다 |
| 연동 미검증 | 실제 hilbench로 확인하지 못했다는 표시. 이 PC에는 hilbench 설치본이 없다(결정 D2) |
| 슬롯 | 같은 TC#/Sequence를 가진 행 묶음(문서 02 §1) |

## 상태

11건 모두 **초안, 미전달**이다(P1~P8은 2026-11-16, P9~P11은 2026-11-17 기준). hilbench 쪽 답이 오면 매니저가 아래 표와 해당 파일 첫 문단의 상태를 고치고, 수용된 형태가 초안과 다르면 그 파일을 수용된 형태로 다시 쓴다.

## 색인

| 번호 | 파일 | 요청 한 줄 | capability 이름(제안) | 상태 |
|---|---|---|---|---|
| P1 | `P1-debug-control.md` | 슬롯 경계 정지·step·breakpoint와 명령 단위 이벤트 | `debug_control` | 초안, 미전달 |
| P2 | `P2-slot-plan-metadata.md` | 슬롯별 계획(관측 창, 근거 행과 규칙, 역할, 직접 대기, 증거 종류)을 hilbench가 계산해 제공 | `slot_plan` | 초안, 미전달 |
| P3 | `P3-params-schema.md` | catalog에 Params 값의 타입·단위·필수·조건 | `params_schema` | 초안, 미전달 |
| P4 | `P4-source-row-locator.md` | 검사 오류·진행·이벤트·결과에 원본 행 식별자와 스크립트 해시 | `source_locator` | 초안, 미전달 |
| P5 | `P5-json-result-summary.md` | SUMMARY와 같은 내용의 JSON 결과 | `result_summary_json` | 초안, 미전달 |
| P6 | `P6-safe-abort.md` | 중단의 종료 상태, 시간 한도, 부분 결과 표시 | `safe_abort` | 초안, 미전달 |
| P7 | `P7-readonly-mcp-scope.md` | 조회 도구만 내놓는 읽기 전용 MCP 범위 | `readonly_mcp_scope` | 초안, 미전달 |
| P8 | `P8-start-idempotency.md` | 실행 시작의 중복 방지 키 | `start_idempotency` | 초안, 미전달 |
| P9 | `P9-profiles.md` | 프로필(보드) 목록, 프로필별 catalog·KB와 명령 출처, 실행의 프로필 입력, 풀린 DUT 조회 | `profiles` | 초안, 미전달 |
| P10 | `P10-time-semantics-and-authoring-format.md` | 행 WindowTime의 미정 다섯(필수 질문), hbstudio 저작 형식의 채택(선택) | `authoring_format`(선택 요청만) | 초안, 미전달 |
| P11 | `P11-command-classification.md` | catalog의 명령별 분류·대기 성격·역할(완전함 포함)·증거 종류 | `command_classification` | 초안, 미전달 |

제안 사이의 의존: P1은 P4의 행 식별자 정의와 P6의 안전 종료를 사용한다. 나머지는 서로 독립이라 따로 수용·거절할 수 있다.

P2~P11은 같은 틀을 쓴다: 문제(문서 인용) → 최소 요청 → capability 이름(제안) → hbstudio가 이것으로 하는 일 → 없을 때 hbstudio의 동작 → 열린 질문. P1은 계약 초안이라 더 길다.

## 적용 규칙

1. **capability로만 켠다.** 제안한 기능에 기대는 hbstudio 동작은 hilbench `capabilities`가 그 항목을 알려 줄 때만 켜진다. hilbench 버전이나 도구 이름의 존재로 추측하지 않는다(문서 04 §1).
2. **없이도 항상 시험한다.** 대역은 두 구성으로 돈다: 문서 01~05에 있는 것만 / 제안 포함(계획 9장). 제안에 기대는 기능은 두 구성 모두에서 시험한다. 제안 포함 구성에서는 동작하고, 문서만 구성에서는 각 제안서의 "없을 때" 동작을 한다.
3. **흉내 내지 않는다.** capability가 없으면 그 조작은 숨기지 않고 이유와 함께 비활성으로 둔다. 다른 경로, 캐시된 답, hbstudio의 추측으로 같은 기능인 척하지 않는다(계획 5.3 "한 기능에 한 경로").
4. **대역에서의 통과는 연동 검증이 아니다.** 제안 기능은 실제 hilbench가 수용하고 구현해 확인되기 전까지 "연동 미검증"이다.
5. **이름은 hilbench가 정한다.** 수용 과정에서 이름이나 형태가 바뀌면 hbstudio가 맞춘다. hilbench 관련 문자열을 한 모듈에 모아 두는 이유다(계획 5.2).

# 범용 임베디드 테스트 벤치 스튜디오 설계

> **상태: 구현이 따르는 설계.** hbstudio가 테스트를 직접 실행하는 범용 임베디드 테스트 벤치 스튜디오로 바뀐 뒤(2026-11-19)의 규범 설계다. 구현과 검토는 이 폴더를 따른다. 장마다 파일이 하나라서 작업 하나에 필요한 장만 가리킬 수 있다.

처음 읽는다면 [0장](00-conclusion-and-decisions.md), [1장](01-product-and-principles.md), [2장](02-domain-model.md)을 읽고, 그다음 작업이 가리키는 장을 읽는다.

## 파일

| 파일 | 장 | 다루는 것 |
|---|---|---|
| [00-conclusion-and-decisions.md](00-conclusion-and-decisions.md) | 0. 결론과 확정된 결정 | 상태와 남은 결정 O1~O9의 권장 기본값, 결론, D1~D5 |
| [01-product-and-principles.md](01-product-and-principles.md) | 1. 제품 정의와 원칙 | 제품 정의, 원칙 여덟, 정직성 규칙 |
| [02-domain-model.md](02-domain-model.md) | 2. 도메인 모델 | 개념 표와 그 관계 |
| [03-device-types.md](03-device-types.md) | 3. 장비 타입 | 첫 릴리스의 타입, 효과 등급, 그룹, 안전 상태, 쌍둥이 |
| [04-packs.md](04-packs.md) | 4. 팩 구조 | 매니페스트, 장비 프로토콜 v1, 수명주기, 버전, 신뢰, 장비 없이 시험하기, 검증 수준 |
| [05-command-model.md](05-command-model.md) | 5. 명령 모델 | 명령의 네 종류, 정의의 모양, 레지스트리 스냅샷, 정적 검사 목록 |
| [06-script-format.md](06-script-format.md) | 6. 스크립트 형식 | `.hbt` 형식 전체: 줄과 이름, 값과 단위, 문법, 창과 시간, 줄마다의 의미, 판정, 그룹과 반복, 진단, 도구 기능, 시나리오 |
| [07-engine.md](07-engine.md) | 7. 실행 엔진 | 프로세스 모델, 명령줄, 시간, 가드와 한계, 무장, 안전 계획과 사다리, 종료 경로, 장비 소유, 시뮬레이션, 기록 |
| [08-debugging.md](08-debugging.md) | 8. 디버깅 | 중단점, 단계 실행, 일시 정지와 그 한계, 실시간 들여다보기 |
| [09-ai.md](09-ai.md) | 9. AI 지원 | 지식 통로, 제안 대상, DUT 프로필 허용 목록, 검토 표시 |
| [10-ui.md](10-ui.md) | 10. UI | 화면별 Zed 본보기와 차이, 편집기 최소 기능, 상태 낱말 |
| [11-modules.md](11-modules.md) | 11. 모듈 지도 | 크레이트 표, 의존 규칙, Rust 방식 |
| [12-migration.md](12-migration.md) | 12. 이행 계획 | 일하는 방식, 0~7단계의 꾸러미와 수용, 안전 관문, 프로토콜 동결 |
| [13-risks-and-exclusions.md](13-risks-and-exclusions.md) | 13. 위험과 제외 | 위험과 첫 릴리스에서 뺀 것 |
| [14-example.md](14-example.md) | 14. 예제 | 타입 정의, DUT 프로필, 시뮬레이션 모델, 벤치, 사용자 드라이버와 명령, 테스트, 기록 줄 |
| [15-owner-decisions.md](15-owner-decisions.md) | 15. 남은 소유자 결정 | O1~O9의 선택지, 영향, 권장 |
| [16-stages-3-to-7.md](16-stages-3-to-7.md) | 16. 3~7단계: 기능, 사용 사례, 구현 계획 | 2단계 끝에 쓴 3~7단계의 기능, 사용 사례(UC), 계약과 물결 표, 넘겨받은 일, 3단계 안전 관문 전체, 장비 없는 검증, 소유자 몫, 일정 추정. 3단계는 12장을 읽은 계획이고 4~7단계는 잠정이다(ADR 0026 결정 4) |
| [appendix-a-reuse-map.md](appendix-a-reuse-map.md) | 부록 A. 현재 코드 재사용 지도 | 옛 크레이트마다 가져가는 것과 버리는 것 |
| [appendix-b-format-candidates.md](appendix-b-format-candidates.md) | 부록 B. 검토한 스크립트 형식 후보와 고르지 않은 이유 | 형식 후보 심사와 들여쓰기 DSL에 접붙인 것 |
| [appendix-c-critique-changes.md](appendix-c-critique-changes.md) | 부록 C. 비판 검토에서 바뀐 것 | 비판 검토의 지적과 바뀐 설계 |

## 확정된 소유자 결정

D1~D5는 확정이다. [0장](00-conclusion-and-decisions.md)의 표와 같다.

| # | 결정 |
|---|---|
| D1 | 제품 이름은 hbstudio, 크레이트 접두어는 `hbs_`로 둔다. 이름을 바꾸는 작업은 없다. 옛 실행 도구의 이름은 제품 문구, 식별자, 크레이트 이름, 문서에서 사라진다 |
| D2 | 스크립트 형식은 설계자가 정한다. 옛 CSV와의 호환은 실행 형식으로서는 요구가 아니다. 읽기 쉽고 쓰기 쉬운 것이 먼저다. 카드, 폼, 다이어그램은 텍스트에서 파생한 보기다. 옛 CSV 형식은 보기·변환·가져오기·내보내기의 형식이다([ADR 0038](../adr/0038-csv-format-view-convert-import-export.md), 2026-11-24 소유자 지시) |
| D3 | 구현은 Claude 세션 하나가 끝까지 맡는다. 설계와 판단은 Fable 5.2, 구현은 그 세션이 워크플로로 부리는 Opus 5.5 에이전트가 한다. 동시에 빌드하는 worktree는 둘까지다. 검증은 전부 자동이다 |
| D4 | 옛 설계로 진행 중이던 작업은 추가 회차 없이 통과할 때만 병합한다. 옛 설계로 새 작업을 시작하지 않는다 |
| D5 | 모양, 배치, 키, 상호작용은 Zed를 따른다. 새 화면마다 본보기로 삼는 Zed 화면과 달라지는 점을 적는다([10장](10-ui.md)). Rust도 Zed의 방식을 따른다. Apache-2.0 크레이트만 쓰고 GPL 소스는 열지 않는다 |

남은 결정 O1~O9와 권장 기본값은 [0장](00-conclusion-and-decisions.md)의 상태 표와 [15장](15-owner-decisions.md)에 있다. 답이 없으면 권장값으로 진행한다. 0단계를 닫으며 정한 것은 [ADR 0024](../adr/0024-stage-0-closing-decisions.md)에 있다.

- O1: 타입 집합은 기본 다섯(supply, relay, debugger, console, can)으로 간다. 소유자의 장비 목록(모델과 연결 방식)은 4단계의 꾸러미를 자르기 전까지 받는다([ADR 0030](../adr/0030-stage-3-without-devices.md)의 결정 7. 3단계는 장비 없이 가상 환경으로 검증한다).
- O8: 답을 받았다(2026-11-19). 피벗 전 worktree 다섯 곳의 target을 지웠다(ADR 0024).

7단계 뒤의 전체 검토와 범용성 검토에서 정한 것(2026-11-25):

- 전체 검토 FR의 제안 묶음(소유자, 판정 97): 명령줄 편의, 결과 흐름, 작성 편의, 시뮬레이션 세션의 모니터를 넣는다. OS 알림은 미룬다. 팩은 폴더로만 설치하고 zip 설치는 넣지 않는다. 내보내기의 진입점은 명령줄과 결과 화면 둘 다다([ADR 0039](../adr/0039-full-review-owner-bundles.md), [4장](04-packs.md), [16장](16-stages-3-to-7.md)의 OD-7.1).
- 범용성의 정의(소유자)와 멀티 프로필의 판단 D-19~D-28(주도 세션, 판정 99): 보드 종류를 더하고 빼도 같은 테스트가 멀티 프로필에 그대로 적용된다. 프로필 축의 실행(D-28)이 [6.7절](06-script-format.md#67-판정과-실패-처리)의 "실행 바깥의 일"을 바꾼다([ADR 0040](../adr/0040-multi-profile-genericity.md)).
- `host_only` 코드 명령의 시뮬레이션(주도 세션, 판단 D-8): `sim = "host_only"`인 코드 명령은 시뮬레이션 세션에서 돌고 장비 호출은 쌍둥이가 받는다. 16장의 S5-OD-3을 닫는다([ADR 0041](../adr/0041-host-only-code-commands-in-simulation.md)).

## 설계가 바뀌는 방식

- 이 폴더를 고치는 것은 주도 세션뿐이다. 설계를 바꿀 때는 이유를 `docs\adr\`의 결정 기록에 남기고, 같은 변경에서 해당 장의 파일을 고친다.
- 구현 에이전트와 검토 에이전트는 이 폴더를 고치지 않는다. 설계와 맞지 않거나 설계에 없는 것이 필요하면 고치지 않고 보고에 적는다.
- 장과 절의 상호 참조는 해당 파일로 가는 링크다. 장을 나누거나 합치면 링크도 함께 고친다.

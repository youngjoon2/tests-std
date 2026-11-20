# S2-D1 2단계 앞 문서 꾸러미: ADR 0028, 설계와 화면 기준의 개정, 1단계에서 남은 문서
- package: S2-D1 | 단계: 2 | 물결: 계약 앞(문서) | 차선: N(문서)

## 문제

2단계 계약 계획(`D:\hbstudio-wt\coord\packages\S2-C\plan.md`, `S2-CG\plan.md`)과 주도 세션의 답(`S2-C\decisions.md`, `S2-CG\decisions.md`)이 확정되었다. 그 답 가운데 설계의 글을 바꾸는 것(팩 신뢰의 2단계 읽기, 6.9절 문구, `[identify]` 읽기의 때, 설계 12장의 2단계 표, 14장 예제), 화면 기준의 새 낱말, 접점 등록부의 새 계약 번호와 규칙이 아직 문서에 없다. 계약 꾸러미는 이 문서를 읽고 쓴다. 1단계 끝의 수정 꾸러미(S1-F3, S1-14b, S1-D3)가 청한 계약 문서의 문장도 남아 있다.

## 목표

- 결정 기록 ADR 0028(2단계 계약의 결정)이 있다(상태 "제안": 주도 세션이 받아들이며 "승인"으로 바꾼다).
- 아래 "고칠 것"의 문서가 결정과 같은 것을 말한다. 코드, 시험, fixture, 도구, 정책은 바뀌지 않는다.

## 필독

- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md`와 `S2-CG\decisions.md` 전체. 두 계획(`plan.md`)에서 그 결정이 가리키는 절(N 10절의 OD 표와 11절 "Follow-ups for the lead", G 11절과 12절).
- `D:\hbstudio-wt\coord\packages\S1-C\decisions.md` 19~21절, `S1-R\decisions.md`, 그리고 S1-F3, S1-14b, S1-D3의 `report.md`의 "리드에게 요청".
- `docs\adr\README.md`(결정 기록의 형식), ADR 0024~0027, `docs\process\lead.md` 14절.
- `AGENTS.md` 2절, `docs\spec\ux.md` 3절.

## 고칠 것

**A. 결정 기록과 설계** (새 `docs\adr\0028-stage-2-contract-decisions.md`, `docs\adr\README.md`, `docs\design\04-packs.md`, `06-script-format.md`, `07-engine.md`, `11-modules.md`, `12-migration.md`, `14-example.md`, `docs\process\workflow.md`)

1. ADR 0028: S2-C 결정 2절과 4절, S2-CG 결정 2절이 정한 것과 그 이유. 팩 신뢰의 2단계 읽기(코드 없는 팩만, 상태를 보임, 코드 있는 팩은 레지스트리 문제), 6.9절 문구 "쓸 수 있는 팩 가운데", 묶음과 기록 핵심에 뒤 묶음이 선택 멤버를 더하는 규칙(N OD-9), 값의 철자 `as`(N OD-6, ADR 0027 C4를 고친다), 사용자 팩 자리의 단계적 전달(N OD-62), `[identify]` 읽기의 때(N OD-67, 설계 7장을 좁힌다), 계약 번호 48·49·50, 설계 14장과 12장의 개정. 상태 "제안", README 색인에 한 줄.
2. 설계 4장(팩 신뢰의 2단계 읽기, 사용자 팩 자리), 6.9절(문구), 7장(`[identify]` 읽기의 때), 12장(2단계 표: N 계획 7.2절과 G 계획 10.2절의 꾸러미, G OD-1의 꾸러미들, 물결 안의 차례, 계약 48~50), 14장(N OD-2 `[role.bus]`, OD-63 `console`과 `can`의 안전 동사, OD-68 `[var]`의 양 꼴). 각 개정은 ADR 0028을 가리킨다.
3. 설계 11장 50행 근처의 "꾸러미마다 검토 에이전트가 확인한다"와 `docs\process\workflow.md` 23행 근처를 ADR 0026(별도 검토는 안전·프로토콜 크레이트에만, 수정 뒤 재검토 없음)에 맞춘다.

**B. 화면 기준, 요구, 접점 등록부** (`docs\spec\ux.md`, `glossary.md`, `requirements.md`, `docs\architecture\interfaces.md`)

4. `ux.md` 3절에 S2-CG 결정 3절의 낱말(`허용 안 됨`, 축 "진단"의 `문제`/`경고`/`힌트`, `풀리지 않음`)과 근거. 메시지 `찾는 중`, `저장된 내용 기준`, `태그를 읽지 못함`은 상태 낱말이 아니라 메시지로 적힌 곳에. 용어집에 같은 낱말.
5. `ux.md`의 나머지(S2-CG 계획 12절 2와 결정이 답한 것): 9절 구문 색 토큰 여섯(G OD-4), 2.1·2.1.1절의 차이(G OD-12, 20, 21, 23, 27, 창 닫기, 복원), 2.1.2절(파일 찾기 규칙과 결과 상한), 4·4.1절(완성, 진단, outline의 [출발점]과 낡은 표시), 4.7절, 10절(정해진 칸을 닫음: 구문 색, 기본 줄바꿈 LF, 창 닫기 확인, 열린 탭, 상태 항목의 자리, 메뉴), 11절(둘째 창, 깨진 파일 단추, 디스크에서 바뀜 띠, G OD-42의 읽기), 1절(패널 `개요`와 상태 항목 셋).
6. `requirements.md` 4장: 활성 문서의 상태 표시줄 항목의 ACC 행(2단계 물결 2의 조립)과 그 대응 표 행.
7. `interfaces.md`: 3.3절에 계약 48, 49, 50의 행(상태 "계획"), 5절에 N OD-9의 규칙, 3.2절 70행과 3.3절 88행 근처의 미래형.

**C. 1단계에서 남은 계약 문서의 문장** (`docs\interfaces\hbs_sim.md`, `hbs_cli.md`, `hbs_record.md`, `hbs_bench.md`, `hbs_catalog.md`, `fixtures\README.md`)

8. `hbs_sim.md`: S1-F3 보고의 "리드에게 요청" 1(2, 6.3, 8, 9, 10, 16절: `TooManyActivations`와 활성화 상한), S1-14b의 세 문장(22, 24, 25절)이 아직 없으면.
9. `hbs_cli.md`: S1-F3의 요청 2~6(5절 `sim_reply` 행, 6.1절과 18절 14의 abort 결과 보고, 6.5절과 11.2절의 `Closed` 거절, 8.5절의 네 행, 11.2절 `device.safe`는 채널마다 정확히 한 번), 6.5절의 없는 절 "11.3" 인용(11.2로), 16절의 낡은 `sim_lost` 문장과 17절에 `sim_lost`의 차례 근거 한 줄(S1-C 결정 20절).
10. `hbs_record.md` 5.4절: `Closed` 거절의 끝 이유를 기다리는 규칙(S1-F3 요청 3).
11. `hbs_bench.md`, `hbs_catalog.md`: S1-6(a~h)과 S1-5(1~15)의 읽기를 그 동작을 말하는 곳에(S1-C 결정 18절이 확인했다. 두 꾸러미의 `report.md`).
12. `fixtures\README.md` 규칙 6: 문서용 주소와 눈에 띄는 가짜 식별자(`EXAMPLE0001`)만 나온다는 글로(S1-R private-3).

## 범위 밖

- `docs\spec\zed-reference.md`(꾸러미 S2-Z1이 고친다). 다른 계약 문서. 결정 기록 0001~0027의 본문. `AGENTS.md`, `CLAUDE.md`, `docs\process\lead.md`. 코드와 시험과 fixture, 도구와 정책.
- 결정 파일에 없는 새 결정. 문서끼리 다른데 결정이 없으면 고치지 말고 보고한다.

## 수용 기준

1. "고칠 것" 1~12마다 고친 곳(파일과 절)과 근거(결정 파일의 절, 계획의 절, 꾸러미 보고의 항목)를 보고서에 적는다. 고치지 않은 항목은 이유를 적는다.
2. 바꾼 문서의 상대 링크와 절 번호 인용이 모두 있는 곳을 가리킨다.
3. 고정 어휘(`ux.md` 3절) 밖의 상태 낱말을 새로 쓰지 않는다(4의 낱말은 그 표에 들어간 뒤에만 쓴다).
4. 핵심 gate가 통과한다. `ux.md`를 읽는 크레이트의 시험도 gate가 골라 돌린다.

## 추측 금지

- 결정과 계획에 없는 동작, 낱말, 키를 지어내지 않는다. Zed의 사실은 참고서에만 있다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-D1\report.md. 여러 에이전트가 A, B, C로 나눠 하고 행을 닫는 에이전트가 핵심 gate와 커밋과 보고를 한다. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

# AIC-W `hbs_wire::operate`의 코덱 (AI 조작 통로, 물결 1, N)

## 문제

소유자 요구(2026-11-27): AI 에이전트가 앱의 주요 동작을 사람의 명령과 같은 길로 조작한다. 계약 꾸러미 AIC-C가 계약 59(`docs/interfaces/hbs_control_mcp.md`), ADR 0045, 손 기준 `fixtures/s10/control/`, 골격을 병합했다. `hbs_wire::operate`의 표(동작 서른다섯), 상수, 철자는 진짜이고 코덱은 골격(`NotInThisStage`)이다.

## 목표

`hbs_wire::operate`의 코덱 본문을 쓴다. 내용은 `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 「AIC-W」 절이다.

## 판단 (주도 세션)

1. 규범은 손 기준 `fixtures/s10/control/*.operate`, `ticket.json`과 계약 59의 6·7절이다. 코덱이 뱉은 바이트로 기준을 고치지 않는다. 손 기준이 계약과 어긋나 보이면 고치지 말고 보고한다.
2. 동작의 표(`Operation`의 갈래와 인자 타입, `OPERATIONS`, `OutcomeKind`)는 바꾸지 않는다(plan.md의 「앞 물결이 기대는 표면」). 바꿔야 하면 막고 보고한다.
3. 결과의 사실에 장비의 주소·신원을 싣는 길이 없어야 한다(계약 59의 7절의 가림, `bench_discover`).
4. 모르는 값은 0, `false`, 빈 글로 쓰지 않는다(`AGENTS.md` 2절의 6).
5. 다른 크레이트(`hbs_control_mcp`, `hbs_assist`)는 이 꾸러미가 고치지 않는다. 그쪽의 골격이 코덱의 서명 변경으로 깨지면 서명을 바꾸지 않는 쪽으로 푼다. 풀 수 없으면 보고한다.

## 필독

- `AGENTS.md`(Rev 18)
- `docs/adr/0045-ai-agent-operates-the-app.md`
- `docs/interfaces/hbs_control_mcp.md` 전부(특히 3·5·6·7·9·10·11절)
- `docs/interfaces/hbs_wire.md`의 「AI 조작」 절과 묶음의 공통 규칙(멤버 차례, 겹친 키, 모르는 멤버, 줄 한도)
- `fixtures/README.md`의 「AI 조작의 폴더」
- `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 머리, 「앞 물결이 기대는 표면」, 「겹침의 차례」, 「AIC-W」

## 범위

`scope.txt`의 경로다. 같은 물결의 AIC-S(G 차선, 설정 11)와 겹치지 않는다.

## 수용 기준

plan.md 「AIC-W」의 수용 기준 1~7이다. 덧붙여:

8. 새 시험마다 그것이 잡을 변이 하나를 보고에 적는다.
9. `docs/interfaces/hbs_control_mcp.md`에서 이 꾸러미가 쓴 자리의 「시험」 줄과 상태 줄을 맞춘다.

## 추측 금지

- 손 기준에 없는 동작의 결과 바이트(멤버 차례, 낱말)는 계약 59의 3절 "결과" 칸과 7절에서만 읽는다. 거기에도 없으면 짓지 말고 보고한다.
- `wire-fields.txt`, `wire-keys.txt`에 이름이 없어 막히면 정책을 고치지 말고 보고한다(주도 세션이 조정한다).

## 보고

`D:\hbstudio-wt\coord\packages\AIC-W\report.md`

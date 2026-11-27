# AIC-V 조작 카드의 뷰와 낱말 (AI 조작 통로, 물결 2, G)

## 문제

소유자 요구(2026-11-27)와 답: AI의 조작은 바꾸거나 실행할 때만 사람이 승인한다. 계약 59(`docs/interfaces/hbs_control_mcp.md`)의 4.1절은 받은 조작마다 대화에 **조작 카드**를 두고, 카드의 낱말을 상태 축과 승인 축 둘로 정했다(`ux.md` 3절 「AI 조작의 낱말」). 모델 스냅샷(`hbs_assist::operate::OperateSnapshot`)의 공개 필드는 계약 꾸러미가 정했다. 대화 패널에는 아직 카드가 없다.

## 목표

대화 패널에 조작 카드와 그 둘레(머리 아래 줄, 늘 허용 목록)를 그리고, 낱말을 `StatusWord`와 `ux.md` 3절의 표에 넣는다. 내용은 `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 「AIC-V」 절이다.

## 판단 (주도 세션)

1. 뷰는 스냅샷으로만 그린다. 스냅샷은 시험이 손으로 짓는다. 모델의 공개 필드와 갈래(`OperateSnapshot`, `OperationCard`, `CardState`, `CardWait`, `OperateEvent`, `OperateError`)는 바꾸지 않는다(plan.md 「앞 물결이 기대는 표면」). 더해야 하면 막고 보고한다.
2. 답 단추 셋은 `허용 기다림`인 카드에만 있다. 사람의 창을 기다리는 카드(무장 확인, 벤치 실행 확인, 실행 전 확인, 마법사)에는 단추가 없다: 그 답은 그 창에서 사람이 한다.
3. 카드 기록은 가상화한다(`AGENTS.md` 11절). render 안에서 카드 수에 비례하는 일을 하지 않는다.
4. 뷰는 `ConversationAction`의 갈래만 낸다. 모델에 잇는 것은 조립(AIC-P)이다.
5. 낱말은 고정 어휘다(`AGENTS.md` 2절). `ux.md` 3절의 「AI 조작의 낱말」 블록을 두 표로 옮기는 것은 `StatusWord`를 고치는 같은 변경에서 한다.

## 필독

- `AGENTS.md`(Rev 18)
- `docs/adr/0045-ai-agent-operates-the-app.md`
- `docs/interfaces/hbs_control_mcp.md`의 4·5·9절
- `docs/interfaces/hbs_assist.md`의 「AI 조작」, 「상태의 낱말」, 「카드의 글」
- `docs/interfaces/hbs_view_conversation.md`의 「AI 조작」 절
- `docs/spec/ux.md` 3절(상태 낱말 표와 「AI 조작의 낱말」), 8.1절(키, 카드, 늘 허용 목록)
- `docs/interfaces/hbs_schema.md`의 `StatusWord`
- `fixtures/s10/control/*.operate`의 `! card` 줄
- `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 머리, 「앞 물결이 기대는 표면」, 「겹침의 차례」, 「AIC-V」

## 범위

`scope.txt`의 경로다. 같은 물결의 AIC-M(N 차선, 서버와 파이프)과 겹치지 않는다. `ux.md`는 3절만 고친다.

## 수용 기준

plan.md 「AIC-V」의 수용 기준 1~6이다. 덧붙여:

7. 새 시험마다 그것이 잡을 변이 하나를 보고에 적는다.
8. 화면의 모양은 창 없는 시험으로 닫히는 데까지 닫고, 눈으로 볼 것은 "소유자 확인 필요"로 보고에 적는다.

## 추측 금지

- 카드의 글(동작의 제목, 인자의 줄)은 `hbs_assist.md`의 「카드의 글」과 계약 59의 3절에서만 읽는다. 없으면 짓지 말고 보고한다.
- 새 상태 낱말이 필요하면 짓지 말고 "리드에게 요청"에 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-V\report.md`

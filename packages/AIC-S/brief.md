# AIC-S 설정 11 "AI 조작을 승인 없이 진행" (AI 조작 통로, 물결 1, G)

## 문제

소유자 요구(2026-11-27)와 답: AI의 조작은 바꾸거나 실행할 때만 사람이 승인하고, 설정으로 사용자가 승인 없이 진행하게 할 수 있어야 한다. 계약 꾸러미 AIC-C가 그 설정을 `quality-rules.md` 2장의 11(`agent_operations_without_approval`)로 정했다(ADR 0045, 계약 59의 4.2절). 설정 파일 모델과 설정 창에는 아직 없다.

## 목표

설정 11을 설정 모델과 설정 창에 넣고, 설정 창의 입력 검사를 조작이 부를 공개 함수로 나눈다. 내용은 `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 「AIC-S」 절이다.

## 판단 (주도 세션)

1. 빈 값, 잘못된 값, 읽지 못한 파일, 폴더를 모름은 모두 꺼짐이다. 켜짐으로 짐작하지 않는다. 잘못된 값의 원문과 이유는 보인다(ST-6의 모양 설정과 같은 보이기).
2. 설명 글은 설정 11이 건너뛰지 않는 것을 말한다: AI가 시작하는 벤치 실행마다의 사람 확인(무장 대화상자나 벤치 실행 확인), 변경 검토의 수락과 실행 전 확인, 새 프로젝트 마법사의 사람 몫(계약 59의 4.2절, ADR 0045 B의 12).
3. 나누는 입력 검사는 모양 설정 넷만 받는다. 설정 11과 에이전트 경로는 그 함수가 받지 않는다(사람만, 계약 59의 3.6절).
4. `crates/hbstudio/tests/**`는 설정의 수나 행을 세는 시험을 맞출 때만 고친다. `crates/hbstudio/src/**`를 고쳐야 하면 멈추고 보고한다(조립은 AIC-P의 몫이다).

## 필독

- `AGENTS.md`(Rev 18)
- `docs/adr/0045-ai-agent-operates-the-app.md`
- `docs/interfaces/hbs_control_mcp.md`의 3.2절(`set_setting`), 3.6절, 4.2절
- `docs/architecture/quality-rules.md` 2장
- `docs/spec/ux.md` 11절, 3절의 「AI 조작의 낱말」(승인 축의 `승인 없이 진행`)
- `docs/interfaces/hbs_workspace.md`, `docs/interfaces/hbs_view_settings.md`의 설정과 「AI 조작」 절
- `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 머리, 「앞 물결이 기대는 표면」, 「겹침의 차례」, 「가용성 판단의 자리」의 `set_setting` 행, 「AIC-S」

## 범위

`scope.txt`의 경로다. 같은 물결의 AIC-W(N 차선, `hbs_wire::operate`)와 겹치지 않는다. `ux.md`는 11절만 고친다(3절은 AIC-V).

## 수용 기준

plan.md 「AIC-S」의 수용 기준 1~6이다. 덧붙여:

7. 새 시험마다 그것이 잡을 변이 하나를 보고에 적는다.
8. 화면의 모양(토글, 아이콘)은 창 없는 시험으로 닫히는 데까지 닫고, 눈으로 볼 것은 "소유자 확인 필요"로 보고에 적는다.

## 추측 금지

- 설정 창의 범주와 차례는 `ux.md` 11절과 `hbs_view_settings.md`에서만 읽는다.
- 새 상태 낱말이 필요하면 짓지 말고 "리드에게 요청"에 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-S\report.md`

# AIC-R 기록과 실행에 시작한 쪽 (AI 조작 통로, 물결 3, G)

## 문제

소유자 요구(2026-11-27): AI 에이전트가 실행을 시작할 수 있다. 계약 59의 8절과 ADR 0045는 AI가 시작한 실행을 기록과 화면에서 사람이 시작한 실행과 가를 수 있게 했다: 기록 머리의 `started_by`(AI가 시작했을 때만, 기록 판은 그대로), 제어 시작 줄의 `requested_by`, 실행 선택과 결과 보기의 그 행. `hbs_record::started_by`의 타입은 계약 꾸러미가 넣었고, 머리와 시작 줄과 모델에는 아직 없다.

## 목표

시작한 쪽을 엔진의 시작 줄에서 기록 머리까지, 모델의 실행 선택에서 결과 보기와 이력까지 잇는다. 결과 보기의 내보내기 판단을 기록 하나를 받는 함수로 나눈다. 내용은 `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 「AIC-R」 절이다.

## 판단 (주도 세션)

1. 멤버는 AI가 시작했을 때만 있다. 사람의 시작과 명령줄 `hbs run`의 기록 머리와 시작 줄은 지금 바이트 그대로다(기존 손 대화록과 기준 기록의 시험이 그대로 통과한다). 기록 판을 올리지 않는다.
2. **fixture 모듈의 예외**(판정 파일 「AIC-C」의 수정 회차 요청 1). `crates/hbs_record/src/fixtures/**`와 `crates/hbs_runs/src/fixtures/**`에서 할 수 있는 것은 새 선택 필드를 `None`으로 더하는 것뿐이다. 값, 차례, 다른 필드는 바꾸지 않는다. `fixtures/README.md` 규칙 3의 이 꾸러미만의 예외다. 보고에 고친 자리를 모두 적는다.
3. 결과 보기와 이력의 행은 멤버가 있을 때만 그린다. 승인의 낱말은 `hbs_schema`의 `StatusWord`(AIC-V가 넣은 승인 축)를 쓴다. 새 낱말을 짓지 않는다.
4. 내보내기의 바이트는 그대로다. 나눈 내보내기 판단은 결과 보기의 단추와 같은 이유를 준다.
5. 모르는 철자는 원문(`Unrecognized`)으로 남기고, 판 1~3의 머리에 멤버가 있으면 `Misplaced`다. 짐작하지 않는다.

## 필독

- `AGENTS.md`(Rev 18)
- `docs/adr/0045-ai-agent-operates-the-app.md`
- `docs/interfaces/hbs_control_mcp.md`의 8·9·10절
- `docs/interfaces/hbs_record.md`, `hbs_wire.md`, `hbs_engine_client.md`, `hbs_cli.md`, `hbs_runs.md`, `hbs_view_results.md`의 「AI 조작」 절과 그 자리의 머리·시작 줄 규칙
- `fixtures/README.md`(규칙 3과 「AI 조작의 폴더」), `fixtures/s10/control/agent-start.transcript`, `agent-started.run.jsonl`
- `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 머리, 「앞 물결이 기대는 표면」, 「겹침의 차례」, 「가용성 판단의 자리」의 `export_record` 행, 「AIC-R」
- `D:\hbstudio-wt\coord\packages\AIC-V\report.md`(승인 축의 `StatusWord`)

## 범위

`scope.txt`의 경로다. 같은 물결의 다른 꾸러미는 없다(AIC-A는 이 꾸러미 뒤에 G 차선에서 돈다).

## 수용 기준

plan.md 「AIC-R」의 수용 기준 1~7이다. 덧붙여:

8. 새 시험마다 그것이 잡을 변이 하나를 보고에 적는다.
9. 판단 2의 fixture 모듈에서 고친 자리마다, 새 필드가 `None`이고 그 밖의 바이트가 그대로임을 보고에 적는다.

## 추측 금지

- 결과 보기 행의 글은 `hbs_view_results.md`의 「AI 조작」과 `ux.md`에서만 읽는다. 없으면 짓지 말고 보고한다.
- 기록을 읽는 다른 도구(`hbs export`, `hbs show` 같은 명령줄)가 멤버를 어떻게 보일지 계약에 없으면 바꾸지 말고 보고한다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-R\report.md`

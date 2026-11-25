# FX-PORT 포트 상실이 끊은 판정 줄 (계약 변경)

## 문제

FX-ENG5가 정지 밖의 끝이 끊은 판정 줄을 `not_evaluated(<끝>)`로 쓰게 했다. 포트 상실만은 예외로 남겼다(`walk::leave_all`의 `PortLost` 예외). 그것을 쓰면 1·2단계 기준 기록과 그것을 견주는 시험이 바뀌어, 그 꾸러미의 범위 밖이었기 때문이다(`packages/FX-ENG5/report-r1.md`의 요청 1, 판정 「FX-ENG5의 요청에 대한 판정」 1).

그래서 포트 상실로 끝난 실행의 끊긴 판정 줄은 기록에서 사라진다. 정직성 규칙 2·6(없는 것은 없다고 보인다)에 어긋난다.

## 판단 (주도 세션, 이 꾸러미가 계약 변경 꾸러미다)

1. 엔진의 `PortLost` 예외를 지운다. 포트 상실이 끊은 판정 줄도 `not_evaluated(port_lost)`로 쓴다. 앞선 실패나 오류가 있으면 그 이유를 따른다(FX-ENG2와 같다).
2. 접기가 판 3에서 `fault port_lost` 뒤에 그 줄의 자리를 준다. 판 1·2에서는 `Misplaced`다. 판 1·2의 포트 상실 기록이 끊긴 줄 없이 지금처럼 접힌다는 것을 시험이 지킨다.
3. 엔진이 지금 쓰는 기록은 판 3이다. 그래서 포트 상실 실행을 기준 기록과 견주는 시험은 판 3 기준과 견준다.
   - 판 3 기준은 새 파일로 손으로 쓴다.
   - 1단계 판 1 기준(`fixtures/s1/runs/sim_lost.run.jsonl`)은 그대로 두고, 그것을 머리만 바꿔 견주던 시험은 새 판 3 기준과 견준다.
   - 2단계 기준(`fixtures/s2/runs/a_sim_lost.run.jsonl`, `stream_faults.run.jsonl`)도 같은 규칙이다. 판 1·2 기록을 접는 시험은 옛 파일로 남는다.
4. 속성 시험 모형(`hbs_record/tests/properties`)이 포트 상실 뒤의 미평가 줄을 다루게 넓힌다. FX-ENG5가 본 반례(포트 상실 뒤 준비의 미평가 줄이 준비 실패를 세우지 않음)를 접기 규칙으로 정한다.

## 필독

- `AGENTS.md`(12절: 기준 파일은 손으로, 시험 대상 코드가 뱉은 바이트를 기준으로 삼지 않는다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `packages/FX-ENG5/report-r1.md`(설계 결정의 "포트 상실 제외", 요청 1), `packages/FX-ENG4/report-r1.md`(포트 상실의 `not_run`)
- `docs/interfaces/hbs_engine.md`(17.12.3), `hbs_record.md`(기록 판 3, 「끝이 끊은 판정 줄과 뒤의 끝」), `hbs_wire.md`(8.5)

## 범위

- 범위 파일의 경로다.
- 같은 때 G 차선이 화면을 고친다. 이 꾸러미는 N 차선이고 gpui 크레이트를 짓지 않는다.
- 뒤의 FX-D26이 같은 크레이트를 고친다. 이 꾸러미가 먼저 병합된다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 시뮬레이터 포트 상실과 세션 연결 상실로 본문을 끊은 실행에서, 끊긴 판정 줄이 `not_evaluated(port_lost)`로 남고 접힌다.
2. 판 1·2의 포트 상실 기준 기록이 지금처럼 접힌다.
3. 바꾼 기준 시험과 새 판 3 기준 파일의 목록이 보고에 있다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-PORT\report.md`

# S7-STOP3: 디버그가 아닌 실행의 두 번째 Stop

## 문제

설계 7장 76행: "「안전 상태로」, 두 번째 Stop: 지금 호출을 취소하고(중단 불가 동작은 유예까지) 정리를 건너뛴다. 안전 순서는 건너뛰지 않는다. 무장이 풀린다." `docs/spec/ux.md` 7절 [요구]: "정지는 언제나 정리를 거친다. "안전 상태로"와 두 번째 Stop은 정리를 건너뛰고 안전 순서로 간다." 둘 다 실행의 종류를 가리지 않는다. 엔진은 `run.stop`을 여러 번 받는다(`hbs_cli`의 엔진 제어, `hbs_engine`의 정지 횟수).

S7-STOP2(main `99e2ec5`, 판정 93)가 디버그 실행의 두 번째 Stop을 고쳤다. 디버그가 아닌 실행에서는 아직 닿지 않는다: 모델의 `stop()`(`crates/hbs_runs/src/control.rs`)이 `정지 요청됨`에서 `StopAlreadyRequested`로 거부하고, 실행 패널(`crates/hbs_view_run/src/panel.rs` 170행 근처)도 그 상태에서 Stop을 끈다.

실패 방식: 디버그가 아닌 실행에서 Stop을 누르고 엔진이 받아들여 정리 중일 때(`정지 요청됨`) Stop을 다시 누를 수 없다. 기대: 두 번째 Stop이 엔진에 한 번 가고, 엔진은 정리를 건너뛰고 안전 순서로 간다. 첫 정지의 응답 전에는 보내지 않는다. 두 번째가 받아들여진 뒤에는 다시 보내지 않는다.

## 목표

- 디버그가 아닌 실행에서도 디버그 실행과 같은 정지 규칙(S7-STOP2가 계약 36에 적은 규칙)이 선다.
- 실행 패널의 Stop 단추가 그 규칙대로 켜지고 꺼진다. 꺼질 때는 이유가 보인다(ux 3절).
- 계약 36(`docs/interfaces/hbs_runs.md`)의 "같은 요청을 두 번 보내지 않는다" 글이 두 번째 정지와 함께 맞게 읽힌다. `hbs_view_run.md`도 맞춘다.

## 필독

- `AGENTS.md`, 이 폴더의 `scope.txt`
- 설계 7장 76행 근처, `docs/spec/ux.md` 7절, `docs/interfaces/hbs_runs.md`, `docs/interfaces/hbs_view_run.md`
- `D:\hbstudio-wt\coord\packages\S7-STOP2\report.md`(디버그 실행의 규칙과 시험), 판정 `D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 93절

## 범위 밖

- 엔진의 정리 건너뛰기 동작 자체, 디버그 실행의 규칙(S7-STOP2가 정했다).

## 수용 기준

1. 재생 짝(또는 실제 자식 엔진)을 상대로 한 시험: 디버그가 아닌 실행에서 Stop → 엔진의 승인 → Stop을 다시 요청하면 엔진이 그 줄을 받는다. 지금의 거부 규칙으로 되돌리면 실패한다.
2. 첫 Stop의 응답 전 Stop은 보내지 않고, 두 번째가 받아들여진 뒤의 Stop도 보내지 않는다(시험).
3. 창 없는 시험: 실행 패널의 Stop 단추가 `정지 요청됨`에서 켜져 있고 누르면 두 번째 정지가 간다. 두 번째가 받아들여진 뒤에는 이유와 함께 꺼진다. 두 언어로 본다.
4. 계약 36과 `hbs_view_run.md`의 글이 위 규칙과 맞는다.
5. 핵심 gate가 통과한다.

## 보고

`D:\hbstudio-wt\coord\packages\S7-STOP3\report.md`(AGENTS.md 8절의 꼴). 조율 폴더에 쓰지 못하면 마지막 메시지에 보고 본문 전체를 둔다.

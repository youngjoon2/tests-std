# S7-STOP2: 디버그 실행의 두 번째 Stop

## 문제

`docs/spec/ux.md` 7절 [요구]: "정지는 언제나 정리를 거친다. "안전 상태로"와 두 번째 Stop은 정리를 건너뛰고 안전 순서로 간다." `docs/interfaces/hbs_debug.md`(18, 343, 361, 399행)도 같다: `stop-requested` 상태의 Stop은 `stop-skipping-cleanup` 요청이다.

7단계 수정 회차의 D-F4(판정 91, 커밋 `da58762`)가 `crates/hbs_runs/src/control.rs`의 디버그 조작 요청에서 "정지를 보냈거나 엔진이 정지를 받아들인 뒤의 디버그 조작"을 모두 `StopAlreadyRequested`로 거부하게 했다(지금 246~248행 근처). 그 전(`499ca9d`)에는 정지 응답을 기다리는 동안만 거부했다.

실패 방식: 디버그 실행에서 Stop을 한 번 누르고 엔진이 받아들여(디버그 상태 `stop-requested`) 정리 중일 때 Stop을 다시 누르면, 요청이 엔진에 가지 않고 「정지가 이미 요청됨」만 보인다. 기대: 그 두 번째 Stop은 엔진에 가고 엔진은 정리를 건너뛰고 안전 순서로 간다. `hbs_runs` 안의 시험 `unavailable_and_new_states_keep_their_reasons_and_second_stop_remains_available`는 보기의 대응만 보고 제어 경로를 지나지 않아서 이것을 잡지 못한다.

D-F4가 고친 것은 그대로 지켜야 한다: 정지 응답을 기다리는 동안과 정지가 받아들여진 뒤의 다른 디버그 조작(계속, step, 중단점 바꾸기)은 `StopAlreadyRequested`로 거부된다(「진행 중인 실행 없음」이 아니다).

## 목표

- 정지가 받아들여진 뒤의 두 번째 Stop은 엔진에 한 번 간다. 첫 정지의 응답을 기다리는 동안에는 보내지 않는다(같은 정지를 두 번 보내지 않는다).
- 다른 디버그 조작의 거부는 D-F4대로다.
- 계약 36(`docs/interfaces/hbs_runs.md`)이 이 규칙을 적는다.

## 필독

- `AGENTS.md`, 이 폴더의 `scope.txt`
- `docs/spec/ux.md` 7절, `docs/interfaces/hbs_debug.md`의 위 행들, `docs/interfaces/hbs_runs.md`
- `D:\hbstudio-wt\coord\packages\S47-X\review-7-D.md`의 F4, `fix-7.md`, 판정 `D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 91절

## 범위 밖

- 엔진(`hbs_engine`)의 정리 건너뛰기 동작, 화면(`hbs_view_run`), 조립(`hbstudio`). 다른 꾸러미(S7-LANG2)가 화면 쪽을 고치는 중이다.

## 수용 기준

1. 각본 엔진(또는 실제 자식 엔진)을 상대로 한 `hbs_runs` 시험: 디버그 실행에서 Stop → 엔진의 정지 승인과 `stop-requested` → Stop을 다시 요청하면 엔진이 그 요청을 받는다. 지금의 거부 규칙으로 되돌리면 실패한다.
2. 같은 시험 또는 다른 시험: 첫 Stop의 응답 전에 Stop을 다시 요청하면 보내지 않고 `StopAlreadyRequested`다. 정지가 받아들여진 뒤의 계속·step·중단점 바꾸기는 `StopAlreadyRequested`다.
3. 계약 36의 글이 위 규칙과 맞는다.
4. 핵심 gate가 통과한다.

## 보고

`D:\hbstudio-wt\coord\packages\S7-STOP2\report.md`(AGENTS.md 8절의 꼴). 조율 폴더에 쓰지 못하면 마지막 메시지에 보고 본문 전체를 둔다.

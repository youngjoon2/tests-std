# ENG-LATE 보고
- rev: 24 | package: ENG-LATE | status: done
- branch: pkg/ENG-LATE | commit: 96f4b4e36b9ab72193e2b364dde524a120157228 | gate: PASS

> 주도 세션이 옮김(요약).

## 변경 요약
- **엔진 `ladder.rs`.**
  - 늦음은 시각으로 정한다: 답의 `now`가 기한 이상이면 늦은 결과다.
  - 기한에는 지금처럼 `unknown`으로 닫는다. 그 뒤 새 단계 `Phase::Late { owed }`가 빚진 답 하나를 기다린다.
  - 늦은 답마다 `connection` 줄을 쓴다: `restarted_late`, `restart_failed_late`, `ended_late`, `end_failed_late`.
  - 늦게 성공한 재시작에는 신선함 무효화와 해제만 하고 `EndAdapter`로 닫는다. 저장 계획, safe, 읽기는 없다. 끝 상태와 무장은 그대로다.
- **기록.** 판 5에 철자 넷을 더했다. 판 1~4에서는 `Misplaced`다.
- **링크.** `finish`는 진행 중인 재시작을 한도 안에서 기다리고, 그 재시작이 연 어댑터를 끝낸다.
- **CLI·화면.** 늦은 줄은 장비 `Unknown`과 근거 detail로 보인다. `StatusWord`에 넷, `ux.md` 3절에 고정 문구 넷을 더했다.
- **testkit.** `hold_later_connections`, `wait_later_connections`.
- **fixture.** `v5.lines` n 11~14.
- **계약.** `hbs_engine.md` 17.9.1, `hbs_record.md`, `hbs_wire.md`, `hbs_cli.md`, `hbs_link.md`, `hbs_testkit.md`, `safety-gate.md` G5.

## 수용 기준별 근거
- **늦은 실패가 세션을 끝내지 않는다.** 실제 `hbs.exe`와 루프백 상대로 결정적으로 본다(`a_late_restart_failure_is_recorded_shown_and_the_bench_stays_open`). 옛 동작으로 되돌리는 변이에서 떨어진다.
- **늦게 열린 어댑터는 쓰지 않고 닫는다.** 엔진 시험 하나, 링크 시험 둘.
- **포기한 사다리를 성공으로 바꾸지 않는다.** 끝 상태는 `unknown` 하나이고 무장은 없다. 늦은 종료 뒤에는 재시작이 없다.
- **결정성과 빚진 답.** `an_answer_at_its_deadline_is_late_whichever_the_host_passes_first`, `a_late_lane_takes_only_the_answer_it_owes`.

## 남은 것
- 프로세스 수준의 늦은 성공은 만들지 못했다. 엔진 시험과 링크 시험이 이 길을 나눠 본다.
- 엔진은 빚진 답을 한도 없이 기다린다. 호스트가 결함으로 답을 주지 않으면 그 실행은 「안전화 중」에 머문다.
- 오류 길의 `finish`는 최대 (1 + 2 × (1 + n)) × 10 s 기다린다.

## 리드에게 요청
1. 판 5에 철자 넷을 더한 것을 받아 달라.
2. 늦게 열린 어댑터를 「닫기만, 안전화 없음」으로 정한 결정을 판정해 달라.
3. `ux.md`의 새 문구 넷을 받아 달라.

## 안전 검토가 볼 곳
- `ladder.rs`: `Phase::Late`/`Closing`, `advance_safety`의 기한 갈래, `adapter_ended`, `restarted`, `connection_failed`, `late_line`
- `hbs_link/src/host.rs`의 `finish`, `restart.rs`의 `bound`
- `hbs_cli/src/bench/observation.rs`
- `hbs_engine.md` 17.9.1

REPORT ENG-LATE 96f4b4e36b9ab72193e2b364dde524a120157228 gate=PASS
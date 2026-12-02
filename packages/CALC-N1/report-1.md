# CALC-N1 보고
- rev: 23 | package: CALC-N1 | status: done
- branch: pkg/CALC-N1 | commit: 1b20bc559fc3479324d992d3cfcf40852f2ad656 | gate: PASS

> 주도 세션이 옮김(요약).

## 변경 요약
코드 명령 계약을 셋으로 넓혔다(ADR 0059): 출력 타입, 따르는 차원, 출처 `computed`. 98개 파일이다.
- **hbs_schema.** `Origin::Computed`는 사다리 밖이다(`rank() -> Option`, `at_most`). `ValueType`에 `AnyQuantity`, `Like`, `LikeUnit`을 더했다.
- **hbs_bench·hbs_catalog·hbs_files.**
  - 출력의 `type`/`like`/`like_unit`, `command_vectors`
  - 지적 `like-unknown`, `computed-mixed`, `computed-reaches-device`
- **hbs_plan.** 따르는 차원을 정적으로 푼다(`dimension-mismatch`).
- **hbs_engine.**
  - 계산 명령의 콜백은 거부한다.
  - `from`/`computed_from`을 인자 차례로 싣는다.
  - 근원이 약하면 판정 불가다.
  - 실패한 계산은 `node_error`다.
- **hbs_wire.**
  - 묶음 D에 `Finished.detail`을 더했다.
  - `ComputedValue`에 `t`나 `clock`이 있으면 거부한다.
  - 기록 줄에 `from`/`computed_from`을 더했다.
- **hbs_record.** `RECORD_VERSION = 5`로 올렸다(LB-N보다 먼저 올림). 접기 규칙 4를 넓혔다.
- **hbs_link.** 출처 상한 넷을 `at_most`로 바꿨다.
- **hbs_cli.**
  - 호스트가 계산 명령의 콜백을 바로 `rejected`로 답한다.
  - 시험 지원 `reversioned`는 `record-version.cases`를 읽는다.
- **G 크레이트 셋.** `계산`을 고정 낱말로만 그린다.
- **문서.** 계약 여덟, 기능 사양서, 설명서, 코드 지도, `runtime.md`.

## 수용 기준별 근거
- DRAFT-2 5.6의 1~6을 모두 시험한다.
  - `hbs_plan` `binding/calc`, `hbs_catalog` `code_commands`, `hbs_files` `refused`
  - `hbs_engine` `stage_two/calc.rs`, `hbs_wire` `computed_lines`
  - `hbs_cli` `tests/calc`: 대화록 재생으로 기록 끝까지 본다.
  - `hbs_record`: 판 5 앞의 계산 줄을 거부한다.
- s11의 손 바이트는 그대로다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
시험 3234개를 통과했다. 앞 회차에는 부하 탓 실패 둘이 있었다: `rehearsal::a_lost_heartbeat_…`, `serve_tests::an_internal_failure_…`.

## 계약과 다른 점, 남은 것
1. **내보내기의 근원.** 내보내기 판 2에는 근원의 열이 없어 `origin` `computed`만 싣는다.
2. **손 기준 `calc.run.jsonl` n 9.** `let`의 명령이 평평하게 적혔다. 계약은 판 2부터 `{id, output}`이다. 코드는 계약 철자로 쓰고, 시험은 이 줄만 풀어 견준다.
3. 모델 이름이 계약과 다르다: `Follow`/`OutputShape` 대신 `ValueType`의 갈래로 했다.
4. **CALC-N2의 몫.** `hbs_cmd_calc`, `packs/calc`, `hbs pack test` 벡터, 실제 프로그램으로 기준 기록 맞추기.
5. **범위 밖.** `interfaces.md` 156행의 상태.

## 별도 검토가 볼 곳
- **묶음 D.** `hbs_wire/src/bodies/command.rs`, `device.rs`의 `computed_from_wire`, `hbs_cli/src/packs/command/host.rs`, `values.rs`의 `finished_on`
- **기록.** `hbs_record/src/event.rs`, `fold.rs`의 `computed_fits`, `hbs_wire/src/line_read.rs`와 `line_write.rs`
- **정직성.**
  - `hbs_schema/src/label.rs`의 `at_most`
  - `hbs_engine`: `judge.rs`, `walk.rs`의 `weak_ground`·`command_ended`, `value.rs`의 `inputs_of`, `command.rs`
  - `hbs_link`의 `at_most` 넷
- **계획.** `hbs_plan/src/expand.rs`의 `call_arguments`, `output_type`

REPORT CALC-N1 1b20bc559fc3479324d992d3cfcf40852f2ad656 gate=PASS
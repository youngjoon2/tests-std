# CALC-N1 보고 (수정 회차 1)
- rev: 23 | package: CALC-N1 | status: done
- branch: pkg/CALC-N1 | commit: ed92e7b9cac89235baaf3ee4971fba1b1345f2e1 | gate: PASS

> 주도 세션이 옮김(요약). 1회차는 `report-1.md`.

## 변경 요약
- **F1.** 근원 원소에 선택 멤버 `"weak":"not_known"`을 더했다(참일 때만, `origin` 바로 뒤). `inputs_of`가 「모름」을 옮기고, `weak_input`을 판정 셋이 함께 쓴다. 시험 팩 `lab.door@1`과 `lab.pick@1`로 판정 불가와 기록을 본다.
- **F2.** `as_declared` 하나로 모았다. `rank`로 되돌리는 변이를 잡는 단위 시험 셋을 더했다.
- **F3.** 규칙 4의 사건 항목 경우를 더했다. 호스트의 `values.rs`에 출처 불일치 시험을 더했다.
- **F4.** `inputs_of`의 차례와 합침을 보는 단위 시험을 더했다.
- **F5.** 지식 정적 입력의 철자 셋을 계약에 적었다(`hbs_knowledge_mcp.md`, `hbs_wire.md`). 왕복 시험을 더했다.
- **F6.** `Answer::RefusedComputed`를 더했다. 엔진의 거부도 `computed_command`로 나간다. 낱말은 타입으로 전한다.
- **J132.**
  - 1: 내보내기는 근원을 싣지 않는다고 글로 적었다.
  - 2: n 9 한 줄을 고치고, 시험은 모든 줄을 바이트로 견준다.
  - 3: 그대로 두었다.
  - 4: F1로 했다.
  - 5: `detail`의 보내는 규칙과 받는 규칙을 따로 적었다.
- **main 합침.** ef978961을 합쳤다(39537c32, 충돌 없음).

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
첫 회에 통과했다. 시험은 3243개다.

## 남은 것
- LB-N과 판 5가 겹치는 곳: `version5.rs`, `RECORD_VERSION`, `reversioned`.
- `interfaces.md` 156행의 상태.

REPORT CALC-N1 ed92e7b9cac89235baaf3ee4971fba1b1345f2e1 gate=PASS
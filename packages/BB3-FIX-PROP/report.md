# BB3-FIX-PROP 보고 (수정 회차 1)
- rev: 21 | package: BB3-FIX-PROP | status: done
- branch: pkg/BB3-FIX-PROP | commit: 3248df451a11c5cb119be774aa4561d7a141ad43 | gate: PASS

> 주도 세션이 옮김(요약): 에이전트의 마지막 메시지. 1회차는 `report-1.md`, 회차 지시는 `fix-1.md`.

## 변경 요약
- **N1.** `hbs_plan.md`: S47-X(S5-N4, 9f85888c)가 `PlanKind::NotSupportedYet`을 `CallOutputUnavailable`(`call-output-unavailable`)로, `PreflightKind::NotSupportedYet`을 `CodeHostUnavailable`로 바꾼 사실을 2절 글머리, 4.12 표(조건과 범위), 13.3에 「뒤에 없어짐」으로 적음. 같은 사실을 틀리게 말하던 2절 `PreflightKind` 목록, 2.1, 4.2, 6.3 철자 표와 글머리, 11절, 13.5, 15절 행 60도 고침. 15절의 1단계 행 19·21·43은 S2-N9a의 이력이라 그대로.
- **N2.** `pure.md`의 `kind.rs` 행: `kinds!` 선언, `PlanKind::ALL`, 시험.

## gate 출력
```n[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```n
## 남은 것
- `hbs_plan` 시험 주석 몇 곳(`tests/handover/mod.rs` 2행, `tests/cases/mod.rs` 541행)에 S5-N4의 기계적 치환이 남긴 틀린 이력 글. 동작과 무관.

## 리드에게 요청
1. (선택) 그 주석을 다음에 고칠지.

REPORT BB3-FIX-PROP 3248df451a11c5cb119be774aa4561d7a141ad43 gate=PASS

# CSVD 보고 (수정 회차 1)
- rev: 22 | package: CSVD | status: done
- branch: pkg/CSVD | commit: b72007f6dd614cdf1a81faec183c06ea956d44f7 | gate: PASS

> 주도 세션이 옮김(요약): 에이전트의 마지막 메시지. 1회차는 `report-1.md`.

## 변경 요약
- **N1.** `git merge 7cdbb496`(합침 6d1d4b40, 충돌 없음), 새 base에서 gate PASS.
- **N2.** `StatusWord`에 넷: `UnconvertedLine`, `DraftUnconvertedLines`, `AnotherRowOfTheSlot`, `HoldingNotReleased`. `ux.md` 3절 행. `unconverted_label`의 Slot·Hold, 새 `scenario_csv::draft_label(count, language)`(CSVD-G의 탭 표시), 진단 글 `변환 안 된 줄(<이유>)`, `hbs convert --draft` 요약 줄 머리 `초안(변환 안 된 줄 <m>) · …`. ADR 0056 결정 13, 계약, 설명서. 시험: `tests/language` 견줌, `the_reasons_have_their_words`, `tests/convert`.

## gate 출력
```n[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
첫 gate는 범위 밖 `hbs_cli` `bench_run::interactive::opening::a_competing_connect_preserves_the_first_owners_lock_and_device`가 부하에서 실패, 다시 돌려 PASS.

## 남은 것
- 화면은 CSVD-G. 빠른 수정 낱말 「이 줄 다시 변환」은 근거 칸에만.

## 리드에게 요청
- 흔들린 시험의 기록.

REPORT CSVD b72007f6dd614cdf1a81faec183c06ea956d44f7 gate=PASS

# GATE-JOBS 보고 (에이전트가 파일을 쓰지 못해 주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 (이 꾸러미가 25로 올림) | package: GATE-JOBS | status: done
- branch: pkg/GATE-JOBS | commit: f1714af246604c8a040907538826d4d08550ee7f | gate: PASS (core), 자체 시험 700 통과·0 실패

## 변경 요약
- 작업 수 4: `tools\lib\tokens.ps1`, `tools\lib\TokenNative.cs`, `tools\cargo.cmd`, `crates\hbs_gate\src\format.rs`, `.cargo\config.toml`의 주석과 gate가 견주는 글. 자리 둘, 30 GB, 60분, `CARGO_INCREMENTAL=0`, 운영 배치 밖의 동작은 그대로.
- 자체 시험 둘을 더함: `cargo-ps1-gives-cargo-four-jobs`, `cargo-jobs-same-in-hbs-gate`. 값 한 곳씩 2로 되돌린 변이 다섯이 모두 실패함.
- ADR 0073과 색인, AGENTS.md Rev 25, lead.md, workflow.md, setup.md, handover.md, 설계 12장과 목차, quality-rules, runtime, 코드 지도 색인, functional-spec, 두 README, tools\README.md.

## 설계 결정
- 「gate를 바꾼 꾸러미」에 `crates\hbs_gate`와 `deny.toml`도 넣어 읽음. 수정 회차의 시험은 `testBins.map`의 실행 파일을 먼저 지음.

## 남은 것
- 빨라진 양과 빌드 둘이 겹칠 때의 메모리는 재지 않음. 병합 전 worktree(g1, g2)는 작업 수 2로 돈다.

## 리드에게 요청
1. 이 꾸러미의 인수 방법(main 사본 핵심 gate는 `vendor` 단계에서 실패할 것). 2. 전체 gate가 도는 동안 `D:\hbstudio`에 병합하는 규칙이 없음. 3. UXR-W3L의 worktree는 Rev 24라 수정 회차의 새 규칙을 띄우는 글에 적어야 함.
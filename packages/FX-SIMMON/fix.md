# FX-SIMMON 수정 회차 1

- reviewed_commit: ba4758d1ccb8eb8939943fdc32d3f9225d49632b | base: 4d7971969020029e61db6bf257e1ce0d3bf31c88
- 검토: `review.md`(verdict 수정 필요, 주요 둘, 경미 둘). 주도 세션의 판정은 `packages/FR/judgment.md` 「FX-SIMMON의 검토에 대한 판정」이다.
- 같은 worktree(`D:\hbstudio-wt\g2`)와 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다. 첫 회차 보고는 `report-r1.md`로 옮겼다. 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다.
- 범위 파일에 `path crates/hbs_view_run/src/**`와 `path crates/hbs_view_run/tests/**`를 더했다(F3).
- 이 회차에 한해 지금의 main을 이 가지에 `git merge`로 합치고 충돌을 푼다(F5). 합칠 main 커밋은 띄우는 글에 있다. 범위 파일의 `base`를 그 커밋으로 바꿨다.

## 고칠 결함

F1 [주요] 콘솔에 아무도 쓰지 않은 빈 줄이 생긴다(`crates/hbs_cli/src/session.rs`의 `Lines::write` → `run_bridge.rs`의 `monitored_lines`).
   실패 방식: 구독한 시뮬레이션 실행에서 시뮬레이터가 `log` 메시지 하나를 보내거나 링크가 알림 한 줄을 쓴다. 링크는 `writeln!`으로 쓰므로 `Lines::write`가 두 번 불린다(글, `"\n"`). 그때마다 배치가 지어져, 모니터에 배치 둘이 온다. 둘째는 `console: [""]`다. 기대: 그 줄 하나를 실은 배치 하나. 이 길을 지나는 시험이 있다(줄이 조각으로 나뉘어 써지는 경우 포함).

F2 [주요] 다음 실행이 시작되면 끝난 실행의 머리에서 끝 낱말과 띠가 사라진다(`assembly_stage5.rs`의 `monitor_run`, `hbs_view_monitor`의 `set_run`·`facts_of`).
   실패 방식: 실행 A가 끝나 머리가 `시뮬레이션 실행 A · 끝남`이고 띠가 있다. 실행 B를 디버그로 시작해 읽기 전의 중단점에서 멈춘다. B의 배치는 아직 없어 모니터는 A의 값을 보인다. 그런데 B의 시작 답이 오면 사실이 B의 것으로 바뀌어, 머리가 `시뮬레이션 실행 A`(끝 낱말 없음)가 되고 A의 띠가 사라진다. 기대: 모니터가 B의 첫 배치로 B로 바뀔 때까지 A의 머리는 `… · 끝남`이고 A의 띠가 남는다(지시 판단 4, `hbs_view_monitor.md` 「끝난 뒤」). `hbstudio.md`의 다른 문장과 이 상태를 박은 뷰 시험 `the_facts_of_another_run_do_not_apply`도 그 기대에 맞춘다.

F3 [경미] 실행 상태 낱말과 아이콘의 대응이 두 벌이다(`assembly_stage5.rs`의 `run_state`와 `hbs_view_run`의 `ended_status`·패널의 아이콘).
   실패 방식: 실행 패널의 대응이 바뀌면 같은 실행에 대해 실행 패널과 모니터 머리가 다른 낱말이나 아이콘을 보인다. 끝났는데 `outcome`이 없는 갈래는 이미 다르다(`Warning`과 `Info`). 기대: 한 곳의 대응을 둘이 쓴다. 뷰는 다른 뷰에 의존하지 않는다(AGENTS 5절의 2).

F4 [경미] `docs/spec/ux.md` 3절 「라벨의 아이콘」 표에 모니터 머리의 행이 없다.
   실패 방식: 새 상태 라벨의 아이콘이 `hbs_view_monitor.md`에만 있다. 기대: ux 3절 표에 행이 있다.

F5 [주요] main과 병합하면 충돌한다.
   실패 방식: `git merge-tree --write-tree <main> ba4758d1…`가 `fixtures/README.md`에서 충돌한다. 기대: 이 가지가 main과 충돌 없이 합쳐진다. 두 쪽의 절을 모두 남긴다. 새 절의 자리는 공통 규칙 3절(사전 차례)이다.

## 판정만 하고 고치지 않는 것

- 벤치 연결과 시뮬레이션 실행은 엔진이 함께 두지 않는다(시뮬레이션 시작은 `bench_connected`로 거부되고, 실행 중에는 연결이 거부된다). 지시 판단 3의 가정이 틀렸다. `hbs_station.md`에 적은 대로 받는다. 새 보고에 그 사실을 적는다.
- 닫힌 벤치 연결의 머리에 끝 낱말이 없음: 보류(경미).
- FX-BRK 재생 상대 파일의 자리(`tests/fx_simmon/`): 받는다.

## 수정 회차 1의 덧붙임 (2026-11-26, 주도 세션)

F6 [주요] 수정 회차 1의 커밋 463d9f97 뒤 main에 FX-STD7(034b6ed0)이 들어와 `fixtures/README.md`에서 다시 충돌한다.
   실패 방식: `git merge-tree --write-tree 034b6ed0879a9ce595b0d7aaff0a80c5428607d8 463d9f97a6e75dd9da3f5b2a98a95c0423b6bffd`가 `fixtures/README.md`에서 `CONFLICT (content)`를 낸다. 기대: 충돌 없이 합쳐진다. 이 회차에 한해 main 커밋 `034b6ed0879a9ce595b0d7aaff0a80c5428607d8`을 `git merge`로 합쳐 두 쪽의 절을 모두 남긴다. 범위 파일의 `base`를 그 커밋으로 바꿨다. 합친 트리에서 핵심 gate를 다시 통과시킨다. 다른 것은 바꾸지 않는다.

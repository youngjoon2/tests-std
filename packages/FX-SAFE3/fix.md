# FX-SAFE3 수정 회차 1
- reviewed_commit: e96dcd7509b40d000fd27afbab7c993046e7bba1 | base: ba225d82fa13f7ba9471ca2958b026b763a1e3d2(그대로)

주도 세션이 보고(`report-r1.md`)를 읽었다. 나머지는 받는다. 설정 창이 연결 없이 낡음이나 바뀐 선택만 있을 때 단추를 그리지 않게 된 것도 받는다. 상태 표시줄과 같은 조건이다.

## 결함

F1 [주요] 같은 상태에서 [안전 상태로]의 이유가 곳마다 다르다(보고의 요청 1). 목표 1의 「같은 한 판단」을 벤치 패널과 팔레트까지 넓힌다.
- 범위에 `crates/hbs_view_bench/src/**`, `crates/hbs_view_bench/tests/**`, `docs/interfaces/hbs_view_bench.md`를 더했다.
- 실패 방식: 연결이 없고 통전 기록부를 읽지 못했을 때, 상태 표시줄·설정 창·Ctrl+Shift+F12는 `쓸 수 없음(통전 기록부를 읽지 못함: <글>)`이다. 그런데 벤치 패널의 [안전 상태로]와 팔레트의 줄은 `쓸 수 없음(연결 안 됨)`이다.
- 기대: 다섯 곳이 `BenchSnapshot::make_safe_unavailable` 한 판단의 이유를 말한다.
- `hbstudio.md` 새 항목의 「벤치 패널」 줄도 고친다.

## 하는 법

- 같은 worktree와 가지(`pkg/FX-SAFE3`)에 커밋을 더한다.
- 핵심 gate를 새 범위 파일로 다시 통과시킨다.
- `report.md`를 새로 쓴다. 「변경 요약」의 맨 앞에 F1에 한 일을 적는다.

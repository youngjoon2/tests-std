# S2-N9c 후속: `hbs_plan` (사건 읽기에 건 `always`, `watch always`, `for D`의 정적 거부)
- package: S2-N9c | 단계: 2 | 물결: 4(후속) | 차선: N

## 문제

계획은 창 안의 `always uart.line ...`, `watch always uart.line ...`처럼 사건 읽기에 건 `always`(그리고 머무름 `for D`)를 받아들인다. 엔진은 그 계획에 E9의 `ContextMismatch`로 답하고, 명령줄은 그것을 "내부 결함: 계획의 역할 uart가 장비와 맞지 않는다"로 보인다. 그 글은 사실이 아니다(결정 49절의 1). 사건은 순간이라 구간 내내 참인지를 판정할 수 없다(설계 6.5, 6.6절).

## 목표

- 계약 25의 정적 검사가 사건 읽기에 건 `always`, `watch always`, `for D`를 그 줄에서 거부한다. 편집기와 `hbs check`가 그 줄에 진단을 보인다.
- 진단의 종류 이름, 심각도, 글은 설계 6.5, 6.6, 6.9절의 낱말에서 옮긴다(새 뜻을 지어내지 않는다). 주도 세션이 수락할 때 글을 본다(결정 37절과 같은 꼴).

## 필독

- `docs\interfaces\hbs_plan.md`(검사, 4.13절, 진단의 종류와 데이터), `hbs_engine.md` 16절의 E9, 설계 6.5, 6.6, 6.9절.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 31절의 3, 37절, 49절.

## 계약과 접점

- 범위는 `hbs_plan`과 그 검사 fixture(`fixtures\s2\checks\`), `hbs_plan.md`뿐이다. 새 진단 종류는 계약 25의 넓힘이고, 그 종류를 `boot.messages`나 기준 파일이 고정하지 않으면 기준 파일은 고치지 않는다. 기존 기준(검사 파일, `.plan`, `.diag`)이 바뀌어야 하면 멈추고 보고한다.
- 하류(`hbs_engine`, `hbs_cli`, `hbs_workspace` 등)가 그대로 컴파일되고 시험을 통과해야 한다. `hbs_workspace`(G)는 이 worktree에서 짓지 않는다: 진단 종류의 열거가 `#[non_exhaustive]`인지 보고에 적는다.
- 같은 main에서 S2-N16a(`hbs_cli`, `hbs_files`)가 다른 worktree에서 돈다. 이 꾸러미는 그 경로를 고치지 않는다.

## 수용 기준

1. 사건 읽기에 건 `always`(창 안), `watch always`, `for D`마다 거부하는 사례와, 레벨 읽기의 같은 꼴은 거부하지 않는 사례가 있다.
2. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N9c\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

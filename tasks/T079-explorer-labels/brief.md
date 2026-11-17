# T079 탐색 뷰의 위치 조회 문구를 사람이 읽는 꼴로 (`hbs_view_explorer`. T065 리뷰 경미 F3)
- task: T079-explorer-labels | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T079-explorer-labels | base: main@93c83413f65ad598046ba4ca2642bcd0c77fd823 | Instruction-Rev: 12
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 가벼운

## 문제

T065 리뷰(`D:\hbstudio-wt\coord\tasks\T065-explorer-view\review-r1.md`)의 경미 F3이다. `crates/hbs_view_explorer/src/navigation.rs`에서 위치 조회가 미확정일 때의 사유와 요청 줄이 Rust Debug 꼴(`Tc: …`, 따옴표와 escape)로 사용자에게 보인다. T065 지시서 결정 6의 한국어 문구 표와 맞지 않는다.

## 목표

그 문구가 사람이 읽는 한국어 꼴이 된다. 값(TC 번호, 슬롯 번호, 원문 글자)은 원문 그대로 보이되 Debug 꼴의 따옴표와 escape가 없다. 방법은 네가 정한다.

## 필독

- 위 리뷰의 F3
- `D:\hbstudio-wt\coord\tasks\T065-explorer-view\brief.md`의 결정 6(문구 표)
- `docs\spec\ux.md`의 상태 용어

## 제약

### 수정 가능 경로
- crates/hbs_view_explorer/**

### 이번에 허용하는 보호 경로
- 없음

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 그 밖의 제약
- 다른 모듈은 바꾸지 않는다. 화면의 다른 동작은 그대로다.
- 원문에 줄바꿈이나 제어 문자가 있을 때 화면이 깨지지 않게 보이는 방법은 네가 정하고 시험으로 고정한다. 값을 고쳐 쓰거나 지우지 않는다.
- gate는 `tools\gate.ps1`을 바꾸지 않고 그대로 돌린다(그 안의 `-j 4`). gate 밖에서 직접 돌리는 cargo는 `-j 2`다(이 PC에서 다른 큰 프로그램이 돌고 있다). cargo는 자기 worktree 안에서 한 번에 하나다.

## 수용 기준

1. F3의 문구가 Debug 꼴이 아니다(손으로 쓴 기대 글자로 단정하는 시험이 있다). 되돌리면 시험이 실패한다.
2. 따옴표·역슬래시·줄바꿈이 든 원문 값에서 시험이 있다.
3. gate가 통과한다. 커밋된 변경은 수정 가능 경로의 파일뿐이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T079-explorer-labels\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T079-explorer-labels\brief.md`
- 창의 마지막 줄: `REPORT T079 r1 <커밋> gate=PASS|FAIL`
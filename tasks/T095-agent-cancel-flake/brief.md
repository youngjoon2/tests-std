# T095 `hbs_agent` 대화 시험의 시간 의존 실패(CPU 둘 묶음에서 드러남)
- task: T095-agent-cancel-flake | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T095-agent-cancel-flake | base: main@e3943c93f1c494e022e6fdb96cc5d1d65edc4f47 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

급한 작업이다. 이 실패가 지금 모든 gate를 막는다.

## 문제

1. main의 gate가 확률적으로 실패한다.
   - 실패하는 시험: `crates/hbs_agent/tests/conversation.rs`의 `permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes`. 두 번째 `resumed.cancel()`의 결과가 AlreadyCancelled가 아니다.
   - 재현: main e3943c9에서 `ops\env.ps1`을 실행한 셸로 `cargo test -p hbs_agent --test conversation -j 2`를 세 번 돌려 두 번 실패하고 한 번 통과했다(reviewer-hbstudio-2, 2026-11-18 08:3x).
   - e3943c9부터 `ops\env.ps1`이 셸과 그 자식 프로세스를 논리 CPU 둘에 묶는다(사용자 요청). 그 전의 gate(T093 리뷰, 07:50)에서는 통과했고, 그동안 `hbs_agent`와 그 의존은 바뀌지 않았다.
2. 시험은 동작이 깨질 때만 실패해야 하고 시간이나 스레드 차례에 기대지 않는다(`AGENTS.md` 9절, TS-1). 원인이 시험의 차례 가정인지, 제품 코드에서 취소 상태가 경합하는지는 아직 모른다.
3. T094의 판정과 T077의 리뷰가 이 작업을 기다린다.

## 목표

1. 원인을 밝힌다. 시험의 차례 가정인지, 제품 코드의 경합인지.
2. CPU 둘 묶음에서도 그 시험이 늘 같은 결과를 낸다. 제품 코드의 경합이면 제품 코드를 고쳐, 두 번째 취소의 결과가 정한 뜻대로 늘 같게 한다.
3. `hbs_agent`의 다른 시험에 같은 꼴(스레드 차례나 시간에 기대는 단정)이 있으면 함께 고친다.

## 필독

- `AGENTS.md` 9절
- `docs\interfaces\hbs_agent.md`의 취소와 권한에 관한 절
- `docs\architecture\quality-rules.md`의 TS-1, TS-6
- 조율 폴더 `tasks\T046-*`의 지시서와 리뷰(이 시험을 만든 작업)

## 제약

### 수정 가능 경로
- crates/hbs_agent/**
- docs/interfaces/hbs_agent.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_agent.md (취소의 뜻을 밝히거나 바꿀 때만)

### 그 밖의 제약
- sleep, 시간 한도 늘리기, 다시 돌리기, `#[ignore]`로 통과시키지 않는다. 차례는 시험의 동기화나 제품 코드의 상태로 정한다.
- 접점 9의 공개 표면을 바꿔야 하면 멈추고 보고한다(`hbs_project`의 T093이 쓴다).
- `ops\env.ps1`의 CPU 묶음을 풀거나 바꾸지 않는다. 묶음이 이 작업의 재현 조건이다.
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. 셸마다 먼저 `.\ops\env.ps1`을 실행한다(출력에 `cpus=14,15`가 보여야 한다).

## 수용 기준

1. 원인과 고친 것을 보고서에 적는다. 시험의 가정이었는지 제품 코드의 경합이었는지와, 근거가 되는 코드 위치를 적는다.
2. `.\ops\env.ps1`을 실행한 셸에서 `cargo test -p hbs_agent --test conversation -j 2`를 20번 이어서 돌려 한 번도 실패하지 않는다. 명령과 결과(횟수, 실패 수)를 보고서에 붙인다.
3. 제품 코드를 고쳤으면, 그 경합을 결정적으로 만들어 고친 동작이 깨지면 실패하는 시험이 있다.
4. gate가 통과한다. 커밋된 변경은 수정 가능 경로의 파일뿐이다.

## 추측 금지

- 실제 에이전트(ACP)의 취소 동작을 추측하지 않는다. 대본 peer와 Studio 쪽 상태만 다룬다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T095-agent-cancel-flake\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T095-agent-cancel-flake\brief.md`
- 창의 마지막 줄: `REPORT T095 r1 <커밋> gate=PASS|FAIL`
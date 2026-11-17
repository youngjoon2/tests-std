# T060 시험의 경합 고치기: 검사·job 시험의 `drive`가 ping 답의 사건을 놓친다 (`hbs_hilbench`의 시험만)
- task: T060-test-drive-race | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T060-test-drive-race | base: main@d9a11143013e6e683b0fd412a148f39586260e1b | Instruction-Rev: 10

gate의 시험이 드물게 실패한다. 다시 돌리면 통과한다. 두 리뷰어가 같은 원인을 따로 찾았다. 제품 코드의 문제가 아니라 시험 쪽의 경쟁이다.

## 문제

- 실패한 단정(리뷰어의 관찰)
  - `crates/hbs_hilbench/src/inspect_tests.rs`의 `prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response`(348행 무렵): ping의 서버 요청 사건이 모은 사건에 있어야 한다. 2026-11-17 12:12 무렵 T049 리뷰의 test-gate 실행에서 실패했다(reviewer-hbstudio-2. 혼자 40번 돌렸을 때는 0번).
  - `crates/hbs_hilbench/src/job_tests.rs`의 112행 무렵: ping 답의 사건 단정. 같은 날 T056 리뷰의 gate 1회차에서 실패했다(reviewer-hbstudio-1).
- 원인(두 리뷰어의 판단이 같다): 시험의 `drive`는 응답 future를 사건보다 먼저 폴링하고, future가 준비되면 바로 끝난다. ping에 대한 답의 쓰기 완료 사건은 쓰기 스레드가 receipt를 푼 뒤에 나온다. 그래서 응답이 그 사건보다 먼저 오면 사건을 모으지 못한다.
- reviewer-hbstudio-1의 탐침: 시작 drive에만 지연을 걸면 결정적으로 재현된다.
- 두 리뷰의 기록: `D:\hbstudio-wt\coord\tasks\T049-gpui-root\review-r1.md`의 관찰(판정 뒤에 생긴다), `D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\review-r1.md`의 관찰 1.

## 목표

1. 그 시험들이 응답과 사건의 도착 순서와 무관하게 같은 결과를 낸다.
2. 기다리는 사건이 끝내 오지 않으면 시험 쪽 상한 안에서 원인이 보이는 실패로 끝난다(TS-11).
3. 같은 경쟁을 결정적으로 재현하는 시험이 있다. 고치기 전 코드에서는 실패하고, 고친 뒤에는 통과한다.

## 매니저 결정

1. **시험 코드만 고친다.** 제품 코드(`crates\hbs_hilbench\src`의 시험 아닌 파일, `crates\hbs_rpc\src`)는 바꾸지 않는다. 사건이 응답보다 늦게 오는 것은 접점 10이 순서를 약속하지 않는 한 제품의 정상 동작이다. 접점 10 문서가 순서를 약속한다고 읽히면 고치지 말고 보고한다.
2. **고치는 방법은 네가 정한다.** 기존 시험의 단정(어떤 사건이 있어야 하는지)은 약하게 하지 않는다.
3. **같은 `drive`를 쓰는 다른 시험도 본다.** 같은 경쟁이 있는 단정을 찾으면 함께 고치고 목록을 보고서에 적는다.
4. **담당과 리뷰.** 담당은 dev-a다(T027과 T056을 했다). 리뷰는 reviewer-hbstudio-2다(이 경쟁을 처음 찾았다).

## 필독

- `AGENTS.md` (Instruction-Rev 10. 5절, 9절)
- 위 두 리뷰 파일의 관찰
- `docs\interfaces\hbs_rpc.md`의 사건과 순서에 관한 부분
- `docs\architecture\quality-rules.md` TS-1, TS-6, TS-11, TS-12
- T056(시험 감독)의 보고서와 리뷰(감독이 작업자의 출력을 다루는 방식이 바뀌었다)

## 제약

### 수정 가능 경로
- crates/hbs_hilbench/src/*_tests.rs
- crates/hbs_hilbench/tests/**

### 이번에 허용하는 보호 경로
- 없음

### 접점
- 쓰는 접점: 프로세스·JSON-RPC 바닥(접점 10), hilbench 클라이언트(접점 7) | 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 범위 밖
- 제품 코드와 접점 문서
- 시험 감독(`crates\hbs_rpc\tests\support`). T056의 범위다.

### 그 밖의 제약
- 결정적 재현은 부하나 sleep에 기대지 않는다(TS-6). 지연을 넣는다면 시험 안의 정해진 지점에서 넣는다.
- 기다림에는 시험 쪽 상한을 둔다(TS-11). 시험 폴더는 TS-12를 따른다.
- 기존 시험의 기대를 바꾸지 않는다. 바꿔야 하면 멈추고 보고한다.
- gate와 시험은 PowerShell 도구에서 직접 돌린다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

1. 재현 시험: 응답이 ping 답의 쓰기 완료 사건보다 먼저 오는 순서를 결정적으로 만들고, 그때도 두 시험의 단정이 통과한다.
2. 같은 재현이 고치기 전의 `drive`에서는 실패한다. 임시로 되돌려 확인하고 결과를 보고서에 적는다. 임시 변경은 커밋하지 않고 원래 바이트로 되돌린다.
3. 기다리는 사건이 오지 않으면 시험 쪽 상한 안에서 원인이 보이는 실패다. 임시 변경으로 보이고 걸린 시간을 적는다.
4. 같은 경쟁이 있던 다른 단정의 목록과 처리가 보고서에 있다.
5. 제품 소스, 매니페스트, lock의 diff가 없다. gate가 통과한다.

## 추측 금지

- hilbench에 관한 새 내용은 없다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T060-test-drive-race\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T060-test-drive-race\brief.md`
- 창의 마지막 줄: `REPORT T060 r1 <커밋> gate=PASS|FAIL`

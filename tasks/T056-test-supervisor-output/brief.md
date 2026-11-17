# T056 시험 지원 코드: 감독이 작업자의 출력 때문에 작업자를 죽이지 않게 (시험만. 제품 코드는 그대로)
- task: T056-test-supervisor-output | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T056-test-supervisor-output | base: main@d9a11143013e6e683b0fd412a148f39586260e1b | Instruction-Rev: 10

오늘 시험 실행 파일이 드물게 비정상 종료(0xC0000409)하거나 문구 없이 실패(종료 코드 101)했다. 다시 돌리면 통과했다. 조사 결과(`D:\hbstudio-wt\coord\notes\crash-c0000409.md`, reviewer-hbstudio-2) 원인은 시험 쪽이고, 계기는 여러 세션의 동시 빌드다. 제품 `hbs_rpc`는 문서대로 동작했다. 이 작업이 시험 쪽을 고친다.

## 문제

조사가 정리한 사슬이다(근거는 조사 노트의 "사실"과 "해석").

1. T040의 시험 감독(`crates\hbs_rpc\tests\support\bounded.rs`)은 작업자 프로세스의 출력을 제품의 `hbs_rpc` 전송으로 읽는다. 그 전송은 수신 사건이 16개를 넘으면 문서대로 연결을 끝내고 읽기를 멈춘다(접점 10 문서 `docs\interfaces\hbs_rpc.md`). 읽기 스레드가 끝나면 파이프의 읽는 쪽이 닫힌다.
2. 작업자는 기다릴 때마다 진단 줄을 stderr에 쓴다. 다른 세션의 빌드로 감독 스레드가 늦게 깨면 사건 16개가 쌓여 전송이 끝난다.
3. 그 뒤 작업자의 다음 진단 출력이 닫힌 파이프에 쓰다 실패하고 panic한다. 문구는 같은 stderr로 가므로 남지 않는다.
4. 그 순간 시험 fixture가 살아 있으면, 되감기 중 fixture의 `Drop`이 다시 진단 출력을 해 두 번째 panic이 나고 프로세스가 중단된다(0xC0000409). 아니면 문구 없이 101로 끝난다.
5. 감독의 실패 기록에는 전송이 끝난 이유(QueueFull)가 남지 않는다. 그래서 겉으로는 "종료 코드만 있고 문구 없음"으로 보였다.

같은 감독을 쓰는 시험은 `hbs_rpc`, `hbs_hilbench`, 대역(`hbs_hilbench_double`)에 있다. gpui가 루트에 들어오면(T049) 빌드가 무거워져 이 실패가 더 잦아질 수 있다. 시험이 우연히 실패하면 리뷰 회차가 헛돈다.

## 목표

1. 작업자가 진단 출력을 얼마나 많이 쓰든, 감독이 얼마나 늦게 깨든, 시험의 결과는 작업자 안의 시험이 실제로 낸 결과다.
2. 작업자 안의 진단 출력이 실패해도 panic이나 이중 panic이 되지 않는다. `Drop` 경로도 포함한다.
3. 감독의 실패 기록에 전송이 끝난 이유가 남는다.
4. 지금의 실패를 결정적으로 재현하는 시험이 있다. 고치기 전 코드에서는 실패하고, 고친 뒤에는 통과한다.

## 매니저 결정

1. **시험 코드만 고친다.** 제품 코드(`crates\*\src`의 시험 아닌 파일)는 바꾸지 않는다. 접점 10의 수신 큐 약속(넘치면 연결을 끝냄)도 바꾸지 않는다. 그것은 제품의 문제로 따로 다룬다(T053의 초안이 다룬다).
2. **고치는 방법은 네가 정한다.** 감독이 작업자 출력을 무엇으로 읽는지, 진단 출력을 어디로 보내는지, `Drop`에서 무엇을 하는지 모두 네 설계다. 다만 시험 쪽 상한(TS-11)과 폴더 규칙(TS-12)은 지금보다 약해지지 않는다.
3. **기존 시험의 기대를 바꾸지 않는다.** 감독을 쓰는 시험들의 단정은 그대로다. 바꿔야 하면 멈추고 보고한다.
4. **담당과 리뷰.** 담당은 dev-a다. 리뷰는 reviewer-hbstudio-2다(원인을 조사했다).

## 필독

- `AGENTS.md` (Instruction-Rev 10. 3절, 5절, 9절)
- `D:\hbstudio-wt\coord\notes\crash-c0000409.md` 전부
- `D:\hbstudio-wt\coord\tasks\T040-test-wait-bounds\`의 `brief.md`, `report-r2.md`, `review-r2.md`
- `docs\interfaces\hbs_rpc.md`의 수신 큐와 오류(QueueFull) 부분
- `docs\architecture\quality-rules.md` TS-1, TS-6, TS-11, TS-12

## 제약

### 수정 가능 경로
- crates/hbs_rpc/tests/**
- crates/hbs_hilbench/src/*_tests.rs
- crates/hbs_hilbench/tests/**
- crates/hbs_hilbench_double/tests/**

### 이번에 허용하는 보호 경로
- 없음

### 접점
- 쓰는 접점: 프로세스·JSON-RPC 바닥(접점 10. 시험에서 자식을 띄우는 실행 규칙) | 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 범위 밖
- 제품 코드와 접점 문서. 고치려면 제품 코드가 필요하다고 판단되면 멈추고 보고한다.
- 감독을 쓰지 않는 다른 패키지의 시험
- Windows 오류 보고의 덤프 설정(레지스트리). 하지 않는다.

### 그 밖의 제약
- **결정적 재현.** 부하나 sleep에 기대지 않는다(TS-6). 예를 들어 감독이 일부러 늦게 읽는 상황을 시험 안에서 만들고, 작업자가 사건 16개를 넘게 쓰게 하는 식이다. 방법은 네가 정한다. 되풀이가 필요하면 횟수에 상한을 둔다.
- 재현에서 프로세스 중단(이중 panic)을 일부러 일으키지 않는다. Windows 오류 보고 창이 사용자의 화면에 뜰 수 있다. 중단에 이르기 전의 고리(전송이 끝나고 다음 진단 출력이 실패하는 것)로 재현한다.
- 시험이 띄운 프로세스는 시험이 끝낸다. 남은 프로세스가 없음을 보고서에 적는다.
- gate와 시험은 PowerShell 도구에서 직접 돌린다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

1. 재현 시험: 감독이 늦게 읽는 동안 작업자가 사건 16개를 넘게 출력해도, 시험의 결과가 작업자 안의 시험이 낸 결과와 같다(통과면 통과, 실패면 그 실패의 문구가 기록에 있다).
2. 같은 재현 시험이 고치기 전의 감독 코드에서는 실패한다. 임시로 되돌려 확인하고 결과를 보고서에 적는다. 임시 변경은 커밋하지 않고 원래 바이트로 되돌린다.
3. 작업자 안의 진단 출력이 실패하는 경우(받는 쪽이 닫힘)를 시험한다. panic도 이중 panic도 나지 않고, 시험의 결과가 진단 출력과 무관하다. fixture의 `Drop`이 진단 출력을 하는 경로도 포함한다.
4. 감독의 실패 기록에 전송이 끝난 이유(예: QueueFull)가 원인이 보이는 꼴로 남는다. 시험으로 확인한다.
5. 감독을 쓰는 세 패키지의 기존 시험이 기대를 바꾸지 않고 통과한다. 시험 쪽 상한(케이스 30초, 회수 10초)과 폴더 규칙, 들어온 시험 이름의 확인이 그대로다.
6. 제품 소스, 매니페스트, lock의 diff가 없다. gate가 통과한다.

## 추측 금지

- MSVC와 Rust의 중단 경로(`abort`에 이르는 정확한 호출)는 조사에서 확인하지 못했다. 이 작업은 그것을 정하지 않아도 된다. 정해야 하면 공식 문서의 문장으로만 적는다.
- hilbench에 관한 내용은 없다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\brief.md`
- 보고서에 적을 것: 고친 방법과 이유, 재현 시험이 고치기 전 코드에서 실패한 출력, 남은 프로세스와 시험 폴더의 확인
- 창의 마지막 줄: `REPORT T056 r1 <커밋> gate=PASS|FAIL`

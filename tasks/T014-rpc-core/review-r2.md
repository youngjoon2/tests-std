# T014 r2 리뷰
- task: T014-rpc-core | round: 2 | reviewed_commit: 93ce81f5d325c5a8ecae48afdccc54e7c5404fcc
- main_at_review: e22c30300a2275032da09b28b9f61931de6aa76c | merge_tree: 1c4b97a197b8aa3fa58915641eb77b1a7929d7b8
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- 시작 전 여유 commit 메모리는 13.6 GiB였다. 빌드와 시험 전마다 다시 확인했고, 범위는 13.6~13.9 GiB였다.
- 시험 병합:
  - review worktree가 깨끗한 것을 확인한 뒤 `switch --detach e22c303`, `merge --no-ff --no-edit 93ce81f`을 했다. 충돌은 없다.
  - 병합 결과 트리는 `1c4b97a197b8aa3fa58915641eb77b1a7929d7b8`다.
  - r2 커밋의 부모는 r1 커밋 ce63807이다. rebase는 없다(수정 전달 "rebase: 필요 없음"과 같다).
- `diff --stat ce63807 93ce81f`: 6개 파일이고 모두 수정 가능 경로 안이다. `crates/hbs_rpc/{Cargo.toml, src/windows.rs, tests/support/mod.rs, tests/support/peer.rs, tests/transport.rs}`, `docs/interfaces/hbs_rpc.md`. `Cargo.lock`은 바뀌지 않았다.
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase e22c303…`로 돌렸고 PASS다(02:46:56~02:47:43).
  - `hbs_rpc` 시험: 단위 5, 계약 1, transport 21(6.95 s)
  - 출력은 맨 아래에 있다.
- gate, 탐침, 변이 실행이 끝날 때마다 실행 파일 경로가 `D:\hbstudio-wt\review\target\` 아래인 프로세스를 셌고 매번 0개였다.

### 수정 전달에서 정한 기대(구현을 읽기 전)

| 결함 | 고쳐졌다고 볼 조건 |
|---|---|
| F1 | OwnedTree의 `terminate`, 루트 정상 종료 뒤 `wait`·`Ended`, `run`이 전달 보장 없는 알림 하나에 기대지 않고 끝난다. 접점 문서의 종료 정책이 실제 보장과 같다 |
| F2 | 두 실행 종류 어느 쪽이든 `CREATE_NO_WINDOW`를 빼면 시험이 실패한다 |
| F3 | 루트 정상 종료 뒤 남은 Job 구성원 정리를 빼면 시험이 통과하지 않는다. kill-on-close(연결 해제)가 근거가 되면 안 된다 |
| F4 | 접점 문서가 `QueueFull` 뒤 `Ended`가 오지 않는 것을 적고, 시험이 그것을 확인한다 |
| 매니저 결정 2 | 일반 의존에 `Win32_System_Console`이 없다 |

### 소스 읽기(F1 경로, `windows.rs` 72~146행)

- 완료 포트와 `TerminateJobObject`가 없어졌다. `Job`에는 Job 핸들과 끝남 표시만 남았다.
- 순회는 다음 순서로 돈다.
  1. `JobObjectBasicProcessIdList`를 PID 한 칸짜리 구조로 조회한다.
     - `ERROR_MORE_DATA`면서 한 개가 채워진 경우만 받아들인다.
     - 그 밖의 오류는 `OperatingSystem`이다.
  2. `NumberOfAssignedProcesses == 0`이면 끝이다.
  3. 첫 PID를 `SYNCHRONIZE | QUERY_LIMITED_INFORMATION | TERMINATE`로 연다.
     - `ERROR_INVALID_PARAMETER`(사라진 PID)면 다시 조회한다.
  4. `IsProcessInJob(그 핸들, 소유 Job)`으로 소속을 확인한다. 아니면(PID 재사용) 그 프로세스를 건드리지 않고 다시 조회한다.
  5. `TerminateProcess`를 한 번 부른다.
     - `ERROR_ACCESS_DENIED`는 받아들인다. Microsoft 문서가 이미 끝난 프로세스에 대한 호출의 결과로 적은 코드다: "After a process has terminated, calls to TerminateProcess with open handles to the process fails with ERROR_ACCESS_DENIED (5) error code."
     - 그 뒤 그 핸들을 `INFINITE`로 기다린다. 같은 문서: "TerminateProcess is asynchronous … call the WaitForSingleObject function with a handle to the process."
  6. 다시 조회한다.
- 다시 보내는 요청, 타이머, 주기적 조회는 없다. 다시 조회는 구성원 하나가 끝난 사건 뒤에만 한다.
- 이 경로를 부르는 곳(`terminate`, 자식 종료 뒤 `on_exit`, `run`의 `on_exit`)은 r1과 같다. `finished` 잠금으로 두 경로가 겹쳐도 순회는 한 번이다.
- 매니저 결정 1(스레드 스냅샷의 범위)과 관련된 `resume_initial_thread`는 바뀌지 않았다(diff에 없음).

### 탐침: 순회가 기대는 OS 동작

review worktree에 임시 integration test 파일을 두고 돌린 뒤 지웠다. 커밋하지 않았다. 자식은 이 시험 실행 파일을 `CREATE_SUSPENDED | CREATE_NO_WINDOW`로 띄운 것이라 코드를 실행하지 않는다. kill-on-close Job 안에서 끝냈다.

| 확인한 것 | 이 PC(Windows 11 26200)의 결과 | 순회에 주는 뜻 |
|---|---|---|
| 정지 자식 4개를 차례로 Job에 넣고 넉넉한 버퍼로 목록을 읽음 | 목록 순서가 넣은 순서와 같다 | 가장 오래된 구성원부터 끝낸다. 순서가 보장되는지는 확인하지 않았다(F5) |
| 같은 Job을 PID 한 칸짜리 구조로 조회 | `ERROR_MORE_DATA`(0x800700EA), assigned=4, inlist=1, 첫 칸은 가장 오래된 PID | 개발자의 부분 목록 처리와 맞다 |
| 둘째 자식을 `TerminateProcess`하고, 핸들을 쥔 채 신호를 기다린 뒤 목록을 다시 읽음 | 그 PID가 목록에서 빠졌다(3개) | 끝났지만 핸들이 남은 구성원 때문에 순회가 헛돌지 않는다. reap worker가 루트의 `Child` 핸들을 쥔 채 `on_exit`를 부르는 경로가 이 경우다 |
| 정지 자식을 소유 Job에 넣은 뒤 다른 Job에 또 넣음(중첩) | 성공. 부모 Job 목록에 있고, `IsProcessInJob(부모 Job)`이 참이다 | 구성원이 자기 Job을 만드는 트리도 소속 확인에서 건너뛰어지지 않는다(헛돌지 않는다) |

### 변이(한 번에 하나, 관련 시험만, 시작 전마다 여유 메모리 확인)

| 변이 | 결과 |
|---|---|
| K20 Cooperative 실행에서 `CREATE_NO_WINDOW` 빼기(r1의 F2) | **걸림**(`both_policies_isolate_a_windowless_console_with_inheritance_control`) |
| K20b OwnedTree 실행에서 `CREATE_NO_WINDOW` 빼기 | **걸림**(같은 시험) |
| K13 루트 정상 종료 뒤 남은 구성원 정리를 빼기(r1의 F3) | **멈춤으로 드러남.** `owned_` 시험이 240 s 안에 끝나지 않았다. 시험이 연결을 쥔 채 `wait()`를 기다리므로 실패가 아니라 끝나지 않음으로 나타난다 |
| L1 `TerminateProcess`의 `ERROR_ACCESS_DENIED`를 오류로 돌려줌 | **멈춤으로 드러남**(300 s). 개발자 보고서의 두 번째 gate와 같은 경로다 |
| L4 첫 구성원 하나만 끝내고 완료로 표시 | **걸림**(`owned_tree_explicit…`의 `terminate` 직후 "모두 끝남" 단정) |
| L6 `ERROR_MORE_DATA` 부분 목록을 오류로 돌려줌 | **걸림**(같은 시험의 `terminate().unwrap()`) |

- 시간 초과한 실행은 이 스크립트가 띄운 PowerShell의 PID 하나로 그 트리만 끝냈다(`taskkill /T /F /PID`). 대역은 kill-on-close Job 안에 있어 함께 끝났다. 뒤에 남은 프로세스는 0개였다.
- 변이마다 원래 바이트로 되돌렸고 worktree는 깨끗하다.

r1에서 돌리지 않은 세 변이(수정 전달이 이 회차 리뷰어에게 맡긴 것):
- **kill-on-close 제거**: 돌리지 않았다. 읽어서 판단했다.
  - `drop`과 `owner-exit` 방식은 연결을 놓은 뒤 대역 핸들을 `INFINITE`로 기다린다. 그래서 멈춤으로 드러난다.
  - 그때 대역 트리는 Job으로 끝나지 않으므로 시험 프로세스를 끝내도 이 PC에 남는다. 남은 것을 찾아 끝내야 해서 실행하지 않았다.
- **사건 큐 한도 제거**: 돌리지 않았다. flood 대역은 계속 보내므로, 한도가 없으면 수신 쪽 메모리가 끝없이 는다(`AGENTS.md` 5절).
- **Job 등록과 재개 순서 바꾸기**: 돌리지 않았다. 재개와 등록 사이에 자식이 자손을 만드는지는 경합에 달려 있어, 시험으로 결정적으로 보일 수 없다.

### 그 밖

- **매니저 결정 2**: `cargo tree --locked -p hbs_rpc -e normal,features -i windows`의 일반 그래프에 있는 feature는 다섯 개다. `Win32_System_Console`과 `Win32_System_IO`는 없다(워크스페이스 resolver = "3"이다). Console은 `[target.'cfg(windows)'.dev-dependencies]`로 옮겨졌다.
- **보고서의 Instruction-Rev 7**: 브랜치 기준 f79d4d3의 `AGENTS.md`가 Rev 7이라 그 파일의 값을 적은 것이다. Rev 7→8의 차이를 읽었다.
  - 이 회차의 작업과 겹치는 것은 "사용자 지시" 항목에 창에 입력된 지시만 적는다는 문장이다.
  - 보고서는 배분 한 줄만 인용했으므로 Rev 8에도 맞다.
- **두 번째 gate에서 개발자가 대역 둘을 끝낸 일**(보고서 52행): 수정 전달 "범위"의 "시험이 멈추면 자기가 띄운 것만 PID로 정리하고 그 사실을 보고서에 적는다"에 해당한다.
  - PID의 출처는 대역이 쓴 `descendant.txt`이고, 실행 파일이 자기 worktree의 시험 실행 파일인지 확인했다고 적었다.
  - 이 기록은 내가 다시 확인할 수 없다.
- **F2 시험의 콘솔 확인**: `GetConsoleProcessList`는 자기 대역의 창 없는 전용 콘솔에 붙은 PID만 읽는다. 창 목록이나 창 상태를 읽지 않는다(`AGENTS.md` 3절).

## 수용 기준 대조

이번 회차에 바뀐 기준만 적는다. 나머지 기준(1~3, 5~16, 18, 19, 21, 23)은 r1 대조 그대로이고, 그 시험이 이번 gate에서 다시 통과했다.

- 4: 확인됨. K20, K20b가 걸린다.
- 17: 확인됨.
  - 세 경로(강제 종료, 핸들 놓기, 소유 프로세스 종료)와 루트 정상 종료 뒤의 정리가 시험된다.
  - 루트 정상 종료 뒤 정리는 연결을 쥔 채 시험한다.
  - 완료가 알림에 기대지 않는다.
  - 순회 방식에서 생기는 경우의 설명 부족은 F5(경미)로 적었다.
- 20: 확인됨. 리뷰 중 남은 대역이 0개였다.
- 22: 확인됨. 일반 의존 feature는 위 "그 밖"과 같다. gate 라이선스는 PASS(외부 50개)다.
- 24: 거의 다 있다. F1, F4의 문장은 고쳐졌다. 순회 방식의 경우들이 빠졌다(F5).

## 결함

F5 [경미] 위치: 아래 두 곳이다. 어긴 요구는 수용 기준 24(종료 규칙과 호출자가 가정하면 안 되는 것)와, 수정 전달 "범위"의 "접점 설명의 종료 정책이 고친 동작과 같아야 한다"이다.
- `crates/hbs_rpc/src/windows.rs:75-145`: `terminate_and_wait`의 구성원 순회
- `docs/interfaces/hbs_rpc.md` 종료 정책 표 아래의 두 단락:
  - "명시적 종료와 루트 정상 종료 뒤 정리는 같은 경로다 …"
  - "`OwnedTree`도 완료 시간의 상한을 보장하지 않는다 …"

실패 방식:
- r2는 구성원을 하나씩 끝낸다. 첫 PID를 열어 소속을 확인하고, 끝내고, 그 프로세스가 끝나기를 기다린 뒤 다시 조회한다.
- 그동안 차례가 오지 않은 구성원은 계속 실행되고 새 프로세스를 만들 수 있다. r1의 `TerminateJobObject`는 그 시점의 모든 구성원에 한 번에 종료를 걸었다. 그래서 다음 두 경우가 생긴다. 접점 문서에는 둘 다 없다.
  1. **구성원이 계속 생기는 트리.**
     - 순회는 새 구성원이 생기는 속도가 하나씩 끝내는 속도보다 느릴 때만 빈 Job에 닿는다.
     - 끝난 구성원을 다시 띄우는 프로세스가 목록에서 그것보다 뒤에 있으면, `terminate`·`wait`·`run`이 끝나지 않는다. 그동안 남은 트리도 계속 실행된다.
     - 이 PC에서는 목록이 오래된 순서였다(위 탐침). 그래서 보통의 "감독 프로세스가 일꾼을 다시 띄우는" 트리는 감독이 먼저 끝난다.
     - 그 순서를 보장하는 문장은 확인하지 못했다.
  2. **중간의 OS 오류.**
     - 어떤 구성원에서 `OpenProcess`(접근 거부 등), `IsProcessInJob`, `TerminateProcess`, 대기가 실패하면 그 자리에서 `Err`를 돌려준다.
     - 목록의 나머지 구성원은 종료 요청 없이 계속 실행된다.
     - 트리가 끝나는 것은 그 뒤 호출자가 `Connection`을 놓아 kill-on-close가 걸릴 때다.
     - 루트 정상 종료 경로에서는 이 오류가 `wait`의 결과가 된다. 하지만 남은 자손이 stdout을 쥐고 있으면 IO worker를 기다리느라 `wait` 자체가 돌아오지 않는다. L1 변이가 멈춘 것이 이 모양이다.
- 문서는 끝나지 않을 수 있는 이유로 커널의 미완료 IO 정리만 든다. "이후 남은 구성원(그 사이 생긴 자손 포함)을 처리하고 빈 Job을 확인한다"는 생성이 멈추는 경우에만 맞다. "OS 호출 실패를 정상 정리로 간주하지 않는다"는 오류 뒤 트리가 어떤 상태인지 말하지 않는다.
- 호출자(`hbs_agent`)는 이 문서를 보고 "terminate가 오류를 내면 트리는 끝났거나 끝나는 중"이라고 가정할 수 있다. 실제로는 나머지가 실행 중이다.

재현:
- 첫째 경우는 실행으로 재현하지 않았다. 계속 프로세스를 만드는 트리를 이 PC에서 띄우지 않았다.
- 둘째 경우는 L1 변이(ACCESS_DENIED를 오류로)의 멈춤이 같은 경로를 보인다.
- 근거는 코드와 위의 탐침이다.

기대: 접점 문서의 종료 규칙과 "호출자가 가정하면 안 되는 것"이 순회 방식의 실제 동작과 같다. 대상은 순회 중 남은 구성원의 실행, 계속 생기는 트리, 중간 오류 뒤의 상태다.

## 이전 결함의 상태

- **F1 [주요]: 해결.**
  - 완료 포트가 없어지고, 완료는 구성원별 프로세스 핸들의 종료 신호와 빈 목록 확인으로 정해진다.
  - Microsoft 문서가 정한 동작(`TerminateProcess`의 비동기와 ACCESS_DENIED)에 맞다. 탐침으로 확인한 OS 동작(부분 목록, 끝난 구성원의 제외, 중첩 Job)과도 맞다.
  - L4, L6이 걸리고, L1은 멈춤으로 드러난다.
  - 접점 문서의 `terminate` 행과 완료 상한 단락이 고쳐졌다. 남은 설명 부족은 F5다.
- **F2 [경미]: 해결.** 대조 자식이 부모의 창 없는 콘솔을 공유함을 먼저 보이고, 두 실행 종류의 자식이 독립 콘솔임을 확인한다. K20, K20b가 걸린다.
- **F3 [경미]: 해결.** 루트 정상 종료 + stdout을 쥔 자손을 연결을 쥔 채 확인하는 시험이 둘 생겼다(`wait`·`Ended`, `run`). K13은 이제 통과하지 않는다. 다만 실패가 아니라 끝나지 않음으로 드러난다(아래 "확인하지 못한 것"의 관찰).
- **F4 [경미]: 해결.** 공개 표면 표와 "호출자가 가정하면 안 되는 것"이 고쳐졌다. 시험이 `Fault(QueueFull)` 뒤 `None`, 회수 뒤에도 `None`을 확인한다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **실제 연동**: 실제 hilbench, AI 에이전트, node, MCP·ACP 연결. 이 PC에 없고 지시서 범위 밖이다. HC-005·155·156은 연동 미검증이다.
- **Windows 밖의 OS**: 실행하지 않았다.
- **F5의 재현**:
  - 계속 프로세스를 만드는 트리는 띄우지 않았다.
  - Job 목록 순서의 보장 여부는 문서에서 확인하지 못했다. 탐침의 결과는 이 PC 한 번의 관측이다.
- **구성원의 DACL이 소유자의 `PROCESS_TERMINATE`를 거부하는 경우의 실제 발생 여부**: 이 경우 `OpenProcess`가 실패한다. 예로 샌드박스를 쓰는 에이전트의 자식이 있다. 재현하지 않았다.
- **돌리지 않은 변이**: 위 "변이"의 세 개와 그 이유
- **판단을 매니저에게 넘기는 관찰(결함으로 세지 않음)**:
  - K13과 L1은 시험 실패가 아니라 시험이 끝나지 않는 것으로만 드러난다.
    - 그러면 gate가 실패로 끝나지 않고 멈춘다. 개발자의 두 번째 gate에서 실제로 대역 PID 둘을 손으로 끝낸 일이 이것이다.
    - 시험에 sleep과 타임아웃을 쓰지 않는 규칙(TS-6) 아래에서는 피하기 어려운 성질로 보인다.
    - 이후 프로세스 시험이 같은 모양이 될 때의 기준을 정할지는 매니저의 판단이다.
  - 접점 문서의 "PID가 이미 사라졌거나 재사용되어 다른 Job 소속이면"에서 코드의 조건은 "소유 Job 소속이 아니면"이다. 다른 Job에 들었는지는 보지 않는다. 뜻은 통한다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T014-rpc-core\brief.md -ChangeBase e22c30300a2275032da09b28b9f61931de6aa76c`, 시간은 02:46:56~02:47:43다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T014-rpc-core\brief.md; change-base=e22c30300a2275032da09b28b9f61931de6aa76c
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.43s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.38s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.95s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
[gate] START dependencies
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험이 0개인 크레이트의 줄과 명령 줄은 뺐다.)

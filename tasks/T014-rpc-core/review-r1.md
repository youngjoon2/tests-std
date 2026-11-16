# T014 r1 리뷰
- task: T014-rpc-core | round: 1 | reviewed_commit: ce638073222a07d16884dec6e6b2e31d76de0262
- main_at_review: 77acb80be25aaa302ddd885c5b931784333098f2 | merge_tree: eff0f857440c305b5dafd900e46e6e155f01fa31
- gate_on_merge: PASS | verdict: 수정 필요
- 이전 main bc81e2d 위 시험 병합(merge_tree b31563eef79ec6c4c036325a3fc55ce858342fe2)에서도 gate PASS다. 아래의 소스 읽기와 변이는 그 트리에서 했다. bc81e2d→77acb80 사이에 바뀐 경로는 `crates/hbs_catalog/**`, `docs/interfaces/hbs_catalog.md`, `docs/architecture/interfaces.md`, `docs/contracts/assumed-contract.md`이고, `crates/hbs_rpc`, `docs/interfaces/hbs_rpc.md`, `Cargo.lock`과 겹치지 않는다. 그래서 결함과 변이 결과는 그대로다.
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`. 지시서 초안은 reviewer-hbstudio-2가 썼다)

## 수행한 검증

### 시험 병합과 gate

- 시작 전 여유 commit 메모리는 13.9 GiB였다. 빌드나 시험을 시작할 때마다 다시 확인했고, 범위는 13.7~14.0 GiB였다.
- review worktree의 상태가 깨끗한 것을 확인한 뒤 `switch --detach bc81e2d`, `merge --no-ff --no-edit ce63807`을 했다.
  - 충돌은 없다.
  - 병합 결과 트리는 `b31563eef79ec6c4c036325a3fc55ce858342fe2`다.
  - 커밋의 부모는 지시서 base f79d4d3다.
- `diff --stat bc81e2d...ce63807`: 17개 파일이고 모두 수정 가능 경로 안이다. `crates/hbs_rpc/**`, `docs/interfaces/hbs_rpc.md`, `Cargo.lock`(+321)이다.
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase bc81e2d…`로 돌렸고 PASS다(02:14:12~02:15:21).
  - `hbs_rpc` 시험: 단위 4, 계약 1, transport 18(5.61 s)
  - 그 밖의 워크스페이스 시험도 모두 통과했다.
  - 출력은 맨 아래에 있다.
- gate 뒤 실행 파일 경로가 `D:\hbstudio-wt\review\target\` 아래인 프로세스는 0개였다. 아래 변이 실행 뒤에도 다시 확인했고 0개였다. 이름으로 찾지 않고 실행 파일 경로로만 걸렀다.

### 구현을 읽기 전에 지시서·문서에서 정한 기대

| 입력 | 기대 | 근거 |
|---|---|---|
| `.CmD`, `.BAT`, 상대 경로, 이름만, 없는 파일, 없는 작업 폴더 | 띄우기 전에 구분되는 거절. 받은 경로가 그대로 있음 | 지시서 기준 3, WU-2, WU-9 |
| 강제 종료하지 않는 종류의 핸들 놓기, 오류, 호출자 panic, future 취소, 줄 한도 초과, 쓰기 실패 | 어떤 경우에도 그 프로세스가 강제로 끝나지 않는다 | 기준 18, I8, HB-1, 문서 04 §5 L76~L77 |
| 강제 종료하는 종류의 강제 종료, 핸들 놓기, hbstudio 종료 | 자식과 자손이 모두 끝난다 | 기준 17, `interfaces.md` 4.9, T003 보고서 7절 8번 |
| 쓰기 실패, 응답 없음, 연결 끊김, 자식 종료 | 재전송·재시도 없음. 지어낸 취소 없음 | 기준 13·15, I7, HB-2, 문서 04 §5 L78 |
| 응답 전 stdout 닫힘 | "응답 없이 끝남". 오류 응답·성공과 구분. 마지막 응답은 빠지지 않음 | 기준 14 |
| 2^64를 넘는 정수, 긴 소수, 모르는 필드, id `"1"`과 `1` | 그대로 보존, 구분 | 기준 9·10, FB-2 |
| JSON 아님, 비 UTF-8, `jsonrpc`가 2.0이 아님, 모르는 id, 두 번째 응답, result·error 양쪽 존재/부재, 배열 | 버리지 않고 구분되는 사건 | 기준 11, FB-1, ER-2 |
| 한도를 넘는 줄 | 그 길이만큼 메모리를 쓰지 않고 오류 | 기준 12, ST-3 |
| 이 계층이 환경 변수를 읽음, 타임아웃·재시도, "hilbench" 낱말 | 없다 | 지시서 "그 밖의 제약", R3, ST-3·ST-4 |

구현과 시험을 이 기대에 대조한 결과는 아래 "수용 기준 대조"와 "결함"에 있다. 다른 것은 F1~F4다.

### 소스 읽기

- **실행**(`process.rs:59-120`).
  - 절대 경로를 확인하고, `.cmd`/`.bat`를 대소문자 무관하게 먼저 거절한다. 이어서 `.exe`가 아니면 거절하고, 파일이 있는지, 작업 폴더가 절대 경로의 폴더인지 본다.
  - 인자는 `Command::args`에 목록 그대로 넘긴다. 셸 문자열이나 `raw_arg` 표면은 없다.
  - 환경: `InheritAndOverride`와 `ExplicitOnly`(`env_clear` 뒤 준 쌍만) 둘 다 있다. 기본값이 없다(`LaunchSpec`의 필수 필드).
  - 이 계층에서 `std::env`를 읽는 곳은 없다(`src` 전체 검색).
- **종료**(`windows.rs`).
  - Cooperative: Job 없이 `CREATE_NO_WINDOW`로 띄운다(173-180). `termination_task`는 `ForceForbidden`이다(129-140).
  - OwnedTree: 다음 순서다(181-200).
    1. 비상속 kill-on-close Job과 완료 포트를 만든다.
    2. `CREATE_NO_WINDOW | CREATE_SUSPENDED`로 띄운다.
    3. `AssignProcessToJobObject`로 Job에 넣는다.
    4. 그 PID의 스레드를 재개한다.
  - `kill` 호출은 OwnedTree의 실행 실패 회수 분기(194) 하나뿐이다. Cooperative 경로에는 강제 종료 호출이 없다(`src` 전체에서 kill/Terminate 검색).
  - breakaway 허용 플래그는 없다.
- **ToolHelp**(`windows.rs:143-171`).
  - `CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)`은 시스템의 모든 스레드를 담는 스냅샷이다. 읽는 것은 항목의 소유 PID와 스레드 ID뿐이다.
  - 소유 PID가 막 띄운 정지 상태 자식인 첫 스레드 하나만 `OpenThread(THREAD_SUSPEND_RESUME)`로 열어 재개한다.
  - 프로세스 이름, 실행 파일 경로, 창을 읽지 않는다. 다른 프로세스의 스레드를 열거나 건드리지 않는다.
- **줄 처리**(`framing.rs`): 보관하는 바이트는 한도+CR 한 바이트를 넘지 않는다. 넘으면 `LineLimit`이다. LF 앞 EOF는 `UnterminatedLine`이다.
- **송신**(`rpc.rs:204-264`).
  - 쓰기 실패는 `core.end(Fault)`로 모든 대기 요청을 `NoResponse(Fault)`로 끝내고, 남은 큐를 버리고, worker가 끝난다. 다시 보내지 않는다.
  - `request`는 레지스트리 잠금을 쥔 채 큐에 넣어, 즉시 온 응답이 등록 전에 처리되는 경합이 없다.
- **수신**(`rpc.rs:157-190`, `protocol.rs`).
  - id는 문자열·숫자·null로 구분하고 숫자는 원래 토큰 그대로다.
  - 생성 id(`rpc:N`)보다 작은 번호의 응답은 `DuplicateResponse`, 그 밖은 `UnknownId`다.
  - 값은 RawValue로 보존한다.
- **연결 해제**(`rpc.rs:365-371`): stdin을 닫고 대기 요청을 `OwnerDropped`로 끝낸다. 프로세스는 건드리지 않는다. OwnedTree는 Owner가 놓이면서 Job 핸들이 닫혀 트리가 끝난다.
- **그 밖**: `unsafe`는 `src/windows.rs` 안에만 있다. 손으로 선언한 FFI(`extern`, `#[link]`)는 없다. windows 크레이트는 `=0.62.2`이고 lock도 0.62.2다. 크레이트 소스와 시험에 "hilbench"라는 낱말이 없다. 타이머, 재시도, sleep이 없다.

### 시험 읽기

- sleep이 없다. 기다림은 대역 PID의 프로세스 핸들(`WaitForSingleObject`)과 이름 있는 사건(`Local\rpc-fixture-<자기 PID>-<번호>`)으로 한다.
- 대역은 같은 integration test 실행 파일을 `--exact support::peer::entry`로 다시 띄운 것이다. 쓰는 곳은 `target/rpc-tests/` 아래뿐이다(`tests/support/mod.rs:23`). 다른 앱이나 셸을 띄우지 않는다.
- 제품 라이브러리 소스에 `RPC_FIXTURE`나 peer 흔적이 없다(`src` 검색).

### TS-1: 변이 (한 번에 하나, 관련 시험만 실행, 시작 전마다 여유 메모리 확인)

| 변이 | 결과 |
|---|---|
| K1 Cooperative도 kill-on-close Job 경로로 띄움 | 걸림(Cooperative 시험 2개) |
| K4 메시지마다 두 번 씀 | 걸림(`requests_are_sent_once…`) |
| K5 `close_stdin`이 취소 알림을 지어내 보냄 | 걸림(같은 시험) |
| K7 `ExplicitOnly`에서 `env_clear` 빼기 | 걸림(`argv_unicode…`) |
| K8 숫자 id를 문자열 id로 읽음 | 걸림(`duplex…`) |
| K9 `.cmd`/`.bat` 거절 빼기 | 걸림(`rejects_launch…`) |
| K16 종료 코드를 부호 있는 32비트로 둠 | 걸림(`captures_bytes…`) |
| K17 CRLF의 CR 제거 빼기 | 걸림(단위 `bounded_frames_and_endings`) |
| K18 두 번째 응답을 `UnknownId`로 | 걸림(`malformed_input…`) |
| K19 stdout EOF 이유를 `OwnerDropped`로 | 걸림(시험 2개) |
| **K20 Cooperative 실행에서 `CREATE_NO_WINDOW` 빼기** | **살아남음 → F2** |
| **K13 OwnedTree 루트의 정상 종료 뒤 남은 Job 구성원 정리를 빼기** | **살아남음 → F3** |

멈출 수 있는 변이는 돌리지 않았다. 사건 큐 한도 제거, kill-on-close 제거, Job 등록과 재개 순서 바꾸기가 그것이다("확인하지 못한 것"). 변이마다 원래 바이트로 되돌렸고 worktree는 깨끗하다.

## 수용 기준 대조

1. 확인됨. 인자 목록, 특수 문자, 빈 문자열, BMP 밖 문자를 대역이 돌려준다.
2. 확인됨. 한글·공백·이모지 경로와 작업 폴더에서 동작한다.
3. 확인됨. K9가 걸렸다.
4. 부분 확인. 코드는 두 종류 모두 `CREATE_NO_WINDOW`다. 시험은 이 환경에서 그 플래그를 잡지 못한다(F2).
5. 확인됨. 두 정책이 시험된다. `ExplicitOnly`에서 자식에 보인 것은 준 두 쌍뿐이다. K7이 걸렸다.
6. 확인됨. stdout과 stderr를 분리하고, stderr는 사건과 캡처로 받는다.
7. 확인됨. 빈 stdout, 비 UTF-8, 4와 0xffffffff가 원래 값 그대로다. 캡처 한도는 명시 오류다. K16이 걸렸다.
8. 확인됨. 순서가 뒤바뀐 응답, 알림, 상대 요청에 대한 응답이 시험된다.
9. 확인됨. K8이 걸렸다.
10. 확인됨. 같은 키가 둘 있는 JSON 객체는 `fields()`에서 마지막 값만 남는다. `raw()`에는 둘 다 남고, 접점 문서가 이 사실을 적었다.
11. 확인됨. 경우마다 계속인지 끝인지가 문서 표에 있다. K18이 걸렸다.
12. 확인됨. 코드상 보관 바이트는 한도+1 이하이고, 단위 시험이 작은 한도로 확인한다. K17이 걸렸다.
13. 확인됨. K4·K5가 걸렸다.
14. 확인됨. 마지막 응답은 stdout EOF까지 읽은 뒤 완료한다. K19가 걸렸다.
15. 확인됨. 응답 future를 놓아도 아무것도 보내지 않는다. 수신 기록 전체를 대조한다.
16. 확인됨. 종료 정책이 `LaunchSpec`의 필수 값이다.
17. 부분 확인.
    - 확인한 것: 강제 종료, 핸들 놓기, 소유 프로세스 종료의 세 경로에서 자식과 손자가 끝나는 것을 시험이 PID 핸들로 확인한다.
    - 미충족(F1): 종료가 "끝났다"를 알리는 완료가 전달 보장 없는 알림에만 기댄다.
    - 시험 없음(F3): 루트 정상 종료 뒤의 정리를 고정하는 시험이 없다.
18. 확인됨. 핸들 놓기, stdin 닫기, 호출자 panic, run future 취소, 줄 한도 초과, 쓰기 실패, stdout 닫힘 뒤에도 Cooperative 대역이 살아 있다. K1이 걸렸다.
19. 확인됨.
20. 확인됨. 리뷰 중 gate와 변이 실행 뒤 남은 대역이 0개였다.
21. 확인됨. 대역은 integration test 안에만 있다. bin/example/build script target이 없다. 라이브러리 소스에 대역 흔적이 없다.
22. 확인됨. `cargo tree --locked -p hbs_rpc -e normal --depth 1`의 직접 의존은 futures 0.3.31, serde_json 1.0.154, windows 0.62.2 셋이다. gate 라이선스 PASS(외부 50개).
23. 확인됨. 모든 transport 시험이 future와 stream으로 기다린다.
24. 부분 확인. 거의 다 있다. 다만 종료 정책 표가 OwnedTree 종료의 완료를 보장처럼 적고(F1), `Events`의 마지막 사건 설명이 한 경우와 어긋난다(F4).

## 결함

F1 [주요] 위치:
- `crates/hbs_rpc/src/windows.rs:85-114`(`terminate_and_wait`가 완료 포트에서 `INFINITE`로 `ACTIVE_PROCESS_ZERO`만 기다림)
- 이를 부르는 곳: `rpc.rs:521-528`(자식 종료 뒤 `on_exit`), `rpc.rs:359-363`(`terminate`), `process.rs:188-196`(`run`의 `on_exit`)
- `docs/interfaces/hbs_rpc.md` "두 종료 정책" 표의 `terminate`·"자식의 정상 종료" 행

어긴 요구: 수용 기준 17("(가)를 강제로 끝내면 자식과 그 자손이 모두 끝난다", 핸들을 놓을 때와 hbstudio가 끝날 때의 동작을 정해 적는다), 수용 기준 24(종료 규칙과 호출자가 가정하면 안 되는 것).

실패 방식:
- OwnedTree의 종료가 "끝났다"로 완료되는 유일한 조건은 Job 완료 포트의 `JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO`(코드의 `message == 4`) 알림이다.
- Microsoft 문서는 이 알림의 전달을 보장하지 않는다고 적는다. JOBOBJECT_ASSOCIATE_COMPLETION_PORT 비고(https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_associate_completion_port): "except for limits set with the JobObjectNotificationLimitInformation information class, messages are intended only as notifications and their delivery to the completion port is not guaranteed. The failure of a message to arrive at the completion port does not necessarily mean that the event did not occur." `ACTIVE_PROCESS_ZERO`는 그 예외가 아니다.
- 이 알림이 오지 않으면 다음이 영영 끝나지 않는다.
  - `Connection::terminate().await`
  - 루트가 정상 종료한 뒤의 reap worker. 그래서 `wait().await`, `Events`의 `Ended`도 오지 않는다.
  - OwnedTree `run().await`
- 이 계층에는 타임아웃이 없으므로(지시서 범위 밖 "타임아웃, 재시도, 재연결") 다른 경로로 끝날 길이 없다.
- 그동안 reap worker는 `Weak`를 올려 쥔 `Arc<Job>`을 잡고 있다(`windows.rs:122-127`). 그래서 연결을 놓아도 Job 핸들과 worker 스레드가 남는다. 프로세스 자체는 `TerminateJobObject`로 이미 끝났을 수 있다.
- 접점 문서는 이 완료를 조건 없이 적었고("Job 전체 종료와 정리를 기다린다", "남아 있는 Job 구성원도 종료·회수한 뒤 완료"), 호출자가 가정하면 안 되는 것에 이 가능성이 없다.

재현: 알림 유실은 강제로 일으킬 수 없어 실행으로 재현하지 않았다. 위 근거는 코드와 OS 문서다. 포트를 Job이 비어 있을 때 연결한 점(문서가 권하는 방식)은 지켜져 있다. 남는 것은 OS가 보장하지 않는 전달이다.

기대: OwnedTree의 종료 완료(`terminate`, `wait`, `run`)가 OS가 전달을 보장하지 않는 알림 하나에만 기대지 않는다. 그리고 접점 문서의 종료 정책 설명이 실제 보장과 같다.

F2 [경미] 위치: `crates/hbs_rpc/tests/transport.rs` `argv_unicode_environment_and_hidden_console`(대역이 `GetConsoleWindow()`의 결과를 보고하고 `value["console"] == false`를 확인), `tests/support/peer.rs:53`. 어긴 요구: TS-1, 수용 기준 4.

실패 방식:
- Cooperative 실행에서 `CREATE_NO_WINDOW`를 빼도(`windows.rs:176`의 플래그를 0으로. 변이 K20) 이 시험이 통과한다.
- 이 PC에서 세션들이 gate를 돌리는 환경에서는 시험 실행기에 보이는 콘솔 창이 없다. 그래서 플래그가 없어도 대역의 `GetConsoleWindow()`가 null이다.
- 시험이 콘솔 창 없음을 단정하지만, 그 단정이 실패할 수 있는 조건(부모에게 콘솔 창이 있음)이 이 환경에 없다.
- 제품(콘솔 없는 GUI)에서 이 플래그가 빠지면 자식마다 콘솔 창이 뜬다(WU-3).

지금 코드는 두 종류 모두 플래그를 붙인다.

F3 [경미] 위치: `crates/hbs_rpc/src/windows.rs:122-128`(`on_exit`: OwnedTree 루트가 스스로 끝난 뒤 남은 Job 구성원을 끝내고 회수), 접점 문서 "두 종료 정책" 표의 "자식의 정상 종료" 행. 어긴 요구: TS-1, 수용 기준 17.

실패 방식:
- `on_exit`가 아무것도 하지 않게 바꿔도(변이 K13) transport 시험 18개가 모두 통과한다.
- OwnedTree 루트가 정상 종료하면서 자손이 살아 있는 경우를 띄우는 시험이 없다. T003에서 관측한 바로 그 상황이다: 어댑터가 끝나도 CLI와 자손이 남았다.
- 이 정리가 빠지면 자손은 연결을 놓을 때까지 남는다. 그 자손이 stdout을 쥐고 있으면 `wait()`도 끝나지 않는다.

지금 코드는 정리한다.

F4 [경미] 위치: `docs/interfaces/hbs_rpc.md` 공개 표면 표의 `Events` 행("`Message`, `Stderr(Vec<u8>)`, `Fault(Error)`, 마지막 `Ended(EndReason)`"), `crates/hbs_rpc/src/rpc.rs:147-155`, `src/queue.rs`의 `finish`. 어긴 요구: 수용 기준 24(접점 설명이 동작과 같아야 한다).

실패 방식:
- 사건 큐가 넘치거나 `Events`를 놓은 뒤 사건이 오면, `core.event`가 `finish(Event::Fault(QueueFull))`로 스트림을 닫는다.
- 그 뒤 reap worker의 `finish(Event::Ended(..))`는 이미 닫혀 있어 무시된다(`queue.rs` `finish`의 `if state.closed { return; }`). 그래서 이 경우 스트림의 마지막 항목은 `Fault`이고 `Ended`는 오지 않는다.
- 같은 문서의 오류 표("기존 큐 뒤 예약된 마지막 오류 사건 하나")는 이것과 맞지만, 공개 표면 표는 항상 `Ended`로 끝난다고 읽힌다.
- 표면 표를 믿고 `Ended`를 연결 종료의 신호로 기다리는 호출자는 이 경우를 놓친다.

## 이전 결함의 상태

1회차.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **실제 연동**: 실제 hilbench, AI 에이전트, node, MCP·ACP 연결. 이 PC에 없고 지시서 범위 밖이다. HC-005·155·156은 연동 미검증이다.
- **Windows 밖의 OS**: 실행하지 않았다(OwnedTree는 실행 전에 `UnsupportedTreeTermination`. 코드로 확인).
- **F1의 알림 유실**: 실행으로 재현할 수 없다.
- **돌리지 않은 변이와 그 이유**:
  - 사건 큐 한도 제거, kill-on-close 제거: 시험이 끝없이 기다리거나 대역이 남을 수 있다.
  - Job 등록과 재개 순서 바꾸기: 결과가 경합에 달려 있다.
- **보통의 콘솔 창에서 시험을 돌렸을 때 F2의 시험이 플래그 누락을 잡는지**: 이 환경에 그런 콘솔이 없다.
- **worker 스레드 생성 실패**: 재현하지 않았다. 코드상 오류를 반환한다.
- **판단을 매니저에게 넘기는 관찰(결함으로 세지 않음)**:
  - ToolHelp 스냅샷은 시스템의 모든 스레드 항목(스레드 ID, 소유 PID)을 읽는다. 이름·경로·창은 읽지 않고, 자기 자식의 첫 스레드 하나만 연다. `AGENTS.md` 3절이 금지하는 것(이름으로 찾기, 창 열거, 다른 프로세스 끝내기)에는 들지 않는다고 판단했다.
  - `Win32_System_Console` feature는 시험의 대역만 쓰지만 일반 의존에 켜져 있다. 제품 코드는 그 바인딩을 부르지 않는다.
  - 호출자가 `Events`를 계속 읽지 않으면 사건 16개(예: 4 KiB stderr 조각 16개)에서 전송이 끝난다. 프로세스는 끝내지 않는다. 문서에 적혀 있지만, `hbs_hilbench`(MCP 서버의 stderr)와 `hbs_agent`의 설계에서 중요하다.
  - Cooperative 자식이 EOF를 무시하거나 자손이 파이프를 쥐면 `wait`/`run`이 끝나지 않는다. 문서에 적혀 있고 지시서가 허용한 동작이다.

## gate 출력

main 77acb80 위 시험 병합(merge_tree eff0f857…)에서 main 사본 `D:\hbstudio\tools\gate.ps1`을 돌렸다. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T014-rpc-core\brief.md -ChangeBase 77acb80be25aaa302ddd885c5b931784333098f2`이고, 시간은 02:26:15~02:27:01이다. 시작 전 여유 메모리는 13.7 GiB였다. 끝난 뒤 남은 프로세스는 0개다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T014-rpc-core\brief.md; change-base=77acb80be25aaa302ddd885c5b931784333098f2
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
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.11s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.33s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.81s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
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

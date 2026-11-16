# T014 r2 수정 전달
- task: T014-rpc-core | round: 2 | based_on: review-r1.md
- rebase: 필요 없음

r1에서 확인된 것: 시험 병합에 충돌이 없고 gate가 통과한다. 수용 기준 24개 가운데 4, 17, 24가 부분 확인이고 나머지는 확인됐다. 강제 종료하지 않는 종류가 어떤 경로로도 강제 종료되지 않는 것, 한 번만 보내는 것, 값 보존, 실행 규칙은 변이 시험까지 통과했다. 이 회차는 아래 결함 넷을 고친다.

## 반드시 고칠 결함
> F1 [주요] 위치:
> - `crates/hbs_rpc/src/windows.rs:85-114`(`terminate_and_wait`가 완료 포트에서 `INFINITE`로 `ACTIVE_PROCESS_ZERO`만 기다림)
> - 이를 부르는 곳: `rpc.rs:521-528`(자식 종료 뒤 `on_exit`), `rpc.rs:359-363`(`terminate`), `process.rs:188-196`(`run`의 `on_exit`)
> - `docs/interfaces/hbs_rpc.md` "두 종료 정책" 표의 `terminate`·"자식의 정상 종료" 행
>
> 어긴 요구: 수용 기준 17("(가)를 강제로 끝내면 자식과 그 자손이 모두 끝난다", 핸들을 놓을 때와 hbstudio가 끝날 때의 동작을 정해 적는다), 수용 기준 24(종료 규칙과 호출자가 가정하면 안 되는 것).
>
> 실패 방식:
> - OwnedTree의 종료가 "끝났다"로 완료되는 유일한 조건은 Job 완료 포트의 `JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO`(코드의 `message == 4`) 알림이다.
> - Microsoft 문서는 이 알림의 전달을 보장하지 않는다고 적는다. JOBOBJECT_ASSOCIATE_COMPLETION_PORT 비고(https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_associate_completion_port): "except for limits set with the JobObjectNotificationLimitInformation information class, messages are intended only as notifications and their delivery to the completion port is not guaranteed. The failure of a message to arrive at the completion port does not necessarily mean that the event did not occur." `ACTIVE_PROCESS_ZERO`는 그 예외가 아니다.
> - 이 알림이 오지 않으면 다음이 영영 끝나지 않는다.
>   - `Connection::terminate().await`
>   - 루트가 정상 종료한 뒤의 reap worker. 그래서 `wait().await`, `Events`의 `Ended`도 오지 않는다.
>   - OwnedTree `run().await`
> - 이 계층에는 타임아웃이 없으므로(지시서 범위 밖 "타임아웃, 재시도, 재연결") 다른 경로로 끝날 길이 없다.
> - 그동안 reap worker는 `Weak`를 올려 쥔 `Arc<Job>`을 잡고 있다(`windows.rs:122-127`). 그래서 연결을 놓아도 Job 핸들과 worker 스레드가 남는다. 프로세스 자체는 `TerminateJobObject`로 이미 끝났을 수 있다.
> - 접점 문서는 이 완료를 조건 없이 적었고("Job 전체 종료와 정리를 기다린다", "남아 있는 Job 구성원도 종료·회수한 뒤 완료"), 호출자가 가정하면 안 되는 것에 이 가능성이 없다.
>
> 재현: 알림 유실은 강제로 일으킬 수 없어 실행으로 재현하지 않았다. 위 근거는 코드와 OS 문서다. 포트를 Job이 비어 있을 때 연결한 점(문서가 권하는 방식)은 지켜져 있다. 남는 것은 OS가 보장하지 않는 전달이다.
>
> 기대: OwnedTree의 종료 완료(`terminate`, `wait`, `run`)가 OS가 전달을 보장하지 않는 알림 하나에만 기대지 않는다. 그리고 접점 문서의 종료 정책 설명이 실제 보장과 같다.
>
> F2 [경미] 위치: `crates/hbs_rpc/tests/transport.rs` `argv_unicode_environment_and_hidden_console`(대역이 `GetConsoleWindow()`의 결과를 보고하고 `value["console"] == false`를 확인), `tests/support/peer.rs:53`. 어긴 요구: TS-1, 수용 기준 4.
>
> 실패 방식:
> - Cooperative 실행에서 `CREATE_NO_WINDOW`를 빼도(`windows.rs:176`의 플래그를 0으로. 변이 K20) 이 시험이 통과한다.
> - 이 PC에서 세션들이 gate를 돌리는 환경에서는 시험 실행기에 보이는 콘솔 창이 없다. 그래서 플래그가 없어도 대역의 `GetConsoleWindow()`가 null이다.
> - 시험이 콘솔 창 없음을 단정하지만, 그 단정이 실패할 수 있는 조건(부모에게 콘솔 창이 있음)이 이 환경에 없다.
> - 제품(콘솔 없는 GUI)에서 이 플래그가 빠지면 자식마다 콘솔 창이 뜬다(WU-3).
>
> 지금 코드는 두 종류 모두 플래그를 붙인다.
>
> F3 [경미] 위치: `crates/hbs_rpc/src/windows.rs:122-128`(`on_exit`: OwnedTree 루트가 스스로 끝난 뒤 남은 Job 구성원을 끝내고 회수), 접점 문서 "두 종료 정책" 표의 "자식의 정상 종료" 행. 어긴 요구: TS-1, 수용 기준 17.
>
> 실패 방식:
> - `on_exit`가 아무것도 하지 않게 바꿔도(변이 K13) transport 시험 18개가 모두 통과한다.
> - OwnedTree 루트가 정상 종료하면서 자손이 살아 있는 경우를 띄우는 시험이 없다. T003에서 관측한 바로 그 상황이다: 어댑터가 끝나도 CLI와 자손이 남았다.
> - 이 정리가 빠지면 자손은 연결을 놓을 때까지 남는다. 그 자손이 stdout을 쥐고 있으면 `wait()`도 끝나지 않는다.
>
> 지금 코드는 정리한다.
>
> F4 [경미] 위치: `docs/interfaces/hbs_rpc.md` 공개 표면 표의 `Events` 행("`Message`, `Stderr(Vec<u8>)`, `Fault(Error)`, 마지막 `Ended(EndReason)`"), `crates/hbs_rpc/src/rpc.rs:147-155`, `src/queue.rs`의 `finish`. 어긴 요구: 수용 기준 24(접점 설명이 동작과 같아야 한다).
>
> 실패 방식:
> - 사건 큐가 넘치거나 `Events`를 놓은 뒤 사건이 오면, `core.event`가 `finish(Event::Fault(QueueFull))`로 스트림을 닫는다.
> - 그 뒤 reap worker의 `finish(Event::Ended(..))`는 이미 닫혀 있어 무시된다(`queue.rs` `finish`의 `if state.closed { return; }`). 그래서 이 경우 스트림의 마지막 항목은 `Fault`이고 `Ended`는 오지 않는다.
> - 같은 문서의 오류 표("기존 큐 뒤 예약된 마지막 오류 사건 하나")는 이것과 맞지만, 공개 표면 표는 항상 `Ended`로 끝난다고 읽힌다.
> - 표면 표를 믿고 `Ended`를 연결 종료의 신호로 기다리는 호출자는 이 경우를 놓친다.

## 매니저 결정 (리뷰가 판단을 넘긴 것)

1. **스레드 스냅샷.** 정지 상태로 띄운 자기 자식의 스레드를 찾으려고 시스템의 스레드 스냅샷을 읽는 것은 금지 사항이 아니다. 읽는 것은 지금처럼 스레드 ID와 소유 PID뿐이어야 하고, 여는 것은 자기 자식의 스레드뿐이어야 한다. 프로세스 이름, 실행 파일 경로, 창은 읽지 않는다. r2에서 이 범위를 넓히지 않는다.
2. **시험만 쓰는 feature.** `windows` 크레이트의 feature 가운데 제품 코드가 부르지 않는 것(리뷰가 든 `Win32_System_Console`)은 일반 의존에 켜지 않는다. 시험이 필요하면 개발 의존에서 켠다. 고친 뒤의 일반 의존 feature 목록과, 각 feature를 제품 코드의 어디가 쓰는지를 보고서에 적는다.

## 기각하거나 보류한 것과 이유

- 기각한 것은 없다. F2~F4는 경미하지만 같은 회차에서 함께 고친다.
- 타임아웃과 재시도를 이 계층에 넣지 않는다는 지시서의 범위는 그대로다(ST-3, I7). F1을 그 범위 안에서 푼다. 범위 안에서 풀 수 없다고 판단하면 멈추고, 이유와 근거를 보고서에 적어 묻는다.
- 리뷰가 돌리지 않은 변이(사건 큐 한도 제거, kill-on-close 제거, Job 등록과 재개 순서 바꾸기)는 리뷰어가 r2 리뷰에서 판단한다. 개발자가 할 일이 아니다.
- 호출자가 `Events`를 읽지 않으면 사건 16개에서 전송이 끝나는 것과, 강제 종료하지 않는 자식이 EOF를 무시하면 `wait`와 `run`이 끝나지 않는 것은 지시서가 허용한 동작이다. 바꾸지 않는다. 설명 문서에 적힌 그대로 둔다.

## 범위

- 위 결함 넷과 매니저 결정 2. 그 밖의 변경은 하지 않는다. 공개 표면을 바꿔야 하면 보고서 "접점" 절에 전과 후로 적는다.
- 접점 설명 `docs/interfaces/hbs_rpc.md`의 종료 정책과 `Events` 설명이 고친 동작과 같아야 한다. 호출자가 가정하면 안 되는 것에 빠진 것이 있으면 넣는다.
- 수정 가능 경로와 제약은 지시서(`D:\hbstudio-wt\coord\tasks\T014-rpc-core\brief.md`)와 같다. `Cargo.lock`은 feature를 옮기면서 바뀌는 만큼만 바뀐다.
- 브랜치는 r1과 같은 `task/T014-rpc-core`다. 보고한 커밋 `ce638073222a07d16884dec6e6b2e31d76de0262` 위에 새 커밋으로 쌓는다.
- 시험은 지금처럼 sleep 없이 사건으로 기다리고, 시험이 띄운 대역은 하나도 남지 않아야 한다. 시험이 멈추면 자기가 띄운 것만 PID로 정리하고 그 사실을 보고서에 적는다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. 이 PC는 메모리 여유가 적다(`AGENTS.md` 5절).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T014-rpc-core\report-r2.md (형식은 r1과 같다. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T014-rpc-core\brief.md`
- 창의 마지막 줄: `REPORT T014 r2 <커밋> gate=PASS|FAIL`

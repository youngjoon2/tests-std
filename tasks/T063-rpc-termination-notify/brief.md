# T063 전송 종료의 통지: 사건 없이 끝난 연결도 관측자를 깨운다 (`hbs_rpc`, `hbs_hilbench`, `hbs_project`)
- task: T063-rpc-termination-notify | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T063-rpc-termination-notify | base: main@2425ea4f35cab566460e2c3e77c682f85a52a76c | Instruction-Rev: 10

T061 r2의 수용 기준 16에 남은 한 경우를 끝낸다(`D:\hbstudio-wt\coord\tasks\T061-model-services\report-r2.md`의 "지시서와 다른 점, 남은 것"). 실행 패널을 만들기 전에 필요하다.

## 문제

- **지금의 동작**(T061 보고서가 코드 자리와 함께 적었다)
  1. `hbs_rpc`의 `Core::end`(`src/rpc.rs`)는 종료 이유를 처음 한 번 저장하고, 미결 요청의 답만 깨운다.
  2. stdout EOF는 `end(EndReason::StdoutClosed)`를 부르지만 사건을 보내지 않는다.
  3. `Event::Ended`는 회수 스레드가 자식의 종료와 읽기 스레드들의 join을 기다린 뒤에 나온다. 자식이나 stderr가 살아 있으면 오지 않는다.
  4. `Connection::end_reason()`과 `hbs_hilbench`의 `Session::end_reason()`(`src/session.rs`)은 동기 getter뿐이다. 값이 바뀌기를 기다리는 표면이 없다.
- **결과.** 응답을 기다리는 요청도 다른 사건도 없을 때 stdout만 닫히면, `hbs_project`의 `RunService`(T061)는 스냅샷을 다시 준비하라는 신호를 받지 못한다.
  - `RunObserver::connection()`을 직접 읽으면 끊김이 보인다. 그러나 화면의 상태는 "연결됨"에 머문다.
  - T061의 임시 진단 출력: `observer=Disconnected(Transport(StdoutClosed)); gpui=Connected`
  - 접점 2 문서 10.6절이 이것을 "남은 통지 한계"로 적었다.
- **왜 중요한가.** hilbench가 stdout을 닫고 남아 있는 경우의 끊김이 화면에 보이지 않는다. 사용자는 끊긴 연결을 살아 있는 것으로 보고 기다린다. 연결 끊김과 job 상태를 가르는 규칙(HC-108, `ux.md`, T053 결정 7)이 화면에서 지켜지지 않는다.

## 목표

1. `hbs_rpc`: 연결의 종료 이유가 정해지면, 사건 스트림·자식 종료·미결 요청과 무관하게 그것을 기다리는 쪽이 깨어난다.
2. `hbs_hilbench`: MCP 세션이 같은 신호를 넘긴다.
3. `hbs_project`: `RunService`가 그 신호를 받아 연결 상태를 포그라운드에 게시하고 알린다.
4. 세 접점 문서를 고친다. 접점 2 문서 10.6절의 "남은 통지 한계"를 지운다.

## 매니저 결정

1. **무엇을 알리는가.** 연결의 종료 이유가 처음 정해지는 순간이다. 원인은 무엇이든 같다: stdout EOF, 읽기·쓰기 실패, 수신 큐 넘침(`QueueFull`), 회수의 오류 등. 신호가 주는 값은 그때 `end_reason()`이 주는 값과 같다.
2. **사건 스트림과 따로 둔다.** `Events`를 소비하지 않거나 놓았어도 신호는 온다. 이유: 관측자가 사건 구동에 기대면, 사건 큐가 넘치거나 스트림을 놓은 경우에 같은 한계가 다시 생긴다.
3. **기존 사건의 약속은 그대로다.** `Ended`가 회수 뒤의 마지막 사건이라는 것, 메시지·`Fault`의 넘침 규칙, stderr의 누락 계수(T057)를 바꾸지 않는다. 신호를 받았다고 프로세스가 끝났거나 `Ended`가 곧 온다는 뜻이 아니다.
4. **놓친 깨움이 없다.** 이미 끝난 뒤에 기다리기 시작해도 바로 같은 이유를 받는다. 여러 관측자가 각자 깨어날 수 있다.
5. **관측은 수명을 늘리지 않는다.** 신호를 쥐고 있어도 연결, 세션, 프로세스의 회수가 늦어지지 않는다(T053의 monitor와 같은 성질).
6. **폴링과 타이머가 없다**(PF-4). 깨움으로만 한다. 새 스레드가 필요하면 그 이유와 수명을 보고서에 적는다.
7. **`hbs_hilbench`는 세션의 신호를 그대로 넘긴다.** 값을 해석하거나 다른 상태로 바꾸지 않는다. CLI 조회(한 번 실행하고 끝나는 요청)에는 해당하지 않는다.
8. **`hbs_project`는 이 신호를 `RunService`의 기존 변경 통지(`RunChanges`)에 잇는다.** 연결 끊김은 연결 상태만 바꾸고 job 상태를 바꾸지 않는다(T053 결정 7). 게시 순서와 합치기(10.6절)는 그대로다.
9. **`hbs_agent`의 ACP 연결은 이번에 잇지 않는다.** 지금 쓰는 곳이 없다. 같은 신호를 쓸 수 있게 되는 것으로 둔다.
10. **표면의 모양**(future, 구독, 핸들)은 네가 정한다. 공개 표면을 더하거나 바꾸면 세 문서와 보고서 "접점" 절에 전과 후를 적는다.

## 필독

- `AGENTS.md` (Instruction-Rev 10. 4절의 규칙 3, 5절, 8절, 9절)
- `D:\hbstudio-wt\coord\tasks\T061-model-services\report-r2.md`("지시서와 다른 점, 남은 것", "매니저에게 요청")
- `docs\interfaces\hbs_rpc.md`: 공개 표면의 `end_reason`, 실패 표, `Events`가 끝나는 방식, 호출자가 가정하면 안 되는 것
- `docs\interfaces\hbs_hilbench.md` 9.1절(세션의 소유와 사건 구동)
- `docs\interfaces\hbs_project.md` 9절(실행 상태), 10.6절(실행 서비스의 수명·통지와 남은 한계)
- `docs\architecture\interfaces.md` 4.10
- `docs\architecture\quality-rules.md` PF-4, TS-1·TS-6·TS-11·TS-12
- 코드: `crates\hbs_rpc\src\rpc.rs`(`Core::end`, 읽기·회수 스레드), `crates\hbs_rpc\src\mcp\`(MCP 클라이언트가 연결을 감싸는 곳), `crates\hbs_hilbench\src\session.rs`, `crates\hbs_project\src\run\backend.rs`·`events.rs`(monitor), `crates\hbs_project\src\run_service.rs`

## 제약

### 수정 가능 경로
- crates/hbs_rpc/**
- crates/hbs_hilbench/**
- crates/hbs_project/**
- docs/interfaces/hbs_rpc.md
- docs/interfaces/hbs_hilbench.md
- docs/interfaces/hbs_project.md
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbs_hilbench/Cargo.toml (아래 승인된 의존을 쓸 때만)
- Cargo.lock (hbs_hilbench 항목의 의존 목록에 futures 한 줄. 아래 승인된 의존을 쓸 때만)
- docs/interfaces/hbs_rpc.md (종료 통지의 표면과 보장)
- docs/interfaces/hbs_hilbench.md (세션의 종료 신호 전달)
- docs/interfaces/hbs_project.md (10.6절의 한계를 지우고 연결을 적는다)

### 접점
- 쓰는 접점: 프로세스·JSON-RPC 바닥(접점 10), hilbench 클라이언트(접점 7의 세션), 모델 계층(접점 2의 실행 상태와 gpui 서비스)
- 제안할 접점: 접점 10의 종료 통지, 접점 7의 그 전달. 세 접점 모두 확정된 표면에 더하는 변경이다. 보고서 "접점" 절에 전과 후를 적는다.

### 승인된 의존성 변경
- `hbs_hilbench`가 전달에 필요하면 일반 의존에 `futures`(=0.3.34, 기본 기능 없이 `std`)를 더할 수 있다. 이미 lock에 있는 판이다. 필요 없으면 더하지 않는다.
- `hbs_rpc`와 `hbs_project`는 이미 `futures`를 쓴다. 그 밖의 외부 패키지와 워크스페이스 의존은 더하지 않는다.

### 범위 밖
- 실행 패널과 그 조작(시작·취소·조회 반복·재연결의 화면 연결)
- `hbs_agent`의 ACP 연결(결정 9)
- 사건 스트림의 순서·끝·넘침 규칙의 변경(결정 3)
- `interfaces.md` 4.10의 문장. 바꿀 문장을 보고서에 제안하면 매니저가 병합 때 고친다.

### 그 밖의 제약
- **종료 정책은 그대로다.** `Cooperative`는 이 계층의 어떤 경로로도 강제 종료되지 않는다(HB-1). 신호를 받았다고 프로세스를 끝내지 않는다.
- **시험은 결정적이다.**
  - `hbs_rpc`: 가짜 상대가 stdout만 닫고, 자식과 stderr를 연 채로 신호를 기다린다. 시험이 상대를 놓아줄 때까지 `Ended`가 오지 않는 상태를 만든다(T057의 신호 장벽과 같은 방식). sleep과 시각에 기대지 않는다(TS-6).
  - `hbs_project`: T061의 임시 진단과 같은 상황(대기 요청도 다른 사건도 없이 종료 이유만 바뀜)을 gpui의 창 없는 시험으로 만든다. 가짜 백엔드가 신호를 낸다.
  - 자식 프로세스의 답이나 사건을 기다리는 시험은 T040·T056의 감독 아래에서 돈다(TS-11). 시험 폴더는 TS-12를 따른다.
- **hilbench를 찾거나 실행하지 않는다.** 시험은 각 패키지의 test-only 가짜 상대로 한다.
- gate와 시험은 PowerShell 도구에서 직접 돌린다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다. gpui가 든 빌드는 `-j 4`로 한다.
- 접점의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 기대값 옆에 근거(결정 번호, 문서 절)를 적는다.

`hbs_rpc`

1. 가짜 상대가 stdout만 닫고 자식과 stderr를 연 채로 남는다. 대기 요청이 없고 시험이 `Events`를 소비하지 않는다. 이때 종료 신호가 와서 `StdoutClosed`를 준다. 상대를 놓아주기 전이라 `Ended`는 아직 없다. `Cooperative`와 `OwnedTree`에서 각각 확인한다(결정 1·2).
2. `Events`를 먼저 놓은 경우에도 1과 같다(결정 2).
3. 다른 끝 이유에서도 신호가 오고, 값이 `end_reason()`과 같다. 적어도 메시지 넘침의 `QueueFull`에서 확인한다(결정 1).
4. 끝난 뒤에 기다리기 시작하면 바로 같은 이유를 받는다. 관측자 둘이 각자 깨어난다. 하나를 놓아도 다른 하나는 깨어난다(결정 4).
5. 신호를 쥐고 있어도 `wait`와 회수가 지금처럼 끝난다. 신호를 쥔 채 연결을 놓으면 프로세스·파이프·Job이 지금처럼 정리된다(결정 5).
6. 기존의 사건 시험(`flood`, stderr 넘침, `Ended`의 자리)이 기대를 바꾸지 않고 통과한다(결정 3).

`hbs_hilbench`

7. MCP 세션이 같은 신호를 넘긴다. 세션의 test-only 상대가 stdout을 닫으면, 대기 요청이 없어도 세션의 신호가 같은 이유로 깨어난다. 신호가 세션의 소유를 늘리지 않는다(결정 5·7).

`hbs_project`

8. `RunService`가 열린 채 연결됨인 상태에서, 대기 요청도 다른 사건도 없이 종료 이유만 정해진다. 그러면 포그라운드의 연결 상태가 "연결 끊김(그 이유)"이 되고 엔터티의 알림이 나간다. job 상태와 기록은 바뀌지 않는다(결정 8, T053 결정 7).
   - T061의 진단 상황을 회귀 시험으로 둔다. 고치기 전 코드에서는 이 시험이 실패한다. 임시로 되돌려 확인하고, 결과를 보고서에 적는다. 임시 변경은 커밋하지 않고 원래 바이트로 되돌린다.
9. 폴링과 타이머가 없다. 시험 실행기의 시각을 앞으로 보내지 않아도 8이 성립한다(결정 6, PF-4).

문서와 나머지

10. `docs\interfaces\hbs_rpc.md`에 종료 통지의 표면, 때, 보장이 있다. "호출자가 가정하면 안 되는 것"에 적어도 다음을 더한다.
    - 신호가 오면 프로세스가 끝났다
    - 신호 뒤에 `Ended`가 곧 온다
    - 신호가 오면 사건을 모두 받았다
11. `docs\interfaces\hbs_hilbench.md`에 세션의 전달이 있다. `docs\interfaces\hbs_project.md` 10.6절의 "남은 통지 한계"가 지워지고, 연결이 적혀 있다. 머리말과 7절의 같은 한계 문장도 고친다.
12. `interfaces.md` 4.10에서 바꿀 문장을 보고서에 제안한다.
13. 의존은 승인된 것만이다. 매니페스트와 lock의 diff는 `hbs_hilbench`의 `futures` 한 줄(쓴 경우)뿐이다. gate가 통과한다.

## 추측 금지

- hilbench가 stdout을 닫고 남는 일이 실제로 있는지, 있다면 언제인지 지어내지 않는다. 이 작업은 그 경우에도 화면이 맞게 보이도록 하는 것이다.
- 신호를 프로세스의 종료나 job의 끝으로 해석하지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T063-rpc-termination-notify\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T063-rpc-termination-notify\brief.md`. gate 출력은 통과한 시험 수가 보이는 부분까지 붙인다.
- 보고서에 적을 것: 세 접점의 전과 후, 수용 기준 8의 고치기 전 실패 출력, 새 스레드가 있으면 그 이유와 수명, `interfaces.md` 4.10의 제안 문장
- 창의 마지막 줄: `REPORT T063 r1 <커밋> gate=PASS|FAIL`

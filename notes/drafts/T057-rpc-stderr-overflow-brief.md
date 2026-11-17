# T057 접점 10 고치기: 수신 큐가 찼을 때 stderr만 버리고 버린 양을 알린다 (`hbs_rpc`)
- task: T057-rpc-stderr-overflow | assignee: __DEV__ (코어·연동) | worktree: D:\hbstudio-wt\__DEV__
- branch: task/T057-rpc-stderr-overflow | base: main@__MAIN__ | Instruction-Rev: 10

> 초안 메모(reviewer-hbstudio-2, 2026-11-17. 리뷰는 reviewer-hbstudio-1. 지시서로 옮길 때 이 인용 블록을 지운다)
> 정할 것 셋이다. 본문은 각 권고로 썼다(매니저 결정 2~4).
> - **A. 받는 쪽이 없거나 전송이 끝난 뒤의 stderr**(결정 2)
>   - (가) 권고: 연결이 회수될 때까지 stderr 파이프를 늘 비운다.
>     - `Events`를 놓았거나 전송이 끝났어도 읽고, 넘길 수 없는 것은 버리고 센다.
>     - 자식은 Studio가 사건을 늦게 비우거나 비우기를 멈췄다는 이유로 stderr 쓰기 실패를 보지 않는다.
>     - 이유: 오늘의 비정상 종료는 읽는 쪽이 닫힌 stderr에 쓰던 자식이 panic한 것이었다(`notes\crash-c0000409.md`). hilbench와 에이전트 어댑터가 같은 상황에서 어떻게 되는지는 모른다.
>   - (나) 큐가 찼을 때만 버리고, `Events` 해제와 전송 종료 뒤에는 지금처럼 읽기를 멈춘다(파이프가 닫힌다).
> - **B. T056과의 순서**(결정 3)
>   - T056(시험 지원 코드)은 `crates\hbs_rpc\tests\support\bounded.rs`를 고친다. 이 작업도 `hbs_rpc`의 시험을 더한다.
>   - (가) 권고: T056 뒤에 한다. 새 시험이 고쳐진 감독 아래에서 돈다. 경로도 겹치지 않는다.
>   - (나) 경로를 나눠 동시에 한다. 이 지시서의 경로에는 `bounded.rs`가 없다. 다만 새 시험이 지금의 감독(부하에 흔들림)을 쓴다.
> - **C. `docs\architecture\interfaces.md` 4.10의 문장**(결정 4)
>   - 4.10은 "받은 값은 바꾸지 않고 넘긴다. 어긋난 입력은 버리지 않고 구분되는 오류로 올린다"고 한다. stderr를 버리는 것과 닿는다.
>   - (가) 권고: 개발자는 보고서에 바꿀 문장을 제안하고, 매니저가 병합 때 문서 커밋으로 고친다(4.10은 접점 목록 문서다).
>   - (나) 이 작업의 보호 경로에 넣어 개발자가 고친다.

## 문제

- 접점 10(`docs\interfaces\hbs_rpc.md`)의 지금 약속
  - "`EVENT_CAPACITY = 16`. … 초과하면 명시적 오류로 종료하며 성공처럼 누락하지 않는다."
  - 실패 표: "수신 큐 초과/Events 해제 후 사건 도착 | `QueueFull` | 미완료 요청 종료. 기존 큐 뒤 예약된 마지막 오류 사건 하나. 이후 수신 중단"
  - `Events`: "수신 큐 초과 때는 마지막 `Fault(QueueFull)` 뒤 스트림이 끝나며 `Ended`는 오지 않는다"
- 이 약속은 `Message`, `Stderr`, `Fault`를 같은 큐에 넣는다. 그래서 자식이 stderr에 잘게 많이 쓰거나 호출자가 사건을 늦게 비우면, **진단 출력 때문에 연결 전체가 끝난다.**
  - 읽기 스레드는 거기서 멈추고 파이프를 닫는다.
  - 그 뒤 자식의 stderr 쓰기는 실패한다.
- 실제로 일어난 일: 오늘 시험의 비정상 종료가 이 성질에서 왔다. 감독이 늦게 깨는 동안 작업자의 진단 출력이 큐를 채웠다(`notes\crash-c0000409.md`).
- 제품에도 같은 위험이 있다.
  - hilbench의 MCP 연결(접점 7)과 에이전트의 ACP 연결(접점 9)이 이 전송을 쓴다.
  - 실제 hilbench와 에이전트가 stderr에 얼마나 쓰는지는 문서에 없다.
  - 화면을 그리느라 사건을 늦게 비우면 실행 관찰이나 AI 대화가 끊긴다.
- 매니저 결정(`notes\manager-decisions-M5-M7.md` 8절 6, 2026-11-17): 수신 큐가 찼을 때 stderr 사건만 버리고 버린 양을 알린다. JSON-RPC 메시지의 엄격함은 그대로다.

## 목표

1. 수신 큐가 찼을 때 stderr 조각은 큐에 넣지 않고 버린다. 버린 바이트 수를 센다. 연결은 계속된다.
2. 버린 양은 숨기지 않는다. 호출자가 사건으로 알 수 있고, 스트림이 끝나기 전에 다 알려진다.
3. JSON-RPC 메시지와 `Fault`의 규칙(넘치면 `QueueFull`로 끝)은 그대로다.
4. 결정 2에 따라 stderr 파이프는 연결이 회수될 때까지 비운다.
5. 접점 10 설명 문서를 새 약속으로 고친다.

## 매니저 결정

1. **stderr만 버린다.** 메시지와 `Fault`의 엄격함, 줄 한도, 송신 쪽 한도, `run`의 캡처 한도는 바꾸지 않는다(결정 기록 8절 6).
2. **stderr 파이프는 연결이 회수될 때까지 비운다**(초안 메모 A의 (가)). `Events`를 놓았거나 전송이 끝났어도 그렇다. 넘길 수 없는 바이트는 버리고 센다.
3. **T056 뒤에 한다**(B의 (가)). 기준 main은 T056이 병합된 뒤의 것이다.
4. **`interfaces.md` 4.10은 매니저가 고친다**(C의 (가)). 바꿀 문장을 보고서에 제안한다.
5. **담당과 리뷰.** 담당은 미정(코어·연동), 리뷰는 reviewer-hbstudio-1이다.

## 필독

- `AGENTS.md` (Instruction-Rev 10. 2절, 3절, 4절의 규칙 3, 5절, 8절, 9절)
- `docs\interfaces\hbs_rpc.md` 전부. 특히 공개 표면의 `Events`, 실패 표, 고정 한도 표, "호출자가 가정하면 안 되는 것"
- `docs\architecture\interfaces.md` 4.10
- 사건을 받는 쪽의 설명: `docs\interfaces\hbs_hilbench.md` 9절(`McpEvents`를 계속 구동), `docs\interfaces\hbs_agent.md`(사건 구동)
- `docs\architecture\quality-rules.md` ST-3, ER-*, TS-11, TS-12
- `D:\hbstudio-wt\coord\notes\crash-c0000409.md`
- `D:\hbstudio-wt\coord\notes\drafts\T053-run-state-brief.md`의 결정 7(모델 계층이 사건을 비우는 책임과 "연결 끊김")

## 제약

### 수정 가능 경로
- crates/hbs_rpc/src/**
- crates/hbs_rpc/tests/transport.rs
- crates/hbs_rpc/tests/support/peer.rs
- docs/interfaces/hbs_rpc.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_rpc.md (접점 10 설명 문서의 사건, 실패 표, 고정 한도, 호출자가 가정하면 안 되는 것을 새 약속으로 고친다)

### 접점
- 쓰는 접점: 없음
- 제안할 접점: 프로세스·JSON-RPC 바닥(접점 10)의 사건 약속을 바꾼다. 확정된 접점의 변경이므로, 바뀐 문장의 전과 후와 공개 표면의 전과 후를 보고서 "접점" 절에 적는다.

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 범위 밖
- 메시지·`Fault`의 넘침 규칙, 줄 한도, 송신 쪽 한도, `run`의 캡처
- stderr의 뜻을 읽는 일(내용 해석, 로그 파일 저장)
- 사건을 받는 쪽(`hbs_hilbench`, `hbs_agent`, 모델 계층)이 버린 양을 화면에 보이는 일
- T056의 경로(`crates\hbs_rpc\tests\support\bounded.rs`와 그 시험)

### 그 밖의 제약
- **숨은 누락이 없다.** 버린 바이트는 모두 세어 알린다. 셀 수 없는 경우가 있으면 그것을 따로 알린다.
- **메모리는 지금처럼 한도 안이다**(ST-3). 버린 데이터를 쌓아 두지 않는다. 사건 큐의 크기와 각 stderr 조각의 크기는 그대로이거나, 바꾸면 이유를 적는다.
- **새 타이머, 재시도, 설정, 환경 변수 읽기가 없다.** 새 스레드가 필요하면 그 이유와 수명(언제 끝나는지)을 보고서에 적는다.
- **종료 정책은 그대로다.** `Cooperative`는 이 계층의 어떤 경로로도 강제 종료되지 않는다(HB-1).
- **공개 표면을 바꾸면 사건을 받는 다른 패키지가 그대로 빌드되어야 한다.** `hbs_hilbench`의 `McpEvent::Transport`, `hbs_agent`의 `Event::Transport`, 대역의 계약 시험이 `hbs_rpc::Event`를 그대로 넘기거나 그 모양을 본다. 이 지시서의 경로 밖을 고쳐야 하면 멈추고 보고한다.
- **시험은 결정적이다.**
  - 가짜 상대가 쓰기를 마칠 때까지 시험이 사건을 꺼내지 않는 식으로, 큐가 차는 상황을 시각이나 부하에 기대지 않고 만든다.
  - sleep이 없다. TS-11의 시험 쪽 상한과 TS-12의 폴더 규칙을 따른다.
  - 가짜 상대는 자기 stderr 쓰기가 실패했는지를 시험에 알린다.
- 접점의 모양(버린 양을 알리는 사건의 모양, 알리는 때)은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **stderr가 넘쳐도 연결이 이어진다.**
   - 가짜 상대가 큐가 담을 수 있는 것보다 많은 stderr를 쓰는 동안 시험이 사건을 꺼내지 않는다. 그 뒤 상대가 JSON-RPC 메시지 하나를 쓴다.
   - 시험이 사건을 꺼내면 다음이 성립한다.
     - 스트림이 `QueueFull`로 끝나지 않는다.
     - 그 메시지가 온다.
     - (받은 stderr 바이트) + (알려진 버린 바이트) = (상대가 쓴 stderr 바이트)
     - 상대의 stderr 쓰기는 하나도 실패하지 않았다.
2. **알리는 순서**
   - 버린 양은, 버린 뒤에 전해지는 stderr 조각보다 먼저 알려진다.
   - 스트림의 마지막 사건(`Ended`, 또는 메시지 넘침의 `Fault(QueueFull)`) 전에, 그때까지 버린 양이 모두 알려진다.
3. **메시지의 엄격함은 그대로다.** 지금의 메시지 넘침(`flood`) 시험이 그대로 통과한다: `Fault(QueueFull)`이 마지막 사건이고 `Ended`가 없다. stderr와 메시지가 함께 넘치는 경우도 메시지 쪽 규칙대로 끝나고, 수용 기준 2가 성립한다.
4. **결정 2.** `Events`를 놓은 뒤와 전송이 끝난 뒤에도 상대의 stderr 쓰기가 실패하지 않는다. 연결은 지금처럼 회수된다. `Cooperative`와 `OwnedTree`에서 각각 시험한다.
5. 넘치지 않을 때 stderr 바이트와 순서는 지금과 같다. 지금의 stderr 시험이 그대로 통과한다.
6. 버린 데이터를 쌓지 않는다는 것을 코드와 시험으로 보인다. 시험은 입력 크기에 비례해 메모리를 크게 쓰지 않는다(`AGENTS.md` 5절).
7. `docs\interfaces\hbs_rpc.md`를 새 약속으로 고친다.
   - 고칠 자리: 공개 표면의 `Events` 줄, 실패 표의 "수신 큐 초과" 줄, 고정 한도 표의 "수신 사건" 줄, `Events`가 끝나는 방식의 문단, "호출자가 가정하면 안 되는 것"
   - "호출자가 가정하면 안 되는 것"에 적어도 다음을 더한다.
     - stderr가 모두 전해진다
     - 버린 양의 알림이 연결의 오류나 끝이다
     - stderr를 버리지 않았으니 사건을 늦게 비워도 된다(메시지는 여전히 넘치면 끝난다)
8. `interfaces.md` 4.10에서 바꿀 문장을 보고서에 제안한다(결정 4).
9. 매니페스트와 lock은 그대로다. gate가 통과한다.

## 추측 금지

- hilbench와 에이전트 어댑터가 stderr에 무엇을 얼마나 쓰는지, 읽는 쪽이 닫힌 stderr에 대해 어떻게 하는지를 지어내지 않는다.
- stderr의 내용에 뜻을 붙이지 않는다(오류·경고·진행으로 읽지 않는다).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T057-rpc-stderr-overflow\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T057-rpc-stderr-overflow\brief.md`. gate 출력은 통과한 시험 수가 보이는 부분까지 붙인다.
- 보고서의 "접점" 절에 다음을 적는다.
  - 공개 표면의 전과 후
  - 버린 양을 알리는 사건의 모양과 때
  - 접점 10 문서에서 바뀐 문장의 전과 후(원문)
  - `interfaces.md` 4.10의 제안 문장
- 창의 마지막 줄: `REPORT T057 r1 <커밋> gate=PASS|FAIL`

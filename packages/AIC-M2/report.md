# AIC-M2 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-M2 | status: done
- branch: pkg/AIC-M2 | commit: 9fb7dc0872c348e8811419287a30b107f07235c5 | gate: PASS

## 변경 요약
- **F1 (고침).** `crates/hbs_control_mcp/Cargo.toml`
  - 제품 의존 `[target.'cfg(windows)'.dependencies]`의 `windows`(=0.62.2)에서 Win32_Security_Authorization을 뺐다.
  - 남은 기능은 일곱이다: Win32_Foundation, Win32_Security, Win32_Security_Cryptography, Win32_Storage_FileSystem, Win32_System_IO, Win32_System_Pipes, Win32_System_Threading.
  - `[target.'cfg(windows)'.dev-dependencies]`에 같은 패키지(`windows` =0.62.2)를 그 기능 하나로 두었다. `hbs_rpc`의 `Win32_System_Console`과 같은 꼴이다. 새 패키지는 없다.
  - 매니페스트 주석의 "requested from the lead"를 판정(요청 1을 받음)대로 고쳤다.
  - `docs/architecture/dependencies.md`에서 `windows` 행의 `hbs_control_mcp` 몫과 「`windows`의 기능 규칙」 문단을 판정대로 고쳤다.
    - 판정 전의 글("판정을 기다린다", "보고의 요청이다")을 지웠다.
    - Cryptography는 판정 AIC-M의 요청 1로 받았다고 적었다.
    - Authorization은 dev 의존이라고 적었다(검토 F1, AIC-M2).
- **F2 (고침).** 앱 쪽 끝의 쓰기 실패를 원인대로 말한다.
  - `src/pipe.rs`
    - 파이프의 끝인 OS 오류를 표 `PIPE_END` 하나로 모았다: ERROR_BROKEN_PIPE(109), ERROR_NO_DATA(232, 새로 넣음), ERROR_PIPE_NOT_CONNECTED(233).
    - `is_pipe_end`가 읽기와 쓰기에 함께 쓰인다.
  - `src/host.rs`
    - `Shared::write_line`이 내부 타입 `Unwritten`을 돌려준다. 갈래는 `Ended(ChannelEnd)`, `Failed(String)`, `Stopped` 셋이다.
      - 파이프의 끝인 쓰기 실패는 `Ended(Closed)`다.
      - 그 밖의 실패는 `Failed`(시스템의 글)다.
      - 멈춤 사건은 `Stopped`다.
    - `reply`는 `Ended(end)`를 `ChannelError::Ended(end)`로, `Failed`를 `Io`로, `Stopped`를 `Ended(Closed)`로 돌려준다.
      - `Stopped`는 실제로 오지 않는다. 멈춤을 거는 것은 `close`와 `Drop`뿐이고, 둘 다 채널을 가져간다.
    - `first_message`(인사의 답을 쓰는 읽는 스레드)는 파이프의 끝이면 `Some(Closed)`, 다른 실패면 `Some(Io(글))`, 멈춤이면 `None`이다.
      - 전에는 `Err(Ended(_))`를 모두 `None`(close가 멈춤)으로 읽었다.
      - 그대로 두면 파이프의 끝인 쓰기 실패에서 `finish`가 불리지 않아, 채널이 `Ended` 사건 없이 남는다. 그래서 멈춤과 끝을 나눴다.
    - `ChannelEnd::Closed`·`Io`, `ChannelError::Ended`·`Io`, `reply`의 문서 줄을 고쳤다.
- **F3 (고침).** 이 크레이트의 손 기준 셋을 `tests/data/`에 더했다.
  - `initialize-first.operate`: 인사의 답이 `initialize` 뒤에 온다. 늦은 성공 뒤에 호출 하나가 앱에 간다.
  - `initialize-first-refused.operate`: 늦은 거부 -32030 뒤에 -32021 `ticket_refused`, 그 뒤 -32010.
  - `initialize-first-closed.operate`: 답 없이 파이프가 끝난 뒤에 -32021(`*`), 그 뒤 -32010.
  - `tests/server/mod.rs`의 새 시험 `an_initialize_before_the_greetings_answer_waits_for_it`이 셋을 날 파이프 쪽으로 돌린다.
- **시험 보조.** `tests/support/mod.rs`
  - `long_result`를 `tests/server`에서 옮겼다. 바이트는 그대로이고 server와 host가 함께 쓴다.
  - `Peer::take_byte`를 더했다.
- 손 기준 `fixtures/s10/control/`, 계약 59, `Cargo.lock`은 바뀌지 않았다.

## 수용 기준별 근거
1. **F1**
   - `cargo tree -p hbs_control_mcp -e normal,features -i windows --depth 1`의 기능 목록에 Win32_Security_Authorization이 없다.
   - 같은 명령에 `dev`를 더하면 `Win32_Security_Authorization [dev-dependencies]`로 나온다.
   - `cargo tree -p hbs_assist -e normal,features -i windows@0.62.2 --target x86_64-pc-windows-msvc`에도 없다.
   - DACL을 다시 읽는 `host::the_pipe_admits_this_user_only`는 그대로 통과한다.
   - `Cargo.lock`은 바뀌지 않았다(`git diff`가 비었다). lock은 기능을 적지 않고, 의존 목록에는 이미 `windows 0.62.2`가 있었다.
2. **F2**
   - **서버가 끝난 뒤 `reply`**: `host::tests::a_reply_after_the_server_has_gone_is_the_channels_end`
     - 시험이 서버 몫을 한다. `look.operate`의 인사를 쓰고 답을 읽은 뒤, 요청을 번호를 올리며 `EVENT_CAPACITY`(16)번 보낸다.
     - 읽는 스레드는 큐가 차서 마지막 줄을 든 채 기다린다. 그래서 파이프의 끝을 읽을 수 없다.
     - 그 상태에서 시험이 자기 끝을 닫고 `reply`를 부른다. 결과는 `Err(Ended(Closed))`다(232).
     - 그 뒤 사건은 `Connected`, 요청 열여섯, `Ended(Closed)` 차례다.
   - **인사한 손님이 답을 읽기 전에 떠남**: `host::a_guest_gone_before_the_greetings_answer_ends_the_channel_closed`
     - 다른 스레드가 파이프 버퍼(64 KB)보다 긴 답(약 240 KB)을 `reply`로 쓴다.
     - 손님이 첫 바이트를 받는 사건으로 그 쓰기가 쓰기 잠금을 쥐었음을 안다.
     - 손님이 인사를 쓰고 닫는다. 채널의 인사 답 쓰기는 그 잠금을 기다리므로 반드시 닫힘 뒤에 일어난다.
     - 긴 `reply`는 `Err(Ended(Closed))`다(닫힘이 자른 쓰기, 109).
     - 채널의 유일한 사건은 `Ended(Closed)`다(닫힘 뒤의 쓰기, 232).
   - **다른 쓰기 실패는 `Io`**: `host::a_reply_before_any_guest_is_the_systems_failure`
     - 손님이 붙기 전의 듣는 파이프에 `reply`하면 `Err(Io(글))`이다.
     - 글은 `(os error 536)`(ERROR_PIPE_LISTENING)으로 끝난다.
   - **표 자체**: `pipe::tests::the_pipe_end_is_the_other_end_gone_and_nothing_else`
     - 세 코드는 끝이다.
     - 536, 231, 5, 6, 995와 OS 코드 없는 `WriteZero`는 끝이 아니다.
3. **F3**: `server::an_initialize_before_the_greetings_answer_waits_for_it`
   - 날 파이프의 앱이 인사를 읽고 답을 쥔다.
   - 에이전트가 `initialize`와 `ping`을 쓴다. stdout의 첫 줄이 ping의 답이어야 한다.
   - stdin은 한 스레드가 차례대로 처리한다. 그래서 그 답이 오면, 서버가 `initialize`를 읽었고 그것에 아무것도 쓰지 않았다는 뜻이다.
   - 그 뒤에야 앱이 답(성공, 거부, 끝)을 준다.
   - 판단 3의 변이(`Channel::Greeting`에서 곧바로 성공을 답함)를 넣으면 첫 줄이 `initialize`의 성공이 되어 이 시험이 실패했다(V5).
4. **gate**: 핵심 gate PASS(아래). V1~V6은 실제로 넣어 실패를 보고 되돌렸다.

| 시험 | 잡을 변이 |
|---|---|
| `host::tests::a_reply_after_the_server_has_gone_is_the_channels_end` | 파이프의 끝인 쓰기 실패를 `Io`로 말함. V1에서 `Err(Io("…(os error 232)"))`로 실패했다. 받은 사건을 지우거나 `Ended`로 끝내지 않는 경우도 잡는다 |
| `host::a_guest_gone_before_the_greetings_answer_ends_the_channel_closed` | 같은 V1에서 긴 `reply`가 `Io("…(os error 109)")`로 실패했다. 인사 답의 끝을 `Io`로 말함: V2(`first_message`만 바꿈)에서 `Ended(Io(…))`로 실패했다. 인사 답의 끝을 멈춤으로 읽는 경우도 잡는다 |
| `host::a_reply_before_any_guest_is_the_systems_failure` | 모든 쓰기 실패를 `Ended(Closed)`로 말함. V3에서 실패했다 |
| `pipe::tests::the_pipe_end_is_the_other_end_gone_and_nothing_else` | 표에서 코드를 뺌: V4(233을 뺌)에서 실패했다. 다른 실패의 코드를 넣는 경우도 잡는다 |
| `server::an_initialize_before_the_greetings_answer_waits_for_it` | 인사의 답 전에 답함: V5(검토의 변이)에서 실패했다. 거부나 끝 뒤에 성공을 답함: V6(`greeted`가 늘 성공)에서 `-refused`로 실패했다. 답이 온 뒤에도 미룬 `initialize`에 답하지 않음: 감독기 한도로 실패한다. 이것은 돌리지 않았다 |

V5는 기존의 날 파이프 replay도 이번에는 `ticket-refused`에서 잡았다. 그러나 그 시험은 스레드의 때에 따라서만 잡는다. 검토 F3이 지적한 그대로다.

## 설계 결정과 이유
- **끝으로 고른 오류와 근거(판단 2)**
  - 109 ERROR_BROKEN_PIPE("The pipe has been ended")
    - 상대가 닫은 뒤, 남은 바이트를 다 읽은 읽기가 받는다(전과 같다).
    - 상대의 닫힘이 진행 중인 쓰기를 자르면 그 쓰기도 109로 끝난다. 시험 B에서 쟀다.
  - 232 ERROR_NO_DATA("The pipe is being closed")
    - 상대가 닫은 뒤에 시작한 쓰기가 받는다. 시험 A와 B에서 쟀다. 검토가 인용한 코드가 이것이다.
    - 이 코드는 비차단 모드의 빈 읽기에도 쓰인다. 그러나 두 끝이 모두 차단 모드(앱 `PIPE_WAIT`, 서버의 기본 손님 핸들)라 여기서는 그 뜻이 아니다.
    - `ConnectNamedPipe`가 "붙었다 이미 닫은 손님"에 주는 코드도 이것이다. `pipe::connect`가 이미 이를 연결로 읽는다.
  - 233 ERROR_PIPE_NOT_CONNECTED("No process is on the other end of the pipe")
    - 전부터 읽기의 끝이었고, 정의상 상대가 없다.
    - 앱이 `DisconnectNamedPipe`를 부르지 않아서 시험이 사건으로 만들지는 못했다.
  - 교차 확인: Rust std도 109와 232를 함께 `ErrorKind::BrokenPipe`로 읽는다. 다만 판별은 `ErrorKind`가 아니라 이 크레이트의 표 하나에 코드로 둔다.
  - 끝이 아닌 것(536, 231, 접근 거부, 무효 핸들, 0바이트 쓰기)은 시스템의 글 그대로 `Io`다. 995(취소)는 멈춤 갈래로 따로 간다.
- **`reply`는 `finish`를 부르지 않는다.**
  - 읽는 스레드가 도는 동안 핸들을 닫는 것은 그 스레드뿐이다.
  - 그래서 `reply`가 `Ended(Closed)`를 돌려준 뒤의 사건의 끝은 읽는 스레드가 낸다. 이미 받은 사건은 그대로 간다(시험 A가 본다).
- **시험 A는 소스 안 시험이다.**
  - 결정성이 비공개 상수 `EVENT_CAPACITY`에 기댄다. 통합 시험에서 수를 따로 적으면, 상한이 커질 때 말없이 약해진다.
  - 줄은 손 기준을 `include_str!`로 읽는다. 첫 gate가 시험 코드의 손 JSON 글을 wire 검사로 FAIL시켜서 그렇게 바꿨다.
- **시험 B는 인사 전에 `reply`를 부른다.**
  - 쓰기 잠금을 쥐려는 시험의 장치이고, 모델이 하는 일은 아니다. 차례는 첫 바이트를 받는 사건으로만 정한다.
  - 긴 답이 버퍼보다 짧아지면 첫 단언이 `Ok(())`를 보고 실패한다. 말없이 약해지지 않는다.
- **F3은 날 파이프로만 돌린다.**
  - `host::Channel`은 인사에 곧바로 답하므로, 답을 쥘 수 없다.
  - `ping`은 악수 전에도 답한다(계약 41, `queue.operate`가 이미 쓴다).
  - 세 경우는 미룬 `initialize`가 풀리는 세 길이다: `Greeted`, `Refused`, `channel_ended`의 `Greeting` 갈래.

## gate 출력
```
[gate] Scans: 3235 files (3223 text, 12 binary and not read, 0 unreadable); 14 banned terms; 197 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 15 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 848 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_control_mcp]; crate entries [hbs_assist]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 750 file(s) from 21 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 197 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 통과한 시험
  - `hbs_control_mcp`: 소스 안 5, 통합 25(전에는 3과 22).
  - `hbs_assist` 29, `hbs_bench` 5+251.
- `NotInThisStage` 15회는 다른 크레이트의 골격이다.
- gate가 돈 트리를 그대로 커밋했다.

## 계약과 다른 점, 남은 것
- 계약 59는 고치지 않았다(판단 5, AIC-A 몫). AIC-A가 맞출 글:
  1. 10절 「의존」 줄의 기능 목록에 Win32_Security_Authorization이 있다. 이제 그것은 dev 의존이다. Cryptography는 목록에 없다(판정으로 받았다).
  2. 9절 「시험(구현 꾸러미 AIC-M)」의 "이 크레이트의 손 기준 셋"은 이제 여섯이다.
     - 새 셋 `initialize-first*.operate`는 날 파이프로만 돈다.
     - 새 시험 다섯(`server::an_initialize_…`, `host::a_guest_gone_…`, `host::a_reply_before_any_guest_…`, `host::tests::a_reply_after_…`, `pipe::tests::…`)도 그 줄에 들 자리다.
  3. 선택: 10절에 적을 수 있다. `reply`는 서버의 끝이 사라졌으면 사건이 그 끝에 닿기 전에도 `Ended(Closed)`이고, 그 밖의 쓰기 실패만 `Io`다.
- 서버 쪽(`src/server/link.rs`)의 쓰기 실패는 나누지 않았다.
  - 어느 실패든 `channel_ended`로 가고, 원인 글은 진단과 -32021의 `detail`로 간다.
  - 검토 F2는 앱 쪽만 가리켰다.
- 233은 시험이 사건으로 만들지 못했다. 표 시험만 그것을 본다.
- 시험 B의 결정성은 파이프 버퍼(요청 64 KB)가 긴 답(약 240 KB)보다 작다는 데 기댄다. 깨지면 시험이 실패한다.

## 의존성과 lock 변경
- `windows` =0.62.2, Windows 대상
  - 제품 의존: 기능 일곱(위).
  - dev 의존: Win32_Security_Authorization 하나.
- 새 패키지 없음. `Cargo.lock` 바뀜 없음. 가져온 코드 없음.

## 리드에게 요청
1. AIC-A가 계약 59를 고칠 때 위 「계약과 다른 점」의 1~3을 더해 주세요.
2. 이 세션의 도구가 하위 에이전트의 보고 파일 쓰기를 막아 `D:\hbstudio-wt\coord\packages\AIC-M2\report.md`에 쓰지 못했습니다. 이 본문을 옮겨 주세요.

REPORT AIC-M2 9fb7dc0872c348e8811419287a30b107f07235c5 gate=PASS

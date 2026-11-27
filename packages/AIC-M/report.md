# AIC-M 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-M | status: done
- branch: pkg/AIC-M | commit: 18f2503376fdd812a853cdec85c7bcc85e094c67 | gate: PASS

## 변경 요약
- `hbs_control_mcp`의 본문을 썼다. 이 크레이트에 `NotInThisStage`가 없다. `ArgsError`, `TicketError`, `ServeError`, `ChannelError`에서 그 갈래를 지웠다.
  - `src/ticket.rs`
    - `parse_server_args`: 정확히 `--ticket <절대 경로>` 한 쌍만 받는다.
    - `load_ticket`: 파일 하나를 한 번 읽는다. 4096바이트가 상한이고, 읽기는 `Ticket::decode`의 엄격한 읽기다.
  - `src/server.rs`, `src/server/stdin.rs`, `src/server/link.rs`: `serve`.
    - 시작하자마자 표의 파이프에 붙고(읽기·쓰기, 만들지 않음) `op:1` 인사를 보낸다.
    - MCP 악수는 계약 41처럼 읽는다. 악수가 실패하면 -32020·-32021이고, 그 뒤의 요청은 -32010이다.
    - `tools/list`를 답한다.
    - `tools/call`을 `operate.request`로 하나씩 보낸다. 도구 결과는 앱의 결과 바이트 그대로다.
    - `notifications/cancelled`가 오면 `operate.withdraw`를 보내고 그 요청에는 답하지 않는다. 늦게 온 답은 버린다.
    - 통로가 끝난 뒤의 호출은 `channel_closed`다.
    - 257바이트 id는 -32600이다. 줄 한도를 지킨다.
    - 에이전트의 입력과 파이프를 각각 스레드 하나가 읽는다. 호출 스레드가 도착 차례대로 처리한다.
  - `src/host.rs`, `src/host/descriptor.rs`, `src/host/random.rs`: `host::Channel`.
    - 파이프의 보안: 이 사용자 SID 하나만 허용하는 보호된 DACL, `PIPE_REJECT_REMOTE_CLIENTS`, `FILE_FLAG_FIRST_PIPE_INSTANCE`, 인스턴스 하나.
    - 겹친 IO로 읽고 쓴다.
    - 표의 임의 값: 파이프 이름 128비트, 비밀 256비트.
    - 첫 메시지를 계약의 차례(-32032, -32030, -32031)로 보고, 거부하면 답한 뒤 닫는다.
    - 배경 스레드가 읽고, 사건 큐에는 상한이 있다.
    - `next_event`, `reply`, `close`가 있고 `Drop`도 `close`와 같게 닫는다.
  - `src/pipe.rs`: 두 끝이 함께 쓰는 겹친 호출(읽기, 쓰기, 연결)과 줄 읽기. 상한은 `CHANNEL_LINE_BYTES`이고, 넘는 줄은 발췌만 남긴다.
  - `src/main.rs`: 입력으로 `BufReader::new(stdin())`를 준다.
- 매니페스트
  - `crates/hbs_control_mcp/Cargo.toml`에 `windows`(=0.62.2, Windows 대상)와 dev 의존 `hbs_testkit`을 더했다.
  - `Cargo.lock`은 두 줄 늘었다.
- 시험
  - `tests/control_mcp.rs`에 모듈 `server`, `host`, `support`를 더했다. 통합 시험 대상은 하나 그대로다.
  - 이 크레이트의 손 기준 셋을 더했다: `tests/data/{queue,id-bound,too-long}.operate`.
- 문서
  - `docs/interfaces/hbs_control_mcp.md`: 상태 줄과 9절의 「시험(구현 꾸러미 AIC-M)」.
  - `docs/architecture/dependencies.md`: `windows` 행과 기능 규칙 문단.

## 수용 기준별 근거
1. **실제 서버의 바이트가 손 기준과 같다.**
   - 날 파이프: `server::the_server_writes_the_references_bytes_to_a_raw_app_end`.
     - 감독기(`supervise`, `start_bounded`) 아래 실제 `hbs_control_mcp.exe`를 띄운다.
     - 시험이 stdin에 `a>`를, 날 파이프에 `p<`를 준다. 서버의 `a<`와 `p>`를 바이트로 견준다.
     - M인 열다섯 파일 모두를 돌린다.
     - `"*"`는 서버의 판과 `data.detail` 자리에서 JSON 글 하나로만 맞는다.
     - 끝에 stdout 전체가 `a<` 줄과 같은 수, 같은 차례다.
   - `host::Channel`: `server::the_server_and_the_host_channel_play_the_references`.
     - 같은 파일을 `host::Channel`을 앱 쪽 끝으로 돌린다.
     - 사건을 코덱으로 쓴 줄이 손 기준의 `p>` 줄이다.
     - `reply`로 준 답이 에이전트에게 손 기준의 `a<` 줄로 간다.
     - 호스트 쪽에서는 비밀이 임의 값이라 인사의 바이트를 볼 수 없다. 그래서 `Connected`, 또는 `ticket-refused`의 `Ended(TicketRefused)`를 본다.
2. **첫 메시지의 거부(시험이 손님 몫을 한다).**
   - `host::a_wrong_secret_is_refused_and_the_pipe_closed`: -32030의 바이트, 파이프의 끝, `Ended(TicketRefused)`, 새 손님이 붙지 못함.
   - `host::a_request_before_the_greeting_is_refused`: -32032.
   - `host::another_protocol_is_refused_with_the_protocols_spoken`: -32031과 `data.supported`.
   - `host::an_unreadable_first_line_is_not_a_greeting`: -32032, `"id":null`.
   - `host::a_second_client_does_not_connect`: 둘째 손님은 `ERROR_PIPE_BUSY`다.
   - 서버 악수의 -32021(`ticket_refused`)은 두 replay의 `ticket-refused`가 본다.
3. **표를 읽지 못함, 닫힌 뒤, 입력의 끝.**
   - `ticket-unavailable`: -32020과 그 뒤의 -32010.
   - `channel-closed`: 서버가 지은 `channel_closed`.
   - 다시 붙지 않음: 날 파이프 replay가 앱이 닫은 뒤 같은 이름의 새 인스턴스를 듣게 한다. 서버가 끝난 뒤 그 인스턴스가 `ERROR_PIPE_LISTENING`이다.
   - 모든 replay에서 서버는 입력의 끝에 종료 코드 0으로 끝난다. 그 뒤 날 파이프에는 더 쓴 것이 없고, 호스트 채널은 `Ended(Closed)`다.
4. **철회.** `withdrawn` replay에서 철회가 손 기준 바이트로 간다. 취소된 두 요청에는 서버가 쓴 줄이 없다(stdout 전체를 견준다).
5. **한 번에 하나.** `tests/data/queue.operate`.
   - op:2의 답 전에 호출 3·4와 4의 취소가 온다. ping의 답이 온 시점에 파이프가 비어 있다(`! pipe quiet`, `PeekNamedPipe`).
   - op:3은 op:2의 답 뒤에야 간다.
   - 취소된 4는 끝까지 파이프에 가지 않고 답도 없다.
   - 답한 요청의 취소와 모르는 id의 취소는 아무것도 바꾸지 않는다.
6. **보안 서술자와 원격 거부.** `host::the_pipe_admits_this_user_only`.
   - 손님 핸들로 `GetSecurityInfo`를 읽는다. DACL 항목은 하나이고, 허용 항목이고, 이 토큰의 사용자 SID다(`EqualSid`).
   - `GetNamedPipeInfo`가 인스턴스 1과 깃발 0x8(`PIPE_REJECT_REMOTE_CLIENTS`)을 보인다. 이 깃발이 보이는지는 먼저 확인했다: 깃발 없이 만든 파이프는 0x1, 깃발과 함께 만든 파이프는 0x9였다.
   - `host::tests::a_pipe_made_first_by_another_is_not_joined`: 다른 프로그램이 인스턴스 255로 먼저 만든 이름이면 앱의 파이프가 실패한다. 깃발 없이는 시스템이 둘째 인스턴스를 만들어 준다는 것을 먼저 확인했다.
7. **gate.** 핵심 gate PASS(아래).
   - `reach`와 `control-mcp`가 통과했다. `std::process`, `std::net`, `hbs_rpc`의 띄우기 API는 소스와 시험 어디에도 없다. 시험의 프로세스 id도 `GetCurrentProcessId`로 얻는다.
   - gate가 센 `NotInThisStage` 13회는 다른 크레이트의 골격이다.
8. **변이.** 아래 표. 변이 M1~M9는 실제로 넣어 돌려 실패를 보고 되돌렸다.
9. **계약 문서.** 상태 줄과 9절의 시험 줄을 맞췄다. 10절의 골격 줄은 고치지 않았다.
10. **시험의 경계.** 실제 AI 에이전트, 바깥 네트워크, `%LOCALAPPDATA%`를 쓰지 않는다. scratch는 `target\testkit\` 아래다. 파이프 이름은 시험마다 새로 짓는다.

| 시험 | 잡을 변이 |
|---|---|
| `server::the_server_writes_the_references_bytes_to_a_raw_app_end` | 취소된 호출에 답함(M1), 앞 답 전에 다음 호출을 보냄(M2), 257바이트 id를 앱에 보냄(M3, 감독기의 60초 한도로 잡힘), 한도 넘는 MCP 줄을 씀(M4), 다시 붙음, 바이트 하나 |
| `server::the_server_and_the_host_channel_play_the_references` | 서버와 채널이 서로 맞지 않음(id 번호, 인사 거부), 입력 끝에 파이프를 닫지 않음 |
| `server::the_arguments_are_one_ticket_pair` | 인자 없음, 다른 깃발, 남는 인자, 상대 경로를 받음 |
| `server::the_ticket_file_is_read_once_and_strictly` | 흰 칸 든 표, 폴더, `\\.\NUL`, 4097바이트를 받음 |
| `server::the_long_result_fits_the_channel_line_and_not_the_mcp_line` | too-long 경우가 아무것도 시험하지 않게 바뀜 |
| `support::a_mask_stands_for_one_string_only` | `"*"`가 수나 줄의 나머지를 먹음 |
| `host::a_greeted_guest_reaches_the_app_and_reads_its_answers` | 인사 답의 꼴, 사건의 차례와 누락, 코덱 줄이 아닌 답, 손님이 간 뒤에도 감 |
| `host::a_wrong_secret_is_refused_and_the_pipe_closed` | 아무 비밀이나 받음(M7), 거부 뒤 파이프를 남김 |
| `host::a_request_before_the_greeting_is_refused` | 인사 전 요청을 넘김 |
| `host::another_protocol_is_refused_with_the_protocols_spoken` | 판을 보지 않음(M9) |
| `host::an_unreadable_first_line_is_not_a_greeting` | 읽히는 줄을 기다림, 지은 id로 답함 |
| `host::a_line_outside_the_contract_after_the_greeting_ends_the_channel` | 계약 밖 줄을 버리고 계속함, 계약에 없는 오류로 답함 |
| `host::a_second_client_does_not_connect` | 인스턴스가 하나보다 많음 |
| `host::the_pipe_admits_this_user_only` | 기본 서술자(M6), 다른 SID, 항목 둘, 메시지 모드, 원격 거부 없음(M5) |
| `host::close_ends_the_pipe_and_a_waiting_future` | close가 파이프나 스레드를 남김, 기다리던 future가 깨지 않음 |
| `host::an_unwritable_outcome_is_refused_and_the_channel_goes_on` | 카드 0을 씀, 호출자의 실수로 채널을 끝냄 |
| `host::tests::a_pipe_made_first_by_another_is_not_joined` | `FILE_FLAG_FIRST_PIPE_INSTANCE` 없음(M8) |
| `host::tests::random_parts_are_lowercase_hex_of_their_length` | 고정되거나 짧은 비밀, 대문자 hex |
| `host::tests::the_secret_is_compared_whole` | 앞부분만 견줌, 길이를 무시함 |

## 설계 결정과 이유
- **스레드, 런타임 없음.**
  - 서버의 스레드는 셋이다: 에이전트 입력을 읽는 스레드, 파이프를 읽는 스레드, 나머지를 하는 호출 스레드.
  - 호출 하나가 사람의 답을 기다리는 동안에도 취소와 `ping`을 읽어야 하기 때문이다.
  - 앱 쪽 끝은 배경 스레드 하나가 읽는다.
- **겹친 IO.** 두 끝 모두 `FILE_FLAG_OVERLAPPED`로 연다.
  - 동기 핸들은 호출을 줄 세운다. 대기 중인 읽기가 다른 스레드의 쓰기를 막는다.
  - 모든 호출은 자기 `OVERLAPPED`가 완료(취소 포함)될 때까지 기다린 뒤 돌아온다.
  - 멈춤 사건이 기다림을 끝내고 그 연산을 취소한다.
- **닫기는 `CloseHandle`.** `DisconnectNamedPipe`는 읽지 않은 바이트를 버린다. 핸들을 닫으면 상대는 거부 줄을 읽은 뒤 끝을 본다. 시험이 확인한다.
- **상한.**
  - 앱에 가기를 기다리는 호출은 16개(`QUEUED_CALLS`)까지다. 차면 에이전트 입력을 읽지 않는다.
  - 앱 쪽의 사건 큐도 16개다. 차면 읽는 스레드가 기다린다.
- **기다리는 호출의 취소.** 아직 앱에 가지 않은 호출은 줄에서 빼고 답하지 않는다. 철회도 없다.
- **줄 한도를 넘는 요청.** 다시 쓴 요청 줄이 통로 한도를 넘으면 앱에 보내지 않는다. 답은 -32013 `request_frame_limit`(6.6절 「MCP, 통로」)이다.
- **에이전트 쪽.**
  - MCP 줄은 계약 41의 서버처럼 읽고 답한다.
  - `initialize`는 인사의 답이 올 때까지 미룬다.
  - 서버의 파이프 열기에 `SECURITY_IDENTIFICATION`을 준다. 그 이름을 다른 프로그램이 먼저 만들었어도 서버를 흉내 낼 수 없다.
- **앱 쪽 끝.**
  - 비밀은 모든 바이트를 견준다(첫 차이에서 돌아오지 않음).
  - DACL 항목은 하나다: 이 사용자에게 `FILE_GENERIC_READ | FILE_GENERIC_WRITE`, `SE_DACL_PROTECTED`.
  - 요청 id의 번호는 앱 쪽에서 강제하지 않는다. 옮길 뿐이다.
  - `next_event`의 future는 하나씩 기다린다. 마지막에 poll된 것을 깨운다.

## gate 출력
```
[gate] Scans: 3230 files (3218 text, 12 binary and not read, 0 unreadable); 14 banned terms; 197 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 13 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 846 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 41 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_control_mcp]; crate entries [hbs_assist]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 745 file(s) from 21 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 197 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 시험 결과: `hbs_control_mcp`은 소스 안 3과 통합 22가 통과했다. `hbs_assist` 29, `hbs_bench` 5+251도 통과했다.
- gate가 돈 트리를 그대로 커밋했다.

## 계약과 다른 점, 남은 것
1. **`serve`의 `input`이 `Send + 'static`이다.**
   - 10절의 골격은 `impl BufRead`다.
   - 호출을 기다리는 동안 취소를 읽으려면 입력을 다른 스레드가 읽어야 한다.
   - 부르는 곳은 `main.rs`뿐이다. `StdinLock`이 `Send`가 아니어서 `BufReader::new(stdin())`를 준다.
   - 10절은 고치지 않았다.
2. **`ChannelError::Unwritable(OperateError)`를 더했다.**
   - 코덱이 쓰지 않는 결과(카드 0, 빈 이유, 객체가 아닌 사실, 줄 한도)를 돌려주는 갈래다. 그때는 아무것도 쓰지 않는다.
   - 골격의 `Io`로 돌려주면 원인을 다르게 말하게 된다.
3. **`windows` 기능 Win32_Security_Cryptography(`BCryptGenRandom`, `BCRYPT_USE_SYSTEM_PREFERRED_RNG`)를 받은 목록 밖에서 더했다.**
   - 받은 일곱 기능에는 임의 값을 주는 API가 없다.
   - std의 `random`은 1.98.1에서 불안정이다. 해시의 `RandomState`는 암호용 원천이 아니다.
   - 새 패키지는 없다(같은 `windows` 크레이트의 기능이다).
   - 지시의 "plan.md가 적은 것 안에서"를 넘었다. 승인을 요청한다.
4. **앱 쪽 끝은 통로 쪽 오류 답(-32601, -32602, -32011, -32013)을 쓰지 않는다.**
   - 통로 쪽 답의 꼴은 계약에 없다(W5).
   - 인사 뒤 계약 밖의 줄이 오면 그 줄의 발췌로 `Ended(Protocol)`이고 파이프를 닫는다. 골격의 `ChannelEnd::Protocol` 문서를 따랐다.
5. **앱이 답하기 전에 통로가 끝난 호출.**
   - 서버는 그 호출과 기다리던 호출에 `channel_closed`로 답한다. 취소된 호출에는 답하지 않는다.
   - 앱이 그 호출을 수행했는지는 서버가 모른다.
   - 6.5절은 "그 뒤의 tools/call"만 적는다.
6. **서버가 읽지 못한 앱의 답 줄.**
   - 읽지 못하면 진단에 적고 통로를 끝낸다.
   - 답할 요청이 없는 답은 진단에 적고 버린다.
7. **MCP 줄이 한도를 넘는 결과.**
   - 그 줄 대신 계약 41의 -32014 `response_id_limit`(id `null`)을 쓴다.
   - 이 판의 `performed`는 그런 결과를 짓지 않는다.
8. **기다리는 호출이 16개면 입력을 읽지 않는다.** 그동안에는 입력의 끝도 보지 않는다.
9. **10절 코드 블록은 골격 그대로다.** 상태 줄에 다른 세 자리를 적었다.

## 의존성과 lock 변경
- `windows` =0.62.2, Windows 대상:
  - 받은 일곱: Win32_Foundation, Win32_Security, Win32_Security_Authorization, Win32_Storage_FileSystem, Win32_System_IO, Win32_System_Pipes, Win32_System_Threading.
  - 요청한 하나: Win32_Security_Cryptography.
- dev 의존 `hbs_testkit`.
- `Cargo.lock`: `hbs_control_mcp`의 의존 두 줄만 늘었다. 새 패키지는 없다.
- 가져온 코드는 없다. 입력 줄 나눔은 `hbs_knowledge_mcp`의 `frame`과 같은 규칙으로 다시 썼다. reach 규칙 때문에 그 크레이트에 닿을 수 없다.

## 리드에게 요청
1. Win32_Security_Cryptography를 받을지 정해 주세요.
2. `serve`의 입력 경계와 `Unwritable`을 받을지 정해 주세요. 받으면 계약 59의 10절을 맞춰 주세요.
3. 위 4, 5, 7의 읽기를 확인해 주세요.
4. 별도 검토(ADR 0026)가 볼 자리: `src/host.rs`, `src/host/descriptor.rs`, `src/pipe.rs`, `src/server/link.rs`.

REPORT AIC-M 18f2503376fdd812a853cdec85c7bcc85e094c67 gate=PASS

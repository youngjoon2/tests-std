# AIC-M 검토
- reviewed_commit: 18f2503376fdd812a853cdec85c7bcc85e094c67 | base: 79b9e61ab26b679d1a76c76fe80289acf819c64f | verdict: PASS

## 수행한 검증
- 읽은 것: `AGENTS.md`(Rev 18), `brief.md`, `scope.txt`, `report.md`, `AIC-C/plan.md`의 머리·「겹침의 차례」·「AIC-M」, 계약 59(`docs/interfaces/hbs_control_mcp.md`)의 1·2·5~13절, 계약 41(`hbs_knowledge_mcp.md`)의 「프레임, 수명과 오류」, `packages/FR/judgment.md`의 「AIC-W」(W4, W5)와 「AIC-M」 행. 보고의 요청 1(Win32_Security_Cryptography), 요청 2(`serve`의 `Send + 'static`, `ChannelError::Unwritable`), 요청 3의 4·5·7은 이미 판정되어 있어 결함으로 다시 올리지 않았다.
- `git diff 79b9e61a...18f25033` 전부(21 파일: src 9, 시험 4와 손 기준 3, `Cargo.toml`, `Cargo.lock`, 문서 2)를 읽었다. 기준 커밋의 골격(`host.rs`, `server.rs`)과 공개 표면을 대조했다.
- 서버의 MCP 읽기, 프레임, 오류를 `hbs_knowledge_mcp/src/server.rs`(계약 41의 짝)와 줄마다 대조했다. `ping`, 악수, `initialize_repeated`·`initialize_incomplete`, `invalid_id`·`missing_id`, -32700·-32011·-32600, 줄 나눔(CRLF, 한도 +1 바이트)이 같다. 다른 곳은 답 줄이 한도를 넘을 때뿐이다(계약의 문제 3).
- `hbs_wire::operate`의 `channel.rs`, `mcp.rs`(`tool_result`, `widest_mcp_reply`, `check_mcp_id`), `json.rs`의 `escape_into`를 읽었다. 서버가 결과를 `serde_json::Value`로 다시 쓴 MCP 줄은 `widest_mcp_reply`가 잰 줄과 이스케이프가 같다.
- Win32 쪽을 읽었다.
  - 겹친 호출: 사건의 재설정, `CancelIoEx` 뒤 `GetOverlappedResult(wait)`, 동기 완료, `ERROR_PIPE_CONNECTED`·`ERROR_NO_DATA`의 연결.
  - 핸들의 수명: 읽는 스레드만 닫고, `close`는 join 뒤에 닫는다. 쓰기는 writer 잠금 안에서 끝난다.
  - 서술자: ACL 크기, 보호된 DACL, SID 복사, 상자와 Vec의 주소 안정성.
  - `BCryptGenRandom` 쓰기.
  - 깨우기 잃음: `poll_event`·`push`·`finish`가 같은 잠금 아래 있다. `Admission`도 그렇다.
  - 막힘의 고리: 한 번에 하나라서 버퍼가 다 차는 길이 없다.
- 손 기준 확인:
  - `fixtures/s10/control/`에서 M인 열다섯과 이 크레이트의 셋을 읽었다.
  - `id-bound.operate`의 id가 JSON으로 257·256바이트다. 세 파일에 CR이 없다.
  - `too-long.operate`의 전제를 셈으로 확인했다: 통로 줄 약 240 KB, 이스케이프 뒤 MCP 줄 약 480 KB.
  - 손 기준 fixture는 바뀌지 않았다.
- 정적 검색: 크레이트 안에 `std::process`, `std::net`, 시험 밖의 `unwrap()`·`expect(`, `allow(`, `todo!`, `dbg!`, `#[ignore]`, `env::var`, `sleep`, `NotInThisStage`가 없다. `tools/policy/layers.json`의 `reach` 행과 api 규칙 `control-mcp`의 대상을 확인했다.
- cargo와 gate는 돌리지 않았다(지시 없음). 보고의 변이 M1~M9도 다시 돌리지 않았다. worktree는 깨끗하고 HEAD가 검토 커밋이다.

## 수용 기준 대조
| 기준 | 판정 | 근거 |
|---|---|---|
| 1. 실제 서버의 `a<`·`p>`가 손 기준 바이트 | 충족 | `server::the_server_writes_the_references_bytes_to_a_raw_app_end`: 감독기 아래 실제 exe, 날 파이프, M 열다섯과 이 크레이트의 셋, stdout 전체의 줄 수와 차례. `server::the_server_and_the_host_channel_play_the_references`: 같은 열여덟을 `host::Channel`로 돌린다. `p>`는 사건을 코덱으로 쓴 줄로 보고, `a<`는 바이트로 본다 |
| 2. 첫 메시지의 거부 셋, 닫기, 둘째 손님, -32021 | 충족 | `host::a_wrong_secret_is_refused_and_the_pipe_closed`, `a_request_before_the_greeting_is_refused`, `another_protocol_is_refused_with_the_protocols_spoken`, `an_unreadable_first_line_is_not_a_greeting`, `a_second_client_does_not_connect`. 두 replay의 `ticket-refused` |
| 3. -32020과 -32010, `channel_closed`, 다시 붙지 않음, stdin 끝에 0 | 충족 | `ticket-unavailable`과 `channel-closed`. 새 인스턴스는 `ERROR_PIPE_LISTENING`이다. 모든 replay가 종료 코드 0을 본다 |
| 4. 철회와 답 없음, 늦은 답 버림 | 충족 | `withdrawn`. 두 취소된 호출의 답이 없음을 stdout 전체 대조로 본다 |
| 5. 한 번에 하나 | 충족 | `tests/data/queue.operate`와 `! pipe quiet`(`PeekNamedPipe`). 기다리는 호출의 취소, 답한 id와 모르는 id의 취소 |
| 6. 이 사용자 SID 하나의 DACL, 원격 거부 깃발 | 충족 | `host::the_pipe_admits_this_user_only`: 항목 하나, 허용 항목, `EqualSid`, 인스턴스 1, 깃발 0x8. 원격 손님의 거부 자체는 확인하지 못한 것 |
| 7. `reach`, `control-mcp`, 핵심 gate, `NotInThisStage` 없음 | 보고대로 | gate PASS는 보고의 출력이다. 띄우기·네트워크 API 없음과 `NotInThisStage` 없음은 직접 확인했다 |
| 8. 새 시험마다 변이 | 충족 | 보고의 표에 새 시험 열아홉이 모두 있다 |
| 9. 계약 문서의 상태 줄과 「시험」 줄 | 충족 | 상태 줄과 9절의 「시험(구현 꾸러미 AIC-M)」. 10절은 판정(요청 2)대로 뒤에 맞춘다 |
| 10. 실제 에이전트·바깥 네트워크·`%LOCALAPPDATA%` 없음, 파이프 이름이 시험마다 새로 | 충족 | `scratch_dir`(target\testkit), `fresh_pipe_name`, `Channel::open`의 임의 이름 |

지시의 판단도 맞춰 보았다.
- 1: 서버가 짓는 답은 `channel_closed`, 악수 오류, -32600, -32013, -32014뿐이다. -32014는 판정 3의 7이다.
- 2: 보안 서술자, 원격 거부, 첫 인스턴스, 비밀이 맞기 전에는 요청을 받지 않음.
- 3: 기능. Cryptography는 판정 요청 1로 받았다. Authorization의 자리는 F1이다.
- 4: 띄우기 없음.
- 5: 손 기준을 고치지 않았다.
- 6: -32600 시험이 있다.
- 7: 판정 3의 4다.

## 결함
F1 [경미] `crates/hbs_control_mcp/Cargo.toml`의 `[target.'cfg(windows)'.dependencies]`. 지시 판단 3("필요한 만큼만"), `dependencies.md`의 「`windows`의 기능 규칙」("필요한 기능만").
   실패 방식: 제품 의존이 Win32_Security_Authorization을 켠다. 그 모듈을 쓰는 곳은 `tests/host/mod.rs`의 `GetSecurityInfo`뿐이다. `src/**`는 쓰지 않는다(매니페스트 주석도 "in the tests"라 적는다). 그래서 `hbs_assist`와 앱의 그래프가 제품 코드가 쓰지 않는 기능을 켠 채로 빌드된다. 기대: 제품 의존에는 제품 코드가 쓰는 기능만 있다. `hbs_rpc`의 `Win32_System_Console`처럼, 시험만 쓰는 기능은 제품 의존에 들지 않는다.

F2 [경미] `src/host.rs`의 `Shared::write_line`과 `first_message`, `src/pipe.rs`의 `is_pipe_end`. 정직성(원인을 다르게 말함). 골격의 `ChannelEnd::Closed`("The server closed its end")와 `ChannelError::Ended`의 뜻.
   실패 방식:
   - `reply`: 서버가 자기 끝을 닫은 뒤(에이전트가 끝나 서버가 종료함), 읽는 스레드가 그 끝을 보기 전에 앱이 `reply`를 부를 수 있다. 그러면 쓰기가 실패하고(ERROR_NO_DATA 232 또는 ERROR_BROKEN_PIPE), `reply`는 `Err(ChannelError::Io("The pipe is being closed. (os error 232)"))`를 돌려준다. 곧이어 사건은 `Ended(Closed)`다.
   - 인사: 손님이 인사를 쓰고 답을 읽기 전에 끊으면, 인사의 답을 쓰지 못한 채널이 `Ended(ChannelEnd::Io(...))`로 끝난다.
   - 원인: `is_pipe_end`는 ERROR_BROKEN_PIPE와 ERROR_PIPE_NOT_CONNECTED만 끝으로 본다. 쓰기 쪽 실패는 어느 것이든 그 판별을 거치지 않는다.
   - 기대: 상대가 닫아서 생긴 끝은 쓰기에서도 읽기와 같이 끝이다. `reply`는 `Ended(Closed)`, 채널은 `Ended(Closed)`다.

F3 [경미] `tests/server/mod.rs`의 replay와 손 기준의 차례. 시험의 질: 수용 기준 2·3의 악수 실패는 인사의 답보다 먼저 온 `initialize`에도 성립해야 한다(계약 6.3절 "인사가 거부되면 MCP 악수가 그 원인으로 실패한다").
   실패 방식: 열여덟 손 기준이 모두 인사의 `p<` 답을 `a> initialize` 앞에 두고, replay는 그 차례로 쓴다. 두 줄은 서버의 다른 읽는 스레드가 읽는다. 그래서 `initialize`가 인사의 답보다 먼저 호출 스레드에 닿는 길(`Session::initialize`에 미루기, `greeted`)은 스레드의 때에 따라서만 돈다. 변이 하나를 보자: 인사의 답을 기다리지 않고 `Channel::Greeting`에서 `initialize`에 곧바로 성공을 답하는 서버. 이 변이는 `ticket-refused`에서 -32030 줄이 먼저 처리되면(보통의 차례) 시험을 통과한다. 기대: 이 변이에서 시험이 늘 실패한다.

## 계약의 문제
1. **철회가 이미 답한 요청을 가리킬 수 있다.**
   - 계약 6.4절은 `operate.withdraw`의 `request`를 "앱이 아직 답하지 않은 것"이라 적는다.
   - 경합의 차례: 앱의 답 줄이 파이프에 이미 있고, 에이전트의 취소가 stdin에 거의 같은 때 온다. 두 줄은 서버의 다른 스레드가 읽으므로 취소가 먼저 호출 스레드에 닿을 수 있다. 그러면 서버는 앱이 답한 요청의 철회를 보낸다. 답은 버리므로 에이전트에게는 6.5절 그대로다.
   - 앱 쪽(A)은 이미 답한 요청의 `Withdrawn`을 받을 수 있다.
   - 계약의 그 낱말은 손 기준의 성질이다(`every_operate_reference_is_json_rpc_in_order`가 본다). 실행 중의 보장은 아니다. A의 읽기에 적혀야 한다.
2. **`Channel::reply`는 줄이 파이프에 들 때까지 막힌다.**
   - 서버가 파이프를 읽지 않으면 한도 없이 기다린다. 예: 에이전트가 stdout을 읽지 않아 서버의 호출 스레드가 막히고, 서버의 sync 채널(16)과 파이프 버퍼(64 KB)가 찬 경우.
   - 계약 10절의 서명은 동기이고 그 비용을 적지 않는다. A가 gpui 주 스레드에서 부르면 앱이 멈출 수 있다(`AGENTS.md` 11절의 1 ms 규칙).
   - `close`와 `Drop`의 join은 멈춤 사건이 끝내므로 한도가 있다.
3. **-32014(판정 3의 7)과 계약 41의 차이.**
   - 6.5절은 "프레임 한도는 계약 41과 같다"고 적는다.
   - 계약 41의 서버(`hbs_knowledge_mcp`)는 답 줄이 넘으면 먼저 id를 담은 `isError` 결과(`response_frame_limit`)를 쓰고, 그것도 넘을 때만 id 없는 -32014를 쓴다(-32014: "식별자를 포함한 최소 응답도 한도 초과").
   - 이 서버는 곧바로 id 없는 -32014다. 그 `tools/call`에는 끝내 자기 id로 된 답이 없다.
   - 판정이 받은 읽기이므로 결함으로 올리지 않는다. 다만 10절과 6.5절을 맞출 때 6.5·6.6절의 글이 이 다름을 말해야 한다.
4. **계약 문서에 판정 전의 글이 남아 있다(판정의 「AIC-M 수정 회차 또는 AIC-A」 몫).**
   - 10절의 코드 블록: `serve(..., input: impl BufRead, ...)`, `ChannelError { NotInThisStage, ... }`, 「의존」 줄의 "M이 더한다".
   - 상태 줄 한 문장 안에 "본문이 필요한 자리는 `NotInThisStage`다"와 "이 크레이트에 `NotInThisStage`가 없다"가 함께 있다. 같은 줄의 "주도 세션의 판정을 기다린다"도 남아 있다.
   - `dependencies.md`의 `windows` 행과 기능 규칙 문단의 "판정을 기다린다"도 남아 있다(요청 1은 받았다).

## 확인하지 못한 것
- cargo, 핵심 gate, 보고의 변이 M1~M9를 다시 돌리지 않았다. gate PASS와 시험 수(소스 안 3, 통합 22)는 보고의 것이다.
- 원격 손님의 실제 거부는 시험할 수 없다. 시험이 보는 것은 손님 핸들의 `GetNamedPipeInfo`가 0x8을 보이는 것이다. 그 함수의 문서는 이 비트를 출력으로 적지 않는다. 보고가 0x1과 0x9로 먼저 확인했다.
- `host::tests::a_pipe_made_first_by_another_is_not_joined`는 `is_err()`만 본다. 실패가 `FILE_FLAG_FIRST_PIPE_INSTANCE` 때문인지(최대 인스턴스 수 255와 1의 차이 같은 다른 원인이 아닌지)는 보고의 변이 M8에 기댄다.
- 실제 에이전트가 MCP 서버를 띄우는 자리는 확인하지 못했다. 제한 토큰, AppContainer, 낮은 무결성 수준에서는 이 사용자 SID 하나의 DACL과 기본 무결성 표지가 서버의 열기를 거부해, 서버의 악수가 -32021(시스템의 글)이 될 수 있다. 계약 12절의 소유자 확인에 속한다.
- 서버의 `SECURITY_IDENTIFICATION` 열기는 시험이 없다. 계약이 요구하지 않는 설계 결정이다.
- 상한 `QUEUED_CALLS`, `INPUT_QUEUE`, `EVENT_CAPACITY`에 닿는 시험이 없다. 상한에서의 동작은 읽어서만 확인했다: 입력을 읽지 않으므로 그동안 취소, `ping`, 입력의 끝도 읽지 않는다(보고의 「남은 것」 8).

REVIEW AIC-M 18f2503376fdd812a853cdec85c7bcc85e094c67 verdict=PASS

# S47-X 검토 (6단계, 렌즈 B 프로토콜)
- reviewed_commit: 6d48d88de32ced0732d5c2db74c4c1759ead17cb | base: ed4d3360181a265e3e1293c4e2dab4e354cfe306 | verdict: 수정 필요

## 수행한 검증

- 읽은 것: `brief.md`, `scope.txt`, `plan-6.md`, `report-6.md`, `review-brief-6.md`, 판정 `S3-C\decisions.md` 64·74·80~85절, `AGENTS.md`, 설계 11장(표 20·28행, 규칙 5), `docs/spec/zed-reference.md` 4.2~4.5절, ADR 0037(main의 판, A의 5), `tools/README.md`의 전송 필드 규칙과 `tools/policy/layers.json`의 차이.
- 차이: `git diff ed4d3360...6d48d88d`에서 렌즈 B의 몫을 끝까지 읽었다. `crates/hbs_wire`(새 `acp`, `acp/config`, `knowledge`와 하위 모듈 전부, `Cargo.toml`, 시험), `crates/hbs_knowledge_mcp` 전부, `crates/hbs_agent`의 `acp/` 전부와 `conversation.rs`, `launch_line.rs`, 시험 둘(`tests/session`, `src/acp/tests.rs`), `fixtures/s6/acp/*`, `fixtures/s6/knowledge/*`, `fixtures/s6/scenario/review.script`, 계약 글 `hbs_knowledge_mcp.md`, `hbs_agent.md`, `hbs_assist.md`, `hbs_wire.md`·`hbs_cli.md`·`hbstudio.md`·`hbs_record.md`의 차이. `hbs_assist`의 `peer.rs`, `session.rs`(권한 카드), `display.rs`와 `hbstudio/tests/stage6/mod.rs`는 프로토콜이 닿는 곳만 읽었다. 커밋 `0005516e`(S6-C 42)의 `--stat`으로 legacy 시험이 옮겨지지 않고 지워진 것을 확인했다(`git show ed4d3360:legacy/...`로 옛 시험 이름을 읽음).
- 묶음 A~D의 바이트 보존: base 이후 `crates/hbs_rpc`, `hbs_link`, `hbs_engine_client`, `hbs_adapter`, `hbs_engine`, `hbs_simhost`, 드라이버 셋, `hbs_transport`, `hbs_run_store`의 변경이 없다. `hbs_wire`는 `lib.rs`에 모듈 둘(`acp`, `knowledge`)을 더하고 `Cargo.toml`에 의존을 더했을 뿐 기존 모듈은 그대로다. `fixtures/s1`~`s5`에서 바뀐 것은 `fixtures/s5/ui/debug.keys`(화면 키 표, 판 1→2) 하나이고 전송 대화록이 아니다. 동결된 묶음을 바꾼 곳은 찾지 못했다.
- 손 기준의 값: `child_checks_and_projects_the_exact_submitted_text`의 다이제스트 리터럴이 `test Example\r\n  wait 5 ms\r\n`의 SHA-256(`c7bbef82…592789`)과 같음을 따로 계산해 확인했다.
- 공개 명세 대조(이 검토 중에 공개 페이지를 읽음, 비공개 값은 보내지 않음): MCP 2025-11-25 tools 절(알 수 없는 도구의 예시 오류 코드 -32602, 프로토콜 오류와 `isError: true` 도구 실행 오류의 구분, 입력 검증 오류는 후자), ACP tool-calls 절과 schema(`session/request_permission`의 `toolCall`은 `ToolCallUpdate`이고 "All fields except `toolCallId` are optional in updates", `InitializeResponse`의 `agentCapabilities`와 `authMethods`는 기본값이 있고 필수는 `protocolVersion`뿐, `session/new`의 `auth_required`(-32000)).
- cargo와 gate는 돌리지 않았다(지시). 파일은 이 검토 파일 말고 고치지 않았다.

## 수용 기준 대조

| 기준·행 | 렌즈 B에서 본 것 | 판단 |
|---|---|---|
| S6-C 41, S6-N1 (스냅샷 판 2, 쪽, 손 바이트) | 손 스냅샷 왕복(`the_hand_snapshot_has_one_encoding_and_exact_typed_values`)은 항목 종류 셋과 값 종류 하나만 덮는다. `static_input`은 빈 손 바이트뿐이다. 쪽 130개 = 64·64·2와 끝 위치는 `Snapshot::page`에서 단언한다 | 일부(F3, F11) |
| S6-C 41, S6-N4 (MCP 악수, 쪽 조회, check·plan) | 악수 전 거부(initialize 전만), 쪽 조회, execute 거부, 원문 다이제스트·5 ms·미해석을 실제 자식에서 본다. 응답은 필드 몇 개만 본다 | 일부(F3, F6, F7, F8) |
| S6-C 42, S6-N5 (ACP v1 대화) | `session/new`·한 번 허용·실행 거절·취소·취소한 권한 응답을 손 대화록과 JSON 값으로 통째로 견준다. 인증, 늦은 응답, EOF, 거절 선택지 없음의 턴 취소, 턴 밖 권한은 손 대화록과 시험이 없다 | 미충족(F1, F2, F5, F10) |
| ACC-6.1의 ACP 몫 | `scripted_session_reviews_only_the_copy_refuses_execute_and_cancels_once`, `a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation` | 일부(F1, F5) |
| ACC-6.3의 프로토콜 몫 | MCP: 도구 목록을 정확히 셋으로 단언하고 `execute`는 오류다. ACP: `kind: "execute"`가 실린 권한만 거절을 시험한다 | 일부(F2) |
| 전송 필드 이름이 `hbs_wire`에만 | ACP 필드와 메서드 이름은 `hbs_agent`에, 지식 멤버 이름은 `hbs_knowledge_mcp` 시험에 리터럴로 있다. 등록 요청이 보고에 없다 | 미충족(F4) |
| 묶음 A~D의 바이트 보존 | 위 "수행한 검증" | 충족 |

## 결함

F1 [주요] `fixtures/s6/acp/*`, `crates/hbs_agent/src/acp/events.rs`, `acp/mod.rs`, `acp/wire.rs`, `crates/hbs_agent/tests/session/mod.rs`, `src/acp/tests.rs`. 어긴 요구: `plan-6.md` S6-C 42 행("손 ACP 대화록에 인증, 한 차례 허용·거절, 실행 거부, 취소 응답·늦은 응답·EOF를 포함한다"), 계약 42(`hbs_agent.md`: "거절 선택지가 없으면 그 턴을 취소한다", "취소 뒤 도착한 권한과 늦은 응답도 그 세션의 사건으로 남긴다", "시작 실패, 닫기, 취소와 EOF는 각 단계의 결과를 보존한다"), AGENTS 12절.
   커밋 `0005516e`는 legacy의 ACP 코드(`events.rs`, `policy.rs`, `wire.rs`, `display.rs`)를 그대로 옮기고 그 시험(`tests/acp.rs` 1076줄, `src/acp/tests.rs` 320줄, `tests/display.rs`, `tests/conversation.rs`)은 옮기지 않고 지웠다. 지금 `hbs_agent`의 시험은 13개이고, 손 대화록 넷(`turn-v1.jsonl`, `supervised-turn.script`, `config.script`, `review.script`)에는 인증 필요 오류(-32000)와 `authMethods`, 취소 뒤나 턴이 끝난 뒤에 오는 권한 요청, 턴 도중의 EOF·프로세스 종료, 판 불일치, 거절 선택지 없는 권한의 턴 취소, 지원하지 않는 요청(-32601), 겹친 요청 id, 요청 상한, 작업 폴더 밖 `locations`가 없다. 그래서 `Rejected{authentication_required}`, `Resolution::TurnCancelled`, `Event::InactivePermission`, 프롬프트 중 `ErrorKind::NoResponse`의 정리, `VersionMismatch`, `hbs_agent` 안의 `NoRejectOption` 취소 길, `UnsupportedRequest`, `DuplicateRequest`, `RequestLimit`, 이벤트 길의 `Denial::OutsideWorkspace`를 아무 시험도 지나지 않는다.
   실패 방식: (가) `Events::handle`에서 `cancelled`인 턴의 권한 요청을 `AwaitingDecision`으로 돌려도, (나) 턴이 끝난 뒤의 권한 요청에 답을 쓰지 않게 해도, (다) `wire::result`의 `-32000` 비교를 지워 인증 필요가 일반 거부로 보여도, (라) 프롬프트 도중 상대 stdout이 닫혔을 때 트리를 끝내지 않아도, (마) 거절 선택지가 없을 때 `session/cancel`을 보내지 않아도 모든 시험이 통과한다. 기대: 이 길마다 손으로 쓴 대화록 줄이 있고, 위 변이에서 실패하는 시험이 있다.

F2 [주요] `crates/hbs_agent/src/acp/policy.rs` 5~13행, `acp/events.rs` 130~133행, `crates/hbs_assist/src/session.rs` 156행. 어긴 요구: 계약 42 "`execute`와 작업 디렉터리 바깥의 경로는 거부한다", ACC-6.3(실행 요청 거부).
   거부는 권한 요청의 `toolCall.kind`와 `toolCall.locations`만 본다. ACP에서 `toolCall`은 `ToolCallUpdate`이고 `toolCallId` 말고는 모두 생략할 수 있다. 같은 세션에서 앞서 `session/update`의 `tool_call`로 알린 `kind`와 `locations`를 권한 요청에 잇지 않는다. `hbs_assist`의 카드 거르기도 `permission.kind`만 본다.
   실패 방식: 상대가 `session/update`로 `{"sessionUpdate":"tool_call","toolCallId":"t","title":"run","kind":"execute","locations":[{"path":"<작업 폴더 밖 절대 경로>"}]}`를 보낸 뒤 `session/request_permission`을 `toolCall: {"toolCallId":"t"}`와 `allow_once`·`reject_once` 선택지로 보내면, `Resolution::AwaitingDecision`이 나오고 대화 패널에 고를 수 있는 "허용" 카드가 생긴다. 기대: 그 요청은 `Denial::Execute`(또는 `OutsideWorkspace`)로 거절 선택지가 자동으로 답해지고 사람에게 허용 선택이 가지 않는다. `kind` 없는 권한 요청을 쓰는 시험은 없다.

F3 [주요] `docs/interfaces/hbs_knowledge_mcp.md`, `hbs_wire.md` 끝 문단, `fixtures/s6/knowledge/snapshot-v2.json`·`static-v2.json`, `crates/hbs_wire/src/knowledge/static_input.rs`와 하위 셋, `knowledge/calculation.rs`, `crates/hbs_wire/tests/knowledge/mod.rs`, `crates/hbs_knowledge_mcp/tests/`. 어긴 요구: 설계 11장 규칙 5("기준 대화록은 명세에서 손으로 쓴다"), AGENTS 12절(무손실 왕복, 손 fixture), `plan-6.md` S6-C 41·S6-N1 행("독립된 예상 페이지", "손 기준 왕복").
   `hbs_wire.md`는 판 2의 정적 선언과 계산 응답 형식이 계약 41에 있다고 가리키지만, `hbs_knowledge_mcp.md`는 그것을 산문으로만 적고 멤버 이름·모양을 적지 않는다(`static_input`의 `units`·`pins`·`devices`·`commands`·`vendors`·`conflicts`·`profile`·`unavailable`과 그 안의 튜플 배열, 응답의 `source_digest`·`diagnostics[].{severity,layer,kind,message,range,excerpt}`·`unavailable`·`plan`·`timeline`의 중첩 `parts`). 손 바이트는 항목 종류 일곱 가운데 `device_type`, `role`, `variable` 셋과 값 종류 아홉 가운데 `quantity` 하나, 빈 `static_input` 하나뿐이다. 계산 응답과 오류 응답에는 손 바이트가 없고 시험은 필드 몇 개를 고른다. 오류 코드 -32010, -32011, -32013, -32014, -32020은 시험이 단언하지만 계약에 없다. 비어 있지 않은 `static_input`의 왕복(`typed_snapshot_binds_pack_units_and_dut_limits_after_roundtrip`)은 시험 대상이 만든 바이트를 시험 대상이 읽는다.
   실패 방식: `Entry::Command`의 `needs_groups`를 다른 이름으로 바꾸거나, `pins`를 `[["n",1]]`에서 객체로 바꾸거나, `DeclaredValue::Bytes`·`Withheld`의 철자를 바꾸거나, `timeline.tests[].body`를 `steps`로 바꾸어도 모든 시험이 통과한다. 기대: 계약 글이 판 2의 멤버를 적고, 그 멤버마다 바꾸면 실패하는 손 바이트(쪽 응답과 계산 응답 포함)가 있다.

F4 [주요] `crates/hbs_agent/src/acp/wire.rs`(56~95행 `session_params`가 `{"cwd":…,"mcpServers":…, "_meta":…}`를, 188~214행 `prompt`가 `{"sessionId":…,"prompt":[…]}`를 `format!`으로 쓴다. 읽는 쪽은 `protocolVersion`, `agentCapabilities`, `authMethods`, `sessionId`, `stopReason`, `update`, `sessionUpdate`, `toolCall`, `toolCallId`, `options`, `optionId`, `kind`, `locations`, `path`와 갱신 종류 열넷), `acp/mod.rs`(`"initialize"`, `"session/new"`, `"session/prompt"`, `"session/cancel"`), `acp/events.rs`(`"session/update"`, `"session/request_permission"`), `acp/wire/display.rs`, `crates/hbs_knowledge_mcp/src/server.rs`(MCP 메서드 이름), `crates/hbs_knowledge_mcp/tests/protocol.rs` 38~44행·`tests/queries/stdio.rs` 78~82행·`tests/queries/calculation.rs` 59~60행(지식 멤버 `registry_generation`, `next_offset`, `source_digest`, `registry_digest`, `knowledge_page`를 리터럴로 씀). 어긴 요구: AGENTS 5절의 5("전송 필드 이름은 wire에만 있다"), 설계 11장 규칙 5, 판정 64절 K34(밖의 시험은 `hbs_wire`의 상수를 쓴다), 판정 74절의 8(새 전송 필드·키 이름은 "리드에게 요청"에 적는다).
   S6-C 42가 ACP 본문 몇 개만 `hbs_wire::acp`로 옮겨 같은 프로토콜의 이름이 두 크레이트에 나뉘었다. 지식 스냅샷은 설계 11장 20행이 `hbs_wire`의 몫으로 적는데 그 멤버 이름이 `hbs_knowledge_mcp` 시험에 있다. `report-6.md`의 "리드에게 요청"에 ACP·MCP·지식 이름의 등록 요청이 없다. 지금 gate가 통과하는 것은 이 이름들이 `wire-fields.txt`·`wire-keys.txt`에 없기 때문이다.
   실패 방식: 주도 세션이 지식 멤버(예: `registry_generation`)나 ACP 멤버(예: `sessionId`)를 목록에 넣으면 그 즉시 `hbs_knowledge_mcp` 시험과 `hbs_agent`가 scans 단계에서 거부된다. 오늘은 ACP 멤버 하나의 철자를 `hbs_agent`에서만 바꿔도 `hbs_wire`가 모른다. 기대: 이름이 `hbs_wire`(또는 주도 세션이 정한 예외 크레이트)에만 있고, 새 이름의 등록 요청이 단계 보고에 있다.

F5 [경미] `crates/hbs_agent/src/acp/tests.rs` 29~32행, `crates/hbstudio/tests/stage6/mod.rs` 243~246행, `crates/hbs_agent/src/launch_line.rs` 12행. 어긴 요구: AGENTS 12절(시험은 동작이 깨지면 실패해야 한다), 설계 11장 규칙 5.
   (가) `hand_turn_retains_speaker_content_and_rejects_execute_even_with_a_permission_card`는 `turn-v1.jsonl`의 거절 응답 줄을 읽어 그 줄 자신에 `"reject"`가 있는지 본다. 제품이 쓰는 응답(`hbs_wire::acp::permission_reply`)과 견주지 않는다. (나) 앱 시험은 `review.script`의 `>` 줄과 일지를 견주지 않고 낱말 셋(`session/prompt`, `selected`, `hbs_knowledge_mcp.exe`)의 포함만 본다. (다) Claude의 `session/new`에 실리는 `_meta`(`{"claudeCode":{"options":{"strictMcpConfig":true}}}`, 참고서 4.5절의 Claude 격리 옵션)는 어느 손 대화록에도, 어느 시험에도 없다.
   실패 방식: (가) `permission_reply`가 `"optionId"`를 다른 이름으로 써도 이 시험은 통과한다. (나) 앱이 `session/new`에 다른 스냅샷 경로나 `_meta`를 더하거나 같은 프롬프트를 두 번 보내도 앱 시험은 통과한다. (다) `session_params`가 `_meta`를 빠뜨려도 모든 시험이 통과한다. 기대: 손 대화록의 클라이언트 줄과 제품이 보낸 줄을 견주는 단언이 있다.

F6 [경미] `crates/hbs_knowledge_mcp/tests/protocol.rs`, `tests/queries/stdio.rs`, `fixtures/s6/knowledge/read-only-v2.jsonl`. 어긴 요구: 계약 41 "악수는 initialize, notifications/initialized 순서다. 초기화가 끝난 뒤 tools/list와 tools/call을 제공한다", AGENTS 12절. 보고서는 이 시험이 "악수 전 도구 수락"을 검출한다고 적는다.
   손 입력은 initialize 앞의 tools/list만 거부를 본다. initialize와 initialized 사이의 요청, 두 번째 initialize, initialize 응답의 `capabilities`·`serverInfo`, 판 협상(지원하지 않는 판을 청했을 때), 도구 목록의 `inputSchema`, MCP를 거친 끝 위치(offset = total)와 끝을 넘는 위치는 단언하지 않는다. 시험 이름의 "immutable"도 확인하지 않는다(서버가 시작한 뒤 파일이 바뀌는 경우가 없다).
   실패 방식: `Session::request`의 initialize가 곧바로 `Phase::Ready`로 가도, 응답에 `"resources":{}`를 더해도, 청한 판을 그대로 메아리쳐도, 도구마다 파일을 다시 읽어도 두 시험이 통과한다. 기대: 이 변이마다 실패하는 손 입력 줄과 단언이 있다.

F7 [경미] `crates/hbs_wire/src/knowledge/mcp.rs` 133행, `crates/hbs_knowledge_mcp/src/server.rs` 52~70행, `calculate.rs` 17~29행. 어긴 요구: 계약 41 "원래 JSON-RPC 식별자와 요청·응답 경계는 계약 10을 따른다"의 바탕인 MCP 명세(tools 절: 알 수 없는 도구는 -32602 예시의 프로토콜 오류, 값 범위 같은 입력 검증 오류는 `isError: true`의 도구 실행 오류).
   알 수 없는 도구(`execute` 포함)에 -32601(Method not found)을 돌려준다. 끝을 넘는 offset, 원문·줄 한도 초과, 정적 선언 없음은 모두 JSON-RPC 오류(-32602, -32013, -32020)다. 계약은 어느 쪽으로 보낼지 적지 않는다.
   실패 방식: `tools/call`에 `{"name":"execute"}`를 보내면 `tools/call` 메서드가 없다는 뜻의 코드가 온다. `knowledge_page`에 `offset: 999`를 보내면 원인이 도구 결과가 아닌 프로토콜 오류의 `data`에만 있어 클라이언트가 모델에 건네지 않을 수 있다. 기대: 계약이 오류 분류를 정하고 코드가 명세의 분류를 따른다(또는 다르게 정한 이유를 계약이 적는다).

F8 [경미] `crates/hbs_wire/src/knowledge.rs` 9행(`PAGE_ITEMS`), `crates/hbs_knowledge_mcp/src/server.rs` 9·152~157행, `calculate.rs` 6·17행, 계약 41 "쪽은 … 최대 64개", "RPC 프레임 한도와 원문 2,097,152바이트 … 한도를 각각 적용한다". 어긴 요구: AGENTS 2절의 2·6(모르는 것과 없는 것을 그대로 보임), 계약 41(쪽 조회로 스냅샷 전체를 읽음).
   쪽은 항목 수로만 자르고, 응답 줄이 256 KiB(`hbs_rpc::MAX_LINE_BYTES`)를 넘으면 그 응답을 -32014로 바꾼다. 요청 줄도 256 KiB가 한도라서 원문 2 MiB 검사(`TEXT_BYTES`)는 서버를 거쳐서는 닿을 수 없다. -32014의 길은 시험이 없다.
   실패 방식: 명령 64개가 각각 약 5 KiB의 도움말과 매개변수를 가진 스냅샷에서 그 쪽은 언제나 -32014이고, 그 offset의 항목은 어느 쪽으로도 읽을 수 없다(다음 위치도 오지 않는다). 약 150 KiB 원문의 `plan`도 같은 오류로 끝난다. 기대: 스냅샷의 모든 항목이 어떤 쪽으로든 읽히거나, 계약이 그 한계를 이름 붙여 적고 시험이 그 길을 본다.

F9 [경미] `crates/hbs_agent/src/conversation.rs` 172~175행, `crates/hbs_knowledge_mcp/src/snapshot.rs` 47~66행, `tests/queries/stdio.rs` 24·61행. 어긴 요구: 계약 41 "실행 인자는 `--snapshot <절대 경로>` 한 쌍이다", AGENTS 10절(쓰지 않는 코드), 12절.
   띄우는 쪽(`hbs_agent`)과 받는 쪽(`hbs_knowledge_mcp::parse_server_args`)이 인자 철자를 따로 가진다. 지식 서버의 프로세스 시험은 자기 크레이트의 `server_args`로 인자를 지으므로 두 쪽이 맞는지 아무 시험도 보지 않는다. `server_args`와 `MAX_REQUEST_BYTES`는 제품 어디에서도 쓰지 않는다.
   실패 방식: `hbs_knowledge_mcp`의 `server_args`와 `parse_server_args`를 함께 `--input`으로 바꾸면 모든 시험이 통과하고, 실제 대화에서는 에이전트가 띄운 지식 서버가 `Shape` 오류로 끝나 지식 통로가 없다. 기대: 서버 시험이 손 대화록(`supervised-turn.script`)과 같은 손 인자로 서버를 띄운다.

F10 [경미] `crates/hbs_agent/src/acp/wire.rs` 130~133행. 어긴 요구: 계약 42의 ACP v1 대화(ACP schema에서 `InitializeResponse`의 필수 멤버는 `protocolVersion`뿐이고 `agentCapabilities`는 기본값 `{}`가 있다).
   실패 방식: 명세를 따르는 상대가 `{"protocolVersion":1}`로 답하면 `Invalid(MissingField result.agentCapabilities)`가 되고 트리를 끝내 대화를 열 수 없다. 기대: 명세가 허용하는 응답으로 대화가 열리거나, 계약이 더 좁게 받는 이유를 적고 시험이 그 거부를 본다.

F11 [경미] `crates/hbs_wire/src/knowledge.rs` 168~178행(`Snapshot::decode`), `tests/knowledge/mod.rs` 81~98행. 어긴 요구: 계약 41 "모르는 판 … 은 오류로 보인다", AGENTS 2절의 2.
   `deny_unknown_fields`가 판 검사보다 먼저 돈다. 시험의 판 3은 멤버가 판 2와 같아서 판 오류가 난다.
   실패 방식: `snapshot_version: 3`에 새 멤버 하나가 더해진 파일을 주면 오류가 "unknown field …"이고 `이 버전이 모르는 판 3`이 아니다. 악수의 -32020 `data`도 그 글이다. 기대: 판이 다르면 원인이 판으로 보인다.

F12 [경미] `docs/interfaces/hbs_wire.md` 5행, `crates/hbs_wire/src/lib.rs` 1~5행, `docs/interfaces/hbs_knowledge_mcp.md` "원문의 정적 계산" 둘째 문단, `crates/hbs_wire/src/knowledge.rs` 122~136행, `knowledge/calculation.rs` 64·68행, `crates/hbs_knowledge_mcp/src/calculate.rs` 19행. 어긴 요구: brief "뒤 커밋은 거짓이 된 문장만 고친다", 판정 80절의 10의 원칙(전송 멤버에 호스트가 지은 문장과 Rust `Debug` 꼴을 싣지 않는다), ADR 0037 A의 5.
   (가) `hbs_wire.md`는 지금도 "`hbs_text`, `hbs_schema`, `hbs_record`에 의존한다. 외부 크레이트는 `serde`와 `serde_json`(기능 `preserve_order`, `raw_value`)"이라 적는데, 이 단계에서 `hbs_plan`, `hbs_script`, `hbs_catalog`, `hbs_bench`와 serde `derive`가 더해졌다. 크레이트 문서도 묶음 A·B와 기록 줄만 적는다. (나) 계약 41은 진단 멤버를 "종류·심각도·층·반열린 바이트 범위·원문 조각"으로 적는데 응답에는 `message`(호스트가 지은 글)가 더 있다. (다) MCP 응답의 `data`에 호스트가 지은 한국어 문장(`스냅샷 위치 {n} · 항목 수 {m}`, `이 버전이 모르는 판 {v}`), 영어 `message`, Rust `Debug` 꼴(`format!("{e:?}")`, -32602의 원문 해석 오류와 -32603의 계획 투영 오류)이 섞인다.
   실패 방식: `knowledge_page`에 끝을 넘는 offset을 보내면 화면 언어가 영어여도 에이전트는 한국어 문장을 받고, 원문 해석 오류에는 Rust 타입 이름이 그대로 간다. 계약 글로는 응답의 멤버와 글의 출처를 알 수 없다. 기대: 계약 글이 코드와 맞고, 전송 멤버의 글이 계약이 정한 닫힌 철자나 받은 원문이다.

## 계약의 문제

1. **ACP의 모양은 누구의 것인가(F4).** 설계 11장 20행은 `hbs_wire`의 몫을 "장비 프로토콜, 제어 프로토콜, 기록 줄, 지식 스냅샷"으로 적고 ACP를 넣지 않는다. 28행은 `hbs_agent`를 "ACP 클라이언트"라 적는다. 규칙 5는 전송 필드 이름 전체를 `hbs_wire`에 둔다. 6단계는 ACP 본문 일부만 `hbs_wire::acp`로 옮겼다. `hbs_rpc`의 MCP 필드처럼 예외로 둘지, `hbs_wire`로 모을지 주도 세션의 판정이 필요하다. 지식 멤버는 20행대로 `hbs_wire`의 것이므로 이 물음과 별개다.
2. **이름 없는 권한 요청(F2).** 계약 42는 "`execute`… 는 거부한다"고만 적는다. ACP에서 권한 요청의 `toolCall`은 생략 가능한 갱신이라, 거부의 근거를 권한 요청 하나에서만 찾을지, 앞선 `tool_call` 갱신에서 이을지, `kind`가 없는 요청을 어떻게 볼지 계약이 정하지 않는다.
3. **쪽과 프레임의 한도(F8).** 계약 41은 쪽을 항목 수로, 프레임을 바이트로 한정하고, 원문 2 MiB 예산을 256 KiB 프레임 안에 둔다. 셋의 관계(어느 것이 먼저 걸리는가, 넘으면 무엇을 보이는가)가 계약에 없다.
4. **MCP 오류의 분류(F7).** 프로토콜 오류와 도구 실행 오류(`isError: true`) 가운데 어느 것으로 보낼지, 그리고 지식 서버의 고유 코드(-32010~-32020)가 계약에 없다.

## 확인하지 못한 것

- cargo를 돌리지 않았으므로 시험이 통과한다는 것은 보고와 gate 기록을 따랐다. serde의 내부 태그 enum에 `deny_unknown_fields`가 실제로 거는지는 `structural_private_fields_a_duplicate_or_an_unknown_version_are_refused`가 통과한다는 보고에 기댔다.
- 실제 에이전트(Claude 어댑터, Copilot `--acp`, Codex 어댑터)가 권한 요청에 `kind`·`locations`를 다시 싣는지, Claude 어댑터가 `_meta.claudeCode.options.strictMcpConfig`를 따르는지, 실제 MCP 클라이언트가 -32601과 프로토콜 오류의 `data`를 모델에 건네는지는 띄우지 않았으므로 모른다(소유자 확인 필요).
- `hbs_agent`의 갱신 종류 표(14개)는 ACP schema 페이지에 있는 이름과 맞는다. 그 페이지에는 `plan_update`, `plan_removed`, `subagent_update`, `session_message`, `session_message_chunk`도 있어 이 판에서는 모르는 값(원문 보존)으로 보인다. `notice`·`compaction_*`은 클라이언트 능력을 알렸을 때만 오는데 Studio는 `clientCapabilities: {}`를 보낸다. 결함으로 보지 않았다.
- 사본 정리, 띄우기 확인, 가린 표지(ACC-6.2), Windows 핸들 몫, 검토 모델과 뷰, S7-CX 내보내기는 렌즈 A·C·D·E의 몫이라 프로토콜이 닿는 곳만 읽었다.

REVIEW S47-X 6d48d88de32ced0732d5c2db74c4c1759ead17cb verdict=수정 필요

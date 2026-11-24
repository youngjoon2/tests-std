# S47-X 검토 (5단계, 렌즈 C 프로토콜)
- reviewed_commit: 33a9282beae0c903487d70138ee6edab1db4b9d5 | base: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | verdict: 수정 필요

## 수행한 검증

- 읽은 것: g2의 `AGENTS.md`, `brief.md`, `scope.txt`, `review-brief-5.md`(렌즈 C 행과 공통 줄), `plan-5.md`, `report-5.md`, `report-4.md`의 둘째 수정 회차 절과 진행 표, `fix-4b.md`, `verify-4.md`(C 항목과 새 문제), 판정 `S3-C/decisions.md` 64·73~79절, `hbs_wire.md` 3·5·9·25·29~33절, `hbs_rpc.md`·`hbs_engine_client.md`·`hbs_link.md`의 새 절.
- diff(`68246e70...33a9282b`)에서 끝까지 읽은 것: `crates/hbs_wire`(src, tests), `crates/hbs_rpc`, `crates/hbs_engine_client`, `fixtures/s5/control` 전부, `fixtures/s4/control`의 둘째 수정 회차 변경, 위 계약 문서의 변경.
- 생산자·소비자 대조로 읽은 것: `hbs_cli/src/engine_control.rs`, `run_bridge/debug.rs`, `bench/service.rs`, `bench/interactive.rs`(일부), `bench/drive/live.rs`(일부), `bench/drive/commands.rs`(일부), `bench/manual.rs`(일부), `bench/monitor.rs`, `bench/discovery.rs`, `packs/management.rs`, `packs/command/values.rs`, `hbs_link/src/command.rs`, `command/process.rs`, `hbs_rpc/src/rpc.rs`(dispatch, end, Writer::push), `mask.rs`, `hbs_view_packs/src/manager.rs`(일부), `hbs_view_monitor/src/form.rs`(일부), 그리고 이 fixture를 읽는 시험 전부(`hbs_wire/tests/{command,control,lines,stage_three_record}`, `hbs_cli/tests/bench_run/{commands.rs,interactive/{manual,packs,streams,transcript}.rs}`, `pack_commands/external.rs`, `hbs_engine_client/tests/{bench,real}`, `hbs_rpc/tests/transport/served.rs`).
- 확인한 사실: g2의 HEAD가 검토 커밋이고 작업 트리가 깨끗하다. `fixtures/s1`~`s3`는 base와 한 바이트도 다르지 않다. 5단계 메서드·키 리터럴은 hbs_wire 밖의 `.rs`에 없다(grep). `crates` 어디에도 `NotInThisStage`와 `NotSupportedYet`이 없다. fixture의 값은 `EXAMPLE…`, `C:/example/…`, 루프백, 반복 문자 다이제스트뿐이다.
- cargo와 gate는 돌리지 않았다(지시대로).

## 수용 기준 대조

| 항목(렌즈 C) | 근거 | 판정 |
|---|---|---|
| 묶음 D 네 요청의 코덱과 멤버 차례 | `command.rs`, `bodies/command.rs`, `every_request_result_and_error_matches_the_hand_written_body_bytes`, `missing_parent_duplicate_role_and_zero_deadline_…` | 충족. 손 기준 자체가 제품 교환과 다르다(F4) |
| 역방향 요청의 상관(같은 id, 역순 답, EOF) | `Server::request`, `callback_ids_match_their_own_direction_on_reverse_order_replies_and_eof`, `hbs_link::command::Exchange`와 `retired_parents_cannot_act_or_consume_a_new_callback_id`, 실제 팩 자식 시험의 `rpc:1`·`rpc:2` 겹침 | 충족. 콜백 거부의 글과 규칙은 F7 |
| 디버그 제어 멤버(`run.debug_start/control/changed`) | 코덱과 손 대화록, 실제 엔진 시험(중단점·step-in·stop·EOF) | 부분. 거부의 글(F1), 엔진 쪽 거부 경로 미시험(F4), 철자 미고정(F5) |
| 모니터·수동(`bench.observe/monitor/manual`) | 코덱, `streams.rs`(구독·낡은 세대 거부·배치), `manual.rs`(유휴 읽기·쓰기·가드 거부) | 부분. 답의 Debug 글(F3), 흐름 제어(F6) |
| 팩 관리(`pack.manage`) | 코덱, `project_development_admission_…`(상주 호스트) | 부분. 멤버 내용과 손 기준(F2) |
| `hbs_wire.md` 33절 동결 기록 | 33절 표 | 부분. 적은 확인 범위의 일부가 사실이 아니고(F4) 멤버 표가 없다(계약의 문제 1) |
| 기존 묶음 A~C의 바이트 보존 | s1~s3 diff 없음. s4의 바뀐 줄은 판정 78.4가 시킨 다시 쓰기다 | 충족 |
| 전송 필드 이름이 hbs_wire에만 | `.rs` grep 결과 없음. CLI 시험은 `command-checks.lines`의 손 조각을 쓴다 | 충족 |
| 모르는 필드와 판 | 제어 요청의 모르는 멤버는 `invalid_request`, 콜백의 모르는 멤버는 거부, 명령 결과의 모르는 멤버는 원문과 `Malformed`, 철자는 `Known::Unrecognized` | 충족. 묶음 D 쪽 규칙은 계약에 없다(F7) |

4단계 둘째 수정 회차의 렌즈 C 몫(판정 78절의 3·4, `fix-4b.md` 4·6):

| 항목 | 상태 | 근거 |
|---|---|---|
| C-F3 | 해결 | `reference_bench_answers_match_the_resident_engine_bytes`가 bench 대화록의 답 바이트를 상주 엔진의 가린 줄과 견준다. 대화록에 호스트가 지은 한국어 글이 없다 |
| C-N1 | 해결(새 몫은 F5) | 어휘 대화록이 종류 60개와 출처 일곱을 변형별로 고정한다. 그 뒤 들어온 `manual_session`, `unavailable`은 고정되지 않았다 |
| C-N2 | 해결(손 바이트는 F5) | `unavailable`(`file_missing`·`file_unreadable`)이 따로 된 멤버이고 원문은 `detail`에 남는다 |
| C-N3 | 해결(철자 고정은 F5) | `DiscoveryIssue`의 닫힌 `kind`와 원문 멤버. 한국어 글과 Debug가 답에서 빠졌다 |
| C-N4 | 해결 | `an_explicit_false_bench_flag_offers_only_the_simulation_target`, `a_simulation_only_handshake_rejects_an_unsolicited_bench_target` |
| C-N5 | 해결 | `fixtures/s4/frozen-product/packs`로 상주 대화록의 입력 해시를 배포 팩과 떼었다 |
| C-N6 | 해결 | `invalid-change.line` 머리 `hbs-lines 1 control`, `client-bench.peer`의 오류 봉투 `error,id,jsonrpc` |
| C-N7 | 해결 | `issues`와 허가 수명이 30절로 옮겨졌다 |
| 78.4 제어 통로 `detail` | 부분 | 벤치 요청의 거부는 철자가 되었다. 남은 호스트 글과 계약에 없는 철자는 F8. 5단계가 더한 제어 멤버는 F1~F3 |

## 결함

F1 [주요] 디버그 제어의 거부 `data.detail`에 호스트가 지은 문장, 한국어 오류 글, Rust Debug가 실린다.
   위치: `crates/hbs_cli/src/engine_control.rs:732`(DebugControl 갈래, `body`·`error_message`), `:928`(DebugReply), `crates/hbs_cli/src/run_bridge/debug.rs:23, 54-96, 98-117`, `crates/hbs_engine/src/debug.rs`의 `reject(...)` 글, `fixtures/s5/control/debug-session.transcript` 9줄.
   어긴 요구: 판정 78절의 4(제어 통로의 `detail`에는 원문이나 닫힌 철자만), 77절의 7, `hbs_wire.md` 29절("호스트의 설명은 진단 출력에 남긴다"), 25.2절("이름은 철자이며 표시 문구가 아니다").
   실패 방식: (가) 끝난 토큰으로 `run.debug_control`을 보내면 답은 `{"code":106,…,"data":{"kind":"invalid_request","detail":"stale debug token"}}`다. 제어가 걸려 있으면 107 `"debug control pending"`, 실행이 없으면 `"no active debug run"`·`"no matching active debug run"`, 상태가 맞지 않으면 `"operation unavailable in this debug state"`, `"cleanup or safety already started"`, 닫힐 때는 `"debug run ended"`가 온다. (나) 몸을 읽지 못하면 `detail`이 `hbs: 엔진 제어: 쓸 수 없음(WrongType { field: "token" }: <받은 줄 전체>)` 꼴의 한국어 문장, Rust Debug, 받은 원문을 합친 글이다. (다) 엔진이 `DebugRejected`가 아닌 오류를 내면 `format!("{error:?}")`가 `detail`이 되고 종류는 `invalid_request`다. 엔진 쪽 실패가 클라이언트의 잘못된 요청으로 보인다. 손 기준도 `"stale debug token"`을 동결한다. 계약에는 디버그 거부의 철자 표가 없다. 기대: 거부의 까닭은 계약의 닫힌 철자나 원문이고, 호스트의 설명은 진단 출력에만 있다.

F2 [주요] `pack.manage` 결과(33절이 동결)의 멤버에 엔진이 지은 한국어 표시 글과 Rust Debug가 들어가고, 손 기준은 제품이 쓰지 않는 꼴이다.
   위치: `crates/hbs_cli/src/packs/management.rs:87-106, 127-134, 213-233, 245-252`, `fixtures/s5/control/pack-management.transcript`, 소비자 `crates/hbs_view_packs/src/manager.rs:131-143, 212-225, 361-378`.
   어긴 요구: 77절의 7(닫힌 철자와 낱말 표, 엔진이 지은 한국어 표시 글을 동결 멤버로 두지 않음), 78절의 4(Debug 꼴 없음), AGENTS 2절의 2·6(모르는 것은 원문과 함께, 없는 것을 다른 값으로 보이지 않음), lead.md 11절.
   실패 방식: (가) 인터프리터를 정하지 않은 Python 팩을 inspect하면 `commands[0].argv[0]`이 실행 파일 경로 대신 `"Python 절대 경로 필요"`다. argv만 읽는 상대는 그 글을 프로그램 경로로 받는다. 화면은 `실행 argv · ["Python 절대 경로 필요", …]`를 그린다. (나) `verification`은 `"<driver>.<capability> · 선언됨"`·`"… · 자기 시뮬레이션과 일치"`, `digest_exclusions`는 한국어 문장 하나(`"외부 코드·Python site-packages·인터프리터·벤더 DLL·실제 장비"`), `files`는 `"<이름> · <다이제스트>"`를 합친 글, `conflict`는 `"팩 충돌 · <RegistryProblem의 Debug>"`이다. 낱말을 바꾸면 동결 바이트가 바뀌고, 받는 쪽은 모르는 값을 구별할 수 없다. (다) `place`·`state`는 철자 표 없는 자유 문자열이다(`input` 같은 값이 계약에 없다). 뷰는 `r.place == "user"`처럼 문자열 비교로 뜻을 읽는다(C-N2와 같은 갈래). (라) 손 기준은 `"files":["entry.py","pack.toml"]`, `"verification":["base: declared"]`, `"digest_exclusions":["interpreter","vendor DLL"]`이다. 이 손 기준은 hbs_wire 코덱 왕복에만 쓰이고, 상주 호스트 시험은 자기가 지은 요청의 답에서 `contains("선언됨")`만 본다. 기대: 멤버마다 닫힌 철자나 원문이 구조로 있고, 손 기준이 제품 답의 바이트와 대조된다.

F3 [주요] `bench.manual` 답의 `detail`과 `bench.monitor`의 `console`에 호스트 표시 글과 Rust Debug가 실린다. `detail`은 계약에 없는 멤버다.
   위치: `crates/hbs_cli/src/bench/manual.rs:420-450`(428 `format!("{r:?}")`, `"{kind} · {text}"` 합침), `crates/hbs_wire/src/control/monitor.rs`의 `ManualResult.detail`, `crates/hbs_cli/src/bench/monitor.rs:83-90, 108-131, 154`, 소비자 `crates/hbs_view_monitor/src/form.rs:316-336`.
   어긴 요구: 78절의 4(Debug 꼴은 화면에 나오지 않음, `detail`에는 원문이나 닫힌 철자), 77절의 7, `hbs_wire.md` 32절(수동 답은 "실제 기록 폴더·사건 번호·결과", 모니터는 읽기 필드·콘솔·손실 수), 33절 동결.
   실패 방식: (가) 무장하지 않은 벤치에 `bench.manual` 동사 `start`를 보내면(`manual_idle_read_and_write_…`의 `denied`) 답의 `detail`은 `RefusalError`의 Rust Debug 글이고, 모니터 폼은 그것을 `수동 기록 · … · 가드 거부 · <Debug>`로 그린다. 같은 사건의 기록 줄은 닫힌 철자(`"error":"effect_refused","detail":{"kind":"setpoint"}`)를 가진다. 시험은 `outcome`만 보고 `detail`을 보지 않는다. (나) 관찰 중에 모르는 구독의 스트림이나 앞선 순번이 오면 `console`에 `"<구독> · 구독의 역할·읽기 알 수 없음 · …"`, `"… · 수신 순번 … · 앞선 순번 …"` 같은 엔진의 한국어 글이 들어간다. 읽기 실패는 이름이 빈 `field:""` 행과 `"<역할>.<읽기> · <kind> · <text>"` 콘솔 줄이 된다. 손 기준 `manual.transcript` 7줄은 같은 경우를 `field:"current"`, `clock:"device"`로 적어 제품의 꼴과 다르다. 기대: 수동 결과의 까닭은 계약에 적힌 멤버에 닫힌 철자와 원문으로 오고, 모니터의 콘솔에는 장비 쪽 줄만 있다.

F4 [주요] 5단계 손 기준 대화록이 제품이 만들 수 없는 교환을 적고, 33절이 적은 소비자가 그 바이트를 대조하지 않는다.
   위치: `fixtures/s5/control/command.transcript`, `debug-session.transcript`, `bench-command.transcript`, `hbs_wire.md` 33절 표, `crates/hbs_cli/tests/bench_run/commands.rs:110-140`, `crates/hbs_cli/src/packs/command/values.rs:13-37`, `crates/hbs_engine_client/tests/real/mod.rs:158-166`, `crates/hbs_wire/tests/control/debug.rs`.
   어긴 요구: `hbs_wire.md` 3절과 25.4.1절의 봉투 차례(오류 답은 `error,id,jsonrpc`), 9.1절(요청 id는 `rpc:1`부터, 대화록은 실제 세션), 33절이 적은 확인 범위, lead.md 11절, AGENTS 12절(동작이 깨지면 실패하는 시험).
   실패 방식: (가) `command.transcript` 11줄과 `debug-session.transcript` 9줄의 오류 봉투가 `{"id":…,"jsonrpc":"2.0","error":…}`다. rpc는 오류 답을 `{"error":…,"id":…,"jsonrpc":"2.0"}`로만 쓴다. 두 줄은 어느 시험도 제품 줄과 견주지 않는다(`debug.rs`는 9줄을 읽지도 않는다). (나) `command.transcript`의 `command.run`은 `rpc:1`이다. 제품의 팩 연결은 늘 `initialize`가 `rpc:1`이고 `command.run`은 `rpc:2`다. 끝난 부모의 콜백을 거부할 때 제품은 `"parent command is closed"`를 쓰는데 손 기준은 `"callback outside command"`다. (다) `bench-command.transcript`는 `> command.run`, `> invoke result` 같은 표지 줄과 `@SPEED@` 자리로 된 상대 대본이다. 제품이 쓴 줄은 `command-checks.lines`의 부분 글 셋(`"method":"command.run"`, `"roles":{"fan":"cooler"}`, `"command":"sample.spin_sample@1"`)으로만 본다. 그래서 호스트가 `command.run`의 `args`를 비우거나(`delay`를 빠뜨림) `deadline_ms`를 다른 단위로 써도(`values::run`의 `div_ceil(1_000_000)`) 모든 시험이 지난다. `values::run`에는 단위 시험도 없다. (라) 33절은 "제품 클라이언트와 실제 시뮬레이션 엔진에서 … 낡은 토큰의 continue 거부"를 관찰한다고 적는다. 실제 시험의 낡은 토큰 continue는 `hbs_engine_client`가 보내기 전에 `Err(NotReady)`로 끝낸다. 엔진 호스트의 `run.debug_control` 거부 갈래(`request_debug`의 토큰·실행 없음·busy, `apply_debug`의 `DebugRejected` 답, `replace-breakpoints`)를 제어 통로로 지나는 시험은 없다. 기대: 동결한 손 기준이 제품이 실제로 쓰는 바이트이고, 33절이 적은 소비자가 그 바이트를 대조한다.

F5 [주요] 동결 표면에 든 새 철자와 선택 멤버 가운데 손 바이트가 없는 것이 많다(C-N1과 같은 갈래).
   위치: `crates/hbs_wire/src/control/debug.rs`, `control/packs.rs`, `control.rs`(DiscoveryIssueKind, EvidenceAbsence, EvidenceSource), `bodies/bench_control/evidence.rs`(`unavailable`), `bodies/monitor_control.rs`, `tests/control/{mod,debug,monitor,bench}.rs`.
   어긴 요구: 78절의 4("손 기준 바이트도 이 꼴로 다시 쓴다"), 77절의 7, 24.3절의 전례(새 몸과 선택 멤버를 손 바이트와 대조), brief의 시험 줄(3단계 검토가 지적한 약점을 되풀이하지 않음), AGENTS 12절.
   실패 방식(아래 변이를 넣어도 모든 시험이 지난다): (가) `DebugOperation`의 `step-over`와 `step-out`을 맞바꾸거나 `pause`·`stop`·`keep-paused`·`replace-breakpoints`의 철자를 바꿈. 손 바이트는 `step-in`, `continue`뿐이다. (나) `DebugState`의 `running`·`at-failure`·`stop-requested`·`ended`. (다) `PackOperation`의 `install`·`disable`·`develop`. (라) `DiscoveryIssueKind` 16개 가운데 `interface_os_error` 밖의 15개. (마) 4단계 동결 근거에 더한 `unavailable` 멤버의 키와 철자 `file_missing`·`file_unreadable`. 어느 fixture에도 없다. (바) `EvidenceSource`의 `manual_session`. 어휘 대화록은 출처 일곱만 고정한다. (사) 선택 멤버 `DebugChanged.until_ns`의 정상 꼴, `DebugControl.breakpoints`, `PackAction.project`, `PackReport.conflict`, `ManualLimit.min`, `ManualBinding.safe_position`, `ManualResult.detail`. BenchPhase 등에는 `table!`이 표 전체를 고정하지만 이 표들에는 없다. `check(decoded, bytes)` 꼴의 왕복은 철자가 바뀌어도 `Known::Unrecognized`가 같은 바이트를 다시 써서 지난다(예: `manual.transcript` 5·6줄의 `"kind":"invoke"`는 변형을 단언하지 않는다). 기대: 동결한 철자와 멤버가 하나씩 깨질 때 손 바이트 시험이 실패한다.

F6 [주요] `bench.monitor`에 흐름 제어가 없다. 관찰 배치가 소비보다 빨리 오면 제어 세션이 끝난다.
   위치: `crates/hbs_cli/src/bench/service.rs:226-238`(8칸 퇴출은 엔진 안 대기열뿐), `crates/hbs_cli/src/engine_control.rs:882-884, 963-972`, `crates/hbs_engine_client/src/events.rs:13-56`, `crates/hbs_rpc/src/rpc.rs`의 `deliver`(304-322), `end`(197-212), `Writer::push`(479-511), `EVENT_CAPACITY = 16`.
   어긴 요구: `hbs_wire.md` 32절("빠진 배치는 띠의 끊김으로 남긴다"), 25.3절(진행에 credit을 둔 까닭: 받지 않는 호출자 앞에 무한 대기열이나 유실이 생기지 않는다).
   실패 방식: 모니터를 연(`bench.observe`) 벤치에서 스트림 사건이나 읽기가 클라이언트의 소비보다 빨리 오면, 엔진은 기록 사건마다 `bench.monitor` 알림을 곧바로 쓴다(credit도 합침도 없다). 클라이언트의 제어 연결은 받은 칸 16개가 차면 `QueueFull`로 끝나고 writer를 닫아 엔진 stdin이 EOF가 된다. 엔진의 Normal 송신 칸 16개가 먼저 차면 `OutputFailed`다. 어느 쪽이든 제어 상실이므로 진행 중인 실행이 중단되고 안전 순서로 간다. 화면이 늦게 그린 것만으로 시험이 끝나는 셈이다. 이 경로를 넣은 시험은 없다. 기대: 모니터 배치의 유실은 순번 공백으로 남고 제어 세션은 유지된다.

F7 [경미] 묶음 D의 콜백 거부에 Rust Debug와 호스트 문장이 실리고, 그 규칙이 32절에 없다.
   위치: `crates/hbs_cli/src/bench/drive/commands.rs:133, 147`, `crates/hbs_link/src/command.rs:91-123`, `hbs_wire.md` 32절.
   실패 방식: 가드나 장비가 콜백을 거부하면 팩은 `"detail":"<kind>: Some(\"…\")"`나 `"<kind>: None"` 꼴(`Option<String>`의 Debug)을 받는다. 콜백 몸을 읽지 못하면 `WireError`의 Debug가, 그 밖에는 `"a callback is already outstanding"` 같은 영어 문장이 온다. 32절은 거부의 오류 종류(`rejected`와 `unsupported`의 구분), 콜백을 한 번에 하나만 받는 규칙, 콜백의 모르는 멤버를 거부하는 규칙을 적지 않는다. 32절만 보고 `host.wait`가 걸린 동안 `host.record`를 보내는 팩은 이유를 모르고 거부된다. 기대: 거부의 종류와 규칙이 계약에 있고, `detail`은 원문이나 철자다.

F8 [경미] 4단계 동결 절(29절)과 둘째 수정 회차 뒤의 코드가 어긋나고, 제어 통로에 호스트 글이 남았다.
   위치: `hbs_wire.md` 29절, `crates/hbs_cli/src/bench/service.rs:58-102`, `crates/hbs_machine_store/src/storage.rs:96`, `crates/hbs_link/src/host.rs:194`, `restart.rs:112`, `crates/hbs_cli/src/bench/drive/live.rs:89`.
   실패 방식: (가) 29절의 출처 목록("… 중 하나다")에 제품이 보내는 `manual_session`이 없다. (나) 근거의 멤버 차례 행에 `unavailable`이 없다(코드는 `clock`과 `detail` 사이에 쓴다). (다) 제품이 `detail`에 보내는 철자 `invalid_body`, `bench_request_refused`, `engine_refused`, `store_format`, `machine_store_failed`, `record_failed`, `link_failed`, `invalid_utf8`, `driver_exit_unknown`, `driver_still_running`이 29절의 목록에 없다. (라) 기계 저장소 쓰기 잠금이 걸리면 `detail`이 `"another file transaction holds the write lock"`이고, 드라이버를 띄우지 못하면 `format!("{:?}", why.detail())`의 Debug 글이다. (마) 벤치가 연결된 동안 `pack.manage`(그리고 `bench.discover`, `bench.preflight`)는 `Command::session()`이 없어 `stale_session`으로 거부된다. 29절에서 그 철자의 뜻은 "다른 세대"다. 기대: 동결한 절이 제품이 쓰는 멤버·철자를 다 적고, `detail`은 원문이나 철자다.

F9 [경미] 제어 가림이 5단계 멤버를 덮지 않고, 디버그 손 기준은 가림 꼴이 아니다.
   위치: `crates/hbs_wire/src/mask.rs:28-90`, `fixtures/s5/control/debug-session.transcript` 3줄, `hbs_wire.md` 25.4절.
   실패 방식: `mask_transcript_line`은 `run.debug_start`의 `start.tests[].path`·`start.profile_chain[].path`·`start.output_parent`, `run.debug_control`·`run.debug_changed`의 `run`, `bench.manual`의 `idle.output_parent`·`halted.run`과 답의 `directory`, `pack.manage`의 `folder`·`project`·`interpreter`를 가리지 않는다. `debug-session.transcript`의 started 답은 `"run":"example-run"`, `"directory":"runs/example-run"`, `"started_utc":…`를 그대로 적는데 같은 함수는 이 자리를 `*`로 바꾼다. 실제 경로를 가진 제품 줄을 이 손 기준에 바이트로 댈 방법이 없다(F4의 대조가 없는 이유 가운데 하나). 25.4절은 이 함수가 유일한 가림 표면이라고 적는다. 기대: 동결한 멤버의 가변 자리가 계약의 가림 표에 있고, 손 기준이 그 꼴이다.

F10 [경미] `hbs_engine_client`의 5단계 표면과 받는 쪽 규칙이 계약에 없고 시험되지 않는다.
   위치: `crates/hbs_engine_client/src/events.rs:110-123, 140-151`, `requests.rs`의 `debug_control`·`start_debug`, `bench.rs`의 `observe`·`manual`·`manage_pack`, `docs/interfaces/hbs_engine_client.md`.
   실패 방식: `run.debug_changed`는 디버그로 시작한 실행, 같은 run·target, 늘어나는 토큰일 때만 받고 아니면 프로토콜 오류로 세션을 끝낸다. `bench.monitor`는 bench 대상과 0이 아닌 세대·순번만 받는다. 이 규칙을 지우거나(예: `state.debug_token.is_some_and(|n| n >= debug.token)`나 `!state.debug`를 빼기) 바꿔도 지나는 시험뿐이다. 각본 엔진으로 그런 줄을 넣는 시험이 없고, 실제 엔진은 그런 줄을 보내지 않는다. 계약 문서에는 이 입구와 규칙, `debug_control`의 로컬 `NotReady`가 없다. 기대: 공개 입구와 받는 쪽 규칙이 계약에 있고 각 규칙을 깨는 줄이 시험된다.

F11 [경미] report-5의 시험표가 몇 시험에 그 시험이 잡을 수 없는 변이를 붙였다.
   위치: `report-5.md` "시험별 검출 대상", `crates/hbs_wire/tests/command/mod.rs:8`, `tests/control/monitor.rs:68-81, 128-153`.
   실패 방식: (가) `opposite_request_ids_can_overlap_and_every_callback_names_its_enclosing_command`(S5-C1)는 fixture 안의 관계와 `Method::parse`·`direction`만 본다. 이름 붙인 변이 "부모 ID 없이 역방향 요청을 정상으로 처리"는 링크와 코덱의 일이고 이 시험은 그 코드를 부르지 않는다. (나) `monitor_subscription_correlates_the_current_generation_in_both_directions`는 같은 `{"session":7}` 두 줄의 코덱 왕복이다. "다른 세대의 구독 응답을 현재 연결에 적용"을 잡을 수 없다. (다) `pack_inspection_returns_the_argv_boundaries_and_grants_match_exact_content`는 코덱 왕복이다. "허용 해시를 확인하지 않음"은 호스트의 일이고 이 시험에 없다. 기대: 시험마다 실제로 잡는 변이가 적혀 있다(AGENTS 9절의 시험 질).

## 계약의 문제

1. 32절은 5단계 제어 멤버(`run.debug_start/control/changed`, `bench.observe/monitor/manual`, `pack.manage`)를 글로만 적는다. 29절이나 25.1절 같은 멤버 이름·차례·생략 가능 표, 닫힌 철자 표(`place`, `state`, `verification`, 디버그·수동 거부의 까닭), 오류 종류가 없다. 33절은 이 표면을 동결했지만 기준은 사실상 코드와 일부 손 대화록이다. 4단계 검토 C의 F1과 같은 갈래다. 주도 세션이 무엇을 동결로 볼지 정해야 한다.
2. `pack.manage`, `bench.observe`, `bench.manual`은 악수에서 `bench_control:true`를 밝힌 연결에서만 받는다(`engine_control.rs`가 벤치 서비스가 없으면 `unsupported`로 답한다). 32절에는 이 능력 조건이 없다. 디버그 제어는 따로 협상하지 않는다.
3. 모니터 배치의 흐름 제어(credit, 최신 하나로 합침, 유실 표시) 규칙이 계약에 없다(F6). 판정이 필요하다.
4. 묶음 D의 콜백 거부 종류, 동시 콜백, 모르는 멤버의 규칙(F7).

## 확인하지 못한 것

- 시험을 돌리지 않았다. 통과 여부는 report-5의 gate 줄에 기댄다.
- F6이 실제로 얼마나 자주 일어나는지(station의 사건 소비가 화면 갱신이나 Windows의 모달 이동 중에 멈추는지)는 확인하지 못했다. 근거는 코드의 대기열 상한과 종료 규칙이다.
- 엔진의 디버그 의미(토큰 발급, 정지 기한, keep-paused), GDB·TRACE32 바이트, 결함 장치는 렌즈 A·B·E의 몫이라 보지 않았다. 4단계 둘째 수정 회차의 D·B 항목도 보지 않았다.
- 화면에서 F2·F3의 글이 어떻게 보이는지는 코드로만 읽었다. 실제 화면은 소유자 확인 필요다.

REVIEW S47-X 33a9282beae0c903487d70138ee6edab1db4b9d5 verdict=수정 필요

# S47-X 검토 (4단계, 렌즈 C 프로토콜)
- reviewed_commit: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | base: 29eac2d3bc7d07259f0007edebd0d85efb1da45b | verdict: 수정 필요

## 수행한 검증

- 읽은 것: `AGENTS.md`, `brief.md`, `scope.txt`, `review-brief-4.md`(렌즈 C 행과 공통 줄), `plan-4.md`, `report-4.md`, 판정 `S3-C/decisions.md` 64·73~75절, 설계 16장 4절, `lead.md` 11절, 등록부 5절, `hbs_wire.md` 12·14~14.2·24·25·29~31절, `hbs_engine_client.md`·`hbs_rpc.md`의 새 절, `hbs_plan.md` 6.3절.
- diff(`29eac2d3...68246e70`)에서 끝까지 읽은 것: `crates/hbs_wire`(src, tests), `crates/hbs_engine_client`, `crates/hbs_rpc`, `fixtures/s4/control` 12개 파일, 위 세 계약 문서의 변경.
- 생산자·소비자 대조를 위해 읽은 것: `hbs_cli/src/engine_control.rs`, `bench/service.rs`, `bench/interactive.rs`, `bench/drive/live.rs`, `bench/discovery.rs`, `bench/observation.rs`(일부), `hbs_cli/tests/control/mod.rs`, `tests/bench_run/interactive.rs`(일부), `hbs_station/src/bench.rs`, `src/fixtures/bench.rs`, `hbstudio/tests/run/resident.rs`, `hbs_testkit/src/replay_script.rs`, `src/mask.rs`(제어 가림).
- 확인한 사실: g2의 HEAD가 검토 커밋이고 작업 트리가 깨끗하다. s1~s3 fixture는 한 바이트도 바뀌지 않았다(`fixtures`, `conformance`의 diff는 추가뿐이다). 장비 쪽 `Method::ALL`은 끝에 `driver.discover` 하나만 붙었고 A 0..8, B 8..13, C 13.. 고정 시험의 기대는 그대로다. `fixtures/s4/control`의 파일은 모두 LF이고 BOM이 없고 LF로 끝난다. private 값은 없다(192.0.2.1, `EXAMPLE0001`, `FFFF:0001`, `EXAMPLE-PORT`뿐이다).
- grep으로 본 것: hbs_wire 밖의 `bench.*`·`driver.discover` 리터럴과 새 전송 키, 철자 표와 후보 상한의 시험, 각 s4 fixture를 읽는 시험의 자리, 제어 통로의 `NotSent` 사용처.
- cargo와 gate는 돌리지 않았다(지시대로).

## 수용 기준 대조

| 항목(렌즈 C) | 근거 | 판정 |
|---|---|---|
| 4단계가 더한 멤버(탐색, 벤치 제어, 안전 요청·닫기, 세션·선택·허가·유휴 관찰)의 코덱 | `control.rs`(Method 17개, Target 2개, 닫힌 표 넷), `control/bench.rs`, `bodies/bench_control.rs`, `discovery.rs`, `bodies/discovery.rs` | 있음. 계약 문서에 표면이 없다(F1) |
| 동결한 묶음에는 메서드·줄·선택 멤버만 더하고 기존 바이트를 보존 | 장비 쪽 A·B·C 바이트와 1~3단계 fixture는 그대로. 제어 악수 답이 바뀌었다. 기록에 계약 밖 철자가 생겼다 | 부분 미충족(F2, F6) |
| 손으로 쓴 기준 대화록이 동결 범위를 덮음 | `bench`·`discovery`·`lifetime`·`engine`·`resident-start` 대화록, `idle-observation.json` | 미충족(F3, F4) |
| 프로세스를 지나지 못한 멤버를 동결 기록에 이름 붙은 한계로 적음(lead.md 11절) | `hbs_wire.md` 31절의 표 | 부분(F5) |
| 전송 필드 이름은 hbs_wire에만 | 새 키는 hbs_wire 밖에 없다. 메서드 리터럴 하나가 있다 | 미충족(F7) |
| 모르는 필드와 판의 처리 | 엔진은 요청의 모르는 멤버를 `invalid_request`로 거부하고, 클라이언트는 `UnknownMembers`로 끊으며, 모르는 상태 철자는 `Known::Unrecognized`로 남는다(`unknown_host_states_remain_raw_and_a_missing_observation_is_an_error`). 판 줄과 revision 규칙이 문서와 다르다 | 부분(F9, F10) |
| 엔진 클라이언트 계약 37(`hbs_engine_client.md`) | 시험 없음 | 미충족(F5) |
| 적합성의 유한 stderr 수집(계약 34, 판정 75.5의 hbs_rpc 몫) | `drain_stderr`, `delayed_eof_consumer_keeps_all_eight_frames_and_nine_diagnostic_lines_in_both_pipe_orders`, `bounded_device_stderr_capture_preserves_a_burst_without_consuming_event_slots` | 충족. 상한 초과 갈래는 시험이 없다(F12) |

## 결함

F1 [주요] `docs/interfaces/hbs_wire.md` 29~31절. 동결한 표면이 계약 문서에 없다. 어긴 요구: 14절 "동결이 덮는 것: 메서드 집합, 멤버 이름과 순서, 오류 객체", 등록부 5절, AGENTS 5절 규칙 5("기준 대화록은 명세에서 손으로 쓴다").
   29절은 메서드를 글로만 적고, 25.1·24.1절 같은 표가 없다. 문서에 없는 것은 다음과 같다. (가) 제어 메서드 9개의 방향·종류·칸 표(`control.rs`와 `tests/control/mod.rs`에만 있다). (나) `bench.preflight`·`bench.connect` params의 멤버 `bench`, `profile_chain`과 그 차례. (다) 메서드마다의 result 몸(`bench.discover`는 `candidates`, 나머지는 관찰). (라) 관찰 `session, revision?, idle_observed_ns?, idle_deadline_ns?, closed, state, fingerprint?, devices, channels, permit?, evidence, detail?`, 장비 `device, connection, state, identity, unreadable_protection?, unverified_safety?, evidence`, 채널 `device, endpoint, channel, role?, outcome?, detail?`, 증거 `label, requested?, observed?, origin, detail?`, 허가 요청 `approval, expires_utc, without_watchdog?, test_bundle?`의 이름과 차례. (마) 닫힌 철자 표 넷(BenchPhase 8, DevicePhase 7, DeviceIdentity 4, ChannelOutcome 4). (바) `expires_utc`의 단위(코드와 `hbs_engine.md`는 Unix UTC 초다). (사) bench 메서드가 답하는 오류 종류. (아) `bench.preflight` 답의 `session: 0`이 "연결 없음"이라는 뜻(`bench/interactive.rs:66`. 없는 값을 0으로 보이는 일이라 정직성 2절의 6에도 닿는다).
   실패 방식: 29~31절만 보고 쓴 상대나 손 기준은 제품이 주고받는 바이트를 만들 수 없다. 유휴 시각 멤버의 이름, `making_safe`의 철자, 만료의 단위를 문서에서 알 수 없다. 31절이 "29~30절 … 을 이 단계의 기준으로 삼는다"로 동결한 것은 사실상 코드다. report-4의 "리드에게 요청"(전송 이름 정책을 29~31절과 대조)도 이 문서로는 할 수 없다. 기대: 동결한 메서드 표, 멤버와 차례, 닫힌 철자, 오류 종류, 단위가 계약 문서에 있다.

F2 [주요] 동결한 제어 악수의 바이트가 바뀌었다. 자리: `crates/hbs_cli/src/engine_control.rs`의 초기화 답 `targets`, `crates/hbs_cli/tests/control/mod.rs:34·252·294·526`, `hbs_wire.md` 14.2·30절. 어긴 요구: 등록부 5절("동결한 묶음의 메시지와 기록의 줄은 바뀌지 않는다", "메시지를 바꾸면 기준 대화록과 기준 파일의 판 필드가 함께 바뀐다"), 14.2절의 자라는 규칙("기존 바이트와 판을 보존한다"), brief의 설계와 계약 줄("작은 계약 변경 커밋으로 문서와 기준 파일을 함께 고치고 보고에 적는다").
   실패 방식: 같은 `engine.initialize` 요청에 제품 엔진은 이제 늘 `"targets":["simulated","bench"]`로 답한다. 3단계에 동결한 `fixtures/s3/control/c_handshake.transcript`와 `c_s1_boot` 등의 악수 줄은 제품이 더는 재현하지 못한다. 그 대화록을 실제 엔진에 대던 시험은 기준을 `fixtures/s4/control/engine.transcript`로 바꾸었고, 3단계 대화록의 앞 두 줄을 잘라 4단계 줄을 끼워 넣는다(`control_lines`). 3단계에 동결한 읽기 규칙(25.1절 "모르는 대상 철자를 … 악수·시작에서 거부한다", 기준 `client_faults.lines`의 `target` 사례)을 따르는 3단계 클라이언트는 4단계 엔진과의 악수를 `ProtocolFault::Unexpected`로 끝낸다. 31절과 report-4는 이것을 바뀐 동결 메시지로도, 이름 붙은 한계로도 적지 않는다. 14.2절의 근거 칸("`hbs_cli/tests/control`의 실제 엔진"이 c_* 대화록을 검증한다)은 거짓이 되었다. 기대: 동결한 메시지의 바이트가 그대로이거나, 바뀐 것이 계약 변경으로 문서·기준 파일·판과 함께 드러난다.

F3 [주요] `fixtures/s4/control/bench.transcript`(그리고 `discovery`·`lifetime`·`resident-start` 대화록), `hbs_wire.md` 31절 표의 첫 행. 손 기준 대화록이 제품 프로토콜과 문서에 어긋나고, 어느 프로세스에도 대어 있지 않다. 어긴 요구: 31절이 적은 확인 범위("엔진 클라이언트와 실제 제어 호스트"), 29절("끝의 둘은 … 응답은 접수 영수증이 아닌 최종 관찰이다"), 25.4.1절의 봉투 차례, 25.4절의 가림 규칙, lead.md 11절(실제 소비자가 써 본 뒤 동결).
   실패 방식: (가) 대화록은 무장 거절을 오류 `{"code":101,"message":"보호 확인 없음","data":{"kind":"not_sent"}}`로 적는다. 제품 엔진은 엔진이 무장을 거부하면 result로 관찰(`state:"disarmed"`와 `detail`)을 답한다(`hbs_cli/tests/bench_run/interactive.rs:271~273`). 요청 자체를 받지 못하면 `invalid_request`로 답하는데, 이때 `message`는 종류 철자이고 한국어 글은 `data.detail`에 있다(`engine_control.rs:90`, `bench/service.rs`의 `reject`). 제어 통로의 어디에서도 `not_sent`를 쓰지 않는다. (나) 대화록은 채널을 확인하지 못한 닫기를 오류 101 `not_sent`로 적는다. 제품은 `closed:false`인 관찰을 답한다(`bench/drive/live.rs`의 `finish_round`). 문서 29절도 관찰이라고 적는다. (다) bench·discovery·lifetime 대화록의 봉투는 `jsonrpc,id,…` 차례에 정수 id와 `"d1"`을 쓴다. rpc가 쓰는 `id,jsonrpc,…`와 `rpc:N`(25.4.1절)과 다르다. 머리 `hbs-transcript 2`는 testkit 재생 상대가 받지 않는다(`SCRIPT_FORMAT = "hbs-transcript 1"`). (라) 이 세 파일은 hbs_wire의 코덱 시험(`tests/control/bench.rs`, `tests/bundle_c`)에서만 읽힌다. 엔진 클라이언트나 실제 제어 호스트에 댄 시험은 없다. (마) `resident-start.transcript`는 재생 상대가 요청 줄을 보지 않으므로(`replay_script.rs`에서 `> ` 줄은 경계일 뿐이다) `bench.connect`·`bench.arm`·`bench.close`의 요청 바이트를 대조하지 않는다. 또 `run.start` 줄의 `sha256`·`input_sha256`을 `*`로 적는데, 25.4절은 다이제스트를 가리지 않는다. 기대: 동결한 손 기준은 제품이 실제로 주고받는 교환을 적고, 31절이 적은 범위만큼 프로세스에 대어 있다.

F4 [주요] `crates/hbs_wire/tests`(`control/bench.rs`, `control/mod.rs`, `bundle_c`). 동결한 새 몸·멤버·철자 가운데 손 바이트에 고정되지 않은 것이 있다. 어긴 요구: 24.3절의 전례("모든 새 몸과 선택 멤버를 손 바이트와 대조한다"), AGENTS 12절(동작이 깨지면 실패하는 시험).
   실패 방식(아래 변이를 넣어도 모든 시험이 지난다): (가) `BenchEvidence`의 다섯 멤버. 손 fixture가 모두 `"evidence":[]`라서 쓰기와 읽기 양쪽에서 `requested`와 `observed`의 키를 맞바꿔도 지난다. (나) 관찰의 `permit`. 코덱 시험에는 `fingerprint`가 있는 관찰도 없다. (다) `BenchFiles`의 성공 바이트(`bench`, `profile_chain`의 차례). 빈 사슬을 거절하는 시험만 있다. (라) BenchPhase·DevicePhase·DeviceIdentity·ChannelOutcome의 철자 표. Method·Target처럼 표 전체를 고정하는 시험이 없다. `running`, `paused`, `making_safe`, `safe_commanded`, `disconnected`, `connecting`, `connected`, `identity_mismatch`, `identity_unverifiable`, `matched`, `not_declared`, `mismatched`, `confirmed`, `commanded`, `failed`는 어떤 손 바이트에도 없어서 `"making_safe"`의 철자를 바꿔도 지난다. (마) `run.start`의 `check_bench_session`(대상이 bench인데 세대가 없으면 `Missing`, simulated인데 세대가 있으면 `WrongType`). 이 갈래를 지워도 hbs_wire 시험이 지난다. (바) 후보 상한 4,096(30절). 쓰기와 읽기의 거절 시험이 없어서 비교를 `>=`로 바꾸거나 지워도 지난다. 기대: 동결한 멤버, 철자, 경계가 하나씩 깨질 때마다 손 바이트 시험이 실패한다.

F5 [주요] `crates/hbs_engine_client`(`src/bench.rs`, `src/events.rs:116`, `src/requests.rs:102·112·134`), `docs/interfaces/hbs_engine_client.md`의 "계약 37 벤치 제어". 계약 문장을 확인하는 시험이 없다. 어긴 요구: AGENTS 9절(계약마다 확인하는 시험), lead.md 11절 마지막 글머리(프로세스를 지나지 못한 멤버는 이름 붙은 한계로 적는다).
   실패 방식: hbs_engine_client의 시험에는 BenchControl도 `ClientEvent::Bench`도 없다(`tests/real`은 악수의 targets만 본다). hbstudio 시험은 `BenchBarrier`로 EngineControl을 건너뛰고, `resident.rs`의 재생 상대는 요청 내용을 보지 않는다. 그래서 `make_safe`나 `close_bench`를 `Lane::Normal`로 보내도, `close_bench`가 `bench.safe`를 보내도, `bench_reply`의 bench 대상 검사나 events.rs:116의 `revision.is_none()` 검사를 지워도 모든 시험이 지난다. 제품 클라이언트를 거쳐 `bench.changed`를 받는 프로세스 시험도 없는데, 31절은 이것을 한계로 적지 않는다. 기대: 문서의 문장(안전과 닫기는 urgent, 다른 레인으로 동시 송신, 오류 몸·원문·통로 종료 보존, 악수가 선언한 대상만 시작)이 하나씩 깨지면 실패하는 시험이 있거나, 31절이 그것을 이름 붙은 한계로 적는다.

F6 [주요] `crates/hbs_cli/src/bench/interactive.rs:673~683`(562, 632에서 쓴다). 기록에 계약 밖 철자를 쓴다. 어긴 요구: 14.1절("빌린 철자 … 사전 점검 거절의 `kind`(`PreflightKind::as_str`, 계약 25) … 그 계약은 철자를 더하기만 한다"), `hbs_plan.md` 6.3절의 표, hbs_record `PreflightRefusal.kind`의 문서("The fixed spelling of its kind, as contract 25 gives it"), 정직성 2절의 3(단계를 섞지 않는다).
   실패 방식: 벤치 실행을 준비하는 동안 무장이 풀리거나, 안전 요청이 오거나, 연결한 벤치와 실행 입력이 달라지거나, 준비 중에 세션이 끝나면 엔진은 기록에 `refused {stage:"preflight", refusals:[{kind:"bench_session", subject:"<한국어 오류 글>"}]}`를 쓴다. `bench_session`은 PreflightKind 표에 없고, 철자 꼴도 표의 `-`와 다르다. subject는 역할·멤버·이미지의 이름이 아니라 문장이다. 이 거절은 사전 점검이 아니라 세션 상태의 거절이다. 계약 문서(`hbs_plan.md`, `hbs_record.md`, `hbs_wire.md` 31절)에 이 철자가 없고, 이 줄을 단언하는 시험도 없다. 기대: 기록에 쓰는 거절 철자와 단계가 계약의 표에 있고, 그 줄을 보는 시험이 있다.

F7 [주요] `crates/hbs_cli/tests/bench_run/interactive.rs:602`의 `assert_eq!(methods, ["initialize", "driver.discover"], …)`. 어긴 요구: AGENTS 5절 규칙 5, 판정 64 K34("hbs_wire 밖의 시험이 그 이름을 리터럴로 쓰지 않고 hbs_wire의 상수를 쓰게").
   실패 방식: report-4가 요청한 대로 주도 세션이 `driver.discover`를 `wire-fields.txt`에 등록하면 gate의 scans 단계가 이 리터럴에서 실패한다. 기대: hbs_wire 밖의 시험에 4단계 메서드 이름 리터럴이 없다.

F8 [경미] 현재 시제로 거짓이 된 문장: `hbs_wire.md` 12절 표의 첫 행, 25.1절("`Target`의 알려진 철자는 `Simulated` 하나다", "`control::Method::ALL`은 아래 차례다"와 8행 표, "'안전 상태로', 무장, 벤치 세션, 디버그 메시지는 없다"), 24.3절 마지막 글머리("`driver.discover` … 이 표에 없다"). 어긴 요구: K36, brief("뒤 커밋은 거짓이 된 문장만 고친다").
   실패 방식: 이 문장들이 코드(Target 2개, 제어 Method 17개, 장비 Method 19개)와 다르다. 25.1절만 읽고 만든 구현은 `bench`를 모르는 대상으로 거부한다.

F9 [경미] 기준 대화록의 판 줄: `hbs_wire.md` 30절("기준 대화록 판은 2"), `fixtures/s4/control`의 머리. 어긴 요구: 등록부 5절("더하는 것은 … 판 줄이 오르지 않는다"), 25.4절의 첫 줄 꼴.
   실패 방식: bench·discovery·lifetime·engine 대화록은 `hbs-transcript 2 stage 4 …`인데, 같은 4단계의 `resident-start.transcript`와 `inventory.peer`는 `hbs-transcript 1 …`이다. "2"를 읽어 뜻을 정하는 곳은 없다(hbs_cli 시험은 첫 줄을 건너뛰고, testkit은 2를 거부한다). 25.4절의 첫 줄 규칙을 따르는 독자는 4단계 기준 넷을 거부하고, 같은 단계의 기준끼리 판이 다르다.

F10 [경미] `crates/hbs_engine_client/src/events.rs:116`, `crates/hbs_wire/src/bodies/bench_control.rs:293`, `hbs_wire.md` 30절. 수신 규칙이 문서와 다르다.
   실패 방식: `revision`이 없는 `bench.changed`를 받으면 클라이언트는 `ProtocolFault::Unexpected`로 엔진 세션 전체를 끝낸다. 코덱에서 `revision`은 선택 멤버이고 30절은 "증가한다"고만 적으며, 알림에 revision이 필수라는 규칙은 문서에 없다. 또 유휴 시각이 한쪽만 오면 읽기에서 `WireError::Unencodable`(쓰기 오류의 갈래)로 거부한다. 기대: 세션을 끊는 규칙이 문서에 있고, 읽기 거부는 읽기 오류의 갈래로 보인다.

F11 [경미] `crates/hbs_wire/src/mask.rs`의 `control_line`, `control::MASKED_TRANSCRIPT_FIELDS`. 어긴 요구: 25.4절("유일한 가림 표면"), AGENTS 4절(사용자 경로).
   실패 방식: `bench.connect`·`bench.preflight`의 `bench.path`와 `profile_chain[].path`는 가려지지 않는다(가림은 `run.start`의 경로만 본다). 실제 벤치 제어 교환을 기준으로 적으면 사용자 절대 경로가 그대로 남는다. `resident-start.transcript`의 `*`는 이 함수로 만들 수 없는 손 가림이다. 지금 커밋된 글에는 실제 경로가 없다.

F12 [경미] `crates/hbs_rpc/src/process.rs`의 `capture_stderr`, `hbs_rpc.md`의 "적합성 실행의 유한 stderr 수집". 어긴 요구: AGENTS 12절.
   실패 방식: `connect_device_capturing_stderr`의 상한 초과(8 MiB, `CaptureLimit`와 원문 앞부분) 갈래와 읽기 실패 갈래를 시험하지 않는다. 새 두 시험의 자료는 상한보다 작다(128 KiB, 진단 9줄). `capture_stderr`가 `error`를 버리고 `Ok(bytes)`를 돌려줘도 모든 시험이 지난다. 기대: 문서의 "상한 초과나 읽기 실패는 수집 오류와 원문 앞부분을 남긴다"가 깨지면 실패하는 시험이 있다.

## 계약의 문제

1. 관찰의 증거 멤버(`label`, `origin`, `requested`, `observed`, `detail`)에는 엔진이 지은 한국어 표시 글이 실린다(`bench/observation.rs`: origin은 "벤치 파일", "장비 응답", "드라이버", 빈 목록은 requested `"없음"`, 값은 observed `"v=1 V · measured · virtual"` 꼴). 29절이 적은 "선언·관측, 요청값과 읽은 값 … 빈 보호값을 구별한다"는 동결 바이트 안에서 자유 글에 기대고, 출처 철자는 닫힌 표가 아니다. 화면 렌즈가 ux 3절의 낱말을 보려면 hbs_cli의 글까지 봐야 한다. 이 꼴로 동결할지 주도 세션의 판정이 필요하다.
2. 엔진의 알림 자리는 하나다(`bench/service.rs`의 `changed`). 그래서 짧게 지나간 관찰(예: `making_safe`)은 보내지지 않고 판 번호가 건너뛴다. 30절에는 이 성질(합침, 번호가 연속이 아님)이 없다. "연결 안에서 증가한다"의 "연결"이 제어 연결인지 벤치 세대인지도 적혀 있지 않다(코드는 벤치 세대마다 1부터 센다).
3. 14절은 "열거 값 하나를 더하는 것도 계약 변경"이라 하고, 3단계의 읽기 규칙은 모르는 대상을 거부한다. 그래서 대상 목록에 값을 더하는 일은 더하기로 끝나지 않는다(F2). 대상을 더하는 방식이 자라는 규칙 안인지 판정이 필요하다.
4. 허가 만료 `expires_utc`에는 위쪽 상한이 없다(엔진은 `expires_utc <= 승인 시각`만 거부한다). 단위가 문서에 없는 것(F1)과 겹치면, 밀리초를 보낸 클라이언트는 사실상 만료가 없는 허가를 받는다. 엔진 렌즈가 볼 일이지만, 프로토콜 문서가 단위와 범위를 정해야 한다.
5. `BenchObservation::apply_recorded_state`(기록 사건을 관찰의 상태 전이로 옮기고 표시 글 "kind · text"를 짓는다)가 hbs_wire 안에 있고, hbs_wire에는 그 시험이 없다(hbs_cli 시험이 간접으로만 닿는다). 설계 11장이 정한 hbs_wire의 책임(전송 바이트) 밖의 호스트 투영이다. 30절이 이 함수를 적어 계약이 되었으므로 자리를 주도 세션이 판정한다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. 시험이 지나는지는 보고서의 gate 줄에 기댄다.
- hbs_link의 프로토콜 쪽(`ControlRequest::Discover`, 끝점 답의 해석, `endpoint-*.lines`를 읽는 `hbs_cli/tests/link/replies.rs`)과 hbs_adapter의 `driver.discover` 처리는 렌즈 A·B 몫이라 깊이 읽지 않았다.
- hbs_station이 늦은 답, 알림, 유실의 조합을 다루는 모든 갈래(렌즈 D).
- 제품 엔진의 bench.* 답이 모든 오류 길에서 어떤 오류 종류를 쓰는지는 손 기준이 없어 바이트로 대조하지 못했다(F1, F3). F3의 `not_sent`와 `invalid_request`·관찰의 차이는 코드와 hbs_cli 시험에서 읽은 것이다.
- 판정 75.5의 적합성 실행기 몫(hbs_link conformance, 9670b527과 110861eb의 실행기 쪽)은 렌즈 B 몫이다. 여기서는 hbs_rpc 쪽 두 시험만 보았다.

REVIEW S47-X 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 verdict=수정 필요

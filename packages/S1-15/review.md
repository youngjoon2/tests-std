# S1-15 검토
- reviewed_commit: 042f23a0f3b56e7ba7532968b40d2465503a0d10 | base: 09904b8d3af62a85496d88fb3e224c6c48da6f89 | verdict: 수정 필요

## 수행한 검증
- `brief.md`, `scope.txt`를 읽었다. `report.md`는 꾸러미 폴더에 없다(F6). 그래서 구현자의 설계 결정과 요청은 코드와 커밋 메시지로만 보았다.
- 필독 문서를 읽었다: `hbs_cli.md` 전체, `S1-C/decisions.md`, 그리고 대조에 쓴 절(`hbs_record.md` 4절 표와 5.4절 "포트를 잃은 이유", `hbs_wire.md` 8절의 쓰지 않는 것과 머리 가림, `hbs_rpc.md`의 기한 있는 대기와 받는 쪽 분류, `hbs_engine.md` 4절과 5.8절, `hbs_plan.md` 4.9절과 5절, `hbs_files`의 `read_input`, `hbs_text`의 `position`과 BOM 규칙).
- 꾸러미 worktree에서 `git diff base...042f23a`(25개 파일, +6229/−176)를 끝까지 읽었다. 바뀐 것은 `crates/hbs_cli/src/*.rs`와 `crates/hbs_cli/tests/**`뿐이다. `Cargo.toml`, lock, fixture, `docs/`, `packs/`는 바뀌지 않았다.
- cargo와 gate는 돌리지 않았다(시킨 일이 아니다). worktree의 `target/gate-s1-15.log`(커밋보다 1분 앞선 시각, 바뀐 경로 25개)를 읽었다. 마지막 줄은 `[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)`이다. 고른 크레이트는 hbs_cli와 범위의 hbs_simhost, hbs_run_store, hbs_wire다. hbs_cli는 단위 시험 25개와 1개, 통합 시험 57개가 통과했다. `NotInThisStage`는 0번 나왔다.
- 의존한 소스도 확인했다. `hbs_rpc::wait_until`은 poll이 Pending일 때만 한도를 본다(`deadline.rs`). `Events::poll_next`는 큐에 항목이 있는 동안 늘 Ready다(`queue.rs`).
- 훑어본 것과 그 결과:
  - 시험 밖의 `unreachable!` 여덟 곳은 모두 아래 크레이트나 엔진의 불변식이다. 외부 입력이 닿는 길은 찾지 못했다(BOM이 있는 TOML도 `position`이 칸 1을 준다).
  - 새 `allow`/`expect`, 환경 변수 읽기, 프로세스 띄우기, private 값은 없다. 띄우기는 `link.rs`의 `connect_device` 하나이고 `Cooperative`다.

## 수용 기준 대조
1. 16절의 항목은 모두 시험이 있다.
   - 실제 `hbs-sim.exe`로 도는 시나리오 일곱: `tests/scenarios/real.rs`. 한글과 공백이 든 폴더에서 supervise 아래 돈다. 종료 코드, `mask_header` 뒤의 기록, stdout의 바이트, 10절의 stderr 줄을 본다.
   - 재생 상대: `peer.rs`의 `replayed`가 다섯 대화록의 `> ` 줄과 시뮬레이터 인자를 본다. `peer_faults`와 `sim_lost`는 기준 기록과 종료 2를 본다.
   - 멈춤 시험: `peer.rs::a_simulator_that_does_not_answer_is_lost_at_the_deadline`. `deadline`을 보고 그 뒤에 요청이 없음을 본다.
   - 표 시험: `src/link.rs`의 tests. `peer_faults.transcript`의 응답 19개와 `variants.lines`의 모든 응답 줄(3, 4, 6, 9, 11~26, 28, 29)을 넣는다.
   - 표의 행: 3.3절은 `tests/args`, 8.1절은 `tests/binary`, 8.2~8.5절은 `src/text.rs`의 tests, `<까닭>`은 `src/why.rs`. 유니코드가 아닌 인자는 args와 binary에 있다.
   - `Output`: `results::an_output_that_fails_keeps_the_exit_code_of_the_fold`. 코드 3이라 2나 4와 갈린다.
   - 실제 끝 이유: `sim_lost`의 `stdout_closed`와 멈춤 시험의 `deadline`.
   - `built()`는 없는 파일의 이름을 대며 실패한다. `tests/link/`는 그대로이고 `tests/skeleton/`은 동작 시험으로 바뀌었다.
   - 이 꾸러미에는 속성 시험이 없다(해당 없음).
   - 다만 16절 밖의 13절 보장 가운데 시험이 없는 것이 있다(F2).
2. 충족. `hbs_cli`에 `NotInThisStage`가 없다. 골격 시험은 args와 binary 시험으로 바뀌었다.
3. 충족. 위 gate 로그로만 확인했다. 보고서의 gate 출력은 없다.
4. 충족. 메시지 표는 이 base에서 쓰였다. `tests/link/`는 바뀌지 않았다. `tests/scenarios/mod.rs`의 기대 줄도 바뀌지 않았고 real과 peer가 그 줄로 실제 stdout을 견준다.
5. 충족. 위치는 이렇다.
   - 유니코드가 아닌 인자: args와 binary.
   - 쓰기 실패와 `Output`: results.
   - 실제 끝 이유: real의 sim_lost, peer의 멈춤 시험, `why.rs`의 `EndReason` 대응.
   - `<까닭>` 표: `why.rs`.
   - 채널 하나: `peer.rs::a_device_opened_with_two_channels_…`과 `link.rs`의 열기 시험.
6. 충족. `link.rs::an_error_reply_with_an_empty_detail_is_not_understood`가 invoke, safe_plan, close를 본다. 빈 다이제스트를 보낸 initialize도 시험한다.
7. 구조로 충족한다. `exchange`가 답이나 한도까지 기다린 뒤에 다음을 쓴다. 이것만 보는 시험은 없다. F1의 상황에서는 한도가 지켜지지 않는다. 계약의 문제 1도 본다.
8. 충족. real 일곱이 실제 장비, 포트, 바깥 네트워크 없이 돈다. 무장 스위치는 없다.
9. 충족. `real.rs::assert_digests`가 `runs.txt`의 입력 다이제스트와 레지스트리 다이제스트, 그리고 그것이 가리키는 글을 본다. real의 일곱과 peer의 시나리오에서 돈다.
10. 이 검토다.

## 결함
F1 [주요] `crates/hbs_cli/src/link.rs`의 `Waiting::poll`과 `drain`. 다음 세 곳을 어긴다.
   - `hbs_cli.md` 5절: 모든 요청의 응답을 `sim_reply`까지 기다린다.
   - 6.4절: 메시지가 쏟아져도 응답과 안전 요청을 굶기지 못하게 한다.
   - `hbs_rpc.md`: 엔진 호스트는 기한 없이 기다리지 않는다.

   실패 방식: `drain`은 사건 흐름이 Pending을 줄 때까지 횟수 한도 없이 비우고, 그 뒤에야 응답의 future를 poll한다. `wait_until`은 poll이 Pending을 돌려준 뒤에만 시간을 본다. 시뮬레이터가 stderr를, 또는 `Lossy` 알림이나 형식 위반 줄을, 호스트가 `err`에 옮기는 속도보다 빠르게 계속 쓰면 받는 큐가 비지 않는다. 콘솔에 stderr를 쓰는 `hbs.exe`에서는 이렇게 되기 쉽다.
   - 관찰: `drain`이 돌아오지 않는다. 그래서 응답(`device.safe` 포함)이 이미 와 있어도, `sim_reply`가 지나도 호스트가 끝없이 머문다.
   - 기대: 그 응답, 또는 `sim_reply` 뒤에 `{kind: deadline}`의 `PortLost`.

F2 [주요] 시험(`tests/scenarios/real.rs`, `peer.rs`, `tests/results`). 다음을 확인하지 못한다.
   - `hbs_cli.md` 13절 12: 기록의 `inputs[].path`는 받은 그대로의 글이다.
   - 6.3절: `tool`의 판은 `tool_version`이다. `inputs`의 경로 규칙.
   - 결정 B-F9와 brief 목표 2: 보장한 동작이 시험으로 확인된다.

   실패 방식: 모든 기록 비교가 `mask_header`를 거친다. 그래서 머리의 가린 네 자리(`inputs[].path`, `tool.version`, `run`, `started_utc`)를 보는 시험이 하나도 없다. `results`의 머리 시험도 `kind`만 본다. 이런 변이가 모든 시험을 지난다:
   - 머리의 경로를 입력 저장소의 경로, 절대 경로, 다른 정규화 경로로 쓴다.
   - 모델 경로를 `resolve_sibling`의 결과가 아닌 글로 쓴다.
   - `tool.version`을 받은 `tool_version`이 아닌 값으로 쓴다.

   기대: 시험이 다음을 확인한다. 머리의 `inputs[].path`가 테스트와 프로필은 요청의 글 그대로, 모델은 `resolve_sibling`의 결과, 타입은 `Install`의 경로다. 그리고 `tool.version`이 `tool_version`이다.

F3 [경미] 시험. 계약이 적은 동작 가운데 글만 단위 시험으로 보고 동작은 시험하지 않는 것들이 있다. 아래 변이마다 모든 시험이 지난다.
   - `initialize`가 한도 안에 오지 않으면 `launch_failed` `{kind: deadline}`이고 요청을 더 보내지 않는다(5절, 6.6절 3). `session.rs` `run`의 `Answer::Elapsed` 갈래를 `handshake_failed`로 바꾸어도 지난다.
   - 쓰기 전 거절의 자세한 것은 연결이 끝났으면(`Closed`) 끝 이유의 낱말이고 아니면 `transport`다(6.5절). `Link::refused`가 언제나 `Transport`를 주어도 지난다.
   - 시뮬레이터의 stderr 바이트는 받은 그대로 `err`로 간다(6.4절, 7.4절). `report`가 `Event::Stderr`를 버려도 지난다.
   - `Message`/`Fault`/`Dropped`/`StderrDropped`의 줄, `device.close`·`shutdown`의 오류 답·알아듣지 못한 답·한도 줄, `sim_not_exited`의 기록. 이 갈래들이 아무것도 하지 않아도 지난다.

F4 [경미] `crates/hbs_cli/src/session.rs`의 `Host::replied`(`close_all`과 `abort`에서 쓴다). brief의 "추측 금지", `hbs_cli.md` 6.6절과 8.5절.
   실패 방식: `device.close`나 `shutdown`의 요청이 쓰기 전에 거절되거나 답 전에 연결이 끝나면, stderr에 8.5절의 `fault` `port_lost` 줄(`hbs: 시뮬레이터와의 연결을 잃었다: <까닭>`)을 쓴다. 그런데 기록에는 `port_lost` 고장이 없다. 계약은 끝내는 요청의 세 경우(오류 답, 알아듣지 못한 답, 한도 안에 없음)만 정했고 이 경우는 정하지 않았다. 그래서 stderr가 기록에 없는 고장을 말한다. 기대: 계약이 정한 글을 쓰거나, 정해지지 않은 동작이라고 보고한다.

F5 [경미] `crates/hbs_cli/src/session.rs`의 `end_early` → `Host::abort`. `hbs_cli.md` 6.6절 3.
   실패 방식: `handshake_failed` 뒤, 또는 `initialize` 한도의 `launch_failed` 뒤에 그 고장 줄을 쓰다가 저장이 실패한 경우다. 그러면 `abort`가 `close_all`을 부르고, 연 역할이 없는데도 `shutdown`을 보낸다. `initialize` 한도의 경우에는 `initialize`가 아직 걸린 채로 보낸다. 기대: 그 두 고장 뒤에는 요청을 더 보내지 않는다.

F6 [경미] 꾸러미 파일. AGENTS.md 8절 5와 brief의 "보고".
   실패 방식: `coord/packages/S1-15/`에는 `brief.md`와 `scope.txt`뿐이고 `report.md`가 없다. 그래서 주도 세션에 남은 기록이 없다: 설계 결정, gate 출력, 계약과 다른 점(F4의 글을 고른 것, 아래 계약의 문제 3의 꼴, 18절 12의 빈 환경을 실제로 확인한 것). 기대: AGENTS.md 형식의 `report.md`.

## 계약의 문제
1. 6.6절 3과 11.2절의 충돌. `device.open`이 한도 안에 오지 않으면(`open_failed` `{kind: deadline}`) 열어 둔 역할을 닫고 `shutdown`해야 한다. 그러면 답이 오지 않은 `device.open`이 걸린 채로 다음 요청을 쓰게 된다. brief 수용 7("하나씩 쓰고 답을 기다린 뒤 다음을 쓴다")과 어긋난다. 구현은 6.6절 3을 따른다. 어느 쪽이 맞는지 계약이 정해야 한다.
2. 6.6절과 8.5절에는 끝내는 요청에서 연결이 끝나거나 쓰기 전에 거절된 때의 글이 없다(F4).
3. 8.2절의 `Toml { Syntax { range: Some(r) } }`는 `r.start`의 위치를 구할 수 없을 때(글자 경계가 아닐 때)의 꼴을 정하지 않았다. 구현(`load.rs`의 `toml_message`)은 그때 자리가 없는 한 줄을 쓴다.
4. 18절 12("빈 환경에서 `hbs-sim.exe`가 뜨는지는 확인하지 않았다")는 이제 사실이 아니다. 실제 시뮬레이터 시나리오가 `ExplicitOnly(vec![])`으로 통과했다(gate 로그). S1-D3이 고칠 문장이다.
5. `hbs_wire.md` 8절("쓰지 않는 것")과 `hbs_record.md` 4.5절에는 기록 줄의 `encode_line`이 `Int`·`Bool`·`Text` 값을 거절한다고 되어 있다. 그런데 `hbs_cli.md` 11.1절은 응답의 그런 값을 `Done`으로 받는다(`variants.lines` 15). 1단계 std 타입에는 그런 필드가 없어 지금은 생기지 않는다. 그런 필드를 가진 팩 타입이 오면 저장 오류(종료 4)가 된다. 그 팩을 들이는 계약(23, 24)이 정할 일이다.

## 확인하지 못한 것
- `report.md`가 없어 구현자의 설계 결정, 요청, gate 출력 원문을 보지 못했다.
- cargo와 gate를 다시 돌리지 않았다. gate 결과는 worktree `target/`의 로그로만 보았다. 그 로그가 보고된 커밋의 바이트와 같은 트리에서 나왔는지는 확인하지 못했다. 시각과 바뀐 경로 수는 맞는다.
- F1은 재현하지 않았다. `link.rs`와 `hbs_rpc` 소스(`deadline.rs`, `queue.rs`)를 읽고 판단했다.

REVIEW S1-15 042f23a0f3b56e7ba7532968b40d2465503a0d10 verdict=수정 필요

# S2-N15 보고
- rev: 14 | package: S2-N15 | status: done
- branch: pkg/S2-N15 | commit: 7de53a886accdff5fceb95db07e1232981547c9d | gate: PASS

에이전트가 보고 파일을 쓰지 못해 주도 세션이 두 행의 마지막 메시지를 그대로 옮겼다(행마다 한 소절, 그 안의 절 머리는 한 단계 낮췄다).

## 변경 요약

### 행 r1 묶음 B의 서빙 (커밋 4d4fb794b2083b2bff333f3bca4c60adf2b5b58a, gate PASS)

report.md를 쓰려 했지만 도구가 막았다("Subagents should return findings as text"). 그래서 지시대로 같은 내용을 아래에 둔다. 이것을 D:\hbstudio-wt\coord\packages\S2-N15\report.md에 넣어 달라.

- rev: 14 | package: S2-N15 | status: done (행 r1. 행 r2가 남았다)
- branch: pkg/S2-N15 | commit: 4d4fb794b2083b2bff333f3bca4c60adf2b5b58a | gate: PASS

#### 변경 요약

### r1 묶음 B의 서빙

- **커밋.** `4d4fb794b2083b2bff333f3bca4c60adf2b5b58a`. base `d33de66` 위의 커밋 하나다. 작업 트리는 깨끗하다.
- **한 일.**
  - `crates/hbs_simhost/src/stream.rs`(새 파일). 세션의 구독 표를 둔다: `u<k>`, 장치, 역할, 스트림, 받는 사건 읽기와 그 출처, 남은 credit, 마지막 `seq`, 살아 있음. 요청이 낳은 걸린 항목도 둔다.
    - 메시지는 (순간, 구독을 연 차례, 낸 차례)의 차례로 짓는다. 구독과 순간마다 하나이고, `EVENT_ITEMS_MAX`를 넘으면 나눈다. 그 순간의 마지막 메시지만 `through_ns`를 싣는다(H27).
    - credit을 더하고 쓴다.
    - 프로세스 없는 단위 시험 넷이 있다.
  - `src/session.rs`.
    - `device.subscribe`: 22절의 차례로 본다. params, 장치, 끝점, 채널이 틀리면 `rejected`, 스트림이 틀리면 `unsupported`, 이미 있는 구독이면 `rejected`다. 사건 읽기와, 쌍둥이가 내는 스트림(`records`)을 받는다(H35, H41).
    - `device.mark`: 곧바로 `mark_seq`와 [지금, 지금], `virtual`로 답한다.
    - 알림 `device.credit`: 잘못은 stderr 한 줄이다(H25).
    - `device.close`: 그 장치의 구독을 끝낸다.
    - `sim.advance`(V3): 구독이 없으면 1단계 그대로다. 있으면 바뀜 시각마다 한 걸음씩 가고, 구독한 스트림이 항목을 얻은 첫 순간에 멈춘다. 걸음 상한은 `MAX_ADVANCE_STEPS` = 10 000이고, 거부하면 세계를 되돌린다(H29).
    - `device.invoke`(V2): 동작 뒤 사건을 꺼내 답 앞에 보낸다. `OutsideRating`은 `outcome` `rejected`다(H40).
    - 세계를 지은 뒤와 세계를 부를 때마다 사건을 꺼낸다. 구독이 없으면 버린다(B5, H30).
    - 열기 답: `World::opened`의 그룹, `ratings_to_wire`로 지은 정격, 채널 없는 타입의 채널 `twin`을 싣는다(H39). 안전 계획, 안전 답, 호출, 구독의 채널은 그 장치의 채널이다.
    - 요청으로는 `Method::kind`가 요청이고 방향이 호스트→어댑터인 메서드만 받는다(H26).
  - `src/serve.rs`.
    - 받는 분류: 알림 `device.credit`은 `Normal`, 나머지 알림은 `Lossy`다.
    - 메시지는 credit 안에서만 `Server::notify`로 보내고, `Receipt` 뒤에 다음을 보낸다.
    - credit을 기다리는 동안에도 사건을 받는다. credit은 더하고, 요청은 `HELD_MAX` = `EVENT_CAPACITY`(16)개까지 모아 진행 중인 요청 뒤에 온 차례로 답한다. 17번째는 전송 실패, 코드 1이다(H28).
    - 기다리다 stdin이 끝나면 답 없이 코드 0으로 끝난다(H34).
    - `log`와 요청은 보내지 않는다.
  - `src/main.rs`: 모듈 문서와 종료 코드 주석을 고쳤다.
  - 새 시험.
    - `tests/bundle_b/`: 기준 세션 여섯을 줄 단위로 재생하고 결정성을 본다.
    - `tests/streams/`: 기다림, 모아 둔 요청과 그 상한, credit의 잘못, 구독과 장벽의 거부, 나눈 순간, 걸음 상한, 정격의 거부.
    - `tests/support/sessions.rs`: 묶음 B 대화록의 블록, `ecu_a`의 입력, 연결 사건을 시험 스레드에서 읽는 시뮬레이터.
  - 넘김.
    - `tests/session/`의 고리는 `advance_close_shutdown_and_methods_that_are_not_requests_of_the_host`가 되었다. `fixture.no_such_method`와, 요청으로 온 알림 메서드 셋을 보내 `params`를 읽지 않은 `unsupported`를 본다.
    - 1단계 `sim_faults`로 시뮬레이터를 모는 두 시험을 `a_sim_faults`로 옮겼다: `transcripts::sim_faults`(이제 `transcripts::a_sim_faults`)와 `ends::after_shutdown_is_answered_no_later_line_is_read_and_the_code_is_0`.
  - `docs/interfaces/hbs_sim.md`.
    - 17절의 상태를 고쳤다.
    - 21.1절에 H42를 가리키는 줄을 더했다.
    - 21.3절을 행 r1 뒤의 답으로 다시 썼다(결정 39절의 C6).
    - 26.1절에 "행 r1이 닫은 것"을 더했다.
    - 27절의 첫 줄과 H31을 고쳤고, 새 읽기 H42~H46을 더했다.
- **계획(지시)과 달라진 곳과 이유.**
  1. **열기 답과 사건 꺼내기를 r1에서 썼다.** 지시는 계약 24의 쌍둥이 열기 답(정격, 그룹, 채널 없는 타입의 채널, 사건 꺼내기)을 r2의 몫으로 두었다. 그러나 r1의 수용(`sim_streams`와 시나리오 세션의 통과)은 그것 없이 서지 않는다.
     - 모든 기준 세션의 열기 답 줄이 2단계의 `groups`, `channels`, `ratings`를 싣는다.
     - 구독이 항목을 받으려면 세계의 사건을 꺼내야 한다.
     - 본문은 r1이 썼고 기준 세션이 바이트로 보인다. r2에 남는 것은 수용 기준 4의 전용 시험(열기 답의 정격과 그룹, 채널 없는 장치의 채널, 사건을 내는 쌍둥이에서 사건 큐의 상한)과 `a_<id>` 옮김이다.
  2. **`a_sim_faults` 하나는 r1이 옮겼다.** 21.2절에서는 `params`가 `{}`인 `device.subscribe`가 `rejected`라, 1단계 `sim_faults`를 실제 시뮬레이터로 모는 범위 안의 두 시험이 깨진다.
     - 그 둘만 `a_sim_faults`(2단계 `supply.type.toml`, `board_a`)로 옮겼다. "타입에 없는 멤버 → `unsupported`" 기준은 `a_sim_faults`의 `undeclared`로 남는다(C20).
     - 나머지 1단계 대화록 다섯의 재생과 `tests/premises/`는 그대로 두었다. 1단계 타입에는 그룹, 정격, 사건이 없어 바이트가 같으므로 그대로 통과한다(25절 보장 8).
     - 그 다섯과 `premises`, `reissues`를 `a_<id>`로 옮기는 것은 r2다. `tests/premises/`의 주석 몇 곳("until S2-N15 serves it")은 이제 맞지 않고, r2가 그 모듈을 옮길 때 고칠 자리다.
  3. **인자가 있는 읽기(H42).** 21.1절의 3은 "읽기면 인자가 하나라도 있으면 거부"라는 1단계 글이다. 그런데 기준 `s2_flash`는 `probe.read32 addr=...`와 `probe.var name=...`을 `done`으로 답하고, 계약 24의 세계도 동작과 같은 규칙으로 읽기 인자를 받는다(5.5절의 1). 대화록을 따라, 읽기의 인자도 `Reading::params`에 대어 `arg_from_wire`로 읽는다. 인자가 없는 읽기에 인자가 오면 1단계처럼 거부한다.
  4. **인자와 시작(18.1절, 19.1절)과 `demo_fan`은 하지 않았다.** r1의 목록에도 r2의 목록에도 없다. 단위 입력이 필요한 `demo_fan`과 "two duts" 사례가 여기에 걸린다.
- **주도 세션에 넘길 요청.**
  1. 27절의 새 읽기 H42~H46을 확인해 달라. 특히 둘이다.
     - H42: 21.1절의 글과 기준 대화록이 달랐다.
     - H43: `device.safe`의 `EventOverflow`를 요청 전체의 `rejected`로 하고 세계를 되돌렸다.
  2. 다음을 r2나 다른 행에 배정해 달라: 18.1절과 19.1절(사슬의 `dut` 여럿, `PROFILE_CHAIN_MAX`, `resolve_profile`, `units` 입력과 `pack_unit_table`), `demo_fan`의 재생, `start`의 "two duts" 넘김.
  3. r2의 지시에 위 1(열기 답과 사건 꺼내기의 본문은 이미 있다)과 2(`a_sim_faults`는 이미 옮겼다)를 적어 달라.

#### 수용 기준별 근거

1. **실제 시뮬레이터 대화록.** `tests/bundle_b/`의 `sim_streams`, `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `pair`가 통과한다.
   - 예제 프로젝트 `ecu_a`의 입력(std 타입 다섯, 프로필, 모델)을 다이제스트 이름의 입력 저장소에 두고 띄운다.
   - `> ` 줄(요청과 `device.credit` 알림)을 하나씩 보내고, 그 아래 `< ` 줄(메시지와 답)을 차례대로 기다려 가린 뒤 바이트로 견준다.
   - `rejected` 줄(`sim_streams`의 둘)은 id, `code`, `message`, `data.kind`와 비지 않은 `detail`로 견준다(20.6절).
   - 답 뒤에 기다리는 메시지가 있으면 실패다: `log`, 대화록에 없는 메시지, 때 이른 메시지.
   - `sim_streams`의 `rpc:17`은 `u1`의 credit 줄 아래에서 답을 받는다(V4).
   - `a_sim_faults`는 `transcripts::a_sim_faults`가 본다.
   - `demo_fan`(`fixtures/s2/demo/transcripts/`)은 단위 입력이 있어야 해서 이 행에 없다(위의 4).
2. **1단계 대화록(R-6).** R-6의 답은 `a_<id>`이고(OD-1 (a)) 그 옮김은 r2다. 이 행에서는 `a_sim_faults`가 통과하고, 1단계 대화록 다섯(`pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `no_verdict`)이 1단계 바이트 그대로 통과한다(`tests/transcripts/`).
3. **기다림, 결정성, credit 밖으로 보내지 않음.**
   - `streams::the_end_of_stdin_while_a_message_waits_for_credit_ends_with_code_0_and_nothing_beyond_credit`: `sim_streams`의 줄을 `rpc:17`까지 한 번에 쓰고 credit 없이 stdin을 닫는다. 코드 0이고, stdout은 `rpc:16`까지의 줄 그대로다. 600 ms 배너도 `rpc:17`의 답도 없다. credit 0의 구독으로도 같은 것을 본다.
   - `streams::requests_that_come_while_a_message_waits_are_answered_after_it_in_their_order`
   - `streams::sixteen_requests_are_held_while_a_message_waits_and_the_seventeenth_ends_the_session`
   - `bundle_b::a_session_writes_the_same_lines_twice_and_whenever_its_credit_comes`: 구독이 있는 네 세션을 대화록대로 두 번, credit을 미리 1 000씩 준 채 한 번 돌린다. 나온 줄의 열이 셋 다 같다.
   - 단위 시험 `credit_is_taken_one_per_message_and_a_refused_credit_changes_nothing`.
4. **계약 24의 쌍둥이.** 본문은 이 행에 있고 기준 세션이 바이트로 보인다: 열기 답의 그룹, 정격, `twin` 채널, `twin` 채널의 안전 계획, 안전 답, 호출, 구독, 사건의 항목. 정격의 거부는 `streams::the_twin_s_rating_refusal_is_the_device_s_refusal_and_an_argument_refusal_is_an_error`가 본다. 전용 시험과 사건 큐 상한의 시험은 r2의 몫이다.
5. **`NotInThisStage`, 하류, gate.** 이 크레이트에는 `NotInThisStage`가 없다(전에도 없었다). gate의 선택에 `hbs_cli`가 들었고(`crate entries [hbs_cli]`) 그 시험이 통과했다. 핵심 gate는 PASS다.

새 시험이 결함을 잡는지 변이 열 가지로 보았다. 도구는 `D:\hbstudio-wt\n1\target\mut\`에 두었고, 변이를 넣었다가 되돌렸다. 열 가지 모두 새 시험이 하나 이상 실패했다.
- credit 없이 보냄
- 이른 멈춤 없음
- `HELD_MAX` 15
- `HELD_MAX` 17
- 모든 조각에 `through_ns`
- 모아 둔 요청을 큐 앞에 넣음
- `device.close`가 구독을 끝내지 않음
- 모르는 멤버를 받음
- 걸음 상한 없음
- 거부한 `sim.advance`에서 세계를 되돌리지 않음

#### 설계 결정과 이유

- **메시지는 답할 때 짓고, credit은 보낼 때 쓴다.** 세션은 요청의 답과 함께, 그 요청이 낳은 메시지 목록을 `seq`까지 매겨 돌려준다. 서빙 고리는 메시지마다 그 구독의 credit을 하나 쓰고, 없으면 기다린다.
  - 그래서 줄의 열은 입력과 요청의 열로만 정해지고, credit은 쓰는 때만 바꾼다(V6).
  - 요청과 요청 사이에는 걸린 항목이 없으므로 `device.mark`는 곧바로 답한다.
- **되돌리기는 세계를 복제해서 한다.** 걸음으로 가는 `sim.advance`(살아 있는 구독이 있을 때만)와 `device.safe`는 시작할 때 `World`를 복제해 둔다. 거부하면 그 복제로 되돌리고 걸린 항목을 버린다. 아직 아무것도 보내지 않은 때다.
  - 세계의 호출은 하나하나 스스로 되돌린다. 하지만 여러 호출에 걸친 요청을 거부할 때 "아무것도 바꾸지 않는다"(22절)를 지키려면 요청 앞의 세계가 있어야 한다.
  - 구독이 없는 `sim.advance`는 1단계처럼 `World::advance` 하나라 복제하지 않는다.
- **걸음 상한 10 000.** 세계의 `advance` 하나가 지나는 바뀜 시각의 상한과 같은 수다.
  - 걸음 하나의 일은 바뀜 시각 하나와 `next_event_time` 하나다. 그래서 걸음으로 간 진행도 1단계의 답만큼 곧바로 답한다(`sim_reply`가 여기에 기댄다).
  - 이유는 상수의 주석에 적었다.
- **`Broken`.** 항목이나 메시지에 전송 꼴이 없으면(H32) 세션은 답 없이 전송 실패로 끝난다. 오류 답 앞에 걸린 항목이 남는 경우도 같다(H45). 세계의 보장 5 때문에 닿지 않는 길이다. 그 항목을 보내면 오류 답 앞에 메시지가 서고, 버리면 증거를 말없이 지우게 된다.
- **받는 분류는 `Method`의 표에서 가져온다.** 예외는 하나다: 알림 `device.credit`만 `Normal`로 올린다(20.1절).
- **시험 하네스.** 묶음 B의 재생은 연결의 사건을 시험 스레드에서 읽는다.
  - 메시지는 쓴 차례로 온다. 답의 future가 준비되면 그 앞의 메시지는 이미 사건에 있다(`hbs_rpc.md`의 "받는 차례"). 그래서 답 뒤에 기다리지 않고 꺼낸 메시지는 대화록에 없는 메시지다.
  - 모아 둔 요청의 상한 시험은 요청마다 모르는 구독의 credit을 하나 보내고 그 stderr 줄을 기다린다. 받는 큐에 두 줄보다 많이 쌓이지 않으므로, 큐가 넘친 것과 상한에 걸린 것을 가를 수 있다.
  - 멤버 이름은 글로 쓰지 않는다. 요청은 타입 있는 본문으로 짓고, 대화록 줄을 바꿀 때는 `params` 원문을 다시 쓴 본문으로 바꾼다.

#### gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N15\scope.txt base=d33de665e9858870a2514ce55361417ed0960f99; 13 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 13 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 320 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 606 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1442 files outside legacy/ (1440 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 78 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_simhost]; crate entries [hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 601 file(s) from 22 dep-info file(s); none under legacy/, every .rs file scanned; 279 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

#### 계약과 다른 점, 남은 것

- **21.1절의 3과 기준 `s2_flash`(H42).** 위 "계획(지시)과 달라진 곳"의 3이다. 21.1절의 글 자체는 고치지 않았다. H42를 가리키는 줄과 읽기만 더했다.
- **22절과 21절의 `device.safe`(H43).** 항목이 여럿인 계획에서 두 규칙이 부딪친다. 22절은 "어느 요청이든 `EventOverflow` → `rejected`"이고, 21절은 "`Ok(Done)`이 아니면 `commanded` 거짓"이다. `EventOverflow`만 요청 전체의 거부로 읽었다.
- **이 행에서 시험으로 닫지 못한 길**(26.1절에 적었다).
  - 알림 `device.credit`의 `Normal` 분류: 받는 큐가 찼을 때만 `Lossy`와 다르고, 결정적으로 일으킬 수 없다.
  - `data_to_wire`의 실패(H32).
  - `device.safe`와 걸음 가운데의 `EventOverflow`: 한 호출이 사건을 65 536개 넘게 내야 한다.
  - H45.
- **r2의 몫으로 남은 것.**
  - 수용 기준 4의 전용 시험.
  - 1단계 대화록 다섯과 `tests/premises/`, `tests/reissues/`의 `a_<id>` 옮김. `premises`의 맞지 않게 된 주석도 그때 고친다.
  - 26.1절의 "인자와 시작"과 `demo_fan`. 배정을 요청했다.
  - "two duts" 넘김.
- **B8(나가 있는 credit의 합과 받는 큐).** 짐작하지 않았다. 시뮬레이터가 credit 밖으로 보내지 않는다는 것만 시험한다.

#### 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`을 고치지 않았다. `futures`의 `FutureExt::now_or_never`는 이미 있는 기능이다.

#### 리드에게 요청

1. H42~H46의 확인(위 "주도 세션에 넘길 요청"의 1).
2. 18.1절, 19.1절, `demo_fan`, "two duts"의 배정(같은 곳의 2).
3. r2의 지시 갱신(같은 곳의 3).

### 행 r2 계약 24의 쌍둥이와 마무리 (커밋 7de53a886accdff5fceb95db07e1232981547c9d, gate PASS)

S2-N15의 r2 행을 끝냈다. 커밋 7de53a886accdff5fceb95db07e1232981547c9d, 핵심 gate는 PASS다. report.md 쓰기는 도구가 막아서(서브에이전트는 보고 파일을 쓰지 말라는 거부), 지시대로 같은 내용을 아래에 넣는다. 주도 세션이 D:\hbstudio-wt\coord\packages\S2-N15\report.md에 옮겨야 한다. r1의 report.md는 이 행이 시작할 때 이미 없었다.

- rev: 14 | package: S2-N15 | status: done
- branch: pkg/S2-N15 | commit: 7de53a886accdff5fceb95db07e1232981547c9d | gate: PASS

#### 변경 요약

### r1 묶음 B의 서빙
- 커밋 `4d4fb79` (`S2-N15: 물결 4, hbs_simhost 1: 묶음 B의 서빙 (구독, credit, 장벽, sim.advance의 V3, 닫기, 기준 세션)`).
- r1의 보고 파일은 없었다. r1이 한 일은 그 커밋과 `docs/interfaces/hbs_sim.md`에 적혀 있다: 26.1절의 "행 r1이 닫은 것"과 27절의 H42~H46.
  - 세션의 상태와 `src/stream.rs`.
  - 21.2절의 메서드와 넓힌 묶음 A의 답: 열기 답의 `World::opened`, `ratings_to_wire`, 채널 `twin`, 사건 꺼내기, `OutsideRating`.
  - 20.1절의 분류와 기다림.
  - `tests/bundle_b/`, `tests/streams/`.
- r1의 gate 기록은 worktree의 `target\gate-r1.log`, `target\gate-r1b.log`에 있고 둘 다 `[gate] PASS`로 끝난다.

### r2 계약 24의 쌍둥이와 마무리
- 커밋 `7de53a886accdff5fceb95db07e1232981547c9d`. r1 커밋 `4d4fb79` 다음이다(base `d33de66`).

**한 일**
- **인자**(18.1절, `src/args.rs`)
  - 차례: `type` 하나 이상, `units` 없거나 하나, `dut` 하나 이상(잎이 먼저, `PROFILE_CHAIN_MAX`=8까지), `sim` 없거나 하나.
  - 그 밖의 차례와 아홉째 `dut`은 사용 오류(코드 2)다.
  - `Inputs`는 사슬을 `leaf`와 `extended`로 나눠 든다. 그래서 사슬이 비지 않는다는 것이 타입에 있다.
- **시작**(19.1절, `src/start.rs`)
  - 단위 표: `units` 입력의 바이트를 UTF-8로 읽어 `hbs_wire::record::decode_units`에 넘기고, 그 목록으로 `pack_unit_table`을 짓는다. `with_units`의 문제는 시작을 멈추지 않는다(H38). 입력이 없으면 제품 표다.
  - 타입 파일, 층, 모델을 그 표로 복호한다.
  - `dut` 파일마다 `decode_dut_layer(.., None)`을 부르고, 그다음 `resolve_profile`을 부른다.
  - 실패의 줄: 층에 값이 없으면 그 파일의 경로를, 사슬이 풀리지 않으면 잎의 경로를 적는다. 새 갈래는 `StartError::Units`와 `StartError::Chain`이다.
  - 모델의 있고 없음은 풀린 프로필의 `sim`으로 본다.
- **계약 24의 쌍둥이**: 열기 답의 정격과 그룹, 채널 없는 타입의 `twin`, 호출마다 사건 꺼내기는 r1이 본문을 썼다. r2는 이것을 `tests/twins/`의 시험으로 보였다.
- **1단계 대화록의 시험을 `a_<id>`로 옮김**
  - `tests/transcripts/`: 여섯 개, 2단계 std `supply.type.toml` 위에서.
  - `tests/premises/`: `std_supply_v1()`의 선언에 대 읽는다. 다이제스트는 `tests/reissues/`가 본다.
  - `pass`의 줄을 요청으로 쓰던 `tests/ends/`, `tests/start/`, `tests/session/`의 시험도 `a_pass`로 옮겼다.
  - 이제 이 크레이트에 `fixtures/s1/transcripts/`를 읽는 시험은 없다.
  - "타입에 없는 멤버 → `unsupported`"는 `a_sim_faults`의 `undeclared`가 고정한다(C20). 어느 묶음에도 없는 메서드는 `fixture.no_such_method`가 고정한다(C19).
- `tests/bundle_b/`에 `demo_fan`을 더하고 결정성 시험에도 넣었다. 입력은 데모 `rig_a`의 것이다: `fan.type.toml`, std `supply.type.toml`, 단위 입력, 프로필, 모델.
- "two duts" 사례는 사용 오류의 목록에서 시작 실패의 목록으로 옮겼다. 단언은 그대로다.
- **`hbs_sim.md`에서 고친 곳**
  - 17절의 상태.
  - 18.1절과 19.1절의 끝 항목을 "S2-N15 뒤"로.
  - 21.3절을 계약의 답으로 다시 썼다(C6).
  - 26절의 시험 목록(결정 24절의 요청 6).
  - 26.1절: "닫은 것", 넘김 셋의 처리, "행 r2가 닫은 것".
  - 27절: 없는 것의 표에서 인자와 시작의 줄을 뺐고, H31을 고쳤고, 새 읽기 H47과 H48을 더했다.
- 크레이트에 `NotInThisStage`는 없다(grep 결과 0, r1 때부터 없었다).

**계획과 달라진 곳과 이유**
- 열기 답의 정격·그룹·채널과 사건 꺼내기는 r1이 이미 본문을 썼다. 그래서 r2는 시험과 문서만 했다.
- 26.1절이 "다음 행"에 남긴 인자와 시작(18.1, 19.1절, `demo_fan`)은 행의 몫 글에 없었지만 이 행이 했다. 마지막 행이고, 수용 기준 1과 브리프의 목표(S2-N16b의 `run`이 이것을 기다림)가 요구한다.
- 넘김은 `tests/premises/`와 `tests/transcripts/`만 적었지만, 1단계 줄을 요청의 원천으로 쓰던 다른 시험도 `a_pass`로 옮겼다(H48).
- 손으로 지은 사례는 1단계 타입 파일(`TEXT_SUPPLY_V1`) 위에 남겼다. 이유는 둘이다.
  - 그 쌍둥이의 답이 1단계 바이트라는 21.2절의 줄을 계속 보인다.
  - `supply_with_erase`를 2단계 타입으로 바꾸면 `twin-incomplete`가 된다.
- 기대하는 `ratings`는 JSON 글로 쓰지 않았다. 대신 손으로 만든 타입 fixture의 `twin.rating`을 `ratings_to_wire`로 쓴 값과 견준다.
  - `kind`, `max`, `value`, `unit`, `items`가 `wire-keys.txt`의 이름이라 이 크레이트의 글에 JSON 키로 쓸 수 없다.
  - 바이트는 기준 대화록이 따로 고정한다.

#### 수용 기준별 근거
1. **실제 시뮬레이터 대화록이 통과한다.**
   - `bundle_b`: `sim_streams`, `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `pair`, `demo_fan`(`hbs_wire.md` 20.10절의 일곱).
   - `transcripts`: `a_pass`, `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_no_verdict`, `a_sim_faults`(21.3절의 여섯).
   - 방식: `> ` 줄을 하나씩 보내고 `< ` 줄을 가려 바이트로 견준다.
   - `sim_streams`의 `rejected` 두 줄은 `assert_line`이 `code`, `message`, `data.kind`와 비지 않은 `detail`로 견준다.
2. **1단계 대화록은 R-6(OD-1 (a))이 정한 재발행 `a_<id>` 바이트로 통과한다.** 근거는 `transcripts`, `premises`, `reissues`다. `fixtures/s1/transcripts/`는 고치지 않았다.
3. **credit을 기다리다 stdin이 끝나면 코드 0이다.**
   - 기다림: `streams::the_end_of_stdin_while_a_message_waits_for_credit_ends_with_code_0_and_nothing_beyond_credit`.
   - 결정성: `bundle_b::a_session_writes_the_same_lines_twice_and_whenever_its_credit_comes`(r2가 `demo_fan`을 더했다).
   - credit 밖으로 보내지 않음: 위 두 시험과 bundle_b의 "답 뒤에 기다리는 메시지 없음" 검사.
4. **계약 24의 쌍둥이.**
   - `twins::the_open_answer_carries_what_each_twin_declares_and_its_one_channel`: `ecu_a`의 다섯, `rig_a`의 `demo.fan@1`과 `rpm` 정격, 1단계 `supply@1`의 1단계 답.
   - `twins::a_device_without_channels_is_called_on_the_channel_its_endpoint_names`:
     - 안전 계획, 호출, 구독, 안전 답의 채널 `twin`.
     - 채널 `1`과 빠진 채널은 거부다. 채널이 있는 장치의 `twin`도 거부다.
     - 사건 읽기를 부르면 `unsupported`다.
   - `twins::the_events_of_the_choice_at_time_0_reach_no_subscription`(결정 33절의 5).
   - `twins::the_host_takes_the_events_of_every_call_so_the_event_queue_stays_under_its_bound`:
     - 사건 9 999개씩 내는 `sim.advance` 여덟이 모두 답을 받는다.
     - 사건을 꺼내지 않는 세계는 일곱째에서 `EventOverflow`다. 이 전제를 `hbs_sim`으로 먼저 보였다.
     - 한 호출이 혼자 상한을 넘으면 `rejected`이고, 시각과 세계는 그대로다.
5. **`crates/hbs_simhost`에 `NotInThisStage`가 없다.** 범위의 `hbs_cli` 시험은 gate의 tests 단계에서 통과했다. 핵심 gate는 PASS다.

**18.1절, 19.1절의 시험**
- `start::every_usage_error_of_the_argument_vector_ends_with_code_2_before_serving`:
  - `units`의 자리와 수.
  - 아홉 파일의 사슬.
  - 모델 뒤의 `dut`.
- `start::every_failure_of_the_start_order_ends_with_code_2_before_serving`:
  - 단위 입력: 다이제스트, UTF-8, 줄 끝, 모자란 멤버, 타입 파일.
  - "two duts", 거꾸로 된 사슬, 끝이 빠진 사슬, 프로필이 아닌 층.
  - 끝 파일이 적은 모델이 없음.
- `start::a_profile_chain_up_to_its_bound_is_resolved_leaf_first`: 8 파일의 사슬, `ecu_b`→`ecu_a`.
- `start::the_units_input_builds_the_table_the_registry_builds`:
  - 데모 레지스트리의 `pack_units`와 `units`가 단위 입력의 목록, 그리고 그것으로 지은 표와 같다.
  - 단위 입력이 없으면 코드 2다.
  - H38: 다른 선언의 `with_units` 문제는 시작을 멈추지 않는다.
  - 두 번 선언한 `rpm`은 표에서 빠진다.

**변이 시험** (도구는 worktree `target\r2\mut\`, 매번 되돌렸다). 일곱 모두 해당 시험이 실패로 잡았다.
- 사슬 상한 제거.
- 단위 입력 무시.
- 사슬의 잎만 읽기.
- 세계를 지은 뒤 사건을 꺼내지 않기.
- 구독 없는 `sim.advance` 뒤 사건을 꺼내지 않기.
- `with_units` 문제로 멈추기.
- 채널 없는 타입에 `opened`의 빈 채널 쓰기.

#### 설계 결정과 이유
- `Inputs { leaf, extended }`: 사슬이 비지 않음을 타입으로 든다. 그래서 풀리지 않은 사슬의 실패 줄에 잎의 경로를 기본값 없이 쓴다.
- 단위 표는 `decode_units`와 `pack_unit_table`만으로 짓고 `PackUnit`을 이름으로 쓰지 않는다. 그래서 `hbs_record`에 의존을 더하지 않았다.
- `with_units`의 문제는 버린다(H38). 시험이 그 성질을 보인다.
- 세계에 기대는 시험은 `hbs_sim`으로 지은 세계로 전제를 먼저 보인다.
- 단위 입력의 글 `DEMO_UNITS`는 `hbs_wire.md` 20.1절의 바이트를 시험에 손으로 썼다. 그 fixture 파일은 없고, `fixtures\`는 고치지 않는다.

#### gate 출력
```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N15\scope.txt base=d33de665e9858870a2514ce55361417ed0960f99; 18 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 18 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 320 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 606 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1443 files outside legacy/ (1441 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 78 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_simhost]; crate entries [hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 596 file(s) from 22 dep-info file(s); none under legacy/, every .rs file scanned; 273 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- gate는 커밋 직전의 작업 트리에서 돌았고, 그 내용이 커밋과 같다.
- 전문은 worktree의 `target\r2\gate1.log`에 있다.
- `NotInThisStage` 78개는 모두 다른 크레이트의 것이다.

#### 계약과 다른 점, 남은 것
- 계약과 다르게 답한 곳은 없다. 대화록과 fixture는 고치지 않았다.
- 시험으로 닫지 못한 길(26.1절):
  - 알림 `device.credit`의 `Normal` 분류.
  - H32(`data_to_wire`가 값을 쓰지 못함).
  - `device.safe`와 걸음 가운데의 `EventOverflow`.
  - H45(걸린 항목이 남은 오류 답).
- `hbs_sim.md` 17절의 "H36~H41 … 확인을 기다린다"는 결정 40절이 확인한 뒤에도 그대로 두었다. 이 꾸러미가 정한 읽기가 아니기 때문이다.

#### 의존성과 lock 변경
없음.

#### 리드에게 요청
1. H47과 H48을 확인해 달라. r1의 H42~H46도 확인을 기다린다.
   - H47: 단위 입력의 바이트가 UTF-8이 아니면 시작 실패다.
   - H48: 1단계 줄을 쓰던 시험도 `a_pass`로 옮겼고, 1단계 타입 파일은 손으로 지은 사례에 남겼다.
2. `hbs_sim.md` 17절의 H36~H41 확인 상태(결정 40절)를 단계 끝 문서 손질에서 맞춰 달라.
3. S2-N16b에 넘길 것: 시뮬레이터는 이제 18.1절의 인자를 받는다(사슬의 `dut` 여럿, `--input units`). 데모의 단위 입력 바이트는 `hbs_wire.md` 20.1절의 글이다. `tests/support/sessions.rs`의 `DEMO_UNITS`가 그 글을 손으로 쓴 것이다.

관련 파일:
- D:\hbstudio-wt\n1\crates\hbs_simhost\src\args.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\src\start.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\src\main.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\tests\twins\mod.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\tests\start\mod.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\tests\transcripts\mod.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\tests\premises\mod.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\tests\support\mod.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\tests\support\sessions.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\tests\bundle_b\mod.rs
- D:\hbstudio-wt\n1\docs\interfaces\hbs_sim.md

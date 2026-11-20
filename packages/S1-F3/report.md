# S1-F3 보고
- rev: 14 | package: S1-F3 | status: done
- branch: pkg/S1-F3 | commit: 9dd25ae411cd09bb646ca489fb0073d4a6f661f1 | gate: PASS

## 변경 요약

### 검토 수정

- **커밋**: `9dd25ae411cd09bb646ca489fb0073d4a6f661f1`, base `d65d898dfd33444319f4c65540d8f541808128f4`.
  - 바뀐 경로는 19개이고 모두 `scope.txt`의 `path` 안이다(gate paths 단계).
  - 작업 트리는 깨끗하다.
- 두 단위(쌍둥이와 호스트, 명령줄)가 써 둔 변경을 그대로 커밋했다. 핵심 gate는 첫 실행에서 통과했다. 행을 닫으며 고친 것은 없다.

**단위: 쌍둥이와 호스트 (arch-1, arch-4)**

- arch-1, `crates/hbs_sim/src/world.rs`
  - 코드 상수 `MAX_ACTIVATIONS: u32 = 10_000`을 두었다. 값과 이유는 상수 주석에 있다.
  - `World::advance`가 지나는 활성화 시각을 센다. 상한만큼 지난 뒤에도 `to` 이하에 활성화 시각이 또 있으면 `Err(SimError::TooManyActivations { at })`이다.
  - 일은 `live`의 사본에서 한다. 그래서 오류가 나면 세계와 시계는 호출 앞 그대로다(8절).
  - 셈은 호출마다 새로 시작한다.
- arch-1, `crates/hbs_sim/src/error.rs`: 새 갈래 `TooManyActivations { at: Nanos }`. `lib.rs`의 크레이트 문서에도 한 줄을 더했다.
- arch-1, `crates/hbs_simhost/src/text.rs`: `sim_error`에 새 갈래의 글을 더했다.
  - 묶음 A로 옮기는 길은 바꾸지 않았다. 세계의 `Err`는 이미 오류 `rejected`(detail 있음)로 간다(22절).
  - 전송의 새 낱말은 없다.
- arch-1의 시험
  - `crates/hbs_sim/tests/activations/mod.rs`: 새 모듈이고 `hbs_sim.rs`에 등록했다. 시험 셋이 있다.
  - `surface/mod.rs`: 갈래 목록에 새 갈래를 더했다.
  - `crates/hbs_simhost/tests/session/mod.rs`: 프로세스 시험 하나.
  - `support/mod.rs`
    - `Simulator::send_within`: `hbs_rpc::wait_until`로 한도 있게 기다린다.
    - 상수 `SIM_REPLY = 10 s`: hbs.exe의 값을 손으로 옮긴 것이다.
    - `lane()`: 차선 고르기를 묶은 함수다.
- arch-4: `hbs_rpc`의 이유 없는 `allow` 넷에 `reason =`을 달았다.
  - 위치: `src/process.rs`(tests 모듈), `src/windows.rs`(tests 모듈), `src/mcp/tests.rs`, `tests/mcp.rs`.
  - 검토가 든 `hbs_rpc` 네 곳 전부다. `hbs_ui` 여섯 곳은 S1-G5 몫이다.

**단위: 명령줄 (safety-3, safety-2/honesty-3, honesty-1, honesty-2, tests-2, tests-3)**

- safety-2, honesty-3: `crates/hbs_cli/src/session.rs`
  - `Host::abort`가 `device.safe` 답을 버리지 않고 `Host::safed`로 넘긴다.
  - 답이 `done`이 아니거나 그 채널이 `commanded`가 아니면 stderr에 한 줄을 쓴다.
    - 오류 답: 종류와 detail
    - 알아듣지 못한 답: 원문
    - 지령했다고 하지 않은 답: 원문
  - 그 뒤 확인되지 않은 채널마다 `끝 상태 <역할> 채널 <채널>: 알 수 없음`을 쓴다.
  - 기록에는 아무것도 더 쓰지 않는다. 글 넷은 `text.rs`의 메시지 표에 있다.
- honesty-1: `crates/hbs_cli/src/reply.rs`
  - `safe_done`은 같은 끝점과 채널을 두 번 든 답을 알아듣지 못한 답(받은 원문)으로 본다(`each_once`).
- honesty-2: `crates/hbs_cli/src/link.rs`
  - `Link::refused`를 없애고 자유 함수 `refusal(error, 종료 신호, sim_reply)`를 두었다.
  - `Closed`가 아닌 거절은 `transport`다. 연결이 살아 있을 때뿐이다.
  - `Closed`면 `Connection::termination()`을 `wait_until(.., sim_reply)`로 기다려 끝 이유의 낱말을 쓴다.
  - 한도 안에 오지 않으면 `deadline`이고 링크는 `stalled`다.
- tests-2: `crates/hbs_cli/tests/scenarios/peer.rs`
  - 일지에서 가리지 않은 `initialize` 줄을 코덱으로 읽는다. `host.version`이 `run`에 준 `9.8.7-test`와 같은지 본다.
  - `session()`이 `run`에 주는 판을 `"0.0.0"`에서 이 상수로 바꿨다.
- tests-3: `crates/hbs_cli/src/peer.rs`
  - FLOOD 상대: 요청을 읽고, 수신 큐를 넘치게 쓰고(`burst`), 답한 뒤 끝난다.
  - 시험의 오류 스트림 `Held`는 첫 쓰기에서 종료 신호를 기다린다. 그래서 답을 받기 전에 넘침이 생긴다.
  - SILENT 상대는 입력 끝에서 `burst`를 쓴다.
  - `#[cfg(test)] Link::termination()`을 더했다.
- safety-3
  - 기록 실패 경우는 통합 시험이다. 재생 상대가 open 답 앞에 제 메시지를 보내고, 그 줄에서 LockOn이 기록을 잠근다.
  - 엔진 오류 경우는 단위 시험 `session::aborted`다. 빈 레지스트리를 주어 `Engine::new`가 ContextMismatch를 낸다. 재생 상대는 `peer::replay_peer`가 `target\debug`에서 찾는다.

**계획과 달라진 곳과 이유**

1. **arch-1에 새 갈래를 더했다.** 기존 `Unsettled { at }`를 쓰지 않고 `TooManyActivations { at }`를 만들었다.
   - `Unsettled`는 "그 시각에 정착하지 않는다"는 뜻이다. 상한에 걸린 경우에는 시각마다 정착한다. 그래서 `Unsettled`를 쓰면 원인과 반대되는 말이 된다(AGENTS 2.1).
   - brief가 허용한 "갈래 하나 더함"이다.
   - `SimError`는 non_exhaustive가 아니다. 전체 match는 `hbs_simhost/src/text.rs`와 `hbs_sim/tests/surface` 두 곳이고, 둘 다 고쳤다.
2. **상한 값은 10 000이다.**
   - 1단계 모델은 한 advance에 활성화를 많아야 하나 지난다.
   - 속성 시험의 세계는 수십 이하다.
   - 1 ms 주기 규칙도 한 advance에 10 s를 지날 수 있다.
   - 측정(debug, 규칙 하나 모델): 10만 활성화에 약 0.9 s. 그래서 1만이면 약 0.09 s로, `sim_reply`보다 훨씬 짧다.
3. **오류의 차례.** 상한 검사는 (상한+1)번째 시각을 정착시키기 전에 한다. 그 앞에서 정착하지 못하는 시각이 있으면 `Unsettled`가 먼저 나온다.
4. **simhost 프로세스 시험의 "한도 안에".** hbs.exe의 `sim_reply`(10 s)까지 기다린다는 뜻이다. 시험은 사건(답)으로 촉발한다. 10 s는 고장 난 경우를 끊는 상한일 뿐이다.
5. **honesty-2에서 한도 안에 끝 이유가 오지 않는 경우.** brief에 정해져 있지 않다. 단위는 `deadline`으로 적고 링크를 `stalled`로 두었다. 입력은 닫혔고, 그 뒤로는 쓸 수 없다.
6. **safety-2의 `알 수 없음` 채널 줄을 brief보다 넓게 쓴다.**
   - 더 쓰는 경우: 답이 없는 역할, 보내지 못한 역할, 보내지 않은 역할(멈춘 링크, 앞선 무응답).
   - 근거: AGENTS 2.2, 2.6, HB-17.
   - 빼려면 `abort`의 `else false` 분기만 바꾸면 된다.
7. **done인데 그 채널 항목이 없는 답.** `channels: []` 같은 답도 "지령했다고 하지 않은 답"으로 본다. 엔진도 이 경우를 `unknown`으로 판정한다.
8. **엔진 오류의 abort 시험은 단위 시험이다.**
   - `run`으로는 엔진 오류에 닿을 수 없다. 계획과 레지스트리가 같은 파일에서 온다.
   - 이 시험은 hbs-peer.exe가 이미 지어져 있어야 한다. gate는 hbs_testkit을 먼저 짓는다.
   - `cargo test -p hbs_cli`만 따로 돌리면 hbs_testkit 빌드가 먼저 필요하다. 없으면 원인을 적은 assert로 실패한다.
9. **긴급 칸은 일지로 보이지 않는다.** 걸린 요청이 언제나 하나이고, 줄의 바이트도 같다. 시험은 `device.safe` 줄과 그 자리를 본다.
10. **"큐가 마를 때까지 비움" 변이는 SILENT 시험이 잡지 못한다.** 사건만으로는 드러나지 않는다. 이 변이는 `link::waiting` 단위 시험이 속도와 상관없이 잡는다. 시험 문서에 그렇게 적었다.

**주도 세션에 넘길 요청**: 아래 "리드에게 요청" 절에 있다.

## 수용 기준별 근거

1. **항목마다 시험이 있고, 잡는 변이를 이름 붙였다.** 단위들은 변이를 코드에 넣어 실패를 확인한 뒤 되돌렸다. 커밋에 변이 표식은 없다.

| 항목 | 시험 | 잡는 변이 |
|---|---|---|
| arch-1 | `activations::an_advance_over_as_many_activations_as_the_bound_is_taken` | 상한이 하나 낮음(9 999) |
| arch-1 | `activations::an_advance_over_one_activation_more_changes_nothing` | 상한이 하나 높음(10 001), 상한 없음, 오류 때 지나온 만큼 세계를 남김, 틀린 `at` |
| arch-1 | `activations::the_bound_counts_the_activations_of_one_advance` | 셈이 쌓임(호출마다 새로 세지 않음) |
| arch-1 | `surface::the_error_variants_are_those_of_the_document` | 문서 없이 갈래를 더하거나 뺌(컴파일) |
| arch-1 | `hbs_simhost` `session::an_advance_past_the_activation_bound_is_refused_in_time_and_the_host_ends_at_the_end_of_stdin` | 상한 없는 쌍둥이(10.18 s에 "no answer within 10s"로 실패, 감독기가 거둠), 오류를 결과로 옮김, 시계를 옮김, 거부 뒤 서빙을 멈춤, 0이 아닌 종료 코드 |
| safety-3 | `scenarios::peer::a_record_that_fails_after_a_role_was_opened_safes_it_and_ends_the_session`, `session::aborted::an_engine_error_after_the_roles_were_opened_safes_them_then_ends_the_session` | M1(`abort` 본문을 `give_up`으로 바꿈), `device.safe` 누락, 차례 바뀜, 뒤에 더 보낸 요청, 기록함, 4가 아닌 종료 코드 |
| safety-2, honesty-3 | `scenarios::peer::a_safing_reply_that_is_not_understood_is_said_with_the_channel_it_leaves_unknown`, `scenarios::peer::a_safing_reply_that_did_not_command_the_channel_is_said_with_it`, 엔진 오류 시험(오류 답 `rejected`), `text::tests::the_safing_of_a_failed_run_has_its_words` | M5(답을 보지 않고 버림) |
| honesty-1 | `link::tests::a_safe_reply_that_names_the_opened_channel_twice_is_not_understood` | M2(`each_once`가 늘 참) |
| honesty-2 | `link::refused::*` 셋 | M3(기다리지 않고 한 번만 봄), 낱말 바꿈, 한도 없는 대기, 살아 있는 연결에서 기다림 |
| tests-2 | `scenarios::peer::the_greeting_carries_the_version_run_was_given` | M4(판을 `"0"`으로 고정) |
| tests-3 | `peer::tests::a_reply_is_taken_after_the_simulator_wrote_past_the_receive_queue`, SILENT 시험, BURST 시험 | M6(메시지를 Normal로 분류, 셋 다 실패), 온 답을 받지 않음, burst 사건을 말하지도 세지도 않음 |
| arch-4 | 없음(속성의 글) | clippy 통과 |

2. **기존 시험이 모두 통과하고 핵심 gate가 PASS다.**
   - `hbs_cli`: lib 40, bin 1, 통합 69
   - `hbs_engine`: 75, doc 7
   - `hbs_rpc`: 33 / 6 / 14 / 36
   - `hbs_sim`: 1 / 101, doc 2
   - `hbs_simhost`: 28

## 설계 결정과 이유

"검토 수정"의 "계획과 달라진 곳과 이유" 1~10에 있다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S1-F3\scope.txt base=d65d898dfd33444319f4c65540d8f541808128f4; 19 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 19 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 195 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 149 include_str!/include_bytes! call(s) in 9 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 691 files outside legacy/ (691 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_rpc, hbs_sim, hbs_simhost]; crate entries [hbs_engine]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 428 file(s) from 30 dep-info file(s); none under legacy/, every .rs file scanned; 93 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸다. 커밋은 그 트리를 그대로 담았다. 전체 로그는 `D:\hbstudio-wt\n3\target\s1f3-gate.log`에 있다.

## 계약과 다른 점, 남은 것

- **공개 표면**: 바뀐 것은 `SimError::TooManyActivations { at }` 하나다. brief가 허용한 것이다. 계약 문서 반영은 리드에게 요청한다.
- **확인하지 못한 것**
  - honesty-2의 실제 경합(reap 워커가 쓰는 쪽을 먼저 닫음): 프로세스로 재현하지 않았다. 결정적 단위 시험만 있다.
  - `deadline` 경로: 실제 프로세스에서 관찰하지 않았다.
  - 큰 모델(규칙 수십 개)의 응답 시간: 재지 않았다. release 빌드도 재지 않았다. 규칙 하나 모델로 잰 값에서 추정한 것이다.
  - burst의 stderr 버림: Windows 파이프 버퍼가 512 KiB보다 훨씬 작다는 전제에 기댄다. 버퍼 크기는 재지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

계약 문서는 범위 밖이므로 문장으로 요청한다.

1. **`hbs_sim.md`**
   - 2절: `SimError`에 `TooManyActivations { at: Nanos }`를 더한다.
   - 6.3절 2번 뒤: "한 `advance`가 지나는 활성화 시각의 수에는 코드 상수 상한이 있다. 상한만큼 지난 뒤 `to` 이하에 활성화 시각이 또 있으면 `Err(TooManyActivations { at: 그 시각 })`이고 세계는 그대로다(`now`도). 그 앞 시각까지의 `advance`는 받아들여진다. 상한의 값과 이유는 그 상수의 주석에 있다."
   - 8절 표에 행: `TooManyActivations { at }` | `advance`: `to`까지의 활성화 시각이 상한보다 많다 | 그대로.
   - 9절 보장 4를 고친다: "`advance(b)`가 받아들여지면 `advance(a)` 다음 `advance(b)`도 받아들여지고 같은 세계다." 상한 때문에, 나누면 받아들여지는 것이 한 번에는 거부될 수 있다.
   - 10절: 비용 문장에 상한을 적는다.
   - 16절 결정 표에 행 하나를 더한다(S1-F3 arch-1).
   - 22절은 바꿀 것이 없다.
2. **`hbs_cli.md` 5절 `sim_reply` 행**: "쌍둥이는 곧바로 답한다"의 근거로 이 상한을 적을 수 있다.
3. **`hbs_cli.md` 6.5, 11.2(initialize 행)와 `hbs_record.md` 5.4**: `Closed` 거절의 처리를 적는다.
   - 끝 이유를 종료 신호로 `sim_reply`까지 기다린다.
   - 그 안에 오지 않으면 `deadline`으로 적고 링크는 멈춤이다.
   - 지금 문서는 `Connection::end_reason()`을 가리킨다.
4. **`hbs_cli.md` 8.5 표**: 아래 네 행을 더한다.
   - `hbs: 역할 <역할>의 안전화 요청에 오류 답: <종류> [<detail>]`
   - `hbs: 역할 <역할>의 안전화 요청에 알아듣지 못한 답: <원문>`
   - `hbs: 역할 <역할>의 안전화 요청에 지령했다고 하지 않은 답: <원문>`
   - `hbs: 끝 상태 <역할> 채널 <채널>: 알 수 없음`
5. **`hbs_cli.md` 6.1 둘째 글머리(18절 14와 함께)**: abort의 `device.safe` 결과를 stderr에 보이는 규칙을 적는다. 정해 줄 것: 답이 없는 역할, 보내지 못한 역할, 보내지 않은 역할에도 `알 수 없음` 줄을 쓰는가. 지금 구현은 쓴다(위 6).
6. **`hbs_cli.md` 11.2 `device.safe` 행**: "채널마다 정확히 한 번. 같은 끝점과 채널이 둘이면 알아듣지 못함(받은 원문)"을 더한다.
7. **판정을 청한다**
   - simhost 프로세스 시험이 `sim_reply` 10 s를 실패 상한으로 쓰는 것이 TS-14에 맞는가(위 4).
   - 엔진 오류 abort 단위 시험이 hbs-peer.exe가 먼저 지어져 있기를 요구한다(위 8).
8. **S2-C 입력 후보**: `hbs_cli.md` 11.2에 따르면 hbs.exe는 `sim.advance`의 오류 답을 "시뮬레이터 잃음(알아듣지 못한 답, 원문)"으로 기록한다.
   - 그래서 상한에 걸린 실행은 `port_lost`로 끝나고, 원인은 detail에만 보인다.
   - 시뮬레이터가 알아듣고 거부한 경우인데 "알아듣지 못함"으로 적히는 셈이다.


## 단위 보고: 쌍둥이와 호스트

# 단위 보고: 쌍둥이와 호스트 (S1-F3, arch-1, arch-4)

커밋하지 않았다. 작업 트리에 변경이 남아 있다(worktree `D:\hbstudio-wt\n3`, 가지 `pkg/S1-F3`). 고친 파일은 모두 내 경로 안에 있고, 다른 경로는 건드리지 않았다.

## 만든 것과 고친 것

**arch-1. 한 `advance`가 지나는 활성화 수의 상한**

`crates/hbs_sim/src/world.rs`
- 코드 상수 `MAX_ACTIVATIONS: u32 = 10_000`을 두었다. 값과 이유는 상수 주석에 적었다.
- `World::advance`가 지나는 활성화 시각을 센다. 상한만큼 지난 뒤에도 `to` 이하에 활성화 시각이 또 있으면 `Err(SimError::TooManyActivations { at: 그 시각 })`이다.
- 일은 `live`의 사본에서 하므로, 오류가 나면 세계와 시계는 호출 앞 그대로다(8절).
- 셈은 호출마다 새로 시작한다.

`crates/hbs_sim/src/error.rs`
- 새 갈래 `TooManyActivations { at: Nanos }`를 더했다.
- 문서 주석: `at`은 상한 뒤의 첫 활성화 시각이다. 그 앞의 시각은 모두 정착했으므로, `at` 앞 시각까지의 advance는 받아들여진다.

`crates/hbs_sim/src/lib.rs`
- 크레이트 문서에 한 줄을 더했다: 한 advance는 정해진 수까지만 활성화 시각을 지난다.

`crates/hbs_sim/tests/activations/mod.rs` (새 파일)
- 시험 셋. 모델은 `after = 1 ns`인 규칙 하나이고, 그 규칙의 draw가 자기 조건을 거짓으로 만든다. 그래서 1 ns마다 다시 걸리고, `t`에서 `t+n`까지의 advance가 정확히 `n`개 활성화를 지난다.
- 이 모듈을 `crates/hbs_sim/tests/hbs_sim.rs`에 등록하고 머리 문서를 고쳤다.

`crates/hbs_sim/tests/surface/mod.rs`
- 오류 갈래 목록에 새 갈래를 더했다.

`crates/hbs_simhost/src/text.rs`
- `sim_error`에 새 갈래의 글을 더했다.
- 묶음 A로 옮기는 길은 바꾸지 않았다. 세계의 `Err`는 이미 오류 `rejected`(detail 있음)로 간다(22절). 전송의 새 낱말은 없다.

`crates/hbs_simhost/tests/support/mod.rs`
- `Simulator::send_within`(`hbs_rpc::wait_until`로 한도 있는 대기)를 더했다.
- 상수 `SIM_REPLY = 10 s`를 더했다. hbs.exe의 `sim_reply` 값을 손으로 옮긴 것이다.
- 차선 고르기를 `lane()` 함수로 묶었다. 동작은 같다.

`crates/hbs_simhost/tests/session/mod.rs`
- 프로세스 시험을 더했다: `an_advance_past_the_activation_bound_is_refused_in_time_and_the_host_ends_at_the_end_of_stdin`.
- 흐름: 위의 모델로 `hbs-sim.exe`를 띄우고(supervise 아래) `main`을 연다. `sim.advance { to_ns: 10 s }`를 보낸다.
- 단언:
  - 10 s 한도 안에 `rejected` 답이 온다(detail 있음).
  - 읽기의 시각이 `[0, 0]`이다. 시계가 움직이지 않았다.
  - 그 뒤의 `sim.advance(1000)`도 받아들여진다.
  - stdin을 닫으면 종료 코드 0으로 끝난다.

**arch-4. 이유 없는 `allow` 넷에 `reason =`**
- `crates/hbs_rpc/src/process.rs`(tests 모듈)
- `crates/hbs_rpc/src/windows.rs`(tests 모듈)
- `crates/hbs_rpc/src/mcp/tests.rs`
- `crates/hbs_rpc/tests/mcp.rs`

이유 글은 트리의 다른 곳과 같은 문구다("test setup and assertions fail loudly on purpose", 통합 시험은 ", also in helpers outside #[test] functions"를 덧붙임). 이미 이유 주석이 있는 셋(`protocol.rs:230`, `tests/contract.rs:3`, `tests/transport.rs:3`)은 그대로 두었다.

## 계획과 달라진 곳, 설계 결정

1. **새 갈래를 더했다(기존 `Unsettled { at }`를 쓰지 않았다).** `Unsettled`는 "시각 `at`에서 규칙이 정착하지 않는다"는 뜻인데, 상한에 걸린 경우는 각 시각이 다 정착한다. 그 갈래를 쓰면 원인과 반대되는 말을 하게 된다(정직성 2.1, 2.7). brief가 허용한 "갈래 하나 더함"이다. `SimError`는 `non_exhaustive`가 아니어서 전체 match가 깨질 수 있다. 작업공간에서 전체 match는 `hbs_simhost/src/text.rs`와 `hbs_sim/tests/surface` 둘뿐이고, 둘 다 고쳤다.
2. **상한 값은 10 000이다.**
   - 1단계 모델(board_a)은 한 advance에 활성화를 최대 하나 지난다.
   - 속성 시험의 세계는 많아야 수십이다.
   - 1 ms 주기 규칙도 한 advance에 가상 시간 10 s까지 갈 수 있다.
   - 측정(debug 빌드, 규칙 하나 모델): 10만 활성화에 약 0.9 s였다. 그래서 10 000에서는 약 0.09 s다.
   - 한 시각의 비용은 규칙 수의 제곱 정도로 늘어난다. 10만이 아니라 1만으로 한 것은, 몇 규칙짜리 모델도 `sim_reply`(10 s)보다 훨씬 먼저 답하게 하려는 것이다.
3. **오류는 상한을 먼저 본다.** `at` 앞의 시각 하나가 정착하지 못하면 `Unsettled`가 먼저 나온다. 상한 검사는 (상한+1)번째 시각을 정착시키기 전에 한다.
4. **프로세스 시험의 "한도 안에"는 hbs.exe의 `sim_reply`(10 s)까지 기다리는 것이다.** 사건(답)으로 촉발하고, 시간은 고장 난 경우를 끊는 상한으로만 쓴다. 측정한 실제 응답 시간보다 약 100배 여유가 있다. 이것이 TS-14와 맞는지는 리드가 판정할 일이다.

## 시험이 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| `hbs_sim` `activations::an_advance_over_as_many_activations_as_the_bound_is_taken` | 상한이 하나 낮음(9 999). 돌려서 실패를 확인했다 |
| `activations::an_advance_over_one_activation_more_changes_nothing` | 상한이 하나 높음(10 001, 돌려서 실패 확인). 상한 없음(첫 단언에서 곧바로 실패). 오류 때 지나온 만큼 세계를 남김. 틀린 `at` |
| `activations::the_bound_counts_the_activations_of_one_advance` | 셈이 시작부터 쌓임(호출마다 새로 세지 않음). 10 001로도 실패 확인 |
| `surface::the_error_variants_are_those_of_the_document` | 문서 없이 갈래를 더하거나 뺌(컴파일) |
| `hbs_simhost` `session::an_advance_past_the_activation_bound_...` | 상한 없는 쌍둥이(`u32::MAX`). 돌려서 확인: 10.18 s에 "no answer within 10s"로 실패했고 감독기가 트리를 거뒀다. 남은 `hbs-sim.exe` 없음. 그 밖에 오류를 결과로 옮기거나, 시계를 옮기거나, 거부 뒤 서빙을 멈추거나, 0이 아닌 코드로 끝나는 호스트 |
| arch-4 | 속성의 글이라 시험 없음. clippy는 통과 |

변이를 넣은 파일은 시험 뒤 원래대로 되돌렸다. `world.rs`는 ASCII이고 BOM이 없다.

## 돌린 명령과 결과

모두 worktree에서 `.\ops\env.ps1`과 같은 호출로 돌렸다. 툴체인은 Rust 1.98.1 MSVC다.
- `.\tools\cargo.ps1 fmt --all`: 내 파일만 바뀌었다. 뒤의 `fmt --all -- --check`는 exit 0.
- `clippy -p hbs_sim / hbs_simhost / hbs_rpc --all-targets --all-features --locked -- -D warnings`: 셋 다 통과.
- `test -p hbs_sim --all-features --locked`: 1 + 101 + doc 2, 모두 통과.
- `test -p hbs_simhost --all-features --locked`: 28 통과.
- `test -p hbs_rpc --all-features --locked`: 33 + 6 + 14 + 36 통과.
- `test -p hbs_engine --all-features --locked`(범위 파일의 `crate` 항목, 쌍둥이 세계를 dev 의존으로 씀): 75 + doc 7 통과.
- 금지 낱말(`tools/policy/names.json`): 내가 더한 글에 걸리는 것 0.

## 확인하지 못한 것

- 핵심 gate는 돌리지 않았다(행을 닫는 에이전트의 몫).
- `cargo doc`과 release 빌드의 시간은 재지 않았다.
- `hbs_cli` 시험은 돌리지 않았다. hbs_cli의 시험은 board_a 모델만 쓰므로 영향은 없을 것으로 본다.
- 상한이 큰 모델(규칙 수십 개)에서 `sim_reply` 안에 답한다는 것은 재지 않았다. 규칙 하나 모델로 잰 값에서 추정한 것이다.

## 주도 세션에 요청할 것 (계약 문서는 내 범위 밖)

**`docs/interfaces/hbs_sim.md`**
- 2절: `SimError`에 `TooManyActivations { at: Nanos }`를 더한다.
- 6.3절 2번 뒤에 넣을 문장: "한 `advance`가 지나는 활성화 시각의 수에는 코드 상수 상한이 있다. 상한만큼 지난 뒤 `to` 이하에 활성화 시각이 또 있으면 `Err(TooManyActivations { at: 그 시각 })`이고 세계는 그대로다(`now`도). 그 앞 시각까지의 `advance`는 받아들여진다. 상한의 값과 이유는 그 상수의 주석에 있다."
- 8절 표에 행을 더한다: `TooManyActivations { at }` | `advance`: `to`까지의 활성화 시각이 상한보다 많다 | 그대로.
- 9절 보장 4를 고친다: "`advance(b)`가 받아들여지면 `advance(a)` 다음 `advance(b)`도 받아들여지고 같은 세계다." 상한이 생겨서, 나누면 받아들여지는 것이 한 번에는 거부될 수 있다.
- 10절: "`advance`의 비용은 지나는 활성화 시각의 수에 비례할 수 있다"에 상한을 적는다.
- 16절 결정 표에 행 하나(상한과 새 갈래, S1-F3 arch-1).
- 22절은 이미 `rejected`에 "세계의 `Err`"가 들어 있으므로 바꿀 것이 없다.

**`hbs_cli.md` 5절 `sim_reply` 행**
- "쌍둥이는 곧바로 답한다"의 근거로 이 상한을 적을 수 있다.

**계약에서 본 점 (S2-C 입력 후보)**
- hbs_cli.md 11.2대로라면 hbs.exe는 `sim.advance`의 오류 답을 "시뮬레이터 잃음(알아듣지 못한 답, 원문)"으로 기록한다. 그래서 상한에 걸린 실행은 port_lost로 끝나고, 원인은 원문의 detail에만 보인다. 계약이 정한 대로이지만, 시뮬레이터가 알아듣고 거부한 경우인데도 "알아듣지 못함"이라는 낱말로 적힌다.

UNIT 쌍둥이와 호스트 status=done


## 단위 보고: 명령줄

# S1-F3 단위 보고: 명령줄 (검토 수정)

맡은 여섯 항목(safety-3, safety-2/honesty-3, honesty-1, honesty-2, tests-2, tests-3)을 모두 고쳤습니다. hbs_cli의 clippy와 시험이 통과합니다. 커밋하지 않았고 report.md도 쓰지 않았습니다. gate는 행을 닫는 에이전트의 몫이라 돌리지 않았습니다.

## 고친 파일 (모두 범위 안, hbs_cli만)
- D:\hbstudio-wt\n3\crates\hbs_cli\src\reply.rs
- D:\hbstudio-wt\n3\crates\hbs_cli\src\link.rs
- D:\hbstudio-wt\n3\crates\hbs_cli\src\session.rs
- D:\hbstudio-wt\n3\crates\hbs_cli\src\text.rs
- D:\hbstudio-wt\n3\crates\hbs_cli\src\peer.rs
- D:\hbstudio-wt\n3\crates\hbs_cli\tests\scenarios\peer.rs

## 항목별로 한 일, 시험, 그 시험이 잡는 변이
아래 변이 M1~M6은 코드에 직접 넣어 시험이 실패하는 것을 실제로 보았고, 다시 되돌렸습니다(`MUTANT` 표식이 남지 않은 것도 확인).

**safety-3 (abort 경로 시험)**
- 기록 실패 경우: `scenarios::peer::a_record_that_fails_after_a_role_was_opened_safes_it_and_ends_the_session`
  - 재생 상대가 open 응답 앞에 스스로 메시지 하나를 보냅니다. 호스트가 그 메시지 줄을 말하면 LockOn이 기록을 잠급니다.
  - 기록이 잠기는 때는 사건으로 정해집니다. 첫 실패 줄은 언제나 safe_plan 줄입니다.
  - 확인하는 것: `Err(Store(Write))`, 종료 4, 기록은 머리뿐, stdout 빔, 일지가 `[init, open, safe_plan, device.safe(rpc:4), device.close(rpc:5), shutdown(rpc:6)]`, stderr 줄의 차례.
- 엔진 오류 경우: `session::aborted::an_engine_error_after_the_roles_were_opened_safes_them_then_ends_the_session`
  - `run`으로는 엔진 오류에 닿을 수 없습니다(계획과 레지스트리가 같은 파일에서 옵니다). 그래서 이 시험은 `session::run`에 빈 레지스트리를 줘서 `Engine::new`가 ContextMismatch를 내게 합니다.
  - 상대는 hbs-peer.exe이고, 일지와 종료 4, 아무것도 기록되지 않음, stderr 네 줄을 봅니다.
- 잡는 변이 M1: `abort`의 본문을 `give_up`으로 바꿈. 위 두 시험이 모두 실패했습니다.

**safety-2 / honesty-3 (abort의 device.safe 답을 보임)**
- `Host::abort`가 답을 버리지 않고 `Host::safed`로 넘깁니다. 기록에는 쓰지 않습니다.
- 새 메시지 넷(text.rs):
  - `hbs: 역할 <역할>의 안전화 요청에 오류 답: <종류> [<detail>]`
  - `hbs: 역할 <역할>의 안전화 요청에 알아듣지 못한 답: <원문>`
  - `hbs: 역할 <역할>의 안전화 요청에 지령했다고 하지 않은 답: <원문>`
  - `hbs: 끝 상태 <역할> 채널 <채널>: 알 수 없음` (ux.md 3절 채널 끝 상태 낱말, HB-17)
- 시험과 잡는 변이:
  - `scenarios::peer::a_safing_reply_that_is_not_understood_is_said_with_the_channel_it_leaves_unknown`
  - `scenarios::peer::a_safing_reply_that_did_not_command_the_channel_is_said_with_it`
  - 위 엔진 오류 시험(오류 답 `rejected`)
  - `text::tests::the_safing_of_a_failed_run_has_its_words`(글자 그대로)
  - M5: 옛 동작처럼 답을 보지 않고 버림. 셋 다 실패했습니다.

**honesty-1 (같은 채널이 두 번 든 답)**
- `reply::safe_done`이 같은 끝점과 채널이 두 번 든 답을 알아듣지 못함으로 받습니다(받은 원문). 함수 이름은 `each_once`입니다.
- 시험 `link::tests::a_safe_reply_that_names_the_opened_channel_twice_is_not_understood`: 같은 항목 둘, 반대 항목을 두 차례 모두.
- 잡는 변이 M2: `each_once`가 언제나 참. 시험이 실패했습니다.

**honesty-2 (`Closed` 거절의 끝 이유)**
- `Link::refused`를 지우고 자유 함수 `refusal(error, 종료 신호, sim_reply)`를 두었습니다.
  - `Closed`가 아닌 거절: `transport`. 연결이 살아 있을 때만입니다.
  - `Closed`: `hbs_rpc`의 `Connection::termination()`을 `wait_until(..., sim_reply)`로 기다려 그 끝 이유의 낱말을 씁니다.
- 결정적 단위 시험 `link::refused::*` 셋. 첫 번째 확인에서는 이유가 없고 다음 확인에서 생기는 future를 써서 경합을 결정적으로 재현합니다. 한도 0에서는 `deadline`, 살아 있는 연결이면 기다리지 않고 `transport`입니다.
- 잡는 변이 M3: 기다리지 않고 한 번만 봄. 시험이 실패했습니다.

**tests-2 (`initialize`의 판)**
- `scenarios::peer::the_greeting_carries_the_version_run_was_given`: 일지에서 가리지 않은 initialize 줄을 hbs_wire 코덱(`Initialize::decode`)으로 읽어 `host.version == "9.8.7-test"`를 봅니다.
- 이 값을 위해 `session()`이 `run`에 주는 판을 "0.0.0"에서 이 상수로 바꿨습니다.
- 잡는 변이 M4: link.rs에서 판을 "0"으로 고정. 시험이 실패했습니다.

**tests-3 (홍수 시험이 속도에 기대지 않게)**
- FLOOD 상대: 요청을 읽고, 수신 큐를 넘치게 쓰고(burst), 답한 뒤 끝납니다.
- 시험 `peer::tests::a_reply_is_taken_after_the_simulator_wrote_past_the_receive_queue`(이름을 바꿈):
  - 오류 스트림 `Held`는 첫 쓰기에서 연결의 종료 신호를 기다립니다. 그래서 답을 받기 전에 넘침이 생깁니다.
  - 확인하는 것: 답을 받음, 메시지·형식 위반·stderr 버림이 각각 0보다 큼, burst의 메시지와 stderr 바이트가 모두 말해졌거나 버림으로 세어짐.
- SILENT 상대: 입력 끝에서 burst를 씁니다. 호스트는 그동안 reap에서 기다리기만 하므로 버림 줄이 사건으로 보장됩니다.
- 시험용 접근자 `#[cfg(test)] Link::termination()`을 더했습니다.
- 잡는 변이 M6: 메시지를 Lossy가 아닌 Normal로 분류. FLOOD 시험이 실패했고 SILENT·BURST 시험도 함께 실패했습니다.

## 계획과 달라진 곳과 이유
1. **honesty-2에서 한도 안에 끝 이유가 오지 않을 때.** 낱말을 `deadline`으로 하고 링크를 `stalled`로 둡니다. brief가 이 경우를 정하지 않았습니다. 입력은 닫혔는데 한도 안에 답(이유)이 없었다는 뜻이고, 그 뒤로는 무엇도 쓸 수 없습니다.
2. **safety-2의 채널 줄을 더 넓게 씀.** `알 수 없음` 채널 줄을 답 없음·보내지 못함·보내지 않음(멈춘 링크나 앞선 무응답)인 역할에도 씁니다. brief는 오류 답, 알아듣지 못한 답, `commanded` 거짓만 적었습니다. AGENTS 2.2, 2.6과 HB-17을 따랐습니다. 빼려면 abort의 `else false` 분기만 바꾸면 됩니다.
3. **done인데 채널 항목이 없는 답.** `channels: []` 같은 답도 "지령했다고 하지 않은 답"으로 봅니다. 엔진도 이 경우를 `unknown`으로 판정합니다.
4. **엔진 오류 시험은 단위 시험입니다.** hbs-peer.exe를 이 단위 시험 실행 파일의 `deps` 폴더 위(target\debug)에서 찾습니다(`peer::replay_peer`). gate의 testBins가 hbs_cli 시험 앞에 hbs_testkit을 짓습니다(layers.json 확인).
5. **긴급 칸은 일지로 보이지 않습니다.** 걸린 요청이 언제나 하나이고 줄의 바이트도 같기 때문입니다. 시험은 device.safe 줄과 그 자리를 봅니다.
6. **tests-3 뒤에도 남는 것.** "큐가 마를 때까지 비움" 변이는 사건만으로는 SILENT 시험에서 잡히지 않습니다. 이 변이는 `link::waiting` 단위 시험이 속도와 상관없이 잡습니다. 시험 문서에 그렇게 적었습니다.

## 돌린 명령과 결과
모두 D:\hbstudio-wt\n3에서 `.\ops\env.ps1`과 같은 호출로 돌렸습니다.
- `.\tools\cargo.ps1 fmt --all`: 통과.
  - `--all`이라 다른 크레이트도 포맷합니다. 다른 에이전트의 hbs_rpc, hbs_sim, hbs_simhost 파일이 바뀌었는지는 구분하지 못했습니다.
- `.\tools\cargo.ps1 clippy -p hbs_cli --all-targets --all-features --locked '--' -D warnings`: 경고 없이 통과.
- `.\tools\cargo.ps1 build -p hbs_testkit -p hbs_simhost -p hbs_cli --bins --locked`: 통과.
- `.\tools\cargo.ps1 test -p hbs_cli --all-features --locked`: lib 40, bin 1, 통합 69 모두 통과.
- 새 프로세스 시험과 `a_peer_that_ends_after_the_greeting...`를 5회 거듭 돌림: 모두 통과.
- 변이 M1~M6을 넣은 두 차례 실행: 각 변이마다 위에 적은 시험이 실패.

## 확인하지 못한 것
- 핵심 gate(scans 단계 포함)는 돌리지 않았습니다. 새 문자열에 wire-keys나 wire-fields 목록의 키 꼴이 없는지는 손으로만 봤습니다.
- honesty-2의 실제 경합(reap 워커가 쓰는 쪽을 먼저 닫음)은 프로세스로 재현하지 않았습니다. 결정적 단위 시험만 있습니다.
- 끝 이유가 한도 안에 오지 않는 `deadline` 경로는 실제 프로세스에서 관찰하지 않았습니다.
- burst의 stderr 버림 보장은 Windows 파이프 버퍼가 burst(512 KiB)보다 훨씬 작다는 전제에 기댑니다. 버퍼 크기는 재지 않았습니다.

## 주도 세션에 요청 (계약 문서는 범위 밖)
1. **hbs_cli.md 6.5, 11.2(initialize 행)와 hbs_record.md 5.4**: `Closed` 거절에서는 끝 이유를 종료 신호로 `sim_reply`까지 기다리고, 그 안에 없으면 `deadline`으로 쓴다는 문장. 지금 문서는 `Connection::end_reason()`을 가리킵니다.
2. **hbs_cli.md 8.5 표**: 위 안전화 메시지 네 행.
3. **6.1 둘째 글머리(18절 14와 함께)**: abort의 device.safe 결과를 stderr에 보이는 규칙. 채널 줄을 답 없음과 보내지 않음에도 쓰는지 정해 주십시오(위 2번 결정).
4. **11.2 device.safe 행**: "채널마다 정확히 한 번. 같은 끝점·채널이 둘이면 알아듣지 못함(받은 원문)"을 더하기.

UNIT 명령줄 status=done

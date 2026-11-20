# S1-15 보고
- rev: 14 | package: S1-15 | status: done
- branch: pkg/S1-15 | commit: 30eb8a821141261079c0a552011178f7c9688da3 | gate: PASS

수정 회차다(`fix.md`, reviewed_commit 042f23a). 이전 커밋 위에 커밋 하나를 더했다.

`D:\hbstudio-wt\coord\packages\S1-15\report.md`에 쓰려 했으나 도구가 막았다("Subagents should return findings as text"). brief의 "보고"절대로 같은 내용을 이 메시지에 넣는다. 주도 세션이 report.md로 옮겨 주기 바란다.

## 변경 요약

결함마다 한 일:

- **F1 고침.** `crates/hbs_cli/src/link.rs`.
  - 코드 상수 `EVENTS_AT_ONCE = 4 × EVENT_CAPACITY`(64). 한 번에 말하는 사건 수의 상한이다.
  - `drain`은 많아야 한 묶음을 말하고, 다 말했는지(`Idle`) 끊겼는지(`Cut`)를 돌려준다.
  - `Waiting::poll`은 한 묶음을 말한 뒤 응답을 본다. 응답이 없고 묶음이 끊겼으면 자기 스레드를 깨운다(`wake_by_ref`). 그래서 `wait_until`이 한도를 보고 곧바로 다시 poll한다. 와 있는 응답(긴급 칸의 `device.safe` 포함)은 한 묶음 안에 받고, 응답이 없으면 `sim_reply`에 `{kind: deadline}`으로 끝난다.
  - `finish`도 한 묶음만 말한다. 닫힌 큐는 한 묶음에 다 든다(설계 결정 1).
  - 시험은 둘이다.
    - 단위 시험 넷(`link::waiting`): 끝없는 가짜 사건 흐름으로 본다. 실제 시간을 쓰지 않는다.
    - 프로세스 시험 둘(`peer::tests`): 쉬지 않고 stdout과 stderr에 쓰는 상대를 `supervise` 아래 둔다. 하나는 답하고 하나는 답하지 않는다.
  - 변이 확인: 상한을 `usize::MAX`로 바꾸면(옛 동작) 프로세스 시험 둘 다 감독기의 case 한도(120 s)에서 실패했다. 되돌렸다.
- **F2 고침.**
  - `results::the_header_holds_the_inputs_as_given_the_version_received_and_the_run_names`: 프로세스 없이 `run`을 부른다. 경로에 `.` 조각을 넣고 `tool_version`을 `"9.8.7-test"`로 준다. 머리를 가리지 않고 본다.
    - `inputs[].path`: 테스트와 프로필은 준 글 그대로, 모델은 `<프로필의 폴더>\board_a.sim.toml`, 타입은 설치 배치의 경로.
    - `tool`은 `{hbs, 9.8.7-test}`.
    - `run`은 `00000001`. `started_utc`는 `YYYYMMDDThhmmssZ` 꼴이고 각 자리가 있을 수 있는 값이다. 폴더 이름은 `<started_utc>-<run>`이다.
  - `scenarios::real`의 `run_scenario`가 이제 테스트 파일과 프로필을 작업 폴더에 대한 상대 경로로 준다(`프로젝트 폴더\.\tests\…`). `assert_scenario`가 같은 머리 검사를 한다. 판은 `env!("CARGO_PKG_VERSION")`이다. real 일곱과 재생 상대 일곱의 시나리오가 모두 이 검사를 지난다.
  - 변이 확인: 경로 정규화, 절대 경로로 바꿈, 빌드의 판을 씀 셋 다 실패했다.
- **F3 고침.** 재생 상대로 만들 수 있는 것은 재생 상대로 했다. 재생 상대가 못 만드는 것(stderr, 메시지 홍수, 끝나지 않는 상대)은 이 크레이트의 단위 시험 실행 파일 안의 시험 상대로 했다(설계 결정 5).
  - `initialize` 한도: `scenarios::peer::a_greeting_that_does_not_come_within_the_limit_is_launch_failed_and_nothing_follows`. 기록은 `launch_failed {kind: deadline}`과 꼬리다. 8.5절 줄이 있다. 일지에는 `initialize` 하나뿐이다. 변이(`handshake_failed`로 바꿈)가 실패했다.
  - `Closed` 뒤 거절의 끝 이유 낱말: `…a_peer_that_ends_after_the_greeting_is_open_failed_and_ending_says_the_connection_is_lost`.
    - 상대가 인사 뒤 끝난다. 기록은 `open_failed`이고, 자세한 것은 연결의 실제 끝 이유다(`stdout_closed`이거나 `pipe_write_failed`).
    - 그 뒤 `shutdown`이 쓰기 전에 거절된다. 그 줄의 `<까닭>`이 `open_failed` 줄과 같다.
    - 변이(`refused`가 늘 `transport`)가 실패했다.
  - stderr를 그대로 옮김, `Message`/`Fault`/`Dropped`/`StderrDropped`의 줄: `peer::tests::what_a_simulator_writes_besides_its_replies_is_on_the_error_stream`.
    - 상대가 시작할 때 stderr에 `peer stderr \x00\xff\r\n`을 쓴다. 입력이 끝나면 큐를 넘치게 쓴다: 메시지 128, 형식 위반 128, stderr 128×4096바이트.
    - 표지 바이트가 한 조각 그대로 있다. 메시지 줄, 읽지 못한 줄, 버림 줄, stderr 버림 줄이 있다.
    - 메시지는 말한 수와 버린 수의 합이 128이다. stderr 바이트는 옮긴 수와 버린 수의 합이 524288이다.
  - `device.close`·`shutdown`의 오류 답과 알아듣지 못한 답: `…the_replies_to_the_requests_that_end_the_session_are_said_and_change_nothing`. 줄 둘이 있다. 기록은 `pass` 기준 기록 그대로이고 종료 0이다. 오류 답 뒤에도 `shutdown`이 간다.
  - 끝내는 요청의 한도: `…a_request_that_ends_the_session_and_gets_no_reply_is_said_and_nothing_follows`. `device.close`에서 상대가 멈춘다. 8.5절 줄이 있고 기록은 그대로다. `shutdown`은 보내지 않는다.
  - `sim_not_exited`의 기록: `session::tests::a_simulator_that_does_not_exit_is_sim_not_exited_and_is_left_running`.
    - 입력이 끝나도 나가지 않는 상대로 `Host::finish`를 부른다.
    - 기록을 받을 때는 `fault sim_not_exited`(자세한 것과 시각 없음)이 있고, 기록이 닫혔을 때는 아무것도 없다. 8.5절 줄은 한 번 있다.
  - 만들 수 없는 것: `Reaped::Failed`. `hbs_rpc`의 `wait`을 시험에서 실패시킬 길이 없다. 그 글(`sim_reap_failed`)과 자세한 것 `{kind: reap}`은 단위 시험으로만 본다.
- **F4 고침.**
  - `text::closing_lost`를 더했다: `hbs: 시뮬레이터를 끝내는 중에 연결을 잃었다: <까닭>`. 8.5절 표 시험에 행을 더했다.
  - `Host::replied`는 끝내는 요청이 쓰기 전에 거절되거나 답 전에 연결이 끝나면 이 줄을 쓴다. `fault` 줄을 쓰지 않는다. 기록은 바꾸지 않고, 종료 코드는 기록의 fold다.
  - 저장·엔진 오류 뒤 안전화의 `device.safe`도 같은 `replied`를 쓴다. 그래서 같은 줄을 쓴다(계약과 다른 점 1).
- **F5 고침.** `session.rs`의 `end_early`. 고장 줄을 저장하지 못했을 때 동작이 둘로 나뉜다.
  - `close`가 거짓(인사 실패, `initialize` 한도)이면 `give_up`이다. 요청 없이 stdin을 닫고 기다린 뒤 저장 오류와 미완 줄을 쓴다.
  - `close`가 참(`open_failed`)이면 `abort`다.
  - `abort`는 이제 안전화(`device.safe`, 닫기, `shutdown`)를 한 뒤 `give_up`을 부른다.
  - 시험 둘: `…a_greeting_with_another_digest_whose_fault_cannot_be_stored_sends_nothing_after`, `…a_greeting_that_does_not_come_and_whose_fault_cannot_be_stored_sends_nothing_after`.
    - 오류 흐름이 고장 줄을 받는 순간 `run.jsonl`에 배타 잠금을 건다(설계 결정 8). 그러면 저장이 실패한다.
    - 결과는 `Err(Store(Write))`이고 종료 4다. 저장 오류 줄과 미완 줄이 있다. 기록은 머리뿐이다. 일지에는 `initialize` 하나뿐이다.
    - 변이(늘 `abort`)에서 인사 실패 쪽 시험이 실패했다. 한도 쪽은 결정 1의 검사가 따로 막는다.
- **F6.** 이 보고다. 파일 쓰기가 막혀 이 메시지에만 있다.
- **결정 1(답이 없는 요청 뒤).**
  - `Link`가 `stalled`를 가진다. 요청 하나가 `sim_reply` 안에 답을 받지 못하면 참이 된다.
  - `close_all`과 `abort`는 `stalled`이면 요청을 보내지 않는다.
  - 시험 `…an_open_that_gets_no_reply_is_open_failed_and_nothing_follows`: 기록은 `open_failed {deadline}`이다. 일지에는 `initialize`와 `device.open`뿐이다. 상대가 멈춘 동안 읽은 줄도 일지에 남으므로 보냈다면 보인다.
  - 변이 둘(`close_all`의 검사 지움, `stalled`를 세우지 않음)이 이 시험에서 실패했다.
- 결정 2는 F4다. 결정 3, 4, 5는 바꾼 것이 없다.

파일(`D:\hbstudio-wt\n1\crates\hbs_cli\`):

- `src/link.rs`: F1, 결정 1. 단위 시험 모듈 `waiting`을 더했다.
- `src/session.rs`: F4, F5, 결정 1. 단위 시험 모듈 `tests`를 더했다.
- `src/text.rs`: `closing_lost`와 그 시험 행.
- `src/peer.rs`(새 파일, `#[cfg(test)]`): 단위 시험 실행 파일 안의 시험 상대와 그 프로세스 시험. `src/lib.rs`에 `#[cfg(test)] mod peer;`를 더했다.
- `tests/scenarios/peer.rs`: 재생 상대 시험 일곱을 더했다. 도우미 `session`, `run_pass_with`를 더했다.
- `tests/scenarios/real.rs`: 상대 경로와 가리지 않은 머리를 본다.
- `tests/results/mod.rs`: 머리 시험.
- `tests/support/mod.rs`: `assert_run_names`, `input_paths`, `text_of`.

## 수용 기준별 근거

1. 16절의 항목은 이전 보고와 같은 시험이 닫는다. 더한 것은 다음과 같다.
   - 13절 12와 6.3절의 머리: F2의 시험.
   - 5절과 6.4절의 굶기지 않음: F1의 시험.
   - 6.6절의 끝내기: F3, F4, F5와 결정 1의 시험.
   - 속성 시험은 이 크레이트에 없다.
2. `hbs_cli`에 `NotInThisStage`가 없다(gate scans: 0번).
3. 핵심 gate PASS(아래). 범위의 `hbs_simhost`, `hbs_run_store`, `hbs_wire` 시험도 돌았다.
4. 메시지 표는 이 base에서 썼다. `tests/link/`는 바꾸지 않았다. `tests/scenarios/`의 기대 줄로 실제 stdout을 견준다.
5. 16절의 항목은 이전과 같다.
   - 유니코드가 아닌 인자: `args`, `binary`.
   - `Output`: `results`.
   - 실제 끝 이유: `sim_lost`의 `stdout_closed`와 멈춤 시험의 `deadline`. 더해 인사 뒤 끝난 상대의 실제 이유.
   - `<까닭>` 표: `why`.
   - 채널 하나: `link`와 `scenarios::peer`.
6. 빈 `detail.text`는 `not_understood`다(`link::tests`). 호스트가 짓는 글은 비지 않는다.
7. `exchange`는 요청 하나를 쓰고 그 답이나 한도까지 기다린다. 한도가 지나면 그 연결에 더 쓰지 않는다(결정 1). 사건이 쏟아져도 응답을 받는다(F1).
8. 시나리오 실행은 `scenarios::real`과 `scenarios::peer`다. 실제 장비, 포트, 바깥 네트워크를 열지 않는다. 시험 상대는 이 시험 실행 파일 자신이고 파이프만 쓴다. 실장비와 무장의 스위치는 없다.
9. `scenarios::real::assert_digests`가 `runs.txt`의 값과 그것이 가리키는 글을 본다(바뀌지 않았다).
10. 별도 검토는 끝났다(`review.md`). 수정 회차 뒤 재검토는 없다(ADR 0026).

## 설계 결정과 이유

이전 보고의 결정 1~13은 그대로다. 이번에 더한 것:

1. **`EVENTS_AT_ONCE = 4 × EVENT_CAPACITY`.**
   - `hbs_rpc` 계약 20에 따르면 아무도 더 쓰지 않는 받는 큐에는 사건이 많아야 `EVENT_CAPACITY + 1`개 있다. 각각 앞에 버림 알림이 둘까지 붙고, 끝에 알림 둘과 마지막 사건이 온다. 그래서 `3 × (EVENT_CAPACITY + 1) + 3`(54)개를 넘지 않는다. 이 부등식은 컴파일 때 `const` 단언으로 본다.
   - 그래서 시뮬레이터가 나간 뒤(`Exited`면 IO worker까지 거둔 뒤다) 한 묶음이 남은 것을 다 말한다. 쉬지 않고 쓰는 시뮬레이터라도 호스트를 한 묶음 넘게 붙잡지 못한다.
   - burst 시험의 정확한 합이 이 성질을 본다. 묶음이 작으면 버림 알림이 덜 나와 합이 맞지 않는다.
2. **묶음이 끊기면 스스로 깨운다.** 사건 흐름은 Ready를 준 동안 waker를 등록하지 않는다. 깨우지 않으면 `wait_until`은 한도 끝까지 잔다. 그동안 받는 큐가 차서 손실 허용 항목과 stderr가 버려진다. 시험 `a_batch_cut_short_wakes_its_thread_and_a_dry_stream_does_not`이 waker로 이것을 본다.
3. **`Waiting`과 `drain`을 제네릭으로 했다**(`R: Future + Unpin`, `E: Stream<Item = Event> + Unpin`). 가짜 흐름으로 결정적인 단위 시험을 하려는 것이다. 제품에서는 `PendingResponse`와 `Events`만 쓴다.
4. **`stalled`를 `Link`에 두고 검사는 세션에 두었다.** 쓰는 곳 하나(`exchange`)가 한도를 안다. 보내지 않을지는 끝내기의 단계(`close_all`, `abort`)가 정한다. `exchange` 안에서 거절하면 호출자가 그 거절을 다른 이유로 말하게 된다. panic 길을 두지도 않았다.
5. **단위 시험 실행 파일 안의 시험 상대(`src/peer.rs`, `#[cfg(test)]`).**
   - 재생 상대(`hbs-peer.exe`)는 줄마다 답할 뿐이다. stderr를 쓰지 못하고, 쉬지 않고 쓰지 못하고, 입력이 끝나면 언제나 나간다. 그런데 `hbs_testkit`은 범위 밖이다.
   - 그래서 `hbs_rpc`의 시험 상대(`support::peer::entry`)와 같은 방식을 썼다. 이 실행 파일의 시험 `peer::entry`가 모드 인자를 받았을 때만 상대가 되고, 보통 실행에서는 곧바로 돌아온다.
   - 모드는 libtest `--skip`의 값으로 준다. 어떤 시험 이름과도 맞지 않는다. 환경 변수를 읽지 않는다.
   - 띄우기는 `Link::launch`(빈 환경, `Cooperative`)를 거친다. 모든 프로세스 시험은 `supervise` 아래다.
   - 끝나지 않는 상대(`linger`)는 감독기가 worker의 Job과 함께 끝낸다.
6. **느린 오류 흐름(`Slow`).**
   - 옛 동작은 받는 큐가 비는 순간에만 돌아온다. 그래서 호스트가 상대보다 빠르면 옛 동작도 시험을 지난다.
   - 시험의 오류 흐름은 쓸 때마다 16 KiB의 다이제스트를 계산한다. sleep이 아니라 일이고, 콘솔만큼 느린 출력을 흉내 낸다. 상대는 그보다 훨씬 빨리 쓰므로 큐가 비지 않는다.
   - 확인: 옛 동작에서 두 시험이 120 s에 실패했다. 이 실패는 속도 차이에 기댄다. 결정적인 확인은 단위 시험(결정 3)이 한다.
7. **전송 줄은 대화록에서 가져온다.** gate의 wire 훑기(설계 11장 규칙 5)는 `hbs_wire` 밖의 문자열 안 JSON 키를 거부한다. 그래서 다음처럼 지었다.
   - 상대가 보내는 메시지는 `pass`의 첫 요청 줄이다(손실 허용 `Message`로 분류된다).
   - 빈 결과 답은 `pass`의 마지막 답에서 id만 바꾼 것이다.
   - 끝내는 요청의 오류 답은 `variants.lines`의 `unsupported … no member select` 줄이다.
   - 알아듣지 못한 답은 `shutdown` 답의 `{}`를 `[]`로 바꾼 것이다.
8. **저장 실패를 일으키는 법(`LockOn`).**
   - 오류 흐름이 고장 줄의 머리글을 받는 순간 `run.jsonl`을 열어 `File::lock`(Windows `LockFileEx`, 배타)을 건다.
   - 저장소의 다음 `write_all`이 os error 33으로 실패한다. 고장 줄은 그 줄을 쓰기 직전에 말해지므로 정확히 그 줄이 실패한다.
9. **real 시나리오의 경로를 상대 경로로 바꿨다.** 절대 경로만 주면 "절대 경로로 바꿈" 변이를 잡지 못한다. `.` 조각은 정규화 변이를 잡는다. 진단 줄의 `<경로>`도 같은 글이 되어 기대 줄과 맞는다.
10. **F4의 줄을 `abort`의 `device.safe`에도 쓴다.** 그 요청도 저장·엔진 오류 뒤의 끝내기이고 기록에 들지 않는다. 그런데 `port_lost` 줄은 기록에 없는 고장을 말한다. F4와 같은 문제다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S1-15\scope.txt base=09904b8d3af62a85496d88fb3e224c6c48da6f89; 26 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 26 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 195 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 690 files outside legacy/ (690 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_simhost, hbs_run_store, hbs_wire]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 382 file(s) from 26 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.62s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 65 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.42s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.34s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.14s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 85 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

(34: `hbs_cli` 단위 시험, 1: `hbs` 실행 파일, 65: `hbs_cli` 통합 시험, 29/27/85: `hbs_simhost`, `hbs_run_store`, `hbs_wire`.) gate는 커밋 전 작업 트리에서 돌렸고, 통과한 트리를 그대로 커밋했다. 작업 트리는 깨끗하다. 전체 로그는 `D:\hbstudio-wt\n1\target\gate-s1-15-fix.log`다.

## 계약과 다른 점, 남은 것

이전 보고의 "계약과 다른 점" 1~13은 그대로다. 다만 3은 F4로 바뀌었다. 더한 것:

1. **8.5절에 없는 행(F4).** `hbs: 시뮬레이터를 끝내는 중에 연결을 잃었다: <까닭>`. 끝내는 요청(`device.close`, `shutdown`)이 쓰기 전에 거절되거나 답 전에 연결이 끝났을 때 쓴다. 저장·엔진 오류 뒤 안전화의 `device.safe`도 같은 경우에 이 줄을 쓴다(설계 결정 10). 문서 꾸러미가 적을 행이다.
2. **결정 1을 `abort`에도 적용했다.** 한도 안에 답이 없는 요청이 있었으면 안전화의 `device.safe`도 보내지 않는다. 6.1절의 "할 수 있는 만큼"으로 읽었다.
3. **나가지 않는 시뮬레이터의 남은 사건.** 끝에서 한 묶음까지만 말한다. `StillRunning`이나 `Failed`인데 계속 쓰는 시뮬레이터면 그 뒤의 사건은 말하지 않는다. 그 사건은 흐름과 함께 놓이고 `hbs_rpc`의 누적 계수에만 남는다. 호스트는 그 계수를 읽지 않는다. "말하지 않은 사건이 남았다"는 줄은 8.5절에 없어 쓰지 않았다. 필요하면 계약이 정할 일이다.
4. **stderr 홍수가 메시지를 굶긴다(관찰).** `hbs_rpc` 받는 큐의 규칙상 stderr는 15칸까지, 손실 허용 항목은 여유 8칸이 있을 때만 든다. 그래서 stderr가 쉬지 않고 오면 메시지는 모두 버려지고 버림 줄로만 보인다. `hbs_rpc` 계약대로이고 응답과 한도에는 영향이 없다.
5. **연결 끝 이유의 경합(위험).** 상대가 나간 직후에 호스트가 요청을 쓰면 연결의 첫 끝 이유가 `stdout_closed`일 수도, `pipe_write_failed`일 수도 있다. 이번 시험(인사 뒤 끝나는 상대)은 둘 다 받는다. 그런데 기존 `scenarios::peer::sim_lost`는 기준 기록대로 `stdout_closed`만 받는다. 지금까지는 늘 통과했다(상대가 아직 살아 있을 때 쓰기가 파이프에 들어간다). 드물게 흔들릴 수 있다.
6. **만들 수 없는 것.** `Reaped::Failed`의 기록(`{kind: reap}`)은 동작 시험이 없다.
7. **문서 갱신 거리(S1-D3).**
   - 이전 보고의 13.
   - 17절 시험 목록에 더할 것: `src/peer.rs`(시험 상대와 그 프로세스 시험), `session::tests`, `link::waiting`, 그리고 `scenarios::peer`와 `results`의 새 시험.
   - 위 1의 8.5절 행.
   - 18절 12(빈 환경)는 이제 확인되었다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 이 보고를 `D:\hbstudio-wt\coord\packages\S1-15\report.md`로 옮겨 주기 바란다. 이 에이전트의 보고 파일 쓰기가 도구에 막혔다.
2. "계약과 다른 점" 1(F4 줄을 `abort`의 `device.safe`에도 씀)과 2(결정 1을 `abort`에도 적용)를 확인해 주기 바란다.
3. 시험 상대를 단위 시험 실행 파일 안에 둔 방식(설계 결정 5)을 확인해 주기 바란다. 받지 않는다면 다른 길이 있다. `hbs_testkit`의 재생 상대에 지시(쉬지 않고 쓰기, stderr 쓰기, 입력 끝 뒤 남기)를 더하는 꾸러미가 오면 이 시험들을 그쪽으로 옮길 수 있다.
4. "남은 것" 3(나가지 않는 시뮬레이터의 남은 사건)과 5(`sim_lost`의 끝 이유 경합)를 계약이나 시험이 다룰지 정해 주기 바란다.
5. 7의 문서 갱신을 S1-D3에 넣어 주기 바란다.

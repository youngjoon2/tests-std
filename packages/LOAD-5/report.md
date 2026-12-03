# LOAD-5 보고
- rev: 24 | package: LOAD-5 | status: done
- branch: pkg/LOAD-5 | commit: 87aed1e0f218c34f7fb8434fda84c2a191886d85 | gate: PASS

## 변경 요약
목록의 시험 아홉의 원인은 모두 시험이 실시간에 기댄 것이었다. 제품의 동작과 기한·상수(호출 기한 5 s, 재시작 기한 5 s, 심장박동 3 s, `HostLimits::PRODUCT`), 계약 표면, 끝 코드 표는 바꾸지 않았다. 제품 코드에서 바뀐 것은 시험이 링크를 받는 자리 하나다(아래 5).

1. **`peer::tests::what_a_simulator_writes_…`: 읽는 스레드의 차례가 원인.**
   - 관찰: `said.messages > 0`이 떨어졌다. 말한 것은 "stderr 491520 B 버림"과 "메시지 128·형식 위반 130 버림"뿐이었다.
   - 원인: stdout과 stderr를 읽는 두 스레드가 경쟁해, stderr가 손실 칸 8을 먼저 채웠다.
   - 고침: 상대 `burst`는 시작하자마자 stdout 몫을 쓰고, 입력이 끝난 뒤 stderr 몫을 쓴다. 시험은 `poll_idle`로 첫 메시지를 말할 때까지만 사건을 받은 뒤 `finish`를 부른다.
   - 결과: 메시지가 stderr보다 먼저 큐에 드는 것이 사건으로 정해진다. 합계 단언은 그대로다.
2. **`bench::rehearsal`: 실제로 흔들린 것은 `a_stalled_peer_…`, `a_lost_heartbeat_…` 둘이다(`a_refused_…`는 옛 코드에서도 227/227 통과).**
   - 첫 원인(`ended before test position`): 상대 프로세스의 시작이 늦어, 계획 저장 기한 1000 ms를 넘었다.
     - 고침: testkit에 머리 지시 `! ready`를 새로 두었다. 상대는 섬기기 직전에 일지에 `# ready`를 적고 `sync_all`로 흘린다. 시험은 G5 대본에 이 지시를 끼워 쓰고, 연습을 시작하기 전에 이 줄을 `wait_for_journal_line`으로 기다린다.
     - 대본의 기한 값은 그대로이고, 일지를 견줄 때 `#` 줄은 빠진다.
   - 둘째 원인(고친 뒤의 부하에서 드러남): `end_adapter`가 늦으면 엔진이 `ended_late`(기록 판 5)를 적는다. 시험의 기록 머리가 판 1이라 fold가 그 줄을 `Misplaced`로 거부했다.
     - 고침: 머리를 `hbs_record::RECORD_VERSION`으로 바꿨다. 보는 끝 상태는 두 길에서 같다.
     - 근거: 실패한 기록의 머리만 판 5로 바꾸면 `hbs export`가 fold를 통과한다.
3. **`failed_bench_check_expires_…`, `a_competing_connect_…`: 연결의 `ID?`가 데모 팩의 200 ms를 넘었다(`absolute exchange deadline`).**
   - 고침: `patient_driver`를 쓴다.
   - `debug_faults`의 공통 함수는 데모 드라이버를 쓰는 모든 사례를 patient로 바꿨다. 200 ms 자체를 보는 사례는 없다.
   - 레지스트리는 `peer.is_some()`일 때 `PATIENT_REGISTRY`를 쓴다.
4. **`malformed_protection_…`: `example.protected` 팩의 1 s를 넘었다(`received_hex=44`).**
   - 고침: `device_read_fault`는 온전한 틀(LF로 끝남)의 사례에서만 복사본의 `reply_timeout`을 30 s로 올린다(`patient_protected`).
   - 잘린 답(`-short`) 사례는 1 s 그대로 두었다. 30 s로 두면 엔진의 무장 호출 기한(`sent`+5 s)이 드라이버의 답(드라이버가 받은 때+5 s)보다 먼저 와 `arming_deadline` 길로 바뀐다.
5. **`a_wrong_safety_readback_…`: 재시작이 띄우는 드라이버 프로세스의 시작이 사다리의 5 s를 넘었다(`safe_unconfirmed`).**
   - 고침: 무장 뒤, 닫기 전에 설치의 `hbs-driver-std.exe`의 이름을 바꿔 옆으로 옮긴다. Windows는 실행 중인 파일의 이름 바꾸기를 허락하고, 돌고 있는 드라이버는 그대로 돈다.
   - 결과: 재시작은 띄우기에서 곧 `restart_failed`가 된다. 시험은 `later_connections() == 0`도 본다(전에는 1).
6. **`scenarios::peer::an_open_that_gets_no_reply_…`: `SHORT` 2 s 하나가 띄우기·인사·열기를 모두 묶었다(`launch_failed`).**
   - 고침(제품의 시험 자리): `session::run`은 이제 `run_paced(…, |_| {})`를 부른다. `run_paced`는 인사가 답받은 뒤 링크를 받은 함수에 넘긴다.
   - 새 단위 시험 `session::aborted::an_open_that_gets_no_reply_is_open_failed_and_nothing_follows`: 띄우기와 인사는 30 s 아래, 열기는 0 한도(`limit_replies`) 아래에서 돈다. 같은 이름의 통합 시험은 지웠다.
7. **문서**
   - `hbs_testkit.md`: 2절 표면, 12.2·12.3절, 수용 기준.
   - `hbs_cli.md`: 「꾸러미 LOAD-5」를 새로 쓰고, LOAD·LOAD-2·LOAD-4N 절에 「뒤에 바뀜」을 달았다.

## 수용 기준별 근거
부하는 J122대로 걸었다: 시험 트리와 burner를 모두 Idle 우선순위로, burner는 8개, 묶음 둘을 세 줄씩 함께, 한 번 10분 이하.

- **옛 코드(떨어진 수/돌린 수)**
  - `what_a_simulator` 3/227
  - `a_lost_heartbeat` 4/227
  - `a_stalled_peer` 1/227
  - `failed_bench_check_expires` 1/39
  - `a_competing_connect` 1/39
  - `an_open_…`(통합) 1/39
  - `a_wrong_safety` 0/39
  - `malformed_protection` 0/39
  - 마지막 둘은 부하로 재현하지 못했다. 원인은 J165 로그의 원문과 아래 기제로 갈랐다.
- **새 코드 1회**
  - `a_lost_heartbeat` 2/201(둘째 원인 `Misplaced`). 이것을 보고 머리 판을 고쳤다.
  - 나머지는 0(단위 201번씩, 통합 35번씩).
- **새 코드 2회(머리 판 고친 뒤)**
  - 0(단위 190번씩).
  - `debug_faults`·`protection`의 모든 시험과 나머지 둘도 30번씩 돌려 0.
- **기제(일시 계측, 커밋하지 않음)**: 루프백 상대가 답마다 1.5 s 늦고, 재생 상대가 시작에서 1.5 s 늦게 했다.
  - 새 코드: 연습 시험 넷과 competing·expires·out_of_range 셋이 모두 통과했다.
  - 고침을 되돌린 코드: 연습 둘이 `ended before test position`으로, 나머지 셋이 `absolute exchange deadline; received_hex=`로 떨어졌다.
- **변이(되돌리면 실패, 셋 다 확인)**
  - 상대가 stdout을 입력의 끝에서 쓰게 하면, `what_a_simulator`가 "the first message of the burst: Elapsed"로 떨어진다.
  - 드라이버를 옮기지 않으면 `later_connections` 1≠0으로 떨어진다.
  - `run_paced`가 링크를 넘기지 않으면 `assert!(greeted)`로 떨어진다.
- **testkit 새 시험** `ready_is_journaled_after_the_grip_and_before_the_first_input_line`과 대본 오류 셋.
  - 잡는 변이: 첫 입력 뒤에 적음, grip 앞에 적음, 흘리지 않음, 아예 없음.
- **핵심 gate**: PASS(`hbs_cli` 단위 202, 통합 508, `hbs_testkit` 64 등).

## 설계 결정과 이유
- **patient의 범위**: 데모 드라이버를 쓰는 `debug_faults` 사례 전부와, 보호 팩의 온전한 틀 사례만이다. 잘린 답 사례는 기한이 그 사례의 뜻이고, 30 s로 두면 엔진 쪽 기한과 경주하게 된다.
- **재시작**: 드라이버 프로세스를 띄우지 않게 하는 것만이 5 s(제품 상수) 경계를 없앤다. 표준 드라이버는 핀으로 묶이지 않아 이름 바꾸기가 가능하다.
- **`run_paced`**: `hbs_cli`에는 기능 플래그가 없고 `HostLimits`는 계약이라, 크레이트 안의 함수 인자로 시험 자리를 냈다. `engine_with`와 같은 꼴이다.
- **말한 줄의 숫자**: 새 단위 시험이 보는 줄은 "30000 ms 안에 답이 없다"다. 줄은 호스트의 한도(30 s)를 이름하고, 실제로 기다린 것은 0 한도다.
- **`! ready`를 새 지시로 둔 까닭**: 루프백 포트를 쥐는 `! grip port`로 준비를 알릴 수도 있었다. 그러나 이 지시서는 TCP를 허락하지 않아 쓰지 않았다.

## gate 출력
```
[gate] Compiled sources: 1558 file(s) from 28 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 574 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
- 첫 gate는 `FAIL [layers]`였다: `session.rs`의 시험이 `hbs_record::fixtures::fault_event`를 import했다.
- `FaultEvent`를 직접 쓰도록 고친 뒤 PASS였다.

## 계약과 다른 점, 남은 것
- **계약 47 표면에 더함**: `DIRECTIVE_READY`, `JOURNAL_READY`, 지시 `! ready`.
- **통합 시험 하나를 단위 시험으로 옮김**: `scenarios::peer::an_open_that_gets_no_reply_…`.
- **남은 실시간 경계**
  - 시작을 마친 연습 상대가 요청 하나에 1000 ms 안에 답하는 것.
  - 보호 팩 잘린 답 사례에서, 그 앞의 교환이 1 s 안에 끝나는 것.
  - 그 밖은 제품 상수다.
- **같은 꼴로 남았지만 목록에 없어 고치지 않은 것**
  - `safety.rs`의 `heartbeat_loss_after_an_unconfirmed_energized_run_…`: 재시작 프로세스의 시작이 걸린다. 같은 이름 바꾸기로 고칠 수 있다.
  - `scenarios::peer`의 다른 `SHORT` 사례(`a_request_that_ends_the_session_and_gets_no_reply…` 등): 인사와 앞 요청이 2 s 안에 끝나야 한다. `run_paced` 같은 자리가 더 필요하다.
  - `bench_run`의 다른 `case.driver()` 사용자: 200 ms.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. 계약 47 표면의 더함(`! ready`)과, 통합 시험을 단위 시험으로 옮긴 것을 받아 달라.
2. 위 「같은 꼴로 남은 것」을 다룰 후속 꾸러미를 정해 달라.
3. 범위 밖 문서를 고쳐 달라: `docs/architecture/code-map/io.md`(hbs_testkit의 `! ready`), `code-map/app.md`나 `pure.md`의 `hbs_cli` `session::run_paced` 항목, `handover.md`.

REPORT LOAD-5 87aed1e0f218c34f7fb8434fda84c2a191886d85 gate=PASS

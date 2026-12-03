# LOAD-6 보고
- rev: 24 | package: LOAD-6 | status: done
- branch: pkg/LOAD-6 | commit: fe6ae5e078706c4044d4de53feb9bbd3958c0d0e | gate: PASS

## 변경 요약
원인은 모두 시험이 실시간에 기댄 것이었다. 제품의 동작, 기한, 상수(호출 기한 5 s, 재시작 기한 5 s, `HostLimits::PRODUCT`), 계약 표면, 끝 코드 표는 그대로다. 제품 코드에서 바뀐 것은 시험이 링크를 받는 자리를 넓힌 것 하나다(아래 1).

1. **시뮬레이터 세션의 멈춤(`scenarios::peer`의 `SHORT`/3 s 사례): `Host::pace`.**
   - 원인: 한도 하나(2 s, 3 s)가 세 가지를 함께 묶었다: 띄우기(링크의 연결 대기), 인사, 멈춤 앞의 모든 요청.
     - 상대 프로세스의 시작이 늦으면 `launch_failed`가 되었다.
     - 띄우기가 한도를 넘으면 인사도 쓰이지 않았다.
   - 고침: `session::Host`에 `pace: &mut dyn FnMut(&mut Link)`를 두었다.
     - 호출 자리: `Host::settled`와 `Drive::wait`. 호스트가 쓴 요청의 답을 기다리기 시작할 때마다 부른다.
     - 제품은 `session::unpaced`(아무것도 하지 않음)를 넘긴다.
     - LOAD-5의 `session::run_paced`는 지웠다. `run.rs`의 `run_target`은 한도와 pace를 함께 받는다(`Waits`).
     - 시험 빌드에만 있는 `run::run_paced`는 `hbs run` 전체를 pace와 함께 돌린다.
   - 새 단위 시험 `session::stall_tests`(`src/fixtures/stall_tests.rs`)로 통합 시험 넷을 옮겼다:
     - 인사가 오지 않음
     - 인사가 오지 않고 그 결함을 저장하지 못함
     - `device.close`에 답이 없음(37번째 답)
     - `sim_lost`의 붙잡힌 읽기(7번째 답, 원래는 3 s)
   - 이 시험의 구성:
     - 한도는 30 s이고, 멈출 n번째 답만 0을 받는다.
     - 보는 것: 기록의 줄, 결과 줄, 말한 줄, 상대의 인자와 일지, 기다린 답의 수.
   - `session::aborted::an_open_…`은 pace로 둘째 답(열기)을 0으로 한다.
2. **`heartbeat_loss_after_an_unconfirmed_energized_run_…`**
   - 고침: LOAD-5와 같은 방법이다. 무장 뒤, 실행 전에 설치의 드라이버를 옆으로 옮긴다. 재시작은 띄우기에서 곧 `restart_failed`가 된다.
   - 단언: `later_connections() == 0`(전에는 1).
3. **데모 팩 200 ms(`case.driver()` 사용자).** 상대가 온전히 답하는 시험 31개를 `patient_driver`로 바꿨다(목록은 `hbs_cli.md`의 「꾸러미 LOAD-6」).
   - 도구:
     - `Case::trust()`를 새로 두었다.
     - `verify_safety`(그래서 `permit`도)는 저장소가 허락한 데모 팩의 다이제스트를 쓴다. LOAD-2가 허가 시험을 두었던 까닭이 이것으로 풀렸다.
     - `install_pack`과 `live::target_pack`은 `case.trust()`에서 시작한다.
   - 다이제스트:
     - 시작이 있는 시험은 `PATIENT_REGISTRY`를 쓴다.
     - `only_human_approval_…`의 손으로 쓴 다이제스트도 `PATIENT_REGISTRY`로 바꿨다.
   - 개별 처리:
     - `a_callback_identity_mismatch_…`는 스스로 고쳐 쓰는 팩에 같은 바꿈을 넣었다.
     - `an_unconfirmable_close_…`는 2 s를 30 s로 올렸다.
4. **다른 팩의 같은 꼴.** 복사본의 `reply_timeout`을 30 s로 올렸다.
   - guarded 1 s: `declared_groups`
   - protected 1 s: `arming_queries_…`, `safety_requested_while_arming_…`
   - slcan 250 ms: `install_loopback_can`
5. **문서.** `docs/interfaces/hbs_cli.md`
   - 「꾸러미 LOAD-6」 절을 새로 썼다.
   - LOAD-2와 LOAD-5 절에 「뒤에 바뀜」을 달았다.

## 수용 기준별 근거
부하는 J122대로 걸었다: 시험 트리와 burner를 모두 Idle로, burner 8개, 시험 세 줄을 함께, 한 번 9분.

**옛 코드와 새 코드의 실패 수(부하, 바꾼 시험 43개)**
- 옛 코드(33~34번씩): `heartbeat_loss_…`가 2/34로 떨어졌다. `restart_failed` 단언, `safety.rs:454`이다. 나머지는 0이었다.
- 새 코드(31~32번씩): 모두 0이었다.
- 먼저 옛 코드로 bench·peer 시험 132개를 6번씩 돌렸다: 0이었다. 부하만으로는 드문 실패다.

**기제(일시 계측, 커밋하지 않음)**
- 루프백 상대가 답마다 1.5 s 늦게 씀: 바꾼 bench 시험 38개 가운데 옛 시험 33개가 떨어지고, 새 시험은 38/38 통과했다.
- 재생 상대가 시작에서 3.5 s 늦음:
  - 옛 `a_request_that_ends_…`와 `a_simulator_that_does_not_answer_…`는 `launch_failed`로 떨어졌다.
  - 새 `stall_tests` 넷과 `an_open_…`은 통과했다.
  - 옛 인사 시험 둘은 이 계측에서 통과했다. 그 노출은 띄우기 자체가 2 s를 넘는 것이다.
- 드라이버의 둘째 띄우기부터 6 s 늦음: 옛 `heartbeat_loss_…`는 떨어지고 새 시험은 통과했다.

**변이**
- `Drive::wait`의 pace 호출을 빼면 두 시험이 기다린 답의 수로 떨어진다(2≠37, 3≠7).
- `Host::settled`의 pace 호출을 빼면 다섯 시험이 모두 떨어진다.
- 드라이버를 옮기지 않으면 `later_connections` 1≠0으로 떨어진다.

**gate**: 핵심 gate PASS(`hbs_cli` 단위 206, 통합 504).

**표: 고친 것과 둔 것**

| 시험 | 기한 | 처리 |
|---|---|---|
| `heartbeat_loss_…` | 재시작 5 s | 고침(드라이버 이동) |
| `scenarios::peer` 멈춤 넷 | 2 s/3 s | 고침(단위 시험, pace) |
| 데모 팩 사용자 31개 | 200 ms | 고침(patient) |
| `declared_groups` 둘, `protection` 둘, CAN 셋 | 1 s / 250 ms | 고침(복사본 30 s) |
| `bench_layers` 셋, `descriptor_probe_…` | 교환 없음 | 둠 |
| `exchange_faults::a_silent_or_malformed_identity_…` | 200 ms가 조용한 답을 끝냄, 어느 길이든 거부 | 둠 |
| `protection` 잘린 답 사례 | 1 s가 사례의 뜻 | 둠(LOAD-5) |
| `peer::tests::without_a_reply_…`(500 ms), `session::tests::…sim_not_exited`(200 ms) | 기한 자체가 사례 | 둠 |
| `person.rs`의 묻기 한도 2 s | 엔진 시계로 끝나는 것이 사례 | 둠(200 ms만 바꿈) |
| `scratch_permit_…`의 재시작 | 5 s | 둠. 콘솔 실행 안이라 옮길 틈이 없다. 늦어도 보는 것이 같다 |
| `a_late_restart_failure_…` | 늦음이 사례 | 둠 |
| PRODUCT 한도의 peer 시험, 연습 1000 ms | 제품 상수 | 둠 |

## 설계 결정과 이유
- **pace를 `Host`의 필드로 둔 까닭**
  - `settled`(인사, 열기, 끝냄, 중단 길)와 `Drive::wait`(엔진 요청)가 기다림의 두 입구다. 그래서 요청 단위로 멈출 답 하나만 고를 수 있다.
  - hbs_cli에는 기능 플래그가 없다. 그래서 크레이트 안의 인자로 자리를 냈다.
  - 중단 길에서는 멈춘 실행이 남긴 교환을 한 번 더 기다린다. 이것은 문서에 적었다.
- **시험을 `src/fixtures/`에 둔 까닭**: 그 자리에서만 fixtures(`events_sim_lost_cut`, 다이제스트)를 쓸 수 있다(layers 규칙).
- **줄의 숫자**: 말한 줄은 호스트의 한도(30000 ms)를 이름한다. 실제로 기다린 것은 0 한도다. LOAD-5와 같다.
- **기록 머리 비교**: 단위 시험은 첫 줄이 머리임만 본다. 머리의 바이트 비교는 같은 상대 실행의 `scenarios::peer` 시험들이 한다.

## gate 출력
```
[gate] Clippy pass: all targets
[gate] Compiled sources: 1525 file(s) from 24 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 574 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
- 앞의 gate는 두 번 떨어졌고, 그 위치를 고친 뒤 PASS였다.
  - `FAIL [scans]`: 시험의 문자열에 wire 필드 이름 `"method"`가 있었다. `Message::parse`와 `Method::DeviceClose`로 바꿨다.
  - `FAIL [clippy]`: `run_target`의 인자가 8개였다. `Waits`로 묶었다.

## 계약과 다른 점, 남은 것
- **계약 표면**: 바뀌지 않았다.
- **통합 시험을 단위 시험으로 옮김**: `scenarios::peer`의 넷을 `session::stall_tests`로 옮겼다.
- **남은 실시간 경계**
  - 제품 상수: 호출 5 s, 재시작 5 s, 심장박동 3 s, PRODUCT의 `sim_reply` 10 s와 `reap` 5 s.
  - 연습 상대의 1000 ms.
  - `scratch_permit_…`의 재시작. 보는 것은 같다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. 통합 시험 넷을 단위 시험으로 옮긴 것과, `session::run_paced`를 `Host::pace`로 바꾼 것을 받아 달라.
2. 범위 밖 문서를 고쳐 달라: `docs/architecture/code-map`의 `hbs_cli` 항목(`src/fixtures/stall_tests.rs`, `Host::pace`, `run::run_paced`. LOAD-5의 `session::run_paced` 항목은 이제 없다), `handover.md`.

REPORT LOAD-6 fe6ae5e078706c4044d4de53feb9bbd3958c0d0e gate=PASS

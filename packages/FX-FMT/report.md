# FX-FMT 보고 (수정 회차 1)
- rev: 16 | package: FX-FMT | status: done
- branch: pkg/FX-FMT | commit: 800ea9a6a8b535a8be1f85c2c4f2de9c6c5ac389 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- 보고한 커밋 9aac9e1274e3b9d45dd6da56333807affe99fe21 위에 커밋 하나를 더했다. 보고한 커밋은 다시 쓰지 않았다.

## 변경 요약

**F1 [주요] Modbus TCP의 답 끝과 예외 답: 고침(시험을 더함, 동작은 그대로).**
- 새 시험 `runtime::modbus_tcp::the_mbap_length_ends_each_reply_so_an_exception_is_a_refusal_and_a_bad_length_loses_the_reply`.
- 새 손 기준 `fixtures/s9/register/replies.lines`의 세션 셋을 실제 `hbs-driver-std.exe`와 127.0.0.1 루프백 상대로 돈다.
  1. **exception**:
     - 11바이트 템플릿의 voltage 읽기에 9바이트 예외 답 `00 02 00 00 00 03 ff 84 02`가 온다. 결과는 `"outcome":"rejected"`이고, 로그 한 줄이 `Modbus TCP exception 2`와 `received_hex=000200000003ff8402`를 담는다(`RTU`라는 낱말은 없다).
     - 다음 읽기는 12.34 V를 그대로 읽는다(대응 유지).
     - 이어 길이 필드 0인 답은 `outcome_unknown`이고 머리 원문 `000400000000`을 남긴다. 그다음 정상 요청은 쓰이지 않고 거부된다.
  2. **length_1**: 길이 필드 1. 같은 거부이고 원문은 `000200000001`이다.
  3. **length_255**: 길이 필드 255. 같은 거부이고 원문은 `0002000000ff`이다. 기한을 기다리지 않고 바로 거부된다.
- 세 세션 모두 상대 일지가 손 요청 바이트와 바이트로 같다.
- 변이 확인(되돌림):
  - `length = Some(6 + following)` 삭제: 예외 답이 `outcome_unknown`("absolute exchange deadline")이 되어 실패한다.
  - 2..254 검사 삭제: 길이 0이 "short Modbus TCP reply"가 되고 대응이 남아 실패한다.
  - TCP 로그를 RTU 문구로 되돌림: 예상 밖의 로그 줄로 실패한다.

**F2 [경미] 열기 답의 `sent`: 고침(시험).**
- 시험 팩 `pack/supply.driver.toml`의 `identify`를 고정 답 신원 질의로 바꿨다. 질의는 `03 00 00 00 01`, 답은 `03 02 00 01`이다(모델 코드 레지스터, 지어낸 값). `pack.digest`도 다시 셌다.
- `runtime::modbus_tcp::modbus_tcp_numbers_each_request_frames_registers_and_refuses_another_transaction`이 이제 본다:
  - 열기 답의 `"sent":["000100000006ff0300000001"]`(번호 1)와 `received`
  - 여섯 요청 바이트: 신원 1, set 2, voltage 3, current 4, setpoint 5(답은 번호 6), 거부된 output은 쓰지 않음, 안전 off 6
- `session.lines`는 같은 판(1)에서 내용만 바꿨다.
- 변이 확인: 열기의 `sent`를 번호 전 `action.bytes`로 채우는 변이에서 `"sent":["000000000006ff0300000001"]`로 실패했다(되돌림).

**F3 [경미] 쓰기 전에 끝난 요청의 번호: 동작을 계약에 맞춤(장비에 쓴 요청만 번호를 쓴다).**
- `worker.rs`에 `numbered_write`를 더했다.
  - 번호는 쓰기 직전에 매긴다.
  - 쓰기가 `not_sent`로 끝나면 번호를 쓰지 않는다: 간격 대기 중의 기한이나 취소, 철회된 안전 전송, 한 바이트도 못 쓴 쓰기가 그렇다.
  - 다 썼거나 일부 쓰고 결과를 모르면 번호를 쓴다.
  - reply의 고정 길이 검사와 HID 맞춤 검사는 이제 번호를 매기기 전에 한다.
- 필드 주석과 계약(`hbs_bench.md` 32.5.1, `hbs_driver_std.md` 4.1)을 그 동작대로 고쳤다: 장비가 받는 번호는 1부터 빈틈없이 하나씩 크고 0xFFFF 다음은 0이다.
- 새 시험 `worker::numbering_tests::a_request_that_ended_before_its_write_takes_no_transaction_number`가 본다:
  - `not_sent`는 번호를 쓰지 않고 다음에 쓴 요청이 1이다.
  - 일부 진행한 쓰기는 2를 쓴다.
  - 0xFFFF 다음은 0이고, 그사이 `not_sent`는 아무것도 바꾸지 않는다.
  - 머리 없는 요청은 쓰기 전에 거부된다.
- 변이 확인: `not_sent`에도 번호를 쓰는 변이에서 실패했다(되돌림).
- 실제 프로세스로 간격 대기 중의 기한이나 취소를 일으키는 시험은 두지 않았다. 시간 길이에 기대는 시험이 되고, 같은 기한에서 핸들이 먼저 끝나면 대응 상실로 번지는 경합이 있어서다. 런타임 시험은 거부된 정상 요청이 번호를 쓰지 않는 것(off가 6)을 본다.

**F4 [경미] 32.5.1의 자리: 고침.**
- `hbs_bench.md`에서 `#### 32.5.1 Modbus TCP`를 32.5의 끝으로 옮겼다. 자리는 sim 문단, C3b e 보완과 그 목록, "이 보완은…" 문단 뒤, `### 32.6` 앞이다.
- 32.5의 기존 문단은 모두 32.5 아래에 있고, 32.5.1에는 Modbus TCP만 있다.
- 옮기며 32.5.1에 F3의 번호 규칙과 "9바이트 예외 응답도 머리 길이에서 끝나고 대응은 그대로"를 적었고, 손 기준에 `replies.lines`를 더했다.

그 밖의 변경: `fixtures/README.md` `s9/register` 절(팩의 신원 질의, `pack.digest`를 센 방법, `session.lines`의 여섯 요청, 새 `replies.lines` 행)과 `hbs_driver_std.md` 4.1의 시험 문장.

F5(과정)는 고칠 결함 목록에 없다. 이번 회차에서는 범위 밖 파일을 쓰지 않았다. 파일은 모두 편집 도구로만 고쳤다. 다이제스트는 파일을 읽는 `Get-FileHash`와, 메모리의 글을 세는 `Get-FileHash -InputStream`과 .NET `SHA256`으로 셌고 파일을 쓰지 않았다.

## 수용 기준별 근거

- F1: 위 시험이 템플릿과 다른 길이의 답(예외 답)과 길이 경계 밖의 답(0, 1, 255)을 실제 드라이버와 루프백 상대로 본다. 예외 답은 `rejected`와 로그 `Modbus TCP exception 2`다. 핵심 gate에서 돈다.
- F2: 신원 질의가 있는 TCP 열기에서 `sent`가 번호 붙은 바이트임을 본다.
- F3: 장비에 쓴 요청만 번호를 쓰고 시험이 있다. 계약과 주석이 그 동작을 말한다.
- F4: 32.5와 32.5.1의 자리가 맞다.
- 첫 회차의 수용 기준 시험은 모두 그대로 통과한다(아래 gate). `hbs_driver_std` 전체: 단위 17, 통합 21.

## 설계 결정과 이유

- F3은 계약을 바꾸지 않고 동작을 맞추는 쪽을 골랐다. 장비 쪽 기록에서 번호가 빈틈없이 이어지는 편이 읽기 쉽다. 첫 회차의 계약 문장("쓰기 직전에 매긴다, 첫 요청은 1, 하나씩")도 그 뜻이었다.
- 번호 규칙을 `numbered_write` 한 곳에 모았다. 워커는 그 결과(마지막 번호와 쓴 바이트)만 받는다. 어댑터의 `OutputSender`를 이 크레이트에서 지을 수 없어 `Worker` 자체를 단위 시험으로 띄울 수 없기 때문이다.
- 예외 로그는 답보다 먼저 오는 것이 보통이지만, 출력 차례가 다를 수 있어 시험은 답의 바로 앞이나 뒤의 한 줄로 본다. 답이 기대와 다르면 로그를 기다리지 않고 곧바로 실패한다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_bench, hbs_driver_std]; crate entries [hbs_cli]; readers of changed files [hbs_bench (fixtures/s9/register/formats.cases), hbs_driver_std (fixtures/s9/register/mbap.cases, fixtures/s9/register/pack.digest, fixtures/s9/register/pack/supply.driver.toml, fixtures/s9/register/replies.lines, fixtures/s9/register/session.lines, fixtures/s9/register/values.cases)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 12 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1436 file(s) from 29 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 537 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 첫 회차 보고의 남은 것(정수 레지스터, 적합성 상대, `hbs_plan`의 binding 시험)은 판정대로 FX-CONF로 간다. 이 회차는 손대지 않았다.
- `reg` 자릿수의 상한(검토의 계약 4)은 판정대로 보류다.
- 간격 대기 중 기한이나 취소로 끝난 요청이 번호를 쓰지 않는다는 것은 단위 시험으로만 본다(설계 결정의 이유). 실제 프로세스로 보지는 않았다.
- 실제 Modbus TCP 장비와 게이트웨이는 미검증이다(소유자 확인 필요).

## 의존성과 lock 변경

없음.

## 리드에게 요청

없음.

REPORT FX-FMT 800ea9a6a8b535a8be1f85c2c4f2de9c6c5ac389 gate=PASS

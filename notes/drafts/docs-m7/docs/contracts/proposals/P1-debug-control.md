# P1. 디버그 제어 계약 (제안)

hbstudio가 hilbench 소유자에게 요청하는 디버그 제어 인터페이스의 초안이다. 실행 중인 job을 슬롯 경계에서 멈췄다 이어 가고, 슬롯 안의 명령 진행을 이벤트로 읽는 것이 목적이다. hbstudio 매니저가 유지한다. 상태: 초안, 미전달.

> 읽는 법: 이 문서의 도구 이름·필드 이름·값·오류 코드는 **모두 제안**이며 현재 hilbench에 없다. 현재 있는 것은 "기존"이라 적고 근거를 (문서 NN §N)으로 붙였다. JSON 안의 숫자는 형태를 보이는 예시일 뿐 권장값이 아니다. 문서 01~05에 근거가 없는 내용은 "가정"으로 표시했다. 용어는 `README.md`를 본다.

## 1. 문제

| 지금 hilbench가 주는 것 | 근거 |
|---|---|
| 진행 JSON은 슬롯 위치(`phase`, `current_tc`, `current_sequence`)다. 명령의 시작·종료 이벤트가 아니다 | 문서 03 §6, 문서 04 §2·§5 |
| job에 할 수 있는 일은 시작(`hilbench_start_run`), 조회(`hilbench_get_job`), 취소 요청(`cancel_job`)이다 | 문서 04 §3·§5 |
| 실행을 멈췄다 이어 가는 수단과 breakpoint는 어디에도 적혀 있지 않다 | 문서 01~05 |

그래서 hbstudio는 실행 중 "지금 어느 슬롯인가"까지만 보여 줄 수 있다. 특정 슬롯 앞에서 멈춰 장비와 DUT를 살피고 한 슬롯씩 진행하는 일은 hilbench의 협조 없이는 할 수 없다. 실행과 장비 제어는 hilbench 소유이므로(문서 01 §1) hbstudio가 이를 대신 구현하지 않는다.

## 2. 설계 원칙

1. **정지는 슬롯 경계(슬롯 시작 직전)에서만 한다.**
   - 슬롯의 관측 구간은 행 시간의 합이 아니라 규칙으로 정해지는 하나의 공유 구간이다(문서 03 §1).
   - 수신 증거는 "슬롯 시작부터 윈도우 끝까지 받은 프레임"이고 inline 상태 검사는 "끝 부근에 확보한 값"이다(문서 03 §4). 구간 안에서 멈추면 구간이 늘어나 증거 범위가 넓어지거나, 구간의 시계만 멈춘 채 DUT는 계속 돌아 상태 확보 시점이 어긋난다. 어느 쪽이든 판정 근거가 달라진다.
   - 경계 정지는 "다음 슬롯의 시작이 늦어진 것"이다. 슬롯 시작이 늦어지는 경우는 이미 정의되어 있다: Action이 창보다 오래 걸리면 다음 슬롯은 실제 완료 이후를 기준으로 하고 밀린 시간을 만회하지 않는다(문서 03 §5). 경계 정지를 이와 같게 다룰 수 있다는 것은 hbstudio의 해석이다(열린 질문 1).
2. **명령 단위는 멈추지 않고 관찰만 한다.** 슬롯 안의 명령 시작·종료, 증거 확보, 자원 시작·정지를 이벤트로 알린다.
3. **제어는 연결이 아니라 job에 속한다.** breakpoint, 정지 상태, 이벤트 기록은 job에 붙는다. 연결이 끊겨도 worker는 계속될 수 있으므로(문서 04 §5) 같은 workspace/state-dir로 다시 붙은 클라이언트가 제어를 이어 간다.
4. **제어 요청은 멱등이다.** 응답을 잃은 뒤 같은 요청이 다시 와도 두 번 진행하지 않는다. start를 무조건 재전송하지 말라는 것(문서 04 §5)과 같은 걱정이다.
5. **디버그 실행은 정식 실행과 구분된다.** 지속 자원과 context는 슬롯·TC 경계를 넘어 유지될 수 있으므로(문서 03 §2) 경계에서 멈춰도 DUT가 겪는 시간은 달라진다. 디버그 실행인지는 시작할 때 정해지고 실행 중에 바뀌지 않는다.
6. **기존 클라이언트는 영향받지 않는다.** 추가되는 것은 전부 선택 항목이고 job status 값은 늘리지 않는다.

## 3. capability 표시

`capabilities`의 features에 항목 하나를 둔다(features를 확인한다는 것은 기존 — 문서 04 §1. features의 실제 JSON 형태는 문서에 없다).

```json
{ "debug_control": { "schema": 1, "pause_points": ["slot_start"], "modes": ["mock", "hardware"], "max_pause_ms": 600000 } }
```

| 필드(제안) | 뜻 |
|---|---|
| `schema` | 이 계약의 버전. 호환되지 않게 바뀌면 올린다 |
| `pause_points` | 정지 지점 종류. 이 제안은 `slot_start` 하나만 정의한다 |
| `modes` | 디버그 실행을 허용하는 실행 모드. 값 표기는 `hilbench_start_run`의 `mode`와 같게 한다(`hardware`는 문서 04 §4. mock 모드의 값 표기는 문서에 없고, 예시의 `mock`은 hbstudio의 가정이다). hbstudio는 **MCP mock과 hardware 둘 다**의 디버그를 요청한다. 개발과 점검을 MCP mock으로 하므로, mock에서 디버그가 안 되면 live 제어를 확인할 길이 거의 없다 |
| `max_pause_ms` | 정지 한 번이 이어질 수 있는 한도 시간. 넘으면 8절의 종료가 일어난다 |

hbstudio는 이 항목이 있고, `schema`가 아는 값이고, `pause_points`에 `slot_start`가 있을 때만 live 제어를 켠다. 사용자가 고른 모드가 `modes`에 없으면 그 모드에서는 이유와 함께 비활성으로 둔다.

## 4. 시작 옵션

`hilbench_start_run` 요청(기존 — 문서 04 §3·§4)에 선택 객체 `debug`를 더한다. `debug`가 없으면 지금과 똑같은 정식 실행이다. 아래에서 `script`와 `mode`는 문서 04 §4의 기존 필드이고 `debug` 아래는 전부 제안이다.

```json
{ "script": "C:/tc/routing.csv", "mode": "hardware",
  "debug": { "pause_on_entry": true, "breakpoints": [ { "tc": 1, "sequence": 2 }, { "tc": 3, "sequence": 1 } ] } }
```

| 필드(제안) | 뜻 |
|---|---|
| `debug` | 있으면 디버그 실행. 빈 객체도 디버그 실행이다 |
| `pause_on_entry` | 참이면 첫 슬롯 시작 직전에 정지한다. 생략은 거짓 |
| `breakpoints` | 정지할 슬롯 목록. `tc`는 TC#, `sequence`는 Sequence 값이다. 같은 TC#/Sequence가 한 슬롯이므로(문서 02 §1, 문서 03 §1) 쌍 하나가 슬롯 하나를 가리킨다. 생략은 빈 목록 |

응답은 기존 형태(`job_id`, `status` — 문서 04 §5)에 6절의 `debug` 객체를 더한다. 스크립트에 없는 슬롯을 가리키는 breakpoint는 오류가 아니다. 받아 두고 `verified: false`로 알린다. 이 제안의 범위는 `hilbench_start_run`이다. `hilbench_start_batch`는 열린 질문 8이다.

## 5. 제어 요청

| 도구 이름(제안) | 인자(제안) | 동작 | 멱등 수단 |
|---|---|---|---|
| `hilbench_debug_continue` | `job_id`, `pause_seq` | 정지를 풀고 다음 breakpoint, 예약된 정지, 또는 끝까지 실행한다 | `pause_seq` |
| `hilbench_debug_step` | `job_id`, `pause_seq`, `unit` | 정지를 풀고 `unit`이 `slot`이면 바로 다음 슬롯 시작 직전에, `tc`이면 다음 TC의 첫 슬롯 시작 직전에 다시 정지한다 | `pause_seq` |
| `hilbench_debug_pause` | `job_id` | 실행 중이면 다음 슬롯 경계에서 정지하도록 예약한다. 진행 중인 슬롯은 끝까지 실행한다 | 여러 번 와도 예약은 하나 |
| `hilbench_debug_set_breakpoints` | `job_id`, `breakpoints` | breakpoint 목록을 통째로 바꾼다. 실행 중과 정지 중 모두 받는다 | 통째 교체라 반복해도 결과가 같다 |
| (중단) | 기존 `cancel_job`(문서 04 §5) | 새 도구를 만들지 않는다 | — |

- "다음"은 실행 순서 기준이다: TC# 오름차순 → Sequence 오름차순(문서 03 §1).
- `pause_seq`는 job 안에서 정지가 일어날 때마다 1씩 느는 순번이다. continue와 step은 "내가 본 정지"의 순번을 함께 보낸다. 현재 정지의 순번과 다르면 `stale_pause`로 거부하고 아무것도 진행하지 않는다.
- 응답은 기존 envelope(`schema_version`, `ok`, `data` 또는 `error` — 문서 04 §2·§5)를 쓰고 `data`에 6절의 `debug` 객체를 담는다. `ok`는 요청이 받아들여졌다는 뜻이지 슬롯 실행이 끝났다는 뜻이 아니다. 아래는 step 요청과 그 응답의 예다(`pause_seq`, `unit`, `debug` 아래 필드는 제안).

```json
{ "job_id": "<id>", "pause_seq": 3, "unit": "slot" }
```

```json
{ "schema_version": 1, "ok": true, "data": { "job_id": "<id>", "status": "running", "debug": { "state": "running", "pause_seq": 3, "pending_stop": "slot" } } }
```

오류 코드(제안): `stale_pause`, `not_paused`, `debug_not_enabled`, `debug_unsupported_mode`. 그 밖은 기존 코드(`invalid_request`, `unknown_job` 등 — 문서 04 §6)를 그대로 쓴다.

## 6. 상태 조회

`hilbench_get_job`(기존 — 문서 04 §3) 응답의 `data`에 `debug` 객체를 더한다. job `status`는 기존 값만 쓴다(문서 04 §5). 정지 중인 job의 `status`는 `running`이다. 새 status 값을 만들지 않으므로 기존 클라이언트의 active/terminal 판단은 그대로다. 아래 예에서 `debug` 아래 필드는 전부 제안이다.

```json
{ "schema_version": 1, "ok": true, "data": { "job_id": "<id>", "status": "running",
    "debug": {
      "schema": 1, "state": "paused", "pause_seq": 3, "reason": "breakpoint",
      "next_slot": { "tc": 3, "sequence": 1 },
      "paused_ms": 4200, "max_pause_ms": 600000, "pending_stop": "none",
      "breakpoints": [ { "tc": 3, "sequence": 1, "verified": true }, { "tc": 9, "sequence": 9, "verified": false } ],
      "last_event_seq": 57 } } }
```

| 필드(제안) | 뜻 |
|---|---|
| `debug` | 없으면 정식 실행 job이다 |
| `state` | `running` 또는 `paused` |
| `pause_seq` | 지금까지 일어난 정지 횟수이자 현재(마지막) 정지의 순번. 0이면 아직 정지한 적이 없다 |
| `reason` | 정지 이유: `entry`, `breakpoint`, `step`, `pause_request`. 정지 중일 때만 있다 |
| `next_slot` | 재개하면 시작할 슬롯. 정지 중일 때만 있다 |
| `paused_ms`, `max_pause_ms` | 이번 정지의 경과 시간과 한도 |
| `pending_stop` | 예약된 정지: `none`, `slot`(다음 슬롯 경계), `tc`(다음 TC 경계) |
| `breakpoints` | 현재 목록과 각 항목이 스크립트의 슬롯과 맞는지(`verified`) |
| `last_event_seq` | 이벤트 기록의 마지막 순번(7절) |

job이 terminal이 되면 `state`, `reason`, `next_slot`, `pending_stop`은 없다. 진행 JSON(기존)은 바꾸지 않는다.

## 7. 이벤트

`hilbench_get_job_events`(제안). 인자: `job_id`, `after_seq`, 선택 `limit`, 선택 `wait_ms`. 응답: `events`, `last_seq`, `more`.

- `seq`는 job 안에서 1부터 빠짐없이 는다. 같은 `after_seq`로 다시 물으면 같은 이벤트가 같은 순서로 온다.
- 기록은 job 상태와 함께 보존되어 재연결 뒤에도, job이 terminal이 된 뒤에도 읽을 수 있다.
- `wait_ms`를 주면 새 이벤트가 생기거나 그 시간이 지날 때까지 응답을 미룬다. 클라이언트가 촘촘히 조회하지 않게 하려는 것이다(열린 질문 6).
- 이벤트는 관찰용이고 판정이 아니다. 증거 확보와 최종 PASS/FAIL 계산은 다른 시점일 수 있다(문서 03 §4). 판정은 결과에서 읽는다(문서 05 §5).

| `kind`(제안) | 추가 필드(제안) | 원본 행 식별자 |
|---|---|---|
| `slot_started`, `slot_finished` | `tc`, `sequence` | 없음(슬롯 단위) |
| `command_started`, `command_finished` | `tc`, `sequence`, `command` | `source_line` |
| `evidence_captured` | `tc`, `sequence`, `evidence_kind` | `source_line` |
| `resource_started`, `resource_stopped` | `resource` | `source_line` |
| `paused` | `pause_seq`, `reason`, `next_slot` | 없음 |
| `resumed` | `pause_seq`, `paused_ms` | 없음 |

- 공통 필드: `seq`, `t_ms`(job 시작부터 잰 단조 시간), `kind`.
- `source_line`은 P4가 정의하는 원본 행 식별자다. 같은 슬롯의 반복 명령은 tc/seq/name만으로 유일하게 가리킬 수 없으므로(문서 02 §5, 문서 05 §6) 행 단위 이벤트에는 식별자가 반드시 있어야 한다.
- `evidence_kind`는 수신 구간 / 상태 확보 지점 / 저장 결과 검사를 구분한다(문서 03 §2·§4). 값 표기는 P2와 같게 한다.
- `resource`는 start~stop 사이에 유지되는 지속 자원을 가리킨다(문서 03 §2·§5). 가리키는 방식은 hilbench가 정한다.
- 아래 예시의 필드 이름과 값은 전부 제안이다. 행 번호는 문서 02 §1의 예시 CSV(1행이 헤더)를 따랐다.

```json
{ "events": [
    { "seq": 41, "t_ms": 12030, "kind": "slot_started", "tc": 1, "sequence": 1 },
    { "seq": 42, "t_ms": 12031, "kind": "command_started", "tc": 1, "sequence": 1, "command": "SendCanMsgOnce", "source_line": 2 },
    { "seq": 43, "t_ms": 12331, "kind": "evidence_captured", "tc": 1, "sequence": 1, "evidence_kind": "receive_window", "source_line": 3 },
    { "seq": 44, "t_ms": 12332, "kind": "slot_finished", "tc": 1, "sequence": 1 },
    { "seq": 45, "t_ms": 12333, "kind": "paused", "pause_seq": 3, "reason": "breakpoint", "next_slot": { "tc": 1, "sequence": 2 } }
  ], "last_seq": 45, "more": false }
```

## 8. 정지 중 동작

정지는 스크립트 진행을 멈추는 것이다. T32로 DUT를 멈추는 것이 아니다. 아래 표 전체가 제안이다.

| 대상 | 정지 중(제안) |
|---|---|
| 스크립트 진행 | 멈춘다. 다음 슬롯을 시작하지 않는다 |
| 지속 자원(주기 송신 등 — 문서 03 §2) | 계속된다 |
| 전원·릴레이 상태, DUT | 그대로다. DUT는 계속 동작한다 |
| 버스 기록(BLF 등 — 문서 05 §5) | 계속된다 |
| context 값(문서 02 §3) | 유지된다 |
| 정지 중 받은 프레임 | 다음 슬롯의 수신 증거가 아니다. 수신 증거는 슬롯 시작부터 세고(문서 03 §4) 정지는 슬롯 시작 전이다 |
| 제어 요청, 조회, `cancel_job` | 받는다 |

- **한도 시간**: `paused_ms`가 `max_pause_ms`를 넘으면 재개하지 않고 안전 절차로 job을 끝낸다. 켜진 장비가 사람 없이 방치되는 것을 막기 위해서다. 안전 절차의 내용과 보고 방식은 P6에서 다룬다.
- 연결이 끊긴 채 정지해 있어도 같은 한도가 적용된다. 연결이 끊겼다고 자동으로 재개하지 않는다. 사용자가 멈춰 둔 실행이기 때문이다.

## 9. 결과 표시

- SUMMARY(기존 `SUMMARY_<stem>.yaml` — 문서 05 §5)에 디버그 실행이라는 표시와 정지 요약을 넣는다. 형태 제안: `run.debug` 아래에 정지 횟수, 총 정지 시간, 한도 초과로 끝났는지. `hilbench_result_summary`도 같은 내용을 담는다(P5).
- TIMING(기존 `TIMING_<stem>.detail.csv`/`.table.csv` — 문서 05 §5)에 정지 구간을 따로 기록한다. 정지 시간을 슬롯의 실측 시간에 섞지 않는다.
- 판정 계산은 hilbench가 평소대로 한다. 이 제안은 판정 규칙을 바꾸지 않는다.
- hbstudio는 디버그 실행의 모든 판정에 "디버그 실행"을 표시하고 정식 HW PASS와 같은 상태로 보여 주지 않는다.

## 10. 오류와 경계 사례

| 상황 | 제안 동작 |
|---|---|
| 다른 job이 active일 때 디버그 시작 | 기존과 같다. `busy`로 거부하고 기존 실행을 자동 종료하지 않는다(문서 04 §5·§6). 정지 중인 job도 active다 |
| `modes`에 없는 모드로 디버그 시작 | `debug_unsupported_mode`. job을 만들지 않는다 |
| 정지 중 `cancel_job` | 취소로 받는다. 남은 슬롯을 실행하지 않고 안전 절차를 거쳐 기존 terminal 값 `cancelled`가 된다(문서 04 §5). `resumed` 이벤트는 내지 않는다 |
| continue·step 응답 유실 | 클라이언트는 상태를 조회한다. `state`가 `running`이거나 `pause_seq`가 늘었으면 적용된 것이다. 같은 요청이 다시 와도 `stale_pause`가 되어 두 번 진행하지 않는다 |
| 지난 `pause_seq`의 요청 | `stale_pause`. 진행하지 않는다 |
| 정지 중이 아닐 때 continue·step | `not_paused`. 진행하지 않는다 |
| pause 반복 또는 응답 유실 | 예약은 하나뿐이다. 상태 조회의 `pending_stop`으로 확인한다 |
| 마지막 슬롯에서 pause·step | 더 설 경계가 없다. 끝까지 실행하고 평소처럼 끝난다. 오류가 아니다 |
| 정식 실행 job에 제어 요청 | `debug_not_enabled` |
| 형식 오류, 모르는 `unit` / 모르는 job | 기존 `invalid_request` / `unknown_job`(문서 04 §6) |
| 실행 중 MCP 서버 종료·연결 끊김 | worker가 계속되는 경우(문서 04 §5) breakpoint와 이벤트 기록도 계속된다. 다시 붙은 클라이언트는 `after_seq`부터 이어 읽는다 |
| 정지 중 MCP 서버 종료·연결 끊김 | 정지를 유지한다. 한도 시간이 지나면 안전 절차로 끝난다 |
| 한도 시간 초과 | 재개하지 않고 끝낸다. terminal 값과 사유 표기는 열린 질문 5 |
| 준비 실패(문서 05 §3) | 첫 슬롯에 이르지 않으므로 정지도 없다. 기존대로 보고한다 |

## 11. 호환성

- `debug` 없이 시작한 job은 실행, status, 진행 JSON, 결과 파일이 지금과 같다. SUMMARY·TIMING의 추가 항목은 디버그 실행에서만 나타난다.
- status 값(active: queued/running/cancelling, terminal: passed/failed/error/cancelled — 문서 04 §5)을 늘리지 않는다.
- 새 도구는 MCP 도구 목록에 더해질 뿐 기존 도구의 인자와 응답을 바꾸지 않는다. `hilbench_get_job`의 `debug` 객체는 디버그 실행 job에만 있다.
- 이 capability를 모르는 클라이언트는 features의 새 항목을 무시하면 된다.

## 12. hbstudio가 이것 없이 하는 일

디버거에는 세 방식이 있고 앞의 둘은 이 제안과 무관하게 동작한다.

| 방식 | 내용 | 필요한 것 |
|---|---|---|
| 계획 재생 | hbstudio 안의 정적 실행 모델 위에서 명령(Action과 Wait 행) 단위로 step·break한다. 장비도 hilbench 실행도 쓰지 않는다. 화면에 항상 "계획"으로 표시한다 | 없음 |
| 관찰 | 실제 실행의 슬롯 위치(진행 JSON)를 보여 주고 취소할 수 있다 | 기존 hilbench |
| live 제어 | 이 제안 | `debug_control` |

- capability가 없으면 live 제어 조작을 숨기지 않고 "이 hilbench는 디버그 제어를 지원하지 않음"이라는 이유와 함께 비활성으로 둔다.
- 흉내 내지 않는다. 취소 후 재시작으로 정지인 척하기, 스크립트를 슬롯별로 쪼개 따로 실행하기, 슬롯 위치에서 명령 단위 위치를 추측해 표시하기를 하지 않는다.
- 계획 재생은 명령(Action과 Wait 행) 단위로 서고 live 정지는 슬롯 단위로 선다. 화면에서 이 차이를 드러낸다.
- capability가 있어도 대역으로만 확인한 동안에는 "연동 미검증"이다.

## 13. 열린 질문 (hilbench 소유자에게)

1. 실행기가 슬롯 시작 직전에 정지를 넣을 수 있는 구조인가. 경계 정지를 "슬롯 시작이 늦어진 것"(문서 03 §5)과 같게 다뤄도 판정 규칙에 영향이 없는가.
2. 진입 정지의 위치는 준비(prereq — 문서 05 §3)가 끝난 뒤 첫 슬롯 직전이 맞는가.
3. 준비 단계가 켠 것(전원, T32, Tester Present — 문서 05 §3)과 지속 자원 가운데 정지 중에 유지할 수 없거나 따로 다뤄야 하는 것이 있는가.
4. 어느 모드에서 디버그 실행을 지원하는지 알려 달라. hbstudio는 MCP mock과 hardware 둘 다를 요청한다(3절). mock의 `mode` 값 표기도 알려 달라. `max_pause_ms`의 값은 얼마가 적당하며 실행별로 더 짧게 줄 수 있어야 하는가.
5. 한도 시간 초과로 끝난 job의 terminal 값은 기존 값 중 무엇이며 사유를 어디에 적는가.
6. 이벤트 기록의 보존 기간과 크기 한도는. `wait_ms` 같은 대기형 조회가 MCP 서버 구조에서 가능한가. 디버그가 아닌 실행에서도 이벤트를 기록할 수 있는가.
7. `t_ms`는 TIMING의 실측과 같은 시계인가. 명령 종료 이벤트를 낼 수 없는 명령 종류가 있는가.
8. `hilbench_start_batch`에도 적용할 것인가. 적용한다면 breakpoint에 script 식별이 더 필요하다.
9. 도구를 여러 개로 나눌지 하나로 묶을지, 이름과 오류 코드 표기는 hilbench 관례에 맞게 정해 주면 hbstudio가 따른다.
10. SUMMARY와 TIMING에서 디버그 표시와 정지 구간을 넣기에 알맞은 위치는 어디인가.

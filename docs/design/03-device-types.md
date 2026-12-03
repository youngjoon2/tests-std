# 3. 장비 타입

목차와 확정된 결정은 [README](README.md)에 있다.

첫 릴리스의 타입은 아래 다섯과 `raw` 끝점이다(`can`은 O1). 이후: `dmm`, `load`, `scope`, `dio`, `chamber`, `programmer`. 타입 정의는 제품에 실린 `std` 팩의 데이터 파일이다. 동작은 전부 명령이 되고, 읽기는 전부 조건에 쓸 수 있다. 두 번 정의하지 않는다.

| 타입 | 기본 동작(효과 등급) | 읽기, 스트림, 사건 | 선택 그룹 | 안전 상태 |
|---|---|---|---|---|
| `supply@1` (채널별) | `set(voltage, limit)`: setpoint, 둘 다 한계 대상, `setpoint`로 확인. `on`: energize, 사전 조건은 설정값 되읽기. `off`: de_energize. `on`과 `off`는 `output`으로 확인하고 상태 쌍 `output`이다 | `voltage`, `current`(측정, 레벨). `setpoint`(되읽기). `output`: on / off / tripped / unknown(`unknown`은 "모름" 낱말) | `protection`(`set_ovp`, `set_ocp`: setpoint, 받아들인 값을 읽기 `protection_state`(전압, 전류)로 확인. `clear_trip`은 energize이고 쌍 `output`. 사건 `trip{cause}`), `watchdog`(`arm(period)`: setpoint, 읽기 `watchdog_state`(상태, 주기)로 확인. `kick`), `remote_sense`(`sense(mode)`), `ramp`(장비가 시간을 잰다), `telemetry` 스트림 | 출력 끔. 엔진이 `output`을 다시 읽어 확인한다 |
| `relay@1` (채널별) | `close`, `open`. 역할의 `safe` 위치 반대쪽이 energize다. 둘 다 `state`로 확인하고 상태 쌍 `contact`다 | `state`: closed / open / unknown. `readback`이 없으면 출처는 "지령(미확인)" | `readback`, `pulse(width)`(energize, 쌍 `contact`, 장비가 시간을 잰다), `metering`(`current`) | 역할이 적은 위치(`open` 또는 `closed`, 기본 없음). 포트를 열었거나 USB가 다시 잡힌 뒤에는 "알 수 없음" |
| `debugger@1` | `connect`, `disconnect`, `reset(mode)`, `halt`, `go`, `step`, `wait_halt(timeout)`: stimulate. 다만 역할이 안전 위치로 적은 `halt`나 `disconnect`는 그 역할에서 안전 쪽으로 de_energize다(릴레이의 꼴). `write8..64(addr, value)`, `write_reg`: destructive, 영역 한계. `write8..64`는 쓰기 너비 `span`(바이트 수 1, 2, 4, 8)을 선언하고 가드는 `[addr, addr + span - 1]`이 영역 하나에 통째로 드는지 본다(너비가 없는 부름은 거부한다). `break_set`, `break_clear` | `state`: running / halted / disconnected / unknown. `read8..64(addr, mask)`, `reg(name, mask)`. 사건 `halted{reason, pc}` | `flash`(`load(image, verify)`: destructive, 중단 불가. 이미지 구간을 영역과 대조. 레벨 `image`), `symbols`(`var(name)`), `script`(unguarded), `trace` 스트림, `target_power`(`power_on(voltage)`: energize, 역할의 `feeds` 레일로 검사, 놓는 동작은 `power_off`. `power_off`: de_energize) | 역할이 적는다: 그대로 둠(`leave`, 기본. 아무것도 보내지 않는다), 정지(`halt`), 분리(`disconnect`) |
| `console@1` | `send(text)`, `send_line(text)`, `send_bytes(data)`: stimulate. `close`: de_energize, `state`로 확인 | `state`: open / closed. 사건 `line{text}`. `number(pattern, unit)`: 줄에서 수 하나를 뽑아 단위를 붙인다. 시작형 `capture`(로그 첨부) | `control_lines`(DTR, RTS, break) | 닫기(`close`). 엔진이 `state`를 다시 읽어 확인한다. 포트를 열 때의 DTR/RTS 수준은 필수 설정이다 |
| `can@1` | `send(id, data)`: stimulate. `bus_off`: de_energize, `state`로 확인 | `state`: on / off. 사건 `frame{id, data, dlc}`(필터 `id`). 시작형 `log` | `fd`, `error_frames`(사건 `error_frame{kind}`) | 버스에서 내려온다(`bus_off`). 엔진이 `state`를 다시 읽어 확인한다 |
| `raw` (끝점) | `send(data)`, `query(data)`: unguarded | 없음 | 없음 | 없음(명시) |

동작과 읽기의 철자, 그룹과 쌍둥이의 내용은 std 팩의 타입 파일이고 [hbs_catalog.md](../interfaces/hbs_catalog.md) 17.2절이 적는다. 상태 쌍(`pair`)은 보유를 잡는 동작과 그것을 놓는 안전 동작의 묶음이다(같은 문서 16.3절).

- **`console`과 `can`의 안전 동작.** `close`와 `bus_off`는 `de_energize`다. 이 표가 안전 상태 쪽으로만 움직이는 동작에 주는 등급이다(`supply.off`와 같다). 그래서 콘솔과 CAN의 역할도 실행 끝에 안전화되고 엔진이 `state`를 읽어서 확인한다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)의 G).
- **안전 동작의 규칙.** 역할에서 안전 동작의 효과는 `de_energize`이고 매개변수가 없다. 규칙은 `hbs_catalog`의 함수 하나이고 타입 파일의 복호기와 엔진의 시작이 같은 것을 부른다. 그래서 디버거의 `halt`와 `disconnect`는 역할이 안전 위치로 적을 때 안전 쪽으로 `de_energize`이고 그 밖에는 `stimulate`다(`{ toward_safe = "de_energize", otherwise = "stimulate" }`. 철자는 3단계의 std 팩 개정이 정한다, [ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 F).
- **놓는 동작.** 상태 쌍에 들지 않는 `energize` 동작은 같은 그룹의 `de_energize` 동작을 놓는 동작으로 선언해야 받는다(키 `released_by`). `debugger`의 `power_on`은 `power_off`로 놓는다. 엔진은 범위 끝과 실행 끝에 그 동작으로 놓고 저장하는 안전 계획에도 싣는다([7장](07-engine.md), ADR 0032의 G).
- **세션([ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)).** 타입은 장비 쪽에서 계속 도는 일을 넷째 멤버 `[group.<g>.session.<s>]`(또는 `[session.<s>]`)로 선언한다: 효과 등급(`de_energize`는 아니다), `resides`(`adapter`: 어댑터 프로세스가 일을 하고 함께 끝난다 / `device`: 장비가 일을 하고 어댑터가 죽어도 돈다), `ends`(`until_stop` / `self`), 끝점마다 동시에 사는 수 `max_live`, 시작 인자, 도는 중에 바꿀 수 있는 인자 `update`, 핸들 읽기의 필드와 그 출처, 낼 수 있는 아티팩트. `resides = "device"`인 세션은 핸들 없이 그 세션을 멈추는 놓는 동작 `stopped_by`(같은 그룹, 모든 역할에서 `de_energize`, 매개변수 없음)를 이름 짓는다. 안전 순서는 세션을 먼저 멈추고 채널의 안전 위치로 간다. 가드는 세션의 시작과 갱신만 보고 세션이 그 뒤에 내보내는 하나하나는 보지 않으므로, 타입은 세션이 할 수 있는 일의 상한이 인자로 정해지게 선언한다. 세션의 인자는 타입 낱말 `table`과 그 열 `columns`로 프로젝트에 커밋된 표 파일을 받을 수 있다(DRAFT-3 Q2). 철자는 [hbs_catalog.md](../interfaces/hbs_catalog.md)의 「P3-C1」이다.
- **집계 읽기(ADR 0061).** 레벨 읽기가 `aggregate = { of = "<사건 읽기>", over = "<시간 인자>" }`를 선언하면 그 사건의 항목을 창에 걸쳐 요약한 값이다(`can`이라면 `rate(id, window)`의 `count`, `max_gap`). 그 인자의 `filter`는 사건의 필드를 좁힌다. 답은 근거(표본 수, 잃은 수, 구간)를 지니고, 잃었거나 창을 덮지 못하면 판정 불가다. 쌍둥이의 집계는 닫힌 원시 넷(`count`, `min`, `max`, `max_gap`)이다.
- **아티팩트(ADR 0061).** 동작과 세션은 낼 수 있는 큰 파일을 `artifacts = [{ name, media, max_bytes }]`로 선언한다. 선언 밖의 파일은 받지 않고, 호스트가 크기와 해시를 스스로 잰다. 쌍둥이는 아티팩트를 만들지 않는다.
- **비밀 인자와 민감한 읽기([ADR 0062](../adr/0062-secrets-and-masking.md)).** 인자 타입 `secret`은 값을 이름으로만 받는다(기본값, 범위, 한계, 거르기가 없다). `sensitive = true`인 읽기의 값은 기록과 화면에서 표지이고, 그 값을 받은 `let`은 `secret` 인자로만 흐른다.
- **스트림의 최대 속도.** 스트림은 항목이 오는 가장 높은 속도 `max_rate`를 선언할 수 있다. 계획은 그것으로 첨부의 줄 상한을 넘길 잡기를 미리 경고한다(ADR 0061).
- **아무것도 보내지 않는 위치.** 역할의 안전 위치가 아무것도 보내지 않으면(`debugger`의 `leave`) 안전 계획에 그 역할의 항목이 없다. 실행 끝에 엔진은 그 역할에 안전 요청도 확인 읽기도 보내지 않고, 그 역할은 끝 상태표에 들지 않는다. 아무것도 지령하지 않았으므로 어느 상태도 주장하지 않는다. 안전 계획을 저장한 기록 줄이 그 역할과 선언된 위치를 이유로 적는다. 종료 코드의 규칙은 바뀌지 않는다. 안전 상태가 없다고 선언한 타입(`raw`)의 역할도 같다([hbs_engine.md](../interfaces/hbs_engine.md) 16.12절).

줄 조립과 스트림 대조는 엔진이 한다. 그래서 창은 한 곳에서만 판정된다.

타입과 드라이버가 서로 다른 것을 표현하는 방법:

- **버릇은 기술 파일에 둔다.** 채널 문법, 종결 문자, 명령 간격, `*OPC?` 유무, 오류 비우기는 모델별 기술 파일의 일이고 테스트에 닿지 않는다.
- **그룹은 연 장비마다 알린다.** 역할이 `needs = ["protection"]`을 적는다. 그룹이 없으면 역할, 장비, 그룹 이름을 든 정적 오류 또는 사전 점검 오류다. 낮춰서 돌지 않는다. 보호 그룹 없이 걸린 한계는 "소프트웨어 한계뿐"으로 보인다.
- **정격은 열 때 알리고 DUT 한계와 교집합을 낸다.** 레일의 정격 값에 닿지 못하는 장비는 사전 점검 오류다.
- **사전 조건은 타입이 선언한다.** `supply.on`은 "설정값을 최근에 되읽었고 한계 안"을 요구한다([7장](07-engine.md)). 어제 남은 30 V로 켜지는 일을 막는다.
- **벤더 동작**은 `역할.벤더.동작`으로 쓰고, 타입이 있고, 카탈로그·편집기·결과에 "벤더 고유"로 표시된다. 제품이 정의하지 않은 동작은 팩이 뭐라고 선언하든 무장에서는 `energize` 이상으로 친다.
- **unguarded 동작**(`raw`, 벤더 스크립트)은 DUT 프로필의 `allow_unguarded`에 이름이 있어야 실행된다. 무장할 때 나열되고 결과에 표시된다.
- **팩이 정의한 타입**은 같은 형식을 쓴다. 안전 상태(또는 명시적인 "없음")와 쌍둥이를 선언해야 한다. 한계 종류를 선언하면 DUT 프로필의 `[limit.*]`에 묶인다. 범용 폼, 모니터, 카탈로그, 검사, 시뮬레이션을 얻고, 전용 화면은 없다.
- **단위는 팩이 더할 수 있다.** 기호, 차원, 기준 단위에 대한 정확한 배율을 타입 파일에 적는다(`rpm`, `kPa`, `dBm`). 한 팩이 선언한 단위는 그 팩의 모든 타입 파일에서 보인다. 제품 단위 표는 흔한 SI 차원 일곱(압력, 힘, 길이, 질량, 에너지, 정전용량, 인덕턴스)의 기준 단위 `Pa`, `N`, `m`, `g`, `J`, `F`, `H`를 이미 갖고, 그 차원의 다른 단위(`kPa`, `mm`, `kg`)는 팩이 그 차원의 낱말로 선언한다. 같은 기호를 두 번 이상 선언하면 어느 선언도 받지 않고, 그 기호를 쓰는 자리에서 모호하다는 진단이 선다(판단 D-24, [hbs_schema.md](../interfaces/hbs_schema.md) 4.5·4.6절, [hbs_catalog.md](../interfaces/hbs_catalog.md) 16.7절). 어휘 분석은 단위 표를 쓰지 않으므로 문법은 그대로다.
- **쌍둥이도 데이터다.** 타입 파일의 `[twin]`이 상태 변수, 표, 동작의 효과, 읽기의 원천, 기본값, 쌍둥이 자신의 정격, 그 안의 반응 규칙을 적는다([hbs_catalog.md](../interfaces/hbs_catalog.md) 16.5절과 16.6절). `hbs_sim`이 표준 타입과 팩 타입을 같은 해석기로 돌린다.

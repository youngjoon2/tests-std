# 3. 장비 타입

목차와 확정된 결정은 [README](README.md)에 있다.

첫 릴리스의 타입은 아래 다섯과 `raw` 끝점이다(`can`은 O1). 이후: `dmm`, `load`, `scope`, `dio`, `chamber`, `programmer`. 타입 정의는 제품에 실린 `std` 팩의 데이터 파일이다. 동작은 전부 명령이 되고, 읽기는 전부 조건에 쓸 수 있다. 두 번 정의하지 않는다.

| 타입 | 기본 동작(효과 등급) | 읽기, 스트림, 사건 | 선택 그룹 | 안전 상태 |
|---|---|---|---|---|
| `supply@1` (채널별) | `set(voltage, limit)`: setpoint, 둘 다 한계 대상. `on`: energize, 사전 조건은 설정값 되읽기. `off`: de_energize | `voltage`, `current`(측정, 레벨). `setpoint`(되읽기). `output`: on / off / tripped / unknown | `protection`(`set_ovp`, `set_ocp`, `clear_trip`은 energize, 사건 `trip`), `watchdog`(`arm`, `kick`), `remote_sense`, `ramp`(장비가 시간을 잰다), `telemetry` 스트림 | 출력 끔. 엔진이 `output`을 다시 읽어 확인한다 |
| `relay@1` (채널별) | `close`, `open`. 역할의 `safe` 위치 반대쪽이 energize다 | `state`: closed / open / unknown. `readback`이 없으면 출처는 "지령(미확인)" | `readback`, `pulse(width)`(장비가 시간을 잰다), `metering` | 역할이 적은 위치. 포트를 열었거나 USB가 다시 잡힌 뒤에는 "알 수 없음" |
| `debugger@1` | `connect`, `disconnect`, `reset(mode)`, `halt`, `go`, `step`, `wait_halt(timeout)`: stimulate. `write8..64(addr, value)`, `write_reg`: destructive, 영역 한계. `break_set`, `break_clear` | `state`: running / halted / disconnected / unknown. `read8..64(addr, mask)`, `reg(name, mask)`. 사건 `halted{reason, pc}` | `flash`(`load(image, verify)`: destructive, 중단 불가. 이미지 구간을 영역과 대조), `symbols`(`var(name)`), `script`(unguarded), `trace` 스트림, `target_power`(역할의 `feeds` 레일로 검사) | 역할이 적는다: 그대로 둠(기본), 정지, 분리 |
| `console@1` | `send(text)`, `send_line(text)`, `send_bytes(data)`: stimulate | 사건 `line{text}`. `number(pattern, unit)`: 줄에서 수 하나를 뽑아 단위를 붙인다. 시작형 `capture`(로그 첨부) | `control_lines`(DTR, RTS, break) | 닫기. 포트를 열 때의 DTR/RTS 수준은 필수 설정이다 |
| `can@1` | `send(id, data)`: stimulate | 사건 `frame{id, data, dlc}`(필터 `id`). 시작형 `log` | `fd`, `error_frames` | 버스에서 내려온다 |
| `raw` (끝점) | `send`, `query`: unguarded | 없음 | 없음 | 없음(명시) |

줄 조립과 스트림 대조는 엔진이 한다. 그래서 창은 한 곳에서만 판정된다.

타입과 드라이버가 서로 다른 것을 표현하는 방법:

- **버릇은 기술 파일에 둔다.** 채널 문법, 종결 문자, 명령 간격, `*OPC?` 유무, 오류 비우기는 모델별 기술 파일의 일이고 테스트에 닿지 않는다.
- **그룹은 연 장비마다 알린다.** 역할이 `needs = ["protection"]`을 적는다. 그룹이 없으면 역할, 장비, 그룹 이름을 든 정적 오류 또는 사전 점검 오류다. 낮춰서 돌지 않는다. 보호 그룹 없이 걸린 한계는 "소프트웨어 한계뿐"으로 보인다.
- **정격은 열 때 알리고 DUT 한계와 교집합을 낸다.** 레일의 정격 값에 닿지 못하는 장비는 사전 점검 오류다.
- **사전 조건은 타입이 선언한다.** `supply.on`은 "설정값을 최근에 되읽었고 한계 안"을 요구한다([7장](07-engine.md)). 어제 남은 30 V로 켜지는 일을 막는다.
- **벤더 동작**은 `역할.벤더.동작`으로 쓰고, 타입이 있고, 카탈로그·편집기·결과에 "벤더 고유"로 표시된다. 제품이 정의하지 않은 동작은 팩이 뭐라고 선언하든 무장에서는 `energize` 이상으로 친다.
- **unguarded 동작**(`raw`, 벤더 스크립트)은 DUT 프로필의 `allow_unguarded`에 이름이 있어야 실행된다. 무장할 때 나열되고 결과에 표시된다.
- **팩이 정의한 타입**은 같은 형식을 쓴다. 안전 상태(또는 명시적인 "없음")와 쌍둥이를 선언해야 한다. 한계 종류를 선언하면 DUT 프로필의 `[limit.*]`에 묶인다. 범용 폼, 모니터, 카탈로그, 검사, 시뮬레이션을 얻고, 전용 화면은 없다.
- **단위는 팩이 더할 수 있다.** 기호, 차원, 기준 단위에 대한 정확한 배율을 타입 파일에 적는다(`rpm`, `Pa`, `dBm`). 어휘 분석은 단위 표를 쓰지 않으므로 문법은 그대로다.
- **쌍둥이도 데이터다.** 타입 파일의 `[twin]`이 상태 변수, 동작의 효과, 읽기의 원천, 기본값을 적는다. `hbs_sim`이 표준 타입과 팩 타입을 같은 해석기로 돌린다.

# 14. 예제

목차와 확정된 결정은 [README](README.md)에 있다.

프로젝트 `bcm-tests\`에 프로젝트 파일 하나, DUT 프로필 둘, 시뮬레이션 모델 하나, 벤치 하나, 사용자 드라이버 하나, 사용자 명령 하나, 테스트 하나가 있다. 주소와 식별 값은 전부 지어낸 예시다. 2단계의 예제 프로젝트 `fixtures\s2\example\`이 이 장의 파일을 담는다. 프로젝트 파일, DUT 프로필, 벤치, 사용자 드라이버의 TOML과 `power.hbt`, `boot.hbt`는 이 장의 블록과 바이트로 같고, 시뮬레이션 모델은 머리의 주석 두 줄 뒤가 이 장의 블록과 같다. 시험이 그것을 견준다([hbs_bench.md](../interfaces/hbs_bench.md) 5.3절과 27절, [hbs_script.md](../interfaces/hbs_script.md) 27절).

**프로젝트 파일** `hbstudio.toml`. 팩과 타입의 버전을 고정하고([4장](04-packs.md)의 "버전") 아무것도 허용하지 않는다. 프로젝트 팩 `acme.relay8`은 정확히 `0.1.0`이고, std 팩의 타입 다섯은 주 버전 1이다([hbs_bench.md](../interfaces/hbs_bench.md) 23절).

```toml
schema = 1

[pack]
"acme.relay8" = "=0.1.0"

[type]
supply = 1
relay = 1
debugger = 1
console = 1
can = 1
```

**타입 정의(발췌)** 제품 자리의 std 팩 `packs\std\types\supply.type.toml`. 제품에 실린 타입도 팩의 타입과 같은 형식이다. 줄은 그 파일의 것이고 차례도 같다. 주석과 줄인 자리의 표시는 이 장이 더했다(파일에는 주석이 없다). 키 전체는 [hbs_catalog.md](../interfaces/hbs_catalog.md) 16.5절, 그룹과 쌍둥이의 내용은 17.2절이다. 이 발췌는 능력 그룹 `protection`과 그 사건 `trip`, 쌍둥이의 정격과 규칙을 보인다. `console@1`과 `can@1`도 `supply@1`처럼 안전 동작을 효과 등급과 함께 선언하고(`close`와 `bus_off`, 둘 다 `de_energize`), 그 확인에 쓰는 `state` 읽기와 쌍둥이 항목을 둔다([3장](03-device-types.md)). 그래서 이 예제의 `uart`와 [6.11절](06-script-format.md#611-시나리오) S3의 `bus`도 실행 끝에 안전화되고 엔진이 읽어서 확인한다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)의 G).

```toml
type = "supply@1"
per_channel = true
safe = { verb = "off", confirm = "output == off" }
limit_kinds = ["voltage", "current"]            # 역할이 DUT 프로필의 한계에 묶는 이름

[verb.set]
effect = "setpoint"
confirmed_by = "setpoint"                       # 보낸 뒤 엔진이 이 읽기로 확인한다
[verb.set.param.voltage]
type = "voltage"
limit = "voltage"
[verb.set.param.limit]
type = "current"
limit = "current"

[verb.on]
effect = "energize"
requires_fresh = ["setpoint"]                   # 켜기 전에 엔진이 설정값을 되읽어 한계와 견준다
confirmed_by = "output"
pair = "output"                                 # 상태 쌍. on이 잡은 보유를 안전 동작 off가 놓는다

[verb.off]
effect = "de_energize"
confirmed_by = "output"
pair = "output"

[reading.voltage]
class = "level"
unit = "V"
origin = "measured"
poll_period = "100 ms"                          # 창 안에서 이 레벨을 읽는 주기

[reading.current]
class = "level"
unit = "A"
origin = "measured"
poll_period = "100 ms"

[reading.setpoint]                              # 필드가 둘인 읽기. requires_fresh가 이것을 되읽는다
class = "level"
origin = "setpoint_readback"
poll_period = "100 ms"
[reading.setpoint.field.voltage]
unit = "V"
limit = "voltage"
[reading.setpoint.field.limit]
unit = "A"
limit = "current"

[reading.output]
class = "level"
values = ["on", "off", "tripped", "unknown"]    # 열거 낱말. 제품은 낱말 unknown에서 뜻을 읽지 않는다
not_known = ["unknown"]                         # 이 낱말을 "모름"으로 선언한다. 그 값의 조건은 참도 거짓도 아니다
origin = "setpoint_readback"
poll_period = "100 ms"

[group.protection.verb.set_ovp]                 # 능력 그룹. 역할이 needs로 요구한다
effect = "setpoint"
[group.protection.verb.set_ovp.param.voltage]
type = "voltage"
limit = "voltage"
[group.protection.verb.set_ocp]
effect = "setpoint"
[group.protection.verb.set_ocp.param.current]
type = "current"
limit = "current"
[group.protection.verb.clear_trip]
effect = "energize"
confirmed_by = "output"
pair = "output"
[group.protection.reading.trip]                 # 사건 읽기
class = "event"
origin = "measured"
[group.protection.reading.trip.field.cause]
values = ["ovp", "ocp", "unknown"]
not_known = ["unknown"]

# 그룹 watchdog, remote_sense, ramp, telemetry는 줄였다

[twin]                                          # 시뮬레이션 쌍둥이. 팩의 타입도 같은 표를 쓴다
state = { voltage = "0 V", limit = "0 A", output = "off", ovp = "30 V", ocp = "5 A", sense = "local", watchdog = "disarmed", period = "0 s" }
input = { current = "0 A" }                     # DUT 모델이 몰 수 있는 값. 아무도 몰지 않을 때의 값
groups = ["protection", "watchdog", "remote_sense"]   # 시뮬레이션으로 연 장비가 알리는 그룹
[twin.verb.set]
set = { voltage = "{voltage}", limit = "{limit}" }
[twin.verb.on]
set = { output = "on" }
[twin.verb.off]
set = { output = "off" }
[twin.reading.voltage]
when = ["output == on"]
value = "voltage"
otherwise = "0 V"
[twin.reading.current]
when = ["output == on"]
value = "current"
otherwise = "0 A"
[twin.reading.setpoint]
fields = { voltage = "voltage", limit = "limit" }
[twin.reading.output]
value = "output"
[twin.verb.set_ovp]
set = { ovp = "{voltage}" }
[twin.verb.set_ocp]
set = { ocp = "{current}" }
[twin.verb.clear_trip]
set = { output = "on" }
# 그룹 watchdog, remote_sense의 쌍둥이 항목은 줄였다
[twin.rating.voltage]                           # 쌍둥이 자신의 정격. 어떤 계측기의 것도 아니다
max = "30 V"
[twin.rating.current]
max = "5 A"
[[twin.rule]]                                   # 조건이 모두 성립하는 순간의 반응
when = ["output == on", "current > $ocp"]
set = { output = "tripped" }
emit = { trip = { cause = "ocp" } }
```

**DUT 프로필** `duts\ecu_a.dut.toml`.

```toml
schema = 1
name = "ecu_a"                                  # 파일 이름과 같아야 한다
features = ["sleep_mode"]
sim = "ecu_a.sim.toml"
safe_order = ["ign", "main"]
pause_limit = "10 min"
allow_unguarded = []

[rail.vbat]
nominal = "12 V"
min = "6 V"
max = "16 V"
max_current = "3 A"

[role.main]
type = "supply"
needs = ["protection"]
feeds = "vbat"                                  # 전압과 전류 한계를 vbat에 묶는다

[role.ign]
type = "relay"
switches = "vbat"                               # 선택. 신호 릴레이에는 없다
safe = "open"

[role.probe]
type = "debugger"
needs = ["flash", "symbols"]
safe = "leave"
flash_regions = ["0x08000000 .. 0x080FFFFF"]
[role.probe.target]                             # DUT 쪽 장비 설정. 드라이버의 target 스키마로 검사한다
cpu = "EXAMPLE-MCU"
interface = "swd"
speed = "4 MHz"

[role.uart]
type = "console"
[role.uart.target]
baud = 115200

[role.bus]
type = "can"

[identify]                                      # 선택. 꽂힌 보드가 이 프로필인지 확인한다
check = ['probe.read32 addr=0x1FFF0000 == 0xEC0A0001']

[image]
app = "../build/ecu_a/app.elf"

[var]
boot_banner = "BOOT OK"
alive_id = 0x123
```

- 역할 `bus`는 이 장의 테스트가 쓰지 않는다. [6.11절](06-script-format.md#611-시나리오)의 S3이 `uses can bus`와 `duts ecu_a ecu_b`로 쓴다. 2단계의 계약은 이 장의 예제와 S1~S3을 프로젝트 폴더 하나로 시험하므로 이 프로필에 있다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)).
- `[var]`의 TOML 글은 글이다. 양은 `{ quantity = "5 V" }`처럼 드러내어 쓴다. 제품은 글의 철자에서 양을 읽지 않는다. `boot_banner`는 글이다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)). `alive_id`는 정수다.
- `alive_id`도 이 장의 테스트가 쓰지 않는다. [6.9절](06-script-format.md#69-흔한-실수와-메시지)의 오류 말뭉치 `cycle.hbt`가 `duts ecu_a ecu_b`의 테스트에서 `$dut.var.alive_id`를 부른다. `ecu_b`는 아래처럼 그 값을 물려받으므로 그 줄에 진단이 없다(판단 D-27). 판단 D-27 앞에는 `ecu_b`에 그 값이 없어서 `dut-value-missing`이 났다.
- `safe_order`는 `ign`과 `main`만 적는다. 목록이 빠뜨린 역할은 그 뒤에 목록이 없을 때의 차례로 안전화된다. 빠뜨린 역할 가운데 그 역할이 쓸 수 있는 동작으로 전원을 넣을 수 있는 것이 없으므로 정적 검사의 경고도 없다([7장](07-engine.md)).
- 역할을 레일이 아닌 한계에 묶을 때는 `[limit.<이름>]`(`max`, 선택 `min`)을 두고 그 역할의 `[role.<r>.limits]`에 `<한계 종류> = "<한계 이름>"`을 적는다. 이 예제의 역할은 `feeds`로 레일에 묶으므로 쓰지 않는다. `feeds`가 있는 역할은 `voltage`와 `current`를 `limits`로 다시 묶을 수 없다([hbs_bench.md](../interfaces/hbs_bench.md) 3절, 16.2절, 16.3절).
- `[image]`의 항목은 경로 글이거나 표 `{ path = "<경로>", sha256 = "<다이제스트>", base = <정수> }`다. 프로필이 `sha256`을 고정했는데 이미지의 해시가 다르면 사전 점검 오류다([7장](07-engine.md)). `base`는 이진 파일의 시작 주소이고 ELF와 Intel HEX에는 쓰지 않는다([hbs_bench.md](../interfaces/hbs_bench.md) 16.5절, [hbs_files.md](../interfaces/hbs_files.md) 22절).

`ecu_b.dut.toml`은 물려받고 다른 것만 적는다. 바꾸는 단위는 표마다 다르다([hbs_bench.md](../interfaces/hbs_bench.md) 17절).

- `[rail.<r>]`, `[limit.<n>]`, `[role.<r>]`는 그 이름의 항목을 통째로 바꾼다. `ecu_b`의 `[rail.vbat]`는 네 키를 모두 다시 적는다. 다른 레일과 역할은 물려받는다.
- `[image]`와 `[identify]`는 적은 표가 통째로 바뀐다(합치지 않는다). 뿌리의 배열(`features`, `safe_order`, `allow_unguarded`)도 통째로 바뀐다. 물려받은 기능이 빠지면 그 이름을 든 힌트 `features-dropped`가 선다.
- `[var]`은 키 단위로 합친다(판단 D-27). 가까운 층의 같은 키가 이기고 먼 층의 다른 키는 남는다. 그래서 `ecu_b`는 `boot_banner`만 적은 자기 `[var]`를 쓰고도 `ecu_a`의 `alive_id`를 물려받는다.

물려받은 안전 항목은 무장 대화상자에 출처와 함께 보인다.

```toml
schema = 1
name = "ecu_b"
extends = "ecu_a"

[rail.vbat]
nominal = "24 V"
min = "9 V"
max = "32 V"
max_current = "2 A"

[image]
app = "../build/ecu_b/app.elf"

[var]
boot_banner = "BOOT OK"
```

**시뮬레이션 모델** `duts\ecu_a.sim.toml`. 판 필드는 `schema = 1`이다. 조건은 `.hbt`의 조건 문법이고 전부 참이어야 한다. 규칙의 효과는 `draw`(입력을 몬다), `emit`(사건을 낸다), `put`(쌍둥이의 표에 쓴다)이다([hbs_bench.md](../interfaces/hbs_bench.md) 5절과 5.1절). 첫 규칙이 이 장의 첫 테스트의 배너와 전류다. 나머지는 이 장의 테스트가 기대는 보드의 신원 값, `boot_state`, RAM 표식과 [6.11절](06-script-format.md#611-시나리오)의 S1~S3이 기대는 배너와 프레임이다. 그래서 테스트는 이유가 있어서 통과한다(같은 문서 5.3절). 파일 머리의 주석 두 줄은 이 장에 싣지 않았다. 쌍둥이가 타입의 값과 다른 상태로 시작해야 하면 모델에 `[initial.<역할>]` 표를 둔다(예: `[initial.main]`의 `voltage = "30 V"`, `limit = "5 A"`. 1단계의 `board_a_foreign.sim.toml`).

```toml
schema = 1

[[rule]]
when  = ["main.output == on", "main.voltage >= 9 V", "ign.state == closed", "probe.state == running"]
after = "300 ms"
emit  = { role = "uart", line = "BOOT OK" }
draw  = { role = "main", current = "250 mA" }

# 디버거가 붙지 않은 보드도 전원과 점화가 들어오면 스스로 부팅한다(S1).
[[rule]]
when  = ["main.output == on", "main.voltage >= 9 V", "ign.state == closed", "probe.state == disconnected"]
after = "300 ms"
emit  = { role = "uart", line = "BOOT OK" }
draw  = { role = "main", current = "250 mA" }

# 보드의 신원 값. 프로필의 [identify]가 읽는다(S2).
[[rule]]
when  = []
after = "0 s"
put   = { role = "probe", table = "memory", key = "0x1FFF0000", value = "0xEC0A0001" }

# 부팅을 마치기 전의 boot_state.
[[rule]]
when  = []
after = "0 s"
put   = { role = "probe", table = "symbol", key = "boot_state", value = "0" }

# 내려받은 이미지가 돌면 RAM 표식을 쓰고, 그 뒤에 부팅을 마친다(S2, 설계 14장의 둘째 테스트).
[[rule]]
when  = ["main.output == on", "main.voltage >= 9 V", "probe.state == running", "probe.image == loaded"]
after = "400 ms"
put   = { role = "probe", table = "memory", key = "0x20000000", value = "0xCAFE0001" }

[[rule]]
when  = ["main.output == on", "main.voltage >= 9 V", "probe.state == running", "probe.image == loaded"]
after = "500 ms"
put   = { role = "probe", table = "symbol", key = "boot_state", value = "3" }

# 전원이 들어온 순간 네트워크 관리 프레임을, 100 ms 뒤에 응용 프레임 0x123을 낸다(S3).
[[rule]]
when  = ["main.output == on", "main.voltage >= 9 V"]
after = "0 s"
emit  = { role = "bus", frame = { id = "0x700", data = 'hex"01"', dlc = "1" } }

[[rule]]
when  = ["main.output == on", "main.voltage >= 9 V"]
after = "100 ms"
emit  = { role = "bus", frame = { id = "0x123", data = 'hex"0102"', dlc = "2" } }
```

**벤치** `benches\desk3.bench.toml`. 보드는 한 번에 하나만 꽂힌다. 그래서 디버거, 콘솔, CAN 배선은 공통이고, 전원과 릴레이 채널만 프로필마다 다르다. 벤치 실행은 프로필의 모든 역할이 배선되어야 시작하므로 이 장의 테스트가 쓰지 않는 `bus`도 배선한다([hbs_bench.md](../interfaces/hbs_bench.md) 20절).

```toml
schema = 1
name = "desk3"

[device.psu1]
driver  = "rigol.dp800"
address = "tcp:192.0.2.10:5555"                 # 예시 주소
expect  = { model = "DP832" }

[device.relay1]
driver  = "acme.relay8"                         # 아래의 사용자 드라이버
address = "serial:usb=FFFF:0001:EXAMPLE0001"    # COM 번호가 아니라 USB 식별로 적는다
settings = { baud = 9600, dtr = false, rts = false }

[device.t32]
driver  = "lauterbach.trace32"
address = "tcp:localhost:20000"

[device.con1]
driver  = "std.console"
address = "serial:usb=FFFF:0002:EXAMPLE0002"
settings = { dtr = false, rts = false }

[device.can1]
driver  = "std.can"
address = "serial:usb=FFFF:0003:EXAMPLE0003"

[wiring]                                        # 모든 DUT 프로필에 공통
probe = "t32"
uart = "con1"
bus = "can1"

[dut.ecu_a.wiring]
main = "psu1.ch1"
ign = "relay1.2"

[dut.ecu_b.wiring]
main = "psu1.ch2"
ign = "relay1.3"
```

**사용자 드라이버, 코드 없음** `.hbstudio\packs\acme.relay8\`.

```toml
# pack.toml
id = "acme.relay8"
version = "0.1.0"
host_api = "^1"
license = "MIT"
files = ["pack.toml", "relay8.driver.toml"]

[[driver]]
id = "acme.relay8"
implements = ["relay@1"]
groups = ["readback"]
transports = ["serial"]
descriptor = "relay8.driver.toml"
```

```toml
# relay8.driver.toml -- hbs-driver-std.exe가 돌린다
framing  = { kind = "ascii", terminator = "\r\n", reply_timeout = "200 ms" }
channels = { first = 1, count = 8 }
open_effects = ["control_lines"]                # 포트를 열 때 제어선이 바뀔 수 있다
identify = "none"                               # 이 보드는 신원을 알려 주지 않는다

[verb.close]
send = "relay on {channel}"
[verb.open]
send = "relay off {channel}"
[reading.state]
query = "relay read {channel}"
reply = "{state}"
map   = { on = "closed", off = "open" }
[safe]
send = "relay off {channel}"

[sim]                                           # hbs pack test의 바이트 단위 상대. 상태는 채널마다 따로다
per_channel = true
state = { relay = "open" }
"relay on {channel}"   = { set = { relay = "closed" } }
"relay off {channel}"  = { set = { relay = "open" } }
"relay read {channel}" = { reply = "{relay}", map = { closed = "on", open = "off" } }
```

**사용자 명령** `commands\power.hbt`. 스크립트 언어로 쓴 그룹이다.

```
group power_up
  about 정격 전압과 전류 제한을 걸고 출력을 켠 뒤 점화 릴레이를 닫는다
  param psu supply
  param sw relay
  param limit current = 2 A
  psu.set voltage=$dut.rail.vbat.nominal limit=$limit
  psu.on
  sw.close
```

코드가 필요한 명령은 매니페스트에 선언한다. 출력에 단위가 있으므로 조건과 `let`에서 바로 읽는다.

```toml
[[command]]
id = "acme.adc_read@1"
run = { interpreter = "python", args = ["adc.py"] }
params = { ch = { type = "int", range = "0 .. 7" } }
outputs = { value = { unit = "V", origin = "measured", class = "level" } }
roles = { uart = "console" }
effects = ["stimulate"]
sim = "host_only"                               # 장비에는 호스트 콜백으로만 닿는다
```

**테스트** `tests\boot.hbt`.

```
import '../commands/power.hbt'
uses supply main
uses relay ign
uses debugger probe
uses console uart

setup                                           # 파일 범위: 이 파일의 테스트들 앞에 한 번
  call power_up psu=main sw=ign limit=2A
  probe.connect
  probe.load image=$dut.image.app

teardown
  probe.halt
  ign.open
  main.off

test Boot banner and current
  about 실행을 시작한 뒤 3초 안에 부팅 메시지와 소비 전류를 확인한다
  duts ecu_a ecu_b

  step Start the target
    probe.reset mode=halt
    probe.go
      within 3 s
        expect uart.line contains $dut.var.boot_banner
        expect main.current in 0.1 A .. 0.5 A for 200 ms

test Marker in RAM
  about 부팅 뒤 메모리 표식을 확인한다
  wait until probe.var name="boot_state" == 3 timeout 5 s
  expect probe.read32 addr=0x20000000 == 0xCAFE0001
```

**일어나는 일.**

1. **정적 검사.** 레지스트리가 `psu.set`을 `supply@1`에 묶는다. `2A`는 레일의 3 A 아래다. `ecu_b`에서는 레일의 2 A와 같으므로 통과한다. `probe.load`는 `flash`를 요구하고 역할이 그것을 요구한다. `$dut.var.boot_banner`는 목록의 두 프로필에 모두 있다.
2. **시뮬레이션 실행.** `hbs run tests\boot.hbt --dut duts\ecu_a.dut.toml --simulated --out runs\`에는 벤치 파일이 필요 없다. 쌍둥이와 모델의 첫 규칙이 `probe.go` 뒤 가상 시간 300 ms에 배너를 내고, 창은 전류가 200 ms 머문 뒤 일찍 끝난다. 종료 코드는 0이고 기록의 모든 줄에 `"source":"simulated"`가 찍힌다. 시각이 있는 줄에는 모두 `"clock":"virtual"`이 붙는다.
3. **벤치 실행.** 개발자가 `desk3`을 고르고 연결한다. 릴레이 보드는 "포트를 열 때 제어선이 바뀔 수 있음"을 먼저 보이고, 채널 상태는 "알 수 없음"으로 시작한다. 무장은 한 번 한다. 대화상자는 vbat 한계, 전원의 "OVP 16 V / OCP 3 A 요청, 받아들인 값 되읽음", 릴레이 보드의 "소프트웨어 한계뿐, 신원 선언 없음", 드라이버별 검증 수준, 실제 안전 순서(`ign → main`, 그다음 목록이 빠뜨린 역할)와 최악의 안전화 시간을 보인다. 실행은 어댑터 프로세스 넷(접속점마다 하나)을 거쳐 전원 장치, 릴레이 보드, TRACE32, 콘솔을 움직인다. `main.on` 전에 엔진이 설정값을 되읽는다. `probe.load` 전에 보드 신원과 이미지 구간을 확인한다.
4. **다른 보드.** `ecu_b`는 보드를 바꿔 꽂고 DUT 프로필을 바꾼 뒤 다시 무장해서 돈다. 실행이 따로이고 기록도 따로다. 벤치 실행은 프로필 하나다. 시뮬레이션에서는 `--dut duts\ecu_a.dut.toml --dut duts\ecu_b.dut.toml`처럼 `--dut`를 두 번 주어 한 명령으로 두 프로필을 돌린다. 그때도 프로필마다 실행과 기록 폴더가 따로이고, 끝에 프로필별 요약이 붙는다([6.7절](06-script-format.md#67-판정과-실패-처리)의 프로필 축).

벤치 실행의 기록 두 줄:

```
{"k":"action","n":17,"step":{"in":"sha256:9c1e...","line":23,"path":["file","test:1","step:1"]},"verb":"probe.go","t":[1200000000,1200400000],"clock":"engine","outcome":"done","source":"bench"}
{"k":"verdict","n":23,"step":{"in":"sha256:9c1e...","line":25,"path":["file","test:1","step:1"]},"mode":"expect","window":[1200000000,4200400000],"evidence":[1500300000,1500400000],"clock":"engine","value":{"value":"BOOT OK","as":"text"},"origin":"measured","samples":1,"verdict":"pass","source":"bench"}
```

- 줄마다 `k`와 `n`이 처음이고 `source`가 마지막이다. 시각이 있는 줄에는 그 시계 `clock`이 붙는다. 멤버의 차례는 1단계의 기준 기록(`fixtures\s1\runs\`)과 같다([hbs_record.md](../interfaces/hbs_record.md) 4절).
- 판정 줄은 `clock` 다음에 값 `value`를 적는다(어느 표본의 값인지는 `hbs_record.md` 5.2절). 콘솔 줄 같은 글 값은 양도 낱말도 아니므로 `value` 곁의 멤버 `as`로 종류를 적는다: `{"value":"BOOT OK","as":"text"}`. 양과 낱말의 값은 1단계의 철자 그대로다. 이 철자의 주인은 계약 29다([hbs_record.md](../interfaces/hbs_record.md) 4.5절, [ADR 0028](../adr/0028-stage-2-contract-decisions.md)의 D).
- 경로 마디 `step:1`은 그 테스트의 첫 `step`이다. step의 마디는 2단계의 계약 25가 더했다([hbs_schema.md](../interfaces/hbs_schema.md) 8.3절).

배너가 끝내 오지 않으면 그 `expect`가 실패하고, 같은 창의 전류 판정은 따로 남고, 두 번째 테스트는 그대로 돈다(테스트는 서로 독립이다). 파일 teardown이 타깃을 멈추고 릴레이를 열고 출력을 끈다. 끝 상태표는 채널마다 확인됨 또는 지령됨(확인 불가)을 적는다. 안전 위치가 아무것도 보내지 않는 `probe`(`leave`)는 끝 상태표에 들지 않고, 안전 계획을 저장한 기록 줄이 그 위치를 이유로 적는다([3장](03-device-types.md)).

**2단계 개선: 로컬 층, 실행 묶음, 계산.** 위의 파일은 바뀌지 않는다. 아래는 그 위에 더하는 파일이다([ADR 0057](../adr/0057-local-bench-layer.md), [0058](../adr/0058-run-suites.md), [0059](../adr/0059-calc-code-commands.md)).

**벤치의 로컬 층** `benches\desk3.bench.local.toml`. 커밋하지 않는다(프로젝트의 `.gitignore`에 `*.bench.local.toml`). 이 PC의 전원 장치는 다른 주소와 시리얼이고, 콘솔은 다른 USB 직렬 변환기다. 위의 `desk3.bench.toml`(`schema = 1`)은 그대로 유효하고, 이 층이 쓴 키가 이긴다. 그 밖의 키(드라이버, 배선, 릴레이의 설정)는 공용 층의 것이다. 이 블록은 `fixtures\s11\bench_layers\example\`의 파일과 바이트로 같다.

```toml
schema = 1
bench = "desk3"

[device.psu1]
address = "tcp:192.0.2.20:5555"
expect  = { model = "DP832", serial = "EXAMPLE0102" }

[device.con1]
address = "serial:usb=FFFF:0002:EXAMPLE0102"
```

- 벤치 명령은 진단 출력 첫머리에 `hbs: 벤치 로컬 층: benches\desk3.bench.local.toml`을 쓴다. 무장 대화상자와 벤치 패널은 `psu1`의 주소와 기대 신원, `con1`의 주소를 `벤치 로컬 층`으로, 나머지를 `벤치 파일`로 보인다.
- `expect`에 `serial`을 더했으므로 신원 메모가 달라지고 안전 지문이 달라진다. 이 PC에서 처음 무장할 때 그 차이가 보인다. 주소만 바뀐 `con1`은 지문을 바꾸지 않고 장비 잠금의 키만 바꾼다.
- 팀이 주소 없이 커밋하려면 공용 층을 `schema = 2`로 두고 `address`를 뺀다. 그때 로컬 층이 없는 PC에서 그 장비는 `쓸 수 없음(주소 없음)`이고, 정적 검사와 시뮬레이션은 그대로 돈다.

**실행 묶음** `suites\nightly.suite.toml`. 두 테스트 파일을 공통 준비 한 번으로 돌리고, 실패가 나면 그 뒤를 미평가(묶음 중단)로 둔다.

```toml
schema = 1
name = "nightly"
scope = "common.hbt"
stop_on = ["fail"]
duts = ["../duts/ecu_a.dut.toml"]

[[entry]]
file = "../tests/boot.hbt"
test = ["Boot banner and current"]

[[entry]]
file = "../tests/s2_flash.hbt"
```

묶음 범위 `suites\common.hbt`는 파일 범위의 준비와 정리만 지닌다. `boot.hbt`의 파일 `setup`은 그 뒤에 돈다.

```
import '../commands/power.hbt'
uses supply main
uses relay ign

setup
  call power_up psu=main sw=ign limit=2A

teardown
  ign.open
  main.off
```

`hbs run --suite suites\nightly.suite.toml --simulated --out runs\`는 `ecu_a` 한 프로필로 기록 하나를 쓴다(묶음이 `duts`를 선언했으므로 `--dut`를 함께 주면 사용법 오류다). 묶음 정리는 준비에 들어갔으면 언제나 돈다.

**계산.** 언어는 그대로이고, 펌웨어가 말한 전압과 계측기가 잰 전압의 차를 제품 팩 `calc`의 코드 명령으로 판정한다.

```
uart.send_line text="stat?"
  within 1 s
    let line = uart.line contains "STAT"
let v_fw = call calc.capture_number text=$line pattern='VBAT=(\d+) mV' unit=mV
let v_dmm = main.voltage
let dv = call calc.abs_diff a=$v_dmm b=$v_fw
expect $dv <= 100 mV
```

- `calc.abs_diff`의 `b`는 `like:a`다: 계획이 `$v_fw`(mV)와 `$v_dmm`(V)이 같은 차원인지 보고, 출력 `dv`는 전압이다. 값은 `a`의 단위로 정확히 계산한다.
- 기록의 `command_value`와 `let` 줄은 출처 `computed`와 입력의 출처를 적는다: `a`는 측정, `b`는 그 값을 낸 `uart.line`의 측정. 결과 화면은 `계산(측정에서)`으로 보인다. 어느 입력이 지령(미확인)이었다면 판정은 판정 불가(약한 근거)다.
- 시뮬레이션에서는 `calc`의 명령이 `host_only`로 돈다. 장비에 닿지 않으므로 쌍둥이가 받는 호출은 없다.

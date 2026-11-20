# 접점 18: 프로토콜 묶음 A와 가상 시간 규약 (`hbs_wire`)

계약 18의 설명 문서다. 코드는 `crates/hbs_wire/`에, 기준 대화록은 `fixtures/s1/transcripts/`에 있다. 기록 줄의 꼴(계약 19)은 [`hbs_record.md`](hbs_record.md) 4절이 정하고, 이 크레이트는 그 꼴을 바이트로 쓰고 읽는다.

- 크레이트: `hbs_wire`. IO 계층이다. `hbs_text`, `hbs_schema`, `hbs_record`에 의존한다. 외부 크레이트는 `serde`와 `serde_json`(기능 `preserve_order`, `raw_value`)이다. `hbs_rpc`에도 `hbs_engine`에도 의존하지 않는다(정책 결정 11): 타입 있는 본문을 원문 JSON으로 바꾸고 되돌릴 뿐이고, 호스트가 그 JSON을 `hbs_rpc`에 넘긴다.
- 하는 일: 전송 필드 이름을 아는 유일한 곳이다(설계 11장 규칙 5). 묶음 A의 요청과 응답 본문, JSON-RPC 오류 객체, 기록 줄을 쓰고 읽는다. 받은 값을 선언된 타입에 대 본다. 기준 파일과 견줄 때 가리는 자리를 가린다.
- 하지 않는 일: 프로세스를 띄우거나 줄을 주고받지 않는다(`hbs_rpc`). envelope(`id`, `jsonrpc`, `method`)를 쓰지 않는다(`hbs_rpc`). 받은 것의 뜻을 정하지 않는다: 알아듣지 못한 응답을 무엇으로 기록하는지는 계약 21(`hbs_cli.md`)이 정한다. 기록 줄의 순서와 판정을 보지 않는다(`hbs_record`의 fold).
- 상태: 구현되었다(구현 꾸러미 S1-12, 별도 검토 PASS). 2절의 표면은 모두 3~9절대로 동작한다. "이 단계에 없음"을 돌려주는 갈래는 없다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 프로토콜 v1 스케치: 메서드, 멤버, 오류 종류 여섯, 수는 십진 문자열로 다닌다, `device.safe`는 "보냈다"만 말한다 | 설계 4장 "프로토콜 v1 스케치" |
| 전송 필드 이름은 `hbs_wire`에만 있다. 기준 대화록은 명세에서 손으로 쓴다 | 설계 11장 규칙 5. `AGENTS.md` 5절 |
| 손으로 쓴 기준 대화록이 규범이다. 동결은 메시지 묶음별로 한다 | 설계 4장 "버전", 12장 |
| 시뮬레이션 실행의 시계, 쌍둥이는 기다리지 않는다, 판정은 엔진 시계로 한다, 장비가 준 시각은 적기만 한다 | 설계 7장 |
| 모르는 것은 값이다, 없는 것은 없다고 보인다, 시각에는 시계 이름이 붙는다 | 설계 1장의 정직성 규칙. `architecture/quality-rules.md` FB-1, FB-2, FB-9, I7 |
| 표면, 메시지 표(3.8절), 필드 이름(3.9절), 기록 줄(3.10절), 가상 시간 규약(3.12절), 기준 대화록의 형식 | 꾸러미 S1-C 계획 3.8, 3.9, 3.10, 3.12절, 계약 18, 5장 |
| 읽기는 `device.invoke`로 하고 동작과 읽기가 한 이름 공간이다(OD-2), 시뮬레이션 세션의 모양(OD-5), 1단계 실행은 안전 계획을 저장하고 끝에 안전화한다(OD-9), 필드 이름 훑기(OD-10), 오류 객체와 두 `rejected`(OD-16), 안전 계획의 뜻(OD-33), 고정 상수(OD-40), 동결의 범위와 모르는 필드(OD-41) | 꾸러미 S1-C의 결정 |
| `peer_faults`의 응답 원문과 `detail` 글 | 계약 19의 기준 기록(`hbs_record.md` 11.1절, 14절 7) |
| 시뮬레이터 쪽의 값 변환 두 함수(`arg_from_wire`, `value_out_to_wire`): 값의 규칙을 한 곳에 둔다 | 꾸러미 S1-C 결정 9절 68 |
| 실행 중 한계 거부의 기록 꼴: 거부 항목은 값이 어긴 규칙(`rule`)을 먼저 적는다 | 계약 19(`hbs_record.md` 4.1절). 패키지 검토 A-F2의 결정, 결정 10절 77 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 16절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 12절, 13절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Origin`, `ClockName`, `TimeInterval`, `Value`, `ValueType`, `UnitTable`은 `hbs_schema`의 것, `Event`는 `hbs_record`의 것이다. `RawValue`는 `serde_json::value::RawValue`다.

```rust
pub const PROTOCOL: u32 = 1;
pub enum Known<T> { Known(T), Unrecognized(String) }
pub struct Received<T> { pub value: T, pub unknown_fields: Vec<String> }
pub struct RawJson(Box<RawValue>);                                   // Clone, Debug. PartialEq, Eq: 같은 JSON 글
impl RawJson { pub fn new(raw: Box<RawValue>) -> RawJson; pub fn get(&self) -> &str; }
pub enum WireError { NotObject, DuplicateKey { key: String }, Missing { field: &'static str },
    WrongType { field: &'static str }, Unencodable { detail: String } }

pub mod device {
    pub enum Method { Initialize, DeviceOpen, DeviceSafePlan, DeviceInvoke, DeviceSafe, DeviceClose, Shutdown, SimAdvance } // + Copy, Hash
    #[non_exhaustive] pub enum MessageClass { Urgent, Normal }                                                         // + Copy
    impl Method { pub const ALL: [Method; 8]; pub fn as_str(&self) -> &'static str; pub fn parse(text: &str) -> Option<Method>;
        pub fn class(&self) -> MessageClass; }
    pub trait Body: Sized {
        fn encode(&self) -> Result<Box<RawValue>, WireError>;
        fn decode(raw: &RawValue) -> Result<Received<Self>, WireError>;
    }
    pub struct PeerInfo { pub name: String, pub version: String }
    pub struct Initialize { pub protocol: u32, pub host: PeerInfo, pub manifest_sha256: String }
    pub struct Initialized { pub protocol: u32, pub adapter: PeerInfo, pub manifest_sha256: String }
    pub enum OpenMode { Normal, SafeOnly }                                                       // + Copy, as_str, parse
    pub struct DeviceOpen { pub instance: String, pub driver: String, pub address: String, pub unit: Option<String>,
        pub settings: RawJson, pub target: Option<RawJson>, pub mode: Known<OpenMode>, pub deadline_ms: u64 }
    pub struct Endpoint { pub id: String, pub type_id: String, pub groups: Vec<String>, pub channels: Vec<String>, pub ratings: RawJson }
    pub struct DeviceOpened { pub device: String, pub identity: Option<RawJson>, pub endpoints: Vec<Endpoint>, pub sent: Vec<String> }
    pub struct SafePlanEntry { pub endpoint: String, pub channel: String, pub target: String, pub delay_ms: u64, pub grace_ms: u64 }
    pub struct SafePlan { pub device: String, pub revision: u64, pub plan: Vec<SafePlanEntry> }
    pub struct SafePlanStored { pub stored: u64 }
    pub struct ArgValue { pub value: String, pub unit: Option<String> }
    pub struct Invoke { pub device: String, pub endpoint: String, pub call: String, pub verb: String, pub channel: Option<String>,
        pub args: Vec<(String, ArgValue)>, pub deadline_ms: u64 }
    pub enum Outcome { Done, Rejected, Failed }                                                  // + Copy, as_str, parse
    pub struct ValueOut { pub value: RawJson, pub unit: Option<String>, pub origin: Known<Origin>, pub t: TimeInterval,
        pub clock: Known<ClockName> }
    pub struct Invoked { pub outcome: Known<Outcome>, pub values: Vec<(String, ValueOut)> }
    pub struct Safe { pub device: String, pub deadline_ms: u64 }
    pub struct SafeChannel { pub endpoint: String, pub channel: String, pub commanded: bool }
    pub struct SafeDone { pub channels: Vec<SafeChannel> }
    pub struct Close { pub device: String }
    pub struct Empty {}
    pub struct SimAdvance { pub to_ns: u64 }
    pub struct SimAdvanced { pub delivered_through_ns: u64 }
    pub enum ErrorKind { NotSent, Rejected, OutcomeUnknown, Io, Unsupported, OutOfRange }      // + Copy
    impl ErrorKind { pub const ALL: [ErrorKind; 6]; pub fn code(&self) -> i64; pub fn as_str(&self) -> &'static str;
        pub fn parse(text: &str) -> Option<ErrorKind>; }
    pub struct ErrorData { pub kind: Known<ErrorKind>, pub detail: Option<String> }
    pub struct ErrorObject { pub code: i64, pub message: String, pub data: ErrorData }
    // impl Body: Initialize, Initialized, DeviceOpen, DeviceOpened, SafePlan, SafePlanStored, Invoke, Invoked,
    //            Safe, SafeDone, Close, Empty, SimAdvance, SimAdvanced, ErrorObject
    pub enum ValueFault { NotOfType { raw: String }, UnitUnknown { symbol: String }, UnitMissing }
    pub fn value_to_wire(value: &Value) -> Result<ArgValue, WireError>;                         // 호스트: 보낼 인자
    pub fn value_from_wire(raw: &ValueOut, expected: &ValueType, units: &UnitTable) -> Result<Value, ValueFault>; // 호스트: 받은 값
    pub fn arg_from_wire(raw: &ArgValue, expected: &ValueType, units: &UnitTable) -> Result<Value, ValueFault>;   // 시뮬레이터: 받은 인자
    pub fn value_out_to_wire(value: &Value, origin: Origin, t: TimeInterval, clock: ClockName)
        -> Result<ValueOut, WireError>;                                                        // 시뮬레이터: 답할 값
    pub const MASKED_TRANSCRIPT_FIELDS: [&str; 2] = ["host.version", "adapter.version"];
    pub fn mask_transcript_line(line: &str) -> Result<String, WireError>;
}
pub mod record {
    pub const MASKED_HEADER_FIELDS: [&str; 4] = ["tool.version", "run", "started_utc", "inputs[].path"];
    pub const MASK: &str = "*";
    pub fn encode_line(event: &Event) -> Result<String, WireError>;
    pub fn decode_line(line: &str) -> Result<Received<Event>, WireError>;
    pub fn mask_header(line: &str) -> Result<String, WireError>;
}
```

계획의 표면에 `ErrorKind::ALL`과 파생 trait을 더했다(16절 1). 시뮬레이터 쪽의 값 변환 두 함수 `arg_from_wire`와 `value_out_to_wire`를 더했다(16절 13).

- 오류 열거에는 `Display`가 없다. 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 가진다(꾸러미 S1-C 결정 6절 5번).

## 3. 묶음 A의 메시지

전송은 `hbs_rpc`의 줄 단위 JSON-RPC 2.0이고 자식의 stdio다. 요청은 호스트가 어댑터에 보낸다. 묶음 A에는 어댑터가 호스트에 보내는 메시지가 없다. 본문은 요청의 `params`, 응답의 `result`, 또는 응답의 `error`다. 멤버는 아래 표의 순서로 쓴다. 그 순서가 구조체 필드의 순서다. `?`가 붙은 멤버는 `None`일 때 없다.

| 메서드 | `params` (구조체) | `result` (구조체) | 칸 |
|---|---|---|---|
| `initialize` | `protocol`, `host` {`name`, `version`}, `manifest_sha256` (`Initialize`) | `protocol`, `adapter` {`name`, `version`}, `manifest_sha256` (`Initialized`) | 일반 |
| `device.open` | `instance`, `driver`, `address`, `unit`?, `settings`, `target`?, `mode`, `deadline_ms` (`DeviceOpen`) | `device`, `identity` (객체 \| `null`), `endpoints` [{`id`, `type`, `groups`, `channels`, `ratings`}], `sent` (`DeviceOpened`) | 일반 |
| `device.safe_plan` | `device`, `revision`, `plan` [{`endpoint`, `channel`, `target`, `delay_ms`, `grace_ms`}] (`SafePlan`) | `stored` (`SafePlanStored`) | 일반 |
| `device.invoke` | `device`, `endpoint`, `call`, `verb`, `channel`?, `args` {이름: {`value`, `unit`?}}, `deadline_ms` (`Invoke`) | `outcome`, `values` {이름: {`value`, `unit`?, `origin`, `t`, `clock`}} (`Invoked`) | 일반 |
| `device.safe` | `device`, `deadline_ms` (`Safe`) | `channels` [{`endpoint`, `channel`, `commanded`}] (`SafeDone`) | 긴급 |
| `device.close` | `device` (`Close`) | `{}` (`Empty`) | 일반 |
| `shutdown` | `{}` (`Empty`) | `{}` (`Empty`) | 일반 |
| `sim.advance` (시뮬레이터 호스트만) | `to_ns` (`SimAdvance`) | `delivered_through_ns` (`SimAdvanced`) | 일반 |
| 오류 응답(어느 메서드든) | | `error` = {`code`, `message`, `data` {`kind`, `detail`?}} (`ErrorObject`) | |

- **JSON 타입.** `protocol`, `deadline_ms`, `revision`, `stored`, `delay_ms`, `grace_ms`, `to_ns`, `delivered_through_ns`와 `t`의 ns는 JSON의 음 아닌 정수다(`u32`나 `u64`의 범위). `code`는 JSON 정수다. 양의 수는 십진 문자열이다. `commanded`는 JSON 참거짓이다. `groups`, `channels`, `sent`는 문자열의 배열이고 `sent`의 원소는 장비에 쓴 바이트의 16진 글(소문자, 쓰기 하나에 하나)이다. `settings`, `target`, `identity`, `ratings`는 모양을 정하지 않은 JSON이다(`RawJson`, 12절). `settings`, `target`, `ratings`는 JSON 타입을 보지 않는다. `identity`는 객체이거나 `null`이다: 없으면 `null`이고, 읽을 때 그 밖의 값은 `WrongType { field: "identity" }`, 쓸 때 객체가 아닌 `Some`은 `Unencodable`이다(`Some(null)`은 다시 읽으면 `None`이 되기 때문이다).
- **`Endpoint::type_id`**는 멤버 `type`이다. `TypeId`의 글(`supply@1`)이고 이 크레이트는 해석하지 않는다.
- **`args`와 `values`**는 객체다. 멤버의 순서가 `Vec`의 순서다. 같은 이름이 둘이면 `DuplicateKey`다.
- **값의 `t`**는 `[ns, ns]` 또는 `[null, ns]`다. `null`은 이른 쪽 경계를 모른다는 것(`TimeInterval::earliest`의 `None`)이다. 다른 모양은 `WrongType`이다. 두 끝의 크기 순서는 보지 않는다. 받은 대로 옮긴다.
- **읽기**는 `device.invoke`다. `verb`가 읽기의 이름이고 `args`는 `{}`이며, 응답의 `values`가 필드마다 하나를 가진다(OD-2). 동작의 응답은 `values`가 `{}`다.
- **오류 객체**(OD-16). `kind`는 `not_sent rejected outcome_unknown io unsupported out_of_range` 가운데 하나다(설계 4장). `code`는 종류마다 정해져 있고(그 순서로 1~6, `ErrorKind::code`), `message`는 종류의 철자다. 그래서 오류 줄도 바이트로 정확하고 아무도 자유 글에서 뜻을 읽지 않는다. 자유 글은 `detail`에 있다. 읽을 때 `code`와 `message`는 받은 그대로 두고 뜻은 `data.kind`만 가진다. 오류 `rejected`는 장비에 닿기 전에 거절했다는 것이고, 응답 `outcome`의 `rejected`는 장비가 거절로 답했다는 것이다.
- **안전 계획의 뜻**(OD-33). `target`은 그 타입(뒤에는 역할)이 선언한, 안전 상태에 이르는 동작의 이름이다. `delay_ms`는 계획을 실행하기 시작한 때부터 센다. `grace_ms`는 끊을 수 없는 동작이 진행 중일 때 먼저 계속하게 둘 시간이다. `revision`은 장치마다 저장할 때 하나씩 오르고, 저장된 것보다 크지 않은 판은 오류 `out_of_range`다.
- **`device.safe`의 응답**은 채널마다 그 계획의 동작을 보냈는지(`commanded`)만 말한다. 도달은 엔진이 확인 읽기로 본다(설계 4장).
- **칸.** `Method::class`: `device.safe`는 긴급, 나머지는 일반이다(계약 20의 `Lane`).
- **envelope.** 키와 그 순서는 `hbs_rpc`가 쓰는 대로다. `hbs_rpc`는 envelope 키를 바이트 순서로 정렬해 쓴다. 요청은 `id`, `jsonrpc`, `method`, `params`, 정상 응답은 `id`, `jsonrpc`, `result`, 오류 응답은 `error`, `id`, `jsonrpc`다(16절 3). 요청 id는 연결마다 `rpc:1`, `rpc:2`, ...다(`hbs_rpc.md`).

## 4. 값

값의 규칙은 이 절 하나에 있다. 호스트(`hbs_cli`)는 인자를 보내고(`value_to_wire`) 답의 값을 받는다(`value_from_wire`). 시뮬레이터 호스트(`hbs_simhost`)는 인자를 받고(`arg_from_wire`) 답의 값을 보낸다(`value_out_to_wire`). 같은 철자를 양쪽이 같은 함수 묶음으로 읽고 쓴다.

- **보낼 때** `value_to_wire`: 양은 `Decimal`의 표준 글(`hbs_schema.md` 3.2절: 쓴 자릿수를 지킨다)과 단위 기호, 정수는 부호 있는 십진 글, 낱말과 글은 그 글자다. `unit`은 양에만 있다. `Bool` 인자는 이 판에 철자가 없다(`ArgValue::value`가 문자열이다): `Unencodable`.
- **받을 때** `value_from_wire(raw, expected, units)`: 선언된 타입에 대 본다. 받은 값이 `Value`가 되는 곳은 이 함수와 `arg_from_wire` 둘이고 규칙은 같다.
  - `Quantity(d)`: `value`가 십진 문자열이고 `unit`이 있어야 한다. 이 차례로 본다: 문자열이 아니면 `NotOfType`, `unit`이 없으면 `UnitMissing`, 기호가 `units`에 없거나 차원이 `d`가 아니면 `UnitUnknown { symbol }`, 수가 아니면 `NotOfType`다. 수는 부동소수를 거치지 않는다. 단위를 바꾸지 않는다: 받은 단위 그대로의 양이다.
  - 수의 철자는 `Decimal::parse`의 문법이다(`hbs_schema.md` 3.2절). `Int`는 그 문법에서 소수부가 없는 수다: `1.0`, `007`, `1e3`은 `NotOfType`이다. 장비 쪽(이 함수와 `arg_from_wire`)은 양과 정수에서 표준 글이 아닌 철자도 그 문법대로 값으로 읽는다: 어댑터가 답한 `+12`는 값 12다. 호스트가 그 양을 기록 줄에 적으면 기록은 그 값의 표준 글(`12`)을 가진다(1단계 기록 줄은 양과 낱말만 담는다, `hbs_record.md` 4.5절). 수는 같고, 답의 철자만 기록에 남지 않는다. 기록 줄을 읽을 때는 표준 글만 받는다(8절 "값.")(꾸러미 S1-C 결정 14절의 2).
  - `Int`: 십진 문자열, `unit` 없음. `Bool`: JSON 참거짓, `unit` 없음. `Text`: 문자열, `unit` 없음.
  - `Enum(words)`: 문자열이고 `words` 가운데 하나다. 목록 밖의 낱말은 `NotOfType`이다.
  - 그 밖의 모든 어긋남(다른 JSON 타입, 있어서는 안 되는 `unit`)은 `NotOfType { raw }`다. `raw`는 받은 `value`의 JSON 글 그대로다.
- `value_from_wire`는 출처와 시각을 보지 않는다. 출처가 타입의 천장보다 높은지, 이 판이 모르는 출처나 시계인지는 호스트가 본다(계약 21).
- **받은 인자** `arg_from_wire(raw, expected, units)`(시뮬레이터 쪽): `device.invoke`의 인자 하나를 그 동작이 선언한 인자의 타입에 대 본다. 규칙은 "받을 때"와 같고, 인자의 `value`(언제나 문자열)와 `unit`에 댄다. 양은 십진 문자열과 `units`의 같은 차원 기호(`UnitMissing`, `UnitUnknown { symbol }`, `NotOfType`), 정수는 십진 문자열, 열거는 목록 안의 낱말, 글은 그대로이고 `unit`이 없어야 한다. `Bool` 인자는 이 판에 전송 철자가 없으므로(위 "보낼 때") 어떤 인자도 `NotOfType`이다. `NotOfType`의 `raw`는 인자 `value`의 JSON 글(따옴표가 붙은 문자열)이다. 단위와 자릿수를 바꾸지 않는다: `12000 mV`는 `12000 mV`인 양이다.
- **답할 값** `value_out_to_wire(value, origin, t, clock)`(시뮬레이터 쪽): 값 하나를 `ValueOut`으로 짓는다. `value`는 "보낼 때"의 철자를 JSON 문자열로 쓴 것(양은 `Decimal`의 표준 글, 정수는 부호 있는 십진 글, 낱말과 글은 그 글자)이고 `Bool`만 JSON 참거짓이다. `unit`은 양의 단위 기호이고 양에만 있다. `origin`과 `clock`은 `Known::Known`으로, `t`는 받은 그대로 담는다. 실패는 JSON 글을 지을 수 없을 때의 `Unencodable { detail }`뿐이다. 선언된 타입의 값 `v`마다 `value_from_wire(&value_out_to_wire(v, ..)?, 타입, units) == Ok(v)`다.

## 5. 받은 것을 버리지 않는다

- **읽는 글.** 하나의 JSON 객체이고 그 뒤에 다른 것이 없어야 한다. 아니면 `NotObject`다. 객체와 배열이 겹치는 깊이에는 코드 상수 상한 `MAX_DEPTH` = 128이 있고(`serde_json`의 재귀 한도와 같다), 더 깊은 글도 `NotObject`다. 읽기가 스택을 다 쓰지 않게 하려는 것이다. 뜻 없는 공백은 받는다(남의 어댑터는 공백을 쓸 수 있다). 쓰는 글에는 공백이 없다. 예외는 `RawJson` 멤버다: 받은 글 그대로 쓰므로 그 안의 공백도 그대로다(10절 2).
- **같은 키.** 한 객체에 같은 키가 둘이면 어느 깊이든 `DuplicateKey { key }`이고 아무 값도 고르지 않는다(FB-9). 불투명한 멤버(`settings` 같은 `RawJson`)와 모르는 멤버의 안쪽도 그렇다. 겹친 키가 여럿이면 글에서 먼저 나온 것을 든다.
- **없는 멤버, 틀린 타입.** 필요한 멤버가 없으면 `Missing { field }`, JSON 타입이 틀리거나 그 타입이 담을 수 없는 글(이름, 다이제스트, 십진수, 단위 기호, 시각, 범위 밖의 정수)이면 `WrongType { field }`이다. `field`는 실패한 층의 멤버 이름이다(FB-1): `host.version`이 없으면 `Missing { field: "version" }`이다. 이름을 보내는 쪽이 정하는 객체(`args`, `values`)의 원소가 객체가 아니거나 키가 이름이 아니면 `args`나 `values`이고, 배열 원소가 틀리면 그 배열 멤버의 이름이다.
- **모르는 철자.** `mode`, `outcome`, `origin`, `clock`, 오류의 `kind`에 이 판이 모르는 철자가 오면 `Known::Unrecognized(원문)`으로 지닌다. 아는 값이 대신하지 않는다(FB-2). 모르는 철자를 지니는 것은 묶음 A의 이 다섯 멤버뿐이다. 기록 줄의 라벨에는 그 자리가 없다(8절, `hbs_record.md` 4.3절).
- **모르는 멤버.** 아는 객체에 모르는 멤버가 있으면 오류가 아니라 `Received::unknown_fields`에 이름을 받은 순서로 적는다. 중첩된 객체의 멤버는 읽은 객체에서의 경로를 점으로 이어 적는다(`values.amps.quality`, `data.errno`, 배열 원소는 0부터의 번호: `endpoints.0.extra`). `value`에는 그것이 들지 않는다. 그래서 그런 줄은 다시 쓰면 같은 바이트가 아니다. `RawJson` 멤버의 안쪽은 모양이 없으므로 모르는 멤버가 없다.
- **받은 뒤.** 계약 21이 정한다: 1단계에서는 모르는 철자, 모르는 멤버, 타입에 맞지 않는 값이 모두 "알아듣지 못함"이고 그 호출의 결과는 알 수 없음이며 받은 원문이 기록된다(OD-41, `hbs_record.md` 5.4절).
- **수.** 양은 문자열로만 다니므로 부동소수를 거치지 않는다. 정수 멤버의 `1.0`, `1e3`, 음수, 범위 밖은 `WrongType`이다.

## 6. 가상 시간 규약 (계획 3.12절)

1. 가상 시계는 엔진의 것이다. `hbs-sim.exe`가 시작할 때 0이고 `sim.advance`로만 움직인다.
2. `to_ns`는 절대 시각이고 지금의 가상 시각보다 작지 않다. 작은 값은 오류 `out_of_range`이고 아무것도 바꾸지 않는다. 호스트는 0만큼의 `sim.advance`를 보내지 않는다.
3. 시뮬레이터는 답하기 전에 `to_ns` 이하(같은 시각 포함)의 모든 규칙 활성화와 해제를 시각 순서로 적용한다. `delivered_through_ns`는 `to_ns`와 같다. (묶음 B가 더한다: `to_ns`까지의 모든 사건을 답보다 먼저 전한다.)
4. `device.invoke`는 시간을 움직이지 않는다. 그 값의 `t`는 [지금, 지금], `clock`은 `virtual`이다.
5. 시뮬레이션 실행에서 엔진 시계는 가상 시계다. 호스트는 `Effect::WaitUntil { at }`을 `sim.advance { to_ns: at }` 하나로 바꾸고, 답을 받은 뒤 `Input::TimeReached { now: at }`을 준다. 호스트는 시험 시간만큼 자지 않는다.
6. `deadline_ms`는 어댑터가 요청을 받은 때부터 실제 시간으로 잰다. 쌍둥이는 기다리지 않으므로 `hbs-sim.exe` 안에서 지나지 않는다. 시뮬레이션 실행에서 호출을 묶는 것은 호스트가 실제 시간으로 보는 시뮬레이터의 살아 있음이다: 호스트 한도 `sim_reply` 안에 답이 오지 않으면 `Input::PortLost`다. 그 한도는 `hbs_cli`의 상수이고 이유를 함께 적는다(ST-3, OD-40).
7. 같은 입력과 같은 요청 순서는 바이트로 같은 답을 준다. 시뮬레이터는 벽시계도 난수도 쓰지 않는다.

## 7. 시뮬레이션 세션 (OD-5, OD-9, OD-40)

1단계의 시뮬레이션 실행은 이 모양이다. 기준 대화록이 바이트로 고정한다.

- **순서.** `initialize`, 역할마다 `device.open`, 역할마다 `device.safe_plan`(판 1, 채널마다 항목 하나, `target`은 타입의 안전 동작, 지연 0), 테스트의 호출(`device.invoke`, `sim.advance`), 끝의 안전화(역할마다 `device.safe`와 확인 읽기), 역할마다 `device.close`, `shutdown`.
- **열기.** 계획의 역할마다 `device.open` 하나: `instance` = 역할 이름, `driver` = `sim`, `address` = `sim:<역할>`, `settings` = `{}`, `mode` = `normal`, `unit`과 `target`은 없다. 답은 `device` = `d<k>`(열린 순서로 1부터), `identity` = `null`, 끝점 하나 {`id`: `twin`, `type`: 타입 id, `groups`: `[]`, `channels`: [`1`], `ratings`: `{}`}, `sent` = `[]`다.
- **그 뒤의 호출**은 모두 `endpoint` = `twin`, `channel` = `1`이다.
- **`call`**은 엔진의 `CallSerial`의 글 `c<n>`이다. 가드가 통과시킨 호출마다 1부터 하나씩 오른다. 가드가 거부한 호출은 번호를 받지 않고 요청도 없다. `device.safe`는 호출 번호가 없다(엔진의 `Effect::Safe`).
- **`manifest_sha256`**은 양쪽 모두 레지스트리 다이제스트(계획 3.11절)의 16진 64자이고 `sha256:`가 없다.
- **고정 글**(OD-40): `host.name` = `hbs`, `adapter.name` = `hbs-sim`. 모든 `deadline_ms`는 `hbs_cli`의 상수 `CALL_DEADLINE_MS` = 5000이다. `version`은 빌드마다 다르므로 견줄 때 가린다(9.3절).
- **답의 시각.** 쌍둥이의 모든 값은 `t` = [지금, 지금], `clock` = `virtual`이다.

## 8. 기록 줄

`record::encode_line`과 `decode_line`이 `Event` 하나와 `run.jsonl`의 한 줄을 서로 바꾼다. 줄의 꼴은 `hbs_record.md` 4절이 정한다: 키는 `k`, `n`, 줄 종류의 표 순서, 마지막에 `source`이고, 공백이 없고, 줄 끝은 쓰지 않는다. 그 꼴에 더해 이 크레이트가 지키는 것:

- **두 쪽의 대응.** `k`는 `EventBody`의 갈래다(`header refused fault safe_plan enter leave action read wait verdict safe end_state tail`). `verb`와 `reading`은 `<역할>.<이름>`이고, 읽을 때 첫 `.`에서 나눈다(이름에는 `.`이 없다). `step`의 `in`, `dut.in`, `sim_model.in`, `inputs[].in`은 `input` 필드다. `roles[].type`은 `RoleRef::type_id`의 글이다. `refused`의 `line`과 `column`은 `position`, `range`는 [시작, 끝]이다. `verdict`와 `reason`은 `Verdict::kind`와 `Verdict::reason`이고 읽을 때 `Verdict::from_parts`다.
- **동작 줄의 결과.** `ActionOutcome::Issued(o)`는 `outcome` = `o`의 철자다. `Refused(e)`는 `outcome` = `refused`, `error` = `e.as_str()`이고, `LimitRefused`는 `refusal`에 거부 항목(`LimitRefusal`, 아래)을, `LimitUnbound`는 `refusal`에 {`limit_kind`, `from`}을, `PreconditionUnverified`는 `precondition` {`reading`, `cause`}를, `EffectRefused`는 `detail` {`kind`: 효과 등급의 철자}를 쓴다. 거부된 동작의 `ActionEvent::detail`이 `Some`이면 `Unencodable`이다(`hbs_record.md` 4.6절). 읽을 때 `effect_refused`가 아닌 거부에 `detail`이 있으면 `WrongType`이다.
- **거부 항목**(`hbs_record.md` 4.1절). `LimitRefused`의 항목마다 먼저 `rule`(`LimitRule::as_str`)이고 그 뒤는 그 규칙의 멤버만이다: `above_max`는 {`rule`, `limit`, `limit_kind`, `bound`, `got`, `from`}(뒤의 다섯은 한계 항목 그대로), `negative`는 {`rule`, `limit_kind`, `got`, `from`}(`got`은 양), `incomparable`은 {`rule`, `limit_kind`, `got`, `from`}(`got`은 양이나 낱말). `negative`와 `incomparable`에는 어기지 않은 한계의 `limit`과 `bound`가 없다. 읽을 때 `rule`을 먼저 읽고(`LimitRule::parse`), 모르는 철자는 `WrongType { field: "rule" }`, 그 규칙의 멤버가 빠지면 `Missing { field }`, 그 규칙에 없는 멤버(`negative`의 `bound` 같은 것)는 다른 모르는 멤버처럼 `unknown_fields`에 경로로 적는다(`refusal.0.bound`). `incomparable`의 `got`은 아래 값의 규칙으로 읽는다(`unit`이 있으면 양, 없으면 낱말). 하한 미만의 `below_min`과 정적 진단의 `exceeded`는 한계 항목 그대로이고 `rule`이 없다. 기준: `foreign_setpoint.run.jsonl` 5줄(`above_max` 둘), 기록 `variants.lines`의 `n` 45(`negative`와 `incomparable`).
- **값.** 양은 {`value`: 십진수의 표준 글, `unit`: 기호}, 낱말은 {`value`: 낱말}이다. `Int`, `Bool`, `Text` 값은 `Unencodable`이다(`hbs_record.md` 4.5절). 읽을 때 `unit`이 없으면 낱말(`Name`)로, 있으면 제품 단위 표(`UnitTable::product()`)의 그 기호로 읽는다. 표에 없는 기호는 `WrongType { field: "unit" }`이다. 팩이 단위를 더하는 계약(24, 26)이 이 규칙을 넓힌다. 읽을 때 `value`가 `Decimal`의 표준 글(`Display`가 내는 글)이 아니면, 예를 들어 `+12`, `-0`, `-0.0`이면, 문법에 맞지 않는 수와 같이 `WrongType { field: "value" }`다. 그래서 받아들인 십진수는 같은 글로 다시 쓰인다. `1.50`은 표준 글이다(`scale` 2). 인자, 읽은 값, 한계 항목과 거부 항목의 `bound`와 `got`, `below_min`, 진단의 `exceeded`, 판정의 `value`가 모두 이 규칙을 지난다.
- **없음은 없다.** `?`가 붙은 멤버는 할 말이 없으면 쓰지 않는다. 쓸 때 `Option`의 `None`과 빈 `below_min`은 멤버가 없는 것이다. 읽을 때 그런 멤버를 빈 값(`[]`, `{}`, `""`)으로 쓴 줄은 그 멤버 이름의 `WrongType`이다. 모든 `?` 멤버가 그렇다: `args`, `below_min`, `values`, `detail`, `text`, `refusal`, `precondition`, `exceeded`, 판정의 `value`, 읽기의 `step`, 값의 `unit`. `read`의 `values`는 `outcome`이 `done`일 때만 있고 다른 결과에 값이 있으면 `Unencodable`이다. `safe`의 `channels`는 언제나 있다.
- **시각과 시계.** 시각 멤버(`t`, `at`, `window`, `evidence`)가 하나라도 있는 줄에만 `clock`이 있다. 쓸 때 어긋나면(시각이 있는데 `clock`이 `None`, 또는 그 반대) `Unencodable`, 읽을 때 어긋나면 `Missing { field: "clock" }`이나 `WrongType { field: "clock" }`이다. `evidence`와 읽은 값의 `t`만 이른 쪽에 `null`을 받는다.
- **모르는 철자.** 기록 줄의 라벨(`k`, `source`, `clock`, `outcome`, `cause`, `scope`, `flow`, `rule` 같은 닫힌 표, `hbs_record.md` 4.3절)에 이 판이 모르는 철자가 오면 그 멤버의 `WrongType { field }`다. 기록 줄에는 `Known` 자리가 없다.
- **배제된 멤버.** 결과나 오류가 배제하는 멤버가 있는 줄은 읽을 때 그 멤버의 `WrongType`이다: `effect_refused`가 아닌 거부의 `detail`, 발행된 동작(`Issued`)의 `error`·`refusal`·`precondition`, 그 멤버를 갖지 않는 오류의 `refusal`과 `precondition`, `effect_refused`의 `detail.text`, `done`이 아닌 `read`의 `values`. 거부 항목 안에서 다른 규칙의 멤버는 위 "거부 항목"대로 `unknown_fields`다.
- **멤버 순서.** 읽을 때는 멤버의 순서를 보지 않는다. 쓸 때의 순서는 고정이다.
- **쓰지 않는 것.** `encode_line`이 `Unencodable`로 거절하는 것은 다시 읽으면 같은 값이 되지 않는 값이다: 시각과 시계의 어긋남, `done`이 아닌 읽기의 값, 거부된 동작의 `detail`, `Int`·`Bool`·`Text` 값, 항목이 없는 `limit_refused`와 `limit_unbound`, 빈 `detail.text`, 이름이 같은 인자나 값 둘, 단위가 제품 단위 표의 그 기호의 단위가 아닌 양(읽을 때 제품 표로 읽기 때문이다). 본문의 `encode`도 같은 뜻으로 거절한다: 이 판이 아는 철자를 `Known::Unrecognized`로 든 값, 이름이 같은 인자나 값 둘, 객체가 아닌 `identity`(3절).
- **계약 29c의 타입(S2-C2 행 d3).** `hbs_record`가 넓힌 철자 표(`InputKind`, `ScopeKind`, `Flow`, `ReadCause`, `Mode`, `hbs_record.md` 4.3절)는 그 표로 쓰고 읽는다. 단계 경로는 `ScopeSeg`의 일곱 마디를 모두 쓰고 읽는다(`hbs_record.md` 4.1절, S2-C 결정 11절과 12절의 1). 계약 29c의 새 줄 종류와, 무엇을 담은 새 멤버(머리의 `packs`와 `units`, 제목이 없거나 `iter`가 있는 `enter`, `leave`의 `reason`, 엔진이 푼 동작, 읽기의 `args`, `late`가 없거나 맞은 `wait`, 판정의 `hold`, `through`, `notes`)는 `Unencodable`이다: 담은 것을 바이트에서 빠뜨리지 않는다. 읽을 때 그런 멤버는 모르는 멤버이고, 새 줄 종류는 `k`의 `WrongType`이다. 그 줄과 멤버, `as`가 붙은 값의 본문은 S2-N12다(`hbs_record.md` 4.2절 끝, 4.5절).
- **같은 바이트.** `encode_line(decode_line(줄).value) == 줄`이 기준 기록과 `variants.lines`의 모든 줄에서 성립한다. 기록 줄에 모르는 멤버가 있으면 `unknown_fields`에 적는다(5절). 기록을 읽는 쪽(`hbs_run_store`)이 그것을 받지 않는다.
- **머리 가림** `mask_header(line)`: `k`가 `header`인 줄에서 `MASKED_HEADER_FIELDS`의 네 자리(`tool.version`, `run`, `started_utc`, 모든 `inputs[].path`)의 값을 글 `"*"`로 바꾸고 다른 바이트는 그대로 둔다. 정한 자리의 값이 문자열이 아니어도 바꾼다. 다른 줄은 그대로 돌려준다. JSON 객체가 아닌 줄은 `NotObject`다. 같은 키가 둘인 줄은 `DuplicateKey`다: 어긋남 없이 읽을 수 없는 줄은 가리지도 그대로 돌려주지도 않는다(그대로 돌려주면 가릴 머리 멤버가 가려지지 않은 채 남을 수 있다). 그 밖의 무엇도 가리지 않는다(TS-15, 계획 5장 규칙 7).

## 9. 기준 대화록 (주인: 계약 18)

`fixtures/s1/transcripts/`. `.gitattributes`의 `* -text` 아래에서 바이트 그대로다. 모두 ASCII(UTF-8), LF, BOM 없음, 끝 줄바꿈 하나, 탭·빈 줄·줄 끝 공백이 없다. 손으로 썼고 제품 코드가 만든 것을 옮기지 않았다(15절).

### 9.1 세션 `<id>.transcript`

- **형식.** 1줄은 `hbs-transcript 1 bundle A`다. 그다음 한 줄에 메시지 하나: `> ` + 호스트가 쓰는 요청 줄, `< ` + 어댑터가 쓰는 응답 줄. `! exit <code>` 줄은 재생 상대에게 거기서 그 코드로 끝나라는 지시다(`hbs_testkit.md` 6.2절). 요청 하나에 응답 하나이고, 응답의 `id`는 바로 위 요청의 것이다. 요청 id는 `rpc:1`부터 하나씩 오른다. 이 파일은 그대로 재생 상대의 대본이다.
- **목록.**

| id | 줄 | 누가 답하나 | 무엇 |
|---|---|---|---|
| `pass` | 77 | 시뮬레이터 | 계획 1.3절의 `pass`. 호출 21, 창의 `sim.advance` 10과 `wait`의 하나 |
| `fail_current` | 87 | 시뮬레이터 | `expect`가 창 끝까지 성립하지 않는다. 창의 순간마다 두 줄을 읽는다(호출 27) |
| `fail_teardown` | 87 | 시뮬레이터 | 둘째 테스트가 시각 0에서 다시 시작하고, 끌어쓰기는 그 `on`의 300 ms 뒤에 나타난다(호출 26) |
| `foreign_setpoint` | 21 | 시뮬레이터 | 사전 조건 읽기가 30 V와 5 A를 받는다. `on`의 `device.invoke`가 없다 |
| `no_verdict` | 25 | 시뮬레이터 | 5 V 설정, `wait 100 ms`의 `sim.advance` 하나 |
| `sim_faults` | 21 | 시뮬레이터 | 시뮬레이터 자신이 주는 오류 넷(아래) |
| `peer_faults` | 39 | 재생 상대 | `peer_faults.hbt`의 열 테스트(`hbs_record.md` 11.1절)와 끝의 `commanded` 거짓 |
| `sim_lost` | 15 | 재생 상대 | `pass`를 첫 창 표본의 요청까지 따르고 `! exit 1` |

- **`sim_faults`**(시뮬레이터 호스트의 시험, S1-14가 `hbs_rpc::connect_device`로 요청을 하나씩 보낸다): 열고 안전 계획을 저장한 뒤 차례로 묶음 A에 없는 메서드 `device.subscribe`(`params` `{}`) → `unsupported`, `sim.advance` 100 000 000 → 정상, `sim.advance` 99 999 999 → `out_of_range`, 타입에 없는 멤버 `trip`의 `device.invoke` → `unsupported`, 판 1을 다시 저장하는 `device.safe_plan` → `out_of_range`, 그리고 닫는다. 네 오류에는 `detail`이 없다(16절 5).
- **`peer_faults`**: 열 테스트의 요청과 답이 기록의 차례 그대로다: 2 응답 `rejected`, 3 응답 `failed`(둘 다 `values` `{}`), 4 오류 `not_sent`(`port closed`), 5 오류 `rejected`(`channel 1 is locked`), 6 오류 `outcome_unknown`(`no answer from the device`), 7 오류 `io`(`read failed`), 8과 9는 `fixtures/s1/runs/peer_faults_results.lines`의 `result` 원문 그대로(출처 `estimated`, 값 `dimmed`), 10은 `t` `[null,0]`. 끝의 `device.safe`가 `commanded` 거짓을 답하고 확인 읽기가 `on`을 준다.
- **`sim_lost`**: 상대가 넷째 호출(`current` 읽기)의 요청을 받고 답 없이 코드 1로 끝난다. 그래서 요청은 쓰였고 답은 언제나 같은 자리에서 사라진다. 호스트는 그 코드를 읽지 않는다. 기록의 `fault`는 `stdout_closed`다: 상대가 끝나 그 stdout이 EOF에 닿은 것이 실제 끝 이유다(`hbs_record.md` 5.4절 "포트를 잃은 이유").
- **기록과의 대응.** `pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `no_verdict`, `peer_faults`, `sim_lost`는 같은 id의 기준 기록(`fixtures/s1/runs/`)과 같은 이야기를 한다: 요청을 쓴 `action`과 `read` 줄마다 다음 `device.invoke`가 같은 멤버, 인자, 답을 갖고, `wait`와 창의 다음 순간마다 그 시각으로의 `sim.advance`가 있고, `safe` 줄은 `device.safe`이고, 거부된 동작에는 요청이 없다. `limit_static`과 `nothing`에는 자식이 없어 대화록이 없다.

### 9.2 `variants.lines`

- 1줄은 `hbs-lines 1 bundle A`다. 그다음 28줄의 `> `·`< ` 줄이다. 세션이 아니다: 응답 줄은 위에서 가장 가까운 요청 줄에 답하고 그 요청의 `id`를 가진다. 한 요청에 응답이 여럿이거나 없을 수 있다. 요청 id는 `rpc:1`부터 하나씩 오른다. 요청의 메서드가 `result`의 구조체를 정하고, `error`는 어느 메서드든 `ErrorObject`다. 형식 줄이 달라 재생 상대의 대본이 아니다.
- 세션에 없는 멤버의 모양과 철자를 하나씩 손으로 고정한다(TS-16, FX-3): 다른 `protocol`의 `initialize` 답, `unit`·`target`·`settings`가 있는 `device.open`, `mode` `safe_only`와 모르는 `standby`, `null`이 아닌 `identity`, `groups`·`ratings`·두 채널이 있는 끝점, 비지 않은 `sent`, 두 항목과 지연이 있는 안전 계획, `channel`이 없는 `device.invoke`, `unit` 없는 인자, 결과 `done`·`rejected`·`failed`와 모르는 `partial`, 출처 `commanded`·`acknowledged`·`commanded_unconfirmed`·`unknown`과 모르는 `estimated`, 시계 `engine`·`adapter`·`device`와 모르는 `wall`, `t`의 `null`, JSON 참거짓 값, 오류 종류 여섯과 모르는 `busy`(코드 7), 채널이 없는 `device.safe` 답과 두 채널의 답.
- 모르는 멤버가 든 줄은 넷이다: 4줄 `features`, 17줄 `values.amps.quality`, 18줄 `elapsed_ms`, 26줄 `data.errno`. 이 넷은 읽으면 그 이름이 `unknown_fields`에 오고, 다시 쓴 바이트는 원래 줄이 아니다. 나머지 줄은 읽고 다시 쓰면 같은 바이트다.
- 주소는 문서용 주소(192.0.2.0/24), 시리얼은 `EXAMPLE0001`, 다이제스트 자리는 한 자리를 64번 되풀이한 가짜다.

### 9.3 가림

- 기준 대화록은 `host.version`과 `adapter.version`의 자리에 글 `*`을 가진다. 다른 어디에도 `*` 값이 없다.
- `mask_transcript_line(line)`은 접두어와 줄 끝이 없는 메시지 줄 하나를 받는다. `method`가 `initialize`인 요청의 `params.host.version`, 그리고 `result.adapter`가 `version`을 가진 객체인 응답의 `result.adapter.version`을 글 `"*"`로 바꾸고 다른 바이트는 그대로 둔다. 두 규칙은 따로 적용하고, 정한 자리의 값이 문자열이 아니어도 바꾼다. 다른 줄은 그대로 돌려준다. JSON 객체가 아닌 줄은 `NotObject`다. 같은 키가 둘인 줄은 `DuplicateKey`다(8절의 머리 가림과 같은 이유, 꾸러미 S1-C 결정 13절). 실제 값이 든 줄을 가리면 기준 줄과 바이트로 같다. 그 밖의 무엇도 가리지 않는다(계획 5장 규칙 7). 다른 자리를 가려야 하는 시험은 계약 변경 요청이다.

## 10. 보장

1. 쓰기는 결정적이고 바이트가 안정하다: 3절과 `hbs_record.md` 4절의 멤버 순서, 뜻 없는 공백 없음(`RawJson`은 받은 글 그대로), 십진수는 `Decimal`의 표준 글.
2. `decode(encode(x)) == x`. 불투명한 멤버(`RawJson`)는 JSON 글이 같으면 같다.
3. 같은 키가 둘인 객체는 `DuplicateKey`이고 아무 값도 고르지 않는다. 없는 필수 멤버와 틀린 JSON 타입은 그 멤버의 이름을 적은 오류다.
4. 묶음 A의 다섯 멤버에 온 모르는 철자는 `Known::Unrecognized`로 지닌다. 기록 줄의 모르는 철자는 `WrongType`이다. 모르는 멤버는 이름으로 알리고 삼키지 않는다.
5. 양은 부동소수를 거치지 않는다.
6. 오류 객체(`code`, `message`, `data`)는 여기서만 쓰고 읽는다.
7. 전송 필드 이름은 이 크레이트 밖의 Rust 글자에 없다(gate의 `wire-fields.txt`, `wire-keys.txt` 훑기).
8. 닫힌 철자 표(`Method`, `OpenMode`, `Outcome`, `ErrorKind`)의 `parse`는 `as_str`이 주는 철자만, 같은 대소문자로 안다.

## 11. 호출자가 가정하면 안 되는 것

- 복호한 값이 타입 모델에 맞는다. 맞는지는 `value_from_wire`가 선언에 대 본다.
- `outcome: done`이 판정이다. 교환이 어떻게 끝났는지일 뿐이다.
- 답이 온다. 오지 않는 것은 `hbs_rpc`의 `NoResponse`다.
- 오류의 `message`가 종류 밖의 뜻을 가진다. `code`와 `message`가 `kind`와 맞는다(받은 그대로다).
- `commanded` 참이 안전 상태에 이르렀다는 뜻이다. 보냈다는 것뿐이다.
- 모르는 멤버가 든 줄을 다시 쓰면 같은 바이트다.
- 값의 `t`와 `clock`이 판정에 쓰인다. 적기만 한다(설계 7장).
- 1단계의 시뮬레이션 세션 밖의 값(다른 `driver`, `address`, 끝점)에 뜻이 있다. 묶음 A는 그것을 옮길 뿐이다.

## 12. 이 단계에 없는 것과 넓히는 계약

| 없는 것 | 어디서 오나 |
|---|---|
| `device.subscribe`, `device.mark`, `device.credit`, `device.event`, `through_ns` | 묶음 B(계약 29) |
| `driver.discover`, 제어와 디버그 | 묶음 C(계약 33) |
| `command.run`, `host.*` | 묶음 D |
| `device.cancel`, `device.kick`, `device.health`, `log` | 설계가 묶음을 정하지 않았다(OD-17: cancel, kick, health는 C, `log`는 B를 권함). 그 묶음의 계약이 정한다 |
| `settings`, `target`, `identity`, `ratings`의 내용, `unit`·`groups`·`sent`·`mode: safe_only`를 만드는 쪽 | 계약 23, 24, 32 |
| 제어 프로토콜, 지식 스냅샷의 모양, 적합성 벡터 | 계약 34와 그 묶음의 계약 |
| 팩이 더하는 단위의 기록 줄 읽기 | 계약 24, 26 |
| `Int`, `Bool`, `Text` 값의 기록 철자, `Bool` 인자의 전송 철자 | 그 값 타입을 쓰는 타입을 들이는 계약(계약 24) |

## 13. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-12가 ACC-1.6의 일부와 ACC-1.8의 확인을 닫았다(별도 검토 PASS). 시험은 통합 시험 대상 하나(`tests/hbs_wire.rs`)의 모듈이다.

- 모든 대화록 줄과 `variants.lines` 줄의 `params`, `result`, `error`가 자기 구조체로 복호되고 같은 바이트로 다시 쓰인다(모르는 멤버가 든 넷과 묶음 A 밖의 메서드 `device.subscribe`의 요청은 빼고, 그 넷은 `unknown_fields`를 본다)(`tests/bodies/`).
- 모든 기준 기록 줄과 기록 `variants.lines`의 줄이 복호되고 같은 바이트로 다시 쓰이며, 맞는 `hbs_record::fixtures`의 사건(`events_<id>()`, `line_variants()`)의 `encode_line`과 같다(`tests/lines/`).
- 두 가림 함수가 실제 값이 든 줄에서 기준 줄을 준다(`tests/masks/`).
- 5절의 오류마다 사례(`tests/reading/`, 기록 줄은 `tests/lines/`. 기록 줄의 표준이 아닌 십진수도 든다), `value_from_wire`와 `arg_from_wire`의 4절 갈래마다 사례(`tests/values/`. 모르는 출처와 시계, 앞 끝이 없는 시각의 값도 든다). `value_out_to_wire`는 값의 다섯 종류마다 사례 하나이고, 각 사례에서 지은 `ValueOut`을 `value_from_wire`가 같은 값으로 읽는다.
- 거부 항목의 세 규칙이 기준 줄(`foreign_setpoint`, 기록 `variants.lines`의 `n` 45)에서 같은 바이트로 왕복하고 `LimitRefusal`의 갈래와 맞는다.
- 무손실 왕복의 속성 시험은 고정 씨앗의 생성기로 본문과 줄 종류마다 256번씩 짓는다(`tests/generated/`). 이 크레이트에는 `proptest` dev 의존이 없고, 이 생성기가 1단계에서 이 크레이트의 속성 시험이다(꾸러미 S1-C 결정 12절). 남기는 파일이 없고 줄이기(shrinking)는 없다.
- 고정 시험(`tests/pin/`): `PROTOCOL`, `RECORD_VERSION`, 두 판 줄, `Method::ALL`의 철자, 철자 표와 오류 코드, 가림 목록. 15절의 손의 모양 견줌은 `tests/transcripts/`, `tests/shapes/`, `tests/variants/`, `tests/records/`다.
- 검토의 경미한 것 둘(값을 돌려받는 시험이 모르는 출처와 시계, 앞 끝이 없는 시각을 넣지 않는 것, 기록 줄의 표준이 아닌 십진수 철자)은 후속 꾸러미 S1-12b가 닫았다(결정 12절, 13절, 14절).
  - `values::the_origin_the_time_and_the_clock_of_a_returned_value_are_not_looked_at`, `values::a_returned_value_of_an_unknown_origin_or_clock_or_without_an_earlier_bound_is_read_by_its_type`: `value_from_wire`는 출처, 시각, 시계를 보지 않는다(4절).
  - `lines::a_decimal_of_a_line_is_read_in_its_standard_spelling_only`: 기준 기록에서 십진수가 서는 자리마다 표준 글은 읽히고 같은 바이트로 다시 쓰이며, 다른 철자와 수가 아닌 글은 `WrongType { field: "value" }`다(8절).
  - `generated::a_line_with_a_decimal_in_any_spelling_is_refused_or_written_back_as_itself`: 고정 씨앗으로 지은 십진수 글이 읽히면 표준 글이고 같은 바이트로 다시 쓰이며, 거절되면 표준 글이 아니다.
- `fixtures/`, 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

다른 꾸러미가 이 계약의 기준으로 닫는 것: `hbs_simhost`(S1-14)는 시뮬레이터 대화록 다섯과 `sim_faults`의 요청에 바이트로 같은 답을 주고(가린 뒤), `hbs_cli`(S1-15)는 재생 상대의 일지가 대화록의 `> ` 줄과 같다는 것(가린 뒤)과 `variants.lines`의 응답마다의 대응(계약 21의 표)을 본다. `hbs_run_store`(S1-13)는 `encode_line`과 `decode_line`으로 기록을 쓰고 읽는다.

## 14. 동결 (ACC-1.8, OD-41)

1단계의 마지막 병합 뒤 주도 세션이 계약 18과 기록 핵심을 "동결"로 둔다. 동결이 덮는 것: 메서드 집합, 멤버 이름과 순서, 오류 객체, 기록 줄 종류와 그 멤버. 불투명한 멤버(`settings`, `target`, `identity`, `ratings`)는 JSON 타입만 고정되고 내용은 뒤의 계약이 정한다. 그 뒤로 메시지나 기록 줄의 변경은 계약 변경 꾸러미를 거치고 기준 파일의 판 줄을 올린다(`architecture/interfaces.md` 5절). 멤버나 열거 값 하나를 더하는 것도 계약 변경이다.

## 15. 만든 방법

- 대화록은 계획 1.3절의 시간표, 3.8절의 표, 이 문서 7절의 모양에서 썼다. 반복되는 줄은 메시지 하나마다 도우미 하나를 둔 짧은 셸 스크립트로 적었고(`printf`), 값은 그 스크립트에 손으로 적었다. 기준 기록을 읽어 옮기지 않았고 제품 코드를 부르지 않았다. 그 뒤에 기록과 견주었다(아래 시험).
- `variants.lines`는 손으로 썼다.
- `manifest_sha256`은 `fixtures/s1/digests/runs.txt`의 레지스트리 다이제스트의 16진 부분이다. 새로 계산한 다이제스트는 없다.
- 크레이트의 시험(`tests/`)이 손의 모양들을 서로 견준다. 일반 JSON(`serde_json::Value`)으로 읽는다. 시험하는 코덱이 아니다.
  - `pin`: 고정 표면.
  - `transcripts`: 바이트 성질, 줄 수, 세션 규칙, 7절의 모양, 레지스트리 다이제스트가 `hbs_record::fixtures::registry_digest()`와 같다는 것, 가림 자리, 오류 객체의 코드와 철자, `sim_faults`의 넷과 그 넷에 `detail`이 없다는 것, 시뮬레이터가 답하는 세션 여섯에서 오류 답이 `sim_faults`에만 있고 답한 값마다 `t`가 [지금, 지금], 시계가 `virtual`이라는 것(`hbs_simhost`의 시험은 멤버 이름을 쓰지 않으므로 대화록만으로 보는 이 사실은 여기서 본다).
  - `shapes`: 모든 줄의 멤버가 3절의 표 순서이고 필수 멤버가 있으며 JSON 타입이 맞다는 것, `variants.lines`의 모르는 멤버가 정확히 넷이라는 것.
  - `variants`: 바이트 성질, 응답과 요청의 대응, 모든 열거의 모든 철자와 모르는 철자 하나가 세션과 변형 줄에 있다는 것, 9.2절의 모양.
  - `records`: 대화록마다 같은 id의 기준 기록과 한 줄씩 맞대 본다(9.1절의 대응). `peer_faults`의 응답 원문이 `peer_faults_results.lines`의 바이트 그대로라는 것.

## 16. 계획의 글자보다 더 정한 것

S1-12와 이웃 계약(19, 21, 44)이 이 문서만 읽고 구현하므로 계약 단위가 1~13을 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 14부터는 S1-12와 S1-12b가 구현하며 고른 읽기와 검토가 낸 계약의 문제이고 주도 세션이 받아들였다(결정 12절, 13절, 14절).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `ErrorKind::ALL`을 더하고, 계획에 파생 trait이 없는 타입에 `Clone, Debug, PartialEq, Eq`를 주었다(라벨 열거에는 `Copy`, `Method`에는 `Hash`). 계약을 병합할 때 있던 "이 단계에 없음" 갈래 둘은 S1-12가 없앴다 | 계획의 표면. `Method::ALL`만 있다 |
| 2 | 모르는 멤버의 이름은 읽은 객체에서의 경로를 점으로 잇는다. 배열 원소는 번호다(5절) | 계획: "reported by name (`unknown_fields`)" |
| 3 | envelope의 키 순서는 `hbs_rpc`가 실제로 쓰는 바이트 순서 정렬이다. 오류 응답은 `error`, `id`, `jsonrpc`다(3절) | 계획 계약 18: "Envelope keys in the order `hbs_rpc` emits them (...; `id`, `jsonrpc`, `result` or `error`)". 괄호 안의 오류 응답 순서는 `hbs_rpc`의 `protocol::encode`(키를 `BTreeMap`으로 정렬한다)와 다르다. 규칙의 본문("`hbs_rpc`가 쓰는 순서")을 따랐다. 받는 쪽 `Server::respond`도 같은 정렬 인코더로 쓴다(S1-3, 꾸러미 S1-C 결정 9절 61) |
| 4 | `call`은 가드가 통과시킨 호출마다 1부터 빈틈없이 오르고, 거부된 호출은 번호를 받지 않는다. `device.safe`는 번호가 없다(7절) | 계획: "`call` is `c1`, `c2`, ...", `CallSerial`은 "strictly increasing". 엔진(`hbs_engine::CallSerial`, `hbs_engine.md` 4.3절)이 같은 규칙을 적는다 |
| 5 | `sim_faults`의 묶음 A 밖 메서드는 `device.subscribe`(`params` `{}`)이고, 네 오류에는 `detail`이 없다. 늦은 시각은 99 999 999, 낡은 판은 같은 판 1이다 | 계획: "an unknown method, a `sim.advance` below the current time, a `device.invoke` for a member the type does not have, a safe plan with a stale revision". 오류 글은 정하지 않았다. 시뮬레이터 호스트(계약 44의 호스트 부분)가 이 바이트를 따른다 |
| 6 | `sim_lost`의 상대는 코드 1로 끝난다 | 계획: "`! exit <code>`". 호스트는 그 코드를 읽지 않는다 |
| 7 | `variants.lines`의 응답은 위에서 가장 가까운 요청에 답하고, 한 요청에 응답이 여럿일 수 있다(9.2절) | 계획: "`> ` and `< ` lines in no session order". 시험이 응답의 구조체를 알 규칙이 필요했다 |
| 8 | 읽기는 뜻 없는 공백을 받고, 쓰기는 공백이 없다. 기록 줄에서 할 말이 없는 멤버를 빈 값으로 쓴 줄은 `WrongType`이다. 시각과 `clock`이 어긋난 줄은 쓰지도 읽지도 않는다. 거부된 동작의 `detail`은 `effect_refused`에만 있다(5, 8절) | 계획 3.10절: "no member is written as 0, false or an empty string in place of nothing", "A line with any time member has `clock`" |
| 9 | 기록 줄의 단위 기호는 제품 단위 표로 읽는다. 표에 없는 기호는 `WrongType`이다(8절) | 계획: `decode_line(line)`에 단위 표 인자가 없다 |
| 10 | `value_to_wire`는 `Bool` 인자를 `Unencodable`로 답한다. `value_from_wire`는 단위를 바꾸지 않는다(4절) | 계획 3.8절: "bool = JSON bool"(값), `ArgValue::value`는 `String` |
| 11 | 두 가림 함수는 정한 자리의 값만 바꾸고 다른 바이트를 그대로 둔다. JSON 객체가 아닌 줄은 `NotObject`다(8, 9.3절) | 계획: "S (identity on other lines)" |
| 12 | 거부 항목의 꼴과 읽기: `rule`이 먼저, 규칙마다의 멤버, 모르는 `rule`은 `WrongType`, 규칙에 없는 멤버는 `unknown_fields`(8절) | 계획 3.10절의 `refusal`은 한계 항목. 패키지 검토 A-F2의 결정과 결정 10절 77이 거부 항목을 `rule`로 가르는 열거로 바꿨다(`hbs_record.md` 4.1절, 14절 17) |
| 13 | 시뮬레이터 쪽의 값 변환 `arg_from_wire`(인자 → `Value`)와 `value_out_to_wire`(`Value`와 출처, 시각, 시계 → `ValueOut`)를 더했다(4절). 규칙은 호스트 쪽 두 함수와 같고 한 곳에 있다 | 계획 계약 18은 호스트 쪽 두 방향만 적었다. 계약 44의 시뮬레이터 호스트가 반대 방향을 써야 한다(`hbs_sim.md` 21.1절). 결정 9절 68 |
| 14 | 읽는 깊이의 상한 `MAX_DEPTH` = 128, 넘는 글은 `NotObject`(5절) | 5절에 깊이로 거절하는 경우가 없었다. 검토의 계약 문제 2 |
| 15 | 같은 키는 불투명한 멤버와 모르는 멤버 안에서도 `DuplicateKey`이고, 여럿이면 글에서 먼저 나온 것(5절) | 5절: "어느 깊이든". S1-12 보고의 설계 결정 1 |
| 16 | 양을 볼 때의 차례: JSON 타입, 단위 없음, 모르는 기호나 다른 차원, 수. 수의 철자는 `Decimal::parse`의 문법이고 `Int`는 소수부가 없는 수(4절) | 4절은 뒤의 셋의 차례만 적었다. S1-12 보고의 설계 결정 3, 4 |
| 17 | `identity`는 객체이거나 `null`(3절) | 3절의 표. S1-12 보고의 설계 결정 5 |
| 18 | 쓰기가 거절하는 것(`Unencodable`)의 넓은 목록(8절) | 3절과 8절은 그 일부만 적었다. 10절 2와 "없음 대신 빈 값을 쓰지 않는다"에서 따라 나온다. 검토의 계약 문제 3, S1-12 보고의 설계 결정 6 |
| 19 | 결과나 오류가 배제하는 멤버, `done`이 아닌 읽기의 `values`, 빈 값으로 쓴 `?` 멤버는 읽을 때 `WrongType`이다. 기록 줄의 멤버 순서는 읽을 때 보지 않는다. 오류의 `field`는 실패한 층의 멤버 이름이다(5절, 8절) | 계약은 "`effect_refused`가 아닌 거부의 `detail`"과 쓸 때의 `Unencodable`만 적었다. S1-12 보고의 설계 결정 7~11 |
| 20 | `RawJson`은 받은 글 그대로 쓴다. 공백이 든 `RawJson`에서는 "쓰는 글에 공백이 없다"보다 `decode(encode(x)) == x`가 앞선다(5절, 10절) | 5절과 10절 1, 2가 함께 설 수 없었다. 검토의 계약 문제 4 |
| 21 | 기록 줄의 모르는 철자는 `WrongType`이다. `Known::Unrecognized`는 묶음 A의 다섯 멤버뿐이다(5절, 8절, `hbs_record.md` 4.3절) | `hbs_record.md` 4.3절은 기록 줄도 원문을 지닌다고 적었다. 검토의 계약 문제 5 |
| 22 | 두 가림 함수: 정한 자리의 값이 문자열이 아니어도 바꾸고, 같은 키가 둘인 줄은 `DuplicateKey`, 요청 규칙과 응답 규칙은 따로 적용한다(8절, 9.3절) | 8절과 9.3절의 답은 둘뿐이었다(그대로, `NotObject`). 검토 F1, 결정 13절, S1-12 보고의 설계 결정 12 |
| 23 | 기록 줄의 십진수는 표준 글만 읽는다. 다른 철자는 `WrongType { field: "value" }`다(8절). 장비 쪽은 양과 정수를 `Decimal::parse`의 문법으로 읽고, 기록은 그 값의 표준 글을 가진다(4절) | 8절은 "십진수의 표준 글"을 쓸 때만 말했다. 검토의 계약 문제 6(결정 12절), S1-12b 보고의 설계 결정 1, 2, 결정 14절의 2 |

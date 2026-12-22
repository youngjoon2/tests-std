# 접점 18: 프로토콜 묶음 A와 가상 시간 규약 (`hbs_wire`), 계약 29b와 29c의 저장 부분이 넓힘

계약 18의 설명 문서다. 2단계의 계약 29b(묶음 B의 본문)와 계약 29c의 저장 부분(기록의 단위 표, 꾸러미 S2-C2 행 e2)이 넓혔다(17절). 꾸러미 S2-C3의 29c 단위가 기록 줄의 값(`hbs_record::LineValue`), 머리의 선택과 이미지 해시, `as`의 `path`와 `role`을 더했다(18절). 꾸러미 S2-C3 행 j0이 기록 줄의 새 꼴과 시뮬레이터의 단위 입력을 더했다(19절). 꾸러미 S2-C3 행 j2가 묶음 B의 기준 대화록과 메시지 변형 줄을 썼다(20절). 꾸러미 S2-C3 행 j3이 1단계 시나리오를 2단계의 적재와 팩으로 다시 낸 대화록 `a_<id>`를 썼다(21절). 구현 꾸러미 S2-N12가 그 넓힘의 본문을 채웠다(22절). 꾸러미 S2-RF-N이 호스트가 받은 `device.event`의 항목을 받은 글과 함께 주는 표면을 더했다(23절). 코드는 `crates/hbs_wire/`에, 기준 대화록은 `fixtures/s1/transcripts/`(1단계)와 `fixtures/s2/transcripts/`, `fixtures/s2/demo/transcripts/`(2단계)에 있다. 기록 줄의 꼴(계약 19, 29c)은 [`hbs_record.md`](hbs_record.md) 4절이 정하고, 이 크레이트는 그 꼴을 바이트로 쓰고 읽는다.

- 크레이트: `hbs_wire`. IO 계층이다. `hbs_text`, `hbs_schema`, `hbs_record`와 hbs_plan, hbs_script, hbs_catalog, hbs_bench에 의존한다. 외부 크레이트는 `serde`(derive)와 `serde_json`(기능 `preserve_order`, `raw_value`)이다. `hbs_rpc`에도 `hbs_engine`에도 의존하지 않는다(정책 결정 11): 타입 있는 본문을 원문 JSON으로 바꾸고 되돌릴 뿐이고, 호스트가 그 JSON을 `hbs_rpc`에 넘긴다.
- 하는 일: 전송 필드 이름을 아는 유일한 곳이다(설계 11장 규칙 5). 묶음 A의 요청과 응답 본문, 묶음 B의 요청, 응답, 알림 본문, JSON-RPC 오류 객체, 기록 줄을 쓰고 읽는다. 받은 값을 선언된 타입에 대 본다. 기록의 단위 표를 그 기록 자기 머리에서 짓는다. 기준 파일과 견줄 때 가리는 자리를 가린다.
- 하지 않는 일: 프로세스를 띄우거나 줄을 주고받지 않는다(`hbs_rpc`). envelope(`id`, `jsonrpc`, `method`)를 쓰지 않는다(`hbs_rpc`). 예외는 손 기준이 envelope의 차례까지 정한 MCP 몸(`knowledge::mcp`)과 AI 조작 통로의 줄(`operate`, 「AI 조작」)이다. 받은 것의 뜻을 정하지 않는다: 알아듣지 못한 응답을 무엇으로 기록하는지는 계약 21(`hbs_cli.md`)이 정한다. 기록 줄의 순서와 판정을 보지 않는다(`hbs_record`의 fold).
- 상태: 1단계의 표면은 구현되었다(구현 꾸러미 S1-12, 별도 검토 PASS). 계약 29b와 29c가 넓힌 표면(2절의 `// 29b`, `// 29c` 표시)은 구현 꾸러미 S2-N12가 본문을 채워 모두 진짜다(22절). AI 조작 통로의 코덱(계약 59)은 구현 꾸러미 AIC-W가 채웠고, 시작의 `requested_by`와 머리의 `started_by`는 구현 꾸러미 AIC-R이 더했다(「AI 조작」). 이 크레이트에 골격 갈래(`NotInThisStage`)는 없다.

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
| 계약 29b: 묶음 B의 다섯 메서드와 본문, 칸, 뜻(B1~B17), 넓힌 가상 시간 규약(V1~V6), `data`의 값 변환, `ratings`의 내용, 값의 `as`. 계약 29c의 저장 부분: 줄 함수의 단위 표 인자, 머리에서 단위 표를 짓는 함수 | 꾸러미 S2-C 계획 4절 계약 29(29b, 29c, "The unit table of a record"), 2절의 9와 18, 3.4절, 6절. 부록 C(`part-proto.md`) 2.1~2.5절, 3.2절, 3.3.2절. 부록 B(`part-data.md`) OD-D-10. 결정 OD-6, OD-9, OD-P-2, OD-P-5, OD-P-9. [ADR 0028](../adr/0028-stage-2-contract-decisions.md) D, E. S2-C 결정 8절 |
| 계약 29c(S2-C3): 표에 없는 기호의 양을 쓴 그대로 지니는 기록 쪽 값, 머리의 선택과 이미지 해시, `as`의 `path`와 `role`, 머리 단위 선언의 문제가 보이는 자리 | S2-C 결정 23절의 3, 5, 6, 24절의 9. 꾸러미 S2-C3 지시의 "결정 23절의 넓힘" 2~4, 6. `hbs_record.md` 4.5절, 17절 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 16절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 12절, 13절). 계약 29b와 29c의 저장 부분(행 e2)이 정한 것은 16절의 24부터, S2-C3의 29c 단위가 정한 것은 35부터, 구현 꾸러미 S2-N12가 고른 읽기는 39부터다. 24~38은 주도 세션이 받아들였고(꾸러미 S2-C 결정 23~25절, 31절, 42절의 2), 39~56은 확인했다(S2-C 결정 57절. 별도 검토 S2-N12와 결정 42절의 3, 43절, 44절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Origin`, `ClockName`, `TimeInterval`, `Value`, `ValueType`, `UnitTable`, `UnitProblem`, `Rating`은 `hbs_schema`의 것, `Event`(`record` 모듈의 것)와 `Header`는 `hbs_record`의 것이다. `device::Event`는 묶음 B의 `device.event` 본문이다. `RawValue`는 `serde_json::value::RawValue`다. `// 29b`, `// 29c` 표시는 계약 29b와 29c의 저장 부분이 더하거나 바꾼 것이고(17절), `S2-N12` 표시는 그 꾸러미가 본문을 채우며 바꾼 것이며, `S2-RF-N` 표시는 그 꾸러미가 더한 것이다(23절).

```rust
pub const PROTOCOL: u32 = 1;
pub enum Known<T> { Known(T), Unrecognized(String) }
pub struct Received<T> { pub value: T, pub unknown_fields: Vec<String> }
pub struct RawJson(Box<RawValue>);                                   // Clone, Debug. PartialEq, Eq: 같은 JSON 글
impl RawJson { pub fn new(raw: Box<RawValue>) -> RawJson; pub fn get(&self) -> &str; }
pub enum WireError { NotObject, DuplicateKey { key: String }, Missing { field: &'static str },
    WrongType { field: &'static str }, Unencodable { detail: String } }                          // S2-N12: 골격 갈래 NotInThisStage를 없앴다(22.1절)
impl WireError { pub fn message_in(&self, lang: hbs_schema::language::Language) -> String; }    // FU-LANG: 고장의 두 언어 글(끝의 「꾸러미 FU-LANG」)

pub mod device {
    pub enum Method { Initialize, DeviceOpen, DeviceSafePlan, DeviceInvoke, DeviceSafe, DeviceClose, Shutdown, SimAdvance,
        DeviceSubscribe, DeviceMark, DeviceCredit, DeviceEvent, Log }                              // + Copy, Hash. 29b: 뒤의 다섯
    #[non_exhaustive] pub enum MessageClass { Urgent, Flow, Normal, Lossy }                      // + Copy. 29b: Flow, Lossy
    pub enum Direction { HostToAdapter, AdapterToHost }                                          // + Copy. 29b
    pub enum MessageKind { Request, Notification }                                               // + Copy. 29b
    impl Method { pub const ALL: [Method; 13]; pub fn as_str(&self) -> &'static str; pub fn parse(text: &str) -> Option<Method>;
        pub fn class(&self) -> MessageClass;
        pub fn direction(&self) -> Direction; pub fn kind(&self) -> MessageKind; }               // 29b: ALL 13, direction, kind
    pub enum ValueKind { Text, Int, Bool, Bytes, Address, Path, Role, Unit }                     // 29b. + Copy, ALL(8), as_str, parse. 29c(S2-C3): Path, Role. S2-N12: Unit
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
    pub struct ArgValue { pub value: RawJson, pub unit: Option<String>, pub kind: Option<Known<ValueKind>> }   // 29b: value가 RawJson, kind
    pub struct Invoke { pub device: String, pub endpoint: String, pub call: String, pub verb: String, pub channel: Option<String>,
        pub args: Vec<(String, session::ArgSlot)>, pub deadline_ms: u64, pub artifact_dir: Option<String> }   // P3-N3W: ArgSlot, artifact_dir(「P3-C2」)
    pub enum Outcome { Done, Rejected, Failed }                                                  // + Copy, as_str, parse
    pub struct ValueOut { pub value: RawJson, pub unit: Option<String>, pub kind: Option<Known<ValueKind>>,   // 29b: kind
        pub origin: Known<Origin>, pub t: TimeInterval, pub clock: Known<ClockName> }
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
    pub enum ValueFault { NotOfType { raw: String }, UnitUnknown { symbol: String }, UnitMissing }   // S2-N12: 골격 갈래 NotInThisStage를 없앴다(22.1절)
    pub fn value_to_wire(value: &Value) -> Result<ArgValue, WireError>;                         // 호스트: 보낼 인자
    pub fn value_from_wire(raw: &ValueOut, expected: &ValueType, units: &UnitTable) -> Result<Value, ValueFault>; // 호스트: 받은 값
    pub fn arg_from_wire(raw: &ArgValue, expected: &ValueType, units: &UnitTable) -> Result<Value, ValueFault>;   // 시뮬레이터: 받은 인자
    pub fn value_out_to_wire(value: &Value, origin: Origin, t: TimeInterval, clock: ClockName)
        -> Result<ValueOut, WireError>;                                                        // 시뮬레이터: 답할 값
    pub const MASKED_TRANSCRIPT_FIELDS: [&str; 3] = ["host.version", "adapter.version", "artifact_dir"];   // P3-N3W: artifact_dir(「P3-C2」)
    pub fn mask_transcript_line(line: &str) -> Result<String, WireError>;
    // 29b: 묶음 B(17.1절)
    pub struct Subscribe { pub device: String, pub endpoint: String, pub stream: String, pub channel: Option<String>, pub credit: u64 }
    pub struct Subscribed { pub subscription: String }
    pub struct Mark { pub subscription: String }
    pub struct Marked { pub mark_seq: u64, pub t: TimeInterval, pub clock: Known<ClockName> }
    pub struct Credit { pub subscription: String, pub credit: u64 }
    pub struct DataValue { pub value: RawJson, pub unit: Option<String>, pub kind: Option<Known<ValueKind>> }
    pub struct EventItem { pub t: TimeInterval, pub clock: Known<ClockName>, pub origin: Known<Origin>, pub data: Vec<(String, DataValue)> }
    pub struct Through { pub ns: u64, pub clock: Known<ClockName> }                              // 멤버 `through_ns`와 `clock`
    pub struct Event { pub subscription: String, pub seq: u64, pub items: Vec<EventItem>, pub through: Option<Through> }
    pub enum LogLevel { Error, Warn, Info, Debug }                                               // + Copy, ALL, as_str, parse
    pub struct Log { pub level: Known<LogLevel>, pub text: String }
    // impl Body: Subscribe, Subscribed, Mark, Marked, Credit, Event, Log                         // S2-N12: 본문
    pub const EVENT_ITEMS_MAX: usize = 32;
    pub fn data_from_wire(raw: &DataValue, expected: &ValueType, units: &UnitTable) -> Result<Value, ValueFault>; // 호스트
    pub fn data_to_wire(value: &Value) -> Result<DataValue, WireError>;                         // 시뮬레이터
    pub fn ratings_from_wire(raw: &RawJson, units: &UnitTable) -> Result<Received<Vec<Rating>>, WireError>; // 호스트(17.3절)
    pub fn ratings_to_wire(ratings: &[Rating]) -> Result<RawJson, WireError>;                   // 시뮬레이터(17.3절)
    // S2-RF-N: 호스트가 받은 `device.event`(23절)
    pub struct ReceivedItem { pub item: EventItem, pub text: RawJson, pub unknown_fields: Vec<String> }
    pub struct ReceivedEvent { pub subscription: String, pub seq: u64, pub items: Vec<ReceivedItem>,
        pub through: Option<Through>, pub unknown_fields: Vec<hbs_record::UnknownMember> }
    pub fn event_from_wire(params: &RawValue) -> Result<ReceivedEvent, WireError>;               // 호스트(23절)
}
pub mod record {
    pub const MASKED_HEADER_FIELDS: [&str; 5] = ["tool.version", "run", "started_utc", "inputs[].path",
        "inputs[].path_kind"];                                                                 // FX-CLI5: inputs[].path_kind
    pub const MASK: &str = "*";
    pub fn encode_line(event: &Event, units: &UnitTable) -> Result<String, WireError>;           // 29c: units
    pub fn decode_line(line: &str, units: &UnitTable) -> Result<Received<Event>, WireError>;     // 29c: units
    pub fn unit_table(header: &Header) -> (UnitTable, Vec<UnitProblem>);                         // 29c. 진짜(8.1절)
    pub fn pack_unit_table(units: &[PackUnit]) -> (UnitTable, Vec<UnitProblem>);                 // 행 j0. 진짜(19절)
    pub fn encode_units(units: &[PackUnit]) -> Result<String, WireError>;                        // 행 j0. S2-N12: 본문(19.2절)
    pub fn decode_units(text: &str) -> Result<Vec<PackUnit>, WireError>;                         // 행 j0. S2-N12: 본문(19.2절)
    pub fn mask_header(line: &str) -> Result<String, WireError>;
}
```

계획의 표면에 `ErrorKind::ALL`과 파생 trait을 더했다(16절 1). 시뮬레이터 쪽의 값 변환 두 함수 `arg_from_wire`와 `value_out_to_wire`를 더했다(16절 13).

- 오류 열거에는 `Display`가 없다. 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 가진다(꾸러미 S1-C 결정 6절 5번).

## 3. 묶음 A의 메시지

전송은 `hbs_rpc`의 줄 단위 JSON-RPC 2.0이고 자식의 stdio다. 요청은 호스트가 어댑터에 보낸다. 묶음 A에는 어댑터가 호스트에 보내는 메시지가 없다(묶음 B의 메시지는 17.1절). 본문은 요청의 `params`, 응답의 `result`, 또는 응답의 `error`다. 멤버는 아래 표의 순서로 쓴다. 그 순서가 구조체 필드의 순서다. `?`가 붙은 멤버는 `None`일 때 없다.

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
- **안전 계획의 뜻**(OD-33, S3 판정 32). `target`은 그 타입(뒤에는 역할)이 선언한, 안전 상태에 이르는 동작의 이름이다. `delay_ms`는 접속점의 안전화 회차 시작부터 센다. 열린 회차가 없을 때의 첫 `device.safe` 또는 stdin EOF/전송 실패가 회차를 연다. 같은 회차의 다른 장비와 사다리의 둘째 `device.safe`는 시작 시각을 다시 잡지 않는다. 이미 지난 지연은 즉시 실행하며 값을 바꾸지 않는다. `device.safe` 이외의 장비 요청(`device.close`와 확인 읽기 포함) 또는 연결의 끝이 회차를 닫고, `device.kick`, `device.cancel`, credit은 닫지 않는다. `grace_ms`는 끊을 수 없는 동작이 진행 중일 때 먼저 계속하게 둘 시간이다. `revision`은 장치마다 저장할 때 하나씩 오르고, 저장된 것보다 크지 않은 판은 오류 `out_of_range`다. wire 멤버는 늘지 않는다. 손 기준은 `fixtures/s3/adapter/safety-round.cases`다.
- **`device.safe`의 응답**은 채널마다 그 계획의 동작을 보냈는지(`commanded`)만 말한다. 도달은 엔진이 확인 읽기로 본다(설계 4장).
- **칸.** `Method::class`: `device.safe`는 긴급, 묶음 A의 나머지는 일반이다(계약 20의 `Lane`). 묶음 B의 칸은 17.1절이다.
- **envelope.** 키와 그 순서는 `hbs_rpc`가 쓰는 대로다. `hbs_rpc`는 envelope 키를 바이트 순서로 정렬해 쓴다. 요청은 `id`, `jsonrpc`, `method`, `params`, 정상 응답은 `id`, `jsonrpc`, `result`, 오류 응답은 `error`, `id`, `jsonrpc`다(16절 3). 요청 id는 연결마다 `rpc:1`, `rpc:2`, ...다(`hbs_rpc.md`).

## 4. 값

값의 규칙은 이 절 하나에 있다. 호스트(`hbs_cli`)는 인자를 보내고(`value_to_wire`) 답의 값을 받는다(`value_from_wire`). 시뮬레이터 호스트(`hbs_simhost`)는 인자를 받고(`arg_from_wire`) 답의 값을 보낸다(`value_out_to_wire`). 같은 철자를 양쪽이 같은 함수 묶음으로 읽고 쓴다.

- **보낼 때** `value_to_wire`: 4.1절의 철자다. 양은 `Decimal`의 표준 글(`hbs_schema.md` 3.2절: 쓴 자릿수를 지킨다)과 단위 기호, 낱말은 그 글자이고 `as`가 없다. 그 밖의 값은 `as`에 종류를 싣는다: 정수는 부호 있는 십진 글(`int`), 글은 그 글자(`text`), 바이트는 소문자 16진(`bytes`), 주소는 십진 글(`address`), 경로는 쓴 그대로(`path`), 역할은 그 이름(`role`), 단위는 그 기호(`unit`)이고 모두 JSON 문자열이며, 참거짓은 JSON 참거짓(`bool`)이다. `unit`은 양에만 있다. 이 판이 모르는 종류의 값만 `Unencodable`이다(S2-N12. 그 전에는 `as`를 쓰지 않았고 `Bool` 인자는 `Unencodable`이었다, 22절).
- **받을 때** `value_from_wire(raw, expected, units)`: 선언된 타입에 대 본다. 받은 값이 `Value`가 되는 곳은 이 함수와 `arg_from_wire`, `data_from_wire` 셋이고 규칙은 같다. `as`가 있는 값은 먼저 4.1절의 "받을 때의 규칙"으로 본다. 아래는 `as`가 없는 값의 규칙이다.
  - `Quantity(d)`: `value`가 십진 문자열이고 `unit`이 있어야 한다. 이 차례로 본다: 문자열이 아니면 `NotOfType`, `unit`이 없으면 `UnitMissing`, 기호가 `units`에 없거나 차원이 `d`가 아니면 `UnitUnknown { symbol }`, 수가 아니면 `NotOfType`다. 수는 부동소수를 거치지 않는다. 단위를 바꾸지 않는다: 받은 단위 그대로의 양이다.
  - 수의 철자는 `Decimal::parse`의 문법이다(`hbs_schema.md` 3.2절). `Int`는 그 문법에서 소수부가 없는 수다: `1.0`, `007`, `1e3`은 `NotOfType`이다. 장비 쪽(이 함수와 `arg_from_wire`)은 양과 정수에서 표준 글이 아닌 철자도 그 문법대로 값으로 읽는다: 어댑터가 답한 `+12`는 값 12다. 호스트가 그 양을 기록 줄에 적으면 기록은 그 값의 표준 글(`12`)을 가진다(1단계 기록 줄은 양과 낱말만 담는다, `hbs_record.md` 4.5절). 수는 같고, 답의 철자만 기록에 남지 않는다. 기록 줄을 읽을 때는 표준 글만 받는다(8절 "값.")(꾸러미 S1-C 결정 14절의 2).
  - `Int`: 십진 문자열, `unit` 없음. `Bool`: JSON 참거짓, `unit` 없음. `Text`: 문자열, `unit` 없음.
  - `Enum(words)`: 문자열이고 `words` 가운데 하나다. 목록 밖의 낱말은 `NotOfType`이다.
  - 그 밖의 모든 어긋남(다른 JSON 타입, 있어서는 안 되는 `unit`)은 `NotOfType { raw }`다. `raw`는 받은 `value`의 JSON 글 그대로다.
- `value_from_wire`는 출처와 시각을 보지 않는다. 출처가 타입의 천장보다 높은지, 이 판이 모르는 출처나 시계인지는 호스트가 본다(계약 21).
- **받은 인자** `arg_from_wire(raw, expected, units)`(시뮬레이터 쪽): `device.invoke`의 인자 하나를 그 동작이 선언한 인자의 타입에 대 본다. 규칙은 "받을 때"와 같고 인자의 `value`, `unit`, `as`에 댄다. `as`를 먼저 본다(4.1절의 "받을 때의 규칙"): `as`가 있는 인자는 그 종류의 철자이고, 그 종류가 선언된 타입의 종류가 아니거나 `unit`이 있으면 `NotOfType`이다. 받은 인자의 `value`는 JSON 문자열이거나 `as`가 있는 인자의 JSON 참거짓이다(4.1절의 "`args`의 `value`", 16절의 43). `as`가 없는 인자는 1단계 그대로 읽는다(1단계의 인자는 언제나 문자열이었다): 양은 십진 문자열과 `units`의 같은 차원 기호(`UnitMissing`, `UnitUnknown { symbol }`, `NotOfType`), 정수는 십진 문자열, 열거는 목록 안의 낱말, 글은 그대로이고 `unit`이 없어야 한다. 1단계에 없던 타입의 값은 `as` 없이 `NotOfType`이다(16절의 41). `Bool` 인자는 `as` `bool`과 JSON 참거짓의 인자만 받는다: `{"value":true,"as":"bool"}`은 `Value::Bool(true)`이고, `as`가 없는 인자는 문자열이든 참거짓이든 `NotOfType`이다. S2-N12 전에는 `Bool` 인자에 전송 철자가 없어 어떤 인자도 `NotOfType`이었다(22절). 그 밖의 JSON 값도 `NotOfType`이다: `Invoke`의 읽기가 그것을 `WrongType { field: "value" }`로 거절하므로 그런 값은 프로세스 안에서 지은 `ArgValue`에만 있다. `NotOfType`의 `raw`는 인자의 문자열을 이 크레이트가 쓰는 이스케이프(`"`와 ``는 역빗금, 제어 문자는 짧은 이스케이프나 소문자 `\u00xx`, 그 밖의 글자는 그대로)로 다시 쓴 JSON 글이다(따옴표가 붙은 문자열). 받은 이스케이프는 쓰지 않는다: `"\u0031x"`와 `"1x"`는 같은 `"1x"`이고 `"a\/b"`는 `"a/b"`다. 그것이 1단계의 답이고(W-1, 17.5절), 시뮬레이터 호스트는 그 글을 거부의 `detail`에 넣으므로 이스케이프만 다른 두 요청은 같은 답을 받는다. JSON 문자열이 아닌 값(`as`를 단 참거짓, 그리고 프로세스 안에서 지은 `ArgValue`의 다른 값)은 지닌 JSON 글 그대로다. 단위와 자릿수를 바꾸지 않는다: `12000 mV`는 `12000 mV`인 양이다.
- **답할 값** `value_out_to_wire(value, origin, t, clock)`(시뮬레이터 쪽): 값 하나를 `ValueOut`으로 짓는다. `value`, `unit`, `kind`(`as`)는 "보낼 때"의 철자다(`Bool`은 JSON 참거짓). `origin`과 `clock`은 `Known::Known`으로, `t`는 받은 그대로 담는다. 실패는 이 판이 모르는 종류의 값과 JSON 글을 지을 수 없을 때의 `Unencodable { detail }`뿐이다. 선언된 타입의 값 `v`마다 `value_from_wire(&value_out_to_wire(v, ..)?, 타입, units) == Ok(v)`다.

### 4.1 값의 `as` (계약 29b와 29c, OD-6, ADR 0028 D)

- **규칙.** 기록 줄, 묶음 A의 `values`와 `args`, 묶음 B의 `data`에서 양도 낱말도 아닌 값은 `value` 곁의 멤버 `as`로 종류를 적는다. `as`는 `value` 뒤(멤버의 차례로는 `unit` 뒤)에 온다. 철자는 `ValueKind`의 표 `text int bool bytes address path role unit`이다: 글 `{"value":"BOOT OK","as":"text"}`, 정수 `{"value":"291","as":"int"}`(부호 있는 십진 글), 참거짓 `{"value":true,"as":"bool"}`(JSON 참거짓), 바이트 `{"value":"0102","as":"bytes"}`(소문자 16진, 바이트마다 두 자리, 가름표 없음), 주소 `{"value":"536870912","as":"address"}`(십진 글), 경로 `{"value":"build/ecu_a/app.elf","as":"path"}`(`Value::Path`의 글 그대로, 이미지 값도), 역할 `{"value":"main","as":"role"}`(역할 이름), 단위 `{"value":"V","as":"unit"}`(`Value::Unit`의 단위 기호, S2-C 결정 31절의 10). `path`와 `role`은 S2-C3의 29c 단위가, `unit`은 S2-N12가 더했다(18절, 22절). 양(`unit`이 있다)과 낱말(`unit`도 `as`도 없다)의 줄은 바이트가 그대로다. 같은 철자를 한 함수 묶음(`src/value.rs`)이 세 자리에서 쓰고 읽는다(계획 2절의 9). 읽는 쪽에서 다른 것은 수의 문법뿐이다: 기록 줄은 표준 글만(8절), 장비 쪽은 `Decimal::parse`의 문법이다(4절).
- **타입.** 묶음 A와 B의 본문에서 `as`는 `ArgValue::kind`, `ValueOut::kind`, `DataValue::kind`(`Option<Known<ValueKind>>`)다. 모르는 철자는 다른 묶음의 다섯 멤버처럼 `Known::Unrecognized`로 지니고 받은 그대로 다시 쓴다(5절). 이 판이 아는 철자를 `Known::Unrecognized`로 든 값은 쓰지 않는다(`Unencodable`). 기록 줄에서는 `hbs_record`의 `Value` 갈래가 종류이고, 모르는 철자는 그 멤버의 `WrongType { field: "as" }`다(8절).
- **`args`의 `value`.** 참거짓 인자는 JSON 참거짓이므로 `ArgValue::value`는 `RawJson`이다(계약 29b의 W-3, 17.7절). 인자의 `value`는 JSON 문자열이거나, `as`가 있는 인자의 JSON 참거짓이다(S2-N12, 16절의 43): 1단계의 인자는 언제나 문자열이었고 참거짓은 양도 낱말도 아닌 값이므로 `as`를 단다. 다른 JSON 값과 `as` 없는 참거짓은 쓸 때 `Unencodable`, 읽을 때 `WrongType { field: "value" }`(1단계의 답 그대로)다.
- **이 판(S2-N12).** `as`를 세 자리에서 쓰고 읽는다. `value_to_wire`, `value_out_to_wire`, `data_to_wire`는 양과 낱말이 아닌 값에 `kind`를 지어 넣고, 본문은 `kind`를 `as`로 쓰고 받은 `as`를 `kind`로 읽는다. 기록 줄도 같은 철자다(8절, `hbs_record.md` 4.5절). S2-N12 전에는 `kind`가 `Some`인 본문이 `Unencodable`이었고 받은 `as`는 모르는 멤버(`values.count.as`)였다.
- **받을 때의 규칙.** 받은 값은 선언된 타입에 대 본다. `as`를 먼저 본다(16절의 40): `as`가 있으면 그 종류가 선언된 타입의 종류여야 하고(`Image`의 종류는 `path`, 어느 `Role`이든 `role`, `Unit`은 `unit`. 양과 열거에는 종류가 없다), `unit`이 없어야 하며, `value`가 그 종류의 철자여야 한다. 아니면 `NotOfType`이다. 모르는 철자의 `as`도 `NotOfType`이다. 단위 값의 기호가 `units`에 없으면 `UnitUnknown { symbol }`이다. `as`가 없는 묶음 A의 값은 1단계 그대로 선언된 타입으로 읽는다(동결한 묶음의 줄은 바뀌지 않는다, ADR 0028 E): 양, 정수, 참거짓(`values`만), 글, 낱말이 그 다섯이고, 1단계에 없던 타입(바이트, 주소, 경로, 이미지, 역할, 단위)의 값은 `as` 없이 `NotOfType`이다(16절의 41). 묶음 B의 `data`에서 양도 낱말도 아닌 값은 `as`가 있어야 한다: 없으면 `NotOfType`이다(S2-C 결정 23절의 1, 16절의 29).
- 이미지 값은 경로 값이므로 `path`다: 이미지라는 것은 선언된 타입(`ValueType::Image`)이 말하고 값은 지니지 않는다. 단위 기호의 값(`Value::Unit`, 계약 14를 계약 24가 넓힌 것)은 `unit`이다(S2-C 결정 31절의 10, 16절의 28과 44).

## 5. 받은 것을 버리지 않는다

- **읽는 글.** 하나의 JSON 객체이고 그 뒤에 다른 것이 없어야 한다. 아니면 `NotObject`다. 객체와 배열이 겹치는 깊이에는 코드 상수 상한 `MAX_DEPTH` = 128이 있고(`serde_json`의 재귀 한도와 같다), 더 깊은 글도 `NotObject`다. 읽기가 스택을 다 쓰지 않게 하려는 것이다. 뜻 없는 공백은 받는다(남의 어댑터는 공백을 쓸 수 있다). 쓰는 글에는 공백이 없다. 예외는 `RawJson` 멤버다: 받은 글 그대로 쓰므로 그 안의 공백도 그대로다(10절 2).
- **같은 키.** 한 객체에 같은 키가 둘이면 어느 깊이든 `DuplicateKey { key }`이고 아무 값도 고르지 않는다(FB-9). 불투명한 멤버(`settings` 같은 `RawJson`)와 모르는 멤버의 안쪽도 그렇다. 겹친 키가 여럿이면 글에서 먼저 나온 것을 든다.
- **없는 멤버, 틀린 타입.** 필요한 멤버가 없으면 `Missing { field }`, JSON 타입이 틀리거나 그 타입이 담을 수 없는 글(이름, 다이제스트, 십진수, 단위 기호, 시각, 범위 밖의 정수)이면 `WrongType { field }`이다. `field`는 실패한 층의 멤버 이름이다(FB-1): `host.version`이 없으면 `Missing { field: "version" }`이다. 이름을 보내는 쪽이 정하는 객체(`args`, `values`)의 원소가 객체가 아니거나 키가 이름이 아니면 `args`나 `values`이고, 배열 원소가 틀리면 그 배열 멤버의 이름이다.
- **모르는 철자.** `mode`, `outcome`, `origin`, `clock`, 오류의 `kind`에 이 판이 모르는 철자가 오면 `Known::Unrecognized(원문)`으로 지닌다. 아는 값이 대신하지 않는다(FB-2). 모르는 철자를 지니는 것은 묶음 A의 이 다섯 멤버와, 계약 29b가 더한 값의 `as`, 묶음 B의 `clock`, `origin`, `level`뿐이다. 기록 줄의 라벨에는 그 자리가 없다(8절, `hbs_record.md` 4.3절).
- **모르는 멤버.** 아는 객체에 모르는 멤버가 있으면 오류가 아니라 `Received::unknown_fields`에 이름을 받은 순서로 적는다. 중첩된 객체의 멤버는 읽은 객체에서의 경로를 점으로 이어 적는다(`values.amps.quality`, `data.errno`, 배열 원소는 0부터의 번호: `endpoints.0.extra`). `value`에는 그것이 들지 않는다. 그래서 그런 줄은 다시 쓰면 같은 바이트가 아니다. `RawJson` 멤버의 안쪽은 모양이 없으므로 모르는 멤버가 없다.
- **받은 뒤.** 계약 21이 정한다: 1단계에서는 모르는 철자, 모르는 멤버, 타입에 맞지 않는 값이 모두 "알아듣지 못함"이고 그 호출의 결과는 알 수 없음이며 받은 원문이 기록된다(OD-41, `hbs_record.md` 5.4절).
- **수.** 양은 문자열로만 다니므로 부동소수를 거치지 않는다. 정수 멤버의 `1.0`, `1e3`, 음수, 범위 밖은 `WrongType`이다.

## 6. 가상 시간 규약 (계획 3.12절)

1. 가상 시계는 엔진의 것이다. `hbs-sim.exe`가 시작할 때 0이고 `sim.advance`로만 움직인다.
2. `to_ns`는 절대 시각이고 지금의 가상 시각보다 작지 않다. 작은 값은 오류 `out_of_range`이고 아무것도 바꾸지 않는다. 호스트는 0만큼의 `sim.advance`를 보내지 않는다.
3. 시뮬레이터는 답하기 전에 `to_ns` 이하(같은 시각 포함)의 모든 규칙 활성화와 해제를 시각 순서로 적용한다. `delivered_through_ns`는 `to_ns`와 같다. 구독이 하나라도 있는 세션은 6.1절의 V3가 이 규칙을 넓힌다. 구독이 없는 세션에서는 이 규칙이 바이트 그대로 선다.
4. `device.invoke`는 시간을 움직이지 않는다. 그 값의 `t`는 [지금, 지금], `clock`은 `virtual`이다.
5. 시뮬레이션 실행에서 엔진 시계는 가상 시계다. 호스트는 `Effect::WaitUntil { at }`을 `sim.advance { to_ns: at }` 하나로 바꾸고, 답을 받은 뒤 `Input::TimeReached { now: at }`을 준다. 호스트는 시험 시간만큼 자지 않는다.
6. `deadline_ms`는 어댑터가 요청을 받은 때부터 실제 시간으로 잰다. 쌍둥이는 기다리지 않으므로 `hbs-sim.exe` 안에서 지나지 않는다. 시뮬레이션 실행에서 호출을 묶는 것은 호스트가 실제 시간으로 보는 시뮬레이터의 살아 있음이다: 호스트 한도 `sim_reply` 안에 답이 오지 않으면 `Input::PortLost`다. 그 한도는 `hbs_cli`의 상수이고 이유를 함께 적는다(ST-3, OD-40).
7. 같은 입력과 같은 요청 순서는 바이트로 같은 답을 준다. 시뮬레이터는 벽시계도 난수도 쓰지 않는다.

### 6.1 묶음 B가 넓힌 규칙 (계약 29b, 부록 C 2.5절)

구독(17.2절)이 있는 시뮬레이션 세션의 규칙이다. 구독이 없는 세션은 위의 1~7 그대로이므로 1단계의 대화록이 모두 그대로 맞다(OD-P-4).

- V1. 쌍둥이의 항목은 `t` = [순간, 순간], `clock` = `virtual`이고, 순간은 쌍둥이가 그 항목을 낸 가상 시각이다.
- V2. 시뮬레이터는 어느 요청에 답하기 전에, 구독된 스트림마다 걸려 있는 항목을 모두 `device.event`로 보낸다. 차례는 (순간, 구독을 연 차례, 낸 차례)이고, 구독과 순간마다 메시지 하나이며, 그 메시지의 `through_ns`는 그 순간이다. 그래서 동작이 낸 항목은 그 동작의 답과 경주하고 그 동작에 붙은 창이 센다(설계 6.5절). 한 순간의 항목이 `EVENT_ITEMS_MAX`를 넘으면 메시지 여럿으로 나누고, 나눈 순간의 마지막 메시지만 `through_ns`(그 순간)와 `clock`을 싣는다(꾸러미 S2-C 결정 34절의 8, `hbs_sim.md` 27절의 H27): 앞 메시지 뒤에도 그 순간의 항목이 남아 있다(B15).
- V3. `sim.advance {to_ns}`: 시뮬레이터는 시간을 `to_ns`를 넘지 않는, 구독된 스트림이 항목을 얻는 첫 순간까지 옮기고, V2로 보내고, `delivered_through_ns` = 그 순간으로 답한다. 그런 순간이 없으면 `to_ns`로 답한다. 구독이 없으면 답은 언제나 `to_ns`다(규칙 3). 그 답은 그 연결의 모든 구독에 워터마크다(B16의 (c)).
- V4. 보내야 할 메시지에 credit이 없으면 시뮬레이터는 `device.credit`을 기다린다. 기다리는 동안 입력을 읽고, 그사이 온 요청은 진행 중인 요청 뒤에 온 차례대로 답한다. 기다리다 입력이 끝나면 세션은 `hbs_sim.md` 23절처럼 끝난다.
- V5. 호스트는 `Effect::WaitUntil { at }`을 `sim.advance { to_ns: at }`로 바꾼다. 답 `delivered_through_ns` = `x`에 대해, `now < x ≤ at`이면 그 진행 동안의 모든 `Input::Stream` 뒤에 `Input::TimeReached { now: x }`다. 그 밖은 1단계처럼 `Input::PortLost`다(`hbs_cli.md` 11.3절). 그 진행 동안 스트림 메시지를 하나도 받지 않았는데 `x < at`이어도 `PortLost`(자세한 것 `not_understood`)다. `x`가 그 범위 안이어도, 그 진행 아래에서 받은 메시지가 실행 시계의 순간을 지니지 않거나(실행 시계의 `through`도 실행 시계로 알아들은 항목도 없다) 그 순간이 지금보다 이르거나 `at`보다 늦으면, 그 메시지는 V1~V3을 어겼으므로 `PortLost`(자세한 것 `not_understood`와 받은 `params`의 글)이고 엔진에 가지 않는다(꾸러미 S2-C 결정 40절의 4, 51절의 C8, `hbs_cli.md` 21.9절의 4). 지금과 같은 순간은 받는다. 답 `x`도 그 진행 아래에서 넘긴 메시지의 순간보다 이르지 않아야 한다. 규칙 5는 구독이 없는 세션에서 그대로다.
- V6. 규칙 7(같은 입력과 같은 요청 순서는 바이트로 같은 출력)은 양쪽 출력의 열마다 선다. 호스트의 요청 순서는 B8과 "걸린 교환은 하나"(`hbs_engine.md` 4.1절)가 정한다.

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

`record::encode_line`과 `decode_line`이 `Event` 하나와 `run.jsonl`의 한 줄을 서로 바꾼다. 두 함수는 그 기록의 단위 표를 받는다(8.1절). 줄의 꼴은 `hbs_record.md` 4절이 정한다: 키는 `k`, `n`, 줄 종류의 표 순서, 마지막에 `source`이고, 공백이 없고, 줄 끝은 쓰지 않는다. 그 꼴에 더해 이 크레이트가 지키는 것:

- **두 쪽의 대응.** `k`는 `EventBody`의 갈래다(`header refused fault safe_plan enter leave action read wait verdict safe end_state tail`). `verb`와 `reading`은 `<역할>.<이름>`이고, 읽을 때 첫 `.`에서 나눈다(이름에는 `.`이 없다). `step`의 `in`, `dut.in`, `sim_model.in`, `inputs[].in`은 `input` 필드다. `roles[].type`은 `RoleRef::type_id`의 글이다. `refused`의 `line`과 `column`은 `position`, `range`는 [시작, 끝]이다. `verdict`와 `reason`은 `Verdict::kind`와 `Verdict::reason`이고 읽을 때 `Verdict::from_parts`다.
- **동작 줄의 결과.** `ActionOutcome::Issued(o)`는 `outcome` = `o`의 철자다. `Refused(e)`는 `outcome` = `refused`, `error` = `e.as_str()`이고, `LimitRefused`는 `refusal`에 거부 항목(`LimitRefusal`, 아래)을, `LimitUnbound`는 `refusal`에 {`limit_kind`, `from`}을, `PreconditionUnverified`는 `precondition` {`reading`, `cause`}를, `EffectRefused`는 `detail` {`kind`: 효과 등급의 철자}를 쓴다. 거부된 동작의 `ActionEvent::detail`이 `Some`이면 `Unencodable`이다(`hbs_record.md` 4.6절). 읽을 때 `effect_refused`가 아닌 거부에 `detail`이 있으면 `WrongType`이다. 거부된 읽기(`ReadEvent::outcome`이 `Refused`)도 같다: `outcome` 뒤에 같은 `error`와 그 멤버를 쓰고, `effect_refused`이면 `detail` {`kind`}이며, `ReadEvent::detail`이 `Some`이면 `Unencodable`이다(`hbs_record.md` 18.1절, 16절의 48, 꾸러미 S2-C 결정 44절의 C2).
- **거부 항목**(`hbs_record.md` 4.1절). `LimitRefused`의 항목마다 먼저 `rule`(`LimitRule::as_str`)이고 그 뒤는 그 규칙의 멤버만이다: `above_max`는 {`rule`, `limit`, `limit_kind`, `bound`, `got`, `from`}(뒤의 다섯은 한계 항목 그대로), `negative`는 {`rule`, `limit_kind`, `got`, `from`}(`got`은 양), `incomparable`은 {`rule`, `limit_kind`, `got`, `from`}(`got`은 양이나 낱말). `negative`와 `incomparable`에는 어기지 않은 한계의 `limit`과 `bound`가 없다. 읽을 때 `rule`을 먼저 읽고(`LimitRule::parse`), 모르는 철자는 `WrongType { field: "rule" }`, 그 규칙의 멤버가 빠지면 `Missing { field }`, 그 규칙에 없는 멤버(`negative`의 `bound` 같은 것)는 다른 모르는 멤버처럼 `unknown_fields`에 경로로 적는다(`refusal.0.bound`). `incomparable`의 `got`은 아래 값의 규칙으로 읽는다(`unit`이 있으면 양, 없으면 낱말). 하한 미만의 `below_min`과 정적 진단의 `exceeded`는 한계 항목 그대로이고 `rule`이 없다. 기준: `foreign_setpoint.run.jsonl` 5줄(`above_max` 둘), 기록 `variants.lines`의 `n` 45(`negative`와 `incomparable`).
- **값.** 양은 {`value`: 십진수의 표준 글, `unit`: 기호}, 낱말은 {`value`: 낱말}, 그 밖의 값은 {`value`, `as`}(4.1절)다. 기록 줄의 값은 `hbs_record::LineValue`(양만 서는 자리는 `LineQuantity`)다(`hbs_record.md` 4.5절, 18절). 읽을 때 `as`가 있으면 그 종류의 값이다: 정수와 주소는 `i128`과 `u64`가 쓰는 글만(부호는 빼기뿐, 앞자리 0이 없다), 바이트는 소문자 16진 두 자리씩, 역할은 이름이고 아니면 `WrongType { field: "value" }`다. 단위는 그 기록의 단위 표의 기호이고, 표에 없는 기호(빈 글이 아닌 JSON 문자열)의 단위 값은 `LineValue::UnknownUnitValue`다(8.1절의 "표에 없는 기호", 16절의 56). 빈 기호와 문자열이 아닌 `value`는 `WrongType { field: "value" }`다. `as`가 있는 값에 `unit`이 있으면 `WrongType { field: "unit" }`, 모르는 `as`의 철자는 `WrongType { field: "as" }`다(16절의 42, 45). `as`가 없고 `unit`이 없으면 낱말(`Name`)로, 있으면 그 기록의 단위 표(8.1절)의 그 기호로 읽는다. 표에 없는 기호의 양은 `UnknownUnit`이다(8.1절의 "표에 없는 기호"). 읽을 때 `value`가 `Decimal`의 표준 글(`Display`가 내는 글)이 아니면, 예를 들어 `+12`, `-0`, `-0.0`이면, 문법에 맞지 않는 수와 같이 `WrongType { field: "value" }`다. 그래서 받아들인 십진수는 같은 글로 다시 쓰인다. `1.50`은 표준 글이다(`scale` 2). 인자, 읽은 값, 한계 항목과 거부 항목의 `bound`와 `got`, `below_min`, 진단의 `exceeded`, 판정의 `value`가 모두 이 규칙을 지난다.
- **없음은 없다.** `?`가 붙은 멤버는 할 말이 없으면 쓰지 않는다. 쓸 때 `Option`의 `None`과 빈 `below_min`은 멤버가 없는 것이다. 읽을 때 그런 멤버를 빈 값(`[]`, `{}`, `""`)으로 쓴 줄은 그 멤버 이름의 `WrongType`이다. 모든 `?` 멤버가 그렇다: `args`, `below_min`, `values`, `detail`, `text`, `refusal`, `precondition`, `exceeded`, 판정의 `value`, 읽기의 `step`, 값의 `unit`. `read`의 `values`는 `outcome`이 `done`일 때만 있고 다른 결과에 값이 있으면 `Unencodable`이다. `safe`의 `channels`는 언제나 있다.
- **시각과 시계.** 시각 멤버(`t`, `at`, `window`, `evidence`)가 하나라도 있는 줄에만 `clock`이 있다. 쓸 때 어긋나면(시각이 있는데 `clock`이 `None`, 또는 그 반대) `Unencodable`, 읽을 때 어긋나면 `Missing { field: "clock" }`이나 `WrongType { field: "clock" }`이다. `evidence`와 읽은 값의 `t`만 이른 쪽에 `null`을 받는다.
- **모르는 철자.** 기록 줄의 라벨(`k`, `source`, `clock`, `outcome`, `cause`, `scope`, `flow`, `rule` 같은 닫힌 표, `hbs_record.md` 4.3절)에 이 판이 모르는 철자가 오면 그 멤버의 `WrongType { field }`다. 기록 줄에는 `Known` 자리가 없다.
- **배제된 멤버.** 결과나 오류가 배제하는 멤버가 있는 줄은 읽을 때 그 멤버의 `WrongType`이다: `effect_refused`가 아닌 거부의 `detail`, 발행된 동작(`Issued`)의 `error`·`refusal`·`precondition`, 그 멤버를 갖지 않는 오류의 `refusal`과 `precondition`, `effect_refused`의 `detail.text`, `done`이 아닌 `read`의 `values`. 거부 항목 안에서 다른 규칙의 멤버는 위 "거부 항목"대로 `unknown_fields`다.
- **멤버 순서.** 읽을 때는 멤버의 순서를 보지 않는다. 쓸 때의 순서는 고정이다.
- **쓰지 않는 것.** `encode_line`이 `Unencodable`로 거절하는 것은 다시 읽으면 같은 값이 되지 않는 값이다: 시각과 시계의 어긋남, `done`이 아닌 읽기의 값, 거부된 동작이나 읽기의 `detail`, 항목이 없는 `limit_refused`, `limit_unbound`, `outside_region`, `arg_unfit`(꾸러미 S2-N14 수정 회차), 빈 `detail.text`, 빈 `resource`의 `path`(다시 읽으면 빈 값으로 쓴 `?` 멤버의 `WrongType { field: "path" }`), 이름이 같은 인자, 값, 회차 변수, 항목 필드 둘, 단위가 받은 단위 표의 그 기호의 단위가 아닌 양과 단위 값(읽을 때 같은 표로 읽기 때문이다), 그 줄의 결과·범위·흐름·연산이 배제하는 멤버(16절의 48), 이 판이 모르는 줄 종류, 값, 거부. 다시 읽으면 같은 `UnknownUnit`이 되지 않는 둘도 `Unencodable`이다(8.1절): 빈 기호(다시 읽으면 `WrongType { field: "unit" }`)와 쓰는 표가 가진 기호(다시 읽으면 `Known`). 쓴 그대로 지닌 단위 값(`UnknownUnitValue`)도 같은 둘이 `Unencodable`이다: 빈 기호(다시 읽으면 `WrongType { field: "value" }`)와 쓰는 표가 가진 기호(다시 읽으면 `Known`의 `Value::Unit`). S2-N12 전에는 `Int`·`Bool`·`Text`와 `as`가 붙는 값, `UnknownUnit`, 계약 29c의 줄과 멤버도 쓰지 않았다(22절). 본문의 `encode`도 같은 뜻으로 거절한다: 이 판이 아는 철자를 `Known::Unrecognized`로 든 값, 이름이 같은 인자나 값이나 필드 둘, 객체가 아닌 `identity`(3절), JSON 문자열도 `as`가 있는 참거짓도 아닌 인자의 `value`(4.1절), 항목이 `EVENT_ITEMS_MAX`를 넘는 `device.event`(17.1절).
- **계약 29c의 줄과 멤버.** `hbs_record`가 넓힌 철자 표(`InputKind`, `ScopeKind`, `Flow`, `ReadCause`, `Mode`, `hbs_record.md` 4.3절)는 그 표로 쓰고 읽는다. 단계 경로는 `ScopeSeg`의 일곱 마디를 모두 쓰고 읽는다(`hbs_record.md` 4.1절, S2-C 결정 11절과 12절의 1). 계약 29c의 새 줄 종류(`subscribe`, `mark`, `event`, `let`, `resource`)와 새 멤버(머리의 `packs`, `units`, `selection`, `images`, 제목이 없거나 `iter`가 있는 `enter`, `leave`의 `reason`, 동작의 `release`, 읽기의 `args`, `late`가 없거나 `until`이 있는 `wait`, 판정의 `hold`, `through`, `notes`, 행 j0의 멤버와 거부 철자, `refused` 진단의 데이터 `profile`·`safe_order`·`file`, `event`의 `through_raw`)는 `hbs_record.md` 4.2절과 18.1절의 표의 자리와 차례로 쓰고 읽는다(S2-N12, 22절). 표가 자리를 적지 않은 둘째 묶음의 거부 멤버(`group`, `region`, `image`, `identity`)는 `error` 바로 뒤, `refusal`과 `precondition`의 자리다(16절의 55).
- **같은 바이트.** `encode_line(decode_line(줄).value) == 줄`이 1단계와 2단계의 모든 기준 기록, 첨부, 두 `variants.lines`의 모든 줄에서 성립한다(2단계 기록은 그 머리의 표로, 22절). 기록 줄에 모르는 멤버가 있으면 `unknown_fields`에 적는다(5절). 기록을 읽는 쪽(`hbs_run_store`)이 그것을 받지 않는다.
- **머리 가림** `mask_header(line)`: `k`가 `header`인 줄에서 `MASKED_HEADER_FIELDS`의 자리(`tool.version`, `run`, `started_utc`, 모든 `inputs[].path`, 있는 모든 `inputs[].path_kind`. 마지막은 FX-CLI5, 8.4절)의 값을 글 `"*"`로 바꾸고 다른 바이트는 그대로 둔다. 정한 자리의 값이 문자열이 아니어도 바꾼다. 다른 줄은 그대로 돌려준다. JSON 객체가 아닌 줄은 `NotObject`다. 같은 키가 둘인 줄은 `DuplicateKey`다: 어긋남 없이 읽을 수 없는 줄은 가리지도 그대로 돌려주지도 않는다(그대로 돌려주면 가릴 머리 멤버가 가려지지 않은 채 남을 수 있다). 그 밖의 무엇도 가리지 않는다(TS-15, 계획 5장 규칙 7).

### 8.1 기록의 단위 표 (계약 29c의 저장 부분, 계획 2절의 18)

- **규칙.** 기록은 그 기록 자기 머리로 지은 단위 표로 쓰고 읽는다. 살아 있는 레지스트리로 읽지 않는다: 팩이 바뀌거나 떠난 뒤에도 기록은 읽힌다(설계 7장: 결과는 기록의 투영이다). 표를 짓는 것은 `unit_table(header)` 하나다(그 본문은 `pack_unit_table`이고 시뮬레이터의 표도 그것으로 짓는다, 19.2절).
- **`unit_table(header)`**(진짜). 제품 단위 표에 머리의 `units`(`hbs_record.md` 4.2절)를 `UnitTable::with_units`로 한 번에 더한 표와 그 호출이 준 문제들이다. `with_units`에 주는 목록은 머리가 처음 든 차례의 팩마다 하나이고, 팩마다 그 선언을 머리의 차례대로 담는다. 문제가 된 선언은 표에 없다(`hbs_schema.md`: 두 번 선언된 기호는 어느 쪽에도 들지 않는다). `units`가 없는 머리(1단계의 모든 기록)는 제품 표와 빈 문제 목록이다. 머리의 줄에는 양이 없으므로 머리 줄은 어느 표로도 같게 읽힌다.
- **줄 함수.** `encode_line(event, units)`와 `decode_line(line, units)`는 호출자가 그 기록의 머리로 지은 표를 받는다. 1단계 기록에는 제품 표이고, 표 인자는 1단계의 입력에서 두 함수의 답을 바꾸지 않는다(W-1). 두 함수의 답이 넓힘 전과 다른 1단계 입력은 S2-N12의 본문이 계약대로 바꾼 것뿐이고 22.2절의 목록이 전부다(W-2 (a)의 넘김, 17.5절): `Int`·`Bool`·`Text` 값의 쓰기, 표에 없는 기호의 양(`UnknownUnit`), `refused` 읽기 줄, 받은 값의 `as`. 1단계 기준 기록에는 그런 값이 없어 동결 바이트는 그대로다. `hbs_run_store`의 `read_run`과 `read_attachment`는 표를 받지 않고 스스로 짓는다(`hbs_run_store.md` 6절, 14절). 그래서 저장소의 호출자는 표를 고르지 않는다.
- **표에 없는 기호.** 계획(계약 29, "The unit table of a record")은 머리가 선언하지 않은 기호를 줄 오류도 짐작도 아닌 "그 글을 지닌 값"(이 버전이 모르는 값)으로 읽으라 한다. 그 값은 `hbs_record::UnknownUnit { value, symbol }`이고 기록 줄의 모든 값 자리(`LineValue`)와 양 자리(`LineQuantity`)에 설 수 있다(`hbs_record.md` 4.5절, S2-C 결정 23절의 3). 읽기(S2-N12): `unit`이 있고 그 기호가 표에 없으면, `value`를 다른 양처럼 표준 글의 `Decimal`로 읽고(아니면 `WrongType { field: "value" }`) 기호를 쓴 그대로 지닌다. 빈 기호는 지금처럼 `WrongType { field: "unit" }`이다(8절 "없음은 없다"). 쓰기(S2-N12): 지닌 수와 기호를 그대로 쓴다. 다시 읽으면 같은 값이 되지 않는 `UnknownUnit`은 `Unencodable`이다. 그런 것은 둘뿐이다: 빈 기호(읽기는 그 줄을 `WrongType { field: "unit" }`로 거절한다)와 쓰는 표가 가진 기호(읽기는 그 양을 `Known`으로 읽는다). 그 밖의 기호는 글자가 무엇이든(이름이 아닌 기호도, `with_units`가 표에 넣지 않은 기호도) 다시 읽으면 같은 기호의 `UnknownUnit`이다. 그래서 쓴 줄은 언제나 같은 값으로 다시 읽힌다(8절 "같은 바이트", `hbs_record.md` 4.5절과 같은 규칙). S2-N12 전에는 1단계의 답 `WrongType { field: "unit" }`을 지켰다(1단계 시험 `tests/lines`의 `a_value_is_a_quantity_of_the_product_table_or_a_word`가 박아 두었고, S2-N12가 W-2의 (a)의 넘김으로 그 기대를 바꿨다, 22절). 묶음 A와 B의 본문에서 모르는 기호는 그대로 `ValueFault::UnitUnknown`이다(4절): 받은 값은 선언된 타입에 대 보고, 장비의 답은 기록이 아니다. 단위 값(`as` `unit`)의 기호가 표에 없으면 양과 같은 규칙이다(S2-C 결정 42절의 2, 16절의 56): 읽기는 빈 글이 아닌 기호를 쓴 그대로 지닌 `hbs_record::LineValue::UnknownUnitValue { symbol }`으로 읽고(빈 기호는 `WrongType { field: "value" }`), 쓰기는 지닌 기호를 `{"value":"<기호>","as":"unit"}`으로 쓰며 다시 읽으면 같은 값이 되지 않는 둘(빈 기호, 쓰는 표가 가진 기호)은 `Unencodable`이다. 그 갈래는 값 자리(`LineValue`)에만 있다: 양만 서는 자리(`LineQuantity`)에는 단위 값이 서지 않는다.
- **머리 단위 선언의 문제**(S2-C 결정 24절의 9). `unit_table`이 돌려주는 `with_units`의 문제는 기록의 오류가 아니다. 머리 읽기(S2-N12)는 선언을 거르지 않고 쓴 그대로 `Header::units`에 둔다. 그래서 문제는 두 자리에서 보인다: 머리(기록을 보여 주는 쪽이 `unit_table(&header)`의 목록을 머리 곁에 보인다)와, 들지 못한 기호를 쓰는 값(`UnknownUnit`). 저장소(`RunStore::append`, `read_run`)는 그 목록을 따로 돌려주지 않는다: 돌려주는 머리에서 같은 목록이 다시 나온다(`hbs_record.md` 4.5절, 14절의 40).
- 머리의 `units`는 S2-N12부터 쓰고 읽는다(`hbs_record.md` 4.2절 끝). 머리 읽기는 선언을 거르지 않고 쓴 그대로 둔다: `with_units`가 받지 않는 선언도 머리에 남고, 그 문제는 `unit_table`이 표와 함께 돌려준다. 그 전에는 `units`가 있는 머리를 쓰지 않았고 읽을 때 모르는 멤버였다.

### 8.2 FX-ENG4: 모든 끝의 `not_run`과 `let`의 원천 (판정 96의 FX-ENG2 요청 1·3, FR-FNA-25)

판 2의 철자 표와 `let` 줄의 꼴을 넓힌다(`hbs_record.md` 기록 판 2 절의 FX-ENG4 하위 절, 아래 FX-STOP 절의 기록 판 2). 판 1의 줄은 바이트가 그대로다.

- **`not_run`의 `reason`.** `stopped` 다음에 `safety_requested`, `control_lost`, `port_lost`, `idle_expired`, `pause_expired`, `safe_plan_unstored`, `suspended`, `identity_mismatch`, `run_error`. 멤버와 차례는 그대로다.
- **`let`.** 멤버의 차례는 `step`, `name`, 원천 하나, `value`, `origin`?, `evidence`?, `clock`?이다. 원천은 `reading`(`<역할>.<읽기>`, 판 1과 같다), `command`(객체: `id`는 그 명령의 `command_value` 줄과 같은 id 글, `output`은 출력 이름), `from`(`$`가 없는 이름) 가운데 정확히 하나다. `origin`은 `reading`과 `command`에 반드시 있고 `from`에는 옮긴 이름이 출처를 지닐 때만 있다.
  - 읽기: 원천이 없으면 `Missing { field: "reading" }`. 둘 이상이면 `from`이 들었을 때 `WrongType { field: "from" }`, 아니면 `WrongType { field: "command" }`. `reading`·`command`의 `origin`이 없으면 `Missing { field: "origin" }`. `command` 안의 `output`이 없으면 `Missing { field: "output" }`. 이름이 아닌 `from`(`$s`)은 `WrongType { field: "from" }`.
  - 쓰기: `origin`이 없는 `reading`·`command` 원천은 `Unencodable`이다. 이 판이 모르는 원천(`LetSource`는 `#[non_exhaustive]`)도 `Unencodable`이다.

손 바이트(실제 기준, `tests/end_lines/`):

```text
{"k":"not_run","n":9,"step":{"in":"sha256:7777…","line":20,"path":["file","test:2"]},"title":"Output is off","reason":"safety_requested","source":"bench"}
{"k":"let","n":4,"step":{"in":"sha256:7777…","line":15,"path":["file","test:1"]},"name":"s","command":{"id":"demo.spin_sample@1","output":"speed"},"value":{"value":"7","as":"int"},"origin":"acknowledged","evidence":[3,5],"clock":"engine","source":"bench"}
{"k":"let","n":4,"step":{"in":"sha256:7777…","line":15,"path":["file","test:1"]},"name":"w","from":"s","value":{"value":"7","as":"int"},"origin":"acknowledged","source":"bench"}
{"k":"let","n":4,"step":{"in":"sha256:7777…","line":15,"path":["file","test:1"]},"name":"l","from":"level","value":{"value":"7","as":"int"},"source":"bench"}
```

`tools/policy/wire-keys.txt`에 `command` 원천의 멤버 `output`을 더했다(`command`, `id`, `from`은 이미 있다). 이유의 철자는 값이다. 시험: `tests/end_lines/`(손 바이트의 읽기와 쓰기, 원천 없음·둘·출처 없음의 거부), `tests/generated/`(세 원천의 생성 값 왕복).

### 8.3 FX-END: 끝 자체를 적는 줄 (판정 96의 FX-ENG4 요청 1)

기록 판 3에 줄 종류 `run_end`를 더한다(`hbs_record.md` 기록 판 2 절의 「끝 자체를 적는 줄」 하위 절). 다른 줄의 바이트는 그대로다. 읽기는 줄마다 읽으므로 판을 보지 않는다: 판 1·2 기록에 이 줄이 서거나 자기 줄이 있는 이유(`stopped`, `control_lost`, `port_lost`)를 지니면 접기가 `Misplaced`로 거부한다.

| `k` | `n`과 `source` 사이의 멤버, 이 차례 | 규칙 |
|---|---|---|
| `run_end` | `reason`, `step`?, `at`, `clock` | `reason`은 `NotRunReason`의 철자다(8.2절의 표). 다른 철자는 `WrongType { field: "reason" }`, 없으면 `Missing`. `step`은 위치가 없으면 없다. `at`(ns)과 `clock`은 언제나 있고, 없으면 `Missing` |

손 바이트(실제 기준, `tests/run_end_lines/`):

```text
{"k":"run_end","n":6,"reason":"safety_requested","step":{"in":"sha256:7777…","line":7,"path":["file","test:1"]},"at":5,"clock":"virtual","source":"simulated"}
{"k":"run_end","n":2,"reason":"idle_expired","at":9,"clock":"engine","source":"bench"}
```

`tools/policy/wire-fields.txt`에 줄 종류 `run_end`를 더했다. 멤버 이름(`reason`, `step`, `at`, `clock`)은 이미 `wire-keys.txt`의 일반 이름이다. 손 기준 기록 `fixtures/s7/ends/make-safe.run.jsonl`은 줄마다 읽고 같은 바이트로 다시 쓴다. 시험: `tests/run_end_lines/`(손 바이트의 읽기와 쓰기, 이유·시각·시계가 없거나 모르는 이유의 거부, 손 기준 기록의 왕복과 접기와 보고).

### 8.4 FX-CLI5: 머리 입력의 경로 종류 (판정 96의 FX-GEN2 요청 1, FX-MRG2 요청 1)

기록 판 3의 머리 `inputs` 항목에 선택 멤버 `path_kind`를 더한다(`hbs_record.md` 「기록 판 3: 입력 경로의 종류」). 다른 멤버와 줄의 바이트는 그대로다. 읽기는 판을 보지 않는다: 판 1·2 머리에 이 멤버가 있으면 접기가 `Misplaced { n: 0 }`로 거부한다.

| 자리 | 멤버, 이 차례 | 규칙 |
|---|---|---|
| 머리 `inputs`의 항목 | `kind`, `path`, `in`, `path_kind`? | `path_kind`는 `PathKind`의 철자(`from_root`, `as_received`)다. 다른 철자는 `WrongType { field: "path_kind" }`. 없는 항목은 `Header::path_kinds`의 그 자리가 `None`이고, 어느 항목에도 없으면 목록이 비어 있다. 쓸 때 `None`과 빈 목록은 멤버를 쓰지 않는다. 비지 않은 목록의 길이가 `inputs`와 다르면 `Unencodable`이다(종류를 다른 항목에 쓰지 않는다) |

손 바이트(실제 기준 `fixtures/s7/paths/paths.run.jsonl`의 머리에서, 다이제스트는 줄임):

```text
"inputs":[{"kind":"test","path":"tests/nothing.hbt","in":"sha256:52d4…","path_kind":"from_root"},…,{"kind":"type","path":"C:\\EXAMPLE\\packs\\std\\types\\supply.type.toml","in":"sha256:cb7c…","path_kind":"as_received"}]
```

**가림.** `mask_header`는 입력마다 `path_kind`가 있으면 그 값도 `*`로 쓴다(`MASKED_HEADER_FIELDS`의 다섯째). 경로와 종류는 함께 실행이 받은 폴더와 시작한 자리에 따른다. 멤버가 없는 기준 기록(1·2단계의 모든 기준)은 가린 바이트가 그대로다.

`tools/policy/wire-fields.txt`에 멤버 이름 `path_kind`를 더했다(일반 이름이 아니다). 철자는 값이다. 시험: `tests/path_kinds/`(손 기준의 왕복·접기·판 1·2의 거부, 멤버가 없는 항목과 없는 머리, 표 밖의 철자, 길이가 다른 목록, 가림), `tests/pin/`의 `the_mask_lists_are_the_contracted_members`.

### 8.5 FX-ENG5: 끝이 끊은 판정 줄 (판정 96의 FX-END 요청 3a·3b)

기록 판 3에서 `verdict` 줄의 `not_evaluated`의 `reason`에 끝의 철자를 더한다(`hbs_record.md` 기록 판 2 절의 「끝이 끊은 판정 줄과 뒤의 끝」). 줄의 멤버와 차례, 다른 줄의 바이트는 그대로다. 읽기와 쓰기는 지금처럼 `Verdict::from_parts`와 `Verdict::reason`이다: 철자 표가 `hbs_schema::NotEvaluatedReason`에서 넓어졌을 뿐이다. 판을 보지 않으므로 판 1·2 기록의 그 줄은 접기가 `Misplaced`로 거부한다.

- **철자.** `stopped` 다음에 `safety_requested`, `control_lost`, `port_lost`, `idle_expired`, `pause_expired`, `safe_plan_unstored`, `suspended`, `identity_mismatch`, `run_error`. 8.2절 `not_run`의 철자와 같다. 다른 철자는 지금처럼 `WrongType { field: "reason" }`이다.
- **뒤의 끝.** `run_end` 줄(8.3절)은 꼴이 그대로다. 한 기록에 이유가 다른 `run_end`가 여럿 설 수 있다(뒤의 끝).

손 바이트(실제 기준, `tests/cut_lines/`):

```text
{"k":"verdict","n":24,"step":{"in":"sha256:7777…","line":12,"path":["file","test:1"]},"mode":"expect","samples":0,"verdict":"not_evaluated","reason":"safety_requested","source":"simulated"}
```

`tools/policy/wire-fields.txt`와 `wire-keys.txt`는 그대로다: 이유의 철자는 값이다. 손 기준 기록 `fixtures/s7/ends/cut-lines.run.jsonl`과 `stop-then-make-safe.run.jsonl`은 줄마다 읽고 같은 바이트로 다시 쓴다. 시험: `tests/cut_lines/`(끝마다의 손 바이트와 모르는 철자의 거부, 손 기준 기록의 왕복과 접기와 보고).

#### 8.5.1 FX-PORT: 포트 상실이 끊은 판정 줄 (판정 96의 FX-ENG5 요청 1)

줄의 꼴은 그대로다: 8.5절의 `not_evaluated`, 이유 `port_lost`. 바뀐 것은 엔진이 그 줄을 쓰고(`hbs_engine.md` 17.12.4절) 접기가 판 3의 `fault` `port_lost` 뒤에 그 줄의 자리를 주는 것이다(`hbs_record.md` 「포트 상실이 끊은 판정 줄」). 판을 보지 않으므로 판 1·2 기록의 그 줄은 지금처럼 접기가 `Misplaced`로 거부한다.

손 바이트(실제 기준 `fixtures/s7/ports/sim_lost.run.jsonl`의 9행):

```text
{"k":"verdict","n":8,"step":{"in":"sha256:c471…","line":9,"path":["file","test:1"]},"mode":"expect","samples":0,"verdict":"not_evaluated","reason":"port_lost","source":"simulated"}
```

손 기준 기록 `fixtures/s7/ports/sim_lost.run.jsonl`, `a_sim_lost.run.jsonl`, `stream_faults.run.jsonl`(판 3)은 줄마다 읽고 같은 바이트로 다시 쓴다. 넓힌 판 1 기준(`fixtures/s1/runs/sim_lost`, `fixtures/s2/runs/a_sim_lost`, `stream_faults`)은 바이트가 그대로이고 이 절의 시험이 둘을 견준다. 시험: `tests/port_lines/`(손 기준의 왕복과 타입 있는 꼴과 접기, 끊은 줄을 빼면 판 1 기준과 같다는 것, 판 1·2 머리에서의 `Misplaced`, `a_sim_lost`가 `record-version.cases`만 바꾼 머리와 1단계 기록의 줄이라는 것).

### 8.6 FX-ASK1: 사람의 줄 (기록 판 4, ADR 0043)

줄 종류 둘 `ask`, `operator`와 판정 줄의 모드 `ask`, `node_error`의 단계 `operator`, 미평가와 판정 불가의 이유 `no_operator`, `operator_timeout`을 더한다. 멤버의 차례는 `step`, `text`, `answer`, `t`, `clock`이고 모두 있어야 한다. `answer`는 `ask`가 `yes no none timeout`, `operator`가 `confirmed none timeout` 가운데 하나다. 그 밖의 답(다른 줄의 답, 모르는 철자)은 `WrongType { field: "answer" }`이고 쓰는 쪽도 그런 줄을 쓰지 않는다(`Unencodable`). 읽기는 줄마다이고 판을 보지 않는다: 판 1~3 기록의 이 줄과 철자는 접기가 `Misplaced`로 거부한다(`hbs_record.md` 「기록 판 4: 사람의 줄」). 출처는 줄 종류다. `origin` 멤버는 없다.

손 바이트(실제 기준 `fixtures/s9/operator/operator.run.jsonl`의 7~10행, 다이제스트는 줄였다):

```text
{"k":"ask","n":6,"step":{"in":"sha256:c2f3…","line":8,"path":["file","test:1"]},"text":"Is the LED green?","answer":"none","t":[0,0],"clock":"virtual","source":"simulated"}
{"k":"verdict","n":7,"step":{"in":"sha256:c2f3…","line":8,"path":["file","test:1"]},"mode":"ask","samples":0,"verdict":"inconclusive","reason":"no_operator","source":"simulated"}
{"k":"operator","n":8,"step":{"in":"sha256:c2f3…","line":9,"path":["file","test:1"]},"text":"Press the reset button","answer":"none","t":[0,0],"clock":"virtual","source":"simulated"}
{"k":"verdict","n":9,"step":{"in":"sha256:c2f3…","line":10,"path":["file","test:1"]},"mode":"expect","samples":0,"verdict":"not_evaluated","reason":"no_operator","source":"simulated"}
```

- `ask`와 `operator`는 다른 크레이트의 글자로도 쓰인다(`hbs_script`의 머리 키워드, 다른 시험의 글자). 그래서 `tools/policy/wire-fields.txt`에 넣지 않았다. 새 멤버 `answer`는 `tools/policy/wire-keys.txt`에 더했다(수정 회차 1의 F4): 이 크레이트 밖의 Rust 글자에서 JSON 키 꼴(`"answer":`)은 거부되고 맨 낱말은 그대로 쓴다(`hbs_assist`의 메시지 조각 종류). `step`, `text`, `t`, `clock`은 이미 그 목록에 있다.
- 시험: `tests/person_lines/`(답마다 줄의 왕복, 다른 줄의 답과 모르는 철자의 거부, 손 기준 둘(`operator.run.jsonl`, `cut.run.jsonl`)의 왕복과 접기, 판 3 머리·판정 줄 없는 `ask`·답과 다른 판정·끊음 없는 미평가·모드 `expect`의 `inconclusive(no_operator)`·`ask` 줄 없이 판정된 모드 `ask`·판 3의 단계 `operator`인 `node_error`·정리 안의 `not_evaluated(no_operator)`의 `Misplaced`). `tests/pin/`은 판 4를 박는다.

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
| `sim_faults` | 21 | 1단계 시뮬레이터 | 시뮬레이터 자신이 주는 오류 넷(아래). 1단계 판의 답이다 |
| `peer_faults` | 39 | 재생 상대 | `peer_faults.hbt`의 열 테스트(`hbs_record.md` 11.1절)와 끝의 `commanded` 거짓 |
| `sim_lost` | 15 | 재생 상대 | `pass`를 첫 창 표본의 요청까지 따르고 `! exit 1` |

- **`sim_faults`**(시뮬레이터 호스트의 시험, S1-14가 `hbs_rpc::connect_device`로 요청을 하나씩 보낸다): 열고 안전 계획을 저장한 뒤 차례로 묶음 A에 없는 메서드 `device.subscribe`(`params` `{}`) → `unsupported`, `sim.advance` 100 000 000 → 정상, `sim.advance` 99 999 999 → `out_of_range`, 타입에 없는 멤버 `trip`의 `device.invoke` → `unsupported`, 판 1을 다시 저장하는 `device.safe_plan` → `out_of_range`, 그리고 닫는다. 네 오류에는 `detail`이 없다(16절 5). 이것은 1단계 판의 답이다: S2-N15 뒤의 시뮬레이터는 `device.subscribe`(`params` `{}`)를 묶음 B의 메서드로 읽어 `rejected`로 답한다(21.1절의 5). 2단계의 기준은 `a_sim_faults`다(21절). 동결한 1단계 대화록은 그대로다.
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
7. 전송 필드 이름은 이 크레이트 밖의 Rust 글자에 없다(gate의 `wire-fields.txt`, `wire-keys.txt` 훑기). 계약 29b가 `through_ns`와 `mark_seq`를 `wire-fields.txt`에 더했다.
8. 닫힌 철자 표(`Method`, `OpenMode`, `Outcome`, `ErrorKind`, 계약 29b의 `LogLevel`, `ValueKind`)의 `parse`는 `as_str`이 주는 철자만, 같은 대소문자로 안다.
9. 계약 29b: `Method::direction`, `kind`, `class`는 17.1절의 표 그대로다. 묶음 B의 본문과 `data`, `ratings`의 변환은 17.1절과 17.3절의 꼴로 쓰고 읽는다(S2-N12). `decode(encode(x)) == x`가 그 모두에 선다.
10. 계약 29c의 저장 부분: 기록은 그 머리로 지은 단위 표로 쓰고 읽는다(8.1절). 같은 표로 쓴 줄은 같은 표로 같은 사건으로 읽힌다.
11. 계약 29c(S2-C3): 기록 줄의 값은 그 줄이 쓴 것과 다른 값이 되지 않는다. 표에 없는 기호의 양은 쓴 그대로 지닌다(`UnknownUnit`, S2-N12. 그 전의 판은 `WrongType`으로 읽지 않았다). 어느 판도 그 양을 다른 단위나 낱말로 읽지 않는다.
12. S2-N12: 한 값은 기록 줄, 묶음 A의 `values`와 `args`, 묶음 B의 `data`에서 한 철자다(4.1절). 다른 것은 읽을 때 수의 문법뿐이다.
13. S2-RF-N: `event_from_wire`는 `Event`의 `Body::decode`가 읽는 것만 같은 값으로 읽고 같은 오류로 거절한다. 항목의 글은 받은 메시지의 그 원소 그대로이고, 모르는 멤버는 읽기가 찾은 자리(어느 항목 안, 또는 항목 밖)의 것이다(23절).

## 11. 호출자가 가정하면 안 되는 것

- 복호한 값이 타입 모델에 맞는다. 맞는지는 `value_from_wire`가 선언에 대 본다.
- `outcome: done`이 판정이다. 교환이 어떻게 끝났는지일 뿐이다.
- 답이 온다. 오지 않는 것은 `hbs_rpc`의 `NoResponse`다.
- 오류의 `message`가 종류 밖의 뜻을 가진다. `code`와 `message`가 `kind`와 맞는다(받은 그대로다).
- `commanded` 참이 안전 상태에 이르렀다는 뜻이다. 보냈다는 것뿐이다.
- 모르는 멤버가 든 줄을 다시 쓰면 같은 바이트다.
- 값의 `t`와 `clock`이 판정에 쓰인다. 적기만 한다(설계 7장).
- 1단계의 시뮬레이션 세션 밖의 값(다른 `driver`, `address`, 끝점)에 뜻이 있다. 묶음 A는 그것을 옮길 뿐이다.
- 묶음 B에 대해 가정하면 안 되는 것은 17.4절이다. 기록의 단위 표가 살아 있는 레지스트리의 것이다: 기록 자기 머리의 것이다(8.1절).

## 12. 이 단계에 없는 것과 넓히는 계약

| 없는 것 | 어디서 오나 |
|---|---|
| `driver.discover`, 벤치 세션의 제어, 제어 메시지 "안전 상태로" | 4단계에서 더한 장비 탐색과 벤치 제어는 29~31절, 시뮬레이션 제어는 25절(33c) |
| 디버그 메시지 | 5단계에 묶음 C의 자라는 규칙으로 더한다 |
| `command.run`, `host.*` | 묶음 D |
| 메서드 이름 `fixture.no_such_method` | 어느 묶음에도 오지 않는다: 기준 파일이 "어느 묶음에도 없는 메서드"에 쓰는 예약한 이름이다(21.1절) |
| `settings`, `target`, `identity`의 내용, `unit`·`sent`·`mode: safe_only`를 만드는 쪽 | 계약 23, 31, 32. 묶음 B의 동결은 그 셋의 JSON 타입만 덮는다(14.1절의 (d)). `ratings`의 내용은 17.3절, 시뮬레이션의 `groups`와 `ratings`는 계약 24(`hbs_sim.md`) |
| 지식 스냅샷의 모양, 적합성 벡터 | 그 묶음의 계약, 적합성은 계약 34c |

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

다른 꾸러미가 이 계약의 기준으로 닫는 것: `hbs_simhost`(S1-14)는 시뮬레이터 대화록 다섯과 `sim_faults`의 요청에 바이트로 같은 답을 주고(가린 뒤. 1단계 판의 일이다. 2단계의 `hbs_simhost`는 1단계 대화록을 읽지 않고 `a_<id>`와 2단계 대화록을 견준다, 20.10절, 21.3절, `hbs_sim.md` H48), `hbs_cli`(S1-15)는 재생 상대의 일지가 대화록의 `> ` 줄과 같다는 것(가린 뒤)과 `variants.lines`의 응답마다의 대응(계약 21의 표)을 본다. `hbs_run_store`(S1-13)는 `encode_line`과 `decode_line`으로 기록을 쓰고 읽는다.

## 14. 동결 (ACC-1.8, OD-41)

1단계의 마지막 병합 뒤 주도 세션이 계약 18과 기록 핵심을 "동결"로 두었다. 동결이 덮는 것: 메서드 집합, 멤버 이름과 순서, 오류 객체, 기록 줄 종류와 그 멤버. 불투명한 멤버(`settings`, `target`, `identity`, `ratings`)는 JSON 타입만 고정되고 내용은 뒤의 계약이 정한다. 그 뒤로 메시지나 기록 줄의 변경은 계약 변경 꾸러미를 거친다(`architecture/interfaces.md` 5절). 멤버나 열거 값 하나를 더하는 것도 계약 변경이다.

2단계의 규칙(OD-9, ADR 0028 E): 동결한 묶음의 메시지와 줄은 바뀌지 않는다. 뒤의 묶음은 메서드, 줄, 선택 멤버를 더하고, `PROTOCOL`, `RECORD_VERSION`, 판 줄은 오르지 않는다. 줄 함수의 단위 표 인자(그 기록 자기 머리로 짓는다)는 Rust 표면이고 바이트가 아니다. 계약 29b가 묶음 A에 더한 것(선택 멤버 `as`, `ArgValue::value`의 `RawJson`)은 1단계 줄의 바이트를 바꾸지 않는다(17.7절). 묶음 B는 2단계 끝에 동결했다(14.1절).

그 뒤의 판(판정 「문서 2차에 더함」의 FX-MRG5 행): 이 규칙은 2단계의 것이다. 기록 판 `RECORD_VERSION`은 기록 형식을 바꾼 계약 변경 꾸러미가 올렸다. FX-STOP이 2(`hbs_record.md` 「기록 판 2」), FX-GEN2가 3(「기록 판 3」), FX-ASK1이 4다(「기록 판 4」). 읽기는 판 1~4를 받는다(`RECORD_VERSIONS_READ`). 앞 판의 기준 기록은 바이트가 그대로다. `PROTOCOL`은 1 그대로다.

### 14.1 묶음 B의 동결 (계약 29, 2026-11-22, 2단계 끝)

주도 세션이 묶음 B 문서의 열린 항목을 닫고(꾸러미 S2-C 결정 57절의 1~3) 묶음 B를 동결했다(결정 56절의 4, 57절, 계획 4절 계약 29, ACC-2.8). 그 뒤로 아래 (a)~(g)의 바이트와 뜻을 바꾸는 것은 계약 변경 꾸러미를 거친다(`architecture/interfaces.md` 5절). 자라는 규칙은 위의 2단계 규칙 그대로다(OD-9, ADR 0028 E): 동결한 메시지와 줄은 바뀌지 않고, 뒤의 묶음은 메서드, 줄, 선택 멤버를 더하며, `PROTOCOL`, `RECORD_VERSION`, 판 줄은 오르지 않는다. 기록 판은 그 뒤 계약 변경 꾸러미가 2, 3, 4로 올렸다(14절의 「그 뒤의 판」).

**덮는 것.**

- (a) 묶음 B의 다섯 메서드(`device.subscribe`, `device.mark`, `device.credit`, `device.event`, `log`), 그 방향, 종류, 칸, 멤버와 그 차례(17.1절), 뜻 B1~B17(17.2절)과 넓힌 가상 시간 규약 V1~V6(6.1절), 오류의 뜻(17.1절. 오류 객체는 묶음 A의 것이다).
- (b) 기록 부분 B(계획 3.4절, `hbs_record.md` 4.2절, 18절, 19절): 줄 `subscribe`, `mark`, `event`, `let`, `resource`, 넓힌 머리(`packs`, `units`, `selection`, `images`), 행 j0, 꾸러미 S2-N14(`arg_unfit`), 꾸러미 S2-RF-N(`no_segments`)의 철자. 가릴 머리 필드는 `hbs_record.md` 4.4절의 넷 그대로다: 2단계 머리 멤버에는 경로가 없다. 첨부 파일(`hbs_run_store.md` 14절)의 줄은 기록 줄과 같은 꼴과 코덱이다(기준 `s3_cycle.trace.jsonl`).
- (c) 묶음 A에 더한 선택 멤버 `as`와 그 여덟 철자 `text int bool bytes address path role unit`(4.1절). 단위 값 `as: "unit"`의 기준은 4.1절의 철자와 손으로 쓴 시험이다(`tests/bundle_b`의 `a_unit_value_is_spelled_with_as_unit_in_args_values_and_data`, `tests/line_values`). 그 줄의 기준 파일은 없고 새로 두지 않는다(20.7절, 결정 57절의 3).
- (d) `ratings`의 내용(17.3절). `settings`, `target`, `identity`는 그대로 JSON 타입만 고정한다(12절, 계약 23, 31, 32).
- (e) `EVENT_ITEMS_MAX` = 32와 그 위를 읽을 때의 거절(17.1절).
- (f) 예약한 메서드 이름 `fixture.no_such_method`(21.1절).
- (g) 기준 세션이 고정하는 호스트 상수(계약 29f): 처음 credit `STREAM_CREDIT` = 1, 메시지를 엔진에 넘기고 그 기록 줄을 덧붙인 뒤에 credit을 주는 차례(B8, 20.2절). 1단계가 `CALL_DEADLINE_MS`를 고정한 것과 같은 성질이다.

**빌린 철자.** 기록 줄이 싣는 다른 계약의 철자(팩 항목의 `state`(계약 26), 진단의 `kind`(계약 15, 25), 사전 점검 거절의 `kind`(`PreflightKind::as_str`, 계약 25), `subject`의 꼴(`identify.check[<n>]` 같은 것))는 동결 때 있던 그대로 동결했다. 그 계약은 철자를 더하기만 한다(결정 57절의 3).

**`hbs_rpc`(계약 29a).** 29a에는 바이트가 없다: 프레임과 id(`rpc:N`)는 계약 10의 것이고, 29a는 칸과 차례를 정한다(`hbs_rpc.md` "묶음 B의 추가"). 묶음 B는 칸의 차례(`Urgent` < `Flow` < `Normal`)와 받는 차례(응답이 준비되면 그보다 먼저 읽은 메시지는 모두 사건이거나 버린 수로 세어져 있다)에 기댄다. 아무것도 이 둘을 약하게 하지 않는다. 계약 20의 상태는 `골격 병합` 그대로다(결정 57절의 3).

**이름 붙인 한계.** 묶음 B는 아래 한계와 함께 동결했다. 저마다 무엇이 닫는지를 적는다(결정 57절의 4). 바이트에 자리가 없는 한계를 뒤에 선택 멤버로 닫는 것은 자라는 규칙 안이다.

| # | 한계 | 닫는 것 | 자리 |
|---|---|---|---|
| 1 | 레벨 스트림의 소비자가 없다(OD-56 (a)): 레벨은 2단계에서도 폴링으로 본다 | 계약 32 | `hbs_engine.md` 16.5절, 16.18절, `hbs_sim.md` 27절 |
| 2 | 워터마크를 벤치 시계에 잇는 대응이 없다: E3과 B16 (a)는 시뮬레이션 실행에서만 선다 | 계약 32 | 17.2절의 B16, `hbs_engine.md` 16.4절, `hbs_cli.md` 21.3절 |
| 3 | `device.event`의 메시지 수준 모르는 멤버(이름과 값)를 기록하지 않는다: `event` 줄은 항목의 원문과 워터마크만 지닌다(결정 40절의 6). 2단계에서는 닿지 않는다 | 3단계 어댑터 계약. 바깥 팩 드라이버가 돌기 전에 | `hbs_record.md` 19.4절, `hbs_cli.md` 21.7절 |
| 4 | `reply_lost`가 받은 메시지에 포트를 잃어 버린 쓴 요청도 덮는다: 맞는 낱말이 없어 그 교환을 `unknown {kind: reply_lost}`로 적는다(결정 51절의 C9 (a)). 교환을 잃은 실제 이유는 같은 순간의 `fault` 줄이 말한다 | 3단계 기록 계약 | `hbs_record.md` 5.4절, `hbs_cli.md` 6.5절, 11.1절, 21.9절의 3 |
| 5 | 구독 글이 빈 `subscription_unknown`은 기록할 수 없다: 빈 `text`는 거절되어(8절) 종료 4이고 기록은 미완이다(결정 51절) | 3단계 기록 계약 | `hbs_record.md` 5.4절, `hbs_cli.md` 21.6절 |
| 6 | B8: 원격 측정이 safe를 싣는 연결을 넘치게 하지 못한다는 것을 보이지 않았다. `hbs_rpc`의 몫(손실 허용 여유와 stderr의 규칙, `Flow` 칸이 찬 거절과 끝난 전송을 호출자가 가르지 않음, 꾸러미 S2-R 계약의 문제 11)과 받는 쪽 `Server`의 송신 칸이 하나라 답이 그 앞에 쌓인 알림 뒤에 서는 것이 든다 | 3단계 안전 관문(결정 39절의 5, 54절의 1) | 17.2절의 B8, `hbs_rpc.md` "묶음 B의 추가", `hbs_cli.md` 21.4절 |
| 7 | `start … arg=v`의 인자를 보내지 않는다: 맞춤은 인자를 받지만 `Effect::Subscribe`와 `device.subscribe`(B1)에는 인자가 없다. 2단계에는 매개변수가 있는 스트림을 선언한 팩이 없다 | 3단계: 사용자 팩을 읽기 전에 `Engine::new`가 인자를 단 `start`를 거부한다(결정 57절의 3) | `hbs_engine.md` 16.26절의 3, 16.29절 |
| 8 | 정적 검사의 거부와 사전 점검의 거절이 `refused` 줄의 `stage` `preflight`와 stderr의 낱말을 함께 쓴다(정직성 규칙 3, 결정 51절의 8). 1단계에 동결한 기록 핵심의 일이다 | 3단계 기록 계약 | `hbs_record.md` 4.2절, 18.1절, `hbs_cli.md` 21.11절 |
| 9 | 판정 줄이 없는 노드(`wait $d`, `repeat $n`)의 오류 원인을 적는 줄이 없다: 기록에는 그 값을 채운 `let` 줄과 흐름 `stopped_on_error`만 남는다(결정 49절의 2) | 3단계 기록 계약 | `hbs_record.md` 19.4절, `hbs_engine.md` 16.11절 |
| 10 | 기록 길이에 상한이 없고 fold가 기록 전체를 메모리에 읽는다(arch-3, 결정 34절의 11) | 3단계 | `hbs_record.md` 6절, `hbs_run_store.md` 6절 |

`hbs_run_store.md` 11절의 프로젝트 안 기록 자리 `.hbstudio\runs`와 한 `out`에 여러 실행이 동시에 쓰는 일은 묶음 B가 아니다: 그 문서에서 열린 채로 3단계를 가리킨다(결정 57절의 4).

### 14.2 묶음 C의 동결 (계약 33, ACC-3.13, 3단계 끝)

3단계 안전 관문을 통과한 묶음 C의 바이트와 소비 범위를 아래에 기록한다. 장비 프로토콜 판과 기록 판은 1이다. 동결한 A·B의 바이트와 기준 파일은 14절과 14.1절을 따른다.

| 범위 | 동결한 내용 | 검증 근거 |
|---|---|---|
| 33a, 33b 장비 | 안전·kick·흐름·일반 송신의 우선순위, `device.cancel`, `device.kick`, `device.health`, `tunnel.write`, `tunnel.read`의 방향과 몸. 초기화 답의 `eof_deadline_ms?`, `latency_bound_ms?`, 열기 답의 `received?`, `control_lines?`, 채널 안전 답의 `reason?`과 그 원문·생략 규칙. 24절, 28절과 계약 31의 kick 칸 | `hbs_wire/tests/bundle_c`의 독립 바이트, `hbs_adapter/tests/serving`의 취소·안전 이유·실패 뒤 다음 채널, `hbs_driver_std/tests/runtime`의 요청과 응답, `hbs_cli/tests/pack_commands`의 양방향 터널과 EOF 안전 바이트 |
| 33c, 33d 엔진 제어 | 25절의 악수·종료, 시작·정지, 심장박동, 진행·credit·끝 알림. 오류 종류·철자와 선택 필드, 처음 진행과 합침, 흐름과 종료 순서, 25.4절의 가변 필드 가림. 시작 응답 유실은 클라이언트의 `결과 불명`이며 시작을 재전송하지 않는다 | `fixtures/s3/transcripts`의 손 대화록과 대본, `hbs_cli/tests/control`의 실제 엔진, `hbs_engine_client/tests/real`과 `tests/replay`, `hbstudio/tests/run`의 실제 시뮬레이션 제어 세션 |
| 3단계 실행 기록 | 26절의 머리·역할·신원·Job·능력별 검증 수준, 안전 결과와 끝 상태 이유, 미지 사건 필드의 원문, 미실행 단계와 차단 원인, 정적 거절과 기록 실패, 가드 거절의 넓힘. 새 줄 `arm`, `pause`, `ladder`, `connection`, `control_lost`, `journal_failure`, `node_error` 및 그 줄의 시계·원천·선택 값 | `fixtures/s3/runs`의 손 기록과 `hbs_wire/tests/stage_three_record`의 양방향 바이트, `hbs_cli/tests/control`의 실제 실행 기록. 개별 변형 줄의 검증 범위는 26.3절과 27절 |

**이름 붙은 한계**

1. 값이 있는 `control_lines` 네 비트는 `fixtures/s3/transcripts/variants.lines`와 코덱에서 검증했다. 제품 드라이버의 터널 시험은 멤버의 부재를 검증했다. 값을 가진 실제 COM 열기 응답이 드라이버에서 탐침까지 전달되는지는 소유자 확인 필요(장비 없음)다. 실장비 미검증.
2. 워치독·건강 질의를 선언한 손 기술 파일은 제품 드라이버 프로세스에서 kick 바이트와 건강 응답 세 종류를 검증했다. 제품에 실린 템플릿과 demo의 적합성에서 kick 선언이 없으면 전송할 kick 바이트가 없다. 건강 질의 선언이 없는 어댑터는 장비 IO 없이 `unknown`과 이유를 답한다. 실제 계측기의 워치독 주기와 건강 응답은 실장비 미검증이다.

**자라는 규칙**은 등록부 5절, 14절과 ADR 0032 I를 따른다. 4단계는 소비자가 생길 때 `driver.discover`, 벤치 세션 제어와 “안전 상태로”를 더하고 그 단계 끝에 동결한다. 5단계는 디버그 메시지를 더하고 그 단계 끝에 동결한다. 새 메서드·기록 줄·선택 멤버는 계약 변경으로 추가하며 기존 바이트와 판을 보존한다. 공개 안정 선언은 소유자의 실장비 검증 뒤에 한다.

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

S1-12와 이웃 계약(19, 21, 44)이 이 문서만 읽고 구현하므로 계약 단위가 1~13을 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 14~23은 S1-12와 S1-12b가 구현하며 고른 읽기와 검토가 낸 계약의 문제이고 주도 세션이 받아들였다(결정 12절, 13절, 14절). 24~34는 계약 29b와 29c의 저장 부분(꾸러미 S2-C2 행 e2와 그 수정 회차)이, 35~38은 S2-C3의 29c 단위가 정했고 주도 세션이 받아들였다(꾸러미 S2-C 결정 23~25절, 31절, 42절의 2. 행마다의 근거 칸). 32행과 33행은 그때의 판이다(S2-N12와 S2-N15가 바꿨다). 39~56은 구현 꾸러미 S2-N12가 고른 읽기이고 주도 세션이 확인했다(S2-C 결정 57절. 별도 검토 S2-N12와 결정 42절의 3, 43절, 44절).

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
| 9 | 1단계의 판: 기록 줄의 단위 기호는 제품 단위 표로 읽고, 표에 없는 기호는 `WrongType`이었다(8절). 지금은 계약 29c의 저장 부분이 표를 그 기록 머리로 짓고(8.1절, 30행), 표에 없는 기호의 양은 S2-N12부터 `UnknownUnit`이다(27행, 35행) | 계획: `decode_line(line)`에 단위 표 인자가 없다 |
| 10 | 1단계의 판: `value_to_wire`는 `Bool` 인자를 `Unencodable`로 답했다. S2-N12부터 참거짓 인자는 `{"value":true,"as":"bool"}`이다(4절, 43행). `value_from_wire`는 단위를 바꾸지 않는다(4절) | 계획 3.8절: "bool = JSON bool"(값), `ArgValue::value`는 `String` |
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
| 24 | 값의 `as`는 철자 표 `ValueKind`(행 e2에서는 `text int bool bytes address`의 다섯. 지금은 `path`, `role`, `unit`을 더한 여덟이다, 28행, 36행)이고, 본문 구조체에서는 `kind: Option<Known<ValueKind>>`(필드 이름 `kind`: `as`는 Rust의 예약어다), `unit` 뒤에 쓴다. 본문에서 모르는 철자는 `Known::Unrecognized`로 지닌다(4.1절) | 계획 2절의 9와 OD-6: "member `as` beside `value`", 세 자리. 부록 C 3.2.2의 `DataValue`에는 `as`가 없었다(OD-6의 통일 전에 쓰였다). 모르는 철자의 자리는 3.2.3절의 "unknown spellings kept in `Known`"을 따랐다. S2-C2 행 e2 |
| 25 | `ArgValue::value`는 `RawJson`이다. 행 e2의 판은 그 안에 JSON 문자열만 쓰고 읽었고, S2-N12부터 `as`가 있는 인자의 JSON 참거짓도 쓰고 읽는다(4.1절, 43행). 받은 글은 이스케이프까지 그대로 지니고, 다시 쓰면 받은 바이트다(17.5절) | ADR 0028 D: 참거짓 인자는 JSON `true`/`false`에 `as`. `String`으로는 담을 수 없다. 묶음 A 구조체의 모양 바뀜이라 이 행이 하류를 맞췄다(17.7절). S2-C 결정 23절의 2(OD-9)가 받아들였다. S2-C2 행 e2 |
| 26 | `ratings`의 내용은 JSON 객체이고, 정격은 그 멤버 `items`의 원소 {`kind`, `min`?, `max`}(`min`과 `max`는 양)다. 정격이 없으면 `items`가 없다(`{}`). 같은 `kind` 둘은 읽을 때 `DuplicateKey`, 쓸 때 `Unencodable`이다. 호스트 쪽 `ratings_from_wire`는 `Received<Vec<Rating>>`을 돌려주고 모르는 멤버를 `ratings` 객체에서의 경로로 적는다. 시뮬레이터 쪽 `ratings_to_wire`가 같은 꼴을 짓는다(17.3절) | 부록 B OD-D-10 (a): "one rating per limit kind and endpoint `{ kind, min?, max }`". 계획 계약 29: `OpenedRole::ratings`는 "typed by unit 29b from the open reply". 행 e2는 한계 종류를 키로 하는 객체를 골랐다. 검토(S2-C2 계약 문제 8, F32)와 주도 세션의 결정(S2-C 결정 24절)이 요소 꼴로 바꿨다: 키는 고정 필드 이름이고 자료 값이 키가 되지 않는다. 원소를 `ratings` 자체(배열)가 아니라 객체의 멤버 `items`에 둔 것은 `ratings`의 JSON 타입(객체)이 1단계에 동결되었고(14절) 1단계 세션의 `"ratings":{}`가 "알린 정격 없음"으로 그대로 읽혀야 하기 때문이다. 이름 `items`는 묶음 B의 `device.event`처럼 원소의 배열을 담는 이름이다. `Received`는 5절(모르는 멤버를 버리지 않는다)이 `RawJson`의 안쪽을 읽는 이 함수에도 서게 한다. 함수 이름과 시그니처는 이 꾸러미가 정했다. S2-C2 행 e2와 수정 회차 |
| 27 | 머리가 선언하지 않은 단위 기호는 S2-N12 전에 `WrongType { field: "unit" }`였다(8.1절). S2-C3이 그 값의 타입과 규칙을 정했고(35행), S2-N12가 본문을 채워 그 양은 `UnknownUnit`이다 | 계획 계약 29: "decodes to a value that keeps its text, never a line error". 그 값의 타입이 `hbs_schema::Value`에도 `hbs_record`에도 없고, 두 크레이트는 이 행의 범위 밖이다. 1단계 시험(`tests/lines/`)이 그 답을 박아 두었다(W-2의 (a)). 주도 세션에 요청했고 닫혔다(꾸러미 S2-C 결정 23절의 3, 31절, 42절의 2) |
| 28 | 단위 기호의 값(`ValueType::Unit`의 `Value::Unit`)의 철자는 `{"value":"<기호>","as":"unit"}`이다(4.1절). `ValueKind`에 `Unit`(`unit`)을 더했다(`ALL`은 여덟) | 행 d2가 그 값을 `Unit` 자체로 정했으나 `Value`의 갈래가 없었다(`hbs_catalog.md`). S2-C3의 행 h1이 갈래(`Value::Unit`)를 더했고, 주도 세션이 철자를 정했다(S2-C 결정 31절의 10). S2-N12가 더했다 |
| 29 | 묶음 B의 `data`에서 양도 낱말도 아닌 값에 `as`가 빠지면 `NotOfType`이다(4.1절) | ADR 0028 D는 쓰는 규칙만 적었다. 묶음 A는 동결 규칙으로 `as` 없는 값을 계속 받는다. 주도 세션이 정했다(S2-C 결정 23절의 1): 선언된 타입으로 읽으면 둘째 꼴이 된다. S2-N12가 따랐다 |
| 30 | `unit_table`은 `with_units`의 문제를 함께 돌려준다. 팩의 차례는 머리가 처음 든 차례, 선언의 차례는 머리의 차례다. 저장소는 처음 쓴 머리의 표로 그 뒤의 줄을 쓰고, `read_run`은 처음 읽은 머리의 표로 그 뒤의 줄을 읽는다. 머리 줄과 그 앞의 줄은 쓸 때도 읽을 때도 제품 표다(8.1절, `hbs_run_store.md` 5절, 6절, 13절의 13) | 계획: "`hbs_wire::record` gains a function from a header to its `UnitTable`", "`read_run` and `read_attachment` take no table and build it themselves". 둘째 머리는 fold의 `Misplaced`이고 표를 바꾸지 않는다. 행 e2의 저장소는 머리 줄을 그 머리의 표로 썼다. 검토 F19가 문서와 `read_run`과 다른 그 규칙을 짚었고, 수정 회차가 저장소를 문서의 규칙으로 맞췄다(읽는 쪽은 머리를 읽기 전에 그 표를 알 수 없다) |
| 31 | `Method::ALL`은 묶음 A의 여덟 뒤에 묶음 B의 다섯이다. `MessageClass`는 `Urgent`, `Flow`, `Normal`, `Lossy`이고 `Lossy`는 받는 쪽의 분류다. `Direction`과 `MessageKind`는 부록의 이름 그대로다 | 부록 C 3.2.2. `hbs_rpc`에도 `MessageKind`가 있다. 이름이 같지만 다른 크레이트의 다른 타입이고, 한 파일이 둘을 쓸 때는 경로로 가른다 |
| 32 | 묶음 B 본문의 골격은 `encode`와 `decode` 모두 `NotInThisStage`이고 아무것도 읽지 않았다(S2-N12가 본문을 채웠다, 22절). 그 구조체는 `device` 모듈에 있고 `device::Event`는 `hbs_record::Event`와 다른 타입이다 | 부록 C 3.2.2: "encode, decode: S", "WireError::NotInThisStage and ValueFault::NotInThisStage return for the stage" |
| 33 | 시뮬레이터 호스트는 S2-N15 전까지 묶음 B의 메서드를 묶음 A 밖의 메서드처럼 `unsupported`로 답했다(`params`를 보기 전에). S2-N15가 `hbs_sim.md` 21.2절의 답으로 바꿨다(그 문서의 21.3절) | 1단계 `sim_faults`의 대화록이 `device.subscribe`(`params` `{}`) → `unsupported`를 바이트로 고정했다(W-5: 그 기준은 S2-N15가 바꿨다, 21절의 `a_sim_faults`). `Method::parse`가 그 이름을 알게 되어 행 e2가 `hbs_simhost`의 갈래를 맞췄다(17.7절) |
| 34 | `arg_from_wire`의 `NotOfType.raw`는 받은 글이 아니라 인자의 문자열을 이 크레이트의 이스케이프로 다시 쓴 글이다. JSON 문자열이 아닌 값만 지닌 글 그대로다(4절, 17.5절) | 계획 W-1: "A widened function keeps its stage-1 result for every stage-1 input". 행 e2는 받은 글을 그대로 냈고, 표준이 아닌 이스케이프가 든 1단계 요청에 `hbs-sim`의 `rejected` `detail` 바이트가 넓힘 전과 달랐다(검토 F6). 받은 `ArgValue::value`가 받은 글을 지니는 것(25행)은 그대로다(검토 F20). S2-C2 수정 회차 |
| 35 | 표에 없는 기호의 양은 `hbs_record::UnknownUnit { value, symbol }`이다. 읽기: `value`는 다른 양처럼 표준 글의 `Decimal`만 받고 기호는 쓴 그대로 지닌다. 빈 기호는 `WrongType { field: "unit" }` 그대로다. 쓰기: 지닌 그대로 쓰고, 다시 읽으면 같은 값이 되지 않는 둘(빈 기호, 쓰는 표가 가진 기호)은 `Unencodable`이다. 모든 값 자리와 양 자리에 같다(8.1절) | 계획 계약 29와 2절의 18. S2-C 결정 23절의 3(타입은 `hbs_record`의 것). 본문은 S2-N12. 29c 단위는 쓰기의 거절을 쓰는 표가 가진 기호 하나로 적었다. 필드가 공개라 빈 기호의 값도 지을 수 있고, 그 값을 쓰면 읽기가 거절하는 줄이 된다(검토 F19). S2-C3 수정 회차가 빈 기호를 거절에 더해 8절 "쓰지 않는 것"(다시 읽으면 같은 값이 되지 않는 값)과 맞췄다. `hbs_record.md` 4.5절의 "쓰기"가 같은 규칙이다 |
| 36 | `ValueKind`에 `Path`(`path`)와 `Role`(`role`)을 더했다. `ALL`은 일곱이 되었다(S2-N12가 `Unit`을 더해 여덟, 28행). 이미지 값은 `path`다(4.1절) | S2-C 결정 23절의 5. `ValueKind`가 기록 줄, 묶음 A, 묶음 B의 한 표이므로 세 자리에 같은 두 철자가 선다(계획 2절의 9: 한 함수가 세 자리를 읽는다). 29c 단위의 판은 `as`를 쓰지 않았으므로 그 단위로는 바이트가 하나도 바뀌지 않았다. S2-N12부터 `as`를 세 자리에서 쓰고 읽는다(4.1절) |
| 37 | S2-N12 전의 판: 머리의 `selection`과 `images`는 무엇을 담으면 `Unencodable`이었고(그 멤버의 이름을 자세한 것에), 읽을 때는 모르는 멤버였다. S2-N12부터 둘 다 `hbs_record.md` 4.2절의 자리와 차례로 쓰고 읽는다(8절 "계약 29c의 줄과 멤버", 39행, 51행) | 행 d3이 `packs`, `units`에 정한 규칙과 같았다(그때의 8절 "계약 29c의 타입". 지금의 항목 이름은 "계약 29c의 줄과 멤버"다). 꼴은 `hbs_record.md` 4.2절 |
| 38 | `unit_table`의 문제는 기록의 오류가 아니고, 머리(쓴 그대로의 `units`)와 그 기호를 쓰는 값(`UnknownUnit`)에서 보인다. 저장소는 그 목록을 따로 돌려주지 않는다(8.1절) | S2-C 결정 24절의 9. `hbs_record.md` 14절의 40 |
| 39 | 머리 단위 선언, 사전 점검 거절, `refused` 진단의 데이터, 둘째 묶음의 거부, 거부된 읽기, 계약 29c의 줄 종류와 멤버를 `hbs_record.md` 4.2절, 18.1절, 19.2절의 자리와 차례로 쓰고 읽는다(22절) | S2-N12의 본문. 꼴은 계약 29c와 그 수정 회차가 정했다 |
| 40 | 받은 값의 `as`를 먼저 본다: `as`가 있으면 그 종류가 선언된 타입의 종류(`Image`는 `path`, 어느 `Role`이든 `role`, `Unit`은 `unit`, 양과 열거에는 없다)이고 `unit`이 없어야 하며, 아니면 `NotOfType`이다. 모르는 철자의 `as`도 `NotOfType`이다(4.1절) | 4.1절: "as가 있으면 그 종류가 선언된 타입의 종류여야 하고, 아니면 NotOfType". 보는 차례, `unit`과 함께 온 `as`, 이미지와 역할의 종류는 정하지 않았다 |
| 41 | 묶음 A에서 `as`가 없는 값은 1단계의 다섯 타입(양, 정수, 참거짓은 `values`만, 글, 낱말)만 선언된 타입으로 읽는다. 1단계에 없던 타입(바이트, 주소, 경로, 이미지, 역할, 단위)의 값과 `as` 없는 참거짓 인자는 `NotOfType`이다(4.1절) | 4.1절: "as가 없는 묶음 A의 값은 1단계 그대로 선언된 타입으로 읽는다". 1단계의 함수는 그 타입들에 `NotOfType`으로 답했다(그 밖의 모든 어긋남). 결정 23절의 1(묶음 B는 `as`를 요구한다)과 같은 방향이다 |
| 42 | `as`가 붙은 수의 문법: 기록 줄의 `int`와 `address`는 `i128`과 `u64`가 쓰는 글만(부호는 빼기뿐, 앞자리 0이 없다, `-0`이 없다), 장비 쪽(`value_from_wire`, `arg_from_wire`, `data_from_wire`)은 `Decimal::parse`의 문법에서 소수부가 없는 수이고 주소는 0 이상 `u64::MAX` 이하다. `bytes`는 어디서나 소문자 16진 두 자리씩이다(빈 글은 빈 바이트). `role`은 이름이다. 어긋나면 기록 줄은 `WrongType { field: "value" }`, 장비 쪽은 `NotOfType`이다 | 4절: 장비 쪽은 "양과 정수에서 표준 글이 아닌 철자도 그 문법대로" 읽고, 8절: 기록 줄은 "표준 글만". 주소, 바이트, 역할의 읽기는 정하지 않았다. 4.1절의 철자("십진 글", "소문자 16진, 가름표 없음", "역할 이름")를 그대로 읽었다 |
| 43 | 인자의 `value`는 JSON 문자열이거나, `as`가 있는 인자의 JSON 참거짓이다. 그 밖은 쓸 때 `Unencodable`, 읽을 때 `WrongType { field: "value" }`다(4.1절) | 4.1절: "참거짓 인자는 JSON 참거짓". 12절의 표가 `Bool` 인자의 전송 철자를 S2-N12에 두었다(S2-N12가 채워 그 행은 표에서 빠졌다). 1단계의 답(`as` 없는 `true`는 `WrongType`)을 지키려고 참거짓을 `as`가 있을 때만 받는다(W-1) |
| 44 | 단위 값(`Value::Unit`)은 기록 줄에서도 `{"value":"<기호>","as":"unit"}`이다. 쓸 때 그 단위가 쓰는 표의 그 기호의 단위가 아니면 `Unencodable`이다. 읽을 때 표에 없는 기호는 56행이고, 장비 쪽은 `UnitUnknown { symbol }`이다 | S2-C 결정 31절의 10은 철자만 정했다. S2-N12의 첫 실행은 표에 없는 기호를 `WrongType { field: "value" }`로 두었다: `LineValue`에 그 값을 지닐 갈래가 없었다(정직성 규칙 2와의 틈). 주도 세션이 갈래를 더하게 했다(결정 42절의 2, 56행) |
| 45 | 기록 줄에서 `as`가 있는 값에 `unit`이 있으면 `WrongType { field: "unit" }`, 모르는 `as`의 철자는 `WrongType { field: "as" }`다 | 4.1절: "양(unit이 있다)과 낱말(unit도 as도 없다)", 8절: 기록 줄의 모르는 철자는 그 멤버의 `WrongType` |
| 46 | `device.event`의 `through_ns`와 `clock`: `through_ns`만 있으면 `Missing { field: "clock" }`, `clock`만 있으면 `WrongType { field: "clock" }`이다(기록 줄의 시각과 시계의 규칙과 같다, 8절). 항목이 `EVENT_ITEMS_MAX`를 넘는 메시지는 쓸 때 `Unencodable`이다. 한 항목의 `data`에 이름이 같은 필드 둘은 쓸 때 `Unencodable`이다 | 17.1절: "clock은 through_ns가 있을 때 꼭 있고 없을 때 없다", 읽을 때의 상한만 적었다. 쓸 때의 거절은 10절 2에서 따라 나온다 |
| 47 | `ratings_from_wire`: 객체가 아닌 `ratings`(또는 이 크레이트가 읽는 깊이를 넘는 글)는 `WrongType { field: "ratings" }`이고, 같은 `kind`의 원소 둘은 둘째 원소를 읽은 자리에서, 그 뒤의 원소를 읽기 전에 `DuplicateKey { key: <kind> }`다(뒤 원소의 오류가 그 자리에 서지 않는다). `min`과 `max`의 수는 장비 쪽 문법이다 | 17.3절. 깊이와 오류의 자리는 정하지 않았다. 첫 실행은 원소를 모두 읽은 뒤 같은 `kind`를 보아 뒤 원소의 오류(`Missing { field: "max" }` 따위)가 먼저 났다(검토의 F3, 수정 회차가 고쳤다) |
| 48 | 줄의 결과·범위·흐름·연산이 배제하는 새 멤버는 쓸 때 `Unencodable`, 읽을 때 그 멤버의 `WrongType`이다: `iter`는 `iteration`에만, `reason`은 `skipped`에만, `nothing`은 항목이 없는 계획에만, `late`와 `until`은 함께 없다(둘이면 `late`), `mark_seq`는 `done`에만, `resource`의 `reading`은 `start`에만, `path`는 `attach`에만, `items`는 `start`에 없다, `through`와 `through_raw`는 함께 없다(둘이면 `through_raw`), 거부된 읽기에는 `t`와 `values`가 없고 `detail`은 거부된 동작처럼 `effect_refused`에만 있다({`kind`}: 효과 등급의 철자, 상대가 말한 것이 아니다. 그 밖의 거부에는 없다, 꾸러미 S2-C 결정 44절의 C2), 거부가 아닌 동작과 읽기에는 `error`와 거부의 멤버(`refusal`, `precondition`, `group`, `region`, `image`, `identity`)가 없다, 거부에는 그 오류가 싣지 않는 거부 멤버가 없다 | `hbs_record.md` 4.2절과 18.1절의 "…에만 있다", "함께 있지 않다", 거부된 읽기의 "t, clock, values가 없고"와 "action 줄과 같은 error와 그 멤버"(결정 44절의 C2가 그 글을 이렇게 맞췄다: 거부된 동작의 멤버에는 `effect_refused`의 `detail`이 든다). 16절의 19(결과나 오류가 배제하는 멤버는 `WrongType`)를 새 멤버에 넓혔다. 오류 갈래의 고름(둘일 때 어느 멤버인지)은 이 꾸러미의 것이다 |
| 49 | `refused` 진단의 데이터 읽기: `profile`만은 `Profile`, `profile`과 `safe_order`는 `SafeOrder`, `file`만은 `File`이다. `safe_order`만 있으면 `Missing { field: "profile" }`, `profile`과 `file`이 함께 있으면 `WrongType { field: "file" }`이다 | `hbs_record.md` 4.2절: "한 항목에 서는 것은 profile 하나, profile과 safe_order, file 하나 가운데 하나다". 다른 짝의 오류는 정하지 않았다 |
| 50 | 사전 점검 거절의 자리(`in`, `line`, `column`, `range`)는 하나라도 있으면 넷 다 읽고, 빠진 첫 멤버의 `Missing`이다 | `hbs_record.md` 18.1절: "함께 있거나 함께 없다" |
| 51 | 머리의 `selection`은 `tests`와 `tags`가 둘 다 있어야 하고(`Missing`), 둘 다 비면 `WrongType { field: "selection" }`이다(빈 값으로 쓴 `?` 멤버와 같다). 팩 목록의 항목은 `place`가 있으면 읽지 않은 자리이고 그 `state`가 `not_read`가 아니면 `WrongType { field: "state" }`, 없으면 팩이다 | `hbs_record.md` 4.2절: "안의 두 목록은 비어도 []로 있다. 둘 다 비면 selection이 없다", 4.3절: "다른 철자는 그 멤버의 WrongType" |
| 52 | `event` 줄의 항목은 `raw`가 있으면 원문 항목이고 그 밖의 멤버는 모르는 멤버다. `through`의 시계가 이 판의 철자가 아니면 `WrongType { field: "through" }`다(넘기지 않은 워터마크는 `through_raw`다) | `hbs_record.md` 4.2절, 19.1절 |
| 53 | `enter`의 `title`은 `?` 멤버이지만 빈 글 `""`은 1단계처럼 제목으로 받는다 | 8절 "없음은 없다"의 목록에 `title`이 없고, 1단계 읽기는 빈 제목을 받았다(W-1) |
| 54 | 단위 입력의 읽기: 줄바꿈 하나로 끝나지 않거나, 배열 앞뒤에 공백이 있거나, JSON 배열이 아니거나, 객체가 아닌 원소, 모르는 멤버는 `WrongType { field: "units" }`(이 입력에는 모르는 멤버를 알릴 자리가 없다), 타입 이름이 아닌 팩은 `WrongType { field: "pack" }`, 표준 글이 아닌 `factor`는 `WrongType { field: "factor" }`다. 선언은 거르지 않는다 | 19.2절: "모르는 멤버, 이름이 아닌 팩, 표준 글이 아닌 수는 WrongType이다". 멤버 이름과 끝의 규칙은 정하지 않았다 |
| 55 | 둘째 묶음의 거부 멤버(`group`, `region`, `image`, `identity`)는 `error` 바로 뒤에 온다(`refusal`, `precondition`의 자리). 거부된 읽기도 `outcome` 뒤에 `error`와 그 멤버다. 멤버 안의 차례는 18.1절에 적은 차례다 | `hbs_record.md` 18.1절: "error +5와 그 멤버". 4.2절의 "자리를 적지 않은 새 멤버는 source 바로 앞"은 29c 표의 것이고, 거부 멤버는 `refusal`과 한 무리라서 그 자리를 따랐다 |
| 56 | 기록 줄에서 표에 없는 기호의 단위 값은 `LineValue::UnknownUnitValue { symbol }`이다. 읽기: `value`가 빈 글이 아닌 JSON 문자열이면 그 글을 기호로 지닌다(글자가 무엇이든, 양의 `UnknownUnit`처럼). 빈 글과 문자열이 아닌 `value`는 `WrongType { field: "value" }`다. 쓰기: `{"value":"<기호>","as":"unit"}`이고, 빈 기호와 쓰는 표가 가진 기호는 `Unencodable`이다. 영역의 `first`, `last`(주소 자리)에 선 단위 값은 표에 있든 없든 `WrongType { field: "as" }`다 | S2-C 결정 42절의 2: "add a `LineValue` variant that keeps the symbol's text (honesty rule 2, round trip)". 갈래 이름, 빈 기호의 답, 쓰기의 거절은 결정이 정하지 않았다. 양의 규칙(35행, `hbs_record.md` 4.5절의 F19)을 그대로 따랐다. 주소 자리의 답은 종류가 틀린 값의 답(`as`)으로 하나로 맞췄다: 첫 실행은 표에 있는 기호는 `as`, 없는 기호는 `value`였다 |

## 17. 계약 29b와 29c 저장 부분의 넓힘 (S2-C2 행 e2)

계약 29의 단위 29b(`hbs_wire`의 묶음 B 본문)와 단위 29c의 저장 부분(기록의 단위 표, `hbs_run_store`의 첨부)이다. 줄의 뜻(B1~B17, V1~V6)은 묶음 B와 함께 2단계 끝에 동결했다(14.1절). 엔진의 판정(E, L, W, T, X, S, H)은 `hbs_engine.md`, 시뮬레이터 호스트의 서비스는 `hbs_sim.md` 17~27절(계약 29의 단위 29d, 29e)이 적는다.

### 17.1 묶음 B의 메시지

| 메서드 | 방향, 종류 | `params` (구조체) | `result` (구조체) | 칸 |
|---|---|---|---|---|
| `device.subscribe` | 호스트 → 어댑터, 요청 | `device`, `endpoint`, `stream`, `channel`?, `credit` (`Subscribe`) | `subscription` (`Subscribed`) | `Normal` |
| `device.mark` | 호스트 → 어댑터, 요청 | `subscription` (`Mark`) | `mark_seq`, `t` [ns \| `null`, ns], `clock` (`Marked`) | `Normal` |
| `device.credit` | 호스트 → 어댑터, 알림 | `subscription`, `credit` (`Credit`) | 없음 | `Flow`(보낼 때). 시뮬레이터는 `Normal`로 받는다: 버리면 스트림이 영영 멈춘다(`hbs_sim.md`) |
| `device.event` | 어댑터 → 호스트, 알림 | `subscription`, `seq`, `items` [{`t` [ns \| `null`, ns], `clock`, `origin`, `data` {필드: {`value`, `unit`?, `as`?}}}], `through_ns`?, `clock`? (`Event`, `EventItem`, `DataValue`, `Through`) | 없음 | `Normal`(credit 안에서, B8) |
| `log` | 어댑터 → 호스트, 알림 | `level`, `text` (`Log`) | 없음 | `Lossy`(설계 4장 "손실 허용") |

- 멤버의 순서는 표에 적은 순서다. `credit`, `seq`, `mark_seq`, `through_ns`는 JSON의 음 아닌 정수다(`u64`). 메시지의 `clock`은 `through_ns`가 있을 때 꼭 있고 없을 때 없다(`Through`가 둘을 함께 든다). `items`는 언제나 있고 `[]`일 수 있다. 항목은 `EVENT_ITEMS_MAX` = 32개까지이고, 넘는 메시지는 읽을 때 `WrongType { field: "items" }`다. 그 상한은 한 줄을 `hbs_rpc`의 줄 한도(256 KiB)보다 한참 아래에 둔다. `data`는 이름을 보내는 쪽이 정하는 객체이고(`values`처럼), 같은 이름 둘은 `DuplicateKey`다.
- `data`의 값은 묶음 A `values`의 철자에서 `origin`, `t`, `clock`을 뺀 것이다(그 셋은 항목마다 있다): `value`는 JSON 그대로, `unit`은 양에만, `as`는 4.1절. 선언된 필드 타입에 대 보는 것은 `data_from_wire` 하나이고 규칙은 `value_from_wire`와 같다. 시뮬레이터는 `data_to_wire`로 짓는다.
- `log.level`은 `Known<LogLevel>`이고 철자는 `error warn info debug`다(OD-P-9). `text`는 자유 글이고 아무도 뜻을 읽지 않는다.
- 설계 4장의 스케치와 다른 셋(OD-P-2): `device.mark` 결과의 `clock`, `through_ns`와 함께 오는 메시지의 `clock`, 항목마다의 `origin`. 시각에는 시계 이름이 붙고(정직성 규칙 4), 항목은 출처를 말할 자리가 있어야 한다(규칙 5, "어댑터는 낮출 수만 있다").
- 오류는 묶음 A의 오류 객체다. `device.subscribe`에서 타입이 선언하지 않은 스트림이나 이 어댑터가 낼 수 없는 스트림은 `unsupported`, 그 밖의 맞지 않는 장치·끝점·채널과 이미 있는 구독(B4)은 `rejected`다. 시뮬레이터가 낼 수 없는 스트림은 쌍둥이가 내지 않는 스트림과 파생 사건 읽기다(`hbs_sim.md` 21.2절, H35, H50). 3단계의 벤치 어댑터도 같은 규칙을 쓴다(꾸러미 S2-C 결정 57절의 3). `device.mark`의 모르는 구독은 `rejected`다. 알림(`device.credit`)에는 답이 없다: 어댑터가 센다.
- `device.cancel`, `device.kick`, `device.health`는 묶음 C다(OD-17).
- 본문 함수는 S2-N12가 채웠다(17.6절, 22절). 기준 대화록(`fixtures/s2/transcripts/*.transcript`, 첫 줄 `hbs-transcript 1 bundle B`)과 변형 줄(`fixtures/s2/transcripts/variants.lines`, 첫 줄 `hbs-lines 1 bundle B`)은 계약 29의 기준 행(S2-C3 행 j2)이 손으로 썼다(20절). 대화록의 형식은 9.1절 그대로이고, `> ` 줄은 알림일 수 있고 `< ` 줄이 없을 수 있으며 `< ` 줄도 알림일 수 있다(`hbs_testkit.md`). B8이 호스트의 k번째 줄을 그 앞에 받은 줄의 함수로 만들어 한 세션의 끼어듦이 하나로 정해진다.

### 17.2 묶음 B의 뜻 (부록 C 2.1~2.4절)

"실행 시계"는 `RunTarget::clock()`(`hbs_engine.md` 2절)이고 2단계에서는 언제나 `virtual`이다.

**구독.**
- B1. 스트림은 한 끝점 채널의 사건 읽기 하나다. `device.subscribe`는 그것을 `device`, `endpoint`, `stream`(읽기의 이름), `channel`로 부른다. 요청에는 거르개도 읽기 인자도 없다: 대조는 엔진이 한다(설계 3장).
- B2. 답은 어댑터가 고른 구독 id(글)를 준다. 그 뒤의 `device.event`, `device.mark`, `device.credit`은 모두 그것을 부른다. 한 연결에서 구독 id는 다시 쓰이지 않는다.
- B3. 엔진은 관찰자, `watch`, 시작한 잡기가 스트림을 처음 필요로 할 때 그 관찰자를 무장하기 전에 구독하고, 실행 끝까지 둔다. 구독을 끝내는 메시지는 없다: `device.close`가 그 장치의 구독을 모두 끝낸다(OD-P-3).
- B4. (장치, 끝점, 스트림, 채널)마다 구독은 하나다. 같은 스트림의 둘째 `device.subscribe`는 오류 `rejected`다.
- B5. 쌍둥이는 아무도 구독하지 않은 스트림을 쌓아 두지 않는다: 구독 전에 난 항목은 뒤에 오지 않는다.

**credit.**
- B6. credit은 항목이 아니라 `device.event` 메시지를 센다(OD-P-5). `device.event` 하나는 항목이 있든 없든 그 구독의 credit 하나를 쓴다. credit이 없는 어댑터는 그 구독으로 아무것도 보내지 않고 가진 것을 둔다(제 쪽에서 한도를 두고, 버린 것은 `seq`의 빈틈으로 보인다, B12).
- B7. `device.subscribe`가 처음 credit을 싣고 `device.credit`(알림)이 더한다. credit은 만료되지도 거둬지지도 않는다.
- B8. 호스트의 규칙(전송 모양이 아니라 호스트 상수, 계약 29f): 구독마다 처음 credit `STREAM_CREDIT` = 1. 호스트가 메시지 하나를 엔진에 넘기고 엔진의 기록 줄이 덧붙여진 뒤에 그 구독에 `device.credit {credit: 1}`을 보낸다. 연결마다 구독은 `STREAM_BUDGET` = 8개까지이고 하나 더는 보내기 전에 거절한다. 이유: 장치 연결에서 `Normal` 메시지가 꽉 찬 받는 큐(16칸)를 만나면 연결이 끝나므로(`hbs_rpc.md` "받는 쪽 분류"), 한 연결에 나가 있는 credit의 합은 큐의 칸에서 답과 고장이 쓸 칸을 뺀 것보다 작아야 한다. 이 묶음이 보이는 것은 credit을 지키는 어댑터의 스트림 메시지만으로 받는 큐가 차지 않는다는 것뿐이다(`hbs_cli.md` 21.4절). 같은 큐에 든 손실 허용 항목과 stderr 조각은 묶지 않고, 호스트는 credit을 넘겨 보낸 어댑터를 알아보지 못한다(`hbs_cli.md` 21.3절의 3). 그래서 "원격 측정이 safe를 싣는 연결을 넘치게 하지 못한다"(설계 4장)는 이 판의 보장이 아니고 3단계 안전 관문의 항목이다(꾸러미 S2-C 결정 39절의 5, 54절의 1, 검토 F5와 계약의 문제 11). 묶음 B 동결의 이름 붙인 한계 6이다(14.1절). 중단 길에서는 엔진에 넘기지 않은 메시지에도 credit을 돌려준다(`hbs_cli.md` 21.3절의 "중단 길", 검토 F6).
- B9. credit이 없는 구독이나 모르는 구독의 `device.event`는 프로토콜 위반이다: 호스트는 그 포트를 더 쓰지 않는다(`Input::PortLost`, 자세한 것 `credit_exceeded`나 `subscription_unknown`). 그 메시지의 어느 것도 증거가 아니다.

**순번과 장벽.**
- B10. `seq`는 한 구독의 `device.event` 메시지를 1부터 빈틈없이 센다.
- B11. `device.mark {subscription}`은 설계 4장의 장벽이다. 어댑터는 먼저 그 스트림에 쌓인 것을 credit 안에서 `device.event`로 모두 보내고, 그다음 `{mark_seq, t, clock}`으로 답한다. `mark_seq`는 그 구독으로 보낸 마지막 메시지의 `seq`다(보낸 것이 없으면 0). 보내기를 마치려고 credit을 기다리는 동안은 답하지 않는다. 호스트는 장벽이 걸려 있는 동안 credit을 계속 준다.
- B12. 엔진은 이어짐을 본다: `seq`가 앞의 것 더하기 1이 아닌 메시지는 빈틈이다. 빈틈은 실행의 오류가 아니다. 그 스트림에 무장한 관찰자의 덮음을 마지막 좋은 메시지부터 빈틈의 메시지까지 불완전하게 만든다(`hbs_engine.md`).
- B13. 장벽의 `mark_seq` 이하의 `seq`를 가진 메시지의 항목은 "창 이전"이다: 기록되고, 그 장벽이 무장한 관찰자의 증거가 결코 아니다. "창 이전"은 항목과 관찰자 사이의 관계이지 항목의 성질이 아니다. 그래서 기록은 항목이 아니라 장벽을 적는다(`mark` 줄).
- B14. 표시 답의 `t`는 어댑터 자신의 알림이고 `clock`을 단다(OD-P-2). 엔진은 그 교환의 자기 구간(`Input::Marked::at`)을 쓰고 알린 것을 쓰지 않는다(설계 7장).

**워터마크.**
- B15. `device.event`의 `through_ns`는 "어댑터가 그 시각까지 이 스트림의 모든 것을 보았고 아무것도 쥐고 있지 않다"는 뜻이다. 그 메시지는 `through_ns`가 어느 시계의 것인지 `clock`으로 말한다. `items`가 비어도 `through_ns`를 실을 수 있다.
- B16. 엔진은 구독마다 실행 시계의 워터마크 하나를 둔다: (a) `clock`이 실행 시계인 `through_ns`, (b) 그 구독의 답한 장벽마다의 엔진 시계 끝, (c) 시뮬레이션 실행에서 그 구독을 실은 연결의 `sim.advance` 답 `delivered_through_ns`(V3) 가운데 가장 큰 것이다. 다른 시계의 `through_ns`는 기록되고 쓰이지 않는다. 벤치 어댑터의 단조 시각을 엔진 시계로 옮기는 것은 계약 32다(묶음 B 동결의 이름 붙인 한계 2, 14.1절). (a)와 엔진의 증거 구간 규칙(E3)은 시뮬레이션 실행에서만 선다(계획 3.4절, `hbs_engine.md` 8절의 이름 붙은 예외).
- B17. 같은 시계에서 이미 받은 것보다 낮은 `through_ns`는 아무것도 바꾸지 않고 받은 대로 기록된다. 고치거나 다시 늘어세우지 않는다.

### 17.3 `ratings`의 내용 (부록 B OD-D-10)

- **꼴.** `device.open` 결과의 끝점 멤버 `ratings`는 JSON 객체다. 그 JSON 타입은 1단계에 동결되었다(14절: 1단계 세션은 `{}`를 쓰고, `tests/shapes/`가 객체인지 본다). 정격은 그 객체의 멤버 `items`(원소의 배열)에 든다. 원소는 부록 B OD-D-10 (a)의 꼴 {`kind`, `min`?, `max`}이고 멤버는 그 차례로 쓴다. `kind`는 한계 종류의 이름(`Name`, 예: `voltage`)이고, `min`과 `max`는 양({`value`, `unit`}, 4절)이다. 키는 모두 고정 필드 이름이고, 자료 값(한계 종류)이 키가 되는 곳은 없다: `{"items":[{"kind":"voltage","min":{"value":"0","unit":"V"},"max":{"value":"30","unit":"V"}}]}`.
- **없음.** 알린 정격이 없으면 `items`가 없다: `{}`. 1단계의 세션이 그렇게 쓰고 그렇게 읽힌다. `items`는 `?` 멤버처럼 빈 값으로 쓰지 않는다(16절의 19): `{"items":[]}`는 읽을 때 `WrongType { field: "items" }`다. `min`이 없으면 선언된 하한이 없다는 것이고 0이 아니다(`hbs_schema::Rating`).
- **종류마다 하나.** 한 끝점에서 한계 종류 하나에 정격 하나다(OD-D-10 (a)). 같은 `kind`의 원소 둘은 읽을 때 `DuplicateKey { key: <그 kind> }`이고 어느 쪽도 고르지 않는다(5절의 같은 키와 같은 뜻, FB-9). 쓸 때는 `Unencodable`이다.
- **`ratings_from_wire(raw, units)`**(호스트 쪽)은 그 객체를 `Received<Vec<Rating>>`으로 읽는다. 정격의 차례는 받은 원소의 차례다. 5절의 규칙이 그대로 선다: 객체가 아닌 `ratings`는 `WrongType { field: "ratings" }`, 배열이 아닌 `items`나 객체가 아닌 원소는 `WrongType { field: "items" }`(배열 원소는 그 배열 멤버의 이름), 없는 `kind`, `max`, `value`, `unit`은 `Missing { field }`, 이름이 아닌 `kind`는 `WrongType { field: "kind" }`다. 양의 `value`는 십진 문자열이고 장비 쪽의 문법(`Decimal::parse`, 4절)으로 읽는다. 아니면 `WrongType { field: "value" }`다. `unit`은 `units`의 기호이고 표에 없으면 `WrongType { field: "unit" }`다. `min`과 `max`가 `kind`의 차원인지는 보지 않는다(`Rating`의 문서). 어느 깊이든 같은 키는 `DuplicateKey`다. 모르는 멤버는 오류가 아니라 `unknown_fields`에 `ratings` 객체에서의 경로로 적는다(`extra`, `items.0.extra`, `items.0.max.quality`). 그래서 1단계 `variants.lines`의 불투명한 예 `{"voltage":{"value":"30","unit":"V"}}`는 정격이 없고 모르는 멤버 `voltage`가 있는 답이다. 그 결과가 `OpenedRole::ratings`다(계약 29d). 모르는 멤버를 무엇으로 삼는지는 본문의 모르는 멤버처럼 호스트가 정한다(계약 29f, 17.4절): `hbs.exe`는 그것을 알아듣지 못한 열기 답으로 삼는다(`fault` `open_failed`, `not_understood`, `hbs_cli.md` 11.3절의 `device.open`(2단계) 행).
- **`ratings_to_wire(ratings)`**(시뮬레이터 쪽)는 같은 꼴을 짓는다. 정격이 없으면 `{}`다: 정격을 선언하지 않은 쌍둥이의 열기 답은 1단계 세션의 바이트 그대로다. 있으면 주어진 차례의 원소를 `items`에 쓴다. 같은 종류 둘은 `Unencodable`이다. 종류마다 하나인 정격 목록 `rs`의 단위가 `units`에 있으면 `ratings_from_wire(&ratings_to_wire(rs)?, units)`는 모르는 멤버 없이 `rs`다.
- `ratings`의 JSON 타입과 내용은 1단계처럼 묶음 A의 본문이 보지 않는다(3절). 모양을 보는 것은 두 함수다(본문은 S2-N12, 16절의 47).
- `groups`는 문자열 목록 그대로이고 `OpenedRole::groups`(계약 29d)로 옮겨진다. 시뮬레이션 열기의 `groups`와 `ratings`는 쌍둥이가 선언한 것이다(`hbs_sim.md`, 계약 24).

### 17.4 받은 뒤, 호출자가 가정하면 안 되는 것 (부록 C 3.2.3)

- 5절이 새 본문에도 모두 선다: 어느 깊이의 같은 키, 없는 멤버, 멤버 이름을 단 틀린 타입, 경로로 적는 모르는 멤버(`items.0.extra`, `items.0.data.text.quality`), `clock`, `origin`, `level`, `as`의 모르는 철자는 `Known`에.
- 호스트가 그것을 무엇으로 삼는지는 계약 29f(`hbs_cli.md` 11절)다: 모르는 멤버, 모르는 `origin`이나 항목 `clock`, 선언된 필드에 맞지 않는 값이 든 `device.event`는 그 항목이 "알아듣지 못함"인 메시지로 엔진에 간다. 그 항목은 원문으로 기록되고(`hbs_record.md`의 `event` 줄의 `raw`), 증거가 아니며, 그 스트림에 무장한 관찰자의 그 메시지 덮음을 불완전하게 만든다.
- 호출자가 가정하면 안 되는 것: 구독이 그 전에 일어난 것을 전한다. `mark_seq`가 시간에 대해 무엇을 말한다. `through_ns`가 엔진 시계의 것이다. 한 메시지 안의 항목이 시뮬레이션 실행 밖에서 한 순간을 나눈다. `log` 줄이 모두 온다. credit이 항목을 묶는다(메시지를 묶는다). 받은 `ratings`가 실제 장비의 정격이다(시뮬레이션의 정격은 쌍둥이의 선언이다).

### 17.5 표면이 바뀐 것 (W-3)

- `Method`: 갈래 다섯(`#[non_exhaustive]`가 아니다), `ALL`이 13. `MessageClass`: `Flow`, `Lossy`(`#[non_exhaustive]`). `WireError`, `ValueFault`: `NotInThisStage`(`#[non_exhaustive]`가 아니다. S2-N12가 없앴다, 22.1절). `ArgValue`: `value`가 `RawJson`, `kind`. `ValueOut`: `kind`. `record::encode_line`, `decode_line`: 단위 표 인자.
- 1단계 줄의 바이트는 하나도 바뀌지 않는다: 새 멤버(`as`)는 선택 멤버이고 1단계 기준 파일(대화록, 기록, 두 `variants.lines`)의 값에는 없다. 그래서 동결 바이트는 그대로이고 1단계의 기준 시험이 모두 같은 바이트로 돈다. 1단계의 입력에서 함수의 답은 넓힘 전과 같다(W-1). 예외는 둘이다. 하나는 아래의 구조체 모양(행 e2)이다. 다른 하나는 S2-N12의 본문이 계약대로 바꾼 답이고 W-2 (a)의 넘김이다(4.1절, ADR 0028 D, 부록 C 3.3.2절, 꾸러미 S2-C 결정 31절의 11과 44절의 C1). 그 목록은 22.2절이 전부다: `value_to_wire`와 `value_out_to_wire`가 `Int`·`Text`에 `as`를 다는 것과 참거짓 인자의 철자, `encode_line`이 `Int`·`Bool`·`Text`를 쓰는 것, 받은 `as`를 모르는 멤버가 아니라 `kind`로 읽는 것, 표에 없는 기호(`Volt`, `v`, `mV2`)의 양이 `UnknownUnit`인 것, `refused` 읽기 줄을 읽는 것. 1단계 기준 파일에는 그런 값이 없으므로 이 예외도 동결 바이트를 바꾸지 않는다.
- 구조체의 모양이 바뀐 곳(OD-9, S2-C 결정 23절의 2): 받은 인자의 `ArgValue::value`는 이제 받은 JSON 글 그대로 지닌다(이스케이프도 그대로). 그래서 읽은 `Invoke`를 다시 쓰면 받은 바이트다. 넓힘 전에는 풀어 둔 글을 이 크레이트의 이스케이프로 다시 썼으므로, 표준이 아닌 이스케이프가 든 `Invoke`의 `encode(decode(x))`만 넓힘 전과 다른 바이트다(S2-C2 수정 회차가 W-1의 예외로 적고 주도 세션에 보고했다. 꾸러미 S2-C 결정 25절의 F6과 44절의 C1이 닫았다). 제품의 길에서 받은 `Invoke`를 다시 쓰는 곳은 없다: 호스트는 `value_to_wire`로 지어 보내고 시뮬레이터 호스트는 읽기만 한다. 받은 글이 답에 드는 곳은 `arg_from_wire`의 `NotOfType.raw` 하나이고, 그 글은 넓힘 전처럼 이 크레이트의 이스케이프로 다시 쓴 것이다(4절). 그래서 표준이 아닌 이스케이프가 든 1단계 요청에도 `hbs-sim`의 답은 넓힘 전과 같은 바이트다. 시험: `tests/values/`(받은 이스케이프와 `raw`), `tests/bundle_b/`(받은 이스케이프가 남고 다시 쓰면 받은 바이트), `hbs_simhost`의 `tests/session/`(이스케이프만 다른 두 요청의 답이 같다).

### 17.6 진짜와 골격

| 표면 | 이 단계 |
|---|---|
| `Method`의 다섯 갈래, `as_str`, `parse`, `class`, `direction`, `kind`, `ALL` | 진짜. 시험: `tests/bundle_b/`가 손으로 쓴 표와 견준다 |
| `LogLevel`, `ValueKind`의 `as_str`, `parse`, `ALL`. `EVENT_ITEMS_MAX` | 진짜. `tests/bundle_b/` |
| 묶음 B 본문 일곱의 `Body::encode`, `decode` | 진짜(S2-N12). `tests/bundle_b/`가 손으로 쓴 본문(17.1절의 표)으로, `tests/stage_two_transcripts/bodies.rs`가 모든 기준 대화록과 변형 줄로 본다 |
| `data_from_wire`, `data_to_wire`, `ratings_from_wire`, `ratings_to_wire` | 진짜(S2-N12). `tests/bundle_b/`, `tests/generated/stage_two.rs` |
| 묶음 A 본문의 `as`(`kind`) | 진짜(S2-N12): `kind`를 `as`로 쓰고 읽는다(4.1절). `tests/bundle_b/`, `tests/values/` |
| `record::unit_table` | 진짜(8.1절). `tests/bundle_b/`: 단위 없는 머리는 제품 표, 단위 선언은 팩마다 머리 차례로 `with_units`에 간다 |
| `record::encode_line`, `decode_line`의 단위 표 인자 | 진짜: 받은 표로 쓰고 읽는다. 1단계의 모든 시험이 제품 표로 돈다 |

### 17.7 하류에서 맞춘 곳

행 e2가 표면을 바꾸며 컴파일과 1단계의 답을 지키려고 고친 곳이다. 동작은 바뀌지 않았다.

- `hbs_run_store`(이 행의 범위): `read_run`과 `RunStore::append`가 기록 자기 머리의 표로 읽고 쓴다(`hbs_run_store.md` 5절, 6절). 시험의 `decode_line`, `encode_line` 호출에 제품 표.
- `hbs_cli`: 시험의 `decode_line` 호출 다섯(`tests/results/mod.rs`, `tests/scenarios/peer.rs` 셋, `tests/scenarios/real.rs`)에 제품 표(S2-C 결정 8절). src의 `WireError`와 `StoreError`의 `match` 셋(`text.rs`의 기록 줄과 저장 오류, `why.rs`)에 `NotInThisStage`의 갈래와 그 글(그 행은 계약 50의 `hbs_cli.md` 8절이 쓴다, S2-C3 행 i3). `link.rs`의 시험 모듈의 `Method` `match`에 묶음 B의 갈래.
- `hbs_simhost`: `session.rs`가 묶음 B의 메서드를 `params`를 보기 전에 `unsupported`로 답한다(16절의 33). `text.rs`의 `ValueFault`, `WireError` `match`에 `NotInThisStage`. 시험 `tests/support/mod.rs`의 `ArgValue` 리터럴. 시험 `tests/premises/mod.rs`의 셋: `sim_faults`가 오류로 답하는 요청의 표에서 묶음 A 밖의 메서드 `device.subscribe`가 `None`이 아니라 `Some(DeviceSubscribe)`이고, 묶음 B의 메서드도 `unsupported`로 답한다고 기대하며, 묶음 A 밖의 메서드를 `Method::ALL`의 앞 여덟로 가른다. 기대하는 답(`unsupported`)은 그대로다.
- `hbs_wire`의 1단계 시험: `tests/pin/`의 둘(`Method::ALL`의 앞 여덟이 묶음 A, 묶음 B의 이름은 이제 메서드다, 묶음 A의 칸), `tests/transcripts/`의 한 줄(`device.subscribe`가 묶음 A의 표에 없다), 리터럴의 새 필드와 `RawJson`, 줄 함수의 제품 표.

### 17.8 S2-N12가 닫는 것

부록 C 3.2.4절과 3.3.6절의 wire 부분: 모든 묶음 B 대화록과 `variants.lines`의 `params`와 `result`가 구조체로 읽히고 같은 바이트로 쓰인다(모르는 멤버가 든 줄은 빼고 목록으로). 값 타입마다 `data_from_wire(data_to_wire(v)) == v`. 1단계의 고정 시험이 다섯 메서드의 철자와 묶음 B의 판 줄을 얻는다. `mask_transcript_line`은 묶음 B의 모든 줄에서 그대로다. `as`를 세 자리에서 쓰고 읽는다(4.1절). 기록 부분 B의 줄과 멤버, 머리의 `units`. 머리가 선언한 단위로 쓴 기록이 레지스트리 없이 읽힌다. 이 크레이트의 `NotInThisStage`가 없어진다. S2-N12가 모두 닫았다(22절).

## 18. 계약 29c의 넓힘, 둘째 (꾸러미 S2-C3의 29c 단위)

꾸러미 S2-C2의 보고와 그 판정이 꾸러미 S2-C3에 넘긴 것이다(S2-C 결정 23절의 3, 5, 6, 24절의 9). 기록 쪽의 타입은 `hbs_record.md` 4.5절과 17절이 적는다.

### 18.1 표면이 바뀐 것 (W-3)

- `device::ValueKind`: `Path`, `Role`(`#[non_exhaustive]`가 아니다), `ALL`이 일곱(16절의 36. S2-N12가 `Unit`을 더해 여덟, 22.1절).
- 기록 줄의 값: `encode_line`과 `decode_line`이 다루는 `Event`의 값 자리가 `hbs_record::LineValue`, `LineQuantity`, `LineLimitNote`가 되었다. 머리에 `selection`, `images`가 생겼다. 함수의 시그니처는 그대로다.
- 1단계 줄의 바이트와 1단계의 모든 입력에서 두 함수의 답은 그대로였다(W-1): 읽기는 1단계의 값을 모두 `Known`으로 주고, 쓰기는 `Known`을 전처럼 쓴다. 1단계 값이 아닌 `Bytes`, `Address`, `Path`, `Role`의 쓰기 거절 글만 "이 판이 모르는 값"에서 "`as`가 붙는 값, 아직 쓰지 않음"으로 바뀌었다(둘 다 `Unencodable`). 그 뒤 S2-N12가 그 값을 쓰고 읽으며 계약대로 바꾼 1단계 함수의 답(W-1의 예외)은 22.2절의 목록이 전부다(17.5절).

### 18.2 진짜와 골격

| 표면 | 이 단계 |
|---|---|
| `ValueKind`의 일곱 철자, `ALL`, `parse` | 진짜. `tests/bundle_b/`. S2-N12가 `unit`을 더해 여덟이다(16절의 28, 22.1절) |
| `Known`인 값과 양, `LineLimitNote`의 쓰기와 읽기 | 진짜(1단계의 규칙 그대로). 모든 기준 기록과 `variants.lines`가 같은 바이트로 돈다(`tests/lines/`, `tests/generated/`) |
| `UnknownUnit`의 쓰기 | 진짜(S2-N12): 지닌 수와 기호를 쓴다. 다시 읽어 같은 값이 되지 않는 둘(빈 기호, 쓰는 표가 가진 기호)은 `Unencodable`. `tests/line_values/`가 값과 양이 서는 열 자리에서 본다 |
| 표에 없는 기호의 읽기 | 진짜(S2-N12): 양은 `UnknownUnit`, 단위 값은 `UnknownUnitValue`(16절의 56). 빈 기호는 양이 `WrongType { field: "unit" }`, 단위 값이 `WrongType { field: "value" }` |
| 머리의 `selection`, `images`의 쓰기 | 진짜(S2-N12). `tests/line_values/` |
| `as`가 붙는 값(`path`, `role`, `unit` 포함)의 쓰기 | 진짜(S2-N12). `tests/line_values/` |

### 18.3 하류에서 맞춘 곳

`hbs_record.md` 17절의 목록이다. 이 크레이트에서는 `src/line_read.rs`(값을 `Known`으로 싼다, 머리의 두 멤버는 "선언 없음"), `src/line_write.rs`(`Known`은 전처럼, `UnknownUnit`과 머리의 두 멤버는 그때 쓰지 않았다. S2-N12가 쓴다, 18.2절), 시험 `tests/generated`, `tests/lines`, `tests/widened`의 리터럴. 2부의 시험 `tests/bundle_b`의 `log_levels_and_value_kinds_are_closed_tables`는 `ValueKind`의 표가 일곱이 되어 기대가 바뀌었다(`hbs_record.md` 17절. S2-N12가 `unit`을 더해 여덟으로 바꿨다).

### 18.4 S2-N12가 닫는 것

- `UnknownUnit`의 읽기와 쓰기(8.1절, 16절의 35): 표에 없는 기호의 양이 기록 줄의 모든 값 자리와 양 자리에서 그 수와 기호로 읽히고 같은 바이트로 쓰인다. 쓰는 표가 그 기호를 가진 `UnknownUnit`은 `Unencodable`이다. 이것은 1단계 시험 `tests/lines`의 `a_value_is_a_quantity_of_the_product_table_or_a_word`가 박아 둔 답(기호 `Volt`, `v`, `mV2`가 `WrongType { field: "unit" }`)을 바꾼다: 그 셋은 S2-N12가 넘김(W-2의 (a))으로 고친다. 빈 기호(`""`)의 답은 그대로다.
- 머리의 `selection`과 `images`(`hbs_record.md` 4.2절)를 쓰고 읽는 것, 머리의 `units`를 거르지 않고 쓴 그대로 읽는 것(8.1절).
- `as`의 일곱 철자를 세 자리에서 쓰고 읽는 것(4.1절). `s2_flash`의 `probe.load image=…`가 기록 줄의 `args`와 묶음 A의 `args`에서 `path`로 다닌다.
- 이 단위가 더한 `tests/line_values/`의 쓰기 거절 시험은 S2-N12가 본문의 시험으로 바꾼다.
- S2-N12가 위의 넷을 닫았다(22절).

## 19. 계약 29c와 29e의 넓힘 (꾸러미 S2-C3 행 j0)

꾸러미 S2-C 결정 34절의 1, 2, 6, 9가 이 크레이트에 준 것이다. 기록 쪽의 타입과 줄의 꼴은 `hbs_record.md` 18절, 시뮬레이터 쪽은 `hbs_sim.md` 18.1절과 19.1절이 적는다.

### 19.1 기록 줄의 새 꼴

- **라벨 둘(진짜).** `read`의 `cause` `identity`와 `fault`의 `kind` `identity_mismatch`는 `hbs_record`의 닫힌 표로 지금 쓰고 읽는다(15절의 "넓힌 라벨"과 같은 길).
- **S2-N12가 쓰고 읽는 것.** 거부된 읽기(`outcome` `refused`), `refused` 줄의 `refusals`, `safe_plan` 줄의 `nothing`, 둘째 묶음의 거부(`group_not_offered`, `outside_region`, `image_unavailable`, `identity_mismatch`, `identity_unverified`)를 `hbs_record.md` 18.1절의 꼴로 쓰고 읽는다(16절의 48, 50, 55). S2-N12 전에는 `encode_line`이 그것을 `Unencodable`로 거절했고 `decode_line`은 `refusals`와 `nothing`을 모르는 멤버로 알렸으며 `read`의 `outcome` `refused`와 둘째 묶음의 `error` 철자는 `WrongType`이었다. 꾸러미 S2-N14 수정 회차(꾸러미 S2-C 결정 47절의 C9)가 거부 하나를 더했다: `arg_unfit`(`refusal` [{`from`, `got`}], 값이 매개변수의 선언된 타입이 아니거나 선언된 범위 밖인 인자마다). 철자 표는 `hbs_record`의 것이고(`RefusalError::as_str`), 멤버 이름은 `limit_refused`의 `refusal`, `from`, `got` 그대로라 새 전송 키가 없다. 다른 거부의 멤버(`region` 따위)를 함께 지닌 `arg_unfit`은 `WrongType`이다.
- **`refused` 진단의 데이터(꾸러미 S2-C3 수정 회차의 행 r3, `fix.md`의 C3).** 진단 항목의 `exceeded` 뒤의 `profile`?, `safe_order`?, `file`?(`hbs_record.md` 4.2절, 19.2절)을 S2-N12가 쓰고 읽는다(16절의 49). 세 멤버가 없는 줄의 바이트는 그대로다. S2-N12 전에는 `about`이 `Some`인 줄을 쓰지 않았고 세 멤버는 모르는 멤버였다.
- 읽기 줄의 결과가 `hbs_record::ActionOutcome`이다(W-3): `src/line_read.rs`는 `refused`면 거부를, 아니면 `ActionOutcome::Issued`를 읽는다.

### 19.2 시뮬레이터의 단위 입력 (계약 29e, 결정 34절의 6)

- **`pack_unit_table(units)`(진짜).** 제품 표에 팩 단위 선언의 목록을 `UnitTable::with_units`로 한 번에 더한 표와 그 문제들이다. 팩마다 한 항목, 목록이 처음 든 차례이고, 팩마다 선언은 목록의 차례다. `unit_table(header)`는 `pack_unit_table(&header.units)`다(8.1절의 규칙 그대로). 시뮬레이터가 `units` 입력의 목록으로 짓는 표도 이것이다(`hbs_sim.md` 19.1절의 3): 레지스트리의 `Registry::pack_units()`가 주는 목록이 머리의 `units`이고 시뮬레이터의 입력이므로, 세 자리의 표가 같은 함수, 같은 목록에서 나온다(`hbs_catalog.md` 23.13절).
- **`encode_units(units)`, `decode_units(text)`(진짜, S2-N12).** `units` 입력의 글이다: 머리의 `units` 멤버와 같은 철자의 JSON 배열 하나([{`pack`, `symbol`, `dimension`, `factor`}], `factor`는 십진수의 표준 글)와 줄바꿈(LF) 하나, 공백 없음, BOM 없음. 읽기는 쓴 차례 그대로 주고 모르는 멤버, 이름이 아닌 팩, 표준 글이 아닌 수는 `WrongType`이다(16절의 54). 머리의 `units` 멤버와 같은 코드(`line_write::unit_decl`, `line_read::unit_decl`)로 쓰고 읽는다.

### 19.3 시험

`tests/record_answers/`(S2-N12가 본문의 시험으로 바꿨다): 두 라벨이 바이트에서 읽히고 같은 바이트로 쓰인다, 거부된 읽기와 행 j0의 멤버와 `refused` 진단의 데이터가 손으로 쓴 바이트로 쓰이고 읽힌다, 그 줄이 배제하는 멤버는 쓰이지도 읽히지도 않는다, `units` 입력은 머리의 `units` 멤버의 철자이고 `pack_unit_table`은 같은 선언을 든 머리의 `unit_table`과 같다.

### 19.4 S2-N12가 닫는 것

- 19.1절의 멤버와 거부 철자를 쓰고 읽는 것(`hbs_record.md` 18.1절의 표, `refused` 진단의 데이터는 `hbs_record.md` 19.2절과 기록 `variants.lines`의 `n` 56), `encode_units`와 `decode_units`의 본문과 그 시험(머리의 `units` 멤버와 같은 바이트, 쓴 차례, 거절). S2-N12가 닫았다(22절).

## 20. 계약 29의 기준 대화록 (꾸러미 S2-C3 행 j2)

꾸러미 S2-C 계획 7.1절의 행 j2: 2단계 시나리오의 대화록, 메시지 변형 줄, 데모 대화록이다. 모두 손으로 썼다(20.8절). 9절의 바이트 규칙이 그대로 선다: ASCII(UTF-8), LF, BOM 없음, 끝 줄바꿈 하나, 탭·빈 줄·줄 끝 공백이 없다. 가림 자리(9.3절)는 `initialize`의 두 `version`뿐이다. 행 j3의 `a_<id>` 대화록은 이 절에 들지 않는다(21절).

### 20.1 파일

| id | 파일 | 줄 | `> ` 줄 / `< ` 줄 | 시뮬레이터의 입력(`hbs_sim.md` 18.1절) | 기준 기록 | 무엇 |
|---|---|---|---|---|---|---|
| `s1_boot` | `fixtures/s2/transcripts/s1_boot.transcript` | 75 | `hbs.exe` / 시뮬레이터 | 예제 프로젝트: `ecu_a.dut.toml`, `ecu_a.sim.toml`, std 타입 다섯 | `fixtures/s2/runs/s1_boot.run.jsonl` | 호출 15, `sim.advance` 5, 구독 하나(`uart.line`), 장벽 하나, 300 ms의 배너 메시지 하나와 그 credit |
| `s2_flash` | `fixtures/s2/transcripts/s2_flash.transcript` | 63 | `hbs.exe` / 시뮬레이터 | 같다 | `s2_flash.run.jsonl` | 호출 17(신원 읽기 포함), `sim.advance` 5, 구독 없음. `probe`의 안전 계획은 항목이 없고(`"plan":[]`) 끝 안전화에 `probe`가 없다 |
| `s3_cycle` | `fixtures/s2/transcripts/s3_cycle.transcript` | 95 | `hbs.exe` / 시뮬레이터 | 같다 | `s3_cycle.run.jsonl` | 호출 15, `sim.advance` 6(이른 멈춤 셋), 구독 둘(`bus.log`, `bus.frame`), 장벽 셋, 메시지와 credit 열하나 |
| `suite` | `fixtures/s2/transcripts/suite.transcript` | 161 | `hbs.exe` / 시뮬레이터 | 같다 | `suite.run.jsonl` | 호출 37, `sim.advance` 17(이른 멈춤 둘), 구독 둘, 장벽 셋, 메시지와 credit 셋 |
| `stream_faults` | `fixtures/s2/transcripts/stream_faults.transcript` | 72 | `hbs.exe` / 재생 상대 | 같다(상대는 읽지 않는다) | `stream_faults.run.jsonl` | 부록 C 1절의 잘못(20.5절). 마지막 요청에 답이 없다 |
| `pair` | `fixtures/s2/transcripts/pair.transcript` | 41 | `hbs.exe` / 시뮬레이터 | 같다 | `pair.run.jsonl` | 호출 10, 구독 없음. `uart`를 열지 않는다(`hbs_engine.md` 16.9절의 `roles_to_open`) |
| `sim_streams` | `fixtures/s2/transcripts/sim_streams.transcript` | 49 | `hbs_simhost`의 시험 / 시뮬레이터 | 예제 프로젝트의 `ecu_a`(위와 같다) | 없다 | 시뮬레이터만의 시험(계획 1.3절, 20.6절) |
| `demo_fan` | `fixtures/s2/demo/transcripts/demo_fan.transcript` | 67 | `hbs.exe` / 시뮬레이터 | 데모 프로젝트: `rig_a.dut.toml`, `rig_a.sim.toml`, `fan.type.toml`, std `supply.type.toml`, 단위 입력(`[{"pack":"demo","symbol":"rpm","dimension":"demo.rotation","factor":"1"}]`와 LF) | `fixtures/s2/demo/runs/demo_fan.run.jsonl` | 호출 15, `sim.advance` 4(이른 멈춤 하나), 구독 하나(`cooler.alarm`), 팩 타입의 정격 |
| (변형) | `fixtures/s2/transcripts/variants.lines` | 41 | | | | 20.7절 |

- 첫 줄은 `hbs-transcript 1 bundle B`다. 묶음 B의 메시지가 없는 세션(`s2_flash`, `pair`)도 그렇다: 열기 답의 `groups`, `channels`, `ratings`가 2단계의 것이다(17.3절, `hbs_sim.md` 21.2절).
- `demo_fan_limit`에는 대화록이 없다: 자식을 띄우지 않는다(`demo-pack.md` 3.7절).
- 예제 프로젝트의 입력은 기준 기록의 머리 `inputs`와 같은 파일이다(프로필, 모델, `type` 다섯). 실행에서 `hbs.exe`는 입력 저장소의 경로를 준다(`hbs_cli.md` 20.8절). 시뮬레이터의 시험은 같은 바이트를 다이제스트 이름의 파일로 두고 띄운다(`hbs_sim.md` 26절의 방법).

### 20.2 세션의 꼴 (9.1절을 넓힌다)

- **두 쪽.** `> ` 줄은 호스트(또는 시뮬레이터를 모는 시험)가 쓴 줄이다: 요청, 또는 알림 `device.credit`. `< ` 줄은 어댑터가 쓴 줄이다: 응답, 또는 알림 `device.event`, `log`(17.1절, `hbs_testkit.md` 6.2절). envelope는 `hbs_rpc`가 쓰는 대로다: 요청은 `id`, `jsonrpc`, `method`, `params`, 알림은 `jsonrpc`, `method`, `params`, 응답은 3절 그대로다.
- **끼어듦.** 한 `> ` 줄 아래의 `< ` 줄들은 어댑터가 그 줄을 읽은 뒤, 다음 `> ` 줄을 읽기 전에 쓰는 것이다. 그래서 요청이 낳은 메시지는 그 요청의 답 앞에 선다(V2). 시뮬레이터가 credit을 기다리는 동안(V4)에는 요청 아래에 `< ` 줄이 없고, 기다리던 credit의 `> ` 줄 아래에 메시지와 답이 온다(`sim_streams`만, 20.6절). 재생 상대는 이 정의 그대로 받은 k번째 줄마다 그 아래 줄들을 쓴다.
- **교환.** 요청 id는 `rpc:1`부터 하나씩 오른다. 걸린 교환은 하나다(`hbs_engine.md` 4.1절): 다음 요청은 앞 요청의 답 뒤에만 온다. 요청과 그 답 사이에는 알림만 선다. 알림에는 id도 답도 없다. 답이 없는 요청은 `stream_faults`의 마지막 하나뿐이다(20.5절).
- **호스트의 credit**(B8, `hbs_cli.md` 21.2절, 21.3절의 7). 호스트는 답보다 먼저 온 메시지를 답보다 먼저 엔진에 넘기고, 기록 줄을 덧붙인 뒤 그 구독에 `device.credit {subscription, credit: 1}`을 보낸다. 그래서 받은 구독의 메시지마다 credit 줄이 하나, 메시지의 차례로, 그 메시지가 선 교환의 답 뒤이자 다음 요청 앞에 선다. 모르는 구독의 메시지에는 credit이 없다(B9). 구독의 처음 credit은 `STREAM_CREDIT` = 1이다.
- **어댑터의 credit**(B6). 어떤 구독의 메시지도 그 구독에 남은 credit 없이 오지 않는다. `seq`는 구독마다 1부터 빈틈없이 오른다(B10). 예외는 `stream_faults`가 일부러 낸 빈틈과 모르는 구독이다(20.5절).
- **차례.** `initialize`, 연 역할마다 `device.open`(`roles_to_open`의 차례), 역할마다 `device.safe_plan`(프로필의 `safe_order`가 이름 짓는 연 역할을 먼저, 그다음 연 차례, `hbs_engine.md` 16.12절), 테스트의 호출(`device.invoke`, `sim.advance`, `device.subscribe`, `device.mark`), 끝 안전화(같은 차례로 역할마다 `device.safe`와 확인 읽기. 보내는 것이 없는 역할은 둘 다 없다), 연 역할마다 연 차례로 `device.close`, `shutdown`.
- **열기 답**(`hbs_sim.md` 13.7절, 21.2절). 끝점은 언제나 하나이고 id는 `twin`이다. 역할마다 `groups`, `channels`, `ratings`는 이렇다.

| 역할(타입) | `groups` | `channels` | `ratings` |
|---|---|---|---|
| `main`(`supply@1`) | `["protection","watchdog","remote_sense"]` | `["1"]` | `{"items":[{"kind":"voltage","max":{"value":"30","unit":"V"}},{"kind":"current","max":{"value":"5","unit":"A"}}]}` |
| `ign`(`relay@1`) | `["readback","pulse"]` | `["1"]` | `{}` |
| `probe`(`debugger@1`) | `["flash","symbols"]` | `["twin"]` | `{}` |
| `uart`(`console@1`), `bus`(`can@1`) | `[]` | `["twin"]` | `{}` |
| `cooler`(`demo.fan@1`) | `[]` | `["twin"]` | `{"items":[{"kind":"speed","max":{"value":"5000","unit":"rpm"}}]}` |

- **채널.** 안전 계획의 항목, `device.invoke`, `device.subscribe`, `device.safe`의 답에서 채널은 그 장치의 열기 답이 알린 채널 하나다. 채널이 없는 타입(`per_channel = false`)은 끝점 id `twin`이다(꾸러미 S2-C 결정 34절의 1).
- **값의 `as`**(4.1절). 인자와 답의 값은 기록 줄과 같은 철자다: `probe.read32`의 `addr`(`address`)와 `mask`(`int`), `probe.load`의 `image`(`path`)와 결합이 채운 `verify`(`bool`, JSON 참거짓), `probe.var`의 `name`(`text`), `console.send_line`의 `text`(`text`), `can.send`의 `id`(`int`)와 `data`(`bytes`). 읽은 정수는 `int`다.
- **구독.** `device.subscribe`의 `stream`은 사건 읽기의 이름(`line`, `frame`, `alarm`, `trip`)이거나 타입의 스트림 이름(`log`)이다. `channel`은 연 채널이고 `credit`은 1이다. 구독 id는 시뮬레이터의 `u<k>`다(`hbs_sim.md` 21.2절). 재생 상대도 같은 id를 쓴다.
- **시뮬레이터의 시각**(V1~V3). 기준 세션에는 나눈 순간이 없어, 시뮬레이터가 보낸 메시지마다 `through_ns`는 그 순간이고 `clock`은 `virtual`이다(나눈 순간에서는 마지막 메시지만 싣는다, V2). 항목은 `t` = [순간, 순간], `clock` = `virtual`, `origin` = 그 읽기가 선언한 출처(`measured`)다. 답의 값과 장벽 답의 `t`는 [지금, 지금], `virtual`이다. `sim.advance`의 답은 지금보다 크고 `to_ns` 이하이며, `to_ns`보다 작으면 그 아래에 그 순간의 메시지가 있다(이른 멈춤). 호스트는 지금과 같은 시각을 묻지 않는다(6절 규칙 2).

### 20.3 악수의 다이제스트

`initialize`의 `manifest_sha256`(양쪽)은 그 실행이 시뮬레이터에 주는 타입 파일의 타입 집합 다이제스트(`hbs_files::registry_digest`, `hbs_cli.md` 20.8절의 A11, `hbs_sim.md` 18.1절의 악수)의 16진 64자다. 기록 머리의 `registry`(레지스트리 내용 다이제스트)가 아니다. 해시한 글은 줄마다 `type <타입 id> <파일 다이제스트>`와 LF이고 줄은 바이트 차례다. 파일 다이제스트는 `std.txt`, `demo.txt`의 값이다. 값은 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 셌고 같았다.

| 프로필 | 해시한 글의 줄(타입 id) | 값 |
|---|---|---|
| `ecu_a`(예제 세션 여섯과 `sim_streams`) | `can@1`, `console@1`, `debugger@1`, `relay@1`, `supply@1` | `bf010071fe082abc02fb7e62ed304091a378bcce309ee114bed18009b3dee4fd` |
| `rig_a`(`demo_fan`) | `demo.fan@1`, `supply@1` | `1f711e6b41ac9cf75fca037c7086d0bcd0b9725ea8b2de23d54d3ea118282bd8` |

두 값과 아래 `board_a`의 값은 계약 변경 S3-CS가 std 개정(`supply.type.toml`, `debugger.type.toml`의 바이트)으로 제자리에서 다시 낸 것이다. 대화록에서 바뀐 것은 `initialize` 두 줄의 `manifest_sha256`뿐이다(`fixtures/README.md` 2단계 절의 덧붙임 7).

단위 입력(`--input units`)은 이 다이제스트에 들지 않는다(`hbs_sim.md` 18.1절).

### 20.4 기록과의 대응

기준 기록이 있는 대화록은 그 기록과 같은 이야기를 한다(9.1절의 대응을 넓힌다). 세션을 차례로 따라가면 교환마다 그것이 낳는 기록 줄이 호스트가 덧붙이는 차례로 나온다: 답보다 먼저 온 메시지의 줄이 그 교환의 줄보다 앞선다(`hbs_cli.md` 21.2절).

| 대화록 | 기록 |
|---|---|
| 받은 구독의 `device.event` | `event`: 그 구독의 스트림, `seq`, 항목(알아듣지 못한 항목은 그 JSON 글을 지닌 `raw`), `through`(`through_ns`와 `clock`). 호스트가 워터마크로 넘기지 않은 것(이 판이 모르는 `clock`, 메시지 수준의 모르는 멤버)은 `through_raw`(받은 `through_ns`와 `clock`의 글, `hbs_record.md` 4.2절, `hbs_cli.md` 21.3절의 5). 기준 대화록에는 그런 메시지가 없다 |
| 받은 적 없는 구독의 `device.event` | `fault` `port_lost`, `{kind: subscription_unknown, text: <그 id>}`(B9) |
| `device.safe_plan` | `safe_plan`: 역할, 판, 끝점을 뺀 항목 |
| `values`가 `{}`인 `device.invoke` | `action`: `<역할>.<동작>`, 같은 `args`(`{}`이면 없다) |
| 값이 있는 `device.invoke` | `read`: `<역할>.<읽기>`, 같은 `args`와 `values` |
| `device.subscribe` | `subscribe`: `<역할>.<스트림>`. `done`이면 그 구독, 오류면 `adapter_rejected`와 `{kind, text: <detail>}` |
| `device.mark` | `mark`: 그 구독의 스트림, `mark_seq`. 오류면 `adapter_rejected`(`mark_seq` 없음) |
| `device.safe` | `safe`: 역할, 끝점을 뺀 채널 |
| `initialize`, `device.open`, `sim.advance`, `device.credit`, `device.close`, `shutdown`, `log` | 없다 |

- 그 종류의 기록 줄은 모두 교환이 있고 차례가 같다. 역할은 머리의 `roles` 차례로 열리고, 실행이 열지 않는 역할(`pair`의 `uart`)은 빠진다.
- 시각: 엔진의 지금은 마지막 `sim.advance`의 답이다. `t`가 있는 줄은 [지금, 지금]이다. `event` 줄의 `at`은 그 메시지가 선 `sim.advance`의 답(`hbs_record.md` 16.5절의 읽기 1)이고, 다른 교환 아래에서는 지금이다.
- 끝까지 간 `wait D`(기록의 `wait` 줄에 `late`가 있다)는 그 끝으로의 `sim.advance` 하나이고 이른 멈춤이 없다. 이른 멈춤 뒤에 엔진이 아직 기다리면 같은 시각을 다시 묻는다(V5, `hbs_engine.md` 16.3절): `suite`의 200 ms, `stream_faults`의 3.5 s.
- 이른 멈춤은 계획과 모델이 주는 것뿐이다: `suite`(200 ms를 물어 100 ms의 `M8` 프레임, 3 s를 물어 2.3 s의 둘째 배너), `s3_cycle`(회차마다 창 끝을 물어 `psu.on` 100 ms 뒤의 `0x123`), `stream_faults`(3.5 s를 물어 3.2 s의 약한 출처 항목), `demo_fan`(2 s를 물어 1.2 s의 경보), `sim_streams`(1 s를 물어 300 ms와 600 ms의 배너).

### 20.5 `stream_faults` (재생 상대의 각본)

`hbs_record.md` 16.3절의 step마다 잘못 하나다. 상대는 열기, 안전 계획, 장벽, 호출에 실제 시뮬레이터처럼 답한다(같은 그룹, 정격, 채널. `hbs_record.md` 16.5절의 읽기 11). 잘못은 아래뿐이다.

| step | 대화록 |
|---|---|
| 1 | 첫 `device.mark`(`u1`) 아래에 `seq` 1의 `"BOOT OK"`(시각 0, `through_ns` 0) 메시지, 그다음 `mark_seq` 1의 답(B13: 장벽 앞) |
| 2 | `uart.send_line text="status"` 아래에 `log`(`warn`, `u1: 1 message dropped`)와 `seq` 3의 `"status"` 메시지(`seq` 2가 없다, B12) |
| 3 | `bus.send` 아래에 `u2`의 `seq` 1. 항목 셋이 `fixtures/s2/runs/stream_faults_raw.lines`의 세 줄 바이트 그대로이고(모르는 멤버 `note`, 모르는 출처 `estimated`, 맞지 않는 값 `"0x123"`), `through_ns` 3 000 000 000, `clock` `adapter`다(B16) |
| 4 | `main.trip`의 `device.subscribe`에 오류 `rejected`(`detail` `subscription refused`) |
| 5 | `u1`의 `device.mark`에 오류 `rejected`(`detail` `mark refused`) |
| 6 | 3.5 s를 묻는 `sim.advance` 아래에 3.2 s의 `"QUIET"`(출처 `commanded_unconfirmed`, `seq` 4)와 답 3.2 s(이른 멈춤). 다시 묻는 3.5 s에 답 3.5 s |
| 7 | 4.5 s를 묻는 `sim.advance` 아래에 받은 적 없는 구독 `u3`의 메시지(`seq` 1, 4 s의 `"BYE"`). 그 요청에는 답이 없다 |

- 호스트는 `u3`의 메시지에서 포트를 잃고(`subscription_unknown`) 요청을 더 보내지 않으며(`hbs_cli.md` 6.6절의 2) 자식의 stdin을 닫는다. 상대는 각본의 마지막 요청 뒤에 지시 줄이 없으므로 stdin의 끝에서 코드 0으로 끝난다. 호스트가 줄을 하나 더 쓰면 상대는 `EXIT_BEYOND_SCRIPT`(91)로 끝나고 일지에 그 줄이 남는다(`hbs_testkit.md` 6.3절).
- 마지막 요청에 답이 없는 까닭: 상대가 그 답을 쓰면, 포트를 잃은 뒤 그 답을 호스트가 받아 무엇을 쓰는지가 사건의 차례에 걸린다. 쓰지 않으면 일지와 기록과 `err`가 하나로 정해진다.
- 셋째 step의 줄(44줄)은 이 대화록에서 모르는 멤버(`items.0.note`)와 모르는 철자(`items.1.origin`의 `estimated`)가 든 하나뿐인 줄이다. S2-N12의 같은 바이트 시험에서 빠지는 줄이다.
- `log`는 기록에 들지 않고 호스트의 `err`에 한 줄이다(`hbs: 시뮬레이터 log warn: u1: 1 message dropped`, `hbs_cli.md` 21.5절).

### 20.6 `sim_streams` (시뮬레이터의 시험)

`hbs_simhost`의 시험이 `> ` 줄을 하나씩 보내고 그 뒤에 와야 하는 `< ` 줄을 견준다(`hbs_sim.md` 26절의 방법, 26.1절). 입력은 예제 프로젝트의 `ecu_a`다(20.1절). 계획 1.3절의 경우가 이 차례로 있다.

1. `uart.line`의 구독(credit 1) → `u1`. 같은 스트림의 둘째 구독 → `rejected`(B4). 쌍둥이가 내지 않는 스트림 `main.telemetry`의 구독 → `unsupported`(`detail` 없음, `hbs_sim.md` 21.2절, 꾸러미 S2-C 결정 34절의 8).
2. 걸린 것 없는 장벽 → 곧바로 `mark_seq` 0.
3. `main.set`, `main.on`, `ign.close` 뒤 1 s를 묻는 `sim.advance` → 300 ms의 배너 메시지(`seq` 1)와 답 300 ms(이른 멈춤. 100 ms의 `M8` 프레임은 구독이 없는 스트림이라 멈추지 않는다).
4. credit을 돌려주지 않은 채 장벽 → `mark_seq` 1(메시지 뒤의 걸린 것 없는 장벽). `ign.open`, `ign.close`.
5. 1 s를 묻는 `sim.advance`: 600 ms의 배너에 credit이 없어 시뮬레이터는 아무것도 쓰지 않는다(V4). 모르는 구독 `u9`의 `device.credit`은 아무것도 바꾸지 않는다(stderr 한 줄). `u1`의 `device.credit` 뒤에 메시지(`seq` 2)와 답 600 ms가 온다.
6. `bus.frame`의 구독 → `u2`(거절된 구독은 번호를 받지 않는다). 1 s를 묻는 `sim.advance` → 1 s(그 사이에 메시지가 없다).
7. `uart`의 `device.close` → 그 장치의 구독이 끝난다(B3): `u1`의 장벽 → `rejected`. `shutdown`.

- `rejected`의 `detail` 글(`stream line of d3 already has subscription u1`, `subscription u1 is not live`)은 손으로 고른 예다. 그 글은 계약이 아니다(`hbs_sim.md` 22절). 그래서 S2-N15는 이 두 오류 줄을 `code`, `message`, `data.kind`와 `detail`이 비지 않은 글인지로 견주고, 다른 모든 `< ` 줄은 가린 뒤 바이트로 견준다(20.11절의 6).

### 20.7 `variants.lines` (묶음 B)

- 1줄은 `hbs-lines 1 bundle B`다. 그다음 40줄이다. 세션이 아니다: 응답 줄은 위에서 가장 가까운 요청 줄에 답하고 그 id를 가진다. 알림은 어디에나 설 수 있다. 요청 id는 `rpc:1`부터 오른다. 형식 줄이 달라 재생 상대의 대본이 아니다.
- 세션에 없는 모양과 철자를 하나씩 손으로 고정한다(부록 C 3.2.4절): `min`이 있는 정격과 팩 단위의 정격, `as`의 일곱 철자와 모르는 철자 하나가 `args`, `values`, `data`마다, `channel` 없는 구독과 credit 0의 구독, 어댑터가 고른 다른 꼴의 구독 id, 구독의 오류 `unsupported`(`detail` 없음)와 `rejected`, `mark_seq` 0, 이른 쪽 경계가 `null`인 장벽 답, 장벽 답의 시계 넷과 모르는 `wall`, 장벽의 오류, 2 이상의 credit, 워터마크만 있는 메시지와 아무것도 없는 메시지, 이른 쪽 경계가 `null`인 항목, `adapter`와 `engine`의 워터마크와 모르는 시계의 워터마크, 필드 둘(하나는 양)과 낱말 필드의 항목 둘, 항목의 출처 여섯과 모르는 `estimated`, 항목의 시계 넷과 모르는 `wall`, `LogLevel`의 넷과 모르는 `trace`.
- 모르는 멤버가 든 줄(읽으면 `unknown_fields`에 오고 다시 쓴 바이트는 원래 줄이 아니다): 34줄 `items.0.quality`, 35줄 `items.0.data.text.lang`과 `dropped`, 41줄 `source`. 5줄은 열기 답의 `ratings` 안의 모르는 멤버다(`ratings_from_wire`의 `items.0.quality`, `source`). 묶음 A의 본문은 `ratings`를 불투명하게 지니므로 그 줄은 같은 바이트로 다시 쓰인다.
- 모르는 철자가 든 줄(`Known::Unrecognized`): 8줄 `args.ratio.as`의 `float`(호스트는 모르는 철자를 쓰지 않는다. 받는 쪽, 곧 시뮬레이터와 S2-N12의 읽기가 `ArgValue::kind`의 `Known::Unrecognized`를 지니는 줄이다, 4.1절), 10줄 `values.ratio.as`의 `float`, 22줄 `clock`의 `wall`, 31줄 `items.2.origin`의 `estimated`, 33줄 `items.0.clock`과 메시지 `clock`의 `wall`과 `items.0.data.ratio.as`의 `float`, 40줄 `level`의 `trace`.
- 단위 기호 값(`as: "unit"`)의 줄은 없다: 그 철자는 S2-N12가 더했다(꾸러미 S2-C 결정 31절의 10). 그 바이트는 S2-N12의 시험이 손으로 쓴다: 기록 줄은 `tests/line_values/`(값이 서는 자리마다), 본문은 `tests/bundle_b/`의 `a_unit_value_is_spelled_with_as_unit_in_args_values_and_data`(묶음 A의 `args`와 `values`, 묶음 B의 `data`). 이 파일의 자기 시험(`tests/stage_two_transcripts/variants.rs`)은 `unit` 밖의 일곱 철자를 찾는다. 그래서 `as: "unit"`의 기준은 4.1절의 철자와 위의 손 시험이고, 기준 줄을 새로 두지 않는다(꾸러미 S2-C 결정 57절의 3, 14.1절의 (c)).

### 20.8 만든 방법

- 세션마다 시간표를 한 번 손으로 썼다: 시나리오 글, 모델(`ecu_a.sim.toml`, `rig_a.sim.toml`), 타입 파일, `hbs_sim.md` 13.7~13.10절과 21.2절, 이 문서 3절, 4절, 6.1절, 17절, `hbs_engine.md` 5절과 16절, `hbs_cli.md` 6.5절과 21절에서 교환마다 정했다. 꾸러미 worktree의 `target` 아래에 둔 작은 스크립트(커밋하지 않았다)가 그 시간표에서 바이트를 적었다. 기준 기록을 읽어 옮기지 않았고 제품 코드를 부르지 않았다. 그 뒤에 시험이 기록과 견주었다(20.9절). `stream_faults`의 셋째 step의 항목만은 `stream_faults_raw.lines`의 줄을 그대로 옮겼다(같은 바이트여야 한다).
- `variants.lines`는 같은 스크립트로 손의 값을 적었다.

### 20.9 시험

- `hbs_wire`의 `tests/stage_two_transcripts/`(일반 JSON으로 읽는다. 시험하는 코덱이 아니다):
  - `sessions`: 바이트 성질과 줄 수와 가림 자리, 줄의 쪽과 envelope, 걸린 교환 하나와 답 없는 요청 하나, 세션의 차례와 열기 차례, 7절과 20.2절의 고정 멤버(열기 답의 표, 안전 계획, 호출 번호, 채널, 기한, 구독의 credit), 호스트의 credit(B8), 어댑터의 credit과 `seq`와 구독 id, 시뮬레이터의 시각(V1~V3), 이른 멈춤의 목록, 오류가 서는 자리와 그 꼴, 타입 집합 다이제스트와 그것이 기록 머리의 `type` 입력과 같은 파일이라는 것, 모든 줄의 멤버 표(모르는 멤버와 철자는 `stream_faults`의 44줄뿐), `stream_faults`의 잘못, `sim_streams`의 credit 기다림.
  - `records`: 20.4절의 대응과 시각, 끝까지 간 `wait`, 이른 멈춤 뒤의 다시 묻기.
  - `variants`: 바이트 성질, 응답과 요청의 대응, 멤버 표와 20.7절의 모르는 멤버와 철자의 목록, 20.7절의 모양.
  - `shapes`: 3절, 4.1절, 17.1절, 17.3절의 멤버 표를 손으로 적은 것과 그 걷기(시험의 도구).
- `hbs_simhost`의 `tests/stage_two_premises/`: 여덟 세션의 `initialize`가 그 실행의 타입 파일(std 다섯, 데모의 `fan.type.toml`)로 `hbs_files::registry_digest`가 셈하는 값을 요청과 답에 한 번씩 적는다. 멤버 이름을 글자로 쓰지 않는다(설계 11장 규칙 5).
- 변이 스물을 넣어 잡히는 것을 보고 되돌렸다: 읽은 값, 이른 멈춤의 답과 묻는 시각, credit의 차례와 빠짐, `log`의 빠짐, 정격, 기다린 답의 빠짐, 채널, 인자의 `as`와 값, 변형 줄의 빠짐과 목록에 없는 모르는 멤버, `seq`, 워터마크, 다이제스트(`hbs_simhost`의 시험도 잡았다), 모르는 구독, `mark_seq`, 그룹, 다른 시계.

### 20.10 구현 꾸러미가 닫는 것

- **S2-N12**: 17.8절. 이 대화록들과 `variants.lines`의 모든 `params`, `result`, `error`가 구조체로 읽히고 같은 바이트로 쓰인다. 빠지는 줄은 `stream_faults`의 44줄과 `variants.lines`의 34, 35, 41줄(모르는 멤버)이고, 5줄의 `ratings`는 `ratings_from_wire`가 두 모르는 멤버를 낸다. `mask_transcript_line`은 묶음 B의 모든 줄에서 그대로다. 닫았다(22절, `tests/stage_two_transcripts/bodies.rs`).
- **S2-N15**: 실제 시뮬레이터가 답하는 일곱(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `pair`, `demo_fan`, `sim_streams`)을 20.1절의 입력으로 띄워 `> ` 줄을 하나씩 보내고 `< ` 줄을 가려 견준다(`hbs_sim.md` 26.1절, 20.6절의 `detail`). `> ` 줄이 알림이면 답을 기다리지 않는다. 닫았다(꾸러미 S2-C 결정 48절, `hbs_sim.md` 26.1절).
- **S2-N16b**: `hbs run`이 내는 기록이 기준 기록과 같고(`mask_header` 뒤), 재생 상대로 돈 `stream_faults`의 일지가 이 대화록의 `> ` 줄과 같다(credit 줄 포함, `hbs_cli.md` 20.14절). 실제 시뮬레이터의 실행은 이 대화록의 세션을 지난다. 닫았다(꾸러미 S2-C 결정 51절, `hbs_cli.md` 20.14절, 21.9절).

### 20.11 정한 것 (확인했다, S2-C 결정 57절)

| # | 정한 것 | 계약과 계획이 말한 것 |
|---|---|---|
| 1 | 한 `> ` 줄 아래의 `< ` 줄은 어댑터가 그 줄을 읽은 뒤 다음 `> ` 줄을 읽기 전에 쓰는 것이다. 그래서 호스트의 credit 줄은 메시지가 선 교환의 답 뒤에 선다 | 부록 C 3.2.4절: "the peer writes the `< ` lines under the k-th `> ` line after it received the k-th line". `hbs_cli.md` 21.2절: 답보다 먼저 온 메시지를 먼저 넘긴다 |
| 2 | `stream_faults`의 마지막 `sim.advance`에는 답이 없다. `u3`의 메시지는 4 s의 `"BYE"` 항목 하나다(호스트가 받으면 그 창이 통과할 항목) | `hbs_record.md` 16.3절: "호스트가 받은 적 없는 구독 id의 `device.event`: 포트를 잃는다". 그 메시지의 내용과 답의 있고 없음은 적지 않았다 |
| 3 | `stream_faults`의 `log`는 둘째 step의 빈틈 앞의 `warn` 하나다(글 `u1: 1 message dropped`) | 부록 C 1절: "a `log` notification". 자리와 글은 적지 않았다 |
| 4 | 묶음 B의 메시지가 없는 세션도 첫 줄이 `hbs-transcript 1 bundle B`다 | 부록 C 3.2.4절: `fixtures/s2/transcripts/*.transcript`의 첫 줄 |
| 5 | `sim_streams`는 예제 프로젝트의 `ecu_a`로 띄우고, 계획 1.3절의 다섯에 쌍둥이가 내지 않는 스트림의 구독(`unsupported`)과 `device.close` 뒤의 장벽(`rejected`)을 더했다 | 계획 1.3절: "credit 1, waiting for `device.credit` inside `sim.advance`, mark with nothing pending, second subscribe, credit for an unknown subscription, early stop". 입력은 적지 않았다. 더한 둘은 `hbs_sim.md` 21.2절의 H35와 `device.close`의 줄이다 |
| 6 | `sim_streams`의 `rejected` 오류 둘은 `detail`의 글을 견주지 않는다(비지 않은 글인지만 본다) | `hbs_sim.md` 22절: `detail`의 글은 계약이 아니다. 같은 절의 끝 줄은 "바이트로 고정한다"고 적었다. 이 행이 그 줄을 이 규칙에 맞췄다 |
| 7 | 묶음 B의 `variants.lines`에 묶음 A 메서드의 29b 멤버(`as`, `ratings`의 내용, `channels`의 `twin`)도 둔다 | 부록 C 3.2.4절: "every member and spelling of 3.2.1 that no session holds"(묶음 B의 메시지). 계획 4절 계약 29의 단위 29b가 `values`와 `data`의 `as`, `ratings`의 내용(부록 B OD-D-10)을 같은 단위에 둔다 |
| 8 | `variants.lines`의 `as`는 일곱 철자와 모르는 철자 `float` 하나를 `args`, `values`, `data`마다 지닌다. `args`의 것은 8줄이다(20.7절) | 4.1절: `ArgValue::kind`도 모르는 철자를 `Known::Unrecognized`로 지닌다. 행 j2는 `args`에 알려진 일곱만 두고 문서는 셋 모두에 모르는 철자가 있다고 적었다(검토 F40). S2-C3 수정 회차가 8줄의 `args`에 `ratio`(`float`)를 더해 문서가 말한 줄을 두었다 |

## 21. 1단계 시나리오의 재발행 대화록 `a_<id>` (꾸러미 S2-C3 행 j3)

꾸러미 S2-C 계획 7.1절의 행 j3: 1단계 시나리오를 2단계의 적재와 std 팩으로 다시 낸 대화록 여덟(`fixtures/s2/transcripts/a_<id>.transcript`, 계획 1.3절, OD-1 (a), W-5)이다. 같은 이름의 기록 아홉과 `runs.txt`는 [`hbs_record.md`](hbs_record.md) 16.6절이다. 9절의 바이트 규칙이 그대로 선다(ASCII, LF, BOM 없음, 끝 줄바꿈 하나, 탭·빈 줄·줄 끝 공백 없음). 가림 자리는 9.3절 그대로 `initialize`의 두 `version`이다.

### 21.1 파일

| id | 줄 | `< ` 줄을 쓰는 쪽 | 입력(`hbs_sim.md` 18.1절) |
|---|---|---|---|
| `a_pass`, `a_fail_current`, `a_fail_teardown`, `a_no_verdict` | 77, 87, 87, 25 | 실제 시뮬레이터(그리고 1단계처럼 재생 상대) | `board_a.dut.toml`, `board_a.sim.toml`, 2단계 std `supply.type.toml` |
| `a_foreign_setpoint` | 21 | 같다 | `board_a_foreign.dut.toml`, `board_a_foreign.sim.toml`, 같은 타입 파일 |
| `a_sim_faults` | 21 | 실제 시뮬레이터(`hbs_simhost`의 시험이 요청을 하나씩 보낸다) | `board_a`와 같다 |
| `a_peer_faults` | 41(1단계 39) | 재생 상대 | 같다(상대는 읽지 않는다) |
| `a_sim_lost` | 15 | 재생 상대(`! exit 1`로 끝난다) | 같다 |

1단계 대화록(`fixtures/s1/transcripts/<id>.transcript`)에서 아래만 다르다. 그 밖의 줄은 바이트로 같다.

1. **형식 줄** `hbs-transcript 1 bundle B`(20.11절의 4와 같은 규칙: 열기 답의 `groups`와 `ratings`가 2단계의 것이다). 묶음 B의 메시지는 없다.
2. **악수.** `initialize`의 `manifest_sha256`(양쪽)은 2단계 `supply.type.toml` 하나의 타입 집합 다이제스트 `b7a3def220029fe85b60c970574ced5704cd52d2bda8d95e608e32cdeeb26a91`다(해시한 글은 `type supply@1 sha256:9325d513…`와 LF, `runs.txt`의 `types board_a`). `board_a`의 역할은 `main` 하나다(`hbs_cli.md` 20.4절의 A11).
3. **열기 답.** `main`의 끝점은 20.2절의 표 그대로다: `groups` `["protection","watchdog","remote_sense"]`, `channels` `["1"]`, `ratings` `{"items":[{"kind":"voltage","max":{"value":"30","unit":"V"}},{"kind":"current","max":{"value":"5","unit":"A"}}]}`.
4. **`a_peer_faults`의 해제.** `on`의 교환(`rpc:6`) 바로 뒤에 엔진이 첫 테스트 끝에 놓는 `main.off`(`hbs_record.md` 16.6절)의 교환이 하나 선다: `device.invoke` `{"device":"d1","endpoint":"twin","call":"c4","verb":"off","channel":"1","args":{},"deadline_ms":5000}`(`rpc:7`), 답 `{"outcome":"done","values":{}}`. 그 뒤의 요청 id와 호출 번호는 하나씩 밀린다(`rpc:8`부터, `c5`부터). 상대의 다른 답은 1단계 그대로다.
5. **`a_sim_faults`의 묶음 밖 메서드.** 1단계의 `device.subscribe`(`params` `{}`)는 2단계 시뮬레이터에서 묶음 B의 메서드이고 `params`를 먼저 읽어 `rejected`(계약이 아닌 `detail`)가 된다(`hbs_sim.md` 21.2절, 22절의 29e 표). 그 자리에 어느 묶음도 쓰지 않는 이름 `fixture.no_such_method`(`params` `{}`, 아래 "예약한 이름")를 둔다: 묶음 A와 B 밖의 메서드라 `params`를 읽지 않고 `unsupported`(`detail` 없음)이고, 답의 바이트는 1단계 그대로다(꾸러미 S2-C3 행 i2의 요청 6. 꾸러미 S2-C 결정 39절의 C19가 닫았다). 뒤 묶음이 계획한 이름(묶음 C의 `device.cancel`, `device.kick`, `device.health`, 12절)은 쓰지 않는다: 그 묶음이 서면 기준이 거짓이 된다. 1단계가 고른 `device.subscribe`가 묶음 B로 거짓이 된 것과 같다.
6. **`a_sim_faults`의 타입에 없는 멤버.** 1단계의 `trip`은 2단계 `supply@1`에서 그룹 `protection`의 사건 읽기다(`hbs_catalog.md` 17.2절). 그 자리에 2단계 `supply@1`이 선언하지 않는 이름 `undeclared`를 둔다(`{"device":"d1","endpoint":"twin","call":"c1","verb":"undeclared","channel":"1","args":{},"deadline_ms":5000}`): `device.invoke`의 멤버가 타입에 없어 `unsupported`(`detail` 없음, `hbs_sim.md` 22절의 표)이고, 답의 바이트는 1단계 그대로다. 그래서 이 대화록은 1단계처럼 "타입에 없는 멤버 → `unsupported`"를 고정한다. 사건 읽기의 `device.invoke`(같은 `unsupported`, `hbs_sim.md` H7)는 이 대화록이 고정하지 않는다.

- `a_sim_faults`의 네 오류(`unsupported` 둘, `out_of_range` 둘)는 그대로 넷이고 `detail`이 없다.
- **예약한 이름.** 메서드 이름 `fixture.no_such_method`는 어느 묶음도 쓰지 않는다(메서드 이름의 주인은 이 문서다, 계약 18). 뒤 묶음의 계약은 이 이름을 메서드로 더하지 않는다. 기준 파일이 "어느 묶음에도 없는 메서드"를 고정하는 자리에 쓴다(`a_sim_faults`).
- `a_limit_static`과 `a_nothing`에는 대화록이 없다: 1단계처럼 자식을 띄우지 않는다.

### 21.2 시험

- `hbs_wire/tests/reissues/`: 대화록마다 1단계 대화록의 줄을 `serde_json`으로 읽어 위 1~6의 바뀜만 한 뒤 다시 쓴 바이트가 그 줄이다(나머지 줄은 바이트로 같다). 열기 답의 `main` 끝점이 2단계 대화록 `s1_boot`의 것과 같다. `a_sim_faults`의 메서드가 묶음 A와 B 밖이고(`Method::parse`가 모른다) 뒤 묶음이 계획한 이름이 아니며, 호출한 멤버가 2단계 `supply@1`이 선언한 이름(시험에 손으로 적은 목록)이 아니고, 오류가 `unsupported`이며 넷 다 `detail`이 없다. `runs.txt`의 `types` 블록 셋을 대화록이 인용하고 그 파일 다이제스트가 그 프로필 기록의 `type` 입력이다. 기록 머리가 인용할 2단계 `supply.type.toml`의 다이제스트는 `types board_a`의 `type supply@1` 줄에서 타입 id로 찾고, 1단계 기록의 타입 파일과 다르다: 옮겨 둔 경로를 글로 적지 않으므로 S2-CX의 옮김이 이 시험을 바꾸지 않는다(`fixtures/README.md` 덧붙임 1). 기록과 `runs.txt`의 시험은 `hbs_record.md` 16.6절.
- `hbs_simhost/tests/reissues/`: 여덟 대화록의 `initialize`가 2단계 `supply.type.toml`로 `hbs_files::registry_digest`가 셈하는 값을 요청과 답에 한 번씩 적고, 1단계 타입 집합(`a60433e3…`)을 어디에도 적지 않는다.
- `hbs_cli/tests/run_digests/`: `runs.txt`의 블록 값이 해시한 글의 SHA-256이다(`hbs_record.md` 16.6절).

### 21.3 구현 꾸러미가 닫는 것과 정한 것

- **S2-N15**: 시뮬레이터가 답하는 여섯(`a_pass`, `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_no_verdict`, `a_sim_faults`)을 21.1절의 입력으로 띄워 `> ` 줄을 하나씩 보내고 `< ` 줄을 가려 견준다(`hbs_sim.md` 26.1절). 1단계 대화록의 시험은 이것으로 옮긴다(W-5). 닫았다(꾸러미 S2-C 결정 48절, `hbs_sim.md` H48).
- **S2-N16b**: `hbs run`이 재생 상대로 돈 일곱(`a_sim_faults` 밖)의 일지가 `> ` 줄과 같고, 실제 시뮬레이터로 돈 다섯이 이 세션을 지난다. 닫았다(꾸러미 S2-C 결정 51절, `hbs_cli.md` 20.14절).
- **S2-N12**: 이 대화록의 모든 묶음 A 본문이 읽히고 같은 바이트로 쓰인다(`a_sim_faults`의 `fixture.no_such_method` 줄은 묶음 밖이라 본문이 없다). 닫았다(22절).

아래 정한 것은 주도 세션이 확인했다(S2-C 결정 57절). 2행과 3행은 S2-C 결정 39절(`S2-C3/fix.md`의 C19, C20)이 정했다.

| # | 정한 것 | 계약과 계획이 말한 것 |
|---|---|---|
| 1 | 형식 줄은 `bundle B`다 | 계획 1.2절: `a_<id>`는 "the nine stage-1 scenarios under the stage-2 loader and pack". 20.11절의 4. 행 j2의 요청 2가 이 물음을 넘겼다 |
| 2 | `a_sim_faults`의 묶음 밖 메서드는 어느 묶음도 쓰지 않는 예약한 이름 `fixture.no_such_method`다(21.1절, 12절) | 행 i2의 요청 6(권고). 1단계 9.1절: "묶음 A에 없는 메서드". 행 j3은 묶음 C의 `device.kick`을 골랐다. 검토(S2-C3 계약의 문제 19)와 주도 세션의 결정(S2-C 결정 39절, `S2-C3/fix.md`의 C19)이 뒤 묶음이 계획한 이름을 뺐다: 1단계의 `device.subscribe`처럼 그 묶음이 서면 기준이 거짓이 된다. 이름과 예약은 S2-C3 수정 회차가 정했다 |
| 3 | `a_sim_faults`의 타입에 없는 멤버는 `undeclared`다(1단계 `trip`, 21.1절의 6). 사건 읽기의 `device.invoke`는 이 대화록이 고정하지 않는다 | 9.1절의 `sim_faults`: "타입에 없는 멤버 `trip`의 `device.invoke` → `unsupported`". 2단계 `supply@1`의 그룹 `protection`이 `trip`을 사건 읽기로 선언한다. 행 j3은 `trip`을 그대로 두었다. 검토(계약의 문제 20)와 주도 세션의 결정(`S2-C3/fix.md`의 C20)이 "타입에 없는 멤버 → `unsupported`"의 기준을 2단계 `supply@1`에 없는 이름으로 남기게 했다. 이름은 S2-C3 수정 회차가 정했다 |
| 4 | `a_peer_faults`의 해제 교환은 `on`의 교환 바로 뒤이고 답은 `done`이다 | `hbs_engine.md` 16.10절 H2, `hbs_record.md` 16.5절의 읽기 8. 재생 상대의 답은 각본이 정한다 |

## 22. 구현 꾸러미 S2-N12가 채운 것 (물결 3b)

꾸러미 S2-C 계획 7.2절의 S2-N12 행이다: 계약 29b와 29c가 넓힌 표면의 본문(17.8절, 18.4절, 19.4절, 20.10절, 21.3절), 그리고 그 행에 넘어온 것(S2-C 결정 23절의 1과 3, 25절의 F32, 31절의 10과 11, 34절의 12, 39절과 40절의 수정 회차 넘김, S2-C2 행 e2의 요청 5, S2-C3 행 j1의 요청 7). 이 절은 결정 17절대로 이 꾸러미가 없앤 골격과 고른 읽기를 적는다. 읽기는 16절의 39~56이다. 첫 실행의 핵심 gate가 범위 밖의 시험으로 FAIL이어서 주도 세션이 범위를 넓혔고(S2-C 결정 42절의 S2-N12 1~2), 같은 가지의 둘째 커밋(본문 2)이 골격 갈래 둘, 저장소 시험 하나, 표에 없는 기호의 단위 값을 닫았다.

### 22.1 표면과 본문

- **표면이 바뀐 것(W-3).** `device::ValueKind`에 `Unit`(`unit`)을 더했다. `ALL`은 여덟이다(16절의 28, S2-C 결정 31절의 10). `#[non_exhaustive]`가 아니고 하류에 이 열거를 `match`하는 곳은 없다. `ValueFault::UnitUnknown`은 단위 값의 모르는 기호에도 선다(16절의 44). 골격 갈래 `WireError::NotInThisStage`와 `ValueFault::NotInThisStage`를 없앴다(아래 "없앤 골격"). 기록 쪽 값 `hbs_record::LineValue`에 `UnknownUnitValue { symbol }`이 생겼다(계약 29c의 작은 바뀜, S2-C 결정 42절의 2, `hbs_record.md` 4.5절과 19.5절): 그 열거를 `match`하는 곳은 이 크레이트와 `hbs_record`의 시험 하나뿐이다. 그 밖의 표면은 그대로다.
- **본문.** 묶음 B 본문 일곱의 `encode`, `decode`(17.1절), `data_from_wire`, `data_to_wire`, `ratings_from_wire`, `ratings_to_wire`(17.3절), 묶음 A의 `as`(4.1절), `value_to_wire`, `value_out_to_wire`의 `as`, 참거짓 인자의 철자, 기록 줄의 `as`가 붙는 값과 `UnknownUnit`(8절, 8.1절), 계약 29c와 행 j0과 수정 회차의 줄 종류와 멤버(8절, 19.1절), `encode_units`와 `decode_units`(19.2절).
- **한 철자.** 값의 철자는 크레이트 안의 한 모듈(`src/value.rs`)이 세 자리 모두에 준다: 쓰기는 `spell` 하나, 읽기는 종류마다 `of_kind` 하나이고 수의 문법(기록 줄은 표준 글, 장비 쪽은 `Decimal::parse`)만 인자로 고른다(4.1절, 계획 2절의 9). `ratings`의 내용은 `src/ratings.rs`가 쓰고 읽는다.
- **없앤 골격.** `WireError::NotInThisStage`와 `ValueFault::NotInThisStage`를 없앴다. 이 크레이트에 골격 갈래는 없다. 첫 실행은 어느 함수도 그 갈래를 돌려주지 않게 했고, 본문 2가 갈래와 함께 그 갈래를 `match`하던 하류의 줄을 지웠다(결정 34절의 12, 42절의 1): `hbs_cli/src/why.rs`의 `Why::unencodable`, `hbs_cli/src/text.rs`의 `line_fault`와 그 단위 시험 `the_stage_stubs_of_contract_29_say_not_in_this_stage`의 한 단언, `hbs_simhost/src/text.rs`의 `value_fault`와 `wire_error`, `hbs_cli.md` 8.3절의 `NotInThisStage` → `쓸 수 없음(이 단계에 없음)`.
- **표에 없는 기호의 단위 값**(본문 2, 16절의 56). 기록 줄의 값 자리에서 읽기는 빈 글이 아닌 기호를 `LineValue::UnknownUnitValue`로 지니고, 쓰기는 그 기호를 `as` `unit`으로 쓴다. 다시 읽으면 같은 값이 되지 않는 둘(빈 기호, 쓰는 표가 가진 기호)은 쓰지 않는다. 그래서 머리의 선언이 `with_units`에서 빠진 팩 단위를 읽기 인자 `unit`으로 쓴 기록도 읽히고 같은 바이트로 다시 쓰인다.

### 22.2 바꾼 시험의 기대 (W-2의 (a)의 넘김)

1단계와 앞 단위의 시험 가운데 S2-N12의 본문이 답을 바꾸는 것이다. 바꾼 것은 이것뿐이다. 앞의 네 항목(1단계 시험 `tests/lines`의 셋과 `tests/values`의 둘)과 `tests/bundle_b`의 `as`를 모르는 멤버로 알리던 시험이 1단계 함수의 답이 넓힘 전과 다른 곳, 곧 W-1의 예외 전부다(17.5절, 8.1절, 꾸러미 S2-C 결정 44절의 C1). 1단계 기준 파일에는 그 값이 없어 동결 바이트는 그대로다.

- `tests/lines`의 `a_value_is_a_quantity_of_the_product_table_or_a_word`: 기호 `Volt`, `v`, `mV2`는 `WrongType { field: "unit" }`에서 쓴 그대로의 `UnknownUnit`이 되고 같은 바이트로 다시 쓰인다. 빈 기호의 답은 그대로다(S2-C 결정 31절의 11).
- `tests/lines`의 `an_int_bool_or_text_value_and_a_unit_outside_the_product_table_are_not_written`: `Int`, `Bool`, `Text` 값은 `as`와 함께 쓰이고 같은 값으로 읽힌다(부록 C 3.3.2절: "encode_line stops refusing these types"). 이름이 거짓이 되어 `an_int_bool_or_text_value_is_written_with_as_and_a_unit_outside_the_table_is_not`로 바꿨다. 위조한 단위의 거절은 그대로다.
- `tests/lines`의 `a_read_has_values_only_when_it_ended_done`의 마지막 단언: `outcome`만 `refused`로 바꾼 읽기 줄은 `WrongType { field: "outcome" }`에서 `WrongType { field: "t" }`가 된다(거부된 읽기는 줄이고 시각이 없다, `hbs_record.md` 18.1절).
- `tests/values`의 `an_argument_is_sent_in_its_standard_spelling`과 `every_kind_of_value_is_answered_and_read_back_as_itself`: 정수와 글은 `as`를 달고, 참거짓 인자는 `Unencodable`에서 `{"value":true,"as":"bool"}`이 된다(4절 "보낼 때"). 새 종류(바이트, 주소, 경로, 역할, 단위)의 사례를 더했다.
- 2부와 S2-C3의 골격 시험: `tests/bundle_b`(골격과 "모르는 멤버의 `as`" 시험, S2-C2 행 e2의 요청 5), `tests/line_values`, `tests/widened`, `tests/record_answers`의 "아직 쓰지 않는다" 시험을 본문의 시험으로 바꿨다. `tests/stage_two_transcripts/variants.rs`는 `ValueKind::ALL`이 여덟이 되어 기준 파일이 지닌 일곱(`unit` 밖)을 찾게 했다.
- 본문 2(범위를 넓힌 뒤, S2-C 결정 42절):
  - `hbs_run_store`의 `tests/append`의 `a_refused_header_gives_no_unit_table_to_the_lines_after_it`는 "이 판은 `units`가 있는 머리를 거절한다"를 박아 두었다. 그 답이 거짓이 되어, 이제 표면에 보이는 규칙(`hbs_run_store.md` 5절의 4, 6절의 5, 16절의 30)을 보는 `the_header_line_has_the_product_table_and_the_lines_after_it_that_headers_table`로 바꿨다: 머리 앞과 거부된 머리(다른 원천) 뒤의 줄은 제품 표라 팩 단위의 양을 쓰지 않고, 첫 머리 뒤의 줄은 그 머리의 표로 쓰이며, 둘째 머리는 표를 바꾸지 않고, `read_run`이 같은 사건으로 읽는다.
  - `tests/line_values`의 `a_value_with_as_is_read_in_its_standard_spelling_only`: 제품 표로 읽은 `{"value":"rpm","as":"unit"}`은 `WrongType { field: "value" }`에서 `UnknownUnitValue`가 되었다(16절의 56). 그 사례를 빼고 빈 기호와 문자열이 아닌 기호의 사례를 더했다.
  - `hbs_cli/src/text.rs`의 `the_stage_stubs_of_contract_29_say_not_in_this_stage`에서 `WireError::NotInThisStage`의 단언 하나를 지웠다(그 갈래가 없다). `StoreError::NotInThisStage`의 단언은 S2-N13의 것이라 그대로다.
  - `hbs_record`의 `tests/stage_two_records`의 `value_kind`(`LineValue`의 `match`)에 새 갈래의 줄을 더했다.

### 22.3 시험

- `tests/stage_two_lines/`: 2단계 기준 기록 여덟(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `demo_fan`, `demo_fan_limit`)의 모든 줄이 `events_<id>()`의 그 자리 사건으로 읽히고, 읽은 사건과 fixture 사건이 그 줄의 바이트로 쓰인다. 머리 줄은 제품 표로, 그 뒤는 그 머리의 표로 읽는다(`hbs_run_store`의 규칙, 16절의 30). `s3_cycle`의 첨부(`trace_s3_cycle()`), `stream_faults`의 원문 항목(데이터 파일의 글 그대로), 기록 부분 B의 `variants.lines`(제품 표로 `line_variants_b()`, `rpm`은 `UnknownUnit`, S2-C3 행 j1의 요청 7), `demo_fan_limit`의 머리가 선언한 `rpm`이 레지스트리 없이 읽히고 제품 표로는 쓴 그대로 지니는 것.
- `tests/stage_two_transcripts/bodies.rs`: 2단계 대화록 여덟, `a_<id>` 여덟, 묶음 B의 `variants.lines`의 모든 본문이 구조체로 읽히고, 봉투를 정렬해 다시 지은 줄이 파일의 줄과 바이트로 같다. 빠지는 줄은 목록이다(`stream_faults` 44줄의 `items.0.note`, 변형 줄 34, 35, 41줄). `fixture.no_such_method`의 요청만 구조체가 없다. 변형 줄 몇은 손으로 쓴 값으로 읽힌다. 모든 열기 답의 `ratings`가 그 실행의 표로 읽히고, 읽은 정격은 파일의 원소(일반 JSON으로 읽은 `kind`, `min`, `max`의 글과 기호)와 하나씩, 같은 차례로 같으며 양마다 표가 그 기호에 준 단위다(변형 줄 5줄은 모르는 멤버 `items.0.quality`, `source`. 수정 회차가 원소의 견줌을 더했다, 22.5절). `mask_transcript_line`은 모든 2단계 줄에서 그대로다.
- `tests/reissues/`: `a_<id>` 기록 아홉의 모든 줄이 읽히고 같은 바이트로 쓰이며, 머리는 1단계 머리에 바뀐 넷(`registry`, `input_digest`, `inputs`, `packs`)만 다르고 본문 줄은 1단계의 `events_<id>()`다(`a_peer_faults`는 해제 줄 `n` 6과 그 뒤의 밀린 번호).
- `tests/bundle_b/`, `tests/values/`, `tests/line_values/`, `tests/widened/`, `tests/record_answers/`: 넘어온 것의 사례마다 손으로 쓴 바이트(위 22.2절, 16절의 39~55).
- `tests/generated/stage_two.rs`: 고정 씨앗의 생성기로 묶음 B의 본문, `as`가 있는 `args`와 `values`, 세 자리의 값 변환(값의 열 종류가 선언된 타입으로 같은 값으로 읽히고 세 자리의 철자가 같다), 기록 부분 B의 줄 종류와 멤버(모든 종류의 값과 쓴 그대로의 양이 모든 자리에)를 쓰고 읽는다.
- `tests/pin/`: 2단계 기준 파일의 판 줄과 묶음 B의 다섯 메서드 철자.
- 본문 2의 시험(16절의 56): `tests/line_values/`의 `a_unit_value_whose_unit_the_table_does_not_hold_is_written_as_kept_in_every_value_place`(값이 서는 여덟 자리에서 쓰고 같은 값으로 읽는다), `a_kept_unit_value_that_would_not_read_back_as_itself_is_not_written`(빈 기호, 쓰는 표가 가진 기호), `a_unit_value_the_table_does_not_hold_is_read_as_kept_and_written_back_as_its_bytes`(손으로 쓴 줄 넷: 제품 표의 `rpm`과 `r/min`, 데모 표의 `x y`는 쓴 그대로, 데모 표의 `rpm`은 그 단위이고, 넷 다 같은 바이트로 다시 쓰인다). `tests/generated/stage_two.rs`의 생성기가 값 자리에 그 갈래를 낸다. `hbs_record`의 `tests/line_values/`: 그 갈래의 `known()`은 `None`이고, 그 값이 든 기록은 그 값이 없는 기록처럼 접힌다. `hbs_run_store`의 `tests/append/`: 위 22.2절.
- 변이 스물을 넣어 저마다 하나 이상의 시험이 잡는 것을 보고 되돌렸다: 바이트의 대문자 16진, `as`의 멤버 이름, 표에 없는 기호의 거절, 쓰는 표가 가진 기호의 쓰기, `ratings`의 같은 종류, 항목 상한, `data`의 `as` 없는 값, `through_raw`의 이름, `safe_order`의 이름, `tags`의 이름, 거부된 읽기의 시각, 단위 입력의 줄바꿈, 영역의 주소 값, 정수의 표준 글, 엔진 해제의 읽기, 워터마크 없는 시계, `as` 없는 참거짓 인자, `iteration` 밖의 `iter`, 빈 선택.

### 22.4 남은 것과 주도 세션에 요청한 것

1. (닫힘, 본문 2) **두 골격 갈래.** 첫 실행은 하류의 `match` 둘이 범위 밖이라 갈래를 남겼다. 주도 세션이 범위를 넓혔고(결정 42절의 1) 본문 2가 갈래와 하류의 줄을 지웠다(22.1절).
2. (닫힘, 본문 2) **`hbs_run_store`의 시험 하나.** 첫 실행의 gate는 이 시험 하나로 FAIL이었다. 범위를 넓혀(결정 42절의 1) 본문 2가 그 시험을 표면에 보이는 규칙의 시험으로 바꿨다(22.2절).
3. (닫힘, 본문 2) **표에 없는 기호의 단위 값.** 주도 세션이 `LineValue`에 갈래를 더하게 했다(결정 42절의 2). 16절의 56, `hbs_record.md` 4.5절과 19.5절.
4. (닫힘, S2-N11) `hbs_record.md` 14절의 39행(`Value::Unit`의 기록 철자)과 4.5절의 그 줄은 같은 물결의 S2-N11이 맞췄다(지시, 꾸러미 S2-C 결정 36절). 본문 2는 4.5절의 다른 줄(값의 갈래, "이 판")과 19.5절을 고쳤다.
5. (닫힘, S2-N13) `hbs_run_store`의 `src/units.rs`의 단위 시험 주석("Through the public surface the difference cannot be seen in this version")은 거짓이 되었다. 그 파일은 이 꾸러미의 범위 밖이라 고치지 않았고, S2-N13이 그 주석을 고쳐 썼다(꾸러미 S2-C 결정 45절의 끝).

### 22.5 수정 회차 (꾸러미 S2-C 결정 44절)

S2-N12의 별도 검토(`39e943d`)가 낸 결함 F1~F7과 계약의 문제 C1~C4를 결정 44절이 판정했다. 이 회차는 S2-N11과 S2-N9b가 병합된 main(`41d55e6`)에 이 꾸러미의 머리를 합친 위에서 고쳤다. 고친 글과 본문:

- **이 문서의 "이 판" 글**(F1). 4절 "받은 인자"가 이 판의 `arg_from_wire`(`as`를 먼저 보고, `as` `bool`의 참거짓 인자를 받는다)를 말한다. 16절의 9, 10, 25, 36, 37행은 그 행이 정한 지난 판의 읽기와 지금의 읽기를 함께 적고, 43행의 근거는 지워진 12절의 행을 그렇게 가리킨다. 18.1~18.3절의 일곱 철자와 "아직 쓰지 않음"은 그때의 글로 적었다.
- **W-1의 글**(C1). 17.5절과 8.1절이 W-1의 예외를 22.2절의 목록으로 가리키고, 그 예외가 동결 바이트를 바꾸지 않는다는 것을 적는다. 18.1절도 같다.
- **빈 `path`**(F2). `encode_line`은 `path`가 빈 글인 `resource` 줄을 `Unencodable`로 거절한다(8절 "쓰지 않는 것"): 읽기는 그 줄을 빈 값으로 쓴 `?` 멤버의 `WrongType { field: "path" }`로 거절하므로, 저장소가 덧붙이고 다시 읽지 못하는 줄이 생겼다. 시험: `tests/widened/`의 `a_member_a_new_line_kind_leaves_out_is_neither_written_nor_read`(쓰기의 거절과 손으로 쓴 `"path":""` 줄의 읽기).
- **`ratings`의 같은 `kind`**(F3, 16절의 47). 같은 `kind`는 둘째 원소를 읽은 자리에서, 그 뒤의 원소를 읽기 전에 `DuplicateKey`다. 시험: `tests/bundle_b/`의 `what_a_ratings_content_does_not_hold_is_named`(같은 `kind` 둘 뒤에 `max`가 없는 원소).
- **받은 이스케이프의 시험**(F4). `tests/bundle_b/`의 `an_argument_value_is_a_json_string_or_a_bool_with_as`가 다시 표준이 아닌 `\u` 이스케이프(`2`와 `é`의 것, 대문자 `001F`)를 든 요청을 읽고, 그 요청이 ASCII임을 먼저 본다(첫 실행은 도구가 인쇄되는 글자의 이스케이프를 그 글자로 풀어 쓴 채 커밋했다). `src/device.rs`의 `arg_from_wire` 주석도 그 예를 되찾았다. 22.2절의 "바꾼 것은 이것뿐이다"는 그대로 선다.
- **시험이 없던 읽기 둘**(F6). 16절의 51: `tests/widened/`의 `a_place_that_was_not_read_has_the_state_not_read_only`(`not_read`가 아닌 `state`, 없는 `state`, 표 밖의 `place`). 16절의 56의 끝 문장: `tests/record_answers/`의 `every_refusal_of_the_stage_two_guard_is_written_in_its_members_and_read_back`(영역의 `first`에 표에 있는 `V`, `last`에 표에 없는 `rpm`의 단위 값, 둘 다 `WrongType { field: "as" }`).
- **시험이 하지 않는 일을 적은 글**(F7). `tests/stage_two_transcripts/bodies.rs`의 정격 시험은 읽은 정격을 파일의 원소와 견준다(22.3절). `tests/stage_two_lines/`의 `the_pack_unit_quantities_of_the_variants_are_kept_as_written`은 fixture가 아니라 코덱으로 읽은 변형 줄을 손으로 쓴 값과 견준다. 20.7절이 적은 `as: "unit"`의 본문 바이트는 `tests/bundle_b/`의 `a_unit_value_is_spelled_with_as_unit_in_args_values_and_data`가 손으로 쓴다.
- **거부된 읽기의 `detail`**(C2, 16절의 48). 본문대로다: 거부된 읽기는 거부된 동작과 같은 `error`와 그 멤버를 지니고, `effect_refused`이면 `detail` {`kind`}다(8절 "동작 줄의 결과", `hbs_record.md` 18.1절). 시험: `tests/record_answers/`의 `a_refused_read_is_read_and_written_with_its_refusal`(손으로 쓴 `effect_refused` 읽기 줄).
- **단위 값의 모르는 기호의 글**(C3). `hbs_simhost/src/text.rs`의 `ValueFault::UnitUnknown` 글은 차원을 말하지 않는다: 그 오류는 양과 단위 값(차원이 없다)에 함께 서고, 오류는 어느 쪽이 선언되었는지 지니지 않는다. 시험: 그 파일의 단위 시험 `an_unknown_unit_names_its_symbol_and_no_dimension`.
- **범위 밖 문서의 "이 판" 글**(F5, C4). `hbs_record.md`의 4.2절 끝, 4.5절의 단위 값 줄, 10절의 표, 12절, 15절, 17절, 18.3절, 19.1절, 19.2절의 "바이트", 19.3절의 9. `hbs_run_store.md`의 13절의 13행과 14.1절의 셋째 항목. `hbs_cli.md` 6.1절의 8. 모두 이 판의 바이트를 말하고 지난 판의 것은 지난 판의 것으로 적는다.

## 23. 받은 `device.event`의 항목 글 (꾸러미 S2-RF-N)
S3-N4l 작은 계약 변경: ReceivedEvent.unknown_fields는 이름만이 아니라 UnknownMember { path, raw }를 받은 차례로 준다. raw는 값 앞뒤 공백만 뺀 JSON 원문이며 중첩 객체, 안쪽 공백, 이스케이프를 바꾸지 않는다. ReceivedItem.unknown_fields와 Event::decode의 이름 표는 그대로다. 호스트가 StreamBatch에 넘기고 기록의 StreamEvent.unknown_fields까지 보존하므로 14.1절의 한계 3을 닫았다. 새 전송 키나 묶음 B 기준 바이트 변경은 없다. identity_from_wire는 보고된 신원을 받은 차례의 문자열 쌍으로만 읽고 문자열 아닌 값·겹친 키는 오류로 돌린다. 신원 이름에서 식별 뜻을 추측하지 않는다.

단계 전체 검토의 arch-1과 계약의 문제 14를 주도 세션이 판정했다(`S2-R` 결정: 원문 항목을 나누는 표면을 `hbs_wire`가 주고, `hbs_cli`의 받기는 전송 필드 이름을 글로 쓰지 않는다).

- **왜.** `hbs_cli.md` 21.3절의 4는 알아듣지 못한 항목을 "그 항목의 JSON 글 그대로" 넘기고, 5는 항목 밖에 모르는 멤버가 있는 메시지의 어느 것도 믿지 않는다. 계약 29b는 항목을 타입 있는 꼴로만 주었다. 그래서 `hbs_cli`의 받기가 전송 필드 이름 `items`를 글로 쓰고, 받은 `params`의 그 배열을 손으로 나누고, 모르는 멤버가 항목의 것인지를 경로의 머리(`items.`)로 갈랐다(`hbs_cli.md` 21.9절의 2. 설계 11장 규칙 5와 어긋났다).
- **표면.** `event_from_wire(params)`(호스트 쪽)는 `Event`의 `Body::decode`와 같은 규칙, 같은 오류로 읽는다(5절, 17.1절). 그 밖에 항목마다 세 가지를 준다(`ReceivedItem`): 그 항목(`item`), 받은 메시지에 선 그대로의 글(`text`), 그 항목 안의 모르는 멤버(`unknown_fields`)다. `text`는 원소 앞뒤의 공백만 빼고 안의 공백과 이스케이프는 받은 그대로다(`\u0041`은 `A`가 아니다). 모르는 멤버는 `params`에서의 경로(`items.0.data.text.lang`)로, 받은 차례로 적는다. 어느 항목 안에도 없는 모르는 멤버는 `ReceivedEvent::unknown_fields`다(`dropped`).
- **어느 쪽의 모르는 멤버인가.** 읽기가 그 멤버를 찾은 자리로 정한다. 경로의 글로 정하지 않는다. `items` 곁에 `items.1.note`라는 이름의 멤버가 있으면 그것은 메시지의 것이다. 경로만으로는 둘째 항목의 `note`와 같은 글이다. 항목과 메시지의 모르는 멤버를 합치면 `Event::decode`가 이름 짓는 것과 같다.
- **바뀌지 않은 것.** `Event::decode`의 답은 그대로다: 두 읽기는 한 함수(`src/bodies.rs`의 `read_event`)를 쓰고, `Event::decode`는 항목의 모르는 멤버를 다시 본문의 것으로 받는다. 시뮬레이터 쪽 쓰기, 묶음 B의 바이트, 기준 대화록과 기록도 그대로다. 새 전송 키는 없다.
- **하지 않는 일.** 항목을 읽기의 선언에 대 보지 않는다(`data_from_wire`, 4절). 원문 항목과 모르는 멤버를 무엇으로 삼는지는 계약 29f(`hbs_cli.md` 21.3절)가 정한다.
- **시험**(`tests/received_events/`, 잡는 변이를 이름 붙인다):
  - `each_item_comes_with_its_text_as_it_stands_in_the_message`: 원소 앞뒤의 공백과 줄바꿈, 쉼표·괄호·따옴표·이스케이프가 든 값. 글은 원소와 바이트로 같고 받은 이스케이프를 지킨다. 항목, 구독, 순번, 워터마크는 `Event`의 읽기와 같다. 잡는 변이: 문자열이나 겹친 값을 자르는 나누기, 남긴 공백, 다시 쓴 글, 다른 차례나 다른 항목의 글.
  - `an_unknown_member_is_an_item_s_or_the_message_s_by_where_it_stands`: 묶음 B `variants.lines`의 34줄(항목의 `items.0.quality`)과 35줄(항목의 `items.0.data.text.lang`, 메시지의 `dropped`), 그리고 `items` 곁의 `items.1.note`. 잡는 변이: 경로의 머리로 가름(메시지의 `items.1.note`가 둘째 항목의 것이 되어 워터마크를 믿는다), 다른 항목에 준 모르는 멤버.
  - `what_does_not_read_as_an_event_does_not_read_here`: 항목 33개, 시계 없는 워터마크, 객체가 아닌 항목, 항목 안의 같은 키, 없는 `seq`, 객체가 아닌 글. `Event::decode`와 같은 오류다. 32개는 읽는다. 잡는 변이: 본문의 읽기가 거절하는 것을 받거나 다른 까닭으로 거절함.
  - `every_event_of_the_references_reads_as_its_body_with_its_items_texts`: 2단계 기준 대화록과 묶음 B `variants.lines`의 모든 `device.event`가 `Event`의 읽기와 같은 값이고, 항목 글을 쉼표로 이으면 그 메시지의 `items` 배열이며, 모르는 멤버를 합치면 `Event::decode`의 것이다.
  - `hbs_cli`의 `src/intake.rs` 단위 시험이 `stream_faults_raw.lines`의 원문 항목과 35줄의 워터마크로 그 쓰임을 본다(`hbs_cli.md` 21.9절의 2).

## 24. 장비 쪽 묶음 C (계약 33b, S3-C2a a2)

근거: ADR 0032 I·N, N 계획 4절 계약 33과 OD-24·52·67·69, 부록 2 1.1절, S3-C 판정 26절. 묶음 A·B에 메서드와 선택 멤버를 더한다. `PROTOCOL = 1`과 기준 판 줄, 기존 멤버의 바이트는 그대로다. S3-N4w가 이 절의 모든 `Body`와 선택 멤버의 코덱을 구현했다(27절).

### 24.1 메서드와 몸

`device::Method::ALL`의 앞 13개는 A·B 그대로이고 다음 다섯이 이 차례로 뒤에 붙는다. 아래 멤버 차례가 쓰는 차례다. `?`는 없을 때 생략한다. 문자열은 JSON 문자열, 수는 음수가 아닌 정수다. 모르는 멤버, 중복 키, 모르는 닫힌 철자는 5절대로 읽는다.

| 메서드 | 방향 | 종류 | 송신 칸 | params → result | 소비자 |
|---|---|---|---|---|---|
| `device.cancel` | 호스트 → 어댑터 | 알림 | Flow | `Cancel {call}`; 답 없음 | 안전 사다리, 적합성 취소 벡터 |
| `device.kick` | 호스트 → 어댑터 | 알림 | Kick | `Kick {device}`; 답 없음 | 무장 세션의 watchdog, 선언한 타입의 적합성 |
| `device.health` | 호스트 → 어댑터 | 요청 | Normal | `Health {device}` → `HealthDone {status, detail?}` | 무장 전 건강 점검, 선언한 타입의 적합성 |
| `tunnel.write` | 어댑터 → 호스트 | 알림 | Normal | `TunnelWrite {tunnel, bytes}`; 답 없음 | 적합성에서 드라이버가 쓴 바이트를 가짜 장비에 전달 |
| `tunnel.read` | 호스트 → 어댑터 | 알림 | Normal | `TunnelRead {tunnel, bytes}`; 답 없음 | 적합성에서 가짜 장비의 바이트를 드라이버에 전달 |

- 보내는 차례는 Urgent → Kick → Flow → Normal이다. Kick은 `MessageClass::Kick`이며 긴급 칸을 쓰지 않는다. `cancel`은 `credit`과 같은 칸이다. 터널 양방향은 손실 허용이 아니다. 묶음 B의 `log`만 Lossy인 표는 그대로다. 받는 분류는 세션이 정한다. 기존 시뮬레이션 실행의 수신 분류를 적합성 분류로 바꾸지 않는다.
- `call`은 취소할 `device.invoke`의 호출 글이다. 취소 알림의 성공 답이나 취소 완료 판정은 없다. 결과는 원래 호출의 답이 말한다. kick과 health가 무장에 미치는 뜻은 32a·34r가 정한다.
- `HealthStatus::ALL`은 `Healthy`=`healthy`, `Unhealthy`=`unhealthy`, `Unknown`=`unknown`이다. 앞의 둘은 어댑터의 건강 보고이고, 셋째는 어댑터가 상태를 모른다는 보고다. 이 판이 모르는 철자는 `Known::Unrecognized`로 그대로 지닌다. `healthy`를 확인되지 않은 다른 값의 대신으로 쓰지 않는다. 이 표 자체는 무장 승인이 아니다.
- 터널 주소는 `TunnelAddress`다. 문법은 `tunnel:` 다음 ASCII 영문·숫자·`_`·`-` 1~64자, 대소문자 구분이다. 64자는 적합성 실행기의 유한한 세션 식별자에 충분한 코드 상한이며 주소를 파일이나 포트로 해석하지 않는다. 벤치 주소의 대체 길이 아니다. `bytes`는 `Vec<u8>`이고 바이트마다 두 자리 소문자 hex를 붙인 JSON 문자열이다. 빈 바이트는 빈 글이고, 홀수 자리나 소문자 hex 이외의 글은 `WrongType { field: "bytes" }`다. 프레이밍은 터널 수신자가 처리하며 한 알림은 한 바이트 덩어리다. 주소·바이트 한도 위에도 RPC의 `MAX_LINE_BYTES`가 적용된다.

### 24.2 기존 답의 선택 멤버

| 몸 | 기존 멤버 뒤에 붙는 멤버 | Rust 표면과 뜻 | 소비자 |
|---|---|---|---|
| `Initialized` | `eof_deadline_ms?`, `latency_bound_ms?` | 각각 `Option<u64>` 밀리초. EOF부터 프로세스 끝까지의 선언 상한, 저장 안전 계획의 실행을 시작하기까지의 선언 지연 상한 | 사다리 최악 시간, 적합성의 기한 확인 |
| `DeviceOpened` | `received?` | 실제 식별 과정에서 읽은 바이트 덩어리의 순서 있는 배열. 각 덩어리는 소문자 hex이며, 읽기가 없으면 멤버를 생략한다 | 관문 뒤 탐침 |
| `DeviceOpened` | `control_lines?` | `Option<ControlLines>`; 객체 차례 `cts`, `dsr`, `ring`, `carrier`, 각각 bool | 관문 뒤 COM 탐침 |
| `SafeChannel` | `reason?` | `Option<SafeReason>`; 객체 차례 `kind`, `detail?` | 채널 끝 상태 기록, EOF 안전화 일지 |

- 선언 기한이 없으면 알 수 없음이다. 0이나 제품 런타임 상수로 채우지 않는다. 0도 받은 선언값 그대로이며 받아들일 수 있는 기한인지 판단하는 곳은 32a·34c다. 기한은 시간이 찍힌 측정값이 아니다.
- `control_lines`는 열기 결과에 둔다. 열기에서 관측한 시리얼 입력선 네 비트다. DTR/RTS의 요청값을 읽은 값이라고 만들지 않는다. 읽지 못했거나 그 전송이 제공하지 않으면 멤버를 생략한다. 필드 네 개 가운데 하나라도 빠지면 `Missing`이다. 드라이버가 제어선 읽기 실패 때문에 열기를 거부하면 기존 오류 답으로 이유를 보인다. 열기 결과의 실제 장비 관측은 자동 시험으로 검증되지 않는다.
- `commanded`는 안전 동작 바이트를 전부 전송했는지 나타낸다. 전송 뒤 응답 기한·불일치·OPC 실패는 `commanded = true`와 선택 `reason`에 보존한다. 전송 전 실패나 부분 전송은 false다. 이유가 없는 옛 답도 그대로 받는다. `detail`은 원문이며 빈 detail은 생략한다. 장비의 도달 여부는 확인 읽기가 정한다.
- `SafeReasonKind`는 RPC의 `ErrorKind`와 별도다. RPC 오류 코드는 늘리지 않는다. 철자 표와 세계 답을 옮길 표는 다음과 같다. S3-F1이 `hbs_sim.md` 29.2절과 본문에 적용한다. EOF 일지, `device.safe`의 이유, 취소로 끝난 호출의 이유가 이 철자를 쓴다.

| SafeReasonKind | 철자 | 뜻 / 쌍둥이 답의 대응 |
|---|---|---|
| Unsupported | `unsupported` | 선언·구현에 없는 동작 / `TwinReply::Unsupported` |
| Rejected | `rejected` | 인자가 선언에 맞지 않아 지령하지 않음 / `TwinReply::Rejected` |
| DeviceRejected | `device_rejected` | 장비가 거부 / `OutsideRating`, 결함 계획의 `Refused` (각 detail 유지) |
| Io | `io` | 전송 계층이 지령하지 못한 이유. 순수 세계 오류를 여기에 넣지 않음 |
| WorldError | `world_error` | 순수 세계가 호출을 거절한 `SimError`; 구체적인 원문은 detail |

`Done`은 commanded이고 reason이 없다. 모르는 이유 철자는 `Known::Unrecognized`로 남는다. 아직 이 판이 모르는 쌍둥이 답은 성공으로 바꾸지 않고 그 Debug 원문을 가진 `world_error`로 보인다. 뜻을 추측해 기존 답으로 바꾸지 않는다.

### 24.3 계약 경계와 시험

- S3-N4w는 새 선택 멤버와 `Cancel`, `Kick`, `Health`, `HealthDone`, `TunnelWrite`, `TunnelRead`를 쓰고 읽는다. 멤버가 없는 기존 몸은 `None`으로 읽고 기존 바이트로 쓴다.
- `tests/bundle_c/`는 다섯 메서드의 칸·방향·종류, 두 닫힌 표, 터널 주소 경계, 모든 새 몸과 선택 멤버를 손 바이트와 대조한다. 1·2단계 대화록·변형 줄·생성 왕복 시험을 계속 돌린다. `tests/pin/`, `tests/bundle_b/`의 동결 집합은 각각 A 0..8, B 8..13으로 한정했다. 새 멤버를 옛 부재 목록에서 뺐고 기존 철자와 바이트 기대는 바꾸지 않았다.
- a2의 W-3 맞춤은 시뮬레이터와 CLI의 C 호출 부재를 명시했다. S3-N4w는 `WireError`의 단계 오류를 없애면서 `hbs_cli/src/text.rs`, `why.rs`, `hbs_simhost/src/text.rs`의 해당 갈래와 그 글 시험을 함께 지웠다. 프로세스의 C 요청 처리는 S3-F1·S3-N4l 이후의 몫이다.
- 시뮬레이터의 kick·health 본문은 S3-F1의 30.3절에서 쌍둥이의 watchdog 선언에 대어 만든다. kick마다 stderr를 쌓지 않는다. 건강 판단과 주기는 32a·32b가 정하며 이 행이 먼저 구현하지 않는다.
- 추가 접점 맞춤: 메서드 표만 넓히면 `hbs_cli/src/intake.rs`의 일반 방향·칸 조건이 터널도 Normal로 받아 기존 분류 시험이 실패한다. S3-X 범위와 판정 24절의 5로 이 연결이 `DeviceEvent`만 받는 경계를 명시했다(`hbs_cli.md` 21.3절). 터널을 아직 지원하지 않는 연결은 이전과 같이 Lossy이고, 시험의 기존 기대와 기준 바이트는 그대로다. 적합성 분류는 32b가 따로 만든다.
- 값이 있는 COM 제어선 보고와 선언이 없는 kick·health의 검증 범위는 묶음 C 동결 기록(14.2절)에 있다. 4단계 장비 탐색은 30절, 벤치 제어는 29절에 있다.

## 25. 엔진 제어 프로토콜 (계약 33c, S3-C2a a2)

`hbs_wire::control`은 부모 stdio로 `hbs.exe engine`에 닿는 제어 표면이다. 장비 프로토콜과 독립인 `CONTROL_PROTOCOL = 1`을 악수로 맞춘다. JSON-RPC 봉투는 RPC의 것이고 몸은 이 모듈의 `Body`다. 근거는 설계 7장 제어 통로, ADR 0032 I·J, N OD-48~51, 부록 2 1.1절이다. S3-N4w가 이 절의 모든 몸 코덱을 구현했다.

### 25.1 메서드 표

3단계에 동결한 메서드는 아래 차례다. 4단계 추가분은 29절 표의 차례로 뒤에 온다. C→E는 클라이언트에서 엔진, E→C는 반대다. 멤버는 표에 적힌 순서로 쓰며 `?`는 생략 가능한 멤버다. 3단계의 대상은 `simulated`다. 4단계에서는 능력을 협상한 뒤 `bench`도 쓴다. 읽는 쪽은 모르는 대상 철자를 원문으로 지니고 악수·시작에서 거부한다. 묵시적으로 시뮬레이션을 고르지 않는다.

| 메서드 | 방향·종류·칸 | params | result / 소비자 |
|---|---|---|---|
| `engine.initialize` | C→E 요청 Normal | `Initialize {protocol, client:{name,version}}` | `Initialized {protocol, engine:{name,version}, targets:[target...]}`. 엔진 클라이언트의 능력 확인; Job 확인 없음 |
| `run.start` | C→E 요청 Normal | `Start {tests:[{path,sha256}...], profile_chain:[{path,sha256}...], input_sha256, target, selection:{tests:[text...],tags:[text...]}, output_parent}` | `StartReply`, 25.2절. 실행 패널의 시뮬레이션 실행 |
| `run.stop` | C→E 요청 Urgent | `Stop {run}` | `StopRequested {status:"requested"}`. 실행 패널 정지 |
| `engine.heartbeat` | C→E 알림 Flow | `Heartbeat {}` | 답 없음. 부모 생존 확인 |
| `run.progress` | E→C 알림 Normal | `Progress {target,run,frames:[frame...]}` | 답 없음. 실행 중 위치 |
| `run.credit` | C→E 알림 Flow | `Credit {run}` | 답 없음. 진행 하나를 가져간 클라이언트가 credit 하나 반환 |
| `run.finished` | E→C 알림 Normal | `Finished {target,run,exit_code,complete,directory}` | 답 없음. 실행마다 하나, credit 밖. 이후 기록 읽기 |
| `engine.shutdown` | C→E 요청 Normal | `Shutdown {}` | `ShutdownAccepted {}`. 한가한 엔진 끝내기 |

- `tests`는 저장된 테스트 입력 파일의 순서, `profile_chain`은 선택한 잎 프로필부터 `extends`를 따라 부모로 가는 순서다. `sha256`과 `input_sha256`은 접두 없는 소문자 hex 64자다. 빈 tests나 profile_chain은 형식 오류다. `selection`의 두 목록은 모두 있고 비어도 된다. 뜻은 CLI `--test`·`--tag`와 같다. 파일 내용과 이미지 대체는 싣지 않는다. `output_parent`는 실행 폴더를 만들 부모다. 파일당 기대 다이제스트와 전체 실행 입력 다이제스트를 엔진이 읽은 바이트에 대어 확인한다(HB-20).
- `frame`의 멤버 순서는 `kind`, `title`, `step`, `iteration`이다. kind는 `test`, `group`, `step`; 모르는 것은 `Known`의 원문이다. step은 기존 기록의 `StepRef` 꼴(입력 다이제스트, 물리 줄, 범위 경로) 그대로다. iteration은 바깥부터 안쪽으로의 1부터 시작하는 `u32` 회차 목록이며 반복 밖에서는 `[]`다. 프레임은 테스트 → 그룹 → step 순서의 현재 스택이고 빈 스택도 보낸다. 위치 낱말은 `실행 중`. 판정, 측정값, 계획 재생 위치는 이 메시지에 없다.
- `complete`는 기록이 온전하다는 값이고 통과가 아니다. `exit_code`는 엔진 종료 코드, directory는 시작 때 만든 같은 폴더다. 시작·진행·끝남의 target은 생략되지 않아 시뮬레이션 라벨이 유지된다. 실행 결과는 끝난 뒤 기록에서 읽는다.
- Stop의 requested는 접수이고 끝남이 아니다. Stop은 현재 run을 명시한다. 다른 run이나 없는 run의 요청은 오류이며 다른 실행을 멈추지 않는다. Shutdown은 한가할 때만 받는다. 실행 중이면 busy이고 정지나 kill의 대신이 아니다. 벤치의 안전·무장·세션 요청은 29절을 따른다.

#### 25.1.1 FX-START: 파일마다의 실행 다이제스트, 이미지 대체, 실제 속도 (판정 96 물결 3, FR-GAP-10 (2), FR-GAP-14, FR-FNB-27)

`Start`(디버그 시작의 안쪽 `start`도)가 세 멤버를 더 가진다. 앞 판의 시작 줄은 바이트 그대로 같은 값으로 읽히고, 새 멤버를 쓰지 않는 시작은 앞 판과 같은 바이트를 쓴다. 멤버 차례는 `tests`, `profile_chain`, `input_sha256` 또는 `test_inputs`, `target`, `bench_session?`, `selection`, `output_parent`, `monitor?`, `images?`, `real_time?`이다.

| 멤버 | 꼴 | 뜻 |
|---|---|---|
| `input_sha256` 또는 `test_inputs` | 접두 없는 소문자 hex 64자, 또는 그 글자의 배열 | 둘 중 하나만 있다. `input_sha256`은 실행 전체의 실행 입력 다이제스트(앞 판 그대로)다. `test_inputs`는 테스트 파일이 둘 이상일 때만 쓰며 `tests`와 같은 차례로 파일마다 하나, 그 파일 하나를 같은 프로필 사슬로 실행했을 때의 실행 입력 다이제스트(설계 A12)다. 둘 다 없으면 앞 판처럼 `input_sha256`이 빠진 것(`Missing`)이고, 둘 다 있거나 개수가 `tests`와 다르거나 빈 배열이면 형식 오류다 |
| `images?` | `[{name, path}...]`, 비지 않는다 | CLI `--image <name>=<path>`와 같은 뜻: 프로필이 선언한 이미지 `name`을 이 파일로 대신한다. 엔진이 시작 때 파일을 해시해 기록 머리 `images`에 둔다. 프로필의 `sha256` 고정이 다르면 사전 점검 거절 `image-digest-mismatch`이다. 이름의 꼴과 빈 경로는 엔진이 `usage`로 거부한다. 파일 내용은 싣지 않는다 |
| `real_time?` | bool | 시뮬레이션 시작에만 있다(`monitor`와 같다). `true`면 가상 시간이 벽시계보다 앞서지 않는다(FR-GAP-14). 일시 정지 동안 따라잡지 않는다. 기록의 바이트는 같다: 엔진의 기다림마다 가상 시계와 같은 `sim.advance` 하나를 벽시계가 그만큼 간 뒤에 보내고(`hbs_cli.md`의 「엔진 제어의 시작」), 머리에 적지 않고 줄을 더하지 않는다. 같게 할 수 없는 실행, 곧 시뮬레이션에서 도는 코드 명령을 부르는 실행(그 프로세스의 한도가 실제 시간이다)은 실행 폴더 전에 `usage`로 거부한다. 벤치 시작에 있으면 형식 오류다. 벤치 실행은 실제 시간이다 |

- 엔진은 `test_inputs`의 파일마다 그 파일의 실행 입력 다이제스트를 계산해 대어 보고, 처음 다른 파일에서 `digest_mismatch`(`path` 없음, 기대와 실제)로 실행 폴더 전에 거부한다. 기록 머리의 `input_digest`는 앞 판처럼 실행 전체의 것이다. 실행 입력 다이제스트의 규칙은 바뀌지 않는다.
- 가림은 25.4절에 `images[].path`(디버그 시작 안쪽은 `start.images[].path`)를 더한다. 이름과 다이제스트는 가리지 않는다.
- 손 기준: `fixtures/s9/start/start.lines`(`hbs-lines 1 control`, 시작 다섯 줄: 두 파일의 `test_inputs`와 태그, 이미지 둘, 모니터와 실제 속도, 벤치 세션과 이미지, 두 파일의 `input_sha256`과 `real_time:false`)와 `fixtures/s9/start/start.transcript`(`hbs-transcript 1 control`: initialize, 두 파일·`test_inputs`·이미지·실제 속도의 `run.start`, started, finished, shutdown). 앞 대화록의 바이트는 그대로다. 시험은 `tests/control/start.rs`다.
- 전송 필드 정책에 `test_inputs`, `real_time`을 등록했다(`tools/policy/wire-fields.txt`). `images`, `name`, `path`는 흔한 키다.

#### 25.1.2 FX-ASK2 · 사람의 물음과 답 (ADR 0043, GEN-R-21, 묶음 C의 더하기)

엔진 모드의 실행이 사람의 줄(`ask`, `operator`, `hbs_engine.md` 17.8.1절)에 닿으면 엔진이 클라이언트의 사람에게 묻고, 그 사람의 답을 받는다. 메서드 셋을 더한다. 앞의 메서드의 멤버, 토큰 규칙(`run.debug_changed`의 토큰을 포함해)과 앞 대화록의 바이트는 그대로다. 시작에 멤버를 더하지 않는다: 엔진 모드의 클라이언트는 사람에게 물을 통로이고, 명령줄 `hbs run`과 무인 허가 실행만 통로가 없다(`hbs_cli.md` 7.9).

| 메서드 | 방향·종류·칸 | params 멤버 차례 | 답 |
|---|---|---|---|
| `run.person_asked` | E→C 알림 Normal | `run, token, line, step, text, limit_ms, at_ns, clock, until_ns` | 없음 |
| `run.person_answer` | C→E 요청 Normal | `run, token, answer` | `StopRequested {status:"requested"}`(접수), 또는 오류 답 |
| `run.person_ended` | E→C 알림 Normal | `run, token, answer?`(`answer`는 FX-ASK3, 아래 25.1.2.1) | 없음 |

- **물음(`run.person_asked`).** `token`은 그 실행의 물음마다 1부터 하나씩 는다(디버그 토큰과 따로 센다). `line`은 `ask`나 `operator`이고 모르는 철자는 원문으로 지닌다(그 줄에는 답할 수 없다). `step`은 기록의 `StepRef` 꼴, `text`는 풀린 질문·지시(비지 않는다), `limit_ms`는 한계의 길이(엔진 상수 `PAUSE_LIMIT_MS`, DUT 프로필이 줄이기만 한다), `at_ns`·`clock`은 물은 순간의 엔진 시각과 그 시계, `until_ns`는 그 시계로 기다림이 끝나는 순간(`at_ns`보다 앞서지 않는다)이다. 남은 길이는 `until_ns - at_ns`이고 클라이언트가 그 길이를 실제 시간으로 잰다. 시뮬레이션에서는 사람이 답하는 동안 가상 시간이 흐르지 않으므로 `until_ns`에 가상 시계로 닿지 않는다. 일시 정지 뒤 다시 물으면 같은 줄이 새 토큰으로 오고, `until_ns`는 처음 물은 것의 그대로다. 시뮬레이션에서는 묻는 동안과 멈춘 동안 가상 시계가 서 있어 다시 물은 `at_ns`도 처음 물은 순간이다: 남은 길이가 다시 한계 전체이고, 클라이언트는 다시 물을 때마다 한계를 처음부터 잰다(FX-ASK3 C1, 엔진이 실제 시간을 모르므로 받은 동작이다). 시계가 실제인 실행에서는 `at_ns`가 다시 물은 순간이라 남은 길이만 잰다. 남은 길이는 한계보다 길지 않다(`until_ns - at_ns ≤ limit_ms`, FX-ASK3 F3): 읽기와 쓰기가 그렇지 않은 물음과 ns로 셀 수 없는 `limit_ms`를 거부한다.
- **답(`run.person_answer`).** `answer`는 기록의 철자(`yes`, `no`, `confirmed`, `timeout`, `none`)다. 엔진은 지금 열린 물음의 토큰이고 그 줄에 맞는 답만 받는다: `ask`는 `yes`·`no`, `operator`는 `confirmed`, 둘 다 `timeout`(클라이언트가 한계를 잰 끝). `none`은 통로가 없을 때 엔진 스스로의 답이라 클라이언트의 답이 아니다. 접수 답은 실행 일꾼이 그 답을 엔진에 주고 엔진이 그 줄을 그 답으로 적은 뒤에 온다. 거부는 오류 답이고 `data.detail`이 까닭이다: 열린 물음이 아님(이미 끝났거나 다른 토큰, 실행이 끝난 뒤 온 답도) `invalid_request`/`no_person_asking`, 줄에 맞지 않는 답 `invalid_request`/`answer_unfit`, 엔진이 받지 않은 답(시계가 실제인 실행의 한계 전 `timeout` 같은 것, 엔진은 그대로이고 실행은 계속된다) `invalid_request`/`person_answer_refused`, 앞 답이 아직 걸림 `busy`/`person_answer_pending`, 모르는 철자 `unsupported`(원문), 실행이 끝날 때 아직 엔진에 주지 않고 걸려 있던 답 `invalid_request`/`person_run_ended`, 시계가 실제인 실행에서 한계에 닿은 뒤 엔진에 닿은 답 `invalid_request`/`person_answer_late`(FX-ASK3 C2, 엔진은 그 답을 받지 않고 그 줄을 `timeout`으로 적는다). 엔진 오류는 `outcome_unknown`/`engine_error`이고 그 실행은 엔진 오류로 끝난다.
- **끝(`run.person_ended`).** 엔진이 그 물음을 더는 묻지 않는다: 답을 받았다, 시계가 실제인 실행(벤치)에서 기다림이 한계에 닿았다, 정지·일시 정지·포트 상실·안전화가 거두었다, 실행이 끝났다. 무엇이었는지는 기록이 말한다. 엔진 스스로 그 줄에 답을 준 끝은 그 답을 `answer`로 싣는다(25.1.2.1). 물음마다 하나이고 다음 물음 전, `run.finished` 전에 온다. 보내기 전에 끝난 물음은 보내지 않는다(물음도 끝도). 받는 쪽은 열린 물음이 있는데 온 물음, 열린 물음이 아닌 끝, 지난 토큰보다 크지 않은 토큰, 열린 물음이 남은 `run.finished`를 원문을 가진 프로토콜 끝으로 다룬다(`hbs_engine_client.md`).
- **가림.** 세 메서드의 `run`을 가린다(25.4절의 "run"). 질문 글과 다이제스트는 가리지 않는다.
- **Rust.** `control::{PersonAsked, PersonAnswer, PersonEnded, PersonLine, PersonReply(= hbs_record::OperatorAnswer)}`, `Method::{PersonAsked, PersonAnswer, PersonEnded}`. 몸의 읽기와 쓰기는 빈 글과 `until_ns < at_ns`를 거부하고, 아는 철자를 모르는 것으로 지닌 값은 쓰지 않는다.
- **손 기준.** [`fixtures/s9/operator/person.transcript`](../../fixtures/s9/operator/person.transcript)(`hbs-transcript 1 control`): `fixtures/s9/operator/project/tests/answered.hbt`의 시뮬레이션 실행(initialize, start, started), 물음 넷과 답(`yes`, `confirmed`, `no`, 클라이언트의 `timeout`)과 접수 답과 끝, finished, shutdown. 테스트 파일·프로필·실행 입력의 다이제스트는 자리 표시다(엔진 쪽 시험이 실제 다이제스트를 자리 표시로 바꿔 견준다).
- **정책.** `tools/policy/wire-fields.txt`에 `run.person_asked`, `run.person_answer`, `run.person_ended`, `limit_ms`를 더했다. `at_ns`, `until_ns`는 이미 있고 `answer`는 `wire-keys.txt`에 있다(8.6절). `run`, `token`, `line`, `step`, `text`, `clock`은 흔한 키다.
- **시험.** `tests/control/person.rs`(손 바이트의 읽기와 쓰기, 방향·종류·칸과 가림, 거부하는 꼴과 모르는 철자). 엔진 쪽 `hbs_cli` `tests/fx_ask2`(실제 `hbs.exe engine`과 `hbs-sim.exe`), 클라이언트 쪽 `hbs_engine_client` `tests/person`, 모델 쪽 `hbs_runs` `tests/runs/person.rs`, 앱 쪽 `hbstudio` `tests/fx_ask2`가 같은 대화록을 쓴다.

##### 25.1.2.1 FX-ASK3 · 엔진 스스로의 끝과 늦은 답 (FX-ASK2 검토의 F1, F3, F4, C1, C2)

- **끝의 답(`run.person_ended`의 `answer?`).** 엔진 스스로 그 줄에 준 답, 기록의 철자다. 지금은 `timeout`뿐이다: 시계가 실제인 실행에서 기다림이 한계에 닿았거나, 한계에 닿은 뒤 클라이언트의 답이 왔다(그 답은 `person_answer_late`로 거부된다). 클라이언트의 답을 받은 끝(그 접수 답이 갔다)과 정지·일시 정지·포트 상실·안전화·실행의 끝이 거둔 끝에는 없다. 없으면 바이트에 멤버가 없다: 앞 판의 끝(`person.transcript`)은 바이트 그대로다. 모르는 철자는 원문으로 지닌다. 엔진 쪽은 실행 다리가 연 물음 동안 기록이 받은 그 줄의 사람의 줄(`ask`·`operator`)로 안다(`hbs_cli.md`의 「엔진 제어의 사람의 줄」).
- **거부의 까닭 표(`PersonRefusal`).** 위 25.1.2절의 `data.detail` 철자를 닫힌 표로 둔다. 철자, 오류 종류, 물음이 끝났다는 뜻인지:

  | 철자 | 종류 | 물음이 끝남 |
  |---|---|---|
  | `no_person_asking` | `invalid_request` | 예 |
  | `answer_unfit` | `invalid_request` | 아니오 |
  | `person_answer_refused` | `invalid_request` | 아니오 |
  | `person_answer_pending` | `busy` | 아니오 |
  | `person_run_ended` | `invalid_request` | 예 |
  | `person_answer_late` | `invalid_request` | 예 |
  | `engine_error` | `outcome_unknown` | 아니오 |

  "물음이 끝남"은 답이 닿기 전에 그 물음이 끝났다는 것이다(그 끝은 엔진이 `run.person_ended`나 `run.finished`로 말한다). 답의 실패가 아니라서 클라이언트는 그것을 오류로 보이지 않는다(`hbs_engine_client.md`, `hbs_runs.md`의 FX-ASK3).
- **남은 길이와 한계.** 25.1.2절의 「물음」대로 `until_ns - at_ns ≤ limit_ms`(ns로 셈)이고, 읽기와 쓰기가 어긴 물음을 거부한다. 클라이언트에 잴 수 없는 길이를 주지 않는다.
- **Rust.** `control::PersonEnded::answer: Option<Known<PersonReply>>`, `control::PersonRefusal`(`ALL`, `as_str`, `parse`, `kind`, `asking_ended`).
- **손 기준.** [`fixtures/s9/operator/bench-person.transcript`](../../fixtures/s9/operator/bench-person.transcript)(`hbs-transcript 1 control`, 손으로 썼다): 벤치 실행(`bench_control`이 있는 initialize, `bench_session` 7의 시작)에서 엔진 시계(`engine`, 한계 2 s)로 묻는 물음 둘. 첫 물음은 엔진이 한계에서 스스로 끝내고(끝의 `answer` `timeout`) 그 뒤에 온 클라이언트의 `timeout`을 `no_person_asking`으로 거부한다. 둘째 물음(`operator`)은 한계 뒤에 온 `confirmed`를 `person_answer_late`로 거부하고 끝의 `answer`가 `timeout`이다. 그다음 finished, shutdown. `person.transcript`의 바이트는 그대로다.
- **시험.** `tests/control/person.rs`의 `the_bench_ends_and_refusals_read_and_write_the_hand_bytes`(손 바이트의 끝·답·거부, 끝의 모르는 답 철자, 모르는 것으로 지닌 아는 철자를 쓰지 않음), `the_refusals_of_an_answer_are_the_hand_table`(까닭 표), `an_asking_whose_wait_is_longer_than_its_limit_is_refused`(한계보다 긴 남은 길이와 ns로 셀 수 없는 한계를 양쪽에서 거부). 클라이언트 쪽 `hbs_engine_client` `tests/person`과 모델 쪽 `hbs_runs` `tests/runs/fx_ask3.rs`가 같은 대화록을 쓴다.

### 25.2 시작의 경계와 오류

| StartReply | result 멤버 순서 | 뜻 |
|---|---|---|
| Started | `status:"started", target, run, directory, started_utc` | 실행 폴더가 생겼다. 사전 점검 거절도 여기에 속하고 곧 종료 2의 finished가 온다 |
| NotStarted | `status:"not_started", target, kind, data, message, reason?` | 실행 폴더·입력 복사를 전혀 쓰지 않았다. message는 엔진이 쓴 한국어 글. reason은 같은 글의 영어와 한국어다(아래 「FR 수정 FX-CLI3」) |
| Unrecognized | 받은 status와 result 원문 | 이 판이 모르는 답. 성공이나 not_started로 바꾸지 않는다 |

`started_utc`는 기록 머리의 UTC 글과 같다. 세 번째 실행 결과 **결과 불명**은 이 표의 세 번째 wire 상태가 아니다. 시작 요청을 쓴 뒤 답 전에 제어를 잃으면 `hbs_engine_client`가 돌려줄 값이다. 실행이 이미 시작했을 수 있으므로 다시 보내지 않는다. 엔진을 다시 띄워 대신하지 않는다. 시작을 보내기 전 거부와도 가른다.

NotStarted의 `RefusalKind`와 타입 있는 `RefusalData`:

| kind | data 차례 | 뜻 |
|---|---|---|
| `digest_mismatch` | `path?`, `expected`, `actual` | 파일의 두 다이제스트. path가 없으면 전체 실행 입력 다이제스트의 차이 |
| `usage` | `detail` | 실행 요청의 사용법 오류 |
| `load` | `path?`, `detail` | 입력을 읽거나 적재하지 못함 |
| `busy` | `run` | 이미 진행 중인 실행 |

모르는 kind는 `RefusalData::Unrecognized {kind,data}`로 원문 객체를 지닌다. message와 detail을 해석해서 분기하지 않는다. 엔진의 사용자 글 표는 `hbs_cli.md` 계약 52 한 곳에서 정한다. 실제 쓰기의 실패로 폴더가 이미 생겼다면 not_started라고 답하지 않고 started와 실패 finished, 또는 전송 유실로 남는다.

제어 JSON-RPC 오류 객체는 `{code,message,data:{kind,detail?}}` 순서다. 장비 오류의 모양을 쓰되 별도 `control::ErrorKind` 표를 쓴다: `not_sent`=101, `outcome_unknown`=102, `io`=103, `unsupported`=104, `protocol_mismatch`=105, `invalid_request`=106, `busy`=107. 원문 code·message는 보존하고 의미는 data.kind다. 101~107은 장비의 1~6과 혼동을 피하는 독립 범위다. 모르는 kind는 원문으로 남고, 기존 장비 오류 표는 자라지 않는다. 이름은 철자이며 표시 문구가 아니다.

### 25.3 흐름·생존·끝

- 엔진은 제어 출력 때문에 실행 스레드를 막지 않는다. 진행은 실행마다 처음 credit 하나, 그 뒤 받은 credit 하나마다 최신 프레임 하나다. credit이 없으면 최신 스택 하나로 합친다. 앞 진행을 다 보았다고 가정하지 않는다. finished는 credit을 쓰지 않고 실행마다 한 번만 나간다. 출력 큐를 쓸 수 없으면 제어 유실로 처리한다. credit을 무한 합산하지 않고 한 칸만 둔다. 잘못된 run의 credit은 그 실행에 적용하지 않는다.
- 진행 credit은 `hbs_engine_client`가 진행 사건을 호출자에게 넘길 때 같은 future에서 반환한다(33d). 별도 스레드·타이머가 필요 없고 받지 않는 호출자에게 무한 대기열이 생기지 않는다. 이때 송신 실패도 엔진 끝 사건으로 보인다. G는 자체 credit을 쓰지 않는다.
- 심장박동 한도는 엔진 상수 3,000 ms, 클라이언트 주기는 500 ms로 정한다. 한도 안에 여섯 주기를 두어 한 주기 지연을 곧바로 유실로 보지 않는다. Windows 지터의 보장이나 실장비 안전 시간 검증이 아니다. 상수 자리는 각각 32a와 33d이며 설정이나 환경 변수로 바꾸지 않는다. 심장박동은 호출자가 보낸다. 클라이언트는 스레드나 타이머를 만들지 않는다.
- stdin EOF, 제어 쓰기 실패, 심장박동 한도 초과는 진행 중 실행의 중단과 안전 순서 뒤 엔진 종료다. 원인은 기록에서 구분한다. 한가할 때 EOF도 종료한다. 정상 shutdown 답 뒤 종료와 제어 유실은 구분한다. 클라이언트에 kill 메서드가 없다.

### 25.4 가림과 손 기준의 꼴

`control::MASKED_TRANSCRIPT_FIELDS`와 `mask_transcript_line`이 유일한 가림 표면이다. 기본 상대 경로는 `client.version`, `engine.version`, `run`, `started_utc`, `directory`, `tests[].path`, `profile_chain[].path`, `output_parent`, `images[].path`(FX-START, 25.1.1절), `data.path`, `data.run`, `bench.path`다. `*`인 JSON 문자열로 바꾼다. 나머지 바이트(공백·이스케이프·다이제스트·제목·오류 글 포함)는 그대로다.

악수 요청의 client.version, 악수 결과의 engine.version, 시작 요청의 파일 경로와 output_parent, started 답의 run·directory·started_utc, stop·credit·progress의 run, finished의 run·directory만 가린다. not_started의 data.path는 digest_mismatch와 load에만, data.run은 busy에만 가린다. 사전 점검과 연결 요청에서는 `bench.path`와 `profile_chain[].path`만 가린다. 디버그 시작의 안쪽 start에도 같은 가림을 적용한다. 디버그 제어와 관찰의 run, 수동 조작의 idle.output_parent·halted.run과 결과 directory, 팩 관리 요청의 folder·project·interpreter·revoke.interpreter와 결과 folder·grant.interpreter도 가린다. 팩 명령 인자·문서 안의 상대 경로는 그대로 대조한다. 모르는 메시지나 모르는 status/kind의 필드를 재귀로 가리지 않는다. 중복 키나 객체가 아닌 줄은 기존 JSON 오류로 거부한다. 모르는 멤버의 이름이 path나 run이어도 가림 대상이 아니다.

S3-C2f a4가 다음 손 기준을 쓴다. 이 행은 기준 파일을 만들지 않는다. UTF-8 LF, BOM 없음. 대화록 첫 줄은 `hbs-transcript 1 control`, 제어 변형은 `hbs-lines 1 control`, 장비 변형은 `hbs-lines 1 bundle C`다. `> ` 뒤는 클라이언트의 한 JSON-RPC 줄, `< ` 뒤는 엔진의 한 줄이며 끝에 LF 하나다. 가변 자리만 위 함수대로 `*`다. 대화록에 심장박동 줄을 적지 않는다. 재생 대본의 `! aside`가 심장박동을 받는다(S3-C 판정 26절, testkit 12절).

| 기준 | 교환과 확인 |
|---|---|
| `c_handshake` | initialize 요청·답, shutdown 요청·답, EOF |
| `c_s1_boot` | initialize, 저장 파일과 사슬의 start, started, 첫 테스트의 진행, finished, credit, shutdown. 단계·target·입력 다이제스트가 기록과 일치 |
| `c_digest` | initialize, 다른 파일 다이제스트의 start, digest_mismatch not_started(경로·두 값), shutdown. 실행 폴더 없음 |
| `c_refused` | initialize, start, started, 정적 검사 거절 기록을 가진 finished(종료 2), shutdown |
| `c_stop` | initialize, start, started, 첫 테스트의 진행·credit, stop·requested, 중단 뒤 finished, shutdown |
| `held_sim.script` | `a_sim_lost`의 current 요청까지 같은 장비 교환, 답 없이 `! hold`. 장비 상대에는 제어 heartbeat가 오지 않음 |
| `c_engine_lost.script` | started와 첫 테스트 진행 뒤 제어 EOF. 엔진 끝과 실행 기록의 불완전성을 보임 |
| `c_outcome_unknown.script` | start를 받은 뒤 답 없이 종료. 시작을 두 번 보내지 않았고 결과 불명임을 확인 |
| `c_heartbeat.script` | initialize·start·started·진행, stop·requested·finished, shutdown의 재생 세션. 머리의 `! aside`는 heartbeat 접두만 소비하고 일지에 남김(판정 26절) |

진행의 특정 중간 스택 수를 판정하지 않는다(합쳐질 수 있음). `c_safe`는 없다. 바이트 상한은 `hbs_rpc::MAX_LINE_BYTES` 하나이며 이 크레이트에 별도 줄 한도를 만들지 않는다.

#### 25.4.1 손 기준의 결정적인 교환 (S3-C2f a4의 작은 계약 보완)

진행을 합치는 규칙만으로는 손 대화록의 진행 위치를 하나로 정할 수 없었다. 판정 24절의 5에 따라 다음 경계와 입력을 문서·손 기준에 함께 고정한다. 메시지 필드와 일반 credit 규칙은 바꾸지 않는다.

- 실행의 첫 테스트를 열 때 테스트 프레임 하나를 첫 진행으로 발행한다. 그 첫 진행은 초기 credit 하나를 소비하고 출력에 넣은 뒤에는 최신 스택으로 바꾸지 않는다. 그 뒤 credit이 없을 때만 최신 스택 하나를 합친다. 사전 점검/정적 검사에서 거절되어 테스트를 열지 않으면 진행이 없다. 첫 프레임은 해당 `enter(test)` 기록의 title·StepRef이고 iteration은 `[]`다. 위치가 생기기 전에 가짜 단계나 빈 테스트를 만들지 않는다.
- `c_s1_boot`의 **원시 제어 상대**는 첫 진행을 읽은 뒤 finished를 받을 때까지 credit 반환을 보류한다. 그래서 중간 프레임의 수·스케줄에 기대지 않는다. finished 이후의 그 실행 credit은 무시하며 진행을 다시 내지 않는다. 자동 credit을 내는 실제 엔진 클라이언트의 시험은 독립 재생 상대에 이 대화록을 준다. 재생 상대는 먼저 써 둔 finished 뒤 요청 줄을 읽으므로 즉시 반환되는 credit도 정확히 한 번 일지로 확인할 수 있다. 실제 엔진과 실제 클라이언트를 함께 쓰는 화면 시험은 중간 진행 개수와 이 기준을 같다고 단언하지 않는다. `c_stop`은 첫 진행 뒤 credit을 즉시 돌려준다. 이 입력에는 중첩 단계·그룹이 없어 테스트 프레임이 바뀌지 않는다. 같은 스택을 되풀이해 보내지 않고, 실행 종료 때의 스택 비움은 finished가 알리므로 별도 진행을 더하지 않는다.
- `c_s1_boot`는 2단계 `s1_boot.run.jsonl`의 테스트·ecu_a 프로필과 실행 입력 다이제스트를 쓴다. 종료 0, complete=true다. `c_digest`는 같은 입력에서 테스트 파일의 기대 다이제스트만 64개의 `a`로 바꾼다. 실제 시험 요청은 작업 폴더에 대한 상대 경로 `tests/s1_boot.hbt`를 주므로 오류 글은 CLI 8.2절 그대로 `hbs: tests/s1_boot.hbt: 다이제스트가 다르다: 기대 <expected>, 읽은 바이트 <actual>`다. 구조화된 경로만 `*`로 가리고 message 안의 고정 상대 경로는 가리지 않는다. 실제 사용자 절대 경로를 손 파일에 쓰지 않는다.
- `c_refused`는 `a_limit_static.run.jsonl`의 입력이고, 3단계 기록은 r2의 `s3_limit_static.run.jsonl`이다. R8에 따라 정적 검사 거절이며 실행 폴더가 생긴 뒤의 started → finished(2, true)다. 진행이 없다.
- `c_stop`은 `a_sim_lost.run.jsonl`의 입력을 쓰고 어댑터 자리에 `held_sim.script`를 둔다. 첫 테스트 진행을 받은 뒤 Stop을 보낸다. 들어간 테스트의 중단과 확인 못 한 끝 채널은 판정 38과 실행 기록 7절에 따라 종료 4이며 기록 꼬리를 썼으므로 complete=true다. 이 대화록은 Stop의 접수와 끝남을 구별한다. **current 요청까지 상대가 이미 읽었다는 증거는 아니다.** 걸린 호출 도중 정지의 증거는 소비자 시험이 수신 기록·사건 장벽으로 따로 확인하며 G1·G5도 그 경우를 다룬다.
- `held_sim.script`는 묶음 B `a_sim_lost.transcript`의 첫 줄부터 마지막 current 요청까지 바이트를 그대로 옮기고 `! exit 1`만 `! hold`로 바꾼다. 새로운 장비 응답을 만들지 않는다. 제어를 재생하는 두 종료 대본은 s1_boot 시작과 첫 진행을 쓰되 엔진 유실은 진행 뒤 `! exit 1`, 결과 불명은 시작 요청 뒤 답 없이 `! exit 1`이다.
- `c_heartbeat.script`만 `! aside {"jsonrpc":"2.0","method":"engine.heartbeat",` 머리를 가진다. 실제 heartbeat 줄을 기준에 섞지 않는다. 나머지 제어 대본은 기존 지시만 쓰며, 이 접두 대본의 실행은 S3-F1 뒤다. `c_heartbeat`의 start·진행은 s1_boot와 같고 Stop의 끝은 중단 2, true다. 경로·run은 25.4절의 자리만 가린다.

JSON-RPC 봉투의 차례는 기존 rpc와 같다: 요청 `id,jsonrpc,method,params`, 알림 `jsonrpc,method,params`, 정상 답 `id,jsonrpc,result`, 오류 답 `error,id,jsonrpc`. params/result 내부는 24·25절 표의 차례다. 변형 줄의 원문 알 수 없음과 잘못된 꼴은 이름 붙은 시험 사례이며 실제 세션에 붙이지 않는다. 3단계 손 기준 파일과 줄 수·모르는 줄의 번호는 fixture README와 자기 시험에 고정한다.

### 25.5 시험과 남긴 것

`tests/control/`의 고정 표 시험은 메서드 방향·종류·칸, 대상, 프레임·시작·거부·오류 철자와 코드를 본다. 몸 시험은 모든 공개 몸의 encode/decode를 손 바이트와 대조한다. `tests/control/masks.rs`는 손으로 쓴 줄의 실제 값과 가린 값을 직접 견주고, UTF-8 경로·바뀌지 않는 다이제스트/공백/원문·모르는 멤버·중복 키를 본다. 새 시험이 잡는 변이는 각 시험의 주석과 S3-X 보고서에 적는다.

전송 필드 정책 등록은 S3-X가 수정할 수 없는 보호 경로다. 주도 세션에 넘길 특유 이름: `device.cancel`, `device.kick`, `device.health`, `tunnel.write`, `tunnel.read`, `eof_deadline_ms`, `latency_bound_ms`, `control_lines`, `engine.initialize`, `run.start`, `run.stop`, `engine.heartbeat`, `run.progress`, `run.credit`, `run.finished`, `engine.shutdown`, `profile_chain`, `input_sha256`, `output_parent`, `started_utc`, `exit_code`. 흔한 키(`tunnel`, `bytes`, `cts`, `dsr`, `ring`, `carrier`, `reason`, `kind`, `detail`, `protocol`, `client`, `engine`, `targets`, `tests`, `path`, `sha256`, `target`, `selection`, `tags`, `status`, `run`, `directory`, `data`, `message`, `expected`, `actual`, `frames`, `title`, `step`, `iteration`, `complete`, `code`)는 주도 세션이 wire-keys 표에 중복 없이 등록한다. 정책 등록 전에는 그 몫을 닫았다고 세지 않는다.

## 26. 계약 53 기록 바이트 (S3-C2a r1)

`hbs_record.md` 20절의 타입·뜻과 함께 읽는다. S3-N4w가 새 입력의 바이트 구현을 마쳤고 기존 줄의 바이트도 보존한다. `RECORD_VERSION`은 1이다. 줄은 기존처럼 공백 없이 `k`, `n`, 아래의 본문 순서, `source`다. 선택 멤버 `?`는 없을 때 생략한다. 값이 없다는 뜻으로 빈 문자열/객체를 쓰지 않는다. 필수 목록의 빈 배열은 목록 자체가 없다는 뜻과 다르다.

### 26.1 기존 줄의 새 멤버

- header: 기존 `images?` 뒤 `arming?`, `bench?`. roles 항목은 기존 `driver` 뒤 `verification?`. 빈 verification 목록은 쓰지 않는다. flags의 추가 철자는 debug/manual_intervention, 나머지 열린 문자열은 그대로다.
- arming: `rehearsal: bool`, `permit?: string`, `fingerprint: Digest`, `jobs: array`. jobs 항목은 `connection`, `in_job`, `kill_on_close`, `breakaway`. 각 확인 결과는 성공이면 JSON bool이고 실패면 `{"error":<원문 문자열>}`다. 성공 false와 검사 실패를 구분한다. permit은 선택 허가 id이며 없는 허가를 빈 문자열로 만들지 않는다.
- verification 항목: `capability`, `level`. capability는 `{"kind":"base"}`, `{"kind":"group","group":<Name>}`, `{"kind":"safety_eof"}` 중 하나다. level은 declared/self_simulated 둘이다. 단일 최상 검증 수준으로 뭉개지 않는다.
- bench: `devices` 배열. 항목은 `device`, `state`, `expected`, `reported`. state는 matched/not_declared/unverifiable/mismatched. expected는 `{"key":<Name>,"value":<string>}`의 배열이다.
- reported: `{"kind":"no_query"}`, `{"kind":"absent"}`, `{"kind":"unreadable","raw":<string>}`, `{"kind":"fields","fields":[{"key":<string>,"value":<string>},...]}`. 필드 순서, 중복, 빈 문자열은 받은 값으로 보존한다. 객체 키로 옮겨 중복을 지우지 않는다.
- safe.channels 항목: 기존 commanded 뒤 `reason?`. end_state: 기존 state 뒤 `reason?`. reason은 기존 Detail 꼴 `{"kind":<string>,"text"?:<원문>}`. 장비 safe의 `SafeReason.detail`은 이 자리의 text로 옮긴다. 무지의 이유나 원문을 만들어 채우지 않는다.
- event: 기존 through/through_raw 뒤 `unknown_fields?`. 항목은 `path`, `raw`의 순서이며 둘 다 JSON 문자열. raw는 **값의 원문 JSON 글**을 문자열로 인용한 것이다. 수신한 공백과 필드 순서가 남는다. 미지 메시지 멤버는 items 안의 Raw나 through_raw를 대신하지 않는다. 목록이 비었으면 생략한다.
- verdict의 `step` 바로 뒤에 선택 객체 `unrun`을 쓴다. 멤버는 `planned_step`, `blocked_by` 순이며 각각 기존 StepRef 꼴이다. 소속·계획·원인의 접기 규칙은 record 6.5절에 있다.
- refused.stage의 추가 철자는 static_check. 예전 preflight를 읽어 철자를 바꾸어 쓰지 않는다. 정적 거부 해석은 record 20.3절이다.
- fault.kind의 추가 철자는 journal_write_failed. Detail.kind의 추가 철자는 received_message_lost/empty_subscription. text 없는 empty_subscription은 유효하며 `text:""`는 여전히 잘못된 선택 멤버다.

### 26.2 새 종류

| k | 본문 순서(모두 source 앞) |
|---|---|
| arm | state, reason?, at, clock |
| pause | action, at, until?, clock |
| ladder | connection, step, at, deadline?, clock, detail? |
| connection | connection, action, at, clock, detail? |
| control_lost | reason, step?, engine_release?, at, clock. engine_release는 암묵적 해제의 범위인 `test` 또는 `file`이며 이때 step은 그 해제 위치다. step은 기존 단계 위치 객체이며 본문 중단·준비 실패·정리 실패를 구별한다(S3-X 판정 38). 위치 없는 기존 줄은 그대로 읽힌다 |
| journal_failure | device, detail, at, clock |
| node_error | step, phase, cause, value? |

철자는 record 20.2절 표 하나가 원천이다. at/until/deadline은 음이 아닌 정수 ns, clock은 ClockName의 철자다. arm.reason, ladder.detail, connection.detail, journal_failure.detail, node_error.cause는 Detail 꼴이다. node_error.step은 기존 StepRef `{in,line,path}`, value는 기존 LineValue 코덱을 쓴다. 어떤 원인도 판정이나 통과로 바꾸지 않는다. paused/kept는 until이 있고 resumed에는 없다. 5단계에서 시뮬레이션의 가상 시계에 걸린 paused는 기한 없이도 기록한다(아래 디버그 제어 절). arm의 refused/disarmed는 reason이 있다. armed는 실제 검사 상세가 있으면 reason의 kind=arming_checks와 text를 보존한다(S3-C1b e의 작은 계약 변경, engine 17.11절). 상세가 없으면 생략한다. 손 기준은 `fixtures/s3/runs/arming_checks.lines`와 record fixture `arming_checks()`다. ladder의 wait_t1/wait_t2는 deadline이 있다. 같은 시계의 기한은 at보다 이르지 않다. 닫힌 철자를 모르는 줄은 WrongType으로 드러내며 기본값으로 접지 않는다.

신원/Job 원문은 이미 해석된 호스트 입력을 기록하는 값이다. wire는 신원을 비교하거나 Job을 질의하지 않는다. 새 종류·선택 멤버·철자는 encode/decode에서 검증한다. 기존 줄에서 새 멤버가 null/빈 객체더라도 무시하여 성공 처리하지 않는다.

### 26.3 기준과 경계

S3-C2f r2의 형식은 `hbs-lines 1 record` 뒤 사건 한 줄씩이다(record 20.4절). 기존 1·2단계 fixture의 바이트는 r1에서 변하지 않는다. r1 시험의 새 줄은 직접 쓴 JSON이며 시험 대상 코덱으로 만들지 않았다. `tests/stage_three_record/`가 일곱 새 종류, 머리/역할/플래그, 안전 이유/미지 멤버, static_check와 새 fault/detail을 각각 확인한다. 기존 기준 왕복과 생성 속성 시험은 기존 의미를 그대로 검증한다.

정책 등록 요청: 두드러진 새 전송 이름 `in_job`, `kill_on_close`, `breakaway`, `verification`, `unknown_fields`, `rehearsal`은 보호 파일 wire-fields.txt에 주도 세션이 등록한다. 흔한 키 arming, bench, jobs, capability, level, expected, reported, fields, key, value, connection, reason, action, until, deadline, phase, cause, permit, fingerprint는 일반 키 목록의 판단을 요청한다. 기록 타입의 Rust 필드 이름과 wire 문자열 리터럴은 같은 책임이 아니다. JSON 키 리터럴은 hbs_wire 안에 둔다.

### 26.5 가드 거부의 좁은 넓힘 (S3-N2)

계약 53의 `below_rating_min` 항목은 `above_max`와 같은 필드 순서 `rule, limit, limit_kind, bound, got, from`이다. `span_unavailable`은 `error` 바로 다음 `span` 객체에 `from, got, cause`를 순서대로 쓴다. 값은 기존 값 규칙이며 cause는 `missing / zero / overflow`만 읽는다. 다른 거부나 발행 결과에 `span`이 있으면 배제된 멤버 오류다. `hbs_record.md` 20.8절의 손 기준과 독립 값에 대한 양방향 바이트 일치 시험이 이 넓힘의 근거다.

## 27. S3-N4w 구현과 검증

묶음 C와 제어 몸은 기존 JSON 객체 읽기·쓰기 핵을 공유한다. 새 기록 종류는 기존 기록 Reader/Writer와 단위 표를 쓰며 제어 프레임의 step도 기록의 StepRef 코덱 하나를 쓴다. 새 설정이나 의존성은 없다. `WireError::NotInThisStage`를 없앴다.

모르는 일반 멤버는 받은 순서와 경로로 알린다. 모르는 시작 상태는 몸 전체, 모르는 거부 종류는 data 객체를 RawJson으로 보존하며 그 안의 멤버를 알려진 구조로 읽지 않는다. 공백·정수 원문을 보존하되 중첩 중복 키는 기존 JSON 핵이 거부한다. 알려진 철자를 Unrecognized에 넣어 쓰는 것은 오류다. 필수 목록, 다이제스트, 반복 번호와 종료 코드의 정수 범위, 기한, 배제된 멤버를 읽기·쓰기에서 검사한다.

- `tests/stage_three_transcripts/codecs.rs`: 제어 대화록·대본·변형의 메시지 85개와 장비 C 변형 22개를 각 Body로 읽고 손 바이트와 대조한다. 모르는 멤버 사례는 받은 경로를 단언한다. 미지 상태·거부 자료의 원문 보존과 중복 키 거부도 본다.
- `tests/stage_three_record/`: 모든 새 기록 줄과 독립 타입 값을 양방향 대조하고 재발행한 정적 거부와 옛 preflight 철자를 함께 보존한다. 잘못된 메타데이터·기한·선택 멤버는 명시적인 오류다.
- `tests/codec_c/`: 잘못된 터널 바이트·주소·선택 필드, 모순된 안전 이유, 제어 요청의 빈 필수 목록·잘못된 다이제스트·정수 범위와 알 수 없는 멤버를 검사한다.
- `tests/generated/stage_three.rs`: 기존 고정 씨앗 생성기로 터널 바이트, 유니코드 문자열, 프레임 반복, 종료 코드, 64비트 시각·기한, Job 실패와 중복 신원 필드의 왕복을 본다. A·B의 기존 기준과 생성 시험도 계속 통과해야 한다.

손 기준 보정: `fixtures/s3/runs/variants.lines`의 첫 세 header에 빠져 있던 필수 `sim_model`을 `null`로 명시했다. 독립 Rust 값은 이미 None이었다. 기존 머리 계약 4.2절의 필수 객체-or-null 규칙을 바꾸거나 누락을 허용하지 않는다. 이 세 줄만 고쳤고 1·2단계 바이트와 기록 판은 그대로다. 일반 JSON으로 손 기준을 대조하는 시험도 이 필수 키를 검사한다.

이 꾸러미는 바이트 경계를 닫는다. 흐르는 집계·저장은 N4r, 제어 클라이언트·엔진 프로세스는 N4c·N4e, 장비 C의 프로세스 처리는 F1·N4l 이후에 각각 닫는다.

## 28. 기술 파일 설정의 스칼라 사전 (N5c 작은 계약 보완)

`device::settings_from_wire(&RawJson)`과 `settings_to_wire(&[(String, TreeKind)])`는 기술 파일 드라이버가 선택해 쓰는 settings/target 사전 코덱이다. 문자열·bool·정확한 i128 JSON 정수만 받으며 null·배열·객체·실수·범위 밖 정수·중복 키는 오류다. JSON 전송 필드 해석은 wire에만 둔다. 값의 선언 타입·기본값·전송 설정 해석은 호출자의 몫이며 다른 어댑터의 불투명 settings/target 계약을 바꾸지 않는다. 손 JSON 시험은 i128 최대값과 잘못된 종류를 대조하고 왕복 때 자릿수를 잃지 않아야 한다.

### device.open 성공 답의 수신 원문 (묶음 C, 판정 44)

선택 멤버 `received`는 한 번 이상 읽은 실제 바이트를 읽은 차례로 나타낸 비어 있지 않은 16진수 문자열 배열이다. 각 원소에는 적어도 한 바이트가 있다. 줄 끝과 구분자도 보존한다. 실제 읽기가 없으면 멤버를 생략한다. 기존 sent 및 identity의 뜻은 그대로다. 손 대화록은 `fixtures/s3/transcripts/probe-open.lines`다.

## 29. 4단계 벤치 제어 (계약 37, 묶음 C 확장)

제어 판은 1이다. 25.1절의 클라이언트가 초기화 요청에 선택 멤버 `bench_control:true`를 싣고 엔진이 대상 `bench`를 선언하면 다음 표를 쓴다. C→E는 클라이언트에서 엔진, E→C는 엔진에서 클라이언트다. 물음표는 생략 가능한 멤버다. 각 행의 멤버는 적힌 차례로 쓴다.

| 메서드 | 방향·종류·칸 | params | 성공 result |
|---|---|---|---|
| `bench.discover` | C→E 요청 Normal | `driver, transport` | `candidates, issues?` (30절) |
| `bench.preflight` | C→E 요청 Normal | `bench, profile_chain` | 관찰. `session:0`은 연결 없음 |
| `bench.connect` | C→E 요청 Normal | `bench, profile_chain` | 열린 세대의 관찰 |
| `bench.arm` | C→E 요청 Normal | 승인 | 관찰. 엔진의 무장 거부도 `state:disarmed`와 원인을 싣는다 |
| `bench.keep` | C→E 요청 Normal | `session` | 관찰 |
| `bench.safe` | C→E 요청 Urgent | `session` | 안전 사다리의 최종 관찰 |
| `bench.close` | C→E 요청 Urgent | `session` | 닫기 시도의 최종 관찰. 확인에 실패하고 연결을 유지하면 `closed:false` |
| `bench.permit` | C→E 요청 Normal | `approval, expires_utc, without_watchdog?, test_bundle?` | 발급한 허가 이름을 실은 관찰 |
| `bench.changed` | E→C 알림 Normal | 관찰. `revision` 필수 | 없음 |

| 몸 | 멤버 차례와 뜻 |
|---|---|
| 입력 | `bench`는 파일 한 개, `profile_chain`은 잎부터 부모로 가는 비지 않은 파일 배열. 파일은 `path, sha256`이며 다이제스트는 접두 없는 소문자 16진수 64자리 |
| 승인 | `session, fingerprint, unreadable_protection, unverified_safety`. 뒤의 두 배열은 사람이 각각의 예외를 승인한 장비 이름 |
| 증거를 읽지 못한 원인 | 선택 멤버 `unavailable`의 현 철자는 `file_missing`·`file_unreadable`다. 파일 오류 원문은 별도의 `detail`에 보존한다. |
| 허가 | `approval`은 승인 몸, `expires_utc`는 1970-01-01 UTC부터의 정수 초(i64). `without_watchdog`는 명시적인 불리언 예외 신청, `test_bundle`은 검증할 테스트 묶음 SHA-256 |
| 관찰 | `session, revision?, idle_observed_ns?, idle_deadline_ns?, closed, state, fingerprint?, devices, channels, permit?, evidence, detail?`. 세대·판·시각은 u64. 시간 둘은 함께 온다. `closed`는 이 세대가 실제 닫혔는지 나타낸다 |
| 장비 | `device, connection, state, identity, unreadable_protection?, unverified_safety?, evidence`. 예외 확인값은 각각 독립인 불리언 |
| 채널 | `device, endpoint, channel, role?, outcome?, detail?`. 배선되지 않은 채널에는 역할이 없다. 끝 상태를 받지 못하면 outcome을 생략한다 |
| 근거 | `kind, source, subject, requested?, observed?, origin?, clock?, detail?`. 요청·관찰은 각각 타입이 붙은 값이며, 없는 쪽은 생략한다 |

활동 근거의 `subject`는 해당하는 `role, endpoint, channel, member, name, profile, path`만 담는다. `source`는 `manual_session, bench_file, profile, driver_declaration, engine, bench_driver, file, host_record` 중 하나다. 선택 멤버 `unavailable`는 `clock` 뒤, `detail` 앞에 오며 `file_missing` 또는 `file_unreadable`다. `origin`과 `clock`은 기존 값 출처와 시계 표를 따른다. 사전 점검의 세대 0은 연결 없음이다.

`kind`의 철자는 다음과 같다.

`bench_name, profile_name, declared_idle, declared_pause, unguarded, role_type, feeds, switches, safe_position, role_limit, flash_region, profile_value, declared_order, image, driver, pack_version, open_effects, pack_trust, address, identity_field, wiring, open_sent, open_received, control_line, groups, identity_raw, protection_readback, rating_min, rating_max, verification, deadline_ms, t1_ms, t2_ms, eof_deadline_ms, latency_ms, in_job, kill_on_close, breakaway, effective_order, pause_ns, idle_ns, plan_stored, worst_safe_ms, hardware_protection, software_only, protection_request, readback_member, arming_call, call_result, call_value, safe_revision, safe_outcome, safe_target, delay_ms, grace_ms, connection_fact, device_fact, channel_fact, adapter_version`

값의 `type`은 `text, bool, int, quantity, list, range`다. `value`에는 각각 문자열, 불리언, 정수, 수량의 10진수, 문자열 목록이 온다. 수량에는 `unit`이 있고 범위는 `first, last` 정수로 쓴다. 향후 값 타입은 `value` 원문과 함께 보존한다. 선언한 빈 목록, 요청·관찰 값의 누락, 조회 오류의 원인은 각각 구별한다. UI가 낱말 표를 번역한다.


| 축 | 알려진 기계 철자 |
|---|---|
| 벤치 state | `disarmed, armed, running, paused, making_safe, safe_confirmed, safe_commanded, safe_unconfirmed` |
| 장비 state | `disconnected, connecting, connected, identity_mismatch, identity_unverifiable, unresponsive, unknown` |
| 장비 identity | `matched, not_declared, unverifiable, mismatched` |
| 채널 outcome | `confirmed, commanded, failed, unknown` |

수신자는 이 표에서 모르는 상태 철자를 원문으로 보존한다. 오류 답은 25.2절의 `code, message, data:{kind,detail?}`다. 엔진이 제어 요청을 거부하면 message는 kind의 철자다. 닫힌 작업 통로는 103 `io`, 능력을 협상하지 않은 요청은 104 `unsupported`, 잘못된 몸·세대·없는 연결은 106 `invalid_request`, 이미 진행 중인 요청과 충돌하면 107 `busy`다. 엔진이 보낸 거부와 EOF 등 전송 종료는 독립이다. 어느 쪽도 채널 안전 확인을 공급하지 않는다.

장비별 `first_exchange_failure`는 이 연결 세대에서 처음 실패한 교환의 원인 철자를 `observed`에 남긴다. 어댑터가 거부하며 돌려준 원문은 `detail`이다. 통로 종료와 기한 만료에는 확인한 원인만 싣는다. 안전 전용 재시작의 결과와 채널별 마지막 상태는 이 항목을 덮어쓰지 않는다.

벤치 손 대화록은 격리된 머신 저장소를 사용하는 상주 엔진과 협상한 클라이언트에 양방향으로 적용한다. 사전 점검 세대는 0이고 첫 연결 세대는 1이다. 안전 확인 읽기를 제공하지 않는 장비가 지령 여부를 거짓으로 응답하면 채널 끝 상태는 unknown이다. 닫기는 열린 관찰을 반환하며 engine.shutdown은 busy로 거부된다. 이때 제어 EOF로 어댑터 소유권을 끝낸다. bench.changed의 중간 판은 합칠 수 있고 최종 안전 관찰 바이트는 응답과 같다.

입력·연결 거부의 선택 `detail`에는 원문 장비 응답, 파일 파서나 OS의 원문, 또는 원인 철자가 온다. 없는 연결은 `no_open_bench`, 다른 세대는 `stale_session`, 동시 안전 요청은 `safety_pending`, 열린 상태에서 다시 연결하면 `bench_connected`, 유지할 권한이 없으면 `not_idle_armed`다. 배선 오류는 `wiring_missing, wiring_duplicate, wired_device_missing`, 입력 변경은 `inputs_changed, fingerprint_changed, digest_mismatch, reconnect_required`다. 시간 초과와 응답 전 통로 종료는 각각 `deadline, stdout_closed`다. 호스트의 설명은 진단 출력에 남긴다. 요청·저장·연결 실패의 철자는 `invalid_body, bench_request_refused, engine_refused, store_busy, store_format, machine_store_failed, record_failed, link_failed, invalid_utf8, driver_exit_unknown, driver_still_running`이다. 열린 벤치에서 세대가 없는 탐색·점검·팩 요청은 `busy / bench_connected`다.

허가 발급을 거부하면 오류 답의 `data.kind`와 `message`에는 아래 철자를 보낸다. 신원이 다른 경우 `detail`은 벤치 파일의 장비 이름이다. 나머지 엔진 판정의 설명은 오류 몸에 넣지 않는다. 무장 요청의 결정은 벤치 관찰로 돌아오고 관찰의 `detail`에는 엔진이 기록한 원인 철자가 온다.

| code | kind |
|---|---|
| 108 | `arm_authority_missing` |
| 109 | `identity_mismatch` |
| 110 | `permit_expired` |
| 111 | `permit_lifetime_exceeded` |
| 112 | `permit_binding_mismatch` |
| 113 | `permit_plan_unfit` |
| 114 | `fingerprint_mismatch` |
| 115 | `device_approval_missing` |
| 116 | `pack_not_allowed` |
| 117 | `safe_plan_unstored` |
| 118 | `kick_capacity` |
| 119 | `permit_watchdog_missing` |
| 120 | `safety_bound_unknown` |
| 121 | `protection_unconfirmed` |

`run.start`는 25.1절의 `target` 바로 다음에 `bench_session`을 쓴다. 대상 `bench`에는 세대가 필요하고 `simulated`에는 세대를 실을 수 없다. 3단계 요청과 응답은 기존 바이트 그대로다.

### 29.1 연결 없이 안전 상태로 `bench.recover` (꾸러미 FX-SAFE, 판정 96 물결 3, FR-GAP-12)

제어 통로의 넓힘이다(묶음 C의 더하기). 앞 세션이 남긴 통전 기록부의 채널을 벤치 연결 없이 안전 상태로 보낸다. 엔진은 명령줄 `hbs safe --bench <파일>`의 길을 그대로 돈다(`hbs_cli.md`의 「연결 없이 안전 상태로」): 같은 기록부 대조, 잠금, SafeOnly 열기, 저장된 안전 계획, 선언된 읽기로의 확인, 확인된 것만의 정산이다. 새 안전 구현이나 우회로가 아니다.

| 메서드 | 방향·종류·칸 | params | 성공 result |
|---|---|---|---|
| `bench.recover` | C→E 요청 Urgent | `bench:{path}` | 복구 답 |

- **요청.** `{"bench":{"path":"<벤치 파일>"}}`. 엔진은 그 경로의 저장된 파일을 읽는다(명령줄처럼 다이제스트를 싣지 않는다: 파일은 기록부 항목을 고르는 주소와 드라이버만 주고, 엔진은 기록부에 적힌 계획·주소·unit·드라이버·신원과 대조한 것만 한다). 빈 경로는 형식 오류다(쓰기 `Unencodable`, 읽기 `WrongType { field: "path" }`). 세대를 싣지 않는다: 벤치가 열려 있으면 엔진은 `busy / bench_connected`로 거부한다(29절의 「세대가 없는 탐색·점검·팩 요청」과 같다). 벤치 제어를 협상하지 않은 연결에서는 `unsupported`다. Urgent 칸이라 걸린 일반 요청(연결 열기, 탐색)을 기다리지 않는다. 전송 오류나 응답 유실 뒤에 다시 보내지 않는다.
- **답.** `all_confirmed, channels, buses, faults` 차례다. `all_confirmed`는 `hbs safe`의 종료 0이다: 맞은 의도가 모두 확인되고 남은 것이 없으며, 기록부가 이 벤치(벤치 파일의 이름)로 적은 통전 항목을 파일의 장비가 모두 맞혔을 때만 참이다. 기록부에 이 벤치의 항목도, 파일의 주소에 맞는 항목도 없을 때에만 참이고 세 목록이 비었다.
  - **맞지 않은 이 벤치의 항목(수정 회차 1의 F1, 회차 2의 F6).** 기록부가 이 벤치 이름으로 적은 통전 항목 가운데 파일의 어느 장비의 주소와 unit에도 맞지 않은 것(앞 세션 뒤 고친 파일, 같은 벤치 이름의 다른 파일, 장비 하나를 뺀 파일)과 안전 계획이 없는 것은 `channels`의 원소로 온다. 명령줄이 그 항목의 `안전 미확인` 줄을 쓰는 차례대로, 곧 맞은 장비의 채널 결과보다 앞이다. `outcome`이 없고 `settled`는 거짓이며 `reason`은 `no device matches the stored address and unit` / `저장한 주소와 unit에 해당하는 장비 없음`(계획이 없으면 `No safety plan` / `안전 계획 없음`)이다. 그런 항목이 하나라도 있으면 `hbs safe`는 종료 4이고 `all_confirmed`는 거짓이다. 아무것도 맞지 않은 파일의 답은 참과 빈 목록이 아니다. 꼴은 바뀌지 않았다(끝 상태 없는 채널은 앞에도 있었다).
  - `channels`의 원소: `bench, device, endpoint, channel, role, outcome?, settled, detail?, reason?`. 이름 다섯은 기록부가 적은 채널 키 그대로다(벤치 파일의 장비 이름이 아니다). `outcome`은 엔진이 이른 끝 상태(29절의 채널 outcome 철자)이고, 그 채널에 안전 동작을 보내지 않았으면 없다. `settled`는 엔진이 그 결과로 기록부 항목을 지웠는지다(확인됨, 또는 확인 능력이 없는 장비의 지령됨만). `detail`은 어댑터가 그 채널에 준 까닭(`<kind>` 또는 `<kind> · <글>`), `reason`은 엔진이 지령·확인·정산하지 못한 까닭의 두 언어 글(`{en, ko}`, FR 수정 FX-CLI의 꼴)이다.
  - `buses`의 원소: `device, outcome?, reason?`. 계획 저장 전 버스 열기 의도(`hbs_machine_store.md`)의 결과다.
  - `faults`의 원소: `device, reason`. 채널의 결과 뒤 장비를 닫거나 어댑터의 끝을 확인하지 못한 것이다. `reason`은 필수다(없으면 `Missing { field: "reason" }`).
- **명령 자체의 오류.** 벤치 파일을 읽지 못함, PC 저장소를 열지 못함처럼 장비에 닿기 전의 오류(`hbs safe` 종료 2)는 오류 답이다(29절의 요청·저장 실패 철자와 `data.reason`). 장비에 닿은 뒤의 결과는 언제나 답에 있다: 엔진은 사람이 읽을 줄을 진단 출력에 쓰고, 그 줄을 쓰지 못해도 복구를 끊지 않는다.
- **가림.** 25.4절의 가림에 `bench.recover`의 `bench.path`를 더한다(사전 점검과 같은 자리). 답에는 가릴 값이 없다.
- 손 기준(`fixtures/s9/safe/`, `hbs-transcript 1`·`hbs-lines 1 control`): `recover.transcript`(벤치 제어 악수, 채널 1 확인·정산, 채널 2 실패, shutdown), `recover-lost.script`(같은 악수와 복구 요청 뒤 답 없이 `! exit 1`), `recovery.lines`(요청, 빈 답, 안전 동작 없는 채널과 두 언어 까닭·버스 둘·장애, 지령됨·정산과 어댑터 까닭과 모르는 outcome, `reason` 없는 장애, 빈 경로). 시험: `tests/control/recover.rs`(손 바이트 왕복, 거부, 가림), 메서드 표 `control_methods_and_targets_are_fixed_and_independent`. 정책: `tools/policy/wire-fields.txt`에 `bench.recover`, `wire-keys.txt`에 `all_confirmed`, `settled`, `buses`, `faults`.

## 30. 묶음 C 확장, 장비를 열지 않는 후보 조회

설계 4장의 `driver.discover`는 호스트 → 어댑터의 일반 요청이다. `initialize` 뒤에만 받는다. 입력의 필수 문자열은 순서대로 `driver`, `transport`다. 출력은 필수 배열 `candidates`다. 각 후보는 주소 `address`와 필수 객체 `hint`를 갖는다. 단서의 선택 문자열은 순서대로 `vendor`, `model`, `serial`, `location`이다. 값이 하나도 없으면 빈 객체다. 필드가 없으면 신원을 모르는 것으로 남긴다. 후보를 장비 신원 질의 결과와 구별한다.

선택한 드라이버의 선언 및 사용 허용은 호스트에서 확인한다. 열기, 신원 질의, 안전 계획 저장과 무장은 별도 요청이다. 조회에 성공하고 후보가 없으면 빈 배열이다. 열거를 지원하지 않거나 OS 오류가 있으면 이유를 가진 실패다. 후보 상한은 4,096개다. 넘으면 목록 전체가 실패한다. 같은 후보가 여러 개면 자동 선택하지 않는다. `bench.discover`가 호스트를 통해 같은 정보를 전달한다. 두 통로는 메서드·응답 ID·오류 표가 독립이다. 기준 대화록의 첫 줄은 `hbs-transcript 1 <설명>`이고 제어와 장비의 악수 판은 각각 1을 유지한다. [장비 대화록](../../fixtures/s4/control/discovery.transcript) · [제어 대화록](../../fixtures/s4/control/bench.transcript)

### 4단계 벤치 관찰 알림과 허가 옵션

엔진의 `bench.changed`는 실행 ID 없이 현재 벤치 관찰을 싣는 알림이다. 이 알림에 `revision`이 없으면 클라이언트는 프로토콜 오류로 세션을 끝낸다. 판은 같은 벤치 세대 안에서 증가한다. 호스트는 아직 쓰지 않은 벤치 변경 알림을 최신 관찰 하나로 합친다. 빠진 중간 판이 있어도 클라이언트는 다음 판의 전체 관찰을 받는다. 요청 답에도 같은 번호를 실을 수 있다. 새 알림보다 앞선 답은 화면을 되돌리지 않는다. 예전 요청 답에 번호가 없으면 그 값의 선후를 추론하지 않는다. 허가 요청의 선택 필드 `without_watchdog`가 참일 때에만 워치독 예외를 신청한 것이며, 이 선택과 승인 결과가 기록된다. 선택 필드 `test_bundle`은 SHA-256이고 호스트가 검증한 선택에만 묶인다. 손 대화록은 [벤치 세션 수명](../../fixtures/s4/control/lifetime.transcript)에 있다.

초기화 요청은 `protocol, client, bench_control?` 순서다. `bench_control`이 없거나 false이면 3단계 동결 답 그대로 `targets:["simulated"]`다. true를 보낸 클라이언트에만 벤치 서비스를 열고, 지원하는 엔진은 `targets:["simulated","bench"]`로 답한다. 클라이언트는 요청하지 않거나 응답이 선언하지 않은 능력을 사용할 수 없다. 장비 연결이나 무장이 끝났다는 뜻은 없다. 시뮬레이션만 제공하는 엔진의 이전 답도 그대로 읽힌다. 손 대화록 [4단계 초기화](../../fixtures/s4/control/engine.transcript)와 25절의 시뮬레이션 트래픽을 함께 시험한다.

제어 관찰의 생산자는 엔진 호스트다. 기록을 해석하는 위치는 `hbs_cli.md`의 대화형 관찰 절을 따른다.

### 벤치 장비의 무장 예외 관찰

각 장비에 독립적인 선택 필드 `unreadable_protection`, `unverified_safety`를 더한다. 참이면 해당 장비의 해당 예외에 사람 승인이 필요하다. 거짓은 엔진이 그 예외가 필요 없다고 확인한 값이다. 누락은 사전 점검 또는 이전 호스트가 아직 제공하지 않은 관찰이다. 장비별 승인 요청의 기존 두 목록과는 독립이다.

### 벤치 유휴 한계의 관찰

무장한 벤치가 유휴이면 관찰은 같은 벤치 단조 시계의 관측 시각과 엔진이 집행하는 유휴 만료 시각을 나노초로 함께 보낼 수 있다. 두 값 중 하나만 있으면 관찰을 거부한다. 이전 호스트가 둘 다 주지 않으면 남은 시간은 알 수 없다. 시뮬레이션 시간이나 UTC 만료 시각과 변환하지 않는다. 승인·유지와 실행 뒤 유휴 복귀에서 새 시각을 얻는다. 같은 관찰을 다시 그려도 시간이 연장되지 않는다. 손 바이트는 `fixtures/s4/control/idle-observation.json`이다.

### 탐색 후보의 행별 오류 (4단계 수정)

`driver.discover`와 제어 통로의 탐색 답은 `candidates`와, 진단이 있을 때만 객체 배열 `issues`를 보낸다. 행의 필수 멤버는 `kind`다. 선택 멤버는 순서대로 `address, transport, index, operation, code, detail`이다. 거부한 후보는 원문 주소와 요청한 전송을, 플랫폼에서 실패한 속성은 인터페이스 번호와 연산 철자, 제공된 오류 번호·원문을 보존한다. 속성의 형식 결함에는 닫힌 원인 철자를 쓴다. 알려지지 않은 kind는 원문으로 보인다. 주소 원인은 `transport_missing`, `transport_mismatch`, `transport_unknown`, `usb_identity`, `serial_form`, `com_number_range`, `tcp_form`, `host_name`, `ipv6_host`, `host_form`, `ipv4_form`, `port_form`, `port_range`다. 플랫폼 원인은 `interface_os_error, interface_property, interface_unavailable`다. 배열 상한은 각각 4,096개다. 진단은 원래 플랫폼의 인터페이스 번호·오류 또는 드라이버가 낸 원래 주소·거부 이유다. 호스트는 요청한 전송과 주소 문법을 대조한다. 틀린 주소는 선택 후보에서 제외하고 진단을 남긴다. 다른 유효한 후보와 진단은 같이 반환한다.

허가의 `expires_utc`는 Unix UTC 초다. 발급 시각 다음 초부터 86,400초까지이며 상한을 넘기면 `permit_lifetime_exceeded`로 거부한다(엔진 계약).

## 31. 4단계 끝에서 동결한 묶음 C의 추가분

29~30절의 제어·장비 통로 및 이후의 벤치 관찰 절을 이 단계의 기준으로 삼는다. 초기화의 대상 목록, 후보 조회, 저장 입력 검사·연결, 사람 무장·유지, 안전 요청·닫기, 허가 발급, 벤치 세대를 지정한 실행 시작과 벤치 관찰 알림이 대상이다. 추가된 필드는 기존 시뮬레이션 시작과 기록의 필수 필드를 바꾸지 않는다. 관찰 판 번호가 없는 답과 알 수 없는 상태는 수신 시 원래 의미를 보존한다. 다음 단계의 디버그 요청·관찰은 독립 기준 대화록과 함께 더한다.

| 경계 | 손 기준 | 확인 범위 |
|---|---|---|
| 제어 연결·요청·응답 | `fixtures/s4/control/bench.transcript`, `engine.transcript`, `resident-start.transcript` | bench는 제품 클라이언트가 재생 상대와 나눈 요청 바이트와 미확인 안전·닫기 관찰을 대조한다. engine과 lifetime은 실제 제어 호스트의 응답 바이트를 대조한다. resident-start는 상주 앱이 보낸 모든 요청을 대조하고 시작 거부 뒤 세션을 보존한다. 실제 연결의 상세 근거와 끝 상태는 장비 수준 루프백 시험에서 검증한다. |
| 사건과 선택 필드 | `lifetime.transcript`, `idle-observation.json` | bench 대화록에서 판이 있는 상태 알림을 제품 클라이언트로 받는다. lifetime은 연결 전 허가 요청의 오류 몸을 제품 호스트와 클라이언트에서 검증한다. 유휴 시간은 실제 승인한 호스트에서도 관측한다. 모르는 상태와 이전 호스트의 누락 필드는 수신 코덱·모델 시험 범위다. |
| 후보와 장비 사실 | `discovery.transcript`, `endpoint-open.lines`, `endpoint-safety.lines` | discovery는 주입한 탐색 상대에게 실제 호스트가 보낸 악수와 조회 요청, 호스트가 클라이언트로 돌려준 후보 몸을 대조한다. 한 장비의 여러 끝점은 장비 답 해석과 순수 엔진에서 확인했다. 실제 여러 끝점을 가진 장비 및 이 PC의 실제 열거 결과는 실장비 미검증이다. |
| 기록 | 3단계 기준 기록, 29절의 관찰 투영 | 장비별 안전 계획 판은 하나다. 역할별 기록에는 그 역할에 배선된 끝점·채널의 항목만 투영한다. 안전 확인은 현재 역할에서 되읽은 값이 필요하다. |

제품 시험의 전송은 감독된 파이프·메모리·루프백을 사용한다. 제어 통로의 에러 답이나 자식 종료 코드만으로 장비의 끝 상태를 확인하지 않는다.

### 31.1 대화형 실행의 세션 거절 기록

실행 폴더를 만든 뒤 세션이 선택을 거부하면 머리, `refused`, 꼬리를 쓴다. 줄의 순서는 `k, n, stage, diagnostics, reason, source`다. `stage="bench_session"`에서 `diagnostics=[]`이고 `reason`은 순서대로 `kind, detail`이다. `detail`은 해당 사례의 원문 이유다. `refusals`는 사전 점검에만 쓴다. 계약 25의 거절 철자 표는 그대로다.

| kind | 관찰 |
|---|---|
| `preparation_cancelled` | 안전 요청 또는 무장 해제로 준비가 무효화됨 |
| `arm_lost` | 선택을 넘길 때 무장 권한 없음 |
| `inputs_changed` | 준비된 입력과 연결 때의 입력이 달라짐 |
| `stream_reconnect_required` | 앞 실행의 구독이 남은 채 다음 선택이 구독을 요청함 |
| `selection_rejected` | 엔진이 선택된 계획 또는 프로필을 거부함 |
| `session_ended` | 준비 중 세션이 끝남 |




## 32. 계약 39 · 코드 명령의 묶음 D

장비 연결과 별개의 코드 명령 팩 연결에서 JSON-RPC 요청과 응답으로 교환한다. 한 팩에는 활성 명령 하나가 있다. 양쪽이 요청 번호를 독립적으로 발급하여 같은 값일 수 있다. 응답은 받는 쪽의 보낸 요청에만 대응한다. 콜백의 필수 parent는 바깥 command.run의 문자열 요청 ID다. 이미 끝났거나 기한을 지난 부모 번호를 거부한다. 기한과 부모는 엔진이 관리하며 장비 주소·신원·핸들을 넘기지 않는다.

| 메서드·방향 | params의 멤버 순서 | 성공 result |
|---|---|---|
| command.run · 호스트 → 팩 | command(판이 있는 명령 ID), args(선언한 이름별 ArgValue), roles(형식 역할 → 실제 역할 이름), deadline_ms(양의 정수) | outcome, outputs(이름별 ValueOut) |
| host.invoke · 팩 → 호스트 | parent, role(형식 역할), member(타입에 선언한 이름), args | 기존 Invoked의 outcome, values |
| host.wait · 팩 → 호스트 | parent, duration_ns(부호 없는 정수) | 빈 객체 |
| host.record · 팩 → 호스트 | parent, label, value(ArgValue) | 빈 객체 |

자료값은 장비 코덱의 단위·출처·시계 어휘를 공유한다. 어댑터가 적은 관찰 시각을 호스트의 직접 측정으로 인정하지 않는다. host.record는 팩이 쓴 주석이다. 선언한 출력의 개수·이름·타입·단위와 출처 상한을 엔진이 검사한다. 응답이 없거나 해석할 수 없는 경우 원인과 원문을 보관하고 호출을 재전송하지 않는다. 실행 파일 선택·신뢰는 호스트가 담당한다. 드라이버 메서드와 묶음 A~C의 손 바이트는 독립이다.

[묶음 D 손 대화록](../../fixtures/s5/control/command.transcript)

계약 변경 P2-C(ADR 0059)가 이 묶음을 고쳤다: 출처가 `computed`인 출력에는 `t`와 `clock`이 없고, 답에 선택 멤버 `detail`이 더해지고, 계산 명령의 콜백은 `computed_command`로 거부된다(아래 「P2-C: 로컬 벤치 층, 실행 묶음, 계산 출력」). 위 표와 앞 판의 바이트는 그대로다.

## 5단계 · 실행 디버그 제어

`run.debug_start`는 기존 `run.start`의 본문을 `start`에 넣고 계획에서 해석한 `breakpoints`와 `pause_on_failure`를 함께 준다. `breakpoints`는 기존 계획형 StepRef 배열이며 최대 4096개다. 같은 참조는 한 번만 준다. 입력 해시는 시작 전에 핀한 파일과 맞아야 한다. 일반 시작과 같은 시작 응답·실행 ID·진행·종료 통로를 쓴다. 별도의 다음 실행에 설정이 남지 않는다.

`run.debug_control`은 활성 `run`과 해당 엔진 관찰의 `token`, `operation`을 받는다. continue, step-over, step-in, step-out, pause, stop, keep-paused가 있다. replace-breakpoints만 `breakpoints`를 함께 받는다. 이미 끝난 실행·소비된 토큰·허용되지 않는 상태에서는 장비 동작을 보내지 않는다. 수락 응답은 기존 requested 모양이며 실제 상태와 위치는 엔진의 다음 관찰로 확인한다. 일반 정지와 연결 상실의 안전 경로는 디버그 세션에서도 열려 있다.

`run.debug_changed`는 디버그 시작을 택한 클라이언트에게만 간다. `run`, `target`, `token`, `state`, `frames`는 필수다. `step`은 다음에 실행할 위치가 있을 때만, `at_ns`와 `clock`은 함께, `until_ns`는 그 엔진 시계의 정지 기한을 알 때만 온다. 프레임은 기존 진행 프레임 모양을 쓴다. 상태는 running, at-breakpoint, paused, at-failure, stop-requested, ended다. 위치를 만든 뒤 그 동작을 보내기 전에 정지한다. 정리·안전화는 디버그 조작을 기다리지 않는다. 토큰은 무장 허가가 아니다.

손 기준은 `fixtures/s5/control/debug-session.transcript`다. 묶음 C의 기존 요청·응답 바이트는 그대로다.


가상 시각을 유지하는 시뮬레이션은 실제 만료 시각을 만들지 않는다. 기록의 `pause`에서 `source=simulated`, `clock=virtual`, `action=paused`일 때만 정지 시작의 `until`을 생략할 수 있다. 벤치 원천, 가상 시계가 아닌 정지, 정지 유지는 기한을 요구한다. 손 기준은 `fixtures/s5/control/virtual-pause.lines`다.

#### FX-LIVE · 멈춤의 들여다보기 (FR-GAP-5, FR-UXB-1, 묶음 D의 더하기)

설계 8장 "실시간 들여다보기"(DEB-5, UC-5.4 흐름 2)의 엔진 몫이다. 디버그로 멈춘 동안 엔진이 이미 쥔 것을 멈춤 관찰에 싣는다: 잡고 있는 자원, 디버거 타깃의 상태, 준비된 관측자. 엔진은 이것을 위해 장비를 읽지 않는다. 역할 읽기의 값은 그 실행의 모니터(`run.monitor`, `bench.monitor`)의 몫이다. 묶음 D의 기존 요청·통지의 바이트(`fixtures/s5/control/`)는 그대로다: 두 멤버는 선택이고, 청하지 않은 시작의 관찰에는 없다.

- **요청.** `run.debug_start`에 선택 멤버 `inspect`(불, `pause_on_failure` 뒤)를 더한다. `"inspect":true`가 그 실행의 멈출 때마다의 들여다보기를 청한다. 없으면 시작의 바이트는 앞과 같다. 시뮬레이션과 벤치 대상이 같다. `DebugStart::inspect: Option<bool>`.
- **관찰.** `run.debug_changed`에 선택 멤버 `inspection`(객체, `until_ns` 뒤, 마지막)을 더한다. 청한 시작의 관찰 가운데 상태가 멈춤(`at-breakpoint`, `paused`, `at-failure`)인 것에만 온다. 엔진은 그 밖의 관찰(`running`, `stop-requested`, `ended`)에 싣지 않고, 읽기와 쓰기는 멈춤이 아닌 상태(모르는 상태 철자 포함)의 `inspection`을 거절한다: 진행 중인 실행의 값은 읽는 순간 낡을 수 있다. 관측자의 구간 시작이 있으면 관찰의 `at_ns`·`clock`이 있어야 한다(그 시계의 시각이다).
- **`inspection`의 멤버 순서.** `held, held_omitted, targets, targets_omitted, observers, observers_omitted`. 세 목록은 각각 `INSPECTION_ENTRIES_MAX`(64, 엔진의 코드 상수 `hbs_engine::INSPECTION_ENTRIES_MAX`)개까지이고, 넘친 수는 늘 쓰는 `*_omitted`가 센다(0이면 넘치지 않았다). 넘친 목록은 읽기와 쓰기가 거절한다.
- **`held`의 원소.** `kind, role, pair?, stream?, handle?, release?, by, step?`. 범위가 쥔 것(`hbs_engine.md` 16.10의 H1)을 오래된 것부터 싣는다.
  - `kind`는 `pair`(상태 쌍의 보유: `pair`와 그것을 놓는 역할의 안전 동작 `release`), `release`(쌍에 들지 않는 `energize` 동작이 잡은 것: 그 `released_by` 동작 `release`), `handle`(`start … as h`의 핸들: 시작한 스트림 `stream`과 이름 `handle`)이다. 알려진 종류는 자기 멤버만 지니고, 그 밖은 거절한다. 모르는 철자는 원문 그대로 지닌다.
  - `by`는 쥔 범위다: `test`, `file`, `manual`(멈춤이나 유휴의 수동 조작). `step`은 그것을 잡은 줄(회차가 든 단계)이고 `test`·`file`에는 있어야 하며 `manual`에는 없다.
- **`targets`의 원소.** `role, outcome?, state?`. 실행이 연 역할 가운데 타입이 설계 3장의 `debugger@1`(점 없는 id는 std 팩의 것뿐이다, `hbs_catalog.md` 23.4의 6)인 것을 연 차례로 싣는다. 비면 그 실행에는 타깃이 없다. `outcome`이 없으면 이 실행이 그 역할의 `state`를 읽지 않았다(엔진이 모른다). 세는 것은 이 실행의 기록에 든 `read` 줄뿐이다: 실행의 줄이 한 읽기와 이 실행의 멈춤에서 사람이 한 수동 읽기(`bench.manual`, `cause: manual`)는 세고, 유휴의 수동 읽기와 앞 실행의 읽기는 세지 않는다(실행의 시작이 앞의 것을 지운다, 수정 회차 1의 F1). 있으면 마지막 `state` 읽기의 결과이고 낱말은 수동 결과(`bench.manual`)의 철자다(기록의 결과와 같은 뜻: `done`, `refused`, `device_rejected`, `adapter_rejected`, `failed`, `unknown`, `not_sent`). `state`는 그 읽기가 `done`이고 답에 필드 `state`가 있을 때만 오는 모니터 읽기(`bench.monitor`의 읽기 꼴: 역할, 읽기 `state`, 필드, 값, 출처, 실행의 원천, 시계, 구간)다. `done`이 아닌 결과의 `state`는 거절한다.
- **`observers`의 원소.** `mode, role, reading, step, from_ns?`. 무장했고 아직 판정하지 않은 관측자를 싣는다: 테스트의 `watch`(무장 중인 것 포함), 그다음 바깥 틀부터 현재 노드의 열린 창의 줄, `wait until`, 창이 열리기 전에 무장한 사건 줄. `mode`는 기록의 판정 줄 모드 철자(`watch_always`, `watch_never`, `expect`, `always`, `never`, `let`, `wait_until`)다. `from_ns`는 판정 구간의 시작(`watch`는 무장한 순간)이고 창이 열리기 전의 사건 줄에는 없다. 일시 정지는 열린 창의 줄을 판정 불가("창 안에서 일시 정지")로 닫으므로(설계 8장) 멈춤에 창의 줄은 남지 않고, 남는 것은 `watch`, `wait until`, 창 전의 사건 줄이다.
- **같은 멈춤의 들여다보기 다시: `run.debug_inspection`(엔진 → 클라이언트 알림, 정상 차선, 수정 회차 1의 F2).** `run, token, inspection`. 멈춘 동안 엔진이 쥔 것이 바뀌면(그 멈춤에서 사람이 한 수동 호출이 보유를 놓거나 잡았다, 수동 읽기가 타깃의 상태를 읽었다) 엔진이 그 멈춤의 토큰과 지금의 들여다보기(위의 꼴 그대로)를 보낸다. 바뀌지 않았으면 보내지 않는다.
  - `inspect`를 청한 시작의 실행에만, 그 실행이 그 토큰에 멈춘 동안에만 온다. 멈춤의 나머지(상태, 틀, 줄, 순간, 기한)는 그 토큰의 `run.debug_changed`의 것이고, 관측자의 `from_ns`는 그 관찰의 시계다. 몸에는 그 밖의 멤버가 없다.
  - 새 위치가 아니다. `run.debug_changed`와 그 토큰 규칙(같거나 작은 토큰의 관찰은 프로토콜 끝, `hbs_engine_client.md`)은 그대로이고, 멈춤의 토큰으로 보낸 계속·정지·단계(`run.debug_control`)는 이 알림 뒤에도 받아들여진다.
  - 받는 쪽은 지금 멈춘 토큰과 같을 때만 받는다. 청하지 않은 시작, 다른 토큰(앞의 것이든 아직 보지 못한 것이든), 멈춤이 아닌 토큰, 시계 없는 멈춤에 구간 시작을 지닌 관측자는 원문을 가진 프로토콜 끝이다(`hbs_engine_client.md`의 FX-LIVE 절).
  - 몸의 읽기와 쓰기는 `inspection`의 꼴과 상한을 같은 규칙으로 본다. 가림(25.4절)은 `run`을 가린다.
- **Rust.** `control::{Inspection, HeldEntry, HeldKind, HeldBy, TargetEntry, ObserverEntry, ObserverMode(= hbs_record::Mode), INSPECTION_ENTRIES_MAX, DebugInspection}`, `DebugChanged::inspection: Option<Inspection>`, `DebugState::is_halt`, `Method::DebugInspection`(`run.debug_inspection`).
- **손 기준.** [`fixtures/s9/live/inspection.transcript`](../../fixtures/s9/live/inspection.transcript): 같은 폴더의 손 프로젝트(`project/`)를 청한 디버그 시작(앱의 악수), 실패에서 멈춘 관찰(테스트가 준비에서 잡은 공급기의 `output` 쌍(줄 8), 핸들 `log`(`uart.capture`, 줄 9), 0 ns에 무장한 `watch never`, 타깃 없음), 그 토큰의 정지와 답. 다이제스트는 자리 표시이고 엔진 쪽 시험이 실제 다이제스트를 자리 표시로 바꿔 견준다. [`fixtures/s9/live/inspection.lines`](../../fixtures/s9/live/inspection.lines): 대화록에 없는 꼴(놓는 동작의 보유와 수동 보유, 읽은·읽지 않은·답 없는 타깃, 창 전의 사건 줄, 넘친 수)의 관찰 몸. [`fixtures/s9/live/manual.transcript`](../../fixtures/s9/live/manual.transcript)(수정 회차 1): 벤치 디버그 실행이 실패에서 멈춘 관찰(팬의 `running` 쌍(줄 5), 읽지 않은 타깃 `probe`), 그 멈춤에서의 수동 `cooler.stop`과 답, 쌍이 빠진 `run.debug_inspection`, 수동 `probe.state` 읽기와 답, 타깃의 상태(원천 `bench`)를 지닌 `run.debug_inspection`(둘 다 멈춤의 토큰 2), 그 토큰의 계속과 답, 새 토큰의 관찰, 끝. 정책: `tools/policy/wire-fields.txt`에 `held_omitted`, `targets_omitted`, `observers_omitted`, `from_ns`, `run.debug_inspection`, `wire-keys.txt`에 `inspect`, `held`, `observers`, `by`.
- **시험.** `tests/control/live.rs`(손 바이트의 읽기와 쓰기, 청하지 않으면 멤버 없음, 거절하는 꼴, 상한의 읽기 쪽 거절, `run.debug_inspection`의 손 바이트). 엔진 쪽 `hbs_cli` `tests/fx_live`(시뮬레이션)와 `tests/bench_run/interactive/live.rs`(벤치: 유휴 읽기는 세지 않음, 수동 호출 뒤의 다시 보냄, 원천 `bench`), 클라이언트 쪽 `hbs_engine_client` `tests/live`, 모델 쪽 `hbs_runs` `tests/runs/live.rs`가 손 대화록과 견준다. 이 판에서 실장비의 벤치 멈춤은 확인하지 못했다(소유자 확인 필요).

### 수동 호출과 모니터

묶음 C에 bench.manual 요청·답과 bench.monitor 통지를 더한다. 수동 요청은 연결 세대와 사람이 본 벤치 관찰의 판, 역할 또는 세션 한계를 직접 입력한 장비·끝점·채널, 읽기 또는 동사와 이름·인자를 싣는다. 유휴 조작은 저장할 출력 뿌리를, 일시 정지에서의 조작은 사람이 본 실행과 디버그 토큰을 싣는다. 엔진은 현재 위치와 가드를 확인한다. 답에는 실제 기록 폴더·사건 번호·결과가 있다. 전송이 끊기면 재전송하지 않는다.

모니터의 배치는 연결 세대와 증가하는 순번, 호스트가 붙인 관찰 시각과 시계, 읽기 필드·콘솔·손실 수를 가진다. 읽기 필드마다 관측값, 출처, 원천, 시계, 측정 구간이 있고 값이나 구간이 없으면 그 칸을 비운다. 장비나 어댑터 시각의 나이는 같은 시계의 현재 표본이 있어야 계산한다. 한 배치의 읽기·콘솔은 각각 128개까지다. 빠진 배치는 띠의 끊김으로 남긴다.

[손 대화록](../../fixtures/s5/control/manual.transcript)

벤치 모니터를 열 때 클라이언트가 정상 요청 `bench.observe`로 현재 연결의 세대를 보낸다. 엔진은 같은 `BenchConnection`으로 접수한 세대를 답하고 이후 그 연결에서 얻은 관측에만 `bench.monitor`를 보낸다. 이 요청은 장비 통신, 무장, 유지 시간 연장, 과거 자료의 재전송을 일으키지 않는다. 같은 세대에서 다시 열어도 순번이 계속되고 연결을 닫으면 구독도 끝난다. 이전 클라이언트가 요청하지 않은 통지는 보내지 않는다. [구독 손 대화록](../../fixtures/s5/control/observe.transcript)

수동 답의 outcome은 기록 결과와 같은 뜻을 갖는다. done, refused(가드 거부), device_rejected, adapter_rejected, failed, unknown(응답 유실 포함), not_sent를 구분한다. 다음 판의 낱말은 원문을 유지한다. [수동 결과 손 기준](../../fixtures/s5/control/manual-results.cases)

수동 동사의 허용된 하한 미달 값은 below_min에 한계 이름과 종류, 경계값, 요청값과 출처를 보존한다. 요청과 결과는 같은 주석을 갖는다.

배선 밖 장비를 열 때는 사전 점검과 연결에 같은 선택 항목인 manual_session을 보낸다. 세션 안에서만 쓰는 역할 이름, 판을 포함한 타입, 장비·끝점·채널과 사람이 입력한 한계를 명시한다. 위치에 따라 안전 동작이 달라지는 타입은 안전 위치도 명시한다. 이 필드를 모르는 엔진은 알 수 없는 요청 멤버로 거부한다. [직접 선택 손 대화록](../../fixtures/s5/control/manual-scope.transcript)

직접 선택한 끝점은 연결 때 저장한 안전 계획과 확인한 신원, 같은 지문에 대한 무장의 적용을 받는다. 조작마다 연결에서 승인한 끝점과 한계가 일치해야 한다. 유휴 조작 기록은 manual_session 종류로 선택 본문의 바이트를 보관한다. 전용 세션은 시험을 시작하거나 재사용 허가를 발급하지 않는다.

#### FX-SIMMON · 시뮬레이션 실행의 모니터 (FR 판정 97, 묶음 C의 더하기)

시뮬레이션 실행의 쌍둥이 값도 모니터 배치로 보낸다. 벤치 연결의 배치와 같은 투영이고 세션만 다르다. 기존 요청·통지의 바이트(`fixtures/s5/control/`)는 그대로다.

- **구독.** `run.start`(그리고 `run.debug_start`의 `start`)에 선택 멤버 `monitor`(불, `output_parent` 뒤)를 더한다. `"monitor":true`가 그 실행의 모니터를 구독한다. 없으면 시작의 바이트는 앞과 같고 엔진은 그 실행의 배치를 보내지 않는다(구독하지 않은 세션에는 보내지 않는다). 시뮬레이션 대상의 시작만 실을 수 있다: 벤치 대상의 시작에 있으면 읽기와 쓰기가 `WrongType { field: "monitor" }`로 거부한다(벤치 실행의 증거는 그 연결의 모니터이고 `bench.observe`가 구독한다). `Start::monitor: Option<bool>`.
- **통지 `run.monitor`(엔진 → 클라이언트).** 몸은 `bench.monitor`의 배치와 같은 꼴이고 첫 멤버만 다르다: `run, sequence, at_ns, clock, readings, device?, console, issues?, lost`. `run`은 그 실행의 id다. 읽기마다 원천은 `simulated`, 시계는 그 값의 시계(가상)이고, `at_ns`와 `clock`은 호스트의 지금(그 실행의 가상 시계)이다. `console`은 시뮬레이터 연결이 메시지 밖에 쓴 줄이고(온전한 줄마다 한 항목. 조각으로 쓰인 줄은 호스트가 줄바꿈까지 모은다, `hbs_cli.md`) `device`는 없다(시뮬레이션의 연결은 하나다).
- **확인 `run.monitor_credit`(클라이언트 → 엔진, 흐름 차선).** `run, sequence`. 받은 배치의 실행 id와 순번을 돌려준다. 다른 실행이나 순번의 확인, 끝난 실행의 확인은 효력이 없다.
- **흐름.** 벤치와 같다: 확인되지 않은 배치는 하나, 보내지 않은 배치는 여덟 개까지 보관하고 넘치면 오래된 것부터 버려 다음 배치의 `lost`에 더한다. 실행이 끝나면 보관한 배치를 확인을 기다리지 않고 모두 보낸 뒤 `run.finished`를 보낸다. 그래서 한 실행의 배치는 모두 그 실행의 `run.finished` 앞에 온다. 끝 사건은 확인을 기다리지 않는다.
- **Rust.** `control::MonitorSession { Bench(u64), Run(String) }`이 배치(`MonitorUpdate::session`)와 확인(`MonitorCredit::session`)의 세션이다. 벤치는 `session`(수), 실행은 `run`(글)으로 쓰고, 읽을 때 둘 가운데 하나만 있어야 한다(둘 다면 거부, 둘 다 없으면 `Missing { field: "session" }`). 빈 실행 id는 거부한다. 메서드 `Method::RunMonitorChanged`(`run.monitor`), `Method::RunMonitorCredit`(`run.monitor_credit`, 흐름 차선). 가림(25.4절)은 두 메서드의 `run`을 가린다.
- **손 기준.** [`fixtures/s9/sim_monitor/run-monitor.transcript`](../../fixtures/s9/sim_monitor/run-monitor.transcript): 같은 폴더의 손 프로젝트(`project/`)를 구독한 시작, 배치 다섯(공급기 `on`의 사전 조건 읽기 `setpoint`, 콘솔의 줄 `READY`, `current` 읽기, 안전 확인 읽기 둘)과 확인, `run.finished`. 시작 줄의 다이제스트는 자리 표시이고 엔진 쪽 시험이 스크래치 파일의 다이제스트로 고정한다. 정책: `tools/policy/wire-fields.txt`에 두 메서드, `wire-keys.txt`에 `monitor`.
- **시험.** `tests/control`의 메서드 표(두 메서드의 방향·종류·차선). 엔진 쪽 `hbs_cli` `tests/fx_simmon`, 클라이언트 쪽 `hbs_engine_client` `tests/run_monitor`가 손 기준과 견준다.

### 팩 관리자

pack.manage의 inspect는 명시한 폴더의 매니페스트와 나열한 파일을 고정해 id·판·다이제스트와 실제 argv, 통신 수단, 라이선스, 검증 수준, 해시 범위 밖, 샌드박스 유무를 반환한다. install·enable·disable·develop은 표시한 id·판·해시를 다시 읽어 일치를 확인한다. 허용과 개발 중 지정에는 사람이 입력한 팩 id가 필요하다. 폴더 설치는 선택한 사용자 자리의 새 판에만 게시한다. 프로젝트의 개발 중 지정은 그 프로젝트 안에서만 유효하며 무인 허가에 쓸 수 없다. 판정 76.3에 따라 압축 파일은 거부한다. [손 대화록](../../fixtures/s5/control/pack-management.transcript) 뒤에 바뀜(꾸러미 PKX, [ADR 0060](../adr/0060-pack-install-ux-and-zip.md)): `folder`가 `.zip` 파일이면 아카이브이고 `expected_digest`(그 바이트의 SHA-256)가 필수다. 검사와 설치만 받는다. 아래 「기대 다이제스트」.

수동 결과의 멤버는 순서대로 `session, directory, number, outcome, detail?`이다. detail은 `kind, text?` 객체다. 가드 거부의 kind는 기록의 RefusalError 철자이고 교환 결과에는 받은 종류와 원문을 보존한다. 나머지 세부 근거는 directory와 사건 번호로 찾는다.
모니터 배치는 `session, sequence, at_ns, clock, readings, device?, console, issues?, lost` 순서다. console은 device에서 받은 줄이다. issues의 각 행은 `kind, role?, reading?, stream?, sequence?, previous?, detail?` 순서다. 빈 읽기는 read_unavailable과 역할·읽기·결과를 보낸다. unknown_stream은 모르는 구독, stream_order는 앞선 순번과 같거나 작은 순번, raw_item은 해석되지 않은 구독 항목 원문이다. 관측되지 않은 필드와 시각을 만들지 않는다.

팩 검사와 변경에는 다음 멤버 순서를 쓴다. 물음표 붙은 멤버는 해당 정보가 있을 때만 보낸다.

| 객체 | 멤버 순서와 값 |
|---|---|
| pack.manage | operation, folder, project?, interpreter?, expected?, confirmation?, revoke?, expected_digest?. operation은 inspect, install, enable, disable, develop 중 하나다. expected_digest는 꾸러미 PKX가 더했다 |
| 검사 결과 | pin, folder, place, state, inspection?, grant?, conflict?, digest_match?. place는 input, product, user, project다. state는 product, product_unverified, enabled, not_enabled, changed, development, unavailable이다. conflict는 conflict 또는 ambiguous_pin이다. digest_match는 꾸러미 PKX가 더했다 |
| digest_match | subject, digest. subject는 pack(폴더의 팩 다이제스트) 또는 archive(zip 파일의 SHA-256)다 |
| pin | id, version, digest |
| inspection | license, commands, transports, files, digest_exclusions, verification, sandbox, needs_interpreter |
| commands 원소 | program?, args. 인터프리터를 고르지 않았으면 program을 생략하고 각 인자를 따로 보존한다. |
| transports 원소 | driver, transport |
| files 원소 | path, digest. 선언한 파일 순서로 보낸다. |
| digest_exclusions 원소 | external_code, site_packages, interpreter, vendor_dll, equipment |
| verification 원소 | driver, capability, level. level은 declared 또는 self_simulation이다. |
| grant와 revoke | pin, development, interpreter?. 해제할 때는 화면이 본 grant 전체를 revoke로 돌려보낸다. |

팩 파일을 읽을 수 없는 경우 해당 폴더의 허용 기록이 있으면 state는 unavailable이고 inspection을 생략한다. 같은 폴더와 같은 허용인지 확인해 거둘 수 있다.

#### 기대 다이제스트 (꾸러미 PKX, [ADR 0060](../adr/0060-pack-install-ux-and-zip.md))

- **요청의 `expected_digest`(선택, 글).** 사람이 적은 다이제스트이고 꼴은 `sha256:`와 소문자 16진 64자리 하나다. 다른 꼴은 읽기와 쓰기가 모두 거부한다(`WireError`). 폴더면 팩 다이제스트, zip이면 그 파일 바이트의 SHA-256이다. 없으면 바이트가 앞과 같다. Rust: `PackAction::expected_digest: Option<String>`.
- **답의 `digest_match`(선택, 객체 `subject, digest`).** 요청이 기대 다이제스트를 실었고 엔진이 읽은 바이트가 그 값일 때만 있다. `subject`는 `pack` 또는 `archive`(모르는 철자는 값으로 남는다, `Known::Unrecognized`), `digest`는 그 값이다. 다르면 답이 아니라 거부다(호스트의 이유 `다이제스트 불일치: 기대 <값>, 실제 <값>`). Rust: `PackReport::digest_match: Option<DigestMatch>`, `DigestMatch { subject: Known<DigestSubject>, digest: String }`, `DigestSubject { Pack, Archive }`.
- **zip의 답.** 검사의 `folder`는 zip의 경로, `place`는 `input`이다. 설치의 답은 설치한 폴더의 검사이고 `digest_match`는 zip의 것이다.
- **손 기준.** [`fixtures/s10/control/pack-digest.transcript`](../../fixtures/s10/control/pack-digest.transcript): zip의 검사와 그 답(`archive`), 폴더의 설치와 그 답(`pack`). 다이제스트는 꼴만 맞춘 자리 표시 값이다. 시험: `tests/control`의 `a_stated_digest_and_its_match_cross_with_their_bytes`(줄마다 읽고 같은 바이트로 쓰기, 꼴이 아닌 값의 거부, 모르는 subject).

## 33. 5단계 끝에서 동결한 묶음 D와 제어 통로 추가분

묶음 D의 기준은 32절의 네 요청과 그 답이다. 기존 묶음 A~C의 판과 손 대화록은 그대로다. 아래 확인 범위는 각 통로에서 직접 관찰한 내용이다.

| 통로 | 손 기준 (`fixtures/s5/control/`) | 확인한 소비자와 경계 |
|---|---|---|
| `command.run`, `host.invoke`, `host.wait`, `host.record` | `command.transcript`, `bench-command.transcript`, `command-values.lines`, `command-checks.lines` | 제품 벤치 호스트와 감독한 코드 명령 자식이 한 실행 안에서 네 요청을 주고받는다. 호스트가 내보낸 역할과 답 번호, 실제 루프백의 읽기 바이트, 측정값·단위·원천, 주석에 측정 출처가 없는지를 검사한다. 관찰과 다른 출력을 측정이라고 답하면 거부한다. |
| `run.debug_start`, `run.debug_control`, `run.debug_changed` | `debug-session.transcript`, `debug-cycle.transcript`, `virtual-pause.lines` | 제품 클라이언트와 실제 시뮬레이션 엔진에서 호출 직전 중단, step-in, 낡은 토큰의 continue 거부, stop과 제어 EOF 뒤 기록 끝 상태를 관찰한다. 가져온 그룹에서 step-over·step-out과 실행 중 교체한 중단점의 새 토큰도 제품 경로에서 확인한다. pause·keep-paused·continue를 포함한 상태별 허용 조합은 순수 엔진·모델 표에서 검사한다. 벤치의 유지 기한은 주입한 엔진 시계로 확인한다. |
| `bench.observe`, `bench.monitor`, `bench.manual` | `observe.transcript`, `manual.transcript`, `manual-scope.transcript`, `manual-scope-options.transcript`, `manual-results.cases`, `manual.lines` | 상주 호스트의 구독 응답과 스트림, 배선 역할의 유휴 읽기·쓰기·거부, 직접 선택한 끝점의 한계와 기록을 실제 제어 통로에서 확인한다. 중단점에서의 수동 개입과 응답 유실은 엔진과 감독된 벤치 제어 시험에서 기록·장비 호출 수로 검사한다. |
| `pack.manage` | `pack-management.transcript` | 검사 응답 전체를 손 기준과 대조한다. 상주 호스트에 inspect·develop·disable을 보내 바뀐 해시·입력한 id·프로젝트 자리를 검사한다. install·enable의 저장 내용과 허용 해제는 제품 서비스와 scratch 파일시스템 시험이 근거다. |

실장비에서의 디버거 제어와 벤더 DLL·Python 인터프리터의 동작은 소유자 확인 필요다. 장비 검증 전 공개 프로토콜 안정 선언은 소유자 몫이다. 이후 선택 멤버나 메서드를 더할 때는 기존 바이트를 유지하고 새 손 기준과 소비자를 함께 등록한다.

### 모니터 배치의 흐름 제어 (33절, 판정 80.11)

벤치 제어를 요청한 연결에서 엔진은 확인되지 않은 bench.monitor 알림 하나만 보낸다. 소비자는 배치를 읽으면 흐름 차선의 알림 bench.monitor_credit에 session, sequence 순으로 받은 두 정수를 돌려준다. 다른 세대나 순번의 확인은 효력이 없다. 실행 진행 위치의 run.credit는 별개다. 엔진은 아직 보내지 않은 배치 여덟 개를 보관한다. 넘친 배치는 오래된 것부터 버리고 같은 세대의 다음 배치 lost에 그 배치와 앞서 누적한 유실 수를 더한다. 제어 응답과 끝 사건은 확인을 기다리지 않는다.

묶음 D에서 닫힌 부모의 콜백은 `rejected / parent_closed`다. 방향·몸·상관·용량 오류의 까닭은 `unknown_callback, invalid_parent, invalid_body, unknown_field, parent_mismatch, callback_pending, callback_limit`이다. 가드와 장비의 거부는 분류 철자나 장비가 보낸 원문으로 전한다. 실행 연결에서 initialize 다음의 첫 command.run은 rpc:2다. 손 기준의 남은 기한은 양의 ns를 ms로 올림하며, 측정 시간 구간은 실제 어댑터 시계를 쓴다.

계약 41 스냅샷 판 2의 정적 선언과 계산 응답 형식은 [지식 통로](hbs_knowledge_mcp.md)에 있다. 쪽 응답에는 정적 선언을 되풀이하지 않는다.

계약 41·42의 전송 멤버도 소유한다. knowledge::project는 대화의 논리 선언을 뽑고 static_input은 정적 검사의 선언을 복원한다. calculation은 계획 투영과 진단을 도구 결과로 쓴다. acp 모듈은 메시지의 메서드·필드와 확장 메타를 소유한다.

#### 지식 정적 입력의 보호 선언 (FX-D26, FR 판정 99의 판단 D-26)

`static_input.devices`의 원소에 선택 멤버 `protections`를 더했다. 타입의 그룹이 지키는 것의 선언(`hbs_catalog.md` 16.5.1절)을 버리지 않고 실어, 지식 서버가 복원한 `DeviceType`이 그것을 갖는다.

- 꼴: 선언한 그룹마다 `{"group":"<그룹>","protects":<보호>}`, 그룹의 파일 차례. `<보호>`는 `"hardware"`이거나 `{"watchdog":{"armed":{"reading":"<읽기>","field":"<필드>","word":"<낱말>"}}}`이고, 무장 상태를 선언하지 않은 워치독은 `{"watchdog":{"armed":null}}`이다. 예(제품 std 0.6.0의 `supply@1`): `"protections":[{"group":"protection","protects":"hardware"},{"group":"watchdog","protects":{"watchdog":{"armed":{"reading":"watchdog_state","field":"state","word":"armed"}}}}]`. 멤버는 `streams` 뒤, 원소의 마지막이다.
- 선언한 그룹이 없는 타입에는 멤버를 쓰지 않는다. 그래서 그런 원소의 바이트와 손 기준(`fixtures/s6/knowledge/*-v2.json`)은 그대로다. 멤버가 없는 원소는 선언 없음으로 읽는다(이 멤버 전에 쓴 판 2 스냅샷도 읽힌다). 스냅샷 판(`snapshot_version` 2)은 그대로다: 선택 멤버 하나를 더한 넓힘이고, 스냅샷은 대화마다 같은 빌드가 쓰고 읽는다. 모르는 멤버는 지금처럼 거부한다.
- 시험: `tests/knowledge`의 `the_static_input_carries_what_a_group_protects`(손으로 쓴 멤버 글과의 대조, 복원한 supply의 선언, 선언 없는 레지스트리에는 멤버가 없음). 정책 `tools/policy/wire-keys.txt`에 `protections`, `protects`를 더했다(JSON 키로는 이 크레이트에만).
- `hbs_knowledge_mcp.md`의 「지식 판 2의 멤버」 표의 `devices` 행과 그 아래 「판 2의 넓힘」 문단이 이 멤버를 적는다(수정 회차 1, 주도 세션의 판정: 판 2의 넓힘).

#### 지식 계산의 사람의 줄 (FX-ASK2 회차 1)

`calculation`(`plan` 도구의 `timeline`)이 사람의 줄을 쓴다. 그 앞에는 `ask`, `operator`의 투영이 모르는 갈래로 떨어져 `{"kind":"unknown"}`이었다.

- 꼴: `ask` 줄의 item은 `{"kind":"ask","length":<길이>}`, `operator` 줄의 item은 `{"kind":"operator","length":<길이>}`다. 글(질문, 지시)은 싣지 않는다: 다른 item처럼 투영이 가진 것만 쓰고, 글은 같은 응답의 `plan` 문자열에 있다.
- `<길이>`는 늘 `{"unknown":"person"}`이다(`hbs_plan::LengthUnknown::Person`): 사람이 답하면 끝나므로 계획이 길이를 모른다. 0이나 `"action"`, `"until"`로 쓰지 않는다.
- 기존 철자(`{"nanoseconds":n}`, `{"unknown":"action"}`, `{"unknown":"until"}`, `{"unknown":"slot","slot":n}`)와 다른 item의 바이트는 그대로다. 스냅샷 판(`snapshot_version` 2)도 그대로다: 응답의 넓힘이고 스냅샷의 멤버는 바뀌지 않는다. 새 JSON 키는 없다(`kind`, `length`, `unknown`은 있던 키다).
- 시험: `hbs_knowledge_mcp`의 `queries::calculation::the_timeline_gives_a_person_line_the_length_of_the_person_s_answer`.

#### 지식 계산의 슬롯 (꾸러미 SLOT-N1, 판정 J177)

`calculation`이 투영의 슬롯(`hbs_plan.md`의 「SLOT-C」)을 쓴다.

- `step` item에 키 `slot`이 선다: 슬롯이 없으면 `null`, 있으면 `{"length":<길이>,"anchor":"start"|"grid","from":<길이>,"marks":[<표식>…]}`. `from`은 사슬의 첫 슬롯의 시작에서 이 슬롯의 시작까지다. 표식은 창의 표식과 같은 꼴이다.
- 표식의 `mode`에 두 꼴이 더해진다: 순서 기대의 k번째 줄 `{"kind":"ordered","ordinal":k}`(머리 줄이 1, 창의 순서 기대도 이 꼴), 끝 읽기 `{"kind":"end_read"}`.
- 다른 item과 표식의 바이트는 그대로다. 스냅샷 판도 그대로다. 새 JSON 키는 `slot`의 객체 안 `from`이고(`slot`, `length`, `anchor`, `marks`, `kind`는 있던 키, `ordinal`은 SLOT-C가 `wire-fields.txt`에 둔 이름이다) 흔한 낱말이라 `wire-fields.txt`에 더하지 않았다.

## FR 수정 FX-CLI (판정 96, 묶음 C의 더하기)

**제어 오류의 이유(FR-FNB-3).** `control::ErrorData`에 선택 멤버 `reason`을 더한다: `data:{kind, detail?, reason?:{en, ko}}`(`ErrorReason { english, korean }`). 호스트는 종류와 `detail`의 철자가 까닭을 말하지 못하는 거부(팩 요청의 거부, 철자가 없는 PC 저장소 호스트 거부, 그 밖의 `bench_request_refused`)에 자기 설명을 영어와 한국어로 싣는다. 파일·장비·시스템에서 받은 값은 두 글에 받은 그대로다. 수신자는 창의 언어의 글을 보인다. 이유가 없는 답의 바이트는 그대로다. 손 기준: `tests/control`의 오류 몸 대조. 정책 `tools/policy/wire-keys.txt`에 `en`, `ko`를 더했다.

**`WireError`의 `Display`(FR-ALL-18).** 제품 기본 언어인 영어다(`Expected a JSON object`, `Duplicate key: <key>`, `Missing member: <field>`, `Invalid member type: <field>`). 언어를 고른 호스트는 갈래를 스스로 옮긴다. 뒤에 바뀜: 언어를 고른 호스트는 `WireError::message_in(lang)`으로 그 언어의 글을 받는다. `Display`의 바이트는 그대로다(끝의 「꾸러미 FU-LANG: `WireError`의 두 언어 글」, 꾸러미 FU-LANG, main `80c44b1`).

## FR 수정 FX-CLI3 (묶음 C의 더하기)

**시작 거부의 두 언어 글(FX-CLI 요청 4, FX-CLI2 요청 2).** `control::NotStarted`에 선택 멤버 `words: Option<Box<ErrorReason>>`를 더한다. 전송 꼴은 `message` 뒤의 `reason:{en, ko}`이고, 오류 답의 `data.reason`(위 「FR 수정 FX-CLI」)과 같은 꼴이며 읽기·쓰기도 같은 코덱이다. `message`는 지금처럼 엔진이 쓴 한국어 글이고 `reason`은 같은 글의 영어와 한국어다. 수신자는 창의 언어의 글을 보인다.

- 엔진은 거부의 `kind`와 `data`가 까닭을 다 말하지 못하는 `usage`와 `load`에 `reason`을 싣는다. `digest_mismatch`(경로와 두 다이제스트)와 `busy`(실행)는 `data`가 까닭을 말하므로 싣지 않고, 그 바이트(`c_digest`)는 그대로다. 글의 표는 `hbs_cli.md` 22.5절의 「시작 거부의 글」이다.
- 읽기: `reason`이 없으면 `None`이다. 있으면 객체이고 `en`과 `ko`가 모두 글이어야 한다. 하나가 없으면 `Missing`, 객체나 글이 아니면 `WrongType`이다. 그 안의 다른 멤버는 버리지 않고 모르는 멤버(`reason.<이름>`)로 알린다. 모르는 `kind`의 거부에도 같은 규칙이다.
- 가림(25.4절)은 바뀌지 않는다. `reason` 안의 글은 `message`처럼 그대로 대조한다.
- 손 기준: `tests/control`의 `all_control_bodies_match_independent_hand_bytes`(`load` 거부와 `reason`의 바이트, `reason` 없는 `busy`의 바이트)와 `the_words_of_a_refused_start_are_both_languages_or_nothing`. 키 `reason`, `en`, `ko`는 이미 `tools/policy/wire-keys.txt`에 있다.

## FX-STOP: 기록 판 2의 줄 (판정 96, D-1, FR-FNB-13)

기록 형식의 계약 변경이다(`hbs_record.md`의 "기록 판 2" 절). `RECORD_VERSION`은 2이고 쓰는 쪽은 머리의 `record`에 2를 쓴다. 판 1의 줄은 바이트가 그대로다. 읽기(`decode_line`)는 줄마다 읽으므로 판을 보지 않는다: 판 1 기록에 판 2의 줄이 서면 접기가 `Misplaced`로 거부한다.

| `k` | `n`과 `source` 사이의 멤버, 이 차례 | 규칙 |
|---|---|---|
| `stop` | `kind`, `step`?, `at`, `clock` | `kind`는 `stop` 또는 `second_stop`(`StopKind`). 다른 철자는 `WrongType { field: "kind" }`. `step`은 위치가 없으면 없다. `at`(ns)과 `clock`은 언제나 있고, 없으면 `Missing` |
| `not_run` | `step`, `title`, `reason` | `reason`은 `NotRunReason`의 철자다: FX-STOP 때 `stopped`, FX-ENG4가 다른 끝의 철자를 더했다(8.2절). 다른 철자는 `WrongType { field: "reason" }`. 빈 `title`은 읽기가 `WrongType { field: "title" }`, 쓰기가 `Unencodable`이다 |

`control_lost`의 `reason`에 `protocol_fault`를 더한다(`ControlLoss::ProtocolFault`). 멤버의 차례는 그대로다.

손 바이트(실제 기준):

```text
{"k":"stop","n":7,"kind":"stop","step":{"in":"sha256:7777…","line":12,"path":["file","test:1"]},"at":5,"clock":"virtual","source":"simulated"}
{"k":"stop","n":8,"kind":"second_stop","at":9,"clock":"virtual","source":"simulated"}
{"k":"not_run","n":9,"step":{"in":"sha256:7777…","line":20,"path":["file","test:2"]},"title":"Output is off","reason":"stopped","source":"simulated"}
{"k":"control_lost","n":10,"reason":"protocol_fault","at":9,"clock":"engine","source":"bench"}
```

`tools/policy/wire-fields.txt`에 줄 종류 `not_run`을 더했다. 멤버 이름(`kind`, `step`, `at`, `clock`, `title`, `reason`)은 이미 `wire-keys.txt`의 일반 이름이다. 시험: `tests/stop_lines/`(손 바이트의 읽기와 쓰기, 없는 꼴의 거부), `tests/pin/`(기록 판 2).

## AI 조작 (계약 59, ADR 0045)

### 조작 통로의 몸 (`hbs_wire::operate`)

표, 통로의 메시지, MCP 몸의 꼴은 [`hbs_control_mcp.md`](hbs_control_mcp.md)의 3, 6, 7절이 원문이고, 이 모듈이 그 이름의 유일한 자리다(설계 11장 규칙 5). 표면은 그 문서의 10절이다.

- **진짜.** 상수(`TOOL_COUNT` 35, 통로의 메서드 철자 `METHOD_HELLO`, `METHOD_REQUEST`, `METHOD_WITHDRAW`), `Grade`, `OPERATIONS`(동작 이름, 등급, 영어 설명, 표의 차례), `spec_named`, `Operation::{index, spec, name, grade}`, `Approval::{as_str, of_record}`, `Refusal::as_str`, `Outcome::{card, is_error, kind}`, `OutcomeKind::{ALL, as_str}`(서버가 짓는 `channel_closed` 포함). 소스 안 시험 `operate::tests::every_row_is_one_operation_and_names_are_unique`: 서른다섯 갈래의 값 하나씩을 손으로 쓴 이름·등급의 대응(갈래마다 팔이 있는 `match`)과 견주고, 행마다 갈래가 하나인지 본다. 계약 꾸러미 AIC-C가 넣었다.
- **코덱(구현 꾸러미 AIC-W).** 골격의 `NotInThisStage`는 없다. 모두 진짜다. 멤버는 계약 59의 표 차례, 흰 칸 없음, 읽을 때 겹친 키·모르는 멤버(`additionalProperties: false`와 같은 뜻)·꼴이 틀린 값·값 자리의 빈 글은 원인과 함께 거부한다. 쓰는 것은 다시 읽어 같은 값이 되는 것뿐이다(아니면 `Unencodable`).
  - **표**(6.2): `Ticket::{encode, decode}`. 읽기의 차례: UTF-8·JSON 객체·겹친 키(`Wire`), 판(`TicketVersion(n)`, 다른 멤버를 보기 전), 모르는 멤버(`UnknownMember`), 없는 멤버·꼴(`pipe`는 `PIPE_PREFIX`와 소문자 hex 32자, `secret`은 소문자 hex 64자: `Wire(WrongType)`), 마지막으로 `encode`가 쓰는 한 꼴(멤버 차례, 흰 칸 없음, 한 줄과 LF 하나)이 아니면 `NotCanonical`.
  - **통로의 줄**(6.3, 6.4). 서버가 쓰고 앱이 읽는 것: `encode_channel_message`(인사, 요청, 철회), `encode_request`(요청 하나), `decode_channel_line`. 앱이 쓰고 서버가 읽는 것: `encode_outcome`, `encode_hello_reply`(`{"protocol":1}`), `encode_channel_fault`(첫 메시지의 거부 셋 `ChannelFault::{TicketRefused, ProtocolUnsupported { supported }, HelloRequired}`: -32030, -32031과 `data.supported`, -32032. 읽지 못한 줄에는 `"id":null`), `decode_reply_line`(`ChannelReply::{Greeted, Answered, Refused}`), `decode_outcome`(결과 객체 하나). 줄의 envelope는 이 모듈이 쓴다: `jsonrpc`, `id`, 그다음 `method`와 `params` 또는 `result` 또는 `error`(손 기준의 차례. `hbs_rpc`의 키 정렬이 아니다. `knowledge::mcp`의 `success`·`failure`와 같은 꼴). 줄 한도는 `CHANNEL_LINE_BYTES`(LF 뺌)이고 넘는 줄은 읽지도 쓰지도 않는다(`LineTooLong`). 요청 id는 6.3의 꼴 `op:<n>`만 읽고 쓴다(`n`은 1부터, 앞 0 없음, 64비트. `RequestId::{nth, is_well_formed}`). 철회에는 id가 없다. 인사는 판과 비밀이 무엇이든 읽는다: 판단은 앱이 한다(6.3). 모르는 메서드는 `UnknownMethod`, 표에 없는 동작은 `UnknownTool`이다. 서버가 읽는 답의 결과 객체는 `encode_outcome`이 쓰는 한 꼴이어야 한다(`NotCanonical`): 그래서 서버가 다시 쓴 도구 결과의 글이 앱이 보낸 바이트 그대로다(6.5). `facts`는 받은 글 그대로 지닌다.
  - **MCP 몸**(6.5, 6.6): `initialize`(계약 41의 협상과 검사, `serverInfo`는 `SERVER_NAME`과 서버의 판, `instructions`는 `INSTRUCTIONS`), `tool_list`(인자 표 하나에서 짓는 닫힌 스키마), `operation_of_tool_call`(`name`, `arguments`(없으면 빈 객체), 계약 41의 `_meta`. 이름을 인자보다 먼저 본다), `tool_result`, `channel_closed_result`(서버가 짓는 결과), `ServerFault::{TicketUnavailable, GreetingRefused, ChannelUnavailable, RequestIdTooLong}`의 `fault()`(-32020 `ticket_unavailable`, -32021 `channel_unavailable`, -32600 `request_id_limit`, 모두 `data.detail`), `tool_call_fault`(-32602 `unknown_tool`과 이름, 그 밖은 `invalid_params`), `check_mcp_id`(MCP 요청 id의 JSON 글이 `MCP_ID_BYTES` 256바이트를 넘으면 `RequestIdTooLong`: 서버가 앱에 보내기 전에 `failure(None, …)`로 거부한다, 수정 회차 1의 W4). `MCP_LINE_BYTES`는 에이전트 쪽 MCP 줄의 한도(`hbs_rpc::MAX_LINE_BYTES`의 수)다. 오류 줄과 응답 줄은 `knowledge::mcp::{failure, success}`가 쓴다. 서버가 앱에 넘기는 `arguments`는 읽은 `Operation`을 다시 쓴 것이다: 표의 차례, 없는 선택 멤버는 쓰지 않음, `debug`는 참일 때만(`false`는 3.3의 기본값이다).
  - 철자: `RecordFormat`, `LookSetting`, `RunTargetChoice`, `DebugAction`에 `ALL`, `SPELLINGS`, `as_str`, `parse`. `Approval`, `Refusal`, `OutcomeKind`에 `parse`(앞의 둘은 `ALL`도).
  - `OperateError`: `Wire(WireError)`, `UnknownMember(경로)`, `UnknownTool(이름)`, `UnknownMethod(메서드)`, `TicketVersion(n)`, `NotCanonical`, `LineTooLong { bytes }`. `Display`는 영어다(서버의 고정 글, 7절): 서버가 `data.detail`과 진단에 쓴다.
- **사실(`facts`, 구현 꾸러미 AIC-W).** 동작마다의 결과 객체(3절의 "결과" 칸, 7절의 꼴)를 타입 있는 입력 `Facts`(동작마다 갈래 하나, 이름은 동작의 갈래와 같다)로 짓고, `performed(operation, card, approval, facts)`가 결과를 낸다. 조립은 입력을 모델 스냅샷에서 채운다. 이름은 이 모듈에만 있다.
  - 입력은 모르는 값을 값으로 받지 않는다(7절): 글은 `Text`(빈 글이 아니다), 줄과 턴은 0이 아니다(`NonZeroU32`, `NonZeroU64`), 모델이 모를 수 있는 자리는 그렇다고 말한다(칸이 적은 `null`, `Choice::{Chosen, Unavailable, NotChosen}`, `Fact::{Known, Unavailable, Unknown}`가 `{"unavailable": 글}`·`{"unknown": 글}`). 화면의 글은 두 언어의 짝이고 빈 글이면 쓰지 않는다. 상태 낱말은 `Word`(`spelling`이 있으면 `{"spelling","en","ko"}`, 없으면 짝만, 모르는 철자는 `Word::unrecognized`: `이 버전이 모르는 값 {철자}`).
  - 가림(7절): 어떤 입력에도 벤치 파일의 주소, 시리얼, 신원, 배선, 호스트 이름의 자리가 없다. `bench_discover`는 `found`(수)만, `list_benches`의 장비는 `name`, `type`, `driver`만이다.
  - `performed`는 사실이 그 동작의 것인지(`Facts::index`), 승인이 등급과 맞는지(조회와 안전 쪽은 `none`만, 나머지는 `none`이 아님)를 보고, 결과를 싣는 두 줄이 어떤 id에도 한도 안에 들게 한다: 앱의 답 줄(가장 긴 `op:18446744073709551615`, `CHANNEL_LINE_BYTES`)과 서버의 MCP 답 줄(결과 글을 이스케이프해 실은 `tool_result`를 계약 41의 envelope로, id의 몫은 `MCP_ID_BYTES`, `MCP_LINE_BYTES`. 수정 회차 1의 W4). 넘으면 목록을 줄인다: `list_tests`와 `get_diagnostics`는 앞에서부터 든 만큼과 `truncated: true`(`list_tests`는 테스트 하나를 한 항목으로, 테스트 없는 파일과 읽지 못한 파일을 한 항목으로 센다), `list_records`와 `get_record`는 짧은 쪽과 그 `next_offset`(쪽으로 주는 결과에는 `truncated`가 없다, 수정 회차 1의 W3). 줄일 쪽이 없는 사실(그 밖의 동작)이 넘거나 빈 쪽도 넘으면 `LineTooLong`이다. 쪽의 한도(`RECORD_PAGE`, `TEST_PAGE`)를 넘거나 전체를 지나는 쪽은 `Unencodable`이다.
  - 칸의 읽기(이 꾸러미가 고르고 주도 세션이 받아 계약 59의 3·7절에 적었다, 수정 회차 1의 W2): 늘 있는 목록 멤버의 "글"은 짝의 목록이다(`get_diagnostics`의 `not_run`, `list_packs`의 `problems`. 빈 목록은 없음). 읽지 못한 테스트 파일은 `"tests":[]`와 `unreadable`이다. `list_benches`의 `unreadable`은 `list_profiles`와 같은 `{"path","reason"}`의 목록이다. `get_record`의 `flags`는 머리의 철자 목록이다. `list_records`의 `started_utc`·`target`·`started_by`는 읽지 못한 기록에서 모를 수 있어 `Fact`다. 진단의 `line`과 `column`은 1부터(`NonZeroU32`), 증거의 `value`와 `unit`은 `Option<Text>`다.
  - `get_run`(수정 회차 1의 W1): `Facts::GetRun(Option<RunFacts>)`. `None`은 `"run":null`이다. `RunFacts`의 `verdicts`는 `Option<Vec<VerdictCount>>`(`{"verdict": Word, "count": NonZeroU64}`, 판정 축의 차례로 준 대로, 0은 받지 않음, 기록이 없으면 `None`, 테스트가 없는 기록은 빈 목록), `person.left`는 `TimeLeft::{Seconds(내린 정수 초), Unavailable(글)}`(`{"seconds":n,"clock":"engine"}`), `position`은 `Option<Vec<Frame>>`(빈 틀 목록은 `Unencodable`), `halt`는 `Halt`, `selection`은 `RunSelection`.
- **수정 회차 1의 사실 타입(판정 G1·G3·G4·G6).** `RecordTest::evidence: Vec<Words>`(결과 보기의 증거 행 글, `Evidence` 타입 지움), `PackFact`의 `levels`와 `CapabilityLevel` 지움, `DeviceFact`의 `device_type` 지움(멤버 `type` 없음), `Facts::SetBreakpoint`의 `state` 대신 `stops_at: Fact<Option<NonZeroU32>>`(줄, `null`, `{"unavailable"}`, `{"unknown"}`). `list_packs`의 도구 설명은 `Look: the packs with their places and states.`이다(손 기준 `look.operate`의 `tools/list` 답을 손으로 고침). 시험: `facts::the_facts_of_every_operation_are_the_columns_members_in_order`(`stops_at`의 셋, 증거 글, 판정 없는 팩, 타입 없는 장비).
- **사실 타입의 넓힘(계약 변경 꾸러미 AIC-F).** 화면의 같은 값을 싣는 자리 셋이다. 손 기준 `look.operate`의 `get_state` 답 줄 둘에 `"documents_outside":0`을 손으로 더했다(그 밖의 바이트는 그대로).
  - `StateFacts::documents_outside: u64`: 프로젝트 밖 파일의 열린 탭의 수. `documents` 뒤의 멤버 `documents_outside`다. 경로는 싣지 않는다(판정 AIC-P 회차 3의 요청 4).
  - `Halt::line: Option<NonZeroU32>`: 엔진이 줄 없이 알린 멈춤은 `"line":null`이다(실행 패널의 띠는 그때 상태만 보인다).
  - `TestEntry::tags: Fact<Vec<Text>>`: 태그를 알 수 없는 테스트(줄 하나를 파서가 타입 짓지 못함)는 `{"unknown": 글}`이다. 빈 목록으로 쓰지 않는다(7절).
  - 시험: `facts::an_unknown_value_is_never_written_as_a_value`(`documents_outside`의 자리와 수), `get_runs_facts_are_the_columns_members_in_order`(줄 없는 `halt`), `the_facts_of_every_operation_are_the_columns_members_in_order`(알 수 없는 `tags`).
- **테스트 목록의 쪽과 큰 단독 항목(꾸러미 BB2-FIX-FN, 리뷰 FU3 A-F5·D-F1이 적으라고 한 표면).**

  ```rust
  pub struct TestListPage { /* 비공개 */ }
  impl TestListPage {
      pub fn new(card: u64) -> Result<TestListPage, OperateError>;
      pub fn file(&mut self, path: Text, basis: Basis, unreadable: Option<Words>) -> Result<bool, OperateError>;
      pub fn test(&mut self, test: TestEntry) -> Result<bool, OperateError>;
      pub fn finish(self) -> TestsFacts;
  }
  ```

  - `TestListPage`는 `list_tests`의 사실을 파일과 테스트를 하나씩 받으며 짓는다. 항목마다 마지막 답과 같은 JSON 글로 한 번 재고, 두 답 줄(7절의 크기, 가장 긴 id)의 길이를 더해 간다. 더해도 들면 `true`, 처음 넘으면 `false`이고 부르는 쪽은 거기서 멈춘다. 넘은 그 항목은 남긴다: `performed`가 보통의 줄임으로 그 앞까지와 `truncated: true`를 쓴다. 테스트는 마지막 파일이 읽힌 파일일 때만 받는다(아니면 `Unencodable`). 조립은 탐색의 차례로 파일과 그 테스트를 넣는다. 그래서 프로젝트가 아무리 커도 사실은 한도 근처까지만 짓는다(BB2-FN F4: 조회를 배경 실행기에서, 한도까지만).
  - **큰 단독 항목(`operate/fact_page.rs`, BB2-FN F3).** 쪽의 첫 기록이나 테스트 하나가 그것만으로 줄 한도를 넘으면 그 하나를 단독으로 보낸다: 긴 글은 문자 경계에서 줄이고 끝에 `…`를 붙이며, 줄인 목록은 원래 개수를 `<필드>_count`로 알리고, 결과에 `truncated: true`가 붙는다. `total`은 그대로이고 `next_offset`은 그 항목 뒤다. 그래서 다음 쪽은 언제나 앞으로 간다.
  - **빈 쪽(리뷰 FU3 C-F20).** `list_records`와 `get_record`의 쪽이 비었는데 그 `offset`이 전체보다 앞이면 `Unencodable`이다(`next_offset`이 제자리를 가리켜 에이전트가 같은 쪽을 다시 묻게 된다). 끝의 빈 쪽은 끝이다. 시험: `facts::facts_and_approval_must_be_the_operations`.
- **시험**(`tests/operate/`): `ticket`(손 기준의 읽기와 쓰기, 거부 열다섯), `channel`(모든 `p>` 줄의 읽기와 같은 바이트의 쓰기, 손으로 친 값, 손 값으로 쓴 앱의 답이 손 기준의 줄임, 모든 `p<` 줄을 서버 쪽에서 읽고 다시 씀과 종류 열셋, 거부), `tools`(도구 목록과 악수의 바이트, 모든 `tools/call`이 손 기준의 요청이나 오류가 됨, 모든 도구 결과가 앱의 결과 바이트임, 서른다섯 동작의 손 사례 표, 손 기준 스키마의 속성마다 거부), `facts`(손 기준의 `performed` 답 열하나 모두를 손 입력으로 지음, 서른넷 동작의 사실 바이트, `get_run`의 손 사례 넷, 모르는 값, 승인과 동작의 맞음, 가림), `bound`(한도를 넘는 결과의 쪽 줄임과 그 최대성, 이스케이프가 많은 결과가 MCP 답 줄에 맞춰 줄어듦, MCP 답 줄만 넘는 결과는 쓰지 않음, 줄일 수 없는 사실), `tools`의 MCP id 한도(256바이트는 받고 257바이트는 손으로 쓴 -32600 줄).

### 시작한 쪽: `run.start`의 `requested_by`와 머리의 `started_by`

25.1.1절의 시작 몸(디버그 시작의 안쪽 `start`도)에 선택 멤버 `requested_by`를 더한다. 멤버 차례의 맨 뒤다: `…, monitor?, images?, real_time?, requested_by?`. 묶음 C의 자라는 규칙이고(`interfaces.md` 5장) `CONTROL_PROTOCOL`은 그대로다. 멤버가 없는 시작은 앞 판과 같은 바이트다. 앱은 AI 조작이 시작하는 실행에만 이 멤버를 싣는다: 사람의 시작은 지금 바이트 그대로다.

| 꼴 | 뜻 |
|---|---|
| `{"by":"agent","agent":"claude" \| "codex" \| "copilot","approval":"asked" \| "kind_allowed" \| "without_approval"}` | 대화의 AI 조작이 시작했다. `approval`은 그 카드의 승인. `by`는 지금 `agent` 하나이고, 다른 시작한 쪽이 생기면 더하는 자리다 |

- 타입은 `hbs_record::started_by::StartedBy`다(`PersonReply = hbs_record::OperatorAnswer`와 같은 꼴). 읽기는 모르는 철자를 원문으로 지닌다(`Known`). 아는 철자를 모르는 것으로 지닌 값은 쓰지 않는다.
- 엔진은 받은 값을 기록 머리의 선택 멤버 `started_by`에 같은 꼴로 쓴다. 머리 멤버 차례의 맨 뒤(모든 줄의 끝 멤버 `source` 앞)다. 명령줄 `hbs run`과 `requested_by`가 없는 시작은 그 멤버를 쓰지 않는다. 기록 판은 4 그대로다(8절과 `hbs_record.md`의 「시작한 쪽」). 기준 기록을 견줄 때 가리지 않는다(실행마다 달라지는 값이 아니다).
- 가림: 25.4절의 대화록 가림에 더할 것이 없다(값이 실행마다 같다).
- 손 기준: [`fixtures/s10/control/agent-start.transcript`](../../fixtures/s10/control/agent-start.transcript)(`hbs-transcript 1 control`: initialize, `monitor`와 `requested_by`가 든 시뮬레이션 시작, started, finished, shutdown), [`fixtures/s10/control/agent-started.run.jsonl`](../../fixtures/s10/control/agent-started.run.jsonl)(머리에 `started_by`가 든 판 4 기록. `fixtures/s9/operator/answered.run.jsonl`의 머리에 멤버 하나를 손으로 더했다). 앞 대화록과 기록의 바이트는 그대로다.
- Rust(구현 꾸러미 AIC-R): `control::Start::requested_by: Option<Known<StartedBy>>`(디버그 시작의 안쪽도 같은 `Start`), 머리의 `Header::started_by: Option<StartedByRecord>`(`hbs_record`). `control`이 `hbs_record::started_by`의 `StartedBy`, `AgentName`, `AgentApproval`을 다시 내보낸다(`PersonReply`와 같다). 두 멤버는 한 읽기와 한 쓰기(`line_read`·`line_write`의 `started_by`)를 쓴다.
  - **읽기.** 멤버는 객체다. `by`(글)를 먼저 본다. `agent`이면 `agent`와 `approval`(글)을 읽는다. `by`, `agent`, `approval` 가운데 하나라도 이 판이 모르는 철자면 멤버의 JSON 글을 받은 그대로 지닌다(`Known::Unrecognized`, 머리는 `StartedByRecord::Unrecognized`). 그때 그 안의 멤버는 모르는 멤버로 알리지 않는다(글이 다 지닌다). 객체가 아니면(`null`, 글) 그 멤버의 `WrongType`, `by`·`agent`·`approval`이 없으면 그 `Missing`, 글이 아니면 그 `WrongType`이다. 머리에서 빈 객체 `{}`는 다른 `?` 멤버처럼 `WrongType`이다. 이 판이 읽는 값 안의 모르는 멤버는 다른 자리처럼 경로로 알린다(`requested_by.card`).
  - **쓰기.** 이 판이 읽는 값은 `by`, `agent`, `approval`의 차례다. 시작에서는 `real_time` 뒤 맨 끝, 머리에서는 `bench` 뒤(줄의 `source` 앞) 맨 끝이다. 받은 글로 지닌 값은 그 글을 다시 읽어 같은 `Unrecognized`가 될 때만 그대로 쓴다: 이 판이 읽는 값의 글, 객체가 아닌 글, 꼴이 틀린 글, 앞뒤 흰 칸이 붙은 글은 쓰지 않는다(`Unencodable` 또는 그 읽기의 오류).
  - 시험: `tests/control/requested_by.rs`(손 대화록 `agent-start.transcript`의 시작이 읽혀 같은 바이트로 쓰임, 멤버를 뺀 시작은 앞 판의 바이트, 에이전트 셋과 승인 셋의 철자와 자리, 디버그 시작의 안쪽, 모르는 철자의 원문, 꼴이 틀린 멤버의 거부, 아는 값을 원문으로 쓰지 않음), `tests/started_by/`(손 기록 `agent-started.run.jsonl`의 읽기와 바이트 왕복과 가림, 원천 기록 `answered.run.jsonl`과 같은 머리·줄·접기·종료 코드, 판 1~3의 머리의 `Misplaced { n: 0 }`, 아홉 값의 철자, 모르는 철자의 원문과 접기, 꼴이 틀린 멤버의 거부, 멤버 없는 머리는 그 바이트 그대로).
- 정책: `tools/policy/wire-fields.txt`에 `started_by`, `requested_by`, 통로의 메서드 셋(`operate.hello`, `operate.request`, `operate.withdraw`), 동작 이름 서른다섯, 통로와 결과의 철자(`ticket_version`, `engine_run`, `could_not_perform`, `turn_cancelled`, `no_turn`, `conversation_closed`, `armed_by_person`, `confirmed_by_person`, `channel_closed`, `ticket_refused`, `ticket_unavailable`, `channel_unavailable`, `hello_required`)를 더했다(꾸러미 AIC-C, 수정 회차 1에서 `install_pack`과 `already_armed`를 빼고 `new_project`, `bench_discover`, `bench_close`, `confirmed_by_person`을 더했다). `by`, `agent`, `approval`, `outcome`, `card`, `facts`, `reason`, `secret`, `pipe` 같은 흔한 이름과 `hbs_record`가 쓰는 철자(`asked`, `kind_allowed`, `without_approval`, `claude`, `codex`, `copilot`)는 더하지 않았다(주도 세션이 병합 뒤 `wire-keys.txt`에 정한다).

## 꾸러미 FU-LANG: `WireError`의 두 언어 글

판정 96 9절이 보류한 일(꾸러미 FX-UI2d 요청 3)이다. 전에는 `WireError`의 글이 영어 `Display`뿐이라 쓰는 쪽이 따로 말했다: `hbs_cli`는 갈래마다 두 언어로 지었고, `hbs_runs`와 `hbs_view_monitor`는 자기 언어의 머리 뒤에 고장의 `Debug` 철자(`NotObject`, `Missing { field: "step" }`)를 붙였다.

- **표면.** `impl WireError { pub fn message_in(&self, lang: hbs_schema::language::Language) -> String; }`. 넓힘이다: 전송 필드 이름, 몸과 기록 줄의 바이트, 갈래, `Display`는 그대로다. 기록과 로그가 `Display`의 바이트를 쓸 수 있다.
- **글.** `hbs_cli`가 기록 줄의 `<까닭>`에 쓰던 글이 기준이다(`hbs_cli.md` 8.3절). 키, 멤버 이름, `detail`은 코덱의 것을 두 언어에 쓴 그대로 넣는다.

| 갈래 | English | 한국어 | `Display` |
|---|---|---|---|
| `NotObject` | `Expected a JSON object` | `JSON 객체가 아니다` | 영어 글과 같다 |
| `DuplicateKey { key }` | `Duplicate key: <key>` | `같은 키가 둘이다: <key>` | 영어 글과 같다 |
| `Missing { field }` | `Missing member: <field>` | `멤버가 없다: <field>` | 영어 글과 같다 |
| `WrongType { field }` | `Invalid member type: <field>` | `멤버의 꼴이 다르다: <field>` | 영어 글과 같다 |
| `Unencodable { detail }` | `Unsupported value: <detail>` | `쓸 수 없는 값: <detail>` | `<detail>`뿐이다 |

- **쓰는 쪽.** `hbs_cli`의 `text::line_fault_in`은 `message_in`을 부른다(글은 전과 같다). `hbs_runs`의 기록 줄이 아닌 줄의 이유는 `<n>행 · 기록 줄이 아님(<글>)` / `Line <n> · Not a record line (<words>)`이다(`hbs_runs.md`). `hbs_view_monitor`의 보낼 수 없는 값(`form.rs`의 `unsendable`)은 아직 `Debug` 철자다: 같은 때 꾸러미 FU-RUN이 그 파일을 고치고 있어 이 꾸러미의 범위 밖이다.
- **시험.** `tests/fault_words/`: 다섯 갈래의 두 언어 글을 손으로 쓴 글과 견준다(`each_fault_has_its_words_in_both_languages`). 다섯 갈래의 `Display`가 전의 바이트임을 본다(`the_english_display_keeps_its_bytes`).

## P2-C: 로컬 벤치 층, 실행 묶음, 계산 출력 (계약 변경 P2-C, ADR 0057·0058·0059)

2단계 개선의 전송 몫이다. 묶음 C(엔진 제어)와 묶음 D(코드 명령)의 더하기이고 기록 줄은 판 5다. 앞 판의 요청·답·줄은 바이트 그대로 같은 값으로 읽히고, 새 멤버를 쓰지 않는 몸은 앞 판과 같은 바이트를 쓴다. `CONTROL_PROTOCOL`과 장비 프로토콜 판(`PROTOCOL`)은 1 그대로다.

### 엔진 제어: 벤치의 로컬 층 (ADR 0057)

- **입력 몸.** `bench.preflight`와 `bench.connect`의 입력(29절의 「입력」)에 선택 멤버 `bench_local`을 `bench` 바로 뒤에 더한다: `bench, bench_local?, profile_chain`. 꼴은 `bench`와 같은 `{path, sha256}`이다. 클라이언트는 공용 층 곁의 로컬 층(`hbs_files::bench_local_beside`)을 읽었으면 싣고 없었으면 싣지 않는다.
- **엔진.** 엔진은 `bench.path`에서 로컬 층의 자리를 스스로 정해(`bench_local_beside`) 읽는다(`read_bench_layers`, `hbs_files.md` 41.1). 받은 `bench_local.path`가 그 자리가 아니거나, 있음·없음이 다르거나, 다이제스트가 다르면 오류 답 `invalid_request`/`bench_local_mismatch`다(29절의 입력 거부와 같은 꼴: `{"code":106,"message":"invalid_request","data":{"kind":"invalid_request","detail":"bench_local_mismatch"}}`). 로컬 층을 읽지 못하면 지금의 파일 읽기 거부와 같은 오류 답이고 `detail`에 시스템의 원문이 있다. 공용 층만으로 진행하지 않는다.
- **연결 없는 안전화.** `bench.recover`(29.1절)는 멤버를 더하지 않는다: 엔진이 경로의 공용 층과 그 곁의 로컬 층을 읽어 합친 주소와 unit으로 기록부 항목을 맞춘다. 로컬 층을 읽지 못하면 명령 자체의 오류다(`hbs safe` 종료 2와 같다).
- **근거.** 관찰의 근거(29절의 「근거」)에 철자 둘을 더한다.
  - `source`에 `bench_local`: 그 값을 로컬 층이 썼다(`ux.md` 3절의 근거의 출처 축 `벤치 로컬 층`). 공용 층이 쓴 값은 지금처럼 `bench_file`이다. 주소(`address`)와 기대 신원(`identity_field`)의 근거가 그 층을 말한다.
  - `unavailable`에 `no_address`: 두 층 모두 주소를 쓰지 않은 장비. 그 근거는 `kind` `address`, `source` `bench_file`이고 `requested`가 없다. 그 장비는 열지 않는다(상태 `disconnected`).
- **가림.** 25.4절의 가림에 `bench_local.path`를 더한다(`bench.path`와 같은 자리).

### 엔진 제어: 실행 묶음의 시작 (ADR 0058)

- **멤버.** `run.start`(디버그 시작의 안쪽 `start`도)에 선택 멤버 `suite`를 맨 뒤에 더한다: `…, real_time?, requested_by?, suite?`. 꼴은 `{path, sha256}`(묶음 파일)이다.
- **꼴의 규칙(읽기와 쓰기).** `suite`가 있는 시작은 `input_sha256`을 쓰고 `test_inputs`를 쓰지 않는다(실행 하나, 기록 하나). `test_inputs`와 함께 있으면 `WrongType { field: "test_inputs" }`다.
- **엔진의 규칙.** 엔진은 묶음 파일을 읽어 다이제스트를 대어 보고(다르면 `digest_mismatch`, `path`는 묶음 파일), 복호하고, 다음이 아니면 실행 폴더 전에 `usage`로 거부한다. `detail`은 까닭의 철자다.

  | `detail` | 까닭 |
  |---|---|
  | `suite_selection` | `selection`의 두 목록 가운데 하나라도 비지 않았다(선택은 묶음의 항목이 정한다) |
  | `suite_entries` | `tests`의 경로가 묶음의 항목을 항목 차례로 푼 경로와 같지 않다 |
  | `suite_duts` | 묶음이 `duts`를 선언했는데 `profile_chain`의 잎이 그 가운데 하나가 아니다 |
  | `suite_invalid` | 묶음 파일의 복호에 오류가 있다(진단은 엔진의 진단 출력) |

- **가림.** 25.4절의 가림에 `suite.path`를 더한다.
- **Rust.** 멤버의 꼴은 이미 있는 `control::InputFile { path, sha256 }`이다. `Start::suite: Option<InputFile>`은 SUITE-N1, `BenchFiles::bench_local: Option<InputFile>`은 LB-N이 더한다: 지금 더하면 이 크레이트 밖의 구조체 식이 깨지고 코덱 없이 멤버만 선다.
- **SUITE-N1 뒤.** `Start::suite`와 그 코덱(맨 뒤, 없으면 쓰지 않음; `suite`가 있는 시작의 `test_inputs`는 읽기에서 `WrongType { field: "test_inputs" }`, 쓰기에서 `Unencodable`), 거부의 `detail` 철자 상수 `control::SUITE_SELECTION`, `SUITE_ENTRIES`, `SUITE_DUTS`, `SUITE_INVALID`(그 철자를 쓰는 `hbs_cli`가 이 상수를 쓴다). 가림의 목록 `MASKED_TRANSCRIPT_FIELDS`에 `suite.path`와 디버그 시작의 안쪽 시작 `start.suite.path`를 더했다(26개). 기록 줄: 머리의 `suite?`(`{name, in, stop_on}`, `stop_on`은 비어도 `[]`), 새 줄 `suite_stop`(`verdict`는 판정 낱말 철자), 새 철자들. 시험: `tests/control/suites.rs`(`start.lines`의 몸 넷: 받는 시작의 왕복, `test_inputs`의 거부, 엔진이 거부하는 둘의 왕복, 가림, 철자), `tests/suite_lines/`(`nightly.run.jsonl` 줄마다의 왕복·머리 가림·접기, `v5.lines`의 `suite_setup_failed` 줄), `tests/control/masks.rs`(목록).
- **LB-N 뒤.** `BenchFiles::bench_local`과 그 코덱(`bench` 바로 뒤, 없으면 쓰지 않음), `EvidenceSource::BenchLocal`(`bench_local`, `BenchFile` 다음), `EvidenceAbsence::NoAddress`(`no_address`), 거부의 `detail` 철자 `control::BENCH_LOCAL_MISMATCH`(`bench_local_mismatch`. 그 철자는 이 크레이트 밖의 글에 쓸 수 없으므로 `hbs_cli`가 이 상수를 쓴다)를 더했다. 가림의 목록 `MASKED_TRANSCRIPT_FIELDS`에 `bench_local.path`를 `bench.path` 다음에 더했다(24개). 기록 머리의 몫은 아래 「기록 줄: 판 5」와 `hbs_record.md`의 「기록 판 5」다.

### 묶음 D: 계산 출력과 실패의 까닭 (ADR 0059, ACC-5.5의 동결을 고침)

32절과 33절의 동결을 이렇게 고친다. 32절의 네 요청과 앞의 답은 바이트 그대로다.

- **계산 출력.** `command.run`의 답 `outputs`의 값 가운데 `origin`이 `computed`인 것은 `value`, `unit?`, `as?`, `origin`이고 `t`와 `clock`이 없다. 값의 철자는 4절·4.1절 그대로다(양은 `unit`, 정수·글·참거짓은 `as`, 낱말은 둘 다 없음). 계산 값에는 장비의 시각이 없고, 그 값의 시각은 엔진이 답을 받은 순간(`command_value`의 `at`)이다.
- **실패의 까닭.** 답에 선택 멤버 `detail`(글)을 `outputs` 뒤에 더한다: `outcome, outputs, detail?`. `calc`의 까닭 낱말은 `hbs_catalog.md`의 「계산 코드 명령 팩 `calc`」에 있다. 엔진은 그 글을 그 줄의 오류 원인 글로 기록한다(`node_error`의 `cause.text`). 보내는 규칙과 받는 규칙은 따로다(판정 J132 5, ADR 0059는 그대로).
  - **보내는 쪽(팩).** `detail`은 `outcome`이 `failed`나 `rejected`일 때만 쓴다. `done`의 답에는 쓰지 않는다.
  - **받는 쪽(호스트, 이 크레이트의 코덱).** `outcome`이 `done`인 답에 `detail`이 있으면 거부한다(아래 규칙 1, 코덱의 `WrongType { field: "detail" }`). 그 밖의 `outcome` 철자(`failed`, `rejected`, 이 판이 모르는 철자)에 온 `detail`은 받는다: 모르는 철자의 답은 그 철자 때문에 이미 알아듣지 못한 답이고, `detail`은 그 원문과 함께 남는다. 받은 `detail`을 오류 원인 글로 쓰는 것은 `failed`와 `rejected`의 답이다.
- **받는 쪽의 규칙(호스트).**
  1. 계산 출력에 `t`나 `clock`이 있으면, 계산이 아닌 출력에 그 둘이 없으면, `done`의 답에 `detail`이 있으면 "알아듣지 못함"이다(5절의 받은 뒤: 그 호출은 결과 모름이고 원문이 기록된다).
  2. 출력의 출처는 선언과 같아야 한다: 선언이 `computed`이면 `computed`만, 아니면 지금 규칙(콜백 값과의 대조). 계산 출력의 값은 선언의 타입과 따르는 차원(인자가 받은 값의 차원, `like_unit` 인자가 준 단위)에 대 본다.
  3. 계산 명령(출력이 `computed`인 명령)의 콜백(`host.invoke`, `host.wait`, `host.record`)은 모두 오류 답 `rejected`, `detail` `computed_command`다: `{"error":{"code":2,"message":"rejected","data":{"kind":"rejected","detail":"computed_command"}},"id":…,"jsonrpc":"2.0"}`. 장비에 아무것도 보내지 않고 가상 시계를 옮기지 않는다.
- **앞 판의 호스트.** 모르는 출처 `computed`는 `Known::Unrecognized`, 빠진 `t`는 `Missing { field: "t" }`라 그 답은 알아듣지 못한 답이다. 그래서 판을 올리지 않아도 앞 판이 계산 값을 측정으로 받지 않는다.
- **Rust.** `command::ComputedValue { value: RawJson, unit: Option<String>, kind: Option<Known<ValueKind>> }`, `command::CommandOutput { Observed(ValueOut), Computed(ComputedValue) }`, `command::CALLBACK_REFUSED_COMPUTED`(`computed_command`). 꾸러미 CALC-N1이 `Finished::outputs: Vec<(String, CommandOutput)>`, `Finished::detail: Option<String>`과 그 코덱을 더했다. 읽기: 출력의 `origin`이 `computed`이면 계산 출력이고 `t`나 `clock`이 있으면 그 멤버의 `WrongType`, 아니면 지금의 `ValueOut`(`t`가 없으면 `Missing { field: "t" }`). `done`에 `detail`이 있으면 `WrongType { field: "detail" }`. 계산 값의 `value`는 인자의 값과 같은 꼴만 받는다(JSON 글, 또는 `as`가 있는 JSON 참거짓). 쓰기: 같은 차례(`value, unit?, as?, origin`), `done`에 `detail`을 쓰려 하면 `Unencodable`. 호스트가 계산 출력을 선언의 타입에 대 읽는 함수는 `device::computed_from_wire`다(`value_from_wire`와 같은 규칙, 시각을 보지 않는다).

### 기록 줄: 판 5 (`hbs_record.md`의 「기록 판 5」)

멤버의 자리는 그 절의 표다. 이 크레이트가 쓰고 읽는 바이트의 규칙은 8절 그대로이고 다음을 더한다(구현은 각 몫의 꾸러미).

- 머리: `inputs[].kind`의 철자 넷, `bench.devices[]`의 `layer?`(`reported` 뒤), 끝의 `suite?`. 판 5보다 앞의 머리에 있으면 그 판에 자리가 없다(접기의 `Misplaced { n: 0 }`).
- 새 줄 `suite_stop`: `k, n, step, verdict, at, clock, source`.
- `command_value`의 `from?`(`origin` 뒤), `let`과 `verdict`의 `computed_from?`(`origin` 뒤). 원소는 `{"arg":"<인자>","origin":"<출처>","weak"?:"not_known"}`이고 빈 목록은 `[]`다. 값 자리는 4.1절의 철자 그대로다.
- 원소의 `weak`(판정 J132 4, CALC-N1 수정 회차 1): 그 인자가 받은 값이 필드가 선언한 「모름」 낱말이면 `origin` 뒤에 `"weak":"not_known"`이 선다(`hbs_record.md`의 「「모름」 낱말의 근원」). 참일 때만 쓰고(`ComputedInput::not_known`), 읽을 때 다른 철자나 문자열이 아닌 값은 `WrongType { field: "weak" }`, 없으면 거짓이다. 철자는 `line_write::NOT_KNOWN`이다(낱말 하나짜리 멤버 `release`, `until`과 같은 꼴).
- 철자: `ScopeKind`의 `suite_setup`, `suite_teardown`, `Flow`의 `suite_setup_failed`, `NotRunReason`의 `suite_stopped`, 경로 마디 `suite`, `Origin`의 `computed`, `connection` 줄의 `action`의 `restarted_late`, `restart_failed_late`, `ended_late`, `end_failed_late`(사다리의 늦은 결과, 꾸러미 ENG-LATE. 줄의 꼴과 멤버의 차례는 앞 판의 `connection` 줄 그대로다: `k, n, connection, action, at, clock, detail?, source`). 기록 줄의 라벨에는 모르는 철자의 자리가 없다(4.3절): 판 5 앞의 읽는 쪽은 그 줄을 `WrongType`으로 거절한다.
- 가림: 머리의 가릴 필드(`MASKED_HEADER_FIELDS`)는 그대로다. 새 입력의 `path`는 `inputs[].path`의 가림에 든다.

### 손 기준과 시험

| 파일 | 꼴 | 보는 것 |
|---|---|---|
| `fixtures/s11/bench_layers/control.lines` | `hbs-lines 1 control` | 줄 차례로: `bench_local`이 있는 입력, 없는 입력, 출처 `bench_local`의 주소 근거, `no_address`의 근거, 출처 `bench_local`의 신원 근거, `bench_local_mismatch` 오류 |
| `fixtures/s11/suites/start.lines` | `hbs-lines 1 control` | 줄 차례로: 받는 묶음의 시작, `test_inputs`가 든 시작(읽기 거부), 선택이 비지 않은 시작(엔진의 `suite_selection`), 항목과 다른 `tests`(엔진의 `suite_entries`) |
| `fixtures/s11/calc/calc.transcript` | `hbs-transcript 1` | 계산의 성공과 실패. `@HASH@`는 매니페스트 다이제스트의 자리 표시, `version`은 가린 `*`다 |
| `fixtures/s11/calc/variants.lines` | `hbs-lines 1 bundle D` | 줄 차례로: 받는 계산 출력 넷(양, 정수, 참거짓, 낱말)과 실패의 `detail`, 거부하는 꼴 셋(시각이 든 계산 출력, 시각이 없는 측정 출력, `done`의 `detail`), 계산 명령의 콜백과 그 거부 답 |
| `fixtures/s11/calc/program.transcript` | `hbs-transcript 1` | 프로그램 `hbs-cmd-calc.exe`의 몫(꾸러미 CALC-N2가 손으로 썼다): `initialize` 전의 실행과 두 번째 `initialize`의 거부(`rejected`), 까닭 넷의 `failed`와 `detail`, 그 뒤의 `done`, 다른 메서드와 팩에 없는 명령의 `unsupported`, 차원이 다른 인자의 `rejected`. 이 크레이트의 코덱이 아니라 `hbs_cmd_calc`의 `tests/process`가 프로세스에 대고 본다 |
| `fixtures/s11/record5/v5.lines`, `suites/nightly.run.jsonl`, `calc/calc.run.jsonl` | 판 5 | 기록 줄의 왕복(구현 꾸러미) |

- 이 판의 시험: `tests/command/mod.rs`의 `the_computed_output_types_hold_their_parts`(새 타입의 값과 거부 답의 철자). 손 바이트의 읽기와 쓰기, 거부는 구현 꾸러미가 쓴다(LB-N: `control.lines`, SUITE-N1: `start.lines`, CALC-N1: `calc.transcript`, `variants.lines`, 판 5 줄).
- LB-N의 시험: `tests/control/bench_layers.rs`(`control.lines` 여섯 줄: 두 입력 몸, 근거 셋은 관찰의 장비 행 안에서, `bench_local_mismatch` 답, 그리고 `bench.preflight`·`bench.connect`의 `bench_local.path` 가림), `tests/bench_layer_header/`(`fixtures/s11/record5/v5.lines`의 첫 줄: 판 5 머리의 두 입력과 장비의 층). 철자 표의 시험(`tests/control/mod.rs`)과 가림 목록의 시험(`tests/control/masks.rs`)이 새 철자와 `bench_local.path`를 본다.
- CALC-N1의 시험: `tests/command/mod.rs`의 `the_computed_results_of_the_variants_read_and_write_their_bytes`(받는 넷과 실패), `the_refused_shapes_of_the_variants_are_not_understood`(거부 셋과 `done`의 `detail` 쓰기), `the_refusal_of_a_computed_commands_callback_has_its_bytes`(콜백과 거부 답의 바이트), `the_calc_transcript_bodies_read_and_write_their_bytes`. 판 5 줄은 `tests/computed_lines/`(`calc.run.jsonl`의 n 8·9·10, `v5.lines`의 계산 줄 셋, 근원 원소의 `weak`(`a_not_known_input_carries_its_weak_member`), 근원 원소의 거부(`weak`의 다른 철자와 `false` 포함)). 앞 판의 묶음 D 대화록 `fixtures/s5/control/command.transcript`의 바이트는 `every_request_result_and_error_matches_the_hand_written_body_bytes`가 그대로 본다.
- ENG-LATE의 시험: `tests/late_lines/`의 `the_late_results_of_the_ladder_read_and_write_as_their_hand_bytes`(`v5.lines`의 n 11~14: 늦은 동작 넷의 읽기와 쓰기, 실패의 둘만 원인 `detail`. 잡는 변이: 늦은 동작을 제때의 것으로 읽음, 원인을 버림, 끝난 결과에 `detail`을 씀). 철자의 읽기와 쓰기는 `hbs_record`의 철자 표(`ConnectionAction::parse`, `as_str`)이고 이 크레이트는 새 코드가 없다.
- **손 기준의 고침(판정 J132 2).** `fixtures/s11/calc/calc.run.jsonl`의 n 9(계산 값의 `let`)는 명령을 `"command":"calc.abs_diff@1","output":"value"`로 썼다(P2-C의 잘못). 기록 판 2부터 `let`의 명령은 객체 `"command":{"id":…,"output":…}`다(`hbs_record.md`의 「`let`의 원천」, `fixtures/s7/ends/`, 이 크레이트의 `end_lines`). CALC-N1 수정 회차 1이 그 한 줄을 계약 철자로 고쳤고(다른 바이트는 그대로), 시험은 그 줄을 그대로 견준다(`the_let_of_the_calc_record_reads_and_writes_as_its_hand_bytes`, `hbs_cli`의 `tests/calc/`).
- **지식 정적 입력의 따르는 타입(CALC-N1, 리뷰 F5).** `static_input`의 명령 인자와 출력의 `ty`에 철자 셋이 더해졌다: 인자 `quantity`는 `"any_quantity"`, 인자 `like:<a>`와 출력 `like = "<a>"`는 `{"like":"<a>"}`, 출력 `like_unit = "<u>"`는 `{"like_unit":"<u>"}`다(`hbs_schema::ValueType`의 `AnyQuantity`, `Like`, `LikeUnit`). 계산 출력의 `origin`은 `"computed"`다. 스냅샷 판은 2 그대로다(`hbs_knowledge_mcp.md`의 「판 2의 넓힘」). 시험: `tests/knowledge`의 `the_static_input_carries_the_following_types_of_a_code_command`(철자와 복원).
- 정책: `tools/policy/wire-fields.txt`에 `computed_from`, `suite_stop`, `bench_local_mismatch`, `computed_command`, `suite_selection`, `suite_entries`, `suite_duts`, `suite_invalid`, `no_address`를 더했다. 흔하거나 다른 크레이트가 철자로 쓰는 이름 `bench_local`, `suite`, `stop_on`, `arg`는 `wire-keys.txt`에 더했다(키로만 막는다. `from`, `detail`, `layer`, `unavailable`은 이미 있다).

## SLOT-C: 기록 판 6의 줄 (계약 변경 SLOT-C, ADR 0067)

`hbs_record.md`의 「기록 판 6」의 바이트다. 기록 줄의 멤버 이름은 이 크레이트가 짓는다(`line_write`, `line_read`): 그래서 판 6의 멤버가 여기와 `tools/policy/wire-fields.txt`에 선다. 쓰고 읽는 규칙은 8절 그대로이고 다음을 더한다. 구현은 꾸러미 SLOT-N2다.

- **새 줄 `slot`.** 멤버의 차례: `k, n, step, length, anchor, nominal, lines_done, held_to?, overrun?, clock, source`. `length`와 넘긴 양은 ns 정수, `nominal`은 [시작, 끝] ns 배열, `lines_done`·`held_to`는 ns 정수다. `overrun`은 `{"by":<ns>,"cause":"<철자>","step"?:<단계>}`이고 `step`은 `cause`가 `lines`·`prepare`일 때만 있다. `held_to`와 `overrun`은 함께 서지 않는다. 시각 멤버가 있으므로 `clock`이 있다.
- **`verdict`의 새 멤버.** `ordinal`(정수 1 이상)은 `mode` 바로 뒤, `read_late`(ns 정수, 0 포함)는 `gap` 뒤(`through` 앞)다. `mode`의 새 철자 `expect_at_end`, `notes`의 새 철자 `slot_overrun`(`stimulus_unconfirmed` 뒤).
- **철자.** `anchor`: `start`, `grid`, `after_overrun`, `after_end_read`, `after_pause`. `cause`: `lines`, `prepare`, `arrival`, `paused`(`hbs_record::version6`의 표).
- **읽는 쪽(SLOT-N2).** 코덱은 판 6의 줄과 멤버를 모두 읽고 쓴다. 계약이 빼는 꼴은 그 멤버로 거부한다: `held_to`와 `overrun`이 함께 있으면 `WrongType { field: "held_to" }`, `overrun`의 `step`이 `lines`·`prepare`에 없거나 다른 `cause`에 있으면 `WrongType { field: "overrun" }`, `ordinal` 0은 `WrongType { field: "ordinal" }`, 철자 밖의 `anchor`·`cause`는 그 멤버의 `WrongType`이다. 판의 경계(판 1~5 기록 속 판 6 줄)는 접기가 본다(`hbs_record.md`의 「기록 판 6」).
- **이름 목록.** 다른 단어와 겹치지 않는 멤버 이름 넷 `lines_done`, `held_to`, `ordinal`, `read_late`와 `overrun`을 `tools/policy/wire-fields.txt`에 더했다(이 크레이트 밖의 Rust 글자 값으로 쓰지 않는다). 흔한 낱말인 `length`, `anchor`, `nominal`, `by`, `cause`, `step`은 주도 세션이 `wire-keys.txt`에서 다룬다(`nominal`, `length`, `by`, `cause`, `step`은 이미 그 목록에 있다).

| 파일 | 꼴 | 보는 것 |
|---|---|---|
| `fixtures/s13/slot/record6/v6.lines` | `hbs-lines 1 record` | 판 6의 머리와 줄 열여덟(`hbs_record.md`의 「기록 판 6」 손 기준) |

- 시험(SLOT-N2): `tests/slot_lines`의 `every_line_of_version_6_reads_and_writes_as_its_hand_bytes`(줄마다 모르는 멤버 없이 읽고 손 바이트로 씀: `slot` 줄 열, `ordinal` 줄 넷, 끝 읽기 둘, 넘김 표지 셋), `the_slot_lines_read_as_their_values`, `the_shapes_version_6_excludes_are_refused`(위 「읽는 쪽」의 거부).

## P3-C2: 묶음 E, 집계의 근거, 아티팩트, 비밀, 기록 판 7의 줄 (계약 변경 P3-C2, ADR 0061·0062)

[ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)과 [ADR 0062](../adr/0062-secrets-and-masking.md)의 전송 몫이다. 선언은 [hbs_catalog.md](hbs_catalog.md)의 「P3-C1」, 기록의 뜻과 접기는 [hbs_record.md](hbs_record.md)의 「기록 판 7」, 엔진의 규칙은 [hbs_engine.md](hbs_engine.md)의 「P3-C2」, 호스트의 몫은 [hbs_cli.md](hbs_cli.md), [hbs_link.md](hbs_link.md), [hbs_run_store.md](hbs_run_store.md), [hbs_adapter.md](hbs_adapter.md)의 「P3-C2」다.

더하기만 한다. `PROTOCOL`(1)과 묶음 A~D의 요청·답·기록 줄은 바이트 그대로이고, 새 멤버를 쓰지 않는 몸은 앞과 같은 바이트다. 꾸러미 P3-C2가 몸의 자료와 철자(`hbs_wire::session`, `hbs_wire::secret`, `hbs_record::version7`)를 두었고, 꾸러미 P3-N3W가 전송의 코덱(이 절의 몸과 앞 묶음에 더하는 멤버의 `Body`, `device::Method`의 갈래와 그것을 빠짐없이 짝짓는 `hbs_adapter`·호스트의 갈래, 가림 목록)을 썼다(아래 「구현 (꾸러미 P3-N3W)」). 기록 판 7의 줄(P3-N3R)과 가림의 본문 `redact`(P3-N4)는 아직 없다. 시뮬레이터 호스트는 묶음 E를 돌린다(꾸러미 P3-N2S, `hbs_sim.md`의 「P3-N2S」). 엔진과 호스트는 시뮬레이션에서 세션을 돌린다(꾸러미 P3-SES). 세션을 돌리는 어댑터는 아직 없다: 그 쪽은 거절한다.

### 묶음 E의 메서드

| 메서드 | 방향 | 종류 | 송신 칸 | params의 멤버 차례 | result |
|---|---|---|---|---|---|
| `device.session_start` | 호스트 → 어댑터 | 요청 | Normal | `device, endpoint, call, session, session_id, channel?, args, deadline_ms, artifact_dir?` (`SessionStart`) | `outcome, state, values?` (`SessionReply`) |
| `device.session_update` | 호스트 → 어댑터 | 요청 | Normal | `device, call, session_id, args, deadline_ms` (`SessionUpdate`) | `outcome, state, values?` |
| `device.session_read` | 호스트 → 어댑터 | 요청 | Normal | `device, call, session_id, deadline_ms` (`SessionRead`) | `outcome, state, values?` |
| `device.session_stop` | 호스트 → 어댑터 | 요청 | Normal | `device, call, session_id, deadline_ms` (`SessionStop`) | `outcome, state, values?, artifacts?` |
| `device.session_event` | 어댑터 → 호스트 | 알림 | Normal(손실 없음) | `device, session_id, seq, state, t, clock, detail?` (`SessionEvent`) | 답 없음 |

- **차례와 칸.** `Method::ALL`의 뒤(`DriverDiscover` 다음)에 이 차례로 붙었다(P3-N3W). 보내는 칸은 모두 Normal이다(`hbs_rpc`의 칸은 바뀌지 않는다). 어댑터의 처리 차례에서 `device.session_stop`은 `device.safe`와 kick, credit·cancel 다음, 다른 일반 요청보다 앞이다(`hbs_adapter.md`의 「P3-C2」). `device.session_event`는 호스트가 Normal로 받는 손실 없는 알림이다: `log`처럼 버리지 않는다. 뒤에 좁힘(계약 변경 P3-C2A, ADR 0075): 정지의 차례는 기다리는 요청 가운데의 차례이고(`hbs_adapter.md`의 「P3-C2A」), 세션 사건은 제 자리가 있는 칸으로 받는다(`hbs_link.md`의 「P3-C2A」).
- **`session_id`.** 호스트가 짓는 이름이다: 엔진의 세션 일련 `r<n>`(`hbs_engine::resources::SessionSerial`). 그 일련은 엔진의 세션 하나(시뮬레이션 실행과 명령줄 벤치 실행은 그 실행 하나, 엔진 제어의 벤치 세션은 `bench.connect`부터 그 끝까지의 모든 실행과 수동 조작)에서 1부터 이어 세고 다시 쓰지 않는다. 그래서 한 어댑터 연결의 수명 안에서 한 이름은 한 세션만 가리킨다(수정 회차 1, 판정 J206의 F1: 실행마다 `r1`부터 세면 같은 벤치 세션의 둘째 실행이 앞 실행의 세션과 같은 이름을 쓴다). 엔진은 시작을 보내기 전에 그 세션의 정지를 안전 계획에 싣고 저장을 확인한다(ADR 0061 결정 6). 그래서 이름은 시작보다 먼저 있어야 한다. 초안(DRAFT-3 A3)의 「어댑터가 답에 `session_id`를 준다」를 이것으로 바꿨다. 1~`SESSION_ID_MAX`(64) 바이트의 글이고 빈 글과 더 긴 글은 읽기와 쓰기 모두 `WrongType { field: "session_id" }`다. 어댑터는 그 글을 해석하지 않는다. 어댑터가 표에 지닌 id(`hbs_adapter.md`의 「P3-C2」)의 두 번째 시작은 오류 `rejected`다(장비에 닿기 전). 이름이 겹치지 않게 하는 것은 호스트의 몫이고 어댑터의 거절은 그 어김을 드러낼 뿐이다.
- **`session`과 `call`.** `session`은 그 끝점 타입이 선언한 세션 이름이다. `call`은 호출 일련(`c<n>`)이고 `device.cancel`이 그것을 부른다(24.1절). 세션의 시작, 갱신, 읽기, 정지는 모두 가드가 지난 호출이라 일련을 받는다.
- **`args`.** `device.invoke`의 `args`와 같은 꼴과 철자다(4절, 4.1절). 시작은 줄이 쓴 인자에 계획이 채운 선언 기본값을 더한 것이고, 갱신은 바꾸는 인자만이다(세션의 `update`에 든 것). 비밀 인자와 표 인자의 꼴은 아래 「비밀」과 「표 인자」다.
- **`outcome`.** 장비가 그 호출을 어떻게 받았는가: `device.invoke`의 `outcome`과 같은 철자 셋(`done`, 장비의 거절 `rejected`, `failed`, `Known<Outcome>`). 어댑터가 장비에 닿기 전에 거절한 것은 지금처럼 오류 답이다(오류 객체의 `rejected`). 그래서 세션 호출의 결과도 동작 줄과 같은 표로 정해진다(`hbs_cli.md`의 「P3-C2」의 「세션 메서드의 답」. 수정 회차 1, 판정 J206의 F4: 처음 판의 답에는 `outcome`이 없어 장비의 거절이 어느 답인지 정해지지 않았다).
- **`state`.** 세션 상태의 닫힌 낱말 다섯 `running finished failed stopped unknown`이다(`hbs_catalog::session::SessionState`). 이 판이 모르는 철자는 코덱이 `Known::Unrecognized`로 원문 그대로 지니고(5절의 모르는 철자에 더한다), 호스트는 그런 답과 사건을 알아듣지 못함으로 받는다(그 세션은 `unknown`이고 원문이 기록된다: 기록의 `SessionWord`는 닫힌 다섯이다). 답의 `state`는 그 호출 뒤 어댑터가 아는 상태다. `unknown`은 어댑터가 모른다는 말이고 `stopped`로 채우지 않는다.
- **`values`.** `Invoked`의 `values`와 같은 꼴이다({필드: {`value`, `unit`?, `as`?, `origin`, `t`, `clock`}}). 시작, 갱신, 읽기의 답이 그때 아는 선언 필드를 싣는다. 줄 것이 없으면 멤버가 없다(`{}`로 쓰지 않는다). 읽기는 `running`인 세션의 필드를 주고, 끝난 세션(`finished`, `stopped`, `failed`)은 상태만 준다.
- **`artifacts`.** 정지의 답에만 있다(아래 「아티팩트」).
- **세션 사건.** 세션의 상태가 요청 없이 바뀔 때 어댑터가 하나를 보낸다: 스스로 끝남(`finished`), 실패(`failed`), 어댑터가 더는 그 세션을 모름(`unknown`. 장치가 다시 잡혔을 때 같은 것). 요청이 바꾼 상태는 그 답이 말하고 사건으로 되풀이하지 않는다. `seq`는 세션마다 1부터 하나씩 오른다(0은 `WrongType { field: "seq" }`). 호스트는 빈 번호를 알아듣지 못함으로 받는다: 손실 없는 칸이라 빈 번호는 프로토콜의 어김이고, 그 세션은 `unknown`이다(뒤에 좁힘, `hbs_link.md`의 「P3-C2A」: 한 세션의 사건은 하나이고 그 `seq`는 1이다. 1이 아닌 `seq`가 이 줄의 빈 번호다). `t`는 [ns \| `null`, ns], `clock`은 어댑터가 쓴 시계 철자다(모르는 철자는 지닌다). `detail`은 자유 글이다.
- **오류 답.** 묶음 A의 오류 객체 그대로다. 모르는 `session_id`의 갱신·읽기·정지는 `rejected`, 타입이 선언하지 않은 세션의 시작은 `unsupported`, 그 끝점에서 그 선언의 `running` 세션이 `max_live`에 이른 시작과 선언의 `update`에 없는 인자의 갱신은 `rejected`다. 모두 장비에 닿기 전이다.

### 시뮬레이션 세션의 가상 시간 (6.1절을 넓힌다)

시뮬레이터 호스트(`hbs_simhost`, 구현은 꾸러미 P3-N2S)가 묶음 E로 쌍둥이의 세션(`hbs_sim.md`의 「P3-C1」)을 부른다. 세션이 없는 연결은 6절과 6.1절 그대로다.

- V7. 쌍둥이 세션의 상태가 요청 없이 바뀐 순간(스스로 끝남)마다 `device.session_event` 하나이고 `t`는 [그 순간, 그 순간], `clock`은 `virtual`이다. 시뮬레이터는 어느 요청에 답하기 전에 지금까지의 사건을 순간 차례로 보내고, 같은 순간이면 세션 사건이 그 순간의 `device.event`보다 먼저다(끝남이 그 순간의 틱보다 먼저다, `hbs_sim.md`).
- V8. `sim.advance {to_ns}`는 V3의 「구독된 스트림이 항목을 얻는 첫 순간」에 더해 「세션의 상태가 스스로 바뀌는 첫 순간」에서도 멈추고, V7로 보낸 뒤 `delivered_through_ns` = 그 순간으로 답한다. 그래서 엔진은 `wait until h.state == finished`를 그 순간에 안다. 호스트 쪽 규칙 V5는 세션 사건을 스트림 메시지와 같이 센다(그 진행 아래의 사건은 그 순간을 지닌다).
- 세션의 호출(`device.session_*`)은 시간을 움직이지 않는다(규칙 4). 값의 `t`는 [지금, 지금], `clock`은 `virtual`이다.
### 앞 묶음의 몸에 더하는 멤버

| 몸 | 더하는 멤버(자리) | 뜻 |
|---|---|---|
| `SafePlanEntry` | `session_id?`(`grace_ms` 뒤) | 세션 항목: 그 세션을 멈춘다. `target`은 그 세션의 선언 이름이다. 없으면 지금처럼 동작 항목이다 |
| `SafeDone` | `sessions?`(`channels` 뒤) | 계획의 세션 항목마다 `{session_id, commanded, state, reason?}`(`session::SafeSession`), 계획 차례. 세션 항목이 없는 계획의 답에는 없다. `channels`는 지금처럼 동작 항목마다 하나다 |
| `Invoke` | `artifact_dir?`(`deadline_ms` 뒤) | 그 동작이 아티팩트를 선언했고 상대가 벤치 어댑터일 때만 |
| `Invoked` | `basis?`, `artifacts?`(`values` 뒤, 이 차례) | 집계 읽기의 답은 `basis`를 지닌다. 아티팩트를 선언한 동작의 답은 `artifacts`를 지닐 수 있다 |
| `command::Run` | `artifact_dir?`(`deadline_ms` 뒤) | 코드 명령이 아티팩트를 선언했을 때. 벤치와 시뮬레이션 모두다: 팩의 프로세스는 파일을 쓸 수 있다(설계 7장 「`host_only` 코드 명령이 내는 아티팩트는 시뮬레이션에서도 저장된다」) |
| `command::Finished` | `artifacts?`(`detail?` 뒤) | |
| 인자 하나(`args`의 값, 묶음 A·D·E) | 표지 꼴 `{"secret":…}`, `{"sensitive":…}` | 시뮬레이션 실행에만(아래 「비밀」). Rust는 `session::ArgSlot`이고 P3-N3W가 `Invoke::args`, `command::Run::args`, 콜백의 `args`의 원소를 그것으로 바꿨다 |

- **세션 항목의 실행(어댑터).** 계획의 실행 차례(시작 지연, 연 차례, 항목 차례, `hbs_adapter.md` 3.1절)는 그대로다. 엔진은 한 장치의 계획에 세션 항목을 먼저 쓰고 동작 항목을 뒤에 쓴다. 그래서 세션이 먼저 멈춘다. 세션 항목은 그 id의 세션에 정지를 하고, 그 id가 이 프로세스에 없으면 아무것도 보내지 않는다.
- **`sessions`의 받는 쪽(호스트, 수정 회차 1의 F4).** 계획에 세션 항목이 있었으면 `sessions`는 그 항목마다 하나, 계획 차례, 같은 `session_id`여야 한다. 멤버가 없거나, 수나 차례나 id가 다르거나, 모르는 상태 철자가 있는 답은 통째로 알아듣지 못함이다(채널을 두 번 든 답과 같은 규칙, `hbs_cli.md` 11.2절): 안전 요청의 결과는 `unknown`이고 원문이 기록된다. 계획에 세션 항목이 없었는데 `sessions`가 있어도 그렇다. 어느 계획에 대는지와, 한 채널에 동작 항목이 여럿인 계획의 `channels`를 받는 규칙은 `hbs_cli.md`의 「P3-C2A」다(계약 변경 P3-C2A).
- **`sessions`의 원소.** `commanded`는 어댑터가 정지를 다 했는지다(채널의 `commanded`와 같은 뜻: 도달이 아니다). `state`는 그 뒤 어댑터가 아는 상태다. `reason`은 시도한 정지가 끝나지 않았을 때만 있고 꼴과 철자는 `SafeReason`(24.2절)이다. 이미 끝난 세션은 `commanded: false`와 그 끝 상태이고 이유가 없다. 이 프로세스가 시작하지 않은 id(안전 전용으로 다시 연 어댑터, 시작이 닿기 전의 EOF)는 `commanded: false`, `state: unknown`이고 이유가 없다: 그 세션이 장비에서 도는지 어댑터는 모른다.
- **장비에 사는 세션의 멈추는 동작.** `resides = "device"`인 세션이 살아 있는 동안 엔진은 그 타입의 `stopped_by` 동작을 보통의 동작 항목으로 같은 계획에 싣는다(세션 항목 뒤, 채널의 안전 동작 앞). 핸들 없이 멈추는 길이라 안전 전용 재시작 뒤의 `device.safe`도 그것을 보낸다(ADR 0061 결정 6, `hbs_engine.md`의 「P3-C2」).

### 집계의 근거 `basis`

- **꼴.** `{"samples":<n>,"lost":<n>,"span":[<from_ns>,<to_ns>],"clock":"<시계>"}`(`session::Basis`). `samples`와 `lost`는 음 아닌 정수, `span`은 두 정수의 배열, `clock`은 시계 철자다(모르는 철자는 지닌다). 멤버가 빠지면 `Missing`이다. 초안의 `from_ns`·`to_ns` 두 멤버 대신 기록의 구간 꼴(`[ns,ns]`)을 썼다: 기록 줄이 같은 바이트를 싣는다(기록 판 7).
- **뜻.** 어댑터가 그 값을 셈한 항목 수, 잃은 항목 수, 덮은 구간과 그 구간의 시계다. 그 구간의 시각은 어댑터 시계이고 엔진의 시간 논리와 잇지 않는다(ADR 0061 「결과」).
- **받는 쪽(호스트).** 집계 읽기(타입이 `aggregate`를 선언한 읽기)의 `done` 답에 `basis`가 없거나, `span`의 시작이 끝보다 크면 그 답은 알아듣지 못함이다(5절의 「받은 뒤」: 그 읽기의 결과는 모름이고 원문이 기록된다). 집계가 아닌 읽기나 동작의 답에 `basis`가 있어도 그렇다. 덮은 길이와 잃음의 판정은 엔진이다(`hbs_engine.md`의 「P3-C2」, 판정 불가 `samples_lost`). 집계 읽기의 `values`는 값이 없는 선언 필드(항목 없는 최소와 최대)를 빼도 된다. 다른 읽기의 답은 선언한 필드를 모두 지닌다.
- **쌍둥이.** `lost` 0, `span`은 [덮은 구간의 시작, 지금], `clock` `virtual`이다(`hbs_sim.md`의 「P3-C1」).

### 아티팩트

- **자리 `artifact_dir`.** 호스트가 호출마다 실행 폴더 아래에 새로 만든 `artifacts\<call>\`의 절대 경로다(`hbs_run_store.md`의 「P3-C2」). `<call>`은 장비 호출과 세션 시작의 호출 일련(`c<n>`), 코드 명령 실행의 `cmd<n>`(엔진의 `command::Invocation`의 수)이다. 세션의 아티팩트는 시작에 받은 자리에 쓴다. 아티팩트를 선언하지 않은 멤버의 호출과 시뮬레이터에 가는 호출에는 이 멤버가 없다(쌍둥이는 아티팩트를 만들지 않는다).
- **보고 `artifacts`.** `[{"name":…,"bytes":<n>,"sha256":"<소문자 16진 64자>"}]`(`session::ArtifactReport`). `sha256`에는 `sha256:`가 없다(`manifest_sha256`과 같다). 다른 꼴은 `WrongType { field: "sha256" }`, 한 배열에 같은 `name`이 둘이면 `WrongType { field: "artifacts" }`다. 동작의 답, 세션 정지의 답, 코드 명령의 끝 답이 싣는다. 스스로 끝난 세션의 아티팩트도 정지(엔진의 해제를 포함)의 답이 싣는다.
- **받는 쪽(호스트).** 보고에 선언 밖의 이름이 있으면 그 답은 알아듣지 못함이다(선언한 출력의 이름 대조와 같은 규칙, 32절). 세션의 시작·갱신·읽기 답에 `artifacts`가 있어도 그렇다. 호스트는 보고를 믿지 않는다: 선언한 이름마다 그 파일을 스스로 재고 결과 낱말 여섯 가운데 하나를 기록한다(`hbs_run_store.md`의 「P3-C2」, 기록 판 7의 `artifact` 줄). 정지의 답이 오지 않은 세션(안전 순서, 연결 상실, EOF)은 보고가 없다: 그 자리의 파일은 「미완」이거나 「없음(선언만)」이다.

### 비밀

- **벤치.** 벤치 어댑터와 벤치 실행의 코드 명령에는 `secret` 인자의 값이 실린다: `{"value":"<글>","as":"text"}`(저장소의 값은 UTF-8 글이다, P3-C4). 값이 사는 곳은 전송뿐이다(ADR 0062 결정 5). 민감한 이름(`let`이 민감한 읽기를 받은 이름)의 값도 그 읽기의 답이 준 철자 그대로 실린다.
- **시뮬레이션.** 시뮬레이터와 시뮬레이션 실행의 코드 명령에는 값 대신 표지가 간다: 저장한 비밀은 `{"secret":"<이름>"}`, 민감한 이름은 `{"sensitive":"<역할>.<읽기>"}`(`session::ArgSlot::Marker`, 표지 타입은 `hbs_record::version7::SecretMarker`). 표지 객체에 다른 멤버가 있으면 `WrongType { field: "secret" }`(또는 `"sensitive"`)다. 쌍둥이는 그 인자가 있는지만 본다(`hbs_sim.md`의 「P3-C1」). 시뮬레이션은 저장소를 읽지 않는다(ADR 0062 결정 8).
- **가림(호스트, 꾸러미 P3-N4. 수정 회차 1, 판정 J206의 F5와 결정 12).**
  - **값.** 실행이 지닌 값은 저장소에서 푼 비밀과 받은 민감한 읽기의 값이다. 값의 바이트는 글 값이면 그 UTF-8, `bytes` 값이면 푼 바이트, 그 밖의 값이면 전송의 철자다(`hbs_wire::secret::Held`).
  - **찾는 꼴 넷.** 값의 바이트를 UTF-8 글로 읽은 것(UTF-8일 때), 그 글을 이 크레이트가 JSON 문자열로 쓰는 이스케이프(4절), 바이트의 소문자 16진, 대문자 16진. 찾아서 표지 글로 바꾼다: 비밀은 `[secret:<이름>]`, 민감한 값은 `[sensitive:<역할>.<읽기>]`(`hbs_wire::secret::secret_marker_text`, `sensitive_marker_text`).
  - **차례.** 왼쪽부터 겹치지 않게 바꾸고, 한 자리에서 두 꼴이 시작하면 긴 꼴이 먼저다. 이미 글에 있는 표지 글은 통째로 옮기고 그 안을 찾지 않는다(표지 글 안이 바뀌지 않는다). 바꾼 수를 센다(`hbs_wire::secret::redact`, 이 꾸러미에서는 골격).
  - **짧은 값.** `REDACT_MIN_BYTES`(4)보다 짧은 값(빈 값 포함)은 글에서 찾지 않는다. 한 바이트 값(`1`)을 찾으면 모든 글의 `1`과 `31`이 표지가 되어 기록, 일지, 제어 통로를 읽을 수 없게 된다. 그런 값도 타입 있는 값의 자리에서는 지금처럼 표지 객체다. 글에 남을 수 있는 것은 이름 붙은 한계 L-SECRET-SHORT다(ADR 0062 결정 14). 저장소는 그보다 짧은 비밀을 받지 않는다(P3-C4): 이 한계에 닿는 것은 민감한 읽기의 값뿐이다.
  - **거는 층.** 가림은 글 하나에 건다: 타입 있는 몸의 글 멤버 하나(기록 줄의 `detail.text`, 알아듣지 못한 항목의 `raw`, 제어 통로의 글 멤버 같은 것), 일지와 stderr의 줄 하나, `hbs.exe` 자신의 stdout·stderr 줄 하나다. 직렬화한 JSON 바이트에 걸지 않는다: 그래서 짧지 않은 값이라도 키와 수와 구조를 깨지 않는다.
  - **자르기보다 먼저.** 글을 자르는 곳(발췌, 줄 상한, `LOG_LINES_MAX`)은 가린 뒤에 자른다. 자른 뒤 가리면 값의 앞부분이 남는다.
  - **자리.** 기록 줄(타입 있는 값의 자리는 표지 객체, 글 멤버는 가림, 줄의 `redacted`가 그 수), 첨부 파일, 어댑터의 `log`와 stderr를 옮긴 줄, 제어 통로의 몸, 모니터 배치, 들여다보기, AI 스냅샷과 MCP 답, `hbs.exe` 자신의 stdout·stderr(진행 줄, 진단). 기술 파일 드라이버의 `sent`와 오류의 `received_hex=`는 16진이라 이 가림에 든다.
  - **이름 붙은 한계.** L-SECRET-DERIVED(변형된 값, 아티팩트 파일의 내용, ADR 0062 결정 6), L-SECRET-SHORT(위), L-SECRET-ESCAPED(받은 JSON 글이 이 크레이트와 다르게 이스케이프한 값: `\u0045`처럼 쓴 값, 소문자 16진의 `\u00xx`가 아닌 꼴. 알아듣지 못한 답의 `text`와 `raw`는 받은 글 그대로라 그 꼴이 남을 수 있다). 날 바이트가 UTF-8이 아닌 `bytes` 값은 16진 두 꼴만 찾는다.
  - **손 사례.** `fixtures/s15/secret/redact.cases`(판 2): 위 규칙의 갈래마다 사례가 있다.
- **대화록.** 전송 그대로를 적으므로 벤치의 대화록에는 값이 있다. 손 기준은 가짜 값(`EXAMPLE-KEY-0001`)만 쓴다. 제품은 대화록을 디스크에 쓰지 않는다(시험만 쓴다).

### 표 인자

- 표 인자(`type = "table"`)의 값은 호스트가 실행 입력으로 저장한 그 파일(`<out>\inputs\<64 hex>`, `hbs_run_store.md` 4절)의 절대 경로이고 `as`는 `path`다: `{"value":"<절대 경로>","as":"path"}`. 그 파일의 이름이 그 바이트의 다이제스트다. 표 파일은 100,000행까지라 한 줄(`MAX_LINE_BYTES`)에 싣지 않는다. 손 대화록은 그 자리에 자리 표시 `@TABLE@`을 둔다.
- 기록에는 줄이 쓴 경로(`{"value":"profiles/ramp.csv","as":"path"}`)와 머리의 입력 `table`이 남는다(기록 판 7). 입력 다이제스트의 줄은 `hbs_cli.md`의 「P3-C2」다.

### 기록 판 7의 줄

[hbs_record.md](hbs_record.md)의 「기록 판 7」의 바이트다. 쓰고 읽는 규칙은 8절 그대로이고 다음을 더한다(구현은 P3-N3R: `src/line_read/version7.rs`, `src/line_write/version7.rs`, 두 쪽이 함께 쓰는 멤버의 규칙 `src/line_rules.rs`).

- **`resource`.** 멤버의 차례: `k, n, step?, op, handle, reading?, session?, session_id?, args?, t?, at?, clock?, outcome, error?, refusal?, state?, values?, release?, path?, items?, detail?, redacted?, source`. 판 6의 멤버는 같은 차례 그대로라 세션이 없는 줄의 바이트는 그대로다. `session`은 `<역할>.<세션>`(시작에만), `t`는 호출의 엔진 시계 구간, `at`은 `ended`의 순간이다(둘은 함께 서지 않는다). `values`는 `read` 줄의 `values`와 같은 꼴이다.
- **`artifact`(새 줄).** `k, n, step?, handle?, call, name, media, path, bytes?, digest?, reported?, outcome, detail?, redacted?, source`. `digest`와 `reported.digest`는 `sha256:`가 붙은 다이제스트다(기록의 다른 다이제스트와 같다). `reported`는 `{bytes, digest}`다.
- **`read`.** `reading` 뒤에 `handle?`, `values?` 뒤에 `basis?`. **`verdict`.** `read_late?` 뒤에 `basis?`. `basis`는 위 「집계의 근거」의 바이트 그대로다.
- **`safe`.** `channels` 뒤에 `sessions?`(원소 `session_id, commanded, state, reason?`. `commanded`는 `channels`의 것처럼 참·거짓·`null`, `reason`은 채널의 `reason`과 같은 꼴 `{kind, text?}`로 받은 까닭과 원문 그대로다: 수정 회차 1, 판정 J206의 F3).
- **머리.** `suite?` 뒤에 `secrets?`(`{"store":"read"|"not_read","names":[…]}`), 입력 종류의 철자 `table`.
- **값의 자리.** 값이 서는 모든 자리(4.1절의 세 자리와 기록의 `LineValue` 자리)에 표지 객체 `{"secret":"<이름>"}`, `{"sensitive":"<역할>.<읽기>"}`가 설 수 있다. 읽은 값(`values`의 원소)은 표지 뒤에 `origin`, `t`, `clock`이 붙는다. 표지 객체에 `value`, `unit`, `as`가 함께 있으면 `WrongType { field: "secret" }`(또는 `"sensitive"`)다.
- **모든 줄.** `source` 바로 앞에 `redacted?`(1 이상의 정수, 0은 쓰지 않는다: `WrongType { field: "redacted" }`).
- **함께 서는 멤버(P3-N3R).** 세션의 `resource` 줄과 `artifact` 줄은 `hbs_record.md`의 표가 그 `op`와 결과에 준 멤버만 지닌다: 빠진 것은 `Missing`, 남는 것은 그 멤버의 `WrongType`이고, 쓸 때는 `Unencodable`이다. 거부되지 않은 시작·갱신·정지(`not_started` 제외)와 `attach`, `ended`에는 `session_id`가 있다(1~64바이트). `values`와 읽기의 `basis`는 결과가 `done`일 때만, `path`는 `artifacts/<call>/<name>`, `call`은 `c<n>`이나 `cmd<n>`만, `secrets.names`는 하나 이상이다.
- **판의 경계.** 판 1~6 기록 속 판 7의 줄과 멤버는 접기가 `Misplaced`로 본다(`hbs_record.md`의 「기록 판 7」).

### 가림 목록

`MASKED_TRANSCRIPT_FIELDS`에 `artifact_dir`을 더했다(P3-N3W): `device.session_start`, `device.invoke`, `command.run`의 params에서 그 값은 실행 폴더의 절대 경로라 실행마다 다르다. 손 대화록의 그 자리는 가린 `*`다. 표 인자의 경로는 이름 있는 멤버가 아니라서 목록이 아니라 자리 표시(`@TABLE@`)로 견준다(시험이 실제 경로를 자리 표시로 바꾼다, `@HASH@`의 전례).

### 손 기준과 시험

| 파일 | 꼴 | 보는 것 |
|---|---|---|
| `fixtures/s15/bundle_e/session.transcript` | `hbs-transcript 1 bundle E …` | 시뮬레이션 연결: 역할 `bus`(`rig.bus@1`) 하나, 세션 `periodic`의 시작(그 앞에 세션 항목을 담은 계획의 저장), 읽기, 갱신, 집계 읽기 둘(창을 덮은 근거, 창보다 짧은 근거), 정지와 그 뒤의 계획, 스스로 끝나는 `burst`의 시작과 `sim.advance` 중의 세션 사건과 정지, 살아 있는 세션이 있는 `device.safe`의 `sessions`와 확인 읽기 |
| `fixtures/s15/bundle_e/bench.transcript` | `hbs-transcript 1 bundle E …` | 벤치 어댑터: 장비에 사는 세션 `profile`(계획에 세션 항목과 `stopped_by` 동작 `replay_abort`), 표 인자(`@TABLE@`), 아티팩트 자리(`*`), 세션 사건(`finished`), 정지의 답의 아티팩트, 비밀의 값(`EXAMPLE-KEY-0001`), 동작 `dump`의 아티팩트, 살아 있는 세션이 있는 `device.safe` |
| `fixtures/s15/bundle_e/variants.lines` | `hbs-lines 1 bundle E` | 몸 스물다섯, 줄 차례로: 시작 둘(벤치, 시뮬레이터), 갱신, 읽기, 정지, 답 넷(값, 정지의 아티팩트, 모르는 상태 `paused`, 장비가 거절한 시작 `rejected`·`failed`), 세션 사건(어댑터 시계, 이른 쪽 모름, `detail`), 세션 항목이 든 계획, `sessions`가 든 안전의 답(멈춤, 모름, 실패와 이유), 자리가 든 호출과 아티팩트가 든 답, 집계 읽기와 근거가 든 답, 비밀의 값(벤치)과 표지(시뮬레이터), 자리와 표지가 든 `command.run`과 아티팩트가 든 끝 답, 그리고 거부하는 꼴 다섯(`seq` 0, `clock` 없는 근거, 대문자 다이제스트, 빈 `session_id`, 값이 함께 든 표지) |
| `fixtures/s15/record7/v7.lines` | `hbs-lines 1 record` | 기록 판 7의 머리 둘과 줄(`hbs_record.md`의 「기록 판 7」 손 기준) |
| `fixtures/s15/secret/redact.cases` | `hbs-redact 2` | 가림의 사례 열넷(값, 소문자·대문자 16진, 두 번, 긴 값 먼저, 왼쪽 먼저, 민감한 글 값, 민감한 `bytes` 값, 이스케이프된 꼴, 없음, 이미 있는 표지, 표지 글 안, 빈 값, 짧은 값) |

- 이 꾸러미(P3-C2)의 시험: `src/session.rs`의 `the_method_names_of_bundle_e_are_the_contracts`, `src/secret.rs`의 `the_markers_are_the_contracts_and_the_redaction_is_a_skeleton`, `tests/bundle_e`(`the_transcripts_store_each_session_s_stop_before_its_start`: 시작 전에 그 세션 항목이 든 계획의 저장이 확인됨, 세션 항목이 동작 항목 앞, 판이 하나씩 오름, 끝난 세션이 다음 계획에 없음, 안전의 답의 `sessions`가 계획의 세션 항목과 같음. `the_events_and_the_places_keep_their_rules`: 사건은 알림이고 `seq`가 1부터 하나씩, 자리와 비밀의 값은 벤치에만. `the_variants_have_the_members_of_the_contract_in_its_order`: 몸마다 위 표의 멤버 차례, 거부하는 꼴은 이름의 규칙 하나만 어김), `tests/record7`(줄의 멤버 차례, 아티팩트 결과마다 지니는 멤버, 값이 서지 않음과 `redacted`의 수), `tests/secret_cases`(`the_hand_cases_are_what_the_rule_gives`: 규칙을 시험 안에서 다시 지어 사례마다 출력과 수가 같음, 결과에 찾는 꼴이 없음, 갈래마다 사례가 있음).
- P3-N3W의 시험(`tests/bundle_e/codec.rs`, `tests/generated/bundle_e.rs`): 위 표의 묶음 E의 줄마다 읽고 같은 바이트로 쓰기(대화록은 `mask_transcript_line`을 거쳐), 거부하는 꼴 다섯의 그 멤버 거부, 몸의 뜻, 새 메서드의 방향·종류·칸, 새 멤버가 없는 앞 묶음의 몸의 바이트, 새 멤버의 차례, 가림의 자리, 멤버 하나가 빠진 몸, 모르는 멤버와 철자, 잘린 줄, 이름과 꼴의 거부, 쓰지 않는 몸, 임의의 몸의 왕복. `v7.lines`의 줄마다의 왕복은 `tests/record7`이다(P3-N3R).
- **정책.** `tools/policy/wire-fields.txt`에 메서드 이름 다섯과 멤버 이름 `session_id`, `artifact_dir`을 더했다(이 크레이트 밖의 Rust 글자 값으로 쓰지 않는다). 흔한 낱말 가운데 묶음 E가 쓰는 `basis`, `span`, `artifacts`, `sessions`, `secret`, `sensitive`는 P3-N3W가 `wire-keys.txt`에 더했다(`state`, `seq`, `samples`, `lost`, `bytes`, `sha256`은 이미 있었고 `session`은 5단계의 까닭대로 넣지 않는다). 기록 판 7만 쓰는 낱말(`secrets`, `store`, `names`, `redacted`, `media`)은 P3-N3R이 더했다.

### 구현 (꾸러미 P3-N3W)

- **코드.** 메서드 다섯은 `device::Method`(`DeviceSessionStart`, `DeviceSessionUpdate`, `DeviceSessionRead`, `DeviceSessionStop`, `DeviceSessionEvent`), 몸의 자료는 `hbs_wire::session`, 코덱은 `src/bodies/session.rs`다. 앞 묶음의 구조체가 얻은 필드: `SafePlanEntry::session_id`, `SafeDone::sessions`, `Invoke::artifact_dir`, `Invoked::basis`·`artifacts`, `command::Run::artifact_dir`, `command::Finished::artifacts`(모두 `Option`이고 `None`이면 멤버가 없다). `ArgSlot::value`는 값이면 `Some`, 표지면 `None`이다. 표지의 타입 `SecretMarker`는 `hbs_wire::session`도 내보낸다.
- **쓸 때의 거부.** `session_id`의 길이, 사건의 `seq` 0, `sha256`의 꼴, 한 배열의 같은 `name`은 쓸 때도 읽을 때와 같은 `WrongType`이다. 빈 `values`를 든 `SessionReply`는 `Unencodable`이다(`{}`로 쓰지 않는다). 받은 `{}`는 빈 목록으로 지닌다.
- **표지.** 멤버 `secret`이 있는 인자를 먼저 본다: `secret`과 `sensitive`가 함께 있으면 `WrongType { field: "secret" }`다. 이름이 아닌 글, `<역할>.<읽기>`의 꼴이 아닌 글도 그 멤버의 `WrongType`이다.
- **받는 쪽은 아직 모른다.** 새 멤버를 코덱이 읽게 되어 「모르는 멤버」의 거부가 더는 그것을 막지 않는다. 그래서 받는 쪽이 스스로 막는다.

| 받는 쪽 | 받은 것 | 답 |
|---|---|---|
| 어댑터 런타임(`hbs_adapter`) | `device.session_start` | `unsupported`(안전 전용 장치는 `rejected`) |
| | `device.session_update`, `read`, `stop` | `rejected`(모르는 `session_id`) |
| | 세션 항목이 든 `device.safe_plan` | `unsupported`. 계획 전체를 받지 않고 앞에 저장한 계획이 남는다 |
| | `artifact_dir`이 든 `device.invoke` | `unsupported` |
| | 표지 인자가 든 `device.invoke` | `rejected` |
| 시뮬레이터 호스트(`hbs_simhost`) | 묶음 E | 거절하지 않고 돌린다(꾸러미 P3-N2S, `hbs_sim.md`의 「P3-N2S」) |
| `calc` 팩(`hbs_cmd_calc`) | `artifact_dir`이나 표지 인자가 든 `command.run` | `rejected` |
| 링크(`hbs_link`) | `sessions`가 든 `device.safe`의 답, `artifacts`가 든 `device.invoke`의 답 | 통째로 알아듣지 못함(원문). 집계의 `basis`는 위 「집계의 근거」대로 받는다(꾸러미 P3-AGG) |
| | `artifacts`가 든 `command.run`의 답 | 알아듣지 못함 |
| | 표지 인자가 든 `host.invoke` 콜백 | `rejected`(`invalid_body`) |
| | 호스트가 보내려는 세션 항목이 든 계획(`ControlRequest::SafePlan`) | 보내지 않고 오류 |

- 열리지 않은 장치와 읽히지 않는 `params`는 지금처럼 `rejected`다. 어댑터가 세션 항목이 든 계획에 답하는 오류 종류는 코덱이 `session_id`를 몰랐을 때와 같다(`unsupported`).

## UXR-C4: 멈춤의 이름과 멈춘 까닭, 수동 읽기의 값, 허가, 팩의 템플릿·바뀐 파일·적합성 (계약 변경 UXR-C4, ADR 0072)

UI/UX 리뷰 물결 3의 전송 몫이다([ADR 0072](../adr/0072-ui-review-wave-3.md)). 엔진 제어 통로(`hbs_wire::control`)의 더하기뿐이고 장비 쪽 묶음과 기록 줄은 바뀌지 않는다.

- **묶음과 동결.** 닿는 것은 5단계 끝(2026-11-24)에 동결한 제어 통로의 추가분이다(33절: 디버그, 수동 조작과 모니터, 팩 관리. 그 뒤 자라는 규칙으로 더한 「FX-LIVE」와 「기대 다이제스트」 포함). 이 절은 그 위에 자라는 규칙(14절, `architecture/interfaces.md` 5장)으로 선택 멤버, 작업의 철자, 메서드 하나를 더한다. 동결한 요청·답·통지의 바이트는 바뀌지 않는다: 새 멤버를 쓰지 않는 몸은 앞과 같은 바이트다. `CONTROL_PROTOCOL`과 `PROTOCOL`은 1 그대로이고 `RECORD_VERSION`은 오르지 않는다(기록 줄이 바뀌지 않는다). 앞의 손 기준(`fixtures/s5/control/`, `fixtures/s9/live/`, `fixtures/s10/control/pack-digest.transcript`)은 판과 바이트가 그대로다.
- **상태.** 구현됨: 코덱과 호스트는 꾸러미 UXR-W3H(`template`), UXR-W3I(`permit.manage`), UXR-W3J(이름과 멈춘 까닭), UXR-W3L(수동 읽기의 값), UXR-W3O(바뀐 파일과 적합성)가 넣었다(아래 그 절). 3단계 엔진 꾸러미를 기다리지 않았다(판정 UXR-W의 「UXR-C4」 13): P3-N2~N6은 이 구현이 든 크레이트에서 시작한다. 아직 동결하지 않았다: 이 절의 동결은 그 구현 꾸러미가 손 기준과 소비자를 등록한 뒤에 주도 세션이 정한다.
- **새 손 기준.** `fixtures/s16/control/`에 둔다(아래 「손 기준」). 구현 꾸러미가 이 절의 글대로 손으로 썼다(시험 대상 코드가 만든 바이트를 쓰지 않는다). 판 필드는 줄 파일 `hbs-lines 1 control`, 대화록 `hbs-transcript 1`이다.

### 멈춤의 이름과 멈춘 까닭 (「FX-LIVE」를 넓힌다)

설계 8장의 "멈춘 자리의 이름"과 "멈춘 까닭"의 전송이다. 엔진이 이미 쥔 것만 싣고, 이것을 위해 장비를 읽거나 식을 계산하지 않는다(`hbs_engine.md`의 「UXR-C4」).

- **요청.** `run.debug_start`에 선택 멤버 `values`(불, `inspect` 뒤)를 더한다: `…, pause_on_failure, inspect?, values?`. `"values":true`가 그 실행의 멈출 때마다 이름의 값과 멈춘 까닭을 청한다. `"inspect":true`와 함께만 실을 수 있다: `inspect` 없이 있으면 읽기와 쓰기가 `WrongType { field: "values" }`로 거부한다. 없으면 시작과 그 실행의 모든 관찰의 바이트는 앞과 같다. `DebugStart::values: Option<bool>`.
- **관찰.** `inspection`(`run.debug_changed`와 `run.debug_inspection`의 것)의 멤버 차례가 `held, held_omitted, targets, targets_omitted, observers, observers_omitted, bindings?, bindings_omitted?, stopped_by?`가 된다.
  - `bindings`와 `bindings_omitted`는 `values`를 청한 시작의 들여다보기에 늘 함께 있고(이름이 없으면 `[]`와 0), 청하지 않은 시작의 것에는 둘 다 없다. 하나만 있는 몸은 거절한다.
  - `stopped_by`는 `values`를 청한 시작의, 상태가 `at-failure`인 관찰에만 올 수 있다. 다른 상태의 `stopped_by`는 읽기와 쓰기가 거절한다. `at-failure`인데 없으면 엔진이 멈춘 까닭을 주지 않은 것이다(받는 쪽은 `알 수 없음`으로 보인다).
- **`bindings`의 원소.** `kind, name, step, state, value?, origin?, computed_from?, not_known?, why?`. 멈춘 자리의 파일 범위와 테스트에서 이름 붙은 슬롯을 계획의 슬롯 차례로 싣는다. `INSPECTION_ENTRIES_MAX`(64)개까지이고 넘친 수는 `bindings_omitted`가 센다(다른 세 목록과 같은 규칙: 넘친 목록은 읽기와 쓰기가 거절한다).
  - `kind`: `let`(`let`이 묶은 이름) 또는 `loop`(`for each`의 반복 변수). 그 밖의 철자는 원문 그대로 지닌다. 핸들은 싣지 않는다(`held`의 `handle`이 있다).
  - `name`: `$` 없는 이름. `step`: 그 이름을 붙인 줄의 단계 참조(계획의 꼴, `iter:` 조각 없음).
  - `state`와 그것이 지니는 멤버. 알려진 상태는 자기 멤버만 지니고 그 밖은 거절한다. 모르는 철자는 원문 그대로 지닌다.

    | `state` | 뜻 | 지니는 멤버 |
    |---|---|---|
    | `value` | 그 이름이 값을 쥐고 있다 | `value`(기록 줄의 값 꼴: 양 `{"value","unit"}`이나 낱말 `{"value"}`, 8절), `origin?`(기록의 `origin` 철자. `loop`에는 없다: 반복 변수는 계획이 적은 값이다. `let`에는 엔진이 쥔 출처가 있을 때 있다: 장비와 코드 명령이 준 값에는 늘 있고, 반복 변수나 그 복사를 옮겨 적은 `let`에는 없다. 받는 쪽은 출처 없는 값을 계획이 적은 값으로 보인다), `computed_from?`(출처가 `computed`일 때만, 기록 판 5의 `let` 줄과 같은 꼴), `not_known?`(`true`일 때만 쓴다: 그 낱말은 필드가 "모름"으로 선언한 낱말이다) |
    | `empty` | 이 실행이 그 이름의 줄에 아직 닿지 않았다 | 없음 |
    | `missing` | 그 줄이 돌았고 값을 내지 못했다 | `why`: `failed`(판정으로 값이 없다: 실패나 판정 불가) 또는 `errored`(`done`으로 끝나지 않았거나 멈춤이 돌지 않게 했다) |
    | `sensitive` | 민감한 읽기의 `let`이다([ADR 0062](../adr/0062-secrets-and-masking.md)) | 없음. 값은 싣지 않는다 |

  - `kind` `loop`의 `origin`, `state` `value` 밖의 `value`는 거절한다. 값이 없는 상태를 0이나 빈 낱말의 `value`로 쓰지 않는다.
  - 이름의 값에는 시각 멤버가 없다. 엔진이 이름에 쥔 것은 값과 출처다. 그 값의 증거 구간과 시계는 기록의 그 `let` 줄(`step`으로 찾는다)에 있다.
- **`stopped_by`.** `cause, step?, verdicts, verdicts_omitted`.
  - `cause`: `failure`(실패 판정이 그 부분을 멈췄다. `on fail continue`의 step 멈춤도 이것이다) 또는 `error`(오류가 멈췄다: `done`으로 끝나지 않은 동작이나 읽기, 가드의 거부, 오류 판정, 준비의 통과 아닌 판정). 그 밖의 철자는 원문 그대로 지닌다. `watch` 위반과 답 없는 사람의 줄은 실패에서 멈추지 않으므로(`hbs_engine.md`) 철자가 없다.
  - `step`: 멈추게 한 줄의 단계 참조(실행의 꼴). 엔진이 그 줄을 알 때만 있다.
  - `verdicts`: 멈춤을 낸 판정 줄들의 사본이고 기록에 쓴 차례다. 원소는 `step, mode, verdict, reason?, value?, origin?, evidence?, clock?`이고 철자와 꼴은 기록의 `verdict` 줄의 같은 이름의 멤버와 같다(`hbs_record.md` 4.2절, 5.2절). `evidence`가 있으면 `clock`이 있다. 판정 줄이 아닌 것이 멈추게 했으면(동작의 실패, 거부) 빈 목록이고 `step`이 그 줄이다. `INSPECTION_ENTRIES_MAX`개까지이고 넘친 수는 `verdicts_omitted`다.
  - 엔진은 기록에 쓴 값만 싣는다. 견준 경계를 다시 계산하지 않는다. 민감한 값을 판정한 줄은 기록이 쓴 그대로 표지를 싣는다(기록 판 7, 「P3-C2」의 「비밀」): 사본이 기록보다 더 드러내지 않는다.
- **Rust.** `control::{BindingEntry, BindingKind, BindingState, MissingWhy, StoppedBy, StopCause, StoppedVerdict}`, `Inspection::bindings: Option<(Vec<BindingEntry>, u64)>`, `Inspection::stopped_by: Option<StoppedBy>`. 이름은 구현 꾸러미가 계약 변경 없이 다듬을 수 있고 바이트는 이 절의 것이다.
- **가림.** 25.4절 그대로다(`run`). 새 멤버에 경로와 주소가 없다.

### 수동 읽기의 값

- **요청.** `bench.manual`의 요청에 선택 멤버 `values`(불, 마지막 멤버)를 더한다. `"values":true`가 읽기의 답에 읽은 값을 청한다. 동사의 요청에 있으면 읽기와 쓰기가 `WrongType { field: "values" }`로 거부한다. 없으면 요청과 답의 바이트는 앞과 같다.
- **답.** 수동 결과의 멤버 차례가 `session, directory, number, outcome, detail?, readings?`가 된다. `readings`는 `values`를 청한 읽기의 답 가운데 `outcome`이 `done`인 것에만 있고(필드가 없는 답이면 `[]`), 그 밖의 답의 `readings`는 거절한다.
  - 원소는 모니터 읽기의 꼴이다(`bench.monitor`의 `readings` 원소: 역할, 읽기, 필드, 값, 출처, 원천, 시계, 구간). 값은 엔진이 그 요청으로 기록에 쓴 `read` 사건(`cause` `manual`, `hbs_record.md`의 「수동 조작 기록」)의 `values`와 같은 값이다. 원천은 `bench`다.
  - 값을 내지 못한 필드를 0으로 쓰지 않는다. 그런 읽기는 `outcome`이 `done`이 아니고 `readings`가 없다.
- **Rust.** `ManualRequest::values: Option<bool>`, `ManualResult::readings: Option<Vec<MonitorReading>>`.

### 허가: `permit.manage`

이 PC의 무인 실행 허가를 나열하고 하나를 거둔다(ADR 0072의 결정 1). 발급은 지금처럼 무장 대화상자의 길이고 이 메서드에 없다.

- **메서드.** `permit.manage`(클라이언트 → 엔진, 요청, 정상 차선). `pack.manage`를 받는 연결에서 받는다: 벤치 연결이 없어도 된다. `Method::PermitManage`.
- **요청.** `operation, permit?`. `operation`은 `list` 또는 `revoke`다. `permit`은 `revoke`에만 있고 그때 필수다: 거둘 허가의 id(`hbs run --arm`이 받는 id) 하나다. 모르는 `operation`과 `list`의 `permit`은 거부한다.
- **답.** `listed_utc?, permits, revoked?`.
  - `listed_utc`: 엔진 호스트가 답을 지은 때의 UTC 초(정수). `expired`를 그 순간에 판단했다. 호스트가 시계를 UTC 초로 읽지 못하면 없고, 그때 원소의 `expired`도 없다(받는 쪽은 만료 여부를 `알 수 없음`으로 보인다. 지났다고도 안 지났다고도 하지 않는다).
  - `permits`: 그 작업 뒤 허가 파일에 있는 모든 허가이고 파일의 차례다. 원소는 `permit, bench, profile, devices, expires_utc, expired?, test_bundle?, without_watchdog`: 허가의 id, 벤치 이름, DUT 프로필 이름, 묶인 장비의 목록(원소 `device, identity`: 장비 이름과 저장된 신원 상태의 철자 `matched`·`not_declared`·`unverifiable`·`mismatched`), 만료(저장된 UTC 초 그대로), 만료 여부(`listed_utc >= expires_utc`, 엔진의 규칙), 테스트 묶음 다이제스트(묶였을 때만), 워치독 없는 무인 실행을 허용했는지. 값은 `hbs permit list --format csv`의 같은 칸과 같은 사실이다(`hbs_cli.md`의 FX-CLI2 절). 장비가 보고한 신원 값(시리얼 같은 것)과 안전 지문은 싣지 않는다.
  - `revoked`: `revoke`의 답에만 있고 지운 허가의 id다.
- **`revoke`의 뜻.** 그 id의 허가 하나를 PC 저장소의 허가 파일에서 지운다. 만료된 허가도 거둘 수 있다. 다른 허가와 다른 저장 파일은 건드리지 않는다. 그 id가 없으면 오류 답 `invalid_request`/`permit_unknown`이고 아무것도 쓰지 않는다(29절의 입력 거부와 같은 꼴: `data.kind` `invalid_request`, `data.detail` `permit_unknown`. 호스트의 이유 `data.reason`은 두 언어다). 저장소를 읽거나 쓰지 못하면 그 오류의 답이다. 거두기는 무장을 풀지 않고 진행 중인 실행을 멈추지 않는다: 허가는 실행을 시작할 때 엔진이 검사한다(`hbs_engine.md`의 「4단계 벤치의 무인 허가」). 거둔 뒤 그 id로 시작하는 실행은 허가 없음으로 거부된다.
- **사람만.** 이 메서드를 부르는 AI 조작 도구는 없다(`hbs_control_mcp.md` 3.6절). 화면은 `revoke`를 사람의 확인 창 뒤에만 보낸다(`ux.md` 2.3절).
- **Rust.** `control::{PermitAction, PermitOperation, PermitReport, PermitEntry}`.

### 팩 관리: 템플릿 두기, 바뀐 파일, 적합성 시험 (「팩 관리자」를 넓힌다)

- **작업의 철자.** `pack.manage`의 `operation`에 `template`과 `test`를 더한다(`inspect`, `install`, `enable`, `disable`, `develop`, `template`, `test`). 요청의 멤버 차례는 그대로다(`operation, folder, project?, interpreter?, expected?, confirmation?, revoke?, expected_digest?`).
- **`template`.** 제품에 실린 템플릿 하나를 프로젝트의 팩 자리에 둔다(ADR 0072의 결정 1).
  - 요청: `folder`는 템플릿 폴더의 절대 경로이고 `project`가 필수다. 그 밖의 선택 멤버는 실을 수 없다.
  - 엔진은 `folder`가 자기 제품 폴더의 `templates\` 바로 아래 폴더인지 스스로 확인한다(받은 경로를 믿지 않는다). 아니면 `invalid_request`로 거부한다(호스트의 이유는 두 언어다). 매니페스트를 읽어 팩 id를 얻고, 매니페스트와 나열 파일을 폴더 설치와 같은 검사(고정 핸들, 재분석 지점, 이름, 상한)로 읽어 `<프로젝트>\.hbstudio\packs\<팩 id>\`에 새 폴더로 쓴다. 그 자리에 무엇이 있으면 거부하고 아무것도 쓰지 않는다(덮지 않는다). 실패하면 그때까지 만든 것을 지운다.
  - 답: 둔 폴더의 검사 결과다(`place` `project`, `state`는 그 폴더의 허용 상태: 보통 `not_enabled`). 두는 것은 허용이 아니다. 허용은 `enable`의 길이고 사람의 팩 id와 확인이 필요하다.
- **`test`.** 그 폴더의 팩에 적합성 시험을 돌린다(ADR 0072의 결정 4, ADR 0060의 결정 5를 대체).
  - 요청: `folder`, 프로젝트 자리의 팩이면 `project`, 인터프리터를 선언한 팩이면 `interpreter`, 화면이 본 `expected`(id·판·다이제스트). 엔진은 표시한 것을 다시 읽어 같은지 확인하고 다르면 거부한다(다른 작업과 같다).
  - 엔진은 명령줄 `hbs pack test <폴더>`가 부르는 것과 같은 함수로 돈다: 같은 러너(`hbs_link`의 적합성 세션), 같은 제품 벡터, 같은 기한(연결의 `LIMIT`과 호출의 기한, 코드 상수), 같은 거부(상대 선언이 없는 실행 드라이버, 시험할 드라이버 없음), 같은 PC 저장소 기록(팩 id·판·다이제스트·드라이버별 능력의 수준). 실제 포트를 열지 않는다. 이 요청만의 기한이나 설정은 없다.
  - 답: 시험이 끝난 뒤에 온다. 검사 결과에 선택 멤버 `conformance`가 더해진다. 그동안 그 연결의 다른 `pack.manage`는 오류 답 `busy`(107)다: 이미 진행 중인 요청과 충돌한다(29절). 멈추는 요청은 없다.
  - 준비에서 거부되면(위의 거부) 답이 아니라 오류 답이고 호스트의 이유는 두 언어다.
- **검사 결과의 새 멤버.** 멤버 차례가 `pin, folder, place, state, inspection?, grant?, conflict?, digest_match?, changes?, changes_omitted?, conformance?`가 된다.
  - `changes`와 `changes_omitted`: `state`가 `changed`(허용 뒤 바뀜)이고 그 허용 기록이 파일별 다이제스트를 지닐 때만 함께 있다. 원소는 `path, change, granted?, current?`: 나열 파일의 경로, `modified`·`added`·`removed`(모르는 철자는 값으로 남는다), 허용 때의 다이제스트(`added`에는 없다), 지금의 다이제스트(`removed`에는 없다). 차례는 매니페스트의 나열 차례이고 없어진 파일이 그 뒤에 온다. 256개까지이고 넘친 수는 `changes_omitted`다. 허용 기록이 파일별 다이제스트를 지니지 않으면(이 멤버 전에 쓴 기록) 두 멤버가 없다: 받는 쪽은 무엇이 바뀌었는지 `알 수 없음`으로 보이고 두 팩 다이제스트(`grant.pin.digest`, `pin.digest`)를 보인다. 허용 기록에 파일별 다이제스트를 적는 것은 `enable`과 `develop`의 엔진 쪽 일이다(`hbs_machine_store.md`의 몫).
  - `conformance`: `test`의 답에만 있다. `verdict, failures, failures_omitted, notes`.
    - `verdict`: `passed` 또는 `failed`(`conformance.md` 2절의 전체 판정). 능력별 수준은 같은 답의 `inspection.verification`이 시험 뒤의 값으로 싣는다.
    - `failures`의 원소: `driver, type, capability, vector, step, detail, sent?, received?`. `step`은 0부터 센다. `detail`은 `kind`(원인의 종류 `conformance_failed`, `not_executed`)와 두 언어의 글 `text` `{"en","ko"}`다. `sent`와 `received`는 그 단계의 원문 바이트(16진 글)이고 없으면 멤버가 없다. 64개까지이고 넘친 수는 `failures_omitted`다. 내용은 `hbs pack test`가 실패 줄에 쓰는 것과 같다.
    - `notes`: 러너의 노트(`형식만 본다`, `제공 안 됨` 같은 것)이고 원소는 `driver, capability, text`(`text`는 두 언어의 짝)다.
  - 통과는 `자기 시뮬레이션과 일치`까지다. 답에 실장비 검증의 수준은 없다. 화면은 결과에 고정 문구 `실장비 검증 아님`을 붙인다(`ux.md` 2.4절).
- **Rust.** `PackOperation::{Template, Test}`, `PackReport::{changes, conformance}`, `control::{FileChange, FileChangeKind, ConformanceResult, ConformanceFailure, ConformanceNote}`.

### 손 기준 (구현 꾸러미가 쓴다)

| 파일 | 꼴 | 담을 것 |
|---|---|---|
| `fixtures/s16/control/values.transcript` | `hbs-transcript 1` | `"inspect":true,"values":true`의 디버그 시작. 중단점의 관찰(`bindings`: 값을 쥔 `let`, 출처 없는 `loop`, `empty`), 계속, 실패에서 멈춘 관찰(`stopped_by`: `cause` `failure`, 판정 줄 하나의 값과 출처와 증거 구간), 그 토큰의 정지와 답 |
| `fixtures/s16/control/values.lines` | `hbs-lines 1 control` | 대화록에 없는 꼴: `missing`의 두 까닭, `sensitive`, `not_known`, `computed_from`, 넘친 수, `cause` `error`와 빈 `verdicts`, `stopped_by` 없는 `at-failure`. 거절하는 꼴: `inspect` 없는 `values`, `bindings` 없는 `bindings_omitted`, `loop`의 `origin`, `empty`의 `value`, `at-breakpoint`의 `stopped_by` |
| `fixtures/s16/control/manual-values.transcript` | `hbs-transcript 1` | `"values":true`의 수동 읽기와 `readings`를 지닌 답, 같은 읽기의 청하지 않은 답(앞과 같은 바이트), 동사에 실은 `values`의 거부 |
| `fixtures/s16/control/permits.transcript` | `hbs-transcript 1` | `list`와 그 답(살아 있는 허가 하나, 만료된 허가 하나), `revoke`와 그 답, 없는 id의 `permit_unknown`. 이름은 `example_permit` 같은 가짜만 쓴다 |
| `fixtures/s16/control/pack-flow.transcript` | `hbs-transcript 1` | `template`과 그 답, 있는 자리의 거부, `changed`인 팩의 `inspect`와 `changes`, 파일별 다이제스트 없는 허용 기록의 `inspect`, `test`와 통과한 답, 실패 하나를 지닌 답. 다이제스트는 꼴만 맞춘 자리 표시 값이다 |

- 소비자의 시험은 구현 꾸러미가 등록한다: 이 크레이트의 `tests/control`(줄마다 읽고 같은 바이트로 쓰기, 거절하는 꼴), 엔진 쪽 `hbs_cli`, 클라이언트 쪽 `hbs_engine_client`, 모델 쪽 `hbs_runs`·`hbs_station`. 앞 묶음의 손 대화록이 그대로 통과하는 것도 본다.
- 정책: 새 메서드 이름과 멤버 이름(`permit.manage`, `bindings_omitted`, `verdicts_omitted`, `changes_omitted`, `failures_omitted`, `listed_utc`, `permit_unknown`)을 `tools/policy/wire-fields.txt`에, 흔한 낱말(`values`, `bindings`, `stopped_by`, `readings`, `changes`, `conformance`, `failures`, `notes`, `cause`, `why`, `permits`, `revoked`, `granted`, `current`)을 `wire-keys.txt`에 더하는 것은 구현 꾸러미가 범위 파일의 `protected` 줄로 한다.

## 꾸러미 UXR-W3H: `pack.manage`의 작업 `template` (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 H)

- **구현됨.** 위 「UXR-C4」의 「팩 관리」 가운데 `template`만이다: `PackOperation::Template`(철자 `template`, 표의 수 6). 요청과 답의 멤버와 차례는 그대로다(`PackAction`, `PackReport`). `test`, `changes`, `conformance`, `permit.manage`, `values`·`bindings`·`readings`는 다른 묶음의 꾸러미가 넣는다.
- **코덱의 몫.** 코덱은 철자만 더한다. "`project`가 필수이고 그 밖의 선택 멤버는 실을 수 없다"는 다른 작업의 요건(`enable`의 `confirmation` 같은 것)처럼 엔진 호스트가 본다(`hbs_cli.md`의 「꾸러미 UXR-W3H」): 코덱은 그런 몸을 읽고 쓴다.
- **손 기준.** `fixtures/s16/control/pack-flow.transcript`(`hbs-transcript 1 control`, 손으로 씀): `template` 요청(템플릿 폴더, 프로젝트, 다른 멤버 없음)과 둔 폴더의 검사 답(`place` `project`, `state` `not_enabled`, `grant` 없음), 같은 요청의 두 번째와 그 거부(`invalid_request`/`bench_request_refused`, 호스트의 이유 두 언어 `… : already in the project pack location` / `… : 프로젝트 팩 자리에 이미 있음`). 「UXR-C4」의 표가 이 파일에 함께 둔다고 적은 바뀐 파일과 적합성 시험의 줄은 묶음 O의 꾸러미가 더한다.
- **시험.** `tests/control/template.rs`의 `a_template_placed_in_the_project_crosses_with_its_bytes`(줄마다 값과 같은 바이트, 다른 철자는 `Known::Unrecognized`), `tests/control/mod.rs`의 철자 표. 앞 묶음의 손 대화록(`fixtures/s5/control/pack-management.transcript`, `fixtures/s10/control/pack-digest.transcript`)은 그대로 통과한다.
- **정책.** `template`은 작업의 값이고 필드 이름이 아니다. `tools/policy/wire-fields.txt`·`wire-keys.txt`는 필드 이름과 키만 싣고 작업의 철자(`inspect`, `develop` 같은 것)를 싣지 않으므로 더하지 않았다.

## 꾸러미 UXR-W3I: 메서드 `permit.manage` (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 I)

- **구현됨.** 위 「UXR-C4」의 「허가: `permit.manage`」 그대로다: `Method::PermitManage`(철자 `permit.manage`, 클라이언트 → 엔진, 요청, 정상 차선, 표의 수 33), `control::{PermitOperation, PermitAction, PermitReport, PermitEntry, PermitDevice}`. 작업의 철자는 `list`, `revoke`(표의 수 2)다. 장비의 신원 철자는 관찰의 `DeviceIdentity`(`matched`·`not_declared`·`unverifiable`·`mismatched`)를 그대로 쓴다. 없는 id의 거부 세부는 상수 `control::PERMIT_UNKNOWN`(`permit_unknown`)이다.
- **코덱의 몫.**
  - 요청 `operation, permit?`: 모르는 작업은 철자 그대로 지닌다(`Known::Unrecognized`). "`list`의 `permit`, `permit` 없는 `revoke`, 모르는 작업은 거부한다"는 엔진 호스트가 본다(`hbs_cli.md`의 「꾸러미 UXR-W3I」). 코덱은 그 몸을 읽고 쓴다.
  - 답 `listed_utc?, permits, revoked?`, 원소 `permit, bench, profile, devices, expires_utc, expired?, test_bundle?, without_watchdog`, 장비 `device, identity`. `expired`는 `listed_utc`가 있을 때 모든 원소에 있고 없을 때 어느 원소에도 없다: 어긋난 몸은 읽기와 쓰기가 거절한다(`Unencodable`). `test_bundle`은 저장소의 꼴(`sha256:`과 소문자 16진 64자)이고 다른 꼴은 거절한다. 모르는 신원 철자는 값으로 남는다.
- **가림.** 새 멤버에 경로와 주소가 없다. `MASKED_TRANSCRIPT_FIELDS`는 그대로다.
- **손 기준.** `fixtures/s16/control/permits.transcript`(`hbs-transcript 1 control`, 손으로 씀): `list`와 그 답(`listed_utc` 1900000000, 만료 전 허가 `example_permit`, 만료된 허가 `expired_permit`: 장비 둘, 테스트 묶음, 워치독 예외), `revoke` `expired_permit`과 남은 하나와 `revoked`를 지닌 답, 없는 id `absent_permit`의 `revoke`와 오류 답(`invalid_request`/`permit_unknown`, 호스트의 이유 `Permit absent_permit not found` / `허가 absent_permit 없음`).
- **시험.** `tests/control/permits.rs`의 `the_permits_are_listed_and_one_revoked_with_their_bytes`(줄마다 손으로 쓴 값과 같고 같은 바이트로 쓴다), `the_permit_answer_keeps_its_expiry_state_with_its_moment`(모르는 작업과 신원의 철자, 시각 없는 만료 여부와 만료 여부 없는 시각의 거절, 꼴이 다른 테스트 묶음의 거절), `tests/control/mod.rs`의 메서드 표. AI 조작의 도구 표에 허가 도구가 없다는 것은 `tests/operate/tools.rs`의 `no_tool_lists_or_revokes_a_permit`가 본다(허가를 부르는 이름의 `tools/call`이 인자를 보기 전에 `unknown_tool`, 표는 서른다섯 그대로). 앞 묶음의 손 대화록은 그대로 통과한다.
- **정책.** `tools/policy/wire-fields.txt`에 `permit.manage`, `listed_utc`, `permit_unknown`을, `wire-keys.txt`에 `expired`, `permits`, `revoked`를 더했다. 나머지 멤버(`permit`, `bench`, `profile`, `devices`, `device`, `identity`, `operation`, `expires_utc`, `test_bundle`, `without_watchdog`)는 이미 목록에 있다.

## 꾸러미 UXR-W3J: 멈춤의 이름과 멈춘 까닭 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 J)

- **구현됨.** 위 「UXR-C4」의 「멈춤의 이름과 멈춘 까닭」 그대로다: `DebugStart::values`, `Inspection::bindings: Option<(Vec<BindingEntry>, u64)>`, `Inspection::stopped_by: Option<StoppedBy>`, `control::{BindingEntry, BindingKind, BindingState, MissingWhy, StoppedBy, StopCause, StoppedVerdict}`. `BindingState`는 상태의 철자 표(`value`, `empty`, `missing`, `sensitive`)이고 원소는 멤버를 평평하게 지닌다(모르는 철자의 원소도 멤버를 그대로 지닌다). 값은 `device::ArgValue`(기록 줄의 값 꼴), 판정 낱말은 `hbs_schema::VerdictKind`와 `reason`(`Verdict::from_parts`가 맞는 짝만 받는다)이다.
- **거절.** 읽기와 쓰기가 같다: `inspect`가 `true`가 아닌 `values`(`WrongType { field: "values" }`), `bindings`나 `bindings_omitted` 하나만, 상한 넘은 `bindings`와 `verdicts`, `at-failure`가 아닌 관찰의 `stopped_by`, 자기 상태의 멤버가 아닌 원소(`value`의 값 없음, `computed`와 `computed_from`이 어긋남, `missing`의 `why` 없음, `empty`·`sensitive`의 값·출처), `loop`의 `origin`, `"not_known":false`, 증거 구간만 있고 시계 없는 판정 줄. `run.debug_inspection`의 몸에는 상태가 없어 `stopped_by`의 자리는 받는 쪽이 본다(`hbs_engine_client`).
- **동결한 바이트.** 새 멤버를 쓰지 않는 몸은 앞과 같은 바이트다: `fixtures/s9/live/`와 `fixtures/s5/control/`의 손 기준이 그대로 읽고 써진다(`tests/control/values.rs`의 `without_the_request_the_bytes_are_those_of_before`, `live.rs`, `debug.rs`).
- **손 기준.** `fixtures/s16/control/values.transcript`(`hbs-transcript 1 control`): 악수, `"inspect":true,"values":true`의 디버그 시작, 중단점의 관찰(값과 출처를 쥔 `let`, 출처 없는 `loop`, `empty`), 계속, `running`, 실패의 관찰(`stopped_by`: `failure`, 줄, 판정 줄 하나의 값·출처·증거 구간·시계), 정지. `values.lines`(`hbs-lines 1 control`): 받는 꼴 셋(`missing`의 두 까닭, `sensitive`, `not_known`, `computed_from`, 넘친 수 7 / `error`와 빈 `verdicts` / `stopped_by` 없는 `at-failure`)과 거절하는 꼴 다섯(`inspect` 없는 `values`, `bindings` 없는 `bindings_omitted`, `loop`의 `origin`, `empty`의 `value`, `at-breakpoint`의 `stopped_by`). 소비자: 이 크레이트의 `tests/control/values.rs`, `hbs_engine_client`의 `tests/live`, `hbs_runs`의 `tests/runs/values.rs`.
- **정책.** `wire-fields.txt`에 `bindings_omitted`, `verdicts_omitted`, `wire-keys.txt`에 `bindings`, `stopped_by`, `why`, `verdicts`, `not_known`을 더했다. `stopped_by`는 위 「UXR-C4」의 정책 줄과 달리 `wire-keys.txt`에 두었다: 세션 타입 선언의 TOML 키이기도 해서 `hbs_catalog`가 그 낱말을 글 리터럴로 읽는다(JSON 키로만 거부한다).
- **출처 없는 `let`(수정 회차 2. 위 표의 `origin?`을 이 사실에 맞췄다).** 반복 변수(또는 그 복사)를 복사한 `let`(`let copy = $level`)은 엔진이 쥔 출처가 없어 `origin` 없이 온다(기록의 그 `let` 줄도 `from`만 있고 `origin`이 없다). 엔진은 장비·코드 명령이 준 값마다 출처를 주므로 출처 없는 `let` 값은 계획이 적은 값의 복사다. 화면은 반복 변수와 같은 `없음(계획이 적은 값)`을 보인다.
- **가림.** 25.4절 그대로다. 새 멤버에 경로와 주소가 없다.

## 꾸러미 UXR-W3L: 수동 읽기의 값 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 L)

- **구현됨.** 위 「UXR-C4」의 「수동 읽기의 값」 그대로다: `ManualRequest::values: Option<bool>`(마지막 멤버), `ManualResult::readings: Option<Vec<MonitorReading>>`(마지막 멤버, 원소는 `bench.monitor`의 `readings` 원소와 같은 코덱).
- **거절.** 읽기와 쓰기가 같다. 동사(`invoke`)의 `values`는 값이 무엇이든 `WrongType { field: "values" }`, `outcome`이 `done`이 아닌(이 판이 모르는 철자 포함) 답의 `readings`는 `WrongType { field: "readings" }`다. `"values":false`의 읽기는 받고 그 바이트로 쓴다. 빈 `readings`(`[]`, 필드가 없는 읽기)와 없는 `readings`는 다른 값이다. 청하지 않은 답의 `readings`는 몸만으로는 모르므로 클라이언트가 본다(`hbs_engine_client.md`).
- **상한.** `readings`에 원소 수의 상한을 두지 않았다: 한 읽기의 필드는 타입 선언이 정하고, 잘라서 싣지 않는다.
- **동결한 바이트.** 새 멤버를 쓰지 않는 요청과 답은 앞과 같은 바이트다: `fixtures/s5/control/manual.transcript`, `manual-results.cases`, `fixtures/s9/live/manual.transcript`가 그대로 읽고 써진다.
- **손 기준.** `fixtures/s16/control/manual-values.transcript`(`hbs-transcript 1 control`, 손으로 씀): `"values":true`의 읽기와 필드 둘을 지닌 답, 같은 읽기의 청하지 않은 요청과 답, `values`를 실은 동사와 그 거부(`invalid_request`/`invalid_body`). 소비자: 이 크레이트의 `tests/control/manual_values.rs`, `hbs_engine_client`의 `tests/bench`, `hbs_cli`의 `tests/bench_run/interactive/manual.rs`(동사 줄).
- **시험.** `tests/control/manual_values.rs`의 `a_manual_read_asks_for_its_values_and_its_answer_holds_them`, `a_verb_asks_for_no_values_and_only_a_done_answer_holds_them`.
- **정책.** `values`와 `readings`는 이미 `tools/policy/wire-keys.txt`에 있다. 두 정책 파일은 바뀌지 않았다.
- **가림.** 25.4절 그대로다. 새 멤버에 경로와 주소가 없다.

## 꾸러미 UXR-W3O: 바뀐 파일과 적합성 시험 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 O)

- **구현됨.** 위 「UXR-C4」의 「팩 관리」의 나머지다: `PackOperation::Test`(철자 `test`, 표의 수 7), `PackReport::changes: Option<(Vec<FileChange>, u64)>`, `PackReport::conformance: Option<ConformanceResult>`, `control::{FileChange, FileChangeKind, ConformanceResult, ConformanceVerdict, ConformanceFailure, ConformanceDetail, ConformanceNote}`. 상한은 상수 `FILE_CHANGES_MAX`(256)와 `CONFORMANCE_FAILURES_MAX`(64)다. 실패의 `type`은 Rust에서 `device_type`, 두 언어의 글은 `hbs_schema::language::LocalizedText`다. 이름이 타입 이름인 값을 쥐지 못하는 크레이트(뷰)를 위해 `ConformanceVerdict::passed`가 있다.
- **거절.** 읽기와 쓰기가 같다: `changes`나 `changes_omitted` 하나만, `state`가 `changed`가 아닌 답의 `changes`, 상한 넘은 `changes`와 `failures`(쓰기와 읽기), 자기 종류의 다이제스트가 아닌 파일(`modified`는 둘 다, `added`는 `current`만, `removed`는 `granted`만. 모르는 종류는 무엇이든), 다이제스트의 꼴이 아닌 값, 실패가 있는 `passed`, 16진이 아니거나 빈 `sent`·`received`(바이트가 없으면 멤버가 없다). `conformance`가 `test`의 답에만 있다는 것은 몸만으로 모르므로 코덱이 보지 않는다.
- **동결한 바이트.** 새 멤버를 쓰지 않는 요청과 답은 앞과 같은 바이트다: `fixtures/s5/control/pack-management.transcript`, `fixtures/s10/control/pack-digest.transcript`와 `pack-flow.transcript`의 앞 네 줄이 그대로 읽고 써진다.
- **손 기준.** `fixtures/s16/control/pack-flow.transcript`에 네 교환을 더했다: 바뀐 팩의 `inspect`(바뀜·더해짐·없어짐 하나씩), 파일별 다이제스트 없는 허용 기록의 같은 `inspect`, `test`와 통과한 답(노트 하나), 실패 하나를 지닌 답. `fixtures/s16/control/pack-flow.lines`(`hbs-lines 1 control`)는 그 밖의 꼴이다: 받는 꼴 넷(모르는 종류와 넘친 수, 넘친 수만, 바이트 없는 실패와 넘친 수, 모르는 판정)과 거절하는 꼴 열. 소비자: `tests/control/pack_flow.rs`와 `hbstudio`의 `tests/uxr_w3o`(그 교환을 재생 상대의 대본으로).
- **코드 명령의 실패와 노트(계약과 다른 점).** 위 「UXR-C4」의 실패 원소는 드라이버의 것이고, `hbs pack test`가 함께 시험하는 코드 명령에는 드라이버·타입·능력이 없다. 호스트는 그것을 `driver` 팩 id, `type` 명령 id, `capability` `command`, `vector` `memory`(메모리 적합성) 또는 `hand_case`(손 계산 벡터, `step`이 사례의 자리이고 0부터)로 싣는다(`hbs_cli.md`의 「꾸러미 UXR-W3O」).
- **정책.** `wire-fields.txt`에 `changes_omitted`, `failures_omitted`, `wire-keys.txt`에 `changes`, `change`, `granted`, `current`, `conformance`, `failures`, `vector`. 나머지 멤버는 이미 목록에 있다.
- **AI 조작.** 표는 서른다섯 그대로다. `tests/operate/tools.rs`의 `no_tool_runs_a_conformance_test_or_allows_a_pack`가 본다.
- **가림.** 새 멤버에 주소가 없다. `path`는 팩 안의 나열 경로다. `MASKED_TRANSCRIPT_FIELDS`는 그대로다.
- **시험.** `tests/control/pack_flow.rs`의 `the_files_changed_since_the_grant_cross_with_their_bytes`, `the_conformance_test_crosses_with_its_bytes`, `a_pack_report_keeps_its_rules`.

## P3-C2A: 바이트는 그대로이고 규칙은 한 곳씩에 있다 (계약 변경 P3-C2A, ADR 0075)

[ADR 0075](../adr/0075-session-stop-safety.md)의 전송 몫이다. 메서드, 멤버, 철자, 코덱, 「P3-C2」의 손 기준 셋(`session.transcript`, `bench.transcript`, `variants.lines`)이 그대로다. 더한 것은 있는 몸의 뜻과 받는 쪽의 규칙이고, 글자 그대로의 규칙은 아래 문서가 주인이다.

- **`SafeDone`의 `channels`.** 동작 항목마다 원소 하나, 계획 차례이고(한 채널에 동작 항목이 n개면 그 채널이 n번 선다) 원소에는 동작의 이름이 없다. 호스트가 저장한 계획에 대어 받고 엔진이 한 채널의 원소들을 가장 나쁜 원소로 접는다: [hbs_cli.md](hbs_cli.md)의 「P3-C2A」(SR).
- **세션 요청의 답과 세션 항목.** 안전화가 앞지른 시작과 갱신은 오류 `not_sent`, 끝난 세션의 정지는 `done`과 그 끝 상태다. 저장 계획의 세션 항목이 제 몫의 기한 안에 멈추지 못했거나 시작하지 못했으면 `sessions`의 원소가 `reason`(`io`)을 싣는다: [hbs_adapter.md](hbs_adapter.md)의 「P3-C2A」(SO).
- **`device.session_event`.** 한 세션에 사건 하나(`seq` 1)이고 호스트는 제 자리가 있는 칸으로 받는다: [hbs_link.md](hbs_link.md)의 「P3-C2A」(SE). 「P3-C2」의 「`seq`는 세션마다 1부터 하나씩 오른다」와 「Normal로 받는다」를 그것이 대신한다.
- **이름 붙은 한계 L-SAFE-FOLD.** 원소가 자기 항목을 말하지 않으므로 한 채널의 원소들 가운데 어느 것이 어느 동작의 답인지 받는 쪽도 기록도 말하지 못한다. 그래서 채널의 결과는 가장 나쁜 원소이고, 이미 그 자리라 보내지 않은 항목(`commanded` 거짓, 까닭 없음)이 하나라도 있으면 그 채널은 지령되지 않은 채널이다. 닫으려면 원소가 자기 항목을 말해야 한다(멤버를 더하는 계약 변경).
- **손 사례(이 꾸러미가 더함, 읽는 시험은 구현 조각).** `fixtures/s15/bundle_e/safe-reply.cases`(`hbs-safe-reply 1`, 스물일곱), `stop-order.cases`(`hbs-session-stop-order 1`, 스물), `session-events.cases`(`hbs-session-events 1`, 열다섯). `reply`, `receive`, `arrive` 줄은 「P3-C2」의 몸 그대로의 JSON이다.

## 꾸러미 PY1 · 도는 테스트의 전송 ([ADR 0076](../adr/0076-python-command-sets-and-csv-runs.md))

`hbs_wire::program`이 파이썬이나 CSV 테스트를 돌리는 프로세스와 호스트 사이의 몸이다. 연결은 코드 명령의 것이다: `initialize`, 그 뒤 호스트의 요청 하나씩, 그 아래에서 프로세스의 요청 하나씩.

| 메서드 | 방향 | 뜻 |
|---|---|---|
| `test.outline` | 호스트 → 프로세스 | `source`의 문법만 읽는다. 답은 `tests`, `calls`, `imports`, `unbound`, 또는 문법 오류 하나(`error`). 코드는 돌지 않는다 |
| `test.run` | 호스트 → 프로세스 | 테스트 하나를 돌린다. `sets`(명령어셋의 폴더와 파일)와, 파이썬이면 `source`·`test`, CSV면 `slots`. 답은 `end`: `returned`, `asserted`, `raised`(뒤의 둘은 `line`과 `text`) |
| `test.ask` | 프로세스 → 호스트 | 테스트의 다음 줄. `parent`(그 `test.run`의 id), `line`(테스트 파일의 행), `want`: `do`, `wait`, `read`, `receive`, `expect`, `never`, `call`, `slot`, `leave`, `note`. 답은 `verdict`(엔진의 판정)와 `value`(읽은 값) |

- 값은 종류 하나를 단 객체다: `int`, `number`(10진 글), `bool`, `text`, `bytes`(16진수), 읽은 값이면 `number`와 `unit`. 시간은 정수 ns다.
- `test.ask`는 엔진에 청하는 것이고 장비 호출이 아니다. 장비로 가는 메서드는 이 연결에 없다.
- 손 기준은 `src/bodies/program.rs`의 시험과 `fixtures/s17/python_tests/`의 대화록이다.

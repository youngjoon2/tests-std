# S3-C 부분 계획 "adapter": 계약 34, 35, `hbs_transport` 1부, 바깥 팩 2부, `hbs_debug`, 넘겨받은 다섯

- 쓴 이: 주도 세션이 띄운 계획 에이전트(N 차선). 상태: 주도 세션이 판정할 초안이다. 아무것도 짓거나 돌리지 않았다. 코드와 문서에 대한 말은 main `220a49f`(2026-11-22)를 읽은 것이다.
- 맡은 것: 계약 34(적합성 벡터와 제품 어댑터 런타임 `hbs_adapter`), 계약 35(기술 파일 모델과 템플릿 언어, `hbs_driver_std`, `hbs_bench`), 계약 32의 `hbs_transport.md` 몫(1부), 계약 47 넓힘 가운데 루프백 상대, 바깥 팩 fixture 2부(계약 30 넓힘), `hbs_debug` 계약(번호 미정), 넘겨받은 다섯(묶음 B 한계 3, 지령되지 않은 안전 항목의 이유, `Engine::new`의 `start` 인자, 링크한 팩 폴더, `hbs_script`의 `unreachable!`).
- 표기: **[OD-adapter-n]**은 설계와 ADR이 정하지 않아 7절에 선택지와 권고를 단 결정이다. 본문은 권고를 가정하고 쓴다. **[X-n]**은 다른 부분에 넘기는 요청이나 물음이다(6절). "추론"은 문서에 없는 이 부분의 읽기, "열림"은 아직 정하지 않은 것이다(설계 16장 0절의 낱말). 설계 N장, 부록 A, req, ux, 등록부, inv는 설계 16장 0절의 줄임을 쓴다.
- 처방하지 않는 것: 구현 꾸러미의 내부 설계. 1절의 Rust 모양은 계약이 정할 공개 표면의 요지이고 이름과 꼴은 계약 작성자가 정한다(S2 부록의 "sketch"와 같다).

## 0. 근거와 읽은 것

### 0.1 읽은 것

- 설계: 16장 3절 전체(3.1~3.10), 12장 3단계와 일하는 방식, 4장(팩 구조 전체), 7장(시간, 무장, 안전 계획과 사다리, 종료 경로, 장비 소유), 8장, 11장(크레이트 표와 의존 규칙 일곱), 14장의 `acme.relay8` 파일, 부록 A의 `hbs_debug` 행.
- ADR 0026, 0030.
- `docs\architecture\interfaces.md` 1~3절, 3.4절, 4.10절, 5절. `quality-rules.md` 전체. `dependencies.md` 전체.
- `docs\process\lead.md` 3~5절, 10절, 11절. `tools\README.md`의 "Adding a crate". `tools\policy\layers.json`, `wire-fields.txt`, `wire-keys.txt`, `names.json`의 머리.
- 접점 문서의 필요한 절: `hbs_wire.md` 3절, 12절, 14절과 14.1절, 23절. `hbs_record.md` 19.4절. `hbs_cli.md` 4절, 21.7절, 21.8절. `hbs_engine.md` 3절의 `Unsupported`, 16.26절의 3. `hbs_bench.md` 9절, 10절, 24절. `hbs_catalog.md` 23.3절, 23.9절, `PlaceProblem`. `hbs_files.md` 30절의 3(링크는 폴더가 아니다). `hbs_sim.md` 머리와 23절(stdin의 끝). `hbs_testkit.md` 9절. `hbs_rpc.md`의 "이 단계에 없는 것". `demo-pack.md` 전체. `fixtures\README.md`의 규칙.
- req의 TYP-6, TYP-8~11, PCK-2, PCK-5, PCK-8, PCK-10, PCK-11, SIM-7, DEB-1, DEB-2, DEB-6, ACC-3.9, ACC-3.12, ACC-3.13, ACC-3.15. ux 3절의 드라이버·팩 낱말, 7절과 7.1절.
- inv 5절 전부. `S2-C\plan.md`(관례 C-1~C-7, W-1~W-7, 7.1절과 7.2절의 꼴). `S2-C\part-lang.md`(이 파일의 꼴). `S2-CG\plan.md`의 머리와 관례 G-8~G-15. `S2-C\decisions.md`의 1~3절, 31절, 40절, 48절, 55절, 56절, 57절.
- `legacy\crates\hbs_debug`(`src\model.rs`, `src\session.rs`, `src\live.rs`의 표면, `tests\contract.rs`의 조작 행렬 시험)와 `legacy\docs\interfaces\hbs_debug.md`의 머리. 태그 `pre-pivot-T123`은 커밋 제목과 바뀐 파일 목록만 봤다(`hbs_project`의 재생과 문서 계보 중단점, 2708줄).
- `crates\hbs_script\src\kind.rs`의 `message()`(198행의 `unreachable!`). 뿌리 `Cargo.toml`의 멤버 목록.

### 0.2 이 부분의 관례

S2-C 계획 0절의 C-1~C-7(골격의 세 가지 본문과 `NotInThisStage`, fixture는 기능 `fixtures`와 `src\fixtures\`의 손으로 만든 값, `include_str!`, 평범한 데이터 먼저, 이름 한계, 부분집합 표지 하나)과 W-1~W-7(넓혀도 main은 녹색, 새 꼴의 표지, 모양 바뀜의 목록, 은퇴한 기준, 가벼운 절차, TOML 키와 전송 필드 훑기)은 그대로 쓴다. W-4(1단계 경계 넘김)는 이 부분에 해당하는 것이 없다. 3단계에 더하는 것:

- **A-1 장비를 열지 않는 수용.** 이 부분의 모든 수용은 메모리 안의 바이트 상대, 127.0.0.1 루프백, 실제 프로세스(`hbs.exe`, `hbs-driver-std.exe`), 주입한 시계로 닫힌다. 시험은 COM 포트, HID, 벤더 DLL, 바깥 네트워크를 열지 않고 장치 목록을 읽지 않는다. 시리얼 여는 길처럼 시험이 닿지 못하는 코드는 그 크레이트 문서와 보고서에 "실장비 미검증"으로 이름을 부른다(ADR 0030 결정 3, TS-6, TS-10).
- **A-2 검증 수준의 상한.** 이 부분이 만드는 어떤 화면 글, 명령줄 출력, 기록, 문서도 "자기 시뮬레이션과 일치"보다 높은 수준을 말하지 않는다. 실리는 기술 파일은 "템플릿(미검증)"이다(ADR 0030 결정 2와 4, TYP-10).
- **A-3 켜는 스위치가 없다.** 이 부분의 어떤 표면도 실장비 연결이나 무장을 켜지 않는다. 적합성 실행은 실제 전송을 열지 않는 길로만 드라이버를 연다([OD-adapter-1]). 벤치 대상(`RunTarget::Bench`)은 S3-ON의 것이다(HB-22, ADR 0030 결정 5).
- **A-4 독립해서 쓴 상대.** 적합성 상대(`[sim]` 해석)는 드라이버의 요청 인코더와 응답 파서를 부르지 않고, 드라이버를 구현하는 에이전트와 다른 에이전트가 계약 글만 보고 쓴다(SIM-7, TS-7, DR-6. 관문의 TS-19와 같은 방식, [OD-adapter-3]).
- **A-5 바깥 팩 증명 규칙은 그대로.** 2부의 파일도 `demo-pack.md` 5절의 규칙 아래 있다: 제품 소스(`src\fixtures\` 밖)와 `packs\`, 그리고 이 부분이 더하는 제품 데이터 자리(`templates\`, `conformance\`, [OD-adapter-10], [OD-adapter-4])는 `demo` 팩의 이름을 적지 않는다. gate의 증명 훑기 `places`에 새 자리를 넣는 것은 주도 세션의 정책 조정이다([X-10]).
- **A-6 2단계 기준은 참인 채로 둔다**(W-5의 3단계 읽기). `fixtures\s2\` 아래의 파일, 특히 `fixtures\s2\demo\`와 `fixtures\s2\example\.hbstudio\packs\acme.relay8\`은 바이트를 바꾸지 않는다. 2부는 새 판의 팩을 `fixtures\s3\` 아래에 둔다([OD-adapter-18]).

### 0.3 문서끼리 어긋나는 곳

| 어긋남 | 이 부분이 따르는 것 | 근거 |
|---|---|---|
| 기술 파일 드라이버의 `open_effects`와 `identify`. 설계 4장은 매니페스트 `[[driver]]`에 둔다. 설계 14장의 `acme.relay8`은 기술 파일에 두고 매니페스트에는 없다. `hbs_bench.md` 24절은 매니페스트 키로 복호한다 | [OD-adapter-11]의 권고: 기술 파일 드라이버는 기술 파일에, 코드 드라이버는 매니페스트에. 둘 다 있으면 거부 | 설계 4장 17행, 설계 14장, `fixtures\s2\example\.hbstudio\packs\acme.relay8\` |
| 기술 파일의 모델과 파서의 자리. 설계 11장 크레이트 표는 `hbs_bench`가 "기술 파일의 모델"을 갖는다고 한다. 같은 장의 규칙 6과 `hbs_sim.md` 머리는 `hbs_sim`과 `hbs_simhost`가 "기술 파일 파서(해석기)"에 의존하지 않는다고 한다. `hbs_sim`은 `hbs_bench`에 의존한다 | [OD-adapter-2]의 권고: 모델·복호기·템플릿 파서는 `hbs_bench`, 해석기(바이트를 짓고 읽는 것)는 `hbs_driver_std`. 규칙 6을 "쌍둥이 쪽은 기술 파일을 해석하지 않는다"로 읽고 그 읽기를 주도 세션이 정한다 | 설계 11장 크레이트 표와 규칙 6, `hbs_sim.md` 5행과 938행, 등록부 3.4의 계약 35 크레이트 |
| `hbs_transport`를 들이는 꾸러미. 설계 16장 3.4절은 S3-C1(계약 31, 32와 함께)이다. 이 크레이트를 링크하는 것은 드라이버 실행 파일뿐이고(`layers.json`의 reach 규칙), 3단계의 드라이버는 S3-C3이 들인다 | [OD-adapter-14]의 권고: S3-C3. 계약 번호는 32 그대로 | 16장 3.4절 S3-C1 행, 설계 11장 규칙 3 |
| `hbs_debug`의 물결. 12장과 16장은 물결 5다. 그 계약은 3단계의 다른 계약에 기대지 않는다(입력은 계획 IR과 `LineId`뿐, 추론) | [OD-adapter-14]·[OD-adapter-15]의 권고: 계약을 먼저(S3-C4를 첫 N 계약 꾸러미로), 구현은 물결 1~2. 받아들이면 12장 3단계 표와 req 4장 대응 표를 같은 변경에서 고친다(16장 3.9 #39) | 12장 3단계 표, 16장 3.4절 물결 5 |
| DLL 적재. 12장은 `hbs_transport` 1부에 넣는다. 3단계에 이 원시를 쓰는 곳은 `hbs probe`의 TRACE32 길뿐인데 그 길을 3단계에 둘지가 열림이다(16장 3.9 #37) | [OD-adapter-13]: 12장대로 1부에 넣되, 3.9 #37이 그 길을 빼면 쓰는 곳 없는 코드가 되므로 함께 뺀다 | 12장 3단계 물결 4, AGENTS 10절 |

## 1. 계약마다

### 1.1 계약 34: 적합성 벡터와 제품 어댑터 런타임 (`hbs_adapter`; `conformance.md`, `hbs_adapter.md`)

**크레이트와 문서.** `hbs_adapter`(IO 계층, 새 크레이트. `layers.json`: `@pure_data`, `hbs_rpc`, `hbs_wire`). 등록부 3.4는 문서를 `conformance.md` 하나로 적는다. 런타임의 표면은 벡터와 다른 것이라 `hbs_adapter.md`를 따로 두기를 권한다(등록부의 문서 칸 고침, [X-10]). 적합성 실행기가 어느 크레이트에 사는지는 [OD-adapter-1]이다.

**덮는 것.**

1. 제품 어댑터 런타임: `hbs_rpc::serve_stdio` 위의 서버 루프, 받는 쪽 분류(어느 메서드가 `Urgent`, `Normal`, `Lossy`인가), 장비 IO와 독립인 EOF 감시(계약 20이 준 종료 신호를 쓴다), 저장한 안전 계획(`device.safe_plan`의 판마다)과 그 실행(`device.safe`와 EOF가 같은 계획, `delay_ms`의 차례, `grace_ms`의 유예), 자기 기한 안의 끝, 시스템 공통 단조 카운터로 찍는 시각(시계 `adapter`)과 지연 한도의 선언, `device.cancel`·`device.kick`·`device.health`의 처리, `mode: safe_only`의 거절, 스트림을 내는 드라이버의 credit 지키기([OD-adapter-9]가 스트림을 3단계에 두면).
2. 적합성 벡터: 매니페스트 검증과 핸드셰이크, 타입별 벡터(드라이버의 실제 인코더와 파서를 `[sim]` 표로 만든 바이트 상대에 댄다. 표준이 있는 곳은 제품이 쓴 바이트 기대값), 타입 있는 오류, 기한, 취소, 안전 계획 저장, `device.safe`, EOF 세 경우(한가할 때, 호출이 막혀 있을 때, 중단 불가 동작 도중, [OD-adapter-21]), 신원 질의만 보내는 열기와 그 `sent`(TYP-9), 판정과 능력별 검증 수준(통과하면 "자기 시뮬레이션과 일치")과 그 결과가 매이는 다이제스트(HB-27, [OD-adapter-5], [OD-adapter-20]).
3. 넘겨받은 어댑터 몫 둘(5절): `device.event`의 메시지 수준 모르는 멤버를 기록에 남기는 규칙(묶음 B 한계 3, [OD-adapter-8]), 지령되지 않은 안전 항목의 이유를 기록에 싣는 규칙([OD-adapter-7]).

**공개 표면의 요지**(이름과 꼴은 계약 작성자의 것):

```rust
// hbs_adapter: 제품 어댑터가 장비 하나(접속점 하나)를 맡게 하는 런타임
pub trait Device {                                   // 드라이버가 구현한다. 스레드에서 막아 부른다
    fn open(&mut self, request: &hbs_wire::DeviceOpen) -> Result<Opened, DeviceError>;
    fn invoke(&mut self, call: &CallIn, deadline: Deadline) -> Result<CallOut, DeviceError>;
    fn safe_item(&mut self, item: &SafeItem, deadline: Deadline) -> SafeItemOutcome;   // 지령됨 / 이유가 붙은 지령 안 됨
    fn cancel(&mut self, call: CallId);
    fn kick(&mut self) -> KickOutcome;               // 선언하지 않은 드라이버의 답이 정해져 있다
    fn health(&mut self) -> HealthOut;
    fn close(&mut self) -> Result<(), DeviceError>;
}
pub struct AdapterLimits { /* EOF 뒤 끝내는 기한, 지연 한도: 코드 상수(RS-5), [OD-adapter-6] */ }
pub fn serve(device: impl Device, limits: &AdapterLimits, identity: AdapterIdentity) -> AdapterExit;
pub struct Stamp(/* 시스템 공통 단조 카운터의 값 */);  // 시계는 언제나 `ClockName::Adapter`
pub fn stamp() -> Stamp;                              // 읽은 순간을 찍는 유일한 길
pub enum DeviceError { /* 묶음 A 오류 낱말의 갈래: not_sent, rejected, outcome_unknown, io, unsupported, out_of_range */ }
// 적합성(자리는 [OD-adapter-1]): 벡터, 판정, 수준
// (조립 계획 2절 30행으로 고침) 아래 셋과 판정은 hbs_adapter가 아니라 hbs_link(34c)에 있다.
// hbs_link와 hbs_cli는 hbs_adapter에 닿지 못한다(layers.json). hbs_adapter는 위의 런타임(34r)만이다
pub struct Vector { /* 타입 하나의 차례 있는 단계들. 데이터에서 읽는다 */ }
pub enum CapabilityLevel { Declared, MatchesOwnSimulation }   // 3단계에 이 둘만 생긴다(A-2)
pub struct ConformanceReport { /* 능력마다 수준, 실패한 벡터 단계와 그 원문 바이트, 덮은 다이제스트 */ }
```

**설명 문서가 적을 것.**

1. 받는 쪽 분류표: 묶음 A·B·C의 메서드마다 칸(`Urgent`/`Normal`/`Lossy`). 설계 4장의 큐 차례 safe, kick, cancel과 credit, invoke를 받는 쪽에서 어떻게 지키는지. 묶음 C의 칸 이름과 보내는 쪽 칸은 계약 33의 것이고([X-1]), 이 문서는 어댑터가 받는 쪽에서 무엇을 먼저 섬기는지를 적는다(HB-18).
2. EOF: 입력이 끝나면 저장한 안전 계획의 마지막 판을 `delay_ms` 차례로 실행하고, `grace_ms`가 있는 채널에서 진행 중인 호출은 그 유예까지 기다린 뒤 안전화한다. 계획이 저장되지 않은 채 EOF가 오면 무엇을 하는지는 설계가 적지 않았다: 타입의 고정 안전 상태로 지어 보내면 저장하지 않은 계획을 지어내는 것이고, 아무것도 보내지 않으면 그 사실이 보여야 한다. 계약 작성자가 정하고 주도 세션이 확인한다(엔진 쪽의 16장 3.9 #5 "저장되지 않은 안전 계획이 무장을 막는지"와 함께 본다, [X-3]). 끝내는 기한과 그 기한을 넘을 때의 동작(스스로 끝남)은 [OD-adapter-6]이다. `device.safe`는 같은 계획을 같은 차례로 실행한다(HB-16).
3. 시각: 모든 값과 항목의 `t`는 그 읽기의 앞뒤에서 찍은 `Stamp`이고 시계는 `adapter`다. 시각을 주지 않는 장비의 사건은 도착 시각이고 이른 쪽 경계를 `null`로 둔다(설계 7장 시간). 엔진 시계와 잇는 대응은 계약 32의 것이다([X-3]).
4. 출처: 어댑터는 타입이 정한 출처 상한을 낮출 수만 있다(HB-25). 드라이버가 되읽지 못한 값은 `commanded`이고 `measured`가 아니다.
5. 다시 보내지 않는다. 기한이 지난 호출의 결과는 `outcome_unknown`이고, 같은 바이트를 다시 쓰지 않는다(HB-2, FB-6).
6. `mode: safe_only`로 연 장치는 `device.safe`, `device.safe_plan`, `device.close`, `shutdown` 밖의 요청을 장비에 아무것도 쓰지 않고 `rejected`로 답한다(설계 7장 사다리의 safe-only 재시작. 낱말은 계약 32의 것이면 따른다, [X-3]).
7. 적합성: 벡터의 꼴, 벡터마다 무엇을 보내고 무엇을 기대하는지, 상대(`[sim]` 해석)의 동작([OD-adapter-3]), 표준 바이트 기대값, 판정 규칙(하나라도 실패하면 그 능력은 "선언됨"이다), 덮는 다이제스트(팩 다이제스트와 드라이버 id), "안전·EOF 벡터"가 어느 것인가(HB-27, [OD-adapter-5]).
8. 넘겨받은 둘의 규칙(5절)과 그 바이트를 정하는 계약(33, 기록 계약)의 자리.

**호출자가 가정하면 안 되는 것.** 적합성 통과가 실장비 동작이다(A-2). `device.safe`의 답이 도달이다(HB-17: 엔진이 확인 읽기로 본다). EOF 뒤 어댑터가 반드시 끝난다(끝내지 않는 어댑터가 있다: 그래서 적합성이 기한 안에 끝나는지 보고, 통전 기록부가 생존자를 이름으로 알린다, 설계 13장). 어댑터의 시각이 엔진 시각이다. `device.kick`이 무언가를 했다(알림이라 답이 없다). 상대의 `[sim]`이 장비를 닮았다.

**골격의 "이 단계에 없음" 자리.** `hbs_adapter`의 `serve`, 분류, EOF 감시, 저장 계획, `stamp`의 본문, 적합성 실행기와 판정의 본문이 `NotInThisStage`를 돌려준다(C-1). 분류표와 벡터 데이터를 읽는 함수, 낱말의 철자 함수는 계약 커밋에서 진짜 본문(R)이다. 크레이트의 마지막 꾸러미(S3-N5b, 실행기는 [OD-adapter-1]의 자리 꾸러미)가 없앤다.

**손으로 쓴 기준과 fixture**(크레이트를 넘는 것만, ADR 0026 결정 3):

| 것 | 자리(권고) | 주인 | 읽는 쪽 |
|---|---|---|---|
| 타입별 적합성 벡터. 제품 데이터다(사용자의 `hbs pack test`가 쓴다) | `conformance\<타입>@<major>.vectors`(저장소 뿌리의 새 제품 데이터 자리, 실행기가 `include_str!`로 싣는다), 첫 줄 판 필드 `hbs-vectors 1` | 계약 34 | 실행기 크레이트, `hbs_driver_std` 시험 |
| 표준 바이트 기대값(SCPI 공통 명령, Modbus 기능 코드와 CRC) | 위 벡터 파일 안의 표 | 계약 34 | 같다 |
| 적합성이 거부해야 하는 팩(망가진 기술 파일, 틀린 `[sim]`) | `fixtures\s3\conformance\**`(시험 전용) | 계약 34 | 실행기 크레이트 시험 |
| 데모 드라이버의 적합성 기준 세션 하나 | `fixtures\s3\demo\transcripts\pack_test.transcript`(계약 33의 묶음 C 바이트가 있어야 쓴다) | 계약 34(행 f, 3절) | `hbs_wire`, 실행기 크레이트, `hbs_driver_std` |

- 런타임 한 크레이트 안에서 닫히는 사례(EOF 세 경우, 분류, 취소)는 S3-N5b가 이 문서의 사례 목록에서 시험으로 쓴다(W-6).
- 벡터 파일은 시험 대상 코덱이 낸 것을 옮기지 않는다(TS-16, FX-3). 표준 바이트는 공개 규격의 글에서 손으로 옮기고 각 줄에 규격과 절을 적는다(LC-6: GPL 드라이버 소스를 열지 않는다).

**관례에 더할 것.** A-1~A-4. 그리고: 벡터는 타입 id의 major마다 하나이고, 타입이 그룹을 더하면(설계 4장 버전) 그룹마다의 단계가 더해질 뿐 앞 단계가 바뀌지 않는다.

### 1.2 계약 35: 기술 파일 모델과 템플릿 언어 (`hbs_driver_std`, `hbs_bench`; `hbs_driver_std.md`, `hbs_bench.md`의 새 절)

**크레이트와 문서.** `hbs_driver_std`(실행 파일 계층, 새 크레이트, 실행 파일 `hbs-driver-std.exe`. `layers.json`: `@pure_data`, `hbs_wire`, `hbs_files`, `hbs_adapter`, `hbs_transport`). `hbs_bench`(순수, 넓힘). 갈림은 [OD-adapter-2]의 권고대로 쓴다: 기술 파일의 모델, TOML 복호, 템플릿 언어의 해석(글을 타입 있는 템플릿으로)은 `hbs_bench`, 템플릿의 실행(타입 있는 인자로 요청 바이트를 짓고, 응답 바이트를 타입 있는 값으로 읽고, 프레이밍과 체크섬, 전송 IO)은 `hbs_driver_std`.

**덮는 것.**

1. 기술 파일의 키 전체: 프레이밍(`framing`: 종류, 종결 문자, 응답 기한, 명령 간격, `*OPC?` 유무, 오류 비우기, 체크섬), 채널(`channels`), 전송 설정(설계 4장 `settings`의 기술 파일 쪽: 보레이트 등, [OD-adapter-13]), `open_effects`와 `[identify]`([OD-adapter-11]), `[verb.<동작>]`, `[reading.<읽기>]`, `[safe]`, `[kick]`, `[health]`, 스트림 꼴([OD-adapter-9]), 벤더 동작([OD-adapter-12]), `[sim]`.
2. 템플릿 언어: 타입 있는 자리표시(`{channel}`, `{voltage}` 같은 이름, 그 이름이 타입의 인자나 읽기 필드에 대어지는 규칙, 값의 철자: 십진수의 자릿수와 단위 배율, 16진, 낱말의 `map`), 응답 해석(자리표시가 응답에서 값을 뽑는 규칙, 앞뒤 고정 글, 맞지 않는 응답의 답), 위치 규칙(어느 키 아래에서 어느 자리표시가 쓰이는가), 오류 말뭉치. 정규식 엔진을 쓰지 않는다(설계 4장, `dependencies.md` 4장).
3. `[sim]`의 뜻: 상태 변수, 요청 템플릿마다의 `set`과 `reply`, `map`, 채널마다의 상태(`per_channel`). 이 뜻이 적합성 상대가 따르는 유일한 글이다(A-4, [OD-adapter-3]).
4. 벤더 동작의 선언 자리와 꼴(OD-44 (c), TYP-11, [OD-adapter-12]).
5. `hbs-driver-std.exe`를 띄우는 꼴: argv(기술 파일의 팩 안 경로, 매니페스트의 경로), 작업 폴더는 팩 폴더, 환경 변수 없음, stdout은 프로토콜 줄만(설계 4장, PCK-10). 띄우는 쪽(`hbs_link`)의 몫은 [X-4]다.
6. 설계 14장의 `relay8.driver.toml`(바이트 그대로 `fixtures\s2\example\` 아래 있다)이 진단 없이 복호된다. 그러지 않으면 계약이 다른 점을 하나씩 적고 주도 세션이 설계 14장을 먼저 고친다(S2-C 계획 OD-2의 전례).

**공개 표면의 요지:**

```rust
// hbs_bench (계약 23을 넓힌다): 기술 파일의 모델
pub struct Descriptor { pub framing: Framing, pub channels: Option<Channels>, pub transport: TransportSettings,
    pub open_effects: Vec<Name>, pub identify: IdentifyDecl, pub verbs: Vec<VerbTemplate>, pub readings: Vec<ReadingTemplate>,
    pub safe: Option<SafeTemplate>, pub kick: Option<Template>, pub health: Option<HealthTemplate>,
    pub vendor: Vec<VendorVerb>, pub sim: Option<SimTable> /* 범위 포함 */ }
#[non_exhaustive] pub enum FramingKind { Line /* SCPI와 ASCII */, HexFrame, ModbusRtu /* [OD-adapter-9] */ }
pub struct Template { pub parts: Vec<TemplatePart>, pub range: ByteRange }      // 고정 글과 타입 있는 자리표시
pub fn decode_descriptor(tree: &TomlTree, units: &UnitTable) -> Decoded<Descriptor>;   // 타입을 보지 않는다(아래)
// 기술 파일을 그 타입에 대는 검사(템플릿이 부르는 동작·읽기·인자가 타입에 있는가): 타입과 기술 파일을 함께 보는
// 순수 함수 하나. `hbs_bench`는 `hbs_catalog`와 같은 층이라 타입을 볼 수 없다(`layers.json`의 `pureOrder`).
// 권고 자리는 `hbs_plan`(넷째 층)이고 적재 뒤의 `hbs check`, 편집기, `hbs-driver-std.exe`, 실행기가 같은 함수를 부른다([OD-adapter-2])
// hbs_files (계약 23을 넓힌다): `FileKind`에 기술 파일 갈래 하나(편집기와 `hbs check`가 진단을 보이게, [X-8])
// hbs_driver_std: 실행 파일. Rust 공개 표면이 없고 argv와 프로토콜의 동작이 계약이다
```

**설명 문서가 적을 것.** 위 1~6. 그리고 진단 종류의 표(종류, 심각도, 층, 범위, 원문), `ratings`·`endpoints`·`stored`처럼 `wire-fields.txt`에 있는 이름을 기술 파일 키로 쓰지 않는다는 것(W-7: 드라이버가 알리는 정격은 `rating`처럼 다른 낱말), 크기 한도(기술 파일 하나의 바이트, 템플릿 수, 자리표시 수: 코드 상수, S3-CX의 입력 한도 표에 줄 하나, [X-12]).

**호출자가 가정하면 안 되는 것.** 복호된 기술 파일이 장비와 맞는다. `[sim]`이 장비를 닮았다. 템플릿이 응답을 모두 덮는다(맞지 않는 응답은 원문과 함께 오류다, FB-7). 벤더 동작이 시뮬레이션된다.

**골격.** `hbs_bench::decode_descriptor`는 `NotInThisStage`(계약 23의 복호기들과 같은 진단 꼴로, C-1). `hbs-driver-std.exe`의 골격은 `initialize`에 그 단계 표지를 단 오류로 답하고 끝난다(1단계 `hbs-sim.exe` 골격의 방식, 추론). S3-N5d와 S3-N5c가 없앤다.

**손으로 쓴 기준과 fixture.**

| 것 | 자리 | 주인 | 읽는 쪽 |
|---|---|---|---|
| 템플릿 말뭉치: 깨진 기술 파일마다 `.driver.toml`과 기대 진단 `.diag`(`hbs-diag 1`) | `fixtures\s3\descriptors\corpus\**` | 35 | `hbs_bench`, `hbs_files`(`kind_of`), 편집기 쪽(G 차선이 쓰면, [X-8]) |
| 실리는 템플릿 파일 | `templates\<이름>\`(제품 데이터, [OD-adapter-10]) | 35(꼴), 34(행 e, 적합성 녹색) | `hbs_bench`, `hbs_driver_std`, 실행기 |
| 복호된 모델의 Rust fixture: `descriptor_relay8()`(설계 14장), 실리는 템플릿마다 하나, 데모 2부 하나 | `hbs_bench::fixtures` | 35 / 행 f | `hbs_driver_std`, 실행기 크레이트 |
| 다이제스트 | `fixtures\s3\digests\templates.txt`, `descriptors.txt`(`hbs-digests 1`) | 35 | `hbs_files` |

**관례에 더할 것.** 템플릿의 글은 복호기 안에서 바이트 범위를 지닌다(편집기 진단과 빠른 수정의 자리, W-3의 범위 규칙 그대로). 같은 키가 겹친 TOML은 형식 오류다(FB-9, 계약 23 그대로).

### 1.3 계약 32의 `hbs_transport.md` 몫 (`hbs_transport` 1부)

**크레이트와 문서.** `hbs_transport`(IO, 새 크레이트. `layers.json`: `@pure_data`. 드라이버 실행 파일만 링크한다는 reach 규칙이 이미 있다). 문서 `hbs_transport.md`. 계약 32의 다른 몫(`hbs_engine.md`의 장비·시계 trait, 가드, 무장, `hbs_link`)은 다른 부분의 것이다([X-3]).

**덮는 것**([OD-adapter-13]의 권고 범위):

1. 얇은 통신 trait 하나: 열기(주소와 설정), 기한 있는 쓰기와 읽기(정한 바이트 수, 종결 글까지, 지금 있는 만큼), 받은 것 비우기, 닫기. 스레드에서 막아 부른다. 비동기 런타임 없음(`dependencies.md` 8장).
2. 타입 있는 오류: 없는 주소, 다른 프로세스가 쥔 장치(관문 G7의 "고아 어댑터가 포트를 쥔 상태"가 이 갈래를 읽는다), 기한 초과, 상대가 닫음, 그 밖의 IO. 서로 다르게 보인다(ER-3).
3. 전송별 주소의 꼴과 정규화(잠금이 쓰는 정규화한 주소, 설계 7장 장비 소유): TCP(`<IPv4 글>:<포트>`와 이름. 시험은 루프백만), 시리얼(`COM<n>`. USB 신원으로 적는 주소를 COM으로 푸는 것은 장치 나열이 필요해 [OD-adapter-13]이다).
4. 전송별 설정과 그 검사: 시리얼의 보레이트, 데이터 비트, 패리티, 정지 비트, 흐름 제어. 받지 않는 값은 열기 전에 거부한다. 설정에서 Win32 장치 제어 블록 값으로 옮기는 표는 순수 함수로 시험된다.
5. TCP: `std::net`으로 연결 기한, 읽기·쓰기 기한.
6. 시리얼 1부: 열기, 설정, 기한, 읽기·쓰기, 비우기. 제어선, break, 사건 대기, 다시 잡힘의 감지는 2부(4단계)다. 이 길은 시험이 닿지 않아 "실장비 미검증"이다(A-1, TS-10).
7. DLL 적재: 절대 경로로만 적재하고(찾기 경로를 쓰지 않는다, WU-9의 뜻), 이름으로 기호를 찾고, 내린다. 상대 경로와 맨 이름은 적재 전에 거부한다. 시험 수단은 [OD-adapter-13].
8. 메모리 안의 쌍: 한쪽에 쓴 바이트가 다른 쪽에서 차례대로 읽히는 trait 구현 하나. 드라이버 시험과 [OD-adapter-1]의 터널 끝이 쓴다.

**호출자가 가정하면 안 되는 것.** 열기가 장비의 존재나 신원을 확인한다. 읽기 기한이 장비의 응답 기한이다(그것은 기술 파일의 것이다). 시리얼과 DLL 길이 실장비에서 검증되었다.

**골격.** trait과 오류 타입은 진짜다. 열기와 IO의 본문은 `NotInThisStage`, 주소 해석·정규화·설정 표·메모리 안의 쌍은 계약 커밋에서 진짜(R). S3-N5a가 없앤다.

**fixture.** 크레이트를 넘는 것이 없다: 주소와 설정 표의 사례는 S3-N5a가 문서의 표에서 시험으로 쓴다. 주소 글은 `127.0.0.1`, `192.0.2.0/24`, `COM` 뒤의 지은 번호만 쓰고, 그 번호로 아무것도 열지 않는다(FX-2).

**관례에 더할 것.** 이 크레이트의 시험만 `std::net`과 Win32 장치 API를 쓸 수 있다(gate의 `device` 규칙). 시험의 루프백 듣기는 `127.0.0.1:0`에 묶고 다른 주소에 묶지 않는다.

### 1.4 계약 47 넓힘: 루프백으로 듣는 상대 (`hbs_testkit`; `hbs_testkit.md` 9절의 둘째 행)

- 덮는 것: `127.0.0.1:0`에 묶어 듣고, 손으로 쓴 원문 바이트 대본으로 답하고, 받은 바이트를 일지에 적는 상대 하나(라이브러리 함수와 그 핸들). 받은 줄을 해석해 답을 고르지 않는다(설계 11장 규칙 5, `hbs_testkit.md` 9절의 셋째 행). 연결이 끊기면 일지를 닫는다. 대본의 끝에서 더 받으면 그것도 적는다.
- 쓰는 쪽: `hbs_driver_std`의 프로세스 시험(TCP 전송으로 연 `hbs-driver-std.exe`가 보내는 바이트, ACC-3.9의 "TCP는 루프백"), 바깥 팩 2부 드라이버의 TCP 시험. `hbs_transport` 자신의 시험은 이 상대가 필요 없다(1.3절의 관례).
- 결함 상대(무응답, 늦은 응답, 끊음)와 재생 상대의 "읽지 않고 붙잡기"(I13)는 관문 부분의 것이다(16장 3.9 #31, [X-7]). 같은 문서를 고치므로 두 넓힘을 같은 꾸러미에 두거나 차례를 정한다.
- 본문: 시험 수단이고 작아서 계약 행이 진짜 본문으로 쓴다(R). 감독기 아래의 자기 시험이 같이 온다(TS-11).

### 1.5 바깥 팩 fixture 2부 (계약 30 넓힘; `demo-pack.md` 2부의 절)

**덮는 것**(설계 12장 "바깥 팩 fixture", 16장 3.2절, `demo-pack.md` 6절과 10절의 "이 단계에 없는 것"):

1. 데모 팩의 새 판(권고 `0.2.0`)을 `fixtures\s3\demo\`에 둔다([OD-adapter-18]): 1부의 타입 파일과 명령 파일(바이트 그대로), 매니페스트(`files`에 기술 파일, `[[driver]]` 하나: id는 팩 id로 시작한다, `implements = ["demo.fan@1"]`, `transports`, `descriptor`), 기술 파일(`fan` 타입의 동작과 읽기의 템플릿, `[safe]`, `[sim]`, 벤더 동작 하나([OD-adapter-12]), 스트림은 [OD-adapter-9]).
2. 그 드라이버가 적합성 녹색이다(메모리 안의 바이트 상대, ACC-3.9의 바깥 팩 몫). 루프백 TCP로도 돈다(1.4절의 상대, [OD-adapter-18]).
3. 신뢰 기록과 허용: 이 팩을 허용한 신뢰 기록 하나의 손 fixture. 기록의 꼴은 PC 단위 저장 계약의 것이고([X-6]), 이 행은 그 꼴로 데모 팩의 값만 쓴다. 나열한 파일 하나를 바꾸면 다시 꺼진다는 사례는 그 계약의 구현 꾸러미가 시험의 임시 사본으로 만든다(PCK-5).
4. 사용자 자리의 같은 팩: `fixtures\s3\user\packs\demo\0.1.0\`(1부의 바이트)와 `\0.2.0\`(2부의 바이트). 설계 4장의 사용자 자리 꼴 `<id>\<version>\`이다. 쓰는 사례(구현은 사용자 자리 꾸러미, [X-6]): 프로젝트 고정 `=0.1.0`이 사용자 자리의 두 판에서 하나를 고른다, 같은 id와 같은 바이트가 프로젝트와 사용자 자리에 있으면 충돌이 아니고 두 자리가 함께 적힌다(`PackEntry::places`), 다른 바이트면 충돌이고 어느 쪽도 고르지 않는다(FB-8).
5. 3단계의 창 없는 증명 시나리오(PCK-11 S3): 2부 판으로 `demo_fan`을 적재, 검사, 시뮬레이션 실행, 기록까지. 2부 판의 기준 기록 `fixtures\s3\demo\runs\demo_fan.run.jsonl`은 기록 머리가 바뀌는 만큼(팩 판과 다이제스트, 3단계 머리 멤버가 생기면 그것) 손으로 쓴다. 기록 계약이 3단계 머리를 바꾸는지는 [X-2]다.
6. 다이제스트 `fixtures\s3\digests\demo.txt`(`demo.txt` 2단계 꼴), Rust fixture(`hbs_bench::fixtures::manifest_demo_v2()`, `descriptor_demo_fan()`, `hbs_catalog::fixtures::demo_pack_entry_v2()`, `registry_demo_v2()` 같은 것), 데모 드라이버의 적합성 기준 세션(1.1절 표의 마지막 행).

**관례에 더할 것.** A-5, A-6. 2부의 이름(드라이버 id, 벤더 동작)도 증명 훑기의 낱말(`demo`)에 걸리게 짓는다(id가 `demo`로 시작하므로 그렇게 된다).

**이 단계에 없는 것**(2부 뒤에도). 데모 팩의 벤치 파일과 벤치 실행은 S3-ON 뒤의 일이다(설계 12장, `demo-pack.md` 10절). 3부(코드 명령)는 5단계다.

### 1.6 `hbs_debug` 계약 (번호 미정, 16장 3.9 #10; `hbs_debug.md`)

**크레이트.** `hbs_debug`(순수, 다섯째 층. `layers.json`의 `pureOrder`대로 `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`에만 기댈 수 있고 `hbs_engine`, `hbs_record`, `hbs_sim`에는 기대지 않는다). 외부 크레이트 없음(시험의 `proptest`만).

**덮는 것**(설계 8장, 11장 크레이트 표, DEB-1, DEB-2, DEB-6, ACC-3.12, ux 7절과 7.1절):

1. 중단점: 문서 계보 안의 `LineId` 집합(부르는 쪽이 갖고 세션을 넘어 산다). 계획에 대어 풀기: 그 줄의 동작 앞(`SourceMap`이 그 줄을 가리키는 노드), 관측 줄이면 그 창이 붙은 줄로 옮김(옮겨졌다는 표시와 함께), 동작이 없는 줄은 [OD-adapter-17], 다시 읽은 문서에서 다시 붙이지 못하면 "위치 잃음"(원래 줄과 함께. 다시 붙이는 입력은 [OD-adapter-16]).
2. 위치 모델 하나: 원천 넷(계획 재생, 시뮬레이션 실행, 벤치 실행, 기록)이 같은 위치 값을 쓴다. 위치는 계획의 노드 경로(`StepRef`, `ScopeSeg`), 반복의 회차, 시계 이름(계획 시간과 실행 시계를 섞지 않는다, 정직성 규칙 4), 신선도(만든 판, 그 뒤 판이 바뀌면 "낡음"이 되고 되돌아와도 살아나지 않는다)를 갖는다.
3. 조작: Continue, Step Over, Step In, Step Out, Pause, Stop. **재생 표**: 계획 재생의 위치 종류마다 조작마다의 도착 위치나 쓸 수 없는 이유. **실행 중 조작 표**: 실행 중 상태마다(진행 중, 중단점에서 멈춤, 일시 정지, 실패에서 멈춤, 정지 요청됨, 끝남, 모름) 조작마다 보낼 요청이나 쓸 수 없는 이유. ux 7.1절의 규칙을 그대로 담는다: step은 멈춤 중에만 보낸다, Continue·Pause·Stop은 마지막으로 본 상태의 가드 토큰을 싣는다, Stop은 언제나 된다(정리를 거친다), 두 번째 Stop은 "안전 상태로"다(설계 7장, ux 7절).
4. 실행 중 위치의 거울: 엔진의 디버그 사건을 이 크레이트의 입력 어휘로 받아 위치와 상태를 고친다. 입력 어휘의 자리는 [OD-adapter-16]이다. 기록 걷기는 5단계다(16장 1.2절): 원천 `기록`은 값으로만 있고 3단계에 그 입력을 만드는 쪽은 없다.

**공개 표면의 요지:**

```rust
pub struct Breakpoints { /* LineId의 집합, 넣은 차례 유지, 중복 없음 */ }
pub enum Resolution { At(PlanPoint), Moved { from: LineId, to: LineId, at: PlanPoint }, NotSettable(Reason), Lost { line: LineId } }
pub enum Source { PlanReplay, Simulated, Bench, Record }
pub struct Position { pub source: Source, pub point: Location, pub clock: PositionClock, pub freshness: Freshness }
pub enum Operation { Continue, StepOver, StepIn, StepOut, Pause, Stop }
pub struct Replay { /* Arc<계획>, 판, 커서, 중단점 */ }
impl Replay { pub fn start(plan: Arc<RunnablePlan>, revision: Revision, bp: &Breakpoints) -> Result<Replay, InvalidPlan>;
    pub fn position(&self) -> Position; pub fn availability(&self, op: Operation) -> Result<(), Unavailable>;
    pub fn execute(&mut self, op: Operation) -> Outcome; pub fn observe_revision(&mut self, r: Revision) -> Freshness; }
pub struct Live { /* 마지막으로 본 상태와 토큰 */ }
impl Live { pub fn observe(&mut self, input: LiveInput); pub fn request(&self, op: Operation) -> Result<ControlRequest, Unavailable>; }
pub fn reattach(bp: &Breakpoints, mapping: &LineMapping) -> Vec<(LineId, Resolution)>;   // [OD-adapter-16]
```

**설명 문서가 적을 것.** 위 1~4, 두 표 전체(ACC-3.12의 규범), 쓸 수 없는 이유의 낱말(ux 3절의 고정 어휘만, NM-3), 계획에 위치를 정하지 못한 노드(창 안의 관측, 펼치지 않은 반복)는 지어낸 위치가 되지 않는다는 것(legacy 시험의 "위치 없는 행은 지어낸 명령 위치가 되지 않는다"를 새 계획 IR로 다시 쓴다). 반복은 펼치지 않는다(RS-9): 반복 안의 위치는 노드와 회차다.

**호출자가 가정하면 안 되는 것.** 재생 위치가 실행 위치다. 거울의 상태가 엔진의 상태다(엔진이 토큰으로 낡은 요청을 거른다). `Lost`인 중단점은 지워졌다(남는다). 재생이 판정을 낸다(재생은 차례만 걷는다).

**골격.** `Replay`, `Live`, `reattach`의 본문이 `NotInThisStage`. 조작과 이유의 철자, 표의 데이터는 진짜(R). S3-N7이 없앤다.

**fixture.** 크레이트를 넘는 손 기준은 없다: 계획은 `hbs_plan::fixtures`의 2단계 계획 fixture(`runnable_<id>()`)를 쓴다(이미 손으로 지은 값). 두 표의 사례는 S3-N7이 문서의 표에서 시험으로 쓴다(W-6). 하나만 크레이트를 넘는다: 실행 중 입력 어휘가 묶음 C의 디버그 메시지와 맞는다는 것(그 대응은 계약 33의 대화록이나 시험이 보인다, [X-1]).

**관례에 더할 것.** legacy의 어휘(옛 행과 칸의 낱말)를 옮기지 않는다(NM-1, `names.json`). 건지는 것은 조작 행렬과 그 시험의 생각, 낡음이 붙어 사는 규칙, "위치 없는 것을 지어내지 않음", 중단점의 넣은 차례와 중복 없음이다(부록 A, 태그 `pre-pivot-T123`). 코드를 `git mv`로 되살리지 않는다(부록 A의 `hbs_plan` 행과 같은 방식).

### 1.7 넘겨받은 작은 셋

**`Engine::new`가 인자를 단 `start`를 거부한다**(묶음 B 한계 7, S2-C 결정 57절의 3, `hbs_engine.md` 16.26절의 3).

- 무엇을: `Engine::new`가 인자가 붙은 `start` 노드가 든 계획을 받으면 생기지 않고 이유가 붙은 오류다. 지금의 꼴(`EngineError::Unsupported { role, member, cause }`, `UnsupportedCause { DerivedReading, SafeVerbParams }`, 3절)에 갈래 하나를 더하는 것이 가장 작다(추론). `UnsupportedCause`는 `#[non_exhaustive]`가 아니므로 `hbs_cli`의 빠짐없는 `match`(`src\text.rs`)를 계약 행이 맞춘다(W-3).
- 어디서: 계약 32의 `hbs_engine.md` 몫(다른 부분, S3-C1)이 글과 갈래를 쓰고 S3-N2가 구현한다([X-3]). 그 부분이 받지 않으면 S3-C3의 조건부 행 h가 쓴다(3절).
- 언제: 사용자 팩 자리를 읽는 병합(사용자 자리 꾸러미 또는 S3-N6)보다 먼저 main에 있어야 한다(inv 5절의 "사용자 팩 자리를 읽기 전에"). 데모 2부의 드라이버는 매개변수 있는 스트림을 선언하지 않는다.

**링크한 팩 폴더를 레지스트리 문제 줄로 남긴다**(S2-C 결정 55절의 2, S2-R 계약의 문제 6).

- 지금: 발견은 폴더만 보고 심볼릭 링크와 junction을 말없이 넘긴다(`hbs_files.md` 30절의 3). 그 사실을 문제 하나로 보인다: `hbs_catalog::PlaceProblem`의 갈래 하나와 `hbs_files` 발견 문제의 갈래 하나, 그리고 그 사이의 옮김 줄(`hbs_files.md` 29.1절의 2 표). 따라가지는 않는다(자리 밖을 읽게 된다, 25.1절의 2).
- 어디서: 계약 26·23의 계약 변경이고, 사용자 팩 자리를 들이는 PC 단위 저장 계약의 `hbs_files`·`hbs_catalog` 몫과 같은 행에 둔다(inv 5절 "사용자 팩 자리와 함께", [X-6]). 구현은 사용자 자리의 `hbs_files` 꾸러미. 시험이 `target\` 아래에 심볼릭 링크나 junction을 만드는 수단과 그 권한 조건(개발자 모드, 관리자 권한)은 확인하지 않았다(열림). 그 꾸러미의 "추측 금지"에 적고, 만들지 못한 시험이 말없이 통과하는 길은 두지 않는다(TS-1).

**`hbs_script` `kind.rs` `message()`의 `unreachable!`**(S2-C 결정 55절의 3).

- 지금: `ScriptKind::WindowNotAttached`의 갈래가 `unreachable!`이다. 편집기 분석이 그 함수를 돈다. `message`와 `diagnostic`은 크레이트 안의 함수라 공개 표면이 바뀌지 않고 고칠 수 있다(추론: `fn message(self)`는 `pub`이 아니다).
- 어디서: 계약이 필요 없다. 작은 N 꾸러미 하나(가칭 S3-N8, 물결 1)가 panic하지 않는 길이나 타입으로 막는 길로 바꾸고, `window_not_attached`의 문장을 고정한 시험(`boot.messages`)이 그대로 통과한다([OD-adapter-23]).

## 2. 새 크레이트와 정책·매니페스트 변경

| 파일 | 바뀜 | 누가 |
|---|---|---|
| 뿌리 `Cargo.toml` | 멤버와 `[workspace.dependencies]`에 `hbs_adapter`, `hbs_driver_std`, `hbs_transport`([OD-adapter-14]), `hbs_debug` | 크레이트를 들이는 계약 행(S3-C3 행 a, S3-C4 행 a. [OD-adapter-14]의 S3-C0을 받으면 그 행). 보호 경로 |
| `Cargo.lock` | 새 크레이트와 새 간선. 새 외부 패키지는 없다(`futures`와 `windows`는 이미 lock에 있다) | 같다. 보호 경로 |
| `crates\hbs_adapter\Cargo.toml` | 일반: `hbs_rpc`, `hbs_wire`, `hbs_schema`(필요한 순수 크레이트), `futures`(=0.3.34, `std`, `async-await`, `executor`: `block_on` 예외), `windows`(=0.62.2, 시스템 공통 단조 카운터의 기능 하나. 기능 이름은 작성자가 매니페스트에 적는다). dev: `hbs_testkit`, 위 크레이트의 `fixtures` | S3-C3 행 a. 보호 경로 |
| `crates\hbs_driver_std\Cargo.toml` | `[[bin]] name = "hbs-driver-std"`. 일반: `hbs_adapter`, `hbs_transport`, `hbs_wire`, `hbs_files`, `hbs_bench`, `hbs_catalog`, `hbs_schema`, `futures`(`executor`). dev: `hbs_testkit` | 같다 |
| `crates\hbs_transport\Cargo.toml` | 일반: `hbs_schema`(필요하면), `windows`(시리얼, 파일, DLL 적재의 기능. 목록은 매니페스트가 원천). 외부 크레이트 더 없음 | 같다 |
| `crates\hbs_debug\Cargo.toml`, `crates\hbs_debug\clippy.toml` | 일반: `hbs_text`, `hbs_schema`, `hbs_plan`(필요한 순수 크레이트만). dev: `proptest`(=1.12.0), 상류의 `fixtures`. `clippy.toml`은 `tools\policy\clippy-pure.toml`의 사본(순수 크레이트) | S3-C4 행 a. 보호 경로 |
| `tools\policy\layers.json` | 크레이트 항목은 모두 이미 있다(바꾸지 않는다). `testBins.map`: `hbs_cli`에 `hbs_driver_std`를 더한다(`hbs pack test`의 프로세스 시험, [OD-adapter-1]의 실행기가 `hbs_cli`나 그 아래에 있으면). `hbs_driver_std`의 시험은 자기 실행 파일만 쓴다(cargo가 짓는다). 통합 시험 대상은 크레이트마다 하나(AR-5) | S3-C3 행 a. 보호 경로 |
| `crates\hbs_bench\Cargo.toml` | 없다(기술 파일 복호는 이미 있는 의존으로 된다, 추론). 행이 필요하다고 보면 보고한다 | |
| `tools\policy\wire-fields.txt` | 이 부분이 새 전송 필드를 정하지 않는다. 묶음 C에 이 부분이 요청한 멤버([X-1])는 계약 33의 행이 넣는다 | 계약 33의 행 |
| `tools\policy\wire-keys.txt` | 기술 파일 키 가운데 묶음 키와 겹치는 일반 낱말이 있으면 주도 세션이 병합 뒤 더한다(S2 전례) | 주도 세션 |
| `tools\policy\names.json` | 증명 훑기의 `places`에 `templates/**`, `conformance/**`(A-5) | 주도 세션(정책 조정, lead.md 10절) |
| `docs\architecture\dependencies.md` | 1장 표의 사용처: `futures`에 `hbs_adapter`, `hbs_driver_std`, `windows`에 `hbs_adapter`, `hbs_transport`, `proptest`에 `hbs_debug` | 주도 세션 |
| `fixtures\README.md` | 3단계 절: 1.1, 1.2, 1.5절 표의 `fixtures\s3\**` 행과 그 주인, 판 필드, 비교법, 읽는 크레이트. 제품 데이터 자리 `templates\`, `conformance\`의 규칙 1 덧붙임 | S3-C3의 첫 데이터 행이 한 번 쓰고 뒤 행은 고친다(S2 행 a·j3 방식) |
| 등록부 `interfaces.md` 3.4 | 계약 34의 문서 칸에 `hbs_adapter.md`, 번호 미정 계약(`hbs_debug`, 바깥 팩 2부)의 번호 | 주도 세션(16장 3.9 #10) |

- 새 설정, 환경 변수 읽기, 자리를 고르는 옵션, 대체 경로는 이 부분에서 나오지 않는다. 시간 한도는 기술 파일의 응답 기한과 엔진·어댑터의 코드 상수뿐이다(ST-3).
- 의존성 대장 밖의 외부 크레이트는 요청하지 않는다. 체크섬(합, XOR, CRC-16)은 직접 쓴다. 정규식 엔진을 쓰지 않는다.
- 크레이트를 들이는 꾸러미는 두 차선을 통틀어 한 번에 하나다(등록부 1절). 이 부분에서 그런 행은 S3-C3 행 a와 S3-C4 행 a 둘이다([OD-adapter-14]).

## 3. 계약 꾸러미의 행 나눔

두 꾸러미다. 행마다 커밋 하나. 행의 수용은 공통이다: 골격이 컴파일된다, 핵심 gate가 바뀐 크레이트를 읽는 모든 N 크레이트를 `crate` 항목으로 두고 통과한다(W-1), fixture가 값을 돌려준다, 진짜 본문(R)마다 시험이 있다, 데이터 파일마다 자기 시험이 있다, `NotInThisStage`는 그 절이 말한 자리에만 있다. 꾸러미를 병합할 때 주도 세션이 전체 gate를 돌린다.

**S3-C4: `hbs_debug` 계약**(N, 별도 검토 아니오: `hbs_debug`는 ADR 0026 결정 1의 목록 밖, 16장 3.4절 S3-C3 행).

| 행 | 범위 | 기대는 것 | 수용 |
|---|---|---|---|
| a | 크레이트 들이기: `crates\hbs_debug\**`, 보호 `Cargo.toml`(뿌리), `Cargo.lock`, `crates/hbs_debug/Cargo.toml`, `crates/hbs_debug/clippy.toml` | main | 빈 크레이트가 gate의 계층과 금지 API를 지난다 |
| b | `docs\interfaces\hbs_debug.md`(1.6절), 표면과 골격, 두 표, 이유의 철자 | a | 1.6절. 두 표의 칸마다 근거(설계 8장, ux 7절, 7.1절)가 적혀 있다 |

- 차례: 3단계의 어느 계약에도 기대지 않는다(추론). [OD-adapter-14]의 권고는 N 차선의 첫 계약 꾸러미다. 그러면 계약 33이 디버그 메시지를 이 크레이트의 어휘로 쓸 수 있다(`hbs_wire`는 `@pure_data`에 기댄다, [X-1]).

**S3-C3: 계약 34, 35, `hbs_transport` 1부, 바깥 팩 2부, 계약 47의 루프백 몫**(N, 별도 검토 예: `hbs_adapter`, `hbs_transport`, `hbs_driver_*`가 ADR 0026 결정 1의 목록이다).

| 행 | 범위(문서 밖) | 기대는 것 | 수용 |
|---|---|---|---|
| a | 크레이트 들이기: `hbs_adapter`, `hbs_driver_std`, `hbs_transport`의 빈 크레이트. 보호: 뿌리 `Cargo.toml`, `Cargo.lock`, `tools/policy/layers.json`, 세 크레이트의 `Cargo.toml` | S3-C1(PC 단위 저장과 `hbs_link`가 들어와 있다), S3-C2(묶음 C의 타입) | 2절 표. 빈 크레이트가 계층, reach, 금지 API를 지난다 |
| b | `hbs_transport.md`와 그 골격(1.3절) | a | 1.3절. 주소·설정 표와 메모리 안의 쌍이 진짜이고 시험이 있다 |
| c | `hbs_adapter.md`와 `conformance.md`의 런타임과 판정 몫, 골격(1.1절의 1, 3), 넘겨받은 둘의 글(5절) | a, S3-C2 | 1.1절. 분류표가 묶음 A·B·C의 모든 메서드를 덮는다(진짜 본문과 시험) |
| d | 계약 35: `hbs_driver_std.md`, `hbs_bench.md`의 새 절과 `hbs_bench`·`hbs_files`의 골격, 템플릿 말뭉치, `descriptor_relay8()`. 벤더 동작의 선언 꼴과 그 하류(`hbs_catalog.md`, `hbs_plan.md`의 글과 W-3 맞춤, [OD-adapter-12]) | a(c와 나란히 돌 수 있다: 겹치는 경로가 없다) | 1.2절. 설계 14장의 기술 파일이 계약의 글대로 손으로 대어 진단이 없다(그 대조를 적은 시험) |
| e | `conformance.md`의 벡터 몫과 벡터 파일, 표준 바이트 표, 실리는 템플릿(`templates\**`)과 그 다이제스트, 거부 팩 fixture | c, d | 1.1절의 2. 벡터의 단계마다 기대가 타입 파일의 선언 이름만 부른다(이름에서 뜻을 짓지 않는다). 표준 바이트 줄마다 규격과 절이 있다 |
| f | 바깥 팩 2부(1.5절): `fixtures\s3\demo\**`, `fixtures\s3\user\**`, `fixtures\s3\digests\demo.txt`, 데모 Rust fixture, 2부 기준 기록, 적합성 기준 세션, `demo-pack.md` 2부 절 | d, e, S3-C1(신뢰 기록 꼴), 기록 계약(3단계 머리, [X-2]) | 1.5절. 1부의 바이트 그대로인 파일은 바이트로 견준다. 손으로 쓴 기록과 세션이 계약 문서의 줄과 맞는다 |
| g | 계약 47 넓힘의 루프백 몫(1.4절): `hbs_testkit` 소스와 시험, `hbs_testkit.md` | a 뒤 아무 때(c~f와 나란히) | 1.4절. 감독기 아래의 자기 시험 |
| h(조건부) | 계약 32 부분이 받지 않을 때만: `hbs_engine.md`에 `start` 인자 거부의 글과 갈래, `hbs_cli` 맞춤(1.7절) | a | 1.7절 |

- 범위 파일의 꼴은 S2-C 계획 7.1절과 같다: 크레이트마다 `path crates/<crate>/src/**`와 `path crates/<crate>/tests/**`, 데이터 자리마다 `path`, 문서마다 `path docs/interfaces/<이름>.md`, 행 a만 보호 항목. 행 d는 `hbs_bench`, `hbs_files`, `hbs_catalog`, `hbs_plan`을 고치므로 `crate` 항목에 그 소비자(`hbs_sim`, `hbs_engine`, `hbs_simhost`, `hbs_cli`)를 든다. G 크레이트(`hbs_workspace`)는 주도 세션의 전체 gate가 본다(W-1).
- 행 a는 S3-C1, S3-C2와 같은 때에 돌 수 없다(뿌리 매니페스트와 lock, 등록부 1절). [OD-adapter-14]의 S3-C0을 받으면 행 a는 없고 b~h는 S3-C2를 기다리는 c만 빼고 S3-C1과 나란히 돌 수 있다.
- 행 c는 묶음 C의 바이트가 있어야 하고(S3-C2 병합), 행 f의 적합성 기준 세션도 그렇다. 행 b, d, g는 묶음 C에 기대지 않는다.
- 같은 사실을 손으로 여러 번 쓰는 곳: 데모 기술 파일(행 f), 그 복호 fixture(행 f), 벡터의 데모 몫(행 e는 std 타입만, 데모는 행 f), 기준 세션(행 f). 행 f 하나가 넷을 쓰게 해 한 에이전트 앞에 다 있게 한다(S2 계획 7.1절 끝 글머리와 같은 까닭).

## 4. 물결 꾸러미가 받는 것

범위는 2단계와 같다: 자기 크레이트의 `src\*.rs`, 지시가 준 `src\<폴더>\**`(`src\fixtures\`는 아님), `tests\**`. 보호 항목, `fixtures\`, `docs\`, 매니페스트, 정책 파일은 없다. 아래 수용 기준은 초안이고, 크레이트 밖에서 관찰되는 문장이며, 자동 시험으로 닫힌다(lead.md 5절).

| 꾸러미(가칭) | 물결(권고) | 크레이트 | 기대는 것 | 별도 검토 |
|---|---|---|---|---|
| S3-N7 | 1(S3-C4가 먼저면) | `hbs_debug` | S3-C4 | 아니오 |
| S3-N8 | 1 | `hbs_script`(`unreachable!`만) | main | 아니오 |
| S3-N5a | 2(S3-C3 행 b 뒤면 더 이르게) | `hbs_transport` 1부 | S3-C3 | 예 |
| S3-N5d | 2 | `hbs_bench`(기술 파일 복호와 템플릿 해석, 벤더 동작 선언의 복호) | S3-C3 | 아니오(목록 밖. 장비로 가는 바이트를 정하는 글을 읽으므로 주도 세션이 원하면 예) |
| S3-N9d([X-11]) | 3 | `hbs_plan`(기술 파일을 타입에 대는 검사, 벤더 동작의 결합) | S3-N5d, 3단계 `hbs_catalog` 꾸러미 | 아니오 |
| S3-N5b | 3 | `hbs_adapter` | S3-C3, S3-N4w(묶음 C 코덱) | 예 |
| S3-N5c | 4a | `hbs_driver_std` | S3-N5a, N5b, N5d, N9d | 예 |
| (다른 부분) S3-N6 | 4b | `hbs pack test` 실행기와 `[sim]` 상대([OD-adapter-1], [OD-adapter-3]) | S3-N5c | 예 |

**S3-N7 `hbs_debug`.**

1. `hbs_debug.md`의 재생 표의 칸마다 시험이 있다: 2단계 계획 fixture(`hbs_plan::fixtures`의 `runnable_<id>()` 가운데 `s1_boot`, `s3_cycle`, `suite`) 위에서 그 위치에 이르러 그 조작을 하면 표의 도착 위치나 이유가 나온다. 계획 끝에서 Continue는 쓸 수 없음(이유)이고 Stop은 된다.
2. 실행 중 조작 표의 칸마다 시험이 있다: 진행 중에 Step In은 요청을 내지 않고 이유를 낸다. 멈춤 중의 Continue는 마지막으로 본 토큰을 실은 요청이다. 상태를 모르면 Stop 밖의 조작은 쓸 수 없음(이유)이다.
3. 관측 줄(`expect`, `never`)에 건 중단점은 그 창이 붙은 줄로 옮겨지고 `Moved`에 원래 줄과 옮긴 줄이 함께 있다. 동작이 없는 줄은 [OD-adapter-17]의 답이다.
4. 판이 바뀐 뒤의 재생은 "낡음"이고, 같은 글로 되돌아와도 낡음이다. 낡은 재생에서 Stop만 된다.
5. 다시 붙이기: 줄 대응이 어느 줄에도 잇지 못한 중단점은 `Lost`이고 원래 `LineId`를 지닌다. 넣은 차례가 지켜진다.
6. 반복(`repeat 1000`) 안의 위치는 노드와 회차로 나오고, 재생이 반복을 메모리에 펼치지 않는다(만든 위치 값의 수가 걸음 수에 비례하고 회차 수에 비례하지 않는다는 시험).

**S3-N8 `hbs_script`.** 시험 밖의 어떤 입력과 길에서도 `ScriptKind`의 문장을 지을 때 panic하지 않는다. `fixtures\s2\errors\boot.messages`가 고정한 `window-not-attached`의 문장이 그대로다. 갈래를 타입으로 막으면 그것을 보이는 시험, panic 없는 길이면 그 갈래를 직접 부르는 시험이 있다.

**S3-N5a `hbs_transport` 1부.**

1. 이 크레이트의 시험이 `127.0.0.1:0`에 묶은 듣기에 문서의 TCP 꼴 주소로 열고, 준 바이트를 쓰면 듣는 쪽이 같은 바이트를 받고, 듣는 쪽의 답을 바이트 그대로 읽는다.
2. 기한 안에 아무것도 오지 않는 읽기는 기한 초과 오류이고, 상대가 닫은 연결은 닫힘 오류이고, 아무도 듣지 않는 루프백 포트로의 연결은 거절 오류다. 셋이 서로 다르다(ER-3). 사건의 차례로 단언하고 걸린 시간으로 단언하지 않는다(TS-14).
3. (조립 계획 2절 33행으로 옮김) 주소의 꼴과 정규화는 `hbs_bench`(S3-CB)의 것이고 그 수용은 S3-CB의 것이다. 이 꾸러미는 `hbs_bench`의 주소 타입을 받아 연다.
4. 시리얼 설정 표의 모든 값이 문서의 장치 제어 블록 값으로 옮겨지고, 받지 않는 값은 열기 전에 거부된다. 어느 시험도 COM 포트를 열지 않는다.
5. DLL: [OD-adapter-13]의 시험 수단으로 절대 경로의 적재와 기호 찾기가 되고, 상대 경로와 맨 이름은 적재를 부르기 전에 거부되고, 없는 기호는 타입 있는 오류다.
6. 메모리 안의 쌍: 한쪽에 쓴 바이트가 다른 쪽에서 차례대로 읽히고, 한쪽을 닫으면 다른 쪽이 닫힘을 받는다.

**S3-N5d `hbs_bench`의 기술 파일.**

1. 설계 14장의 `relay8.driver.toml`이 진단 없이 복호되고 그 값이 행 d의 Rust fixture와 같다. (조립 계획 2절 33행으로 옮김) 실리는 템플릿 전부와 데모 2부의 기술 파일(행 e와 f, 걸음 5)의 몫은 S3-N6이다.
2. 템플릿 말뭉치의 파일마다 진단이 `.diag`의 줄과 정확히 같다(위치, 심각도, 층, 종류, 범위).
3. 모르는 키, 같은 키가 겹친 표, 문법에 맞지 않는 템플릿은 각각 이름 있는 진단이다(FB-9). 타입이 선언하지 않은 동작이나 읽기를 부르는 템플릿과 타입의 인자에 없는 자리표시는 1.2절의 "타입에 대는 검사"가 진단한다(그 함수가 `hbs_plan`에 있으면 그 시험은 `hbs_plan`을 맡은 꾸러미의 것이다, [OD-adapter-2]).
4. 템플릿 글을 해석해 다시 쓰면 같은 바이트다(무손실 왕복의 속성 시험, TS-2).
5. 벤더 동작의 선언([OD-adapter-12])이 복호되고, 선언한 팩의 이름공간이 아닌 벤더 이름은 진단이다.

**3단계 `hbs_plan` 꾸러미(가칭 S3-N9d, [X-11])가 이 부분에서 받는 것.**

1. 설계 14장의 기술 파일을 그 타입(레지스트리의 타입)에 대면 진단이 없다. 템플릿 말뭉치 가운데 "타입에 맞지 않음"의 파일마다 그 진단이 `.diag`와 같다. (조립 계획 2절 33행으로 옮김) 실리는 템플릿과 데모 2부의 기술 파일의 몫은 S3-N6이다.
2. 벤더 동작 줄(`role.<벤더>.<동작>`)은 선언한 팩이 고른 팩이면 풀리고 힌트 `vendor-action` 하나를 받는다. 선언이 없으면 지금처럼 `unresolved`다. 시뮬레이션 대상의 사전 점검은 그 줄의 계획을 "시뮬레이션할 수 없음"으로 거부한다. `hbs_plan.md`의 `a_vendor_action_line_is_unresolved_and_the_plan_does_not_run`은 이 꾸러미가 새 기대로 바꾼다(그 시험을 바꾸는 꾸러미는 이것 하나).

**S3-N5b `hbs_adapter`.**

1. 시험의 장치로 런타임을 돌린 어댑터 프로세스(감독기 아래)에 안전 계획을 저장하고 stdin을 닫으면, 한가할 때, 장치 호출이 막혀 있을 때, `grace_ms`가 있는 채널에서 호출이 진행 중일 때 셋 모두 저장한 계획이 그 차례로 장치에 닿고(장치의 일지), 프로세스가 선언한 기한 안에 끝난다. 기한은 사건(프로세스 끝)으로 보고 sleep하지 않는다.
2. `device.safe`가 EOF와 같은 차례로 같은 항목을 장치에 보낸다. 지령하지 못한 항목은 `commanded: false`와 [OD-adapter-7]의 이유를 지닌다. 앞 항목의 실패가 뒤 항목을 막지 않는다.
3. 일반 요청이 큐를 채운 동안 온 `device.safe`와 `device.cancel`이 그 요청들보다 먼저 섬겨진다(답의 차례로 본다, HB-18).
4. 기한을 넘긴 호출은 `outcome_unknown`이고 장치에 같은 요청이 다시 가지 않는다(장치의 일지에 한 번, HB-2).
5. 모든 값과 항목의 시계는 `adapter`이고 `t`의 구간이 줄지 않는다. 지연 한도가 [OD-adapter-6]의 자리에 선언되어 있다.
6. `safe_only`로 연 장치에 온 `device.invoke`는 장치에 아무것도 쓰지 않고 `rejected`다.
7. 모르는 메서드는 `unsupported`, 같은 키가 겹친 요청은 형식 오류이고 연결이 이어진다.
8. ([OD-adapter-9]가 스트림을 두면) 스트림을 내는 장치에서 credit보다 많은 `device.event`가 나가지 않는다(대화록에서 센다).

**S3-N5c `hbs_driver_std`.**

1. 실리는 템플릿과 데모 2부의 기술 파일로 띄운 `hbs-driver-std.exe`가 `initialize`에 매니페스트 해시로 답하고, 다른 해시를 받으면 거절한다.
2. (조립 계획 2절 33행으로 S3-N6에 옮김. `hbs_driver_std`는 `hbs_link`에 닿지 못한다) [OD-adapter-1]의 적합성 길로 실리는 템플릿마다 그 타입의 벡터가 모두 통과하고, 줄에 오간 바이트가 벡터 파일의 표준 바이트 기대값과 바이트로 같다(SCPI 공통 명령, Modbus 프레임과 CRC).
3. TCP 전송으로 연 드라이버가 1.4절의 루프백 상대(손으로 쓴 원문 바이트 대본)에게 문서의 요청 바이트를 보내고, 그 응답을 기대한 타입 있는 값으로 돌려준다(ACC-3.9의 TCP 몫).
4. 템플릿에 맞지 않는 응답은 그 호출의 타입 있는 실패이고 원문 바이트가 붙는다. 값을 지어내지 않는다(FB-1, FB-7).
5. 기술 파일의 응답 기한 안에 답이 없으면 `outcome_unknown`이고 상대의 일지에 요청이 한 번이다.
6. 열기는 기술 파일의 신원 질의만 보낸다: 상대의 일지에 그 바이트만 있고, 답의 `sent`가 그 바이트와 같다(TYP-9). 신원 질의가 없는 기술 파일의 열기는 아무것도 보내지 않는다.
7. 받은 주소의 전송 밖의 것을 열지 않는다(검토).

**S3-N6(다른 부분)이 이 부분에서 받는 것.** `hbs pack test <폴더>`의 판정 규칙, 벡터 파일, `[sim]`의 뜻, 표준 바이트, 수준의 낱말과 그것이 매이는 다이제스트([OD-adapter-20]). 초안 수용: 데모 2부와 실리는 템플릿마다 종료 0과 능력마다 "자기 시뮬레이션과 일치". `fixtures\s3\conformance\`의 거부 팩마다 0 아닌 종료와 실패한 벡터 단계의 이름과 원문 바이트. 이 판정에 쓰인 `[sim]` 해석이 `hbs_driver_std`의 템플릿 실행 코드를 부르지 않는다(검토, A-4).

## 5. 넘겨받은 일의 자리

inv 5절과 설계 16장 3.5절의 항목 가운데 이 부분에 닿는 것이다. 다른 부분의 항목은 [X-n]으로 그 부분을 가리킨다.

| 항목 | 출처 | 계약에서 닫는 곳 | 구현에서 닫는 곳 | 차례의 조건 |
|---|---|---|---|---|
| `device.event`의 메시지 수준 모르는 멤버를 기록한다(묶음 B 한계 3) | inv 5절(S2-C 결정 40절의 6), `hbs_wire.md` 14.1절 표의 3, `hbs_record.md` 19.4절의 4 | 뜻: 계약 34(`conformance.md`의 받는 규칙 절, 1.1절의 3). 줄의 철자: 3단계 기록 계약([X-2]). 받기: `hbs_link`의 받기 계약([X-4]). 꼴은 [OD-adapter-8] | S3-N4r(줄), S3-N4(받기) | 바깥 팩 어댑터의 `device.event`를 기록하는 첫 실행(3단계에는 S3-ON 뒤의 벤치 실행)보다 먼저. 권고는 S3-N5c 병합 전 |
| 지령되지 않은 안전 항목의 stderr 이유를 기록에 싣는다 | inv 5절(S2-C 결정 48절 끝) | 뜻: 계약 34. 답의 멤버: 계약 33([X-1]). 기록: 기록 계약([X-2]). 꼴은 [OD-adapter-7] | S3-N5b(제품 어댑터), 시뮬레이터 호스트 꾸러미(`Reply::notes`를 답으로 옮김, [X-7]), S3-N4r | 묶음 C 동결 전 |
| 벤더 동사의 선언 자리(OD-44 (c))와 TYP-11의 "벤더 고유", `vendor-action` 힌트의 사례 | inv 5절, 16장 3.9 #2, S2-C 결정 56절의 1(G2 (a)), `hbs_plan.md` 4.13.5절 | 계약 35(행 d)와 그 하류의 계약 변경(`hbs_catalog.md`, `hbs_plan.md`, `hbs_engine.md`의 무장 등급, [X-3]) | S3-N5d(복호), 3단계 `hbs_catalog` 꾸러미, 3단계 `hbs_plan` 꾸러미([X-11]), S3-N2(무장에서 `energize` 이상, 무효화 사건), S3-N5c(바이트) | `hbs_plan.md`의 `a_vendor_action_line_is_unresolved_and_the_plan_does_not_run`을 바꾸는 꾸러미는 그 행의 꾸러미 하나 |
| 3.9 #22: `hbs_driver_std`가 3단계에 싣는 프레이밍 | 16장 3.9 | [OD-adapter-9] | S3-N5c | |
| 3.9 #23: DLL 적재의 시험 수단 | 16장 3.9 | [OD-adapter-13] | S3-N5a | |
| 3.9 #31의 루프백 몫 | 16장 3.9 | 1.4절(S3-C3 행 g) | 행 g(진짜 본문) | 결함 상대 몫은 [X-7] |
| 바깥 팩 2부(신뢰 기록과 허용, 사용자 자리의 같은 팩 포함) | 16장 3.2절, 3.4절 계약 목록, `demo-pack.md` 6절과 10절 | 1.5절(S3-C3 행 f) | S3-N5c(적합성), S3-N6(`pack test`), 사용자 자리 꾸러미와 신뢰 기록 꾸러미([X-6]) | 신뢰 기록의 꼴이 먼저(S3-C1) |
| `Engine::new`가 인자를 단 `start`를 거부 | inv 5절(S2-C 결정 57절의 3) | 계약 32의 `hbs_engine.md`([X-3]), 아니면 S3-C3 행 h | S3-N2 | 사용자 팩 자리를 읽는 병합보다 먼저 |
| 링크한 팩 폴더를 레지스트리 문제 줄로 | inv 5절(S2-C 결정 55절의 2) | 사용자 팩 자리를 들이는 계약의 `hbs_files`·`hbs_catalog` 몫([X-6]) | 사용자 자리의 `hbs_files` 꾸러미 | 사용자 자리와 같은 병합 |
| `hbs_script` `unreachable!` | inv 5절(S2-C 결정 55절의 3) | 없음(크레이트 안) | S3-N8 | 아무 때 |
| PCK-10: 어댑터를 argv로만 띄우고 환경 변수는 명시한 것만 | 16장 3.2절, PCK-10 | `hbs-driver-std.exe`의 argv는 계약 35(1.2절의 5). 띄우는 규칙은 `hbs_link`([X-4]) | S3-N4, S3-N5c | |
| HB-27: 현재 해시로 안전·EOF 벡터를 통과하지 못한 드라이버는 observe만 | 품질 규칙 HB-27, 설계 4장 | 어느 벡터가 "안전·EOF 벡터"인가와 결과가 매이는 다이제스트는 계약 34([OD-adapter-5], [OD-adapter-20]). 저장은 PC 단위 저장([X-6]). 무장에서 막는 것은 엔진([X-3]) | S3-N6, PC 단위 저장 꾸러미, S3-N2 | 켜는 커밋(S3-ON) 전 |
| SIM-7, TS-7: 상대는 시험 대상의 파서로 답을 만들지 않는다 | req SIM-7, 품질 규칙 TS-7 | A-4, [OD-adapter-3] | S3-N6(상대), 검토 | |
| ACC-3.9 | req 4장 | 계약 34, 35, 1.4절, 1.5절 | S3-N5c(기술 파일과 TCP), S3-N6(명령줄 몫) | |
| ACC-3.12 | req 4장 | 1.6절의 두 표 | S3-N7 | |
| 묶음 B 동결의 한계 열 가운데 이 부분의 것(3) | `hbs_wire.md` 14.1절 | 위 첫 행 | 위 첫 행 | 3 밖의 한계(1, 2, 4~10)는 계약 32와 기록 계약의 것이다 |
| B8, I13(credit 거절의 갈래)의 어댑터 쪽 | inv 5절 | 제품 어댑터는 credit을 넘지 않는다(1.1절의 1). 넘긴 어댑터를 알아보는 것은 호스트 쪽(계약 31·32, [X-3]) | S3-N5b(스트림이 있으면) | |

## 6. 다른 부분과의 접점

| # | 받는 부분 | 내용 |
|---|---|---|
| X-1 | 제어·프로토콜(계약 33, S3-C2) | 묶음 C에 이 부분이 기대는 것: (1) `device.cancel`, `device.kick`, `device.health`의 몸과 보내는 칸(`hbs_rpc.md` "칸 더하기(kick)"). (2) [OD-adapter-1]의 권고면 바이트 터널의 알림 한 쌍과 그 칸, 터널 주소의 꼴. (3) [OD-adapter-6]의 권고면 `initialize` 답의 선택 멤버(EOF 뒤 끝내는 기한, 지연 한도). (4) [OD-adapter-7]의 권고면 `device.safe` 답의 채널 항목에 이유의 선택 멤버. (5) 디버그 메시지의 몸이 `hbs_debug`의 입력 어휘와 맞는다([OD-adapter-16]: S3-C4가 먼저면 그 어휘로 쓴다). (6) `driver.discover`를 3단계 묶음 C에 두는지(16장 3.9 #36): 두면 `hbs_driver_std`가 답해야 하고 `hbs_transport` 1부에 장치 나열이 든다([OD-adapter-13]). 모든 새 이름은 그 행이 `wire-fields.txt`에 넣는다. 선택 멤버를 동결한 묶음 A의 메시지에 더하는 것은 자라는 규칙 안이다(등록부 5절, 29b의 `as` 전례) |
| X-2 | 3단계 기록 계약(S3-N4r의 계약) | (1) `event` 줄에 메시지 수준 모르는 멤버의 경로와 원문 값을 받은 차례로 싣는 선택 멤버([OD-adapter-8]). (2) 안전화의 끝 상태 줄에 지령되지 않은 항목의 이유([OD-adapter-7]). (3) 3단계 기록 머리가 바뀌면 2부 기준 기록(행 f)이 그 꼴로 쓴다: 바뀌는지와 그 판 줄을 먼저 알려 달라. (4) 벤치 실행의 머리에 역할마다 드라이버 검증 수준을 적는 자리(설계 7장 기록 머리), 3단계에는 많아야 "자기 시뮬레이션과 일치"(A-2) |
| X-3 | 엔진과 안전(계약 31·32의 `hbs_engine.md` 몫, S3-C1, S3-N2) | (1) 1.7절의 `start` 인자 거부를 계약 32가 쓴다. (2) 벤더 동작은 무장에서 `energize` 이상이고 설정값 되읽기의 무효화 사건이다(설계 3장, 7장, HB-13). (3) 안전 계획 항목의 `grace_ms`가 "진행 중인 중단 불가 동작"의 유예라는 읽기([OD-adapter-21])와 어댑터가 그것을 지키는 차례가 맞는다. (4) 사다리의 최악 시간이 어댑터가 선언한 EOF 기한을 읽는다([OD-adapter-6]). (5) 시계 `adapter`를 엔진 시계에 잇는 대응(묶음 B 한계 2, E3, B16 (a))이 어댑터가 찍는 `Stamp`의 성질(시스템 공통 단조 카운터)을 전제로 한다. (6) `identity` 객체의 내용(계약 32)에 기술 파일의 신원 응답이 대어지는 꼴. (7) `mode: safe_only`의 낱말과 뜻 |
| X-4 | 어댑터 호스팅(`hbs_link`, S3-N4와 그 계약) | (1) 받기가 메시지 수준 모르는 멤버를 X-2의 줄로 넘긴다(지금 `hbs_cli` `src\intake.rs`가 `LineThrough::Raw`로 넘기는 길, `hbs_cli.md` 21.8절의 2). (2) 기술 파일 드라이버를 띄우는 규칙: `<설치>\hbs-driver-std.exe`, argv(계약 35), 작업 폴더는 팩 폴더, 환경 변수 없음, `SafeOnEof`. (3) [OD-adapter-1]의 권고면 `hbs_link`가 터널 주소로만 여는 적합성 세션 하나를 갖는다. 그러면 `device.invoke`를 보내는 길이 `hbs_link` 안에만 있다(주도 세션의 도구 일 3의 훑기 규칙과 맞는다, 16장 3.5절) |
| X-5 | 명령줄(3단계 명령줄 계약, S3-N6) | (1) `hbs pack test`의 명령 꼴, 종료 코드, 출력(능력마다 수준의 낱말, 실패한 벡터 단계와 원문 바이트). (2) [OD-adapter-3]의 권고면 `[sim]` 상대를 S3-N6이 쓴다(드라이버와 다른 에이전트). (3) `Install`에 `hbs-driver-std.exe`와 `templates\`의 접근자(`hbs_cli.md` 4절의 꼴). (4) `testBins`에 `hbs_driver_std`(2절). (5) 적합성 실행이 실행 기록을 남기는지([OD-adapter-20]) |
| X-6 | PC 단위 저장(`hbs_machine_store`, 사용자 팩 자리, S3-C1, S3-N3) | (1) 신뢰 기록의 꼴(행 f가 데모 팩의 값으로 fixture를 쓴다). (2) 적합성 결과의 저장: 팩 id, 판, 다이제스트, 드라이버 id, 능력마다 수준. 다이제스트가 바뀌면 수준은 "선언됨"으로 읽힌다(HB-27, [OD-adapter-20]). (3) 사용자 자리 꼴 `<id>\<version>\`과 한 id 두 판의 고르기, 같은 바이트의 두 자리(1.5절의 4). (4) 링크한 팩 폴더의 문제 갈래(1.7절)를 같은 계약 변경에 둔다. (5) 시험이 사용자 자리를 `target\` 아래에 두는 길(16장 3.9 #24)을 2부 fixture가 따른다 |
| X-7 | 관문의 결함 장치와 시뮬레이터(계약 24·44·47 넓힘, S3-F1, 시뮬레이터 호스트 꾸러미) | (1) `hbs-sim.exe`가 지령되지 않은 안전 항목의 이유를 stderr 대신 X-1 (4)의 멤버로 낸다(S2-C 결정 48절의 `Reply::notes`). (2) 계약 47 넓힘을 이 부분(루프백 몫)과 나눠 쓴다: 같은 `hbs_testkit.md`를 고치므로 행 g와 차례를 맞춘다. (3) 바이트 없는 벡터를 `hbs-sim.exe`에도 댈지([OD-adapter-19]) |
| X-8 | G 차선 | (1) `hbs_debug`의 3단계 소비자는 없다(디버그 연결과 화면은 5단계, 16장 3.4절 "묶음 C의 소비자"). `hbs_runs`가 3단계에 그것을 쓰면 알려 달라. (2) 낱말 "자기 시뮬레이션과 일치", "템플릿(미검증)", "벤더 고유"는 ux 3절의 것을 그대로 쓴다(A-2). (3) `hbs_files::kind_of`에 기술 파일 갈래가 생기면(1.2절) 편집기가 그 진단을 보일 수 있다. 3단계 G 몫에 넣을지는 G 계약 계획이 정한다 |
| X-9 | `hbs_text`(계약 13 넓힘, 줄 비교, 16장 3.9 #29) | `hbs_debug`는 줄 비교를 부르지 않고 부르는 쪽이 지은 줄 대응을 받는다([OD-adapter-16]). 줄 비교의 결과에서 그 대응(옛 `LineId`에서 새 `LineId` 또는 없음)을 지을 수 있으면 된다 |
| X-10 | 주도 세션 | 2절 표의 주도 세션 몫(`names.json`의 증명 훑기 자리, `dependencies.md`, `wire-keys.txt`, 등록부의 문서 칸과 번호). 0.3절의 설계 고침: 설계 4장(기술 파일 드라이버의 키, [OD-adapter-11]), 설계 11장 규칙 6의 읽기([OD-adapter-2]), 12장 3단계 표와 req 4장 대응 표(S3-N5를 넷으로, S3-N7의 물결, [OD-adapter-15]). `stageEndCrates`는 이 부분이 바꾸지 않는다 |
| X-11 | std 팩 개정과 계약 변경(S3-CS, S3-CX), 3단계 `hbs_catalog`·`hbs_plan` 꾸러미 | (1) 실리는 템플릿은 std 팩에 넣지 않는다([OD-adapter-10]): std 팩의 바이트와 다이제스트는 이 부분 때문에 바뀌지 않는다. (2) 벤더 동작의 레지스트리 멤버와 결합(`vendor-action` 힌트, 시뮬레이션 대상의 사전 점검 거부 "시뮬레이션할 수 없음")을 3단계 `hbs_catalog`·`hbs_plan` 꾸러미가 받는다. (3) [OD-adapter-2]의 권고면 기술 파일을 타입에 대는 검사 함수도 `hbs_plan`의 것이다. `hbs_plan`의 3단계 꾸러미가 따로 없다면(16장 3.4절 물결 표에 없다) 작은 꾸러미 하나(가칭 S3-N9d, 물결 3, S3-N5d 뒤, S3-N5c 앞)가 (2)의 결합과 (3)을 맡는다 |
| X-12 | 입력 크기 한도 표(S3-CX) | 기술 파일 하나의 바이트 상한, 벡터 파일과 템플릿 수의 상한을 그 표에 한 줄씩 |

## 7. 열린 결정

| # | 결정 | 선택지와 영향 | 권고 | 막는 것 |
|---|---|---|---|---|
| OD-adapter-1 | 적합성의 바이트 상대가 어디서 돌고, 실행기가 어디 있고, EOF 뒤에 무엇이 나갔는지를 무엇으로 보나. `hbs.exe`는 장비 통신을 할 수 없다(gate `device` 규칙: `std::net`은 `hbs_transport`와 `hbs_testkit`만). 가상 시리얼 포트는 금지다 | (a) **호스트 쪽 상대와 바이트 터널.** 실행기가 드라이버를 "터널 주소"로 연다. 드라이버의 전송은 그 주소에서 바이트를 묶음 C의 알림 한 쌍으로 실어 호스트와 주고받고, 호스트 메모리의 `[sim]` 상대가 답하고 받은 바이트를 일지에 적는다. 호스트가 stdin을 닫아도 stdout은 읽으므로 EOF 뒤의 안전 바이트가 호스트에 보인다. 증거를 호스트가 안다(HB-25: 팩이 말한 것을 사실로 적지 않는다). 5단계의 코드 드라이버도 같은 길을 쓸 수 있다(그 어댑터가 터널을 구현해야 한다). 비용: 묶음 C에 적합성 전용 알림 둘이 들고 3단계 끝에 동결된다(소비자는 `hbs pack test`). (b) **어댑터 안의 상대.** 드라이버 프로세스 안에서 메모리 안의 상대가 돌고, 일지는 끝나기 전에 알림으로 낸다. 터널이 없다. 증거가 어댑터의 말이다(코드 드라이버에서 HB-25와 어긋난다). EOF 뒤 일지를 쓰는지가 어댑터에 달린다. (c) **루프백 상대 프로세스.** 소켓을 쓸 수 있는 것은 드라이버 실행 파일뿐이라 상대도 드라이버 실행 파일이어야 하고, 시리얼 기술 파일을 TCP로 바꿔 열어야 하고, 포트를 골라야 한다. 실행기의 자리: (i) `hbs_link`의 적합성 세션(터널 주소로만 연다. `CheckedCall`의 길과 다른 타입), (ii) `hbs_cli` 모듈(그러면 `device.invoke`가 `hbs_link` 밖에서도 나간다) | (a)와 (i). 판정과 출력은 `hbs pack test`(S3-N6)가 한다 | 행 c, 계약 33의 터널 멤버, S3-N5b, N5c, S3-N6 |
| OD-adapter-2 | 기술 파일의 복호기와 템플릿 파서가 어디 사나(0.3절의 둘째 어긋남) | (a) **`hbs_bench`에 모델, 복호기, 템플릿 파서. `hbs_driver_std`에 실행(바이트 짓기와 읽기).** 설계 11장의 크레이트 표와 등록부의 계약 35 크레이트에 맞는다. `hbs_bench`는 `hbs_catalog`와 같은 층이라 타입을 못 보므로, 기술 파일을 타입에 대는 검사는 둘을 보는 순수 함수 하나(권고 `hbs_plan`)가 하고 `hbs_driver_std`와 실행기도 그것을 부른다. 편집기와 `hbs check`가 프로세스 없이 기술 파일 진단을 낼 수 있다(PF-5). 규칙 6은 "쌍둥이 쪽은 기술 파일을 해석하지 않는다"로 읽힌다: `hbs_sim`이 `hbs_bench`를 통해 그 코드에 닿지만 부르지 않는다(gate의 reach 규칙은 `@drivers`만 본다, 검토가 본다). (b) **둘 다 `hbs_driver_std`.** 규칙 6을 글자대로 지킨다. 편집기는 TOML 진단만 보이고, 템플릿 오류는 어댑터를 띄워야 알 수 있다. 상대가 템플릿을 읽으려면 둘째 파서가 필요하다(AGENTS 10의 중복 구현). (c) **새 순수 크레이트**(가칭 `hbs_descriptor`, 셋째 층): 설계 11장 크레이트 표와 `layers.json`의 변경(설계 변경) | (a). 규칙 6의 읽기를 주도 세션이 정하고 `hbs_sim.md` 머리의 문장을 같은 뜻으로 고친다 | 행 d, S3-N5d |
| OD-adapter-3 | `[sim]` 해석(상대)이 드라이버와 어떻게 독립인가(SIM-7, TS-7, DR-6) | (a) 상대는 [OD-adapter-1]의 실행기 쪽 크레이트에 두고 드라이버를 쓴 에이전트와 다른 에이전트(S3-N6)가 계약 35의 `[sim]` 글만 보고 쓴다. 템플릿의 글을 타입 있는 템플릿으로 읽는 것(파싱)은 `hbs_bench`의 것을 함께 쓴다. TS-7의 "파서"는 응답 파서(바이트에서 값)이고, 상대는 드라이버의 요청 인코더와 응답 파서를 부르지 않는다. 같은 템플릿 파싱의 결함이 양쪽에 비칠 수 있으므로 실리는 템플릿에는 제품이 쓴 바이트 기대값을 둔다(1.1절 표). (b) 상대가 템플릿 파싱도 따로 한다: 같은 문법의 둘째 구현이다. (c) 상대를 `hbs_driver_std` 안의 다른 모듈로 두고 다른 에이전트가 쓴다: 독립이 크레이트 경계가 아니라 작성자에게만 기댄다 | (a) | 행 e, S3-N6 |
| OD-adapter-4 | 타입별 벡터의 기대가 어디서 오나, 벡터가 어디 사나 | (a) std 타입마다 손으로 쓴 벡터, 팩 타입(데모)은 공통 몫(핸드셰이크, 오류, 기한, 취소, 안전 계획, EOF)만. (b) 타입 파일의 선언(동작, 읽기, 고정 안전 상태와 그 확인 조건, 쌍, 그룹)에서 차례를 짓고, 동작 뒤의 읽기 값을 그 타입의 쌍둥이(`hbs_sim`, 드라이버와도 `[sim]` 상대와도 다른 셋째 구현)가 낸다. 팩 타입도 같은 길이다. (c) (b)에 더해, 표준이 있는 곳과 실리는 템플릿에는 손으로 쓴 바이트 벡터. 자리: 벡터는 제품 데이터라 `fixtures\`가 아니라 `conformance\`(새 자리, 실행기가 싣는다) | (c). `conformance\`에 둔다. 쌍둥이에 값이 없는 읽기(채널마다 다른 측정값 같은 것)는 그 단계가 "형식만 본다"고 벡터에 적는다 | 행 e, S3-N6 |
| OD-adapter-5 | 능력의 단위와 "안전·EOF 벡터"의 집합(TYP-10, HB-27) | (a) 동작과 읽기 하나하나. (b) 타입의 기본 몫과 선언된 그룹마다(드라이버가 `groups`로 알리고 역할이 `needs`로 요구하는 단위). 안전 계획 저장, `device.safe`, EOF 세 경우는 따로 "안전·EOF" 하나. (c) 드라이버 하나에 수준 하나 | (b) | 행 c, e, [X-6] |
| OD-adapter-6 | 어댑터의 EOF 뒤 끝내는 기한과 지연 한도를 어디에 선언하나 | (a) 매니페스트 `[[driver]]`의 키(정적. 설계 4장에 그런 키가 없다). (b) `initialize` 답의 선택 멤버(묶음 C, 모든 어댑터. 제품 런타임은 코드 상수로 채운다). (c) 제품 어댑터의 코드 상수만(코드 드라이버는 선언할 곳이 없다) | (b). 적합성이 실제 끝남이 그 기한 안인지 본다 | 행 c, [X-1], [X-3] |
| OD-adapter-7 | 지령되지 않은 안전 항목의 이유를 어떻게 싣나 | (a) `device.safe` 답의 채널 항목에 선택 멤버 하나(오류 객체의 `kind`와 `detail?` 꼴을 다시 쓴다). 타입이 있고 잃지 않는다. 기록의 끝 상태 줄에 그 이유. (b) 어댑터의 stderr를 호스트가 기록에 옮긴다: stderr는 압력 아래 버려질 수 있다(계약 10). (c) 답 앞의 `log` 알림: 손실 허용이다 | (a) | 행 c, [X-1], [X-2], [X-7] |
| OD-adapter-8 | 메시지 수준 모르는 멤버를 기록에 적는 꼴과 그 때 | (a) `event` 줄의 선택 멤버 하나: 모르는 멤버마다 받은 메시지에서의 경로와 원문 JSON 글, 받은 차례(`hbs_wire.md` 23절의 `unknown_fields`와 같은 차례). 자라는 규칙 안이라 판 줄이 오르지 않는다. (b) 따로 선 `fault`나 알림 줄: 그 메시지의 `event` 줄과 떨어진다. (c) 원문 메시지 전체를 싣는다: 같은 항목을 두 번 적는다. 때: 바깥 팩 어댑터의 `device.event`를 기록하는 첫 실행 전 | (a). S3-N4r와 S3-N4가 S3-N5c 병합 전에 병합한다(바깥 드라이버가 사건을 내는 일이 생기기 전) | [X-2], [X-4] |
| OD-adapter-9 | 3단계 템플릿 언어의 프레이밍과 스트림(16장 3.9 #22) | 프레이밍: (a) SCPI(줄, 종결 글, `*OPC?`, 오류 비우기), ASCII 줄, 16진 프레임과 체크섬(합, XOR, CRC-16), Modbus RTU. HID 보고서와 SLCAN은 4단계(`hbs_transport` 2부의 HID, 12장 4단계 N의 SLCAN). (b) (a)에서 16진 프레임과 Modbus를 뺀다. (c) TYP-6의 여섯 모두. 스트림(요청하지 않은 메시지를 `device.event`로): (i) 줄 프레이밍에 한해 3단계에 둔다. 데모 `alarm`이 바깥 팩 사건으로 묶음 B를 지나고, 어댑터 런타임의 credit에 소비자가 생기고, 계약 32의 벤치 시계 워터마크(묶음 B 한계 2)에 만드는 쪽이 생긴다. 비용: 스트림 벡터(credit, `seq`, 워터마크). (ii) 3단계에는 없다. 키는 이름 있는 진단으로 거부하고 구독은 `unsupported`(`hbs_wire.md` 17.1절의 규칙: 타입이 선언하지 않았거나 이 어댑터가 낼 수 없는 스트림, S2-C 결정 57절의 W14). `alarm`은 "선언됨"으로 남고 `hbs_adapter`의 credit 몫은 스트림을 내는 첫 드라이버와 함께 온다 | 프레이밍 (a), 스트림 (i) | 행 d, e, f, S3-N5b, N5c |
| OD-adapter-10 | 3단계가 싣는 기술 파일의 집합과 자리(ADR 0030 결정 2: "3단계 계약 계획이 정하는 일반 꼴과 템플릿") | 집합: (a) 프레이밍마다 하나: SCPI 전원(IEEE 488.2 공통 명령과 SCPI-99의 표준 명령만, `supply@1`), Modbus RTU 릴레이(코일, 공개 Modbus 규격, `relay@1`. 조립 계획 OD-74로 고침: 규격은 기능 코드, 프레임, CRC만 정하므로 파일 머리에 "규격이 정한 것(기능 코드, CRC)"과 "지은 것(채널과 코일 번호의 대응, 슬레이브 주소, 기본 통신 설정)"을 가르고, 표준 바이트 기대값은 규격이 정한 몫에만 둔다), ASCII 줄 릴레이(설계 14장의 꼴, 지은 명령임을 파일 머리에 적는다), 16진 프레임 릴레이(지은 프레임과 체크섬). (b) SCPI 전원 하나. 자리: (i) 설치의 `templates\<이름>\`(저장소 뿌리 `templates\`): 팩 폴더 꼴이라 `hbs pack test`가 돌지만 발견 자리 밖이라 레지스트리에 들지 않는다. (ii) 제품 자리의 팩들: 레지스트리와 모든 레지스트리 다이제스트가 바뀐다. (iii) std 팩 안(S3-CS): std 다이제스트와 그것을 인용한 기준이 다시 난다 | 집합 (a), 자리 (i). 모두 "템플릿(미검증)"이고 근거 규격의 이름과 절을 파일에 적는다. 소유자 장비의 기술 파일은 4단계다(ADR 0030 결정 2) | 행 e, [X-5], [X-11] |
| OD-adapter-11 | 기술 파일 드라이버의 `open_effects`, `identify`, `settings`, `target`을 어디에 두나(0.3절의 첫 어긋남) | (a) 매니페스트만(설계 4장). 설계 14장의 기술 파일과 2단계 fixture가 진단을 받으므로 설계 14장과 그 fixture를 고쳐야 한다(fixture는 2단계 기준이라 W-5/A-6과 부딪힌다). (b) 기술 파일 드라이버는 기술 파일에(설계 14장), 코드 드라이버는 매니페스트에. 기술 파일 드라이버의 매니페스트에도 있으면 `key-conflict`. 레지스트리의 드라이버 요약은 적재기가 나열된 기술 파일을 읽어 채운다. 설계 4장의 문장에 주를 단다. (c) 둘 다 받고 같아야 한다 | (b) | 행 d, `hbs_bench.md` 24절의 고침 |
| OD-adapter-12 | 벤더 동사의 선언 자리와 3단계 범위(OD-44 (c), TYP-11 S2·S3, 16장 3.9 #2) | 자리: (a) 매니페스트 `[[driver]]`의 동작 표. (b) 기술 파일 드라이버는 기술 파일의 `[verb.<벤더>.<동작>]`(타입 있는 인자와 효과, 바이트가 한 곳), 코드 드라이버의 꼴은 계약 39와 함께 5단계. (c) 타입을 넓히는 파일(타입은 그룹을 더하는 방식으로만 자란다, 설계 4장 버전과 맞지 않는다). 벤더 이름: 선언한 팩 id의 첫 조각(이름공간 규칙과 같다. 고른 두 팩이 같은 첫 조각으로 같은 타입에 같은 동작을 내면 충돌, FB-8). 범위: (i) 꼴과 정적 길 전부(복호, 레지스트리, 결합과 힌트 `vendor-action`, 시뮬레이션 사전 점검의 "시뮬레이션할 수 없음", 무장의 `energize` 이상). 데모 2부가 벤더 동작 하나를 진다. 실리는 템플릿에는 벤더 동작이 없다(벤더 고유는 모델을 짐작하는 일이다, ADR 0030 결정 2). (ii) 꼴만 3단계, 구현은 4단계(TYP-11과 ACC-2.4의 기록을 4단계로 고친다) | 자리 (b), 범위 (i) | 행 d, f, [X-3], [X-11] |
| OD-adapter-13 | `hbs_transport` 1부의 범위와 DLL 적재의 시험(16장 3.9 #23) | 범위: (a) TCP, 시리얼 1부(열기, 설정, 기한, 읽기·쓰기, 비우기), DLL 적재(절대 경로, 기호), 메모리 안의 쌍. 장치 나열(USB 신원에서 COM으로 풀기, `driver.discover`)은 3.9 #36이 `driver.discover`를 3단계에 두면 넣고 아니면 4단계. 제어선 읽기는 3.9 #37이 탐침의 COM 길을 3단계에 두면 넣는다. (b) TCP만, 나머지는 4단계(12장과 다르다). DLL 시험: (i) 알려진 폴더 API로 얻은 시스템 폴더의 OS DLL(예: `kernel32.dll`)을 절대 경로로 적재하고 이름 있는 기호를 찾는다. 벤더 DLL이 아니다. (ii) `hbs_testkit`의 대역 디버거 DLL(cdylib 대상, gate의 `ffi` 규칙과 AR-5, 빌드를 새로 본다. 5단계의 `hbs_driver_t32`와 함께가 맞다). (iii) 시험 없이 "미검증" | 범위 (a), DLL 시험 (i). 3.9 #37이 탐침의 TRACE32 길을 3단계에서 빼면 DLL 적재도 쓰는 곳이 없어지므로 함께 4·5단계로 뺀다 | 행 b, S3-N5a |
| OD-adapter-14 | 계약 꾸러미의 차례 | (a) `hbs_transport`를 S3-C1에서 들인다(16장 그대로): S3-C1이 커진다. 엔진 쪽은 이 크레이트를 쓰지 않는다. (b) S3-C3에서 들인다(그 소비자가 드라이버뿐이다). `hbs_debug`: (c) 16장대로 S3-C3 뒤. (d) N 차선의 첫 계약 꾸러미: 3단계의 다른 계약에 기대지 않고, 계약 33이 디버그 메시지를 그 어휘로 쓸 수 있고, S3-N7을 물결 1로 당길 수 있다. 크레이트 들이기: (e) 꾸러미마다 따로(한 번에 하나라 직렬이 길어진다, 16장 3.10의 위험). (f) 3단계 N 크레이트 일곱(`link`, `engine_client`, `adapter`, `transport`, `driver_std`, `machine_store`, `debug`)을 한 행(가칭 S3-C0)에서 계획한 의존과 함께 들이고 뒤 계약 꾸러미는 매니페스트를 건드리지 않는다. 의존이 뒤에 바뀌면 그 꾸러미가 다시 lock을 잡는다 | (b), (d), (f). (f)는 다른 부분의 계획과 함께 주도 세션이 정한다 | 3절의 차례 |
| OD-adapter-15 | 물결 꾸러미 나눔(16장 3.9 #39) | (a) 16장대로 S3-N5 하나(크레이트 셋)와 S3-N7 물결 5. (b) S3-N5a(`hbs_transport`), S3-N5d(`hbs_bench`의 기술 파일), S3-N5b(`hbs_adapter`), S3-N5c(`hbs_driver_std`)로 나누고, 상대는 S3-N6. S3-N7은 S3-C4 뒤 물결 1 | (b). "크기는 크레이트 하나쯤"(lead.md 5절). 받아들이면 12장 3단계 표와 req 4장 대응 표를 한 변경에서 고친다 | 4절 |
| OD-adapter-16 | `hbs_debug`의 입력 어휘와 다시 붙이기의 입력 | 어휘: (a) 이 크레이트의 어휘(계획의 노드 경로 `StepRef`·`ScopeSeg`, 회차, 토큰, 멈춘 까닭). 엔진 사건과 기록에서의 옮김은 부르는 쪽(`hbs_runs`, 5단계)의 일. 계층 순서 그대로. (b) `pureOrder`에서 `hbs_debug`를 `hbs_engine`·`hbs_record` 위로 올려 그 타입을 바로 쓴다(설계 11장 규칙 1의 변경). 다시 붙이기: (i) 부르는 쪽이 지은 줄 대응(옛 `LineId` → 새 `LineId` 또는 없음)을 받는다. `hbs_text`의 줄 비교(3.9 #29)를 기다리지 않는다. (ii) `hbs_text`의 줄 비교를 스스로 부른다 | (a), (i) | S3-C4, S3-N7, [X-1], [X-9] |
| OD-adapter-17 | 동작이 없는 줄의 중단점(주석, 빈 줄, `test`·`step`·`setup`·`teardown`의 머리, `uses`, `about`) | 설계 8장은 "어느 줄에나 걸린다"고 한다. (a) 모두 "걸 수 없음(이유)". (b) 블록의 머리는 그 블록의 첫 동작 앞으로 옮기고 옮겨졌다고 보인다. 주석과 빈 줄은 다음 동작으로 옮긴다. (c) 블록의 머리는 (b), 주석·빈 줄·선언 줄은 "걸 수 없음(이유)" | (c). 낱말은 ux 3절에서 고르고, 없으면 ux에 더하는 것은 주도 세션의 문서 꾸러미다 | S3-C4 |
| OD-adapter-18 | 바깥 팩 2부의 자리, 판, 드라이버의 꼴 | 자리와 판: (a) `fixtures\s2\demo\`를 고치고 2단계 데모 기준(기록, 대화록, `demo.txt`)을 계약 행이 다시 낸다. (b) `fixtures\s3\demo\`에 새 판(`0.2.0`), 2단계 폴더는 그대로(A-6). 사용자 자리 fixture가 `0.1.0`(2단계 바이트)과 `0.2.0`을 함께 가져 두 판 고르기의 사례가 된다. 드라이버: 전송 `serial`과 `tcp` 둘을 선언한 ASCII 줄 프레이밍(지은 명령), 벤더 동작 하나([OD-adapter-12]), `alarm`은 [OD-adapter-9]의 답 | (b), 드라이버는 위 꼴 | 행 f |
| OD-adapter-19 | 제품 시뮬레이터 호스트가 적합성을 받나(PCK-2 "쌍둥이도 같은 적합성"), `hbs_simhost`가 `hbs_adapter`로 옮겨 가나 | (a) 벡터마다 "바이트 없음"을 적어 두고, 결함 모드를 넓히는 꾸러미가 그것을 `hbs-sim.exe`에 댄다(EOF의 관측 수단은 계약 31의 몫, 16장 3.9 #6). 옮겨 가지 않는다. (b) 3단계에 `hbs_simhost`를 `hbs_adapter`로 옮기고 같은 벡터를 댄다: 동결한 묶음 B의 서빙을 다시 쓰는 위험. (c) 7단계(증명)로 미룬다 | (a) | [X-7] |
| OD-adapter-20 | 적합성 결과의 저장, 허용 전제, 기록 | (a) 실행 기록(`run.jsonl`)을 남기지 않는다. 결과는 PC 단위 저장에 팩 id, 판, 팩 다이제스트, 드라이버 id, 능력마다 수준으로 적는다. 다이제스트가 다르면 "선언됨"으로 읽는다. 기술 파일 팩은 허용 없이 시험할 수 있다(띄우는 것은 제품 실행 파일이고 전송은 터널뿐이다). 코드 팩(5단계)은 허용이 먼저다. (b) 결과를 저장하지 않고 매번 돈다: HB-27의 "현재 해시로 통과"를 무장이 볼 길이 없다. (c) 기술 파일 팩도 허용이 먼저(PCK-5를 넓게 읽는다) | (a). PC 단위 저장 부분이 꼴을 정한다 | S3-N6, [X-6] |
| OD-adapter-21 | "flash 도중"의 EOF를 3단계에 무엇으로 보나 | (a) "저장한 안전 계획에서 `grace_ms`가 0보다 큰 채널에서 호출이 진행 중일 때의 EOF"로 읽는다. `[sim]` 상대가 답을 늦춰 어느 기술 파일 드라이버로나 만든다. 디버거의 굽기 자체는 5단계 드라이버와 함께 온다. (b) 굽기를 하는 타입의 드라이버에만: 3단계 기술 파일에는 없어 그 경우가 3단계에 서지 않는다 | (a). 엔진 쪽이 `grace_ms`를 그렇게 채우는지 맞춘다([X-3]) | 행 c, e |
| OD-adapter-22 | 계약 작성자가 정하고 주도 세션이 확인하는 작은 읽기(S2 OD-L-22 방식) | 어댑터의 EOF 기한과 지연 한도의 값, 터널 알림의 이름(계약 33과 함께), `hbs-driver-std.exe`의 argv 꼴, 기술 파일의 키 이름(`wire-fields.txt`와 겹치지 않게), 자리표시의 탈출 꼴, 체크섬 이름의 철자, 벡터 파일의 꼴과 판 줄, 크기 상한의 값, `hbs_debug` 이유 낱말의 철자 | 작성자가 정하고 이유를 적는다. 상수의 값에 기대는 기준은 그 경계 사례뿐이다 | 없음 |
| OD-adapter-23 | `hbs_script` `unreachable!`을 고칠 자리 | (a) 작은 N 꾸러미 하나(S3-N8, 물결 1, 계약 없음). (b) 다음에 `hbs_script`를 고치는 꾸러미에 얹는다: 3단계에 그런 꾸러미가 계획에 없다. (c) 주도 세션이 직접: 코드는 꾸러미로 한다(lead.md 10절) | (a) | 없음 |

**주도 세션에 남기는 말.** 이 부분의 권고를 모두 받으면 새 외부 크레이트는 없고, 동결한 묶음 A·B의 바이트는 바뀌지 않으며(선택 멤버만 더한다), 2단계 기준 파일은 하나도 다시 나지 않는다(A-6). 설계 변경은 셋이다: 설계 4장의 기술 파일 드라이버 키([OD-adapter-11]), 설계 11장 규칙 6의 읽기([OD-adapter-2]), 12장 3단계 표의 나눔([OD-adapter-15]). 소유자에게 물을 것은 없다고 읽었다: ADR 0030 결정 2가 템플릿의 집합을 3단계 계약 계획에 맡겼다([OD-adapter-10]).

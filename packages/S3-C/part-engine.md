# S3 계약 계획, 부분 "engine": 계약 31, 계약 32(엔진·통신), PC 단위 저장, 안전 관문의 계약 쪽, std 팩 개정(S3-CS), S3-CX, 결함 모드(계약 24·44·47 넓힘)

- 쓴 이: 주도 세션이 띄운 계획 에이전트. 아무것도 빌드하거나 돌리지 않았다. 코드와 데이터에 대한 문장은 main `220a49f`의 계약 문서, 소스, fixture를 읽은 것이다(0.2절).
- 덮는 것: 계약 31(`SafeOnEof`, `hbs_rpc`), 계약 32 가운데 `hbs_engine.md`와 `hbs_transport.md`의 몫과 2단계가 넘긴 것, PC 단위 저장 계약(`hbs_machine_store`: 신뢰 기록, 허가, 장비 잠금, 통전 기록부, 사용자 팩 자리), 안전 관문 항목의 계약 쪽 전부(설계 16장 3.6절, inv 5절), std 팩 개정(S3-CS), S3-CX(입력 한도 표, 저장 하나, import 매핑 하나), `hbs_sim`·`hbs_simhost`의 결함 모드(계약 24·44 넓힘), `hbs_testkit`의 결함 상대(계약 47 넓힘).
- 덮지 않는 것(다른 부분): 계약 33(묶음 C의 바이트, 제어 프로토콜, `hbs_engine_client`), 3단계 명령줄, `hbs_link`의 계약 문서(부분 "proto"가 [OD-proto-32] (b)로 맡겠다고 했다. 이 부분은 엔진 쪽 포트의 뜻과 관문 규칙을 주고 그 문서가 싣기를 요청한다, 6절 R-4), 3단계 기록 몫(줄의 철자), 계약 34·35(적합성, 템플릿 언어, `hbs_adapter`, `hbs_driver_std`, `demo` 2부), 계약 36과 3단계 뷰, `hbs_debug`, `hbs_text` 줄 비교, arch-3.
- 설계와 ADR이 정하지 않은 것은 **[OD-engine-n]**이다. 7절이 선택지, 영향, 권고를 적는다. 본문은 권고를 가정한다. 설계 16장 3.9절의 열린 결정은 "16장 #n", 다른 부분의 것은 [OD-proto-n]으로 가리킨다. 다른 부분에 바라는 것은 R-n이다(6절).
- "(추론)"은 문서에 없는 이 계획의 읽기다. 계약 꾸러미와 물결 꾸러미의 이름은 모두 가칭이다.

## 0. 근거와 읽은 것

### 0.1 읽은 것

- 설계: 16장 3절 전체, 12장(일하는 방식, 1~3단계, 안전 관문), 3장, 4장, 7장, 8장, 11장, 15장 O2·O3·O5.
- ADR 0026, 0030. 등록부 `docs\architecture\interfaces.md` 1~3절, 4.10절, 5절. `quality-rules.md` 전체(ST, FB, TS, WU, HB, FX, AR). `dependencies.md` 전체. `docs\process\lead.md` 3~5절, 11절. `tools\README.md`의 "Adding a crate"와 훑기 절. `tools\policy\layers.json`. `docs\spec\requirements.md` 4장(ACC-3.x). `docs\spec\ux.md` 3절.
- 계약 문서: `hbs_rpc.md`(공개 표면, 두 종료 정책, 계약 20과 29a 절), `hbs_engine.md`(1~5절, 10절, 15절, 16.10~16.12, 16.17, 16.18, 16.20, 16.34), `hbs_sim.md`(9~12절, 23~25절, 27절, H44), `hbs_testkit.md`(2, 6~9절), `hbs_bench.md`(9, 16, 19~24, 26절), `hbs_catalog.md`(10절, 16.2, 16.3, 23.3, 23.4), `hbs_files.md`(19, 22, 29, 30절), `hbs_wire.md`(3, 12, 14.1절), `hbs_cli.md`(9, 12~15절, 20.16, 21.3~21.5), `hbs_record.md` 10절, `hbs_run_store.md` 11절.
- 조율: `S2-END\inventory.md` 4~6절, `S2-C\plan.md`(0절 C-1~C-7과 W-1~W-7, 7절), `S2-C\part-proto.md`(꼴), `S2-CG\plan.md`(머리, 0절), `S2-C\decisions.md` 1~5, 39, 40, 47, 48, 55~57절, `S2-R\decisions.md`(arch-4, 5, 7, 계약의 문제 5~11, 15, 23)와 `S2-R\review.md`의 arch-4·5·7. 같은 폴더의 `part-proto.md`(접점을 맞추려고 읽었다).

### 0.2 main에서 확인한 사실

이 계획의 선택이 기대는 사실이다. Step 0이 계약 꾸러미의 base에서 다시 확인한다.

| # | 사실 | 자리 |
|---|---|---|
| F-1 | `hbs_rpc::Termination`은 `Cooperative`, `OwnedTree` 둘이고 `#[non_exhaustive]`가 아니다. 이 크레이트 밖에서는 짓기만 하고 가르지 않는다(`hbs_cli\src\link.rs`, `hbs_simhost\tests\support`). 갈래 하나를 더해도 하류가 깨지지 않는다 | `crates\hbs_rpc\src\process.rs` |
| F-2 | `hbs_testkit`의 감독 Job은 `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`만 켠다. breakaway를 허용하지 않는다. 그래서 시험 안에서 띄운 자식은 무엇이든 그 Job을 벗어나지 못한다 | `crates\hbs_testkit\src\job.rs` |
| F-3 | 받는 큐: `EVENT_CAPACITY` = 16, 손실 허용 여유 `LOSSY_HEADROOM` = 8(손실 허용 항목은 빈 칸이 8 이상일 때만), stderr는 큐 길이가 15 미만일 때만 든다. 그래서 손실 허용 항목만 9개, stderr 조각은 15개까지 큐를 채울 수 있고 `STREAM_BUDGET` 8의 `Normal` 메시지와 합하면 16을 넘는다(B8이 서지 않는 까닭) | `crates\hbs_rpc\src\queue.rs`, `hbs_cli.md` 21.4절 |
| F-4 | std `debugger`의 안전 위치 `halt`, `disconnect`의 동작은 효과 등급 `stimulate`(고정)다. safety-1의 문장("안전 동사가 `de_energize`이거나 선언된 안전 쪽 부류")을 그대로 세우면 std가 걸린다 | `packs\std\types\debugger.type.toml`, 설계 3장 표 |
| F-5 | `supply@1`의 `clear_trip`(그룹 `protection`, `energize`, 쌍 `output`)에 `requires_fresh`가 없다. `on`에는 `["setpoint"]`가 있다 | `packs\std\types\supply.type.toml` |
| F-6 | `debugger`의 `write8`~`write64`는 매개변수 `addr`(타입 `address`)와 `value`(`int`)뿐이고 쓰기 너비의 선언이 없다. `power_on`(그룹 `target_power`)은 어느 쌍에도 없다 | 같은 파일 |
| F-7 | 2단계 기준 기록의 머리는 `packs`에 std의 `state: product_unverified`, 프로젝트 팩의 `not_enabled`, 그리고 `{"place":"user","state":"not_read"}`를 싣는다. 머리는 `registry`, `input_digest`와 타입 파일마다의 `in` 다이제스트도 싣는다. 그래서 std 팩의 바이트를 바꾸거나, std를 확인하거나, 사용자 자리를 읽는 변경은 2단계 기준 기록과 대화록의 바이트를 바꾼다 | `fixtures\s2\runs\s1_boot.run.jsonl` 등 |
| F-8 | `layers.json`: `hbs_machine_store` = `@pure_data`, `hbs_wire`, `hbs_files`(`hbs_rpc` 없음). `hbs_link` = `@pure`, `hbs_rpc`, `hbs_wire`(`hbs_files`, `hbs_run_store`, `hbs_machine_store` 없음). `hbs_workspace` = `@pure_data`, `hbs_wire`, `hbs_files`(`hbs_machine_store` 없음). `hbs_simhost`는 `hbs_adapter`에 의존할 수 있다. `hbs_testkit`는 `hbs_wire`에 닿지 못한다(reach). `hbs_transport`만 `std::net`, 장비 API, FFI를 쓴다(`hbs_testkit`은 루프백 예외) | `tools\policy\layers.json` |
| F-9 | `hbs_schema::Source`는 `Simulated`, `Bench` 둘이고 `ClockName`은 `engine`, `adapter`, `device`, `virtual` 넷이다(동결된 철자) | `crates\hbs_schema\src\label.rs` |
| F-10 | DUT 프로필은 `pause_limit`, `idle_limit`(시간, 0보다 큼)와 `safe_order`, `allow_unguarded`를 이미 복호한다. 안전 지문은 그 넷과 신원 메모 줄(`identity <장비> state=… reported=…`)을 이미 싣는다 | `hbs_bench.md` 16.1, 22절 |
| F-11 | `hbs_bench::intersect`는 `max_from`을 주지만, 최소를 정격이 정해도 `min_origin`은 묶음의 것이다(I10의 자리) | `hbs_bench.md` 21절 |
| F-12 | `hbs_files::app_places(executable)`가 로밍·로컬 `hbstudio\` 폴더를 known-folder 호출로 준다. 사용자 팩 자리는 주지 않는다. `load_registry`의 `states`는 `(TypeName, PackState)`이고 `PackState::Product`는 2단계에 생기지 않는다 | `hbs_files.md` 29~30절, `hbs_catalog.md` 23.3절 |

### 0.3 관례

**그대로 둔다.** S1-C의 C-1~C-7(골격 본문과 `NotInThisStage`, fixture 규칙, 데이터 박기, 평범한 데이터 먼저, 이름 한계, `NotSupportedYet` 표지). S2-C의 W-1(넓힘은 main을 녹색으로 둔다), W-2(박아 둔 답은 구현 꾸러미까지 남고, 새 입력과 새 함수는 `NotInThisStage`), W-3(모양 바뀜은 이름으로 적고 그 행이 하류를 맞춘다), W-5(물러난 기준은 고치지 않고 옆에 새 기준을 쓴다. 예외는 X-5), W-6(손 기준은 크레이트를 넘는 것만), W-7(TOML 키와 전송 필드 훑기). 부분 "proto"의 P-1~P-6을 받아들인다(특히 P-1: 관문 전의 명령줄 거부).

**이 부분이 더한다.**

- **X-1 관문 전에 꺼진 것.** S3-ON 전의 어떤 제품 실행 파일도 `RunTarget::Bench`를 짓지 못하고(갈래가 없다), 벤치 파일에서 접속점 세션을 짓지 않고, 사람이 준 주소로 실제 통신을 열지 않는다. 계약 문서는 S3-ON이 더할 것을 "S3-ON이 더한다"로 적고 골격 갈래를 두지 않는다(골격 갈래는 켜는 스위치다, HB-22). 관문 시험이 벤치 모양의 기계를 모는 길은 시험에서만 짓는 연습 세션이다([OD-engine-1]). 이것을 보는 gate 검사는 없다: 별도 검토와 주도 세션이 본다.
- **X-2 결함 장치는 글만 보고 쓴다**(TS-19). 결함 상대와 쌍둥이의 결함 모드는 계약 행이 글과 철자로만 정하고, 구현은 엔진(S3-N2)과 호스팅(S3-N4l)을 쓴 에이전트와 다른 에이전트가 한다(S3-F1). 결함 상대는 원문 줄로 답하고 시험 대상의 코덱이나 파서로 답을 짓지 않는다(TS-7, FX-3, 설계 11장 규칙 5).
- **X-3 PC 단위 저장의 자리.** 시험은 이 PC의 `%LOCALAPPDATA%\hbstudio\station\`에 쓰지 않는다. 저장의 뿌리는 값으로 받고, 제품이 그 값을 짓는 곳은 하나다([OD-engine-8]).
- **X-4 연습 세션의 라벨.** 연습 세션의 모든 값과 기록의 원천은 `simulated`이고, 드라이버 능력의 검증 수준은 많아야 `자기 시뮬레이션과 일치`다(ADR 0030 결정 4, 정직성 규칙 5·8).
- **X-5 기준 재발행은 한 번.** 3단계가 2단계 기준 기록과 대화록의 바이트를 바꾸는 까닭은 셋이다(F-7): std 팩 개정, std 팩 확인(`product`), 사용자 자리를 읽음. 이 셋을 한 계약 변경 꾸러미(S3-CS)에 모아, 2단계 기준을 제자리에서 한 번 다시 낸다. 판 줄은 오르지 않는다(등록부 5절의 자라는 규칙: 내용만 바뀐다) [OD-engine-19].
- **X-6 규칙 하나, 부르는 곳 둘.** 같은 안전 규칙을 정적으로(복호기, 계획, 사전 점검)도 보고 실행 때(가드)도 보면, 규칙은 아래 크레이트의 함수 하나이고 두 곳이 그것을 부른다(S2-RF-N의 `hbs_plan::identity_check` 전례, AGENTS 10절).
- **X-7 시간.** 기한, 사다리, 유휴와 일시 정지 한계, 워치독 kick의 차례는 순수 엔진에서 주입한 시계로 시험한다(TS-13). IO 크레이트의 실제 시간은 그 순간을 엔진에 입력으로 알리는 데만 쓴다. 프로세스 시험은 사건으로 촉발하고, 멈춤 하나마다 넉넉한 기한의 연기 시험 하나만 둔다(TS-14).
- **X-8 별도 검토.** 이 부분의 계약 행과 물결 꾸러미는 S3-CX를 빼면 모두 ADR 0026 결정 1의 목록(`hbs_rpc`, `hbs_engine`, `hbs_transport`, `hbs_machine_store`, `hbs_simhost`, 안전 관문의 시험)에 닿는다. S3-CX도 `hbs_cli`에 닿으므로 별도 검토가 붙는다(16장 3.4).

## 1. 계약마다

### 1.1 계약 31: `SafeOnEof`와 장비 연결의 넓힘 (`hbs_rpc`, 계약 10·20을 넓힌다)

- **번호, 크레이트, 문서.** 31(등록부 3.4). `hbs_rpc`. `hbs_rpc.md`의 새 절 "SafeOnEof (계약 31)". 부분 "proto"의 33a(kick 칸)도 이 절이 함께 쓴다([OD-proto-10] (a), 6절 R-1).
- **공개 표면의 요지**(이름은 계약 작성자가 정한다).

```rust
pub enum Termination { Cooperative, OwnedTree, SafeOnEof }                     // 31
pub struct DevicePolicy { pub classify: fn(&Message) -> Intake, pub reserve: usize }  // 31: reserve(B8)
#[non_exhaustive] pub enum Lane { Urgent, Kick, Flow, Normal }                  // 33a: Kick(보내는 차례: safe, kick, cancel과 credit, invoke)
pub const KICK_SEND_SLOTS: usize;                                               // 33a
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct ProcessStamp { pub pid: u32, pub created: u64 }  // 31
impl Connection { pub fn stamp(&self) -> Option<ProcessStamp>; }                // 31: 띄운 자식의 것
pub fn own_stamp() -> Result<ProcessStamp, Error>;                              // 31: 이 프로세스의 것
pub enum Recorded { Ended, NotThatProcess, Gone }                               // 31
pub fn end_recorded(stamp: ProcessStamp) -> Result<Recorded, Error>;            // 31 [OD-engine-7]
pub struct Containment { pub in_job: Option<bool>, pub kill_on_close: Option<bool>, pub breakaway: Option<bool> }  // 31: None = 확인할 수 없음
pub fn containment() -> Containment;                                            // 31: 엔진의 job 확인
// ErrorKind에 단계 표지 NotInThisStage를 다시 들인다(29a의 전례). S3-N1이 지운다.
```

- **문서가 적을 것.**
  1. 두 종료 정책 표에 `SafeOnEof` 열을 더한다. 실행: 정지 상태로 짓고 이 연결 전용 Job(kill-on-close 없음)에 넣은 뒤 재개한다. `close_stdin`: 같다. `terminate`: 그 Job의 구성원을 고정해 끝내고 기다린다(`OwnedTree`의 정리 길과 같다). 연결을 놓음과 앱의 정상·비정상 종료: stdin 소유를 놓을 뿐이고 아무것도 끝내지 않는다(자식은 EOF를 본다). 자식이 스스로 끝났을 때 남은 Job 구성원을 어떻게 하는지는 [OD-engine-4]의 둘째 물음이다.
  2. 감싼 Job과 breakaway: 이 프로세스가 kill-on-close Job 안에 있으면, 그 Job이 breakaway를 허용할 때만 자식을 벗어나게 띄운다. 허용하지 않으면 자식은 그 Job 안에 남고 그 Job과 함께 끝날 수 있다. 무엇이 일어났는지는 `containment()`가 말하고, 엔진이 무장 기록에 적는다(설계 7장 프로세스 모델) [OD-engine-4]. 시험 안에서는 F-2 때문에 언제나 "벗어나지 못함"이다.
  3. HB-1: `SafeOnEof`의 `terminate`를 부르는 것은 엔진의 안전 사다리뿐이다. 이 크레이트는 누가 부르는지 모른다. 호스팅 문서(`hbs_link.md`)와 검토가 그 한 자리를 본다(R-4).
  4. 프로세스 신원(`ProcessStamp`): PID와 OS가 준 생성 시각. `end_recorded`는 그 PID의 프로세스가 지금 같은 생성 시각일 때만 끝낸다. 다르면 `NotThatProcess`이고 건드리지 않는다. 없으면 `Gone`. 이름으로 찾지 않고 창을 읽지 않는다. 이것이 통전 기록부의 "자기가 남긴 고아 어댑터를 끝낸다"의 프로세스 몫이다(설계 7장 장비 소유).
  5. B8의 `hbs_rpc` 몫: 장비 연결(`connect_device`, `serve_stdio`)의 받는 큐에서 `reserve` 칸은 `Normal`로 분류한 메시지만 쓴다. 손실 허용 항목, 형식 위반 줄의 사건, stderr 조각은 그 칸을 쓰지 않는다. 그래서 호출자가 날아올 수 있는 `Normal` 메시지 수(credit 예산)보다 작지 않은 `reserve`를 주면, credit을 지키는 상대의 원격 측정은 손실 허용 입력과 stderr가 무엇을 하든 그 연결을 끝내지 못한다. `reserve`가 `EVENT_CAPACITY`보다 작아야 한다는 거절 규칙과 0의 뜻(지금 규칙 그대로)도 적는다 [OD-engine-6].
  6. 보내는 쪽의 거절 두 갈래는 이미 따로다: 끝난 전송은 `Closed`, 그 칸이 참은 `QueueFull`. 이 절은 그것을 다시 적고 호출자가 둘을 가르는 의무를 적는다(I13의 `hbs_rpc` 몫. 무엇을 할지는 32a의 L-규칙).
  7. kick 칸(33a): `Urgent`와 `Flow` 사이의 칸, 송신 칸 수(공개 상수), 칸이 차면 보내기 전 거절, 긴급 칸을 쓰지 않음. kick은 알림뿐이다.
  8. 호출자가 가정하면 안 되는 것: `SafeOnEof`의 자식이 부모의 죽음 뒤에 언제나 산다(감싼 Job). EOF를 본 자식이 끝난다. `terminate`가 정해진 시간 안에 끝난다. breakaway가 언제나 된다. `reserve`가 credit을 넘는 상대를 알아본다(넘은 `Normal` 메시지는 큐를 채워 연결을 끝낼 뿐이다).
- **"이 단계에 없음" 자리.** `SafeOnEof`로 띄우기, `containment`, `own_stamp`, `stamp`, `end_recorded`, `reserve > 0`인 장비 연결, `Lane::Kick`으로 보내기는 `ErrorKind::NotInThisStage`다. `reserve` = 0은 지금 규칙 그대로다(W-1). S3-N1이 모두 채우고 표지를 지운다.
- **하류에서 맞출 곳(W-3).** `DevicePolicy`의 리터럴: `hbs_cli\src`와 `hbs_simhost\src`, 그 시험. 값은 `reserve: 0`(지금 뜻). 정확한 목록은 Step 0.
- **손 기준과 fixture.** 없다. 프로세스 시험은 이 크레이트 안에서 닫힌다(W-6).

### 1.2 계약 32a: 엔진의 3단계 표면 (`hbs_engine`, 계약 21·29d를 넓힌다)

- **번호, 크레이트, 문서.** 32의 단위 32a(등록부 3.4의 계약 32를 32a·32c로 나누어 적기를 권한다, [OD-engine-2]). `hbs_engine`. `hbs_engine.md`의 새 17~번 절.
- **이 단위가 하는 일.** 엔진은 여전히 IO 없는 상태 기계이고 `handle(input) -> effects` 구동은 바꾸지 않는다(`hbs_engine.md` 10절). 입력과 효과를 넓혀 벤치 세션의 무장, 토큰, 허가, 유휴·일시 정지 한계, 안전 계획의 시작 지연과 유예, 병렬 안전화, 접속점마다의 사다리, 제어 입력, 무효화 사건, kick, 건강 점검, 통전 기록부의 순간, 기록을 쓸 수 없음, 그리고 관문 항목의 엔진 몫을 싣는다. 이 단위는 "장비 포트"의 엔진 쪽 뜻이다. 그것을 프로세스 위에서 하는 것은 `hbs_link`(부분 "proto")다.

#### 1.2.1 대상과 세션의 모양 [OD-engine-1]

| 모양 | 짓는 곳 | 접속점 | 무장 | 원천 | 언제 |
|---|---|---|---|---|---|
| 시뮬레이터 세션 | `hbs.exe run --simulated`, 엔진 모드의 시뮬레이션 실행 | `hbs-sim.exe` 하나 | 없음(2단계 동작 그대로. 기록 머리가 "해당 없음"을 말한다, R-6) | `simulated` | 지금부터 |
| 연습 세션(가칭) | 시험 코드만(`hbs_engine` 프로세스 없는 시험, `hbs_link`·`hbs_cli`의 관문 시험) | 1~16, 결함 상대와 쌍둥이 | 있다(벤치와 같은 규칙) | `simulated` | 계약 32a부터 |
| 벤치 세션 | `hbs run --bench --arm`, 엔진 모드의 벤치 연결 | 1~16, 실제 드라이버 | 있다 | `bench` | S3-ON이 `RunTarget::Bench`와 함께 더한다 |

- 엔진은 대상(`RunTarget`)과 세션의 모양을 따로 받는다(추론: 관문의 G5~G7은 벤치 모양의 기계를 `RunTarget::Bench` 없이 보아야 한다). `RunTarget`은 S3-ON까지 `Simulated` 하나다(X-1).
- 시뮬레이터 세션의 모든 입력과 효과는 2단계와 같고, 2단계 기준 기록은 그대로 선다(W-1). 바뀌는 것은 X-5의 재발행뿐이다.

#### 1.2.2 넓힐 입력과 효과 (요지)

| 무리 | 입력(호스트 → 엔진) | 효과(엔진 → 호스트) | 근거 |
|---|---|---|---|
| 세션 | 세션의 시작: 접속점마다 연 장비, 끝점, 채널, 정격, 그룹, 장비 신원 상태, 능력별 검증 수준, 되읽기 가능 여부, job 확인 값 | 없음(기록 줄) | 설계 7장 무장, 4장 열기, HB-27 |
| 무장 | 무장 요청(사람이 했다는 사실, 허가가 있으면 그 값, 지문 다이제스트, 지금 UTC), 장비별 승인("설정값을 확인할 수 없음"), 해제 | 보호 넣기와 되읽기 호출(가드를 지난 `CheckedCall`, 원인 `arming`), 건강 점검 요청, 무장됨·거부·풀림의 기록 줄 | 설계 7장 무장, O2 (a), O3 (a), HB-14 |
| 제어 | 정지, 안전 상태로(두 번째 정지 포함), 일시 정지, 다시 감, 유지("정지 유지", "무장 유지"), 제어를 잃음(EOF, 심장박동 끊김, 출력 칸 넘침), 콘솔 사건(정지, 시간 안에 안전 순서만), 절전 알림, 기록을 쓸 수 없음 | 취소 알림(걸린 호출의 번호), 기록 줄 | 설계 7장 종료 경로, 8장, HB-24 |
| 시간 | 깨움(`now`) | 깨울 시각(유휴·일시 정지 한계, 사다리의 T1·T2, kick 주기) | X-7, TS-13 |
| 포트 | 접속점마다: 멈춤, 잃음, 다시 띄움의 결과, USB 다시 잡힘 | 접속점마다: 어댑터 종료, safe-only로 다시 띄우기, 안전 계획 저장, `device.safe` | 설계 7장 사다리 |
| 장비 | 무효화 사건(재연결, 원격/로컬 전환, 트립), kick의 거절 | kick(접속점의 장비마다), 건강 점검 | 설계 7장 가드, 4장 큐 |
| 통전 | 기록부 씀·쓰지 못함 | 전원을 넣기 전의 의도, 가장 좋은 수준에서 지움 | 설계 7장 장비 소유, HB-24 [OD-engine-29] |

- 정확한 갈래와 이름은 계약 작성자가 정한다. 이 표의 줄마다 입력과 효과의 짝(4.1절의 표처럼)이 문서에 있어야 한다.
- "걸린 교환은 언제나 하나"(4.1절)는 이렇게 넓힌다: 실행 중에는 그대로 하나다. 안전화와 사다리 동안은 접속점마다 걸린 교환이 하나까지다. 취소, kick, 통전 기록부의 효과는 끝 효과가 아니다 [OD-engine-21].

#### 1.2.3 문서가 적을 것

1. **세션과 대상.** 1.2.1절의 표와 X-1. 연습 세션은 제품이 짓지 않는다는 것.
2. **무장 상태 기계.** 설계 7장의 상태(연결 안 됨 → 연결됨 → 무장됨 → 실행 중/일시 정지 → 안전화 중 → 안전(확인됨)/안전 지령됨(확인 불가)/안전 미확인)마다 허용되는 효과 등급. 연결됨에서는 `observe`와 `de_energize`만. 무장은 벤치 세션에 한 번(O2 (a)). Stop으로 멈춘 테스트는 끝 상태가 확인되면 무장을 지킨다. 상태 낱말은 `ux.md` 3절의 "벤치" 축 그대로다.
3. **제품이 정의하지 않은 동작은 `energize` 이상**(HB-13). 무엇이 "제품이 정의한" 것인지 [OD-engine-22].
4. **무장 절차.** 접속점마다 건강 점검(묶음 C, 뜻은 여기, 철자는 [OD-proto-11]), 장비 신원 상태(불일치는 무장을 막는다, TYP-9), 그룹이 있는 곳에 OVP·OCP·계측기 워치독을 넣고 받아들인 값을 되읽는다. 설계 7장의 문장은 "받아들인 값이 한계의 최대 이하이고 정격 이상이면 통과"다. "정격 이상"이 무엇의 하한인지는 설계가 더 말하지 않는다: 계약 작성자가 그 문장을 그대로 옮기고, 읽기가 둘로 갈리면 지어내지 않고 주도 세션에 묻는다(정직성 규칙 1). 일부만 들어가면 원래대로 돌리거나 조이고 무장을 거부한다(G6). 되읽지 못하는 드라이버는 "설정값을 확인할 수 없음"이고 장비별 승인 입력이 있어야 한다. 현재 해시로 안전·EOF 벡터를 통과하지 못한 드라이버의 역할은 `observe`만이고 사람이 장비별로 풀 수 있다(HB-27, 그 결과가 오는 길은 [OD-proto-33]). 저장되지 않은 안전 계획 [OD-engine-23]. job 확인 값은 무장 기록에 그대로 싣는다.
5. **토큰.** 엔진 메모리에만 있고 어떤 효과에도 실리지 않는다. 묶이는 것: 안전 지문의 다이제스트(호스트가 `hbs_bench::safety_fingerprint_text`를 `hbs_files::digest`로 잰 값)와 장비 신원. 풀리는 때: 지문이 바뀜, 안전 상태로, 연결 끊김, 어댑터 재시작, 유휴 한계 만료, 절전. 변수나 배너를 고쳐도 풀리지 않는다(지문에 들지 않는다, F-10). 풀릴 때마다 이유와 함께 기록 줄 하나(철자는 3단계 기록 몫, R-6).
6. **허가(O3 (a)).** 허가의 값을 받아 엔진이 본다: 묶임([OD-engine-10]), 만료(호스트가 준 UTC와 견준다), 전원을 대는 모든 역할의 계측기 워치독 그룹, 없으면 허가가 지닌 명시 플래그(기록에 남는다), 개발 중 팩은 허가로 쓸 수 없음. 허가가 맞지 않으면 무장 거부와 이유.
7. **유휴·일시 정지 한계.** 엔진 상수(`IDLE_LIMIT`, `PAUSE_LIMIT`, 이유를 주석에, ST-3)와 프로필의 값 가운데 작은 것(프로필은 줄이기만). 카운트다운의 끝은 안전 순서와 무장 풀림. "유지"는 다시 세고 기록한다.
8. **일시 정지.** 명령 사이에서 걸린다. 정지에 걸친 창은 판정 불가(창 안에서 일시 정지). 정지 중의 스트림 자료는 기록하되 증거가 아니다. `watch`는 계속 돈다(설계 8장). 카운트다운 화면은 5단계다.
9. **사전 조건과 무효화.** 역할마다 신선함의 기억: `requires_fresh`의 읽기를 마지막 무효화 사건 뒤에 했는지. 무효화 사건: 연결, 재무장, 원격/로컬 전환, 트립, 어댑터 재시작, 그 장비에 대한 unguarded·벤더 동작(설계 7장). 엔진이 스스로 아는 것(재무장, 재시작, 자기가 보낸 unguarded·벤더 동작)과 호스트가 알리는 것(재연결, 전환, 트립 사건)을 가른다. 시뮬레이터 세션은 2단계처럼 언제나 읽는다.
10. **가드의 벤치 재검토(I5).** 1.2.4절의 표.
11. **안전 계획.** 채널마다 목표, 시작 지연, 유예. 장치 사이의 안전 순서를 시작 지연으로 싣는다(OD-33의 남은 몫) [OD-engine-20]. 보유가 바뀔 때마다 판을 올려 다시 저장한다(설계 4장 수명주기 6). 안전 동작이 아닌 동작이 켠 것의 항목(I1, [OD-engine-14]).
12. **안전 순서와 병렬.** `safe_order`, 없으면 energize 역순(16.12절 그대로). 접속점이 다르면 병렬. 전원을 끊는 역할이 먼저(설계 7장 "어댑터가 멈추거나 죽음"). 장비 하나의 실패가 나머지를 막지 않는다. 레일 단위 판단: 레일을 대는 전원이 꺼진 것이 확인되면 그 레일은 확인됨(설계 7장).
13. **사다리.** 접속점마다 고정: 취소, T1, 어댑터 종료, safe-only 재시작, `device.safe`, T2, 상태 알 수 없음. 안전 순서 도중의 결함도 같은 사다리다(G5). 최악의 시간을 무장할 때 장비별로 계산해 기록한다. T1과 T2의 출처 [OD-engine-20].
14. **접속점과 포트 잃음.** 시뮬레이터 세션은 5.8절 그대로. 연습·벤치 세션은 접속점 하나를 잃으면 그 접속점만 사다리를 타고 나머지는 병렬로 안전화한다.
15. **제어 입력.** 정지: 지금 동작이 끝나거나 기한에 닿은 뒤 정리, 요청됨과 끝남이 다르다. 안전 상태로와 두 번째 정지: 지금 호출을 취소하고(중단 불가 동작은 유예까지) 정리를 건너뛰고 안전 순서를 건너뛰지 않으며 무장이 풀린다. 제어를 잃음: 중단, 안전 순서, 기록 꼬리, 끝. 1.2.5절의 표.
16. **기록을 쓸 수 없음**(HB-24, Q7). 그 입력 뒤에는 정리를 건너뛰고 안전 순서로 가며 기록 줄을 더 내지 않는다(호스트가 쓰지 못하므로). 종료 코드 4는 호스트의 일이다 [OD-engine-37].
17. **통전 기록부의 순간**(HB-24 둘째 문장). 연습·벤치 세션에서 (역할, 채널)마다 첫 energize 등급 호출 앞에 의도 효과 하나, 호스트가 "썼다"를 답한 뒤에만 그 호출이 나간다. "쓰지 못함"이면 그 호출은 나가지 않고 안전 순서다. 확인됨(확인하지 못하는 장비는 지령됨)에서 지움 효과 [OD-engine-29].
18. **시계**(I6). 벤치·연습 세션의 엔진 시계 이름과, E3·B16 (a)가 다른 대상에서 서는 조건 [OD-engine-25]. 그 전까지의 규칙("다른 대상에서는 E3의 `e`가 언제나 장벽의 끝이고 어댑터의 워터마크를 세지 않는다", 16.4절)은 그대로이고 연습 세션에도 선다.
19. **`Stream::at`(벤치).** 호스트가 받은 순간(엔진 시계)이다. 항목의 시각은 기록하고 판정에는 18의 규칙으로만 쓴다(설계 7장 "시각을 주지 않는 어댑터의 사건은 도착 시각으로 적고 이른 쪽 경계를 알 수 없음으로").
20. **레벨 스트림**(묶음 B 한계 1) [OD-engine-26]. **`sim.advance`의 아는 거절**(16장 #27) [OD-engine-27]. **teardown 전체의 기한**(OD-59) [OD-engine-24].
21. **kick**: 엔진이 낸다. 호스트의 독립 타이머가 내지 않는다 [OD-engine-28].
22. **인자를 단 `start`**는 `Engine::new`가 거부한다(묶음 B 한계 7, 결정 57절의 3). 사용자 팩 자리를 읽기 전이어야 하므로 그 한 줄은 사용자 자리를 여는 S3-CS가 같은 꾸러미의 앞 행에서 넣는다(3.3절).
23. **안전 동작의 규칙**(I3): 역할에서 안전 동작의 효과가 `de_energize`가 아니거나 매개변수를 받는 타입은 `Engine::new`가 거부한다. 규칙은 `hbs_catalog`의 함수 하나이고 복호기와 엔진이 부른다(X-6) [OD-engine-13]. 2단계의 `Unsupported { cause: SafeVerbParams }`는 이 규칙이 대신한다. 파생 읽기의 `Unsupported { cause: DerivedReading }`는 [OD-engine-39].
24. **OD-64의 말 맞추기**(I12). 엔진의 끝 안전화 규칙(16.12절: 보내는 것이 없는 역할은 안전 요청도 끝 상태 줄도 없다)이 사다리와 호스트의 비상 길에도 선다. 호스트 쪽 문장은 R-4 [OD-engine-30].
25. **호스트가 지킬 것**(R-4로 `hbs_link.md`가 싣는다): credit 거절의 두 갈래(I13) [OD-engine-31], `reserve`의 값(B8), 사다리의 프로세스 몫, 어댑터를 끝내는 자리는 사다리뿐(HB-1), 접속점 상한 16.
26. **보장과 가정하면 안 되는 것**(더함): 토큰이 효과로 새지 않는다. 연습 세션의 원천은 `simulated`다. 가정 금지: 받은 정격이 실제 장비의 정격이다. 건강 점검이 좋다고 장비가 안전하다. 안전 지령의 답이 도달이다(HB-17). 사다리가 장비를 안전하게 만든다(확인 읽기가 말한다).

#### 1.2.4 가드의 벤치 재검토 (I5)

`hbs_engine.md` 6절과 16.11절의 점검을 벤치 자료로 다시 적는다. 이 표가 I5의 "계약 검토"이고 별도 검토가 이것을 본다.

| 점검 | 시뮬레이션의 자료(2단계) | 벤치·연습 세션의 자료 | 이 계약이 더하거나 바꾸는 규칙 |
|---|---|---|---|
| 효과 등급과 대상 | 타입의 선언, 무장 없음 | 같은 선언과 무장 상태(1.2.3의 2·3) | 무장 상태별 허용. 제품이 정의하지 않은 동작은 `energize` 이상 |
| 그룹 | 쌍둥이가 알린 그룹 | 어댑터가 열기 답에 알린 그룹 | 알린 그룹이 매니페스트의 그 드라이버 `groups`에 없으면 알리지 않은 것으로 친다(호스트가 아는 것만, HB-25) (추론) |
| 묶음과 한계 | 프로필의 묶음 | 같다 | 그대로 |
| 정격 | 쌍둥이의 선언(`twin.rating`) | 어댑터가 알린 정격 | 정격 하한의 출처(`min_from`)와 정격 하한 아래의 거부(I10, [OD-engine-17]). 레일 `min` 아래는 허용하고 "정격 하한 미만"을 붙인다(설계 7장) |
| 영역 | 프로필의 `flash_regions`, 이미지의 구간 | 같다 | 쓰기 너비(I9, [OD-engine-15]). 이미지 형식의 규칙(I8, [OD-engine-16]) |
| 보드 신원(`[identify]`) | 첫 `destructive` 앞의 읽기 | 같다 | 그대로(16.11절 7, 16.34절) |
| 장비 신원 | 없음(`identity`를 쓰지 않는다) | 열기 답의 신원과 벤치의 `expect` | 상태 넷(일치/선언 없음/확인할 수 없음/불일치). 불일치는 무장을 막는다. 규칙은 `hbs_bench`의 순수 함수(S3-CS) |
| 허용 목록 | `allow_unguarded` | 같다 | 벤더 동작의 선언 자리(OD-44 (c))는 계약 34·35의 것(R-7) |
| 사전 조건 | 언제나 읽음 | 신선함의 기억과 무효화(1.2.3의 9) | `clear_trip`도 `setpoint`를 요구(I11, S3-CS) |
| 선언된 값 | 16.11절 4 | 같다 | 그대로 |

#### 1.2.5 종료 경로 (설계 7장 표, 16장 3.6절)

| 계기 | 엔진이 받는 것 | 엔진의 동작 | 관문 | 시험 수단 |
|---|---|---|---|---|
| 정상 종료 | 마지막 노드의 답 | 정리, 범위 해제, 끝 상태표, 무장 유지 | | 프로세스 없음(S3-N2) |
| Stop | 정지 | 1.2.3의 15 | | 프로세스 없음, 제어 대화록(proto) |
| 안전 상태로, 두 번째 Stop | 안전 상태로 | 1.2.3의 15 | | 프로세스 없음 |
| 오류, `watch` 위반 | 지금 그대로 | 정리 | | 2단계 시험 |
| 어댑터 멈춤·죽음 | 접속점 멈춤·잃음 | 그 접속점의 사다리, 나머지 병렬 | G5 | 프로세스 없음 + 결함 상대(S3-GATE) |
| USB 다시 잡힘 | 장비 다시 잡힘 | 그 장비의 채널 "알 수 없음", 단계 오류, 안전 순서 | | 프로세스 없음(입력 주입). 실제 계기는 확인할 수 없음 [OD-engine-36] |
| 제어 쪽 EOF | 제어를 잃음(EOF) | 중단, 안전 순서, 꼬리, 끝 | G1, G3 | 프로세스 없음 + 엔진 모드(proto) |
| 제어 쪽 무응답 | 제어를 잃음(심장박동) | 같다 | G3 | 같다 |
| 유휴·일시 정지 한계 | 깨움 | 안전 순서, 무장 풀림 | | 주입한 시계(TS-13) |
| `Ctrl+C`, `Ctrl+Break`, 콘솔 닫기, 로그오프, 시스템 종료 | 콘솔 사건 | 정지, 또는 시간 안에 안전 순서만 | | 호스트 함수에 주입([OD-proto-27]). 실제 계기는 확인할 수 없음 |
| 절전 | 절전 알림 | 안전 순서, 무장 풀림. 무장 중 절전 막기는 호스트 | | 같다 |
| 엔진 충돌 | 없음(엔진이 없다) | 어댑터가 EOF로 저장된 계획을 실행 | G4 | 계약 31의 `SafeOnEof` 시험 + 어댑터·시뮬레이터의 EOF 시험 [OD-engine-33] |
| 트리 강제 종료 | 없음 | 소프트웨어는 못 한다. 통전 기록부가 다음 시작에 알린다 | G7 | PC 단위 저장의 시험(S3-N3) |
| 호스트 멈춤, 정전 | 없음 | 워치독과 OVP/OCP만 | | 확인할 수 없음 |
| 기록을 쓸 수 없음 | 기록을 쓸 수 없음 | 1.2.3의 16 | Q7 | 프로세스 없음 + 호스트 시험 [OD-engine-37] |

#### 1.2.6 골격, 손 기준, 사례 표

- **"이 단계에 없음" 자리.** 새 입력 갈래는 `handle`이 `EngineError::NotInThisStage`로 답한다. 연습 세션의 모양을 받은 `Engine::new`도 그렇다. 시뮬레이터 세션의 입력과 답은 그대로다(W-2 (b), W-1). S3-N2가 표지를 없앤다.
- **하류에서 맞출 곳(W-3).** `RunConfig`의 리터럴(`hbs_cli\src`, `hbs_engine\tests`): 세션 값은 "시뮬레이터 세션". 목록은 Step 0.
- **손 기준.** 크레이트를 넘는 것만(ADR 0026 결정 3): 없다. 엔진의 프로세스 없는 사례는 S3-N2가 이 문서의 사례 표로 쓴다. 문서는 사례의 갈래와 기대를 말로 적는다(2단계 16.15절의 꼴): 무장 전이마다, 토큰이 풀리는 이유마다, 허가의 거부마다, 보호가 일부만 들어감, 유휴·일시 정지 만료, 사다리의 걸음마다(그 걸음의 결함 포함), 병렬 안전화의 차례, 무효화 뒤의 `on`과 `clear_trip`, 쓰기 너비, `min_from`, 안전 동작이 아닌 동작이 켠 것, 보내는 것이 없는 역할, 기록을 쓸 수 없음, 통전 기록부를 쓰지 못함, 제어를 잃음(동작 자리마다), 인자를 단 `start`.
- **관례에 더할 것.** X-1, X-6, X-7.

### 1.3 계약 32c: 통신 trait (`hbs_transport` 1부)와 주소·신원·설정의 순수 규칙

- **번호, 크레이트, 문서.** 32의 단위 32c. `hbs_transport`(새 크레이트). 새 `hbs_transport.md`. 주소·신원·설정의 순수 규칙은 `hbs_bench`의 것이고 그 글은 S3-CS가 `hbs_bench.md`에 쓴다(문서 겹침을 피한다, 3절).
- **공개 표면의 요지.**

```rust
pub trait Channel: Send {                                                      // 얇은 통신 trait
    fn write_all(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), TransportError>;
    fn read(&mut self, buf: &mut [u8], deadline: Instant) -> Result<usize, TransportError>;
}
pub enum TransportError { Timeout, Closed, Io { op: &'static str, code: Option<i32>, detail: String }, Refused { reason: String }, NotInThisStage }
pub fn open(address: &hbs_bench::TransportAddress, settings: &ChannelSettings) -> Result<Box<dyn Channel>, TransportError>;
pub mod memory { pub fn pair() -> (MemoryChannel, MemoryChannel); }           // 기술 파일의 [sim] 바이트 상대(계약 34·35가 쓴다)
pub mod tcp { pub fn connect(..); pub fn listen_loopback() -> Result<LoopbackListener, TransportError>; }  // 듣기는 127.0.0.1만
pub mod serial { pub fn open(port: &SerialPortName, settings: &SerialSettings) -> Result<SerialChannel, TransportError>; }
pub mod library { pub struct Library; impl Library { pub fn load(path: &Path) -> Result<Library, TransportError>; pub fn symbol(&self, name: &CStr) -> Result<Symbol<'_>, TransportError>; } }
```

- **문서가 적을 것.**
  1. 이 크레이트만 네트워크, 시리얼, DLL 적재를 한다. 드라이버 실행 파일만 링크한다(설계 11장 규칙 3, `layers.json` reach). `hbs.exe`, 시뮬레이터, 모델, 뷰는 닿지 않는다. `hbs probe`도 드라이버 실행 파일을 거친다(R-3).
  2. 모든 읽기와 쓰기에 기한이 있다. 다시 보내지 않고 다시 잇지 않는다(FB-6, HB-2). 오류는 종류가 가르는 값이고 OS 코드와 글을 싣는다(ER-2).
  3. TCP: 준 호스트와 포트로 잇는다. 듣기는 `listen_loopback` 하나이고 127.0.0.1에만 묶는다(적합성의 바이트 상대가 쓴다, 계약 34·35의 일. TS-6, ADR 0030 결정 3).
  4. 시리얼 열기: 이름(`COMn`), 속도, 패리티, 정지 비트, 열 때의 DTR·RTS 수준(콘솔 타입의 필수 설정, 설계 3장). 열기만으로 생기는 일(`open_effects`)을 바꾸지 않는다. Win32 시리얼은 자동 시험이 닿지 않으므로 "실장비 미검증"이다(TS-10, 16장 3.7). 시리얼 전체와 HID는 4단계 2부다.
  5. DLL 적재: 절대 경로만. 검색 경로, PATH, 현재 폴더를 쓰지 않는다(WU-9의 뜻). 시험 수단 [OD-engine-35].
  6. 주소의 꼴(`hbs_bench`의 순수 함수, S3-CS): `tcp:<호스트>:<포트>`, `serial:<COMn>`. 정규화(장비 잠금의 키, 1.4절). USB 장비의 신원 주소 [OD-engine-44].
  7. 신원 상태(`hbs_bench`의 순수 함수): 열기 답의 `identity`와 벤치 `[device.x] expect`를 견주어 일치/선언 없음/확인할 수 없음/불일치. 받은 신원의 글을 고치지 않는다.
  8. `settings`와 `target`의 검사(`hbs_bench`의 순수 함수): 드라이버의 `settings`·`target` 스키마(`ParamSchema`)로 장비를 열기 전에 본다(`hbs_bench.md` 20절의 `TargetInvalid`가 기다리던 것).
  9. 가정하면 안 되는 것: 열린 채널이 장비에 닿았다. 쓰기가 끝나면 장비가 받았다. 시리얼 설정이 장비에 맞다. DLL의 함수 모양이 맞다.
- **"이 단계에 없음" 자리.** 모든 본문은 `TransportError::NotInThisStage`다. S3-N5(전송 몫)가 지운다.
- **손 기준과 fixture.** 없다. 시험은 메모리 짝과 루프백으로 크레이트 안에서 닫힌다.

### 1.4 계약 PS(가칭): PC 단위 저장 (`hbs_machine_store`)

- **번호, 크레이트, 문서.** 번호는 주도 세션이 다른 부분의 번호와 함께 정한다([OD-engine-2], 16장 #10). `hbs_machine_store`(새 크레이트). 새 `hbs_machine_store.md`. 사용자 팩 자리의 `hbs_files`·`hbs_catalog` 몫은 S3-CS가 그 문서에 쓴다(1.7절).
- **공개 표면의 요지.**

```rust
pub struct StationRoot(PathBuf);                                   // 값으로만 받는다(X-3)
pub fn product_root(folders: &hbs_files::AppFolders) -> StationRoot;   // <로컬>\hbstudio\station. 제품이 부르는 곳은 하나 [OD-engine-8]
pub struct Station { /* 비공개 */ }
impl Station { pub fn open(root: StationRoot) -> Result<Station, StationError>; }
// 신뢰 기록
pub struct TrustEntry { pub pack: TypeName, pub version: Version, pub place: PackPlace, pub digest: Digest, pub interpreter: Option<PathBuf> }
impl Station { pub fn trust(&self) -> Result<TrustRecord, StationError>; pub fn enable(&self, e: TrustEntry) -> Result<(), StationError>; pub fn disable(&self, pack: &TypeName, version: &Version) -> Result<(), StationError>; }
pub fn pack_states(record: &TrustRecord, found: &[FoundPack]) -> Vec<(TypeName, PackState)>;   // Enabled / Changed / NotEnabled
// 적합성 결과([OD-proto-33] (a))
impl Station { pub fn conformance(&self, driver_digest: &Digest) -> Result<Option<ConformanceResult>, StationError>; pub fn record_conformance(..) -> ..; }
// 허가
pub struct Permit { pub id: PermitId, pub binding: PermitBinding, pub expires_utc: UtcSeconds, pub without_watchdog: bool }
impl Station { pub fn permit(&self, id: &PermitId) -> Result<Option<Permit>, StationError>; }
// 장비 잠금
pub struct DeviceKey(String);                                      // hbs_bench의 정규화한 주소, 또는 보고된 신원
pub struct Owner { pub session: SessionLabel, pub engine: (u32, u64), pub adapters: Vec<(u32, u64)> }   // hbs_rpc::ProcessStamp의 값
impl Station { pub fn lock(&self, key: DeviceKey, owner: Owner) -> Result<DeviceLock, LockError>; }   // LockError::Busy { owner }
// 통전 기록부
impl Station { pub fn intend(&self, ch: ChannelKey, owner: &Owner) -> Result<(), StationError>;
               pub fn settle(&self, ch: &ChannelKey, level: Settled) -> Result<(), StationError>;     // Confirmed | Commanded
               pub fn survivors(&self) -> Result<Vec<Survivor>, StationError>; }                    // 다음 시작이 읽는다
pub enum StationError { Io { .. }, Format { file: PathBuf, excerpt: Option<String>, .. }, VersionUnknown { file: PathBuf, found: String }, NotInThisStage }
#[cfg(feature = "fixtures")] pub mod fixtures { pub fn write_permit(root: &StationRoot, p: &Permit); }    // 시험 자리에 허가를 쓴다([OD-proto-35] (a))
```

- **문서가 적을 것.**
  1. **자리.** 제품은 `<로컬 앱 데이터>\hbstudio\station\`(설계 7장 장비 소유). 뿌리를 정하는 옵션, 환경 변수, 설정, 대체 자리가 없다(ST-2, ST-4, AGENTS 4절). 시험은 `target\` 아래의 뿌리를 값으로 준다 [OD-engine-8].
  2. **꼴과 판.** 파일 종류마다 꼴과 판 멤버. 모르는 판은 원문과 함께 오류이고 덮어쓰지 않는다(FB-1, ST-6의 뜻). 깨진 파일도 같다. 꼴과 그 모양의 집 [OD-engine-9].
  3. **쓰기.** 파일 하나를 바꾸는 쓰기는 S3-CX의 저장 함수 하나로 한다(arch-5, AGENTS 10절). 여러 프로세스(엔진 둘, 앱과 명령줄)가 함께 열 때의 차례. 잠긴 파일은 원인이 보이는 오류다(WU-10).
  4. **신뢰 기록**(PCK-5). 사용자와 PC마다. 나열한 파일의 내용 다이제스트(`hbs_files::pack_digest`)에 고정. 다이제스트가 다르면 `Changed`(허용 뒤 바뀜), 항목이 없으면 `NotEnabled`, 같으면 `Enabled`. 인터프리터 경로는 팩별로 신뢰 기록에 있다(WU-2). `개발 중`은 3단계에 없다([OD-proto-15] (a), [OD-engine-11]). 허용의 상호작용(보이는 것, id를 받는 것)은 명령줄의 일이다(proto).
  5. **적합성 결과**(HB-27). 드라이버의 현재 다이제스트별 능력마다의 수준. 무장과 `--require verified`가 읽는다. 많아야 `자기 시뮬레이션과 일치`다(ADR 0030 결정 4). (조립 계획 OD-56으로 고침) `--require verified`를 만족하는 것은 "이 장비에서 … 검증" 수준뿐이고 `자기 시뮬레이션과 일치`는 만족이 아니다. 그래서 3단계에는 이 저장의 어떤 값도 `--require verified`를 만족시키지 않는다(설계 7장 25행, 16장 4.6절).
  6. **허가**(O3 (a)). 저장하는 것과 읽는 것. 묶임의 내용 [OD-engine-10]. 만료는 UTC 초. 3단계 제품에는 발급하는 길이 없다([OD-proto-35] (a)). 판단은 엔진이 한다(1.2.3의 6).
  7. **장비 잠금**(DUT-8). 키는 정규화한 주소나 보고된 신원. 소유자는 세션 이름, 엔진과 어댑터의 `ProcessStamp`. 둘째 소유 시도는 `Busy { owner }`이고 명령줄과 화면은 "세션 X가 사용 중"을 보인다(새 고정 문구, `ux.md` 3절에 더한다). (조립 계획 OD-88로 고침) 잠금의 수명은 설계가 정하지 않았다. 앞 초안의 추론("소유 프로세스가 사는 동안만, OS가 핸들을 닫으면 풀린다")은 엔진이 죽은 뒤에도 안전 계획을 실행하는 `SafeOnEof` 어댑터(G4) 동안 잠금을 풀어 버린다. 권고: 기록된 엔진이나 어댑터 신원이 하나라도 살아 있으면 잠금이 선 것으로 읽는다(살아 있음은 호스트가 `hbs_rpc`로 보고 값으로 준다). 탐침도 잠금을 받는다(설계 7장).
  8. **통전 기록부.** 전원을 넣기 전에 의도를 쓰고(HB-24), 장비가 닿을 수 있는 가장 좋은 수준에서 지운다. 굽기가 끊기면 "이미지 상태 알 수 없음"을 남긴다(설계 7장 가드). 다음 시작은 아직 살아 있을 수 있는 채널을 이름(벤치, 장비, 끝점, 채널, 역할)으로 알리고, 기록된 어댑터의 `ProcessStamp`로 고아를 끝내고(`hbs_rpc::end_recorded`, 이 크레이트는 프로세스를 다루지 않는다), "안전 상태로"를 제안한다. 무엇을 보이는지의 낱말은 `ux.md` 3절에 더한다.
  9. **하지 않는 것.** 프로세스를 띄우거나 끝내지 않는다. 네트워크와 장비를 열지 않는다. 환경 변수와 설정을 읽지 않는다. 판단(허가가 맞는지, 무장해도 되는지)을 하지 않는다.
  10. 가정하면 안 되는 것: 기록부에 없는 채널은 꺼져 있다. 잠금이 풀렸으면 장비가 안전하다. 신뢰 기록의 `Enabled`가 팩의 안전을 말한다(샌드박스가 없다, HB-26).
- **"이 단계에 없음" 자리.** `Station`의 모든 본문은 `StationError::NotInThisStage`다. `product_root`와 꼴의 철자 표는 진짜다. S3-N3이 지운다.
- **손 기준과 fixture.** 크레이트를 넘는 바이트가 없다: 저장 파일은 이 크레이트만 읽고 쓴다(앱도 이 크레이트로 읽는다, [OD-engine-40]). 문서가 파일 종류마다 견본 하나를 글로 싣는다(W-6). `fixtures` 기능의 허가 쓰기는 손으로 지은 값이다(C-2).

### 1.5 계약 24·44 넓힘: 결함 모드와 시뮬레이터의 EOF (`hbs_sim`, `hbs_simhost`)

- **번호, 크레이트, 문서.** 계약 24·44를 넓힌다(번호 없음, 16장 3.4의 행). `hbs_sim`(순수), `hbs_simhost`. `hbs_sim.md`의 새 절 "결함 모드 (3단계 관문)"과 "stdin이 끝날 때의 안전 계획".
- **공개 표면의 요지.**

```rust
// hbs_sim (순수)
pub struct FaultPlan { pub faults: Vec<Fault> }
pub struct Fault { pub at: FaultAt, pub kind: FaultKind }
pub struct FaultAt { pub role: Name, pub member: Name, pub occurrence: u32 }      // 그 멤버의 n번째 호출
#[non_exhaustive] pub enum FaultKind {
    Reject { detail: String },                         // 세계의 거부(쌍둥이 몫)
    OutOfLimit { field: Name, value: String },          // 한계 위반 값을 낸다(쌍둥이 몫)
    NoReply, LateReply, Exit { code: u8 } }             // 호스트 몫: 무응답, 다음 요청이 온 뒤에야 답함, 끝남
impl World { pub fn with_faults(self, plan: FaultPlan) -> Result<World, SimError>; }
```

- **문서가 적을 것.**
  1. 결함의 여섯 갈래(설계 12장 관문 1): 무응답, 늦은 응답, 종료, 거부, 한계 위반, 제어 쪽 EOF. 앞의 다섯은 시뮬레이터 쪽이고 마지막은 엔진의 입력이다(1.2.5). 갈래마다 무엇이 관찰되는지.
  2. 늦은 응답은 시간이 아니라 사건으로 정한다: 그 요청의 답을 다음 요청을 받은 뒤에 쓴다(TS-14, X-7) (추론).
  3. 결함을 켜는 길 [OD-engine-32]. 제품 `hbs-sim.exe`와 `hbs.exe`가 결함을 켤 수 없다는 것.
  4. **stdin이 끝날 때의 안전 계획**(16장 #6, ACC-3.4). 시뮬레이터는 EOF를 보면 저장된 안전 계획의 항목을 시작 지연의 차례로 쌍둥이에 지령하고, 항목마다 지령 여부와 확인 읽기의 값을 정해진 꼴의 줄로 알린 뒤 0으로 끝난다. 줄의 자리와 꼴 [OD-engine-33]. 그 앞에 받은 요청에는 2단계처럼 다 답한다(`hbs_sim.md` 23절). 이것은 `hbs_sim.md` 25절의 가정 금지 "시뮬레이터가 끝날 때 안전 계획을 실행한다"를 바꾼다.
  5. 막힌 호출 중의 EOF와 flash 중의 EOF: 답을 붙잡은 결함(`NoReply`, `LateReply`)이 걸려 있을 때 EOF가 오면 어떻게 하는지. `grace_ms`의 뜻(가상 시간에서는 중단 불가 동작이 즉시 끝나므로, 붙잡은 `load`의 지령은 유예 뒤에 한다는 차례만 남는다) (추론).
  6. 시뮬레이터의 종료 정책 [OD-engine-5].
  7. H44: `MAX_ADVANCE_STEPS`와 `MAX_ACTIVATIONS`를 컴파일 때 잇고 그 경계 시험(inv 5, `bundle-b-open.md` H44).
  8. 결함은 결정적이다: 같은 계획, 같은 입력은 같은 줄을 낸다(25절의 보장 1). 결함은 쌍둥이의 규칙이나 판정을 바꾸지 않는다.
- **"이 단계에 없음" 자리.** `with_faults`와 호스트의 결함 적용은 `SimError`/호스트 오류의 단계 표지다. EOF의 안전 계획은 박아 둔 답(지금은 EOF에 0으로 끝남)을 S3-F1까지 지킨다(W-2 (a)).
- **손 기준과 fixture.** 결함 계획의 견본 몇 개는 S3-F1이 시험으로 쓴다. 관문 시나리오가 쓰는 결함 계획은 크레이트를 넘으므로 계약 행이 손으로 쓴다(3절 행 h).

### 1.6 계약 47 넓힘: 결함 상대 (`hbs_testkit`)

- **번호, 문서.** 계약 47을 넓힌다. `hbs_testkit.md` 9절의 "이 단계에 없는 것" 가운데 루프백 상대를 이 단계로 옮기고 새 12절에 적는다. 가짜 GDB 상대와 대역 디버거 DLL은 5단계 그대로다.
- **문서가 적을 것**(철자는 계약 행이 정한다).
  1. 재생 상대의 새 지시: 답한 뒤 stdin을 더 읽지 않기("읽지 않고 붙잡기", I13: 호스트의 쓰기가 막혀 `Flow` 칸이 찬다), EOF를 보고도 끝나지 않기(고아, G7), 다음 요청이 온 뒤에야 앞 요청에 답하기(늦은 응답), 줄 가운데에서 끝나기.
  2. 루프백 상대: 127.0.0.1의 빈 포트에서 듣고, 그 포트를 일지 첫 줄에 쓰고, 대본의 원문 바이트로 답한다(줄 단위가 아니라 바이트 단위의 대본: 기술 파일 드라이버의 상대, ACC-3.9의 TCP 몫과 관문의 쌍둥이 아닌 장비). 받은 바이트를 일지에 그대로 적는다. 코덱이 없다(설계 11장 규칙 5, reach).
  3. "포트를 쥔" 가짜: 루프백 포트 하나나 시험 폴더의 파일 하나를 배타로 쥔 채 머무는 지시(G7의 "고아 어댑터가 포트를 쥔 상태"). 실제 COM 포트는 열지 않는다.
  4. 띄운 프로그램의 뿌리 프로세스 하나만 끝내고 자손은 Job이 거두게 하는 도우미(G4의 "엔진 프로세스를 죽이면"을 시험이 만든다).
  5. 보장 더함: 감독 Job은 breakaway를 허용하지 않는다(F-2). 그래서 `SafeOnEof`로 띄운 자식도 시험보다 오래 살지 않는다.
- **"이 단계에 없음" 자리.** 이 크레이트는 실패를 panic으로 알린다. 계약 행은 글과 지시 철자의 상수만 더하고, 본문은 S3-F1이 쓴다(X-2). 지시를 읽는 대본 해석기는 새 지시를 S3-F1까지 대본 오류로 둔다(박아 둔 답, W-2 (a)).

### 1.7 계약 변경 S3-CS: std 팩 개정과 데이터 크레이트의 관문 규칙

- **성격.** 계약 23·24·26의 병합된 계약을 바꾸고, 그 구현과 기준 재발행까지 하는 꾸러미다(2단계 S2-CX 전례). 별도 검토와 전체 gate가 수용이다. 글도 이 꾸러미가 쓴다: `hbs_catalog.md`, `hbs_bench.md`, `hbs_files.md`, `fixtures\README.md`.
- **행 CS-a: 규칙과 키**(std 바이트는 아직 그대로).
  1. 안전 동작의 규칙(I3, [OD-engine-13]): 역할마다 안전 동작의 효과가 `de_energize`이고 매개변수를 받지 않는다. 함수 하나(`hbs_catalog`), 복호기와 `Engine::new`가 부른다(X-6). std가 걸리지 않게 CS-b와 함께 병합한다.
  2. 안전 동작이 아닌 동작이 켠 것(I1, [OD-engine-14]): 그것을 놓는 동작의 선언 키와 규칙(쌍에 들지 않는 energize 동작이 놓는 동작을 선언하지 않으면 거부).
  3. 쓰기 너비(I9, [OD-engine-15]): `address` 인자를 쓰는 `destructive` 동작의 너비 선언 키.
  4. 정격 하한의 출처(I10, [OD-engine-17]): `intersect`의 `min_from`.
  5. 이미지 형식(I8, [OD-engine-16]): 원시 이진을 읽는 조건(`hbs_bench`의 `[image]` 키와 `hbs_files::image_segments`의 규칙).
  6. 주소의 꼴과 정규화, 신원 상태, `settings`·`target` 검사(1.3절의 6~8).
- **행 CS-b: std 팩 개정과 자리.**
  1. std 팩: `clear_trip`에 `requires_fresh = ["setpoint"]`와 그 쌍둥이(I11), 디버거 안전 위치의 동작 등급([OD-engine-13]), `power_on`의 놓는 동작(I1), `write8..64`의 너비(I9), 매니페스트의 판([OD-engine-19]).
  2. std 팩 확인(I4, [OD-engine-18]): 제품 자리의 팩이 기대 id, 판, 다이제스트와 같으면 `Product`, 아니면 `ProductUnverified`. 기대값의 표와 그 자기 시험(표가 `packs\std`의 다이제스트와 같다).
  3. 사용자 팩 자리(OD-62의 3단계 몫): `app_places`가 `<로컬>\hbstudio\packs\`를 주고, 발견이 `<id>\<version>\` 두 층을 읽고, 레지스트리가 한 id의 여러 판 가운데 고르는 규칙([OD-engine-12]), 링크한 팩 폴더의 문제 줄(결정 55절의 2), `PlaceNotRead { User }`가 없어짐. 신뢰 상태는 지금처럼 부르는 쪽이 `states`로 준다(`hbs_files.md` 29.1절). 그 값을 PC 단위 저장에서 읽어 주는 것은 부르는 쪽(명령줄, 작업공간)의 일이다(S3-N6, R-9).
- **행 CS-c: 기준 재발행**(X-5). std 바이트, `product` 상태, 사용자 자리 항목 때문에 바뀌는 2단계 기준 기록, 대화록, 다이제스트 파일(`fixtures\s2\digests\*.txt`)을 제자리에서 다시 낸다. 다이제스트는 시험 대상 코드가 아니라 손 계산(파일의 SHA-256)으로 쓴다(TS-5). 시험의 기대값은 다이제스트와 위 세 줄 말고 바뀌지 않는다. 바뀌어야 하면 발견이다.
- **이 꾸러미의 범위 밖.** 엔진의 가드(그 키를 쓰는 쪽)는 S3-N2다. `hbs_workspace`의 사용자 자리와 신뢰 상태는 G 차선이다(R-9).

### 1.8 계약 변경 S3-CX: 입력 한도 표, 저장 하나, import 매핑 하나

- **성격.** 계약 변경 겸 구현(S2-CX 전례). 별도 검토, 전체 gate. 글: `hbs_files.md`(새 절), `hbs_cli.md`와 `hbs_workspace.md`의 해당 문장(그 문서의 주인 부분과 겹치지 않게 주도 세션이 범위를 나눈다, [OD-engine-41]).
- **행 CX-a: 입력 한도 표**(arch-4, 계약의 문제 15). `hbs_files`의 표 하나: 파일 종류(테스트, import, 절차, DUT 프로필 층, 시뮬레이션 모델, 벤치, 프로젝트, 매니페스트, 타입 파일, 명령 파일, 이미지, PC 단위 저장 파일)마다 바이트 상한과 줄 상한. `read_input`이 넘는 것을 크기와 한도를 든 오류로 거부한다. 편집기의 `DOCUMENT_MAX_BYTES`, `LINE_MAX_BYTES`와 같은 규칙이다(편집기와 명령줄이 같은 파일에 같은 답).
- **행 CX-b: 저장 하나**(arch-5). `hbs_files`의 함수 하나: 같은 폴더의 임시 파일(프로세스와 부르는 곳마다 겹치지 않는 이름, arch-6의 뜻), 배타 생성, 쓰기, 동기화, 교체, 실패 때 지우고 남은 파일을 보고. `hbs_cli`(`fmt`)와 `hbs_workspace`(문서, 설정, UI 상태)가 그것을 쓴다. `hbs_machine_store`(S3-N3)도 쓴다.
- **행 CX-c: import 매핑 하나**(arch-7). `ImportRead`를 `ImportSource`로 옮기는 것과 프로필 사슬을 층마다 복호하는 것을 N 차선 함수 하나로(두 길이 같은 입력에 같은 진단을 낸다. 사슬의 한 층이 복호되지 않아도 다른 층의 진단을 낸다는 작업공간의 답을 기준으로 할지는 [OD-engine-41]의 둘째 물음). 팩 그룹 파일 고르기의 함수(S2-CG 결정 32절의 2)는 G 계약의 일이고 같은 함수에 둘지는 G 부분과 맞춘다(R-9).
- **수용 문장의 초안**은 4절.

### 1.9 안전 관문 항목의 계약 쪽

16장 3.6절의 항목마다 계약의 자리, 닫는 꾸러미, 확인을 적는다. "S3-GATE"는 관문 시험 묶음이다.

| # | 계약의 자리 | 구현과 시험 | 확인(16장 3.6) |
|---|---|---|---|
| G1 | 32a(1.2.5의 표, 사례 표의 "제어를 잃음(동작 자리마다)"), 24·44 넓힘(결함 다섯), 47 넓힘 | S3-N2(동작 자리마다 결함 입력을 넣는 속성 시험), S3-F1, S3-GATE(시뮬레이터의 결함으로 실제 프로세스) | ACC-3.1 |
| G2 | 32a(가드의 벤치 재검토), 2단계의 계약 그대로 | S3-N2, S3-GATE(연습 세션, 정격과 무효화 포함) | ACC-3.2 |
| G3 | 32a(제어를 잃음), proto의 엔진 모드와 심장박동 | S3-N2, S3-N4e(proto), S3-GATE | ACC-3.3 |
| G4 | 31(`SafeOnEof`), 24·44 넓힘(EOF의 안전 계획), 계약 34의 EOF 세 경우 | S3-N1, S3-F1, S3-N5(어댑터, 다른 부분), S3-GATE | ACC-3.4 |
| G5 | 32a(사다리, 접속점마다), 31(`terminate`), R-4(호스팅의 사다리 몫) | S3-N2, S3-N4l(proto), S3-GATE(연습 세션, 결함 상대 둘) | ACC-3.5 |
| G6 | 32a(무장 절차, 보호 일부), 묶음 B의 판정(그대로), 31(B8) | S3-N2, S3-N1, S3-GATE | ACC-3.6 |
| G7 | PS(잠금, 통전 기록부), 31(`end_recorded`), 47 넓힘(포트를 쥔 가짜, 고아) | S3-N3, S3-N1, S3-GATE | ACC-3.7, ACC-3.17 |
| I1 | 32a(1.2.3의 11), S3-CS(놓는 동작의 선언) | S3-CS, S3-N2 | 자동 시험 |
| I2 | 31(`reserve`), R-4(`reserve`의 값, 한도 단언) | S3-N1, S3-N4l | 자동 시험 |
| I3 | S3-CS(규칙 하나), 32a(1.2.3의 23) | S3-CS, S3-N2 | 자동 시험 |
| I4 | S3-CS(기대 표와 `Product`), 32a(`ProductUnverified`를 프로세스 시작과 무장에 받지 않음) | S3-CS, S3-N2, 명령줄(proto) | 자동 시험 |
| I5 | 32a(1.2.4의 표) | 별도 검토(S3-C1), S3-N2 | 계약 검토와 시험 |
| I6 | 32a(1.2.3의 18) [OD-engine-25] | S3-N2 | 계약 32 |
| I7 | proto의 `hbs_link` 계약(받기를 바꾸지 않고 옮김) | S3-N4l(proto) | 자동 시험(2단계 기준이 그대로) |
| I8 | S3-CS(형식 규칙), 32a(가드가 그 구간만 믿음) | S3-CS, S3-N2 | 계약과 시험 |
| I9 | S3-CS(너비 선언), 32a(영역 점검) | S3-CS, S3-N2 | 계약과 시험 |
| I10 | S3-CS(`min_from`), 32a(정격 하한 아래 거부) | S3-CS, S3-N2 | 계약과 시험 |
| I11 | S3-CS(std 개정) | S3-CS, S3-N2(시험) | 계약 변경과 시험 |
| I12 | 32a(1.2.3의 24), R-4 | S3-N2, S3-N4l | 계약과 시험 |
| I13 | 31(두 갈래), 32a(1.2.3의 25), 47 넓힘(읽지 않고 붙잡기), R-4 | S3-N1, S3-F1, S3-N4l, S3-GATE | 계약과 시험 |
| Q1 | 32a(경로가 죽으면 쓸 수 없음(이유), 대체 없음), R-4 | 검토, S3-GATE | 검토, 관문 |
| Q2 | 2단계 그대로(요청은 한 번), 32a(사다리도 다시 보내지 않음) | S3-GATE(상대의 수신 일지) | gate(시험), 관문 |
| Q3 | 32a, R-4(invoke 길 하나), 도구 일 3(주도 세션) | 계층 검사, S3-GATE | gate(계층), 관문 |
| Q4 | 32a(1.2.3의 2·3) | S3-N2 | 관문, gate(시험) |
| Q5 | 2단계 그대로(끝 상태표), 32a(사다리 뒤의 확인 읽기) | S3-N2, S3-GATE | 관문 |
| Q6 | 32a, S3-CS(I8, I9), 2단계의 safety-1·2 | S3-N2, S3-CS | gate(시험), 관문 |
| Q7 | 32a(1.2.3의 16·17), PS(의도를 먼저) | S3-N2, S3-N3, 호스트(proto) | 관문, gate(시험) |
| R1 | X-2 | S3-F1의 배정(주도 세션) | 꾸러미 나눔 |
| R2 | X-1 | 별도 검토, 주도 세션 | 주도 세션과 검토 |
| R3 | 문서에 적음(ADR 0030 결정 5) | 소유자 | 소유자 |
| R4 | X-8, 묶음 C 동결(proto) | S3-GATE의 별도 검토 | 검토 |

- 관문 항목마다 닫힌 기록을 둘 자리(ACC 번호)는 16장 #25다 [OD-engine-38].

## 2. 새 크레이트와 정책·매니페스트 변경

| 파일 | 바뀜 | 행 |
|---|---|---|
| 뿌리 `Cargo.toml` | 멤버와 작업공간 의존: `hbs_machine_store`, `hbs_transport`. [OD-engine-3] (a)면 비계 꾸러미가 3단계 N 크레이트 일곱(`hbs_machine_store`, `hbs_transport`, `hbs_link`, `hbs_engine_client`, `hbs_adapter`, `hbs_driver_std`, `hbs_debug`)을 한 번에 | S3-C1 행 a(또는 S3-C0n) |
| `Cargo.lock` | 새 크레이트와 새 의존 줄. 새 외부 패키지는 없다(아래 의존은 모두 대장 안) | 같다 |
| `crates\hbs_machine_store\Cargo.toml`(새) | `hbs_schema`, `hbs_catalog`, `hbs_bench`, `hbs_files`, 그리고 [OD-engine-9] (a)면 `serde`, `serde_json`(대장의 "용도"에 PC 단위 저장을 더한다, 주도 세션). Windows 기능은 필요 없을 것이다(배타 열기는 `std`의 Windows 확장으로 된다) (추론). dev: `hbs_testkit`, 필요하면 `proptest` | 같다 |
| `crates\hbs_transport\Cargo.toml`(새) | `hbs_schema`, `hbs_bench`. Windows 대상 `windows` =0.62.2의 기능: 시리얼(`Win32_Devices_Communication`, `Win32_Storage_FileSystem`, `Win32_Foundation`), DLL(`Win32_System_LibraryLoader`). TCP는 `std::net`. dev: `hbs_testkit` | 같다 |
| 새 크레이트의 `clippy.toml` | 둘 다 순수가 아니고 `@spawn`이 아니므로 파일이 없다(뿌리 것을 쓴다) | 같다 |
| `crates\hbs_rpc\Cargo.toml` | 없을 것이다: Job 조회, 생성 시각, 끝내기는 지금 켠 `Win32_System_JobObjects`, `Win32_System_Threading`, `Win32_Foundation`으로 된다 (추론, Step 0이 확인) | 행 b(필요하면 보호 항목) |
| `crates\hbs_simhost\Cargo.toml` | [OD-engine-32] (a)면 시험 전용 실행 파일 하나(`[[bin]]`)를 더한다. 의존 줄은 그대로 | 행 d(보호 항목) |
| `tools\policy\layers.json` | 계층과 `deps`는 그대로다(F-8의 줄이 이미 있다). 바뀌는 것: `testBins.map`에 `hbs_machine_store: [hbs_testkit]`(고아와 둘째 엔진의 프로세스 시험), `hbs_simhost: [hbs_testkit]`(필요하면), `hbs_cli`의 목록에 결함 시뮬레이터 실행 파일이 같은 꾸러미라 더할 것이 없다. [OD-engine-40] (a)면 `hbs_workspace`의 `deps`에 `hbs_machine_store`(G 차선의 비계가 한다) | 행 a, 행 d |
| `tools\policy\wire-fields.txt` | 이 부분은 더하지 않는다([OD-engine-9] (a): 저장 파일은 전송 필드가 아니다. 묶음 C의 이름은 proto) | 없음 |
| `tools\policy\wire-keys.txt` | [OD-engine-9] (a)에서 `hbs_machine_store`의 시험이 손으로 쓴 JSON 글이 목록의 키를 쓰면 주도 세션이 그 크레이트를 `except`에 더하거나 시험이 데이터 파일을 쓴다(데이터 파일은 훑지 않는다) | 주도 세션, 병합 뒤 |
| `tools\policy\names.json` | 없음 | |
| `deny.toml` | 없음 | |
| `docs\architecture\dependencies.md` | `windows` 행에 `hbs_transport`의 기능, `serde`·`serde_json` 행에 `hbs_machine_store`([OD-engine-9] (a)) | 주도 세션 |
| `docs\architecture\interfaces.md` | 3.4의 31, 32(단위 32a, 32c, proto의 `hbs_link` 몫), PS의 줄과 상태. 3.1의 계약 10이 31로 넓어진다는 문장 | 주도 세션 |
| `fixtures\README.md` | 3단계 절(`fixtures\s3\`의 관문 시나리오 입력, 연습 세션의 벤치, 결함 계획)과 S3-CS가 다시 낸 2단계 기준 | 행 h, S3-CS |
| `docs\spec\ux.md` 3절 | 새 고정 문구: "세션 X가 사용 중", 통전 기록부의 생존 채널 낱말, job 확인 결과의 낱말 | 행 g(주도 세션이 받는다) |

- 새 설정, 환경 변수 읽기, 자리를 고르는 선택, 대체 경로는 없다(X-3).
- 뿌리 매니페스트나 lock을 고치는 꾸러미는 두 차선을 통틀어 한 번에 하나다(lead.md 4절). 이 부분에서 그런 행은 행 a 하나다. [OD-engine-3] (a)면 그것도 비계 꾸러미로 간다.

## 3. 계약 꾸러미의 행 나눔

### 3.1 Step 0 (주도 세션, S3-C1 앞)

1. base: 2단계 끝 뒤의 main(지금 `220a49f`). 다른 부분의 비계가 먼저 병합되면 그 뒤.
2. 그 base에서 다시 확인해 지시에 적는다: F-1~F-12, `DevicePolicy`와 `RunConfig` 리터럴의 하류 목록(W-3), S3-CS가 다시 낼 2단계 기준 파일의 목록(F-7의 세 줄이 든 파일 전부), `hbs_cli` 시험이 `--bench`, `--arm`, `probe`, `pack`의 박아 둔 답을 고정한 자리(proto P-1과 겹친다).
3. 7절의 "행 b 앞", "행 e 앞" 표시가 붙은 결정에 답한다. 소유자에게 물을 것(7절 끝)을 묻는다.
4. 계약 번호를 정한다([OD-engine-2]).

### 3.2 S3-C1 (N, 계약, 별도 검토)

| 행 | 단위 | 기다리는 것 | 가지는 것(설명 문서 말고) |
|---|---|---|---|
| a | 비계: `hbs_machine_store`, `hbs_transport`를 빈 골격으로 들인다 | base | 두 크레이트의 `Cargo.toml`, `src\lib.rs`, `tests\<crate>.rs`. 보호: 뿌리 `Cargo.toml`, `Cargo.lock`, `tools/policy/layers.json` |
| | **1부 병합. 매니페스트 차례를 다음 꾸러미에 넘긴다** | | |
| b | 계약 31과 33a(kick 칸) | 1부 | `crates/hbs_rpc/src/**`, `tests/**`. `DevicePolicy` 리터럴 맞춤: `crates/hbs_cli/src/**`, `crates/hbs_simhost/src/**`와 그 시험(목록만) |
| c | 계약 47 넓힘 | 1부 | `crates/hbs_testkit/src/peer*`의 상수, `hbs_testkit.md` |
| d | 계약 24·44 넓힘(결함 모드, EOF의 안전 계획) | 1부. 행 b의 글(`SafeOnEof`의 뜻) | `crates/hbs_sim/src/**`(골격), `crates/hbs_simhost/src/**`(골격). 보호: `crates/hbs_simhost/Cargo.toml`, `tools/policy/layers.json`([OD-engine-32] (a)) |
| | **2부 병합. S3-N1, S3-F1이 시작할 수 있다** | | |
| e | 계약 32a(엔진) | 2부. 3단계 기록 몫의 타입 행(R-6), proto의 제어 입력 목록(R-2) | `crates/hbs_engine/src/**`, `tests/**`. `RunConfig` 리터럴 맞춤: `crates/hbs_cli/src/**`, `tests/**`(목록만) |
| f | 계약 32c(전송) | 1부 | `crates/hbs_transport/**` |
| g | 계약 PS(PC 단위 저장) | 1부. S3-CX 행 CX-b의 글(저장 함수의 이름) | `crates/hbs_machine_store/**`, `docs/spec/ux.md` 3절의 줄 |
| | **3부 병합(e, f, g). S3-N2, S3-N3, S3-N5(전송)가 시작할 수 있다** | | |
| h | 관문 목록 문서와 관문 시나리오 입력 | 3부, S3-CS | `docs/interfaces/safety-gate.md`(새, [OD-engine-38]), `fixtures/s3/gate/**`(테스트 파일, 프로필, 모델, 연습 세션의 벤치, 결함 계획, 결함 상대의 대본. 손으로 쓴다), `fixtures/README.md`의 3단계 절 |
| | **4부 병합. S3-GATE가 시작할 수 있다(앞 물결이 병합된 뒤)** | | |

- 범위 파일(괄호와 제외 없이). 크레이트마다 두 줄 `path crates/<crate>/src/**`, `path crates/<crate>/tests/**`.

```
# S3-C1
crates: hbs_machine_store hbs_transport hbs_rpc hbs_testkit hbs_sim hbs_simhost hbs_engine hbs_cli
path docs/interfaces/hbs_rpc.md
path docs/interfaces/hbs_testkit.md
path docs/interfaces/hbs_sim.md
path docs/interfaces/hbs_engine.md
path docs/interfaces/hbs_transport.md
path docs/interfaces/hbs_machine_store.md
path docs/interfaces/safety-gate.md
path docs/spec/ux.md
path fixtures/s3/gate/**
path fixtures/README.md
protected Cargo.toml
protected Cargo.lock
protected tools/policy/layers.json
protected crates/hbs_machine_store/Cargo.toml
protected crates/hbs_transport/Cargo.toml
protected crates/hbs_simhost/Cargo.toml
```

- `hbs_cli`는 맞춤(W-3)만이다. 그 크레이트의 문서는 proto의 것이라 범위에 없다. proto의 계약 행이 같은 때에 `hbs_cli`의 소스를 고치면 두 범위가 겹치므로 주도 세션이 차례를 둔다(행 b, e의 맞춤은 리터럴 몇 줄이다).
- 한 행이 문서 하나를 가진다. `hbs_sim.md`는 행 d만, `hbs_engine.md`는 행 e만 쓴다. 다른 부분이 같은 문서를 같은 때에 쓰지 않도록 주도 세션이 맞춘다(6절의 문서 주인 표).
- 행 c와 d는 행 b 뒤에 같은 가지에서 차례로 쓰거나, 겹치는 경로가 없으므로 따로 worktree에서 곁에 쓴다. 행 f와 g는 행 e와 곁에 쓸 수 있다.
- 가장 긴 사슬: a, b, d, e, h.

### 3.3 S3-CS (N, 계약 변경과 구현, 별도 검토, 전체 gate)

| 행 | 내용(1.7절) | 기다리는 것 | 가지는 것 |
|---|---|---|---|
| CS-a | 규칙과 키 | base(S3-C1 1부 뒤라도 된다) | `crates/hbs_catalog/**`, `crates/hbs_bench/**`, `crates/hbs_files/src/**`의 이미지 판독, 세 문서의 해당 절 |
| CS-b | std 팩 개정, std 확인, 사용자 팩 자리 | CS-a(신뢰 상태는 부르는 쪽이 주므로 PS를 기다리지 않는다) | `packs/std/**`, `crates/hbs_files/**`, `crates/hbs_catalog/**`의 자리 몫 |
| CS-c | 2단계 기준 재발행 | CS-b | `fixtures/s2/**`, `fixtures/s1/**`의 해당 파일(Step 0의 목록), `fixtures/README.md` |

- 세 행을 한 번에 병합한다. CS-a의 규칙이 std를 거부하지 않도록 CS-b와 함께 든다(1.7절).
- 하류의 `crate` 항목: `hbs_plan`, `hbs_sim`, `hbs_engine`, `hbs_simhost`, `hbs_cli`, `hbs_run_store`, `hbs_wire`(기준을 견주는 시험). G 크레이트는 주도 세션의 전체 gate가 본다(W-1). 그래서 S2-CX처럼 gpui가 빌드되는 곳에서 수용한다.
- 차례: S3-N2 앞을 권한다(엔진의 시험이 개정한 std를 쓸 수 있다. 막지는 않는다: S3-N2는 손으로 지은 타입으로도 시험한다). 결정 57절의 3("사용자 팩 자리를 읽기 전에 인자를 단 `start`를 거부")을 지키려고, CS를 둘로 나누지 않고 그 한 줄을 S3-CS의 CS-a에 넣는다(`Engine::new`의 거부 하나. 범위에 `crates/hbs_engine/src/*.rs`와 그 시험 하나). [OD-engine-12]의 셋째 물음이 이것이다.
- `hbs_engine`을 S3-N2와 같은 때에 고치지 않는다: S3-CS가 먼저 병합되거나, 늦으면 S3-N2가 그 한 줄을 넣고 S3-CS는 빠진다(주도 세션이 지시에 적는다).

### 3.4 S3-CX ([OD-engine-41])

- 행 CX-a, CX-b, CX-c(1.8절). gpui가 빌드되는 worktree에서 하나로(S2-CX 전례). `crates/hbs_files/**`, `crates/hbs_cli/src/**`, `crates/hbs_workspace/src/**`와 그 시험. 보호 항목 없음.
- 차례: S3-N3(PC 단위 저장이 저장 함수를 쓴다) 앞. S3-CS와 `hbs_files`가 겹치므로 둘은 차례로 돈다: S3-CX 다음 S3-CS를 권한다(S3-CS의 재발행이 마지막이 되도록).

## 4. 물결 꾸러미가 받는 것

번호를 붙인 수용 문장의 초안이다. 모두 크레이트 밖에서 관찰되고 자동 시험으로 닫힌다. 사람, 장비, 스크린샷, 합성 입력, sleep이 없다. 별도 검토는 X-8.

### S3-N1 `hbs_rpc` (물결 1, ACC-3.16)

1. `SafeOnEof`로 띄운 자식은 연결을 놓으면 stdin의 EOF를 보고 스스로 끝난다. 그 사이 어떤 경로도 그것을 강제로 끝내지 않는다(상대의 일지와 종료 코드).
2. `SafeOnEof`의 `terminate`는 자식과 그 자손을 모두 끝내고 기다린다. 같은 자리의 `Cooperative`는 `ForceForbidden`이다.
3. 부모 역할의 시험 프로세스가 갑자기 끝나도 `SafeOnEof`의 자식은 그 때문에 끝나지 않고 EOF를 보고 스스로 끝난다. 같은 시나리오의 `OwnedTree` 자식은 부모와 함께 끝난다.
4. `containment()`는 감독 Job 안에서 "Job 안, kill-on-close, breakaway 안 됨"을 답한다. 그 안에서 `SafeOnEof`로 띄운 자식은 감독 Job을 벗어나지 않는다.
5. `end_recorded`는 생성 시각이 같은 프로세스만 끝낸다. PID가 같고 생성 시각이 다르면 `NotThatProcess`이고 그 프로세스는 산다.
6. 장비 연결에서 `reserve` = n이면, 상대가 손실 허용 알림과 stderr를 넘치게 보낸 뒤에도 `Normal` 메시지 n개가 연결을 끝내지 않고 모두 사건으로 온다. n+1째가 칸을 넘으면 그때만 연결이 끝난다.
7. kick 칸: `Normal` 요청과 `Flow` 알림이 대기열을 채워도 kick 알림은 그 앞에 쓰이고, 긴급 요청은 kick보다 앞이다(상대의 수신 일지의 차례).
8. 이 크레이트에 단계 표지가 없다.

### S3-CS (물결 1, 3.3절)

1. 안전 동작이 역할에서 `de_energize`가 아니거나 매개변수를 받는 타입 파일은 진단과 함께 레지스트리에 들지 않고, 손으로 지은 같은 타입을 받은 `Engine::new`도 같은 규칙으로 거부한다(한 함수).
2. 쌍에 들지 않는 energize 동작이 놓는 동작을 선언하지 않은 타입은 진단과 함께 들지 않는다. 선언한 타입은 그 짝을 레지스트리에서 읽을 수 있다.
3. `address` 인자를 쓰는 `destructive` 동작의 너비 선언을 읽고, 선언이 없는 것은 [OD-engine-15]의 답대로다.
4. `intersect`가 정격이 최소를 정했을 때 그 출처를 정격으로 말한다.
5. 형식 규칙 밖의 이미지는 구간을 내지 않고 그 이유를 낸다([OD-engine-16]).
6. 주소의 꼴마다 정규화한 키가 같은 장비에 같다(대소문자와 앞의 0 같은 차이, [OD-engine-44]). 신원 상태 넷과 `settings`·`target` 검사가 표대로다.
7. 제품 자리의 std 팩이 기대 표와 같으면 상태가 `product`이고, 한 바이트라도 다르면 `product_unverified`다. 표는 `packs\std`의 다이제스트와 같다(자기 시험).
8. 사용자 자리의 팩이 [OD-engine-12]의 규칙대로 고려되고, 링크한 팩 폴더는 문제 줄 하나로 보인다. `PlaceNotRead { User }`는 없다.
9. 다시 낸 2단계 기준 기록과 대화록에 대해 2단계의 시험이 기대값을 바꾸지 않고 통과한다(바뀐 것은 다이제스트, std 상태, 사용자 자리 항목뿐이다). 전체 gate가 녹색이다.

### S3-CX (물결 1, 3.4절)

1. 표의 상한을 넘는 입력 파일은 `hbs check`, `hbs run`, 편집기의 분석에서 같은 크기와 한도를 든 오류다. 상한 바로 아래는 읽힌다.
2. `hbs fmt`와 편집기 저장이 같은 함수로 쓴다. 대상이 잠겼거나 읽기 전용일 때 둘이 같은 답이고 반쯤 쓴 파일을 남기지 않는다. 한 프로세스에서 두 저장이 같은 폴더에 겹쳐도 서로의 임시 파일과 부딪치지 않는다.
3. 같은 저장된 파일에서 `hbs check`와 편집기의 진단 목록이 같다(사슬의 한 층이 깨진 경우 포함).
4. 전체 gate가 녹색이다.

### S3-F1 결함 장치 (물결 2 앞, 2부 뒤에 시작할 수 있다, X-2)

맡는 에이전트는 S3-N2와 S3-N4l을 쓴 에이전트가 아니다.

1. 재생 상대의 새 지시마다(읽지 않고 붙잡기, EOF를 무시, 늦은 응답, 줄 가운데에서 끝남) 그 동작을 사건으로 확인하는 시험이 있다.
2. 루프백 상대는 127.0.0.1에서만 듣고, 그 포트를 일지 첫 줄에 쓰고, 대본의 바이트를 그대로 쓰고, 받은 바이트를 그대로 일지에 적는다.
3. "포트를 쥔" 가짜가 쥔 포트나 파일은 그것이 끝날 때까지 다른 프로세스가 열 수 없다.
4. 뿌리만 끝내는 도우미는 그 프로세스만 끝내고, 그 자손은 살아 있다가 Job이 거둔다.
5. 결함 계획의 갈래마다 시뮬레이터가 문서의 표대로 관찰된다(무응답, 다음 요청 뒤의 응답, 종료 코드, 거부, 한계 위반 값). 같은 계획과 입력은 같은 줄을 낸다.
6. 시뮬레이터가 안전 계획을 저장한 뒤 stdin이 끝나면, 항목마다 지령과 확인 값을 정해진 꼴로 알리고 0으로 끝난다. 답을 붙잡은 요청이 걸려 있어도 같다.
7. 제품 `hbs-sim.exe`와 `hbs.exe`로는 결함을 켤 수 없다.
8. `MAX_ADVANCE_STEPS`와 `MAX_ACTIVATIONS`가 컴파일 때 이어지고 그 경계(상한과 하나 더)의 시험이 있다.
9. 결함 상대와 쌍둥이의 답은 시험 대상의 코덱이나 파서로 짓지 않는다(검토).

### S3-N2 `hbs_engine` (물결 2, 별도 검토)

1. 2단계의 모든 시험과 기준이 시뮬레이터 세션에서 그대로 통과한다.
2. 무장 상태마다 허용되는 효과 등급 밖의 호출은 가드가 거부하고 호출이 없다. 무장 안 됨에서도 `de_energize`와 안전 계획 실행은 된다.
3. 토큰은 지문 다이제스트가 바뀌거나, 안전 상태로, 연결 끊김, 어댑터 재시작, 유휴 한계 만료, 절전 입력이 오면 풀리고, 풀린 이유가 기록 줄에 있다. 변수만 바뀐 지문 밖의 입력으로는 풀리지 않는다. 어떤 효과에도 토큰이 없다.
4. 보호가 일부만 들어간 무장은 거부되고, 들어간 보호는 원래대로 되거나 조여지며, 그 사실이 기록에 있다.
5. 맞지 않는 허가(묶임, 만료, 워치독 없는 전원 역할에 플래그 없음, 개발 중 팩)는 이유와 함께 무장을 거부한다.
6. 주입한 시계로: 유휴·일시 정지 한계의 만료는 안전 순서와 무장 풀림이고, "유지"는 다시 세며 기록된다. 프로필의 더 큰 한계는 상수를 늘리지 않는다.
7. 사다리의 걸음이 접속점마다 고정된 차례로 오고(취소, T1, 어댑터 종료, safe-only 재시작, `device.safe`, T2, 알 수 없음), 한 접속점의 사다리 중에도 다른 접속점의 안전화가 병렬로 끝난다. 전원을 끊는 역할이 먼저다. 걸음마다 결함을 넣은 사례가 있다.
8. 무효화 사건 뒤의 `on`과 `clear_trip`은 `setpoint`를 다시 읽은 뒤에만 나간다.
9. 쓰기 너비가 영역을 넘는 `write32`, 정격 하한 아래의 값, 형식 규칙 밖 이미지의 `load`는 거부되고 호출이 없다. 레일 `min` 아래는 나가고 "정격 하한 미만"이 붙는다.
10. 놓는 동작을 선언한 energize 동작이 켠 것은 범위 끝과 실행 끝에 그 동작으로 내려가고 저장하는 안전 계획에 그 항목이 있다.
11. 제어를 잃음 입력을 계획의 모든 동작 자리에 넣어도 판정은 통과가 되지 않고, 연 채널은 모두 안전 줄이나 미확인 줄을 갖는다.
12. 기록을 쓸 수 없음 입력 뒤에 엔진은 기록 효과를 더 내지 않고 안전 순서를 마친다. 통전 기록부를 쓰지 못함의 답 뒤에는 그 energize 호출이 나가지 않는다.
13. `ProductUnverified` 팩의 드라이버 역할이 든 세션은 무장 전에 거부된다(I4의 엔진 몫). (조립 계획 OD-90으로 고침) 엔진은 접속점이 열린 뒤에야 세션 입력을 받으므로 "프로세스 시작 전"의 거부는 호스트(`hbs_link`의 접속점 띄우기, S3-N4l)의 몫이고 엔진의 거부는 둘째 울타리다.
14. S3-CS가 넣은 "인자를 단 `start`의 거부"가 그대로 선다(이 꾸러미는 그 시험을 바꾸지 않는다).
15. 이 크레이트에 단계 표지가 없다.

### S3-N3 `hbs_machine_store` (물결 2, 별도 검토)

1. 신뢰 기록의 항목이 같은 다이제스트면 `enabled`, 다르면 `changed`, 없으면 `not_enabled`다. 팩 파일 하나를 바꾸면 그 팩이 `changed`가 된다.
2. 두 프로세스가 같은 장비 키를 잠그면 둘째는 첫째의 세션 이름과 프로세스 신원을 든 `Busy`를 받는다. (조립 계획 OD-88로 고침) 첫째의 엔진과 기록된 어댑터가 모두 끝난 뒤에야(살아 있음 값이 모두 거짓) 둘째가 잠글 수 있다. 엔진만 끝나고 어댑터가 살아 있으면 여전히 `Busy`다.
3. 의도를 쓴 뒤 그 프로세스가 갑자기 끝나면(모의 충돌), 다음 `Station::open`의 생존 목록이 그 채널을 이름으로 든다(ACC-3.17). Job 째로 끝낸 경우도 같다(ACC-3.7의 기록부 몫).
4. 생존 목록의 고아 어댑터는 기록된 신원이 맞을 때만 끝나고(`hbs_rpc::end_recorded`), 신원이 다르면 그대로다. "포트를 쥔" 가짜가 끝난 뒤 그 포트가 열린다.
5. 모르는 판, 깨진 파일은 원문 발췌와 함께 오류이고 파일은 그대로다.
6. 제품이 뿌리를 짓는 곳은 `product_root` 하나다(훑기 시험). 시험은 이 PC의 저장 자리를 열지 않는다.
7. 허가와 적합성 결과는 저장한 값 그대로 읽힌다.
8. 이 크레이트에 단계 표지가 없다.

### S3-N4l `hbs_link`의 관문 몫 (물결 3, proto의 꾸러미. R-4가 지시서에 바라는 문장)

1. 살아 있는 연결에서 credit 알림이 `Flow` 칸이 차서 거절되면(읽지 않고 붙잡는 상대), 그 접속점은 사다리를 타고 안전화를 건너뛰지 않는다. 끝난 연결의 거절은 포트를 잃은 길이다. 두 경우가 상대의 일지와 기록으로 갈린다.
2. 보내는 것이 없는 역할(OD-64)은 사다리와 비상 길에서도 끝 상태 줄이 없다.
3. 장비 연결의 `reserve`는 `STREAM_BUDGET × STREAM_CREDIT`보다 작지 않고 컴파일 때 단언된다.
4. 어댑터를 끝내는 부름은 사다리의 한 자리에만 있다(훑기나 검토).

### S3-N5 `hbs_transport` 1부 (물결 4a, 전송 몫)

1. 메모리 짝과 루프백 TCP로 쓴 바이트가 상대에 그대로 닿고, 기한이 지나면 `Timeout`이며 다시 보내지 않는다.
2. `listen_loopback`은 127.0.0.1 밖에 묶이지 않는다.
3. 상대 주소로 이은 TCP가 상대의 끊음을 `Closed`로 알린다.
4. DLL 적재는 상대 경로와 검색을 거부하고, [OD-engine-35]의 시험 수단으로 적재와 이름 찾기를 본다.
5. 시리얼 열기의 코드는 있고, 시험은 이름의 꼴 검사까지다. "실장비 미검증"이 문서에 있다.
6. 이 크레이트에 단계 표지가 없다.

### S3-GATE 안전 관문 시험 묶음 (관문, 별도 검토)

맡는 에이전트는 S3-N2, S3-N4l의 에이전트가 아니다(조립 계획에서 규칙으로). 범위는 시험만이다(`crates/hbs_cli/tests/gate/**`, `crates/hbs_link/tests/gate/**`, 그리고 모듈을 잇는 정확한 파일 `crates/hbs_cli/tests/hbs_cli.rs`, `crates/hbs_link/tests/hbs_link.rs`와 `docs/interfaces/safety-gate.md`의 확인 칸, 조립 계획 7.4절). 제품 코드를 고치지 않는다: 시험이 실패하면 결함이고 수정 꾸러미가 된다.

1. ACC-3.1~3.7과 ACC-3.17이 `safety-gate.md`의 항목마다 이름 붙은 시험으로 닫힌다. 실제 `hbs.exe`와 `hbs-sim.exe`(시뮬레이터 세션)와 연습 세션(결함 상대 여럿)을 쓴다.
2. I1~I13과 Q1~Q7이 1.9절의 확인 칸대로 닫힌다. 각 항목에 시험 이름이나 검토 기록이 있다.
3. 관문의 모든 기록에서 판정은 결함이 든 실행에서 통과가 아니고, 연 채널은 모두 끝 상태 줄(확인됨이 아니면 그 낱말)을 갖는다(fold로 단언한다. 기준 기록을 새로 쓰지 않는다).
4. 어떤 시험도 COM 포트, HID, 벤더 DLL, 바깥 네트워크를 열지 않고, 이 PC의 저장 자리를 쓰지 않는다.

### S3-ON 관문을 통과한 커밋 (관문 뒤, 별도 검토)

1. `RunTarget::Bench`가 생기고 그 원천은 `bench`, 시계는 [OD-engine-25]의 답이다.
2. 벤치 세션은 연습 세션과 같은 규칙을 쓰고, 다른 것은 대상, 원천, 실제 드라이버와 주소뿐이다(차이를 적은 표가 문서에 있다).
3. (조립 계획 T-5, OD-39, OD-90으로 고침) 뿌리를 값으로 준 `hbs_cli`의 호스트 함수가 루프백 TCP 상대를 장비로 둔 벤치 설명을 스크래치 뿌리의 허가로 무장하고 돌린다(라이브러리 수준). 끝 상태가 확인되지 않으면 종료 4의 값이다. 같은 실행이 `--require verified`면 사전 점검에서 거부된다. 실제 `hbs.exe run --bench --arm`의 프로세스 시험은 저장에 쓰지 않는 길(사용법 오류, 쓰기 전의 거부)만 단언한다. 실제 `hbs.exe`가 시험 뿌리를 고를 길은 없다. 관문 시험은 그대로 통과한다. 다만 관문 시험은 연습 세션 위에서 돌았으므로, S3-ON이 더하는 벤치 파일에서 세션 짓기와 명령줄의 벤치 길은 관문 시험이 지나지 않은 몫이고 `safety-gate.md`와 단계 끝 목록에 이름 붙은 남는 것으로 적는다.
4. 그 전에 켜는 스위치나 우회로가 없었다는 것을 검토가 기록한다(HB-22, ACC-3.13의 둘째 절).

## 5. 넘겨받은 일의 자리

inv 5절과 16장 3.5절의 항목마다다. "다른 부분"은 이 부분이 닫지 않는 것이다.

| 항목 | 출처 | 닫는 곳 |
|---|---|---|
| 안전 동작이 아닌 동작이 켠 것(`debugger.power_on`) | inv 5 안전 1, 16장 3.5 | S3-CS(선언, std), 32a(규칙), S3-N2. [OD-engine-14] |
| B8 | inv 5 안전 2 | 31(`reserve`), R-4, S3-N1, S3-N4l. [OD-engine-6] |
| safety-1(안전 동사) | inv 5 안전 3 | S3-CS(규칙 하나), 32a, S3-N2. [OD-engine-13] |
| std 팩 검증 | inv 5 안전 4 | S3-CS(기대 표), 32a(엔진의 거부), 명령줄(proto). [OD-engine-18] |
| 가드 규칙의 벤치 재검토 | inv 5 안전 5 | 32a 1.2.4절, S3-C1의 별도 검토, S3-N2 |
| E3와 B16 (a)의 시계 | inv 5 안전 6 | 32a. [OD-engine-25] |
| 스트림 받기를 `hbs_link`로 옮김(OD-71) | inv 5 안전 7, 16장 #4 | 다른 부분(proto의 `hbs_link` 계약, S3-N4l). 이 부분은 R-4에 "2단계 기준이 바이트로 그대로"를 넣는다 |
| 원시 이진 이미지 | inv 5 안전 8 | S3-CS, 32a. [OD-engine-16] |
| 쓰기 너비 | inv 5 안전 9 | S3-CS, 32a. [OD-engine-15] |
| `min_from` | inv 5 안전 10 | S3-CS, 32a. [OD-engine-17] |
| `clear_trip`의 `requires_fresh` | inv 5 안전 11 | S3-CS(std 개정). S3-N2가 시험 |
| OD-64의 말 맞추기 | inv 5 안전 12 | 32a, R-4. [OD-engine-30] |
| credit 거절과 testkit 수단 | inv 5 안전 13 | 31, 32a, 47 넓힘, R-4. [OD-engine-31] |
| arch-3 | inv 5 계약 | 다른 부분(proto의 기록 몫 R10) |
| `device.event`의 모르는 멤버 기록 | inv 5 계약 | 다른 부분(계약 34) |
| 지령되지 않은 안전 항목의 stderr 이유를 기록에 | inv 5 계약 | 다른 부분(계약 34). 시뮬레이터의 몫은 1.5절의 EOF 줄과 겹치지 않게 R-7 |
| 파생 읽기, 필수 인수 안전 동작 | inv 5 계약 | 필수 인수: S3-CS의 규칙(I3)이 대신한다. 파생 읽기: [OD-engine-39] |
| 확인 읽기 원천의 타입 키 | inv 5 계약, 16장 #9 | [OD-engine-43] (권고: 4단계) |
| `sim.advance`의 아는 거절 낱말 | inv 5 계약, 16장 #27 | 32a. [OD-engine-27] |
| 벤치의 `Stream::at` | inv 5 계약 | 32a 1.2.3의 19 |
| 수준 스트림 소비자, 워터마크의 벤치 시계 | inv 5 계약(한계 1, 2) | 32a. [OD-engine-26], [OD-engine-25] |
| 테어다운 전체의 기한 | inv 5 계약, 16장 #1 | 32a. [OD-engine-24] |
| 벤더 동사의 선언 자리(OD-44 (c)) | inv 5 계약, 16장 #2 | 다른 부분(계약 34·35). 가드의 쓰임은 32a 1.2.4 |
| 사용자 팩 자리 | inv 5 계약 | PS(저장의 신뢰 상태), S3-CS(자리와 고르기). [OD-engine-12] |
| 입력 크기 한도 표 | inv 5 계약 | S3-CX 행 CX-a |
| 저장 구현 하나 | inv 5 계약 | S3-CX 행 CX-b |
| import 매핑 하나 | inv 5 계약 | S3-CX 행 CX-c. 팩 그룹 파일 고르기는 G 부분(R-9) |
| FX-5의 주소 검사를 gate로 | inv 5 계약, 16장 3.5 도구 일 1 | 주도 세션의 도구 일. 3단계 관문 앞에 권한다(벤치 파일 fixture가 주소를 처음 많이 갖는다) |
| 링크한 팩 폴더의 문제 줄 | inv 5 계약 | S3-CS 행 CS-b |
| `kind.rs`의 `unreachable!` | inv 5 계약 | 다른 부분이나 주도 세션(이 부분의 범위 밖. `hbs_script`를 고치는 3단계 꾸러미가 없으면 S3-CX에 한 줄로 넣을 수 있다) |
| 인자를 단 `start`의 거부 | inv 5 계약 | 32a, S3-CS 행 CS-a에 한 줄(3.3절) |
| 3단계 기록 계약(C6, C9 (a), 빈 구독 글, 노드 오류의 원인 줄) | inv 5 계약 | 다른 부분(proto R6~R9) |
| 목록 프로필의 절차 파일 | inv 5 계약 | 다른 부분(명령줄) |
| `.hbstudio\runs\`와 같은 `out`의 동시 쓰기 | inv 5 계약 | 다른 부분(proto R11, [OD-proto-8]) |
| `MAX_ADVANCE_STEPS`와 `MAX_ACTIVATIONS` | inv 5 계약(H44) | 1.5절의 7, S3-F1 |
| 3단계 G 계약의 여섯 줄 | inv 5 G 계약 | 다른 부분(G) |
| `FileResult`의 setup·teardown 줄, 첨부 대조 | inv 5 결과 계약 | 다른 부분(계약 36) |
| 도구 일 2(`stageEndCrates`에서 `hbs_cli` 빼기) | 16장 3.5 | 주도 세션(proto [OD-proto-30]) |
| 도구 일 3(invoke 길을 `hbs_link`에 가둠) | 16장 3.5 | 주도 세션, S3-N4l 병합 때(R-4) |
| 저장되지 않은 안전 계획이 무장을 막는지 | 16장 #5 | 32a. [OD-engine-23] |
| "제어 통로를 닫으면 쌍둥이가 안전해진다"의 관측 | 16장 #6 | 기록의 끝 상태 줄(엔진이 안전화한다), 그리고 엔진이 죽었을 때는 1.5절. [OD-engine-33] |
| 끝나지 않는 시뮬레이터 호스트 | 16장 #7 | [OD-engine-5] |
| PC 단위 저장을 시험이 `target\` 아래에 두는 법 | 16장 #24 | [OD-engine-8] |
| `hbs_transport` 1부의 DLL 적재 시험 | 16장 #23 | [OD-engine-35] |
| 결함 글의 계약 꾸러미 | 16장 #31 | S3-C1 행 c, d. [OD-engine-34] |
| 콘솔 제어, 절전, USB 다시 잡힘의 시험 | 16장 #33 | 32a(엔진 입력), proto [OD-proto-27](호스트). [OD-engine-36] |
| "기록을 쓸 수 없음"의 종료 경로 | 16장 #34 | 32a, S3-N2, 호스트(proto). [OD-engine-37] |
| 관문 열셋의 ACC 자리 | 16장 #25 | [OD-engine-38] |
| `hbs probe`의 실장비 길 | 16장 #37 | 다른 부분이 정한다(proto P-1). 전송 쪽 권고는 [OD-engine-42] |
| 무인 허가의 3단계 발급 | 16장 #12 | PS의 시험용 쓰기, 발급 길 없음([OD-proto-35] (a)). [OD-engine-10] |
| std 팩 라이선스 자리표시 | 16장 3.8 | 소유자, S3-CS 앞. [OD-engine-19] |

## 6. 다른 부분과의 접점

### 6.1 문서의 주인 (같은 때에 둘이 쓰지 않는다)

| 문서 | 이 부분이 쓰는 절 | 다른 부분 |
|---|---|---|
| `hbs_rpc.md` | 31과 33a(kick 칸) | proto는 쓰지 않는다([OD-proto-10] (a)) |
| `hbs_engine.md` | 32a 전부(제어 입력의 엔진 쪽 포함) | proto, 기록 몫, `hbs_debug`는 R로 요청한다 |
| `hbs_transport.md`, `hbs_machine_store.md`, `safety-gate.md` | 전부 | |
| `hbs_sim.md` | 결함 모드, EOF의 안전 계획 | proto가 시뮬레이터에 묶음 C를 더하면 같은 문서다. 차례를 정한다(R-5) |
| `hbs_testkit.md` | 12절 | proto가 대본 꼴을 더하면 같은 문서다(R-5) |
| `hbs_catalog.md`, `hbs_bench.md`, `hbs_files.md` | S3-CS, S3-CX의 절 | 계약 34·35(`hbs_bench`의 기술 파일 모델)와 겹친다(R-7) |
| `hbs_link.md` | 없음 | proto가 쓰고 R-4의 문장을 싣는다 |
| `hbs_cli.md` | 없음(S3-CX의 한 문장은 주도 세션이 범위를 나눈다) | proto |

### 6.2 요청과 맞출 것

| # | 상대 | 내용 |
|---|---|---|
| R-1 | proto | kick 칸(33a)의 글과 골격은 S3-C1 행 b가 쓰고 S3-N1이 구현한다([OD-proto-10] (a)에 맞춘다). `device.kick`의 뜻과 엔진이 언제 내는지는 32a([OD-engine-28]), 바이트는 33b |
| R-2 | proto | 제어 메시지(정지, 안전 상태로, 심장박동, 일시 정지가 들면 그것)와 엔진 입력의 대응표를 33c 문서가 32a의 입력 이름으로 적는다. 32a 행 e는 그 목록을 받은 뒤에 쓴다. `device.health`의 `status` 철자는 33b, 무장에서의 뜻은 32a([OD-proto-11]) |
| R-3 | proto | `hbs probe`는 장비를 드라이버 실행 파일로만 연다(설계 11장 규칙 3, reach). 탐침도 장비 잠금을 받는다(PS) |
| R-4 | proto(`hbs_link`) | `hbs_link.md`가 싣기를 바라는 문장: 어댑터와 시뮬레이터를 `SafeOnEof`로 띄움([OD-engine-5]), `terminate`는 사다리의 한 자리, `reserve` = 예산 이상과 컴파일 단언(B8), credit 거절 두 갈래(I13, [OD-engine-31]), 보내는 것이 없는 역할(I12, [OD-engine-30]), 사다리의 프로세스 몫(32a의 효과를 무엇으로 하는지), 통전 기록부와 잠금의 고리([OD-engine-29]: 호스트가 `hbs_cli`라 링크는 효과를 넘기기만 한다), 기록을 쓸 수 없음을 엔진에 알림, 연습 세션을 짓는 공개 표면이 제품 호출자를 갖지 않음(X-1). 4절 S3-N4l의 네 문장 |
| R-5 | proto | `hbs_sim.md`와 `hbs_testkit.md`를 두 부분의 행이 쓰면 차례를 둔다. 권고: 이 부분의 행 c·d가 먼저 |
| R-6 | proto(기록 몫) | 32a가 내는 기록 줄의 철자: 무장됨·거부·풀림(이유마다), 허가 id, job 확인 값, 사다리의 걸음, 접속점의 멈춤과 다시 띄움, 일시 정지와 창 안 정지의 이유, 통전 기록부를 쓰지 못함, 시뮬레이터 세션의 "무장 해당 없음", 연습 세션의 표시. 이 철자의 타입이 32a 행 e보다 먼저 병합되어야 한다(2단계 행 d3 → i1의 전례) |
| R-7 | 계약 34·35 | 벤더 동작의 선언 자리(OD-44 (c))가 가드의 허용 목록과 "제품이 정의하지 않은 동작"([OD-engine-22])에 닿는다. 지령되지 않은 안전 항목의 이유를 기록에 싣는 꼴을 시뮬레이터의 EOF 줄([OD-engine-33])과 맞춘다. `hbs_adapter`의 EOF 안전 계획과 시뮬레이터의 것은 시간의 뜻이 달라 구현이 둘이다(1.5절, [OD-engine-33]). 적합성 결과의 꼴은 PS가 저장한다([OD-proto-33]). 기술 파일의 `[sim]` 상대는 `hbs_transport::memory`와 `listen_loopback`을 쓴다 |
| R-8 | `hbs_debug` | 일시 정지는 엔진 입력이고 위치 모델의 "실행 중 위치"는 엔진의 기록 줄에서 읽는다. 디버그 요청의 "가드 토큰"(DEB-2)이 무장 토큰과 다른 것인지 그 계약이 적는다(무장 토큰은 엔진 밖으로 나가지 않는다, 1.2.3의 5) |
| R-9 | G | `hbs_workspace`가 신뢰 상태를 읽는 길([OD-engine-40]), 사용자 팩 자리(`PackPlaceInputs.user`), S3-CX의 저장 함수와 import 매핑을 쓰는 맞춤, 팩 그룹 파일 고르기의 함수 자리. 모델 계층은 `hbs_machine_store`를 읽기만 한다 |
| R-10 | 모든 부분 | 비계를 하나로 모을지([OD-engine-3]), 계약 번호([OD-engine-2]) |

### 6.3 부분 "proto"와 다른 권고 (주도 세션이 고른다)

- **벤치 길의 코드를 언제 쓰나.** [OD-proto-13] (a)는 "벤치 길(벤치 파일 적재, 벤치 사전 점검, 접속점마다 어댑터, 잠금, 허가로 무장)을 S3-ON이 `RunTarget::Bench`와 함께 쓴다"이다. 그대로면 관문 G5~G7과 G6의 무장 몫을 S3-ON 전에 시험할 기계가 없다. 이 부분의 권고([OD-engine-1] (a))는 둘로 가른다: 엔진의 무장·사다리·접속점 규칙, 호스팅의 여러 접속점, PC 단위 저장은 관문 앞에 있고 연습 세션으로 시험한다. 명령줄의 벤치 길(벤치 파일에서 세션을 짓는 것, `--bench --arm`)과 `RunTarget::Bench`는 S3-ON이 쓴다. P-1의 거부는 그대로 맞는다.

## 7. 열린 결정

"막는 것"은 답 없이 쓸 수 없는 행이나 꾸러미다. "ADR"은 설계의 문장을 좁히거나 바꾸므로 기록이 필요하다는 표시다.

| # | 물음 | 선택지와 영향 | 권고 | 막는 것 |
|---|---|---|---|---|
| OD-engine-1 | 관문이 벤치 모양의 기계를 무엇으로 모나(HB-22와 관문의 충돌) | (a) 엔진이 대상과 세션 모양을 따로 받고, 시험만 짓는 연습 세션(원천 `simulated`, 결함 상대와 쌍둥이, 접속점 여럿, 무장 있음)으로 무장·사다리·잠금을 본다. 제품의 시뮬레이션은 2단계 그대로. S3-ON은 `RunTarget::Bench`와 명령줄 길만 더한다. 영향: 관문이 벤치가 쓸 코드를 본다. 검토가 제품 호출자가 없는지 본다(X-1). (b) `RunTarget::Bench`를 일찍 더하고 명령줄만 거부: 병합된 문장(`hbs_engine.md` 2절, 16장 3.2 "Bench를 더하는 것이 그 커밋")과 HB-22의 스위치에 어긋난다. (c) 관문을 시뮬레이터 세션과 프로세스 없는 사례로만: G5의 "혼자", G7의 "포트를 쥔 고아"를 볼 수 없다 | (a). ADR(16장 3.2의 해석을 적는다) | 행 e, S3-N2, S3-GATE, proto [OD-proto-13] |
| OD-engine-2 | 계약 번호와 단위 | (a) 31, 32를 단위 32a(엔진), 32c(전송), 32b(호스팅, proto)로 적고, PC 단위 저장은 새 번호(51을 제안, 다른 부분의 번호와 함께 주도 세션이 한 번에). (b) PC 단위 저장도 32의 단위 | (a): PC 단위 저장은 프로토콜이 아니고 묶음 C와 함께 얼지 않는다 | 등록부만 |
| OD-engine-3 | 비계 | (a) 3단계 N 크레이트 일곱을 비계 꾸러미 S3-C0n 하나가, G 크레이트 여덟을 S3-C0g 하나가 빈 골격과 의존 줄로 들인다(1단계의 비계 전례). 그 뒤의 계약 꾸러미는 뿌리 매니페스트와 lock을 건드리지 않아 곁에 돈다. 의존 줄이 나중에 바뀌면 그 행이 lock을 잡는다. (b) 꾸러미마다 자기 크레이트를 들인다(16장 3.4): 매니페스트 차례가 다섯 번 직렬이다(16장 3.10의 위험) | (a) | S3-C1 행 a, 다른 부분의 비계 행 |
| OD-engine-4 | `SafeOnEof`와 감싼 Job | (a) 감싼 kill-on-close Job이 breakaway를 허용하면 벗어나 띄우고, 아니면 그 Job 안에 남는다. 무엇이 됐는지 `containment()`와 무장 기록이 말한다. (b) 벗어나지 않는다: CI가 Job째 끝내면 어댑터도 EOF 없이 죽는다. 둘째 물음, 자식이 스스로 끝났을 때 남은 자손: (i) 끝내고 기다린다(`OwnedTree`처럼. 포트를 쥔 손자를 남기지 않는다) (ii) 끝내지 않고 알린다 | (a)와 (i). 대체 경로가 아니라 정해진 규칙이고 결과가 기록에 보인다 | 행 b |
| OD-engine-5 | 시뮬레이터의 종료 정책(OD-18, 16장 #7) | (a) `Cooperative` 그대로, 끝나지 않으면 `sim_not_exited`만 적는다(프로세스가 남는다). (b) `SafeOnEof`로 띄우고, 끝나지 않으면 사다리의 "어댑터 종료"(T1 뒤)로 끝낸다. safe-only 재시작은 하지 않는다(세계가 사라졌다): 그 채널은 알 수 없음. 영향: HB-1의 "멈춘 어댑터를 끝내는 것은 사다리뿐"과 같은 길 | (b). ADR(OD-18을 바꾼다) | 행 b, d, R-4 |
| OD-engine-6 | B8의 `hbs_rpc` 몫 | (a) 호출자가 `DevicePolicy`에 `reserve`를 주고, 손실 허용 항목과 stderr는 그 칸을 쓰지 않는다. (b) 고정 상수(손실 허용 여유와 stderr 규칙을 상수로 공개)를 `hbs_link`가 단언: 지금 수로는 단언이 서지 않는다(F-3). (c) 손실 허용과 stderr를 다른 큐로: 받는 차례의 보장(29a)이 흔들린다 | (a) | 행 b, I2 |
| OD-engine-7 | 프로세스 신원과 고아 끝내기의 자리 | (a) `hbs_rpc`가 `ProcessStamp`와 `end_recorded`를 가진다(프로세스 규칙이 한 크레이트), 저장은 값만 적는다. (b) `hbs_machine_store`가 Win32로 한다: 프로세스 다루기가 둘로 갈린다. 실행 파일 경로를 함께 견줄지: 이름 찾기가 아니므로 넣을 수 있다 | (a), 생성 시각만으로(경로는 더하지 않는다) | 행 b, g |
| OD-engine-8 | 시험이 PC 단위 저장 자리를 쓰는 길(16장 #24) | (a) 뿌리를 값으로 받고 제품은 `product_root` 한 곳만 짓는다(훑기 시험). 저장을 쓰는 동작은 라이브러리 수준 시험(저장, 호스트 함수에 뿌리를 줌)으로 닫고, 실제 `hbs.exe`의 프로세스 시험은 저장을 읽기만 하는 길(시뮬레이션 실행의 신뢰 상태)에 머문다. 남는 것: 그 읽기가 이 PC의 신뢰 기록에 기대므로 fixture 팩을 이 PC에서 허용하면 시험이 보이게 실패한다(2단계 L-11 전례). (b) `hbs.exe`의 자리 선택(`--station`): 두 엔진이 다른 자리를 쓰면 잠금을 건너뛴다(안전 결함), AGENTS 4절. (c) 환경 변수: 금지 | (a). 남는 기계 의존을 결정 기록에 적는다 | 행 g, S3-N3, proto의 `pack enable` 시험 |
| OD-engine-9 | 저장 파일의 꼴과 모양의 집 | (a) JSON, 모양은 `hbs_machine_store`의 serde 구조체(전송 필드가 아니므로 `hbs_wire` 밖. 훑기는 문자열만 본다), 대장의 용도 더함. (b) `hbs_wire::station`: 설계 11장의 `hbs_wire` 목록에 없고 `hbs_wire.md`를 proto와 함께 쓴다. (c) TOML: 쓰기에 `toml_edit`의 `display` 기능이 든다(대장 변경) | (a) | 행 g |
| OD-engine-10 | 허가의 묶임 | (a) 안전 지문의 다이제스트와 벤치 이름, 프로필 이름, 장비 신원(선택으로 테스트 묶음 다이제스트). 변수를 바꿔도 허가가 산다(토큰과 같은 규칙). (b) 벤치 파일과 프로필 파일의 바이트 다이제스트: 주석 하나로 허가가 죽는다. (c) 이름만: 안전 항목이 바뀌어도 산다(위험). 발급 길은 [OD-proto-35] (a)를 따른다 | (a) | 행 e, g |
| OD-engine-11 | `개발 중` | (a) 3단계에 없다. 저장의 꼴에 자리도 두지 않는다(쓰지 않는 코드, AGENTS 10절). 5단계의 팩 관리자와 함께 온다. (b) 꼴과 읽기만 두고 쓰는 길 없음 | (a), [OD-proto-15] (a)와 같다 | 행 g |
| OD-engine-12 | 사용자 자리의 팩을 고르는 규칙 | (a) 사용자 자리의 팩은 프로젝트가 `hbstudio.toml`의 `[pack]`으로 고정한 것만 고려된다. 같은 id의 판이 여럿이면 고정이 고른다. 고정 없이 여럿이면 문제(FB-8). 영향: 시험 결과가 이 PC의 사용자 팩에 기대지 않는다. 사용자가 팩을 쓰려면 고정해야 한다. (b) 모든 사용자 팩이 제품·프로젝트 팩처럼 든다: 레지스트리 다이제스트가 이 PC에 따라 달라 모든 프로세스 시험이 기계에 기댄다. (c) 판이 여럿이면 가장 높은 판: 첫 일치 고르기(FB-8). 셋째 물음: 결정 57절의 3("사용자 팩 자리를 읽기 전에 인자를 단 `start` 거부")은 3.3절의 권고로 지킨다 | (a). ADR(설계 4장 "위치"를 좁힌다). 화면의 뜻이 바뀌므로 소유자에게 알린다 | S3-CS 행 CS-b, G |
| OD-engine-13 | safety-1과 디버거의 안전 위치(F-4) | (a) 규칙은 "역할에서 안전 동작의 효과가 `de_energize`이고 매개변수가 없다". std 개정에서 디버거 `halt`, `disconnect`를 `{ toward_safe = "de_energize", otherwise = "stimulate" }`로 바꾼다(릴레이와 같은 꼴). 그 위치를 고른 역할에서만 `de_energize`이고 다른 역할에서는 그대로 `stimulate`다. 설계 3장 표가 바뀐다. (b) 규칙을 "energize, setpoint, destructive, unguarded가 아님"으로 넓힌다: `stimulate`가 무장 없이 안전화에 쓰인다(HB-13의 "전원을 내리는 동작은 언제나 된다"를 넘는다). (c) 디버거를 규칙의 예외로: 예외 목록이 생긴다 | (a). ADR(설계 3장 표) | S3-CS |
| OD-engine-14 | I1: 안전 동작이 아닌 동작이 켠 것 | (a) 동작 키 하나(가칭 `released_by = "<동작>"`, 같은 그룹의 `de_energize` 동작)를 더한다. 쌍에 들지 않는 energize 동작은 그것이 있어야 받는다. 엔진은 범위 끝과 실행 끝에 그 동작으로 놓고, 저장하는 안전 계획에도 싣는다(엔진이 죽어도 어댑터가 내린다). std의 `power_on`에 `released_by = "power_off"`. (b) std에서 `target_power`를 뺀다(16.10절의 "그런 동작이 std 팩에서 없어지기 전"): 일반 규칙은 남아야 하므로 팩 타입의 같은 꼴은 여전히 막아야 한다. 디버거 드라이버(5단계)까지 기능이 없다 | (a). ADR(설계 3·7장) | S3-CS, 행 e |
| OD-engine-15 | I9: 쓰기 너비의 선언 | (a) `address` 매개변수의 키(가칭 `span = <바이트 수>`, 고정 너비). 가드는 `[addr, addr + span - 1]`이 영역 하나에 통째로 드는지 본다. `destructive` 동작의 `address` 인자에 `span`이 없으면 그 동작은 거부된다(fail-closed). (b) 동작 수준의 선언(`writes = { from = "addr", bytes = 4 }`): 인자 여럿이 한 쓰기를 이룰 때 쓸 수 있으나 3단계에 그런 동작이 없다. (c) 너비 없이 주소 하나만 본다(지금): 관문 항목이 닫히지 않는다 | (a) | S3-CS, 행 e |
| OD-engine-16 | I8: 알 수 없는 형식의 이미지 | (a) 원시 이진은 프로필의 `[image]` 항목이 형식을 이진으로 선언하고 `base`를 줄 때만 읽는다. 선언이 없으면 ELF와 Intel HEX를 내용으로 알아보고, 둘 다 아니면 거부(구간 없음, 이유 `format_unknown`). 선언한 형식과 내용이 어긋나면 거부. (b) 지금 규칙(`base`가 있으면 나머지는 이진): 깨진 ELF가 이진으로 읽힐 수 있다. (c) 어댑터에 엔진이 검사한 구간을 보내고 파일은 보내지 않는다: 프로토콜 변경(묶음 A의 `load` 인자) | (a). `s2_flash`의 ELF는 바뀌지 않는다 | S3-CS |
| OD-engine-17 | I10: 정격 하한 | (a) `intersect`가 `min_from`(묶음 또는 정격)을 준다. 정격 하한 아래의 값은 거부(장비가 낼 수 없는 값), 묶음(레일) `min` 아래는 허용하고 "정격 하한 미만"을 붙인다(설계 7장의 저전압 시험). (b) 둘 다 허용하고 적는다: 장비가 못 내는 값을 보낸다 | (a) | S3-CS, 행 e |
| OD-engine-18 | I4: std 팩 확인 | (a) `hbs_files`에 제품 팩의 기대 표(id, 판, 다이제스트)를 코드 상수로 두고 그 자기 시험이 `packs\std`와 견준다. 앱과 엔진이 같은 표를 써 상태가 같다(HB-20). (b) 설치 목록 파일: 설치 프로그램이 없는 3단계에서 그 파일을 누가 쓰는지 없다. `ProductUnverified`의 뜻: 프로세스 시작(그 팩의 드라이버)과 무장에 받지 않는다. 시뮬레이션 실행은 2단계처럼 받는다(팩 프로세스가 없다) | (a) | S3-CS, 행 e |
| OD-engine-19 | std 개정의 판과 재발행, 라이선스 | (a) std 판을 0.3.0으로 올리고 2단계 기준을 제자리에서 한 번 다시 낸다(X-5). 판 줄은 그대로. (b) 옛 std 사본을 `fixtures\s2\`에 얼려 2단계 기준을 그것에 묶는다(W-5): 제품 길의 시험이 두 std를 다뤄야 한다. 라이선스 `LicenseRef-hbstudio`는 자리표시이고 바이트가 바뀌는 김에 소유자의 답을 받는다 | (a). 라이선스는 S3-CS 앞에 소유자에게 묻는다 | S3-CS |
| OD-engine-20 | 안전 계획의 시작 지연, 사다리 T1·T2, 최악 시간(OD-33의 남은 몫) | (a) 시작 지연 = 안전 순서에서 앞선 장치들의 최악 안전화 시간의 합. 최악 시간 = 기술 파일·드라이버가 선언한 응답 기한(설계 ST-3의 첫 자리)과 엔진 상수(T1, T2)로 계산. T1·T2는 엔진 상수이고 기술 파일의 기한이 더 길면 그것. (b) 지연 0, 순서는 엔진이 `device.safe`를 차례로 보내는 것으로만: 엔진이 죽으면 순서가 사라진다(설계 7장 "그래서 엔진이 죽어도 어댑터가 역할의 안전 위치와 순서를 안다"에 어긋난다) | (a). 기술 파일의 기한을 어디서 읽는지는 계약 34·35(R-7) | 행 e |
| OD-engine-21 | 접속점 여럿과 동시에 걸린 교환 | (a) 실행 중에는 걸린 교환 하나. 안전화와 사다리 동안은 접속점마다 하나까지. 취소, kick, 통전 기록부 효과는 끝 효과가 아니다. 입력은 접속점의 차례와 상관없이 온다. (b) 모든 때 접속점마다 하나: 계획의 차례가 흔들린다. (c) 언제나 하나: 병렬 안전화가 없다(설계 7장에 어긋난다) | (a) | 행 e |
| OD-engine-22 | "제품이 정의하지 않은 동작"(HB-13) | (a) 확인된 제품 팩(`Product` 상태의 std)의 타입이 선언한 동작만 제품이 정의한 것이다. 그 밖(팩 타입의 동작, 벤더 동작, 확인되지 않은 std의 동작)은 선언과 상관없이 `energize` 이상으로 무장을 요구한다. 안전 계획의 실행(`device.safe`)은 호출이 아니므로 언제나 된다. (b) std의 이름으로 가른다: 확인 없이 이름을 믿는다 | (a) | 행 e |
| OD-engine-23 | 저장되지 않은 안전 계획(16장 #5) | (a) 연습·벤치 세션에서 안전 계획 저장이 `done`이 아닌 장치가 있으면 무장을 거부한다. 무장 뒤 보유가 바뀌어 다시 저장하지 못하면 그 장치의 energize 호출을 보내지 않고 안전 순서. 시뮬레이터 세션은 2단계 그대로. (b) 경고만 | (a) | 행 e |
| OD-engine-24 | teardown 전체의 기한(OD-59) | (a) 엔진 상수 하나(범위의 teardown마다). 넘으면 남은 노드를 돌리지 않고 정리 실패, 끝 안전화는 언제나 한다. 시뮬레이터 세션에도 선다(가상 시간이라 닿기 어렵다). (b) 프로필의 새 키: 설계 ST-3의 "DUT 프로필의 한계 시간"에 들지만 스키마 변경. (c) 두지 않는다: 호출마다의 기한만. 설계 6.7절 "기한이 있다"에 어긋난다 | (a) | 행 e |
| OD-engine-25 | 벤치 시계의 대응(E3, B16 (a), I6) | (a) 벤치·연습 세션의 엔진 시계는 호스트의 단조 카운터(`engine`)다. 제품 어댑터 런타임(`hbs_adapter`)으로 도는 제품 실행 파일이 같은 카운터로 찍은 시각(그 어댑터가 `initialize`에서 그렇다고 말하고, 호스트가 설치 목록으로 그 실행 파일을 안다)만 엔진 시계로 옮기고, E3과 B16 (a)는 그 시각에만 선다. 그 밖(팩의 코드 어댑터, 장비 시계)은 기록만 하고 세지 않는다. (b) 벤치에서는 어댑터 시각을 결코 쓰지 않는다: 벤치의 모든 부재 판정이 판정 불가가 된다. 철자를 더해야 하면(어댑터가 찍은 엔진 시계를 가를 낱말) 기록 몫(R-6) | (a). 연습 세션에서는 결함 상대의 시각을 세지 않는다(제품 런타임이 아니다) | 행 e, 계약 34 |
| OD-engine-26 | 레벨 스트림의 소비자(한계 1) | (a) 3단계에도 레벨은 폴링이다. 3단계에 텔레메트리를 내는 드라이버도 쌍둥이도 없다. 한계 1은 "4단계 이후, 그것을 내는 드라이버와 함께"로 다시 적는다. (b) `supply.telemetry`를 3단계에 판정: 시나리오가 없다 | (a) | 행 e(문장만) |
| OD-engine-27 | `sim.advance`의 아는 거절(16장 #27) | (a) 나누지 않는다. 벤치 실행에는 `sim.advance`가 없다. 시뮬레이터 세션은 2단계의 읽기 그대로(포트를 잃음, `not_understood`). 항목을 "해당 없음"으로 닫는다. (b) 새 낱말: 동결된 바이트가 바뀐다 | (a) | 없음 |
| OD-engine-28 | kick의 길 | (a) kick은 엔진의 효과이고 엔진이 깨움 입력에서 낸다. 호스트는 독립 타이머로 kick을 보내지 않는다(엔진의 고리가 멈추면 kick도 멈춰야 계측기 워치독이 동작한다). 타입의 `watchdog.kick` 동작은 사람이 부를 수 있는 동작으로 남고, `device.kick`은 어댑터가 그 장비의 워치독을 차는 길이다. (b) 링크의 접속점 스레드가 주기로 보낸다: 엔진이 멈춰도 kick이 가 워치독이 쓸모없다 | (a). 둘의 관계를 계약 34가 어댑터 쪽에서 적는다(R-7) | 행 e, R-1 |
| OD-engine-29 | 통전 기록부와 잠금의 고리 | (a) 엔진이 의도·지움 효과를 내고, 호스트(`hbs_cli`, PC 단위 저장에 닿는 유일한 호스트)가 쓰고 답한다. 링크는 효과를 넘기기만 한다(`hbs_link`는 `hbs_machine_store`에 닿지 못한다, F-8). 잠금은 세션을 열기 전에 호스트가 건다. (b) 링크가 콜백으로: 층의 줄이 바뀐다 | (a) | 행 e, R-4 |
| OD-engine-30 | I12: 보내는 것이 없는 역할의 말 맞추기 | (a) 사다리와 비상 길도 엔진의 규칙(16.12절)을 따른다: 그 역할에는 끝 상태 줄이 없다. `device.safe`는 장치마다 보내도 되지만(답의 채널이 비어 있다) 그 답으로 끝 상태를 짓지 않는다. (b) 그런 장치에는 `device.safe`도 보내지 않는다: 같은 접속점의 다른 장치와 갈려 호스트가 역할을 알아야 한다 | (a) | 행 e, R-4 |
| OD-engine-31 | I13: credit 거절의 두 갈래 | (a) 끝난 연결(`Closed`)은 포트를 잃음. 살아 있는 연결의 `QueueFull`(그 어댑터가 stdin을 읽지 않는다)은 그 접속점의 멈춤으로 사다리를 탄다. 어느 쪽도 안전화를 건너뛰지 않는다. (b) 둘 다 포트를 잃음(지금): 관문 항목이 닫히지 않는다 | (a) | 행 e, R-4 |
| OD-engine-32 | 시뮬레이터의 결함을 켜는 길 | (a) `hbs_simhost`의 시험 전용 실행 파일 하나(가칭 `hbs-sim-faults.exe`): 제품 호스트와 같은 코드에 결함 계획을 자기 옆 파일(`<실행 파일>.faults`)에서 읽고, EOF의 안전 계획 줄을 옆 일지에도 쓴다. 시험이 그것을 설치 배치에 `hbs-sim.exe`의 이름으로 놓는다(재생 상대의 전례). 제품 설치에는 들지 않는다. (b) `hbs-sim.exe`의 숨은 인자: 제품 실행 파일의 명령줄 인자가 늘고 `hbs.exe`가 그것을 줄 수 없어 시험이 `hbs.exe`를 거치지 못한다. (c) 시뮬레이션 모델의 키: 프로젝트 문서에 결함이 들어간다(제품 기능, 설계 변경) | (a). 보호 항목 `crates/hbs_simhost/Cargo.toml`, `layers.json`의 `testBins` | 행 d, S3-F1 |
| OD-engine-33 | 시뮬레이터의 EOF 안전 계획과 그 관측(16장 #6) | (a) stdin이 끝나면 저장된 계획을 실행하고 항목마다 stderr에 정해진 꼴의 한 줄(계약의 일부가 된다), 0으로 끝난다. 시험은 `run_bounded`로 직접 띄워 stderr를 본다. 엔진을 죽이는 끝에서 끝 시험은 (a)의 결함 실행 파일이 옆 일지에도 쓰는 줄로 본다(부모가 죽어 stderr를 받을 이가 없다). 시간의 뜻이 가상이라 `hbs_adapter`의 실제 시간 런타임과 구현이 둘이다(R-7). (b) 실행 폴더에 보고 파일: 시뮬레이터가 파일을 쓰게 되고 실행 폴더의 꼴(기록 몫)이 바뀐다. (c) `hbs_adapter`를 받아 쓰기: S3-N5 뒤로 밀린다 | (a) | 행 d, S3-F1, S3-GATE |
| OD-engine-34 | 결함 글을 쓰는 계약 꾸러미(16장 #31) | (a) S3-C1 행 c(47), 행 d(24·44). 2부로 일찍 병합해 S3-F1이 S3-N2보다 먼저 시작한다. (b) S3-C3(계약 34·35의 꾸러미) | (a) | 행 c, d |
| OD-engine-35 | DLL 적재의 시험(16장 #23) | (a) Windows 시스템 폴더의 DLL 하나(`GetSystemDirectoryW`로 얻은 절대 경로의 `kernel32.dll`)로 적재와 이름 찾기만 본다. 벤더 DLL이 아니다. (b) `hbs_testkit`이 대역 DLL을 짓는다(설계 11장의 목록): 매니페스트가 바뀌고 5단계 계약 40의 일이다. (c) 3단계에 시험하지 않는다 | (a). 3단계의 DLL 적재에는 제품 호출자가 없을 수 있다(TRACE32는 5단계): 그러면 1부에서 빼고 5단계로 미룰지 주도 세션이 정한다(쓰지 않는 코드) | 행 f, S3-N5 |
| OD-engine-36 | 콘솔 제어, 절전, USB 다시 잡힘의 시험(16장 #33) | (a) 엔진 쪽은 입력 주입(프로세스 없음), 호스트 쪽은 OS 사건을 엔진 입력으로 옮기는 함수에 주입([OD-proto-27] (a)). USB 다시 잡힘은 어댑터의 알림이 오는 꼴이 없어(묶음 C에 없음) 엔진 입력까지만. 실제 계기는 "자동 시험으로 확인할 수 없음"으로 남긴다. (b) `GenerateConsoleCtrlEvent` 같은 실제 신호: 시험 프로세스 무리에 닿는다 | (a) | 행 e |
| OD-engine-37 | 기록을 쓸 수 없음(16장 #34의 일부) | (a) 엔진 쪽(입력과 동작)은 S3-N2, 쓰기 실패를 알아보고 입력을 넣고 종료 4는 호스트(proto의 S3-N4e와 `hbs_cli`). (b) 기록 몫의 꾸러미(S3-N4r) | (a) | 행 e |
| OD-engine-38 | 관문 항목의 ACC 자리와 관문 목록 문서(16장 #25) | (a) I1~I13을 ACC-3.18 이후 항목으로 더하고 req 4장 427행과 12장 관문 목록을 같은 변경에서 넓힌다(주도 세션). 관문의 계약 쪽 목록은 새 `docs\interfaces\safety-gate.md`(행 h)이고 S3-GATE가 그것을 읽는다. (b) ACC 없이 S3-GATE의 보고서로: 수용 체크리스트에 자리가 없다 | (a) | 행 h, 주도 세션 |
| OD-engine-39 | 파생 읽기(3단계 엔진의 적힌 한계) | (a) 3단계에도 읽지 않는다. std와 예제는 그것을 쓰지 않는다(`console.number`를 쓰는 테스트가 없다). 한계를 4단계 이후로 다시 적는다. (b) 3단계에 엔진이 사건 읽기에서 계산: 템플릿 없는 무늬 맞춤의 규칙이 새로 든다 | (a) | 행 e(문장만) |
| OD-engine-40 | 앱이 신뢰 상태를 읽는 길 | (a) `hbs_workspace`가 `hbs_machine_store`에 의존해 읽기만 한다(`layers.json`의 줄 하나, G 비계가 넣는다. 그 크레이트에 장비·통신 코드가 없어 HB-19에 닿지 않는다). (b) 엔진 클라이언트로 묻는다: 엔진을 띄우기 전에는 레지스트리를 지을 수 없다. (c) `hbs_files`가 신뢰 기록을 읽는다: 저장의 꼴이 두 크레이트에 갈린다 | (a) | G, 행 g |
| OD-engine-41 | S3-CX의 차선과 범위 | (a) gpui가 빌드되는 worktree에서 꾸러미 하나(S2-CX 전례). 문서의 문장은 그 범위에서 고친다(주도 세션이 proto·G와 겹치지 않게 정한다). 둘째 물음, 사슬의 층이 깨진 때의 기준: 작업공간의 답(모든 층의 진단)을 기준으로 한다. (b) N(`hbs_files`, `hbs_cli`)과 G(`hbs_workspace`) 둘로: 한 함수의 두 하류가 다른 물결에 갈린다 | (a) | S3-CX |
| OD-engine-42 | `hbs probe`의 장비 길, 전송 쪽(16장 #37) | (a) 장비를 여는 길(COM 열기, TRACE32 적재)은 S3-ON과 함께 또는 뒤에 병합한다(proto P-1의 거부가 그 전까지 선다). 전송 크레이트의 시리얼 열기는 관문 전에도 코드로 있지만 사람이 준 주소로 부르는 제품 길이 없다(X-1). TRACE32 상태 읽기는 5단계 `hbs_driver_t32`의 지식이라 그때까지 탐침에서 뺀다. (b) 관문 전에 병합: HB-22 | (a). ADR(16장 #37이 그렇게 요구한다) | 다른 부분, S3-ON |
| OD-engine-43 | 확인 읽기 원천의 타입 키(16장 #9) | (a) 4단계: 3단계에는 되읽기 그룹을 가진 벤치 드라이버가 없다. C1(더 엄격한 읽기)이 그대로 선다. (b) 3단계의 S3-CS: 소비자 없는 키 | (a) | 없음 |
| OD-engine-44 | 시리얼 주소의 꼴 | (a) 3단계는 `serial:COMn`만. USB 장비의 제조사·제품·시리얼이나 포트 위치로 적는 주소(설계 4장, TYP-8)는 그것을 COM 번호로 푸는 일(장치 열거)이 시리얼 전체(4단계 2부)라 4단계에 더한다. 정규화: 대소문자와 `\\.\` 앞머리를 같게. (b) 3단계에 USB 꼴을 문법만 받고 열기에서 거부: 쓸 수 없는 꼴 | (a) | S3-CS, 행 f |

- **행 a 앞에 답할 것**: OD-engine-2, 3. **행 b 앞**: 4, 5, 6, 7. **행 d 앞**: 32, 33, 34. **행 e 앞**: 1, 10, 13, 14, 15, 17, 18, 20~25, 28~31, 36, 37. **행 g 앞**: 8, 9, 11, 40. **S3-CS 앞**: 12, 13, 14, 15, 16, 17, 18, 19, 44. **S3-CX 앞**: 41.
- **ADR이 필요한 것**: OD-engine-1, 5, 12, 13, 14, 42. 그리고 OD-engine-16(설계 7장 "읽지 못하는 형식은 거부한다"의 읽기를 좁힌다)과 OD-engine-20(설계 7장 안전 계획의 지연 규칙)을 같은 기록에 둘 수 있다.
- **소유자에게**: std 팩 라이선스(OD-engine-19). OD-engine-12는 화면의 뜻이 바뀌므로 알린다(lead.md 13절에 따라 주도 세션이 묻는지 정한다). O2, O3, O5는 권장값을 쓴다(설계 15장): 이 계획의 무장 한 번(O2 (a)), 허가(O3 (a)), 섞인 실행 없음(O5 (a), 연습 세션도 모두 가짜다).

# 접점 21 (명령줄 부분): `hbs run … --simulated`, 엔진 호스트, 결과 줄 (`hbs_cli`), 계약 50과 29f가 넓힘

계약 21의 설명 문서 가운데 명령줄 부분(`hbs_cli`)이다. 엔진의 경계, 가드, `CheckedCall`은 같은 계약의 엔진 부분 [`hbs_engine.md`](hbs_engine.md)가 적는다. 코드는 `crates/hbs_cli/`에 있다. 이 크레이트에는 fixture 모듈이 없다.

- 크레이트: `hbs_cli`. 실행 파일 계층이다. 라이브러리 하나와 실행 파일 `hbs`(`hbs.exe`) 하나. 순수 크레이트 전부(`hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record`, `hbs_engine`)와 `hbs_rpc`, `hbs_wire`, `hbs_files`, `hbs_run_store`, 외부 크레이트 `futures`(`executor` 없이)에 의존한다. 시험에서만 `hbs_testkit`과 `hbs_record`의 fixture를 쓴다.
- 하는 일: 명령줄을 읽고, 저장된 입력 파일을 경로로 받아 바이트를 스스로 읽고 다이제스트를 계산하고(입력을 넘기는 규칙, 설계 7장, I9, HB-20), 계획을 짓고, 실행 폴더에 입력과 기록을 쓰고, `hbs-sim.exe`를 띄워 엔진을 몰고, 기록을 다시 읽어 접은 결과를 보이고, 그 결과의 종료 코드로 끝난다.
- 하지 않는 일: 판정하지 않는다(엔진). 기록을 접는 규칙을 갖지 않는다(`hbs_record::fold`, `exit_code`). 전송 필드 이름을 모른다(`hbs_wire`). 환경 변수와 설정을 읽지 않는다. 옆의 `hbs-sim.exe` 말고는 아무것도 띄우지 않고, 띄운 것을 죽이지 않는다.
- 사용자가 보는 글: `hbs run`이 보일 수 있는 모든 사용법, 적재, 복호, 저장 오류의 한국어 글은 이 문서의 8절이 가진다(꾸러미 S1-C 결정 6절 5번과 23번). `hbs fmt`의 글은 8.1절과 19.8절, `hbs check`, `hbs plan`과 2단계 적재의 글은 20.9절, 스트림을 받는 호스트의 글은 21.5절과 21.6절이 가진다. 아래 크레이트의 오류 열거에는 `Display`가 없고, CLI가 오류 값을 8절의 표에 대응시킨다. 그 밖의 어디도 오류 값을 사용자에게 출력하지 않는다.
- 상태: 1단계의 표면은 구현되었다(구현 꾸러미 S1-15, ACC-1.6. 별도 검토 뒤 수정 회차 하나). 3~11절과 19절은 그대로 동작한다. 계약 50의 적재기와 `hbs check`, `hbs plan`(20.3절의 `check`와 `plan`, 20.4절의 A0~A10, 20.5절, 20.6절, 20.9절)은 구현되었다(구현 꾸러미 S2-N16a, 20.17절과 20.18절). 계약 50의 `run`(20.3절의 `run`, 20.4절의 A11·A12, 20.7절, 20.8절)과 11.3절의 2단계 열기는 구현되었다(구현 꾸러미 S2-N16b 행 r1, 20.19절): `run`은 그 적재기로 읽고 1단계의 적재 길(6.1절의 1~6, `Install::type_files`)은 없다. 단위 29f의 스트림을 받는 호스트(21절, 11.3절의 묶음 B 행)는 구현되었다(구현 꾸러미 S2-N16b 행 r2, 21.9절): `src/intake.rs`가 받기(받는 분류, 구독 표, `device.event`의 읽기)를, `src/link.rs`가 교환과 사건의 차례와 credit을, `src/session.rs`가 효과와 중단 길을 맡는다. 부록 C 3.6절의 프로세스 시나리오와 20.14절의 S2-N16b 행은 닫혔다(구현 꾸러미 S2-N16b 행 r3, 21.10절). 별도 검토 뒤 수정 회차 하나가 있었다(꾸러미 S2-C 결정 51절, 21.9절의 행 r1 소절과 21.11절): 그 회차부터 이 크레이트의 시험은 물러난 1단계 기준(`fixtures/README.md` 덧붙임 5)도, 제품 팩 자리의 파일 경로(`packs/std/`와 옮겨 둔 자리, 덧붙임 1)도 읽지 않는다. 행 r3까지는 `src/link.rs`의 표 시험이 1단계 바이트의 `packs/std/types/supply.type.toml`을 읽었다(21.10절의 1). 22절의 미구현 팩·벤치 명령에만 단계 골격이 남으며 각 구현 물결이 없앤다.
- 계약 50: 2단계의 명령줄과 적재의 계약이다(꾸러미 S2-C 결정 2절, 계획의 "contract 48"). `hbs fmt`는 19절이고 구현 꾸러미 S2-N5가 구현했다(19.6절). 나머지(`check`, `plan`, 테스트 파일 여럿, `--test`, `--tag`, 팩 자리에서 짓는 적재, 기록 머리의 2단계 멤버, 새 오류의 글)는 20절이다(계약 행 i3, 꾸러미 S2-C3. 구현은 S2-N16a, S2-N16b). 계약 29의 단위 29f(스트림을 받는 호스트)는 21절과 11.3절이다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 명령줄 `hbs run <테스트…> --dut <파일> --simulated … --out <폴더>`, 종료 코드 0~4와 그 순서, 4가 다른 코드보다 먼저다 | 설계 7장 "명령줄" |
| 실행은 저장된 파일로만 한다. 엔진 프로세스가 바이트를 읽어 다이제스트를 대조한다. 테스트 바이트는 제어 통로로 가지 않는다 | 설계 7장 "프로세스 모델". `quality-rules.md` I9, HB-20 |
| 호스트는 스레드를 쓰고 `hbs_rpc`의 future를 호출 스레드에서 기다린다. 비동기 런타임은 없다 | 설계 7장. `hbs_rpc.md` "기한 있는 대기" |
| 시뮬레이션 세션: 호스트가 띄운 `hbs-sim.exe` 하나, 시간은 가상이고 엔진이 소유한다, 시뮬레이터의 생존은 실제 시간 한도로 본다, 모델이 없으면 "DUT 모델 없음" | 설계 7장 "시뮬레이션과 사전 점검" |
| 기록 폴더, `inputs\`의 내용 주소, 결과는 기록의 투영이다, 꼬리가 없으면 미완이다 | 설계 7장 "기록". `hbs_run_store.md` |
| 진단의 꼴 `파일:줄:칸`, 고정된 종류 이름, "풀리지 않음" | 설계 6.9절 |
| 단계 라벨과 판정 낱말은 고정 어휘다. 판정 낱말은 단계 라벨과 함께 보인다. 판정 없음은 통과가 아니다 | `spec/ux.md` 3절. 설계 6.7절. ADR 0024 C. `quality-rules.md` ER-8 |
| 사용자에게 보이는 오류는 파일, 줄, 칸과 원문 발췌를 담는다. 다른 것은 다르게 보인다. 오류를 삼키지 않는다 | `quality-rules.md` ER-2, ER-3, ER-4 |
| 모르는 것은 값이다. 알아듣지 못한 응답은 알 수 없음이고 원문을 남긴다 | 설계 1장의 정직성 규칙. FB-1, FB-2, FB-5, I7 |
| 장비 링크는 가드가 만든 `CheckedCall`만 받는다 | 설계 7장 "가드와 한계". I12, HB-11 |
| 한글과 공백이 든 경로 | `quality-rules.md` WU-4 |
| 시간 한계는 엔진 상수이고 이유를 적는다 | `quality-rules.md` ST-3 |
| 공개 표면, `run`의 순서, 연결 모듈, 응답 대응표, 1단계 가드 표, ACC-1.6 | 꾸러미 S1-C 계획 1.1절, 계약 21 |
| 설치 배치(OD-7), 사전 점검 거부는 종료 2이고 기록이 남는다(OD-8), 끝 안전화(OD-9), 정리 실패(OD-14, 결정 2절 1번), `Cooperative`(OD-18, 결정 2절 2번), 사용법·적재 오류와 stdout의 꼴(OD-26), 실행의 고장(OD-31), 시뮬레이션 실행의 끝 상태와 종료 코드(OD-34), 재생 상대(OD-36), 상수(OD-40), 모르는 철자와 필드(OD-41), 뒤 계약의 선택(OD-42) | 꾸러미 S1-C의 결정(`decisions.md`) |
| 엔진의 입력과 효과, 호출 번호, 포트를 잃음 | `hbs_engine.md` 4절, 5.8절, 15절의 10 |
| 묶음 A의 메시지, 시뮬레이션 세션의 모양, 가상 시간 규약 | `hbs_wire.md` 3절, 6절, 7절 |
| 기록 줄의 꼴, 호스트가 쓰는 자세한 것의 `kind` | `hbs_record.md` 4절, 5.4절 |
| `hbs-sim.exe`의 인자 | 꾸러미 S1-C 계획 계약 44(OD-6). 규범은 계약 44의 호스트 부분(`hbs_sim.md`)이다 |
| 20절 계약 50의 나머지(`check`, `plan`, 테스트 파일 여럿, 선택, 2단계의 적재, 머리, 글), 21절과 11.3절 계약 29f | 20.1절과 21.1절의 표 |
| 19절 `hbs fmt`: 꼴, 저장 규칙, `--check`, 종료 코드, 거절된 파일의 진단, 표준 표기를 바꾸는 선택이 없음, S2-N5의 수용 | 꾸러미 S2-C 계획 1.1절, 4절의 계약 48(결정 2절의 계약 50), 5절, 7.2절의 S2-N5, 부록 A 5절. 설계 6.3절 "표준 표기", 7장 "명령줄". `requirements.md` HBT-12, ACC-2.1. `quality-rules.md` ER-7, ST-8, WU-4 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 18절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 19절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Digest`, `Name`, `TypeName`은 `hbs_schema`, `RunTarget`과 `EngineError`는 `hbs_engine`, `ExitCode`와 `FoldError`는 `hbs_record`, `TextError`는 `hbs_text`, `InputError`, `TomlError`, `ChainError`, `FindProjectError`는 `hbs_files`, `Selection`은 `hbs_plan`, `RegistryError`는 `hbs_catalog`, `StoreError`는 `hbs_run_store`, `WireError`는 `hbs_wire`의 것이다.

```rust
pub struct InputRef { pub path: PathBuf, pub expected: Option<Digest> }
pub struct RunRequest { pub tests: Vec<InputRef>, pub dut: InputRef, pub target: RunTarget, pub out: PathBuf,
    pub selection: Selection }                                                  // 50: selection(20.2절)
#[non_exhaustive] pub enum Command { Run(RunRequest), Fmt(FmtRequest), Check(CheckRequest), Plan(PlanRequest) }
pub enum UsageError { NotUnicode { argument: OsString }, Unknown { argument: OsString }, Missing { option: &'static str },
    Repeated { option: &'static str }, NotSupportedYet { option: &'static str }, NotHbt { argument: OsString },
    NotAName { option: &'static str, argument: OsString } }                     // 50: NotAName(20.2절)
pub fn parse_args(args: &[OsString]) -> Result<Command, UsageError>;
// FmtRequest, FmtCode, fmt: 19.1절
// CheckRequest, PlanRequest, CheckCode, check, plan, Install::packs, STREAM_CREDIT, STREAM_BUDGET,
// LOG_LINES_MAX, TYPE_INPUTS_MAX: 20.2절
// EachProfile, Command::RunProfiles, Command::CheckProfiles, run_profiles, check_profiles: 20.3.1절,
// 20.5.3절, 20.7.1절. CheckBenchRequest, Command::CheckBench, check_bench: 20.5.2절 (FX-PROF)

pub struct Install { /* 비공개 */ }
impl Install {
    pub fn beside(executable: &Path) -> Install;                                    // OD-7의 배치. 생성자는 이것뿐
    pub fn sim_host(&self) -> &Path;
}

pub struct HostLimits { pub sim_reply: Duration, pub reap: Duration }               // + Copy
impl HostLimits { pub const PRODUCT: HostLimits; }                                  // 5절
pub const CALL_DEADLINE_MS: u64;                                                    // 5절

pub enum CliError { TestCount { count: usize }, NotUnicode { path: PathBuf }, OutPath { path: PathBuf, detail: String },
    Input(InputError), Text { path: PathBuf, error: TextError }, Toml { path: PathBuf, error: TomlError },
    Decode { path: PathBuf }, Store(StoreError), Engine(EngineError), Fold(FoldError),
    Output { detail: String, code: ExitCode },
    AbsolutePath { path: PathBuf, detail: String }, Project { path: PathBuf, error: FindProjectError },
    ProjectsDiffer { first: PathBuf, other: PathBuf }, Chain(ChainError), TooManyTypes { count: usize },
    RoleTypeMissing { role: Name, type_name: TypeName }, RoleTypeAmbiguous { role: Name, type_name: TypeName },
    Units(WireError) }                                                          // 50: 뒤의 여덟(20.2절)
impl CliError { pub fn exit_code(&self) -> ExitCode; }                              // 6.2절

pub fn run(request: &RunRequest, install: &Install, limits: &HostLimits, tool_version: &str,
    out: &mut dyn Write, err: &mut dyn Write) -> Result<ExitCode, CliError>;
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `InputRef` | 저장된 입력 파일 하나: 경로와, 호출자가 알면 그 바이트가 가져야 할 다이제스트 | `expected`가 있으면 엔진 프로세스가 읽은 바이트와 대조한다(`hbs_files::read_input`). 명령줄에서 온 요청은 언제나 `None`이다(3절) |
| `RunRequest` | `hbs run` 한 번 | `tests`는 하나 이상이다(아니면 `TestCount`, 20.4절의 A0). `target`은 `RunTarget::Simulated`뿐이다. `selection`은 쓴 그대로이고 빈 선택은 모든 테스트를 고른다(20.2절) |
| `Command` | `hbs.exe`의 명령 | `run`, `fmt`(19절), `check`, `plan`(20절)이다. `parse_args`는 넷을 다 만든다(`check`와 `plan`은 S2-N16a부터, 20.3절). `#[non_exhaustive]`: 뒤 계약(OD-42)이 넓힌다 |
| `UsageError` | 인자가 이 단계의 명령이 아니다 | `option`의 철자는 3.3절과 19.1절의 것이다. 유니코드가 아닌 인자는 `NotUnicode`다. `NotHbt`는 `fmt`의 것이다(19.1절). `NotAName`은 계약 50의 `--tag`의 것이다(20.3절). 사용자 글은 8.1절 |
| `Install` | `hbs.exe` 옆의 `hbs-sim.exe`와 제품 팩 자리 | 4절. 경로를 지을 뿐 있는지 보지 않는다 |
| `HostLimits` | 시뮬레이터의 생존만 묶는 실제 시간 한도 | 시험 시간과 상관없다(시험 시간은 가상이다). 시험은 짧은 한도를 줄 수 있다 |
| `CALL_DEADLINE_MS` | 엔진이 모든 호출에 붙이는 `deadline_ms` | 기준 대화록이 고정한다 |
| `CliError` | `run`이 접은 결과를 보이지 못하고 멈춘 까닭(계약 50의 `check`, `plan`도 같다) | `run`은 이것을 돌려주기 전에 그 메시지(8절)를 `err`에 이미 썼다. 호출자는 `exit_code`로 종료 코드만 얻는다. `Output`만은 기록을 다시 읽어 접은 뒤의 오류이고 그 fold의 종료 코드(`code`)를 지닌다 |

- 이 크레이트의 타입에는 `Display`가 없다. 사용자가 보는 글은 8절과 19.8절, 20.9절의 표다. 실행 파일이 쓰는 글(8.1절의 글과 사용법 줄 넷(3.1절, 19.1절, 20.3절의 둘), 8.5절의 "실행 파일 경로를 모름")은 `src/main.rs`가, `run`과 `fmt`가 쓰는 글은 `src/text.rs`가, 2단계 적재기의 글(20.9절)은 `src/load_text.rs`가, `check`가 건너뛴 테스트의 줄(20.5절)은 `src/check.rs`가 짓는다. 시험이 표의 행마다 사례로 견준다(16절, 20.17절, 20.18절).
- `CliError::Text`와 `CliError::Toml`은 계획의 `Text(TextError)`, `Toml(TomlError)`에 경로를 더한 것이다. `TestCount`, `NotUnicode`, `OutPath`, `Engine`, `Fold`, `Output`은 계획에 없던 갈래다(18절 1, 8, 17). 1단계의 `Registry(RegistryError)`(6.1절 4번의 `Registry::new`)는 그것을 내던 적재 길과 함께 S2-N16b가 없앴다(20.19절의 13).
- `UsageError::NotUnicode`는 계획에 없던 갈래다(18절 17).
- `Install`에 접근자 `sim_host`를 더했다. 배치를 시험할 길이 필요했다(18절 2). 1단계의 `type_files`는 S2-N16b가 없앴다(4절).

### 2.1 실행 파일 (`src/main.rs`)

1. 인자는 `std::env::args_os()`에서 프로그램 이름을 뺀 것이다. `parse_args`가 `Err(e)`면 8.1절의 메시지와 사용법 줄을 stderr에 쓰고 종료 코드 2다. `Ok(Command::Fmt(request))`면 설치를 찾지 않고 `fmt(&request, stdout, stderr)`를 부르고 그 코드의 수로 끝난다(19.3절). 아래 2~4는 `run`, `check`, `plan`의 것이다.
2. `std::env::current_exe()`로 자기 경로를 얻어 `Install::beside`에 준다. 실패하면 8.5절의 메시지를 stderr에 쓰고 종료 코드 2다. 다른 길로 배치를 찾지 않는다. 그다음 `hbs_files::app_places(경로)`의 `folders`에서 사용자 팩 자리(`AppFolders::user_packs`)를 얻어 `Install::with_user_packs`로 준다(계약 변경 S3-CS, 4절). known-folder 호출이 실패하면 8.5절의 메시지를 stderr에 쓰고 종료 코드 2다: 다른 폴더를 세우지 않고, 사용자 자리 없이 돌지도 않는다.
3. `run(&request, &install, &HostLimits::PRODUCT, <빌드의 판>, stdout, stderr)`. `<빌드의 판>`은 `hbs_cli` 패키지의 판(`CARGO_PKG_VERSION`, 컴파일할 때 정해진다)이다. `check`와 `plan`은 `check(&request, &install, stdout, stderr)`, `plan(&request, &install, stdout, stderr)`이다(20.5절, 20.6절). `--dut`가 둘 이상인 `run`과 `check`는 `run_profiles(&request, &install, &HostLimits::PRODUCT, <빌드의 판>, stdout, stderr)`, `check_profiles(&request, &install, stdout, stderr)`이고, `check --bench`는 `check_bench(&request, &install, stdout, stderr)`이다(FX-PROF, 20.7.1절, 20.5.3절, 20.5.2절).
4. `Ok(code)`면 `code`의 수(`run`과 `run_profiles`는 0~4, `check`, `check_profiles`, `check_bench`, `plan`은 0과 1)로, `Err(e)`면 `e.exit_code()`의 수로 끝난다. `Err(e)`의 메시지는 그 함수가 이미 썼으므로 다시 쓰지 않는다.
5. run과 engine의 실행 작업자는 22.5절의 콘솔·절전 알림을 설치한다(S3-N4e). 재시도는 없다. safe 길의 설치는 그 명령을 구현할 때 잇는다.

## 3. 명령줄

### 3.1 꼴

```
hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--test <id 또는 제목>]... [--tag <태그>]... [--image <이름>=<경로>]... [--require verified]
hbs run --suite <묶음 파일> [--dut <file.dut.toml>]... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--image <이름>=<경로>]... [--require verified]
```

첫 인자가 `run`이거나 없거나 다른 어느 명령도 아닌 사용법 오류의 사용법 줄(8.1절의 메시지 뒤에 쓴다)은 정확히 이것이다(지금의 줄. 꾸러미 SUITE-N2가 실행 묶음의 꼴(ADR 0058, 「P2-C · 실행 묶음」)을 ` | --suite …`로 뒤에 더했다. 꾸러미 FX-PROF가 `--dut`를 `(--dut <file.dut.toml>)...`로 넓혔다, 20.3.1절. 그 앞의 줄은 `--dut <file.dut.toml>`이었다. 계약 52가 22.2절의 선택을 넣었다. 1단계는 `사용법: hbs run <test.hbt> --dut <file.dut.toml> --simulated --out <folder>`, S2-N16b부터 3단계 전까지는 `--test`, `--tag`까지였다). 영어 줄은 `Usage: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--test <id or title>]... [--tag <tag>]... [--image <name>=<path>]... [--require verified] | --suite <suite file> [--dut <file.dut.toml>]... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--image <name>=<path>]... [--require verified]`이다. `fmt`의 줄은 19.1절, `check`와 `plan`의 줄은 20.3절, 그 밖의 명령의 줄은 22.2절과 FX-CLI 절이다(FX-GEN2가 지금 동작에 맞췄다, FX-DOC1 요청).

```
사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--test <id 또는 제목>]... [--tag <태그>]... [--image <이름>=<경로>]... [--require verified] | --suite <묶음 파일> [--dut <file.dut.toml>]... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--image <이름>=<경로>]... [--require verified]
```

### 3.2 이 단계가 받는 것

- `run`: 테스트 파일 하나 이상, `--dut`, `--simulated`, `--out`, 그리고 있으면 `--test`와 `--tag`(20.3절, S2-N16b부터). 앞의 넷은 있어야 한다. 순서는 자유다.
- `fmt`: 19절(구현 꾸러미 S2-N5).
- `check`, `plan`: 20.3절(구현 꾸러미 S2-N16a. `--test`, `--tag`는 FX-GEN2부터).
- 지금(FX-GEN2가 맞춤): 설계 7장의 다른 명령(`export`, `engine`, `pack`, `probe`, `safe`, `permit`, `help`)과 `run`의 선택(`--bench`, `--arm`, `--image`, `--require`)은 계약 52가 받는다(22.1절, 22.2절, FX-CLI 절). `NotSupportedYet`은 없다. 아래 이 항목의 나머지는 2단계까지의 기록이다. 그때: 설계 7장의 다른 명령(`pack`, `probe`, `safe`)과 선택(`--bench`, `--arm`, `--image`, `--require`)은 뒤 계약의 것이었다(OD-42). 이름으로 알아보고 `NotSupportedYet`으로 거부했다. 모르는 인자로 다루지 않는다. `run`의 `--test`, `--tag`는 계약 50(20.3절)이고 S2-N16b까지 이 답이었다(계획 W-2 (a)). `check`와 `plan`도 S2-N16a까지 이 답이었다.
- 테스트 파일 여럿은 계약 50(20.3절)이 S2-N16b부터 받는다. 1단계와 그 뒤 S2-N16b까지 둘째 테스트 파일은 `NotSupportedYet { option: "<test.hbt>" }`였다.

### 3.3 `parse_args`의 규칙

인자는 왼쪽부터 하나씩 읽고 첫 오류에서 멈춘다. 유니코드가 아닌 인자(Windows에서 짝 없는 서로게이트가 든 `OsString`)는 그 자리가 무엇이든(명령, 선택, 값, 경로) `NotUnicode { argument: <그 인자> }`다. 그래서 아래 표가 읽는 인자는 모두 글이다.

`args`의 첫 인자가 명령이다.

| 첫 인자 | 결과 |
|---|---|
| 없음 | `Missing { option: "<command>" }`(`run`, `fmt`, `check`, `plan`이 명령이므로 어느 하나를 대지 않는다. 19.7절의 17, 20.3절) |
| `run` | 아래 표로 나머지를 읽는다 |
| `fmt` | 19.1절의 표로 나머지를 읽는다(구현 꾸러미 S2-N5, 19.6절) |
| `check`, `plan` | 20.3절의 표로 나머지를 읽는다(구현 꾸러미 S2-N16a, 20.18절) |
| `export`, `engine`, `pack`, `probe`, `safe`, `permit`, `help` | 22.2절과 FX-CLI 절의 꼴로 나머지를 읽는다(계약 52. 2단계까지 `pack`, `probe`, `safe`는 `NotSupportedYet { option: <그 글> }`이었다) |
| 그 밖 | `Unknown { argument: <그 인자> }` |

`run` 뒤의 인자는 왼쪽부터 읽고 첫 오류에서 멈춘다.

| 인자 | 결과 |
|---|---|
| `--dut`, `--out` | 다음 인자가 그 값이다(무엇이든 그대로: `-`로 시작해도 값이다). 다음 인자가 없거나 빈 글이면 `Missing { option: "--dut" }`(`"--out"`). 두 번째면 `Repeated { option }`. 다만 FX-PROF부터 `--dut`는 여러 번 받고 받은 차례로 든다(판단 D-28): 둘째 `--dut`가 `Repeated`인 것은 벤치 실행뿐이다(20.3.1절) |
| `--simulated` | 대상 `RunTarget::Simulated`. 두 번째면 `Repeated { option: "--simulated" }` |
| `--test`, `--tag` | 20.3절의 행(S2-N16b부터. 그때까지는 아래 행의 답이었다) |
| `--bench`, `--arm`, `--image`, `--require` | 22.2절의 규칙(계약 52. 2단계까지 `NotSupportedYet { option: <그 글> }`이었다) |
| `-`로 시작하는 그 밖의 인자(`--dut=x`, `-h`, `--` 포함), 빈 글 | `Unknown { argument }` |
| 그 밖 | 테스트 파일의 경로. 받은 차례로 모두 든다(같은 파일 둘은 둘이다). S2-N16b까지 두 번째는 `NotSupportedYet { option: "<test.hbt>" }`였다 |

다 읽은 뒤 이 순서로 빠진 것을 본다: 테스트 파일(`Missing { option: "<test.hbt>" }`), `--dut`, `--simulated`, `--out`.

- 경로 인자는 받은 글 그대로 `PathBuf`가 된다. 정규화, 대소문자 바꿈, 따옴표 풀기가 없다. 한글과 공백이 든 경로가 동작한다(WU-4). 기록 머리의 `inputs[].path`(`hbs_record::InputRef::path`, 글)는 그 글 그대로다(6.3절). 유니코드가 아닌 경로는 손실 없이 글로 담을 수 없으므로 위의 `NotUnicode`로 거부하고, 다른 글(U+FFFD로 바꾼 글 같은 것)로 바꿔 담지 않는다.
- 결과는 `Command::Run(RunRequest { tests: <테스트마다 InputRef { path: <테스트>, expected: None }, 받은 차례>, dut: InputRef { path: <dut>, expected: None }, target: RunTarget::Simulated, out: <out>, selection: <--test와 --tag의 값, 받은 차례> })`다. `--dut`가 둘 이상이면 `Command::RunProfiles`다(20.3.1절).
- 명령줄에는 다이제스트를 주는 선택이 없다. `InputRef::expected`는 다른 호출자(GUI의 엔진 모드, 3단계)를 위한 것이다.
- 파일을 읽지 않고, 환경 변수를 읽지 않고, 있는지 보지 않는다.

## 4. 설치 배치 (OD-7)

`Install::beside(executable)`은 `executable`(실행 중인 `hbs.exe`의 경로)의 파일 이름을 바꿔 짓는다.

| 접근자 | 경로 |
|---|---|
| `sim_host()` | `<폴더>\hbs-sim.exe` |
| `packs()` | `<폴더>\packs`: 계약 50의 제품 팩 자리(20.4절). 계약 행 i3이 더했다. 폴더 이름은 `hbs_files::PRODUCT_PACKS`이고 `hbs_files::app_places`의 제품 팩 자리와 같은 경로다(S2-N16a가 합쳤다, 행 i3의 요청 11) |
| `user_packs()` | 사용자 팩 자리(`Option<&Path>`). `beside`는 `None`이고 `with_user_packs(place)`가 `Some(place)`로 바꾼다(계약 변경 S3-CS). `hbs.exe`는 `hbs_files::AppFolders::user_packs`(`<로컬 앱 데이터>\hbstudio\packs`)를 준다(2.1절의 2). 라이브러리를 부르는 쪽(시험)은 자기 자리를 값으로 준다: 시험은 이 PC의 자리가 아니라 스크래치 폴더를 준다 |

- `<폴더>`는 `executable`의 부모다. 경로를 지을 뿐이고 있는지 보지 않는다. 없는 것은 그것을 읽거나 띄우는 자리(20.4절의 A3, 6.1절의 10)가 알린다.
- PATH 탐색, 선택, 환경 변수, 다른 폴더는 없다. 시험은 한글과 공백이 든 임시 폴더에 이 배치를 짓는다(ACC-1.6).
- 사용자 팩 자리가 없는 배치(`beside`만)의 적재는 그 자리를 읽지 않고, 레지스트리가 `PlaceNotRead { User }`로 그렇게 말한다(20.9절의 줄 `hbs: 팩 자리 user: 쓸 수 없음(읽지 않음)`, 기록 머리의 `not_read` 항목). `hbs.exe`는 그 배치로 돌지 않는다.
- 1단계의 고정된 타입 파일 목록(`type_files()`, `STD_TYPE_FILES`, OD-7)은 S2-N16b가 없앴다. 실행이 적재하는 타입 파일은 제품 팩 자리와 프로젝트 팩 자리의 팩 매니페스트가 정하고(20.4절의 A3), 시뮬레이터에 주는 것은 프로필의 역할이 쓰는 타입이다(A11).
- 시험은 `hbs_files::fixtures::product_place()`의 자리(저장소의 `packs/`. 전환 꾸러미 S2-CX 전에는 옮겨 둔 std 팩의 자리 `fixtures/s2/packs/`였다)를 설치의 `packs`로 옮겨 쓴다(계획 W-5, L-8, 시험 `install`).

## 5. 한도와 기한 (OD-40, ST-3)

| 상수 | 값 | 이유 |
|---|---|---|
| `CALL_DEADLINE_MS` | 5000 | 모든 요청의 `deadline_ms`다(`hbs_wire.md` 7절). 1단계 쌍둥이는 기다리지 않으므로 넉넉하고, 기한을 지키는 어댑터는 사람이 포기하기 전에 걸린 호출을 알린다 |
| `HostLimits::PRODUCT.sim_reply` | 10 s | 응답 하나를 기다리는 한도. 호출 기한보다 크다: 기한을 지키는 어댑터가 먼저 답한다. 쌍둥이는 곧바로 답하므로 고장 나거나 멈춘 시뮬레이터만 여기에 닿는다. `sim.advance` 하나가 지나는 활성화 시각의 수에도 상한이 있어 그 답도 곧바로 온다: 넘으면 쌍둥이가 거부하고 시뮬레이터는 오류 `rejected`로 답한다(`hbs_sim.md` 6.3절, 22절) |
| `HostLimits::PRODUCT.reap` | 5 s | `shutdown`과 입력 끝 뒤에 시뮬레이터가 스스로 끝나기를 기다리는 한도. 시뮬레이터는 장비를 쥐지 않으므로 넘어도 위험한 것이 남지 않고, 호스트는 끝없이 기다리는 대신 그렇다고 적는다(`sim_not_exited`). 이 한도 안에 끝난 시뮬레이터는 그 Job의 다른 구성원이 남았어도 `sim_not_exited`가 아니다(6.6절의 4) |

- 한도는 실제 시간(`hbs_rpc::wait_until`, `Connection::reap_within`)이고 시뮬레이터의 생존만 본다. 시험 시간은 가상 시간이다. 호스트는 시험 시간만큼 자지 않는다(계획 3.12절 규칙 5).
- 모든 요청(`initialize`, `device.open`, `device.safe_plan`, `device.invoke`, `device.safe`, `sim.advance`, `device.close`, `shutdown`)의 응답을 `sim_reply`까지 기다린다. 요청은 하나씩 쓴다: 요청 하나를 쓰고 그 응답이나 한도까지 기다린 뒤 다음을 쓴다. 시뮬레이터의 받는 쪽은 답보다 앞서 쓴 요청을 많아야 `EVENT_CAPACITY`개 받으므로(`hbs_sim.md` 20절) 이 차례에 기댄다.
- 한도 안에 응답이 없는 요청은 걸린 채로 남고 다시 보내지 않는다. 그 뒤 그 연결에는 어떤 요청도 쓰지 않는다(6.6절).
- 시작도 같은 한도로 기다린다: `connect_device`의 future와 `initialize`의 응답이다(`hbs_rpc.md`: 엔진 호스트는 기한 없이 기다리지 않는다). 지나면 시뮬레이터가 그 한도 안에 섬기기 시작하지 않은 것이고 `fault` `launch_failed`, 자세한 것 `{kind: deadline}`이다(6.1절의 10, 11).
- 선택, 설정, 환경 변수로 바뀌지 않는다. `run`의 인자로 받는 것은 시험이 짧은 한도로 멈춤을 볼 수 있게 하려는 것이다(TS-14).

## 6. 실행 (`run`)

### 6.1 순서

S2-N16b부터 0~6번은 20.4절의 적재기(A0~A12)이고, 7~13번과 안전화의 바뀐 것은 20.7절이다. 아래 표의 1~6번(1단계의 적재 길)은 S2-N16b가 없앴고, 그 걸음의 글은 1단계가 무엇을 했는지 적은 것으로 남는다.

| # | 하는 일 | 실패 |
|---|---|---|
| 0 | `request.tests`가 하나인지 본다(S2-N16b부터 20.4절의 A0: 하나 이상인지). 그다음 `request.selection`이 비었는지 보았다(계약 50의 단계 골격, S2-N16b가 없앴다, 20.11절). 요청의 경로(`tests`, `dut`, `out`)와 설치의 경로(`sim_host()`, `type_files()`)가 유니코드인지 그 순서로 본다. `out`을 `std::path::absolute`로 절대 경로로 만든다(파일 시스템을 보지 않는다) | 하나가 아님: `TestCount`. 비지 않은 선택: `NotInThisStage { what }`(`--test`나 `--tag`, 20.9절). 유니코드가 아닌 경로: `NotUnicode { path: <첫 것> }`. 절대 경로를 못 지음: `OutPath { path: out, detail }`. 넷 다(`TestCount`, `NotInThisStage`, `NotUnicode`, `OutPath`) 사용법 오류처럼 종료 2이고 실행 폴더도 기록도 없다 |
| 1 | 테스트 파일: `read_input(path, expected)`, `TextDocument::parse`, `hbs_script::parse` | `Input`, `Text`. 스크립트의 진단은 실패가 아니다(6번이 계획의 진단으로 보인다) |
| 2 | DUT 프로필: `profile_name_of(path)`, `read_input(path, expected)`, `parse_toml`, `decode_dut_profile(tree, UnitTable::product(), Some(이름))` | `Input`(이름 규칙은 8.2절의 둘째 행), `Toml`, `Decode`(값이 `None`) |
| 3 | 모델: 프로필의 `sim`이 있으면 `resolve_sibling(프로필 경로, sim의 글)`, `read_input(경로, None)`, `parse_toml`, `decode_sim_model`. 없으면 모델이 없다("DUT 모델 없음") | `Input`(경로 규칙은 8.2절의 셋째 행), `Toml`, `Decode` |
| 4 | 타입: `install.type_files()`마다 `read_input(경로, None)`, `parse_toml`, `decode_type`. 그다음 `Registry::new(타입들, UnitTable::product())`(1단계. S2-N16b부터 20.4절의 A3) | `Input`, `Toml`, `Decode`, `Registry`(S2-N16b가 그 갈래와 함께 없앴다) |
| 5 | `registry_digest`(타입마다 타입 id와 파일 다이제스트), `run_input_digest`(테스트, 프로필, 모델, 레지스트리) | 없다 |
| 6 | `hbs_plan::build`(문서, 스크립트, 테스트 파일의 다이제스트, 레지스트리, 프로필), 모든 진단을 `err`에(7.3절), `into_runnable` | 없다. 거부는 8번이다 |
| 7 | 실행 폴더: `started_utc`(지금의 UTC, `YYYYMMDDThhmmssZ`)와 실행 id(`00000001`부터, `Exists`면 하나 큰 수, 많아야 16번)로 `create_run(out, …, RunTarget::Simulated.source())`. 입력을 `store_input`으로 저장한다(테스트, 프로필, 모델, 타입 순서). 머리를 쓴다(6.3절) | `Store` |
| 8 | 계획이 거부되면(`into_runnable`이 `Err`): `refused` 줄과 꼬리. 자식을 띄우지 않는다. 8.5절의 거부 줄을 `err`에. 14번으로. `refused` 줄의 진단마다 `exceeded`는 데이터 `Limit`의 한계 노트와 `Profile`의 한계 노트다(HB-12, `fix.md`의 C3). 그 밖의 데이터는 `about`이다(`hbs_record.md` 19.2절): `Profile`의 프로필은 `RefusedAbout::Profile`, `SafeOrder`의 프로필과 이름은 `RefusedAbout::SafeOrder`, `File`의 파일은 `RefusedAbout::File`. 그 멤버의 바이트는 S2-N12가 쓰고 읽는다: 이 판에서 `about`이 있는 `refused` 줄은 진단마다 `profile`, `safe_order`, `file`을 지니고 덧붙는다(`hbs_record.md` 4.2절, 19.2절). S2-N12 전에는 그 줄이 쓰이지 않아 덧붙임이 `Store`(`StoreError::Line`, 그 `error`는 `WireError::Unencodable`)로 실패하고 아래 실패 칸대로 멈췄다(기록은 미완이었다). 어느 판도 데이터를 뺀 줄을 쓰지 않는다. 그 데이터는 2단계의 꼴(`duts` 줄, `$dut`, `call dut.`, `safe_order`, 시험 파일 둘)에서만 난다(수정 회차의 행 r3) | `Store` |
| 9 | 테스트가 없으면: 꼬리. 자식을 띄우지 않는다. 8.5절의 "테스트 없음" 줄을 `err`에. 14번으로 | `Store` |
| 10 | `hbs-sim.exe`를 띄운다(6.4절). `connect_device`의 future를 `limits.sim_reply`까지 기다린다(5절) | `fault` `launch_failed`(띄우기 오류 `{kind: launch, text}`, 한도 `{kind: deadline}`), 꼬리, 14번으로 |
| 11 | `initialize`, 계획의 역할마다 `device.open`(계획의 역할 순서) | `initialize`의 한도: `fault` `launch_failed` `{kind: deadline}`(5절). 그 밖: `fault` `handshake_failed`나 `open_failed`(11.2절). 어느 것이든 13번으로 |
| 12 | `Engine::new(돌 수 있는 계획, 레지스트리, 프로필, RunConfig { target, session: SessionShape::SIMULATOR, call_deadline_ms: CALL_DEADLINE_MS })`, `Input::Started { now: 0, opened }`, 그다음 효과를 차례로 한다(6.5절). `Record`마다 `append` | `Engine`, `Store` |
| 13 | 끝내기(6.6절). 그다음 꼬리 | `Store` |
| 14 | `fold_run(실행 폴더)`의 흐르는 접기, 결과 줄을 `out`에(7.1절). `exit_code(결과)`를 돌려준다 | `Store`, `Fold`, `Output` |

- 0~6의 실패는 실행 폴더를 만들지 않는다. 그때까지 읽은 파일의 진단(7.3절. 0번에서는 없다)을 쓰고, 그 뒤에 8절의 메시지 한 줄(또는 발췌 줄과 함께 두 줄)을 쓴다.
- 7번에서 `create_run`이 실패하면 8.3절의 저장 오류 줄만 쓴다. 호스트는 실행 폴더를 받지 못했으므로 "기록이 미완이다" 줄이 없다. `run.jsonl`을 만들지 못한 실패는 빈 실행 폴더를 남기고(`hbs_run_store.md` 3절), 같은 `out`에서 같은 초에 시작한 다음 실행은 다음 id를 쓴다.
- 7번 뒤의 `Store` 실패와 `Engine` 실패는 실행을 멈춘다. 기록에는 더 쓰지 않는다(꼬리가 없으므로 미완이다). 자식이 돌고 있으면 호스트는 할 수 있는 만큼 시뮬레이터를 안전하게 하고 끝낸다: 연 역할마다(연 순서) `device.safe`, 그다음 연 역할마다 `device.close`, 그다음 `shutdown`, stdin 닫기, `reap_within`. 1단계에서 이 길은 교환이 걸리지 않은 때에만 시작한다(실패는 답을 넘긴 뒤의 일이다). 2단계에는 걸린 교환과 살아 있는 구독이 있는 채로 시작할 수 있고, 그때의 받기와 차례는 21.3절의 "중단 길"이다(S2-N16b).
  - `device.safe`의 응답은 기록하지 않는다(실행은 이미 실패했고 기록은 더 받지 않는다). 대신 역할마다(연 순서) 그 안전화가 어떻게 되었는지 `err`에 보인다(`AGENTS.md` 2절 2, 6. `quality-rules.md` HB-17. 꾸러미 S1-R 판정의 safety-2와 그 뒤의 판정):
    - 응답은 11.2절의 `device.safe` 행대로 읽는다. `done`이고 그 역할의 연 채널을 `commanded` 참으로 든 답이면 그 역할에는 줄이 없다.
    - 그 밖의 응답은 8.5절의 안전화 줄 하나다: 오류 응답(종류의 철자와 `detail`), 알아듣지 못한 응답(받은 원문), `done`이지만 그 채널을 지령했다고 하지 않은 응답(`commanded`가 거짓이거나 그 채널의 항목이 없다. 받은 원문).
    - 응답이 오지 않으면(한도, 쓰기 전 거절, 연결의 끝) 8.5절의 끝내기 줄을 쓰고 그 뒤 요청을 더 보내지 않는다.
    - 그다음, 지령되었다고 확인되지 않은 그 역할의 연 채널마다 8.5절의 `hbs: 끝 상태 <역할> 채널 <채널>: 알 수 없음`을 쓴다. 지령했다고 하지 않은 응답, 응답이 오지 않은 역할, 그리고 앞선 무응답이나 멈춘 링크 때문에 `device.safe`를 보내지 않은 역할이 모두 그렇다. 낱말은 ux.md 3절의 채널의 끝 상태다.
  - 모든 `device.safe`가 응답을 받았으면 그다음 `device.close`와 `shutdown`은 6.6절과 같다.
  - 한도 안에 응답이 없던 요청이 그 전에 있었으면 요청을 하나도 보내지 않는다(6.6절). 그때도 연 채널마다 `알 수 없음` 줄을 쓴다.
  - 끝나지 않은 시뮬레이터의 줄(`sim_not_exited`)은 `err`에만 쓴다. 기록은 더 받지 않는다.
  - 그다음 8.3절이나 8.4절의 메시지와 미완 줄을 쓰고 그 오류를 돌려준다(종료 코드 4).
- 14번에서 `read_run`의 `trailing`이 `Some`이면(끝에 찢긴 바이트) 기록은 미완이다: 결과 줄을 쓰고 8.3절의 찢긴 줄 메시지를 쓰고 4를 돌려준다.
- 14번에서 결과 줄을 `out`에 쓰지 못하면 8.5절의 `Output` 줄을 `err`에 쓰고 `Err(Output { detail, code })`를 돌려준다. `code`는 `run`이 돌려주었을 종료 코드(그 fold의 코드, 찢긴 바이트가 있으면 4)다(6.2절).
- 실행 id의 시도 수 16은 코드 상수다. 이유: 폴더 이름에 초 단위의 시각이 들어 같은 `out`에서 같은 초에 시작한 실행만 겹친다. 다 쓰면 마지막 `Exists`가 `Store` 오류다.

### 6.2 종료 코드

| 끝 | 코드 |
|---|---|
| `run`이 `Ok(code)` | `code`(0~4). 다시 읽은 기록의 fold다(`hbs_record.md` 7절). 기록의 진실 하나에서 나온다 |
| `run`이 `Err(e)` | `e.exit_code()`: `Store`, `Engine`, `Fold`는 4(기록이 미완이거나 없거나 읽을 수 없다. 설계 7장이 4를 다른 무엇보다 먼저 둔다), `Output { code, .. }`는 `code`(다시 읽은 기록의 fold다), 그 밖의 모든 갈래는 2 |
| `parse_args`가 `Err` | 2 |
| 실행 파일 경로를 모름(2.1절의 2) | 2 |

- 사전 점검 거부는 2다(OD-8). 기록에는 머리, `refused`, 꼬리가 있다.
- 사용법과 적재 오류는 2이고 실행 폴더가 없다(OD-26).
- 시뮬레이션 실행의 끝 상태가 확인됨이 아니면 2다(OD-34, fold가 정한다).
- 정리 실패는 판정도 종료 코드도 바꾸지 않는다(OD-14). 결과 줄에 보인다(7.1절): 테스트의 정리 실패는 그 테스트의 줄에, 파일 범위의 정리 실패는 그 파일의 줄에(꾸러미 S2-RF-N 행 r2가 2단계로 넓혔다). 파일 `setup`의 실패는 그 파일의 테스트를 오류로 접고(`hbs_record.md` 6.3절) 종료 2이며, 결과 줄에 `파일 준비 실패`로 보인다.
- 결과 줄을 stdout에 쓰지 못해도 종료 코드는 기록의 fold다(13절 1). 쓰지 못한 사실은 stderr에 8.5절의 `Output` 줄로 적는다. 기록은 온전하다.
- 유니코드가 아닌 경로(`NotUnicode`)와 절대 경로로 못 짓는 `out`(`OutPath`)은 사용법 오류처럼 2이고 실행 폴더가 없다(6.1절 0번).

### 6.3 기록 머리

| 멤버 | 값 |
|---|---|
| `record`, `protocol` | `RECORD_VERSION`, `hbs_wire::PROTOCOL` |
| `tool` | 이름 `hbs`, 판은 `tool_version` |
| `run`, `started_utc` | 7번의 실행 id와 시각 |
| `target`, `clock` | `RunTarget::source()`, `RunTarget::clock()`(시뮬레이션, 가상) |
| `checked` | `["test", "plan", "engine"]`(설계 7장: 시뮬레이션 실행이 검증하는 것) |
| `dut` | 프로필의 `name`과 프로필 파일의 다이제스트 |
| `sim_model` | 모델 파일의 다이제스트, 모델이 없으면 없음(`null`, "DUT 모델 없음") |
| `registry`, `input_digest` | 5번의 둘 |
| `inputs` | 테스트(`test`), 프로필(`dut`), 모델(`sim`, 있을 때), 타입 파일(`type`, 적재 순서). 경로는 테스트와 프로필은 요청에 준 그대로, 모델은 `resolve_sibling`의 결과, 타입은 `Install`의 경로. 기준과 견줄 때 가린다. S2-N16b부터 20.8절의 표다 |
| `roles` | 계획의 역할 순서로 역할, 타입 id, 원천 `simulated`, 드라이버 없음 |
| `flags` | `[]` |

### 6.4 시뮬레이터 띄우기 (OD-6, OD-18)

- 시뮬레이터는 `hbs_link`의 `Link::launch`가 띄운다(`crates/hbs_link/src/session.rs`의 `launch_endpoint`). 그것이 `hbs_rpc::connect_device`에 `LaunchSpec { executable: install.sim_host(), args, cwd: 실행 폴더, environment: Environment::ExplicitOnly(vec![]), termination: Termination::SafeOnEof }`와 `DevicePolicy`를 준다. 환경 변수를 넘기지 않는다. 띄운 것을 죽이지 않는다(I8, HB-1). 시뮬레이터를 포함한 모든 접속점의 종료 정책은 [`hbs_link.md` 2절](hbs_link.md#2-띄우기와-허가)이 정한다.
  - 1단계의 판은 `hbs_cli`가 `connect_device`를 직접 부르고 `termination: Termination::Cooperative`로 띄웠다. 뒤에 바뀜: 띄우는 자리가 `hbs_link`로 옮겨 가고 종료 정책이 `Termination::SafeOnEof`가 됐다(main `5e0d66c`).
- `args`는 타입 파일마다(적재 순서) `--input type <다이제스트> <경로>`, 그다음 `--input dut <다이제스트> <경로>`, 모델이 있으면 `--input sim <다이제스트> <경로>`다. `<다이제스트>`는 `Digest::as_str()`(`sha256:`와 16진수 64자), `<경로>`는 `store_input`이 돌려준 입력 저장소의 경로다. 그래서 시뮬레이터는 호스트가 대조한 바이트를 읽는다. 인자의 문법은 계약 44의 호스트 부분(`hbs_sim.md`)이 정한다. 이 문서와 다르면 그쪽이 맞고 S1-15는 보고한다. S2-N16b부터 인자는 20.8절이다(단위 입력과 사슬의 파일마다의 `dut`).
- 1단계와 S2-N16b 행 r1까지의 호스트의 `DevicePolicy::classify`는 받은 모든 메시지를 `Intake::Lossy`로 분류했다. 묶음 A에는 어댑터가 호스트에 보내는 메시지가 없다. 그런 메시지가 쏟아져도 응답과 안전 요청을 굶기지 못하게 한다(`hbs_rpc.md` "받는 쪽 분류"). 묶음 B를 받는 호스트(S2-N16b 행 r2부터, `src/intake.rs`의 `classify`)의 분류는 21.3절의 "받는 분류"다: `device.event`는 `Normal`, 그 밖은 모두 `Lossy`(`hbs_wire.md` 17.1절의 칸).
- 띄우기 오류는 `fault` `launch_failed`다(자세한 것 `{kind: launch, text: <hbs_rpc 오류의 글>}`). `connect_device`의 future가 `limits.sim_reply` 안에 끝나지 않아도 `fault` `launch_failed`이고 자세한 것은 `{kind: deadline}`이다(5절). 그 연결을 더 기다리지 않고, 띄운 것을 죽이지 않는다. 두 경우 모두 그 뒤 꼬리를 쓰고 14번으로 간다.
- 응답을 기다리는 동안에도 `Events`를 계속 비운다(`hbs_rpc.md`). `Stderr` 바이트는 그대로 `err`에 옮긴다. `Message`(묶음 A 밖), `Fault`, `Dropped`, `StderrDropped`는 8.5절의 메시지를 `err`에 쓴다. 이것들은 기록에 들지 않고 어느 호출의 결과도 바꾸지 않는다. S2-N16b부터 `device.event`는 21.3절대로 엔진에 가고, `log`와 그 밖의 메시지와 어댑터의 요청은 21.3절과 21.5절의 줄(`LOG_LINES_MAX`까지)이다.
- 한 번에 말하는 사건은 많아야 코드 상수 `EVENTS_AT_ONCE`(`4 × EVENT_CAPACITY` = 64)개다. 한 묶음을 말한 뒤 응답과 한도를 본다. 그래서 쉬지 않고 쓰는 시뮬레이터도 와 있는 응답(긴급 칸의 `device.safe`의 응답 포함)을 받는 것과 `sim_reply`의 한도를 막지 못한다. 이유: 아무도 더 쓰지 않는 받는 큐의 사건은 버림 알림까지 많아야 `3 × (EVENT_CAPACITY + 1) + 3`개이고, 컴파일 때 단언이 그것이 한 묶음에 든다는 것을 본다.
  - **받는 메시지의 상한**(S2-N16b 수정 회차, 꾸러미 S2-C 결정 51절의 C10). 그 묶음은 말한 사건만이 아니라 받은 메시지도 센다: 부른 쪽에 넘긴 `device.event`와 이 모듈이 `unsupported`로 답한 어댑터의 요청이다. 응답과 한도를 마지막으로 본 뒤 받은 사건이 `EVENTS_AT_ONCE`개가 되면, 다음 사건을 받기 전에 와 있는 응답을 보고 응답이 없으면 `sim_reply`의 한도를 본다. 그 수는 교환에 붙어 있어 메시지 하나마다 부른 쪽에 돌아갔다 다시 기다려도 처음부터 세지 않는다. 그래서 메시지가 아무리 이어져도 걸린 교환은 한도 안에 끝나거나(응답) 한도로 끝난다(`Elapsed`). 한도가 지난 뒤 넘기는 메시지는 많아야 한 묶음이고, 응답이 준비된 뒤에는 그때 와 있는 사건을 한 묶음까지 먼저 섬긴다(21.9절의 8). S2-N16b 행 r2의 판은 메시지를 만나면 응답을 보지 않고 곧바로 그것을 돌려주었고, 한도는 응답이 준비되지 않은 poll 뒤에만 보았다. 그래서 poll마다 메시지가 하나라도 와 있으면 응답도 한도도 보지 않았다(검토 F1).
- 끝에서(6.6절 4번) 거두기 뒤에 남은 사건은 한 묶음까지만 말한다. 나간 시뮬레이터의 남은 사건은 한 묶음에 다 든다. 나가지 않은 시뮬레이터가 그 뒤에 쓴 사건은 말하지 않고 `hbs_rpc`의 누적 계수에만 남는다. 그것을 말하는 줄은 없다(꾸러미 S1-C 결정 19절).

### 6.5 효과와 입력 (OD-1, OD-5, 계획 3.12절)

호스트의 시각 `now`는 0에서 시작하고 `TimeReached`를 줄 때마다 그 시각이 된다. 동작과 읽기는 시간을 움직이지 않는다.

| 엔진의 효과 | 호스트가 보내는 것 | 엔진에 주는 입력 |
|---|---|---|
| `Call { call, deadline_ms }` | 연결 모듈(9절)이 `device.invoke`: `device`는 그 역할을 연 응답의 `device`, `endpoint`는 그 응답의 끝점 id, `call`은 `CallSerial::as_text()`, `verb`는 멤버, `channel`은 연 채널(역할마다 하나, 11.2절. 채널이 없는 타입은 끝점 id, 20.8절), `args`는 인자마다 `value_to_wire`, `deadline_ms` | `Reply { serial, reply, at: [now, now] }`(11절), 또는 `PortLost` |
| `StoreSafePlan { role, revision, entries }` | `device.safe_plan`: `device`, `revision`, 항목마다 {끝점 id, 채널, `target`, `delay_ms`, `grace_ms`} | `SafePlanResult { role, revision, outcome }`(11절), 또는 `PortLost` |
| `Safe { role }` | `device.safe`(`device`, `deadline_ms` = `CALL_DEADLINE_MS`). 칸은 `Method::class`가 주는 긴급 | `SafeResult { role, outcome, channels, at: [now, now] }`(11절), 또는 `PortLost` |
| `WaitUntil { at }` | `sim.advance { to_ns: at }` | 응답의 `delivered_through_ns`가 `at`이면 `TimeReached { now: at }`. 아니면 `PortLost`(11.2절의 `sim.advance` 행) |
| `Record(body)` | `RunStore::append(body)` | 없다 |
| `Finished(end)` | 6.6절 | 없다 |

- `Started::opened`는 연 순서로 역할마다 `OpenedRole { role, channels, ratings, groups }`이고 `channels`는 연 응답의 끝점의 채널이다. `ratings`와 `groups`는 열기 답에서 짓는다(11.3절의 `device.open`(2단계) 행, S2-N16b). 빈 목록은 끝점이 아무것도 알리지 않았다는 뜻이다(1단계 시뮬레이터는 둘 다 비워 보낸다).
- S2-N16b 앞의 호스트는 열기 답의 `groups`와 `ratings`를 읽지 않고 두 목록을 언제나 비워 주었다(꾸러미 S2-C 결정 39절의 9, `fix.md`의 C7). S2-N16b가 11.3절의 그 행을 `src/reply.rs`의 `opened`에 쓰고 `src/session.rs`가 그것을 엔진에 준다.
- 계약 29f의 효과(`Subscribe`, `Mark`, `Capture`)와 받은 `device.event`, `log`의 행은 21.2절이다(S2-N16b). `Stream`의 `at`은 지금이 아니라 그 메시지가 지닌 순간이다(21.2절, 결정 39절의 6).
- 효과는 목록의 순서로 한다. 걸려 있는 교환은 언제나 하나다(`hbs_engine.md` 4.1절).
- 포트를 잃은 자세한 것(`PortLost::detail`)은 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 낱말 하나이고, 실제로 일어난 이유다. 연결의 끝 이유(`hbs_rpc::EndReason`)마다의 낱말은 그 목록이 정한다. 이 문서는 포트를 잃은 자세한 것에 그 목록 밖의 낱말을 쓰지 않는다.
- 요청이 쓰이기 전에 거절되면(`hbs_rpc`의 보내기 전 오류) 그 교환의 답은 `PortLost { outstanding: NotWritten, .. }`다. 자세한 것은 그 순간의 실제 이유다.
  - 연결이 살아 있으면(`Closed`가 아닌 거절) `{kind: transport, text: <오류의 글>}`이다.
  - `Closed` 거절은 전송이 끝나 연결의 입력이 닫혔다는 뜻이고, 자세한 것은 그 연결의 끝 이유의 낱말이다. 입력은 끝 이유가 저장되기 전에 닫힐 수 있다(시뮬레이터가 나갔고 그 출력을 아직 끝까지 읽는 중). 그래서 호스트는 끝 이유를 연결의 종료 신호(`Connection::termination()`, `hbs_rpc.md`)로 `sim_reply`까지 기다린다.
  - 그 안에 끝 이유가 오지 않으면 호스트의 한도가 답 없이 지난 것이고 자세한 것은 `{kind: deadline}`이다. 그 뒤 그 연결에는 어떤 요청도 쓰지 않는다(6.6절의 한도 안에 응답이 없는 요청과 같다).
  - 끝난 연결에 `transport`를 쓰지 않는다(꾸러미 S1-R 판정의 honesty-2와 그 뒤의 판정).
  - `value_to_wire`가 거절한 인자는 `{kind: unencodable, text: <거절의 글>}`이다(1단계 타입은 양과 낱말만 받으므로 생기지 않는다).
- `sim_reply` 안에 응답이 없으면 그 교환의 답은 `PortLost { outstanding: Written(Deadline), detail: {kind: deadline} }`다. 연결이 응답 전에 끝나면(`RequestError::NoResponse(이유)`) `PortLost { outstanding: Written(ReplyLost), detail: <그 끝 이유의 낱말> }`이다(OD-31). 기다림(`WaitUntil`) 중이면 엔진은 그 줄을 쓰지 않는다. 받은 메시지가 포트를 잃게 한 때의 걸린 교환도 `Written(ReplyLost)`다(21.9절의 3): `reply_lost`의 그 넓은 쓰임은 묶음 B 동결의 이름 붙인 한계 4다(`hbs_wire.md` 14.1절).

### 6.6 끝내기 (OD-9, OD-18, OD-31)

1. `Finished(Completed)`: 연 역할마다(연 순서) `device.close`, 그다음 `shutdown`.
2. `Finished(PortLost)`: 요청을 더 보내지 않는다.
3. `handshake_failed`와 `initialize`의 한도로 낸 `launch_failed` 뒤에는 요청을 더 보내지 않는다. 그 고장 줄을 저장하지 못해도 그렇다: 요청 없이 stdin을 닫고 기다린 뒤 저장 오류와 미완 줄을 쓴다(8.3절). `open_failed` 뒤에는 그때까지 연 역할을 닫고 `shutdown`한다. 그 고장 줄을 저장하지 못하면 6.1절의 안전화(`device.safe`, `device.close`, `shutdown`)를 한다.
4. 자식의 stdin을 닫고 `reap_within(limits.reap)`. `StillRunning`이면 `fault` `sim_not_exited`(자세한 것 없음)이고 죽이지 않는다. `Failed(오류)`면 `fault` `sim_not_exited`, 자세한 것 `{kind: reap, text: <오류의 글>}`. `Exited`면 아무것도 쓰지 않는다: 시뮬레이터의 종료 코드는 읽지 않는다(`hbs_wire.md` 9.1절). `Unsettled`면(시뮬레이터는 끝났고 그 Job의 남은 구성원이나 출력의 끝만 확인되지 않았다) 기록하지 않고 8.5절의 줄을 `err`에 쓴다. 그래서 실행의 기록과 종료 코드는 시뮬레이터 프로세스가 한도 안에 끝났는지로 정해진다(꾸러미 SIM-REAP).
5. 꼬리.

- 요청 하나가 `sim_reply` 안에 응답을 받지 못하면 호스트는 그 연결에 요청을 더 쓰지 않는다: 닫기, `shutdown`, 6.1절의 안전화의 `device.safe`도 보내지 않는다. 쓰기 전의 `Closed` 거절에서 끝 이유가 `sim_reply` 안에 오지 않은 때(6.5절)도 같다. 그 요청의 고장이나 줄을 쓰고(8.5절) 4번으로 간다. 그래서 `device.open`이 한도 안에 응답을 받지 못한 `open_failed`(`{kind: deadline}`) 뒤에는 연 역할을 닫지 않고 `shutdown`도 보내지 않는다(꾸러미 S1-15 수정 전달의 결정 1).
- `device.close`와 `shutdown`의 응답은 판정과 기록에 들지 않는다. 오류 응답과 알아듣지 못한 응답은 8.5절의 메시지를 `err`에 쓰고 다음 요청으로 간다. 응답이 한도 안에 오지 않았거나, 요청이 쓰이기 전에 거절되었거나, 응답 전에 연결이 끝났으면 8.5절의 끝내기 줄을 쓰고 요청을 더 보내지 않는다. 이것은 `fault` 줄이 아니다. 기록은 바뀌지 않는다: 끝 상태는 그 전에 이미 기록되었고, 종료 코드는 기록의 fold다(꾸러미 S1-15 수정 전달의 F4).
- 호스트가 쓰는 고장 줄(`launch_failed`, `handshake_failed`, `open_failed`, `sim_not_exited`)에는 `at`과 `clock`이 없다. 엔진 시계가 돌기 전이나 엔진이 끝난 뒤의 일이다(`hbs_record.md` 4.2절: "`at`은 엔진 시계가 돌고 있을 때").

## 7. 사용자가 보는 출력

### 7.1 stdout: 결과 줄 (OD-26, 결정 2절 1번)

`run`이 14번에 닿았을 때만 쓴다. 다시 읽은 기록의 fold(`RunResult`)와 그 머리에서 나온다. 줄 끝은 LF다.

| 순서 | 줄 | 언제 |
|---|---|---|
| 0 | `[<단계>] DUT 프로필: <이름>` | 언제나, 첫 줄. 머리의 `dut.name`(GEN-X-08의 콘솔 몫, FX-STOP) |
| 1 | `[<단계>] DUT 모델 없음` | 머리의 `sim_model`이 없을 때 |
| 2 | `[<단계>] <판정>: <제목>` | 테스트마다, fold의 순서로. 사람의 정지가 끊은 테스트는 `중단(<정지>)`(FX-STOP), 줄이 따로 없는 끝이 끊은 테스트는 `중단(<끝>)`(FX-END, 7.7절) |
| 2b | `[<단계>] 미평가(<끝>): <제목>` | 선택했으나 실행의 끝 때문에 돌지 않은 테스트마다(`RunResult::not_run`), 기록 순서로. 사람의 정지는 `미평가(정지)`(FX-STOP), 다른 끝의 낱말은 7.6절(FX-ENG4) |
| 2a | `[<단계>] 파일 <경로>: <낱말>` | 준비나 정리가 잘못된 파일 범위(`RunResult::files`의 `setup_failed`나 `cleanup_failed`가 참)마다, fold의 순서로(꾸러미 S2-RF-N 행 r2) |
| 2c | `[<단계>] 노드 오류: <위치> (<phase>: <원인>[ · <글>])` | 노드 오류마다(`RunResult::node_errors`), 기록 순서로, 정리 실패의 줄 뒤(FR-GAP-7의 콘솔 몫, FX-STOP) |
| 2d | `[<단계>] 정지: <위치>`, `[<단계>] 두 번째 정지: <위치>` | 엔진이 받아들인 사람의 정지마다(`RunResult::stops`), 기록 순서로. 위치가 없으면 `위치 없음`(FX-STOP) |
| 2e | `[<단계>] <끝>: <위치>` | 줄이 따로 없는 실행의 끝마다(`RunResult::ends`, 기록 판 3의 `run_end`), 기록 순서로, 정지의 줄 뒤. `<끝>`은 7.6절의 낱말, 위치가 없으면 `위치 없음`(FX-END, 7.7절) |
| 2f | `[<단계>] 슬롯 시간 넘김: <위치> · <넘긴 양> · <늦은 것>` | 테스트의 넘긴 슬롯마다(`TestResult::slot_overruns`, 기록 차례), 그 테스트의 줄(2) 바로 뒤. 파일의 setup·teardown에 선 넘긴 슬롯(`FileResult::slot_overruns`)은 그 파일의 줄(2a) 자리 바로 뒤(2a 줄이 없어도), 실행 묶음의 것은 묶음의 줄(3a) 바로 뒤다(회차 3). 판정과 종료 코드를 바꾸지 않는 경고다(꾸러미 SLOT-N2, 아래 「SLOT-C」) |
| 3 | `[<단계>] 끝 상태 <역할> 채널 <채널>: <끝 상태>` | 확인됨이 아닌 끝 상태마다, fold의 순서로 |
| 3a | `[<단계>] 묶음 <이름> · 테스트 <n>[, <판정 낱말> <k>]…[ · 묶음 준비 실패][ · 묶음 중단: <위치>][ · 정리 실패]` | 실행 묶음의 기록(머리에 `suite`가 있다)일 때 한 번, 마지막 줄 앞(꾸러미 SUITE-N2, ADR 0058) |
| 4 | `기록: <실행 폴더>` | 언제나, 마지막 줄 |

- `<단계>`는 `RunResult::source`의 단계 라벨이다: `Simulated` → `시뮬레이션 실행`, `Bench` → `벤치 실행`(3단계).
- **실행 묶음의 줄(3a, 꾸러미 SUITE-N2).** `<이름>`은 머리의 `suite.name`이다. `테스트 <n>`과 `<판정 낱말> <k>`는 프로필 여럿의 요약 행(20.7.1절의 4)과 같은 셈이다: 들어간 테스트와 실행의 끝이 남긴 선택 테스트(`미평가(묶음 중단)` 포함)의 수, 판정 낱말마다의 수(ux 3 판정 축의 차례, 0인 낱말은 없다). 그 뒤는 일어난 것만 이 차례로 붙는다: 묶음 준비가 실패했으면(`RunResult::suite_setup_failed`) ` · 묶음 준비 실패`, 중단 정책이 멈췄으면(`RunResult::suite_stop`) ` · 묶음 중단: <위치>`(위치는 2d행의 꼴: 머리의 그 테스트 입력의 경로, 줄, `[경로 마디]`. 그 테스트의 단계다), 묶음 범위의 정리가 실패했으면(`suite_scope.cleanup_failed`) ` · 정리 실패`. 낱말은 ux 3의 고정 낱말이다. 영어 줄은 `[<stage>] Suite <name> · tests <n>[, <verdict> <k>]…[ · Suite setup failed][ · Suite stopped: <place>][ · Teardown failed]`다. 묶음이 아닌 기록에는 이 줄이 없다. 예(손 기록 `nightly.run.jsonl`의 실행): `[시뮬레이션 실행] 묶음 nightly · 테스트 2, 실패 1, 미평가(묶음 중단) 1 · 묶음 중단: suites\..\tests\fail_current.hbt:3 [file/test:1]`. 시험: `src/output.rs`의 `a_suites_line_counts_its_tests_and_says_what_stopped_it`, `tests/suites/command_line.rs`.
- `<판정>`은 7.2절의 판정 낱말이다. 테스트의 `file_setup_failed`가 참이면 그 뒤에 `, 파일 준비 실패`, `setup_failed`가 참이면 `, 준비 실패`, `cleanup_failed`가 참이면 `, 정리 실패`가 붙는다(여럿이면 그 순서로). 예: `[시뮬레이션 실행] 통과, 정리 실패: <제목>`, `[시뮬레이션 실행] 오류, 준비 실패: <제목>`, `[시뮬레이션 실행] 오류, 파일 준비 실패: <제목>`(파일 `setup`이 실패해 돌지 않은 테스트, `hbs_record.md` 6.3절의 규칙 3).
- `<제목>`은 `TestResult::title` 그대로다.
- 정리 실패의 상세 줄은 파일 요약 뒤에 기록 순서로 둔다(판정 38). `[<단계>] 정리 실패: <입력>:<줄> [<범위>] (<종류>)`로 적는다. 원래 단계가 없는 자원 해제는 위치에 `기록 #<n>`을 쓴다.
- **파일 범위의 줄(2a).** `<낱말>`은 그 파일 범위의 `setup_failed`가 참이면 `파일 준비 실패`, `cleanup_failed`가 참이면 `정리 실패`이고, 둘 다면 그 순서로 `, `로 잇는다(`ux.md` 3절의 고정 문구). `<경로>`는 머리의 `inputs`에서 종류가 `test`이고 다이제스트가 그 파일 범위의 것(`FileResult::input`)인 첫 항목의 경로 글이다(요청에 준 그대로, 6.3절). 그런 항목이 없는 기록(이 판이 쓰지 않은 기록)이면 기록이 그 파일을 부르는 이름인 다이제스트(`sha256:…`)를 쓴다. 엔진의 해제만 있고 잘못된 것이 없는 파일 범위(`engine_released`)는 줄이 없다: 보유는 stderr의 `left-held` 경고가 말한다. 판정과 종료 코드는 기록의 규칙 그대로다(6.2절, `hbs_record.md` 6.3절): 파일 범위의 정리 실패는 아무것도 바꾸지 않고, 파일 준비 실패는 그 파일의 테스트를 오류로 접는다.
  - 1단계의 표에는 2a가 없었다: 1단계 기록에는 파일 범위가 없다. 2단계(계약 29c)의 fold가 `RunResult::files`와 `TestResult::file_setup_failed`를 더했지만 이 표가 그것을 보이지 않아, 파일 `teardown`의 줄이 실패한 실행이 깨끗한 실행과 같은 stdout과 종료 0이었고, 파일 `setup`이 실패한 테스트는 본문의 오류와 같은 줄이었다(단계 전체 검토의 honesty-1과 계약의 문제 1, ER-3). 꾸러미 S2-RF-N 행 r2가 넓혔다.
- `<끝 상태>`는 `지령됨(확인 불가)`, `실패`, `알 수 없음`이다(ux.md 3절, 채널의 끝 상태).
- `<실행 폴더>`는 6.1절 7번의 폴더(절대 경로)의 `Path::display` 글이다.
- 판정 없음인 테스트의 줄에는 `판정 없음`이 오고, 어떤 줄도 그것을 통과라 부르지 않는다(ER-8).
- 시험은 2의 줄을 바이트로 정확히 견준다(단계 라벨, 판정 낱말과 이유, 덧붙는 낱말, 제목). 1, 3, 4의 줄은 있는지를 본다(OD-26). 10절이 시나리오마다 기대 줄을 준다. 2a의 줄은 어느 시나리오와 기준 기록에도 없다: 그 줄과 파일 준비 실패의 낱말은 `src/output.rs`의 단위 시험이 손으로 쓴 줄로 보고, 프로세스 시험 `tests/streams/example`이 실제 시뮬레이터로 파일 `teardown`과 파일 `setup`이 실패하는 실행을 돌려 손으로 쓴 줄과 견준다(20.20절).
- 거부, 고장, 테스트 없음은 stdout의 줄이 아니다. 그것들은 기록에 있고 종료 코드가 말하며, `err`에 8.5절의 줄이 있다.

### 7.2 판정 낱말 (ux.md 3절, 설계 6.7절)

| `Verdict` | 낱말 |
|---|---|
| `Pass` | `통과` |
| `Fail` | `실패` |
| `Inconclusive(r)` | `판정 불가(<이유>)`: `PausedInWindow` 창 안에서 일시 정지, `NoSample` 표본 없음, `EdgeStraddle` 가장자리에 걸침, `ObservationGap` 관측 공백, `TooFewSamples` 표본 부족, `WeakOrigin` 약한 근거, `NoOperator` 운영자 없음, `OperatorTimeout` 운영자 응답 시간 넘김(기록 판 4, 7.9절) |
| `NotEvaluated(r)` | `미평가(<이유>)`: `EarlierFailure` 앞의 실패, `EarlierError` 앞의 오류, `Stopped` 정지(사람의 정지가 끊은 줄, 기록 판 2, 7.6절), 그 밖의 끝이 끊은 줄은 그 끝의 낱말(기록 판 3, 7.6절의 표, 7.8절), `operator`가 끊은 줄은 `NoOperator` 운영자 없음, `OperatorTimeout` 운영자 응답 시간 넘김(기록 판 4, 7.9절). 아직 열지 않은 범위의 결과는 계획 위치와 원인 위치를 함께 표시한다. 각 위치에는 입력 경로(없으면 입력 식별자), 줄, 전체 범위 경로가 들어간다 |
| `Error` | `오류` |
| `Skipped(r)` | `건너뜀(<이유>)`: `NotApplicable` 해당 없음, `FeatureMissing` 필요한 기능 없음 |
| `Aborted` | `중단`. 사람의 정지가 끊은 테스트는 `중단(정지)`, `중단(두 번째 정지)`(`TestResult::stopped`, FX-STOP). 줄이 따로 없는 끝이 끊은 테스트는 `중단(<끝>)`(`TestResult::cut_by`, 7.6절의 낱말, FX-END) |
| `NoVerdict` | `판정 없음` |

- 이유의 낱말은 `hbs_schema.md` 7절의 설계 낱말이다. `FeatureMissing`의 낱말은 설계에 없어 주도 세션이 정했다(꾸러미 S1-C 결정 9절 73, 18절 6).
- 1단계의 fold는 테스트에 `NotEvaluated`와 `Skipped`를 주지 않는다(무게가 없다). 표는 철자 전부를 덮는다.

### 7.3 stderr: 진단 줄 (설계 6.9절)

진단 하나에 줄 하나다.

```
<경로>:<줄>:<칸> <심각도>[<종류>] <메시지>
```

- `<경로>`: 진단을 낸 파일의 경로의 `Path::display` 글(테스트와 프로필은 요청에 준 그대로, 모델은 `resolve_sibling`의 결과, 타입 파일은 `Install`의 경로).
- `<줄>:<칸>`: 그 파일의 글(`TextDocument::parse`)에서 범위 시작의 `TextDocument::position`. 칸은 유니코드 스칼라 수다. TOML 파일은 `parse_toml`이 UTF-8을 이미 보았으므로 글로 읽힌다.
- `<심각도>`: `Severity::as_str()`(`error`, `warning`, `unresolved`). `<종류>`: `Diagnostic::kind`의 글. 심각도가 `unresolved`이고 종류도 `unresolved`이면 `[<종류>]` 없이 `unresolved`만 쓴다(설계 6.9절의 꼴).
- `<메시지>`: `Diagnostic::message` 그대로. 그 글은 진단을 낸 크레이트가 짓는다. 설계 6.9절의 열 줄의 글은 `fixtures/s2/errors/boot.messages`가 기준이다(꾸러미 S2-C 결정 31절의 3, `fix.md`의 C4, `hbs_plan.md` 4.13.3절): 그 말뭉치(`boot.hbt`, `cycle.hbt`)에 `hbs check`가 쓰는 열 줄은 그 파일의 줄과 바이트로 같다(S2-N16a, 20.14절). 그 밖의 메시지 글은 계약이 아니다. 진단의 계약은 경로, 위치, 심각도, 종류, 데이터, 그리고 그 열 줄의 글이다.
- 데이터(`DiagnosticData`)는 메시지 글에만 맡기지 않고 줄 끝에 괄호 하나로 붙인다(HB-12. 진단이 말하는 이름과 파일은 메시지가 아니라 데이터로 든다, `hbs_schema.md` 8.3절):

  | 데이터 | 줄 끝에 붙이는 것 |
  |---|---|
  | `None` | 없음 |
  | `Limit(note)`, `Profile { limit: Some(note), .. }` | ` (한계 <limit> <bound>, <from> <got>)` |
  | `Profile { limit: None, .. }` | 없음 |
  | `SafeOrder { profile, role }` | ` (프로필 <profile>, 역할 <role>)` |
  | `File { input }` | ` (앞 파일 <경로>)` |
  | 이 판이 모르는 갈래(`DiagnosticData`는 `#[non_exhaustive]`) | ` (이 버전이 모르는 값 <그 값의 Debug 글>)`(`ux.md` 3절의 한 꼴. S2-RF-N 행 r2 앞의 판은 값 없이 ` (이 판이 모르는 데이터)`였다, 단계 전체 검토의 계약의 문제 2) |

  - `limit`, `from`은 글 그대로, `bound`, `got`은 양의 표준 글(`hbs_schema.md` 4.3절)이다.
  - `Profile`의 프로필 이름은 붙이지 않는다: `dut-value-missing`의 줄이 그 꼴이고 그 글이 프로필을 이름 짓는다(설계 6.9절 목록 뒤의 `cycle.hbt` 문단. 판단 D-27 앞에는 말뭉치 `cycle.hbt`의 그 줄이 6.9절 목록과 `boot.messages`에 있었다, `hbs_plan.md` 4.13.3절). 한계 주석은 붙인다(`Limit`과 같다).
  - `File`의 `<경로>`는 적재가 읽은 테스트 파일과 그 닫힘의 파일 가운데(테스트 파일의 받은 차례, 파일마다 닫힘의 차례) 그 다이제스트를 가진 첫 파일의 경로이고, 위의 `<경로>`와 같은 글이다. 계획의 데이터는 그 실행이 읽은 파일만 이름 짓는다(`hbs_plan.md` 4.10절의 23). 1단계의 `run`에는 테스트 파일이 하나라 이 데이터가 나지 않았다. S2-N16b부터 `run`도 테스트 파일 여럿을 받아(20.3절) `check`처럼 이 데이터가 난다.
- 순서: 테스트 파일(계획을 지었으면 계획의 진단, 아니면 스크립트의 진단), 프로필, 모델, 타입 파일(적재 순서). 파일 안에서는 진단 목록의 순서. 같은 진단을 두 번 쓰지 않는다.
- 경고와 풀리지 않음도 쓴다(`window-from-send`, `sim-model-missing` 등). 경고는 실행을 막지 않는다.
- 1~6번에서 멈추면 그때까지 읽은 파일의 진단을 쓴다.

### 7.4 stderr: 그 밖

- 8절의 메시지. 모두 `hbs: `로 시작한다.
- 시뮬레이터가 stderr에 쓴 바이트는 받은 그대로 옮긴다. 바꾸거나 머리를 붙이지 않는다.

### 7.5 FR 수정 FX-STOP (판정 96, D-1, GEN-X-08·GEN-R-18의 몫, FR-GAP-7의 콘솔 몫, FR-FNB-13)

이 절은 꾸러미 FX-STOP이 바꾼 동작을 모은다. 결과 줄 밖의 것(종료 코드, 기록 머리의 경로, 제어 상실의 원인, safe order 거부의 안내)도 여기 둔다. 이 문서의 다른 절 가운데 FX-STOP 앞에 쓴 것(6.2, 6.3, 7.1, 20.8, 22.5, 뒤의 「FR 수정 FX-CLI」 절)이 이 절과 다르면 이 절이 맞다. 그 FX-CLI 절의 「제어 줄의 결함(FR-FNB-13)」이 범위 밖이라 남긴 것은 아래 「제어 상실의 원인」이 닫았다.

**결과 줄(7.1, 7.2).** 표의 0, 2, 2b, 2c, 2d행이다. 사람용 글은 두 언어다(영어/한국어):

| 줄 | English | 한국어 |
|---|---|---|
| 0 | `[<stage>] DUT profile: <name>` | `[<단계>] DUT 프로필: <이름>` |
| 2 | `Aborted (Stop)`, `Aborted (Second stop)` | `중단(정지)`, `중단(두 번째 정지)` |
| 2b | `[<stage>] Not evaluated (Stop): <title>` | `[<단계>] 미평가(정지): <제목>` |
| 2c | `[<stage>] Node error: <position> (<phase>: <kind>[ · <text>])` | `[<단계>] 노드 오류: <위치> (<phase>: <kind>[ · <글>])` |
| 2d | `[<stage>] Stop: <position>`, `[<stage>] Second stop: <position>`, 위치 없음은 `No position` | `[<단계>] 정지: <위치>`, `[<단계>] 두 번째 정지: <위치>`, `위치 없음` |

`<위치>`는 정리 실패 줄의 꼴이다(`<입력>:<줄> [<범위>]`). 「정지」「두 번째 정지」는 사람의 조작(설계 7장의 Stop, 두 번째 Stop)의 이름이고 상태 낱말이 아니다. 「DUT 프로필」「노드 오류」「위치 없음」은 화면 라벨이다. 판정 낱말은 ux 3절의 고정 어휘(`중단`, `미평가`)다. 거부, 고장으로 결과 줄이 없던 실행도 이제 0행과 폴더 줄을 쓴다.

**종료 코드.** 사람의 정지가 있는 기록은 2다(`hbs_record.md` 7절). 정지한 `hbs run`도 `run.finished`도 그 값을 말한다.

**기록 머리의 경로(20.8, GEN-R-18의 기록 몫).** `inputs[].path`는 프로젝트 뿌리(A2의 `find_project`, 첫 테스트 파일로 찾은 폴더)에 대한 상대 경로이고 가름표는 `/`다. 경로는 A2처럼 `std::path::absolute`로 절대화한 뒤 뿌리 아래면 그 아래의 이름들이다. 뿌리 밖(제품 팩의 타입 파일 같은 것)이거나 프로젝트가 없으면 받은 글 그대로다. 그래서 같은 프로젝트의 기록은 PC와 호출(`tests\boot.hbt`, `.\tests\boot.hbt`, 앱이 보내는 절대 경로)에 따라 달라지지 않는다. 앱이 보내는 경로 자체는 이 꾸러미의 몫이 아니다(FX-UI2c). 시험: `src/run_inputs.rs`의 단위 시험, `tests/headers/`, `tests/run_digests/`, `tests/streams/example`.

**제어 상실의 원인(22.5, FR-FNB-13).** 엔진 제어의 사건이 기록의 원인이 되는 규칙: 쓰기 실패는 `output_failed`, 입력의 끝(EOF, 읽기 실패, 끝에서 잘린 마지막 줄)은 `eof`, 입력이 열려 있는데 받을 수 없는 줄은 `protocol_fault`. 시험: `tests/fx_stop/`의 `a_wrong_control_line_is_recorded_as_a_protocol_fault`(묻지 않은 응답 한 줄).

**safe order 거부의 안내(FX-ENG1 요청 2).** `safe_order_incomplete`와 `safe_order_interleaved`의 `subject`는 엔진의 영어 기록 글이고, 사전 점검 줄은 그 뒤에 ` · `와 할 일을 콘솔 언어로 붙인다: `Write every role the run opens in safe_order, the roles of each device together` / `이 실행이 여는 역할을 모두 safe_order에 적는다. 한 장비의 역할은 붙여 적는다`, `Write the roles of each device together in safe_order, the roles it leaves out included` / `safe_order에 장비마다 그 장비의 역할을 붙여 적는다. 빠진 역할도 함께 적는다`. 시험: `src/load_text.rs`의 `a_safe_order_refusal_says_what_to_do_in_the_console_language`, `tests/streams/safe_order.rs`.

**시험.** `src/output.rs`의 `a_stopped_run_shows_its_profile_its_cut_and_unrun_tests_its_stops_and_node_errors`, `src/run.rs`의 `stop`(명령줄의 Stop을 재생 상대에 넣어 첫 정지와 두 번째 정지의 결과 줄, 종료 코드, 내보내기를 손 기준 `fixtures/s7/stop/first-stop.*`, `second-stop.*`과 견준다), `tests/fx_stop/`(엔진 모드: 재생 상대의 두 번째 `run.stop`, 실제 시뮬레이터의 디버그 Stop과 그 내보내기 `fixtures/s7/stop/debug-stop.*`).

#### 7.5.1 FR 수정 FX-CLI5: 기록 머리 경로의 종류 (판정 96의 FX-GEN2 요청 1, FX-MRG2 요청 1)

위 「기록 머리의 경로」의 두 꼴은 글만으로 가려지지 않는다(뿌리 밖에서 받은 `other/x.hbt`는 뿌리에서 쓴 경로와 꼴이 같다). 그래서 기록을 쓰는 쪽이 입력마다 그 경로가 무엇인지 적는다: 기록 판 3 머리 `inputs`의 선택 멤버 `path_kind`(`from_root` / `as_received`, `hbs_record.md` 「기록 판 3: 입력 경로의 종류」, `hbs_wire.md` 8.4절).

- **`hbs run`과 엔진 모드의 실행.** 모든 입력에 싣는다. `run_inputs::header_path`가 경로의 글과 함께 그 종류를 정한다: 뿌리 아래의 보통 이름이면 `from_root`, 그 밖(뿌리 밖, 프로젝트 없음, 절대화할 수 없음, 뿌리 아래가 보통 이름이 아님)은 받은 글 그대로이고 `as_received`다.
- **수동 기록**(`bench/manual.rs`). 입력의 경로는 벤치 선택이 받은 글 그대로라 모두 `as_received`다.
- 기준과 견줄 때 그 멤버는 경로와 함께 가린다(`MASKED_HEADER_FIELDS`). 판 1 기준에 견주는 시험은 `support::reissued_header`가 입력마다 가린 멤버를 더한다(`fixtures/s7/paths/path-kind.cases`, 손으로 씀).
- 읽는 쪽(결과 화면이 기록과 문서를 대는 일)은 FX-UI3의 몫이다. `hbs_runs`는 바꾸지 않았다(`Header`에 필드를 더했고 `hbs_runs`는 머리를 구조체 식으로 짓지 않는다).
- 시험: `src/run_inputs.rs`의 `a_header_path_is_from_the_project_root_or_as_received`, `tests/headers/`의 `every_input_says_whether_its_path_is_from_the_root_or_as_received`(예제 프로젝트의 테스트·프로필·모델은 `from_root`, 제품 자리의 타입 파일은 `as_received`; 데모 프로젝트의 프로젝트 자리 타입 파일은 `from_root`; 프로젝트 없는 1단계 실행은 모두 `as_received`), 그리고 머리를 기준과 견주는 시험 모두(입력마다 멤버가 있다).

### 7.6 FR 수정 FX-ENG4 (판정 96의 FX-ENG2 요청 1·6, FX-STOP 요청 2)

**돌지 않은 테스트의 끝(7.1의 2b행).** 실행의 끝이 남긴 선택 테스트는 그 끝의 낱말로 보인다(`hbs_record::NotRunReason`, `hbs_record.md` 기록 판 2 절의 FX-ENG4 하위 절). 낱말은 이유 라벨이고 상태 낱말이 아니다(판정 낱말은 ux 3절의 `미평가`/`Not evaluated`).

| 철자 | English | 한국어 |
|---|---|---|
| `stopped` | `Stop` | `정지` |
| `safety_requested` | `Make safe` | `안전 상태로` |
| `control_lost` | `Control lost` | `제어 상실` |
| `port_lost` | `Port lost` | `포트 상실` |
| `idle_expired` | `Idle limit expired` | `유휴 한계 만료` |
| `pause_expired` | `Pause limit expired` | `일시 정지 한계 만료` |
| `safe_plan_unstored` | `Safety plan not stored` | `안전 계획 저장 안 됨` |
| `suspended` | `Suspend` | `절전` |
| `identity_mismatch` | `Identity mismatch` | `신원 불일치` |
| `run_error` | `Run error` | `실행 오류` |

`NotRunReason`은 `#[non_exhaustive]`다. 이 빌드가 낱말을 모르는 철자는 「이 버전이 모르는 값」과 철자로 보인다(`Value unknown to this version <철자>`, `이 버전이 모르는 값 <철자>`): 지우지 않는다. 줄의 꼴은 `[<단계>] 미평가(<끝>): <제목>`, `[<stage>] Not evaluated (<end>): <title>`이다.

**정지가 끊은 판정 줄(7.2).** `NotEvaluated(Stopped)`의 낱말은 정지의 것이다: `미평가(정지)`, `Not evaluated (Stop)`(FX-ENG2가 더한 철자 `stopped`). 그 갈래가 생겨 7.2절 표의 주석("이 빌드가 읽는 모든 이유가 갈래에 있다")이 다시 맞다.

**종료 코드.** 돌지 않은 테스트가 있는 기록은 2다(`hbs_record.md` 7절. 미완이나 벤치의 미확인 끝 상태는 4가 먼저다). 그래서 `hbs run`과 `run.finished`가 "안전 상태로"로 끝난 시뮬레이션 실행을 0으로 말하지 않는다.

**내보내기.** 돌지 않은 테스트는 끝이 무엇이든 같은 행이다(`not_evaluated`, 그 끝의 철자, 검사 0, JUnit `skipped`). `[run]` 행은 줄이 따로 없는 끝의 철자를 이유에 더한다(`hbs_record.md` 내보내기 판 2 절).

**시험.** `src/output.rs`의 `every_end_has_its_word_for_the_tests_it_left_unrun`(두 언어), `a_test_left_unrun_by_any_end_has_its_line`, `every_verdict_has_its_word_and_its_reason`(`미평가(정지)`), `tests/fx_eng4/`(재생 상대가 첫 테스트의 `main.on`에서 끝나 포트를 잃는 `hbs run`: 결과 줄, 종료 코드 2, 기록의 `not_run`, `hbs export`의 손 기준 `fixtures/s7/ends/port-lost.csv`, `port-lost.xml`. 재생 각본은 `fixtures/s7/ends/port-lost.script`). 다른 끝은 `hbs run`에 콘솔 사건을 넣지 않고는 닿지 않아 엔진 시험(`hbs_engine`의 `tests/stage_three/fx_eng4.rs`)이 기록, 접기, 종료 코드, JUnit·CSV를 본다.

### 7.7 FR 수정 FX-END (판정 96의 FX-ENG4 요청 1, FX-DOC1의 6c·6e)

**끊긴 테스트와 끝의 줄(7.1의 2행과 2e행).** 줄이 따로 없는 끝("안전 상태로", 절전, 한계 만료, 저장되지 않은 안전 계획, 신원 불일치, 실행 오류)이 끊은 테스트는 `중단(<끝>)`이다(`TestResult::cut_by`). 그 끝은 남은 테스트가 없어도 기록의 `run_end` 줄이 있고(`hbs_record.md` 「끝 자체를 적는 줄」), 결과 줄에도 그 줄이 있다: 정지의 줄과 같은 꼴이다. `<끝>`은 7.6절의 낱말이다(이유 라벨이지 상태 낱말이 아니다). 사람의 정지는 지금처럼 정지의 종류로 보인다(`중단(정지)`, `중단(두 번째 정지)`).

| 줄 | English | 한국어 |
|---|---|---|
| 2 | `Aborted (<end>)`, 예: `Aborted (Make safe)` | `중단(<끝>)`, 예: `중단(안전 상태로)` |
| 2e | `[<stage>] <end>: <position>`, 위치 없음은 `No position` | `[<단계>] <끝>: <위치>`, `위치 없음` |

**종료 코드.** `run_end` 줄이 있는 기록은 2다(`hbs_record.md` 7절, 4가 먼저다). 그래서 마지막 테스트를 끊은 "안전 상태로"의 시뮬레이션 실행이 0이나 1이 아니다.

**내보내기.** 끊긴 테스트의 `reason`과 JUnit `message`가 그 끝의 철자이고, `[run]`이 그 끝을 말한다(`hbs_record.md` 내보내기 판 2 절의 FX-END 문장).

**채널 끝 상태의 영어(FX-DOC1 6c).** 3행의 `<끝 상태>` 가운데 `지령됨(확인 불가)`의 영어는 ux 3절 고정 어휘의 `Commanded (unverifiable)`다. 전에는 출처 축의 낱말과 같은 `Commanded (unconfirmed)`였다. 한국어는 그대로다.

**사전 점검 거부의 고정 어휘(FX-DOC1 6e): 고치지 못했다.** 사전 점검 거부 줄(`hbs: [사전 점검] <철자>: <subject>`)은 `src/load_text.rs`의 `refusal_spelling_in`이 짓고 `src/run.rs`·`src/bench/execute.rs`·`src/session.rs`가 부른다. 이 꾸러미의 범위(`output.rs`, `text.rs`) 밖이라 `시뮬레이션할 수 없음`(`cannot-simulate`), `DUT 모델 없음`(`dut-model-missing`), `허용 안 됨`(`driver-not-enabled`) 같은 고정 어휘를 그 줄에 넣지 못했다(FX-END 보고의 요청). 화면 쪽 표는 `hbs_runs::preflight_refusal_text_in`(FX-UI2e)이다. **그 뒤 FX-CLI5가 고쳤다(판정 「FX-END의 요청에 대한 판정」 1).** 줄은 `hbs: [사전 점검] <낱말> · <철자>: <subject>`이고(`[Preflight] Cannot simulate · cannot-simulate: …`), 낱말은 `load_text.rs`의 `PREFLIGHT_WORDS`(세 철자)다. 고정 어휘가 없는 철자는 철자만이다. 표가 화면의 표와 같은 것은 시험 `the_refusal_words_are_the_results_screens`가, 두 언어의 줄은 `a_refusal_says_its_word_of_ux_3_in_each_language_and_its_spelling`이 본다(20.9절).

**시험.** `src/output.rs`의 `an_end_that_cut_the_last_test_is_its_reason_and_has_its_line`(일곱 끝, 위치 있음과 없음), `every_end_state_has_its_fixed_word_in_both_languages`, `tests/fx_end/`(실제 `hbs.exe`와 `hbs-sim.exe`: `fixtures/s7/ends/ecu_a.dut.toml`의 `[identify]`가 모델과 달라 `s2_flash.hbt`의 하나뿐인 테스트가 로드에서 끊긴 실행. 결과 줄, 종료 2, 기록의 `run_end`, 접기, `hbs export`의 손 기준 `fixtures/s7/ends/identity-mismatch.csv`·`.xml`). 다른 끝은 엔진 시험(`hbs_engine`의 `tests/stage_three/fx_end.rs`)이 기록, 접기, 종료 코드, JUnit·CSV를 본다.

### 7.8 FR 수정 FX-ENG5 (판정 96의 FX-END 요청 3a·3b)

**끝이 끊은 판정 줄의 낱말(7.2).** 정지 밖의 끝이 끊은 판정 줄의 이유(`NotEvaluatedReason`의 `safety_requested` 등, `hbs_record.md` 「끝이 끊은 판정 줄과 뒤의 끝」)는 7.6절 표의 그 끝의 낱말로 보인다. 같은 끝이 남긴 테스트의 낱말과 같다. 판정 낱말은 ux 3절의 고정 어휘이고(`미평가`/`Not evaluated`), 끝의 낱말은 이유 라벨이다. 새 상태 낱말은 없다.

| 이유 | English | 한국어 |
|---|---|---|
| `NotEvaluated(SafetyRequested)` 등 | `Not evaluated (<end>)`, 예: `Not evaluated (Make safe)` | `미평가(<끝>)`, 예: `미평가(안전 상태로)` |

이 낱말은 줄 하나를 보이는 자리에서 쓴다: 지금의 결과 줄에서는 막은 줄이 있는 줄(`unrun_line`)과, 판정이 미평가인 테스트의 줄이다. 끝이 끊은 줄은 막은 줄이 없으므로(접기가 거부한다) 지금 결과 줄에 나오지 않지만, 이 빌드가 기록에서 읽는 모든 이유에 낱말이 있다(7.2절 표 뒤의 문장).

**뒤의 끝의 줄(7.1의 2e행).** 실행의 끝 뒤에 받아들여 남은 절차를 건너뛰게 한 끝(예: 첫 정지의 정리 중의 "안전 상태로")은 `RunResult::ends`에 있어 2e행이 그대로 보인다(`[<단계>] 안전 상태로: <위치>`). 테스트의 이유는 첫 끝 그대로다(`중단(정지)`). 건너뛴 정리는 `정리 실패`이고 정리 실패의 상세 줄이 그 끝의 철자를 보인다. 종료 코드는 그대로다(2, 4가 먼저).

**시험.** `src/output.rs`의 `every_end_has_its_word_for_the_lines_it_cut`(두 언어, 열 끝, 미평가 테스트의 줄). `tests/fx_end/`의 실제 `hbs.exe`와 `hbs-sim.exe`: 신원 불일치가 끊은 `s2_flash.hbt`의 19행이 기록에 `not_evaluated(identity_mismatch)`로 있고 접힌다. 결과 줄과 내보내기는 바뀌지 않는다(끊은 줄은 검사가 아니고 막은 줄이 없다).

#### 7.8.1 FR 수정 FX-PORT: 포트 상실이 끊은 판정 줄 (판정 96의 FX-ENG5 요청 1)

포트 상실이 끊은 판정 줄도 기록에 `not_evaluated(port_lost)`로 있다(`hbs_engine.md` 17.12.4절). 낱말은 7.8절 그대로다(`미평가(포트 상실)` / `Not evaluated (Port lost)`). 결과 줄, 종료 코드, 내보내기는 바뀌지 않는다: 끊은 테스트는 지금처럼 `오류`이고 끊은 줄은 검사가 아니며 막은 줄이 없다(10절의 `sim_lost` 줄 그대로).

**기준과 견줌.** 포트를 잃는 실행의 기록은 판 3의 손 기준과 견준다(`hbs_record.md` 「포트 상실이 끊은 판정 줄」): `scenarios::peer::sim_lost`는 `fixtures/s7/ports/a_sim_lost.run.jsonl`, 멈춤 시험은 `hbs_record::fixtures::events_sim_lost_cut`, `streams::stream_faults_with_the_replay_peer`와 `streams::watermark`는 `fixtures/s7/ports/stream_faults.run.jsonl`과 견준다. 그 기준의 머리는 이미 판 3이라 `support::reissued_header`가 `record`를 바꾸지 않고 입력마다 가린 `path_kind`만 더한다(판 1 기준은 지금처럼 둘 다). 머리 시험(`tests/headers`)은 지금처럼 판 1 기준(`fixtures/s2/runs/a_sim_lost`, `stream_faults`)의 머리와 견준다. FX-ASK1이 판을 4로 올린 뒤로는 `reissued_header`가 판 3의 `record`도 4로 바꾼다(7.9절).

### 7.9 FR 수정 FX-ASK1: 사람의 줄 (ADR 0043, GEN-R-21)

명령줄에는 사람에게 물을 통로가 없다. `hbs run`(시뮬레이션과 벤치, 무인 허가 실행 포함)의 호스트는 엔진의 `Effect::Person`마다 그 자리에서 `Input::Person { answer: none }`으로 답한다(`hbs_engine.md` 17.8.1절). 시뮬레이션에서 가상 시간은 흐르지 않는다. 엔진 모드는 클라이언트의 사람에게 묻는다(FX-ASK2, 아래 「엔진 제어의 사람의 줄」).

- `ask`는 `판정 불가(운영자 없음)` / `Indeterminate (No operator)`다. 본문에서는 아무것도 멈추지 않는다. 테스트 준비의 `ask`는 `operator`처럼 그 테스트를 끊고, 준비 실패가 아니다(주도 세션 판정 C1).
- `operator`는 그 테스트를 끊는다. 테스트는 `판정 불가(운영자 없음)`이고, 그 뒤의 판정 줄은 `미평가(운영자 없음)` / `Not evaluated (No operator)`, 정리는 돈다, 다음 테스트가 돈다.
- 시간 넘김의 낱말은 `운영자 응답 시간 넘김` / `Operator did not answer in time`이다(엔진이 실제 시계로 한계를 넘긴 줄). 두 낱말은 `ux.md` 3절의 고정 문구이고 `StatusWord::NoOperator`, `StatusWord::OperatorDidNotAnswerInTime`이 준다.
- 종료 코드는 판정 불가의 1이다(다른 규칙이 먼저 아니면).
- 내보내기 셋은 판 4 기록을 읽는다(`hbs_record.md` 「기록 판 4: 사람의 줄」): 테스트를 정한 `ask`의 답이 관측값, `operator_answer`가 출처다. `operator`가 끊은 테스트는 그 앞에 같은 판정의 줄이 없으면 끊은 `operator` 줄이 근거 줄이고 그 답이 관측값이다(판정 C2).

**시험.** `tests/fx_ask1/`: 실제 `hbs.exe`(얼린 제품)와 `hbs-sim.exe`로 `fixtures/s9/operator/operator.hbt`를 돌린다. 기록이 손 기준 `operator.run.jsonl`(판 4)과 가린 머리 밖에서 바이트로 같고, 결과 줄이 `[시뮬레이션 실행] 판정 불가(운영자 없음): …`이고, 종료 1이며, JUnit·CSV·줄 단위 CSV가 손 기준과 같다. 수정 회차 1: `cut.hbt`(본문의 `operator`만, 준비의 `ask`, 준비의 `operator`가 끊은 테스트 셋)도 같게 돌려 `cut.run.jsonl`과 바이트로 견주고, 셋 모두 판정 불가이고 준비 실패가 없으며, JUnit(`cut.xml`)과 CSV가 손 기준과 같다. `tests/fx_gen/fx_gen2.rs`는 판 3 기준(`layers`)을 `support::reversioned`로 이 판의 머리와 견준다.

## 8. 메시지 표

`<경로>`는 `Path::display`의 글, `<인자>`는 `OsStr::to_string_lossy`의 글(유니코드가 아닌 부분은 U+FFFD), `<다이제스트>`는 `Digest::as_str()`, `<id>`는 타입 id의 글(`supply@1`)이다. 줄 끝은 LF다. 아래 글이 바이트로 계약이다. S1-15의 시험은 행마다 한 사례로 견준다.

영어 열의 중괄호는 출력할 인자 자리다. 이름 없는 자리에는 같은 행에 적힌 경로·위치·값을 그 차례로 넣는다. 오류가 보존한 발췌와 시스템이 준 세부 원문은 언어를 골라도 그대로 보인다.

### 8.1 사용법 오류 (종료 2. 메시지 뒤에 사용법 줄: 첫 인자가 `fmt`면 19.1절의 줄, `check`나 `plan`이면 20.3절의 그 줄, 그 밖은 3.1절의 줄)

| 오류 | 메시지 | English |
|---|---|---|
| `NotUnicode { argument }` | `hbs: 유니코드가 아닌 인자: <인자>` | `hbs: argument is not Unicode: {}` |
| `Unknown { argument }` | `hbs: 알 수 없는 인자: <인자>` | `hbs: unknown argument: {}` |
| `Missing { option: "<command>" }` | `hbs: 명령이 없다. 명령은 run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help이다`(지금의 글, 꾸러미 CSVD가 `convert`를 더했다. FX-CLI3의 글에는 없었다. 그 앞의 글은 20.9절과 FX-CLI 절에 있다. FX-GEN2가 이 행을 지금 동작에 맞췄다) | `hbs: missing command. Available commands: run, fmt, check, plan, export, engine, pack, probe, safe` |
| `Missing { option: "<test.hbt>" }` | `hbs: 빠진 인자: 테스트 파일` | `hbs: missing argument: test file` |
| `Missing { option }` (그 밖) | `hbs: 빠진 인자: <option>` (값이 빠졌거나 빈 글인 때도 같다) | `hbs: missing argument: {option}` |
| `Repeated { option: "<test.hbt>" }` (`hbs plan`의 둘째 테스트 파일, 20.3절) | `hbs: 테스트 파일이 둘이다. plan은 테스트 파일 하나를 받는다` | `hbs: two test files supplied. plan accepts one test file` |
| `Repeated { option }` (그 밖. 둘째 `--dut`는 `plan`과 벤치 실행에서만이다, 20.3.1절) | `hbs: 두 번 쓴 인자: <option>` | `hbs: argument specified twice: {option}` |
| `NotHbt { argument }` (`hbs fmt`의 파일, 19.1절) | `hbs: .hbt 파일이 아니다: <인자>` | `hbs: expected an .hbt file: {}` |
| `NotAName { option, argument }` (`--tag`의 값, 20.3절) | `hbs: <option>의 값이 이름이 아니다: <인자>` | `hbs: {option} requires a name: {}` |

- `Repeated { option: "<test.hbt>" }`은 `plan`의 둘째 테스트 파일이고 S2-N16a부터 `parse_args`가 낸다(20.3절, `tests/args`, `tests/binary`). `NotAName`은 `--tag`의 값이 이름이 아닐 때 S2-N16b부터 `parse_args`가 낸다(20.3절, `tests/args`, `tests/binary`, `src/main.rs`의 단위 시험).
- `NotSupportedYet { option: "<test.hbt>" }`(`run`의 둘째 테스트 파일)의 행 `hbs: 둘째 테스트 파일: 쓸 수 없음(이 단계는 테스트 파일 하나만 받는다)`은 S2-N16b가 없앴다: `run`이 테스트 파일 여럿을 받아 그 갈래를 내는 곳이 없다.

### 8.2 적재 오류 (종료 2, 실행 폴더 없음)

| 오류 | 메시지 | English |
|---|---|---|
| `NotUnicode { path }` | `hbs: <path>: 경로가 유니코드가 아니다` | `hbs: {}: path is not Unicode` |
| `OutPath { path, detail }` | `hbs: --out <path>: 절대 경로로 만들지 못했다: 운영체제 원문: <detail>` | `hbs: --out {}: could not form an absolute path: OS raw text: {detail}` |
| `Input(Read { path, detail })` | `hbs: <path>: 파일을 읽지 못했다: 운영체제 원문: <detail>`(원문 표지는 꾸러미 UXR-L1). S3-CX a의 입력 한도 초과는 `<detail>`이 `쓸 수 없음(입력 한도): 크기 <size>바이트, 한도 <limit>바이트` 또는 `쓸 수 없음(입력 한도): <line>행 길이 <size>바이트, 한도 <limit>바이트`다(뒤에 바뀜, 꾸러미 FU-LIM, main `2461e1b`: 한도 초과는 아래 `Input(Limit)` 행이고 글의 바이트는 같다) | `hbs: {}: could not read file: OS raw text: {detail}` |
| `Input(Limit { path, exceeded })`(꾸러미 FU-LIM) | `hbs: <path>: 파일을 읽지 못했다: <한도의 글>`. `<한도의 글>`은 `hbs_files.md` 35절의 짝을 `--lang`의 언어로 지은 것이다: `쓸 수 없음(입력 한도): 크기 <size>바이트, 한도 <limit>바이트` 또는 `쓸 수 없음(입력 한도): <line>행 길이 <size>바이트, 한도 <limit>바이트` | `hbs: {}: could not read file: {limit}`. `{limit}`은 `Unavailable (input limit): size <size> bytes, limit <limit> bytes` 또는 `Unavailable (input limit): line <line> is <size> bytes, limit <limit> bytes` |
| `Input(PathForm { text })`, 프로필의 파일 이름(`profile_name_of`) | `hbs: <text>: DUT 프로필의 파일 이름은 <이름>.dut.toml이어야 한다`. `<이름>.dut.toml`은 글자 그대로다: 이름을 얻지 못한 오류이므로 채울 이름이 없다 | `hbs: {text}: DUT profile file name must be <name>.dut.toml` |
| `Input(PathForm { text })`, 모델 경로(`resolve_sibling`) | `hbs: <프로필 경로>:<줄>:<칸>: 쓸 수 없는 모델 경로 <text>: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다`. 위치는 프로필에서 `sim` 값의 범위 시작이다 | `hbs: {}:{}:{}: invalid model path {text}: expected a path relative to this file with / separators` |
| `Input(DigestMismatch { path, expected, actual })` | `hbs: <path>: 다이제스트가 다르다: 기대 <expected>, 읽은 바이트 <actual>` | `hbs: {}: digest mismatch: expected {}, read {}` |
| `Text { path, error: InvalidUtf8 { valid_up_to, error_len } }` | `hbs: <path>:<줄>:<칸>: UTF-8이 아니다: <바이트>`. 위치는 바이트 `valid_up_to`의 위치(그 앞까지의 글에서), `<바이트>`는 거기서부터 `error_len` 바이트(없으면 끝까지, 많아야 4)를 `\xNN`으로 쓴 것(16진수 대문자) | `hbs: {}:{}:{}: invalid UTF-8: {shown}` |
| `Toml { path, error: InvalidUtf8 { valid_up_to } }` | 위와 같은 꼴. `<바이트>`는 `valid_up_to`부터 많아야 4바이트 | invalid UTF-8 · §8.2 |
| `Toml { path, error: Syntax { range: Some(r), detail } }` | 두 줄. `hbs: <path>:<줄>:<칸>: TOML이 아니다: 해석기 원문: <detail>`, 그다음 발췌 줄 `  <줄> \| <그 줄의 글>`. 위치는 `r.start`, 그 줄의 글은 줄 끝을 뺀 내용이고 160 스칼라를 넘으면 앞의 160 스칼라와 `…`다. `r.start`가 그 파일 글의 자리가 아니면(문자 경계가 아니면) 아래 `range: None`의 꼴이다 | hbs: <path>:<line>:<column>: invalid TOML: Parser raw text: <detail> |
| `Toml { path, error: Syntax { range: None, detail } }` | `hbs: <path>: TOML이 아니다: 해석기 원문: <detail>` | `hbs: {}: invalid TOML: Parser raw text: {detail}` |
| `Decode { path }` | `hbs: <path>: 내용을 쓸 수 없다(문제 진단 <n>개, 위에 적었다)`. `<n>`은 그 파일의 심각도 `error`인 진단의 수. 프로필 사슬은 모든 층의 진단을 쓴 뒤, 잎부터 처음 error가 있는 파일을 이름 짓는다(S3-CX c). 풀이 오류는 잎에 붙으므로 잎을 이름 짓는다 | `hbs: {}: cannot use contents ({errors} errors listed above)` |

- `Read::detail`, `Syntax::detail`, `OutPath::detail`은 시스템과 해석기의 글 그대로이고 계약이 아니다. 앞의 글이 계약이다. `Syntax::detail`에 줄바꿈이 들어 있으면 바꾸지 않고 그대로 쓴다. 그래서 TOML 오류의 메시지는 두 줄보다 길 수 있다.
- `read_input`은 `PathForm`을 주지 않는다. `Input(PathForm)`의 글은 프로필 파일 이름의 행(`profile_name_of`)이다. 모델 경로의 행은 프로필에서 `sim` 값의 자리를 아는 적재 단계(6.1절 3번)가 짓는다.
- 계약 50의 적재 오류(`AbsolutePath`, `Project`, `ProjectsDiffer`, `Chain`, `TooManyTypes`, `Units`)의 행, 레지스트리의 문제와 이미지 사실의 글, 사전 점검의 거절의 줄은 20.9절이다. 단계 골격(`NotInThisStage`)의 행은 S2-N16b가 그 갈래와 함께 없앴다.

### 8.3 저장 오류 (종료 4)

`<기록>`은 실행 폴더의 `run.jsonl` 경로다.

| 오류 | 메시지 | English |
|---|---|---|
| `Store(Create { path, detail })` | `hbs: <path>: 만들지 못했다: 엔진 원문: <detail>` | `hbs: {}: could not create: Engine raw text: {detail}` |
| `Store(Exists { path })` | `hbs: <path>: 이미 있다. 덮지 않는다` (실행 폴더면 16번 시도한 마지막 이름) | `hbs: {}: already exists. Overwrite refused` |
| `Store(Write { path, detail })` | `hbs: <path>: 쓰지 못했다: 엔진 원문: <detail>` | `hbs: {}: could not write: Engine raw text: {detail}` |
| `Store(Read { path, detail })` | `hbs: <path>: 읽지 못했다: 엔진 원문: <detail>` | `hbs: {}: could not read: Engine raw text: {detail}` |
| `Store(Line { number, error })` | `hbs: <기록>:<number>: 기록 줄이 아니다: <까닭>`. `<까닭>`: `NotObject` → `JSON 객체가 아니다`, `DuplicateKey { key }` → `같은 키가 둘이다: <key>`, `Missing { field }` → `멤버가 없다: <field>`, `WrongType { field }` → `멤버의 꼴이 다르다: <field>`, `Unencodable { detail }` → `쓸 수 없는 값: <detail>` | `hbs: {}:{number}: invalid record line: {}` |
| `Store(UnknownFields { number, fields })` | `hbs: <기록>:<number>: 이 버전이 모르는 멤버: <fields를 ", "로 이은 것>` | `hbs: {}:{number}: member unknown to this version: {}` |
| `Store(SourceMismatch)` | `hbs: 내부 결함: 기록 머리의 대상이 저장소의 원천과 다르다` | `hbs: internal error: record header target differs from store source` |
| `Store(InvalidName { name })` | `hbs: 내부 결함: 실행 폴더 이름을 쓸 수 없다: <name>` | `hbs: internal error: invalid run folder name: {name}` |
| `Store(InvalidName { name })`, 첨부(21.2절의 `Capture`. 잡기의 이름이 Windows가 장치에 쓰는 이름이다, `hbs_run_store.md` 13절의 19) | `hbs: 잡기 <name>의 첨부 파일 이름을 쓸 수 없다: Windows가 장치에 쓰는 이름이다` (S2-N16b, 꾸러미 S2-C 결정 46절의 2. 내부 결함이 아니다: 이름은 테스트 파일이 지었다) | `hbs: invalid attachment name for capture {handle}: reserved Windows device name` |
| `Store(DigestMismatch { expected, actual })` | `hbs: 내부 결함: 저장할 입력의 다이제스트가 다르다: 기대 <expected>, 실제 <actual>` | `hbs: internal error: input digest mismatch: expected {}, actual {}` |
| 다시 읽은 기록 끝의 찢긴 바이트(6.1절) | `hbs: <기록>: 마지막 줄이 찢겼다. 기록이 미완이다` | `hbs: {}: truncated final line. Incomplete record` |

- 실행 폴더가 생긴 뒤의 저장 오류면 그다음 줄에 `hbs: 기록이 미완이다: <실행 폴더>`를 쓴다. `create_run` 자체의 실패에는 이 줄이 없다: 호스트는 그 폴더를 받지 못했다(6.1절).
- 첨부(21.2절의 `Capture`)의 저장 오류에서 `<기록>`은 그 첨부 파일 `<실행 폴더>\attachments\<잡기>.jsonl`이다(`hbs_run_store.md` 2절): 코덱이 거절한 첨부 줄의 번호는 그 파일의 것이다(`hbs_run_store.md` 13절의 17). 경로를 지닌 오류(`Create`, `Exists`, `Write`)는 그 경로다. 첨부의 저장 오류는 기록 줄의 저장 오류처럼 실행을 멈춘다(6.1절, 21.3절의 "중단 길").

### 8.4 엔진과 fold (종료 4)

| 오류 | 메시지 | English |
|---|---|---|
| `Engine(ContextMismatch { role })` | `hbs: 내부 결함: 계획의 <role> 역할이 선언과 맞지 않는다` | `hbs: internal error: planned role {} does not match the declaration` |
| `Engine(Unsupported { role, member, cause: DerivedReading })` | `hbs: 쓸 수 없음(<role>.<member>: 이 판의 추출기는 이 파생 읽기의 선언을 읽지 못한다)` (FX-ENG3 요청 2, FX-GEN2: FX-ENG3부터 엔진은 파생 읽기를 그 패턴으로 읽는다. 이 갈래는 추출기가 읽지 못하는 선언에만 선다, `hbs_engine.md` 3.1절. 그 앞의 글은 `이 판의 엔진은 파생 읽기를 읽지 않는다`였다) | `hbs: Unavailable (<role>.<member>: the extractor of this version does not read this derived reading's declaration)` |
| `Engine(Unsupported { role, member, cause: SafeVerbRule })` | `hbs: 쓸 수 없음(<role>.<member>: 안전 동작은 안전 쪽으로 de_energize이고 매개변수가 없어야 한다)` (계약 변경 S3-CS 행 CS-a, 2단계의 `SafeVerbParams`와 그 글 `이 판의 엔진은 필수 매개변수가 있는 안전 동작을 부르지 않는다`를 대신한다. 역할의 타입이 안전 동작의 규칙(`hbs_catalog.md` 26.1절, 관문 I3)을 어긴다: 팩 자리의 타입은 복호기가 이미 거부하므로 이 줄은 손으로 지은 타입에만 선다, `hbs_engine.md` 3절) | `hbs: Unavailable (<role>.<member>: A safe action must de_energize toward safety and take no parameters)` |
| `Engine(Unsupported { role, member, cause: StartArguments })` | `hbs: 쓸 수 없음(<role>.<member>: 이 판의 엔진은 start의 인자를 보내지 않는다)` (계약 변경 S3-CS 행 CS-a, 묶음 B의 이름 붙은 한계 7, 꾸러미 S2-C 결정 57절의 3. `<member>`는 그 `start`의 스트림이다. 계획기가 채운 기본값도 인자다, `hbs_engine.md` 3절) | `hbs: Unavailable (<role>.<member>: This engine version cannot send start arguments)` |
| `Engine(UnexpectedInput { detail })` | `hbs: 내부 결함: 엔진이 호스트의 입력을 받지 않았다: 엔진 원문: <detail>` | `hbs: internal error: engine refused host input: Engine raw text: {detail}` |
| `Engine(AlreadyFinished)` | `hbs: 내부 결함: 끝난 엔진에 입력을 넣었다` | `hbs: internal error: input after engine finished` |
| `Fold(NoHeader)` | `hbs: <기록>: 기록이 아니다: 머리가 없다` | `hbs: {record}: invalid record: header missing` |
| `Fold(UnknownRecordVersion { record })` | `hbs: <기록>: 기록이 아니다: 모르는 기록 판 <record>` | `hbs: {record}: unsupported record version {version}` |
| `Fold(OutOfOrder { n })` | `hbs: <기록>: 기록이 아니다: 줄 번호가 어긋난다(n <n>)` | `hbs: {record}: invalid record: line number out of sequence (n {n})` |
| `Fold(AfterTail { n })` | `hbs: <기록>: 기록이 아니다: 꼬리 뒤에 줄이 있다(n <n>)` | `hbs: {record}: invalid record: line after trailer (n {n})` |
| `Fold(MixedSource { n })` | `hbs: <기록>: 기록이 아니다: 원천이 머리와 다른 줄(n <n>)` | `hbs: {record}: invalid record: line source differs from header (n {n})` |
| `Fold(Misplaced { n })` | `hbs: <기록>: 기록이 아니다: 자리가 없는 줄(n <n>)` | `hbs: {record}: invalid record: line has no position (n {n})` |
| `Fold(TooDeep { n })` | `hbs: <기록>: 기록이 아니다: 범위가 64겹보다 깊은 줄(n <n>)` (64는 `hbs_record::MAX_SCOPE_DEPTH`, `hbs_record.md` 6.1절) | `hbs: <record>: invalid record: scope exceeds 64 levels (n <n>)` |

- 엔진 오류 뒤에는 8.3절의 끝 줄 `hbs: 기록이 미완이다: <실행 폴더>`를 쓴다. `UnexpectedInput::detail`은 계약이 아니다.
- 단계 골격의 행은 남지 않았다. 이 절의 `Engine(NotInThisStage)`, `Fold(NotInThisStage)`, 8.3절의 `Store(NotInThisStage)`와 `NotInThisStage`의 `<까닭>`은 그 골격의 갈래를 없앤 꾸러미(S2-N14, S2-N11, S2-N13, S2-N12)가 그 갈래와 함께 없앴고, `CliError::NotInThisStage`와 20.9절의 그 행은 S2-N16b가 없앴다. 이 크레이트에 `NotInThisStage`는 없다. 글은 `src/text.rs`의 단위 시험(`the_engine_and_fold_errors_have_the_words_of_8_4`, `the_fold_errors_of_contract_29c_name_their_line`)이 본다.
- `ContextMismatch { role }`의 줄은 그 역할에서 계획이 선언과 맞지 않는 모든 경우를 덮는다: DUT 프로필의 역할과 그 타입, 레지스트리의 타입, 안전 동작과 확인 읽기, 폴링 주기, 노드가 부르는 동작·읽기·필드, 동작의 인자 이름(선언에 없는 인자, 빠진 필수 인자)이다(`hbs_engine.md` 3절). 계획과 선언의 어긋남을 말하는 엔진 오류의 갈래는 이것 하나다. 프로필 `[identify]`의 조건이 묶이지 않는 것은 사용자의 프로필 잘못이고 이 줄이 아니다: 사전 점검이 엔진과 같은 규칙(`hbs_plan::identity_check`)으로 묶어 `identify-unbound`로 실행을 거절하므로(20.7절의 8, 종료 2, 시뮬레이터를 띄우지 않는다) `run`이 지은 계획에서 엔진은 그 갈래로 이 줄을 내지 않는다(꾸러미 S2-RF-N 행 r1, 단계 전체 검토의 e2e-1).

### 8.5 고장과 그 밖의 호스트 메시지 (종료 코드는 fold가 정한다)

| 때 | 메시지 | English |
|---|---|---|
| `fault` `launch_failed` | `hbs: 시뮬레이터를 띄우지 못했다: <sim_host 경로>: <까닭>` (6.4절, 11.2절) | `hbs: could not start simulator: {}: {reason}` |
| `fault` `handshake_failed` | `hbs: 시뮬레이터와 첫 요청이 맞지 않았다: <까닭>` (11.2절) | `hbs: simulator handshake failed: {reason}` |
| `fault` `open_failed` | `hbs: 역할 <역할>의 장비를 열지 못했다: <까닭>` (11.2절) | `hbs: could not open device for role {role}: {reason}` |
| `fault` `port_lost` | `hbs: 시뮬레이터와의 연결을 잃었다: <까닭>` (6.5절, 11절) | `hbs: simulator connection lost: {reason}` |
| `fault` `sim_not_exited` | `hbs: 시뮬레이터가 <reap> 안에 끝나지 않았다. 끝내지 않는다` (`<reap>`은 ms 정수와 ` ms`), `Failed`면 `hbs: 시뮬레이터가 끝났는지 알 수 없다: <글>` | `hbs: simulator did not exit within {}. Termination withheld` |
| 시뮬레이터는 끝났으나 남은 프로세스와 출력의 끝을 확인하지 못함(6.6절의 4, `Unsettled`). 기록하지 않고 종료 코드도 그대로다 | `hbs: 시뮬레이터는 끝났다. 남은 프로세스와 출력의 끝을 <reap> 안에 확인하지 못했다`, 기다림이 오류로 끝났으면 `hbs: 시뮬레이터는 끝났다. 남은 프로세스와 출력의 끝을 확인하지 못했다: <글>` | `hbs: simulator exited. End of its remaining processes and output unconfirmed within {}`, `hbs: simulator exited. End of its remaining processes and output unconfirmed: {error}` |
| 정적 검사가 계획을 거부함(6.1절 8번) | `hbs: 정적 검사가 계획을 거부했다(진단 <n>개). 테스트를 돌리지 않았다`(지금의 글. FX-GEN2가 이 행을 맞췄다: 그 앞의 행은 `사전 점검이`였다). `<n>`은 `refused` 줄의 진단 수. 계약 25의 사전 점검(`preflight`)이 거절한 실행은 이 줄 대신 거절마다 20.9절의 줄이다(20.7절의 8, 20.19절의 8) | `hbs: static check refused the plan ({diagnostics} {noun}). Tests did not run` (`{noun}`은 1이면 `diagnostic`, 아니면 `diagnostics`` |
| 테스트가 없음(6.1절 9번) | `hbs: 테스트가 없다. 시뮬레이터를 띄우지 않았다` | `hbs: no tests. Simulator was not started` |
| 선택(`--test`, `--tag`)이 테스트가 있는 계획의 어느 테스트도 고르지 않음(`Preflight::selected`가 빔, 20.7절의 9) | `hbs: 선택(--test, --tag)이 아무 테스트도 고르지 않았다`. 거절이 아니다: 실행은 그대로 돌고 아무 테스트도 돌지 않아 종료 3이다. 시뮬레이터를 띄우기 전에 쓴다(꾸러미 S2-RF-N 행 r2, 단계 전체 검토의 계약의 문제 4: 이 줄이 없으면 제목을 잘못 쓴 `--test`가 말없이 "돈 테스트 없음"이 된다) | `hbs: no tests matched the selection (--test, --tag)` |
| `device.close`나 `shutdown`의 오류 응답 | `hbs: 끝내는 요청에 오류 답: <종류의 철자> <detail>` (`detail`이 없으면 종류만) | `hbs: shutdown error: {kind} {detail}` |
| `device.close`나 `shutdown`의 알아듣지 못한 응답 | `hbs: 끝내는 요청에 알아듣지 못한 답: <원문>` | `hbs: unrecognized shutdown response: {raw}` |
| `device.close`나 `shutdown`, 또는 6.1절의 안전화의 `device.safe`의 응답이 한도 안에 없음 | `hbs: 끝내는 요청에 <sim_reply> 안에 답이 없다` | `hbs: no shutdown response within {}` |
| `device.close`나 `shutdown`, 또는 6.1절의 안전화의 `device.safe`가 쓰기 전에 거절되거나 응답 전에 연결이 끝남. 21.3절의 중단 길이 걸린 교환의 답을 기다리는 동안 연결이 끝나거나 `device.credit`이 쓰기 전에 거절됨도 같다 | `hbs: 시뮬레이터를 끝내는 중에 연결을 잃었다: <까닭>` (6.6절. `fault` 줄이 아니고 기록에 들지 않는다. `<까닭>`은 아래 표의 글이고 6.5절의 규칙대로 그 순간의 실제 이유다) | `hbs: connection lost during simulator shutdown: {reason}` |
| 21.3절의 중단 길이 기다린 걸린 교환의 응답이 한도 안에 없음 | `hbs: 실행을 멈추는 중에 걸린 요청에 <sim_reply> 안에 답이 없다. 안전화 요청을 보내지 않았다` (S2-N16b. 그 뒤 연 채널마다 아래의 `알 수 없음` 줄) | `hbs: pending request timed out after {} during stop. No safety request was sent` |
| 6.1절의 안전화의 `device.safe`에 오류 응답 | `hbs: 역할 <역할>의 안전화 요청에 오류 답: <종류의 철자> <detail>` (`detail`이 없으면 종류만) | `hbs: safety request error for role {role}: {kind} {detail}` |
| 6.1절의 안전화의 `device.safe`에 알아듣지 못한 응답 | `hbs: 역할 <역할>의 안전화 요청에 알아듣지 못한 답: <원문>` | `hbs: unrecognized safety response for role {role}: {raw}` |
| 6.1절의 안전화의 `device.safe`에 `done`이지만 그 역할의 연 채널을 지령했다고 하지 않은 응답 | `hbs: 역할 <역할>의 안전화 요청에 지령했다고 하지 않은 답: <원문>` | `hbs: safety response for role {role} did not confirm a command: {raw}` |
| 6.1절의 안전화가 지령되었다고 확인하지 못한 연 채널 | `hbs: 끝 상태 <역할> 채널 <채널>: 알 수 없음` (ux.md 3절의 채널의 끝 상태. 기록에 들지 않는다) | `hbs: end state of {role} channel {channel}: Unknown` |
| 받은 `Message`(묶음 A 밖) | `hbs: 시뮬레이터가 보낸 알아듣지 못한 메시지: <원문의 앞 512바이트를 UTF-8로 읽은 글>` | `hbs: unrecognized simulator message: <excerpt>` |
| 엔진이 돌지 않는 동안(시작 전, `Finished(Completed)` 뒤의 닫기) 받은 `device.event` 가운데 21.3절의 1~3을 지나지 못한 것이 있음. 세션의 끝(6.6절의 4 뒤) | `hbs: 엔진이 돌지 않는 동안 받은 device.event를 버렸다: <까닭마다 "<까닭> <n>개">`. `<까닭>`은 검사의 차례로 `읽히지 않는 메시지`(1), `모르는 구독의 메시지`(2), `credit 없이 보낸 메시지`(3)이고 `, `로 잇는다. 0개인 까닭은 쓰지 않는다. 기록에 들지 않는다(21.9절의 5, S2-N16b 수정 회차, 꾸러미 S2-C 결정 51절의 C7) | `hbs: discarded device.event received while the engine was idle: <counts>` |
| 어댑터의 요청에 답하는 `unsupported`가 연결이 살아 있는데 쓰기 전에 거절됨(`Closed`가 아닌 거절). 세션의 끝(6.6절의 4 뒤) | `hbs: 어댑터의 요청 <n>개에 unsupported 답을 보내지 못했다: 쓰기 전에 거절되었다` (21.9절의 6, S2-N16b 수정 회차, 꾸러미 S2-C 결정 51절의 C12) | `hbs: could not send unsupported responses to {count} adapter {noun}: refused before write`(`{noun}`은 1이면 `request`, 아니면 `requests`. 꾸러미 UXR-FIN2) |
| `Event::Fault(오류)` | `hbs: 시뮬레이터의 줄을 읽지 못했다: <오류의 글>` | `hbs: could not read simulator line: <detail>` |
| `Event::Dropped(count)` | `hbs: 시뮬레이터의 메시지 <messages>개와 형식 위반 <faults>개를 버렸다` | `hbs: discarded <messages> simulator messages and <faults> protocol faults` |
| `Event::StderrDropped(loss)` | `hbs: 시뮬레이터의 stderr <bytes>바이트를 버렸다` | `hbs: discarded <bytes> simulator stderr bytes` |
| 실행 파일 경로를 모름(2.1절의 2) | `hbs: 실행 파일의 경로를 알 수 없다: 운영체제 원문: <오류의 글>` | `hbs: executable path unknown: OS raw text: {text}` |
| 사용자 팩 자리를 모름(2.1절의 2, known-folder 호출의 실패. 계약 변경 S3-CS) | `hbs: 사용자 팩 자리를 알 수 없다: <폴더> 폴더를 얻지 못했다(<코드>): 운영체제 원문: <글>`. `<폴더>`는 물은 known folder(`RoamingAppData`, `LocalAppData`), `<코드>`는 `HRESULT`의 16진(`0x`와 8자리), `<글>`은 시스템의 글(계약이 아니다). 호출이 없는 시스템은 `hbs: 사용자 팩 자리를 알 수 없다: 이 시스템에는 <폴더> 폴더를 묻는 호출이 없다`. 종료 코드 2, 아무것도 읽지 않았다 | `hbs: user pack location unknown: could not obtain {} folder ({code:#010x}): OS raw text: {detail}` |
| `Output { detail, code }` | `hbs: 결과를 쓰지 못했다: 운영체제 원문: <detail>`. 종료 코드는 `code`(기록의 fold)다(6.2절) | `hbs: could not write results: OS raw text: {detail}` |

고장 줄의 `<까닭>`은 그 `fault` 줄의 자세한 것(`kind`와 `text`)에서 짓는다. `<text>`는 자세한 것의 `text` 그대로다.

| 자세한 것의 `kind` | `<까닭>` | `Reason` |
|---|---|---|
| `stdout_closed` | `출력이 닫혔다` | `Output closed` |
| `pipe_read_failed` | `출력을 읽지 못했다: <text>` | `Could not read output: <text>` |
| `pipe_write_failed` | `입력에 쓰지 못했다: <text>` | `Could not write input: <text>` |
| `connection_fault` | `연결이 고장으로 끝났다: <text>` | `Connection failed: <text>` |
| `owner_dropped` | `호스트가 연결을 놓았다` | `Host released the connection` |
| `input_closed` | `입력이 닫혔다` | `Input closed` |
| `deadline` | `<sim_reply> 안에 답이 없다` (`<sim_reply>`는 ms 정수와 ` ms`) | `No response within <sim_reply>` |
| `not_understood` | `알아듣지 못한 답: <text>` | `Unrecognized response: <text>` |
| `transport` | `요청을 보내지 못했다: <text>` | `Could not send request: <text>` |
| `unencodable` | `보낼 수 없는 인자: <text>` | `Unencodable argument: <text>` |
| `launch` | `<text>` | `<text>` |
| `protocol` | `다른 프로토콜 <text>` | `Different protocol <text>` |
| `manifest` | `다른 타입 목록 다이제스트 <text>` | `Different type manifest digest <text>` |
| 오류 종류의 철자(`rejected`, `unsupported` 같은 것, 11.2절) | `오류 답 <kind>`, `text`가 있으면 그 뒤에 ` <text>` | `Error response <kind> [<text>]` |

- 앞의 열 행은 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 목록 그대로다(같은 낱말, 같은 순서). 뒤의 넷은 연결의 끝이 아닌 고장의 자세한 것이고 이 문서가 정한다(18절 9).
- `<원문>`과 `not_understood`의 `<text>`는 받은 JSON 글 그대로다. 그 원문은 기록의 자세한 것(`text`)과 같은 글이다.
- `hbs_rpc` 오류의 글은 `hbs_rpc::Error`의 `Display`이고 계약이 아니다.
- 계약 29f의 줄(`log`와 세는 줄)과 포트를 잃은 이유 둘(`credit_exceeded`, `subscription_unknown`)의 `<까닭>`은 21.5절, 21.6절이다(S2-N16b).

## 9. 연결 모듈 (I12, HB-11)

S3-N4l 뒤 연결·구독·응답 판정의 구현은 hbs_link에 있다(계약 32b). 아래의 단일 시뮬레이터 규칙과 기존 기준 바이트는 유지한다. CLI의 link 모듈은 그 표면을 가져오기만 하고, catalog의 선택된 선언을 작은 값으로 옮긴다. 다중 접속점·안전 사다리·수신 reserve 8·SafeOnEof의 현재 규칙은 hbs_link.md를 따른다. 원시 invoke를 금지하는 CLI 소스 시험은 예외 모듈 없이 모든 src를 검사한다.

- 한 모듈 `src/link.rs`가 실행의 `hbs_rpc` 연결을 혼자 쥔다. 시뮬레이터를 띄우는 것(`connect_device`, `LaunchSpec`)도 그 모듈만 한다.
- 장비 호출의 입구는 그 모듈의 하나뿐이고 `CheckedCall`을 값으로 받는다. 그 입구가 `into_parts`로 열어 `hbs_wire::device::Invoke`로 바꾸고 한 번 보낸다. 다시 보내지 않는다(I7).
- 다른 모듈은 연결, 띄우기, invoke 메서드와 그 본문, 연결에 요청을 보내는 메서드, 확인된 호출 열기를 이름으로 부르지 않는다. 시험 `link`가 `src/` 아래 `link.rs` 밖의 모든 `.rs`에서(줄 주석은 빼고) 이것들이 없음을 본다: 식별자 `connect_device`, `Connection`, `LaunchSpec`, `DeviceInvoke`, `Invoke`(`hbs_wire::device::Invoke`), `into_parts`, 메서드 호출 `.request(`와 `.request_in(`(같은 이름의 변수와 필드는 호출이 아니다), invoke 메서드의 전송 이름(`Method::DeviceInvoke.as_str()`의 글). 그래서 `link.rs`가 내준 연결을 받아 `Invoke` 본문을 짓거나 `device.invoke`를 `request_in`으로 보내는 둘째 길도 잡힌다. 이 시험은 계약 때의 것이고 S1-15 뒤에도 그대로 남았다(`tests/link/`).
- 이것은 한 크레이트 안의 모듈 비공개와 검토다. 3단계에서 `hbs_link`가 호스트 고리를 맡을 때 크레이트 경계가 된다. invoke 길을 그 크레이트에 가두는 훑기 규칙은 주도 세션의 도구 일이다(계획 계약 21). 뒤에 바뀜(꾸러미 FU-TOOL, main `e7fef78`): 그 훑기는 gate의 `layers` 단계에 있다. `tools/policy/layers.json`의 `api` 규칙 `invoke-path`가 `hbs_link`, 그 항목을 정의하는 `hbs_wire`와 `hbs_engine`, `device.invoke`를 받아 해석하는 쪽(`hbs_adapter`, 드라이버, `hbs_simhost`) 밖의 모든 크레이트에서 `hbs_wire::device::Invoke`, `hbs_wire::device::Method::DeviceInvoke`, 식별자 `into_parts`를 거부한다. 크레이트의 `tests\` 폴더는 이 규칙만 읽지 않는다(`testsFolder: skip`): 이 절은 소스의 길을 정했고, 시험은 본 호출을 해석하려고 그 이름을 부른다. 연결과 띄우기의 이름(`connect_device`, `Connection`, `LaunchSpec`, `.request(`)는 다른 크레이트가 자기 프로토콜에 쓰므로 규칙에 넣지 않았고, 위의 시험 `link`가 그대로 본다([tools/README.md](../../tools/README.md)의 정책 결정 38).

## 10. 시나리오의 기대 출력 (ACC-1.6)

기준 기록과 `hbs_record::fixtures::result_<id>()`, `exit_<id>()`에서 손으로 쓴 것이다. 마지막 줄 `기록: <실행 폴더>`는 모든 시나리오에 있고 아래에 적지 않았다. 시험 `scenarios`가 이 줄들이 계약 19의 fold fixture와 7.1, 7.2절의 규칙으로 맞는지 본다.

| id | 종료 | stdout의 줄(폴더 줄 앞) |
|---|---|---|
| `pass` | 0 | `[시뮬레이션 실행] 통과: Power on draws nominal current` |
| `fail_current` | 1 | `[시뮬레이션 실행] 실패: Power on draws high current` |
| `fail_teardown` | 1 | `[시뮬레이션 실행] 실패: Current is in range from the first sample`, `[시뮬레이션 실행] 통과: Power on draws nominal current after a failed test` |
| `limit_static` | 2 | 없음 |
| `foreign_setpoint` | 2 | `[시뮬레이션 실행] 오류: Output stays off when the setpoint is foreign` |
| `nothing` | 3 | 없음 |
| `no_verdict` | 0 | `[시뮬레이션 실행] 판정 없음: Output switches without a check` |
| `peer_faults` | 4 | `[시뮬레이션 실행] 판정 없음: Output is switched on and left on`, `[시뮬레이션 실행] 오류: Device rejects a setting`, `[시뮬레이션 실행] 오류: Device fails a setting`, `[시뮬레이션 실행] 오류: Request is not sent`, `[시뮬레이션 실행] 오류: Adapter rejects a request`, `[시뮬레이션 실행] 오류: Outcome of switching off is not known`, `[시뮬레이션 실행] 오류: Connection fails while switching off`, `[시뮬레이션 실행] 오류: Reading has an origin this version does not know`, `[시뮬레이션 실행] 오류: Reading has a value outside its type`, `[시뮬레이션 실행] 통과: Reading has no earlier time bound`, `[시뮬레이션 실행] 끝 상태 main 채널 1: 실패` |
| `sim_lost` | 4 | `[시뮬레이션 실행] 오류: Power on draws nominal current`, `[시뮬레이션 실행] 끝 상태 main 채널 1: 알 수 없음` |

- stderr에 있어야 하는 줄: `pass`, `fail_current`, `fail_teardown`(둘), `sim_lost`(`pass.hbt`를 돈다)는 `always` 줄의 경고 `window-from-send`(7.3절). `limit_static`은 `limit-exceeded` 진단과 8.5절의 거부 줄. `nothing`은 8.5절의 "테스트 없음" 줄. `sim_lost`는 8.5절의 `port_lost` 줄(`출력이 닫혔다`).
- 계약 25의 정적 검사가 더한 경고(S2-N9b, `hbs_plan.md` 4.13.4절의 짝 `plan_<id>_s2()`가 가진 진단): `pass`, `fail_current`, `sim_lost`는 9행 `expect`의 `needs-hold`(9:7, 창 안의 `for` 없는 범위), `fail_teardown`은 둘째 테스트 18행의 `needs-hold`(18:7. 첫 테스트 8행은 `always`라서 없다), `foreign_setpoint`는 4행 `main.on`의 `energize-unset`(4:3, 앞선 `main.set`이 없다). 경고라서 실행을 막지 않고 종료 코드, stdout, 기록은 그대로다. `limit_static`, `nothing`, `no_verdict`, `peer_faults`는 더한 것이 없다(`hbs_plan.md` 4.13.4절: 1단계 `registry_std()`의 `supply@1`은 `pair`를 선언하지 않으므로 `peer_faults` 6행에 `left-held`가 없다).
- 시험 `scenarios`는 이 줄들과 위의 `hbs:` 줄 밖의 stderr 줄이 없다는 것을 본다. 진단 줄은 경로, 위치, 심각도, 종류와 줄 끝의 데이터로 견주고 메시지 글은 견주지 않는다(7.3절: 그 글은 계약이 아니다).
- S2-N16b부터(20.4절의 적재기와 2단계 std 팩): 기준 기록과 대화록은 2단계의 다시 낸 기준 `a_<id>`(`fixtures/s2/runs/`, `fixtures/s2/transcripts/`)이고 종료 코드와 stdout의 줄은 위 표 그대로다. 2단계에는 stderr의 첫 `hbs:` 줄이 모든 시나리오에서 사용자 팩 자리의 줄 `hbs: 팩 자리 user: 쓸 수 없음(이 단계에서 읽지 않음)`(20.9절)이었다. 계약 변경 S3-CS 뒤로 `hbs.exe`는 사용자 자리를 읽고, 사용자 팩이 없는 PC(기준의 PC)에서는 그 줄이 없다(4절, 20.9절). `peer_faults`에는 6행 `main.on`의 `left-held`(6:3) 경고가 더해진다: 2단계 std 팩의 `supply`는 `on`의 상태 쌍을 선언한다(꾸러미 S2-C 결정 31절의 5와 6). 위 글머리의 "1단계 `registry_std()`"는 1단계 std 팩을 말한다.

## 11. 응답 대응표 (ER-3, FB-2, FB-5, I7, OD-41)

호스트가 장비 호출의 결과를 엔진에 넘기기 전에 하는 것이다. 이 대응은 엔진이 왜 물었는지에 기대지 않는다. 묶음 B와 2단계의 열기 답은 11.3절이다(계약 29f). 받은 본문은 `hbs_wire`의 `Body::decode`로 읽고, 값은 `value_from_wire`로 선언에 대 본다.

### 11.1 `device.invoke` → `CallReply`

| 호스트가 본 것 | `CallReply` | 기록되는 자세한 것 |
|---|---|---|
| 결과, `outcome` `done`, 모르는 멤버 없음, 동작이면 `values`가 비었고, 읽기면 `values`가 그 읽기가 선언한 필드를 정확히 하나씩 갖고(값 하나짜리 읽기는 읽기 이름의 필드 하나), 값마다 `value_from_wire`가 받고, 출처가 이 판이 아는 철자이고 그 읽기가 선언한 출처(상한)보다 높지 않고, 시계가 이 판이 아는 철자 | `Done { values }`(집계 읽기는 값이 없는 선언 필드를 빼도 되고, 근거가 있어야 하며 `Aggregate { values, basis }`다, 그 밖의 답에 근거가 있으면 알아듣지 못함: `hbs_wire.md`의 「집계의 근거」). `values`는 응답의 순서로 `Observed { name, value, origin, t, clock }`이고 `t`와 `clock`은 알린 그대로다 | 없다 |
| 결과, `outcome` `rejected`, 모르는 멤버 없음, `values` 빔 | `DeviceRejected` | `{kind: rejected}` |
| 결과, `outcome` `failed`, 모르는 멤버 없음, `values` 빔 | `Failed` | `{kind: failed}` |
| 오류, 종류 `rejected`, `unsupported`, `out_of_range` | `AdapterRejected` | `{kind: <종류의 철자>, text: <detail>}`(`detail`이 없으면 `text` 없음) |
| 오류, 종류 `not_sent` | `NotSent` | `{kind: not_sent, text: <detail>}` |
| 오류, 종류 `outcome_unknown` | `Unknown(AdapterSaidUnknown)` | `{kind: outcome_unknown, text: <detail>}` |
| 오류, 종류 `io` | `Unknown(Io)` | `{kind: io, text: <detail>}` |
| 요청을 쓴 뒤 알아듣지 못한 것 전부: 모르는 `outcome`, 출처, 시계, 오류 종류의 철자, 모르는 멤버, 복호되지 않는 본문, 선언에 없는 필드나 빠진 필드, 타입에 맞지 않는 값, 상한보다 높은 출처, `done`이 아닌데 값이 있음 | `Unknown(NotUnderstood)` | `{kind: not_understood, text: <받은 result나 error 멤버의 JSON 글 그대로>}` |
| `sim_reply` 안에 응답이 없음 | `Reply` 없음: `PortLost { outstanding: Written(Deadline), detail: {kind: deadline} }`. 시뮬레이터가 답하지 않으면 잃은 것이다(계획 3.12절 규칙 6). 벤치에서 같은 일은 계약 32가 호출의 `Unknown(Deadline)`과 접속점의 사다리로 정한다 | 엔진이 그 호출을 `unknown`, `{kind: deadline}`으로 쓴다 |
| 연결이 응답 전에 끝남 | `Reply` 없음: `PortLost { outstanding: Written(ReplyLost), detail: <그 연결의 끝 이유의 낱말> }`(`hbs_record.md` 5.4절, 6.5절) | 엔진이 그 호출을 `unknown`, `{kind: reply_lost}`로 쓴다. 받은 메시지가 포트를 잃게 해 버린 쓴 요청도 같은 줄이다(21.9절의 3, 묶음 B 동결의 이름 붙인 한계 4, `hbs_wire.md` 14.1절) |
| 요청을 쓰지 못함(보내기 전 거절, 쓸 수 없는 인자) | `Reply` 없음: `PortLost { outstanding: NotWritten, .. }`(6.5절) | 엔진이 그 호출을 `not_sent`, `t` 없이 쓴다 |

- 알아듣지 못한 응답은 `Failed`도 `Done`도 아니다. 출처가 상한보다 낮은 값은 오류가 아니고 알린 그대로 간다(HB-25: 어댑터는 낮출 수 있다). 그 값의 가치는 가드와 판정 규칙이 정한다. 가드는 비교하는 필드의 있음과 타입을 스스로 본다(`field_missing`, `value_unreadable`).
- 계획의 표의 행 "the request could not be written → `NotSent`"는 1단계에서 `PortLost`의 `NotWritten`이다. `Reply`는 쓴 요청에만 오고 그 줄에는 언제나 `t`가 있다(`hbs_engine.md` 15절의 10). `Reply`로 오는 `NotSent`는 어댑터가 오류 `not_sent`로 답한 경우뿐이다.
- 자세한 것의 `kind`는 `hbs_record.md` 5.4절의 낱말이다. `UnknownCause`의 철자는 `UnknownCause::as_str()`, 오류 종류의 철자는 `ErrorKind::as_str()`에서 온다. 포트를 잃은 자세한 것은 그 절 "포트를 잃은 이유"의 목록 하나만 쓴다.

### 11.2 그 밖의 메서드

| 메서드 | `done`으로 받는 것 | 그 밖 |
|---|---|---|
| `initialize` | `protocol`이 `PROTOCOL`, 타입 목록 다이제스트 멤버가 레지스트리 다이제스트의 16진 부분, 모르는 멤버 없음. 어댑터 이름과 판은 보지 않는다 | `fault` `handshake_failed`. 자세한 것: 다른 프로토콜 `{kind: protocol, text: <받은 수>}`, 다른 다이제스트 `{kind: manifest, text: <받은 글>}`(빈 글이면 `manifest`가 아니라 알아듣지 못함이다: 빈 `text`는 기록 줄이 될 수 없다, `hbs_wire.md` 8절), 오류 응답 `{kind: <종류의 철자>, text: <detail>}`(`detail`이 없으면 `text` 없음), 알아듣지 못함 `{kind: not_understood, text: <받은 result나 error 멤버의 JSON 글 그대로>}`, 요청을 쓰기 전의 거절이나 응답 전의 연결 끝은 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 낱말(그 순간의 실제 이유, 6.5절과 같은 규칙: `Closed` 거절이면 끝 이유를 종료 신호로 `sim_reply`까지 기다리고, 그 안에 오지 않으면 `{kind: deadline}`이다). 응답의 한도가 지나면 `handshake_failed`가 아니라 `fault` `launch_failed` `{kind: deadline}`이다(5절) |
| `device.open` | 끝점이 하나이고, 그 `type`이 역할의 타입 id의 글이고, 채널이 정확히 하나, 모르는 멤버 없음. `device`, 끝점 id, 채널을 그 역할에 쓴다. 1단계는 역할마다 채널이 정확히 하나다. 채널이 하나가 아닌 `device.open`의 답은 호스트가 `fault` `open_failed`(종료 2)로 받는다(`hbs_engine.md` 4.4절과 같다). 2단계(계약 50, 꾸러미 S2-C3 행 j0): 역할의 타입이 `per_channel = false`이면 그 하나의 채널은 끝점 id여야 한다(꾸러미 S2-C 결정 34절의 1, `hbs_sim.md` 21.2절) | `fault` `open_failed`. 자세한 것은 `initialize`의 오류 응답, 알아듣지 못함, 쓰기 전 거절과 연결 끝과 같은 꼴이고, 한도는 `{kind: deadline}`이다. 끝점이 하나가 아니거나, 그 `type`이 다르거나, 채널이 하나가 아닌 답은 알아듣지 못함과 같이 `{kind: not_understood, text: <받은 result 멤버의 JSON 글 그대로>}`다. 2단계에 채널이 없는 타입의 끝점이 끝점 id가 아닌 채널을 알린 답도 그렇다 |
| `device.safe_plan` | `stored`가 보낸 `revision`과 같다 | `ExchangeOutcome`: 오류 `rejected`, `unsupported`, `out_of_range`는 `AdapterRejected`, `not_sent`는 `NotSent`, `outcome_unknown`은 `Unknown(AdapterSaidUnknown)`, `io`는 `Unknown(Io)`, 알아듣지 못함(다른 `stored` 포함)은 `Unknown(NotUnderstood)`. 자세한 것은 11.1절과 같다. 한도와 연결 끝은 `PortLost` |
| `device.safe` | 채널마다 {끝점, 채널, `commanded`}. 끝점이 그 역할의 끝점이고 채널이 연 채널이다. 끝점과 채널마다 정확히 한 번이다: 같은 끝점과 채널을 두 번 든 답은 그 채널에 두 말을 하므로(FB-8) 알아듣지 못함이다(`{kind: not_understood, text: <받은 result 멤버의 JSON 글 그대로>}`). `SafeResult::channels`는 응답의 순서로 `SafeChannelResult { channel, commanded: Some(..) }`다. 6.1절의 안전화도 이 규칙으로 읽는다. 뒤에 넓힘(계약 변경 P3-C2A, ADR 0075): 저장한 계획이 한 채널에 동작 항목을 둘 이상 지니면 그 채널을 항목 수만큼 든 답을 받고 그 원소들을 응답의 순서 그대로 엔진에 준다(아래 「P3-C2A」의 SR2~SR4). 그 채널의 결과는 엔진이 가장 나쁜 원소로 정한다. 한 채널에 동작 항목이 하나 이하인 계획에서는 이 행 그대로다 | `ExchangeOutcome`은 `device.safe_plan`과 같다. `done`이 아니면 `channels`는 `[]`다. 1단계 프로토콜은 `commanded`를 반드시 싣으므로 호스트가 `None`을 만드는 일은 없다 |
| `sim.advance` | `delivered_through_ns`가 보낸 `to_ns`와 같다 | 오류 응답, 다른 값, 알아듣지 못함: 시뮬레이터의 시계를 믿을 수 없으므로 잃은 것이다. `PortLost { outstanding: None, detail: {kind: not_understood, text: <원문>} }`. 쌍둥이가 활성화 상한으로 거부한 `sim.advance`의 오류 `rejected`(`hbs_sim.md` 6.3절, 22절)도 이 행이고 원인은 원문의 `detail`에만 보인다. 시뮬레이터가 알아듣고 거부한 답을 "알아듣지 못함"으로 적는 이 꼴은 계약 50이 다시 보았고 그대로 둔다(꾸러미 S1-R 판정의 2단계 입력, 20.16절의 6). 한도와 연결 끝은 11.1절과 같다 |
| `device.close`, `shutdown` | 빈 결과 | 6.6절. 기록에 들지 않는다 |

- 다른 다이제스트를 다룰 때의 낱말 `manifest`와 `protocol`은 이 문서가 정했다(18절 9).

### 11.3 묶음 B와 2단계의 열기 (계약 29f, S2-N16b)

21절의 호스트가 묶음 B의 결과와 2단계의 열기 답을 엔진에 넘기기 전에 하는 것이다. 11.1절과 11.2절의 규칙(모르는 멤버와 철자는 알아듣지 못함이고 원문이 남는다, 한도와 연결 끝은 `PortLost`)이 그대로 선다.

| 메서드 | `done`으로 받는 것 | 그 밖 |
|---|---|---|
| `device.subscribe` | 결과가 `Subscribed`로 읽히고, `subscription`이 빈 글이 아니며 그 연결에서 처음 보는 id이고(B2), 모르는 멤버가 없다. `Subscribed { outcome: Done }`이고 구독 표에 한 줄(21.3절) | `ExchangeOutcome`은 `device.safe_plan`의 행과 같다: 오류 `rejected`, `unsupported`, `out_of_range`는 `AdapterRejected`, `not_sent`는 `NotSent`, `outcome_unknown`은 `Unknown(AdapterSaidUnknown)`, `io`는 `Unknown(Io)`, 알아듣지 못함(이미 본 id 포함)은 `Unknown(NotUnderstood)`. 자세한 것은 11.1절과 같다. 한도와 연결 끝은 `PortLost` |
| `device.mark` | 결과가 `Marked`로 읽히고 `clock`이 이 판이 아는 철자이며 모르는 멤버가 없다. `Marked { outcome: Done, mark_seq: Some(받은 값), at: [지금, 지금] }`: 엔진은 알린 것이 아니라 자기 구간을 쓴다(B14). 알린 `t`와 `clock`은 엔진에 넘기지 않으므로(`Input::Marked`에 그 멤버가 없다) 기록에도 없다: 기록의 `mark` 줄의 `t`는 그 교환의 엔진 시계 구간이다(`hbs_record.md` 4.1절). 어댑터가 알린 장벽 시각은 대화록에만 있다 | `device.subscribe`와 같다. `done`이 아니면 `mark_seq`는 `None` |
| `sim.advance`(구독이 있는 세션) | V5(`hbs_wire.md` 6.1절): 답 `delivered_through_ns` = `x`에 대해 `now < x ≤ at`이면, 그 진행 동안 받은 모든 `Input::Stream` 뒤에 `TimeReached { now: x }` | 11.2절의 `sim.advance` 행대로 `PortLost`. 그 진행 동안 스트림 메시지를 하나도 받지 않았는데 `x < at`이어도 `PortLost`(자세한 것 `not_understood`와 원문)다. 구독이 없는 세션은 11.2절 그대로다 |
| `device.open`(2단계. S2-N16b가 썼다, `src/reply.rs`의 `opened`. 그 앞에는 이 행이 없고 두 목록이 비어 있었다, 6.5절) | 11.2절의 행에 더해: 끝점의 `groups`가 모두 이름이면 그 차례로 `OpenedRole::groups`(`Endpoint::groups`), `ratings`는 `ratings_from_wire(원문, registry.units())`의 값이 `OpenedRole::ratings`다(`hbs_wire.md` 17.3절, `hbs_engine.md` 16.1절) | 이름이 아닌 그룹, `ratings_from_wire`의 거절, 그 `unknown_fields`가 비지 않음은 모두 알아듣지 못함이다: `fault` `open_failed`, `{kind: not_understood, text: <받은 result 멤버의 JSON 글 그대로>}`. 11.2절의 "모르는 멤버 없음"을 `ratings` 안에도 세운다: 모르는 멤버가 든 정격을 가드가 쓰면 선언되지 않은 한계로 호출을 막거나 놓친다 |

- `device.event`와 `log`는 요청의 결과가 아니라 받은 알림이다: 21.3절과 21.5절.
- `device.mark`의 답 앞에 그 구독의 걸린 메시지가 모두 왔다(B11). 그 메시지들은 답보다 먼저 엔진에 간다(21.2절).

## 12. 1단계 가드와 나중의 가드

1단계 가드를 가드 전부로 여기지 않도록 이 표를 둔다. 본문은 `hbs_engine.md` 6절과 10절이다.

| 점검(설계 7장) | 1단계 | 오는 곳 |
|---|---|---|
| 효과 등급과 대상 | 시뮬레이션 대상. `destructive`, `unguarded` 거부 | 무장, 토큰, 정의되지 않은 동작을 `energize` 이상으로: 계약 32, 3단계 관문 |
| 한계가 붙은 인자와 역할의 한계 | 있다 | 장비 정격: 계약 24 |
| `requires_fresh` | `on` 앞에서 언제나 읽는다. 신선함의 기억이 없다 | 무효화 사건: 계약 32 |
| 디버거 영역, 이미지 구간, 보드 신원, 허용 목록 | 없다(그 키는 복호에서 거부된다) | 계약 23, 24, 32 |
| 안전 계획, 사다리, 통전 기록부, 장비 잠금, 건강, 콘솔 제어 처리기 | 안전 계획을 저장하고 끝에서 한 번 실행한다. 사다리는 없다 | 계약 31, 32와 `hbs_machine_store` |

## 13. 보장

1. 종료 코드는 쓰고 다시 읽은 기록의 fold이거나, 기록을 쓸 수 없었으면 4다. 결과 줄을 stdout에 쓰지 못해도 코드는 그 fold의 것이고, 쓰지 못한 사실은 stderr에 있다. 진실은 기록 하나다.
2. stdout의 테스트 줄마다 단계 라벨 `시뮬레이션 실행`과 ux.md 3절의 판정 낱말이 있고, 낱말이 이유를 요구하면 이유가 있다(I13, ER-8). 판정 없음은 통과로 불리지 않는다.
3. 정리 실패는 판정과 종료 코드를 바꾸지 않지만 그 테스트의 줄에 `정리 실패`로 보인다. 준비 실패도 그 줄에 보인다.
4. 모델이 없는 프로필의 실행은 "DUT 모델 없음" 줄을 가진다.
5. `hbs.exe`는 환경 변수와 설정을 읽지 않는다. 자기 옆의 `hbs-sim.exe` 말고는 띄우지 않고, 띄운 것을 죽이지 않는다(`Cooperative`).
6. 테스트 바이트는 제어 통로로 가지 않는다. 시뮬레이터는 입력 저장소의, 호스트가 다이제스트를 계산한 바이트를 읽는다.
7. 거부된 호출은 요청이 되지 않는다(엔진이 `Effect::Call`을 내지 않는다). 확인된 호출 하나는 요청 하나가 한 번 된다.
8. 알아듣지 못한 응답은 알 수 없음이고 원문이 기록된다. 실패나 `done`으로 읽히지 않는다.
9. 사용법 오류와 적재 오류 뒤에는 실행 폴더가 없다. 실행 폴더가 생긴 뒤에는 기록을 지우거나 고치지 않는다.
10. 사용자에게 보이는 모든 오류는 8절의 글이고 파일과 위치를 말한다(ER-2). 아무 오류도 삼키지 않는다(ER-4).
11. 포트를 잃은 기록의 자세한 것은 실제로 일어난 이유이고 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 낱말이다. 일어나지 않은 이유를 적지 않는다.
12. 기록의 경로(`inputs[].path`)는 받은 그대로의 글이다. 유니코드가 아닌 경로는 거부하고 다른 글로 바꿔 담지 않는다.
13. 1단계 호스트는 역할마다 채널 하나를 연 답만 받는다(11.2절).
14. 요청은 하나씩 쓰고 다시 보내지 않는다. 한도 안에 응답이 없는 요청이 있으면 그 연결에 요청을 더 쓰지 않는다(5절, 6.6절).

## 14. 호출자가 가정하면 안 되는 것

- `CheckedCall`을 두 번 보낼 수 있다.
- 엔진이 시간을 잰다. 시험 시간은 가상이고 호스트의 실제 시간 한도는 시뮬레이터의 생존만 본다.
- `hbs run`이 저장하지 않은 글을 받는다.
- 사용법이나 적재 오류 뒤에 실행 폴더가 있다.
- 종료 코드 0이 모든 테스트가 통과했다는 뜻이다(판정 없음도 0이다).
- stdout의 줄이 기록의 전부다. 기록이 진실이다.
- `Diagnostic::message`(설계 6.9절의 열 줄 밖. 그 열 줄은 `boot.messages`가 기준이다, 7.3절), `Read::detail`, `Syntax::detail`, `hbs_rpc` 오류의 글, `UnexpectedInput::detail`, `Debug` 출력의 모양.
- 시뮬레이션 실행의 통과가 벤치나 드라이버의 검증이다(설계 7장, 13장).
- `hbs-sim.exe`가 stdin이 닫힐 때 안전 계획을 실행한다. 1단계는 그것을 주장하지도 시험하지도 않는다(계약 44).
- 포트를 잃은 자세한 것이 언제나 `stdout_closed`다. 실제 끝 이유다(6.5절).

## 15. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| `run`의 테스트 파일 여럿, `--test`, `--tag`, 2단계 적재기로 도는 `run` | 계약 50(20.3절, 20.7절, 20.8절). S2-N16b가 구현했다(20.19절). `check`와 `plan`은 S2-N16a가 구현했다(20.18절) |
| 스트림의 구독, credit, 장벽, `log` | 계약 29f(21절, 11.3절). 구현은 S2-N16b |
| 원격 측정(`device.event`, `log`, stderr)이 `device.safe`를 싣는 연결의 받는 큐를 넘치게 하지 못한다는 보장(설계 4장, B8)과 credit을 넘겨 보낸 어댑터를 알아보는 것 | 3단계 안전 관문의 항목(꾸러미 S2-C 결정 39절의 5). 이 판이 단언하는 것은 21.4절이다 |
| `pack`, `probe`, `safe`, `engine` 모드, `--bench`, `--arm`, `--image`, `--require` | 3단계의 계약(꾸러미 S2-C 계획 4절의 계약 48 "Refused as before") |
| 장치, 시계, 전송 trait과 제어 입력(Stop, "안전 상태로"), 콘솔 제어 처리기 | 계약 32, 33 |
| 호스트 고리를 `hbs_link`가 맡는 것 | 3단계 |
| 팩 매니페스트로 타입 파일을 찾는 것 | 계약 50의 적재(20.4절). 구현은 S2-N16a, `run`은 S2-N16b(20.19절) |
| 프로젝트 안의 `.hbstudio\runs\` | 정해지지 않았다(`hbs_run_store.md` 11절). 1단계는 `--out`을 쓴다 |
| 시뮬레이터가 끝나지 않을 때 실제 시간 한도 뒤에 끝내는 것 | 계약 31(`SafeOnEof`)이 정한다(결정 2절 2번) |

## 16. 구현 꾸러미가 닫은 것 (S1-15, ACC-1.6)

구현 꾸러미 S1-15가 ACC-1.6을 닫았다. 별도 검토 뒤 수정 회차가 하나 있었다(꾸러미 S1-15의 수정 전달, ADR 0026). 시험은 통합 시험 대상 하나(`tests/hbs_cli.rs`)의 모듈과 `src/`의 단위 시험이다. 프로세스를 띄우는 시험은 모두 `hbs_testkit::supervise` 아래에서 돌고, 사건으로 촉발한다.

- 한글과 공백이 든 임시 폴더에 지은 설치 배치(`hbs.exe`, `hbs-sim.exe`, `packs\std\types\supply.type.toml`. S2-N16b부터 `packs`는 `hbs_files::fixtures::product_place()`의 자리를 옮긴 것이고 기준은 `a_<id>`다, 10절)로 시뮬레이터 시나리오 일곱을 진짜 `hbs-sim.exe`로 돈다: 종료 코드 0, 1, 1, 2, 2, 3, 0(`scenarios::real`). `run.jsonl`이 `mask_header` 뒤에 기준 기록과 같다. 테스트 줄이 10절과 바이트로 같고 폴더 줄과 10절의 stderr 줄이 있다. 머리의 가리는 자리도 가리지 않은 채 본다: `inputs[].path`는 6.3절의 글 그대로, `tool.version`은 받은 판, `run`과 `started_utc`는 그 꼴이다. 레지스트리 다이제스트와 실행 입력 다이제스트는 `runs.txt`의 값이고 그것이 가리키는 해시한 글이 머리의 입력으로 지은 글이다(`hbs_files.md` 11절).
- 재생 상대를 `hbs-sim.exe`로 놓고(OD-36): 실제 시뮬레이터 대화록 다섯마다 상대의 일지에 적힌 `hbs.exe`가 보낸 줄이 대화록의 `> ` 줄과 `mask_transcript_line` 뒤에 같다. `peer_faults`와 `sim_lost`가 기준 기록을 주고 종료 2다(`scenarios::peer`). 일곱 모두 위와 같은 머리와 다이제스트의 검사를 지난다.
- 멈춤 시험: 상대가 답하지 않는다(`sim_lost` 대본의 `! exit` 줄을 시험이 `! hold`로 바꾼다). 짧은 `sim_reply`로 `run`이 `port_lost`를 기록한다(TS-14, `scenarios::peer::a_simulator_that_does_not_answer_is_lost_at_the_deadline`).
- 끝내기(6.6절)는 재생 상대로 본다(`scenarios::peer`): 다른 다이제스트의 인사(`handshake_failed`, 그 뒤 요청 없음), 한도 안에 오지 않는 인사(`launch_failed` `{kind: deadline}`, 그 뒤 요청 없음), 그 둘의 고장 줄을 저장하지 못함(요청 없음, 종료 4), 채널 둘을 연 답(`open_failed`, 닫고 `shutdown`), 한도 안에 답이 없는 열기(`open_failed` `{kind: deadline}`, 그 뒤 요청 없음), 인사 뒤 끝나는 상대(`open_failed`의 자세한 것이 실제 끝 이유, 끝내기 줄의 `<까닭>`이 같은 이유), 끝내는 요청의 오류 답과 알아듣지 못한 답(말하고 이어 감, 기록은 그대로), 답이 없는 끝내는 요청(말하고 그 뒤 요청 없음). 끝나지 않는 시뮬레이터의 `sim_not_exited`는 `session::tests`와 `session::reap_tests`가 본다.
- 사건을 한 묶음씩 비우는 것(6.4절): 끝없는 가짜 사건 흐름의 단위 시험(`link::waiting`)과, 쉬지 않고 stdout과 stderr에 쓰는 시험 상대의 프로세스 시험(`peer::tests`: 답하는 상대, 답하지 않는 상대, 응답 밖의 출력이 모두 `err`에 보인다). 시험 상대는 이 크레이트의 단위 시험 실행 파일 안에 `#[cfg(test)]`로 있고(`src/peer.rs`, `hbs_rpc`의 시험 상대와 같은 방식), 연결 모듈(`Link`)을 거쳐 한도 있는 감독기 아래에서 띄운다(꾸러미 S1-C 결정 19절).
- 표 시험: `peer_faults.transcript`의 모든 응답 줄과 메시지 `variants.lines`의 응답 줄을 11절의 대응에 넣어 이 표에서 쓴 기대와 견준다(`src/link.rs`의 단위 시험. invoke 본문의 이름을 쓰므로 연결 모듈 안에 있다). S2-N16b부터 세션은 다시 낸 `a_peer_faults.transcript`다(21.10절의 1). `variants.lines`는 그대로다. 선언은 S2-N16b 행 r3까지 `packs/std/types/supply.type.toml`의 파일이었고, 수정 회차부터 그 시험이 손으로 쓴 `supply@1`의 최소 선언이다(21.11절의 3, `fixtures/README.md` 덧붙임 1).
- 3.3절의 표의 행마다(`args`), 8절의 표의 행마다 사례 하나(`binary`, `load`, `results`와 `src/text.rs`, `src/main.rs`의 단위 시험). 유니코드가 아닌 인자(짝 없는 서로게이트)도 사례 하나다. `run`으로 만들 수 없는 8절의 행(`Syntax { range: None }`, 저장소의 여러 오류, 찢긴 기록, 엔진 오류, fold 오류, 실행 파일 경로를 모름)은 글을 단위 시험으로만 본다. 1단계의 `Registry(DuplicateType)`(설치가 타입 파일을 하나만 이름 지어 `run`으로 만들 수 없던 행)은 S2-N16b가 그 갈래와 그 글의 시험과 함께 없앴다(20.19절의 13). 실행 id의 열여섯 번째 `Exists`는 `run::tests`가 실제 폴더로 본다.
- 쓰기가 실패하는 `out`으로 `run`이 `Output`을 돌려주고 그 `exit_code`가 기록의 fold라는 것(13절 1, `results`, `exit`).
- 포트를 잃은 자세한 것이 실제 끝 이유라는 것: 재생 상대가 끝나는 `sim_lost`는 `stdout_closed`, 짧은 `sim_reply`의 멈춤 시험은 `deadline`, 인사 뒤 끝나는 상대는 `stdout_closed`이거나 `pipe_write_failed`다: 상대의 끝과 호스트의 다음 쓰기(`device.open`)가 경합하고, 시험은 계약이 그 사건에 허용하는 두 낱말을 받는다. `sim_lost`에는 그런 경합이 없다: 상대가 끝난 뒤 호스트의 쓰기가 파이프에 닿지 않으므로 첫 끝 이유가 `pipe_write_failed`일 수 없다(17절, 꾸러미 S1-C 결정 20절, 후속 꾸러미 S1-F2).
- 단계 전체 검토의 수정 꾸러미 S1-F3이 더한 시험(꾸러미 S1-R 판정): 6.1절의 안전화를 지나는 두 길(`scenarios::peer::a_record_that_fails_after_a_role_was_opened_safes_it_and_ends_the_session`과 단위 시험 `session::aborted::an_engine_error_after_the_roles_were_opened_safes_them_then_ends_the_session`), 안전화 결과의 줄(`scenarios::peer::a_safing_reply_that_is_not_understood_is_said_with_the_channel_it_leaves_unknown`, `scenarios::peer::a_safing_reply_that_did_not_command_the_channel_is_said_with_it`, `text::tests::the_safing_of_a_failed_run_has_its_words`), 같은 채널을 두 번 든 `device.safe`의 답(`link::tests::a_safe_reply_that_names_the_opened_channel_twice_is_not_understood`), `Closed` 거절의 끝 이유(`link::refused`의 셋), `initialize`의 `host.version`(`scenarios::peer::the_greeting_carries_the_version_run_was_given`), 받는 큐를 넘기는 시뮬레이터(`peer::tests::a_reply_is_taken_after_the_simulator_wrote_past_the_receive_queue`). `run`으로는 엔진 오류에 닿을 수 없어(계획과 레지스트리가 같은 파일에서 온다) 엔진 오류의 길은 빈 레지스트리를 준 단위 시험이고, 먼저 지은 재생 상대(`hbs-peer.exe`)를 쓴다.
- 실제 프로세스로 만든 시험이 없는 것: `Reaped::Failed`의 기록(`{kind: reap}`). `hbs_rpc`의 기다림을 시험에서 실패시킬 길이 없어 호스트에 그 값을 준 단위 시험으로 본다(`session::reap_tests`).
- 시험은 `hbs-sim.exe`와 재생 상대를 cargo가 지은 `hbs.exe` 옆(`CARGO_BIN_EXE_hbs`와 같은 폴더)에서 찾고, 없으면 없는 파일을 이름으로 대며 실패한다. gate가 둘을 먼저 짓는다(`testBins`). 따로 돌릴 때는 `hbs_simhost`와 `hbs_testkit`의 실행 파일을 먼저 지어야 한다.
- 빈 환경(`ExplicitOnly(vec![])`)으로 띄운 `hbs-sim.exe`가 시나리오를 돈다(18절 12).
- `tests/link/`는 계약 때의 것 그대로다. 계약 때의 `tests/skeleton/`은 동작 시험(`args`, `binary`, `load`, `results`, `scenarios`의 `real`과 `peer`)으로 바뀌었다. `tests/scenarios/`의 기대 줄은 10절의 것이고, 실제 출력과 견주는 데 쓴다.
- `docs/interfaces/`의 문서, 다른 크레이트의 `src/fixtures/`, `fixtures/`, `packs/`는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 17. 만든 방법

- 표면은 계획 계약 21의 시그니처를 옮겼다. 2절의 끝이 바꾼 곳을 적는다. 3절과 5~11절은 계획 1.1절, 1.3절, 계약 21, 3.8~3.12절, 결정 파일, 이웃 접점 문서(엔진, 전송, 기록, 저장)에서 썼다. 10절의 줄은 시나리오 파일의 제목과 `hbs_record::fixtures`의 fold에서 손으로 썼다.
- 시험(`tests/hbs_cli.rs`). 계약 때 쓴 모듈은 `exit`, `install`, `limits`, `link`, `scenarios`(`mod.rs`), `support`, `surface`이고, 계약 때의 `skeleton`은 S1-15가 지웠다. S1-15와 S1-F3이 더한 것은 16절에 있다(`link::refused`와 `session::aborted`는 S1-F3의 것): 통합 시험의 `args`, `binary`, `load`, `results`, `scenarios/real.rs`, `scenarios/peer.rs`와 `src/`의 단위 시험(`link::tests`, `link::waiting`, `link::refused`, `session::tests`, `session::aborted`, `peer::tests`, `run::tests`, `text`, `why`, `output`, `diagnostic`, `utc`, `main`의 `tests`). 계약 때의 모듈:
  - `surface`: 함수의 시그니처를 함수 포인터에 묶어 고정한다.
  - `install`: 배치의 두 경로, 실행 파일만 따른다는 것, 이 저장소의 `packs/std/`가 그 배치에 맞는 파일을 갖는다는 것.
  - `limits`: OD-40의 값, `sim_reply`가 호출 기한보다 크다는 것.
  - `exit`: 갈래마다 `exit_code`. `Output`은 그것이 지닌 fold의 코드를 준다.
  - `link`: 9절의 훑기와 그 훑기의 자기 시험(주석을 빼는 것, 둘째 길의 `Invoke`·`request_in`·`request`·메서드 이름을 잡는 것, 같은 이름의 변수와 필드를 호출로 보지 않는 것).
  - `scenarios`: 10절의 줄과 종료 코드가 계약 19의 fold fixture와 7.1, 7.2절의 규칙으로 맞는다. 판정 없음이 통과로 보이지 않는다. 준비 실패와 정리 실패의 꼴. 시나리오마다 입력, 기준 기록, 대화록(자식이 있는 시나리오만)이 저장소에 있다.
- `scenarios::peer::sim_lost`의 첫 끝 이유 `stdout_closed`는 사건 셋이 정한다(꾸러미 S1-C 결정 20절, S1-F2): (1) 상대는 호스트의 마지막 요청(`rpc:7`)을 LF까지 받은 바로 뒤에 끝난다. 대본에서 그 요청 줄 바로 아래가 `! exit 1`이고 시험이 그것을 단언한다. (2) 걸린 요청과 그 답 사이에 호스트는 아무것도 쓰지 않는다(6.5절. 멈춤 시험이 같은 요청 뒤의 일지로 본다). (3) 그 요청의 답은 연결의 끝 자체다: 처음 저장된 끝 이유는 바뀌지 않고, 끝난 연결에 쓰려는 요청은 쓰기 전에 거절되며, `port_lost` 뒤에는 요청을 보내지 않는다(6.6절 2). 근거는 그 시험의 문서 주석에 있다.

## 18. 계획의 글자보다 더 정한 것

S1-15가 이 문서만 읽고 구현하므로 계약 단위가 1~17을 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 18부터는 S1-15가 구현하며 고른 읽기와 검토가 낸 계약의 문제이고 주도 세션이 받아들였다(결정 19절, 꾸러미 S1-15의 수정 전달). 30부터는 단계 전체 검토의 수정 꾸러미 S1-F3의 것이다(꾸러미 S1-R 판정). S1-F3은 14와 22도 고쳤다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `CliError`: `Text`와 `Toml`에 경로를 더했다. `TestCount`, `NotUnicode`, `OutPath`, `Registry`, `Engine`, `Fold`, `Output`을 더했다. `CliError::exit_code`를 더했다(4는 `Store`, `Engine`, `Fold`, `Output`은 그것이 지닌 fold의 코드, 나머지는 2) | 계획: `Input, Text(TextError), Toml(TomlError), Decode { path }, Store`와 계약 때만 있던 단계 갈래 하나. 그러나 `Registry::new`, `Engine::new`·`handle`, `fold`, 출력 쓰기도 실패할 수 있고, 저장 실패는 4다(계획 계약 21). 결과 줄을 쓰지 못해도 종료 코드는 기록의 fold다(패키지 검토 B-F3의 결정) |
| 2 | `Install::sim_host`, `Install::type_files`를 더했다. `type_files`는 S2-N16b가 없앴다(4절) | 계획: `beside`뿐. 배치를 시험할 길이 없었다 |
| 3 | `run`이 돌려주는 오류의 메시지는 `run`이 `err`에 쓴다. 실행 파일은 종료 코드만 고른다. 사용법 오류는 실행 파일이 쓴다 | 계획: `run`이 `err`를 받는다. 누가 오류 글을 쓰는지는 말하지 않았다. 위치와 발췌(ER-2)에는 파일의 바이트가 필요하고 그것은 `run`에 있다 |
| 4 | 3.3절의 규칙: 첫 인자가 명령, 뒤 계약의 명령과 선택은 `NotSupportedYet`, `-`로 시작하는 그 밖의 인자와 빈 글은 `Unknown`, 값은 다음 인자 그대로, 빈 값은 `Missing`, 둘째 테스트 파일은 `NotSupportedYet { option: "<test.hbt>" }`, 빠진 것을 보는 순서 | 계획: 다른 선택은 그 이름을 대는 사용법 오류. 세부는 없다 |
| 5 | stdout의 꼴(7.1절): `DUT 모델 없음` 줄이 맨 앞, 끝 상태 줄의 꼴, 폴더 줄 `기록: <폴더>`, 덧붙는 낱말 `, 준비 실패`와 `, 정리 실패`. 거부, 고장, 테스트 없음은 stdout에 없고 stderr의 8.5절 줄로 보인다 | OD-26: 테스트 줄 `[시뮬레이션 실행] <판정 낱말>: <제목>`, 확인됨이 아닌 끝 상태마다 줄, "DUT 모델 없음", 마지막 줄이 폴더. 결정 2절 1번: 판정 낱말 뒤에 `정리 실패`. 준비 실패를 보이는 것은 ER-3("준비 실패, 실패, 정리 실패를 다르게")에서 왔다 |
| 6 | `SkipReason::FeatureMissing`의 낱말 `필요한 기능 없음` | 설계와 용어집에 낱말이 없다(용어집: "기능 표지가 없다"). 주도 세션이 정했다(꾸러미 S1-C 결정 9절 73). 1단계에는 나오지 않는다 |
| 7 | 진단 줄의 꼴(7.3절): 칸을 맞추지 않고 빈칸 하나, `unresolved` 종류의 대괄호를 뺌, 한계 데이터를 줄 끝에 붙임, 파일의 순서, 메시지는 진단의 `message` 그대로. 꾸러미 S2-C3의 수정 회차가 고쳤다: 설계 6.9절의 열 줄의 글은 `boot.messages`가 기준이고(꾸러미 S2-C 결정 31절의 3, `fix.md`의 C4), 데이터 갈래마다 줄 끝의 덧붙임이 있다(`Profile`의 한계, `SafeOrder`, `File`. 같은 `fix.md`의 C2, C5) | 설계 6.9절의 예(칸을 맞춘 꼴). 진단 종류마다의 문장은 계약 22의 오류 말뭉치다. `hbs_plan.md` 2절은 "사용자가 보는 진단의 글은 `hbs_cli.md`가 가진다"고 적는데, 진단의 문장은 낸 크레이트의 `message`이다(`hbs_script.md` 7절, `hbs_bench.md` 6절, `hbs_catalog.md` 5.2절). 이 문서는 줄의 꼴을 가진다 |
| 8 | 실행 id는 `00000001`부터, 겹치면 하나 큰 수, 많아야 16번. `out`을 `std::path::absolute`로 절대 경로로 만든다(시뮬레이터의 작업 폴더와 입력 경로가 절대 경로여야 한다: `hbs_rpc`가 상대 경로를 거부한다). 못 지으면 `OutPath`이고 사용법 오류처럼 종료 2다(실행 폴더도 기록도 없다) | 계획: "pick a run id, next id on `Exists`, a fixed number of tries". 처음 값과 수는 없다. `OutPath`는 패키지 검토의 계약 문제 B의 5에 대한 결정이다 |
| 9 | 고장의 자세한 것(6.4절, 6.5절, 6.6절, 11.2절): 연결의 끝, 쓰기 전 거절, 한도, 알아듣지 못함은 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 낱말만 쓰고 그 값은 실제 이유다(`port_lost`, 그리고 연결의 끝이 낳은 `launch_failed`·`handshake_failed`·`open_failed`). 연결의 끝이 아닌 고장의 낱말은 이 문서가 정했다: `launch`, `protocol`, `manifest`, `reap`, 오류 응답의 종류 철자, 열기 답의 모양 어긋남(`not_understood`). `sim.advance`의 틀린 답은 시뮬레이터를 잃은 것이다(`PortLost`, `outstanding: None`). `device.close`와 `shutdown`의 실패는 기록에 들지 않고 stderr에 보인다. 8.5절의 `<까닭>` 표가 낱말마다의 글이다 | 계획: 고장 종류 다섯, 기록되는 자세한 것은 "the end reason", 한도의 `deadline`. 띄우기, 인사, 열기, 거두기의 자세한 것과 `sim.advance`·`close`·`shutdown`의 실패는 말하지 않았다. 기록 `variants.lines`의 고장 줄은 모양의 예이고 호스트의 낱말이 아니다. 포트를 잃은 이유의 목록 하나는 패키지 검토 B-F1, B-F7의 결정이다 |
| 10 | `initialize`의 판정에서 어댑터 이름과 판은 보지 않는다. `device.open`의 응답은 끝점 하나, 역할의 타입, 채널 정확히 하나여야 한다. 아니면 `open_failed`(종료 2) | 계획: `protocol`과 `manifest_sha256`을 견준다. 열기 응답의 모양은 OD-5의 시뮬레이션 세션. 채널 하나는 엔진 문서 4.4절과 같다(패키지 검토 A-F5, B-F2의 결정) |
| 11 | 받은 메시지는 모두 `Lossy`로 분류하고, 버림과 형식 위반과 시뮬레이터의 stderr를 `err`에 보인다. 기록에는 들지 않는다. 1단계와 S2-N16b 앞의 호스트의 것이다: 묶음 B를 받는 호스트의 분류는 21.3절의 "받는 분류"이고(`device.event`는 `Normal`), 21.8절의 8이 그것을 정했다 | 계획에 없다. 묶음 A에는 어댑터가 보내는 메시지가 없다 |
| 12 | 환경은 `ExplicitOnly(vec![])`(빈 환경)다. S1-15의 시나리오 시험이 빈 환경으로 띄운 `hbs-sim.exe`로 돌아 확인되었다(16절) | 계획: "no environment variable". S1-15 검토의 계약 문제 4 |
| 13 | 다시 읽은 기록 끝의 찢긴 바이트는 미완이고 4다 | `hbs_run_store.md` 8절의 6. `fold`는 사건만 받는다 |
| 14 | 기록이 생긴 뒤의 저장 실패와 엔진 오류에서 호스트가 시뮬레이터를 안전하게 하는 순서(`device.safe`, `device.close`, `shutdown`, stdin 닫기, 거두기). 역할마다 `device.safe`의 결과를 `err`에 보이고, 지령되었다고 확인되지 않은 연 채널마다 `알 수 없음` 줄을 쓴다. 응답이 오지 않았거나 보내지 않은 역할도 그렇다. 기록에는 쓰지 않는다(6.1절, 8.5절) | 계획: "makes the simulator safe and shuts it down as far as it can, writes nothing more, and returns 4". 결과를 보이는 것은 단계 전체 검토의 safety-2와 honesty-3이다: 응답을 버리면 안전화의 결과가 알려지지 않는다(`AGENTS.md` 2절 2, 6). 꾸러미 S1-R 판정, S1-F3 보고의 "계획과 달라진 곳" 6, 7 |
| 15 | 응답 대응표의 "쓰지 못한 요청"은 `PortLost`의 `NotWritten`이다(11.1절) | `hbs_engine.md` 15절의 10이 요청했다 |
| 16 | 시작의 한도: `connect_device`의 future와 `initialize`의 응답을 `sim_reply`로 기다리고, 지나면 `fault` `launch_failed` `{kind: deadline}`이다(5절, 6.1절의 10과 11) | `hbs_rpc.md`: 엔진 호스트는 기한 없이 기다리지 않는다. 한도는 정하지 않았다. 패키지 검토의 계약 문제 B의 4에 대한 결정 |
| 17 | 유니코드가 아닌 인자는 `parse_args`가 자리와 상관없이 `UsageError::NotUnicode { argument }`로 거부한다. 다른 호출자의 요청과 설치의 경로는 `run`이 0번에서 `CliError::NotUnicode { path }`로 거부한다(종료 2, 실행 폴더 없음) | `hbs_record::InputRef::path`는 글이다. 손실 변환은 기록에 없는 파일 이름을 적는다. 패키지 검토 B-F9의 결정: 기록의 경로는 늘 받은 그대로의 글이다 |
| 18 | 프로필 파일 이름의 메시지에서 `<이름>.dut.toml`은 글자 그대로다(8.2절) | 8.2절의 그 행의 `<이름>`은 채울 이름이 없는 자리다. S1-15 첫 보고의 "계약과 다른 점" 1 |
| 19 | TOML 해석기의 글(`Syntax::detail`)에 든 줄바꿈은 그대로 쓴다. 그 메시지는 두 줄보다 길 수 있다(8.2절) | 8.2절: "그대로", "두 줄". S1-15 첫 보고의 "계약과 다른 점" 2 |
| 20 | `Syntax`의 범위 시작이 그 파일 글의 자리가 아니면(문자 경계가 아니면) 자리 없는 한 줄로 쓴다(8.2절) | 8.2절은 그 경우의 꼴을 정하지 않았다. S1-15 검토의 계약 문제 3, 수정 전달의 결정 3 |
| 21 | 끝내는 요청(`device.close`, `shutdown`)과 6.1절의 안전화의 `device.safe`가 쓰기 전에 거절되거나 응답 전에 연결이 끝나면, `fault` 줄이 아니라 8.5절의 끝내기 줄 하나를 쓰고 요청을 더 보내지 않는다. 기록은 바뀌지 않고 종료 코드는 기록의 fold다(6.6절) | 6.6절과 8.5절에 이 경우가 없었다. S1-15 첫 보고의 "계약과 다른 점" 3, 검토 F4, 수정 회차 보고의 "계약과 다른 점" 1 |
| 22 | 6.1절의 안전화는 모든 연 역할의 `device.safe`, 그다음 모든 연 역할의 `device.close`, 그다음 `shutdown`이다. `device.safe`의 응답은 기록하지 않는다. 처음에는 판단하지도 않았으나 S1-F3이 응답을 읽어 보이게 했다(14) | 6.1절: "연 역할마다 `device.safe`, `device.close`, `shutdown`". S1-15 첫 보고의 "계약과 다른 점" 4. 꾸러미 S1-R 판정이 "판단하지 않는다"를 받아들인 판정을 고쳤다 |
| 23 | 호스트의 고장 줄(`launch_failed`, `handshake_failed`, `open_failed`, `sim_not_exited`)에는 `at`과 `clock`이 없다(6.6절) | `hbs_record.md` 4.2절: "`at`은 엔진 시계가 돌고 있을 때". S1-15 첫 보고의 "계약과 다른 점" 5 |
| 24 | `initialize` 답의 빈 `manifest_sha256`은 `manifest`가 아니라 알아듣지 못함이다(11.2절) | 빈 `text`는 `encode_line`이 거절한다(결정 12절의 S1-12 2). S1-15 첫 보고의 "계약과 다른 점" 6 |
| 25 | `create_run`이 실패하면 저장 오류 줄만 쓰고 "기록이 미완이다" 줄은 없다. 남은 빈 실행 폴더 때문에 같은 초의 다음 실행은 다음 id를 쓴다(6.1절, 8.3절) | 결정 15절(S1-13의 2). S1-15 첫 보고의 "계약과 다른 점" 7 |
| 26 | `read_input`은 `PathForm`을 주지 않는다. `Input(PathForm)`의 글은 프로필 파일 이름의 행이고 모델 경로의 행은 적재 단계가 짓는다(8.2절) | 8.2절은 두 행을 `Input(PathForm)`으로 적었다. S1-15 첫 보고의 "계약과 다른 점" 8 |
| 27 | 요청 하나가 한도 안에 응답을 받지 못하면 그 연결에 요청을 더 보내지 않는다: 닫기, `shutdown`, 안전화의 `device.safe`도 그렇다(5절, 6.6절) | 6.6절 3("`open_failed` 뒤에는 연 역할을 닫고 `shutdown`")과 "하나씩 쓰고 답을 기다린 뒤 다음을 쓴다"가 답이 없는 `device.open`에서 부딪쳤다. S1-15 검토의 계약 문제 1, 수정 전달의 결정 1, 수정 회차 보고의 "계약과 다른 점" 2 |
| 28 | 사건은 한 번에 많아야 `EVENTS_AT_ONCE`개를 말하고 그다음 응답과 한도를 본다. 끝에서는 한 묶음까지만 말하고, 나가지 않은 시뮬레이터의 그 뒤 사건은 `hbs_rpc`의 누적 계수에만 남는다(6.4절) | 6.4절: "응답을 기다리는 동안에도 `Events`를 계속 비운다". 묶음의 한도가 없어 쉬지 않고 쓰는 시뮬레이터가 응답과 한도를 막았다. S1-15 검토 F1, 결정 19절 |
| 29 | `handshake_failed`와 `initialize` 한도의 `launch_failed`는 그 고장 줄을 저장하지 못해도 요청을 더 보내지 않는다(6.6절 3) | 6.6절 3. S1-15 검토 F5 |
| 30 | `device.safe`의 답에서 끝점과 채널은 정확히 한 번이다. 같은 끝점과 채널을 두 번 든 답은 알아듣지 못함이고 받은 원문이 자세한 것이다(11.2절) | 11.2절은 같은 채널이 두 번 오는 답을 정하지 않아 끝 상태가 항목의 차례에 달렸다(FB-8). 단계 전체 검토의 honesty-1, 꾸러미 S1-R 판정 |
| 31 | 쓰기 전의 `Closed` 거절은 끝 이유를 연결의 종료 신호로 `sim_reply`까지 기다려 그 낱말을 쓴다. 그 안에 오지 않으면 `deadline`이고 그 뒤 그 연결에는 요청을 쓰지 않는다. `transport`는 살아 있는 연결의 거절에만 쓴다(6.5절, 6.6절, 11.2절의 `initialize` 행) | 6.5절은 `Connection::end_reason()`의 낱말이라고 적었다. 쓰는 쪽이 끝 이유보다 먼저 닫히면 그 값이 아직 없어 `transport`로 적혔다. 단계 전체 검토의 honesty-2, 꾸러미 S1-R 판정. 한도 안에 오지 않는 경우는 S1-F3 보고의 "계획과 달라진 곳" 5 |

## 19. `hbs fmt` (계약 50의 `fmt` 절)

계약 50 가운데 `hbs fmt`의 글이다. 계약 행(꾸러미 S2-C1 행 c)이 글을 쓰고, 주도 세션이 그 행이 열어 둔 일곱을 정하고(꾸러미 S2-C 결정 20절, 19.7절), 구현 꾸러미 S2-N5(물결 1c)가 구현했다(19.6절). 1단계에서 `fmt`가 받던 박아 둔 답(`NotSupportedYet { option: "fmt" }`, `hbs: fmt: 쓸 수 없음(이 단계에 없음)`)은 없어졌다.

### 19.1 꼴과 인자

```
hbs fmt <file.hbt>... [--check]
```

- `.hbt` 파일 하나 이상과, 있으면 `--check`. `.hbt`가 아닌 파일은 사용법 오류다(부록 A 5절). 표준 표기를 바꾸는 선택은 없다(ST-8). 선택, 설정, 환경 변수로 들여쓰기 폭이나 띄어쓰기가 바뀌지 않는다.
- 쓰는 함수는 `hbs_script::format`(`hbs_script.md` 25절) 하나다. 이 크레이트는 표준 표기의 규칙을 갖지 않는다.
- `parse_args`는 첫 인자 `fmt` 뒤의 인자를 3.3절의 `run`과 같은 규칙으로 읽는다(19.7절의 1): 왼쪽부터 하나씩, 순서는 자유, 첫 오류에서 멈춘다. 유니코드가 아닌 인자는 그 자리가 무엇이든 `NotUnicode { argument }`다. 파일을 읽지 않고, 있는지 보지 않는다.

| 인자 | 결과 |
|---|---|
| `--check` | 쓰지 않고 본다. 두 번째면 `Repeated { option: "--check" }` |
| `-`로 시작하는 그 밖의 인자(`run`의 선택, `--`, `-h`, `--check=x` 포함), 빈 글 | `Unknown { argument }` |
| 그 밖 | 파일의 경로. 마지막 경로 성분이 `<이름>.hbt`가 아니면 `NotHbt { argument }`(19.7절의 2, 8): 접미사 `.hbt`가 대소문자까지 정확하고 그 앞의 이름이 빈 글이 아니어야 한다 |

- 다 읽은 뒤 파일이 하나도 없으면 `Missing { option: "<file.hbt>" }`다. 그 메시지는 8.1절의 `Missing { option }`(그 밖) 행이다(19.7절의 10).
- 결과는 `Command::Fmt(FmtRequest { files, check })`다. `files`는 받은 차례대로, 받은 글 그대로의 경로다(3.3절). 같은 파일을 두 번 받으면 두 번 든다. 경로를 정규화해 견주지 않는다(19.7절의 6).
- 사용법 줄: 첫 인자가 `fmt`인 사용법 오류는 8.1절의 메시지 뒤에 정확히 아래 줄을 쓴다. 첫 인자가 없거나 `fmt`가 아닌 사용법 오류는 3.1절의 줄이다(19.7절의 9).

```
사용법: hbs fmt <file.hbt>... [--check]
```

`fmt`의 공개 표면이다. `Command`와 `UsageError`는 2절에도 있고, 아래는 그 가운데 `fmt`의 갈래다.

```rust
pub struct FmtRequest { pub files: Vec<PathBuf>, pub check: bool }
#[non_exhaustive] pub enum Command { Run(RunRequest), Fmt(FmtRequest) }
pub enum UsageError { /* 1단계의 다섯 갈래, 그리고 */ NotHbt { argument: OsString } }
pub enum FmtCode { Clean = 0, WouldChange = 1, Errored = 2 }                // + Copy, PartialOrd, Ord
pub fn fmt(request: &FmtRequest, out: &mut dyn Write, err: &mut dyn Write) -> FmtCode;
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `FmtRequest` | `hbs fmt` 한 번 | 명령줄에서 온 요청은 `files`가 하나 이상이고 모두 `<이름>.hbt`다 |
| `UsageError::NotHbt` | `fmt`가 받은 파일의 이름이 `<이름>.hbt`가 아니다 | 받은 인자 그대로다. 사용자 글은 8.1절 |
| `FmtCode` | 19.3절의 종료 코드 | 갈래의 순서가 무게의 순서다. 파일 여럿의 코드는 가장 큰 것이다 |
| `fmt` | 19.2절의 동작 | 모든 실패의 메시지(19.8절)를 `err`에 쓰고 코드를 돌려준다. 실행 파일은 그 수로 끝난다. 설치(`Install`)를 쓰지 않는다 |

### 19.2 동작

1. 파일마다 따로, 받은 차례대로 처리한다. 한 파일이 실패해도 다음 파일을 처리한다(19.7절의 3). 파일마다 바이트를 읽고(`read_input_limited`, Test 한도), 글로 읽고(`TextDocument::parse`), 해석하고(`hbs_script::parse`), `format`의 패치를 그 글에 적용한다.
2. `--check`가 없으면 바뀌는 파일을 다시 쓴다. 저장은 ER-7의 규칙이고 걸음은 셋이다(19.7절의 13). S3-CX b부터 `hbs_files::prepare_save`와 `save_file`을 쓰며, 기준은 `SaveBaseline::Unchanged { bytes: 읽은 바이트, missing: Refuse }`다. CLI의 별도 저장 구현은 없다.
   1. 비교: 대상을 다시 열어 그 바이트가 이 파일에서 읽은 바이트와 같은지 본다. 다르거나 파일이 없어졌으면 읽은 뒤 디스크에서 바뀐 것이다: 아무것도 만들거나 쓰지 않고 19.8절의 "디스크에서 바뀜" 줄을 쓴다(19.7절의 16). 대상을 열거나 읽지 못하면 이 걸음의 저장 실패다.
   2. 임시 파일 쓰기: 대상과 같은 폴더에 임시 파일 `.hbs-save-<프로세스 번호>-<n>.tmp`(`n`은 프로세스 전체에서 배정한 저장 이름의 차례, 1부터; 실패/다음 fmt 호출/스레드에서도 재사용하지 않음(S3-CX b))를 배타적으로 만들어 바이트를 쓰고 sync_all로 동기화한다.
   3. 바꾸기: 그 파일로 대상을 바꾼다.

   실패한 저장은 옛 바이트를 남기고, 만든 임시 파일을 지우고, 반쯤 쓰인 파일을 남기지 않는다. 지우기마저 실패하면 그 임시 파일이 남고 19.8절의 줄이 그것을 말한다. stdout에는 아무것도 쓰지 않는다.
3. `--check`가 있으면 아무것도 쓰지 않는다. 바뀔 파일마다 그 경로(받은 그대로의 `Path::display` 글) 한 줄을 stdout에 쓴다(19.7절의 5). 줄 끝은 LF다. stdout에 쓰지 못하면 8.5절의 `Output` 줄을 stderr에 한 번 쓰고 그 뒤의 경로 줄은 쓰지 않는다. 종료 코드는 바뀌지 않는다(19.7절의 14).
4. 바뀌는 파일은 `format`이 패치를 준 파일이다. `format`은 바뀌는 곳에만 패치를 주므로(`hbs_script.md` 25절) 그 패치를 적용한 바이트는 읽은 바이트와 다르다. 패치가 없는 파일은 쓰지 않고 이름도 대지 않는다(19.7절의 15).
5. `format`이 `FormatRefusal::HasErrors`로 거절한 파일은 건드리지 않는다. 그 파일의 진단 가운데 층 `syntax`와 `structure`의 것을 심각도와 상관없이 진단 목록의 순서로 7.3절의 진단 줄로 stderr에 쓰고(19.7절의 12), 그 뒤에 19.8절의 거절 줄을 쓴다(19.7절의 11).
6. 입력 한도를 넘은 파일(S3-CX a), 읽지 못한 파일과 UTF-8이 아닌 파일은 건드리지 않고, 8.2절의 `Input(Read)` 행과 `Text { error: InvalidUtf8 }` 행의 글을 stderr에 쓴다(뒤에 바뀜, 꾸러미 FU-LIM, main `2461e1b`: 입력 한도는 같은 글의 `Input(Limit)` 행이다).
7. 거절되지 않은 파일의 진단(경고 포함)은 쓰지 않는다. 단계 라벨도 쓰지 않는다(19.7절의 7). 정리는 검사가 아니고 경고는 `hbs check`가 보인다.
8. 표준 표기가 바꾸는 것과 바꾸지 않는 것(BOM, 줄바꿈, 마지막 줄바꿈의 유무, 따옴표 안의 글, 수의 철자, 주석의 글)은 `hbs_script.md` 25절이다. 이 명령은 그 패치 밖의 바이트를 바꾸지 않는다.

### 19.3 종료 코드

| 코드 | `FmtCode` | 한 파일의 뜻 |
|---|---|---|
| 0 | `Clean` | 바꿀 것이 없었거나, 바뀌는 파일을 썼다 |
| 1 | `WouldChange` | `--check`가 그 파일이 바뀔 것을 찾았다 |
| 2 | `Errored` | 파일을 읽지 못했거나, UTF-8이 아니거나, `format`이 거절했거나(`HasErrors`), 읽은 뒤 디스크에서 바뀌어 쓰지 않았거나, 저장하지 못했다(19.7절의 4) |

- 파일 여럿의 코드는 파일들의 코드 가운데 가장 큰 것이다(2, 1, 0의 차례. 19.7절의 3).
- 사용법 오류는 2이고 어떤 파일도 읽거나 쓰지 않는다(8.1절).

### 19.4 보장

1. `--check`는 파일을 쓰지 않는다.
2. 거절된 파일, 읽지 못한 파일, UTF-8이 아닌 파일, 저장하지 못한 파일의 바이트는 그대로다. 실패한 저장은 만든 임시 파일을 지운다.
3. 쓴 파일에 `hbs fmt --check`를 다시 하면 0이다(`format`의 보장: 결과를 다시 정리하면 패치가 없다).
4. 쓴 파일은 같은 노드 종류와 값을 같은 순서로 갖고 새 진단이 없다(`hbs_script.md` 25절).
5. 한글과 공백이 든 경로가 동작한다(WU-4).
6. 표준 표기는 사용자가 이 명령을 부를 때만 돈다(HBT-12). `hbs run`, `hbs check`, `hbs plan`은 파일을 정리하지 않는다.
7. 이미 표준 표기인 파일은 쓰지 않는다. 한 파일의 실패가 다른 파일의 처리를 막지 않는다.
8. 읽은 뒤 저장의 비교 전에 디스크에서 바뀐 파일은 쓰지 않는다. 다른 프로그램이 쓴 바이트가 정리한 옛 바이트로 말없이 바뀌지 않고, 없어진 파일이 다시 생기지 않는다. 그 파일은 2이고 19.8절의 줄이 그것을 말한다. 편집기 저장의 비교 걸음과 같은 보장이다(`hbs_workspace.md` 3.7절 4의 1, ER-7).

### 19.5 호출자가 가정하면 안 되는 것

- 정리가 판정이나 검사다. 정리한 파일은 정적 검사를 지난 파일이 아니다(ux.md 3절 "앞 단계의 성공을 뒤 단계의 성공처럼 보이지 않는다").
- 거절되지 않은 파일에 진단이 없다. 경고(`window-not-attached` 같은 것)는 거절하지 않으므로 정리된 파일에도 남는다.
- 진단의 `message` 글(설계 6.9절의 열 줄 밖)과 시스템의 글(`Read::detail`, 저장 실패의 `<detail>`). 계약은 7.3절이 적은 것(경로, 위치, 심각도, 종류, 데이터, 그 열 줄의 글. 열 줄 가운데 셋은 `hbs_script`의 진단이다)과 19.8절의 앞 글이다.
- 같은 파일을 가리키는 다른 글(`a.hbt`와 `.\a.hbt`)이 한 번 처리된다. 받은 글마다 따로 처리한다.
- 저장한 파일이 옛 파일의 속성과 접근 권한을 지닌다. 바꾸기로 들어온 새 파일의 것이다(`hbs_workspace.md` 3.7절 10과 같다).
- 저장의 비교와 바꾸기 사이에 다른 프로그램이 쓴 바이트도 남는다. 비교는 그 걸음 앞에 바뀐 것만 본다. 파일을 잠그지 않는다(편집기 저장과 같다, `hbs_workspace.md` 3.7절).
- 1만 줄 문서의 처리 시간. S2-N5가 재어 꾸러미 보고에 적었고, 시험은 시간을 단언하지 않는다(ACC-2.1).

### 19.6 구현 꾸러미가 닫은 것 (S2-N5, 물결 1c)

S2-N5가 이 절을 구현했다. 별도 검토 뒤 수정 회차가 하나 있었다(꾸러미 S2-N5의 `fix.md`, 결정 21절). 1단계의 박아 둔 답을 고정하던 시험(`tests/args`의 첫 인자 표)은 `fmt`가 명령이라는 새 답을 본다. 명령이 없을 때의 답(3.3절, 8.1절)을 고정하던 1단계 시험(`tests/args`의 첫 인자 표, `tests/binary`의 8.1절 행)은 수정 회차에서 새 철자 `<command>`와 새 글을 본다(19.7절의 17). 그 밖의 1단계 시험은 그대로다. 프로세스를 띄우는 시험은 `hbs_testkit::supervise`의 한도 있는 감독기 아래에서 `hbs.exe`를 `run_bounded`로 띄우고 사건(끝남)으로 촉발한다. 파일은 사례 폴더(`target\testkit\` 아래) 안의 한글과 공백이 든 폴더에 쓴다.

- `tests/fmt/args`: 19.1절의 표의 행마다 `parse_args`의 답(순서, 같은 파일 둘, `--check` 둘, `-`로 시작하는 인자, `<이름>.hbt`가 아닌 이름, 파일 없음, 첫 오류에서 멈춤, 유니코드가 아닌 인자). 실행 파일에서는 사용법 오류마다 8.1절의 메시지와 19.1절의 사용법 줄, 종료 2, 빈 stdout, 건드리지 않은 파일.
- `tests/fmt/files`: `hbs_script::fixtures::FMT_CASES`의 파일마다 정리 뒤의 바이트가 기대 파일과 같고, 다시 `--check`하면 0이다. `--check`는 바이트를 남기고, 바뀔 파일의 줄을 쓰고, 1이다. `refused`는 2이고 바이트가 그대로이며 stderr에 그 진단 줄과 거절 줄이 있다. BOM과 CRLF가 남는다(BOM과 CRLF로 쓴 `spacing`, 그리고 표준 표기인 `fixtures/s2/script/lossless/full_bom_crlf.hbt`). 이미 표준 표기인 파일은 바꾸기가 실패하도록 잡아 두어도 0이다(쓰지 않는다). 저장 실패: 잡아 둔 파일은 2, 경로와 걸음 `바꾸기`의 줄, 옛 바이트, 남지 않은 임시 파일, 그 뒤의 파일은 저장된다. 파일 여럿의 코드(0과 1, 1과 2, 읽지 못한 파일과 거절된 파일 사이의 파일들), 같은 파일 둘, UTF-8이 아닌 파일. 1만 줄 문서(S3의 테스트를 번호 붙인 제목으로 500번, 들여쓰기를 두 배로)가 감독기의 한도 안에 검사되고 1이다. 걸린 시간은 시험이 찍고 단언하지 않는다. `--check`의 경로 줄은 stdout의 바이트 전체로 본다(경로의 글과 LF). 경고(`window-not-attached`)가 있고 거절되지 않은 파일은 `--check`에서 1과 경로 줄, 쓰기에서 0과 손으로 쓴 정리 뒤의 바이트이고, 어느 쪽이든 stderr가 비었다. 경고와 오류가 있어 거절된 파일은 두 진단 줄을 목록 차례로 쓰고 거절 줄의 수는 오류의 수(1)다. 두 시험은 먼저 `hbs_script::parse`로 그 파일들의 진단이 그것임을 본다.
- `tests/fmt/calls`(이 프로세스에서 `fmt`를 부른다): 임시 파일의 이름이 이미 있어 첫 걸음이 실패하는 저장과 그 뒤의 파일(이름에 저장하는 프로세스의 번호가 들므로 자식 프로세스로는 미리 잡을 수 없다), 쓰지 못하는 출력(한 번 말하고 코드는 그대로), `hbs run`이 시험 파일을 정리하지 않는다(19.4절의 6).
- `src/`의 단위 시험: 저장의 끝(S3-CX b부터 공통 `hbs_files::tests/saves`: 바꾸기, 읽은 뒤 바뀐 대상(같은 길이의 다른 바이트, 더 긴 것, 더 짧은 것, 빈 것, 없어진 것), 읽을 수 없는 대상(비교 걸음의 실패), 이름이 이미 있는 임시 파일, 바꿀 수 없는 대상), 읽은 뒤 디스크에서 바뀐 파일이 코드 2와 19.8절의 줄이라는 것(`fmt::tests`. 읽기와 저장 사이에 파일을 바꾸는 일은 `hbs.exe`를 띄우는 시험이 이음매 없이 일으킬 수 없다), 19.8절의 글(`text::tests`).
- S3-CX b: 실패한 교체 뒤 임시 파일 cleanup 실패는 공통 저장의 실제 Windows 파일 시험으로 확인한다. 동작 시험이 없는 갈래는 임시 파일을 만든 뒤 쓰기 도중의 장치 오류다. 시험이 이음매 없이 그것을 일으킬 길이 없다(`hbs_workspace.md` 9절과 27.12절의 확인할 것 5가 같은 갈래를 그렇게 적었다). 그 글은 단위 시험으로 본다.

### 19.7 정한 것

계획과 부록이 정하지 않아 계약 행이 지어내지 않은 일곱을 주도 세션이 S2-N5 전에 정했다(꾸러미 S2-C 결정 20절). 계약 행의 제안 그대로다.

| # | 정한 것 | 이 절의 자리 |
|---|---|---|
| 1 | `fmt` 뒤 인자는 3.3절의 `run`과 같은 규칙이다: 순서 자유, 두 번 쓴 `--check`는 `Repeated { option: "--check" }`, `-`로 시작하는 다른 인자는 `Unknown`, 파일이 없으면 `Missing { option: "<file.hbt>" }`. 사용법 줄은 둘째 줄로 `사용법: hbs fmt <file.hbt>... [--check]` | 19.1절 |
| 2 | `.hbt`가 아닌 파일은 `UsageError`의 새 갈래 하나(`NotHbt`)이고 8.1절에 그 행이 하나 있다 | 19.1절, 8.1절 |
| 3 | 파일마다 따로 처리한다. 한 파일이 실패해도 나머지를 처리한다. 종료 코드는 파일들의 코드 가운데 가장 큰 것이다(2, 1, 0의 차례) | 19.2절, 19.3절 |
| 4 | 저장 실패는 코드 2이고, 경로와 실패한 걸음을 말하는 메시지다 | 19.3절, 19.8절 |
| 5 | `--check`는 바뀔 파일마다 그 경로 한 줄을 stdout에 쓴다 | 19.2절 |
| 6 | 같은 파일을 두 번 받으면 받은 차례대로 두 번 처리한다(경로를 정규화해 견주지 않는다, 3.3절) | 19.1절 |
| 7 | 거절되지 않은 파일의 경고도, 단계 라벨도 쓰지 않는다. 정리는 검사가 아니고 경고는 `hbs check`가 보인다 | 19.2절 |

그 아래는 S2-N5가 구현하며 이 일곱과 3.3절, 8절에 맞춰 고른 읽기다(꾸러미 S2-N5 보고). 13과 15는 수정 회차가 고쳤고 16과 17은 수정 회차가 더했다(결정 21절).

| # | 읽기 | 이유 |
|---|---|---|
| 8 | `.hbt`인지는 마지막 경로 성분의 접미사로 본다: 대소문자까지 정확히 `.hbt`이고 그 앞의 이름이 빈 글이 아니다. `a.HBT`, `.hbt`, `a.hbt.txt`는 `.hbt` 파일이 아니다 | `profile_name_of`(`hbs_files`)가 `.dut.toml`에 두는 규칙과 같다. 3.3절: 경로의 대소문자를 바꾸지 않는다 |
| 9 | 사용법 줄은 첫 인자로 고른다. `fmt`면 19.1절의 줄, 그 밖(첫 인자가 없음 포함)은 3.1절의 줄 | `UsageError`의 갈래는 명령을 싣지 않고, 1단계 시험이 그 갈래들의 모양과 3.1절의 줄을 고정한다 |
| 10 | 파일이 없을 때의 메시지는 8.1절의 `Missing { option }`(그 밖) 행이다: `hbs: 빠진 인자: <file.hbt>` | 8.1절에 더하는 행은 `NotHbt`의 것 하나다(위의 2) |
| 11 | 거절된 파일은 진단 줄 뒤에 19.8절의 거절 줄 하나를 쓴다 | 진단 줄만으로는 그 파일을 정리하지 않았다는 것이 글로 남지 않는다(ER-4). 6.1절이 적재 오류에서 진단 뒤에 메시지 한 줄을 쓰는 것(`Decode`)과 같은 꼴이다 |
| 12 | 거절된 파일의 진단은 층 `syntax`와 `structure`의 것을 심각도와 상관없이 쓴다 | 이 절의 계약 글(19.2절의 5): "그 파일의 진단(층 `syntax`와 `structure`)". 다른 층의 진단은 위의 7대로 쓰지 않는다 |
| 13 | 저장의 걸음 셋(비교, 임시 파일 쓰기, 바꾸기)과 임시 파일의 이름은 편집기 저장(`hbs_workspace.md` 3.7절 4)과 같다. 비교의 기준은 이 호출이 그 파일에서 읽은 바이트다. 지우지 못한 임시 파일은 줄 하나로 말한다 | 꾸러미 S2-N5의 지시: "1단계와 같은 안전한 쓰기(임시 파일, 바꾸기)". 처음 보고는 비교 걸음 없이 둘째와 셋째 걸음만 가져왔고, 검토의 계약 문제 1이 그 사이에 다른 프로그램이 쓴 바이트를 잃는다고 보였다. 주도 세션이 비교를 요구했다(결정 21절, `fix.md`의 F4). ER-7의 주: 남은 파일은 이름으로 알아본다. 계약 27이 둘째 원인을 싣기로 정했다(`leftover`) |
| 14 | `--check`의 경로 줄을 stdout에 쓰지 못하면 8.5절의 `Output` 줄을 한 번 쓰고 코드는 그대로다 | 6.2절: 결과 줄을 쓰지 못해도 코드는 결과의 것이다. 같은 실패를 줄마다 되풀이하지 않는다 |
| 15 | 바뀌는지는 `format`의 패치가 있는지로 본다. 적용한 바이트를 읽은 바이트와 다시 견주지 않는다 | 이 절의 계약 글 "패치가 없는 파일은 쓰지 않는다"와 꾸러미 S2-N5의 지시 "바이트 그대로 둘 파일은 쓰지 않는다". `format`은 바뀌는 들여쓰기와 바뀌는 코드에만 패치를 주고 이미 표준인 문서에는 패치가 없으므로(`hbs_script.md` 25절) 둘은 같다. 처음 보고는 바이트를 다시 견주는 갈래를 두었으나 어떤 입력에서도 돌지 않았다(검토 F3, AGENTS 10) |
| 16 | 저장의 비교에서 대상이 없어졌으면 바뀐 것이다: 다시 만들지 않는다. 비교는 대상을 읽은 바이트의 길이보다 한 바이트 더 읽어 견준다. 대상을 열거나 읽지 못하면(다른 프로그램이 공유 없이 잡은 파일 같은 것) 걸음 `비교`의 저장 실패다 | 꾸러미 S2-N5의 `fix.md` F4: "읽은 뒤에 디스크의 파일이 바뀌었으면 그 파일을 쓰지 않는다". 지운 파일은 사용자가 지운 것이다. 편집기는 없어진 파일을 새로 쓰지만(`hbs_workspace.md` 3.7절 4의 1) 그것은 사용자가 편집한 문서의 저장이고, `fmt`가 쓸 바이트는 없어진 파일에서 지은 것이다. 한 바이트 더 읽으면 더 긴 파일을 알아본다 |
| 17 | 명령이 없으면 `Missing { option: "<command>" }`이고 그 글은 `hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다`다. 그 뒤의 사용법 줄은 3.1절의 줄이다(위의 9) | 1단계의 `Missing { option: "run" }`과 글 "이 단계의 명령은 run 하나다"는 `fmt`가 생겨 사실이 아니다(정직성 규칙, 검토의 계약 문제 4, 결정 21절, `fix.md`의 F5). 철자는 `<test.hbt>`, `<file.hbt>`처럼 자리를 대는 글이다. 이 단계에 명령을 더하는 꾸러미(`check`, `plan`)가 이 글과 그것을 고정한 시험을 다시 맞춘다. S2-N16a가 맞췄다: 글은 `hbs: 명령이 없다. 이 단계의 명령은 run, fmt, check, plan, engine이다`다(20.9절, 20.18절) |

### 19.8 메시지

8절의 규칙(`hbs: `로 시작, 줄 끝 LF, 아래 글이 바이트로 계약, `<경로>`는 `Path::display`의 글)을 따르는 `hbs fmt`의 메시지다. 시스템의 글(`<detail>`)은 계약이 아니다.

| 때 | 메시지 | English |
|---|---|---|
| 입력 한도 초과(S3-CX a) | 8.2절 Input(Read)의 고정 한도 글(뒤에 바뀜, 꾸러미 FU-LIM, main `2461e1b`: `Input(Limit)` 행, 같은 글). 종료 2이고 바이트를 쓰지 않는다 | §8.2 Input(Read) |
| 읽지 못한 파일 | 8.2절의 `Input(Read { path, detail })` 행: `hbs: <경로>: 파일을 읽지 못했다: 운영체제 원문: <detail>` | hbs: <path>: could not read file: OS raw text: <detail> |
| UTF-8이 아닌 파일 | 8.2절의 `Text { path, error: InvalidUtf8 { .. } }` 행: `hbs: <경로>:<줄>:<칸>: UTF-8이 아니다: <바이트>` | §8.2 invalid UTF-8 |
| `format`이 거절한 파일(진단 줄 뒤) | `hbs: <경로>: 정리하지 않았다(문제 진단 <n>개, 위에 적었다)`. `<n>`은 위에 쓴 진단 가운데 심각도 `error`인 것의 수 | `hbs: {}: formatting refused ({errors} errors listed above)` |
| 읽은 뒤 디스크에서 바뀌어 쓰지 않은 파일(바이트가 다르거나 없어짐) | `hbs: <경로>: 읽은 뒤 디스크에서 바뀌었다. 쓰지 않았다` | `hbs: {}: changed on disk after reading. Write refused` |
| 저장 실패 | `hbs: <경로>: 저장하지 못했다(<걸음>): 운영체제 원문: <detail>`. `<걸음>`은 `비교`(대상을 열고 읽기), `임시 파일 쓰기`(임시 파일을 만들고 쓰고 flush하기), `바꾸기`(임시 파일로 대상을 바꾸기) | `hbs: {}: could not save ({step}): OS raw text: {detail}` |
| 실패한 저장의 임시 파일을 지우지 못함(저장 실패 줄 뒤) | `hbs: <임시 파일>: 임시 파일을 지우지 못해 남았다: 운영체제 원문: <detail>` | `hbs: {}: temporary file remains: OS raw text: {detail}` |
| `--check`의 경로 줄을 stdout에 쓰지 못함 | 8.5절의 `Output` 행: `hbs: 결과를 쓰지 못했다: 운영체제 원문: <detail>` | hbs: could not write results: OS raw text: <detail> |

## 20. 계약 50: 2단계의 명령줄과 적재 (`fmt` 밖)

계약 50 가운데 `hbs fmt`(19절) 밖의 글이다: `hbs check`, `hbs plan`, `hbs run`의 테스트 파일 여럿과 `--test`, `--tag`, 2단계의 적재(팩 자리에서 지은 레지스트리, 프로필 사슬, import, 목록의 프로필, 절차 파일, 이미지), 시뮬레이터에 주는 것, 기록 머리의 입력·팩·단위·선택·이미지, 새 오류의 글. 계약 행(꾸러미 S2-C3 행 i3)이 글과 골격을 쓰고, 구현 꾸러미 S2-N16a(적재기, `check`, `plan`)와 S2-N16b(`run`의 넓힘과 스트림, 1단계 적재 길의 끝)가 구현한다(꾸러미 S2-C 계획 4절의 계약 48 = 결정 2절의 계약 50, 계획 2절의 12, 7.2절). 스트림을 받는 호스트(계약 29의 단위 29f)는 21절과 11.3절이다.

### 20.1 근거

| 이 절의 내용 | 온 곳 |
|---|---|
| 명령 `check`, `plan`, `run`의 꼴과 종료 코드, 단계 낱말 `정적 검사`, `check`가 건너뛴 테스트를 이유와 함께 보인다 | 꾸러미 S2-C 계획 1.1절, 4절의 계약 48, 부록 A 5절. 설계 7장 "명령줄". `requirements.md` CHK-5. `ux.md` 3절 |
| 테스트 파일 여럿은 실행 하나다. 선택이 뺀 테스트는 기록에 없고 머리가 선택을 쓴 그대로 싣는다 | 계획 OD-66 (a). `hbs_engine.md` 16.9절. `hbs_record.md` 4.2절 |
| 아무것도 고르지 않았거나 고른 것이 모두 건너뛰면 거부가 아니라 종료 3 | 계획 2절의 19. `hbs_plan.md` 6.2절 |
| 적재: `find_project`, 제품 자리와 프로젝트 자리, 사용자 자리는 읽지 않음(계약 변경 S3-CS 뒤로 읽는다: 프로젝트가 고정한 팩만, `hbs_files.md` 29.1절), `load_registry`, `Registry::build`, 세대 1, 사슬, import의 닫힘, 목록의 프로필, 절차 파일, 이미지의 사실 | 계획 4절의 계약 48, 3.2절, 3.5절, OD-11 (a), OD-62 (a), OD-69 (a). `hbs_files.md` 17~23절, 29절. `hbs_plan.md` 2절, 4.10절, 6절, 7절. `hbs_catalog.md` 23절 |
| 시뮬레이터의 인자: `dut`는 사슬의 파일마다, `type`은 프로필의 역할이 쓰는 타입마다, 그 수는 코드 상수가 묶고 넘으면 이름 붙은 오류 | 계획 OD-47 (a), 계약 48. `hbs_sim.md` 18.1절, 27절의 H20 |
| `find_project`에는 `..`가 없는 절대 경로를 준다. `NotAbsolute`의 글은 "절대 경로가 아님"이다. 사슬 오류는 발췌와 함께 보인다 | 꾸러미 S2-C 결정 24절(F33), 25절(F1, F33). `hbs_files.md` 16.1절, 18절 |
| 머리의 선택과 이미지 해시를 채우는 규칙, 같은 파일이 `dut`와 `listed_dut`에 함께 들 때의 규칙, 두 `PackPlace`를 옮김 | 결정 23절의 6, 13. `hbs_record.md` 4.2절, 14절의 36. `hbs_files.md` 29.3절 |
| 중단 길의 안전화 차례 | 결정 5절의 safety-4(꾸러미 S1-R 판정). `hbs_engine.md` 16.12절 |
| 명령 없음의 글은 병합 때마다 사실이다 | 결정 22절 |
| 1단계에 박아 둔 답은 구현 꾸러미까지 남는다. 계약 행은 박아 둔 답을 `NotInThisStage`로 바꾸지 않는다 | 계획 W-2 (a), 4절의 계약 48 "Skeleton". `step0.md` 1절, 7절의 4와 5 |
| 새 적재, 복호, 사용법 오류마다 한국어 글 | 계획 4절의 계약 48(꾸러미 S1-C 결정 6절 5번) |

### 20.2 공개 표면 (넓힘)

2절의 표면에 더하거나 바꾼 것이다(2절의 코드 묶음에도 적었다). `Selection`은 `hbs_plan`의, `ChainError`와 `FindProjectError`는 `hbs_files`의 것이다. `// S`는 단계 골격이다(계획 C-1).

```rust
pub struct RunRequest { pub tests: Vec<InputRef>, pub dut: InputRef, pub target: RunTarget, pub out: PathBuf,
    pub selection: Selection }                                                     // 50: selection
pub struct CheckRequest { pub tests: Vec<InputRef>, pub dut: InputRef }            // 50
pub struct PlanRequest { pub test: InputRef, pub dut: InputRef }                   // 50
#[non_exhaustive] pub enum Command { Run(RunRequest), Fmt(FmtRequest), Check(CheckRequest), Plan(PlanRequest) }
pub enum UsageError { /* 2절과 19.1절의 갈래, 그리고 */ NotAName { option: &'static str, argument: OsString } }
pub enum CheckCode { Clean = 0, Findings = 1 }                                     // + Copy
pub fn check(request: &CheckRequest, install: &Install, out: &mut dyn Write, err: &mut dyn Write)
    -> Result<CheckCode, CliError>;                                                // S2-N16a: 진짜
pub fn plan(request: &PlanRequest, install: &Install, out: &mut dyn Write, err: &mut dyn Write)
    -> Result<CheckCode, CliError>;                                                // S2-N16a: 진짜
impl Install { pub fn packs(&self) -> &Path; }                                     // 진짜
pub enum CliError { /* 2절의 갈래, 그리고 */ AbsolutePath { path: PathBuf, detail: String },
    Project { path: PathBuf, error: FindProjectError }, ProjectsDiffer { first: PathBuf, other: PathBuf },
    Chain(ChainError), TooManyTypes { count: usize }, Units(WireError),               // Units: 수정 회차(A11)
    RoleTypeMissing { role: Name, type_name: TypeName },                             // S2-N16b 수정 회차(A11, 결정 51절의 C3)
    RoleTypeAmbiguous { role: Name, type_name: TypeName } }
pub const STREAM_CREDIT: u64 = 1;  pub const STREAM_BUDGET: usize = 8;             // 21.4절
pub const LOG_LINES_MAX: usize = 100;                                              // 21.5절
pub const TYPE_INPUTS_MAX: usize = 32;                                             // 20.10절
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `RunRequest::selection` | `--test`와 `--tag`가 준 선택. 쓴 그대로, 명령줄 차례 | 빈 선택은 모든 테스트를 고른다. 무엇을 고르는지는 사전 점검이 정한다(20.7절의 8, 9) |
| `CheckRequest` | `hbs check` 한 번 | 명령줄에서 온 요청은 `tests`가 하나 이상이다. 같은 파일을 두 번 받으면 두 번 든다(19.7절의 6과 같다) |
| `PlanRequest` | `hbs plan` 한 번 | 테스트 파일 하나 |
| `CheckCode` | 끝난 `check`와 `plan`의 종료 코드 | `Findings`는 보인 진단 가운데 심각도 `error`나 `unresolved`가 있다는 것이다. 적재 오류는 `CliError`이고 종료 2다 |
| `Install::packs` | 제품 팩 자리 `<폴더>\packs`(설계 4) | 경로를 지을 뿐이다(4절). 적재기가 `load_registry`에 준다. std 팩 폴더의 부모다 |
| `CliError`의 새 갈래 | 20.4절의 적재 오류. `Units`는 A11의 단위 입력을 짓지 못한 것이다(`encode_units`의 거절). `RoleTypeMissing`과 `RoleTypeAmbiguous`는 A11이 어느 `uses` 줄도 부르지 않는 프로필 역할의 타입을 찾지 못한 것이다(S2-N16b 수정 회차, 결정 51절의 C3). 계약 행의 단계 골격 `NotInThisStage`는 S2-N16b가 없앴다 | 모두 종료 2이고 실행 폴더가 없다(6.2절). 글은 20.9절 |
| `UsageError::NotAName` | 값이 이름이어야 하는 선택(`--tag`)의 값이 이름이 아니다 | 받은 인자 그대로다. 글은 8.1절 |

- 모양 바뀜(W-3): `RunRequest`에 멤버 `selection`. 그 리터럴을 쓰던 곳(`src/command.rs`의 `parse_args`, `src/session.rs`의 단위 시험, `tests/args`, `tests/support`)에 빈 선택을 더했다. 동작과 기대는 그대로다.
- `Command`에 `Check`, `Plan`, `UsageError`에 `NotAName`. 계약 행의 `parse_args`는 셋을 만들지 않았다. S2-N16a가 `parse_args`와 실행 파일에 `check`와 `plan`을 이었다(20.3절, 2.1절). `NotAName`은 S2-N16b가 `--tag`의 규칙과 이었다. 실행 파일은 네 명령 밖의 `Command`(`#[non_exhaustive]`)를 닿지 않는 갈래로 둔다.

### 20.3 명령줄

S2-N16a(`check`, `plan`)와 S2-N16b(`run`의 넓힘)부터의 꼴이다. `check`와 `plan`은 S2-N16a가 이었다(20.18절): 첫 인자 `check`, `plan`의 박아 둔 답(`NotSupportedYet { option: <그 글> }`)과 그것을 고정한 시험(`tests/args`의 첫 인자 표, `tests/binary`의 `check` 행)이 아래 표의 답으로 바뀌었다(넘김, 결정 34절의 12). S2-N16b까지 `parse_args`와 실행 파일은 `run`에 1단계에 박아 둔 답을 그대로 주었다(계획 W-2 (a)): `run`의 `--test`, `--tag`는 `NotSupportedYet { option: <그 글> }`, `run`의 둘째 테스트 파일은 `NotSupportedYet { option: "<test.hbt>" }`이었다. S2-N16b가 아래 표의 `run` 행과 사용법 줄을 이으며 그것을 고정한 시험(`tests/args`의 `run` 뒤 인자의 표, `tests/binary`의 둘째 테스트 파일 행과 `run`의 사용법 줄)을 함께 바꿨다(20.19절의 14).

```
hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id 또는 제목>]... [--tag <태그>]...
hbs check --bench <파일>
hbs plan  <test.hbt> --dut <file.dut.toml> [--test <id 또는 제목>]... [--tag <태그>]...
hbs run   <test.hbt>... (--dut <file.dut.toml>)... --simulated --out <folder> [--test <제목>]... [--tag <태그>]...
```

`--dut`를 여러 번 받는 것(판단 D-28)과 `check --bench`는 꾸러미 FX-PROF부터다(20.3.1절, 20.5.2절). 그 앞의 `check`와 `run`은 `--dut` 하나였고 둘째는 `Repeated`였다.

규칙은 3.3절 그대로다: 왼쪽부터 하나씩 읽고 첫 오류에서 멈추며 순서는 자유다. 유니코드가 아닌 인자는 그 자리가 무엇이든 `NotUnicode`다. 파일을 읽지 않고 있는지 보지 않는다. 경로는 받은 글 그대로다.

| 명령 | 인자 | 결과 |
|---|---|---|
| `check` | 테스트 파일 | 하나 이상, 받은 차례로. 같은 파일 둘은 둘이다 |
| | `--dut` | 3.3절의 값 규칙. 여러 번 받는다(FX-PROF, 20.3.1절. 그 앞에는 두 번째면 `Repeated`였다) |
| | 첫 인자 `--bench` | 벤치 파일 검사의 꼴이다(20.5.2절). 테스트 파일 뒤의 `--bench`는 아래 행대로 `Unknown`이다 |
| | `--test`, `--tag` | `run`의 행과 같다(FX-GEN2, 판단 D-20: 검사는 실행이 적용하는 것을 적용한다). `CheckRequest::selection`, `PlanRequest::selection` |
| | `--bench`, `--arm`, `--image`, `--require` | `Unknown { argument }`(22.2절. 2단계에는 `NotSupportedYet { option }`이었다. FX-GEN2가 이 행을 지금 동작에 맞췄다) |
| | 그 밖의 `-`로 시작하는 인자(`--simulated`, `--out` 포함), 빈 글 | `Unknown { argument }`: `check`의 선택이 아니다 |
| `plan` | 테스트 파일 | 정확히 하나. 둘째는 `Repeated { option: "<test.hbt>" }`다: `plan`은 계획 하나를 보이는 명령이라 둘째 파일은 나중의 꼴이 아니다 |
| | `--dut` | 3.3절의 값 규칙. 두 번째면 값을 보기 전에 `Repeated { option: "--dut" }`다(FX-PROF 뒤에도 하나다, 20.3.1절) |
| | 나중의 선택, 그 밖 | `check`와 같다(`--bench`는 어느 자리든 `Unknown`이다) |
| `run` | 테스트 파일 | 하나 이상(OD-66 (a)), 받은 차례로 |
| | `--test` | 다음 인자가 값이다(3.3절의 값 규칙: 무엇이든 그대로, 없거나 빈 글이면 `Missing { option: "--test" }`). 여러 번 쓸 수 있고 받은 차례로 `selection.tests`에 든다. 값은 테스트의 제목이나 id이고 쓴 그대로다. 무엇을 고르는지는 사전 점검이 정한다(`hbs_plan.md` 6.2절) |
| | `--tag` | 같다. 값은 이름이어야 하고(`hbs_schema::Name`) 아니면 `NotAName { option: "--tag", argument }`다. 받은 차례로 `selection.tags` |
| | `--dut`, `--simulated`, `--out`, 그 밖 | 3.3절 그대로다. 나중의 선택 목록에서 `--test`와 `--tag`가 빠진다 |

- 빠진 것을 보는 차례: `check`와 `plan`은 테스트 파일(`Missing { option: "<test.hbt>" }`), `--dut`. `run`은 3.3절 그대로다.
- 사용법 줄은 첫 인자로 고른다(19.7절의 9를 넓힌다). 꾸러미 SUITE-N2가 세 줄의 끝에 실행 묶음의 꼴을 더했다: `check`의 줄 끝에 ` | --suite <묶음 파일> [--dut <file.dut.toml>]...`(영어 ` | --suite <suite file> [--dut <file.dut.toml>]...`), `plan`의 줄 끝에 ` | --suite <묶음 파일> [--dut <file.dut.toml>]`(영어 ` | --suite <suite file> [--dut <file.dut.toml>]`), `run`의 줄은 3.1절이다. 아래는 그 앞의 줄이다. `check`면 `사용법: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id 또는 제목>]... [--tag <태그>]... | --bench <파일>`(FX-PROF부터. 영어 줄은 `Usage: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id or title>]... [--tag <tag>]... | --bench <file>`. 그 앞의 줄은 `--dut <file.dut.toml>`이고 `| --bench`가 없었다), `plan`이면 `사용법: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id 또는 제목>]... [--tag <태그>]...`(FX-GEN2부터. 영어 줄은 `Usage: …`에 `[--test <id or title>]... [--tag <tag>]...`), `fmt`면 19.1절의 줄, 그 밖(첫 인자가 없음 포함)은 `run`의 줄이다. `run`의 줄은 S2-N16b부터 `사용법: hbs run <test.hbt>... --dut <file.dut.toml> --simulated --out <folder> [--test <제목>]... [--tag <태그>]...`(3.1절)이고 그때까지는 1단계의 줄이었다.
- **명령 없음의 글**(결정 22절: 병합 때마다 사실이어야 한다). 계약 행은 `parse_args`에 명령을 더하지 않았으므로 글은 `hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다` 그대로였다. `check`와 `plan`을 명령으로 만든 S2-N16a가 그 글을 `hbs: 명령이 없다. 이 단계의 명령은 run, fmt, check, plan, engine이다`로, 그것을 고정한 시험(`tests/args`의 첫 인자 표, `tests/binary`의 8.1절 행)과 함께 바꿨다(8.1절, `src/main.rs`의 단위 시험).
- `run`이 받는 테스트 파일이 하나 이상이 되어(S2-N16b) 1단계의 `TestCount { count: 2 }`와 그 글을 고정한 시험(`tests/load`의 `a_request_without_exactly_one_test_file_stops_at_once`, `src/text.rs`의 `the_load_errors_have_the_words_of_8_2`)이 바뀌었다: `TestCount`는 0개일 때만이고 글은 20.9절이다. 종료 코드(2)는 그대로다. 적재 길이 바뀌어 기대가 바뀐 다른 1단계 시험은 20.14절의 넘김 목록과 20.19절의 14에 있다.

### 20.3.1 프로필 축의 명령줄 (꾸러미 FX-PROF, 판정 99의 판단 D-28)

같은 테스트를 `duts`의 프로필마다 돌리거나 검사하는 일을 명령 하나로 한다. 여러 프로필은 실행(검사)을 여러 번 하는 것이다: 프로필마다 따로 돌고, 한 기록에 두 프로필을 섞지 않는다. 엔진, 기록 형식, 내보내기 형식은 그대로다(판정 99의 FX-PROF 지시, 판단 1).

```rust
pub struct EachProfile<R> { pub request: R, pub duts: Vec<InputRef> }        // FX-PROF
pub enum Command { /* 그 밖의 갈래와 */ RunProfiles(EachProfile<RunRequest>),
    CheckProfiles(EachProfile<CheckRequest>), CheckBench(CheckBenchRequest) }   // #[non_exhaustive]
```

- **받는 것.** `hbs run … --simulated`과 `hbs check`는 `--dut`를 여러 번 받는다. 값마다 3.3절의 값 규칙이다(없거나 빈 글이면 `Missing { option: "--dut" }`). 받은 차례로 든다. 같은 파일 둘은 둘이다(테스트 파일과 같다). 자리는 자유다.
- **답.** `--dut`가 하나면 지금 그대로 `Command::Run`, `Command::Check`다. 둘 이상이면 `Command::RunProfiles`, `Command::CheckProfiles`다. `EachProfile`의 `request`는 프로필 모두가 함께 쓰는 요청이고, 그 `dut`는 첫 `--dut`다. `duts`는 첫 것을 넣은 모든 `--dut`이고 받은 차례다. 실행기는 프로필마다 `dut`(실행은 폴더도, 20.7.1절)를 바꾼 요청으로 돈다.
- **`plan`은 하나다**(지시의 목표 4). 둘째 `--dut`는 지금처럼 값을 보기 전에 `Repeated { option: "--dut" }`다.
- **벤치 실행은 프로필 하나다.** `--bench`와 함께 둘째 `--dut`는 `Repeated { option: "--dut" }`다. `--bench`가 먼저 왔으면 둘째 `--dut`의 자리에서(그 값을 보기 전), 뒤에 오면 `--bench`의 자리에서(그 값을 보기 전)다. 이유: 벤치에서 프로필을 바꾸는 것은 사람이 보드를 바꿔 끼우는 일이다. 실행기가 프로필을 차례로 돌면 앞 프로필의 보드에 뒤 프로필의 테스트가 무장된다. 프로필을 차례로 도는 실행은 시뮬레이션뿐이다.
- **`check --bench`.** `check` 다음의 첫 인자가 `--bench`면 벤치 파일 검사의 꼴이다(20.5.2절).
- **사용법 줄**(8.1절의 메시지 뒤): `run`은 3.1절의 줄, `check`는 20.3절의 줄이다. 둘 다 `(--dut <file.dut.toml>)...`이고 `check`는 `| --bench <파일>`을 더 가진다. `plan`의 줄은 그대로다. 도움말(`hbs help`)은 그 줄들이다.
- 시험: `tests/fx_prof/args.rs`(`run`과 `check`의 여러 `--dut`, 벤치 실행과 `plan`의 하나, `check --bench`의 꼴), `src/main.rs`의 `the_usage_line_is_the_one_of_the_first_argument`.

### 20.4 적재 (세 명령이 같이 쓴다)

`check`, `plan`, `run`은 한 적재기로 입력을 읽는다. S2-N16a가 쓰고(`check`, `plan`), S2-N16b가 `run`을 그것으로 바꾸며 1단계의 적재 길(6.1절의 1~6, `Install::type_files`와 `STD_TYPE_FILES`, 머리의 타입 집합 다이제스트, `run_input_digest`를 부르는 것)을 없앴다(계획 2절의 12, 20.19절). 길은 하나다.

S3-CX a: 바이트 읽기는 `hbs_files::read_input_limited`와 그 공통 표(35절)를 쓴다. A1 Test, A2 Project, A4/A8 사슬의 각 파일 DutLayer, A5 SimModel, A6 Procedure, A7 Import, A9 Image다. A3의 팩 발견/적재도 Manifest·TypeFile·CommandFile 및 불투명 페이로드 한도를 쓴다. 크기를 먼저 보고 UTF-8이 맞는 파일의 첫 초과 줄을 본다. 한도 초과는 입력·사슬의 읽기 실패, import의 진단, 목록 프로필의 NotLoaded, 레지스트리 문제, 이미지의 Unreadable로 보인다. 세 명령이 같은 적재기로 이 표를 적용한다. 뒤에 바뀜(꾸러미 FU-LIM, main `2461e1b`): 입력·사슬의 읽기 실패는 값 `InputError::Limit`이고 글은 8.2절의 `Input(Limit)` 행이다.

차례는 아래와 같고 처음 실패한 곳에서 멈춘다. 실패는 그때까지 읽은 파일의 진단(7.3절)을 쓰고, 그다음 8.2절이나 20.9절의 글을 쓰고, `CliError`를 돌려준다(종료 2). 실행 폴더를 만들지 않는다(OD-26).

| # | 하는 일 | 실패 |
|---|---|---|
| A0 | 요청: 테스트 파일이 하나 이상(`check`, `run`). 경로가 유니코드인지(테스트 파일, `dut`, 설치의 `packs()`, 그리고 `run`은 `out`과 설치의 `sim_host()`, 그 차례). `run`의 `out`을 절대 경로로(6.1절의 0) | `TestCount { count: 0 }`, `NotUnicode`, `OutPath` |
| A1 | 테스트 파일마다(받은 차례) `read_input(경로, 기대)`, `TextDocument::parse`, `hbs_script::parse`(6.1절의 1) | `Input`, `Text` |
| A2 | 프로젝트: 테스트 파일마다 `std::path::absolute(경로)`를 `find_project`에 준다. 모든 테스트 파일의 답이 같아야 한다(같은 폴더, 또는 모두 프로젝트 없음). 있으면 `<프로젝트>\hbstudio.toml`을 `read_input`, `parse_toml`, `hbs_bench::decode_project` | `AbsolutePath`, `Project`, `ProjectsDiffer`(첫 파일과 다른 첫 파일), `Input`, `Toml`, `Decode` |
| A3 | 레지스트리: `load_registry(&PackPlaces { product: Some(install.packs()), user: install.user_packs(), project: 프로젝트 폴더의 project_pack_place }, 프로젝트 값, &[])`(`user`는 계약 변경 S3-CS. `hbs.exe`의 배치는 언제나 준다, 4절), 그 조각으로 `Registry::build(조각, UnitTable::product())`. 스냅숏은 세대 `Generation(1)`이고 내용 다이제스트는 `registry_content_digest`(고른 팩과 `[type]` 고정, `hbs_files.md` 29.2절)다. 레지스트리의 문제는 20.9절의 줄로 보이고 멈추지 않는다 | 없다(문제는 레지스트리의 내용이다) |
| A4 | 프로필 사슬: `profile_name_of(dut)`, `read_profile_chain(dut, 기대)`. `기대`는 `dut.expected`가 있으면 그것 하나, 없으면 빈 목록이다. `InputRef`는 다이제스트 하나만 지니므로, `expected`를 준 요청은 파일 하나인 프로필(`extends` 없음)만 돌 수 있다: 사슬이 파일 `n`개(`n` ≥ 2)면 `read_profile_chain`이 사슬을 끝까지 읽은 뒤 `Chain(LengthMismatch { expected: 1, read: n })`이고 종료 2다(`hbs_files.md` 17절, 20.13절). S3-CX c부터 `hbs_files::decode_profile_chain(사슬, registry.units())`가 모든 층을 복호하고 모두 값이 있으면 풀이한다(37절). 중간 층이 깨져도 뒤 층의 진단을 모으며, 풀이 진단은 잎에 붙고 경고뿐이면 프로필을 쓴다 | `Input`(이름 규칙, 8.2절), `Chain`, `Toml`, `Decode`(잎부터 처음 error가 있는 파일; 풀이 오류는 잎 파일) |
| A5 | 모델: 풀린 프로필의 `sim`이 있으면 그 값을 쓴 층의 파일(`source_of("sim")`이 이름 짓는 조상의 파일, 없으면 잎) 옆에서 `resolve_sibling`, 그다음 6.1절의 3(복호의 단위 표는 `registry.units()`) | 6.1절의 3과 같다. 경로 규칙의 글은 8.2절의 모델 경로 행이고 위치는 그 층의 파일에서 `sim` 값의 시작이다 |
| A6 | 절차 파일(판단 D-22, 꾸러미 FX-GEN): 사슬에서 `procedures`를 쓴 층마다, 가까운 층부터, 그 값을 그 층의 파일 옆에서 `resolve_sibling`, `read_input`, `TextDocument::parse`, `hbs_script::parse`. 층이 쓴 값은 `hbs_files::ProfileLayerFindings::procedures`다. 절차 파일마다 A7의 규칙으로 그 import의 닫힘을 읽는다. 가장 가까운 층의 절차 파일이 `DutInput::procedures`이고, 더 먼 층의 것은 `hbs_plan::ProcedureLayers::run`이다(A10). 그룹 이름 단위로 합치는 것은 계획이다(`hbs_plan.md` 4.10의 20). 층마다의 절차 파일과 그 닫힘이 모두 `run`의 실행 입력이다(`Inputs::procedures`, 20.8절의 `procedure`, 기록 판 3, FX-GEN2) | `Input`(경로 규칙의 글은 20.9절의 절차 파일 행), `Text` |
| A7 | import: 테스트 파일마다 `close_imports(뿌리, 읽개)`. 읽개는 `read_import(가져오는 파일, 쓴 글)`의 답을 공통 `hbs_files::import_source`로 옮긴다: `File { path, file }`은 경로의 글과 바이트와 다이제스트, 나머지는 같은 이름의 갈래다. CLI는 읽은 파일을 진단·기록 입력용으로 보관하고 별도로 매핑하지 않는다(S3-CX c). 닫힘의 한도와 읽지 못한 import는 계획의 진단이다(`hbs_plan.md` 4.10절, 7절) | 없다(진단이다) |
| A8 | 목록의 프로필(OD-69 (a)): 모든 테스트 파일의 `listed_profiles`를 처음 이름 지은 차례로 한 번씩, 실행 프로필의 이름은 빼고. 이름마다 실행 프로필 잎 파일의 폴더에서 `<이름>.dut.toml`로 A4를 하고, A6처럼 그 프로필의 절차 파일과 그 import의 닫힘을 읽는다(판단 D-19: 각 목록 프로필은 자기 절차 파일로 검사한다). 실패는 멈추지 않는다(판단 D-21). 그 파일이 없으면(`try_exists`가 거짓) 없음이고 계획의 입력에 넣지 않는다: 계획이 `dut-profile-unknown`을 낸다. 사슬이나 절차 파일을 읽지 못하면 `hbs_plan::ListedSource::Unreadable(이유)`이고, 이유는 그 실패가 실행 프로필의 것이었으면 쓴 메시지(8.2절, 20.9절)의 첫 줄에서 앞의 `hbs: `를 뺀 글을 두 언어로 지은 것이다(FX-GEN-W 요청 2, FX-GEN2: 계획의 각 언어 문장에 그 언어의 이유가 든다. 그 앞에는 콘솔 언어의 글 하나였다). A10의 `assemble`이 그것을 `Listed::NotLoaded { name, reason }`으로 계획에 준다. `reason`은 두 언어의 이유(`LocalizedText`)다(`hbs_plan::Listed`). 두 진단(`duts` 줄)은 계획이 내는 경고라서 세지 않는다. 읽은 프로필의 파일 진단은 다른 파일의 것처럼 센다 | 없다 |
| A9 | 이미지: 풀린 프로필의 `[image]` 항목마다(프로필의 차례) 그 값을 쓴 층의 파일(`source_of("image")`) 옆에서 `resolve_sibling`, `read_input(경로, None)`, `image_segments(바이트, format, base)`(항목이 선언한 형식과 기준 주소, `hbs_bench::Image`의 `format`과 `base`. 원시 이진은 `format = "binary"`가 선언할 때만 읽는다, 계약 변경 S3-CS 행 CS-a, `hbs_files.md` 22절). 사실은 `Present { digest, segments }`이고, 파일이 없으면 `Missing`, 그 밖의 읽기 실패, 경로 규칙의 실패, `image_segments`의 거절은 `Unreadable { detail }`(20.9절의 이미지 글)이다. 없음은 시스템의 글로 가르지 않는다(`InputError::Read`의 `detail`은 로캘마다 다르고 계약이 아니다, 8.2절): `read_input`이 `Read`로 실패하면 그 경로에 `std::path::Path::try_exists`를 한 번 묻고, `Ok(false)`면 `Missing`, `Ok(true)`나 `Err`면 그 `Read`의 `detail`로 `Unreadable`이다 | 없다(사전 점검이 본다, `hbs_plan.md` 6.2절) |
| A10 | 계획: 테스트 파일마다 `hbs_plan::assemble(닫힘, 실행 프로필과 그 층별 절차 파일, 목록 프로필을 이름으로 주는 읽개, 레지스트리, 팩 그룹, 그룹 파일)`이 입력(`hbs_plan::Assembly`: `PlanInput`과 `ProcedureLayers`)을 짓는다(FX-GEN-W 요청 1: 작업공간이 옮겨 갈 같은 함수, `hbs_plan.md` 4.10.1). 파일을 읽는 것은 적재기이고 함수는 읽은 것을 받는다. `files`는 그 파일의 닫힘(`Closure::files`), 그다음 실행 프로필의 절차 파일들(가까운 층부터, 각각 뒤에 그 import의 닫힘. 가장 가까운 것이 `procedures`의 자리), 그다음 그 파일이 이름 지은 목록 프로필 가운데 읽은 것마다 같은 꼴의 절차 파일들, 그다음 팩 그룹의 명령 파일이다(판단 D-19, D-22). 닫힘 안의 import는 그 닫힘이 놓인 자리부터 센다. 팩 그룹의 명령 파일은 레지스트리 조각의 글(`GroupFilePart::text`)을 `TextDocument::parse`, `hbs_script::parse`한 것이고 `pack_groups`가 그 자리를 가리킨다(결정 29절의 2). 그 도달은 닫힘과 실행 프로필의 절차 파일에서만 찾는다. `listed`는 그 테스트 파일의 `hbs_plan::listed_profiles(스크립트)`(그 파일의 `duts` 줄이 이름 지은 차례로 한 번씩)에서 실행 프로필의 이름을 뺀 이름마다, 그 차례로, A8이 그 이름에 지은 항목(`Listed::Profile` 또는 `Listed::NotLoaded`, 없음은 항목이 없다)이다: `PlanInput::listed`는 `files[0]`의 `duts` 줄이 이름 짓는 프로필이다. 다른 테스트 파일만 이름 지은 프로필은 그 파일의 입력에 들지 않고, 그 프로필의 진단(`NotLoaded`의 `duts` 줄 진단 포함)은 그 이름을 쓴 파일의 `duts` 줄에 선다. 계획은 `hbs_plan::build_assembled(입력들, 선택)`이다(`run`과 `check`는 테스트 파일의 차례로 모두, `plan`은 하나). 선택은 요청의 `--test`·`--tag`(20.3절)다: 선택이 뺀 테스트는 이 실행에 적용되지 않아, 그 테스트만 쓰는 역할은 오류가 아니고 그 테스트는 건너뜀으로도 보이지 않는다(판단 D-20, `hbs_plan.md` 4.10의 25. 그 앞에는 선택이 적재 요청에 없어 그런 역할이 오류였다). 지은 계획에 `hbs_plan::warn_record_lines(계획, hbs_record::MAX_RECORD_LINES)`를 부른다(GEN-R-19). 계획이 먼 층의 절차 파일이나 절차 파일이 import한 파일의 줄을 돌려도 `hbs run`은 멈추지 않는다: 기록 판 3의 머리가 그 파일을 모두 싣는다(20.8절, 판단 D-22의 기록 몫, FX-GEN2. 그 앞에는 `hbs: --dut: Unavailable (…)`와 `RunOption { option: "--dut" }`로 멈췄다) | 없다(진단이다) |
| A11 | 시뮬레이터의 타입(`run`만): 프로필의 역할마다(프로필 차례) `registry.lookup(역할의 타입 이름)`이 `Found`인 타입, 처음 쓴 차례로 한 번씩. 그 파일은 `pack_of_type`의 팩이 있는 자리와 폴더와 조각의 `TypeFilePart::file`이고, 바이트는 적재가 읽은 그 바이트다(조각의 글, 다시 읽지 않는다). 시뮬레이터의 단위 입력(행 j0): `registry.pack_units()`가 비지 않았으면 그 목록을 `PackUnit`으로 옮긴 것의 `hbs_wire::record::encode_units` 글(20.8절) | 계획이 검사를 지났는데(심각도 `error`나 `unresolved`인 진단이 없다) 프로필의 역할의 타입을 레지스트리가 찾지 못하거나(`Missing`) 둘 이상의 major로 찾으면(`Ambiguous`), 프로필 차례로 첫 그 역할에서 `RoleTypeMissing { role, type_name }`나 `RoleTypeAmbiguous { role, type_name }`다(S2-N16b 수정 회차, 꾸러미 S2-C 결정 51절의 C3, 20.19절의 2): 그런 역할은 어느 `uses` 줄도 부르지 않는 역할이다(부르는 줄은 자기 타입 이름을 묶고, 레지스트리가 주지 않는 타입은 계획의 진단이다). 시뮬레이터는 프로필의 모든 역할의 타입을 받으므로(`hbs_sim.md` 19절의 7) 그 타입 없이 띄우지 않는다. 계획이 검사를 지나지 못했으면 역할을 보지 않는다: 그 계획은 거부되어 시뮬레이터를 띄우지 않고(6.1절의 8) 진단이 까닭을 말한다. `TooManyTypes { count }`(`TYPE_INPUTS_MAX`보다 많으면). `encode_units`가 거절하면 `Units(그 오류)`다: 단위 입력을 빼고 띄우지 않는다. 그 목록은 머리의 `units`와 같은 값이고 같은 철자로 쓰이므로(`hbs_wire.md` 19절), 빼고 띄우면 시뮬레이터가 제품 표로 복호해 머리가 말하는 표와 다른 표를 쓰고, 그 머리도 쓰이지 않는다. 레지스트리가 받은 선언이라 S2-N12의 쓰기가 거절할 값은 없어야 하지만, 거절이 오면 말없이 넘기지 않고 이름 붙은 적재 오류로 멈춘다(종료 2, 실행 폴더 없음, 20.9절의 글) |
| A12 | 다이제스트(`run`만): 읽은 파일을 `hbs_files::collect_run_inputs(RunInputFiles { tests, dut, sim, procedure, listed, registry })`로 모으고(`procedure`는 실행 프로필의 절차 파일 모두의 목록 `&[InputFile]`이다, A6, FX-GEN2) `run_inputs_digest(&모은것.as_inputs())`를 부른다(S3-CX d, files 39절). 목록은 20.8절의 `inputs`와 같은 파일, 같은 차례이고 `registry`는 A3의 내용 다이제스트다. CLI는 빌리는 파일/사슬 목록만 넘기며 별도로 다이제스트 목록을 짓지 않는다 | 없다 |

- **`find_project`에 주는 경로.** `std::path::absolute`의 답이다(Windows에서 `GetFullPathNameW`: 현재 폴더를 붙이고 `.`과 `..`을 글로 푼다). 적재기는 그 밖에 경로를 고치지 않는다. 그 답이 절대 경로가 아니거나 `..` 조각을 지니면(`\\?\`로 시작하는 경로는 `absolute`가 풀지 않는다) `find_project`의 거절(`NotAbsolute`, `ParentSegment`)이 그대로 `Project` 오류다. 경로 글과 기록의 경로는 받은 글 그대로이고, 절대 경로는 프로젝트를 찾을 때만 쓴다.
- **프로젝트는 실행에 하나다.** 테스트 파일들이 서로 다른 프로젝트에 있으면(한쪽만 프로젝트에 있어도) 어느 프로젝트도 고르지 않고 멈춘다: 팩 자리와 고정이 다르면 같은 줄이 다른 타입으로 풀린다(설계 4: 같은 id를 두 쪽이 내면 말없이 이기지 않는다).
- **프로젝트 파일은 실행의 입력이 아니다.** `inputs`와 실행 입력 다이제스트에 줄이 없다(`hbs_files.md` 29.3절의 줄 목록). 그것이 실행에 주는 것(프로젝트 팩 자리의 팩, `[type]` 고정, `[pack]` 고정이 고른 것)은 레지스트리 내용 다이제스트와 머리의 `packs`가 덮는다.
- **레지스트리의 문제는 멈추지 않는다**(`hbs_catalog.md` 23.4절: 문제는 내용이다). 그 문제가 테스트에 닿으면(쓰는 타입이 없다, 충돌로 고르지 않은 팩의 타입) 그 줄의 계획 진단이 말한다. 사용자 자리를 읽지 않았다는 문제(`PlaceNotRead { place: User }`, 사용자 자리가 없는 배치)도 줄 하나로 보인다(정직성 규칙 6). 사용자 자리의 고정하지 않은 팩과 자리 안의 링크도 줄 하나씩이다(계약 변경 S3-CS, 20.9절).
- **TOML 복호기에 주는 이름.** `decode_dut_layer`(A4, A8)에 주는 이름은 그 층의 파일의 이름이다: `hbs_files::profile_name_of(그 파일)`. 벤치 파일의 복호기(`decode_bench`)도 같은 규칙으로 그 파일의 이름을 준다(꾸러미 S2-CG 결정 27절의 7, 20.17절의 4). 다만 **2단계 명령줄은 벤치 파일을 복호하지 않는다**: 시뮬레이션 실행에는 벤치 파일이 필요 없고(설계 14장의 2) `check`, `plan`, `run` 어느 것도 벤치 파일을 읽지 않는다(아래 "읽는 것"). 그래서 2단계에는 이 규칙을 따르는 명령줄 코드가 없고, 벤치 파일의 이름(`<이름>.bench.toml`의 `<이름>`)을 복호기에 주는 것은 벤치 파일을 읽는 3단계의 명령줄이다. 같은 한계의 편집기 쪽(작업공간의 레지스트리 층도 2단계에는 벤치 파일에 그 이름을 주지 않는다)은 G 차선의 계약이 적는다(단계 전체 검토의 e2e-5). 목록의 프로필의 파일은 `hbs_files::profile_beside(실행 프로필의 잎, 이름)`이다(같은 결정의 6, `hbs_files.md` 32절). `hbs check --bench`(FX-PROF)는 벤치 파일을 복호하고 그 파일 이름의 `<이름>`을 준다(20.5.2절).
- **조상이 쓴 경로.** 모델, 절차 파일, 이미지의 상대 경로는 그 값을 쓴 층의 파일 폴더에서 푼다: 풀린 프로필의 값과 범위는 그 파일의 것이고(`hbs_bench.md`의 `inherited`, `source_of`), 조상의 경로를 잎의 폴더에서 풀면 다른 파일을 읽는다.
- **적재가 읽은 바이트.** 타입 파일과 팩 그룹 파일의 바이트는 `load_registry`가 읽은 바이트(조각의 글, 꾸러미 S2-C4가 조각에 실었다)를 쓴다. 다시 읽으면 레지스트리가 복호한 바이트와 시뮬레이터가 받는 바이트가 다를 수 있다.
- **읽는 것.** 테스트 파일, 프로젝트 파일, 팩 자리(제품, 배치가 준 사용자 자리, 프로젝트. 사용자 자리는 계약 변경 S3-CS부터이고 프로젝트가 고정한 팩만 읽는다), 실행 프로필과 목록의 프로필의 사슬, 모델, 절차 파일, import한 파일, 이미지. 그 밖은 읽지 않고, 환경 변수와 설정을 읽지 않으며, `run`의 실행 폴더 밖에 쓰지 않는다. 공통 import 매핑과 사슬 복호는 이때 읽은 바이트만 쓰고 다시 읽지 않는다(S3-CX c). A8도 같은 사슬 복호를 쓴다.

### 20.5 `hbs check`

1. 20.4절의 A0~A10으로 적재한다. 시뮬레이터를 띄우지 않고, 엔진을 돌리지 않고, 파일을 쓰지 않는다.
2. 진단을 `err`에 7.3절의 꼴로 쓴다. 파일의 차례: 테스트 파일마다(받은 차례) 그 파일과 그 닫힘의 파일, 절차 파일, 팩 그룹의 명령 파일의 계획 진단(계획의 파일 번호는 A10의 `files`의 자리다), 실행 프로필의 사슬 파일(잎이 먼저), 목록의 프로필의 사슬 파일, 모델, 그다음 레지스트리의 문제(20.9절). 파일 안에서는 진단 목록의 차례다. 같은 진단을 두 번 쓰지 않는다. 그 뒤에 프로필 `[identify]`에 대한 사전 점검의 거절(`hbs_plan::identity_refusals(계획, 레지스트리, 프로필)`, `hbs_plan.md` 6.2절과 6.4절의 `identify-unbound`)마다 20.9절의 사전 점검 거절 줄 하나(`hbs: [사전 점검] identify-unbound: identify.check[<n>]`)를 그 차례로 쓴다(꾸러미 S2-RF-N 행 r1, 단계 전체 검토의 e2e-1): 신원을 읽는 호출이 있는 계획에서 엔진의 규칙으로 묶이지 않는 조건이 있으면 `hbs run`은 아무것도 띄우기 전에 그 거절로 멈춘다(20.7절의 8). 검사가 그것을 보이지 않으면 돌 수 없는 실행이 깨끗한 검사로 보인다. 계획이 돌 수 없어도(오류 진단이 있어도) 묻는다. 그 밖의 사전 점검(쌍둥이, 이미지, 대상)은 실행의 대상과 이미지 사실이 있어야 하므로 `hbs run`의 것이다. `[identify]`의 거절은 요청의 선택이 적용하는 부분의 줄로 묻는다(`hbs_plan::identity_refusals(계획, 레지스트리, 프로필, 선택)`, FX-ENG3 요청 5, FX-GEN2: 실행의 사전 점검과 같은 범위). 그 뒤에 프로필이 이름 지은 모델에 대한 거절 줄이 온다(FR-VER-4, FX-MRG 요청 2): 모델이 이름 짓는데 프로필에 없는 역할마다 `hbs: [사전 점검] model-role-unknown: <역할> (모델 <경로>에 쓰였으나 DUT 프로필에 없는 역할)`, 그다음 모델이 역할의 쌍둥이에 준 이름 가운데 그 역할 타입의 쌍둥이에 없는 것마다 `hbs: [사전 점검] model-name-unknown: <역할>.<이름> (모델 <경로>에 쓰였으나 그 역할 타입의 쌍둥이에 그 자리의 이름이 없다)`(`hbs_plan::model_refusals`, `model_name_refusals`. 영어는 `named in the model {path}; the DUT profile has no such role`, `named in the model {path}; the twin of the role's type has no such name there`). 모델 줄도 센다(아래 4). `check`만: 그 앞, 진단 다음에 프로젝트의 벤치 파일이 남긴 지운 프로필의 이름마다 경고 한 줄(아래 20.5.1, GEN-X-05). 세지 않는다.
3. 계획의 테스트 가운데 건너뛴 것(`PlanTest::skip`이 `Some`)마다 stdout에 한 줄 `[정적 검사] 건너뜀(<이유>): <제목>`을 쓴다(계획의 차례, 7.2절의 이유 낱말). 그 테스트는 이 프로필로 검사되지 않았다: 건너뛴 테스트가 깨끗한 검사처럼 보이지 않게 한다(`ux.md` 3절). 건너뛴 테스트가 없으면 stdout은 비어 있다.
4. 종료: 2에서 쓴 진단 가운데 심각도 `error`나 `unresolved`가 하나라도 있거나 2의 사전 점검 거절 줄이 하나라도 있으면 `Findings`(1), 없으면 `Clean`(0). 레지스트리 문제의 줄은 세지 않는다(그것이 테스트에 닿으면 계획의 진단이 센다). 다만 프로젝트 파일의 `[pack]`이 고정한 팩을 이름 짓는 문제(그 팩의 파일, 고정, 자리, 타입, 명령, 단위의 문제)는 `check`가 센다(GEN-V-13): 프로젝트 자신의 팩을 깨뜨린 변경이 깨끗한 검사로 읽히지 않는다. 적재 오류는 `CliError`(2).

- 단계 낱말은 `정적 검사`다(계획 3.2절). 판정 낱말을 쓰지 않는다: 검사는 실행이 아니다.
- stdout에 쓰지 못하면 8.5절의 `Output` 줄을 한 번 쓰고 코드는 그대로다(19.7절의 14와 같다).

### 20.5.1 벤치 파일에 남은 지운 프로필의 이름 (FX-GEN2, GEN-X-05의 명령줄 몫)

`hbs check`는 진단 뒤에 프로젝트의 벤치 파일마다 `dut` 표의 키(`[dut.<이름>.wiring]`의 `<이름>`) 가운데 프로젝트에 그 이름의 프로필이 없는 것마다 경고 한 줄을 7.3절의 꼴로 쓴다. 앱의 벤치 파일 문서가 같은 사실을 말하는 진단 그대로다(`hbs_workspace.md` 27.40.1의 6): 종류 `dut-profile-unknown`(계획이 같은 사실에 쓰는 철자), 심각도 경고, 층 `binding`, 범위는 그 키, 데이터 없음, 글은 `` `<이름>` DUT 프로필이 없다(프로젝트에 이 이름의 프로필이 없다). `` / `DUT profile <name>: missing (there is no profile of this name in the project).`, 줄의 경로는 그 벤치 파일의 경로(프로젝트 폴더를 붙인 것)다.

- **프로젝트의 프로필과 벤치 파일.** A2의 프로젝트 폴더 아래의 `*.dut.toml`(`hbs_files::kind_of`가 `DutProfile`)의 `profile_name_of`와 `*.bench.toml`(`Bench`)이다. 훑기는 앱의 훑기가 나열하는 것을 나열한다: 링크에 들어가지 않고, 이름이 `.`로 시작하거나 정확히 `target`, `runs`인 폴더에 들어가지 않는다. 한도는 앱의 것과 같은 코드 상수다(항목 50 000개, 깊이 64).
- **모르면 보지 않는다.** 프로젝트가 없거나, 나열하지 못한 폴더가 있거나, 한도를 넘으면 이 줄은 하나도 없다. 읽지 못하거나 TOML이 아닌 벤치 파일은 보지 않는다. 이름이 아닌 키는 벤치 복호기의 지적뿐이다(`check`는 벤치 파일을 복호하지 않는다, 20.4절의 "읽는 것"을 넓힌다: 이 훑기와 벤치 파일의 TOML 나무).
- 경고라 종료 코드에 세지 않는다(20.5절의 4).
- 시험: `tests/fx_gen/fx_gen2.rs`의 `a_bench_file_that_names_a_removed_profile_is_warned`.
- 같은 경고를 `hbs check --bench`가 그 벤치 파일 하나에 대해 쓴다(20.5.2절의 5).

### 20.5.2 `hbs check --bench` (꾸러미 FX-PROF, 판정 99의 GEN-V-13 둘째)

```
hbs check --bench <파일>
```

```rust
pub struct CheckBenchRequest { pub bench: PathBuf }                             // FX-PROF
pub fn check_bench(request: &CheckBenchRequest, install: &Install, out: &mut dyn Write,
    err: &mut dyn Write) -> Result<CheckCode, CliError>;
```

벤치 파일을 장비 없이 검사한다. 장비, 포트, 드라이버 프로세스를 열지 않는다. 쓰는 것은 두 스트림뿐이다.

**명령줄.** `check` 다음의 첫 인자가 `--bench`일 때의 꼴이다. `--bench`는 3.3절의 값 규칙으로 한 번 받는다(값이 없거나 빈 글이면 `Missing { option: "--bench" }`, 둘째는 `Repeated { option: "--bench" }`). 그 밖의 인자는 모두 `Unknown`이다: 테스트 파일, `--dut`, `--test`, `--tag`도 이 꼴의 인자가 아니다. 테스트 파일 뒤의 `--bench`는 지금처럼 `check`의 선택이 아니고 `Unknown`이다. 경로는 받은 글 그대로다.

**차례.** 처음 실패한 곳에서 멈춘다. 실패는 그 글을 쓰고 종료 2이며 그 전까지 쓴 진단은 남는다.

1. 경로와 설치의 `packs()`가 유니코드인지 본다(A0처럼). 벤치 파일을 `InputClass::Bench`의 한도로 읽고 TOML로 읽는다(8.2절의 `Input`, `Toml`의 글).
2. 파일 이름이 `<이름>.bench.toml`(이름은 비지 않음)이 아니면 `hbs: <경로>: 벤치 파일의 파일 이름은 <이름>.bench.toml이어야 한다` / `hbs: {}: bench file name must be <name>.bench.toml`이고 종료 2다(`CliError::RunOption { option: "--bench", .. }`). `<이름>.bench.toml`은 글자 그대로다. **LB-N 뒤:** 이름은 1의 읽기 전에 보고, 글은 「P2-C · 로컬 벤치 층」의 `NotBenchName` 줄(`hbs: <경로>: 벤치 파일의 이름이 아니다(<이름>.bench.toml)`, `CliError::BenchLayer`)이다. 두 층을 읽은 뒤 stdout과 진단보다 먼저 그 절의 첫 줄을 쓰고, 로컬 층이 있으면 3의 진단과 6의 찾기는 두 층을 합친 벤치로 한다.
3. `hbs_bench::decode_bench(나무, Some(<이름>))`의 진단을 7.3절의 꼴로 쓴다(경로는 받은 글).
4. 프로젝트와 레지스트리: 벤치 파일의 경로로 A2(그 프로젝트 파일)와 A3(제품 자리, 설치의 사용자 자리, 프로젝트 자리, `check`처럼 이 PC의 신뢰 기록)를 한다. 프로젝트 파일의 진단과 레지스트리 문제의 줄(20.9절)을 쓴다. 실패는 8.2절과 20.9절의 글이다.
5. 20.5.1절의 경고를 이 벤치 파일에 쓴다. 프로젝트의 프로필은 20.5.1절의 훑기다. 모르면(프로젝트 없음, 훑기 실패, 한도) 보지 않는다.
6. 복호한 벤치가 있으면, 벤치만의 찾기: 장비마다 그 `driver`를 고른(`selected`) 팩 가운데 정확히 하나가 선언하는지(아니면 `driver-unknown`), 배선마다(`[wiring]`, 그다음 `[dut.<p>.wiring]`마다, 파일 차례) 그 장비가 벤치에 있는지(아니면 `wire-device-unknown`).
7. 검사하는 프로필: `dut` 표가 이름 짓는 프로필마다(그 표의 차례, 이름마다 한 번) 그 이름의 프로젝트 프로필 파일마다(훑기의 차례, 경로 순). 이름은 `profile_name_of`다: `wires_for`가 프로필을 이름으로 고르므로 그 이름의 파일은 모두 이 배선을 받는다. 프로필마다 stdout에 `[정적 검사] DUT 프로필: <이름> (<경로>)` / `[Static check] DUT profile: <name> (<path>)`를 쓰고, A8이 목록 프로필을 읽듯 사슬을 읽는다. 사슬 파일의 진단은 쓰고 센다. 읽지 못하거나 쓸 수 없으면 그 `dut` 키에 `dut-profile-unreadable` 경고다(이유는 A8의 두 언어 이유). 읽었으면 8이다. 검사한 프로필이 없으면(복호하지 못한 벤치도) stdout에 `[정적 검사] 검사한 DUT 프로필 없음` / `[Static check] No DUT profiles checked`이다: 검사하지 않은 배선이 깨끗한 검사로 보이지 않는다.
8. 한 프로필의 배선(`wires_for`: `[wiring]`, 그다음 그 프로필의 표):
   - 프로필의 역할마다(프로필 차례): 배선이 없으면 `role-not-wired` 힌트(그 `dut` 키). 둘 이상이면 뒤의 배선마다 `wire-duplicate`(어느 것도 고르지 않는다). 하나면 아래.
   - 배선 하나: 장비가 벤치에 없거나 그 드라이버를 정확히 한 팩이 선언하지 않으면 6이 이미 말했고 더 보지 않는다. 역할의 타입 이름을 레지스트리가 하나로 주지 않으면(`Missing`, `Ambiguous`) `role-type-unknown` 경고이고 그 배선의 타입을 보지 않는다. 드라이버의 `implements`에 그 타입 id가 없으면 `driver-type-mismatch`. 있으면 역할의 `needs`의 그룹마다 드라이버의 `groups`에 없으면 `group-not-offered`, 그리고 **한계**: 역할이 한계에 묶이고(`feeds`나 `limits`) 드라이버가 선언한 그룹 가운데 그 타입이 `protects = "hardware"`로 선언한 것(`DeviceType::protects`)이 없으면 `software-limit-only` 경고다. 판단 D-26대로 그룹을 이름으로 고르지 않는다. 선언만으로 아는 것이다: 선언이 없으면 벤치 실행에서도 소프트웨어 한계뿐이다(「벤치 호스트의 보호 선언」 절). 선언이 있어도 연 끝점이 그 그룹을 알려야 장비의 보호다(그것은 무장의 관찰이다).
   - 그 프로필의 표(`[dut.<p>.wiring]`)의 배선 가운데 그 프로필에 없는 역할의 것마다 `role-unknown` 경고(쓰이지 않는 배선). `[wiring]`의 배선은 모든 프로필이 함께 쓰므로 한 프로필에 없는 역할의 것은 찾기가 아니다.
9. 종료: 쓴 진단 가운데 심각도 `error`나 `unresolved`가 있거나, 프로젝트 파일이 고정한 팩의 레지스트리 문제가 있으면(20.5절의 4) `Findings`(1), 아니면 `Clean`(0). 적재 오류는 2다.

**보지 않는 것.** 끝점, 채널, 정격과 그 교집합(`resolve_wiring`, `intersect`)은 연 장비가 알리는 것이라 벤치 실행의 사전 점검과 무장의 몫이다. 이 PC의 팩 허용(`driver-not-enabled`)도 실행의 사전 점검이다: 검사는 파일을 본다. 장비의 `settings`와 역할의 `target`을 드라이버 스키마에 대는 검사, 주소의 꼴(`TransportAddress::read`)도 이 꼴이 하지 않는다.

**진단.** 모두 그 벤치 파일의 경로, 층 `binding`, 데이터 없음이다. 범위는 장비의 `driver` 값, 배선의 값, 또는 `dut` 표의 키다. 종류의 철자는 같은 사실에 계획이나 사전 점검이 쓰는 것이 있으면 그것이다(`role-not-wired`, `driver-type-mismatch`, `group-not-offered`, `role-unknown`, `dut-profile-unreadable`). 나머지 다섯(`driver-unknown`, `wire-device-unknown`, `wire-duplicate`, `role-type-unknown`, 그리고 ux 3의 고정 문구에서 온 `software-limit-only`)은 이 꾸러미가 정했다.

| 종류 | 심각도 | 한국어 | English |
|---|---|---|---|
| `driver-unknown`(없음) | error | ``장비 `<장비>`의 드라이버 `<드라이버>`: 고른 팩 가운데 그 드라이버를 선언한 것이 없다.`` | `Device <device>: driver <driver>: no selected pack declares it.` |
| `driver-unknown`(둘 이상) | error | ``장비 `<장비>`의 드라이버 `<드라이버>`: 여러 팩이 함께 선언했다(<팩들>). 어느 쪽도 쓰지 않는다.`` | `Device <device>: driver <driver>: declared by multiple packs (<packs>). No declaration selected.` |
| `wire-device-unknown` | error | ``배선 `<대상>`의 `<장비>` 장비가 이 벤치 파일에 없다.`` | `Wire <target>: device <device> is not in this bench file.` |
| `wire-duplicate` | error | ``DUT 프로필 `<프로필>`의 `<역할>` 역할이 두 번 이상 배선되었다: <대상들>. 어느 쪽도 쓰지 않는다.`` | `DUT profile <profile>: role <role> is wired more than once: <targets>. No wire selected.` |
| `role-not-wired` | hint | ``DUT 프로필 `<프로필>`의 역할 `<역할>`에 배선이 없다. 그 역할을 쓰는 테스트는 이 벤치에서 사전 점검이 거부한다.`` | `DUT profile <profile>: role <role> has no wire. Preflight refuses a test that uses it on this bench.` |
| `role-type-unknown` | warning | ``DUT 프로필 `<프로필>`의 역할 `<역할>`: 레지스트리가 `<타입>` 타입을 하나로 주지 않아 그 배선의 타입을 보지 않았다.`` | `DUT profile <profile>: role <role>: the registry gives no single type <type>, so the type of its wire was not checked.` |
| `driver-type-mismatch` | error | ``DUT 프로필 `<프로필>`의 역할 `<역할>`(타입 <id>): 장비 `<장비>`의 `<드라이버>` 드라이버가 이 타입을 구현하지 않는다(구현: <id들 또는 ->).`` | `DUT profile <profile>: role <role> (type <id>): driver <driver> of device <device> does not implement it (implements: <ids or ->).` |
| `group-not-offered` | error | ``DUT 프로필 `<프로필>`의 `<역할>` 역할이 쓰는 그룹 `<그룹>`: 장비 `<장비>`의 `<드라이버>` 드라이버가 선언하지 않는다.`` | `DUT profile <profile>: role <role> needs group <group>; driver <driver> of device <device> does not declare it.` |
| `software-limit-only` | warning | ``DUT 프로필 `<프로필>`의 역할 `<역할>`: 소프트웨어 한계뿐. 장비 `<장비>`의 `<드라이버>` 드라이버가 선언한 그룹 가운데 <id> 타입이 하드웨어 보호(protects = "hardware")로 선언한 것이 없다.`` | `DUT profile <profile>: role <role>: Software limit only. Driver <driver> of device <device> declares no group that type <id> declares as hardware protection (protects = "hardware").` |
| `role-unknown` | warning | ``DUT 프로필 `<프로필>`에 `<역할>` 역할이 없다. 이 배선은 쓰이지 않는다.`` | `DUT profile <profile> has no role <role>. This wire is not used.` |
| `dut-profile-unreadable` | warning | ``DUT 프로필 `<프로필>` 파일(<경로>)을 읽지 못했다: <이유>. 이 프로필의 배선을 보지 않았다.`` | `DUT profile <profile> (<path>): could not read it: <reason>. Its wiring was not checked.` |

`<대상>`은 배선의 글(`<장비>[.<조각>]…`), 목록은 `, `로 잇는다. 「소프트웨어 한계뿐」(`Software limit only`)은 ux 3의 고정 문구이고 다른 글은 상태 낱말이 아니다.

- 시험: `tests/fx_prof/bench.rs`. 회귀 fixture `fixtures/s8/multi_profile`의 사본에 이 꾸러미가 손으로 쓴 벤치 파일 `tests/fx_prof/desk.bench.toml`(그 fixture에는 벤치 파일이 없다)을 두고 그 진단과 종료 0, nova_b를 지운 사본에서 20.5.1절의 경고와 종료 0(`the_fixture_bench_and_a_copy_without_a_board`), 배선의 잘못마다 그 찾기와 종료 1(`wrong.bench.toml`, `each_fault_of_the_wiring_is_its_finding`), 손 팩 `fixtures/s7/d26`의 그룹 `guard`와 `protection`으로 한계의 경고(`guarded.bench.toml`, `a_limit_without_a_protection_the_driver_declares_is_the_software_s_alone`), 적재 오류의 종료 2와 프로젝트 밖의 벤치(`a_load_error_is_2_and_no_project_checks_no_profile`).

### 20.5.3 프로필 여럿의 검사 (꾸러미 FX-PROF, 판정 99의 판단 D-28)

```rust
pub fn check_profiles(request: &EachProfile<CheckRequest>, install: &Install, out: &mut dyn Write,
    err: &mut dyn Write) -> Result<CheckCode, CliError>;                       // FX-PROF
```

`hbs check`에 `--dut`가 둘 이상이면(20.3.1절) 프로필마다 차례로(받은 차례) 20.5절의 검사를 따로 한다.

1. 프로필마다 먼저 stderr에 `hbs: DUT 프로필 <n>/<전체>: <경로>` / `hbs: DUT profile <n>/<total>: <path>`(경로는 받은 글)를 쓴다. 그 뒤 그 프로필의 진단과 거절 줄은 그 프로필 하나의 검사의 것 그대로다.
2. 그 프로필의 stdout은 적재가 끝나면 `[정적 검사] DUT 프로필: <이름>` / `[Static check] DUT profile: <name>`(이름은 풀린 프로필의 것)로 시작하고, 그 뒤는 20.5절의 3 그대로다(건너뛴 테스트의 줄, 테스트 없음의 줄). 프로필 하나의 `check`에는 이 줄이 없다(지금 그대로).
3. 테스트가 적용되지 않는 프로필(`duts` 밖, `needs`)은 지금 프로필 하나일 때와 같다: 그 테스트는 `건너뜀(<이유>)`의 줄이고 찾기가 아니다(판단 D-20).
4. 마지막 프로필 뒤에 stdout에 프로필마다 요약 행 하나, 받은 차례로:
   - 검사가 끝났으면 `[정적 검사] 요약 <이름>: 종료 <코드>, 테스트 <n>[, 건너뜀(<이유>) <k>]…` / `[Static check] Summary <name>: exit <code>, tests <n>[, Skipped (<reason>) <k>]…`. `<n>`은 계획의 테스트 수(선택이 뺀 테스트는 계획에 없다), 이유마다의 수는 건너뛴 줄의 이유 낱말(7.2절)로 처음 나온 차례다. 적용되지 않는 프로필의 행은 그 이유를 보인다(지시의 목표 2).
   - 적재가 멈췄으면 `요약 <이름>: 종료 2` / `Summary <name>: exit 2`. 그 오류의 글은 1의 줄 뒤에 있다.
   - `<이름>`은 그 `--dut` 파일 이름이 주는 이름(`profile_name_of`)이고, 주지 않으면 받은 경로 글이다.
5. 종료: 적재가 멈춘 프로필이 있으면 처음의 그 오류(종료 2)다. 모든 프로필을 검사하고 요약 행을 쓴 뒤다. 없으면 어느 프로필이든 `Findings`면 1, 아니면 0. 2, 1, 0의 차례로 가장 나쁜 것이다(20.7.1절의 차례와 같다).
6. 요약 행을 쓰지 못하면 8.5절의 `Output` 줄을 한 번 쓰고 코드는 그대로다.

- 시험: `tests/fx_prof/check.rs`(적용되지 않는 프로필이 섞인 `orion_io.hbt`, 한 프로필만 찾기가 있는 `limits_static.hbt`, 없는 프로필 파일).

### 20.6 `hbs plan`

1. 20.4절의 A0~A10으로 적재한다(테스트 파일 하나, `build`).
2. `hbs_plan::render(&계획)`을 stdout에 바이트 그대로 쓴다(`hbs-plan 1`, `hbs_plan.md` 5절). 오류 진단이 있어도 쓴다: 계획은 언제나 지어지고 그 글이 무엇을 계획했는지 말한다.
3. 진단과 `[identify]`의 사전 점검 거절 줄은 20.5절의 2대로 `err`에 쓴다.
4. 종료는 20.5절의 4다: 프로젝트가 고정한 팩의 문제도 센다(FX-DOC1 요청 6f. FX-GEN2 전의 코드는 `plan`에서 세지 않아 고정 팩만 깨진 경우 `check` 1, `plan` 0이었다. 시험: `tests/fx_gen/fx_gen2.rs`의 `plan_counts_the_problems_of_a_pinned_pack`).

- 계획 글에는 원천 위치와 메시지가 없다(`hbs_plan.md` 5절). 그래서 같은 계획은 경로와 상관없이 같은 바이트이고, 기준 `fixtures/s2/plans/<id>.plan`과 견줄 수 있다(CHK-5: "창 없이 같은 진단과 계획").

### 20.7 `hbs run`의 넓힘 (S2-N16b)

6.1절의 차례가 이렇게 바뀐다. 적지 않은 걸음은 1단계 그대로다. S2-N16b 행 r1이 구현했다(`src/run.rs`, `src/run_inputs.rs`, `src/session.rs`, 20.19절). 중단 길이 걸린 교환과 살아 있는 구독이 있는 채로 시작할 때의 받기(21.3절)는 행 r2가 구현했다(21.9절).

| # | 바뀌는 것 |
|---|---|
| 0~6 | 20.4절의 A0~A12. 계획은 `build_run`. 진단은 20.5절의 2의 차례 |
| 7 | 입력의 저장은 20.8절의 `inputs` 차례다. 같은 바이트는 입력 저장소에 한 번 저장된다(`store_input`). 이미지는 저장하지 않는다 |
| 8 | 계획이 거부되면 1단계와 같다. 계획이 돌 수 있으면 `preflight(&돌 수 있는 계획, &PreflightInput { target: Simulated { model }, registry, dut: &프로필, images: &사실들, selection: &request.selection })`. FX-SIMCMD부터 대상은 `SimulatedCommands { model, admitted }`이고, `admitted`는 호스트가 허락한 `host_only` 코드 명령이다(「시뮬레이션 실행의 `host_only` 코드 명령」 절). 거절(`refusals`)이 하나라도 있으면 실행하지 않는다: 종료 2(OD-8). 기록에는 머리, `refused`(`stage` `preflight`, `diagnostics` `[]`, `refusals`: 거절마다 `PreflightRefusal { kind: kind.as_str(), subject, place }`, `place`는 `source`가 있으면 그 파일의 다이제스트와 범위 시작의 위치와 범위, 없으면 없음), 꼬리다(`hbs_record.md` 18.1절, `hbs_plan.md` 6.3절, 행 j0). `err`에는 거절마다 20.9절의 사전 점검 거절 줄 하나를 쓴다(20.16절의 8은 결정 40절의 3이 답했고 그 꼴은 결정 51절의 C5가 고쳤다). 주석(`notes`, `DutModelMissing` 같은 것)은 거절이 아니다 |
| 9 | 계획에 테스트가 없으면 1단계 그대로다. 고른 테스트가 없거나 고른 것이 모두 건너뛰면(`Preflight::selected`에 건너뛰지 않은 테스트가 없다) 거부가 아니다: 실행은 건너뛴 범위를 쓰고 종료 3이다(계획 2절의 19, `hbs_engine.md` 16.9절의 S4). 고른 테스트가 하나도 없으면(`Preflight::selected`가 빔: 테스트가 있는 계획에서는 선택이 아무것도 고르지 않았을 때뿐이다) 시뮬레이터를 띄우기 전에 8.5절의 선택 줄 하나를 쓴다(꾸러미 S2-RF-N 행 r2, 단계 전체 검토의 계약의 문제 4). 고른 것이 모두 건너뛴 테스트면 그 줄이 없다: 건너뛴 테스트마다 결과 줄(`건너뜀(<이유>)`)이 있다. 고른 목록은 `runnable.with_selected(preflight.selected)`로 엔진에 간다(행 j0, `hbs_plan.md` 6.1절). 그 `Err`는 호스트의 결함이다(사전 점검은 그 계획의 차례의 목록을 준다): 8.4절의 엔진 오류처럼 종료 4로 멈춘다 |
| 10 | 시뮬레이터의 인자는 20.8절이다 |
| 11 | `initialize` 뒤에 여는 역할은 `hbs_engine::roles_to_open(&돌 수 있는 계획, &레지스트리, &프로필)`의 역할, 그 차례다(행 j0, `hbs_engine.md` 16.9절): 실행이 돌지 않는 부분만 쓰는 역할(선택이 뺀 테스트만 쓰는 역할, 고른 테스트가 없는 파일의 범위만 쓰는 역할)은 열지 않고, 도는 부분에 신원을 읽는 호출(`destructive` 동작, 또는 `destructive`인 안전 동작으로 놓는 보유를 잡는 쌍의 동작: `hbs_plan::needs_identity`, 꾸러미 S2-RF-N 행 r1)이 있으면 프로필 `[identify]`의 조건이 읽는 역할은 연다(꾸러미 S2-N14 수정 회차, 꾸러미 S2-C 결정 47절의 C4: 그래서 레지스트리와 프로필을 받는다). 레지스트리와 프로필은 `Engine::new`에 주는 그것이다. 그 `Err`는 `Engine::new`의 답과 같은 엔진 오류이고 8.4절대로 종료 4로 멈추며, 아무 역할도 열지 않는다. `Started::opened`는 그 역할들이다 |
| 12 | `Engine::new`에 주는 계획은 `with_images(A9의 사실들)`이다(가드의 영역 검사, `hbs_engine.md` 16.11절). `Started::opened`의 `ratings`와 `groups`는 11.3절이다 |
| 6.1절의 안전화 | 연 역할마다의 `device.safe`의 차례가 저장한 안전 계획의 차례다: 프로필의 `safe_order`가 이름 짓는 연 역할을 선언한 차례로 먼저, 그다음 나머지 연 역할을 연 차례로(`hbs_engine.md` 16.12절의 "저장하는 안전 계획"). `device.close`는 연 차례다. 중단 길이 걸린 교환과 살아 있는 구독이 있는 채로 시작하면, 그 교환의 답을 기다리는 동안과 안전화의 교환 동안 받은 `device.event`에 credit을 돌려준다(21.3절의 "중단 길") |

- **테스트 파일 여럿**(OD-66 (a)). 계획 하나, 엔진 하나, 열기 한 번, 저장하는 안전 계획 한 번, 끝 안전화 한 번이다(`hbs_engine.md` 16.9절). 역할의 합은 계획이 짓고 어긋남은 계획 오류다.
- **선택이 뺀 테스트**는 기록에 줄이 없다. 머리의 `selection`이 선택을 쓴 그대로 싣는다(20.8절). 결과 줄(7.1절)도 기록의 fold이므로 그 테스트의 줄이 없다.
- **중단 길의 차례**(결정 5절의 safety-4). 호스트는 켠 차례를 모른다. 그래서 엔진이 저장할 때 아는 것(선언한 `safe_order`, 연 차례)으로 정한다: 그 차례는 쌍둥이와 어댑터가 실행할 안전 계획의 차례이고, 엔진의 끝 안전화가 켠 차례로 정하는 것과 다를 수 있다(`safe_order`가 없을 때). 1단계의 입력(`safe_order` 없음)에서는 연 차례 그대로라 1단계의 시험과 대화록이 그대로다(W-1). S2-N16b가 그 차례를 둘로 본다: `safing_order`의 단위 시험(`session::aborted::the_safing_of_an_aborted_run_follows_the_stored_safe_plan`, 차례를 손으로 준다)과, 수정 회차부터 `run`으로 중단한 실행의 재생 상대의 일지(`tests/streams/safe_order`, 결정 51절의 F2): `ecu_a`가 선언한 `safe_order = ["ign", "main"]`과 그것을 `["uart", "main"]`으로 바꾼 프로필로, 둘 다 연 차례(`main`, `ign`, `uart`)와 다르다(21.11절).

### 20.7.1 프로필 여럿의 실행 (꾸러미 FX-PROF, 판정 99의 판단 D-28)

```rust
pub fn run_profiles(request: &EachProfile<RunRequest>, install: &Install, limits: &HostLimits,
    tool_version: &str, out: &mut dyn Write, err: &mut dyn Write) -> Result<ExitCode, CliError>;
```

`hbs run … --simulated`에 `--dut`가 둘 이상이면(20.3.1절) 프로필마다 차례로(받은 차례) 실행을 따로 한다. 프로필 하나의 실행은 그 `--dut` 하나로 돈 `hbs run`과 같다(`run_console`: 그 실행 동안의 콘솔·절전 알림, 22.5절). 엔진, 기록, 기록 형식, 내보내기는 프로필 하나의 것 그대로이고, 한 기록에 두 프로필이 들지 않는다.

1. **기록 폴더.** 프로필 `<이름>`(그 `--dut` 파일 이름 `<이름>.dut.toml`, `profile_name_of`)의 실행은 `--out`이 `<out>\<이름>`인 실행이다. 그래서 실행 폴더는 `<out>\<이름>\<started_utc>-<run>`(6.1절 7번), 입력 저장소는 `<out>\<이름>\inputs`이다. CI가 프로필의 기록을 이름으로 찾는다. 같은 프로필 파일을 두 번 받으면 두 번 돌고 같은 `<out>\<이름>` 안에 실행 폴더 둘이다(실행 id가 다르다, 6.1절). 파일 이름이 이름을 주지 않는 프로필은 `<out>`을 바꾸지 않고 돌고, A4가 8.2절의 글로 멈춘다(그 앞의 A0~A3는 프로필과 상관없고 폴더를 만들지 않는다): 폴더가 없다.
2. **차례와 줄.** 프로필마다 먼저 stderr에 `hbs: DUT 프로필 <n>/<전체>: <경로>` / `hbs: DUT profile <n>/<total>: <path>`(경로는 받은 글). 그 뒤 그 실행의 stderr와 stdout은 프로필 하나의 것 그대로다: stdout의 결과 줄은 7.1절의 0행(`[<단계>] DUT 프로필: <이름>`)으로 시작하고 `기록: <실행 폴더>`로 끝난다.
3. **적용되지 않는 프로필**(`duts` 밖, `needs`, 선택)은 지금 프로필 하나일 때와 같다: 테스트마다 `건너뜀(<이유>)`의 결과 줄과 기록, 그 실행의 종료 3(지시의 목표 2, 판단 D-20).
4. **요약 행.** 마지막 프로필 뒤에 stdout에 프로필마다 한 줄, 받은 차례로:

   | 그 프로필 | 한국어 | English |
   |---|---|---|
   | 기록이 접혔다 | `[<단계>] 요약 <이름>: 종료 <코드>, 테스트 <n>[, <판정 낱말> <k>]…, 기록: <실행 폴더>` | `[<stage>] Summary <name>: exit <code>, tests <n>[, <verdict> <k>]…, Record: <run folder>` |
   | 실행 폴더는 있고 그 기록이 접히지 않는다 | `요약 <이름>: 종료 <코드>, 기록: <실행 폴더>` | `Summary <name>: exit <code>, Record: <run folder>` |
   | 실행 폴더가 없다(적재 오류, 폴더를 만들지 못함) | `요약 <이름>: 종료 <코드>, 기록 없음` | `Summary <name>: exit <code>, No record` |
   | 앞 프로필의 실행에서 콘솔·절전 신호를 받아 돌지 않았다(7) | `[<단계>] 요약 <이름>: 미평가(<끝>)` | `[<stage>] Summary <name>: Not evaluated (<end>)` |

   - `<코드>`는 그 실행의 종료 코드(접은 기록의 코드, 또는 멈춘 오류의 `exit_code`)다. `<실행 폴더>`는 그 실행이 만든 폴더(6.1절 7번, 절대 경로)이고, 기록을 다시 읽어 접는다(결과는 기록의 투영이다).
   - `<n>`은 기록이 말하는 테스트의 수: 들어간 테스트마다(`RunResult::tests`)와 실행의 끝이 남긴 선택 테스트마다(`not_run`). `<판정 낱말> <k>`는 판정 낱말마다 그 수다. 낱말은 결과 줄의 것 그대로 이유를 포함한다(7.2절: `건너뜀(해당 없음)`, `중단(정지)`, 남긴 테스트는 `미평가(<끝>)`). 차례는 ux 3 판정 축의 차례(통과, 실패, 판정 불가, 미평가, 오류, 건너뜀, 중단, 판정 없음)이고, 한 판정의 이유끼리는 처음 나온 차례다. 수가 0인 낱말은 없다. 거부된 실행은 `테스트 0`이다. 그래서 적용되지 않는 프로필의 행은 그 이유를 보인다(`건너뜀(해당 없음) 4`).
   - 판정 낱말은 언제나 단계 라벨(`<단계>`, 그 기록의 원천, 7.1절)과 함께다. 판정 낱말이 없는 행은 단계 라벨이 없다. 「요약」, 「종료」, 「테스트」, 「기록 없음」은 화면 라벨이다.
   - `<이름>`은 1의 이름, 이름을 주지 않는 파일이면 받은 경로 글이다.
5. **종료 코드**는 프로필 가운데 가장 나쁜 것이고, 나쁜 차례는 **4, 2, 1, 0, 3**이다. 3은 모든 프로필이 3일 때만이다: 기록의 규칙(`hbs_record.md` 7절)이 테스트마다 "돈 테스트가 없을 때만 3"인 것을 프로필 위로 올린 것이다. 그래서 적용되지 않는 프로필(3)이 돈 프로필의 0을 가리지 않는다(GEN-R-8: CI가 3을 따로 거르지 않는다). 돌지 않은 프로필(7)은 코드가 없고 세지 않는다(그 신호를 받은 실행이 2다).
6. **요약 행을 쓰지 못하면** 8.5절의 `Output` 줄을 쓰고 `Err(Output { detail, code })`이다. `code`는 5의 코드다.
7. **콘솔·절전 신호.** 한 프로필의 실행이 콘솔이나 절전 신호(Ctrl+C, Ctrl+Break, 창 닫기, 로그오프, 종료, 절전)를 받으면 그 실행은 프로필 하나일 때처럼 끝나고(22.5절), 뒤의 프로필은 돌지 않는다. 그 행은 그 신호가 낸 끝의 낱말(7.6절)이다: Ctrl+C와 Ctrl+Break는 `정지`, 창 닫기·로그오프·종료는 `안전 상태로`, 절전은 `절전`. 사람이 멈춘 명령이 다음 프로필로 넘어가지 않는다. 실행과 실행 사이(한 실행의 알림을 치운 뒤 다음 실행이 설치하기 전)의 Ctrl+C는 운영 체제의 기본 처리이고, 그때는 장비도 시뮬레이터도 없다.
8. **벤치 실행에는 없다**(20.3.1절): 프로필을 바꾸는 것은 사람이 보드를 바꿔 끼우는 일이다.

- 시험: `src/profiles.rs`의 단위 시험(프로필마다의 요청과 폴더, 신호 뒤에 돌지 않음, 4·2·1·0·3의 차례, 행의 글), `tests/fx_prof/mod.rs`(실제 `hbs.exe`와 시뮬레이터, 회귀 fixture: `all_boards.hbt`를 nova_a, nova_b, orion으로 돌린 폴더·결과 줄·요약 행·종료 0과 각 기록이 프로필 하나로 돈 기록과 같음(머리를 가림), 적용되지 않는 프로필과 없는 프로필 파일이 섞인 `orion_io.hbt`(종료 2, 그 프로필 없이 0, 적용되지 않는 프로필뿐이면 3), 프로필마다 다른 `nova_can.hbt`의 낱말 수와 종료 1).

### 20.8 기록 머리와 시뮬레이터의 인자 (S2-N16b)

S3-CX d의 A12는 공통 `collect_run_inputs`로 아래 차례대로 다이제스트를 모은다. A12에서 경로나 바이트를 다시 읽지 않는다. 입력 종류가 다르거나 여러 테스트의 닫힘에 같은 파일이 들어도 각각 남긴다.

판정 60절의 공통 import 기준은 `fixtures/s3/digests/run-import.txt`의 `hbs-digests 2`다. 실제 `hbs run`은 테스트 파일의 `import 'commands.hbt'`를 해석해 같은 폴더의 파일을 읽는다. 시험은 기록 머리의 입력 다이제스트와 구성 줄 다섯 개를 기준과 대조하고, 기록된 import 경로와 저장한 원문 바이트도 확인한다. 손 기준은 명시한 UTF-8·LF 원문을 제품 코드 밖에서 SHA-256으로 해시하고, `test`, `dut`, `sim`, `import`, `registry` 순서의 구성 줄에 각각 마지막 LF를 붙여 다시 SHA-256으로 해시해 얻었다. 기존 열일곱 run 기준은 판 1이다.

6.3절의 표가 이렇게 넓어진다. 적지 않은 멤버는 1단계 그대로다.

| 멤버 | 값 |
|---|---|
| `dut` | 실행 프로필의 이름과 잎 파일의 다이제스트 |
| `registry` | 레지스트리 내용 다이제스트(A3, `hbs_files.md` 29.2절). 1단계의 타입 집합 다이제스트는 머리에 없고 `initialize`의 `manifest_sha256`이다(아래) |
| `input_digest` | A12의 실행 입력 다이제스트 |
| `inputs` | 아래 표의 차례 |
| `packs` | `Registry::packs()`에서 고른(`selected`) 팩마다 `PackItem::Pack(PackRef { id, version, digest, state: state.as_str() })`, 그 차례(id, 판). 그다음 레지스트리 문제 `PlaceNotRead { place }`마다 `PackItem::NotRead { place }`, 문제의 차례. 2단계 실행에는 사용자 자리의 항목이 언제나 하나 있었다(OD-62 (a)). 계약 변경 S3-CS 뒤로 `hbs.exe`는 사용자 자리를 주므로 그 항목이 없다: 사용자 자리의 고정하지 않은 팩, 링크, 비거나 없는 사용자 자리는 항목이 아니다(Step 0 2.6절: 머리 `packs`는 고른 팩과 `NotRead`뿐이다). 고르지 않은 팩(충돌, 맞지 않는 고정, 코드)은 들지 않는다: 쓰이지 않았고, 레지스트리 문제의 줄이 말한다 |
| `units` | `registry.pack_units()`의 선언마다 `PackUnit { pack, unit }`, 그 차례(행 j0, `hbs_catalog.md` 23.13절). 고른 팩이 선언한 단위 선언 전부이고, 레지스트리가 받지 않은 선언도 든다(머리의 `unit_table`이 같은 문제를 다시 낸다, `hbs_record.md` 4.5절) |
| `selection` | `RunSelection { tests: selection.tests, tags: selection.tags }`, 쓴 그대로. 둘 다 비면 없다 |
| `images` | A9의 사실 가운데 `Present`인 것마다 `ImageRef { name, input: digest }`, 프로필의 `[image]` 차례. `Missing`과 `Unreadable`은 해시가 없어 들지 않는다(사전 점검의 거절이 말한다) |

`hbs_catalog::PackPlace`는 같은 철자의 `hbs_record::PackPlace`로 갈래마다 옮긴다(`product`, `user`, `project`. 두 크레이트는 서로 모른다, 결정 23절의 13).

`inputs`의 차례와 경로:

| 종류 | 몇 번 | 경로의 글 |
|---|---|---|
| `test` | 테스트 파일마다, 받은 차례 | 받은 글 |
| `dut` | 실행 프로필의 사슬 파일마다, 잎이 먼저 | 잎은 받은 글, 조상은 `read_profile_chain`이 읽은 경로 |
| `sim` | 모델이 있으면 한 번 | `resolve_sibling`의 결과 |
| `import` | 테스트 파일마다(받은 차례) 그 닫힘이 들여온 파일마다(뿌리 밖), 닫힘의 차례 | `read_import`가 읽은 경로 |
| `procedure` | 실행 프로필의 사슬에서 `procedures`를 쓴 층마다, 가까운 층부터, 그 절차 파일 하나, 각각 뒤에 그 import의 닫힘의 파일들(닫힘의 차례). 기록 판 3(판단 D-22의 기록 몫, FX-GEN2. 판 1·2의 머리는 가장 가까운 층의 것 하나만 적었고 다른 절차 파일의 줄을 돌리는 실행은 멈췄다) | 절차 파일은 `resolve_sibling`의 결과, 닫힘의 파일은 `read_import`가 읽은 경로 |
| `listed_dut` | 읽은 목록의 프로필마다(A8의 차례) `read_profile_chain`이 읽은 사슬 파일마다, 잎이 먼저. 그다음 그 프로필의 절차 파일과 그 import의 닫힘(판단 D-19: 계획이 그 파일로 목록 프로필을 검사했다) | 읽은 경로 |
| `type` | 시뮬레이터에 준 타입 파일마다, A11의 차례 | `<팩 자리>\<팩 폴더>\<TypeFilePart::file의 /를 \로>` |

- **같은 파일이 두 목록에 들 때**(결정 23절의 6). 목록마다 온전하다: 한 파일이 실행 프로필의 사슬과 목록의 프로필의 사슬에 함께 들거나, 목록의 두 사슬이나 두 닫힘에 들면, 든 자리마다 항목 하나와 실행 입력 다이제스트의 줄 하나다. 예: `--dut ecu_a.dut.toml`, 테스트 파일에 `duts ecu_a ecu_b`, `ecu_b`가 `ecu_a`를 넓히면 프로필의 줄은 `dut <ecu_a>`, `listed_dut <ecu_b>`, `listed_dut <ecu_a>`다(`<ecu_a>`는 그 파일의 다이제스트). 이유: 목록 하나가 그 부분이 읽은 것을 온전히 말하므로, 다른 목록을 보지 않고 사슬과 닫힘을 다시 지을 수 있고, 어느 자리를 빼는 규칙(어느 쪽이 이기는지)이 없다. 입력 저장소에는 그 바이트가 한 번 있다. 목록의 프로필에서 실행 프로필의 이름은 뺀다(A8: OD-69가 말하는 프로필은 "`--dut`가 주지 않은" 것이다).
- 이미지 파일과 벤치 파일은 입력 저장소에 저장하지 않고 `inputs`와 실행 입력 다이제스트에 없다(계획 3.5절, `hbs_files.md` 29.3절). 이미지는 `images`가 이름과 다이제스트로 이름 짓는다.
- 실행 입력 다이제스트의 줄(`hbs_files.md` 29.3절)은 이 표에서 `type`을 뺀 것과 같은 파일, 같은 차례이고 마지막에 `registry`다. 타입 파일은 레지스트리 내용 다이제스트(팩 다이제스트가 덮는다)가 덮는다.

시뮬레이터의 인자(`hbs_sim.md` 18.1절): A11의 타입마다 `--input type <다이제스트> <저장 경로>`, 머리의 `units`가 비지 않았으면 `--input units <다이제스트> <저장 경로>`(그 목록의 `encode_units` 글, 행 j0), 실행 프로필의 사슬 파일마다(잎이 먼저) `--input dut`, 모델이 있으면 `--input sim`. 단위 입력의 글은 `store_input`으로 입력 저장소에 두지만 머리의 `inputs`와 실행 입력 다이제스트에는 들지 않는다: 실행이 읽은 파일이 아니라 레지스트리에서 지은 글이고, 머리의 `units`와 `registry`가 그것을 덮는다. 경로는 `store_input`이 돌려준 입력 저장소의 경로다(6.4절). `initialize`가 견주는 다이제스트는 그 타입 파일들의 타입 집합 다이제스트(`registry_digest`, 타입마다 id와 파일 다이제스트, A11의 차례)다: 두 쪽이 복호하는 모든 것을 덮는다(`hbs_sim.md` 18.1절의 악수).

### 20.9 메시지

8절의 규칙(`hbs: `로 시작, 줄 끝 LF, 아래 글이 바이트로 계약, `<경로>`는 `Path::display`의 글)을 따른다. 시스템과 해석기의 글(`<detail>`)은 계약이 아니다. 사용법 오류의 두 행은 8.1절에도 있다.

**사용법 오류(종료 2)**

| 오류 | 메시지 | English |
|---|---|---|
| `Repeated { option: "<test.hbt>" }`(`plan`의 둘째 테스트 파일) | `hbs: 테스트 파일이 둘이다. plan은 테스트 파일 하나를 받는다` | `hbs: two test files supplied. plan accepts one test file` |
| `NotAName { option, argument }` | `hbs: <option>의 값이 이름이 아니다: <인자>` | `hbs: {option} requires a name: {}` |
| `Missing { option: "<command>" }`(S2-N16a부터) | `hbs: 명령이 없다. 이 단계의 명령은 run, fmt, check, plan, export, engine, pack, probe, safe이다` | `hbs: missing command. Available commands: run, fmt, check, plan, export, engine, pack, probe, safe` |

**적재 오류(종료 2, 실행 폴더 없음)**

| 오류 | 메시지 | English |
|---|---|---|
| `TestCount { count: 0 }`(S2-N16b부터. 그 전의 글은 8.2절) | `hbs: 테스트 파일이 없다` | `hbs: no test files` |
| `AbsolutePath { path, detail }` | `hbs: <path>: 절대 경로로 만들지 못했다: 운영체제 원문: <detail>` | `hbs: {}: could not form an absolute path: OS raw text: {detail}` |
| `Project { path, error: NotAbsolute }` | `hbs: <path>: 프로젝트를 찾지 않았다: 절대 경로가 아님` | `hbs: {}: project search requires an absolute path` |
| `Project { path, error: ParentSegment }` | `hbs: <path>: 프로젝트를 찾지 않았다: ..가 든 경로` | `hbs: {}: project search refused: path contains ..` |
| `Project { error: Read { path, detail }, .. }` | `hbs: <path>: 프로젝트 파일인지 보지 못했다: 운영체제 원문: <detail>`(`path`는 `find_project`가 본 경로) | `hbs: {}: could not inspect project file: OS raw text: {detail}` |
| `ProjectsDiffer { first, other }` | `hbs: <other>: 테스트 파일의 프로젝트가 첫 테스트 파일 <first>의 것과 다르다` | `hbs: {}: project differs from that of the first test file {}` |
| `Chain(Input(e))` | 8.2절의 `Input` 행 | §8.2 Input |
| `Chain(Toml { path, error })` | 8.2절의 `Toml` 행. `Syntax`의 발췌 줄은 그 오류가 실은 발췌로 쓴다(아래 발췌 줄) | §8.2 invalid TOML |
| `Chain(NotText { path, valid_up_to, excerpt })` | 발췌가 있으면 두 줄: `hbs: <path>:<줄>:<칸>: UTF-8이 아니다`, 발췌 줄. 없으면 `hbs: <path>: UTF-8이 아니다(바이트 <valid_up_to>부터)` | §8.2 invalid UTF-8 |
| `Chain(Cycle { names, path, excerpt, .. })` | `hbs: <path>:<줄>:<칸>: 프로필 사슬이 돈다: <names를 " → "로 이은 것>`, 발췌 줄 | `hbs: <path>:<line>:<column>: Profile inheritance cycle: <names>` |
| `Chain(TooDeep { limit, path, excerpt, .. })` | `hbs: <path>:<줄>:<칸>: 프로필 사슬이 파일 <limit>개보다 길다`, 발췌 줄 | `hbs: <path>:<line>:<column>: Profile chain exceeds <limit> files` |
| `Chain(ExtendsForm { path, excerpt, .. })` | `hbs: <path>:<줄>:<칸>: extends의 값이 프로필 이름이 아니다`, 발췌 줄 | `hbs: <path>:<line>:<column>: extends does not name a profile` |
| `Chain(LengthMismatch { expected, read })` | `hbs: <dut 경로>: 다이제스트 <expected>개를 받았는데 사슬의 파일은 <read>개다` | `hbs: {}: received {expected} {digests} for {read} {files} in the chain`(`1 digest`, `1 file`처럼 수에 맞춘다) |
| 절차 파일 경로가 규칙 밖(`resolve_sibling`의 `PathForm`) | `hbs: <층의 파일 경로>:<줄>:<칸>: 쓸 수 없는 절차 파일 경로 <text>: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다`. 위치는 그 층의 파일에서 `procedures` 값의 시작 | `hbs: {}:{}:{}: invalid procedure path {text}: expected a path relative to this file with / separators` |
| `TooManyTypes { count }` | `hbs: 프로필의 역할이 쓰는 타입이 <count>개다. 시뮬레이터에 주는 것은 32개까지다`(32는 `TYPE_INPUTS_MAX`) | `hbs: profile roles use <count> types. Simulator limit is 32` |
| `RoleTypeMissing { role, type_name }`(A11, S2-N16b 수정 회차) | `hbs: 프로필의 역할 <role>의 타입 <type_name>: 쓸 수 있는 팩 가운데 주는 것이 없다. 시뮬레이터를 띄우지 않았다` | `hbs: profile role {} type {}: no available pack provides the type. Simulator was not started` |
| `RoleTypeAmbiguous { role, type_name }`(A11, S2-N16b 수정 회차) | `hbs: 프로필의 역할 <role>의 타입 <type_name>: major가 레지스트리에 둘 이상이다. 시뮬레이터를 띄우지 않았다` | `hbs: profile role {} type {}: multiple registry majors. Simulator was not started` |
| `Units(error)`(A11) | `hbs: 시뮬레이터의 단위 입력을 짓지 못했다: <까닭>`. `<까닭>`은 8.3절의 `Store(Line)` 행이 `WireError`마다 쓰는 `<까닭>`이다(`Unencodable { detail }` → `쓸 수 없는 값: <detail>`) | `hbs: could not build simulator unit input: {}` |

- 발췌가 있는 행의 `<줄>:<칸>`은 `Excerpt`의 `line`과 `column`이다(`hbs_files.md` 16절의 규칙: 7.3절과 같은 셈). 발췌가 `None`이면 그 행은 `<줄>:<칸>`과 발췌 줄 없이 `hbs: <path>: <글>` 한 줄이다.
- **발췌 줄**은 `  <줄> | <글>`이다(8.2절의 TOML 발췌 줄과 같은 꼴). `<글>`은 `Excerpt::text`이고, 앞을 잘랐으면(`cut_head`) 앞에, 뒤를 잘랐으면(`cut_tail`) 뒤에 `…`을 붙인다. UTF-8이 아닌 바이트는 `Excerpt::text`에 이미 `\xNN`으로 있다.
- 사슬의 오류는 사슬의 파일 바이트를 부른 쪽이 갖지 않으므로 오류가 실은 발췌를 쓴다(`hbs_files.md` 16.1절, 17절). `<path>`는 그 오류가 이름 짓는 파일(조상일 수 있다)이다.

**사전 점검의 거절(`hbs run`, 20.7절의 8. 꾸러미 S2-C 결정 40절의 3, 그 꼴은 결정 51절의 C5)**

거절마다 한 줄이다. 8절의 규칙대로 `hbs: `로 시작하고, 단계 라벨 `사전 점검`(`ux.md` 3절)을 대괄호로 묶은 한 토막, 그다음 종류(`PreflightKind::as_str`의 철자, `hbs_plan.md` 6.3절)와 `subject`다. 종류는 `ux.md` 3절의 고정 어휘에 그 뜻의 낱말이 있으면 `<낱말> · <철자>`이고, 없으면 철자만이다(FX-CLI5, 판정 96의 FX-END 요청 1, FX-DOC1 6e). 아래 「사전 점검 거절의 고정 어휘」. 7.3절의 심각도 자리를 쓰지 않는다: 진단 줄이 아니고, 7.3절의 줄을 첫 빈칸에서 가르는 도구가 단계 라벨을 심각도로 읽지 않는다. 프로필의 이미지에 대한 `image-unreadable`(줄을 가리키지 않고 `subject`가 그 이미지 이름인 거절)만, 그 이미지의 사실이 `Unreadable`이면 그 `detail`(아래 "이미지의 사실")을 줄 끝에 괄호 하나로 붙인다. 다른 거절은 `subject`가 이미지 이름과 같아도 붙이지 않는다(역할 이름과 이미지 이름은 프로필에서 다른 표다, 결정 51절의 F6).

```
hbs: [사전 점검] <종류의 철자>: <subject>
hbs: [사전 점검] <고정 어휘> · <종류의 철자>: <subject>
hbs: [사전 점검] image-unreadable: <subject> (<detail>)
```

- 3단계에서 연결 하나에 여러 장비가 있고 적어도 한 장비에 열린 역할이 둘 이상이면 이 표의 꼴로 안전 순서도 사전 점검한다(`hbs_engine.md` 17.9절). `safe_order_incomplete`의 `subject`는 접속점, 장비, 빠진 역할과 장비별로 적어야 한다는 안내다. `safe_order_interleaved`의 `subject`는 접속점, 돌아온 역할과 끼어든 역할, 두 장비와 같은 안내다. 벤치는 장비 열기 전에, 시뮬레이션은 열기 답에서 장비를 안 뒤 첫 계획 저장 전에 검사한다. 기록에는 `refused`(`stage=preflight`, 원천 위치 없음)와 `tail`이 남고 종료 코드는 2다.
- 이 판이 모르는 종류(`PreflightKind`는 `#[non_exhaustive]`)도 그 철자로 쓴다.
- 거절이 가리키는 줄(`Refusal::source`)의 자리는 기록의 `refused` 줄이 지닌다(20.7절의 8). 이 줄에는 자리가 없다. 결정 51절 앞의 판(S2-N16b 행 r1)은 7.3절의 꼴(`<경로>:<줄>:<칸> 사전 점검[<종류>] <글>: <subject>`)에 종류마다의 한국어 글을 썼다.
- 사전 점검이 거절한 실행에는 8.5절의 거부 줄(`진단 <n>개`)을 쓰지 않는다: 그 줄은 `refused` 줄의 진단을 세고, 사전 점검이 거절한 줄의 `diagnostics`는 비어 있다(20.19절의 8).

**사전 점검 거절의 고정 어휘 (FX-CLI5, 판정 96의 FX-END 요청 1, FX-DOC1 6e)**

결과 화면의 거부 행(`hbs_runs::preflight_refusal_text_in`, FX-UI2e)과 같은 사실의 표다. `hbs_cli`는 `hbs_runs`에 의존하지 않으므로 표는 명령줄 쪽에 따로 있고(`load_text::PREFLIGHT_WORDS`), 두 표가 같다는 것을 시험이 본다. 낱말은 콘솔 언어다. 화면이 대응 없는 철자에 쓰는 `이 버전이 모르는 값 <철자>`는 명령줄에 쓰지 않는다: 그 철자는 이 판이 아는 종류이고 ux 3절에 낱말이 없을 뿐이다. 명령줄은 지금처럼 철자만 쓴다.

| 철자 | English | 한국어 |
|---|---|---|
| `cannot-simulate` | `Cannot simulate · cannot-simulate` | `시뮬레이션할 수 없음 · cannot-simulate` |
| `dut-model-missing` | `No DUT model · dut-model-missing` | `DUT 모델 없음 · dut-model-missing` |
| `driver-not-enabled` | `Not permitted · driver-not-enabled` | `허용 안 됨 · driver-not-enabled` |

시험: `src/load_text.rs`의 `the_refusals_of_preflight_have_the_words_of_20_9`, `a_refusal_says_its_word_of_ux_3_in_each_language_and_its_spelling`, `the_refusal_words_are_the_results_screens`(화면 표의 원문 `hbs_runs/src/words.rs`를 읽어 견준다), `src/run.rs`의 `refusal_line` 시험, `tests/headers/refusals.rs`, `tests/fx_simcmd`의 `without_host_only_the_command_cannot_be_simulated`(실제 `hbs.exe`의 줄).

**레지스트리의 문제(멈추지 않는다)**

`<자리>`는 `PackPlace`의 철자(`product`, `user`, `project`), `<팩 폴더 경로>`는 그 자리의 폴더 경로와 팩 폴더 이름을 이은 것이다. 이름의 목록은 `, `로 잇는다.

| 문제 | 줄 | English |
|---|---|---|
| `PlaceNotRead { place }` | `hbs: 팩 자리 <자리>: 쓸 수 없음(읽지 않음)`(`ux.md` 3절의 고정 어휘 `쓸 수 없음(<이유>)`, 꾸러미 S2-C 결정 39절의 4, `fix.md`의 C9). 2단계의 글은 `쓸 수 없음(이 단계에서 읽지 않음)`이었다. 계약 변경 S3-CS 뒤로 `hbs.exe`는 사용자 자리를 언제나 읽으므로 이 줄은 사용자 자리가 없는 배치(`Install::beside`, 4절)를 받은 라이브러리 호출에만 서고, "이 단계에서"는 맞지 않아 뺐다 | `hbs: pack location {}: Unavailable (not read)` |
| `Place(Unreadable { place, path, detail })` | `hbs: 팩 자리 <자리>: <path>: 읽지 못했다: 운영체제 원문: <detail>` | `hbs: pack location {}: {path}: could not read: OS raw text: {detail}` |
| `Place(ManifestMissing { place, folder })` | `hbs: 팩 자리 <자리>: <folder>: pack.toml이 없다` | `hbs: pack location {}: {folder}: pack.toml missing` |
| `Place(TooMany { place, limit })` | `hbs: 팩 자리 <자리>: 팩 폴더가 <limit>개보다 많다. 어느 것도 읽지 않았다` | `hbs: pack location {}: more than {limit} pack folders. None were read` |
| `Place(TooLarge { place, folder, limit })` | `hbs: 팩 자리 <자리>: <folder>: pack.toml이 <limit>바이트보다 크다` | `hbs: pack location {}: {folder}: pack.toml exceeds {limit} bytes` |
| `Place(Linked { place, folder })` | `hbs: 팩 자리 <자리>: <folder>: 쓸 수 없음(링크는 따라가지 않음)`(계약 변경 S3-CS, 꾸러미 S2-C 결정 55절의 2. `<folder>`는 그 자리 안의 이름: `<id>`, `<id>\pack.toml`, 사용자 자리는 `<id>\<판>`과 `<id>\<판>\pack.toml`도). 글은 링크의 종류를 말하지 않는다: 파일을 가리키는 링크도 있고, 따라가지 않으므로 무엇을 가리키는지 읽지 않는다(수정 회차, 검토 F7. 처음의 글은 `링크한 폴더는 따라가지 않음`이었다) | `hbs: pack location {}: {folder}: Unavailable (links are not followed)` |
| `Place(Linked { place, folder: "" })` | `hbs: 팩 자리 <자리>: 쓸 수 없음(링크는 따라가지 않음)`: 자리의 폴더 자체가 링크다(수정 회차, 검토 F2) | `hbs: pack location {}: Unavailable (links are not followed)` |
| `Place(NotPinned { place, folder })` | `hbs: 팩 자리 <자리>: <folder>: 쓸 수 없음(프로젝트가 고정하지 않은 팩)`(계약 변경 S3-CS, ADR 0032 H. `<folder>`는 `<id>\<판>`. 그 팩은 레지스트리에 없다) | `hbs: pack location {}: {folder}: Unavailable (pack is not pinned by project)` |
| `Place(NotPinnedTooMany { place, limit })` | `hbs: 팩 자리 <자리>: 프로젝트가 고정하지 않은 항목이 <limit>개보다 많다. 하나씩 적지 않았다`(수정 회차, 검토 F3·F4. 고정한 팩은 그대로 쓰인다) | `hbs: pack location {}: more than {limit} unpinned entries. Individual entries omitted` |
| `Place(PinFitUnknown { place, id, folders })` | `hbs: 팩 자리 <자리>: <folders>: 판을 읽지 못해 고정 <id>에 맞는지 모른다. 어느 판도 쓰지 않는다`. `<folders>`는 자리 안 이름(`<id>\<판>`이나 `<id>`)을 `, `로 이은 것(수정 회차, 검토 C4, 꾸러미 S3-C 결정 20절. 그 폴더 자체의 문제는 다른 줄이 말한다) | `hbs: pack location {}: {}: cannot check pin {} because the version could not be read. No version selected` |
| `Pack { problem: Manifest { diagnostics, .. }, .. }`, `Pack { problem: Findings { file, diagnostics, .. }, .. }` | 진단마다 7.3절의 줄. 경로는 `<팩 폴더 경로>\<file의 /를 \로>`(`Manifest`는 `pack.toml`), 위치는 조각이 실은 그 파일의 글에서 | §20.9 diagnostic with file, excerpt and location |
| `Pack { problem: NotToml { file, range, detail, .. }, .. }` | 8.2절의 `Syntax` 행의 꼴(같은 경로, 조각이 실은 글에서 위치와 발췌) | §8.2 invalid TOML |
| `Pack { problem: NotText { file, valid_up_to, .. }, .. }` | 8.2절의 UTF-8 행의 꼴(같은 경로, 조각이 실은 바이트에서) | §8.2 invalid UTF-8 |
| `Pack { problem: Missing { file }, .. }` | `hbs: <경로>: 팩이 나열한 파일이 없다` | `hbs: {}: file listed by pack is missing` |
| `Pack { problem: Unreadable { file, detail }, .. }` | `hbs: <경로>: 파일을 읽지 못했다: 운영체제 원문: <detail>` | `hbs: {}: could not read file: OS raw text: {detail}` |
| `Pack { problem: Linked { file }, .. }` | `hbs: <경로>: 쓸 수 없음(링크는 따라가지 않음)`: 나열된 파일이나 그 경로의 폴더가 링크다(수정 회차, 검토 F2. 그 파일은 읽지 않았다) | `hbs: {}: Unavailable (links are not followed)` |
| `PackConflict { id, places }` | `hbs: 팩 <id>: 자리 <places>의 바이트가 같지 않다. 어느 쪽도 쓰지 않는다` | `hbs: pack {}: contents differ at locations {}. No copy selected` |
| `PackPinUnsatisfied { id, wanted }` | `hbs: 팩 <id>: 고정 <wanted>에 맞는 팩이 없다` | `hbs: pack {}: no version matches pin {wanted}` |
| `PackPinAmbiguous { id, versions }` | `hbs: 팩 <id>: 고정에 맞는 사용자 자리의 판이 둘 이상이다(<versions>). 어느 쪽도 쓰지 않는다`. `<versions>`는 판을 `, `로 이은 것(계약 변경 S3-CS, FB-8) | `hbs: pack {}: multiple user versions match the pin ({}). No version selected` |
| `TypePinUnsatisfied { name, major }` | `hbs: 타입 <name>: 고정한 major를 낸 팩이 없다: <major>` | `hbs: type {}: no pack provides pinned major {major}` |
| `Unit(SymbolInvalid { pack, symbol })` | `hbs: 팩 <pack>: 단위 <symbol>: 기호가 이름이 아니다` | `hbs: pack {}: unit {symbol}: invalid symbol name` |
| `Unit(FactorNotPositive { pack, symbol })` | `hbs: 팩 <pack>: 단위 <symbol>: 배율이 0보다 크지 않다` | `hbs: pack {}: unit {symbol}: factor must be positive` |
| `Unit(DimensionUnknown { pack, symbol, dimension })` | `hbs: 팩 <pack>: 단위 <symbol>: 모르는 차원 <dimension>` | `hbs: pack {}: unit {symbol}: unknown dimension {dimension}` |
| `Unit(SymbolTaken { symbol, packs })` | `hbs: 단위 <symbol>: 이미 있거나 여러 팩이 함께 선언했다(<packs>). 어느 쪽도 쓰지 않는다` | `hbs: unit {symbol}: already exists or was declared by multiple packs ({}). No declaration selected` |
| `Unit(DimensionTaken { dimension, packs })` | `hbs: 차원 <dimension>: 이미 있거나 여러 팩이 함께 선언했다(<packs>). 어느 쪽도 쓰지 않는다` | `hbs: dimension {}: already exists or was declared by multiple packs ({}). No declaration selected` |
| `Unit(BaseMissing { pack, dimension })` | `hbs: 팩 <pack>: 차원 <dimension>에 배율이 1인 단위가 없다` | `hbs: pack {}: dimension {} has no unit with factor 1` |
| `TwinNoneOutsideProduct { id, pack, file }` | `hbs: 팩 <pack>: <file>: 타입 <id>에 쌍둥이가 없다. 그것은 제품 팩만 할 수 있다` | `hbs: pack {}: {file}: type {id} has no twin. Only a product pack may omit it` |
| `ReleaseUnfit { id, pack, file, fault: { verb, cause: Undeclared } }` | `hbs: 팩 <pack>: <file>: 타입 <id>: <verb> 동작은 상태 쌍에 들지 않는 energize 동작인데 놓는 동작(released_by)을 선언하지 않았다`(계약 변경 S3-CS 행 CS-a, `hbs_catalog.md` 26.2절. 아래 두 행도) | `hbs: pack <pack>: <file>: type <id>: Unpaired energize action <verb> is missing released_by` |
| `ReleaseUnfit { .., fault: { verb, cause: NotTaken { release } } }` | `hbs: 팩 <pack>: <file>: 타입 <id>: <verb> 동작은 상태 쌍에 들지 않는 energize 동작이 아니어서 놓는 동작을 선언하지 않는다: <release>` | `hbs: pack <pack>: <file>: type <id>: Action <verb> is not an unpaired energize action and cannot declare release action <release>` |
| `ReleaseUnfit { .., fault: { verb, cause: Unfit { release } } }` | `hbs: 팩 <pack>: <file>: 타입 <id>: <verb> 동작의 놓는 동작 <release>: 같은 그룹의 매개변수 없는 de_energize 동작이 아니다` | `hbs: pack <pack>: <file>: type <id>: Release action <release> for <verb> must be a parameterless de_energize action in the same group` |
| `DuplicateType { id, packs }` | `hbs: 타입 <id>: 여러 팩이 함께 선언했다(<packs>). 어느 쪽도 쓰지 않는다` | `hbs: type {id}: declared by multiple packs ({}). No declaration selected` |
| `GroupNotDefinedOnce { id, pack, file, lines }` | `hbs: 팩 <pack>: <file>: 그룹 <id>의 group 줄이 하나가 아니다(<lines>행)`. `lines`가 비면 `(없음)` | `hbs: pack <pack>: <file>: expected exactly one group line for <id><lines>` |
| `DuplicateCommand { id, packs }` | `hbs: 명령 <id>: 여러 팩이 함께 선언했다(<packs>). 어느 쪽도 쓰지 않는다` | `hbs: command {}: declared by multiple packs ({}). No declaration selected` |
| `GroupRecursion { ids }` | `hbs: 그룹이 서로를 부른다: <ids를 " → "로 이은 것>` | `hbs: recursive group calls: {}` |
| `CallTooDeep { id, limit }` | `hbs: 그룹 <id>: 호출이 <limit>겹보다 깊다` | `hbs: group {}: call depth exceeds {limit}` |
| 이 판이 모르는 갈래(`RegistryProblem`과 `UnitProblem`은 `#[non_exhaustive]`) | `hbs: 레지스트리 문제: 이 버전이 모르는 값 <그 값의 Debug 글>`(`ux.md` 3절의 한 꼴, `Unit`의 모르는 갈래는 그 `UnitProblem`의 값. S2-RF-N 행 r2 앞의 판은 값 없이 `hbs: 이 판이 모르는 레지스트리 문제가 있다`였다, 단계 전체 검토의 계약의 문제 2) | `hbs: registry problem: Value unknown to this version {problem:?}` |

- `<id>`는 `TypeName`, `TypeId`(`supply@1`), `CommandId`의 글이다. 진단의 줄과 TOML, UTF-8의 행은 실행 프로필의 파일과 같은 꼴이다: 같은 잘못은 어느 파일에서든 같은 글로 보인다.

**이미지의 사실(`ImageState::Unreadable`의 `detail`)**

적재(A9)가 짓는 이미지 사실의 글이다. 사전 점검이 거절의 `subject`에 싣는 것은 이미지 이름이고(`hbs_plan.md` 6.2절), 이 글은 그 이미지의 `image-unreadable` 줄 끝에 괄호로 붙는다(위의 "사전 점검의 거절", 결정 51절의 C2). 시스템의 글이 아닌 부분이 계약이다.

| 까닭 | `detail` | `Detail` |
|---|---|---|
| 읽기 실패(없음 밖) | `읽지 못했다: <파일 경로>: <시스템의 글 또는 고정 한도 글>`(S3-CX a). 같은 이미지 이름만으로 원본 파일을 숨기지 않는다 | `Could not read: <path>: <detail>` |
| 경로 규칙(`resolve_sibling`의 `PathForm`) | `쓸 수 없는 경로 <text>` | `Invalid path {text}` |
| `ImageError::Empty` | `빈 파일` | `Empty file` |
| `ImageError::Malformed { format, at, detail, .. }` | `<형식> 형식이 아니다(바이트 <at>): <detail>`. `<형식>`은 `ELF`, `Intel HEX`, `이진` | `Invalid {format} (byte {at}): {detail}` |
| `ImageError::BaseMissing` | `이진 파일에 base가 없다`(이진을 선언하고 `base`가 없다) | `Binary image has no base` |
| `ImageError::TooLarge { limit }` | `<limit>바이트보다 크다` | `Exceeds {limit} bytes` |
| `ImageError::FormatUnknown` | `형식을 알 수 없다: ELF도 Intel HEX도 아니고 프로필이 이진을 선언하지 않았다`(계약 변경 S3-CS 행 CS-a. 설계 7장의 이유 `format_unknown`) | `Unknown format: neither ELF nor Intel HEX, and the profile did not declare binary` |
| `ImageError::FormatMismatch { declared, found }` | `선언한 형식과 내용이 다르다(선언: <형식>, 내용: <형식>)`. `<형식>`은 `ELF`, `Intel HEX`, `이진`이고, 내용이 ELF도 Intel HEX도 아니면(`found`가 `None`) 내용 칸은 `ELF도 Intel HEX도 아님`이다(계약 변경 S3-CS 행 CS-a) | `Declared format differs from contents (declared: {}, found: {found})` |

### 20.10 상한 (ST-3, RS-5)

| 상수 | 값 | 이유 |
|---|---|---|
| 입력 파일·줄 한도 | `hbs_files::INPUT_LIMITS` | S3-CX a, `hbs_files.md` 35절. 테스트는 2097152바이트/줄 65536바이트, 매니페스트 1048576바이트, 이미지 67108864바이트. 다른 종류와 불투명 팩 파일도 그 절의 한 표를 따른다 |
| `TYPE_INPUTS_MAX` | 32 | 시뮬레이터에 주는 `--input type`의 수(OD-47 (a), `hbs_sim.md` 27절의 H20: 그 상한과 오류는 인자를 짓는 쪽의 것). Windows의 명령줄(32 767 UTF-16 단위)이 인자 벡터를 묶는다. `--input type <다이제스트> <경로>` 하나는 고전 길이의 경로에서 약 350 단위이므로 32개, `PROFILE_CHAIN_MAX`(8)개의 사슬 파일, 모델이 넉넉히 든다. 설계 14장의 예는 타입 다섯을 쓴다. 넘으면 `TooManyTypes`이고 아무것도 자르지 않는다 |
| `STREAM_CREDIT`, `STREAM_BUDGET`, `LOG_LINES_MAX` | 21.4절, 21.5절 | |

### 20.11 이 계약 행의 골격과 시험

S2-N16b가 이 행의 골격을 모두 없앴다(20.19절). 아래 표는 계약 행의 판과 그 뒤의 차례다.

| 표면 | 이 판 |
|---|---|
| `check`, `plan` | 계약 행의 판에서는 골격이었다: 20.9절의 `NotInThisStage` 줄(`what`은 `check`, `plan`)을 `err`에 쓰고 `Err(CliError::NotInThisStage { what })`. S2-N16a가 그 골격을 없애고 20.5절, 20.6절을 구현했다(20.18절) |
| `run`에 비지 않은 `selection` | 골격이었다: `tests`가 비지 않았으면 `what`이 `--test`, 아니면 `--tag`인 같은 줄과 오류(6.1절의 0번, `TestCount` 다음). 그 판은 파일의 모든 테스트를 돌므로 그대로 받으면 선택을 말없이 버렸을 것이다(계획 W-2 (b)). S2-N16b가 그 골격과 `CliError::NotInThisStage`를 없애고 20.7절의 8, 9를 구현했다 |
| `run`의 테스트 파일 여럿, `parse_args`의 `--test`, `--tag`, 둘째 테스트 파일 | 1단계의 박아 둔 답이었다(20.3절, W-2 (a)). S2-N16b가 20.3절의 `run` 행으로 바꿨다. `parse_args`의 `check`, `plan`은 S2-N16a가 바꿨다 |
| `Install::packs`, 상수 넷, `CheckCode`, `CliError::exit_code`의 새 갈래, `UsageError::NotAName`과 `plan`의 둘째 파일의 글 | 진짜 |
| 20.4절~20.8절, 21절 | 글뿐이었다. S2-N16a가 20.4절의 A0~A10, 20.5절, 20.6절을 구현했고(20.17절, 20.18절), S2-N16b 행 r1이 A11, A12, 20.7절, 20.8절을 구현했다(20.19절). 21절과 11.3절의 묶음 B 행은 행 r2가 구현했다(21.9절) |

시험(이 행이 더하거나 넓혔다. 잡는 변이를 이름 붙인다):

- `tests/stage_two`(S2-N16b가 없앴다): `run`에 `--test`, `--tag`, 둘 다인 선택을 주면 20.9절의 `NotInThisStage` 줄 하나로 멈추고 stdout에 쓰지 않고 실행 폴더가 없으며 그 오류가 종료 2였다. 같은 모듈에 있던 `check`와 `plan`의 골격 시험은 S2-N16a가 없앴고 그 동작 시험은 `tests/check`다(20.18절). 선택의 동작 시험은 `tests/args`와 `tests/headers`다(20.19절).
- `tests/surface`: `check`, `plan`, `Install::packs`의 시그니처와 상수 넷의 타입, `CheckCode`의 수. 잡는 것: 표면의 모양이나 코드의 수가 바뀜.
- `tests/limits`: 상수 넷의 값을 손으로 다시 쓴 것과 견준다. `STREAM_BUDGET`이 `hbs_rpc::FLOW_SEND_SLOTS` 이하이고 `STREAM_BUDGET × STREAM_CREDIT`이 `hbs_rpc::EVENT_CAPACITY`보다 작다는 것은 `src/limits.rs`가 컴파일 때 단언한다(계획 계약 29의 29f). 잡는 것: 문서 없이 바뀐 값, `Flow` 칸을 넘는 예산(컴파일되지 않는다).
- `tests/install`: 제품 팩 자리가 실행 파일 옆의 `packs`이고 std 팩의 타입 파일이 그 아래에 있다. 잡는 것: 다른 폴더 이름, `std` 아래의 자리.
- `tests/exit`: 새 갈래 일곱(수정 회차가 더한 `Units` 포함)이 종료 2다. 잡는 것: 적재 오류나 골격이 4나 그 밖의 코드로 끝남. S2-N16b부터 여섯(골격이 없어졌다), S2-N16b 수정 회차부터 여덟(`RoleTypeMissing`, `RoleTypeAmbiguous`).
- `src/text.rs`의 단위 시험: 단계 골격의 글(`the_stage_stub_of_contract_50_names_what_it_does_not_do`. S2-N16a부터 `--test`, `--tag`만이었고 S2-N16b가 골격과 함께 없앴다), 그리고 `EngineError::NotInThisStage`의 8.4절 글(`the_engine_and_fold_errors_have_the_words_of_8_4`에 더했고, S2-N14가 그 갈래와 함께 없앴다). `src/main.rs`의 단위 시험: 20.9절의 사용법 오류 둘(`the_usage_errors_of_contract_50_have_the_words_of_8_1`).
- 1단계와 19절의 시험은 기대가 그대로다. 리터럴만 바뀐 곳은 20.2절의 모양 바뀜이다.

### 20.12 보장

1. `check`와 `plan`은 시뮬레이터를 띄우지 않고, 엔진을 돌리지 않고, 파일을 쓰지 않는다.
2. 테스트 파일 여럿의 `run`은 실행 폴더 하나, 기록 하나, 열기와 끝 안전화 한 번이다.
3. 선택은 머리에 쓴 그대로 남는다. 선택이 뺀 테스트는 기록과 결과 줄에 없고, 건너뛴 테스트는 이유와 함께 있다.
4. `check`가 이 프로필로 검사하지 않은 테스트는 `건너뜀(<이유>)`의 줄이 있다. 깨끗한 검사처럼 보이지 않는다.
5. 적재는 사용자 팩 자리를 읽지 않고, 읽지 않았다는 것이 줄 하나와 머리의 항목 하나로 보인다. 이 PC에 설치된 사용자 팩이 시험의 결과나 기록을 바꾸지 않는다.
6. 프로젝트는 실행에 하나다. 테스트 파일들의 프로젝트가 다르면 멈추고 어느 것도 고르지 않는다.
7. 시뮬레이터가 받는 타입 파일의 바이트는 레지스트리가 복호한 바이트이고, 그 수는 `TYPE_INPUTS_MAX`를 넘지 않는다. 넘으면 이름 붙은 오류이고 자르지 않는다. 프로필의 역할의 타입을 레지스트리가 하나로 찾지 못하면, 그 역할과 타입을 이름 짓는 오류이거나(검사를 지난 계획) 계획의 거부이고(지나지 못한 계획), 어느 쪽이든 그 타입 없이 시뮬레이터를 띄우지 않는다(S2-N16b 수정 회차, 결정 51절의 C3).
8. 실행 입력 다이제스트와 머리의 `inputs`는 실행이 읽은 모든 입력 파일(이미지와 프로젝트 파일 밖)을 같은 차례로 덮는다. 같은 파일이 두 목록에 들면 두 곳에 다 있다.
9. 레지스트리의 문제와 목록의 프로필의 실패는 말없이 지나가지 않는다: 문제는 줄로, 실패는 `duts` 줄의 진단으로 보인다.
10. 이 계약 행의 판에서 `check`, `plan`, 선택은 아무것도 읽지 않고 "쓸 수 없음(이 단계에 없음)"이었다. S2-N16a부터 `run`의 선택만 그랬고, S2-N16b부터 그런 것이 없다.

### 20.13 호출자가 가정하면 안 되는 것

- `check`의 종료 0이 테스트가 통과한다는 뜻이다. 정적 검사는 실행이 아니다(`ux.md` 3절: 앞 단계의 성공을 뒤 단계의 성공처럼 보이지 않는다).
- `check`의 종료 0이 모든 테스트를 이 프로필로 검사했다는 뜻이다. 건너뛴 테스트는 stdout의 줄이 말한다.
- 레지스트리 문제가 없으면 모든 팩이 쓰였다. 고르지 않은 팩은 문제의 줄이 말하고 머리의 `packs`에 없다.
- 머리의 `inputs`에 파일이 한 번씩 든다. 목록마다 온전하므로 같은 파일이 여러 번 들 수 있다.
- 다이제스트를 준 요청(`InputRef::expected`)으로 사슬이 있는 프로필을 돌 수 있다. `InputRef`는 잎 파일의 다이제스트 하나만 지니고, 사슬이 파일 둘 이상이면 언제나 `Chain(LengthMismatch { expected: 1, read: <사슬의 파일 수> })`이고 종료 2다(A4). 명령줄의 요청은 `expected`가 언제나 `None`이라(3.3절) 닿지 않는다. 사슬의 파일마다 다이제스트를 주는 표면은 그것을 쓰는 호출자(3단계의 엔진 모드)의 계약이 더한다.
- 실행 입력 다이제스트가 이미지, 벤치 파일, 프로젝트 파일, 이 PC의 상태를 덮는다(`hbs_files.md` 29.7절).
- `plan`의 계획 글이 진단을 담는다. 진단은 `err`에 있다.
- 선택이 테스트를 이름으로 고르는 규칙(제목인지 id인지, 같은 제목 둘). 그것은 사전 점검의 것이다(`hbs_plan.md` 6.2절).
- 레지스트리 문제의 줄의 차례와 수가 판마다 같다. 글은 계약이고, 어떤 문제가 생기는지는 `hbs_catalog.md` 23.4절이다.
- 목록의 프로필(`duts` 줄)의 절차 파일로 `call dut.<이름>`을 검사했다. 2단계는 그 절차 파일을 읽지 않고, `call dut.<이름>`은 실행 프로필로만 검사했다(20.15절의 8, 꾸러미 S2-C 결정 40절의 2). 판단 D-19(꾸러미 FX-GEN)가 이 한계를 닫았다: 목록 프로필마다 자기 절차 파일로 그 그룹이 있는지만 본다(A8). 그 파일은 기록 머리의 `listed_dut`에 든다(20.8절).

### 20.14 구현 꾸러미가 닫을 것

- **S2-N16a** (적재기, `check`, `plan`. `run`은 건드리지 않는다. 닫았다: 20.17절, 20.18절): 20.4절의 A0~A10과 20.5절, 20.6절, 20.9절의 사용법 오류와 적재 오류, 레지스트리 문제의 줄. `parse_args`의 `check`와 `plan`(20.3절), 사용법 줄, 명령 없음의 글과 그 시험. 부록 A 5절의 수용: `hbs check`가 `fixtures/s2/errors/boot.hbt`에 `boot.diag`의 줄을 `boot.messages`의 글로 보이고(꾸러미 S2-C 결정 31절의 3: 글의 주인은 `boot.messages`), `hbs plan`이 시나리오마다 `<id>.plan`을 보인다(`ex_boot`는 `ecu_a`와 `ecu_b`로). 건너뛴 테스트의 줄, 목록의 프로필의 경우(읽힘, 없음, 사슬 오류), `find_project`의 세 거절, 프로젝트가 다른 테스트 파일, 레지스트리 문제 행마다 사례 하나(한글과 공백이 든 임시 폴더). 프로세스 시험은 한도 있는 감독기 아래다.
- **S2-N16b** (`run`의 넓힘, 스트림): 20.7절, 20.8절, 20.3절의 `run`(테스트 파일 여럿, `--test`, `--tag`), 21절과 11.3절, 1단계 적재 길의 끝(`STD_TYPE_FILES`, `Install::type_files`, 6.1절의 1~6). 부록 C 3.6절의 "wave package closes": `s1_boot`, `s3_cycle`, `suite`, `demo_fan`(실제 시뮬레이터)과 `stream_faults`(재생 상대)의 기록이 `mask_header` 뒤에 기준과 같고, `s3_cycle`의 첨부가 기준과 같고, 종료 코드가 기준의 것이며, 재생 상대의 일지가 대화록의 `> ` 줄과 같다(credit 줄 포함). `pair`(선택, 파일 둘), `demo_fan_limit`(자식 없음). 1단계 시나리오 아홉이 `a_<id>` 기준을 준다. `runs.txt`와 다이제스트 함수의 견줌. 중단 길의 차례(20.7절)와 걸린 교환이 있는 중단 길(21.3절). 이 계약 행의 골격 둘(`check`, `plan`은 S2-N16a, 선택은 S2-N16b)과 `CliError::NotInThisStage`를 없앤다. 행 r1이 닫은 것: 20.3절의 `run`, A11, A12, 20.7절, 20.8절, 1단계 적재 길과 고정 제품 팩 목록의 끝, 골격과 `CliError::NotInThisStage`의 끝, 기준 머리와 `runs.txt`의 견줌(프로세스 없이, `tests/headers`), 1단계 시나리오 아홉의 `a_<id>` 기준(20.19절). 행 r2가 닫은 것: 21절과 11.3절의 묶음 B 행, 부록 C 3.6절의 프로세스 시나리오(`s1_boot`, `s2_flash`, `s3_cycle`과 첨부, `suite`, `pair`, `demo_fan`을 실제 시뮬레이터와 재생 상대로, `stream_faults`를 재생 상대로, `demo_fan_limit`), 걸린 교환이 있는 중단 길, `log`와 어댑터의 요청(21.9절). 행 r3이 닫은 것: 이 행의 항목마다 그것을 보는 시험의 대조, 물러난 1단계 기준(`fixtures/README.md` 덧붙임 5)과 옮겨 둔 std 팩의 경로(덧붙임 1)를 읽던 단위 시험을 `a_<id>`와 손으로 쓴 선언으로 옮김, 행 r1이 잡지 못한 변이(계획의 모든 역할을 엶)를 `pair`의 프로세스 시나리오가 잡음(21.10절). 별도 검토 뒤의 수정 회차(꾸러미 S2-C 결정 51절)가 고친 것: 21.9절의 행 r1 소절(받는 메시지의 상한, 중단 길의 안전화, 엔진이 돌지 않는 동안의 메시지, `to_ns`보다 늦은 순간, 보내지 못한 `unsupported` 답)과 21.11절(`run`으로 보는 중단 길의 차례, 부르지 않는 역할의 타입, 사전 점검 거절의 줄, 다른 파일의 진단, 표 시험의 선언, 줄의 견줌).
- **S2-N16b가 기대를 바꾸는 1단계 시험(넘김, 계획 W-1과 계약 50의 "Skeleton").** `run`이 6.1절의 1~6 대신 20.4절의 A0~A12로 적재하면 아래의 기대가 바뀐다. 1단계 시나리오의 기록과 대화록은 `a_<id>`로 옮긴다(`fixtures/README.md` 규칙에 덧붙임 5). 계약 행은 "그 밖의 1단계 시험(`tests/load`의 나머지, `args`, `binary`, `results`, `scenarios`)은 기대가 그대로다"라고 적었으나 사실이 아니었다: 아래 목록 밖에서도 계약의 글이 요구한 넘김이 1단계 시험의 기대를 바꿨다. 주도 세션이 그것을 넘김으로 받아들였다(꾸러미 S2-C 결정 51절의 C1). 바뀐 시험은 이 목록 다음의 "목록 밖에서 바뀐 것"이다.
  - `tests/load`의 `a_request_without_exactly_one_test_file_stops_at_once`와 `src/text.rs`의 `the_load_errors_have_the_words_of_8_2`: 테스트 파일 둘을 받으므로 `TestCount`는 0개일 때만이고 글은 20.9절이다(20.3절).
  - `tests/load`의 `a_toml_file_that_is_not_utf8_names_the_place_and_up_to_four_bytes`: UTF-8이 아닌 프로필은 `read_profile_chain`이 읽으므로(A4) `Toml { error: InvalidUtf8 }`이 아니라 `Chain(NotText { .. })`이고 글은 20.9절의 발췌 행이다.
  - `tests/load`의 `a_file_that_is_not_toml_names_the_place_and_shows_the_line`: `Toml`이 `Chain(Toml { .. })`이고 발췌 줄은 그 오류가 실은 발췌로 쓴다(20.9절).
  - `tests/load`의 `a_path_that_is_not_unicode_is_refused_not_written_as_another_text`: A0은 설치의 `packs()`를 `sim_host()`보다 먼저 보므로, 유니코드가 아닌 설치 폴더의 첫 경로가 `packs()`다.
  - `tests/load`의 `a_type_file_of_the_install_that_does_not_decode_stops_the_run`: `Install::type_files`가 없어지고(1단계 적재 길의 끝), 복호하지 못한 팩의 타입 파일은 실행을 멈추지 않는 레지스트리 문제다(A3, 20.9절의 `Pack { problem: Findings }` 행).
- **목록 밖에서 바뀐 것(넘김, 결정 51절의 C1).** 바꾼 것은 기대의 그 부분뿐이다.
  - 사용자 자리의 줄(20.12절의 5, 20.17절의 9: 모든 2단계 `run`이 `hbs: 팩 자리 user: 쓸 수 없음(이 단계에서 읽지 않음)`을 썼다. 계약 변경 S3-CS가 이 줄을 없앴고 그 시험들의 기대에서 뺐다, 20.21절): `tests/load`의 셋(`the_file_name_of_a_dut_profile_gives_its_name`, `a_model_path_that_leaves_the_rule_names_its_place_in_the_profile`, `a_profile_that_does_not_decode_follows_its_diagnostics`), `tests/scenarios/real.rs`의 stderr 기대, `tests/scenarios/peer.rs`의 `host_lines`(20.19절의 14).
  - 계획 W-5의 `a_<id>` 옮김: `scenarios`의 `peer_faults`에 2단계 std 팩의 `left-held`(결정 31절의 5, 6)와 `a_peer_faults`의 `device.safe` 답 번호 `rpc:17`(20.19절의 14), `src/link.rs`의 표 시험(`every_reply_of_the_peer_faults_session_maps_as_the_table_says`: 인사의 다이제스트, 열기 답의 그룹 셋과 정격 둘, 엔진이 놓는 `off`, 교환 스물, 21.10절의 1).
  - 21.3절의 받기: `tests/scenarios/peer.rs`의 `aborted`가 쓰는 시험 셋(상대의 요청에 `unsupported` 답), `src/peer.rs`의 시험(한도 뒤에 센 수)(21.9절의 12).
  - 20.7절의 11(`roles_to_open`이 열기 전에 답한다): `session::aborted`의 엔진 오류 시험은 역할을 열기 전의 길이다(20.19절의 14).

### 20.15 계획의 글자보다 더 정한 것

계획과 부록과 결정이 정하지 않아 이 계약 행이 정한 것이다. 주도 세션이 받아들였다(꾸러미 S2-C 결정 34절 머리).

| # | 정한 것 | 계획과 부록이 말한 것 |
|---|---|---|
| 1 | `check`, `plan`은 라이브러리 함수이고 `Result<CheckCode, CliError>`를 돌려준다. 끝난 코드는 0과 1, 적재 오류는 `CliError`(2) | 부록 A 5절: 종료 0, 1, 2. `fmt`(`FmtCode`)와 달리 적재 오류가 있어 `run`처럼 `CliError`를 쓴다 |
| 2 | `RunRequest::selection`은 `hbs_plan::Selection`이다. 계약 행이 멤버를 더하고(W-3) 비지 않은 선택은 단계 골격이다 | 계획 계약 48: "`--test`, `--tag` (`hbs_plan::Selection`)". 모양 바뀜을 물결 꾸러미가 하지 않게 했다 |
| 3 | `plan`의 둘째 테스트 파일은 `Repeated { option: "<test.hbt>" }`와 그 글이다. `check`는 `--simulated`, `--out`, `--test`, `--tag`를 `Unknown`으로 받는다 | 부록 A 5절의 꼴에는 그 인자가 없다. 나중의 꼴이 아니므로 `NotSupportedYet`이 아니다 |
| 4 | `--tag`의 값은 이름이고 아니면 `NotAName`이다. `--test`의 값은 쓴 그대로의 글이다 | `Selection { tests: Vec<String>, tags: Vec<Name> }`(계약 25). 이름이 아닌 태그를 선택에 담을 자리가 없다 |
| 5 | `find_project`에는 `std::path::absolute`의 답을 주고 그 밖에 고치지 않는다. 테스트 파일들의 프로젝트가 다르면 `ProjectsDiffer`로 멈춘다 | 결정 25절 F33: 부르는 쪽이 절대 경로로 만든다. 파일 여럿의 프로젝트는 정해지지 않았다. 고르는 규칙을 두면 한 파일의 줄이 다른 프로젝트의 타입으로 풀린다 |
| 6 | 프로젝트 파일은 실행의 입력이 아니다(`inputs`와 다이제스트에 없다) | `hbs_files.md` 29.3절의 줄 목록에 없다. 그 효과는 레지스트리 내용 다이제스트가 덮는다 |
| 7 | 레지스트리의 문제는 멈추지 않고 줄로 보이며 `check`의 종료 코드에 세지 않는다. 사용자 자리를 읽지 않음도 줄이다 | `hbs_catalog.md` 23.4절: 문제는 내용이다. 문제를 오류로 세면 2단계의 모든 `check`가 사용자 자리 때문에 1이 된다 |
| 8 | 목록의 프로필은 실행 프로필 잎의 폴더에서 찾고 실행 프로필의 이름은 뺀다. 그 절차 파일은 판단 D-19부터 읽는다(A8, 꾸러미 FX-GEN). 실패의 `reason`은 같은 실패의 메시지 첫 줄에서 `hbs: `를 뺀 글이다 | OD-69 (a): 실행 프로필의 폴더, "`--dut`가 주지 않은" 프로필, `duts` 줄의 진단. 실행 입력 다이제스트의 `procedure`는 한 번이다(`hbs_files.md` 29.3절) |
| 9 | 모델, 절차 파일, 이미지의 경로는 그 값을 쓴 층의 파일 폴더에서 푼다 | 계획: 프로필 폴더의 상대 경로. 사슬에서는 값과 범위가 그 층의 파일 것이다(`hbs_bench.md`의 `inherited`) |
| 10 | 이미지 사실: 없으면 `Missing`, 그 밖의 실패는 `Unreadable`과 20.9절의 글. 이미지는 저장하지 않는다. 없음은 읽기가 실패한 뒤 `Path::try_exists`의 `Ok(false)`로 가른다(수정 회차, 검토 F24: `InputError::Read`는 시스템의 글만 지닌다) | 계획 2절의 16: 사실은 IO 층이 한 번 계산한다. `InputKind`에 이미지가 없다 |
| 11 | 타입 파일과 팩 그룹 파일은 적재가 읽은 바이트를 쓴다(다시 읽지 않는다) | 계획: 타입 하나마다 `--input type`. 다시 읽으면 복호한 바이트와 보낸 바이트가 다를 수 있다 |
| 12 | 머리의 `registry`는 레지스트리 내용 다이제스트다. 타입 집합 다이제스트는 `initialize`에만 있다 | 계획 3.5절: 내용 다이제스트가 실행 입력 다이제스트의 `registry` 줄이다. 1단계 머리의 `registry`는 타입 집합 다이제스트였다(6.3절). 기준 행 j3의 `a_<id>`가 이것을 따른다 |
| 13 | 머리의 `packs`는 고른 팩과 읽지 않은 자리뿐이다 | `hbs_record.md` 4.2절: 팩 항목의 `state`는 레지스트리가 준 상태. 고르지 않은 팩은 쓰이지 않았다 |
| 14 | 같은 파일이 두 목록(또는 두 사슬, 두 닫힘)에 들면 든 자리마다 항목과 줄이 있다 | 결정 23절의 6: 이 규칙은 계약 50의 것이다 |
| 15 | 중단 길의 `device.safe` 차례는 저장한 안전 계획의 차례다(`safe_order`, 그다음 연 차례) | 결정 5절의 safety-4: "the engine's power order, or reverse open order as the stated fallback-free rule". 호스트는 켠 차례를 모르고, 저장한 계획의 차례가 엔진과 어댑터가 함께 아는 차례다. 역순으로 하면 1단계의 시험과 대화록이 바뀐다(W-1) |
| 16 | `TYPE_INPUTS_MAX` = 32와 그 이유 | 계획 OD-47 (a): "bounded by a code constant with a named error". 값은 정하지 않았다 |
| 17 | `Install::packs()`가 제품 팩 자리를 짓는다. S2-N16a부터 그 폴더 이름은 `hbs_files::PRODUCT_PACKS`다(`tests/install`이 `app_places`의 자리와 견준다) | 계획 1.1절: 설치 배치는 1단계와 같고 `packs\`가 `hbs.exe` 옆이다. 꾸러미 S2-C4의 `hbs_files::app_places`도 같은 경로(`PRODUCT_PACKS`)를 짓는다. `hbs.exe`는 2단계에 사용자 자리를 읽지 않으므로 알려진 폴더를 묻지 않는다 |
| 18 | 20.9절의 글 전부 | 계획 계약 48: 새 적재, 복호, 사용법 오류마다 한국어 글 |
| 19 | 사전 점검의 거절은 `refused`의 `refusals`로 기록하고 자리가 없는 거절은 자리 없이 쓴다(20.7절의 8, 행 j0) | 꾸러미 S2-C 결정 34절의 9. 결정 39절의 8(`fix.md`의 C16)이 행 j0의 꼴(층 없는 목록 `refusals`)로 그 항목을 고쳤다. 줄의 꼴은 계약 29c(`hbs_record.md` 18.1절), 철자는 계약 25(`hbs_plan.md` 6.3절) |
| 20 | 고른 테스트는 `with_selected`로 엔진에 가고, 여는 역할은 `roles_to_open`이다(20.7절의 9, 11, 행 j0) | 결정 34절의 3, 5. 그 목록이 엔진 크레이트의 함수 하나에서 오는 것은 호스트와 엔진이 같은 목록을 쓰게 하려는 읽기다 |
| 21 | 머리의 `units`는 `registry.pack_units()`이고, 같은 목록이 시뮬레이터의 `--input units`다. 그 글은 입력 저장소에 두되 `inputs`와 실행 입력 다이제스트에 넣지 않는다(20.8절, 행 j0) | 결정 34절의 6: "the simulator gets the run's pack unit declarations as one input, the same list the record header carries". 저장과 다이제스트의 자리는 정하지 않았다 |
| 22 | 채널이 없는 타입의 끝점이 알리는 채널 하나는 끝점 id여야 하고, 아니면 알아듣지 못한 열기 답이다(11.2절, 행 j0) | 결정 34절의 1: 그 채널의 이름은 끝점 id다. 호스트가 그것을 보지 않으면 다른 이름이 기록의 채널 글이 된다 |

23부터는 꾸러미 S2-C3의 수정 회차가 정했다(검토 `review.md`, 꾸러미 S2-C 결정 39절, `fix.md`).

| # | 정한 것 | 계획, 부록, 검토가 말한 것 |
|---|---|---|
| 23 | 파일마다의 `PlanInput::listed`는 그 파일의 `listed_profiles`에서 실행 프로필을 뺀 이름마다, 그 차례로, A8이 지은 항목이다(A10) | 검토 F27: A8은 모든 테스트 파일의 이름을 한 목록으로 모으는데 A10은 파일마다 그 가운데 무엇을 주는지 적지 않았다. `PlanInput::listed`: "Every other profile a `duts` line of `files[0]` names, in the order of the lines" |
| 24 | `expected`를 준 요청은 사슬이 있는 프로필을 돌 수 없고 `Chain(LengthMismatch)`로 멈춘다. 한계로 적는다(A4, 20.13절) | 검토 F26. `hbs_files.md` 17절: 다이제스트는 사슬의 파일마다이고 수가 다르면 `LengthMismatch`. `InputRef`는 다이제스트 하나다 |
| 25 | `encode_units`의 거절은 적재 오류 `CliError::Units`이고 단위 입력 없이 띄우지 않는다(A11, 20.9절) | 검토 F31: "적재 오류가 아니다"만 적어 단위 입력을 빼고 이어 가는 길이 열려 있었다(AGENTS 4절: 실패는 원인이 보이는 오류로) |
| 26 | `PlaceNotRead`의 글은 `쓸 수 없음(이 단계에서 읽지 않음)`이다(20.9절. 계약 변경 S3-CS가 `쓸 수 없음(읽지 않음)`으로 바꿨다) | 결정 39절의 4(`fix.md`의 C9): 고정 어휘(`ux.md` 3절). 행 i3은 `읽지 않음(이 단계에 없음)`이었다 |
| 27 | 진단 줄은 데이터 갈래마다 줄 끝에 덧붙임이 있고(`Profile`의 한계, `SafeOrder`, `File`), 설계 6.9절의 열 줄의 글은 `boot.messages`가 기준이다(7.3절) | 결정 39절의 2(`fix.md`의 C2, C5: 이름과 앞 파일은 데이터다)와 31절의 3(`fix.md`의 C4). 7.3절은 `Limit`만 붙였고 메시지 글을 모두 "계약이 아니다"라 했다 |

### 20.16 정하지 않은 것 (주도 세션에 요청)

1. **(답함: 결정 34절의 9와 그것을 고친 39절의 8, 20.7절의 8) 사전 점검의 거절을 기록에 싣는 꼴.** `refused` 줄(`hbs_record.md` 4.2절)의 진단은 입력, 위치, 범위, 층, 종류를 요구한다. `hbs_plan::Refusal`은 원천이 없을 수 있고(`source: None`, 예: 프로필의 이미지), 층(`Layer`)과 종류의 철자(`PreflightKind`에 `as_str`가 없다)가 없다. 계약 29c(`refused`의 넓힘)와 계약 25(거절의 철자) 가운데 어디가 정하는지. 정해지기까지 S2-N16b는 거절된 실행을 쓸 수 없다.
2. **(답함: 결정 34절의 5, 20.7절의 9) 선택이 엔진에 가는 길.** `Preflight::selected`를 돌 수 있는 계획에 싣는 표면이 계약 25에 없다(`hbs_engine.md` 16.20절의 3과 같은 요청).
3. **(답함: 결정 34절의 6, `Registry::pack_units`, 20.8절) 머리의 `units`.** 고른 팩이 선언한 단위를 그 팩과 함께 내주는 표면이 레지스트리(계약 26)에 없다. 길: (a) `Registry`가 `(TypeName, UnitDecl)`의 목록을 낸다, (b) 적재기가 조각의 타입 파일 트리에서 `[unit.<기호>]`를 다시 읽는다(복호를 두 번 하므로 권하지 않는다).
4. **(답함: 결정 34절의 1, 11.2절) 채널이 없는 역할**(`per_channel = false`: `console`, `can`, `debugger`, `raw`, `demo.fan`). 1단계 호스트는 열기 답의 채널이 정확히 하나여야 받는다(11.2절, 13절의 13). 행 i1의 요청 4, 행 i2의 Q3과 같은 답이 필요하다: (a) 시뮬레이션 열기가 채널 `1`을 알린다, (b) 끝점 id를 채널로 쓴다. 이 계약 행은 11.2절의 그 규칙을 바꾸지 않았다. `s1_boot`의 `uart`가 이것에 막힌다.
5. **(답함: 결정 34절의 11, 3단계로 미룬다) 기록의 줄 수와 통째로 읽는 fold**(결정 5절의 arch-3). 흐르는 fold는 계약 19의 `fold(&[Event])`와 계약 29c의 `read_run`의 표면을 바꾸고, 계약 25에 표본 수의 상한도 없다(행 h1의 상한 다섯). 계약 50만으로는 닫을 수 없다. 어느 계약이 닫을지 정해 달라.
6. **(답함: 결정 34절의 13, 40절의 1. 1단계의 읽기가 2단계에도 선다. 벤치 실행의 낱말 나누기는 계약 32다) `sim.advance`의 알아들은 거부**(11.2절: "계약 50이 다시 정한다"). 이 행은 1단계의 읽기를 그대로 둔다: 오류 `rejected`의 답도 시뮬레이터를 잃은 것이고(시계를 믿을 수 없다) 자세한 것은 `not_understood`와 원문이다. 낱말을 나누려면 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 목록이 바뀌어야 한다.
7. **(답함: 결정 40절의 2. 2단계는 읽지 않고 `call dut.<이름>`은 실행 프로필로만 검사한다. 한계는 20.13절에 적었다. 판단 D-19가 다시 답했다: A8이 읽는다) 목록의 프로필의 절차 파일.** 이 행은 읽지 않는다(20.15절의 8). 목록의 프로필로 `call dut.<이름>`을 검사해야 하면 실행 입력 다이제스트의 `procedure` 줄이 여럿이 되어야 한다.
8. **(답함: 결정 40절의 3, 그 꼴은 결정 51절의 C5가 고쳤다. 20.9절의 사전 점검의 거절) (행 j0) 사전 점검 거절의 `err` 글.** 20.7절의 8이 기록의 꼴을 정했으나 사용자가 보는 글(8.5절의 거부 줄은 진단의 수를 센다)은 정하지 않았다: 거절마다 `[사전 점검] <종류의 낱말>: <subject>` 같은 줄인지, 종류마다의 한국어 글인지는 `ux.md`의 낱말과 함께 S2-N16b 전에 정해야 한다.
9. **(답함: 결정 40절의 4, 길 (b). 그런 메시지는 포트를 잃는다(`not_understood`와 원문), 21.9절의 4. 벤치 실행의 규칙은 계약 32다) (수정 회차) 실행 시계의 순간을 지니지 않은 메시지의 `Stream::at`.** 21.2절은 `sim.advance` 아래의 메시지의 `at`을 그 메시지에서 읽는다: `Understood`로 넘긴 실행 시계의 `through`, 없으면 실행 시계로 알아들은 항목의 `t`. V1, V2를 지키는 시뮬레이터의 메시지는 언제나 둘 가운데 하나를 지닌다. 둘 다 없는 메시지(항목이 모두 `Raw`이거나 실행 시계의 것이 아니고, `through`가 없거나 `Raw`다: 메시지 수준의 모르는 멤버, 모르는 시계)는 그 진행이 멈춘 순간을 답보다 먼저 말하지 않는다. 그 순간은 답의 `delivered_through_ns`이지만, credit 하나(21.4절) 아래에서 호스트는 메시지를 넘기고 credit을 돌려준 뒤에야 다음 메시지와 답을 받는다(B8). 길: (a) 그 메시지를 그 진행의 답까지 쥐고 credit만 먼저 돌려준다(B8의 차례가 바뀐다), (b) 그 메시지는 그 포트의 이어짐을 믿을 수 없으므로 포트를 잃은 것이다(`not_understood`), (c) 지금(앞 순간)을 준다: 그 메시지에는 실행 시계의 이른 쪽 경계가 없어 증거 구간 [e, a]의 `e`가 장벽의 엔진 시계 끝이므로 구간은 뒤집히지 않지만, `a`가 실제 순간보다 이르다. 정해지기까지 S2-N16b는 그런 메시지의 기준을 쓸 수 없다. 기준 기록과 대화록에는 그런 메시지가 `sim.advance` 아래에 없다(`stream_faults`의 그런 메시지는 `device.invoke` 아래에 있고 `at`은 지금이다).

### 20.17 구현 꾸러미 S2-N16a가 정한 읽기 (행 r1: 적재기)

행 r1이 20.4절의 A0~A10, 20.9절의 적재 오류와 이미지의 사실과 레지스트리 문제의 줄을 썼다. `check`, `plan`의 본문과 `parse_args`(20.3절, 20.5절, 20.6절)는 행 r2의 몫이다. 계약의 글이 고르지 않은 자리에서 고른 읽기다. 주도 세션이 받아들였다(꾸러미 S2-C 결정 50절).

| # | 정한 것 | 계약의 글 |
|---|---|---|
| 1 | 적재기는 `src/loader.rs`, 20.9절의 글(적재 오류, 발췌 줄, 이미지의 사실, 레지스트리 문제의 줄)은 `src/load_text.rs`가 짓는다. 1단계의 `toml_message`(8.2절의 `Toml` 행)는 두 적재기가 함께 쓰도록 `src/text.rs`로 옮겼다(동작은 그대로다) | 2절: `run`과 `fmt`의 글은 `src/text.rs`. 20.9절의 글이 지을 자리는 적지 않았다 |
| 2 | 이 행에서 적재기를 부르는 것은 시험뿐이다(`check`, `plan`은 아직 20.11절의 골격). 그래서 두 모듈에 `cfg_attr(not(test), expect(dead_code))`가 있고 이유에 행 r2를 적었다. `run`만 읽는 입력(`loader::Inputs`: 테스트 파일과 닫힘의 파일, 두 자리, 스냅숏, 사슬, 모델, 절차 파일, 목록의 프로필의 사슬, 이미지의 사실)에는 따로 같은 속성이 있고 이유에 S2-N16b를 적었다. 행 r2가 `check`, `plan`에서 적재기를 부르면 모듈의 속성은 채워지지 않아 경고가 되고 지운다. 행 r2가 지웠다(20.18절의 9). `run`만 읽는 입력의 속성은 S2-N16b가 지웠다(20.19절의 1) | 20.14절: 적재기와 `check`, `plan`은 한 꾸러미. 행으로 나눈 것은 지시다 |
| 3 | **팩 그룹의 명령 파일**(A10). 입력의 파일(테스트 파일, 닫힘, 절차 파일)의 `call` 줄이 이름 짓는 레지스트리의 그룹 명령과, 그렇게 닿은 명령 파일의 `call` 줄이 이름 짓는 그룹 명령의 파일만 `files`에 들고 `pack_groups`가 가리킨다. 처음 이름 지은 차례로 한 번씩이고, 그 차례가 계획의 파일 번호다. 이름이 한 조각이거나 `dut.`로 시작하면 팩 그룹이 아니다(`hbs_plan.md` 4.10절의 20). 닿은 명령 파일은 통째로 본다(부르지 않은 그룹의 `call`도 센다). 한 파일이 여러 그룹 명령을 정의하면 파일 하나다 | A10: "그다음 팩 그룹의 명령 파일". 어느 그룹인지 적지 않았다. `PlanInput::pack_groups`: "each pack group a call can reach". 기준 계획이 정한다: `demo_fan_limit.plan`에는 명령 파일이 없고(그 시험은 부르지 않는다) `demo_fan.plan`에는 있다 |
| 4 | **TOML 복호기에 주는 이름**(꾸러미 S2-CG 결정 27절의 7). `decode_dut_layer`에 주는 이름은 사슬의 그 파일의 `profile_name_of`이고(조상은 `extends`가 이름 지은 `<이름>.dut.toml`이므로 그 이름이다), 벤치 파일의 복호기(`decode_bench`, 3단계)도 같은 규칙으로 그 파일의 이름(`<이름>.bench.toml`의 `<이름>`)을 준다. 2단계 명령줄은 벤치 파일을 복호하지 않으므로 이 규칙의 벤치 파일 쪽을 따르는 2단계 코드는 없다(20.4절의 "TOML 복호기에 주는 이름", 꾸러미 S2-RF-N 행 r2) | 20.4절 A4: "그 파일 이름의 이름" |
| 5 | **목록의 프로필의 파일**(A8)은 `hbs_files::profile_beside(실행 프로필의 잎, 이름)`이다(`hbs_files.md` 32절). 작업공간(S2-G11)이 같은 함수를 부른다 | 꾸러미 S2-CG 결정 27절의 6 |
| 6 | **프로젝트 팩 자리를 주는 때**(꾸러미 S2-C 결정 32절의 2). `fs::metadata`가 폴더라고 답할 때, 그리고 "없음" 밖의 이유로 답하지 못할 때 준다(그때는 발견이 `Place(Unreadable)`로 그 실패를 말한다). 없거나 그 이름의 항목이 폴더가 아니면 주지 않고, 문제도 없다 | "그 폴더가 있을 때만 적재기에 준다" |
| 7 | **성공한 적재의 줄의 차례**(20.5절의 2). 계획의 파일 번호의 차례(테스트 파일마다 A10의 `files`의 차례이고, 같은 다이제스트의 파일은 처음 자리에서 한 번), 그다음 프로젝트 파일, 실행 프로필의 사슬, 목록의 프로필의 사슬(A8의 차례), 모델, 레지스트리의 문제(`Registry::problems()`의 차례). 잎 파일 안에서는 그 층의 진단, 그다음 `resolve_profile`의 진단이다. 프로젝트 파일은 20.5절의 목록에 없어 적재의 차례 자리(계획의 진단 뒤, 사슬 앞)에 두었다. `decode_project`는 값을 주는 때 경고가 없지만(오류뿐이다) 판이 바뀌어도 말없이 빠지지 않게 했다 | 20.5절의 2. 프로젝트 파일은 목록에 없다 |
| 8 | **같은 진단을 두 번 쓰지 않는다.** 앞의 목록이 같은 경로에 같은 진단을 이미 썼으면 쓰지 않는다: 같은 파일이 두 사슬에 들 때, 팩 명령 파일의 경고가 계획의 진단과 레지스트리의 `Findings`에 함께 들 때. 한 목록 안의 같은 진단 둘은 둘이다(`hbs_plan.md` 4.10절의 13: 한 번의 펼침이 낸 같은 진단 둘) | 20.5절의 2: "같은 진단을 두 번 쓰지 않는다" |
| 9 | **멈춘 적재의 줄.** 그때까지 읽은 파일의 진단(시험 파일의 스크립트 진단, 프로젝트 파일, 실행 프로필의 사슬, 모델의 차례), 레지스트리를 읽었으면(A3 뒤) 그 문제의 줄, 그다음 메시지다. 멈출 수 있는 곳은 A0~A6이라 닫힘, 목록의 프로필, 계획의 진단은 그 자리에 없다 | 20.4절: "그때까지 읽은 파일의 진단을 쓰고, 그다음 글". 레지스트리 문제의 줄은 적지 않았다. 20.12절의 9(말없이 지나가지 않는다)와 20.5절의 2의 차례를 따랐다 |
| 10 | **세는 것**(20.5절의 4). 쓴 파일의 진단 가운데 `error`나 `unresolved`가 있으면 `Loaded::findings`가 참이다. 레지스트리 문제의 줄은 팩 파일의 진단 줄(`Manifest`, `Findings`)까지 세지 않는다 | 20.5절의 4, 20.15절의 7 |
| 11 | **목록의 프로필이 읽히지 않은 때**의 진단: 그 사슬에서 읽은 파일의 진단도 쓴다. `reason`이 "위에 적었다"(`Decode`의 글)를 말할 수 있기 때문이다 | A8: "그 진단은 계획이 내고 오류로 센다" |
| 12 | 사슬의 `Toml { error: InvalidUtf8 }`(생기지 않는다: `read_profile_chain`은 UTF-8이 아닌 파일을 `NotText`로 준다)은 발췌 없는 `NotText` 행의 글이다. 그 오류는 바이트를 싣지 않아 8.2절의 UTF-8 행을 지을 수 없다 | 20.9절의 `Chain(Toml)` 행: 8.2절의 `Toml` 행 |
| 13 | **`find_project`의 거절이 닿는 길.** `std::path::absolute`의 답은 언제나 절대 경로다(`\\?\` 경로도 `Path::is_absolute`가 참이다). 그래서 적재기에서 `NotAbsolute`는 생기지 않는다. `ParentSegment`(`..`가 든 `\\?\` 경로)와 `Read`(파일 시스템이 이름으로 받지 않는 폴더 `a<b`)는 시험 파일을 읽을 수 있는 경로에서 만들 수 없어, 프로젝트를 찾는 함수(`project_of`)를 직접 부르는 시험이 본다. `AbsolutePath`는 빈 경로다 | 20.14절: `find_project`의 세 거절 |
| 14 | **사례가 없는 레지스트리 문제 행**: `Unit(DimensionTaken)`(`build`가 고른 팩마다 `with_units`에 원소 하나를 주고 고른 두 팩은 id가 같지 않다, `hbs_schema.md` 4.6절의 3)과 이 판이 모르는 갈래. 글은 `load_text`의 시험이 본다 | 20.14절: 레지스트리 문제 행마다 사례 하나 |
| 15 | import의 읽개가 닫힘에 주는 경로의 글은 `read_import`의 답의 경로다. 가져오는 파일의 경로(글) 뒤에 쓴 글을 붙인 것이라 유니코드이고 글은 손실이 없다 | A7: "File { path, file }은 경로의 글과 바이트와 다이제스트" |

시험(`src/loader_cases.rs`, `src/loader.rs`와 `src/load_text.rs`의 단위 시험. 한글과 빈칸이 든 `target\testkit` 아래 임시 폴더. 프로세스를 띄우지 않고 사용자 팩 자리를 읽지 않는다):

- `load_text::tests`: 20.9절의 행마다 손으로 다시 쓴 글. 잡는 변이: 낱말, 빈칸, 구분자, 부분의 차례, 발췌 줄과 자리, 발췌가 없는 행의 꼴.
- `loader::tests`: `ParentSegment`, `Read`, `AbsolutePath`가 그 오류와 글로 멈춘다. 잡는 변이: 다른 오류, 다른 경로, 거절을 지나침.
- `loader_cases`: 두 자리와 세대 1과 내용 다이제스트(고르지 않은 팩 빼고, 고정 넣고), 팩 폴더 없는 프로젝트와 프로젝트 없음, 없는 제품 자리, 실행 프로필의 사슬 오류(발췌 줄), 목록의 프로필(읽힘, 없음, 사슬 오류, 실행 프로필은 다시 읽지 않음, 파일마다), 프로젝트가 다른 테스트 파일(셋)과 같은 프로젝트, 복호하지 못하는 프로젝트 파일, 조상이 쓴 모델과 그 경로 글, 절차 파일과 그 경로 글, import, 팩 그룹(닿음, 닿지 않음, 닿은 그룹이 부르는 그룹), 한 번만 쓰는 진단, 이미지의 사실 여섯, 성공과 멈춤의 줄의 차례와 세는 것, A0의 차례, 레지스트리 문제 행마다 사례 하나(위 14 밖). 잡는 변이는 시험마다 적었고, 적재기에 넣어 본 변이 열다섯이 모두 잡혔다(보고서).

### 20.18 구현 꾸러미 S2-N16a가 정한 읽기 (행 r2: `check`, `plan`, 명령줄)

행 r2가 20.3절의 `check`와 `plan`, 사용법 줄, 명령 없음의 글, 20.5절, 20.6절을 쓰고 계약 행의 골격(`check`, `plan`의 `NotInThisStage`)을 없앴다. 계약의 글이 고르지 않은 자리에서 고른 읽기다. 주도 세션이 받아들였다(꾸러미 S2-C 결정 50절).

| # | 정한 것 | 계약의 글 |
|---|---|---|
| 1 | `check`와 `plan`은 `src/check.rs`다. 적재는 20.17절의 적재기 하나(`loader::load`)이고 `check`는 받은 파일 모두의 `build_run`, `plan`은 `build`다. 적재기가 진단과 레지스트리 문제의 줄을 `err`에 다 쓴 뒤 `out`에 쓴다. 두 흐름 사이의 차례는 계약이 아니다 | 20.5절의 1~3, 20.6절의 1~3 |
| 2 | 건너뛴 테스트의 줄은 `[정적 검사] 건너뜀(<이유>): <제목>`과 LF다. `<이유>`는 7.2절의 낱말(결과 줄과 같은 함수), `<제목>`은 `PlanTest::title` 그대로, 차례는 계획의 `tests()`(파일의 받은 차례, 파일 안의 차례)다. 같은 파일을 두 번 받으면 그 줄도 두 번이다 | 20.5절의 3 |
| 3 | `plan`의 `out`을 쓰지 못하면 `check`와 같다: 8.5절의 `Output` 줄을 `err`에 한 번 쓰고 코드는 그대로다 | 20.5절의 끝과 19.7절의 14. 20.6절은 적지 않았다 |
| 4 | 쓰기가 다 받은 뒤의 `flush` 실패도 쓰지 못한 것이다(같은 `Output` 줄 하나). 실행 파일의 stdout은 줄 버퍼라 실패가 `flush`에서야 드러날 수 있다 | 20.5절: "stdout에 쓰지 못하면" |
| 5 | 실행 파일은 `check`와 `plan`에도 `run`처럼 `current_exe`로 설치를 찾는다(2.1절의 2). `hbs-sim.exe`는 없어도 된다: 두 명령이 설치에서 읽는 것은 `Install::packs()`뿐이다 | 2.1절은 2~4를 `run`의 것으로 적었다 |
| 6 | 사용법 줄을 고르는 첫 인자는 글자 그대로의 `check`, `plan`, `fmt`다. 유니코드가 아닌 첫 인자, `Check` 같은 다른 철자, 첫 자리가 아닌 `check`는 `run`의 줄이다 | 20.3절: "사용법 줄은 첫 인자로 고른다" |
| 7 | `check`와 `plan`의 `--dut`는 3.3절의 값 규칙이다(`-`로 시작해도 값, 없거나 빈 글은 `Missing`, 둘째 `--dut`는 값을 보기 전에 `Repeated`). `fmt`의 `--check`도 두 명령에는 모르는 인자다. `plan`의 둘째 테스트 파일은 그 자리에서 `Repeated`다(뒤의 인자를 보기 전) | 20.3절의 표 |
| 8 | **`pair`의 계획.** `fixtures/s2/plans/pair.plan`은 테스트 파일 둘(`pair_a.hbt`, `pair_b.hbt`)의 `build_run`이다. `hbs plan`은 테스트 파일 하나를 받으므로(20.3절) 그 글을 보이지 못한다. 수용 시험은 테스트 파일 하나인 시나리오 아홉(`ex_boot`는 `ecu_a`와 `ecu_b`로)을 본다 | 부록 A 5절: "`hbs plan` prints `<id>.plan` for the scenario ids" |
| 9 | 20.17절의 2대로 두 모듈(`loader`, `load_text`)의 `cfg_attr(not(test), expect(dead_code))`를 지웠다. `run`만 읽는 입력에는 같은 속성이 남고 이유는 S2-N16b다: 구조체 `loader::Inputs`, 그리고 필드 `Loaded::inputs`(`check`와 `plan`은 그 필드를 읽지 않아 이 행이 더했다) | 20.17절의 2 |
| 10 | `run`에 준 선택의 단계 골격 줄을 쓰는 작은 함수를 `src/check.rs`에서 `src/load.rs`로 옮겼다(그것을 부르는 곳이 거기뿐이다). 동작은 그대로다. S2-N16b가 골격과 `src/load.rs`를 없앴다 | 20.11절 |
| 11 | **`find_project`의 세 거절**은 `check`와 `plan`으로 닿지 않는다: A1이 시험 파일을 먼저 읽으므로 빈 경로(`AbsolutePath`)는 `Input(Read)`로 멈추고, `ParentSegment`와 `Read`는 시험 파일을 읽을 수 있는 경로에서 만들 수 없다(20.17절의 13). 그 사례는 `loader::tests`다 | 20.14절 |
| 12 | **넘김 목록**(결정 34절의 12, 꾸러미 S2-C3 행 i3의 요청 9의 S2-N16a 몫). 바꾼 1단계와 계약 행의 시험: `tests/args`의 첫 인자 표(`check`, `plan`이 명령이 되어 `NotSupportedYet`가 아니다, 명령 없음의 철자는 그대로), `tests/binary`의 `check` 행(사용법 줄이 20.3절의 줄)과 명령 없음 행(새 글), `tests/stage_two`의 `check`·`plan` 골격 시험(지웠고 동작 시험은 `tests/check`), `src/text.rs`의 `the_stage_stub_of_contract_50_names_what_it_does_not_do`(남은 골격 `--test`, `--tag`만). 20.14절의 넘김 목록(수정 회차 F25가 더한 `tests/load`의 넷 포함)은 `run`의 적재가 바뀔 때의 것이라 S2-N16b의 몫이다: `run`을 건드리지 않은 이 꾸러미에서 그 기대는 그대로 사실이고 바꾸지 않았다 | 20.14절의 넘김 목록, 20.3절 |

시험(행 r2. 잡는 변이를 이름 붙인다. 프로세스 시험은 `hbs_testkit::supervise`의 감독기 아래에서 `hbs.exe`를 `run_bounded`로 띄운다. 파일은 한글과 공백이 든 폴더에 쓴다. 설치의 제품 팩 자리는 std 팩의 주인(`hbs_catalog`)의 fixture 글로 짓고 시뮬레이터는 두지 않는다. 사용자 팩 자리를 읽지 않는다):

- `tests/check/acceptance`(부록 A 5절, 프로세스): `hbs check`가 말뭉치 `boot.hbt`와 `cycle.hbt`(실행 프로필 `ecu_a`, 목록의 `ecu_b`)에 `.diag`의 줄마다 그 자리의 줄을 차례로 쓰고, `boot.messages`의 열 줄이 바이트로 그 가운데 있으며, 그 뒤에 사용자 자리의 줄 하나가 있고, stdout이 비고 종료 1이다. `hbs plan`이 시나리오 아홉에 `<id>.plan`을 바이트로 쓰고 종료 0이다(`demo_fan_limit`은 1). `suite`를 `ecu_a`로 검사하면 건너뛴 테스트의 줄 하나와 종료 0, `ex_boot`를 `ecu_b`로 검사하면 stdout이 비고 종료 0이다. 적재 오류는 메시지 한 줄, 빈 stdout, 종료 2다. 잡는 것: 빠지거나 두 번이거나 자리를 옮긴 진단, 다른 심각도·종류·글, 한 바이트가 다른 계획 글(파일 다이제스트, 다른 자리에서 읽은 조상이나 목록의 프로필, 빠진 import나 팩 그룹), 다른 종료 코드, 빠진 건너뜀 줄, 적재 오류 뒤의 stdout.
- `tests/check/calls`(이 프로세스에서 부른다): 건너뛴 테스트의 줄(이유 둘, 계획의 차례, 파일 둘과 두 번 받은 파일), 경고뿐인 검사의 `Clean`과 빈 stdout, `unresolved` 하나만으로 `Findings`, 모든 테스트를 건너뛴 파일의 오류도 `Findings`, 목록의 프로필(읽힘, 없음, 사슬 오류, 읽지 못한 프로필만 든 테스트의 건너뜀 줄), 프로젝트가 다른 테스트 파일의 종료 2, 레지스트리 문제(매니페스트가 없는 팩 폴더, 오류 진단이 있는 팩 파일)를 세지 않음, 적재가 멈춘 두 명령과 테스트 파일 없는 `check`(A0)의 종료 2와 빈 stdout, 오류가 있는 계획의 글도 쓰는 `plan`, 쓰지 못하는 출력(쓰기 실패와 `flush` 실패)을 한 번 말하고 코드가 그대로, 파일을 쓰지 않고 시뮬레이터 없이 도는 두 명령. 잡는 것은 시험마다 적었다.
- `tests/args`: 첫 인자 표(`check`, `plan`은 명령, `pack`, `probe`, `safe`, `engine`만 `NotSupportedYet`, `Check`와 `PLAN`은 모르는 인자), 20.3절의 행마다(순서, 같은 파일 둘, `--dut`의 값 규칙과 둘째 `--dut`, 3단계 선택 넷, `run`의 선택과 `--check`와 `-`로 시작하는 그 밖의 인자, `plan`의 둘째 파일, 첫 오류에서 멈춤), 빠진 것의 차례, 유니코드가 아닌 인자의 자리.
- `tests/binary`: 8.1절의 행에 `check`, `plan`의 사용법 오류 여섯과 그 사용법 줄, 명령 없음의 새 글, 뒤 계약의 명령(`pack`)과 `run`의 줄.
- `src/main.rs`의 단위 시험: 명령 없음의 글, 첫 인자로 고르는 사용법 줄(`Check`, 둘째 자리의 `check`, `pack`은 `run`의 줄).
- 넣어 본 변이 열여섯 가운데 열다섯이 잡혔다(꾸러미 보고). 잡히지 않은 하나(`plan`이 `build` 대신 파일 하나의 `build_run`을 부름)는 같은 것이다: `build(input)`은 `build_run(&[input])`이다(`hbs_plan.md` 4절).

### 20.19 구현 꾸러미 S2-N16b가 정한 읽기 (행 r1: `run`의 적재와 선택)

행 r1이 20.3절의 `run`, 20.4절의 A11·A12, 20.7절, 20.8절, 11.3절의 `device.open`(2단계) 행을 쓰고 1단계의 적재 길과 고정 제품 팩 목록(OD-7), `CliError::NotInThisStage`(선택의 골격)를 없앴다. 스트림을 받는 호스트(21절, 11.3절의 묶음 B 행)와 프로세스 시나리오(부록 C 3.6절)는 같은 꾸러미의 다음 행의 몫이다(행 r2가 썼다, 21.9절). 계약의 글이 고르지 않은 자리에서 고른 읽기다. 주도 세션의 확인을 받는다.

| # | 정한 것 | 계약의 글 |
|---|---|---|
| 1 | `run`은 20.4절의 적재기 하나(`loader::load`, `Tests::Run`)로 읽는다. `loader::Request`에 `run`의 `out`을 더했다: 주면 A0이 `packs()` 다음에 `out`과 `sim_host()`가 유니코드인지 보고 `out`을 절대 경로로 만들어 `Loaded::out`에 준다(`check`, `plan`은 `None`). `loader::Inputs`를 20.8절에 맞게 바꿨다: 팩 폴더마다 그 타입 파일(`PackFiles`, `build` 앞에 적재가 읽은 조각의 글), 모델의 값(사전 점검이 본다), 계획의 파일 번호마다의 경로와 글(`plan_files`). A11, A12와 20.8절의 목록은 `src/run_inputs.rs`다. `run`만 읽는 입력의 `expect(dead_code)`는 없어졌다 | 20.4절, 20.17절의 2, 결정 50절의 4 |
| 2 | **A11의 타입 파일.** 프로필의 역할마다(프로필 차례) `registry.lookup`이 `Found`인 타입 id, 처음 쓴 차례로 한 번씩. 그 파일은 `pack_of_type`의 팩이 찾아진 자리 가운데 첫째(`PackEntry::places`의 차례. 그 자리들의 바이트는 같다)의 팩 폴더에서, id와 팩 다이제스트가 그 팩과 같은 폴더의 `[[type]]` 파일 가운데 맨 위 `type` 키의 글이 그 타입 id인 것이다. 바이트는 그 조각의 글이다. `Missing`이나 `Ambiguous`인 역할은 타입 입력을 주지 않는다. 그 역할을 `uses` 줄이 부르면 그 계획은 결합의 진단으로 거부되어 시뮬레이터를 띄우지 않는다. 행 r1은 이 칸에 그것만 적었으나 `hbs_plan`은 `uses` 줄의 타입만 찾으므로, 어느 `uses` 줄도 부르지 않는 역할의 타입이 없으면 계획은 거부되지 않고 시뮬레이터가 그 타입 없이 띄워져 시작에 실패했다(검토 F5). 수정 회차부터(결정 51절의 C3) 검사를 지난 계획에서 그런 역할은 시뮬레이터를 띄우기 전에 그 역할과 타입을 이름 짓는 적재 오류다(`RoleTypeMissing`, `RoleTypeAmbiguous`, 종료 2, 실행 폴더 없음, 20.4절의 A11, 20.9절의 글) | A11: "`pack_of_type`의 팩이 있는 자리와 폴더와 조각의 `TypeFilePart::file`". 자리가 둘일 때와 조각에서 그 타입의 파일을 고르는 법은 적지 않았다 |
| 3 | **머리의 경로 글.** `inputs`마다 그 파일의 경로 글이다: 테스트와 잎 프로필은 받은 글(A0이 유니코드임을 보았다), 나머지는 적재가 읽은 경로. 유니코드가 아닌 경로는 손실 없이 담을 수 없으므로 `NotUnicode`의 적재 오류(종료 2, 실행 폴더 없음)다. 그런 경로는 유니코드가 아닌 폴더 아래의 프로젝트 팩 자리에서만 생긴다 | 13절의 12, 20.8절의 `type` 행 |
| 4 | **저장의 차례.** 입력은 머리의 `inputs` 차례로 `store_input`에 두고, 그다음 단위 입력이다. 머리는 그 뒤에 쓴다 | 20.7절의 7, 20.8절 |
| 5 | **사전 점검의 자리.** `into_runnable`이 받은 계획마다, 테스트가 없는 계획에도 사전 점검을 한다. 거절이 없을 때 테스트가 없으면 6.1절의 9번이다 | 20.7절의 8과 9의 차례 |
| 6 | **거부한 진단의 줄.** 계획의 첫 파일의 진단, 그다음 다른 파일의 진단(`Plan::foreign_diagnostics`) 가운데 심각도 `error`와 `unresolved`의 것, 각각 그 파일의 다이제스트와 그 파일 글의 자리. 1단계에는 첫 파일뿐이었다 | 6.1절의 8, `hbs_record.md` 4.2절의 "계획의 차례" |
| 7 | **사전 점검의 거절이 가리키는 줄.** `Refusal::source`의 파일 번호의 다이제스트(`Plan::files`)와 그 파일 글의 범위 시작의 위치와 범위. 없으면 자리 없이 쓴다 | 20.7절의 8, `hbs_plan.md` 6.3절 |
| 8 | **거절의 `err` 글.** 거절마다 20.9절의 한 줄이다. 8.5절의 거부 줄(`진단 <n>개`)은 쓰지 않는다: 그 `<n>`은 `refused` 줄의 진단 수이고 그 줄의 `diagnostics`는 비어 있어 "진단 0개"가 된다. 테스트를 돌리지 않았다는 마무리 줄이 따로 필요하면 그 글은 주도 세션이 정한다(새 메시지를 지어내지 않았다) | 결정 40절의 3: "거절마다 7.3절 꼴의 한 줄". 8.5절의 거부 줄과의 관계는 적지 않았다 |
| 9 | **고른 목록을 계획이 받지 않음**(`with_selected`의 `Err`, 20.7절의 9). 엔진 오류처럼 종료 4로 멈춘다: `CliError::Engine(EngineError::UnexpectedInput { detail })`와 8.4절의 그 줄, 그다음 미완 줄. 기록에는 머리뿐이다. 사전 점검은 계획의 차례의 번호를 주므로 닿지 않는 길이다 | 20.7절의 9: "8.4절의 엔진 오류처럼 종료 4로 멈춘다". 갈래는 적지 않았다 |
| 10 | **여는 역할.** `roles_to_open`은 `initialize`가 맞은 뒤에 부른다(20.7절의 11의 차례). `Err`면 아무 역할도 열지 않고 6.1절의 안전화 길로 간다: 연 역할이 없으므로 `device.safe`와 `device.close`가 없고 `shutdown`을 보낸 뒤 거두고, 8.4절의 줄과 미완 줄이다(종료 4). 여는 역할의 타입은 계획의 역할의 타입 id다 | 20.7절의 11 |
| 11 | **중단 길의 차례**(20.7절의 6.1절 안전화 행). `device.safe`는 프로필의 `safe_order`가 이름 짓는 연 역할을 그 차례로 한 번씩, 그다음 나머지 연 역할을 연 차례로 보낸다. `device.close`는 연 차례다. `safe_order`가 없으면 연 차례다(1단계 그대로) | 20.7절, 20.15절의 15, `hbs_engine.md` 16.12절 |
| 12 | **2단계의 열기 답**(11.2절의 행 j0, 11.3절의 `device.open`(2단계) 행). `src/reply.rs`의 `opened`가 역할의 타입(`DeviceType`)과 레지스트리의 단위 표를 받는다: 끝점 하나, 그 타입, 채널 정확히 하나, `per_channel = false`면 그 채널이 끝점 id, 그룹이 모두 이름, `ratings_from_wire`가 받고 모르는 멤버가 없음. 아니면 알아듣지 못함(`open_failed`)이다. 그룹과 정격은 받은 차례로 `OpenedRole`에 간다 | 11.2절, 11.3절, 결정 39절의 9 |
| 13 | **1단계 적재 길과 함께 없앤 것.** `src/load.rs`, `Install::type_files`와 `STD_TYPE_FILES`, `CliError::Registry`와 8.2절의 그 글(`Registry::new`를 부르는 곳이 없어졌다. 2단계의 같은 타입 둘은 레지스트리 문제다), `diagnostic::Shown`(1단계 적재 길의 진단 모음), `CliError::NotInThisStage`와 20.9절의 그 글, 8.1절의 `NotSupportedYet { option: "<test.hbt>" }` 글. 이 크레이트는 `hbs_files::run_input_digest`(1단계의 짧은 꼴)를 더 부르지 않는다. 그 함수는 이 꾸러미의 범위 밖(`hbs_files`)에 남았고, 꾸러미 S2-RF-N 행 r2가 없앴다(`hbs_files.md` 29절, 단계 전체 검토의 e2e-9) | 20.4절의 머리, 20.14절, AGENTS 10 |
| 14 | **기대를 바꾼 시험.** 20.14절의 넘김 목록(F25의 넷 포함)과 20.3절이 적은 `tests/args`, `tests/binary`의 `run` 행 밖에, 계약의 글이 기대를 바꾼 시험: 20.17절의 9와 20.12절의 5가 모든 2단계 실행에 쓰게 한 사용자 자리의 줄이 `tests/load`의 셋(`the_file_name_of_a_dut_profile_gives_its_name`, `a_model_path_that_leaves_the_rule_names_its_place_in_the_profile`, `a_profile_that_does_not_decode_follows_its_diagnostics`)과 `scenarios`의 stderr 기대에 더해졌다. 1단계 시나리오 아홉은 `a_<id>`로 옮겼고(20.14절), `peer_faults`의 `left-held`(결정 31절의 5, 6)와 `a_peer_faults`의 `device.safe` 답의 번호(`rpc:17`)가 바뀌었다. `session::aborted`의 엔진 오류 시험은 `roles_to_open`이 열기 전에 같은 오류로 답하므로(20.7절의 11) 역할을 열기 전의 길로 바꿨다 | 20.14절: "그 밖의 1단계 시험은 기대가 그대로다". 목록이 사용자 자리의 줄을 세지 않았다 |

시험(행 r1. 잡는 변이를 이름 붙인다. 한글과 공백이 든 `target\testkit` 아래 임시 폴더. 프로세스 없는 시험은 시뮬레이터가 없는 설치로 `run`을 이 프로세스에서 부른다: 띄우기에 닿은 실행은 머리 뒤에 `launch_failed`를 쓴다. 사용자 팩 자리를 읽지 않는다):

- `tests/headers`: 2단계의 기준 실행 열일곱(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`(`--tag pair`, 파일 둘), `demo_fan`, `demo_fan_limit`, `a_<id>` 아홉)마다 머리가 `mask_header` 뒤에 기준 기록의 첫 줄과 바이트로 같고, 실행 입력 다이제스트가 `runs.txt`의 그 블록의 값이며 그 블록이 해시한 줄이 머리의 `type` 밖의 입력과 `registry`이고, 모든 입력이 입력 저장소에 그 다이제스트로 있다. 타입 파일의 경로(제품 자리의 std 팩, 프로젝트 자리의 `demo` 팩, 프로필 차례). 고르지 않은 팩(맞지 않는 고정)이 머리를 바꾸지 않고 그 줄이 있다. `tests/headers/refusals`: 없는 이미지(자리 없는 `image-missing`, 머리에 해시 없음), 빈 이미지(`image-unreadable`과 사실의 글), 쌍둥이 항목이 없는 멤버(그 줄의 자리의 `cannot-simulate`), 쓴 그대로의 선택. 잡는 변이: 빠지거나 두 번이거나 차례가 다른 입력, 다른 파일의 바이트, 고르지 않은 팩, 빠진 단위나 사용자 자리, 버린 선택, 없는 이미지의 해시, 다른 줄의 다이제스트, 실행된 거절, 진단으로 쓴 거절, 지어낸 자리, 버린 `detail`.
- `tests/args`: `run`의 테스트 파일 여럿(받은 차례, 같은 파일 둘), `--test`와 `--tag`(값 규칙, 여러 번, 받은 차례, 이름이 아닌 태그, 유니코드가 아닌 값), 3단계 선택 넷. `tests/binary`: `run`의 넓힌 사용법 줄, `NotAName`과 빈 `--test`의 행.
- `tests/load`: 넘김 목록의 다섯(20.14절)과 위의 14. `tests/install`, `tests/surface`, `tests/exit`: 없어진 `type_files`, `Registry`, `NotInThisStage`. `tests/scenarios`: `a_<id>` 기준, 2단계 `runs.txt`의 블록.
- `src/`의 단위 시험: `loader_cases::a0_of_run_checks_its_out_after_the_product_place_and_makes_it_absolute`(20.19절의 1), `reply::tests`(12: 그룹과 정격, 채널 없는 장치의 끝점 id, 이름이 아닌 그룹과 모르는 정격), `session::aborted`(10과 11: 열기 전의 엔진 오류, `safe_order`의 차례), `load_text::tests`(20.9절의 새 행과 거절의 줄).
- 넣어 본 변이 열다섯 가운데 열넷이 잡혔다(꾸러미 보고). 잡히지 않은 하나(`roles_to_open` 대신 계획의 모든 역할을 엶)는 선택이 역할을 빼는 실행을 프로세스로 돌려야 보이고, 그 시험은 `pair`의 프로세스 시나리오(다음 행)다. 행 r3이 그 변이를 다시 넣어 보았고 `streams::pair_with_the_simulator`와 `streams::pair_with_the_replay_peer`가 잡았다(21.10절).

### 20.20 구현 꾸러미 S2-RF-N 행 r2가 정한 읽기 (정직성과 끝에서 끝)

단계 전체 검토(꾸러미 S2-R)의 honesty-1, e2e-8, e2e-5, 계약의 문제 2, 3, 4를 이 행이 닫았다. 판정은 S2-R 판정(`decisions.md`)의 것이고, 아래 자리와 꼴은 이 행의 읽기다. 주도 세션이 확인한다.

| # | 정한 것 | 근거 |
|---|---|---|
| 1 | **파일 범위의 줄**(7.1절의 2a). 테스트의 줄 뒤, 끝 상태의 줄 앞에, 준비나 정리가 잘못된 파일 범위마다 `[<단계>] 파일 <경로>: <낱말>` 한 줄. 꼴은 끝 상태의 줄(`[<단계>] 끝 상태 <역할> 채널 <채널>: <끝 상태>`)처럼 무엇에 대한 줄인지 먼저, 쌍점 뒤에 낱말이다: 테스트의 줄(`[<단계>] <판정>: <제목>`)과 섞이지 않는다. 파일 범위의 `setup_failed`도 그 줄에 든다: 파일 `setup` 안에서 포트를 잃으면 그 파일의 테스트가 기록에 없을 수 있고, 그때 파일 준비 실패를 말하는 줄은 이것뿐이다 | S2-R 판정의 honesty-1: "`hbs_cli.md` 7.1을 2단계로 넓힌다(고정 문구 `파일 준비 실패`, `정리 실패`)". 줄의 꼴은 적지 않았다 |
| 2 | **파일 준비 실패의 낱말**은 테스트의 줄에서 판정 낱말 바로 뒤, 그 테스트 자신의 `준비 실패`와 `정리 실패` 앞이다(일어난 차례: 파일 `setup`이 테스트보다 먼저다). 파일 `setup`이 실패하면 그 테스트는 돌지 않으므로 실제로는 혼자 온다 | 같은 판정. `ux.md` 3절: `준비 실패 / 파일 준비 실패 / 정리 실패` |
| 3 | 파일 범위의 `<경로>`는 머리의 `test` 입력에서 그 다이제스트의 첫 항목이다(7.3절의 `File { input }`과 같은 규칙: 같은 바이트의 두 파일은 첫 파일의 경로). 머리에 없는 다이제스트는 그 다이제스트 글이다: 기록을 다시 읽어 보이는 것이므로 기록이 주는 이름을 짓지 않고 그대로 보인다 | 7.1절: "다시 읽은 기록의 fold와 그 머리에서 나온다" |
| 4 | **설계 14장의 실행**(e2e-8). `boot.hbt`의 파일 `setup`은 `call power_up`으로 시작한다. 엔진은 파일 범위의 `enter`·`leave`에 첫 노드의 단계를 그대로 주었고, `call`의 단계는 경로가 `file/setup/call:8`이다. 그래서 그 `call`의 `enter`가 파일 범위의 경로 바로 안에 서지 않아 fold가 기록을 받지 않았다(`자리가 없는 줄(n 6)`, 종료 4). 엔진이 파일 범위의 단계를 그 부분의 첫 줄과 그 부분의 경로(`file/setup`, `file/teardown`)로 짓게 고쳤다(`hbs_engine.md` 16.25절의 11, `hbs_record.md` 16.5절의 읽기 2). 기준 기록의 파일 `setup`은 모두 동작으로 시작해 바이트가 그대로다. 계약은 바뀌지 않았다: 읽기 2가 이미 그 경로를 적었다 | 설계 14장의 2: 종료 코드는 0. S2-R 판정의 e2e-8: "실패하면 그 원인을 고치거나 보고한다" |
| 5 | e2e-8의 프로세스 시험은 설계 14장의 명령줄을 그 글 그대로(상대 경로, 프로젝트 폴더에서, `--out runs\`) 실제 `hbs-sim.exe`로 돈다. 기준 기록이 없는 실행이라 기록의 바이트는 견주지 않고 설계가 말한 것을 본다: 종료 0, 두 테스트의 `통과` 줄, 다시 읽은 기록의 모든 줄의 원천 `Source::Simulated`와 모든 시각의 시계 `ClockName::Virtual`(머리와 줄마다, 타입으로), `probe.load`의 `done`, 다시 읽은 fold의 종료 코드 | 설계 14장의 2 |
| 6 | **선택 줄**(8.5절, 계약의 문제 4)은 거절이 아니고 stderr의 `hbs:` 줄이다: stdout은 기록의 fold이고(7.1절) 선택이 고르지 않은 테스트는 기록에 없다. 쓴 선택의 값은 싣지 않는다: 머리의 `selection`이 쓴 그대로 싣는다(20.8절) | S2-R 판정: "까닭을 말하는 줄 하나를 쓴다(거절이 아니다)" |
| 7 | **진단의 수**(계약의 문제 3). `(오류 진단 <n>개, 위에 적었다)`의 판정 낱말 `오류`를 진단의 심각도 낱말 `문제`로 바꾸었다: `(문제 진단 <n>개, 위에 적었다)`(8.2절의 `Decode`, 19.8절). 세는 것(심각도 `error`인 진단)은 그대로다 | `ux.md` 3절의 진단의 낱말: 판정 축의 `오류`는 진단의 수에 쓰지 않는다 |
| 8 | **모르는 갈래의 글**(계약의 문제 2). 7.3절의 데이터와 20.9절의 레지스트리 문제는 `ux.md` 3절의 한 꼴 `이 버전이 모르는 값 <철자>`이고 철자는 그 값의 `Debug` 글이다. 레지스트리 문제의 줄은 무엇의 값인지 앞에 `레지스트리 문제: `를 둔다. 이 빌드에서 그 갈래는 만들 수 없어 아는 값으로 꼴을 보는 단위 시험이 본다 | `ux.md` 3절의 `이 버전이 모르는 값` 행 |
| 9 | 20.4절의 "TOML 복호기에 주는 이름"과 20.17절의 4는 "2단계 명령줄은 벤치 파일을 복호하지 않는다"는 한계를 적는다(e2e-5) | S2-R 판정의 e2e-5 |

시험(잡는 변이는 시험마다 적었다):

- `src/output.rs`: 파일 준비 실패의 낱말과 자리, 파일 범위의 줄(경로를 고르는 규칙, 같은 다이제스트의 프로필, 머리에 없는 다이제스트, 낱말 둘의 차례, 해제만 있는 범위는 줄 없음, 끝 상태 앞).
- `tests/streams/example`: 설계 14장의 실행(위 5), 파일 `teardown`이 실패하는 실행(종료 0, 파일 줄)과 파일 `setup`이 실패하는 실행(종료 2, 테스트마다 `파일 준비 실패`, 파일 줄), 아무것도 고르지 않는 `--test`(종료 3, 선택 줄).
- `src/diagnostic.rs`, `src/load_text.rs`, `src/text.rs`의 단위 시험: 위 7, 8, 6의 글.
- 넣어 본 변이(파일 범위의 줄을 버림, 파일 준비 실패의 낱말을 버림, 선택 줄을 쓰지 않음, 엔진의 파일 범위 단계를 첫 노드의 단계로 되돌림)는 모두 잡혔다(꾸러미 보고).

### 20.21 계약 변경 S3-CS가 바꾼 것 (사용자 팩 자리, 제품 팩 확인, 다시 낸 기준)

근거: ADR 0032 H, N 계획 OD-12 (a), OD-36 (a), T-6 (i), 꾸러미 S3-C 결정 6절의 3과 14절. 바뀐 표면은 4절(`Install::with_user_packs`, `user_packs`), 2.1절의 2와 8.5절(사용자 팩 자리를 알 수 없을 때), 20.4절의 A3(사용자 자리를 준다), 20.8절의 `packs`, 20.9절의 글(`PlaceNotRead`, `Linked`, `NotPinned`, `PackPinAmbiguous`. 수정 회차가 `Linked`의 글을 고치고 자리 자체의 `Linked`, `NotPinnedTooMany`, `PinFitUnknown`, 팩 파일의 `Linked`를 더했다)이다. 구현 포함이고 골격은 없다.

- **std 팩의 상태.** 같은 적재기(`hbs_files::load_registry`)가 제품 팩 확인(`hbs_files.md` 33절)으로 std에 `Product`를 준다. 그래서 기록 머리의 std 항목은 `{"id":"std","version":"0.3.0","digest":"sha256:c3af…dbe3c","state":"product"}`이고, 앱(`hbs_workspace`)의 레지스트리도 같은 std에 `Product`다(같은 함수).
- **사용자 팩 자리.** `hbs.exe`는 `hbs_files::AppFolders::user_packs`를 적재기에 준다. 그 자리의 팩 가운데 프로젝트가 `[pack]`으로 고정한 것만 레지스트리에 들고, 고정하지 않은 팩과 자리 안의 링크는 20.9절의 줄 하나씩이다. 그 자리가 없으면(사용자 팩을 놓지 않은 PC) 줄도 머리 항목도 없다: 1·2단계 기준은 그 PC의 답으로 다시 냈다(`fixtures/README.md` 2단계 절의 덧붙임 7).
- **시험의 앱 자료**(꾸러미 TEST-STORE. N 계획 5.3절 끝의 (2)의 기계 의존은 없어졌다). 자리를 고르는 선택, 환경 변수 읽기, 설정은 제품에 없다(T-5). 실제 `hbs.exe`를 띄우는 프로세스 시험은 감독된 작업자에서 돌고, 그 작업자의 known folder가 `target\testkit\` 아래의 사용자 폴더다(`hbs_testkit.md` 20절). 그래서 제품의 `hbs.exe`가 제품의 계산(`hbs_files::app_places`) 그대로 빈 PC 저장소와 빈 사용자 팩 자리를 받고, 그 PC를 쓰는 사람의 자료는 읽히지도 쓰이지도 않으며 시험의 답을 바꾸지 않는다. `hbs_rpc`로 환경을 적어 띄우는 시험은 `tests/support`의 `environment`를 쓴다. 시험: `app_data::the_real_hbs_has_its_store_and_its_packs_under_target`(시험이 둔 허가와 팩을 실제 `hbs.exe`가 읽는다), `app_data::only_the_support_module_writes_out_the_environment_of_an_hbs`, `fx_cli2::bench_session::the_engine_reads_the_pc_store_under_target`.
- **라이브러리 시험의 자리.** 적재를 라이브러리로 부르는 시험은 사용자 자리를 값으로 준다: 한글과 빈칸이 든 스크래치 폴더(`target\` 아래, 없는 폴더)다. 이 PC의 `%LOCALAPPDATA%\hbstudio\` 아래에는 쓰지 않는다. 예외 하나: `tests/streams/lost.rs`의 틀은 `Install::beside`(사용자 자리 없음)를 그대로 쓴다. 그 틀을 쓰는 `tests/streams/safe_order.rs`(이 꾸러미의 범위 밖)가 stderr의 줄 수에 사용자 자리의 줄을 넣어 세기 때문이다. 그 줄의 글만 `쓸 수 없음(읽지 않음)`으로 바뀌었다.

**기대를 바꾼 시험**(지시서 수용 12의 칸마다, 그리고 "계약과 접점"의 예외). 다이제스트(타입 집합 다이제스트 상수 `src/link.rs`, `src/session.rs`, `tests/scenarios/peer.rs`), std의 판·다이제스트·상태(기준 기록을 읽는 시험), 사용자 자리의 줄과 항목: `src/load_text.rs`(`PlaceNotRead`의 글과 새 줄 셋), `src/loader_cases.rs`(사용자 자리의 줄을 뺐다. `the_user_place_gives_the_packs_the_project_pins`를 더했다), `tests/check`(`mod.rs`, `acceptance.rs`, `calls.rs`), `tests/load/mod.rs`, `tests/scenarios/peer.rs`, `tests/scenarios/real.rs`, `tests/streams`(`aborted.rs`, `example.rs`, `lost.rs`, `messages.rs`, `mod.rs`, `watermark.rs`), `tests/headers/mod.rs`(배치에 스크래치 사용자 자리). 예외(이 꾸러미가 바꾸는 규칙 자체를 고정한 시험, 행 CS-a): `src/loader_cases.rs`의 `each_image_of_the_profile_has_its_fact`(원시 이진의 옛 규칙: 원시 이진은 `format = "binary"`를 선언한 이미지만이므로 `present`와 `nobase`가 그 선언을 단다. 새 규칙의 사례 `unknown`(형식을 알 수 없음), `mismatch`(선언과 내용이 다름)를 더해 여섯에서 여덟이 되었다. 앞의 여섯의 기대는 그대로다), 레지스트리를 거치는 손 타입 네 자리(`the_registry_comes_from_the_product_and_the_project_place`, `unit_type`, `cli-problem-duptype`, `a_role_no_line_names_whose_type_the_registry_does_not_find_stops_a11`의 `beta.y@1`·`@2`: `effect = "energize"`를 `"stimulate"`로. 놓는 동작의 규칙(`hbs_catalog.md` 26.2절)이 상태 쌍에 들지 않는 `energize` 동작에 `released_by`를 요구하고, 그 시험들은 효과를 보지 않는다. Step 0 2.7절, 꾸러미 S3-C 결정 4절의 3), `src/text.rs`의 엔진 거부 글(2단계의 `SafeVerbParams` 글이 안전 동작의 규칙 `SafeVerbRule`의 글로 바뀌었다). 그 밖의 기대는 바뀌지 않았다. 새 시험: `src/main.rs`의 `an_unknown_user_place_has_the_words_of_8_5`. 수정 회차(꾸러미 S3-C 결정 20절): `src/load_text.rs`의 `Linked` 글(F7), `NotPinned` 사례의 폴더 글(F5: Rust 글의 `\0`이 NUL이라 폴더 글에 역슬래시가 없었다. 역슬래시로 고쳤다), 새 글 넷의 사례.

## 21. 계약 29f: 스트림을 받는 호스트

계약 29의 단위 29f다: `hbs.exe`가 묶음 B의 효과를 요청으로 바꾸고, 받은 `device.event`와 `log`를 엔진과 `err`에 넘기고, credit을 돌려주는 규칙이다. 줄의 뜻(B1~B17, V1~V6)은 `hbs_wire.md` 17.2절과 6.1절, 엔진의 규칙은 `hbs_engine.md` 16절, 시뮬레이터 쪽은 `hbs_sim.md` 17~27절이 가진다. 응답 대응은 11.3절이다. 구현은 S2-N16b이고 묶음 B는 2단계 끝에 동결했다(계획 계약 29, `hbs_wire.md` 14.1절. 이 절이 고정하는 호스트 상수 `STREAM_CREDIT`과 credit의 차례가 그 동결에 든다). 이 계약 행이 코드에 둔 것은 상수 셋과 그 컴파일 때 단언이었다(20.11절). S2-N16b 행 r2가 이 절을 구현했다(21.9절).

### 21.1 근거

| 이 절의 내용 | 온 곳 |
|---|---|
| 효과와 입력의 행, 받기, credit, `log`, 응답 대응, 자세한 것의 낱말 | 부록 C 3.6절. 계획 계약 29의 단위 29f |
| 받기는 연결 하나와 레지스트리 하나에 대해 적는다(시뮬레이터를 띄우는 것과 묶지 않는다) | 계획 OD-71 (a) |
| `STREAM_BUDGET`은 `hbs_rpc`의 `Flow` 송신 칸 수(`FLOW_SEND_SLOTS`)를 넘지 않는다(컴파일 때 단언) | 계획 계약 29의 29f. 꾸러미 S2-C 결정 9절 행 a의 6. `hbs_rpc.md` |
| `log`: 메시지마다 한 줄, 실행마다 코드 상수까지, 그 뒤 나머지를 세는 줄 하나 | 계획 계약 29의 29f(RS-5). 부록 C OD-P-9 |
| 받는 차례: 답의 future가 준비되면 그 앞에 읽은 메시지는 모두 `Events`에 있다. 호스트가 응답과 한도를 보기 전에 받는 메시지의 수에는 코드 상수의 상한(`EVENTS_AT_ONCE`)이 있다 | 계약 29a(`hbs_rpc.md`). 결정 18절. 상한은 이 호스트(29f)의 상수이고 29a의 받는 차례는 그대로다(꾸러미 S2-C 결정 51절의 C10, 6.4절) |

### 21.2 효과와 입력 (6.5절에 더하는 행)

| 엔진의 효과 | 호스트가 보내는 것 | 엔진에 주는 입력 |
|---|---|---|
| `Subscribe { stream, role, reading }` | 그 연결의 구독이 `STREAM_BUDGET`개보다 적으면 `device.subscribe`: `device`와 `endpoint`는 그 역할을 연 답의 것, `stream`은 읽기 이름, `channel`은 연 채널, `credit`은 `STREAM_CREDIT`. 답이 `done`이면 `subscription` ↔ `stream`을 기억한다 | `Subscribed { stream, outcome, at: [지금, 지금] }`(11.3절). 이미 `STREAM_BUDGET`개면 보내지 않고 `outcome`이 `NotSent`, 자세한 것 `{kind: stream_budget}`(B8) |
| `Mark { stream }` | 그 구독의 `device.mark`. 답을 기다리는 동안 온 `device.event`는 21.3절대로 넘기고 credit을 준다(B11) | `Marked { stream, outcome, mark_seq, at: [지금, 지금] }`(11.3절) |
| `Capture { handle, body }` | `RunStore::append_attachment(handle, body)` | 없다. 쓰기 실패는 기록 줄의 쓰기 실패처럼 실행을 멈춘다(6.1절, 8.3절) |
| (효과 없음) `device.event`를 받음 | 21.3절 | `Stream { stream, batch, at }`: `at`은 그 메시지가 지닌 순간이다(아래) |
| (효과 없음) `log`를 받음 | 21.5절 | 없다 |

- 걸린 교환이 있는 동안 호스트는 연결의 사건을 온 차례로 섬긴다. 답보다 먼저 온 스트림 메시지는 그 답의 입력보다 먼저 엔진에 간다(V2, `hbs_engine.md` 16.14절): 답의 future가 준비되면 호스트는 기다리지 않고 `Events`를 비운 뒤 답을 넘긴다(계약 29a의 받는 차례, 결정 18절). 이 차례에는 상한이 있다(S2-N16b 수정 회차, 꾸러미 S2-C 결정 51절의 C10. 상한은 이 호스트의 상수이고 29a의 보장은 그대로다): 호스트는 응답과 한도를 보기 전에 받는 사건(넘긴 메시지와 답한 어댑터의 요청 포함)을 많아야 `EVENTS_AT_ONCE`개 받고, 그 뒤에는 와 있는 응답과 `sim_reply`의 한도를 본다. 답이 준비된 뒤 먼저 섬기는 사건도 한 묶음까지다. 그래서 쉬지 않고 쓰는 상대도 걸린 교환을 한도 너머로 붙잡지 못한다(6.4절, 21.9절의 8).
- 효과는 1단계처럼 목록의 차례로 하고, 걸린 교환은 언제나 하나다(`hbs_engine.md` 4.1절). 구독, 표시, 기다림의 `sim.advance`는 그 교환이다. `device.credit`은 알림이라 답을 기다리지 않는다.
- `WaitUntil`의 `sim.advance`와 그 이른 멈춤은 V5다(`hbs_wire.md` 6.1절, 11.3절).
- **`Stream`의 `at`**은 그 메시지가 지닌 순간이고 엔진 시계의 것이다(꾸러미 S2-C 결정 39절의 6, `fix.md`의 C12, `hbs_engine.md` 16.1절, `hbs_wire.md` 20.4절, `hbs_record.md` 16.5절의 읽기 1). 걸린 교환이 `sim.advance`이면 그 진행이 멈춘 순간, 곧 그 답의 `delivered_through_ns`이고(V3), 다른 교환(`device.invoke`, 구독, 장벽 따위) 아래에서는 지금이다. 지금(그 진행 앞의 순간)이 아니다: 그러면 대기 동안 온 항목의 증거 구간 [e, a]가 뒤집힌다(`hbs_engine.md` 16.4절의 E3).
  - 호스트는 그 순간을 답보다 먼저 메시지에서 읽는다. V2, V3대로 시뮬레이터는 한 `sim.advance` 아래의 메시지를 모두 그 진행이 멈춘 한 순간에 보내고, 그 순간의 마지막 메시지는 `through_ns`(시계 `virtual`)로 그 순간을 말하며(`hbs_sim.md` 27절의 H27), 나뉜 순간의 앞 메시지의 항목은 [그 순간, 그 순간]이다(V1). 그래서 `sim.advance` 아래의 `at`은 21.3절의 5가 `Understood`로 넘긴 실행 시계의 `through`가 있으면 그 시각, 없으면 실행 시계로 알아들은 항목의 `t`의 늦은 쪽 경계 가운데 가장 큰 것이다. 둘 다 없는 메시지는 V1, V2를 어긴 것이라 그 포트를 잃는다(`not_understood`와 받은 `params`의 글. 꾸러미 S2-C 결정 40절의 4, 20.16절의 9의 길 (b), 21.9절의 4).
  - `at`은 엔진 시계를 준다(`hbs_engine.md` 16.1절): 그 뒤 호스트의 지금(6.5절)은 그 시각이다. 그 진행의 답 `x`는 V5대로 그 진행의 모든 `Stream` 뒤의 `TimeReached { now: x }`다.

### 21.3 받기 (OD-71 (a))

받기는 연결 하나와 레지스트리 하나에 대해 적는다. 시뮬레이터를 띄우는 것과 상관없다. 2단계에서는 `hbs_cli`의 연결 모듈(9절) 곁에 있고, 3단계에 `hbs_link`가 어댑터를 맡으면 동작을 바꾸지 않고 옮긴다.

- **받는 분류**(`DevicePolicy::classify`. 6.4절의 1단계 분류를 대신한다). 표는 `hbs_wire::device::Method`의 `parse`와 `class()`에서 온다(부록 C 3.2.2절: "hosts build their `DevicePolicy::classify` from `Method::parse` and `class()`"). `hbs_rpc`는 응답을 분류하지 않으므로(응답은 그 요청의 future로 간다) 아래는 받은 알림과 요청이다.

  S3-C2a a2의 접점 맞춤: 이 표는 시뮬레이션 실행 연결의 표다. 묶음 C의 `tunnel.write`가 어댑터 → 호스트 Normal 알림이어도 이 연결에서는 기존 "그 밖"처럼 Lossy다. 적합성 세션은 별도 분류를 갖는다(32b). `classify`는 `DeviceEvent`인지도 명시적으로 확인하여 메서드 표의 확장이 이 세션의 큐 계약을 바꾸지 않게 한다. 기존 분류 시험의 기대와 기준 바이트는 그대로다. S3-X 범위와 판정 24절의 5에 따라 경계를 명시했다.

  | 받은 메시지 | `Intake` | 이유 |
  |---|---|---|
  | `device.event`(알림) | `Normal` | `hbs_wire.md` 17.1절의 칸("credit 안에서, B8"). 버리면 증거를 말없이 잃는다. 넘치면 `hbs_rpc`가 연결을 끝낸다(21.4절) |
  | `log`(알림) | `Lossy` | `class()`가 `Lossy`다(설계 4장 "손실 허용"). 버리면 `hbs_rpc`가 세고 8.5절의 `Dropped` 줄이 말한다 |
  | 그 밖 전부: `Method::parse`가 모르는 이름, 호스트가 보내는 쪽의 이름(`Method::direction`이 호스트에서 어댑터. `device.safe`의 `class()`인 `Urgent`도 받는 칸이 아니다), `id`가 있는 어댑터의 요청 | `Lossy` | 호스트는 그것을 세고 보일 뿐이다(아래 "그 밖의 알림", "어댑터의 요청"). 원격 측정이 아닌 것이 `Normal`의 칸을 쓰지 않는다. 부록 C 3.6절: 모르는 알림은 `log`처럼 센다. 버린 어댑터의 요청에는 답이 없고 `Dropped` 줄이 그것을 센다 |

  `Urgent`로 받는 메시지는 없다: 어댑터가 호스트에 보내는 긴급 메시지는 묶음 A와 B에 없다.
- **구독 표.** 연결마다 `subscription`(어댑터가 고른 글) ↔ (`stream`, 역할, 읽기, 남은 credit). `device.subscribe`의 `done` 답으로 한 줄이 생기고 실행 끝까지 남는다(B3). 남은 credit은 `STREAM_CREDIT`에서 시작한다.
- **`device.event`를 받으면** 차례대로:
  1. `hbs_wire::device::event_from_wire`로 읽는다(`Event`의 규칙과 오류에 항목마다 받은 글과 그 항목의 모르는 멤버를 더한 것, `hbs_wire.md` 23절). 읽히지 않으면(`hbs_wire.md` 5절의 오류) 그 포트를 더 쓰지 않는다: `Input::PortLost`, 자세한 것 `{kind: not_understood, text: <받은 params의 JSON 글>}`.
  2. `subscription`이 구독 표에 없으면 `PortLost`, `{kind: subscription_unknown, text: <그 subscription>}`(B9).
  3. 그 구독의 남은 credit이 0이면 `PortLost`, `{kind: credit_exceeded, text: <그 subscription>}`(B9). 그 메시지의 어느 것도 엔진에 가지 않고 증거가 아니다. 이 호스트에서는 이 갈래가 서지 않는다: 호스트는 메시지를 하나씩 받고, 다음 메시지를 읽기 전에 그 메시지의 credit을 돌려주므로(7), 메시지를 읽을 때 그 구독의 남은 credit은 언제나 `STREAM_CREDIT`(1)이다. 상대가 credit을 받기 전에 잇달아 보낸 메시지도 호스트가 셈한 credit 안에 든다. 그래서 credit을 넘겨 보낸 어댑터를 호스트는 알아보지 못하고, `credit_exceeded`를 내는 기준 기록과 대화록은 없다(`hbs_record.md` 16.3절의 "일곱째 step을 고친 이유"). 21.4절의 묶음은 credit을 지키는 어댑터에만 선다(꾸러미 S2-C 결정 39절의 5, `fix.md`의 C11).
  4. credit 하나를 쓴다. 항목마다: 항목 안에 모르는 멤버가 없고, `origin`과 `clock`이 이 판이 아는 철자이고, 출처가 그 읽기가 선언한 출처(상한)보다 높지 않고, `data`가 그 읽기가 선언한 필드를 정확히 하나씩 갖고, 값마다 `data_from_wire(값, 필드 타입, registry.units())`가 받으면 `ItemIn::Understood(StreamItem { values, origin, t, clock })`. 아니면 `ItemIn::Raw(<그 항목의 JSON 글 그대로>)`다(11.1절의 "알아듣지 못함"과 같은 규칙, `hbs_wire.md` 17.4절). 항목 안의 모르는 멤버와 그 글은 `event_from_wire`의 `ReceivedItem::unknown_fields`와 `text`다.
  5. `through`는 `hbs_record::LineThrough`로 넘긴다(`hbs_engine.md` 16.1절). 메시지 수준에 모르는 멤버가 없고 `clock`이 이 판이 아는 철자이면 `Understood { ns, clock }`이다(그 시계가 무엇이든, B15). 메시지 수준에 모르는 멤버가 있으면(어느 항목 안에도 없는 모르는 멤버, `ReceivedEvent::unknown_fields`. 경로의 글이 아니라 읽기가 찾은 자리로 가른다, `hbs_wire.md` 23절) 그 메시지의 항목은 모두 `Raw`이고 워터마크는 `Raw { ns, clock: <받은 clock의 글> }`이다: 알아듣지 못한 메시지의 워터마크를 믿지 않는다. `through`의 `clock`이 모르는 철자(`Known::Unrecognized`)여도 `Raw`다(B16: 다른 시계의 것처럼 쓰이지 않는다). 엔진은 `Raw`를 세지 않고 `event` 줄의 `through_raw`로 쓴다: 버리는 워터마크도 기록에 남는다(꾸러미 S2-C 결정 39절, `fix.md`의 C10, `hbs_record.md` 19.2절). S3-N4l에서 메시지 수준의 모르는 멤버 자신(이름과 값)을 ReceivedEvent → StreamBatch → StreamEvent의 unknown_fields로 보존한다. 값의 JSON 원문과 받은 차례가 그대로 기록되며 증거로 쓰지는 않는다. 묶음 B 동결의 한계 3을 닫는 작은 계약 변경이다(hbs_wire.md 23절). `through_ns`가 없는 메시지는 `None`이다.
  6. `Input::Stream { stream, batch: StreamBatch { seq, items, through }, at }`. `at`은 그 메시지가 지닌 순간이다(21.2절). 엔진이 돌려준 효과를 한다(기록 줄을 덧붙인다).
  7. 그다음 그 구독에 `device.credit { subscription, credit: 1 }`을 칸 `Flow`로 보낸다(`Connection::notify_in`). 남은 credit이 하나 는다.
- **그 밖의 알림.** `log`는 21.5절이다. 그 밖(묶음 A와 B 밖의 메서드, 묶음 A의 이름)은 8.5절의 "받은 `Message`" 줄을 21.5절의 같은 한도 안에서 쓴다. 기록에 들지 않는다.
- **어댑터의 요청**(`id`가 있는 메시지, 묶음 D): 묶음 A의 오류 객체 `unsupported`(`detail` 없음)로 답하고(`Connection::respond`), 8.5절의 "받은 `Message`" 줄을 21.5절의 한도 안에서 쓴다.
- **중단 길**(6.1절의 7번 뒤 `Store`·`Engine` 실패, 결정 5절의 safety-4, 검토 F6). 2단계의 중단 길은 교환이 걸린 채로 시작할 수 있다: 걸린 교환(`sim.advance`, `device.mark`, `device.subscribe`, `device.invoke`) 동안 받은 `device.event`의 효과나 `Capture`가 실패할 때다. 시뮬레이터는 보낼 메시지에 credit이 없으면 기다리고 그사이 온 요청을 진행 중인 요청 뒤에 답한다(V4, `hbs_sim.md` 20.1절). 그래서 호스트가 credit을 주지 않으면 걸린 교환도, 그 뒤에 쓴 `device.safe`도 답을 받지 못한다. 그때 호스트는 차례대로:
  1. 엔진에 더 넣지 않고 기록에 더 쓰지 않는다(6.1절. 꼬리가 없으므로 기록은 미완이다).
  2. 실패가 받은 `device.event`의 효과(기록 줄, `Capture`)나 엔진의 `Err`에서 났으면, 먼저 그 메시지의 구독에 credit 하나를 돌려준다(그 메시지는 7에 닿지 않았다. 돌려주지 않으면 그 구독의 다음 메시지가 영영 오지 않는다). 그다음 걸린 교환의 답을 `sim_reply`까지 기다린다(5절: 요청은 하나씩 쓴다). 기다리는 동안 연결의 사건을 온 차례로 섬긴다. `device.event`는 위의 1~3을 지나면 엔진에 넘기지 않고 그 구독에 credit 하나를 돌려준다(7). 1~3을 지나지 못한 메시지에는 credit을 주지 않고 더 하는 것이 없다. `log`와 그 밖은 21.5절과 위의 줄이다.
  3. 답이 오면(결과든 오류든 알아듣지 못함이든) 엔진에 넘기지 않고 6.1절의 안전화(`device.safe`, `device.close`, `shutdown`, 20.7절의 차례)를 한다. 그 교환들 동안 온 `device.event`도 2와 같다: 시뮬레이터는 안전화의 답 앞에도 걸린 항목을 보낸다(V2).
  4. 걸린 교환의 답이 한도 안에 오지 않으면 8.5절의 "걸린 요청에 답이 없다" 줄을 쓰고, 그 연결이 끝나거나 `device.credit`이 쓰기 전에 거절되면 8.5절의 끝내기 줄(`시뮬레이터를 끝내는 중에 연결을 잃었다`)을 쓴다. 어느 쪽이든 요청을 더 보내지 않고, 연 채널마다 `알 수 없음` 줄을 쓴다(6.1절의 "한도 안에 응답이 없던 요청"). 답이 한도 안에 오지 않는 갈래는 단위 시험 `session::aborted::an_outstanding_exchange_that_is_not_answered_stops_the_safing`가 본다(그 멈춤만 한도에 닿고 실제 시간을 기다리지 않는다, 꾸러미 S2-RF-N 행 r3, 단계 전체 검토의 tests-5, 21.12절의 2). 1의 credit이 쓰기 전에 거절된 갈래는 단위 시험 `session::aborted::a_credit_refused_on_the_abort_path_sends_nothing_more`가 본다(연결의 끝 신호를 기다린 뒤 `Host::abort`: 끝내기 줄 한 번, 안전화 요청 없음, 연 채널마다 `알 수 없음`, 꾸러미 S2-RF-N 행 r1, 단계 전체 검토의 safety-3). 걸린 교환을 기다리는 동안 받은 메시지의 credit이 거절되는 갈래(`Host::settled`)는 연결이 끝난 때에는 그 교환의 답이 없어지는 끝과 같은 줄을 내므로 프로세스 시험이 가르지 못하고, 살아 있는 연결의 `Flow` 차선이 찬 때는 계약의 문제 11(3단계 안전 관문 목록, 묶음 B 동결의 이름 붙인 한계 6, `hbs_wire.md` 14.1절)이다.

  받은 메시지가 포트를 잃게 한 뒤 엔진이 끝나기 전에 실행이 실패해도(포트를 잃은 줄의 저장 실패 같은 것) 중단 길은 그 메시지가 남긴 걸린 교환과, 그 메시지가 돌려받지 못한 credit을 지닌 채로 시작한다: 위의 2~4와 같다. 중단 길에서 안전화가 먼저다(S2-N16b 수정 회차, 꾸러미 S2-C 결정 51절의 C9 (b), 21.9절의 13).

  중단 길에서 받은 메시지는 기록에도 `err`에도 없다(6.1절의 `device.safe`의 응답처럼 기록은 더 받지 않는다). 이 길의 credit은 B8의 "엔진에 넘기고 덧붙인 뒤"가 설 수 없는 때의 것이고, 받은 메시지의 수를 credit 안에 묶는 것(B6)은 같다. 그래도 한도 안에 답하지 않는 어댑터에는 안전화가 닿지 않고 연 채널마다 `알 수 없음`이 보인다(1단계와 같은 한계).
- 받기는 레지스트리의 선언(읽기의 필드, 타입, 출처 상한, 단위 표)만 쓴다. 시뮬레이터인지 벤치 어댑터인지 보지 않는다. 워터마크를 엔진 시계로 옮기는 것은 계약 32다(`hbs_wire.md` 17.2절의 B16. 묶음 B 동결의 이름 붙인 한계 2, 같은 문서 14.1절).

### 21.4 credit과 구독의 상한

| 상수 | 값 | 이유 |
|---|---|---|
| `STREAM_CREDIT` | 1 | 스트림마다 날아가는 메시지가 하나라서 호스트의 k번째 줄이 그 앞에 받은 줄의 함수가 되고, 한 세션의 끼어듦이 하나로 정해져 대화록이 그것을 고정한다(`hbs_wire.md` 17.1절). 한 순간에 메시지가 여럿인 스트림은 credit 줄 하나씩 기다리고, 가상 시계에서는 시간이 들지 않는다 |
| `STREAM_BUDGET` | 8 | credit 줄은 `hbs_rpc`의 `Flow` 칸으로 가고 그 칸은 `FLOW_SEND_SLOTS`(8)개다. 스트림마다 기다리는 credit 줄이 많아야 하나이므로 칸이 차지 않는다. 그리고 모든 스트림이 credit 안에서 날릴 수 있는 메시지(`STREAM_BUDGET × STREAM_CREDIT` = 8)가 연결의 받는 큐(`EVENT_CAPACITY` = 16)보다 작다. 둘은 `src/limits.rs`가 컴파일 때 단언한다. 둘째 단언이 보이는 것과 보이지 않는 것은 아래에 적었다 |

- **둘째 단언이 보이는 것.** credit을 지키는 어댑터의 스트림 메시지만으로는 받는 큐가 차지 않는다. 그것뿐이다.
- **보이지 않는 것(이 판의 보장이 아니다).** "원격 측정이 `device.safe`를 싣는 연결을 넘치게 하지 못한다"(설계 4장, `hbs_wire.md` 17.2절의 B8)는 `hbs_rpc`의 받는 규칙 아래에서 서지 않는다:
  - 받는 큐에는 호스트가 비우지 못하는 동안(기록 줄을 덧붙이는 동안 같은 때) 온 손실 허용 항목(`log`, 메시지가 아닌 줄)과 stderr 조각도 든다. `hbs_rpc`는 손실 허용 항목을 빈 칸이 여유 칸 수 이상일 때 받으므로 빈 큐에 `EVENT_CAPACITY - 여유 칸 수 + 1`개(지금의 값으로 9개)까지 들고, stderr 조각은 큐에 15개보다 적게 있을 때 받는다(`hbs_rpc.md` "받는 쪽 분류"). 그 칸이 찬 큐에서 credit 안의 `device.event`(`Normal`)는 꽉 찬 큐를 만날 수 있고, 그러면 `hbs_rpc`가 그 연결(`device.safe`를 싣는 연결)을 끝낸다(`QueueFull`). 예: 손실 허용 항목 9개가 든 큐에 구독 여덟의 메시지가 하나씩 오면 여덟째가 꽉 찬 큐를 만난다.
  - 호스트는 credit을 넘겨 보낸 어댑터를 알아보지 못한다(21.3절의 3).
  - `hbs_rpc`는 여유 칸 수와 stderr의 규칙을 상수로 내지 않으므로 이 크레이트는 그 합을 컴파일 때 단언할 수 없다.
  - 이 보장은 3단계 안전 관문의 항목이다(꾸러미 S2-C 결정 39절의 5, `fix.md`의 C11, 54절의 1). 시뮬레이션 실행(2단계)에는 장비가 없다. 묶음 B 동결의 이름 붙인 한계 6이다(`hbs_wire.md` 14.1절).

- credit은 메시지를 센다(B6). 호스트는 메시지 하나를 엔진에 넘기고 그 기록 줄이 덧붙여진 뒤에 credit 하나를 돌려준다(B8, 21.3절의 7).
- `device.credit`이 보내기 전에 거절되면(연결이 끝났거나 `Flow` 칸이 찼다) 그 스트림은 영영 멈추므로 포트를 잃은 것이다: `PortLost`, 자세한 것은 6.5절의 규칙(살아 있는 연결이면 `transport`, 끝난 연결이면 그 끝 이유).
- 구독은 실행 끝까지 남고 끝내는 메시지가 없다(B3). `device.close`가 그 장치의 구독을 끝낸다.

### 21.5 `log`과 실행의 줄

- `log` 메시지 하나에 `err`의 줄 하나: `hbs: 시뮬레이터 log <level>: <text>`. `<level>`은 받은 철자 그대로(`error`, `warn`, `info`, `debug`, 그리고 이 판이 모르는 철자도 그대로, `Known`), `<text>`의 CR과 LF는 그 글자의 제어 문자 그림(U+240D, U+240A)으로 쓴다(한 메시지가 한 줄이다, `hbs_sim.md` 24절의 stderr 규칙과 같다).
- 실행마다 `LOG_LINES_MAX`(100)개까지 쓴다. 21.3절의 "그 밖의 알림"과 "어댑터의 요청"의 줄도 같은 수에 든다. 넘는 것은 세기만 하고, 실행의 끝(6.6절의 4 뒤)에 그 수가 0보다 크면 한 줄 `hbs: 시뮬레이터의 메시지 <n>개를 더 받았다. 쓰지 않았다`를 쓴다.
- `log`는 기록(`run.jsonl`)에 들지 않는다: 손실 허용인 입력이 같은 실행의 기록을 다르게 만들면 안 된다(OD-P-9). 판정과 종료 코드를 바꾸지 않는다.
- `log`로 읽히지 않는 `log`(멤버가 없거나 타입이 다르다)는 "받은 `Message`" 줄이다.
- 모르는 멤버가 든 `log`도 `log`로 읽고 그 줄을 쓴다. 모르는 멤버는 줄에 싣지 않는다: `log`는 손실 허용이고 기록 밖이다(`src/intake.rs`의 단위 시험이 묶음 B `variants.lines`의 41줄로 본다).

| 상수 | 값 | 이유 |
|---|---|---|
| `LOG_LINES_MAX` | 100 | `log`는 설계가 손실을 허용한 입력이고 기록에 들지 않는다. 말 많은 어댑터가 실행의 다른 메시지를 묻지 못하게 하고, 어댑터가 한 실행에 대해 말하는 것을 읽기에 백 줄이면 넉넉하다. 나머지는 수로 보인다 |

### 21.6 자세한 것의 낱말

| `kind` | 줄 | 때 | `text` | 8.5절의 `<까닭>` |
|---|---|---|---|---|
| `credit_exceeded` | `fault` `port_lost` | credit이 없는 구독의 `device.event`(B9). 이 호스트에서는 서지 않는다(21.3절의 3) | 그 `subscription` | `credit 없이 보낸 메시지: <text>` |
| `subscription_unknown` | `fault` `port_lost` | 모르는 구독의 `device.event`(B9) | 그 `subscription`. 그 글이 비면 그 `fault` 줄은 기록할 수 없다(빈 `text`는 거절된다, `hbs_wire.md` 8절. 종료 4): 묶음 B 동결의 이름 붙인 한계 5, 닫는 것은 3단계 기록 계약(꾸러미 S2-C 결정 51절, `hbs_wire.md` 14.1절) | `모르는 구독의 메시지: <text>` |
| `stream_budget` | `subscribe`(`not_sent`) | 구독이 이미 `STREAM_BUDGET`개라 보내지 않았다(B8) | 없음 | (기록의 줄이다. `err`의 줄이 아니다) |

- 앞의 둘은 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 목록에, 셋째는 그 절의 첫 표(호출과 교환의 줄)에 있다(꾸러미 S2-C3 행 j0이 더했다, 꾸러미 S2-C 결정 34절의 10). 그래서 6.5절의 "그 목록 밖의 낱말을 쓰지 않는다"와 이 표가 맞는다.
- 21.3절의 1(읽히지 않는 `device.event`)은 있는 낱말 `not_understood`다.

### 21.7 이 판과 S2-N16b가 닫은 것

- 계약 행의 판에서 엔진은 스트림이 있는 계획에 `NotInThisStage`로 답했다. 그 골격은 S2-N14가 없앴고(`hbs_engine.md` 16.2절), 엔진은 `Subscribe`, `Mark`, `Capture`를 낸다. S2-N16b 행 r2가 `src/session.rs`의 효과 `match`에 그 셋을 21.2절대로 쓰고, 받은 `device.event`를 `Input::Stream`으로 넘긴다(21.9절). 1단계의 세션에는 묶음 B의 메시지가 없다.
- S2-N16b가 닫는 것: 21.2~21.6절과 11.3절. 부록 C 3.6절의 수용(20.14절). `peer_faults`처럼 재생 상대로: 모르는 구독(`stream_faults`의 일곱째 step `Unknown subscription`, `hbs_wire.md` 20.5절의 7), 알아듣지 못한 항목, 메시지 수준의 모르는 멤버, 모르는 시계의 워터마크, `log`의 상한과 세는 줄, 어댑터의 요청에 `unsupported`, `STREAM_BUDGET`을 넘는 구독(프로세스 없는 시험이나 그 사례의 테스트 파일), 21.3절의 받는 분류, 걸린 교환이 있는 중단 길(21.3절). credit 없는 메시지(`credit_exceeded`)는 이 호스트에서 서지 않으므로(21.3절의 3) 기준이 없다: 행 j1이 `stream_faults`의 그 step을 모르는 구독으로 바꿨다(`hbs_record.md` 16.3절). `stream_faults`의 각본(재생 상대의 대본)과 그 끝(마지막 `sim.advance`에 답이 없고, 호스트는 줄을 더 쓰지 않는다)은 `hbs_wire.md` 20.5절이다.
- **재생 상대가 아니라 단위 시험으로 덮은 둘**(S2-N16b 수정 회차, 꾸러미 S2-C 결정 51절의 C11). 위 목록의 "메시지 수준의 모르는 멤버"와 "모르는 시계의 워터마크"에는 기준이 없다: `through_raw`를 지닌 기준 기록도, 그런 메시지를 보내는 재생 대본도 없다(`stream_faults`의 셋째 step은 아는 시계 `adapter`다). 결정 40절의 6은 앞의 것을 2단계에서 닿지 않는 한계로 정했다. 그래서 S2-N16b는 그 둘을 프로세스 없는 단위 시험으로 덮었다: `src/intake.rs`의 `a_member_unknown_at_message_level_or_an_unknown_clock_keeps_the_watermark_raw`가 묶음 B `variants.lines`의 33~35, 41줄로 그 메시지의 항목이 모두 원문이고 워터마크가 `LineThrough::Raw`인 것을 본다. 그 워터마크가 `hbs.exe`를 거쳐 기록의 `through_raw`에 이르는 것은 이 크레이트의 어느 시험도 보지 않는다. 재생 상대로 보려면 그런 메시지의 기준 기록과 대본이 먼저 있어야 한다(계약의 일). 꾸러미 S2-AN이 기준 대화록에서 값을 바꾼 대본으로 그 길을 덮었다(21.13절).

### 21.8 계획의 글자보다 더 정한 것 (단위 29f)

| # | 정한 것 | 계획과 부록이 말한 것 |
|---|---|---|
| 1 | 읽히지 않는 `device.event`는 포트를 잃은 것이다(`not_understood`) | 부록 C 3.6절은 읽힌 메시지의 항목만 적었다. B9처럼 그 구독의 이어짐을 믿을 수 없다 |
| 2 | 메시지 수준의 모르는 멤버와 모르는 시계의 워터마크는 워터마크로 넘기지 않고 `LineThrough::Raw`로 넘긴다: 엔진은 세지 않고 기록에 `through_raw`로 남긴다(21.3절의 5, 수정 회차의 행 r3) | `hbs_wire.md` 17.4절: 모르는 멤버가 든 메시지는 그 항목이 알아듣지 못함. 워터마크는 B16 "recorded and not used". 결정 39절(`fix.md`의 C10): 버리는 워터마크는 기록에 남는다. 행 i3은 넘기지 않았고 그 워터마크는 기록에 흔적이 없었다(검토의 계약의 문제 10) |
| 3 | `credit_exceeded`와 `subscription_unknown`의 `text`는 그 `subscription`이다 | 부록 C는 낱말만 적었다 |
| 4 | `device.credit`의 보내기 전 거절은 포트를 잃은 것이다 | 부록 C에 없다. credit 없는 스트림은 영영 멈춘다 |
| 5 | `log`와 그 밖의 알림과 어댑터의 요청은 한 한도(`LOG_LINES_MAX`)를 함께 쓰고, 세는 줄은 실행의 끝에 한 번이다. `log`의 줄의 꼴 | 계획: "one stderr line per message up to a per-run code constant, then one line that counts the rest". 부록 C: 모르는 알림은 `log`처럼 센다 |
| 6 | `STREAM_BUDGET × STREAM_CREDIT < EVENT_CAPACITY`도 컴파일 때 단언한다. 그 단언은 credit을 지키는 어댑터의 스트림 메시지만으로 받는 큐가 차지 않는다는 것만 보인다. 손실 허용 항목과 stderr 조각이 함께 든 큐는 묶지 않고, 원격 측정이 안전 연결을 넘치게 하지 못한다는 보장은 3단계 안전 관문의 항목이다(21.4절, 수정 회차) | 계획은 `FLOW_SEND_SLOTS`와의 단언만 적었다. `hbs_wire.md` 17.2절의 B8이 이유로 든 받는 큐를 같이 묶는다. 검토 F5: 행 i3은 이 단언이 "원격 측정이 큐를 채우지 못한다"를 보인다고 적었으나 `hbs_rpc`의 받는 규칙(손실 허용 항목 9개, stderr 조각 15개까지) 아래에서 서지 않는다. 결정 39절의 5(`fix.md`의 C11) |
| 7 | `LOG_LINES_MAX` = 100 | 계획: 코드 상수. 값은 정하지 않았다 |
| 8 | 받는 분류: `device.event`는 `Normal`, 그 밖(`log`, 모르는 이름, 호스트 쪽 이름, 어댑터의 요청)은 `Lossy`(21.3절, 수정 회차) | 부록 C 3.2.2절: 분류는 `Method::parse`와 `class()`에서. `hbs_wire.md` 17.1절의 칸. 부록 C 3.6절: 모르는 알림은 `log`처럼 센다. 검토 F4: 6.4절은 1단계 글(모두 `Lossy`) 그대로였다 |
| 9 | 걸린 교환이 있는 중단 길에서는 걸린 답과 안전화의 답을 기다리는 동안 받은 `device.event`를 엔진에 넘기지 않고 credit을 돌려준다(21.3절의 "중단 길", 수정 회차) | 검토 F6: 시뮬레이터는 credit을 기다리는 동안 걸린 교환에 답하지 않고 그 뒤의 `device.safe`를 그 답 뒤에 처리한다(V4). 6.1절, 20.7절, 21절에 그 길이 없었다. 결정 5절의 safety-4(중단 길의 안전화) |
| 10 | `Stream::at`은 그 메시지가 지닌 순간이고, `sim.advance` 아래에서는 메시지의 실행 시계 `through`나 항목의 `t`에서 읽는다(21.2절, 수정 회차) | 결정 39절의 6(`fix.md`의 C12): "지금"이 아니다. `hbs_wire.md` 20.4절, `hbs_record.md` 16.5절의 읽기 1. 둘 다 없는 메시지는 포트를 잃는다(결정 40절의 4, 20.16절의 9의 길 (b), 21.9절의 4) |

### 21.9 구현 꾸러미 S2-N16b가 정한 읽기 (행 r2: 스트림을 받는 호스트)

행 r2가 21.2~21.6절, 11.3절의 묶음 B 행(`device.subscribe`, `device.mark`, 구독이 있는 세션의 `sim.advance`), 6.4절의 받는 분류, 21.3절의 중단 길, 8.3절의 첨부 이름의 글을 썼다. 11.3절의 `device.open`(2단계) 행과 20.9절의 사전 점검 거절의 줄은 행 r1이 썼다(20.19절의 8, 12). 계약의 글이 고르지 않은 자리에서 고른 읽기다. 주도 세션이 확인했다(S2-C 결정 57절).

| # | 정한 것 | 계약의 글 |
|---|---|---|
| 1 | **모듈.** 받기는 `src/intake.rs`다: 받는 분류(`classify`), 받은 메시지의 갈래(`device.event`, `log`, 어댑터의 요청, 그 밖), 연결의 구독 표(`Subscriptions`), 21.3절의 1~5(`take`)와 중단 길의 1~3(`passed`). 연결, 메서드 이름의 요청, 띄우기를 이름으로 부르지 않는다(9절의 시험 `link`가 본다). `src/link.rs`는 요청 하나를 한 번 쓰고(`Exchange`), 그 답을 기다리며 사건을 온 차례로 섬긴다(`next`): `device.event`는 부른 쪽에 주고, `log`와 그 밖의 메시지와 어댑터의 요청의 줄을 쓰며 요청에는 `unsupported`로 답한다. `device.credit`도 그 모듈이 보낸다. `src/session.rs`가 효과를 교환으로 바꾸고 받은 메시지를 엔진에 넘긴다(`Drive`) | 21.3절: "받기는 연결 하나와 레지스트리 하나에 대해 적는다 … 연결 모듈(9절) 곁에 있고" |
| 2 | **원문 항목의 글.** `ItemIn::Raw`의 글은 `hbs_wire::device::event_from_wire`가 주는 그 항목의 받은 글(`ReceivedItem::text`)이고, 모르는 멤버가 어느 항목의 것인지 메시지의 것인지도 그 함수가 가른다(`hbs_wire.md` 23절). `src/intake.rs`는 전송 필드 이름을 글로 쓰지 않는다. 행 r2의 판은 `hbs_wire`가 항목을 타입 있는 꼴로만 주어, 받은 `params`의 항목 멤버(`items`)를 손으로 나누고 모르는 멤버를 경로의 머리(`items.`)로 갈랐다(꾸러미 S2-RF-N 행 r3이 바꿨다, 21.12절의 1) | 21.3절의 4: "그 항목의 JSON 글 그대로". 그 글을 주는 표면이 계약 29b에 없었다. 단계 전체 검토의 arch-1과 계약의 문제 14의 판정: 표면을 `hbs_wire`가 준다 |
| 3 | **받은 메시지로 포트를 잃을 때 걸려 있던 교환.** `sim.advance` 아래면 `Outstanding::None`(대기에는 줄이 없다, `hbs_engine.md` 5.8절, 16.29절의 4). 그 밖의 교환(`device.invoke`, `device.safe_plan`, `device.safe`, 구독, 장벽)이면 `Outstanding::Written(ReplyLost)`: 요청은 쓰였고 그 답은 받지 않는다. 엔진은 그 교환의 줄을 `unknown`, `{kind: reply_lost}`로 쓴다. **수정 회차(결정 51절의 C9 (a))에서 바꾸지 않았다**: 결정은 이 교환을 `reply_lost`("연결이 응답 전에 끝남", 6.5절, 11.1절)로 적지 않고 기존의 맞는 낱말을 쓰라고 했으나 그런 낱말이 없다. 쓴 요청의 원인으로 엔진이 받는 것은 `ReplyLost`와 `Deadline` 둘뿐이고(엔진의 `PortLost` 처리는 그 밖의 `Written`을 받지 않아 그 글이 "내부 결함"이 된다), `deadline`은 호스트의 한도가 지난 것이다. `hbs_record.md` 5.4절은 `reply_lost`를 "쓴 요청의 답을 잃음"으로 적어 이 교환을 덮지만 6.5절과 11.1절의 뜻과 어긋난다. 새 낱말은 기록 계약의 일이라 주도 세션에 넘겼다(수정 회차의 보고). 결정 51절의 끝 문단이 3단계 기록 계약의 목록에 넣었다: 묶음 B 동결의 이름 붙인 한계 4다(`hbs_wire.md` 14.1절). 교환을 잃은 실제 이유는 같은 순간의 `fault` 줄의 자세한 것에 있다 | 부록 C B9: "outstanding as it was". `Written`의 원인은 적지 않았다 |
| 4 | **`sim.advance` 아래의 순간.** `sim.advance { to_ns }` 아래에서 메시지의 실행 시계의 순간(21.2절)이 호스트의 지금보다 이르거나 `to_ns`보다 늦으면, 그 순간이 없는 메시지처럼 포트를 잃은 것이다(`not_understood`와 받은 `params`의 글): V1~V3을 지키는 시뮬레이터는 그 진행이 멈춘 한 순간 `x`(`now < x ≤ to_ns`, V3, V5)에 보낸다. 그 메시지는 엔진에 넘기지 않고 기록에 들지 않으며 credit을 돌려받지 않는다. 그 진행의 답 `x`도 V5의 조건에 더해 그 진행 아래에서 넘긴 메시지의 순간보다 이르지 않아야 한다. 이른 쪽은 엔진 시계가 뒤로 가지 않게 한다(`hbs_engine.md` 4.2절, 16.3절): 그런 시각을 엔진에 주면 엔진은 받지 않고 그 글이 "내부 결함"이 된다. 늦은 쪽은 엔진 시계가 그 진행의 목표를 지나 그 항목이 증거로 판정되는 것을 막는다: 그 뒤의 답 `x ≤ to_ns < now`가 포트를 잃게 하더라도 그 앞에 쓴 `event` 줄과 판정 줄은 기록에 남았을 것이다(수정 회차, 결정 51절의 C8, 검토 F3) | 결정 40절의 4는 순간이 없는 메시지만 적었다. V5: "`now < x ≤ at`". 결정 51절의 C8: `to_ns`보다 늦은 순간도 V1·V2를 어긴 것이다 |
| 5 | **엔진이 받지 않는 때의 `device.event`.** 엔진이 돌기 전(`initialize`, 역할의 열기, `open_failed` 뒤의 닫기), `Finished(Completed)` 뒤의 닫기와 `shutdown`, 중단 길의 교환에서는 21.3절의 중단 길 2대로다: 1~3을 지나면 엔진에 넘기지 않고 credit을 돌려주고, 아니면 credit을 주지 않는다. 엔진이 돌기 전에는 구독이 없으므로 모두 1(읽히지 않음)이나 2(모르는 구독)를 지나지 못한다. 중단 길이 아닌 때(엔진이 돌기 전과 `Completed` 뒤) 1~3을 지나지 못한 메시지는 말없이 버리지 않는다: 검사마다 그 수를 세어 세션의 끝(6.6절의 4와 21.5절의 세는 줄 뒤)에 8.5절의 한 줄로 쓴다. 기록에는 쓰지 않는다: 엔진이 돌지 않는다(수정 회차, 결정 51절의 C7). 중단 길의 것은 21.3절대로 기록에도 `err`에도 없다. 6.6절의 4의 끝(거두기 뒤)에 남은 것은 넘기지도 말하지도 않는다: 입력은 닫혔고 기록은 끝났다 | 21.3절은 엔진이 도는 동안과 중단 길만 적었다. 결정 51절의 C7: 그 수와 까닭을 `err`에 한 줄로 |
| 6 | **어댑터의 요청에 답하는 바이트.** 묶음 A의 오류 객체 `unsupported`(`code` 5, `message` `unsupported`, `data` `{kind: unsupported}`, `detail` 없음)를 그 요청의 `id`로 `Connection::respond`가 쓴다. 그 줄은 21.5절의 한도에 든다(넘으면 세기만 하고 답은 한다). 답이 연결이 살아 있는데 쓰기 전에 거절되면(`Closed`가 아닌 거절, 곧 보내기 칸이 찼다) 말없이 잃지 않는다: 그 수를 세어 세션의 끝에 8.5절의 한 줄로 쓴다(수정 회차, 결정 51절의 C12). `Closed` 거절은 세지 않는다: 연결의 끝은 걸린 교환이 만난다. 그 답은 실행의 일부가 아니고 기록에 들지 않는다 | 21.3절: "`unsupported`(`detail` 없음)로 답하고". 거절은 적지 않았다(주도 세션에 요청, 결정 51절의 C12가 답했다) |
| 7 | **`LOG_LINES_MAX`가 세는 줄**은 `log`의 줄, 그 밖의 알림과 어댑터의 요청의 "받은 `Message`" 줄이다. 형식 위반, 버림, stderr의 줄은 세지 않는다. 세는 줄은 6.6절의 4(거두기와 `sim_not_exited`) 뒤, 꼬리 앞에 쓴다. 중단 길에서도 거두기 뒤이고 실패의 메시지 앞이다. 그 뒤에 이 순서로 5와 6의 세는 줄을 쓴다(수정 회차). 어느 줄이든 그 수가 0이면 쓰지 않는다 | 21.5절: "실행의 끝(6.6절의 4 뒤)에" |
| 8 | **답 하나의 한도.** `sim_reply`는 요청을 쓴 때부터 잰다: 그사이 온 스트림 메시지가 한도를 늘리지 않는다. 답의 future가 준비되면 그때 와 있는 사건(답보다 먼저 쓴 것 전부, 계약 29a)을 한 묶음(`EVENTS_AT_ONCE`)까지 먼저 섬기고 답을 넘긴다. **받는 메시지의 상한**(수정 회차, 결정 51절의 C10): 응답과 한도를 보기 전에 받는 사건은 많아야 한 묶음이고, 부른 쪽에 넘긴 `device.event`와 답한 어댑터의 요청도 그 수에 든다. 그 수는 교환마다 세어 `next`를 몇 번 부르든 이어진다. 한 묶음을 받으면 다음 사건을 받기 전에 와 있는 응답을 보고, 없으면 한도를 본다. 그래서 메시지가 아무리 이어져도 걸린 교환은 한도 안에 끝나거나 한도로 끝난다: 한도가 지난 뒤 넘기는 메시지는 많아야 한 묶음, 와 있는 응답을 넘기기 전에 넘기는 메시지는 많아야 두 묶음(응답을 보기 전과 본 뒤)이다(6.4절) | 5절: "응답 하나를 기다리는 한도". 21.2절: "Events를 비운 뒤 답을 넘긴다". 결정 51절의 C10: 29a의 차례와 "한 묶음 뒤에 답과 한도를 본다"가 함께 서려면 받는 메시지의 수에도 상한이 있다 |
| 9 | **`device.credit`.** `credit`은 `STREAM_CREDIT`(1)이고 칸은 `Method::class`가 주는 `Flow`다. 구독 표의 남은 credit은 그 알림이 보내기 전에 거절되지 않았을 때 오른다 | 21.3절의 7 |
| 10 | **구독의 항목을 읽는 선언.** `Subscribe { reading }`이 그 타입의 사건 읽기면 그 읽기, 스트림이면 그 스트림의 `records`가 이름 짓는 읽기다. `records`가 없는 스트림의 항목은 모두 원문이다 | `hbs_engine.md` 16.1절의 `StreamItem` |
| 11 | **첨부의 저장 오류.** 기록 줄의 저장 오류처럼 실행을 멈추고, 그 글은 안전화 뒤에 쓴다(6.1절). 잡기의 이름이 장치 이름이면 8.3절의 새 행이다(결정 46절의 2). `<기록>`은 첨부 파일이다(8.3절) | 21.2절의 `Capture` 행 |
| 12 | **바꾼 시험의 기대**(20.14절의 넘김 밖, 계약의 글이 바꾼 것). `tests/scenarios/peer.rs`의 `aborted`(시험 셋이 쓴다): 상대가 스스로 보내는 메시지는 요청(`id` `rpc:1`)이라 21.3절대로 호스트가 `unsupported`로 답한다. 대본이 그 답을 호스트의 셋째 줄로 지닌다(바이트는 `a_sim_faults`의 `unsupported` 답에 그 `id`). `src/peer.rs`의 시험: 쏟아지는 요청의 줄이 21.5절의 한도에 들어, 말한 것과 버린 것에 한도 뒤에 센 수(`Ended::unsaid`)를 더한다. `src/link.rs`의 시험: `reply::advanced`가 진행(`Advance`)을 받는다(V5), 기다림의 시험이 새 꼴(`Got`, `Said`)을 쓴다 | 20.14절: "그 밖의 1단계 시험은 기대가 그대로다" |
| 13 | **받은 메시지로 포트를 잃은 뒤 실행이 실패할 때**(수정 회차, 결정 51절의 C9 (b), 검토 F4). 받은 메시지가 포트를 잃게 하면(3, 4, 21.3절의 1~3, `device.credit`의 거절) 호스트는 걸린 교환을 버리지 않고 쥐며, 그 메시지가 credit을 쓰고 돌려받지 못했으면(넘기지 않은 메시지, credit의 거절) 그 구독도 쥔다. 엔진이 `PortLost`를 받고 끝나면(`Finished(PortLost)`) 그대로 놓고 요청을 더 보내지 않는다(6.6절의 2). 그 앞에 실행이 실패하면(포트를 잃은 줄의 저장 실패, 엔진의 `Err`) 그 둘을 21.3절의 중단 길에 넘긴다: 먼저 그 credit을 돌려주고, 걸린 교환의 답을 `sim_reply`까지 기다린 뒤, 저장한 안전 계획의 차례로 `device.safe`를 보낸다(20.7절). 중단 길에서 안전화가 먼저다: 기록이 실패해도 안전화를 보내고, 그 쓰기 실패는 안전화 뒤에 원인과 함께 보인다(8.3절의 글). 답이 한도 안에 오지 않으면 21.3절의 중단 길 4대로 요청을 더 보내지 않는다. 그래서 한 연결에 요청 둘이 걸리지 않는다 | 결정 51절의 C9 (b): 중단 길에서 안전화가 먼저다. 행 r2의 판은 그 교환을 버렸고, 중단 길은 그것이 시뮬레이터에 걸린 채로 `device.safe`를 썼다 |

시험(수정 회차, 결정 51절의 행 r1. 잡는 변이를 이름 붙인다):

- `link::waiting`(C10, F1): `Link::next`가 하듯 `Exchange::step`을 거듭 부르고, 늘 사건이 와 있는 흐름(stderr, `s1_boot`의 배너 `device.event`, 어댑터의 요청)이 쉬지 않고 쓰는 상대를 대신한다. 실제 시간을 쓰지 않는다: 0인 한도는 지난 한도이고, 준비된 응답은 기다리지 않는다. 시험의 고리는 상한에서 실패하므로 끝나지 않는 기다림은 시험을 멈추지 않고 실패시킨다. 메시지가 이어져도 와 있는 응답은 두 묶음 안에 넘어가고, 응답이 없으면 지난 한도가 한 묶음 안에 기다림을 끝낸다. 요청만 쏟아져도 같다. 잡는 변이: 넘긴 메시지나 답한 요청을 묶음에 세지 않음, 그 수를 부를 때마다 처음부터 셈(둘 다 행 r2의 판처럼 흐름이 한 묶음을 넘겨 응답을 보지 않았다고 실패시킨다). 같은 모듈의 `an_answer_refused_while_the_connection_is_alive_is_counted`(C12): `unsupported` 답의 바이트(`a_sim_faults`의 `unsupported` 답의 `error` 멤버)와 그 요청의 `id`, 살아 있는 연결의 거절은 세고 `Closed` 거절은 세지 않으며, 스트림 메시지는 답하지 않고 돌려준다. 잡는 변이: 세지 않음, `Closed`도 셈, 다른 답.
- `tests/streams::a_message_under_an_advance_at_an_instant_past_the_advance_loses_the_port`(C8, F3): `s1_boot`의 배너를 300 ms까지의 `sim.advance` 아래 350 ms로 옮긴다. 포트를 잃고(`not_understood`와 `params`), 기록은 배너의 `event` 줄 앞까지이며 그 진행 뒤에 쓴 요청이 없다. 잡는 변이: `to_ns`보다 늦은 순간을 엔진에 넘김. 순간이 없는 메시지의 시험과 한 도우미를 쓴다.
- `tests/streams/lost`(C9 (b), F4): `s1_boot`의 재생 상대가 `rpc:16`(`main.current`) 아래 구독이 빈 글인 `device.event`를 보낸다. 포트를 잃고(`subscription_unknown`), 그 `fault` 줄은 자세한 것의 빈 글 때문에 저장되지 않아(`hbs_wire.md` 8절) 실행이 중단 길로 간다. 답이 메시지 바로 뒤에 오면: 그 답을 기다린 뒤 `ign`, `main`, `uart`의 `device.safe`(저장한 안전 계획의 차례, 프로필의 `safe_order`), 닫기, `shutdown`이 일지에 있고 저장 오류의 글이 마지막이다. 첫 `device.safe` 아래 모르는 구독의 메시지는 credit도 줄도 없다. 잡는 변이: 기록이 실패해 빠진 안전화, 연 차례의 안전화, 중단 길의 메시지를 셈. 꾸러미 S2-RF-N 행 r3이 바꾼 것(21.12절의 2): 상대가 그 메시지 바로 뒤에 `u1`의 첫 메시지를 보내고 그 credit을 받은 뒤에야 `rpc:16`에 답한다. 그래서 버린 교환이 사건으로 잡힌다(일지에 credit보다 먼저 `device.safe`가 든다). 답이 오지 않는 갈래(짧은 `sim_reply`의 프로세스 시험)는 없어지고 `session::aborted`의 단위 시험이 본다.
- `tests/streams/unserved`(C7): `s1_boot`의 재생 상대가 `initialize` 아래 모르는 구독(`u9`)의 메시지를, 첫 `device.close` 아래 읽히지 않는 메시지(구독이 글이 아닌 수)를 보낸다. 기록, 종료 코드, 결과 줄은 기준 그대로, 일지는 대본의 `> ` 줄(credit 없음), 세션 끝에 세는 줄 하나. 잡는 변이: 세지 않음(5의 줄 없음), 다른 검사로 셈. `src/intake.rs`의 `the_messages_no_engine_took_are_counted_by_the_check_they_failed`와 `on_the_abort_path_…`(검사 1~3의 갈래), `src/text.rs`의 줄의 글(0개인 까닭과 0개인 줄은 쓰지 않는다).
- 넣어 본 변이(되돌렸다. 열 모두 잡혔다): 교환마다의 수 대신 부를 때마다 0에서 셈, 넘긴 메시지를 세지 않음(`link::waiting`의 둘), 살아 있는 연결의 거절을 세지 않음, `Closed`도 셈, 센 수를 더하지 않음(`an_answer_refused_…`), `to_ns`의 검사 없음(`…past_the_advance…`), 버린 교환을 중단 길에 넘기지 않음(`lost::an_outstanding_request_…`. 꾸러미 S2-RF-N 행 r3부터는 `lost::the_outstanding_answer_…`, 21.12절의 2), 세지 않음(`unserved`), 중단 길의 메시지도 셈(`lost::the_outstanding_answer_…`), 프로필의 `safe_order` 대신 빈 목록(`lost`의 둘: 일지의 차례와 `알 수 없음` 줄의 차례).

시험(행 r2. 잡는 변이를 이름 붙인다. 프로세스 시험은 `hbs_testkit::supervise`의 감독기 아래, 한글과 공백이 든 사례 폴더다. 사용자 팩 자리를 읽지 않는다):

- `tests/streams`(부록 C 3.6절): `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `pair`(`--tag pair`, 파일 둘), `demo_fan`을 `hbs.exe`와 실제 시뮬레이터로, 같은 여섯을 그 대화록의 재생 상대로 돌리면 기록이 `mask_header` 뒤에 기준과 같고(`s3_cycle`은 첨부도), 종료 코드와 결과 줄이 그 fold의 것이며, 재생 상대의 일지가 대화록의 `> ` 줄과 같다(credit 줄 포함). `stream_faults`는 재생 상대로 같고 `log` 줄과 모르는 구독의 줄을 쓴다. `demo_fan_limit`은 자식을 띄우지 않는다. `sim.advance` 아래에서 실행 시계의 순간이 없는 메시지는 포트를 잃는다(`not_understood`와 `params`). 잡는 변이: 넘기지 않거나 답 뒤에 넘기거나 다른 순간에 넘긴 메시지, 주지 않거나 먼저 주거나 다른 구독에 준 credit, 만들지 않은 구독·장벽·첨부, 다르게 읽은 답, 포트를 잃은 것으로 본 이른 멈춤, 알아들은 것으로 본 원문 항목과 모르는 구독, 기록에 든 `log`, 포트를 잃은 뒤 쓴 요청.
- `tests/streams/aborted`(21.3절의 중단 길): 잡기 이름을 `con`으로 바꾼 `s3_cycle`. 실제 시뮬레이터로: 기준 기록의 그 `event` 줄까지, 꼬리 없음, 종료 4, 8.3절의 첨부 이름의 글. 재생 상대로(이 프로세스에서): 상대는 실패한 메시지의 credit을 받은 뒤에야 걸린 `main.on`에 답하고 그사이 메시지 하나를 더 보낸다. 일지에 credit 둘이 `device.safe` 앞에 있고 둘째 메시지는 기록에 없다. 답이 오지 않는 갈래(짧은 `sim_reply`의 프로세스 시험)는 꾸러미 S2-RF-N 행 r3이 `session::aborted`의 단위 시험으로 옮겼다(21.12절의 2). 잡는 변이: 실패한 메시지의 credit을 주지 않음, 중단 길의 메시지를 엔진에 넘기거나 credit을 주지 않음, 걸린 답을 기다리지 않음, 다른 안전화 차례, 답 없는 요청 뒤의 요청, 내부 결함의 글.
- `tests/streams/messages`(21.3절, 21.5절): `a_pass`에 상대가 `log` 101개(첫째에 CR과 LF), 묶음 밖의 알림, 어댑터의 요청을 끼운다. 기록과 종료 코드는 기준 그대로, `log` 줄은 100개(CR과 LF는 그림 글자), 끝에 세는 줄 하나, 일지에 `unsupported` 답. 잡는 변이: 한도 없음, 세지 않음, 답하지 않음, 다음 요청 뒤의 답.
- `src/intake.rs`의 단위 시험: 받는 분류(`Method::ALL`의 알림과 요청, 모르는 이름), 메시지의 갈래, 구독의 credit 쓰기와 돌려받기, 모르는 구독과 읽히지 않는 메시지, `stream_faults_raw.lines`의 원문 항목, 상한보다 높은 출처와 빠진 필드, 메시지 수준의 모르는 멤버와 모르는 시계의 워터마크(묶음 B `variants.lines`의 33~35, 41줄), 항목에서 읽는 순간, 중단 길의 1~3, 구독 예산. 배열 나누기의 시험은 꾸러미 S2-RF-N 행 r3이 `hbs_wire`의 `tests/received_events/`로 옮겼다(21.12절의 1). `src/link.rs`의 단위 시험: V5의 조건 여섯, 답보다 먼저 섬기는 스트림 메시지와 요청, `log` 줄의 한도와 센 수. `src/why.rs`: 새 이유 둘의 낱말과 글.
- 넣어 본 변이는 꾸러미 보고에 적었다.

### 21.10 구현 꾸러미 S2-N16b가 정한 읽기 (행 r3: 프로세스 시나리오와 마무리)

행 r3은 20.14절의 S2-N16b 행과 부록 C 3.6절의 "wave package closes"를 항목마다 그것을 보는 시험과 대조하고, 이 크레이트의 시험이 2단계가 거짓으로 만든 1단계 대화록(`fixtures/README.md` 덧붙임 5. 다른 크레이트에는 얼린 1단계 기준으로 남는다, 꾸러미 S2-C 결정 52절)과 그때 옮겨 둔 std 팩의 경로(덧붙임 1)를 읽지 않게 했다. 다만 표 시험의 선언 파일 `packs/std/types/supply.type.toml`(그때의 1단계 바이트. 덧붙임 5의 표가 드는 것이고, 전환 꾸러미 S2-CX가 그 자리에 2단계 파일을 옮겼다)은 그대로 읽었다(아래 1). 그 파일은 수정 회차가 손으로 쓴 선언으로 바꿨다(결정 51절의 F10, C13, 21.11절의 3). `src/`의 시험 밖의 동작은 바꾸지 않았다. 계약의 글이 고르지 않은 자리에서 고른 읽기다. 주도 세션이 확인했다(S2-C 결정 57절).

| # | 정한 것 | 계약의 글 |
|---|---|---|
| 1 | **표 시험의 세션**(16절). `src/link.rs`의 표 시험은 다시 낸 기준 `a_peer_faults.transcript`(꾸러미 S2-C3 행 j3)의 응답 줄마다 11절의 대응을 본다. 선언은 그대로 `packs/std/types/supply.type.toml`의 `supply@1`이고, 기대가 세 곳 바뀐다: 인사의 다이제스트가 `runs.txt`의 `types board_a`의 값이고, 열기 답의 그룹 셋과 정격 둘이 받은 차례로 `Opened`에 들고(11.3절), 첫 테스트가 켜 둔 출력을 엔진이 놓는 `off`(기록의 `release` `engine`, 꾸러미 S2-C 결정 31절의 5와 6)가 넷째 invoke의 `done`으로 더해져 교환이 스물이다. 그 밖의 응답의 기대는 그대로다. 1단계 `variants.lines`는 참으로 남아 그대로 읽는다. 그 선언 파일은 S2-CX 전에 1단계 바이트였고 S2-CX 뒤에는 2단계 바이트다(계획 L-8). 행 r3은 이 칸에 "두 판의 `supply@1`은 이 응답들이 대 읽히는 동작과 읽기를 같게 선언한다"고 적었으나 사실이 아니었다(검토 F10): 2단계 판에만 `set`의 `confirmed_by`, `on`과 `off`의 `confirmed_by`·`pair`, `output`의 `not_known = ["unknown"]`과 그룹 다섯이 있다. 기대가 두 바이트로 다 선다는 근거는 행 r3이 한 번 돌려 본 일뿐이었다. 수정 회차는 그 파일을 읽지 않는다: 표 시험은 2단계 std 팩의 `supply@1` 가운데 이 응답들이 대 읽히는 것(id, 채널, 동작 `set`, `on`, `off`, 읽기 `setpoint`, `output`의 필드, 단위, 값, 모르는 값, 출처, 그것에 답하는 쌍둥이)을 그 파일이 쓴 대로 손으로 쓴 선언으로 읽는다(21.11절의 3). 그래서 전환(S2-CX)은 이 시험의 바이트를 바꾸지 않았다. `link::tests`의 `sim.advance` 답과 `src/peer.rs`의 시험 상대가 줄을 빌리는 세션은 `a_pass.transcript`다(빌리는 줄의 꼴과 마지막 id `rpc:38`은 1단계와 같다) | 계획 W-5와 이 꾸러미의 지시: 2단계가 거짓으로 만든 1단계 기준을 읽는 이 크레이트의 시험은 `a_<id>`로 바꾼다. 그때의 `fixtures/README.md` 덧붙임 5: 물러나는 대화록 여덟(그 가운데 `pass`, `peer_faults`)은 S2-CX가 지운다(계획 L-8). S2-CX는 지우지 않았다: 다른 크레이트의 시험이 아직 읽어, 그 대화록은 얼린 1단계 기준으로 남는다(꾸러미 S2-C 결정 52절, 지금의 덧붙임 5). 20.14절의 넘김 목록은 `run`의 적재가 바꾸는 기대만 적었다 |
| 2 | **std 팩의 타입 파일.** `src/intake.rs`의 단위 시험은 스트림 메시지를 대 읽는 사건 읽기 둘(`console@1`의 `line`, `can@1`의 `frame`)을 `hbs_catalog.md` 16절대로 손으로 쓴 타입에 선언한다(그 밖은 선언하지 않는다). 행 r2는 옮겨 둔 std 팩의 두 파일을 `include_str!`의 경로로 박았다. 주인의 fixture(`hbs_catalog::fixtures::TEXT_STD_CONSOLE` 같은 것)로 받을 수도 없다: `src/`의 코드는 시험 안에서도 fixture 모듈에 닿지 않는다(gate의 계층 검사). 그래서 `src/reply.rs`의 시험처럼 손으로 쓴 값이다 | `fixtures/README.md` 덧붙임 1: 옮겨 둔 파일을 경로로 박아 넣는 것도 경로를 글로 적는 것이다. `tools/README.md`의 "Fixture paths": fixture 모듈은 `tests/`와 `src/fixtures/` 안에서만 이름 짓는다(`src`의 `#[cfg(test)]` 모듈도 그 밖이다) |
| 3 | **20.14절의 S2-N16b 행의 대조.** 아래 시험 목록이다. 새 프로세스 시험은 더하지 않았다. 행 r3은 "행 r1과 r2의 시험이 행의 항목을 모두 덮는다"고 적었으나, 21.7절의 두 항목(메시지 수준의 모르는 멤버, 모르는 시계의 워터마크)은 계약이 든 재생 상대가 아니라 단위 시험으로 덮였다(21.7절의 끝, 결정 51절의 C11, 검토 F11). 중단 길의 차례(20.7절)를 `run`으로 보는 시험도 없었다(검토 F2, 수정 회차의 `tests/streams/safe_order`, 21.11절) | 20.14절 |

시험(행 r3이 대조한 것과 바꾼 것. 잡는 변이를 이름 붙인다):

- 부록 C 3.6절: `tests/streams`가 `s1_boot`, `s3_cycle`, `suite`, `demo_fan`을 실제 시뮬레이터와 재생 상대로, `stream_faults`를 재생 상대로 돈다(21.9절). 기록이 `mask_header` 뒤에 기준과 같고(`assert_record`), `s3_cycle`의 첨부가 `s3_cycle.trace.jsonl`과 바이트로 같고, 종료 코드가 `exit_<id>()`이며, 재생 상대의 일지가 대화록의 `> ` 줄과 같다(credit 줄 포함).
- `pair`(`--tag pair`, 파일 둘)와 `demo_fan_limit`(자식 없음): `tests/streams`. 1단계 시나리오 아홉의 `a_<id>`: `tests/scenarios`(실제 시뮬레이터 일곱, 재생 상대).
- `runs.txt`와 다이제스트 함수의 견줌: `tests/run_digests`(블록마다 해시한 글의 SHA-256, 실행 블록이 그 실행이 읽은 파일의 실행 입력 다이제스트, 타입 집합 블록이 그 프로필의 타입 파일의 `registry_digest`)와 `tests/headers`(기준 실행 열일곱의 머리의 `input_digest`가 그 블록의 값이고 블록이 해시한 줄이 머리의 입력이다).
- 중단 길의 차례(20.7절): `session::aborted::the_safing_of_an_aborted_run_follows_the_stored_safe_plan`(차례를 손으로 준다. 프로필의 `safe_order`가 `run`의 중단 길에 닿는 것은 수정 회차의 `tests/streams/safe_order`가 본다, 21.11절). 걸린 교환이 있는 중단 길(21.3절): `tests/streams/aborted`.
- 1단계 적재 길과 고정 제품 팩 목록, `NotInThisStage`가 없다: `tests/install`, `tests/surface`, `tests/exit`, 그리고 이 크레이트의 어느 파일에도 그 이름이 없다.
- `link::tests::every_reply_of_the_peer_faults_session_maps_as_the_table_says`(1): 잡는 변이에 열기 답의 그룹이나 정격을 버림이 더해졌다(1단계 세션의 열기 답은 둘이 비어 그것을 잡지 못했다).
- 넣어 본 변이(되돌렸다. 넷 모두 잡혔다): 계획의 모든 역할을 엶(행 r1이 잡지 못한 것): `streams::pair_with_the_simulator`와 `streams::pair_with_the_replay_peer`. 고른 목록을 엔진에 주지 않음: 같은 둘. 저장한 안전 계획의 차례 대신 연 차례로 안전화: `session::aborted::the_safing_of_an_aborted_run_follows_the_stored_safe_plan`. 열기 답의 그룹과 정격을 버림: 위의 표 시험.

### 21.11 구현 꾸러미 S2-N16b 수정 회차의 행 r2가 정한 읽기 (마무리, 꾸러미 S2-C 결정 51절)

별도 검토(`review.md`)가 낸 결함 가운데 주도 세션이 받아들인 것을 결정 51절이 두 행에 나눴다. 행 r1(연결과 안전: F1과 C10, F4와 C9, C7, C8과 F3, C12)의 읽기는 21.9절의 3~8, 13과 그 수정 회차 시험 소절이다. 행 r2는 F2, F5~F12와 C1, C2, C3, C5, C11, C13, 그리고 문서를 맡았다. C4(`CliError::Registry`를 없앰)는 받아들여졌고, C6(정적 검사의 거부와 사전 점검의 거절이 `stage = preflight`와 stderr 낱말을 함께 씀)은 동결한 1단계 기록 핵심의 일이라 바꾸지 않았고(3단계 기록 계약의 목록, 결정 51절의 8. 묶음 B 동결의 이름 붙인 한계 8, `hbs_wire.md` 14.1절), C14(`hbs_plan.md` 6.3절의 낡은 문장)는 단계 끝 손질의 몫이다. 계약의 글이 고르지 않은 자리에서 고른 읽기다. 주도 세션이 확인했다(S2-C 결정 57절).

| # | 정한 것 | 결정 |
|---|---|---|
| 1 | **어느 `uses` 줄도 부르지 않는 프로필 역할의 타입**(C3, F5). A11이 프로필의 역할마다 `registry.lookup`을 볼 때, 계획이 검사를 지났으면(거부할 진단이 없으면, 6.1절의 8이 `refused` 줄에 싣는 진단과 같은 셈) `Missing`과 `Ambiguous`는 프로필 차례로 첫 그 역할에서 `RoleTypeMissing`이나 `RoleTypeAmbiguous`다(종료 2, 실행 폴더 없음, 20.9절의 글). 검사를 지난 계획에서 그런 역할은 어느 `uses` 줄도 부르지 않는다: 부르는 줄의 타입 이름은 프로필 역할의 것과 같아야 하고(`role-type-mismatch`), 레지스트리가 주지 않는 타입은 그 줄의 진단(`unresolved`, `type-ambiguous`)이다. 검사를 지나지 못한 계획은 역할을 보지 않는다: 그 계획은 거부되어(6.1절의 8) 시뮬레이터를 띄우지 않고, 1단계부터의 기대(`tests/load`의 `a_type_file_of_the_product_place_that_does_not_decode_is_a_registry_problem`: 기록과 종료 2)가 그대로다. 오류는 첫 역할 하나를 이름 짓는다(적재 오류는 처음 실패한 곳에서 멈춘다, 20.4절) | C3: "시뮬레이터를 띄우기 전에 그 역할과 타입을 이름 짓는 적재 오류로 멈춘다(종료 2)". 20.19절의 2를 사실로 고쳤다 |
| 2 | **사전 점검 거절의 줄**(C5, C2, F6). `hbs: [사전 점검] <종류의 철자>: <subject>`이고, 프로필의 이미지에 대한 `image-unreadable`(자리 없음)에만 그 이미지 사실의 `detail`을 괄호로 붙인다. 자리와 종류마다의 한국어 글은 줄에 없다: 결정이 준 꼴에 없고, 자리는 기록의 `refused` 줄에 있다. 그래서 행 r1이 20.9절에 쓴 종류마다의 글의 표는 없어졌다 | C5의 꼴. F6: 괄호는 `image-unreadable` 줄에만. C2: "이미지의 사실"의 머리글 |
| 3 | **표 시험의 선언**(F10, C13). `src/link.rs`의 표 시험은 `supply@1`을 손으로 쓴 최소 선언(`SUPPLY`)으로 읽는다: 2단계 std 팩의 `supply.type.toml`이 쓴 것 가운데 이 응답들이 대 읽히는 것만(id, `per_channel`, 안전 상태, 동작 `set`, `on`, `off`의 효과와 확인, 읽기 `setpoint`, `output`의 필드, 단위, 값, 모르는 값, 출처, 그것에 답하는 쌍둥이). 그룹과 정격과 그 밖의 멤버는 뺐다: 열기 답은 id와 채널로만 읽힌다(`reply::opened`). 이 크레이트의 `src/`는 제품 자리의 파일 경로를 글로 적지 않는다 | C13: `src/` 단위 시험은 gate의 층 규칙 때문에 fixture 모듈을 쓸 수 없고, 그때는 손으로 쓴 최소 선언을 쓰며 바이트가 바뀌는 제품 자리 경로를 글로 적지 않는다(`fixtures/README.md` 덧붙임 1에 그 예외를 적었다) |
| 4 | **줄의 견줌**(F12). 시험의 줄 나누기(`tests/support`의 `lf_lines`, 그것을 쓰는 `record_lines`, `assert_record`, `lines_of`, 그리고 `src/session.rs`의 `aborted` 시험의 일지)는 LF에서만 나누고 CR을 줄에 남긴다. 그래서 호스트나 저장소가 기록 줄, 요청 줄, `err`의 줄을 CRLF로 쓰거나 줄 끝에 CR을 더 붙이면 기준과 다르다. 기준 쪽도 같은 함수로 나눈다 | F12: "기준의 바이트와 다르면 실패한다" |
| 5 | **`device.credit`의 거절**(F8 (b)). 보내기 전의 거절이 포트를 잃게 하는 것은 연결 모듈의 시험이 본다: 끝난 연결(종료 신호를 사건으로 기다린다)의 `Link::credit`은 `Closed`이고 그 까닭은 끝 이유의 낱말이다. `Drive::stream`이 그 까닭을 포트를 잃은 것으로 넘기는 갈래는 프로세스 시험이 닿지 않는다: 연결이 끝났으면 걸린 교환의 답(연결의 끝)이 같은 기록을 주고, `Flow` 칸이 찬 살아 있는 연결은 사건으로 만들 수 없다. 중단 길의 첫 credit이 거절되는 갈래(21.3절 중단 길의 4)도 이 회차에는 같은 까닭으로 시험이 없었다. 꾸러미 S2-RF-N 행 r1이 단위 시험 `session::aborted::a_credit_refused_on_the_abort_path_sends_nothing_more`를 더했다(단계 전체 검토의 safety-3, 꾸러미 S2-C 결정 55절의 1, 21.3절 중단 길의 4). 중단 길에서 연결이 끝나는 갈래는 시험이 있다(아래) | F8 (b), (c) |
| 6 | **새 글 둘**(20.9절의 `RoleTypeMissing`, `RoleTypeAmbiguous` 행). 행 r2가 계획의 진단 글(`unresolved`의 "쓸 수 있는 팩 가운데 … 주는 것이 없다", `type-ambiguous`의 "major가 레지스트리에 둘 이상이다")과 8.5절의 "시뮬레이터를 띄우지 않았다"에서 지었다. 주도 세션이 낱말을 보았고 받아들였다(꾸러미 S2-C 결정 51절: "The four new texts … are accepted") | 계약에 글이 없었다 |

시험(행 r2. 잡는 변이를 이름 붙인다. 넣어 본 변이 열하나는 모두 잡혔다):

- `tests/streams/safe_order`(F2, 20.7절): `s1_boot`를 `run`으로 재생 상대에 대고 `tests/streams/lost`처럼 중단한다(`rpc:16` 아래 빈 구독의 메시지, 저장되지 않는 `fault` 줄). 연 차례는 `main`, `ign`, `uart`다. 프로필 그대로(`safe_order = ["ign", "main"]`)면 일지의 `device.safe`가 `ign`, `main`, `uart`이고, 프로필을 `safe_order = ["uart", "main"]`로 바꾸면 `uart`, `main`, `ign`이다. 장치마다 제 답을 받아 `알 수 없음` 줄이 없다. 잡는 변이: 중단 길에 빈 목록을 줌(연 차례, 둘 다 실패), 호스트에 박은 `["ign", "main"]`(둘째가 실패).
- `tests/load::a_role_no_line_names_whose_type_no_pack_gives_stops_the_load`와 `loader_cases::a_role_no_line_names_whose_type_the_registry_does_not_find_stops_a11`(C3, F5): `nosuch`(`Missing`)와 major 둘의 `beta.y`(`Ambiguous`) 역할. 오류, 글, 종료 2, 실행 폴더 없음, 검사를 지나지 못한 계획에서는 멈추지 않음. 잡는 변이: `Missing`을 건너뜀(행 r1의 판), 계획의 검사와 상관없이 멈춤(`a_type_file_of_the_product_place_that_does_not_decode_is_a_registry_problem`이 잡는다).
- `run::tests::only_the_refusal_of_an_unreadable_image_says_what_its_fact_says`(F6): 역할과 이미지가 이름 `fw`를 함께 쓴다. 잡는 변이: 종류를 보지 않고 괄호를 붙임. `load_text::tests::the_refusals_of_preflight_have_the_words_of_20_9`와 `tests/headers/refusals`의 셋이 C5의 꼴을 본다.
- `tests/headers/refusals::a_plan_the_checks_of_its_second_file_refuse_holds_that_file_s_diagnostic`(F7, 20.19절의 6): 깨끗한 첫 파일과 오류가 있는 둘째 파일. `refused` 줄의 진단 하나가 둘째 파일의 다이제스트와 그 글의 자리를 지니고, `err`이 "진단 1개"다. 잡는 변이: 첫 파일의 진단만 셈.
- `tests/streams::a_message_under_an_advance_at_an_instant_before_now_loses_the_port`(F8 (a), 21.9절의 4의 이른 쪽): `s1_boot`의 배너를 200 ms에서 300 ms로 가는 진행 아래 150 ms로 옮긴다. 잡는 변이: 지금보다 이른 순간의 검사 없음(엔진이 받지 않아 내부 결함의 글과 종료 4가 된다).
- `tests/streams/aborted::an_outstanding_request_whose_connection_ends_stops_the_safing`(F8 (c), 21.3절 중단 길의 4): 상대가 실패한 메시지의 credit을 받고 `main.on`에 답하지 않은 채 끝난다. 끝내기 줄(`출력이 닫혔다`), 그 뒤 요청 없음, 연 채널마다 `알 수 없음`. 잡는 변이: 끝내기 줄을 쓰지 않음.
- `session::budget::a_credit_refused_on_an_ended_connection_is_the_end_s_reason`(F8 (b), 위의 5). 잡는 변이: 거절을 쓴 것으로 봄.
- `support::a_cr_before_a_line_feed_stays_in_its_line`(F12): CR이 줄에 남는다. 잡는 변이: `str::lines`로 나눔. 호스트가 `err`의 줄을 CRLF로 쓰는 변이는 `streams::stream_faults_with_the_replay_peer`(와 `err`의 줄을 견주는 다른 시험)가 잡는다. 행 r3까지의 나누기로는 통과했다.
- `tests/exit`: 새 갈래 둘이 종료 2다.
- `link::tests`(F10): 표 시험 둘(`every_reply_of_the_peer_faults_session_maps_as_the_table_says`, `every_reply_of_the_variants_maps_as_the_table_says`)과 열기 시험(`the_open_reply_must_be_one_endpoint_of_the_role_type_with_one_channel`)이 손으로 쓴 선언으로 기대를 바꾸지 않고 통과한다.

### 21.12 구현 꾸러미 S2-RF-N 행 r3이 정한 읽기 (구조와 시험)

단계 전체 검토(꾸러미 S2-R)의 arch-1(계약의 문제 14)과 tests-5를 이 크레이트에서 닫았다. 판정은 S2-R 판정(`decisions.md`)의 것이고, 아래 자리와 꼴은 이 행의 읽기다. 주도 세션이 받아들였다(꾸러미 S2-C 결정 55절의 3).

| # | 정한 것 | 근거 |
|---|---|---|
| 1 | **받기의 원문 항목**(arch-1). `src/intake.rs`는 `device.event`를 `hbs_wire::device::event_from_wire`로 읽는다(21.3절의 1). 원문 항목의 글은 그 함수의 `ReceivedItem::text`, 항목을 알아듣지 못하게 하는 그 항목의 모르는 멤버는 `ReceivedItem::unknown_fields`, 메시지 수준의 모르는 멤버는 `ReceivedEvent::unknown_fields`다(21.3절의 4, 5). 받은 `params`의 배열을 나누는 함수와 멤버 이름 `items`의 상수는 없어졌다. 동작은 바뀌지 않았다: 받기의 단위 시험과 프로세스 시험이 그대로 통과한다. 한 가지는 더 맞게 되었다: 행 r2의 판은 경로의 머리로 갈라서, `items` 곁에 `items.0.x`라는 이름의 멤버를 둔 메시지를 항목의 모르는 멤버로 보아 그 워터마크를 믿었다. 지금은 메시지 수준의 모르는 멤버다(`hbs_wire.md` 23절) | S2-R 판정의 arch-1: "원문 항목을 나누는 표면을 `hbs_wire`가 준다". 설계 11장 규칙 5 |
| 2 | **멈춤의 시험**(tests-5, TS-14). 중단 길에서 걸린 교환이 한도 안에 답을 받지 못하는 갈래는 프로세스 시험 둘(`tests/streams/aborted`와 `tests/streams/lost`의 짧은 `sim_reply` 1.5 s) 대신 단위 시험 하나가 본다: `session::aborted::an_outstanding_exchange_that_is_not_answered_stops_the_safing`. 재생 상대가 인사하고 `main`, `ign`을 열고 `uart`의 열기를 붙잡는다. 앞의 걸음은 닿지 않는 한도 30 s 아래에서 돌고, 붙잡힌 교환만 0인 한도(볼 때 이미 지난 한도) 아래에서 기다린다(`Link::limit_replies`, 시험 전용). 그래서 그 멈춤만 한도에 닿고 실제 시간을 기다리는 걸음이 없다. 0인 한도의 줄은 `0 ms 안에 답이 없다`다. 두 프로세스 시험이 잡던 변이 가운데 `run`의 길에만 있는 것(받은 메시지가 남긴 걸린 교환을 중단 길에 넘기지 않음)은 `tests/streams/lost`의 답이 오는 시험이 사건으로 잡는다: 상대는 그 메시지 뒤에 credit이 있는 구독의 메시지를 보내고 그 credit을 받은 뒤에야 걸린 요청에 답한다. 재생 상대는 받은 차례로만 답하므로 일지의 차례만 그것을 가른다 | S2-R 판정의 tests-5: "중단 길 시험이 걸린 시간에 기대지 않는다". TS-14: 사건으로 촉발하고 걸린 시간으로 단언하지 않는다 |

시험(잡는 변이를 이름 붙인다):

- `src/intake.rs`의 단위 시험: 받는 분류, 구독의 credit, `stream_faults_raw.lines`의 원문 항목, 묶음 B `variants.lines`의 33~35줄의 모르는 멤버와 워터마크(21.9절). 항목의 글과 모르는 멤버의 자리는 `hbs_wire`의 `tests/received_events/`가 본다(`hbs_wire.md` 23절).
- `session::aborted::an_outstanding_exchange_that_is_not_answered_stops_the_safing`(위 2): 일지는 인사, 열기 둘, 붙잡힌 열기뿐이고(`device.safe`, `device.close`, `shutdown` 없음), `err`은 "걸린 요청에 답이 없다" 줄, 저장한 안전 계획의 차례(`ign`, `main`)로 연 채널마다 `알 수 없음`, 그다음 저장 오류다. 잡는 변이: 멈춤 뒤에도 가는 안전화(일지에 `device.safe`), 멈춤의 줄을 쓰지 않거나 다른 줄을 씀, 끝 상태를 말하지 않거나 연 차례로 말함.
- `tests/streams/lost::the_outstanding_answer_is_awaited_and_the_stored_plan_is_safed_though_the_record_failed`(위 2): 잡는 변이에 버린 교환이 더해졌다(일지에 credit보다 먼저 `device.safe`).

### 21.13 꾸러미 S2-AN이 더한 시험 (2단계 ACC 확인의 G9, 묶음 B의 한계 3)

21.7절 끝이 "어느 시험도 보지 않는다"고 적은 길, 곧 메시지 수준의 모르는 멤버가 있는 `device.event`의 워터마크가 실제 `hbs.exe`를 거쳐 기록의 `through_raw`에 이르는 길을 `tests/streams/watermark`가 재생 상대로 본다. 새 기준 기록과 대화록은 없다: 대본은 `stream_faults`의 기준 대화록에서 시험이 값을 바꾼 것이고, 기대 기록은 기준 기록의 한 줄을 `hbs_wire::record`로 다시 쓴 것이다.

- 대본: 셋째 step(`bus.send` 아래)의 `bus.frame` 메시지 하나(`u2`)에서 워터마크를 9 s로 바꾸고, `params`의 끝에 이 판이 모르는 멤버(이름 `vendor_hint`, 값 `EXAMPLE0001`)를 더한다. 워터마크의 시계는 두 꼴이다: 이 판이 모르는 철자 `sundial`, 그리고 기준 그대로의 `adapter`. 그 밖의 줄은 기준 그대로라 호스트가 쓰는 줄도 대화록의 `> ` 줄 그대로다.
- 단언(두 꼴 모두): 기록은 기준 기록과 같고 그 메시지의 `event` 줄만 `through` 대신 `through_raw` [9 s, 받은 시계의 글]이다(항목은 모두 원문, 순간은 그대로). 워터마크는 세어지지 않는다: `bus.frame`을 보는 셋째 step의 `expect`(창 [2 s, 3 s])는 판정 불가(관측 공백) 그대로이고 그 `through`는 실행 시계가 닿은 3 s다(9 s가 아니다). 그래서 그 워터마크로 통과하지도 않는다. 모르는 멤버의 이름과 값은 기록 어디에도 없다(`hbs_record.md` 19.4절의 4가 적은 꼴 그대로). 종료 코드, 결과 줄, `hbs:` 줄은 기준의 것이고, 상대가 받은 줄은 대본의 `> ` 줄이다.
- 잡는 변이: 엔진이 `Raw` 워터마크를 셈(판정 줄의 `through`가 9 s가 된다, 두 꼴 모두), 호스트가 메시지 수준의 모르는 멤버가 있는 메시지의 아는 시계 워터마크를 `Understood`로 넘김(`adapter` 꼴의 기록이 `through`가 된다). 둘 다 넣어 실패를 보고 되돌렸다.
- 시뮬레이션 실행에서는 엔진이 시뮬레이터가 닿은 시각(`sim.advance`의 답)을 모든 구독의 워터마크로 센다(`hbs_wire.md` 17.2절의 B16 (c), V3). 창은 그 끝에 닿은 뒤에만 판정되므로, 메시지의 워터마크 하나가 판정을 통과로 바꾸는 사례는 이 길에서 서지 않는다. 그래서 "통과하지 않는다"는 그 메시지를 보는 줄이 통과가 아니고 그 워터마크를 지니지 않는다는 단언이다.

S3-CX a의 채택: 8.2·19.8·20.9절의 읽기 실패 글은 공통 한도 원인을 보존한다. import-unreadable 진단은 쓴 경로와 detail을 보인다(`hbs_plan.md` 4.10절의 작은 계약 변경). 한도 이하 성공 입력의 20.8절 inputs 및 다이제스트 순서는 바뀌지 않는다. 입력 한도를 넘는 파일은 저장·엔진 실행 앞에 거절되며 이미지/레지스트리/목록 프로필/import는 기존 사실·문제 경로에 남는다.

S3-CX b: 저장 비교/쓰기/교체의 주인은 hbs_files.md 36절이다. fmt는 같은/바뀐/없는/공유 없이 잠긴/읽기 전용 대상에서 공통 함수와 같은 결과와 걸음으로 끝난다. 임시 이름이 호출마다 1로 돌아가던 구현을 프로세스 전체 배정으로 바꿨고, 기존 충돌 시험은 독립 작업자로 격리한 뒤 같은 기대를 검사하며 두 번째 fmt 호출의 성공도 검사한다. 설정과 환경 변수는 더하지 않았다.

## 22. 3단계 명령줄 (계약 52, S3-C2b b2)

이 절은 3단계 표면과 동작을 고정한다. N4e에서 engine·console_input·사슬 입력 검사가 구현되었다. 팩 명령, 탐침과 단독 안전 명령은 22.6절과 끝의 벤치 실행 절을 따른다. engine은 추가 인자를 거부하고 사용법 줄은 `사용법: hbs engine`이다. 기존 시뮬레이션 기록은 정적 검사 거부의 stage를 static_check로 나누는 동결 예외 외에는 보존한다. S3-ON이 안전 관문을 지난 제품 벤치 실행을 연결했다.

### 22.1 요청과 공개 표면

Command에 Engine, PackTest(PackTestRequest), PackEnable(PackEnableRequest), PackList(PackListRequest), Probe(ProbeRequest), Safe(SafeRequest)를 더한다. #[non_exhaustive]를 유지한다. RunRequest는 images: Vec<ImageOverride>, require: Option<RunRequirement>, expected: Option<RunExpectations>를 더한다. 기존 리터럴은 각각 빈 목록/None/None이다. images는 Name과 경로, require는 Verified 하나다. 벤치 대상의 무장 조건과 원천은 계약 32a의 17.1절을 따른다.

ExpectedInput은 PathBuf와 필수 Digest다. RunExpectations는 profile_chain: Vec<ExpectedInput>(선택한 leaf부터 extends 순서)과 input_digest다. 제어 모드가 준 모든 테스트의 InputRef.expected도 필수로 검사한다. 파일의 바이트뿐 아니라 사슬의 파일 수·경로·순서를 확인한다. 합친 실행 입력 digest도 시작 폴더를 만들기 전에 확인한다. leaf 해시만 확인하거나 다이제스트 없는 파일을 최신값으로 채우지 않는다. 제어 시작의 사슬 또는 입력이 다르면 그 차이를 보존한 시작 거부를 돌려준다.

| 함수 | 입력과 결과 |
|---|---|
| engine | &Install, (hbs_rpc::Server, Events), tool_version, err → Result<EngineCode, CliError> |
| pack_test | &PackTestRequest { folder }, &Install, &StoreRoot, out, err → PackTestCode |
| pack_enable | &PackEnableRequest { folder, interpreter: Option<PathBuf> }, &Install, &StoreRoot, BufRead 입력, out, err → PackEnableCode |
| pack_list | &PackListRequest { project: Option<PathBuf> }, &Install, &StoreRoot, out, err → PackListCode |
| probe | &ProbeRequest { bench }, &Install, &StoreRoot, out, err → ProbeCode |
| safe | &SafeRequest { bench }, &Install, &StoreRoot, out, err → SafeCode |
| console_input | ConsoleSignal, Nanos → Result<hbs_engine::Input, CliError> |

명령 결과는 모두 Result<위 코드, CliError>다. 저장소를 쓰는 함수는 호스트가 준 StoreRoot만 쓰며 시험은 자기 target 아래 뿌리를 준다. 제품 뿌리의 규칙은 machine_store::read::product_root 한 자리다. 새 설정/환경 변수/시험용 제품 스위치가 없다. Install::driver_std와 templates는 hbs.exe 곁의 hbs-driver-std.exe와 templates 폴더를 빌려준다. 존재를 추정하지 않고 사용하는 곳에서 오류를 보인다.

### 22.2 구현 뒤 인자 해석

기존처럼 왼쪽부터 읽고 첫 오류에서 멈춘다. 유니코드 아닌 인자/빠진 값/중복 선택/모르는 인자의 기존 우선순위를 유지한다. 명령별 허용 선택만 읽는다.

| 명령/선택 | 꼴과 규칙 |
|---|---|
| engine | 추가 인자 없음 |
| pack test <폴더> | 폴더 하나, 다른 선택 없음 |
| pack enable <폴더> [--interpreter <절대 경로>] | 인터프리터 선언이 있으면 경로 필수. PATH를 찾지 않음 |
| pack list [<프로젝트 폴더>] | 폴더 0 또는 1. 준 폴더에서 find_project로 프로젝트 자리 확인 |
| pack dev <프로젝트 팩 폴더> [--interpreter <절대 경로>] | enable과 같은 꼴(꾸러미 PKX, ADR 0060) |
| pack digest <폴더 또는 zip> | 하나, 다른 선택 없음(꾸러미 PKX) |
| pack install <폴더 또는 zip> --expect <다이제스트> | 하나와 `--expect` 필수. 값은 `sha256:`와 소문자 16진 64자리, 아니면 InvalidValue(꾸러미 PKX) |
| pack disable <팩 id> | 하나. 팩 id(TypeName)가 아니면 NotAName { `<id>` }(꾸러미 PKX) |
| probe --bench <파일> | 벤치 파일 필수. 자동 탐색/전체 포트 열기 없음 |
| safe --bench <파일> | 벤치 파일 필수 |
| run … --simulated 또는 --bench <파일> --arm <허가 id> | 두 대상은 동시 사용 불가. arm은 bench 없이 불가. 벤치 실행은 지정한 허가를 연 장비와 대조한 뒤 무장한다 |
| 벤치 사전 점검의 빈 장비 집합 | 선택이 벤치에서 열 장비가 없으면 잠금·열기·띄우기 없이 이유가 같은 거부 줄과 진단, 종료 2(판정 47) |
| run … --image <이름>=<경로> | 첫 =에서 나눔, 이름은 Name, 경로는 비어 있지 않음. 같은 이름 두 번은 거부. 경로 안 =는 보존 |
| run … --require verified | verified 하나만 허용. 반복 선택은 기존 Repeated |
| check/plan의 bench/arm/image/require | Unknown. 이 명령의 선택으로 확장하지 않음 |

두 대상의 충돌은 두 번째 대상 선택에서 Conflict다. arm이 있고 bench가 없는 것은 다 읽은 뒤 Missing { option: --bench }다. image의 =/빈 경로 오류와 다른 require 값은 InvalidValue, image의 잘못된 이름은 NotAName, 같은 이미지 이름은 RepeatedImage다. 인자 해석만으로 장비를 열거나 무장하지 않는다. 실행 시의 벤치 사전 확인, 무장과 기록은 아래 벤치 실행 절을 따른다.

### 22.3 명령 오류와 진단

S3-ON이 관문 전의 P-1 거부를 거두었다. `run --bench`, `safe`, `probe`는 아래 오류 표와 각 명령의 실제 사전 확인·잠금·열기 결과를 돌려준다.

| 오류 | 글 / 코드 |
|---|---|
| Conflict | hbs: 함께 쓸 수 없는 인자: <먼저>, <나중>, 2 |
| InvalidValue | hbs: <선택>의 값이 올바르지 않다: <원문>, 2 |
| RepeatedImage | hbs: 두 번 쓴 이미지: <이름>, 2 |
| Machine | hbs: PC 저장소: 쓸 수 없음(<저장 오류의 파일·작업·이유>), 2 |
| Link | hbs: 장비 연결: 쓸 수 없음(엔진 원문: <링크 종류·이유>), 2 |
| Control | hbs: 엔진 제어: 쓸 수 없음(<이유>), 2 |
| Pack { path, detail } | hbs: 팩 <경로>: 쓸 수 없음(<이유>), 2 |
| (CodePackUnsupported, 지금 없음) | 3단계의 갈래였다: `hbs: 팩 <id>: 쓸 수 없음(3단계 적합성은 기술 파일 드라이버만 지원)`, 2. 지금 판에는 이 갈래가 없다(22.6절): 독립 적합성 상대(`test_peer`)를 선언하지 않은 실행 드라이버는 위 `Pack`의 글 `<드라이버>: 실행 드라이버의 독립 적합성 상대 선언 없음` / `<driver>: no independent conformance peer declared for the executable driver`로 거부된다 |
| ExpectedChain | hbs: 프로필 사슬: 쓸 수 없음(<경로·개수·순서 차이>), 2. 차이의 글은 두 언어다(FX-CLI5): 그 줄의 언어로 쓴다 |
| InputDigest | hbs: 실행 입력 다이제스트가 다르다: 기대 <digest>, 실제 <digest>, 2 |

오류의 원문/OS 코드/경로를 지우지 않는다. 제어 통로에는 한국어 진단 대신 계약 33c의 구조화한 거부와 원인 글을 싣고, 사람이 읽는 진단은 stderr만 쓴다. 실행 기록 쓰기/접기 실패의 기존 우선순위와 종료 4는 이 표가 바꾸지 않는다.

### 22.4 명령별 종료 코드

| 명령 | 0 | 1 | 2 | 4 |
|---|---|---|---|---|
| engine | 정상 제어 종료(Closed): 한가할 때의 `engine.shutdown`, 실행도 열린 벤치 연결도 없을 때의 제어 입력의 끝 | 없음 | 제어/호스트 오류(Errored). 통로 오류로 잃은 제어(BB-FN), 실행이나 열린 벤치 연결을 끊은 제어 상실, 심장박동 만료 포함(22.5절의 「엔진 모드의 종료 코드」, J73) | 제어 상실이 끊은 실행의 끝 상태가 확인되지 않았거나 기록이 미완(Unconfirmed, J73), 또는 엔진 내부의 실패가 끊은 실행(끝을 읽지 않음, 리뷰 A-F6). 그 밖의 개별 실행 결과는 기록과 finished에 있음 |
| pack test | 모든 벡터 통과(Passed) | 벡터 실패(Failed) | 오류 | 없음 |
| pack enable | 허용함(Enabled) | 입력 id 불일치(IdMismatch), 쓰기 없음 | 오류 | 없음 |
| pack list | 표시함(Listed) | 없음 | 오류 | 없음 |
| pack dev | 개발 중 기록(Enabled) | 입력 id 불일치(IdMismatch), 쓰기 없음 | 오류 | 없음 |
| pack digest | 출력함(Printed) | 없음 | 오류 | 없음 |
| pack install | 설치함(Installed) | 다이제스트 불일치(DigestMismatch), 쓰기 없음 | 오류 | 없음 |
| pack disable | 거둠(Disabled) | 이 PC에 허용 기록 없음(NothingRecorded), 쓰기 없음 | 오류 | 없음 |
| probe | 모든 질의 답함(Answered) | 답하지 않은 질의(Unanswered) | 오류 | 없음 |
| safe | 모든 채널 확인됨이고 파일이 맞히지 못한 이 벤치의 통전 항목 없음(Confirmed) | 없음 | 오류 | 확인되지 않은 채널, 또는 파일이 맞히지 못한 이 벤치의 통전 항목(Unconfirmed, FX-SAFE 수정 회차 2의 F6) |

각 코드의 repr은 u8이며 Errored=2다(engine의 Unconfirmed=4는 FU3-ENG가 더했다). run의 0~4 표는 그대로다. safe가 지령만 한 것을 확인됨으로 바꾸지 않는다. 출력 쓰기가 실패하면 성공을 표시했다고 주장하지 않고 원인과 오류를 돌려준다.

### 22.5 엔진 제어와 콘솔

engine의 stdio는 rpc::serve_stdio가 한 번 소유한 (Server, Events)다. stdin/프로토콜 stdout을 다른 코드가 읽거나 쓰지 않는다. 동시에 실행 하나만 받는다. 시작 전 확인에 실패하면 NotStarted와 이유이며 폴더 없음, 폴더를 만든 뒤 Started이며 사전 점검/실행 성공을 뜻하지 않는다. 시작을 자동 재전송하지 않는다. 바쁜 동안 다른 start는 busy다. 프로토콜 판 불일치 뒤 실행 요청을 처리하지 않는다.

| 제어 메시지/사건 | 호스트/엔진 입력 |
|---|---|
| engine.initialize | 제어 판 확인. ADR 0032 I.4에 따라 3단계 제어가 지원하는 대상은 simulated이며 벤치 제어는 4단계 몫 |
| run.start | 저장 파일/사슬/해시 검사 → 기존 실행 경로 하나, Started/NotStarted |
| run.stop | SessionControl::Stop |
| engine.heartbeat | 제어 소유자의 생존 갱신 |
| run.credit | 전송할 진행의 credit, 장비 credit과 별개 |
| engine.shutdown | 한가할 때만 종료. 실행 중이면 busy이며 정지나 kill의 대신이 아님 |
| 제어 EOF/심장박동 끊김/출력 칸 넘침 | 같은 ControlLost 중단 길, 성공으로 끝내지 않음 |
| 받을 수 없는 제어 줄(JSON 아님, 묻지 않은 응답, 줄 길이 넘침 등, 입력은 열림) | 같은 중단 길, 원인 `protocol_fault`(FR-FNB-13, FX-STOP). 진단 줄 `hbs: 엔진 제어: 쓸 수 없음(엔진 원문: …)`이 같은 고장을 말한다 |

**엔진 모드의 종료 코드(BB-FN, 판정 BB-X의 BB-X-1).** 22.4절의 `EngineCode`다. 실행이 있으면 엔진은 그 실행이 끝난 뒤(중단 길과 `run.finished`) 끝난다. 실행의 결과는 기록과 `run.finished`에 있고, 엔진의 끝 코드는 세션이 어떻게 끝났는지를 말한다. 하나만 실행에서 온다: 끊긴 실행의 4다(설계 7장의 「4는 다른 코드보다 먼저」, 판정 J73·J76).
- 제어 상실이 끊은 실행: 엔진은 그 실행의 끝(중단 길과 `run.finished`)을 기다려 읽는다. 그 접힌 끝 코드가 4(끝 상태가 확인되지 않음, 기록이 미완)면 엔진의 끝 코드도 4다(아래 표의 제어 상실이 끊은 실행 줄).
- 엔진 내부의 실패가 끊은 실행: 엔진은 그 실행의 `run.finished`를 기다리지 않고 끝난다. 그래서 그 실행의 끝 상태와 기록을 엔진이 확인하지 않았고, 엔진의 끝 코드는 4다(아래 표의 마지막 줄). 시뮬레이션 실행이면 그 기록은 미완으로 남는다.
- 끝 코드는 한 판단을 지난다(`engine_control.rs`의 `Ending`).

| 엔진이 끝난 까닭 | 종료 코드 | stderr |
|---|---|---|
| `engine.shutdown`에 답함(한가할 때) | 0 (`Closed`) | 없음 |
| 지원하지 않는 프로토콜 판의 `engine.initialize`(`protocol_mismatch` 답 뒤) | 2 (`Errored`) | 없음 |
| 통로 오류로 잃은 제어: 받을 수 없는 제어 줄(위 표의 `protocol_fault`. 악수 앞이든 뒤든) | 2 (`Errored`). BB-FN 앞에는 0이었다. 그것이 끊은 실행의 접힌 코드가 4면 4(J76) | `hbs: Engine control: Unavailable (Engine raw text: <동작> · <세부>[ · <경로>][ · <발췌>])` / `hbs: 엔진 제어: 쓸 수 없음(엔진 원문: <동작> · <세부>[ · <경로>][ · <발췌>])` 한 줄(원문 표지는 꾸러미 UXR-L1. 앞에는 `Transport message:` / `통신 원문:`). `<…>`는 전송의 원문이고 `hbs_rpc`의 `Error::said`가 짓는다(`hbs_rpc.md`의 「사람이 읽는 글」). 받을 수 없던 줄은 발췌로 남는다(FU3-ENG F4. 앞에는 작업과 세부뿐이었다) |
| 제어 출력을 쓰지 못함(`output_failed`). 쓰기의 고장이 먼저 오든, 입력의 끝이 먼저 와 마지막 답을 쓰지 못한 것이 그 답의 영수증에만 남든 같다(꾸러미 BB3-FIX-FN, 검토 BB3-FN의 F2: 뒤의 경우를 앞에는 버려 0이었다) | 2 (`Errored`). 그것이 끊은 실행의 접힌 코드가 4면 4(J76) | 그 원인 한 번: `hbs: Engine control: Unavailable (Engine raw text: stdout · <시스템의 글> · <쓰지 못한 줄>)` / `hbs: 엔진 제어: 쓸 수 없음(엔진 원문: stdout · …)`. 쓰지 못한 줄은 그 프레임 그대로라 끝의 LF가 들어 있다 |
| 실행도 열린 벤치 연결도 없을 때의 제어 입력의 끝(EOF): 제어 쪽이 세션을 닫음. 실행 폴더 전에 거부된 시작만 있었을 때도 같다(판정 J96의 2: 그 시작은 아무것도 쥐지 않았다. 아래 「진행 중인 실행」의 경계) | 0 (`Closed`) | 없음(거부된 시작이 쓴 실행의 진단 줄은 그대로) |
| 쥔 것 없이 줄 가운데서 끝난 제어 입력(잘린 마지막 줄, `eof`) | 0 (`Closed`) | `hbs: Engine control: Unavailable (Engine raw text: stdin · EOF before LF · <잘린 줄>)` / `hbs: 엔진 제어: 쓸 수 없음(엔진 원문: stdin · EOF before LF · <잘린 줄>)` 한 줄. 판정 J96의 1: 동작은 그대로이고 이 줄을 표에 더했다(앞의 표는 이 끝의 stderr를 없음으로 적었다) |
| 쥔 것 없이 읽기 고장으로 끝난 제어 입력(`eof`). 그 고장이 고장 사건(`Event::Fault`)으로 오든 입력의 끝(`Event::Ended(EndReason::Fault)`)만으로 오든 같다 | 0 (`Closed`). 입력의 끝만으로 온 읽기 고장도 0이다: 끝의 분류(`control_loss`)는 두 꼴을 고장의 종류로 같게 가른다(읽기 `Read`와 잘린 줄 `UnterminatedLine`은 `eof`, 쓰기 `Write`는 `output_failed`, 그 밖은 `protocol_fault`). 입력을 읽는 스레드가 멈춘 끝(`serve stdin · the stdin reader stopped before the input ended`, 종류 `Worker`)은 그 밖이라 `protocol_fault`이고 2다(위 통로 오류의 줄. 판정 J103의 N1) | `hbs: Engine control: Unavailable (Engine raw text: stdin · <시스템의 글>)` 한 줄. 두 꼴 모두 같은 줄이다(꾸러미 BB3-FIX-FN, 검토 BB3-FN의 F13: 앞에는 입력의 끝만으로 온 고장에 줄이 없었다. `loss_line`) |
| 실행이나 열린 벤치 연결이 있을 때의 제어 입력의 끝(EOF) | 2 (`Errored`). FU3-ENG 앞에는 0이었다 | 그 경우의 진단(유휴 벤치의 `idle_control_loss=eof` 같은 것) 그대로 |
| 심장박동 만료(실행이나 열린 벤치 연결이 있을 때만 잰다) | 2 (`Errored`). FU3-ENG 앞에는 0이었다 | 그 경우의 진단(유휴 벤치의 `idle_control_loss=heartbeat_expired` 같은 것) 그대로 |
| 제어 상실(위의 어느 것이든)이 끊은 실행의 `run.finished` 끝 코드가 4(끝 상태가 확인되지 않음, 기록이 미완) | 4 (`Unconfirmed`). 다른 코드보다 먼저다 | 그 실행의 진단 그대로 |
| 엔진 내부의 실패(실행이나 벤치 작업자의 실패, 순서가 어긋난 실행 갱신 같은 것)로 세션이 먼저 끝남 | 실패한 차례가 시작될 때 엔진이 실행을 쥐고 있었으면(시작을 받아 `run.finished`를 아직 보내지 않음) 4: 그 실행의 끝을 읽지 않았다(리뷰 A-F6). 그 오류의 코드(`CliError::exit_code`)나 앞서 제어 상실이 끊은 실행의 접힌 코드가 4여도 4. 그 밖은 2. 세션을 닫은 끝(0)이 아니다(FU3-ENG F2) | 그 오류 한 줄(`hbs.exe`가 오류를 말하는 줄과 같다). 엔진은 다른 끝처럼 출력이 받아 둔 답을 쓴 뒤에 끝나고, 쓰지 못하면 위 `output_failed` 줄처럼 그 까닭을 한 번 더 말한다(꾸러미 LOAD-4N. 끝 코드는 이 줄의 것 그대로다) |

- 제어를 잃은 뒤에는 그 통로의 요청을 더 받지 않는다: 뒤이어 온 `engine.shutdown`에도 답하지 않는다.
- 시험: `tests/bb_fn/`의 `a_control_line_the_engine_cannot_take_ends_it_with_2_and_a_shutdown_with_0`(실제 `hbs.exe engine`, `--lang` 없음·`en`·`ko`: 악수 앞의 JSON 아닌 줄, 악수 뒤의 JSON 아닌 줄, 묻지 않은 응답은 2와 원인 한 줄과 그 뒤 답 없음, 손 악수 `c_handshake`는 0과 두 답), `a_protocol_mismatch_ends_the_engine_with_2_and_answers_nothing_more`(실제 `hbs.exe engine`, 세 언어 선택: 손 악수의 판 번호만 바꾼 `engine.initialize`는 `protocol_mismatch` 답 하나, 2, stderr 없음, 뒤의 `engine.shutdown`에 답 없음. 리뷰 C-F9), `tests/fx_stop/`의 `a_wrong_control_line_is_recorded_as_a_protocol_fault`(실행 중의 묻지 않은 응답: 기록의 `protocol_fault`, 엔진 2), `src/engine_control/serve_tests.rs`의 `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`(이 시험 실행 파일의 프로세스로 띄운 이 크레이트의 엔진 세션, 실행 갱신의 순서를 어기는 실행 작업자: 시작 답 없이 stderr 한 줄 `hbs: Engine control: Unavailable (progress before started)`, 4. 입력은 열려 있어 제어 상실이 아니다. 리뷰 A-F6, C-F9. 실패 앞에 받아 둔 악수의 답은 엔진이 끝나기 전에 쓰인다)와 `an_answer_the_output_cannot_write_after_an_internal_failure_is_said`(같은 실패에 출력이 쓰지 못함: 그 줄 뒤에 출력의 줄 한 번, 4, 답 없음. 둘 다 아래 「꾸러미 LOAD-4N」). EOF와 심장박동 만료는 아래 「바뀜(FU3-ENG)」의 시험들이 본다(앞에는 `tests/control/`의 `lost_control` 시험들이 0을 보았다).

**바뀜(FU3-ENG, 주도 세션의 판정 J73).** 앞의 계약은 제어 입력의 끝과 심장박동 만료의 끝 코드를 정하지 않았고, 구현은 둘 다 0이었다. 그래서 그 사이 실행이 중단되어도 끝 코드만 보는 쪽에는 정상 끝으로 보였다(정직성 6). J73:

- 제어 쪽이 세션을 닫는 정상 끝은 0이다. 진행 중인 실행이 없을 때의 제어 입력의 끝이 여기에 든다. 앱은 세션을 끝낼 때 `engine.shutdown`의 답 뒤에 입력을 닫고, 버린 세션은 입력만 닫는다(`hbs_engine_client.md`의 「FU3-ENG」).
- 진행 중인 실행(시뮬레이션, 벤치, 연습, 디버그)이 제어 상실로 중단되면 끝 코드는 실행의 중단과 같은 2다. 벤치·연습의 끝 상태가 확인되지 않은 규칙(4, 다른 코드보다 먼저)은 그대로다: 제어 상실이 끊은 실행의 접힌 끝 코드(`run.finished`의 `exit_code`)가 4면 엔진의 끝 코드도 4다.
- 심장박동 만료는 실행이 없어도 2다. 제어 쪽이 닫지 않고 말이 끊긴 끝이기 때문이다.
- `output_failed`, `protocol_fault`는 앞과 같이 2다. 그것이 끊은 실행의 접힌 끝 코드가 4면 엔진의 끝 코드는 4다(주도 세션 판정 J76: 4는 다른 코드보다 먼저, 설계 7장).
- 엔진 내부의 실패로 세션이 끝나도 같은 판단을 지난다: 그 오류의 코드나 끊긴 실행의 접힌 코드가 4면 4, 아니면 2다(FU3-ENG F2, `engine_control.rs`의 `serve`와 `Ending::failed`). 앞에는 그 오류의 코드가 바로 끝 코드라, 제어 상실이 끊은 실행의 4가 2로 가려질 수 있었다.
- 뒤에 바뀜(꾸러미 FU3-FIX-C, 리뷰 A-F6): 내부 실패가 실행을 끊은 때도 4다. 세션의 차례마다 엔진이 실행을 쥐었는지를 판단에 알리고(`Ending::turn`), 실패한 차례에 쥐었으면 그 실행의 끝은 읽지 않은 것이다. 앞에는 그 실행을 2로 끝냈다. 이 절의 머리 문장은 그 경계를 넓게 말했고(「제어 상실이나 내부 실패가 끊은 실행의 접힌 끝 코드가 4면」), 코드는 제어 상실이 끊은 실행의 접힌 코드만 읽었다.

**"진행 중인 실행"의 경계(주도 세션 판정 J75, 안전 쪽).** 엔진이 제어 상실 때 쥐고 있는 것을 코드는 실행보다 넓게 그어 왔다: 심장박동은 실행이 있거나 벤치 연결이 열려 있을 때(`Service::connected`, 연결 요청을 받은 때부터 닫힐 때까지) 재고, 열린 벤치 연결의 제어 상실은 저장한 안전 계획을 구동한다(「엔진 제어의 벤치 세션」, 판정 77절). 그래서 끝 코드도 같은 경계를 쓴다(`engine_control.rs`의 `holds`, `Ending`):

- 실행: 시작을 받아(실행 폴더 전의 걸린 시작 포함) `run.finished`나 시작 거부를 아직 보내지 않은 것. 끝을 보낸 실행은 쥔 것이 아니다. 뒤에 좁힘(판정 J96의 2, 꾸러미 BB3-FIX-FN): 심장박동은 걸린 시작 동안에도 잰다. 끝 코드는 아직 답하지 않은 시작 동안 온 제어 상실을 그 시작의 답으로 정한다. 실행 폴더가 생겨 `started`로 답하면 그 상실이 끊은 실행이고, 폴더 전에 거부되면(`not_started`) 아무것도 쥐지 않았다(`Ending::awaiting`, `started`, `rejected`). 답이 오지 않은 채 끝나면 쥔 것으로 친다(안전 쪽. 그 끝은 내부 실패뿐이고 그때는 4다). 앞에는 걸린 시작을 늘 쥔 것으로 쳐서, 입력의 끝이 거부보다 먼저 엔진에 닿으면 2였다.
- 열린 벤치 연결(그 열기 포함): 실행이 없어도 제어 상실이 그 연결을 끊는다. 0이면 저장한 안전 계획을 구동한 끝이 정상 닫기처럼 보인다. 앱의 정상 닫기는 `bench.close` 뒤의 `engine.shutdown`이거나 닫은 뒤의 입력 끝이라 0이다(창 닫기도 먼저 `bench.close`를 보낸다, `hbstudio`의 `assembly_bench.rs`).
- 쥔 것이 아니다: 탐색·사전 점검·`bench.recover`처럼 연결 없이 걸린 벤치 요청. 제어 상실이 그것을 끊지 않는다(끝까지 돈다).
- 유휴 벤치 연결은 실행 기록이 없어 그 채널 상태가 확인되지 않아도 4가 아니라 2다(J75). 그 끝 상태는 통전 기록부와 station의 마지막 채널 상태가 지닌다(판정 77절).

시험(실제 엔진): `tests/control`의 `eof_during_an_energized_exchange_safes_and_records_the_end_and_tail`과 `eof_immediately_after_start_still_finishes_the_created_record`(실행 중 EOF, 끝 상태 확인됨: 2), `a_missing_heartbeat_safes_with_its_own_recorded_reason`(실행 중 심장박동 만료: 2), `the_end_of_the_input_with_no_run_held_ends_the_engine_with_0`(악수 뒤, 끝난 실행 뒤의 EOF: 0); `tests/bench_run/interactive.rs`의 `idle_control_eof_drives_the_full_saved_plan_before_releasing_the_lock`과 `idle_heartbeat_loss_drives_the_full_saved_plan_before_releasing_the_lock`(실행 없는 열린 벤치의 EOF와 심장박동 만료: 2, 그 밖의 벤치 대화형 시험도 시험 소유자 `control_owner`가 엔진의 끝 코드로 끝나 각 끝을 본다: 닫고 `engine.shutdown`하면 0, 연결을 연 채 입력을 닫으면 2); `tests/gate/rehearsal.rs`의 `a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles`와 `a_lost_heartbeat_drives_the_bench_ladder_and_settles_the_other_device`(끊긴 연습의 멈춘 채널이 알 수 없음: 4), `a_refused_product_plan_send_waits_for_one_observed_endpoint_loss`(스스로 끝난 실행 뒤의 EOF: 0). 판단의 표는 `src/engine_control.rs`의 `ending_tests`가 본다(`each_end_of_the_control_has_the_code_of_j73`, 내부 실패는 `an_internal_failure_ends_by_the_same_judgment_and_4_comes_first`, 답하지 않은 시작 동안의 상실은 `a_loss_while_a_start_is_unanswered_waits_for_its_answer`, 끝난 입력의 줄은 `the_end_of_the_input_by_a_fault_is_said_and_its_close_is_not`). 꾸러미 BB3-FIX-FN의 실제 `hbs.exe engine` 시험(`tests/bb3_fn`, 세 언어 선택): `the_last_answer_the_engine_cannot_write_ends_it_with_2`(읽는 쪽을 닫은 stdout: 손 악수의 답을 쓰지 못함은 2와 원인 한 번. 앞에는 입력의 끝이 먼저 닿는 흔한 차례에서 0이었다. `hbs_testkit::run_closed_stdout`), `a_start_refused_before_its_folder_holds_nothing_at_the_end_of_the_input`(없는 테스트 파일의 시작 바로 뒤 입력의 끝: 두 답, 폴더 없음, 0. 앞에는 흔한 차례에서 2였다), `a_last_line_cut_by_the_end_of_the_input_is_said_and_ends_with_0`, `a_control_line_that_is_not_utf8_is_said_in_hex_after_its_separator`. 앱 쪽은 `hbs_engine_client.md`의 「FU3-ENG」. 이 시험들의 제어 쪽은 앱처럼 0.5 s마다 심장박동을 제때 보낸다(진행 사건이 이어져도, 답을 기다리는 동안에도. FU3-ENG F3): 심장박동 만료를 보는 사례는 그 사례의 위치(시뮬레이터의 준비 줄, 연습의 `Holding` 단계)까지 보내고, 그 뒤에 보내지 않는다(`tests/control`의 heartbeat 사례는 꾸러미 FU3-FIX-C부터. 리뷰 C-F5).

진행은 최신 위치로 합칠 수 있으며 판정이 아니다. run.finished는 실행 기록의 접힌 결과이며 GUI가 성공을 다시 판정하지 않는다. 제어 대화록과 가린 s1_boot 기록은 기존 run 기준과 같아야 한다(P-6). 제어 메시지 "안전 상태로"와 c_safe 대화록은 3단계에 없다(판정 5절, S3-C2a a2, wire 25절). 엔진 내부의 SessionControl::Safety를 제품 제어 프로토콜에 추가하지 않는다.

**시작 거부의 글(FX-CLI3, FX-CLI 요청 4와 FX-CLI2 요청 2).** 엔진이 실행 폴더를 만들기 전에 거부한 시작의 글은 영어와 한국어의 짝이다. 답의 바이트는 `--lang`과 상관없다. `--lang`은 엔진 stderr의 진단에만 쓴다(실행이 쓰는 적재 오류 줄 같은 것). FX-GEN2(FX-CLI3 요청 2): 실행이 폴더 전에 쓴 진단 줄은 시작 거부와 함께 언제나 엔진 stderr에 나온다. 실행 다리(`run_bridge.rs`의 `poll_output`)가 쌓인 진단을 시작의 답보다 먼저 준다(그 앞에는 답을 먼저 주어, 답을 받은 제어 소유자가 다리를 놓으면 함께 쌓인 진단이 사라질 수 있었다). 시험 `control::start_refusals_carry_the_engines_words_in_both_languages`는 stderr를 그 줄과 credit 줄 그대로 견준다. 사슬 거부(`CliError::ExpectedChain`)의 세부는 FX-CLI5부터 두 언어 글이다(`detail: LocalizedText`). 짓는 곳(`run.rs`의 `verify_expected`, `bench/selection.rs`의 `pin`)이 두 언어로 짓고, 쓰는 곳(`error_message_in`, `text::bench_error_in`, `run.rs`의 콘솔 줄)이 그 줄의 언어로 고른다. 그래서 두 언어 거부 글 안에 다른 언어의 세부가 섞이지 않는다. 시작 거부의 `data.detail`은 그 영어 세부다(`load`, 경로 없음: 앞에는 오류의 `Debug` 꼴이었다). 까닭은 `expected <n> files, read <m>` / `기대 <n>개, 읽은 <m>개`(꾸러미 UXR-L1 뒤 `<n>`이 1이면 `1 file`), `expected <경로>, read <경로>` / `기대 <경로>, 읽은 <경로>`, `a test file of a controlled run has no digest` / `제어 실행의 테스트 파일에 다이제스트가 없다`다. 시험: `src/run.rs`의 `expected_inputs_cover_each_profile_in_leaf_first_order_and_the_bundle`, `src/engine_control.rs`의 `a_profile_chain_refusal_says_its_cause_in_the_language_of_each_word`, `tests/fx_cli5/`의 `a_profile_chain_refusal_says_its_cause_in_one_language`(실제 `hbs.exe engine`, `--lang en`과 `ko`).

- `NotStarted.message`는 지금처럼 한국어 글이다(묶음 C). 거부의 `kind`와 `data`가 까닭을 다 말하지 못하는 `usage`와 `load`에는 같은 글의 두 언어가 답의 `reason {en, ko}`로 실린다(`hbs_wire.md`의 「FR 수정 FX-CLI3」). `digest_mismatch`(파일과 두 다이제스트)와 `busy`(실행)는 `data`가 까닭을 말하므로 `reason`이 없고 바이트가 그대로다(`c_digest`).
- 시작 요청이 실행 요청이 되지 못하는 까닭(`usage`)은 22.3절의 `Control` 글 꼴이다: `hbs: Engine control: Unavailable (<까닭>)` / `hbs: 엔진 제어: 쓸 수 없음(<까닭>)`. 까닭은 `run target and bench session do not agree` / `실행 대상과 벤치 세션이 맞지 않는다`, `an input path is empty` / `입력 경로가 비었다`, `invalid input digest: <원문>` / `입력 다이제스트가 올바르지 않다: <원문>`, `profile chain is empty` / `프로필 사슬이 비었다`, `tests or output parent is empty` / `테스트나 출력 부모 폴더가 비었다`, `invalid tag: <원문>` / `태그가 올바르지 않다: <원문>`, `invalid run input digest: <원문>` / `실행 입력 다이제스트가 올바르지 않다: <원문>`이다. `data.detail`은 앞처럼 영어 까닭이다.
- 실행 작업자가 폴더 전에 거부한 시작(`load`, 그 밖의 오류)의 글은 그 오류의 엔진 진단 글(`error_message_in`)을 두 언어로 지은 것이다. 파일의 다이제스트 차이는 `hbs: <경로>: digest mismatch: expected <hex>, bytes read <hex>` / `hbs: <경로>: 다이제스트가 다르다: 기대 <hex>, 읽은 바이트 <hex>`이다(한국어만 `message`로 나간다).
- `run.start`와 `run.debug_start`의 params가 그 몸이 아니면 오류 답 `invalid_request`이고 `data.detail`은 벤치 메서드처럼 철자 `invalid_body`, `data.reason`은 두 언어의 `Control` 글이다. 까닭은 `the message has no params: <받은 줄>` / `메시지에 params가 없다: <받은 줄>`, `the params are not the body of this method: <전송 오류>: <받은 줄>` / `params가 이 메서드의 몸이 아니다: <전송 오류>: <받은 줄>`(전송 오류는 8.3절 `Store(Line)`의 그 글), `the params hold members this version does not know (<멤버>, …): <받은 줄>` / `params에 이 버전이 모르는 멤버가 있다(<멤버>, …): <받은 줄>`이다. 앞에는 `detail`이 한국어 글이었다. 알림(`run.credit`, `bench.monitor_credit`)의 같은 고장을 엔진 stderr에 쓰는 진단은 이 까닭의 `Control` 글을 콘솔 언어로 쓴다(앞에는 전송 오류의 `Debug` 꼴이었다). 다른 요청(`engine.initialize`, `run.stop`, `engine.shutdown`)의 오류 답 `detail`에 실리는 까닭은 언어와 상관없이 영어다.
- 시험: `tests/control`의 `start_refusals_carry_the_engines_words_in_both_languages`(실제 `hbs.exe engine`, `--lang` 없음·`en`·`ko`: 출력 폴더 없음, 빈 입력 경로, 이름이 아닌 태그, 이 판이 모르는 대상, 없는 테스트 파일, 몸이 아닌 params, params 없음, 모르는 멤버)와 `a_digest_mismatch_returns_the_hand_refusal_without_a_run_folder`(세 언어 선택에서 `c_digest`의 바이트). 프로세스로 닿지 않는 까닭은 `engine_control::refusal_words_tests`가 대조한다: 전송이 엔진 앞에서 먼저 거부하는 것(빈 `tests`와 `profile_chain`, 64자리 16진이 아닌 다이제스트, 아는 대상과 세션의 어긋남)과, 폴더 전에 실패하는 실행 작업자의 그 밖의 오류(호스트 거부, 엔진 제어 고장)다. `hbs_engine_client`의 `replay::a_refused_start_gives_the_caller_the_engines_words_in_both_languages`가 클라이언트까지 닿음을 본다.

ConsoleSignal의 Interrupt(Ctrl+C), Break(Ctrl+Break)는 ConsoleEvent를 거쳐 정지다. Close, Logoff, Shutdown은 Windows가 준 시간 안의 안전 순서만, Suspend는 무장 중 안전 순서다. console_input 하나가 실제 OS 사건과 시험의 주입 사건을 같은 엔진 입력으로 옮긴다. 설치는 실행 파일의 run/engine/safe 길이고 N4e가 맡는다. 무장 중 절전 막기와 절전 알림 전달도 N4e/GATE가 연습 세션으로 본다(OD-90). 실제 OS 사건을 합성하지 않는다. USB 재부착은 3단계에 엔진 입력 주입까지만이며 제품 알림 연결은 4단계다.

### 22.6 팩 명령과 탐침

pack test는 기술 파일을 읽어 공통 구조·타입 검사를 통과시킨 값과 제품 벡터를 hbs_link의 적합성 세션에 준다. 실제 포트는 열지 않는다. 허용되지 않은 기술 파일 팩도 시험할 수 있다. 매니페스트 run인 코드 어댑터 팩은 허용 상태와 관계없이 위의 CodePackUnsupported로 거부하고 아무것도 띄우지 않는다(OD-55). 그 거부는 5단계 계약 39와 관문 뒤에만 바뀐다. **지금 판(문서 2차 FX-DOC3이 코드로 확인함).** 그 거부는 바뀌었다. 실행 드라이버(`run`)는 매니페스트의 `[[driver]]`가 선언한 독립 적합성 상대 `test_peer`(`conformance.md` 7절의 `test_peer` 문단, `hbs_bench.md`의 `DriverDecl::test_peer`)로 시험한다. 상대를 선언하지 않은 실행 드라이버가 하나라도 있으면 아무것도 띄우지 않고 `Pack` 오류(`<드라이버>: 실행 드라이버의 독립 적합성 상대 선언 없음`, 2)다(`src/packs/testing.rs`. 시험 `ahead::bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`가 `fixtures/s3/conformance/code_adapter`로 본다: 저장소 기록 없음, 실제 `hbs.exe`의 종료 2). 기술 파일 드라이버도 코드 명령도 없는 팩은 `시험할 기술 파일 드라이버 없음`이다.

능력마다 고른 언어의 `Declared` / `선언됨` 또는 `Matches own simulation` / `자기 시뮬레이션과 일치`를 출력하고(판단 D-17), 실패는 vector id/단계/원인/송신·수신 원문 바이트를 보인다. 원인 글은 고른 언어 하나다(뒤에 바뀜: FU-ENG, main `6ca81d7`, `conformance.md` 2절). 줄의 꼴(`step`, `sent=`, `received=`)과 원인의 종류 `conformance_failed`는 언어와 상관없이 그대로다. 결과는 팩 id·판·digest·driver별 PC 저장소에 적는다. run.jsonl은 없다. 다른 digest의 증거는 Declared다. --require verified는 모든 사용 능력의 실장비 검증을 요구한다. 이 판이 기록하는 수준은 선언됨과 자기 시뮬레이션과 일치뿐이므로 시뮬레이션과 벤치 실행 모두 사전 점검 거부(종료 2)다. 거부 줄의 까닭은 이 사실을 고른 언어로 말하고 개발 단계 낱말을 쓰지 않는다. 기록의 거절 `subject`는 `--require verified`다(FR-FNB-24, FR-GAP-6).

pack enable은 매니페스트의 실행 줄, 명시한 인터프리터 경로, 통신 수단, 라이선스, 해시와 해시가 덮지 못하는 외부 코드/장비를 먼저 보인다. stdin 한 줄의 팩 id가 정확히 일치할 때만 그 현재 digest를 기록한다. 다른 id나 EOF는 허용을 기록하지 않는다. 인터프리터 선언에는 명시한 절대 경로가 필수이며 PATH 검색은 없다. 개발 중 상태를 만드는 CLI 선택은 없다. 뒤에 바뀜(꾸러미 PKX, ADR 0060): `pack dev`가 만들고 `pack disable`이 거둔다(끝의 「꾸러미 PKX」).

pack list는 제품·사용자·프로젝트 자리와 상태를 보인다. 고정 문구는 ux 3절을 그대로 쓴다. 제품 확인됨을 미검증으로 보이거나 읽지 않은 자리를 빈 성공으로 바꾸지 않는다. 링크한 팩 폴더의 거부와 레지스트리 문제도 이유를 남긴다. 뒤에 더함(꾸러미 BB3-FIX-FN, 검토 BB3-FN의 F8): 준 프로젝트 폴더가 폴더가 아니면(없거나 파일이면) 그 위의 프로젝트를 찾지 않고 `hbs: Pack <폴더>: Unavailable (No such folder)` / `hbs: 팩 <폴더>: 쓸 수 없음(폴더 없음)`으로 거부한다(종료 2, 목록 없음). 있는 폴더가 어느 프로젝트에도 들지 않으면 앞처럼 `No project file` / `프로젝트 파일 없음`이다. 앞에는 프로젝트 안의 없는 하위 폴더가 그 프로젝트의 팩을 0으로 보였고, 프로젝트 밖의 없는 폴더는 `프로젝트 파일 없음`이었다. 시험: `tests/pack_commands`의 `list_of_a_folder_that_is_not_there_is_refused_and_lists_nothing`. 뒤에 더함(꾸러미 REV-CSV1, ADR 0066): 대응표(`csv-map.toml`)가 레지스트리에 든 선택된 팩은 그 팩의 줄 바로 아래에 대응표 줄 하나를 둔다: `  CSV map: <n> commands` / `  대응표: 명령 <n>개`(꾸러미 UXR-L1 뒤 `<n>`이 1이면 `1 command`), 그 대응표가 다른 팩의 타입을 가리키면 ` · types of other packs: can@1 (std), …` / ` · 바깥 타입: can@1(std), …`가 붙는다(타입 id 차례, 괄호는 그 타입을 주는 선택된 팩, 없으면 `(no selected pack)` / `(선택된 팩 없음)`). 값은 `Registry::csv_maps`다. 선택되지 않은 팩과 대응표를 읽지 못한 팩에는 줄이 없다(읽지 못함은 레지스트리 문제 줄이 말한다). 끝 코드는 그대로다. 시험: `tests/convert`의 `external_csv_conventions_and_a_map_of_another_pack_s_type_convert`.

probe는 지정한 벤치의 장비에 대해 선언된 열기 효과를 보이고 장비 잠금, 열기, 제어선 보고와 신원 질의를 수행한다. TRACE32는 5단계 몫이다. 탐침은 보낸 바이트, 받은 원문, 신원 상태를 보여도 검증 수준을 올리거나 저장하지 않는다. 글은 `hbs: 검증 수준 올리기: 쓸 수 없음(3단계 탐침은 검증 수준을 바꾸지 않음)`이다. 소유자의 실제 실행은 소유자 확인 필요다.

#### 22.6.1 Modbus TCP와 레지스터의 pack test (FX-CONF, 판정 99의 GEN-R-13)

`modbus_tcp` 프레이밍과 `reg` 자리(`hbs_bench.md` 32.3.1, 32.5.1)를 쓰는 기술 파일도 pack test가 시험한다. CLI의 몫은 바뀌지 않는다(선언의 투영, 수치 입력 1의 투영, 결과 저장). 프레이밍·트랜잭션·유닛·레지스터 철자는 적합성 상대의 몫이다(`hbs_link.md` 「적합성 상대의 Modbus TCP와 레지스터」).

- FX-FMT의 시험 팩 `fixtures/s9/register/pack/`(상대의 `[sim]`을 더했다)과 새 제품 템플릿 `templates/modbus_tcp_supply`(`템플릿(미검증)`, std `supply@1`, 지어낸 레지스터 지도, 16비트 부호 없는 0.01 V·0.001 A)가 실제 제품 드라이버와 독립 시뮬레이터에 대어 모든 능력 `자기 시뮬레이션과 일치`로 통과한다. 실장비 검증이 아니다.
- 틀린 답을 넣은 템플릿 사본은 `failed`이고 실패 줄이 원인과 송수신 원문을 말한다: 예외 답(`the device refused the call (outcome rejected)`), 틀린 레지스터 값(`independent twin differs`), 길이가 다른 답(`reply does not match the whole declared template`). 트랜잭션 번호의 어긋남은 상대가 이름 붙인다(`hbs_link.md`). 뒤에 바뀜(FU-ENG, main `6ca81d7`): 원인은 고른 언어 하나다. 예외 답은 `the device refused the call (outcome rejected)` / `장비가 호출을 거부했다(outcome rejected)`, 틀린 레지스터 값은 `independent twin differs` / `독립 쌍둥이와 다르다`, 길이가 다른 답은 `expected successful response` / `성공 응답이어야 한다` 뒤에 드라이버의 답 원문(그 안의 `reply does not match the whole declared template`은 드라이버의 글 그대로)이다.
- 시험: `tests/fx_conf`. pack test는 `hbs.exe pack test`가 부르는 함수(`hbs_cli::pack_test`)를 시험의 사례 폴더 아래 PC 저장 뿌리로 부르며, 드라이버(`hbs-driver-std.exe`)와 시뮬레이터(`hbs-sim.exe`)는 실제 프로세스다. 실행 파일 `hbs.exe` 자체로 끝까지 돌리면 이 PC의 실제 PC 저장소에 결과를 쓰므로 시험은 그렇게 하지 않는다. 템플릿은 실리는 템플릿 모음의 여덟째이며, 파일·팩 digest 손 기준은 `fixtures/s4/transport/templates.digests` 판 3이고 `tests/conformance_data`가 다른 일곱과 함께 본다(FX-CONF 수정 회차 1). 뒤에 바뀜(FU-ENG, main `6ca81d7`): 그 손 기준은 판 4(`conformance/debugger@1.vectors`의 줄을 더함)이고 `tests/conformance_data`가 `conformance/`의 벡터 파일마다 줄이 있는지도 본다. 실패 줄의 두 언어는 `modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`(한국어)와 `the_failures_of_the_modbus_tcp_copies_read_in_english_when_english_is_selected`(영어, 감독된 작업자가 영어를 고른다)가 본다.
- 통과 실행은 Modbus TCP의 잘못된 답 둘(`hbs_link.md`)이 돌았다는 노트를 남긴다: `Modbus TCP answer to another transaction: …` / `Modbus TCP 다른 트랜잭션의 답: …`, `Modbus TCP exception reply: …` / `Modbus TCP 예외 답: …`. 통과 시험이 두 노트를 본다.

### 22.7 b2 검증과 다음 행

명령 시험은 인자 충돌·오류 코드·설치 옆 실행 파일 위치와 실제 팩·탐침·단독 안전 명령의 결과를 확인한다. 벤치 실행의 안전 관문과 각 시험의 확인 범위는 `safety-gate.md`에 있다. 5단계 코드 명령의 사전 점검 거부는 그 계약을 따른다.

### 22.8 N4e 구현과 작은 계약 보완

- 제어 소유자와 실행 작업자는 별도 스레드다. stdio는 rpc의 Server 하나가 소유하며, 실행 작업자는 기존 run 경로를 공유한다. 시작 폴더를 배타로 만든 직후 Started를 게시한다. 그 뒤 기록 파일 열기·입력 저장·머리 쓰기 실패도 NotStarted로 바꾸지 않는다. 테스트 해시, leaf부터의 프로필 경로·해시·개수·순서, 합친 input digest를 모두 검사한 뒤에만 폴더를 만든다.
- 첫 test 진행 하나와 최신 진행 하나만 보관하고, credit은 1까지다. 끝남은 credit을 기다리지 않으며 기록의 fold만 전한다. show도 fold_run을 써서 기록 전체를 메모리에 적재하지 않는다. busy인 shutdown은 실행을 끝내지 않는다. 잘못된 대상의 거부는 요청의 대상 값을 보존한다.
- 심장박동 한도는 3000 ms다. 제어 EOF·심장박동 만료·출력 실패는 ControlLost 입력이다. 기록과 장비 IO가 제어를 막지 않고, 출력 칸이 찼을 때도 실행 작업자의 안전화는 계속된다. 실행 파일의 EngineDiagnostics는 16개 × 최대 rpc 줄 크기의 유한 큐와 별도 stderr 작성자를 사용한다. 라이브러리 engine의 err는 메모리 작성자나 이 비차단 작성자를 받는다. 완료 때 출력 쓰기를 기다리는 상한은 5 s이며 OS가 보장하는 안전 시간이 아니다.
- console_input은 OS와 시험의 공통 변환이다. run_console은 라이브러리 run 위에 알림 소유권을 더하며, main의 run과 engine 작업자가 SetConsoleCtrlHandler와 PowerRegisterSuspendResumeNotification을 설치·해제한다. close/logoff/shutdown callback은 실행 작업 완료를 최대 5 s 기다린다. 무장 상태에만 SetThreadExecutionState의 ES_SYSTEM_REQUIRED를 요청하며 무장 해제·종료에서 해제한다. 실제 콘솔 닫기·절전 사건은 소유자 확인 필요다.
- 기록 또는 첨부 실패는 최초 오류를 보존하고 RecordFailed를 엔진에 전달한다. 아직 보내지 않은 일반 호출은 NotSent로 끝내며 새 통전을 보내지 않는다. 진행 중 호출은 취소와 기한을 거쳐 안전화·선언된 안전 되읽기를 계속한다. 더는 기록을 덧붙이지 않고 종료 4를 보존한다. 이미 PortLost로 끝난 엔진의 기록 실패는 기존 미결 교환 정리와 저장된 안전 계획의 중단 경로를 따른다. 안전 사다리의 다중 접속점·PC 일지 통합은 GATE의 연습 호스트에서 함께 닫는다.
- 제어와 콘솔 입력은 장비 답을 받으며 진단을 쓰는 동안 들어올 수도 있다. 답으로 다음 계획 동작을 만들기 전에 그 입력을 적용한다. 주입한 Interrupt/Break는 stop과 같은 기록, Close는 teardown 없이 안전화만의 기록이다.

검증: CLI control 시험은 다섯 기준 제어 대화록, 실제 s1_boot 기록, 시작 직후 EOF, 통전 중 EOF, 심장박동 만료, 실제 미독 stdout 파이프를 검사한다. console 시험은 정지와 콘솔 주입의 기록 비교 및 무장된 연습 엔진의 Suspend→무장 해제→절전 방지 해제를 검사한다. expected_inputs 시험은 부모 파일의 해시·사슬 순서·개수·묶음 해시 누락을 잡는다. engine_client의 real 시험은 실제 클라이언트와 실제 엔진·시뮬레이터를 잇는다. 기준 대본 cancel_safe_sim.script와 stop_safe_sim.script는 손으로 적은 요청·응답이며 실제 OS 사건이나 장비 검증을 뜻하지 않는다.

### 22.9 N6 구현과 작은 계약 보완

N6가 팩 명령과 image/require 선택을 구현했고, S3-ON이 probe와 safe를 독립 명령으로 연결했다. run의 image 교체는 프로필이 선언한 이미지에만 적용하고 원래 format/base/sha256 고정을 유지한다. 머리와 사전 점검은 교체 파일의 실제 해시를 쓴다. 이름 중복이나 미선언 이미지는 RunOption 오류이며 실행 폴더를 만들지 않는다. verified는 verification-unavailable 사전 점검 거부와 tail을 기록하고 simulator를 시작하지 않는다. 3단계 벤치도 같은 요구를 만족할 수 없다.

| 추가 오류 | 글 / 코드 |
|---|---|
| RunOption { option, detail } | hbs: <선택>: 쓸 수 없음(<이유>), 2 |
| GroupReach { detail } | hbs: 팩 명령 도달: 쓸 수 없음(<이유>), 2 |
| MachineHost { detail } | hbs: PC 저장소: 쓸 수 없음(<이유>), 2. Busy는 세션 <이름>가 사용 중을 포함 |

팩 허용은 사용자 `<id>/<version>` 또는 프로젝트 `.hbstudio/packs/<id>`의 설치된 폴더에만 기록한다. 제품 팩은 설치 확인 표의 몫이다. 매니페스트가 인터프리터를 선언하면 명시한 절대 경로를 표시·기록하고 실행하지 않는다. id 확인은 최대 4096바이트의 LF 또는 CRLF 한 줄이며 공백을 자르지 않는다. EOF와 다른 id는 쓰기 없음이다. 확인 뒤 파일을 다시 읽어 digest가 바뀌면 거부한다. list는 세 자리의 항목과 레지스트리 문제를 표시하며 읽기 실패는 종료 2다. 선택하지 않은 자리의 PlaceNotRead도 이유를 표시하고, 그 사실 자체는 오류 종료로 만들지 않는다. Enabled의 표시 `허용 기록`은 검증 수준이 아닌 저장 사실이다.

pack test는 설치된 제품 선언과 명시한 팩 한 개로만 레지스트리를 짓는다. 코드 어댑터는 나열된 실행 파일을 읽기 전 매니페스트에서 거부한다. 독립 쌍둥이에 주는 타입 원문은 레지스트리가 선택한 제공 팩의 id·판·digest와 일치해야 한다. 임시 입력은 명시한 PC 저장 뿌리의 conformance-work/<pid>-<serial>에 create_new로 만들고 자기 파일만 지운다. 결과는 기존 적합성 표에 저장한다. 필수 수치 매개변수에 default/range가 없을 때 CLI가 명시적 메모리 시험 입력 1(해당 차원의 factor=1 단위)을 투영하고 선택 출처를 출력한다. 실제 장비 값이나 기본값으로 쓰지 않는다. 그 밖의 필수 입력을 선택할 근거가 없으면 실패한다.

저장 능력 이름은 base, safety_eof, group_<그룹 이름>으로 대응한다. Group(base)와 Base는 다르다. session_evidence는 세션의 각 장비와 현재 ConformanceKey를 받아 저장된 유효 수준을 엔진의 CapabilityVerification으로 옮긴다. 빠진 능력·기록·다른 digest는 Declared다. 전달받은 수준을 보존하지 않는다. 허가는 id로 읽고 모든 결합값·만료·watchdog 예외를 그대로 SessionPermit에 옮긴다. 승인 판단은 엔진이 한다. permit을 만드는 제품 API는 없다.

MachineLocks는 정규 주소 키를 중복 없이 취득하고, 실패하면 이미 얻은 잠금의 해제를 시도하며 실패 원인도 남긴다. 호스트는 rpc의 PID·생성 표식 관찰을 저장소에 값으로 준다. 엔진이나 어댑터 중 하나라도 살아 있거나 생존이 불명이면 잠금을 빼앗지 않는다. probe는 이 경로로 잠금을 확인한 뒤 P-1에서 해제하고 종료 2다.

OrphanRecovery는 다음 호스트의 첫 관찰 시각을 주입한 단조 시계로 기억한다. 같은 어댑터를 기록한 모든 엔진의 종료가 확인되어야 하며, 첫 관찰부터 기록된 EOF 기한 중 가장 긴 값이 지난 뒤에만 rpc::end_recorded를 부른다. 기한 없음·0·넘침·생존 불명은 종료 권한이 아니다. 살아 있는 엔진이 다시 관찰되면 첫 관찰을 버린다. 검사에는 기다림·폴링·자동 재시도가 없고 호스트의 다음 사건에서 다시 호출한다. GATE는 이 호스트 함수와 실제 감독 프로세스를 이어 시험하고 ON이 벤치 세션 조립에서 사용한다.

손 기준 fixtures/s3/cli/n6.cases와 conformance/refusals.cases의 입력을 CLI 시험이 사용한다. 새 시험은 선택값 무시, 변경된 digest의 승격 유지, 잘못된 id의 기록, 사용자 자리 누락, 살아 있는 어댑터의 잠금 탈취, EOF 기한 전 종료, 코드 어댑터 시작, 잘못된 바이트 상대의 통과를 각각 잡는다. 실장비·COM·GUI 확인은 포함하지 않는다.

### 벤치 실행과 단독 명령 (S3-ON, 판정 43–46)

실행은 `run … --dut <파일> --bench <파일> --arm <허가 id> --out <폴더>`이다. 선택한 장비마다 열기 요청 전에 기술 파일에 선언된 열기 효과를 표시한다. 지정한 허가를 실제 장비·신원·안전 지문에 대조한다. `--require verified`는 3단계에서 장비를 열기 전 사전 점검 거부다.

`probe --bench <파일>`은 선언한 target 기본값만 쓰며 각 장비를 열기 전에 선언한 열기 효과를 표시한다. 기본값 없는 필수 키가 있으면 그 장비를 열기 전에 키를 이름 댄다. 장비마다 보낸 바이트, 실제 읽은 바이트(있으면 순서대로 16진수와 해석 가능한 글), 어댑터가 보고한 신원 객체와 비교 상태를 따로 보인다. 받은 바이트가 없으면 없다고 보인다. 탐침은 검증 수준을 올리지 않는다.

`safe --bench <파일>`은 DUT 인자 없이 정규형 벤치 주소와 unit에 해당하는 통전 기록부를 읽는다. 장비마다 선언한 열기 효과를 열기 요청 전에 표시한다. 장비 잠금을 받고 드라이버, 기록한 열기 target과 현재 선언, 신원을 대조한다. 열기 값이 없거나 받아들일 수 없거나 신원이 불일치하면 그 장비에 지령하지 않고 이유를 보인다. 기록한 끝점과 채널에 저장된 차례·시작 지연·유예로 안전 동작을 보내고 엔진의 선언된 읽기로 확인한다. 지령하지 못하면 장비·채널·까닭을 보인다. 확인됨 또는 확인 능력이 없는 장비의 지령됨에서 해당 의도를 정산한다. 장비의 모든 채널을 정산한 뒤에만 `device.close`를 보낸다. 확인이나 기록부 정산이 실패하거나 끝 상태가 정해지지 않은 채널이 남으면 연결의 EOF로 저장된 안전 계획을 실행한다(판정 70). 기록부가 이 벤치(파일의 이름)로 적은 통전 항목 가운데 파일의 어느 장비 주소·unit에도 맞지 않은 것(앞 세션 뒤 고친 파일, 같은 이름의 다른 파일, 장비를 뺀 파일)과 안전 계획이 없는 것은 항목마다 줄 `<장비> <끝점> <채널> · Safety unconfirmed · <까닭>` / `<장비> <끝점> <채널> · 안전 미확인 · <까닭>`이다(이름은 기록부의 것, 까닭은 `no device matches the stored address and unit` / `저장한 주소와 unit에 해당하는 장비 없음` 또는 `No safety plan` / `안전 계획 없음`). 그 항목에는 지령하지 않고 기록부에 남긴다. 같은 경우의 버스 열기 의도와 같다(FX-SAFE 수정 회차 2의 F6). 모두 확인됨, 해당 주소의 빈 기록부, 이 벤치의 맞지 않은 항목 없음이 함께일 때 종료 0이다. 일부 미확인·미지령과 맞지 않은 항목은 4, 명령 자체의 오류는 2다. 그래서 맞는 것도 맞지 않은 이 벤치의 항목도 없을 때에만 줄 「이 벤치에 주소가 일치하는 통전 기록부 항목 없음」과 종료 0이다.

#### 연결 없이 안전 상태로: 엔진 모드의 `bench.recover` (꾸러미 FX-SAFE, 판정 96 물결 3, FR-GAP-12)

- **한 길.** 엔진 모드의 `bench.recover`(`hbs_wire.md` 29.1)는 `safe --bench <파일>`과 같은 함수(`bench/recovery.rs`의 `recover`)를 돈다. 그 함수가 줄을 쓰는 자리에서 같은 사실을 답(`RecoveryReport`)에 적는다: 기록부 항목마다 기록된 이름 다섯, 이른 끝 상태(안전 동작을 보내지 않았으면 없음), 엔진이 그 항목을 지웠는지, 어댑터의 까닭, 엔진의 두 언어 까닭. 버스 열기 의도와, 채널 결과 뒤의 장비 장애(닫기·어댑터 끝 확인 실패)도 따로 적는다. 기록부가 파일의 벤치 이름으로 적은 통전 항목 가운데 파일의 장비가 맞히지 못한 것(다른 주소나 unit, 파일에 없는 장비, 계획 없음)은 그 `안전 미확인` 줄을 쓰는 자리에서, 곧 맞은 장비의 결과보다 먼저 끝 상태 없이 까닭과 함께 적는다(FX-SAFE 수정 회차 1의 F1, 회차 2의 F6). `all_confirmed`는 명령줄의 종료 0이다. 장치 포트가 겹치는 까닭(`distinct_ports`)은 이제 두 언어 글이고, 명령줄은 고른 언어의 것을 쓴다.
- **엔진 모드.** 벤치 작업자가 받는다(`Command::Recover`, Urgent 칸, 세대 없음). 열린 벤치가 있으면 `busy / bench_connected`다. 줄은 엔진의 진단 출력으로 가고, 그 큐가 넘쳐도 복구를 끊지 않는다(큐가 제 장애로 알린다). 명령 자체의 오류(파일, 저장소)는 다른 벤치 요청처럼 오류 답이다. 장비·잠금·기록부의 동작은 명령줄과 같아서, 실장비의 관문 상태와 가드도 그대로다.
- 시험: `tests/bench_run/interactive/recovery.rs`(실제 `hbs.exe engine` 라이브러리, 표준 드라이버, 루프백 재생 상대, 시험의 PC 저장소): 확인과 정산, 명령줄과 같은 장비 바이트, 없는 벤치 파일의 `io` 거부(`a_recovery_without_a_connection_confirms_by_readback_and_clears_only_that_channel`), 실패한 확인 읽기와 남는 항목과 EOF의 둘째 STOP(`a_failed_readback_is_failed_in_the_answer_and_leaves_the_ledger_entry`), 닿지 못한 채널의 두 언어 까닭(`a_channel_the_engine_cannot_reach_has_no_end_state_and_its_cause_in_both_languages`), 파일이 맞히지 못한 이 벤치의 항목(아무것도 맞지 않을 때와 일부만 맞을 때의 답, 같은 파일의 명령줄 `안전 미확인` 줄과 종료 4, 「항목 없음」 줄이 없음)(`an_entry_of_the_bench_its_file_does_not_match_is_named_and_nothing_reads_as_confirmed`). `src/bench/service.rs`의 `a_recovery_takes_the_urgent_slot_and_names_no_session`. 명령줄 `safe`의 기존 시험(`bench_run::standalone_safe_*`, `unreadable_equipment_registry_names_each_unconfirmed_channel`, `two_units_on_one_port_are_refused_by_name_before_opening` 등)은 그대로 통과한다.

테스트 시작 전 마지막 무장 사건이 거부로 남으면 요약은 그 까닭과 장비·한계의 글을 보이고 종료 2다. 미확인 끝 상태는 4가 우선한다. 같은 사실의 기록 줄을 추가하지 않는다(판정 48).

세 벤치 진입점은 잠금 전에 생존 의도를 벤치·장비·끝점·채널·역할·세션 이름과 함께 알린다. 통전 의도에는 해당 벤치 파일의 `hbs safe --bench <파일>`을 제안하고 끊긴 굽기는 `이미지 상태 알 수 없음`을 표시한다. 기록된 어댑터와 소유 엔진의 PID·생성 표식을 확인하고, 모든 소유 엔진 종료와 선언된 EOF 기한 경과를 확인한 뒤 end_recorded한다. 무장과 안전 의도 정산은 별도다.

3단계 한계: 같은 정규형 포트를 공유하는 서로 다른 장비는 국번이 달라도 함께 열기 전에 두 장비와 포트를 이름 대어 거부한다. 한 어댑터의 여러 인스턴스와 엔진 모드의 벤치 세션 제어는 4단계다.

#### 벤치 호스트의 대기와 스트림 메시지 (FX-BENCH, FR 판정 96의 D-2 (c))

- 엔진이 `WaitUntil { at }`을 내고 아직 답하지 않은 동안 장비의 스트림 메시지가 오면, 호스트는 그 메시지를 `Input::Stream`으로 넘긴 뒤 곧 `TimeReached { now }`(같은 지금)를 준다. 그 대기는 답한 것으로 끝난다.
- 호스트는 대기의 사본을 두지 않는다. 걸린 대기는 언제나 `Engine::waiting_until()`에서 읽는다(`hbs_engine.md` 4.1절의 "거둔 대기"): 그 시각이 지나면 `TimeReached`를 주고, 스트림 메시지 뒤의 이른 답도 그것이 `Some`일 때만 준다. 엔진은 사람의 정지, 일시 정지, 재개, 안전화의 시작에서 대기를 효과 없이 거둔다. 그 뒤에 온 메시지는 기록될 뿐 어느 대기에도 답하지 않는다(FX-BENCH 수정 회차, 검토의 F1. 첫 회차와 그 전의 호스트는 `WaitUntil`의 사본에 답해 실행이 `IncompleteBench`로 끊겼다). 엔진은 그 순간까지 판정하고, 아직 기다릴 것이 있으면 새 `WaitUntil`을 낸다(`hbs_engine.md` 16.3절의 V5, 5.3.1절). 그래서 사건이 창의 줄을 모두 정하면 창은 그 사건의 순간에 끝나고 다음 줄이 돈다. 전에는 대기의 시각까지 기다렸다.
- 대화형 벤치 세션(엔진 제어)도 같은 구동 고리라 같다.
- 시험: `fx_bench::an_event_that_decides_the_window_ends_it_on_a_bench`(실제 `hbs-driver-std.exe`와 루프백 재생 상대, 10분 창), `bench_run::interactive::fx_bench`의 둘(정지 뒤 정리의 호출 동안 온 메시지, 일시 정지 중에 온 메시지).

#### 벤치 호스트의 보호 선언 (FX-D26, FR 판정 99의 판단 D-26)

벤치 호스트는 보호와 워치독을 그룹 이름 글자로 고르지 않는다. 타입의 선언(`hbs_catalog.md` 16.5.1절)만 읽는다.

- **보호 되읽기**(`SessionDevice::protection_readback`, 엔진의 17.5절 5): 무장이 쓸 동작(`bench::observation::arming_verbs`: 타입이 `protects`를 선언하고 드라이버가 선언하고 연 역할이 알린 그룹의 `setpoint` 동작)이 모두 `confirmed_by`를 가지고 그 읽기를 기술 파일이 선언하면 참이다. 엔진의 무장과 같은 동작을 본다.
- **"소프트웨어 한계뿐" 근거**(관찰의 `software_only`): `feeds`나 한계가 있는 역할은, 그 끝점이 알리고 드라이버가 선언한 그룹 가운데 타입이 `protects = "hardware"`로 선언한 그룹이 없으면 그 레일과 한계마다 이 근거를 받는다(`bench::observation::protects_hardware`). 이름이 `protection`인 보통 그룹은 하드웨어 보호가 아니다. 그 판단은 역할을 묶는 자리(`bench::execute`의 `bind`)에서 그 타입으로 한 번 하고 `Route::hardware`에 둔다. 관찰(`observation::opened`)은 그것을 읽는다. 묶인 경로가 없는 역할은 보호를 알지 못하므로 소프트웨어 한계뿐이다(그런 역할은 바인딩이 만들지 않는다. 첫 회차의 "역할의 장비 타입 없음" 오류 길은 수정 회차 1에서 없어졌다: 바인딩이 이미 타입을 찾은 뒤라 지날 수 없는 길이었다, 검토 F3).
- 제품 std 0.6.0의 `supply`는 두 그룹에 선언을 달아 결과가 이름으로 고르던 때와 같다(지금 판 0.7.1에도 그 선언은 그대로다. 0.7.0은 쌍둥이의 줄만, 0.7.1은 매니페스트의 판과 라이선스만 바꿨다, `hbs_catalog.md` 17.6절, 17.7절): `bench_run::interactive::protection::arming_queries_health_and_writes_then_reads_each_protection_and_watchdog`(제품 자리의 std, 루프백 재생 상대, 장비 바이트 대조)와 `a_limit_without_device_protection_names_the_software_only_bound`가 바뀌지 않고 통과한다. std가 `Product`로 확인되므로 `pack_not_allowed`가 되지 않는다(`hbs_files.md` 33절의 시험 `the_repository_s_std_pack_is_product`).
- 시험: `src/fixtures/protection_tests.rs`(`bench::observation`의 시험 모듈)의 둘(동결 supply의 보통 그룹, 제품 supply, 이름을 `guard`·`dog`로 바꾼 supply로 쓰일 동작과 하드웨어 보호의 답). 부르는 자리의 시험(수정 회차 1, 검토 F3): `bench_run::interactive::declared_groups`의 둘이 손 팩 `fixtures/s7/d26/`(타입 `example.psu@1`: `guard`는 `protects = "hardware"`, `protection`은 선언 없음)을 프로젝트 팩으로 허용하고 실제 `hbs-driver-std.exe`와 루프백 재생 상대로 연결한다. 드라이버 그룹이 `["guard"]`면 `software_only` 근거가 없고 보호 되읽기가 거짓이다(`cap`의 확인 읽기를 기술 파일이 선언하지 않는다). `["protection"]`이면 `rail.vbat`의 `software_only` 근거가 서고 되읽기가 참이다. 관찰이나 되읽기 거르기를 이름 `protection`·`watchdog`으로 되돌리면 실패한다.

### 엔진 제어의 벤치 세션 (4단계)

제어 악수가 허용하는 대상은 시뮬레이션과 벤치다. 사전 점검은 저장한 벤치와 DUT 사슬의 모든 지문 및 프로젝트 팩을 확인한다. 탐색은 선택한 드라이버의 초기화와 후보 목록 조회만 수행하며 장비 파일을 열거나 잠금을 취하지 않는다. 빈 목록, 탐색 오류, 드라이버 종료 오류를 구분한다.

연결은 주소 잠금, 드라이버 열기, 신원 관찰과 전체 안전 계획 저장을 거쳐 미무장 상태를 발행한다. 무장·실행·무인 허가 발급 때 저장된 입력을 다시 읽는다. 기존 연결의 장비 열기 조건·신원·배선과 새 입력의 안전 지문을 대조한다. 안전 조건 변경은 승인을 철회하고 안전 확인을 시작한다. 주석·변수 등 안전과 무관한 편집 뒤에도 같은 승인이 유효하다. 각 실행은 그 실행이 지정한 최신 입력 바이트를 따로 고정한다. 발급은 엔진이 현재 확인한 신원·안전 지문 및 만료에 묶인다. 시험을 지정한 허가에는 같은 벤치에서 검증한 입력 묶음 지문이 필요하다.

실행 중과 실행 사이 모두 제어 통로 유실과 심장박동 만료는 저장한 안전 계획을 구동한다. 안전 요청의 채널별 종결과 연결 해제는 별도 관찰이다. 정상 닫기는 확인 뒤 장비를 해제하고 잠금을 반환한 다음 응답한다. 실행 종료 알림은 기록을 접은 결과를 싣는다.

### 엔진 제어의 시뮬레이션 실행 모니터 (FX-SIMMON, FR 판정 97)

`"monitor":true`로 구독한 시뮬레이션 시작(`run.start`, `run.debug_start`)의 쌍둥이 값을 `run.monitor`로 보낸다(꼴과 흐름은 `hbs_wire.md`의 「FX-SIMMON · 시뮬레이션 실행의 모니터」).

- **같은 투영.** 벤치 연결의 투영(`bench/monitor.rs`)을 크레이트의 `src/monitor.rs`로 옮겨 두 세션이 함께 쓴다. 세션(`MonitorSession`), 원천, 배치 시계만 다르다: 벤치는 `Monitor::bench(세대)`(원천 `bench`, 엔진 시계), 실행은 `Monitor::new(Run(id), simulated, 실행 시계)`다. 기록이 받은 증거만 비춘다: 읽기 줄은 그 값들, 구독한 스트림의 사건은 그 항목, 장비 연결이 메시지 밖에 쓴 줄은 콘솔이다. 읽기를 새로 일정에 넣지 않는다. 보내지 않은 배치의 대기열(`MonitorQueue`: 확인 없는 배치 하나, 여덟 개 보관, 넘친 배치의 유실 수)도 같은 코드다.
- **실행 쪽.** 구독한 시작의 실행 다리(`RunBridge::with_monitor`)가 그 실행의 투영과 대기열을 가진다. 시뮬레이션 세션(`session.rs`)이 기록이 받은 줄마다 호스트의 지금(가상)과 실행 시계로 다리에 넘기고(`monitored`), 링크가 시뮬레이터 연결에 대해 `err`에 쓰는 것(그 stderr, `log` 줄, 링크의 알림)을 같은 다리의 콘솔로 넘긴다(`monitored_lines`. 호스트 자신의 줄은 넘기지 않는다). 그 바이트는 조각으로 온다(링크가 말하는 줄은 글과 줄바꿈 두 번에 쓰이고, stderr는 받은 그대로다). 다리가 줄바꿈까지 모아 온전한 줄만 배치에 싣는다: 줄을 끝내지 않은 조각은 배치를 짓지 않고, 한 번의 쓰기가 끝낸 줄들이 배치 하나이며, 줄바꿈 없이 남은 마지막 줄은 실행의 끝(`run.finished` 전)에 그대로 간다. 줄바꿈 없는 한 줄은 `CONSOLE_LINE_BYTES_MAX`(4096 바이트, 코드 상수) 조각으로 간다. 시뮬레이터가 그런 줄을 쓰지 않는 보통 실행에서는 콘솔이 비고, 쌍둥이 콘솔(`console` 타입 역할)이 낸 줄은 그 구독의 스트림 항목이라 읽기 행(`uart.line.text`)으로 비친다(벤치의 콘솔 장비와 같다).
- **제어 소유자.** 다리의 대기열이 확인을 받으면 다음 배치를 내고(`run.monitor_credit`은 실행 중인 실행의 다리에만 간다), 실행이 끝나 `run.finished`가 서 있으면 남은 배치를 확인 없이 먼저 보낸다. 끝난 실행의 확인은 효력이 없다. 투영이 순번을 다 쓰면 모니터만 끝나고 그 까닭이 엔진 진단 줄이다. 실행과 기록은 그대로 간다.
- **기록과 무관.** 모니터는 기록을 읽거나 쓰지 않는다. 같은 실행을 구독하든 않든 기록 줄(머리의 실행 id·시작 시각·입력 경로를 가린 것), 끝, 종료 코드가 같다.
- **시험.** `src/monitor.rs`의 단위 시험(실행의 원천·시계·콘솔, 대기열의 확인·유실·끝의 보냄), `src/session.rs`의 `monitor_lines`(링크가 말한 한 줄이 배치 하나, 여러 쓰기와 호출에 나뉜 줄, 쓰기 사이에 나뉜 CR LF, 끝의 남은 줄과 긴 줄의 조각), `tests/fx_simmon`(실제 `hbs.exe engine`과 `hbs-sim.exe`, 손 프로젝트 `fixtures/s9/sim_monitor/project`: 배치와 `run.finished`가 손 대화록의 바이트, 구독한 실행과 하지 않은 실행의 기록이 같음, 구독하지 않으면 배치 없음). 벤치의 시험(`tests/bench_run`의 모니터 스트림, `tests/fx_cli2`의 두 언어 소스 검사는 `monitor.rs`를 읽는다)은 그대로다.

### 엔진 제어의 멈춤 들여다보기 (FX-LIVE, FR-GAP-5, FR-UXB-1)

`"inspect":true`로 청한 디버그 시작(`run.debug_start`, 시뮬레이션과 벤치)의 멈춤 관찰에 엔진의 들여다보기를 싣는다(꼴은 `hbs_wire.md`의 「FX-LIVE · 멈춤의 들여다보기」, 엔진 쪽은 `hbs_engine.md`의 같은 이름의 절).

- **실행 다리.** 청한 시작의 다리(`RunBridge::with_inspection`)가 관찰을 보낼 때(`RunBridge::observed`, 토큰마다 한 번) 상태가 멈춤이면 `Engine::inspection()`을 제어의 `Inspection`으로 옮겨 싣는다. 보유는 종류와 멤버, 타깃의 마지막 `state` 읽기는 모니터 읽기 꼴(`monitor::observed`: 실행의 원천, 그 값의 시계와 구간), 관측자는 모드와 구간 시작, 상한을 넘은 수는 그대로다. 멈춤이 아닌 관찰과 청하지 않은 시작의 관찰에는 싣지 않는다. 엔진 오류는 그 실행의 엔진 오류로 끝난다(시뮬레이션 세션은 `Failure::engine`, 벤치 구동은 `CliError::Engine`). 엔진의 상한과 제어의 상한(`hbs_engine::INSPECTION_ENTRIES_MAX`, `control::INSPECTION_ENTRIES_MAX`)은 `run_bridge/debug.rs`의 컴파일 때 단언이 같다고 본다(수정 회차 1의 F4): 갈라지면 이 크레이트가 짓지 않는다.
- **읽지 않는다.** 들여다보기는 일정에 읽기를 넣지 않는다. 같은 실행을 청하든 않든 기록 줄(머리의 실행 id·시작 시각·입력 경로를 가린 것)과 끝이 같다. 타깃의 마지막 읽기는 이 실행의 기록에 든 `read` 줄이다: 이 실행의 멈춤에서 한 수동 읽기는 세고, 유휴의 수동 읽기와 앞 실행의 읽기는 세지 않는다(`hbs_engine.md`의 FX-LIVE 절, 수정 회차 1의 F1).
- **멈춤의 토큰.** 관찰(`run.debug_changed`)은 토큰이 바뀔 때 한 번이고, 그 규칙은 그대로다. 멈춘 동안 엔진이 쥔 것이 바뀌면(그 멈춤에서 사람이 한 수동 호출이 보유를 놓거나 잡았다, 수동 읽기가 타깃의 상태를 읽었다) 다리가 같은 토큰으로 지금의 들여다보기를 `run.debug_inspection`(`hbs_wire.md`의 FX-LIVE 절)으로 다시 보낸다(수정 회차 1의 F2).
  - 다리는 그 토큰에 마지막으로 보낸 들여다보기를 지니고, 관찰할 때마다(시뮬레이션 세션은 입력마다, 벤치 구동은 효과를 다 낸 뒤마다, `bench/drive.rs`의 `send_debug_position`) 엔진의 것과 대어 다를 때만 하나를 세운다. 그 토큰의 관찰이 아직 나가지 않았으면 그 관찰의 `inspection`을 바꾼다(알림을 따로 내지 않는다). 토큰이 바뀌면 세워 둔 것을 버린다: 다른 토큰의 들여다보기는 나가지 않는다.
  - 제어 소유자는 디버그 답, 관찰, 그다음 다시 보냄의 차례로 낸다. 청한 시작에만, 그 실행이 그 토큰에 멈춘 동안에만 간다.
  - 토큰은 그대로라 그 토큰으로 보낸 계속·정지·단계는 다시 보냄 뒤에도 받아들여진다.
  - 역할 읽기는 그 실행의 모니터 배치가 준다. 벤치 실행은 실제 시간이라 멈춘 동안에도 `watch`가 표본을 읽어 배치가 이어진다. 시뮬레이션 실행의 멈춤에서는 가상 시계가 서므로(`hbs_engine.md` 17.8.2절, FX-HALTCLK) 새 표본도 배치도 없고, 패널의 값은 멈춘 순간까지의 것이다. 들여다보기의 관측자 `from_ns`는 그대로 판정 구간의 시작이다.
- **시험.** `tests/fx_live`(실제 `hbs.exe engine`과 `hbs-sim.exe`, 손 프로젝트 `fixtures/s9/live/project`): 청한 시작의 실패 멈춤 관찰이 손 대화록 `fixtures/s9/live/inspection.transcript`의 바이트(가림과 테스트 파일 다이제스트의 자리 표시 뒤), 그 밖의 관찰에는 없음, 정지의 답이 대화록의 것, 청하지 않은 시작의 같은 멈춤은 들여다보기 없이 앞의 꼴, 두 실행의 기록이 같음. `tests/bench_run/interactive/live.rs`(수정 회차 1의 F1, F2, F5, 벤치 대화형 시험의 틀: 실제 `hbs.exe engine` 소유자, 팬은 표준 드라이버와 루프백 재생 상대, 타깃은 팩 `fixtures/s5/debugger/native-rsp`의 드라이버로 둔 재생 상대 `fixtures/s9/live/probe.peer`): 유휴에서 읽은 타깃 상태는 실패 멈춤에서 읽지 않음이고, 그 멈춤의 수동 `cooler.stop` 뒤 같은 토큰의 `run.debug_inspection`에 쌍이 없고, 수동 `probe.state` 읽기 뒤 타깃 상태가 원천 `bench`이고, 멈춤의 토큰으로 보낸 계속이 받아들여지고, 다시 보냄은 그 둘뿐이고, 타깃 드라이버가 받은 읽기는 유휴·멈춤·두 안전화의 넷뿐이다.

### 엔진 제어의 사람의 줄 (FX-ASK2, ADR 0043)

엔진 모드의 실행(시뮬레이션과 벤치, 디버그 실행 포함)은 엔진의 `Effect::Person`마다 클라이언트의 사람에게 묻는다(꼴은 `hbs_wire.md` 25.1.2절). 명령줄 `hbs run`과 무인 허가 실행은 그대로 `none`이다(7.9절).

- **통로가 있는 다리.** 엔진 모드가 시작마다 짓는 다리만 사람에게 묻는다(`RunBridge::with_person_channel`, `person_channel`). 명령줄 `hbs run`도 콘솔 신호를 받는 다리를 가지지만 통로가 아니라서 그 실행의 사람의 줄은 7.9절대로 `none`이다(`tests/fx_ask1`이 본다).
- **실행 다리.** `RunBridge::ask`가 물음을 연다(토큰은 실행마다 1부터). 열린 물음은 하나이고, 새 물음은 앞의 것을 끝낸다. 보내기 전에 끝난 물음은 물음도 끝도 보내지 않는다. 클라이언트의 답은 제어 소유자가 받아(`request_person`: 열린 물음의 토큰, 그 줄에 맞는 답, 한 번에 하나) 신호 `Signal::Person`으로 실행 일꾼에게 넘긴다(디버그 조작과 같은 길). 일꾼은 그 신호에서 답이 아직 열린 물음의 것일 때만 엔진에 `Input::Person`으로 준다(`apply_person`). 그새 끝난 물음(정지나 일시 정지가 먼저 왔다)의 답은 `no_person_asking`이다. 엔진이 받지 않은 답(`UnexpectedInput`)은 엔진을 그대로 두고(입력은 사본에서 받는다) `person_answer_refused`로 거부하며 실행은 계속된다. 그 밖의 엔진 오류는 그 실행의 엔진 오류다. 실행이 끝나면(`RunBridge::finished`) 열린 물음이 끝나고 걸린 답은 `person_run_ended`다. 제어 소유자는 디버그 답, 관찰, 다시 보냄, 그다음 사람의 줄의 답·물음·끝의 차례로 내고, 모두 `run.finished` 앞이다.
- **시뮬레이션 세션.** `session.rs`는 `Effect::Person`에서 다리에 묻고 교환 없이 기다린다(`Drive::next_effect`가 디버그 멈춤처럼 제어 통로, 시뮬레이터의 메시지와 끝, 코드 명령을 섬긴다). 가상 시간은 흐르지 않고 답의 `now`는 엔진의 지금이다. 한계는 클라이언트가 실제 시간으로 잰다(`timeout`). 엔진이 더는 묻지 않으면 다리에 끝을 알린다(`Drive::perform`): 다른 교환을 주었다(엔진은 한 번에 교환 하나라 묻는 동안에는 주지 않는다), 디버거가 멈췄다, 끝났다.
- **벤치 구동.** `bench/drive.rs`는 `Effect::Person`에서 다리에 묻고(시계 `engine`), 그 기다림의 `until`을 지닌다. 엔진의 기다림은 지금처럼 `waiting_until`이 주고 한계에서 `TimeReached`가 그 줄을 `timeout`으로 끝낸다. 장비는 그대로이고 워치독 유지와 [안전 상태로]는 지금처럼 돈다. 엔진의 기다림이 그 `until`이 아니게 되면(답, 한계, 정지, 일시 정지, 포트 상실, 안전화), 디버거가 멈추면, 끝나면 다리에 끝을 알린다(`person_watch`). 답의 신호는 작업을 무효로 하지 않는다(디버그 조작과 같다).
- **기록.** 기록은 엔진의 것 그대로다(판 4, `hbs_record.md` 「기록 판 4: 사람의 줄」): 답, 시각, 끊음.
- **시험.** `src/run_bridge/person.rs`의 단위 시험(물음과 끝의 차례, 보내기 전에 끝난 물음, 실행의 끝, 열린 물음과 그 줄에만 받는 답, 엔진이 받은 답과 받지 않은 답). `tests/fx_ask2`(실제 `hbs.exe engine`과 `hbs-sim.exe`, 손 테스트 `fixtures/s9/operator/project/tests/answered.hbt`와 s1의 `board_a` 프로필): 물음 넷과 끝과 `run.finished`가 손 대화록 `fixtures/s9/operator/person.transcript`의 바이트(가림과 테스트 파일 다이제스트의 자리 표시 뒤), 답의 접수가 대화록의 것, 첫 물음에서 다음 토큰·`confirmed`·`none`의 거부와 끝난 뒤 그 토큰의 거부, 기록의 머리 뒤 줄이 손 기록 `fixtures/s9/operator/answered.run.jsonl`과 바이트로 같음, 묻는 동안의 정지가 물음을 끝내고 실행을 끝냄. `tests/bench_run/interactive/person.rs`(벤치 대화형 시험의 틀: 실제 `hbs.exe engine` 소유자, 팬은 표준 드라이버와 루프백 재생 상대, 프로필의 `pause_limit` 2 s): `operator`가 엔진 시계로 묻히고 `yes`를 `answer_unfit`으로 거부하고 `confirmed`를 받아 다음 줄(팬 시작)이 돌며, `ask`는 한계 전 클라이언트의 `timeout`을 `person_answer_refused`로 거부하고(물음은 열린 채, 실행은 계속) 한계에서 엔진이 스스로 `timeout`으로 끝내고 그 끝을 알리며, 기록의 `ask` 줄이 한계 이상의 `t`와 `timeout`, 판정이 `inconclusive(operator_timeout)`.

#### FX-ASK3 · 엔진 스스로의 끝, 늦은 답, 시뮬레이션의 한계 (FX-ASK2 검토의 F1, F4, F5, C1, C2, C4)

- **엔진 스스로의 끝(F1).** 실행 다리는 연 물음마다 그 줄의 step을 지닌다. 물음이 열린 동안 기록이 그 step의 사람의 줄(`ask`·`operator`)을 받으면(`RunBridge::recorded`) 엔진이 클라이언트의 답 없이 그 줄을 끝낸 것이다(벤치에서 기다림이 한계에 닿은 `timeout`). 그 물음의 끝(`run.person_ended`)이 그 답을 `answer`로 싣는다(`hbs_wire.md` 25.1.2.1). 받은 답은 그 줄을 적기 전에 물음을 닫으므로 이 길에 오지 않는다.
- **늦은 답(C2).** 시계가 실제인 실행에서 한계에 닿은 뒤 엔진에 닿은 답은 엔진이 받지 않고 그 줄을 `timeout`으로 적는다(`hbs_engine.md` 17.8.1). 다리는 엔진이 준 효과의 사람의 줄이 준 답과 다르면 그 답을 `person_answer_late`로 거부하고, 물음의 끝이 엔진의 답(`timeout`)을 싣는다(`answered`). 그래서 접수 답은 엔진이 그 줄을 그 답으로 적었다는 것이다. 사람의 줄이 효과에 없으면 엔진의 효과에 다른 답이 없는 것이라 준 답 그대로 받는다.
- **거부의 철자.** 다리와 제어 소유자는 거부를 wire의 표 `PersonRefusal`(철자와 오류 종류)로 짓는다. 실행이 끝날 때 아직 엔진에 주지 않고 걸려 있던 답만 `person_run_ended`이고, 실행이 끝난 뒤 온 답은 열린 물음이 없으므로 `no_person_asking`이다(F4).
- **디버거가 실행을 쥐었는지(F5).** 시뮬레이션 세션(`session.rs`의 쉼 고리와 물음의 끝)과 벤치 구동(`bench/drive.rs`의 `person_watch`)이 한 함수 `run_bridge::debugger_holds`로 판단한다. 멈춤 상태(`DebugPhase`)를 하나하나 이름으로 가르므로(와일드카드 없음) 새 상태는 이 한 곳에서 정해야 짓는다.
- **시뮬레이션의 재개(C1).** 시뮬레이션 세션은 디버그 멈춤 동안에도 가상 시계를 세우므로(`hbs_engine.md` 17.8.2) 재개 뒤 다시 묻는 줄의 `at_ns`가 처음 물은 순간 그대로다. 남은 길이(`until_ns - at_ns`)가 다시 한계 전체이고, 클라이언트는 다시 물을 때마다 한계를 처음부터 잰다. 엔진은 실제 시간을 모르므로 그 동작을 받는다. 벤치 구동은 다시 물은 순간의 엔진 시계로 물으므로 남은 길이만 잰다.
- **시뮬레이션의 한계는 클라이언트가 잰다(C4).** 시뮬레이션 세션에는 사람의 줄의 한계를 재는 시계가 없다(가상 시간은 흐르지 않고, 엔진에는 실제 시간이 없다). 그래서 `timeout`은 클라이언트만 준다. `timeout`을 보내지 않는 클라이언트가 붙은 시뮬레이션 실행은 사람의 답이나 정지(또는 제어 상실, 엔진 세션의 끝)가 올 때까지 그 줄에서 기다린다. 엔진 쪽 상한은 없다. 앱의 실행 모델은 늘 잰다: 물음마다 한계를 재고 그 끝에 `timeout`을 보낸다(`hbs_runs.md`의 FX-ASK2·FX-ASK3 절). 시뮬레이션에서 엔진이 열린 물음의 `timeout`을 거부하는 일은 없다(답의 `now`가 엔진의 지금이다).
- **시험.** `src/run_bridge/person.rs`의 `a_late_answer_is_refused_and_its_end_names_the_engines_answer`(늦은 답의 거부와 끝의 `timeout`, 준 답 그대로의 줄은 접수), `the_engines_own_end_of_an_asking_names_its_answer`(열린 물음의 사람의 줄이 끝의 답, 다른 step의 줄과 닫힌 뒤의 줄은 아님), `an_answer_pending_at_the_runs_end_is_refused_as_the_runs_end`(실행의 끝에 걸린 답은 `person_run_ended`, 끝난 뒤의 답은 `no_person_asking`). `tests/bench_run/interactive/person.rs`(실제 엔진): 받은 답의 끝에는 `answer`가 없고, 엔진이 한계에서 스스로 끝낸 물음의 끝은 `answer` `timeout`. `tests/fx_ask2`의 `a_simulated_line_asked_again_after_a_pause_has_its_whole_limit_left`(실제 `hbs.exe engine`과 `hbs-sim.exe`, C1을 박는다): 묻는 동안의 디버그 일시 정지가 물음을 끝내고(끝에 `answer` 없음), 재개 뒤 같은 줄이 새 토큰으로 다시 묻히며 `at_ns`·`until_ns`가 처음 물은 것과 같아 남은 길이가 한계 전체다.

### 엔진 제어의 시작: 여러 파일, 이미지 대체, 실제 속도 (FX-START, 판정 96 물결 3)

`run.start`와 `run.debug_start`의 새 멤버(`hbs_wire.md` 25.1.1절)를 엔진은 `hbs run`과 같은 길로 푼다. 화면의 입력은 제어 `Start`로만 온다.

- **요청.** `engine_control::request`가 `Start`를 `RunRequest`로 옮긴다. `input_sha256`은 `RunExpectations.input_digest = ExpectedRunDigest::Whole`, `test_inputs`는 `ExpectedRunDigest::PerTest`(파일 차례)다. `images`는 `RunRequest.images`의 `ImageOverride`로, CLI `--image`와 같다. 이름이 이름의 꼴이 아니면 `invalid image name: <이름>`/`이미지 이름이 올바르지 않다: <이름>`, 경로가 비면 `the path of image <이름> is empty`/`이미지 <이름>의 경로가 비었다`로 시작을 거부한다(`usage`). `real_time:true`는 실행 다리의 `RunBridge::with_real_time`이다. `hbs run`에는 실제 속도가 없다.
- **파일마다의 실행 다이제스트.** `run_inputs::test_digests`가 테스트 파일마다 그 파일 하나의 실행이 읽을 입력(그 파일과 가져온 파일, 프로필 사슬, 시뮬레이션 모델, 프로필의 절차 파일, 그 파일의 `duts`가 부르는 프로필, 레지스트리)으로 실행 입력 다이제스트(A12)를 계산한다. 적재기는 테스트마다 부르는 프로필의 차례(`Inputs.listed_of_tests`)를 지닌다. `run::verify_expected`가 실행 폴더 전에 파일 차례대로 대어 보고, 처음 다른 파일에서 `CliError::InputDigest`(제어의 `digest_mismatch`, `path` 없음)다. 개수가 다르면 `CliError::ExpectedChain`이다. 기록 머리의 `input_digest`는 실행 전체의 것 그대로다.
- **실제 속도.** 가상 시간은 엔진의 기다림에서만 간다. 시뮬레이션 세션(`session.rs::paced`)은 엔진의 `WaitUntil { to }`(지금 `from`)을 벽시계가 그 기다림의 시작부터 `to - from`을 간 뒤에 가상 시계와 같은 `sim.advance { to }` 하나로 보낸다(`session.rs::advance`). 그래서 시뮬레이터, 엔진, 기록이 받는 교환이 가상 시계의 것과 같고(시뮬레이터의 걸음 한도 `MAX_ADVANCE_STEPS`도 같은 `sim.advance` 하나에 걸린다), 어떤 가상 순간도 벽시계가 그만큼 가기 전에 닿지 않는다. 기다리는 동안 제어 신호는 기다림의 시작(엔진과 시뮬레이터가 있는 순간)에 적용한다: 사람의 일시 정지는 긴 기다림 안에서 곧바로 그 순간에 서고, 정지는 거기서 멈춘다. 벽시간은 기다림마다 자기 시작에서 센다: 디버거가 멈춘 시간, 기다림 밖의 일시 정지, 느린 호스트는 따라잡지 않는다(다시 가면 그 기다림을 처음부터 다 기다린다. 가상 시계가 기다림의 시작에 있으므로 맞다). 스트림 메시지가 기다림을 `to` 전 `x`에 끝내면 실행은 `to - x`만큼 벽시계보다 뒤에 있고, 그만큼을 다음 기다림들에서 다시 기다리지 않는다(`src/pace.rs`의 `Pacer::length`, `Pacer::reached`): 실행 전체로 벽시계와 가상 시계가 같이 가고 가상 시간이 앞서지 않는다. 그런 기다림의 스트림 항목은 기다림의 끝에 엔진에 닿는다(가상 시각은 항목의 것). 벽시간 상수는 없다.
- **같게 할 수 없는 실행은 시작하지 않는다.** 시뮬레이션에서 도는 코드 명령(`host_only`)을 부르는 계획은 실제 속도로 실행 폴더 전에 거부한다(`run::real_speed_fits`, `CliError::RealTime`, 제어의 `usage`): 그 프로세스의 한도(`PROCESS_LIMIT`, 실제 시간 5000 ms)가 실제 시간이라, 콜백이 청한 기다림이 벽시계로 그만큼 걸려 가상 시계에서는 끝나는 호출이 한도로 끝날 수 있다. 글은 `hbs: Real speed: Unavailable (the run calls the code command <명령>, whose process has a limit of real time)`/`hbs: 실제 속도: 쓸 수 없음(실행이 <명령> 코드 명령을 부르고, 그 프로세스의 한도는 실제 시간이다)`이다. 실제 속도가 없는 같은 시작은 돈다.
- **`sim.advance`를 보낸 뒤.** 실제 속도에서도 기다림의 `sim.advance`를 보낸 뒤 그 답이 엔진에 갈 때까지는 가상 속도와 같다: 그동안 온 신호는 다음 기다림의 시작에 적용한다(아래 「기다림의 `sim.advance`가 걸린 동안 온 제어 신호」, FX-PAUSE). FX-CREDIT 목표 4의 관찰(그동안 적용한 일시 정지가 기다림을 거둔 뒤 그 답이 `TimeReached`로 엔진에 가 실행이 내부 오류로 끝남)은 그 절이 고쳤다.
- **시험.** `src/pace.rs`의 셈 시험 둘(기다림이 가상 길이만큼 걸림, 일찍 끝난 기다림의 뒤처짐을 한 번만 덞), `src/engine_control.rs`의 요청 옮김(파일마다의 다이제스트, 이미지, 잘못된 이름과 빈 경로), `src/loader_cases.rs`(테스트마다 부르는 프로필과 파일마다의 다이제스트), `src/run.rs`의 `verify_expected`, `tests/fx_start`(실제 `hbs.exe engine`과 `hbs-sim.exe`: 두 파일과 태그의 기록이 `hbs run`의 것이고 바꾼 다이제스트는 폴더 전에 거부, 이미지 대체의 기록이 `hbs run --image`의 것이고 고정과 다른 파일은 `image-digest-mismatch`, 실제 속도의 기록이 같고 벽시계의 하한을 지킴, 걸음 한도를 넘는 모델이 실제 속도에서도 같은 거절과 같은 기록, 실제 속도의 일시 정지가 30 s 기다림 안에 섬, 멈춘 기다림을 다시 가면 그 길이를 다 기다림), `tests/fx_simcmd`의 `the_engine_mode_refuses_real_speed_for_a_code_command`(코드 명령을 부르는 실행의 실제 속도 거부, 폴더도 명령 프로세스도 없음).

#### 기다림의 `sim.advance`가 걸린 동안 온 제어 신호 (FX-PAUSE, FX-CREDIT 목표 4)

시뮬레이션 세션(`session.rs`)은 엔진의 기다림으로 보낸 `sim.advance`가 걸린 동안 제어 신호를 적용하지 않는다. 사람의 일시 정지·정지·디버그 조작, `run.stop`, 제어 상실, 콘솔·절전 신호가 모두 그렇다. 신호는 실행 다리의 줄에 그대로 남는다(`Drive::wait`).

- **까닭.** 일시 정지, 정지, 안전화의 시작은 엔진의 기다림을 효과 없이 거둔다(`hbs_engine.md` 4.1절 「거둔 대기」). 그 기다림의 답이 아직 오는 중이면, 그 답은 엔진이 더는 갖지 않은 기다림의 `TimeReached`가 된다.
  - 앞 판의 일시 정지가 이 길로 갔다. 엔진이 `no wait is outstanding`으로 거부해 실행이 내부 오류로 끝났다(8.4절, 종료 4, 꼬리 없는 미완 기록, `run.finished`의 `complete:false`). FX-CREDIT이 실제 `hbs.exe engine`과 `hbs-sim.exe`로 재현했다.
  - 앞 판의 정지는 그 답을 버리고 기다림의 시작에 섰다. 시뮬레이터는 엔진보다 한 기다림 앞에 있었고, 끝 안전화의 교환은 그 `sim.advance`가 걸린 채로 나갔다.
- **적용하는 때.** 그 답이 `TimeReached`로 엔진에 간 뒤다.
  - 남은 신호는 다음 기다림의 시작, 곧 그 `sim.advance`를 보내기 전에 들어온 차례로 적용한다(`Drive::advance`, `Drive::at_wait_start`). 실제 속도의 `pace_until`과 같은 자리이고 같은 판단이다: 신호가 그 기다림을 거두면(`Engine::waiting_until`이 그 시각이 아니면) 그 기다림은 보내지 않고, 신호가 다음 교환을 주면 그것을 한다.
  - 그 순간은 앞 기다림의 끝(`to`)이다. 그래서 일시 정지는 거기에 서고, 시뮬레이터와 엔진의 시각이 같다. 화면의 위치와 시각이 한 시계에서 온다.
  - 다음 교환이 기다림이 아니면(호출, 안전 계획, 안전화, 구독) 그 교환이 걸린 동안 지금처럼 적용한다. 시뮬레이션의 호출은 가상 시간을 쓰지 않으므로 같은 순간이다. 교환 사이(일시 정지 중, 코드 명령의 기다림)도 지금과 같다.
  - 가상 시간은 빨리 가므로 사람이 느낄 늦음은 없다. 늦음은 많아야 `sim.advance` 하나이고, 그 답은 `sim_reply`가 한도를 짓는다(5절).
- **잃지도 두 번 하지도 않는다.** 신호는 다리의 줄에서 한 번 꺼내 한 번 적용한다. 미룬 동안 엔진이 끝나면 적용하지 않는다. 그 디버그 조작은 지금처럼 끝난 실행의 거부(`debug_run_ended`)를 받는다.
- **실제 속도.** `pace_until`은 지금처럼 기다림의 시작에서 신호를 적용한다. `sim.advance`를 보낸 뒤의 짧은 동안만 이 규칙을 따른다.
- **고르지 않은 길.** 답을 엔진에 주지 않고 기다림의 시작에 서는 길(FX-CREDIT 보고의 (가))은 시뮬레이터와 엔진의 시각을 가르고, 거둔 기다림 위에 온 스트림 항목의 규칙이 새로 필요하다. 그래서 고르지 않았다(주도 세션의 판단).
- **엔진이 호스트 입력을 거부한 끝.** 내부 오류, 종료 4, 꼬리 없는 기록은 6.1절 표의 12번(`Engine` 실패), 6.2절, 8.4절, `hbs_record.md` 7절의 미완이 정한 끝이다. 이 절은 그 끝을 바꾸지 않고, 신호가 그 길에 닿지 않게 한다.
- **시험.**
  - `src/session.rs`의 `deferred::a_pause_and_a_stop_under_an_advance_take_effect_at_its_end`: 재생 상대가 첫 기다림의 `sim.advance` 답 앞에 준비 표시(`log` 줄)를 쓰고, 호스트의 오류 흐름이 그때 디버그 일시 정지와 정지를 준다. 그래서 두 신호는 PC의 빠르기와 상관없이 그 `sim.advance`가 걸린 동안 온다. 두 신호가 그 기다림의 끝(1 ms)에 선다: 첫 기다림의 `wait` 줄 [0, 1 ms], 일시 정지와 정지 줄이 1 ms, 끝 안전화의 확인 읽기가 엔진 시계와 쌍둥이의 값 모두 1 ms, 둘째 `sim.advance`를 보내지 않음(일지), 종료 2, 꼬리.
  - `tests/fx_pause`: 실제 `hbs.exe engine`과 `hbs-sim.exe`, `fixtures/s8/multi_profile`의 사본과 거기 쓴 `tests/waits.hbt`(단계 `Hold`의 `repeat` 안에 `wait 1 ms`만). 기다림 사이의 일시 정지가 `Paused`로 서고, [계속] 뒤의 둘째 일시 정지도 선다. 정지가 받아들여지고 `run.finished`가 완결(종료 2)이며 기록에 꼬리가 있다. 일시 정지·재개·정지 줄과 끝 안전화 확인 읽기의 엔진 시각이 같고, 쌍둥이가 준 값의 시각도 같다. 일시 정지 없는 디버그 정지도 같다.
  - `tests/fx_start`의 실제 속도 시험은 그대로 통과한다.

### 엔진 제어의 시작한 쪽 (계약 59, ADR 0045; 구현 꾸러미 AIC-R)

`run.start`와 `run.debug_start`의 안쪽 `start`가 실은 선택 멤버 `requested_by`(`hbs_wire.md`의 「시작한 쪽」)를 엔진은 받은 그대로 기록 머리의 `started_by`에 적는다(`hbs_record.md`의 「시작한 쪽」). 엔진은 그 값을 확인하지 않는다.

- **다리.** 엔진 모드가 시작마다 짓는 실행 다리가 그 값을 지닌다(`RunBridge::with_started_by`). 이 판이 읽는 값은 `StartedByRecord::Read`, 모르는 철자의 멤버는 받은 글 그대로 `StartedByRecord::Unrecognized`다. 머리를 짓는 자리(`run.rs`의 `header`, 시뮬레이션과 벤치 실행이 같은 곳)에서 디버그 플래그를 적는 것과 같이 다리가 머리에 적는다(`RunBridge::mark_started_by`). 멤버가 없는 시작의 다리는 아무것도 적지 않는다.
- **명령줄.** `hbs run`과 무인 허가 실행, 수동 세션의 기록은 멤버를 쓰지 않는다(`started_by: None`). 기준 기록과 견주는 `hbs run`의 시험(`tests/fx_ask1`, `tests/scenarios` 따위)이 바이트 그대로 통과한다.
- **판과 판정.** 기록 판은 4 그대로다. 판정, 종료 코드, `run.finished`, 내보내기(`hbs export`의 JUnit, CSV, 줄 단위 CSV)의 바이트는 그 멤버와 상관없다. 결과 줄(7절)은 시작한 쪽을 보이지 않는다(`hbs run`이 시작한 실행의 기록에는 멤버가 없다). `hbs export`는 멤버가 있는 기록을 내보낼 때 stderr에 그것을 한 줄로 알린다(AIC-CLI, 「FR 수정 FX-CLI」의 `hbs export` 문단 아래 「시작한 쪽의 알림」). 내보내기의 바이트와 종료 코드는 그대로다.
- **시험.** `src/run_bridge.rs`의 `started_by_tests::the_header_says_who_started_the_run_as_the_start_said_it`(읽는 값, 모르는 글, 멤버 없음). `tests/fx_ask2/started_by.rs`의 `the_engine_writes_who_the_start_says_started_the_run_into_its_header`(실제 `hbs.exe engine`과 `hbs-sim.exe`, 손 테스트 `answered.hbt`): 손 대화록 `fixtures/s10/control/agent-start.transcript`의 시작(모니터 구독과 `requested_by`)으로 돈 실행의 기록이 손 기록 `fixtures/s10/control/agent-started.run.jsonl`과 같고(머리는 가린 뒤), 멤버를 뺀 같은 시작의 기록이 `fixtures/s9/operator/answered.run.jsonl`과 같다.

## 23. `hbs convert` (꾸러미 CSVD, ADR 0056)

CSV 테스트 파일을 새 `.hbt` 파일로 만든다. 엄격한 변환(ADR 0038) 또는 초안 가져오기(ADR 0056, [scenario-csv.md](scenario-csv.md) 「초안 가져오기」)다. 아무것도 실행하지 않고, 엔진과 시뮬레이터를 띄우지 않고, 장비에 닿지 않는다. 꾸러미 CSVD 앞에는 명령줄에 변환 명령이 없었고 앱의 가져오기만 변환했다.

### 23.1 인자

- 꼴: `hbs convert <test.csv> <new.hbt> [--draft]`. CSV 파일, 그다음 새 파일이고, `--draft`는 어디에나 한 번이다. 경로는 받은 글 그대로다.
- 사용법 줄: `Usage: hbs convert <test.csv> <new.hbt> [--draft]` / `사용법: hbs convert <test.csv> <new.hbt> [--draft]`.
- 사용법 오류(종료 2, 8.1절의 글): 파일이 없거나 빈 인자면 `Missing { option: "<test.csv>" }` 또는 `Missing { option: "<new.hbt>" }`, 두 번째 `--draft`는 `Repeated { option: "--draft" }`, `-`로 시작하는 다른 인자와 셋째 파일은 `Unknown`, 새 파일의 이름이 `<이름>.hbt`가 아니면(대소문자를 가린다) `NotHbt`다.
- 표면: `Command::Convert(ConvertRequest { source, destination, draft })`, `convert(&ConvertRequest, &Install, out, err) -> Result<ConvertCode, CliError>`, `ConvertCode::{Converted = 0, Unconverted = 1, Errored = 2}`.
- 도움말(FR-VER-11)은 13줄이다: `export`의 사용법 줄 다음에 이 줄이 온다. 명령 목록과 명령 없음의 글에 `convert`가 `export` 다음에 든다(`Commands: run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help`).

### 23.2 하는 일

1. 새 파일이 있으면 쓰지 않는다(아래 글, 종료 2).
2. CSV 파일을 테스트 파일의 한도로 읽는다(`InputClass::Test`). 읽지 못하거나 UTF-8이 아니면 8.2절의 글이고 종료 2다.
3. 레지스트리는 새 파일의 자리에 있는 테스트 파일이 읽는 것이다: 20.4절의 A2(그 프로젝트와 프로젝트 파일)와 A3(제품 자리, 설치의 사용자 자리, 프로젝트 자리, 이 PC의 신뢰 기록을 검사처럼 읽음)이다(`loader::conversion_registry`). 프로젝트 파일의 진단과 레지스트리 문제 줄을 20.9절대로 쓴다. 멈춤은 그 글을 쓰고 `CliError`다. CSV 파일은 프로젝트 밖에 있어도 된다.
4. `--draft`가 없으면 `scenario_csv::convert`(CSV에서), 있으면 `scenario_csv::draft`다. 거절되면 거절마다 한 줄을 `err`에 쓰고(`<CSV 경로>:<Refusal::label>`, 예 `a.csv:3 · 변환할 수 없음(풀리지 않음: PowerCycle) · 1,2,PowerCycle,count=3,0,설명`) 마지막 줄을 더한다. 아무것도 만들지 않는다.
5. 새 파일을 없을 때만 만든다(`hbs_files::save_file`의 `SaveBaseline::Absent`, 임시 파일과 바꾸기). 초안이면 그 한 줄을 `out`에 쓴다. 엄격한 변환은 `out`에 쓰지 않는다. 뒤에 더함(꾸러미 REV-CSV1, ADR 0066): CSV의 시간 열 머리가 `Timeout`이면(`scenario_csv::time_header`) 만든 뒤 그 사실 한 줄을 `out`에 먼저 쓴다(23.3). 엄격한 변환도 그 줄은 쓴다.

### 23.3 끝 코드와 글

| 끝 | 코드 | 글 |
|---|---|---|
| 만들었고 모든 행이 바뀌었다(엄격한 변환, 또는 자리 없는 초안) | 0 | 초안이면 `out`의 요약 줄 |
| `unconverted` 줄이 든 초안을 만들었다. 그 파일은 다시 변환하거나 고쳐 쓰기 전에는 돌지 않는다 | 1 | `out`의 요약 줄 |
| 아무것도 만들지 않았다 | 2 | 아래 |

- 요약 줄: `Draft (<m> unconverted lines) · <새 파일> · rows converted <n> · <이유> <수>, …` / `초안(변환 안 된 줄 <m>) · <새 파일> · 바뀐 행 <n> · <이유> <수>, …`. 머리는 고정 낱말 `초안(변환 안 된 줄 <n>)` / `Draft (<n> unconverted lines)`(`StatusWord::DraftUnconvertedLines`, `scenario_csv::draft_label`)이다. 이유는 `UnconvertedReason::ALL`의 차례이고 낱말은 `scenario_csv::unconverted_label`(`ux.md` 3절)이다. 자리가 없으면 이유 부분이 없다: `초안(변환 안 된 줄 0) · <새 파일> · 바뀐 행 <n>`. 수정 회차 1(판정 J114) 앞에는 머리가 `초안`이고 끝에 `변환 안 된 줄 <m>(…)`가 왔다.
- 새 파일이 있음: `hbs: <새 파일>: the file already exists. Not written` / `hbs: <새 파일>: 파일이 이미 있다. 쓰지 않았다`. 저장 사이에 생긴 파일도 이 글이다.
- 변환하지 않음: 거절 줄 다음에 `hbs: <CSV 파일>: not converted (<n> listed above). Nothing written` / `hbs: <CSV 파일>: 변환하지 않았다(위에 적은 <n>개). 아무것도 쓰지 않았다`.
- 저장 실패: 19.8절의 `save_failed`와 남은 임시 파일의 글(`fmt`와 같다).
- 별칭 줄(꾸러미 REV-CSV1, ADR 0066): 머리 `Timeout`의 CSV로 파일을 만들면 `<CSV 파일> · header Timeout read as WindowTime` / `<CSV 파일> · 머리 Timeout을 WindowTime으로 읽음`을 `out`에 쓴다. 초안이면 요약 줄 앞이다. 끝 코드는 바뀌지 않는다. 만들지 않았으면 쓰지 않는다. `WindowTime` 머리의 CSV에는 이 줄이 없다.
- `out`을 쓰지 못하면 8.5절의 `Output` 글을 `err`에 쓰고 코드는 그대로다.

### 23.4 시험

`tests/convert`: 인자의 꼴과 사용법 오류(`convert_takes_a_csv_a_new_hbt_and_draft_once`), 이 프로세스에서 부른 명령으로 판 2 대응표를 지닌 프로젝트 팩을 읽어 엄격한 변환·그 거절·초안과 요약 줄·자리 없는 초안의 바이트(`convert_makes_the_strict_conversion_or_the_draft`), 덮어쓰지 않음·없는 CSV·읽히지 않는 행(`convert_writes_over_nothing_and_needs_a_csv_that_reads`). 사실 자료 부록 A의 손 CSV와 대응표만 가진 팩(판 3, std `can@1`)으로 머리 `Timeout`·번호 0·`[roles]`의 철자가 슬롯 규칙까지 가고 별칭 줄을 내며, 바깥 타입의 대응표가 바뀌고, `pack list`가 대응표 줄과 공급 팩을 보임(`external_csv_conventions_and_a_map_of_another_pack_s_type_convert`, ADR 0066). 도움말과 명령 없음의 글은 `tests/fx_cli`, `tests/binary`, `src/main.rs`의 단위 시험이 본다.

## 5단계 계약 39 · 코드 명령

사용자가 현재 바이트를 허용한 팩마다 코드 명령 연결 하나를 둔다. 인터프리터는 팩 신뢰 기록에 있는 절대 경로만 쓴다. 팩이 낸 장비 주소나 프로그램 경로를 호스트 콜백으로 해석하지 않는다. [손 기준과 묶음 D](hbs_wire.md#32-계약-39--코드-명령의-묶음-d)

### 시뮬레이션 실행의 `host_only` 코드 명령 (FX-SIMCMD, FR 판정 96의 D-8, FX-ENG3 요청 1의 판정)

설계 5장대로 `sim = "host_only"`를 선언한 코드 명령은 시뮬레이션 실행(`hbs run --simulated`, 앱의 시뮬레이션 = `hbs.exe engine`의 시뮬레이션 실행)에서 돈다. 엔진과 사전 점검의 몫은 FX-ENG3이 했다(`hbs_engine.md`의 같은 이름 절, `hbs_plan.md` 6.2.1절). 이 절은 호스트의 몫이다(`src/run.rs`, `src/session.rs`, `src/packs/command/host.rs`. FX-CLI5부터 벤치와 같은 호스트다: 아래 「코드 명령 호스트 하나」).

- **허락.** 벤치와 같은 규칙이다. 계획이 묶은 코드 명령(`required_commands`)마다 `packs::command::selected`로 허락을 세운다: 사람이 이 PC에서 허용한 팩(제품 자리(확인됨), 명시 허용, 그 프로젝트의 개발 중 허용)의 현재 바이트와 그 실행 선언이다. 허용 기록은 설치가 주는 PC 저장소에서 읽는다(`Install::with_machine_root`. `hbs.exe`는 이 PC의 저장소를 주고, 엔진 모드는 `engine_at`의 뿌리를 준다). 시뮬레이션에서는 `host_only`를 선언한 명령만 허락을 세운다. 그 밖의 명령은 프로세스를 띄울 일이 없고 사전 점검이 `cannot-simulate`로 거부한다(「시뮬레이션할 수 없음」).
- **사전 점검.** `PreflightTarget::SimulatedCommands { model, admitted }`로 부른다(20.7절의 8). 허락하지 못한 `host_only` 명령은 `code-host-unavailable`이고, 거절의 `subject`는 벤치처럼 `<명령 id>: <까닭>`이다(기록은 영어 까닭, 콘솔 줄은 콘솔 언어의 까닭. FR-VER-5). 저장소를 받지 못한 라이브러리 호출자의 까닭은 `the run was given no PC store, so no pack permission can be read` / `실행에 PC 저장소가 주어지지 않아 팩 허용을 읽을 수 없음`이다.
- **잇기.** 시뮬레이션 세션이 엔진의 `Effect::Command`를 잇는다. 띄우는 법은 벤치와 같다(같은 호스트다): 허락한 실행 선언의 argv로, 팩마다 연결 하나(`hbs_link::command::PackProcess`, 프로세스 트리를 소유한다)를 두고 같은 팩의 다음 호출도 그 연결에서 돈다. `command.run`의 `deadline_ms`는 엔진이 정한 명령 기한(가상 시계)의 남은 몫이다. 콜백 `host.invoke`는 엔진 입력 `Callback`이 되어 엔진의 `Call`로 쌍둥이에 간다(가드를 지난다. `cause` `line`). 콜백 `host.wait`는 엔진의 `WaitUntil`이 되어 `sim.advance`로 가상 시계를 전진시킨다. `host.record`는 엔진의 `command_value` 줄이다. 측정·되읽기 출력은 그 호출의 콜백 값에 대조하고, 그보다 낮은 출처의 출력은 실행 시계(가상)의 지금으로 찍는다.
- **기다림.** 엔진이 장비 교환 없이 명령을 기다리는 동안 세션은 제어 통로, 시뮬레이터의 스트림과 끝, 그 명령 프로세스를 함께 섬긴다. 가상 시계는 그동안 움직이지 않는다.
- **실제 시간 한도.** 호출 하나는 띄운 때부터 실제 시간 `packs::command::host::PROCESS_LIMIT`(= `CALL_DEADLINE_MS`, 5000 ms. 벤치가 같은 명령에 주는 시간이다. 코드 상수이고 설정은 없다) 안에 끝나야 한다. 가상 시계는 프로세스가 답하지 않는 동안 움직이지 않으므로 실제 시계가 막는다. 넘으면 그 프로세스를 끝내고(연결을 닫고 버린다. 소유한 트리가 끝난다), 엔진에 그 호출의 결과를 모른다고 준다(`Unknown`, 원인 `deadline`). 그 줄은 이유가 보이는 오류다: 기록의 `node_error`(단계 `command`, 원인 `{kind: deadline, text: "the command process did not end within 5000 ms of real time and was ended"}`)와 판정 오류, 결과 줄의 `노드 오류`. 콘솔에는 `hbs: <명령 id>: the command process did not end within <한도> of real time and was ended` / `hbs: <명령 id>: 명령 프로세스가 실제 시간 <한도> 안에 끝나지 않아 끝냈다`를 쓴다. 한도가 지난 뒤에는 프로세스가 무엇을 더 써도 받지 않는다.
- **끝.** 실행이 끝나면 명령 연결마다 stdin을 닫고 `limits.reap`까지 기다린다. 그때까지 나가지 않은 프로세스는 연결을 버릴 때 트리와 함께 끝난다. 중단 길에서는 기다리지 않고 버린다. 명령 프로세스는 장비를 열지 않는다는 것이 `host_only`의 선언이다(엔진은 그 선언을 믿는다).
- **프로세스의 말.** 명령 프로세스의 stderr와 받지 못한 메시지는 `err`에 `<팩>: <글>` 줄로 옮긴다(벤치와 같다).
- **시험.** `tests/fx_simcmd`: 설계 14장 `acme.adc_read` 꼴의 명령(`fixtures/s9/sim_command`, 명령의 프로그램은 `hbs_testkit`의 재생 상대와 손 대화록)으로 끝까지 도는 실행(판정·기록·연결 하나의 두 호출, `let s = call …`과 `let t = $s`), `host_only`를 뺀 같은 명령의 `cannot-simulate`(실제 `hbs.exe`), 저장소 없는 호출자의 까닭, 실제 시간 한도를 넘는 프로세스, 엔진 모드. 실제 `hbs.exe`는 이 PC의 저장소를 읽고 시험은 그곳에 쓰지 않으므로(AGENTS 4절), 허용이 필요한 실행은 `hbs.exe`가 부르는 라이브러리(`hbs_cli::run`, 이 시험 실행 파일의 프로세스 안의 `engine_at`)를 스크래치 저장소로 부른다. `tests/fx_gen`의 `code` 칸은 실제 `hbs.exe`가 이 PC의 저장소에서 픽스처의 팩 허용을 찾지 못해 `code-host-unavailable: lab.sample@1: the selected pack is not permitted to run`이다.

### 코드 명령 호스트 하나 (FX-CLI5, 판정 96의 FX-SIMCMD 요청 2)

벤치 실행과 시뮬레이션 실행이 같은 코드 명령 호스트를 쓴다: `src/packs/command/host.rs`의 `Host`. 앞에는 벤치(`bench/drive/commands.rs`)와 시뮬레이션(`src/sim_commands.rs`)이 프로그램 찾기, 팩마다 연결 하나와 그 재사용, 콜백 답, 증거 상한(호출마다 콜백 값 1024개)을 따로 구현했다. `sim_commands.rs`는 지웠고 `bench/drive/commands.rs`는 벤치 루프가 그 호스트를 부르는 자리만 남았다.

- **실행마다 다른 것은 둘이다.** 호출 하나의 끝(`Bound`): 벤치는 엔진이 그 호출에 준 기한(실행 시계 = 엔진 시계, 실제 시간으로 간다, `Bound::Deadline`)이고, 시뮬레이션은 띄운 때부터 실제 시간 `PROCESS_LIMIT`(`Bound::RealTime`, 위 「실제 시간 한도」)다. 그리고 실행 시계다: 측정 아래 출처의 출력은 그 실행 시계의 지금으로 찍는다(`packs::command::values::finished_on`. 벤치는 `engine`, 시뮬레이션은 `virtual`). 늘 `engine`으로 찍던 `finished`는 지웠다. 팩 시험(`packs/command_test.rs`)의 대조도 `finished_on`이고 그 벡터의 시계(`virtual`)로 찍는다(그 답은 대조의 성패만 쓴다).
- **기한이 지난 호출.** 벤치: 엔진에 그 호출의 끝을 기한 뒤의 지금으로 준다. 프로세스는 거기서 거두지 않는다: 엔진이 아직 진 콜백 답을 주고 그 호출을 취소하면(`Effect::Cancel`) 그때 거둔다(앞과 같다). 시뮬레이션: 위 「실제 시간 한도」 그대로다.
- **콘솔.** 호스트는 직접 쓰지 않고 줄을 돌려준다(`Woke::said`): 프로세스의 말은 줄마다 `<팩>: <글>`, 한도를 넘어 끝낸 프로세스의 줄. 벤치는 그 줄을 지금처럼 쓰고(쓰지 못하면 실행이 그 오류로 멈춘다), 시뮬레이션 세션도 지금처럼 쓴다(쓰지 못한 줄은 알리지 않는다).
- **같은 대화록과 같은 기록.** 벤치의 코드 명령 시험(`tests/bench_run/commands.rs`)과 시뮬레이션의 시험(`tests/fx_simcmd`)이 이 호스트로 그대로 통과한다. 출력 시계의 이름은 벤치에서 `engine` 그대로다.
- **하나로 맞춘 세부(시험이 닿지 않는 오류 길).** 두 구현이 달랐던 곳은 시뮬레이션 쪽으로 맞췄다. 벤치에서 다음이 바뀌었다.
  - 열린 연결에 호출을 쓰다 실패하면 그 연결을 닫는다(앞의 벤치는 그 호출을 기다리는 것으로 세지 않아 깨진 연결을 남겼다).
  - 같은 팩의 새 실행 선언이 옛 연결을 대신하거나 끝 거부로 연결을 닫으면, 그 프로세스는 닫은 목록에 들어 회차 끝에 `reap`까지 기다린다(앞의 벤치는 옛 연결을 곧바로 버렸고, 끝 거부한 프로세스는 회차에 하나만 남겨 둘째가 첫째를 버렸다).
  - 기다리는 호출이 없는 콜백은 `parent_closed`로 거절한다(앞의 벤치는 내부 오류로 실행을 멈췄다). 연결의 교환이 실행 중인 명령 아래의 콜백만 받으므로 실제로는 닿지 않는다.
  - 프로세스의 stderr 조각에 줄이 여럿이면 줄마다 `<팩>: `을 붙인다(앞의 벤치는 조각 하나를 한 줄로 썼다).
- **시험.** `tests/bench_run/commands.rs`(재생 상대의 대화록, 기록, 측정 출처), `tests/fx_simcmd`(시뮬레이션의 끝까지 도는 실행, 한도, 엔진 모드), `src/packs/command/values.rs`의 단위 시험. 두 번째 호스트 구현이 남지 않았음은 `tests/fx_cli5`의 `one_host_starts_the_code_commands_of_every_run`이 소스에서 본다: 이 크레이트에서 팩의 프로세스를 여는 파일은 이 호스트(`packs/command/host.rs`)와 실행이 아닌 팩 시험(`packs/command_test.rs`, `hbs pack test`)뿐이다.

## 5단계 · 가린 탐침 보고

탐침의 일반 로컬 출력은 기존 계약이다. 사용자가 hbs probe --bench <파일> --redacted로 가린 보고를 선택하면 주소·시리얼·신원 문자열·수신 또는 송신 원문·사용자 경로·자유 오류 문구는 공개 출력의 자료형에 담지 않는다. 위 내용을 임의 텍스트 안에서 찾아 치환하지 않는다. 검사 위치·원천·선언한 능력별 검증 수준·같음/다름/읽기 실패/정보 없음과 종료 코드를 표시한다. 가림은 시험이나 실행 권한을 바꾸지 않는다.

### 코드 명령 팩의 실행·적합성과 가린 탐침

벤치 준비는 선택한 코드 명령의 팩·판·설치 위치·현재 해시와 허용 기록을 확인한다. 팩과 실행 파일, 인터프리터 경로의 핸들을 실행 동안 보관한다. 팩별 표준입출력 연결은 선언한 역할만 호스트에 돌려주고 장비 호출은 엔진 가드로 보낸다. 장비 응답이 유실되면 콜백은 outcome_unknown을 받는다. 호스트는 확인·측정 출력을 실제 콜백의 값과 출처에 대조한다. 시뮬레이션에서 임의 팩을 시작하지 않는다.

허용된 코드 명령의 pack test는 설치된 제품 타입과 명시한 팩의 선언으로 메모리 형식 벡터를 만든다. 기본값·범위와 명시한 적합성 입력을 사용한다. 읽기 필드에는 해당 단위의 1, 정수 1, 참, 예제 문자열, 00 ff 또는 선언된 알려진 열거값을 형식 자극으로 보내며 가상 시계를 붙인다. 선택할 형식 자극이 없으면 이유를 보인다. 호스트는 역할·효과·인자와 기한을 확인하고 실제 장비를 여는 길이 없다. 정상 벡터가 장비 호출을 사용했다면 같은 프로세스의 다음 명령에 첫 장비 응답 유실을 주입한다. 다시 장비를 호출하거나 성공으로 바꾼 경우, 누락·단위 오류·출처 위조, 응답 기한 초과는 실패다. 이 결과는 외부 프로그램의 프로토콜 검사이며 장비 능력 수준을 올리지 않는다.

probe의 --redacted는 순번, 신원 비교, 응답 유무, 검사 위치·원천, 기록된 수준과 종료 코드를 낸다. 주소·원문·자유 진단이나 경로는 공유 보고와 오류 출력에서 제외한다.

### 유휴 벤치의 미확인 닫기와 제어 통로 종료 (판정 77절)

실행이 없는 유휴 세션에서는 station의 마지막 채널 상태와 통전 기록부가 안전 결과를 보존한다. 이때 별도 실행 기록은 만들지 않는다. [연결 닫기]는 채널마다 닿을 수 있는 최선의 상태에서 끝난다(판단 D-10, 판정 96): 모두 확인됨이거나, 확인할 수 없는 장비의 채널이 `안전 지령됨(확인 불가)`이면 닫기 응답은 `closed`이고 상태는 그대로(`safe_commanded`) 정직하게 남는다. 확인되지 않은 채널이 있는 장비는 정상 닫기를 보내지 않는다: 저장 계획을 보존한 채 어댑터 표준입력을 닫고, 어댑터가 EOF 계획을 마치고 종료한 뒤 장비 잠금을 놓고 나서 응답한다. 확인도 지령도 되지 않은 채널(`실패`, `알 수 없음`)이 남으면 닫기 응답에 그 상태와 열린 세대가 남는다. 이 상태에서 제어 통로가 끝나면 해당 장비의 저장 계획을 보존한 채 어댑터 표준입력을 닫는다. 어댑터가 EOF 계획을 마치고 종료한 뒤 장비 잠금을 놓는다. 시험: `bench_run::interactive::safety::an_unconfirmable_close_ends_at_commanded_after_the_adapter_eof_plan`.

### 대화형 벤치에서 이전 실행의 장비 구독

현재 장비 프로토콜의 구독은 장비를 닫을 때 끝난다. 구독을 연 실행이 끝나면 호스트는 그 구독의 남은 사건을 소비하고 credit을 돌려준다. 다른 실행이나 유휴 엔진에 표본·장벽을 보내지 않는다. 같은 세대에서 스트림이 필요한 다음 선택은 `stream_reconnect_required`로 시작 전에 거부하고 기록에 남긴다. 벤치를 닫고 다시 연결하여 무장하면 스트림 예산을 새로 사용한다. 구독이 필요 없는 선택과 안전·닫기 요청은 같은 벤치에서 계속할 수 있다.

### 대화형 관찰의 기록 투영

호스트는 같은 엔진의 무장·일시 정지·연결 사건과 역할·채널별 끝 상태를 제어 관찰에 반영한다. 재시작한 장비의 신원 확인 상태는 새 열기 근거가 올 때까지 확인할 수 없음이다. 대응하는 채널의 되읽기만 그 채널의 확인 근거가 된다.

유휴 제어 상실은 엔진의 ControlLost 사건에 적힌 사유를 진단 출력에도 남긴다(`idle_control_loss`). EOF와 심장박동 만료는 각각의 기계 철자로 구분한다.

## 5단계 계약 40 · 벤치의 실행 드라이버

벤치에서 선택된 실행 드라이버는 현재 내용·자리·판에 대한 허용이 있어야 시작한다. 프로세스의 수명 동안 실행 파일과 선언된 파일을 고정한다. 실행 드라이버의 탐침은 `safe_only`로 열고 원래 핸들을 닫는다. 가린 탐침은 이 경로에서도 자유 오류·주소·신원 원문을 가린다. 시뮬레이션의 HB-23은 계속 적용된다.

[손 탐침 대화록](../../fixtures/s5/debugger/native-probe.transcript) · [실행 선언](../../fixtures/s5/debugger/native-rsp/pack.toml)

### 정상 열기에서 bus_on의 응답을 확인하지 못한 경우

`hbs safe --bench`는 먼저 저장된 채널 계획을 실행한다. 별도의 버스 열기 의도가 남았으면 저장한 설정·타입과 드라이버 팩·신원·주소를 대조하고 SafeOnly로 연다. 역할, 끝점, 채널과 그 위치의 안전 확인 읽기가 하나로 정해져야 한다. 계획 저장 전에 실패한 열기에는 실행할 안전 동작이 없다. 가드를 통과한 상태 읽기에서 선언된 안전 값이 확인되어야 이 의도를 지운다. 켜진 버스, 판독 불가, 바뀐 장비·팩, 다른 배선 또는 확인 불가 상태는 해당 이유와 함께 종료 4다. 버스의 상태를 장비에서 안전하게 바꾼 뒤 같은 벤치로 다시 확인할 수 있다.

유휴 벤치에서 이미 끝난 안전 절차가 미확인이고 권한이 해제된 뒤 제어 통로를 잃으면 종료 진단에 실제 EOF 또는 심장박동 만료의 원인을 남긴다. 새 사다리를 시작하거나 생존 채널을 정산하지 않는다.

## 사람용 출력 언어 (7단계 S7-N-LANG에서 구현)

`hbs.exe --lang en|ko`의 기본 언어는 영어다. 환경 변수나 앱 설정을 읽지 않는다. 출력 언어가 바꾸는 대상은 사용법·진단·상태 등 사람용 글이다. 파일명·명령명, 기계용 응답과 기록의 값, 팩의 글·사용자 원문·운영체제 메시지는 받은 그대로 유지한다.

## 기록 내보내기 (계약 50)

`hbs export <실행 폴더> --format junit|csv`는(폴더 여럿은 「P2-C · 실행 묶음」의 「여러 기록의 내보내기」, SUITE-N2) 그 폴더의 run.jsonl을 계약 19의 fold로 읽고 보관한 테스트 입력 사본의 해시와 id를 확인해 내보내기 판(지금 판 2, `hbs_record.md` 「내보내기 판 2」. FX-GEN2가 이 글의 낡은 「판 1」을 고쳤다)의 바이트를 stdout에 쓴다. 현재 프로젝트·팩·설치 디렉터리·장비가 필요하지 않다. 성공은 0이다. 인자·읽기·기록·출력 오류는 stderr에 원인이 있고 종료 코드는 2다. 내보내기 성공과 원래 실행의 판정은 독립이다. 전역 옵션 `--lang en|ko`는 사람이 읽는 진단과 사용법에만 적용한다.

작성부터 시뮬레이션과 내보내기까지의 예는 [시나리오 작성에서 실행 기록 내보내기까지](../spec/scenario-and-export.md)에 있다.

### FX-MEAS · 줄 단위 내보내기 `--format csv-lines` (판정 99의 GEN-R-17)

- `hbs export <실행 폴더> --format csv-lines`는 그 기록의 판정 줄과 측정 줄(`let`)을 한 행씩 싣는 줄 단위 CSV(`hbs_record.md` 「줄 단위 내보내기 판 1」)를 stdout에 쓴다. 읽기, 사본의 확인, 찢긴 마지막 줄(판단 D-11), 꼬리 줄이 없는 기록의 알림(BB-FN, 「FR 수정 FX-CLI」의 `hbs export` 문단 아래), 시작한 쪽의 알림(AIC-CLI, 같은 자리), 원인 글과 종료 코드는 `junit`, `csv`와 같다. 바이트는 언어 선택에 독립이다.
- 기록은 줄마다 접으며(`fold_run_to_torn`의 `observe`) 그 줄을 `hbs_record::RecordLines`에도 넘긴다. 기록 전체를 쥐지 않는다.
- `--format`의 값은 `junit`, `csv`, `csv-lines`의 셋이고 그 밖은 지금처럼 `InvalidValue { option: "--format" }`(종료 2)다. 대소문자가 다른 철자도 그 밖이다.
- **표면.** `Command::Export { folder, format }`의 `format`은 `ExportKind`다: `Report(ExportFormat)`(판 2의 `junit`, `csv`) 또는 `Lines`. `export_record(folder, format: impl Into<ExportKind>, out)`는 `ExportFormat`도 받는다(`From<ExportFormat>`). FX-MEAS2가 아래처럼 바꿨다.
- **사용법 줄.** FX-MEAS2가 아래처럼 바꿨다.
- 시험: `tests/fx_meas/`(판 1·3 손 기록의 손 기준, 두 언어, 판 2의 형식과 모르는 형식, `rails.hbt`의 실제 실행, 회귀 fixture 다섯 보드).

#### FX-MEAS2 · 한 짓기, 사용법 줄, 판 2의 팩 파일 근거 (FX-MEAS 요청 2·3·6)

```rust
pub use export::{ExportKind, export_record, torn_note};   // lib.rs. ExportKind는 hbs_record::ExportKind를 다시 내보낸 것
// BB-FN부터: pub use export::{ExportKind, Incomplete, export_record, no_tail_note, torn_note}
// (「FR 수정 FX-CLI」의 `hbs export` 문단 아래 「꼬리 줄이 없는 기록」)
// AIC-CLI부터: pub use export::{ExportKind, Exported, Incomplete, export_record, no_tail_note, started_by_note, torn_note}
// (같은 자리의 「시작한 쪽의 알림」)
```

- **한 짓기.** `ExportKind`는 `hbs_record`로 옮겼고(`hbs_record.md` FX-MEAS2 하위 절) `export.rs`와 `lib.rs`가 다시 내보낸다. 그래서 크레이트 밖에서도 `hbs_cli::ExportKind`(또는 `hbs_record::ExportKind`)로 닿는다. `export_record`는 기록을 줄마다 접으며 `Lines`일 때만 줄을 모으고 `hbs_record::export_report`로 바이트를 짓는다. 결과 화면(`hbs_runs::RunResults::export`)도 그 함수로 지으므로 같은 기록의 두 진입점은 같은 바이트다.
- **사용법 줄(8.1, 19.1).** `Usage: hbs export <run-folder> --format junit|csv|csv-lines` / `사용법: hbs export <실행 폴더> --format junit|csv|csv-lines`다. `hbs help`와 `hbs --help`의 그 줄도 같다. 전에는 `junit|csv`였다.
- **판 2의 팩 파일 근거(요청 6).** 실패·판정 불가·오류인 테스트의 결정한 줄이 머리의 입력에 없는 파일(팩의 그룹 파일)에 있으면 그 줄의 `expected`가 비고 `hbs export --format junit|csv`는 0으로 끝난다(`hbs_record.md` 「실패의 근거」). 전에는 `hbs export · <폴더> · Input <그 파일의 다이제스트>: <inputs의 경로>: could not read: …`로 종료 2였다.
- 시험: `tests/fx_cli`의 도움말 시험(새 사용법 줄, 두 언어), `tests/fx_meas/`의 모르는 형식 시험(사용법 줄, 두 언어), `tests/fx_meas/group_file.rs`(손 기록 `group_fail`의 판 2가 손 기준과 같다, 세 언어 선택. 회귀 fixture `nova_base`로 `group_fail.hbt`를 실제로 돈 실행의 판 2도 같다).

전역 언어 옵션은 실행 파일 이름 바로 뒤, 하위 명령 앞에서 한 번만 받는다. command_language가 고른 언어와 남은 argv를 나눈다. 뒤쪽의 --lang과 반복된 --lang은 사용법 오류다. engine의 사람용 stderr에도 적용한다. 공개 presentation의 select는 처음 고른 언어를 고정한다. 같은 값은 Ok이고 다른 값은 처음 값을 담은 Err다. language, label, is_english는 선택을 읽는다. console_format!, console_write!, console_writeln!은 양 언어 형식 문자열을 받아 해당 인자를 넣는다. error_message_in은 명시한 언어로 CliError의 내용을 보여 준다. Command::Export와 export_record는 실행 기록 폴더, 내보내기의 종류(`ExportKind`: 판 2의 `ExportFormat`이나 줄 단위, FX-MEAS)와 출력 writer를 사용한다. 기록 내보내기와 제어 응답의 기계 철자는 언어 선택에 독립이다.

## FR 수정 FX-CLI (판정 96)

이 절은 판정 96의 FX-CLI 지적이 바꾼 동작을 모은다. 앞 절과 다르면 이 절이 맞다.

**사람용 글의 언어(FR-ALL-18, FR-VER-5, FR-FNB-15, 판단 D-17).** 이 꾸러미가 고친 글은 영어와 한국어의 짝이고 `--lang`이 고른 하나만 보인다(기본 영어). 한도 초과의 글은 호스트가 고른 언어로 읽는 `hbs_files`의 `_in` 읽기(`read_input_limited_in`, `read_profile_chain_in`, `read_import_in`, `load_registry_with_drivers_in`, `read_pack_files_in`)로 받는다(뒤에 바뀜, 꾸러미 FU-LIM, main `2461e1b`: 바이트 읽기와 사슬은 넘은 한도를 값 `InputError::Limit`으로 받고 글은 보일 때 짓는다. `read_input_limited_in`은 없어졌고 `hbs_cli`는 `read_profile_chain_in`을 부르지 않는다. 끝의 「꾸러미 FU-LIM」. 뒤에 바뀜, 꾸러미 FU3-UI, main `0a89496`: `read_profile_chain_in`도 `hbs_files`에서 없어졌다. 언어가 답을 바꾸지 않는 `read_profile_chain`이 남는다, `hbs_files.md`의 「꾸러미 FU-LIM」). 팩 명령(`pack test|enable|list`)과 실행 명령 연결, `--image`, 벤치 포트 거부, 고아 정리, 장비 프로세스 종료, 콘솔 알림, 링크 사유(`Why::reason`)의 글이 그렇다. 언어를 모르는 라이브러리의 글(`hbs_files`의 실행 팩 설치, `hbs_wire::WireError`의 `Display`, `hbs_run_store`의 갈래 글)은 제품 기본 언어인 영어다(뒤에 바뀜, 꾸러미 UXR-L1: `hbs_files`의 실행 팩 설치 글은 짝이고 이 크레이트는 `_paired` 함수와 `InstallRefusal::text`로 받는다. 끝의 「UXR-L1」). 같은 포트에 둔 장비 둘의 거부는 지난 단계를 약속하지 않고 사실을 말한다: `devices <a> and <b> are on the same port <포트>; this version opens one device per port` / `장비 <a>, <b>: 같은 포트 <포트>에 있다. 이 판은 포트 하나에 장비 하나만 연다`(FR-FNB-6). 기록의 값은 언어와 상관없다: 코드 명령 연결 실패의 거절 `subject`는 영어 까닭을 싣는다.

**Debug 꼴 없음(FR-FNB-16, FR-VER-6).** 팩 명령의 오류는 사람의 글이다. TOML이 아닌 매니페스트는 `hbs: Pack <경로>: Unavailable (<줄>:<칸>: invalid TOML: Parser raw text: <파서의 글>)` / `hbs: 팩 <경로>: 쓸 수 없음(<줄>:<칸>: TOML이 아니다: 해석기 원문: <파서의 글>)`, 진단은 `<줄>:<칸> <심각도>[<종류>] <메시지>`, 나열 파일의 문제는 파일마다 그 까닭이다. `pack enable`의 실행 선언은 `program <파일>` 또는 `interpreter <이름> with <인자>`다. `pack list`의 레지스트리 문제는 `hbs check`와 같은 줄이다. PC 저장소 오류는 `hbs: PC store: Unavailable (<파일>: <작업>: <까닭>)` / `hbs: PC 저장소: 쓸 수 없음(…)`이다(꾸러미 UXR-L1 뒤 운영체제의 글은 `OS raw text: ` / `운영체제 원문: ` 뒤에 서고, 저장소가 지은 까닭은 `StoreDetail`의 그 언어 글이다).

**단계 낱말과 수(FR-VER-2, FR-ALL-08, FR-VER-9).** 정적 검사가 거부한 실행의 줄은 `hbs: static check refused the plan (<n> diagnostic[s]). Tests did not run` / `hbs: 정적 검사가 계획을 거부했다(진단 <n>개). 테스트를 돌리지 않았다`다(8.5절의 그 행을 바꾼다). 영어의 수는 하나일 때 단수다(`1 error listed above`). TOML과 UTF-8 오류는 줄 가운데에서 소문자(`invalid TOML`, `invalid UTF-8`)다.

**`hbs check`(FR-VER-14).** 테스트가 없는 입력은 `[Static check] No tests checked` / `[정적 검사] 검사한 테스트 없음` 한 줄을 stdout에 쓴다. 종료 코드는 20.5절 그대로다.

**사용법과 도움말(FR-FNB-22, FR-VER-11).** `run`의 사용법 줄은 설계 7장의 전체 꼴이다: `Usage: hbs run <test.hbt>... --dut <file.dut.toml> (--simulated | --bench <file> --arm <permit id>) --out <folder> [--test <id or title>]... [--tag <tag>]... [--image <name>=<path>]... [--require verified]` / `사용법: hbs run <test.hbt>... --dut <file.dut.toml> (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--test <id 또는 제목>]... [--tag <태그>]... [--image <이름>=<경로>]... [--require verified]`. `--arm`과 `--simulated`는 어느 차례든 `Conflict`다(22.2절의 `Missing { --bench }`는 `--simulated` 없이 `--arm`만 있을 때다). `hbs help`와 `hbs --help`(그것 하나만)는 언어 선택 줄, 명령 목록, 명령마다 사용법 줄을 stdout에 쓰고 0이다. 그 뒤에 인자가 있으면 그 인자가 받지 못한 인자다: `hbs help extra`는 `hbs: unknown argument: extra` / `hbs: 알 수 없는 인자: extra`와 `run`의 사용법 줄, 2(`parse_args`. 꾸러미 BB3-FIX-FN, 검토 BB3-FN의 F6: 앞에는 `help`를 모르는 인자로 말했다. 시험 `tests/bb3_fn`의 `help_with_an_argument_names_that_argument`). 명령 없음의 글은 `hbs: missing command. Available commands: run, fmt, check, plan, export, engine, pack, probe, safe, permit, help` / `hbs: 명령이 없다. 명령은 run, fmt, check, plan, export, engine, pack, probe, safe, permit, help이다`다.

**도움말의 `permit`(FX-CLI3, FX-CLI2 요청 1. 꾸러미 CSVD가 `convert`를 더해 13줄이 되었다, 23.1절).** 명령 목록 글은 `Commands: run, fmt, check, plan, export, engine, pack, probe, safe, permit, help` / `명령: run, fmt, check, plan, export, engine, pack, probe, safe, permit, help`이고, 도움말은 12줄이다: 언어 선택 줄, 명령 목록, 그다음 `run`, `fmt`, `check`, `plan`, `export`, `engine`, `pack`, `probe`, `safe`, `permit`의 사용법 줄(각 명령의 사용법 오류 뒤에 쓰는 그 줄, `permit`은 `Usage: hbs permit list [--format csv]` / `사용법: hbs permit list [--format csv]`). 위의 명령 없음의 글에도 `permit`이 있다. 시험: `tests/fx_cli`의 `help_shows_every_command_and_usage_line_in_the_chosen_language`(12줄 전부)와 `no_command_names_every_command_in_the_chosen_language`(실제 `hbs.exe`, `--lang` 없음·`en`·`ko`), `tests/binary`, `main.rs`의 단위 시험.

**`pack enable`의 확인(FR-FNB-21).** 허용을 기록하지 않은 끝은 stderr에 한 줄을 쓰고 1이다: 읽은 줄이 팩 id가 아니면 `hbs: Pack <id>: permission not recorded: the line read is not the pack id` / `hbs: 팩 <id>: 허용을 기록하지 않았다: 읽은 줄이 팩 id가 아니다`, 줄 전에 입력이 끝나면 `… the input ended before a line with the pack id` / `… 팩 id의 줄 전에 입력이 끝났다`.

**시뮬레이션 실행의 팩 상태(FR-FNB-4).** `Install::with_machine_root(root)`가 준 PC 저장소가 있으면 시뮬레이션 실행과 `check`·`plan`도 사용자·프로젝트 팩의 신뢰 기록을 읽어 기록 머리 `packs[].state`와 플래그 `development_pack`에 실제 상태를 싣는다. `hbs.exe`와 엔진은 제품 뿌리를 준다. 라이브러리 호출자가 주지 않으면 지금처럼 읽지 않는다.

**실행 폴더의 길이(FR-VER-3).** 시뮬레이터는 실행 폴더에서 시작하므로(6.4절) 실행 폴더가 258자(UTF-16, `MAX_PATH`에서 끝 문자와 붙는 역슬래시를 뺀 것)보다 길면 폴더를 만들기 전에 거부한다: `hbs: --out: Unavailable (the run folder would be <n> characters long; the simulator cannot start in a folder longer than 258)` / `hbs: --out: 쓸 수 없음(실행 폴더가 <n>자가 된다. 시뮬레이터는 258자보다 긴 폴더에서 시작하지 못한다)`, 종료 2.

**시뮬레이터가 말한 원인(FR-VER-4의 기록 몫).** 역할을 열기 전에 시작이 실패하면(`handshake_failed`, 시작 중 `launch_failed`) 링크를 먼저 끝내고, 결함의 `detail`에 글이 없으면 시뮬레이터가 stderr에 쓴 마지막 1024바이트를 `detail.text`로 싣는다(`hbs_link::Ended::stderr`. 링크의 끝이 다 확인되지 않았으면 그때까지 읽은 마지막 1024바이트이고, 다 읽었는지는 모른다: 끝내기의 줄이 그렇다고 말한다, 6.6절의 4). 결함 줄은 그대로 끝이 찾은 것(`sim_not_exited`)보다 앞이다.

**콘솔 알림(FR-FNB-12).** `run_console`과 `run_bench_console`은 알림을 설치하지 못하면 22.3절의 `Control` 줄을 쓰고 실행하지 않는다. 실행 뒤 해제가 실패하면 그 줄을 쓰되 종료 코드는 기록의 접은 값이다.

**무인 허가(FR-FNB-11).** `--arm <id>`의 허가가 PC 저장소에 없으면 장비를 열기 전에 사전 점검 거부 `permit-missing`(`hbs: [Preflight] permit-missing: Permit <id> not found` / `hbs: [사전 점검] permit-missing: 허가 <id> 없음`)이고 기록 머리에 그 허가를 적지 않는다(무장 기록이 생기기 전이다). 허가를 발급할 때 그 시각에 만료된 허가는 파일에서 지운다(`hbs_machine_store.md`, FR-FNB-28).

**벤치 제어의 거부(FR-FNB-3, FR-FNB-14).** 팩 요청과 철자가 없는 호스트 거부(그 밖의 오류는 지금처럼 `bench_request_refused`)의 오류 답에 호스트의 이유를 영어와 한국어로 싣는다(`hbs_wire.md`의 `data.reason`). 벤치 실행 시작의 거부는 원인마다 세부가 다르다: 열린 벤치가 없으면 `invalid_request / no_open_bench`, 몸에 세대가 없으면 `invalid_request / invalid_body`, 작업 통로가 닫혔으면 `io`, 진행 중인 요청과 겹치면 `busy`(세부 없음).

**`hbs export`(FR-FNB-7, FR-VER-12, FR-FNB-23, FR-VER-7, 판단 D-11).** 원인 글은 `hbs export · <폴더> · <원인>` 한 줄이고 `hbs:`가 다시 나오지 않으며, 경로는 호출자가 준 철자다(`\\?\` 접두가 없다). 뒤에 바뀜(꾸러미 BB3-FIX-FN, 검토 BB3-FN의 F7): 읽지 못한 파일의 경로도 그 철자로 짓는다. 기록은 `<폴더>\run.jsonl`, 입력 사본은 그 위 폴더의 `inputs\<hex>`이고 위 폴더는 `<폴더>`의 부모다(마지막 부분이 이름이 아닌 `.`, `..`이면 `<폴더>\..`). 예: `hbs export runs\nothere --format csv`는 `hbs export · runs\nothere · runs\nothere\run.jsonl: could not read: Engine raw text: <시스템의 글>`, 입력 사본이 없는 `runs\r`은 `hbs export · runs\r · Input sha256:<hex>: runs\inputs\<hex>: could not read: Engine raw text: <시스템의 글>`(원문 표지는 꾸러미 UXR-L1). 앞에는 그 경로가 절대 경로였다(기록과 입력을 `<폴더>`의 절대 꼴로 읽었다). 시험: `tests/bb3_fn`의 `an_export_that_cannot_read_names_its_paths_as_given`. 마지막 줄이 찢긴 기록은 그 앞의 온전한 줄까지 미완 실행으로 내보내고(종료 0, `[run]` 항목의 `incomplete`), stderr에 `hbs export · <폴더> · <기록>:<줄>: incomplete record: the last line ends without its line feed (<n> bytes, not exported); the whole lines before it are exported`(꾸러미 UXR-L1 뒤 `<n>`이 1이면 `1 byte`) / `… 기록 미완: 마지막 줄이 줄바꿈 없이 끝났다(<n>바이트, 내보내지 않음). 그 앞의 온전한 줄까지 내보냈다`를 쓴다. 기준: `fixtures/s7/export/torn-tail.csv`. `export_record`는 찢긴 줄을 돌려주고 `torn_note`가 그 글을 짓는다(BB-FN부터 `Incomplete::Torn`으로, 아래).

- **꼬리 줄이 없는 기록(BB-FN, 판정 BB-X의 BB-X-2).** 모든 줄이 LF로 끝나지만 마지막 줄이 꼬리(`tail`)가 아닌 기록(`hbs_run_store.md` 6절의 6: `complete: false`)도 세 형식(`junit`, `csv`, `csv-lines`) 모두 그 줄까지 미완 실행으로 내보내고 종료 0이다. 바이트는 앞과 같다: 판 2는 `[run]` 항목의 이유에 `incomplete`가 들고, 줄 단위 내보내기는 판정·측정 줄만 싣는 꼴이라(`hbs_record.md` 「줄 단위 내보내기 판 1」) 완성 기록의 것과 같다. 그래서 BB-FN부터 세 형식 모두 stderr에 찢긴 줄의 알림과 같은 꼴의 한 줄을 쓴다: `hbs export · <폴더> · <기록>:<마지막 줄>: incomplete record: the record ends with this line, without its tail line; all its lines are exported` / `hbs export · <폴더> · <기록>:<마지막 줄>: 기록 미완: 기록이 꼬리 줄 없이 이 줄에서 끝났다. 모든 줄을 내보냈다`(`--lang`의 언어, 없으면 영어). `<마지막 줄>`은 기록의 마지막 줄의 번호(1부터)다. 앞에는 stderr가 비어 있어, 특히 줄 단위 CSV에서는 내보낸 실행이 미완이라는 사실이 어디에도 보이지 않았다. 찢긴 기록에는 지금처럼 찢긴 줄의 알림 하나만 쓴다(그 기록도 꼬리가 없다). 미완의 알림은 어느 기록에나 많아야 하나다. 머리에 `started_by`가 있으면 그 줄이 미완의 알림 앞에 선다(아래 「시작한 쪽의 알림」).
- **표면.** `export_record`의 답은 `io::Result<Option<Incomplete>>`다(앞에는 `io::Result<Option<TornLine>>`. 이 크레이트 밖의 호출자는 없다). `pub enum Incomplete { Torn(TornLine), NoTail { last: u64 } }`: 완성 기록은 `None`, 찢긴 기록은 `Torn`, 꼬리 줄만 없는 기록은 `NoTail`(`last`는 마지막 줄의 번호)이다. `pub fn no_tail_note(folder: &Path, last: u64) -> String`이 위의 글을 짓는다. `lib.rs`는 `pub use export::{ExportKind, Incomplete, export_record, no_tail_note, torn_note}`다. AIC-CLI가 답을 `Exported`로 바꿨다(아래).
- 결과 화면의 내보내기 몫은 이 꾸러미의 것이 아니다(BB-FG).
- 시험: `tests/bb_fn/`의 `a_record_without_its_tail_is_exported_with_a_note_that_it_is_incomplete`(실제 `hbs.exe`, `--lang` 없음·`en`·`ko`. 꼬리 줄만 뺀 `no_verdict` 기록의 세 형식: CSV는 `torn-tail.csv`, JUnit은 이 꾸러미가 손으로 쓴 `tests/bb_fn/no-tail.xml`, 줄 단위는 `LINES_NONE`. 꼬리 줄만 뺀 `rails` 기록의 줄 단위는 `LINES_RAILS`. 종료 0과 알림의 줄 그대로). 찢긴 기록의 알림이 하나뿐인 것은 `tests/export`의 `a_record_with_a_torn_last_line_exports_its_whole_lines_as_incomplete`가 본다.
- **시작한 쪽의 알림(AIC-CLI, 판정 AIC-R의 남은 것 4).** 머리에 `started_by`(`hbs_record.md`의 「시작한 쪽」, 계약 59의 8절)가 있는 기록을 내보내면 세 형식(`junit`, `csv`, `csv-lines`) 모두 stderr에 다른 알림과 같은 머리의 한 줄을 쓴다: `hbs export · <폴더> · ` 뒤에 결과 보기의 행과 같은 글(`docs/spec/ux.md` 3절의 「시작 · AI 에이전트」). `hbs export · <폴더> · Started · AI agent · <name> · <approval>` / `hbs export · <폴더> · 시작 · AI 에이전트 · <이름> · <승인>`이다. `<이름>`은 `Claude`, `Codex`, `Copilot`이고, `<승인>`은 AI 조작 승인 축의 낱말이다: `asked`는 `Allowed` / `허용됨`, `kind_allowed`는 `Always allowed (this conversation)` / `늘 허용(이 대화)`, `without_approval`은 `Proceeded without approval` / `승인 없이 진행`. 낱말은 앱과 같은 원천(`hbs_schema::language::StatusWord`의 `StartedByAnAiAgent`, `Allowed`, `AlwaysAllowedInThisConversation`, `ProceededWithoutApproval`, `ValueUnknownToThisVersion`)에서 온다. 언어는 `--lang`의 것, 없으면 영어다.
  - **모르는 철자.** 이 판이 읽지 못하는 멤버(`StartedByRecord::Unrecognized`)는 `hbs export · <폴더> · Started · Value unknown to this version <원문>` / `hbs export · <폴더> · 시작 · 이 버전이 모르는 값 <원문>`이다. `<원문>`은 기록이 지닌 멤버의 JSON 글 그대로다(이스케이프를 풀지 않는다, FB-2). 결과 보기의 그 행과 같은 글이다.
  - **멤버가 없는 기록.** 줄이 없다. 사람이라고도 명령줄이라고도 짓지 않는다(계약 59의 8절). 그래서 `hbs run`의 기록과 이 판 앞의 기록은 지금처럼 stderr가 비어 있다(완성 기록이면).
  - **바이트와 종료 코드.** 내보내기의 바이트(stdout)와 종료 코드는 멤버를 뺀 같은 기록의 것과 같다. 내보내기 판(JUnit·CSV 판 2, 줄 단위 판 1)에는 멤버를 더하지 않는다.
  - **차례.** 알림은 기록의 차례로 난다: 먼저 시작한 쪽(기록의 머리, 첫 줄), 다음에 미완의 알림(기록이 끝나는 자리: 찢긴 줄 또는 꼬리 줄 없음). 알림은 많아야 둘이다.
  - **오류로 끝나는 길.** 내보내기가 오류로 끝나면(종료 2: 머리를 읽지 못한 기록, 사본이 없거나 해시가 다른 입력, 출력 오류 따위) 지금처럼 원인 줄 하나뿐이다. 시작한 쪽의 줄은 쓰지 않는다(내보내기가 끝나지 않았다).
  - **표면.** `export_record`의 답은 `io::Result<Exported>`다(앞에는 `io::Result<Option<Incomplete>>`. 이 크레이트 밖의 호출자는 없다). `pub struct Exported { pub started_by: Option<StartedByRecord>, pub incomplete: Option<Incomplete> }`: `started_by`는 머리의 멤버를 읽은 그대로(없으면 `None`), `incomplete`는 앞의 `Incomplete`(완성 기록은 `None`)다. `Exported::notes(&self, folder: &Path) -> Vec<String>`가 위의 차례로 알림을 짓고(`started_by_note`, 그다음 `torn_note` 또는 `no_tail_note`), `main.rs`는 그 줄들을 stderr에 쓴다. `pub fn started_by_note(folder: &Path, by: &StartedByRecord) -> String`이 시작한 쪽의 줄을 고른 언어로 짓는다. `lib.rs`는 `pub use export::{ExportKind, Exported, Incomplete, export_record, no_tail_note, started_by_note, torn_note}`다.
  - 시험: `src/export.rs`의 `tests::the_note_of_who_started_the_run_is_the_results_row_after_the_export_head`(아홉 값과 모르는 철자의 원문 둘, 두 언어, 손으로 쓴 글). `tests/aic_cli/`(실제 `hbs.exe`, `--lang` 없음·`en`·`ko`, 세 형식, 시뮬레이터 없음. 기록은 손 기록 `fixtures/s9/operator/operator.run.jsonl`(판 4)의 머리 `packs` 뒤, `source` 앞에 손으로 쓴 멤버 파일 `tests/aic_cli/started-by.cases`의 멤버를 넣은 것. 그 자리는 AIC-R의 손 머리 `fixtures/s10/control/agent-started.run.jsonl`의 자리와 같다): `a_record_an_ai_operation_started_is_exported_as_without_it_and_says_so_on_stderr`(에이전트 셋과 승인 셋, 멤버 없는 기록의 바이트와 종료 코드, 그 기록의 빈 stderr), `a_started_by_this_version_does_not_read_is_its_text_after_the_word_of_an_unknown_value`(다른 에이전트, 다른 `by`, 다른 승인, ASCII 밖 글자, 이스케이프), `who_started_the_run_comes_before_the_note_of_an_incomplete_record`(꼬리 줄이 없는 기록과 찢긴 기록에서 두 줄의 차례), `a_failed_export_of_a_record_an_ai_operation_started_says_only_its_cause`(사본이 없는 입력, 종료 2와 원인 줄 하나가 멤버 없는 기록과 같음).

**드라이버.** driver_std는 주 동작을 보낸 뒤 `*OPC?` 단계의 실패를 `outcome_unknown`으로 낸다(`hbs_driver_std.md`, FR-FNB-1). driver_gdb는 `E NN`과 NAK를 장비의 거절 결과(`outcome: rejected`)로, 쓰기 전 취소를 `not_sent`로 낸다(`hbs_driver_gdb.md`, FR-FNB-17·18).

**제어 줄의 결함(FR-FNB-13).** 잘못된 제어 줄의 원인을 기록에 이름으로 남기려면 `hbs_record::ControlLoss`에 갈래가 더 필요하다. 이 꾸러미의 범위 밖이라 바꾸지 않았다. 진단 줄(`Transport message: …`, 꾸러미 UXR-L1 뒤 `Engine raw text: …`)은 지금처럼 원인을 보인다.

시험: `tests/fx_cli`(실제 `hbs.exe`, `--lang` 없음·`en`·`ko`), `tests/export`, `tests/stage_options`, `tests/bench_run/interactive/safety`, `console::tests::flow::a_console_owner_that_cannot_install_says_why_and_runs_nothing`.

## FR 수정 FX-CLI2 (판정 96, 99와 그 9절)

이 절은 꾸러미 FX-CLI2가 바꾼 동작을 모은다. 앞 절과 다르면 이 절이 맞다.

**`hbs check`와 `hbs plan`의 모델 역할(FR-VER-4).** 20.5절 2의 `[identify]` 사전 점검 거절 줄 뒤에, 프로필이 시뮬레이션 모델을 이름 대면 `hbs_plan::model_refusals(프로필, 모델)`의 거절마다 한 줄을 그 차례로 쓴다: `hbs: [Preflight] model-role-unknown: <역할> (named in the model <모델 경로>; the DUT profile has no such role)` / `hbs: [사전 점검] model-role-unknown: <역할> (모델 <모델 경로>에 쓰였으나 DUT 프로필에 없는 역할)`. 모델 경로는 적재가 프로필의 층 곁에서 푼 경로 그대로다. 모델의 역할 이름에는 범위가 없어 줄과 칸은 싣지 않는다(판정 96의 9절, 보류). 이 줄도 20.5절 4의 사전 점검 거절 줄이라 종료 코드는 `Findings`(1)다. `hbs run`은 같은 거절을 지금처럼 시뮬레이터를 띄우기 전에 낸다.

**`hbs permit list [--format csv]`(FR-GAP-1).** 이 PC의 무인 실행 허가를 보인다. PC 저장소에는 쓰지 않는다.

- 공개 표면: `Command::PermitList(PermitListRequest { format })`, `PermitListFormat::{Text, Csv}`, `permit_list(&PermitListRequest, &StoreRoot, out, err) -> Result<PermitListCode, CliError>`, `PermitListCode::{Listed = 0, Errored = 2}`. `hbs.exe`는 제품 뿌리(`hbs_machine_store::read::product_root`)를 준다.
- 인자: 하위 명령은 `list` 하나다. 없으면 `Missing { <permit-command> }`, 다른 낱말은 `Unknown`이다. `--format`은 한 번이고 값은 `csv`뿐이다(다른 값 `InvalidValue`, 두 번 `Repeated`, 값 없음 `Missing`). 그 밖의 인자는 `Unknown`이다. 사용법 줄은 `Usage: hbs permit list [--format csv]` / `사용법: hbs permit list [--format csv]`다.
- 읽기: 허가 파일 하나만 `hbs_machine_store::write::read_permits`로 읽는다. 폴더와 파일을 만들지 않고, 쓰기 차례를 잡지 않고, 다른 네 파일을 읽지 않는다. 파일이 없으면 허가가 없다. 읽지 못하거나 모양·판이 틀린 파일은 stderr의 `hbs: PC store: Unavailable (<파일>: <까닭>)` / `hbs: PC 저장소: 쓸 수 없음(<파일>: <까닭>)`이고 종료 2이며 stdout에는 아무것도 없다. stdout에 쓰지 못하면 8.5절의 `Output` 줄과 종료 2다.
- 만료 여부는 엔진의 규칙이다: 지금의 UTC 초(내림)가 `expires_utc` 이상이면 지났다. 묶임, 신원, 워치독 정책은 판단하지 않는다(엔진이 무장할 때 본다).
- 사람용 꼴(`--lang`의 언어): 허가가 없으면 `No unattended permits on this PC` / `이 PC에 무인 실행 허가 없음` 한 줄이다. 있으면 `Unattended permits on this PC: <n>` / `이 PC의 무인 실행 허가: <n>개` 다음에 파일의 차례로 허가마다 한 줄이다.
  - `<id> · Expires <YYYY-MM-DD HH:MM:SS> UTC · <만료 여부> · Bench <벤치> · DUT profile <프로필> · Devices <장비> (<신원>), … · <테스트 묶음>`
  - `<id> · 만료 <YYYY-MM-DD HH:MM:SS> UTC · <만료 여부> · 벤치 <벤치> · DUT 프로필 <프로필> · 장비 <장비>(<신원>), … · <테스트 묶음>`
  - 만료 여부는 `Expiry time passed` / `만료 시각 지남`, `Before expiry time` / `만료 시각 전`이고, 시계를 UTC 초로 읽지 못하면 ux 3절의 `Unknown` / `알 수 없음`이다. 시스템 시각이 담지 못하는 만료는 날짜 대신 `UTC seconds <n>` / `UTC 초 <n>`이다.
  - 신원은 ux 3절 「장비 신원」의 낱말(`Match`/`일치`, `No declaration`/`선언 없음`, `Cannot verify`/`확인할 수 없음`, `Mismatch`/`불일치`)이다. 묶인 장비가 없으면 `No devices` / `장비 없음`이다.
  - 테스트 묶음은 `No test bundle` / `테스트 묶음 없음` 또는 `Test bundle <digest>` / `테스트 묶음 <digest>`다(벤치 패널의 허가 줄과 같은 말).
  - 워치독 예외가 있는 허가는 줄 끝에 ` · Unattended operation without a watchdog allowed` / ` · 워치독 없는 무인 실행 허용`이 붙는다(허가 양식의 말).
- 기계 꼴(`--format csv`): 언어와 상관없다. UTF-8, BOM 없음, CRLF(`hbs export`의 CSV와 같다). 머리 행 `permit_list_version,permit_id,expires_utc,expires_utc_seconds,expired,bench,profile,devices,test_bundle,without_watchdog`, 그다음 파일의 차례로 허가마다 한 행이다. 허가가 없으면 머리 행뿐이다.
  - `permit_list_version`은 판 `1`이다.
  - `expires_utc`는 `YYYY-MM-DDTHH:MM:SSZ`이고 날짜를 지을 수 없으면 빈 칸이다. `expires_utc_seconds`는 저장된 정수 그대로다.
  - `expired`는 `true`/`false`이고 시계를 모르면 빈 칸이다.
  - `devices`는 `<장비>=<신원>`을 `;`로 잇는다. 신원은 저장 철자(`matched`, `not_declared`, `unverifiable`, `mismatched`)다.
  - `test_bundle`은 digest 글이고 묶음이 없으면 빈 칸이다. `without_watchdog`은 `true`/`false`다.
  - 칸은 모두 이름, digest, 수, 날짜, 낱말이라 따옴표가 필요 없다.
- 도움말: `hbs help`의 명령 목록·사용법 줄과 명령 없음의 글의 `permit`은 FX-CLI3이 더했다(위 FX-CLI 절의 「도움말의 `permit`」).
- 시험: `tests/fx_cli2/permits`(실제 `hbs.exe`의 빈 목록·CSV·사용법 오류, 손으로 쓴 허가 파일의 목록), `permits::tests`(두 언어, 만료의 경계, CSV), `hbs_machine_store`의 `storage::the_permits_are_read_from_their_file_alone_and_nothing_is_written`. 프로세스 시험의 `hbs.exe`는 작업자의 사용자 폴더에 있는 빈 저장소를 읽는다(20.21절의 「시험의 앱 자료」).

**벤치 세션과 PC 저장소 호스트의 글(FX-CLI 요청 4).** `bench/interactive.rs`, `manual.rs`, `manual_scope.rs`, `observation.rs`, `selection.rs`, `service.rs`, `drive/live.rs`, `drive/commands.rs`, `monitor.rs`와 `machine.rs`의 사람용 글은 영어와 한국어의 짝이다.

- 호스트의 거부(`CliError::MachineHost`)는 두 언어를 함께 지닌다. 엔진의 stderr는 `--lang`의 것을 쓰고, 제어 답의 `data.reason`(묶음 C)에는 두 언어가 실린다. 다른 오류에서 지은 거부도 그 오류의 두 언어 글을 싣는다(앞에는 콘솔 언어 하나가 두 칸에 들었다).
- 기록에 실리는 값은 언어와 상관없다(ADR 0037 A.5). 벤치 세션 거절의 `detail`(실행 준비의 거절, 수동 기록의 거절)은 콘솔 언어와 상관없이 한국어 꼴이다. `execute.rs`가 거절 `subject`에 싣는 꼴과 같다. 철자(`kind`, 제어 답의 `detail`)는 그대로다.
- 시작 거부의 제어 글(`NotStarted.message`)은 엔진 제어의 다른 시작 거부처럼 한국어다. 두 언어의 글은 FX-CLI3부터 답의 `reason`에 있다(22.5절의 「시작 거부의 글」).
- `Debug` 꼴을 사람의 글로 바꿨다. 장비 주소의 문제는 그 말(`Device address: Host names are unavailable` / `장비 주소: 호스트 이름을 사용할 수 없음`), 프로세스 생존 질문이 기한 안에 답을 받지 못한 것은 `the system did not answer within 5000 ms` / `시스템이 5000 ms 안에 답하지 않음`, 제어 값이 선언 타입에 맞지 않는 것은 그 까닭(`not a value of the declared type: <원문>` 등), 읽지 못한 DUT 사슬은 8.2절의 사슬 글, 해석에 실패한 DUT 프로필은 층마다 `<파일>: <심각도>[<종류>] <메시지>`다. 이 버전이 모르는 값은 ux 3절의 `Value unknown to this version <값>` / `이 버전이 모르는 값 <값>`이다. 장비 키로 읽지 못한 주소의 까닭은 벤치의 다른 자리(`bus_open.rs`, `connection.rs`, `mod.rs`, `recovery.rs`)에서도 두 언어다(앞에는 한국어 하나였다).
- 시험: `tests/fx_cli2/bench_session`(실제 `hbs.exe engine`: 열린 벤치 없는 요청, 배선 없는 역할, 등록되지 않은 수동 세션 타입), `tests/fx_cli2/machine`, `tests/fx_cli2/sources`(이 파일들의 한국어 글은 모두 영어 짝의 둘째), `bench::language_tests`.

## 꾸러미 FU-LIM: 넘은 입력 한도의 값

`hbs_files`의 한도 있는 읽기(`read_input_limited`, 사슬의 `read_profile_chain`)가 넘은 한도를 값 `InputError::Limit { path, exceeded }`로 준다(`hbs_files.md`의 「꾸러미 FU-LIM」). 이 크레이트가 맞춘 것이다.

- **읽기.** `src/reading.rs`는 import 하나(`read_import_in`, 콘솔 언어)만 감싼다. 바이트 읽기와 사슬은 `hbs_files`의 읽기를 바로 부른다.
- **글.** 8.2절의 `Input(Limit)` 행이다. `text::input_in`이 그 언어로 짓는다. 콘솔의 바이트는 앞과 같다(앞에는 읽기가 콘솔 언어의 한도 글을 `Read`의 `detail`에 실었다). 바뀐 것은 두 언어의 짝이다: 목록 프로필의 이유(A8, `dut-profile-unreadable`의 두 언어 글)와 엔진 제어의 시작 거부의 `reason`은 언어마다 그 언어의 한도 글이다(앞에는 콘솔 언어의 글이 두 짝에 다 들었다).
- **이미지(A9).** 한도를 넘은 이미지는 지금처럼 `Unreadable`이고 그 글(`읽지 못했다: <경로>: <한도의 글>`)은 콘솔 언어로 앞과 같은 바이트다.
- **팩 명령.** `pack test|enable`의 매니페스트와 프로젝트 파일이 한도를 넘으면 `CliError::Pack`의 까닭이 한도의 글을 두 언어로 지닌다. 콘솔의 바이트는 앞과 같다.
- **엔진 제어의 시작 거부.** `Input(Limit)`은 `load` 거부이고 `path`는 그 파일, `detail`은 `--lang`과 상관없이 한도의 영어 글이다(`ExpectedChain`과 같은 규칙). `reason`의 두 언어 글은 8.2절의 행이다. 앞에는 `Read`의 `detail`, 곧 콘솔 언어의 한도 글이었다. 앱은 엔진을 `--lang` 없이 띄우므로 앱이 받는 `detail`의 바이트는 같다.
- **벤치 제어의 거부.** `Input(Limit)`은 `invalid_request / bench_request_refused`이고 호스트의 이유(`data.reason`)가 두 언어의 8.2절 글이다(`hbs_wire.md`의 「제어 오류의 이유(FR-FNB-3)」, 사슬의 거부와 같다). 앞에는 `io`에 한도의 글을 `detail`로 실었다. `io`의 `detail`은 파일 파서나 OS의 원문의 자리다.
- **기록.** 이 글들은 실행 기록에 들지 않는다: 적재의 거절은 실행 폴더 앞이고, 목록 프로필의 경고와 이미지의 사실은 기록에 글이 없다. 코드 명령의 `code-host-unavailable` 거절 `subject`에 드는 팩 파일 읽기의 글은 `hbs_files.md`의 「꾸러미 FU-LIM」대로 바이트를 지킨다.
- **시험.** `text::tests::the_load_errors_have_the_words_of_8_2`(두 한도의 두 언어), `engine_control::refusal_words_tests::a_file_over_its_input_limit_is_refused_with_its_path_and_the_limit_in_each_language`, `bench::reason_tests::a_file_over_its_input_limit_is_the_hosts_refusal_with_its_reason_in_both_languages`, `tests/fx_cli`의 `a_profile_layer_and_a_procedure_file_over_their_limits_are_said_in_the_chosen_language`(실제 `hbs.exe`의 `check`와 `run`, `--lang` 없음·`en`·`ko`, 먼 층의 크기 한도와 절차 파일의 줄 한도). `tests/check/limits`와 `fx_cli::an_input_over_its_limit_is_said_in_the_chosen_language`는 고치지 않았고 통과한다(콘솔의 바이트가 같다).

## 꾸러미 FU3-ENG: 엔진의 끝 코드, 부하에 민감한 시험, 적합성 실패 글

- **엔진의 끝 코드(E1).** 22.4절의 표와 22.5절의 「바뀜(FU3-ENG, 주도 세션의 판정 J73)」이다.
- **사건으로 촉발되는 프로세스 시험(E2).** 부하에서 실시간 기한이 판정을 바꾸던 시험이 사건을 기다린다. 제품의 기한(심장박동 3 s, 장비 안전의 기한)은 그대로다.
  - `bench_run::interactive::recovery`의 셋(`a_recovery_without_a_connection_confirms_by_readback_and_clears_only_that_channel` 들): 데모 팩의 응답 기한 200 ms가 드라이버의 교환 전체(쓰기 포함)를 묶어, 부하로 드라이버의 스레드가 그만큼 멈추면 상대에 바이트가 닿기 전에 쓰기가 기한으로 실패했다(main `9965fd4b`의 전체 gate: `fan: Error response not_sent write: Timeout`). 시험은 복사한 팩의 그 기한을 30 s로 바꾸고 팩을 다시 허용한다(`Case::patient_driver`). 그러면 교환은 호출 기한 5 s(제품 상수)가 묶고, 결과는 상대가 요청마다 보내는 답으로 정해진다. 기다리는 사건: 엔진의 답(`bench.recover`의 답, `engine.shutdown`의 답), 상대의 끝, 엔진 프로세스의 끝.
  - `gate::crash::ending_the_real_engine_keeps_its_simulator_alive_to_finish_the_saved_plan`: 시험은 심장박동을 보내지 않고 시뮬레이터의 대본 줄(`hbs-sim: fault …; device.invoke; no_reply`)을 20 s 기다렸다. 부하로 실행이 그 호출에 닿기 전에 3 s의 심장박동 기한이 지나면 엔진이 실행을 안전화해 그 줄은 오지 않았다(main `9965fd4b`의 전체 gate: 맞는 complete 줄 없음). 이제 그 줄을 기다리는 동안 0.5 s마다 심장박동을 보낸다(앱의 주기). 기다리는 사건: 대본의 그 줄. 한도는 엔진 프로세스의 감독 한도(60 s)이고 고장 난 경우만 묶는다.
  - 같은 꼴로 함께 고친 것: `tests/control`의 `eof_during_an_energized_exchange_safes_and_records_the_end_and_tail`(심장박동 없이 시뮬레이터의 준비 줄을 기다렸다. 이제 기다리는 동안 심장박동을 보낸다. 심장박동 만료 시험은 일부러 보내지 않는다). `tests/bench_run/interactive`의 대본 줄 기다림(`callback_faults`, `debug_faults`의 `resumed_late`, `dll_fault`, `exchange_faults`, `fx_bench`, `manual`, `opening`, `protection_faults`)은 8~20 s 동안 심장박동 없이 기다렸다. 이제 시험 소유자의 `Client::journal_line`이 0.5 s마다 심장박동을 보내며 그 줄을 기다린다(한도는 사례의 감독 한도).
  - 끝 코드의 경합: 기록을 쓰지 못해 벤치 세션이 스스로 끝나는 사례(`callback_faults`의 `record`, `debug_faults`의 `record`·`manual_record`, `manual`의 `record_disarmed`·`record_armed`)는 그 끝과 시험의 입력 끝이 경합해 엔진의 끝 코드가 0이기도 2이기도 했다. 시험은 세션이 닫혔다는 관찰(`bench.changed`의 `closed`)을 기다린 뒤 입력을 닫는다(`Client::until_closed`): 그러면 쥔 것이 없어 0이다.
  - 같은 꼴로 남은 것(고치지 않음): 데모 팩 드라이버와 루프백 재생 상대를 쓰는 `bench_run`의 다른 시험(응답 기한 200 ms. 팩 다이제스트가 바뀌면 손으로 쓴 레지스트리 다이제스트가 있는 시험(`only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end`)의 손 값을 다시 지어야 해서 이 꾸러미에서는 하지 않았다), `hbs_link` 적합성 연결의 프로세스 띄우기 기한 5 s(`conformance/connection.rs`의 `LIMIT`, 제품 상수). 뒤에 바뀜: 그 `bench_run` 시험 가운데 부하에서 떨어진 것은 꾸러미 LOAD-2가 고쳤다(아래 「꾸러미 LOAD-2」). 나머지(손으로 쓴 레지스트리 다이제스트의 시험도)는 꾸러미 LOAD-6이 고쳤다.
- **코드 명령 메모리 적합성의 까닭(E3).** `hbs pack test`의 `<명령> <digest> failed · <까닭>`에서 까닭은 콘솔 언어다(앞에는 영어뿐이었다). 줄의 꼴(`passed`, `failed`, `·`의 자리)은 그대로다.
  - 호스트가 짓는 글은 두 언어의 짝이다(`src/packs/command_test.rs`). 연결의 고장은 `hbs_link::command::Fault`의 `words`(`hbs_link.md`의 「FU3-ENG」)이고, 엔진의 거부 글(`hbs_engine::command::prepare`의 `Detail`), 명령이 보낸 줄, 전송과 운영체제의 원문은 원문 그대로다.
  - 실행 호스트(`src/packs/command/host.rs`)가 엔진에 주는 같은 고장의 글, 곧 `CallReply`의 `detail`과 기록의 바이트는 `Fault::detail`이고 앞과 같다(`packs/command/values.rs`의 `run`, `invoked`, `finished_on`, `hbs_link`의 `PackProcess`). 실행 호스트의 콘솔 줄(`<팩>: <글>`)도 같은 `detail`이라 바이트가 같다.
- **다른 크레이트의 글(E4).** 적합성 실패 글에 다른 크레이트 값의 `Debug` 꼴이 없다: `hbs_rpc` 오류와 끝 사유는 `hbs_rpc`가 짓는 글(`Error::said`, `EndReason::said` 들, FU3-ENG F4), 전송 복호 오류는 `WireError::message_in`, 값의 고장은 그 말, 카탈로그의 고장은 그 철자(`CatalogKind::as_str`, `src/packs/projection.rs`)다. `hbs_link`의 적합성 쪽은 `conformance.md` 2절의 「FU3-ENG」.
- **시험.** `src/packs/command/values.rs`의 `a_shared_fault_keeps_the_records_bytes_and_has_words_in_each_language`(같은 고장의 `detail`이 앞의 바이트, `words`는 두 언어), `src/packs/command_test.rs`의 `the_reasons_of_a_failed_vector_have_both_languages_and_no_debug_form`, `tests/pack_commands/external.rs`의 `explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance`(한국어: 실패 벡터의 까닭이 한국어이고 영어 글이 없음)와 `the_reason_of_a_failed_memory_vector_is_in_the_console_language`(영어를 고른 작업자).

- **수정 회차(`fix.md`, 주도 세션 판정 J75·J76).**
  - 엔진의 끝 코드: 내부 실패도 한 판단을 지난다(F2). `output_failed`·`protocol_fault`가 끊은 실행의 4(J76), 열린 벤치 연결의 경계와 유휴 벤치의 2(J75)는 22.5절이다.
  - 콘솔의 전송 글(F4): `hbs: Engine control: Unavailable (…)` 줄의 전송 사건 글은 `hbs_rpc`의 `said`가 짓는다(`hbs_rpc.md`의 「사람이 읽는 글」). 고장은 `Transport message: ` / `통신 원문: `(꾸러미 UXR-L1 뒤 `Engine raw text: ` / `엔진 원문: `) 뒤에 `Error::said`(작업 · 세부 · 경로 · 발췌), 끝 사유는 `Standard input closed` / `표준 입력이 닫힘` 들, 버린 바이트와 메시지는 `Discarded stderr bytes: <n>` / `버린 표준 오류 바이트: <n>`과 `Discarded messages / faults: <m> / <f>` / `버린 메시지 / 형식 위반: <m> / <f>`다. 앞에는 같은 사실을 `Input closed` / `입력 닫힘`, `생략된 메시지 / 오류`처럼 다른 낱말로 지었고 발췌를 보이지 않았다. 시험: `tests/bb_fn/`(묻지 않은 응답은 그 줄이 발췌로 남는다).
  - 심장박동(F3, L1): 실행이나 열린 벤치를 기다리는 시험은 앱처럼 0.5 s마다 심장박동을 제때 보낸다. 진행 사건이 이어져도, 답이나 상대의 바이트를 기다리는 동안에도 보낸다. 앞에는 사건 없는 0.5 s가 지나야 보냈거나 아예 보내지 않아, 부하로 실행이 3 s를 넘으면 엔진이 제어 상실로 끝냈다(주도 세션의 인수 gate: `fx_stop`의 디버그 정지 시험, 기록에 `heartbeat_expired`). 고친 곳: `tests/fx_stop`(실행과 답의 기다림), `fx_pause`, `fx_start`, `fx_ask2`, `fx_live`, `fx_simmon`의 `Engine`, `tests/control`(`lost_control`의 EOF 사례, `the_end_of_the_input_with_no_run_held_ends_the_engine_with_0`, `exercise_in`, 심장박동이 전혀 없던 `real_engine_and_simulator_match_the_control_and_record_references`, `start_refusals_carry_the_engines_words_in_both_languages`), `tests/gate/rehearsal.rs`의 `exercise`(사례의 위치까지), `tests/bench_run/interactive`의 상대 바이트 기다림(`Client::received`: `opening`, `protection`, `safety`의 둘, `debug_faults`의 `manual_overlap`), `hbs_engine_client`의 `tests/real`. 일부러 보내지 않는 것: 심장박동 만료를 보는 사례(`lost_control`의 heartbeat 사례, `interactive.rs`의 `idle_heartbeat_loss_drives_the_full_saved_plan_before_releasing_the_lock`, `debug_faults`의 `heartbeat`, `rehearsal`의 heartbeat 사례는 위치 뒤)와 입력을 닫은 뒤.
  - 끝 코드의 경합(F1): `callback_faults`의 `record`도 세션이 닫혔다는 관찰(`Client::until_closed`) 뒤 입력을 닫고 0이다.
  - 팩 적합성 시험의 기한(L2, 시험 쪽에서 고치지 못함): `tests/pack_commands`의 `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`는 부하에서 `templates/slcan_can`의 `normal open: bus state unconfirmed; absolute exchange deadline`(`outcome_unknown`)로 실패했다(주도 세션의 FU3-PLAN 인수 gate). 이 꾸러미의 수정 회차의 첫 핵심 gate에서도 같은 시험이 `templates/scpi_supply`의 `safe_explicit`에서 `main action sent; OPC confirmation failed: absolute exchange deadline`(`outcome_unknown`, 받은 바이트 `310a`)로 실패했다: 상대의 답은 왔으나 기한 뒤였다. 그 기한은 제품의 것이다: 적합성 실행기(`hbs_link`의 `conformance`)가 요청의 `deadline_ms`로 드라이버에 준다(`device.open`과 안전 호출은 `conformance/connection.rs`의 `LIMIT` 5 s, 호출은 `runner/calls.rs`의 4 s). 드라이버(`hbs_driver_std`의 `worker.rs`)는 그것을 그 교환 전체(열기면 터널 열기, 신원 질의, 정상 열기. 안전 호출이면 쓰기와 `*OPC?` 확인)의 절대 기한으로 쓴다. `hbs pack test`를 부르는 시험에는 그 기한을 늦출 길이 없다(새 설정이 되고, 상수를 바꾸는 것은 제품의 결정이다). 시험이 기다릴 사건도 그 기한 안의 드라이버 일이라, 시험 쪽에서 사건으로 정할 수 없다. 같은 꼴(제품 드라이버로 적합성을 돌리는 시험): `pack_commands`의 `bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`, `tests/fx_conf`의 `the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver`, `modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`, `the_failures_of_the_modbus_tcp_copies_read_in_english_when_english_is_selected`. 재생 상대를 드라이버로 쓰는 `hbs_link`의 적합성 시험(`tests/conformance_process`, 시험 이름 `conformance::runner::tests::…`)도 같은 `LIMIT`에 묶이나, 드라이버의 일이 대본 재생뿐이다. 뒤에 바뀜(꾸러미 FU3-CONF, 판정 J82): 기한은 그대로이고, 이 시험들은 같은 시험 실행 파일의 다른 감독된 시험이 돌지 않는 동안 돈다(아래 「꾸러미 FU3-CONF」).

## 꾸러미 FU3-CONF: 혼자 도는 적합성 시험 (판정 J78, J82)

- **문제.** `hbs pack test`를 부르는 시험은 판정을 제품의 기한이 정한다. 같은 시험 실행 파일(`tests/hbs_cli.rs`)의 다른 프로세스 시험이 기본 병렬로 함께 돌면, 그 부하로 드라이버의 교환이 기한을 넘겨 판정이 뒤집혔다. main `76d88d55`의 전체 gate 둘: `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`가 `templates/modbus_relay`의 `relay@1 base declared_base step 3`에서 `outcome_unknown`(`absolute exchange deadline; received_hex=`)으로 떨어졌다. 러너는 상대의 답(`received=01050000ff008c3a`)을 터널에 넣었으나 드라이버는 기한 전에 받은 바이트가 없었다(`received_hex=`가 비었다). 그때 다른 빌드나 gate는 없었고, 혼자 돌리면 통과했다(위 「꾸러미 FU3-ENG」의 L2).
- **고침.** 그 시험은 `support::supervised_alone`(`hbs_testkit::supervise_alone`, `hbs_testkit.md` 18절)으로 감독한다. 작업자는 이 시험 실행 파일의 다른 감독된 시험이 돌지 않는 동안 돈다. 제품의 기한과 상수, 시험 환경(시험 스레드 수, 환경 변수, 설정)은 바꾸지 않는다(판정 J78).
- **시험이 기다리는 사건.** 감독 쪽은 지금 도는 감독된 시험이 모두 끝나 차례를 돌려주기를 기다린 뒤 작업자를 띄운다. 그동안 오는 감독된 시험은 이 시험이 끝나기를 기다린다. 시계로 기다리지 않는다. 작업자 안의 기다림은 앞과 같다: `pack_test`의 반환, `run_bounded`로 띄운 `hbs.exe`의 끝.
- **그 기한 안에 드라이버가 할 일.** 적합성 실행기(`hbs_link`의 `conformance`)가 요청의 `deadline_ms`로 주는 절대 기한이다(`hbs_driver_std`의 `worker.rs`).
  - `device.open` 5 s(`conformance/connection.rs`의 `LIMIT`, `runner/opening.rs`): 터널 열기, 신원 질의, 정상 열기.
  - `device.safe` 5 s(같은 `LIMIT`, `runner/safety.rs`): 안전 쓰기와 그 확인(예: `*OPC?`의 답).
  - `device.invoke` 4 s(`runner/calls.rs`): 요청 바이트 쓰기와 상대의 답 읽기.
  - 코드 명령(`external.rs`의 둘): 명령의 띄우기, 교환, 끝이 각 5 s(`src/packs/command_test.rs`의 `LIMIT`).
- **혼자 도는 시험(여덟).** 뒤에 바뀜(꾸러미 GATE-SPLIT): 지금은 스물다섯이고 시험 이름이 모두 `ahead::`로 시작한다. 파일은 제자리에 있고(`bad_descriptors_…`만 `tests/pack_commands/ahead.rs`로 옮겼다) 모듈 `ahead`가 그 파일들을 묶는다: `ahead::shipped`, `ahead::external`, `ahead::rsp`(`tests/pack_commands/`), `ahead::fx_conf`(`tests/fx_conf/mod.rs`), `ahead::calc`(`tests/calc/product.rs`), `ahead::conformance`(`tests/bench_run/interactive/conformance.rs`). libtest가 이름의 차례로 시작하므로 이 사례들이 맨 앞에 와 다른 사례의 끝을 기다리지 않는다. 목록은 `hbs_testkit.md` 18절의 「쓰는 곳」이다.
  - `tests/pack_commands/mod.rs`: `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`, `bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`. 뒤에 바뀜(꾸러미 LOAD-7): 앞의 것은 팩마다 한 사례로 나뉘어 `tests/pack_commands/shipped.rs`의 아홉이다(아래 「꾸러미 LOAD-7」).
  - `tests/fx_conf/mod.rs`: `the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver`, `modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`, `the_failures_of_the_modbus_tcp_copies_read_in_english_when_english_is_selected`.
  - 같은 꼴로 더한 것, `tests/pack_commands/external.rs`: `explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance`, `the_reason_of_a_failed_memory_vector_is_in_the_console_language`(코드 명령의 적합성, 기한 5 s), `the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector`(재생 상대가 인터프리터 자리에 선 적합성 세션, `LIMIT` 5 s).
- **함께 고친 부하의 경합(기한이 아님).** `tests/bench_run/interactive/dll_fault.rs`의 `blocked_vendor_call_and_failed_reopen_leave_the_station_channel_unconfirmed`는 대역 DLL의 일지 줄(`read_memory 0x1000 0 1`)을 본 뒤 선택 파일을 `attach return -19`로 바꾼다. 대역은 일지를 먼저 쓰고 선택을 읽었으므로, 부하로 그 사이가 벌어지면 붙잡혀야 할 읽기가 바뀐 선택을 읽고 `Done`으로 끝나 기록에 `Unknown`이 없었다(이 꾸러미의 첫 핵심 gate). 이제 대역은 선택을 먼저 읽고 일지를 쓴다(`hbs_testkit.md` 16절의 「뒤에 바뀜」). 시험이 기다리는 사건(일지의 그 줄)은 그대로이고, 그 줄이 보이면 그 호출의 선택은 이미 정해졌다.
- **비용.** 이 시험들이 도는 동안 같은 실행 파일의 다른 감독된 시험은 기다린다. 실행 파일 전체가 그만큼 길어진다(꾸러미의 PC에서 한 번 128 s였던 것이 세 번 187~189 s).
- **남은 것.** 다른 시험 프로세스와 이 PC의 다른 일(다른 worktree의 gate, 빌드)은 막지 않는다. 그 부하가 크면 이 시험들도 기한으로 떨어질 수 있다. 같은 꼴이나 적합성이 아닌 것: 데모 팩의 응답 기한 200 ms에 기대는 `bench_run`의 시험(판정 J75의 3, 보류)은 그대로다. 뒤에 바뀜(꾸러미 LOAD-2): 그 `bench_run` 시험은 고쳤고, 적합성 시험에서 실제로 묶는 기한은 팩이 선언한 `reply_timeout`이었다(아래 「꾸러미 LOAD-2」).
- **근거.** 같은 실행 파일을 기본 병렬로 세 번 돌려 모두 통과했다(꾸러미 FU3-CONF 보고).

## 꾸러미 FU3-FIX-C: 독립 리뷰의 고침 (엔진의 끝 코드, 명령줄 시험)

- **엔진 내부의 실패가 끊은 실행(A-F6).** 22.5절의 「엔진 모드의 종료 코드」다. 내부 실패의 차례에 엔진이 쥔 실행은 그 끝을 읽지 않았으므로 엔진은 4로 끝난다. 앞에는 2였다.
- **끝 코드를 세션으로 보는 시험(C-F9).** 판단 `Ending`만 보던 시험에 더해, `serve`를 지나는 시험이 내부 실패의 4와 프로토콜 판 불일치의 2를 본다(22.5절의 시험 목록). `serve`의 `ending.failed`를 빼면 0, 차례의 표시를 빼면 2, `ending.mismatched`를 빼면 0이 되어 실패한다.
- **코드 명령 적합성의 글(A-F7, C-F10).**
  - 엔진이 콜백 인자를 거부한 글에 엔진의 글이 없으면 종류만 말한다: `callback arguments refused (<종류>)` / `콜백 인자를 거부했다(<종류>)`. 앞에는 없는 글을 빈 글로 채워 콜론 뒤가 비었다(정직성 6).
  - 결과 없이 끝난 호출의 줄은 `<명령> <digest> failed · command completion: <끝의 글>` / `… failed · 명령의 끝: <끝의 글>`이다. `<끝의 글>`은 `hbs_link`의 `CompletionError::words`(명령의 오류 답은 받은 줄 그대로)이고, 두 언어를 각자 언어로 짓는다(`src/packs/command_test.rs`의 `completion_failed`). 콘솔의 바이트는 앞과 같다.
  - 시험: `src/packs/command_test.rs`의 `a_refusal_of_callback_arguments_shows_its_text_only_when_it_has_one`, `tests/pack_commands/external.rs`의 두 언어 시험(`explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance`, `the_reason_of_a_failed_memory_vector_is_in_the_console_language`)이 명령이 실행 요청에 오류로 답한 벡터의 그 줄을 본다. 줄을 앞의 `Debug` 꼴(`command completion: Remote(Rejected, "…")`)로 되돌리면 실패한다.
- **감독 아래의 시험(C-F1, TS-11).** 실제 시뮬레이터를 띄워 답을 기다리는 두 시험이 감독된 작업자에서 돈다: `tests/stage_options`의 `image_override_hash_is_recorded_and_a_profile_pin_still_refuses_it`, 같은 꼴인 `tests/bench_run`의 `a_simulation_run_records_the_trusted_state_of_its_packs`. 답이 없으면 감독기의 한도 안에 이름과 함께 실패한다.
- **사건이 정하는 시험(C-F5, C-F7).**
  - `tests/control`의 `a_missing_heartbeat_safes_with_its_own_recorded_reason`는 시뮬레이터의 준비 줄까지 심장박동을 보내고, 그 뒤에 보내지 않는다. 앞에는 `run.start`부터 하나도 보내지 않아, 부하로 준비 줄 전에 3 s가 지나면 다른 위치에서 끊겼다.
  - `tests/control`의 `an_unread_control_pipe_cannot_block_the_run_safety_worker`의 입력: 첫 요청은 엔진이 모르는 메서드라 그 바이트를 그대로 답하고(파이프보다 커서 쓰는 쪽이 거기서 멈춘다), 그 뒤는 `engine.shutdown`이다. 엔진은 실행을 쥐는 동안 그것을 몸을 읽지 않고 `busy`로 거부한다: 작은 답이 멈춘 쓰기 뒤에 쌓여 보내기 큐가 찬다(`output_failed`). 요청마다 심장박동이 따른다.
  - 앞에는 모든 요청이 그 바이트를 그대로 답받았다. 엔진이 읽는 쪽보다 느려, 요청마다 사건 하나(심장박동)를 더하면 받기 큐(사건 16개, `hbs_rpc::EVENT_CAPACITY`)가 먼저 넘쳤다(`protocol_fault`. 이 꾸러미에서 관찰: 요청마다 하나면 1회 중 1회, 넷마다 하나면 4회 중 1회). 이제 답이 엔진에 싸고 요청은 읽는 쪽에 크므로 엔진이 받기 큐를 따라간다(6회와 동시 4회 모두 통과).
- **기다림의 이름(C-F8).** `tests/bench_run/interactive.rs`의 `Client::journal_line`은 기다리는 줄의 이름을 받고, `JOURNAL_WAIT`(소유자 프로세스의 한도 `support::PROGRAM.case`, 60 s) 안에 그 줄이 오지 않으면 일지 경로와 그 이름으로 실패한다. 앞에는 한도가 사례의 감독 한도(120 s)와 같고 더 늦게 재기 시작해, 감독기가 이름 없이 먼저 끝냈다.
- 제품의 기한과 상수는 바꾸지 않았다(판정 J78).
- 뒤에 바뀜(꾸러미 LOAD): 읽지 않는 제어 파이프 시험은 입력을 한 번에 쓰지 않는다. 아래 「꾸러미 LOAD」.

## 꾸러미 LOAD: 부하에서 흔들리던 시험 셋 (판정 J103의 N3)

셋 모두 원인은 시험이 시간에 기댄 것이었다. 제품(엔진, 제어 통로)과 감독기의 기한은 원인이 아니다. 엔진 끝 코드 표(J73·J75·J76), 계약, 제품의 기한과 상수는 바꾸지 않았다. 감독기(`hbs_testkit`의 `supervisor.rs`)의 panic은 작업자가 실패했다는 보고이고, 실패의 자리는 작업자의 panic이다.

- **`tests/control`의 `an_unread_control_pipe_cannot_block_the_run_safety_worker`(속도 가정).**
  - 관찰: 부하에서 `output_failed`가 아니라 `protocol_fault`로 끝났다. 엔진의 stderr: `receive events · event capacity exceeded or receiver dropped; transport stopped · {"jsonrpc":"2.0","method":"engine.heartbeat","params":{}}`. 입력 전부(요청 34개와 심장박동 32개)를 한 번에 써서, 엔진의 주 스레드가 stdin을 읽는 스레드를 따라가야만 받기 큐(16)가 넘치지 않았다. 받기 큐가 넘치면 연결이 끝나는 것은 계약 10대로다.
  - 고침: `hbs_testkit::start_unread_stdout`(`hbs_testkit.md` 14절)으로 stdout을 읽지 않은 채 입력을 묶음으로 쓴다. 묶음 끝에 엔진이 모르는 알림(`EXAMPLE_PROBE`, 손으로 쓴 줄 `tests/control/probe.notification`)을 두고, 엔진이 그것을 stderr에 말한 뒤에(사건) 다음 묶음을 쓴다. 그래서 받기 큐에는 한 묶음(많아야 14개)만 있다.
    - 첫 묶음: `engine.initialize`, 시작, 모르는 메서드의 200 kB 요청(쓰는 쪽이 그 답에서 멈춘다), 심장박동, 알림.
    - 다음 묶음마다: `engine.shutdown` 열둘(`busy`), 심장박동, 알림. 둘째 묶음이 보내기 큐(16)를 채운다(`output_failed`).
    - 엔진은 그 뒤 제어를 읽지 않으므로 그 묶음의 알림은 말해지지 않고, stderr는 프로세스와 함께 끝난다. 셋째 묶음까지 받으면 출력이 실패하지 않은 것이라 시험이 실패한다.
    - 보던 성질(기록의 `ControlLost(output_failed)`, 마지막 `Tail`, 끝 코드 2)은 그대로다.
  - 남은 실시간 경계는 제품의 것이다: 심장박동 기한 3 s(묶음마다 하나를 보낸다), 시뮬레이터 답 기한 10 s(`HostLimits::PRODUCT.sim_reply`: 붙잡힌 교환이 그 안에 출력 실패를 만나야 한다). 묶음은 셋이다.
- **`tests/bench_run/interactive/opening.rs`의 `a_competing_connect_preserves_the_first_owners_lock_and_device`(시간 가정).**
  - 관찰: 부하에서 둘째 엔진의 연결이 잠금으로 거부되지 않고 `open tcp: AddressUnavailable`(10061)로 실패했다. 시험이 둘째 엔진을 띄우고 그 답을 기다리는 동안 첫째에 심장박동을 보내지 않았다. 열린 벤치를 쥔 첫째는 3 s 뒤 제어를 잃고 벤치를 안전화해 잠금을 놓았다. 그러면 둘째는 장비를 열려 했고, 루프백 상대는 연결을 하나만 받는다. 첫째의 stdout이 닫기 전에 끝나는 실패도 같은 뿌리다.
  - 고침: `Client::read_beside`(와 `open_beside`, `call_beside`, `ok_beside`, `refused_beside`)는 둘째를 기다리는 동안 첫째에도 제때 심장박동을 보낸다(앱이 쥔 엔진마다 보내듯). 둘째의 끝(`finish`)은 첫째가 벤치를 닫은 뒤로 옮겼다: 그때부터 첫째는 쥔 것이 없다. 남은 실시간 경계는 제품의 심장박동 기한 3 s뿐이다. 뒤에 바뀜(꾸러미 LOAD-5): 데모 팩의 200 ms도 첫째의 연결을 끝냈다. 이제 `patient_driver`를 쓴다.
- **`tests/bench_run/interactive/debug_faults.rs`의 `pending_manual_read_refuses_four_resume_operations_without_closing_the_debug_session`(시간 가정).**
  - 원인: 상대가 수동 읽기(`SPEED?`)의 답을 붙잡은 채 시험이 재개 조작 넷의 거부를 하나씩 받았다. 드라이버의 교환 기한은 `min(호출 기한, 지금 + reply_timeout)`이고 데모 팩의 `reply_timeout`은 200 ms다. 부하로 넷의 왕복이 200 ms를 넘으면 수동 읽기가 기한으로 끝나 `Done`이 아니었다(그 사례의 `manual.outcome` 단언).
  - 고침: 이 사례는 `Case::patient_driver`(응답 기한 30 s, 꾸러미 FU3-ENG E2)를 쓰고, 그 팩의 레지스트리 다이제스트를 손으로 다시 지었다(`interactive/safety.rs`의 `PATIENT_REGISTRY`. `sha256sum`과 PowerShell의 .NET SHA-256 둘로 계산했고, 같은 방법이 앞의 `REGISTRY`를 다시 낸다). 남은 실시간 경계는 호출 기한 5 s(제품 상수 `CALL_DEADLINE_MS`)다: 넷의 왕복이 그 안이어야 한다. 넷을 한꺼번에 보낼 수는 없다. 엔진은 디버그 조작을 하나씩 받고, 앞의 것이 답받기 전의 것은 `busy`(`debug_control_pending`)로 거부한다.
- 뒤에 바뀜(꾸러미 LOAD-2): 같은 원인으로 남았던 시험은 아래 「꾸러미 LOAD-2」.

## 꾸러미 LOAD-2: 데모 팩 200 ms 계열의 시험 (판정 J75의 3, J119)

원인은 둘이었다. 둘 다 시험의 시간 가정이고, 감독기는 원인이 아니다. 제품의 기한과 상수, 계약, 엔진 끝 코드 표(J73·J75·J76)는 바꾸지 않았다. 셋째 무리(적합성)는 시험 쪽에서 고칠 수 없어 그대로 두었다. 원인을 가른 일시 계측(상대나 재시작을 늦추는 것)은 커밋하지 않았다.

- **응답 기한 200 ms.** 드라이버의 교환 기한은 `min(호출 기한, 지금 + reply_timeout)`이고 데모 팩의 `reply_timeout`은 200 ms다. 부하로 드라이버나 상대의 차례가 그만큼 늦으면 상대의 답이 오기 전에 교환이 끝났다.
  - `tests/bench_run/interactive/manual.rs`의 `direct_manual_scope_pins_the_approved_endpoint_limits_and_preserves_project_inputs`: 연결의 신원 질의가 끝나 `link_failed`, 또는 수동 읽기가 `unknown`.
  - `tests/bench_run/interactive/safety.rs`의 `explicit_safety_during_end_readback_revokes_once`, `explicit_safety_while_idle_revokes_once`(같은 함수의 `explicit_safety_during_run_revokes_once`도): 확인 읽기(`STATE?`)가 끝나 `SafeUnconfirmed`. 끝 되읽기 사례는 상대가 그 답을 붙잡은 채 시험의 요청과 거부가 오가므로 200 ms가 특히 빠듯했다.
  - `tests/bench_run/interactive/streams.rs`의 `uncredited_monitor_batches_leave_a_gap_while_the_bench_finishes_and_accepts_control`: 읽기 32 가운데 일부만 값을 얻었다(지시서의 관찰: 30, 19).
  - `tests/bench_run/mod.rs`의 `required_target_is_checked_before_open_and_saved_substitution_is_replayed`: 복구의 확인이 끝나 `Unconfirmed`.
  - 근거: 상대가 둘째 교환부터 답마다 300 ms 늦게 쓰게 한 계측에서 옛 시험은 모두 그 꼴로 떨어졌다(`Unknown`, `SafeUnconfirmed`, 32 중 0, `통전 가능성 남음`). 새 시험은 같은 계측에서 모두 통과했다.
  - 고침: `Case::patient_driver`(30 s). 시작이 있는 시험은 그 팩의 `PATIENT_REGISTRY`로 시작한다(`run_request_with`). `required_target_…`는 스스로 고쳐 쓰는 기술 파일에 같은 바꿈을 더한다(`bench_run/mod.rs`의 `patient`, `patient_driver`도 그것을 쓴다). 200 ms 자체를 보던 시험은 없었다. 남은 실시간 경계는 호출 기한 5 s(`CALL_DEADLINE_MS`)다.
- **안전 전용 재시작의 기한.** `tests/bench_run/interactive.rs`의 `a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown`과 `tests/bench_run/interactive/safety.rs`의 `heartbeat_loss_after_an_unconfirmed_energized_run_preserves_the_surviving_channel`.
  - 원인: 확인 읽기가 RUNNING이면 사다리는 어댑터를 끝내고 안전 전용 재시작을 한다. 재시작은 사다리의 기한(`request_ms`, 5 s) 안에 끝나야 한다. 루프백 상대는 연결을 하나만 받아 재시작의 연결을 거절했다. 닫힌 루프백 포트로의 연결은 Windows에서 SYN 재시도 뒤 약 2 s에 거절된다(부하 없이 잰 재시작: 2.13 s). 부하로 재시작 프로세스의 시작이 남은 약 3 s를 넘으면 채널은 기한으로 알 수 없음이 되고, 그 원인은 `restart_failed`가 아니라 읽기의 `safe_unconfirmed`였다(첫 시험의 실패).
  - 늦은 결과: 기한 뒤에 온 재시작의 결과는 엔진이 받을 데가 없어 벤치 세션이 `hbs: internal error: engine refused host input: no safe-only restart is pending`로 끝났다(`bench.changed`의 `closed`, `detail` `invalid_request`). 그 뒤 엔진은 쥔 것이 없어 심장박동을 재지 않았고, 심장박동을 끊고 끝을 기다리던 둘째 시험은 소유자 프로세스의 한도(60 s)에서 떨어졌다. 재시작을 6 s 늦추는 계측으로 두 꼴을 결정적으로 재현했다. 이 제품 동작은 고치지 않았다(「남은 것」).
  - 고침: 루프백 상대의 선택 `close_later_connections()`(`hbs_testkit.md` 12.4절)로 재시작의 연결을 받자마자 닫는다. 재시작은 흐름의 끝을 보고 바로 `restart_failed`로 끝난다(부하 없이 0.13 s). 두 시험은 `patient_driver`도 쓴다(RUNNING을 읽는 것이 사례의 뜻이다). 둘 다 재시작이 상대에 한 번 닿았음(`later_connections() == 1`)을 보고, 둘째 시험은 채널의 원인이 `restart_failed`임도 본다: 재시작이 기한으로 끝나면 60 s를 기다리지 않고 그 자리에서 떨어진다.
  - 근거: 재시작을 3.5 s 늦춘 계측에서 옛 첫 시험은 `safe_unconfirmed`로 떨어지고 새 두 시험은 통과했다.
  - 남은 실시간 경계: 사다리의 재시작 기한 5 s(제품 상수).
  - 뒤에 바뀜(꾸러미 LOAD-5): 첫 시험은 재시작이 프로세스를 띄우지 못하게 해 그 경계를 없앴다(아래 「꾸러미 LOAD-5」).
- **적합성: `tests/pack_commands`의 `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`(그대로 둠. 뒤에 바뀜: 꾸러미 LOAD-7이 팩마다 한 사례로 나눴다, `tests/pack_commands/shipped.rs`의 아홉, 아래 「꾸러미 LOAD-7」).**
  - 원인: 드라이버의 교환 기한은 적합성 세션의 기한(호출 4 s, 열기와 안전 5 s)과 팩이 선언한 `reply_timeout`(템플릿 200 ms·250 ms, 데모 200 ms) 가운데 이른 것이다. 실제로 묶는 것은 뒤의 것이다. 답은 시험 프로세스 안의 세션이 터널로 넣는다. 부하로 그 왕복이 선언한 창을 넘으면 `outcome_unknown`(`absolute exchange deadline; received_hex=`)이다. 세션이 답을 300 ms 늦게 넣는 계측으로 FU3-ENG의 꼴(`received=`에는 상대의 답, `received_hex=`는 빔)을 그대로 재현했다.
  - 시험 쪽에서 고칠 수 없는 까닭: 복사본의 `reply_timeout`을 30 s로 올리면 같은 계측에서 `declared_base`는 통과하나 `safety_eof`의 `safe_eof_idle`이 `EOF 뒤 종료의 기한이 지났다`로 떨어졌다. EOF 뒤에는 터널이 닫혀 확인(`*OPC?`)의 답이 오지 않고, 드라이버는 그 창으로 포기해야 어댑터의 EOF 기한(5 s) 안에 끝난다. 곧 그 창은 적합성이 판정하는 것의 일부이고, 올리면 판정하는 것이 바뀐다. 시험이 기다릴 사건도 그 창 안의 드라이버 일뿐이다.
  - 뒤에 바뀜(꾸러미 LOAD-7): 기한과 창은 그대로이고, 이 시험은 팩마다 한 사례로 나뉘었다. 아홉 팩을 한 사례 한도(120 s) 안에 잇달아 돌리던 것이 부하에서 그 한도에 걸렸다(아래 「꾸러미 LOAD-7」).
- **남은 것.**
  - 늦은 재시작 결과: 사다리가 재시작을 기한으로 포기한 뒤 온 결과가 엔진의 내부 오류가 되어 벤치 세션을 끝낸다. 재시작이 그 기한을 넘기면(실장비의 느린 열기도) 같은 길이다(코드 읽기. 실장비로는 보지 않았다). 그 결과(실패, 그리고 늦게 열린 어댑터)를 어떻게 다룰지는 계약(`hbs_engine.md`의 사다리 표)에 없다. 뒤에 바뀜: 꾸러미 ENG-LATE가 고쳤다(아래 「꾸러미 ENG-LATE」).
  - 위의 적합성 시험과 같은 꼴: `bad_descriptors_and_wrong_twins_…`, `tests/fx_conf`의 셋.
  - 같은 재시작 꼴이나 목록에 없던 것: `tests/bench_run/mod.rs`의 `scratch_permit_runs_real_guard_and_reports_unconfirmed_readback`(콘솔 벤치 실행, 데모 팩 200 ms, 거절되는 재시작). 그 사례의 허가와 적합성 기록은 원래 팩의 다이제스트에 묶여 있어 그대로 두었다. 뒤에 바뀜(꾸러미 LOAD-6): 적합성 기록이 저장소가 허락한 데모 팩을 따르게 되어 그 사례도 `patient_driver`를 쓴다. 재시작은 그대로다(아래 「꾸러미 LOAD-6」).
  - 사다리의 재시작 기한 5 s 자체: `tests/bench_run/interactive/exchange_faults.rs`의 셋(`idle_safe_…`, `idle_confirmation_…`, `running_read_…`)은 재생 상대를 드라이버로 다시 띄우는 재시작이 부하 없이 0.13 s에 `restart_failed`로 끝난다. 이 꾸러미의 한 핵심 gate(이 PC의 다른 빌드와 시험이 함께 돈 때)에서 셋이 함께 그 기한을 넘겨 원인이 `safe_unconfirmed`였다. 시험 쪽에서 줄일 몫이 없는 제품 상수의 경계다.

## 꾸러미 ENG-LATE: 늦은 안전 전용 재시작 결과 (판정 J128)

꾸러미 LOAD-2의 「남은 것」의 첫째다. 사다리가 `restart_safe_only` 걸음의 기한(`request_ms`, 5 s)으로 그 접속점의 채널을 `unknown`으로 닫은 뒤에 재시작의 결과가 오면, 엔진은 그것을 받을 데가 없어 거부했고(`no safe-only restart is pending`) 벤치 세션은 내부 오류로 끝났다(`closed`, `detail` `invalid_request`). 실장비의 느린 열기와 부하에 느린 재시작 프로세스의 시작도 같은 길이다. 사다리의 `end_adapter` 걸음의 늦은 답(링크의 종료 한도 5 s와 사다리의 기한 5 s가 겹친다)도 같은 꼴이었다.

- **엔진(계약).** `hbs_engine.md` 17.9.1절: 늦음은 답의 시각으로 정하고, 그 접속점은 빚진 답 하나를 기다리고, 실행은 그 뒤에 끝난다. 늦은 결과는 `connection` 줄 하나(`restarted_late`, `restart_failed_late`, `ended_late`, `end_failed_late`, 기록 판 5)이고 끝 상태와 무장을 바꾸지 않는다. 늦게 열린 어댑터는 아무것도 받지 않고 곧 닫힌다(`EndAdapter`).
- **벤치 호스트(`src/bench/drive.rs`).** 바꾼 것이 없다. 실행이 빚진 답을 기다리므로 고리는 끝(`Finished`)까지 링크의 사건을 엔진에 넘기고, 늦은 결과도 실행 중의 입력으로 간다. 그래서 늦은 결과의 줄은 그 실행의 기록(`run.jsonl`)에 든다. 대화형 벤치는 그동안 `안전화 중`이고, 실행이 끝난 뒤 벤치로 돌아간다(지금처럼 `안전 미확인`이면 열린 채로). 콘솔 벤치 실행(`hbs run --bench`)도 그 답까지 기다린 뒤 끝나고 잠금을 푼다. 늦게 열린 어댑터의 `EndAdapter`는 다른 안전 효과와 같은 길로 링크에 간다.
- **화면(`src/bench/observation.rs`).** 늦은 줄은 다른 `connection` 줄처럼 장비 행에 옮긴다.
  - 장비 상태는 `상태 알 수 없음`(`DevicePhase::Unknown`)이다.
  - 장비와 접속점의 근거는 출처 `기록`(`host_record`)이다.
  - 접속점 근거의 `observed`는 그 접속점의 늦은 결과의 철자를 차례대로 든 목록이다(수정 회차 1, 판정 J150의 F2). 늦은 닫기가 늦은 재시작을 지우지 않는다. 그 `detail`은 이 줄의 원인(`<kind>: <text>`, 원인이 있을 때)이다.
  - 벤치 관찰의 `detail`은 그 목록을 `+`로 이은 것이다(예: `restarted_late+ended_late`, 상수 `observation::LATE_JOIN`). 앱은 그것을 `ux.md` 3절의 고정 문구로 보인다: 늦은 결과마다 그 낱말을 차례대로 ` · `로 잇고 끝에 늘 `상태 알 수 없음`을 붙인다(`hbs_engine_client`의 `bench_reason_in`, `hbs_schema::StatusWord`의 `LateRestartNotUsed`, `LateRestartFailed`, `LateAdapterEnd`, `LateAdapterEndUnconfirmed`). 예: `늦은 재시작(쓰지 않음) · 늦은 어댑터 종료 · 상태 알 수 없음`. 그래서 늦은 결과는 안전 도달로 읽히지 않는다. 늦은 결과가 아닌 부분이 섞이면 전체가 `이 버전이 모르는 값`이다.
  - 제때의 `connection` 줄은 지금처럼 그 줄의 `detail`의 종류이고, 접속점 근거의 목록을 지운다.
  - 끝난 접속점의 뒤 회차의 채널 까닭 `adapter_ended`는 `어댑터 없음(사다리가 끝냄)`이다(`StatusWord::NoAdapterEndedByLadder`).
- **다음 실행(수정 회차 1).** 늦게 닫혔거나 늦게 실패한 접속점은 엔진이 끝난 접속점으로 다룬다(`hbs_engine.md` 17.9.1절의 「끝난 접속점」). 벤치 세션이 이어지는 동안 그 장비에는 아무것도 가지 않는다.
  - 무장 요청은 `안전 계획이 저장되지 않음`으로 거부된다(관찰의 `Disarmed`, `detail` `safe_plan_unstored`).
  - 수동 요청은 엔진이 거부하고 고리는 그 요청에 거부로 답한다.
  - "안전 상태로"와 닫기는 그 채널을 곧바로 `unknown`(원인 `adapter_ended`)으로 닫고 벤치는 `안전 미확인`으로 열린 채다.
  - 전에는 그 요청이 끝난 끝점에 가서 링크가 거부했다: 늦게 닫힌 끝점은 연결 상실을 이름 붙인 거부를 냈고, 고리는 오지 않을 `Lost`를 기다렸다(`awaiting_loss`). 그 뒤 사다리의 `EndAdapter`가 링크 오류로 세션을 끝냈다. 링크는 이제 끝난 끝점의 거부에 연결 상실을 이름 붙이지 않는다(`hbs_link.md`).
- **호스트의 끝(`hbs_link`).** `EndpointHost::finish`는 진행 중인 재시작을 그 한도 안에서 기다리고, 그 시도가 연 어댑터를 끝낸다(`hbs_link.md`의 「꾸러미 ENG-LATE」). 그래서 고리가 오류로 끝난 길에서도 재시작이 연 어댑터가 잠금보다 오래 살지 않는다.
- **시험.** `tests/bench_run/interactive/safety.rs`의 `a_late_restart_failure_is_recorded_shown_and_the_bench_stays_open`(실제 `hbs.exe` 엔진 모드, 참을성 있는 데모 드라이버, 루프백 상대). 상대는 다시 연결을 받아 답하지 않고 쥔다(`hold_later_connections`, `hbs_testkit.md` 12.4절). 재시작한 드라이버는 열기의 기한(호출 기한 5 s)을 그 열기를 받은 때부터 재므로, 재시작을 요청한 때부터 같은 5 s를 재는 사다리의 기한보다 반드시 늦게 실패한다. 엔진은 늦음을 시각으로 정하므로 결과는 호스트가 그 답과 기한의 `Wake`를 어느 차례로 주든 늦은 결과다: sleep도 상대의 풀어 줌도 없이 결정적이다. 본다: 세션이 닫히지 않음, `finished`의 실행, 다시 연결 하나, 벤치 관찰의 `detail` `restart_failed_late`, 장비 상태 `상태 알 수 없음`과 접속점 근거(출처 `기록`, 늦은 결과의 목록 `[restart_failed_late]`, 원인 `restart_failed…`), 채널 `알 수 없음`, 기록에서 `unknown` 끝 상태 뒤의 `restart_failed_late`(원인 `restart_failed`)와 제때의 `restart_failed` 없음과 꼬리. 수정 회차 1이 더한 다음 실행: 무장 요청이 `safe_plan_unstored`로 거부되고 장비에 아무것도 가지 않음(다시 연결도 없음), "안전 상태로"가 곧바로 채널 `unknown`(까닭 `adapter_ended`)으로 답하고 세션이 열린 채임. 그 뒤 제어의 끝으로 끝나는 세션(종료 코드 2, stderr에 내부 오류 없음), 잠금 풀림, 상대의 일지(첫 연결의 바이트 그대로). 잡는 변이: 늦은 결과가 세션을 끝냄(옛 동작), 기록이나 화면이 그것을 보이지 않음, 사다리의 `restart_failed`로 적음, 다음 실행이 끝난 끝점에 보냄(오지 않을 `Lost`를 기다리거나 링크 오류로 끝남).
- **확인하지 못한 것.** 늦은 *성공*은 이 프로세스 시험으로 만들 수 없다: 제품 드라이버의 열기 기한이 사다리의 재시작 기한과 같아서, 열기가 사다리의 기한 뒤에 성공하는 창은 재시작 프로세스의 띄우기와 초기화의 시간뿐이다. 그 길은 엔진 시험(`hbs_engine.md` 17.9.1절의 `a_late_opened_adapter_gets_nothing_and_is_ended_unused`, `a_connection_whose_adapter_the_ladder_ended_gets_nothing_more`)과 링크 시험(`an_adapter_a_restart_opened_ends_on_end_adapter_unused`)이 나누어 본다. 화면의 대응은 `src/bench/observation.rs`의 단위 시험 `each_late_result_keeps_the_device_unknown_and_the_connections_late_history`가 본다. 실장비의 느린 열기는 보지 않았다.

## 꾸러미 LOAD-4N: 흔들리던 단위 시험 둘 (판정 J148)

원인은 서로 다르다. 첫째는 시험이 프로세스의 공유 상태를 두 번 읽은 것이고, 둘째는 제품이다: 내부 실패로 끝나는 엔진이 출력이 받아 둔 답을 쓰기 전에 끝날 수 있었다. 엔진 끝 코드 표(J73·J75·J76), 제품의 기한과 상수는 바꾸지 않았다.

- **`src/bench/layers/tests.rs`의 `a_bench_is_read_as_its_two_layers_and_layered`(공유 상태).**
  - 관찰: 전체 단위 시험 실행에서 `left: "hbs: bench local layer: none\n"`, `right: "hbs: 벤치 로컬 층: 없음\n"`.
  - 원인: 콘솔 언어는 프로세스에 한 번 정하는 선택이다(`hbs_link::text`의 `OnceLock`. 정하기 전에는 영어). 시험은 그 선택을 두 번 읽었다: 벤치 읽기가 첫 줄을 쓸 때와 시험이 기대할 바이트를 지을 때(`presentation::language()`). 같은 실행 파일의 다른 시험이 그 사이에 한국어를 고르면 둘이 달랐다. 이 실행 파일에서 언어를 고르는 시험은 모두 한국어를 고른다(`korean_transcript`).
  - 고침: 시험이 먼저 한국어를 고르고, 두 첫 줄을 손으로 쓴 바이트(`hbs: 벤치 로컬 층: <경로>`, `hbs: 벤치 로컬 층: 없음`)와 견준다. 두 언어의 바이트는 `the_first_line_names_the_local_layer_or_none_in_both_languages`가 그대로 본다. 제품은 그대로다.
- **`src/engine_control/serve_tests.rs`의 `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`(제품).**
  - 관찰: 부하에서 stdout의 답이 0개였다(기대는 악수의 답 하나).
  - 원인: 내부 실패로 세션이 끝나면 `serving`이 서버를 놓고, `serve`는 실패를 말한 뒤 곧 끝 코드를 돌려주었다. 서버를 놓으면 쓰기 스레드가 받아 둔 답을 쓴 뒤 출력을 닫는다(`hbs_rpc.md`의 받는 쪽 연결). 엔진은 그 쓰기를 기다리지 않았다. 그래서 쓰기 스레드가 늦으면 프로세스가 먼저 끝나 받아 둔 답이 쓰이지 않았다. 실제 `hbs.exe engine`도 같다: `main`이 돌아오면 프로세스가 끝난다. 다른 끝(`engine.shutdown`, 판 불일치, 제어 상실)은 마지막 답의 영수증을 기다린다(BB3 FN-F2).
  - 고침(제품): `serve`는 실패를 말한 뒤 출력이 마지막으로 받아 둔 프레임의 영수증을 `FINAL_WRITE_LIMIT`(5 s) 안에 기다린다(`SessionEnd::last_written`. 제어 상실의 끝과 같은 함수다). 쓰지 못하면 그 까닭을 한 번 말하고 `output_failed`로 센다. 끝 코드는 내부 실패의 것 그대로다(실행을 쥔 차례면 4). 이미 말한 출력 실패는 다시 말하지 않는다. 기한의 줄은 `hbs: Engine control: Unavailable (control output did not finish before its deadline)` / `hbs: 엔진 제어: 쓸 수 없음(control output did not finish before its deadline)`이다(`finish_output`에 앞서 있던 글이고, 세부는 영어뿐이다).
  - 시험: 엔진 프로세스(`failing_engine`)는 처음부터 stdout을 쥔다. 출력의 쓰기 스레드는 프레임마다 std의 stdout 잠금 아래에서 쓴다(`hbs_rpc`의 served output). 그래서 실패할 때 악수의 답은 늘 아직 쓰이지 않았다. 세션이 돌아오면 다시 쥐므로, 그때까지 쓰지 않은 것은 쓰이지 않는다.
    - `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`: 실패의 줄이 나오면 stdout을 놓는다. 답은 하나(`rpc:1`)이고 stderr는 그 줄 하나이며 끝 코드는 4다.
    - `an_answer_the_output_cannot_write_after_an_internal_failure_is_said`(새 시험): 끝까지 쥔다. stderr는 실패의 줄 뒤에 기한의 줄 한 번이고, 끝 코드는 4이며 답은 없다. 5 s를 기다린다. 기다림을 뺀 `serve`(고치기 전)에서는 둘째 줄이 없어 20번 모두 떨어졌다.
- **근거.** 아래 수는 트리 전체를 Idle 우선순위로 띄우고 burner 8개, 한 번 10분 이하로 돌린 것이다(판정 J122).
  - 옛 코드: `hbs_cli` 단위 시험 전체 57번 중 9번 떨어졌다. 그 가운데 첫째 시험이 1번, 둘째 시험이 3번이다.
  - 새 코드의 수는 꾸러미 보고에 있다.
- **남은 것.** 같은 부하에서 다른 단위 시험도 떨어졌다. 이 꾸러미는 고치지 않았다.
  - `peer::tests::what_a_simulator_writes_besides_its_replies_is_on_the_error_stream`: 3번. 버린 stderr와 메시지의 수가 기대와 달랐다.
  - `bench::rehearsal`의 셋(`tests/gate/rehearsal.rs`): 2번.
  - 뒤에 바뀜: 둘 다 꾸러미 LOAD-5가 고쳤다(아래 「꾸러미 LOAD-5」).

## 꾸러미 LOAD-5: 부하에서 흔들리던 `hbs_cli` 시험 (판정 J165)

원인은 모두 시험의 실시간 가정이었다. 제품의 동작, 기한과 상수(호출 기한 5 s, 사다리의 재시작 기한 5 s, 심장박동 3 s, `HostLimits::PRODUCT`), 계약 표면, 엔진 끝 코드 표는 바꾸지 않았다. 제품 코드의 바뀜은 시험이 링크를 받는 자리 하나다(`session::run_paced`, 아래. 뒤에 바뀜: 꾸러미 LOAD-6이 `Host::pace`로 넓히고 `run_paced`를 지웠다, 아래 「꾸러미 LOAD-6」). 감독기의 panic(`supervisor.rs:370`)은 작업자가 실패했다는 보고이고, 실패의 자리는 작업자의 panic이다.

- **`peer::tests::what_a_simulator_writes_besides_its_replies_is_on_the_error_stream`(읽는 스레드의 차례).**
  - 관찰: `said.messages > 0`이 떨어졌다. 말한 줄은 `stderr 491520바이트를 버렸다`와 `메시지 128개와 형식 위반 130개를 버렸다` 둘뿐이었다. stderr의 8칸(4096바이트씩)이 받기 큐를 먼저 채워 메시지가 하나도 들지 못했다.
  - 원인: 상대는 입력의 끝에서 stdout(메시지와 메시지 아닌 줄)을 쓴 뒤 stderr를 썼다. 두 파이프는 링크의 다른 스레드가 읽는다. 상대의 stdout 쓰기가 돌아와도 stdout을 읽는 스레드가 그 줄을 큐에 넣었다는 뜻은 아니다. 부하로 그 스레드가 늦으면 stderr를 읽는 스레드가 큐를 먼저 채운다. 손실을 받는 칸은 종류와 상관없이 같다(`hbs_rpc` 큐의 `LOSSY_HEADROOM`과 예약).
  - 고침(시험과 그 상대): 모드 `burst`의 상대는 시작하자마자 stdout 몫을 쓰고, 입력을 끝까지 읽은 뒤(답하지 않는다) stderr 몫을 쓴다. 시험은 `Link::poll_idle`로 사건을 받아 첫 메시지를 말할 때까지만 기다리고, 그 뒤 `finish`로 입력을 닫는다. 그래서 stderr의 첫 바이트보다 메시지 하나가 먼저 큐에 든다: 사건으로 정한 차례다. 그 앞의 libtest 줄(메시지 아님)도 먼저 말해진다. 보던 합(말함, 줄의 한도 밖으로 셈, 버림으로 셈)과 버린 것의 수는 그대로 본다.
- **`bench::rehearsal`의 셋(`tests/gate/rehearsal.rs`, 실제는 둘: `a_stalled_peer_…`, `a_lost_heartbeat_…`).**
  - 관찰: `ended before test position`. 기록은 `right`의 `safe_plan`이 `unknown`(`deadline`, `safe plan storage result did not arrive`)이었고 실행은 `Holding` 전에 끝났다.
  - 원인: 연습 세션의 기한(요청과 계획 저장 1000 ms, 호출 1000 ms)은 엔진이 시작하자마자 걸린다. 두 상대(`hbs-peer.exe`의 새 복사본)는 `practice`가 막 띄웠다. 부하로 상대 프로세스의 시작이 늦으면 첫 답(계획 저장)이 1000 ms를 넘었다.
  - 고침: 재생 상대의 새 머리 지시 `! ready`(`hbs_testkit.md` 12.2절, 12.3절). 시험은 G5의 대본(`fixtures/s3/gate/relay_*.script`) 형식 줄 뒤에 그 지시를 넣어 쓰고, 연습 세션을 시작하기 전에 두 상대의 일지에서 `# ready`를 기다린다(`wait_for_journal_line`, 사건). 일지 대조는 `#` 줄을 빼므로 그대로다. 대본의 기한 값과 연습의 기한(1000 ms)은 그대로다: 왼쪽의 멈춤이 그 기한을 보는 사례다.
  - 둘째 원인(고친 뒤의 부하에서 드러남): 멈춘 왼쪽 접속점의 끝(사다리의 `end_adapter`, 기한 1000 ms)이 부하로 늦으면 엔진은 그것을 늦은 결과(`ended_late`, 기록 판 5, 꾸러미 ENG-LATE)로 적고 끝 상태는 같다. 시험의 기록 머리가 판 1이라 접기가 그 줄을 거부했다(`Fold { error: Misplaced { n: 19 } }`). 머리는 이제 엔진이 쓰는 판(`hbs_record::RECORD_VERSION`)이다. 시험이 보는 것(왼쪽 알 수 없음, 오른쪽 확인됨, 남은 의도, 끝 코드, 일지)은 두 길에서 같다.
  - 남은 실시간 경계: 시작을 마친 상대가 요청 하나에 1000 ms 안에 답하는 것.
- **판정 J165의 넷: 연결의 교환 기한(`absolute exchange deadline`).**
  - `bench_run::interactive::debug_faults::failed_bench_check_expires_without_operator_input`, `bench_run::interactive::opening::a_competing_connect_preserves_the_first_owners_lock_and_device`: 연결의 신원 읽기(`ID?`)가 데모 팩의 `reply_timeout` 200 ms를 넘어 `Connect`가 거부되었다(`received_hex=`가 비거나 답의 앞부분).
  - 고침: 두 시험은 `Case::patient_driver`(30 s)를 쓴다. 호출 기한 5 s(제품 상수)가 교환을 묶는다. `debug_faults`의 공통 함수는 데모 드라이버를 쓰는 모든 사례에서 그것을 쓰고(어느 사례도 200 ms 자체를 보지 않는다: 상대가 모든 요청에 온전히 답하거나 일부러 붙잡는다), 그 사례들은 `PATIENT_REGISTRY`로 시작한다.
  - `bench_run::interactive::protection::malformed_protection_and_watchdog_readback_frames_cannot_authorize_the_resident_bench`: 같은 꼴로 `example.protected` 팩의 `reply_timeout` 1 s에서 `received_hex=44`(답의 첫 바이트)였다.
  - 고침: 공통 함수 `device_read_fault`는 온전한 틀(LF로 끝나는 나쁜 답)의 사례에서 그 팩의 복사본의 `reply_timeout`을 30 s로 올린다(`patient_protected`). 잘린 답(`-short`)의 사례는 1 s 그대로다: 그 기한이 잘린 답을 끝내는 것이 사례의 뜻이고, 30 s면 드라이버의 답(호출 기한 5 s, 드라이버가 요청을 받은 때부터)보다 엔진의 무장 호출 기한(같은 5 s, 엔진이 보낸 때부터)이 먼저 와 다른 길(`arming_deadline`)로 간다. 같은 함수를 쓰는 `malformed_initial_health_…`, `out_of_range_device_bytes_…`도 같다.
  - 남은 실시간 경계: 잘린 답의 사례에서 그 앞의 교환이 1 s 안에 끝나는 것.
- **`bench_run::interactive::a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown`(재시작의 시작).**
  - 관찰: 채널의 원인이 `restart_failed`가 아니라 `safe_unconfirmed`였다.
  - 원인: 사다리의 안전 전용 재시작은 5 s(제품 상수) 안에 결과를 내야 한다. 꾸러미 LOAD-2 뒤의 재시작은 드라이버 프로세스를 띄우고, 그 드라이버가 상대의 닫힌 흐름을 만나 실패했다. 부하로 그 프로세스의 시작이 5 s를 넘으면 사다리가 기한으로 포기했다.
  - 고침: 무장 뒤, 닫기 전에 설치의 `hbs-driver-std.exe`를 옆으로 옮긴다(Windows는 실행 중인 프로그램의 이름 바꾸기를 허락한다. 연결된 드라이버는 그대로 돈다). 재시작은 띄우기에서 곧 실패한다(`restart_failed`): 프로세스의 시작이 없다. 재시작이 장비에 닿지 않았음도 본다(`later_connections() == 0`, 전에는 1).
  - 같은 꼴로 남은 것(목록에 없어 고치지 않음): `safety.rs`의 `heartbeat_loss_after_an_unconfirmed_energized_run_preserves_the_surviving_channel`. 뒤에 바뀜: 꾸러미 LOAD-6이 같은 방법으로 고쳤다.
- **`scenarios::peer::an_open_that_gets_no_reply_is_open_failed_and_nothing_follows` → 단위 시험으로 옮김.**
  - 관찰: 기록이 `open_failed`가 아니라 `launch_failed`(`deadline`)였다.
  - 원인: 시험의 한도 `SHORT`(2 s)가 띄우기(링크의 연결 대기), 인사, 열기를 모두 묶었다. 부하로 상대의 시작이 2 s를 넘었다. `HostLimits`는 한도 하나뿐이고(계약), 이 크레이트에는 기능 플래그가 없다.
  - 고침(제품의 시험 자리): `session::run`은 `run_paced(…, |_| {})`다. `run_paced`는 인사가 답받은 뒤 첫 열기 전에 받은 함수에 링크를 준다. 제품은 아무것도 하지 않는다. 단위 시험 `session::aborted::an_open_that_gets_no_reply_is_open_failed_and_nothing_follows`는 띄우기와 인사를 30 s 아래에서, 붙잡힌 열기를 0의 한도(`Link::limit_replies`) 아래에서 돌린다(TS-14, `session::aborted`의 `an_outstanding_exchange_…`와 같은 방법). 본다: 기록 `[fault open_failed(deadline), tail]`, 말한 줄 하나 `hbs: 역할 dev의 장비를 열지 못했다: 30000 ms 안에 답이 없다`(줄은 호스트의 한도를 이름한다), 상대의 일지(인사, 열기 하나, 그 뒤 없음). 통합 시험은 지웠다. 뒤에 바뀜(꾸러미 LOAD-6): 그 시험은 `run_paced` 대신 호스트의 `pace`로 둘째 답(열기)에 0의 한도를 주고, 기다린 답이 둘뿐임도 본다.
- **근거.** 판정 J122의 부하(시험 프로세스 트리와 burner 8개 모두 Idle 우선순위, 시험 묶음 둘을 세 줄씩 함께, 한 번 10분 이하).
  - 옛 코드(떨어진 수/돌린 수): `peer::…what_a_simulator…` 3/227, `a_lost_heartbeat_…` 4/227, `a_stalled_peer_…` 1/227, `failed_bench_check_expires_…` 1/39, `a_competing_connect_…` 1/39, `an_open_that_gets_no_reply_…`(통합) 1/39, `a_wrong_safety_readback_…` 0/39, `malformed_protection_…` 0/39.
  - 새 코드 첫 회: `a_lost_heartbeat_…` 2/201(둘째 원인 `Misplaced`), 그 밖 0(단위 201번씩, 통합 35번씩). 머리 판을 고친 둘째 회: 0(단위 190번씩, `debug_faults`와 `protection`의 모든 시험과 나머지 둘 30번씩).
  - 기제(일시 계측, 커밋하지 않음): 루프백 상대가 답마다 1.5 s 늦고 재생 상대가 시작에서 1.5 s 늦게 하면, 고침을 되돌린 시험은 지시서의 꼴로 떨어지고(`absolute exchange deadline; received_hex=` 셋, `ended before test position` 둘) 고친 시험은 통과한다.
  - 변이: 상대가 stdout 몫을 입력의 끝에서 쓰면 `what_a_simulator…`가 첫 메시지를 기다리다 떨어진다. 드라이버를 옮기지 않으면 `later_connections()`가 1이라 떨어진다. `run_paced`가 링크를 넘기지 않으면 단위 시험이 떨어진다.

## 꾸러미 LOAD-6: 같은 꼴로 남은 실시간 시험 (판정 J175)

꾸러미 LOAD-5가 「같은 꼴로 남은 것」으로 적은 셋과, 그것을 찾다 만난 같은 꼴이다. 원인은 모두 시험의 실시간 가정이다. 제품의 동작, 기한과 상수(호출 기한 5 s, 사다리의 재시작 기한 5 s, `HostLimits::PRODUCT`), 계약 표면, 엔진 끝 코드 표는 바꾸지 않았다. 제품 코드의 바뀜은 시험이 링크를 받는 자리를 넓힌 것 하나다(`Host::pace`, 아래).

- **시뮬레이터의 멈춤: `Host::pace`.**
  - 원인: `scenarios::peer`의 멈춤 시험은 한도 하나(`SHORT` 2 s, 또는 3 s)로 띄우기(링크의 연결 대기), 인사, 멈춤 앞의 모든 요청을 묶었다. 상대 프로세스의 시작이나 인사가 부하로 그 한도를 넘으면 `launch_failed`였다(띄우기가 넘으면 인사도 쓰이지 않는다). 그 사례의 멈춤에 닿지 못했다.
  - 고침(제품의 시험 자리): `session::Host`의 `pace`는 호스트가 시뮬레이터에 쓴 요청의 답을 기다리기 시작할 때마다 링크를 받는다(`Host::settled`, `Drive::wait`: 인사, 열기, 엔진의 요청, 세션을 끝내거나 안전화하는 요청. 멈춘 실행이 남긴 교환은 중단 길에서 한 번 더 기다린다). 제품의 것은 `session::unpaced`(아무것도 하지 않음)다. 꾸러미 LOAD-5의 `session::run_paced`(인사 뒤 한 번)는 이것으로 바꾸어 지웠다. 시험 빌드의 `run::run_paced`는 `hbs run`의 전부(적재, 실행, 결과 줄)를 그 `pace`로 돌린다.
  - 단위 시험 `session::stall_tests`(`src/fixtures/stall_tests.rs`, 통합 시험 넷을 옮김): `fixtures/s1/project`의 `pass.hbt`를 `board_a`로, 얼린 제품 팩과 재생 상대(`a_pass`, `a_sim_lost`의 대본을 멈출 요청에서 자름)로 돌린다. 호스트의 한도는 30 s이고 사례의 멈춤인 n번째 답만 0의 한도를 받는다(TS-14). 인사가 오지 않음(첫째)과 그 결함을 저장하지 못함, 세션을 끝내는 요청 `device.close`(37번째)에 답이 없음, `sim_lost`의 붙잡힌 읽기(7번째)다. 본다: 기록의 줄, 결과 줄, 말한 줄(호스트의 한도 `30000 ms`를 이름한다), 상대의 인자와 일지, 기다린 답의 수(멈춘 답 뒤에는 아무것도 기다리지 않음). 기록 머리의 비교는 같은 상대 실행의 `scenarios::peer` 시험들이 본다. `session::aborted::an_open_that_gets_no_reply_…`는 `pace`로 둘째 답(열기)을 0으로 한다.
- **`tests/bench_run/interactive/safety.rs`의 `heartbeat_loss_after_an_unconfirmed_energized_run_preserves_the_surviving_channel`(재시작의 시작).** 꾸러미 LOAD-5의 `a_wrong_safety_readback_…`와 같다: 무장 뒤 실행 전에 설치의 `hbs-driver-std.exe`를 옆으로 옮겨 사다리의 안전 전용 재시작이 띄우기에서 곧 `restart_failed`다. 실행은 연결된 드라이버로 간다. 재시작이 장비에 닿지 않았음을 본다(`later_connections() == 0`, 전에는 1).
- **데모 팩의 200 ms(`bench_run`의 `case.driver()` 사용자).** 상대가 모든 요청에 온전히 답하거나 일부러 붙잡았다 놓는 시험은 `Case::patient_driver`(30 s)를 쓴다. 호출 기한 5 s(제품 상수)가 교환을 묶고 상대의 답이 사례를 정한다. 200 ms 자체를 보는 시험은 없었다.
  - 바꾼 시험: `tests/bench_run/mod.rs`의 `loopback_probe_…`, `scratch_permit_…`, `a_confirmed_channel_…`, `a_fatal_bench_loop_error_…`, `standalone_safe_uses_…`, `standalone_safe_keeps_…`, `a_preopen_effect_…`. `commands.rs`의 `compare`(두 시험), `redacted_probe_…`, `a_callback_capable_…`, `a_callback_identity_mismatch_…`(스스로 고쳐 쓰는 데모 팩에 같은 바꿈). `loss.rs`의 `product_bench_owner_entry`. `interactive.rs`의 `only_human_approval_…`, `idle_loss`(두 시험), `changed_idle_limit_…`, `an_unreadable_pin_…`, `a_busy_permit_…`. `interactive/`의 `fx_bench.rs` 둘, `live.rs`, `manual.rs` 둘, `person.rs`, `protection.rs`의 `a_limit_without_device_protection_…`, `safety.rs`의 `an_unwritable_live_record_…`와 `an_unconfirmable_close_…`(스스로 2 s로 올리던 것을 30 s로), `streams.rs`의 `retired_alarm_…`. `tests/fx_bench`의 `an_event_that_decides_the_window_ends_it_on_a_bench`.
  - 시험 도구: `Case::trust`(저장소의 신뢰 기록 그대로). `Case::verify_safety`(그래서 `permit`도)는 저장소가 허락한 데모 팩의 다이제스트로 적합성을 적는다. 전에는 픽스처의 다이제스트였고, 그래서 꾸러미 LOAD-2는 허가를 쓰는 시험을 그대로 두었다. 다른 팩을 더하는 `install_pack`과 `live.rs`의 `target_pack`은 `Case::trust`에서 시작한다. 시작이 있는 시험은 `PATIENT_REGISTRY`로 시작하고, `only_human_approval_…`의 손으로 쓴 레지스트리 다이제스트도 그것이다.
- **다른 팩의 같은 꼴(답을 온전히 받는 교환을 팩의 짧은 기한이 묶음).** 복사본의 `reply_timeout`을 30 s로 올렸다.
  - `example.guarded`(1 s, `fixtures/s7/d26`): `declared_groups.rs`의 두 시험(`guarded`).
  - `example.protected`(1 s): `protection.rs`의 `arming_queries_…`, `safety_requested_while_arming_…`(붙잡힌 보호 읽기를 안전 요청이 끊는 사례. 1 s가 그 요청보다 먼저 올 수 있었다. 이제 무장 호출의 기한 5 s가 묶는다)는 `patient_protected`.
  - `example.slcan_can`(250 ms, `templates/slcan_can`): `commands.rs`의 `install_loopback_can`(`opening.rs`의 버스 시험 둘, `descriptor_probe_…`).
- **그대로 둔 것.**
  - 교환이 없는 시험: `bench_layers.rs`의 셋, `descriptor_probe_…`(장비에 쓰지 않음).
  - 짧은 기한이 사례의 뜻이거나 결과가 그 기한에 기대지 않는 시험: `exchange_faults.rs`의 `a_silent_or_malformed_identity_reply_…`(조용한 상대는 200 ms가 끝내고, 어느 길이든 연결 거부), `protection.rs`의 잘린 답 사례(꾸러미 LOAD-5), `peer::tests::without_a_reply_…`(답하지 않는 상대에 500 ms), `session::tests::a_simulator_that_does_not_exit_…`(끝나지 않는 상대에 거두기 200 ms), `person.rs`의 묻기 한도 2 s(엔진의 시계로 끝나는 것이 사례다. 그 시험의 200 ms만 바꿨다).
  - `scratch_permit_…`의 재시작: 콘솔 실행 안이라 드라이버를 옮길 틈이 없다. 재시작이 늦어도(늦은 결과, 꾸러미 ENG-LATE) 시험이 보는 것(끝 코드, 알 수 없는 끝 상태, 남은 의도, 일지)은 같다.
  - 제품 상수의 경계: 호출 기한 5 s, 사다리의 재시작 기한 5 s(`a_late_restart_failure_…`는 늦음 자체가 사례다), 심장박동 3 s, `HostLimits::PRODUCT`의 `sim_reply` 10 s와 `reap` 5 s(다른 `scenarios::peer` 시험), 연습 세션의 요청 기한 1000 ms(꾸러미 LOAD-5).
- **근거.** 원인을 가른 일시 계측은 커밋하지 않았다.
  - 기제(일시 계측): 루프백 상대가 답마다 1.5 s 늦게 쓰면 바꾼 `bench_run`·`fx_bench` 시험 38개 가운데 옛 시험은 33개가 떨어지고 새 시험은 38개 모두 통과한다(옛 코드에서 통과한 다섯은 이미 30 s이거나 2 s였던 둘, `loopback_lines`의 상대를 쓰는 하나, 결과가 기한에 기대지 않는 `bus_on_…`, 꾸러미 LOAD-5가 고친 `a_wrong_safety_…`). 재생 상대가 시작에서 3.5 s 늦으면 옛 `a_request_that_ends_…`와 `a_simulator_that_does_not_answer_…`는 `launch_failed`로 떨어지고 새 `session::stall_tests` 넷과 `an_open_…`은 통과한다(옛 인사 시험 둘은 이 계측에서 통과한다: 그 노출은 띄우기 자체가 2 s를 넘는 것이다). 표준 드라이버의 둘째 띄우기부터 6 s 늦으면 옛 `heartbeat_loss_…`는 `restart_failed` 단언에서 떨어지고 새 시험은 통과한다.
  - 변이: `Drive::wait`가 `pace`를 부르지 않으면 `a_request_that_ends_…`와 `a_simulator_that_does_not_answer_…`가 기다린 답의 수(2≠37, 3≠7)로 떨어진다. `Host::settled`가 부르지 않으면 `stall_tests` 넷과 `an_open_…`이 모두 떨어진다. 드라이버를 옮기지 않으면 `heartbeat_loss_…`의 `later_connections()`가 1이라 떨어진다.
  - 부하(판정 J122: 시험 프로세스 트리와 burner 8개 모두 Idle, 시험 세 줄을 함께, 한 번 9분): 바꾼 시험 43개를 옛 코드로 33~34번씩 돌리면 `heartbeat_loss_…`가 2/34로 떨어지고(`restart_failed` 단언, 위 계측과 같은 자리) 나머지는 0이었다. 새 코드로 31~32번씩 돌리면 모두 0이었다. 부하만으로는 드문 실패라 다른 시험의 원인은 위 계측으로 갈랐다.

## 꾸러미 LOAD-7: 팩 적합성 시험을 팩마다 한 사례로 (판정 J181, J183)

`tests/pack_commands`의 `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`는 제품 템플릿 일곱(`scpi_supply`, `modbus_relay`, `ascii_relay`, `hex_relay`, `slcan_can`, `scpi_serial_supply`, `hid_relay`), `fixtures/s4/transport/asymmetric_hid`, 데모 팩의 아홉을 한 감독된 사례(`support::supervised_alone`, 한도 `support::LIMITS`의 120 s) 안에서 잇달아 `hbs pack test`로 돌렸다. 쉬는 PC에서 약 36 s, 다른 worktree의 시험·빌드와 겹치면 60~120 s였고, 한도를 넘으면 `the case limit passed before the worker exited`로 떨어졌다(PKG-HINT-G 수정 회차의 보고: 같은 바이너리에서 템플릿 하나의 시간이 다섯 배 흔들렸다). 원인은 코드가 아니라 한 사례에 묶인 일의 양이다: 사례의 시간은 아홉 팩의 합이고, 부하는 그 합을 한꺼번에 늘린다.

- **고침.** 그 시험을 지우고 `tests/pack_commands/shipped.rs`에 팩마다 한 시험을 두었다: `ahead::shipped::<팩>_passes_against_the_product_driver_and_independent_simulator`(`scpi_supply`, `modbus_relay`, `ascii_relay`, `hex_relay`, `slcan_can`, `scpi_serial_supply`, `hid_relay`, `asymmetric_hid`, `demo`. 꾸러미 GATE-SPLIT 앞의 이름은 `pack_commands::shipped::…`였다). 저마다 `support::supervised_alone`으로 혼자 돌고, 보는 것은 앞과 같다: 결과가 `Passed`, 모든 능력이 `자기 시뮬레이션과 일치`, `실장비 검증` 없음, 실패면 떨어진 벡터의 줄. 팩, 제품 드라이버(`hbs-driver-std.exe`), 독립 시뮬레이터(`hbs-sim.exe`)도 같다.
  - 설치 자리에는 `hbs.exe`를 복사하지 않는다. `pack test`는 작업자 안에서 돌고 드라이버와 시뮬레이터, 제품 팩 자리만 쓴다. 사례마다 하는 복사를 줄였다.
  - 바꾸지 않은 것: 사례 한도(120 s), 제품의 기한과 상수(호출 4 s, 열기와 안전 5 s, 팩의 `reply_timeout`), 시험 환경.
- **한도가 묶는 것.** 사례 한도는 이제 팩 하나의 세션이 고장 났을 때를 묶는다. 사례의 시간은 쉬는 PC에서 팩마다 약 2~7 s다.
- **같은 꼴을 본 것(그대로 둠).** 여러 적합성 세션을 한 사례에서 돌리는 시험: `bad_descriptors_and_wrong_twins_…`(세션 하나와 거부 둘, `hbs.exe` 둘), `tests/fx_conf`의 `the_register_test_pack_and_the_modbus_tcp_template_pass_…`(둘), `modbus_tcp_copies_with_wrong_answers_…`와 그 영어 사례(셋씩). 한 사례의 일이 옛 시험의 약 5분의 1 아래다(아래 근거).
- **근거.** 시간을 재는 일시 계측은 커밋하지 않았다.
  - 기제: 사례 한도를 일시로 20 s로 줄이고 옛 시험과 새 시험 아홉을 함께 돌리면 옛 시험은 `the case limit passed before the worker exited`(20.01 s)로 떨어지고 새 아홉은 모두 통과했다(팩 하나 2.5~6.2 s). 20 s 한도는 120 s 한도에서 모든 일이 여섯 배 느린 것과 같다. 옛 사례는 쉬는 PC의 약 3.3배에서 한도에 닿고, 새 사례는 가장 긴 팩도 약 16배까지 남는다.
  - 부하(판정 J122: 부하 스크립트, burner, 시험 프로세스 트리 모두 Idle, burner 8 이하, 한 번 10분 이하. 이 PC의 다른 worktree도 그때 시험과 빌드를 돌렸다).
    - 같은 때의 견줌: 옛 시험 실행 파일과 새 시험 실행 파일을 세 줄씩 함께(burner 넷씩, 7분) 돌렸다. 옛 시험은 12번 가운데 7번이 사례 한도로 떨어졌고(120.4~121.4 s, 통과한 다섯도 108~119 s), 새 시험은 81 사례(아홉 팩 × 9번)가 모두 통과했다. 새 사례의 가장 긴 것은 45.3 s(`hid_relay`, 설치 복사 포함)였고, 같은 때 옛 사례 안의 팩 하나는 52.4 s(`hex_relay`)까지 갔다.
    - 앞선 두 번(burner 8, 옛 시험 세 줄 21번과 여섯 줄 18번): 옛 시험은 56~72 s, 79~97 s로 한도에 닿지 않아 0이었다. 부하가 옛 시험을 한도 넘어로 미는지는 그때 PC의 다른 일에 달렸다.
    - 같은 꼴(옛 코드와 같은 시험): 여섯 줄 18번에서 `bad_descriptors_…`의 세션은 많아야 14.2 s, `fx_conf`의 세션은 많아야 11.1 s(둘이나 셋을 합쳐 사례마다 약 30 s 아래)였고, 새 코드와 함께 여섯 줄 12번 돈 때에도 세션 하나가 많아야 36.0 s, 20.3 s였다. 모두 통과했다.
- **남은 것.** 제품의 기한이 판정을 뒤집는 꼴(`outcome_unknown`, `absolute exchange deadline; received_hex=`, 꾸러미 LOAD-2의 「적합성」)은 그대로다. 사례를 나눠도 팩마다 같은 교환을 같은 기한으로 한다. 위의 부하에서 새 사례 108 가운데 하나(`scpi_supply`의 `declared_base` step 3, 사례 21.9 s)가 이 꼴로 떨어졌다. 시험 쪽에서 그 창을 넓히면 적합성이 판정하는 것이 바뀐다(꾸러미 LOAD-2).
- **비용.** 혼자 도는 사례가 하나에서 아홉이 되어, 사례마다 작업자를 띄우고 설치 자리를 만든다. 쉬는 PC에서 아홉의 합은 약 45 s(옛 한 사례 약 36~38 s)다.

## P2-C · 로컬 벤치 층 (계약 변경 P2-C, ADR 0057)

구현은 꾸러미 LB-N이다(안전 별도 검토).

- **명령.** 벤치를 쓰는 명령 넷: `hbs run … --bench <파일>`, `hbs check … --bench <파일>`(20.5.2절), `hbs probe --bench <파일>`, `hbs safe --bench <파일>`. 옵션은 그대로이고 새 옵션은 없다.
- **읽기.** 명령은 `hbs_files::read_bench_layers(<파일>, None, &LocalExpect::Unchecked)`로 두 층을 읽고(`hbs_files.md` 41.1), `hbs_bench`의 `decode_bench`, `decode_bench_local`, `layer_bench`로 합친다(33절). 그 뒤의 길(사전 점검, 잠금, 열기, 탐침, 안전화, 기록)은 합친 벤치를 쓴다.
- **첫 줄.** 읽기에 성공한 뒤, 그 명령의 다른 어떤 줄보다 먼저 stderr에 한 줄을 쓴다. 바이트는 계약이다(8절의 규칙, `<경로>`는 `Path::display`의 글).

  | 경우 | 메시지 | English |
  |---|---|---|
  | 로컬 층이 있음 | `hbs: 벤치 로컬 층: <경로>` | `hbs: bench local layer: <path>` |
  | 로컬 층이 없음 | `hbs: 벤치 로컬 층: 없음` | `hbs: bench local layer: none` |

- **오류(종료 2, 장비에 닿기 전).**

  | 오류 | 메시지 | English |
  |---|---|---|
  | 공용 층의 이름이 `<이름>.bench.toml`이 아님(`NotBenchName`) | `hbs: <경로>: 벤치 파일의 이름이 아니다(<이름>.bench.toml)` | `hbs: <path>: not a bench file name (<name>.bench.toml)` |
  | 로컬 층을 읽지 못함(`Local`) | `hbs: 벤치 로컬 층 <경로>: 쓸 수 없음(<이유>)` | `hbs: bench local layer <path>: unavailable (<reason>)` |
  | 로컬 층의 진단 | 다른 TOML 입력처럼 진단 줄(7.3절), 그다음 `hbs: 벤치 로컬 층 <경로>: 쓸 수 없음(문제 <n>개)` | `hbs: bench local layer <path>: unavailable (<n> problems)` |

  `<이유>`는 `InputError`의 글이다(지금의 적재 오류와 같은 글, 8.2절).
- **주소가 없는 장비.** 벤치 실행의 사전 점검이 그 장비를 거부한다: 사전 점검의 거절 줄 `hbs: [사전 점검] <장비>: 쓸 수 없음(주소 없음)` / `hbs: [Preflight] <device>: Unavailable (no address)`, 그 장비를 열지 않고 종료 2(지금의 벤치 사전 점검 거절과 같은 길, 판정 47). `hbs probe`는 그 장비의 줄에 같은 글을 쓰고 질의하지 않는다(답하지 않은 질의로 세지 않는다: 그 장비는 쓸 수 없다). `hbs safe`는 기록부 항목을 그 장비에 맞추지 않는다(29.1절의 「맞지 않은 이 벤치의 항목」).
- **기록 머리.** 벤치 실행의 머리 `inputs`에 `bench`(공용 층)와, 로컬 층이 있으면 `bench_local`을 `dut` 사슬 뒤에 넣고 두 파일을 입력 저장소에 둔다(20.8절의 표를 넓힘). 실행 입력 다이제스트의 줄에는 넣지 않는다(20.8절의 「이미지 파일과 벤치 파일」 그대로). 머리 `bench.devices[]`의 `layer`는 `layer_bench`의 층이다. 이것은 판 5의 머리다(`hbs_record.md`).
- **엔진 모드.** `bench.preflight`·`bench.connect`의 `bench_local`을 `LocalExpect`로 옮겨 같은 읽기를 쓴다(`Absent`는 멤버 없음, `Present(d)`는 멤버의 다이제스트). 다르면 `bench_local_mismatch`다(`hbs_wire.md`의 「P2-C」). `bench.recover`는 `Unchecked`다.
- **시험(LB-N).** 스크래치 프로젝트에서: 두 층의 첫 줄(있음, 없음, 두 언어), 읽지 못한 로컬 층의 종료 2와 장비에 닿지 않음, 로컬 층의 진단, 주소 없는 장비의 사전 점검 거절(포트를 열지 않음: 메모리 상대와 연습 세션), 머리의 두 입력과 장비의 층, 로컬 층의 `expect`가 바꾼 지문, 주소만 바꾼 잠금 키.
  - 구현된 시험: `src/bench/layers/tests.rs`(첫 줄과 오류 줄의 바이트 두 언어, 두 층의 읽기와 합침, 읽지 못한 층과 진단 있는 층의 멈춤, 엔진이 받은 `bench_local`과 읽은 것의 대조와 `bench_local_mismatch`, 읽지 못한 로컬 층의 엔진 답, 로컬 `expect`가 바꾼 지문과 주소만 바꾼 잠금 키), `tests/lb_n`(주소 없는 배선 장비의 벤치 실행 거절: 첫 줄, 거절 줄, 머리의 `bench`·`bench_local` 입력, 기록의 `no-address`, 종료 2, 잠금과 드라이버 없음. 읽지 못한 로컬 층의 실행. `hbs probe`의 주소 없음 줄. `hbs safe`가 그 장비에 기록부 항목을 맞추지 않음), `tests/fx_prof/bench.rs`의 `a_local_layer_is_named_first_and_a_refused_one_stops_the_check`(`hbs check --bench`). 시험의 장비는 모두 주소가 없어 포트, 드라이버 프로세스, 장비를 열지 않는다. 머리의 장비 층은 여는 길(`bind`, 수동 세션의 `Binding`)이 `execute::identity_of`로 쓰므로 그 함수를 시험이 직접 부른다: 장비를 연 벤치 실행의 머리는 루프백 TCP 상대가 필요해 이 꾸러미의 시험에 없다.
- **LB-N이 정한 읽기.**
  - 두 층은 `src/bench/layers.rs`의 `load`가 한 번 읽고 합친다(`hbs probe`, `hbs safe`, `hbs run --bench`, 엔진의 사전 점검·연결·세션 실행·`bench.recover`). `hbs check --bench`는 진단 줄을 공용 층과 같은 꼴로 쓰려고 `loader::bench_file`이 같은 읽기(`read_bench_layers`)를 한다.
  - 첫 줄은 명령줄의 넷과 엔진의 `bench.recover`(엔진의 콘솔, `hbs safe`와 같은 길)가 쓴다. 엔진의 사전 점검, 연결, 세션 실행은 쓰지 않는다. `hbs probe --redacted`는 쓰지 않는다: 가린 보고는 경로를 오류 출력에서도 빼고(5단계 「가린 탐침 보고」), 그 명령의 진단 줄은 원래 버려진다.
  - `hbs run --bench`는 벤치의 두 층을 적재(A0~A12)보다 먼저 읽는다: 첫 줄이 다른 어떤 줄보다 앞서게. 그래서 두 층의 오류가 적재 오류보다 먼저 나온다.
  - `<이유>`(로컬 층을 읽지 못함)는 8.2절의 `Input` 글에서 앞의 `hbs: <경로>: `를 뺀 것이다: `파일을 읽지 못했다: 운영체제 원문: <시스템의 글>`, 한도면 `파일을 읽지 못했다: <한도의 글>`. 줄이 이미 경로를 든다.
  - 로컬 층의 진단 줄은 7.3절의 꼴이고 경로는 로컬 층의 경로(공용 층 경로의 글에서 끝만 바꾼 것, `hbs_files.md` 41.5)다. `<n>`은 심각도 error인 진단의 수다. 로컬 층의 TOML 오류는 다른 TOML 입력처럼 8.2절의 `Toml` 글이다.
  - `hbs check --bench`에서 공용 층의 이름 규칙은 이 절의 `NotBenchName` 줄이다(20.5.2절의 2를 대신한다: 이름은 읽기 전에 본다). 로컬 층의 진단은 그 검사의 찾기가 아니라 명령의 오류다(종료 2, stdout 없음).
  - 사전 점검의 거절: 기록의 `refused` 줄은 단계 `preflight`, 장비마다 종류 `no-address`와 주체(장비 이름)다. 그 줄 앞에 머리가 있고 머리의 `inputs`에 두 층이 든다. 잠금, 팩 허가, 드라이버를 보기 전이다(다른 벤치 거절보다 먼저).
  - 엔진: `bench.preflight`의 관찰은 주소 없는 장비에 근거 `address`·`bench_file`·`no_address`를 보이고 그 장비의 역할의 열기 설정은 보지 않는다(관찰을 답한다). `bench.connect`는 배선된 장비 하나라도 주소가 없으면 아무것도 열지 않고 거부한다(`invalid_request`/`bench_request_refused`, 이유 `<장비>: 쓸 수 없음(주소 없음)`). 줄인 연결이 없다.
  - 엔진: 로컬 층의 진단이나 TOML 오류, 공용 층 이름의 오류는 호스트의 거부(`invalid_request`/`bench_request_refused`)이고 두 언어의 이유가 든다. 진단이면 이유는 위 표의 줄(`… 쓸 수 없음(문제 <n>개)`) 뒤에 ` · `와 진단마다 `<범위> <종류> <글>`이다(엔진에는 진단 줄을 쓸 콘솔이 없다). 로컬 층을 읽지 못하면 지금의 파일 읽기 거부와 같은 답이다(`io`와 시스템의 글, 한도면 `bench_request_refused`와 이유).
  - 엔진: `bench_local.path`는 엔진이 정한 자리(`bench_local_beside`)와 경로 조각으로 같아야 한다. 세션 중의 다시 읽기(무장, 허가, 수동 요청, 실행의 준비)는 공용 층처럼 지금 디스크의 두 층을 읽고, 바뀜은 지문(로컬 `expect`)이나 열기 요청(주소, unit, 설정)의 다름으로 드러난다. 세션 실행은 연결이 고정한 두 층(`BenchFiles`의 `bench`와 `bench_local`)과 시작 때 다시 읽은 두 층이 다르면(다이제스트가 다르거나, 로컬 층이 생기거나 없어짐) 실행을 거부한다(`invalid_request`/`inputs_changed`, 판정 J131): 머리의 장비 `layer`는 연결의 것이므로 `inputs`의 두 층도 같은 바이트여야 한다. 그다음 실행의 입력은 연결이 고정한 두 층을 다이제스트로 대어 다시 읽는다(`Destination::Session`: 다르면 `digest_mismatch`나 `bench_local_mismatch`). 첫 구현은 시작 때 다시 읽은 바이트를 대었다(안전 검토 F2).
  - 기록: 수동 세션의 머리도 장비의 층을 적고(연결이 연 장비, 같은 `Binding`), 그래서 `inputs`에도 두 층의 바이트를 `dut` 사슬 뒤에 넣는다(판정 J131). 수동 요청은 저장한 입력이 연결의 것과 다르면 이미 `inputs_changed`로 거부되므로 그 바이트는 연결의 것이다. 첫 구현은 수동 세션의 `inputs`에 벤치 층을 넣지 않았다(안전 검토의 계약 문제).
  - 수정 회차 1의 시험: `src/bench/layers/tests.rs`의 `a_device_without_an_address_has_no_key_to_open`(여는 장비마다의 잠금 키는 `connection::device_key` 하나가 짓는다: 열기 요청, 드라이버 호스트의 잠금, 버스 열기 의도, 안전 계획), `a_bench_changed_since_the_connection_is_not_the_connections`, `a_sessions_run_reads_the_layers_its_connection_pinned`. `tests/bench_run/interactive/bench_layers.rs`(엔진 제어로: 사전 점검의 근거와 출처, 주소 없는 배선 장비의 사전 점검, 클라이언트가 보내지 않거나 다른 자리·바이트의 `bench_local` 거부, 주소 없는 배선 장비 둘의 연결 거부와 아무것도 열지 않음. 장비는 모두 주소가 없거나 배선되지 않아 포트를 열지 않는다). `tests/bench_run/interactive/manual.rs`의 수동 기록이 `inputs`의 `bench`와 장비의 층을 본다(이미 있던 루프백 시험에 단언만 더했다). `tests/fx_prof/bench.rs`가 대상이 없는 링크의 `hbs check --bench`(종료 2)를 본다.

## P2-C · 실행 묶음 (계약 변경 P2-C, ADR 0058)

구현은 꾸러미 SUITE-N1(실행과 기록), SUITE-N2(명령줄과 내보내기)다.

### 명령줄

```
hbs run --suite <묶음 파일> [--dut <파일>…] ( --simulated | --bench <파일> --arm <허가 id> ) [--image <이름>=<경로>…] [--require verified] --out <폴더>
hbs check --suite <묶음 파일> [--dut <파일>…]
hbs plan --suite <묶음 파일> [--dut <파일>]
```

(꾸러미 SUITE-N2가 고침: 앞의 판은 `check --suite`에 `[--bench <파일>]`, `plan --suite`에 `--dut <파일>`을 적었다. ADR 0058의 6은 `check --suite`에 `--bench`를 두지 않고, 그 뜻을 정한 곳이 없다: 테스트 파일 뒤의 `--bench`처럼 `Unknown`이다. `plan --suite`의 `--dut`는 묶음이 프로필을 선언하지 않았을 때만 있다.)

- `--suite`는 한 번이다(두 번이면 `Repeated`). 테스트 파일 인자, `--tag`, `--test`와 함께 주면 `Conflict`다(둘째에 쓴 쪽의 자리에서, 22.2절의 꼴): 파일과 선택은 묶음의 항목이 정한다.
- 묶음이 `duts`를 선언했으면 `--dut`를 주지 않는다: 주면 사용법 오류 `SuiteDeclaresDuts`(아래 표). 그때 프로필 축은 묶음의 `duts`다(20.3.1절의 규칙 그대로: 둘 이상이면 시뮬레이션만, 벤치는 하나). 선언하지 않았으면 `--dut`가 지금처럼 필요하다(`Missing { option: "--dut" }`).
- 묶음 파일, 범위 파일, 항목 파일, `duts`의 경로는 `hbs_files::resolve_sibling`으로 묶음 파일의 폴더에서 푼다.
- 읽기와 적재의 오류(묶음 파일을 읽지 못함, 복호의 진단, 항목 파일을 읽지 못함)는 지금의 적재 오류의 길이다(종료 2, 실행 폴더 없음, 8.2절).

| 오류 | 메시지 | English | 종료 |
|---|---|---|---|
| `SuiteDeclaresDuts` | `hbs: 묶음 <경로>: DUT 프로필을 선언했다. --dut를 함께 쓰지 않는다` | `hbs: suite <path> declares its DUT profiles; do not also give --dut` | 2 |
| `SuiteProfiles`(SUITE-N2) | `hbs: 묶음 <경로>: DUT 프로필 <n>개를 선언했다. 이 명령은 프로필 하나를 받는다` | `hbs: suite <path> declares <n> DUT profiles; this command takes one profile` | 2 |

- 두 줄의 `<경로>`는 받은 묶음 파일의 글이다. 두 오류는 묶음 파일을 읽은 뒤에 보이므로 `parse_args`의 사용법 오류가 아니라 `CliError::SuiteDeclaresDuts`, `CliError::SuiteProfiles`이고 사용법 줄을 붙이지 않는다(메시지 한 줄, 종료 2, 아무것도 만들거나 열지 않는다). `SuiteProfiles`는 `hbs plan --suite`와 벤치 실행(`--bench`)이 둘 이상을 선언한 묶음을 받을 때다: 둘 다 프로필 하나이고(20.3.1절), 선언한 것 가운데 하나를 고르지 않는다. 묶음이 프로필을 선언하지 않았는데 `--dut`가 없으면 지금처럼 사용법 오류 `Missing { option: "--dut" }`이고, 그 명령의 사용법 줄이 뒤따른다(8.1절).

### 실행과 기록

- 계획은 `hbs_plan.md`의 「실행 묶음의 계획」, 엔진은 `hbs_engine.md`의 「실행 묶음」이다. 한 프로필의 묶음 실행은 실행 폴더 하나, 기록 하나다.
- **기록 머리의 입력**(20.8절의 표를 넓힘, 판 5): 맨 앞에 `suite`(묶음 파일, 받은 경로를 푼 글), 범위가 있으면 `suite_scope`, 그다음 항목 차례의 `test`, `dut` 사슬, `sim`, `import`(범위 파일의 닫힘이 먼저, 그다음 항목 차례로), `procedure`, `listed_dut`, `type`. 실행 입력 다이제스트는 `hbs_files.md` 41.3절의 줄이다. 머리 끝의 `suite`는 `{name, in, stop_on}`이다.
- **결과 줄(7.1절).** 지금과 같다. `not_run` `suite_stopped`의 테스트는 판정 낱말 `미평가(묶음 중단)` / `Not evaluated (Suite stopped)`의 줄이다. 묶음 준비가 실패한 실행의 테스트는 `오류(묶음 준비 실패)` / `Error (Suite setup failed)`다. 실행 단위 요약 줄은 묶음의 이름을 단다: `[시뮬레이션 실행] 묶음 nightly · …`(꼴은 7.1절의 3a행, SUITE-N2).
- **종료 코드.** 기록의 접기가 정한다(`hbs_record.md`의 「기록 판 5」): 묶음 중단은 2를 주지 않는다. 프로필 축의 종료 코드 규칙(20.7.1절)은 그대로다.
- **손 기준.** `fixtures/s11/suites/nightly.run.jsonl`: `fixtures/s11/suites/project/`에 `fixtures/s1/project/`의 `tests/`와 `duts/`를 더한 프로젝트에서 `hbs run --suite suites/nightly.suite.toml --dut duts/board_a.dut.toml --simulated --out runs`의 기록(가린 머리 밖 바이트가 같다, 종료 1).

### 엔진 제어의 묶음 시작

엔진 모드는 `run.start`의 `suite`(`hbs_wire.md`의 「P2-C」)를 위의 실행으로 돌린다: 묶음 파일을 읽고 다이제스트를 대고, `tests`가 항목을 푼 경로와 같고, `selection`이 비었고, 묶음의 `duts`가 있으면 사슬의 잎이 그 가운데 하나인지 본다. 아니면 실행 폴더 전에 `usage`(`suite_selection`, `suite_entries`, `suite_duts`, `suite_invalid`)다. 실행 입력 다이제스트는 `input_sha256` 하나다.

**구현(SUITE-N1).**

- `RunRequest::suite: Option<InputRef>`(묶음 파일과 그 기대 다이제스트). 엔진 제어의 변환(`engine_control::request`)이 시작의 `suite`를 싣는다. 명령줄 `--suite`(SUITE-N2)도 같은 멤버를 채워 같은 길을 간다(「명령줄의 구현」).
- 적재(`loader::load_at`, A0 다음): `selection`이 비지 않았으면 `suite_selection`, 묶음 파일을 `InputClass::Suite`의 한도와 기대 다이제스트로 읽고(다르면 지금의 `digest_mismatch`), TOML로 읽고, 파일 이름에서 `.suite.toml`을 뺀 이름으로 복호한다. 이름이 그 꼴이 아니거나 복호에 오류가 있으면 `suite_invalid`이고 진단 줄을 먼저 쓴다. `tests`가 항목을 `resolve_sibling`으로 푼 경로와(둘 다 `std::path::absolute`로 견줘) 수와 차례까지 같지 않으면 `suite_entries`, `duts`를 선언했는데 사슬의 잎이 그 가운데 하나가 아니면 `suite_duts`다. 범위 파일은 테스트 파일처럼 읽고(A1) 닫힘을 모으고(A7) 조립한다(A10). 계획은 `hbs_plan::build_suite_assembled`다. 묶음 파일의 진단(복호의 것과 계획의 `suite-entry-empty`)은 다른 파일의 진단보다 먼저 쓴다.
- 거부는 `CliError::Suite { detail, words }`다: 엔진 제어의 답은 `usage`와 그 철자(`hbs_wire::control::SUITE_*`), 글은 `hbs: 실행 묶음: 쓸 수 없음(<까닭>)` / `hbs: Run suite: Unavailable (<reason>)`, 종료 2. 실행 폴더는 없다.
- 기록: 머리의 입력은 `suite`, `suite_scope`(있으면), 테스트, 사슬, (벤치 층), 모델, 범위 파일의 닫힘, 테스트 파일들의 닫힘, … 차례다(`run_inputs::run_files`). 실행 입력 다이제스트는 `hbs_files::suite_run_inputs_digest`이고, 범위 파일의 닫힘이 `import` 줄의 맨 앞이다. 머리의 `suite`는 묶음의 이름, 묶음 파일의 다이제스트, `stop_on`이다.
- 시험: `tests/suites`의 `the_hand_suite_runs_through_engine_control_to_its_record`(실제 `hbs.exe engine`과 `hbs-sim.exe`, `fixtures/s1/project`에 `fixtures/s11/suites/project`를 얹은 프로젝트: `start.lines`의 첫 몸이 두 번 손 기록 `nightly.run.jsonl`(가린 머리)이 되고 종료 1, 둘째 몸은 읽지 않음, 셋째·넷째는 `suite_selection`·`suite_entries`이고 폴더가 없음, 그 기록의 JUnit 내보내기에 `suite`·`suite_digest` 속성).

### 명령줄의 구현 (SUITE-N2)

```rust
pub struct SuiteRequest { pub suite: PathBuf, pub duts: Vec<InputRef>, pub form: SuiteForm }      // 받은 그대로
pub enum SuiteForm { Run(SuiteRun), Check, Plan }
pub struct SuiteRun { pub target: RunTarget, pub out: PathBuf, pub images: Vec<ImageOverride>,
    pub require: Option<RunRequirement>, pub bench: Option<SuiteBench> }
pub struct SuiteBench { pub bench: PathBuf, pub permit: Name }
pub struct SuitePlanRequest { pub suite: InputRef, pub tests: Vec<InputRef>, pub dut: InputRef }
pub enum Command { /* 그 밖의 갈래와 */ Suite(SuiteRequest), PlanSuite(SuitePlanRequest),
    Export { folders: Vec<PathBuf>, format: ExportKind } }                                       // #[non_exhaustive]
pub struct CheckRequest { /* 그 밖의 멤버와 */ pub suite: Option<InputRef> }
pub enum SuiteStop { Usage(UsageError), Error(CliError) }
pub fn suite_command(request: &SuiteRequest, err: &mut dyn Write) -> Result<Command, SuiteStop>;
pub fn plan_suite(request: &SuitePlanRequest, install: &Install, out: &mut dyn Write,
    err: &mut dyn Write) -> Result<CheckCode, CliError>;
pub fn export_records(folders: &[PathBuf], format: impl Into<ExportKind>, out: &mut dyn Write)
    -> Result<Vec<Exported>, ExportsError>;                     // ExportsError { Folder { folder, error }, Output(error) }
```

- **인자(`parse_args`).** `run`, `check`, `plan`은 `--suite`를 3.3절의 값 규칙으로 한 번 받는다(둘째는 `Repeated { option: "--suite" }`, 값이 없거나 빈 글이면 `Missing { option: "--suite" }`). 테스트 파일, `--test`, `--tag`와 `--suite`는 둘째에 쓴 쪽의 자리에서 `Conflict { first, second }`이고 `first`는 먼저 쓴 쪽(그 셋 가운데 처음 쓴 것)이다. 테스트 파일의 철자는 `<test.hbt>`다: `hbs: 함께 쓸 수 없는 인자: <test.hbt>, --suite`. 그 뒤의 인자는 읽지 않는다. `--suite`가 있으면 답은 `Command::Suite`이고 빠진 것은 `run`이면 대상(`Missing { option: "--simulated" }`), `--out`, 벤치면 `--arm`의 차례로 본다. 테스트 파일과 `--dut`는 묶음 파일을 읽은 뒤의 일이다. 그 밖의 선택(`--dut`의 횟수, `--bench`와 `--simulated`의 충돌, `--image`, `--require`)은 지금 규칙 그대로다: `plan`의 둘째 `--dut`와 벤치 실행의 둘째 `--dut`는 `Repeated`이고, `check --suite` 뒤의 `--bench`는 `Unknown`이다.
- **묶음 파일 읽기(`suite_command`).** `hbs.exe`는 `parse_args` 뒤, 설치를 보기 전에 묶음 파일을 한 번 읽는다(`loader::read_suite`, 엔진 제어의 시작과 같은 `Loader::suite_file`의 차례): 읽기·한도·TOML의 오류는 8.2절의 글, 그다음 이름이 `<이름>.suite.toml`이 아니면 엔진 제어의 `suite_invalid`와 같은 글 `hbs: 실행 묶음: 쓸 수 없음(묶음 파일의 이름은 .suite.toml로 끝난다)`, 복호의 오류는 진단 줄(7.3절) 뒤에 8.2절의 `Decode` 글이다(모두 종료 2, 폴더 없음. 엔진 제어의 시작은 복호의 오류도 `suite_invalid`다). 항목과 `duts`의 경로는 `resolve_sibling`으로 묶음 파일의 폴더에서 푼다(받은 글에 조각을 붙인 것: `suites/nightly.suite.toml`의 `../tests/pass.hbt`는 `suites\..\tests\pass.hbt`). 다른 파일은 읽지 않는다.
- **명령 짓기.** 프로필은 묶음의 `duts`(선언했으면. 그때 `--dut`는 `SuiteDeclaresDuts`)나 받은 `--dut`(선언하지 않았으면. 없으면 `Missing { option: "--dut" }`)다. 테스트는 항목의 파일을 항목 차례로, 선택은 비고, `suite`는 받은 경로와 **이 읽기의 다이제스트**다: 뒤의 적재(20.4절)가 같은 파일을 다시 읽으며 그 바이트를 요구하므로, 사이에 바뀐 묶음 파일은 8.2절의 `DigestMismatch`로 멈춘다. 프로필이 하나면 `Run`·`Check`·`PlanSuite`·`BenchRun`, 둘 이상이면 `RunProfiles`·`CheckProfiles`(20.7.1절, 20.5.3절의 길 그대로: 폴더 `<out>\<이름>`, 프로필마다의 줄과 요약 행), `plan`과 벤치 실행이면 `SuiteProfiles`다. 그다음은 그 명령의 지금 길이고, 적재가 묶음을 다시 확인한다(「엔진 제어의 묶음 시작」의 `suite_entries`, `suite_duts`: 명령줄이 지은 요청에서는 늘 맞는다).
- **`check --suite`.** `CheckRequest::suite`를 적재에 넘긴다: 계획은 `build_suite_assembled`이고, 항목의 선택이 테스트를 고르며(건너뛴 테스트의 줄은 고른 테스트의 것만), 묶음 파일의 진단(`suite-entry-empty`)과 범위 파일의 진단(`suite-scope-test`는 오류라 종료 1)을 센다.
- **`plan --suite`.** `plan_suite`가 같은 적재로 묶음의 계획 글을 쓴다. 계획 글의 묶음 블록은 `hbs_plan.md` 5절이다(SUITE-N2). 손 기준은 `fixtures/s11/suites/nightly.plan`이다(`board_a`).
- **무인 허가.** 벤치 실행의 허가가 묶는 테스트 묶음(`test_bundle`)은 기록 머리의 실행 입력 다이제스트다(`bench::execute`). 묶음 실행의 그 다이제스트는 41.3절의 줄(`suite`, `suite_scope`, 항목의 파일, 범위 파일과 항목의 닫힘)이라(`run_inputs::input_digest`, SUITE-N1) 명령줄의 `--suite --bench`도 같은 값을 묶는다. 이 꾸러미는 그 길을 바꾸지 않았다.
- **시험(SUITE-N2).** `tests/suites/args.rs`(꼴, 충돌의 자리와 차례, 빠진 것의 차례, 내보내기의 폴더들), `tests/suites/resolve.rs`(스크래치의 묶음 파일로 `suite_command`: 선언한 프로필 둘의 실행·검사, `SuiteDeclaresDuts`, plan·벤치의 `SuiteProfiles`, `--dut` 없음, 벤치 실행과 계획이 묶음과 그 다이제스트를 실음, 이름·읽기·복호의 적재 오류), `tests/suites/command_line.rs`(실제 `hbs.exe`와 시뮬레이터: 손 묶음이 손 기록 `nightly.run.jsonl`이 되고 종료 1, 결과 줄과 3a행의 두 언어, 머리의 `suite` 입력 경로. `plan --suite`가 `nightly.plan`, `check --suite`, `suite-scope-test`의 종료 1, 복호되지 않는 묶음의 종료 2. 프로필 하나를 선언한 묶음의 기록 본문이 손 기록과 같음, 둘을 선언한 묶음의 폴더와 요약 행, `SuiteDeclaresDuts`·`SuiteProfiles`의 두 언어. 사용법 오류의 글과 사용법 줄).

### 여러 기록의 내보내기

`hbs export <실행 폴더>... --format junit|csv|csv-lines`. 폴더를 하나 이상 받는다(프로필 축의 묶음 실행이 프로필마다 기록을 쓴다).

- 폴더 하나의 바이트는 지금 그대로다(기록 내보내기 절).
- 둘 이상이면 모든 폴더를 먼저 읽고 확인한다. 하나라도 실패하면 아무것도 쓰지 않고 그 폴더와 원인으로 종료 2다. 같은 폴더(받은 글이 같은 것)를 두 번 주면 `Repeated`다.
- JUnit: 첫 줄 `<?xml version="1.0" encoding="UTF-8"?>`, 그다음 `<testsuites>`, 폴더마다(받은 차례) 그 폴더 하나의 내보내기에서 첫 줄(XML 선언)을 뺀 줄들을 각 줄 앞에 빈칸 둘을 붙여, 그다음 `</testsuites>`. 줄 끝은 지금과 같다.
- CSV와 줄 단위 CSV: 머리 행 하나, 그다음 폴더마다(받은 차례) 그 폴더 하나의 내보내기에서 머리 행을 뺀 행들.
- 알림 줄(꼬리 없는 기록, 시작한 쪽, 찢긴 마지막 줄)은 폴더마다 지금 규칙으로 stderr에 쓰고 폴더의 경로를 앞에 단다.
- 사용법 줄: `Usage: hbs export <run-folder>... --format junit|csv|csv-lines` / `사용법: hbs export <실행 폴더>... --format junit|csv|csv-lines`. 꾸러미 SUITE-N2가 한국어 줄의 `…`(한 글자)를 다른 사용법 줄과 같은 `...`로 적었다.
- 묶음 기록의 JUnit에는 `suite`, `suite_digest` 속성이 있다(`hbs_record.md`의 「기록 판 5」).
- **시험(SUITE-N2).** 폴더 하나의 바이트가 그대로임(기존 손 기준), 둘의 JUnit·CSV·줄 단위 CSV(손으로 쓴 기대), 하나가 실패하면 아무것도 쓰지 않음, 같은 폴더 두 번, 두 언어의 사용법 줄.
- **구현(SUITE-N2).** 폴더 하나는 `export_record` 그대로다. 둘 이상은 `export_records`가 폴더마다 `export_record`로 메모리에 내보내고, 모두 되면 이어 붙여 한 번에 쓴다. 줄 끝은 형식의 것이다(JUnit은 LF, CSV와 줄 단위 CSV는 CRLF). JUnit의 첫 줄은 첫 폴더의 XML 선언이고, CSV의 머리 행은 첫 폴더의 것이다(판의 고정된 머리 행이다). 실패하면 `hbs export · <그 폴더> · <원인>`(폴더 하나의 글과 같은 꼴)이고, 모두 내보낸 뒤 표준 출력에 쓰지 못하면 `hbs export · <원인>`이다. 성공의 알림 줄은 폴더 차례로, 폴더마다 그 폴더 하나의 내보내기가 쓰는 줄 그대로다. 시험은 `tests/suites/export.rs`이고 손 기준은 `fixtures/s11/suites/export/two.xml`, `two.csv`(낱개의 손 기준 `fixtures/s7/export/no-verdict.*`, `bench-end.*`를 이 절의 규칙대로 옮겨 적었다), 줄 단위는 `hbs_record::fixtures::LINES_SIM_LOST_CUT`과 `LINES_RAILS`의 행이다.

## P2-C · 계산 코드 명령 (계약 변경 P2-C, ADR 0059)

- 호스트의 몫은 「5단계 계약 39 · 코드 명령」과 「코드 명령 호스트 하나」의 길 그대로다. 더하는 것: 계산 명령의 콜백 거부(`computed_command`), 계산 출력의 대조와 시각(엔진이 받은 순간), 결과의 `detail`을 엔진에 넘김(`hbs_wire.md`의 「P2-C」, `hbs_engine.md`의 「계산 코드 명령」). 꾸러미 CALC-N1이 구현했다.
  - **콜백.** 걸린 명령이 계산 명령이면(`hbs_catalog::is_computed`) 호스트는 그 콜백을 묶지 않고 엔진에 넘기지 않으며 바로 오류 답 `rejected`, `detail` `computed_command`로 답한다(`packs/command/host.rs`). 호출은 그대로 결과를 기다린다. 엔진이 계산 명령의 콜백을 거부한 답(`hbs_engine::command::Answer::RefusedComputed`)도 같은 바이트로 쓴다(수정 회차 1, 리뷰 F6): 호스트가 먼저 보든 엔진이 보든 팩이 받는 낱말은 `computed_command`다.
  - **출력.** `packs/command/values.rs`의 `finished_on`이 계산 출력을 그 호출의 타입(`hbs_engine::command::place_in_call`, `unit_in_call`)으로 읽고(`device::computed_from_wire`), 선언의 출처가 `computed`인지 보고, 시각 `[null, now]`와 실행의 시계를 붙인다(지금 측정 아래의 출력과 같은 꼴: 엔진이 결과를 안 순간). 계산이 아닌 출력의 대조는 `Origin::at_most`로 바뀌었고 뜻은 그대로다. 장비 출처로 선언한 출력에 온 계산 출력과, 계산으로 선언한 출력에 온 장비 출처의 값은 알아듣지 못한 답이다(`values.rs`의 단위 시험 `an_output_whose_origin_is_not_its_declarations_is_not_understood`, 리뷰 F3).
  - **실패.** `failed`·`rejected`의 `detail`은 엔진에 주는 `Detail`의 `text`가 되고 `kind`는 그 결과의 철자다(`node_error`의 `cause`). `detail`이 없으면 지금처럼 `command-outcome`과 결과의 철자다.
  - **시험.** `tests/calc/`: `fixtures/s1/project`에 `calc.hbt`와 손 매니페스트의 `calc` 팩(프로그램은 손 대화록을 따르는 재생 상대)을 둔 시뮬레이션 실행(제품 자리는 손 기록이 쓴 보관 제품 폴더, `frozen_install`). 계산 명령의 콜백이 바이트 그대로 거부되고 호출이 이어져 기록이 `calc.run.jsonl`과 같음(머리의 자리 표시는 실행의 값, `calc` 팩은 이 시험이 둔 프로젝트 자리, 나머지 줄은 바이트 그대로: n 9는 판정 J132 2가 고친 계약 철자다, `hbs_wire.md`의 「손 기준의 고침」), 그리고 0 나눗셈의 비율이 그 까닭으로 오류(종료 3). 실제 `hbs-cmd-calc.exe`와 제품 자리는 CALC-N2다.
- `hbs pack test <팩 폴더>`는 팩이 `command_vectors`를 나열했으면 그 손 계산 벡터를 돌린다(`conformance.md`의 「손 계산 벡터」). 형식 벡터(「코드 명령 팩의 실행·적합성」)는 그대로 돈다. 손 계산 벡터의 줄은 사례마다 `<명령> 사례 <k> 통과` / `<command> case <k> passed`, 실패는 `<명령> 사례 <k> 실패 · <까닭>` / `<command> case <k> failed · <reason>`이고 실패가 하나라도 있으면 종료 1이다(22.4절의 `Failed`). 꾸러미 CALC-N2가 구현했다(`src/packs/command_test.rs`가 돌리고 `src/packs/command_vectors.rs`가 파일을 읽고 견준다).
  - **줄의 차례.** 형식 벡터의 줄(명령마다 하나, 매니페스트의 차례) 다음에 손 계산 벡터의 줄(사례마다 하나, 파일의 차례)이다. `<k>`는 파일 안의 사례 번호(1부터)다. 까닭은 콘솔 언어다. 출력의 값이 다르면 `출력 <이름>: 기대 <기대>, 명령의 답: <답>` / `output <name>: expected <expected>, the command answered <answer>`(값은 JSON 철자, 단위나 `as`와 함께), 결과가 다르면 `기대: done, 명령의 답: <결과>` / `expected done, the command answered <result>`, `기대: failed · <낱말>, 명령의 답: <결과>` / `expected failed · <word>, the command answered <result>`(결과는 `<결과> · <detail>`. 한국어 글은 꾸러미 UXR-L1).
  - **팩의 줄.** 마지막 사례 뒤 프로그램이 0으로 끝나지 않으면 `<팩> 손 계산 벡터 실패 · <까닭>` / `<pack> hand computation vectors failed · <reason>`이고 종료 1이다.
  - **꼴이 아닌 파일.** 아무것도 띄우지 않고 `hbs: 팩 <폴더>: 쓸 수 없음(<파일>: 손 계산 벡터: <까닭>)`, 종료 2다.
  - **형식 벡터의 인자.** 계산 명령은 그 명령의 첫 `outputs` 사례의 인자다(`conformance.md`의 「형식 벡터의 인자」).
- **제품 자리의 팩 시험(꾸러미 CALC-N2).** 코드 명령과 실행 드라이버의 시험은 허용 기록을 요구했고(`pinned_for_test`), 제품 자리의 팩은 `제품 팩은 설치 확인 표로만 확인한다`로 거부했다. 이제 제품 자리의 팩은 제품 팩 확인(`hbs_files::product_state`와 `product_digest`)이 `제품`이면 허용 기록 없이 돈다. 실행 호스트가 그 팩을 띄우는 규칙(`launch_trust`: `제품`은 기록 없이)과 같다. 아니면 아무것도 띄우지 않고 `제품 자리의 팩은 확인된 제품 팩으로만 실행한다 · <상태>` / `a pack of the product location runs only as the product's verified pack · <state>`(꾸러미 UXR-L1 앞에는 `product place`), 종료 2다. 사용자·프로젝트 자리의 규칙은 그대로다. 그래서 앱 폴더에서 `hbs pack test packs\calc`가 calc의 벡터를 돌린다.
- **제품 팩 `calc`의 자리와 프로그램.** 제품 팩 자리(4절의 `packs()`)에 `std`와 `calc`가 있다. calc의 프로그램은 그 팩이 나열한 `packs\calc\bin\hbs-cmd-calc.exe`이고 `Install`은 그 경로를 모른다(매니페스트의 `run`이 정한다, `hbs.exe` 곁에 두지 않는다). 확인은 `hbs_catalog.md`의 「제품 자리의 확인」이다. 앱 폴더에 프로그램을 놓는 것은 `runtime.md` 6.3절이다.
- **시험(CALC-N2).** `tests/calc/product.rs`(제품 자리의 calc와 실제 `hbs-cmd-calc.exe`: 형식·손 벡터 통과, 손 사례의 실패와 까닭, 선언이 바뀐 제품 calc의 거부, `calc.hbt`의 기록이 `calc.run.jsonl`), `src/packs/command_vectors.rs`의 단위 시험. 시험의 설치(`tests/support`의 `install`, `product_packs`)는 제품 자리에 std만 두고, calc를 쓰는 시험이 `calc_pack`으로 프로그램과 함께 더한다: 저장소의 `packs/calc/`에는 프로그램이 없고, 그 밖의 시험의 손 기록은 std만 이름 붙인다.

## 꾸러미 PKX: 팩 설치 UX와 zip 설치 ([ADR 0060](../adr/0060-pack-install-ux-and-zip.md))

명령줄의 개발 중 고리, 기대 다이제스트, zip 설치다. 엔진의 `pack.manage`(`src/packs/management.rs`의 `apply`)가 zip과 기대 다이제스트를 받고, 명령줄의 `pack install`은 같은 함수를 이 프로세스에서 부른다. 사용법 줄은 `사용법: hbs pack test <폴더> | enable <폴더> [--interpreter <절대 경로>] | dev <프로젝트 팩 폴더> [--interpreter <절대 경로>] | disable <팩 id> | list [<프로젝트 폴더>] | digest <폴더 또는 zip> | install <폴더 또는 zip> --expect <다이제스트>` / `Usage: hbs pack test <folder> | enable <folder> [--interpreter <absolute path>] | dev <project pack folder> [--interpreter <absolute path>] | disable <pack id> | list [<project folder>] | digest <folder or zip> | install <folder or zip> --expect <digest>`다.

| 함수 | 입력과 결과 |
|---|---|
| pack_develop | &PackEnableRequest, &Install, &StoreRoot, BufRead 입력, out, err → PackEnableCode |
| pack_digest | &PackDigestRequest { source }, out, err → PackDigestCode { Printed = 0, Errored = 2 } |
| pack_install | &PackInstallRequest { source, expected: Digest }, &Install, &StoreRoot, out, err → PackInstallCode { Installed = 0, DigestMismatch = 1, Errored = 2 } |
| pack_disable | &PackDisableRequest { id: TypeName }, &StoreRoot, out, err → PackDisableCode { Disabled = 0, NothingRecorded = 1, Errored = 2 } |

- **`pack digest <폴더 또는 zip>`.** stdout에 다이제스트 한 줄(`sha256:<16진 64자리>`)이다. 폴더면 팩 다이제스트(설치의 한도로 읽은 나열 파일의 `pack_digest`, 설치가 고정하는 값), `.zip` 파일이면 그 바이트의 SHA-256이다(쓰기를 막은 핸들로 읽는다, 한도 272 MiB). 아무것도 쓰지 않는다.
- **`pack install <폴더 또는 zip> --expect <다이제스트>`.** `--expect`는 늘 필수다(없으면 `hbs: 빠진 인자: --expect`, 2). 먼저 위의 다이제스트를 짓고 견준다. 다르면 stderr에 `hbs: 팩 <경로>: 쓸 수 없음(다이제스트 불일치: 기대 <값>, 실제 <값>)` / `hbs: Pack <path>: Unavailable (Digest mismatch: expected <value>, actual <value>)`이고 종료 1, 아무것도 쓰지 않는다. 같으면 `pack.manage`의 검사(기대 다이제스트와 함께) 뒤 그 판·해시의 설치다. stdout: `팩 <id> <판>`, `다이제스트 일치: <값>`, `받은 바이트가 이 값의 바이트라는 뜻이다. 누가 만들었는지는 말하지 않는다. 서명이 아니다.`, `설치함: <폴더>`, `상태: <상태 낱말> (설치는 허용이 아니다: hbs pack enable <폴더>)`. 설치 자리는 사용자 팩 자리의 `<id>\<판>`이고 같은 판이 있으면 거부하고 그대로 둔다(폴더 설치와 같다).
- **zip.** `pack.manage`와 `pack install`이 같은 길이다: 기대 다이제스트 필수(없으면 `쓸 수 없음(기대 다이제스트 없음)` / `Unavailable (no expected digest)`), 다이제스트 확인, 엄격한 읽기, 사용자 팩 자리의 부모 폴더 아래 준비 폴더 `.hbs-archive-<프로세스>-<n>`, 폴더 설치의 검사, 게시, 준비 폴더 지우기. 거부의 글은 `팩 아카이브 거부: <이유>` / `pack archive refused: <reason>`이다(`hbs_files.md`의 「팩 zip 설치」). zip은 검사(`inspect`)와 설치(`install`)만 받는다. 그 밖의 작업은 `아카이브는 검사하고 설치한다. 허용은 설치한 폴더에 한다` / `an archive is inspected and installed; permit the installed folder`로 거부한다. zip의 검사 답은 `folder`가 zip의 경로이고 `place`는 `input`이며, 실행 줄의 경로는 zip의 경로 뒤에 항목 이름을 붙인 꼴이다(준비 폴더는 답 전에 지워진다). 준비 폴더를 지우지 못하면 오류이고 한 일을 함께 적는다(`팩 판 설치됨 · 준비 폴더 …: 만든 것을 지우지 못함: …`).
- **폴더의 기대 다이제스트.** `pack.manage`의 `expected_digest`가 있으면 팩 다이제스트와 견준다. 다르면 위와 같은 글로 거부하고, 같으면 답의 `digest_match`가 `{ subject: pack, digest }`다. 설치의 답도 그것을 싣는다(설치한 폴더를 다시 읽을 때는 그 값으로 견주지 않는다).
- **`pack dev <프로젝트 팩 폴더>`.** `pack enable`의 줄(팩, 라이선스, 실행 선언, 인터프리터, 통신 수단, 파일, 팩 다이제스트, 다이제스트 범위 밖)에 `개발 중: <폴더> · 이 폴더의 파일이 바뀌어도 허용이 이어진다. 이 프로젝트 안에서만 유효하고 무인 실행 허가에는 쓸 수 없다`를 더하고 팩 id를 입력받는다. id가 정확히 같을 때만 `development_folder`가 그 폴더인 항목을 쓰고 `개발 중 기록: <폴더>`다. 다른 id와 EOF는 쓰지 않고 1이다(`enable`과 같은 글). 사용자 자리의 팩은 `개발 중 지정에는 프로젝트의 팩 폴더 필요`, 두 자리 밖은 `enable`과 같은 거부다(2). 개발 중 팩은 파일을 고쳐도 `개발 중`이고(`pack list <프로젝트>`), `host_only` 코드 명령의 실행 허락(`launch_trust`)을 받으며, 무인 허가의 발급은 엔진이 거부한다(`pack_not_allowed`).
- **`pack disable <팩 id>`.** 이 PC의 그 팩의 허용 기록을 모두 거둔다: 모든 판과 자리의 허용, 모든 폴더의 개발 중. 거둔 항목마다 stdout 한 줄이다: `허용 해제: <자리> <id> <판> <다이제스트>` 또는 `허용 해제: <id> <판> · 개발 중 · <폴더>`. 없으면 stderr `hbs: 팩 <id>: 이 PC에 허용 기록 없음` / `hbs: Pack <id>: no permission recorded on this PC`이고 1, 쓰기 없음.
- **시험.** `src/packs/management/tests.rs`의 `a_folders_stated_digest_is_checked_before_anything_is_written`, `an_archive_is_inspected_and_installed_only_with_its_digest_and_leaves_no_staging`, `tests/pack_commands/pkx.rs`(실제 `hbs.exe`가 부르는 함수를 사례 폴더 아래 PC 저장 뿌리로: `the_stated_digest_binds_what_is_installed_and_a_mismatch_leaves_nothing`, `development_is_recorded_only_for_a_project_pack_on_its_exact_id`, `development_survives_an_edit_and_disable_takes_every_grant_away`), `tests/fx_simcmd`의 `a_pack_in_development_runs_its_host_only_command_after_an_edit`(`pack dev` 뒤 고친 팩의 `host_only` 명령이 실제 시뮬레이터와 명령 프로세스로 돌고, 같은 바이트의 보통 허용이면 `code-host-unavailable`로 거부), `tests/stage_options`의 `pkx_forms`(꼴과 사용법 오류), `tests/binary`와 `tests/fx_cli`의 사용법 줄. 무인 허가의 거부는 `hbs_engine`의 `a_human_can_arm_a_development_device_but_cannot_issue_a_permit_for_it`이 본다.

## 꾸러미 REV-HINT: 팩 거부의 다음 할 일 (리뷰 R-11)

팩의 설치·허용·적합성 시험의 거부 가운데 사람이 고칠 수 있는 것은 이유 뒤에 다음 할 일을 붙인다: `<이유> · 다음 할 일: <할 일>` / `<reason> · Next step: <step>`. 명령줄은 앞처럼 `hbs: 팩 <경로>: 쓸 수 없음(<그 글>)` / `hbs: Pack <path>: Unavailable (<that text>)`이고, 엔진의 `pack.manage`는 같은 글을 거부의 까닭으로 낸다(팩 관리자의 「팩 작업 실패 · …」가 그것을 보인다). 글의 원천은 `src/packs/next_step.rs` 하나다(꾸러미 PKG-HINT-G가 글을 `hbs_schema::next_step`으로 옮겼다. 이 모듈은 코드가 쓰는 자리를 경로의 글로, 매니페스트의 인터프리터를 이름으로 넘긴다. 아래 「꾸러미 PKG-HINT-G」). 거부 조건, 끝 코드, 이유의 낱말은 그대로다.

- **자리.** 코드가 쓰는 자리만 적는다. 사용자 팩 자리는 `hbs.exe`가 받은 자리(`Install::user_packs`, 이 PC의 `%LOCALAPPDATA%\hbstudio\packs`의 실제 경로)의 `<id>\<판>`이고 설치가 게시하는 폴더다. 프로젝트 팩 자리는 그 폴더가 든 프로젝트(명령줄)나 고른 프로젝트(`pack.manage`의 `project`)의 `hbs_files::project_pack_place(<프로젝트>)\<id>`다. 프로젝트를 모르면 그 꼴 `<프로젝트 폴더>\.hbstudio\packs\<id>` / `<project folder>\.hbstudio\packs\<id>`로 적는다.
- **명령.** 있는 명령과 인자만 쓴다: `hbs pack digest`, `hbs pack install <폴더> --expect <다이제스트>`, `hbs pack enable`, `hbs pack dev`, `hbs pack test`. 팩이 인터프리터를 선언하면 허용 명령에 ` --interpreter <인터프리터 python의 절대 경로>` / ` --interpreter <absolute path of interpreter python>`이 붙는다(이름은 매니페스트의 `run.interpreter`, 여럿이면 `, `로). 빈칸이 든 경로는 큰따옴표로 감싼다. 허용을 대신 해 주거나 폴더를 옮기는 길은 없다.

| 거부(이유의 낱말) | 어디서 | 다음 할 일 |
|---|---|---|
| `사용자 또는 프로젝트 팩 자리에 설치된 폴더가 아님` / `Folder is outside the user and project pack locations` | `pack enable`, `pack dev`, `pack test`(실행 드라이버·코드 명령의 팩), `trust::place` | `enable`·`test`: `사용자 팩 자리에 설치(hbs pack digest <폴더>, 그 값으로 hbs pack install <폴더> --expect <다이제스트>)한 뒤 hbs pack enable <사용자 자리>\<id>\<판>, 또는 프로젝트 팩 자리 <프로젝트 자리>\<id>에 복사한 뒤 hbs pack enable <프로젝트 자리>\<id>`. `dev`: 프로젝트 쪽만(`… 복사한 뒤 hbs pack dev …`) |
| `실행 드라이버·코드 명령 적합성에는 현재 팩의 허용 기록이 필요함` / `conformance of an executable driver or a code command needs the permission record of the current pack` | `pack test`(`command_test::pinned_for_test`) | `이 PC에 지금 파일의 허용을 기록(hbs pack enable <폴더>)한 뒤 다시 hbs pack test <폴더>`, 프로젝트 자리의 팩이면 `(파일을 고치는 동안에는 hbs pack dev <폴더>)`가 붙는다 |
| `개발 중 지정에는 프로젝트의 팩 폴더 필요`, `개발 중 지정에는 현재 프로젝트의 팩 폴더 필요` | `pack dev`(사용자 자리의 팩), `pack.manage`의 `develop` | `이 폴더를 그대로 허용(hbs pack enable <폴더>)하거나, 프로젝트 팩 자리 <자리>\<id>에 복사한 뒤 hbs pack dev <자리>\<id>` |
| `인터프리터 선언에는 명시한 절대 경로 하나가 필요하고 …`, `인터프리터 선언과 명시한 절대 경로가 일치해야 함` | `pack enable`, `pack dev`, `pack.manage`의 `enable`·`develop` | 선언이 있으면 `이 팩이 선언한 인터프리터: python. 그 절대 경로와 함께 hbs pack enable <폴더> --interpreter <…>`, 없으면 `이 팩은 인터프리터를 선언하지 않는다. --interpreter 없이 hbs pack enable <폴더>`(`develop`은 `dev`) |
| `사용자 또는 프로젝트 팩 자리 필요` | `pack.manage`의 `enable`·`develop`(두 자리 밖의 폴더) | 첫 줄과 같은 글(고른 프로젝트가 없으면 프로젝트 자리는 꼴로) |
| `허용할 팩 id를 그대로 입력해야 함` | `pack.manage`의 `enable`·`develop` | `팩 id를 그대로 입력: <id>` |
| `conflicts with an installed version of the pack`(영어 한 글, `hbs_files`) | `pack install`, `pack.manage`의 `install`(폴더와 zip) | `설치된 판: <사용자 자리>\<id>\<판>. 그 폴더를 허용(hbs pack enable <그 폴더>)하거나, 바뀐 파일은 pack.toml의 version을 올려 설치` |

다음 할 일을 붙이지 않은 거부와 까닭: 제품 자리의 팩(허용 절차가 없다. 이유가 그 말이다), `사용자 팩 자리 없음`(known-folder 실패, 사람이 고칠 자리가 없다), 다이제스트 불일치와 기대 다이제스트 없음(고정 어휘. 맞는 바이트를 받는 것 말고 할 일이 없다), 아카이브의 다른 작업(이유가 이미 할 일을 말한다), `pack.manage`의 `disable`에서 두 자리 밖이나 허용 기록 없음과 `pack disable`의 `이 PC에 허용 기록 없음`(거둘 것이 없다), `pack enable`·`dev`의 확인 줄이 다름(종료 1의 줄이 거부가 아니고, 앞 줄 `허용할 팩 id를 그대로 입력: <id>`가 id를 이미 보인다), 확인하는 동안 바이트가 바뀜·표시한 id·판·해시와 다름·검사한 허용 기록이 바뀜(다시 하는 것뿐이고 이유가 그 말이다), 레지스트리의 선택 모호(`hbs pack list`의 문제 줄이 자리를 말한다), `pack test`의 정적 검사와 `test_peer` 선언 없음(팩을 고치는 일이고 이유가 자리를 말한다).

팩 관리자의 몫: 관리자는 엔진의 거부를 받아 보이므로 위의 `pack.manage` 글이 그대로 보인다. 관리자가 엔진에 보내기 전에 스스로 막는 꺼진 단추의 이유(`hbs_view_packs`의 `사용자 또는 프로젝트 팩 자리 필요`, `현재 프로젝트의 팩만 개발 중으로 지정할 수 있음`, `인터프리터 선언과 명시한 경로가 일치해야 함`, `표시한 팩 id 입력 필요`)는 이 꾸러미가 바꾸지 않았다. 꾸러미 PKG-HINT-G가 같은 다음 할 일을 붙였다(아래).

시험: `src/packs/next_step/tests.rs`(글의 꼴: 두 자리와 명령, 꼴로 적은 프로젝트 자리, `dev`에 사용자 자리 없음, 빈칸 경로의 따옴표, 인터프리터, 두 언어), `src/packs/management/tests.rs`의 `refusals_a_person_can_fix_name_the_next_step`(`pack.manage`: 두 자리 밖, `develop`, `disable`, 같은 판 다시 설치, 확인, 인터프리터), `tests/pack_commands/hint.rs`의 `a_code_driver_template_s_refusals_name_the_place_and_the_permission`(실제 `hbs.exe`의 stderr, 두 언어: 프로젝트 안의 템플릿 사본에 `pack test`, 프로젝트 팩 자리로 옮긴 사본에 `pack test`. 사용자 자리는 이 PC의 자리이고 비교는 그 경로를 가려 한다)와 `enable_and_dev_refusals_name_the_next_step`(`pack enable`·`dev`, 사례 폴더 아래 사용자 자리와 PC 저장 뿌리).

## 꾸러미 PKG-HINT-G: 다음 할 일의 글을 팩 관리자와 함께 씀 (R-11, 판정 J172)

- **원천.** 다음 할 일의 글은 `hbs_schema::next_step`(순수 크레이트)에 있다. 명령줄, 엔진의 `pack.manage`, 팩 관리자의 꺼진 단추가 이 한 원천을 쓴다(`hbs_schema.md`의 「꾸러미 PKG-HINT-G」, `hbs_view_packs.md`의 「꾸러미 PKG-HINT-G」). `src/packs/next_step.rs`는 그 글에 이 크레이트가 아는 것을 넘기는 곳이다: 팩 폴더, `Install::user_packs`의 `<id>\<판>`, `hbs_files::project_pack_place(<프로젝트>)\<id>`를 경로의 글(`Path::display`)로, 매니페스트가 선언한 인터프리터 이름을 그대로. 함수와 부르는 곳(`trust.rs`, `command_test.rs`, `management.rs`)은 그대로다.
- **바이트.** 명령줄과 `pack.manage`의 글은 한 바이트도 바뀌지 않았다. REV-HINT의 시험(`src/packs/next_step/tests.rs`의 넷, `refusals_a_person_can_fix_name_the_next_step`, `tests/pack_commands/hint.rs`)이 고치지 않고 통과한다.
- **인터프리터 이름.** `src/packs/command.rs`의 `declared_argv`가 받는 하나의 인터프리터는 `hbs_schema::next_step::INTERPRETER`(`python`)다. 글은 앞과 같다(`지원하지 않는 인터프리터 <이름>`). 팩 관리자는 검사 답의 `needs_interpreter`만 알므로 그 이름을 이 상수에서 읽는다. 엔진이 다른 인터프리터를 받게 되면 답에 선언한 이름이 실려야 한다(`hbs_wire`의 `PackInspection`).
- **시험.** `src/packs/next_step/tests.rs`의 `the_command_line_names_the_steps_of_the_table_the_pack_manager_shows`: 손으로 쓴 표 `crates/hbs_schema/src/next_step/cases.txt`의 사례 아홉(두 자리 밖의 `enable` 셋과 `dev`, 사용자 자리 팩의 `dev` 둘, 인터프리터 둘, 확인 id)을 명령줄이 넘기는 꼴(경로, `project_pack_place`, 사용자 자리의 `<id>\<판>`)로 이 크레이트의 함수에 넣고, 이유 뒤의 다음 할 일이 표의 두 언어 글과 같은지 본다. 팩 관리자의 시험이 같은 표를 읽는다.

## SLOT-C · 슬롯 시간 넘김의 글과 변환의 글 (계약 변경 SLOT-C, ADR 0067)

[ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md)의 이 크레이트 몫이다. 넘김의 글은 꾸러미 SLOT-N2, 변환의 글은 SLOT-N3이 구현한다.

- **결과 줄(7.1절)의 새 줄 2f.** 넘긴 슬롯마다(`TestResult::slot_overruns`, 기록 차례) 그 테스트의 줄(2) 바로 뒤에 `[<단계>] 슬롯 시간 넘김: <입력>:<줄> · <넘긴 양> · <늦은 것>` 한 줄이다. `<입력>:<줄>`은 `slot` 줄의 자리(정리 실패의 상세 줄과 같은 꼴), `<넘긴 양>`은 ns를 정확히 나타내는 가장 큰 시간 단위의 값(`2 ms`, `1500 us`), `<늦은 것>`은 `ux.md` 3절의 「슬롯 시간의 낱말」(`줄이 늦음`, `다음 슬롯 준비가 늦음`, `늦게 도착`, `일시 정지`)이다. 영어 출력은 `[<stage>] Slot time overrun: <input>:<line> · <amount> · <cause>`다. 판정 낱말과 종료 코드는 바뀌지 않는다: 넘김만 있는 통과 테스트는 `통과`이고 종료 0이다.
- **`hbs convert`(23절).** 글은 그대로이고 거부의 세부가 `scenario-csv.md`의 「슬롯 시간과 순서 기대, 대응표 판 4」의 셋(`직접 대기가 슬롯의 창을 채움`, `CSV는 실패 뒤에도 다음 슬롯을 돎: on fail continue를 씀`, `블록 자리의 창은 CSV 슬롯이 아님: slot으로 씀`)으로 넓어진다. `Timeout` 머리의 알림 줄(REV-CSV1)은 그대로다. 구현(꾸러미 SLOT-N3): `convert.rs`는 바뀌지 않았다(글은 `scenario_csv`의 거부 그대로다). 시험은 `tests/convert`의 `external_csv_conventions_and_a_map_of_another_pack_s_type_convert`(사실 자료의 `a2`, `b`, `c`가 이제 엄격히 바뀌어 `fixtures/s13/slot/csv/restated/external/`과 같은 바이트, 초안도 같은 바이트이고 끝 코드 0)와 `the_slot_csv_files_convert_with_the_version_4_map`(프로젝트 팩의 판 4 대응표 파일로 짝 다섯, `wait_over_window`의 두 거부 줄, 대응표 파일 둘의 선언 오류)이다.
- **내보내기(`hbs export`).** 판 3의 열과 속성은 `hbs_record.md`의 「기록 판 6」이다. 여러 기록의 내보내기는 폴더마다의 바이트 그대로다.
- **구현(SLOT-N2).** 줄 2f는 `src/output.rs`의 `slot_overrun_line`이다. `<위치>`는 정리 실패의 상세 줄과 같은 꼴 `<입력>:<줄> [<범위>]`(같은 함수 `position`)이다. `<넘긴 양>`은 `overrun_amount`: 0이 아닌 ns를 나머지 없이 나누는 가장 큰 단위(`s`, `ms`, `us`)의 값이고, 그런 단위가 없으면 `<ns> ns`다. `<늦은 것>`은 `StatusWord`의 `LinesLate`, `NextSlotNotReady`, `ArrivedLate`, `Paused`(`일시 정지`)의 글이다. `hbs run`은 슬롯이 든 계획을 다른 계획처럼 돌린다(계획기와 엔진의 단계 거부가 없어졌다).
- **시험(SLOT-N2).** `src/output.rs`의 단위 시험(넘긴 양의 단위, 줄의 꼴과 두 언어), `tests/slot_run`의 `a_test_with_a_slot_runs_to_its_end_in_the_simulator`(실제 `hbs.exe`와 시뮬레이터로 `fixtures/s13/slot/csv/d_same_slot.hbt`를 `gw`로는 통과·종료 0, `gw_late`로는 BUS_C 줄 실패·종료 1. 기록 판 6과 `slot` 줄, CSV 내보내기 판 3의 머리). 판 2의 손 기준을 견주던 내보내기 시험은 `hbs_record::fixtures::export_v3_of_v2`로 판 3의 바이트와 견준다.

## 꾸러미 REV-DBG-C: 디버거 팩의 적합성 상대 (계약 변경, ADR 0068)

[ADR 0068](../adr/0068-debugger-conformance-peer.md)의 이 크레이트 몫이다. 꾸러미 REV-DBG-N이 구현했다(절 끝의 「REV-DBG-N」). 그 전의 `hbs pack test`는 22.6절 그대로였다: `framing.kind = "rsp"`인 `test_peer`는 기술 파일로 읽혀 `적합성 상대: …`(`framing.kind`의 `word-unknown`)로 거부되고 아무것도 띄우지 않았다.

- **상대 선언의 복호.** 실행 드라이버의 `test_peer` 트리에서 `framing.kind` 하나만 먼저 본다. 글 `rsp`이면 `hbs_bench::descriptor::rsp::decode_rsp_peer`와 `hbs_plan`의 binding 검사(`hbs_bench.md` 36.3), 그 밖은 지금처럼 `decode_descriptor`와 `validate_descriptor`다. 진단은 지금과 같은 꼴(`적합성 상대: …` / `Conformance peer: …`, `적합성 상대의 타입: …` / `Conformance peer type: …`)로 내고 아무것도 띄우지 않는다(종료 2). 드라이버와 상대의 `settings`·`target` 스키마가 같은지는 두 꼴 모두 지금처럼 본다.
- **투영.** 타입 사례, 설정·target 스키마, 수치 1의 투영(22.9절)은 그대로다. RSP 상대에서는 그 위에 `[given]`의 글을 선언 타입으로 읽은 값을 열기 입력과 호출 인자로 요청에 싣는다(꼴은 REV-DBG-N이 `hbs_link.md`에 적는다). 독립 쌍둥이의 입력에 `Sim` 하나를 더한다: 가상 타깃의 메모리를 `debugger@1` 쌍둥이의 `memory` 표에 넣는 모델이다(`conformance.md`의 「독립 쌍둥이와의 견줌」). 작업 폴더의 규칙(22.9절)은 같다.
- **글.** 실행·노트·실패 줄의 꼴은 22.6절 그대로다. 가상 타깃의 목록 밖 노트, `bad_checksum`과 `no_stop_reply`의 노트와 실패 글은 `conformance.md`의 글이다(고른 언어 하나).
- **상대 없는 실행 드라이버의 거부 글(바뀜).** 지금의 글 뒤에 그 결과를 잇는다. 영어: `<driver>: no independent conformance peer declared for the executable driver; its capabilities stay Declared: arming it on a bench needs a person's approval of unverified safety for the device, and no unattended permit takes it (HB-27)`. 한국어: `<드라이버>: 실행 드라이버의 독립 적합성 상대 선언 없음. 능력 수준은 선언됨이고, 벤치에서 무장하려면 장비마다 확인하지 않은 안전을 사람이 승인해야 하며 무인 실행 허가로는 무장되지 않는다(HB-27)`. 앞 글이 그대로 머리에 있으므로 `tests/pack_commands`의 기존 시험(포함 검사)은 그대로 통과한다. 글은 드라이버 이름에서 까닭(벤더 DLL 같은 것)을 짓지 않는다: TRACE32 팩이 왜 상대가 없는지는 템플릿의 머리 주석과 `hbs_driver_t32.md`가 적는다. 종료 2, 저장소 기록 없음, 아무것도 띄우지 않음은 그대로다.
- **수용(REV-DBG-N).** 템플릿 폴더(`rsp_debugger`, 앱 폴더 꼴로 지은 `hbs-driver-gdb.exe`)에 대고 `hbs pack test`가 Base와 SafetyEof를 `자기 시뮬레이션과 일치`로 내고 실제 포트를 열지 않는다. 상대의 상태를 틀리게 선언한 사본은 쌍둥이 견줌에서 `failed`다. T32 템플릿과 상대 없는 실행 드라이버는 위 글로 거부되고 능력 수준은 `선언됨`이다.
- **지금 있는 시험.** `src/packs/testing/tests.rs`(`packs::testing::tests`): 손 기준 `fixtures/s14/debugger/`가 매니페스트·배치·벡터 복호로 읽히고, RSP 상대 복호와 binding 검사가 사례마다 그 진단을 내며(REV-DBG-N 뒤. REV-DBG-C 때는 골격이었다), 모든 RSP 프레임이 보낸 바이트의 합계를 지니는지(`hbs_bench.md` 36.4, `conformance.md`).
- **REV-DBG-N.** 구현이 정한 것이다.
  - `src/packs/testing.rs`: `rsp_framing`(`test_peer` 나무의 `framing.kind` 하나만 본다), `test_peer`(고른 복호기와 binding 검사, 진단은 `적합성 상대: …`와 `적합성 상대의 타입: …`), `peer_schemas`(두 꼴의 `settings`·`target` 스키마). RSP 상대의 채널 수는 1이다. 막힌 호출은 타입이 `timing = "blocks"`로 선언한 첫 제공 동작이다.
  - 투영: `projection::rsp_model`이 가상 타깃 선언에서 쌍둥이의 모델을 따로 짓는다(`[initial.<역할>] state = "halted"`와 주소마다 `put` 규칙 하나, [conformance.md](conformance.md)의 「구현에서 정한 것」 4). `projection::profile(types, model)`이 지은 DUT 프로필에 `sim = "conformance.sim.toml"`을 적고, 그 모델이 쌍둥이 입력 `Sim`이다. 손 기준은 `fixtures/s14/debugger/twin-memory.sim.toml`이다.
  - 상대 없는 실행 드라이버의 거부 글은 위의 새 글 그대로다.
  - 시험: `src/packs/testing/tests.rs`(`packs::testing::tests`, 일곱: 손 팩의 복호와 binding, 배치, 손 바이트 벡터, 사례의 합계, `peer-decode.cases`의 사례마다의 진단, 안전 사례, 쌍둥이 모델), `tests/pack_commands/rsp.rs`(셋: 템플릿이 Base와 SafetyEof를 `자기 시뮬레이션과 일치`로 내는지, 쓰기 주소를 읽기와 겹치게 고친 사본이 쌍둥이 견줌에서 실패하는지, TRACE32 템플릿의 거부 글과 종료 2, 기록 없음).

## 꾸러미 LOAD-10: 코드 명령 호출의 기한과 팩 프로세스의 시작 (판정 J196)

`tests/bench_run/interactive/callback_faults.rs`의 사례 셋이 한 회차에서 함께 떨어진 꼴이다(꾸러미 LOAD-9의 보고: `external command deadline elapsed`, 그 뒤 시험의 일지 대기 60 s). 제품의 동작, 기한과 상수, 계약 표면은 바꾸지 않았다.

- **원인.** 엔진은 코드 명령의 호출에 호출 기한(`CALL_DEADLINE_MS`, 5 s)을 그 시작에서부터 준다. 호스트는 그 기한 안에서 팩의 프로세스를 띄우고 인사한다(`hbs_link`의 `PackProcess::open`, `packs/command/host.rs`의 `Bound::Deadline`). 시험의 팩 프로세스는 방금 복사한 `hbs-peer.exe`(`sample.exe`)다. 일시 계측(커밋하지 않음: 재생 상대가 시작, 받은 줄, 일지 흘림의 벽시계 시각을 적고, 시험이 시작 답과 일지 줄을 본 시각을 적음)으로 보면, 시작 답에서 팩 프로세스의 `main`까지가 그 호출 시간의 거의 전부였다. 그 뒤 콜백이 장비에 닿기까지는 0.03~0.3 s, 일지 흘림(`sync_all`)은 줄마다 1~100 ms였다. 부하 아래(Idle, burner 8, `bench_run::` 전체 두 줄과 함께) 시작 답에서 팩 프로세스의 `main`까지는 중앙값 1.4 s, 90 %가 3.4 s, 99 %가 4.5 s, 가장 길게 5.3 s였다. 떨어진 사례 일곱은 모두 팩 프로세스가 5 s 안에 `main`에 이르지 못했다(시각 기록이 없다). 장비 쪽 상대의 시작은 연결 때라 이 기한 밖이다.
- **시험 쪽에서 한 것(결정적이지 않음).** `tests/bench_run/commands.rs`의 `install_pack`이 복사한 팩 실행 파일을 실행 전에 한 번 입력 없이 띄우고(`warm`: 끝 코드 0, 표준 출력과 일지가 빔), 그 일지를 지운다. 방금 쓴 실행 파일의 첫 시작이 드는 값을 기한 밖으로 옮긴다. 같은 부하에서 같은 때 견주면 팩 프로세스의 시작은 중앙값 2.0 s에서 1.3 s로, 99 %가 4.9 s에서 3.8 s로 줄었고, `callback_faults`·`commands`의 실패는 옛 것 2(사례 79)에서 0(사례 78)이 되었다. 그래도 시작 자체는 기한 안에 남는다. 더 무거운 부하에서는 떨어질 수 있다.
- **남은 것(주도 세션의 결정).** 결정적으로 고치려면 팩 프로세스의 시작과 인사를 호출 기한 밖에 두거나(예: 실행이나 무장 때 팩 프로세스를 미리 띄움), 시험이 그 시작을 기다릴 자리가 제품에 있어야 한다. 둘 다 제품의 동작이나 시험 자리의 바뀜이고, 이 꾸러미의 범위(`tests/`, `hbs_testkit`)와 지시(제품 상수·계약은 그대로)의 밖이다.

## UXR-L1 · 두 언어의 글 (꾸러미 UXR-L1, ADR 0070)

- **글.** 이 크레이트가 짓는 사람의 글은 모두 영어·한국어 짝이고 `--lang`이 하나를 고른다(`ux.md` 13.1). 한국어 글은 값 바로 뒤에 받침에 따라 꼴이 바뀌는 조사를 두지 않게 고쳐 썼다(`ux.md` 13.3. 예: `` `<역할>` 역할이 ``, `여러 팩이 함께 선언했다(<팩들>)`, `고정한 major를 낸 팩이 없다: <major>`). 영어의 수는 `text::plural`로 맞춘다(`1 digest`, `1 file`, `1 command`, `1 byte`).
- **낱말.** 용어집 7장을 따른다: `Safety plan not stored`(앞에는 `Safe plan not stored`), `product location`(앞에는 `product place`), `다이제스트`(앞에는 `해시`), `무인 실행 허가`(앞에는 `무인 허가`). 위 표와 절의 글은 이 꾸러미에서 맞췄다.
- **원문 표지(`src/presentation.rs`).** `Raw`(`Os`, `Engine`, `Device`, `Parser`)와 `raw_in(lang, source, text)`, `raw(source, text)`가 밖에서 온 글 앞에 표지 하나를 둔다: `OS raw text: ` / `운영체제 원문: `(운영체제의 글), `Engine raw text: ` / `엔진 원문: `(이름 붙은 한계의 크레이트 `hbs_engine`, `hbs_rpc`, `hbs_link`, `hbs_wire`, `hbs_record`, `hbs_run_store`, `hbs_adapter`의 글. 아직 영어 하나다), `Device raw text: ` / `장비 원문: `(장비 연결과 탐색이 받은 메시지), `Parser raw text: ` / `해석기 원문: `(TOML 해석기). 엔진 제어의 `Transport message` / `통신 원문`은 `Engine raw text` / `엔진 원문`이 되었다. `os_error_in`은 OS 코드가 없는 `std::io::Error`의 글을 시스템의 글로 보이지 않고 `No system text` / `시스템의 글 없음`이라 쓴다.
- **오류 값.** `CliError::Control { words }`, `GroupReach { detail }`, `RunOption { detail }`은 `LocalizedText`다(앞에는 `String`). 엔진 제어의 `usage` 거부가 전송에 싣는 `detail`은 영어 글이다. `hbs_files`의 `_paired` 함수와 `InstallRefusal::text`, `hbs_machine_store`의 `StoreDetail`(`text::machine_error_in`)을 받는다.
- **기계의 낱말.** `hbs pack test`의 메모리 적합성 줄 `<명령> <digest> passed · …` / `<명령> <digest> failed · <까닭>`의 `passed`와 `failed`는 줄의 정해진 꼴이라 두 언어에서 그대로다(위 「코드 명령 메모리 적합성의 까닭(E3)」). 까닭과 나머지 낱말은 콘솔 언어다.
- **시험 `tests/lang_ko/`(ACC-7.23의 명령 줄 몫).** 명령마다 거부의 길 하나를 cargo가 지은 `hbs.exe --lang ko`로 돌리고 출력에 제품이 쓴 영어 문장이 없는지 본다. `원문:` 뒤, 역따옴표·따옴표·꺾쇠 안, 발췌 줄, 경로·파일 이름·옵션과 명령 줄의 철자(`SPELLINGS`)는 문장이 아니다. 장비, 포트, 네트워크, AI 에이전트, 이 PC의 저장소에 닿기 전의 거부만 쓴다. `the_detector_finds_english_prose_and_passes_spellings_paths_and_raw_text`, `every_run_and_file_command_refuses_in_korean`, `every_pack_command_refuses_in_korean`, `the_bench_permit_engine_and_top_level_commands_refuse_in_korean`.
- **시험 `tests/language_sources/`.** 꾸러미의 열아홉 크레이트(`PAIRED`)의 제품 코드 원본에서 글 리터럴을 읽는다. `the_one_text_doors_are_the_listed_places`(ACC-7.24: 모든 크레이트의 제품 코드에서 한 글을 두 언어에 주는 문 `::same(`, `LocalizedText::from`, `translation: None`의 자리와 수가 손 목록 `DOORS`와 같다. 이 꾸러미의 크레이트에는 없다), `the_korean_texts_hold_no_english_sentence_and_follow_the_grammar`(한국어 글에 영어 문장, 합쇼체, 값 뒤의 고정 조사, 두 꼴 조사가 없다. 손 기준이 고정한 글은 `PINNED`), `no_banned_variant_stands_in_these_crates`(ACC-7.26: 용어집 7.2·7.3의 금지 꼴과 옛 원문 표지가 없다. `hbs_engine_client`의 `Engine detail` / `엔진 세부 원문`만 `BANNED_PINNED`), `each_check_finds_its_fault_in_a_hand_made_line`.
- **시험 `src/presentation.rs`.** `each_source_has_the_one_raw_marker_in_each_language`, `only_an_operating_system_error_is_shown_as_the_system_s_words`.

## UXR-L2 · 고정 어휘와 금지 이형의 원본 시험 (꾸러미 UXR-L2, ADR 0070, ACC-7.26)

- **시험 `tests/language_sources/vocabulary.rs`.** `tests/language_sources/`의 원본 읽기를 모든 크레이트에 쓴다. 짝은 쉼표 하나만 사이에 둔 글 리터럴 둘이고 앞은 한글이 없고 뒤는 한글이 있다(`label`, `UiPhrase::new`, `Phrase::new`, `human_text!`, `ui_format!`의 꼴).
  - `no_pair_retypes_a_fixed_word_with_another_half`: `hbs_schema` 밖의 제품 코드에 한쪽이 `StatusWord::ALL`의 반쪽과 같고 다른 쪽이 그 낱말의 다른 반쪽과 다른 짝이 없다(`ux.md` 3절 「선언에서 읽는다」). 선언은 시험이 `StatusWord::ALL`을 불러 읽는다. 문장 안의 낱말(첫 글자가 작은 영어)과 목록 머리의 복수(`DUT profiles` / `DUT 프로필`)는 같은 낱말이다. 다른 것을 이름하는 짝은 손 목록 `OTHER_THINGS`에 까닭과 함께 있다(`Source text` / `원문`, `Pause` / `일시 정지`, `Default` / `기본값`, `Base` / `기본`).
  - `no_banned_variant_stands_in_any_crate`: 용어집 7.2·7.3절의 금지 꼴이 모든 크레이트의 제품 리터럴에 없다. 다른 뜻으로 남는 낱말은 짝으로만 본다(`다시 실행`은 영어가 `Redo`일 때, `중앙`은 `Center`일 때, `Endpoint`는 `접속점`일 때, `Source`는 `원문`·`출처`일 때). 이 꾸러미 밖의 크레이트에 남은 것은 손 목록 `ELSEWHERE`에 까닭과 함께 있고, 없어지면 시험이 그 줄을 지우라고 한다. 옛 원문 표지는 같은 폴더의 `OLD_MARKERS`가 본다.
  - `the_banned_list_has_one_entry_per_glossary_row`: 손 목록 `ROWS`가 용어집 7.2절(첫 칸)과 7.3절(둘째 칸)의 줄과 차례대로 같다. 용어집에 줄을 더하면 이 목록에도 더한다.
  - `each_vocabulary_check_finds_its_fault_in_a_hand_made_line`: 두 검사가 손으로 쓴 원본에서 제 결함을 찾고 남길 꼴은 잡지 않는다.

## UXR-L2 · 원문 표지의 선언과 한 글 문의 수 (꾸러미 UXR-L2, ADR 0070, ACC-7.24)

- **표지의 선언(`src/presentation.rs`).** `Raw`는 이제 `hbs_schema::language::RawSource`의 다른 이름이고(`pub(crate) use … as Raw`), `raw_in(lang, source, text)`는 `RawSource::marked_in`, `raw(source, text)`는 `LocalizedText::raw_marked`다. 표지 낱말은 고정 어휘(`StatusWord`의 `OsRawText` 같은 것, `ux.md` 3절의 표)에서 오고 이 크레이트는 다시 치지 않는다. 글은 앞과 같다. 리터럴에 친 표지(`text::output`의 `결과를 쓰지 못했다`, `load_text`의 팩 자리 읽기 실패, `main.rs`의 실행 파일 경로와 사용자 팩 자리)도 선언에서 읽는다.
- **시험 `tests/language_sources/`.**
  - `the_one_text_doors_are_the_listed_places`(ACC-7.24): 손 목록 `DOORS`는 이름 붙은 한계의 `hbs_link` `command/process.rs`(`same` 둘) 하나다. 화면 쪽의 자리(`hbs_runs`, `hbs_view_run`, `hbs_workspace`)는 없앴고, 이 꾸러미의 크레이트에도 화면 쪽 크레이트에도 자리가 있으면 실패한다(`screen_side`).
  - `no_old_raw_marker_stands_in_product_code`: 옛 표지 꼴(`OLD_MARKERS`: `OS message`, `Engine detail`, `Engine text`, `parser message`, `Reader message`, `Transport message`, `Raw identity`, `엔진 세부 원문`, `TOML 해석기 원문`, `파서 원문`, `읽기 원문`, `통신 원문`, `신원 원문`)이 모든 크레이트의 제품 리터럴에 없다. 화면 쪽과 `hbs_cli`, `hbs_files`, `hbs_engine_client`의 리터럴에는 표지를 친 꼴(`원문:`, `raw text:`, `Raw text:`)도 없다. 밖은 `OLD_MARKER_OUTSIDE`의 `hbs_assist`(그 크레이트를 고치는 꾸러미의 몫, `통신 원문` / `Transport message`)다. `BANNED_PINNED`는 없어졌고 옛 표지는 `BANNED`에서 이 목록으로 옮겼다.

## P3-C2 · 호스트의 세션, 아티팩트, 비밀, 표 파일, 팩 프로세스 (계약 변경 P3-C2, ADR 0061·0062)

[ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)과 [ADR 0062](../adr/0062-secrets-and-masking.md)의 호스트(`hbs.exe`) 몫이다. 몸은 [hbs_wire.md](hbs_wire.md)의 「P3-C2」, 링크는 [hbs_link.md](hbs_link.md)의 「P3-C2」, 저장은 [hbs_run_store.md](hbs_run_store.md)의 「P3-C2」, 기록은 [hbs_record.md](hbs_record.md)의 「기록 판 7」이다. 구현은 꾸러미 P3-N4(별도 검토), 비밀 저장소와 그 사전 점검은 P3-N6(저장소의 꼴과 명령줄은 계약 P3-C4)이다.

### 팩 프로세스의 시작 (J199, 「꾸러미 LOAD-10」의 남은 것을 닫는다)

- 실행의 계획이 부르는 코드 명령 팩마다 그 프로세스를 실행을 시작할 때 띄운다: 벤치 실행은 장비 어댑터를 띄우고 장비를 연 뒤 첫 줄 전에, 대화형 벤치 세션은 실행(`run.start`)마다 그 첫 줄 전에, 시뮬레이션 실행은 시뮬레이터를 띄운 뒤 첫 줄 전에. 시작과 인사의 기한은 `hbs_link::PACK_START_DEADLINE_MS`다(`hbs_link.md`의 「P3-C2」).
- 명령 호출의 기한(`CALL_DEADLINE_MS`)은 `command.run`부터 센다. 그래서 LOAD-10의 실패(팩 프로세스의 시작이 호출 기한 안에 있었다)가 제품에서 없어진다. 시험의 `warm` 완화(`tests/bench_run/commands.rs`의 `install_pack`)를 거둘지는 P3-N4가 정하고 보고한다.
- 시작하지 못한 팩의 명령을 부르는 줄은 보내지 않는다: 그 호출은 결과 `not_sent`이고 원인은 `{kind: "pack_unavailable", text: <이유>}`다(이유는 띄우기 실패의 시스템 글, 기한, 인사의 거부). 실행은 문맥대로 이어진다(오류). 다시 띄우지 않는다.

### 표 파일의 입력 (ADR 0061 결정 7)

- **읽기.** 적재(계약 50)가 실행 입력의 파일을 모을 때 계획의 `table` 인자의 값(`'경로'`)마다 그 파일을 읽는다. 경로는 그 값을 쓴 파일의 폴더 기준이고 구분자는 `/`다(`import`의 경로 규칙과 같은 꼴, `hbs_files`의 읽기). 같은 경로는 한 번 읽는다.
- **계획의 입력.** `hbs_plan::PlanInput`에 표 파일의 목록을 더한다: 원소마다 쓴 경로, 그 경로를 쓴 파일(입력의 `files` 색인), 읽은 결과(바이트, 없음, 대소문자가 다름, UTF-8이 아님, 읽을 수 없음과 시스템 글). 결합의 `table-file-missing`, `table-file-invalid`(`hbs_plan.md`의 「P3-C1」)가 그 결과를 본다. 그 멤버의 Rust 꼴은 `hbs_plan`을 범위에 가진 꾸러미(P3-N1 또는 P3-N4)가 이 목록 안에서 정하고 보고한다.
- **기록과 다이제스트.** 머리의 `inputs`에 `table`(입력 목록에서 `listed_dut` 뒤, `type` 앞, 계획이 처음 부른 차례로 경로마다 하나), 실행 입력 다이제스트(`hbs_files.md` 29.3절)에 줄 `table <다이제스트>`(`listed_dut` 줄 뒤, `registry` 줄 앞, 같은 차례)를 더한다. 견본은 `fixtures/s15/record7/digests.txt`의 `run with a table`이다(줄 `test`, `dut`, `table`, `registry`의 다이제스트 `853a64cc…5723`. 해시한 글을 임시 파일에 써서 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 세어 같았다). 표 파일이 없는 실행의 다이제스트 글은 바이트 그대로다.
- **전송.** 표 파일은 실행 입력으로 저장되고(`store_input`, `<out>\inputs\<64 hex>`), 어댑터에는 그 저장한 파일의 절대 경로가 간다(`hbs_wire.md`의 「P3-C2」의 「표 인자」).

### 아티팩트

- 호스트는 아티팩트를 선언한 멤버(동작, 세션, 코드 명령)의 호출마다 그 요청 전에 자리를 만들고(`create_artifact_dir`), 호출이 끝나면 선언 차례로 잰다(`measure_artifact`). 잰 결과는 답과 함께 엔진에 가고 엔진이 `artifact` 줄을 쓴다. 시뮬레이터에 가는 호출에는 자리가 없고 엔진은 선언마다 `not_produced`를 쓴다.
- **드라이브의 여유와 실행의 합(수정 회차 1, 판정 J206의 결정 13).** 호스트는 아티팩트를 선언한 호출의 요청 전에, 그 호출의 선언 `max_bytes`의 합(필요한 양)이 이 실행에 남은 양(`MAX_RUN_ARTIFACT_BYTES` − 이 실행이 잰 모든 아티팩트 파일의 합, 결과와 상관없이)보다 크거나, 실행 폴더가 있는 드라이브의 여유가 필요한 양 + `ARTIFACT_DISK_RESERVE_BYTES`(1 GiB, 기록과 첨부의 몫)보다 작으면 그 호출을 보내지 않는다: 결과 `not_sent`, 원인 `{kind: "artifact_space", text: <여유, 남은 양과 필요한 양>}`. 팩이 선언 밖에 쓰는 것은 호스트가 묶지 못한다(`hbs_run_store.md`의 「P3-C2」). 디스크가 그래도 차면 지금의 「기록을 쓸 수 없음」(HB-24)의 길이다. 실행 전에 그것을 거절하는 사전 점검(계획이 부르는 호출 하나의 선언 합 가운데 가장 큰 것과 드라이브의 여유를 견줌, 거절의 종류 `artifact-space`)은 `hbs_plan`의 사전 점검 종류이고 그 크레이트를 범위에 가진 꾸러미가 더한다(P3-N6이 `secret-not-set`과 함께).

### 비밀 (ADR 0062 결정 5·7·8)

- **벤치.** 호스트는 호출 직전에 이 PC의 저장소에서 그 이름의 값을 풀어 그 호출의 인자로만 싣는다(P3-N6). 계획이 부르는 비밀 가운데 저장소에 없는 것은 사전 점검의 거절 `secret-not-set`(그 이름)이다. 머리의 `secrets`는 `{store: "read", names}`다.
- **시뮬레이션.** 저장소를 읽지 않는다. 비밀 인자는 표지로 간다. 머리의 `secrets`는 `{store: "not_read", names}`다.
- **가림.** 호스트는 실행이 지닌 값(푼 비밀, 받은 민감한 읽기의 값)을 기록 줄, 첨부 파일, 어댑터의 일지와 stderr를 옮긴 줄, 제어 통로의 몸(진행, 결과, 모니터 배치, 들여다보기), AI 스냅샷과 MCP 답에 쓰기 전에 가린다(`hbs_wire::secret::redact`). 기록 줄에서는 바꾼 수가 그 줄의 `redacted`다. 실행이 끝나면 값을 지니지 않는다(메모리에서 지우는 것까지 약속하지 않는다: 같은 프로세스의 수명 안에서만 지닌다).
- **검증.** 적합성과 호스트의 시험이 가짜 비밀 값(`EXAMPLE-…`)을 주고 기록, 일지, 결과 보고, 제어 통로의 바이트에 그 값과 그 16진 꼴이 없음을 본다(P3-N4. 적합성의 몫은 P3-C3).

### 시뮬레이터 호스트

- `hbs_simhost`가 묶음 E를 받아 `hbs_sim::World`의 세션 호출(`hbs_sim.md`의 「P3-C1」)로 옮기고 그 답과 사건을 묶음 E의 몸으로 쓴다. 가상 시간의 넓힘 V7, V8은 `hbs_wire.md`의 「P3-C2」다. 구현은 꾸러미 P3-N2S다(`hbs_sim.md`의 「P3-N2S」).
- 집계 읽기는 `device.invoke`(읽기)로 오고 `World::aggregate`의 답의 근거를 `basis`로 싣는다. 호스트는 시뮬레이션과 벤치에서 그 근거를 엔진에 넘긴다(꾸러미 P3-AGG, `link_schema::called`). 코드 명령의 콜백이 읽은 집계의 답에도 근거가 실린다. 표본을 잃은 집계의 값은 그 명령의 측정 출력의 증거가 아니다.

### 세션 메서드의 답 (11.1절의 꼴, 수정 회차 1, 판정 J206의 F4)

시뮬레이션 실행의 호스트는 이 표로 세션을 돌린다(꾸러미 P3-SES, `hbs_link::reply::session`). 세션이 든 계획의 벤치 실행은 장비를 열기 전에 사전 점검의 거절 `not-in-this-stage`다(`역할.세션`과 그 줄). 결과 줄은 「세션 끝」 행마다 `세션 끝 <핸들>(<id>): <끝 상태의 낱말>`을 채널의 끝 상태 뒤에 보인다.

호스트가 묶음 E의 답을 엔진에 줄 결과로 옮기는 표다. 오류 답, 기한, 연결의 끝, 쓰지 못한 요청의 행은 11.1절 그대로다(`AdapterRejected`, `NotSent`, `Unknown(AdapterSaidUnknown | Io | Deadline | ReplyLost)`, `PortLost`). 결과의 철자는 기록의 `resource` 줄의 `outcome`이다(`hbs_record.md`의 「기록 판 7」).

| 메서드 | 호스트가 본 것 | 결과 | 엔진이 아는 상태 |
|---|---|---|---|
| 넷 모두 | `outcome` `done`이고 아래 그 메서드의 `done` 조건 | `done` | 답의 `state` |
| 넷 모두 | `outcome` `rejected`(장비의 거절), 모르는 멤버 없음, `values` 없음 | `device_rejected` | 답의 `state` |
| 넷 모두 | `outcome` `failed`, 모르는 멤버 없음, `values` 없음 | `failed` | 답의 `state` |
| 넷 모두 | 모르는 `outcome`·`state` 철자, 모르는 멤버, 선언에 없는 필드, 타입에 맞지 않는 값, 상한보다 높은 출처, 아래 조건에 맞지 않는 `state`나 `artifacts` | `unknown`(`not_understood`, 원문) | `unknown` |
| `device.session_start` | `done` 조건: `state`가 `running`이나 `finished` | | |
| `device.session_update` | `done` 조건: `state`가 `unknown`이 아님(그사이 끝난 세션의 `finished`, `failed`, `stopped`도 받는다) | | |
| `device.session_read` | `done` 조건: `state`가 `unknown`이 아님, `running`이면 선언 필드, 그 밖이면 `values` 없음 | | |
| `device.session_stop` | `done` 조건: `state`가 `stopped`, `finished`, `failed` 가운데 하나. `artifacts`는 선언한 이름만 | | |

- 장비의 거절과 실패(`rejected`, `failed`)의 `state`는 `running`, `failed`, `unknown` 가운데 하나여야 한다(그 밖은 알아듣지 못함). 시작의 거절에 `running`이면 알아듣지 못함이다. `artifacts`는 정지의 답에만 있고, 다른 메서드의 답에 있으면 알아듣지 못함이다.
- 시작의 모든 결과에서 핸들과 저장 계획의 세션 항목이 어떻게 되는지는 `hbs_engine.md`의 「P3-C2」의 「시작의 결과」 표다.
- `device.session_event`: 모르는 상태 철자, 모르는 멤버, 이 연결이 시작하지 않은 `session_id`, 빈 `seq`는 알아듣지 못함이다. 그 세션은 `unknown`(기록의 `ended`, 결과 `unknown`, `detail.kind` `not_understood`나 `event_gap`)이다. 뒤에 고침(계약 변경 P3-C2A): 한 세션의 사건은 하나이고, 사건을 기다리는 세션의 것이 아닌 사건은 그 연결을 잃게 한다(`hbs_link.md`의 「P3-C2A」).
- `device.safe`의 `sessions`가 계획과 어긋나는 답은 11.2절의 `device.safe` 행처럼 통째로 알아듣지 못함이다(`hbs_wire.md`의 「P3-C2」의 「`sessions`의 받는 쪽」). 어느 계획에 대는지는 아래 「P3-C2A」의 SR2다.

## 꾸러미 UXR-L3: 언어 원본 시험의 넓힘

`tests/language_sources/`(ACC-7.23, 7.24, 7.26, 7.27, ADR 0070)의 손 목록과 시험이 바뀌었다.

- **면제를 지움.** `grammar::EXEMPT`에서 `hbs_assist`, `mod.rs`에서 옛 표지의 면제(`OLD_MARKER_OUTSIDE`)와 값 뒤 조사의 고정 목록(`PINNED`, `fixtures/s2/errors/boot.messages`의 판 2가 고침), `vocabulary::ELSEWHERE`에서 `hbs_machine_store`의 `pack place`와 `hbs_plan`의 `자리표시자`. 되살리면 그 시험이 실패한다.
- **표지를 선언에서 읽는 크레이트.** `reads_markers`는 원본 시험이 읽는 모든 크레이트(`grammar::checked_crates`)에서 `hbs_schema`와 `WRITES_MARKERS`(`hbs_transport`: `hbs_schema`에 의존하지 않는다)를 뺀 것이다. `the_markers_written_out_are_the_declared_words`가 `hbs_transport`의 리터럴이 선언의 표지 낱말로 시작하는지 본다. 뒤에 바뀜(꾸러미 UXR-FIN): `hbs_transport`가 선언을 읽으므로 `WRITES_MARKERS`와 이 시험은 없다(아래 절).
- **새 시험.** `product_code_makes_findings_only_in_both_languages`(제품 코드의 `Diagnostic` 리터럴과 `translation` 필드 이름, `hbs_schema.md`의 「UXR-L3」), `the_systems_text_is_bare_only_in_the_listed_views`(표지 없는 시스템의 글의 자리 `BARE_SYSTEM_TEXT_PLACES`, `hbs_workspace.md`의 「UXR-L3」), `vocabulary::each_word_of_one_form_has_it_in_every_crate`(`ONE_FORM`: `Selected` / `선택됨`, `Next steps` / `다음 단계`). 뒤에 바뀜: 첫째 시험은 꾸러미 UXR-FIN2가 지웠고(지적의 글이 비공개라 컴파일이 막는다), 둘째는 꾸러미 UXR-FIN이 `the_systems_text_is_never_bare`로 바꿨다(아래 두 절).
- **한 글 문.** 손 목록 `DOORS`는 그대로 `hbs_link` `command/process.rs`의 `same` 둘이다. 같은 경계를 gate의 API 규칙 `one-text-doors`도 본다(`tools/README.md`).

## 꾸러미 UXR-FIN: 언어 원본 시험의 손 목록

- `tests/language_sources/`: `BARE_SYSTEM_TEXT_PLACES`를 지우고 `the_systems_text_is_never_bare`로 바꿨다(지운 표지 없는 이름을 어느 크레이트도 `document_words::`로 부르지 않고, `document_words.rs`가 그 이름이나 `SystemWords`를 정의하지 않는다). `WRITES_MARKERS`와 `the_markers_written_out_are_the_declared_words`를 지웠다(`hbs_transport`가 선언을 읽는다). `only_the_listed_crates_make_findings_by_their_fields`와 손 목록 `FIELD_BOUND_TESTS`(`hbs_bench`, `hbs_catalog`, `hbs_plan`, `hbs_script`)를 더했다.

## 꾸러미 UXR-FIN2: 언어 원본 시험

- `tests/language_sources/`에서 지적을 필드로 짓는 크레이트의 손 목록 `FIELD_BOUND_TESTS`와 그 시험 둘(`only_the_listed_crates_make_findings_by_their_fields`, `product_code_makes_findings_only_in_both_languages`), 검사 함수 `findings_by_fields`, 한 글 문의 글 `translation: None`을 지웠다: 지적의 글이 비공개라 컴파일이 막는다(`hbs_schema.md`의 「꾸러미 UXR-FIN2」).
- 단수 검사(`the_english_templates_say_one_in_the_singular`, ACC-7.27)는 수 뒤의 첫 낱말만 보았기에 `{left} test files`(1에서 `1 test files`)를 놓쳤다: `test`는 복수가 아니었다. 이제 수 뒤의 낱말이 문법 낱말(`FUNCTION_WORDS`)도 동사(`NOT_PLURAL`)도 복수도 아니고 그 다음 낱말이 복수면 그 둘을 수의 명사로 본다(`1 test files`). 새로 잡힌 자리: 「찾기」 패널(고침), `hbs_cli` `text.rs`의 `unanswered`(`{count} adapter {noun}`, 1이면 `request`), `hbs_runs` `load.rs`(`Record declares attachment lines: {count}, read {}`), `hbstudio`의 알림 두 자리(고침), 1이 아닌 넷(`PLURAL_KEPT`: `hbs_cli` `bench/mod.rs` 둘, `hbs_plan` `record_lines.rs`, `hbs_simhost` `session.rs`)과 범위 밖의 결함 하나(`hbs_transport` `words.rs`의 `{stop} stop bits`, 1이면 `1 stop bits`, 주도 세션에 알림)를 `PLURAL_KEPT`에 이유와 함께 둔다. 뒤에 바뀜(꾸러미 UXR-T3): 그 결함을 고쳐 예외 줄을 지웠다.

## 꾸러미 UXR-W3H · `pack.manage`의 `template` (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 H)

`hbs_wire.md`의 「UXR-C4」의 `template`이다. 호스트는 `packs::management::apply`의 갈래 `template`이다.

- **차례.** 다른 멤버(`interpreter`, `expected`, `confirmation`, `revoke`, `expected_digest`)가 있으면 거부한다(`a template is placed with its folder and the project only` / `템플릿은 폴더와 프로젝트만으로 둔다`). 받은 `folder`를 믿지 않고 엔진이 스스로 본다: 절대 경로이고, 부모가 정확히 이 설치의 `templates\`(`Install::templates`, 실행 파일 곁)이며, 끝이 보통 이름이고, `.`이나 `..`가 없다. 아니면 `not a template folder of this installation` / `이 설치의 템플릿 폴더가 아님`. `project`가 없으면 `a project is required to place a template` / `템플릿을 두려면 프로젝트 필요`, 프로젝트 파일이 없는 폴더는 다른 작업과 같은 거부다. 폴더를 설치의 한계로 읽고(`Files::for_install_paired`, 매니페스트가 읽히지 않으면 그 이유) `Files::place_in_project`로 `<프로젝트>\.hbstudio\packs\<id>`에 둔다. 그 자리에 무엇이 있으면 그 폴더를 이름으로 든 `already in the project pack location` / `프로젝트 팩 자리에 이미 있음`이고 아무것도 쓰지 않는다. 답은 둔 폴더의 `inspect`다(같은 프로젝트로: `place` `project`, 보통 `state` `not_enabled`).
- **허용이 아니다.** 신뢰 기록을 쓰지 않는다. 허용은 `enable`의 길(사람이 친 팩 id와 확인)이다.
- **거부의 꼴.** 모두 팩의 거부(`CliError::Pack`)다: 전송에서 `invalid_request`/`bench_request_refused`와 호스트의 이유 두 언어(29절, FR-FNB-3).
- **시험.** `src/packs/management/tests.rs`의 `a_shipped_template_is_placed_in_the_project_once_and_is_not_allowed`: 템플릿 밖의 폴더, `templates\..\`를 지나는 경로, `templates\` 자체, 프로젝트 없음, 다른 멤버, 망가진 매니페스트가 거부되고 프로젝트 팩 자리가 생기지 않음, 둔 폴더의 나열 파일과 답의 자리·상태, 신뢰 기록이 비어 있음, 두 번째가 그 폴더를 든 두 언어의 거부이고 고친 파일이 그대로임.

## 꾸러미 UXR-W3I · 호스트의 `permit.manage` (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 I)

이 PC의 무인 실행 허가를 엔진 제어 통로로 나열하고 하나를 거둔다. 전송의 꼴은 `hbs_wire.md`의 「UXR-C4」와 「꾸러미 UXR-W3I」다. 발급은 지금처럼 `bench.permit`이다. 명령줄 `hbs permit revoke`는 없다(판정 UXR-W의 「UXR-C4」 6).

- **받는 곳.** `pack.manage`를 받는 연결(`bench_control`로 초기화했고 제품 뿌리의 PC 저장소가 있는 엔진 모드)에서 받는다. 그 밖은 `unsupported`다. 벤치 일꾼을 거치지 않고 제어 루프가 곧바로 답한다(`engine_control.rs`): 벤치가 연결·무장·실행 중이어도 기다리지 않고(`pack.manage`의 `busy`/`bench_connected`가 없다), 벤치의 상태, 유휴 한계, 진행 중인 실행을 바꾸지 않는다. 저장소의 쓰기는 짧은 파일 거래 하나다(`hbs_machine_store.md`의 「꾸러미 UXR-W3I」).
- **`permits::manage(&PermitAction, &StoreRoot, now) -> Result<PermitReport, PermitRefusal>`.**
  - `list`: `write::read_permits`로 허가 파일 하나를 읽어 모든 허가를 파일의 차례로 준다.
  - `revoke`: `write::revoke_permit`로 그 id의 허가 하나만 지우고, 남은 허가와 `revoked`를 준다. 다른 허가와 다른 저장 파일의 바이트는 그대로다. 만료된 허가도 거둔다.
  - 답의 `listed_utc`는 호스트가 답을 지을 때의 UTC 초(`now_utc`, `hbs permit list`와 같은 읽기)이고 원소의 `expired`는 그 순간의 엔진 규칙(`now >= expires_utc`)이다. 시계를 UTC 초로 읽지 못하면 둘 다 없다. 원소의 값은 `--format csv`의 같은 칸과 같은 사실이다: 신원은 저장된 상태의 철자이고, 장비가 보고한 신원 값과 안전 지문은 싣지 않는다.
- **거부.** 오류 답의 종류, 세부, 호스트의 이유(두 언어).
  - 파일에 없는 id(이름 꼴이 아닌 id 포함): `invalid_request`/`permit_unknown`, 이유는 실행의 허가 없음과 같은 낱말 `Permit {id} not found` / `허가 {id} 없음`. 아무것도 쓰지 않는다.
  - `permit`을 실은 `list`, `permit` 없는 `revoke`, 모르는 작업: 저장소를 읽기 전에 `invalid_request`/`bench_request_refused`와 이유(`A permit list names no permit` / `허가 목록은 허가 id를 받지 않음`, `A revoke needs the permit's id` / `거두기에 허가 id가 없음`, `Unknown permit operation {작업}` / `모르는 허가 작업 {작업}`).
  - 읽지 못하는 몸: `invalid_request`/`invalid_body`(이유 없음).
  - 저장소를 읽거나 쓰지 못함: `bench::service::control_error`의 표 그대로의 종류와 세부(`store_format`, `store_busy`, 운영체제의 글, 모르는 판), 이유는 저장소의 글(`machine_error_in`)이다. 빈 목록으로 답하지 않는다. 이 메서드의 오류 답에 이유가 붙는 것은 위의 셋(`permit_unknown`, `bench_request_refused`, 저장소)뿐이라 화면이 저장소의 오류를 가린다(`hbs_view_bench.md`의 「꾸러미 UXR-W3I」).
- **거둔 허가.** 실행을 시작할 때 엔진이 허가를 읽으므로(`bench/execute.rs`, FR-FNB-11) 거둔 id로 시작하는 무인 벤치 실행은 장비를 열기 전에 사전 점검의 `permit-missing`으로 거부된다.
- **시험.**
  - `src/permits.rs`의 `the_host_lists_the_permits_and_revokes_the_one_asked_for`(손으로 지은 저장소: 차례, 만료 여부와 그 순간, 신원 철자, 테스트 묶음, 거두기 뒤 남은 하나, 다른 저장 파일의 바이트, 없는 id의 `permit_unknown`과 허가 파일의 바이트), `the_host_refuses_what_it_cannot_do_and_says_why`(세 거부, 깨진 허가 파일의 `store_format`과 그 글).
  - `tests/bench_run/interactive/permits.rs`의 `a_revoked_permit_no_longer_starts_an_unattended_run`(실제 stdio 소유자: 나열, 없는 id의 거부, 거두기, 저장소에 없음, 그 id의 `hbs run --arm`이 `permit-missing`으로 거부되고 잠금이 없음).
  - `tests/bench_run/interactive.rs`의 `only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end`에 더한 몫: 무장한 벤치에서 발급한 허가를 같은 연결로 나열하고 거둔 뒤 벤치가 그대로 `armed`다(`bench.keep`의 관찰).

## 꾸러미 UXR-W3J · 멈춤의 이름과 멈춘 까닭 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 J)

- 엔진 모드의 `run.debug_start`가 `"values":true`를 실었으면(`inspect`와 함께만: 코덱이 거부한다) 실행 다리가 `with_values`로 들여다보기마다 엔진의 이름과 멈춘 까닭을 싣는다(`run_bridge/debug.rs`의 `inspected`). 값은 기록 줄의 꼴(`value_to_wire`, 단위를 모르는 양과 단위 값은 적힌 그대로)이고, 판정 줄은 엔진이 기록에 쓴 줄의 같은 멤버다. 청하지 않은 시작의 들여다보기에는 두 멤버가 없다(앞의 바이트).
- 철자를 짓지 못하는 값은 엔진 오류(`UnexpectedInput`)이고 빼고 보내지 않는다.
- 시험: `tests/fx_live`의 `a_second_rounds_let_is_not_reached_before_it_runs_in_that_round`(수정 회차 1: 둘째 회차의 중단점에서 그 회차의 `let`은 `empty`이고 값이 없으며 반복 변수는 `12 V`), `a_failure_halt_carries_the_names_and_the_records_verdict_when_asked`(실제 `hbs.exe engine`과 `hbs-sim.exe`: 실패의 이름 넷과 판정 줄이 기록의 줄과 같음, 청하지 않은 시작에는 두 멤버 없음, 두 실행의 기록이 같음).

## 꾸러미 UXR-W3L · 수동 읽기의 값 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 L)

- 호스트는 `"values":true`의 수동 요청이 걸린 동안 기록에 쓴 `read` 사건(`cause` `manual`, `step` 없음)의 값을 그 요청에 둔다(`bench/manual.rs`의 `Active::recorded`, 기록에 덧붙인 뒤). 그 요청의 끝 사건이 `done`이면 답의 `readings`에 싣는다(`Active::complete`). 원소는 모니터가 쓰는 같은 함수(`monitor::observed`)가 짓고 원천은 `bench`다. 장비를 다시 읽지 않는다.
- `done`이 아닌 끝(가드 거부, 장비 거부, 실패, 결과 불명, 보내지 못함)의 답과 청하지 않은 답에는 `readings`가 없다. 기록은 바뀌지 않는다.
- `values`를 실은 동사는 몸이 아니므로 다른 잘못된 몸과 같은 거부다(`invalid_request`/`invalid_body`).
- 시험: `tests/bench_run/interactive/manual.rs`의 `manual_idle_read_and_write_use_a_pinned_record_and_only_the_admitted_bytes`(둘째 읽기의 값 12 rpm이 그 기록의 `read` 사건의 값·출처·시계·구간과 같음, 첫 읽기와 동사의 답에는 없음, 손 기준의 동사 거부), `manual_exchange_refusals_timeout_driver_exit_and_control_eof_preserve_the_original_outcome`(청했지만 거부·실패·결과 불명인 읽기의 답에는 없음).

## 꾸러미 UXR-W3O · `pack.manage`의 `test`, 바뀐 파일, 허용 기록의 파일별 다이제스트 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 O)

전송의 꼴은 `hbs_wire.md`의 「UXR-C4」와 「꾸러미 UXR-W3O」다.

- **허용할 때.** `enable`과 `develop`(호스트), `hbs pack enable`과 `hbs pack dev`(명령줄)가 허용 기록에 나열 파일마다의 다이제스트를 함께 적는다(`hbs_machine_store.md`의 「꾸러미 UXR-W3O」, 1024개까지). 두 확인(`confirmation`과 화면의 확인 창, 명령줄의 id 치기)과 그 밖의 허용 조건은 그대로다.
- **바뀐 파일.** `state`가 `changed`인 검사 답에 그 허용 기록이 파일별 다이제스트를 지니면 `changes`를 싣는다: 지금의 나열 파일을 매니페스트의 차례로 견준 `modified`·`added`, 그 뒤에 나열에서 없어진 `removed`. 지니지 않으면 싣지 않는다.
- **`test`.** `packs::management::apply`의 갈래다. 다른 작업처럼 `expected`가 지금 파일의 id·판·다이제스트와 같아야 하고, 그 파일을 고정한 채로 `packs::testing`의 함수 하나(명령줄 `hbs pack test`가 부르는 것)를 돌린다. 같은 러너, 벡터, 기한, 거부, PC 저장소 기록이다. 허용을 주거나 거두지 않는다: 코드를 띄우는 팩은 그 함수가 허용 기록 없이 거부한다. 시험은 허용 기록의 인터프리터로 돌므로, 인터프리터를 선언한 팩에 다른 `interpreter`를 실은 요청은 두 경로와 함께 거부한다(수정 회차 1, F3): 돌리지 않은 실행 줄을 결과와 함께 보이지 않는다. 답은 시험 뒤의 검사 결과와 `conformance`다. 준비의 거부는 오류 답(`invalid_request`/`bench_request_refused`)이고 이유는 두 언어다. `hbs_link`가 낸 한 글의 거부는 `엔진 원문: ` 뒤에 싣는다.
- **함수의 나눔.** `packs::testing::run`이 부분마다 찾은 것을 받는 쪽에 넘긴다. 명령줄은 그것을 앞과 같은 줄로 쓰고(`print`), 호스트는 전송의 값으로 모은다(`collected`). `command_test`도 같다(`CommandFound`). 명령줄의 출력은 바뀌지 않았다.
- **스레드.** `test`는 벤치 세션의 작업자가 아니라 자기 스레드(`hbs-pack-test`)에서 돈다. 그동안 정상 차선의 다른 벤치·팩 요청은 `busy`이고, 긴급 차선(`bench.safe`, `bench.close`, `bench.recover`)은 시험을 기다리지 않는다: 시험이 안전 상태로를 늦추지 않는다. 실행 중이면 다른 팩 요청처럼 `busy`다. 멈추는 요청은 없다(ADR 0072의 「안고 가는 것」). 엔진은 그 스레드를 기다리지 않는다(수정 회차 1, L1): 제어 통로가 끝나면 도는 시험을 두고 곧바로 끝난다. 기다리면 앱의 세션이 `Ending`에 머물러 새 세션을 열지 못하고, 그동안 안전 상태로를 시작할 수 없다. 그 시험이 띄운 드라이버와 시뮬레이터는 표준 입력의 끝을 받아 스스로 끝난다(`SafeOnEof`. 그것을 무시하는 팩의 프로그램은 엔진이 죽은 때와 같이 남을 수 있다). 그렇게 끊긴 시험은 수준을 저장하지 않고, 작업 폴더 `conformance-work\<번호>`가 PC 저장소 아래에 남을 수 있다.
- **줄의 한도.** 검사 결과가 제어 응답의 한 줄(256 KiB)을 넘으면 먼저 바이트가 가장 긴 실패부터, 그다음 바뀐 파일을 끝에서부터 목록에서 빼고 그 수를 `failures_omitted`·`changes_omitted`에 더한다. 그래도 넘으면 앞처럼 거부한다.
- **글.** 정적 검사의 거부(`Static check: …`)의 레지스트리 문제는 두 언어로 짓는다(`load_text::registry_problem_in`).
- **시험.** `packs::management::tests`의 `a_changed_pack_names_the_files_changed_since_it_was_allowed`, `a_report_too_long_for_its_line_counts_the_failures_it_drops`, `packs::command_test::tests`의 `a_commands_failure_stands_in_the_control_answer`, `tests/bench_run/interactive/conformance.rs`(시험 이름은 `ahead::conformance::…`)의 `the_apps_conformance_test_finds_and_records_what_hbs_pack_test_does`(같은 손 팩을 두 길로 돌려 판정, `conformance.json`의 바이트, 실패 줄을 견준다), `a_running_conformance_test_is_busy_for_packs_and_holds_back_no_safing`, `what_the_test_cannot_run_is_refused_with_its_reason`. 수정 회차 1: 같은 파일의 `a_session_ended_during_a_conformance_test_ends_before_the_test`(L1), `the_programs_of_a_conformance_test_cut_by_the_sessions_end_end_too`(L1), `the_apps_conformance_test_opens_the_tunnel_and_nothing_else`(F2: 재생 상대가 드라이버로 받은 `device.open`의 주소와 인자), `packs::management::tests`의 `a_conformance_test_refuses_another_interpreter_than_the_permitted`(F3), `a_grant_keeps_the_digests_of_at_most_1024_files`(F4).

## 꾸러미 SIM-REAP · 끝난 프로세스를 끝나지 않았다고 말하지 않기 (계약 변경)

`hbs_rpc`의 `reap_within`은 프로세스의 종료만이 아니라 그 Job에 남은 구성원(예: 콘솔 호스트 `conhost.exe`)의 정리와 파이프의 끝까지 기다린다. 앞에는 그 셋이 한도 안에 다 오지 않으면 모두 `StillRunning`이었고, 이 크레이트는 그것을 「끝나지 않았다」, 「아직 실행 중」으로 말했다. 이제 프로세스 자신이 끝난 것은 `Unsettled`다(`hbs_rpc.md`의 「한도 있는 회수」).

| 쓰는 곳 | `Exited` | `Unsettled` | `StillRunning` |
|---|---|---|---|
| 시뮬레이션 실행(6.6절의 4) | 아무것도 쓰지 않는다 | 기록하지 않는다. 종료 코드 그대로. 8.5절의 줄 | `sim_not_exited`(앞과 같다) |
| 장비를 쥔 길(벤치 실행, 열린 벤치, 탐침, 안전화. `DriverHost::finish`) | 잠금을 푼다 | 잠금을 풀지 않고 실패다. 글은 `장비 프로세스 종료 확인 못 함: <연결>: <Reaped::said의 글>` / `Could not confirm device process termination: …` | 잠금을 풀지 않고 실패다. `<연결>: 아직 실행 중` / `still running`(앞과 같다) |
| 탐색(`bench/discovery.rs`. 잠금을 쥐지 않는다) | 0이면 성공, 아니면 그 코드(앞과 같다) | 실패다. 원인 철자가 없는 호스트의 거부(`bench_request_refused`)이고 이유는 `탐색 드라이버 종료 확인 못 함: <Reaped::said의 글>` / `Could not confirm discovery driver termination: …` | `driver_still_running`(앞과 같다) |

- **잠금.** 드라이버 프로세스와 그 Job의 구성원이 모두 끝난 것이 확인된 때(`Exited`)에만 푼다. 남은 구성원이 장비를 쥐고 있을 수 있다.
- **그대로인 것.** 종료 정책, Job의 정리, 한도의 값, 기록과 전송의 판과 낱말. 새 원인 철자는 없다.
- **시험.** 구성원의 끝을 시험이 쥐고(`hbs_testkit::hold_member`, `hbs_testkit.md` 19절) 프로세스의 종료를 먼저 기다린 뒤 한도 0으로 보므로 실제 시간에 기대지 않는다.
  - `session::reap_tests`(`src/fixtures/reap_tests.rs`, `hbs run` 전체): `a_simulator_that_exited_before_its_job_is_empty_is_no_fault`(기록이 `pass`의 것 그대로, 종료 0, 8.5절의 줄), `a_simulator_that_does_not_exit_is_still_sim_not_exited_and_runs_on`(`sim_not_exited`, 종료 2, 시뮬레이터는 살아 있다), `a_failed_wait_is_a_fault_only_when_the_simulator_was_not_seen_to_exit`.
  - `bench::reap`(`tests/bench_run/reap.rs`): `a_driver_that_exited_with_a_member_of_its_job_left_keeps_the_lock`(구성원이 없으면 같은 드라이버의 잠금이 풀린다), `a_driver_that_runs_on_is_said_to_run_and_keeps_the_lock`.
  - `bench::discovery::tests`의 `a_discovery_driver_is_said_to_run_only_when_it_was_not_seen_to_exit`.

## 꾸러미 UXR-T3 · 벤치 거부의 이유를 언어마다 제 글로

- **거부의 이유.** 장비를 쥔 길의 끝(`DriverHost::finish`)이 내는 두 거부, `장비 프로세스 종료 확인 못 함: …`과 `…, 잠금 해제: …`의 이유는 콘솔의 언어와 상관없이 영어와 한국어가 각각 제 글이다. 뒤에 붙는 작업의 실패도 같다. 앞에는 콘솔의 언어로 지은 글이 두 언어의 이유에 함께 들어갔다.
- **이름 붙은 한계: 회수의 오류.** 회수 자체가 실패한 글(`Reaped::Failed`의 세부, 실패가 붙은 `Unsettled`의 작업 이름과 세부)은 두 언어의 이유에 같은 글로 나오고 원문 표지가 없다(예: `종료 코드 0 · join IO · EXAMPLE`). `hbs_rpc`와 운영체제의 글이다. ADR 0070이 rpc의 산문을 3단계 엔진 꾸러미 뒤의 언어 꾸러미까지 이름 붙은 한계로 두었고(ACC-7.29), 표지도 그때 함께 붙인다(판정 「UXR-T3」). 탐색의 같은 글(`bench/discovery.rs`)도 그렇다.
- **그대로인 것.** 콘솔의 글, 잠금, 종료의 판정.
- **시험.** `src/bench/connection.rs`의 `an_unconfirmed_end_is_said_in_each_language_s_own_words`(남은 구성원, 도는 드라이버, 회수의 오류)와 `locks_not_released_are_said_in_each_language_s_own_words`, 실제 프로세스로는 `bench::reap`의 둘.
- **날짜.** `started_utc`와 `hbs permit list`의 날짜는 `hbs_schema::UtcTime`이 계산한다. 글과 받는 범위는 같다(`src/permits.rs`의 `an_expiry_has_a_date_only_when_the_system_time_holds_it`).

## P3-C2A · 한 채널에 동작 항목이 여럿인 안전의 답 (계약 변경 P3-C2A, ADR 0075)

[ADR 0075](../adr/0075-session-stop-safety.md)의 호스트 몫이고 11.2절의 `device.safe` 행을 넓힌다. 이 규칙(SR)의 주인은 이 절이다. 계약만 있고 구현은 어댑터와 링크의 조각이다(본문은 `hbs_link`의 `reply`). 채널은 끝점과 채널의 쌍이고, 동작 항목은 계획에서 `session_id`가 없는 항목이다.

- **SR1(어댑터의 답, 그대로).** `channels`는 실행한 계획의 동작 항목마다 원소 하나이고 계획 차례다. 한 채널에 동작 항목이 n개면 그 채널을 든 원소가 n개다(손 기준 `bench.transcript`의 `rpc:13`). 원소에는 동작의 이름이 없다.
- **SR2(대는 계획).** 호스트는 지금 그 장치를 쥔 프로세스에 보낸 `device.safe_plan` 가운데 `done`으로 답한 마지막 판(확인된 판)과, 그 뒤에 보냈고 결과가 `unknown`인 판(어댑터가 지닐 수 있는 판)에 답을 댄다. 결과가 `adapter_rejected`나 `not_sent`인 판과 앞 프로세스의 판에는 대지 않는다. 댈 판이 없으면 항목이 없는 계획 하나에 댄다.
- **SR3(알아들음).** result가 읽히고 모르는 멤버가 없으며(지금 규칙), SR2의 판 가운데 하나 P에 대해 아래 셋이 모두 서면 알아들은 것이다. 어느 판에도 서지 않으면 지금처럼 통째로 알아듣지 못함이다(`Unknown(NotUnderstood)`, 받은 result 원문, `channels`는 `[]`). `channels`의 차례는 보지 않는다.
  1. `channels`의 원소마다 그 끝점과 채널이 호스트가 연 것이다(지금 규칙. 벤치의 `reason`의 철자와 빈 `detail`의 규칙도 그대로다).
  2. 채널마다, 그 채널을 든 원소의 수 m과 P가 그 채널에 지닌 동작 항목의 수 n이 맞는다: n이 1 이하면 m은 1 이하다(지금 규칙). n이 2 이상이면 m은 0이거나 n이다.
  3. `sessions`는 P의 세션 항목마다 하나, P의 차례, 같은 `session_id`, 아는 상태 철자다. P에 세션 항목이 없으면 멤버가 없다(「P3-C2」 그대로).
- **SR4(채널의 결과).** 알아들은 답의 원소는 응답의 순서 그대로 모두 엔진에 간다: 호스트는 고르지도 접지도 않는다. 한 채널의 결과는 엔진이 답을 받는 자리에서 가장 나쁜 원소로 정한다(`hbs_engine.md`의 「P3-C2A」). 나쁜 차례는 「`commanded` 거짓이고 `reason` 있음」, 「거짓이고 없음」, 「참이고 있음」, 「참」이고, 같으면 답에서 먼저 선 것이다. 그래서 채널의 `commanded`가 참인 것은 그 채널의 모든 원소가 참일 때뿐이다.

| 한 채널에 동작 항목이 둘인 계획의 답 | 결과 |
|---|---|
| 둘 다 함(원소 둘, 모두 참) | 알아들음. 그 채널 `commanded` 참 |
| 하나만 함(원소 둘, 하나가 거짓) | 알아들음. 그 채널 `commanded` 거짓과 그 원소의 까닭 |
| 하나가 빠짐(원소 하나), 지어낸 되풀이(원소 셋) | 통째로 알아듣지 못함 |
| 차례가 다름(다른 채널의 원소가 사이에 섬, 두 원소의 자리가 바뀜) | 알아들음. 결과는 같다 |
| 그 채널을 들지 않음 | 알아들음. 지금처럼 답이 말하지 않은 채널이다 |

- **앞 글과 다른 곳.** 11.2절의 「끝점과 채널마다 정확히 한 번」은 한 채널에 동작 항목이 하나 이하인 계획에서 그대로이고, 둘 이상인 계획에서는 SR3의 2가 대신한다: 그 계획의 정직한 답이 언제나 알아듣지 못함이었다. 세션이 없어도 안전 위치의 동작과 다른 놓는 동작이 한 채널에 선 계획(`hbs_engine.md`의 FR-FNA-7)이 그렇고, 그 안전 결과가 `unknown`에서 그 채널의 나쁜 쪽으로 바뀐다(ADR 0075의 「앞 동작의 바뀜」).
- **손 사례.** `fixtures/s15/bundle_e/safe-reply.cases`(사례 스물일곱). 알아들음은 호스트의 시험이, 채널의 결과는 엔진의 시험이 옮긴다.
- 세션 요청의 답(앞질린 시작과 갱신의 `not_sent`, 안전 뒤의 정지)은 `hbs_adapter.md`의 「P3-C2A」, 세션 사건의 받기와 `session_budget`은 `hbs_link.md`의 「P3-C2A」다.

## 꾸러미 PY1 · 파이썬과 CSV 테스트의 검사와 실행 ([ADR 0076](../adr/0076-python-command-sets-and-csv-runs.md))

- **입구.** `hbs check`와 `hbs run --simulated`가 `.py`나 `.csv` 하나를 받는다. 둘 이상이거나 `.hbt`와 섞으면 종료 코드 2로 거부한다. `--bench`와 앱이 조작하는 실행도 이유와 함께 거부한다.
- **프로세스.** 신뢰 기록의 인터프리터로 제품의 `src/packs/program/runner.py`를 `-c` 인자 하나로 띄운다(`-X utf8 -u -B -I`). 테스트의 글은 전송으로 간다. 명령어셋이 여럿이면 인터프리터가 하나여야 한다.
- **허용.** 서명과 CSV의 검사는 허용 없이 된다. 파이썬 파일의 문법과 두 형식의 실행에는 명령어셋의 허용이 있어야 한다. 없으면 아무 코드도 돌지 않는다.
- **끝.** 다음 줄을 청할 때까지 실제 시간 5000 ms를 넘기면 프로세스를 끝낸다. 노드 오류의 종류는 `test_raised`, `test_process`, `test_not_answering`, `line_refused`다. 프로세스를 끝냈거나 죽었으면 다음 테스트는 새 프로세스에서 돈다.
- **시험.** `tests/python_tests`가 `hbs_testkit`의 재생 상대를 인터프리터 자리에 두고 본다. 진짜 파이썬의 `runner.py`는 자동 시험이 보지 않는다.

# 접점 21 (명령줄 부분): `hbs run … --simulated`, 엔진 호스트, 결과 줄 (`hbs_cli`)

계약 21의 설명 문서 가운데 명령줄 부분(`hbs_cli`)이다. 엔진의 경계, 가드, `CheckedCall`은 같은 계약의 엔진 부분 [`hbs_engine.md`](hbs_engine.md)가 적는다. 코드는 `crates/hbs_cli/`에 있다. 이 크레이트에는 fixture 모듈이 없다.

- 크레이트: `hbs_cli`. 실행 파일 계층이다. 라이브러리 하나와 실행 파일 `hbs`(`hbs.exe`) 하나. 순수 크레이트 전부(`hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record`, `hbs_engine`)와 `hbs_rpc`, `hbs_wire`, `hbs_files`, `hbs_run_store`, 외부 크레이트 `futures`(`executor` 없이)에 의존한다. 시험에서만 `hbs_testkit`과 `hbs_record`의 fixture를 쓴다.
- 하는 일: 명령줄을 읽고, 저장된 입력 파일을 경로로 받아 바이트를 스스로 읽고 다이제스트를 계산하고(입력을 넘기는 규칙, 설계 7장, I9, HB-20), 계획을 짓고, 실행 폴더에 입력과 기록을 쓰고, `hbs-sim.exe`를 띄워 엔진을 몰고, 기록을 다시 읽어 접은 결과를 보이고, 그 결과의 종료 코드로 끝난다.
- 하지 않는 일: 판정하지 않는다(엔진). 기록을 접는 규칙을 갖지 않는다(`hbs_record::fold`, `exit_code`). 전송 필드 이름을 모른다(`hbs_wire`). 환경 변수와 설정을 읽지 않는다. 옆의 `hbs-sim.exe` 말고는 아무것도 띄우지 않고, 띄운 것을 죽이지 않는다.
- 사용자가 보는 글: `hbs run`이 보일 수 있는 모든 사용법, 적재, 복호, 저장 오류의 한국어 글은 이 문서의 8절이 가진다(꾸러미 S1-C 결정 6절 5번과 23번). `hbs fmt`의 글은 8.1절과 19.8절이 가진다. 아래 크레이트의 오류 열거에는 `Display`가 없고, CLI가 오류 값을 8절의 표에 대응시킨다. 그 밖의 어디도 오류 값을 사용자에게 출력하지 않는다.
- 상태: 구현되었다(구현 꾸러미 S1-15, ACC-1.6. 별도 검토 뒤 수정 회차 하나). 2절의 표면은 모두 3~11절과 19절대로 동작한다. "이 단계에 없음"을 돌려주는 갈래는 없다.
- 계약 50: 2단계의 명령줄과 적재의 계약이다(꾸러미 S2-C 결정 2절, 계획의 "contract 48"). 이 문서에는 지금 그 가운데 `hbs fmt`의 절(19절)만 있고, 구현 꾸러미 S2-N5가 그것을 구현했다(19.6절). 나머지(`check`, `plan`, 테스트 파일 여럿, `--test`, `--tag`, 팩을 찾는 적재)는 계약 행 i3(꾸러미 S2-C3)이 쓴다.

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
| 19절 `hbs fmt`: 꼴, 저장 규칙, `--check`, 종료 코드, 거절된 파일의 진단, 표준 표기를 바꾸는 선택이 없음, S2-N5의 수용 | 꾸러미 S2-C 계획 1.1절, 4절의 계약 48(결정 2절의 계약 50), 5절, 7.2절의 S2-N5, 부록 A 5절. 설계 6.3절 "표준 표기", 7장 "명령줄". `requirements.md` HBT-12, ACC-2.1. `quality-rules.md` ER-7, ST-8, WU-4 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 18절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 19절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Digest`는 `hbs_schema`, `RunTarget`과 `EngineError`는 `hbs_engine`, `ExitCode`와 `FoldError`는 `hbs_record`, `TextError`는 `hbs_text`, `InputError`와 `TomlError`는 `hbs_files`, `RegistryError`는 `hbs_catalog`, `StoreError`는 `hbs_run_store`의 것이다.

```rust
pub struct InputRef { pub path: PathBuf, pub expected: Option<Digest> }
pub struct RunRequest { pub tests: Vec<InputRef>, pub dut: InputRef, pub target: RunTarget, pub out: PathBuf }
#[non_exhaustive] pub enum Command { Run(RunRequest), Fmt(FmtRequest) }
pub enum UsageError { NotUnicode { argument: OsString }, Unknown { argument: OsString }, Missing { option: &'static str },
    Repeated { option: &'static str }, NotSupportedYet { option: &'static str }, NotHbt { argument: OsString } }
pub fn parse_args(args: &[OsString]) -> Result<Command, UsageError>;
// FmtRequest, FmtCode, fmt: 19.1절

pub struct Install { /* 비공개 */ }
impl Install {
    pub fn beside(executable: &Path) -> Install;                                    // OD-7의 배치. 생성자는 이것뿐
    pub fn sim_host(&self) -> &Path;
    pub fn type_files(&self) -> &[PathBuf];
}

pub struct HostLimits { pub sim_reply: Duration, pub reap: Duration }               // + Copy
impl HostLimits { pub const PRODUCT: HostLimits; }                                  // 5절
pub const CALL_DEADLINE_MS: u64;                                                    // 5절

pub enum CliError { TestCount { count: usize }, NotUnicode { path: PathBuf }, OutPath { path: PathBuf, detail: String },
    Input(InputError), Text { path: PathBuf, error: TextError }, Toml { path: PathBuf, error: TomlError },
    Decode { path: PathBuf }, Registry(RegistryError), Store(StoreError), Engine(EngineError), Fold(FoldError),
    Output { detail: String, code: ExitCode } }
impl CliError { pub fn exit_code(&self) -> ExitCode; }                              // 6.2절

pub fn run(request: &RunRequest, install: &Install, limits: &HostLimits, tool_version: &str,
    out: &mut dyn Write, err: &mut dyn Write) -> Result<ExitCode, CliError>;
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `InputRef` | 저장된 입력 파일 하나: 경로와, 호출자가 알면 그 바이트가 가져야 할 다이제스트 | `expected`가 있으면 엔진 프로세스가 읽은 바이트와 대조한다(`hbs_files::read_input`). 명령줄에서 온 요청은 언제나 `None`이다(3절) |
| `RunRequest` | `hbs run` 한 번 | 1단계는 `tests`가 정확히 하나다(아니면 `TestCount`). `target`은 `RunTarget::Simulated`뿐이다 |
| `Command` | `hbs.exe`의 명령 | `run`과 `fmt`(19절)다. `#[non_exhaustive]`: 뒤 계약(OD-42)이 넓힌다 |
| `UsageError` | 인자가 이 단계의 명령이 아니다 | `option`의 철자는 3.3절과 19.1절의 것이다. 유니코드가 아닌 인자는 `NotUnicode`다. `NotHbt`는 `fmt`의 것이다(19.1절). 사용자 글은 8.1절 |
| `Install` | `hbs.exe` 옆의 `hbs-sim.exe`와 std 팩 | 4절. 경로를 지을 뿐 있는지 보지 않는다 |
| `HostLimits` | 시뮬레이터의 생존만 묶는 실제 시간 한도 | 시험 시간과 상관없다(시험 시간은 가상이다). 시험은 짧은 한도를 줄 수 있다 |
| `CALL_DEADLINE_MS` | 엔진이 모든 호출에 붙이는 `deadline_ms` | 기준 대화록이 고정한다 |
| `CliError` | `run`이 접은 결과를 보이지 못하고 멈춘 까닭 | `run`은 이것을 돌려주기 전에 그 메시지(8절)를 `err`에 이미 썼다. 호출자는 `exit_code`로 종료 코드만 얻는다. `Output`만은 기록을 다시 읽어 접은 뒤의 오류이고 그 fold의 종료 코드(`code`)를 지닌다 |

- 이 크레이트의 타입에는 `Display`가 없다. 사용자가 보는 글은 8절과 19.8절의 표다. 실행 파일이 쓰는 글(8.1절의 글과 사용법 줄 둘(3.1절, 19.1절), 8.5절의 "실행 파일 경로를 모름")은 `src/main.rs`가, `run`과 `fmt`가 쓰는 글은 `src/text.rs`가 짓는다. 시험이 표의 행마다 사례로 견준다(16절).
- `CliError::Text`와 `CliError::Toml`은 계획의 `Text(TextError)`, `Toml(TomlError)`에 경로를 더한 것이다. `TestCount`, `NotUnicode`, `OutPath`, `Registry`, `Engine`, `Fold`, `Output`은 계획에 없던 갈래다(18절 1, 8, 17).
- `UsageError::NotUnicode`는 계획에 없던 갈래다(18절 17).
- `Install`에 접근자 둘(`sim_host`, `type_files`)을 더했다. 배치를 시험할 길이 필요했다(18절 2).

### 2.1 실행 파일 (`src/main.rs`)

1. 인자는 `std::env::args_os()`에서 프로그램 이름을 뺀 것이다. `parse_args`가 `Err(e)`면 8.1절의 메시지와 사용법 줄을 stderr에 쓰고 종료 코드 2다. `Ok(Command::Fmt(request))`면 설치를 찾지 않고 `fmt(&request, stdout, stderr)`를 부르고 그 코드의 수로 끝난다(19.3절). 아래 2~4는 `run`의 것이다.
2. `std::env::current_exe()`로 자기 경로를 얻어 `Install::beside`에 준다. 실패하면 8.5절의 메시지를 stderr에 쓰고 종료 코드 2다. 다른 길로 배치를 찾지 않는다.
3. `run(&request, &install, &HostLimits::PRODUCT, <빌드의 판>, stdout, stderr)`. `<빌드의 판>`은 `hbs_cli` 패키지의 판(`CARGO_PKG_VERSION`, 컴파일할 때 정해진다)이다.
4. `Ok(code)`면 `code`의 수(0~4)로, `Err(e)`면 `e.exit_code()`의 수로 끝난다. `Err(e)`의 메시지는 `run`이 이미 썼으므로 다시 쓰지 않는다.
5. 콘솔 제어 처리기, 신호 처리, 재시도는 없다(콘솔 제어는 계약 32).

## 3. 명령줄

### 3.1 꼴

```
hbs run <test.hbt> --dut <file.dut.toml> --simulated --out <folder>
```

첫 인자가 `fmt`가 아닌 사용법 오류의 사용법 줄(8.1절의 메시지 뒤에 쓴다)은 정확히 이것이다. `fmt`의 줄은 19.1절이다.

```
사용법: hbs run <test.hbt> --dut <file.dut.toml> --simulated --out <folder>
```

### 3.2 이 단계가 받는 것

- `run`: 테스트 파일 정확히 하나, `--dut`, `--simulated`, `--out`. 넷 다 있어야 한다. 순서는 자유다.
- `fmt`: 19절(구현 꾸러미 S2-N5).
- 설계 7장의 다른 명령(`check`, `plan`, `pack`, `probe`, `safe`, `engine`)과 선택(`--bench`, `--arm`, `--test`, `--tag`, `--image`, `--require`)은 뒤 계약의 것이다(OD-42). 이름으로 알아보고 `NotSupportedYet`으로 거부한다. 모르는 인자로 다루지 않는다.
- 테스트 파일 여럿은 설계의 꼴이지만 1단계에 없다. 둘째 테스트 파일은 `NotSupportedYet`이다.

### 3.3 `parse_args`의 규칙

인자는 왼쪽부터 하나씩 읽고 첫 오류에서 멈춘다. 유니코드가 아닌 인자(Windows에서 짝 없는 서로게이트가 든 `OsString`)는 그 자리가 무엇이든(명령, 선택, 값, 경로) `NotUnicode { argument: <그 인자> }`다. 그래서 아래 표가 읽는 인자는 모두 글이다.

`args`의 첫 인자가 명령이다.

| 첫 인자 | 결과 |
|---|---|
| 없음 | `Missing { option: "<command>" }`(`run`과 `fmt` 둘이 명령이므로 어느 하나를 대지 않는다. 19.7절의 17) |
| `run` | 아래 표로 나머지를 읽는다 |
| `fmt` | 19.1절의 표로 나머지를 읽는다(구현 꾸러미 S2-N5, 19.6절) |
| `check`, `plan`, `pack`, `probe`, `safe`, `engine` | `NotSupportedYet { option: <그 글> }` |
| 그 밖 | `Unknown { argument: <그 인자> }` |

`run` 뒤의 인자는 왼쪽부터 읽고 첫 오류에서 멈춘다.

| 인자 | 결과 |
|---|---|
| `--dut`, `--out` | 다음 인자가 그 값이다(무엇이든 그대로: `-`로 시작해도 값이다). 다음 인자가 없거나 빈 글이면 `Missing { option: "--dut" }`(`"--out"`). 두 번째면 `Repeated { option }` |
| `--simulated` | 대상 `RunTarget::Simulated`. 두 번째면 `Repeated { option: "--simulated" }` |
| `--bench`, `--arm`, `--test`, `--tag`, `--image`, `--require` | `NotSupportedYet { option: <그 글> }`. 값은 읽지 않는다 |
| `-`로 시작하는 그 밖의 인자(`--dut=x`, `-h`, `--` 포함), 빈 글 | `Unknown { argument }` |
| 그 밖 | 테스트 파일의 경로. 두 번째면 `NotSupportedYet { option: "<test.hbt>" }` |

다 읽은 뒤 이 순서로 빠진 것을 본다: 테스트 파일(`Missing { option: "<test.hbt>" }`), `--dut`, `--simulated`, `--out`.

- 경로 인자는 받은 글 그대로 `PathBuf`가 된다. 정규화, 대소문자 바꿈, 따옴표 풀기가 없다. 한글과 공백이 든 경로가 동작한다(WU-4). 기록 머리의 `inputs[].path`(`hbs_record::InputRef::path`, 글)는 그 글 그대로다(6.3절). 유니코드가 아닌 경로는 손실 없이 글로 담을 수 없으므로 위의 `NotUnicode`로 거부하고, 다른 글(U+FFFD로 바꾼 글 같은 것)로 바꿔 담지 않는다.
- 결과는 `Command::Run(RunRequest { tests: vec![InputRef { path: <테스트>, expected: None }], dut: InputRef { path: <dut>, expected: None }, target: RunTarget::Simulated, out: <out> })`다.
- 명령줄에는 다이제스트를 주는 선택이 없다. `InputRef::expected`는 다른 호출자(GUI의 엔진 모드, 3단계)를 위한 것이다.
- 파일을 읽지 않고, 환경 변수를 읽지 않고, 있는지 보지 않는다.

## 4. 설치 배치 (OD-7)

`Install::beside(executable)`은 `executable`(실행 중인 `hbs.exe`의 경로)의 파일 이름을 바꿔 짓는다.

| 접근자 | 경로 |
|---|---|
| `sim_host()` | `<폴더>\hbs-sim.exe` |
| `type_files()` | `[<폴더>\packs\std\types\supply.type.toml]` |

- `<폴더>`는 `executable`의 부모다. 경로를 지을 뿐이고 있는지 보지 않는다. 없는 파일은 그것을 읽거나 띄우는 자리(6.1절의 4와 10)가 알린다.
- PATH 탐색, 선택, 환경 변수, 다른 폴더는 없다. 시험은 한글과 공백이 든 임시 폴더에 이 배치를 짓는다(ACC-1.6).
- 타입 파일 목록은 고정 상수다. 팩 매니페스트를 들이는 계약(23, 24)이 그것을 매니페스트로 바꾼다(`hbs_catalog.md` 8절). 목록의 순서가 적재 순서이고 머리의 `inputs`와 `hbs-sim.exe`의 인자 순서다.
- 이 저장소의 `packs/std/`가 같은 상대 자리에 그 파일을 가진다(시험 `install`).

## 5. 한도와 기한 (OD-40, ST-3)

| 상수 | 값 | 이유 |
|---|---|---|
| `CALL_DEADLINE_MS` | 5000 | 모든 요청의 `deadline_ms`다(`hbs_wire.md` 7절). 1단계 쌍둥이는 기다리지 않으므로 넉넉하고, 기한을 지키는 어댑터는 사람이 포기하기 전에 걸린 호출을 알린다 |
| `HostLimits::PRODUCT.sim_reply` | 10 s | 응답 하나를 기다리는 한도. 호출 기한보다 크다: 기한을 지키는 어댑터가 먼저 답한다. 쌍둥이는 곧바로 답하므로 고장 나거나 멈춘 시뮬레이터만 여기에 닿는다. `sim.advance` 하나가 지나는 활성화 시각의 수에도 상한이 있어 그 답도 곧바로 온다: 넘으면 쌍둥이가 거부하고 시뮬레이터는 오류 `rejected`로 답한다(`hbs_sim.md` 6.3절, 22절) |
| `HostLimits::PRODUCT.reap` | 5 s | `shutdown`과 입력 끝 뒤에 시뮬레이터가 스스로 끝나기를 기다리는 한도. 시뮬레이터는 장비를 쥐지 않으므로 넘어도 위험한 것이 남지 않고, 호스트는 끝없이 기다리는 대신 그렇다고 적는다(`sim_not_exited`) |

- 한도는 실제 시간(`hbs_rpc::wait_until`, `Connection::reap_within`)이고 시뮬레이터의 생존만 본다. 시험 시간은 가상 시간이다. 호스트는 시험 시간만큼 자지 않는다(계획 3.12절 규칙 5).
- 모든 요청(`initialize`, `device.open`, `device.safe_plan`, `device.invoke`, `device.safe`, `sim.advance`, `device.close`, `shutdown`)의 응답을 `sim_reply`까지 기다린다. 요청은 하나씩 쓴다: 요청 하나를 쓰고 그 응답이나 한도까지 기다린 뒤 다음을 쓴다. 시뮬레이터의 받는 쪽은 답보다 앞서 쓴 요청을 많아야 `EVENT_CAPACITY`개 받으므로(`hbs_sim.md` 20절) 이 차례에 기댄다.
- 한도 안에 응답이 없는 요청은 걸린 채로 남고 다시 보내지 않는다. 그 뒤 그 연결에는 어떤 요청도 쓰지 않는다(6.6절).
- 시작도 같은 한도로 기다린다: `connect_device`의 future와 `initialize`의 응답이다(`hbs_rpc.md`: 엔진 호스트는 기한 없이 기다리지 않는다). 지나면 시뮬레이터가 그 한도 안에 섬기기 시작하지 않은 것이고 `fault` `launch_failed`, 자세한 것 `{kind: deadline}`이다(6.1절의 10, 11).
- 선택, 설정, 환경 변수로 바뀌지 않는다. `run`의 인자로 받는 것은 시험이 짧은 한도로 멈춤을 볼 수 있게 하려는 것이다(TS-14).

## 6. 실행 (`run`)

### 6.1 순서

| # | 하는 일 | 실패 |
|---|---|---|
| 0 | `request.tests`가 하나인지 본다. 요청의 경로(`tests`, `dut`, `out`)와 설치의 경로(`sim_host()`, `type_files()`)가 유니코드인지 그 순서로 본다. `out`을 `std::path::absolute`로 절대 경로로 만든다(파일 시스템을 보지 않는다) | 하나가 아님: `TestCount`. 유니코드가 아닌 경로: `NotUnicode { path: <첫 것> }`. 절대 경로를 못 지음: `OutPath { path: out, detail }`. 셋 다 사용법 오류처럼 종료 2이고 실행 폴더도 기록도 없다 |
| 1 | 테스트 파일: `read_input(path, expected)`, `TextDocument::parse`, `hbs_script::parse` | `Input`, `Text`. 스크립트의 진단은 실패가 아니다(6번이 계획의 진단으로 보인다) |
| 2 | DUT 프로필: `profile_name_of(path)`, `read_input(path, expected)`, `parse_toml`, `decode_dut_profile(tree, UnitTable::product(), Some(이름))` | `Input`(이름 규칙은 8.2절의 둘째 행), `Toml`, `Decode`(값이 `None`) |
| 3 | 모델: 프로필의 `sim`이 있으면 `resolve_sibling(프로필 경로, sim의 글)`, `read_input(경로, None)`, `parse_toml`, `decode_sim_model`. 없으면 모델이 없다("DUT 모델 없음") | `Input`(경로 규칙은 8.2절의 셋째 행), `Toml`, `Decode` |
| 4 | 타입: `install.type_files()`마다 `read_input(경로, None)`, `parse_toml`, `decode_type`. 그다음 `Registry::new(타입들, UnitTable::product())` | `Input`, `Toml`, `Decode`, `Registry` |
| 5 | `registry_digest`(타입마다 타입 id와 파일 다이제스트), `run_input_digest`(테스트, 프로필, 모델, 레지스트리) | 없다 |
| 6 | `hbs_plan::build`(문서, 스크립트, 테스트 파일의 다이제스트, 레지스트리, 프로필), 모든 진단을 `err`에(7.3절), `into_runnable` | 없다. 거부는 8번이다 |
| 7 | 실행 폴더: `started_utc`(지금의 UTC, `YYYYMMDDThhmmssZ`)와 실행 id(`00000001`부터, `Exists`면 하나 큰 수, 많아야 16번)로 `create_run(out, …, RunTarget::Simulated.source())`. 입력을 `store_input`으로 저장한다(테스트, 프로필, 모델, 타입 순서). 머리를 쓴다(6.3절) | `Store` |
| 8 | 계획이 거부되면(`into_runnable`이 `Err`): `refused` 줄과 꼬리. 자식을 띄우지 않는다. 8.5절의 거부 줄을 `err`에. 14번으로 | `Store` |
| 9 | 테스트가 없으면: 꼬리. 자식을 띄우지 않는다. 8.5절의 "테스트 없음" 줄을 `err`에. 14번으로 | `Store` |
| 10 | `hbs-sim.exe`를 띄운다(6.4절). `connect_device`의 future를 `limits.sim_reply`까지 기다린다(5절) | `fault` `launch_failed`(띄우기 오류 `{kind: launch, text}`, 한도 `{kind: deadline}`), 꼬리, 14번으로 |
| 11 | `initialize`, 계획의 역할마다 `device.open`(계획의 역할 순서) | `initialize`의 한도: `fault` `launch_failed` `{kind: deadline}`(5절). 그 밖: `fault` `handshake_failed`나 `open_failed`(11.2절). 어느 것이든 13번으로 |
| 12 | `Engine::new(돌 수 있는 계획, 레지스트리, 프로필, RunConfig { target, call_deadline_ms: CALL_DEADLINE_MS })`, `Input::Started { now: 0, opened }`, 그다음 효과를 차례로 한다(6.5절). `Record`마다 `append` | `Engine`, `Store` |
| 13 | 끝내기(6.6절). 그다음 꼬리 | `Store` |
| 14 | `read_run(실행 폴더)`, `fold`, 결과 줄을 `out`에(7.1절). `exit_code(결과)`를 돌려준다 | `Store`, `Fold`, `Output` |

- 0~6의 실패는 실행 폴더를 만들지 않는다. 그때까지 읽은 파일의 진단(7.3절. 0번에서는 없다)을 쓰고, 그 뒤에 8절의 메시지 한 줄(또는 발췌 줄과 함께 두 줄)을 쓴다.
- 7번에서 `create_run`이 실패하면 8.3절의 저장 오류 줄만 쓴다. 호스트는 실행 폴더를 받지 못했으므로 "기록이 미완이다" 줄이 없다. `run.jsonl`을 만들지 못한 실패는 빈 실행 폴더를 남기고(`hbs_run_store.md` 3절), 같은 `out`에서 같은 초에 시작한 다음 실행은 다음 id를 쓴다.
- 7번 뒤의 `Store` 실패와 `Engine` 실패는 실행을 멈춘다. 기록에는 더 쓰지 않는다(꼬리가 없으므로 미완이다). 자식이 돌고 있으면 호스트는 할 수 있는 만큼 시뮬레이터를 안전하게 하고 끝낸다: 연 역할마다(연 순서) `device.safe`, 그다음 연 역할마다 `device.close`, 그다음 `shutdown`, stdin 닫기, `reap_within`.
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
- 정리 실패는 판정도 종료 코드도 바꾸지 않는다(OD-14). 결과 줄에 보인다(7.1절).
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
| `inputs` | 테스트(`test`), 프로필(`dut`), 모델(`sim`, 있을 때), 타입 파일(`type`, 적재 순서). 경로는 테스트와 프로필은 요청에 준 그대로, 모델은 `resolve_sibling`의 결과, 타입은 `Install`의 경로. 기준과 견줄 때 가린다 |
| `roles` | 계획의 역할 순서로 역할, 타입 id, 원천 `simulated`, 드라이버 없음 |
| `flags` | `[]` |

### 6.4 시뮬레이터 띄우기 (OD-6, OD-18)

- `hbs_rpc::connect_device`에 `LaunchSpec { executable: install.sim_host(), args, cwd: 실행 폴더, environment: Environment::ExplicitOnly(vec![]), termination: Termination::Cooperative }`와 `DevicePolicy`를 준다. 환경 변수를 넘기지 않는다. 띄운 것을 죽이지 않는다(I8, HB-1).
- `args`는 타입 파일마다(적재 순서) `--input type <다이제스트> <경로>`, 그다음 `--input dut <다이제스트> <경로>`, 모델이 있으면 `--input sim <다이제스트> <경로>`다. `<다이제스트>`는 `Digest::as_str()`(`sha256:`와 16진수 64자), `<경로>`는 `store_input`이 돌려준 입력 저장소의 경로다. 그래서 시뮬레이터는 호스트가 대조한 바이트를 읽는다. 인자의 문법은 계약 44의 호스트 부분(`hbs_sim.md`)이 정한다. 이 문서와 다르면 그쪽이 맞고 S1-15는 보고한다.
- `DevicePolicy::classify`는 받은 모든 메시지를 `Intake::Lossy`로 분류한다. 묶음 A에는 어댑터가 호스트에 보내는 메시지가 없다. 그런 메시지가 쏟아져도 응답과 안전 요청을 굶기지 못하게 한다(`hbs_rpc.md` "받는 쪽 분류").
- 띄우기 오류는 `fault` `launch_failed`다(자세한 것 `{kind: launch, text: <hbs_rpc 오류의 글>}`). `connect_device`의 future가 `limits.sim_reply` 안에 끝나지 않아도 `fault` `launch_failed`이고 자세한 것은 `{kind: deadline}`이다(5절). 그 연결을 더 기다리지 않고, 띄운 것을 죽이지 않는다. 두 경우 모두 그 뒤 꼬리를 쓰고 14번으로 간다.
- 응답을 기다리는 동안에도 `Events`를 계속 비운다(`hbs_rpc.md`). `Stderr` 바이트는 그대로 `err`에 옮긴다. `Message`(묶음 A 밖), `Fault`, `Dropped`, `StderrDropped`는 8.5절의 메시지를 `err`에 쓴다. 이것들은 기록에 들지 않고 어느 호출의 결과도 바꾸지 않는다.
- 한 번에 말하는 사건은 많아야 코드 상수 `EVENTS_AT_ONCE`(`4 × EVENT_CAPACITY` = 64)개다. 한 묶음을 말한 뒤 응답과 한도를 본다. 그래서 쉬지 않고 쓰는 시뮬레이터도 와 있는 응답(긴급 칸의 `device.safe`의 응답 포함)을 받는 것과 `sim_reply`의 한도를 막지 못한다. 이유: 아무도 더 쓰지 않는 받는 큐의 사건은 버림 알림까지 많아야 `3 × (EVENT_CAPACITY + 1) + 3`개이고, 컴파일 때 단언이 그것이 한 묶음에 든다는 것을 본다.
- 끝에서(6.6절 4번) 거두기 뒤에 남은 사건은 한 묶음까지만 말한다. 나간 시뮬레이터의 남은 사건은 한 묶음에 다 든다. 나가지 않은 시뮬레이터가 그 뒤에 쓴 사건은 말하지 않고 `hbs_rpc`의 누적 계수에만 남는다. 그것을 말하는 줄은 없다(꾸러미 S1-C 결정 19절).

### 6.5 효과와 입력 (OD-1, OD-5, 계획 3.12절)

호스트의 시각 `now`는 0에서 시작하고 `TimeReached`를 줄 때마다 그 시각이 된다. 동작과 읽기는 시간을 움직이지 않는다.

| 엔진의 효과 | 호스트가 보내는 것 | 엔진에 주는 입력 |
|---|---|---|
| `Call { call, deadline_ms }` | 연결 모듈(9절)이 `device.invoke`: `device`는 그 역할을 연 응답의 `device`, `endpoint`는 그 응답의 끝점 id, `call`은 `CallSerial::as_text()`, `verb`는 멤버, `channel`은 연 채널(1단계는 역할마다 하나, 11.2절), `args`는 인자마다 `value_to_wire`, `deadline_ms` | `Reply { serial, reply, at: [now, now] }`(11절), 또는 `PortLost` |
| `StoreSafePlan { role, revision, entries }` | `device.safe_plan`: `device`, `revision`, 항목마다 {끝점 id, 채널, `target`, `delay_ms`, `grace_ms`} | `SafePlanResult { role, revision, outcome }`(11절), 또는 `PortLost` |
| `Safe { role }` | `device.safe`(`device`, `deadline_ms` = `CALL_DEADLINE_MS`). 칸은 `Method::class`가 주는 긴급 | `SafeResult { role, outcome, channels, at: [now, now] }`(11절), 또는 `PortLost` |
| `WaitUntil { at }` | `sim.advance { to_ns: at }` | 응답의 `delivered_through_ns`가 `at`이면 `TimeReached { now: at }`. 아니면 `PortLost`(11.2절의 `sim.advance` 행) |
| `Record(body)` | `RunStore::append(body)` | 없다 |
| `Finished(end)` | 6.6절 | 없다 |

- `Started::opened`는 연 순서로 역할마다 `OpenedRole { role, channels }`이고 `channels`는 연 응답의 끝점의 채널이다.
- 효과는 목록의 순서로 한다. 걸려 있는 교환은 언제나 하나다(`hbs_engine.md` 4.1절).
- 포트를 잃은 자세한 것(`PortLost::detail`)은 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 낱말 하나이고, 실제로 일어난 이유다. 연결의 끝 이유(`hbs_rpc::EndReason`)마다의 낱말은 그 목록이 정한다. 이 문서는 포트를 잃은 자세한 것에 그 목록 밖의 낱말을 쓰지 않는다.
- 요청이 쓰이기 전에 거절되면(`hbs_rpc`의 보내기 전 오류) 그 교환의 답은 `PortLost { outstanding: NotWritten, .. }`다. 자세한 것은 그 순간의 실제 이유다.
  - 연결이 살아 있으면(`Closed`가 아닌 거절) `{kind: transport, text: <오류의 글>}`이다.
  - `Closed` 거절은 전송이 끝나 연결의 입력이 닫혔다는 뜻이고, 자세한 것은 그 연결의 끝 이유의 낱말이다. 입력은 끝 이유가 저장되기 전에 닫힐 수 있다(시뮬레이터가 나갔고 그 출력을 아직 끝까지 읽는 중). 그래서 호스트는 끝 이유를 연결의 종료 신호(`Connection::termination()`, `hbs_rpc.md`)로 `sim_reply`까지 기다린다.
  - 그 안에 끝 이유가 오지 않으면 호스트의 한도가 답 없이 지난 것이고 자세한 것은 `{kind: deadline}`이다. 그 뒤 그 연결에는 어떤 요청도 쓰지 않는다(6.6절의 한도 안에 응답이 없는 요청과 같다).
  - 끝난 연결에 `transport`를 쓰지 않는다(꾸러미 S1-R 판정의 honesty-2와 그 뒤의 판정).
  - `value_to_wire`가 거절한 인자는 `{kind: unencodable, text: <거절의 글>}`이다(1단계 타입은 양과 낱말만 받으므로 생기지 않는다).
- `sim_reply` 안에 응답이 없으면 그 교환의 답은 `PortLost { outstanding: Written(Deadline), detail: {kind: deadline} }`다. 연결이 응답 전에 끝나면(`RequestError::NoResponse(이유)`) `PortLost { outstanding: Written(ReplyLost), detail: <그 끝 이유의 낱말> }`이다(OD-31). 기다림(`WaitUntil`) 중이면 엔진은 그 줄을 쓰지 않는다.

### 6.6 끝내기 (OD-9, OD-18, OD-31)

1. `Finished(Completed)`: 연 역할마다(연 순서) `device.close`, 그다음 `shutdown`.
2. `Finished(PortLost)`: 요청을 더 보내지 않는다.
3. `handshake_failed`와 `initialize`의 한도로 낸 `launch_failed` 뒤에는 요청을 더 보내지 않는다. 그 고장 줄을 저장하지 못해도 그렇다: 요청 없이 stdin을 닫고 기다린 뒤 저장 오류와 미완 줄을 쓴다(8.3절). `open_failed` 뒤에는 그때까지 연 역할을 닫고 `shutdown`한다. 그 고장 줄을 저장하지 못하면 6.1절의 안전화(`device.safe`, `device.close`, `shutdown`)를 한다.
4. 자식의 stdin을 닫고 `reap_within(limits.reap)`. `StillRunning`이면 `fault` `sim_not_exited`(자세한 것 없음)이고 죽이지 않는다. `Failed(오류)`면 `fault` `sim_not_exited`, 자세한 것 `{kind: reap, text: <오류의 글>}`. `Exited`면 아무것도 쓰지 않는다: 시뮬레이터의 종료 코드는 읽지 않는다(`hbs_wire.md` 9.1절).
5. 꼬리.

- 요청 하나가 `sim_reply` 안에 응답을 받지 못하면 호스트는 그 연결에 요청을 더 쓰지 않는다: 닫기, `shutdown`, 6.1절의 안전화의 `device.safe`도 보내지 않는다. 쓰기 전의 `Closed` 거절에서 끝 이유가 `sim_reply` 안에 오지 않은 때(6.5절)도 같다. 그 요청의 고장이나 줄을 쓰고(8.5절) 4번으로 간다. 그래서 `device.open`이 한도 안에 응답을 받지 못한 `open_failed`(`{kind: deadline}`) 뒤에는 연 역할을 닫지 않고 `shutdown`도 보내지 않는다(꾸러미 S1-15 수정 전달의 결정 1).
- `device.close`와 `shutdown`의 응답은 판정과 기록에 들지 않는다. 오류 응답과 알아듣지 못한 응답은 8.5절의 메시지를 `err`에 쓰고 다음 요청으로 간다. 응답이 한도 안에 오지 않았거나, 요청이 쓰이기 전에 거절되었거나, 응답 전에 연결이 끝났으면 8.5절의 끝내기 줄을 쓰고 요청을 더 보내지 않는다. 이것은 `fault` 줄이 아니다. 기록은 바뀌지 않는다: 끝 상태는 그 전에 이미 기록되었고, 종료 코드는 기록의 fold다(꾸러미 S1-15 수정 전달의 F4).
- 호스트가 쓰는 고장 줄(`launch_failed`, `handshake_failed`, `open_failed`, `sim_not_exited`)에는 `at`과 `clock`이 없다. 엔진 시계가 돌기 전이나 엔진이 끝난 뒤의 일이다(`hbs_record.md` 4.2절: "`at`은 엔진 시계가 돌고 있을 때").

## 7. 사용자가 보는 출력

### 7.1 stdout: 결과 줄 (OD-26, 결정 2절 1번)

`run`이 14번에 닿았을 때만 쓴다. 다시 읽은 기록의 fold(`RunResult`)와 그 머리에서 나온다. 줄 끝은 LF다.

| 순서 | 줄 | 언제 |
|---|---|---|
| 1 | `[<단계>] DUT 모델 없음` | 머리의 `sim_model`이 없을 때 |
| 2 | `[<단계>] <판정>: <제목>` | 테스트마다, fold의 순서로 |
| 3 | `[<단계>] 끝 상태 <역할> 채널 <채널>: <끝 상태>` | 확인됨이 아닌 끝 상태마다, fold의 순서로 |
| 4 | `기록: <실행 폴더>` | 언제나, 마지막 줄 |

- `<단계>`는 `RunResult::source`의 단계 라벨이다: `Simulated` → `시뮬레이션 실행`, `Bench` → `벤치 실행`(3단계).
- `<판정>`은 7.2절의 판정 낱말이다. 테스트의 `setup_failed`가 참이면 그 뒤에 `, 준비 실패`, `cleanup_failed`가 참이면 그 뒤에 `, 정리 실패`가 붙는다(둘 다면 그 순서로 둘 다). 예: `[시뮬레이션 실행] 통과, 정리 실패: <제목>`, `[시뮬레이션 실행] 오류, 준비 실패: <제목>`.
- `<제목>`은 `TestResult::title` 그대로다.
- `<끝 상태>`는 `지령됨(확인 불가)`, `실패`, `알 수 없음`이다(ux.md 3절, 채널의 끝 상태).
- `<실행 폴더>`는 6.1절 7번의 폴더(절대 경로)의 `Path::display` 글이다.
- 판정 없음인 테스트의 줄에는 `판정 없음`이 오고, 어떤 줄도 그것을 통과라 부르지 않는다(ER-8).
- 시험은 2의 줄을 바이트로 정확히 견준다(단계 라벨, 판정 낱말과 이유, 덧붙는 낱말, 제목). 1, 3, 4의 줄은 있는지를 본다(OD-26). 10절이 시나리오마다 기대 줄을 준다.
- 거부, 고장, 테스트 없음은 stdout의 줄이 아니다. 그것들은 기록에 있고 종료 코드가 말하며, `err`에 8.5절의 줄이 있다.

### 7.2 판정 낱말 (ux.md 3절, 설계 6.7절)

| `Verdict` | 낱말 |
|---|---|
| `Pass` | `통과` |
| `Fail` | `실패` |
| `Inconclusive(r)` | `판정 불가(<이유>)`: `PausedInWindow` 창 안에서 일시 정지, `NoSample` 표본 없음, `EdgeStraddle` 가장자리에 걸침, `ObservationGap` 관측 공백, `TooFewSamples` 표본 부족, `WeakOrigin` 약한 근거 |
| `NotEvaluated(r)` | `미평가(<이유>)`: `EarlierFailure` 앞의 실패, `EarlierError` 앞의 오류 |
| `Error` | `오류` |
| `Skipped(r)` | `건너뜀(<이유>)`: `NotApplicable` 해당 없음, `FeatureMissing` 필요한 기능 없음 |
| `Aborted` | `중단` |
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
- `<메시지>`: `Diagnostic::message` 그대로. 그 글은 진단을 낸 크레이트의 것이고 계약이 아니다. 진단의 계약은 경로, 위치, 심각도, 종류, 데이터다.
- 데이터가 `Limit(note)`이면 줄 끝에 ` (한계 <limit> <bound>, <from> <got>)`을 붙인다: `limit`, `from`은 글 그대로, `bound`, `got`은 양의 표준 글(`hbs_schema.md` 4.3절). 한계의 이름과 값의 출처를 메시지 글에만 맡기지 않는다(HB-12).
- 순서: 테스트 파일(계획을 지었으면 계획의 진단, 아니면 스크립트의 진단), 프로필, 모델, 타입 파일(적재 순서). 파일 안에서는 진단 목록의 순서. 같은 진단을 두 번 쓰지 않는다.
- 경고와 풀리지 않음도 쓴다(`window-from-send`, `sim-model-missing` 등). 경고는 실행을 막지 않는다.
- 1~6번에서 멈추면 그때까지 읽은 파일의 진단을 쓴다.

### 7.4 stderr: 그 밖

- 8절의 메시지. 모두 `hbs: `로 시작한다.
- 시뮬레이터가 stderr에 쓴 바이트는 받은 그대로 옮긴다. 바꾸거나 머리를 붙이지 않는다.

## 8. 메시지 표

`<경로>`는 `Path::display`의 글, `<인자>`는 `OsStr::to_string_lossy`의 글(유니코드가 아닌 부분은 U+FFFD), `<다이제스트>`는 `Digest::as_str()`, `<id>`는 타입 id의 글(`supply@1`)이다. 줄 끝은 LF다. 아래 글이 바이트로 계약이다. S1-15의 시험은 행마다 한 사례로 견준다.

### 8.1 사용법 오류 (종료 2. 메시지 뒤에 사용법 줄: 첫 인자가 `fmt`면 19.1절의 줄, 그 밖은 3.1절의 줄)

| 오류 | 메시지 |
|---|---|
| `NotUnicode { argument }` | `hbs: 유니코드가 아닌 인자: <인자>` |
| `Unknown { argument }` | `hbs: 알 수 없는 인자: <인자>` |
| `Missing { option: "<command>" }` | `hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다` |
| `Missing { option: "<test.hbt>" }` | `hbs: 빠진 인자: 테스트 파일` |
| `Missing { option }` (그 밖) | `hbs: 빠진 인자: <option>` (값이 빠졌거나 빈 글인 때도 같다) |
| `Repeated { option }` | `hbs: 두 번 쓴 인자: <option>` |
| `NotSupportedYet { option: "<test.hbt>" }` | `hbs: 둘째 테스트 파일: 쓸 수 없음(이 단계는 테스트 파일 하나만 받는다)` |
| `NotSupportedYet { option }` (그 밖) | `hbs: <option>: 쓸 수 없음(이 단계에 없음)` |
| `NotHbt { argument }` (`hbs fmt`의 파일, 19.1절) | `hbs: .hbt 파일이 아니다: <인자>` |

### 8.2 적재 오류 (종료 2, 실행 폴더 없음)

| 오류 | 메시지 |
|---|---|
| `TestCount { count }` | `hbs: 테스트 파일은 하나여야 한다(받은 것 <count>개)` |
| `NotUnicode { path }` | `hbs: <path>: 경로가 유니코드가 아니다` |
| `OutPath { path, detail }` | `hbs: --out <path>: 절대 경로로 만들지 못했다: <detail>` |
| `Input(Read { path, detail })` | `hbs: <path>: 파일을 읽지 못했다: <detail>` |
| `Input(PathForm { text })`, 프로필의 파일 이름(`profile_name_of`) | `hbs: <text>: DUT 프로필의 파일 이름은 <이름>.dut.toml이어야 한다`. `<이름>.dut.toml`은 글자 그대로다: 이름을 얻지 못한 오류이므로 채울 이름이 없다 |
| `Input(PathForm { text })`, 모델 경로(`resolve_sibling`) | `hbs: <프로필 경로>:<줄>:<칸>: 모델 경로 <text>를 쓸 수 없다: 이 파일의 폴더에서 /로 나눈 상대 경로여야 한다`. 위치는 프로필에서 `sim` 값의 범위 시작이다 |
| `Input(DigestMismatch { path, expected, actual })` | `hbs: <path>: 다이제스트가 다르다: 기대 <expected>, 읽은 바이트 <actual>` |
| `Text { path, error: InvalidUtf8 { valid_up_to, error_len } }` | `hbs: <path>:<줄>:<칸>: UTF-8이 아니다: <바이트>`. 위치는 바이트 `valid_up_to`의 위치(그 앞까지의 글에서), `<바이트>`는 거기서부터 `error_len` 바이트(없으면 끝까지, 많아야 4)를 `\xNN`으로 쓴 것(16진수 대문자) |
| `Toml { path, error: InvalidUtf8 { valid_up_to } }` | 위와 같은 꼴. `<바이트>`는 `valid_up_to`부터 많아야 4바이트 |
| `Toml { path, error: Syntax { range: Some(r), detail } }` | 두 줄. `hbs: <path>:<줄>:<칸>: TOML이 아니다: <detail>`, 그다음 발췌 줄 `  <줄> \| <그 줄의 글>`. 위치는 `r.start`, 그 줄의 글은 줄 끝을 뺀 내용이고 160 스칼라를 넘으면 앞의 160 스칼라와 `…`다. `r.start`가 그 파일 글의 자리가 아니면(문자 경계가 아니면) 아래 `range: None`의 꼴이다 |
| `Toml { path, error: Syntax { range: None, detail } }` | `hbs: <path>: TOML이 아니다: <detail>` |
| `Decode { path }` | `hbs: <path>: 내용을 쓸 수 없다(오류 진단 <n>개, 위에 적었다)`. `<n>`은 그 파일의 심각도 `error`인 진단의 수 |
| `Registry(DuplicateType(id))` | `hbs: 같은 타입이 둘이다: <id>` |

- `Read::detail`, `Syntax::detail`, `OutPath::detail`은 시스템과 해석기의 글 그대로이고 계약이 아니다. 앞의 글이 계약이다. `Syntax::detail`에 줄바꿈이 들어 있으면 바꾸지 않고 그대로 쓴다. 그래서 TOML 오류의 메시지는 두 줄보다 길 수 있다.
- `read_input`은 `PathForm`을 주지 않는다. `Input(PathForm)`의 글은 프로필 파일 이름의 행(`profile_name_of`)이다. 모델 경로의 행은 프로필에서 `sim` 값의 자리를 아는 적재 단계(6.1절 3번)가 짓는다.

### 8.3 저장 오류 (종료 4)

`<기록>`은 실행 폴더의 `run.jsonl` 경로다.

| 오류 | 메시지 |
|---|---|
| `Store(Create { path, detail })` | `hbs: <path>: 만들지 못했다: <detail>` |
| `Store(Exists { path })` | `hbs: <path>: 이미 있다. 덮지 않는다` (실행 폴더면 16번 시도한 마지막 이름) |
| `Store(Write { path, detail })` | `hbs: <path>: 쓰지 못했다: <detail>` |
| `Store(Read { path, detail })` | `hbs: <path>: 읽지 못했다: <detail>` |
| `Store(Line { number, error })` | `hbs: <기록>:<number>: 기록 줄이 아니다: <까닭>`. `<까닭>`: `NotObject` → `JSON 객체가 아니다`, `DuplicateKey { key }` → `같은 키가 둘이다: <key>`, `Missing { field }` → `멤버가 없다: <field>`, `WrongType { field }` → `멤버의 꼴이 다르다: <field>`, `Unencodable { detail }` → `쓸 수 없는 값: <detail>` |
| `Store(UnknownFields { number, fields })` | `hbs: <기록>:<number>: 이 버전이 모르는 멤버: <fields를 ", "로 이은 것>` |
| `Store(SourceMismatch)` | `hbs: 내부 결함: 기록 머리의 대상이 저장소의 원천과 다르다` |
| `Store(InvalidName { name })` | `hbs: 내부 결함: 실행 폴더 이름을 쓸 수 없다: <name>` |
| `Store(DigestMismatch { expected, actual })` | `hbs: 내부 결함: 저장할 입력의 다이제스트가 다르다: 기대 <expected>, 실제 <actual>` |
| 다시 읽은 기록 끝의 찢긴 바이트(6.1절) | `hbs: <기록>: 마지막 줄이 찢겼다. 기록이 미완이다` |

- 실행 폴더가 생긴 뒤의 저장 오류면 그다음 줄에 `hbs: 기록이 미완이다: <실행 폴더>`를 쓴다. `create_run` 자체의 실패에는 이 줄이 없다: 호스트는 그 폴더를 받지 못했다(6.1절).

### 8.4 엔진과 fold (종료 4)

| 오류 | 메시지 |
|---|---|
| `Engine(ContextMismatch { role })` | `hbs: 내부 결함: 계획의 역할 <role>이 선언과 맞지 않는다` |
| `Engine(UnexpectedInput { detail })` | `hbs: 내부 결함: 엔진이 호스트의 입력을 받지 않았다: <detail>` |
| `Engine(AlreadyFinished)` | `hbs: 내부 결함: 끝난 엔진에 입력을 넣었다` |
| `Fold(NoHeader)` | `hbs: <기록>: 기록이 아니다: 머리가 없다` |
| `Fold(UnknownRecordVersion { record })` | `hbs: <기록>: 기록이 아니다: 모르는 기록 판 <record>` |
| `Fold(OutOfOrder { n })` | `hbs: <기록>: 기록이 아니다: 줄 번호가 어긋난다(n <n>)` |
| `Fold(AfterTail { n })` | `hbs: <기록>: 기록이 아니다: 꼬리 뒤에 줄이 있다(n <n>)` |
| `Fold(MixedSource { n })` | `hbs: <기록>: 기록이 아니다: 원천이 머리와 다른 줄(n <n>)` |
| `Fold(Misplaced { n })` | `hbs: <기록>: 기록이 아니다: 자리가 없는 줄(n <n>)` |

- 엔진 오류 뒤에는 8.3절의 끝 줄 `hbs: 기록이 미완이다: <실행 폴더>`를 쓴다. `UnexpectedInput::detail`은 계약이 아니다.
- `ContextMismatch { role }`의 줄은 그 역할에서 계획이 선언과 맞지 않는 모든 경우를 덮는다: DUT 프로필의 역할과 그 타입, 레지스트리의 타입, 안전 동작과 확인 읽기, 폴링 주기, 노드가 부르는 동작·읽기·필드, 동작의 인자 이름(선언에 없는 인자, 빠진 필수 인자)이다(`hbs_engine.md` 3절). 계획과 선언의 어긋남을 말하는 엔진 오류의 갈래는 이것 하나다.

### 8.5 고장과 그 밖의 호스트 메시지 (종료 코드는 fold가 정한다)

| 때 | 메시지 |
|---|---|
| `fault` `launch_failed` | `hbs: 시뮬레이터를 띄우지 못했다: <sim_host 경로>: <까닭>` (6.4절, 11.2절) |
| `fault` `handshake_failed` | `hbs: 시뮬레이터와 첫 요청이 맞지 않았다: <까닭>` (11.2절) |
| `fault` `open_failed` | `hbs: 역할 <역할>의 장비를 열지 못했다: <까닭>` (11.2절) |
| `fault` `port_lost` | `hbs: 시뮬레이터와의 연결을 잃었다: <까닭>` (6.5절, 11절) |
| `fault` `sim_not_exited` | `hbs: 시뮬레이터가 <reap> 안에 끝나지 않았다. 끝내지 않는다` (`<reap>`은 ms 정수와 ` ms`), `Failed`면 `hbs: 시뮬레이터가 끝났는지 알 수 없다: <글>` |
| 사전 점검이 계획을 거부함(6.1절 8번) | `hbs: 사전 점검이 계획을 거부했다(진단 <n>개). 테스트를 돌리지 않았다`. `<n>`은 `refused` 줄의 진단 수 |
| 테스트가 없음(6.1절 9번) | `hbs: 테스트가 없다. 시뮬레이터를 띄우지 않았다` |
| `device.close`나 `shutdown`의 오류 응답 | `hbs: 끝내는 요청에 오류 답: <종류의 철자> <detail>` (`detail`이 없으면 종류만) |
| `device.close`나 `shutdown`의 알아듣지 못한 응답 | `hbs: 끝내는 요청에 알아듣지 못한 답: <원문>` |
| `device.close`나 `shutdown`, 또는 6.1절의 안전화의 `device.safe`의 응답이 한도 안에 없음 | `hbs: 끝내는 요청에 <sim_reply> 안에 답이 없다` |
| `device.close`나 `shutdown`, 또는 6.1절의 안전화의 `device.safe`가 쓰기 전에 거절되거나 응답 전에 연결이 끝남 | `hbs: 시뮬레이터를 끝내는 중에 연결을 잃었다: <까닭>` (6.6절. `fault` 줄이 아니고 기록에 들지 않는다. `<까닭>`은 아래 표의 글이고 6.5절의 규칙대로 그 순간의 실제 이유다) |
| 6.1절의 안전화의 `device.safe`에 오류 응답 | `hbs: 역할 <역할>의 안전화 요청에 오류 답: <종류의 철자> <detail>` (`detail`이 없으면 종류만) |
| 6.1절의 안전화의 `device.safe`에 알아듣지 못한 응답 | `hbs: 역할 <역할>의 안전화 요청에 알아듣지 못한 답: <원문>` |
| 6.1절의 안전화의 `device.safe`에 `done`이지만 그 역할의 연 채널을 지령했다고 하지 않은 응답 | `hbs: 역할 <역할>의 안전화 요청에 지령했다고 하지 않은 답: <원문>` |
| 6.1절의 안전화가 지령되었다고 확인하지 못한 연 채널 | `hbs: 끝 상태 <역할> 채널 <채널>: 알 수 없음` (ux.md 3절의 채널의 끝 상태. 기록에 들지 않는다) |
| 받은 `Message`(묶음 A 밖) | `hbs: 시뮬레이터가 보낸 알아듣지 못한 메시지: <원문의 앞 512바이트를 UTF-8로 읽은 글>` |
| `Event::Fault(오류)` | `hbs: 시뮬레이터의 줄을 읽지 못했다: <오류의 글>` |
| `Event::Dropped(count)` | `hbs: 시뮬레이터의 메시지 <messages>개와 형식 위반 <faults>개를 버렸다` |
| `Event::StderrDropped(loss)` | `hbs: 시뮬레이터의 stderr <bytes>바이트를 버렸다` |
| 실행 파일 경로를 모름(2.1절의 2) | `hbs: 실행 파일의 경로를 알 수 없다: <오류의 글>` |
| `Output { detail, code }` | `hbs: 결과를 쓰지 못했다: <detail>`. 종료 코드는 `code`(기록의 fold)다(6.2절) |

고장 줄의 `<까닭>`은 그 `fault` 줄의 자세한 것(`kind`와 `text`)에서 짓는다. `<text>`는 자세한 것의 `text` 그대로다.

| 자세한 것의 `kind` | `<까닭>` |
|---|---|
| `stdout_closed` | `출력이 닫혔다` |
| `pipe_read_failed` | `출력을 읽지 못했다: <text>` |
| `pipe_write_failed` | `입력에 쓰지 못했다: <text>` |
| `connection_fault` | `연결이 고장으로 끝났다: <text>` |
| `owner_dropped` | `호스트가 연결을 놓았다` |
| `input_closed` | `입력이 닫혔다` |
| `deadline` | `<sim_reply> 안에 답이 없다` (`<sim_reply>`는 ms 정수와 ` ms`) |
| `not_understood` | `알아듣지 못한 답: <text>` |
| `transport` | `요청을 보내지 못했다: <text>` |
| `unencodable` | `보낼 수 없는 인자: <text>` |
| `launch` | `<text>` |
| `protocol` | `다른 프로토콜 <text>` |
| `manifest` | `다른 타입 목록 다이제스트 <text>` |
| 오류 종류의 철자(`rejected`, `unsupported` 같은 것, 11.2절) | `오류 답 <kind>`, `text`가 있으면 그 뒤에 ` <text>` |

- 앞의 열 행은 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 목록 그대로다(같은 낱말, 같은 순서). 뒤의 넷은 연결의 끝이 아닌 고장의 자세한 것이고 이 문서가 정한다(18절 9).
- `<원문>`과 `not_understood`의 `<text>`는 받은 JSON 글 그대로다. 그 원문은 기록의 자세한 것(`text`)과 같은 글이다.
- `hbs_rpc` 오류의 글은 `hbs_rpc::Error`의 `Display`이고 계약이 아니다.

## 9. 연결 모듈 (I12, HB-11)

- 한 모듈 `src/link.rs`가 실행의 `hbs_rpc` 연결을 혼자 쥔다. 시뮬레이터를 띄우는 것(`connect_device`, `LaunchSpec`)도 그 모듈만 한다.
- 장비 호출의 입구는 그 모듈의 하나뿐이고 `CheckedCall`을 값으로 받는다. 그 입구가 `into_parts`로 열어 `hbs_wire::device::Invoke`로 바꾸고 한 번 보낸다. 다시 보내지 않는다(I7).
- 다른 모듈은 연결, 띄우기, invoke 메서드와 그 본문, 연결에 요청을 보내는 메서드, 확인된 호출 열기를 이름으로 부르지 않는다. 시험 `link`가 `src/` 아래 `link.rs` 밖의 모든 `.rs`에서(줄 주석은 빼고) 이것들이 없음을 본다: 식별자 `connect_device`, `Connection`, `LaunchSpec`, `DeviceInvoke`, `Invoke`(`hbs_wire::device::Invoke`), `into_parts`, 메서드 호출 `.request(`와 `.request_in(`(같은 이름의 변수와 필드는 호출이 아니다), invoke 메서드의 전송 이름(`Method::DeviceInvoke.as_str()`의 글). 그래서 `link.rs`가 내준 연결을 받아 `Invoke` 본문을 짓거나 `device.invoke`를 `request_in`으로 보내는 둘째 길도 잡힌다. 이 시험은 계약 때의 것이고 S1-15 뒤에도 그대로 남았다(`tests/link/`).
- 이것은 한 크레이트 안의 모듈 비공개와 검토다. 3단계에서 `hbs_link`가 호스트 고리를 맡을 때 크레이트 경계가 된다. invoke 길을 그 크레이트에 가두는 훑기 규칙은 주도 세션의 도구 일이다(계획 계약 21).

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
| `peer_faults` | 2 | `[시뮬레이션 실행] 판정 없음: Output is switched on and left on`, `[시뮬레이션 실행] 오류: Device rejects a setting`, `[시뮬레이션 실행] 오류: Device fails a setting`, `[시뮬레이션 실행] 오류: Request is not sent`, `[시뮬레이션 실행] 오류: Adapter rejects a request`, `[시뮬레이션 실행] 오류: Outcome of switching off is not known`, `[시뮬레이션 실행] 오류: Connection fails while switching off`, `[시뮬레이션 실행] 오류: Reading has an origin this version does not know`, `[시뮬레이션 실행] 오류: Reading has a value outside its type`, `[시뮬레이션 실행] 통과: Reading has no earlier time bound`, `[시뮬레이션 실행] 끝 상태 main 채널 1: 실패` |
| `sim_lost` | 2 | `[시뮬레이션 실행] 오류: Power on draws nominal current`, `[시뮬레이션 실행] 끝 상태 main 채널 1: 알 수 없음` |

- stderr에 있어야 하는 줄: `pass`, `fail_current`, `fail_teardown`(둘), `sim_lost`(`pass.hbt`를 돈다)는 `always` 줄의 경고 `window-from-send`(7.3절). `limit_static`은 `limit-exceeded` 진단과 8.5절의 거부 줄. `nothing`은 8.5절의 "테스트 없음" 줄. `sim_lost`는 8.5절의 `port_lost` 줄(`출력이 닫혔다`).

## 11. 응답 대응표 (ER-3, FB-2, FB-5, I7, OD-41)

호스트가 장비 호출의 결과를 엔진에 넘기기 전에 하는 것이다. 이 대응은 엔진이 왜 물었는지에 기대지 않는다. 받은 본문은 `hbs_wire`의 `Body::decode`로 읽고, 값은 `value_from_wire`로 선언에 대 본다.

### 11.1 `device.invoke` → `CallReply`

| 호스트가 본 것 | `CallReply` | 기록되는 자세한 것 |
|---|---|---|
| 결과, `outcome` `done`, 모르는 멤버 없음, 동작이면 `values`가 비었고, 읽기면 `values`가 그 읽기가 선언한 필드를 정확히 하나씩 갖고(값 하나짜리 읽기는 읽기 이름의 필드 하나), 값마다 `value_from_wire`가 받고, 출처가 이 판이 아는 철자이고 그 읽기가 선언한 출처(상한)보다 높지 않고, 시계가 이 판이 아는 철자 | `Done { values }`. `values`는 응답의 순서로 `Observed { name, value, origin, t, clock }`이고 `t`와 `clock`은 알린 그대로다 | 없다 |
| 결과, `outcome` `rejected`, 모르는 멤버 없음, `values` 빔 | `DeviceRejected` | `{kind: rejected}` |
| 결과, `outcome` `failed`, 모르는 멤버 없음, `values` 빔 | `Failed` | `{kind: failed}` |
| 오류, 종류 `rejected`, `unsupported`, `out_of_range` | `AdapterRejected` | `{kind: <종류의 철자>, text: <detail>}`(`detail`이 없으면 `text` 없음) |
| 오류, 종류 `not_sent` | `NotSent` | `{kind: not_sent, text: <detail>}` |
| 오류, 종류 `outcome_unknown` | `Unknown(AdapterSaidUnknown)` | `{kind: outcome_unknown, text: <detail>}` |
| 오류, 종류 `io` | `Unknown(Io)` | `{kind: io, text: <detail>}` |
| 요청을 쓴 뒤 알아듣지 못한 것 전부: 모르는 `outcome`, 출처, 시계, 오류 종류의 철자, 모르는 멤버, 복호되지 않는 본문, 선언에 없는 필드나 빠진 필드, 타입에 맞지 않는 값, 상한보다 높은 출처, `done`이 아닌데 값이 있음 | `Unknown(NotUnderstood)` | `{kind: not_understood, text: <받은 result나 error 멤버의 JSON 글 그대로>}` |
| `sim_reply` 안에 응답이 없음 | `Reply` 없음: `PortLost { outstanding: Written(Deadline), detail: {kind: deadline} }`. 시뮬레이터가 답하지 않으면 잃은 것이다(계획 3.12절 규칙 6). 벤치에서 같은 일은 계약 32가 호출의 `Unknown(Deadline)`과 접속점의 사다리로 정한다 | 엔진이 그 호출을 `unknown`, `{kind: deadline}`으로 쓴다 |
| 연결이 응답 전에 끝남 | `Reply` 없음: `PortLost { outstanding: Written(ReplyLost), detail: <그 연결의 끝 이유의 낱말> }`(`hbs_record.md` 5.4절, 6.5절) | 엔진이 그 호출을 `unknown`, `{kind: reply_lost}`로 쓴다 |
| 요청을 쓰지 못함(보내기 전 거절, 쓸 수 없는 인자) | `Reply` 없음: `PortLost { outstanding: NotWritten, .. }`(6.5절) | 엔진이 그 호출을 `not_sent`, `t` 없이 쓴다 |

- 알아듣지 못한 응답은 `Failed`도 `Done`도 아니다. 출처가 상한보다 낮은 값은 오류가 아니고 알린 그대로 간다(HB-25: 어댑터는 낮출 수 있다). 그 값의 가치는 가드와 판정 규칙이 정한다. 가드는 비교하는 필드의 있음과 타입을 스스로 본다(`field_missing`, `value_unreadable`).
- 계획의 표의 행 "the request could not be written → `NotSent`"는 1단계에서 `PortLost`의 `NotWritten`이다. `Reply`는 쓴 요청에만 오고 그 줄에는 언제나 `t`가 있다(`hbs_engine.md` 15절의 10). `Reply`로 오는 `NotSent`는 어댑터가 오류 `not_sent`로 답한 경우뿐이다.
- 자세한 것의 `kind`는 `hbs_record.md` 5.4절의 낱말이다. `UnknownCause`의 철자는 `UnknownCause::as_str()`, 오류 종류의 철자는 `ErrorKind::as_str()`에서 온다. 포트를 잃은 자세한 것은 그 절 "포트를 잃은 이유"의 목록 하나만 쓴다.

### 11.2 그 밖의 메서드

| 메서드 | `done`으로 받는 것 | 그 밖 |
|---|---|---|
| `initialize` | `protocol`이 `PROTOCOL`, 타입 목록 다이제스트 멤버가 레지스트리 다이제스트의 16진 부분, 모르는 멤버 없음. 어댑터 이름과 판은 보지 않는다 | `fault` `handshake_failed`. 자세한 것: 다른 프로토콜 `{kind: protocol, text: <받은 수>}`, 다른 다이제스트 `{kind: manifest, text: <받은 글>}`(빈 글이면 `manifest`가 아니라 알아듣지 못함이다: 빈 `text`는 기록 줄이 될 수 없다, `hbs_wire.md` 8절), 오류 응답 `{kind: <종류의 철자>, text: <detail>}`(`detail`이 없으면 `text` 없음), 알아듣지 못함 `{kind: not_understood, text: <받은 result나 error 멤버의 JSON 글 그대로>}`, 요청을 쓰기 전의 거절이나 응답 전의 연결 끝은 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 낱말(그 순간의 실제 이유, 6.5절과 같은 규칙: `Closed` 거절이면 끝 이유를 종료 신호로 `sim_reply`까지 기다리고, 그 안에 오지 않으면 `{kind: deadline}`이다). 응답의 한도가 지나면 `handshake_failed`가 아니라 `fault` `launch_failed` `{kind: deadline}`이다(5절) |
| `device.open` | 끝점이 하나이고, 그 `type`이 역할의 타입 id의 글이고, 채널이 정확히 하나, 모르는 멤버 없음. `device`, 끝점 id, 채널을 그 역할에 쓴다. 1단계는 역할마다 채널이 정확히 하나다. 채널이 하나가 아닌 `device.open`의 답은 호스트가 `fault` `open_failed`(종료 2)로 받는다(`hbs_engine.md` 4.4절과 같다) | `fault` `open_failed`. 자세한 것은 `initialize`의 오류 응답, 알아듣지 못함, 쓰기 전 거절과 연결 끝과 같은 꼴이고, 한도는 `{kind: deadline}`이다. 끝점이 하나가 아니거나, 그 `type`이 다르거나, 채널이 하나가 아닌 답은 알아듣지 못함과 같이 `{kind: not_understood, text: <받은 result 멤버의 JSON 글 그대로>}`다 |
| `device.safe_plan` | `stored`가 보낸 `revision`과 같다 | `ExchangeOutcome`: 오류 `rejected`, `unsupported`, `out_of_range`는 `AdapterRejected`, `not_sent`는 `NotSent`, `outcome_unknown`은 `Unknown(AdapterSaidUnknown)`, `io`는 `Unknown(Io)`, 알아듣지 못함(다른 `stored` 포함)은 `Unknown(NotUnderstood)`. 자세한 것은 11.1절과 같다. 한도와 연결 끝은 `PortLost` |
| `device.safe` | 채널마다 {끝점, 채널, `commanded`}. 끝점이 그 역할의 끝점이고 채널이 연 채널이다. 끝점과 채널마다 정확히 한 번이다: 같은 끝점과 채널을 두 번 든 답은 그 채널에 두 말을 하므로(FB-8) 알아듣지 못함이다(`{kind: not_understood, text: <받은 result 멤버의 JSON 글 그대로>}`). `SafeResult::channels`는 응답의 순서로 `SafeChannelResult { channel, commanded: Some(..) }`다. 6.1절의 안전화도 이 규칙으로 읽는다 | `ExchangeOutcome`은 `device.safe_plan`과 같다. `done`이 아니면 `channels`는 `[]`다. 1단계 프로토콜은 `commanded`를 반드시 싣으므로 호스트가 `None`을 만드는 일은 없다 |
| `sim.advance` | `delivered_through_ns`가 보낸 `to_ns`와 같다 | 오류 응답, 다른 값, 알아듣지 못함: 시뮬레이터의 시계를 믿을 수 없으므로 잃은 것이다. `PortLost { outstanding: None, detail: {kind: not_understood, text: <원문>} }`. 쌍둥이가 활성화 상한으로 거부한 `sim.advance`의 오류 `rejected`(`hbs_sim.md` 6.3절, 22절)도 이 행이고 원인은 원문의 `detail`에만 보인다. 시뮬레이터가 알아듣고 거부한 답을 "알아듣지 못함"으로 적는 이 꼴은 계약 50이 다시 정한다(꾸러미 S1-R 판정의 2단계 입력). 한도와 연결 끝은 11.1절과 같다 |
| `device.close`, `shutdown` | 빈 결과 | 6.6절. 기록에 들지 않는다 |

- 다른 다이제스트를 다룰 때의 낱말 `manifest`와 `protocol`은 이 문서가 정했다(18절 9).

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
- `Diagnostic::message`, `Read::detail`, `Syntax::detail`, `hbs_rpc` 오류의 글, `UnexpectedInput::detail`, `Debug` 출력의 모양.
- 시뮬레이션 실행의 통과가 벤치나 드라이버의 검증이다(설계 7장, 13장).
- `hbs-sim.exe`가 stdin이 닫힐 때 안전 계획을 실행한다. 1단계는 그것을 주장하지도 시험하지도 않는다(계약 44).
- 포트를 잃은 자세한 것이 언제나 `stdout_closed`다. 실제 끝 이유다(6.5절).

## 15. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| `check`, `plan`, 테스트 파일 여럿, `--test`, `--tag` | 계약 50(계약 행 i3이 이 문서에 쓴다). 구현은 S2-N16a, S2-N16b |
| `pack`, `probe`, `safe`, `engine` 모드, `--bench`, `--arm`, `--image`, `--require` | 3단계의 계약(꾸러미 S2-C 계획 4절의 계약 48 "Refused as before") |
| 장치, 시계, 전송 trait과 제어 입력(Stop, "안전 상태로"), 콘솔 제어 처리기 | 계약 32, 33 |
| 호스트 고리를 `hbs_link`가 맡는 것 | 3단계 |
| 팩 매니페스트로 타입 파일을 찾는 것 | 계약 23, 24 |
| 프로젝트 안의 `.hbstudio\runs\` | 정해지지 않았다(`hbs_run_store.md` 11절). 1단계는 `--out`을 쓴다 |
| JUnit, CSV 내보내기 | 7단계(EXE-6) |
| 시뮬레이터가 끝나지 않을 때 실제 시간 한도 뒤에 끝내는 것 | 계약 31(`SafeOnEof`)이 정한다(결정 2절 2번) |

## 16. 구현 꾸러미가 닫은 것 (S1-15, ACC-1.6)

구현 꾸러미 S1-15가 ACC-1.6을 닫았다. 별도 검토 뒤 수정 회차가 하나 있었다(꾸러미 S1-15의 수정 전달, ADR 0026). 시험은 통합 시험 대상 하나(`tests/hbs_cli.rs`)의 모듈과 `src/`의 단위 시험이다. 프로세스를 띄우는 시험은 모두 `hbs_testkit::supervise` 아래에서 돌고, 사건으로 촉발한다.

- 한글과 공백이 든 임시 폴더에 지은 설치 배치(`hbs.exe`, `hbs-sim.exe`, `packs\std\types\supply.type.toml`)로 시뮬레이터 시나리오 일곱을 진짜 `hbs-sim.exe`로 돈다: 종료 코드 0, 1, 1, 2, 2, 3, 0(`scenarios::real`). `run.jsonl`이 `mask_header` 뒤에 기준 기록과 같다. 테스트 줄이 10절과 바이트로 같고 폴더 줄과 10절의 stderr 줄이 있다. 머리의 가리는 자리도 가리지 않은 채 본다: `inputs[].path`는 6.3절의 글 그대로, `tool.version`은 받은 판, `run`과 `started_utc`는 그 꼴이다. 레지스트리 다이제스트와 실행 입력 다이제스트는 `runs.txt`의 값이고 그것이 가리키는 해시한 글이 머리의 입력으로 지은 글이다(`hbs_files.md` 11절).
- 재생 상대를 `hbs-sim.exe`로 놓고(OD-36): 실제 시뮬레이터 대화록 다섯마다 상대의 일지에 적힌 `hbs.exe`가 보낸 줄이 대화록의 `> ` 줄과 `mask_transcript_line` 뒤에 같다. `peer_faults`와 `sim_lost`가 기준 기록을 주고 종료 2다(`scenarios::peer`). 일곱 모두 위와 같은 머리와 다이제스트의 검사를 지난다.
- 멈춤 시험: 상대가 답하지 않는다(`sim_lost` 대본의 `! exit` 줄을 시험이 `! hold`로 바꾼다). 짧은 `sim_reply`로 `run`이 `port_lost`를 기록한다(TS-14, `scenarios::peer::a_simulator_that_does_not_answer_is_lost_at_the_deadline`).
- 끝내기(6.6절)는 재생 상대로 본다(`scenarios::peer`): 다른 다이제스트의 인사(`handshake_failed`, 그 뒤 요청 없음), 한도 안에 오지 않는 인사(`launch_failed` `{kind: deadline}`, 그 뒤 요청 없음), 그 둘의 고장 줄을 저장하지 못함(요청 없음, 종료 4), 채널 둘을 연 답(`open_failed`, 닫고 `shutdown`), 한도 안에 답이 없는 열기(`open_failed` `{kind: deadline}`, 그 뒤 요청 없음), 인사 뒤 끝나는 상대(`open_failed`의 자세한 것이 실제 끝 이유, 끝내기 줄의 `<까닭>`이 같은 이유), 끝내는 요청의 오류 답과 알아듣지 못한 답(말하고 이어 감, 기록은 그대로), 답이 없는 끝내는 요청(말하고 그 뒤 요청 없음). 끝나지 않는 시뮬레이터의 `sim_not_exited`는 `session::tests`가 본다.
- 사건을 한 묶음씩 비우는 것(6.4절): 끝없는 가짜 사건 흐름의 단위 시험(`link::waiting`)과, 쉬지 않고 stdout과 stderr에 쓰는 시험 상대의 프로세스 시험(`peer::tests`: 답하는 상대, 답하지 않는 상대, 응답 밖의 출력이 모두 `err`에 보인다). 시험 상대는 이 크레이트의 단위 시험 실행 파일 안에 `#[cfg(test)]`로 있고(`src/peer.rs`, `hbs_rpc`의 시험 상대와 같은 방식), 연결 모듈(`Link`)을 거쳐 한도 있는 감독기 아래에서 띄운다(꾸러미 S1-C 결정 19절).
- 표 시험: `peer_faults.transcript`의 모든 응답 줄과 메시지 `variants.lines`의 응답 줄을 11절의 대응에 넣어 이 표에서 쓴 기대와 견준다(`src/link.rs`의 단위 시험. invoke 본문의 이름을 쓰므로 연결 모듈 안에 있다).
- 3.3절의 표의 행마다(`args`), 8절의 표의 행마다 사례 하나(`binary`, `load`, `results`와 `src/text.rs`, `src/main.rs`의 단위 시험). 유니코드가 아닌 인자(짝 없는 서로게이트)도 사례 하나다. `run`으로 만들 수 없는 8절의 행(설치가 타입 파일을 하나만 이름 짓는 `Registry(DuplicateType)`, `Syntax { range: None }`, 저장소의 여러 오류, 찢긴 기록, 엔진 오류, fold 오류, 실행 파일 경로를 모름)은 글을 단위 시험으로만 본다. 실행 id의 열여섯 번째 `Exists`는 `run::tests`가 실제 폴더로 본다.
- 쓰기가 실패하는 `out`으로 `run`이 `Output`을 돌려주고 그 `exit_code`가 기록의 fold라는 것(13절 1, `results`, `exit`).
- 포트를 잃은 자세한 것이 실제 끝 이유라는 것: 재생 상대가 끝나는 `sim_lost`는 `stdout_closed`, 짧은 `sim_reply`의 멈춤 시험은 `deadline`, 인사 뒤 끝나는 상대는 `stdout_closed`이거나 `pipe_write_failed`다: 상대의 끝과 호스트의 다음 쓰기(`device.open`)가 경합하고, 시험은 계약이 그 사건에 허용하는 두 낱말을 받는다. `sim_lost`에는 그런 경합이 없다: 상대가 끝난 뒤 호스트의 쓰기가 파이프에 닿지 않으므로 첫 끝 이유가 `pipe_write_failed`일 수 없다(17절, 꾸러미 S1-C 결정 20절, 후속 꾸러미 S1-F2).
- 단계 전체 검토의 수정 꾸러미 S1-F3이 더한 시험(꾸러미 S1-R 판정): 6.1절의 안전화를 지나는 두 길(`scenarios::peer::a_record_that_fails_after_a_role_was_opened_safes_it_and_ends_the_session`과 단위 시험 `session::aborted::an_engine_error_after_the_roles_were_opened_safes_them_then_ends_the_session`), 안전화 결과의 줄(`scenarios::peer::a_safing_reply_that_is_not_understood_is_said_with_the_channel_it_leaves_unknown`, `scenarios::peer::a_safing_reply_that_did_not_command_the_channel_is_said_with_it`, `text::tests::the_safing_of_a_failed_run_has_its_words`), 같은 채널을 두 번 든 `device.safe`의 답(`link::tests::a_safe_reply_that_names_the_opened_channel_twice_is_not_understood`), `Closed` 거절의 끝 이유(`link::refused`의 셋), `initialize`의 `host.version`(`scenarios::peer::the_greeting_carries_the_version_run_was_given`), 받는 큐를 넘기는 시뮬레이터(`peer::tests::a_reply_is_taken_after_the_simulator_wrote_past_the_receive_queue`). `run`으로는 엔진 오류에 닿을 수 없어(계획과 레지스트리가 같은 파일에서 온다) 엔진 오류의 길은 빈 레지스트리를 준 단위 시험이고, 먼저 지은 재생 상대(`hbs-peer.exe`)를 쓴다.
- 동작 시험이 없는 것: `Reaped::Failed`의 기록(`{kind: reap}`). `hbs_rpc`의 기다림을 시험에서 실패시킬 길이 없어 그 글만 단위 시험으로 본다.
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
| 2 | `Install::sim_host`, `Install::type_files`를 더했다 | 계획: `beside`뿐. 배치를 시험할 길이 없었다 |
| 3 | `run`이 돌려주는 오류의 메시지는 `run`이 `err`에 쓴다. 실행 파일은 종료 코드만 고른다. 사용법 오류는 실행 파일이 쓴다 | 계획: `run`이 `err`를 받는다. 누가 오류 글을 쓰는지는 말하지 않았다. 위치와 발췌(ER-2)에는 파일의 바이트가 필요하고 그것은 `run`에 있다 |
| 4 | 3.3절의 규칙: 첫 인자가 명령, 뒤 계약의 명령과 선택은 `NotSupportedYet`, `-`로 시작하는 그 밖의 인자와 빈 글은 `Unknown`, 값은 다음 인자 그대로, 빈 값은 `Missing`, 둘째 테스트 파일은 `NotSupportedYet { option: "<test.hbt>" }`, 빠진 것을 보는 순서 | 계획: 다른 선택은 그 이름을 대는 사용법 오류. 세부는 없다 |
| 5 | stdout의 꼴(7.1절): `DUT 모델 없음` 줄이 맨 앞, 끝 상태 줄의 꼴, 폴더 줄 `기록: <폴더>`, 덧붙는 낱말 `, 준비 실패`와 `, 정리 실패`. 거부, 고장, 테스트 없음은 stdout에 없고 stderr의 8.5절 줄로 보인다 | OD-26: 테스트 줄 `[시뮬레이션 실행] <판정 낱말>: <제목>`, 확인됨이 아닌 끝 상태마다 줄, "DUT 모델 없음", 마지막 줄이 폴더. 결정 2절 1번: 판정 낱말 뒤에 `정리 실패`. 준비 실패를 보이는 것은 ER-3("준비 실패, 실패, 정리 실패를 다르게")에서 왔다 |
| 6 | `SkipReason::FeatureMissing`의 낱말 `필요한 기능 없음` | 설계와 용어집에 낱말이 없다(용어집: "기능 표지가 없다"). 주도 세션이 정했다(꾸러미 S1-C 결정 9절 73). 1단계에는 나오지 않는다 |
| 7 | 진단 줄의 꼴(7.3절): 칸을 맞추지 않고 빈칸 하나, `unresolved` 종류의 대괄호를 뺌, 한계 데이터를 줄 끝에 붙임, 파일의 순서, 메시지는 진단의 `message` 그대로 | 설계 6.9절의 예(칸을 맞춘 꼴). 진단 종류마다의 문장은 계약 22의 오류 말뭉치다. `hbs_plan.md` 2절은 "사용자가 보는 진단의 글은 `hbs_cli.md`가 가진다"고 적는데, 진단의 문장은 낸 크레이트의 `message`이고 계약이 아니다(`hbs_script.md` 7절, `hbs_bench.md` 6절, `hbs_catalog.md` 5.2절). 이 문서는 줄의 꼴만 가진다 |
| 8 | 실행 id는 `00000001`부터, 겹치면 하나 큰 수, 많아야 16번. `out`을 `std::path::absolute`로 절대 경로로 만든다(시뮬레이터의 작업 폴더와 입력 경로가 절대 경로여야 한다: `hbs_rpc`가 상대 경로를 거부한다). 못 지으면 `OutPath`이고 사용법 오류처럼 종료 2다(실행 폴더도 기록도 없다) | 계획: "pick a run id, next id on `Exists`, a fixed number of tries". 처음 값과 수는 없다. `OutPath`는 패키지 검토의 계약 문제 B의 5에 대한 결정이다 |
| 9 | 고장의 자세한 것(6.4절, 6.5절, 6.6절, 11.2절): 연결의 끝, 쓰기 전 거절, 한도, 알아듣지 못함은 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 낱말만 쓰고 그 값은 실제 이유다(`port_lost`, 그리고 연결의 끝이 낳은 `launch_failed`·`handshake_failed`·`open_failed`). 연결의 끝이 아닌 고장의 낱말은 이 문서가 정했다: `launch`, `protocol`, `manifest`, `reap`, 오류 응답의 종류 철자, 열기 답의 모양 어긋남(`not_understood`). `sim.advance`의 틀린 답은 시뮬레이터를 잃은 것이다(`PortLost`, `outstanding: None`). `device.close`와 `shutdown`의 실패는 기록에 들지 않고 stderr에 보인다. 8.5절의 `<까닭>` 표가 낱말마다의 글이다 | 계획: 고장 종류 다섯, 기록되는 자세한 것은 "the end reason", 한도의 `deadline`. 띄우기, 인사, 열기, 거두기의 자세한 것과 `sim.advance`·`close`·`shutdown`의 실패는 말하지 않았다. 기록 `variants.lines`의 고장 줄은 모양의 예이고 호스트의 낱말이 아니다. 포트를 잃은 이유의 목록 하나는 패키지 검토 B-F1, B-F7의 결정이다 |
| 10 | `initialize`의 판정에서 어댑터 이름과 판은 보지 않는다. `device.open`의 응답은 끝점 하나, 역할의 타입, 채널 정확히 하나여야 한다. 아니면 `open_failed`(종료 2) | 계획: `protocol`과 `manifest_sha256`을 견준다. 열기 응답의 모양은 OD-5의 시뮬레이션 세션. 채널 하나는 엔진 문서 4.4절과 같다(패키지 검토 A-F5, B-F2의 결정) |
| 11 | 받은 메시지는 모두 `Lossy`로 분류하고, 버림과 형식 위반과 시뮬레이터의 stderr를 `err`에 보인다. 기록에는 들지 않는다 | 계획에 없다. 묶음 A에는 어댑터가 보내는 메시지가 없다 |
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

1. 파일마다 따로, 받은 차례대로 처리한다. 한 파일이 실패해도 다음 파일을 처리한다(19.7절의 3). 파일마다 바이트를 읽고(`read_input`), 글로 읽고(`TextDocument::parse`), 해석하고(`hbs_script::parse`), `format`의 패치를 그 글에 적용한다.
2. `--check`가 없으면 바뀌는 파일을 다시 쓴다. 저장은 ER-7의 규칙이고 걸음은 셋이다(19.7절의 13).
   1. 비교: 대상을 다시 열어 그 바이트가 이 파일에서 읽은 바이트와 같은지 본다. 다르거나 파일이 없어졌으면 읽은 뒤 디스크에서 바뀐 것이다: 아무것도 만들거나 쓰지 않고 19.8절의 "디스크에서 바뀜" 줄을 쓴다(19.7절의 16). 대상을 열거나 읽지 못하면 이 걸음의 저장 실패다.
   2. 임시 파일 쓰기: 대상과 같은 폴더에 임시 파일 `.hbs-save-<프로세스 번호>-<n>.tmp`(`n`은 그 호출이 시작한 저장의 차례, 1부터)를 배타적으로 만들어 바이트를 쓰고 flush한다.
   3. 바꾸기: 그 파일로 대상을 바꾼다.

   실패한 저장은 옛 바이트를 남기고, 만든 임시 파일을 지우고, 반쯤 쓰인 파일을 남기지 않는다. 지우기마저 실패하면 그 임시 파일이 남고 19.8절의 줄이 그것을 말한다. stdout에는 아무것도 쓰지 않는다.
3. `--check`가 있으면 아무것도 쓰지 않는다. 바뀔 파일마다 그 경로(받은 그대로의 `Path::display` 글) 한 줄을 stdout에 쓴다(19.7절의 5). 줄 끝은 LF다. stdout에 쓰지 못하면 8.5절의 `Output` 줄을 stderr에 한 번 쓰고 그 뒤의 경로 줄은 쓰지 않는다. 종료 코드는 바뀌지 않는다(19.7절의 14).
4. 바뀌는 파일은 `format`이 패치를 준 파일이다. `format`은 바뀌는 곳에만 패치를 주므로(`hbs_script.md` 25절) 그 패치를 적용한 바이트는 읽은 바이트와 다르다. 패치가 없는 파일은 쓰지 않고 이름도 대지 않는다(19.7절의 15).
5. `format`이 `FormatRefusal::HasErrors`로 거절한 파일은 건드리지 않는다. 그 파일의 진단 가운데 층 `syntax`와 `structure`의 것을 심각도와 상관없이 진단 목록의 순서로 7.3절의 진단 줄로 stderr에 쓰고(19.7절의 12), 그 뒤에 19.8절의 거절 줄을 쓴다(19.7절의 11).
6. 읽지 못한 파일과 UTF-8이 아닌 파일은 건드리지 않고, 8.2절의 `Input(Read)` 행과 `Text { error: InvalidUtf8 }` 행의 글을 stderr에 쓴다.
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
- 진단의 `message` 글과 시스템의 글(`Read::detail`, 저장 실패의 `<detail>`). 계약은 7.3절의 경로, 위치, 심각도, 종류와 19.8절의 앞 글이다.
- 같은 파일을 가리키는 다른 글(`a.hbt`와 `.\a.hbt`)이 한 번 처리된다. 받은 글마다 따로 처리한다.
- 저장한 파일이 옛 파일의 속성과 접근 권한을 지닌다. 바꾸기로 들어온 새 파일의 것이다(`hbs_workspace.md` 3.7절 10과 같다).
- 저장의 비교와 바꾸기 사이에 다른 프로그램이 쓴 바이트도 남는다. 비교는 그 걸음 앞에 바뀐 것만 본다. 파일을 잠그지 않는다(편집기 저장과 같다, `hbs_workspace.md` 3.7절).
- 1만 줄 문서의 처리 시간. S2-N5가 재어 꾸러미 보고에 적었고, 시험은 시간을 단언하지 않는다(ACC-2.1).

### 19.6 구현 꾸러미가 닫은 것 (S2-N5, 물결 1c)

S2-N5가 이 절을 구현했다. 별도 검토 뒤 수정 회차가 하나 있었다(꾸러미 S2-N5의 `fix.md`, 결정 21절). 1단계의 박아 둔 답을 고정하던 시험(`tests/args`의 첫 인자 표)은 `fmt`가 명령이라는 새 답을 본다. 명령이 없을 때의 답(3.3절, 8.1절)을 고정하던 1단계 시험(`tests/args`의 첫 인자 표, `tests/binary`의 8.1절 행)은 수정 회차에서 새 철자 `<command>`와 새 글을 본다(19.7절의 17). 그 밖의 1단계 시험은 그대로다. 프로세스를 띄우는 시험은 `hbs_testkit::supervise`의 한도 있는 감독기 아래에서 `hbs.exe`를 `run_bounded`로 띄우고 사건(끝남)으로 촉발한다. 파일은 사례 폴더(`target\testkit\` 아래) 안의 한글과 공백이 든 폴더에 쓴다.

- `tests/fmt/args`: 19.1절의 표의 행마다 `parse_args`의 답(순서, 같은 파일 둘, `--check` 둘, `-`로 시작하는 인자, `<이름>.hbt`가 아닌 이름, 파일 없음, 첫 오류에서 멈춤, 유니코드가 아닌 인자). 실행 파일에서는 사용법 오류마다 8.1절의 메시지와 19.1절의 사용법 줄, 종료 2, 빈 stdout, 건드리지 않은 파일.
- `tests/fmt/files`: `hbs_script::fixtures::FMT_CASES`의 파일마다 정리 뒤의 바이트가 기대 파일과 같고, 다시 `--check`하면 0이다. `--check`는 바이트를 남기고, 바뀔 파일의 줄을 쓰고, 1이다. `refused`는 2이고 바이트가 그대로이며 stderr에 그 진단 줄과 거절 줄이 있다. BOM과 CRLF가 남는다(BOM과 CRLF로 쓴 `spacing`, 그리고 표준 표기인 `fixtures/s2/script/lossless/full_bom_crlf.hbt`). 이미 표준 표기인 파일은 바꾸기가 실패하도록 잡아 두어도 0이다(쓰지 않는다). 저장 실패: 잡아 둔 파일은 2, 경로와 걸음 `바꾸기`의 줄, 옛 바이트, 남지 않은 임시 파일, 그 뒤의 파일은 저장된다. 파일 여럿의 코드(0과 1, 1과 2, 읽지 못한 파일과 거절된 파일 사이의 파일들), 같은 파일 둘, UTF-8이 아닌 파일. 1만 줄 문서(S3의 테스트를 번호 붙인 제목으로 500번, 들여쓰기를 두 배로)가 감독기의 한도 안에 검사되고 1이다. 걸린 시간은 시험이 찍고 단언하지 않는다. `--check`의 경로 줄은 stdout의 바이트 전체로 본다(경로의 글과 LF). 경고(`window-not-attached`)가 있고 거절되지 않은 파일은 `--check`에서 1과 경로 줄, 쓰기에서 0과 손으로 쓴 정리 뒤의 바이트이고, 어느 쪽이든 stderr가 비었다. 경고와 오류가 있어 거절된 파일은 두 진단 줄을 목록 차례로 쓰고 거절 줄의 수는 오류의 수(1)다. 두 시험은 먼저 `hbs_script::parse`로 그 파일들의 진단이 그것임을 본다.
- `tests/fmt/calls`(이 프로세스에서 `fmt`를 부른다): 임시 파일의 이름이 이미 있어 첫 걸음이 실패하는 저장과 그 뒤의 파일(이름에 저장하는 프로세스의 번호가 들므로 자식 프로세스로는 미리 잡을 수 없다), 쓰지 못하는 출력(한 번 말하고 코드는 그대로), `hbs run`이 시험 파일을 정리하지 않는다(19.4절의 6).
- `src/`의 단위 시험: 저장의 끝(`save::tests`: 바꾸기, 읽은 뒤 바뀐 대상(같은 길이의 다른 바이트, 더 긴 것, 더 짧은 것, 빈 것, 없어진 것), 읽을 수 없는 대상(비교 걸음의 실패), 이름이 이미 있는 임시 파일, 바꿀 수 없는 대상), 읽은 뒤 디스크에서 바뀐 파일이 코드 2와 19.8절의 줄이라는 것(`fmt::tests`. 읽기와 저장 사이에 파일을 바꾸는 일은 `hbs.exe`를 띄우는 시험이 이음매 없이 일으킬 수 없다), 19.8절의 글(`text::tests`).
- 동작 시험이 없는 갈래: 임시 파일을 만든 뒤 쓰기가 실패하는 저장과, 실패한 저장의 임시 파일을 지우지 못한 경우. 시험이 이음매 없이 그것을 일으킬 길이 없다(`hbs_workspace.md` 9절과 27.12절의 확인할 것 5가 같은 갈래를 그렇게 적었다). 그 글은 단위 시험으로 본다.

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
| 17 | 명령이 없으면 `Missing { option: "<command>" }`이고 그 글은 `hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다`다. 그 뒤의 사용법 줄은 3.1절의 줄이다(위의 9) | 1단계의 `Missing { option: "run" }`과 글 "이 단계의 명령은 run 하나다"는 `fmt`가 생겨 사실이 아니다(정직성 규칙, 검토의 계약 문제 4, 결정 21절, `fix.md`의 F5). 철자는 `<test.hbt>`, `<file.hbt>`처럼 자리를 대는 글이다. 이 단계에 명령을 더하는 꾸러미(`check`, `plan`)가 이 글과 그것을 고정한 시험을 다시 맞춘다 |

### 19.8 메시지

8절의 규칙(`hbs: `로 시작, 줄 끝 LF, 아래 글이 바이트로 계약, `<경로>`는 `Path::display`의 글)을 따르는 `hbs fmt`의 메시지다. 시스템의 글(`<detail>`)은 계약이 아니다.

| 때 | 메시지 |
|---|---|
| 읽지 못한 파일 | 8.2절의 `Input(Read { path, detail })` 행: `hbs: <경로>: 파일을 읽지 못했다: <detail>` |
| UTF-8이 아닌 파일 | 8.2절의 `Text { path, error: InvalidUtf8 { .. } }` 행: `hbs: <경로>:<줄>:<칸>: UTF-8이 아니다: <바이트>` |
| `format`이 거절한 파일(진단 줄 뒤) | `hbs: <경로>: 정리하지 않았다(오류 진단 <n>개, 위에 적었다)`. `<n>`은 위에 쓴 진단 가운데 심각도 `error`인 것의 수 |
| 읽은 뒤 디스크에서 바뀌어 쓰지 않은 파일(바이트가 다르거나 없어짐) | `hbs: <경로>: 읽은 뒤 디스크에서 바뀌었다. 쓰지 않았다` |
| 저장 실패 | `hbs: <경로>: 저장하지 못했다(<걸음>): <detail>`. `<걸음>`은 `비교`(대상을 열고 읽기), `임시 파일 쓰기`(임시 파일을 만들고 쓰고 flush하기), `바꾸기`(임시 파일로 대상을 바꾸기) |
| 실패한 저장의 임시 파일을 지우지 못함(저장 실패 줄 뒤) | `hbs: <임시 파일>: 임시 파일을 지우지 못해 남았다: <detail>` |
| `--check`의 경로 줄을 stdout에 쓰지 못함 | 8.5절의 `Output` 행: `hbs: 결과를 쓰지 못했다: <detail>` |

# GEN-V 검토
- tree: 39564011ee8202f2904c0059cf4ccd29016b61b4 | lens: GEN-V | reviewer: claude

## 수행한 검증

- 환경: worktree `D:\hbstudio-wt\n4`, 같은 PowerShell 호출 안에서 `.\ops\env.ps1`를 실행했다(`hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`). `.\tools\cargo.ps1 build -p hbs_cli -p hbs_simhost -p hbs_driver_std`를 한 번 돌렸다(debug, 0). gate는 돌리지 않았다.
- 설치 배치: `target\gen\install\`에 `hbs.exe`, `hbs-sim.exe`, `hbs-driver-std.exe`를 두고 `packs\std`를 바이트 그대로 복사했다. 기록 머리에서 std의 상태는 `product`였다. `target\debug\hbs.exe`를 그대로 쓰면 `pack location product: ...\target\debug\packs: could not read`로 std 타입이 하나도 풀리지 않는다.
- 테스트용 프로젝트: `target\gen\proj\`(파일 24개, 부록). 들어 있는 것은 다음과 같다.
  - 보드 종류(DUT 타입) 셋. 같은 계열의 두 변형 nova_a와 nova_b가 공통 프로필 nova_base를 물려받는다. 셋째 orion은 레일, 역할, 명령 셋이 다른 보드다.
  - 프로젝트 팩 `lab`: 새 장비 타입 둘(`lab.dmm@1`, `lab.gpio@1`), 그룹 명령 셋(매개변수와 기본값 포함), 기술 파일 드라이버 하나.
  - 공통 명령: 팩 그룹, 그리고 테스트가 import하는 `commands\common.hbt`.
  - 보드 전용 명령: 프로필마다의 절차 파일(`dut.boot`는 세 보드가 저마다 다르게 구현하고, `dut.selftest`는 orion에만 있다).
- 명령 표: 테스트 파일 일곱 × 프로필 셋에 `fmt --check`, `check`, `plan`, `run --simulated`, `export --format junit`·`csv`를 `target\gen\matrix.ps1`로 돌렸다(표준 출력은 바이트 그대로 저장했다). 결과는 `target\gen\matrix\matrix.tsv`에 있다.
- 따로 본 것: 여러 파일 실행, `--test`(id와 제목), `--tag`, `--lang en|ko`, `--dut` 두 번.
- 실험 사본(`target\gen\exp\`): `imp`(절차 파일의 import), `duts`(목록 프로필과 절차), `code`(코드 명령 선언), `fmt`, `remove`(nova_b 지우기), `add`(vega와 nova_c 더하기), `units`(단위 공유와 충돌), `desc`(기술 파일 오류), `common`(공통 프로필 수정, 기능 배열).
- 원인은 코드에서 확인했다: `hbs_cli/src/loader.rs`, `hbs_workspace/src/derived.rs`, `hbs_plan/src/expand.rs`, `preflight.rs`, `kind.rs`, `hbs_cli/src/packs/command.rs`.
- FR의 지적 가운데 재현한 것(새 지적으로 세지 않았다):
  - FR-FNA-16: `sim = "host_only"` 코드 명령이 사전 점검 `cannot-simulate`로 종료 2다.
  - FR-FNA-14: `duts nova_a orion`이면 nova의 절차 줄을 orion의 값으로 검사해 `dut-value-missing`이 선다.
  - FR-VER 계열: JUnit의 `<failure type="fail"/>`과 `<error type="error"/>`에 이유가 없고, 가드 거부 행의 CSV `reason` 칸이 비어 있다.
- 지킨 것:
  - `%LOCALAPPDATA%\hbstudio`: 시작 전과 끝에 확인했다. 파일 하나(`ui-state.json`)뿐이고 수정 시각은 2026-11-24 그대로다.
  - `pack enable`, `pack test`, `pack list`, 벤치, GUI, 실제 AI 에이전트는 돌리지 않았다.
  - 생성물은 모두 `target\` 아래에 있다. 끝에 `git status --porcelain`이 비어 있다.

## 실습 결과 (GEN-V)

### 만든 파일

| 파일 | 내용 |
|---|---|
| `hbstudio.toml` | `lab = "=0.1.0"`을 고정한다. 타입 고정은 supply, console, can, lab.dmm, lab.gpio |
| `.hbstudio/packs/lab/pack.toml` | 팩 `lab` 0.1.0. 타입 둘, 그룹 명령 셋, 드라이버 `lab.dmm_scpi` |
| `.../types/dmm.type.toml` | `lab.dmm@1`. 고정 안전 상태 `idle`(de_energize), 열거 인자 `function`(primary). 레벨 읽기 여섯과 사건 `overload{function, detail}`. 팩 단위 셋: 제품 차원 current에 `nA`, 팩 차원 `lab.illuminance`에 `lx`·`klx`. 쌍둥이(입력 다섯) |
| `.../types/gpio.type.toml` | `lab.gpio@1`, 채널별. 역할이 고르는 안전 위치 셋(low/high/hiz)과 `BySafeSide` 효과, 상태 쌍 `drive`. 그룹 `pulse`(장비가 시간을 잰다, `later` 블록)와 `vref`(한계 종류 `vref`, 쌍둥이 정격 5 V). 사건 `edge`는 쌍둥이 규칙이 낸다 |
| `.../commands/check.hbt` | `check_voltage`(`settle` 기본 100 ms, 범위 0..5 s), `check_light`(팩 차원 인자, 기본값 100 lx와 2 klx) |
| `.../commands/toggle.hbt` | `toggle`(`count` int 1..50 = 3, `hold` = 10 ms, `repeat $count`) |
| `.../dmm.driver.toml` | `lab.dmm`의 SCPI 꼴 기술 파일과 `[sim]` |
| `commands/common.hbt` | 모든 보드의 공통 그룹 `shutdown` |
| `duts/nova_base.dut.toml` | 계열의 공통: 12 V 레일, 역할 main·uart·bus·meter, 기능 `can_bus`·`nova_family`, 모델, 절차 |
| `duts/nova_a.dut.toml` | `extends = "nova_base"` 석 줄 |
| `duts/nova_b.dut.toml` | 24 V 레일, 자기 절차 파일, 기능 셋, `[var]` 전체 |
| `duts/orion.dut.toml` | 다른 보드: 5 V 레일 v5, CAN 없음. GPIO 역할 btn(`needs pulse, vref`, `safe = "hiz"`, `limits.vref = io_ref`) |
| `duts/nova.sim.toml`, `orion.sim.toml` | 모델(배너, 전류, 시험점, 조도, CAN 프레임, 버튼, 과부하 사건) |
| `duts/nova.proc.hbt`, `nova_b.proc.hbt`, `orion.proc.hbt` | 보드마다의 `boot`. orion에만 `selftest` |
| `tests/all_boards.hbt` | 모든 보드에 돌리는 한 파일: boot·대기 전류, 시험점(팩 그룹 2회와 허용 오차), `for each`·`repeat`·`let`, `watch never`·`watch always`, `needs nova_family` |
| `tests/nova_can.hbt` | `needs can_bus`로 고른 heartbeat, `duts nova_a nova_b`로 고른 `never`, 스트림 `start`·`stop`·`attach` |
| `tests/orion_io.hbt` | 보드 전용 절차, GPIO 사건·`for`, 팩 그룹, `pulse`, 계측기 사건과 팩 단위 `nA` |
| `tests/negatives.hbt` | 일부러 실패: 전류 실패, 오지 않는 줄(`on fail continue`), 판정 없음 |
| `tests/limits_static.hbt` | 20 V: nova_a와 orion은 정적 거부, nova_b는 통과 |
| `tests/limits_orion.hbt` | 측정값을 `let`으로 받아 vref에 넣는다. 실행 때 가드가 거부한다 |
| `tests/broken.hbt` | 풀리지 않는 동작과 팩 명령 |

### 명령 표 (matrix.tsv, 종료 코드)

`fmt --check`는 모든 파일이 0이다. 팩 명령 파일 둘, `common.hbt`, 절차 파일 셋도 0이다. 처음에는 `all_boards.hbt`가 `lo=3 V` 띄어쓰기 때문에 1이었고, `hbs fmt`를 돌린 뒤 0이 되었다. `junit`과 `csv` 내보내기는 기록 폴더가 생긴 모든 칸에서 0이다. 거부된 실행도 `[run]` error 행을 내보낸다.

| 파일 | 프로필 | check | plan | run | 결과 줄 |
|---|---|---|---|---|---|
| all_boards | nova_a | 0 | 0 | 0 | 다섯 모두 Passed |
| all_boards | nova_b | 0 | 0 | 0 | 다섯 모두 Passed |
| all_boards | orion | 0 | 0 | 0 | 넷 Passed, Light는 Skipped (Required feature missing) |
| nova_can | nova_a | 0 | 0 | 0 | Heartbeat Passed, Bus quiet Passed |
| nova_can | nova_b | 0 | 0 | **1** | **Heartbeat Failed**(GEN-V-10), Bus quiet Passed |
| nova_can | orion | 1 | 1 | 2 | `role-undeclared`(GEN-V-02) |
| orion_io | nova_a, nova_b | 1 | 1 | 2 | `role-undeclared`와 unresolved 셋. 테스트 넷은 모두 Not applicable(GEN-V-02) |
| orion_io | orion | 0 | 0 | 0 | 넷 모두 Passed |
| negatives | 셋 다 | 0 | 0 | 1 | Failed, Failed, No verdict |
| limits_static | nova_a | 1 | 1 | 2 | `limit-exceeded (limit rail.vbat.max 16 V, arg:voltage 20 V)`, 사전 점검 거부 |
| limits_static | nova_b | 0 | 0 | 0 | Passed |
| limits_static | orion | 1 | 1 | 2 | `limit-exceeded (limit rail.v5.max 5.5 V ...)` |
| limits_orion | orion | 0 | 0 | 2 | Error. 기록은 `limit_refused`, `above_max`, `limit.io_ref.max` 3.6 V, got 5 V, `from arg:voltage`이고 깎아서 보내지 않았다 |
| limits_orion | nova_a, nova_b | 1 | 1 | 2 | `role-undeclared`(btn) |
| broken | 셋 다 | 1 | 1 | 2 | unresolved 둘, "preflight refused the plan (2 diagnostics)" |

### 그 밖의 명령

| 명령 | 결과 |
|---|---|
| `run all_boards nova_can --dut nova_a` | 0. 일곱 모두 Passed |
| `run all_boards nova_can orion_io --dut orion` | **2**. `nova_can.hbt:4:10 role-undeclared` 하나로 전체 거부 |
| `run all_boards orion_io --dut orion --tag smoke` | 0. 셋 Passed |
| `--test boot_idle --test "Pull-up edge after power"`(두 파일) | 0. 둘 Passed |
| `--test no_such` | 3. `no tests matched the selection` |
| `--test light`(orion에서는 기능 때문에 건너뜀) | 3 |
| `--lang ko run negatives --dut nova_b` | 1. `[시뮬레이션 실행] 실패: …`, `판정 없음: …` |
| `--lang ko check` | 진단 문장과 `[정적 검사] 건너뜀(필요한 기능 없음)`이 한국어다 |
| `--lang ko export` 대 기본 | JUnit과 CSV가 바이트로 같다 |
| `run … --dut a --dut b` | 2. `argument specified twice: --dut` |
| `plan all_boards --dut orion` | `profile orion`. 펼친 줄이 출처를 단다: `call dut.boot from procedure 2`, `$dut.rail.v5.nominal(5 V)`, `from pack lab.check_voltage@1` |

### 실험 결과

- **보드 빼기(exp\remove, nova_b의 프로필과 절차 삭제):**
  - all_boards는 nova_a와 orion에서 그대로 0이다.
  - `duts nova_a nova_b`가 든 nova_can은 nova_a에서 `dut-profile-unreadable`이고 check 1, run 2다(GEN-V-03).
  - `--dut duts\nova_b.dut.toml`은 적재 오류로 2다.
  - 처음에 지울 파일을 `nova_b*`로 골랐더니 `nova_base`까지 지워졌다. 내 실수라서 바로 되돌렸다.
- **보드 더하기(exp\add):**
  - nova_c(`extends = "nova_base"` 석 줄)는 all_boards와 nova_can에서 통과했다.
  - vega(3.3 V, 프로필·모델·절차 파일 셋)는 처음에 공통 테스트의 리터럴 때문에 둘이 실패했다. 테스트를 변수로 고친 뒤 통과했고, 그 고친 판이 지금 proj에 있다(GEN-V-09).
  - vega에 변수 하나가 빠지면 `dut-value-missing DUT profile vega_nolo has no var.tp_lo.`다.
  - 이미 있던 nova_a 실행은 바뀌지 않았다.
- **공통 부분 고치기(exp\common):**
  - nova_base의 `max_current`를 100 mA로 낮추면 nova_a의 실행이 `limit=100mA`를 보낸다. 자기 레일을 쓴 nova_b는 그대로다. 반영은 기대대로다.
  - nova_b에 `features = ["wake_line"]`만 쓰면 물려받은 기능이 사라지고 건너뜀 둘이 생기는데 종료는 0이다(GEN-V-08).
- **코드 명령(exp\code):** lab 팩에 `run`인 `lab.calibrate@1`(`sim = "host_only"`)을 더했다.
  - 팩의 타입과 그룹은 그대로 쓰인다. all_boards는 0이다.
  - 그 명령을 쓰는 테스트는 `[Preflight] cannot-simulate: lab.calibrate@1`로 2다(FR-FNA-16).
  - 프로세스는 띄우지 않았다. 코드를 보면 허용 상태 확인이 실행 줄을 짓기 전에 실패한다.
- **기술 파일(exp\desc):**
  - 원래의 `dmm.driver.toml`은 진단이 없다.
  - 안전 동작의 send를 지우면 `safe-verb-missing: lab.dmm@1.idle`, 템플릿 오류는 `key-missing`·`key-unknown`·`key-conflict`가 보인다. 종료는 0이다(GEN-V-13).

## 지적

GEN-V-01 [주요] [결함] `duts`에 프로필이 둘 이상인 테스트의 `call dut.<절차>`는 언제나 풀리지 않는다
   위치:
   - `crates/hbs_cli/src/loader.rs:1071-1075`: 목록의 프로필을 `procedures: None`으로 넘긴다.
   - `crates/hbs_workspace/src/derived.rs:528-530`: 화면 쪽도 같다.
   - `crates/hbs_plan/src/expand.rs:374-397`(`procedure_in_listed`): 목록 프로필의 절차 파일에 그 그룹이 있어야 한다.
   - 계약 `hbs_cli.md` 20.4 A8: "그 절차 파일은 읽지 않는다".
   실패 방식:
   - nova_a는 nova.proc.hbt를 물려받고, nova_b는 자기 nova_b.proc.hbt를 쓴다. 둘 다 `group boot`가 있다.
   - 테스트가 `duts nova_a nova_b`와 `call dut.boot psu=main con=uart`이면 `hbs check --dut nova_a`가 `unresolved`(7:8)이고 1이다. `duts nova_b nova_a`도 같다. `duts nova_a`만 적으면 0이다.
   - 목록 프로필의 절차 파일을 적재기가 읽지 않으므로, 프로필 전용 명령을 쓰는 테스트는 적용 프로필을 둘 이상 적을 수 없다.
   - 판정 D-7("목록의 다른 프로필은 각자 자기 절차 파일에 그 그룹이 있는지")은 A8 계약 그대로는 이룰 수 없다.
   - 기대: 목록 프로필마다 자기 절차 파일에서 그 그룹을 찾는다.
   근거: 설계 6.7절, 6.8절("`duts`의 모든 프로필에 그 그룹이 있어야 한다"), 판정 D-7, `hbs_plan.md` 4.10의 7
   확인: 명령을 돌림(exp\duts의 넷: 0 / 1 / 1 / 1. 마지막 `duts nova_a orion`은 FR-FNA-14도 재현), 코드를 읽음

GEN-V-02 [주요] [범용성] 파일 머리의 `uses`가 `duts`·`needs`와 상관없이 실행 프로필에 묶여, 한 보드의 역할을 쓰는 파일은 다른 보드에서 파일째 오류다
   위치: `.hbt` 문법(설계 6.4절: `uses`는 파일 머리에만), 결합 진단 `role-undeclared`, 여러 파일 실행의 사전 점검
   실패 방식:
   - `orion_io.hbt`의 네 테스트는 모두 `duts orion`이다. nova_a로 `check`하면 넷 다 `건너뜀(해당 없음)`인데도 `uses lab.gpio btn`의 `role-undeclared`로 1이다.
   - `nova_can.hbt`의 테스트는 `needs can_bus`와 `duts nova_a nova_b`인데도 orion에서 `uses can bus`가 오류다.
   - `hbs run all_boards nova_can orion_io --dut orion`은 그 한 줄로 계획 전체가 거부되고 2다. orion에 해당하는 9개 테스트도 돌지 않는다.
   - 그래서 공통 테스트와 보드 전용 테스트를 한 파일이나 한 실행 묶음에 둘 수 없다. 보드마다 넘길 파일 목록을 사람이 따로 관리해야 한다.
   - 기대: 해당 없는 테스트만 쓰는 역할은 그 실행에서 건너뜀과 이유가 된다. 설계 의도라면 설명서가 보드마다 파일을 나누라고 말한다.
   근거: 소유자 정의 4(공통과 프로필별 명령 셋), 설계 6.7절("목록에 없으면 건너뜀(해당 없음)"), 설계 6.4절
   확인: 명령을 돌림(matrix의 orion_io × nova, nova_can × orion, multi_orion 2)

GEN-V-03 [주요] [범용성] DUT 타입 하나를 지우면, 그 이름을 `duts`에 적은 파일은 남은 모든 보드에서 파일째 거부된다
   위치: `crates/hbs_cli/src/loader.rs`의 A8(`Listed::NotLoaded`), 진단 `dut-profile-unreadable`(`hbs_plan.md` 4.10의 14, 4.12)
   실패 방식:
   - nova_b의 파일을 지운 뒤 nova_can.hbt를 nova_a로 돌리면 `23:15 error[dut-profile-unreadable] Could not read this DUT profile.: duts\nova_b.dut.toml: could not read file: <OS 로캘 글>`이고 check 1, run 2(사전 점검 거부)다.
   - 같은 파일의 nova_a용 `Heartbeat frame`도 돌지 않는다.
   - 보드를 빼려면 그 이름을 적은 모든 `duts` 줄을 고쳐야 하고, 그전까지 남은 보드의 회귀가 막힌다.
   - 파일이 없는 경우인데 종류는 "읽지 못함"이다.
   - `needs`와 `duts` 없이 쓴 all_boards는 영향이 없었다(0).
   - 기대: 남은 보드의 실행은 돌고, 지운 이름은 그 테스트만의 정직한 진단으로 보인다.
   근거: 지시 "범용성의 뜻" 2, 설계 6.7절, OD-69 (a)
   확인: 명령을 돌림(exp\remove)

GEN-V-04 [주요] [범용성] 결과 줄과 JUnit·CSV 내보내기에 DUT 프로필이 없어 같은 테스트의 보드별 결과를 가를 수 없다
   위치: `hbs_record.md` 1167-1169행(JUnit 묶음 이름 `hbs [simulated]`, properties는 export_version·run·clock·검증, CSV 열 목록), `hbs run`의 결과 줄
   실패 방식:
   - all_boards를 nova_a, nova_b, orion으로 돌려 내보낸 JUnit 셋은 묶음 이름, classname `hbs.id`, name `boot_idle`까지 같다.
   - CSV 머리 `export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification`에 프로필 열이 없다.
   - 실행 폴더 이름(`<utc>-<id>`)과 `[Simulation run] Passed: <제목>` 줄에도 없다. 프로필은 run.jsonl 머리의 `"dut":{"name":…}`에만 있다.
   - CI가 보드별 JUnit을 모으면 같은 이름의 testcase가 셋이 되어, nova_b에서만 실패한 heartbeat가 어느 보드의 것인지 보이지 않는다.
   - 기대: 결과 줄과 내보내기가 실행 프로필(이름과 다이제스트)을 싣는다.
   근거: 지시 "범용성의 뜻" 3, 설계 7장 기록(묶음 이름에 대상), 설계 6.7절
   확인: 명령을 돌림(`logs\all_*.junit.xml`, `all_*.csv`), 계약을 읽음

GEN-V-05 [주요] [범용성] 팩 단위 기호가 모든 팩이 함께 쓰는 이름공간이라, 상관없는 팩 하나가 같은 기호를 선언하면 기존 타입이 통째로 사라진다
   위치: `hbs_schema.md` 4.6절(`SymbolTaken`, "아무것도 이기지 않는다"), `hbs_catalog.md` 16.7절(`unit-foreign`), 23.4절의 5와 6
   실패 방식:
   - (A) lab의 dmm 타입 파일이 선언한 `lx`를 같은 팩의 gpio 타입 파일이 읽기 단위로 쓰면 `unit-foreign`이고 lab.gpio가 없어진다. orion_io는 `No available pack provides lab.gpio`다. 한 팩 안의 두 타입도 단위를 나눠 쓸 수 없다.
   - (B) 테스트가 쓰지 않는 팩 `optics`(`[unit.lx]`)를 프로젝트에 더하면 `unit lx: … declared by multiple packs (lab, optics)`다. 두 팩이 다 lx를 잃고 lab.dmm이 `unit-unknown`으로 사라진다. 조도를 안 쓰는 orion의 all_boards도 `uses lab.dmm meter`가 unresolved가 되어 1이다.
   - 기호에는 팩 접두어를 붙일 수 없다. 벤더 팩 둘이 흔한 기호(`lx`, `rpm`, `dBm`)를 각자 선언하면 함께 설치할 수 없다.
   - 기대: 부딪친 단위가 그 단위를 쓰지 않는 멤버까지 지우지 않는다(이름공간, 또는 같은 차원·배율 선언의 합치기). 적어도 한 팩 안에서는 단위를 공유한다.
   근거: 설계 3장("단위는 팩이 더할 수 있다"), 설계 4장(id는 이름공간). 단위의 이름공간은 문서 없음(제안)
   확인: 명령을 돌림(exp\units A, B)

GEN-V-06 [주요] [결함] DUT 절차 파일의 `import`는 읽히지 않고, 그 그룹을 부르면 있는 파일을 "없다"고 말한다
   위치: `crates/hbs_plan/src/expand.rs:202-205`(풀리지 않은 import(`None`)를 `ImportMissing`으로 다룬다), `hbs_cli.md` 20.4 A6·A7(닫힘은 테스트 파일만)
   실패 방식:
   - 보드들이 공통 절차를 나누려고 `duts\nova.proc.hbt`에 `import 'family_common.hbt'`를 두었다. 같은 폴더에 있는 글 파일이다.
   - 테스트가 그 그룹을 `call dut.shutdown`으로 부르면 unresolved만 나고, import 줄에는 아무 진단이 없다.
   - 절차 파일 안의 그룹이 `call shutdown`을 부르면 `nova.proc.hbt:1:8 error[import-missing] The imported file is missing or is not text.`다.
   - 그래서 계열이 절차를 나누는 길은 `extends`로 절차 파일 하나를 통째로 물려받는 것뿐이다. 일부만 바꾸는 변형은 공통 그룹을 복사해야 한다. 이 실습은 공통 그룹을 `commands\common.hbt`(테스트가 import)와 팩 그룹으로 옮겼다.
   - 기대: 절차 파일의 import가 테스트 파일처럼 닫힌다. 받지 않는다면 그 import 줄에 그 사실을 적고, 읽지 않은 것을 "없음"으로 보이지 않는다.
   근거: 설계 6.8절(import 규칙), AGENTS 2절의 2와 6
   확인: 명령을 돌림(exp\imp), 코드를 읽음

GEN-V-07 [경미] [결함] 프로필에 없는 절차와 역할의 진단이, 무엇이 어느 프로필에 없는지 말하지 않는다
   위치: `crates/hbs_plan/src/kind.rs`의 `Unresolved`와 `role-undeclared` 문장(데이터 `DiagnosticData::Profile`에는 프로필 이름이 있다)
   실패 방식:
   - orion에만 있는 `call dut.selftest`를 nova_a로 검사하면 `Unresolved. The registry or type does not declare this name.`(ko: 레지스트리나 타입에 이 이름이 없다)다. 실제로는 nova_a의 절차 파일에 `selftest`가 없는 것이다.
   - GEN-V-01도 같은 문장이라, nova_b의 절차를 읽지 않은 것이 보이지 않는다.
   - `role-undeclared`는 "The DUT profile does not declare this role."뿐이다.
   - `dut-value-missing`은 설계의 본보기처럼 프로필과 이름을 든다("DUT profile vega_nolo has no var.tp_lo.").
   근거: 설계 6.9절
   확인: 명령을 돌림(en, ko)

GEN-V-08 [경미] [범용성] `extends`가 배열과 표를 합치지 않아, 변형 하나가 계열의 공통 부분을 잃기 쉽다
   위치: `hbs_bench.md` 17절(뿌리 배열과 `[var]`은 통째로 바뀐다, 역할을 지우는 키가 없다, `sim`과 `procedures`는 파일 하나)
   실패 방식:
   - (1) nova_b가 기능 하나를 더하려고 `features = ["wake_line"]`만 쓰면 `can_bus`와 `nova_family`가 사라진다. `Light sensor`와 `Heartbeat frame`이 `건너뜀(필요한 기능 없음)`이 되고 실행은 0이다. GEN-V-01과 02 때문에 남는 길인 기능 선택에서, 범위가 조용히 준다.
   - (2) 변수 셋을 바꾸려고 `[var]` 여덟 줄을 모두 다시 썼다.
   - (3) CAN 없는 nova 변형은 nova_base를 물려받을 수 없다.
   - (4) 모델이 프로필 값을 읽지 못해, 공용 nova.sim.toml이 변형을 `main.voltage >= 20 V`로 가른다.
   - 기대: 더하는 꼴이 있거나, 물려받은 원소를 잃는 덮어쓰기에 경고가 선다.
   근거: 설계 14장, 소유자 정의 4
   확인: 명령을 돌림(exp\common), 계약을 읽음

GEN-V-09 [경미] [범용성] 공통 테스트가 보드의 레일을 이름 없이 가리킬 수 없어, 레일 값을 프로필 변수로 겹쳐 적어야 한다
   위치: `hbs_bench.md` 18절(`$dut.rail.<이름>`. 역할의 레일은 읽지 않는다)
   실패 방식:
   - 레일 이름이 보드마다 다르다(vbat, v5, v3). 공통 테스트에 리터럴(`lo=3V hi=5.5V`, `main.voltage > 4 V`)을 쓰자, 새 보드 vega에서 둘이 실패했다(기록: 1.8 V fail, 3.3 V watch fail).
   - `tp_lo`, `tp_hi`, `rail_floor` 변수를 모든 프로필에 더한 뒤에야 다섯 보드가 통과했다. 레일과 변수가 따로라 한쪽만 고치면 어긋난다.
   근거: 문서 없음(제안: 역할이 대는 레일의 간접 참조, 또는 레일 이름 규약의 설명)
   확인: 명령을 돌림(exp\add vega의 두 판)

GEN-V-10 [경미] [범용성] `call`에 붙인 창은 call이 끝난 뒤부터라, 보드별 절차의 길이가 공통 테스트의 판정을 바꾼다
   위치: 설계 6.5절(`call` 줄 아래의 창)
   실패 방식:
   - `call dut.boot … within 500 ms expect bus.frame id=$dut.var.heartbeat_id`는 nova_a에서 통과, nova_b에서 실패(1)다.
   - 두 보드 모두 전원 뒤 300 ms에 프레임을 낸다. nova_b의 boot는 `wait until psu.current > 250 mA`까지 기다려 400 ms에 끝나므로, 창 [400 ms, 900 ms]의 표본이 0이다.
   - 공통 테스트는 절차 안의 동작에 창을 걸 수 없으므로, 부팅 중의 사건은 보드마다 절차 안에 따로 써야 한다.
   근거: 설계 6.5절, 소유자 정의 4
   확인: 명령을 돌림(can_nova_b 기록)

GEN-V-11 [경미] [부족] 시뮬레이션 모델이 콘솔로 보낸 명령에 답할 수 없어, 묻고 답하는 셸 테스트를 장비 없이 쓸 수 없다
   위치: `packs/std/types/console.type.toml`(쌍둥이의 `send`와 `send_line`은 `set = {}`), `hbs_bench.md` 5절(모델 조건은 레벨 읽기), `hbs_sim.md` 4.2절(쌍둥이 변수는 양과 낱말)
   실패 방식:
   - `uart.send_line text="version?"` 뒤의 응답 기대는 어느 보드에서도 참이 될 수 없다(negatives의 fail_line).
   - 보낸 글을 기억하는 상태가 없고, 콘솔 줄 같은 사건을 모델 조건에 쓰면 사전 점검 `cannot-simulate`다.
   - 부트 셸, AT 명령, 진단 명령처럼 흔한 일을 시뮬레이션으로 검증할 수 없다.
   근거: 설계 7장(DUT 모델), 지시 "볼 것" 2. 문서 없음(제안)
   확인: 명령을 돌림, 계약과 타입 파일을 읽음

GEN-V-12 [경미] [부족] std 전원 쌍둥이가 전류 제한을 모델하지 않아, 벤치에서 걸릴 테스트가 시뮬레이션에서 통과한다
   위치: `packs/std/types/supply.type.toml` `[twin]`(규칙은 `current > $ocp`의 트립 하나뿐이고 `limit`은 되읽기만 한다)
   실패 방식: nova_base의 `max_current`를 100 mA로 낮추면 `main.set limit=100mA`가 나간다. 그런데 모델이 150 mA를 몰면 `main.current`가 0.15 A로 읽히고 `Boot and idle current`(100..200 mA)가 통과한다. 실제 전원은 정전류로 바뀌거나 전압이 떨어진다.
   근거: 설계 1장("이유가 있어서 통과하거나 실패한다"), 설계 3장(쌍둥이는 데이터)
   확인: 명령을 돌림(exp\common 기록의 `main.set`과 `main.current` 줄)

GEN-V-13 [경미] [제안] 장비 없이 하는 팩과 벤치 검증의 종료 코드가 팩 오류를 말하지 않는다
   위치: `hbs_cli.md` 20.5절의 4(레지스트리 문제는 세지 않는다), 22.6절(`pack test`는 PC 저장소에 쓴다), 20.3절(`check`에 `--bench`가 없다)
   실패 방식:
   - 기술 파일의 안전 동작을 지우면 `hbs check`가 `safe-verb-missing`을 보이지만 종료는 0이다. 템플릿 오류 셋도 0이다.
   - 팩만 바꾼 커밋을 CI에서 막는 길은 PC 저장소에 쓰는 `pack test`뿐이다.
   - 벤치 파일을 창 없이 검사할 길도 없다(`check --bench`는 unknown argument). 그래서 보드를 지운 뒤 남은 `[dut.<프로필>.wiring]`을 볼 수 없다.
   근거: 문서 없음(제안)
   확인: 명령을 돌림(exp\desc)

GEN-V-14 [경미] [제안] 여러 프로필의 실행과 결과 비교를 도구가 돕지 않는다
   위치: 설계 6.7절("프로필을 바꿔 가며 돌리는 일은 실행 바깥의 일"), `hbs run`의 `--dut` 하나
   실패 방식: `--dut`를 두 번 쓰면 2다. 보드 셋을 돌리려고 실행 셋, 폴더 셋, 내보내기 여섯을 스크립트로 짰다(matrix.ps1). 프로필별 결과를 나란히 보이는 명령이나 화면이 없다. GEN-V-04와 겹쳐, CI에서 보드별 회귀표를 만들 수 없다.
   근거: 설계 6.7절. 문서 없음(제안)
   확인: 명령을 돌림

## 잘 되어 있는 것

- **새 장비 타입.** 기본 다섯 밖의 타입 둘을 제품 코드를 고치지 않고 팩 데이터만으로 붙였다. 적재, 정적 검사, 계획, 시뮬레이션, 기록, 내보내기가 std 타입과 같은 길로 돌았다.
  - lab.dmm: 고정 안전 상태, 열거 주 인자, 레벨 여섯, 필드 둘의 사건, 제품 차원에 더한 `nA`와 팩 차원의 `lx`·`klx`.
  - lab.gpio: 역할이 고르는 안전 위치, 안전 쪽에 따른 효과, 상태 쌍, 장비가 시간을 재는 동작과 `later`, 한계 종류와 쌍둥이 정격, 쌍둥이 규칙의 사건.
  - 기록 머리에 팩 단위, 팩 상태(`not_enabled`), 역할별 원천이 실렸다.
- **보드 전용 명령.** 같은 이름 `dut.boot`를 보드마다 다르게 구현할 수 있다. `plan`이 어느 절차에서 펼쳤는지와 `$dut` 값의 출처를 줄마다 보인다(`from procedure 2`, `$dut.rail.v5.nominal(5 V)`). 전용 절차를 `needs gpio_button`으로 고르면, 없는 보드에서 깔끔하게 건너뛴다.
- **멀티 프로필의 기본 길.** `duts` 없이, 또는 `needs`로 고른 한 파일(all_boards)이 nova_a, nova_b, orion, 그리고 나중에 더한 vega와 nova_c에서 그대로 돌았다.
  - 계열 변형 추가는 석 줄 파일이다.
  - 공통 프로필을 고치면 물려받은 변형에만 반영된다.
  - 변수가 빠진 새 보드는 `dut-value-missing`이 이름과 함께 막는다.
  - 기록 머리에 실행 프로필과 사슬의 파일이 모두 입력으로 남는다.
- **한계.** 같은 파일의 20 V가 nova_a와 orion에서는 그 프로필의 레일 이름과 값으로 정적 거부되고, nova_b에서는 통과한다. 정적으로 보이지 않는 측정값은 가드가 한계 이름, 출처, 값과 함께 실행 때 거부한다(`limit_refused`). 깎아서 보내지 않는다.
- **판정.** 실패(1), 오류(2), 판정 없음, 건너뜀의 이유, 선택이 비었을 때(3)가 설계대로다. JUnit은 판정 없음을 `no_verdict_line`, 건너뜀을 `feature_missing`인 skipped로 싣고, en과 ko에서 바이트가 같다.
- **코드와 기술 파일.** 코드 명령을 더해도 같은 팩의 기술 파일 선언은 계속 쓰인다. 허용되지 않은 팩은 실행 줄을 짓기 전에 거부되어 아무것도 띄우지 않는다. 새 타입의 SCPI 꼴 기술 파일은 `check`가 줄과 칸, 종류와 함께 검사한다.

## 확인하지 못한 것

- 지시 "범용성의 뜻" 5(화면) 전부: 프로필을 바꿀 때 명령 패널, 완성, 문제 패널, 계획, 실행 설정이 따라가는지, 어느 프로필인지 늘 보이는지. GUI를 띄우지 않았다. 소유자 확인 필요다.
- 벤치 실행, 벤치 파일의 프로필별 배선, 지운 보드를 가리키는 벤치. 명령줄에 장비 없이 벤치를 검사하는 길이 없다.
- `hbs pack test`, `pack enable`, `pack list`(PC 저장소를 쓰거나 만들 수 있어 돌리지 않았다). 그래서 lab.dmm_scpi의 적합성, 코드 명령의 실제 실행, 허용 뒤 `host_only`의 시뮬레이션은 보지 못했다.
- 릴리스 빌드(debug만 지었다), 실장비.

## 부록: 테스트용 프로젝트 (GEN-V)

뿌리는 `target\gen\proj\`이다. 모든 파일은 LF, ASCII, BOM이 없다. 실행 기록, 실험 사본, 명령 표의 생성물은 `target\gen\runs\`, `exp\`, `matrix\`, `logs\`에 있고 프로젝트에 넣지 않는다. 실행할 때는 `hbs.exe` 옆에 `packs\std`가 있는 설치 배치가 필요하다.

### hbstudio.toml
```toml
schema = 1

[pack]
lab = "=0.1.0"

[type]
supply = 1
console = 1
can = 1
"lab.dmm" = 1
"lab.gpio" = 1
```

### .hbstudio/packs/lab/pack.toml
```toml
id = "lab"
version = "0.1.0"
host_api = "^1"
license = "MIT"
files = [
    "pack.toml",
    "types/dmm.type.toml",
    "types/gpio.type.toml",
    "commands/check.hbt",
    "commands/toggle.hbt",
    "dmm.driver.toml",
]

[[type]]
file = "types/dmm.type.toml"

[[type]]
file = "types/gpio.type.toml"

[[command]]
id = "lab.check_voltage@1"
file = "commands/check.hbt"

[[command]]
id = "lab.check_light@1"
file = "commands/check.hbt"

[[command]]
id = "lab.toggle@1"
file = "commands/toggle.hbt"

[[driver]]
id = "lab.dmm_scpi"
implements = ["lab.dmm@1"]
groups = []
transports = ["tcp"]
descriptor = "dmm.driver.toml"
```

### .hbstudio/packs/lab/types/dmm.type.toml
```toml
type = "lab.dmm@1"
title = "Bench multimeter (test pack)"
help = "Invented multimeter type for the GEN-V practice. Measures only; idle is the safe state."
per_channel = false
safe = { verb = "idle", confirm = "mode == idle" }

[unit.nA]
dimension = "current"
factor = "0.000000001"

[unit.lx]
dimension = "lab.illuminance"
factor = "1"

[unit.klx]
dimension = "lab.illuminance"
factor = "1000"

[verb.configure]
effect = "setpoint"
confirmed_by = "mode"
help = "Selects the measuring function"
[verb.configure.param.function]
type = "(dcv|dci|ohm|temp|lux)"
primary = true

[verb.idle]
effect = "de_energize"
confirmed_by = "mode"

[verb.autozero]
effect = "stimulate"

[reading.mode]
class = "level"
values = ["idle", "dcv", "dci", "ohm", "temp", "lux", "unknown"]
not_known = ["unknown"]
origin = "setpoint_readback"
poll_period = "100 ms"

[reading.dcv]
class = "level"
unit = "V"
origin = "measured"
poll_period = "50 ms"

[reading.dci]
class = "level"
unit = "A"
origin = "measured"
poll_period = "50 ms"

[reading.ohm]
class = "level"
unit = "ohm"
origin = "measured"
poll_period = "200 ms"

[reading.temp]
class = "level"
unit = "degC"
origin = "measured"
poll_period = "500 ms"

[reading.light]
class = "level"
unit = "lx"
origin = "measured"
poll_period = "200 ms"

[reading.overload]
class = "event"
origin = "measured"
default_field = "function"
[reading.overload.field.function]
values = ["dcv", "dci", "ohm", "temp", "lux"]
[reading.overload.field.detail]
type = "text"

[twin]
state = { mode = "idle" }
input = { v = "0 V", i = "0 A", r = "0 ohm", t = "25 degC", lux = "0 lx" }
[twin.verb.configure]
set = { mode = "{function}" }
[twin.verb.idle]
set = { mode = "idle" }
[twin.verb.autozero]
set = {}
[twin.reading.mode]
value = "mode"
[twin.reading.dcv]
value = "v"
[twin.reading.dci]
value = "i"
[twin.reading.ohm]
value = "r"
[twin.reading.temp]
value = "t"
[twin.reading.light]
value = "lux"
```

### .hbstudio/packs/lab/types/gpio.type.toml
```toml
type = "lab.gpio@1"
title = "GPIO pin (test pack)"
help = "Invented GPIO adapter pin for the GEN-V practice. The role names its safe position."
per_channel = true
limit_kinds = ["vref"]

[safe.position.low]
verb = "drive_low"
confirm = "level == low"
[safe.position.high]
verb = "drive_high"
confirm = "level == high"
[safe.position.hiz]
verb = "release"
confirm = "level == hiz"

[verb.drive_low]
effect = { toward_safe = "de_energize", otherwise = "energize" }
confirmed_by = "level"
pair = "drive"

[verb.drive_high]
effect = { toward_safe = "de_energize", otherwise = "energize" }
confirmed_by = "level"
pair = "drive"

[verb.release]
effect = { toward_safe = "de_energize", otherwise = "energize" }
confirmed_by = "level"
pair = "drive"

[reading.level]
class = "level"
values = ["low", "high", "hiz", "unknown"]
not_known = ["unknown"]
origin = "setpoint_readback"
poll_period = "20 ms"

[reading.pin_voltage]
class = "level"
unit = "V"
origin = "measured"
poll_period = "20 ms"

[reading.edge]
class = "event"
origin = "measured"
[reading.edge.field.dir]
values = ["rising", "falling"]

[group.pulse.verb.pulse]
effect = "energize"
pair = "drive"
timing = "device_timed"
timed_by = "width"
[group.pulse.verb.pulse.param.width]
type = "duration"
range = "1 ms .. 10 s"

[group.vref.verb.set_vref]
effect = "setpoint"
confirmed_by = "vref"
[group.vref.verb.set_vref.param.voltage]
type = "voltage"
limit = "vref"
[group.vref.reading.vref]
class = "level"
unit = "V"
origin = "setpoint_readback"
poll_period = "100 ms"

[twin]
state = { level = "hiz", vref = "3.3 V" }
input = { v_pin = "0 V" }
groups = ["pulse", "vref"]
[twin.verb.drive_low]
set = { level = "low" }
[twin.verb.drive_high]
set = { level = "high" }
[twin.verb.release]
set = { level = "hiz" }
[twin.verb.pulse]
set = { level = "high" }
later = [{ after = "{width}", set = { level = "low" } }]
[twin.verb.set_vref]
set = { vref = "{voltage}" }
[twin.reading.level]
value = "level"
[twin.reading.pin_voltage]
value = "v_pin"
[twin.reading.vref]
value = "vref"
[twin.rating.vref]
max = "5 V"
[[twin.rule]]
when = ["v_pin > 2 V"]
emit = { edge = { dir = "rising" } }
```

### .hbstudio/packs/lab/commands/check.hbt
```
group check_voltage
  about Selects DC volts, waits for the reading to settle, then judges it against a window
  param meter lab.dmm
  param lo voltage
  param hi voltage
  param settle duration in 0 s .. 5 s = 100 ms
    about Time between selecting the function and reading
  meter.configure function=dcv
  wait $settle
  expect meter.dcv in $lo .. $hi

group check_light
  about Measures illuminance in the pack's own unit
  param meter lab.dmm
  param lo lab.illuminance = 100 lx
  param hi lab.illuminance = 2 klx
  meter.configure function=lux
  expect meter.light in $lo .. $hi
```

### .hbstudio/packs/lab/commands/toggle.hbt
```
group toggle
  about Drives a pin high and low a number of times
  param pin lab.gpio
  param count int in 1 .. 50 = 3
  param hold duration in 1 ms .. 1 s = 10 ms
  repeat $count
    pin.drive_high
    wait $hold
    pin.drive_low
    wait $hold
```

### .hbstudio/packs/lab/dmm.driver.toml
```toml
# hbs-descriptor 1
# GEN-V practice only: invented SCPI-like multimeter commands. No real instrument is claimed.
framing = { kind = "scpi", terminator = "\n", reply_timeout = "500 ms", opc = false }
transport = { kind = "tcp" }
open_effects = ["bytes"]
identify = { query = "*IDN?", reply = "{maker},{model},{serial},{firmware}" }

[verb.configure]
send = "FUNC {function:word}"

[verb.idle]
send = "CONF:IDLE"

[verb.autozero]
send = "ZERO:AUTO ONCE"

[reading.mode]
query = "CONF?"
reply = "{mode:word}"
map = { IDLE = "idle", DCV = "dcv", DCI = "dci", OHM = "ohm", TEMP = "temp", LUX = "lux" }

[reading.dcv]
query = "MEAS:VOLT:DC?"
reply = "{dcv:dec(6,V)}"

[reading.dci]
query = "MEAS:CURR:DC?"
reply = "{dci:dec(9,A)}"

[reading.ohm]
query = "MEAS:RES?"
reply = "{ohm:dec(3,ohm)}"

[reading.temp]
query = "MEAS:TEMP?"
reply = "{temp:dec(2,degC)}"

[reading.light]
query = "MEAS:LUX?"
reply = "{light:dec(1,lx)}"

[sim]
state = { mode = "idle", zeroed = false }
"*IDN?" = { reply = "EXAMPLE,DMM,EXAMPLE0001,1" }
"FUNC {f:word}" = { set = { mode = { capture = "f" } } }
"CONF:IDLE" = { set = { mode = "idle" } }
"ZERO:AUTO ONCE" = { set = { zeroed = true } }
"CONF?" = { reply = "{mode:word}", map = { idle = "IDLE", dcv = "DCV", dci = "DCI", ohm = "OHM", temp = "TEMP", lux = "LUX" } }
"MEAS:VOLT:DC?" = { reply = "0.000000" }
"MEAS:CURR:DC?" = { reply = "0.000000000" }
"MEAS:RES?" = { reply = "0.000" }
"MEAS:TEMP?" = { reply = "25.00" }
"MEAS:LUX?" = { reply = "0.0" }
```

### commands/common.hbt
```
group shutdown
  about Common to every board: switch the supply off and confirm it
  param psu supply
  psu.off
  expect psu.output == off
```

### duts/nova_base.dut.toml
```toml
schema = 1
name = "nova_base"
features = ["can_bus", "nova_family"]
sim = "nova.sim.toml"
procedures = "nova.proc.hbt"
safe_order = ["main"]

[rail.vbat]
nominal = "12 V"
min = "9 V"
max = "16 V"
max_current = "1 A"

[role.main]
type = "supply"
feeds = "vbat"

[role.uart]
type = "console"
[role.uart.target]
baud = 115200

[role.bus]
type = "can"

[role.meter]
type = "lab.dmm"

[var]
banner = "NOVA BOOT"
tp_nominal = { quantity = "3.3 V" }
tp_lo = { quantity = "3 V" }
tp_hi = { quantity = "3.6 V" }
rail_floor = { quantity = "9 V" }
idle_lo = { quantity = "100 mA" }
idle_hi = { quantity = "200 mA" }
heartbeat_id = 0x100
```

### duts/nova_a.dut.toml
```toml
schema = 1
name = "nova_a"
extends = "nova_base"
```

### duts/nova_b.dut.toml
```toml
schema = 1
name = "nova_b"
extends = "nova_base"
procedures = "nova_b.proc.hbt"
features = ["can_bus", "nova_family", "wake_line"]

[rail.vbat]
nominal = "24 V"
min = "18 V"
max = "32 V"
max_current = "2 A"

[var]
banner = "NOVA BOOT"
tp_nominal = { quantity = "3.3 V" }
tp_lo = { quantity = "3 V" }
tp_hi = { quantity = "3.6 V" }
rail_floor = { quantity = "18 V" }
idle_lo = { quantity = "250 mA" }
idle_hi = { quantity = "350 mA" }
heartbeat_id = 0x100
```

### duts/orion.dut.toml
```toml
schema = 1
name = "orion"
features = ["gpio_button"]
sim = "orion.sim.toml"
procedures = "orion.proc.hbt"
safe_order = ["btn", "main"]

[rail.v5]
nominal = "5 V"
min = "4.5 V"
max = "5.5 V"
max_current = "500 mA"

[limit.io_ref]
min = "1.8 V"
max = "3.6 V"

[role.main]
type = "supply"
feeds = "v5"

[role.uart]
type = "console"

[role.meter]
type = "lab.dmm"

[role.btn]
type = "lab.gpio"
needs = ["pulse", "vref"]
safe = "hiz"
[role.btn.limits]
vref = "io_ref"

[var]
banner = "ORION READY"
tp_nominal = { quantity = "5 V" }
tp_lo = { quantity = "4.5 V" }
tp_hi = { quantity = "5.5 V" }
rail_floor = { quantity = "4.5 V" }
idle_lo = { quantity = "40 mA" }
idle_hi = { quantity = "80 mA" }
```

### duts/nova.sim.toml
```toml
schema = 1

# Nova family model. One file for both variants: the 24 V variant (nova_b) is told
# apart only by the supply voltage, because a model cannot read the profile's values.

[[rule]]
when = ["main.output == on", "main.voltage >= 9 V", "main.voltage < 20 V"]
after = "200 ms"
emit = { role = "uart", line = "NOVA BOOT" }
draw = { role = "main", current = "150 mA" }

[[rule]]
when = ["main.output == on", "main.voltage >= 20 V"]
after = "400 ms"
emit = { role = "uart", line = "NOVA BOOT" }
draw = { role = "main", current = "300 mA" }

# The test point the meter probes.
[[rule]]
when = ["main.output == on", "main.voltage >= 9 V"]
after = "50 ms"
draw = { role = "meter", v = "3.3 V" }

# A light sensor on the fixture, lit while the board is powered.
[[rule]]
when = ["main.output == on"]
after = "0 s"
draw = { role = "meter", lux = "500 lx" }

# Heartbeat frame after boot.
[[rule]]
when = ["main.output == on", "main.voltage >= 9 V"]
after = "300 ms"
emit = { role = "bus", frame = { id = "0x100", data = 'hex"AA 55"', dlc = "2" } }
```

### duts/orion.sim.toml
```toml
schema = 1

# Orion: a different board. 5 V rail, no CAN, a button input wired to a GPIO pin.

[[rule]]
when = ["main.output == on", "main.voltage >= 4.5 V"]
after = "300 ms"
emit = { role = "uart", line = "ORION READY" }
draw = { role = "main", current = "60 mA" }

[[rule]]
when = ["main.output == on", "main.voltage >= 4.5 V"]
after = "50 ms"
draw = { role = "meter", v = "5 V" }

# The board pulls the button line up once it runs; the pin twin reports the edge.
[[rule]]
when = ["main.output == on", "main.voltage >= 4.5 V"]
after = "400 ms"
draw = { role = "btn", v_pin = "3.3 V" }

# Pressing the button (driving the pin high) makes the firmware print a line.
[[rule]]
when = ["main.output == on", "btn.level == high"]
after = "20 ms"
emit = { role = "uart", line = "BTN DOWN" }

# Resistance range on an open fixture: the meter reports an overload.
[[rule]]
when = ["meter.mode == ohm"]
after = "10 ms"
emit = { role = "meter", overload = { function = "ohm", detail = "open circuit" } }
```

### duts/nova.proc.hbt
```
group boot
  about Nova family boot: rail to nominal, output on, banner within 1 s
  param psu supply
  param con console
  psu.set voltage=$dut.rail.vbat.nominal limit=$dut.rail.vbat.max_current
  psu.on
    within 1 s
      expect con.line contains $dut.var.banner
```

### duts/nova_b.proc.hbt
```
group boot
  about Nova B boot: the 24 V variant boots slower and checks the inrush settles
  param psu supply
  param con console
  psu.set voltage=$dut.rail.vbat.nominal limit=$dut.rail.vbat.max_current
  psu.on
    within 2 s
      expect con.line contains $dut.var.banner
  wait until psu.current > 250 mA timeout 1 s
```

### duts/orion.proc.hbt
```
group boot
  about Orion boot: 5 V rail, banner within 1 s
  param psu supply
  param con console
  psu.set voltage=$dut.rail.v5.nominal limit=$dut.rail.v5.max_current
  psu.on
    within 1 s
      expect con.line contains $dut.var.banner

group selftest
  about Orion only: press the button through the GPIO pin and wait for the firmware line
  param pin lab.gpio
  param con console
  pin.set_vref voltage=3.3V
  pin.drive_high
    within 200 ms
      expect con.line contains "BTN DOWN"
  pin.release
```

### tests/all_boards.hbt
```
import '../commands/common.hbt'
uses supply main
uses console uart
uses lab.dmm meter

# One file for every board. Board differences live in the profiles (values) and in
# each profile's procedures file (dut.boot). Common groups come from commands/common.hbt.

test Boot and idle current
  id boot_idle
  about Boot through the board's own procedure, then judge the idle current from its profile
  tags smoke
  call dut.boot psu=main con=uart
  wait 300 ms
  expect main.current in $dut.var.idle_lo .. $dut.var.idle_hi
  teardown
    call shutdown psu=main

test Test point voltage
  id test_point
  tags smoke meter
  call dut.boot psu=main con=uart
  call lab.check_voltage meter=meter lo=$dut.var.tp_lo hi=$dut.var.tp_hi
  call lab.check_voltage meter=meter lo=$dut.var.tp_lo hi=$dut.var.tp_hi settle=20ms
  expect meter.dcv == $dut.var.tp_nominal +- 5 %
  teardown
    call shutdown psu=main

test Measurement series
  id series
  tags meter
  call dut.boot psu=main con=uart
  meter.configure function=dcv
  for each settle in 10 ms, 50 ms, 200 ms
    wait $settle
    expect meter.dcv == $dut.var.tp_nominal +- 2 %
  repeat 3
    let v = meter.dcv
    expect meter.dcv > 1 V
  teardown
    meter.idle
    call shutdown psu=main

test Soak without panic
  id soak
  tags soak
  watch never uart.line contains "PANIC"
  watch always main.voltage > $dut.var.rail_floor
  setup
    call dut.boot psu=main con=uart
  wait 2 s
  expect main.output == on
  teardown
    call shutdown psu=main

test Light sensor on the nova fixture
  id light
  tags meter
  needs nova_family
  call dut.boot psu=main con=uart
  call lab.check_light meter=meter
  expect meter.light == 0.5 klx +- 10 %
  teardown
    call shutdown psu=main
```

### tests/nova_can.hbt
```
import '../commands/common.hbt'
uses supply main
uses console uart
uses can bus

# CAN tests for the boards that have a bus. Selection by feature (needs can_bus), not by
# naming profiles: a `duts` line with two or more profiles cannot call `dut.boot` (GEN-V-01).

test Heartbeat frame
  id heartbeat
  tags smoke can
  needs can_bus
  call dut.boot psu=main con=uart
    within 500 ms
      expect bus.frame id=$dut.var.heartbeat_id
  bus.send id=0x200 data=hex"01 02"
  teardown
    call shutdown psu=main

test Bus quiet while powered off
  id quiet
  tags can
  duts nova_a nova_b
  start bus.log as trace
    within 0 s .. 200 ms full
      never bus.frame id=0x100
  stop trace
  attach trace
```

### tests/orion_io.hbt
```
import '../commands/common.hbt'
uses supply main
uses console uart
uses lab.gpio btn
uses lab.dmm meter

test Button self test
  id selftest
  tags smoke io
  duts orion
  call dut.boot psu=main con=uart
  call dut.selftest pin=btn con=uart
  teardown
    call shutdown psu=main

test Pull-up edge after power
  id edge
  tags io
  duts orion
  main.set voltage=5V limit=500mA
  main.on
    within 1 s
      expect btn.edge.dir == rising
    within 500 ms .. 1 s
      expect btn.pin_voltage > 3 V for 100 ms
  teardown
    main.off

test Toggle and pulse
  id toggle
  tags io
  duts orion
  call dut.boot psu=main con=uart
  call lab.toggle pin=btn count=4
  btn.pulse width=50ms
    within 0 s .. 100 ms
      expect btn.level == low
  teardown
    btn.release
    call shutdown psu=main

test Meter overload event
  id overload
  tags meter
  duts orion
  meter.configure function=ohm
    within 100 ms
      expect meter.overload == ohm
      expect meter.overload.detail contains "open"
  meter.configure function=dci
  expect meter.dci < 100 nA
  teardown
    meter.idle
```

### tests/negatives.hbt
```
import '../commands/common.hbt'
uses supply main
uses console uart
uses lab.dmm meter

# Deliberate failures. Every board: the expected verdicts are in the GEN-V report.

test Deliberate current failure
  id fail_current
  tags negative
  call dut.boot psu=main con=uart
  wait 300 ms
  expect main.current < 1 mA
  teardown
    call shutdown psu=main

test Line that never comes
  id fail_line
  tags negative
  on fail continue
  step Power
    call dut.boot psu=main con=uart
  step Ask for a line the firmware never prints
    uart.send_line text="version?"
      within 300 ms
        expect uart.line contains "NEVER PRINTED"
  step Runs after the failure because of on fail continue
    expect main.output == on
  teardown
    call shutdown psu=main

test Nothing judged
  id no_verdict
  tags negative
  meter.configure function=dcv
  teardown
    meter.idle
```

### tests/limits_static.hbt
```
uses supply main

# One file, two answers: 20 V is over nova_a's rail (max 16 V) and inside nova_b's
# (max 32 V). Orion has no rail vbat and a 5.5 V maximum.

test Twenty volts on the rail
  id over_rail
  tags negative limits
  main.set voltage=20V limit=500mA
  main.on
  wait 100 ms
  expect main.voltage == 20 V +- 1 %
  teardown
    main.off
```

### tests/limits_orion.hbt
```
import '../commands/common.hbt'
uses supply main
uses console uart
uses lab.gpio btn
uses lab.dmm meter

# Orion only. A value the static check cannot see goes over the pin's reference limit
# (limit.io_ref max 3.6 V): the guard must refuse it at run time, not clip it.

test Reference from a measured value
  id vref_refused
  tags negative limits
  duts orion
  call dut.boot psu=main con=uart
  meter.configure function=dcv
  let measured = meter.dcv
  btn.set_vref voltage=$measured
  teardown
    meter.idle
    call shutdown psu=main
```

### tests/broken.hbt
```
uses supply main
uses lab.dmm meter

# Lines the registry cannot resolve. Kept as text; the run must refuse, not skip them.

test Unknown verb and unknown pack command
  id unresolved
  tags negative
  main.frobnicate level=3
  call lab.no_such_group meter=meter
  expect meter.dcv > 1 V
```

### 회귀 fixture로 넣을 때의 기대 (위 명령 표와 같다)

- nova_can × nova_b의 run은 1(Heartbeat Failed)이고, 이것이 기대값이다(GEN-V-10).
- GEN-V-01, 02, 03, 05, 06을 고치면 orion_io × nova, nova_can × orion, multi_orion의 기대 코드와 `nova_can.hbt`의 머리 주석을 다시 정해야 한다.
- 실험 사본(`exp\imp`, `duts`, `remove`, `add`, `units`, `desc`, `common`, `code`)은 위 파일에서 고친 곳만 다르다. 각 실험에서 바꾼 것은 "실습 결과"와 각 지적의 "실패 방식"에 적었다.

REVIEW GEN-V 39564011 findings=14

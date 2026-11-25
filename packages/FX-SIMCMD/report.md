# FX-SIMCMD 보고
- rev: 16 | package: FX-SIMCMD | status: done
- branch: pkg/FX-SIMCMD | commit: 882fe09be3c4b147760c33ce50ff0b7a5ca80e4e | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**지적별로 한 일**(공통 규칙 5절).
- FR-FNA-16(D-8)의 `hbs_cli` 몫, FX-ENG3 요청 1의 판정: **고침.**
  - 시험(`crates/hbs_cli/tests/fx_simcmd`):
    - `a_host_only_code_command_runs_to_its_verdict_and_record`
    - `without_host_only_the_command_cannot_be_simulated`
    - `without_a_pc_store_the_command_is_refused_with_the_reason`
    - `a_command_process_past_its_limit_is_ended_and_its_line_errs_with_the_reason`
    - `the_engine_mode_runs_the_command_too`
  - `tests/fx_gen`의 `code` 칸은 기대를 바꿨다.
- 이의: 없음.

**고치기 전 코드에서 실패하는 것(변이).** 실제로 돌려 확인하고 되돌렸다. `run.rs`를 옛 모양으로 되돌렸다: 시뮬레이션에서는 허락을 세우지 않고, 대상은 `Simulated { model }`다. 그러자 넷이 실패했다.
- `a_host_only_…`: 종료 2, `hbs: [사전 점검] code-host-unavailable: acme.adc_read@1`.
- `a_command_process_past_…`: 사전 점검이 거부해 한도까지 가지 않았다.
- `the_engine_mode_…`: `run.finished`의 종료 코드가 2.
- `fx_gen::the_pack_types_at_run_time`: 까닭 없는 `code-host-unavailable: lab.sample@1`.

`without_host_only_…`는 옛 코드에서도 통과한다. 수용 기준 2는 지금 동작을 지키는 시험이다. 잡는 변이는 아래와 같다.
- 사전 점검이 선언보다 허락을 먼저 보는 것. 그러면 `code-host-unavailable`가 되거나, 명령이 돈다.
- 호스트가 `host_only`가 아닌 명령까지 허락해 띄우는 것. 그러면 일지가 생긴다.

**한 일**
- `src/run.rs`
  - 허락: 시뮬레이션에서도 `required_commands`의 명령마다 `packs::command::selected`로 허락을 세운다. 벤치와 같은 규칙이다. `host_only`를 선언한 명령만 본다(`sim_commands::runs_in_simulation`).
  - 허용 기록은 설치가 주는 PC 저장소(`Install::machine_root`)에서 읽는다. `hbs.exe`와 엔진 모드는 이미 준다.
  - 저장소가 없으면 그 까닭이 거절에 실린다.
  - 사전 점검 대상은 `PreflightTarget::SimulatedCommands { model, admitted }`이다.
  - 허락한 `Program`을 세션의 `Launch::commands`로 넘긴다.
  - 선택과 적재 요청은 고치지 않았다.
- `src/sim_commands.rs`(새 모듈): 시뮬레이션 세션의 명령 프로세스 호스트.
  - 띄우는 법은 벤치와 같다: argv, 팩마다 연결 하나(`hbs_link::command::PackProcess`, 트리 소유).
  - 같은 팩의 다음 호출은 그 연결을 다시 쓴다.
  - 콜백을 엔진 입력으로 바꾸고, 엔진의 답을 프로세스에 쓴다.
  - 측정 출력은 콜백 증거와 대조한다.
  - 실제 시간 한도 `PROCESS_LIMIT`를 둔다.
  - 끝에는 프로세스마다 stdin을 닫고 `reap`까지 기다린다.
- `src/session.rs`
  - `perform`이 `Effect::Command`를 잇는다.
  - 잇지 못하면 그 호출의 `Finished`를 다음 입력 자리에서 엔진에 준다.
  - `next_effect`는 엔진이 명령을 기다리는 동안 세 가지를 함께 섬긴다: 제어 통로, 시뮬레이터의 스트림과 끝, 명령 프로세스. 그 기다림은 한도까지다.
  - 콜백 `Invoke`는 엔진의 `Call`이 되어 기존 교환으로 쌍둥이에 간다. 가드를 지난다.
  - 콜백 `Wait`는 엔진의 `WaitUntil`이 되어 `sim.advance`로 간다.
  - 중단 길에서는 명령 연결을 버린다. 소유한 트리가 끝난다.
- `src/packs/command/values.rs`: `finished_on`을 더했다(넓히기만 함).
  - 실행 시계를 받는다. 측정보다 낮은 출처의 출력에 그 시계를 찍는다. 시뮬레이션의 시계는 가상이다.
  - 기존 `finished`는 그 함수에 `Engine`을 주어 부른다. 벤치는 그대로다.
- 계약: `docs/interfaces/hbs_cli.md`.
  - 「5단계 계약 39 · 코드 명령」 아래에 하위 절 「시뮬레이션 실행의 `host_only` 코드 명령」을 새로 두었다. 파일 끝이 아니다.
  - 20.7절 표의 8행에 대상 `SimulatedCommands`를 적었다.
- fixture
  - 새 `fixtures/s9/sim_command`: `hbstudio.toml`, 팩 `.hbstudio/packs/acme/pack.toml`, `duts/adc_board.dut.toml`, `tests/adc.hbt`, 손 대화록 `transcripts/adc_read.transcript`와 `adc_stall.transcript`.
  - `fixtures/s8/multi_profile/tests/code.hbt`: 주석만 바꿨다.

**새 화면·명령줄 글(두 언어). 상태 낱말이 아니다.**
- 허락 실패 까닭(저장소 없음):
  - en: `the run was given no PC store, so no pack permission can be read`
  - ko: `실행에 PC 저장소가 주어지지 않아 팩 허용을 읽을 수 없음`
  - 기록에는 영어 까닭이 실린다(FR-VER-5).
- 한도 초과 콘솔 줄:
  - en: `hbs: <명령 id>: the command process did not end within <한도> of real time and was ended`
  - ko: `hbs: <명령 id>: 명령 프로세스가 실제 시간 <한도> 안에 끝나지 않아 끝냈다`
- 한도 초과 기록 값(영어만): `node_error`의 `cause.text`는 `the command process did not end within 5000 ms of real time and was ended`다.

## 수용 기준별 근거

**공통 4절**
1. 위 「변경 요약」의 지적 ID와 시험, 변이.
2. D-8의 계약을 `hbs_cli.md`에 적었다. 같은 판단의 `hbs_engine.md`, `hbs_plan.md` 문장은 범위 밖이다(리드에게 요청 1).
3. 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰지 않았다. 열지 않은 것: 포트, COM, 벤더 DLL, 바깥 네트워크. 명령 프로세스는 `hbs-peer.exe`의 복사본이다.
4. 핵심 gate PASS(아래).

**지시의 수용 기준**
1. 충족. 다만 실제 `hbs.exe`가 아니라 그것이 부르는 라이브러리 `hbs_cli::run`으로 돌렸다(아래 「계약과 다른 점」 1).
   - 시험: `a_host_only_code_command_runs_to_its_verdict_and_record`.
   - 명령: 설계 14장 꼴의 `acme.adc_read@1`(`int` 채널 0..7, V 측정 출력, 역할 하나, `host_only`).
   - 쌍둥이와 프로세스: 실제 `hbs-sim.exe`, 명령 프로그램은 재생 상대.
   - 결과 줄: 두 테스트 모두 `통과`, 종료 0.
   - 기록, 호출마다:
     - 콜백의 `read main.voltage`(`cause` `line`, 가상 시계, 12 V)
     - `command_value` `value`(measured, 가상, 12 V)
   - 기록의 판정은 pass 둘.
   - 명령 프로그램의 일지가 손 대화록과 같다. 내용: 팩 다이제스트로 인사, `command.run`(`deadline_ms` 5000), `host.invoke`의 답(쌍둥이 값, t `[0,0]`), `host.wait`의 답, 둘째 호출은 같은 연결(`rpc:3`)에서 t `[2000000,2000000]`.
2. 충족.
   - 시험: `without_host_only_the_command_cannot_be_simulated`, 실제 `hbs.exe`.
   - `cannot-simulate: acme.adc_read@1`, 종료 2.
   - 기록에 `refused`가 있고, 프로세스는 띄우지 않았다(일지 없음).
3. 충족.
   - 시험: `a_command_process_past_its_limit_is_ended_and_its_line_errs_with_the_reason`. 재생 상대가 `command.run`을 받고 `! stall`한다.
   - 5000 ms 뒤 끝낸다. 콘솔 줄(한국어)이 그 사실을 말한다.
   - 기록: `node_error`(단계 `command`, 원인 `deadline`과 위 글).
   - 결과 줄: `오류`, `노드 오류 … (command: deadline · …)`.
   - 종료 2. `command.run` 뒤에 프로세스에 보낸 것이 없다.
4. 일부. FX-ENG4가 아직 병합되지 않았다(main 8665f0c1).
   - `let s = call acme.adc_read …`와 `let t = $s`, `expect $t in …`는 실제로 돌고 판정 pass다(기준 1의 시험의 둘째 테스트).
   - 기록의 `let` 줄과 원천(`command`, `from`)은 남은 것이다(「계약과 다른 점」 2).
5. 충족. 시험: `the_engine_mode_runs_the_command_too`.
   - 이 시험 실행 파일의 자식 프로세스에서 `hbs_cli::engine_at`을 스크래치 저장소로 띄웠다. `bench_run::interactive`의 꼴이다.
   - 앱처럼 제어 통로로 몬다: `engine.initialize`, 시뮬레이션 `run.start`, 심장박동, `run.finished`.
   - 실행 입력 다이제스트: 영으로 채운 첫 시작의 `digest_mismatch` 거부가 실제 다이제스트를 알려 주고, 둘째 시작이 그 값을 고정한다.
   - 결과: 종료 0, 완결. 기록과 명령 일지는 명령줄과 같다.

## 설계 결정과 이유

- **실제 시간 한도 = `CALL_DEADLINE_MS`(5000 ms).**
  - 엔진이 명령에 주는 기한(프로세스가 `deadline_ms`로 듣는 값)이고, 벤치에서는 같은 명령이 실제 시간으로 받는 값이다.
  - 가상 시계는 프로세스가 답하지 않는 동안 움직이지 않으므로 실제 시계가 막는다.
  - 코드 상수이고 시험 전용 우회는 두지 않았다. 그래서 기준 3의 시험은 실제로 5 s를 기다린다. sleep이 아니라 사건(한도 경과)이 촉발한다.
  - 한도가 지나면 프로세스가 무엇을 더 써도 받지 않는다. 그 확인을 기다림보다 먼저 한다. stderr를 쏟는 프로세스도 한도를 피하지 못한다.
- **넘었을 때.**
  - 엔진에 `Finished { Unknown(Deadline) }`을 준다. 엔진의 명령 기한(가상)이 지난 경우와 같은 원인 낱말이고, 그 줄은 `node_error`와 판정 오류다.
  - 프로세스는 연결을 닫고 버려서 끝낸다(OwnedTree). 그 프로세스가 넘은 것은 실제 시간이므로 `reap`을 더 기다리지 않는다.
- **시뮬레이션에서는 `host_only`만 허락을 세운다.**
  - 그 밖의 명령은 돌 수 없다(`cannot-simulate`). 팩 파일과 인터프리터의 핸들을 쥘 까닭이 없다.
  - 허락 규칙 자체는 벤치와 같은 `selected`다.
- **연결은 팩마다 하나.** 계약 39의 「팩마다 코드 명령 연결 하나」를 따랐다. 실행 끝에 stdin을 닫고 `limits.reap`까지 기다린다.
- **명령 입력의 줄(`command_inputs`).** 효과를 잇지 못한 호출의 끝을 엔진에 주는 일을 `perform` 안에서 하지 않는다. 그다음 입력 자리(`next_effect`)에서 준다. 효과를 차례로 하는 동안 엔진에 다시 들어가지 않으려는 것이다.
- **기다림.** 기존의 디버그 일시 정지 기다림(제어 통로와 시뮬레이터의 유휴 섬김)에 명령 프로세스와 한도를 더했다. 장비 교환이 걸린 동안(`wait`)에는 명령 프로세스를 보지 않는다. 그 교환은 `sim_reply`가 막고, 프로세스는 그 답을 기다리는 중이다.
- **비출처 출력의 시계.** 벤치의 `finished`는 측정 아래 출처의 출력에 `Engine` 시계를 찍는다. 시뮬레이션에 그대로 쓰면 가상 시각에 `engine` 이름이 붙는다(정직성 4). 그래서 실행 시계를 받는 `finished_on`을 더했다.
- **연결이 모르는 부모의 콜백.** 엔진에 주지 않고 `parent_closed`로 거절한다. 거절을 쓰지 못하면 그 줄을 콘솔에 말하고, 연결의 끝은 `Closed`로 온다.
  - 벤치는 이 경우 실행을 내부 오류로 멈춘다.
  - 연결의 교환이 실행 중인 명령 아래의 콜백만 받으므로 실제로는 닿지 않는다.
- **fixture의 명령.**
  - 설계 14장의 `acme.adc_read`는 `uart = "console"`, `effects = ["stimulate"]`다.
  - 콘솔 쌍둥이에는 V 단위 레벨 읽기가 없고, 엔진은 읽기 콜백에 `observe` 효과를 요구한다.
  - 그래서 역할은 std `supply`(`psu.voltage`, 측정 레벨)로, 효과는 `observe`로 했다. 꼴(id, `int` 채널과 범위, V 측정 출력, 역할 하나, `host_only`)은 같다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_cli, hbs_simhost, hbs_engine_client]; readers of changed files [hbs_cli (fixtures/s9/sim_command/transcripts/adc_read.transcript, fixtures/s9/sim_command/transcripts/adc_stall.transcript)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 8 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1448 file(s) from 35 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 546 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 통과한 작업 트리를 그대로 커밋 882fe09b로 만들었다. 전체 로그는 `D:\hbstudio-wt\n2\target\gate3.log`다.
- 앞의 실패 둘:
  1. `gate1.log`, scans: 시험의 손 알림 글에 `"jsonrpc"` 키를 썼다. 그 알림을 뺐다. 엔진은 credit 없이도 `run.finished`를 보낸다.
  2. `gate2.log`, clippy: `large_enum_variant`. 기다림의 갈래를 `Box`로 바꿨다.
- 셋째 gate 시도 하나를 Git Bash를 거쳐 띄웠다가 곧 멈추고, PowerShell에서 직접 다시 돌렸다(AGENTS 6절). 남은 프로세스는 없음을 확인했다.

## 계약과 다른 점, 남은 것

1. **수용 기준 1·4의 「실제 `hbs.exe`」.**
   - 명령을 실제로 띄우는 실행은 실제 `hbs.exe`로 돌릴 수 없다. 실제 `hbs.exe`는 이 PC의 저장소(`%LOCALAPPDATA%\hbstudio\station`)에서 팩 허용을 읽는다. 시험은 그곳에 쓰지 않고(AGENTS 4절), 저장소를 고르는 옵션이나 환경 변수도 없다(T-5).
   - 제품 자리 팩은 허용 없이도 되지만 `Product`는 std뿐이다(`PRODUCT_PACK_TABLE`).
   - 그래서 그 실행은 `hbs.exe`가 설치와 저장소를 정한 뒤 부르는 라이브러리(`hbs_cli::run`, 엔진 모드는 `engine_at`)를 스크래치 저장소로 부른다. 시뮬레이터와 명령은 실제 프로세스다.
   - 허용이 필요 없는 거부(기준 2)는 실제 `hbs.exe`로 돌린다.
2. **수용 기준 4의 남은 것(FX-ENG4 뒤).**
   - 지금 엔진은 `let s = call …`(코드 명령)과 `let t = $s`(이름 복사)에 `let` 줄을 쓰지 않는다. 그래서 원천 `command`와 `from`을 보는 단정은 넣지 않았다.
   - FX-ENG4가 병합되면 `fx_simcmd::a_host_only_code_command_runs_to_its_verdict_and_record`의 둘째 테스트(`Output named and copied`)에 단정을 더하면 된다: 기록의 `let` 줄 둘과 원천(`command`, `from`).
3. **`tests/fx_gen`의 `code` 칸은 끝까지 돌지 않는다.**
   - 지시는 「끝까지 도는 동작으로 기대를 바꾼다」였다. 그 칸은 실제 `hbs.exe`로 이 PC의 저장소를 읽는다. 이 PC는 픽스처의 `lab` 팩을 허용하지 않고, 그 명령은 Python 인터프리터를 쓴다.
   - 그래서 지금의 끝 동작은 이렇다: 호스트가 허락을 세우려 하고, 사전 점검이 그 까닭과 함께 거부한다. 거절 글은 `code-host-unavailable: lab.sample@1: the selected pack is not permitted to run`, 종료 2다. 그 글로 기대를 바꿨다.
   - 끝까지 도는 실행은 `fx_simcmd`가 맡는다.
   - 이 기대는 「이 PC의 저장소가 `lab`을 허용하지 않음」에 기댄다. 기존 사용자 팩 자리 의존(S3-CS)과 같은 종류의 기계 의존이다.
4. **벤치와의 중복.** `sim_commands::Host`의 시작·답·거두기는 `bench/drive/commands.rs`의 `Host`와 거의 같다. `bench/**`가 범위 밖이라 벤치를 이 모듈로 옮기지 못했다(리드에게 요청 2).
5. **기존 문서의 낡은 문장(범위 밖).** 리드에게 요청 1.
6. **소유자 확인 필요:** 없음.

## 의존성과 lock 변경

없음. 보호 경로도 바꾸지 않았다.

## 리드에게 요청

1. **문서 꾸러미에 더할 것.** D-8의 호스트 몫이 생겨서 다음 두 문장이 낡았다.
   - `hbs_engine.md` 「시뮬레이션 세션의 `host_only` 코드 명령」의 호스트 항목: "이 꾸러미의 범위 밖이라 아직 없다 … 사전 점검이 `host_only` 명령을 `code-host-unavailable`로 거부한다"
   - `hbs_plan.md` 6.2.1절: "`hbs run --simulated`는 지금 `Simulated { model }`로 부른다 … 그래서 `host_only` 명령은 지금 `code-host-unavailable`이다"
   - 둘 다 「`hbs_cli.md`의 「시뮬레이션 실행의 `host_only` 코드 명령」 절」을 가리키게 고쳐야 한다.
   - `fixtures/README.md`에 `fixtures/s9/sim_command`의 행도 없다(s8도 없다).
2. **벤치와 시뮬레이션의 명령 호스트를 하나로.**
   - `sim_commands::Host`와 `bench/drive/commands.rs`의 `Host`가 같은 일을 두 번 한다: 프로그램 찾기, 연결 다시 쓰기, 콜백 답, 증거 상한.
   - `bench/**`를 범위에 둔 뒤 꾸러미가 하나로 모을 것을 바란다. 그때 벤치도 실행 시계를 주는 `finished_on`을 쓰면 `finished`를 지울 수 있다.
3. **`fixtures/s8/multi_profile/.hbstudio/packs/lab/sample.py`의 머리 글.**
   - "No run of the fixture starts this program: a simulation run refuses the host-only command before any process"는 지금도 이 PC(허용 없음)에서 사실이다.
   - 다만 그 까닭이 "허용이 없어서"로 바뀌었다. 고치면 팩 다이제스트가 바뀌어 다른 기대가 함께 움직이므로 손대지 않았다. 문서 꾸러미에서 판단해 주기 바란다.

REPORT FX-SIMCMD 882fe09be3c4b147760c33ce50ff0b7a5ca80e4e gate=PASS

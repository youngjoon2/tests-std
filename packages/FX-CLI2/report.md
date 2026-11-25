# FX-CLI2 보고
- rev: 16 | package: FX-CLI2 | status: done
- branch: pkg/FX-CLI2 | commit: 3dfbf9717d3235452db918a7450761c6b2fd4a60 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지시의 몫마다 한 일이다. 고침에는 시험을, 이의에는 근거를 적었고, 요청은 "리드에게 요청"에 있다.

| 몫 | 한 일 | 시험 |
|---|---|---|
| FR-VER-4의 `hbs check` 몫(FX-PLAN 요청 2) | 고침. `check`와 `plan`이 `[identify]` 거절 줄 뒤에 `hbs_plan::model_refusals(프로필, 모델)`의 거절마다 사전 점검 거절 줄을 하나씩 쓴다. 괄호 안에 모델 파일을 이름 댄다. 역할 이름에는 범위가 없어서 줄·칸은 싣지 않는다. 이 줄도 20.5절 4의 규칙대로 세므로 종료 코드는 1이다. | `fx_cli2::check::a_model_role_the_profile_does_not_have_is_shown_by_check_and_plan`(실제 `hbs.exe`, `--lang` 없음·`en`·`ko`, `check`와 `plan`). 변이: 고치기 전에는 둘 다 종료 0이고 줄이 없다. |
| FR-GAP-1의 남은 몫(허가를 나열하는 명령줄) | 고침. 새 명령 `hbs permit list [--format csv]`를 더했다. 이 PC 저장소의 허가 파일 하나만 읽는다. 이를 위해 `hbs_machine_store::write::read_permits`를 더했다. 보이는 것은 id, 만료(UTC), 만료 여부(엔진 규칙 `now >= expires_utc`), 벤치, DUT 프로필, 장비와 신원, 테스트 묶음, 워치독 예외다. 사람용 출력은 두 언어다. `--format csv`는 언어와 상관없는 판 1 CSV이고 줄 끝은 CRLF다. | `fx_cli2::permits::no_permit_on_this_pc_is_said_and_the_csv_has_its_header_alone`, `fx_cli2::permits::a_usage_error_of_permit_has_its_message_and_the_usage_line_of_permit`(둘 다 실제 `hbs.exe`, 세 언어 선택). `fx_cli2::permits::the_library_lists_a_hand_permit_file_and_says_a_store_it_cannot_read`. `permits::tests::*`(두 언어, 만료 경계, CSV, 시계 내림). `hbs_machine_store`의 `storage::the_permits_are_read_from_their_file_alone_and_nothing_is_written`. 변이: 고치기 전에는 `permit`이 알 수 없는 인자이고 종료 2다. |
| 벤치 세션 안의 한국어 전용 글(FX-CLI 요청 4, 지시의 아홉 파일) | 고침. `interactive.rs`, `manual.rs`, `manual_scope.rs`, `observation.rs`, `selection.rs`, `service.rs`, `drive/live.rs`, `drive/commands.rs`, `machine.rs`의 사람용 글이 모두 영어·한국어 짝이다. 함께 고친 곳: `monitor.rs`의 글 하나. 그리고 `bus_open.rs`·`connection.rs`·`mod.rs`·`recovery.rs`가 쓰는 주소 까닭(`text::address_error`가 한국어 한 벌이었다). 다른 오류에서 지은 호스트 거부 `error(bench_error(&e))`는 콘솔 언어 하나를 두 칸에 실었다. 이제는 두 언어를 싣는다(`bench::localized`). `machine.rs`와 `selection.rs`의 `Debug` 꼴은 사람의 글로 바꿨다. | `fx_cli2::bench_session::a_bench_request_without_an_open_bench_is_said_in_the_chosen_language`, `fx_cli2::bench_session::a_bench_preflight_refusal_is_said_in_the_chosen_language`. 둘 다 실제 `hbs.exe engine`, 세 언어 선택이다. 대상은 열린 벤치 없는 요청, 배선 없는 역할, 등록되지 않은 수동 세션 타입이고, 답의 `data.reason` 두 언어도 본다. `fx_cli2::machine::*`(두 칸을 직접 대조, 주소의 `Debug` 꼴). `fx_cli2::sources::every_korean_text_of_the_bench_session_is_the_second_of_a_pair`. `bench::language_tests::*`. 변이: 고치기 전에는 영어 콘솔에 한국어가 나오고, 답의 `english` 칸에 한국어가 들고, 주소 오류가 `장비 주소: HostName`이다. |

이의는 없다.

**지금 동작을 박아 둔 시험의 입력을 바꿨다.**
- 시험은 `check::calls::external_command_binding_checks_formal_roles_parameters_and_result_dimension`이다.
- 마지막 단계는 프로필의 역할 `cooler`를 `fan`으로 바꾸면서 모델 `rig_a.sim.toml`의 `cooler`는 그대로 두고, 깨끗한 검사를 기대했다.
- 그 입력은 `hbs run --simulated`가 사전 점검에서 거절하는 입력이고, 이제 `check`도 그 거절을 보인다.
- 그래서 모델의 역할 이름도 함께 바꿨다. 시험이 보던 것(같은 이름의 역할 묶기)은 그대로다.

## 수용 기준별 근거

- **공통 규칙 4절 1.** 위 표에 있다. 시험은 모두 핵심 gate의 `hbs_cli`·`hbs_machine_store` 선택에서 돈다.
- **4절 2.** 이 꾸러미에 걸린 판단(D-1~D-28)은 없다. 계약 문서는 바뀐 동작대로 고쳤다.
  - `hbs_cli.md`: 새 절 「FR 수정 FX-CLI2 (판정 96, 99와 그 9절)」
  - `hbs_machine_store.md`: 3절, 6절, 새 절 「FR 수정 FX-CLI2」
- **4절 4.** gate가 PASS다(아래).
- **지시가 더한 기준(고친 글마다 실제 `hbs.exe`로 `--lang` 없음·`en`·`ko`를 대조).**
  - 실제 `hbs.exe`로 대조한 글:
    - `check`·`plan`의 모델 거절 줄
    - `permit list`의 빈 목록과 CSV, 사용법 오류 여섯 가지
    - 벤치 세션의 거부 셋(열린 벤치 없음, 배선 없음, 수동 세션 타입)
  - 허가가 있는 목록의 줄은 단위 시험(`permits::tests`, 두 언어)과 라이브러리 시험(손으로 쓴 허가 파일)으로 대조한다. 까닭: 실제 `hbs.exe`는 제품 뿌리(이 PC의 `<로컬 앱 데이터>\hbstudio\station`)만 읽고, 시험은 거기에 쓰지 않는다(계약 51의 2절, OD-39).
  - 벤치 세션의 나머지 글은 `sources` 시험(아홉 파일과 `monitor.rs`의 한국어 글이 모두 영어 짝의 둘째임)과 `machine`·`language_tests`로 대조한다. 까닭: 이 글들은 두 경우에만 나온다.
    - 열린 벤치가 있어야 하는 경우. 장비 잠금과 PC 저장소 쓰기가 따르고, 실제 `hbs.exe`로 벤치를 열면 이 PC 저장소에 잠금을 쓴다.
    - 작업자 종료 실패, 번호 소진, 저장 실패처럼 시험이 일부러 일으킬 수 없는 실패.

## 설계 결정과 이유

- **모델 거절 줄의 꼴.** `[identify]` 거절과 같은 사전 점검 거절 줄로 했다.
  - 거절의 종류가 사전 점검의 것이고, `hbs run`이 같은 철자로 거절하기 때문이다(단계를 섞지 않는다).
  - 지적이 기대한 "파일과 위치" 가운데 파일만 괄호에 싣는다. 역할 이름의 범위를 싣는 일은 FX-PLAN 요청 3(보류)이 있어야 한다.
- **명령 이름과 꼴.** 지시의 `hbs permit list`를 그대로 썼다.
  - 기계 꼴은 `hbs export`처럼 `--format csv`다. 그 CSV 규칙(UTF-8, BOM 없음, CRLF, 판 열)을 따른다.
  - PowerShell의 `ConvertFrom-Csv`로 바로 읽힌다.
- **허가 읽기.** `MachineStore::open_writer`는 다섯 파일을 모두 검사하므로, 다른 파일의 결함이 나열을 막는다.
  - 그래서 `write` 모듈에 허가 파일 하나만 읽는 `read_permits`를 더했다.
  - 허가 데이터는 계약 51의 3절대로 앱의 `read` 표면에 열지 않았다.
- **만료 여부의 낱말.** ux 3절에 허가 만료의 상태 낱말이 없다.
  - 새로 짓지 않고 사실의 글로 썼다: `Expiry time passed` / `만료 시각 지남`, `Before expiry time` / `만료 시각 전`. 벤치 패널의 `만료 시각 {utc}이 지남`과 같은 꼴이다.
  - 시계를 모르면 고정 어휘 `Unknown` / `알 수 없음`이다.
- **날짜.** 시각 글은 `utc::started_utc`(범위 밖 파일 `utc.rs`)를 거쳐 짓는다. 그래서 날짜 계산을 다시 쓰지 않았다. 시스템 시각이 담지 못하는 만료는 날짜를 짓지 않고 초를 그대로 보인다.
- **기록의 값.** 기록은 언어를 담지 않는다(ADR 0037 A.5).
  - 벤치 세션 거절의 `detail`은 콘솔 언어와 상관없이 한국어 꼴이다. `execute.rs`가 거절 `subject`에 `LocalizedText::korean`을 싣는 관례와 같다.
  - 그래서 기존 기록과 시험(`streams.rs`의 `다시 연결`, `interactive.rs`의 `세대`·`DUT 사슬`)이 그대로 통과한다.
  - 앞에는 `refused(kind, bench_error(&reason))`와 `cancel(…, &bench_error(&e))`가 콘솔 언어를 기록에 실었다. 이제는 `interactive::recorded`와 `Prepared::cancel(&LocalizedText)`를 거친다.
- **시작 거부의 제어 글.** `NotStarted.message`는 `engine_control::protocol_message`(FX-STOP 범위)처럼 한국어다. 거부 오류 자체는 두 언어를 지닌다.
- **`ExpectedChain`.** `CliError::ExpectedChain.detail`은 `String`이고 `error.rs`는 범위 밖이다. 그래서 콘솔 언어의 글로 남았다.
- **새 시험 모듈 줄.** `mod fx_cli2;`는 `mod args;` 바로 뒤에 둔다. rustfmt가 모듈을 정렬하므로 그 뒤에 빈 줄을 두어 차례를 지켰다.

**화면 라벨**(상태 낱말 아님, 영어 / 한국어):
- `named in the model {path}; the DUT profile has no such role` / `모델 {path}에 쓰였으나 DUT 프로필에 없는 역할`
- `No unattended permits on this PC` / `이 PC에 무인 실행 허가 없음`
- `Unattended permits on this PC: {n}` / `이 PC의 무인 실행 허가: {n}개`
- `{id} · Expires {utc} · {state} · Bench {bench} · DUT profile {profile} · {devices} · {bundle}` / `{id} · 만료 {utc} · {state} · 벤치 {bench} · DUT 프로필 {profile} · {devices} · {bundle}`
- `Expiry time passed` / `만료 시각 지남`
- `Before expiry time` / `만료 시각 전`
- `UTC seconds {n}` / `UTC 초 {n}`
- `Devices {list}` / `장비 {list}`
- `{device} ({word})` / `{device}({word})`
- `No devices` / `장비 없음`
- `Test bundle {digest}` / `테스트 묶음 {digest}`(벤치 패널의 글)
- `No test bundle` / `테스트 묶음 없음`(벤치 패널의 글)
- ` · Unattended operation without a watchdog allowed` / ` · 워치독 없는 무인 실행 허용`(허가 양식의 글)
- `Usage: hbs permit list [--format csv]` / `사용법: hbs permit list [--format csv]`
- `not a value of the declared type: {raw}` / `선언한 타입의 값이 아님: {raw}`
- `unit {symbol} is not registered or not of the declared dimension` / `단위 {symbol}이 등록되지 않았거나 선언한 차원이 아님`
- `a quantity without a unit` / `단위 없는 수량`
- `the system did not answer within {limit}` / `시스템이 {limit} 안에 답하지 않음`
- 벤치 세션과 PC 저장소 호스트의 오류 문장 각각은 코드의 `human_text!` 짝이다. 한국어는 그대로 두고 영어를 새로 썼다. 예:
  - `No open bench` / `열린 벤치가 없음`
  - `Role {} has no wiring` / `역할 {} 배선 없음`
  - `The type of the manual session is not registered` / `수동 세션 타입이 등록되지 않음`
  - `Device address: {}` / `장비 주소: {}`

상태 낱말은 ux 3절의 것만 썼다.
- 장비 신원: `Match`/`일치`, `No declaration`/`선언 없음`, `Cannot verify`/`확인할 수 없음`, `Mismatch`/`불일치`
- 그 밖: `Unknown`/`알 수 없음`, `Unavailable (…)`/`쓸 수 없음(…)`, `Preflight`/`사전 점검`, `Value unknown to this version`/`이 버전이 모르는 값`

새 상태 낱말은 짓지 않았다(요청 3).

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1317 file(s) from 26 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 505 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

선택 줄은 `[gate] Selection: owners of changed files [hbs_cli, hbs_machine_store]; crate entries [hbs_cli]; readers of changed files []; unresolved readers [hbs_bench]`다. 전체 출력은 `D:\hbstudio-wt\n2\target\fxcli2-tmp\gate2.txt`에 있다.

## 계약과 다른 점, 남은 것

- **`hbs help`에 `permit`이 없다.** FR-VER-11 계약은 도움말이 명령마다 사용법 줄을 보이라고 한다. 그런데 도움말의 명령 목록·사용법 줄과 "명령 없음" 글에 `permit`을 더하지 않았다.
  - 까닭: `tests/fx_cli`의 `help_shows_every_command_and_usage_line_in_the_chosen_language`가 11줄과 목록 글을 박아 두었다. 그 폴더는 FX-STOP 범위이고, 더하면 이 worktree의 gate가 깨진다.
  - 계약 문서의 FX-CLI2 절에 이 사실을 적었다(요청 1).
- **지시 밖이라 하지 않은 것.**
  - `engine_control.rs`의 `protocol_message`(FX-CLI 요청 4의 일부)는 FX-STOP 범위다. 그래서 제어 글 `NotStarted.message`가 한국어로 남는다.
  - 판정 9절은 FR-GAP-7의 콘솔 몫(`hbs run`이 노드 오류를 보인다)을 FX-CLI2에 넣었지만 지시에는 없다. 해당 파일 `run.rs`·`output.rs`도 FX-STOP 범위다.
- **`hbs run`의 같은 거절 줄.** `run.rs`(FX-STOP 범위)는 `model-role-unknown` 줄에 모델 파일을 싣지 않는다. 그래서 `check`의 줄과 괄호 부분만 다르다.
- **새 기계 의존.**
  - 실제 `hbs.exe`로 도는 `permit list` 시험은 이 PC의 허가 파일(`%LOCALAPPDATA%\hbstudio\station\permits.json`)에 허가가 없는지 먼저 확인한다. 있으면 그 사실을 말하며 실패한다. 사용자 팩 자리를 확인하는 방식과 같다.
  - 엔진 시험의 `bench.preflight`는 이 PC의 신뢰 기록을 읽기만 한다.
- **시각 표시.** ux 3절은 UTC를 기록 머리와 이력에만 쓴다고 한다. 만료의 UTC 시각은 그 밖이지만, 지시가 만료(UTC)를 요구했다. 명령줄의 시각 표시는 소유자 확인 필요다.
- **`utc.rs`와 작은 겹침.** `permits::now_utc`의 초 계산(에폭 앞의 내림)이 `utc::started_utc` 안의 계산과 같다. `utc.rs`가 범위 밖이라 공유 함수로 빼지 못했다.
- **`selection.rs`의 사슬 해석 실패.** 이제 층마다 `<파일>: <심각도>[<종류>] <메시지>`로 보인다. 앞에는 `Debug` 꼴이었다.

## 의존성과 lock 변경

없음.
- `Cargo.toml`, `Cargo.lock`, 보호 경로는 그대로다.
- 루트 `fixtures/`는 바꾸지 않았다. 시험은 `fixtures/s3/store/permits.json`을 읽기만 한다.

## 리드에게 요청

1. **`hbs help`의 `permit`.** FX-STOP과 병합할 때 아래를 함께 고친다.
   - `main.rs`의 `help()`에 `usage_line(&[OsString::from("permit")])` 줄을 더한다.
   - 명령 목록 글 둘(`Commands: …`/`명령: …`과 명령 없음의 글)에 `permit`을 더한다.
   - `tests/fx_cli`의 도움말 시험을 고친다: 줄 수 11→12, 목록 글, 명령 차례.
   - `tests/binary/mod.rs`와 `main.rs` 단위 시험의 "명령 없음" 글을 고친다.
   - `hbs_cli.md`에서 FX-CLI 절의 "명령 없음" 글과 FX-CLI2 절의 「도움말」 항목을 고친다.
2. **`protocol_message`의 두 언어.** FX-CLI 요청 4의 남은 몫이다(`engine_control.rs`, FX-STOP 범위). 제어 글이 두 언어를 실으려면 `NotStarted`에도 `data.reason` 같은 두 언어 멤버가 필요할 수 있다(묶음 C의 더하기).
3. **허가 만료의 상태 낱말.** 벤치 패널과 명령줄이 같은 낱말로 만료 여부를 보이려면 ux 3절에 축 하나를 정해 달라(예: `만료됨`/`Expired`, `유효`/`Valid`). 지금은 사실의 글이다.
4. **FR-GAP-7의 콘솔 몫.** 판정 9절은 이것을 FX-CLI2에 넣었지만 지시에 없고, 해당 파일은 FX-STOP 범위다. 다른 꾸러미에 넣어 달라.

REPORT FX-CLI2 3dfbf9717d3235452db918a7450761c6b2fd4a60 gate=PASS

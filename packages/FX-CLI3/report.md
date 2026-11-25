# FX-CLI3 보고
- rev: 16 | package: FX-CLI3 | status: done
- branch: pkg/FX-CLI3 | commit: 2b9a4235dc5c655be6d25c74ce6bd7475db9d1e3 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지시의 네 몫을 모두 고쳤다. 이의는 없다. 범위 밖이라 남긴 것은 "리드에게 요청"에 있다.

| 몫 | 한 일 | 시험 | 변이(고치기 전에 실패하는 것) |
|---|---|---|---|
| 1. `hbs help`의 `permit`(FX-CLI2 요청 1) | 고침. 명령 목록 글 둘(`Commands: …`/`명령: …`)과 명령 없음의 글에 `permit`을 `safe` 뒤에 더했다. `help()`에 `permit`의 사용법 줄을 더해 도움말은 12줄이다. | `fx_cli::help_shows_every_command_and_usage_line_in_the_chosen_language`(실제 `hbs.exe`, `--lang` 없음·`en`·`ko`, `help`와 `--help`, 12줄 전부를 글자 그대로 대조), `fx_cli::no_command_names_every_command_in_the_chosen_language`(명령 없음, 세 언어 선택, stderr 전체와 종료 2), `binary::every_usage_error_is_its_message_and_the_usage_line_with_code_2`, `main.rs`의 `tests::the_usage_errors_of_contract_50_have_the_words_of_8_1` | 고치기 전에는 11줄이고 목록과 명령 없음의 글에 `permit`이 없다. 줄 하나가 빠지거나, 차례가 바뀌거나, 다른 언어면 실패한다. 앞의 시험은 줄 머리만 보았다. |
| 2. `protocol_message`의 두 언어(FX-CLI 요청 4의 남은 몫, FX-CLI2 요청 2) | 고침, 묶음 C의 더하기(자세한 것은 "설계 결정").<br>- `NotStarted`에 선택 멤버 `words`를 더했다. 전송 꼴은 `reason {en, ko}`이고, 오류 답의 `data.reason`과 꼴과 코덱이 같다.<br>- 엔진은 `usage`와 `load` 거부에 두 언어 글을 싣는다. `message`는 지금처럼 한국어다.<br>- `run.start`/`run.debug_start`의 몸 고장은 `detail` `invalid_body`와 두 언어 `data.reason`이다. 앞에는 `detail`이 한국어 글이었다.<br>- 시작 요청의 까닭 일곱과 몸 고장 셋을 두 언어로 지었다. | `control::start_refusals_carry_the_engines_words_in_both_languages`:<br>- 실제 `hbs.exe engine`, `--lang` 없음·`en`·`ko`.<br>- 대상: 출력 폴더 없음, 빈 입력 경로, 이름이 아닌 태그, 모르는 대상, 없는 테스트 파일, 몸이 아닌 params, params 없음, 모르는 멤버, 몸이 아닌 stop, 몸이 아닌 credit의 stderr.<br>- 답은 세 선택에서 같은 바이트다.<br><br>그 밖:<br>- `control::a_digest_mismatch_returns_the_hand_refusal_without_a_run_folder`(이제 세 언어 선택에서 `c_digest`의 바이트)<br>- `engine_control::refusal_words_tests::*`(단위 둘)<br>- `hbs_wire`의 `control::all_control_bodies_match_independent_hand_bytes`(`reason` 있는 `load`와 없는 `busy`의 손 바이트)<br>- `control::the_words_of_a_refused_start_are_both_languages_or_nothing`<br>- `hbs_engine_client`의 `replay::a_refused_start_gives_the_caller_the_engines_words_in_both_languages` | 고치기 전에는 세 가지가 실패한다.<br>- `usage`·`load` 답에 `reason`이 없어(한국어 `message`뿐) 손 바이트 대조가 실패한다.<br>- 몸 고장의 `detail`이 한국어 글이라 `invalid_body` 대조가 실패한다.<br>- 클라이언트가 `reason`을 모르는 멤버로 보아 시작이 결과 불명이 된다. |
| 3. `list_runs` 지움(FX-UI2c 요청 1·2) | 고침.<br>- `hbs_run_store::list_runs`를 지웠다.<br>- 자기 시험(`cleanup`, `stage_three`, `surface`)은 `list_run_folders`로 옮겼다. 시험 도우미 `support::runs`는 실행 폴더만 있는 뿌리를 나열하고, 읽지 못함 항목이 나오면 그 이유로 시험을 실패시킨다.<br>- `stage_three::listing_is_sorted_metadata_and_input_reading_verifies_content`의 마지막 확인을 바꿨다. 앞에는 엄격한 나열의 InvalidName이었고, 이제는 두 실행 뒤에 그 폴더 하나의 `Unreadable { InvalidName }`이다.<br>- `hbs_run_store.md`의 15절 표면, 15.3, 16절, FX-CLI 절, 소비자 줄을 고쳤다. | `stage_three::*`, `cleanup::*`, `surface::missing_inputs_and_runs_report_read_errors_without_creating_paths` | 지운 함수는 시험이 잡을 동작이 아니다. 다시 넣으면 쓰는 곳 없는 공개 함수가 된다. |
| 4. `hbs_record.md`의 손 기준 수(FX-MRG 요청 1) | 고침. "여덟 파일"을 "아홉 파일(찢긴 기록의 `torn-tail.csv` 포함, FX-CLI와 FX-MRG)"로 고쳤다. | 문서만 바꿨다. 아홉째 파일은 `hbs_cli`의 `export::a_record_with_a_torn_last_line_exports_its_whole_lines_as_incomplete`가 쓴다. | 없음 |

판정 96의 9절 FX-CLI3 행(201행)은 FX-MRG 요청 2(모델의 쌍둥이 이름 대어 보기)도 든다. 그러나 지시에 없고 196행이 FX-GEN에 넣었으므로 하지 않았다.

## 수용 기준별 근거

- **공통 규칙 4절 1.** 위 표에 있다. 시험은 모두 핵심 gate의 `hbs_cli`·`hbs_wire`·`hbs_engine_client`·`hbs_run_store` 선택에서 돈다.
- **4절 2.** 이 꾸러미에 걸린 판단(D-1~D-28)은 없다. 바뀐 동작대로 계약을 고쳤다.
  - `hbs_cli.md`
    - FX-CLI 절 「사용법과 도움말」의 명령 없음의 글과, 그 곁의 새 항목 「도움말의 `permit`」
    - 22.5절의 새 항목 「시작 거부의 글」
    - FX-CLI2 절의 도움말 줄과 시작 거부 줄
  - `hbs_wire.md`: 25.2절의 NotStarted 행, 새 절 「FR 수정 FX-CLI3 (묶음 C의 더하기)」. 새 절은 FX-CLI 절과 FX-STOP 절 사이에 두었다.
  - `hbs_engine_client.md`: 3절 3번, 새 절 「FR 수정 FX-CLI3」
  - `hbs_run_store.md`, `hbs_record.md`: 위 표
- **4절 3.** 사람·장비·스크린샷·sleep·합성 입력이 필요한 확인은 없다.
- **4절 4.** gate가 PASS다(아래).
- **지시가 더한 기준.**
  - 실제 `hbs.exe`로 `--lang` 없음·`en`·`ko`를 대조한 글
    - `hbs help`·`hbs --help`의 12줄, 명령 없음의 글
    - 시작 거부의 `usage` 까닭 넷(출력 폴더 없음, 빈 입력 경로, 이름이 아닌 태그, 모르는 대상)과 `load`(없는 테스트 파일)
    - 몸 고장 셋, 몸이 아닌 credit의 stderr 줄
    - `c_digest`의 거부
  - 단위 시험으로만 대조한 글과 그 까닭(`engine_control::refusal_words_tests`)
    - 실제 클라이언트로는 닿지 않는 까닭 넷이다. 전송이 엔진 앞에서 먼저 거부한다: 빈 `tests`·`profile_chain`(`profile chain is empty`), 64자리 16진이 아닌 다이제스트 둘, 아는 대상과 세션의 어긋남.
    - 실행 작업자가 폴더 전에 내는 그 밖의 오류(호스트 거부 `MachineHost`, 엔진 제어 고장 `Control`)와 다이제스트 차이의 영어 글이다. 실제 실행으로는 일부러 일으킬 수 없다. 다이제스트 차이의 한국어는 `c_digest`가 본다.

## 설계 결정과 이유

- **두 언어 멤버의 자리와 꼴.** 지시대로 `data.reason {en, ko}`와 같은 꼴이고, `message` 뒤의 맨 위 멤버 `reason`이다.
  - `data` 안에 두지 않은 까닭: `data`는 종류마다 멤버가 정해져 있고, 모르는 종류는 원문으로 지닌다. 그 안에 넣으면 종류마다 읽기가 갈린다.
  - 읽기와 쓰기는 `ErrorData`와 같은 코덱(`write_words`, `read_words`)을 쓴다.
  - 키 `reason`, `en`, `ko`는 이미 `wire-keys.txt`에 있어 정책 파일을 고치지 않았다.
- **Rust 필드 이름은 `words`.** `NotStarted.reason`이 이미 `RefusalData`(전송 `kind`·`data`)이기 때문이다. 새 필드는 `words`이고 전송 키는 `reason`이다. 이 대응은 문서 주석과 계약에 적었다.
- **`reason`을 싣는 거부는 `usage`와 `load`뿐이다.** FX-CLI의 `data.reason` 규칙("종류와 detail의 철자가 까닭을 말하지 못하는 거부")과 같은 규칙이다.
  - `digest_mismatch`는 경로와 두 다이제스트를, `busy`는 실행을 `data`에 지닌다. 수신자가 자기 언어로 말할 수 있고, `hbs_runs`가 이미 그렇게 한다.
  - 그래서 이 둘의 바이트는 바뀌지 않는다. 손 기준 `fixtures/s3/control/c_digest.transcript`는 범위 밖이고, `hbs_cli`·`hbs_engine_client`·`hbs_runs`·`hbs_station`·`hbs_view_run`의 시험이 쓴다.
  - `c_digest` 시험을 세 언어 선택으로 넓혀 이 규칙을 지킨다.
- **`message`는 한국어 그대로다.** 묶음 C의 동결 멤버이고, 범위 밖 시험(`tests/bench_run/interactive.rs`의 `message.contains("세대")`, `"DUT 사슬"`)이 박아 두었다. 두 언어 글의 한국어 쪽과 같다.
- **답의 바이트는 `--lang`과 상관없다.** 기존 불변식(`binary::engine_stderr_uses_the_console_language_while_rpc_replies_match`)을 지킨다.
  - `body()`의 까닭은 영어다. `engine.initialize`, `run.stop`, `engine.shutdown`의 오류 답 `detail`에 Debug 꼴로 실리기 때문이다.
  - 알림(`run.credit`, `bench.monitor_credit`)의 몸 고장만 stderr에 콘솔 언어로 쓴다(`say_body_fault`).
  - 처음 짠 코드는 `body()`가 콘솔 언어를 써서 그 답들이 언어에 따라 달라졌다. 그래서 시험에 몸이 아닌 stop(세 언어 선택에서 같은 바이트)과 credit(stderr의 언어)을 더해 그 변이를 잡게 했다.
- **몸 고장의 글.** 앞에는 전송 오류의 `Debug` 꼴(`WrongType { field: "run" }`)과 받은 줄이었다. 이제는 8.3절 `Store(Line)`의 전송 오류 글(`text::line_fault_in`, 두 언어)과 받은 줄이다.
  - `run.start`의 고장 답 `detail`은 벤치 메서드처럼 철자 `invalid_body`다.
  - `hbs_engine_client`는 이미 이 철자를 「쓸 수 없음(잘못된 요청)」으로 보인다.
- **`request()`는 `LocalizedText`를 돌려준다.** `CliError::Control.detail`은 `String`이고 `error.rs`는 범위 밖이다. 그래서 시작 요청의 까닭은 엔진 제어 안에서 두 언어로 짓는다. `usage`의 `detail`은 앞과 같은 영어 철자라 바이트가 그대로다.
- **손 바이트를 데이터 파일에 둔다.** `wire-keys.txt` 스캔은 `hbs_wire` 밖 Rust 문자열 안의 JSON 키를 거부한다. 그래서 손 기준은 크레이트 안의 새 데이터 파일이다. 스캔 대상이 아니고 판 줄이 있다.
  - `crates/hbs_cli/tests/control/start_refusals.lines`(`hbs-lines 1 control start refusals`)
  - `crates/hbs_engine_client/tests/replay/words.lines`(`hbs-lines 1 control refused start words`)
  - 루트 `fixtures/`는 바꾸지 않았다.
- **`support::runs`(run_store 시험).** 엄격한 나열을 대신하는 것이 아니라 시험 도우미다. 실행 폴더만 있어야 할 뿌리에서 `Unreadable`이 나오면, 그 폴더와 이유로 시험이 실패한다.

**새 사람용 글**(상태 낱말이 아니다. 영어 / 한국어). 새 상태 낱말은 없다.
- `Commands: run, fmt, check, plan, export, engine, pack, probe, safe, permit, help` / `명령: run, fmt, check, plan, export, engine, pack, probe, safe, permit, help`(명령 없음의 글도 같은 목록)
- `run target and bench session do not agree` / `실행 대상과 벤치 세션이 맞지 않는다`
- `an input path is empty` / `입력 경로가 비었다`
- `invalid input digest: {원문}` / `입력 다이제스트가 올바르지 않다: {원문}`
- `profile chain is empty` / `프로필 사슬이 비었다`
- `tests or output parent is empty` / `테스트나 출력 부모 폴더가 비었다`
- `invalid tag: {원문}` / `태그가 올바르지 않다: {원문}`
- `invalid run input digest: {원문}` / `실행 입력 다이제스트가 올바르지 않다: {원문}`
- `the message has no params: {줄}` / `메시지에 params가 없다: {줄}`
- `the params are not the body of this method: {전송 오류}: {줄}` / `params가 이 메서드의 몸이 아니다: {전송 오류}: {줄}`
- `the params hold members this version does not know ({멤버}): {줄}` / `params에 이 버전이 모르는 멤버가 있다({멤버}): {줄}`
- `hbs: {경로}: digest mismatch: expected {hex}, bytes read {hex}` / 한국어는 앞의 글 그대로다.
- 위 까닭들은 22.3절의 `Control` 꼴로 싸인다: `hbs: Engine control: Unavailable (…)` / `hbs: 엔진 제어: 쓸 수 없음(…)`(기존 글).

## gate 출력

```text
[gate] Selection: owners of changed files [hbs_cli, hbs_engine_client, hbs_run_store, hbs_wire]; crate entries [hbs_cli, hbs_simhost]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1657 file(s) from 39 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 641 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **범위 밖 크레이트의 컴파일(중요).** `hbs_wire::control::NotStarted`에 필드 `words`를 더했다.
  - 그래서 `crates/hbs_runs/src/fixtures/mod.rs` 200행의 구조체 리터럴 `NotStarted { target, reason, message }`가 컴파일되지 않는다. `fixtures` 기능으로 짓는 빌드(전체 gate의 `hbs_runs`, `hbs_view_run`, `hbs_view_results`, `hbstudio` 시험)에서다.
  - 핵심 gate는 의존하는 크레이트를 고르지 않아 이것을 보지 못한다.
  - 고칠 것은 한 줄 `words: None,`이다. 저장소 전체에서 다른 리터럴이나 구조 분해는 없다. 패턴은 모두 `NotStarted(_)`나 바인딩이다.
  - 더하기만으로 하는 길은 없었다. 새 멤버를 받을 자리가 없으면 클라이언트는 그것을 모르는 멤버로 보아 시작을 결과 불명으로 끝낸다. 버리면 "받은 것을 버리지 않는다"(`hbs_wire.md` 5절)를 어긴다.
- **화면 몫.** `hbs_runs`(`src/lib.rs` 215행 부근)는 거부의 끝에 「엔진 원문 · {message}」로 한국어 `message`를 붙이므로, 영어 창에서도 한국어가 보인다. `words`가 있으면 창 언어의 글을 보이게 하는 일은 그 크레이트의 몫이다(요청 1).
- **엔진 stderr의 진단 줄이 사라질 수 있다(이미 있던 결함, 범위 밖).**
  - 원인: `run_bridge.rs`의 `poll_output`은 시작 결과(`Rejected`)를 쌓인 진단보다 먼저 준다. 제어 소유자는 `Rejected`를 받으면 `active.take()`로 그 다리를 놓는다.
  - 결과: 실행이 폴더 전에 쓴 진단 줄(예: `hbs: tests/…: could not read file: …`)은, 두 사건이 함께 쌓였을 때 stderr에 나오지 않는다. 시험을 돌리다 한 번 보았다.
  - 답에는 같은 글이 있으므로 클라이언트가 잃는 것은 없다. 그러나 엔진의 진단은 미완이다.
  - 새 프로세스 시험은 그 줄이 있으면 고른 언어인지 보고, 없어도 받아들인다. 주석에 까닭을 적었다(요청 2).
- **콘솔 언어가 섞이는 글.**
  - `CliError::ExpectedChain.detail`은 콘솔 언어 하나로 지은 `String`이다(`run.rs`, `bench/selection.rs`, 범위 밖). 그래서 그 거부의 두 언어 글 안에 콘솔 언어의 세부가 들어간다.
  - 실행 작업자의 내부 결함 글(`run worker panicked`, `run returned without creating a folder`, 콘솔 알림 설치 실패)은 영어 하나다. 두 언어 글의 한국어 쪽에도 그 영어 세부가 든다.
- **`load` 거부의 `detail`.** `refusal()`은 `Input(Read)` 밖의 오류를 `Load { detail: format!("{error:?}") }`로 싣는다. 이미 있던 Debug 꼴이고, 지시 밖이라 그대로 두었다. 이제는 `reason`이 사람의 글을 지니므로 화면은 그쪽을 보이면 된다.
- **`docs/interfaces/hbs_runs.md` 113행.** "`list_runs`는 `hbs_run_store` 자신의 시험만 쓴다"는 함수가 지워져 낡았다. 범위 밖이다(요청 3).
- 소유자 확인 필요: 없음.

## 의존성과 lock 변경

- `Cargo.toml`, `Cargo.lock`, `tools/policy/wire-keys.txt`는 그대로다. 새 키는 없다.
- 루트 `fixtures/`는 바꾸지 않았다.
- 새 손 기준 파일(크레이트 안): `crates/hbs_cli/tests/control/start_refusals.lines`, `crates/hbs_engine_client/tests/replay/words.lines`
- 공개 표면: `hbs_wire::control::NotStarted.words`를 더했고, 쓰는 곳 없는 `hbs_run_store::list_runs`를 지웠다.

## 리드에게 요청

1. **`hbs_runs`(G 차선, 병합과 함께).**
   - `crates/hbs_runs/src/fixtures/mod.rs` 200행의 `NotStarted` 리터럴에 `words: None,`을 더한다. 이 줄 없이 이 가지를 병합하면 전체 gate가 컴파일에서 실패한다.
   - 거부의 글(`src/lib.rs` 215행 부근): `words`가 있으면 창 언어의 글을 보인다. 없으면(`digest_mismatch`, `busy`) 종류와 자료로 지은 자기 글만 보인다. 영어 창에 한국어 `message`를 붙이지 않는다.
2. **`run_bridge.rs`(hbs_cli).** 시작 거부와 함께 쌓인 실행의 진단이 stderr에 나오지 않을 수 있다(위 "남은 것").
   - 고칠 길: `poll_output`이 진단을 시작 결과보다 먼저 주거나, `Rejected` 뒤에도 남은 진단을 쓴다.
   - 그 뒤 `control::start_refusals_carry_the_engines_words_in_both_languages`의 stderr 대조를 엄격하게 바꾼다(그 줄이 늘 있음).
3. **`docs/interfaces/hbs_runs.md` 113행.** `list_runs`가 지워졌음을 반영한다(다음 G 꾸러미나 문서 꾸러미).
4. **(선택) `CliError::ExpectedChain.detail`을 `LocalizedText`로.** 그러면 사슬 거부의 두 언어 글이 온전해진다(`error.rs`, `run.rs`, `bench/selection.rs`).

REPORT FX-CLI3 2b9a4235dc5c655be6d25c74ce6bd7475db9d1e3 gate=PASS

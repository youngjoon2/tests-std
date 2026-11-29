# FU-LIM 보고
- rev: 19 | package: FU-LIM | status: done
- branch: pkg/FU-LIM | commit: c36425dcb8278680b7d8445043dcf682d86e8bcf | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

1. **`hbs_files`: 넘은 한도를 값으로(목표 1).**
   - `src/input.rs`: `InputError`에 갈래 `Limit { path: PathBuf, exceeded: InputLimitExceeded }`를 더했다. `message_in`의 글은 `{경로} · {InputLimitExceeded::message_in(lang)}`이다. `Read`의 글(`{경로} · 운영체제 원문: {detail}`)은 그대로다. `Read`의 문서 주석에서 FU-LANG이 단 한도 설명을 거뒀다.
   - `src/limits.rs`: `read_input_limited`는 `read_limited_exact`의 오류가 `InputLimitExceeded`이면 `Limit`을, 아니면 `Read { detail: 시스템의 글 }`을 준다. `read_input_limited_in`은 없앴다(언어가 바꾸던 것이 한도의 글뿐이었다). 내부 함수 `exceeded_of`가 두 곳(`read_input_limited`, `read_detail`)의 하향 변환을 나눠 쓴다.
   - `src/chain.rs`: `read_profile_chain`은 층마다 `read_input_limited`를 쓴다. 그래서 사슬은 `ChainError::Input(InputError::Limit { .. })`다. `read_profile_chain_in(leaf, expected, _lang)`은 `read_profile_chain`을 부르기만 한다(「계약과 다른 점」 1).
   - `src/lib.rs`: `read_input_limited_in`의 다시 내보내기를 지웠다.
   - `src/executable_pack.rs`: 영어 글 둘(`pack manifest: …`, `vendor DLL identity: …`)은 내부 함수 `recorded`로 지금까지의 `Debug` 꼴을 쓴다. 넘은 한도는 `Read { path, detail: "<한도의 영어 글>" }`의 꼴이다. 그 글이 실행 기록에 닿기 때문이다(「설계 결정」 3).
2. **빠짐없이 `match`하는 쪽(목표 2).**
   - `hbs_cli`:
     - `src/text.rs` `input_in`: `Limit` 행을 더했다. 글은 `hbs: {경로}: 파일을 읽지 못했다: {한도의 글}` / `hbs: {path}: could not read file: {limit}`이고, 그 언어로 짓는다. `--lang`의 콘솔 바이트는 전과 같다.
     - `src/reading.rs`: import 하나만 감싼다. 바이트 읽기와 사슬은 `hbs_files`를 바로 부른다(`loader.rs`, `fmt.rs`, `bench/mod.rs`, `bench/selection.rs`, `packs/mod.rs`, `packs/trust.rs`).
     - `src/loader.rs`: 모델 경로와 절차 경로의 `match`에 `Limit`을 더했다. 이미지(`image_at`)의 `Limit`은 `Unreadable`이고 글은 콘솔 언어의 `읽지 못했다: <경로>: <한도의 글>`이다(전과 같은 바이트).
     - `src/engine_control.rs` `refusal`: `Input(Limit)`은 `load` 거부다. `path`는 그 파일이고 `detail`은 `--lang`과 상관없이 한도의 영어 글이다. 이 갈래가 없으면 마지막 갈래의 `Debug` 꼴(`path: None`)이 된다. `reason`의 두 언어 글은 `input_in`이 언어마다 짓는다.
     - `src/bench/service.rs` `control_error`: `Input(Limit)`은 `invalid_request / bench_request_refused`이고 호스트의 이유가 두 언어다(사슬의 거부와 같다). 전에는 `io`에 콘솔 언어의 한도 글을 실었다.
     - `src/packs/mod.rs`, `trust.rs`: 매니페스트와 프로젝트 파일의 `Limit`은 `CliError::Pack`이다. 까닭은 두 언어의 한도 글(`limit_words`)이다.
   - `hbs_simhost` `src/faults.rs`, `src/start.rs`: `describe`에 `Limit` 갈래를 더했다. 영어 글이고 `read_input`은 이 갈래를 주지 않는다.
   - `hbs_workspace`:
     - `src/analysis.rs` `ReviewIssue::read`: 한도는 머리말의 두 언어(`Unavailable (input limit): file size` / `쓸 수 없음(입력 한도): 파일 크기`, `… line length` / `… 줄 길이`)다. 원문은 언어 없는 `{경로} · {size} > {limit}`, `{경로}:{line} · {size} > {limit}`이다.
     - 층 이유(`layer_reason_with_cause_in`), `extends` 발견, 실행 입력의 거부는 `message_in(lang)`을 이미 부르므로 코드를 바꾸지 않고 고쳐졌다.
     - 문서 주석(`ProcedureProblem::Input`, `beside.rs`, `lib.rs`의 다시 내보내기)을 맞췄다.
3. **계약 문서(목표 3).** 절 제목은 바꾸지 않았다. 이력의 글은 두고 "뒤에 바뀜(꾸러미 FU-LIM)"을 덧붙였다.
   - `hbs_files.md`: 2절 표면에 `Limit` 줄과 설명을 더했다. 35절의 한도 글 단락과 「채택」에 "뒤에 바뀜"을 달았다. 끝에 새 절 「꾸러미 FU-LIM: 한도 있는 읽기가 넘은 한도를 값으로」를 두었다(결함, 표면, 글, 그대로인 것, 기록의 바이트, 시험).
   - `hbs_cli.md`: 8.2절 표에 `Input(Limit)` 행을 더하고 `Input(Read)` 행에 "뒤에 바뀜"을 달았다. 19절(fmt)의 6, 19.8 표의 한도 행, 20.4의 S3-CX a 단락, FX-CLI의 「사람용 글의 언어」에 "뒤에 바뀜"을 달았다. 끝에 새 절 「꾸러미 FU-LIM: 넘은 입력 한도의 값」을 두었다.
   - `hbs_workspace.md`: 27.40의 4(절차 파일), 「층 이유의 원인」, 「꾸러미 FU-LANG」의 「남은 것」, AIC-F의 「프로필 사슬」 다시 내보내기에 "뒤에 바뀜"을 달았다. 끝에 새 절 「꾸러미 FU-LIM: DUT 프로필 사슬과 절차 파일의 입력 한도」를 두었다.
   - 상대 링크: 더한 글에 Markdown 링크가 없다. 방법은 `git diff -U0 -- docs`의 더한 줄에서 `](`를 센 것이다(0개). 다른 문서와 절은 백틱 안의 이름과 「」로만 가리킨다. gate의 links 단계도 통과했다.

## 수용 기준별 근거

1. **한국어 창과 영어 창의 사슬과 절차 파일의 층 이유.**
   - `hbs_workspace` `tests/derived/fu_lim.rs`의 `a_profile_chain_or_procedure_file_over_its_limit_is_said_in_the_windows_language`:
     - 실제 분석이 2097153바이트의 먼 층(`big.dut.toml`)과, 둘째 줄이 65537바이트인 절차 파일(`long.hbt`)을 읽는다.
     - 벤치 층의 이유가 손으로 적은 값이다: `DutProfileNotLoaded(Chain(Input(Limit { path, Bytes { 2097153, 2097152 } })))`, `DutProfileNotLoaded(Procedures(Input(Limit { path, Line { 2, 65537, 65536 } })))`.
     - `layer_reason_with_cause_in`의 두 언어 글이 손 글과 같다: `DUT 프로필을 읽지 못함 · {경로} · 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트` / `Could not read the DUT profile · {path} · Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes`, `DUT 절차 파일을 읽지 못함 · {경로} · 쓸 수 없음(입력 한도): 2행 길이 65537바이트, 한도 65536바이트` / `Could not read the DUT procedure file · … · Unavailable (input limit): line 2 is 65537 bytes, limit 65536 bytes`. 같음으로 보므로 `운영체제 원문`과 `OS message`가 없다.
   - 같은 곳의 `the_extends_of_a_profile_whose_farther_layer_is_over_its_limit_says_the_limit`: 프로필 문서의 `profile-chain-unresolved` 발견이 두 언어의 손 글이다.
   - 같은 곳의 `the_review_refuses_a_test_file_over_its_limit_with_the_limit_in_its_caption`: 검토 거부의 머리말과 원문이다.
   - `hbs_view_problems` `src/fixtures/mod.rs`의 `a_profile_chain_or_procedure_file_over_its_input_limit_is_said_in_the_windows_language`: 문제 패널의 벤치 층 줄이 두 언어에서 손 글과 같다(`DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 읽지 못함 · … · 쓸 수 없음(입력 한도): …)` 들).
   - `hbs_files` `tests/input_limits`의 `an_exceeded_limit_is_said_in_each_language_and_only_the_systems_words_are_named_so`: 라이브러리의 `message_in`이 두 한도와 두 언어에서 손 글과 같다.
2. **명령줄의 같은 경우가 `--lang`의 언어로.**
   - `hbs_cli` `tests/fx_cli`의 `a_profile_layer_and_a_procedure_file_over_their_limits_are_said_in_the_chosen_language`:
     - 실제 `hbs.exe`로 `check`와 `run --simulated`를 돌린다. 선택은 `--lang` 없음, `en`, `ko` 셋이다.
     - 먼 층의 크기 한도와 절차 파일의 줄 한도에서, stderr의 마지막 줄이 손 글이다(`hbs: {경로}: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): …` / `hbs: {path}: could not read file: Unavailable (input limit): …`). 종료는 2이고 실행 폴더가 없다.
   - 단위 시험 `text::tests::the_load_errors_have_the_words_of_8_2`(두 한도의 두 언어), `engine_control::refusal_words_tests::a_file_over_its_input_limit_is_refused_with_its_path_and_the_limit_in_each_language`, `bench::reason_tests::a_file_over_its_input_limit_is_the_hosts_refusal_with_its_reason_in_both_languages`.
   - `tests/check/limits` 넷과 `fx_cli::an_input_over_its_limit_is_said_in_the_chosen_language`는 고치지 않았고 통과한다. 콘솔의 바이트가 전과 같다는 뜻이다.
3. **운영체제의 I/O 오류는 `운영체제 원문`으로 남음.**
   - `fu_lim`의 첫 시험 끝: 없는 프로필 파일의 이유가 `DUT 프로필을 읽지 못함 · {경로} · 운영체제 원문: {detail}` / `Could not read the DUT profile · {path} · OS message: {detail}`이다. `detail`은 그 값의 시스템 글이다.
   - `hbs_files`의 `an_exceeded_limit_…`: `Read`의 두 언어 글이 손 글과 같다.
   - 고치지 않고 통과하는 시험이 더 있다: `hbs_view_problems` `surface::tables`(픽스처의 운영체제 오류에 `운영체제 원문`), `hbs_view_source`의 `part2::strip`, `surface::part2`.
4. **핵심 gate PASS.** 아래 「gate 출력」에 있다.

새 시험과 고친 시험마다 잡는 변이:

| 시험 | 잡는 변이 |
|---|---|
| `hbs_files` `input_limits::every_byte_boundary_reads_exact_bytes_and_one_more_refuses_before_decoding`(고쳐 씀) | 한도를 `Read`의 글로 실음(FU-LIM 전). 크기나 한도의 수가 틀림. 경로를 잃음 |
| `hbs_files` `input_limits::an_exceeded_limit_is_said_in_each_language_and_only_the_systems_words_are_named_so`(새) | 한도를 `Display`로 한 언어로 지음. 한도를 `운영체제 원문`/`OS message`로 부름. 경로를 뺌. 두 한도의 글이 뒤바뀜. `Read`가 더는 시스템의 글로 불리지 않음. `ChainError::Input`이 그 글을 옮기지 않음 |
| `hbs_files` `input_limits::import_and_each_chain_layer_use_the_same_budget_without_losing_error_paths`(고쳐 씀) | 조상 층의 한도를 `Read`의 글로 줌. 줄 한도를 값으로 주지 않음. `read_profile_chain_in`의 답이 언어에 따라 달라짐 |
| `hbs_files` `surface::every_field_is_public`(행 더함) | `Limit` 갈래나 그 필드가 없거나 공개되지 않음. 다른 갈래와 같음 |
| `hbs_files` `install::a_pack_manifest_and_a_vendor_library_over_their_limits_keep_the_words_of_before`(새) | `executable_pack`의 두 글이 새 값의 `Debug` 꼴(`Limit { .. }`)을 따름. 그러면 기록의 바이트가 바뀐다 |
| `hbs_cli` `text::tests::the_load_errors_have_the_words_of_8_2`(사례 더함) | `Limit` 행을 한 언어로 지음. 경로를 뺌. 두 한도의 글이 뒤바뀜 |
| `hbs_cli` `engine_control::refusal_words_tests::a_file_over_its_input_limit_is_refused_with_its_path_and_the_limit_in_each_language`(새) | 마지막 갈래의 `Debug` 꼴과 `path: None`. `detail`이 `--lang`을 따름. `reason`의 한 언어 글이 두 칸에 듦 |
| `hbs_cli` `bench::reason_tests::a_file_over_its_input_limit_is_the_hosts_refusal_with_its_reason_in_both_languages`(새) | 한도의 글을 `io`의 `detail`로 실음(FU-LIM 전). 이유가 없음. 이유가 한 언어 |
| `hbs_cli` `fx_cli::a_profile_layer_and_a_procedure_file_over_their_limits_are_said_in_the_chosen_language`(새) | `--lang`과 상관없이 한 언어의 한도 글. 경로를 뺌. 시스템의 글로 부름. `check`와 `run`의 글이 다름 |
| `hbs_workspace` `derived::fu_lim::a_profile_chain_or_procedure_file_over_its_limit_is_said_in_the_windows_language`(새) | 한국어 창에 영어 한도 글(FU-LIM 전의 동작). `운영체제 원문`으로 부름. 파일을 뺌. 사슬과 절차 파일의 글이 뒤바뀜. 시스템의 거절이 그 이름을 잃음 |
| `hbs_workspace` `derived::fu_lim::the_extends_of_a_profile_whose_farther_layer_is_over_its_limit_says_the_limit`(새) | `extends` 발견의 한국어 글에 영어 한도 글. 한도를 시스템의 글로 부름 |
| `hbs_workspace` `derived::fu_lim::the_review_refuses_a_test_file_over_its_limit_with_the_limit_in_its_caption`(새) | 검토 거부의 원문에 한도의 영어 글(FU-LIM 전). 머리말이 읽지 못한 파일의 것. 크기와 줄 한도가 뒤바뀜 |
| `hbs_view_problems` `fixtures::a_profile_chain_or_procedure_file_over_its_input_limit_is_said_in_the_windows_language`(새) | 패널의 층 줄이 창이 아닌 언어로 원인을 지음. 한도를 `운영체제 원문`/`OS message`로 부름. 두 원인의 글이 뒤바뀜 |

## 설계 결정과 이유

1. **`InputError`에 갈래를 더했다(`ChainError`가 아니라).**
   - 절차 파일은 `read_input_limited`의 `InputError`로 온다. 사슬도 층마다 같은 읽기다. 그래서 값을 지닐 곳은 `InputError` 하나다. `ChainError::Input`이 그것을 그대로 싣는다.
   - 브리프가 범위에 넣은 `hbs_simhost`가 빠짐없이 `match`하는 것도 `InputError`다.
   - 갈래 이름은 이미 있는 같은 꼴(`ProjectFileProblem::Limit`, `scenario_file::FileError::Limit`)을 따랐다. 필드 이름은 `limit.limit`를 피해 `exceeded`로 했다.
   - 다른 갈래처럼 경로를 싣는다. 사슬의 어느 파일인지 알려야 하기 때문이다.
2. **`_in` 읽기.** `read_input_limited_in`은 없앴다. 쓰는 곳이 범위 안뿐이었고, 그 언어가 바꾸던 것이 이제 없다(AGENTS 10).
   - `read_profile_chain_in`은 남겼다. 범위 밖의 조립(`crates/hbstudio/src/assembly_operate_look.rs`의 `profiles_facts`, `tests/aic_f/pickers.rs`)이 `hbs_workspace` 다시 내보내기로 부른다. 브리프의 판단 3대로 그쪽을 고치지 않았다.
   - 그 함수는 `read_profile_chain`과 같은 답이다. 조립의 코드도 고치지 않고 맞게 돈다: 오류의 `message_in(lang)`이 이제 그 언어의 한도 글을 짓는다.
   - import와 팩 나열 파일의 `_in`(`read_import_in`, `read_pack_files_in`, `load_registry_with_drivers_in`)은 글을 싣는 답(`ImportRead::Unreadable`, `PartProblem::Unreadable`)이라 그대로 두었다.
3. **기록의 바이트(브리프의 판단 1). 찾은 자리와 한 일.**
   - 사람이 읽는 새 글(`message_in`, `hbs_cli`의 8.2절 글, 층 이유, 발견)은 `run.jsonl`에 들지 않는다.
     - 적재의 거절은 실행 폴더 앞에서 끝난다.
     - 목록 프로필의 이유는 계획의 경고(`dut-profile-unreadable`)다. 기록은 거절한 진단만 메시지 없이 싣는다(`hbs_record` `RefusedDiagnostic`).
     - 이미지의 `Unreadable` 글도 기록에 없다. 머리에는 해시만 있다.
     - 엔진 제어와 벤치 제어의 답은 기록이 아니다.
   - 한도의 글이 기록에 닿는 자리는 읽기 오류의 `Debug` 꼴을 싣는 영어 글이다. 그 꼴은 이 꾸러미가 바꾸는 "오류 값의 꼴"을 따라 바뀐다.
     - (a) `hbs_files` `executable_pack`의 `pack manifest: {e:?}`. `hbs_cli` `run.rs`가 그 영어 까닭을 코드 명령 `code-host-unavailable` 거절의 `subject`로 기록에 쓴다(`packs/command.rs` `selected` → `Files::read`). 또 `hbs_driver_gdb`와 `hbs_driver_t32`가 시작에 실패하며 그 글을 stderr에 쓰면, 세션이 일찍 끝날 때 고장의 `detail`이 된다(`hbs_cli` `session.rs`의 `end_early`).
     - (b) 같은 파일의 `vendor DLL identity: {e:?}`(`hbs_driver_t32`의 DLL 확인).
   - (a)와 (b)는 범위 안이다. 그래서 바이트를 지켰다: 넘은 한도를 전의 꼴인 `Read { path, detail: "<영어 한도 글>" }`로 옮긴 뒤 `Debug`로 쓴다(`recorded`). 시험이 손 글로 그 바이트를 고정한다.
   - 바이트가 바뀌는 자리가 하나 남는다. 범위 밖의 `hbs_driver_std` `load.rs`의 `manifest read: {e:?}`다. 아래 「계약과 다른 점」 2와 「리드에게 요청」 1에 적었다.
4. **벤치 제어의 거부를 `bench_request_refused`로 했다.** `hbs_wire.md`는 `io` 등 입력 거부의 `detail`이 "원문 장비 응답, 파일 파서나 OS의 원문, 또는 원인 철자"라고 한다. 한도의 글은 그 어느 것도 아니다.
   - 전에는 `io`의 `detail`이 콘솔 언어(앱의 엔진은 영어)의 한도 글이었다. 그래서 한국어 창에 `입출력 오류 · Unavailable (input limit): …`이 나왔다.
   - 이제는 "그 밖의 오류"의 규칙(FR-FNB-3)대로 호스트의 이유가 두 언어로 실린다. 사슬의 거부도 이미 이렇다.
   - 제어 답의 종류가 `io`에서 `invalid_request`로 바뀌는 것은 이 경우(2 MiB가 넘거나 64 KiB가 넘는 줄이 든 벤치 파일)뿐이다.
5. **엔진 제어의 시작 거부 `detail`은 영어로 했다.** FX-CLI5의 규칙("detail은 `--lang`과 상관없는 영어 까닭, 글은 언어마다")을 따랐다. 앱은 엔진을 `--lang` 없이 띄우므로(`hbs_engine_client`의 `["engine"]`) 앱이 받는 바이트는 같다.
6. **검토 거부(`ReviewIssue`)의 원문에는 언어 없는 수를 두었다.** 머리말(`Phrase`)은 정적 글이라 수를 담지 못한다. 원문은 "원래의 자리나 원문 값"이다. 그래서 한도의 낱말은 머리말에 두 언어로, 수는 원문에 `{size} > {limit}`로 두었다. 디지스트 불일치의 원문 꼴(`{경로} · {a} / {b}`)을 따랐다.
7. **`hbs_simhost`의 갈래는 영어 글이다.** 그 `describe`는 다른 갈래도 영어이고, 그 읽기(`read_input`)는 이 갈래를 주지 않는다. 그래서 시험을 더하지 않았다. 기존 갈래에도 `describe`의 시험이 없다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_cli, hbs_files, hbs_simhost, hbs_view_problems, hbs_workspace]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 3 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1951 file(s) from 41 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 605 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

- gate는 커밋 직전의 작업 트리에서 돌렸고, 그 내용 그대로 커밋했다. gate 뒤에 고친 것은 없다. 작업 트리는 깨끗하다. 기록은 worktree의 `target\fu-lim-gate2.log`에 있다.
- 첫 번째 gate(`target\fu-lim-gate1.log`)도 PASS였다. 그것이 돌던 동안 계약 문서 두 줄을 고쳐서 다시 돌렸다.
- core 선택에 들지 않은 크레이트도 따로 clippy를 지나는지 확인했다: `hbstudio`, `hbs_assist`, `hbs_view_source`, `hbs_driver_std`, `hbs_driver_gdb`, `hbs_driver_t32`(`--all-targets --all-features`, 경고 없음). 그 시험은 돌리지 않았다.

## 계약과 다른 점, 남은 것

1. **`read_profile_chain_in`이 남았다(언어를 보지 않는다).** 범위 밖의 조립이 부르기 때문이다(설계 결정 2). `hbs_files`, `hbs_workspace`의 문서 주석과 두 계약 문서에 "조립이 부르는 동안 남는다"고 적었다.
2. **`hbs_driver_std`의 글이 기록에서 바뀔 수 있는 자리(판단 1. 범위 밖이라 고치지 않았다).**
   - `crates/hbs_driver_std/src/load.rs`(약 93~94행)는 `hbs_files::read_input_limited`의 오류를 `format!("manifest read: {e:?}")`로 짓는다. `main.rs`가 그것을 `hbs-driver-std: {error:?}`로 stderr에 쓴다. 그 stderr는 세션이 일찍 끝나면 고장의 `detail`로 기록에 든다(`hbs_cli` `session.rs`의 `end_early`).
   - 그 드라이버가 읽는 팩의 매니페스트가 1 MiB를 넘을 때만, 그 글이 `Read { .., detail: "Unavailable (input limit): …" }`에서 `Limit { .., exceeded: Bytes { size: …, limit: 1048576 } }`의 꼴로 바뀐다.
   - 호스트는 팩을 발견할 때 같은 한도로 매니페스트를 읽어 넘은 팩을 레지스트리에 넣지 않는다. 그래서 이것은 발견과 드라이버의 시작 사이에 파일이 커질 때뿐이다. 코드를 읽어 확인했고 시험으로 재현하지는 않았다.
3. **import의 한도는 그대로다(같은 증상의 다른 길).** 작업공간은 import를 언어를 받지 않는 `read_import`로 읽는다. 그 답(`ImportRead::Unreadable`의 `detail`, `hbs_plan::ImportSource::Unreadable`)은 글을 싣는다.
   - 그래서 import가 한도를 넘으면, 한국어 창의 계획 `import-unreadable` 진단과 실행 입력의 거부(`run_inputs.rs`의 `읽기 원문: {detail}`)에 영어 한도 글이 든다.
   - `운영체제 원문`이라 부르지는 않는다.
   - 값으로 지니려면 `hbs_files`의 `ImportRead`와 `hbs_plan`의 `ImportSource`를 바꾸는 계약 변경이 필요하다(`hbs_plan`은 범위 밖). `hbs_workspace.md`의 새 절 「남은 것」에 적었다.
4. **범위 밖 문서.** `docs/architecture/code-map/io.md` 288행(`limits.rs`의 주요 항목)에는 `read_input_limited_in`이 없어서 맞출 것이 없다. `docs/interfaces/hbstudio.md`의 조립 쪽 글은 `read_profile_chain_in`을 이름 짓지 않는다. 그 밖에 이 길을 적은 범위 밖 문서는 찾지 못했다(`grep`).
5. **확인하지 않은 것.**
   - 전체 gate(full mode).
   - core 선택 밖 크레이트(`hbstudio`, `hbs_assist`, 드라이버들)의 시험. 이 꾸러미는 그 소스를 바꾸지 않았다. 그쪽이 쓰는 `hbs_files` 표면은 갈래를 더하고 `read_input_limited_in`을 지운 것뿐이다. 지운 함수는 그쪽이 쓰지 않는다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`은 그대로다.

## 리드에게 요청

1. 「계약과 다른 점」 2를 판단해 주기 바란다(브리프의 판단 1: "바뀌면 멈추고 보고한다").
   - 범위 안의 자리(`executable_pack`)는 바이트를 지켰다.
   - 범위 밖의 `hbs_driver_std`는 매니페스트가 발견 뒤에 1 MiB를 넘게 커지는 경우에만 기록의 고장 `detail`이 바뀐다.
   - 받아들일 수 없으면 그 크레이트를 맞추는 꾸러미가 필요하다(같은 지킴, 또는 사람의 글).
2. FU-RUN2의 병합 뒤 `read_profile_chain_in`을 거둬 주기 바란다. 그 일은 세 가지다.
   - 조립(`crates/hbstudio/src/assembly_operate_look.rs`의 `profiles_facts`, `tests/aic_f/pickers.rs`)이 `read_profile_chain`을 부르게 한다.
   - `hbs_files`의 함수와 `hbs_workspace`의 다시 내보내기를 지운다.
   - `hbs_files` `tests/input_limits`의 한 줄을 지운다.
3. 「계약과 다른 점」 3(import의 한도 글)을 고칠지 정해 주기 바란다. 고친다면 `ImportRead`와 `hbs_plan::ImportSource`의 계약 변경이다.
4. 벤치 제어의 거부 종류 변경(설계 결정 4: 넘은 한도의 벤치 파일이 `io`에서 `invalid_request / bench_request_refused`와 두 언어의 이유로)이 FU-RUN2의 벤치 패널 작업과 맞는지 봐 주기 바란다. 패널은 그 철자와 이유를 이미 일반 규칙으로 보인다(`hbs_engine_client`의 `bench_reason_in`).
5. 이 본문을 `D:\hbstudio-wt\coord\packages\FU-LIM\report.md`에 옮겨 주기 바란다(실행 환경이 하위 에이전트의 보고 파일 쓰기를 거절했다).

REPORT FU-LIM c36425dcb8278680b7d8445043dcf682d86e8bcf gate=PASS

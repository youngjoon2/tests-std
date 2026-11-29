# FU-LANG 보고
- rev: 19 | package: FU-LANG | status: done
- branch: pkg/FU-LANG | commit: 9beb10c45f138322bb5966e4b1106e02ff088fd2 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

1. **입력 한도의 글(목표 1).** 모델이 넘은 한도를 값으로 지닌다. 글은 보일 때 그 언어로 짓는다.
   - `crates/hbs_workspace/src/registry.rs`: `ProjectFileProblem::Input(hbs_files::InputError)`를 `ProjectFileProblem::Limit(hbs_files::InputLimitExceeded)`로 바꿨다.
   - `project_bytes`의 한도 검사 둘(메타데이터의 크기, 읽은 바이트의 `check_input_limits`)이 값을 그대로 싣는다. `e.to_string()`은 없어졌다.
   - `crates/hbs_workspace/src/analysis.rs`의 `project_file_cause`: 원인 글이 `{경로}: {InputLimitExceeded::message_in(language)}`이다. 다른 경로 있는 원인(`Unreadable`, `NotToml`)과 같은 꼴이다. `운영체제 원문`이라는 이름은 붙지 않는다.
   - `crates/hbs_workspace/src/lib.rs`: `hbs_files::InputLimitExceeded`를 다시 내보낸다. 뷰는 `hbs_files`에 의존하지 않으므로 이렇게 해야 값을 이름 지을 수 있다.
   - 닿는 화면은 모두 `layer_reason_with_cause_in`을 쓰므로 함께 고쳐졌다: 문제 패널의 층 줄, 원문 보기의 띠와 알림, AI 조작 `get_diagnostics`의 층 줄. 이 세 크레이트의 소스는 바꾸지 않았다.
   - `crates/hbs_files/src/input.rs`: `InputError::Read`의 문서 주석을 바로잡았다. 한도 있는 읽기에서는 `detail`이 한도의 글이고, `message_in`은 그 글도 시스템의 글로 이름 짓는다. 코드는 바꾸지 않았다.
2. **전송 오류의 글(목표 2).** `WireError`가 자기 두 언어 글을 짓는다.
   - `crates/hbs_wire/src/common.rs`: `impl WireError { pub fn message_in(&self, lang: hbs_schema::language::Language) -> String }`를 더했다.
   - 글은 `hbs_cli`의 `line_fault_in`이 쓰던 글 그대로다. `Display`의 바이트는 그대로다.
   - 영어 글은 `Unencodable`에서만 `Display`와 다르다: `message_in`은 `Unsupported value: <detail>`이고 `Display`는 `<detail>`뿐이다. 둘 다 전과 같은 바이트다.
   - `crates/hbs_cli/src/text.rs`: `line_fault_in`은 `error.message_in(lang)`을 부른다. `line_fault`와 `line_fault_in`은 남겼다. 범위 밖의 파일 셋(`engine_control.rs`, `load_text.rs`, `packs/management.rs`)이 부르기 때문이다.
   - `crates/hbs_runs/src/load.rs`의 `store_reason`: `StoreError::Line`은 이제 `<n>행 · 기록 줄이 아님(<message_in의 글>)` / `Line <n> · Not a record line (<words>)`이다. `{fault:?}` Debug 철자는 없어졌다.
3. **조립의 시험(판단 3).** `crates/hbstudio/tests/surface/one_language.rs`의 `SYSTEM_TEXT`에서 `hbs_workspace/src/registry.rs`의 `e.to_string()` 줄을 지웠다(25에서 24). 머리 주석도 맞췄다. 그 시험은 표의 자리가 모두 아직 있는지 보므로, 그 줄을 남겨 두면 실패한다.
4. **시험 맞춤.**
   - `crates/hbs_workspace/tests/adopt/mod.rs`: `detail == expected.to_string()`은 시험 대상(`check_input_limits`)이 만든 영어 글을 기대하던 시험이다. 손으로 적은 값과 두 언어의 손 글을 기대하도록 고쳐 썼다.
   - `crates/hbs_view_source/tests/fixture/part2.rs`: 표의 `ProjectFile(_)` 값을 `Limit(Bytes { .. })`로 지었다. 그 시험은 첫 ` · ` 앞의 머리만 본다.
5. **계약 문서.** 절 제목은 바꾸지 않았다. 이력의 글은 두고 "뒤에 바뀜"이나 "바로잡음"을 덧붙였다.
   - `hbs_wire.md`: 2절의 표면에 `message_in`의 줄을 더했다. 「FR 수정 FX-CLI」의 `Display` 단락에 "뒤에 바뀜"을 달았다. 끝에 새 절 「꾸러미 FU-LANG: `WireError`의 두 언어 글」을 두었다(글의 표, 쓰는 쪽, 시험).
   - `hbs_runs.md`: FX-UI2d의 「기록 줄이 아닌 줄의 이유」에 "뒤에 바뀜"을 달았다. 끝에 새 절 「꾸러미 FU-LANG · 기록 줄이 아닌 줄의 이유」를 두었다.
   - `hbs_workspace.md`: 넘겨준 값에 `InputLimitExceeded`를, `ProjectFileProblem`의 표면에 `Limit` 줄을 더했다. 27.30의 3과 27.40.1의 5에 "뒤에 바뀜"을 달았다. 끝에 새 절 「꾸러미 FU-LANG: 프로젝트 파일의 입력 한도」를 두었다(결함, 표면, 원인의 글, 남은 것, 시험).
   - `hbs_files.md`: 35절의 한도 글 단락에 "바로잡음"을 달았다. `InputError::message_in`이 한도의 글도 `운영체제 원문`이라 이름 짓는다는 것과, 값을 지니는 두 쪽, 그대로인 길을 적었다.
   - 상대 링크: 문서에 더한 글에는 Markdown 링크가 없다. 다른 문서는 백틱 안의 이름으로만 가리킨다. 방법: `git diff`에서 더한 줄 가운데 `](`가 든 줄을 찾았다. 나온 셋은 모두 `input.rs`의 rustdoc 링크(`crate::read_limited_exact`, `crate::check_input_limits`, `crate::InputLimitExceeded`)다. 셋 다 `hbs_files`의 뿌리에서 다시 내보낸다(`lib.rs`). clippy를 지나는 빌드가 그 소스를 컴파일했다.

## 수용 기준별 근거

1. **한국어 창과 영어 창의 입력 한도 글.**
   - `hbs_workspace` `tests/adopt/mod.rs`의 `project_inputs_report_the_shared_line_and_byte_limits_before_toml`: 진짜 레지스트리, 분석, 층 이유의 길을 본다.
     - 한 줄이 65537바이트인 파일과 2097153바이트의 UTF-8이 아닌 파일을 쓴다.
     - 레지스트리의 상태가 손으로 적은 `Limit(Line { line: 1, size: 65537, limit: 65536 })`, `Limit(Bytes { size: 2097153, limit: 2097152 })`다.
     - 열린 `.hbt`의 레지스트리 층이 그 값의 `Unavailable(ProjectFile(File { .. }))`다.
     - `layer_reason_with_cause_in`의 글이 두 언어 모두 손 글과 같다. 한국어는 `프로젝트 파일에 문제가 있음 · {경로}: 쓸 수 없음(입력 한도): 1행 길이 65537바이트, 한도 65536바이트`, 영어는 `Problem with the project file · {경로}: Unavailable (input limit): …`이다.
     - 두 글 모두 `운영체제 원문`과 `OS message`가 없다.
   - `hbs_view_problems` `src/fixtures/mod.rs`의 `a_project_file_over_its_input_limit_is_said_in_the_windows_language`: 문제 패널의 층 줄(`rows::layer_text`)이 두 언어에서 손 글과 같다. 한국어는 `레지스트리: 쓸 수 없음(프로젝트 파일에 문제가 있음 · C:\hbs-fixture\프로젝트\hbstudio.toml: 쓸 수 없음(입력 한도): 2행 길이 65537바이트, 한도 65536바이트)`, 영어는 `Registry: Unavailable (Problem with the project file · …: Unavailable (input limit): line 2 is 65537 bytes, limit 65536 bytes)`이다.
   - `hbs_workspace` `tests/derived/layers.rs`의 `each_project_file_fault_is_said_after_the_reason_in_both_languages`: 크기 한도와 줄 한도의 행 둘을 표에 더했다.
2. **`WireError`의 두 언어 글과 `hbs_runs`의 기록 줄 오류 글.**
   - `hbs_wire` `tests/fault_words/`의 `each_fault_has_its_words_in_both_languages`: 다섯 갈래의 영어와 한국어 글이 손 글과 같다.
   - 같은 곳의 `the_english_display_keeps_its_bytes`: 다섯 갈래의 `Display`가 전의 바이트다.
   - `hbs_runs` `tests/results/input_reads.rs`의 `a_line_that_is_no_record_line_is_said_in_both_languages`: 다섯 갈래의 이유가 두 언어에서 손 글과 같다(`3행 · 기록 줄이 아님(JSON 객체가 아니다)`, `Line 3 · Not a record line (Missing member: step)` 들). Debug 철자가 없다.
   - `hbs_cli` `src/text.rs`의 단위 시험 `a_line_that_is_no_record_line_names_its_cause`는 고치지 않았고 통과한다. 다섯 갈래의 한국어 `<까닭>`이 전과 같다는 뜻이다.
3. **`hbs_view_monitor`의 남은 자리.** 아래 「계약과 다른 점, 남은 것」 1에 적었다.
4. **핵심 gate PASS.** 아래 「gate 출력」에 있다.

새 시험과 고친 시험마다 잡는 변이:

| 시험 | 잡는 변이 |
|---|---|
| `hbs_wire` `fault_words::each_fault_has_its_words_in_both_languages` | 한 언어의 글을 다른 언어 자리에 냄. 한 갈래의 글을 다른 갈래에 줌. 키·멤버 이름·`detail`을 빼거나 바꿈. `Unencodable`의 글이 `Unsupported value: ` 없이 `detail`뿐임 |
| `hbs_wire` `fault_words::the_english_display_keeps_its_bytes` | `Display`를 `message_in(English)`로 다시 씀(그러면 `Unencodable`에 머리가 붙는다). `Display`를 한국어로 지음 |
| `hbs_runs` `a_line_that_is_no_record_line_is_said_in_both_languages`(고쳐 씀) | `Debug` 철자를 씀(FU-LANG 전의 동작). 한국어 글에 영어 `Display`를 넣음(FX-UI2d 전의 동작). `message_in`을 정해진 한 언어로 부름. 갈래의 글이 뒤바뀜 |
| `hbs_workspace` `adopt::project_inputs_report_the_shared_line_and_byte_limits_before_toml`(고쳐 씀) | 한도를 영어 글로 `InputError::Read`의 `detail`에 실음(FU-LANG 전의 동작). 원인을 `운영체제 원문`으로 부름. 원인에 파일 경로가 없음. UTF-8이 아닌 큰 파일을 크기보다 줄로 거절함. 층 이유가 그 값을 싣지 않음 |
| `hbs_workspace` `derived::layers::each_project_file_fault_is_said_after_the_reason_in_both_languages`(행 둘 더함) | 한국어 원인에 영어 한도 글을 넣음. `Bytes`와 `Line`의 글이 뒤바뀜 |
| `hbs_view_problems` `fixtures::a_project_file_over_its_input_limit_is_said_in_the_windows_language` | 패널의 층 줄이 창이 아닌 언어로 원인을 지음. 한도 글이 영어이거나 `운영체제 원문`으로 불림 |

## 설계 결정과 이유

1. **`ProjectFileProblem::Input(InputError)`를 `Limit(InputLimitExceeded)`로 바꿨다. `InputError`에 갈래를 더하지 않았다.**
   - `InputError`와 `ChainError`는 `#[non_exhaustive]`가 아니다. `hbs_cli`(`src/loader.rs`, `src/load_text.rs`)와 `hbs_simhost`(`src/faults.rs`, `src/start.rs`)가 빠짐없이 `match`한다. 갈래를 더하면 범위 밖의 크레이트가 컴파일되지 않는다. `hbs_files.md` 35절이 한도를 `InputError::Read`의 `detail`에 싣는 까닭도 이것이다.
   - `ProjectFileProblem::Input`을 짓는 곳은 `project_bytes`의 한도 검사 둘뿐이었다. 그래서 그 갈래의 뜻은 처음부터 "입력 한도"였다. 이름을 `Limit`으로 바꿔 지닌 값과 맞췄다.
   - `ProjectFileProblem`은 `#[non_exhaustive]`다. 그 갈래를 이름 짓던 곳은 `hbs_workspace`의 시험과 `hbs_view_source`의 시험 fixture뿐이었다(둘 다 범위 안).
   - 이미 있던 같은 꼴을 따랐다: `scenario_file::FileError::Limit(InputLimitExceeded)`이 값을 지니고 `message_in(lang)`으로 짓는다.
2. **원인 글은 `{경로}: {한도의 글}`이다.** 경로를 싣는 프로젝트 파일의 다른 원인(`Unreadable`, `NotToml`)과 같은 꼴이다. 전의 `{경로} · 운영체제 원문: …`은 `InputError::message_in`의 꼴이었다.
3. **`WireError::message_in`의 이름과 글.**
   - 이름은 이 저장소의 오류 글 함수(`InputError`, `ChainError`, `TomlError`, `InputLimitExceeded`의 `message_in`)를 따랐다.
   - 글은 판단 1대로 `hbs_cli`의 것이다. `Display`는 기록과 로그의 바이트라 그대로 두었고, 그래서 `Unencodable`의 영어만 두 글이 다르다. 계약 표에 적었다.
4. **`hbs_runs`는 `hbs_wire`를 일반 의존으로 갖지 않는다(`Cargo.toml`은 보호 경로).** `StoreError::Line`이 싣는 값의 고유 메서드라 크레이트를 이름 짓지 않고 부른다. FU-GB가 `StartedBy`에 쓴 길과 같다. 매니페스트는 바꾸지 않았다.
5. **"같은 꼴의 다른 자리"는 이렇게 찾았다.**
   - 한 언어 장치의 셋째 규칙이 모델과 UI 크레이트의 `e.to_string()`, `{e}`를 모두 나열한다.
   - 그 가운데 시스템의 글이 아니라고 적힌 자리는 `registry.rs` 하나였다(`SYSTEM_TEXT`의 나머지 `hbs_workspace` 줄은 운영체제의 I/O 오류, std의 오류다).
   - 그래서 다른 크레이트의 한 언어 `Display`가 `detail`에 들어가는 자리는 이 길에 더 없다.
   - 다른 길로 같은 화면에 같은 증상이 나오는 자리는 있다. 「남은 것」 2에 적었다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_cli, hbs_files, hbs_runs, hbs_view_problems, hbs_view_source, hbs_wire, hbs_workspace, hbstudio]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2839 file(s) from 70 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 803 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸고, 그 내용 그대로 커밋했다. gate 뒤에 고친 것은 없다. 작업 트리는 깨끗하다. gate 기록은 worktree의 `target\fu-lang-gate1.log`에 있다.

## 계약과 다른 점, 남은 것

1. **`hbs_view_monitor`의 남은 자리(꾸러미 FU-RUN의 파일이라 범위 밖이다. 수용 기준 3).**
   - `crates/hbs_view_monitor/src/form.rs`의 `unsendable(lang, what, fault: &impl std::fmt::Debug)`(약 470~480행)는 지금도 `{what} · 보낼 수 없는 값({fault:?})` / `{what} · Value cannot be sent ({fault:?})`로 Debug 철자를 쓴다.
   - 부르는 곳은 둘이다: `form.rs` 약 463행(`manual_argument`의 인자)과 `form/direct.rs` 약 299행(직접 고른 끝점의 `한계 수량 {text}`). 두 곳의 `fault`는 `hbs_wire::WireError`다.
   - 맞출 때 `fault.message_in(crate::schema_language(lang))`를 쓸 수 있다. 그 크레이트는 `hbs_wire`를 일반 의존으로 갖지 않지만, 고유 메서드라 부를 수 있다.
   - 함께 바뀔 것: 시험 `tests/form/controls.rs`의 `a_value_the_wire_cannot_carry_is_said_in_the_windows_language`(Debug 철자를 기대한다), 계약 `docs/interfaces/hbs_view_monitor.md` 92행(「FX-UI2d · 보낼 수 없는 값」의 `<코덱의 철자>`).
2. **같은 화면에 같은 증상이 남는 다른 길(고치지 않았다).**
   - 대상: 작업공간이 DUT 프로필의 사슬과 그 절차 파일을 언어를 받지 않는 한도 있는 읽기로 읽는 길이다. 사슬은 `beside.rs`의 `Reader::chain`이 `read_profile_chain(leaf, &[])`로, 절차 파일은 `Reader::file`이 `read_input_limited(path, None, limits)`로 읽는다.
   - 어떻게 나오는가: 그 읽기는 넘은 한도의 영어 글을 `InputError::Read`의 `detail`에 싣는다(`hbs_files.md` 35절의 계약 동작). 이것이 `ProfileProblem::Chain`, `ProcedureProblem::Input`, `layer_reason_with_cause_in`, `InputError::message_in`을 지난다. 그래서 2 MiB가 넘거나 64 KiB가 넘는 줄이 든 `.dut.toml`이나 절차 파일에서는 한국어 창에 `DUT 프로필을 읽지 못함 · {경로} · 운영체제 원문: Unavailable (input limit): …`이 나온다. 코드를 읽어 확인했고 시험으로 재현하지는 않았다.
   - 같은 글은 `run_inputs.rs`의 실행 입력 거부와 `derived.rs`의 `extends` 발견(`먼 층을 읽지 못한다(…)`)에도 들어간다.
   - 고치지 않은 까닭: 이것은 "다른 크레이트의 한 언어 `Display`를 `detail`에 넣는 자리"가 아니라 `hbs_files`의 계약 동작이다. 값으로 지니려면 `InputError`나 `ChainError`에 갈래가 있어야 하는데, 그것은 범위 밖의 빠짐없는 `match`(설계 결정 1)를 바꾸는 계약 변경이다. `hbs_workspace.md`의 새 절과 `hbs_files.md` 35절의 "바로잡음"에 적었다.
3. **범위 밖의 낡은 문서(FU-DOC이나 주도 세션의 몫이다).**
   - `docs/interfaces/hbstudio.md` 1227행: 예외 표의 `registry.rs` 줄이 "그 자리는 고치지 않고 표에 남는다"고 적는다. 그 줄은 이제 없다.
   - `docs/interfaces/hbstudio.md` 1126행: `hbs_runs/src/load.rs`가 "코덱의 철자를 붙인다"고 적는다. 이제 코덱의 글이다.
   - `docs/process/handover.md` 155행: 남은 것(`WireError`의 두 언어 글, `project_bytes`)이 이 꾸러미로 닫혔다.
   - `docs/architecture/code-map/io.md` 226행(`hbs_wire`의 `common.rs`): `message_in`을 더할 수 있다.
4. **`WireError`를 스스로 옮기는 다른 곳(요청 밖이라 고치지 않았다).** `crates/hbs_engine_client/src/types.rs`의 `ProtocolFault::detail_in`은 갈래마다 자기 두 언어 글을 짓는다. 그 글은 `hbs_cli`의 것과 다르다(`JSON 객체가 아님`, `Missing field · <field>`, `Unencodable`은 `detail`뿐). 맞출지는 주도 세션이 정할 일이다. `hbs_simhost/src/text.rs`와 `hbs_link/src/why.rs`의 글은 화면의 글이 아니라고 보고 보지 않았다.
5. **확인하지 않은 것.**
   - 전체 gate(full mode)는 돌리지 않았다.
   - core 선택에 들지 않은 크레이트(`hbs_view_monitor`, `hbs_engine_client`, `hbs_assist`)의 시험은 돌리지 않았다. 이 꾸러미는 그 크레이트의 소스를 바꾸지 않았고, 공개 표면에는 더하기만 했다.
   - 예외는 `ProjectFileProblem::Input`의 이름 바꿈이다. 그 이름을 쓰던 곳은 저장소 전체에서 찾아 모두 고쳤다. 커밋 뒤 `ProjectFileProblem::Input`을 찾은 결과는 `crates/`에서 0개이고, 문서에는 `hbs_workspace.md` 새 절의 이력 글 두 줄만 남는다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`은 그대로다.

## 리드에게 요청

1. 「남은 것」 1의 `hbs_view_monitor` 자리를 FU-RUN의 병합 뒤에 맞춰 주기 바란다.
2. 「남은 것」 2(사슬과 절차 파일의 한도 글)를 고칠지 정해 주기 바란다. 고친다면 `InputError`(또는 `ChainError`)의 계약 변경 꾸러미가 필요하다. 그 꾸러미는 `hbs_cli`와 `hbs_simhost`의 빠짐없는 `match`까지 함께 고친다.
3. 「남은 것」 3의 문서 넷을 맞춰 주기 바란다.
4. 이 본문을 `D:\hbstudio-wt\coord\packages\FU-LANG\report.md`에 옮겨 주기 바란다(실행 환경이 하위 에이전트의 보고 파일 쓰기를 거절했다).

REPORT FU-LANG 9beb10c45f138322bb5966e4b1106e02ff088fd2 gate=PASS

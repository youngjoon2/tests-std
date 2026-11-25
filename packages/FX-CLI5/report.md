# FX-CLI5 보고
- rev: 16 | package: FX-CLI5 | status: done
- branch: pkg/FX-CLI5 | commit: 592304bceb2f390f550ff9e022e8b7fb863ea77f | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일이다. 시험은 모두 핵심 gate의 선택에서 돈다. "변이"는 고치기 전 코드나 되돌린 코드에서 그 시험이 잡는 실패이고, (돌림)으로 표시한 것은 실제로 넣어 돌려 확인하고 되돌렸다.

| 지적 | 한 일 | 시험 | 변이 |
|---|---|---|---|
| FX-MRG2 요청 1 (뿌리 표시, 쓰는 쪽), 판단 1 | **고침.** 기록 판 3 머리 `inputs` 항목에 선택 멤버 `path_kind`(`from_root` / `as_received`)를 더했다. 판은 3 그대로다. 쓰는 쪽(`hbs run`, 엔진 모드, 수동 기록)이 모든 입력에 싣는다. 접기는 판 3에서 받고, 판 1·2에 있으면 `Misplaced { n: 0 }`이다. 멤버가 없으면 받은 글 그대로의 뜻이다. `hbs_runs`는 고치지 않았다(「설계 결정」) | `hbs_cli`: `headers::every_input_says_whether_its_path_is_from_the_root_or_as_received`(실제 실행 머리를 본다. 예제 프로젝트의 테스트·프로필·모델은 `from_root`, 제품 자리 타입은 `as_received`, 데모 프로젝트의 프로젝트 자리 타입은 `from_root`, 프로젝트 없는 1단계 실행은 모두 `as_received`), `run_inputs::tests::a_header_path_is_from_the_project_root_or_as_received`. `hbs_wire`: `path_kinds::*` 넷. `hbs_record`: `fold::only_a_header_of_version_3_says_what_its_paths_are`. 머리를 기준과 견주는 기존 시험 모두가 입력마다 가린 멤버를 기대한다 | 쓰는 쪽이 멤버를 싣지 않으면 `headers` 시험이 `left: 0 right: 9`로 실패한다(돌림). 접기가 판 2의 멤버를 받으면 `fold` 시험이 `Ok`로 실패한다(돌림). 쓰기가 다른 입력의 종류를 쓰면 `path_kinds` 시험 둘이 실패한다(돌림) |
| FX-CLI3 요청 4, FX-GEN2 요청 2 (사슬 거부의 두 언어), 판단 2 | **고침.** `CliError::ExpectedChain.detail`을 `LocalizedText`로 바꿨다. 짓는 곳(`run.rs`의 `verify_expected`, `bench/selection.rs`의 `pin`)은 두 언어로 짓는다. 쓰는 곳(`error_message_in`, `text::bench_error_in`, `run.rs`의 콘솔 줄)은 그 줄의 언어를 고른다. 시작 거부의 `data.detail`은 영어 세부다. 앞에는 오류의 `Debug` 꼴이라 콘솔 언어의 글이 섞였다 | `fx_cli5::a_profile_chain_refusal_says_its_cause_in_one_language`(실제 `hbs.exe engine`을 `--lang en`과 `ko`로 돌려 답의 `words`·`message`·`detail`과 stderr 줄을 본다), `engine_control::refusal_words_tests::a_profile_chain_refusal_says_its_cause_in_the_language_of_each_word`, `run::tests::expected_inputs_cover_each_profile_in_leaf_first_order_and_the_bundle`(세 까닭의 두 언어 글) | 한국어 글에 영어 세부가 들면 두 시험이 `쓸 수 없음(expected 2 files, read 1)`로 실패한다(돌림) |
| FX-GEN-W2 요청 2 (`RunInputFiles`의 `Option` 꼴), 판단 5 | **고침.** 형식 매개변수, 트레잇 `ProcedureFiles`와 그 두 구현을 지웠다. `procedure`는 이제 목록 하나의 꼴이다. `hbs_cli/tests/run_digests`와 `hbs_files/tests/run_inputs`의 `procedure: None`을 `&[]`로 바꿨다 | 기존 `hbs_files` `run_inputs::*`, `hbs_cli` `run_digests::*`(손 해시) | 꼴의 정리라 동작 변경이 없다 |
| FX-GEN-W2 요청 2 (`Listed::NotLoaded`의 한 글) | **요청(범위 밖).** 리드에게 요청 2 | - | - |
| FX-GEN-W2 요청 3 (`Binder::new`), 판단 5 | **고침.** `Binder::new`를 지우고 `with_layers` 하나로 둔다. `build.rs`는 `layers`에 항목이 없는 입력에 `ProcedureLayers::default()`를 준다 | 기존 `hbs_plan` 시험 전부 | 동작 변경이 없다 |
| FX-END 요청 1 (명령줄 사전 점검 거부의 고정 어휘), 판단 6 | **고침.** 거부 줄이 ux 3 낱말과 철자를 함께 보인다. 예: `hbs: [사전 점검] 시뮬레이션할 수 없음 · cannot-simulate: <subject>`, `DUT 모델 없음 · dut-model-missing`, `허용 안 됨 · driver-not-enabled`. 영어는 `Cannot simulate`, `No DUT model`, `Not permitted`다. 표는 `load_text::PREFLIGHT_WORDS`다. 화면 표와 같은지는 시험이 실행 때 `hbs_runs/src/words.rs` 원문을 읽어 본다. 낱말 없는 철자는 지금처럼 철자만 쓴다 | `load_text::tests`의 `the_refusals_of_preflight_have_the_words_of_20_9`, `a_refusal_says_its_word_of_ux_3_in_each_language_and_its_spelling`, `the_refusal_words_are_the_results_screens`. `run::tests`의 `refusal_line` 시험, `headers::refusals`, `fx_simcmd::without_host_only_the_command_cannot_be_simulated`(실제 `hbs.exe`의 줄 전체) | 표를 쓰지 않으면 `load_text` 시험 둘이 철자만의 줄로 실패한다(돌림). 화면 표와 다른 행은 `the_refusal_words_are_the_results_screens`가 잡는다 |
| FX-SIMCMD 요청 2 (호스트 하나), 판단 3 | **고침.** 새 `src/packs/command/host.rs`의 `Host`가 벤치와 시뮬레이션이 함께 쓰는 호스트다. `src/sim_commands.rs`를 지웠다. `bench/drive/commands.rs`에는 벤치 루프가 이 호스트를 부르는 자리만 남았다. 출력 시계는 실행 시계다(`finished_on`, 벤치 `engine`, 시뮬레이션 `virtual`). `values::finished`를 지웠다. 팩 시험도 `finished_on`을 쓰고, 그 벡터의 시계 `virtual`을 준다 | 기존 `bench_run::commands::*`(벤치 대화록·기록), `fx_simcmd::*`(시뮬레이션, 한도, 엔진 모드). 새 `fx_cli5::one_host_starts_the_code_commands_of_every_run`은 이 크레이트에서 팩 프로세스를 여는 파일이 호스트와 팩 시험뿐임을 본다 | 기점 e72b5022에서는 `sim_commands.rs`와 `bench/drive/commands.rs`가 각자 `PackProcess::open(`을 불러, 새 시험의 목록이 셋이 된다(`git show`로 확인) |

이의는 없다.

**바뀐 기존 기대와 fixture**

- 머리를 기준과 견주는 `hbs_cli` 시험: `support::reissued_header`가 판 1 기준 머리의 입력마다 가린 `path_kind`를 더한다. 그 사례는 새 손 사례 `fixtures/s7/paths/path-kind.cases`다.
- `fixtures/s8/procedure_layers/layers.run.jsonl`(판 3 기준): 머리 입력 일곱에 `"path_kind":"*"`를 더했다. 다른 바이트는 그대로다.
- `MASKED_HEADER_FIELDS`에 `inputs[].path_kind`를 다섯째로 더했다. `tests/pin`의 기대도 바꿨다.
- `cannot-simulate` 줄의 기대를 바꿨다: `run.rs` 시험, `tests/headers/refusals.rs`, `tests/fx_simcmd`.

## 수용 기준별 근거

**공통 4절**

1. 위 표가 근거다.
2. 계약 문서를 판단대로 고쳤다. 고친 곳은 모두 다루는 절의 하위 절이나 그 자리이고, 파일 끝에 붙인 것은 없다.
   - `hbs_record.md`
     - 2절 표면: `Header::path_kinds`, `path_kind`, `PathKind`
     - 견줌 문단
     - 「기록 판 3」의 낡은 문단
     - 새 하위 절 「기록 판 3: 입력 경로의 종류」(「끝 자체를 적는 줄」 앞)
   - `hbs_wire.md`
     - 표면의 `MASKED_HEADER_FIELDS`
     - 8절의 머리 가림
     - 새 8.4절
   - `hbs_cli.md`
     - 새 7.5.1절
     - 20.9의 거부 줄과 새 「사전 점검 거절의 고정 어휘」
     - 22.3 표의 `ExpectedChain` 행, 22.5의 「시작 거부의 글」
     - 계약 39 `host_only` 절의 경로, 새 「코드 명령 호스트 하나」
   - `hbs_files.md` 39절
3. 사람, 장비, 스크린샷, sleep, 합성 입력이 필요한 확인은 없다. 띄운 프로세스는 다음뿐이다: `hbs.exe`, `hbs-sim.exe`, `hbs-peer.exe`(재생 상대), 기존 벤치 시험의 `hbs-driver-std.exe`(루프백).
4. 핵심 gate PASS(아래).

**지시의 수용 기준**

1. 뿌리 안과 밖이 섞인 실행: `headers::every_input_says_whether_its_path_is_from_the_root_or_as_received`. 실제 실행 기록을 코덱으로 다시 읽은 머리를 본다.
   - 판 1·2를 지금처럼 접는 시험은 그대로 통과한다.
   - 새 판 3 손 기준은 새 파일 `fixtures/s7/paths/paths.run.jsonl`이다. `hbs_wire` `path_kinds`가 다음을 본다: 줄마다 왕복, 접기, 판 1·2로 바꾸면 `Misplaced`.
2. 사슬 거부: `fx_cli5::a_profile_chain_refusal_says_its_cause_in_one_language`.
   - `--lang en`: stderr에 한글이 없고, 줄은 `hbs: profile chain: Unavailable (expected 2 files, read 1)`이다.
   - `--lang ko`: 줄은 `hbs: 프로필 사슬: 쓸 수 없음(기대 2개, 읽은 1개)`이고, 영어 세부가 없다.
   - 답의 `words`는 각 언어가 한 언어다.
3. 호스트 하나: `bench_run::commands`와 `fx_simcmd`가 같은 호스트로 통과한다. `fx_cli5::one_host_starts_the_code_commands_of_every_run`이 두 번째 구현이 없음을 본다.

## 설계 결정과 이유

**`path_kind`의 자리는 `Header::path_kinds`다(`InputRef`의 필드가 아니다)**

- `InputRef`에 필드를 더하면 `hbs_runs/tests/results/input_reads.rs`와 `record_paths.rs`의 구조체 식이 깨진다. 그 경로는 범위의 `path`에 없다(`crates/hbs_runs/src/**`만 있다).
- `Header`를 구조체 식으로 짓는 곳은 모두 범위 안이다.
- 꼴은 `Vec<Option<PathKind>>`다.
  - `None`은 그 항목에 멤버가 없다는 뜻이다.
  - 빈 목록은 어느 항목에도 멤버가 없다는 뜻이다. 읽기는 멤버가 하나도 없으면 빈 목록을 준다.
  - 쓰기는 길이가 `inputs`와 다른 비지 않은 목록을 `Unencodable`로 거절한다. 종류가 다른 입력에 붙지 않게 하려는 것이다.
- 읽는 쪽은 `Header::path_kind(index)`로 읽는다. 그래서 `hbs_runs`는 고칠 곳이 없다.

**멤버의 이름과 철자**

- 이름은 `path_kind`, 철자는 `from_root`와 `as_received`다.
- 멤버 이름은 `wire-fields.txt`에 더했다. 철자는 값이라 `wire-keys.txt`는 그대로다.
- 수동 기록의 경로는 받은 글 그대로라 모두 `as_received`로 싣는다.

**기준과의 견줌**

- 경로와 종류는 함께 실행 자리에 따라 바뀐다. 그래서 둘을 함께 가린다.
- 멤버가 없는 기준 기록(1·2단계 전부, `hbs_run_store` 기준 시험)은 가린 바이트가 그대로다.
- 종류의 값은 위의 전용 시험들이 본다.

**호스트 하나**

- 실행마다 다른 것은 생성 인자 둘이다.
  - 호출의 끝 `Bound`: 벤치는 `Deadline`(엔진의 기한), 시뮬레이션은 `RealTime(PROCESS_LIMIT)`.
  - 실행 시계.
- `Host::expire`는 끝의 뜻대로 앞과 같게 처리한다.
  - 벤치: 엔진에 끝을 준다. 엔진이 진 콜백 답과 취소를 낸 뒤에 거둔다.
  - 시뮬레이션: 프로세스를 끝내고 줄을 쓴다.
- 호스트는 콘솔에 직접 쓰지 않고 줄을 돌려준다(`Woke::said`). 쓰기 실패 규칙은 각자 앞과 같다. 벤치는 오류이고, 시뮬레이션은 알리지 않는다.

**`ExpectedChain` 시작 거부의 `detail`**

- 영어 세부를 쓰는 갈래를 따로 두었다. 다른 거부와 같이 언어와 상관없는 값이다.

**사전 점검 표의 대조**

- 다른 크레이트의 `.rs`를 `include_str!`하면 gate의 컴파일 원천 검사가 거부한다(첫 gate의 실패).
- 그래서 실행 때 저장소의 `hbs_runs/src/words.rs`를 읽는다. 길은 `CARGO_MANIFEST_DIR`이고, 이 크레이트의 다른 시험과 같은 방법이다.

**명령줄에 `이 버전이 모르는 값`을 쓰지 않았다**

- 명령줄의 그 철자는 이 판이 아는 종류라서 그 문구가 사실이 아니다.
- 낱말이 없는 철자는 철자만 쓴다(요청 4).

**`ProcedureFiles`의 이름**

- `hbs_files/src/lib.rs`(범위 밖)가 이 이름을 다시 내보낸다.
- 그래서 목록 타입의 이름으로 남겼다: `pub type ProcedureFiles<'a> = &'a [InputFile]`. 필드 타입이 이것을 쓴다.

**사람용 글(영어 / 한국어)**

- 사슬 거부 까닭. 글은 앞과 같고 두 언어가 짝이 됐다.
  - `expected {n} files, read {m}` / `기대 {n}개, 읽은 {m}개`
  - `expected {경로}, read {경로}` / `기대 {경로}, 읽은 {경로}`
  - `a test file of a controlled run has no digest` / `제어 실행의 테스트 파일에 다이제스트가 없다`
- ux 3 고정 어휘만 썼고, 새 상태 낱말은 없다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3111 file(s) from 86 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 817 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 선택
  - 바뀐 파일의 소유 크레이트: hbs_cli, hbs_files, hbs_plan, hbs_record, hbs_wire
  - 범위의 크레이트 항목 전부(hbs_runs, hbstudio, hbs_workspace, hbs_knowledge_mcp, hbs_engine, hbs_engine_client, hbs_simhost, hbs_run_store 포함)
  - 바뀐 fixture를 읽는 크레이트: hbs_cli, hbs_wire
  - 풀리지 않은 읽는 쪽: hbs_bench
- 커밋 592304bc와 같은 트리에서 돌린 둘째 실행이다. 로그는 `D:\hbstudio-wt\g2\target\gate-fxcli5-2.log`다.
- 첫 실행(`gate-fxcli5-1.log`)은 clippy 단계의 컴파일 원천 검사에서 실패했다: `hbs_cli compiles crates/hbs_runs/src/words.rs`. 위 설계 결정대로 고쳤다.
- 변이 확인은 둘째 gate 전에 넣고 되돌렸다.
- `git merge-tree`로 main `5e985cfc`와 합쳐 보면 충돌이 없다.

## 계약과 다른 점, 남은 것

1. **`path_kind`가 `InputRef`가 아니라 `Header`에 있다.** 판정 문구와 다르다. 바이트(입력 객체의 멤버)는 판정대로다.
2. **`Listed::NotLoaded.reason`의 두 언어는 하지 않았다.** 요청 2.
3. **벤치 호스트의, 시험이 닿지 않는 오류 길이 바뀌었다.** 두 구현이 다르던 곳을 시뮬레이션 쪽으로 맞췄다. 벤치의 대화록·기록 시험은 그대로 통과한다. `hbs_cli.md` 「코드 명령 호스트 하나」에 적었다.
   - 열린 연결에 호출을 쓰다 실패하면 그 연결을 닫는다. 앞에는 깨진 연결이 남았다.
   - 같은 팩의 새 실행 선언이 대신한 옛 연결은 곧바로 버리지 않는다. 회차 끝에 `reap`까지 기다린다.
   - 끝 거부한 프로세스를 회차에 여럿 둔다. 앞에는 둘째가 첫째를 버렸다.
   - 기다리는 호출이 없는 콜백은 `parent_closed`로 거절한다. 앞에는 내부 오류로 실행을 멈췄다. 교환이 그런 콜백을 받지 않아 실제로는 닿지 않는다.
   - stderr 조각에 줄이 여럿이면 줄마다 `<팩>: `을 붙인다.
4. **팩 시험(`hbs pack test`)의 출력 대조 시계가 `engine`에서 `virtual`로 바뀌었다.** 대조의 성패만 쓰므로 결과는 같다.
5. **문서 2차.** `docs/interfaces/hbs_workspace.md` 1649행의 「정리하지 않은 것」이 낡았다. 범위 밖이다.
6. **소유자 확인 필요.** 없음.

## 의존성과 lock 변경

- 없음.
- 보호 경로는 허용된 `tools/policy/wire-fields.txt`에만 손댔다(`path_kind`).
- 새 fixture는 모두 손으로 썼다.
  - `fixtures/s7/paths/paths.run.jsonl`: 판 3. 다이제스트는 `s1/runs/nothing.run.jsonl`의 것이고, 경로는 문서용 `C:\EXAMPLE\…`이다.
  - `fixtures/s7/paths/path-kind.cases`
- 바꾼 기존 fixture: `fixtures/s8/procedure_layers/layers.run.jsonl`, `fixtures/README.md`.

## 리드에게 요청

1. **`path_kind`의 자리.**
   - 판정대로 `InputRef` 필드로 하려면 `crates/hbs_runs/tests/**`가 범위에 든 꾸러미가 필요하다.
   - 지금 꼴(`Header::path_kinds`, `path_kind(index)`)로 둘지 판단을 바란다.
   - FX-UI3는 지금 꼴로 읽을 수 있다.
2. **`Listed::NotLoaded.reason`의 두 언어.**
   - 범위 밖인 두 파일이 깨진다.
     - `hbs_plan/src/assemble.rs`(143행, `reason.english`와 `words`)
     - `hbs_plan/src/head.rs`(662행, `listed_words`와 `reason.as_str()`)
   - 함께 고칠 것:
     - `input.rs`의 `reason: LocalizedText`
     - `assemble.rs`의 `words` 제거
     - `head.rs`에서 `reason.text(lang)` 사용
     - `bind.rs`·`build.rs`의 `listed_words`와 `build_run_worded` 제거
     - `hbs_workspace/src/form.rs`, `hbs_knowledge_mcp/src/calculate.rs`
3. **`hbs_files/src/lib.rs`의 `ProcedureFiles` 다시 내보내기.** 이름을 없애려면 `lib.rs`가 범위에 든 꾸러미가 필요하다.
4. **낱말 없는 철자의 표시.** 화면은 `이 버전이 모르는 값 <철자>`를 보이고, 명령줄은 철자만 보인다. 둘을 같게 할지 판단을 바란다.

REPORT FX-CLI5 592304bceb2f390f550ff9e022e8b7fb863ea77f gate=PASS

# FX-GEN2 보고
- rev: 16 | package: FX-GEN2 | status: done
- branch: pkg/FX-GEN2 | commit: 41d7459ddd29fae42448075c59376d4cb331cb0c | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적과 판단마다 한 일을 적는다.
- 시험은 모두 핵심 gate의 선택에서 돈다.
- "변이"는 고치기 전 코드에서 그 시험이 잡는 실패다.

### 고친 것

**FX-GEN 요청 1, 판단 1 (D-20의 선택 몫): 고침**
- 선택이 적재 요청을 거쳐 계획까지 온다(`loader::Request::selection`). 계획 쪽 함수는 `hbs_plan::build_run_selected`, `build_selected`, `build_assembled(…, 선택)`이다.
- 선택이 뺀 테스트는 적용되지 않는다. 그 테스트의 줄이 부르는 역할은 실행이 묶은 것으로 세지 않는다(`Binder::applied`, 그룹 확장에도 이어진다). 그래서 그런 테스트만 쓰는 미선언 역할은 `role-undeclared`가 아니다.
- 그 테스트는 계획에 그대로 있고 번호가 같다. `skip`은 없다(고른 것이 아니라서 건너뜀으로도 보이지 않는다).
- `hbs check`와 `hbs plan`도 `--test`·`--tag`를 받는다. 수용 기준 2의 "check 0"에 필요하다.
  - 고르는 규칙은 `selected_tests`의 것 하나다(`preflight::chooses`).
  - 사용법 줄과 도움말도 고쳤다.
- 시험:
  - `hbs_plan` `scenarios::binding::fx_gen2::a_role_only_tests_the_selection_leaves_out_use_is_no_error`. 변이: `--test Common`에도 `aux`에 `role-undeclared`가 선다.
  - `hbs_cli` `fx_gen::fx_gen2::a_role_only_a_test_left_out_uses_stops_nothing`(실제 `hbs.exe`, orion). 변이: check 1, run 2. 선택이 없으면 check·plan 1, run 2 그대로다.
  - `hbs_cli` `args::every_row_after_check_and_plan_has_its_answer`.

**FX-GEN 요청 2, 판단 2 (D-22의 기록 몫): 고침**
- 기록 머리의 `procedure` 입력이 이제 모든 절차 파일이다. 실행 프로필 사슬에서 `procedures`를 쓴 층마다의 절차 파일과 그 import 닫힘을, 가까운 층부터, 다이제스트와 함께 싣는다.
- 실행 입력 다이제스트에도 같은 차례의 `procedure` 줄로 든다.
- 적재기의 `unlisted_procedures` 멈춤을 지웠다.
- 기록 판을 3으로 올렸다(`RECORD_VERSION = 3`, `RECORD_VERSIONS_READ = [1, 2, 3]`).
  - 까닭: `procedure` 입력의 뜻이 "가장 가까운 층의 하나"에서 "쓰인 것 모두"로 바뀌었다.
  - 판 1·2 머리에 `procedure`가 둘 이상이면 `Misplaced { n: 0 }`이다.
- 시험:
  - `hbs_record` `fold::the_record_version_is_3_and_versions_1_and_2_are_still_read`
  - `hbs_record` `fold::only_a_header_of_version_3_names_more_than_one_procedure_file`
  - `hbs_record` `fold::a_header_of_another_record_version_is_refused`(판 4)
  - 판 1·2를 접는 기존 시험이 모두 통과한다: 판 1 기준 기록의 시험 전부, `stop`, `ends`.
  - `hbs_files` `registry_digests::every_procedure_file_is_a_procedure_line_in_its_order`(손 해시). 변이: 첫 파일만 셈, 차례 바뀜, 빈 목록이 줄을 씀.
  - `hbs_cli` `fx_gen::fx_gen2::procedures`(수용 기준 1). 변이: `Unavailable (the plan runs lines of procedure files the record of this version cannot name…)`, 종료 2, 기록 없음.
  - `hbs_cli` `fx_gen::fx_gen2::the_reference_record_of_version_3`(수용 기준 3).
  - `fx_gen::each_profile_has_its_own_procedures_and_roles`의 `procedures` 칸 기대를 run 2에서 0으로 바꿨다.

**FX-GEN 요청 4, 판단 4 (D-27의 `[var]`): 고침**
- `[var]`의 키 하나가 이름 붙은 항목처럼 합치는 단위다(`Part::Var`, 경로 `var.<키>`).
  - 가까운 층의 같은 키가 이기고 제자리에 남는다. 먼 층의 다른 키는 남는다.
  - `inherited`에 `var.<키>`가 든다.
- 손으로 바꾼 기대:
  - `hbs_bench::fixtures::dut_ecu_b`: 자기 `boot_banner`와 ecu_a의 `alive_id`. `inherited`에 `var.alive_id`.
  - 오류 말뭉치: `cycle.hbt`는 그대로 두었다. `cycle.diag`에서 `10:27 error binding dut-value-missing` 줄을 뺐다. `boot.messages`와 `fixtures/s7/diagnostics/boot.en.messages`에서는 `cycle.hbt:10:27` 줄을 뺐다.
  - 바꾼 이유: ecu_b가 이제 `alive_id`를 물려받아 그 진단이 사실이 아니다.
  - 같은 이유로 고친 시험: `hbs_plan`의 `fixtures::checks`, `tests/checks`, `scenarios::binding::values`, `scenarios::binding::duts`(없는 변수 `beat_id`로 바꿈).
  - `tests/checks`의 설계 6.9 대조는 설계가 아직 적는 그 한 줄을 걸러 내고 아홉 줄로 본다.
  - 그 밖에 고친 시험: `hbs_bench`의 `chains`, `example`, `dut_values`. `hbs_cli` `check::acceptance`(cycle 종료 0, 아홉 줄). `hbs_workspace/tests/derived/layers.rs`.
- 시험: `chains::a_layer_replaces_what_it_writes_and_inherits_the_rest`. 변이: 잎의 `[var]`이 부모의 `y`를 지운다.

**GEN-X-05의 명령줄 몫, 판단 5: 고침**
- `hbs check`가 진단 뒤에 경고를 쓴다. 대상은 프로젝트 폴더 아래 `*.bench.toml`의 `dut` 표 키 가운데, 프로젝트의 `*.dut.toml`(`profile_name_of`)에 없는 이름이다.
- 코드·글·규칙은 FX-GEN-W 요청 4 그대로다.
- 훑기는 앱의 규칙과 같다. 링크와 `.…`·`target`·`runs` 폴더를 빼고, 한도는 50 000 항목·깊이 64다.
- 모르면 보지 않는다. 경고는 종료 코드에 세지 않는다.
- 시험: `fx_gen::fx_gen2::a_bench_file_that_names_a_removed_profile_is_warned`. 변이: 경고가 없다.

**FX-CLI3 요청 2, 판단 6 앞부분: 고침**
- `run_bridge.rs`의 `poll_output`이 쌓인 진단을 시작의 답보다 먼저 준다.
- `control::start_refusals_carry_the_engines_words_in_both_languages`의 stderr 대조를 엄격하게 바꿨다. 이제 적재 줄과 credit 줄을 그대로 견준다.

**FX-GEN-W 요청 1, 판단 7: 고침**
- 새 함수 `hbs_plan::assemble`(`assemble.rs`, `hbs_plan.md` 4.10.1)이 A6·A8·A10의 조립을 한다. 조립하는 것은 층별 절차 파일과 닫힘의 자리, `Listed`, `ProcedureLayers`, 팩 그룹 도달 범위다.
- 읽기는 인자로 받아 순수하다. 인자는 읽은 `SourceFile`, 이름으로 목록 프로필을 주는 함수, 그룹 파일을 주는 함수다.
- `FileOrigin`으로 파일마다 어디서 왔는지 말한다.
- 명령줄 적재기가 이것을 부른다. 옛 `Files`, `after_closure`, `plan()`은 지웠다.
- 작업공간이 쓸 수 있는 꼴이다(`with_input`).
- 시험: `fx_gen2::assemble_places_the_files_of_an_input_as_the_loader_does`. 손으로 놓은 입력의 계획과 같은지 본다. 변이: 층의 import를 다시 세지 않음, 층 차례 틀림, 없는 프로필에 항목이 생김, 목록 프로필의 파일에서 팩 그룹을 찾음.

**FX-GEN-W 요청 2, 판단 8: 공개 꼴을 바꾸지 않고 고침**
- 목록 프로필을 읽지 못한 이유를 두 언어로 짓는다. 쓴 것: `Stop`의 두 언어 글, `load_text::chain_in`·`procedure_path_in`, `text::decode_in`·`not_utf8_in`.
- 그 이유를 `ListedSource::Unreadable(&LocalizedText)`로 `assemble`에 준다. 계획은 각 언어 문장에 그 언어의 이유를 쓴다.
- `Listed::NotLoaded.reason`(String)에는 영어 이유가 든다.
- 꼴을 바꾸지 않은 까닭: `Listed`에 갈래를 더하면 `hbs_workspace/src/form.rs` 164행의 빠짐없는 `match`가 깨진다. 실제로 더해 컴파일해서 확인했다. 필드 꼴을 바꾸면 `derived.rs` 720행의 리터럴도 깨진다.
- 시험: `hbs_plan` `fx_gen2::the_reason_of_an_unreadable_listed_profile_is_said_in_each_language`, `hbs_cli` `fx_gen::fx_gen2::the_reason_of_an_unreadable_listed_profile_is_in_the_console_language`. 변이: 한국어 문장 안에 영어 이유가 든다.

**FX-ENG3 요청 5, 판단 9: 고침**
- 사전 점검의 줄 검사가 적용 범위만 본다(`Lines::applied`). 범위는 고른 테스트 가운데 건너뛰지 않은 것과 그 파일의 `setup`·`teardown`이다.
- 역할 점검과 모델 점검은 그대로 모든 역할을 본다.
- `identity_refusals`도 선택을 받는다.
- 시험: `preflight::fx_eng3::a_line_of_a_test_the_selection_left_out_refuses_nothing`. 변이: 뺀 테스트의 코드 명령에 `code-host-unavailable`이 선다.

**FX-ENG3 요청 2·3·4, 판단 10: 고침**
- `DerivedReading`의 글을 바꿨다: "the extractor of this version does not read this derived reading's declaration" / "이 판의 추출기는 이 파생 읽기의 선언을 읽지 못한다".
- `hbs_cli.md` 20.5의 2에 `model-role-unknown`·`model-name-unknown` 줄을 적었다.
- `hbs_record.md` 5.2에 파생 읽기 실패의 `value`가 원문이라는 것을 적었다.

**FX-DOC1 요청 6b: 고침**
- 목록 프로필 값 진단의 글이 그 프로필 이름으로 시작한다: `DUT profile <p>: …` / ``DUT 프로필 `<p>`: …``.
- 데이터는 그대로다. `diagnostic.rs` 주석의 전제를 고쳤다.
- 시험: `fx_gen2::a_finding_about_a_listed_profiles_value_names_the_profile`.

**FX-DOC1 요청 6f: 고침**
- `hbs plan`도 고정 팩 문제를 종료 코드로 센다.
- 시험: `fx_gen::fx_gen2::plan_counts_the_problems_of_a_pinned_pack`. 변이: check 1인데 plan 0.

**FX-DOC1의 계약(낡은 절): 고침**
- `hbs_cli.md`에서 지금 동작에 맞춘 곳: 3.1~3.3, 8.1의 명령 없음 글, 8.5의 「정적 검사가 계획을 거부함」 행, 20.3의 `check`·`plan` 선택지, 「기록 내보내기」의 판.

**판단 12: 고침**
- `hbs_plan.md` 6.2.1의 낡은 문장이 `hbs_cli.md`의 「시뮬레이션 실행의 `host_only` 코드 명령」 절을 가리키게 했다.
- 이 기점에는 그 절이 없어서 가리키는 문장만 썼다.

**주도 세션의 추가(FX-BENCH 판정 2): 고침**
- `hbs_plan/src/message.rs`의 모호한 단위 글을 FX-BENCH가 고친 `hbs_catalog`의 사실에 맞췄다.
- `tests/scenarios/binding/fx_gen`의 주석과 단언도 그 사실로 고쳤다.

### 범위 밖이라 요청한 것

**FX-MRG2 요청 1의 쓰는 쪽, 판단 3(뿌리 표시)**
- `hbs_wire`의 줄 읽기·쓰기가 바뀌어야 하는데, 범위 파일에 `crates/hbs_wire/**`가 없다.
- `hbs_record::InputRef`에 필드를 더하면 다른 크레이트의 구조체 리터럴이 깨진다.
- 리드에게 요청 1.

**FX-CLI3 요청 4, 판단 6 뒷부분(사슬 거부의 두 언어 세부)**
- 고치려면 `bench/selection.rs`(FX-BENCH 자리)와 `engine_control.rs`의 `error_message_in`(FX-SIMCMD 자리)을 바꿔야 한다. 지시가 그 자리를 고치지 말라고 했다.
- 리드에게 요청 2.

## 수용 기준별 근거

**공통 4절 1.** 위 변경 요약이다.

**공통 4절 2.** 계약 문서를 판단대로 고쳤다. 모두 다루는 절 곁에 두었고 파일 끝에 붙이지 않았다.
- `hbs_cli.md`
  - 3.1~3.3, 8.1, 8.4의 `DerivedReading` 행, 8.5
  - 20.3, 20.4의 A6·A8·A10·A12, 20.5의 2
  - 새 20.5.1(20.5와 20.6 사이), 20.6의 4, 20.8의 `procedure` 행
  - 22.5의 「시작 거부의 글」, 「기록 내보내기」
- `hbs_record.md`: 2절 표면, 5.2, 6.1 표, 새 「기록 판 3」 하위 절(「내보내기 판 2」 앞)
- `hbs_plan.md`: 2절 표면, 4.10의 25·26·27, 새 4.10.1, 6.2의 줄 검사 범위, 6.2.1, `identity_refusals`
- `hbs_bench.md` 17절: `var`, `inherited`
- `hbs_files.md`: 29절 표면, 29.3, 39절

**공통 4절 3.** 사람·장비가 필요한 확인은 없다.

**공통 4절 4.** gate PASS.

**지시 1.** `fx_gen::fx_gen2::procedures`.
- nova_a와 nova_b가 모두 종료 0으로 돈다.
- 머리는 판 3이다.
- 절차 파일을 그 차례로, 파일 바이트의 다이제스트로 싣는다.
  - nova_a: `duts/nova.proc.hbt`, `duts/family.hbt`
  - nova_b: `duts/nova_b.proc.hbt`, `duts/nova.proc.hbt`, `duts/family.hbt`

**지시 2.** `fx_gen::fx_gen2::a_role_only_a_test_left_out_uses_stops_nothing`. `--test "Main only"`로 check 0, plan 0, run 0이다.

**지시 3.** 판 1·2를 접는 시험이 남았다. 새 판의 손 기준 기록은 `fixtures/s8/procedure_layers/layers.run.jsonl`이다(`the_reference_record_of_version_3`).
- 다이제스트는 제품 코드 밖에서 sha256sum으로 해시했다.
- 엔진 줄은 계약대로 손으로 썼고, 실제 실행과 대조했다.

## 설계 결정과 이유

**선택을 받는 자리.** 선택은 새 함수로 받는다. `PlanInput`에 필드를 더하면 다른 크레이트의 구조체 리터럴이 깨지기 때문이다.
- 뺀 테스트도 자기 진단을 위해 묶는다. 번호가 사전 점검의 `selected`와 같다.
- 뺀 테스트가 부르는 역할만 "실행이 묶은 것"으로 세지 않는다.

**기록 판 3.** 새 줄은 없다. 그래도 `procedure`의 뜻이 바뀌었으므로 판을 올렸다. 판 1·2 머리에 둘 이상이면 `Misplaced`로 그 판의 뜻을 지킨다.

**`RunInputFiles`와 `RunInputs`는 넓히기만 했다.** 둘 다 이 꾸러미가 고칠 수 없는 곳에서 짓기 때문이다.
- `hbs_workspace/src/run_inputs.rs`가 `RunInputFiles { procedure: Option<&InputFile> }`를 짓는다. 이 크레이트는 gate의 crate 항목이다.
- `bench/manual.rs`(FX-BENCH 자리)가 `RunInputs { procedure: None }`를 짓는다.
- 그래서 이렇게 했다:
  - `RunInputFiles<'a, P = Option<&'a InputFile>>`의 `procedure: P`, 단 `P: ProcedureFiles`. 명령줄은 `&[InputFile]`(모든 절차 파일)을 준다. `Option`은 그 앞의 하나다.
  - `RunInputs::procedure: Option<&[Digest]>`.

**목록 프로필의 이유 두 언어.** A8의 규칙("실행 프로필의 같은 실패가 쓰는 메시지의 첫 줄") 그대로 두 언어로 짓는다.
- 콘솔 함수는 `_in` 함수를 부르게 해서 글을 한 곳에 둔다.
- `chain_in`의 `Input` 갈래가 콘솔 언어를 쓰던 것도 고쳤다.

**GEN-X-05의 훑기.** 명령줄에는 앱의 훑기가 없으므로 같은 규칙으로 프로젝트 폴더를 훑는다.

**새 손 기준 기록의 설치.** 고정 제품 자리(std 0.3.0, `product_unverified`)를 쓴다. 같은 물결의 FX-BENCH가 제품 std를 올리기 때문이다.

**새 사람용 글(영어 / 한국어).** 새 상태 낱말은 없다.
- 파생 읽기: `the extractor of this version does not read this derived reading's declaration` / `이 판의 추출기는 이 파생 읽기의 선언을 읽지 못한다`
- 목록 프로필 값: `DUT profile {p}: {종류의 글}` / ``DUT 프로필 `{p}`: {종류의 글}``
- 벤치 파일 경고: `DUT profile {name}: missing (there is no profile of this name in the project).` / ``DUT 프로필 `{name}`이 없다(프로젝트에 이 이름의 프로필이 없다).``
- 모호한 단위: `Unit {s} is ambiguous: it is declared more than once (packs {packs}), so no declaration of it was taken.` / ``단위 `{s}`는 모호하다: 팩 {packs}에서 두 번 이상 선언되어 어느 선언도 받지 않았다.``
- 사용법 줄 `check`(plan도 같은 꼴):
  - `Usage: hbs check <test.hbt>... --dut <file.dut.toml> [--test <id or title>]... [--tag <tag>]...`
  - `사용법: hbs check <test.hbt>... --dut <file.dut.toml> [--test <id 또는 제목>]... [--tag <태그>]...`

## gate 출력

```
[gate] Selection: owners of changed files [hbs_bench, hbs_cli, hbs_files, hbs_plan, hbs_record, hbs_workspace]; crate entries [hbs_cli, hbs_simhost, hbs_engine_client, hbs_workspace]; readers of changed files [hbs_cli (fixtures/s2/errors/boot.messages, fixtures/s2/errors/cycle.diag, fixtures/s7/diagnostics/boot.en.messages, fixtures/s7/stop/record-version.cases, fixtures/s8/procedure_layers/layers.run.jsonl), hbs_plan (fixtures/s2/errors/boot.messages, fixtures/s2/errors/cycle.diag)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 19 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2134 file(s) from 44 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 626 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋 41d7459d와 같은 작업 트리에서 돌렸다. 작업 트리는 깨끗하다.
- 전체 로그는 `D:\hbstudio-wt\n1\target\gate1.log`다.

## 계약과 다른 점, 남은 것

**하지 않은 것.** 판단 3과 판단 6의 사슬 세부다(요청 1, 2).

**`Listed::NotLoaded.reason`은 영어 한 글이다.** 두 언어는 `assemble` 길에만 있다. 손으로 `PlanInput`을 짓는 작업공간과 `hbs_knowledge_mcp`는 지금처럼 글 하나다.

**작업공간의 저장한 실행 입력.** 여전히 가장 가까운 층의 절차 파일 하나만 다이제스트에 넣는다.
- 그래서 먼 층이나 import한 절차 파일이 있는 프로필로 앱에서 엔진 모드 실행을 하면, 명령줄 다이제스트와 달라 `digest_mismatch`로 거부될 것이다.
- 전에는 같은 실행이 `Unavailable`로 멈췄다.
- FX-GEN-W2가 닫는다(요청 3). 앱 실행 시험은 하지 않았다.

**같은 물결의 병합 주의.**
- FX-END(`hbs_record`): 판 2 전용 줄은 `record < 2`로만 막으므로 판 3에서도 선다. FX-END가 `RECORD_VERSION == 2`를 박은 시험을 더했으면 병합 때 3으로 바꿔야 한다.
- FX-SIMCMD: 이 꾸러미가 그 꾸러미의 범위 파일에서 고친 곳은 아래뿐이다.
  - `run.rs`: 적재 요청의 `selection` 한 줄
  - `main.rs`: `check`·`plan` 사용법 줄
  - `command.rs`: `check`·`plan`의 인자와 `selection` 필드
  - `tests/control/mod.rs`: stderr 대조
  - `tests/fx_gen/mod.rs`: `procedures` 칸과 `mod fx_gen2;`
- FX-BENCH: 새 손 기준은 고정 제품 자리를 써서 std 판 올림의 영향이 없다.

**소유자 확인 필요.** 없음.

## 의존성과 lock 변경

없음. 보호 경로도 고치지 않았다.

**새 fixture.** `fixtures/s8/procedure_layers/`(손으로 씀)이다. `fixtures/README.md`에 그 절을 더했다.

**바꾼 기존 fixture.**
- D-27: `fixtures/s2/errors/cycle.diag`, `fixtures/s2/errors/boot.messages`, `fixtures/s7/diagnostics/boot.en.messages`
- 판 3: `fixtures/s7/stop/record-version.cases`
- `fixtures/s8/multi_profile/tests/procedures.hbt`: 낡은 주석 두 줄. 줄 수는 그대로다.
- `fixtures/README.md`

## 리드에게 요청

1. **판단 3, 뿌리 표시.** 머리 입력마다 뿌리에서 쓴 경로인지 싣는 일이다. 다음을 함께 바꾸는 꾸러미가 필요하다:
   - `hbs_wire`: `line_read.rs`와 `line_write.rs`의 `header`
   - `wire-fields.txt`·`wire-keys.txt`
   - `InputRef`를 짓는 곳: `hbs_cli`, `hbs_engine` 시험, `hbs_runs` 시험, `hbs_record` fixtures

   기록 판 3에 선택 멤버로 더할지, 판 4로 할지 정해 주기 바란다.
2. **판단 6, `CliError::ExpectedChain.detail`의 두 언어.** `LocalizedText`로 바꾸려면 다음을 함께 고쳐야 한다:
   - `bench/selection.rs`의 `pin`(FX-BENCH 자리)
   - `engine_control.rs`의 `error_message_in`(FX-SIMCMD 자리)
   - `run.rs`의 `verify_expected`, `text.rs`의 `bench_error_in`

   그 물결 뒤의 작은 꾸러미로 하기 바란다.
3. **FX-GEN-W2.** 작업공간이 `assemble`과 `build_assembled`로 옮기고, 저장한 실행 입력이 모든 절차 파일을 싣게 한다. 그 뒤 정리할 수 있는 것:
   - `RunInputFiles`의 `Option` 꼴
   - `Listed::NotLoaded`의 한 글 꼴. `hbs_knowledge_mcp`의 `profile_outside_snapshot`이 남는다.
4. **문서 꾸러미.** 다음을 D-27대로 고친다:
   - 설계 6.9 오류 목록의 `cycle.hbt:10:27 … dut-value-missing` 줄과 `ecu_b` 예시
   - 설계 14장 207행

   설명서에는 `[var]` 상속과 `hbs check --test`를 더한다.

REPORT FX-GEN2 41d7459ddd29fae42448075c59376d4cb331cb0c gate=PASS

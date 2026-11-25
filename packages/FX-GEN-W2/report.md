# FX-GEN-W2 보고
- rev: 16 | package: FX-GEN-W2 | status: done
- branch: pkg/FX-GEN-W2 | commit: fdc7694fa25cccf12247d48eaabb210e9e765eaa | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일입니다. 시험은 모두 핵심 gate가 고른 크레이트에서 돕니다.
- 소유 크레이트: `hbs_files`, `hbs_plan`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_source`, `hbs_workspace`, `hbstudio`
- crate 항목: `hbstudio`, `hbs_cli`

"변이"는 고치기 전 코드에서 그 시험이 잡는 실패입니다. "실행해 확인함"은 커밋한 뒤 그 변이를 코드에 넣어 시험을 돌리고 실패를 본 다음 `git checkout`으로 되돌린 것입니다. 작업 트리는 커밋 그대로입니다.

**FX-GEN-W 요청 1, FX-GEN2 요청 3 (판단 1·2: 한 함수와 저장한 실행 입력): 고침**
- 작업공간의 읽기는 `derived::read_bench` 하나입니다.
  - 문맥 프로필과 층마다의 절차 파일, 그 import 닫힘을 읽습니다.
  - `duts` 줄이 이름 지은 프로필마다 `Loaded`, `Unreadable`(두 언어 이유), `Missing` 가운데 하나를 둡니다.
- 놓기는 `derived::assembled` 하나이고, 이것이 `hbs_plan::assemble`을 부릅니다. 계획은 `build_assembled`(선택 없음)입니다.
- 이 둘을 쓰는 곳: 레지스트리 층(프로필 없이), 벤치 층, 완성, 구조 편집의 넣기 검사, 저장한 실행 입력, 검토의 결합(`review_plan`).
- 따로 적던 조립은 지웠습니다: `with_pack_groups`, `GroupInputs`, 파일을 놓던 `place`, `bench_plan`, `profile_input`, 손으로 지은 `build_with` 입력.
- 저장한 실행 입력:
  - `procedure`는 `Assembly::origins`의 `Run` 자리 차례 그대로 실행 프로필의 모든 절차 파일입니다(층마다 가까운 층부터, 각각 뒤에 import 닫힘). `RunInputFiles::procedure`에 `&[InputFile]`로 줍니다.
  - 목록 프로필은 `Assembly::listed` 차례로, 사슬 다음에 같은 꼴의 절차 파일입니다.
- 시험: `hbs_workspace` `derived::fx_gen_w2::the_saved_run_inputs_name_every_procedure_file_as_the_command_line_does`.
  - 변이(실행해 확인함): 가장 가까운 층의 절차 파일 하나만 실으면 nova_b에서 `nova.proc.hbt`, `family.hbt`가 빠져 실패합니다.
- 넣기 검사의 시험: `derived::fx_gen_w2::an_inserted_call_of_a_pack_group_the_document_did_not_reach_is_taken`.
  - 변이(실행해 확인함): 분석한 입력 그대로(`with_plan_input` + `build_with`) 검사하면 `refused: Unresolved · lab.charge`로 실패합니다.
  - 문서가 아직 부르지 않던 팩 그룹의 명령 파일이 입력에 없었던 것입니다. 이번에 드러난 잠재 결함입니다.
- 기존 시험 `derived::multi_profile::the_run_inputs_name_the_listed_profiles_as_the_command_line_does`의 기대에 실행 프로필(nova_a)의 `family.hbt`를 더했습니다. 명령줄 A12와 같습니다.

**FX-GEN-W 요청 2 (목록 프로필 이유의 두 언어): 고침**
- `analysis::listed_reason`이 `LocalizedText`를 짓고 `ListedSource::Unreadable`로 넘깁니다.
- 시험: `derived::fx_gen_w2::an_unreadable_listed_profile_is_said_in_each_language`.
- 변이(실행해 확인함): 영어 이유 하나만 주면 한국어 문장에 `profile inheritance cycle`이 들어가 실패합니다.

**FX-GEN-W 요청 3 (판단 3: 완성과 폼의 먼 층): 고침**
- `hbs_plan::CompletionInput`에 `layers: ProcedureLayers`를 더했습니다.
  - `dut.` 후보는 층마다(가까운 층부터) 절차 파일의 그룹과 그 `import`가 들여온 그룹이고, 이름마다 한 번입니다. 결합의 이름 공간과 같은 규칙입니다.
- `hbs_plan::form`이 `ProcedureLayers`를 받습니다: `form(input, layers, file, line)`, 안에서 `Binder::with_layers`를 씁니다.
- 작업공간 쪽:
  - 완성은 `Assembly::with_input`의 입력과 `layers`로 묻습니다.
  - 폼 답은 쥔 입력의 `layers`를 줍니다.
  - 구조 편집의 `call dut.<이름>` 목록도 먼 층과 import의 그룹을 이름마다 한 번 보입니다.
- 시험:
  - `hbs_plan` `scenarios::binding::fx_gen_w2::the_dut_candidates_are_those_of_every_layer_nearest_first`: 먼 층 없이는 `purge`가 없음도 함께 봅니다.
  - `hbs_plan` `the_form_of_a_call_of_a_farther_layers_group_is_that_group`: 먼 층 없이는 `Unresolved`입니다.
  - `hbs_workspace` `derived::fx_gen_w2::a_farther_layers_group_is_a_dut_candidate_and_its_call_has_its_form`.
- 변이(실행해 확인함): 완성에 먼 층을 주지 않으면 후보가 `["dut.boot"]`뿐이라 실패합니다.

**FX-GEN-W 요청 5 (판단 4: 사슬 풀이의 진단): 고침**
- 프로필 문서(`*.dut.toml`)의 레지스트리 층이 복호기 지적 뒤에 그 문서를 잎으로 하는 사슬의 `resolve_profile` 지적을 답니다.
  - 잎은 편집기의 글입니다. 먼 층은 `extends`를 따라 옆 파일의 저장된 바이트를 읽습니다.
  - 읽은 먼 층 파일은 그 문서의 `inputs`입니다.
- 시험: `derived::fx_gen_w2::the_profile_document_shows_the_chains_hint_on_the_line_hbs_check_writes`.
  - nova_c의 4행, 범위 `["can_bus"]`, 두 언어 모두에 `nova_family (nova_base)`가 있음을 봅니다. nova_a에는 없음도 봅니다.
- 변이(실행해 확인함): 사슬 풀이를 하지 않으면 힌트가 없어 실패합니다.

**FX-DOC1 6a (판단 5: 인자 폼의 음수, D-25): 고침**
- `hbs_view_command`의 `editing::out_of_range`가 한계의 `min`이 0보다 작을 때만 음수를 받습니다. 계획의 `takes_negative`와 같은 규칙입니다.
- 시험: `hbs_view_command` `form::editing::a_value_below_zero_is_taken_only_when_the_limits_minimum_is_below_zero`.
  - `min` -2 V: `-1 V`를 받아 미리보기가 섭니다.
  - `min` 6 V와 `min` 없음: 거절합니다.
- 변이(실행해 확인함): `min`과 상관없이 거절하면 미리보기가 `None`이라 실패합니다.

**FX-DOC1 6b의 뷰 몫 (`DiagnosticData::Profile`): 고침**
- 문제 패널: `ProblemRecord::profile` 필드를 더했고, 행 이름표 끝에 ` · DUT 프로필 {이름}`을 붙입니다.
  - 시험: `hbs_view_problems` `problems::fx_gen_w2::a_finding_of_a_listed_profile_names_it_on_its_row`.
  - boot.hbt에 `call dut.nothing`을 넣으면 같은 줄에 두 `unresolved`가 섭니다. 실행 프로필의 것(데이터 없음)과 목록 `ecu_b`의 것(`Profile { ecu_b }`)입니다. 둘째 행만 이름을 답니다.
- 원문 뷰: `finding_mark_in`이 메시지 뒤에 `DUT 프로필 {이름}` 줄을 답니다.
  - 시험: `hbs_view_source` `part2::fx_gen_w2::a_finding_found_against_a_profile_names_it_on_its_mark`. 두 언어를 보고, 데이터 없는 발견은 메시지 그대로임을 봅니다.
- 변이: 고치기 전 코드는 그 글을 내지 않으므로 두 시험의 단언이 실패합니다. 실행해 보지는 않았습니다.

**FX-DOC1 6d (판단 6: `개발 중` 코드 명령): 고침**
- 구조 편집이 팩 상태가 `Enabled`, `Development`, `Product`인 코드 명령을 켭니다. `packs::command::selected`가 받는 상태와 같습니다.
- 팩의 상태 낱말은 메모(`개발 중 · demo`)로 보입니다.
- 시험: `derived::fx_gen_w2::a_code_command_of_a_pack_in_development_can_be_chosen_with_its_state`. 기계 신뢰 기록에 개발 허용을 두어 `demo`가 실제로 `Development` 상태입니다.
- 변이(실행해 확인함): 이유가 있으면 끄게 하면 `disabled = 개발 중 · demo`라 실패합니다.

**판단 7 (정리): 하지 않음, 요청**
- 둘 다 범위 밖 크레이트가 깨집니다.
  - `RunInputFiles`의 `Option` 꼴: `hbs_cli/tests/run_digests/mod.rs`(378, 418행 부근)가 `RunInputFiles { procedure: None, .. }`를 짓습니다.
  - `Listed::NotLoaded`의 한 글 꼴: `hbs_knowledge_mcp/src/calculate.rs`(54행)가 `Listed::NotLoaded { name, reason: String }`을 짓습니다.
- 그래서 꼴은 그대로 두고, 남은 까닭만 적었습니다: `hbs_files`의 `Option` 구현 주석, `hbs_files.md` 39절, `hbs_plan.md` 4.10의 27.

**FX-BRK 요청 2 (판단 8: 팔레트 가용성): 기점에 없어 요청**
- 기점 81fe5542에는 `BreakpointList`도 중단점 명령 넷(`commands_brk.rs`)도 없습니다. 둘은 `pkg/FX-BRK`(37029d48)에 있고 main에 병합되지 않았습니다.
- 그래서 `tests/fx_gen_w2/`와 `mod fx_gen_w2;` 줄도 만들지 않았습니다. `hbstudio`에 더할 새 시험이 없습니다.

**FX-BRK 요청 3 (판단 9: `stage6`의 경쟁): 고침**
- `review_scenario`에 `show`를 두고 F4를 누르기 전 두 번 부릅니다. `show`는 그 문서의 탭을 `Shell::activate_tab`으로 활성화하고 뷰에 포커스를 줍니다.
- 경쟁의 나쁜 차례를 결정적으로 만들려고, 두 문서를 연 직후 DUT 프로필의 탭을 먼저 활성화합니다. 경쟁이 남길 수 있는 차례 그대로이고, 그 뒤의 흐름과 단언은 바꾸지 않았습니다.
- 시험:
  - `stage6::a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation`
  - `stage6::codex_confirmation_matches_the_actual_child_arguments_and_environment`
- 변이(실행해 확인함): F4 앞에서 뷰 포커스만 주던 그 앞 코드로 되돌리면 두 시험 모두 `mod.rs:360`의 `run_settings().unwrap()`에서 실패합니다. F4가 셸에 닿지 않는 것으로, FX-BRK가 본 실패와 같습니다.

**FX-DOC1 계약(27.32의 낡은 문장): 고침**
- `hbs_workspace.md` 27.32의 1에서 「2단계에는 고르는 화면이 없으므로 앱에서는 늘 이것이다」를 지금 사실로 바꿨습니다: 화면에서 고르고, 프로젝트마다 되살리며, 고르지 않았으면 이것입니다.

## 수용 기준별 근거

1. **저장한 실행 입력의 다이제스트.** 시험은 `derived::fx_gen_w2::the_saved_run_inputs_name_every_procedure_file_as_the_command_line_does`입니다. `fixtures/s8/multi_profile/`의 `tests/procedures.hbt`를 nova_b와 nova_a로 봅니다.
   - 절차 파일은 `hbs_cli`의 `fx_gen::fx_gen2::procedures`가 기록 머리에 적는 것과 같은 차례입니다.
     - nova_b: `nova_b.proc.hbt`, `nova.proc.hbt`, `family.hbt`
     - nova_a: `nova.proc.hbt`, `family.hbt`
   - 다이제스트는 손으로 적은 `RunInputs`의 `run_inputs_digest`와 같습니다. `hbs_files.md` 29.3의 줄을 A12 차례로 적었습니다: test, 사슬(잎 먼저), sim, 절차 파일들, 목록 프로필의 사슬과 절차 파일, 레지스트리 내용. 파일 다이제스트는 파일 바이트의 SHA-256입니다.
   - `RunInputs::files`의 경로 목록도 손으로 적은 차례와 같습니다.
2. **먼 층 그룹의 `dut.` 후보.**
   - `derived::fx_gen_w2::a_farther_layers_group_is_a_dut_candidate_and_its_call_has_its_form`: nova_b에서 `dut.boot`, `dut.purge`, `dut.settle`.
   - `hbs_plan`의 `the_dut_candidates_are_those_of_every_layer_nearest_first`.
3. **`features-dropped`가 프로필 문서의 그 줄에.** `derived::fx_gen_w2::the_profile_document_shows_the_chains_hint_on_the_line_hbs_check_writes`: 4행, `features` 값의 범위, 힌트, 레지스트리 층.
4. **음수.** `form::editing::a_value_below_zero_is_taken_only_when_the_limits_minimum_is_below_zero`: `min < 0`이면 받고, `min ≥ 0`과 `min` 없음은 거절합니다.
5. **새 화면 라벨(영어 / 한국어).** 새 상태 낱말은 없습니다.
   - 문제 패널 행 끝: ` · DUT profile {name}` / ` · DUT 프로필 {name}`
   - 원문 뷰 표시의 메시지 뒤 줄: `DUT profile {name}` / `DUT 프로필 {name}`
   - 넣기 검사에서 분석이 읽지 않은 `duts` 이름의 이유: `the analysis did not read this profile for this check` / `분석이 이 검사를 위해 이 프로필을 읽지 않았다`. 경고라 화면에는 서지 않습니다.
   - 넣기 검사의 팩 그룹 거절은 있던 글을 다시 썼습니다: `Multiple files declare the same pack group` / `둘 이상의 파일이 같은 팩 그룹을 선언함`

**공통 4절**
- 1: 위 변경 요약대로 고치거나 요청했습니다.
- 2: 판단이 걸린 계약 문서를 고쳤습니다. 절은 파일 끝에 붙이지 않았습니다.
  - `hbs_workspace.md`:
    - 27.32의 1: 낡은 문장, `assemble` 가리킴
    - 27.32의 2: 사슬 풀이
    - 27.33의 3
    - 새 하위 절 **27.40.2** (27.40.1 바로 뒤)
  - `hbs_plan.md`:
    - 2절 표면: `CompletionInput::layers`
    - 4.10의 27
    - 4.10.1: 작업공간도 부름
    - 8절의 새 항목: 먼 층의 `dut.` 후보
    - 18.2 표면: `form`의 `layers`
    - 18.3의 입력
  - 그 밖:
    - `hbs_files.md` 39절의 3: `Option` 꼴이 남는 까닭
    - `hbs_view_command.md` 4의 6: D-25
    - `hbs_view_problems.md` 2절: `ProblemRecord::profile`
    - `hbs_view_source.md` 9.3: `finding_mark`의 프로필 줄
- 3: 사람이나 장비가 필요한 확인은 수용 기준에 두지 않았습니다. 아래 "소유자 확인 필요"에 적었습니다.
- 4: 핵심 gate PASS.

## 설계 결정과 이유

- **읽기 하나, 놓기 하나.**
  - 작업공간에서 입력을 만드는 곳이 여섯이라 읽기와 놓기를 나눴습니다. 읽기는 `read_bench`(결과는 소유하는 `BenchRead`), 놓기는 `assembled`(`hbs_plan::assemble`만 부릅니다)입니다.
  - 명령줄이 A6·A8에서 읽고 A10에서 `assemble`하는 것과 같은 꼴입니다.
  - `assembled`는 레지스트리의 `group_problem`을 먼저 봅니다(작업공간의 지금 규칙). 팩 그룹 파일은 `RegistryReady`의 제공에서 `group_file`로 줍니다.
- **저장한 실행 입력이 `assemble`을 부르는 까닭.**
  - 다이제스트의 절차 파일을 계획 입력이 놓은 자리(`origins`)에서 꺼내므로, 계획 입력과 실행 입력의 차례가 갈릴 수 없습니다.
  - 목록 프로필의 사슬 파일은 `assemble`이 놓지 않습니다. 그래서 같은 입력 세대의 표(`reader.chain`)에서 가져옵니다.
- **폼 답과 넣기 검사.**
  - `FormSources`는 분석이 놓은 입력의 사본(폼 답용)과 함께 `BenchRead`(`Arc`), 닫힘 파일 수, `RegistryReady`를 쥡니다. 폼 답은 입력을 다시 놓지 않으므로 실패 갈래가 없습니다.
  - 넣기 검사는 편집한 문서 둘레로 `assembled`를 다시 불러 `build_assembled`로 검사합니다.
  - 편집이 `duts` 줄에 분석이 읽지 않은 이름을 더하면, 그 이름을 "없음"으로 짓지 않고 이유 있는 `Unreadable`로 줍니다. 파일을 다시 열지 않는다는 규칙과 정직성 규칙 1 때문입니다.
- **완성의 후보.** 결합의 이름 공간(자기 그룹과 직접 `import`의 그룹)과 같은 규칙으로 층마다 모으고, 이름마다 한 번(가까운 층 우선)입니다. 프로필 없는 완성과 `layers`의 기본값은 그 앞의 동작과 같습니다.
- **사슬 풀이의 잎.**
  - 레지스트리 층은 편집기의 글을 보므로 잎은 그 글입니다. 먼 층은 저장된 잎이 아니라 편집기 잎의 `extends`로 읽습니다.
  - 사슬을 풀 수 없으면 새 진단 종류를 짓지 않고 아무것도 달지 않습니다. 풀 수 없는 경우는 먼 층의 읽기나 복호 실패, 잎 이름의 재등장, 길이 한도입니다. 그 사실은 그 층의 문서와 벤치 층의 `DutProfileNotLoaded`가 이미 말합니다.
  - 한 파일짜리 프로필에도 명령줄처럼 풀이 지적이 섭니다(예: `sim-model-missing` 경고).
- **`개발 중`.** 상태 판단은 `runs_code` 하나이고, 호스트의 `selected`가 받는 상태와 같습니다.
- **문제 패널과 원문 뷰의 프로필.**
  - 문제 패널은 행 이름표 끝에, 원문 뷰는 메시지 뒤 줄로 보입니다.
  - 원문 뷰 표시의 `label`은 심각도 낱말(상태 낱말)이라 건드리지 않았습니다.
  - 목록 프로필 값 진단은 FX-GEN2부터 글에도 프로필을 말해 겹쳐 보일 수 있습니다. 그래도 데이터만 가진 진단(예: 실행 프로필의 `Profile` 데이터)이 있어 데이터를 그대로 보입니다.
- **`stage6`.** 탭 활성화는 셸의 공개 메서드 `activate_tab`과 조립의 `tab_of`로만 합니다. 경쟁의 나쁜 차례를 먼저 세워 두어, 그 시험이 탭 차례에 기대면 늘 실패하게 했습니다.
- **`hbs_plan` `build.rs`의 갈래.**
  - `form`이 `Binder::with_layers`를 쓰면서 `bind.rs`의 `Binder::new`를 부르는 곳이 없어졌습니다(clippy `dead_code`).
  - `bind.rs`는 범위 밖이라 지우지 못했습니다. 대신 `build_run_worded`가 `layers`에 항목이 없는 입력에 `Binder::new`를 부르게 했습니다. 뜻은 그 앞의 `unwrap_or_default()`와 같습니다(리드에게 요청 3).
- **공개 표면의 바뀜(공통 규칙 3절).** 더하기만은 아닙니다.
  - `hbs_plan::form`에 인자 하나(`layers`)를 더했습니다.
  - `CompletionInput`에 필드 하나(`layers`)를 더해 구조체 리터럴이 깨집니다.
  - 부르는 곳은 모두 이 범위 안(`hbs_plan`·`hbs_files` 시험, `hbs_workspace`)이고 함께 고쳤습니다. 판단 3이 요구한 표면입니다.
  - 크레이트 안에서만 바뀐 것: `FormSources::capture`, `toml_findings`(이제 `Reader`를 받고 `(발견, 읽은 파일)`을 돌려줍니다), `listed_reason`(`LocalizedText`).
  - `ProblemRecord`는 공개 구조체에 필드를 더했고, 짓는 곳은 그 크레이트 안뿐입니다.
- `git merge-tree`로 보니 `pkg/FX-BRK`, `pkg/FX-UI2e`, `pkg/FX-MRG5`, `pkg/FX-LANE`과 충돌이 없습니다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_files, hbs_plan, hbs_view_command, hbs_view_problems, hbs_view_source, hbs_workspace, hbstudio]; crate entries [hbstudio, hbs_cli]; readers of changed files [hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md), hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_view_source.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2512 file(s) from 69 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 605 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋 fdc7694f와 같은 작업 트리에서 돌렸습니다.
- gate가 고른 시험에 `hbs_wire`는 없습니다. 기점의 `hbs_wire` pin 간섭은 이 gate에 닿지 않았습니다.
- 전체 로그: `D:\hbstudio-wt\g1\target\fxgenw2-gate1.log`
- 변이 확인은 커밋한 뒤에 넣고 되돌렸습니다. 작업 트리는 깨끗합니다.

## 계약과 다른 점, 남은 것

- **팔레트 가용성(판단 8)**: 하지 않았습니다. 기점에 `BreakpointList`가 없습니다.
- **정리(판단 7)**: 하지 않았습니다. 범위 밖 크레이트가 깨집니다.
- **동작이 바뀐 것.**
  - 프로필 문서의 레지스트리 층에 사슬 풀이 지적이 섭니다.
    - `sim` 없는 한 파일짜리 프로필 문서에는 `sim-model-missing` 경고가 섭니다.
    - 검토의 `check_review_data`도 프로필 문서에서 풀이의 오류를 봅니다. 명령줄과 같고, 기존 시험은 그대로 통과합니다.
  - 레지스트리 층의 입력도 `assemble`로 놓습니다(프로필 없이). 파일과 차례는 같습니다.
  - 넣기 검사는 편집한 문서가 닿는 팩 그룹을 다시 고릅니다(위 잠재 결함).
- **풀 수 없는 사슬**은 잎 문서에 아무 지적도 달지 않습니다. 새 진단 종류가 필요해 짓지 않았습니다(리드에게 요청 4).
- **앱의 엔진 모드 실행은 끝에서 끝으로 시험하지 않았습니다.** 앱과 명령줄의 같음은 작업공간의 손으로 적은 A12 다이제스트와 명령줄의 기록 머리 시험(`fx_gen2::procedures`)이 지킵니다.
- `hbs_plan` `build.rs`의 `Binder::new` 갈래(위 설계 결정).
- 루트 `fixtures/`는 바꾸지 않았습니다.
- **소유자 확인 필요.**
  - 문제 패널 행 이름표 끝의 ` · DUT 프로필 {이름}` 길이와 잘림
  - 원문 뷰 진단 띠의 프로필 줄
  - nova_c 문서의 `features-dropped` 힌트 밑줄과 띠
  - 구조 편집의 `개발 중 · {팩}` 메모와 먼 층 `call dut.<이름>` 행

## 의존성과 lock 변경

없습니다. 보호 경로도 고치지 않았습니다.

## 리드에게 요청

1. **팔레트 가용성(FX-BRK 요청 2).** FX-BRK가 병합된 뒤의 G 꾸러미로 해 주기 바랍니다. `assembly_register.rs`의 `availability`가 `hbstudio.breakpoints.*` 넷에 `BreakpointList::reason`을 묻고, 시험은 `tests/fx_gen_w2/`나 그 꾸러미의 폴더에 둡니다.
2. **정리.**
   - `RunInputFiles`의 `Option` 꼴을 지우려면, `hbs_cli/tests/run_digests/mod.rs`의 `procedure: None` 둘을 `&[]`로 바꾸는 `hbs_cli` 범위의 꾸러미가 함께 있어야 합니다. 그 뒤 `hbs_files`의 형식 매개변수와 `impl ProcedureFiles for Option<&InputFile>`을 지웁니다.
   - `Listed::NotLoaded`를 두 언어로 바꾸려면 `hbs_knowledge_mcp/src/calculate.rs`(54행)를 함께 고쳐야 합니다.
3. **`Binder::new`.** `hbs_plan/src/bind.rs`가 범위에 든 꾸러미가 `Binder::new`와 `build.rs`의 그 갈래를 지우고 `with_layers` 하나로 두기 바랍니다.
4. **풀 수 없는 사슬의 표시.** 프로필 문서가 잎일 때 먼 층을 읽지 못하면, 그 `extends` 값에 원인을 단 지적을 둘지 정해 주기 바랍니다. 새 진단 종류가 필요합니다.

REPORT FX-GEN-W2 fdc7694fa25cccf12247d48eaabb210e9e765eaa gate=PASS

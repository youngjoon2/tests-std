# FX-CLEAN 보고
- rev: 16 | package: FX-CLEAN | status: done
- branch: pkg/FX-CLEAN | commit: 107880ee2105480140bfeaf029d90632fabbdf19 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**지적마다 한 일**(공통 규칙 5절)

| 지적 | 한 일 | 시험 | 잡는 변이(고치기 전 코드에서 실패) |
|---|---|---|---|
| FX-UI3 요청 1 (화면의 `미평가(<끝>)`) | **고침.** `hbs_runs::verdict_text_in`의 `NotEvaluated` 갈래가 앞의 실패·앞의 오류 밖의 이유를 `NotRunReason::of_cut_line`으로 그 줄을 끊은 끝으로 읽고 `not_run_text_in`의 낱말을 단다. 표는 하나다(`hbs_cli.md` 7.8). `stopped`도 같은 길로 간다(`미평가(정지)`). 결과 보기와 실행 패널의 소스는 바꾸지 않았다. 둘 다 이미 이 함수를 부른다 | `hbs_runs` `words::tests::every_end_has_its_words_for_the_lines_it_cut`(열 끝, 두 언어, 같은 끝의 `not_run_verdict_in`과 같음)<br>`hbs_view_results` `results::fx_clean::the_line_a_make_safe_cut_is_not_evaluated_for_it`, `the_line_a_stop_cut_keeps_the_stop_when_a_make_safe_comes_after`<br>`hbs_view_run` `run::fx_clean::the_make_safe_that_cut_a_line_is_said_by_its_word`, `the_stop_stays_the_reason_and_the_later_make_safe_has_its_row` | 옛 갈래(`N::Stopped`만 낱말, 나머지는 `unknown`)를 넣고 돌렸다. `every_end_has_its_words_for_the_lines_it_cut`가 `"Not evaluated (Value unknown to this version safety_requested)"`로 실패했다. 결과 보기 `the_line_a_make_safe_cut_is_not_evaluated_for_it`도 실패했다(행에 `미평가(안전 상태로) · 줄 12`가 없음). 실행 패널 시험은 이 변이에서 실패하지 않는다. 아래 「계약과 다른 점」 1 |
| FX-UI3 요청 2 (명령 id의 한 자리) | **고침.** `assembly_commands.rs`의 `mod prj`를 `pub(super) mod prj`로 열었다. `assembly_register.rs`의 상수 `CHECK_PROJECT`를 지우고 `prj::COMMAND_PROBLEMS_CHECK_PROJECT`를 부른다 | `hbstudio` `fx_ui3::clean::the_project_checks_id_is_written_once`(제품 소스에서 리터럴 `"hbstudio.problems.check_project"`는 `commands_prj.rs`에 한 번 있고, 가용성 검사가 표의 상수를 부른다). 기존 `fx_ui3::palette::the_project_check_is_off_with_its_reason_until_a_check_would_start`도 통과한다 | 기점 37b8dfd9의 `assembly_register.rs`에 그 리터럴이 하나 있다(`git show`로 셈). 그래서 holders가 `[assembly_register.rs, commands_prj.rs]`가 되어 실패한다 |
| FX-CLI5 요청 2 (`Listed::NotLoaded.reason`의 두 언어) | **고침.** `reason: LocalizedText`. 따로 쥐던 길을 지웠다: `Assembly::words`, 결합기의 `listed_words`, `build_run_worded`. 이제 `build_assembled`는 `build_run_selected`를 부르고, `head.rs`는 `reason.english`·`reason.korean`을 쓴다. 손으로 입력을 짓는 곳: 작업공간 폼(`FormProfile::Unavailable(Name, LocalizedText)`)은 벤치 층이 준 이유를 그대로 옮긴다. 지식 서버(`calculate.rs`)는 계획을 짓는 `plan_of`을 떼고 두 언어 이유를 준다. 명령줄 적재기는 이미 `assemble`로 두 언어를 주어 바꿀 것이 없었다. 호환 분기는 없다 | `hbs_plan` `scenarios::binding::fx_clean::a_hand_input_says_the_reason_of_an_unreadable_listed_profile_in_each_language`(손 입력의 두 문장, 같은 입력을 `assemble`이 지은 계획의 문장과 같음)<br>`hbs_knowledge_mcp` `calculate::tests::a_profile_outside_the_snapshot_is_said_in_each_language`<br>`hbs_workspace` `derived::fx_gen_w2::an_unreadable_listed_profile_is_said_in_each_language`(기존, 앱의 분석)<br>기존 `fx_gen2`·`duts`·`fx_gen`·`skeleton` 시험(두 언어로 고침) | `head.rs`가 두 언어에 `reason.english`를 쓰게 넣고 돌렸다. `fx_clean`, `fx_gen2::the_reason_…`, `duts::a_duts_name_…`, 지식 서버 시험, 작업공간 시험이 모두 영어 이유가 든 한국어 문장으로 실패했다. 기점에서는 손 입력이 `String` 하나라 두 언어를 줄 수 없었다. 지식 서버는 두 문장에 같은 `profile_outside_snapshot`이었다 |
| FX-CLI5 요청 3 (`ProcedureFiles` 다시 내보내기) | **고침.** 쓰는 곳이 없어 별칭과 `lib.rs`의 다시 내보내기를 지웠다. 필드는 `procedure: &'a [InputFile]`이고 문서 주석은 필드로 옮겼다 | `hbs_files` `run_inputs::the_procedure_files_have_no_name_of_their_own`, 기존 `run_inputs::input_collection_keeps_request_closure_and_chain_order_and_all_repetitions`(`&procedures[..]`, `&[]`) | 기점의 `lib.rs`와 `run_inputs.rs`에 그 이름이 있다(각 1, 2번) |

이의는 없다.

**바뀐 기존 시험**

- `hbs_plan`: `NotLoaded`를 두 언어로 짓게만 바꿨다. 기대한 문장은 그대로다.
  - `skeleton::a_listed_profile_that_was_not_loaded_keeps_its_name_and_reason`
  - `duts::a_duts_name_without_a_profile_is_unknown_and_one_not_read_unreadable`(두 언어를 각각 본다)
  - `fx_gen::a_listed_profile_that_is_not_there_is_a_warning_and_the_tests_run`
  - `fx_gen2`의 둘(엔트리가 두 언어 이유를 쥔다)
- `hbs_view_run` `tests/run/fx_ui3.rs`: 도우미 `read`, `ended`를 `pub(super)`로 열었다. 새 `fx_clean`이 쓴다.
- 지식 서버의 새 단위 시험은 `tests/unit/calculate.rs`에 있고, `src/calculate.rs`가 `#[cfg(test)] #[path]`로 읽는다.
  - 처음에는 `src` 안에 두었는데 gate의 layers 단계가 거부했다("fixture code serves tests only").
  - 그래서 옮겼다(둘째 커밋).

## 수용 기준별 근거

**공통 4절**

1. 위 표가 근거다. 지적 넷 모두 고쳤다.
2. 계약 문서를 고쳤다. 모두 다루는 절 안이나 그 하위 항목이고, 파일 끝에 붙인 것은 없다.
   - `hbs_plan.md`
     - 2절: `Listed`의 꼴, 다시 내보내기 하나의 예외
     - 4.10의 27: 하위 항목 「이유는 `NotLoaded`의 두 언어 글이다」
     - 4.10.1의 `Unreadable` 문장
   - `hbs_files.md` 39절: 서명, 3번 문단
   - `hbs_runs.md` FX-UI3 절: 「하지 않은 것」에 덧붙임, 새 항목 「FX-CLEAN · …」
   - `hbstudio.md` 49.31.2의 FX-UI3 항목
   - `hbs_knowledge_mcp.md` 「원문의 정적 계산」
   - `hbs_workspace.md` 27.40.1의 3, 27.40.2의 8
3. 사람, 장비, 스크린샷, sleep, 합성 입력이 필요한 확인은 없다. 화면 시험은 gpui 시험 문맥의 프레임과 모델 값을 읽는다.
4. 핵심 gate PASS(아래).

**지시의 수용 기준**

1. **FX-ENG5의 손 기준 둘.** `hbs_runs::fixtures::CUT_LINES_RECORD`, `STOP_THEN_MAKE_SAFE_RECORD`로 `include_str!` 했다. 시험은 이것을 `20260101T000000Z-00000001\run.jsonl`로 써서 디스크에서 연다.
   - 결과 보기, 두 언어:
     - `시뮬레이션 실행 · 미평가(안전 상태로) · 줄 12` / `Simulation run · Not evaluated (Make safe) · Line 12`
     - `… · 중단(안전 상태로) · Power on draws nominal current`
     - 끝의 행 `안전 상태로 · pass.hbt · 줄 11 · 기록 · 1 s · 가상`
     - stop-then-make-safe는 `미평가(정지) · 줄 12`, `중단(정지)`, `정지 · … 줄 11` 뒤의 `안전 상태로 · … 줄 14`
     - 어느 행에도 `이 버전이 모르는 값`이 없다.
   - 실행 패널, 두 언어:
     - `중단(안전 상태로) · Power on draws nominal current`, `안전 상태로 · pass.hbt · 줄 11`, `판정 · 중단(안전 상태로) 1`
     - stop-then-make-safe는 `중단(정지) · …`, `정지 · … 줄 11`, `안전 상태로 · … 줄 14`, `판정 · 중단(정지) 1`
     - 모르는 값은 없다.
   - 실행 패널은 판정 줄의 행이 없어 `미평가(<끝>)` 자체는 보이지 않는다. 「계약과 다른 점」 1.
2. **목록 프로필의 이유.**
   - 작업공간(앱의 분석, 벤치 층): `an_unreadable_listed_profile_is_said_in_each_language`
   - `hbs_knowledge_mcp`: `a_profile_outside_the_snapshot_is_said_in_each_language`
   - 둘 다 각 언어 문장에 그 언어의 이유가 든다.
   - 작업공간의 폼은 이유를 타입으로 두 언어로 옮긴다. 폼의 답(`hbs_plan::form`)은 `duts` 진단을 내지 않아 화면에 보이는 자리가 없다.
3. **워크스페이스 전체 check.** 커밋 107880ee의 트리에서 `.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`가 종료 0이다. 마지막 줄:
   ```
       Finished `dev` profile [unoptimized + debuginfo] target(s) in 43.98s
   ```

## 설계 결정과 이유

1. **끝의 낱말은 표 하나에서.**
   - `verdict_text_in`은 이유를 `NotRunReason::of_cut_line`(`hbs_record`, FX-ENG5)으로 끝에 옮겨 `not_run_text_in`을 부른다. 낱말 리터럴을 더하지 않았다.
   - 그래서 `hbstudio`의 `fx_ui2e::the_results_view_and_the_run_panel_keep_no_copy_of_the_verdict_words`(표의 낱말이 `hbs_runs` 소스에 한 번)가 그대로 통과한다.
   - 끝이 아닌 이유는 지금처럼 `이 버전이 모르는 값 <철자>`다. `NotEvaluatedReason`은 `#[non_exhaustive]`다.
2. **`hbs_plan`이 `LocalizedText`를 다시 내보낸다.**
   - `hbs_knowledge_mcp`는 `hbs_schema`가 dev 의존뿐이다. 그 `Cargo.toml`은 보호 경로이고 이 꾸러미의 `protected` 줄에 없다. 그래서 제품 코드가 그 타입의 이름을 부를 수 없다.
   - `Listed::NotLoaded`의 필드 타입이므로 `hbs_plan::LocalizedText`로 다시 내보냈다(공개 표면을 넓히기만 함).
   - `hbs_plan.md` 2절의 「이 크레이트는 다시 내보내지 않는다」에 이 하나를 예외로 적었다.
   - 다른 길은 리드에게 요청 1에 적었다.
3. **지식 서버의 이유 글.** `the snapshot holds only the selected profile` / `스냅샷에는 고른 프로필만 있다`.
   - 화면 라벨이 아니라 계획 진단의 이유다. 응답 JSON에는 진단의 글이 없다.
   - 시험하려고 계획을 짓는 부분을 `plan_of(&Bindings, &SourceFile)`로 뗐다. `query`의 동작은 같다(프로토콜 시험 12개 통과).
4. **명령 id 시험은 소스를 읽는다.** `fx_ui2e`의 「사본 없음」 시험과 같은 방법이다. 실행 때 `CARGO_MANIFEST_DIR/src`를 읽는다.
5. **`ProcedureFiles`의 부재도 소스를 읽어 본다.** 별칭을 지운 것은 컴파일이 보지만, 다시 생기는 것은 시험이 본다.

**새 화면 글(영어 / 한국어)**: 없음. 새 상태 낱말도 없다. 쓴 낱말은 모두 기존 표(`hbs_cli.md` 7.6·7.8, ux 3의 `미평가`)다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_files, hbs_knowledge_mcp, hbs_plan, hbs_runs, hbs_view_results, hbs_view_run, hbs_workspace, hbstudio]; crate entries [hbstudio, hbs_cli, hbs_plan, hbs_files, hbs_knowledge_mcp, hbs_workspace, hbs_runs]; readers of changed files [hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2633 file(s) from 72 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 651 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋 107880ee와 같은 트리에서 돌린 둘째 실행이다. 로그는 `D:\hbstudio-wt\g2\target\fxclean-gate2.log`다.
- 첫 실행(`D:\hbstudio-wt\g2\target\fxclean-gate1.log`, 커밋 fb3983d2)은 layers 단계에서 실패했다. 지식 서버의 단위 시험이 `src/` 안에서 fixture를 불렀다. 시험을 `tests/unit/calculate.rs`로 옮겨 고쳤다.
- 변이 확인은 gate 전에 넣고 되돌렸다(위 표).
- 병합 확인:
  - `git merge-tree --write-tree main HEAD`는 충돌이 없다. main은 기점 37b8dfd9다.
  - 다른 worktree에서 쓰는 가지와도 merge-tree가 충돌 없이 끝난다: `pkg/FX-D26`, `FX-GEN2`, `FX-MRG5`, `FX-WIZ2`, `GEN-V`, `GEN-X`.
- 작업 트리는 깨끗하다. 커밋은 둘이다.
  - fb3983d2: 본 변경
  - 107880ee: 지식 서버 시험의 자리

## 계약과 다른 점, 남은 것

1. **실행 패널에는 `미평가(<끝>)` 줄이 없다.**
   - 패널은 끝난 실행을 테스트와 끝으로만 말한다.
     - 셈 `verdict_counts_in`은 테스트의 판정이다.
     - 사실은 끊긴 테스트, 돌지 않은 테스트, 노드 오류, 정지, 끝이다.
   - 끝이 끊은 테스트는 `중단(<끝>)`이다. 그래서 판정 줄의 `미평가(<끝>)`가 나올 자리가 없다.
   - 수용 기준 1의 패널 몫으로 확인한 것: 손 기준 둘을 연 패널이 같은 표의 낱말로 끊긴 테스트와 끝을 두 언어로 보이고, 모르는 값이 없다.
   - 판정 줄 행을 패널에 더하는 것은 `hbs_view_run/src`(범위 밖)와 계약 58의 일이라 하지 않았다.
   - 패널의 셈에 `미평가(<끝>)`가 나오는 길은 돌지 않은 테스트(`not_run_verdict_in`, 기존 FX-UI2e 시험)뿐이다.
2. **문서 2차(범위 밖).**
   - `docs/interfaces/hbs_cli.md` 20.4 A8 행(1098행 근처): 「A10의 `assemble`이 그것을 `Listed::NotLoaded { name, reason: <영어 이유> }`와 두 언어의 이유로 계획에 준다」가 낡았다. 이제 `reason`이 두 언어 이유다.
   - `docs/interfaces/hbs_view_results.md`, `hbs_view_run.md`: 판정 줄의 `미평가(<끝>)`(FX-CLEAN)와 시험 `fx_clean`을 적을 자리. 판정 96의 「문서」 몫과 같다.
   - `docs/manual/README.md`의 「미평가(이 버전이 모르는 값 stopped)」 문장들(1607, 1941, 4064, 4293, 5266행 근처)은 FX-UI2e 전의 것으로 낡았다. 끝이 끊은 판정 줄은 이제 `미평가(<끝>)`다.
3. **소유자 확인 필요.** 없음. 결과 보기의 행 꼴은 기존 행(`미평가(정지) · 줄 N`)과 같다.

## 의존성과 lock 변경

- 없음. 매니페스트, `Cargo.lock`, 보호 경로를 바꾸지 않았다.
- 루트 `fixtures/`는 바꾸지 않았다. 읽기만 한다: `fixtures/s7/ends/cut-lines.run.jsonl`, `stop-then-make-safe.run.jsonl`(`hbs_runs/src/fixtures/mod.rs`의 `include_str!`).

## 리드에게 요청

1. **`hbs_plan::LocalizedText` 다시 내보내기(설계 결정 2)의 판단.** 계약의 「다시 내보내지 않는다」에 예외 하나를 만들었다. 바라지 않으면 다음 둘 가운데 하나를 고르면 된다.
   - (a) `crates/hbs_knowledge_mcp/Cargo.toml`의 `[dependencies]`에 `hbs_schema`를 더하는 꾸러미. layers.json의 `@pure_data`가 허용한다. 그러면 다시 내보내기를 지운다.
   - (b) `Listed`에 두 언어 생성 함수(`Listed::not_loaded(name, english, korean)` 같은 것)를 둔다.
2. **문서 2차.** 위 「남은 것」 2.

REPORT FX-CLEAN 107880ee2105480140bfeaf029d90632fabbdf19 gate=PASS

# S2-N4a 보고
- rev: 14 | package: S2-N4a | status: done
- branch: pkg/S2-N4a | commit: bd90bc9eb0e0e9c386ec5b4a324cb2b55ec94374 | gate: PASS

(`D:\hbstudio-wt\coord\packages\S2-N4a\report.md`에 쓰려 했으나 도구가 보고 파일 쓰기를 막았다. 지시대로 같은 내용을 여기에 넣는다. 주도 세션이 이 글을 그 파일로 옮겨 주면 된다.)

## 변경 요약

### 행 1

- 커밋: `bd90bc9eb0e0e9c386ec5b4a324cb2b55ec94374`. 부모는 범위 파일의 `base` `f216108b91d2c7d0e2390ccb575d15e46602feb7`이다. 행 1을 이 커밋 하나로 닫았다. 작업 트리는 깨끗하다.
- 바뀐 파일은 29개이고 그중 3개가 새 파일이다. 모두 범위 안의 경로다: `crates/hbs_script/src/*.rs`, `crates/hbs_script/tests/*/**`, 넘김 파일 둘, `docs/interfaces/hbs_plan.md`의 한 문장. `src/fixtures/**`와 `tests/hbs_script.rs`는 건드리지 않았다(결정 13절).

**한 일: 해석기 본문(`src/`)**

- `scan.rs`: 조각 나누기를 17.3절대로 바꿨다.
  - `=`는 제목 줄이 아닌 모든 줄에서 혼자 조각이 된다. 바로 앞이나 뒤가 `=`, `!`, `<`, `>`이면 떼지 않으므로 `==`, `!=`, `<=`, `>=`가 남는다.
  - `,`는 `for each … in` 뒤와 `in` 줄에서만 뗀다.
  - 연산자 조각 목록을 두었다(17.5절 1번).
- `value.rs`(다시 씀): 17.4~17.9절.
  - 접두어 수: `0x`, `0b`, `_`. 부호·꼬리·`i128` 초과는 `number-invalid`, 붙은 단위와 띄운 단위는 `unit-on-radix`다.
  - 십진수의 `_`, 단위 낱말의 네 조건(자리의 키워드, 인자 목록 안의 `=`), `unit-not-ascii`.
  - `"…"`의 탈출 풀기와 `escape-invalid`의 범위, `'…'`, `hex"…"`, `$` 참조, `+-`.
  - 조각의 일부만 덮는 따옴표 구간과 닫히지 않은 구간은 값이 아니다.
- `condition.rs`(다시 씀): 21절.
  - 원천 넷: 인자가 붙은 읽기, `call` 원천과 그 맨 앞 값, `$이름[.필드]`, 맨 이름.
  - 시험 다섯: 비교, 범위, `contains`, `matches`, 원천만 있는 `Occurs`. `Condition::range`도 21절대로다.
  - `parse_condition`은 `for`, `then`, `timeout`을 읽지 않는다.
- 새 `form.rs`: 18.1~18.2절.
  - 머리를 가르는 차례: 인자 줄을 키워드보다 먼저, 그다음 29개 키워드, `역할.동작`, `역할.벤더.동작`.
  - 제목 줄 셋(제목 없는 `step` 포함), 줄 꼴 전부, `then-reserved`.
- `parse.rs`(다시 씀):
  - 4.1~4.3절의 사슬과 묶는 머리는 그대로다.
  - 19.1절의 자리 표, 19.2절의 구획 순서.
  - 19.3절의 의미 규칙: 창, 머무름, 빈 블록, `step-in-step`, `window-not-attached`, `id-duplicate`.
  - 17.10절의 `depth-limit`.
  - 진단은 범위 시작 차례이고, 시작이 같으면 20절 표의 차례다.
- `kind.rs`: `ScriptKind::NotSupportedYet`을 없앴다. 종류는 20절 표의 차례로 선언되어 있고 그 차례가 같은 시작의 순서다(`order`, 단위 시험).
- `node.rs`, `lib.rs`: `NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`를 없앴다.
- `view.rs`: `tokens`를 26.1절의 실제 본문으로 바꾸고 `TokenClass::NotInThisStage`를 없앴다.
  - 타입 있는 줄: 노드가 가진 부분마다 그 부류를 주고, 그 사이의 고정 조각은 키워드나 연산자(`.`, `=`, `..`, `+-`, `,`)다.
  - 깨진 줄과 묶인 줄: 코드 토큰마다 `Broken`.
  - 줄 끝 주석과 주석 줄: `Comment`.
  - `outline`은 그대로다.
- `edit.rs`: `EditRefusal::BrokenContext`의 doc 한 줄만 고쳤다("뒤 계약의 꼴"을 뺐다). 본문은 S2-N4b의 몫이라 그대로다.

**한 일: 시험(`tests/`)**

- `reference`: `S2_DIAG_CASES` 33개와 오류 말뭉치 둘(`ERRORS_BOOT_SCRIPT_DIAG`, `ERRORS_CYCLE_SCRIPT_DIAG`)의 진단을 `.diag` 꼴로 써서 바이트로 견준다. 1단계 `DIAG_CASES`에서 옮긴 것이다(27.5절).
- `scripts_read`:
  - 다섯 파일(S1~S3, 14장의 둘)이 `script_<id>()`와 같고 진단이 없다.
  - S3의 테스트 블록을 500번 이어 붙인 1만 줄 문서(제목에 번호를 붙임)가 진단 없이 읽히고, 노드 수가 500×17이다. 시간은 재지 않는다.
- `lossless`:
  - `full_bom_crlf`(BOM과 CRLF가 붙은 S3)가 진단 없이 읽히고, 토큰의 부류와 글이 S3과 같다.
  - `args_and_in_lines`가 실제 바이트 위에 빌더로 지은 스크립트와 같다.
  - 두 파일 모두 어떤 범위에도 CR, LF, BOM이 들지 않는다.
- `properties`: 임의 UTF-8 문서와 HBT 낱말 문서에서 본다.
  - 덮음, 범위, panic 없음.
  - 줄마다 20절의 진단 수와 차례, 층과 심각도, `not-supported-yet` 없음.
  - 나무 깊이가 `MAX_DEPTH + 1` 이하.
  - 새 꼴 전부에 대한 `tokens`의 덮음.
  - 깊은 문서 생성기를 더했다.
- 새 하위 모듈 `properties/trees.rs`:
  - 6.4절의 산출 규칙 전부를 쓰는 유효 나무 생성기와, 해석기와 코드를 나누지 않는 인쇄기를 두었다.
  - 인쇄기는 글을 쓰면서 범위까지 든 기대 나무를 함께 짓는다. `parse`는 진단 없이 그 나무를 낸다.
  - 생성기가 모든 줄 꼴과 값 꼴을 실제로 쓰는지 보는 결정적 시험이 붙어 있다.
- `rules`:
  - 3~4절에서 남는 규칙과 17~20절의 규칙을 하나씩 본다: 조각, 수, 단위, 글, 참조, 허용 오차, 머리, 꼴, 자리, 순서, `then`, 깊이 상한, 같은 시작의 순서.
  - 말뭉치 사례의 나무: `child_not_allowed`, `section_order`, `forms_all`, `keywords_as_names`, `depth_limit` 등.
- `conditions_read`:
  - 21절의 꼴마다 `condition_of`로 지은 값과 견준다.
  - 줄의 낱말(`for`, `then`, `timeout`)이 남으면 `line-invalid`이고, 수·단위·탈출의 진단도 본다.
  - 8절 10번을 다섯 자리에서 본다: 창 안의 `expect`·`always`·`never`, `watch`, `wait until`.
- `s2_surface`:
  - 새 하위 모듈 `tokens.rs`: 모든 부류가 나오는 손 문서의 토큰 146개를 손으로 적은 표와 견주고, 두 말뭉치의 모든 파일에서 덮음을 보고, 깨진 줄과 제목을 본다.
  - 단계 골격 시험은 편집 함수 넷으로 좁혔다.
  - `src/*.rs`에 표지 셋(`Unsupported`, `NotSupportedYet`, `not-supported-yet`)이 없음을 본다.
- 그 밖에 적응한 모듈: `kind`(29종류), `surface`, `scripts`, `s2_diag`, `s2_scripts`, `support`(`moved_condition`을 계약 22의 꼴 전부로), `diag`. 1단계 말뭉치는 데이터로만 남으므로 `diag`는 S2-CX가 지울 때까지 자기 종류 목록 16개로 본다.

**넘김 둘(결정 9절 행 c의 2)과 근거**

- `crates/hbs_bench/tests/model_findings/mod.rs`, `when_strings_are_read_by_the_condition_grammar_with_findings_on_the_string`의 행 `main.output == on for 1 s`:
  - 바꾼 것: `("not-supported-yet", Structure)` → `("condition-invalid", Syntax)`.
  - 근거: `hbs_script.md` 21절, "parse_condition은 for, then, timeout을 읽지 않는다 … 조건 뒤에 조각이 남으면 line-invalid다". `hbs_bench`의 `decode_model::condition`은 `not-supported-yet`이 아닌 거절을 `condition-invalid`로 준다.
  - 그 시험의 doc 문장도 같은 근거로 맞췄다. 다른 행과 줄은 그대로다.
- `crates/hbs_plan/tests/cases/mod.rs`, `only_the_cases_of_later_forms_have_script_findings` → `only_the_cases_that_break_a_rule_of_the_script_have_script_findings`:
  - 바꾼 것: 스크립트 진단이 있는 사례가 `empty_window`, `later_forms_have_the_script_findings_only`, `value_types`에서 `empty_window`, `always_needs_window`, `not_supported_yet`으로 바뀐다.
  - 근거: 벤더 동작, `repeat`, `+-`, 문자열이 이제 타입 있는 줄과 값이다(17, 18절).
  - 남는 진단의 출처:
    - `empty_window`: 빈 창(`empty-window`)과, 창이 받지 않는 줄(`child-not-allowed`).
    - `always_needs_window`: 창 밖의 `always`(19.3절. 계약 22에서는 이 크레이트의 종류다).
    - `not_supported_yet`: 18번 줄이 `main.off` 다음 블록 자리의 `within`이다(`window-not-attached`, 경고).
  - 사례 목록 `cases()`는 건드리지 않았다.

**`docs/interfaces/hbs_plan.md` 13절 20(결정 12절의 2)**

- 첫 문장을 "`within` 아래에 머무름(`for D`) 없는 타입 있는 `expect`나 `always`가 하나도 없을 때"로 고쳤다.
- 이 크레이트가 아직 계획하지 않는 판정 줄만 있는 창도 든다고 적었다. 그런 줄은 `for D`가 있는 `expect`와 `always`, `never`, `let`이고, 그 줄은 `not-supported-yet`을 받는다.
- 이것이 지금의 동작이다: `hbs_plan/src/observe.rs`의 `window`는 `hold: None`인 `Expect`/`Always`만 판정 줄로 센다. 그 밖의 문장은 고치지 않았다.

**계획과 달라진 곳과 이유**

1. 1단계 말뭉치의 데이터 시험 `tests/diag`를 지우지 않았다. 27.5절이 지우는 일을 S2-CX에 주었고, `tests/hbs_script.rs`는 S2-C2의 것이다(결정 13절). `ScriptKind::NotSupportedYet`이 없어져서 이 모듈만 계약 15의 종류 16개를 손으로 적은 목록을 쓴다. `parse`와 견주는 시험은 `reference`로 옮겼다.
2. 생성 나무 속성은 proptest 전략을 겹치지 않고, proptest가 뽑은 수열로 움직이는 평범한 재귀 생성기로 썼다. 나무만큼 겹친 전략은 시험 스레드의 스택을 넘쳤다(디버그 빌드, Windows).
3. 새 시험은 지시대로 기존 폴더 안의 하위 모듈(`properties/trees.rs`, `s2_surface/tokens.rs`)로 두었다.

## 수용 기준별 근거

1. 부록 A 3.7절 1~4와 7:
   - 1번(다섯 파일이 `script_<id>()`와 같고 진단 없음): `scripts_read::every_file_of_contract_22_reads_as_its_script`.
   - 2번(`S2_DIAG_CASES`의 `.diag`와 바이트로 같음, 오류 말뭉치의 이 크레이트 층):
     - `reference::every_case_of_the_corpus_gives_its_reference_diagnostics`
     - `reference::the_error_corpus_gives_the_lines_of_the_syntax_and_structure_layers`
   - 3번(생성한 유효 나무가 진단 없이 같은 나무로 읽힘, 해석기와 코드를 나누지 않는 인쇄기):
     - `properties::trees::a_generated_valid_tree_reads_back_as_itself_without_a_finding`(256 사례)
     - 생성기가 산출 규칙 전부를 쓴다는 `properties::trees::the_generator_writes_every_line_form_and_every_value_form`
   - 4번(임의 UTF-8에서 1단계 속성이 남고 `Unsupported`·`not-supported-yet`이 없음):
     - `properties::any_text_reads_with_every_line_once_and_exact_ranges`, `a_document_of_hbt_words_reads_with_every_line_once_and_exact_ranges`, `any_text_as_a_condition_reads_or_is_refused_with_one_finding` 등.
     - `NodeKind::Unsupported`는 타입에 없으므로 노드로 나올 수 없다. `not-supported-yet`은 `check_findings`가 명시적으로 막는다.
   - 7번(1만 줄): `scripts_read::a_document_of_ten_thousand_lines_reads_without_a_finding`.
2. `tokens`, `outline`, 깊이 상한:
   - `tokens`: `s2_surface::tokens::*`(손 표, 두 말뭉치의 덮음)와 속성 시험의 `check_tokens`.
   - `outline`: `s2_surface::the_outline_of_the_scenarios_and_the_example`. 실제 해석 뒤에도 같은 나무다.
   - 깊이 상한:
     - `rules::a_line_at_the_bound_is_broken_and_one_under_it_is_read`: 깊이 15는 받고, 16은 `depth-limit`이며, 그 아래 줄과 깊이 모르는 줄이 와도 깊이는 17 이하다.
     - `rules::the_tree_of_depth_limit`
     - `properties::a_deep_document_reads_no_deeper_than_the_bound`
3. 표지 다섯이 없다:
   - 하류까지 그것 없이 컴파일된다.
   - `s2_surface::the_markers_of_the_subset_are_gone`
   - `s2_surface::the_stage_stub_stands_only_where_the_document_says`: `view.rs`에 `NotInThisStage`가 없다.
   - 하류 여섯 크레이트가 범위의 `crate` 줄로 gate에서 돌았다.
4. 핵심 gate: 아래 "gate 출력"의 마지막 줄이 `[gate] PASS (core: …)`다.

## 설계 결정과 이유

문서와 부록이 글자로 정하지 않은 곳에서 고른 읽기다. 확인을 바란다(리드에게 요청 1).

1. **`depth-limit` 줄은 사슬에 들지 않는다.** 그래야 17.10절의 "나무의 노드 깊이는 많아야 17"이 참이다. 사슬에 들면 그 아래의 깊이 모르는 줄(탭)이 깊이 17, 그 아래 묶인 줄이 18이 된다. 그래서 `depth-limit`은 깊이가 정확히 16인 줄에만 나고, 17 이상인 줄은 부모가 없어 `indent-jump`(또는 `orphan-indent`)다.
2. **`Operand::Bare`의 토큰 부류는 `Member`다.** 26.1절 표에 자리가 없다. 맨 이름은 그 문맥이 읽는 것의 읽기나 필드다(타입 파일의 `output == off`).
3. **`for D`의 값 뒤에 오는 `then`은 단위가 아니다.** 18.2절의 `then-reserved`("조건(과 for 값)이 끝난 자리")가 나려면 그래야 한다. 17.5절 3번의 목록은 "조건 안의 … then"만 적었다.
4. **단위 낱말이 될 수 없는 낱말.**
   - 시험의 값 뒤에서는 17.5절 3번 그대로다: `in contains matches for then`, 그리고 `wait until` 줄에서만 `timeout`.
   - 원천의 인자 값과 `call` 원천의 맨 앞 값 뒤에서는 21절의 "원천이 끝난다"를 따라 `timeout`도 늘 단위가 아니다.
   - 그래서 `parse_condition("x == 5 timeout")`은 `5 timeout`이라는 양이다. 문자 그대로 읽은 결과다.
5. **조각의 일부만 덮는 따옴표 구간이 있으면 어떤 조각도 값이 아니다.** 17.7절의 문장을 값 전체에 적용했다. 계약 15는 `12"V"`를 단위 `"V"`의 양으로 읽었는데, 1단계 시험이 고정한 입력은 아니다.
6. **머리는 첫 토큰으로 가른다**(18.1절 표의 "첫 토큰").
   - 그래서 `main.set=3`은 `unknown-keyword`이고 범위는 `main.set=3`이다.
   - 인자 줄만 "첫 조각, 둘째 조각"으로 본다.
   - `hbt` 줄도 조각으로 읽으므로 `hbt 01=`은 `01`의 `number-invalid`다.
7. **`for each`의 `,`는 넷째 토큰이 정확히 `in`일 때 그 뒤 토큰에서만 뗀다.** 그 밖의 `for` 줄은 어차피 꼴이 아니다.
8. **`start` 줄은 다음 조각이 `as`이면 맨 앞 값을 읽지 않는다.** 18.2절의 일반 규칙("이름과 `=`가 아니면 맨 앞 값")대로 읽으면 `start bus.log as trace`의 `as`가 값이 된다. `call` 원천이 그런 낱말을 맨 앞 값에서 빼는 것(21절)과 같은 읽기다.
9. **`parse_condition`의 `line-invalid` 범위는 6절 그대로다.** 첫 토큰의 시작부터 마지막 토큰의 끝까지이고, 토큰이 없으면 `0..0`이다. 21절은 이것을 다시 적지 않았다. 나머지 종류의 범위는 17절의 것이다.
10. **진단의 차례는 (범위 시작, 20절 표의 차례)다.** `ScriptKind`의 선언 차례가 그 표와 같다는 것을 단위 시험이 본다. 계약 15 입력에는 같은 시작이 없으므로 1단계 답은 그대로다.
11. **구조.**
    - 해석기는 1단계처럼 줄을 한 번 지나며 평평한 목록에 쌓고, 끝에서 나무를 아래부터 짓는다. 되부름이 없다.
    - `empty-window`와 `empty-block`은 나무를 짓기 전에 그 목록에서 본다.
    - `tokens`는 명시적 스택으로 노드를 줄 차례대로 걷는다. 오류 통로가 없으므로, 범위가 문서의 것이 아니면 `get`으로 건너뛴다.
12. **생성 나무 인쇄기.**
    - `=`와 `,`를 붙여 쓰기도 띄워 쓰기도 하고, 줄 끝 주석과 0칸 주석 줄과 빈 줄을 섞는다.
    - 주석 줄을 0칸으로만 쓰는 이유: 들여 쓴 주석 줄은 들여쓰기 단위를 정해서(4.1절) 유효한 나무를 깬다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N4a\scope.txt base=f216108b91d2c7d0e2390ccb575d15e46602feb7; 29 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 29 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 219 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 294 include_str!/include_bytes! call(s) in 10 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 874 files outside legacy/ (874 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 100 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_plan, hbs_script]; crate entries [hbs_catalog, hbs_bench, hbs_plan, hbs_sim, hbs_cli, hbs_record]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 784 file(s) from 31 dep-info file(s); none under legacy/, every .rs file scanned; 196 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸다. 커밋은 통과한 그대로이고, 커밋 뒤 `git status`는 비어 있다.

## 계약과 다른 점, 남은 것

- 계약 문서와 fixture는 고치지 않았다. 그래서 `hbs_script.md`에 S2-N4a 전의 상태를 적은 곳이 남아 있다. 주도 세션의 문서 패스 몫이다(요청 2).
  - 16.2절 표의 `parse`, `parse_condition`, `tokens` 행.
  - 2절의 표면 블록과 표에 있는 `Unsupported`·`UnsupportedKind`·`NotSupportedYet` 줄.
  - 3~7절의 1단계 문장, 23절의 "`Unsupported` 줄".
  - 28절의 "지금의 `parse`가 계약 22의 갈래를 낸다 … S2-N4a 전까지는"과 "지금의 `tokens` …".
  - 29절의 S2-N4a 행.
- `hbs_plan`의 사례 `later_forms_have_the_script_findings_only`는 이제 스크립트 진단이 없어서 이름이 맞지 않는다. 결정 13절에 따라 사례 목록은 건드리지 않았다(요청 3).
- `hbs_plan`과 `hbs_script`가 같은 `within`에 `empty-window`를 따로 낼 수 있다. 스크립트는 자식이 하나도 없을 때 `structure` 층으로, 계획은 묶을 판정 줄이 없을 때 `binding` 층으로 낸다. 결정 9절 행 b의 9번대로 계약 25(행 h1)가 정리할 일이다.
- 1단계 말뭉치 `fixtures/s1/script/diag/*`, `DIAG_CASES`, `tests/diag`는 S2-CX가 지운다(27.5절).
- 편집, 빠른 수정, 표준 표기는 S2-N4b의 몫이라 단계 골격 그대로다.

## 의존성과 lock 변경

없음. 매니페스트와 `Cargo.lock`을 고치지 않았다.

## 리드에게 요청

1. "설계 결정과 이유" 1~10의 읽기를 확인해 달라. 특히 다음 넷이다.
   - 1: `depth-limit` 줄은 사슬에 들지 않고, 깊이 17 이상은 `indent-jump`다.
   - 2: `Bare`의 부류는 `Member`다.
   - 4: `parse_condition`에서 비교 값 뒤의 `timeout`은 단위다.
   - 8: `start` 줄의 `as`는 맨 앞 값이 되지 않는다.

   받아들이면 `hbs_script.md`의 17.5, 17.10, 18.2, 21, 26.1절에 한 줄씩 적을 곳이다.
2. 문서 패스: "계약과 다른 점, 남은 것"에 적은 `hbs_script.md`의 문장들을 S2-N4a 뒤의 상태로 맞춰 달라.
3. `hbs_plan/tests/cases`의 사례 이름 `later_forms_have_the_script_findings_only`를 S2-C2 병합 뒤 행 h1(계약 25)이나 다른 꾸러미에서 새 답에 맞게 바꿀지 정해 달라.
4. S2-N4b의 지시에 넣어 달라.
   - `tests/s2_surface`의 `the_edit_functions_answer_the_stage_stub`과 `the_stage_stub_stands_only_where_the_document_says`가 남은 단계 골격(편집 함수 넷)을 고정하고 있다.
   - `properties/trees.rs`의 생성기와 인쇄기는 `format`의 "무작위 공백으로 찍은 유효 나무" 속성(29절의 S2-N4b 행)에 다시 쓸 수 있다.

ROW 행 1 bd90bc9eb0e0e9c386ec5b4a324cb2b55ec94374 gate=PASS
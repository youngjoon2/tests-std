# S2-N4b 보고
- rev: 14 | package: S2-N4b | status: done
- branch: pkg/S2-N4b | commit: ff0c8f78f59f5a29505fb1dc2be186618e408ca3 | gate: PASS

(도구가 `D:\hbstudio-wt\coord\packages\S2-N4b\report.md` 쓰기를 막았다. 지시대로 같은 내용을 여기에 넣는다. 주도 세션이 이 글을 그 파일로 옮기면 된다.)

## 변경 요약

### 행 1

- 커밋: `ff0c8f78f59f5a29505fb1dc2be186618e408ca3`. 부모는 범위 파일의 `base` `54acab9764bccdfebac7de1dd08c6bbbc9a46329`이다. 행 1을 이 커밋 하나로 닫았다. 작업 트리는 깨끗하다.
- 바뀐 경로는 16개이고 그중 7개가 새 파일이다. 모두 범위 안이다: `crates/hbs_script/src/*.rs`, `crates/hbs_script/tests/*/**`, `docs/interfaces/hbs_script.md`. fixture(`src/fixtures/**`, `fixtures/`)와 `tests/hbs_script.rs`는 건드리지 않았다.

**한 일: 본문(`src/`)**

- `edit.rs`(다시 씀): `block_of`와 `edit`의 본문. `EditRefusal::NotInThisStage`를 없앴다.
  - 22절의 소속: 노드 줄 바로 위에, 빈 줄 없이, 들여쓰기의 바이트가 같은 주석 줄들이 그 노드에 속한다.
  - 편집 여섯: `ReplaceToken`, `AddArgument`, `InsertChild`(네 자리), `InsertUses`, `RemoveBlock`, `MoveBlock`.
  - 패치는 줄 단위로 짓는다. 넣는 줄은 이웃의 줄바꿈을 쓰고, BOM은 첫 바이트로 남고, 줄바꿈 없는 끝은 그대로 남는다. 옮기기는 지우는 패치 하나와 넣는 패치 하나다. 블록이 제자리에 남으면 바뀌는 들여쓰기의 패치뿐이다.
  - 계획한 편집은 편집 뒤의 글을 한 번 해석해서 확인한다.
    - 놓은 줄이 뜻한 자리의 타입 있는 줄인지 본다.
    - 타입 있던 줄이 깨지거나 깨진 줄에 묶이지 않는지 본다.
    - 새 진단이 없는지 줄마다, 종류마다 본다.
    - 같은 해석에서 주석 줄의 소속을 견주어 `reparented`를 낸다.
- 새 `lines.rs`: 편집, 수정, 표준 표기가 함께 쓰는 것.
  - 줄의 모양(빈 줄, 주석 줄, 노드 줄), 들여쓰기, 주석 줄의 소속.
  - 스크립트의 노드를 줄 차례로 펼친 목록(부모, 깊이, 하위 나무의 끝, 줄 번호). 되부름 없이 걷는다.
- 새 `fix.rs`: `quick_fix`와 `FixRefusal`.
  - 24절의 종류 여섯이다. 진단이 이 스크립트의 것인지 먼저 보고 종류를 본다.
  - `FixRefusal::NotInThisStage`를 없앴다.
- 새 `standard.rs`: `format`과 `FormatRefusal`.
  - 노드마다 코드를 쓴 글의 조각(이름, 수, 단위, 글)에서 다시 쓴다.
  - 양은 인자 자리에서 붙이고 그 밖에서 띄운다.
  - 표준 철자를 이 크레이트의 값 해석기로 읽어 보고, 다른 값으로 읽히면 쓴 띄움을 지킨다.
  - `FormatRefusal::NotInThisStage`를 없앴다.
- `lib.rs`: 새 모듈과 다시 내보내기. 크레이트 문서를 지금의 상태로 고쳤다.
- `form.rs`, `condition.rs`: 값 자리의 상수를 `pub(crate)`로 열어 표준 표기와 함께 쓴다. `ARGUMENTS`, `START_ARGUMENTS`, `HOLD`, 새 `FULL`, `SOURCE_PLACE`다. 해석의 동작은 그대로다.

**한 일: 시험(`tests/`)**

- 새 `s2_surface/edits.rs`(19개):
  - 블록과 그 거절.
  - 편집마다 바이트가 맞는지, 편집 밖의 줄이 id와 내용을 지키는지(국소성), 편집 뒤 새 진단이 없는지 본다.
  - 줄 끝 주석 앞의 `AddArgument`.
  - `for each` 안팎으로 옮기는 `step`의 `reindented`와 남는 주석의 `reparented`.
  - 문법이 막는 자리, 깨진 문맥, 깨진 줄에 묶이는 자리의 거절.
  - CRLF, BOM, 줄바꿈 없는 끝.
  - BOM·CRLF 바이트 사례에서 편집 일곱이 BOM과 CRLF를 지킨다.
- 새 `s2_surface/fixes.rs`(8개):
  - `FIX_CASES`의 쌍마다 바이트로 같다.
  - 패치는 바꾸는 글자만 덮는다.
  - 단위, 따옴표 안, 주석 안, 제목 안의 규칙.
  - `NoFix`와 `NotOfThisDocument`.
- 새 `s2_surface/standard.rs`(11개):
  - `FMT_CASES`의 쌍마다 바이트로 같다. 결과에 다시 하면 패치가 없다. 자리를 뺀 나무와 진단이 같다.
  - 계약 22의 말뭉치 파일은 이미 표준이다. BOM과 CRLF가 남는다.
  - 인자 값은 붙이고 그 밖은 띄운다.
  - 철자, 제목, 빈 줄, 줄 끝 공백, 줄바꿈 없는 끝은 그대로다. 주석 줄은 다시 들여 쓴다.
  - 다른 값이 되는 양, 경고와 오류.
- `s2_surface/mod.rs`: 골격 시험 둘을 다시 썼다.
  - `the_edit_functions_answer_with_their_bodies`.
  - `the_stage_stub_is_gone_from_the_crate`: 모든 `src` 파일에 `NotInThisStage`가 없다.
  - 표지 시험이 새 파일도 본다.
- `properties/trees.rs`: 인쇄기에 배치 셋을 더했다(만든 그대로, 표준 표기, 무작위 공백과 단위). BOM과 CRLF도 고를 수 있다. 제목 키워드 뒤의 공백은 어느 배치에서나 하나다. `format`이 제목 줄을 건드리지 않기 때문이다. 더한 시험은 넷이다.
  - `a_generated_tree_spaced_out_formats_to_its_standard_form`(속성, 256 사례): 공백을 흩은 글의 `format` 결과가 표준 배치의 글과 바이트로 같다. 그 글이 같은 나무로 진단 없이 읽히고, 다시 하면 패치가 없다.
  - `the_layouts_of_the_printer_read_as_the_same_tree`: 세 배치가 같은 나무로 읽히고, 배치가 실제로 다르다.
  - `an_edit_of_a_generated_tree_keeps_it_free_of_findings`(속성): 유효 나무의 무작위 편집이 거절되거나 진단 없는 글을 준다. 옮기기는 줄을 잃지 않고 앞 공백만 바꾼다.
  - `the_edits_of_generated_trees_are_planned_of_every_kind`: 정해진 수열로 편집 다섯 갈래가 저마다 여러 번 계획되고, 다시 들여 쓰는 옮기기도 나온다. 모두 거절하는 `edit`은 이 시험에 걸린다.
- 새 `properties/tools.rs`(속성 둘): 임의 글과 HBT 낱말 글에서 본다.
  - 네 함수가 panic하지 않는다. 돌려준 패치는 모두 적용된다.
  - 계획된 편집은 패치에 닿지 않는 줄을 그대로 두고, 어떤 종류의 진단도 늘리지 않는다.
  - `format`은 오류가 있을 때만 거절하고, 결과에 다시 하면 패치가 없다.
- `support/mod.rs`: 도우미 셋을 더했다.
  - `patched`: hbs_text의 버퍼로 패치를 적용한다.
  - `document_of`.
  - `without_places`: 자리와 줄 id를 뺀 나무의 글. 그 자체의 시험이 있다.
- `properties/mod.rs`: S2-N4a의 `condition_parts`를 고쳤다. `call` 원천의 조건 범위가 이름에서 시작한다고 보던 기대를, 21절대로 낱말 `call`에서 시작하게 맞췄다. 이 속성은 무작위로 `call 이름` 꼴을 뽑을 때만 실패했다. 한 번 실패를 보았다: 최소 입력 `"call for"`, 성공 423개 뒤.

**한 일: 문서(`docs/interfaces/hbs_script.md`)**

- 머리의 상태 두 줄.
- 2절: 표면 블록과 표에서 `Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`, `NotSupportedYet`를 뺐다. `NodeKind`, `Keyword`, `ValueExpr`, `Judge`, `Condition` 행을 지금의 상태로 고쳤다.
- 3~7절의 1단계 문장:
  - 3.2절의 제목 줄과 3.3절의 범위에 `step`을 넣고 `Unsupported`를 뺐다. 4.2절의 묶는 머리와 5번에서도 뺐다.
  - 16.2절이 효력을 잃었다고 적은 4.4, 4.5, 5.1~5.4, 6, 7절은 대신하는 절을 가리키게 고쳐 쓰고 남는 규칙만 두었다.
  - 18.2절이 "5.4절 그대로"라고 쓰는 `hbt`와 `within` 행은 남겼다.
- 8절 5, 6, 9번과 10절에서 `Unsupported`가 남은 문장, 11절.
- 16.1절의 `NotInThisStage` 넷, 16.2절의 표와 그 아래 문단, 16.3절.
- S2-N4a의 읽기 1~10:
  - 17.5절에 3과 4, 17.7절에 5, 17.10절에 1을 적었다.
  - 18.2절에 6, 7, 8을 적었다.
  - 21절에 9를, 26.1절에 2를 적었다.
  - 10(진단의 차례)은 20절에 이미 있어서 출처만 달았다.
- 19.1절의 표, 20절의 `not-supported-yet` 행, 26.1절과 26.2절의 `Unsupported`.
- 22~25절에 이 꾸러미가 정한 읽기를 규칙으로 적었다. 30절에 그 읽기 26~36번을 더했다.
- 27.3절의 1단계 문장(종류는 29개).
- 28절: 지난 상태 둘을 빼고 셋을 더했다.
- 29절: "닫은 것"과 시험 모듈.

**계획과 달라진 곳과 이유**

1. `edit`은 편집 뒤의 글을 한 번 해석해서 확인한다. 23절의 "편집 뒤의 문서를 해석하면 새 진단이 없다"를 편집마다 지키는 가장 곧은 길이다. 자리 표(19.1절), 지적(19.3절), 묶는 머리를 따로 다시 짜면 해석기와 갈라질 수 있다. 비용은 편집 한 번에 해석 한 번이다(O(n)).
2. 옮긴 줄은 새 `LineId`를 받는다. 이 크레이트는 패치만 돌려주고(23절), 이 base의 `TextBuffer::move_lines`는 아직 골격이다(S2-N3). 23절은 id가 남는지를 `hbs_text`의 줄 옮기기에 맡긴다.
3. 23절의 거절 낱말에는 "새 진단"에 맞는 것이 없다. 그래서 `PlaceNotAllowed`로 답한다(읽기 26). 묶이게 되는 줄은 진단이 없으므로 따로 `BrokenContext`로 잡는다(읽기 28).
4. 1단계 말뭉치 `tests/diag`는 그대로다. S2-CX가 지운다(27.5절).

## 수용 기준별 근거

1. `part-lang.md` 3.7절의 5, 6, 8:
   - 5번, `FIX_CASES`의 쌍: `s2_surface::fixes::every_fix_case_gives_its_fixed_file`, `the_patches_of_the_corpus_cases_cover_only_the_letters_they_change`.
   - 5번, `FMT_CASES`의 쌍: `s2_surface::standard::every_format_case_gives_its_formatted_file`, `a_trailing_comment_keeps_its_space_run`.
   - 5번, 멱등성과 "같은 스크립트": `properties::trees::a_generated_tree_spaced_out_formats_to_its_standard_form`. 무작위 공백으로 찍은 유효 나무가 표준 글과 바이트로 같아지고, 같은 나무(종류, 값, 차례)로 진단 없이 읽히고, 다시 하면 패치가 없다.
   - 5번, BOM과 CRLF: 같은 속성이 BOM과 CRLF를 무작위로 고른다. `s2_surface::standard::the_mark_and_the_crlf_endings_stay`도 본다.
   - 6번, `EditOp`마다 편집 국소성: `s2_surface::edits`의 `applies`(편집하지 않은 줄이 id와 내용을 지킴)와 `properties::tools`(패치에 닿지 않는 줄).
   - 6번, 줄 끝 주석이 있는 줄의 `AddArgument`: `an_argument_goes_before_the_space_run_of_a_trailing_comment`.
   - 6번, `for each` 안팎의 `MoveBlock`: `a_step_moved_into_a_loop_reports_its_lines_as_reindented`, `a_step_moved_to_the_front_of_a_loop_reports_its_lines_as_reindented`, `a_step_moved_out_of_a_loop_reports_the_comment_left_behind_as_reparented`.
   - 6번, 문법이 막는 자리와 깨진 문맥의 거절:
     - `a_child_the_grammar_does_not_take_there_is_refused`
     - `a_move_the_grammar_does_not_take_or_into_a_broken_context_is_refused`
     - `a_removal_that_leaves_a_finding_or_touches_a_broken_line_is_refused`
     - `a_token_replacement_that_breaks_its_line_or_spans_lines_is_refused`
     - `an_argument_where_the_line_takes_none_at_its_end_is_refused`
     - `a_child_that_a_broken_line_would_bind_is_refused`
     - `a_move_under_a_broken_line_is_refused`
   - 6번, 적용 뒤 새 진단 없음: 모든 편집 시험의 `applies`, `properties::trees::an_edit_of_a_generated_tree_keeps_it_free_of_findings`, `properties::tools`.
   - 8번: 아래 2.
2. `NotInThisStage`가 크레이트에서 사라졌다.
   - `s2_surface::the_stage_stub_is_gone_from_the_crate`가 `src`의 파일 열일곱을 본다.
   - 하류 여섯 크레이트(`hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_sim`, `hbs_cli`, `hbs_record`)가 범위의 `crate` 줄로 gate에서 돌았다. 그것을 쓰는 하류는 없었다.
3. `hbs_script.md`: 위 "한 일: 문서".
4. 핵심 gate: 아래 "gate 출력"의 마지막 줄이 `[gate] PASS (core: …)`다.

## 설계 결정과 이유

문서와 부록이 글자로 정하지 않은 곳이다. 문서 30절 26~36번에 같은 것을 적었다. 확인을 바란다(요청 1).

1. **새 진단은 `PlaceNotAllowed`이고, 줄마다 종류마다 센다(26, 27).**
   - 편집 뒤의 진단은 그 줄이 온 스냅샷 줄에 같은 종류의 진단이 남아 있을 때만 새것이 아니다. 경고도 센다.
   - 그래서 다음 편집은 거절된다: 창을 비우는 `RemoveBlock`, 빈 창이나 블록 자리 창을 넣는 `InsertChild`, 단위를 깨는 `ReplaceToken`.
   - 23절의 "새 진단이 없다"를 지키는 길은 거절뿐이고, 남은 거절 낱말 가운데 맞는 것은 이것이다.
2. **묶이게 되는 줄은 `BrokenContext`다(28).** 깊이 모르는 깨진 줄 뒤에, 그보다 깊게 넣거나 옮긴 줄이 그 예다. 묶인 줄은 진단이 없어서 1번으로는 잡히지 않는다.
3. **`ChildPlace`의 자리(29).**
   - `First`는 부모 줄 바로 아래, `Last`는 부모의 하위 나무 마지막 줄 다음이다.
   - `Before(c)`는 `c`의 블록 앞, `After(c)`는 `c`의 하위 나무 마지막 줄 다음이다.
   - 그래서 새 줄은 노드와 그 노드에 속한 주석 사이에 들지 않는다.
   - 새 줄은 편집 뒤 그 부모의 타입 있는 자식이어야 한다. 빈 글, 주석, 더 깊은 들여쓰기는 거절된다.
4. **`InsertUses`의 "맨 앞의 주석 줄들"(29).**
   - `hbt` 줄 다음부터 이어지는 주석 줄이다. `hbt`가 첫 노드 줄이 아니면 파일의 처음부터다. 빈 줄이나 노드 줄에서 끝난다.
   - 23절의 글자 그대로 그 주석 줄들 뒤에 넣었다. 주석이 새 줄 바로 위에 와서 소속이 바뀌면 `reparented`에 적는다.
   - 주석이 첫 테스트에 속해 있었으면 그 소속이 새 `uses` 줄로 간다. 다르게 바란다면 요청 1에서 정해 달라.
5. **줄바꿈과 끝(30).**
   - 새 줄은 위의 가장 가까운, 줄바꿈이 있는 줄의 줄바꿈을 쓴다. 맨 위면 아래 줄의 것이고, 어느 줄에도 없으면 LF다.
   - 줄바꿈 없이 끝나는 문서는 그대로 끝난다. 끝에 넣는 줄은 줄바꿈을 앞에 두고, 마지막 줄을 지울 때는 위 줄의 줄바꿈을 지운다.
   - BOM은 언제나 첫 바이트다. 그래서 첫 줄을 지우면 다음 줄이 BOM과 붙고 첫 줄의 id를 받는다(`hbs_text.md` 4.3절).
6. **`AddArgument`(31).**
   - 받는 줄은 명령, `call`, `start`, 인자 줄, 그리고 원천이 읽기나 `call`인 판정 줄, `watch`, `wait until`, `let`이다.
   - 편집 뒤 인자가 하나 늘고 마지막 이름이 `name`이어야 한다.
   - `start … as h` 줄은 "마지막 코드 토큰 뒤"에 붙이면 꼴이 깨지므로 거절된다. `as` 앞에 넣으려면 23절의 글이 바뀌어야 한다.
7. **`MoveBlock`의 들여쓰기(32).**
   - 노드는 부모의 들여쓰기에 한 단위를 더한 칸에 간다. 블록의 다른 줄도 같은 칸만큼 움직인다.
   - 빈 줄은 그대로다. 앞 공백이 모자란 주석 줄은 있는 공백만 잃는다.
   - 옮긴 줄은 자기 줄바꿈을 지닌다.
8. **`reparented`(33).**
   - 편집 전후에 모두 주석 줄인 줄 가운데 소속이 바뀐 줄이다. 없던 소속이 생기거나 있던 소속이 없어진 것도 든다.
   - `InsertUses`, `RemoveBlock`, `MoveBlock`이 낼 수 있다.
   - "뒤에 남은 붙은 주석"의 시험 사례: `step` 위에 다른 들여쓰기로 있던 주석이, `step`을 바깥으로 옮긴 뒤 그 `step`에 붙는다.
   - 노드와 들여쓰기가 같은 주석은 블록에 들어 함께 움직이므로 뒤에 남지 않는다.
9. **`ReplaceToken`(34).** 범위는 한 줄의 내용 안이어야 한다. 어긋나거나 스냅샷의 범위가 아니면 `NotOneLine`이다. 남은 거절 낱말 가운데 맞는 것이 이것뿐이다.
10. **표준 표기(35).**
    - 제목 줄은 들여쓰기만 바꾼다. 키워드와 제목 사이의 공백도 그대로 둔다. 3.3절이 제목 줄의 범위를 코드와 따로 정하고, OD-L-7이 "6.3절이 표준이라 부르는 것만"을 골랐기 때문이다.
    - 줄 끝 공백은 그대로다(OD-23 (a)).
    - 인자 목록의 맨 앞 값은 인자의 값이다(18.2절): `main.set 12 V`는 `main.set 12V`가 된다.
    - 표준 철자가 다른 값으로 읽히는 양은 쓴 띄움을 지킨다: `limit=0 x1`, `rate=1 _5`, `within 3full`. 이것이 없으면 25절의 "같은 값" 보장이 깨진다.
    - 탭이 든 주석 줄과 단위의 배수가 아닌 주석 줄은 바꾸지 않는다.
    - 나무에 깨진 줄이 있으면 `HasErrors`다.
11. **빠른 수정(36).**
    - 진단이 이 스크립트의 것인지 먼저 본다.
    - `tab-in-indent`의 "파일의 모든 줄 머리 탭"에는 주석 줄과 빈 줄이 든다.
    - 글자 셋은 진단이 시작하는 줄 하나다. 따옴표 구간과 주석은 그 줄을 지금 그대로 읽어 정한다.
12. **구조.**
    - 편집과 표준 표기는 스크립트의 나무를 명시적 스택으로 줄 차례대로 펼친다(`lines::entries`).
    - `format`은 `tokens`처럼 문서의 줄과 노드를 차례로 맞춘다.
    - 받은 스크립트가 그 문서의 것이 아니어도 panic하지 않는다. 범위는 모두 `get`으로 읽는다. 시험은 `properties::tools`다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N4b\scope.txt base=54acab9764bccdfebac7de1dd08c6bbbc9a46329; 16 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 16 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 225 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 300 include_str!/include_bytes! call(s) in 10 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 886 files outside legacy/ (886 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 54 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_script]; crate entries [hbs_catalog, hbs_bench, hbs_plan, hbs_sim, hbs_cli, hbs_record]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 797 file(s) from 31 dep-info file(s); none under legacy/, every .rs file scanned; 196 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate는 커밋 직전의 작업 트리에서 돌렸다. 커밋은 통과한 그대로이고, 커밋 뒤 `git status`는 비어 있다.
- gate 앞에 `.\tools\cargo.ps1 fmt --all`을 돌리고 `hbs-peer.exe`를 지었다(`.\tools\cargo.ps1 build -p hbs_testkit --bin hbs-peer`).
- 남은 `NotInThisStage` 54개는 다른 크레이트의 것이다. `hbs_script`에는 없다.
- 무작위 속성은 gate 뒤에 여덟 번 더 돌렸고 실패가 없었다.

## 계약과 다른 점, 남은 것

- 계약 문서의 규칙과 fixture는 바꾸지 않았다. 문서에는 계획이 정하지 않은 곳의 읽기만 더했다(22~25절, 30절 26~36번).
- 12~15절에 `Unsupported`와 `not-supported-yet`을 적은 기록 문장이 남아 있다. 이 절들은 계약 15의 fixture, 구현 기록, 계약 15의 읽기다.
  - 남은 곳: 12.1절의 1단계 진단 말뭉치 표, 12.2절의 빌더 문장, 13절, 15절의 3, 4, 12번.
  - 지난 계약의 기록이고 지시가 적은 항목 밖이라 그대로 두었다(요청 2).
- 6절의 문맥 표는 계약 15의 글 그대로다. 21절이 "6절의 표 그대로"라고 쓴다.
  - 그 표의 `.hbt` 행은 `expect`, `always`만 들고, 왼쪽 피연산자도 읽기만 든다.
  - 계약 22의 원천(`call`, `$이름`)과 줄(`never`, `watch`, `wait until`, `let`)을 더할지는 계약 25(`hbs_plan`)의 일이라 고치지 않았다.
- `edit`은 편집 한 번에 해석을 한 번 더 한다. 1만 줄 문서에서는 1 ms를 넘을 수 있다. 편집기가 부를 때 백그라운드 executor에 둘지는 G 차선의 몫이다(AGENTS 11절).
- 옮긴 줄의 id를 지키는 일은 `TextBuffer::move_lines`(S2-N3)의 몫으로 남는다. 이 base에서는 골격이다.
- 1단계 진단 말뭉치와 `tests/diag`는 S2-CX가 지운다(27.5절).

## 의존성과 lock 변경

없음. 매니페스트와 `Cargo.lock`을 고치지 않았다.

## 리드에게 요청

1. 문서 30절 26~36번(위 "설계 결정과 이유" 1~11)의 읽기를 확인해 달라. 특히 다음 다섯이다.
   - 새 진단(경고 포함)을 `PlaceNotAllowed`로 거절한다.
   - 제목 줄은 키워드 뒤 공백을 그대로 둔다.
   - `start … as h` 줄의 `AddArgument`를 거절한다.
   - `InsertUses`가 맨 앞 주석 뒤에 들어가 그 주석의 소속을 가져갈 수 있다.
   - 표준 철자가 다른 값이 되는 양은 쓴 띄움을 지킨다.
2. 12~15절의 기록 문장(`Unsupported`, `not-supported-yet`)을 2단계 끝 문서 정리에서 다룰지 정해 달라.
3. G 차선의 지시에 넣어 달라.
   - `edit`은 해석을 한 번 더 하므로 큰 문서에서는 백그라운드에서 부른다.
   - 옮긴 줄은 새 id를 받는다.
   - `EditPlan.reparented`는 주석 줄의 소속 바뀜이고, 모든 편집이 낼 수 있다.
4. S2-N4a의 속성 `any_condition_text_reads_or_is_refused_with_one_finding`이 `call` 원천에서 가끔 실패하던 것을 범위 안에서 고쳤다(`tests/properties/mod.rs`의 `condition_parts`). 기대를 21절에 맞췄을 뿐이고 해석기는 바꾸지 않았다.

ROW 행 1 ff0c8f78f59f5a29505fb1dc2be186618e408ca3 gate=PASS
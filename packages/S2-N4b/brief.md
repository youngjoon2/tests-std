# S2-N4b 2단계 물결 1b: `hbs_script` 2부 (소유, 편집, 빠른 수정, 표준 표기)
- package: S2-N4b | 단계: 2 | 물결: 1b | 차선: N

## 문제

S2-N4a가 계약 22의 문법 전체를 해석하게 했다. 남은 넷(`block_of`, `edit`, `quick_fix`, `format`)은 아직 단계 골격(`NotInThisStage`)으로 답한다. 이 꾸러미가 그 본문을 채운다. `hbs fmt`(S2-N5), 편집기의 빠른 수정과 구조 편집(G 차선)이 이것에 기댄다.

## 목표

- 소유(`block_of`), 구조 편집(`edit`), 빠른 수정(`quick_fix`), 표준 표기(`format`)가 계약 22대로 동작하고, `NotInThisStage`가 크레이트에서 사라진다.
- `docs\interfaces\hbs_script.md`가 S2-N4a와 이 꾸러미 뒤의 상태를 적는다.

## 필독

- `docs\interfaces\hbs_script.md` 전체(특히 22~25절, 27~30절), `hbs_text.md`, `hbs_schema.md`. 설계 6장.
- `D:\hbstudio-wt\coord\packages\S2-C\part-lang.md` 3절(특히 3.5와 3.7의 5, 6, 8), `S2-C\plan.md` 0절, 7.2절의 S2-N4b 행.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 9절 행 b, 16절.
- `D:\hbstudio-wt\coord\packages\S2-N4a\report.md`(정한 읽기, 남은 것, 요청 4).

## 계약과 접점

- 표면과 동작은 `hbs_script.md`가 정한다. fixture(`src\fixtures\**`)는 고치지 않는다. 다르게 해야 하면 멈추고 보고한다.
- `tests\s2_surface`의 `the_edit_functions_answer_the_stage_stub`과 `the_stage_stub_stands_only_where_the_document_says`는 남은 골격을 고정한다. 이 꾸러미가 골격을 없애며 새 답의 시험으로 다시 쓴다. `tests\properties\trees.rs`의 생성기와 인쇄기는 `format` 속성에 다시 써도 된다.
- **문서**(결정 16절): 이 꾸러미는 `hbs_script.md`를 고친다. S2-N4a의 읽기 1~10(17.5, 17.10, 18.2, 21, 26.1절에 한 줄씩), S2-N4a 전의 상태를 적은 문장(2절의 표면과 표의 `Unsupported`·`UnsupportedKind`·`NotSupportedYet` 줄, 3~7절의 1단계 문장, 16.2절 표, 23절, 28절, 29절), 그리고 이 꾸러미가 닫는 골격의 기록. 그 밖의 문서는 고치지 않는다.
- 하류(`hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_sim`, `hbs_cli`, `hbs_record`)는 그대로 통과해야 한다.

## 범위 밖

- `hbs_cli`의 `fmt` 명령(S2-N5), 다른 크레이트의 본문, fixture.

## 수용 기준

1. `part-lang.md` 3.7절의 5, 6, 8이 시험으로 닫힌다.
   - `FIX_CASES`와 `FMT_CASES`의 쌍마다.
   - `format`의 멱등성과 "같은 스크립트"를 무작위 공백으로 찍은 유효 나무 위의 속성으로. BOM과 CRLF가 있는 문서는 둘을 지킨다.
   - `EditOp`마다: 고친 범위 밖의 바이트가 그대로다(편집 국소성). 줄 끝 주석이 있는 줄의 `AddArgument`. `step`을 `for each` 안팎으로 옮기는 `MoveBlock`이 옮긴 줄에 `reindented`를, 뒤에 남은 붙은 주석에 `reparented`를 알린다. 문법이 막는 자리와 깨진 문맥의 거절. `EditPlan`을 적용한 뒤 해석하면 새 진단이 없다.
2. `NotInThisStage`가 크레이트에서 사라졌고 하류가 그것 없이 통과한다.
3. `hbs_script.md`가 위의 문서 항목을 적는다.
4. 핵심 gate가 통과한다(범위의 `crate` 줄로 하류 시험도 돈다).

## 추측 금지

- 문서와 부록이 정하지 않은 편집이나 표기의 규칙을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N4b\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

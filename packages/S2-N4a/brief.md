# S2-N4a 2단계 물결 1a: `hbs_script` 1부 (어휘, 꼴, 자리, 조건, 진단, 말뭉치)
- package: S2-N4a | 단계: 2 | 물결: 1a | 차선: N

## 문제

계약 22(`docs\interfaces\hbs_script.md`)가 `.hbt` 문법 전체의 표면과 말뭉치를 병합했다. 해석기는 아직 1단계의 부분 문법이고, 새 꼴은 과도기 표지(`NotSupportedYet`, `Unsupported`)나 단계 골격(`NotInThisStage`)으로 답한다. 이 꾸러미가 해석기 본문을 채운다. 물결 2a(`hbs_catalog`, `hbs_bench`)가 이것을 기다린다.

## 목표

- 계약 22의 문법 전체를 해석한다: 어휘, 꼴, 자리, 조건, 진단, 깊이 상한. `tokens`와 `outline`이 실제 본문이다.
- 1단계의 부분 문법 표지가 크레이트와 하류에서 사라진다.

## 필독

- `docs\interfaces\hbs_script.md` 전체(특히 2절, 16~30절), `hbs_text.md`, `hbs_schema.md`. 설계 6장.
- `D:\hbstudio-wt\coord\packages\S2-C\part-lang.md` 3절(특히 3.5 fixture, 3.7 물결이 닫는 것), `S2-C\plan.md` 0절(W-1~W-4), 7.2절의 S2-N4a 행.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 9절(행 b의 1, 11, 12와 행 c의 2).
- `D:\hbstudio-wt\coord\packages\S2-C1\report.md`의 행 b와 행 c 소절(1부가 정한 읽기와 넘김).

## 계약과 접점

- 표면과 동작은 `hbs_script.md`가 정한다. 계약 문서와 fixture는 고치지 않는다. 문서와 다르게 해야 하면 멈추고 보고한다.
- `tests\s2_surface`의 골격 고정 시험(단계 표지의 자리, 편집 함수의 표지, `tokens`의 표지 토큰)은 이 꾸러미가 없애는 표지에 한해 새 답으로 다시 쓴다. 편집, 빠른 수정, 표준 표기의 표지는 S2-N4b의 몫이라 남는다.
- **넘김 둘**(결정 9절 행 c의 2): 이 꾸러미 뒤에 1단계 기대 둘이 바뀐다. 이 꾸러미가 그 두 파일을 고친다: `crates\hbs_bench\tests\model_findings\mod.rs`의 `main.output == on for 1 s` 행, `crates\hbs_plan\tests\cases\mod.rs`의 `only_the_cases_of_later_forms_have_script_findings`(사례 이름도 새 답에 맞춘다). 바꾼 기대마다 근거를 보고서에 적는다. 그 밖의 하류 파일은 고치지 않는다.
- `docs\interfaces\hbs_plan.md` 13절 20(`empty-window`)의 문장은 이 꾸러미 뒤에 맞지 않게 된다(`expect … for D`가 타입 있는 줄이 된다). 이 꾸러미가 그 한 문장만 고친다(결정 12절의 2).
- 하류(`hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_sim`, `hbs_cli`, `hbs_record`)가 표지 없이 컴파일되고 시험을 통과해야 한다(W-3, W-4의 넘김은 1부 행 c가 했다).

- **S2-C2와 함께 돈다**(결정 13절): 두 넘김 파일에서는 그 두 사례만 고친다(다른 줄을 다시 쓰거나 형식을 바꾸지 않는다). `tests/hbs_script.rs`에 모듈을 더하지 않는다: 새 시험은 기존 시험 폴더 안의 하위 모듈로 둔다. `src/fixtures/**`는 고치지 않는다.

## 범위 밖

- 소유, 편집, 빠른 수정, 표준 표기(`block_of`, `edit`, `quick_fix`, `format`): S2-N4b.
- `hbs_cli`의 `fmt`(S2-N5), 다른 크레이트의 본문.

## 수용 기준

1. `part-lang.md` 3.7절의 1~4와 7이 시험으로 닫힌다.
   - 말뭉치 다섯의 해석 결과가 fixture와 같고, S1~S3과 14장 파일은 진단이 없다.
   - `S2_DIAG_CASES`가 `.diag`를 바이트로 낸다.
   - 생성한 유효 트리를 시험 코드의 인쇄기(해석기와 코드를 나누지 않음)로 쓴 글이 진단 없이 같은 트리로 해석된다(속성).
   - 임의 UTF-8 문서에서 1단계의 속성이 남고 `Unsupported` 노드와 `not-supported-yet` 진단이 없다.
   - 1만 줄 문서가 진단 없이 기대한 노드 수로 해석된다(시간은 단언하지 않는다).
2. `tokens`와 `outline`이 실제 본문이고 시험이 있다. 깊이 상한(`MAX_DEPTH`)에서 받고 하나 넘으면 `depth-limit`을 낸다.
3. `NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`, `ScriptKind::NotSupportedYet`, `TokenClass::NotInThisStage`가 사라졌고 하류가 그것 없이 통과한다.
4. 핵심 gate가 통과한다(범위의 `crate` 줄로 하류 시험도 돈다).

## 추측 금지

- 문서와 부록이 정하지 않은 문법의 읽기를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N4a\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

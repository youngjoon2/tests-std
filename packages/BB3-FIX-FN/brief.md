# BB3-FIX-FN 기능 (구현 에이전트, n1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`를 끝까지 읽는다.
- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/BB3-FIX-FN`, base는 `scope.txt`의 `base`다.
- **원천.** 결함의 실패 방식은 `D:\hbstudio-wt\coord\packages\BB3-FN\review.md`의 그 번호에 있다. 판정은 `D:\hbstudio-wt\coord\packages\BB3\judgment.md`다. 먼저 둘을 읽는다.
- **별도 검토.** 엔진 끝 코드와 `hbs_rpc`를 고치므로 고친 뒤 BB3-FN의 검토 에이전트가 차이를 본다(J95).

## 고칠 것

1. **FN-F1 (주요).** 타입이 선언하지 않은 동작과 인자는 CSV 변환에서 「풀리지 않음」이다. 「대응 없음」은 줄이 풀리지만 팩이 CSV 꼴을 선언하지 않은 때뿐이다(`hbs_plan.md` 1680행, J47).
   - 시험이 선언 없는 동작, 선언 없는 인자, 선언은 있으나 대응이 없는 동작을 서로 가른다.
   - FN-F16의 `hbs_plan` 몫도 한다: 세부 꼴 `역할.동작 · expected`와 `wait`의 시험.
2. **FN-F2 (주요).** 엔진 모드의 마지막 제어 출력 실패가 끝 코드에 닿는다. 제어 출력을 쓰지 못함은 2다.
   - 먼저 그 실패가 실제로 돌아오는 길을 시험으로 확인한다. 닿지 않는 길이면 근거를 적는다.
3. **J96의 2.** 실행 폴더가 생기기 전에 거부된 `run.start` 뒤의 입력 끝은 0이다. 시험으로 고정한다.
4. **FN-F13 (경미).** 읽기 고장으로 끝난 제어 입력은 stderr에 원인 줄이 있다(`engine_control.rs`의 `Event::Ended` 갈래).
5. **FN-F6 (경미).** `hbs help extra`는 받지 못한 인자 `extra`를 말한다.
6. **FN-F7 (경미).** `hbs export`의 읽기 실패 글 속 경로는 명령에 준 철자다.
7. **FN-F8 (경미).** `hbs pack list <프로젝트 안의 없는 폴더>`는 그 폴더가 없다고 거부한다. 부모 프로젝트의 팩을 0으로 보이지 않는다.
8. **FN-F9 (경미, J96의 5).** UTF-8이 아닌 제어 줄의 진단은 16진 앞에 ` · `가 있다. `hbs_rpc.md`를 맞춘다.
9. **FN-F10 (경미).** `hbs_control_mcp.exe`의 인자 오류는 사람의 글로 stderr에 쓴다. Rust `Debug` 꼴이 아니다. 종료 코드와 글을 계약 59 6.1절에 적는다.
10. **FN-F15 (경미).** `hbs_link/src/words.rs`에서 낱말 없는 차원도 어느 차원인지 보인다.
11. **중복 구현 (경미).** `unencodable`이 `hbs_cli/src/packs/command/values.rs`와 `hbs_link/src/command/process.rs`에 같은 몸으로 둘 있다. 하나만 남긴다(계층 규칙 안에서).
12. **FN-F16의 그 밖 (경미).**
    - `hbs_cli/tests/stage_options/mod.rs:279-291`은 제품 동작을 보는 시험으로 바꾼다.
    - `hbs_link`의 `each_fault_keeps_the_detail_of_base_and_says_it_in_words`는 기대 글을 손으로 적는다.
    - 시험의 심장박동 도움(`Lease`) 복제를 한 곳으로 모은다. 기한은 그대로다(J96의 12).
13. **J96의 1.** 잘린 마지막 줄의 입력 끝(쥔 것 없음)은 지금 동작대로 두고 `hbs_cli.md` 22.5의 표를 고친다. 설명서 몫은 「문서에 고칠 것」에 적는다.
14. **J96의 3, 4.** 설명서에 고칠 줄을 「문서에 고칠 것」에 적는다. 고정한 팩과 `run`, `--out`의 4, 심장박동을 재는 경계다.

## 다른 꾸러미의 몫 (고치지 않는다)

- `hbstudio`, `hbs_view_*`, `hbs_runs`, `hbs_files`, `hbs_ui`: BB3-FIX-OP, BB3-FIX-UI
- `hbs_plan`의 계획 낱말 자리(`scenario_csv` 밖): BB3-FIX-UI
- `tools/`, `ops/`: BB3-FIX-TOOL
- `hbs_control_mcp.md`의 7절: BB3-FIX-OP. 이 꾸러미는 6.1절만 고친다.

## 수용 기준

1. 항목마다 고침과 그것을 잡는 시험이 보고에 있다. 문서만 고치는 13·14는 예외다.
2. 엔진의 종료 코드 표(설계 7장, J73·J75·J76)에서 바뀐 줄이 없다. 바뀌면 멈추고 보고한다.
3. 핵심 gate PASS.

## 보고

공통의 「보고」대로 한다. 마지막 줄은 `REPORT BB3-FIX-FN <커밋> gate=PASS|FAIL`이다.

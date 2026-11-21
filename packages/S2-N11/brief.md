# S2-N11 2단계 물결 3b: `hbs_record` (기록 부분 B의 접기, 판정과 종료 코드, 범위의 깊이)
- package: S2-N11 | 단계: 2 | 물결: 3b | 차선: N

## 문제

계약 29c(기록의 타입, 철자, 머리의 팩과 단위, 글을 지닌 값, 선택과 이미지 해시)와 기준 기록이 계약 2부와 3부로 병합되었다(S2-C2 행 d3, S2-C3). `hbs_record`의 접기(`fold`)는 아직 1단계 줄만 접고, 2단계의 줄(범위, 반복, `let`, 스트림의 항목, 새 거절)은 골격(`FoldError::NotInThisStage`)으로 답한다. 이 꾸러미가 접기와 결과의 본문을 채운다. 엔진(S2-N14), 기록 저장소(S2-N13), 명령줄의 `run`(S2-N16b)이 이것을 기다린다.

## 목표

- 부록 C 3.3.6의 기록 부분: 2단계의 모든 줄 꼴이 접히고(규칙 B, `hbs_record.md` 6.5절), 판정과 종료 코드가 `hbs_record.md` 6~7절대로 나오며, 범위의 깊이 상한이 지켜진다.
- 크레이트의 `NotInThisStage`가 사라진다.

## 필독

- `docs\interfaces\hbs_record.md` 전체(특히 4절, 5.4절, 6~7절, 14절, 16~17절), `hbs_wire.md`(기록 줄의 꼴), `hbs_plan.md`(범위와 단계 경로, `MAX_LOOP_DEPTH`), `hbs_engine.md` 16절(엔진이 쓰는 줄). 설계 6.7~6.8절, 7장의 기록.
- `D:\hbstudio-wt\coord\packages\S2-C\part-proto.md` 3.3절(특히 3.3.4, 3.3.6).
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절, 7.2절의 S2-N11 행. `S2-C\decisions.md` 23절(11: 건너뜀 규칙), 24절(10), 31절(9), 34절.
- `D:\hbstudio-wt\coord\packages\S2-C2\report.md`(부록의 행 d3), `S2-C3\report.md`(행 h2·29c, j1 소절).

## 계약과 접점

- 표면, 동작, fixture는 계약 문서가 정한다. fixture와 기준 파일(`src/fixtures/**`, `fixtures\`)은 고치지 않는다. 본문이 기준 기록이나 `events/result/exit_<id>()`와 다르게 답해야 하면 멈추고 보고한다.
- 결정 17절: 이 꾸러미가 없앤 골격과 정한 읽기를 `hbs_record.md`에 적는다.
- **넘김**(결정 23절의 11): 건너뜀 규칙(부록 C 3.3.4 규칙 6: 모두 건너뛴 실행은 3)이 1단계 시험 `hbs_record/tests/exit/mod.rs`의 `no_test_is_3_and_the_weightless_words_are_0`의 `Skipped` 행 둘의 기대를 바꾼다. 이 꾸러미가 그 기대만 고치고 근거를 보고서에 적는다. 그 밖의 1단계 시험은 고치지 않는다.
- **골격을 없애는 자리**(결정 34절의 12): `FoldError::NotInThisStage`를 없애면 `crates/hbs_cli/src/text.rs`의 그 갈래 줄과 `hbs_cli.md` 8.4절의 그 행도 함께 지운다(그 줄과 행만). 그것을 고정한 `hbs_cli`의 시험 사례가 있으면 그 사례만 고친다.
- 결정 31절의 10: `Value::Unit`의 기록 철자는 `as: "unit"`이고 값의 글은 단위 기호다. `hbs_record.md` 14절 39행을 그것에 맞춘다(읽기와 쓰기의 본문은 S2-N12).
- 하류(`hbs_engine`, `hbs_wire`, `hbs_run_store`, `hbs_cli`)가 그대로 컴파일되고 시험을 통과해야 한다(W-1).
- 같은 main에서 S2-N9b(`hbs_plan`), S2-N12(`hbs_wire`)가 다른 worktree에서 돈다. S2-N12도 `hbs_cli/src/text.rs`의 다른 갈래 줄을 고친다: 이 꾸러미는 `FoldError`의 줄 밖을 다시 쓰지 않는다.

- **S2-C3 수정 회차에서 넘어온 것**(결정 39·40절, `S2-C3\report.md`의 "리드에게 요청" 중 수정 회차의 5):
  - C14와 결정 40절의 5: 무게 있는 후보가 없는 범위는 첫 미평가 줄, 없으면 첫 건너뜀 줄, 없으면 판정 없음이다. `hbs_record.md` 6.3절과 19.3절의 8이 적은 1단계 시험 둘의 기대를 이 꾸러미가 바꾸고 근거를 보고서에 적는다(결정 23절의 11과 같은 꼴).
  - `read_refused`(19.3절의 1), `LineThrough`(19.3절의 2, 10)의 접기.

## 범위 밖

- 줄의 읽기와 쓰기(S2-N12), 저장소(S2-N13), 엔진(S2-N14).

## 수용 기준

1. 부록 C 3.3.6의 기록 부분: 기준 기록마다(`fixtures\s2\runs\`, 데모 실행) 그 사건을 접은 결과와 종료 코드가 `result_<id>()`, `exit_<id>()`와 같다. 2단계의 줄 꼴마다 접기의 사례가 있다(제자리가 아닌 줄의 `Misplaced` 포함).
2. 범위의 깊이: `MAX_SCOPE_DEPTH`에서 받고 하나 넘으면 `TooDeep`이다.
3. 건너뜀 규칙과 그 넘김.
4. 크레이트에 `NotInThisStage`가 없다. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 접기 규칙, 판정의 낱말, 종료 코드를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N11\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

# S2-D3 2단계 끝 손질(N 차선과 문서): 설계·계약 문서의 낡은 글, 코드와 시험의 정리, 남은 단계 표지 낱말
- package: S2-D3 | 단계: 2 끝 | 차선: N(문서와 정리)

## 문제

2단계 동안 결정 기록이 "단계 끝 문서 손질"과 "코드와 시험의 정리"로 넘긴 일이 모였다(`D:\hbstudio-wt\coord\packages\S2-END\inventory.md` 1절). 그 뒤의 결정이 더한 것도 있다(아래). 그리고 `-Mode full -StageEnd`는 `.rs` 파일의 어디에든 `NotInThisStage` 낱말이 있으면 실패한다. 지금 주석과 시험 상수에 다섯 자리가 남았다. 이 꾸러미가 그것을 닫는다. 새 동작은 만들지 않는다.

## 목표

1. `inventory.md` 1절의 항목 가운데 "소유자가 본 뒤"가 아닌 것과 G 차선 크레이트의 코드가 아닌 것 전부. 설계 문서(3, 4, 5, 6.9, 7, 11, 14장), 접점 등록부(`docs\architecture\interfaces.md` 3.3, 3.5, 4.3), 계약 설명 문서, `ux.md`의 Zed와 다른 점(소유자 확인이 필요 없는 셋), N 차선 크레이트의 코드와 시험 정리. 설계 14장을 고치면 그 블록을 견주는 `hbs_bench` 시험(`tests/example`, `tests/ecu_a_model`)도 고친다.
2. 목록 뒤의 결정이 더한 것:
   - S2-C 결정 52절과 S2-CX 검토의 경미: "S2-CX가 지운다/물러나게 한다"고 적은 낡은 글(`hbs_cli/src/link.rs` 855, `hbs_cli/tests/scenarios/mod.rs` 12, `hbs_cli.md` 1544, `hbs_script/tests/diag` 머리), `fixtures\README.md` 덧붙임 5와 얼린 사본 행(`hbs_sim` 아님, `hbs_record` 빠짐), `demo-pack.md` 5절의 검색 경로, 전환을 앞날로 적은 글(`hbs_cli.md` 171, 1540, `hbs_simhost`·`hbs_wire` 시험 주석), "staged"가 남은 글(`hbs_cli/src/intake.rs` 509, `hbs_cli/tests/check/mod.rs` 8, `hbs_plan/src/fixtures/completion.rs`와 `stage2.rs`와 `tests/completion_table/mod.rs`의 4행), `hbs_record.md` 603의 해시 명령, `hbs_catalog/tests/properties`의 "staged" 시험 이름 셋, `product_place()`의 문서 주석.
   - S2-C 결정 50절의 5: `hbs_files/tests/load_cases`의 `TYPE_FILE` 주석.
   - S2-N16b 보고: `hbs_plan.md` 6.3절의 "이 판의 `hbs run`은 사전 점검을 아직 부르지 않는다".
   - S2-C 결정 45절의 관찰: `hbs_schema/tests/tolerance`의 `the_ends_are_ordered_around_the_centre_in_its_unit`이 차례를 `prop_assert_ne!(.., Ok(Greater))`로 봐서 `Err`이 통과한다: 중심의 단위에서 `cmp_value`로 보게 한다(시험만).
3. `NotInThisStage` 낱말: `crates/hbs_plan/tests/skeleton/mod.rs` 469, `crates/hbs_record/src/fixtures/results_b.rs` 5, `crates/hbs_script/tests/s2_surface/mod.rs` 175·178. 주석은 사실로 고치고, 낱말이 없음을 보던 시험은 그 일을 이제 단계 끝 gate가 하므로 낱말을 글로 적지 않는 꼴로 바꾸거나 지운다(지우면 근거를 적는다). G 차선의 한 자리(`hbstudio/tests/start/mod.rs` 21)는 S2-GD의 몫이다.

## 필독

- `D:\hbstudio-wt\coord\packages\S2-END\inventory.md` 1절(항목마다 출처가 있다. 출처의 결정 절을 읽고 그 글대로 고친다).
- 목표 2의 결정 절, `S2-CX\review.md`.

## 계약과 접점

- 바꾸는 것은 글(문서, 주석, 시험 이름)과 위에 적은 시험 하나(목표 2의 tolerance)뿐이다. 제품 코드의 동작을 바꾸지 않는다. 시험의 기대를 바꾸는 곳은 설계 14장을 따르는 `hbs_bench` 시험과 tolerance 시험뿐이고, 바꾼 것마다 근거를 보고서에 적는다.
- 고칠 글이 결정과 다르게 읽히거나, 고치려면 새 규칙을 정해야 하면 고치지 않고 보고한다(추측 금지).
- 범위 밖: `docs\interfaces\hbs_view_source.md`와 `hbs_workspace.md`(S2-GD의 몫), G 차선 크레이트(`hbs_workspace`, `hbs_view_*`, `hbstudio`, `hbs_ui`, `hbs_shell`)의 코드와 시험(S2-GD), `crates/hbs_schema/src/unit.rs`(S2-T), `ux.md`의 소유자 확인 뒤 항목, `tools\`.
- 같은 main에서 S2-T(도구)와 S2-GD(G 정리), 단계 전체 검토(읽기만)가 돈다.

## 수용 기준

1. 목표 1~3의 항목마다 한 일(고침, 또는 고치지 않은 까닭)이 보고서에 있다.
2. `crates/`의 `.rs`에 `NotInThisStage` 낱말이 G 차선의 한 자리 밖에 없다.
3. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-D3\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

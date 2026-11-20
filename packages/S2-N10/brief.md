# S2-N10 2단계 물결 3a: `hbs_sim` (계약 24의 쌍둥이 해석기와 모델 효과)
- package: S2-N10 | 단계: 2 | 물결: 3a | 차선: N

## 문제

계약 24(타입 모델과 쌍둥이, 시뮬레이션 모델)가 표면, fixture, 기준 표와 함께 병합되었다(S2-C2, 그리고 그 변경 S2-C4: `debugger@1`의 `reset`). 타입 파일의 복호(S2-N6)와 모델의 복호(S2-N7)는 본문이 있다. `hbs_sim`은 아직 1단계의 쌍둥이만 돌리고, 계약 24의 꼴(새 쌍둥이 꼴, 사건, 정격, 표, 블록, 모델의 `emit`과 `put`)에는 `SimError::NotInThisStage`로 답한다. 이 꾸러미가 본문을 채운다. 엔진(S2-N14)과 시뮬레이터 호스트(S2-N15)가 이것을 기다린다.

## 목표

- 계약 24가 `hbs_sim`에 준 동작이 진짜 본문이다: 다섯 std 타입과 데모 타입의 쌍둥이, 모델 효과, 사건과 그 차례, 정격의 거부, 표와 마스크, 블록, 다음 바뀜 시각.
- 크레이트의 `NotInThisStage`가 사라진다.

## 필독

- `docs\interfaces\hbs_sim.md` 1~16절(특히 5.5, 6.4, 7.3, 13.6~13.14, 14.1), `hbs_catalog.md`(16~17절, 쌍둥이의 꼴과 16.6절의 식), `hbs_bench.md`(5절의 모델), `demo-pack.md`, 설계 3장과 14장.
- `D:\hbstudio-wt\coord\packages\S2-C\part-data.md`(부록 B): D-3.5, D-3.6, D-3.9의 셋째 항목, D-5.2. 부록의 `S2-D4`가 이 꾸러미다.
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절, 7.2절의 S2-N10 행. `S2-C\decisions.md` 23~30절.
- `D:\hbstudio-wt\coord\packages\S2-C2\report.md`(부록의 행 e1), `S2-N6\report.md`, `S2-N7\report.md`, `S2-C4\report.md`.

## 계약과 접점

- 표면, 동작, 기준 표는 계약 문서가 정한다. fixture와 자료 파일(`src/fixtures/**`, `fixtures\`)은 고치지 않는다. 본문이 기준 표와 다르게 답해야 하면 멈추고 보고한다.
- 결정 17절: 이 꾸러미가 없앤 골격과 정한 읽기를 `hbs_sim.md` 1~16절에 적는다(17~27절은 S2-C3의 몫이라 고치지 않는다).
- **넘김**(결정 23절, S2-C2 행 e1의 요청 5): `SimError::NotInThisStage`를 없애면 `crates/hbs_simhost/src/text.rs`의 그 갈래 줄이 컴파일되지 않는다. 이 꾸러미가 그 줄만 고친다(범위에 그 파일이 있다. 같은 파일의 다른 줄은 S2-C3 행 i2가 고칠 수 있으니 그 갈래 줄 밖을 다시 쓰지 않는다). 새 답을 받는 시험: `hbs_sim/tests/twin_forms/`, `tests/s2_surface`의 `opened_answers_the_stage_stub`과 `a_world_without_forms_of_contract_24_has_no_events`, `tests/surface`의 갈래 목록. 고친 시험마다 근거(계약 절)를 보고서에 적는다.
- **새 멤버**(결정 23절의 16, 28절): 이 꾸러미 뒤에 쌍둥이가 받는 것: 새 쌍둥이 꼴(`put`, `emit`, `later`, 표, 정격, 규칙), 사건, 읽기의 인자, 기본값이 있는 인자. 타입이 선언한 기본값은 세계가 채우지 않는다(결정 23절의 7: 계획의 결합이 채운다). 받은 인자가 없으면 계약 문서의 답(거부)이다.
- `debugger@1`의 `reset`은 S2-C4가 상태 변수 `reset_mode`와 쌍둥이 규칙 둘로 지었다(꼴을 넓히지 않았다, 결정 30절). 그 시험은 `hbs_sim.md` 13.9절 13행과 13.14절 9a~9d행이다.
- 시간에 기대는 논리는 가상 시계로 시험한다. sleep을 쓰지 않는다.
- 하류(`hbs_engine`, `hbs_simhost`)가 그대로 컴파일되고 시험을 통과해야 한다(W-1). 1단계의 쌍둥이 답(기준 표 13.1~13.5)은 그대로다.
- 같은 main에서 S2-C3(엔진, 시뮬레이터 호스트, 명령줄, 기록)과 S2-N8(`hbs_files`)이 다른 worktree에서 돌 수 있다.

## 범위 밖

- 시뮬레이터 호스트의 본문(S2-N15), 엔진(S2-N14), 복호기(`hbs_catalog`, `hbs_bench`).

## 수용 기준

1. `hbs_sim.md` 13.7~13.14절의 기준 표가 다섯 쌍둥이와 `sim_ecu_a()`로 시험이고, 데모 쌍둥이 표(돌기, 읽기, 정확히 200 ms의 경보 규칙, 6000 rpm의 정격 거부)도 시험이다. `debugger@1`의 `reset`의 두 모드가 시험이다.
2. 부록 B D-3.5의 보장 아홉마다 시험이 있다. `World::new`가 새 이름과 타입 어긋남마다 거부한다.
3. 결정성과 사건이 든 나눠 움직이기의 속성 시험이 있다: 한 번에 움직인 세계와 나눠 움직인 세계가 같은 사건과 상태를 낸다. `next_event_time`이 다음 바뀜 시각과 같다.
4. 크레이트에 `NotInThisStage`가 없다. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 쌍둥이의 동작, 사건의 차례, 식의 뜻을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N10\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

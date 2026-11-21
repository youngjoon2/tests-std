# S2-AN 보고
- rev: 14 | package: S2-AN | status: done
- branch: pkg/S2-AN | commit: 5727eca6fac0f95851bb6ace00a94e305b775e4d | gate: PASS

## 변경 요약

### 본문

- 커밋: `5727eca6fac0f95851bb6ace00a94e305b775e4d` (base `d53d22f`). 제품 코드는 바뀌지 않았다.

- 한 일:
  1. **G1 (ACC-2.2)** `D:\hbstudio-wt\n1\crates\hbs_catalog\tests\twin_complete\mod.rs`(새 모듈)
     - 손으로 쓴 타입 파일 둘:
       - `acme.lamp@1`: 고정 안전 상태 `dim`, 확인 조건 `glow == off`.
       - `acme.gate@1`: 위치 셋(`close`와 `door`, `drop`과 `power`, 아무것도 보내지 않는 `keep`), `requires_fresh = ["temp", "load"]`, `confirmed_by = "height"`, 그룹 동작 `boost`(`requires_fresh = ["flow"]`, `confirmed_by = "speed"`). 갈래마다 자기 읽기를 따로 둔다.
     - 사례 11개: 쌍둥이 항목 하나만 지운 파일은 정확히 `[("twin-incomplete", Error, Binding, "twin")]`를 내고 타입을 내지 않는다. 지우지 않은 두 파일은 진단이 없다.
     - 목록의 완전성: 16.9절의 갈래 여섯을 적은 손 상수 `BRANCHES`의 갈래마다 사례가 있어야 하고, 복호한 두 타입에서 센 항목 목록이 사례 목록과 같아야 한다.
     - 시험 둘: `twin_complete::the_cases_hold_every_branch_and_every_entry_the_rule_asks`, `twin_complete::a_twin_without_one_entry_the_rule_asks_is_refused_with_one_finding`.
  2. **G2 (ACC-2.4)** `D:\hbstudio-wt\n1\crates\hbs_plan\tests\profile_column\mod.rs`(새 모듈)
     - (b) `a_check_of_the_profile_column_stands_with_the_profile_only`:
       - 4.13.2절의 실패 파일 35개를 각각 짓는다. 프로필로 지으면 `.diag`가 난다.
       - 프로필 없이(OD-70 (a)) 지으면 그 종류의 진단이 0개이거나 `.diag` 그대로다.
       - 0개가 되는 검사의 목록이 "프로필" 칸의 손 상수 `PROFILE_COLUMN`(표의 차례로 13개)과 같다.
     - (b의 보충) `the_rows_marked_for_a_part_stand_without_a_profile_for_the_other_part`: 칸이 일부만 `예`인 두 행에서 나머지 부분이 프로필 없이 선다.
       - `uses supply main needs turbo`는 `group-missing` (a)를 낸다.
       - `supply@1`의 `main.on`과 `start uart.capture as log`는 `left-held`를 낸다.
     - (a) `a_vendor_action_line_is_unresolved_and_the_plan_does_not_run`: `std_registry()`에서 `main.acme.ramp rate=1`을 `ecu_a`로 지어도, 프로필 없이 지어도 답이 같다.
       - 진단은 `acme.ramp`의 `unresolved` 하나다(심각도 `unresolved`, 층 `binding`, 데이터 없음).
       - `vendor-action`은 어디에도 없고, 그 줄은 노드가 없고, `into_runnable()`은 Err다.
     - 같은 답을 이미 일부 보던 시험이 둘 있다(brief가 이름을 요구했다):
       - `hbs_plan::cases::every_case_gives_its_findings_its_parts_and_its_verdict_on_running`의 사례 `later_forms_are_bound_by_contract_25`: 1단계 레지스트리에서 다른 오류와 함께 본다. 그래서 돌지 않는 까닭이 벤더 줄인지 가리지 못한다.
       - `hbs_plan::handover::every_later_form_the_parser_types_is_bound_and_only_a_code_command_is_not_supported_yet`: 돌 수 있는지를 보지 않는다.
  3. **G3 (ACC-2.5)** `D:\hbstudio-wt\n1\crates\hbs_engine\tests\stage_two\never.rs`(새 모듈, `stage_two/mod.rs`에 등록). `ecu_a` 쌍둥이 위의 시험 9개다.
     - 레벨 `never`(블록 창):
       - 조건을 맞춘 첫 표본(300 ms, 0.25 A)에서 실패한다. 증거는 [300,300], 구간은 [0,1000]이고, 본문이 멈추며 흐름은 `stopped_on_fail`이다.
       - 창 앞쪽의 맞는 표본(훅으로 100 ms에 0.2 A)에서도 그 자리에서 실패한다.
       - 덮음이 온전하고 맞지 않는 표본이 여섯이면 끝에서 통과한다. 증거는 [0,500], 출처는 `measured`다.
       - 길이 0인 창은 `inconclusive:too_few_samples`다.
       - 늦은 답이 낸 빈틈은 `inconclusive:observation_gap`이다(gap 150 ms).
     - 레벨 `watch never`:
       - 깨끗하게 풀면 통과한다(표본 4).
       - 대기 중 위반은 100 ms에 실패하고(증거 [100,100]) 본문을 멈춘다. `on fail continue`에서도 흐름은 `stopped_on_watch`다.
       - 빈틈은 판정 불가(관측 공백)다.
       - 무장한 순간에 풀리면 표본이 하나라 판정 불가(표본 부족)다.
     - 엔진은 계약대로 판정했다(`hbs_engine.md` 16.5 L1, 16.7 T2·T3, 5.3).
  4. **G9 (ACC-2.8, 한계 3)** `D:\hbstudio-wt\n1\crates\hbs_cli\tests\streams\watermark.rs`(새 모듈, `streams/mod.rs`에 등록). 감독기 아래에서 실제 `hbs.exe`를 재생 상대로 돌리는 프로세스 시험 둘이다.
     - 대본: `stream_faults` 기준 대화록에서 셋째 step의 메시지(`u2`, `bus.send` 아래) 한 줄만 바꾼다.
       - 워터마크 값을 9 s로 한다.
       - 시계 값을 `sundial`로 하거나 기준 그대로 `adapter`로 둔다.
       - `params` 끝에 이 판이 모르는 멤버 `vendor_hint`(값 `EXAMPLE0001`)를 더한다.
     - 단언:
       - 기록은 기준 기록과 같고 그 `event` 줄만 다르다. 그 줄은 `through` 대신 `through_raw` [9 s, 받은 시계 글]을 지니고, 항목은 모두 원문이다. 기대하는 줄은 기준 줄을 `hbs_wire::record::decode_line`과 `encode_line`으로 다시 쓴 것이다.
       - 워터마크는 세어지지 않는다: `bus.frame`을 보는 `expect`(창 [2 s, 3 s])는 판정 불가(관측 공백) 그대로이고, 그 `through`는 3 s다(9 s가 아니다). 통과도 아니다.
       - 모르는 멤버의 이름과 값은 `run.jsonl`에 없다.
       - 종료 코드, 결과 줄, `hbs:` 줄, 일지가 기준과 같다.
     - 새 기준 대화록이나 기준 기록은 만들지 않았다.
     - 시험 둘: `a_message_level_unknown_member_and_an_unknown_clock_leave_the_watermark_raw_and_uncounted`, `a_message_level_unknown_member_leaves_a_known_clock_s_watermark_raw_and_uncounted`.
  5. **계약 문서(시험 목록만)**
     - `hbs_catalog.md` 19.3: G1 시험 한 줄.
     - `hbs_plan.md` 4.13.6 끝: G2 시험 셋.
     - `hbs_engine.md` 16.19 표: `never` 행.
     - `hbs_cli.md` 21.7 끝: 21.13을 가리키는 한 문장. 새 절 21.13: 대본, 단언, 잡는 변이, 시뮬레이션 실행의 한계.

- 계획과 달라진 곳과 이유:
  1. **G9 "그 워터마크로 판정이 통과하지 않는다"의 꼴.** 이 길에서는 메시지의 워터마크 하나가 판정을 통과로 바꾸는 사례가 서지 않는다. 그래서 단언을 정직한 꼴로 했다: 그 스트림을 보는 줄이 통과가 아니고, 9 s를 `through`로 지니지 않는다.
     - 시뮬레이션 실행에서는 엔진이 `sim.advance`의 답을 모든 구독의 워터마크로 센다(`hbs_wire.md` 17.2 B16 (c), `run.rs`의 `time_reached`).
     - 사건 줄은 엔진 시계가 `je`에 닿은 뒤에만 판정된다(`walk.rs`의 `close_events`).
  2. **G9 메시지의 자리.** `sim.advance` 아래에서는 이런 메시지가 포트를 잃는다. 메시지 수준의 모르는 멤버가 있으면 항목도 워터마크도 원문이라 실행 시계의 순간이 없기 때문이다(21.9의 4, 기존 시험 `a_message_under_an_advance_without_an_instant_of_the_run_clock_loses_the_port`).
     - 그래서 `device.invoke` 아래의 메시지를 썼다. `at`은 지금이다.
     - 셋째 step 메시지는 그 구독의 마지막 메시지라서 `seq`와 `mark_seq`를 고치지 않아도 된다.
     - 전송 필드 이름은 손으로 쓰지 않았다(설계 11장 규칙 5): 값만 바꾸고 모르는 멤버 하나를 더했다.
  3. **G9를 두 꼴로 한 이유.** 한 메시지에 모르는 멤버와 모르는 시계가 다 있으면, 메시지 수준 멤버 규칙의 변이를 모르는 시계 쪽이 가린다. 그래서 `adapter` 꼴을 더했다.
  4. **G2 보충 시험.** 일부만 `예`인 행의 나머지 부분은 실패 fixture가 덮지 않아서 시험 하나를 더했다. 처음 쓴 `needs ramp`는 std `supply@1`에 그룹 `ramp`가 있어 (a)가 아니었다. 그래서 `turbo`로 바꿨다. 제품 결함은 아니다.
  5. **G1.** 16.9절의 글머리 안에서 사례를 넓혔다: 위치마다, `requires_fresh` 목록의 둘째 이름, 그룹 동작. 판정 결함은 없었다.

## 수용 기준별 근거

1. 새 시험마다 변이를 넣어 실패를 보고 되돌렸다. 되돌릴 때 원래 글을 다시 써서 mtime도 갱신했다.
   - G1 `a_twin_without_one_entry...`: `decode.rs` `twin_complete`의 `.chain(verb.confirmed_by.names())`를 빈 반복자로 바꿨다. `[twin.reading.height]` 사례가 진단 0개로 실패했다.
   - G1 `the_cases_hold_every_branch...`: 사례 하나를 `flow`에서 `load`로 바꿨다(사례 하나가 빠진 꼴). 항목 목록이 어긋나 실패했다.
   - G2 `a_check_of_the_profile_column...`: `action.rs`가 `unguarded-not-allowed`를 프로필 없이도 내게 했다. 목록에서 `UnguardedNotAllowed`가 빠져 실패했다.
   - G2 `the_rows_marked_for_a_part...`: `roles.rs`에서 프로필이 없으면 모든 `needs` 그룹이 있는 것으로 보게 했다. `group-missing` (a)가 없어져 실패했다.
   - G2 `a_vendor_action_line...`: `action.rs`가 벤더 줄에 `VendorAction` 힌트를 내게 했다. 실패했다.
   - G3: `judge.rs`에 변이 넷.
     - 실패 갈래에서 `(Kind::Never, true) if inside`를 뺐다: 실패 시험 셋이 실패했다.
     - 그것을 `(Kind::Never, false)`로 바꿨다: 아홉이 모두 실패했다.
     - `count < 2`에서 `Never`를 뺐다: 표본 하나인 시험 둘이 실패했다.
     - `!covered`에서 `Never`를 뺐다: 빈틈 시험 둘이 실패했다.
   - G9: 변이 둘.
     - 엔진 `run.rs`가 `LineThrough::Raw`도 셌다: 두 시험 모두 판정 줄 `through`가 9000000000이 되어 실패했다.
     - 호스트 `intake.rs`가 메시지 수준 멤버가 있어도 아는 시계를 `Understood`로 넘겼다: `adapter` 꼴이 실패했고 `sundial` 꼴은 통과했다(의도대로).
2. 핵심 gate는 통과했다(아래).

## 설계 결정과 이유

- G1: 사례 목록은 손 상수이고, 그 완전성을 두 쪽에서 묶는다.
  - 한쪽은 갈래를 적은 손 상수다.
  - 다른 쪽은 복호한 타입에서 시험이 문서대로 센 항목이다. 복호기의 판정을 쓰지 않는다.
  - 진단 문장은 계약이 아니라서(5.2절) 보지 않는다. 대신 갈래마다 읽기를 따로 둬서 그 갈래만 진단을 낼 수 있다.
- G2: 두 방향을 한 시험이 본다. 칸에 든 검사는 프로필 없이 사라지고, 칸에 없는 검사는 프로필 없이도 그대로 선다. 사라지는 목록을 손 상수와 견주므로 양쪽 변이를 다 잡는다.
- G3: 블록 창을 썼다. 동작 아래 창이면 `ign.close`의 `stimulus_unconfirmed` 주석이 통과 줄에 끼기 때문이다. 감시 시험은 `scopes`의 `watch always`와 같은 꼴이다.
- G9: 기대 기록의 철자는 `hbs_wire`의 것이다. 나머지 줄은 바이트 그대로 견준다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1088 file(s) from 28 dep-info file(s); none under legacy/, every .rs file scanned; 428 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약과 다르게 판정한 곳은 없다. 고친 제품 동작도 없다.
- G9의 셋째 단언은 위의 꼴로 했다. 시뮬레이션 실행에서는 B16 (c) 때문에 더 센 꼴이 서지 않는다. 벤치 대상(계약 32)은 2단계에 없다.
- `hbs_record.md` 19.4의 4는 열린 채로 남았다. 이 꾸러미의 범위 밖이다.

## 의존성과 lock 변경

없음

## 리드에게 요청

1. `hbs_record.md` 19.4의 4를 정한 한계로 닫고, 닫는 계약과 시점을 저장소 문서에 적어 달라. 그 한계를 고정하는 프로세스 시험이 이제 있다(`hbs_cli.md` 21.13).
2. G9의 "통과하지 않는다"를 이 꼴로 받을지 판정해 달라: 그 메시지를 보는 줄이 통과가 아니고 그 워터마크를 지니지 않는다. 근거는 `hbs_cli.md` 21.13 끝에 있다.
3. G1(16.9절)을 ACC-2.2의 판정에 넣을지 정해 달라. acc2-check의 판정 메모가 주도 세션에 맡긴 것이다.

# S3-C4p 보고
- rev: 15 | package: S3-C4p | status: done
- branch: pkg/S3-C4p | commit: 501d28603fd5c7ed978bfe16c94aa2ca30b18a2c | gate: PASS

## 변경 요약

### p

- **커밋.** `501d28603fd5c7ed978bfe16c94aa2ca30b18a2c`. 메시지는 `S3-C4p: 행 p: 계약 25 넓힘(…), hbs_catalog 타입 낱말 문법 공개`이고 귀속 줄로 끝난다.
  - base `9f8b5dc` 바로 다음의 커밋 하나다.
  - 시작 전에 base에 S3-C0(`25df6b5`, `e90cd7a`), S3-CB(`cb70307`), S3-CS(`9f8b5dc`)가 있음을 확인했다.
  - 작업 트리는 깨끗하다.
- **바꾼 경로 19개.** 모두 `scope.txt`의 `path` 안이다.
  - `crates/hbs_plan/src/{lib.rs, form.rs, projection.rs, reach.rs, settings.rs, fixtures/mod.rs, fixtures/stage3.rs}`
  - `crates/hbs_plan/tests/{hbs_plan.rs, stage3/{mod,skeleton,forms,projections,cycles}.rs}`
  - `docs/interfaces/hbs_plan.md`
  - `crates/hbs_catalog/src/{lib.rs, forms.rs}`
  - `crates/hbs_catalog/tests/{hbs_catalog.rs, grammar/mod.rs}`
  - `docs/interfaces/hbs_catalog.md`
  - 매니페스트, lock, 정책, `docs/spec/`, `fixtures/`는 그대로다.

**한 일.**

1. **`hbs_catalog`의 타입 낱말 문법을 공개했다.** 본문이고 표지는 없다(판정 15절의 6).
   - 복호기 메서드였던 `type_word_text`, `quantity_text`, `typed_literal`, `typed_text`, `range_text`를 자유 함수로 옮겼다. 각 함수는 단위 표와 단위 규칙을 인자로 받는다.
   - 복호기는 그 함수에 자기 `unit-foreign` 규칙을 넘겨 부른다. 동작은 그대로다.
   - 그 위에 공개 함수 셋을 두었다: `read_type_word(text, units)`, `read_typed_value(&TreeKind, &ValueType, units)`, `read_typed_range(text, &ValueType, units)`. 오류는 `CatalogKind`뿐이고 글이 없다.
   - `unit-foreign`은 타입 파일의 규칙이라 공개 함수에 없다.
   - 문서: `hbs_catalog.md` 27절(새). 2절의 한 문장("인자 타입 낱말에는 공개 철자 함수가 없다")은 공개로 거짓이 되어 27절을 가리키게 고쳤다.
2. **`hbs_plan` 골격 넷(계약 25 넓힘).**
   - 함수 다섯: `form`(폼 값), `project`(투영), `reached_pack_groups`(닿는 팩 그룹 파일), `check_device`와 `check_target`(`settings`·`target` 검사).
   - 본문은 모두 제 오류 열거의 `NotInThisStage`를 답한다.
   - 열거마다 본문 뒤에도 남는 진짜 갈래가 있다: `FormError::{FileUnknown, LineUnknown}`, `ProjectionError::FileUnknown`, `ReachError::OfferedTwice`, `SettingsError::NameTwice`.
   - 폼 값의 벤더 고유 칸은 `Form::vendor_specific`이다.
3. **`hbs_plan.md` 18절(새).**
   - 18.1 근거, 18.2 표면.
   - 18.3~18.6: 네 몫마다 입력, 답, 규칙, 보장, 가정 금지, 사례 표.
   - 18.7 표지와 본문 꾸러미, 18.8 손 값.
   - 18.9 계획의 글자보다 더 정한 것 19개, 18.10 열린 것 7개, 18.11 시험.
   - 같은 문서의 머리 "상태", 11절, 12.2절 표를 한 줄씩 고쳤다.
4. **손 값(`hbs_plan::fixtures`, 18.8절).**
   - 폼 값 F1~F10: `form_suite_set`, `form_suite_set_without_profile`, `form_unbound_set`, `form_unknown_argument`, `form_flash_load`, `form_boot_reset`, `form_cycle_call`, `form_cycle_start`, `form_unresolved_verb`, `form_vendor_action`. 벤더 동작의 글은 `TEXT_FORM_VENDOR`와 `document_form_vendor`다.
   - 투영 둘: P1 `projection_suite`, P2 `projection_s3_cycle`.
   - 큰 반복 C1(판정 15절의 5): `plan_many_cycles`, `runnable_many_cycles`, `TEXT_MANY_CYCLES`, `document_many_cycles`, `digest_many_cycles`.
5. **시험.**
   - `hbs_plan`의 `tests/stage3/`에 18개:
     - `skeleton`: 표지.
     - `forms`: 줄과 토큰, std 0.3.0의 선언과 그룹 정의, 프로필의 묶음, 칸 모두, 지금의 결합이 벤더 줄을 `unresolved`로 둠, LF.
     - `projections`: 줄, 손 계획 `plan_suite`·`plan_s3_cycle`과 차례·값이 같음, 레인, 건너뜀, 부분·표식·닻·모름의 이유 모두.
     - `cycles`: `build`의 답과 같음, 돌 수 있음, 노드 하나, LF.
   - `hbs_catalog`의 `tests/grammar/`에 7개:
     - 표마다의 값, 실패의 종류, 다른 팩의 단위, 범위.
     - 같은 `type`, `default`, `range`를 쓴 타입 파일 사례 32개를 복호기에 대 공개 함수와 같은 답을 내는지 본다.

**정한 표면의 이름.** G 행 a1·c2와 물결 꾸러미가 부른다.

- 폼 값:
  - `form`과 `FormAnswer { NotACommand, Unresolved { line, arguments }, Resolved(Form) }`.
  - `Form { line, command, vendor_specific, fields, extra }`, `FormCommand { Action, Call, Start }`.
  - `FormField { name, value_type, units, required, primary, default, range, limit, written }`.
  - `FieldLimit { Bound(Box<EffectiveLimit>), Unbound, NoProfile, AtCall }`, `WrittenArgument { name, value }`, `FormError`.
- 투영:
  - `project(plan, file)`, `Projection { file, setup, teardown, tests }`, `TestProjection`.
  - `Projected { step, source, kind }`, `ProjectedKind`(13 갈래, `#[non_exhaustive]`).
  - `ProjectedAction`, `ProjectedStart`, `Lane { Stopped, Held }`, `ProjectedCall`, `ProjectedWindow`, `ProjectedMark`, `MarkMode`.
  - `Length { Known, Unknown }`, `LengthUnknown { Action, Until, Slot }`, `Count`, `ProjectionError`.
- 닿는 팩 그룹 파일: `reached_pack_groups(scripts, registry, offered)`, `OfferedGroup { script, ids }`, `ReachedGroups { files, groups }`, `ReachError`.
- 검사: `check_device`, `check_target`, `DriverSchema { transports, settings, target }`, `DeviceCheck`, `TransportCheck`, `TableCheck`, `KeyCheck`, `KeyState`, `ValueRefusal`, `SchemaPart`, `UnknownKey`, `SettingsError`.
- `hbs_catalog`: `read_type_word`, `read_typed_value`, `read_typed_range`.

**단계 표지의 자리와 없앨 꾸러미(18.7절).**
- 함수 다섯의 `NotInThisStage`는 S3-N9p가 없앤다. `settings`·`target` 검사의 본문도 S3-N9p다(판정 8절의 1).
- `vendor_specific`을 채우는 것은 S3-N9d다.
- `hbs_catalog`에는 표지가 없다.

**손 값마다 사례 표의 행.** 18.8절의 표가 적는다: F1~F10은 18.3절, P1·P2는 18.4절, C1은 18.8절의 행이다.

**계획과 달라진 곳과 이유.**
- **투영의 단위.** 테스트 하나가 아니라 시험 파일 하나(파일 범위)다: `project(plan, file)`.
  - 파일 `setup`·`teardown`의 줄도 카드가 되어야 하고, views의 `DocumentAnalysis`에는 `projection`이 하나다.
  - 그래서 테스트마다의 값(`TestProjection`)은 그 안에 둔다.
- **폼의 한계 칸은 `EffectiveLimit`의 꼴이다.**
  - 3단계 폼 입력에는 정격이 없다(추측 금지 5는 열림).
  - 정격이 들어도 꼴이 바뀌지 않게 `intersect`의 답의 꼴을 골랐다.
  - 묶음만이면 `max_from`·`min_from`이 `Limit`이고 `rating_min`이 없다.
- **`FieldLimit::AtCall`을 더했다.** 그룹 정의 안의 줄은 역할이 부르는 쪽의 것이라 한 묶음을 지을 수 없다(4.10절의 2).
- **큰 갈래 둘을 `Box`에 담았다.** `FieldLimit::Bound`와 `ValueRefusal::OutOfRange { range }`다. clippy `large_enum_variant`를 `allow` 없이 지나려는 것이다.
- **`hbs_catalog.md`는 27절 밖의 한 문장(2절)도 고쳤다.** 위의 1에 적은 대로다.

**읽은 옛 원천.** 없음. 행 p에는 지시서가 든 옛 원천이 없다.

## 수용 기준별 근거

이 꾸러미는 행 p만 한다: 공통 1~3과 행 p의 7~10이다.

| 기준 | 근거 |
|---|---|
| 공통 1 | 커밋 하나이고 골격이 컴파일된다. `NotInThisStage`는 18.7절이 이름으로 적은 다섯 함수의 열거 넷에만 있고, 18.7절과 11절이 그것을 없앨 S3-N9p를 적는다. 이 커밋의 트리에서 핵심 gate가 PASS다 |
| 공통 2 | 시험 기대값은 바뀌지 않았다. gate가 `crate` 항목 `hbs_plan`, `hbs_catalog`, `hbs_bench`, `hbs_files`, `hbs_engine`, `hbs_cli`의 시험을 모두 통과시켰다. 더한 것은 새 모듈을 잇는 `mod stage3`, `mod grammar` 줄뿐이다. 복호기는 같은 본문을 옮겨 부르므로 `hbs_catalog`의 기존 시험 230개(새 `grammar` 7개를 빼고)가 그대로 선다. `fixtures/` 아래는 바뀌지 않았다 |
| 공통 3 | gate `paths` 단계가 바뀐 경로 19개를 모두 허가했다. 매니페스트, lock, 정책, `docs/spec/`은 그대로다 |
| 7 | 아래 표 |
| 8 | 다섯 함수가 컴파일되고 단계 표지를 답한다. 폼 값에 `vendor_specific`이 있다. 18.3절 규칙 7이 그 칸의 원천(S3-C3a d), 채울 꾸러미(S3-N9d), "그 전에는 참인 폼 값이 생기지 않는다"를 적는다. `tests/stage3/skeleton.rs`가 표지를 본다. `forms::the_vendor_action_line_does_not_resolve_in_stage_3`이 지금의 결합이 벤더 줄을 `unresolved`(범위 `acme.blink`)로 두는 것을 본다 |
| 9 | 아래 표 |
| 10 | `forms::the_fields_are_the_declarations_they_stand_for`가 손 값의 std 선언을 `std_registry()`(std 0.3.0)와 칸마다 견준다: `set`, `load`, `reset`, 스트림 `log`의 이름, 타입, 필수, 맨 앞, 기본값, 범위, 한계 종류, 단위. 그룹은 `hbs_catalog::group_command`와 견준다 |

**기준 7.** `hbs_plan.md`의 네 절이 몫마다 표면(18.2), 입력(값만, 파일을 읽지 않는다), 답, 규칙, 보장, 가정 금지, 사례 표, 근거(18.1), 본문 꾸러미(18.7)를 적는다.

| 몫 | 절 | 기준이 요구한 것과 그것을 적은 곳 |
|---|---|---|
| 폼 값 | 18.3 | 칸(이름, 타입, 단위, 열거): 규칙 3. 좁힌 범위와 그 출처(T-7, `min_from`): 규칙 4. 범위와 한계를 합치지 않음: 규칙 5. 지금 인자, `설정 안 함`, 기본값의 출처: 규칙 6. 풀리지 않은 줄: 규칙 2. 벤더 고유 칸: 규칙 7 |
| 투영 | 18.4 | 동작 순서, 대기, 창의 지연·길이·닻, `always`·`never`·`for`, 레인, 접는 상자, 반복 값과 회차, 모르는 길이(0이 아님), 펼치지 않음, 측정이 아님 |
| 닿는 팩 그룹 파일 | 18.5 | 규칙 1~6은 `hbs_cli`의 `reach`·`called`와 같다. 사례 R2의 답이 `a_plan_input_holds_the_command_files_its_calls_reach_and_no_other`의 기대와 같다 |
| `settings`·`target` 검사 | 18.6 | 규칙 1~9와 사례 S1~S17: 기본값으로 채우고 쓴 값과 구별(S2), 기본값 없는 빠진 키(S3), 모르는 키(S4), 받지 않는 값(S5, S6, S8), 전송(S9, S10), 스키마를 받지 못함은 통과가 아님(S11) |

**기준 9.**
- 손 값마다 문서 주석이 사례 표의 행(F1~F10, P1, P2, C1)을 적는다.
- 줄 id와 범위는 12.2절의 방식대로 `line_id`와 `token`으로 찾는다.
- 손 값을 돌려 시험 파일의 줄과 맞는지 보는 시험: `forms::every_form_value_points_at_its_line_and_its_tokens`, `projections::every_part_points_at_its_line`.
- 값들이 칸을 모두 한 번 이상 지니는지 보는 시험: `forms::the_values_hold_every_field_of_a_form`, `projections::the_projections_hold_every_part_and_mark`.
- 벤더 고유가 참인 값(F10)은 판정 8절의 1대로 두었다.

**변이로 확인한 것.** `target\s3c4p\mutants\`에 백업을 두고 바꾼 뒤 되돌렸다.
- `read_type_word`가 좁은 자리(`TypePlace::Other`)로 읽게 했다. `grammar`의 시험 넷이 실패했다(복호기와 견주는 시험 포함).
- P1의 창 지연을 200 ms에서 300 ms로 바꾸었다. `projections::the_parts_are_the_plans_lines_with_the_plans_values`가 실패했다.
- F1의 전압 단위에서 `kV`를 빼고, F10의 `vendor_specific`을 거짓으로 했다. `forms::the_fields_are_the_declarations_they_stand_for`와 `forms::the_values_hold_every_field_of_a_form`이 실패했다.
- **첫 gate 실행의 실패.** 첫 실행은 `tests` 단계에서 실패했다. 변이를 되돌릴 때 `Copy-Item`이 파일의 옛 수정 시각을 남겨, cargo가 변이로 지은 결과를 그대로 썼기 때문이다. 두 파일을 `touch`한 뒤 다시 돌린 gate가 PASS다.

## 설계 결정과 이유

`hbs_plan.md` 18.9절의 19개가 전부다. 요지:
- 단계 표지는 함수마다 제 오류 열거에 진짜 갈래와 함께 둔다(`CompareError`의 전례).
- 폼의 답은 셋이고, 풀리지 않은 줄은 원문 인자만 싣는다.
- 인자 줄, 창, 판정 줄은 `NotACommand`다.
- 선언된 범위와 한계를 합치지 않는다.
- 칸을 채우지 않는 쓴 인자는 `extra`에 남는다.
- 동작의 길이는 언제나 `Unknown(Action)`이고 `timing`·`typical`은 싣지 않는다.
- `wait until`은 자기 길이 `Unknown(Until)`과 `timeout`을 함께 지닌다. 상자에는 합친 길이가 없다.
- 레인은 4.13절의 차례에서 첫 `stop` 줄에서 끝나고, 없으면 `Held`다.
- 두 파일이 한 id를 주면 `OfferedTwice`다(FB-8).
- 검사:
  - 키마다 상태를 답한다.
  - 스키마 글은 `type`, `range`, `default`의 차례로 읽는다.
  - 채운 기본값은 범위에 대 보지 않는다.
  - 끝과 견줄 수 없는 값은 범위 밖이다.
  - 통과의 깃발은 없다.
- `TargetInvalid`를 쓰지 않는다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S3-C4p\scope.txt base=9f8b5dccfdee9df215699027d73c713c639a03de; 19 changed path(s)
[gate] Paths: 19 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 374 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 614 include_str!/include_bytes! call(s) in 18 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1619 files outside legacy/ (1617 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 40 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Selection: owners of changed files [hbs_catalog, hbs_plan]; crate entries [hbs_plan, hbs_catalog, hbs_bench, hbs_files, hbs_engine, hbs_cli]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md)]; unresolved readers []
[gate] Compiled sources: 1208 file(s) from 31 dep-info file(s); none under legacy/, every .rs file scanned; 413 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

**추측 금지에서 만난 것.**
1. **문법과 본문.** 판정 8절의 1과 15절의 6이 정했다. 문법은 `hbs_catalog`에 공개했고, 검사의 본문은 S3-N9p, 부르는 쪽은 S3-N6과 S3-ON이다.
2. **`TargetInvalid`.** 쓰지 않는다(18.6절 규칙 9). 그 갈래와 `hbs_bench.md` 20절 표의 행, 26.2절과 31.8절의 문장은 S3-C3a 행 d가 없앤다.
3. **빈 `transports`.** 판정의 글자대로 모든 주소를 거부한다(사례 S10, 18.10절의 4). `desk3`의 `relay1`은 맞다 틀리다로 단언하지 않았다(사례 S17).
4. **풀리지 않은 명령 줄.** `FormAnswer::Unresolved`가 원문 인자만 실어 두 문장을 함께 지킨다.
5. **폼의 정격.** 3단계 입력에 없다. 선택지는 18.10절의 1에 있다.
6. **벤더 고유 손 값.** 판정 8절의 1대로 F10을 두었다. 선언의 꼴을 짓지 않으려고 매개변수가 없다. 3단계 입력의 답이 아니라는 것을 문서의 F21 행과 시험이 적는다.
7. **투영의 길이.** 동작의 길이는 모름이고 `timing`·`typical`은 싣지 않는다. 선택지는 18.10절의 2에 있다.
8. **8~10.** 행 t와 d의 것이라 해당이 없다.
9. **11(새 낱말).** 상태 문구를 새로 짓지 않았다.
10. **12(범위 밖의 깨짐).** 하류는 깨지지 않았고 범위 밖은 고치지 않았다.

**남은 것.**
- 본문: S3-N9p.
- 벤더 고유 칸 채우기: S3-N9d.
- `hbs_cli`의 고르기를 이 함수로 바꾸기: S3-N6.
- 앱의 채택: S3-CGd d1, S3-GW2.
- 손 값이 없는 사례 표의 행(F11~F21, P3~P7, R1~R10, S1~S17)은 S3-N9p가 시험으로 쓴다.
- `digest_many_cycles()`는 그 글의 SHA-256을 제품 밖에서 손으로 셈한 값이다. `hbs_plan`은 다이제스트를 셈하지 않으므로 이 값을 견주는 시험이 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **18.10절의 1(폼의 정격).** (a) 정격 없음(지금의 읽기), (b) 쌍둥이의 정격, (c) 끝점의 정격 가운데 하나를 골라 주기. (b)나 (c)면 `form`의 입력이 넓어지므로 G 행 a1 앞에 정하는 것이 좋다.
2. **18.10절의 2(`timing`·`typical`).** 투영의 동작에 그 선언을 더할지(모양 바뀜), 레지스트리에서 읽게 둘지. `blocks`의 `timed_by`를 길이의 위 끝으로 읽을지도.
3. **18.10절의 3(설정 값의 글 꼴).** 문법상 `text` 타입의 값은 `"…"`이다. 그래서 설계 14장 `ecu_a`의 `cpu = "EXAMPLE-MCU"`는 드라이버 스키마가 `cpu`를 `text`로 선언하면 `Refused`가 된다. (a) 설계 14장을 고친다(이 꾸러미의 읽기), (b) 설정 자리에서는 TOML 문자열을 그대로 글로 읽는 규칙을 문법에 더한다(`hbs_catalog`의 계약 변경). 둘 가운데 정해 주기.
4. **S3-C3a 행 d의 지시서에 `TargetInvalid` 없애기를 적어 주기**(판정 15절의 6).
5. **`hbs_catalog.md` 2절의 한 문장을 27절 밖에서 고친 것을 받아 주기.**
6. **S3-N9p의 지시서에 적을 것.**
   - 사례 표의 행을 시험으로 쓴다.
   - `tests/stage3/skeleton.rs`와 표지 갈래 넷을 없앤다.
   - 폼의 한계와 검사의 범위 견줌은 결합의 기존 규칙(4.3절, `range-exceeded`)을 부르고 다시 쓰지 않는다.
   - 문법은 `hbs_catalog::read_*`만 쓴다.
   - `project(&plan_suite(), 0) == projection_suite()` 같은 손 값과의 견줌을 둔다.
7. **S3-N6의 지시서에 적을 것.**
   - 적재기의 `GroupFile`(스크립트와 id들)이 `OfferedGroup`에 그대로 맞는다.
   - `ReachedGroups::groups`의 번호를 계획 입력의 파일 번호로 바꿔 `pack_groups`에 준다.
   - 기대는 그대로다.
8. **G 행 a1에 알릴 것.**
   - `Projection`은 시험 파일 하나(`project(plan, 0)`)의 값이라 `DocumentAnalysis::projection` 하나에 맞는다.
   - F10의 원천을 G 시험이 단언하지 않게 한다.
9. **18.10절의 4~7을 수락할 때 함께 봐 주기.** 빈 `transports`, `desk3`의 `relay1`, 그룹 안 줄의 `AtCall`, F10의 원천이다.

Files:
- `D:\hbstudio-wt\n2\docs\interfaces\hbs_plan.md` (18절)
- `D:\hbstudio-wt\n2\docs\interfaces\hbs_catalog.md` (27절)
- `D:\hbstudio-wt\n2\crates\hbs_plan\src\form.rs`
- `D:\hbstudio-wt\n2\crates\hbs_plan\src\projection.rs`
- `D:\hbstudio-wt\n2\crates\hbs_plan\src\reach.rs`
- `D:\hbstudio-wt\n2\crates\hbs_plan\src\settings.rs`
- `D:\hbstudio-wt\n2\crates\hbs_plan\src\fixtures\stage3.rs`
- `D:\hbstudio-wt\n2\crates\hbs_catalog\src\forms.rs`
- 시험 폴더: `D:\hbstudio-wt\n2\crates\hbs_plan\tests\stage3`, `D:\hbstudio-wt\n2\crates\hbs_catalog\tests\grammar`
- gate 기록: `D:\hbstudio-wt\n2\target\s3c4p\gate2.log`

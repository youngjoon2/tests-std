# REV-CSV1 보고
- rev: 24 | package: REV-CSV1 | status: done
- branch: pkg/REV-CSV1 | commit: 195ef2dfc547708c2ecbaa333db66b148e390745 | gate: PASS

## 변경 요약
- **R-01 머리 `Timeout`.** `hbs_plan::scenario_csv::cells`가 머리 줄로 `HEADER`와, 그 `WindowTime` 자리에 `Timeout`을 쓴 줄을 받는다. 두 시간 머리가 함께 있으면(일곱 열이든 여섯 열이든) 머리 줄의 형식 오류이고, 세부는 `WindowTime and Timeout together` / `WindowTime과 Timeout을 함께 씀`이다. 새 공개 표면은 `TimeHeader { WindowTime, Timeout }`과 `time_header(&TextDocument)`다. `hbs convert`는 `Timeout` 머리의 CSV로 파일을 만들면 `<CSV> · 머리 Timeout을 WindowTime으로 읽음` 한 줄을 `out`에 쓴다. 초안이면 요약 줄 앞이고, 끝 코드는 바뀌지 않는다. `.hbt` 바이트에는 표지를 넣지 않았다.
- **R-02 번호.** `TC#`와 `Sequence`는 `0`, 앞자리 0이 없는 10진 수, `0x`와 16진 숫자(`u32` 안)다. 값이 같으면 같은 번호다(`1`과 `0x1`은 한 슬롯). `.hbt`는 10진 제목을 쓴다(`test 0`, `step 0`). 거꾸로 변환의 `ascending`도 제목 `0`을 받는다. 음수, 부호, `0X`, 숫자 없는 `0x`, 10진 앞자리 0, `u32` 밖은 그대로 거부한다.
- **R-03 대응표 판 3의 `[roles]`(DRAFT-REV 1절).**
  - `hbs_catalog::decode_csv_map`이 `version = 3`과 뿌리 표 `[roles]`를 읽는다. 판 1·2는 `[roles]`를 받지 않는다.
  - 표는 그 파일의 `param:` 명령에 `CsvRole::Spelled(key, CsvRoles)`로 실린다(`Arc`로 함께 씀). 표가 없거나 비면 지금처럼 `Parameter`다.
  - 선언 오류의 원인 낱말은 `roles`, `roles (1:1)`(한 역할에 두 철자, 사슬)이다.
  - 앞 방향(`spelled_role`): 표의 철자면 그 역할, 아니면 이름 규칙에 맞을 때만 그 철자 그대로다. 둘 다 아니면 `Params`이고 세부는 `<키>=<철자> · not a role name and not in [roles]`다.
  - 한 변환에서 한 역할은 한 철자에서만 온다(`Spellings`). 어기면 `Conflict`이고 세부는 `<역할> · <앞> / <뒤>`다. 거꾸로는 표의 철자를 쓴다.
- **R-07 다른 팩의 타입(DRAFT-REV 2절).**
  - `CsvCommands::from_maps`가 항목의 타입을 레지스트리의 타입 전체에서 찾는다.
  - 없는 타입은 그 팩에 발견 `csv-map.toml · <첫 이름> · 타입 <id>을 주는 선택된 팩 없음`(`csv_unprovided`)으로 남는다. 항목은 색인에 남고 `errors`에는 들지 않는다. 변환에서는 `values::member`가 그 항목의 행만 `Declaration`으로 거부한다(초안에서는 `declaration`).
  - 색인은 항목마다 대응표의 팩(`CsvOrigin`)을 지닌다. 충돌 세부가 팩을 든다: 앞 방향은 `<별칭> · alpha 1.0.0, beta 1.0.0`, 거꾸로는 `<멤버> · …`다.
  - `Registry::csv_maps()`(`CsvMapSummary`)를 써서 `hbs pack list`가 대응표가 있는 선택된 팩의 줄 아래에 `  대응표: 명령 <n>개 · 바깥 타입: can@1(std)`를 쓴다. 주는 팩이 없으면 `(선택된 팩 없음)`이다.
  - 앞의 `제공자 또는 철자 없음`(변환 전체 거부)은 없앴다.
- **문서.**
  - ADR 0066(+ `docs/adr/README.md` 색인)
  - `scenario-csv.md`: 새 절 「외부 CSV의 관례와 대응표 판 3」과 앞 절들의 「뒤에 바뀜」 표시
  - `hbs_catalog.md`, `hbs_plan.md`, `hbs_cli.md`(22.6, 23)
  - `functional-spec.md`(FS-EDT-14, 15), 설명서(CSV 형식, 거부 표, 판 3 절, `hbs convert`, `pack list`)
  - `fixtures/README.md`, 코드 지도(`pure.md`, `io.md`, `README.md`)
- **손 fixture.** `fixtures/s7/csv/external/`
  - `facts.md` 부록 A.2의 CSV 넷(`a2_header_only`, `b_zero_number`, `c_hyphen_name`, `e_split_slot`)을 바이트 그대로 옮겼다.
  - 타입 없는 팩의 판 3 대응표 `maponly-map.toml`(std `can@1`, `"BUS-A" = "BUS_A"`).
  - 기대 `.hbt` 넷: `e`의 엄격한 결과, 나머지 셋의 초안.

## 수용 기준별 근거
- **`a2_header_only.csv`와 `b_zero_number.csv`가 거부되지 않고 다음 단계로 간다.** `hbs_cli` `tests/convert`의 `external_csv_conventions_and_a_map_of_another_pack_s_type_convert`가 본다. 머리·번호의 형식 오류가 아니라 슬롯 규칙에 닿는다. 엄격한 변환은 `2 · 변환할 수 없음(관측 시각 불일치: 슬롯 0 / 0 · 10 ms)`이다(동작만 있는 10 ms 창, R-04는 SLOT-* 몫). 초안은 손 `.hbt`와 바이트가 같다(`test 0`, `step 0`, `uses can BUS_A`, `unconverted timing`). `a2`는 별칭 줄을 내고 다른 CSV는 내지 않는다. 시간이 맞는 경우의 실제 변환은 `hbs_plan` `tests/csv_external`의 `the_header_timeout_reads_as_the_time_column`(같은 바이트, 시간 셀 `wait 40 ms`)과 `zero_and_hexadecimal_numbers_are_plain_numbers`(양방향, 계획이 `test 0`을 진단 없이 지음)가 본다.
- **`Timeout`과 `WindowTime`을 함께 쓰면 거부, 음수 번호도 거부.** 같은 두 시험(일곱 열과 여섯 열 머리, `-1`, `+1`, `00`, `01`, `0X1`, `0x`, `0x1g`, `u32` 밖)과 `cells`의 단위 시험 `only_the_documented_headers_and_unambiguous_spellings_convert`가 본다.
- **기존 손 fixture와 엄격한 변환의 바이트는 그대로.** 기존 `tests/scenario_csv`와 `tests/csv_draft`(속성 시험 포함)가 고치지 않은 채 통과한다. 기존 손 fixture 파일도 바꾸지 않았다.
- **DRAFT-REV 1절의 수용 기준.**
  - `c_hyphen_name.csv`가 판 3 표로 `uses can BUS_A`가 된다(CLI 시험. 행은 같은 10 ms 창의 `timing`). `BUS_A.send …`는 손 레지스트리의 0 ms 판으로 본다(`the_roles_table_reads_spellings_both_ways`).
  - 표 없이는 매개변수 오류이고 세부가 철자를 든다. 한 파일에 두 철자가 함께 나오면 대응 충돌이다.
  - 거꾸로 변환이 표의 철자를 쓴다.
  - 원인 낱말마다의 시험은 `hbs_catalog` `tests/csv_map`의 `version_3_takes_a_roles_table_for_its_param_roles`다.
- **DRAFT-REV 2절의 수용 기준.**
  - A.3(대응표만 가진 팩, `can@1`)에서 `e_split_slot.csv`가 `uses can BUS_A/BUS_B`로 바뀐다(CLI 시험, 손 `.hbt`).
  - 없는 타입의 항목은 그 행만 `Declaration`이고, 초안에서 다른 행은 바뀐다(`a_map_entry_names_a_type_of_any_selected_pack`, 없는 이름과 다른 major 모두).
  - 두 팩이 같은 별칭을 선언하면 두 팩을 든 대응 충돌이다(`an_alias_of_two_packs_is_a_conflict_that_names_both`).
  - 팩 목록이 바깥 타입과 공급 팩을 보인다(CLI 시험의 `pack_list` 줄, `csv_maps` 요약).
- **계약·설명서·기능 사양서와 gate.** 고쳤고, 핵심 gate는 PASS다.

## 설계 결정과 이유
- **별칭의 표시는 `.hbt` 바이트가 아니라 변환 보고(CLI 한 줄)와 `time_header` API로 했다.** 주석 줄을 넣으면 거꾸로 변환에서 붙을 줄 없는 주석이 되어 거부된다. 또 「엄격한 결과 = 초안 바이트」(ADR 0056)가 깨진다. 앱 가져오기 화면의 표시는 G 차선(CSVD-G)이 이 API로 하면 된다.
- **번호 철자.** 16진 앞자리 0(`0x01`)과 대소문자 16진 숫자는 받는다. `0X`와 10진 앞자리 0은 사실 자료에 없어 거부한다.
- **표를 싣는 자리.** `CsvCommand`·`CsvMapFile`의 필드를 늘리지 않고 `CsvRole`에 변형 `Spelled`를 더했다. 범위 밖 gpui 크레이트(`hbs_workspace` 시험)가 그 두 구조체를 리터럴로 짓기 때문이다. N 차선에서 그 크레이트를 짓지 않고도 깨지 않으려는 것이다.
- **팩 정보는 색인의 평행 벡터(`origins`)에 둔다.** 같은 까닭이다. fixture `from_entries`는 origin을 받는다(`example 0.1.0`, 프로젝트 자리).
- **「추정」 확인.** `Effect::of`는 `registry.type_by_id`만 읽고 항목의 팩을 보지 않는다(확인함, ADR 0066 근거에 적음). DRAFT와 다른 사실은 없었다.
- **철자 추적은 `fixed:` 역할에 적용하지 않는다(`param:` 칸만).** 다시 변환은 그 슬롯의 행만 본다. 문서에 CSV 철자가 남지 않기 때문이다(ADR 0066 결과에 「안고 가는 것」으로 적음).
- **충돌 세부는 항목마다의 팩 `id 판`을 색인 차례로 든다.** 같은 팩의 중복도 그대로 둘 다 적는다.
- **`values::member`가 없는 타입을 `Declaration`으로 바꾼다.** 앞에는 없는 이름이 `Unresolved`, 다른 major가 `Conflict`였다. 그런 항목은 앞에 색인에 들지 않아 손 레지스트리에서만 닿았고, 기존 시험은 그대로 통과했다.
- **대응표 판 오류 글이 바뀌었다.** 판 3이 생겨 `Expected version 1, 2 or 3 and known root keys`가 되었다. 기존 시험 한 줄(판 3을 거부하던 것)을 판 4로 바꿨다.
- 처음 gate에서 시험 이름의 `window_time`이 금지 낱말 훑기에 걸려 이름을 `the_header_timeout_reads_as_the_time_column`으로 바꿨다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1893 file(s) from 28 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 617 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 하지 않은 것(brief대로): R-04·R-05·R-06(슬롯 시간), 설계안 A(복수 기대), `observe = "absent"`, F-1·F-3, 팩 관리자 화면의 공급자 표시(CSVD-G). 이들은 지금처럼 거부한다.
- 앱의 가져오기 화면(G 차선)은 아직 별칭 사실을 보이지 않는다. API `time_header`는 준비되어 있다.
- `CsvRole`에 변형을 더했다. 범위 밖 크레이트에 `CsvRole`의 완전 매치는 없다(확인함: `hbs_workspace` 시험은 `Parameter`를 지을 뿐이다). 다만 핵심 gate는 gpui 크레이트를 짓지 않았으므로, 병합 전 전체 gate로 확인하기를 권한다.

## 의존성과 lock 변경
없음

## 리드에게 요청
- 병합 전에 전체 gate를 돌려 주십시오(위의 공개 표면 더함 때문).

REPORT REV-CSV1 195ef2dfc547708c2ecbaa333db66b148e390745 gate=PASS

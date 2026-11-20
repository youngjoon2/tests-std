# S2-C2 보고
- rev: 14 | package: S2-C2 | status: done
- branch: pkg/S2-C2 | commit: 55512b0f2d2b473275b0ef0f4df4d143b17aca83 | gate: PASS

## 변경 요약

행 d1~f의 소절은 각 행의 마지막 메시지로 주도 세션에 갔다. 이 글에는 없다. 아래 "수용 기준별 근거"는 꾸러미 전체(행 d1~g)를 대조한다.

### 행 g

- **커밋**
  - `55512b0f2d2b473275b0ef0f4df4d143b17aca83`
  - 메시지: `S2-C2: 행 g (계약 30: demo 팩의 파일과 모델 fixture, 계약 29의 시나리오 글, 그 스크립트 fixture)`
  - 바로 앞 커밋은 행 f의 `e3853af`다. 작업 트리는 깨끗하다.

- **한 일**
  - **계약 30의 파일.** `D:\hbstudio-wt\n1\fixtures\s2\demo\` 아래에 썼고 `runs/`, `transcripts/`는 건드리지 않았다.
    - 프로젝트 파일 `hbstudio.toml`
    - 팩 `demo`(`.hbstudio/packs/demo/`): `pack.toml`, `types/fan.type.toml`, 그룹 파일 `commands/fan.hbt`
    - 프로필 `duts/rig_a.dut.toml`, 모델 `duts/rig_a.sim.toml`
    - 시나리오 파일 `tests/fan.hbt`(`demo_fan`), `tests/fan_limit.hbt`(`demo_fan_limit`)
    - 부록 B D-5.1의 내용을 계약 23, 24, 26 문서의 키로 옮겼다.
  - **계약 29의 시나리오 글.** `D:\hbstudio-wt\n1\fixtures\s2\example\tests\` 아래의 넷이다.
    - `suite.hbt`: 계획 1.3절이 요구하는 꼴을 모두 담는다.
    - `stream_faults.hbt`: 재생 상대의 입력이다. 부록 C 1절의 잘못 하나에 step 하나를 두었다.
    - `pair_a.hbt`, `pair_b.hbt`: 파일 둘의 실행이고, `--tag pair`가 테스트 하나를 뺀다.
  - **다이제스트 파일.**
    - `fixtures/s2/digests/demo.txt`: 데모 파일 여덟의 다이제스트와, 해시한 글과 함께 팩 `demo`의 팩 다이제스트, 데모 프로젝트의 레지스트리 내용 다이제스트를 담는다.
    - `scenarios.txt`: 시나리오 글 넷의 다이제스트다.
    - 값은 `sha256sum`과 `Get-FileHash`로 따로 계산했고 같았다.
  - **fixture**
    - `hbs_catalog`의 새 파일 `D:\hbstudio-wt\n1\crates\hbs_catalog\src\fixtures\demo.rs`
      - 글: `TEXT_DEMO_FAN_TYPE`, `TEXT_DIGESTS_DEMO`
      - 값: `demo_fan_v1()`, `units_demo()`, `demo_spin_up()`, `demo_pack_entry()`, `registry_demo()`, `demo_snapshot()`
      - 다이제스트: `digest_demo_fan_type`, `digest_demo_pack`, `digest_demo_registry`
    - `hbs_bench`의 새 파일 `D:\hbstudio-wt\n1\crates\hbs_bench\src\fixtures\demo.rs`
      - 파일 넷의 글과 다이제스트
      - 값: `project_demo()`, `manifest_demo()`, `dut_rig_a()`, `sim_rig_a()`
    - `hbs_script`의 새 파일 `D:\hbstudio-wt\n1\crates\hbs_script\src\fixtures\scenarios.rs`
      - 시나리오 글 넷과 데모 `.hbt` 셋에 대해: 글, `document_<id>()`, `script_<id>()`, `digest_<id>()`
      - 다이제스트 파일의 글 `TEXT_DIGESTS_SCENARIOS`
    - `hbs_files::fixtures::demo_project()`
  - **새 시험 모듈**
    - `hbs_script/tests/s2_scenarios`
    - `hbs_catalog/tests/demo_pack`
    - `hbs_bench/tests/demo_project`
    - `hbs_files/tests/demo_files`
    - `hbs_files/tests/fixture_files`에 `scenarios.txt`의 시험 하나
  - **고친 기존 시험**
    - `hbs_catalog/tests/std_types`: 규칙 검사 넷이 데모 타입에도 돈다. `hbs_catalog.md` 16.9절이 그렇게 적었다.
    - `hbs_catalog/tests/std_files`: 표 구조 검사를 함수 `check_type_file`로 꺼냈다. 데모 타입 파일에도 쓰고, `title`, `help`, `[unit.*]`도 파일과 견준다.
    - `hbs_files/tests/registry_digests`: 블록 읽기를 `support::digest_blocks`로 옮겼다. `demo.txt`도 같은 함수로 읽는다.
  - **설명 문서**
    - 새 문서 `D:\hbstudio-wt\n1\docs\interfaces\demo-pack.md`
    - `hbs_record.md`에 16절을 새로 두었다. 계약 29의 시나리오 글의 파일, 다이제스트, fixture, 시나리오마다 줄별 기대 경과를 적는다.
    - `hbs_catalog.md`, `hbs_bench.md`, `hbs_files.md`에 데모 fixture와 시험의 자리를 한두 줄씩 더했다.
  - **증명 규칙 때문에 고친 곳.** `crates/hbs_catalog/src/command.rs`의 문서 주석이 행 f에서 예로 `demo.spin_up`을 적었다. 설계 6.4절의 예 `acme.adc_read`로 바꿨다.
  - **도움 함수를 연 곳.** 데모 fixture가 같이 쓰도록 `pub(super)`로 바꿨고 본문은 그대로다.
    - `hbs_catalog/src/fixtures/std_pack.rs`의 도움 함수 열여섯
    - `hbs_script/src/fixtures/stage2.rs`의 셋

- **저장소 밖에서 확인한 것.** 저장소의 시험은 아니다.
  - main 머리 `2aa0684`의 빌드 `hbs.exe`를 이 worktree의 `target\` 아래로 복사했다. `.hbt` 일곱에 `hbs fmt --check`를 돌렸고 모두 종료 코드 0이었다(오류 없음, 표준 표기).
  - main의 `hbs_text`, `hbs_schema`, `hbs_script`를 `git archive`로 `target\` 아래에 꺼냈다. 이 가지의 `src/fixtures`를 얹고 일곱 파일과 `s1_boot`에서 `parse(&document_<id>()) == script_<id>()`를 돌렸다. 모두 같았다.
  - 스크립트의 값 하나를 바꾸면 이 비교가 실패하는 것도 보았다.

- **계획과 달라진 곳과 이유**
  1. `parts_demo()`를 두지 않았다(부록 B D-5.2).
     - std 타입 여섯의 트리를 손으로 지어야 한다. 행 f도 같은 이유로 `parts_std()`를 두지 않았다(`hbs_catalog.md` 23.12절의 15, OD-D-16 (a)).
     - S2-N8은 조각의 멤버와 `digest_demo_registry()`로 닫는다.
  2. 타입 파일 fixture의 이름은 `TEXT_DEMO_FAN_TYPE`, `digest_demo_fan_type()`이다. 부록 B의 이름은 `TEXT_DEMO_FAN`이다.
     - 시나리오 id `demo_fan`으로 짓는 이름과 겹치지 않게 했다: `script_demo_fan()`, 행 h1의 `plan_demo_fan()`, 행 j1의 `events_demo_fan()`.
  3. `start`와 `stop`을 상태 쌍 `running`에 넣었다. D-5.1은 OD-40 전에 쓰여 쌍을 적지 않았다.
     - 고정 안전 동작이 `stop`이므로 쌍 규칙(16.3절)에 맞는 선언은 이것 하나다.
     - 테스트마다 `teardown`의 `cooler.stop`이 보유를 놓는다.
  4. 지은 값이 있다. 모두 `demo-pack.md` 11절에 적었다.
     - `alarm`의 `emit`이 `code`와 함께 `text = "overspeed"`도 싣는다.
     - 타입의 `title`과 `help`, `set_speed`의 `help`를 두었다.
     - `demo_fan`의 파일 준비가 `main`을 켜고 정리가 끈다.
  5. `demo.txt`는 `registry.txt`의 블록 꼴이다. 해시한 글이 없는 블록이 파일 하나의 다이제스트다.
  6. 시나리오 글의 설명은 범위의 `hbs_record.md` 16절에 두었다. 계획은 행 g에 계약 29의 문서를 주지 않았다.
  7. `stream_faults`의 step 제목은 `Gap in the sequence`다. 대문자로 시작하는 `Sequence`는 이름 검색의 금지 낱말이고, 첫 gate 실행이 이것으로 실패했다.

- **주도 세션에 넘길 요청**: 아래 "리드에게 요청"의 1~8.

## 수용 기준별 근거

꾸러미 전체(행 d1~g)다. 행 d1~f의 근거는 각 행의 커밋과, 설명 문서의 골격 표와 "계획의 글자보다 더 정한 것" 표에서 읽었다. 아래에 적은 표본만 이 행이 직접 대조했다.

1. **골격, fixture, 시험, 자료 파일, `NotInThisStage`의 자리, 핵심 gate**
   - **핵심 gate.** 범위 파일의 `crate` 항목 열셋이 빌드, clippy, 시험으로 통과했다.
   - **자료 파일과 그 시험**

     | 다이제스트 파일 | 행 | 시험 |
     |---|---|---|
     | `example.txt` | d1 | `hbs_bench/tests/example`, `hbs_files/tests/example_files` |
     | `std.txt` | d2 | `hbs_catalog/tests/std_files`, `hbs_files/tests/std_pack_files` |
     | `model.txt` | e1 | `hbs_bench/tests/ecu_a_model`, `hbs_files/tests/model_file` |
     | `registry.txt` | f | `hbs_files/tests/registry_digests`, `hbs_catalog/tests/pack_fixtures` |
     | `demo.txt` | g | `hbs_catalog/tests/demo_pack`, `hbs_files/tests/demo_files` |
     | `scenarios.txt` | g | `hbs_script/tests/s2_scenarios`, `hbs_files/tests/fixture_files` |

   - **`NotInThisStage`.** 이 꾸러미가 src에 더한 자리는 모두 행 d1~f의 것이다.
     - 수: `hbs_bench` 14, `hbs_files` 24, `hbs_catalog` 7, `hbs_record` 3, `hbs_sim` 7, `hbs_wire` 14, `hbs_run_store` 5
     - 자리는 각 문서의 골격 표가 적는다.
     - 이 행은 `hbs_catalog`만 표본으로 대조했다. 골격은 `build`, `group_command`, `load_registry`의 `PlaceProblem` 셋이다.
     - 행 g는 함수도 `NotInThisStage`도 더하지 않았다.

2. **1단계와 1부의 시험을 고친 곳.** 행마다 고친(새로 만들지 않은) 시험 파일이다.
   - d1: `hbs_bench/tests/{builders,hbs_bench,kind,profile_findings,surface}`, `hbs_cli/tests/load`, `hbs_files/tests/{hbs_files,surface}`
   - d2: `hbs_catalog/tests/{builders,decode,forms,hbs_catalog,kind,properties,registry,support}`, `hbs_engine/tests/{compare,fitting}`, `hbs_files/tests/hbs_files`, `hbs_plan/tests/{cases,hbs_plan,nodes}`, `hbs_sim/tests/{hand_built,hbs_sim,premises,properties,refusals,support,surface}`
   - d3: `hbs_engine/tests/steps`, `hbs_record/tests/{builders,exit,hbs_record,properties,results,spelling,steps,support,verdicts}`, `hbs_run_store/tests/read`, `hbs_wire/tests/{hbs_wire,lines}`
   - e1: `hbs_bench/tests/hbs_bench`, `hbs_files/tests/hbs_files`, `hbs_sim/tests/{hbs_sim,surface,twin_forms}`
   - e2: `hbs_cli/tests/{results,scenarios/peer,scenarios/real}`, `hbs_run_store/tests/{hbs_run_store,read,support}`, `hbs_simhost/tests/{premises,support}`, `hbs_wire/tests/{bodies,generated,hbs_wire,lines,pin,reading,support,transcripts,values,widened}`
   - f: 모듈 목록 둘
   - g: 2부의 시험 파일과 시험 뿌리만 고쳤다. 1단계의 기대값은 바꾸지 않았다. 바뀐 기대값은 하나다: `std_types`의 쌍 목록에 `demo.fan.running`이 더해졌다(16.9절).
   - **이 행이 표본으로 읽은 것**
     - d2의 `decode`, `cases`, `nodes`: `SafeDecl`과 `Option<Twin>`의 모양 맞춤만 바뀌었고 값은 그대로다(W-3).
     - d3의 `hbs_wire/tests/lines`: 1부 수정 회차의 시험(경로 마디 넷)을 마디 일곱의 시험으로 바꿨다. 결정 11절과 12절의 1이 계약 29c에 맡긴 넘김이다.
     - d3의 `hbs_engine/tests/steps`: `Option`이 된 필드에 맞춘 것이다.
     - e2: `decode_line`, `encode_line` 호출에 단위 표 인자가 붙었다(결정 8절).
     - 나머지 파일이 계획의 어느 항목인지는 각 행의 보고에 있고 이 행은 대조하지 않았다.

3. **std 팩과 바깥 팩**
   - std 팩: `std_types`가 O1의 다섯 타입과 쌍둥이, `raw`를 본다. 16.9절의 완전성을 포함한 규칙 검사가 데모 타입에도 돈다.
   - 데모 팩: 드라이버와 코드가 없다. 프로젝트 자리에 있고 `parse_toml`이 읽는다.
   - 적재 본문은 S2-N6, S2-N8의 몫이다. 그 기대값이 `registry_demo()`와 `digest_demo_registry()`다.

4. **설명 문서**
   - 범위의 문서 여덟이 바뀌었거나 새로 생겼다: `hbs_bench.md`, `hbs_files.md`, `hbs_catalog.md`, `hbs_record.md`, `hbs_sim.md`, `hbs_wire.md`, `hbs_run_store.md`, 새 `demo-pack.md`.
   - `demo-pack.md`는 표면, 보장, 가정하면 안 되는 것, 이 단계에 없는 것, 출처를 적는다.
   - `hbs_record.md`의 옛 182행과 340행(철자를 계약 24에 맡긴 두 줄)은 행 d3이 4.5절의 `as` 철자로 바꿨다.

5. **범위**
   - gate의 paths 단계: 바뀐 경로 227개가 모두 범위 안이다.
   - 보호 경로는 `tools/policy/wire-fields.txt` 하나다(행 e2, 범위가 허용).
   - 행 g는 계획 7.1절이 준 경로와, 그것을 잇는 최소한의 자리만 고쳤다: 각 `src/fixtures/mod.rs`, 시험 뿌리와 모듈, 문서 몇 줄, `command.rs`의 주석 한 줄.

**새 시험이 잡는 변이**

| 시험 | 잡는 변이 |
|---|---|
| `s2_scenarios` 바이트와 다이제스트 시험 | CR, 탭, 줄 끝 공백, 바이트 수의 변화. `scenarios.txt`의 줄 차례와 fixture의 어긋남 |
| `s2_scenarios` 노드 시험 | 노드 범위가 줄 끝 주석을 먹음. 노드 줄이 빠짐 |
| `the_suite_holds_every_form_the_plan_names` | 다음 가운데 하나를 잃음: `full`, 지연 창, 블록 창, `on fail continue`, `watch never`, 둘째 `wait until`, `duts`. 또는 첫 테스트가 `ign.open`으로 보유를 스스로 놓음 |
| `stream_faults` 시험 | step이 빠지거나 차례가 바뀜 |
| `pair` 시험 | 둘째 파일의 둘째 테스트도 `pair`. 파일 범위가 없음 |
| `demo_fan` 시험 | 테스트 정리에 `cooler.stop`이 없음. 다른 그룹을 부름 |
| 그룹 파일 시험 | 인자 타입이 한정 이름이 아님 |
| `demo_pack`의 파일 시험 | 글 줄이 아닌 줄에 ASCII 밖의 글자. fixture와 파일의 도움말, 배율, 쌍이 어긋남 |
| `demo_pack`의 선언 시험 | 정격이 6000 rpm. `start`가 쌍 밖. 기본 필드가 `text` |
| `demo.txt` 시험 | 블록 차례나 해시한 줄의 정렬이 어긋남 |
| 그룹 명령 시험 | 도움말이 `about`이 아님. 기본값 있는 인자가 필수. 효과의 차례가 바뀜 |
| 레지스트리 시험 | 팩이 자리 차례로 놓임. 타입이 글 차례로 놓임. 그룹 명령이 빠짐 |
| `std_types`(데모 포함) | 데모 쌍둥이에서 `stop`이나 `state` 항목이 빠짐 |
| `demo_project` | 범위가 한 바이트 어긋남. 명령 파일이 `files`에 없음. `cooler`의 한계가 `feeds`로 묶임. 시나리오 속도가 규칙이나 한계의 다른 편에 있음 |
| `demo_files`, `fixture_files` | 파일 한 바이트가 바뀜. 파일이 폴더에 없음. 블록 값이 그 글의 다이제스트가 아님 |

## 설계 결정과 이유

결정은 `demo-pack.md` 11절의 아홉과 위 "계획과 달라진 곳"이다. 그 밖에:

- `hbs_record.md` 16.2~16.4절의 기대 경과는 줄별 판정만 적고 시각은 적지 않았다. 시각은 행 j1의 몫이다.
- `suite`의 테스트는 셋이고 하나는 건너뛴다.
  - 첫 테스트: 창, `let`, `repeat`, 엔진이 놓는 보유
  - 둘째 테스트: `on fail continue` 아래의 `wait until` 시간 초과와 `watch never` 위반. 위반은 모델 `M2`가 일으킨다.
- `pair_b`의 고른 테스트는 일부러 실패한다. 종료 코드가 둘째 파일까지 걸친다는 것을 기준에 보이려는 것이다.
- `stream_faults`의 `never`는 `within 0 s .. 500 ms`로 썼다. 지연 없이 동작 줄에 붙이면 받는 경고를 피했다.

## gate 출력

```
[gate] Paths: 227 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 239 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 319 include_str!/include_bytes! call(s) in 11 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 969 files outside legacy/ (967 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 241 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
licenses ok, sources ok
[gate] Compiled sources: 1096 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned; 246 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸다. 그 뒤로 바뀐 것은 없다.

## 계약과 다른 점, 남은 것

- 일곱 `.hbt`의 `parse == script` 시험이 저장소에 없다. 이 가지의 `parse`는 1단계의 것이다. main에서는 저장소 밖에서 같음을 확인했다(요청 2).
- 이 행이 정하지 않은 것이 둘이다. 계약 50과 25, 행 j1과 j2의 몫이다.
  - 고르지 않은 테스트를 기록이 어떻게 적는지
  - `stream_faults`의 "Window end without a watermark"를 시뮬레이션의 워터마크 규칙(B16 (c)) 아래에서 어떻게 내는지
- `units_demo()`와 `registry_demo()`의 단위 표는 이 가지에서 제품 표뿐이다(`with_units`가 골격이다). S2-N1이 병합된 main에서는 `rpm`이 든다. 시험은 그 표를 견주지 않는다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **증명 규칙.** `crates/hbs_schema/src/unit.rs` 30줄의 문서 주석이 `demo.speed`라고 적어 팩 id `demo`를 제품 소스에 둔다. 범위 밖이라 고치지 않았다.
   - 주석의 예를 바꿔 주기 바란다.
   - `hbs_schema.md` 4.6절과 `hbs_catalog.md` 16.4절도 같은 예를 쓴다. 데모 팩의 차원은 `demo.rotation`이므로 함께 바꾸면 혼동이 준다.
   - 검색 명령과 결과는 `demo-pack.md` 5절에 있다. 기계 검사는 L-7이다.
2. **스크립트 같음 시험.** 병합 뒤 `tests/s2_scenarios`에 일곱 파일의 `parse(&document_<id>()) == script_<id>()`를 더할 꾸러미를 정해 주기 바란다. S2-C3의 h1이나 j1을 권한다.
3. **`fixtures/README.md`(행 j3).** 다이제스트 행이 해시한 글을 가진 파일로 `registry.txt`, `runs.txt`만 든다. `demo.txt`도 그 꼴이다.
4. **`demo-pack.md` 11절 아홉 결정의 확인.** 특히 쌍 `running`, `parts_demo()`를 두지 않은 것, fixture 이름.
5. **행 d1~f의 소절.** 그 소절을 report.md에 옮길지 정해 주기 바란다.
6. **시나리오 글을 적는 자리.** `hbs_record.md` 16절이 맞는지 정해 주기 바란다. 다른 문서가 맞으면 S2-C3의 i1이나 j1이 옮길 수 있다.
7. **고르지 않은 테스트의 기록.** `pair`의 기준이 고르지 않은 테스트를 어떤 줄로 보이는지 S2-C3 브리프에 적어 주기 바란다.
8. **워터마크 없는 창 끝.** 시뮬레이션에서 그 step이 낼 수 없는 잘못이면 행 j1이 step을 고칠지 판단이 필요하다.


## 부록: 행 d1~f의 보고

각 행의 닫는 에이전트가 조율 폴더에 쓰지 못해 마지막 메시지에 낸 보고 본문을 주도 세션이 그대로 옮겼다(행 g의 요청 5).

---

## 부록 행 d1

## S2-C2 보고
- rev: 14 | package: S2-C2 | status: done(행 d1). 행 d2~g는 다른 에이전트가 더한다
- branch: pkg/S2-C2 | commit: 7596200437a1f06901cb16887637fcdadf54b3ae(행 d1) | gate: PASS(행 d1)

### 변경 요약

#### 행 d1

- 커밋: `7596200437a1f06901cb16887637fcdadf54b3ae`. 부모는 base `f216108b91d2c7d0e2390ccb575d15e46602feb7`이고, 행 d1을 이 커밋 하나로 닫았다. 작업 트리는 깨끗하다.
- 바뀐 경로는 59개이고 모두 행 d1의 경로다(gate paths: 59 authorized).
  - 행 d1 소유 경로:
    - `crates/hbs_bench/{src,tests}/**`, `crates/hbs_files/{src,tests}/**`
    - `fixtures/s2/example/` 아래의 `hbstudio.toml`, `duts/ecu_a.dut.toml`, `duts/ecu_b.dut.toml`, `benches/`, `.hbstudio/`, `build/`
    - `fixtures/s2/digests/example.txt`
    - `docs/interfaces/hbs_bench.md`, `hbs_files.md`
  - 하류 적응: `crates/hbs_cli/src/load.rs`, `crates/hbs_cli/tests/load/mod.rs`, `crates/hbs_simhost/src/start.rs`.
  - 행 e1의 모델 파일 가운데 `src/fixtures/models.rs`는 W-3 적응만 했다(아래 "계획과 달라진 곳" 1).
  - `hbs_plan`과 `hbs_engine`은 고칠 곳이 없었다.

**한 일 (계약 23, 계획 4절과 부록 B D-2)**

- `hbs_bench` 표면(`hbs_bench.md` 15절)
  - `DutProfile`에 더한 멤버: `extends`, `procedures`, `features`, `safe_order: Option<Vec<Name>>`, `pause_limit`, `idle_limit`, `allow_unguarded`, `identify`, `limits`, `images`, `vars`, `inherited`.
  - `Role`에 더한 멤버: `switches`, `limits`, `safe`, `flash_regions: Vec<AddressRange>`, `target: Option<TreeTable>`.
  - 프로필의 새 타입: `Limit`, `RoleLimit`, `UnguardedRef`, `Image`, `Var`, `VarValue`, `Inherited`, `DutValue`, `DutLayer`(필드 비공개).
  - 벤치, 배선, 정격 교집합, 안전 지문, 프로젝트 파일과 버전, 매니페스트의 모델.
  - `BenchKind`에 종류 22개를 더했다(25절).
  - 골격(`NotInThisStage`, 15.1절의 표): `decode_dut_layer`, `resolve_profile`, `decode_bench`, `decode_project`, `decode_manifest`, `resolve_wiring`, `intersect`, `safety_fingerprint_text`.
  - 진짜 본문과 그 시험: `DutProfile::limit`(넓힘: 역할의 `limits`를 먼저 보고 그다음 `feeds`), `value_at`, `values`, `source_of`, `wires_for`, `Version::parse`, `VersionReq::parse`, `VersionReq::matches`.
  - `decode_dut_profile`은 1단계 답 그대로다(W-1).
- `hbs_files` 표면(`hbs_files.md` 14절)
  - 진짜 본문과 그 시험:
    - `excerpt`. UTF-8 글의 모든 바이트에서 `hbs_text::TextDocument::position`과 같은 답이다.
    - `TomlError::Syntax::excerpt`. `parse_toml`이 채운다.
    - `find_project`, `project_pack_place`, `pack_digest`, `kind_of`.
  - 골격: `read_profile_chain`, `discover_packs`, `patch_*` 넷, `image_segments`, `read_import`.
  - 한도 상수: `EXCERPT_WIDTH` 160, `PROFILE_CHAIN_MAX` 8, `PLACE_PACKS_MAX` 256, `MANIFEST_BYTES_MAX` 1 MiB, `IMAGE_BYTES_MAX` 64 MiB, 그리고 `PROJECT_FILE`.
- 예제 자료(손으로 썼다)
  - TOML 여섯: `hbstudio.toml`, `ecu_a.dut.toml`, `ecu_b.dut.toml`, `desk3.bench.toml`, `acme.relay8/pack.toml`, `relay8.driver.toml`.
  - ELF32 둘: `build/ecu_{a,b}/app.elf`. 100바이트씩이고 바이트를 명시해 썼다. 바이트 표는 `hbs_files.md` 15절이다.
  - 다이제스트 파일 `fixtures/s2/digests/example.txt`.
  - 다이제스트 값은 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 계산했고 같았다. 팩 다이제스트의 기대값 넷도 같은 두 도구로 계산했다.
- fixture
  - `hbs_bench::fixtures`:
    - 글과 다이제스트: `TEXT_*` 일곱, `digest_*()` 여섯.
    - 모델 값: `project_example()`, `dut_ecu_a()`, `dut_ecu_b()`(푼 프로필, `inherited` 포함), `bench_desk3()`, `manifest_relay8()`, `opened_desk3()`.
    - 빌더: `dut_profile`, `role`이 새 멤버를 "선언 없음"으로 채운다.
  - `hbs_files::fixtures`: `example_project()`, `ELF_ECU_A`, `ELF_ECU_B`, `digest_elf_ecu_a()`, `digest_elf_ecu_b()`, `segments_elf_ecu()`.
  - 범위는 글에서 손으로 셌고 시험이 글과 견준다. 트리 fixture는 쓰지 않았다(OD-D-16 (a)).
- 새 시험 모듈
  - `hbs_bench/tests/`: `example`, `dut_values`, `versions`, `wire_lists`, `skeleton`.
  - `hbs_files/tests/`: `example_files`, `excerpts`, `project_root`, `file_kinds`, `pack_digests`, `skeleton`.
  - 두 크레이트의 `surface`에 시험 함수를 더했다.
- 문서
  - `hbs_bench.md`: 머리, 1~4, 6, 7, 9, 10절을 고치고 15~29절을 새로 썼다. 5절(시뮬레이션 모델)은 행 e1의 것이라 그대로다.
  - `hbs_files.md`: 머리, 1~3, 9, 10절을 고치고 14~28절을 새로 썼다. 레지스트리 적재와 다이제스트 줄은 행 f의 자리로 남겼다.

**설계 14와 다른 줄 (결정 9절 행 b의 5, 결정 7절)**

- `ecu_a.dut.toml`: `[var]` 끝에 `alive_id = 0x123`(정수)을 더했다. `cycle.hbt`의 `dut-value-missing`이 나는 전제다(`alive_id_is_in_ecu_a_and_missing_in_ecu_b`가 본다).
- `ecu_b.dut.toml`: 끝에 빈 줄과 `[var]`, `boot_banner = "BOOT OK"`를 더했다. 설계 14의 첫 검사("두 프로필에 모두 있다")는 참으로 남는다.
- `desk3.bench.toml`: `[device.con1]` 뒤에 `[device.can1]`(`driver  = "std.can"`, `address = "serial:usb=FFFF:0003:EXAMPLE0003"`)을, `[wiring]`에 `bus = "can1"`을 더했다.
- `hbstudio.toml`은 설계 14에 없다. OD-12 (a)의 꼴로 썼다: `"acme.relay8" = "=0.1.0"`, std 타입 다섯 = 1.
- 나머지 줄과 `pack.toml`, `relay8.driver.toml`은 설계의 블록 그대로다. `every_toml_file_is_design_14_with_exactly_the_listed_lines`가 정확히 이 줄들만 다름을 본다.

**고친 1단계 시험 (수용 기준 2)**

계획 항목은 모두 W-3과 결정 9절 행 c의 1이다. 기대값은 바뀌지 않았다.

- `hbs_bench/tests/kind`: `KINDS`가 16행에서 38행이 되었고, 빠짐없는 `match`에 새 갈래를 더했다.
- `hbs_bench/tests/surface`의 `every_field_is_public`: 분해 패턴에 새 멤버를 넣고, `board_a`에서 그것이 "선언 없음"이라는 단언을 더했다.
- `hbs_bench/tests/builders`: 기대 리터럴에 새 멤버를 더했다.
- `hbs_bench/tests/profile_findings`: 리터럴 다섯을 빌더로 옮겼다.
- `hbs_files/tests/surface`: `TomlError::Syntax`에 `excerpt: None`을 더했다.
- `hbs_cli/tests/load`: 패턴에 `..`을 더했다.
- 바뀐 1단계 소스(동작은 같다): `hbs_bench/src/decode_profile.rs`, `fixtures/models.rs`, `hbs_cli/src/load.rs`, `hbs_simhost/src/start.rs`.
- 물결 1a와 겹치는 두 파일(`hbs_plan/tests/cases`, `hbs_bench/tests/model_findings`)과 `hbs_script`는 건드리지 않았다.

**계획과 달라진 곳과 이유** (전체 표는 `hbs_bench.md` 29절과 `hbs_files.md` 28절)

1. `fixtures/models.rs`는 행 e1의 파일이다. 다만 그 안의 프로필 fixture 넷의 리터럴은 이 행이 넓힌 타입이어서 W-3으로 빌더로 옮겼다. 모델 쪽은 건드리지 않았다.
2. `TomlError::Syntax::excerpt`를 `Option<Box<Excerpt>>`로 했다. 상자가 없으면 `CliError`, `StartError`, `HostError`, `ChainError`가 clippy `result_large_err`를 넘는다.
3. 골격 통로가 없는 함수는 진짜 본문으로 했다(C-1).
   - 대상: `wires_for`, `value_at`, `values`, `source_of`, `find_project`, `excerpt`, `pack_digest`, `kind_of`, 버전 셋.
   - `find_project`의 이유: `InputError`에 골격 갈래를 더하면 `hbs_cli`의 빠짐없는 `match`가 깨진다.
   - `limit`도 진짜로 넓혔다. 넓히지 않으면 손으로 만든 값의 `limits`를 말없이 무시한다. 1단계 값에는 `limits`가 비어 있어 답이 같다.
4. 부록과 시그니처를 다르게 한 곳:
   - `intersect`는 `IntersectError`를 돌려준다. 부록의 `QuantityError::NotInThisStage`는 S2-N1이 없앤다.
   - `safety_fingerprint_text`는 `Result<String, FingerprintError>`다. 제어 문자가 든 글은 지문의 줄을 위조할 수 있다.
   - `excerpt`는 `Option<Excerpt>`이고 줄과 칸은 `usize`다.
   - `discover_packs`는 실패하지 않는다.
   - `Device::unit`은 `Option<u32>`다.
   - `Var`의 값은 `VarValue`다.
5. 팩 발견의 모양:
   - `PackPlaces`에 사용자 자리가 없다(OD-62 (a)).
   - `Discovery`는 자리마다 목록이고 자리 열거를 두지 않았다. `PackPlace`는 행 f의 `hbs_catalog` 타입이다.
   - 두 자리에 같은 id가 있을 때의 판단은 팩 다이제스트가 필요하므로 `load_registry`로 넘겼다.
6. `ImportRead`에 `PathForm`과 `Unreadable`을 더했다. `ImageError`에는 `Unrecognized` 대신 `Empty`를 두었다.
7. `DutLayer`는 필드를 비공개로 했고 `layer_ecu_b()` fixture는 만들지 않았다.
8. 예제 벤치가 `bus`를 배선한다. 배선하지 않으면 O5에 따라 설계 14의 벤치 실행이 시작하지 않는다.
9. 빈 `[identify] check`는 받는다. 선언 없음과 같은 답이다.
10. 이 계약이 정한 것: 안전 지문의 줄 꼴, `flash_regions`의 글 꼴, 한도 상수의 값, 종류 이름 22개.

### 수용 기준별 근거

#### 행 d1

1. 골격이 컴파일된다(clippy 두 단계).
   - `NotInThisStage`는 `hbs_bench.md` 15.1절과 `hbs_files.md` 14.1절이 적은 자리에만 있다(gate 표식 수 158).
   - fixture는 값을 돌려주고 시험이 글과 견준다.
   - 진짜 본문마다 시험이 있다(위 모듈 목록).
   - 자료 파일마다 자기 시험이 있다: 설계 14 대조, LF와 BOM, `parse_toml`, 다이제스트, ELF의 바이트.
   - 요약 줄 `example.txt`는 두 크레이트가 본다.
   - 핵심 gate는 PASS다. 하류를 포함한 13개 크레이트의 시험이 돌았고 test result 줄 47개, 통과 1106, 실패 0, 무시 0이다.
2. 고친 1단계 시험은 위 목록뿐이다.
3. 행 d2와 g의 몫이다.
4. 두 문서가 다음을 적는다.
   - 넓힌 표면: `hbs_bench.md` 15절, `hbs_files.md` 14절
   - 보장: 26.1절, 25.1절
   - 가정하면 안 되는 것: 26.2절, 25.2절
   - 이 단계에 없는 것: 9절, 15.1절, 14.1절
   - 출처: 1절
5. gate paths에서 59개 모두 허용되었다.

### 설계 결정과 이유

위 "계획과 달라진 곳과 이유"와 `hbs_bench.md` 29절, `hbs_files.md` 28절에 있다.

### gate 출력

#### 행 d1

커밋 전 작업 트리에서 돌렸다. 커밋은 통과한 그대로다. `Selection` 줄의 "readers of changed files" 목록은 줄였다.

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C2\scope.txt base=f216108b91d2c7d0e2390ccb575d15e46602feb7; 59 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 59 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 232 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 293 include_str!/include_bytes! call(s) in 11 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 906 files outside legacy/ (904 text, 2 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 158 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_cli, hbs_files, hbs_simhost]; crate entries [hbs_bench, hbs_files, hbs_catalog, hbs_record, hbs_sim, hbs_wire, hbs_run_store, hbs_script, hbs_plan, hbs_engine, hbs_simhost, hbs_cli, hbs_testkit]; readers of changed files [… 줄임]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 998 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned; 221 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### 계약과 다른 점, 남은 것

#### 행 d1

- 위 "계획과 달라진 곳" 1~10이다.
- 남은 것:
  - 골격은 S2-N7과 S2-N8이 채운다.
  - `load_registry`와 2단계의 다이제스트 줄은 행 f의 몫이다.
- 확인하지 못한 것:
  - ELF 판독 규칙은 형식에서 끌어냈고 이 PC의 도구 사슬로 확인하지 않았다(L-11).
  - `find_project`가 `None`을 답하는 시험은 상대 경로로만 했다.

### 의존성과 lock 변경

없다. 매니페스트, `Cargo.lock`, 정책 파일을 고치지 않았고 새 외부 크레이트도 없다.

### 리드에게 요청

#### 행 d1

1. 설계 14를 위 "다른 줄"과 `hbstudio.toml`의 예에 맞춰 달라(단계 끝 문서 손질). `desk3`의 `can1`과 `bus` 배선을 받아들일지 확인해 달라.
2. 행 f(계약 26)에 넘겨 달라.
   - `Discovery`는 자리마다 목록이다. `load_registry`가 이것을 `hbs_catalog::PackPlace`로 옮겨야 한다.
   - 두 자리의 같은 id는 `pack_digest`로 판단한다: 같으면 한 팩, 다르면 `PackConflict`다.
   - 사용자 자리의 "읽지 않음" 문제는 `load_registry`가 낸다.
   - `acme.relay8`의 팩 다이제스트는 `sha256:fb83c270307ec430c5da10dc8524d5acae4818cc004d8c4bf8d6e6c522563e05`이다. 손으로 해시했고 `registry.txt`에 쓸 수 있다.
3. 행 h1의 `hbs_plan::ImportSource`에는 `ImportRead::PathForm`과 `Unreadable`을 받을 갈래가 없다. h1이 갈래를 더할지, 적재기가 진단으로 옮길지 정해 달라.
4. S2-N7의 지시에 넣어 달라.
   - (a) 계약 23의 키에 `not-supported-yet`을 고정하는 1단계 시험 넷은 S2-N7이 `hbs_bench.md` 16.7절대로 고치면 기대가 바뀐다. W-4 같은 넘김으로 목록에 넣어 달라.
     - `profile_findings`의 `a_root_key_outside_the_subset_is_not_supported_yet_and_the_file_gives_no_value`
     - 같은 모듈의 `a_role_key_outside_the_subset_is_not_supported_yet_and_the_file_gives_no_value`
     - 같은 모듈의 `a_table_outside_the_subset_is_one_finding_on_its_key`
     - `skeleton`의 `the_stage_1_profile_decoder_keeps_its_answer_for_the_keys_of_contract_23`
   - (b) 그 뒤 `decode_dut_profile`은 `extends`가 있는 파일에 `extends-needs-chain`을 준다. 그래서 `hbs_cli`의 1단계 적재는 S2-N16a 전까지 `ecu_b`를 읽지 못한다.
5. S2-N8의 지시에 넣어 달라: `hbs_files/tests/skeleton`을 동작의 시험으로 바꾼다.
6. `fixtures/README.md`(행 j3)와 G 차선의 N-6에 넘겨 달라.
   - `hbs_files::fixtures::example_project()`가 있다.
   - `example.txt`는 두 이미지의 다이제스트도 담는다.
7. 계약 22의 오류 말뭉치 쪽에 종류 이름 22개를 넘겨 달라(`hbs_bench.md` 25절, 부록 B F-1).
8. `hbs_bench.md` 29절과 `hbs_files.md` 28절을 확인해 달라. 특히 다음 넷이다.
   - 지문의 줄 꼴
   - `limit`의 차례
   - 버전의 caret 규칙
   - excerpt의 상자

---

## 부록 행 d2

## S2-C2 보고
- rev: 14 | package: S2-C2 | status: done (행 d2까지. 행 d3, e1, e2, f, g가 남았다)
- branch: pkg/S2-C2 | commit: 90d8f6d007ff568826ca69e6f76c8fd7e9ca4518 | gate: PASS

행 d1의 소절은 그 행의 보고를 가진 쪽이 더한다.

### 변경 요약

#### 행 d2

- 커밋: `90d8f6d007ff568826ca69e6f76c8fd7e9ca4518`.
  - 부모는 행 d1의 `7596200437a1f06901cb16887637fcdadf54b3ae`다.
  - 바뀐 파일은 56개이고, 그 가운데 16개가 새 파일이다. 커밋 뒤 작업 트리는 깨끗하다.
- 타입 집합: 기본 다섯(`supply`, `relay`, `debugger`, `console`, `can`)과 `raw` 끝점이다(O1).
  - 다섯은 쌍둥이가 있다.
  - `raw`는 `twin = "none"`, `safe = "none"`이다.

**한 일**

1. `hbs_catalog` 모델 넓힘(`src/model.rs`, 부록 B D-3.1, D-3.5)
   - 새 타입: `SafeDecl`, `SafePosition`, `SafeLookup`, `EffectDecl`, `Timing`, `Derived`, `Stream`, `TwinTable`, `TwinPut`, `TwinEmit`, `TwinLater`, `TwinRule`.
   - `TwinExpr`에 `Lookup`, `Masked`를 더했다.
   - W-3 모양 바뀜(이름으로):
     - `DeviceType::safe`는 `SafeDecl`, `DeviceType::twin`은 `Option<Twin>`, `Verb::effect`는 `EffectDecl`이 되었다.
     - 새 멤버를 더한 구조체: `DeviceType`, `Verb`, `Param`, `Reading`, `ReadingField`, `Twin`, `TwinVerb`. 목록은 `hbs_catalog.md` 16.1절에 있다.
   - 새 함수 `DeviceType::stream`, `safe_for`, `effect_of`는 진짜 본문이고 표 시험이 있다.
   - `CatalogKind`에 종류 열둘을 끝에 더했다. 그 종류를 내는 코드는 S2-N6이 쓴다.
2. `decode_type`은 1단계 본문 그대로다(W-1, W-2 (a)).
   - 1단계 파일이 낸 값에서 새 멤버는 "선언 없음"이다.
   - `safe`는 `Fixed`, `effect`는 `Always`, `twin`은 `Some`이다.
3. 단계적 std 팩(W-5)
   - 파일: `fixtures/s2/packs/std/pack.toml`과 `types/{supply,relay,debugger,console,can,raw}.type.toml`.
   - 다이제스트: `fixtures/s2/digests/std.txt`. `sha256sum`과 `Get-FileHash`가 같은 값을 냈다.
4. fixture(`src/fixtures/std_pack.rs`)
   - `TEXT_STD_*` 일곱, `TEXT_DIGESTS_STD`, `digest_std_*()` 일곱.
   - `std_supply_v1()`부터 `std_raw_v1()`까지 여섯. 구조체 리터럴이고 복호기를 부르지 않는다.
   - 1단계 fixture는 새 멤버만 "선언 없음"이다.
   - 빌더는 1단계 인자를 그대로 받고 `Fixed`, `Always`, `Some`으로 감싼다(결정 9절 행 c의 1).
5. 시험(`hbs_catalog`)
   - `std_files`: 파일 바이트, 매니페스트, 1단계 줄의 보존, 파일마다 표 구조와 낱말 키를 fixture와 견준다.
   - `std_types`: 타입 집합, 불변식, 쌍둥이 완전성(`twin-incomplete`), 쌍 규칙, 쌍둥이의 참조.
   - `safe_lookup`, `s2_surface`는 새 모듈이다. `kind`와 `builders`는 넓혔다.
6. 설명 문서 `docs/interfaces/hbs_catalog.md`
   - 고친 곳: 제목과 머리, 1절의 근거, 2절, 3절, 8절, 11절.
   - 새 16~22절: 키 전체, 안전과 효과, 상태 쌍, 낱말, 쌍둥이의 글, 단위, "모름" 규칙, 완전성, 참조, 진단, 1단계 답, std 팩, 하류 적응, fixture, S2-N6이 닫을 것, 보장, 더 정한 것 21행.
7. 하류 적응(W-3, 문서 18절)
   - `hbs_plan/src/roles.rs`: `ByRole`·`None` 안전, 그리고 안전 동작의 `BySafeSide`는 타입 토큰에 `not-supported-yet`이다. 새 시험 `tests/safe_forms`.
   - `hbs_engine/src/fit.rs`, `guard.rs`: 같은 셋과, 계획이 부르는 동작의 `BySafeSide`는 `ContextMismatch`다. 가드는 `Refusal::Undeclared`를 준다. `tests/fitting`에 시험 하나를 더했다.
   - `hbs_sim/src/setup.rs`, `run.rs`, `error.rs`:
     - `twin: None`이면 `SimError::NoTwin(역할)`이다.
     - 계약 24의 쌍둥이 꼴이 있으면 `SimError::NotInThisStage`다. 그 꼴을 빼고 돌리지 않는다.
     - 새 시험 `tests/twin_forms`.
   - `hbs_simhost/src/text.rs`: 두 갈래의 글을 더했다.
   - `hbs_cli/src/link.rs`: 시험 모듈의 리터럴에 새 멤버를 채웠다.
   - `hbs_files/tests/std_pack_files`(새 모듈): `std.txt`의 다이제스트를 바이트로 계산해 견준다. `parse_toml`이 읽는지와 `product_place()/std`의 바이트도 본다.

**고친 1단계 시험(수용 기준 2)**

모두 W-3과 결정 9절 행 c의 1에 따른 기계적 수정이다. 기대값은 바뀌지 않았다.

- `hbs_catalog/tests/decode`, `forms`, `properties`, `registry`:
  - 바뀐 필드는 `tests/support`의 도움 함수로 읽는다: `fixed_safe`, `twin_of`, `twin_of_mut`, `fixed_effect`.
  - `ReadingField`, `Param` 리터럴에 새 멤버를 채웠다.
- `hbs_catalog/tests/kind`: 표를 20개에서 32개로 늘렸고 `match` 갈래를 더했다. `twin-incomplete` 철자 시험 하나를 더했다.
- `hbs_catalog/tests/builders`: 기대 리터럴에 새 멤버를 채웠다.
- `hbs_engine/tests/compare`, `fitting`: `Fixed`와 `Always`로 쓴다.
- `hbs_plan/tests/cases`: 두 자리만 고쳤다(`registry_safe_on_quantity`, `registry_safe_verb_missing`). 결정 13절의 두 사례는 건드리지 않았다.
- `hbs_plan/tests/nodes`: 한 시험.
- `hbs_sim/tests/hand_built`, `premises`, `properties`, `refusals`: `twin_of`, `twin_mut`로 읽는다.
- `hbs_sim/tests/surface`의 갈래 목록 시험: 두 갈래를 더했다. `SimError`는 `#[non_exhaustive]`가 아니다.

**계획과 달라진 곳과 이유**

1. 상태 쌍은 `holds`/`releases` 대신 동작마다 `pair` 하나다.
   - 쌍 안에서 역할의 안전 동작이 놓고, 나머지 동작이 잡는다.
   - 이유: `relay`는 어느 동작이 잡는지가 역할의 위치에 달려 있다.
   - H2가 이미 안전 동작으로 보유를 놓는다. 이 물음은 OD-40이 열어 두었다.
2. `safe_for`, `effect_of`는 골격이 아니라 진짜 본문이다.
   - `Option<EffectClass>`로는 골격을 나타낼 수 없다. `None`은 "그런 동작이 없다"는 말이 된다.
   - S2-C1의 `dimension_named`와 같은 이유다.
3. 전형 지연은 `Timing::typical`이 아니라 `Verb::typical`이다. 부록 B D-3.1을 따랐다.
4. `supply` 파일은 1단계의 모든 줄을 차례대로 지킨다. 다만 쌍둥이의 `state` 한 줄은 늘렸다. TOML의 인라인 표는 뒤에서 늘릴 수 없다.
5. 2단계 std 레지스트리 fixture는 만들지 않았다. `registry.rs`는 행 f의 경로이고, `registry_std()`는 1단계 시험이 쓰는 이름이다.
6. 쌍둥이 항목이 없는 것을 부록 B D-3.3보다 늘렸다.
   - `reset`: 모드 낱말 `halt`/`run`은 상태 낱말이 아니다.
   - 쓰기 넷과 `write_reg`.
   - 보내기는 `set = {}`다. 쌍둥이 식에는 셈이 없어서 "센다"를 쓸 수 없다.
7. 멤버를 더했다. 부록은 그룹 이름만 적었다.
   - `relay.metering`의 `current`.
   - `debugger.flash`의 `image`: 행 e1의 모델이 "이미지를 올린 뒤"를 조건으로 쓸 수 있게 했다.
   - `debugger.target_power`의 `power_on`/`power_off`.
   - `can.error_frame`의 필드 `kind`.
8. `CatalogKind`에 `NotInThisStage`가 없다. 이 크레이트에 골격 함수가 없기 때문이다.
9. `hbs_files/tests/std_pack_files`는 행 d1의 크레이트에 들어 있다.
   - SHA-256을 계산하는 크레이트가 `hbs_files`뿐이다.
   - 앞선 예가 있다: 1단계 `fixture_files`, 그리고 S2-C1 행 c가 행 b의 `tests.txt` 시험을 같은 자리에 넣었다.
   - 고친 것은 새 모듈 하나와 `tests/hbs_files.rs`의 `mod` 줄, 머리 주석이다.
10. `hbs_sim`에 `SimError::NoTwin`(부록 B D-3.5의 이름)과 `SimError::NotInThisStage`를 더했다.
    - 바뀐 모양을 하류에 맞추고, 새 쌍둥이 꼴을 빼고 돌리지 않으려면 거부가 필요했다.
    - 행 e1이 그대로 쓰거나 바꿀 수 있다.
11. 지은 값(문서 22절의 11):
    - 쌍둥이 정격: 30 V, 5 A. `ocp`의 처음 값 5 A, `ovp` 30 V.
    - 효과 등급: `arm`, `sense`, `ramp`는 setpoint. `kick`은 stimulate. `pulse`는 energize. 중단점과 제어선은 stimulate.
    - 낱말: `trip.cause`, `halted.reason`, `console.state`, `can.state`, `debugger.image`.
    - 기본값: `mask`는 그 폭의 모든 비트, `verify`는 `true`.
    - 팩 버전 `0.2.0`, 라이선스 `LicenseRef-hbstudio`.

**주도 세션에 넘길 요청**

1. 철자와 규칙을 확인해 달라(OD-39, OD-40).
   - 16.5절의 키 전체.
   - `pair` 규칙.
   - 쌍둥이 꼴의 철자: `[twin.table]`, `[twin.rating]`, `[[twin.rule]]`, `put`, `emit`, `later`, `<표>[<식>]`, `<식> & <식>`, 조건의 `$<변수>`.
   - 16.8절의 쌍둥이·모델 조건 읽기(OD-33).
   - 22절의 21행.
2. `ValueType::Unit`의 값은 `Value::Unit(Unit)`로 정했다(결정 9절 행 a의 4).
   - 그 갈래는 `hbs_schema`에 없다. 범위 밖이고 S2-N1이 돌고 있다.
   - 누가 더할지 정해 달라. 더하기 전에는 그 값을 묶을 수 없다(S2-N9).
3. 행 e1에: `hbs_sim.md` 8절의 표에 `NoTwin`, `NotInThisStage`를 적어 달라.
4. 행 f에:
   - (a) 2단계 std 레지스트리 fixture.
   - (b) `twin = "none"`은 제품 팩만 쓸 수 있다는 레지스트리 문제.
   - (c) `[unit.*]`을 복호 전에 읽는 함수.
5. 넘김의 빈틈: S2-N6(2a)이 새 멤버를 복호하기 시작한 뒤의 일이다.
   - 새 멤버: 읽기 인자, 기본값이 있는 인자, 그룹 멤버, 사건.
   - S2-N9a, S2-N10(3a), S2-N14(4) 전까지 1단계 소비자가 그것을 모른다.
   - 지금은 시험만 그 값에 닿는다.
   - 물결의 차례를 조정하거나 W-4 같은 넘김을 둘지 정해 달라.
6. 단계 끝 문서 손질에: 설계 3장과 14장의 타입 발췌를 16~17절에 맞춰 달라.
7. std 팩의 라이선스는 소유자가 정한다. `LicenseRef-hbstudio`는 자리표다.
8. 행 g의 데모 타입도 같은 스키마를 쓰고, fixture 위에서 `twin-incomplete`를 본다.

### 수용 기준별 근거

#### 행 d2

1. 핵심 gate PASS.
   - 진짜 함수: `tests/safe_lookup`.
   - 자료 파일: `hbs_catalog/tests/std_files`와 `hbs_files/tests/std_pack_files`.
   - `NotInThisStage`는 `hbs_sim`에만 있다(문서 18절).
2. 고친 1단계 시험은 위 목록뿐이다. tests 단계는 test result 줄 40개, 통과 1136, 실패 0, 무시 0이다.
3. `tests/std_types::the_std_pack_holds_the_five_types_with_twins_and_the_raw_endpoint`와 `every_std_twin_is_complete_for_safing_freshness_and_confirmation`이 본다.
4. `hbs_catalog.md` 16~22절. 출처는 1절에 새 행으로 적었다.
5. 소유 경로 밖은 `hbs_files/tests` 하나다(위 "달라진 곳" 9).

### 설계 결정과 이유

- 행 d2: 위 "계획과 달라진 곳과 이유"와 `hbs_catalog.md` 22절.

### gate 출력

#### 행 d2 (커밋 전 작업 트리에서 돌렸다. 커밋은 통과한 그대로다)

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C2\scope.txt base=f216108b91d2c7d0e2390ccb575d15e46602feb7; 114 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 114 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 232 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 301 include_str!/include_bytes! call(s) in 11 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 922 files outside legacy/ (920 text, 2 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 168 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_sim, hbs_simhost]; crate entries [hbs_bench, hbs_files, hbs_catalog, hbs_record, hbs_sim, hbs_wire, hbs_run_store, hbs_script, hbs_plan, hbs_engine, hbs_simhost, hbs_cli, hbs_testkit]; readers of changed files [hbs_bench (…행 d1의 예제 파일 일곱…), hbs_catalog (fixtures/s2/digests/std.txt, fixtures/s2/packs/std/pack.toml, fixtures/s2/packs/std/types/can.type.toml, fixtures/s2/packs/std/types/console.type.toml, fixtures/s2/packs/std/types/debugger.type.toml, fixtures/s2/packs/std/types/raw.type.toml, fixtures/s2/packs/std/types/relay.type.toml, fixtures/s2/packs/std/types/supply.type.toml), hbs_files (fixtures/s2/example/build/ecu_a/app.elf, fixtures/s2/example/build/ecu_b/app.elf)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1023 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned; 229 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 변경 경로 114개는 행 d1과 d2를 합친 base 이후의 수다.
- 줄인 곳은 `hbs_bench`의 읽는 파일 목록뿐이다.
- 전체 로그: `D:\hbstudio-wt\n1\target\gate-d2.log`.

### 계약과 다른 점, 남은 것

- 위 "계획과 달라진 곳" 1~11.
- 남은 것:
  - `decode_type`의 본문: S2-N6.
  - 쌍둥이 해석기: 행 e1, S2-N10.
  - `Value::Unit`: 요청 2.
  - 레지스트리 쪽: 요청 4.

### 의존성과 lock 변경

- 없다.

### 리드에게 요청

- 위 "주도 세션에 넘길 요청" 1~8.

---

## 부록 행 d3

## S2-C2 보고
- rev: 14 | package: S2-C2 | status: done (행 d3)
- branch: pkg/S2-C2 | commit: 91e0dbc4704096cde485e581739e42fdea243717 | gate: PASS

### 변경 요약

#### 행 d3

- 커밋: `91e0dbc4704096cde485e581739e42fdea243717`. 부모는 행 d2의 커밋 `90d8f6d007ff568826ca69e6f76c8fd7e9ca4518`이고, 행 d3은 이 커밋 하나로 닫았다. 바뀐 파일은 33개다.
- 범위: 계획 7.1절의 행 d3(계약 29c의 타입, 부록 C 3.3), 결정 7절(`hbs_record.md`의 182행과 340행), 결정 11절과 12절의 1(기록 경로 마디의 쓰기와 읽기).
  - 고친 곳: `crates/hbs_record`(src, tests), `docs/interfaces/hbs_record.md`.
  - 하류 적응: `hbs_wire`(src, tests), `hbs_engine`(src, tests), `hbs_run_store`(tests), `hbs_cli`(src).
  - 그 밖에 `docs/interfaces/hbs_wire.md` 8절에 한 글머리를 더했다(아래 "계획과 달라진 곳" 8).

**한 일**

1. `hbs_record`의 타입(부록 C 3.3.3, 계획 계약 29의 "The unit table of a record", OD-8).
   - 머리:
     - `Header`에 `packs: Vec<PackItem>`, `units: Vec<PackUnit>`를 더했다.
     - 새 타입: `PackPlace { Product, User, Project }`, `PackItem { Pack(PackRef), NotRead { place } }`, `PackRef { id: TypeName, version: String, digest: Digest, state: String }`, `PackUnit { pack: TypeName, unit: UnitDecl }`.
     - `InputKind`에 `Import`, `Procedure`, `ListedDut`(OD-69)를 더했다.
   - 넓힌 줄:
     - `Enter`: `title: Option<String>`, `iter: Option<IterInfo>`.
     - `Leave`: `reason: Option<SkipReason>`.
     - `ActionEvent`: `engine_release`.
     - `ReadEvent`: `args`.
     - `WaitEvent`: `late: Option<u64>`, `until_met`.
     - `VerdictEvent`: `hold`, `through`, `notes`.
     - 넓힌 라벨: `ScopeKind` +5, `Flow` +3, `ReadCause` +3, `Mode` +5.
     - 새 라벨: `VerdictNote`, `ResourceOp`, `ResourceOutcome`.
   - 새 줄:
     - `StreamRef`(글 `s<n>`. `as_text`와 `parse`는 진짜 본문이다).
     - `SubscribeEvent`, `MarkEvent`, `StreamItemLine`, `StreamEvent`, `LetEvent`, `ResourceEvent`.
     - `EventBody`에 `Subscribe`, `Mark`, `Stream`, `Let`, `Resource`.
   - 결과:
     - `ScopeResult`, `FileResult`.
     - `TestResult`에 `scopes`, `engine_released`, `file_setup_failed`.
     - `RunResult`에 `files`, `attachments`.
     - `FoldError`에 `TooDeep { n }`, `NotInThisStage { n }`.
     - 상수 `MAX_SCOPE_DEPTH = 64`.
2. `fold`의 골격(C-1). 계약 29c의 꼴인 줄은 번호, 원천, 꼬리 뒤를 본 다음, 자리를 보기 전에 `NotInThisStage { n }`이다.
   - 그 꼴: 새 줄 종류, `test`가 아닌 범위, 새 흐름·원인·모드, 무엇을 담은 새 멤버, `step`·`call`·`iter` 마디가 든 경로.
   - 1단계의 줄은 전과 같은 결과로 접히고, 결과의 새 멤버는 "선언 없음"이다.
   - `exit_code`는 그대로 두었다("계획과 달라진 곳" 5).
3. 빌더와 fixture(W-3, 결정 9절 행 c의 1).
   - 빌더는 새 멤버를 "선언 없음"으로 채운다. `Option`이 된 `Enter::title`과 `WaitEvent::late`는 인자 그대로이고 빌더가 `Some`으로 싼다.
   - `src/fixtures/build.rs`, `variants.rs`, `results.rs`의 리터럴에 새 멤버를 "선언 없음"으로 넣었다. 기준 기록의 바이트와 기대 값은 바뀌지 않았다.
4. `hbs_record`의 새 시험.
   - `tests/spelling`에 함수 셋: 넓힌 표 다섯 전체, 새 표 넷, `StreamRef`의 글.
   - 새 모듈 `tests/later_forms`:
     - 꼴마다 `NotInThisStage`의 번호.
     - 테스트 자체가 새 꼴인 경우.
     - 테스트 밖의 새 꼴이 `Misplaced`보다 먼저인 것.
     - 번호·원천·꼬리가 꼴보다 먼저인 것.
     - 머리의 새 멤버가 결과를 바꾸지 않는 것.
   - 잡는 변이: `of_a_later_form`의 조건 하나를 빼면 그 사례가 `Ok`나 `Misplaced`로 접혀 실패한다. 꼴 검사를 자리 뒤로 옮기면 테스트 밖 사례가 실패한다.
5. 기록 경로의 마디(결정 11절, 12절의 1).
   - `hbs_wire`의 `record_segment`(네 마디만 받던 함수)를 없앴다. 읽기는 `ScopeSeg::parse`의 일곱 마디를 모두 받는다. 쓰기는 이미 모든 마디를 쓴다.
   - `hbs_record.md` 4.1절을 함께 넓혔다.
6. 하류 적응(W-3, `step0.md` 6절의 d3).
   - `hbs_wire`:
     - `line_read.rs`는 새 멤버를 "선언 없음"으로 채운다. 줄에 그 멤버가 있으면 전처럼 모르는 멤버로 알린다.
     - `line_write.rs`는 무엇을 담은 새 멤버 열둘을 `Unencodable`로 거절한다. 담은 것을 바이트에서 빠뜨리지 않으려는 것이다. 그 멤버: `packs`, `units`, 제목 없는 `enter`, `iter`, `reason`, 엔진이 푼 동작, 읽기의 `args`, `late` 없는 `wait`, `until_met`, `hold`, `through`, `notes`.
     - 넓힌 라벨은 `hbs_record`의 철자 표로 쓰고 읽는다.
     - 시험: `tests/lines`의 경로 시험(아래 "고친 시험"), 새 모듈 `tests/widened`(새 라벨 철자 19개의 읽기와 같은 바이트 쓰기, 새 멤버 12가지와 새 줄 종류 다섯의 쓰기 거절).
   - `hbs_engine`:
     - `src/run.rs`, `src/judge.rs`의 줄 리터럴.
     - `src/port.rs`의 `Effect`에 이유를 단 `#[expect(clippy::large_enum_variant)]`("계획과 달라진 곳" 7).
     - `tests/steps`의 두 곳.
   - `hbs_run_store`: `tests/read`의 한 곳.
   - `hbs_cli`:
     - `src/run.rs`의 머리 리터럴. `packs`와 `units`는 빈 목록이고, S2-N16a와 S2-N16b가 채운다.
     - `src/text.rs`의 `FoldError` 메시지 두 줄과 그 시험.
     - `src/output.rs` 시험 모듈의 리터럴.
7. 문서 `hbs_record.md`.
   - 고친 곳: 머리말과 상태, 1절, 2절(`// 29c` 표시), 4.1절, 4.2절, 4.3절.
   - 182행: 4.5절에 값의 `as`를 적었다(OD-6, ADR 0028 D).
   - 6절: 6.1절에 새 오류와 차례를 적고, 6.4절(골격)과 6.5절(부록 C 3.3.4의 fold 규칙 B, S2-N11의 몫)을 새로 썼다.
   - 7~9절.
   - 340행과 338행: 10절의 행을 고쳤다.
   - 11.2절, 12절, 14절의 23~33, 새 15절.

**고친 1단계·1부 시험(수용 기준 2)과 계획 항목**

- W-3(모양만 바뀌었고 기대는 그대로다):
  - `hbs_record/tests`의 `builders`, `exit`, `verdicts`, `properties`, `results`, `steps`, `support/record.rs`. `properties`는 1단계 줄에서 새 `FoldError` 변형이 나오면 실패한다.
  - `hbs_engine/tests/steps`, `hbs_run_store/tests/read`, `hbs_cli/src/output.rs`의 시험 모듈.
- 결정 11절과 12절의 1(계약 29c가 기록 경로를 넓힌다): 1부 수정 회차의 시험 하나의 기대가 바뀌었다.
  - `hbs_wire/tests/lines`의 `a_record_path_takes_only_the_four_segments_of_the_frozen_record_core`를 `a_record_path_takes_every_segment_of_a_step_path`로 바꿨다.
  - 같은 입력이 이제 그 마디로 읽히고 같은 바이트로 다시 쓰인다. 마디가 아닌 글은 전처럼 `WrongType { field: "path" }`다.
  - 그 시험 자신이 "until contract 29c widens the record path"라고 적었다.
- 그 밖의 1단계·1부 시험은 고치지 않았다.

**계획과 달라진 곳과 이유**

1. `until_met`과 `engine_release`는 부록 C 3.3.3의 표면대로 참거짓이다. 3.3.1의 철자 표 목록에 든 `WaitUntil`은 라벨 타입으로 두지 않았다. 한 낱말짜리 멤버(`until` = `met`, `release` = `engine`)로 4.3절에 적었다(14절의 33).
2. 머리 팩 항목의 `state`는 닫힌 라벨이 아니라 `String`이고, 레지스트리 상태 표의 철자를 그대로 지닌다.
   - 이유: 상태 이름은 계약 26(행 f)이 정한다(OD-46). `ux.md` 3절에 그 낱말이 아직 없고, 3단계가 상태를 더한다.
   - 다른 계약의 고정 철자를 글로 지니는 선례는 `RefusedDiagnostic::kind`다(14절의 23).
3. `units`의 항목은 선언한 팩을 함께 지닌다(`PackUnit { pack, unit }`). 계획에는 "(symbol, dimension name, factor)"만 있다.
   - 이유: `UnitTable::with_units`는 팩마다의 선언을 받고, 팩 차원은 그 팩의 선언만 받는다. 팩이 없으면 머리에서 단위 표를 다시 지을 때 팩을 짐작해야 한다(14절의 25).
4. 읽지 않은 팩 자리는 `PackItem::NotRead { place }`이고, 줄에서 {`place`, `state`: `not_read`}다. 새 입력 종류의 철자 `import`, `procedure`, `listed_dut`는 이 행이 정했다(14절의 24, 27).
5. `exit_code`의 건너뜀 행을 진짜 본문으로 넣지 않았다.
   - 부록 C 3.3.6과 3.3.4 규칙 6: 모두 건너뛴 실행은 3이다.
   - 그런데 1단계 시험 `hbs_record/tests/exit/mod.rs`의 `no_test_is_3_and_the_weightless_words_are_0`이 `Skipped` 테스트 하나의 결과를 0으로 박아 두었다.
   - W-1이 그 기대를 바꾸지 못하게 하고, 그 시험은 W-4 목록에 없다. 그래서 규칙은 `hbs_record.md` 6.5절과 7절에 S2-N11의 몫으로만 적었다.
6. `FoldError`의 새 변형 둘 때문에 `hbs_cli/src/text.rs`에 메시지 두 줄을 더했다. 1단계 흐름에서는 나오지 않는다. `hbs_cli.md` 8.4절은 범위 밖이라 고치지 않았다.
   - `hbs: <기록>: 기록이 아니다: 범위가 64겹보다 깊은 줄(n <n>)`
   - `hbs: <기록>: 쓸 수 없음(이 단계에 없음): 이 단계가 접지 않는 줄(n <n>)`
7. `EventBody`가 384바이트(머리 376바이트)가 되어 `hbs_engine::Effect`가 `clippy::large_enum_variant`에 걸렸다. `Effect`에 이유를 단 `#[expect]`를 붙였다. 줄을 상자에 넣으면 계약 21의 표면이 바뀌고, `clippy.toml`은 보호 경로다.
8. `hbs_wire`의 쓰기 거절은 `Unencodable`이다. 자세한 것에 그 멤버 이름과 "a member of contract 29c this version does not write yet"을 적는다.
   - 부록 C의 `WireError::NotInThisStage`는 행 e2가 되살린다.
   - `hbs_wire.md` 8절(행 e2의 문서)에, 이 행이 바꾼 것이 코드와 어긋나지 않게 한 글머리를 적었다.
9. `MAX_SCOPE_DEPTH`는 64(`hbs_script::MAX_DEPTH` 16의 네 배)다. 이 단계의 fold는 범위를 겹치지 않으므로 `TooDeep`은 어느 입력에서도 나오지 않는다. 골격이고, 본문은 S2-N11이 쓴다(14절의 29).
10. `files`와 `attachments`의 뜻은 `hbs_record.md` 6.5절 끝에 적었다. 1단계 기록에서는 둘 다 `[]`다.

**주도 세션에 넘길 요청**

1. 건너뜀 규칙(부록 C 3.3.4 규칙 6): S2-N11이 1단계 시험 `no_test_is_3_and_the_weightless_words_are_0`의 `Skipped` 두 행을 W-4처럼 넘김으로 고치게 할지 정해 달라. 계획 2절의 19와 계약 50의 종료 코드 3이 이 규칙에 기댄다.
2. 위 6의 두 메시지를 `hbs_cli.md` 8.4절에 행으로 넣어 달라(계약 50, S2-C3 행 i3).
3. 행 f의 지시에 적어 달라: 기록 머리는 팩의 `state`를 그 행이 정한 철자의 글로 싣는다. 기록 쪽에 닫힌 표가 필요하면 그 뒤의 꾸러미가 `hbs_record`를 넓힌다.
4. 머리의 멤버 둘은 어느 행에도 주어지지 않았고, 이 행은 더하지 않았다(14절의 32). 어느 행이 더할지 정해 달라.
   - 선택: OD-66 (a)의 "the header carries the selection as written".
   - 이미지 해시: 설계 7장.
5. `Value::Path`(이미지 값 포함)와 `Value::Role`은 OD-6의 `as` 목록에 없어서 기록 철자가 없다. `s2_flash`의 `probe.load image=…` 줄이 이 값을 담으므로, 행 j1이 그 기록을 쓰기 전에 철자가 정해져야 한다(14절의 31).
6. 행 e2의 지시에 적어 달라:
   - 29c 멤버의 쓰기 거절을 `WireError::NotInThisStage`로 바꿀지.
   - `hbs_wire.md` 8절의 이 행의 글머리를 그 행이 이어 쓴다.
   - 머리에서 단위 표를 지을 때 `PackUnit::pack`을 `with_units`의 팩으로 쓴다.
7. 행 f와 S2-N11의 지시에 적어 달라: `MAX_SCOPE_DEPTH`(64)가 행 f의 `MAX_CALL_DEPTH`로 만들 수 있는 가장 깊은 계획보다 얕지 않은지 본다.
8. `report.md`가 없었고 하네스가 이 에이전트의 보고 파일 쓰기를 막았다. 이 메시지를 그 파일로 옮겨 달라. 행 d1, d2의 보고도 그 파일에 없다.

### gate 출력

```
[gate] Paths: 147 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 232 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 301 include_str!/include_bytes! call(s) in 11 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 924 files outside legacy/ (922 text, 2 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 181 time(s)
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_run_store, hbs_sim, hbs_simhost, hbs_wire]; crate entries [hbs_bench, hbs_files, hbs_catalog, hbs_record, hbs_sim, hbs_wire, hbs_run_store, hbs_script, hbs_plan, hbs_engine, hbs_simhost, hbs_cli, hbs_testkit]; readers of changed files [...]; unresolved readers []
[gate] Compiled sources: 1025 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned; 229 compile-time read(s) of files outside their crate, each named in its source
> cargo test -j 2 -p hbs_bench -p hbs_catalog -p hbs_cli -p hbs_engine -p hbs_files -p hbs_plan -p hbs_record -p hbs_run_store -p hbs_sim -p hbs_simhost -p hbs_wire -p hbs_script -p hbs_testkit --all-features --locked
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

이 gate는 마지막 트리 그대로, 커밋 바로 앞에 돌렸다. `fmt --all`은 그 전에 돌렸다.

### 계약과 다른 점, 남은 것
위 "계획과 달라진 곳" 1~10, 요청 1~8.

### 의존성과 lock 변경
없음

---

## 부록 행 e1

## S2-C2 보고
- rev: 14 | package: S2-C2 | status: done (행 e1까지. 행 e2, f, g는 남았다)
- branch: pkg/S2-C2 | commit: a2dbc73ad89e3d6ffd5f83ecd60b7d46a941477d | gate: PASS

### 변경 요약

#### 행 e1

- 커밋: `a2dbc73ad89e3d6ffd5f83ecd60b7d46a941477d` (`S2-C2: 행 e1 (계약 24의 쌍둥이 모델, 모델 효과, ecu_a.sim.toml)`). 앞 커밋은 행 d3의 `91e0dbc`다.
- 한 일
  - `hbs_sim`, 계약 24의 표면(`hbs_sim.md` 2.1절):
    - 새 타입 `TwinEvent { role, reading, at, fields }`, `TwinOpened { groups, channels, rating }`(새 파일 `src/event.rs`).
    - 새 갈래 `SimError::EventOverflow { limit }`.
    - `World::next_event_time`은 진짜 본문이다. 기다리는 규칙의 활성화 시각을 답한다.
    - `take_events`, `pending_events`도 진짜 본문이다. 세계의 사건 줄을 내어 주며, 이 단계에는 줄이 언제나 비었다.
    - `opened`는 단계 골격이고 `NotInThisStage`를 돌려준다.
    - `NotInThisStage`의 설명을 넓혔다.
  - `hbs_sim`의 단계 거부(4.6절, 계획 W-2 (b)). 행 d2의 쌍둥이 꼴에 더해, 아래 꼴을 만나면 `World::new`가 `NotInThisStage`로 답한다.
    - 쌍둥이 항목이 있는 멤버 가운데 인자가 있는 읽기.
    - 쌍둥이 항목이 있는 동작 가운데 계약 22 값 타입(`Bytes`, `Address`, `Path`, `Image`, `Role`, `Unit`)의 인자가 있는 것.
    - 모델의 `Emit`, `Put` 효과. 1단계에는 `Unsettled { at: 0 }`이던 자리다.
    - 읽기 인자가 있는 모델 조건. 이것도 1단계에는 `Unsettled { at: 0 }`이었다.
    - 1단계의 타입과 모델이 받는 답은 바뀌지 않았다.
  - `hbs_bench`의 모델 파일: `RuleEffect::Emit { role, reading, fields: Vec<(Option<Name>, Spanned<String>)> }`, `RuleEffect::Put { role, table, key, value }`(부록 B D-3.6).
    - `decode_model.rs`는 고치지 않았다.
    - `emit`은 1단계 시험이 박은 `not-supported-yet`을 지킨다(W-2 (a)).
    - `put`은 1단계의 입력이므로 S2-N7까지 1단계의 답 `key-unknown`을 지킨다(W-1, `hbs_bench.md` 5.2절).
  - 자료 `fixtures/s2/example/duts/ecu_a.sim.toml`: 2123바이트, 50줄, 판 필드 `schema = 1`, 규칙 여덟. 첫 규칙은 설계 14장의 블록과 바이트까지 같다. 다이제스트는 `fixtures/s2/digests/model.txt`에 있다. 각 규칙의 까닭은 `hbs_bench.md` 5.3절의 표에 있다.
    - `M1`: 설계 14장의 규칙.
    - `M2`: 디버거 없이 부팅한다(S1).
    - `M3`: `[identify]`가 읽는 신원 값 `memory[0x1FFF0000] = 0xEC0A0001`(S2).
    - `M4`: 처음 값 `boot_state = 0`.
    - `M5`, `M6`: 이미지가 돌면 400 ms에 RAM 표식 `0xCAFE0001`, 500 ms에 `boot_state = 3`(S2, 설계 14장의 둘째 테스트).
    - `M7`: 전원이 들어온 순간의 프레임 `0x700`. S3의 "창 이전" 프레임이다.
    - `M8`: 전원이 들어온 뒤 100 ms의 프레임 `0x123`(S3).
  - fixture(`hbs_bench::fixtures`): `TEXT_SIM_ECU_A`, `TEXT_DIGESTS_MODEL`, `digest_sim_ecu_a()`, `sim_ecu_a()`. `sim_ecu_a()`는 S2-N7 뒤의 복호기가 낼 모델이고, 효과의 글은 파일 안의 범위를 가진다.
  - 문서 `hbs_sim.md`: 1~16절을 계약 24로 넓혔다. 17~27절(호스트, 행 i2)은 건드리지 않았다.
    - 머리와 1절의 근거.
    - 2.1절 표면과 골격 표, 3.1절 세계.
    - 4.6절 확인: 이 단계의 것과 S2-N10 뒤의 것.
    - 5.5절 호출.
    - 6.4절 활성화의 효과, 쌍둥이 규칙, 블록, 사건의 차례, 다음 바뀜 시각.
    - 7.3절 조건, 8~12절에 더한 줄.
    - 기준 표 13.6~13.14절: 세계 `E`의 시작과 `opened`, S1·S2·S3의 호출, 트립과 한 시각의 사건 차례, 펄스, 정격, 표와 마스크.
    - 14.1절(S2-N10이 닫을 것), 15절, 16절 21~34.
  - 문서 `hbs_bench.md`: 2절의 `RuleEffect`, 5절 표의 `emit`·`put` 줄, 5.1~5.4절(S2-N7 뒤의 키, 이 단계의 답, 예제 모델, 계획보다 더 정한 것), 1절과 9절의 한 줄씩.
  - `hbs_sim` 시험:
    - `tests/s2_surface`: 새 타입의 파생 trait과 공개 필드, 새 함수 넷의 시그니처, `opened`의 골격, 계약 24의 꼴이 없는 세계의 빈 사건 줄.
    - `tests/next_change`: `next_event_time`이 한계와 그 끝값, 가장 이른 활성화, 사라진 활성화, `u64` 밖의 활성화를 맞게 답한다.
    - `tests/twin_forms`에 더한 시험 둘. 하나는 인자가 있는 멤버의 항목, 다른 하나는 모델의 `emit`·`put`·읽기 인자 조건과 std 다섯에 `sim_ecu_a()`를 붙인 세계다.
    - `tests/premises_s2`: 13.6~13.14절의 표가 기대는 fixture의 사실.
    - `tests/surface`: 갈래 목록에 `EventOverflow`를 더했다.
  - `hbs_bench/tests/ecu_a_model`: 첫 규칙이 설계 14장의 블록과 같다, 파일의 바이트 성질, fixture의 규칙마다 조건·지연·효과·범위가 글과 같다, 시나리오가 기대는 사실, 프로필이 이 파일을 가리킨다, 다이제스트 파일.
  - `hbs_files/tests/model_file`: 바이트의 SHA-256이 `model.txt`와 fixture의 값과 같다, `parse_toml`이 파일을 읽는다.
  - 하류 적응: `crates/hbs_simhost/src/text.rs`의 `sim_error`에 `EventOverflow`의 글을 더했다. `SimError`는 `#[non_exhaustive]`가 아니어서 빠짐없는 `match`가 깨지기 때문이다.
    - 같은 함수에서 행 d2가 쓴 `NotInThisStage`의 글을 고쳤다. 줄 이음이 잘못되어 공백이 서른 개쯤 든 글이었다.
    - `hbs_engine`, `hbs_simhost`, `hbs_cli`의 시험은 고칠 것이 없었다.
- 계획과 달라진 곳과 이유
  1. `take_events`, `pending_events`, `next_event_time`은 진짜 본문이다. 부록 B의 스케치는 앞의 둘을 S로 적었지만, 둘 다 골격을 돌려줄 갈래가 없는 함수다(계획 C-1의 첫 줄). `next_event_time`은 계획 2절의 6이 말한 `next_activation` 그대로다(`hbs_sim.md` 16절 21).
  2. 사건 줄의 상한 상수는 아직 두지 않았다. 이 단계에는 사건을 내는 꼴이 없으므로 그 상수는 쓰이지 않는다(AGENTS 10). 갈래 `EventOverflow`와 그 뜻만 두었고, S2-N10이 상수를 이유와 함께 둔다(16절 24).
  3. 행 e1의 소유 경로 밖에서 고친 것(모두 꾸러미 범위 안이다):
     - `crates/hbs_bench/src/fixtures/mod.rs`: 새 fixture의 `pub use` 한 묶음과 머리 주석 한 항목.
     - `crates/hbs_bench/tests/hbs_bench.rs`, `crates/hbs_sim/tests/hbs_sim.rs`: 모듈 줄.
     - `crates/hbs_files/tests/hbs_files.rs`와 새 `tests/model_file/`: 다이제스트의 SHA-256은 `sha2`를 가진 `hbs_files`에서만 계산된다. 행 d2의 `std_pack_files`와 같은 자리다.
     - `crates/hbs_simhost/src/text.rs`: 위의 하류 적응.
     - `docs/interfaces/hbs_catalog.md` 18절의 한 줄: "`SimError`의 두 갈래는 `hbs_sim.md` 8절의 표에 아직 없다"는 문장이 이 행으로 참이 아니게 되어 고쳤다.
  4. `ecu_a.sim.toml`에 `fixtures/README.md`가 적은 판 필드 `schema = 1`을 두었다. 설계 14장의 블록과 1단계 모델 파일에는 이 키가 없다(없으면 1이다, OD-21). 첫 규칙은 그래도 설계 14장의 블록과 바이트까지 같다.
  5. 모델의 규칙은 계획 1.2절과 부록 B D-3.6이 말한 것(신원 값, `boot_state = 3`, RAM 표식)에 셋을 더했다(`hbs_bench.md` 5.4절 5, 6).
     - `M2`: S1은 `probe`를 쓰지 않아 `probe.state`가 `disconnected`에 머문다. 설계 14장의 규칙만으로는 배너가 나지 않는다.
     - `M4`: `wait until`의 표본이 부팅 전에도 값을 갖게 한다.
     - `M7`: 계획 1.3절의 `s3_cycle`이 증명할 "a frame before the barrier"를 낸다. 그 id `0x700`은 S3의 필터 `id=0x123`에 맞지 않는다. 부록 C 1절이 "기대를 채울 장벽 앞의 항목"을 실제 시뮬레이터가 내지 않는 것(재생 상대의 몫)으로 적었기 때문이다.

### 수용 기준별 근거

#### 행 e1

- 1(골격, fixture, 진짜 함수의 시험, 자료 파일의 자기 시험, `NotInThisStage`의 자리):
  - 골격이 컴파일되고 `sim_ecu_a()`가 값을 돌려준다.
  - 진짜 본문의 시험은 `next_change`(`next_event_time`)와 `s2_surface`(`take_events`, `pending_events`)다.
  - 자료 파일의 자기 시험은 `ecu_a_model`(`ecu_a.sim.toml`)과 `model_file`(`model.txt`, SHA-256)이다.
  - `NotInThisStage`는 `hbs_sim.md` 2.1절의 골격 표와 4.6절의 목록에만 있다.
  - 핵심 gate PASS.
- 2(1단계와 1부의 시험): 바꾼 1단계 시험은 `hbs_sim/tests/surface`의 갈래 목록 하나다. 새 갈래 `EventOverflow`가 빠짐없는 `match`를 깨기 때문이고, 행 d2도 같은 자리를 고쳤다(W-3의 모양 바뀜). 그 밖의 시험은 그대로 통과한다.
- 3(다섯 타입에 각각 쌍둥이 모델): 쌍둥이의 데이터는 행 d2의 것이다. 이 행은 다섯을 돌리는 세계의 뜻(4.6~7.3절)과 그 세계의 기준 표(13.6~13.14절)를 적고, 그 표가 기대는 사실을 `premises_s2`로 본다.
- 4(설명 문서): `hbs_sim.md` 1~16절과 `hbs_bench.md` 5절에 넓힌 표면, 보장(9절 9~13), 가정하면 안 되는 것(10절), 이 단계에 없는 것(11절), 출처(1절의 근거와 16절)를 적었다.
- 5(소유 경로): 위의 "계획과 달라진 곳" 3번이 소유 밖의 경로를 모두 적는다.

### 설계 결정과 이유

#### 행 e1

계약의 글자가 정하지 않아 정한 것은 `hbs_sim.md` 16절 21~34와 `hbs_bench.md` 5.4절 1~7에 이유와 함께 적었다.

- 세계는 타입이 선언한 기본값(`default`)도 채우지 않는다.
- `Lookup`이 든 식은 읽기의 값과 사건의 필드에서만 받는다.
- 고르기의 되풀이는 (규칙의 상태, 변수, 표)로 본다.
- 블록(`later`)의 식은 블록의 시각에 계산하고, 블록을 잡은 호출의 인자를 쓴다.
- "모름" 낱말의 규칙은 모델 조건에만 걸린다.
- 모델의 글을 타입으로 읽는 표를 정했다.

### gate 출력

```
[gate] Compiled sources: 1036 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned; 231 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### 계약과 다른 점, 남은 것

#### 행 e1

없음. 계획과 달라진 곳은 위 "변경 요약"에 적었다. 계약 24의 본문은 S2-N7(모델 복호)과 S2-N10(쌍둥이 세계)이 쓴다.

### 의존성과 lock 변경

없음.

### 리드에게 요청

#### 행 e1

1. `hbs_sim.md` 16절 21~34와 `hbs_bench.md` 5.4절 1~7을 계약 24가 병합될 때 확인해 주기를 요청한다.
2. **타입이 선언한 기본값을 누가 채우는가.** 세계는 채우지 않는다(1단계 5.2절, 16절 27).
   - 그래서 `mask`를 쓰지 않은 `probe.read32 addr=0x20000000`(S2, 설계 14장)에 쌍둥이가 답하려면, 엔진이나 계획이 `mask = 0xFFFFFFFF`를 채워 보내야 한다. 채우지 않으면 13.14절 3행대로 `Rejected`다.
   - 가드와 기록이 실제로 보낸 값을 보아야 하므로 계약 25(결합)나 29d(엔진)의 몫으로 보인다. S2-C3(행 h1, i1)의 지시에 넣기를 요청한다.
3. **"모름" 낱말의 규칙.** `hbs_catalog.md` 16.8절과 계획 3.2절은 "쌍둥이와 DUT 모델의 `when`"이라 적었다.
   - 그러나 쌍둥이 조건의 왼쪽은 변수이고, 변수는 `not_known`을 선언하지 않는다. 그래서 이 행은 규칙을 모델 조건에만 걸었다(16절 30, OD-33).
   - 이 읽기의 확인을 요청한다. 확인되면 `hbs_catalog.md` 16.8절의 그 문장을 좁혀 주기를 요청한다. 행 d2의 문서이므로 이 행은 고치지 않았다.
4. **모델 조건의 왼쪽이 사건 읽기일 때.** 부록 B D-3.6은 `operand-not-allowed`라 적었다.
   - 그러나 모델 복호기는 타입을 모르고, `hbs_sim`은 진단을 내지 않는다. 세계는 1단계 그대로 `UnknownName`으로 거부한다(16절 33).
   - 진단이 필요하면 그 주인(계약 25의 사전 점검 같은 곳)을 정해 주기를 요청한다.
5. **S2-N10의 범위.** `SimError::NotInThisStage`를 없애면 `crates/hbs_simhost/src/text.rs`의 그 갈래 줄이 컴파일되지 않는다. S2-N10의 범위에 그 줄을 넣어 주기를 요청한다(`hbs_sim.md` 14.1절). S2-N10에 넘기는 시험:
   - `hbs_sim/tests/twin_forms/`.
   - `tests/s2_surface/`의 `opened_answers_the_stage_stub`과 `a_world_without_forms_of_contract_24_has_no_events`.
   - `tests/surface/`의 갈래 목록.
6. **S2-N7에 넘기는 시험.** 아래 시험은 S2-N7에서 새 답을 받는다(`hbs_bench.md` 5.1절). S2-N7의 지시에 넘김으로 적어 주기를 요청한다.
   - `hbs_bench/tests/model_findings`의 `emit_is_not_supported_yet_on_the_key_and_the_file_gives_no_value`.
   - 읽기 인자와 계약 22의 값 꼴을 받게 되는 `is_model_form`의 단위 시험(`src/decode_model.rs`의 `every_later_form_of_a_condition_is_no_model_form`).
   - `model_findings`의 `contains`, `+-` 사례(457~470행).
7. **설계 14장의 `boot.hbt`는 시뮬레이션되지 않는다.**
   - `debugger@1`의 쌍둥이에 `reset` 항목이 없어(`hbs_catalog.md` 17.2절, 행 d2) `probe.reset mode=halt`가 `Unsupported`다(13.9절 13행).
   - 그런데 설계 14장 "일어나는 일" 2는 시뮬레이션 실행이 종료 코드 0으로 끝난다고 적는다. OD-3 (a)로 실행 기준은 없다.
   - 쌍둥이에 `reset` 항목을 더할지(행 d2의 파일), 설계 14장을 고칠지 판단을 요청한다.
8. **행 g와 j1에 줄 입력.**
   - S3에서 `M7`의 프레임은 프레임 스트림의 구독이 생긴 뒤(둘째 반복부터) 장벽 앞에 놓인다(13.10절).
   - `M3`, `M4`는 시각 0에 `World::new` 안에서 쓴다.
   - S1의 배너는 `ign.close` 뒤 300 ms에 나고, 250 mA의 전류도 그때부터다.
9. **단계 끝의 문서 정리.** 설계 14장은 모델을 규칙 하나로 적는다. 파일은 판 필드와 규칙 일곱을 더했고, 설계 14장의 둘째 테스트가 그 규칙에 기댄다. S2-C 결정 7절의 문서 정리에 넣어 주기를 요청한다.

---

## 부록 행 e2

## S2-C2 보고
- rev: 14 | package: S2-C2 | status: done (행 e2. 행 d1~e1의 보고는 이 파일에 없다)
- branch: pkg/S2-C2 | commit: ee51e2840b0ec54cad39d221f473b5e894475eb4 | gate: PASS

### 변경 요약

#### 행 e2

- **커밋**: `ee51e2840b0ec54cad39d221f473b5e894475eb4`, 메시지는 `S2-C2: 행 e2 (계약 29b: hbs_wire 본문, 29c의 저장 부분, wire-fields 정책)`. 행 e1 `a2dbc73` 위에 올렸다. 작업 트리는 깨끗하다.
- **한 일**
  - **`hbs_wire`, 계약 29b(부록 C 3.2)**
    - `Method`에 묶음 B의 다섯을 더했다: `DeviceSubscribe`, `DeviceMark`, `DeviceCredit`, `DeviceEvent`, `Log`. `ALL`은 13이 되었다.
    - `MessageClass`에 `Flow`, `Lossy`를 더했다. 새 `Direction`, `MessageKind`와 `Method::direction`, `kind`는 진짜다.
    - 본문 구조체를 더했다: `Subscribe`, `Subscribed`, `Mark`, `Marked`, `Credit`, `EventItem`, `DataValue`, `Through`, `Event`, `LogLevel`(진짜 철자 표), `Log`. `EVENT_ITEMS_MAX`는 32다.
    - 본문 일곱의 `Body::encode`/`decode`, `data_from_wire`, `data_to_wire`는 골격이다. 골격은 `WireError::NotInThisStage`와 `ValueFault::NotInThisStage`를 돌려준다.
  - **값의 `as`(OD-6, ADR 0028 D)**
    - 철자 표 `ValueKind`(`text int bool bytes address`)는 진짜다.
    - `ArgValue`, `ValueOut`, `DataValue`에 `kind: Option<Known<ValueKind>>`를 더했다.
    - `ArgValue::value`는 `RawJson`이 되었다. 참거짓 인자는 JSON 참거짓이라 `String`에 담을 수 없다.
    - 이 판은 `as`를 쓰지 않는다(`Unencodable`). 받은 `as`는 모르는 멤버로 알린다. 본문은 S2-N12다.
  - **`ratings`의 내용(부록 B OD-D-10)**: 한계 종류를 키로 하는 객체 {`min`?, `max`}다. `ratings_from_wire`(호스트)와 `ratings_to_wire`(시뮬레이터)는 골격이다.
  - **계약 29c의 저장 부분**
    - `record::encode_line`, `decode_line`이 단위 표 인자를 받는다.
    - `record::unit_table(header)`(진짜)가 머리의 `units`로 표를 짓는다.
    - `hbs_run_store`의 `read_run`과 `RunStore::append`는 표를 스스로 짓는다. 처음 머리의 표를 쓴다.
    - `RunStore::append_attachment`, `read_attachment`는 골격이고 `StoreError::NotInThisStage`를 더했다.
  - **보호 파일**: `tools/policy/wire-fields.txt`에 `through_ns`, `mark_seq`를 더했다.
  - **`hbs_wire.md`**
    - 고친 곳: 제목, 상태, 근거, 2절 표면, 10~12절, 14절의 동결 규칙. 16절에 24~33을 더했다.
    - 새 절: 4.1절 `as`, 6.1절 V1~V6, 8.1절 기록의 단위 표.
    - 새 17절: 묶음 B의 메시지 표, B1~B17, `ratings`의 내용, 받은 뒤와 가정하면 안 되는 것, 모양 바뀜, 진짜와 골격, 하류에서 맞춘 곳, S2-N12가 닫는 것.
  - **`hbs_run_store.md`**: 상태, 표면, 3·5·6·7·8·9·11절을 고쳤고 13절에 13~16을 더했다. 새 14절은 단위 표, 첨부 파일, S2-N13이 닫는 것이다.
  - **하류 적응(W-3, 동작은 그대로)**
    - `hbs_cli` 시험의 `decode_line` 호출 다섯(결정 8절)에 제품 표를 넘긴다.
    - `hbs_cli` src: `WireError`/`StoreError` `match` 셋(`text.rs` 둘, `why.rs`)과 `link.rs` 시험 모듈의 `Method` `match`.
    - `hbs_simhost/src/session.rs`: 묶음 B 메서드는 `params`를 보기 전에 `unsupported`로 답한다. 1단계와 같은 답이다.
    - `hbs_simhost/src/text.rs`의 `match` 둘, 시험 `tests/support/`의 `ArgValue` 리터럴, `tests/premises/`의 둘.
  - **새 시험**: `crates/hbs_wire/tests/bundle_b/mod.rs`(10개), `crates/hbs_run_store/tests/attachments/mod.rs`(2개), `crates/hbs_cli/src/text.rs`의 `the_stage_stubs_of_contract_29_say_not_in_this_stage`.
- **계획과 달라진 곳과 이유**
  1. **소유 경로 밖을 고쳤다.** 계획 7.1절의 행 e2 소유 경로 밖인 `hbs_simhost`(src `session.rs`, `text.rs`, 시험 `support`, `premises`)와 `hbs_cli` src(`text.rs`, `why.rs`, `link.rs`의 시험 모듈)를 고쳤다. 모두 `scope.txt` 안이다. 이유는 둘이다.
     - 부록 C 3.2.2의 표면이 `#[non_exhaustive]`가 아닌 열거(`Method`, `WireError`, `ValueFault`, `StoreError`)를 넓혀서, 그 `match`들이 컴파일되지 않았다.
     - `Method::parse`가 `device.subscribe`를 알게 되었다. 1단계 `sim_faults`의 답(`unsupported`)을 지키려면 시뮬레이터 호스트의 갈래를 맞춰야 했다.
     - 근거는 brief의 "컴파일하려고 바꿔야 하는 곳은 가장 작게"와 W-3이다.
  2. **고친 1단계 시험.** W-4 목록 밖이다. 부록 C 3.2.2의 "Method gains ... ALL: [Method; 13]"과 `class` 표가 강제했다. 기대하는 답(오류 종류와 바이트)은 그대로다.
     - `hbs_wire/tests/pin/`:
       - `the_methods_of_bundle_a_are_spelled_as_frozen`: `ALL`의 앞 여덟과 견준다.
       - `a_name_outside_bundle_a_is_no_method`는 `a_name_outside_bundles_a_and_b_is_no_method`가 되었다. 묶음 B 이름 다섯을 빼서 `bundle_b`로 옮겼다.
       - `only_device_safe_is_urgent`: 묶음 A만 본다.
     - `hbs_wire/tests/transcripts/`의 단언 하나: `device.subscribe`는 묶음 A의 표 밖이다.
     - `hbs_simhost/tests/premises/`:
       - `only_sim_faults_holds_error_replies_and_they_answer_the_requests_of_the_table`: 표의 첫 항목 `None`이 `Some(DeviceSubscribe)`가 되었고, 묶음 A 밖은 `ALL`의 앞 여덟로 가른다.
       - `every_error_answer_has_the_kind_of_section_22_for_its_request_and_no_detail`: 묶음 B 메서드도 `unsupported`를 기대한다.
     - 그 밖의 변경은 기계적이다: 제품 표 인자, 리터럴의 `kind: None`과 `RawJson`.
  3. **묶음 A 구조체의 모양을 바꿨다.** `ArgValue::value`를 `String`에서 `RawJson`으로 바꾸고, `ArgValue`와 `ValueOut`에 `kind`를 더했다.
     - 29b 표면(부록 C 3.2.2)은 `DataValue`에도 `as`를 두지 않았다. 그러나 계획 2절의 9, OD-6, ADR 0028 D는 `as`를 세 자리(기록, `values`/`args`, `data`)에 두고 참거짓 인자를 JSON 참거짓으로 정했다.
     - 1단계 줄의 바이트는 그대로다.
     - 받은 인자는 이제 받은 JSON 글 그대로(이스케이프도 그대로) 지닌다.
  4. **`ratings_from_wire`와 `ratings_to_wire`를 더했다.** 계획은 `ratings`의 내용을 29b에 두고 `OpenedRole::ratings`를 "typed by unit 29b from the open reply"로 적었지만 함수는 적지 않았다. 필드 이름은 `hbs_wire`에만 있어야 하므로 함수가 필요했다.
  5. **`read_attachment`에는 `units` 인자가 없다.** 계획대로 표를 스스로 짓는다. 반환은 부록의 `Vec<EventBody>` 그대로다.
  6. **"그 글을 지닌 값"은 넣지 못했다.** 계획이 머리가 선언하지 않은 기호에 요구한 것인데, 그 값의 타입이 없다(요청 1). 그래서 1단계의 답 `WrongType { field: "unit" }`을 지켰다. `hbs_wire/tests/lines/`가 그 답을 박아 두었다(W-2 (a)).

### 수용 기준별 근거

행 e2에 해당하는 것만이다.

1. **골격, 시험, gate.**
   - 골격이 컴파일되고 핵심 gate가 통과한다. 하류 `hbs_simhost`, `hbs_cli`, `hbs_testkit`도 함께 돈다.
   - 진짜인 것의 시험은 `tests/bundle_b/`에 있다: `Method`의 철자, 방향, 종류, 칸; `LogLevel`; `ValueKind`; `EVENT_ITEMS_MAX`; `unit_table` 두 사례; `as`를 쓰지 않음과 모르는 멤버로 읽음; 인자는 JSON 문자열이라는 규칙.
   - 머리의 표로 쓰고 읽는 것은 `hbs_run_store/tests/references/`가 1단계 기준 기록 아홉으로 본다(제품 표).
   - 골격의 `NotInThisStage` 시험: 본문 일곱(손으로 쓴 본문), `data_*`, `ratings_*`, 첨부 둘.
   - `NotInThisStage`는 부록 C 3.2.2와 3.3.5가 S로 적은 자리에만 있다.
   - 이 행에는 자료 파일이 없다. 대화록과 변형 줄은 S2-C3 행 j2의 몫이다.
2. **1단계 시험.** 고친 것은 위 "계획과 달라진 곳과 이유" 2에 모두 적었다.
3. 행 d2, e1, g의 몫이다.
4. **설명 문서.**
   - `hbs_wire.md`: 넓힌 표면은 17절, 보장은 10절의 9·10, 가정하면 안 되는 것은 17.4절, 이 단계에 없는 것은 12절과 17.6·17.8절, 출처는 1절과 16절이다.
   - `hbs_run_store.md`: 14절이다.
5. **범위.** 소유 경로 밖은 위의 하류 적응뿐이고 모두 `scope.txt` 안이다.

### 설계 결정과 이유

전부는 `hbs_wire.md` 16절의 24~33과 `hbs_run_store.md` 13절의 13~16에 있다. 요점은 이렇다.

- **`as`의 Rust 모양.** 필드 이름은 `kind`다(`as`는 예약어). 타입은 `Option<Known<ValueKind>>`이고 `unit` 뒤에 쓴다. 본문에서 모르는 철자는 `Known`에 지닌다(부록 C 3.2.3).
- **`ratings`는 종류를 키로 하는 객체다.** 1단계 세션의 `"ratings":{}`가 "알린 정격 없음"으로 그대로 서고, 종류마다 하나라는 규칙이 같은 키 거절로 선다.
- **단위 표는 처음 머리의 것이다.** 저장소(쓰기)와 `read_run`(읽기)이 같은 규칙이어야 `append` 뒤 `read_run`이 같은 사건을 준다. 머리 줄에는 양이 없어 어느 표로 읽어도 같다. `with_units`의 문제는 따로 알리지 않는다: 빠진 기호는 그 기호를 쓰는 줄에서 드러난다.
- **시뮬레이터 호스트는 묶음 B 메서드를 `params`를 보기 전에 `unsupported`로 답한다.** 1단계에서 "묶음 A 밖의 메서드"가 받던 답과 같은 자리다.
- **`hbs_cli`의 `NotInThisStage` 글**은 행 d3의 앞선 예를 따랐다: `쓸 수 없음(이 단계에 없음): …`. 그 행은 계약 50(S2-C3 행 i3)이 쓴다.

### gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C2\scope.txt base=f216108b91d2c7d0e2390ccb575d15e46602feb7; 186 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 186 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 233 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 304 include_str!/include_bytes! call(s) in 11 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 934 files outside legacy/ (932 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 227 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_run_store, hbs_sim, hbs_simhost, hbs_wire]; crate entries [hbs_bench, hbs_files, hbs_catalog, hbs_record, hbs_sim, hbs_wire, hbs_run_store, hbs_script, hbs_plan, hbs_engine, hbs_simhost, hbs_cli, hbs_testkit]; readers of changed files [hbs_bench (fixtures/s2/digests/example.txt, fixtures/s2/digests/model.txt, fixtures/s2/example/.hbstudio/packs/acme.relay8/pack.toml, fixtures/s2/example/.hbstudio/packs/acme.relay8/relay8.driver.toml, fixtures/s2/example/benches/desk3.bench.toml, fixtures/s2/example/duts/ecu_a.dut.toml, fixtures/s2/example/duts/ecu_a.sim.toml, fixtures/s2/example/duts/ecu_b.dut.toml, fixtures/s2/example/hbstudio.toml), hbs_catalog (fixtures/s2/digests/std.txt, fixtures/s2/packs/std/pack.toml, fixtures/s2/packs/std/types/can.type.toml, fixtures/s2/packs/std/types/console.type.toml, fixtures/s2/packs/std/types/debugger.type.toml, fixtures/s2/packs/std/types/raw.type.toml, fixtures/s2/packs/std/types/relay.type.toml, fixtures/s2/packs/std/types/supply.type.toml), hbs_files (fixtures/s2/example/build/ecu_a/app.elf, fixtures/s2/example/build/ecu_b/app.elf)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1038 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned; 231 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

이 출력은 커밋한 트리 그대로에서 돈 gate의 것이다.

### 계약과 다른 점, 남은 것

- **표에 없는 단위 기호.** 머리가 선언하지 않은 기호에 계획은 "그 글을 지닌 값"을 요구하지만, 이 판은 `WrongType`이다(요청 1).
- **단위 표 인자를 제품 표 밖의 표로 시험하지 못했다.** 이 가지의 `hbs_schema::UnitTable::with_units`는 골격이라 팩 단위가 든 표를 지을 수 없다. main에는 S2-N1의 본문이 있으므로, `unit_table`의 시험 `a_header_gives_its_unit_declarations_to_with_units_by_pack_in_header_order`는 병합 뒤 full gate에서 진짜 `with_units`로 돈다. 저장소의 "처음 머리의 표" 규칙도 같은 까닭으로 지금은 제품 표에서만 보인다.
- **묶음 B 메서드 넷의 답을 직접 보는 시험이 없다.** `hbs_simhost`가 `device.mark`, `device.credit`, `device.event`, `log`에 `unsupported`로 답하는 것은 시험하지 않았다. `device.subscribe`는 `sim_faults` 대화록이 본다.
- **`hbs_record.md` 4.5절과 지금 답이 다르다.** 셋째 글머리("그 글을 지닌 값이 된다")는 지금 판의 답(`WrongType`)과 맞지 않는다. 그 문서는 행 d3의 것이라 고치지 않았고, `hbs_wire.md` 8.1절에 적어 두었다.
- **묶음 B의 뜻 가운데 이 행이 쓰지 않은 것.** 엔진의 판정 E, L, W, T, X, S, H는 `hbs_engine.md`(행 i1), 호스트의 서비스는 `hbs_sim.md` 17~27절(행 i2)의 몫이다. B1~B17과 V1~V6은 `hbs_wire.md`에 썼다.

### 의존성과 lock 변경

없음. `hbs_wire`, `hbs_run_store`의 매니페스트도 그대로다.

### 리드에게 요청

1. **"그 글을 지닌 값"의 타입을 정해 주십시오.** 계획 계약 29와 2절의 18은 머리가 선언하지 않은 단위 기호를 그렇게 읽으라 한다. 그런 갈래는 `hbs_schema::Value`(계약 14)에도 `hbs_record`(행 d3)에도 없고, 둘 다 이 행의 범위 밖이다. S2-N12 전에 어느 계약이 어떤 타입으로 더할지 정해야 한다. 그때까지 `hbs_wire`는 1단계 답 `WrongType { field: "unit" }`을 지킨다.
2. **묶음 B `data`에서 `as`가 빠진 값을 받을지 정해 주십시오.** 받으면 선언된 타입으로 읽고, 받지 않으면 `NotOfType`이다. S2-N12 전에 필요하다(`hbs_wire.md` 16절의 29). 묶음 A는 동결 규칙대로 `as` 없는 값을 계속 받는다고 적었다.
3. **묶음 A 구조체의 모양 바뀜을 확인해 주십시오.** `ArgValue::value: RawJson`, `ArgValue::kind`, `ValueOut::kind`이다. 계획의 29b 표면 밖이고, OD-6과 ADR 0028 D에서 따라 나왔다. OD-9 규칙("Rust 표면, 바이트 아님") 아래 받아들일지 정해 주십시오.
4. **S2-C3 지시에 넣을 것.**
   - 행 i1: `OpenedRole::ratings`는 `hbs_wire::device::ratings_from_wire`로 짓고, `groups`는 `Endpoint::groups`에서 온다.
   - 행 i2와 S2-N15: 시뮬레이터는 `ratings_to_wire`로 열기 답의 `ratings`를 짓는다. `hbs_simhost/src/session.rs`의 `of_bundle_b`와 `handle`의 묶음 B 갈래를 서비스로 바꾸고, `tests/premises/`의 두 시험도 함께 고친다.
   - 행 i3: `hbs_cli.md` 8절에 `StoreError::NotInThisStage`와 `WireError::NotInThisStage`의 행을 쓴다. 지금 글은 `hbs: <기록>: 쓸 수 없음(이 단계에 없음): 첨부 파일`, `…: 기록 줄이 아니다: 쓸 수 없음(이 단계에 없음)`, `why.rs`의 `not in this stage`다.
5. **S2-N12의 수용에 더할 것.**
   - 단위 표 인자와 `unit_table`을 팩 단위가 든 표로 시험한다.
   - `as`를 세 자리에서 쓰고 읽는다(`hbs_wire.md` 4.1절).
   - `tests/bundle_b/`의 골격 시험과 `as`의 "모르는 멤버" 시험은 그 꾸러미가 바꾼다.
6. **`wire-keys.txt`(계획 6절, 리드의 몫).** 병합 뒤 묶음 B와 기록 부분 B의 키를 더할지 정해 주십시오: `subscription stream credit seq items data level text as iter index count vars op handle release notes hold until raw reason`, 그리고 이 행이 쓴 `ratings` 안의 `min`, `max`.
7. **병합 충돌 주의.** main의 S2-N5가 `hbs_cli/src/text.rs`를 고쳤다. 이 행은 같은 파일의 `store`와 `line_fault`의 `match`에 갈래를 하나씩, 시험을 하나 더했다. 겹치는 줄은 없어 보인다.
8. **`hbs_record.md` 4.5절을 고칠 꾸러미를 정해 주십시오.** "그 글을 지닌 값" 문장(행 d3)을 요청 1의 답에 맞춰야 한다.

---

## 부록 행 f

## S2-C2 보고
- rev: 14 | package: S2-C2 | status: done
- branch: pkg/S2-C2 | commit: e3853af1f90734a57a9f331301e267e5c219e99a | gate: PASS

### 변경 요약

#### 행 f

- 커밋: `e3853af1f90734a57a9f331301e267e5c219e99a` (`S2-C2: 행 f (계약 26: 레지스트리, 적재기 시그니처, 실행 입력 요약 줄)`). 핵심 gate는 PASS다(아래 "gate 출력"). worktree D:\hbstudio-wt\n1은 깨끗하다.
- 근거: 계획 7.1절 행 f(계약 26, 부록 B D-4), 3.2절, 3.5절. 결정 OD-4 (b), OD-46 (a), OD-48 (b), OD-49 (a), OD-50, OD-62 (a), OD-69 (a).

**한 일**

1. `hbs_catalog` 레지스트리 소스
   - 새 파일:
     - `src/pack.rs`: `PackPlace`, `PackState`와 그 철자, `PackEntry`, `DriverSummary`.
     - `src/parts.rs`: 적재기가 주는 조각. `RegistryParts`, `PackPart`, `ManifestPart`, `PinFit`, `TypeFilePart`, `GroupFilePart`, `PartProblem`, `PlaceProblem`.
     - `src/command.rs`: 명령 정의의 모양 하나 `CommandDef`와 `CommandId`, `CommandKind`, `CommandOrigin`, `Effects`, `Output`, `CommandLookup`, `MAX_CALL_DEPTH = 8`. `member_commands`는 진짜 본문, `group_command`는 골격이다.
     - `src/search.rs`: 진짜 `search`, `Hit`, `HitField`.
     - `src/snapshot.rs`: `Generation`, `RegistrySnapshot`.
   - `src/registry.rs`를 넓혔다. 레지스트리가 팩, 고정, 명령, 문제(`RegistryProblem`)를 담는다.
     - `build`는 골격이다.
     - 진짜 본문: `packs`, `pins`, `problems`, `type_by_id`, `pack_of_type`, `commands`, `command`, `members_of`, `units_of`, `search`, 고정을 따르는 `lookup`.
     - `new`는 시그니처와 1단계의 답을 그대로 지키고, 멤버 명령을 더 가진다.
2. `hbs_catalog::fixtures` (`src/fixtures/registry.rs`)
   - 1단계 fixture 셋은 그대로 두었다.
   - 더한 것:
     - `registry_pinned`, `std_pack_entry`, `std_registry`, `std_snapshot`.
     - `digest_std_pack`, `digest_std_registry`, `digest_example_registry`, `TEXT_DIGESTS_REGISTRY`.
     - 계획이 계약 26에 적은 손 조각 둘: `parts_two_dimensions`/`registry_two_dimensions`, `parts_unit_conflict`/`registry_unit_conflict`. 작은 타입 파일 넷의 글, `TreeBuilder` 트리, 복호한 타입이 함께 있다.
3. `hbs_files` 적재기 파일
   - 새 `src/load.rs`: 골격 `load_registry(places, project, states) -> RegistryParts`.
   - `src/digests.rs`: 진짜 `registry_content_digest`, `RunInputs`, `run_inputs_digest`(실행 입력 다이제스트의 2단계 줄).
   - 1단계 `run_input_digest`는 `run_inputs_digest`의 1단계 꼴로 넘긴다. 해시하는 바이트는 같다.
4. `fixtures/s2/digests/registry.txt`
   - 손으로 해시한 블록 다섯이고, 블록마다 해시한 글이 함께 있다:
     - std 팩 다이제스트 `b79a299c…c314`
     - `acme.relay8` 팩 다이제스트 `fb83c270…3e05`
     - std만의 레지스트리 내용 다이제스트 `6abdacf2…0b5b`
     - 예제 프로젝트의 내용 다이제스트 `7182a547…c0ad`
     - 실행 입력 견본 `a91d180c…d0fc`
   - 값은 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 계산했고 같았다.
   - 견본의 1단계 꼴이 `hbs_files.md` 12절의 `6767e96b…a870`과 같은 것도 확인했다.
5. 문서
   - `hbs_catalog.md`에 23절을 더했다:
     - 표면과 골격 표
     - 레지스트리가 담는 것과 찾기
     - 자리와 상태
     - `build`의 단계와 문제의 차례
     - 멤버 명령의 규칙, `supply@1`과 `relay@1`의 표
     - 그룹 명령
     - 검색 규칙과 표
     - 스냅샷
     - 보장, 가정하면 안 되는 것, 이 단계에 없는 것
     - fixture, S2-N6이 닫을 것, 더 정한 것 15개
   - `hbs_catalog.md`의 머리, 1절, 2절, 7절, 11절, 12.2절, 19.2절, 21절의 낡은 문장을 고쳤다.
   - `hbs_files.md`에 29절을 더했다: 적재기의 동작, 내용 다이제스트, 실행 입력 다이제스트의 줄, `registry.txt`의 꼴, 시험과 S2-N8이 닫을 것, 더 정한 것 7개.
   - `hbs_files.md`의 머리, 1절, 6절, 9절, 27절의 문장을 고쳤다.
6. 시험
   - `hbs_catalog/tests/commands`:
     - 문서의 `supply@1`, `relay@1` 표
     - 모든 std 타입과 1단계 타입에서의 복사 규칙
     - id의 글과 차례
     - `group_command`의 골격 답
   - `hbs_catalog/tests/packs`:
     - std 레지스트리, 명령의 차례, `members_of`
     - `command`의 찾음, 없음, 모호함, 고정
     - `lookup`의 고정, `type_by_id`, `pack_of_type`, `units_of`
     - `build`의 골격 답, `new`가 가진 명령, 스냅샷
   - `hbs_catalog/tests/search`: 문서의 검색 표, 한도, 빈 질의.
   - `hbs_catalog/tests/pack_fixtures`: 표면과 시그니처, 철자, 깊이, fixture끼리와 글과의 일치.
   - `hbs_files/tests/registry_digests`:
     - 내용 다이제스트와 실행 입력 다이제스트의 손 계산 값
     - 1단계 꼴의 같음
     - `registry.txt`의 블록마다: 값이 그 글의 다이제스트이고, 그 블록의 함수가 같은 값을 준다.
   - `hbs_files/tests/registry_load`: 골격 답, 시그니처, 그리고 `hbs_record::MAX_SCOPE_DEPTH >= MAX_CALL_DEPTH`를 컴파일 때 본다(`hbs_record.md` 14절의 29).
7. 하류 적응: 없었다.
   - `Registry`의 필드는 비공개이고 `new`의 시그니처는 그대로다. 그래서 `hbs_plan`, `hbs_engine`, `hbs_cli`의 src와 tests에 고칠 자리가 없었다.
   - 1단계와 1부의 시험은 하나도 고치지 않았다.

**계획과 달라진 곳과 이유** (모두 `hbs_catalog.md` 23.12절과 `hbs_files.md` 29.6절에도 있다)

1. 조각과 그룹 파일
   - 조각(`PackPart`)은 매니페스트의 선언, 파싱한 타입 트리, 그룹 파일의 글을 갖는다. 고르기는 `build`가 한다.
   - 그룹 파일은 `build`가 `hbs_script::parse`로 읽는다. 계획 계약 23이 `hbs_files`는 `.hbt`를 해석하지 않는다고 했기 때문이다.
   - 부록의 `GroupPart { group: hbs_script::Group }`에 쓰인 `Group` 타입은 계약 22에 없다. 그룹은 `Node`다.
2. 팩 고정의 판 견줌(`VersionReq::matches`)은 적재기가 하고, 결과(`PinFit`, `unmatched_pins`)만 넘긴다. `hbs_catalog`은 `hbs_bench`를 모르기 때문이다(OD-48 (b)). 고르기 자체는 `build`다.
3. 발견의 문제(`DiscoveryProblem`)를 `hbs_catalog::PlaceProblem`으로 옮겨 레지스트리의 내용으로 둔다. 경로는 글이다. 순수 크레이트는 `std::path`를 쓰지 못한다.
4. `PackState`에 `ProductUnverified`(`product_unverified`)를 더했다. 이름은 저자의 몫이다(OD-46 (a)).
   - 2단계 적재기는 `states`가 상태를 주지 않으면 제품 자리를 `ProductUnverified`, 프로젝트 자리를 `NotEnabled`로 둔다.
   - `Enabled`를 짐작하지 않는다(G 계획 B-4 (b)).
5. `PackEntry`
   - `places`(같은 바이트의 두 자리), `selected`, `types`를 갖는다.
   - `has_code`는 없다. 코드가 있는 팩은 레지스트리에 들지 않기 때문이다(OD-4 (b)).
   - `PackAmbiguous`는 없다. 사용자 자리를 읽지 않으므로 2단계의 같은 id는 하나이거나 충돌이다.
6. 명령 정의의 모양
   - `CommandParam`, `ParamKind` 대신 계약 24의 `Param`을 쓴다. `ValueType::Role`이 이미 있기 때문이다(AGENTS 10).
   - `CommandDef`에 `typical`, `poll_period`, `pair`를 더했다.
   - `examples`, `needs_features`, `sim`은 두지 않았다.
   - `CommandKind`에 `Keyword`, `Code`가 없고, `Member`에 `vendor`가 없다.
   - 빠진 것은 원천이 없거나 열린 결정이다(23.9절).
7. `member_commands`와 `search`는 진짜 본문이다. 부록은 둘을 골격으로 적었다.
   - 둘 다 `Vec`을 돌려주어 골격을 표시할 자리가 없고, 규칙은 다 적혀 있다.
   - 멤버 명령은 `new`와 fixture의 레지스트리도 가진다. 레지스트리가 타입에서 만드는 파생 자료다.
8. 실행 입력 다이제스트는 새 함수 `run_inputs_digest`와 `RunInputs`로 냈다.
   - 1단계 `run_input_digest`의 시그니처를 바꾸면 1단계 시험이 바뀐다(W-1).
   - 줄의 낱말 `import`, `procedure`, `listed_dut`는 기록 머리의 입력 종류(행 d3)와 같다.
   - S2-N16b가 `hbs_cli`의 적재를 바꿀 때 1단계 함수를 없앤다.
9. `registry.txt`는 해시한 글을 블록 안에 둔다. 행 f의 범위에 든 자료 파일이 그것 하나뿐이기 때문이다(1단계 `runs.txt`는 해시한 글을 `digest_texts/`의 따로 된 파일에 두었다). 줄의 둘째 칸은 경로가 아니라 이름표다.
10. 부록 D-4.5의 `parts_std()`, `registry_conflict()`, `parts_pinned()`는 두지 않았다.
    - std 파일 여섯의 트리는 S2-N6이 시험에서 짓는다(OD-D-16 (a), 행 d2와 같다).
    - 충돌과 고정은 한 크레이트 안에서 닫히는 사례라 물결의 몫이다(W-6).
    - 2단계 std 레지스트리의 이름은 `std_registry()`, `std_snapshot()`이다. `registry_std()`는 1단계 이름이다.
11. `registry_two_dimensions()`의 단위 표는 `UnitTable::with_units`로 짓는다. 팩 단위가 든 표를 짓는 길이 그것 하나다.
    - 이 가지의 `with_units`는 골격이다(S2-N1의 본문은 main에 있다). 그래서 이 가지에서는 그 표가 제품 표뿐이다.
    - 그래서 행 f의 시험은 그 표를 견주지 않는다.
    - S2-N1이 든 main에 병합되면 표에 `rpm`과 `bpm`이 붙는다.

### 수용 기준별 근거

행 f:

1. 수용 기준 1
   - 골격이 컴파일된다(핵심 gate의 clippy와 시험).
   - fixture가 값을 준다(`tests/pack_fixtures`, `tests/packs`).
   - 진짜 함수마다 시험이 있다(위 "한 일" 6).
   - 자료 파일 `registry.txt`에 자기 시험이 있다(`hbs_files/tests/registry_digests`).
   - `NotInThisStage`는 골격 자리 셋(`Registry::build`, `group_command`, `load_registry`)에만 있다.
2. 수용 기준 2: 1단계와 1부의 시험은 고치지 않았다.
3. 수용 기준 4: 표면, 보장, 가정하면 안 되는 것, 이 단계에 없는 것, 출처를 `hbs_catalog.md` 23절과 `hbs_files.md` 29절이 적는다.
4. 수용 기준 5: 고친 경로는 아래뿐이다.
   - 행 f의 소유 경로: 레지스트리 소스, `src/fixtures/registry.rs`, 적재기와 다이제스트 파일, 두 문서, `registry.txt`.
   - 시험 모듈의 뿌리 파일 `tests/hbs_catalog.rs`, `tests/hbs_files.rs`의 `mod` 줄.
   - `hbs_catalog/src/lib.rs`, `src/fixtures/mod.rs`, `hbs_files/src/lib.rs`의 내보내기 줄.

### 설계 결정과 이유

- 행 f: 위 "계획과 달라진 곳과 이유" 1~11과 `hbs_catalog.md` 23.12절, `hbs_files.md` 29.6절에 있다.

### gate 출력

행 f(`e3853af`)에서 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\S2-C2\scope.txt`를 돌렸다. `readers of changed files`의 긴 목록은 `[…]`로 줄였다.

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C2\scope.txt base=f216108b91d2c7d0e2390ccb575d15e46602feb7; 200 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 200 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 239 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 305 include_str!/include_bytes! call(s) in 11 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 947 files outside legacy/ (945 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 241 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_run_store, hbs_sim, hbs_simhost, hbs_wire]; crate entries [hbs_bench, hbs_files, hbs_catalog, hbs_record, hbs_sim, hbs_wire, hbs_run_store, hbs_script, hbs_plan, hbs_engine, hbs_simhost, hbs_cli, hbs_testkit]; readers of changed files […]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1058 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned; 232 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 로그는 D:\hbstudio-wt\n1\target\gate-f.log에 있다. 시험 대상 40개가 `test result: ok`였고 FAILED는 없었다.

### 계약과 다른 점, 남은 것

- 행 f의 계약과 다른 점은 위 "계획과 달라진 곳과 이유"에 있다.
- 남은 것은 골격 셋의 본문이다: `Registry::build`와 `group_command`(S2-N6), `load_registry`(S2-N8).

### 의존성과 lock 변경

- 행 f: 없음. 매니페스트, `Cargo.lock`, 정책 파일을 고치지 않았다.

### 리드에게 요청

행 f:

1. `PackState::ProductUnverified`의 화면 낱말
   - `ux.md` 3절에 없다. `ux.md` 10절의 미정 칸은 "계약 26의 꾸러미 전에 주도 세션"이 정한다고 적었다.
   - 이 행은 철자 `product_unverified`만 정했다.
   - 낱말을 정해 `ux.md` 3절에 더해 달라.
2. 엔진 키워드의 정의(OD-50의 한국어 제목과 도움말 상수 표)
   - 글이 정해지지 않아 `CommandKind`에 키워드 갈래를 두지 않았다.
   - 글을 주면 계약 변경으로 더한다(`hbs_catalog.md` 23.9절).
3. 실행 입력 다이제스트의 줄
   - 이미지 파일과 벤치 파일의 줄이 없다. 계획 3.5절의 목록대로다. 그런데 설계 7장은 이미지 해시를 기록 머리에 남긴다고 한다.
   - 이미지도 입력 다이제스트에 들어야 하는지 계약 50(S2-C3 행 i3) 앞에 정해 달라.
   - 같은 파일이 `dut`와 `listed_dut`에 함께 들 때(예: `duts ecu_a ecu_b`를 `--dut ecu_b`로 돌리면 `ecu_a`가 둘 다에 든다)의 규칙은 계약 50의 몫으로 적었다(`hbs_files.md` 29.3절).
4. `PackPlace` 타입이 둘이다
   - `hbs_record::PackPlace`(행 d3)와 `hbs_catalog::PackPlace`가 철자가 같은 두 타입이다. 두 크레이트가 서로 의존하지 않기 때문이다.
   - 기록 머리를 쓰는 쪽(계약 50)이 옮긴다.
   - 하나로 합치려면 `hbs_record`가 `hbs_catalog`에 의존해야 한다. 매니페스트 변경이다.
5. `fixtures/README.md`
   - 2단계 표의 `fixtures/s2/digests/*.txt` 행이 `registry.txt`의 꼴과 맞지 않는다.
   - `registry.txt`는 해시한 글을 블록 안에 두고, 둘째 칸이 이름표다(`hbs_files.md` 29.4절).
   - 행 j3이 그 행을 고칠 때 반영해 달라.
6. `registry_two_dimensions()`의 단위 표
   - 위 11번 때문에, S2-N1이 든 main에서만 그 표가 맞는다.
   - 병합 뒤 전체 gate에서도 S2-N6 전에는 그 표를 견주는 시험이 없다.
   - S2-N6의 지시에 `build(parts_two_dimensions(), ..) == registry_two_dimensions()`의 견줌을 적어 달라(`hbs_catalog.md` 23.11절).
7. 확인해 달라: `hbs_catalog.md` 23.12절의 "더 정한 것" 15개와 `hbs_files.md` 29.6절의 7개.

관련 경로(모두 D:\hbstudio-wt\n1 안):
- crates\hbs_catalog\src\{pack.rs, parts.rs, command.rs, search.rs, snapshot.rs, registry.rs, lib.rs, fixtures\registry.rs, fixtures\mod.rs}
- crates\hbs_catalog\tests\{commands, packs, search, pack_fixtures}\mod.rs
- crates\hbs_files\src\{load.rs, digests.rs, lib.rs}
- crates\hbs_files\tests\{registry_digests, registry_load}\mod.rs
- fixtures\s2\digests\registry.txt
- docs\interfaces\hbs_catalog.md (23절), docs\interfaces\hbs_files.md (29절)

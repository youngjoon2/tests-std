# S2-N16a 보고
- rev: 14 | package: S2-N16a | status: done
- branch: pkg/S2-N16a | commit: 8ae31e0c3ca472ea52198063f4fe47e9ebb16a5e | gate: PASS

에이전트가 보고 파일을 쓰지 못해 주도 세션이 두 행의 마지막 메시지를 그대로 옮겼다.

## 변경 요약

### 행 r1 적재기 (커밋 e596fba1ba7370d1ac755510c6739e1ecefab65f, gate PASS)

I could not write D:\hbstudio-wt\coord\packages\S2-N16a\report.md. The tool refused the write ("Subagents should return findings as text, not write report files"), so the report follows here in full, in AGENTS 8 format. The core gate passed and e596fba is the gate-passed tree, committed with nothing changed after the run. Row r2 (`check` and `plan` bodies, `parse_args`) is still to do.

- rev: 14 | package: S2-N16a | status: done(행 r1 적재기. 행 r2(`check`, `plan`의 본문과 `parse_args`)가 남았다)
- branch: pkg/S2-N16a | commit: e596fba1ba7370d1ac755510c6739e1ecefab65f(행 r1) | gate: PASS(행 r1, core)

#### 변경 요약

### r1 적재기

- 커밋: `e596fba1ba7370d1ac755510c6739e1ecefab65f` (`S2-N16a: 물결 4, hbs_cli 1: 세 명령의 적재기 (20.4절 A0~A10, 레지스트리 문제의 줄, 목록 프로필을 찾는 hbs_files 함수)`).
  - 바탕은 `7def0f3`이다.
  - 경로 15개가 바뀌었다(수정 12, 새 파일 3: `crates/hbs_cli/src/loader.rs`, `load_text.rs`, `loader_cases.rs`). 모두 `scope.txt`의 `path` 줄 안이다.
  - 작업 트리는 깨끗하다.
- gate: 핵심 gate PASS(`D:\hbstudio-wt\n1\target\r1\gate1.log`). 커밋은 gate를 통과한 트리 그대로다.

**한 일**

1. **적재기 `src/loader.rs`**(20.4절 A0~A10). 진입점은 `load(&Request { tests: Tests::Run(..) | Tests::One(..), dut }, install, err) -> Result<Loaded, CliError>`다.
   - **A0:** `Run`의 테스트 파일 0개는 `TestCount { count: 0 }`이다(글은 S2-N16b 전까지 8.2절의 것). 유니코드 확인은 테스트 파일들, `dut`, `install.packs()`의 차례다.
   - **A1:** 테스트 파일마다 `read_input`, `TextDocument::parse`, `hbs_script::parse`를 한다.
   - **A2:** `std::path::absolute`의 답을 `find_project`에 준다.
     - 모든 테스트 파일의 답이 같아야 한다(`AbsolutePath`, `Project`, `ProjectsDiffer`).
     - 프로젝트가 있으면 `hbstudio.toml`을 `read_input`, `parse_toml`, `decode_project`로 읽는다.
   - **A3:** 레지스트리를 짓는다.
     - `load_registry`에 제품 자리 `install.packs()`, 프로젝트 자리(그 폴더가 있을 때만, 결정 32절의 2), 프로젝트 값, `[]`를 준다.
     - 그다음 `Registry::build(조각, UnitTable::product())`, `RegistrySnapshot { Generation(1), registry_content_digest(고른 팩, 고정), .. }`이다.
     - 문제는 20.9절의 줄이고 멈추지 않는다.
   - **A4:** 실행 프로필의 사슬이다.
     - `profile_name_of`(실패는 `Input`), `read_profile_chain(dut, 기대)`(실패는 `Chain`, 20.9절의 글과 발췌 줄).
     - 파일마다 `parse_toml`과 `decode_dut_layer(트리, registry.units(), Some(그 파일의 profile_name_of))`, 그다음 `resolve_profile`이다.
     - 층의 값이 없으면 그 파일의 `Decode`, 풀이의 값이 없으면 잎의 `Decode`다.
   - **A5:** 모델은 `source_of("sim")`의 층(없으면 잎)의 파일 옆에서 푼다. 경로 규칙의 글은 8.2절의 모델 경로 행이고, 자리는 그 층의 파일에서 `sim` 값의 시작이다.
   - **A6:** 절차 파일은 `source_of("procedures")`의 층 옆에서 읽고 해석한다. 경로 규칙의 글은 20.9절의 절차 파일 행이다.
   - **A7:** 테스트 파일마다 `close_imports`. 읽개는 `read_import`의 답을 `ImportSource`로 옮긴다.
   - **A8:** 목록의 프로필이다.
     - 모든 테스트 파일의 `listed_profiles`를 처음 이름 지은 차례로 한 번씩, 실행 프로필의 이름은 빼고 모은다.
     - 이름마다 `hbs_files::profile_beside(dut 경로, 이름)`에서 A4를 한다.
     - 실패는 `NotLoaded { name, reason }`이고, `reason`은 같은 실패의 메시지 첫 줄에서 `hbs: `를 뺀 글이다.
   - **A9:** 이미지마다 `source_of("image")`의 층 옆에서 `resolve_sibling`, `read_input`, `image_segments`를 한다. `Read`로 실패하면 `try_exists`가 `Ok(false)`일 때만 `Missing`이다.
   - **A10:** 테스트 파일마다 `PlanInput`을 짓는다.
     - `files`는 그 파일, 닫힘, 절차 파일, 닿은 팩 그룹의 명령 파일의 차례다.
     - `listed`는 그 파일의 duts 줄 이름(실행 프로필 빼고)마다 A8의 항목이다.
     - `Run`은 `build_run`, `One`은 `build`다.
   - **성공하면** 진단과 레지스트리 문제의 줄을 20.5절의 2의 차례로 쓰고 `Loaded { plan, findings, inputs }`를 준다.
     - `findings`는 20.5절의 4다(레지스트리 줄은 세지 않는다).
     - `inputs`는 S2-N16b의 `run`을 위해 남긴다.
   - **멈추면** 그때까지 읽은 파일의 진단, 레지스트리를 읽었으면 그 문제의 줄, 그다음 메시지를 쓰고 `CliError`(종료 2)를 돌려준다. 폴더를 만들지 않는다.
2. **20.9절의 글 `src/load_text.rs`:**
   - 적재 오류(`AbsolutePath`, `Project` 셋, `ProjectsDiffer`, `Chain`의 갈래마다, 절차 파일 경로)
   - 발췌 줄(자른 쪽에 `…`)
   - 이미지의 사실 여섯
   - 레지스트리 문제의 줄(모르는 갈래 포함)
   - 1단계의 `toml_message`는 `src/load.rs`에서 `src/text.rs`로, `count_errors`는 `src/diagnostic.rs`로 옮겼다. 1단계 길의 동작은 그대로다.
3. **`hbs_files::profile_beside(profile, name) -> PathBuf`**(S2-CG 결정 27절의 6): `profile`의 폴더에 있는 `<name>.dut.toml`이다.
   - `read_profile_chain`의 `extends`도 이 함수로 다음 파일을 짓는다(`chain.rs`의 그 자리를 바꿨고 동작은 그대로다).
   - 문서는 `hbs_files.md` 새 32절, 시험은 `tests/path_rules`의 `a_named_profile_is_the_file_of_that_name_beside_the_naming_profile`이다.
4. **TOML 복호기에 주는 이름**(S2-CG 결정 27절의 7): `hbs_cli.md` 20.4절에 적었다. 프로필은 `profile_name_of(그 층의 파일)`이고, 벤치 파일도 같은 규칙이다.
5. **`Install::packs()`와 `PRODUCT_PACKS`의 합침**(i3의 요청 11): `Install::beside`가 `hbs_files::PRODUCT_PACKS`로 짓는다.
   - 시험 `tests/install`의 `the_product_pack_place_is_the_one_the_app_places_of_hbs_files_form`이 `app_places(실행 파일).product_packs`와 견준다.
   - 문서는 `hbs_cli.md` 4절 표와 20.15절의 17이다.
6. **문서:**
   - `hbs_cli.md` 20.4절(복호기 이름, 목록의 프로필의 파일)
   - `hbs_cli.md` 새 20.17절(행 r1이 정한 읽기 15개와 시험), 4절 표, 20.15절의 17
   - `hbs_files.md` 새 32절
7. **시험:**
   - `load_text::tests` 8개, `loader::tests` 3개, `loader_cases` 21개
   - `tests/install` 1개, `hbs_files` `tests/path_rules` 1개
   - 모두 `target\testkit` 아래 한글과 빈칸이 든 임시 폴더를 쓰고, 프로세스를 띄우지 않고, 사용자 팩 자리를 읽지 않는다.
8. **변이 확인:** 적재기에 변이 열다섯을 하나씩 넣고 그 시험을 돌렸다. 모두 잡혔고 되돌렸다.
   - 같은 진단 거르기를 끔, 실행 프로필을 목록으로 다시 읽음, 닿은 명령 파일의 `call`을 따라가지 않음
   - 프로젝트 자리를 늘 줌, 멈춤에서 레지스트리 줄을 뺌, 모델을 잎에서 풂
   - 없는 이미지를 `Unreadable`로, 내용 다이제스트에 고르지 않은 팩, 목록 이름을 첫 파일에서만
   - 레지스트리 문제를 셈, 절차 파일 자리를 주지 않음, `pack_groups`를 주지 않음
   - 프로젝트를 있고 없음으로만 견줌, `reason`에 `hbs: `를 남김, 목록 사슬을 실행 사슬 앞에 씀
9. **커밋하지 않은 탐침:** 저장소의 단계 팩, 예제 프로젝트, 데모 프로젝트를 임시 폴더에 옮겨 이 적재기로 적재했다.
   - `hbs_plan::render`가 기준 열 개와 모두 바이트로 같았다: `ex_boot_ecu_a`, `ex_boot_ecu_b`, `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`(Run, 파일 둘), `demo_fan`, `demo_fan_limit`.
   - `errors/boot.hbt`(ecu_a)와 `cycle.hbt`(ecu_b)의 진단 글은 `boot.messages`의 열 줄과 같았다.
   - 탐침은 지웠다. 단계 팩의 경로를 이름 짓는 시험은 W-5가 막는다.

**계획과 달라진 곳과 이유**

1. **A10의 팩 그룹 파일은 닿은 것만이다**(20.17절의 3). A10은 어느 그룹인지 적지 않았다.
   - 모든 명령 파일을 주면 `demo_fan_limit`의 계획 글에 `file 1`이 더 들어 기준과 다르다(탐침으로 확인했다).
   - `PlanInput::pack_groups`의 글("a call can reach")과 기준 계획을 따랐다.
2. **`hbs_files`의 `chain.rs`:** 지시는 "그 함수, 그 시험, 그 절만"이었다. `extends`가 같은 규칙을 따로 짓고 있어 그 자리를 새 함수로 바꿨다(AGENTS 10). 표면과 동작은 그대로다.
3. **`src/load.rs`:** 도우미 둘을 옮긴 것뿐이고 `run`의 적재 길과 동작은 그대로다.
4. **적재기의 시험 자리:** `check`, `plan`이 골격이라 공개 표면으로는 닿지 않는다.
   - 그래서 크레이트 안 단위 시험(`src/loader_cases.rs`)이다.
   - 단위 시험은 fixture 모듈을 쓸 수 없어 팩과 프로필을 손으로 쓴 글로 짓는다.
5. **넘김 목록의 1단계 시험:** 이 행은 바꾸지 않았다. `tests/args`, `tests/binary`, `tests/stage_two`는 행 r2의 몫이다.

**행 r2에 넘기는 것**

1. **부르는 법:** `check`는 `loader::load(&Request { tests: Tests::Run(&request.tests), dut: &request.dut }, install, err)`, `plan`은 `Tests::One(&request.test)`다.
   - 진단과 레지스트리 줄은 적재기가 이미 쓴다.
   - `Loaded::plan`(`PlanTest::skip`, `hbs_plan::render`)과 `Loaded::findings`(`CheckCode::Findings`)를 쓴다.
2. **속성 지우기:** `src/loader.rs`, `src/load_text.rs` 머리의 `#![cfg_attr(not(test), expect(dead_code, ..))]`를 지운다. 부르면 채워지지 않아 경고가 된다. `loader::Inputs`의 같은 속성은 S2-N16b까지 남는다.
3. **시험 도우미:** `src/loader_cases.rs`의 `Case`는 `pub(crate)`라 크레이트 안 시험에서 다시 쓸 수 있다.
4. **수용 기준 2의 `tests/` 시험과 std 팩:** `hbs_files::fixtures::product_place()`는 닿지 않는다. `hbs_cli`의 dev 의존이 그 기능을 켜지 않고, `Cargo.toml`은 보호 경로다.
   - 길 하나: `hbs_catalog::fixtures`의 `TEXT_STD_MANIFEST`와 `TEXT_STD_*`를 임시 제품 자리에 써서 짓는다.
   - 길 둘: 주도 세션이 dev 의존에 그 기능을 더한다.

#### 수용 기준별 근거

행 r1의 몫만 적는다.

1. **20.14절의 사례**(`src/loader_cases.rs`, `src/loader.rs`의 단위 시험):
   - **목록의 프로필:** 읽힘, 없음, 사슬 오류, 실행 프로필은 다시 읽지 않음(`the_listed_profiles_are_read_beside_the_run_s_profile`). 파일마다(`each_test_file_gets_the_listed_profiles_it_names`).
   - **`find_project`의 거절:**
     - `ParentSegment`, `Read`는 `loader::tests`다. 읽을 수 있는 시험 파일 경로로는 만들 수 없어 `project_of`를 직접 부른다.
     - `NotAbsolute`는 적재기에서 생기지 않아 글만 본다(20.17절의 13).
     - `AbsolutePath`(빈 경로)도 본다.
   - **다른 프로젝트:** `test_files_of_different_projects_stop_the_load`. 프로젝트/없음, 없음/프로젝트, 두 프로젝트, 같은 프로젝트를 본다.
   - **레지스트리 문제 행마다 사례:** `each_registry_problem_row_shows_its_line`의 25개 사례이고, `PlaceNotRead`는 모든 사례의 첫 줄이다. `DimensionTaken`과 모르는 갈래는 `build`로 닿지 않아 글만 본다(20.17절의 14).
   - **A0~A10의 나머지:** 두 자리와 세대와 내용 다이제스트, 팩 폴더 없는 프로젝트, 없는 제품 자리, 사슬 오류의 발췌 줄, 프로젝트 파일, 조상의 모델, 절차 파일, import, 팩 그룹의 닿음, 한 번만 쓰는 진단, 이미지 여섯, A10의 `files` 차례, 줄의 차례와 세는 것, A0의 차례.
2. 행 r2의 몫이다. 이 적재기로 기준 계획 열 개와 말뭉치 글이 같음은 확인했다(한 일 9).
3. 넘김 목록과 그 밖의 1단계 시험은 기대가 바뀌지 않았다.
4. 골격은 행 r2가 없앤다. 범위 크레이트의 시험과 핵심 gate가 통과했다.

#### 설계 결정과 이유

- **함수 하나:** `load`가 A0~A10과 줄 쓰기를 한다. 세 명령이 같은 줄을 같은 차례로 쓰게 하려는 것이다.
  - `Closure`가 테스트 파일을 빌리므로 닫힘의 파일은 소유한 `PlanFile`로 곧 옮긴다.
  - `Plan`은 아무것도 빌리지 않으므로 `Loaded`에 담는다.
- **`Tests::Run`과 `Tests::One`:** `plan`에 파일 여럿이 들 수 없게 했다.
- **진단의 경로:** 계획의 파일 번호마다 그 다이제스트를 가진 첫 입력 파일의 경로와 글을 쓴다.
- **데이터 `File`의 경로 목록:** 7.3절대로 테스트 파일과 닫힘이고, 뒤에 절차 파일과 명령 파일을 더했다.
- **팩 그룹 이름 풀이:** `hbs_plan.md` 4.10절의 20과 같이 가른다.
- **`expect(dead_code)`:** 이 행에서는 시험만 부르므로 `cfg_attr(not(test))`로 두었다. 행 r2가 부르면 경고가 되어 지우게 된다.

#### gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N16a\scope.txt base=7def0f3358102290da4c1527bd7830823d884829; 15 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 15 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 331 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 609 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1485 files outside legacy/ (1483 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 21 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_files]; crate entries []; readers of changed files []; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 600 file(s) from 20 dep-info file(s); none under legacy/, every .rs file scanned; 259 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄은 `START` 줄들과 `policy from` 줄이다.
- `test result:` 줄의 합은 통과 374, 실패 0이다. 로그는 `D:\hbstudio-wt\n1\target\r1\gate1.log`다.

#### 계약과 다른 점, 남은 것

- **다른 점:** 없다. 계약의 글이 고르지 않은 자리의 읽기는 `hbs_cli.md` 20.17절에 적었다.
- **남은 것(행 r2):**
  - `parse_args`의 `check`, `plan`과 사용법 줄
  - 명령 없음의 글과 그 시험
  - `check`와 `plan`의 본문
  - 수용 기준 2의 시험
  - `check`, `plan` 골격과 `tests/stage_two`의 골격 시험

#### 의존성과 lock 변경

없음.

#### 리드에게 요청

1. **20.17절의 읽기 15개를 확인해 달라.** 특히 아래 넷이다.
   - 3: 닿은 팩 그룹 파일만 주고, 그 차례가 계획의 파일 번호다.
   - 7: 프로젝트 파일 진단의 자리(20.5절의 목록에 없다).
   - 9: 멈춘 적재도 레지스트리 줄을 메시지 앞에 쓴다.
   - 6: `metadata`가 "없음" 밖의 이유로 실패하면 프로젝트 팩 자리를 주고, 발견이 그 실패를 말한다.
2. **`check`의 `TestCount { count: 0 }` 글:** 8.2절의 글 "테스트 파일은 하나여야 한다(받은 것 0개)"는 `check`에 사실이 아니다. 명령줄은 `Missing`으로 막아 라이브러리 호출자만 닿는다. 행 r2가 `hbs: 테스트 파일이 없다`를 먼저 써도 되는지 정해 달라.
3. **사례를 만들 수 없는 행:** `NotAbsolute`, `Unit(DimensionTaken)`, 모르는 레지스트리 문제는 글만 단위 시험이 본다. 20.14절의 "세 거절", "행마다 사례"를 이렇게 읽어도 되는지 정해 달라.
4. **`hbs_files/tests/load_cases`의 `TYPE_FILE` 주석:** "decodes without a finding"이 사실이 아니다. `build`에서 `poll_period`의 `key-missing`과 `origin = "readback"`의 `origin-unknown`을 받는다. 지시가 `hbs_files`의 고칠 곳을 묶어 손대지 않았고, 단계 끝 손질에 넘긴다.
5. **`loader::Inputs`의 모양:** S2-N16b가 20.8절의 `inputs`와 A11, A12에 맞게 바꿀 수 있다.
6. **dev 의존:** 행 r2의 `tests/` 시험을 위해 `hbs_cli`의 dev 의존에 `hbs_files`의 `fixtures`를 더할지 정해 달라.

### 행 r2 check와 plan (커밋 8ae31e0c3ca472ea52198063f4fe47e9ebb16a5e, gate PASS)

report.md에 쓰는 것이 막혔다("Subagents should return findings as text, not write report files"). 그래서 띄운 글의 지시대로 같은 내용을 아래에 둔다. 행 r2 시작 때 `D:\hbstudio-wt\coord\packages\S2-N16a\report.md`가 없었으므로 AGENTS.md 8절의 형식으로 전체를 쓴다.

- rev: 14 | package: S2-N16a | status: done(행 r2 check와 plan. 앞 행 r1은 적재기)
- branch: pkg/S2-N16a | commit: 8ae31e0c3ca472ea52198063f4fe47e9ebb16a5e(행 r2) | gate: PASS(core, `D:\hbstudio-wt\n1\target\n16a-r2\gate1.log`). 앞 행: e596fba1ba7370d1ac755510c6739e1ecefab65f(행 r1. 그 gate 로그 `D:\hbstudio-wt\n1\target\r1\gate1.log`의 끝은 PASS다)

#### 변경 요약

행 r2가 시작할 때 report.md는 없었다. 행 r1의 소절(적재기)은 이 보고에 없다. 행 r1의 읽기는 `hbs_cli.md` 20.17절에 있다(리드에게 요청 1).

### r2 check와 plan

- 커밋: `8ae31e0c3ca472ea52198063f4fe47e9ebb16a5e`(`S2-N16a: 물결 4, hbs_cli 2: hbs check와 hbs plan (parse_args, 사용법 줄, 명령 없음의 글, 넘김 목록, 말뭉치와 계획 글의 대조)`). 부모는 행 r1의 `e596fba`다.
  - 바뀐 경로는 18개다. 새 파일은 셋이다: `crates/hbs_cli/tests/check/{mod,calls,acceptance}.rs`.
  - 모두 scope의 path 줄(`crates/hbs_cli/src/*.rs`, `crates/hbs_cli/tests/**`, `docs/interfaces/hbs_cli.md`) 안이다. `hbs_files`는 고치지 않았다.
  - 작업 트리는 깨끗하다.

**한 일**

1. **`check`와 `plan`의 본문**(`src/check.rs`, 20.5절과 20.6절)
   - 계약 행의 골격(`NotInThisStage { what: "check" | "plan" }`)을 없앴다.
   - 둘 다 행 r1의 적재기 `loader::load`(A0~A10)로 읽는다. `check`는 `build_run`, `plan`은 `build`다.
   - 적재기는 진단과 레지스트리 문제의 줄을 `err`에 쓴다. 그다음 두 명령이 stdout에 쓴다.
     - `check`: `skip`이 있는 테스트마다 `[정적 검사] 건너뜀(<이유>): <제목>` 한 줄. 차례는 계획의 차례다. 이유 낱말은 7.2절의 것이고 `output::skipped`를 함께 쓴다.
     - `plan`: `hbs_plan::render`를 바이트 그대로. 오류가 있어도 쓴다.
   - 종료 코드: 적재기의 `findings`가 참이면 `Findings`(1), 아니면 `Clean`(0)이다. 레지스트리 문제는 세지 않는다. 적재 오류는 `CliError`(2)다.
   - stdout에 쓰다 실패하면(쓰기든 `flush`든) 8.5절의 `Output` 줄을 한 번 쓴다. 그 뒤로는 쓰지 않고 코드는 그대로다.
2. **`parse_args`**(`src/command.rs`, 20.3절)
   - `check`: 테스트 파일 하나 이상, 받은 차례. 같은 파일 둘은 둘이다.
   - `plan`: 테스트 파일 정확히 하나. 둘째 파일은 그 자리에서 `Repeated { option: "<test.hbt>" }`다.
   - `--dut`는 3.3절의 값 규칙을 따른다.
   - `--bench`, `--arm`, `--image`, `--require`는 `NotSupportedYet`다.
   - 그 밖의 `-`로 시작하는 인자와 빈 글은 `Unknown`이다(`--simulated`, `--out`, `--test`, `--tag`, `--check`도 여기다).
   - 빠진 것은 테스트 파일, `--dut`의 차례로 본다.
   - 뒤 계약의 명령은 `pack`, `probe`, `safe`, `engine`이 남았다. `run`의 읽기는 그대로다.
3. **실행 파일**(`src/main.rs`, 2.1절)
   - `check`와 `plan`도 `current_exe`로 설치를 찾아 부르고, 그 코드로 끝난다.
   - 사용법 줄은 첫 인자로 고른다. `check`, `plan`, `fmt`는 자기 줄이고, 그 밖은 `run`의 3.1절 줄이다.
   - 명령 없음의 글은 `hbs: 명령이 없다. 이 단계의 명령은 run, fmt, check, plan이다`로 바꿨다(결정 21~22절, 20.9절).
4. **행 r1이 남긴 것**(20.17절의 2)
   - 모듈 `loader`와 `load_text`의 `cfg_attr(not(test), expect(dead_code))`를 지웠다.
   - `check`와 `plan`은 `Loaded::inputs`를 읽지 않는다. 그 필드에는 같은 속성을 이유 S2-N16b로 더했다.
5. 정리
   - `run`의 선택 골격 줄을 쓰는 함수를 `check.rs`에서 `load.rs`로 옮겼다. 동작은 그대로다.
   - `error.rs`, `text.rs`, `lib.rs`, `output.rs`의 주석을 지금의 사실에 맞췄다.
6. **`hbs_cli.md`**(결정 17절)
   - 사실에 맞춘 곳: 머리의 상태, 2절의 표와 글, 2.1절, 3.2절, 3.3절의 첫 인자 표, 8.1절, 15절, 19.7절의 17, 20.2절, 20.3절, 20.11절, 20.12절의 10, 20.14절(닫았음을 적었다), 20.17절의 2.
   - 새 20.18절을 썼다: 행 r2가 정한 읽기 12개와 시험 목록.
7. **시험**
   - 새 `tests/check/acceptance`(프로세스 시험, 한도 있는 감독기 아래): 부록 A 5절의 수용이다.
   - 새 `tests/check/calls`(이 프로세스에서 부른다): 사례 열 개.
   - `tests/args`: 첫 인자 표를 바꿨다(넘김). `check`와 `plan`의 행 시험 넷을 더했다.
   - `tests/binary`: 사용법 줄 칸을 더했다. `check` 행과 명령 없음 행을 바꿨다(넘김). `check`·`plan` 행 여섯과 `pack` 행을 더했다.
   - `tests/stage_two`: `check`와 `plan`의 골격 시험을 지웠다(넘김).
   - `main::tests`: 명령 없음의 글과 사용법 줄 고르기를 본다.
   - 설치는 시험이 짓는다.
     - 제품 팩 자리의 std 팩은 주인의 fixture 글 `hbs_catalog::fixtures::TEXT_STD_*`로 쓴다(W-5).
     - 시뮬레이터는 두지 않는다.
     - 폴더 이름에는 한글과 공백이 있다.
     - 사용자 팩 자리는 읽지 않는다.

**넘김 목록과 근거**(수용 기준 3, 결정 34절의 12, S2-C3 행 i3의 요청 9)

| 시험 | 바뀐 기대 | 근거 |
|---|---|---|
| `tests/args`의 `the_first_argument_is_the_command` | `check`, `plan`이 이제 명령이다(`NotSupportedYet`가 아니다). `pack`, `probe`, `safe`, `engine`과 철자 `<command>`는 그대로다 | 20.3절, 3.3절 |
| `tests/binary`의 `every_usage_error_is_its_message_and_the_usage_line_with_code_2` | 명령 없음 행의 글이 바뀌었다. `check t.hbt`는 이제 `hbs: 빠진 인자: --dut`와 `check`의 사용법 줄이다 | 20.9절, 20.3절, 결정 22절 |
| `tests/stage_two`의 `check_and_plan_are_the_stage_stub_of_contract_50` | 지웠다. 골격이 없어졌다 | 20.11절, 20.14절 |
| `src/text.rs`의 `the_stage_stub_of_contract_50_names_what_it_does_not_do` | `check`와 `plan`을 뺐다. 남은 골격은 `--test`, `--tag`다 | 20.11절 |

그 밖의 1단계 시험은 고치지 않았다.

**계획과 달라진 곳과 이유**

1. **`pair`는 `hbs plan`으로 보일 수 없다**(20.18절의 8).
   - `pair.plan`은 테스트 파일 둘의 `build_run`이고, `hbs plan`은 파일 하나만 받는다(20.3절).
   - 그래서 수용 시험은 파일 하나인 시나리오 아홉을 본다.
2. **F25가 더한 넷은 바꾸지 않았다.**
   - 지시와 띄운 글은 그 넷을 이 꾸러미 몫으로 적었다.
   - 그러나 그 넷(`tests/load`의 `a_toml_file_that_is_not_utf8_…`, `a_file_that_is_not_toml_…`, `a_path_that_is_not_unicode_…`, `a_type_file_of_the_install_that_does_not_decode_stops_the_run`)은 `run`이 A0~A12로 적재할 때 바뀌는 것이다. 20.14절도 "S2-N16b가 기대를 바꾸는 1단계 시험"으로 적었다.
   - 이 꾸러미는 `run`을 건드리지 않는다. 지금 그 기대는 사실이라, 바꾸면 시험이 틀린다.
   - 행 i3의 요청 9가 S2-N16a 몫으로 적은 것만 바꿨다.
3. **`plan`의 stdout 실패**는 `check`의 규칙으로 읽었다(20.18절의 3). 20.6절은 이것을 적지 않았다. `flush` 실패도 쓰지 못한 것으로 읽었다(20.18절의 4).
4. **`find_project`의 세 거절**은 `check`와 `plan`으로 닿지 않는다(20.18절의 11). 그 사례는 행 r1의 `loader::tests`다. 목록의 프로필, 프로젝트가 다른 파일, 레지스트리 문제 행마다의 사례도 행 r1의 `loader_cases`에 있다. 이 행은 그것이 `check`의 종료 코드와 stdout에 어떻게 닿는지를 `tests/check/calls`에서 본다.

**변이**

도구는 `D:\hbstudio-wt\n1\target\n16a-r2\mutate.py`, 결과는 `D:\hbstudio-wt\n1\target\n16a-r2\mutants.log`다. 변이를 하나씩 넣고 `hbs_cli` 시험 전체를 돌린 뒤 되돌렸다. 16개 가운데 15개가 잡혔다.

| # | 변이 | 잡은 시험 |
|---|---|---|
| 1 | 건너뜀 줄을 쓰지 않음 | `calls` 넷, `acceptance` 하나 |
| 2 | 단계 낱말을 `사전 점검`으로 | 같은 다섯 |
| 3 | `findings`를 세지 않음 | `acceptance` 둘, `calls` 넷 |
| 4 | `plan`이 계획 글을 쓰지 않음 | `acceptance` 하나, `calls` 둘 |
| 5 | `flush` 실패를 보지 않음 | `calls::an_output_that_fails_…` |
| 6 | 출력 실패를 쓸 때마다 말함 | 같은 시험 |
| 7 | `check`가 파일 하나만 받음 | `args::check_and_plan_read_…` |
| 8 | `plan`이 파일 여럿을 받음 | `args::every_row_after_check_and_plan…`, `binary` |
| 9 | `--image`를 모름 | 같은 둘 |
| 10 | `check`의 사용법 줄이 `run`의 줄 | `main::tests::the_usage_line_…` |
| 11 | 명령 없음의 옛 글 | `main::tests::the_usage_errors_…` |
| 12 | `--dut`를 테스트 파일보다 먼저 찾음 | `args::the_missing_ones_of_check_and_plan…` |
| 13 | 첫 파일만 적재 | `calls` 둘 |
| 14 | 건너뜀 줄에 이유가 없음 | `calls` 넷, `acceptance` 하나 |
| 15 | `build` 대신 `build_run(&[입력])` | 잡히지 않음. 같은 동작이다(`hbs_plan.md` 4절: "`build(input)`은 `build_run(&[input])`이다") |
| 16 | `-`로 시작하는 인자를 파일로 받음 | `args`, `binary` |

#### 수용 기준별 근거

1. **20.14절 S2-N16a 행의 사례**
   - 건너뛴 테스트의 줄: `calls::every_test_the_plan_skips_has_its_line_on_the_output_in_plan_order`와 `acceptance::check_names_the_test_a_scenario_skips_with_its_profile`.
   - 목록의 프로필(읽힘, 없음, 사슬 오류): r1의 `loader_cases::the_listed_profiles_are_read_beside_the_run_s_profile`와 `each_test_file_gets_the_listed_profiles_it_names`, 그리고 `calls::the_listed_profiles_count_as_the_plan_finds_them`.
   - `find_project`의 세 거절: r1의 `loader::tests` 셋.
   - 프로젝트가 다른 테스트 파일: r1의 `loader_cases::test_files_of_different_projects_stop_the_load`와 `calls::test_files_of_two_projects_stop_the_check_with_code_2`.
   - 레지스트리 문제 행마다: r1의 `loader_cases::each_registry_problem_row_shows_its_line`. 사례가 없는 두 행은 20.17절의 14에 적었다. 세지 않는다는 것은 `calls::registry_problem_lines_are_written_and_not_counted`가 본다.
2. **부록 A 5절**
   - `acceptance::check_shows_the_corpus_findings_in_the_words_of_boot_messages`:
     - `boot.hbt`와 `cycle.hbt`를 `ecu_a`로 검사한다. 줄은 `.diag`의 줄마다, 차례와 자리 그대로 나온다.
     - `boot.messages`의 열 줄이 그 가운데 바이트로 있다.
     - 마지막 줄은 사용자 자리의 줄이고, stdout은 비고, 종료 코드는 1이다.
   - `acceptance::plan_shows_the_reference_plan_of_every_scenario_of_one_test_file`:
     - 시나리오 아홉의 `<id>.plan`이 바이트로 같다. `ex_boot`는 `ecu_a`와 `ecu_b`로 본다.
     - 종료 코드는 0이고, `demo_fan_limit`만 1이다.
3. **넘김 목록만 바뀌었다.** 위 표에 있다.
4. **골격, 하류, gate**
   - `check.rs`에 골격이 없다. `CliError::NotInThisStage`는 `run`의 선택(S2-N16b 몫)만 쓴다.
   - `hbs_cli`에 의존하는 크레이트는 없다.
   - 핵심 gate가 통과했다.

#### 설계 결정과 이유

- 정한 읽기는 `hbs_cli.md` 20.18절의 1~12에 적었다.
- `Lines`는 `fmt`(19.7절의 14)와 같은 꼴이다. 한 번 실패하면 한 번 말하고 그 뒤로 쓰지 않는다. 쓰기 뒤의 `flush` 실패도 같은 실패로 본다.
- `checked_args(rest, Files::Many | Files::One)` 하나가 두 명령의 표를 읽는다. 20.3절은 `plan`을 "`check`와 같다"로 적었고, 다른 것은 둘째 파일뿐이다.
- 말뭉치 파일은 그 폴더에서 이름으로 준다. 그래서 줄의 경로가 `boot.messages`의 파일 이름과 같아지고, 줄 전체를 바이트로 견줄 수 있다.

#### gate 출력

### 행 r2

```
[gate] Selection: owners of changed files [hbs_cli, hbs_files]; crate entries []; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 615 file(s) from 20 dep-info file(s); none under legacy/, every .rs file scanned; 271 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 83 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.68s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 114 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.35s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 189 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.21s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

#### 계약과 다른 점, 남은 것

- `pair`의 계획은 `hbs plan`이 보이지 못한다(20.18절의 8).
- S2-N16b 몫으로 남은 것:
  - 20.14절의 넘김 목록. F25가 더한 넷도 여기에 든다.
  - `TestCount`의 글.
  - 선택 골격인 `CliError::NotInThisStage`.
- 프로세스 시험은 예제와 데모 프로젝트를 저장소 경로로 복사한다(`fixtures/s2/example`, `fixtures/s2/demo`). S2-CX가 옮기는 것은 std 팩뿐이라, 이 경로는 단계 경로가 아니다.

#### 의존성과 lock 변경

없음.

#### 리드에게 요청

1. **행 r1의 소절.** report.md가 없었으므로 이 보고에는 행 r1이 없다. 행 r1의 마지막 메시지를 "변경 요약"에 넣어 달라.
2. **F25의 넷.** 이것은 `run`의 넘김이다(20.14절). 이 꾸러미에서는 바꾸지 않았다. S2-N16b의 지시에 그 넷이 있는지 봐 달라.
3. **`pair`와 `hbs plan`.** 부록 A 5절을 테스트 파일 하나인 시나리오로 읽었다. `pair`도 보여야 한다면, `hbs plan`이 파일 여럿을 받게 하는 계약 변경이 필요하다.
4. **20.18절의 확인.** 특히 다음 넷이다.
   - 3: `plan`의 출력 실패를 `check`와 같게 읽었다.
   - 4: `flush` 실패도 쓰지 못한 것으로 읽었다.
   - 5: `check`와 `plan`도 `current_exe`로 설치를 찾고, 시뮬레이터 없이 돈다.
   - 12: 넘김의 범위.

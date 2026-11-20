# S2-N8 보고
- rev: 14 | package: S2-N8 | status: done
- branch: pkg/S2-N8 | commit: bfc4dc86497ec03e125dada59972b745be48b827 | gate: PASS

## 변경 요약

### S2-N8

- **커밋**: `bfc4dc86497ec03e125dada59972b745be48b827` (`S2-N8: 물결 2b, hbs_files (프로필 사슬, 팩 발견과 레지스트리 적재, 범위 패치, 이미지 구간, import, 발췌)`).
  - 부모는 base `42c3c4e`이고 커밋은 이것 하나다. 작업 트리는 깨끗하다.
  - 바뀐 경로 24개는 모두 범위 안이다: `crates/hbs_files/src/*.rs`, `crates/hbs_files/tests/**`, `crates/hbs_catalog/src/parts.rs`, `docs/interfaces/hbs_files.md`, `docs/interfaces/hbs_catalog.md`.
  - fixture, 자료 파일(`src/fixtures/**`, `fixtures/`), 보호 경로(`Cargo.toml`, `Cargo.lock`)는 건드리지 않았다.
- **한 일 (소스, `crates/hbs_files/src`)**
  - `chain.rs`, `read_profile_chain`(17절)
    - 잎의 이름은 파일 이름(`profile_name_of`)에서 온다. 조상의 이름은 앞 파일의 뿌리 `extends`에서 온다.
    - 파일마다 `read_input`으로 읽는다(기대 다이제스트가 있으면 대조한다). `parse_toml`로 `extends`만 읽고 옆의 `<이름>.dut.toml`로 간다.
    - 되풀이를 깊이보다 먼저 본다(`Cycle`, 그다음 `TooDeep`). `LengthMismatch`는 사슬을 다 읽은 뒤에 본다.
    - `NotText`, `ExtendsForm`, `Cycle`, `TooDeep`은 그 파일의 바이트에서 그 자리의 발췌를 싣는다. `Toml`은 `parse_toml`의 `Syntax`(발췌 포함) 그대로다.
  - `discover.rs`, `discover_packs`(19절)
    - 자리마다 폴더만 나열한다. 링크는 폴더가 아니다.
    - 폴더 이름의 바이트 순서로 `pack.toml`을 정확한 바이트로 읽는다.
    - 제품 자리에서 매니페스트가 없는 폴더는 `ManifestMissing`이다. 프로젝트 자리에서는 팩이 아니다.
    - 문제마다 그것을 만난 자리를 싣는다.
    - 폴더가 256개를 넘는 자리는 `TooMany` 하나이고 그 자리의 팩은 없다.
    - 매니페스트는 1 MiB보다 1바이트 더까지만 읽고, 그 길이로 `TooLarge`를 본다.
  - `load.rs`, `load_registry`(29.1절). 차례대로 한다.
    - 발견하고, 발견 문제를 `PlaceProblem`으로 옮긴다.
    - 팩마다 매니페스트를 `parse_toml`로 읽고 `decode_manifest(트리, Some(폴더 이름))`으로 복호한다.
    - 나열된 파일을 읽는다(`pack.toml`은 발견이 읽은 바이트를 쓴다). 그 바이트로 팩 다이제스트를 짓는다.
    - 타입 파일의 트리와 글, 그룹 명령 파일의 글을 조각에 넣는다.
    - 상태, 고정(`Fits` 또는 요구의 철자를 든 `Unfit`), `type_pins`, `unmatched_pins`를 채우고, `not_read`는 `[User]`다.
    - 파일 내용의 문제는 그 파일의 바이트를 싣는다(`NotText`의 `bytes`, `NotToml`과 `Manifest`의 `text`).
  - `patch.rs`, 네 패치(21절, 규칙 (a)~(d))
    - 트리가 `parse_toml(source)`와 같지 않으면 `StaleTree`다.
    - `patch_set_value`는 값 토큰만 바꾼다.
    - `patch_insert_key`는 표 몸의 마지막 쌍이 끝나는 줄 뒤에 넣는다. 줄바꿈은 그 줄의 것이고, 그 줄에 없으면 문서의 것이다.
    - `patch_remove_key`는 쌍의 줄 전체와 줄바꿈 하나를 지운다.
    - `patch_append_table`은 파일 끝에 표를 붙인다.
    - 글은 탈출을 한 기본 글로 쓰고, 맨 키가 될 수 없는 키는 따옴표로 쓴다.
  - `image.rs`, `image_segments`(22절)
    - ELF: 32비트와 64비트, 두 바이트 순서. 적재 머리마다 물리 주소와 파일 크기로 구간 하나다.
    - Intel HEX: 00, 01, 02, 04를 읽고 03, 05는 버린다. 체크섬을 모두 보고, 이어진 데이터를 합치고, 끝 레코드를 요구한다.
    - 이진 파일은 `base`로 구간 하나다.
    - 구간을 정렬하고 겹침은 거부한다. HEX의 `Malformed`는 그 바이트의 발췌를 싣는다.
  - `import.rs`, `read_import`(23절)
    - 경로의 꼴은 `resolve_sibling`이 본다.
    - 쓴 조각마다 폴더를 나열해 대소문자를 견준다(`CaseMismatch { on_disk }`).
    - 파일을 정확한 바이트로 읽고, UTF-8이 아니면 `NotText`와 발췌다.
  - `input.rs`: `read_input`의 읽기를 크레이트 안의 `read_exact`로 뺐다. `read_import`와 `load_registry`가 쓴다. `read_input`의 답은 같다.
  - 없앤 것
    - 다섯 열거의 `NotInThisStage`: `ChainError`, `DiscoveryProblem`, `PatchError`, `ImageError`, `ImportRead`.
    - `lib.rs` 머리 주석의 골격 문장.
- **한 일 (`hbs_catalog`, `src/parts.rs`)**
  - `PlaceProblem::NotInThisStage`를 없앴다(결정 24절, 28절의 7).
  - `PlaceProblem::Unreadable`의 문서 주석에 "매니페스트를 읽지 못함"을 더했다.
  - `PartProblem::Unreadable`에서 "적재기의 한도" 문장을 지웠다. 나열된 파일에는 한도가 없다(29.1절의 6).
- **한 일 (시험, `crates/hbs_files/tests`)**: 통합 시험 188개와 단위 시험 3개가 모두 통과한다.
  - 새 모듈 여덟: `chains`, `discovery`, `load_cases`, `patches`, `locality`(속성 시험), `images`, `imports`, `data_files`.
  - `skeleton`은 골격이던 함수들이 같은 입력에 주는 동작의 시험으로 다시 썼다(결정 23절, S2-C2 d1의 5).
  - `registry_load`의 골격 답 시험은 저장소 세 자리(제품 자리만, 예제, 데모)의 적재 시험으로 바꿨다. 발췌 시험과 시그니처 시험은 그대로다.
  - `surface`에서 골격 갈래의 팔 하나를 지웠다.
  - `support`에 도움 함수를 더했다: scratch 폴더(한글과 빈칸), `make`, `write`, `remove`, `toml`, `shown`.
- **한 일 (문서, 결정 17절)**
  - `hbs_files.md`: 골격을 말하던 문장을 고쳤다. 자리는 머리, 1절 끝, 9절의 표, 14절의 코드 블록, 14.1절, 14.2절, 16.1절의 두 행, 26.2절, 27절, 29절, 29.5절이다.
  - `hbs_files.md` 31절을 새로 썼다. 이 꾸러미가 고른 읽기 21개다.
  - `hbs_catalog.md`: 머리의 상태 문장, 23.1절 표면의 `PlaceProblem`과 그 주석, 23.1절 끝의 골격 문장.
- **계획과 달라진 곳과 이유**
  - **수용 기준 1의 발견 사례**(부록 B D-2.5: 자리 셋, 충돌, 폴더 이름 어긋남, 사용자 판 둘)
    - 계약 23의 글(19절, 27절, 28절의 5와 6)대로 했다. 발견은 두 자리이고, 사용자 자리는 2단계에 읽지 않는다(`not_read`).
    - 충돌과 폴더 이름은 발견의 문제가 아니다. `load_cases`가 본다.
      - 두 자리의 같은 id(한 팩, 그리고 충돌)는 `load_registry`와 `Registry::build`로 본다.
      - 폴더 이름과 다른 `id`는 `name-mismatch`로 본다.
    - "사용자 판 둘"은 사례가 없다.
  - **수용 기준 1의 "적재 문제의 발췌"**
    - 적재 문제는 발췌가 아니라 바이트를 싣는다(S2-C4).
    - 시험은 적재기가 낸 문제마다 그 바이트에서 지은 발췌를 본다(`load_cases`).
  - 계약 문서가 정하지 않은 자리에서 고른 것은 `hbs_files.md` 31절에 있다. 주도 세션이 봐야 할 것은 "리드에게 요청"에 있다.

## 수용 기준별 근거

1. 부록 B D-2.5의 둘째 항목.
   - **국소성 속성**: `locality::every_patch_of_a_generated_document_is_local`(proptest 256건).
     - 스키마 여섯(프로필, 벤치, 매니페스트, 프로젝트, 시뮬레이션 모델, 타입 파일)의 낱말로 문서를 짓는다.
     - 문서마다 네 연산을 검사한다.
       - 닿는 모든 스칼라 경로에 `patch_set_value`.
       - 넣기를 받는 모든 표에 `patch_insert_key`.
       - 모든 쌍에 `patch_remove_key`.
       - `patch_append_table` 하나.
     - 기대하는 트리는 옛 트리를 패치만큼 옮기고 대상만 바꾼 것이다. 결과의 `parse_toml`이 그것과 같아야 한다.
     - 패치는 BOM, CRLF, UTF-8 열을 가르지 않는다.
     - 받지 않는 표와 쌍은 정해진 거부(`NotATable`, `NotAScalar`)를 받는다.
     - `every_patch_of_every_data_file_is_local`은 저장소의 자료 파일 열여덟과 그 CRLF 꼴에 같은 검사를 한다.
   - **이미지 세 꼴의 바이트 사례와 거절**: `images`.
     - ELF는 32비트와 64비트, 두 바이트 순서를 필드마다 지어 본다.
     - 가상 주소를 물리 주소와 다르게 두었다. 가상 주소를 읽으면 시험이 틀린다.
   - **`Syntax`, 사슬 오류, 적재 문제의 발췌**
     - `excerpts`: 계약 행의 것이다.
     - `chains`: `NotText`, `ExtendsForm`, `Cycle`, `TooDeep`, `Toml`. 줄, 칸, 글을 손으로 셌다.
     - `images`: HEX의 `Malformed`.
     - `imports`: `NotText`.
     - `load_cases`, `registry_load`: 적재 문제의 바이트에서 지은 발췌.
   - **한글과 빈칸이 든 scratch 폴더 위의 발견**: `discovery`.
     - 두 자리, 매니페스트 없는 폴더, 같은 폴더를 두 자리로 준 경우.
     - 순서, 두 한도, 읽지 못하는 자리.
     - 충돌과 폴더 이름은 `load_cases`다.
   - **자료 파일마다 `decode(parse_toml(bytes))`**
     - `data_files`: 예제, 데모, std의 타입 파일 여섯과 매니페스트.
     - `chains`: `ecu_b`에서 `ecu_a`까지를 층마다 풀어 `dut_ecu_b()`와 견준다.
2. **21절의 규칙 (a)~(d)의 바이트 사례**(`patches`)
   - (a), (b): `insert_key_keeps_the_end_of_the_document`.
   - (c): `remove_key_removes_the_whole_lines_and_one_line_break`.
   - (d)와 그 줄의 줄바꿈: `insert_key_goes_after_the_last_pair_of_the_table_s_body`.
3. **`load_registry`와 `read_import`**
   - `registry_load`가 손으로 만든 fixture와 견준다.
     - 제품 자리만: `std_registry()`, `digest_std_registry()`.
     - 예제: `acme.relay8`의 조각, `registry.txt`의 `pack` 값, `digest_example_registry()`.
     - 데모: `registry_demo()`, `digest_demo_registry()`.
   - `read_import`의 사례는 `imports`와 `skeleton`이다.
   - 매니페스트 없는 제품 자리 폴더가 문제라는 것은 `discovery`와 `load_cases`가 본다.
4. **`NotInThisStage`와 하류**
   - `hbs_files`와 `hbs_catalog`의 `src/`에 `NotInThisStage`가 없다(`PlaceProblem`의 것 포함).
   - 범위의 하류 크레이트 시험은 핵심 gate에서 통과했다: `hbs_catalog` 210, `hbs_cli` 138, `hbs_run_store` 33, `hbs_simhost` 30.

## 설계 결정과 이유

- **패치의 트리 확인은 다시 읽기다.**
  - "소스에 속하지 않는 트리"의 기준은 `parse_toml(source) == tree`다. 가장 좁고 빠짐이 없다.
  - 비용은 문서 한 번 읽기다. 패치 하나도 어차피 문서 크기에 비례한다.
- **넣기와 지우기는 뿌리와 머리 표에서만 받는다.**
  - 점 키의 줄을 지우면 같은 부모를 처음 쓴 줄이 바뀐다. 부모의 키 범위가 다른 줄로 옮겨 가므로 국소성이 깨진다. 그래서 점 키 안의 쌍은 `NotATable`이다.
  - 인라인 표와 부모로만 있는 표도 다른 꼴을 다시 써야 하므로 같다.
- **표 몸의 끝은 트리에서 찾는다.**
  - 머리의 시작은 트리의 표 범위(`[`로 시작하는 것)에서, 쌍의 끝은 키와 값의 범위에서 구한다.
  - 여러 줄 글이나 배열 안의 `[`를 머리로 잘못 읽는 일이 없다.
- **발견에서 링크를 따라가지 않는다.** 따라가면 준 자리 밖을 읽는다(25.1절의 2).
- **`TooMany`인 자리는 팩을 주지 않는다.** 256개를 고르는 것이 짐작이다.
- **`read_exact`를 따로 두었다.**
  - `read_import`와 `load_registry`는 읽기 실패의 종류(`NotFound`)가 필요하다. `read_input`의 `Read`는 글만 싣는다.
  - 같은 읽기를 크레이트 안의 함수 하나로 두었고 `read_input`도 그것을 쓴다.
- **그룹 id에 `unreachable!`를 쓴다.** 복호된 매니페스트의 그룹 id는 언제나 `TypeId` 꼴이다(`hbs_bench.md` 30절의 19). 아니면 깨진 내부 불변식이다(ER-5).

## gate 출력

```
[gate] Scans: 1154 files outside legacy/ (1152 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 130 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_catalog, hbs_files]; crate entries [hbs_catalog, hbs_run_store, hbs_simhost, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 662 file(s) from 28 dep-info file(s); none under legacy/, every .rs file scanned; 225 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋하기 전의 작업 트리에서 돌렸다(24개 경로). 커밋은 그 트리를 그대로 담는다. 전체 기록은 `D:\hbstudio-wt\n1\target\s2n8\gate1.txt`에 있다.

## 계약과 다른 점, 남은 것

- 계약과 다른 동작은 없다. 계약이 고르지 않은 자리는 `hbs_files.md` 31절에 적었다.
- **확인하지 못한 것**
  - 발견이 심볼릭 링크와 junction을 건너뛰는 것은 시험하지 않았다.
    - 링크를 만들려면 권한(개발자 모드)이나 프로세스(`mklink`)가 필요하다.
    - 표준 라이브러리의 `FileType::is_dir`이 이름 대리 재분석 지점을 폴더로 보지 않는다는 것에 기댄다.
  - 권한으로 읽지 못하는 파일은 만들 수 없었다. 나열된 파일의 `Unreadable`과 import의 `Unreadable`은 파일 자리에 폴더를 두어 만들었다.
  - ELF와 HEX의 판독 규칙은 형식 명세에서 끌어냈다. 이 PC의 도구 사슬로 만든 이미지로 확인하지 않았다(계획 L-11과 같다).
- **G 차선**
  - `hbs_workspace`는 `PatchError`를 쓴다(`SettingsError::Patch`).
  - 없앤 갈래 `NotInThisStage`를 짚는 곳은 없다(grep으로 확인).
  - N worktree는 gpui 크레이트를 빌드하지 않는다. 전체 gate가 확인한다.
- `demo-pack.md` 9절 표의 S2-N8 행("닫을 것")은 범위 밖이라 고치지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **31절의 읽기 21개를 확인해 달라**(결정 17절). 아래 2~5가 특히 결정이 필요하다.
2. **매니페스트 폴더가 없는 프로젝트 자리**(31절의 6)
   - 주어진 자리를 나열하지 못하면 폴더가 없어서여도 `Unreadable`이다(19절의 글자 그대로).
   - 그래서 `.hbstudio\packs`가 없는 프로젝트에 `project_pack_place`를 주면 레지스트리 문제가 하나 생긴다. 문제는 보이고 숨지 않는다.
   - 길은 둘이다. 부르는 쪽(S2-N16a, S2-G3b)이 그 폴더가 없을 때 `None`을 준다. 또는 계약이 "없는 자리는 빈 자리"로 바꾼다.
3. **i64 밖의 정수 패치**(31절의 16)
   - `TomlScalar::Integer(i128)`를 십진수 그대로 쓴다. TOML 정수의 범위(i64) 밖의 값은 `parse_toml`이 거부하는 문서를 만든다.
   - `PatchError`에 갈래를 더할지(계약 변경), 부르는 쪽의 몫으로 둘지 정해 달라.
4. **규칙 (c)의 결과 문장**(31절의 17)
   - 21절은 "파일은 여전히 줄바꿈 없이 끝난다"고 적었다. 지운 줄 앞의 줄이 빈 줄이면 이 문장이 맞지 않는다. 그 앞 줄의 줄바꿈이 남는다.
   - 규칙대로 줄바꿈 하나만 지웠다. 21절의 문장을 다듬을지 정해 달라.
5. **ELF에서 더한 거부**(31절의 18)
   - 22절이 적지 않은 셋을 `Malformed`로 거부한다: 적재 구간의 데이터가 파일 밖, `PN_XNUM`, 프로그램 머리보다 짧은 머리 항목.
   - 짐작하지 않으려고 그렇게 했다. 받아들일지 정해 달라.
6. **S2-N16a와 S2-G3b의 브리프에 넘길 것**
   - 발견은 링크를 따라가지 않는다.
   - `TooMany`인 자리는 팩을 주지 않는다.
   - `CaseMismatch::on_disk`는 쓴 경로를 디스크의 철자로 고친 글이다.
   - 패치는 뿌리와 머리 표에서만 넣기와 지우기를 받는다. 설정 파일의 키가 뿌리나 머리 표에 있어야 한다.

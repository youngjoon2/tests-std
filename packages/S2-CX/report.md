# S2-CX 보고
- rev: 14 | package: S2-CX | status: done
- branch: pkg/S2-CX | commit: 9b89951ec805bc7e5389e8d490dcd124aa874d78 | gate: PASS

(하네스가 `D:\hbstudio-wt\coord\packages\S2-CX\report.md` 쓰기를 막았다("Subagents should return findings as text"). 그래서 지시에 따라 같은 내용을 이 메시지에 넣는다. 주도 세션이 report.md에 옮겨 주기 바란다.)

## 변경 요약

### 본문

- 커밋: `9b89951ec805bc7e5389e8d490dcd124aa874d78`(`pkg/S2-CX`, base `f4f5eae`). 경로 34개(이름 바꾸기 6 포함). 작업 트리는 깨끗하다. 커밋은 gate를 통과한 트리 그대로다.

#### 조사 (고치기 전에 했다. worktree `n3`, base `f4f5eae`, `git grep`)

**옮긴 경로를 글로 적은 파일(크레이트마다)**
- `hbs_catalog`
  - `src/fixtures/std_pack.rs`: `include_str!` 일곱(`fixtures/s2/packs/std/...`)과 그 주석 (지시의 목록)
  - `src/fixtures/mod.rs` 4줄과 24줄의 주석 (목록)
  - `src/fixtures/supply.rs` 17~18줄: `TEXT_SUPPLY_V1`의 `include_str!("../../../../packs/std/types/supply.type.toml")`. **목록 밖**이다. 목표 3이 고칠 자리인데 `mod.rs`가 아니라 이 파일에 있다
  - `tests/build/mod.rs` 85줄 주석 (목록)
  - `tests/std_files/mod.rs`: 37~79줄의 경로 일곱. 131줄에서 `std.txt`와 견준다. 결정 24절의 3이 말한 시험 셋 가운데 하나다 (목록)
  - `tests/type_file/mod.rs` 151줄 `assert_eq!(path, "packs/std/types/supply.type.toml")`: 1단계 `types.txt`의 경로 칸이다. **목록 밖**
  - `tests/cases/mod.rs` 108줄: 주석뿐이다. **목록 밖**
- `hbs_files`
  - `src/fixtures/mod.rs`의 `product_place()` (목록)
  - `tests/registry_digests/mod.rs` 202줄과 `tests/std_pack_files/mod.rs` 52줄: `std.txt` 시험 셋의 나머지 둘 (목록)
  - `tests/registry_load/mod.rs` 63줄 주석 (목록)
  - `tests/product_place/mod.rs` 14줄, 19~24줄: `ends_with(fixtures/s2/packs)`를 본다. **목록 밖**이다. `product_place()` 자신의 시험이고, 주석에 "until the cutover package S2-CX"라고 적혀 있었다
  - `tests/fixture_files/mod.rs` 113줄: `types.txt`의 경로 칸이다. **목록 밖**
  - `tests/input_files/mod.rs`(고치지 않음): `types.txt`가 적은 경로마다 디스크의 파일을 읽어 다이제스트를 견준다. 그래서 `types.txt`를 그대로 두면 이 시험이 실패한다
- 데이터: `fixtures/s2/digests/std.txt`의 경로 칸 일곱. `fixtures/s1/digests/types.txt`의 경로 칸 `packs/std/types/supply.type.toml`(**목록 밖**)
- 문서(범위 안): `fixtures/README.md`, `docs/interfaces/hbs_files.md`(550, 581줄), `docs/interfaces/hbs_catalog.md`(3, 31, 411, 457, 463, 500, 888~892, 927줄)
- 범위 밖이라 고치지 않은 글. 시험의 기대가 아니고 주석이나 문서다:
  - `docs/interfaces/demo-pack.md` 132, 137, 141줄
  - `hbs_cli.md` 171, 1540, 1544줄. `hbs_workspace.md` 1471줄
  - `crates/hbs_cli`: `src/link.rs` 855~861줄, `tests/run_digests/mod.rs` 64줄, `tests/scenarios/mod.rs` 12줄, `tests/support/mod.rs` 79줄
  - `crates/hbs_simhost`: `tests/reissues/mod.rs` 10~12줄, `tests/stage_two_premises/mod.rs` 9줄
  - `crates/hbs_wire/tests/reissues/mod.rs` 210줄
  - `crates/hbs_workspace/tests/support/mod.rs` 289줄(G 차선)
- G 차선: 옮겨 둔 경로를 글로 적은 G 크레이트는 없다. 시험은 `product_place()`나 `hbs_catalog::fixtures`의 글로만 제품 자리에 닿는다.

**물러난 1단계 기준(W-5)을 아직 읽는 곳(크레이트마다)**
- `fixtures/s1/script/diag/*`(파일 44개): `hbs_script`의 `src/fixtures/corpus.rs`(`DIAG_CASES` 22개의 `include_str!`, `diag_case`, `document_primary_value`)와 `tests/diag/mod.rs`
- 1단계 대화록 여덟: `hbs_wire/tests/support/mod.rs`. 묶음 A의 바이트 기준으로 읽는다
- 1단계 기록 아홉: `hbs_record/src/fixtures/files.rs`(`TEXT_RUN_<ID>`). 그것을 `hbs_record`, `hbs_wire`, `hbs_run_store`의 시험이 쓴다. `pass.run.jsonl`은 `hbs_run_store/src/units.rs`도 읽는다
- `fixtures/s1/digests/runs.txt`와 `fixtures/s1/runs/digest_texts/*`(열 개): `hbs_record`의 `src/fixtures/files.rs`와 `tests/files`. `registry.txt`는 `hbs_wire/tests/transcripts`도 읽는다
- OD-20의 1단계 계획 fixture: 파일이 아니라 `hbs_plan/src/fixtures/`의 값이다. `hbs_plan`과 `hbs_engine`의 시험이 쓴다
- `hbs_simhost`와 `hbs_cli`의 시험은 이것들을 읽지 않는다. `hbs_cli`가 읽는 1단계 파일은 참으로 남는 `variants.lines` 둘과 `peer_faults_results.lines`뿐이다

#### 한 일

1. **목표 1**
   - `fixtures/s2/packs/std/{pack.toml,types/*.type.toml}`를 `git mv`로 `packs/std/`에 옮기고 빈 폴더 `fixtures/s2/packs/`를 지웠다.
   - 옮기기 전후의 sha256이 같다(`sha256sum`, `Get-FileHash` 두 도구로 셌다):

     | 파일 | sha256 |
     |---|---|
     | `pack.toml` | `ebf09bb4…3bcd` |
     | `supply` | `a77b8fb4…f2cb` |
     | `relay` | `eed369b8…d8be` |
     | `debugger` | `bc5426d7…0df` |
     | `console` | `8c478871…1931` |
     | `can` | `b018203f…5345` |
     | `raw` | `7f114c55…d37d` |

   - 팩, 레지스트리, 실행 입력 다이제스트는 바뀌지 않았다. 그것을 보는 시험(`registry_digests`, `std_pack_files`, `run_digests`, `reissues`)이 그대로 통과한다.
2. **목표 2**: `product_place()`가 `repository().join("packs")`를 답한다. `hbs_files/tests/product_place`도 새 자리를 보게 바꿨다:
   - 절대 경로이고, 이름이 `packs`이고, 그 위 폴더에 `crates/hbs_files/Cargo.toml`이 있다.
   - 시험 이름은 `..._is_the_packs_folder_of_this_repository`로 바꿨다.
3. **목표 3**
   - 1단계 바이트(`cb7c4bad…eef7`, 1411바이트)를 `fixtures/s1/types/supply.type.toml`로 옮겨 얼렸다.
   - `TEXT_SUPPLY_V1`(`hbs_catalog/src/fixtures/supply.rs`)이 그 파일을 가리킨다.
   - `supply_v1()`, `registry_two_majors()`, `registry_with_destructive()`는 손대지 않았다.
   - `types.txt`의 경로 칸을 `fixtures/s1/types/supply.type.toml`로 바꿨다. 값은 그대로다. 그것을 글로 견주는 두 시험(`hbs_catalog/tests/type_file` 151줄, `hbs_files/tests/fixture_files` 113줄)도 경로만 바꿨다.
4. **목표 4**: 지운 파일이 **없다**. W-5가 물러났다고 한 파일이 모두 아직 시험이나 fixture에서 읽힌다(위 조사). 그래서 지시대로 지우지 않고 보고한다.
5. **목표 5**: `fixtures/README.md`를 맞췄다.
   - 1단계 표의 첫 행을 얼린 사본으로 바꾸고 읽는 크레이트를 고쳤다(`hbs_cli`를 뺐다).
   - 2단계 표의 std 팩 두 행을 `packs/std/`로 바꿨다.
   - Rust fixture 표의 `product_place()` 칸을 고쳤다.
   - 덧붙임 1: 예외가 끝났다는 것, 얼린 사본, 경로만 바꾼 시험을 적었다.
   - 덧붙임 5: 마지막 행을 끝난 것으로 적고, "지운 것 없음"과 아직 읽는 곳의 표를 더했다.
   - 2단계 절의 머리말을 고쳤다.
6. **목표 6**: `std.txt`의 경로 칸 일곱을 `packs/std/<경로>`로 바꿨다. 시험 셋(`hbs_catalog/tests/std_files`, `hbs_files/tests/std_pack_files`, `hbs_files/tests/registry_digests`)은 경로 글만 바꿨다.
7. **문서**
   - `hbs_catalog.md`: 머리말, 8절, 12.1절, 14절, 17절의 제목과 17.1절, 17.3절.
   - `hbs_files.md`: 550, 581줄.
8. **주석**: `hbs_catalog`와 `hbs_files`의 시험과 fixture에서 "staged"를 "stage-2"로 바꿨다. 범위 안의 주석만이다.
9. **스캔(L-7)**: 데모 팩 증명 검색을 `crates/*/src packs`에 돌렸다. `packs/` 아래에는 맞는 줄이 없다.

#### 계획과 달라진 곳과 이유

- **지운 것이 없다(L-8, 목표 4).** 계획은 물결 꾸러미들이 시험을 옮겼으니 지울 파일이 남는다고 보았다. 실제로는 옮긴 크레이트가 `hbs_simhost`와 `hbs_cli`뿐이다. `hbs_script`, `hbs_wire`, `hbs_record`, `hbs_run_store`, `hbs_plan`, `hbs_engine`은 같은 파일을 1단계의 얼린 바이트 기준으로 계속 읽는다. 지시대로 지우지 않았다.
- **`types.txt`의 경로 칸과 시험 둘의 경로 글(목록 밖).**
  - 이유: `hbs_files/tests/input_files`는 `types.txt`가 적은 경로를 디스크에서 읽어 다이제스트를 본다. 전환 뒤 `packs/std/types/supply.type.toml`은 2단계 바이트다. `types.txt`를 그대로 두면 그 시험이 실패하고, 1단계 기준이 거짓이 된다(W-5는 다른 1단계 기준이 참으로 남는다고 했다).
  - 그래서 경로 칸만 사본으로 바꿨다. 그 경로를 리터럴로 적은 시험 둘은 경로 글만 바뀌었다. 결정 24절의 3이 `std.txt`에 준 것과 같은 종류의 바꿈이다. 값과 그 밖의 기대는 그대로다.
- **`hbs_files/tests/product_place`(목록 밖).** `product_place()` 자신이 옮겨 둔 자리라는 것을 보던 시험이다. 목표 2가 바꾸는 값이라서 새 자리를 보게 고쳤다. 다른 시험의 기대는 바뀌지 않았다.
- **`hbs_catalog/src/fixtures/supply.rs`(목록 밖).** `TEXT_SUPPLY_V1`이 실제로 있는 파일이다(목표 3).
- **얼린 사본의 이름: `fixtures/s1/types/supply.type.toml`.**
  - `fixtures/s1/digests/types.txt`와 짝이 맞는다.
  - 매니페스트 없는 `packs/std` 꼴의 폴더를 `fixtures/s1/` 아래에 두면 제품 자리처럼 보이므로 피했다.
- **시험 함수 이름은 바꾸지 않았다.** `hbs_catalog/tests/properties`의 세 이름에 "staged"가 남는다(`every_edit_of_a_staged_std_tree_keeps_the_properties`, `the_staged_std_trees_keep_the_properties`, `removing_or_retyping_any_one_place_of_a_staged_std_tree_keeps_the_properties`). 시험 이름을 바꾸는 것은 경로 글 밖이라서다.

## 수용 기준별 근거

1. **목표 1~6**: 위 "한 일"의 1~6이다. 목표 4는 지울 수 있는 파일이 없어서 지운 것이 없다(보고).
2. **기대가 바뀌지 않았다.** 시험에서 바뀐 것은 아래 셋과 주석뿐이다. 값, 바이트 수, 줄 수, 다이제스트의 기대는 그대로다.
   - `std.txt` 시험 셋과 `types.txt` 시험 둘의 경로 리터럴
   - `product_place()` 자신의 시험
   - 다이제스트가 그대로임은 두 도구로 확인했다. 다이제스트를 견주는 시험이 모두 통과한다.
3. **핵심 gate PASS.** 39개 시험 바이너리에서 2380개가 통과했고 실패는 없다. 전체 gate는 주도 세션의 몫이다. G 크레이트는 고치지 않았고, 옮겨 둔 경로를 적은 G 크레이트도 없다.

## 설계 결정과 이유

- `product_place()`는 리터럴 `"packs"`로 짓는다. `PRODUCT_PACKS` 상수를 쓰지 않은 것은, 쓰면 `hbs_cli/tests/install`의 견줌(`file_name() == PRODUCT_PACKS`)이 같은 값끼리의 견줌이 되기 때문이다.
- 얼린 사본은 `git mv`로 만들었다. 바이트가 그대로이고, `packs/std/types/supply.type.toml` 자리에는 2단계 파일이 이름을 바꿔 들어갔다.

## gate 출력

```
[gate] Paths: 40 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 334 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 652 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1504 files outside legacy/ (1502 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 5 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_catalog, hbs_files]; crate entries [hbs_schema, hbs_script, hbs_bench, hbs_plan, hbs_record, hbs_wire, hbs_engine, hbs_sim, hbs_simhost, hbs_run_store, hbs_cli]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s1/digests/types.txt, fixtures/s1/types/supply.type.toml, fixtures/s2/digests/std.txt, packs/std/pack.toml, ...)]; u...
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1715 file(s) from 44 dep-info file(s); none under legacy/, every .rs file scanned; 481 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 로그: `D:\hbstudio-wt\n3\target\s2cx-gate1.log`. 여기의 `NotInThisStage` 다섯은 이 꾸러미 전부터 있던 시험과 주석, 문서의 낱말이다.

## 계약과 다른 점, 남은 것

- 목표 4로 지울 파일이 없다. W-5와 L-8의 "어느 시험도 읽지 않는다"는 전제가 맞지 않았다(위 조사).
- 범위 밖의 글이 전환을 앞날로 적거나 지금은 틀린 것을 적는다:
  - `crates/hbs_cli/src/link.rs` 855줄 "S2-CX deletes them"과 `tests/scenarios/mod.rs` 12줄 "S2-CX retires them": 지우지 않았으므로 틀린 말이 되었다.
  - `hbs_cli.md` 1544줄 "S2-CX가 지운다": 같다.
  - `hbs_script/tests/diag/mod.rs` 머리 주석 "until the cutover package removes both": 지우지 않았다.
  - `demo-pack.md` 132, 137줄: 증명 규칙과 검색 명령이 없어진 `fixtures/s2/packs/std`를 적는다. 그 명령을 그대로 돌리면 그 경로에서 grep 오류가 난다.
  - `hbs_cli.md` 171, 1540줄, `hbs_workspace.md` 1471줄, `hbs_simhost`·`hbs_wire`·`hbs_workspace`의 시험 주석(조사의 목록): 전환을 앞날로 적는다.
- 남은 것: 데이터와 시험의 남은 일은 없다. 위의 글은 단계 끝 문서 손질의 몫이다.

## 의존성과 lock 변경

없음

## 리드에게 요청

1. **목록 밖에서 바꾼 경로 글을 확인해 달라.**
   - `types.txt`의 경로 칸과 그것을 글로 견주는 두 시험(`hbs_catalog/tests/type_file`, `hbs_files/tests/fixture_files`)
   - `hbs_files/tests/product_place`
   - 결정 24절의 3과 같은 종류다. 값은 바뀌지 않았다.
2. **물러난 1단계 파일을 어떻게 할지 정해 달라.** 지우려면 그것을 읽는 크레이트를 범위에 넣은 꾸러미가 그 시험과 fixture를 먼저 바꿔야 한다:
   - `hbs_script`의 `src/fixtures/corpus.rs`(`DIAG_CASES`)와 `tests/diag`
   - `hbs_wire`의 `tests/support`
   - `hbs_record`의 `src/fixtures/files.rs`와 `tests/files`
   - `hbs_run_store`의 `src/units.rs`와 시험
   - `hbs_plan`과 `hbs_engine`(1단계 계획 fixture)

   다른 길은 그 파일들을 묶음 A와 기록 핵심의 얼린 기준으로 남긴다고 정하는 것이다. 어느 쪽이든 `fixtures/README.md` 덧붙임 5와 위의 틀린 글(link.rs 855, scenarios/mod.rs 12, hbs_cli.md 1544, hbs_script tests/diag 머리 주석)을 함께 맞춰야 한다.
3. **단계 끝 문서 손질에 넘길 것**: `demo-pack.md` 5절(검색 경로 `fixtures/s2/packs/std`를 빼야 한다)과 위 "남은 것"의 글, 그리고 `hbs_catalog/tests/properties`의 "staged"가 든 시험 이름 셋.
4. **S2-T와의 접점**: 이 꾸러미 뒤 `fixtures/s2/packs/std/`는 없다. S2-T의 brief는 두 자리를 모두 견딘다고 적었다. `packs/` 아래에서 데모 팩 검색에 맞는 줄은 없다.
5. **수용의 남은 부분**: 전체 gate를 돌려 달라. G 크레이트는 core 선택에 들지 않아 이 꾸러미에서 빌드되지 않았다.

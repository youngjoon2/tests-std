# S2-CX 검토
- reviewed_commit: 9b89951ec805bc7e5389e8d490dcd124aa874d78 | base: f4f5eae5b36c6a6ee29dde1efdad618244ed8441 | verdict: PASS

## 수행한 검증

- `brief.md`, `scope.txt`, `report.md`, `S2-C\plan.md`의 W-5, 7.2절 S2-CX 행, L-7, L-8, `S2-C\decisions.md`의 24절 3과 52절을 읽었다. worktree의 `AGENTS.md`는 Instruction-Rev 14이고 `D:\hbstudio\AGENTS.md`와 같다.
- `git diff f4f5eae 9b89951`을 처음부터 끝까지 읽었다(34개 경로, 이름 바꾸기 6. `--no-renames`로는 40개).
- 바이트: `git ls-tree`로 blob id를 견줬다.
  - base의 `fixtures/s2/packs/std/` 일곱 파일과 커밋의 `packs/std/` 일곱 파일은 blob이 모두 같다(`pack.toml` fc84ffd8, `supply` 07537c8c, `relay` aa7b041e, `debugger` acad0329, `console` c30a216a, `can` 2bfae5cb, `raw` 052e4fe3).
  - base의 `packs/std/types/supply.type.toml`과 커밋의 `fixtures/s1/types/supply.type.toml`은 같은 blob(868549f7)이다. `sha256sum`으로 cb7c4bad…eef7, 1411바이트, 71줄이다.
  - 커밋의 일곱 파일을 `sha256sum`으로 셌다. `std.txt`의 값과 같고, 바이트 수는 `tests/std_files`의 기대(530, 3217, 1125, 4801, 1326, 958, 250)와 같다.
  - 커밋에 `fixtures/s2/packs/`가 없다. 디스크의 `packs/`에는 그 일곱 파일만 있다.
- 시험 기대: `crates/` 아래에서 주석이 아닌 바뀐 줄을 모두 뽑아 보았다. 바뀐 것은 아래뿐이다.
  - `include_str!` 경로 여덟
  - `std.txt` 시험 셋의 경로 글
  - `types.txt` 시험 둘(`hbs_catalog/tests/type_file`, `hbs_files/tests/fixture_files`)의 경로 글
  - `product_place()`의 몸과 그 자신의 시험(`hbs_files/tests/product_place`)

  값, 바이트 수, 줄 수, 다이제스트의 기대는 하나도 바뀌지 않았다.
- `std.txt`와 `types.txt`의 변경은 경로 칸뿐이다. 다이제스트 칸, 줄 차례, 끝 줄바꿈은 그대로다.
- 경로의 일관성
  - `include_str!`/`include_bytes!` 가운데 `packs`를 적은 것은 `hbs_catalog/src/fixtures/std_pack.rs`의 일곱이다. 모두 `packs/std/...`이고 `product_place()`(`repository().join("packs")`)와 맞는다.
  - `hbs_files/tests/std_pack_files`의 `the_files_sit_in_the_std_folder_of_the_product_place`가 `product_place()/std`의 디스크 바이트를 그 일곱 상수와 견준다.
  - `TEXT_SUPPLY_V1`의 `include_str!`은 `fixtures/s1/types/supply.type.toml`을 가리킨다. `hbs_files/tests/input_files`는 `types.txt`가 적은 경로를 디스크에서 읽으므로, `types.txt`의 경로 칸과 사본 파일이 함께 묶인다.
- 옮겨 둔 경로를 아직 적는 곳: `git grep 's2.packs'`(대소문자 무시, `legacy/` 밖)를 돌렸다. `crates/`, `tools/`, `ops/`에는 맞는 줄이 없다. 맞는 줄은 문서뿐이다: `fixtures/README.md`, `hbs_catalog.md`, `hbs_files.md`의 과거형 이력 글, 결정 52절이 단계 끝으로 넘긴 `demo-pack.md` 132·137·141줄, 보호 문서 `docs/design/12-migration.md` 125줄.
- 데모 팩 검색(`demo-pack.md` 5절의 낱말을 `crates/*/src`와 `packs`에): `packs/`에는 없다. `src/fixtures/` 밖에서 맞는 곳은 모두 `#[cfg(test)]` 모듈 안에 있다(`hbs_catalog/src/registry.rs`, `hbs_cli/src/load_text.rs`, `hbs_cli/src/loader_cases.rs`, `hbs_simhost/src/text.rs`, `hbs_run_store/src/units.rs`). 이 꾸러미가 바꾼 파일은 그 가운데 없다.
- `product_place()`를 부르는 크레이트 밖의 곳(`hbs_cli/tests/install`, `tests/support`, `hbs_workspace/tests/support`의 `mod.rs`와 `checks.rs`)을 읽었다. 모두 그 폴더의 이름이 `packs`라는 것, 그 아래의 `std/`, 그 아래의 파일 목록만 본다. 새 자리에서도 같은 답이다.
- 범위: 바뀐 경로 40개(`--no-renames`)가 모두 `scope.txt`의 `path` 줄에 맞는다.
- private 값: diff에서 사용자 경로, 사용자 이름, 주소, 포트를 찾았다. 없다.
- gate 기록: `target\s2cx-gate1.log`의 끝줄은 `[gate] PASS (core: ...)`다. `Paths: 40`이 커밋의 경로 수와 같다. 기록이 끝난 시각(21:45:37)이 커밋 시각(21:46:11)보다 앞선다. cargo와 gate는 돌리지 않았다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 목표 1: 옮긴다, 바이트가 같다 | 충족 | blob id 일곱이 같다. `std.txt`의 다이제스트 칸이 그대로다 |
| 목표 2: `product_place()`가 새 자리 | 충족 | `repository().join("packs")`. `tests/product_place`가 끝 이름 `packs`와 그 부모가 이 저장소(`crates/hbs_files/Cargo.toml`)라는 것을 본다. 옛 자리(`fixtures/s2/packs`)를 돌려주는 변이는 부모 검사에서 실패한다 |
| 목표 3: 1단계 바이트를 얼린다, `TEXT_SUPPLY_V1`을 다시 가리킨다, 1단계 타입 fixture는 그대로 | 충족 | 사본의 blob이 옛 파일과 같다. `supply.rs`에서 바뀐 것은 `include_str!` 한 줄과 주석이다. `registry.rs`에서는 주석만 바뀌었다. `tests/type_file`(1411바이트, 71줄, 다이제스트)이 사본을 본다 |
| 목표 4: 읽히지 않는 물러난 파일을 지운다 | 결정 52절로 정리됨 | 지운 것이 없다. 아직 읽힌다는 보고를 표본으로 확인했다(`hbs_script` corpus와 `tests/diag`, `hbs_wire/tests/support`, `hbs_record/src/fixtures/files.rs`, `hbs_run_store/src/units.rs`). 결정 52절이 얼린 기준으로 남기기로 정했다 |
| 목표 5: `fixtures/README.md` | 충족 | 1단계 표의 첫 행, 2단계 표의 std 행 둘, `product_place()` 칸, 덧붙임 1(예외가 끝남), 덧붙임 5(지운 것 없음과 읽는 곳). 덧붙임 5의 다음 손질은 결정 52절이 단계 끝 문서 손질로 넘겼다 |
| 목표 6: `std.txt`의 경로 칸과 시험 셋 | 충족 | 일곱 줄의 경로 칸만 바뀌었다. 시험 셋(`hbs_catalog/tests/std_files`, `hbs_files/tests/std_pack_files`, `tests/registry_digests`)은 경로 글만 바뀌었다 |
| 기준 2: 기대가 바뀌지 않았다, 다이제스트가 그대로다 | 충족 | 위 "시험 기대". `types.txt` 시험 둘과 `product_place` 시험은 목록 밖이지만 결정 52절이 받아들였다 |
| 기준 3: 핵심 gate PASS, 전체 gate | 핵심은 기록으로 확인. 전체는 확인하지 못함 | 전체 gate는 주도 세션의 몫이다(G 크레이트는 core 선택에 들지 않는다) |

## 결함

F1 [경미] 커밋 `9b89951`의 메시지. AGENTS.md 2절의 정직성(커밋하는 글).
   실패 방식: 메시지가 "물러난 1단계 기준 지움"이라고 적는다. 그러나 그 커밋의 `--name-status`에는 지운 1단계 파일이 없다. 지운 것(`D`)은 옮긴 `fixtures/s2/packs/std/types/supply.type.toml` 하나뿐이다. `fixtures/s1/script/diag/*`, 1단계 대화록과 기록, 그 다이제스트는 모두 남아 있다. `git log`를 읽는 사람은 물러난 기준이 지워졌다고 믿게 된다. 기대: 메시지가 보고서와 결정 52절("deleted nothing")에 맞는다.

F2 [경미] 보고서의 "범위 밖이라 고치지 않은 글"과 "남은 것". 결정 52절의 목록이 그것을 옮겼다. brief의 "목록을 worktree에서 다시 찾아 적는다".
   실패 방식: 커밋 `9b89951`에서 std 팩을 지금도 "staged"(옮겨 둔)라고 적거나, 옛 바이트의 `packs/std/types/supply.type.toml`을 전제로 하는 글이 아래에도 있다. 보고서도 결정 52절도 이 자리들을 이름으로 적지 않았다.
   - `crates/hbs_cli/src/intake.rs` 509줄("the place the std pack is staged at")
   - `crates/hbs_cli/tests/check/mod.rs` 8줄
   - `crates/hbs_plan/src/fixtures/completion.rs` 4줄, `src/fixtures/stage2.rs` 4줄, `tests/completion_table/mod.rs` 4줄("the staged std pack")
   - `docs/interfaces/hbs_record.md` 603줄: 만든 방법의 명령이 `packs/std/types/supply.type.toml`을 해시한다. 지금 돌리면 그 파일은 2단계 바이트(a77b8fb4…)라서 `runs.txt`가 인용하는 cb7c4bad…가 나오지 않는다.
   - 결정 52절이 크레이트 이름으로만 묶은 시험 주석 가운데 둘: `crates/hbs_simhost/tests/support/mod.rs` 220줄, `crates/hbs_workspace/tests/registry/rebuild.rs` 88줄

   그 목록대로 하는 단계 끝 문서 손질은 이 글을 남긴다. 기대: 전환 뒤에 틀리게 된 글이 꾸러미가 넘긴 목록에 모두 있다.

F3 [경미] `crates/hbs_files/src/fixtures/mod.rs` 26~29줄, `product_place()`의 문서 주석. 2절의 1(적은 대로).
   실패 방식: 주석이 "the cutover changed this function and no test of another crate"라고 적는다. 그러나 같은 커밋에서 다른 크레이트인 `hbs_catalog`의 시험 둘이 바뀌었다: `tests/std_files`(경로 일곱)와 `tests/type_file`(151줄 경로). 이 바꿈은 결정 24절의 3과 52절이 허락한 경로 글이다. 그래도 주석을 글자대로 읽으면 사실과 다르다. 기대: 주석이 이 커밋이 실제로 바꾼 것과 맞는다(예외를 밝히거나 범위를 좁힌다).

## 계약의 문제

- `fixtures/README.md` 1단계 표의 첫 행(얼린 사본)은 "읽는 크레이트"에 `hbs_sim`을 적는다. 커밋 `9b89951`에서 `hbs_sim`은 그 파일도 `TEXT_SUPPLY_V1`도 읽지 않는다. 쓰는 것은 손으로 만든 값 `supply_v1()`뿐이다. 반대로 `hbs_record`는 `digest_supply_v1()`을 쓰는데 행에 없다. base에서도 같았고 이 꾸러미가 만든 문제는 아니다. 칸의 뜻(파일을 읽는 크레이트인가, 그 fixture를 쓰는 크레이트인가)을 단계 끝 손질에서 정하면 된다.

## 확인하지 못한 것

- cargo, 핵심 gate, 전체 gate는 돌리지 않았다(지시). 핵심 gate는 기록 파일의 끝만 확인했다. G 크레이트(`hbs_workspace`, `hbstudio` 등)가 새 `product_place()`로 통과하는지는 주도 세션의 전체 gate가 본다. 읽은 바로는 G 시험은 `product_place()`로만 그 자리에 닿는다.
- W-5가 물러났다고 한 파일을 읽는 곳 전체는 다시 세지 않았다. 표본만 확인했다. 결정 52절이 이미 정했다.
- 범위 밖 문서(`hbs_cli.md`, `hbs_workspace.md`, `demo-pack.md`)의 낡은 글은 결정 52절이 넘긴 것이라 낱낱이 대조하지 않았다.

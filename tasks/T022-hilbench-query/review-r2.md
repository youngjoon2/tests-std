# T022 r2 리뷰
- task: T022-hilbench-query | round: 2 | reviewed_commit: d076f04a2f379a332d8e757bdffef15cf39aea1e
- main_at_review: 52910a1c889b02a5fb1bb5ac34527df0fbf68daf | merge_tree: 5c5413d2a7ea7e6107f791197ecc3985d2bd5503 | conflict: 없음
- gate_on_merge: PASS(`missing process identifier` 없음) | verdict: PASS (결함 없음)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 수정 전달 `fix-r2.md`. 수용 기준 3은 `decision-1.md`의 경계)
- 변이 시험은 main 64c1aa292c34f45aa6549aebec9537121ab0a7fb 위의 시험 병합(tree `fc697acd3dcd1690305a151e8273b1a8e4b1b3c3`)에서 했다. 그 뒤 main에 들어온 것은 hbs_plan(T017)과 문서뿐이라 hbs_hilbench의 결과는 같다.

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `52910a1c889b02a5fb1bb5ac34527df0fbf68daf`.
   - 회차 확인: `git log` → d076f04의 부모는 r1 커밋 7d35924다(rebase 없음). r2 커밋은 6개 파일을 바꾼다.
     - `crates/hbs_hilbench/Cargo.toml`: serde 한 줄
     - `Cargo.lock`: hbs_hilbench 항목에 serde 한 줄
     - `src/error.rs`, `src/wire.rs`
     - `tests/duplicates.rs`(새 파일)
     - `docs/interfaces/hbs_hilbench.md`
   - 2~4단계: `switch --detach 52910a1` → `merge --no-ff --no-edit d076f04` 충돌 없음. 시험 병합 커밋은 `5e0309d8a06e5010be572cac017c5ea2876592d1`, `HEAD^{tree}`는 `5c5413d2a7ea7e6107f791197ecc3985d2bd5503`다. 기준 뒤에 main에 들어온 T017(hbs_plan)과 문서 커밋은 이 작업의 경로와 겹치지 않는다.
   - Cargo.lock: 병합 결과에서 `hbs_hilbench` 항목(hbs_catalog, hbs_rpc, serde, serde_json) 바로 뒤에 T023의 `hbs_hilbench_double` 항목(serde_json)이 있다. 둘 다 각 작업의 것과 같다.
   - 5단계: 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤 main의 `tools\gate.ps1 -Tree $wt -Brief …\T022-hilbench-query\brief.md -ChangeBase 52910a1…`를 돌렸다. 시작 전 여유 commit은 12.7 GiB였다.
     - 결과: PASS, exit 0. 통과한 시험은 288개이고, hbs_hilbench는 duplicates 7, properties 2, queries 13이다.
     - T020으로 고친 `query owned tree: missing process identifier`는 나오지 않았다.
   - 6단계: `git diff --stat 52910a1...d076f04` → 20개 파일(r1의 19개와 r2의 duplicates.rs). gate도 "20 changed paths authorized"다.
2. **수정 전달의 결정 1에서 미리 정한 기대값** (구현을 읽기 전)
   - 겹친 키를 형태 오류로 보는 객체: 다섯 조회의 최상위, `features`, `commands` 원소와 `lifecycle`, envelope의 `error`, search·get의 `data`, `results` 원소, `hbstudio_surrogate`. 모르는 키의 겹침도 오류다. escape를 푼 값으로 견준다.
   - 원문으로 넘기는 값의 안쪽은 오류가 아니고 원문이 그대로 남는다: `schema`, `tool`, 기능 값, status의 `data`, `next_part`, `next_offset`, 모르는 키의 값.
   - 오류에는 발췌, 종료 값, 겹친 키가 붙는다. catalog 원소면 그 위치가 붙는다. 형태 오류가 종료 코드보다 먼저다.
3. **코드 읽기** (`7d35924..d076f04`)
   - `wire.rs:object`
     - `serde_json::Deserializer::from_str(raw.get())`에 `deserialize_map`과 `ObjectVisitor`를 쓴다. visitor는 `next_key::<String>()`(escape를 푼 키)를 `BTreeMap`의 entry로 넣는다. 이미 있으면 그 키를 기록하고 오류를 낸다.
     - 오류에서 기록된 키가 있으면 `ShapeProblem::DuplicateKey { key }`, 없으면 지금처럼 `ExpectedObject`다. serde 오류 문자열을 견주지 않는다.
     - 값은 지금처럼 빌린 `&RawValue`다. 원문 값의 안쪽은 읽지 않는다.
   - 결정 1이 든 객체는 모두 이 `object`를 지난다: 최상위 `$`, `features`, 명령 원소와 `lifecycle`, `error`, search·get의 `data`, `results` 원소, 대역 표시.
   - status의 `data`, `schema`, `tool`, 기능 값, 두 continuation은 `owned(raw)`로만 넘어간다.
   - 명령 원소 안의 오류는 r1과 같이 `command`가 발췌를 그 원소로 바꾸고, 경로에 index가 남는다.
   - 해석 순서는 그대로다(형태 → 종료 코드).
   - `error.rs`: `ShapeProblem::DuplicateKey { key: String }` 하나를 더했다. 보고서 "접점" 절에 전과 후가 있다.
   - 의존: 일반 의존에 `serde = "=1.0.229"`를 더했다. 수정 전달이 승인한 것이고, derive feature는 없다. lock에는 새 외부 패키지와 버전 변경이 없다.
   - 설명 문서 3·4·6·7절: 대상 객체와 원문 값의 경계, `DuplicateKey`, 연동 미검증(HC-196). "필드 접근은 serde_json의 map 읽기 결과를 따른다"와 "의미를 확정하지 않는다"의 두 문장은 지워졌다.
   - `tests/duplicates.rs`: 입력과 기대값(경로, 키, 발췌)을 손으로 적었다.
     - 리뷰의 여덟 입력 그대로
     - 다섯 조회와 각 대상 객체의 겹침
     - 모르는 키, `ok`/`\u006fk`, 한글과 BMP 밖 문자의 escape, 빈 키
     - 원문 값 안쪽의 겹침 보존(원문 바이트 비교)
     - stdout 접두사 밖 원소의 index와 발췌
     - 종료 값 0, 1, 0xffffffff, 없음의 네 경우
     - 겹친 입력의 접두사와 한 바이트 손상(panic 없음, 결정적)
4. **변이 시험** (한 번에 하나씩. 매번 `crates/hbs_hilbench/src`를 되돌리고 `cargo test -j 4 -p hbs_hilbench --test queries --test properties --test duplicates`. 스크립트는 scratchpad의 `t022r2_mutate.py`, `t022r2_mutate.ps1`)

   | 변이 | 내용 | 결과 |
   |---|---|---|
   | dup_first_wins | 겹친 키를 건너뜀(앞 값이 남음) | 잡힘(4) |
   | dup_as_expected_object | 겹침을 `ExpectedObject`로 보고 | 잡힘(4) |
   | dup_only_root | 최상위 `$`만 겹침을 검사 | 잡힘(4) |
   | opaque_status_checked | status `data`(원문 값)의 안쪽까지 겹침 검사 | 잡힘(1) |
   | dup_key_lost | 오류의 key가 빈 문자열 | 잡힘(4) |

   - 5개가 모두 잡혔다. 끝난 뒤 `git status --porcelain`은 비어 있다.
   - r1의 변이 18개는 바뀌지 않은 코드에 대한 것이라 다시 돌리지 않았다.

## 수용 기준 대조

r2에서 바뀐 것과 관련된 기준만 적는다. 나머지는 review-r1.md의 대조 그대로이고, 이번 gate에서 그 시험이 모두 다시 통과했다.

| 기준 | 판정 | 근거 |
|---|---|---|
| 3 | 확인됨(decision-1의 경계) | 겹침 오류에도 발췌, stderr, 원래 종료 값이 붙는다(`assert_duplicate`) |
| 6 | 확인됨 | HC-196 ⑦을 포함한다 |
| 7 | 확인됨 | 기능 이름이 겹치면 응답 전체가 오류다(하나를 버리지 않는다). 원문 값은 안쪽의 겹침까지 바이트 그대로다 |
| 12 | 확인됨 | 원소 안의 겹침도 catalog 전체 오류이고, index와 원소 발췌가 붙는다 |
| 17 | 확인됨 | 대역 표시의 겹침과 표시 객체 안의 겹침 모두 오류다 |
| 18·19 | 확인됨 | 기존 속성 시험 두 개와 새 접두사·손상 시험 |
| 20 | 확인됨 | 설명 문서의 갱신 |
| 21 | 확인됨 | 일반 의존 넷(hbs_rpc, hbs_catalog, serde, serde_json). serde는 수정 전달이 승인했다. gate의 Architecture PASS |

## 결함

없음.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| F1 [주요] 한 객체의 겹친 키에서 앞 값을 버리고 정상 결과로 냄 | 해결 | 리뷰의 여덟 입력이 모두 `Shape { DuplicateKey }`이고, 종료 코드와 상관없다. 결정 1의 대상 객체와 원문 값의 경계가 코드, 시험, 설명 문서에서 같다. 변이 다섯이 잡힌다 |

## 지시서의 문제

없음.
- 보고서 머리의 Instruction-Rev는 8이다. 수정 전달은 "지금 `AGENTS.md`의 번호"를 적으라고 했다. main은 Rev 9이지만 개발자의 브랜치(기준 c4bbb62)의 `AGENTS.md`는 Rev 8이다. 문장이 어느 쪽인지 정하지 않았다. Rev 9의 변경(대역 규칙)은 이 작업에 영향이 없어 결함으로 세지 않았다.

## 확인하지 못한 것과 이유

- 실제 hilbench가 겹친 키를 내는지와, 그 밖의 실제 응답 형태: 이 PC에 설치본이 없다. 모두 연동 미검증이다(HC-196).
- 대역(T023)의 응답을 이 해석기로 읽는 것: T024의 범위다. 대역에는 아직 겹친 키 시나리오가 없다(T023 리뷰에서 T024로 넘겼다).
- 짝 없는 surrogate escape가 든 **키**(`{"\ud800":1}`)는 키를 문자열로 풀 수 없어 `ExpectedObject`로 보고된다. r1과 같은 동작이고 원문 발췌가 붙으므로 따지지 않았다.

## gate 출력

시험 병합 트리. main 사본(`D:\hbstudio\tools\gate.ps1`)으로 돌렸다. 전체 로그는 `D:\hbstudio-wt\review-2\target\t022r2-gate.log`다.

```text
[gate] START inputs
> git merge-base --is-ancestor c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9 HEAD
> git merge-base --is-ancestor 52910a1c889b02a5fb1bb5ac34527df0fbf68daf HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T022-hilbench-query\brief.md; change-base=52910a1c889b02a5fb1bb5ac34527df0fbf68daf
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
[gate] START clippy
[gate] START tests
...
     Running tests\duplicates.rs (target\debug\deps\duplicates-4a42e685aee39a42.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests\properties.rs (target\debug\deps\properties-a83858bd7611e532.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
     Running tests\queries.rs (target\debug\deps\queries-522fde7ff5e51b41.exe)
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
...
(전체 288개 통과, 실패 0)
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-5686c8080c9c4349be59565262c868a1.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 20 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

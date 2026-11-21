# S2-GD 보고
- rev: 14 | package: S2-GD | status: done
- branch: pkg/S2-GD | commit: 257eb1833d6a3f14167ed6a98106096ab4be8ec7 | gate: PASS

## 변경 요약

### 본문

- 커밋: `257eb1833d6a3f14167ed6a98106096ab4be8ec7`. base `1b1b651476855814a31bc20d4e252f6344329e30` 위의 커밋 하나다. 바뀐 파일은 열이고 모두 `scope.txt`의 `path` 안이다. worktree `D:\hbstudio-wt\g2`의 작업 트리는 깨끗하다.

- 한 일(목표마다).
  1. **목표 1, 단계 표지 낱말.**
     - 고친 곳: `crates/hbstudio/tests/start/mod.rs` 21~22행. 주석이 식별자 `StartError::NotInThisStage`를 적고 있었다.
     - 새 주석: "행 c1의 단계 표지(`StartError`의 단계 갈래, `hbstudio.md` 49.17)는 없다. 꾸러미 S2-G7이 지웠고, 이 모듈의 사례는 모두 조립을 실제로 시작한다(결정 9절)."
     - 이제 이 범위의 `.rs`에는 그 낱말이 없다. gate의 `scans`는 트리 전체에서 4번 세는데, 모두 범위 밖의 N 차선 파일이다(요청 2).
  2. **목표 2, `allow(dead_code)`.**
     - `crates/hbs_view_explorer/tests/support/mod.rs`의 `ExplorerHarness::keys`에 붙어 있던 `#[allow(dead_code, reason = "for package S2-G5's typing cases; ...")]`를 지웠다.
     - S2-G5의 `tests/explorer/filter.rs`가 `keys`를 여덟 번 부르므로 쓰지 않는 함수가 아니다.
     - 경고 없이 빌드되고 clippy(`-D warnings`, 모든 대상)를 지났다.
  3. **목표 3, 사슬과 절차 파일 오류의 글.**
     - 코드: `crates/hbs_view_source/src/strip.rs`의 `layer_reason_text`가 `DutProfileNotLoaded(_)`를 하나의 글로 보이던 것을 원인대로 나눴다.
       - `Chain(_)`과 `Findings(_)`: 그대로 `DUT 프로필을 읽지 못함`.
       - `Procedures(_)`(갈래 `Input`, `NotText` 모두): `DUT 절차 파일을 읽지 못함`.
       - 이 판이 모르는 `ProfileProblem` 갈래: 끝의 `other => unknown_text(other)`로 가서 `이 버전이 모르는 값 {LayerReason의 Debug}`.
     - 띠의 `unavailable_text`와 완성 거절 `CompletionUnavailable(Refused(Unavailable(r)))`이 같은 함수를 쓰므로 둘 다 바뀐다.
     - 문서 `docs/interfaces/hbs_view_source.md`:
       - 9.9 표의 한 행을 `Chain`, `Findings`, `Procedures` 세 행으로 나누었다. 새 글은 [출발점]이다.
       - 같은 표에 모르는 `ProfileProblem`의 행을 더했다.
       - 새 절 9.15(이 꾸러미의 기록)를 더했다.
       - 머리의 상태 줄에 한 문장을 더했다.
       - 9.13의 묻는 것 3에 "S2-GD가 지웠다"를 더했다.
     - 시험:
       - `tests/surface/part2.rs`의 새 시험 `a_profile_that_cannot_be_used_reads_by_its_cause`. 원인 다섯(사슬, 층의 오류, 절차 파일의 읽기 실패, 경로 규칙의 거절, UTF-8이 아닌 바이트)을 보고, 띠의 글과 완성 거절의 글을 본다.
       - `tests/fixture/part2.rs`의 근거 시험 `every_text_of_part_2_is_stated_in_the_contract_table`에 9.9의 새 세 행을 더했다. 코드의 글과 문서의 표가 같은지 본다.
  4. **목표 4, `ProcedureProblem`의 trait 시험.**
     - 파일: `crates/hbs_workspace/tests/surface/contract27b/mod.rs`.
     - `every_value_type_is_a_comparable_value`에 `value::<ProcedureProblem>()`(`Clone + Debug + PartialEq + Eq`)를 더했다.
     - 새 시험 `a_procedure_problem_is_its_own_comparable_value`가 두 갈래를 지어서 본다.
       - 넘겨준 `InputError`와 `Excerpt`(`hbs_workspace::excerpt`가 지은 것)를 싣는다.
       - 같은 실패의 `ProfileProblem::Chain`과 같지 않다.
       - `NotText`의 필드(`path`, `valid_up_to`, `excerpt`) 하나만 달라도 같지 않다.
       - `Debug`가 갈래와 값을 적는다.
  5. **목표 5, 낡은 글.**
     - `crates/hbs_workspace/tests/registry/rebuild.rs` 88행:
       - 전: "no test names the staged path"
       - 후: "no test writes a path inside the product place (`support::product_place`)"
     - `docs/interfaces/hbs_workspace.md` 1471행(27.38의 12). 앞날의 일로 적은 글을 지난 일로 고쳤다.
       - 전: "옮겨 둔 std 팩을 S2-CX가 옮겨도 G 크레이트를 고치지 않는다"
       - 후: "그래서 전환 꾸러미 S2-CX가 옮겨 둔 std 팩을 `packs/std/`로 옮길 때 G 크레이트를 고치지 않았다"
     - `hbs_workspace.md` 27.18의 6. "조립, 탐색, 원문 뷰가 이 갈래의 글을 더할 때까지 FB-2의 꼴"을 지금의 사실로 고쳤다.
       - 원인 낱말 `줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트`(결정 21절의 5, `ux.md` 1과 4.7)를 보이는 곳은 조립의 `open_error_text`, `open_failed_text`, `reload_failed_text`(`hbstudio.md` 49.14, S2-G7)와 탐색의 `open_error_note`(`hbs_view_explorer.md` 49.4.2, S2-G5)다.
       - 원문 뷰는 열기와 다시 읽기의 실패를 보이지 않는다. `view.rs`가 `ReloadFailed`를 무시하고, 조립이 그것을 알림으로 보인다.
     - 같은 종류의 낡은 글 둘을 더 고쳤다("계획과 달라진 곳" 1):
       - `crates/hbs_workspace/tests/support/mod.rs` 288~290행, `product_place`의 문서 주석("the staged std pack until package S2-CX ... staged path").
       - `hbs_workspace.md` 27.36 표의 `support` 행("옮겨 둔 자리의 경로").
     - `hbs_workspace.md` 끝에 이 꾸러미의 기록 27.41을 더했다.

- 계획과 달라진 곳과 이유.
  1. **목표 5의 범위를 조금 넓혔다.**
     - 지시는 `rebuild.rs` 88과 `hbs_workspace.md` 1471만 적었다. 그런데 같은 크레이트의 `tests/support/mod.rs` 288~290행 주석과 27.36의 `support` 행도 std 팩을 아직 "옮겨 둔"(staged) 것으로 적고 있었다.
     - S2-C 결정 52절이 단계 끝으로 넘긴 목록은 "test comments of ... `hbs_workspace`"로 크레이트 이름으로 묶여 있고, S2-D3의 목록에는 `hbs_workspace`가 없다. 그래서 같은 종류의 글로 보고 고쳤다.
     - 동작은 바뀌지 않는다.
  2. **모르는 `ProfileProblem` 갈래의 글을 바꿨다.**
     - 전에는 `DUT 프로필을 읽지 못함`이었다. 그 글은 이제 "사슬이나 층의 오류"라는 뜻이다. 모르는 갈래를 그 글로 보이면 FB-2가 금하는 "가장 가까운 값으로 바꾸기"가 된다.
     - 그래서 모르는 `LayerReason`과 같은 꼴(`이 버전이 모르는 값 {Debug}`)로 했다. `hbs_workspace.md` 27.29("쓰는 쪽은 모르는 갈래를 FB-2의 꼴로 보인다")를 따른 것이고 새 규칙이 아니다.
     - 시험은 없다. 다른 크레이트의 `#[non_exhaustive]` 열거의 모르는 갈래는 시험이 지을 수 없다.
  3. **기록 절 둘을 더했다.** `hbs_view_source.md` 9.15와 `hbs_workspace.md` 27.41이다. 앞 꾸러미들이 고친 것을 그 문서에 적던 방식을 따랐다.

- 주도 세션에 넘길 요청.
  1. **새 [출발점] 글.** `DUT 절차 파일을 읽지 못함`을 소유자 화면 확인표 1차에 올리고, 문서 정리 때 `ux.md`에 적을지 정해 주십시오. `ux.md`는 이 범위 밖이다. 9.13의 묻는 것 1의 다른 [출발점] 글과 같은 처리다.
  2. **범위 밖에 남은 단계 표지 낱말.**
     - gate의 `scans`가 `.rs`에서 `NotInThisStage`를 4번 센다. 모두 N 차선의 파일이다:
       - `crates/hbs_plan/tests/skeleton/mod.rs` 469행(`const MARKER`)
       - `crates/hbs_record/src/fixtures/results_b.rs` 5행(주석)
       - `crates/hbs_script/tests/s2_surface/mod.rs` 175행(주석)과 178행(`const MARKER`)
     - 이대로면 `-Mode full -StageEnd`가 실패한다. S2-D3의 몫인지 확인해 주십시오.
     - 두 `MARKER`는 낱말이 없음을 확인하는 시험의 상수 자체다. 낱말을 지우려면 그 시험의 꼴부터 정해야 한다.
  3. **`Findings`의 글.** `ProfileProblem::Findings`(사슬은 읽었지만 층이나 그 풀이에 오류가 있음)도 `DUT 프로필을 읽지 못함`이다. 지시가 사슬과 절차 파일만 나누라고 해서 바꾸지 않았다. 다른 글로 할지는 소유자 화면 확인 때 함께 보면 된다.
  4. **`hbs_view_source.md` 9.13의 10.** 행 c2의 기록이 "옮겨 둔 std 팩의 경로를 글로 쓰지 않는 규칙(`fixtures/README.md` 덧붙임 1)"이라고 그때의 규칙 이름을 적었다. 앞날을 말하지 않는 기록이라 그대로 두었다. S2-D3에서 덧붙임 1의 글이 바뀌면 함께 볼 수 있다.

## 수용 기준별 근거

1. **목표 1~5마다 한 일이 보고서에 있고, 목표 3과 4에 시험이 있다.** 한 일은 "본문"의 1~5다. 시험과 그것이 잡는 변이는 아래와 같다.
   - **목표 3:** `hbs_view_source`의 `surface::part2::a_profile_that_cannot_be_used_reads_by_its_cause`와 `fixture::part2::every_text_of_part_2_is_stated_in_the_contract_table`.
     - 변이 M1: `Procedures`의 글을 `DUT 프로필을 읽지 못함`으로 되돌렸다(이 꾸러미 전의 동작). 두 시험이 모두 실패했다(`left: "DUT 프로필을 읽지 못함" right: "DUT 절차 파일을 읽지 못함"`).
     - 문서의 표와 코드의 글이 어긋나면 근거 시험이 실패한다.
   - **목표 4:** `hbs_workspace`의 `surface::contract27b::every_value_type_is_a_comparable_value`와 `surface::contract27b::a_procedure_problem_is_its_own_comparable_value`.
     - 앞의 시험은 derive를 하나 빼면 빌드가 깨진다.
     - 변이 M3: `ProcedureProblem`의 비교를 손으로 쓰면서 `excerpt`를 뺐다. `assertion left != right failed: excerpt`로 실패했다.
   - 변이는 `D:\hbstudio-wt\g2\target\s2gd-mut\`에 원본을 두고 했고, 끝나고 원본으로 되돌렸다. gate의 `paths`는 바뀐 경로 10개만 보았고, `src/analysis.rs`는 바뀌지 않았다.
2. **핵심 gate가 통과한다.** 아래 gate 출력의 마지막 줄이 `[gate] PASS (core: ...)`다.

## 설계 결정과 이유

- **글의 낱말.**
  - 상태 라벨은 `쓸 수 없음(이유)` 하나이고(`ux.md` 3), 이유는 메시지다.
  - 새 글 `DUT 절차 파일을 읽지 못함`에는 고정 어휘의 낱말이 없고, 옆의 `DUT 프로필을 읽지 못함`과 꼴이 같다. `DUT 절차 파일`은 설계 2장과 6장의 이름이다.
  - 띠에서는 `DUT 프로필과 벤치: 쓸 수 없음(DUT 절차 파일을 읽지 못함)`으로 보인다.
- **`Procedures`의 두 갈래는 한 글이다.** 지시는 사슬과 절차 파일을 다른 글로 보이라고 했다. 읽기 실패와 UTF-8이 아닌 바이트까지 나누면 새 글이 더 든다. 자세한 이유의 값은 분석에 남아 있다.
- **`ProfileNotLoaded { name, .. }`은 그대로다.** 그 글은 원인을 말하지 않는다. 목록의 프로필은 절차 파일을 읽지 않으므로 `problem`이 `Procedures`가 되지 않는다(`hbs_workspace.md` 27.40의 읽기 4).
- **시험의 자리.**
  - `layer_reason_text`는 행 c2의 실제 함수라서, 그 글의 시험이 있는 `tests/surface/part2.rs`에 두었다.
  - 문서 표의 근거는 이미 있는 근거 시험에 행을 더했다.
  - 원문 뷰의 띠를 그리는 시나리오 시험은 더하지 않았다. 띠는 이미 `unavailable_text`로 이유를 그리고(`part2/strip.rs`의 변형마다의 시험), 이 꾸러미가 바꾼 것은 그 함수의 글뿐이다.
- **예시 값.** 경로는 지어낸 뿌리 `C:\hbs-fixture\...`이고, 시스템 글은 fixture에 이미 있는 것이다.

## gate 출력

```
[gate] START tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 111 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.94s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 294 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.08s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 103 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.80s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

앞 단계의 요약 줄(같은 실행):

```
[gate] Paths: 10 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Scans: 1504 files outside legacy/ (1502 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 4 time(s)
[gate] Selection: owners of changed files [hbs_view_explorer, hbs_view_source, hbs_workspace, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_view_source.md)]; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
```

gate는 커밋 전 작업 트리의 변경에 돌았고, 통과한 그대로 커밋했다. 전체 기록은 `D:\hbstudio-wt\g2\target\s2gd-gate.log`에 있다.

## 계약과 다른 점, 남은 것

- **계약 변경:** `hbs_view_source.md` 9.9의 글 하나를 셋으로 나누었다. 지시의 목표 3이 허용한 [출발점]이다. 표면, 매니페스트, fixture는 그대로다.
- **남은 것:** 위 요청 1~4. 모르는 `ProfileProblem` 갈래의 글은 시험할 수 없다("설계 결정과 이유" 참고).

## 의존성과 lock 변경

없음.

## 리드에게 요청

"본문"의 "주도 세션에 넘길 요청" 1~4.

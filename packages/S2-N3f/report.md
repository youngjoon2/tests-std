# S2-N3f 보고
- rev: 14 | package: S2-N3f | status: done
- branch: pkg/S2-N3f | commit: 491f75954a566469071db82ed2d00969d490d656 | gate: PASS

## 변경 요약

### 본문

- 커밋: `491f75954a566469071db82ed2d00969d490d656` (base `d1965d5`에서 하나). 바꾼 파일은 셋이다: `docs/interfaces/hbs_text.md`, `crates/hbs_text/tests/edit/mod.rs`, `crates/hbs_text/src/buffer.rs`(주석만).
- 목표 1 (계약 문서)
  - 4.3절 8번을 "id의 예외는 둘이다"로 다시 썼다. 첫째 예외는 원래 글 그대로이고 예도 그대로다. "같은 호출의 다른 패치가 바이트를 바꾸면"은 "호출의 결과가 바이트를 바꾸면"으로 고쳤다. 다른 패치들이 바이트를 바꿔도 합친 결과가 그대로면 둘째 예외가 이기기 때문이다.
  - 둘째 예외를 더했다. 호출 전체의 결과 바이트가 호출 앞과 같으면 4.2절 5번이 이긴다. 스냅샷이 줄 id까지 그대로이고, 판이 오르지 않고, 이력이 남지 않고, `changed`는 `false`다. 예는 줄인 입력과 같은 꼴을 문서용 글자로 적었다: `a\nb\nc\n`에 [`0..1` → `a\nb`, `1..3` → 빈 글]. 한 호출이면 A, B, C 그대로이고, 뒤에서부터 따로 부르면 A, 새 id, C다.
  - 4.2절 5번에도 같은 뜻을 적었다. 괄호의 보기에 "패치마다 바이트를 바꾸지만 합친 결과는 그대로인 호출"을 더했고, "스냅샷은 줄 id까지 그대로"와 "같은지는 호출 전체의 결과로 본다"를 더했다.
  - 1절 근거 표에 결정 54절의 3을 한 행으로 더했다. 9절에서는 속성 시험 문장을 두 갈래에 맞췄고, 고침 꾸러미의 문단(시험 셋과 목표 4의 판단)을 더했다.
- 목표 2 (속성 시험 `edit::several_patches_are_single_patches_from_the_back`)
  - 바이트는 언제나 따로 부른 결과와 견준다.
  - 결과가 바이트를 바꾸지 않으면 세 가지를 본다: `outcome == Ok(EditOutcome { changed: false, revision: 호출 앞 })`, 스냅샷이 id까지 호출 앞의 문서와 같은 것, `can_undo()`가 `false`인 것.
  - 결과가 바이트를 바꾸면 전처럼 따로 부른 결과와 id까지 견준다. 이제 `changed == true`도 보고 undo도 본다. 첫째 예외의 `prop_assume`(줄바꿈 위에 같은 글을 다시 쓰는 패치)는 이 갈래에만 둔다.
- 목표 2의 보강: 새 속성 시험 `edit::a_call_whose_patches_put_the_same_bytes_back_changes_nothing`
  - 위 갈래는 무작위 생성에서 드물게만 걸린다. 그래서 바이트를 그대로 두도록 지은 호출을 따로 만든다. 범위들은 글의 한 토막을 맞닿은 조각 2~7개로 자르고, 글들은 같은 토막을 다른 자리에서 자른 것이다.
  - 같은 위치의 빈 범위들은 한 패치로 합친다. 4.2절 8번에 따라 준 순서대로 놓이므로, 합쳐야 섞은 순서에서도 바이트가 그대로다. 호출의 순서는 섞는다.
  - 걸음이 양쪽에 있는 버퍼에서 `apply`나 `apply_merged`(4.7절 3번)를 부른다. 답이 `changed: false`이고 판이 같은지, 버퍼 전체(스냅샷과 id, 되돌리기와 다시 하기 쪽)가 호출 앞과 같은지 본다.
- 목표 3 (버퍼)
  - 버퍼는 이미 결정대로 움직인다. `edit_document`가 호출 전체의 결과 글을 호출 앞의 글과 견주고(`text == before`), 같으면 `None`을 돌려준다. 그러면 `edited_lines`도 commit도 부르지 않는다. 그래서 동작 코드는 고치지 않았다.
  - `edit_document`와 `edited_lines`의 주석에 이 순서가 4.2절 5번과 4.3절 8번의 둘째 예외라는 것을 적었다.
  - 줄인 입력은 예시 시험 `edit::a_call_whose_patches_together_keep_the_bytes_keeps_every_id`에 두었다. 행은 둘이다: 문서의 예, 그리고 줄인 입력 `"\u{feff}\n\u{c804}\u{c6d0}\r"`에 [`0..3` → `"\u{feff}\n\u{c804}\u{c6d0}"`, `3..10` → 빈 글].
  - 각 행을 걸음이 양쪽에 있는 버퍼에 `apply`와 `apply_merged`로 부르고, 아무것도 바뀌지 않는지 본다. 같은 패치를 뒤에서부터 따로 부르면 id가 각각 A, 새 id, C와 A, 새 id가 되는 것도 본다.
- 목표 4 (같은 꼴의 다른 속성 시험): 같은 틈이 없어서 고치지 않았다.
  - `tests/history/`의 `follow`와 `one_undo_takes_back_every_change_merged_into_a_step`은 `apply`와 `apply_merged`를 패치 하나로만 부른다. 패치 하나의 호출이 바이트를 바꾸지 않는 것은 그 글이 바꾸는 바이트와 같을 때뿐이다. 그때 `follow`는 스냅샷(id 포함), 판, 양쪽 걸음을 모형과 견준다. 따로 부른 결과와 견주는 곳은 없다.
  - `tests/line_move/`의 `a_move_gives_the_bytes_lines_and_ids_of_the_rules`는 4.8절 5번의 패치를 `apply`한 결과와 바이트만 견주고 id는 견주지 않는다. 바이트가 그대로인 옮기기는 4.8절 9번대로 바꾼 것(`changed == true`)이고, 시험도 그렇게 본다.
  - 다만 여러 패치의 `apply_merged`가 바이트를 그대로 두는 경우를 본 시험은 없었다. 그래서 새 속성 시험과 예시 시험에서 `apply_merged`도 부른다.
- 계획과 달라진 곳과 이유
  - 4.2절 5번의 글도 조금 고쳤다. 목표 1은 4.3절 8번만 적었다. 그러나 결정은 "4.2절 5번이 이긴다"인데, 4.2절 5번에는 "id가 그대로"와 "호출 전체로 본다"가 적혀 있지 않았다. 두 번호가 같은 것을 말하도록 맞췄다.
  - 새 속성 시험을 하나 더했다. 고친 속성 시험의 둘째 갈래는 드물게만 걸려서, 그것만으로는 256 경우에서 변이 M2를 놓쳤다(아래).
- 주도 세션에 넘길 요청: 없음.

## 수용 기준별 근거

1. 결정을 어기는 변이를 시험이 잡는다. 변이는 `crates/hbs_text/src/buffer.rs`에 잠시 넣었고, 백업에서 되돌려 커밋에 없다. 기록은 `D:\hbstudio-wt\n1\target\s2n3f\m1.out`, `m2.out`, `m1_base.out`이다.
   - M1: 호출 전체가 아니라 패치마다 견준다. `edit_document`의 `if text == before`에 "모든 패치의 글이 바꾸는 바이트와 같다"는 조건을 더했다. 그러면 바이트를 그대로 두지만 패치마다 바이트를 바꾸는 호출이 규칙의 id를 받고, 걸음을 만들고, 판을 올린다. 따로 부른 결과와 같은 동작이다.
     - `edit::a_call_whose_patches_together_keep_the_bytes_keeps_every_id` 실패: `a\nb\nc\n`에 [`0..1` → `a\nb`, `1..3` → 빈 글]. left `Ok(EditOutcome { changed: true, revision: Revision(5) })`, right `Ok(EditOutcome { changed: false, revision: Revision(4) })`.
     - `edit::a_call_whose_patches_put_the_same_bytes_back_changes_nothing` 실패: 성공 0번 만에. 줄인 입력 source `"¡ab\n"`, left/right는 위와 같다.
     - `edit::several_patches_are_single_patches_from_the_back` 실패: 성공 8번 뒤에. 줄인 입력은 source `"\u{feff}"`에 BOM을 넣는 패치와 지우는 패치다. left `changed: true, Revision(1)`, right `changed: false, Revision(0)`.
     - 대조: base(`d1965d5`)의 `tests/edit/mod.rs`에 같은 M1을 넣으면 `edit::` 14개가 모두 통과한다(`m1_base.out`). 고치기 전의 시험은 이 변이를 잡지 못했다.
   - M2: 답은 그대로 두고 id만 몰래 다시 매긴다. 바이트가 그대로인 호출에서 `edited_lines`가 id를 매긴 문서를 지금 스냅샷으로 넣는다. 답은 `changed: false`이고 판과 이력은 그대로다.
     - `edit::a_call_whose_patches_together_keep_the_bytes_keeps_every_id` 실패: `assert_eq!(buffer, before)`에서. 둘째 줄의 id가 `LineId(4)`인데 기대는 `LineId(2)`다. `next_id`도 5와 4로 다르다.
     - `edit::a_call_whose_patches_put_the_same_bytes_back_changes_nothing` 실패: 성공 1번 뒤에. source `"\n\n"`, 결과 id `[3, 1]`, 기대 `[1, 2]`.
     - `edit::several_patches_are_single_patches_from_the_back`는 이 실행(256 경우)에서 M2를 놓쳤다. 바이트가 그대로이면서 id가 달라지는 호출이 무작위 생성에서 드물기 때문이다. 새 속성 시험을 둔 이유가 이것이다.
2. 4096 경우.
   - `tests/edit/mod.rs`의 `proptest!` 설정에 `cases: 4096`을 잠시 넣었다. 이 설정을 쓰는 속성 시험은 넷이다: 고친 것, 새 것, `one_patch_is_local_and_gives_the_ids_of_the_rules`, `undo_and_redo_restore_every_snapshot_and_new_ids_are_never_reused`.
   - `.\tools\cargo.ps1 test -p hbs_text --all-features --locked '--' edit::`의 결과는 `test result: ok. 16 passed; 0 failed`(4.32s, `D:\hbstudio-wt\n1\target\s2n3f\cases4096.out`)다. 설정은 Edit로 되돌렸고 커밋에 없다.
   - 주의: 처음 4096 실행은 무효였다. `Copy-Item`으로 되돌린 `buffer.rs`가 옛 수정 시각을 가져서, cargo가 변이 M1을 넣은 채 빌드한 라이브러리를 다시 썼다. 그 출력에서 실패한 것은 M1을 잡는 두 시험이었다. 두 파일의 수정 시각을 새로 한 뒤 다시 돌린 것이 위의 결과다. gate는 그 뒤에 돌렸고 hbs_text를 새로 빌드했다.
3. 핵심 gate PASS(아래 원문).

## 설계 결정과 이유

- 둘째 갈래에서는 따로 부른 결과의 id를 보지 않는다. 결정대로라면 이 경우 따로 부른 결과의 id는 무엇이든 될 수 있다. 바이트의 같음은 두 갈래 모두에서 본다.
- 새 속성 시험의 버퍼에는 걸음이 양쪽에 있다. 4.2절 5번의 "다시 하기도 남는다"와 4.7절 3번(합칠 걸음이 있는 `apply_merged`)을 같은 호출로 보기 위해서다. 버퍼는 이렇게 만든다: 글 앞에 `y`를 넣고, 지우고, `z`를 넣고, 되돌린다. 그러면 지금 바이트가 원문과 같아서 원문의 BOM이나 끝 줄바꿈 없음 같은 모양이 남는다.
- 같은 위치의 빈 범위들은 한 패치로 합친다. 그런 삽입은 준 순서대로 놓이므로(4.2절 8번), 순서를 섞으면 바이트가 바뀌어 버린다. 이 시험은 바이트를 그대로 두는 호출만 지어야 한다.
- `buffer.rs`의 동작 코드는 그대로 두었다. 결정이 요구하는 것이 이미 `edit_document`의 첫 비교다. 주석만 더했다.

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_text]; crate entries []; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 24 file(s) from 3 dep-info file(s); none under legacy/, every .rs file scanned; 0 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 82 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.69s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 바로 앞의 작업 트리에서 돌렸다(`Paths: 3 changed path(s) authorized (committed since base, index, working tree, untracked)`). 커밋은 그 트리 그대로이고, 그 뒤에 고친 것은 없다. 작업 트리는 깨끗하다. 전체 로그는 `D:\hbstudio-wt\n1\target\s2n3f\gate.out`이다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점은 없다. 계약 문서 13을 결정 54절의 3대로 고쳤다: 4.2절 5번, 4.3절 8번, 1절 표, 9절.
- 남은 것은 없다. `docs/interfaces/hbs_text.md` 맨 위의 "상태" 문단에는 S2-N3f를 적지 않았다. 그 문단은 표면을 넓힌 꾸러미만 적고, 이 꾸러미는 표면을 바꾸지 않았다. 대신 9절에 적었다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

없음. report.md를 이 글로 써 주기를 바란다. 쓰기는 도구가 막았다.

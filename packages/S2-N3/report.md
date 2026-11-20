# S2-N3 보고
- rev: 14 | package: S2-N3 | status: done
- branch: pkg/S2-N3 | commit: c17605f4a6bf54deee5f4a30c2357f240fd73c8f | gate: PASS

## 변경 요약

### 행 1

- 커밋: `c17605f4a6bf54deee5f4a30c2357f240fd73c8f` (base `61b3063c394f48fb1e313ef5dbb1a4126d69d973`). 작업 트리는 깨끗하다.

- **한 일: `crates/hbs_text/src/buffer.rs`**
  - `TextBuffer::move_lines`에 본문을 넣었다(4.8절 1~10번). 일은 비공개 `moved_document`가 한다.
    - **1번 확인.** `lines.start + by`와 `lines.end + by`를 `checked_add_signed`로 구한다. 다음 가운데 하나면 `InvalidLines { lines, by }`이고, 두 필드는 받은 그대로다.
      - 셈이 넘친다.
      - 범위가 뒤집혔다.
      - `lines.end > n`이다.
      - 옮긴 끝이 `n`을 넘는다.
    - **2번.** 1번을 지키고 범위가 비었거나 `by`가 0이면 버퍼를 바꾸지 않고 `changed: false`다.
    - **3~7번.** 다시 쓰는 것은 덩어리와 지나간 줄의 자리 `top..bottom`뿐이다.
      - `π`는 그 자리의 옛 차례를 `rotate_left`로 한 번 돌린 것이다.
      - 바이트는 앞부분(BOM이 있으면 BOM까지), 자리마다 `π(i)`의 내용과 자리 `i`의 줄바꿈, 그리고 뒷부분이다.
      - 줄은 자리마다 그 바이트에서 `shape_line`으로 다시 짓고, id는 `π(i)`의 것이다.
      - 바이트가 없는 자리는 줄을 만들지 않는다(7번). 줄바꿈 없는 마지막 자리에 빈 내용이 오는 경우다.
      - BOM은 결과의 바이트에서 다시 읽는다(8번 b).
      - 새 id를 쓰지 않으므로 `next_id`는 그대로다.
  - `edit`에서 스냅샷을 바꾸고 이력을 쌓는 부분을 비공개 `commit`으로 뺐다.
    - `apply`, `apply_merged`, `move_lines`가 이 길을 함께 쓴다.
    - `move_lines`는 늘 `merge = false`로 부른다(9번: 걸음 하나, 합치지 않음, 다시 하기를 비움, 판을 올림, 상한 확인).
    - `apply`의 동작은 바뀌지 않았다.
  - `EditError::NotInThisStage`를 없앴다. `InvalidLines`의 문서 주석에 두 오류의 차례를 적었다.
  - 단위 시험 둘을 더했다.
    - `at_the_last_revision_a_move_is_exhausted_and_a_call_outside_the_lines_is_invalid_lines`
      - 판은 `u64::MAX`이고 이력 양쪽에 걸음이 있는 버퍼다.
      - 줄을 옮기는 호출은 `Exhausted`, 옮기는 것이 없는 호출은 `Ok(changed: false)`다.
      - 1번을 어긴 호출은 `InvalidLines`다. 넘치는 `by`도 그렇다.
      - 호출마다 버퍼가 그대로인 것을 본다.
    - `a_move_needs_no_line_id_so_a_buffer_without_one_left_still_moves`
      - id가 바닥난 버퍼(`next_id`가 `None`)에서도 줄을 옮긴다. 7번으로 빈 줄이 없어지는 옮기기도 된다.
      - 새 id가 필요한 패치는 그대로 `Exhausted`다.

- **한 일: `crates/hbs_text/src/lib.rs`.** 크레이트 문서에서 골격 문장을 지웠다.

- **한 일: 새 `tests/line_move/`**
  - `the_moves_of_the_contract_table`: 4.8절 표 19행을 행마다 본다. 버퍼에는 이력 양쪽에 걸음이 하나씩 있다.
    - 옮긴 행에서 보는 것: 글, id(`kept`), 줄 모양(`expected_shape`), BOM, 판이 오름, 다시 하기가 빔, `undo`와 `redo`가 각 스냅샷으로 id와 함께 감, 앞 걸음이 남음.
    - 옮기는 것이 없는 행과 거부 행에서 보는 것: 답, 이력까지 버퍼 전체가 그대로인 것, 스냅샷 `Arc`가 그대로인 것.
  - `a_call_outside_the_lines_is_refused_with_its_arguments_and_changes_nothing`: 1번의 경계 16개다. 빈 범위, `by` 0, 뒤집힌 범위, `isize::MAX`와 `isize::MIN`, `usize::MAX`가 들어 있다.
  - `a_call_that_moves_nothing_changes_nothing_and_keeps_redo`: 2번의 호출 8개와 빈 문서다. 빈 문서에서 `0..0, 0`은 `Ok`이고 `0..0, 1`은 거부다.
  - `a_moved_content_reads_differently_where_it_meets_a_line_feed_or_the_start`: 8번 (a)와 (b)다. 결과 줄의 내용, 줄바꿈, 범위, BOM을 본다.
  - `a_content_from_a_crlf_line_that_ends_with_a_lone_carriage_return_also_meets_a_line_feed`: 8번이 들지 않은 셋째 경우다(아래 "계획과 달라진 곳" 2번).
  - `a_move_is_one_new_step_that_a_merged_edit_can_join`: 9번을 본다.
    - 옮기기는 합치지 않는 새 걸음이다. 다시 하기를 비우고 판을 올린다.
    - 그 뒤의 `apply_merged`는 옮기기의 걸음에 합쳐진다.
    - `undo` 한 번이 둘을 함께, 옮기기 전의 id로 되돌린다.
  - 속성 `a_move_gives_the_bytes_lines_and_ids_of_the_rules`: 임의 글과, 1번을 지키는 임의 호출(`support::valid_call`)에서 다음을 본다.
    - 3번의 차례는 구현과 다른 방법으로 읽는다. 덩어리를 빼서 `by` 자리 떨어진 곳에 다시 넣는다.
    - 4번의 바이트와, 길이가 그대로인 것.
    - 5번의 패치 하나를 `apply`한 바이트와 같은 것, 범위 밖의 바이트가 그대로인 것.
    - 6번: 줄과 BOM이 `parse`한 것과 같다.
    - 6·7번의 id: 자리 `i`가 `π(i)`의 id를 갖고 새 id가 없다. 7번의 경우에만 한 줄이 없어진다.
    - `undo`와 `redo`.
  - 속성 `a_call_is_refused_exactly_when_it_leaves_the_lines`: 1번을 `i128`로 따로 읽은 경계와 견준다.

- **한 일: 다른 시험 모듈**
  - `tests/history/`
    - 모형에 `Op::Move`를 더했다. 걸음 쌓기는 `Model::step`과 `Model::join`으로 나눴고, 규칙은 그대로다.
    - 긴 열 속성의 이름을 `long_sequences_of_edits_merges_moves_undos_and_redos_follow_the_history_rules`로 바꿨다.
    - `one_undo_takes_back_every_change_merged_into_a_step`에 옮기기를 섞었다.
    - 바이트 상한에 옮기기를 건 예시 시험 둘을 더했다.
      - `a_move_away_from_a_snapshot_over_the_byte_limit_leaves_no_undo_step`: 4.4절 9·10번. 정확히 `HISTORY_BYTES`이면 남고, 1바이트 넘으면 남지 않는다.
      - `a_move_drops_the_oldest_undo_step_when_the_stored_bytes_pass_the_limit`: 4.4절 6·8번.
  - `tests/support/`에 `valid_call`을 더했다.
  - `tests/skeleton/`은 없앴고, `tests/hbs_text.rs`의 모듈 목록도 맞췄다. `tests/surface/`는 그대로 남는다.

- **한 일: `docs/interfaces/hbs_text.md`(4.8절만)**
  - 10번에 "두 오류가 함께 맞을 때"를 더했다.
  - 11번 "이 단계의 골격"을 "구현"으로 바꿨다. S2-N3이 1~10번을 채우고 그 갈래를 없앴다는 것과 시험의 자리를 적었다.
  - 사례 표 머리글이 그 표를 보는 시험의 이름을 가리키게 했다.

- **확인**
  - `crates/hbs_text`에서 `NotInThisStage`를 grep하면 0건이다.
  - 이 크레이트 밖에서 `EditError::NotInThisStage`를 쓰는 곳은 없다. `hbs_workspace`도 그 이름을 쓰지 않는다.
  - 시험이 동작을 잡는지 변이 둘로 보았다. 돌린 뒤 되돌렸고 커밋에는 없다.
    - 7번의 빈 자리도 줄로 만드는 변이: 단위 시험 하나, 표 시험, 바이트·id 속성이 실패했다.
    - 줄바꿈이 내용을 따라가는 변이(옛 핵의 동작): 통합 시험 여덟이 실패했다.

- **계획과 달라진 곳과 이유**
  1. **바이트 상한은 예시 시험으로 봤다.**
     - 모형에 옮기기를 더한 것은 계약 9절대로 했다.
     - 큰 글 속성(`sequences_of_large_texts_follow_the_byte_limit`)의 글은 한 줄이다. 그래서 거기서는 옮기기가 언제나 2번(옮길 것 없음)이 되어, 그 속성에는 옮기기를 넣지 않았다.
     - 그 글을 바꾸면 기존의 "정확히 64 MiB" 경계가 흔들린다. 그래서 두 줄짜리 큰 글로 예시 시험 둘을 따로 썼다.
  2. **8번의 "둘이다"는 좁다.**
     - CRLF로 끝나는 줄의 내용도 홀로 있는 CR로 끝날 수 있다. `a\r\r\n`의 내용은 `a\r`다.
     - 그 내용이 LF 자리로 가면 CRLF가 된다. 예를 들어 `a\r\r\nb\n`에 `0..1, 1`을 주면 `b\r\na\r\n`이 되고, 결과의 A는 내용이 `a`, 줄바꿈이 `CrLf`다.
     - 바이트와 줄은 4번과 6번이 이미 정한다. 그래서 지어낸 것이 아니고, 시험은 4번과 6번의 결과로 이 경우를 고정한다.
     - 그 문장은 고치지 않았다(요청 1).
  3. 4.8절 밖의 문서와 다른 크레이트는 고치지 않았다(요청 2).

## 수용 기준별 근거

1. **옮긴 줄의 id가 남는다.**
   - 표 19행: `line_move::the_moves_of_the_contract_table`
   - 빈 줄이 사라지는 경우: 표의 `a\n\nc` 두 행, 단위 시험 `a_move_needs_no_line_id_...`, 속성의 7번 단정
   - 맞바꿈: 표의 `a\na\n` 행. `changed`가 `true`이고 판이 오른다.
   - 아무것도 옮기지 않음: 표 두 행과 `a_call_that_moves_nothing_...`
   - 거절: 표 네 행, `a_call_outside_the_lines_...`, 속성 `a_call_is_refused_exactly_...`
   - 두 거절이 함께 맞는 경우: 단위 시험 `at_the_last_revision_...`
2. **속성 시험**
   - `line_move::a_move_gives_the_bytes_lines_and_ids_of_the_rules`: 바이트 성질, `undo`로 돌아가는 원래 바이트와 id, `redo`
   - `history::long_sequences_..._follow_the_history_rules`: 모형과 매 호출 뒤에 견준다.
   - `history::one_undo_takes_back_every_change_merged_into_a_step`
3. **`NotInThisStage` 없음.** 갈래, 골격, `tests/skeleton/`을 없앴고 grep 0건이다. gate의 "found 72 time(s)"는 모두 다른 크레이트의 것이다.
4. **핵심 gate PASS.** 아래 "gate 출력"이다.

## 설계 결정과 이유

1. **두 오류가 함께 맞으면 `InvalidLines`다**(결정 9절 행 a의 8).
   - 인자를 먼저 지금 스냅샷에 대어 본다. 판은 1번을 지키고 실제로 줄을 옮기는 호출만 쓴다.
   - 이유 1: 10번이 이미 "1번을 지킨 2번의 호출은 판을 쓰지 않는다"고 정한다.
   - 이유 2: `InvalidLines`는 부르는 쪽의 잘못이고 스냅샷과 인자만으로 정해진다. 버퍼의 판 상태가 그 잘못을 가리면 안 된다.
   - 이유 3: `apply`의 구현도 범위를 먼저 보고 판을 뒤에 쓴다. `apply`의 차례는 계약에 적지 않았다.
   - 이 결정은 4.8절 10번과 `InvalidLines`의 주석에 적었다.
2. **`commit`을 하나로 했다.** `move_lines`의 이력 규칙이 `apply`와 갈라지지 않게 하려는 것이다(9번: "걸음을 새로 만드는 `apply` 한 번과 같다").
3. **다시 쓰는 범위**
   - 바이트는 5번의 범위만 새로 잇고, 앞뒤는 복사한다.
   - 줄은 그 자리만 다시 짓고, 앞뒤 줄은 복제한다.
   - 비용은 `apply`처럼 문서 길이에 비례한다.
   - 바이트가 없는 자리는 마지막 자리뿐이다. 그래서 그 뒤 줄의 번호는 바뀌지 않는다.
4. **넘침.** 넘침은 `checked_add_signed`로 막는다. 셈이 넘치는 호출은 1번을 어긴 것이므로 `InvalidLines`다.

## gate 출력

`.\tools\cargo.ps1 fmt --all` 뒤, 커밋 직전의 작업 트리에서 돌렸다. 커밋한 것과 같다.

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-N3\scope.txt base=61b3063c394f48fb1e313ef5dbb1a4126d69d973; 8 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 8 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 221 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 283 include_str!/include_bytes! call(s) in 10 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 876 files outside legacy/ (876 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 72 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_text]; crate entries [hbs_schema, hbs_script]; readers of changed files []; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 450 file(s) from 9 dep-info file(s); none under legacy/, every .rs file scanned; 157 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- `hbs_text`의 시험은 단위 14, 통합 80, doc 2다. `hbs_schema`와 `hbs_script`의 시험도 모두 통과했다.
- 앞선 실행 한 번은 clippy `needless_range_loop`(시험 도우미 하나)에서 실패했다. 그것을 고치고 주석을 다듬은 뒤 위의 실행으로 통과했다.
- 전체 로그: D:\hbstudio-wt\n3\target\gate-s2n3.txt

## 계약과 다른 점, 남은 것

- 계약과 다르게 동작하는 곳은 없다. 8번의 글이 좁은 것은 요청 1이다.
- `hbs_workspace`(G 차선)는 이 worktree에서 빌드하지 않았다. 빌드는 주도 세션의 전체 gate가 본다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **4.8절 8번을 넓혀 달라.**
   - 고칠 글은 "둘이다"와, (a)의 "줄바꿈 없이 끝난 마지막 줄의 내용이"다.
   - 홀로 있는 CR로 끝나는 내용은 CRLF 줄에도 있다(`a\r\r\n`). 그런 내용도 LF 자리로 가면 CRLF가 된다.
   - 동작은 4번과 6번이 이미 정하므로 문장만 고치면 된다. 그 경우를 보는 시험은 `line_move::a_content_from_a_crlf_line_that_ends_with_a_lone_carriage_return_also_meets_a_line_feed`다.
   - 이 꾸러미가 받은 문서 몫(결정 10절)은 결정을 적는 것이라, 이 문장은 고치지 않았다.
2. **4.8절 밖에 남은 골격 문장을 고쳐 달라.** 다음은 `hbs_text.md`의 줄 번호다.
   - 7행: 머리의 "상태"
   - 58행: 코드 블록의 `NotInThisStage, // 2단계 골격. S2-N3이 없앤다`
   - 94행: 2절의 두 갈래 문단
   - 270행: 5절의 "S2-N3 전에 …"
   - 275행: 5절의 "`InvalidLines`와 `Exhausted`가 함께 해당할 때 어느 오류가 오는지". 이제 4.8절 10번이 정한 것과 어긋난다.
   - 310행: 7절 표의 `move_lines` 본문 행
   - 333~337행: 9절의 2단계 문단. `tests/skeleton/`은 없어졌고 "S2-N3이 닫을 것"은 닫혔다.
   - 같은 이유로 `docs/architecture/interfaces.md` 51행(계약 13의 상태 "골격 병합")도 맞지 않다.
3. **병합 뒤 전체 gate.** `hbs_workspace`가 `hbs_text`를 읽으므로, 병합 뒤 전체 gate로 그 빌드를 확인해 달라.

ROW 행 1 c17605f4a6bf54deee5f4a30c2357f240fd73c8f gate=PASS
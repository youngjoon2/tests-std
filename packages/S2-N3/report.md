# S2-N3 보고
- rev: 14 | package: S2-N3 | status: done
- branch: pkg/S2-N3 | commit: 0f0744cd56e04943773e0c1c38c7d26b602d5a9e | gate: PASS

## 변경 요약

### 수정

- 커밋: `0f0744cd56e04943773e0c1c38c7d26b602d5a9e`. 앞 커밋은 `c17605f4a6bf54deee5f4a30c2357f240fd73c8f`(행 1)다. 같은 가지에 커밋 하나를 더했고 작업 트리는 깨끗하다.
- 고친 파일은 `docs/interfaces/hbs_text.md` 하나다. 코드와 시험은 고치지 않았다.

- **D1 (고침): 4.8절 8번을 넓혔다.**
  - "둘이다"는 "그런 경우는 둘이다"로 바꿨다. 그 뒤에 "바이트와 줄은 4번과 6번이 정한 그대로이고, 이 번호는 그 결과를 읽어 적은 것이다"를 더했다.
  - (a)의 주어를 "줄바꿈 없이 끝난 마지막 줄의 내용"에서 "홀로 있는 CR로 끝나는 내용"으로 바꿨다. 그런 내용이 나오는 두 곳을 적었다.
    - 줄바꿈 없이 끝난 마지막 줄: `a\nb\r`의 `b\r`
    - CRLF로 끝난 줄: `a\r\r\n`의 `a\r`
  - 줄바꿈이 LF인 줄의 내용은 CR로 끝날 수 없다. 3절에서 CR 바로 뒤의 LF는 CRLF이기 때문이다. 이 이유도 적었다.
  - 옛 글의 "LF가 있는 자리"를 "줄바꿈이 LF인 자리"로 바꿨다. CRLF에도 LF가 있으므로 옛 글은 두 가지로 읽힐 수 있었다.
  - 그런 내용이 줄바꿈이 CRLF인 자리나 줄바꿈 없는 마지막 자리로 가면 모양이 그대로라는 것도 적었다. 4번과 6번에서 바로 나오는 결과다.
  - (a), (b), "6번의 대응을 바꾸지 않는다"를 하위 항목으로 나눴다.
  - 예를 하나 더했다.
    - `a\r\r\nb\n`에 `0..1, 1`을 주면 `b\r\na\r\n`이고 id는 B, A다.
    - 결과의 A는 내용이 `a`, 줄바꿈이 `CrLf`다.
    - 이 예를 보는 시험의 이름 `line_move::a_content_from_a_crlf_line_that_ends_with_a_lone_carriage_return_also_meets_a_line_feed`도 적었다.
  - 4.8절 사례 표에는 행을 더하지 않았다. 표 머리글은 `the_moves_of_the_contract_table`이 표를 행마다 견준다고 말한다. 그 시험은 코드라서 이 회차에 고칠 수 없다.

- **D2 (고침): 4.8절 밖에 남은 단계 문장을 지금의 코드에 맞췄다.**
  - 머리의 "상태"
    - 표면 전체가 구현되었다고 적었다.
    - 행 a3이 `move_lines`와 `EditError::InvalidLines`를 더했고, S2-N3이 본문을 넣고 골격을 없앴다고 적었다(4.8절 11번).
  - 2절 코드 블록에서 `NotInThisStage` 줄을 지웠다. 이제 `EditError`의 갈래 넷이 코드와 같다.
  - 2절의 두 갈래 문단
    - 2단계에 더한 것은 `move_lines`와 `InvalidLines`라고 고쳤다.
    - 행 a3이 골격의 갈래도 더했고, S2-N3이 그 갈래를 없앴다고 적었다.
    - 행 a3의 base에 빠짐없이 가르는 `match`가 없었다는 문장은 과거형으로 바꿨다.
    - 그 갈래를 없애며 고친 부르는 쪽은 없다고 적었다. `EditError`를 grep하면 크레이트 밖에서는 `hbs_workspace`만 나오고, 갈래를 빠짐없이 가르는 곳은 없다.
  - 5절에서 두 항목을 지웠다.
    - "S2-N3 전에 …"
    - "`InvalidLines`와 `Exhausted`가 함께 해당할 때 어느 오류가 오는지". 이제 4.8절 10번이 정한다.
  - 7절 표에서 `move_lines` 본문 행을 지웠다.
  - 9절의 2단계 문단을 "닫은 것"으로 다시 썼다.
    - `tests/skeleton/`은 골격과 함께 없앴다. `tests/surface/`는 남았다.
    - 시험의 자리
      - `tests/line_move/`: 표 시험, 예시 시험, 속성 시험 둘
      - `tests/history/`: 모형, 그리고 바이트 상한의 예시 시험 둘(4.4절 6, 8, 9, 10번)
      - `src/buffer.rs`: 10번의 단위 시험
    - 큰 글 속성 시험에 옮기기를 넣지 않은 이유도 적었다.

- **계획과 달라진 곳과 이유:** 없음. fix.md의 D1과 D2만 했다. 4.8절의 다른 규칙(1~7번, 9~10번)과 1절 22행은 고치지 않았다.

- **주도 세션에 넘길 요청:** 아래 "리드에게 요청"의 1, 2, 3.

### 행 1

행 1의 커밋은 `c17605f4a6bf54deee5f4a30c2357f240fd73c8f`이고, base는 `61b3063c394f48fb1e313ef5dbb1a4126d69d973`이다.

- **`crates/hbs_text/src/buffer.rs`**
  - `TextBuffer::move_lines`에 본문을 넣었다(4.8절 1~10번). 일은 비공개 `moved_document`가 한다.
    - 1번은 `checked_add_signed`로 확인한다. 셈이 넘치거나, 범위가 뒤집혔거나, 범위가 `n`을 넘으면 `InvalidLines { lines, by }`이고, 두 필드는 받은 그대로다.
    - 2번에 해당하면 `changed`가 `false`다.
    - 다시 쓰는 것은 덩어리와 지나간 줄의 자리 `top..bottom`뿐이다.
      - `π`는 그 자리의 옛 차례를 `rotate_left`로 돌린 것이다.
      - 바이트는 자리마다 `π(i)`의 내용에 자리 `i`의 줄바꿈을 붙인 것이다.
      - id는 `π(i)`의 것이다.
      - 바이트가 없는 자리는 줄을 만들지 않는다(7번).
      - BOM은 결과의 바이트에서 다시 읽는다.
  - 스냅샷을 바꾸고 이력을 쌓는 부분을 비공개 `commit`으로 뺐다. `apply`, `apply_merged`, `move_lines`가 함께 쓰고, `move_lines`는 합치지 않는다.
  - `EditError::NotInThisStage`를 없앴다.
  - 10번을 보는 단위 시험 둘을 더했다.
- **`crates/hbs_text/src/lib.rs`:** 크레이트 문서에서 골격 문장을 지웠다.
- **새 `tests/line_move/`**
  - 표 19행
  - 1번의 경계 16개
  - 2번의 호출
  - 8번의 (a)와 (b)
  - CRLF 줄의 홀로 있는 CR
  - 9번
  - 속성 시험 둘
- **`tests/history/`:** 모형에 `Op::Move`를 더했다. 바이트 상한의 예시 시험 둘을 더했다.
- **`tests/support/`:** `valid_call`을 더했다.
- **`tests/skeleton/`:** 없앴다.
- **`hbs_text.md` 4.8절**
  - 10번에 두 오류가 함께 맞는 경우를 더했다.
  - 11번은 "구현"이다.
  - 표 머리글이 그 표를 보는 시험의 이름을 가리킨다.
- **계획과 달라진 곳**
  1. 바이트 상한은 예시 시험으로 봤다.
  2. 8번이 좁았다. 이번 수정 회차의 D1로 닫혔다.
  3. 4.8절 밖의 단계 문장은 고치지 않았다. 이번 수정 회차의 D2로 닫혔다.

## 수용 기준별 근거

1. **옮긴 줄의 id가 남는다.**
   - 표 19행: `line_move::the_moves_of_the_contract_table`
   - 빈 줄이 사라지는 경우: 표의 `a\n\nc` 두 행, 단위 시험 `a_move_needs_no_line_id_...`, 속성 시험의 7번 단정
   - 맞바꿈: 표의 `a\na\n` 행
   - 아무것도 옮기지 않음: 표의 두 행, `a_call_that_moves_nothing_...`
   - 거절: 표의 네 행, `a_call_outside_the_lines_...`, `a_call_is_refused_exactly_...`
   - 두 거절이 함께 맞음: 단위 시험 `at_the_last_revision_...`
2. **속성 시험:**
   - `line_move::a_move_gives_the_bytes_lines_and_ids_of_the_rules`
   - `history::long_sequences_..._follow_the_history_rules`
   - `history::one_undo_takes_back_every_change_merged_into_a_step`
3. **`NotInThisStage`가 없다.**
   - 크레이트의 `.rs`에서 grep하면 0건이다.
   - gate의 "found 72 time(s)"는 이 표지를 `.rs`에서만 세고, 72건 모두 다른 크레이트의 것이다.
   - `hbs_text.md`에는 그 이름이 지나간 일로만 남는다(2절 문단, 4.8절 11번).
4. **핵심 gate PASS:** 아래 "gate 출력".

## 설계 결정과 이유

1. **두 오류가 함께 맞으면 `InvalidLines`다.** 인자를 먼저 확인하고, 판은 옮기는 호출만 쓴다. 주도 세션이 결정 17절에서 받아들였다.
2. **`commit`을 하나로 했다.** 이력 규칙이 `apply`와 갈라지지 않게 하려는 것이다.
3. **다시 쓰는 범위.** 5번의 범위만 다시 짓고, 그 앞뒤는 복사한다.
4. **넘침.** `checked_add_signed`로 막는다. 넘치는 호출은 `InvalidLines`다.
5. **수정 회차: 8번의 예를 표 대신 8번 아래에 두었다.** 문서는 표의 행마다 시험이 견준다고 말한다. 코드를 고치지 않는 회차에 표에 행을 더하면 그 문장이 거짓이 된다.

## gate 출력

수정 회차의 커밋 직전 작업 트리에서 돌렸다. 커밋한 내용과 같다.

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

- `hbs_text`의 시험(단위 14, 통합 80, doc 2)이 모두 통과했다. `hbs_schema`와 `hbs_script`의 시험도 통과했다.
- 전체 로그: D:\hbstudio-wt\n3\target\gate-s2n3-fix.txt

## 계약과 다른 점, 남은 것

- 계약과 다르게 동작하는 곳은 없다.
- 낡은 시험 주석이 하나 있다. `crates/hbs_text/tests/line_move/mod.rs` 276~278행이 "where number 8 names no case"라고 하는데, 이제 8번 (a)가 그 경우를 든다. 코드를 고치지 않는 회차라 그대로 두었다(요청 2).
- `hbs_workspace`(G 차선)는 이 worktree에서 빌드하지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `docs/architecture/interfaces.md` 51행: 계약 13의 상태 "골격 병합"이 이제 맞지 않는다. 이 꾸러미의 범위 밖이다.
2. `crates/hbs_text/tests/line_move/mod.rs` 276~278행의 문서 주석을 8번 (a)에 맞춰 주기 바란다. 동작은 바뀌지 않는다. 다음에 이 크레이트를 맡는 꾸러미가 해도 된다.
3. 병합한 뒤 전체 gate를 돌려 주기 바란다. `hbs_workspace`가 `hbs_text`를 읽으므로 그 빌드를 확인해야 한다.

ROW 수정 0f0744cd56e04943773e0c1c38c7d26b602d5a9e gate=PASS
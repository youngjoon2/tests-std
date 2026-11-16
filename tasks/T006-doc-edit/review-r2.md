# T006 r2 리뷰
- task: T006-doc-edit | round: 2 | reviewed_commit: 2a72c46426d97efdf899c03587384a0a645eb802
- main_at_review: f500e124d00cd05dbe70aa7bd84f78de38db9672 | merge_tree: 5ed7c2c5fc22a47c158f28886a767d13e6cb30dd
- gate_on_merge: PASS | verdict: PASS

## 수행한 검증

### 시험 병합과 gate

- 커밋 2a72c46의 부모는 r1 보고 커밋 52b6274다. 커밋은 하나이고 rebase는 없다.
- r1→r2 변경은 4개 파일이고 모두 지시서 경로 안이다.
  - `crates/hbs_doc/src/edit.rs`(39줄 변경)
  - `crates/hbs_doc/tests/edit_contract.rs`
  - `crates/hbs_doc/tests/edit_properties.rs`
  - `docs/interfaces/hbs_doc.md`

  읽기 쪽 소스(`lib.rs`, `model.rs`, `params.rs`, `csv.rs`)와 `Cargo.toml`, `Cargo.lock`은 r2에서 바뀌지 않았다.
- 시험 병합과 gate는 두 번 했다. 두 번 모두 review worktree의 상태가 깨끗한 것을 확인하고 시작했다.

  | main | 병합 결과 트리 | gate | 시각 |
  |---|---|---|---|
  | 3510bbb(요청 시점) | ca1820442a58c608cd1526f708255790028802d1 | PASS | 00:59:39~01:00:21 |
  | **f500e12**(그 사이 T010 병합과 문서 한 커밋) | **5ed7c2c5fc22a47c158f28886a767d13e6cb30dd** | **PASS** | 01:05:54~01:06:40 |

  - 판정은 f500e12의 값으로 한다. 3510bbb→f500e12의 변경은 `docs/` 아래 7개 파일뿐이다. `crates/hbs_doc`과 `docs/interfaces/hbs_doc.md`는 들어 있지 않다.
  - 시험 수: 편집 계약 16, 편집 속성 6(17.7 s), 읽기 속성 5, 읽기 계약 32, hbs_catalog 11+2, doctest 3
- 빌드나 시험을 시작할 때마다 여유 commit 메모리를 확인했다. 범위는 12.0~14.0 GiB였고, 매번 8 GiB 이상이었다.

### F1: 수정 읽기

`row_span`(원본 행과 `Before` 목적지)이 두 경우에 `UnresolvedRowBoundary { row, reason }`을 돌려준다.
- 물리 줄이 `LineKind::Unresolved`인 경우
- 셀 하나라도 해석 오류가 있는 경우

`End`는 마지막 줄이 행 후보이면 같은 검사를 한다(`edit.rs` `position`). 복제·이동 결과의 목적지 대응도 같은 검사를 통과한 행만 받는다. 원문 `Replace`는 이 경로를 쓰지 않는다. 오류는 묶음 안에서 `?`로 올라가므로, 앞서 성공한 명령까지 포함해 공개 상태가 바뀌지 않는다.

### 찔러 본 입력 (review worktree의 임시 시험 파일. 지금은 지웠다)

| 입력 | 관찰 |
|---|---|
| r1 F1 재현 (본문 `1,1,Fake,,0,ok\n2,1,Fake,"open\n`, `1,1,…,a\n2,1,…,b\n3,1,Fake,"open\n`): `InsertRow{End}`, 첫 행 `Duplicate/Move{End}`, 열린 인용 행 `Move{Before(1행)}`·`Duplicate{End}`·`Delete` | 12가지 모두 `Err(UnresolvedRowBoundary { row: <열린 인용 행>, reason: QuotedLineBreak })`이고 `same_content`가 true다(해결) |
| 열린 인용 앞의 확정된 행끼리의 이동 | 된다. 계약 시험 `established_rows_before_an_open_quote_can_still_be_reordered`가 정확한 바이트로 확인한다 |
| 공백만 있는 줄로 끝나는 문서(`…\n   \n`, `…\n   `) | `InsertRow{End}`, 그 줄의 `Delete`, 그 줄 앞의 `Insert`가 `UnresolvedRowBoundary(WhitespaceOnlyLine)`로 거절된다. 그 밖의 행 조작은 된다 → 아래 "확인하지 못한 것"의 관찰 |
| 다중 줄이 아닌 인용 위치 오류(`1,1,Fake,"a"b,0,x` 다음 줄은 정상) | 그 행의 `Delete`, 그 행 앞의 `Insert`가 `UnresolvedRowBoundary(CsvQuotePlacement)`로 거절된다. 다음 행 앞의 `Insert`, 다음 행의 `Delete`, `End`는 된다 → 같은 관찰 |
| 짧은 행(`1,1,Fake`), 주석으로 끝나는 문서 | 행 조작이 모두 된다 |

### TS-1: 변이 (한 번에 하나, 앞에서 실행하고, 시작 전마다 여유 메모리 확인)

`edit.rs`를 한 곳씩 바꾸고 `cargo test --locked -p hbs_doc --no-fail-fast`를 돌린 뒤 `git checkout`으로 되돌렸다. 끝난 뒤 worktree는 깨끗하다.

| 변이 | r1 | r2 |
|---|---|---|
| M01 `SetCell(Tc)`의 `#` 강제 인용 제거 | 살아남음 | 걸림(`comment_like_tc_values_remain_cells_for_set_and_insert`) |
| M02 `InsertRow` 첫 값의 `#` 강제 인용 제거 | 살아남음 | 걸림(같은 시험) |
| M10 행 전체 삭제의 ID를 넘기지 않는 조건 제거 | 살아남음 | 걸림(`raw_deletion_across_a_whole_row_and_next_prefix_keeps_the_survivor_id`) |
| N1(새로) `row_span`의 미확정 검사 끄기 | – | 걸림(시험 2개) |
| N2(새로) `End`의 마지막 줄 검사 끄기 | – | 걸림(`row_forms_reject_unresolved_sources_and_destinations_without_changing_history`) |

### 수용 기준 4·8의 속성 시험 읽기

`generated_row_operations_preserve_all_other_bytes_ids_and_reparse`:
- 문서: 최대 8행이다. BOM 유무, LF·CRLF·CR, 끝 줄바꿈 유무, 주석·빈 행, 인용된 Description을 섞어 만든다.
- 편집: 사례마다 추가·삭제·복제·이동 네 가지를 각각 새 Editor에 적용한다.
- 기대값: 원문 조각 목록을 독립적으로 끼우고 빼서 전체 바이트와 ID 순서를 만든다. 편집기를 부르지 않는다.
- 단정: 정확한 바이트, 행 수, 남은 행의 ID와 셀, 새 행의 새 ID와 셀, 독립 재파싱, undo·redo 복원.

`generated_param_operations_preserve_untouched_pairs_and_reparse`:
- 셀: 최대 6쌍이고, 빈 셀과 `-`, CSV 인용 유무, 값 인용 유무, `,;=`가 든 값을 섞는다.
- 편집: 추가·제거·키 바꾸기·값 바꾸기.
- 기대값: 쌍 표기로부터 정확한 셀 원문을 만든다.
- 단정: 쌍의 순서와 키·값, 다른 쌍의 원래 바이트, ID 벡터, 재파싱, undo·redo.

r1 리뷰에서 "속성 시험에 없다"고 한 행 조작과 Params 추가·제거·키 바꾸기가 이제 들어 있다. 512사례는 고정 seed다. 사례 사이에 이력을 쌓지 않고 입력도 작다(메모리 지시에 맞는다).

## 수용 기준 대조

r1에서 확인된 기준(1~3, 6, 7, 9~15, 18~21)은 바뀐 코드에서도 그대로다. gate와 기존 시험을 유지했다. 이 회차의 대상:

- 4: 확인됨. 위 두 속성 시험이 행 조작 네 가지와 Params 네 가지의 지역성을 임의 입력으로 확인한다.
- 5: 확인됨. 미확정 목적지에는 성공을 돌려주지 않는다. 보통 위치의 다시 읽기는 속성 시험과 `#` 계약 시험이 확인한다.
- 8: 확인됨. 새 속성 시험의 모든 적용과 undo·redo 뒤에 `assert_reparsed`를 부른다.
- 16: 확인됨. 행 하나 전체와 다음 행 앞부분에 걸친 삭제가 시험으로 고정됐다(M10이 걸림).
- 17: 확인됨.
  - 열린 인용 구역의 원본과 목적지(Before·End, 데이터·주석·빈 줄처럼 보이는 줄, 끝 줄바꿈 없는 미종결 인용)가 구분되는 오류로 거절된다.
  - 문서, revision, undo·redo가 그대로다. 묶음의 앞선 성공 명령도 되돌아간다.
  - 원문 `Replace`로는 수리된다. 확정된 앞 구역의 행 조작은 계속 된다.
- 18: 확인됨. 접점 6.2·6.5·7절이 새 오류와 검사 대상, 원자성, 속성 시험 범위를 적었다.
- 읽기 쪽 공개 표면: 변경 없음. 편집 쪽 `EditError`에 변형 하나(`UnresolvedRowBoundary`)가 더해졌다(제안 중인 접점).

## 결함

없음(이 회차에서 새로 찾은 것).

## 이전 결함의 상태

- F1 [주요]: 해결. 재현 12가지가 모두 거절되고 문서가 그대로다. N1·N2 변이가 시험에 걸린다.
- F2 [경미]: 해결. M01·M02·M10이 새 시험에 걸린다.
- 수용 기준 4(r1에서 부분 확인): 해결. 위 "수용 기준 4·8의 속성 시험 읽기" 참고.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **r1에서 돌리지 못한 변이 M15~M25(M20 제외).** r1 리뷰 때 시스템 메모리 부족으로 중지된 실행의 나머지다. 매니저가 다시 돌려도 되는지 사용자에게 여쭌 상태이고 답이 아직 없어 돌리지 않았다.
  - 대상: InsertRow의 Params 표기 검사, Params 결과 재검사, 복제 목적지 검사, SetCell 줄바꿈 거절, 인용된 Params 셀의 `""`, InsertRow의 줄바꿈, 끝 줄바꿈 없는 행의 이동·복제, InsertParam의 중간 위치, 새 ID 시작값, DeleteRow와 앞 줄바꿈.
  - 위 속성 시험들을 읽어 보면 정확한 바이트·순서·ID를 단정하므로 이들 대부분을 잡을 구조다. 그러나 실행으로 확인한 것은 아니다.
  - 이번에 돌린 것은 위 표의 5개뿐이다. r2 수정 주장을 직접 확인하는 데 필요한 것만 골랐다.
- **판단을 매니저에게 넘기는 관찰(결함으로 세지 않음).** 새 경계 검사는 `LineKind::Unresolved` 전부와 셀 해석 오류 전부를 "행 경계 미확정"으로 다룬다. 그래서 행 경계가 물리적으로 분명한 두 경우에도 그 줄과 맞닿은 행 조작이 막힌다.
  - 공백만 있는 줄(`WhitespaceOnlyLine`): 그 줄로 끝나는 파일에서는 폼으로 끝에 행을 넣을 수 없다. 그 줄을 폼으로 지울 수도 없다.
  - 다중 줄이 아닌 인용 위치 오류(`CsvQuotePlacement`): 그 행을 폼으로 지울 수 없다.
  - 오류 이름(`UnresolvedRowBoundary`)은 경계가 미확정이라고 말하지만, 실제로 미확정인 것은 그 줄의 분류나 셀이다.
  - 접점 6.5절이 이 동작을 그대로 적었고("물리 행이 `LineKind::Unresolved`이거나 CSV 셀 경계를 읽을 수 없으면"), 원문 Replace로는 언제든 고칠 수 있다. 수용 기준 17("확정된 경우에만 되고")의 문언에도 맞으므로 결함으로 세지 않았다.
  - 화면에서 이 거절을 어떻게 보일지는 M2(슬롯 카드)와 원문 뷰 작업에서 정할 일이다.
- **편집 비용.** 1만 행 셀 편집 중앙값은 약 20 ms다. 수정 전달이 보류했고 이번에 다시 재지 않았다. r1 리뷰의 재현값은 r1 리뷰 파일에 있다.
- **revision이 Editor마다 0부터 세는 점.** 수정 전달이 보류했다. 모델 계층 접점에서 다룬다.
- **실제 hilbench가 이 인용·줄바꿈 표기를 받는지.** HC-146·HC-150은 연동 미검증 가정이다.

## gate 출력

main f500e12 위의 시험 병합(01:05:54~01:06:40). main 사본 `D:\hbstudio\tools\gate.ps1`, `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T006-doc-edit\brief.md -ChangeBase f500e124d00cd05dbe70aa7bd84f78de38db9672`.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T006-doc-edit\brief.md; change-base=f500e124d00cd05dbe70aa7bd84f78de38db9672
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.91s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.65s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.66s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
[gate] START dependencies
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험이 0개인 크레이트의 줄과 명령 줄은 뺐다.)

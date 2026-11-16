# T006 r1 리뷰
- task: T006-doc-edit | round: 1 | reviewed_commit: 52b62741980fde368d1cf48ef8f87e038d82df81
- main_at_review: 2c5d32eb4a8becd8111332e6464b71b891648bd6 | merge_tree: da33ba87903897c4da6deb6a8b49c4f2a623d75f
- gate_on_merge: PASS | verdict: 수정 필요

## 수행한 검증

### 시험 병합과 gate (`reviewer.md` 3절)

- review worktree 상태가 깨끗한 것(`status --porcelain` 빈 출력)을 확인했다(00:16:03).
- `switch --detach 2c5d32e`, `merge --no-ff --no-edit 52b6274`로 시험 병합했다. 충돌은 없고, 병합 결과 트리는 `da33ba87903897c4da6deb6a8b49c4f2a623d75f`다.
- `diff --stat 2c5d32e...52b6274`: 8개 파일이고 모두 수정 가능 경로 안이다.
  - `crates/hbs_doc/{examples/measure_edit.rs, src/csv.rs, src/edit.rs, src/lib.rs, tests/edit_contract.rs, tests/edit_properties.rs, tests/read_contract.rs}`
  - `docs/interfaces/hbs_doc.md`

  `Cargo.toml`, `Cargo.lock`, `fixtures.rs`, `tests/properties.rs`는 바뀌지 않았다.
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase 2c5d32e…`로 두 번 돌렸고, 두 번 다 PASS다.
  - 1회차: 00:16:10~00:16:49
  - 2회차: 00:32:55~00:33:43
  - 시험 수: 계약 12, 속성 4(18.5 s), 읽기 속성 5, 읽기 계약 32, doctest 2
- 2회차를 돌린 이유: 매니저의 알림에 따르면 00:16~00:19에 다른 리뷰어 세션의 T007 변이 시험 반복이 이 worktree에서 돌았다. 1회차가 그 시간과 겹친다. 2회차 결과를 판정에 쓴다. 출력은 맨 아래에 있다.

### 구현을 읽기 전에 문서에서 계산한 기대값

| 입력 | 문서가 말하는 결과 | 근거 |
|---|---|---|
| Description에 `a,b`, `say "x"` | 그 셀만 큰따옴표로 감싸고, 안의 `"`는 `""`로 쓴다. 다시 읽으면 넣은 값 | HC-146 |
| 셀 값에 줄바꿈 | 표기 미정이므로 거절 | HC-146 미정(여러 줄 셀) |
| Params 값 `echo a; echo b` | `command="echo a; echo b"`, CSV 셀은 `"command=""echo a; echo b"""` | 문서 02 §2 L35-37, HC-150 |
| Params 값의 `"`, `'`, 주변 공백 | 거절 | HC-150 미정 |
| 키가 빈 쌍, `=`가 없는 쌍 | 오류 | 문서 02 §2 L43 |
| `key=`로 비우기와 쌍 없애기 | 서로 다른 결과 | 문서 02 §2 L44 |
| 같은 키 반복, 대소문자만 다른 키(ß/SS 포함)를 만드는 편집 | 거절 | HC-150 미정 |
| TC# 셀 값이 (앞 공백 뒤) `#`로 시작 | 인용하지 않으면 그 줄이 주석이 되어 행이 사라진다 | 문서 02 §1 L27, HC-022 |
| 열린 인용 뒤의 줄 | 여러 줄 셀의 일부일 수 있어 행 경계가 미확정이다. 그 자리에 폼으로 행을 두는 편집은 위치를 추측하는 것이다 | HC-146 미정, 지시서 수용 기준 17 |
| 행 이동·복제·추가 | TC#, Sequence를 바꾸지 않는다 | 문서 01 §4, HC-027 |

구현과 대조한 결과, 마지막에서 두 번째 행(열린 인용 뒤의 줄)을 뺀 모든 행에서 구현이 기대값과 같다. 다른 것은 F1이다.

### 소스 읽기

- 읽기 쪽 공개 표면(`model.rs`, `params.rs`, `csv.rs`, `lib.rs`의 `pub` 항목)을 2c5d32e와 52b6274 사이에서 대조했다. 더해진 것은 `pub use edit::*`와 `Document::same_content` 둘뿐이고, 바뀌거나 빠진 것은 없다.
- `Document::row(id)`의 내부 구현이 색인 방식으로 바뀌었다. 기존 읽기 시험 37개(계약 32, 속성 5)가 그대로 통과한다.
- `edit.rs`의 모든 변경은 원문 치환(`replace`)을 거친다. 치환한 뒤에는 `Document::from_text`로 다시 읽고 행 ID만 붙인다. 구조에서 CSV를 다시 조립하는 곳은 없다(I1).
- 테스트 밖에 `unwrap`·`expect`·`dbg!`·`todo!`가 없다. 외부 입력(Span, RowId, 쌍 인덱스)은 모두 검사한 뒤 쓴다.
- 번호를 스스로 바꾸는 코드는 없다.
- `Editor`는 `Clone`이 아니다. revision은 Editor 안에서만 증가하고, 실패하거나 아무것도 바꾸지 않는 묶음에서는 그대로다.

### 찔러 본 입력 (review worktree의 임시 시험 파일. 지금은 지웠다)

| # | 입력 | 관찰 |
|---|---|---|
| P1 | `1,1,Fake,,0,ok` / `2,1,Fake,"open` 뒤에 `InsertRow{at: End}` | `Ok(changed)`. 새 줄은 `Unresolved(QuotedLineBreak)`이고 Description 셀을 읽을 수 없다(`None`) → F1 |
| P2 | 같은 문서에서 첫 행을 `DuplicateRow`/`MoveRow{at: End}` | 둘 다 `Ok(changed)`. 복제본과 옮긴 행이 `Unresolved(QuotedLineBreak)`가 된다 → F1 |
| P3 | `1,1,…,a` / `2,1,…,b` / `3,1,Fake,"open`에서 3행을 `MoveRow{Before(1행)}` | `Ok(changed)`. 건드리지 않은 1·2행이 `Data`에서 `Unresolved(QuotedLineBreak)`로 바뀐다 → F1 |
| P3b, P9 | 열린 인용 행을 `DuplicateRow{End}`, `DeleteRow` | 둘 다 `Ok(changed)` → F1 |
| P4 | `SetCell(Tc)`·`InsertRow` 첫 값이 `#x`, `  #x`, `\t#x`, `\u{3000}#x`, `\u{a0}#x` | 모두 인용되어 데이터 행으로 남는다. 다시 읽은 구조가 처음 읽은 것과 같다(정상) |
| P5 | 인용된 셀의 유일한 쌍 제거, `-` 셀에 쌍 추가, Description `-` | `""`(Params 입력은 Empty)가 된다. `k=v`로 바뀐다. `-`는 `DashAsEmpty`로 읽힌다(HC-148대로) |
| P6 | 쌍 값 `a,b`, `a=b`, `x;y`, 빈 값, `0`, `false`, `-`, `#`, `\u{3000}x` | 앞의 것들은 기대대로 인용되고 다시 읽힌다. 마지막 것은 `SurroundingWhitespace`로 거절된다 |
| P6k | `SS`가 있을 때 키를 `ß`로 바꾸거나 `left`로 바꾸기 | `ParamKeyCase`, `DuplicateParamKey`로 거절되고 문서는 그대로다 |
| P8 | 편집 → undo → 새 편집 | revision이 0→1→2→3이고 redo가 비워진다. 버려진 가지의 새 행 ID(2)는 다시 쓰이지 않는다(새 행은 3) |
| P9b | 원문 편집으로 1행 전체와 2행의 첫 바이트를 함께 삭제 | 2행이 ID를 유지한다(6.4절 3번대로). 다만 시험으로 고정되어 있지 않다 → F2 |

### TS-1: 구현을 틀리게 바꾸면 시험이 실패하는가

`edit.rs`를 한 번에 한 곳씩 바꾸고 `cargo test --locked -p hbs_doc --no-fail-fast`를 돌린 뒤 되돌렸다. 25개를 준비했다. **M14까지 돌았을 때 Claude Code가 시스템 메모리 부족으로 그 실행을 중지시켰다.** M15~M25(M20 제외)는 돌리지 못했다(아래 "확인하지 못한 것"). 중지될 때 남은 M15 변이는 `git checkout`으로 되돌렸고, 트리 해시가 병합 결과 트리와 같은 것을 확인했다.

| 변이 | 결과 |
|---|---|
| M01 `SetCell(Tc)`에서 `#`로 시작하는 값을 인용하지 않음 | **살아남음** → F2 |
| M02 `InsertRow` 첫 값의 `#`를 인용하지 않음 | **살아남음** → F2 |
| M03 건드리지 않은 행을 옮겨진 범위로 대응시키지 않음 | 걸림(시험 7개) |
| M04 새 편집 뒤에 redo를 비우지 않음 | 걸림 |
| M05 undo가 현재 revision을 다시 씀 | 걸림(시험 2개) |
| M06 쉼표가 든 CSV 값을 인용하지 않음 | 걸림 |
| M07 `;`, `=`가 든 Params 값을 인용하지 않음 | 걸림(시험 3개) |
| M08 Params 주변 공백 검사를 지움 | 살아남음. 등가 변이다: 다시 읽은 결과의 검사(`param_change`)가 같은 사유로 거절한다 |
| M09 마지막 쌍을 지울 때 앞의 `;`를 남김 | 걸림 |
| M10 행 전체 삭제의 ID가 다음 행에 넘어가지 않게 하는 조건을 지움 | **살아남음** → F2 |
| M11 MoveRow의 명시적 ID 대응을 끔 | 걸림(시험 3개) |
| M12 변경 판정에서 ID 순서를 무시 | 걸림 |
| M13 EOF 경계 줄바꿈을 넣지 않음 | 걸림 |
| M14 같은 값 SetCell의 무변경 판정을 지움 | 살아남음. 등가 변이다: 다시 인용한 바이트가 원래와 같아 `replace`가 무변경을 돌려준다 |
| M20 (수용 기준 21) `case_candidate_key`를 `key.to_lowercase()`로 | 걸림. 따로 한 번 돌렸다: `read_contract.rs:535`에서 `left: Value(()) right: Unresolved(ParamKeyCase)` |

### 측정 재현 (수용 기준 20, 통과 기준 아님)

`cargo run --release --locked -p hbs_doc --example measure_edit`를 00:33:52~00:33:58에 세 번 돌렸다. 매니저가 말한 겹친 시간대 밖이다.

| 회 | 편집 min / 중앙 / max (ms) | undo min / 중앙 / max (µs) |
|---|---|---|
| 1 | 17.48 / 19.42 / 24.84 | 0.1 / 0.2 / 0.4 |
| 2 | 17.72 / 21.49 / 28.45 | 0.1 / 0.2 / 0.6 |
| 3 | 19.58 / 20.97 / 28.98 | 0.1 / 0.2 / 0.5 |

보고서 값(18.01 / 20.17 / 30.47 ms)과 같은 범위다. 이때 시스템은 메모리가 부족한 상태였다(위 변이 실행이 중지된 직후).

## 수용 기준 대조

1. 확인됨. 속성 시험이 임의 범위 치환을 독립 문자열 기대값과 대조한다.
2. 확인됨. 다섯 셀, Params의 값·키·추가·제거, 행 네 가지 조작이 모두 된다. P1~P3의 위치에서는 F1이다.
3. 확인됨. 묶음과 원자성을 확인했다. M04·M05가 걸렸고, 묶음 중간에 실패하면 원상으로 돌아가는 시험이 있다.
4. 부분 확인.
   - 원문, 셀, Params 값 편집은 속성 시험이 지역성을 확인한다. M06·M07이 걸렸다.
   - 행 조작(추가·삭제·복제·이동)과 Params의 추가·제거·키 바꾸기는 속성 시험에 없다. 고정 바이트 계약 시험만 있다. 이 계열의 변이(M15~M25)는 메모리 중지로 돌리지 못했다. 그래서 "어떤 편집이든 … 속성 테스트가 확인한다"를 이 계열에서는 확인하지 못했다.
5. 미충족(F1). 보통 위치에서는 확인됨(P4~P6). 열린 인용 뒤에 넣은 행은 값을 다시 읽을 수 없다(P1).
6. 확인됨. 큰따옴표가 든 Params 값과 줄바꿈이 든 셀 값은 사유별로 거절되고 문서는 그대로다.
7. 확인됨. 접점 6.2절에 규칙이 있다. M13이 걸렸다.
8. 확인됨. 편집마다 다시 읽어 ID만 붙이는 구조이고, 속성 시험 `assert_reparsed`가 확인한다. 다만 속성 시험에 들어 있는 편집 종류는 4번과 같은 범위다.
9. 확인됨. 원문 편집과 Description 편집이 섞인 임의 열에서, 모든 상태의 바이트와 ID 복원을 확인한다.
10. 확인됨. 한도는 없고, 그 사실과 메모리 비용이 6.3절에 있다. M04가 걸렸다.
11. 확인됨. M05가 걸렸고 P8도 맞다.
12. 확인됨. 되돌리면 revision은 다르고 내용은 같다(`same_content`).
13. 확인됨. 무변경 규칙은 6.3절에 있다. 기존의 불필요한 인용도 보존한다.
14. 확인됨. M03·M11이 걸렸다. 삭제·분기된 ID는 다시 쓰이지 않는다(P8).
15. 확인됨. 지운 행을 되돌리면 같은 ID다.
16. 부분 확인. 분할, 병합, 통째 교체, 행 전체 삭제, 행 앞 삽입은 시험으로 고정되어 있다. 6.4절 3번의 "앞부분만 삭제해 남은 행도 ID를 유지한다"는 행 하나 안의 경우만 고정되어 있다(F2).
17. 미충족(F1). 깨진 행과 모르는 헤더에서 원문 편집이 되고, 셀 편집이 거절되고, 수리한 행이 같은 ID로 돌아오는 것은 확인됨이다. 그러나 행 경계가 미확정인 위치와 행에 대한 행 조작이 거절되지 않는다.
18. 확인됨. 4.1 보장 표, 6.1~6.5절, 7절이 갱신되어 있다.
19. 확인됨. `Cargo.toml`과 `Cargo.lock`은 바뀌지 않았다. gate의 R1과 의존 방향이 PASS다.
20. 확인됨. 위 표와 같이 재현했다.
21. 확인됨. M20이 걸렸다.

## 결함

F1 [주요] 위치는 다음과 같다.
- `crates/hbs_doc/src/edit.rs:371-416`(`InsertRow`)
- `edit.rs:417-428`(`DeleteRow`)
- `edit.rs:429-478`(`DuplicateRow`/`MoveRow`, 복제 목적지 검사 468-476)
- `edit.rs:648-657`(이동 목적지 대응)
- 접점 설명 `docs/interfaces/hbs_doc.md` 6.5절의 "Move/Duplicate 결과 대상이 주석/헤더가 되어 …"

어긴 요구: 수용 기준 17("폼 편집은 대상 셀의 경계와 컬럼이 확정된 경우에만 되고 아니면 거절된다. 위치를 추측하지 않는다"), 수용 기준 5, HC-146(여러 줄 셀은 미정).

실패 방식: 열린 큰따옴표가 있는 줄과 그 뒤의 줄은 `Unresolved(QuotedLineBreak)`다. HC-146이 여러 줄 셀을 미정으로 두었으므로 그 구역의 행 경계는 확정되지 않았다. 이 구역에 대한 행 조작이 거절되지 않고 `Ok(changed: true)`로 적용된다. 재현 입력(헤더 `TC#,Sequence,Command,Params,WindowTime,Description` 아래):

- **목적지가 그 구역인 경우.** 본문 `1,1,Fake,,0,ok\n2,1,Fake,"open\n`
  - `InsertRow{at: End, values: ["3","1","Fake","k=1","0","inserted"], separator: Lf}`: 넣은 행이 `Unresolved(QuotedLineBreak)`가 된다. 넣은 Description을 다시 읽을 수 없다(`cell(Description) == None`).
  - 첫 행의 `DuplicateRow{at: End}`, `MoveRow{at: End}`: 복제본과 옮긴 행이 같은 상태가 된다. 옮긴 행은 ID를 유지하지만 셀을 읽을 수 없다.
- **옮기는 행이 그 구역의 행인 경우.** 본문 `1,1,Fake,,0,a\n2,1,Fake,,0,b\n3,1,Fake,"open\n`
  - 3행의 `MoveRow{at: Before(1행)}`: 건드리지 않은 1·2행이 `Data`에서 `Unresolved(QuotedLineBreak)`로 바뀐다.
  - 열린 인용 행의 `DuplicateRow`와 `DeleteRow`도 그대로 적용된다.

기대: 경계와 위치가 확정되지 않은 곳에서는 폼의 행 조작이 호출자가 구분할 수 있는 거절이 되고, 문서는 그대로다. 같은 원칙을 이미 따르는 곳이 있다. 열린 인용 안에서 주석처럼 보이는 줄로 옮기는 경우는 지금도 `RowUnavailableAtDestination`으로 거절된다(`tests/edit_contract.rs:508-533`, 주석 "an apparent comment in an open quote is not an established record"). 데이터 행처럼 보이는 줄의 경우만 빠져 있다. 원문 Replace는 이 구역에서도 계속 되어야 한다(수용 기준 17의 앞 문장).

F2 [경미] 시험이 고정하지 않는 동작이 세 곳 있다. 어긴 요구: `quality-rules.md` TS-1, 수용 기준 16.

- `crates/hbs_doc/src/edit.rs:263-268`과 `:387`: 첫 컬럼 값이 (앞 공백 뒤) `#`로 시작하면 인용하는 처리.
  - 실패 방식: 두 곳의 강제 인용을 지워도 시험 53개가 모두 통과한다(M01, M02).
  - 그렇게 바뀌면 `SetCell(Tc, "#x")`나 첫 값이 `#x`인 `InsertRow`는 그 줄을 주석으로 만든다(문서 02 §1 L27). 행이 구조에서 사라지는데 결과는 `Ok`다.
  - 지금 구현은 맞게 동작한다(P4). 접점 6.2절도 이 동작을 약속한다.
- `edit.rs:697-707`: 순수 삭제가 지운 행의 ID를 넘기지 않게 하는 조건.
  - 실패 방식: 이 조건을 지워도 모든 시험이 통과한다(M10).
  - 조건이 실제로 결과를 가르는 것은 삭제 범위가 행 하나 전체와 다음 행의 앞부분에 걸친 경우다. 예: 본문 `1,1,Fake,,0,a\n22,1,Fake,,0,b\n`에서 1행 전체와 `2` 한 바이트를 지우는 원문 편집. 지금은 남은 행이 ID를 유지한다(P9b. 6.4절 3번). 조건이 없으면 새 ID를 받는다. 이 입력에 시험이 없다.

## 이전 결함의 상태

1회차. T005 r2 리뷰의 F5는 수용 기준 21로 넘어왔고 해결됐다(M20이 걸림).

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **변이 M15~M25(M20 제외) 10개.** Claude Code가 시스템 메모리 부족으로 실행을 중지시켰고, 사용자 지시 없이 다시 돌리지 않았다. 대상은 다음과 같다. 행 조작과 Params 추가·제거 쪽 시험의 강도를 이 리뷰는 보증하지 않는다.
  - InsertRow의 Params 표기 검사
  - Params 결과 재검사(중복·대소문자 키)
  - 복제 목적지 검사
  - SetCell 줄바꿈 거절
  - 인용된 Params 셀의 `""` 처리
  - InsertRow가 호출자의 줄바꿈을 쓰는지
  - 끝 줄바꿈 없는 행의 이동·복제
  - InsertParam의 중간 위치
  - 새 ID 발급 시작값
  - DeleteRow가 앞 줄바꿈을 건드리는지
- **편집 비용.** 1만 행에서 셀 하나의 편집이 중앙값 약 20 ms다. 그리기 없이도 60 Hz 한 프레임(16.7 ms)을 넘는다. `requirements.md` 1.10 수용 기준(241행)의 "편집 한 번의 반영과 패널 그리기가 한 프레임 안"은 이 방식을 포그라운드에서 쓰면 1만 행에서 지켜지지 않는다. 지시서가 통과 기준이 아니라고 했으므로 결함으로 세지 않았다. 모델 계층 설계(PF-3) 전에 매니저가 알아야 할 수치다.
- **revision은 Editor마다 0부터 센다.** 파일을 다시 열어 새 Editor를 만들면 이전 Editor와 같은 revision 값이 다른 내용을 가리킬 수 있다. 접점은 세션 사이 비교를 호출자 규칙으로 금지했다(6.1절). I3의 "낡음" 판정을 맡는 쪽(`hbs_project`)이 세션 구분을 따로 가져야 한다. 이 작업의 수용 기준 11("한 문서에서")은 Editor 하나 기준으로 판정했다.
- **실제 hilbench가 이 인용·줄바꿈 표기를 그대로 받는지.** HC-146·HC-150은 연동 미검증 가정이다.
- **이력 메모리.** 한도가 없다는 사실은 문서에 있다. 큰 문서를 오래 편집할 때의 메모리 사용량은 재지 않았다.
- **다른 세션의 흔적.**
  - review worktree의 reflog에서, 00:10:06에 다른 세션이 이 worktree를 T007 커밋(7defa12)으로 옮긴 것을 확인했다. 그 전의 마지막 상태는 이 세션의 T004 r1 리뷰(5d85ebd)였다.
  - 이 세션은 00:16:03에 상태가 깨끗한 것을 확인하고 main으로 옮겼다.
  - `review\target\t007-mutations.log`(00:18)를 보면, 그쪽 반복 시험은 T007 대신 이 시험 병합 트리의 `hbs_doc` 시험을 다섯 번 돌렸고 다섯 번 모두 통과했다.
  - 이 세션의 gate 1회차(00:16:49 종료)의 경로 검사는 변경 8개만 보았다. 그 뒤에도 추적하지 않는 파일은 없었다. 그쪽 로그 두 개(`t007-mutations.log`, `t007-review-build.log`)는 `target\`에 남겨 두었다.

## gate 출력

2회차(00:32:55~00:33:43). main 사본 `D:\hbstudio\tools\gate.ps1`, `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T006-doc-edit\brief.md -ChangeBase 2c5d32eb4a8becd8111332e6464b71b891648bd6`.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T006-doc-edit\brief.md; change-base=2c5d32eb4a8becd8111332e6464b71b891648bd6
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbs_doc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_doc)
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\review\crates\hbs_plan)
    Checking hbs_debug v0.1.0 (D:\hbstudio-wt\review\crates\hbs_debug)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.75s
[gate] START tests
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.47s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.69s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-b1253316524e48118edeeb2fd561ee2d.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험 단계에서 시험이 0개인 크레이트의 줄은 뺐다. 전체 출력은 이 세션의 작업 폴더에 있다.)

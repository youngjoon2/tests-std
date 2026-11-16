# T018 r1 리뷰
- task: T018-doc-lookup-command-whitespace | round: 1 | reviewed_commit: 42b017df9c9b2f39b7edbd33e1a3832942074337
- main_at_review: 8a0a23ae3f22c13288a1ca6ac44a98d02231d8a9 | merge_tree: dceb46d9a134fc5d79ee2f14e702960fd33f9190
- gate_on_merge: PASS | verdict: PASS
- 이전 main e22c303 위 시험 병합(merge_tree 69a4e06fbafb813a91ebe5f28ff76c633b44dc80)에서도 gate PASS다. 아래의 소스 읽기와 변이는 그 트리에서 했다. e22c303→8a0a23a 사이(T014 병합과 문서 커밋)에 바뀐 20개 경로 가운데 `crates/hbs_doc`는 없다. 그래서 결과는 그대로다.
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`. 지시서 초안은 reviewer-hbstudio-2가 썼다)

## 수행한 검증

### 시험 병합과 gate

- 여유 commit 메모리는 13.5~13.7 GiB였다. 빌드와 시험 전마다 확인했다.
- 시험 병합:
  - review worktree가 깨끗한 것을 확인한 뒤 `switch --detach e22c303`, `merge --no-ff --no-edit 42b017d`를 했다. 충돌은 없다.
  - 병합 결과 트리는 `69a4e06fbafb813a91ebe5f28ff76c633b44dc80`이다.
  - 커밋은 하나이고, 부모는 지시서 base e22c303이다.
- `diff --stat e22c303...42b017d`: 7개 파일이고 모두 수정 가능 경로 안이다.
  - `crates/hbs_doc/{fixtures/command-names.csv, src/fixtures.rs, src/lib.rs, src/lookup.rs, tests/command_name_contract.rs, tests/lookup_contract.rs}`
  - `docs/interfaces/hbs_doc.md`
  - `Cargo.toml`과 `Cargo.lock`은 그대로다.
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase e22c303…`로 돌렸고 PASS다(03:05:55~03:06:37). 출력은 맨 아래에 있다.

### 구현을 읽기 전에 정한 기대

| 입력 | 기대 | 근거 |
|---|---|---|
| `1,1,Fake` + `1,1,Fake `, 참조 `(1,1,Fake)` | 완전한 "정확"이 아니다. 읽힌 부분은 1행의 정확, 2행은 명령 컬럼의 둘레 공백 | 기준 1·2, HC-191, 문서 02 §5 L84(HC-028) |
| 공백 행만 있는 슬롯 | 완전한 "슬롯까지"가 아니다. 읽힌 부분은 슬롯까지 | 기준 2 |
| `"Fake "`, ` Fake`, 탭, U+00A0, U+3000 | 모두 같은 결과다 | 기준 2 |
| 명령 없이 번호만으로 찾기 | 바뀌지 않는다. 공백 행도 그 슬롯의 행이다 | 기준 3, 9.3 규칙 3 |
| 번호가 다르다고 읽힌 행의 공백 명령 | 결과에 영향이 없다 | 기준 4 |
| 참조 `" WaitTime"` | 명령 컬럼 둘레 공백의 `UnresolvedReference` | 기준 5 |
| 공백 정의 | 번호와 같다 | 그 밖의 제약 |

번호의 기존 판별은 `value.trim() != value`다(`lib.rs`의 `integer_input`). Rust `str::trim`은 Unicode `White_Space` 글자를 지운다. 그래서 같은 정의라면 U+00A0과 U+3000이 들어가야 한다. 지시서가 "포함하지 않으면 멈추고 보고"라고 한 조건은 생기지 않는다.

### 소스 읽기

- **공백 판별**
  - `lib.rs`의 바뀐 곳은 기존 식 `value.trim() != value`를 `has_surrounding_whitespace`로 옮기고, `integer_input`이 그것을 부르게 한 것뿐이다. 번호 동작은 바뀌지 않는다.
  - `lookup.rs`의 `command_name`이 같은 함수를 부른다. 정의는 하나다.
- **이름 판독**
  - `Row::command_name()`은 명령 셀이 없으면 `Unavailable`을 준다. 셀이 있으면 `command_name(cell.input())`이다.
  - `command_name`의 결과:
    - 둘레 공백 → `Unresolved(SurroundingWhitespace)`
    - 빈 셀 → `Empty`
    - DashAsEmpty → `DashAsEmpty`
    - 미확정 → `Unresolved(reason)`
    - 나머지 → 원래 값을 그대로 빌려 준다
  - 값을 trim하거나 고쳐 쓰는 곳이 없다.
- **행 찾기**
  - 참조 명령은 `command_name(reference_input(..))`로 읽는다. 실패하면 행을 보기 전에 `UnresolvedReference`다.
  - 행 순회는 다음과 같다.
    - 번호가 다르다고 읽힌 행을 먼저 제외한다(기존과 같다).
    - 그다음 `row.command_name()`을 **직접** 부른다. 그래서 기준 11의 "같은 판단"은 구조로 보장된다.
    - `Err`는 그 행의 문제로 쌓여 Incomplete가 된다.
    - `Ok`이면서 슬롯을 알고 ASCII 대소문자 무시로 같으면 후보다.
  - 명령 없는 조회는 이 판독을 부르지 않는다.
- **바뀌지 않은 파일**: `csv.rs`, `diff.rs`, `edit.rs`, `model.rs`, `params.rs`. 셀 값, 진단, 행 비교와 적용의 경로는 그대로다(기준 7).
- **기존 시험의 수정**: `lookup_contract.rs`의 수정은 지정된 `" WaitTime"` 단정 한 곳이다. `Ok(SlotOnly)`가 명령 컬럼 둘레 공백의 `UnresolvedReference`로 바뀌었다. 다른 줄은 바뀌지 않았다(diff로 확인).
- **가정 목록**: `ROW_LOOKUP_ASSUMPTIONS`에 HC-191이 더해졌다.

### 시험 읽기

- `command_name_contract.rs`의 6개 시험이 기준 1~5, 7, 11을 각각 다룬다.
  - 문서 쪽: 공백 글자 11가지와, 정상 행이 있을 때/없을 때를 확인한다. 공백 글자에는 인용, 앞·뒤, 탭, U+00A0, U+3000, `Other `, 공백만 있는 셀이 든다.
  - 참조 쪽: Unicode `White_Space` 25글자를 앞·뒤에 붙여 TC, Sequence, 명령 세 컬럼에서 같은 이유가 나오는지 본다.
  - 공개 판독과 찾기의 일치: fixture의 모든 행으로 확인한다.
  - 셀·진단·비교·적용·undo의 보존도 확인한다.
- 입력은 모두 작은 고정 문자열이다.

### 변이 (한 번에 하나, `cargo test -p hbs_doc --test command_name_contract --test lookup_contract`)

| 변이 | 결과 |
|---|---|
| D1 이름 판독에서 둘레 공백 검사 빼기 | 걸림(5개 시험) |
| D2 이름 쪽만 ASCII 공백·탭으로 공백 정의를 좁히기 | 걸림(3개. U+00A0·U+3000 사례) |
| D3 찾기에서 공백 행을 "다른 이름"으로 조용히 넘기기(T012 F1의 원래 동작) | 걸림(4개) |
| D4 참조 이름의 둘레 공백 검사 빼기 | 걸림(`command_references_share_numeric_surrounding_whitespace_rules`) |
| D5 명령 없는 조회에서도 공백 행을 읽지 못함으로 넣기 | 걸림(`padded_commands_do_not_block_progress_or_other_slots`) |
| D6 번호가 다른 행이라도 이름을 읽지 못하면 제외하지 않기 | 걸림(같은 시험) |

변이마다 원래 바이트로 되돌렸고 worktree는 깨끗하다.

### 가정 대장과의 대조

main e22c303의 HC-191과 구현을 대조했다.
- **비교 대상**: HC-191은 "CSV 해석(HC-146) 뒤의 셀 값 전체"라고 적는다. 구현은 `cell.input()`의 해석된 값이다.
- **처리**: HC-191은 "둘레에 공백이 있는 값은 이름으로 견주지 않고 '읽지 못함'"이라고 적는다. 구현은 그 행을 후보도 제외도 아닌 Incomplete로 둔다.
- **공백의 정의**: HC-191은 "번호의 둘레 공백(HC-149)과 같다"고 적는다. 구현은 같은 함수다.
- **참조**: HC-191은 "참조로 온 이름도 같다"고 적는다. 구현은 `UnresolvedReference`다.
- **어긋남**: 없다. "틀렸을 때 영향" 칸의 "공백이 붙은 행이 있는 슬롯의 명령 찾기가 늘 불완전한 결과로 남는다"도 구현의 결과와 같다.

## 수용 기준 대조

1. 확인됨. 공백 행은 후보가 아니다. 읽지 못한 행 목록에 `Command / Unresolved(SurroundingWhitespace)`로 나온다. 빈 셀, `-`, 읽을 수 없는 셀과 이유가 다르다. D1·D3이 걸렸다.
2. 확인됨. 다섯 종류 표기와 공백만 있는 슬롯을 각각 시험한다. D2가 걸렸다.
3. 확인됨. D5가 걸렸다.
4. 확인됨. 번호가 다른 경우 넷을 시험한다. 다른 축이 `-`인 경우도 포함한다. D6이 걸렸다.
5. 확인됨. 바뀐 기존 기대값은 지정된 한 곳이다. 보고서 "접점" 절에 전과 후가 있다. D4가 걸렸다.
6. 확인됨. 기존 7개 시험 파일(77개)이 그 한 곳 말고는 기대값 수정 없이 gate에서 통과한다. 보고서 표의 파일 이름과 개수가 diff와 맞는다.
7. 확인됨. 읽기·비교·편집 소스가 바뀌지 않았고, 공백 입력의 셀 값·진단·diff·apply·undo를 시험한다.
8. 확인됨. HC-191이 코드 주석, `ROW_LOOKUP_ASSUMPTIONS`(시험이 확인), 설명 문서에 있다.
9. 확인됨.
   - 9.2: 공백 규칙, 정의(번호와 같은 함수, Unicode `White_Space`), 참조 규칙, `Row::command_name()`. "이름을 trim하지 않으며"는 새 문장으로 바뀌었다.
   - 9.3: 규칙 3에 "명령 셀의 둘레 공백"이 들어갔다.
   - 9.4: 두 가지 금지 사항이 들어갔다.
   - 머리의 상태 줄: T018이 확정 동작의 변경 제안이라고 적었다.
10. 확인됨. gate의 R1이 PASS다. 매니페스트는 그대로다.
11. 확인됨. 찾기가 공개 판독을 직접 부르고, 시험이 fixture 전 행에서 둘의 일치를 본다. 셀 값과 진단은 그대로다.

## 결함

없음.

## 이전 결함의 상태

1회차.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **hilbench가 명령 셀의 둘레 공백을 지우는지와 공백의 범위**(Q-44): 문서에 없고 이 PC에 hilbench가 없다. 이 규칙은 HC-191에 기대며 연동 미검증이다.
- **지시서가 범위 밖으로 둔 것**:
  - 이름 안쪽의 공백
  - 보이지 않는 글자. 예: U+200B, U+FEFF. `White_Space`가 아니어서 다른 이름으로 견준다.
  - 명령 지식 쪽 이름의 공백
  - `hbs_plan`의 분류가 이 판독을 쓰는 일(다음 작업)
- **판단을 매니저에게 넘기는 관찰(결함으로 세지 않음)**:
  - 이 규칙은 어떤 공백 해석으로도 요청 이름과 같아질 수 없는 행에도 적용된다. 예: 참조 `Fake`에 대한 셀 `Other `.
  - 그런 행이 있는 슬롯의 이름 찾기도 늘 Incomplete가 된다.
  - 지시서 기준 1의 글자 그대로이고 HC-191의 "틀렸을 때 영향"이 예상한 결과다.
  - 불완전한 결과가 화면에서 얼마나 자주 보일지는 다음 작업들(결과·오류의 원본 행 찾기)에서 볼 일이다.
- **main이 움직인 경우**: T014 병합 등으로 main이 바뀌면 이 시험 병합과 gate는 다시 해야 한다.

## gate 출력

main 8a0a23a 위 시험 병합(merge_tree dceb46d9…)에서 main 사본 `D:\hbstudio\tools\gate.ps1`을 돌렸다. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T018-doc-lookup-command-whitespace\brief.md -ChangeBase 8a0a23ae3f22c13288a1ca6ac44a98d02231d8a9`이고, 시간은 03:10:24~03:11:28이다. e22c303 위의 실행(03:05:55~03:06:37)도 PASS였다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T018-doc-lookup-command-whitespace\brief.md; change-base=8a0a23ae3f22c13288a1ca6ac44a98d02231d8a9
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.51s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.45s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.01s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
[gate] START dependencies
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험이 0개인 크레이트의 줄과 명령 줄은 뺐다.)

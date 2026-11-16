# T012 r1 리뷰
- task: T012-doc-diff-lookup | round: 1 | reviewed_commit: 7892b6b87b2baf0bf7d33012346ac011e81cdcbe
- main_at_review: f79d4d3357612d1112d30866fc7346a34175dc79 | merge_tree: ee59406ae340ec92ae15ce4fa594598742f8fa73 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (결함 1건 [경미])
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 지시서 초안은 reviewer-hbstudio-1이 썼다)

## 수행한 검증

1. **문서와 지시서에서 세운 기대**
   - `interfaces.md` 4.1과 수용 기준 2: 비교 결과를 전부 적용하면 대상본과 바이트가 같다. 아무것도 적용하지 않으면 기준본 그대로다.
   - 수용 기준 4와 I1: 줄바꿈, 공백, 인용, BOM, 끝 줄바꿈 가운데 어느 하나만 달라도 변경으로 나온다.
   - 수용 기준 11(매니저 결정): 슬롯이 있고 그 이름의 행이 없으면 "슬롯까지"다. 슬롯이 없으면 "없음"이다.
   - 수용 기준 12: 문서 02 §1 L9~L11의 두 행에서 `1,1,ExpectCanRx`는 2행이고 정확이다. `crates/hbs_doc/fixtures/doc02-csv.csv`는 문서의 세 줄과 바이트가 같다.
   - 문서 02 §5 L84, HC-028: 같은 슬롯에 같은 명령이 반복되면 TC/Sequence/이름으로 하나를 고를 수 없다.
   - HC-149: 번호의 둘레 공백, 0, 앞자리 0, 부호, 빈 값은 값으로 읽지 않는다. 참조도 같은 규칙을 따른다.
2. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `f79d4d3357612d1112d30866fc7346a34175dc79`(매니저가 알린 값과 같다).
   - 기준 확인: `merge-base --is-ancestor 28473f8 7892b6b` → 참.
   - 2~4단계: `switch --detach f79d4d3` → `merge --no-ff --no-edit 7892b6b` 충돌 없음. 시험 병합 커밋은 `426edb986944af6d000c485b2fd49ace589f0b99`, `HEAD^{tree}`는 `ee59406ae340ec92ae15ce4fa594598742f8fa73`이다.
   - 5단계: 여유 commit 13.9 GiB를 확인했다. 같은 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 실행하고, 이어서 main의 `tools\gate.ps1 -Tree $wt -Brief …\T012-doc-diff-lookup\brief.md -ChangeBase f79d4d3…`를 돌렸다 → PASS(아래 "gate 출력").
   - 6단계: `git diff --stat f79d4d3...7892b6b` → 13개 파일. 모두 `crates/hbs_doc/**`와 `docs/interfaces/hbs_doc.md`다. `Cargo.toml`과 `Cargo.lock`은 바뀌지 않았다. gate의 Paths도 "13 changed paths authorized"다.
3. **코드 읽기** (diff 전체)
   - `src/diff.rs`
     - 비교 단위는 `line.span`(줄바꿈 포함, BOM 제외)의 원문이다.
     - BOM은 유무가 다를 때만 `part=Bom` 변경 하나가 된다. 쪽마다 범위는 `0..0` 또는 `0..3`이다. 항상 변경 목록의 0번이다.
     - 행 대응
       - 앞쪽 공통 행과 뒤쪽 공통 행을 먼저 잇는다.
       - 가운데 기준 행이 하나면 대상에서 처음 같은 행과 잇는다.
       - 그 밖에는 Hirschberg로 나눈다. 점수가 같으면 가장 작은 대상 분할점을 고른다(`score > best`).
     - 변경 구간은 연속한 일치 쌍 사이의 빈틈 전체다. 그래서 두 행 변경 구간 사이에는 언제나 같은 행이 하나 이상 있다.
     - 메모리
       - 점수 벡터 둘(`b.len()+1`개의 usize)은 `let split = {…}` 블록이 끝날 때 해제된다. 재귀 전이다.
       - 재귀는 기준 쪽을 반으로 나누므로 깊이가 log n이다.
       - `n*m` 표나 탐색 경로는 없다.
     - `selected_patches`는 바이트 비교(`document.source() != self.base`)를 먼저 한다. 빈 선택도 마찬가지다. 그다음 정렬한 선택에서 범위 밖과 중복을 거절한다.
   - `src/edit.rs`
     - `apply`의 이력 공개 부분을 `publish`로 옮겼다. 옮기기 전(main)과 줄 단위로 대조했고 내용이 같다.
     - `apply_diff`는 기존 `replace`에 패치를 한꺼번에 넘긴다. `replace`의 정렬은 `sort_by_key`(안정 정렬)다. 그래서 같은 위치 `0..0`에 BOM 추가와 첫 행 앞 추가가 함께 선택되어도 BOM(0번)이 먼저 들어간다(설명 문서 8.2의 "항상 BOM 다음 행 순서").
   - `src/lookup.rs`
     - 참조의 `""`와 `"-"`를 문서 셀(`Cell::input`)과 같은 `Empty`와 `Unresolved(DashIdentity)`로 바꾼다. 그 뒤 문서와 같은 `integer_input`으로 읽는다.
     - 행마다 읽힌 번호 하나라도 요청과 다르면 그 행을 뺀다. 나머지 가운데 번호를 읽지 못한 행은 모두 `unresolved`에 들어간다.
     - 헤더가 없거나 모르는 헤더, 열 수가 다른 행, 열린 인용 뒤의 행은 `read_row`가 TC를 `Unresolved`로 둔다. 그래서 모두 `Incomplete`로 드러난다.
     - 명령 비교는 `eq_ignore_ascii_case`뿐이다. trim하지 않고 alias도 넓히지 않는다.
   - `src/lib.rs`: 기존 `integer`의 숫자 읽기 부분을 `integer_input`으로 옮겼다. 그 밖의 표면은 바뀌지 않았다. 새 모듈 둘을 공개로 다시 내보냈다(re-export). `model.rs`와 `csv.rs`는 바뀌지 않았다. `Uncertainty`와 `Assumption`에 새 variant가 없다.
   - `fixtures::ALL`에 비교 fixture 둘이 더해졌다. main과 T013 커밋(`d0f556e`)에서 `fixtures::ALL`을 쓰는 곳은 `hbs_doc` 안뿐이다.
4. **시험 읽기**
   - `diff_properties.rs`의 기대값은 독립 오라클로 계산한다.
     - 기대 바이트는 기준 원문 조각과 대상 조각을 이어 붙여 만든다.
     - 반복 행 시험은 작은 2차원 LCS 표로 유지된 행 수를 확인한다. 시험 안에서만 쓰고 12행까지다.
     - 고정 seed, 사례당 새 Editor, 입력 30조각 이하다.
   - 생성기는 `\u{feff}`, CR, LF, CRLF, 열린 인용, 헤더, 주석을 섞는다.
   - 선택하지 않은 행의 ID는 옮겨진 범위에 행이 남아 있으면 같은 ID인지 확인한다. 행이 사라진 경우(주석으로 다시 읽힘 등)는 `assert_reparsed`가 따로 확인한다.
   - 기존 시험 파일은 바뀌지 않았다(diff에 없다).
5. **변이 시험.** 시험 병합 트리에서 하나씩 바꿨다. 매번 `cargo test --locked -p hbs_doc`를 돌렸다. 찾기 쪽 다섯 개는 `--test lookup_contract --test diff_contract`만 돌렸다. 그 뒤 `git checkout`으로 되돌렸다. 변이마다 여유 commit을 확인했고 13.7~13.9 GiB였다. 이 크레이트만 빌드했다.

   | 변이 | 바꾼 것 | 결과 |
   |---|---|---|
   | tie_largest_split | 동점이면 가장 큰 대상 분할점(`>=`) | 잡힘: `duplicate_ties_and_moves_have_deterministic_raw_line_policy` |
   | compare_without_ending | 기준 쪽을 줄바꿈을 뺀 `content`로 비교 | 잡힘: contract 3개 |
   | single_line_never_matches | 가운데 한 행을 잇지 않음(LCS 최대가 아님) | 잡힘: `duplicate_line_lcs_is_maximal_and_each_subset_is_local` |
   | no_base_guard | 기준 바이트 검사를 끔 | 잡힘: `rejected_selection_or_changed_base_does_not_touch_history` |
   | first_candidate | 후보가 둘 이상이어도 첫 후보로 정확 | 잡힘: `shared_proposal_fixture_…` |
   | drop_unknown_identity_rows | 번호를 읽지 못한 행을 조용히 뺌 | 잡힘: lookup 2개 |
   | unicode_fold | `to_lowercase`로 Unicode 대소문자 무시 | 잡힘: `ascii_only_names_and_literal_aliases_without_normalization` |
   | slot_without_name_is_notfound | 슬롯은 있고 이름이 없을 때 없음 | 잡힘: lookup 2개 |
   | reference_dash_differs | 참조의 `-`를 `DashAsEmpty`로 | 잡힘: `reference_and_document_numbers_share_all_reading_rules` |

   끝난 뒤 `git status --porcelain`은 비어 있다.
6. **최악 경우의 비교 측정** (메모리 주장 확인)
   - 개발자의 측정은 세 행만 바뀐 경우다. 이 경우 앞뒤 공통 행 제거 덕분에 비교에 유리하다.
   - 그래서 시험 병합 트리의 `examples/measure_diff.rs`를 잠시 고쳤다. 모든 데이터 행의 Description을 같은 길이의 다른 글자(`fake` → `faKe`)로 바꿨다. 그 뒤 `cargo run --release --locked -p hbs_doc --example measure_diff`를 한 번 돌리고 되돌렸다. 시작 전 여유 commit은 14 GiB였다.

   | 데이터 행 | 구간 | 비교 최소/중앙/최대 (ms) | 적용 중앙 (ms) | 비교 추가 live heap 최고치 | 비교 최대 단일 할당 |
   |---|---|---|---|---|---|
   | 5,000 | 1 | 68.2 / 71.3 / 75.8 | 7.5 | 998,402 B | 240,000 B |
   | 10,000 | 1 | 292.2 / 298.2 / 326.1 | 14.8 | 1,998,404 B | 480,000 B |

   - 행이 두 배가 될 때 추가 heap은 2.00배다. 행 수에 비례하고 곱에 비례하지 않는다.
   - 최대 단일 할당 480,000 B는 `DiffLine` 1만 개다.
   - 시간은 4.2배로 행 수의 제곱에 가깝다. 이것은 보고서와 설명 문서 8.4의 "최악 비교 시간 O(n*m), PF-3에 따라 백그라운드"와 맞는다. 통과 기준은 아니다.
7. **공백이 붙은 명령 셀 확인.** 시험 병합 트리에 임시 시험 파일(`tests/zz_review_probe.rs`)을 만들어 한 번 돌렸다. 결과를 확인한 뒤 지웠다. 결과는 결함 F1에 적었다.
8. **HC-188 위치 칸.** main의 가정 대장 254행에 이미 `hbs_doc(외부 참조의 행 찾기. T012 지시서의 매니저 결정)`이 있다.

## 수용 기준 대조

| # | 결과 | 근거 |
|---|---|---|
| 1 | 확인됨 | `separate_insert_delete_modify_…`: 종류, 양쪽 물리 행, 원문을 확인한다. 반복 행 속성 시험은 바뀌지 않은 행이 LCS 길이만큼 남는지 독립 표로 확인한다. 변이 single_line_never_matches를 잡는다 |
| 2 | 확인됨 | `arbitrary_small_documents_…`가 전체 선택이 대상과 같고 빈 선택이 기준과 같은지 확인한다(256회, 고정 seed). 변이 compare_without_ending을 잡는다 |
| 3 | 확인됨 | 같은 속성 시험의 임의 부분 집합을 독립 오라클로 확인한다. 맞닿은 변경이 한 구간이라는 것과 BOM이 독립이라는 것은 설명 문서 8.2에 있다 |
| 4 | 확인됨 | `byte_only_differences_bom_and_eof_…`: LF/CRLF, 공백, 인용, 끝 줄바꿈, CR/LF, BOM 추가·삭제가 모두 변경 하나로 나온다 |
| 5 | 확인됨 | `adjacent_changes_…`(떨어진 1/1, 9/8로 바뀐 행의 양쪽 슬롯), `non_slot_and_unresolved_lines_…`(헤더, 주석, 빈 행, 번호 미확정, 열린 인용이 모두 슬롯 없음) |
| 6 | 확인됨 | `duplicate_ties_and_moves_…`가 설명 문서 8.2의 세 예를 그대로 고정한다. 이동은 따로 구분하지 않고 삭제+추가다. 변이 tie_largest_split을 잡는다 |
| 7 | 확인됨 | 원문 치환이므로 열린 인용, 모르는 헤더, 깨진 행에도 적용된다(`non_slot_…`, 공용 fixture 전체 시험) |
| 8 | 확인됨 | `selected_changes_publish_once_…`: 첫 영향 행은 ID를 잇고 나머지는 새 ID, 고르지 않은 행은 ID가 그대로다. undo 한 번과 폼 편집과 같은 이력, `assert_reparsed`의 독립 재파싱 비교도 확인한다 |
| 9 | 확인됨 | `rejected_selection_or_changed_base_…`: 빈 선택을 포함해 `BaseMismatch`, `UnknownChange`, `DuplicateChange`이고 snapshot 포인터, revision, undo/redo가 그대로다. 변이 no_base_guard를 잡는다 |
| 10 | 확인됨 | `doc02_example_…`: 명령이 없으면 슬롯까지(행 둘)이고 번호가 다르면 없음이다 |
| 11 | 확인됨 | 정확, 모호(후보 모두), 슬롯까지(이름 불일치), 없음(슬롯 없음)을 고정한다. 변이 first_candidate와 slot_without_name_is_notfound를 잡는다. 공백이 붙은 이름은 결함 F1 |
| 12 | 확인됨 | 문서 02 예시는 정확이고 행 2다. 떨어진 반복은 후보 둘이다(`all_duplicate_candidates_…`, 공용 fixture) |
| 13 | 확인됨 | `ÄFake`와 `ÄfAKE`는 같고 `äfake`, `e\u{301}`은 다르다. Wait와 WaitTime은 양방향으로 넓히지 않는다. HC-188은 코드 주석, 상수, 설명 문서 9.2에 드러난다. 변이 unicode_fold를 잡는다 |
| 14 | 확인됨 | 빈 값, `-`, 앞자리 0, 비숫자, 깨진 행, 열린 인용 뒤, 모르는 헤더, 빈·`-` 명령이 모두 `Incomplete`이고 행과 사유가 나온다. 변이 drop_unknown_identity_rows를 잡는다 |
| 15 | 확인됨 | 13가지 표기 × 두 열에서 문서 쪽 사유와 참조 쪽 사유가 같다. 함수가 하나다. 변이 reference_dash_differs를 잡는다 |
| 16 | 확인됨 | 설명 문서 1절의 보장 표, 8절, 9절, 7절의 fixture. "호출자가 가정하면 안 되는 것"은 9.4에 있다. 이름의 둘레 공백에 관한 문장은 결함 F1 |
| 17 | 확인됨 | gate PASS. 일반 의존 0개(gate Architecture). 기존 시험 59개와 doctest 2개가 기대값을 바꾸지 않고 통과한다 |
| 18 | 확인됨 | 보고서의 측정(조건, 방법, 구간 수)과 메모리 확인 방법. 리뷰어가 최악 경우를 더 쟀다(수행한 검증 6) |

지시서의 그 밖의 제약도 지켰다.
- 순수 계층이고 외부 의존이 없다.
- 확정 표면에는 더하기만 했다.
- 측정 밖의 큰 입력 시험이 없다.
- 외부 입력으로 panic하지 않는다. `selected_patches`의 슬라이싱은 내부에서 만든 행 경계만 쓰고, 기준 바이트가 같을 때만 실행된다.

## 결함

### F1 [경미] 둘레 공백이 있는 명령 셀을 다른 이름으로 단정해 "정확"을 낸다

- 위치: `crates/hbs_doc/src/lookup.rs:111~119`, `docs/interfaces/hbs_doc.md` 9.2 셋째 항목과 9.4
- 결함
  - 찾기는 명령 셀의 값을 글자 그대로(ASCII 대소문자만 무시) 견준다.
  - 그래서 `Fake `, `"Fake "`, ` Fake`처럼 둘레 공백이 있는 셀은 `Fake`와 다른 명령으로 단정된다. 그 행은 후보에서 빠지고 `unresolved`에도 들어가지 않는다.
  - hilbench가 명령 셀의 둘레 공백을 어떻게 읽는지는 문서 01~05에 없다. 가정 대장에도 없다. HC-188은 대소문자만 정한다.
  - 같은 미정을 번호 쪽은 `SurroundingWhitespace`로 미확정으로 둔다(HC-149). 명령 쪽에는 같은 처리가 없다.
  - 그런데 보고서는 "새 hilbench 가정 제안 없음"이라고 적었다. `ROW_LOOKUP_ASSUMPTIONS`와 설명 문서 9.4에도 이 의존이 없다.
- 실패 방식: 리뷰어의 임시 시험에서 관측한 것이다.
  - 문서 `TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,0,a\n1,1,Fake ,,0,b\n`에서 참조 `(1, 1, Fake)`의 결과는 `Ok(Exact { slot: 1/1, row: RowId(1) })`이다. 진단은 0개다.
  - 두 번째 행이 `"Fake "`나 ` Fake`여도 결과가 같다.
  - hilbench가 셀의 둘레 공백을 지우고 읽는다면 두 행은 같은 슬롯의 같은 명령이다. 그러면 문서 02 §5 L84에 따라 이 참조로는 하나를 고를 수 없다. 그런데도 화면은 1행을 "정확"으로 보이고, 2행에서 난 결과나 오류를 1행에 붙인다.
  - 반대로 문서에 공백이 붙은 행만 있으면 결과는 `SlotOnly`다. 이쪽은 덜 단정하는 방향이라 해가 없다.
- [경미]로 본 이유
  - 같은 슬롯에서 같은 이름이 반복되고, 그중 하나에만 둘레 공백이 있어야 생긴다.
  - 그 밖의 모든 경우는 이 리뷰의 시험과 변이로 확인했다.

## 이전 결함의 상태

없음(첫 회차).

## 지시서의 문제

- 수용 기준 13은 이름 비교의 대소문자 범위(HC-188)만 정했다. 이름의 둘레 공백은 지시서, 문서, 가정 대장 어디에도 없다. F1은 그 빈칸에서 생겼다.
- `hbs_catalog`의 확정 접점도 trim하지 않는다(설명 문서 `hbs_catalog.md` 74행). 그러나 거기서는 모르는 명령이 될 뿐이라 덜 단정하는 방향의 결과가 나온다. 찾기에서는 같은 규칙이 "정확"이라는 단정으로 이어진다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 hilbench 결과 CSV, 진행 JSON, 검사 오류의 값으로 찾기 | 이 PC에 설치본이 없다. 모든 결과는 연동 미검증이다 |
| 개발자 측정(세 구간)의 재현 | 리뷰어는 최악 경우만 쟀다(수행한 검증 6). 개발자의 수치는 같은 예제의 출력 원문으로 보고서에 있다 |
| BOM 추가와 첫 행 앞 추가를 함께 고르는 경우의 시험 | 계약 시험은 BOM+첫 행 변경(Modify)까지만 고정한다. 속성 시험이 그 경우를 만들었는지는 확인하지 않았다. 순서는 코드 읽기로 확인했다(수행한 검증 3, `edit.rs`) |
| 적용의 ID 대응 시간이 구간 수가 많을 때 어떻게 되는지 | 설명 문서 8.4가 "행 수 × 선택 구간 수 순회"라고 적었다. 구간이 수천 개인 경우는 재지 않았다 |
| 슬롯 단위 묶음과 수락 | 지시서 범위 밖이다(모델과 화면) |

## gate 출력

main f79d4d3의 `tools\gate.ps1`을 review-2의 시험 병합 트리(426edb9)에 돌린 출력이다. 리뷰어가 호출한 결과는 `target\t012-gate.log`에 저장했다. 아래는 그 원문에서 `[gate]` 줄, 명령 줄, 시험 줄을 골라 낸 것이다(컴파일 진행 줄, 빈 줄, unittests 실행 줄은 뺐다). 시작 전 여유 commit은 13.9 GiB였고 exit 0이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 28473f8fda3d4fde854f15802d6d945af45efd8c HEAD
> git merge-base --is-ancestor f79d4d3357612d1112d30866fc7346a34175dc79 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T012-doc-diff-lookup\brief.md; change-base=f79d4d3357612d1112d30866fc7346a34175dc79
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review-2\target
     Running tests\contract.rs (target\debug\deps\contract-b41212476718b0b3.exe)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\evidence.rs (target\debug\deps\evidence-dc1792ce3120c352.exe)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-6a9a5e3029b57313.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s
     Running tests\diff_contract.rs (target\debug\deps\diff_contract-c94315d74be0d5c4.exe)
test duplicate_ties_and_moves_have_deterministic_raw_line_policy ... ok
test separate_insert_delete_modify_and_keep_equal_lines_out ... ok
test rejected_selection_or_changed_base_does_not_touch_history ... ok
test adjacent_changes_are_one_indivisible_hunk_with_both_slots ... ok
test non_slot_and_unresolved_lines_remain_diffable ... ok
test byte_only_differences_bom_and_eof_are_visible_and_independent ... ok
test shared_proposal_fixture_has_two_independent_changes_and_ambiguous_lookup ... ok
test selected_changes_publish_once_preserve_ids_and_share_form_history ... ok
test shared_fixtures_roundtrip_diff_and_one_undo ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\diff_properties.rs (target\debug\deps\diff_properties-93352fca0e9b9920.exe)
test duplicate_line_lcs_is_maximal_and_each_subset_is_local ... ok
test arbitrary_small_documents_all_none_subset_and_reparse ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
     Running tests\edit_contract.rs (target\debug\deps\edit_contract-e7eb1523deab5497.exe)
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\edit_properties.rs (target\debug\deps\edit_properties-110fb4cf1cee5acf.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.21s
     Running tests\lookup_contract.rs (target\debug\deps\lookup_contract-a5ab7a55ba2d5fc7.exe)
test all_duplicate_candidates_even_separated_and_different_other_cells ... ok
test ascii_only_names_and_literal_aliases_without_normalization ... ok
test doc02_example_exact_command_and_progress_slot_only ... ok
test unreadable_command_blocks_command_lookup_but_not_slot_lookup ... ok
test unresolved_regions_and_unknown_headers_are_explicit_and_comments_are_not_candidates ... ok
test uncertain_identities_block_exact_absence_and_slot_completeness ... ok
test reference_and_document_numbers_share_all_reading_rules ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-319adc42f018591c.exe)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.39s
     Running tests\read_contract.rs (target\debug\deps\read_contract-fc2016313fd1156c.exe)
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_catalog
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
   Doc-tests hbs_doc
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-00cef45334e84bd6a32e23564a94fc54.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

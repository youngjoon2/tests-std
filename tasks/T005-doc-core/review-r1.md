# T005 r1 리뷰
- task: T005-doc-core | round: 1 | reviewed_commit: 4e0f999c8c79529b78cdc87b5addf1e67fe123aa
- main_at_review: f975369037eb57ef831725fa5c1d29002d7a7366 | merge_tree: 15d16d4d44ba799ca158a5d4efc786051807c933
- gate_on_merge: PASS | verdict: 수정 필요

## 수행한 검증

### 0~4단계: 시험 병합

- review worktree `git status --porcelain` 출력 없음.
- main = f975369(메시지와 같다). 커밋 4e0f999의 부모는 지시서 base e10b0e7이다. `task/T005-doc-core` = 4e0f999.
- `git switch --detach f975369` 뒤 `git merge --no-ff --no-edit 4e0f999`: 충돌 없음. 병합 커밋 0b22330(버리는 커밋), `HEAD^{tree}` = 15d16d4d44ba799ca158a5d4efc786051807c933.
- `git diff --stat f975369...4e0f999`: 22개 파일. `Cargo.lock`, `crates/hbs_doc/**`(Cargo.toml, src 5개, tests 2개, examples 1개, fixtures 11개), `docs/interfaces/hbs_doc.md`. 모두 지시서의 수정 가능 경로 안이다. 보호 경로 변경(`crates/hbs_doc/Cargo.toml`, `Cargo.lock`, `docs/interfaces/hbs_doc.md`)은 모두 허용 목록에 있다. 루트 `Cargo.toml`은 바뀌지 않았다.

### 5단계: gate (main의 사본)

```
Set-Location D:\hbstudio-wt\review; D:\hbstudio\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio\tools\gate.ps1 -Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T005-doc-core\brief.md -ChangeBase f975369037eb57ef831725fa5c1d29002d7a7366
```

종료 코드 0. 정책 파일은 main 쪽 `D:\hbstudio\deny.toml`이 쓰였다. 외부 패키지 16개를 라이선스와 출처로 검사했고 `licenses ok, sources ok`다. 실행 뒤 임시 metadata 파일은 남지 않았다. 출력은 맨 아래에 있다. 이 작업은 gate나 정책 파일을 고치지 않으므로 후보 사본은 돌리지 않았다.

### 문서에서 미리 계산한 기대값 (구현을 읽기 전)

근거는 문서 02(L행), assumed-contract HC-146~HC-150, `interfaces.md` 4.1이다.

| # | 입력 | 기대 | 근거 | 구현 |
|---|---|---|---|---|
| E1 | 문서 02 L9~L11 | 헤더 1, TC 1(1), 슬롯 1(1), 데이터 행 2 | 02 §1 L9-11, L23 | 맞음 |
| E2 | 문서 02 L51~L54 | TC 1, 슬롯 (1,1) 행 2, (1,2) 행 1 | 02 §3 L51-54 | 맞음 |
| E3 | 떨어진 같은 TC#/Seq | 한 슬롯(가정), 파일·첫 등장 순서, 정렬 없음 | HC-149 | 맞음 |
| E4 | 셀 `"command=""echo a; echo b"""` | 원문 그대로, 푼 값 `command="echo a; echo b"` | L36, HC-146 | 맞음 |
| E5 | 위 Params | `command` → `echo a; echo b` | L35-37, L41, HC-150 | 맞음 |
| E6 | `a=b=c` | 키 a, 값 `b=c` | L42 | 맞음 |
| E7 | `=x`, `foo` | 각각 오류 진단, 이웃 쌍 유지, 원문 불변 | L43 | 맞음 |
| E8 | 키 없음·`k=`·`k=0`·`k=false`·빈 셀·`-` | 서로 다른 상태. `-`는 Params·WindowTime·Description에서만 빈 값(가정), TC#·Seq·Command에서는 미확정 | L44, L30, HC-148 | 맞음 |
| E9 | TC#/Seq `1` | 1(가정) | HC-149 | 맞음 |
| E10 | TC#/Seq `0`, `-1`, `01`, 빈 셀 | 미확정(**0도 HC-149의 미정**) | HC-149 | 맞음(`ZeroIdentity` 등) |
| E11 | TC# `+1`, ` 1`, `1.0`, 오버플로 | 정수로 확정하지 않음, panic 없음 | HC-149, ER-5 | 값으로 읽지 않음. 다만 ` 1`은 Error(F3) |
| E12 | WindowTime `300`, `0` | 300, 0 | 지시서 12 | 맞음 |
| E13 | WindowTime 빈 셀 | "빈 셀", 0 아님 | 지시서 12 | 맞음 |
| E14 | WindowTime `-1`, `1.5`, `+3`, ` 3`, `3ms`, 큰 수 | 미확정, panic 없음 | 지시서 12 | 맞음 |
| E15 | `#…`, 앞 공백 뒤 `#` | 데이터 아님, 원문과 위치 조회 | L27 | 맞음 |
| E16 | 빈 행 | 데이터 아님 | L27 | 맞음 |
| E17 | 공백만 있는 행, `,,,,,` | 문서가 정의하지 않음 | — | 공백 행은 Error(F3), `,,,,,`은 번호 미확정 |
| E18 | 인용 안 줄바꿈, 작은따옴표, 키·값 공백, 끝 `;`·빈 쌍, 같은 키 반복, 인용 안 `"`, **키 대소문자** | 판정하지 않고 미확정 | HC-146, HC-150 | 대부분 맞음. 키 대소문자는 F1, 인용 줄바꿈은 F2 |
| E19~E21 | `Timeout` / `WindowTime`+`Timeout` / `WaitTime` | legacy 시간 컬럼·의미 미확정 / 오류 / 시간 컬럼 아님 | L28-29, 14.4 | 맞음 |
| E22 | 헤더 대소문자·순서·모자람·남음·없음 | 고치지 않고 진단 | HC-147 | 맞음 |
| E23~E24 | 비 UTF-8 / 아무 UTF-8 | 구분 가능한 오류 / 바이트 동일, panic 없음 | 4.1, I1, ER-5 | 맞음 |
| E25 | 같은 내용 행 둘 | 행 ID가 다름, 파생 아님, 직렬화에 없음 | L84, I2 | 맞음 |

### 7단계: 찔러 보기

임시 통합 테스트 `crates/hbs_doc/tests/zz_review_probe.rs`를 만들어 공개 API만으로 실행했다. 커밋하지 않았고 리뷰 뒤 지웠다. 위 표의 결과와 아래 결함은 그 출력에서 옮겼다. 그 밖의 관찰:

- 헤더 첫 셀을 인용한 `"TC#",Sequence,…`은 `#`이 인용 안에 있어 `HashInsideQuotes`이고, 그래서 헤더로 인식되지 않는다(`MissingHeader`). 그 아래 모든 행은 `HeaderUnavailable`이다.
- 헤더 뒤 빈 컬럼(`…,Description,`), `Description `(뒤 공백), 헤더가 두 번, 헤더 앞 데이터: 모두 고치지 않고 진단만 하며 원문을 보존한다.
- Params 처리:
  - `a=x"y`, `"a=b"=c`, `msg=don't;t=5`, `cmd="echo 'a'";t=5`는 미확정이다. 뒤쪽 키 조회도 `Missing`이 아니라 `Unresolved`다.
  - `a=;b=""`은 둘 다 Empty다.
  - `a="0"`은 ZeroLiteral, `False`·`FALSE`는 Text다.
  - `=1;a=2;a=3`은 MissingKey 오류이고, a는 Ambiguous(2)다.
- 단독 CR 구분 행은 물리 행으로 나뉘고 `LoneCarriageReturn` 미확정 진단이 붙는다. 그 행들은 슬롯에 들어간다.
- 앞 공백 판정은 탭과 U+3000(전각 공백)도 공백으로 본다(`\t#…`, `　#…` → Comment). 줄 중간의 U+FEFF 뒤 `#`는 데이터 행이다.

### TS-1: 구현을 틀리게 바꿨을 때 테스트가 실패하는가

review worktree의 `crates/hbs_doc/src`를 하나씩 바꾸고 `cargo test --locked -p hbs_doc --no-fail-fast`를 돌린 뒤 매번 `git checkout`으로 되돌렸다. **19개 모두 테스트가 실패했다(살아남은 것 없음).**

| 변이 | 실패한 테스트(일부) |
|---|---|
| 직렬화에서 CRLF→LF | every_shared_fixture_roundtrips, mixed_endings_…, 속성 2개, doctest |
| Params를 마지막 `=`로 나눔 | params_first_equal_and_quoted_delimiters 외 |
| CSV `""`를 풀지 않음 | quoted_csv_values_decode_without_normalization 외 4 |
| `-`를 그냥 Empty로 | all_six_input_states_remain_distinct, window_time_… |
| TC를 번호순 정렬 | nonadjacent_slots_and_test_cases_keep_first_occurrence_order |
| TC# `0` 허용 / `0`·앞자리 0 허용 | identity_notations_with_undefined_meaning_are_unresolved |
| 주석을 첫 글자 `#`만으로 | comments_and_empty_document_…, exact_bom_crlf_and_comment_positions |
| 중복 키를 미확정으로 두지 않음 | duplicate_keys_… |
| 빈 WindowTime → 0 | all_six_input_states_…, window_time_… |
| 모든 행이 같은 RowId | ids_are_unique_…, 속성 3개 |
| Timeout 의미 미확정 표시 제거 | timeout_is_recognized_but_its_meaning_is_not_assumed |
| 헤더를 대소문자 무시로 연결 | noncanonical_headers_are_diagnosed_without_positional_guessing |
| 인용 안 `;`로 쌍 분리 | params_first_equal_… 외 2 |
| 열린 인용 뒤 모호성 제거 / 인용 안 `#` 무시 | quoted_line_break_and_hash_do_not_gain_unverified_semantics |
| `false`를 Text로 | all_six_input_states_… 외 2 |
| 끝 `;` 허용 | undefined_params_forms_remain_unresolved |
| 키 없는 쌍을 오류로 안 함 | invalid_pairs_leave_valid_neighbors_and_source_locations 외 |

테스트의 기대값은 문서 절·HC ID 주석과 함께 손으로 적혀 있다. 속성 테스트의 기대값은 생성기에서 온다(구현 출력 복사가 아니다, TS-5).

### 의존성

- `Cargo.lock`에 외부 16개가 추가됐다: autocfg, bitflags, cfg-if, chacha20, core_detect, cpufeatures, getrandom, libc, num-traits, proptest 1.12.0, r-efi 6.0.0, rand, rand_core, rand_xorshift, regex-syntax, unarray. 모두 crates.io 출처다.
- `cargo tree --locked -p hbs_doc -e normal`의 출력은 `hbs_doc` 한 줄이다. dev 의존은 proptest(`=1.12.0`, `default-features = false`, `features = ["std"]`) 하나다.
- `src/`와 `examples/`에 `proptest` 문자열이 0건이다.
- r-efi 6.0.0은 `MIT OR Apache-2.0 OR LGPL-2.1-or-later`(OR)이고 gate가 통과시켰다.
- T001 리뷰에서 "확인하지 못한 것"으로 남긴 "실제 의존으로 도는 출처 검사"가 이번에 처음 돌았다. crates.io 출처가 정책에서 `sources ok`로 통과했다.

### 측정 재현

`cargo run --release --locked -p hbs_doc --example measure`(review worktree, CPU 부하 표본 30%): `parse_us min=11020 median=12386 max=16470`, `serialize_copy_us min=75 median=89 max=127`. 보고서(중앙값 11.469ms / 0.090ms)와 같은 규모다.

## 수용 기준 대조

1. 확인됨. 속성 테스트 2개(임의 UTF-8, CSV 모양)와 변이(CRLF 정규화)로 확인했다.
2. 확인됨. 임의 바이트 속성 테스트가 표준 UTF-8 검증과 결과를 대조한다. 오류는 `ParseError::InvalidUtf8{valid_up_to, error_len}`이다.
3. 확인됨. fixture 11개 모두 round-trip한다. BOM, CR·LF 개수, 끝 문자를 파서와 무관하게 검사한다(TS-8).
4. 확인됨. E1, E2.
5. 확인됨. E3. 정렬 변이가 잡혔다.
6. 확인됨. 주석(앞 공백 포함)과 빈 행은 데이터가 아니고 위치가 조회된다. 다만 열린 인용 뒤의 주석·빈 행 분류는 F2에 있다.
7. 확인됨. 부족·초과 열, 비정수 번호, 미종결 인용 행이 원문·진단으로 남고 슬롯에 들어가지 않는다. Params 오류 행은 슬롯 안에 남는다.
8. 확인됨. E4.
9. 확인됨. E5.
10. 확인됨. E6, E7.
11. 확인됨. E8.
12. 확인됨. E9~E14. HC-149가 미정으로 둔 `0`도 미확정이다.
13. **미충족.** 작은따옴표, 공백, 끝 `;`·빈 쌍, 같은 키 반복, 앞자리 0·음수 번호는 미확정이다. 그러나 다음 둘은 판정한다.
    - HC-150의 미정인 키 대소문자를 확정한다(F1).
    - 목록에 명시된 "인용 안의 줄바꿈"에 Error 판정과 확정적 행 분류가 붙는다(F2).
14. 확인됨. E19~E21.
15. 확인됨. E22와 추가 변형. 순서만 바뀐 헤더도 슬롯 조회를 끄는 정책과 그 이유가 설명 문서 4절에 있다.
16. 확인됨. E25. RowId 변이가 잡혔다. 순서 공개에 관한 관찰은 F4에 있다.
17. 확인됨. 4.1 항목별 상태, 호출자가 가정하면 안 되는 것, 표현 선택 이유, 편집 쪽 받침, 가정·미확정 목록(HC ID)이 있다. 다만 2절의 한 문장이 동작과 어긋난다(F1).
18. 확인됨. `hbs_doc::fixtures::ALL`(include_bytes, 파일 IO 없음)과 공개 API만 쓰는 doctest·통합 테스트가 있다.
19. 확인됨. 일반 의존 0, main의 gate PASS.
20. 확인됨. 보고서에 방법과 수치가 있고 재현 값도 같은 규모다.

## 결함

F1 [주요] crates/hbs_doc/src/params.rs:39-53(`Params::lookup`), :126-145(중복 키 판정), 이를 고정한 테스트 tests/read_contract.rs:498-510, docs/interfaces/hbs_doc.md:48. 어긴 요구: 수용 기준 13 첫 문장("가정 목록이 미정:으로 둔 입력은 판정하지 않고 미확정으로 드러낸다"), 지시서 제약 "미정은 판정하지 않는다", HC-150의 미정("키 대소문자", "같은 키 반복"), 설명 문서 자신의 문장("문법 미확정 때문에 키의 부재를 확정할 수 없으면 Missing을 반환하지 않는다").
   실패 방식:
   - Params `Key=one;key=two`(CSV 셀은 인용으로 감쌈)의 관찰: `params.input = Value(())`이고 진단이 0건이다. `lookup("Key")` = Unique(one), `lookup("key")` = Unique(two), `lookup("KEY")` = **Missing**이다.
   - Params `WaitTime=100`만 있을 때 `lookup("waitTime")` = **Missing**이다.
   - 기대: 대소문자만 다른 키가 같은 키인지는 미정이다. 따라서 그런 키가 있을 때 해당 조회는 부재(Missing)나 유일(Unique)로 확정되지 않고, 미확정이 진단과 입력 상태로 드러나야 한다.
   영향: 문서 03 §3 L43(`waitTime` Params가 있으면 직접 대기값, 없으면 CSV WindowTime)을 계산하는 쪽이 `lookup("waitTime")`의 Missing을 믿으면, `WaitTime=100`이 있는 행을 "직접 대기 없음"으로 확정해 버린다. hilbench의 키 대소문자 처리에 따라 결과가 달라지는 곳이다.

F2 [주요] crates/hbs_doc/src/lib.rs:144-148(주석·빈 행 분류가 열린 인용의 모호성보다 먼저 확정됨), :385-397(행 열 수 불일치를 모호성과 관계없이 `Severity::Error`로 냄), csv.rs:111-116. 어긴 요구: 수용 기준 13(목록에 명시된 "인용 안의 줄바꿈"), HC-146 미정("인용 안의 줄바꿈(여러 줄 셀)과 `#`"), 설명 문서 5절 HC-146 행("판정하지 않는 것: 인용 내 줄바꿈·`#`").
   실패 방식: 입력(LF, 헤더는 문서 02 L9)
   ```
   1,1,F,"a=1
   # looks like comment

   b=2",0,d
   2,1,G,,0,d
   ```
   관찰:

   | 행 | 결과 |
   |---|---|
   | 2 | `Csv(QuotedLineBreak)` Unresolved와 **`ColumnCount{expected:6, actual:4}` Error** |
   | 3 | `LineKind::Comment`, 진단 없음 |
   | 4 | `LineKind::Blank`, 진단 없음 |
   | 5 | `CsvQuotePlacement`, `QuotedLineBreak`와 **`ColumnCount{6,3}` Error** |
   | 6 | `QuotedLineBreak` |

   기대: 인용이 줄을 넘는 경우 hilbench가 여러 줄 셀로 읽는지는 미정이다. 그 범위의 행에 형식 오류(Error)를 확정하지 않아야 한다. 범위 안의 `#` 행과 빈 행을 주석·빈 행으로 확정하지 않고 미확정으로 드러내야 한다. 여러 줄 셀이라면 2~5행은 열 6개인 레코드 하나이고 3행은 셀 내용이다.
   현재 테스트(`quoted_line_break_and_hash_do_not_gain_unverified_semantics`)는 QuotedLineBreak 진단이 있고 TC가 생기지 않는다는 것만 본다. Error 진단의 유무와 범위 안 행의 분류는 보지 않는다.

F3 [경미] crates/hbs_doc/src/lib.rs:470-485(`integer`), :144-148과 :385-397(공백만 있는 행). 어긴 요구: 정직성 규칙 3(모르는 것은 미확정), ER-2(진단의 심각도가 실제와 맞아야 한다).
   실패 방식: TC#가 ` 1` 또는 `1 `이면 `Integer{Tc, NonDecimalInteger}` **Error**이다. 공백만 있는 행 `   `는 데이터 행이 되고 `ColumnCount{6,1}` **Error**이다. 셀·번호 둘레의 공백과 공백만 있는 행이 "빈 행"인지는 문서 02와 HC-146·HC-149가 정하지 않았다. 원문은 보존되고 슬롯에도 들어가지 않는다. 다만 hilbench가 받아들일 수도 있는 입력에 "오류"라는 확정 판정이 붙는다. 설명 문서 3절 2번("공백만 있는 행을 빈 행으로 임의 변경하지 않는다")은 분류를 말할 뿐, Error로 판정하는 근거는 적지 않았다.

F4 [경미] crates/hbs_doc/src/model.rs:170(`RowId`가 `PartialOrd, Ord`를 공개), lib.rs:177(파일 순서대로 1부터 발급), docs/interfaces/hbs_doc.md:50. 어긴 요구: 지시서 수용 기준 17("호출자가 가정하면 안 되는 것"), `interfaces.md` 4.1(행 ID는 편집을 넘어 유지됨. 다음 작업).
   실패 방식: 지금은 RowId의 대소 순서가 파일의 행 순서와 같다. 설명 문서는 RowId를 "불투명"이라 하지만, 그 순서에 의미가 없다는 말은 없다. 호출자는 RowId로 정렬해 파일 순서를 얻는 코드를 쓸 수 있다. 행 이동 뒤에도 ID가 유지되는 편집 작업이 들어오면 그 가정이 깨진다.

## 이전 결함의 상태

없음(1회차).

## 지시서의 문제

없음.

참고(매니저 메모 5번, 가정 목록에 올리자는 두 행에 대한 의견):
- "UTF-8만 연다, BOM은 보존한다": 동의한다. 코드는 이미 `Assumption::Utf8Only`로 드러내고 ID가 없어 `contract_id()`가 None이다. 등록하면 그 ID가 코드에 반영되어야 17절(연동 미검증 표시)과 맞는다.
- "WindowTime은 ASCII 0~9만으로 된 셀만 정수로 읽는다": 동의한다. 다만 제안 행은 "앞자리 0"을 hilbench 쪽 미정으로 두면서, 코드는 `001`을 1로 읽는다(설명 문서 5절에 적혀 있음). 반면 TC#·Sequence의 앞자리 0은 미확정이다. 등록할 때 "앞자리 0도 10진으로 읽는다"를 가정 쪽 문장에 넣어야 행과 코드가 맞는다.

## 확인하지 못한 것과 이유

- 실제 hilbench가 같은 문법을 받는지: 이 PC에 없다. 모든 읽기는 HC-146~HC-150의 가정과 두 제안 가정 위에 있다(연동 미검증).
- 관찰(결함으로 세지 않음): 모든 필드를 인용하는 CSV 저장 설정으로 만든 파일은 헤더의 `"TC#"`에 `#`이 있다. 그래서 HC-146의 미정(인용 안 `#`)에 걸려 문서 전체의 구조 조회가 꺼진다. 미정을 판정하지 않는다는 지시서에는 맞는 동작이다. 다만 사용 빈도가 높을 수 있어 hilbench 질문(Q-18)의 우선순위를 판단할 자료로 적는다.
- "앞 공백"의 범위: 구현은 Unicode 공백(탭, U+3000 등)을 앞 공백으로 본다. 문서 02 L27은 범위를 정하지 않았고, 이번에는 결함으로 세지 않았다.
- 편집 쪽 보장(국소성, undo, revision, 편집을 넘는 행 ID, 행 비교, 외부 참조 찾기)은 이번 범위 밖이다. 설명 문서 6절의 방향은 읽었지만 검증한 것은 아니다.
- 1만 행 측정은 해석과 복사만이다. 파일 IO, 계획, 그리기를 포함한 100ms 목표는 측정하지 않았다.
- 실제 창, IME: 해당 없음.

## gate 출력

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
> git merge-base --is-ancestor e10b0e7a48157c6a78d3da78a9a0d714dac6dbcf HEAD
> git merge-base --is-ancestor f975369037eb57ef831725fa5c1d29002d7a7366 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T005-doc-core\brief.md; change-base=f975369037eb57ef831725fa5c1d29002d7a7366
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbs_doc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_doc)
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\review\crates\hbs_plan)
    Checking hbs_debug v0.1.0 (D:\hbstudio-wt\review\crates\hbs_debug)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.77s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review\target
   Compiling hbs_doc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_doc)
   Compiling hbs_plan v0.1.0 (D:\hbstudio-wt\review\crates\hbs_plan)
   Compiling hbs_debug v0.1.0 (D:\hbstudio-wt\review\crates\hbs_debug)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.65s
     Running unittests src\lib.rs (target\debug\deps\hbs_agent-ddb213f97c9c8b7c.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_catalog-919cee1b7e64148b.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_debug-15d62dd5c6cc0a47.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_doc-76ada85363dbea87.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\properties.rs (target\debug\deps\properties-319adc42f018591c.exe)

running 5 tests
test quoted_csv_values_decode_without_normalization ... ok
test arbitrary_bytes_never_panic_and_reject_exactly_non_utf8 ... ok
test arbitrary_utf8_is_lossless ... ok
test generated_records_have_expected_cells_params_and_grouping ... ok
test csv_shaped_utf8_is_lossless ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.53s

     Running tests\read_contract.rs (target\debug\deps\read_contract-fc2016313fd1156c.exe)

running 25 tests
test absent_header_does_not_consume_the_first_data_row ... ok
test comments_and_empty_document_are_preserved_without_data ... ok
test conflicting_time_columns_are_an_error_and_wait_time_is_not_a_column ... ok
test broken_rows_are_retained_without_invented_slot_membership ... ok
test all_six_input_states_remain_distinct ... ok
test document_02_section_1_structure_and_values ... ok
test document_02_section_3_context_structure ... ok
test duplicate_keys_do_not_choose_a_value_and_lookup_does_not_casefold ... ok
test exact_bom_crlf_and_comment_positions ... ok
test ids_are_unique_for_identical_and_broken_rows_and_not_serialized ... ok
test invalid_utf8_is_typed_and_no_replacement_character_is_inserted ... ok
test every_shared_fixture_roundtrips ... ok
test invalid_pairs_leave_valid_neighbors_and_source_locations ... ok
test identity_notations_with_undefined_meaning_are_unresolved ... ok
test mixed_endings_no_bom_and_no_final_newline ... ok
test nonadjacent_slots_and_test_cases_keep_first_occurrence_order ... ok
test noncanonical_headers_are_diagnosed_without_positional_guessing ... ok
test fixtures_reject_private_looking_values ... ok
test params_first_equal_and_quoted_delimiters ... ok
test quoted_line_break_and_hash_do_not_gain_unverified_semantics ... ok
test raw_cell_decoded_csv_and_params_are_three_distinct_views ... ok
test timeout_is_recognized_but_its_meaning_is_not_assumed ... ok
test unicode_params_diagnostics_point_into_original_quoted_csv ... ok
test undefined_params_forms_remain_unresolved ... ok
test window_time_is_only_a_digit_reading_not_an_execution_rule ... ok

test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-57c1a61d1fd0f79f.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-512f359aa4c9a9db.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_agent

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_catalog

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_debug

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_doc

running 1 test
test crates\hbs_doc\src\lib.rs - (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

all doctests ran in 2.08s; merged doctests compilation took 0.95s
   Doc-tests hbs_hilbench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_plan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_rpc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-cfea31b045994408a12f60c9a0773e74.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 22 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

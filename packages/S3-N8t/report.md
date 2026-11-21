# S3-N8t 보고
- rev: 14 | package: S3-N8t | status: done
- branch: pkg/S3-N8t | commit: e62783240ac47cc37fc6d1629e45b4c0f332933a | gate: PASS

## 변경 요약

### 본문

- **커밋.** `e62783240ac47cc37fc6d1629e45b4c0f332933a` (`S3-N8t: hbs_text 줄 비교의 본문(계약 13 넓힘): 사례 표 T1~T31, 독립 읽기와 견주는 속성 시험, 표지 없앰`). base `dd35e938f781a76926d53a79d47cad64d80e1fd6` 위의 커밋 하나다. 핵심 gate는 커밋 직전의 작업 트리에서 PASS였고, 그 트리를 그대로 커밋했다. 커밋 뒤 작업 트리는 깨끗하다.
- **한 일.**
  - `crates/hbs_text/src/compare.rs`: `compare_lines`의 본문을 넣었다(10.4~10.6절). `CompareError::NotInThisStage` 갈래를 없앴다. `CompareError`의 갈래는 `OverLimit` 하나다. 10.2절 표면의 나머지(시그니처, `LineLink`의 세 갈래, `OverLimit`의 필드, 파생 trait, `COMPARE_CELLS`)는 그대로다. `Display`와 `std::error::Error`는 더하지 않았다.
  - `crates/hbs_text/tests/skeleton/`을 지웠다. `tests/hbs_text.rs`에서 `mod skeleton;`을 떼고 `mod compare;`를 이었다.
  - 새 시험 모듈 `crates/hbs_text/tests/compare/`의 파일 넷.
    - `mod.rs`: 도우미 넷. 표의 답을 새 글의 id로 바꾸는 `wanted`, `links`, `contents`, 그리고 같은 바이트에 다른 id인 문서를 짓는 `with_fresh_ids`(버퍼에서 모두 지우고 다시 쓴다).
    - `cases.rs`: 사례 표, 한도, I1, I2, 버퍼에서 옮긴 줄, 바꾸지 않음.
    - `properties.rs`: 고정 씨앗의 속성 시험 셋.
    - `reading.rs`: 시험에만 있는 독립 읽기.
  - `crates/hbs_text/tests/surface/mod.rs`: 두 곳을 고쳤다.
    - `an_over_limit_answer_carries_the_two_middle_counts`의 `let … else { panic! }`을 `let`으로 바꾸었다. 기대값 `(2049, 2048)`은 그대로다. 아래 "계획과 달라진 곳"의 1이다.
    - 골격을 말하던 주석 두 곳을 고쳤다.
  - `docs/interfaces/hbs_text.md`: 판정 15절의 1이 허락한 세 종류만 고쳤다. 아래 "리드에게 요청"의 1에 자리를 적었다.
- **계획과 달라진 곳과 이유.**
  1. **surface 시험 한 줄.** `CompareError`의 갈래가 하나가 되자 `let CompareError::OverLimit { .. } = refused else { .. }`가 반박할 수 없는 꼴이 되었다. 그러면 `irrefutable_let_patterns` 경고가 나고, `-D warnings`에서 컴파일이 멈춘다. 그래서 같은 꼴의 `let`으로 바꾸었다.
     - 기대값과 필드 이름, 타입 확인은 그대로다.
     - 이제 이 시험은 둘째 갈래가 생겨도 컴파일에 실패한다(E0005). 변이 M19로 확인했다.
     - 수용 8의 "골격 모듈을 떼는 줄은 바꿔도 된다"와 같은 종류의 기계적 맞춤으로 읽었다.
  2. **설명 문서.** 지시서의 "문서" 절은 문서를 고치지 말고 요청으로 적으라고 했다. 띄우기 전의 결정(판정 15절의 1)이 그 글보다 앞서므로 결정을 따랐다. 거짓이 된 표지·단계 문장을 고쳤고, 구현이 정한 읽기(10.11절)와 시험 목록(10.9절)을 더했다. 계약의 규칙(10.3~10.8절의 뜻, 보장, 사례, 한도)은 한 글자도 바꾸지 않았다.
  3. **사례 표와 규칙 사이의 어긋남.** 찾지 못했다. T1~T31, I1, I2의 답이 모두 10.4~10.6절의 규칙으로 손으로 따른 답과 같다. 속성 시험(독립 읽기와의 견줌, 10.6절의 1~9)도 고정 씨앗의 768개 경우에서 어긋남이 없었다. 추측 금지의 1, 2에 해당하는 입력은 만나지 않았다.
- **주도 세션에 넘길 요청.** 아래 "리드에게 요청".

## 수용 기준별 근거

| 기준 | 근거(시험) |
|---|---|
| 1. 자기와의 비교, 같은 내용 열, I1, T17~T19 | `properties::a_text_compared_with_itself_links_each_line_to_its_own_place`: 임의의 글을 자기, 복제, 다른 id의 같은 바이트와 견준다(양쪽 방향). `cases::the_same_bytes_with_other_ids_link_to_the_ids_of_the_new_text`(I1, 어느 쪽을 옛 글로 두어도 답의 id는 새 글의 것). `cases::the_comparisons_of_the_contract_table`의 T1, T17, T18, T19와 T19를 뒤집은 행. `properties::small_texts_link_as_the_independent_reading_chooses` 끝의 두 단언: 줄바꿈, BOM, id를 달리 지은 같은 내용의 두 글은 서로 모두 `Same`이다 |
| 2. 임의의 UTF-8 글과 넣기, 지우기, `move_lines`(10.6절의 1~5) | `properties::a_text_and_its_edits_link_only_lines_of_the_same_content_in_order`. 글은 `support::text(40)`이다(CRLF, 홀로 있는 CR, BOM, 한글, 기본 평면 밖의 문자). 편집은 1~7개이고, 넣기, 지우기, `valid_call`로 고른 `move_lines`를 버퍼에서 한다. `check_guarantees`가 길이와 차례(1), 이은 줄의 내용 같음과 그 id를 가진 새 줄이 꼭 하나임(2), `Same`과 `Moved`가 번호로 갈림(3), id가 겹치지 않음(4), 차례(5)를 본다 |
| 3. 남지 않은 내용은 `Gone`, 넣은 줄에 잇지 않음, T1~T24와 I2, T8~T15의 고름 | 같은 `check_guarantees`의 7(두 속성 시험). `cases::the_comparisons_of_the_contract_table`(T1~T24). `cases::a_line_edited_inside_keeps_its_id_and_is_gone`(I2). 판정 16절대로 그 내용이 다른 글에 남지 않을 때만 단언한다. T9, T10은 표의 답으로 본다 |
| 4. 한도 | `cases::the_limit_rows_that_are_over_the_limit`(T26, T27, T29, T31: 답이 `Err(OverLimit { .. })` 하나이고 가운데의 두 수를 지닌다). `cases::the_limit_rows_that_are_answered_line_by_line`(T25: `Gone` 2048개, T28: 같음(1), `Gone` 2048개, 같음(2050), T30: 5000줄 모두 같음) |
| 5. 바꾸지 않음 | `cases::a_comparison_changes_neither_text_nor_the_buffer`: 걸음이 양쪽에 있는 버퍼의 두 스냅샷을 견준다. 그 뒤 두 글, `buffer == 복제`(스냅샷, 판, 되돌리기와 다시 하기 쪽 걸음, 다음 id), 판, `can_undo`/`can_redo`, 버퍼가 준 스냅샷의 `Arc` 동일성을 보고, 두 번 되돌려 복제와 같은 스냅샷을 지나는지 본다. 편집 속성 시험도 매 경우 `old == 앞의 복제`, `buffer == 앞의 복제`, `Arc::ptr_eq`를 본다 |
| 6. 독립 읽기와 견줌, 되풀이, panic 없음 | `properties::small_texts_link_as_the_independent_reading_chooses`. 일곱 줄까지의 작은 글이다(내용 여섯 가지: `a`, `b`, 빈 내용, `a `, `a\rb`, `a`+U+FEFF). 옛 글과 새 글을 두 가지로 짓는다(줄바꿈, BOM, id가 다르다). 네 짝마다 답이 `reading::read_links`(모든 공통 부분열을 늘어놓고 10.4절의 1, 2, (가)~(다)로 고른 답, 그 새 글의 id)와 같다. 이은 줄 수가 전체의 모든 공통 부분열 가운데 가장 긴 것의 길이와 같다. 두 번 부르면 같다. 세 속성 시험과 표의 모든 행이 panic 없이 지나간다 |
| 7. `.rs`에 `NotInThisStage` 없음, 갈래 하나, surface 통과 | `grep -rn NotInThisStage crates/hbs_text`는 빈 결과다(주석과 시험 포함). gate scans 단계의 표지 셈 37은 다른 크레이트의 것이다. `surface::an_over_limit_answer_carries_the_two_middle_counts`는 갈래가 하나일 때만 컴파일된다. `tests/surface/`의 다른 시험은 바꾸지 않았고 통과한다 |
| 8. 1·2단계 시험과 하류 | `hbs_text`의 기존 시험 97개(새 것 포함), 단위 시험 14개, doc 시험 2개가 통과한다. 핵심 gate가 `hbs_script`, `hbs_plan`(범위 파일의 `crate`)의 시험을 기대 그대로 돌려 PASS다. 기존 시험의 본문은 surface의 그 한 줄 말고 바꾸지 않았다 |
| 9. 시험마다 변이 하나, 핵심 gate | 아래 "시험과 그것이 잡는 변이". 핵심 gate PASS(아래 "gate 출력") |

### 시험과 그것이 잡는 변이 (TS-1)

변이는 `D:\hbstudio-wt\n3\target\mutants\run.ps1`이 `compare.rs`에 하나씩 넣었다. 시험을 돌린 뒤 원래 파일로 되돌렸다(되돌린 뒤 바이트가 같은 것도 확인했다). 18개 변이가 모두 하나 이상의 시험에서 실패했다.

| 시험 | 그것이 잡은 변이(이름: 바꾼 것) |
|---|---|
| `cases::the_comparisons_of_the_contract_table` | M1 (나)를 뺌(같음 점수 0): T14. M2 한 줄 안에서 마지막 새 줄을 먼저 고름: T15. M3 뒷부분 없음: T12. M8 쌍이 없는 옛 줄에서 걸음을 멈춤: T14. M9 앞부분 없음: T9. M7 단위를 줄바꿈까지 넣은 범위로: T17 |
| `cases::the_limit_rows_that_are_answered_line_by_line` | M4 한도를 `<`로(같으면 넘음): T25, T28 |
| `cases::the_limit_rows_that_are_over_the_limit` | M5 `old_lines`에 문서 전체 줄 수: T29. M10 한도 확인 없음: T26 |
| `cases::the_same_bytes_with_other_ids_link_to_the_ids_of_the_new_text` | M16 답이 옛 줄의 id를 실음 |
| `cases::a_line_edited_inside_keeps_its_id_and_is_gone` | M17 id가 같으면 같은 줄로 봄 |
| `cases::lines_moved_in_a_buffer_are_linked_by_content_and_not_by_id` | M11 표가 새 줄을 건너뛰지 않음(가장 긴 것이 아님) |
| `cases::a_comparison_changes_neither_text_nor_the_buffer` | M6 언제나 `Same`(이 시험의 답 단언). 바꾸지 않음 자체는 `&TextDocument` 시그니처에서는 안전한 코드로 깰 수 없다. 시그니처를 `&mut`나 값으로 바꾸는 변이는 이 시험과 surface가 컴파일에서 막는다 |
| `properties::a_text_compared_with_itself_links_each_line_to_its_own_place` | M14 뒷부분이 앞부분의 줄을 다시 씀(범위 panic). M16 |
| `properties::a_text_and_its_edits_link_only_lines_of_the_same_content_in_order` | M15 가운데의 쌍을 버림. M7, M11, M12(내용마다 다른 번호), M6, M16 |
| `properties::small_texts_link_as_the_independent_reading_chooses` | M13 같음을 옛 번호 + 1 = 새 번호로 셈. M1, M2, M3, M9 |
| `surface::an_over_limit_answer_carries_the_two_middle_counts`(바꾼 시험) | M19 `CompareError`에 둘째 갈래를 더함: E0005로 컴파일 실패 |

## 설계 결정과 이유

지시서가 든 셋이다. 문서 10.11절에도 같은 내용을 적었다.

1. **10.4절의 고름을 결정적으로 정한 방법.**
   - **점수.** 가운데의 칸마다 `u32` 점수 하나를 둔다. 점수는 "쌍의 수 × 2¹⁶ + 같음인 쌍의 수"다. 그래서 점수를 수로 견주는 것이 곧 (가)를 먼저, (나)를 다음으로 견주는 것이다(사전 순).
     - 같음은 두 가운데에서 같은 자리인 쌍이다. 두 가운데는 같은 수의 앞부분 뒤에서 시작하므로 문서 번호가 같은 것과 같다.
     - 두 수는 짧은 쪽 가운데의 줄 수를 넘지 않는다. 한도 안에서 그 줄 수는 2048 이하(√`COMPARE_CELLS`)라 2¹⁶ 아래이고 `u32`도 넘치지 않는다.
   - **표 채우기.** 끝 칸부터 채운다: 칸의 최선은 max(아래, 오른쪽, 내용이 같으면 쌍 점수 + 대각). 사전 순은 덧셈과 순서가 맞는 순서(정렬된 아벨 군)이므로 max-plus 점화가 성립한다.
   - **(다).** 표를 앞에서 한 번 걷는다.
     - 지금 칸의 최선을 이루는 첫 쌍이 있는 가장 앞의 옛 줄을 고르고, 그 줄에서 가장 앞의 새 줄을 고른다. 그런 쌍이 없는 옛 줄은 건너뛴다. 그때 최선은 다음 옛 줄의 칸과 같다.
     - 이것이 "첫 쌍의 옛 번호, 새 번호, 둘째 쌍의 …"가 가장 작은 열이다. 최선의 열은 첫 쌍 뒤의 나머지도 그 칸의 최선이므로, 같은 차례를 되풀이하면 된다.
   - **결정성.** 답은 줄 내용의 같음과 새 글의 id만으로 정해진다.
     - 내용의 번호는 해시 표로 주지만 같은 내용끼리만 같으므로, 번호의 값과 해시 씨앗은 답에 닿지 않는다. 표를 훑지도 않는다.
     - 비교는 시계와 스레드를 쓰지 않는다.
2. **10.5절 5의 비용 상한을 지키는 방법.**
   - **앞부분과 뒷부분.** 바이트로 견준다. 줄마다 앞에서 한 번, 뒤에서 한 번까지만 견주므로 두 글의 바이트 수에 비례한다.
   - **한도 확인.** 그다음 `n' × m'`을 넘침 없이 센다(`checked_mul`). 넘으면 가운데의 일(번호, 표) 없이 `OverLimit`을 돌려준다.
   - **한도 안.** 가운데 줄의 내용마다 번호를 한 번 준다. 해시 표이고, 일은 가운데 줄의 바이트 수에 비례한다. 칸은 번호만 견주고 줄 바이트를 다시 읽지 않는다.
   - **메모리.** 표는 칸 수만큼의 `u32`(많아야 16 MiB, 10.5절 6의 수)다. 그 밖에는 줄 수에 비례하는 번호 열 둘과 답이다.
   - **일.** 표 채우기는 칸마다 상수다. 걸음은 옛 줄마다 그 줄의 남은 칸을 한 번만 보므로 칸 수를 넘지 않는다. 그래서 비용은 두 글의 크기와 칸 수의 합에 비례하고, 두 문서 크기의 곱으로 자라지 않는다.
   - **열어 둔 점.** 해시 표의 일은 기대 비용이다. 표준 `HashMap`의 기본 해시(SipHash, 실행마다 다른 씨앗)라 한 칸에 몰리는 입력을 만들기 어렵다. 리드에게 요청 3.
   - 시계를 읽지 않으므로(TS-13) 걸린 시간을 단언하는 시험은 쓰지 않았다. 한도 둘레의 행(T25, T28: 2048 × 2048 칸)은 디버그 빌드에서도 시험 전체 0.25초 안에 돈다. 이것은 관찰이고 단언이 아니다.
3. **고정 씨앗을 둔 방법.**
   - `properties.rs`의 `proptest!` 블록 하나가 세 속성 시험을 담는다. 설정은 `ProptestConfig { cases: 256, failure_persistence: None, rng_algorithm: RngAlgorithm::ChaCha, rng_seed: RngSeed::Fixed(0x5333_4e38_7400_0001), ..ProptestConfig::default() }`이다.
   - 씨앗과 알고리즘을 구조체 필드로 적었으므로 `PROPTEST_RNG_SEED`나 `PROPTEST_RNG_ALGORITHM` 같은 환경 변수가 기본값을 바꾸어도 뽑히는 경우가 같다. 셈도 `cases`로 고정했다.
   - 실패를 파일에 남기지 않는다(`failure_persistence: None`, 기존 시험과 같다).
   - 옛 원천(`legacy\crates\hbs_doc\tests\diff_properties.rs`)도 `RngSeed::Fixed`를 썼다. 생각만 가져왔다.

그 밖의 결정.
- **시험 모듈의 짜임.** 시험 모듈은 폴더 `tests/compare/` 하나이고 그 안에 파일 넷을 두었다. 통합 시험 대상은 `tests/hbs_text.rs` 하나 그대로다(AR-5. 하위 `.rs`는 대상이 아니다. `hbs_plan`, `hbstudio`의 전례).
- **사례 표의 문서.** 사례 표의 `old`와 `new`는 10.8절의 글대로 `TextDocument::parse`한 문서다. 기대한 `LineId`는 그 새 글의 `lines()`에서 읽는다.
- **id를 달리 짓는 방법.** I1과 id를 달리한 지음은 `fixtures::document_lf`의 문서와, 버퍼에서 지우고 다시 쓴 문서다. 새 id는 4.3절의 4~6이 준다.
- **크기 큰 행의 메모리.** 16 MiB 표를 쓰는 T25와 T28은 한 시험 안에서 차례로 돈다. `support::one_large_test_at_a_time()`을 쥐어 큰 글의 다른 시험과 겹치지 않는다(RS-9).
- **읽은 옛 원천.** `legacy\crates\hbs_doc\tests\diff_properties.rs`(작은 독립 표와 견주는 꼴, 고정 씨앗)를 원료로 읽었다. 코드는 옮기지 않았고, 옛 이름과 어휘도 쓰지 않았다. 옛 비교와 이 계약의 차이는 `hbs_text.md` 6절의 표가 적은 그대로다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S3-N8t\scope.txt base=dd35e938f781a76926d53a79d47cad64d80e1fd6; 9 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 9 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 368 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 608 include_str!/include_bytes! call(s) in 18 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1602 files outside legacy/ (1600 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 37 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 360 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_text]; crate entries [hbs_script, hbs_plan]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 874 file(s) from 12 dep-info file(s); none under legacy/, every .rs file scanned; 317 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 로그는 `D:\hbstudio-wt\n3\target\gate-core.log`(UTF-16)에 있다. 표지 셈 37은 다른 크레이트의 것이고, `hbs_text`에는 없다.

## 계약과 다른 점, 남은 것

- 계약(10.2~10.8절)과 다른 점은 없다. 사례 표와 규칙이 어긋나는 입력, 보장끼리 어긋나는 입력, 규칙이 답을 정하지 않은 입력은 만나지 않았다.
- **10.5절 1의 넘침 경우.** "곱이 `usize`에 들지 않는 두 글도 넘은 것이다"는 `checked_mul`로 지킨다. 64비트에서 그런 두 글은 각각 2³²줄이 넘어 메모리에 지을 수 없으므로 시험이 없다.
- **10.6절 9의 "스레드".** 다른 스레드에서 부르는 시험은 쓰지 않았다. 순수 크레이트의 금지 API가 시험 코드에도 걸려 `std::thread`를 쓸 수 없다. 함수가 스레드에 닿는 상태를 갖지 않는다는 것(빌린 불변 스냅샷만 읽고 전역 상태가 없다)과 `TextDocument: Send + Sync`(surface)로 갈음한다.
- **`hbs_debug`의 주석.** `crates/hbs_debug/src/breakpoint.rs:151`의 주석이 `hbs_text::compare_lines`를 이름으로 든다. `NotInThisStage`나 골격의 답에 기대지 않으므로 고칠 것이 없다. 이 단계에 `compare_lines`를 부르는 N, G 크레이트는 없다(`grep`).

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, `tools\policy\`는 그대로다. 새 의존은 없다. 표준 라이브러리의 `HashMap`(제품 코드)과 이미 dev 의존인 `proptest`(시험)만 쓴다.

## 리드에게 요청

1. **`hbs_text.md`에서 고친 곳**(판정 15절의 1, 세 종류만). 맞는지 수락 때 봐 주기 바란다.
   - 머리의 "상태": "줄 비교를 뺀"을 지우고, S3-N8t를 과거형("없앴다")으로 고쳤다.
   - 2절 끝 문단: 골격 갈래를 없앤 것, 갈래가 `OverLimit` 하나라는 것, 고친 부르는 쪽이 없다는 것을 적었다.
   - 7절 표의 "줄 비교의 본문" 행: 본문이 들어와 "이 단계에 없는 것"이 아니므로 지웠다. 그 행의 내력("계약 27과 함께 온다" → 3단계 계약 13 넓힘, ADR 0032 B·U)은 10.9절의 "골격" 항목으로 옮겼다.
   - 9절 끝: S3-N8t 한 문단(10.9절과 10.11절을 가리킨다).
   - 10절 머리 문단: "그때까지 … 단계 표지를 돌려준다"를 지웠다.
   - 10.2절: 코드 블록의 `NotInThisStage` 줄과 표의 그 행을 지웠다.
   - 10.3절: "`NotInThisStage`에는 낱말이 없다" 글머리를 지웠다.
   - 10.9절: "골격"과 "본문" 항목을 과거형으로 고쳤다. "S3-N8t의 시험" 항목 끝에 실제 시험 목록(`tests/compare/`의 네 모듈)을 더했다.
   - 10.10절: 1행(이름)과 3행의 표지 언급에 "S3-N8t가 없앴다"를 더했다.
   - 새 10.11절 "구현이 정한 것 (S3-N8t)": 다섯 행. 앞뒤를 바이트로 잇고 한도를 먼저 셈, 내용마다 번호, 점수 표, (다)의 걸음, 시계·스레드 없음과 해시 씨앗.
2. **설계 16장 3.9 #29.** 16장 3.9의 #29 행이 근거로 "`hbs_text.md` 7절"을 든다. 그 7절 행을 지우고 내력을 10.9절로 옮겼으므로, 그 근거를 "`hbs_text.md` 10.9절"로 고치는 것이 맞아 보인다. `docs/design/`은 이 꾸러미의 범위 밖이라 고치지 않았다.
3. **해시 표의 씨앗**(판단 요청). 내용 번호는 표준 `HashMap::new()`(RandomState)로 준다.
   - 답에는 닿지 않는다(설계 결정 1). 다만 기본 해시의 씨앗은 운영체제의 난수에서 온다.
   - 순수 크레이트의 금지 API에는 들지 않고, `hbs_script`도 같은 꼴을 쓴다.
   - 순수 크레이트에서 난수 씨앗의 해시를 막아야 한다고 보면 다른 길이 있다. 고정 해시를 크레이트 안에 두거나, 내용을 정렬해 번호를 준다(정렬은 일이 `n log n`이 되어 10.5절 5의 "비례"를 글자 그대로는 넘는다). 이것은 정책의 판단이라 짓지 않았다.

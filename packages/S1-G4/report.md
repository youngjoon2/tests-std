# S1-G4 보고
- rev: 14 | package: S1-G4 | status: done
- branch: pkg/S1-G4 | commit: 2fa4aaae411ce88686157bd12275c9fc2c5399aa | gate: PASS

(하네스가 `D:\hbstudio-wt\coord\packages\S1-G4\report.md` 쓰기를 거부했다. brief의 "보고"절에 따라 같은 내용을 여기에 넣는다. 주도 세션이 이 글을 그 파일로 옮겨야 한다.)

## 변경 요약

- 고친 것은 `D:\hbstudio-wt\g1\crates\hbs_ui\tests\fixture\kit.rs`의 시험 `the_fixed_strings_are_the_words_of_ux_md` 하나다. 이 시험은 `ux.md` 3절 표에서 "문서" 줄의 라벨 칸(`document[1]`)을 칸 전체와 견주는 `assert_eq!`를 썼다. 이것을 칸을 ` / `로 나눈 낱말 목록에 `copy.tab_dirty_tooltip`(`저장 안 됨`)이 있는지 보는 `assert!`로 바꿨다. 실패하면 찾던 낱말과 읽은 목록을 함께 보인다.
- 같은 시험의 나머지는 그대로다. "문서" 줄을 찾는 방식, 2.1.1절의 툴팁 줄 문장, 닫기 툴팁, 2.1.2절의 찾는 중 낱말이 그렇다. 표 읽기 도우미(`tests/support/`), 키트 소스, 문서는 고치지 않았다.

```rust
    // The label cell lists the words of the axis as the other rows do, `a / b`.
    let labels: Vec<&str> = document[1].split(" / ").collect();
    assert!(
        labels.contains(&copy.tab_dirty_tooltip),
        "{:?} is not a word of the axis 문서 of ux.md 3: {labels:?}",
        copy.tab_dirty_tooltip
    );
```

## 수용 기준별 근거

1. 시험은 라벨 칸의 낱말 목록에 `저장 안 됨`이 있는지 본다.
   - 지금의 `ux.md`(`저장 안 됨 / 저장 중`)에서 통과한다. `cargo test -p hbs_ui --all-features --test hbs_ui -- fixture::kit::the_fixed_strings`를 돌려 2개가 ok였다.
   - 변이 셋으로 확인했고, 변이마다 `git checkout -- docs/spec/ux.md`로 되돌렸다. 커밋에는 `ux.md` 변경이 없고 작업 트리는 깨끗하다. 세 변이 모두 시험이 `kit.rs:131`에서 실패했다.
     - 낱말을 지움(`| 문서 | 저장 중 |`): `"저장 안 됨" is not a word of the axis 문서 of ux.md 3: ["저장 중"]`
     - 다른 낱말로 바꿈(`| 문서 | 저장 안됨 / 저장 중 |`): `... : ["저장 안됨", "저장 중"]`
     - 나누는 기호를 표와 다르게 씀(`| 문서 | 저장 안 됨/저장 중 |`): `... : ["저장 안 됨/저장 중"]`. 이 변이는 시험이 칸을 부분 문자열로 보지 않고, ` / `로 나눈 낱말과 정확히 견준다는 것을 보인다.
2. 핵심 gate가 통과한다(아래 gate 출력). 커밋한 뒤에 다시 돌린 결과다.

## 설계 결정과 이유

- 나누는 기호는 brief가 정한 ` / `(빈칸, 빗금, 빈칸)만 쓴다. 표의 다른 줄이 이 꼴로 낱말을 나열한다. `hbs_shell`의 시험 `every_key_is_a_row_of_ux_7_1_with_its_source`도 같은 꼴을 `split(" / ")`로 읽는다.
- 낱말은 `contains`로 목록의 원소와 정확히 견준다. 칸 문자열의 부분 문자열로 견주면 `저장 안 됨/저장 중`이나 `저장 안 됨됨` 같은 칸도 통과한다.
- 같은 줄의 다른 낱말 `저장 중`은 이 시험이 보지 않는다. 키트의 고정 글은 탭 툴팁의 `저장 안 됨` 하나이고, 키트는 `저장 중`을 쓰지 않는다(ADR 0027의 결과: 1단계 셸은 탭에 그 낱말을 보이지 않는다). 그래서 시험이 지키려던 것만 남겼다. 키트의 고정 글이 고정 어휘에 있다는 것이다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S1-G4\scope.txt base=9977f9fd3dac4662117776cb85794864e189e8d0; 1 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 1 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 183 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 660 files outside legacy/ (660 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 14 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_ui]; crate entries [hbs_shell]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 211 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
test result: ok. 57 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.72s
test result: ok. 116 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 166 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.63s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.79s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

위 출력은 gate 출력에서 `[gate]` 줄과 `test result` 줄만 고른 것이다. 거르지 않은 첫 실행(커밋 전)의 마지막 줄도 같은 `[gate] PASS (...)`였다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점은 없다.
- brief가 적으라고 한 것은 `ux.md`의 표 칸을 칸 전체로 정확히 견주는 다른 시험이다. 아래 둘이 있고, 고치지 않았다.
  - `crates/hbs_ui/tests/support/tests.rs:297`, `the_key_tables_the_evidence_tests_read_have_the_expected_columns`: `ux.md` 7.1절 키 표에 `row[0] == "Ctrl-Shift-P / F1"`인 줄이 있는지 본다. 이 키 칸은 ` / `로 나열한 목록이다. 그 줄에 키가 하나 더해지거나 키의 차례가 바뀌면, 이 꾸러미가 고친 시험과 같은 방식으로 실패한다.
  - `crates/hbs_shell/tests/support/tests.rs:109`, 이름이 같은 시험: `row[0] == "Ctrl-W / Ctrl-F4"`를 본다. 위와 같다.
- 참고로 같은 종류는 아니지만 칸을 정확히 견주는 곳이 더 있다.
  - 7.1절 표의 머리(`["키", "동작", "근거"]`)를 견주는 곳: `crates/hbs_ui/tests/fixture/editor.rs:167`과 위의 두 시험. 표의 꼴을 검사하는 것이라 낱말 목록과는 상관없다.
  - `crates/hbs_ui/src/theme.rs`의 단위 시험 함수 `expected_from_spec`: 9절 토큰 표의 첫 칸 몇 개를 정확한 글로 골라 따로 다루고, 나머지 칸은 ` / `로 나눠 읽는다.
- `ux.md` 3절 표(`상태 낱말`)를 읽는 시험은 `hbs_ui`와 `hbs_shell`을 통틀어 이 시험 하나뿐이다.
- 남은 것은 없다. 전체 gate는 brief대로 주도 세션이 병합 뒤 돌린다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- 이 글을 `D:\hbstudio-wt\coord\packages\S1-G4\report.md`로 옮겨 주기 바란다. 하네스가 그 파일 쓰기를 거부했다.

# S3-N8 보고
- rev: 15 | package: S3-N8 | status: done
- branch: pkg/S3-N8 | commit: a04a32cc82ec9551689c9a2274f124bfb3a2a77f | gate: PASS

## 변경 요약

### 본문

- 커밋: `a04a32cc82ec9551689c9a2274f124bfb3a2a77f`(base `b1900ccaa95510b8e3559306bef7637da701c7f5`, 파일 여섯, 모두 `crates/hbs_script/src/*.rs`)
- 고른 길: **타입으로 막는 길.** 이유는 "설계 결정과 이유"에 있다.
- 한 일:
  - `kind.rs`에 크레이트 안의 열거 `PlainKind`를 들였다. 갈래는 스물여덟이고, 20절 표의 차례에서 `window-not-attached`만 뺐다.
    - `PlainKind::kind()`는 표의 `ScriptKind`를 준다.
    - `PlainKind::message()`는 문장을 준다.
    - 두 match는 완전하고, `window-not-attached` 갈래가 없다.
  - `ScriptKind::message()`와 그 `unreachable!`을 지웠다.
    - `diagnostic(plain: PlainKind, range)`는 `PlainKind`만 받는다.
    - 그래서 `window-not-attached`를 짓는 길은 `window_not_attached(range, above)` 하나다. 그 함수와 문장은 바뀌지 않았다.
  - 진단을 내는 곳은 `ScriptKind` 대신 `PlainKind`를 쓴다. 이름만 바꾼 치환이다.
    - `scan.rs` `foreign_letter`, `form.rs` `Broken`, `value.rs` `Fault::At`, `condition.rs`
    - `parse.rs` `Finding::Kind`와 `report`
    - `Finding::order`는 `kind.kind().order()`다. 차례는 전과 같다.
  - 문장 스물여덟은 옛 `ScriptKind::message`의 갈래에서 글자 그대로 옮겼다. 옛 파일과 새 파일의 갈래를 스크립트로 견주어 스물여덟이 모두 같음을 확인했다.
  - 그대로 둔 것:
    - `ScriptKind`와 그 `as_str`, `layer`, `severity`, `order`
    - `window_not_attached`
    - `lib.rs`의 다시 내보냄(`pub use kind::ScriptKind` 하나)
  - 공개 표면이 아님을 worktree에서 확인했다. `kind` 모듈은 비공개이고, `PlainKind`, `diagnostic`, `window_not_attached`는 `pub(crate)`, `message`는 비공개다.
  - 시험(`kind::tests`):
    - `window_not_attached_has_no_sentence_without_the_line_above`: `should_panic`을 뗀 시험으로 바꿨다. 손으로 쓴 표 `PLAIN`(plain kind 스물여덟과 그 `ScriptKind`)과, 와일드카드 없는 match `listed`로 다음을 본다.
      - 모든 plain kind의 `kind()`는 `PLAIN`이 적은 그 종류이고, `window-not-attached`가 아니다.
      - 스물여덟은 서로 다르다. `window-not-attached`와 합치면 20절 표의 스물아홉이다.
    - 표 시험 `every_kind_has_the_layer_and_severity_of_the_table_of_section_20`
      - 기대는 그대로다: 이름, 층, 심각도, 범위, `data`.
      - 짓는 쪽만 바꿨다. `PLAIN`에서 그 종류의 plain kind를 찾아 `diagnostic`에 넘긴다. 없으면(`window-not-attached`) `window_not_attached`로 짓는다.
- 계획과 달라진 곳: 없다. 계획 OD-82와 부록 3 OD-adapter-23은 두 길 가운데 하나를 고르라고 했다.
- 주도 세션에 넘길 요청: "리드에게 요청"에 있다.

## 수용 기준별 근거

1. **panic 없음.**
   - 시험 밖의 `hbs_script` src에는 `unreachable!`, `panic!`, `unwrap`, `expect`가 없다. `crates/hbs_script/src`를 grep으로 확인했다. `src/fixtures/`는 이 꾸러미가 고치지 않았다.
   - 문장을 짓는 곳은 둘이고 둘 다 전함수다.
     - `PlainKind::message`: 완전한 match이고 갈래마다 `&'static str`이다.
     - `window_not_attached`: `format!`이다.
   - `diagnostic`은 `PlainKind`만 받는다. 그래서 문장 없는 `window-not-attached`를 청할 값이 타입에 없다.
   - 이것을 보이는 시험은 `kind::tests::window_not_attached_has_no_sentence_without_the_line_above`다. `should_panic`이 아니고, 핵심 gate에서 돌아 통과했다(gate 기록 260행).
   - 임의의 글을 읽는 속성 시험(`tests/properties`)도 통과했다.
2. **문장은 하나.**
   - `window-not-attached`를 짓는 길은 `window_not_attached` 하나다. 그 문장은 윗줄의 머리를 두 번 넣는 20절의 그것이다.
   - 둘째 문장을 되살리는 변이 둘(아래 m1, m2)을 위 시험이 잡는다.
3. **문장의 바이트.**
   - `hbs_plan`의 `checks::the_corpus_findings_say_the_words_of_boot_messages`가 기대를 바꾸지 않고 통과했다. 이 시험은 `boot.hbt:16:3` 줄을 바이트 그대로 고정한다.
   - `hbs_script`의 `rules::a_window_not_attached_names_the_line_above_it`도 기대를 바꾸지 않고 통과했다. 윗줄이 동작, 동작에 주석이 붙은 것, 벤더 동작, `call`, `start`인 다섯 경우를 본다.
   - 둘 다 gate 기록에 있다(119행, 368행).
4. **바뀌지 않음.**
   - `ScriptKind`의 갈래, 차례, 이름, 층, 심각도는 한 글자도 바뀌지 않았다. diff가 `impl ScriptKind`에서 지운 것은 `message` 하나다.
   - 다른 진단의 문장 스물여덟은 글자 그대로다(기계로 견줌).
   - 범위와 차례: 진단을 내는 곳은 이름 치환뿐이고, `Finding::order`는 같은 `order()` 값을 준다.
   - 시험: `hbs_script`의 통합 시험 291개(`tests/kind`, `tests/s2_diag`, `tests/properties` 포함)와 `hbs_plan`의 189개(단위 10, 통합 179)가 기대를 바꾸지 않고 통과했다.
5. **변이와 gate.** 새 시험이나 바꾼 시험마다 잡는 변이는 아래 표다. 핵심 gate는 PASS다.

| 시험 | 넣은 변이 | 결과 |
|---|---|---|
| `kind::tests::window_not_attached_has_no_sentence_without_the_line_above`(바꿈) | m1: 둘째 문장이 plain kind로 되살아남. `PlainKind::WindowNotAttached`를 문장 `"창이 윗줄에 붙지 않았다"`와 함께 더하고, `kind()`를 `ScriptKind::WindowNotAttached`로 | 시험이 컴파일되지 않는다(`listed`에서 E0004 `PlainKind::WindowNotAttached` not covered) |
| 같은 시험 | m2: plain kind 하나가 `window-not-attached`가 됨(윗줄 없는 문장의 둘째 문장). `PlainKind::ThenReserved.kind()`가 `ScriptKind::WindowNotAttached` | 실패(`left: WindowNotAttached, right: ThenReserved`) |
| 같은 시험 | m3: 두 plain kind가 같은 종류가 됨. `PlainKind::DepthLimit.kind()`가 `ScriptKind::IdDuplicate` | 실패(`left: IdDuplicate, right: DepthLimit`) |
| `kind::tests::every_kind_has_the_layer_and_severity_of_the_table_of_section_20`(짓는 쪽만 바꿈) | m2, m3 | 둘 다 실패(`then-reserved`, `depth-limit` 행) |

- 변이는 하나씩 넣었다. 대상은 `cargo test -p hbs_script --all-features --lib`다.
- 다 돌린 뒤 `kind.rs`를 변이 앞의 사본으로 되돌렸고, 바이트가 같은지 `cmp`로 확인했다. gate는 그 다음에 돌렸다. 사본과 도구는 `D:\hbstudio-wt\n2\target\s3n8\` 아래에 있다.

## 설계 결정과 이유

- **왜 타입 길인가.**
  - panic하지 않는 길이면 `diagnostic(ScriptKind::WindowNotAttached, range)`가 무엇이든 돌려줘야 한다. 돌려줄 수 있는 것은 둘이다.
    - 윗줄 없이 쓸 문장. 이것이 arch-8이 금한 둘째 문장이다.
    - `Option`이나 `Result`. 그러면 받은 호출자가 대신 내놓을 진단을 골라야 한다.
  - 계약과 설계는 어느 쪽도 정하지 않았다. 그래서 지시의 "추측 금지"에 걸린다.
  - 타입 길에서는 그 물음이 생기지 않는다. 문장 없는 `window-not-attached`를 청할 값이 없기 때문이다.
  - `ScriptKind`와 공개 표면(계약 22)은 건드리지 않는다.
- **왜 스물여덟 갈래의 따로 된 열거인가.**
  - 대안이 있었다. `window-not-attached`가 윗줄(`&str`)을 싣는 스물아홉 갈래 열거를 두고, `window_not_attached`까지 한 match에 합치는 것이다.
  - 그러면 진단을 내는 모든 곳의 타입(`Broken`, `Fault::At`, `foreign_letter`)에 수명이 붙는다. 또 이미 시험된 `window_not_attached`와 `Finding::NotAttached`를 다시 짜야 한다.
  - 스물여덟 갈래가 바뀌는 곳이 가장 작다.
  - S2-RF-N 보고가 적은 대가("갈래 28개의 다른 열거")는 이름 치환 마흔 남짓으로 끝났다.
- **대가.**
  - `ScriptKind`에 종류를 더해도 컴파일러가 문장을 요구하지 않는다. 옛 완전한 match는 요구했다.
  - 대신 새 종류는 plain kind나 자기 빌더가 생기기 전에는 해석기가 낼 수 없다. 그러니 문장 없는 진단은 생기지 않는다.
  - plain kind를 더하면 `PlainKind::message`의 완전한 match가 문장을 요구한다. 시험의 `listed`는 컴파일을 멈춘다.
  - `PlainKind`의 doc 주석에 이것을 적었다.
  - 갈래 이름이 `ScriptKind`와 `PlainKind`에 두 번 적힌다. 둘 사이의 대응은 `PlainKind::kind()` 한 곳이고, 시험의 손 표 `PLAIN`이 그것을 본다.
- **이름.** `PlainKind`는 그 종류의 모든 지적에 같은 낱말을 말하는 종류라는 뜻이다. `Fixed`는 이 크레이트의 빠른 수정(`fix.rs`, `.fixed.hbt`)과 헷갈려서 쓰지 않았다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S3-N8\scope.txt base=b1900ccaa95510b8e3559306bef7637da701c7f5; 6 changed path(s)
[gate] Paths: 6 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 336 file(s) outside tests/ and src/fixtures/
[gate] Selection: owners of changed files [hbs_script]; crate entries [hbs_plan]; readers of changed files []; unresolved readers []
[gate] Compiled sources: 848 file(s) from 10 dep-info file(s); none under legacy/, every .rs file scanned; 317 compile-time read(s) of files outside their crate, each named in its source
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 179 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 291 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.65s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸다. 그 뒤 고친 것 없이, 그 여섯 파일 그대로 커밋했다. 커밋 뒤 작업 트리는 깨끗하다. 전체 기록은 `D:\hbstudio-wt\n2\target\s3n8\gate1.log`다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점: 없다.
- 범위 밖에서 grep으로 만난 같은 꼴의 길이 있다. 값의 낱말을 고를 때 모르는 갈래에서 `unreachable!`을 쓰는 곳이다. 고치지 않았다.
  - `crates/hbs_cli/src/output.rs` 44, 52, 62행: `inconclusive`, `not_evaluated`, `skipped`. 다른 크레이트의 이유 열거를 받아, 7.2절에 낱말이 없는 갈래에서 멈춘다.
  - `crates/hbs_view_settings/src/prepare.rs:68`와 `crates/hbs_workspace/src/settings.rs:939`: `THEME_MODE_WORDS names every mode`.
  - 지시가 예로 든 `hbs_files`의 `digest`는 `crates/hbs_files/src/digests.rs:27`이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 설계 16장 3.5절 표의 `hbs_script` `kind.rs` `message()`의 `unreachable!` 행은 이 커밋으로 닫을 수 있다. 닫힌 꼴은 타입 길이다: `PlainKind`, `diagnostic(PlainKind, _)`. 계획 9절 표 17행도 같다. 그 글은 이 꾸러미의 범위 밖이어서 쓰지 않았다(지시의 "범위 밖").
2. 이 보고를 `D:\hbstudio-wt\coord\packages\S3-N8\report.md`에 옮겨 주길 바란다. 하네스가 서브에이전트의 보고 파일 쓰기를 막았다.

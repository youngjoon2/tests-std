# AIC-R2 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-R2 | status: done
- branch: pkg/AIC-R2 | commit: 882b4ac8f5656ba11c72de5ab836c8977da7524c | gate: PASS

## 변경 요약

시험 파일 둘만 고쳤다. 제품 코드는 바뀌지 않았다. 시험이 드러낸 제품 결함은 없다.

- **F1.** `crates/hbs_wire/tests/generated/mod.rs`
  - 머리 생성기 `header`가 `started_by`를 세 꼴로 같은 비율로 뽑는다(`started_by`): 없음, 아는 값(`StartedByRecord::Read`, 에이전트 셋 × 승인 셋), 원문으로 지닌 값(`Unrecognized`).
  - 원문은 `kept_started_by`가 짓는다. 셋 가운데 한 꼴이다.
    - 모르는 `by`. 이때 `agent`와 `approval`은 없거나, 아무 글이거나, 아무 JSON이다.
    - `by`가 `agent`이고 `agent`가 모르는 철자. `approval`은 아는 철자이거나 모르는 철자다.
    - `by`가 `agent`이고 `agent`는 아는 철자, `approval`이 모르는 철자.
    - 여기에 다른 이름의 멤버 0~2개(값은 기존 `Gen::json`의 글)가 붙고, 멤버의 차례도 뽑는다.
  - 모든 키와 글은 `spelled`로 쓴다. 글자마다 JSON이 허용하는 철자 하나를 뽑는다: 그대로, 짧은 이스케이프(`\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`), `\u` 이스케이프(첫 평면 밖은 서로게이트 쌍, 16진 숫자는 대소문자를 뽑음). 글은 기존 풀(`Gen::text`: 따옴표, 역빗금, 제어 문자, `é`, `한`, `\u{2028}`, `\u{fffd}`, `😀` 따위)에서 온다.
    - 그래서 `"\u0061gent"`처럼 이스케이프로 쓴 아는 철자도 생긴다. 꼴이 그 값을 모르는 값으로 정한다.
  - `every_generated_record_line_is_read_back_as_written`에 더한 것.
    - 원문으로 지닌 값은 줄 안에 바이트 그대로 있다(`,"started_by":<원문>,`).
    - 생성기가 닿는 곳을 센다: 없음, 아는 값, `serde_json`이 다시 쓰면 바이트가 달라지는 원문, ASCII 밖 글자가 든 원문. 넷 모두 `CASES / 8`(32)보다 많아야 한다. 이 씨앗에서는 순서대로 86, 84, 86, 49였다. 원문 86개가 모두 다시 쓰면 달라진다.
    - `stage_two`의 `header`는 `super::header`를 부르므로 `every_generated_part_b_line_is_read_back_as_written`도 그 멤버를 지난다.
  - 모듈 설명과 시험 설명에 그 멤버와 잡는 변이를 적었다.
- **F2.** `crates/hbs_view_results/tests/results/started_by.rs`
  - `each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words`에서 모르는 철자 행의 아이콘이 Info인지 본다. 같은 파일의 `icon_of`를 쓴다. 그것은 창 없는 기록, 곧 그린 뒤 `ResultsView::frame()`의 `visible_rows`에서 그 글의 행을 찾는다.
  - 언어마다 도는 고리 안에 있어서 한국어와 영어 둘 다 본다. 시험 설명에 그 변이를 적었다.

## 수용 기준별 근거

1. **F1: 세 꼴과 다시 직렬화 변이.**
   - 세 꼴: 위 「변경 요약」이다. 고정 씨앗 3에서 셋 모두 생성된다(센 값 86, 84, 86).
   - 변이를 넣었다: `crates/hbs_wire/src/line_write/started_by.rs`의 `Unrecognized` 갈래 끝 `out.raw(key, text)`를 다음으로 바꿨다.
     ```rust
     let again: serde_json::Value =
         serde_json::from_str(text).map_err(|_| WireError::NotObject)?;
     let again = serde_json::to_string(&again).map_err(|_| WireError::NotObject)?;
     out.raw(key, &again);
     ```
     워크스페이스의 `serde_json`은 `preserve_order`라서 멤버 차례는 그대로다. 바뀌는 것은 이스케이프와 수의 철자뿐이다. 검토의 예 `{"by":"r\u00f6bot"}` → `{"by":"röbot"}`와 같은 변이다.
   - 결과는 `cargo test -p hbs_wire --test hbs_wire`에서 328개 통과, 2개 실패다.
     - `generated::every_generated_record_line_is_read_back_as_written`이 `mod.rs:1060`의 `assert_eq!(read.value, event)`에서 실패했다. 줄의 원문은 다시 쓴 글이었다(예: 원문의 `\u` 이스케이프와 `\/`이 풀림).
     - `generated::stage_two::every_generated_part_b_line_is_read_back_as_written`이 `stage_two.rs:851`에서 실패했다.
     - 같은 변이에서 손 사례 시험 `started_by::*` 넷과 `control::requested_by::*` 셋은 모두 통과했다. 검토가 말한 틈이 실제로 있었다는 뜻이다.
   - 되돌렸다: `git checkout -- crates/hbs_wire/src/line_write/started_by.rs`. 그 뒤 `git status`에는 시험 파일 둘만 있었다. 커밋에 제품 파일은 없다.
2. **F2: 아이콘 변이.**
   - 변이를 넣었다: `crates/hbs_view_results/src/words.rs`의 `started_by`에서 `StartedByRecord::Unrecognized` 갈래의 `Icon::Info`를 `Icon::Warning`으로 바꿨다.
   - 결과는 `cargo test -p hbs_view_results --test hbs_view_results`에서 50개 통과, 1개 실패다.
     - `results::started_by::each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words`가 `started_by.rs:237`에서 실패했다. 메시지는 `Korean 시작 · 이 버전이 모르는 값 the member's text as the record holds it`, `left: Warning`, `right: Info`이다.
     - 한국어가 고리의 첫 차례라서 거기서 멈췄다. 영어도 같은 줄의 단언이다.
   - 되돌렸다: `git checkout -- crates/hbs_view_results/src/words.rs`.
3. **핵심 gate PASS.** 아래 출력이다. 커밋 `882b4ac8`는 gate를 통과한 작업 트리 그대로다.

## 설계 결정과 이유

- **생성기의 다른 멤버 값이 바뀌는 것(판단 1).** `started_by`는 머리 멤버의 맨 뒤라서 `flags` 다음에 뽑는다. 그래서 같은 머리의 다른 멤버 값은 그대로다. 그 뒤에 뽑는 것은 바뀐다: `Gen(3)`의 레코드 줄 시험에서 그 뒤의 줄들과, `Gen(7)`의 부분 B 시험에서 그 뒤의 `packs` 같은 값과 줄들이다. 이것을 받아도 되는 근거는 다음과 같다.
  - 그 모듈은 실행 사이에 저장하는 것이 없다(모듈 설명 "nothing stored between runs"). 파일을 쓰거나 읽지 않는다.
  - 생성된 값과 견주는 기준이나 기대 값이 없다. `header`를 쓰는 두 시험(`every_generated_record_line_is_read_back_as_written`, `stage_two::every_generated_part_b_line_is_read_back_as_written`)은 왕복만 본다: 쓰기, 읽기, 같은 값, 모르는 멤버 없음, 같은 바이트.
  - 값에 기대는 단언은 `a_line_with_a_decimal_in_any_spelling_is_refused_or_written_back_as_itself`의 닿음 수(`read > CASES && refused > CASES`)뿐이다. 그것은 `Gen(4)`와 `number_text`로 짓고 `header`를 쓰지 않는다.
  - `stage_three.rs`의 두 시험, 그리고 `Gen(1)`, `Gen(2)`, `Gen(5)`, `Gen(6)`의 시험은 `header`를 쓰지 않는다.
  - 이 모듈 밖에서 `generated`를 쓰는 곳은 없다.
- **`spelled`는 JSON 문법 그대로만 짓는다.** 따옴표, 역빗금, 제어 문자는 날 글자로 쓰지 않는다. 짝 없는 서로게이트도 짓지 않는다. 그래서 모든 원문은 올바른 JSON 객체 하나다. 뽑은 값이 이 판이 읽는 값이 되지 않는 것은 꼴이 정하고, 모르는 철자는 `unknown_spelling`이 짓는 자리에서 확인한다.
- **흰 칸은 넣지 않았다.** 계약은 앞뒤 흰 칸이 붙은 글을 쓰지 않는다고만 하고, 안쪽 흰 칸은 말하지 않는다. 판단 1이 든 것(이스케이프, ASCII 밖 글자)만 지었다.
- **`serde_json`은 시험의 잣대로만 쓴다.** `written_again`은 "원문을 받은 그대로 지니지 않는 쓰기"가 낼 철자를 짓는다. 생성기가 그 변이를 잡을 수 있는 원문에 닿는지 세는 데만 쓴다. `tests/support`가 이미 그렇게 쓰는 것과 같다(일반 JSON은 읽기의 보조이지 시험 대상이 아니다).
- **닿음의 하한은 `CASES / 8`이다.** 나중에 생성기가 바뀌어 그 갈래에 닿지 않게 되면 이 시험이 실패한다. 하한은 이 씨앗에서 센 값(가장 작은 것이 49)보다 넉넉히 낮다.
- **F2는 기존 도우미를 쓴다.** 알려진 에이전트 행의 아이콘을 보는 `icon_of`(그린 뒤 `frame().visible_rows`)를 그대로 썼다. 새 도우미는 없다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_view_results, hbs_wire]; crate entries []; readers of changed files []; unresolved readers []
[gate] Note: unresolved readers [hbs_bench] not selected: every changed file is a .rs file, and no crate compiles a .rs file outside its own directory (compiled sources)
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1210 file(s) from 23 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 479 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약과 다른 점은 없다. 시험이 제품 결함을 드러내지 않았다.
- 원문 안쪽의 흰 칸(`{"by" : "x"}`)은 생성하지 않았다. 지금 읽기는 그 글을 받은 그대로 지니고 쓰기도 그대로 쓴다(`Node::text`가 받은 조각). 그러나 계약이 안쪽 흰 칸을 정하지 않아서 생성기에 넣지 않았다.
- 변이 실행의 기록은 worktree의 `target\aic-r2\`에 있다(`mutation-f1.txt`, `mutation-f2.txt`, gate 기록 `gate1.txt`). 생성물이라 커밋하지 않았다.
- 조율 폴더의 `D:\hbstudio-wt\coord\packages\AIC-R2\report.md`는 쓰지 못했다(도구가 막음). 이 본문을 옮겨 주기 바란다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

없음.

REPORT AIC-R2 882b4ac8f5656ba11c72de5ab836c8977da7524c gate=PASS

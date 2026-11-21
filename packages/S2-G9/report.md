# S2-G9 보고
- rev: 14 | package: S2-G9 | status: done
- branch: pkg/S2-G9 | commit: dab23120bfb6c8fa6934a825cf908ed9a705e56f | gate: PASS

## 변경 요약

### 본문

- **커밋**
  - `dab23120bfb6c8fa6934a825cf908ed9a705e56f`, base `62dd804`. 이 행은 혼자 했다.
  - 핵심 gate는 커밋한 것과 같은 바이트의 작업 트리에서 돌았고 통과했다. 작업 트리는 깨끗하다.
- **한 일** (`crates/hbs_view_source/`, `hbs_view_source.md` 9.4~9.8)
  - `src/view.rs`: 원문 뷰의 2부.
    - 분석 서비스의 사건을 구독한다: `Updated`, `Stale`, `UnsavedInputs`, `Completions`. 만들 때 `snapshot`, `now`, `unsaved_inputs`를 한 번 묻는다.
    - 띠: 사건에서 `strip_items`로 항목을 짓고 아이콘과 색조를 붙인다. `render`는 쥔 항목을 키트의 `StatusLabel`로 그린다. 분석 서비스가 없는 뷰는 1부의 요소 그대로다.
    - 장식: 쥔 판의 분석이면 배경에서 `Decorations::new`로 짓는다. 지을 때의 위젯 세대로 `set_decorations`를 부른다. 짓기 번호로 늦은 짓기를 버린다. 표시 번호에서 발견 번호로 가는 표를 쥔다.
    - 들여쓰기 단위: 첫 분석이 올 때와 단위가 바뀔 때 `set_options`를 부른다. 단위가 없으면 2칸이다. 키트가 거절한 단위는 단위마다 한 번 `Rejected(Options)`다.
    - 완성: 9.5의 규칙대로 한다.
      - 분석 서비스가 없을 때, 포커스 없는 글자 요청, 거절을 다룬다.
      - 요청과 그 세대를 기억한다.
      - 목록은 판, 레지스트리 세대, 위젯 세대를 견준다.
      - 빈 목록을 다루고, 받은 항목은 편집 하나로 낸다.
    - 빠른 수정: 9.6의 규칙대로 한다.
      - 텍스트 층이 낡았으면 `FixStale`이다.
      - `Fix`는 메뉴, `Refused`는 `FixRefused`다.
      - 받은 수정은 편집 하나다.
    - 테스트로 가기:
      - 지금 분석에서 찾고, 없으면 `TargetGone`이다.
      - 지금 분석이 없으면 드러내기 하나를 기다리고, 다음 지금 분석이 그것을 푼다. 새 드러내기가 기다림을 바꾼다.
      - 분석 서비스가 없으면 `Start`와 `TargetGone`이다.
    - 캐럿의 줄: `Navigator::new_tag`로 받은 제 태그로, 줄이 바뀔 때만 `select`를 부른다.
    - 기록의 2부: `strip`, `analysis`(장식을 준 분석의 키), `freshness`, `pending_reveal`.
    - `perform(ShowCompletions)`와 `reveal(Test)`의 단계 표지를 지웠다.
  - `src/language.rs`(새 파일): 뷰가 쥐는 2부의 상태와 순수한 걸음이다. 장식 짓기, 띠의 아이콘과 색조, 캐럿의 줄, 테스트의 줄, 패치의 편집. gpui를 부르지 않는다.
  - `src/outline.rs`: 개요 패널의 본문(9.7).
    - 공유 선택, 그 문서의 분석(`Updated`, `Stale`), 문서의 `Closed`를 따른다.
    - 키트 `Tree`에 행의 원천(`OutlineSource`)을 준다. 행은 모두 잎이고, id는 판과 항목 번호이며, 부모 표를 함께 짓는다.
    - 캐럿의 행: 같은 판이면 이분 탐색으로, 다른 판이면 줄 id로 찾는다. 트리의 선택으로 보인다.
    - `Activated`는 `Navigator::go_to(Line)`다.
    - `OutlineState::NotInThisStage`를 지웠다.
  - `src/host.rs`: `line_move`가 있는 요청은 `Documents::move_lines`로 보낸다(OD-9 (a)).
  - 그 밖의 `src`:
    - `notice.rs`: `SourceViewError::NotInThisStage`, `SourceNotice::NotInThisStage`와 그 글을 지웠다.
    - `services.rs`: 공유 선택과 분석 서비스를 크레이트 안에서 꺼내는 접근자.
    - `lib.rs`: 모듈 줄과 상수의 문서 주석.
  - `tests/part2/`: 단계 표지를 보던 시험 넷을 지웠다. 9.11의 사례 목록을 시험 64개(모듈 열)로 썼다. 아래 "수용 기준별 근거"에 있다.
  - `docs/interfaces/hbs_view_source.md`(결정 17절)
    - 단계 문장: 머리의 상태, 2절의 열거, 3.5의 3, 3.6의 3, 3.7의 6, 4절의 표와 6절(표지 줄 지움), 7절, 8절의 `part2` 줄, 9절 머리, 9.2의 `OutlineState`, 9.4의 4(배치와 아이콘을 가리킴), 9.12, 11절의 두 곳.
    - 새 9.14: 구현, 시험의 표, 읽기 1~10, 시험하지 못한 것, 묻는 것 둘.
- **계획과 달라진 곳과 이유** (모두 `hbs_view_source.md` 9.14의 읽기에 적었다)
  1. **띠는 뷰의 맨 위에 있다**(읽기 1, [출발점]).
     - 계약과 `ux.md` 4.8은 "메시지 띠의 위"라고 적었다.
     - 그런데 키트의 메시지 띠는 위젯 안의 맨 아래 줄이라, 뷰가 그 사이에 그릴 수 없다.
     - 키트를 고치는 것은 범위 밖이다.
  2. **분석은 쥔 판의 것만 쥔다**(읽기 3).
     - `analysis()`는 장식을 준 분석의 키다. 장식을 짓는 동안에는 앞 분석의 키일 수 있다.
     - 뷰를 만들 때 이미 발행된 분석은 만드는 갱신이 끝난 뒤에 쥔다. 그래야 그 분석이 내는 알림이 만든 쪽의 구독에 닿는다.
  3. **빈 목록은 보이던 완성 메뉴를 닫는다**(읽기 5, [출발점]).
     - 계약은 "메뉴를 띄우지 않고 알리지 않는다"만 적었다.
     - 키트는 친 글자로 완성 메뉴를 닫지 않으므로(28.6), 뷰가 닫지 않으면 앞 글의 항목이 남는다.
  4. **캐럿의 행은 트리의 선택으로 보인다**(읽기 9, [출발점]). 키트의 트리에 다른 표시 수단이 없다.
  5. **첫 줄은 이미 알린 줄로 친다**(읽기 8).
     - "같은 줄 안의 칸 이동에는 부르지 않는다"를 처음 캐럿의 줄에도 적용했다.
     - 끝 줄에는 줄 id가 없으므로, 그곳의 캐럿은 알리지 않는다.
  6. **개요는 문서 서비스의 `Closed`도 따른다**(읽기 9).
     - 닫힌 문서를 이름 짓는 선택은 `NoDocument`다.
     - 분석 서비스는 닫힌 문서에 사건을 내지 않는다. 따르지 않으면 패널이 `찾는 중`에 머문다.
- **주도 세션에 넘길 요청**: 아래 "리드에게 요청".

## 수용 기준별 근거

1. **9.11의 사례 목록마다 시험이 있다**(`tests/part2/`, 64개).
   - **시나리오**: `scenario::the_boot_case_runs_step_by_step`, `the_completion_case_runs_step_by_step`. `scenario_cases()`의 걸음을 모두 걷는다.
     - 분석 전의 드러내기, 정착, 텍스트 층의 표시.
     - 개요의 행과 `enter`.
     - 줄 옮기기의 id, 붙여넣기.
     - 빠른 수정과 그 한 걸음, 정착 전의 낡은 표시.
     - 완성의 이름표와 받음, 저장한 바이트.
   - **띠**(`strip`)
     - 변형마다의 띠: `done`의 수 넷, `unavailable` 다섯의 이유(0인 수 없음), `std: 제품 자리(미검증)`, `저장된 내용 기준: ecu_b.dut.toml, ecu_a.dut.toml`.
     - 분석 전의 `찾는 중`, 글자를 친 뒤의 `텍스트: 낡음`.
     - 레지스트리 세대만 다른 분석: 텍스트 층은 `Current`로 남고 표시가 낡지 않는다.
   - **장식**(`decorations`)
     - 토큰의 종류와 테마 토큰, 심각도마다의 모양과 낱말.
     - 시작이 같은 표시의 차례와 그 빠른 수정.
     - 늦은 세대의 장식을 버림.
     - 4칸 파일의 `tab`, TOML의 2칸.
     - 키트가 거절한 장식, 키트가 거절한 단위.
   - **완성**(`completion`)
     - 분석 서비스가 없을 때의 `NoAnalysis`(키와 `perform`).
     - 레지스트리를 짓는 중의 `Refused(Unavailable(RegistryLoading))`.
     - 거절된 글자 요청은 조용함(TOML 문서).
     - 포커스 없는 위젯: 포커스를 옮겨 확정된 조합에 답하지 않음.
     - 새 요청이 앞의 것을 바꿈, 다른 판의 목록을 버림, 빈 목록.
     - 메모: `std: 제품 자리(미검증)`, `팩: 알 수 없음`.
     - 받은 항목이 한 걸음인 것은 시나리오가 본다.
   - **빠른 수정**(`quick_fix`)
     - 메뉴의 제목과 자리, 한 걸음, 저장한 바이트.
     - 텍스트 층이 낡았을 때의 `FixStale`과 그대로인 글.
     - 손으로 지은 `Refused(NotOfThisDocument)`의 `FixRefused`.
   - **개요**(`outline`)
     - 상태마다: `NoAnalysis`, `NoDocument`, `Pending` 뒤의 `Rows`(관찰기로 상태의 차례를 본다), `Empty`, 낡음.
     - 캐럿의 행: 같은 판의 이분 탐색, 다른 판의 줄 id, 트리의 선택.
     - 다른 문서로 옮긴 선택, 닫힌 문서.
     - 행과 `enter`의 `go_to`는 시나리오가 본다.
   - **테스트로 가기**(`reveal`)
     - 기다림과 도착, 지금 분석에 없는 키의 `TargetGone`.
     - 기다림을 바꾸는 새 드러내기(다른 테스트, `Start`).
     - 분석 서비스가 없는 뷰.
   - **캐럿의 줄과 줄 옮기기**(`caret`)
     - 줄이 바뀔 때만 `select`를 부름.
     - 제 태그: 새로 받은 태그와도, 둘째 뷰의 태그와도 다르다.
     - 옮긴 줄이 id를 지킴.
   - **넘어온 사례**(`carried`, 결정 15절)
     - 다시 읽기의 두 갈래: 일부가 바뀌면 캐럿이 남고, 전부가 바뀌면 처음으로 간다.
     - 여러 줄 선택 위에서 시작한 조합: 한 갱신에 호스트 요청 둘, 한 걸음, 바이트.
     - 조합 중의 `reveal`: `Err(Editor(Input(Composing)))`.
   - **변이 확인**
     - 도구는 `D:\hbstudio-wt\g2\target\s2g9\mutation\`에 있다. 원본은 되돌렸고 커밋에 없다.
     - 변이 26개를 넣었다. 모두 마지막에는 그 시험이 잡았다.
       - 첫 판의 둘은 잡히지 않았다. 하나는 변이 자체의 문법 오류였다. 다른 하나는 뷰의 판 검사만 없앤 것인데, 키트의 세대 검사가 가렸다.
       - 둘을 고쳐 다시 넣었더니 잡혔다. 판 검사 변이는 "지금 세대로 메뉴를 준다"와 함께 넣었다.
     - 넣은 변이:
       - 장식: 끝날 때의 세대로 줌, 정렬하지 않음, 표시 번호를 발견 번호로 씀, 들여쓰기를 주지 않음, 짓기의 거절을 버림, 거절을 단위마다가 아니라 분석마다 알림.
       - 완성: 포커스를 보지 않음, 글자 요청의 거절을 알림, 첫 요청을 지킴, 판을 보지 않고 지금 세대로 메뉴를 줌, 빈 목록에 앞 메뉴를 남김.
       - 빠른 수정: 낡음을 보지 않음, `Refused`를 버림.
       - 드러내기: 낡은 분석으로 풂, 새 드러내기가 기다림을 지우지 않음.
       - 캐럿과 줄: 모든 캐럿 이동을 알림, `line_move`를 무시함.
       - 띠: 늘 `Current`로 봄.
       - 개요: `Stale`을 무시함, 캐럿의 행이 하나 어긋남, 줄 id로 찾지 않음, `Pending`을 `Empty`로 보임, 닫힌 문서를 계속 따름.
       - 밖에서 온 변경: 판을 `==`로 견줌.
2. **크레이트에 단계 골격이 없고, 하류 시험과 핵심 gate가 통과한다.**
   - 지운 것: `SourceViewError::NotInThisStage`, `SourceNotice::NotInThisStage`, `OutlineState::NotInThisStage`, 그 글 `이 단계에 없음`.
   - `crates/hbs_view_source`의 `.rs`에 `NotInThisStage`가 없다. `LayerReason::NotInThisStage`도 이름 부르지 않는다(G-16).
   - gate가 `hbs_view_source`(110개)와 `hbstudio`(91개)의 시험을 돌렸다. 아래 "gate 출력".
3. **소유자 화면 확인표에 오를 것 가운데 이 꾸러미로 처음 볼 수 있게 된 것**
   - 지금의 앱에서 처음 보이는 것(`hbstudio`는 아직 분석 서비스를 주지 않는다):
     - 편집기의 `ctrl-space`: 알림 `완성: 쓸 수 없음(분석이 이어지지 않음)`. 전에는 `이 단계에 없음`이었다.
     - 테스트를 여는 드러내기: 문서의 처음과 알림 `가려는 자리가 글에 없습니다`. 전에는 `이 단계에 없음`이었다.
   - S2-G10이 분석 서비스와 개요 패널을 이으면 처음 보이는 것(이 꾸러미가 그린다):
     - 원문 뷰 맨 위의 진단 띠: 자리, 바탕과 선, 줄 넘김, 항목마다의 아이콘과 색조, 0인 수의 색조.
     - 실제 분석으로 칠한 토큰 색(`.hbt`와 TOML).
     - 표시의 밑줄과 메시지 띠의 낱말(`문제`, `경고`, `풀리지 않음`, `힌트`), `풀리지 않음`의 오류 모양.
     - 글자를 친 뒤 다음 분석 전까지의 낡은 표시와 `텍스트: 낡음`.
     - 완성 메뉴: 실제 항목, 메모, 옆 도움말 `제공 안 됨`. 빈 목록이 오면 앞 메뉴가 닫힌다.
     - 빠른 수정 메뉴의 제목과 알림 `빠른 수정: 쓸 수 없음(…)`.
     - 4칸 파일에서 `tab`이 네 칸, TOML에서 두 칸.
     - 개요 패널:
       - 상태 줄, `쓸 수 없음(분석이 이어지지 않음)`의 라벨, `낡음` 라벨.
       - 행의 깊이, 트리의 선택으로 보이는 캐럿의 행.
       - `enter`로 그 줄에 감.

## 설계 결정과 이유

- **2부의 상태는 `Language` 하나로 묶고 `Option`으로 쥔다.**
  - 분석 서비스가 없는 뷰는 `None`이라 1부의 길이 그대로다(9.2).
  - 순수한 걸음은 `language.rs`로 떼어, gpui 없이 읽힌다.
- **장식 짓기에 번호를 붙인다.**
  - 세대만 바뀐 같은 판의 분석이 둘 오면, 두 짓기가 같은 위젯 세대를 갖는다.
  - 위젯의 세대 검사만으로는 늦게 끝난 앞 짓기가 뒤의 것을 덮을 수 있다.
- **표시 번호에서 발견 번호로 가는 표는 장식과 함께 쥔다.**
  - `QuickFixRequested::mark`는 위젯이 쥔 장식의 번호다.
  - 그래서 발견은 띠가 쥔 분석이 아니라 장식을 준 분석에서 찾아야 한다.
- **개요의 원천은 분석이 올 때 한 번 짓는다**(행, id, 부모 표).
  - `position`은 id에서 번호를 읽어 표와 견준다.
  - 트리가 묻는 일은 행 수에 비례하지 않는다.
- **캐럿의 행은 선택이나 행이 바뀔 때만 찾는다**(`CaretRow`). `Stale`에는 찾지 않는다.
- **시험의 손으로 지은 분석**
  - `analysis_example()`의 변형을 같은 글로 연 문서의 판과 줄 id로 옮긴다.
  - 입력 세대와 문맥 세대는 지금의 것으로 둔다. 레지스트리 세대는 결합한 변형이면 지금의 것으로 둔다.
  - 분석 엔티티의 갱신에서 사건을 낸다(결정 29절의 6).
  - 늦은 세대의 장식은, 그 문서를 모르는 둘째 분석 서비스 위의 뷰로 시험했다. 진짜 서비스는 새 판의 분석을 곧 발행해 결과를 가리기 때문이다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S2-G9\scope.txt base=62dd804ed9ce4ae77b36ce035d379fb9bfccb23c; 19 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 19 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 324 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 602 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1462 files outside legacy/ (1460 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 71 time(s)
[gate] Selection: owners of changed files [hbs_view_source]; crate entries [hbstudio]; readers of changed files [hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_view_source.md)]; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 763 file(s) from 23 dep-info file(s); none under legacy/, every .rs file scanned; 322 compile-time read(s) of files outside their crate, each named in its source
test result: ok. 110 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.05s
test result: ok. 91 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 전체 기록은 `D:\hbstudio-wt\g2\target\s2g9\gate1.log`에 있다.
- `110 passed`는 `hbs_view_source`, `91 passed`는 `hbstudio`의 통합 시험 대상이다.

## 계약과 다른 점, 남은 것

- **다른 점**: 위 "계획과 달라진 곳" 1~6이다. 계약 문서의 표면과 fixture는 고치지 않았다. 문서는 결정 17절대로 단계 문장과 읽기(9.14)만 고쳤다.
- **시험하지 못한 것**(9.14)
  - 완성 목록의 레지스트리 세대 검사: 같은 판에서 레지스트리 세대만 바뀐 목록을, 차례를 정해 만들 수단이 시험 틀에 없다.
  - 앞 요청의 목록을 버리는 것 자체: 끝 상태로는 가를 수 없다. 시험은 새 요청이 앞의 것을 바꾸는 것을 본다.
  - 받은 빠른 수정의 `FixStale`: 글이 바뀌면 키트가 빠른 수정 메뉴를 닫으므로 이 경우가 오지 않는다.
  - `OutlineEvent::Refused`, 위젯의 `set_decorations`와 `set_menu`의 `Err`: 이 뷰가 주는 값은 키트가 모두 받는다.
  - 눈으로 볼 것(수용 기준 3)은 소유자 확인이 필요하다.
- **남은 것**: `uses` 줄을 함께 넣는 완성 걸음은 결정 29절의 2대로 S2-G11의 몫이다.

## 의존성과 lock 변경

없다. 매니페스트와 `Cargo.lock`을 고치지 않았고, 새 외부 크레이트도 가져온 코드도 없다.

## 리드에게 요청

1. **띠의 자리**(9.14의 읽기 1): 뷰의 맨 위로 했다. `ux.md` 4.8의 "메시지 띠의 위"를 "위젯의 위"로 고쳐 적을지, 소유자 화면 확인표 1차에 올릴지 정해 달라.
2. **[출발점]의 아이콘과 색조**(읽기 2, 9)
   - 띠의 항목마다, 0인 수의 `Hint` 색조, 개요의 `낡음`과 `쓸 수 없음` 라벨.
   - `ux.md` 3절 "라벨의 아이콘" 표에 원문 뷰의 진단 띠와 개요를 더할지 정해 달라.
3. **읽기 5와 9를 받아들일지**: 빈 목록이 앞 완성 메뉴를 닫는 것, 캐럿의 행을 트리의 선택으로 보이는 것.
4. **S2-G10에 알릴 것**
   - 원문 뷰와 개요 패널에 `with_analysis`로 같은 분석 서비스를 준다.
   - 개요가 낸 `Requested`를 1부처럼 처리한다: 문서를 열고 드러낸다(9.10의 호출자의 의무).
   - 알림 수준: 지금 `hbstudio`의 `source_notice`는 `Rejected`가 아닌 알림을 모두 `Error`로 보인다. 그런데 `hbstudio.md` 49의 2부 읽기(518행)는 `CompletionUnavailable`과 `FixStale`을 `Warning`, `FixRefused`를 `Error`로 정했다. S2-G10이 맞춰야 한다.
5. **레지스트리 세대 검사의 시험**: 필요하면 레지스트리 짓기와 완성의 차례를 정할 수단을 다음 계약 행에서 정해 달라. 시험 틀의 도우미나 서비스의 시험 이음매 같은 것이다.

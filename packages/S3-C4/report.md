# S3-C4 보고
- rev: 15 | package: S3-C4 | status: done
- branch: pkg/S3-C4 | commit: feb776f97c98d232e84325da4b967fbafa7a1898 | gate: PASS

## 변경 요약

### t 줄 비교
report.md가 없었으므로 행 t의 소절도 없었다. 행 t의 커밋은 `a6bb342dd0ffa1268f550b713f8574a50ea2e3e3`이다. 행 t의 보고는 지어 쓰지 않았다. 그 보고를 받은 쪽이 이 자리에 옮긴다.

### d 디버그 모델

- **커밋.** `feb776f97c98d232e84325da4b967fbafa7a1898` (`S3-C4: 행 d: 계약 54, hbs_debug 모델의 골격과 설명 문서`). 행 t(`a6bb342`) 바로 다음 커밋이다.
  - 바꾼 경로는 범위 파일의 row d 줄 안의 17개뿐이다: `crates/hbs_debug/src/**`, `crates/hbs_debug/tests/**`, `docs/interfaces/hbs_debug.md`.

- **설명 문서 `D:\hbstudio-wt\n3\docs\interfaces\hbs_debug.md`(새로 씀).** 담은 것:
  - 근거, 공개 표면과 오류
  - 중단점 모음(3.1절), 계획에 대어 풀기의 규칙 표(3.2절), 다시 붙이기(3.3절)
  - 위치 모델(4절): 원천 넷, 실행 꼴의 단계 참조(`iter:` 포함), 계획 시계와 실행 시계, 신선도와 바탕
  - 재생의 자리와 차례와 프레임
  - 조작, 이유, 도착의 철자(5.1~5.3절)
  - 두 표 전체(5.4절 재생 30칸, 5.5절 실행 중 42칸). 칸마다 근거가 있다.
  - 그 밖의 철자(5.6절), 거울(6절), 보장(7절), 호출자가 가정하면 안 되는 것(8절)
  - 이 단계의 자리(9절), 열린 것(10절), 계획의 글자보다 더 정한 것 21개(11절), 읽은 옛 원천(12절)

- **골격.** 단계 표지는 네 자리다: `resolve_breakpoints`, `reattach`, `Replay::start`, `Live::start`. 어떤 입력에도 `Err(DebugError::NotInThisStage)`를 돌려준다.
  - 그래서 골격에는 `Replay`와 `Live`의 값이 생기지 않는다.
  - 두 타입의 메서드는 마지막 시그니처를 지닌다. 본문은 값이 없는 비공개 열거의 `match`라 닿지 않는다.

- **진짜인 몫.**
  - 철자 일곱 열거의 `ALL`과 `as_str`: `Operation`, `Unavailable`, `NotSettable`, `ReplayRow`, `Arrival`, `LiveState`, `Request`
  - 두 표의 데이터 `REPLAY_TABLE`(5×6)과 `LIVE_TABLE`(7×6), 칸을 읽는 `replay_cell`과 `live_cell`
  - 중단점 모음 `Breakpoints`: 넣은 차례, 줄마다 하나, `set`, `clear`, `remove`, `contains`
  - `GuardToken::new`와 `raw`

- **시험 37개.** 모두 `crates/hbs_debug/tests/` 아래다.
  - `skeleton/`: 네 자리가 2단계 계획 fixture `runnable_s1_boot`, `runnable_s3_cycle`, `runnable_suite` 위에서 단계 표지를 답한다. S3-N7이 없앤다.
  - `spelling/`: 철자, 차례, 판별값, 겹치지 않음, 철자의 꼴
  - `tables/`: 덮음과 차례, ux 7.1절의 규칙, S3-N7 초안 2, 낡음·멈춤·끝, 쓰지 않는 철자가 없음
  - `document/`: 문서를 `include_str!`로 읽어 5.1~5.6절이 코드의 철자와 칸과 차례까지 같은지 본다.
  - `breakpoints/`: 3.1절의 동작
  - `surface/`: 파생 trait, 시그니처, 필드

- **계획과 달라진 곳과 이유.**
  - **`Replay::start`의 인자.** 요지의 `Replay::start(plan, revision, bp)`는 `Replay::start(plan, basis, documents)`가 되었다.
    - 계획은 파일 여럿인데 `Revision`과 `LineId`는 버퍼마다다. 그래서 판과 중단점을 계획 파일 번호에 묶었다(`Basis`, `DebugDocument`).
    - 용어집의 낡음에는 "다른 DUT 프로필·벤치·대상"도 든다. 그것을 받으려고 `BasisChange::Input`을 두었다.
  - **`resolve_breakpoints`를 더했다.** 재생과 5단계의 거울이 함께 쓰는 규칙이라 함수 하나로 두었다(T-7의 뜻).
  - **`setup`·`teardown` 머리.** 그 줄은 계획 IR에 없고, 이 크레이트에는 `hbs_script` 간선이 없다(S3-C0의 매니페스트). 그래서 부르는 쪽이 `BlockHead`로 알린다(OD-79 (a)). 계획의 "입력은 계획 IR과 `LineId`뿐"이라는 읽기가 이 두 머리에서 모자랐다.
  - **주석, 빈 줄, 선언 줄.** 계획만 보는 이 크레이트는 셋을 가를 수 없다. 그래서 셋 모두 이유 하나 `not-in-plan`으로 받는다. 고르지 않은 테스트에만 있는 줄은 `not-selected`다.
  - **재생 표의 행에 `stale`과 `stopped`를 두었다.** 그래야 S3-N7 초안 4와 판정 8절의 6이 표 안에서 선다.

- **주도 세션에 넘길 요청.** 아래 "리드에게 요청"의 1~8.

## 수용 기준별 근거

행 d가 닫는 것은 공통 1~3과 행 d의 11~13이다. 행 t(4~6)와 행 p(7~10, S3-C4p로 옮김)는 다루지 않는다.

| 기준 | 근거 |
|---|---|
| 공통 1 | 커밋 하나다. 골격이 컴파일되고, 핵심 gate가 `feb776f`와 같은 트리에서 PASS다. `NotInThisStage`는 9절이 이름으로 적은 네 자리에만 있고, 9절과 2.1절이 그것을 없앨 꾸러미 S3-N7을 적는다. 행 t 커밋 홀로의 gate는 이 행이 돌리지 않았다 |
| 공통 2 | 다른 크레이트와 `fixtures/`를 고치지 않았다. gate가 `hbs_text`, `hbs_script`, `hbs_plan`, `hbs_engine`, `hbs_cli`의 시험을 돌려 통과했다 |
| 공통 3 | 바뀐 경로가 모두 범위 안이다(gate paths 단계). 매니페스트, lock, 정책, `docs/spec/`은 그대로다 |
| 11 | 1.6절의 1~4를 3.1, 3.2, 3.3, 4, 5, 6절이 덮는다. OD-79 (a)·(i), 코드 철자만, 가드 토큰은 무장 토큰이 아님, 지어낸 위치 없음(`Unplaced`, 반복은 자리가 아님), 반복을 펼치지 않음(RS-9)을 적었다. 가정 금지 넷은 8절의 처음 넷이다 |
| 12 | 네 자리의 단계 표지는 `tests/skeleton/`이 본다. 철자가 진짜이고 겹치지 않음은 `tests/spelling/`이 본다. 두 표가 공개 상수이고 칸마다 정확히 한 번, 칸은 타입으로 도착·요청·이유 셋 가운데 하나임은 `tests/tables/`가 본다. 같은 곳에서 ux 7.1절의 규칙과 "상태를 모르면 Stop 밖은 쓸 수 없음"을 본다. 요청이 토큰을 싣는다는 것은 지금 `ControlRequest`의 꼴로만 선다. 골격에 `Live` 값이 없어, 값을 보는 시험은 S3-N7이 쓴다 |
| 13 | `tests/document/`가 5.4·5.5절의 표를 되읽어 `REPLAY_TABLE`, `LIVE_TABLE`과 칸마다, 차례까지 견준다. 시험은 `hbs_plan::fixtures`의 2단계 계획만 쓴다. 크레이트를 넘는 손 기준은 더하지 않았다 |

새 시험마다 잡는 변이:
- 덮음 시험: 표의 두 항목을 바꾼 것, 한 행을 두 번 쓴 것, 칸을 읽는 자리의 셈이 틀린 것
- 문서 시험: 문서와 코드 가운데 한쪽만 바꾼 칸
- 철자 시험: 철자 바꿈, `ALL`의 차례 바뀜이나 빠짐. 새 갈래는 빠짐없는 `match`가 컴파일을 막는다.
- 겹침 시험: 이유의 철자가 조작의 철자와 같아진 것
- 규칙 시험: 진행 중의 step 요청, 모름에서 Stop 거부, 끝남에서 답이 없음, 엉뚱한 요청
- 모음 시험: 정렬, 중복, 다시 건 줄을 끝으로 옮김
- 표면 시험: 토큰 값을 잃은 것
- 골격 시험: 골격이 답을 내거나 다른 오류를 낸 것

## 설계 결정과 이유

- **정한 표면의 이름**(G 행과 물결 꾸러미가 부른다): `hbs_debug.md` 2절에 있다.
  - 중단점: `Breakpoint{Set,Lost}`, `Breakpoints`, `HeadOf`, `BlockHead`, `DebugDocument`, `Resolution{At,Moved,NotSettable,Lost}`, `NotSettable{NotInPlan,NotSelected}`, `resolve_breakpoints`, `LineMapping`, `reattach`
  - 위치: `PositionSource`, `PositionClock{Plan,Run}`, `Location{Before,End,Unplaced,NotKnown}`, `Freshness`, `Position`, `Basis`, `BasisChange{Document,Input}`
  - 조작과 표: `Operation`, `Unavailable`, `ReplayRow`, `Arrival`, `ReplayCell`, `ReplayEntry`, `REPLAY_TABLE`, `replay_cell`, `LiveState`, `Request`, `LiveCell`, `LiveEntry`, `LIVE_TABLE`, `live_cell`
  - 재생과 거울: `Replay`, `ReplayOutcome`, `GuardToken`, `RunState`, `StateReport`, `LiveInput{State,NotUnderstood}`, `ControlRequest`, `Live`
  - 오류: `DebugError{NoSuchFile,FileTwice,LineTwice,UnknownNode,NotInThisStage}`
- **작은 읽기(T-14).** 목록과 이유는 11절의 1~21이다.
- **단계 표지와 없앨 꾸러미.** 네 자리의 `DebugError::NotInThisStage`이고, S3-N7이 그 갈래와 `tests/skeleton/`을 함께 없앤다. 3단계에는 부르는 쪽이 없어서 갈래를 없애며 고칠 하류가 없다.
- **손 값.** 두지 않았다. 크레이트를 넘는 기준은 문서의 두 표다.
- **판정 8절의 6을 따름.**
  - 두 번째 Stop은 이 크레이트 어휘의 `stop-skipping-cleanup`이다. 제어 메시지 "안전 상태로"는 쓰지 않는다.
  - 끝난 실행의 Stop은 `already-ended`의 답이다.
- **읽은 옛 원천.** `legacy/crates/hbs_debug`의 `src/lib.rs`, `src/model.rs`, `src/live_model.rs`, `src/live.rs`(앞부분), `tests/contract.rs`.
  - 건진 것은 생각뿐이다: 조작 행렬과 그 시험, 붙어 사는 낡음, 위치를 지어내지 않음, 중단점의 넣은 차례와 중복 없음, 지금 자리의 중단점은 떠나는 것을 막지 않음.
  - 코드와 옛 어휘는 옮기지 않았다. 가져온 코드는 없다.
- **추측 금지에서 만난 것.**
  - 9: 정해진 줄만 지었다. `repeat`·`for each` 머리, `watch` 줄, 자리 없는 블록 머리, 인자 줄과 `in` 줄은 열어 두었다.
  - 10 (가): 판정대로 자기 어휘로 적었다. 제어 메시지와 부딪치지 않는다.
  - 10 (나): 판정대로 `already-ended`다.
  - 11: 새 상태 문구가 없다. `ux.md`를 고치지 않았다.
  - 12: 범위 밖에서 깨진 것이 없다.

## gate 출력
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S3-C4\scope.txt base=099050fda8e176fc5b607faa2dd9607b6a00cf5a; 23 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 23 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 363 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 608 include_str!/include_bytes! call(s) in 18 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1587 files outside legacy/ (1585 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 22 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 355 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_debug, hbs_text]; crate entries [hbs_text, hbs_script, hbs_plan, hbs_debug, hbs_engine, hbs_cli]; readers of changed files [hbs_debug (docs/interfaces/hbs_debug.md)]; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1252 file(s) from 32 dep-info file(s); none under legacy/, every .rs file scanned; 413 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
gate는 행 d를 커밋하기 직전의 작업 트리에서 돌았다. 대상은 23개 경로다: 행 t가 커밋한 6개와 행 d의 17개. 커밋은 그 트리를 그대로 담았고, 커밋 뒤 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것
- 계획 요지와 다른 곳은 위 "계획과 달라진 곳과 이유"에 적었다.
- 남은 것은 본문(S3-N7)과 10절의 열린 것 다섯이다. 열린 것은 아래 요청 1~5다.
- **절차의 어긋남 하나.** 포맷 검사를 한 번 토큰 스크립트를 거치지 않고 `cargo fmt -p hbs_debug -- --check`로 돌렸다. 빌드는 하지 않았고 읽기만 했다. 그 뒤의 cargo는 모두 `tools\cargo.ps1`로 돌렸다.

## 의존성과 lock 변경
없음.

## 리드에게 요청

1. **열린 중단점 줄**(10절의 1, 추측 금지 9). S3-N7 앞에 정해야 한다. 새 이유 철자나 새 입력은 모두 `hbs_debug.md`의 계약 변경이다.
   - (가) `repeat`·`for each` 줄: 안의 첫 자리 노드로 옮기거나, 새 이유로 걸 수 없음.
   - (나) `watch` 줄: 새 이유로 걸 수 없음, 또는 그 테스트의 첫 자리 노드로 옮김.
   - (다) 자리 노드가 없는 블록 머리: 옮길 곳이 없어 새 이유로 걸 수 없음.
   - (라) 인자 줄과 `in` 줄: 지금 글로는 `not-in-plan`이다. 그 명령이나 반복의 줄로 옮기려면 부르는 쪽이 그 줄을 알리는 입력이 더 든다.

2. **`setup`·`teardown` 머리를 받는 길.**
   - (가) 지금대로 부르는 쪽이 `BlockHead`로 알린다.
   - (나) `hbs_plan` 계획 IR(`PlanTest`, `FileScope`)에 그 머리 줄의 `SourceMap`을 더한다. `hbs_plan`의 계약 변경이고, `BlockHead`가 없어진다.
   - (다) `hbs_debug` → `hbs_script` 간선을 더한다. 정책은 이미 허락하고 매니페스트만 바뀐다(잠금 행). 이 크레이트가 주석·빈 줄·선언 줄도 스스로 가른다.
   - (나)와 (다)는 `Replay::start`와 `DebugDocument`의 모양을 바꾼다.

3. **큰 반복 fixture.** S3-N7 초안 6은 `repeat 1000`을 든다. 그러나 2단계 fixture의 반복은 `suite`의 `repeat 3`과 `s3_cycle`의 세 값 `for each`뿐이다. `hbs_debug`의 시험은 `hbs_script`와 `hbs_catalog`에 닿지 않아 계획을 스스로 지을 수 없다.
   - (가) `hbs_plan::fixtures`에 회차가 큰 손 계획을 더한다(S3-C4p나 계약 변경).
   - (나) 초안 6을 `iter:` 실림과 5.3절의 일의 크기 규칙으로 좁히고, 회차에 비례하지 않음은 검토가 본다.

4. **비교 한도를 넘은 다시 읽기**(10절의 3): 대응이 없을 때 중단점을 어떻게 보일지는 5단계 디버그 화면 계약에 넘긴다.

5. **`at-failure`의 step**(10절의 4): 표에서는 요청이다. 그 요청에서 엔진이 어디로 가는지는 5단계 엔진 디버그 계약의 몫이다.

6. **11절의 작은 읽기 1~21 수락.** 특히 4(step 요청도 토큰을 실음, DEB-2), 9(`not-selected`), 10(이유 둘), 11(`rounds-unknown`), 14(바탕과 `BasisChange::Input`), 16(`GuardToken(u64)`).

7. **S3-N7 지시에 넣을 것.**
   - 시험의 줄 id는 계획의 `SourceMap`이나, 같은 시험 파일 글로 지은 `hbs_text::fixtures::document_lf`에서 얻는다. `hbs_script::fixtures`에는 닿지 않는다.
   - `tests/document/`는 본문 뒤에도 남는다. 본문이 표를 바꾸면 그것은 문서와 함께 바꾸는 계약 변경이다.

8. **report.md.** 이 환경에서 보고서 파일 쓰기가 막혔다. 이 내용과 행 t의 소절을 받는 쪽이 `D:\hbstudio-wt\coord\packages\S3-C4\report.md`에 옮긴다.

## 덧붙임: 행 t의 보고(원문, 주도 세션이 붙임)

S3-C4 행 t(줄 비교)를 닫았다. 커밋은 a6bb342dd0ffa1268f550b713f8574a50ea2e3e3이고 핵심 gate는 PASS다. 작업 트리는 깨끗하다.

D:\hbstudio-wt\coord\packages\S3-C4\report.md는 쓰지 못했다. 쓰기 도구가 "Subagents should return findings as text, not write report files"로 두 번 거부했다. 그래서 지시대로 같은 내용을 아래에 싣는다. 보고서 파일에 옮기는 일은 주도 세션이 해야 한다. 지금 그 폴더에는 brief.md와 scope.txt만 있다.

---

# S3-C4 보고
- rev: 14 | package: S3-C4 | status: 행 t done(1부). 행 d는 다음 에이전트가 닫는다
- branch: pkg/S3-C4 | commit: a6bb342dd0ffa1268f550b713f8574a50ea2e3e3 (행 t, 1부) | gate: PASS

머리 줄의 커밋과 gate, 꾸러미 전체의 수용 기준 대조는 마지막 행(d)을 닫는 에이전트가 고쳐 쓴다(brief "보고").

## 변경 요약

### t 줄 비교

- **커밋.** `a6bb342dd0ffa1268f550b713f8574a50ea2e3e3` (`S3-C4: 행 t: 계약 13 넓힘, hbs_text 줄 비교`).
  - base `099050fda8e176fc5b607faa2dd9607b6a00cf5a` 위의 커밋 하나다.
  - gate는 커밋 직전의 작업 트리에서 돌렸다. 그 뒤 아무것도 고치지 않고 같은 여섯 파일을 그대로 커밋했다.
- **한 일.**
  - `crates/hbs_text/src/compare.rs`(새 파일, 골격). 들어 있는 것:
    - `pub const COMPARE_CELLS: usize = 2048 * 2048`. 진짜 값이다.
    - `pub enum LineLink { Same(LineId), Moved(LineId), Gone }`.
    - `pub enum CompareError { OverLimit { old_lines: usize, new_lines: usize }, NotInThisStage }`.
    - 두 열거 모두 `Clone, Copy, Debug, PartialEq, Eq`이고 `Display`가 없다.
    - `pub fn compare_lines(old: &TextDocument, new: &TextDocument) -> Result<Vec<LineLink>, CompareError>`. 본문은 언제나 `Err(CompareError::NotInThisStage)`다.
  - `crates/hbs_text/src/lib.rs`: 모듈을 잇고 네 이름을 다시 내보낸다. 크레이트 문서 줄도 고쳤다.
  - `crates/hbs_text/tests/skeleton/mod.rs`(새 파일): 시험 `every_comparison_answers_the_stage_error` 하나다.
    - 사례 표의 작은 쌍, 빈 글, 한도 둘레의 두 쌍(2048×2048, 2049×2048)에서 모두 `NotInThisStage`인지 본다.
    - 잡는 변이: 어느 입력에서든 `Ok`나 `OverLimit`을 돌려주거나 panic하는 골격.
    - S3-N8t가 이 모듈을 없앤다.
  - `crates/hbs_text/tests/surface/mod.rs`: 기존 시험 `every_type_is_a_comparable_value`에 두 타입을 더했다(trait을 빼면 컴파일 실패). 새 시험 다섯과 각각이 잡는 변이:
    - `the_answers_of_the_line_comparison_are_copied`: `Copy`를 빼면 컴파일 실패.
    - `the_line_comparison_has_its_listed_signature`: 시그니처가 바뀌면 컴파일 실패.
    - `the_comparison_limit_is_2048_lines_by_2048_lines`: 상수 값을 바꾸면 실패.
    - `an_over_limit_answer_carries_the_two_middle_counts`: 필드 이름이나 타입을 바꾸면 컴파일 실패.
    - `a_link_is_one_of_three_answers`: 넷째 갈래를 더하거나 두 갈래가 `LineId`를 싣지 않으면 컴파일 실패.
    - 이 시험들은 본문 뒤에도 남는다.
  - `crates/hbs_text/tests/hbs_text.rs`: `mod skeleton;` 한 줄과 머리 주석.
  - `docs/interfaces/hbs_text.md`: 새 10절을 더했다.
    - 10.1 근거, 10.2 표면, 10.3 세 낱말, 10.4 견주는 단위와 이음, 10.5 한도, 10.6 보장, 10.7 호출자가 가정하면 안 되는 것.
    - 10.8 사례(T1~T31과 I1·I2), 10.9 이 단계의 자리, 10.10 계획의 글자보다 더 정한 것.
    - 앞 절에서 고친 곳: 머리의 "하는 일"과 "상태", 1절 한 행, 2절 끝 한 문단, 5절 한 줄, 6절 두 행(표면에 없는 것, 줄 비교), 7절 두 행(줄 비교의 본문, `Display`).
- **정한 표면의 이름.** G 행 c2, S3-N8t, 계약 54를 부르는 쪽이 이 이름을 부른다.
  - `hbs_text::compare_lines`
  - `hbs_text::LineLink::{Same, Moved, Gone}`
  - `hbs_text::CompareError::{OverLimit { old_lines, new_lines }, NotInThisStage}`
  - `hbs_text::COMPARE_CELLS`
- **단계 표지의 자리와 없앨 꾸러미.**
  - 표지는 `CompareError::NotInThisStage` 한 곳(`src/compare.rs`)이고, 그것을 부르는 곳은 `tests/skeleton/mod.rs`다.
  - 없애는 것은 S3-N8t다(`hbs_text.md` 7절의 줄 비교 행, 10.9절).
  - 부르는 쪽은 그 갈래의 이름을 쓰지 않는다(10.9절).
- **작은 읽기**(T-14). 이유는 `hbs_text.md` 10.10절에 함께 적었다.
  1. 이름.
  2. 옛 글은 `&TextDocument`로 받고, 옛 줄은 `old.lines()`의 자리로 가리킨다.
  3. 답은 `Result<Vec<LineLink>, CompareError>`다. 한도를 넘은 값은 오류 갈래이고 가운데의 두 줄 수를 지닌다. 일부만 이은 답은 없다.
  4. 한도는 앞뒤 공통 줄을 뺀 가운데의 칸 수 `n' × m'`이다. 값은 2048×2048 = 4 194 304이고, 같으면 넘지 않는다.
  5. 고름의 차례는 앞부분 → 뒷부분 → 가운데다. 가운데는 (가) 가장 긺, (나) 같음이 가장 많음, (다) (옛 번호, 새 번호)를 늘어놓은 열이 사전 순으로 가장 앞섬의 차례로 고른다.
  6. `LineId`를 보지 않는다.
  7. 답은 옛 줄마다다.
  8. 부록 2 초안 3의 읽기.
  9. 두 타입에 `Copy`.
  10. 칸 하나의 일이 줄의 길이에 기대지 않는다.
  11. 이유 글은 `비교 한도를 넘음`이고 화면 글은 `쓸 수 없음(비교 한도를 넘음)` 하나다(판정 8절의 6).
  12. FB-8과의 관계.
- **읽은 옛 원천.**
  - 읽은 것:
    - `legacy\crates\hbs_doc\src\diff.rs`: 앞뒤 공통 줄을 먼저 잇고, 가운데를 반으로 나누는 재귀에서 가장 작은 나눔점으로 동점을 고르고, 메모리가 선형이다.
    - `legacy\crates\hbs_doc\tests\diff_properties.rs`: 작은 독립 표와 견주는 속성 시험.
    - `legacy\docs\interfaces\hbs_doc.md` 8.2절: 대응과 고름의 규칙.
  - 가져온 것은 두 생각뿐이다: 앞뒤를 먼저 잇는 것, 작은 글에서 독립 읽기와 견주는 속성 시험의 꼴.
  - 코드는 옮기지 않았다. 이 행은 본문을 쓰지 않는다. 옛 이름과 어휘도 쓰지 않았다.
  - 옛 것과 다른 점은 `hbs_text.md` 6절의 "줄 비교" 행에 적었다.
- **계획과 달라진 곳과 이유.**
  - 같은 길이의 공통 부분열 가운데 고르는 규칙은 추측 금지 8대로 이 행이 정했다(10.4절). 부록 2 1.5절은 이음을 "가장 긴 공통 부분열"로만 적었다.
    - (나) "같음이 가장 많은 것"은 계획에 없던 기준이다.
    - 사전 순만으로 고르면, 같은 내용의 줄이 여럿일 때 고친 곳 둘레의 줄이 번호가 그대로인 자리 대신 위쪽의 같은 줄로 뛴다. T14에서 (나)가 없으면 옛 a가 같음(3)이 아니라 옮겨짐(2)이 된다.
  - 부록 2 4.1절 초안 3은 지우거나 넣은 줄의 내용이 다른 글에 남지 않을 때만 선다. 그래서 보장을 그 꼴(10.6절의 7)로 적고, 같은 내용의 경우를 T9, T10으로 적었다.
  - 한도를 넘은 값에는 앞뒤에서 이었을 줄도 넣지 않는다(10.5절의 4). 계획의 "한도를 넘었다는 값"을 글자대로 읽은 것이다.
- **주도 세션에 넘길 요청.** 아래 "리드에게 요청".

## 수용 기준별 근거

행 t의 기준과 공통 기준의 행 t 몫이다. 행 d와 꾸러미 전체의 대조는 마지막 행이 쓴다.

| 기준 | 근거 |
|---|---|
| 1. 행마다 커밋 하나, 골격 컴파일, 표지는 문서가 이름 적은 자리만, 행 t 커밋에서 홀로 핵심 gate 통과 | 커밋이 하나다. 표지는 `CompareError::NotInThisStage` 한 곳이고, 7절의 줄 비교 행과 10.9절이 그 자리와 없앨 꾸러미(S3-N8t)를 적는다. 이 커밋의 트리에서 핵심 gate가 PASS다 |
| 2. 1·2단계 시험이 기대값 그대로 통과, `fixtures\` 불변 | 기존 시험 본문은 그대로다. 더한 것은 모듈을 잇는 줄, `surface`의 새 시험, 기존 시험 하나의 두 줄뿐이다. 핵심 gate가 `hbs_text`, `hbs_script`, `hbs_plan`, `hbs_debug`, `hbs_engine`, `hbs_cli`의 시험을 돌렸다. `fixtures\` 아래는 그대로다 |
| 3. 바뀐 경로가 모두 범위 안 | 바뀐 경로는 여섯이고 모두 범위 파일의 row t 줄 안이다: `crates/hbs_text/src/{lib.rs,compare.rs}`, `crates/hbs_text/tests/{hbs_text.rs,skeleton/mod.rs,surface/mod.rs}`, `docs/interfaces/hbs_text.md`. gate의 paths 단계가 6개를 모두 받았다 |
| 4. 새 절이 표면, 세 낱말, 단위, 이음, 한도와 이유 글, 보장, 가정하면 안 되는 것, 근거를 적고 7절이 그 절과 S3-N8t를 가리킨다 | 10.1 근거, 10.2 표면, 10.3 세 낱말, 10.4 단위와 이음, 10.5 한도와 비용, 10.6 보장 열둘, 10.7 가정하면 안 되는 것. 7절의 "줄 비교의 본문" 행이 10절과 S3-N8t를 가리킨다 |
| 5. 사례 표가 세 낱말의 경계와 한도를 넘는 경우를 든다 | 10.8절에 있다. 자기와의 비교 T1, 넣기 T2·T3, 지우기 T4, 고치기 T5·T6, `move_lines` T7·T8, 같은 내용의 줄 T9~T15, LF와 CRLF T17, 끝 줄바꿈 T18, BOM T19·T20·T22, 홀로 있는 CR T21, 빈 글 T16·T23·T24, 한도 T25~T31, id를 보지 않음 I1·I2. 초안 1~5가 어디서 서는지는 10.9절이 적는다 |
| 6. 골격이 어떤 입력에도 표지, 한도 상수는 진짜 값, 시험이 있다, 기존 표면 그대로 | 표지는 `tests/skeleton/`이 보고, 상수 값은 `tests/surface/`의 `the_comparison_limit_is_2048_lines_by_2048_lines`가 본다. 기존 표면과 그 파생 trait은 고치지 않았다 |

## 설계 결정과 이유

결정 전체는 `hbs_text.md` 10.10절의 열두 행이다. 요지는 넷이다.

- **옛 쪽의 꼴.** 옛 글을 `&TextDocument`로 받으면 두 소비자가 한 꼴로 받는다. 결과 뷰는 `StepRef`의 줄 번호로 찾고, 다시 붙이는 쪽은 옛 스냅샷의 `LineId`로 찾는다.
- **한도가 세는 것.** 한도는 가운데의 칸 수를 센다. 그래서 고치지 않은 큰 문서와 고친 곳이 한 덩어리인 문서는 가운데의 일 없이 답한다.
  - 2048×2048이면 저장소의 가장 긴 `.hbt`(68줄)의 서른 배 파일에서 첫 줄과 끝 줄을 함께 고쳐도 답한다.
  - 칸마다 4바이트를 써도 16 MiB다.
- **고름의 차례.** 결정적이고, 이음 전체가 가장 긴 공통 부분열인 것을 지키며, 같은 내용의 줄에서는 번호가 그대로인 이음을 고른다.
- **본문의 방법.** 구현 방법은 S3-N8t가 정한다. 문서는 비용의 묶음(10.5절의 5)만 적었다.

## gate 출력

`powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\S3-C4\scope.txt`. 커밋 직전의 작업 트리에서 돌렸고, 그 트리는 커밋한 트리와 같다.

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S3-C4\scope.txt base=099050fda8e176fc5b607faa2dd9607b6a00cf5a; 6 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 6 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 356 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1572 files outside legacy/ (1570 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 5 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 348 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_text]; crate entries [hbs_text, hbs_script, hbs_plan, hbs_debug, hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1230 file(s) from 32 dep-info file(s); none under legacy/, every .rs file scanned; 412 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 로그: D:\hbstudio-wt\n3\target\s3c4t\gate1.log

## 계약과 다른 점, 남은 것

- 남은 것은 줄 비교의 본문(S3-N8t)이다. 행 d(계약 54)는 이 커밋에 없다.
- `spec/glossary.md`의 "기록의 줄"은 이미 이 뜻이라 고칠 것이 없다.
- `ux.md`는 고치지 않았다. 새 상태 낱말이 없다.

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, `tools\policy\`를 고치지 않았다.

## 리드에게 요청

1. **(나) 기준의 수락**(10.10절 5).
   - 같은 길이의 공통 부분열 가운데 같음이 가장 많은 것을 고르는 기준은 계획에 없던 것이다.
   - 받지 않으면 (다)만 남는다. 그때 답이 바뀌는 사례는 T14다(옛 a가 같음(3) → 옮겨짐(2)).
   - T13은 (가)가 (나)보다 앞섬을 보이는 사례라서 (나)가 없으면 뺀다.
2. **FB-8의 읽기**(10.10절 12).
   - 같은 내용의 줄이 여럿이면 "충돌"을 보이지 않고 적어 둔 규칙으로 고른다.
   - 이렇게 읽었다: FB-8의 "첫 번째 일치 선택" 금지는 줄 하나를 찾는 일에 대한 것이고, 줄 비교는 계획이 결정적인 고름을 요구했다(추측 금지 8).
   - 다르게 읽으면 답에 후보 표시를 더하는 계약 변경이 필요하고, 그 변경은 G의 `LinkState`에도 닿는다.
3. **초안 3의 읽기**(10.10절 8).
   - S3-N8t의 지시에는 부록 2 4.1절의 초안 3을 10.6절의 7대로 적어 주기를 바란다. 곧 그 내용이 다른 글에 남지 않을 때만 선다고.
   - 글자대로 쓰면, 같은 내용의 줄을 지우거나 넣는 임의 편집에서 시험이 틀린다(T9, T10).
4. **G 계획의 맞춤**(L-11).
   - G 계획 D-15와 4.7절의 `쓸 수 없음(비교 한도)`를 `쓸 수 없음(비교 한도를 넘음)`으로 바꾼다.
   - G 행 c2가 알아야 할 것: 한도를 넘은 값에는 줄마다의 답이 없다(10.5절의 4). 그래서 그 비교의 결과 행은 모두 `쓸 수 없음(비교 한도를 넘음)`이고, 앞뒤의 같은 줄에도 링크가 없다.
5. **S3-N8t의 범위.**
   - 고칠 곳: `crates/hbs_text/src/compare.rs`, `tests/skeleton/`(없앤다), 새 시험 모듈(예: `tests/compare/`), `tests/hbs_text.rs`의 모듈 줄, `hbs_text.md`(7절 줄 비교 행, 9절이나 10.9절).
   - 시험의 짜임은 10.9절에 적었다.
6. **G 크레이트.** `hbs_workspace`, `hbs_view_source`, `hbstudio`는 `hbs_text`의 기존 표면만 쓰고, 이 커밋은 그 표면을 바꾸지 않았다. gpui worktree의 전체 gate는 병합 때 주도 세션이 본다.

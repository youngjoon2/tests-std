# AIC-F 보고 (수정 회차 2)
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-F | status: done
- branch: pkg/AIC-F | commit: bc5a7594e86e257c291d1843c8fbe5f50bcef146 | gate: PASS
- 앞 보고: `report-r1.md`(164a8f6e), `report-r2.md`(b9b9b768).
- 이 회차의 커밋:
  - eb9510a9: 본문.
  - bc5a7594: scans 고침. `사실을 쓰지 못함`의 멤버 글에 전송 필드 이름 `started_utc`를 그대로 쓰지 않는다.

## 변경 요약

### fix.md의 번호마다 한 일

- **H1 `get_record`. 고침.**
  - 증거 글:
    - `hbs_view_results`에 `pub fn tests_evidence_in(lang, &RunResults) -> Vec<Vec<String>>`를 더했다.
    - 접은 기록의 테스트마다, 그 판정 줄 아래에 보기가 그리는 증거 행의 글을 준다. 글은 보기의 `words::evidence`, 줄마다 판정 사건을 고르는 법은 그리기와 같다.
    - 사건을 줄의 step으로 모으는 코드를 `verdict_events`로 나눴다. 그리기(`record::read`)와 새 함수가 함께 부른다.
    - 끝 상태의 낱말은 `pub use words::end as end_state_text_in`로 공개했다.
  - 테스트 id:
    - `hbs_record::test_ids`(CSV 내보내기의 읽기)를 `pub`으로 하고 다시 내보냈다.
    - `hbs_runs::RunResults::test_id(&StepRef) -> Result<Option<Name>, ExportFailure>`가 기록의 입력 사본에 그 읽기를 한다.
  - 조립:
    - 이력의 id를 `Runs::read_record`로 읽는다. 결과 보기를 바꾸지 않는 읽기다.
    - 쪽(32개, `offset`)의 테스트마다 넷을 싣는다: 판정 낱말(`aborted_by_end_in`·`verdict_text_in`, 철자는 판정 축), CSV의 id, 증거 행 글(두 언어의 짝), 그리고 끝 상태(보기의 낱말과 `EndState` 철자).
    - 끝이 남긴 테스트는 그 뒤에 `미평가` 낱말과 빈 증거로 온다. `exit_code`는 결과 패널 이력 행의 값이다.
  - 이력에 없는 id는 `쓸 수 없음(기록 없음 {id})`이다.
- **H2 `list_packs`. 고침.**
  - `hbs_view_packs`가 팩 관리자의 `state()`를 `pack_state_text_in`으로, `problems::label`을 `registry_problem_text_in`으로 공개한다.
  - 조립은 레지스트리의 팩과 자리마다 하나씩 싣는다(관리자의 행과 같음). 철자는 `PackState::as_str`, 짝은 관리자의 낱말이다.
  - 문제는 관리자가 `레지스트리 · ` 뒤에 보이는 글의 짝이다.
  - 레지스트리를 읽는 동안은 관리자처럼 `찾는 중`이다.
  - fixture `hbs_view_packs::fixtures::rows`(목록 행의 글)를 시험용으로 더했다.
- **H3, H4. 받음.** 계약 3.3절(`stops_at`의 `{"unavailable"}`, `{"unknown"}`)과 3.4절(`connection` | `device` | `channel`)은 수정 회차 1에서 이미 그 말로 적었다. 바꾼 것은 없다.
- **그 밖.** 트리에 `이 판에서 지을 수 없는 사실`이 없다. `not_given`을 지웠고, 계약 59의 상태 줄도 고쳤다.
- **문서:**
  - `hbs_control_mcp.md`: 상태 줄, 9절의 시험.
  - `hbstudio.md`: 「수정 회차 2의 사실」.
  - `hbs_runs.md`: `test_id`.
  - `hbs_record.md`, `hbs_view_results.md`, `hbs_view_packs.md`: 「AI 조작」 절을 새로 썼다.

## 수용 기준별 근거

| 기준 | 상태 | 근거 |
|---|---|---|
| 1 `이 판에서 지을 수 없는 사실`이 없음 | 충족 | `git grep`에 없음. `not_given`을 지웠다 |
| 2 `get_record`·`list_packs`의 앱 시험 | 충족 | `aic_f::views::a_record_is_the_results_views`, `aic_f::views::the_packs_are_the_pack_managers` |
| 3 뷰의 그리기 시험 | 충족 | gate가 `hbs_view_results`, `hbs_view_packs`를 바뀐 파일의 주인으로 골라 그 시험을 모두 돌렸다(통과). 그리기 코드는 사건 모으기를 함수로 나눈 것뿐이다 |
| 4 핵심 gate, 변이 | 충족 | 아래 |
| 5 남는 것 없음 | 충족 | 열두 사실 모두 지었다. `aic_f` 시험 23개 모두 통과 |

### 새 시험과 각 시험이 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| `aic_f::views::a_record_is_the_results_views` | 결과 보기가 그리는 테스트 행과 다른 판정 낱말, 보기의 것이 아닌 증거 행, 한 언어만의 증거, CSV 내보내기와 다른 id, 빠진 끝 상태 |
| `aic_f::views::the_packs_are_the_pack_managers` | 관리자의 행과 다른 상태 낱말이나 문제 글, 빠진 팩·자리 |

## 설계 결정과 이유

- **증거 행의 차례.** `tests_evidence_in`은 그리기가 쓰는 사건 맵을 같은 함수(`verdict_events`)로 짓는다. 테스트의 판정 줄 차례로 하나씩 꺼내므로, 반복 회차의 같은 줄도 그리기와 같은 사건을 받는다. 테스트끼리는 step이 겹치지 않아, 테스트를 파일별로 묶어 그리는 차례와 상관없이 같은 행이 된다.
- **테스트 id의 실패.** 입력 사본이 없거나 id 줄이 둘이면 CSV 내보내기처럼 실패한다. 카드는 그 실패의 글로 `수행하지 못함`이다. `null`(id 없음)로 채우지 않는다.
- **팩의 자리 철자.** 레지스트리의 `PackPlace::as_str`를 사실의 `PackPlace`로 옮긴다. 모르는 철자는 `사실을 쓰지 못함`이다.

## gate 출력

```
[gate] Paths: 58 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 841 file(s) outside tests/ and src/fixtures/
[gate] Scans: 3287 files (3275 text, 12 binary and not read, 0 unreadable); 14 banned terms; 197 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Selection: owners of changed files [hbs_assist, hbs_record, hbs_runs, hbs_view_bench, hbs_view_packs, hbs_view_results, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_control_mcp, hbs_assist, hbstudio]; readers of changed files [hbs_assist (fixtures/s10/control/look.operate), hbs_control_mcp (fixtures/s10/control/look.operate), hbs_view_conversation (fixtures/s10/control/look.operate), hbs_wire (fixtures/s10/control/look.operate), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2465 file(s) from 67 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 704 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 bc5a7594의 트리로 돌았다(작업 트리 깨끗함).

## 계약과 다른 점, 남은 것

없음. 앞 회차들의 사실 타입·계약 변경은 판정(G1~G8, H1~H4)대로다.

- 새 공개 이름이 넷이다: `tests_evidence_in`, `end_state_text_in`, `pack_state_text_in`, `registry_problem_text_in`. 그리기에 쓰던 같은 함수를 공개한 것이다.
- 정책 목록(`wire-fields.txt`)에 새 결과 멤버(`documents_outside`, `stops_at`)를 넣는 것은 리드의 몫이다(`tools/README.md`).

## 의존성과 lock 변경

없음.

## 리드에게 요청

없음.

REPORT AIC-F bc5a7594e86e257c291d1843c8fbe5f50bcef146 gate=PASS

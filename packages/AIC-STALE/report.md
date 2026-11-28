# AIC-STALE 보고
- rev: 18 | package: AIC-STALE | status: done
- branch: pkg/AIC-STALE | commit: 16cb8bc4bd3982dd461aafc11273a2bbe21daa60 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **모델(`hbs_assist`)**
  - `NewFileRow::stale`(새 공개 필드)를 더했다.
  - `Assist::new_file_stale(card)`
    - 분석을 보이는 행을 낡게 한다. 표시(`notes`)는 그대로 두고, 수락할 수 없게(`selectable` 거짓) 하고, "모두 수락"에서 뺀다(`individual` 거짓, `bulk_available`을 다시 센다).
    - 분석 전인 행, 이미 낡은 행, 없는 카드에는 `false`를 돌려주고 아무것도 바꾸지 않는다.
  - `assess_new_file`이 분석을 받으면 낡음이 풀린다.
  - `NewFileRow::shows(분석)`: 그 행이 지금(낡지 않고, 분석이 왔고) 그 분석을 보이는지다. 그 분석이 행에 줄 표시, 수락 가능 여부, 개별 확인이 모두 같아야 한다.
- **조립(`hbstudio`, `assembly_assist_review.rs`)**
  - 행마다 분석이 읽은 입력(`NewFileInputs`, 아래 표)과 분석이 도는지(`Analysing`), 분석 번호를 지닌다.
  - 문서, 작업공간 문맥, 프로젝트, 레지스트리의 사건마다 `refresh_new_files`가 지금 입력과 견준다. 다르면 다음을 한다.
    - 곧바로 `new_file_stale`을 부른다.
    - 그 갱신의 사건을 분석 서비스가 다 받은 뒤(`cx.defer`), 처음 분석한 길(`review_new_file`: `review_context`, `assess_new`)로 배경에서 다시 분석한다.
  - 한 행의 분석은 한 번에 하나다. 끝난 분석은 다음 둘을 모두 만족할 때만 행에 준다(`new_file_analysed`).
    - 그 행이 마지막으로 청한 번호다.
    - 그 분석이 읽은 입력이 지금 입력과 같다.
    그렇지 않으면 버리고, 입력이 바뀌었으면 지금 입력으로 다시 분석한다.
  - 검토가 더는 제안하지 않는 카드는 `ReviewChanged` 때 잊는다(`forget_new_files`).
  - 수락(`write_new`)
    - 다시 한 분석이 행이 보인 분석(`shows`)과 다르면 쓰지 않는다. 그 까닭을 알리고, 그 분석을 행에 보인다(`new_file_seen`). 수락이 읽은 입력이 지금 입력일 때만 그렇게 한다.
    - 알림의 글은 셋 가운데 하나다.
      - 그새 대상 자리에 파일이 생겼으면 `파일이 이미 있음 {경로}`.
      - 분석이 거부했으면 그 거부의 글.
      - 그 밖에는 `검토 기준이 바뀜`.
    - 따로 있던 "그새 생긴 파일" 확인은 분석의 첫 확인과 겹쳐서 지웠다.
    - 쓰기 직전에 생긴 파일(`publish`의 `Absent`)도 행에 `파일이 이미 있음`으로 보인다.
  - 낡은 새 파일 행의 [수락]은 대화 알림 `낡음`으로 거부한다(`review_action`). "모두 수락"은 지금처럼 `selectable && !individual`만 받으므로 낡은 행은 들지 않는다.
  - 구독: `assist_events`에 `ContextEvent`, `ProjectEvent`, `RegistryEvent`를 더했다. 문서 사건에는 `refresh_new_files`를 더했다.
- **뷰(`hbs_view_review`)**
  - 낡은 새 파일 행: 목록에는 첫 표시 대신 `낡음`을 아이콘 `Refresh`와 함께 보인다. 상세에는 출처 줄 다음에 같은 줄을 보인다.
  - [수락]의 꺼짐 이유는 `분석이 낡음` / `Stale analysis`다(`accept_refusal`로 나눴다).
- **사실 글**
  - `assembly_operate_run.rs`의 `unwritable("stops_at")`를 `unwritable("breakpoint.stops_at")`로 고쳤다. bc5a7594의 `record.started_utc`와 같은 꼴(멤버를 지닌 것과 함께)이다. `unwritable`의 문서 주석에 그 규칙을 적었다.
  - `tools/policy/wire-fields.txt` 끝에 주석 한 줄과 `documents_outside`, `stops_at`을 더했다. 다른 줄은 그대로다. gate의 훑기가 199개 이름(전 197개)으로 통과했다. 걸린 다른 자리는 없었다.
- **문서**
  - `hbs_assist.md`: 골격, 「새 파일의 제안」의 「낡음」과 「본 분석으로 수락」, 시험.
  - `hbs_view_review.md`: 「낡은 새 파일」.
  - `hbstudio.md`의 「AI 조작의 조립」: 「새 파일 제안의 낡음」(아래 표), 「본 분석으로 수락」, 「사실 글의 멤버」, 시험.
- **시험**
  - 새 시험 셋.
  - `tests/aic_a` 고침: 대화 열기를 `operating`으로 나눴고, 도움 함수를 `pub(crate)`로 했다. 그새 생긴 파일 위의 수락 뒤 행이 `파일이 이미 있음`을 보이고, 훑기 뒤 다시 분석되어 수락됨을 본다.

### 분석이 읽는 입력과 그것을 바꾸는 사건 (판단 2)

출처는 코드다(`assess_new` → `Check::new`(`ReviewContext::roots`) → `assess_at` → `ReviewContext::compare_inputs` → `derived::review_plan`).

| 분석이 읽는 입력 | 코드의 자리 | 그것을 바꾸는 사건 | 키의 몫 |
|---|---|---|---|
| 작업공간 문맥의 DUT 프로필 | `compare_inputs`의 `self.context.dut`, `review_plan(.., dut, ..)` | `ContextEvent::Changed`(DUT 고르기, 되살림) | `ContextSnapshot::dut`의 값 |
| 레지스트리 | `ReviewContext::ready`(`review_context`는 `Ready`일 때만) | `RegistryEvent::Changed`(폴더 열기·닫기·새 훑기 뒤 다시 짓기, 프로젝트 파일·팩 자리 파일의 저장) | `Registries::state`의 같음(`Arc::ptr_eq`) |
| 열린 폴더, 훑기의 끝과 온전함, 프로젝트의 테스트 파일(계획의 뿌리), 대상의 자리 | `roots()`의 `ProjectState::Ready`·`ScanState::Complete`·`files()`, `new_file`의 `folder_root` | `ProjectEvent::Changed`(열기·닫기, 훑기 시작과 끝) | 뿌리, 훑기 번호(`ProjectSnapshot::generation`), 온전함 |
| 저장된 바이트: 프로필 사슬, 절차 파일과 가져온 파일, 탭이 열지 않은 테스트, 대상 자리에 파일이 있는지 | `Beside` 읽기, `roots()`의 `read_input_limited`, `assess_new`의 `symlink_metadata` | `ProjectEvent::InputsChanged`(모든 저장, 훑기의 끝, 폴더 바꿈) | `Project::inputs` |
| 열린 테스트 문서의 글(뿌리이고 파일 대신 읽음), 저장 안 된 DUT 프로필 문서의 글(파일 대신 읽음) | `roots()`의 `open`, `dirty_inputs` | `DocumentEvent`(편집, 열기, 닫기, 저장으로 저장 안 됨이 풀림) | (id, 경로, 판) |

분석이 읽지 않아 행을 낡게 하지 않는 것은 다음이다.
- 벤치 파일과 대상의 고름. 같은 `ContextEvent`이지만 `dut`가 같으면 그대로다.
- 다른 종류의 열린 문서(벤치, 시뮬레이션 모델, 팩 기술 파일 같은 것)와 그 저장 안 된 편집.
- 설정, 실행 상태, 대화, 검토의 다른 행.

## 수용 기준별 근거

| 기준 | 상태 | 근거 |
|---|---|---|
| 1 DUT 프로필을 바꾸면 `낡음`, 수락 불가, 모두 수락에서 빠짐(창 없는 앱 시험) | 충족 | `tests/aic_stale`의 `a_new_file_row_goes_stale_with_what_its_analysis_reads`. 없는 프로필을 고르면, 같은 갱신 안(다음 분석 전)에 두 행 모두 `stale && !selectable && !individual`이고 `!bulk_available`이며 표시는 앞 분석의 것 그대로다. 그려진 창에 `status:refresh.svg:낡음`이 있다. 조용한 행의 수락은 알림 `낡음`이고, "모두 수락"과 함께 아무 파일도 쓰지 않는다 |
| 2 다시 분석이 끝나면 지금 문맥의 분석을 보이고 낡음이 풀림, 잇단 두 바뀜은 마지막 것만 | 충족 | 같은 시험. settle 뒤 두 행은 `analysed && !stale`이고 `쓸 수 없음(검사할 수 없음)`을 보인다. 그다음 `ecu_a`, 다른 없는 프로필을 두 갱신으로 잇달아 고른다. `ecu_a`의 분석은 둘째 고름 뒤에 끝나지만 버려지고, 마지막 행은 둘째의 분석이다. `ReviewChanged`마다 기록한 행에 "낡지 않고 수락 가능한" 행(`ecu_a`의 분석)이 없다. 차례는 사건(갱신, `defer`, run_until_parked)으로 정했고 sleep은 없다 |
| 3 분석이 읽지 않는 입력의 바뀜은 낡게 하지 않음 | 충족 | 같은 시험. 벤치 파일을 고르면 검토 스냅숏이 `Arc::ptr_eq`로 그대로이고(낡지 않았고 다시 분석하지 않았다), settle 뒤에도 같다. 문맥의 `bench`는 바뀌었다 |
| 4 수락 때의 다시 분석이 보인 분석과 다르면 쓰지 않음 | 충족(고쳤다. 전에는 확인한 위험이 있으면 다른 위험이 늘어도 썼고, 행도 바꾸지 않았다) | 같은 시험. `ecu_a`에서 전원 넣는 줄이 하나인 행(`needs deep_sleep` 테스트는 건너뜀)이 있다. 디스크의 프로필에 `deep_sleep`을 더한다(앱이 모르므로 행은 낡지 않음). 그 상태로 확인 수락을 한다. 파일이 없고, 알림은 `검토 기준이 바뀜`이며, 행은 전원 넣는 줄 둘을 보인다(개별 확인, 낡지 않음). 그 행을 다시 확인 수락하면 바이트가 같게 쓰인다. `tests/aic_a`: 그새 생긴 파일 위의 수락 뒤 행이 `File already exists`이고 수락할 수 없다 |
| 5 전송 필드 이름을 그대로 싣는 사실 글이 없음, 두 이름이 정책에 있음, 훑기 통과 | 충족 | `git grep`으로 hbs_wire 밖 `.rs`에 `"stops_at"`·`"documents_outside"`(따옴표 꼴 포함)가 없다. `wire-fields.txt`에 두 줄이 있다. gate의 Scans 줄은 `199 wire field names`이고 통과했다 |
| 6 핵심 gate PASS, 새 시험마다 잡을 변이 | 충족 | 아래 |

### 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| `hbs_assist` `operate::tests::a_new_file_row_is_stale_until_its_next_analysis_and_shows_only_its_own` | 낡은 행이 수락 가능하거나 "모두 수락"에 남음. 낡은 행이 보이던 분석의 표시를 버림. 분석 전 행을 낡게 함. 다음 분석이 낡음을 풀지 않음. `shows`가 다른 위험, 위험 없음, 거부를 같은 분석으로 침. 낡은 행을 지금 분석을 보이는 행으로 침 |
| `hbs_view_review` `tests::a_stale_new_file_says_its_analysis_is_stale` | 낡은 새 파일의 [수락] 이유를 `원문이 바뀜`(문서가 없는데)이나 `수락할 수 없는 조각`으로 말함. 다른 언어나 다른 축의 낱말 |
| `hbstudio` `aic_stale::a_new_file_row_goes_stale_with_what_its_analysis_reads` | 넣어서 실패를 확인하고 되돌린 변이 넷(아래), 그 밖에 낡은 행이 그려지지 않음과 다음 분석이 오지 않음 |
| `hbstudio` `aic_a::…`(고침) | 거부된 수락의 행이 이미 아닌 분석을 계속 보임 |

`aic_stale`에 넣어 보고 되돌린 변이 넷이다. 저마다 다른 단언이 실패했다.
- M4 `refresh_new_files`가 낡게 하지 않음. 169행 "stale at once"가 실패했다.
- M1 입력 키에 작업공간 문맥의 세대를 넣음(벤치 고르기도 낡게 함). 154행 "no row went stale"이 실패했다.
- M2b 끝난 분석의 입력이 바뀌었는데도 행에 주고 다시 분석함. 최종 상태는 맞지만 기록이 220행 "the analysis of ecu_a was shown after the later choice"로 실패했다.
- M3 수락이 본 분석을 견주지 않음. 247행 "an analysis the person did not see is not written"이 실패했다. `aic_a`도 알림 글에서 실패했다.

## 설계 결정과 이유

- **문맥은 조립이 공개 표면으로 짓는 키다.** `ReviewContext::is_current`는 문맥 스냅숏 전체(벤치와 대상 포함)와 모든 열린 문서의 판을 비교한다. 그래서 그대로 쓰면 판단 2를 어긴다. `hbs_workspace`는 범위 밖이므로 분석이 받는 입력을 조립이 사건의 원천(문맥, 레지스트리, 프로젝트, 문서)에서 직접 짓는다(위 표).
- **저장된 바이트는 입력 세대로 본다.** 계획이 디스크에서 어느 파일을 읽는지(사슬, 절차, 가져온 파일)는 읽어야 안다. 분석 서비스도 읽은 것을 입력 세대 하나로 지닌다(`Beside::new(inputs)`). FX-PRJ의 프로젝트 검사도 같은 세대로 낡음을 정한다. 그래서 분석이 닿지 않는 파일(예: 벤치 파일)을 저장해도 행은 낡고 다시 분석된다. 반대 방향(바뀐 바이트를 놓쳐 낡은 분석을 지금 것으로 보임)은 정직성 위반이라 이쪽을 골랐다. 「남은 것」 1에 적는다.
- **저장 안 된 DUT 프로필 문서는 모두 입력이다.** `dirty_inputs`가 모든 저장 안 된 테스트·DUT 프로필 문서를 파일 대신 읽게 준다. 그 가운데 계획이 닿는 것은 사슬을 읽어야 안다.
- **다시 분석은 `defer` 뒤에 시작한다.** 분석 서비스가 같은 사건으로 제 문맥, 레지스트리, 세대 사본을 고친다. 그 다음에 `review_context`를 받기 위해서다. 구독 차례에 기대지 않는다.
- **한 행에 분석 하나, 번호와 입력으로 결과를 거른다.** 끝난 분석이 마지막으로 청한 번호이고 그 입력이 지금 입력일 때만 행에 준다. 그래서 잇단 바뀜은 마지막 것만 남고, 앞 분석이 늦게 와도 덮지 않는다. 대화가 바뀌어 카드 번호가 다시 1부터 시작해도 번호가 옛 결과를 막는다. 타이핑처럼 잇단 바뀜에서도 배경 분석은 행마다 하나다.
- **낡은 행은 앞 분석의 표시를 지닌다.** 검토 행의 낡음(`invalidate_revisions`)과 같다. 다만 목록에는 첫 표시 대신 `낡음`을 앞세워 보인다. 모델이 `notes`에 `ReviewRefusal::Stale`을 넣지 않고 `stale` 깃발로 두는 것은 상세에 두 번 나오지 않게 하기 위해서다. 아이콘은 키트의 낡은 파생 보기 모양(`DERIVED_STYLES`의 `Refresh`)이다.
- **"본 분석"의 같음은 행에 보이는 것으로 정한다.** 표시(낱말과 원문), 수락 가능, 개별 확인이다(`NewFileRow::shows`). 사람이 본 것이 그것이기 때문이다.

## gate 출력

```
[gate] START scans
[gate] Scans: 3288 files (3276 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 861 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_assist, hbs_view_review, hbstudio]; crate entries [hbs_view_conversation]; readers of changed files [hbs_view_conversation (docs/interfaces/hbs_assist.md), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1663 file(s) from 52 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 455 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate는 커밋한 내용 그대로의 작업 트리에서 돌았다. 그 뒤 바꾼 것은 없다.
- 시험 수: `hbs_assist` 43+4, `hbs_view_review` 5, `hbstudio` lib 18, 통합 353, example 1, `hbs_view_conversation` 26, `hbs_bench` 5+251.
- Paths 줄은 `16 changed path(s) authorized`다.

## 계약과 다른 점, 남은 것

1. **저장된 바이트의 낡음은 입력 세대 단위다.** 분석이 읽지 않는 파일(벤치 파일 같은 것)의 저장도 세대를 올리므로 행이 낡고 다시 분석된다. 저장이 계획이 닿는 파일인지는 그 파일을 읽어야 안다. 더 좁히려면 분석이 읽은 파일의 목록이 `ReviewContext`에서 나와야 한다(`hbs_workspace`, 범위 밖). 저장 안 된 DUT 프로필 문서의 편집도 같은 까닭으로, 고른 프로필의 사슬 밖이어도 행을 낡게 한다.
2. **앱이 모르는 바뀜은 사건이 없다.** 앱 밖에서 고치거나 만들거나 지운 파일이 그렇다. 행은 수락 때의 다시 분석이 알아챌 때까지(본 분석으로 수락), 또는 앱이 아는 바뀜(저장, 훑기)이 올 때까지 그대로다. 그새 생긴 파일 위의 수락 뒤 행은 `파일이 이미 있음`을 보인다. 그 파일이 앱 밖에서 지워져도, 훑기처럼 앱이 아는 바뀜 전까지는 그대로 수락할 수 없다.
3. **열린 테스트 문서의 편집마다 새 파일 행이 낡고 다시 분석된다.** 열린 테스트는 계획의 뿌리라 분석이 읽는다. 다시 분석은 행마다 한 번에 하나라 쌓이지 않는다. 하지만 분석 하나가 프로젝트의 열지 않은 테스트를 디스크에서 모두 읽는다(지금 검토의 수락과 같은 비용이다).
4. 사실 글은 `breakpoint.stops_at`이다. `set_breakpoint`의 결과에는 `stops_at`을 지닌 멤버가 없어서, `record.started_utc`처럼 그 결과가 말하는 것(중단점)을 앞에 두었다. 같은 함수의 `unwritable("line")`은 전송 필드 목록에 없는 흔한 이름이라 그대로 두었다.
5. 실제 창의 모양(목록 행의 `낡음`과 아이콘, 상세의 줄)은 소유자 확인 필요다. 창 없는 시험은 상태 선택자만 본다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`은 그대로다.

## 리드에게 요청

1. **문서 꾸러미에 옮길 화면 글**(`ux.md` 8.1절 「새 파일의 제안」과 3절 「AI 조작의 이유 글」, 설명서 「변경 검토」의 「AI가 제안한 새 파일」).
   - 분석이 읽은 것이 바뀌었을 때(DUT 프로필, 팩, 프로젝트의 파일과 훑기, 열린 테스트, 저장 안 된 DUT 프로필, 저장) 검토 목록의 새 파일 행은 첫 표시 대신 `낡음` / `Stale`을 아이콘 `Refresh`와 함께 보인다. 상세에는 출처 줄 다음에 같은 줄이 오고, 그 아래 보이던 분석의 표시가 그대로 온다.
   - 낡은 동안 행은 수락할 수 없고 "모두 수락"에 들지 않는다. [수락]의 이유는 `쓸 수 없음(분석이 낡음)` / `Unavailable (Stale analysis)`다.
   - 다시 분석한 결과가 오면 행이 그것을 보인다. 벤치 파일과 대상의 고름은 행을 낡게 하지 않는다.
   - 낡은 행을 수락하려 하면 대화 알림 `낡음`이 나온다.
   - 수락 때의 분석이 행이 보인 것과 다르면 쓰지 않는다. 대화 알림은 `검토 기준이 바뀜` / `Review inputs changed`다(분석이 거부했으면 그 거부의 글, 파일이 생겼으면 `파일이 이미 있음 <경로>`). 행은 새 분석을 보이고, 사람이 그것을 보고 다시 수락한다.
   - 그새 대상 자리에 생긴 파일 위의 수락 뒤에는 행이 `파일이 이미 있음`을 보인다.
   - `사실을 쓰지 못함: {글}`의 `{글}`이 전송 필드 이름인 멤버는 그것을 지닌 것과 함께 온다(`breakpoint.stops_at`, `record.started_utc`).
2. 「남은 것」 1의 범위를 받을지 정해 주세요. 분석이 닿지 않는 파일의 저장으로도 낡는 것이고, 좁히려면 `hbs_workspace`의 표면이 더 필요합니다.

REPORT AIC-STALE 16cb8bc4bd3982dd461aafc11273a2bbe21daa60 gate=PASS

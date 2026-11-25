# FX-UI2e 보고
- rev: 16 | package: FX-UI2e | status: done
- branch: pkg/FX-UI2e | commit: b46802d21898651af36127a46b2bca5283d9335b | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일(공통 규칙 5절). 모두 고쳤다. 이의는 없다. 판정 행에만 있고 지시의 표에 없는 뿌리 표시는 쓰는 쪽이 base에 없어 하지 않았다(「계약과 다른 점, 남은 것」).

| 지적 | 한 일 | 시험 | 고치기 전의 실패(변이) |
|---|---|---|---|
| FX-UI2d 요청 1 (`stopped` 미평가 이유) | **고침.** `hbs_runs::verdict_text_in`의 `NotEvaluated(Stopped)`가 정지의 낱말 `미평가(정지)` / `Not evaluated (Stop)`이다. 결과 보기는 이 함수의 낱말을 쓴다(FX-RES 요청 2) | `hbs_runs` `words::tests::every_verdict_has_its_words_and_its_reason`; `hbs_view_results` `words::tests::a_verdict_reason_is_in_the_screen_language_and_english_keeps_its_space`(사례 더함), `results::fx_ui2e::every_end_and_every_let_source_reads_in_both_languages`(`미평가(정지) · 줄 17`) | `미평가(이 버전이 모르는 값 stopped)`라 기대한 낱말과 행이 없다 |
| FX-UI2d 요청 2, FX-ENG4 요청 3 (`not_run`의 새 이유) | **고침.** `hbs_runs::not_run_text_in`이 `hbs_cli.md` 7.6절 표의 열 이유를 두 언어로 말한다(갈래로 가르고, 모르는 철자는 지금처럼 `이 버전이 모르는 값 <철자>`). 결과 보기의 돌지 않은 테스트 행, 실행 패널의 끝 사실과 판정 요약이 같은 함수를 쓴다 | `hbs_runs` `words::tests::every_end_has_its_words_in_both_languages`, `results::fx_ui2e::the_counts_of_a_run_word_every_end`; `hbs_view_results` `results::fx_ui2e::every_end_and_every_let_source_reads_in_both_languages`, `the_lost_port_leaves_its_test_unrun_for_the_lost_port`; `hbs_view_run` `run::fx_ui2e::a_run_ends_with_the_words_of_every_end`, `a_lost_port_run_ends_with_its_test_unrun_for_the_lost_port` | 정지 밖의 끝이 `미평가(이 버전이 모르는 값 safety_requested)` 따위라 행·요약·끝 사실이 없다 |
| FX-ENG4 요청 3 (`let`의 원천) | **고침.** 모델이 기록의 `let` 줄을 모은다(`RecordedLet`, `RunResults::lets`, `let_line`). 결과 보기가 `let` 행을 그 테스트 아래에 보인다(원천, 값, 출처, 사건 번호, 원천 라벨, 측정 구간과 시계). 출처가 없는 복사는 `출처 없음`이다. 기록 걷기가 `let` 줄에 서면 위치 줄이 같은 글을 붙인다 | `hbs_runs` `results::fx_ui2e::the_lets_of_a_record_keep_their_sources_and_origins`, `words::tests::a_let_names_its_source_in_both_languages`; `hbs_view_results` `results::fx_ui2e::every_end_and_every_let_source_reads_in_both_languages`, `the_record_walk_at_a_let_names_its_source` | 모델에 `let`이 없고(`lets` 없음), 결과 행과 위치 줄에 `let` 글이 없다 |
| FX-RES 요청 2 (판정 낱말 표 둘) | **고침.** 화면의 판정·이유·끝·원천·사전 점검 낱말을 `hbs_runs`의 새 모듈 `src/words.rs` 하나에 모았다(공개 경로 `hbs_runs::verdict_text_in` 등은 그대로). 결과 보기 `words.rs`의 사본 표(`verdict_reason`, `unknown_reason`)를 지웠고 보기는 아이콘만 정한다. 명령줄 표는 고치지 않았다 | `hbstudio` `fx_ui2e::the_results_view_and_the_run_panel_keep_no_copy_of_the_verdict_words`(표의 한국어 낱말 스물이 `hbs_runs/src`에서 정확히 한 번, 그 `words.rs`에 있고, `hbs_view_results/src`·`hbs_view_run/src`에는 없음); `hbs_view_results` `words::tests::the_rows_verdict_words_are_the_one_tables`(판정 열여섯 × 두 언어가 `verdict_text_in`과 같음) | 결과 보기 `words.rs`의 `"앞의 실패"` 같은 사본이 스캔에 걸리고, `NotEvaluated(Stopped)`의 행 글이 표와 다르다 |
| FX-RES 요청 3 (여러 기록 지우기의 연 기록) | **고침.** 연 기록도 표시되면 함께 지운다. 표시 줄과 확인 세부가 `결과 보기가 연 기록도 지우고 닫음`을 말하고, 지웠으면 보기가 그 기록을 닫는다(한 기록 삭제와 같은 닫기 `clear_record`). 답은 `기록 <n>개 삭제함 · 결과 보기가 연 기록을 닫음` | `hbs_view_results` `results::fx_ui2e::deleting_marked_records_with_the_open_one_deletes_and_closes_it`, 바꾼 `results::fx_res::marked_records_are_deleted_after_one_confirmation_that_counts_them` | 연 기록이 `결과 보기가 연 기록`으로 늘 빠져 남고, 보기가 그 기록을 계속 보인다 |
| FX-DOC1 6e (사전 점검 거부의 낱말) | **고침.** 거부 행이 `<단계> · <ux 3 고정 어휘> · <철자> · <대상>`이다: `cannot-simulate` → `시뮬레이션할 수 없음`, `dut-model-missing` → `DUT 모델 없음`, `driver-not-enabled` → `허용 안 됨`. 대응이 없는 철자는 `이 버전이 모르는 값 <철자>`(판단 4) | `hbs_runs` `words::tests::a_preflight_refusal_is_in_the_fixed_words_with_its_spelling`; `hbs_view_results` `results::fx_ui2e::a_preflight_refusal_shows_the_fixed_words_and_the_spelling` | 행이 `사전 점검 · cannot-simulate · main`(철자만) |
| FX-DOC1 요청 5 (`hbstudio.md`의 문서 몫) | **고침.** FX-UI1b 절의 낡은 두 문장(4번 「기록 삭제와 기록 걷기는 넣지 않았다」, 16번 `LEFT_TO_OTHERS`)을 지금 사실로 고쳤다. FX-UI2 요청 2(수락 기록 파일의 자리, `RevealReview`, 안전 상태로·남은 통전·남은 제안의 알림, 사본 이름, 테스트 묶음 제안)와 FX-UI2b 요청 3(`LoopRounds`, 첨부 후보의 가린 필드)을 다루는 절 곁에 적었다 | 문서만(코드와 시험은 이미 있다. 각 항목이 그 시험 이름을 적는다) | - |
| FX-LANE 요청 3 (줄로 가기의 하위 보기) | **고침.** 단계 뷰의 [n줄로 가기]가 그 줄을 공유 선택으로 만든 뒤 새 사건 `hbs_view_steps::GoToLine(LineId)`을 낸다. 조립(`assembly_tabs.rs`)이 그 사건에 문서 탭을 원문 하위 보기로 바꾼다. 원문은 공유 선택을 따라 그 줄을 보이고 캐럿을 줄 맨 앞에 둔다 | `hbs_view_steps` `steps::fx_ui2e::go_to_line_asks_the_host_for_the_line`; `hbstudio` `fx_ui2e::go_to_line_of_the_steps_view_shows_the_line_in_the_source` | 사건이 없고 탭이 `steps` 하위 보기에 남는다. 커밋 뒤 조립의 구독을 잠시 빼고 돌려 `left: Some("steps") right: Some("source")`로 실패함을 확인했고, `git checkout --`으로 되돌려 작업 트리는 커밋과 같다 |

**손 기록(새 파일, `crates/hbs_runs/src/fixtures/`).** 모두 기록 판 2이고 손으로 썼다. 시험이 실행 폴더에 두고 디스크에서 연다.
- `ends.run.jsonl`(`ENDS_RECORD`, 실행 `00000004`): 화면 낱말을 한 번에 보려고 끝 열 가지의 `not_run`(7.6절 표의 차례, `Test 2`~`Test 11`), `let`의 세 원천(읽기, 코드 명령 출력, 출처 있는 복사와 없는 복사), 정지가 끊은 판정 줄 `not_evaluated(stopped)`를 한 기록에 둔 것. 한 엔진이 쓰는 기록이 아님을 주석과 계약에 적었다. 접기가 받는다.
- `port-lost.run.jsonl`(`PORT_LOST_RECORD`, 실행 `00000001`): FX-ENG4의 포트 상실 실행의 기록. 그 내보내기가 FX-ENG4의 손 기준 `fixtures/s7/ends/port-lost.csv`·`.xml`과 바이트로 같음을 `hbs_runs` `results::fx_ui2e::the_record_of_the_lost_port_exports_to_fx_eng4s_references`가 본다.
- `preflight-refused.run.jsonl`(`PREFLIGHT_REFUSED_RECORD`, 실행 `00000005`): 사전 점검이 거부한 시뮬레이션 실행(`dut-model-missing`, `cannot-simulate`, `image-missing`. 머리의 `sim_model`은 `null`).

## 수용 기준별 근거

공통 규칙 4절:
1. 지적마다 위 표의 시험과 변이다. 모두 핵심 gate의 선택(소유 크레이트 hbs_runs, hbs_view_results, hbs_view_run, hbs_view_steps, hbstudio)에서 돌았다.
2. 4절 판단(D-*)이 걸린 지적은 없다. 지시의 판단 1~5를 계약 문서의 다루는 절 곁에 적었다(파일 끝에 붙이지 않음).
   - `hbs_runs.md`: 「FX-UI2d · 정지의 낱말과 손 기록」의 `not_run_text_in` 줄, 그 아래 새 `#### FX-UI2e · 화면 낱말의 표 하나와 기록의 let`.
   - `hbs_view_results.md`: FX-RES 절의 「여러 기록 지우기」를 판단 3대로 고침, FX-UI2d 절의 돌지 않은 테스트, 그 아래 새 `#### FX-UI2e · …`, FX-UI2b 절의 판정 이유.
   - `hbs_view_run.md`: FX-UI2 절의 FX-UI2d 항목 아래 「FX-UI2e · 모든 끝의 낱말」.
   - `hbs_view_steps.md`: 2절(사건), 5.1절(`GoToLine`).
   - `hbstudio.md`: 새 `49.31.1`(단계 보기의 [n줄로 가기]), 새 `49.33.1`(수락 기록 파일의 자리, `RevealReview`, `LoopRounds`), 「4단계 창 조립 계약」 아래 새 하위 절(안전 상태로·남은 통전의 알림, 허가의 테스트 묶음 제안), 「6단계 조립」 아래 새 하위 절(남은 제안의 알림, 사본 이름, 첨부 후보의 가린 필드), FX-UI1b 절 4번·16번의 낡은 문장.
3. 모두 창 없는 gpui 시험과 단위 시험이다(그린 글의 `status:`/`text:` 선택자, 프레임, 모델 사건, 디스크의 기록). 사람, 장비, 스크린샷, sleep, 데스크톱 합성 입력은 쓰지 않았다(키와 누르기는 gpui 시험 창의 시뮬레이션이다).
4. 핵심 gate PASS(아래).

지시의 수용 기준:
1. 손 기록(`ENDS_RECORD`: 정지·안전 상태로·포트 상실 등 끝 열과 `let`의 세 원천, `PORT_LOST_RECORD`: FX-ENG4의 기준, `STOPPED_RECORD`·`SECOND_STOP_RECORD`: FX-STOP의 정지)을 실행 폴더에서 연다. 결과 보기는 모든 이유와 원천을, 실행 패널은 판정 요약에 모든 이유를(끝 사실은 `END_FACTS_MAX` 8줄과 `외 2건 · 결과에 있음`) 두 언어로 보인다. 어느 행에도 `이 버전이 모르는 값`이 없다. 실행 패널은 `let`을 보이지 않는다(판단 2가 결과 보기와 기록 걷기의 몫으로 정함).
2. 같은 함수: 결과 보기의 행 낱말 = `hbs_runs::verdict_text_in`(판정 열여섯 × 두 언어). 실행 패널은 그 표의 함수(`verdict_counts_in`, `not_run_verdict_in`, `aborted_by_stop_in`)를 부른다. 사본 표가 없음은 소스 스캔이 본다.
3. `deleting_marked_records_with_the_open_one_deletes_and_closes_it`: 연 기록과 다른 기록을 표시해 지우면 둘 다 지워지고, `frame().shown`과 위치가 `None`이고, 고른 기록이 없다.
4. `a_preflight_refusal_shows_the_fixed_words_and_the_spelling`(두 언어).
5. `go_to_line_of_the_steps_view_shows_the_line_in_the_source`: 단추 뒤 하위 보기가 `source`, 원문의 `followed_line`이 그 줄, 캐럿이 줄 맨 앞.
6. 새 화면 라벨은 두 언어다(아래). 새 상태 낱말은 없다. 쓴 고정 어휘: `미평가`, `중단`, `오류`, `측정`, `기록`, `시뮬레이션`, `시뮬레이션할 수 없음`, `DUT 모델 없음`, `허용 안 됨`, `이 버전이 모르는 값`, `제어 상실`, `신원 불일치`, `응답 확인`, `알 수 없음`.

## 설계 결정과 이유

- **낱말 표의 자리.** 두 뷰는 서로 의존할 수 없다. 그래서 표는 둘이 의존하는 `hbs_runs`의 `words.rs` 한 모듈이다. `result.rs`와 `summary.rs`에 흩어져 있던 함수(`stop_text_in`, `not_run_text_in`, `aborted_by_stop_in`, `not_run_verdict_in`, `verdict_text_in`)를 그리로 옮겼다(공개 경로는 `pub use`로 그대로). 이유 없는 판정 낱말(`verdict_word_in`)과 영어 빈칸(`with_reason`)을 한 번씩만 둬서 `미평가`, `중단` 같은 낱말도 표 안에서 한 번이다. 정지의 낱말은 `stop_text_in` 하나를 `not_run_text_in`과 `NotEvaluated(Stopped)`가 함께 쓴다.
- **`NotRunReason`은 철자가 아니라 갈래로 가른다.** 열거가 `#[non_exhaustive]`라 마지막 갈래가 모르는 철자를 지킨다.
- **`let` 행의 자리.** 접기는 `let`을 결과에 넣지 않는다. 그래서 모델이 기록을 읽는 한 번의 접기에서 `let` 줄을 모으고(번호 차례), 보기가 그 줄이 선 테스트(`ScopeSeg::Test`)의 판정 줄 행들 뒤에 둔다. 파일 준비·정리의 `let`은 그 파일 정리 뒤, 어디에도 들지 않는 것은 끝에 둔다. 지우지 않는다. 판정이 없어서 실패만 보기에서는 숨는다. 행은 Enter로 줄에 가지 않는다(지시에 없고 `RowRef`를 넓혀야 한다). 세부에 파일과 줄을 적었다.
- **출처 없는 복사.** 기록이 출처를 싣지 않은 복사(반복 변수의 값)는 `출처 없음` / `No origin`이다. `알 수 없음`은 출처가 있는데 모른다는 뜻이라 다르다. 출처를 짓지 않는다(판단 2).
- **위치 낱말 `측정`.** `let` 행의 증거 구간에는 ux 3절 위치 축의 `측정` / `Measurement`(`StatusWord::Measurement`)를 쓴다. 기존 판정 증거 행의 영어는 `Measured`다(요청 2).
- **기록 걷기.** 위치 줄을 지을 때 그 자리의 사건 번호로 `let_line`을 이분 탐색한다. 그리기에서 하지 않는다. `replace_record`가 위치 줄을 새 기록을 둔 뒤에 짓게 차례를 바꿨다(전 차례면 옛 기록의 `let`으로 지었을 것이다). 시험이 볼 수 있게 위치 줄의 글을 `ResultsFrame::position_words`로 옮겼다(보기 안의 칸 `position_label`을 대신함).
- **사전 점검 거부의 대응.** ux 3절 고정 어휘에 뜻이 같은 낱말이 있는 철자만 그 낱말을 준다: `cannot-simulate`(쌍둥이가 없는 역할), `dut-model-missing`(모델이 없는 프로필), `driver-not-enabled`(이 PC에서 허용되지 않은 팩의 드라이버. `허용 안 됨`의 정의이고 ux 3절 규칙의 「벤치의 연결과 무장은 … `허용 안 됨`과 그 팩의 상태로 거부한다」와 같은 뜻). 나머지는 판단 4대로 `이 버전이 모르는 값 <철자>`다. 이름에서 뜻을 추론해 다른 고정 어휘(예: `identify-unbound`를 `신원 확인 불가`로)에 대지 않았다.
- **연 기록의 삭제.** 보기는 연 기록을 빼지 않고 표시한 모두를 모델의 선택(`select_removals`)에 넘긴다. 확인 세부의 `결과 보기가 연 기록도 지우고 닫음`은 연 기록이 실제로 지울 목록(`chosen`)에 있을 때만 붙는다(모델이 뺐으면 빠짐 목록이 그 이유를 말한다). 답에서 지금 연 기록이 지워졌으면 `show_unavailable`과 같은 닫기(`clear_record`로 나눔)를 하고 그 사실을 답에 붙인다.
- **줄로 가기의 조립.** 조립은 `GoToLine`에 `try_show_document(문서, NavTarget::Start, 원문)`을 부른다: 탭을 앞으로 내고 하위 보기를 원문으로 바꿀 뿐 다른 자리를 주지 않는다. 자리는 단계 뷰가 이미 만든 공유 선택이 정하고, 원문은 49.31의 6대로 캐럿을 줄 맨 앞에 둔다. `NavTarget::Line`을 주면 원문이 캐럿을 들여쓰기 뒤에 두어 공유 선택의 자리와 다르고, FX-LANE의 조립 시험(범위 밖)이 박아 둔 캐럿과도 달라 그 시험이 깨진다(돌려서 확인했다).
- **`GoToLine`은 따로 둔 사건이다.** `StepsEvent`에 갈래를 더하면 반박 불가 꼴로 맞추는 조립과 시험이 깨진다. `AuthorCard`처럼 따로 둔 사건이라 공개 표면은 넓히기만 했다.

**새 화면 라벨**(영어 / 한국어). 새 상태 낱말은 없다.
- `let` 행: `let {name} · {source} · Value {value} · {origin} · Record · event {n} · {source label}` / `let {name} · {source} · 값 {value} · {origin} · 기록 · 사건 {n} · {source label}`, 증거 구간이 있으면 ` · Measurement · {span} · {clock}` / ` · 측정 · {span} · {clock}`
- `Origin {origin}` / `출처 {origin}`, `No origin` / `출처 없음`
- `let`의 원천: `Reading {role}.{reading}` / `읽기 {role}.{reading}`, `Code command {id} · Output {output}` / `코드 명령 {id} · 출력 {output}`, `Name copy ${name}` / `이름 복사 ${name}`
- 사전 점검 거부: `{고정 어휘} · {spelling}`, 대응이 없으면 `Value unknown to this version {spelling}` / `이 버전이 모르는 값 {spelling}`
- 끝의 낱말은 `hbs_cli.md` 7.6절 표 그대로다(FX-ENG4가 지은 라벨): `Make safe` / `안전 상태로`, `Control lost` / `제어 상실`, `Port lost` / `포트 상실`, `Idle limit expired` / `유휴 한계 만료`, `Pause limit expired` / `일시 정지 한계 만료`, `Safe plan not stored` / `안전 계획 저장 안 됨`, `Suspend` / `절전`, `Identity mismatch` / `신원 불일치`, `Run error` / `실행 오류`
- 여러 기록 지우기: `The record open in the results view is deleted and closed too` / `결과 보기가 연 기록도 지우고 닫음`(표시 줄과 확인 세부), `The record open in the results view was closed` / `결과 보기가 연 기록을 닫음`(답)
- 지운 라벨: `Open in the results view` / `결과 보기가 연 기록`, ` · the record open in the results view is not deleted` / ` · 결과 보기가 연 기록은 지우지 않음`

## gate 출력

```
[gate] Selection: owners of changed files [hbs_runs, hbs_view_results, hbs_view_run, hbs_view_steps, hbstudio]; crate entries [hbstudio]; readers of changed files [hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 8 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1556 file(s) from 55 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 398 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 전체 로그: `D:\hbstudio-wt\g1\target\fxui2e-gate2.log`. gate가 돈 작업 트리를 그대로 커밋했다. 커밋 뒤 작업 트리는 깨끗하다.
- 앞 gate(`D:\hbstudio-wt\g1\target\fxui2e-gate1.log`)는 scans에서 실패했다: `hbs_runs/src/words.rs`의 문서 주석이 demo 팩의 명령 이름을 적었다. 주석을 `<id>`로 고쳤다.

## 계약과 다른 점, 남은 것

- **FX-MRG2 요청 1의 읽는 쪽(기록 머리의 뿌리 표시).** 판정 96의 FX-UI2e 행에는 있으나 지시의 표에는 없다. 쓰는 쪽(FX-CLI5, 기록 판 3)이 base에 없다(`hbs_record::InputRef`에 칸이 없다). 하지 않았고 `hbs_runs.md`의 FX-UI2e 절에 적었다(요청 1).
- **`ENDS_RECORD`는 합친 손 기록이다.** 한 실행은 끝이 하나다. 화면 낱말을 한 번에 보려고 끝 열 가지를 한 기록에 두었고 접기가 받는다. 실제 실행 꼴의 기록은 `PORT_LOST_RECORD`(FX-ENG4)와 `STOPPED_RECORD`(FX-STOP)다.
- **실행 패널의 끝 사실 한도.** `ENDS_RECORD`에서 끝 사실은 `END_FACTS_MAX`(8)줄과 `외 2건 · 결과에 있음`이다. 모든 이유는 같은 패널의 판정 요약 줄과 결과 보기에 있다.
- **영어 낱말의 겹침(경미, 이 꾸러미가 지은 것 아님).** FX-RES의 단추 [이전 실패]의 영어가 `Previous failure`인데, 판정 이유 `앞의 실패`의 영어(`hbs_cli.md` 7.2)와 같은 글이다. 한국어는 다르다. 요구되지 않은 변경이라 고치지 않았고, 그래서 사본 스캔은 한국어 낱말로 본다(요청 3).
- **판정 증거 행의 영어 `Measured`.** 기존 결과 행의 증거(`words::evidence`)는 위치 낱말을 영어 `Measured`로 쓴다. ux 3절의 고정 어휘는 `Measurement`다. 새 `let` 행은 `Measurement`를 쓴다. 기존 행은 지시에 없어 그대로 두었다(요청 2).
- **FX-END와의 병합.** FX-END가 `TestResult::stopped`를 끝의 이유로 넓히면 결과 보기(`record.rs`)·실행 패널(`end_facts.rs`)의 `aborted_by_stop_in` 자리와 `verdict_counts_in`이 그 꼴을 따라야 한다. 이 꾸러미는 base의 `Option<StopKind>`를 쓴다. 표(`hbs_runs/src/words.rs`)에 낱말을 더하면 두 화면이 함께 따른다.
- **바꾼 기존 시험.** `hbs_view_results` `fx_res::marked_records_are_deleted_after_one_confirmation_that_counts_them`(판단 3: 연 기록이 빠짐 → 함께 지워지고 닫힘, 확인의 수 2 → 3, 세부와 답의 글), `words::tests`(사례 하나 더함), `history_selection.rs`의 단위 시험 한 줄(`position_label` → `frame.position_words`).
- **공개 표면.** 넓히기만 했다: `hbs_runs`의 `RecordedLet`, `RunResults::lets`, `let_line`, `let_source_text_in`, `preflight_refusal_text_in`, `fixtures`의 `ENDS_RECORD`·`PORT_LOST_RECORD`·`PREFLIGHT_REFUSED_RECORD`; `hbs_view_results::ResultsFrame::position_words`(새 칸. 범위 밖에서 이 구조체를 식으로 짓는 곳은 없다); `hbs_view_steps::GoToLine`. 함수의 파일을 `words.rs`로 옮겼으나 경로는 같다.
- **루트 `fixtures/`.** 바꾸지 않았다. 읽기만 한다: `fixtures/s7/ends/port-lost.csv`·`.xml`, `fixtures/s7/stop/two.hbt`.
- **`hbs_view_run`의 소스.** 고치지 않았다(시험만 더함). FX-BRK와 겹치지 않는다. `assembly_commands.rs`, `assembly_run.rs`도 고치지 않았다.
- **소유자 확인 필요.**
  - 결과 보기의 `let` 행의 길이와 잘림(원천·값·출처·사건·구간이 한 줄).
  - 기록 걷기 위치 줄에 `let` 글이 붙어 길어질 때의 잘림.
  - 단계 보기의 [n줄로 가기]를 누른 뒤 원문 하위 보기로 바뀌는 모습과 포커스.
  - 여러 기록 지우기의 표시 줄과 확인 세부에 `결과 보기가 연 기록도 지우고 닫음`이 붙은 모양.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`은 그대로다.

## 리드에게 요청

1. **FX-MRG2 요청 1의 읽는 쪽.** FX-CLI5(기록 판 3의 뿌리 표시)가 병합된 뒤의 G 꾸러미에 넣어 주기 바란다. 자리는 `hbs_runs::RunResults::input_path`다.
2. **판정 증거 행의 영어 위치 낱말.** `hbs_view_results/src/words.rs`의 `evidence`가 영어 `Measured · …`를 쓴다. ux 3절 위치 축의 고정 어휘는 `Measurement`다. 고칠지 판단을 바란다(영어 기대를 박은 시험이 있으면 함께).
3. **영어 `Previous failure`의 두 뜻.** FX-RES의 [이전 실패] 단추와 판정 이유 `앞의 실패`가 영어에서 같은 글이다. 단추의 영어를 바꿀지 판단을 바란다(ux 3절 「다른 뜻에 이 낱말을 쓰지 않는다」의 정신).
4. **문서 2차.** 설명서에 적을 것: 결과 보기의 `let` 행과 기록 걷기의 원천, 모든 끝의 `미평가(<끝>)`, 사전 점검 거부 행의 고정 어휘, 여러 기록 지우기에서 연 기록이 함께 지워지고 닫힘(FX-DOC1이 「지금 main대로 연 기록은 빠진다」로 쓴 문장), 단계 보기의 [n줄로 가기]가 원문으로 바꿈.

REPORT FX-UI2e b46802d21898651af36127a46b2bca5283d9335b gate=PASS

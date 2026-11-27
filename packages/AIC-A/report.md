# AIC-A 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-A | status: done
- branch: pkg/AIC-A | commit: db893a42d97b51f873923b6bb4a0613845535099 | gate: PASS

## 변경 요약
- **A1 (고침)**
  - `crates/hbstudio/src/assembly_assist.rs`의 시험 `an_operation_answer_and_a_revoke_reach_the_model_and_its_refusal_is_told`가 모델의 실제 답을 기대한다. 답은 `조작 카드 1 없음`(UnknownCard), 거두기는 `이 대화에서 늘 허용하지 않은 동작: save_document`(NotAllowed)다. 두 팔이 서로 다른 메서드의 다른 낱말로 갈린다. 문서 주석도 맞췄다.
  - `operate_refusal`에서 `NotInThisStage` 팔을 지웠다. 새 갈래 셋의 두 언어 글을 더했다.
  - 세 크레이트에 `NotInThisStage`가 없다(gate가 0회로 셌다).
- **A2 (고침, 허락된 계약 변경)**: 새 파일의 제안.
  - **모델**(`hbs_assist`)
    - `propose_new_file`이 카드를 본다. 그 `import_test`를 같은 `source`·`target`으로 수행 중이어야 한다(아니면 `NotAwaiting`, 없는 카드는 `UnknownCard`).
    - 거부는 셋이다: `OperateError::NotProjectPath`, `NotATestFile`, `AlreadyProposed`(대소문자 없이 견줌).
    - 받은 제안은 `ReviewSnapshot::new_files`(`NewFileRow`)에 행들 다음으로 둔다(`entries`, `new_file_changes`). 모델은 `AssistEvent::NewFileProposed { card }`를 낸다.
    - 분석 전 행은 분석 없는 행 그대로다: `쓸 수 없음(검사할 수 없음)`이고 수락할 수 없다.
    - `assess_new_file(card, 결과)`가 분석을 받는다. 위험이 있으면 개별 확인이고 "모두 수락"에서 빠진다. 거부는 행의 표시다.
    - `accepted_new_file(card)`는 쓴 제안을 뺀다. `reject_review`의 그 행 번호는 그 제안을 버리고, 모두 거절은 제안도 모두 버린다.
    - 제안은 대화의 것이라 턴이 바뀌어도 남는다. 어떤 검토가 발행되든 모델의 목록을 덧붙인다(`set_review`). `close`와 새 대화에서 없어진다.
    - `proposal::assess_new_file`은 파일 전체의 검사다: 문법과 미확정을 거부하고, 그다음 검토의 분석을 부른다.
    - `NewFileProposal`의 `bytes: Arc<str>`를 `text: Arc<TextDocument>`로 바꿨다.
    - `operate::Channel`을 다시 내보낸다(시험이 채널을 만든다).
  - **조립**(`assembly_assist_review.rs`)
    - `NewFileProposed`를 받으면 분석한다. `Check::assess_sites`를 `assess_at(path, base, kind, …)`으로 나눴다: 같은 함수다. 그 파일을 테스트 뿌리 하나로 더해 빈 기준과 견주고, 대상 자리에 파일이 있으면 `파일이 이미 있음`이다.
    - 수락은 지금 검토의 수락 길이다(`ReviewAction::Accept`의 `rows.len()+j`, `AcceptAll`).
      - 분석을 다시 하고, 위험이 있는데 확인이 없으면 `개별 확인 필요`로 거부한다.
      - 그새 생긴 파일이면 `파일이 이미 있음 {경로}`로 거부하고 그 바이트는 그대로다.
      - 쓰기는 `scenario_file::publish`(Absent: 덮지 않음)다. 쓴 뒤 `accepted_new_file`, 실행 전 확인 줄(`note_reviewed`), 탭 열기, 프로젝트 다시 훑기를 한다.
      - "모두 수락"은 위험 없는 새 파일을 먼저 쓰고, 그다음 행들을 받는다.
  - **뷰**(`hbs_view_review`)
    - 목록의 수는 `entries`다. 행은 `새 파일 {경로}` / `New file {path}`다.
    - 상세는 출처 줄 `AI 조작 카드 {n} · 가져오기 {원본 경로}` / `AI operation card {n} · import {source path}`, 그다음 모든 줄이 추가로 보이는 비교와 표시다.
    - 수락·확인·거절의 단추와 키는 행과 같다.
  - 문서: `hbs_assist.md`, `hbs_view_review.md`(새 절 「AI 조작: 새 파일의 제안」), 계약 59의 4.4·9·10절과 상태 줄.
- **A3 (고침)**
  - 취소 없이 끝난 턴(`finish_turn`, `failed_host_turn`): 수행을 시작하지 않은 카드(`Checking`, `AwaitingApproval`)를 `no_turn`으로 끝내고 답한다. `Checking`이면 `Ended`도 낸다.
  - 통로의 끝: 수행을 시작하지 않은 카드를 `쓸 수 없음(통로가 닫힘)`으로 끝낸다. 답은 없고, 그 뒤의 [허용]은 `NotAwaiting`이다.
  - 수행 중이거나 사람의 창을 기다리는 카드는 끝까지 가고, 끝난 통로에는 답을 넘기지 않는다.
  - 계약 59의 5절과 `hbs_assist.md`에 적었다.
- **A4 (받음)**
  - 막힌 `reply`의 글은 그대로 두고 "후속 후보(판정 「AIC-A」의 요청 3)"로 고쳐 적었다.
  - 카드 한도는 행 수 256이다.
  - `AI 조작의 답을 보내지 못함`을 그대로 둔다.
  - 카드 차례는 소스 안 시험이 본다(그대로).

## 수용 기준별 근거
1. **gate PASS.** 아래 출력. `NotInThisStage`는 0회다.
2. **A1.** 팔을 바꾼 변이를 실제로 넣어 보았다: 답의 팔이 `revoke_allowed`를 부르게 했다. 시험이 `left: [Not always…, Not always…]`로 실패했고, 되돌렸다.
3. **A2.** `hbstudio` `tests/aic_a::a_new_file_goes_through_the_review_and_is_written_new_on_accept`. 실제 파이프에 `import-proposal.operate`의 인사와 요청을 쓰고, 실제 분석(std 팩, `ecu_a`)을 쓴다.
   - 제안 직후 행은 수락할 수 없고 "모두 수락"도 꺼져 있다. 파일은 없다.
   - 분석 뒤 전원 넣는 파일은 개별 확인이고 `More energizing actions`가 표시된다. 조용한 파일은 "모두 수락"에 든다. 이미 있는 대상(`example.hbt`)은 `File already exists`로 거부된다.
   - `새 파일 tests/old.hbt`·`새 파일 tests/quiet.hbt`가 그려지고, 출처 줄 `AI 조작 카드 2 · 가져오기 legacy/old.csv`가 그려진다.
   - "모두 수락"은 조용한 파일만 쓰고(바이트 같음) 탭을 연다. 위험한 파일은 없다.
   - 확인 없는 수락은 알림으로 거부되고 아무것도 쓰지 않는다.
   - 그새 만든 파일 위의 수락은 `파일이 이미 있음 tests/old.hbt`로 거부되고 그 바이트는 그대로다.
   - 확인한 수락은 쓰고 탭을 열며, 다음 실행의 확인에 `6 "    main.on" Energize`가 있다.
   - 거절은 아무것도 쓰지 않는다.
   - 두 언어의 글은 `hbs_view_review`의 `a_new_file_row_and_its_source_are_in_each_language`가 본다.
   - 거부 셋과 분석 전·분석 셋·수명은 `hbs_assist`의 `a_new_file_proposal_is_a_review_row_that_its_analysis_makes_acceptable`가 본다.
4. **A3.** `a_turns_end_and_a_channels_end_end_the_cards_not_begun`, `a_channels_end_ends_a_checked_card_and_lets_a_performing_one_finish`(사건 `Ended`와 답의 유무를 본다).
5. **새 시험마다 잡을 변이.**

| 시험 | 잡을 변이 |
|---|---|
| `hbs_assist` `a_turns_end_and_a_channels_end_end_the_cards_not_begun` | 턴의 끝이 허용 기다림을 남겨 턴 밖에서 허용됨, 끝이 무장 기다림을 끝냄, 통로가 끝난 뒤 [허용]이 수행됨, 끝난 통로에 답을 넘김 |
| `hbs_assist` `a_channels_end_ends_a_checked_card_and_lets_a_performing_one_finish` | 통로의 끝이 확인 중 카드를 남기거나 `Ended`를 빼먹음, 수행 중 카드를 끝냄, 버려야 할 답을 보냄 |
| `hbs_assist` `a_new_file_proposal_is_a_review_row_that_its_analysis_makes_acceptable` | 분석 전 행이 수락 가능하거나 위험 없음으로 보임, 위험한 제안이 "모두 수락"에 듦, 턴의 검토가 제안을 지움, 겹친 대상·프로젝트 밖 경로·테스트 아닌 파일을 받음, 다른 카드의 제안을 받음 |
| `hbs_assist` `operate::new_file::tests::a_project_path_is_slash_separated_names_inside_the_project` | 절대 경로·드라이브·`\`·`..`·빈 이름을 받음, 보통의 중첩 이름을 거부함 |
| `hbs_view_review` `a_new_file_row_and_its_source_are_in_each_language` | 다른 언어의 글, 카드나 원본이 빠진 출처 줄, 새 파일 항목을 행으로 읽음 |
| `hbstudio` `aic_a::a_new_file_goes_through_the_review_and_is_written_new_on_accept` | 수락 전 쓰기, 분석 안 된·위험한 제안이 "모두 수락"에 듦, 덮어쓰기(실제로 넣어 보았다: 쓰기 앞의 자리 검사를 빼면 알림이 달라져 실패했고, 되돌렸다), 탭이 안 열림, 다음 실행이 확인하지 않음, 거절이 씀 |
| `hbstudio` `operation_answer_tests::…`(고침) | 두 팔을 바꿈(실제로 넣어 보았다), 한 메서드로 보냄 |

## 설계 결정과 이유
- **새 파일은 `files`/`rows`와 따로 `new_files`에 둔다.**
  - `ReviewFile`은 범위 밖 시험(`hbs_view_conversation`)이 구조체 식으로 짓는다. 그래서 필드를 더할 수 없다.
  - 조립의 첨부 논리(`invalidate_revisions`, `remaining`, `keeping`, `selection`)가 첨부 id로 문서를 찾는데, 새 파일에는 문서가 없다.
  - 행 번호는 행들 다음(`rows.len()+j`)으로 이어, `ReviewAction`과 `reject_review`의 서명을 그대로 썼다.
- **파일은 한 덩어리로 검사하고 수락한다.**
  - 빈 기준에 조각 하나씩 붙이면 머리 없는 step이 문법 오류가 되어 늘 거부된다. 그래서 파일 전체를 검사한다(`proposal::assess_new_file`).
  - 계획 비교는 `Check::assess_at`이다. 지금 검토와 같은 함수이고, 그 파일을 테스트 뿌리로 더한다.
- **분석은 이벤트로 시작한다.** `propose_new_file`의 호출자는 P의 `import_test`다. 조립이 늘 분석하도록 모델이 `NewFileProposed`를 낸다.
- **"모두 수락"은 새 파일을 먼저 쓰고 행들을 그다음에 받는다.** 두 흐름이 함께 돌면 먼저 끝난 쪽이 검토의 판을 바꾼다. 그러면 다른 쪽의 판 검사(`ptr_eq`)가 그 수락을 버린다. 그래서 차례로 돈다. `editing` 표지 하나로 한 번에 하나다.
- **"이미 있음" 검사는 세 자리에 있다.** 분석(행의 표시), 수락 직전(알림 `파일이 이미 있음 {경로}`), 게시 자체(Absent 기준이라 그새 생긴 파일도 `파일이 이미 있음 {경로}`)다.
- **화면 글에 다른 크레이트의 `Display`를 넣지 않는다.** io 오류는 그 종류(`Debug`)로만 적는다. hbstudio의 한 언어 시험 때문이다.

## gate 출력
```
[gate] Scans: 3240 files (3228 text, 12 binary and not read, 0 unreadable); 14 banned terms; 197 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 852 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_agent, hbs_assist, hbs_view_review, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_view_conversation (docs/interfaces/hbs_assist.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1673 file(s) from 54 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 468 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 시험 수: `hbs_agent` 19+10, `hbs_assist` 42+4, `hbs_view_review` 4, `hbstudio` lib 11, 통합 304, example 1. `hbs_bench`(5+251)와 `hbs_view_conversation` 26도 돌았다.
- 그 앞의 gate 한 번은 FAIL이었다. 변이 시험 뒤 되돌린 파일의 수정 시각이 옛것이라 cargo가 변이된 바이너리를 다시 썼기 때문이다. 파일을 touch하고 다시 돌려 PASS를 얻었다. 커밋 내용은 바뀌지 않았다.

## 계약과 다른 점, 남은 것
1. **새로 지은 글**(문서 꾸러미가 `ux.md`로 옮길 자리).
   - 행 `새 파일 {경로}`, 출처 줄. 판정의 글 그대로다.
   - 수락 거부 `파일이 이미 있음 {경로}`. 영어 짝 `File already exists {path}`를 지었다.
   - 행의 표시 `파일이 이미 있음`(원문은 경로).
   - 조립의 `operate_refusal` 글 셋:
     - `프로젝트 밖의 경로 {path}`: ux의 짝을 썼다.
     - `테스트 파일이 아님 {path}` / `Not a test file {path}`: 새 글이다.
     - `이미 제안된 새 파일 {path}` / `New file already proposed {path}`: 새 글이다.
   - 자리를 확인하지 못한 분석은 ux의 `경로를 확인하지 못함` 낱말에 io의 종류를 붙인다.
2. **`OperateError::NotATestFile`은 판정이 든 셋 밖의 갈래다.** 제안이 변환한 `.hbt`라는 계약 때문에 더했다.
3. **수락 뒤의 분석이 낡을 수 있다.** 분석은 제안 때 한 번이다. 그 뒤 DUT나 프로젝트가 바뀌어도 행의 표시는 그대로다. 수락할 때 분석을 다시 하므로 쓰기는 그때의 분석을 따른다.
4. `import_test`가 CSV를 변환해 제안을 넘기는 일은 AIC-P다.

## 의존성과 lock 변경
없음. Cargo.toml과 Cargo.lock은 바꾸지 않았다.

## 리드에게 요청
1. 「다른 점」 1의 새 글(특히 `테스트 파일이 아님`, `이미 제안된 새 파일`, 영어 `File already exists {path}`)과 2의 갈래 `NotATestFile`을 받을지 정해 주세요.
2. 문서 꾸러미에 `ux.md`의 검토 패널 글(새 파일 행, 출처 줄)을 옮기는 일을 넣어 주세요.

REPORT AIC-A db893a42d97b51f873923b6bb4a0613845535099 gate=PASS

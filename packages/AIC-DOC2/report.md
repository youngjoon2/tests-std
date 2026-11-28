# AIC-DOC2 보고
- rev: 18 | package: AIC-DOC2 | status: done
- branch: pkg/AIC-DOC2 | commit: 241206f5f2154346e1ca6417248ea255eb17adb4 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

커밋 하나(241206f5)이고, 범위 파일 셋만 고쳤다(`docs/manual/README.md`, `docs/spec/ux.md`, `crates/hbs_ui/NOTICE.md`). 동작, 계약의 뜻, 기준 바이트는 바꾸지 않았다.

**설명서(목표 1, 4).** 행 번호는 커밋 241206f5의 것이다.

| 보고의 요청 | 설명서의 고친 자리 | 한 일 |
|---|---|---|
| AIC-TGL 요청 1, 2977·2982행 | 「무장」의 목록 3(2977행)과 차례 1(2982행) | 행의 이름 뒤 토글과 세부 「승인 안 함」 / 「승인」. 토글을 한 번 누르거나, 두 번 누르거나, `Enter`·`Space`로 바뀜. 손잡이의 자리와 채움 |
| AIC-TGL 요청 1, 3007행 | 「무인 실행 허가」 차례 4(3007행) | 토글 **[워치독 없는 무인 실행 허용]**. 이름은 그대로이고 손잡이가 바뀜 |
| (같은 뜻 맞춤) | 「벤치 연결 확인」(2962행), 「무인 실행 허가」(2999행) | "체크 칸"을 "토글"로 |
| AIC-TGL 요청 1, 4289행 | 「설정 11: AI 조작을 승인 없이 진행」 첫 문단(4289행) | 이름은 두 상태에서 같고 상태는 스위치. 오른쪽 끝의 속이 찬 동그라미는 켜짐, 왼쪽 끝의 속이 빈 고리는 꺼짐. 값을 모르면 스위치 없이 이름만 든 꺼진 단추 |
| AIC-TGL 요청 1, 4291행 | 같은 절 「켜면 바뀌는 것」(4291행) | 설정 창 항목 아래 줄은 「AI 조작 · 승인 없이 진행(설정 11)」이고 경고 아이콘 |
| AIC-TGL 요청 1, 5104행 | 「설정 창」의 「값 바꾸기」(5114행) | ☑/☐ 글을 손잡이의 자리와 채움으로. 값을 모를 때(읽기 전, 읽을 수 없는 파일)는 이름만 든 꺼진 단추 |
| AIC-TGL 요청 1, 5124행 | 「설정 창」의 「항목」 아래 문단(5134행) | 항목 아래 줄은 「AI 조작 · 승인 없이 진행(설정 11)」(경고 아이콘). 대화 패널 맨 위의 줄과 같은 글 |
| (같은 뜻 맞춤) | 「상태 낱말」의 「라벨의 아이콘」 경고 행(5294행) | "설정 창의 `승인 없이 진행`"을 지움. 「AI 조작 · 승인 없이 진행(설정 11)」이 두 자리(대화 패널 맨 위, 설정 창 항목 아래)에 붙는다고 적음 |
| AIC-TGL 요청 1, 대조표 6536·6537·6549행 | 「벤치 연결 확인과 무장의 글」(6548·6549·6561행) | 표시 문자를 뺀 「승인 안 함」 / Not approved, 「승인」 / Approved, **[워치독 없는 무인 실행 허용]** / Allow unattended operation without a watchdog |
| AIC-TGL 요청 1, 대조표 6747·6748행 | 「설정 창의 글」(6760·6761행) | 토글의 글은 이름 하나(Proceed with AI operations without approval). 줄은 「AI 조작 · 승인 없이 진행(설정 11)」 / AI operations · Proceeding without approval (setting 11) |
| AIC-STALE 요청 1(낡음, 아이콘, 목록과 상세) | 「AI가 제안한 새 파일」의 「목록 줄」과 「상세」(4530·4531행) | 낡은 동안 목록은 첫 메모 대신 새로 고침 아이콘과 `낡음`. 상세는 출처 줄 바로 아래에 같은 줄 |
| AIC-STALE 요청 1(다시 분석, 낡게 하는 것과 하지 않는 것) | 같은 절 「낡음과 다시 분석」(4536행, 새 항목) | 분석이 읽는 것, 저장이 행을 낡게 함, 벤치 파일과 대상의 고름은 낡게 하지 않음, 다시 분석이 오면 풀림, 마지막에 바뀐 것만 행에 듦 |
| AIC-STALE 요청 1(수락이 꺼진 이유, 모두 수락, 알림 `낡음`) | 같은 절 「낡은 동안」(4537행, 새 항목). 「검토 화면과 키」 표의 **[수락]** 이유(4476행) | 「쓸 수 없음(분석이 낡음)」. **[모두 수락]**에서 빠짐. 낡은 행의 수락이 앱에 닿으면 「대화 알림」과 상태 표시줄에 `낡음` |
| AIC-STALE 요청 1(본 분석으로만 수락의 알림) | 같은 절 「본 분석으로만 씁니다」(4538행, 새 항목). 앞의 「제안한 뒤 … 그때의 분석을 따릅니다」 항목은 지움 | 다르면 쓰지 않음. 까닭은 「파일이 이미 있음 {경로}」, 거부의 글, 「검토 기준이 바뀜」(Review inputs changed). 행이 새 분석을 보이고 사람이 다시 수락함 |
| AIC-STALE 요청 1(그새 생긴 파일 위의 수락 뒤) | 같은 절 「덮어쓰지 않습니다」(4535행) | 그 뒤 행은 메모 「파일이 이미 있음」을 보이고 수락할 수 없음 |
| AIC-STALE 요청 1(사실 글의 멤버) | 「AI 조작을 쓸 수 없을 때」의 `수행하지 못함` 표, 「사실을 쓰지 못함: {글}」 행(4440행) | {글}은 값의 이름이나 까닭. 몇 이름은 지닌 것과 함께 옴(`breakpoint.stops_at`, `record.started_utc`) |
| (같은 뜻 맞춤) | 「라벨의 아이콘」 새로 고침 행(5296행) | 변경 검토의 낡은 새 파일 행과 상세의 `낡음` |
| (같은 뜻 맞춤) | 문제 해결 「검토의 수락이 꺼져 있을 때」(5695·5696행, 새 문단) | 낡은 새 파일의 이유, 「검토 기준이 바뀜」 뒤에 할 일 |
| (같은 뜻 맞춤) | 대조표 「검토」(6742행, 새 행) | 「쓸 수 없음(분석이 낡음)」 / Unavailable (Stale analysis) |
| (같은 뜻 맞춤) | 「지금 판의 한계」의 「AI가 제안한 새 파일」(6959행) | 옛 "낡았다고 보이지 않습니다"를 고침. AIC-STALE 남은 것 1·2를 적음: 앱 밖의 바뀜은 낡게 하지 않음, 앱 밖에서 지운 파일, 분석이 읽지 않는 파일의 저장 |
| AIC-CLI 요청 1(새 글) | 「hbs export」의 「AI 조작이 시작한 기록」(4820~4824행, 새 문단). 「꼬리 줄이 없는 기록」 다음 문단 뒤에 둠 | 요청의 글 그대로. 두 언어의 줄, {이름}과 {승인}, 모르는 꼴, 미완 줄과의 차례, 멤버가 없을 때, 실패할 때 |
| AIC-CLI 요청 1(꼬리 붙임) | 같은 절 「찢긴 기록에는 …」(4817행) | "(… 시작한 쪽의 줄은 따로입니다)" |
| (같은 뜻 맞춤) | 같은 절 표의 「성공」 행(4798행) | 미완인 기록과 AI 조작이 시작한 기록이면 표준 오류에 알림 줄이 나옴 |
| AIC-CLI 요청 1(「기록에 남는 시작한 쪽」의 곳) | 그 절의 첫 문단과 목록(4368·4373행) | "세 곳"을 "네 곳"으로. 목록에 명령줄 `hbs export`의 표준 오류 한 줄을 더함 |
| AIC-CLI 요청 1(같은 절의 꼬리 붙임) | 같은 절의 내보내기 항목(4379행) | "명령줄 `hbs export`는 표준 오류에 한 줄로 알립니다." |
| (같은 뜻 맞춤) | 「지금 판의 한계」의 「시작한 쪽」(6960행) | `hbs export`도 시작한 쪽이 나오지 않는다는 옛 글을 고침. `hbs run`의 결과 줄에는 없고, `hbs export`는 표준 오류로만 알림 |
| 목표 4 | 판 줄 둘(3행, 81행) | main `45b9cc5`를 `f2c5b15`(이 꾸러미의 base)로. 날짜 2026-11-28은 그대로 |

**`docs/spec/ux.md`(목표 2).**
- 3절 「AI 조작의 이유 글」, 머리 문단(526행): 이 글이 드는 자리에 "AI가 제안한 새 파일의 검토 행"을 더했다. 옮긴 꾸러미에 AIC-DOC2를 적었다.
- 같은 곳에 항목 「새 파일 제안의 검토(가용성 축)」(534행)을 새로 넣었다.
  - `분석이 낡음` / `Stale analysis`(`쓸 수 없음(분석이 낡음)` / `Unavailable (Stale analysis)`).
  - 낡은 행의 수락 알림은 신선도 축의 `낡음` / `Stale`다.
  - 본 분석과 다를 때의 알림은 `검토 기준이 바뀜` / `Review inputs changed`다(거부의 글, `파일이 이미 있음 {경로}`).
- 낱말 표에는 행을 더하지 않았다.
- 8.1절 「새 파일의 제안」 행(1099행)에 더한 것:
  - 그새 생긴 파일 위의 수락 뒤 행의 표시.
  - **낡음**: 분석이 읽은 입력, 아이콘 `Refresh`, 목록과 상세의 모양, 수락 불가와 "모두 수락"에서 빠짐, [수락]의 이유, 다시 분석, 마지막 입력만, 낡게 하지 않는 것, 저장의 넓음.
  - **본 분석으로 수락**: 알림 셋, 행이 새 분석을 보임, 낡은 행 수락의 `낡음` 알림.
  - 참조 `hbstudio.md`의 「AI 조작의 조립」, `hbs_view_review.md`.

**`crates/hbs_ui/NOTICE.md`(목표 3).**
- GPUI 표의 `src/button.rs` 행(74행)에 `src/toggle.rs`를 더했다.
- 같은 표의 창 없는 시험 행(94행) `tests/{picker,table,tree,modal,tabs}/mod.rs`에 `toggle`을 더했다. 이것은 요청에 없던 것이다. 까닭은 「설계 결정」 7이다.

## 수용 기준별 근거

1. **목표 1의 항목마다 설명서의 고친 자리가 위 표에 있다.**
   - AIC-TGL 요청 1의 다섯 자리(행 번호 열일곱 개): 「무장」, 「무인 실행 허가」, 설정 11 절 둘, 설정 창 둘, 대조표 다섯 행.
   - AIC-STALE 요청 1의 일곱 항목: 「AI가 제안한 새 파일」의 넷, 사실 글, 대조표, 한계.
   - AIC-CLI 요청 1의 네 항목: 「hbs export」의 새 문단과 꼬리, 「기록에 남는 시작한 쪽」의 둘.
2. **목표 2·3·4의 고친 자리가 위 「변경 요약」에 있다.** ux.md는 526·534·1099행, NOTICE.md는 74행(과 94행), 판 줄은 3·81행이다.
3. **설명서의 화면 글이 코드의 글과 같다.** 대조한 표본은 아래와 같다. 코드 자리는 base f2c5b157의 것이다.

| 설명서의 글(한국어 / 영어) | 코드의 자리 |
|---|---|
| 「승인」 / Approved, 「승인 안 함」 / Not approved | `crates/hbs_view_bench/src/approval.rs` 173·174행 `lang.label("Approved", "승인")`, `lang.label("Not approved", "승인 안 함")` |
| 「장비별 승인 필요」, 「승인 요건 알 수 없음」 행에 토글 없음, 무장 창에만 토글 | 같은 파일 164~171행(`(Some(true), Some(checks))`만 `Some`), 469행(`checks`는 `ApprovalPurpose::Arm`에만) |
| **[워치독 없는 무인 실행 허용]** / Allow unattended operation without a watchdog | 같은 파일 694~697행, `Toggle::new("permit-no-watchdog", …)` |
| 손잡이: 켜짐은 끝에 있고 속이 참, 꺼짐은 앞에 있고 속이 빈 고리 | `crates/hbs_ui/src/toggle.rs`의 `switch`. 켜짐이면 `justify_end`와 `dot.bg`, 꺼짐이면 `justify_start`와 테두리만 |
| 행의 토글을 한 번 누르면 행의 활성, `Enter`·`Space`는 끝 행의 활성 | `crates/hbs_ui/src/tree.rs` 830~855행(스위치의 `on_click`이 `TreeEvent::Activated`), 660행(`"enter" \| "space"`, 자식 없음 → `Activated`) |
| 「AI 조작을 승인 없이 진행」 / Proceed with AI operations without approval(토글의 이름, 두 상태에서 같음) | `crates/hbs_view_settings/src/items.rs` 169·173행. `prepare.rs` 402행 `text: item.label_in(lang)` |
| 「AI 조작 · 승인 없이 진행(설정 11)」 / AI operations · Proceeding without approval (setting 11), 경고 아이콘 | `crates/hbs_view_settings/src/text.rs` `SETTINGS_WITHOUT_APPROVAL`, `prepare.rs` 467~470행, `frame.rs` 173행 `Icon::Warning`. `hbs_schema/src/language.rs` 295행과 같은 짝 |
| 값을 모르면(읽기 전, 읽을 수 없는 파일) 이름만 든 꺼진 단추 | `hbs_view_settings/src/prepare.rs` 127~130행(`SettingState::Unknown` → `None`), `view.rs`의 `_ => Button::new(…).disabled(true)`. `hbs_workspace/src/settings.rs` 496행(읽기 전)과 1018행(`Known::Unusable`)이 `Unknown` |
| 「쓸 수 없음(분석이 낡음)」 / Unavailable (Stale analysis) | `crates/hbs_view_review/src/lib.rs` 101행 `lang.label("Stale analysis", "분석이 낡음")`, 562~565행 `hbs_assist::unavailable`(→ `hbs_schema::language::unavailable`, 306~310행) |
| `낡음` / Stale와 새로 고침 아이콘. 목록은 첫 메모 대신, 상세는 출처 줄 다음 | 같은 파일 `stale_word`(`StatusWord::Stale`, `language.rs` 176행), `stale_line`(`DERIVED_STYLES.2` = `Icon::Refresh`, `hbs_ui/src/button.rs` 270행), 242~250행(목록), 451~454행(상세) |
| 「검토 기준이 바뀜」 / Review inputs changed | `crates/hbstudio/src/assembly_assist_review.rs` 744~746행 |
| 「파일이 이미 있음 {경로}」 / File already exists {path}, 행의 메모 「파일이 이미 있음」 | 같은 파일 248~258행 `exists_message`, 261~266행 `exists_refusal`. `write_new`의 `Refused { analysis: Some(...) }` |
| 낡은 행의 수락 → 알림 `낡음` | 같은 파일 `review_action`의 `if file.stale { refusal_message(&ReviewRefusal::Stale) }`. `hbs_assist/src/review_state.rs` 154행 `R::Stale => StatusWord::Stale.phrase()` |
| 알림이 「대화 알림」과 상태 표시줄에 | `crates/hbstudio/src/assembly_assist.rs` 398~411행 `host_chat_notice`(`translated_notice`와 `host_note("대화 알림")`) |
| `hbs export · {폴더} · Started · AI agent · {name} · {approval}` / `… · 시작 · AI 에이전트 · {이름} · {승인}` | `crates/hbs_cli/src/export.rs` `started_by_note_in`, `started_by_words`. `hbs_schema/src/language.rs` 235~237행(승인 셋), 299행 `StartedByAnAiAgent` |
| `… · 시작 · 이 버전이 모르는 값 {원문}` | `export.rs` `StartedByRecord::Unrecognized`의 갈래(`head`는 ` · ` 앞, `ValueUnknownToThisVersion`, 275행) |
| 시작한 쪽 줄이 먼저, 미완 줄이 다음. 실패면 원인 한 줄 | `export.rs` `Exported::notes`(`started.into_iter().chain(incomplete)`), `main.rs`의 `Ok(exported)` / `Err` 갈래 |
| `breakpoint.stops_at`, `record.started_utc`, `path`, `run.file` | `crates/hbstudio/src/assembly_operate_run.rs` 474행, `assembly_operate_look.rs` 766·597행. `assembly_operate.rs` 237~242행의 문서 주석 |

4. **핵심 gate PASS**(아래). 시험 코드는 바꾸지 않았다. `ux.md`를 읽는 크레이트 열의 시험이 모두 통과했다. `hbs_schema`의 두 표 대조와 "규칙 뒤에 표가 없음" 시험도 그 안에 든다. 새 항목은 규칙 뒤의 글머리 항목이고 표가 아니다.

## 설계 결정과 이유

1. **판 줄.** `f2c5b15`는 이 꾸러미의 base인 f2c5b157(AIC-TGL을 합친 main)의 앞 일곱 자다. 판 이름과 날짜는 그대로 두었다.
2. **토글의 모양(판단 3).** 코드가 정한 것만 적었다. 손잡이의 자리는 `justify_start`와 `justify_end`이고, 왼쪽에서 오른쪽으로 놓이는 배치에서 각각 왼쪽 끝과 오른쪽 끝이다. 채움은 켜짐의 `bg`와 꺼짐의 테두리뿐인 고리다. 스위치의 크기, 비율, 색은 쓰지 않았다.
3. **무장 창의 키.** 예외 행에서 `Space`도 행을 활성으로 한다. 코드(`tree.rs` 660행)가 그렇고, 설명서의 「목록과 트리 다루기」 표와도 같다. 그래서 `Enter`와 함께 적었다.
4. **"체크 칸".** 벤치 연결 확인 창과 무인 실행 허가 창의 "체크 칸은 없습니다"를 "토글은 없습니다"로 바꿨다. 무장 창의 표시가 토글이 되었으니 같은 낱말로 맞춘 것이다. 뜻은 같다.
5. **낡은 행의 수락 알림.** 뷰는 수락할 수 없는 행에 수락을 보내지 않는다(`hbs_view_review/src/lib.rs`의 `accept`가 `acceptance`의 `selectable`을 본다). 그래서 사람이 그 알림에 닿는 길을 지어 쓰지 않았다. "낡은 행의 수락이 앱에 닿으면"으로만 적었다.
6. **분석이 읽는 것의 사람 낱말.** `NewFileInputs`(`assembly_assist_review.rs`)를 사용자 글로 옮겼다:
   - DUT 프로필
   - 팩과 레지스트리
   - 연 폴더와 그 훑기
   - 열린 테스트 문서의 글
   - 저장 안 된 DUT 프로필 문서의 글
   - 저장된 파일(입력 세대)

   AIC-STALE 「남은 것」 1(모든 저장이 낡게 함)은 본문과 한계 둘 다에 적었다. 사람이 "벤치 파일을 저장했는데 왜 낡나"를 묻지 않게 하기 위해서다.
7. **NOTICE의 시험 행.** `tests/toggle/mod.rs`의 머리 주석이 gpui 시험 무늬(Apache-2.0)를 적고 `../../NOTICE.md`를 가리킨다. 그런데 표의 창 없는 시험 행에 그 파일이 없었다. 같은 꼴의 다른 시험(`tests/{picker,table,tree,modal,tabs}/mod.rs`)이 든 행에 `toggle`을 더했다. 출처 표기에 빈 곳을 남기지 않으려는 것이다. 받지 않으면 되돌리면 된다(94행 한 낱말).
8. **ux.md 8.1의 표기 열.** 바꾸지 않았다. 낡은 행의 모양은 지금의 "행과 상세의 모양은 [출발점]"에 든다. 낡은 행을 수락하지 않는 것과 본 분석으로만 수락하는 것은 AIC-STALE 판단 1의 규칙이다. 이것을 [요구]로 둘지는 주도 세션이 정할 일이라 표기를 짓지 않았다(「리드에게 요청」 2).

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui]; crate entries []; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 3 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2176 file(s) from 70 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 446 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate는 한 번 돌았다. 커밋 전의 작업 트리였고, 바뀐 것은 세 파일뿐이었다.
- Paths 줄은 `3 changed path(s) authorized`다.
- 커밋은 그 내용 그대로이고, 그 뒤 고친 것은 없다.
- 전체 로그는 `D:\hbstudio-wt\n2\target\aic-doc2-gate1.log`에 있다.

## 계약과 다른 점, 남은 것

1. **ux.md 3절 「라벨의 아이콘」 표에 변경 검토의 행이 없다.** 낡은 새 파일 행의 `낡음`이 `Refresh`라는 것은 8.1절에만 적었다. 브리프가 든 자리(8.1, 「AI 조작의 이유 글」) 밖이라 그 표에는 행을 더하지 않았다(「리드에게 요청」 1).
2. **8.1절의 표기 열**(설계 결정 8).
3. **AIC-CLI 「남은 것」 3**(이스케이프가 아는 철자로 풀리는 멤버는 아는 값의 줄)은 설명서에 적지 않았다. 읽기의 몫이고 시험되지 않은 동작이라서다.
4. 설명서의 대조표에는 검토 **[수락]**의 다른 이유(「쓸 수 없음(원문이 바뀜)」 같은 것)의 영어 짝이 원래 없다. 이 꾸러미는 새 글만 더했다.
5. **소유자 확인 필요**(새로 지어 쓴 모양은 없다): AIC-TGL과 AIC-STALE이 남긴 넷과 하나가 그대로다. 스위치의 크기와 색, 꺼진 토글과 이름만 든 단추, 근거 트리 행의 스위치 자리, 긴 줄의 잘림, 낡은 새 파일 행의 모양이다. 설명서의 "왼쪽 끝"과 "오른쪽 끝"이 실제 창에서 그렇게 보이는지도 함께 보면 된다.
6. `NotInThisStage`는 이 범위에 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. ux.md 3절 「라벨의 아이콘」 표에 변경 검토의 행(낡은 새 파일 행의 `낡음` `Refresh`)을 둘지 정해 주세요. 두려면 문서 꾸러미의 한 줄입니다.
2. ux.md 8.1 「새 파일의 제안」 행의 표기 열을 정해 주세요. 정할 것은 낡은 행을 수락하지 않는 것과 본 분석으로만 수락하는 것이 [요구]인지입니다. 지금은 표기 없이 "꾸러미 AIC-STALE"로만 적었습니다.
3. NOTICE.md 94행에 `toggle`을 더한 것(설계 결정 7)을 받을지 정해 주세요.

REPORT AIC-DOC2 241206f5f2154346e1ca6417248ea255eb17adb4 gate=PASS

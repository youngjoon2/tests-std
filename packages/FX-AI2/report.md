# FX-AI2 보고
- rev: 16 | package: FX-AI2 | status: done
- branch: pkg/FX-AI2 | commit: dcb33a2ccddb4e9d9da452c4fbb6a60252fd5bb4 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일:

- **FR-UXB-6의 남은 몫(주요): 고침.** 같은 대화의 다음 요청은 앞 턴이 남긴 사본 위에서 일한다.
  - 시험
    - `hbstudio` `fx_ai2::the_next_request_works_on_the_copy_the_earlier_turn_left`: 재생 상대 `fixtures/s9/ai_turns/turns.script`의 다섯 요청, 둘째 대화는 `fixtures/s6/scenario/review.script`.
    - `hbstudio` `fx_ai2::a_step_range_carries_on_with_the_step_the_earlier_turn_left`: 같은 대본의 두 요청.
    - `hbs_assist` `proposal::tests::what_a_review_still_proposes_is_the_next_copy_without_the_rejected_changes`, `step_attachment::tests::a_step_copy_continues_from_the_document_an_earlier_turn_left`.
    - `hbs_view_conversation` `tests::a_chip_names_the_earlier_turns_copy_it_carries_and_says_when_it_is_stale`.
  - 고치기 전 코드에서의 실패. 기준(1ee682d3)의 규칙은 둘이다. 요청마다 사본을 문서에서 새로 만들고, 수락하지 않은 조각이 남았으면 먼저 알린다. 그 규칙으로 되돌린 변이(M1)에서 첫 시험은 둘째 요청에서 실패한다. 실패 글은 `"turn two" was not sent: ["Unreviewed proposals remain · 1 proposed parts are not accepted yet. …"]`다. 같은 요청을 다시 보내면 사본은 원래 글이고, 검토에는 둘째 턴의 바뀜만 있다.
  - 구현을 하나씩 되돌린 변이와 그때 실패하는 자리. 모두 고친 코드에 넣어 돌렸다가 되돌렸다.
    - M2 `copy_of`가 거절한 조각까지 담음: 넷째 요청의 사본에 `wait 2 ms`가 남아 실패한다(수용 기준 2).
    - M3 회수한 제안의 기준을 문서로 바꾸지 않음: 둘째 턴의 검토가 `eligible.hbt` 대 사본, 1행이라 실패한다(목표 2).
    - M4 에이전트가 그대로 둔 이어 쓴 사본을 검토에서 뺌: 넷째 턴 뒤 검토 파일이 0개라 실패한다.
    - M5 낡음 검사 없음: 턴 사이에 문서를 고친 뒤의 첫 보냄이 그대로 가고 `사본 · 낡음` 줄이 없어 실패한다(수용 기준 3).
    - M6 제 검토 없이 끝난 요청 뒤 되살리지 않음: 셋째 요청(에이전트가 거부) 뒤 검토 파일이 0개라 실패한다.
    - M7 step 범위의 사본을 문서에서 다시 자름: step 시험의 둘째 사본이 `wait 1 ms`라 실패한다.

바꾼 것:

- **`hbs_assist`.** 공개 표면을 넓히기만 했다.
  - `ReviewSnapshot::remaining(첨부) -> Option<Remaining>`: 검토가 그 첨부에 아직 제안하는 조각과, 그 행 가운데 낡은 것이 있는지.
  - `ReviewSnapshot::copy_of(&Remaining)`: 검토의 기준에 그 조각들의 바뀜을 더한 문서. 이것이 다음 사본이다.
  - `ReviewSnapshot::keeping(첨부들)`: 그 첨부들의 행만 남긴 검토.
  - `StepAttachment::continued(문서 전체)`: 같은 첫 줄 아래에 그 문서의 step 바이트를 둔 사본. step 밖이 바뀐 문서는 거부한다.
  - `ConversationSnapshot::turns()`: 이 대화에서 시작한 요청의 수(턴 번호).
- **`hbs_view_conversation`.**
  - `AttachmentChoice::carried: Option<CarriedCopy>`(`turn`, `stale`)와 `carried_text`, `shows_stale`를 더했다.
  - 칩은 기준 판 앞에 `<k>턴의 사본`을 그리고, 사본이 낡았으면 Refresh와 `낡음`을 그린다.
  - 새 필드라서 이 구조체를 리터럴로 짓는 곳은 그 필드를 더해야 한다. 그런 곳은 이 범위 밖에 없다.
- **`hbstudio/src/assembly_assist.rs`.**
  - `submit_chat`이 첨부마다 사본을 어떻게 만들지 정한다.
    - 이어 씀: 앞 턴에 보낸 같은 첨부가 있고, 검토가 그 첨부의 바뀜을 아직 제안하고, 낡은 행이 없고, 기준이 같을 때.
    - 다시 만듦: 검토가 바뀜을 제안하지만 기준이 바뀌었을 때.
    - 문서에서: 그 밖.
  - 버릴 것이 있으면 첫 보냄은 아무것도 보내지 않고 알린다. 다시 만들 사본은 `사본 · 낡음`, 이어 쓰지 않는 파일의 조각은 기존의 `검토하지 않은 제안이 남음`이다. 같은 검토 위에서 같은 글을 다시 보내면 간다.
  - 사본은 배경의 `prepare_copies`가 짓는다. 이어 쓰거나 다시 만든 사본이 있으면 요청 아래에 `보낸 사본` 줄이 첨부마다 한 줄씩 적는다.
  - 칩의 `carried`를 짓는다. 검토가 바뀔 때마다(`AssistEvent::ReviewChanged`를 구독) 칩을 다시 짓는다.
  - 요청이 제 검토 없이 끝나면(거부, 준비 실패, 보내기 전 취소) `restore_review`가 그 요청이 이어 쓴 사본의 행을 되살린다.
  - 수락의 편집과 검토의 다시 짓기가 도는 동안에는 보내지 않는다: `검토를 반영하는 중`.
  - 대화를 열 때 알린 보냄, 검토한 턴, 되살릴 검토도 비운다.
- **`hbstudio/src/assembly_assist_review.rs`.**
  - 회수한 제안의 기준을 그 첨부의 검토 기준(문서, 또는 가린 사본)으로 바꾼다.
  - 에이전트가 이어 쓴 사본을 그대로 두었으면(`Unchanged`) 보낸 사본이 그대로 제안이다.
  - 턴의 검토가 나오면 그 턴을 검토한 턴으로 둔다.
- **fixture**: `fixtures/s9/ai_turns/turns.script`. 새 파일이고 손으로 썼다.
- **계약 문서.** 파일 끝에 붙이지 않고 모두 관련 절의 하위 절로 두었다.
  - 설계 9장(보호 경로, 범위의 `protected` 줄): 「제안 대상」 아래의 「턴 사이의 사본」.
  - `hbs_assist.md`: FX-AI 절 다음의 「FX-AI2 · 앞 턴의 사본 위에서 일하는 다음 요청」(확인 순서 절의 하위 절).
  - `hbs_agent.md`: 「턴과 권한」 절의 「FX-AI2 · 앞 턴의 사본」. 이 크레이트의 코드는 그대로다.
  - `hbs_view_conversation.md`: FX-AI 칩 절 아래의 「FX-AI2 · 앞 턴의 사본을 이어 쓰는 칩」.
  - `hbs_view_review.md`: 머리 절 아래의 「FX-AI2 · 여러 턴의 바뀜이 모인 검토」. 이 크레이트의 코드는 그대로다.
  - `hbstudio.md`: FX-UI2 절의 「남은 제안」을 새 규칙대로 고치고, 6단계 조립 절에 「앞 턴의 사본 위에서 일하는 다음 요청」을 더했다.

새 화면 라벨(영어 / 한국어). 새 상태 낱말은 없다. `낡음`/`Stale`은 ux 3절의 신선도 낱말이다.

- `Copy · Stale` / `사본 · 낡음`(호스트 줄의 머리)
- `{name} (base revision {a}, now {b})` / `{name}(기준 판 {a}, 지금 판 {b})`
- `{list} · The document changed between turns. A new request makes the copy again from the document and discards {n} proposed parts not yet reviewed. To send it so, send the same request again.` / `{list} · 턴 사이에 문서가 바뀌었습니다. 새 요청은 사본을 지금 문서에서 다시 만들고 검토하지 않은 제안 조각 {n}개를 버립니다. 그렇게 보내려면 같은 요청을 한 번 더 보내세요.`
- `Copies sent` / `보낸 사본`(호스트 줄의 머리)
- `{name} · Copy of turn {k} · Base revision {rev}` / `{name} · {k}턴의 사본 · 기준 판 {rev}`
- `{name} · Copy made again from the document · Base revision {rev}` / `{name} · 지금 문서에서 다시 만든 사본 · 기준 판 {rev}`
- 칩: `Copy of turn {k}` / `{k}턴의 사본`
- `The review is being applied` / `검토를 반영하는 중`
- `Copy changed outside the step range` / `step 범위 밖이 바뀐 사본`
- 고친 FX-UI2 본문(머리 `검토하지 않은 제안이 남음`은 그대로): `{n} proposed parts are not accepted yet. Their files are not attached to this request, so a new request discards them. Review them first, or send the same request again to discard them.` / `아직 수락하지 않은 제안 조각 {n}개가 있습니다. 그 파일이 이번 요청에 붙지 않아 새 요청이 이 제안을 버립니다. 먼저 검토하거나, 버리려면 같은 요청을 한 번 더 보내세요.`

## 수용 기준별 근거

공통 규칙 4절:

1. 지적 하나를 고쳤다. 시험 이름, 고치기 전의 실패(M1), 변이 M2~M7은 위에 적었다.
2. 4절의 판단(D-1~D-18)이 걸린 지적이 아니다. 설계 9장과 계약 문서는 지시의 판단 1~3대로 고쳤다.
3. 눈으로 봐야 하는 것은 아래 "소유자 확인 필요"에 적었다.
4. 핵심 gate가 통과했다(아래).

지시의 수용 기준:

1. **둘째 턴은 첫 턴의 사본 위에서 일한다.** 시험 `the_next_request_works_on_the_copy_the_earlier_turn_left`.
   - 첫 요청의 사본은 `before.hbt`다. 대역이 `Delay`를 2 ms로 고친다(`eligible.hbt`).
   - 둘째 요청이 에이전트에게 준 사본은 `eligible.hbt`다. 대역이 권한 요청을 기다리는 동안 사본 폴더에서 읽은 바이트다. 대화에는 `보낸 사본 · example.hbt · 1턴의 사본 · 기준 판 <판>`이 두 언어로 있다.
   - 대역이 `Power`를 4 ms로 더 고치면 검토는 `before.hbt` 대 두 바뀜이 든 사본이고 2행이다(목표 2).
   - 셋째 요청은 대역이 JSON-RPC 오류로 거부한다. `턴 실패` 뒤 검토의 2행이 되살아나고, 사본은 두 바뀜을 담는다.
   - step 범위(`a_step_range_carries_on_with_the_step_the_earlier_turn_left`): 둘째 사본은 같은 첫 줄 아래에 첫 턴이 고친 step이다. 검토는 문서 전체 대 두 턴의 바뀜이다.
2. **거절한 조각은 다음 사본에 없다.** 같은 시험에서 `Delay`의 조각을 거절(`Assist::reject_review`)한다. 넷째 요청의 사본은 `Power`의 바뀜만 담는다(`Delay`는 `wait 1 ms`로 돌아온다). 대역이 사본을 그대로 두면 검토는 그 바뀜 1행이다.
3. **턴 사이에 문서를 고치면 먼저 알리고, 다시 보내면 다시 만든다.** 같은 시험에서 사람이 문서의 `Delay`를 7 ms로 고친다.
   - 칩이 `carried = {turn 4, stale}`이고 `4턴의 사본`과 Refresh `낡음`이 그려진다.
   - 첫 보냄: 두 언어의 고정 글로 `사본 · 낡음` 줄이 선다. 요청 줄도 권한 요청도 없고, 검토 1행이 남는다.
   - 같은 글을 다시 보내면 사본은 지금 문서(7 ms)다. 대화에는 `보낸 사본 · example.hbt · 지금 문서에서 다시 만든 사본 · 기준 판 <지금 판>`이 있다. 그 턴의 검토는 고친 문서 대 사본이다.
   - 대역의 일지가 대본의 `> ` 줄과 같다. 낡은 사본의 첫 보냄은 아무것도 보내지 않았다.
   - 목표 5: 대화를 닫고 Claude 대역으로 새 대화를 연다. 같은 파일의 사본은 지금 문서이고(앞 대화의 남은 제안이 없다) 칩에 `carried`가 없다.
4. **새 화면 라벨은 두 언어이고 새 상태 낱말은 없다.** 라벨은 위 목록이다. 시험이 한국어와 영어의 글을 모두 본다.

## 설계 결정과 이유

1. **검토가 사본의 기준이다.** 다음 사본은 검토의 기준(문서, 또는 가린 사본)에 검토의 남은 행의 바뀜을 더한 것이다(`target_for`).
   - 수락한 바뀜은 이미 문서에 있고 검토는 다시 지어졌다. 거절한 바뀜은 행이 없다. 그래서 따로 쥔 사본 상태가 검토와 어긋날 수 없다.
   - 비교하지 못한 파일(TOML 오류, 보호 키, UTF-8 오류 같은 것)의 바이트는 싣지 않고 문서에서 다시 만든다. 검토가 보이지 못한 바뀜을 사본이 지니면 숨은 상태이기 때문이다. `보낸 사본` 줄에 그 파일이 없으므로 대화에 드러난다.
2. **문서와의 비교는 조립이 한다.** `hbs_agent`는 그대로다. 그 크레이트는 보낸 바이트와 회수한 바이트를 견주고, 조립이 그 제안의 기준을 첨부의 검토 기준으로 바꾼다. 에이전트가 그대로 둔 이어 쓴 사본(`Unchanged`)은 보낸 사본이 그대로 제안이다. 그래서 여러 턴의 바뀜이 한 검토에 모이고, 동결된 대화 계약은 건드리지 않는다.
3. **낡음의 판단.** 열린 문서는 같은 문서의 같은 판이어야 하고, 열지 않은 파일은 같은 바이트여야 한다. 열지 않은 파일의 버퍼 판은 그 버퍼 밖에서 뜻이 없다. 검토의 행이 이미 `낡음`이어도 낡음이다. 수락은 기준을 새 판으로 옮기므로 낡음이 아니다.
4. **알리는 때.** 버릴 것이 있을 때만 알린다. 검토가 아직 제안하는 바뀜을 지닌 사본이 낡았을 때와, 이어 쓰지 않는 파일의 조각이 남았을 때다. 지닌 바뀜이 없는 사본은 지금처럼 말없이 문서에서 만든다. 버릴 것이 없으니 매번 묻는 소음을 피했다.
5. **제 검토 없이 끝난 요청.** `begin_prompt`가 검토를 비우므로, 거부된 요청 뒤에는 이어 쓴 바뀜이 검토에서 사라진다. 그러면 다음 요청이 그 바뀜을 말없이 다시 싣거나 잃는다. 그래서 그 요청 앞의 검토에서 이어 쓴 사본의 행만 되살린다. 버리기로 한 행(낡은 사본, 뺀 파일)은 되살리지 않는다. 그래서 FX-UI2의 시험(보낼 상대가 없는 대화)에서 검토는 지금처럼 빈다.
6. **턴 번호.** 모델의 요청 수(`turns()`)다. `<k>`는 지금 검토를 낸 턴이다. 거부된 요청은 번호를 쓰지만 검토를 내지 않으므로, 그 뒤의 사본은 여전히 그 앞 턴의 것이다(시험의 넷째 요청은 `2턴의 사본`).
7. **보이는 곳.** 보내기 전에는 칩이, 기록으로는 `보낸 사본` 줄이 보인다(판단 2의 "대화에 보인다"). 처음 문서에서 만든 사본은 줄을 쓰지 않는다. 그래서 첫 요청의 대화는 지금 모습 그대로다.
8. **반영 중의 보냄 거부.** 수락의 편집과 검토의 다시 짓기 사이에는 기준 판이 옮겨 가는 중이다. 그때는 이어 쓸지 낡았는지 정할 수 없다. 낡음으로 잘못 알리지 않으려고 거부한다.
9. **step 범위.** 이어 쓴 step 사본은 검토의 문서 전체에서 원본의 step 앞뒤 바이트 사이를 잘라 같은 첫 줄 아래에 둔다. FX-AI의 규칙은 그대로 두었다: 범위는 고른 판에 묶이고, 문서가 바뀌면 칩이 `낡음`이고 다시 첨부해야 한다. `tests/fx_ai`가 그 규칙을 박아 두었고 범위 밖이다.
10. **차례.** 칩의 거부(문서가 닫힘, 낡은 step 범위, 다른 글로 연 파일)를 알림보다 먼저 본다. 그 첨부로는 어차피 보낼 수 없기 때문이다.
11. **`mod fx_ai2;`의 자리.** `mod fx_ai;` 바로 다음, 같은 묶음이다(rustfmt의 차례).

## gate 출력

```
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_assist, hbs_view_conversation, hbstudio]; crate entries [hbstudio]; readers of changed files [hbstudio (docs/interfaces/hbstudio.md, fixtures/s9/ai_turns/turns.script)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1525 file(s) from 49 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 405 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
...
test result: ok. 287 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 52.93s
...
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **새 fixture 폴더.** 문서 2차가 `fixtures/README.md`에 옮길 설명이다.
  - 폴더: `fixtures/s9/ai_turns/`.
  - 담는 것: `turns.script`. 재생 상대(`hbs-peer`)의 ACP 대본(`hbs-transcript 1`)이다.
    - 초기화와 `session/new`. 머리 지시는 `! capture @EDIT_DIR@ "cwd":" "`다.
    - `session/prompt` 다섯. 첫째·둘째·넷째·다섯째는 사본 폴더 안 `example.hbt` 위치의 편집 권한 요청 하나(`allow_once`)와 `end_turn`이다. 셋째는 JSON-RPC 오류 응답(`-32603`, `Example failure`)이다.
    - 끝은 `! hold`다.
  - 손으로 썼다.
  - 읽는 시험: `hbstudio`의 `tests/fx_ai2`(두 시험). 첫 시험은 대역의 일지를 대본의 `> ` 줄과 견준다.
- **step 범위의 남은 몫.** step 범위에서 조각 하나를 수락해 문서가 바뀌면, FX-AI대로 칩이 `낡음`이고 다시 첨부해야 한다. 다시 고른 범위는 새 첨부라서, 남은 조각은 `검토하지 않은 제안이 남음`으로 알린 뒤 버린다. 수락 뒤에도 같은 step을 이어 쓰려면 FX-AI의 규칙과 `tests/fx_ai`를 바꿔야 한다(요청 3).
- **판의 글.** `기준 판 <a>, 지금 판 <b>`의 판은 칩의 `기준 판`과 같은 버퍼 판 번호다(시험에서는 0과 1). 열지 않은 파일은 다이제스트(`sha256:<12자>…`)다.
- **소유자 확인 필요.**
  - 칩 한 줄(이름, 담는 것, `<k>턴의 사본`, 기준 판, `낡음`, 가린 필드)이 보조 영역의 폭에서 잘리는지.
  - 기록에 놓인 `사본 · 낡음` 줄과 `보낸 사본` 줄의 모습.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **설명서와 ux.** 둘 다 범위 밖이다. 새 규칙대로 고칠 꾸러미가 필요하다(문서 2차).
   - `docs/manual`의 "주의: 새 요청을 보내면 남은 제안이 사라집니다"와 그 흐름.
   - `docs/spec/ux.md` 8.1절의 「붙인 것」 행(칩의 `<k>턴의 사본`).
2. **ADR 0043**(FX-ASK1이 쓴다)에 적을 결정.
   - 검토가 다음 사본의 기준이다(남은 행의 바뀜만 싣는다).
   - 낡음의 판단은 같은 판 또는 같은 바이트다.
   - 버릴 것이 있을 때만 먼저 알린다.
   - 제 검토 없이 끝난 요청 뒤에는 이어 쓴 사본의 행을 되살린다.
   - 비교하지 못한 파일의 바이트는 싣지 않는다.
3. **step 범위의 수락 뒤 이어 쓰기**를 넣을지 정해 주세요(위 "남은 것"). 넣는다면 FX-AI의 규칙과 `tests/fx_ai/attach.rs`의 기대를 바꾸는 꾸러미가 필요하다. 지금 그 시험은 수락 뒤 칩이 `낡음`이고 다시 보내면 거부되기를 기대한다.

REPORT FX-AI2 dcb33a2ccddb4e9d9da452c4fbb6a60252fd5bb4 gate=PASS

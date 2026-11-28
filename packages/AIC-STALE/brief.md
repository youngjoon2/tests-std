# AIC-STALE 새 파일 제안 행의 낡음, 사실 글의 전송 필드 이름 (AI 조작의 후속, G)

## 문제

1. **새 파일 제안 행의 낡음.** AI 조작 `import_test`는 변경 검토에 새 파일의 제안 행(`새 파일 {경로}`)을 놓고, 조립이 그 파일을 지금 검토와 같은 분석(`review_context`, `assess_new`)으로 한 번 분석해 행에 싣는다(`crates/hbstudio/src/assembly_assist_review.rs`의 `review_new_file`, `crates/hbs_assist/src/review_state.rs`의 `NewFileRow`). 그 뒤 분석이 읽은 문맥(DUT 프로필, 벤치, 대상, 프로젝트의 팩과 파일 같은 것)이 바뀌어도 행은 옛 분석을 그대로 보인다. 수락은 그때 다시 분석하고 쓰기는 그때의 분석을 따르므로 쓰이는 파일은 맞지만, 사람이 보는 분석(전원을 넣는 줄, 오른 설정값, 풀리지 않은 줄)이 지금 문맥의 것이 아니다. 판정 파일 `packages/FR/judgment.md`의 「AIC-A」 남은 것 3이 후속으로 남겼다.
2. **사실 글의 전송 필드 이름.** `crates/hbstudio/src/assembly_operate_run.rs` 474행의 `unwritable("stops_at")`는 화면과 에이전트에게 가는 `사실을 쓰지 못함: {글}`에 전송 필드 이름을 그대로 싣는다. 그래서 정책 `tools/policy/wire-fields.txt`에 AIC-F가 더한 결과 멤버 `documents_outside`, `stops_at`을 넣으면 gate의 훑기가 걸린다. 판정 「AIC-F」의 마지막 두 행이 후속으로 남겼다.

## 목표

1. 새 파일 제안 행의 분석이 만들어진 뒤 그 분석이 읽은 문맥이 바뀌면, 행은 낡았음을 보이고 지금 문맥으로 다시 분석된다(판단 1).
2. 사실 글이 전송 필드 이름을 그대로 싣지 않는다. 그 뒤 `wire-fields.txt`에 `documents_outside`, `stops_at`을 넣고 gate를 통과한다.

## 판단 (주도 세션)

1. **낡은 새 파일 행.** 다른 검토 행의 낡음과 같은 낱말과 아이콘이다(`ux.md` 3절의 신선도 `낡음` / `Stale`, 아이콘 `Refresh`, 검토 행의 `ReviewRefusal::Stale` 메모). 낡은 동안 행은 수락할 수 없고 "모두 수락"에 들지 않는다. 조립은 문맥이 바뀌면 그 행을 처음 분석한 길과 같은 길로 배경에서 다시 분석하고, 새 분석이 오면 행이 그 분석을 보이고 낡음이 풀린다. 다시 분석하는 중에 문맥이 또 바뀌면 마지막 문맥의 분석만 행에 든다(앞의 것이 늦게 와도 덮지 않는다). 사람은 본 분석으로 수락한다: 수락의 다시 분석이 행이 보인 분석과 다르면(사람의 확인이 필요해지거나 수락할 수 없게 되면) 쓰지 않고 새 분석을 행에 보인다. 이 마지막 규칙이 이미 그렇다면 그 시험을 더하고, 아니면 고친다.
2. **무엇이 문맥인가.** 행의 분석이 실제로 읽는 입력이 문맥이다. 어떤 사건이 그 입력을 바꾸는지는 코드에서 읽고 보고에 표로 적는다. 분석이 읽지 않는 것의 바뀜으로 행을 낡게 하지 않는다.
3. **사실 글.** `사실을 쓰지 못함: {글}`의 `{글}`은 같은 함수의 다른 글과 같은 꼴로 짓는다(꾸러미 AIC-F 수정 회차 2의 커밋 `bc5a7594`가 `started_utc`에 한 것). 전송 필드 이름과 같은 따옴표 글을 조립에 두지 않는다. 그 뒤 `tools/policy/wire-fields.txt`에 두 이름을 더하고, 걸리는 다른 자리가 있으면 같은 꼴로 고친다. 정책 파일의 다른 줄은 바꾸지 않는다.
4. 사용자 설명서와 `ux.md`는 이 꾸러미에서 고치지 않는다. 바뀐 화면 글을 보고의 「리드에게 요청」에 적으면 뒤의 문서 꾸러미가 옮긴다. 계약 문서(`hbs_view_review.md`, `hbs_assist.md`, `hbstudio.md`)는 이 꾸러미가 고친다.

## 필독

- `AGENTS.md`(Rev 18)
- `docs/interfaces/hbs_view_review.md`의 「AI 조작: 새 파일의 제안」, `docs/interfaces/hbs_assist.md`의 검토와 「AI 조작」, `docs/interfaces/hbs_control_mcp.md` 4.4절 (b)
- `docs/spec/ux.md` 3절(신선도), 8.1절(변경 검토와 새 파일의 제안)
- 판정 파일의 「AIC-A」·「AIC-F」 절, `packages/AIC-A/report.md`, `packages/AIC-F/report.md`
- `tools/README.md`의 전송 필드 훑기

## 범위

`scope.txt`의 경로다. `tools/policy/wire-fields.txt`는 `protected` 줄로 이 꾸러미에 허락한다.

## 수용 기준

1. 새 파일 제안이 분석된 뒤 그 분석이 읽는 문맥을 바꾸면(적어도 DUT 프로필을 바꾸는 사례) 행이 `낡음`을 보이고 수락할 수 없으며 "모두 수락"에 들지 않음을 창 없는 앱 시험이 본다.
2. 같은 시험에서 다시 분석이 끝나면 행이 지금 문맥의 분석을 보이고 낡음이 풀린다. 두 번 잇달아 바꾸면 마지막 문맥의 분석만 남는다(사건으로 차례를 정한다, sleep 없음).
3. 분석이 읽지 않는 입력의 바뀜은 행을 낡게 하지 않음을 보는 시험 하나.
4. 수락 때의 다시 분석이 행이 보인 분석과 다르면 쓰지 않음을 보는 시험.
5. 트리에 `unwritable("stops_at")`처럼 전송 필드 이름을 그대로 싣는 사실 글이 없고, `wire-fields.txt`에 `documents_outside`, `stops_at`이 있으며 핵심 gate의 훑기가 통과한다.
6. 핵심 gate PASS. 새 시험마다 잡을 변이를 보고에 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-STALE\report.md`

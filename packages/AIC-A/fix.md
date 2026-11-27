# AIC-A 수정 회차 1

- reviewed_commit: da48e2b4e6f7fa38199618d68ca0806d4f8c13e8 | 검토: 없음(별도 검토가 붙지 않는 꾸러미) | 판정: 이 파일과 `packages/FR/judgment.md`의 「AIC-A」 절
- 앞 보고는 `report-r1.md`(status: blocked)다. 이 회차의 보고를 `report.md`에 새로 쓴다. "변경 요약"의 맨 앞에 아래 번호마다 한 일(고침, 또는 이의와 근거)을 적는다.
- 같은 worktree, 같은 가지에 커밋을 더한다. 범위가 넓어졌다(`scope.txt`).

## 주도 세션의 판정

A1. **범위: `crates/hbstudio/src/assembly_assist.rs`(요청 1).** AIC-V의 시험 `an_operation_answer_and_a_revoke_reach_the_model_and_its_refusal_is_told`의 기대값과 문서 주석을 모델의 실제 답으로 고친다. 그 시험이 두 팔(답과 거두기)이 서로 다른 모델 메서드로 가는 것을 결과로 가르게 한다(판정 「AIC-V」의 남은 것). `propose_new_file`을 다 쓰면 `operate_refusal`의 `OperateError::NotInThisStage` 팔과 그 갈래를 지운다. 이 꾸러미의 세 크레이트에 `NotInThisStage`가 없어야 한다.

A2. **새 파일의 제안(요청 2).** 이 회차에 쓴다. 계약 변경을 주도 세션이 이 파일로 허락한다(`hbs_assist`의 표면, 계약 59의 4.4절과 `hbs_assist.md`, `hbs_view_review.md`).
   - (a) **글.** 행: `새 파일 {경로}` / `New file {path}`. 출처 줄: `AI 조작 카드 {n} · 가져오기 {원본 경로}` / `AI operation card {n} · import {source path}`. 수락과 거절은 지금 검토의 행과 같은 단추와 낱말이다. `hbs_view_review.md`에 적는다. `ux.md`의 자리는 문서 꾸러미가 옮긴다(보고에 적는다).
   - (b) **분석.** 새 파일의 제안은 지금 검토의 행과 같은 분석을 지난다: 빈 기준과 견준 계획의 앞뒤 비교, 전원 넣는 줄과 오른 설정값의 개별 확인, "모두 수락"에서 빠짐, 미확정의 표시. 분석은 지금 검토의 분석이 일어나는 곳(조립의 검토 준비, `crates/hbstudio/src/assembly_assist_review.rs`)에서 같은 함수로 한다. 분석이 오기 전이나 분석하지 못하면 그 행은 지금 검토가 분석 없는 행에 보이는 그대로다. 위험 없음으로 보이지 않는다. 그 길에 필요한 표면(`NewFileProposal`의 모양이나 `propose_new_file`의 서명, 분석을 모델에 주는 길)은 네가 정한다. 바꾼 표면을 `hbs_assist.md`와 계약 59의 4.4절, 10절에 적는다.
   - (c) **거부.** 대상이 프로젝트 경로가 아님, 검토가 같은 대상을 이미 지님, 대상 파일이 이미 있음을 원인이 보이게 거부한다. 필요한 `OperateError` 갈래를 더해도 된다(조립의 `operate_refusal`도 같이 고친다).
   - (d) **수락.** 사람이 수락하면 조립이 그 파일을 새로 쓴다. 덮지 않는다: 그새 생겼으면 수락이 `파일이 이미 있음 {경로}`로 거부되고 쓰지 않는다. 쓰면 탭으로 연다(계약 59의 4.4절 (b)). 수락의 길은 지금 검토의 수락이 쓰는 조립의 길에 잇는다. 그 길에 필요한 사건이나 메서드를 더해도 된다.
   - **이 꾸러미가 하지 않는 것.** `import_test` 조작이 CSV를 변환해 `propose_new_file`을 부르는 것(동작 표의 조립)은 AIC-P다. 시험은 손으로 지은 제안으로 본다.

A3. **턴의 끝과 통로의 끝(요청 4).**
   - 취소 없이 끝난 턴(`finish_turn`, `failed_host_turn`): 그 턴의 카드 가운데 수행을 시작하지 않은 것(가용성 확인 중, 허용 기다림)은 `거부됨(진행 중인 턴 없음)`(`no_turn`)으로 끝내고 답한다. 사람의 창을 기다리거나 수행 중인 카드는 그대로 끝까지 간다(턴 취소의 규칙과 같다).
   - 통로가 끝난 뒤: 수행을 시작하지 않은 카드는 가용성 축의 `쓸 수 없음(통로가 닫힘)`으로 끝낸다(답은 보낼 곳이 없다). 사람이 그 뒤 [허용]할 수 없다. 수행 중이거나 사람의 창을 기다리는 카드는 끝까지 가고 답은 버린다. `OperateEvent::Ended`의 규칙은 지금과 같다.
   - 계약 59의 5절과 `hbs_assist.md`에 적는다.

A4. **받는 것.**
   - 요청 3: 막힌 `reply`를 `close`가 끊지 못하는 것은 이 판에서 받는다. `reply`는 전경에서 불리지 않고(타입으로 정해졌다), 대화가 닫히면 서버가 끝나 쓰기가 실패해 끝난다. 계약 10절과 `hbs_assist.md`의 글(지금 쓴 것)을 그대로 둔다. 후속 후보로 적는다.
   - 요청 5: 카드 한도는 행 수 256이다. 바이트 한도는 걸지 않는다.
   - 요청 6: `AI 조작의 답을 보내지 못함` / `AI operation answer not sent`를 받는다.
   - 「계약과 다른 점」 1(카드 차례는 소스 안 시험)을 받는다.

## 범위

`scope.txt`의 경로다. 더한 것: `crates/hbstudio/src/assembly_assist.rs`, `crates/hbstudio/src/assembly_assist_review.rs`, `crates/hbstudio/tests/**`(검토와 새 파일 제안의 앱 시험만).

## 수용 기준

1. 핵심 gate PASS. 세 크레이트(`hbs_agent`, `hbs_assist`, `hbs_view_review`)에 `NotInThisStage`가 없다.
2. A1: 고친 시험이 두 팔의 결과를 가른다(팔을 서로 바꾼 변이로 실패).
3. A2: `import-proposal.operate`의 차례에서 검토에 새 파일 행이 생기고 파일은 없다. 행의 글과 출처 줄이 두 언어로 보인다. 전원 넣는 줄이 든 제안은 개별 확인이고 "모두 수락"에서 빠진다(창 없는 앱 시험, 실제 분석). 분석이 없는 동안 위험 없음으로 보이지 않는다. 수락하면 파일이 새로 쓰이고 탭으로 열린다. 그새 파일이 생겼으면 수락이 거부되고 그 파일의 바이트가 그대로다. 거절하면 아무것도 쓰이지 않는다. (c)의 거부 셋.
4. A3: 두 규칙을 사건으로 보는 시험.
5. 새 시험마다 잡을 변이를 보고에 적는다.

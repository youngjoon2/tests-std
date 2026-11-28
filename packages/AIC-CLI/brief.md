# AIC-CLI 명령줄이 기록의 시작한 쪽을 알림 (AI 조작의 후속, 명령줄 계약 변경, N)

## 문제

AI 조작이 시작한 실행의 기록 머리에는 `started_by`가 있고(계약 59의 8절, `hbs_record::started_by`), 앱의 결과 보기와 실행 패널은 그것을 `시작 · AI 에이전트 · {이름} · {승인}` 행으로 보인다. 명령줄은 보이지 않는다. 판정 파일 `packages/FR/judgment.md`의 「AIC-R」 남은 것 4가 "`hbs show` 등 명령줄 출력"을 후속으로 남겼다. 그런 이름의 명령은 없다. 이미 있는 기록을 읽는 명령은 `hbs export`(`junit`, `csv`, `csv-lines`)뿐이다(`docs/interfaces/hbs_cli.md` 2328·2334행). 그래서 앱이 만든 기록을 명령줄로 내보내는 사람은 그 실행을 AI 조작이 시작했다는 것을 알 길이 없다. `hbs run`의 기록은 명령줄이 시작했으므로 그 멤버가 없다.

## 목표

`hbs export`가 머리에 `started_by`가 있는 기록을 내보낼 때 stderr에 그 사실을 한 줄로 알린다(판단 1). 내보내기의 바이트(stdout)와 종료 코드는 바뀌지 않는다.

## 판단 (주도 세션)

1. **알림의 꼴.** `hbs export`의 다른 알림(「꼬리 줄이 없는 기록」, `hbs_cli.md` 2388행)과 같은 머리의 한 줄이다: `hbs export · <폴더> · ` 뒤에 결과 보기의 행과 같은 글 `시작 · AI 에이전트 · {이름} · {승인}` / `Started · AI agent · {name} · {approval}`(`docs/spec/ux.md` 3절 495행). 낱말은 앱과 같은 원천(`hbs_schema::language::StatusWord`와 그 짝)에서 온다. `--lang`의 언어, 없으면 영어. 모르는 철자는 `ux.md`의 그 행이 정한 대로 `이 버전이 모르는 값 {원문}`이다. 멤버가 없는 기록에는 줄이 없다(사람이라고도 명령줄이라고도 짓지 않는다). 세 형식 모두 같다.
2. **내보내기 판은 그대로다.** JUnit·CSV·줄 단위 CSV에 멤버를 더하지 않는다(판을 올리고 모든 내보내기 바이트와 손 기준을 바꾸는 일이라 이 꾸러미의 몫이 아니다). 계약 문서의 "결과 줄과 그 밖의 사람용 출력은 시작한 쪽을 보이지 않는다"(`hbs_cli.md` 2249행)를 이 알림에 맞게 고친다.
3. **차례.** 다른 알림(찢긴 줄, 꼬리 줄 없음)과 함께 날 때의 차례를 정해 계약 문서에 적는다. 머리를 읽지 못한 기록처럼 이미 오류로 끝나는 길은 그대로다.
4. 사용자 설명서는 이 꾸러미에서 고치지 않는다. 새 글을 보고의 「리드에게 요청」에 적으면 뒤의 문서 꾸러미가 옮긴다.

## 필독

- `AGENTS.md`(Rev 18)
- `docs/interfaces/hbs_cli.md`의 `hbs export` 절들(2249행 둘레, 2328~2390행)과 알림의 꼴
- `docs/interfaces/hbs_record.md`의 `started_by`(판 4), `docs/interfaces/hbs_control_mcp.md` 8절
- `docs/spec/ux.md` 3절 495·524행
- 판정 파일의 「AIC-R」 절, `packages/AIC-R/report.md`

## 범위

`scope.txt`의 경로다. 기록 fixture가 필요하면 손으로 쓴 기록을 `crates/hbs_cli/tests/` 아래에 둔다(시험 대상 코드가 만든 것을 쓰지 않는다). 실제 `hbs.exe`로 보는 시험은 시뮬레이터나 장비를 띄우지 않는다.

## 수용 기준

1. 머리에 `started_by`가 있는 손 기록을 실제 `hbs.exe`로 세 형식 모두 내보내면 stdout 바이트가 멤버를 뺀 같은 기록의 것과 같고, 종료 코드가 같고, stderr에 판단 1의 줄이 두 언어(`--lang` 없음·`en`·`ko`)로 하나 있다.
2. 멤버가 없는 기록에는 그 줄이 없다(지금 시험이 그대로 통과한다).
3. 모르는 철자의 `started_by`는 `이 버전이 모르는 값 {원문}` 꼴의 줄이다.
4. 꼬리 줄이 없는 기록에 멤버가 있으면 두 알림이 판단 3의 차례로 난다.
5. 핵심 gate PASS. 새 시험마다 잡을 변이를 보고에 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-CLI\report.md`

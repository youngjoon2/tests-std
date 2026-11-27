# BB-DOC BB-FN·BB-FG 뒤의 설명서 맞춤

## 문제

BB-FN과 BB-FG가 화면과 명령줄의 글을 바꾸거나 더했다. 설명서에 아직 없는 것이 있다. BB-FG 보고의 「리드에게 요청」 2, 판정 파일의 「BB-FG」 절이다.

1. 예제와 새 프로젝트의 만들기가 실패했을 때의 글.
   - 지우지 못한 파일: `남은 파일 {경로}: {원인}`
   - 남은 폴더: `남은 폴더 {경로}: {원인}`. 새 프로젝트의 꼴이 예제와 같아졌다.
2. 결과 화면의 내보내기가 끝나지 않은 기록에 붙이는 글.
   - `내보냄 · {형식} · {경로}` 뒤에 ` · 기록 미완`이 붙는다. 찢긴 기록이면 그 줄의 행 글이 더 붙는다. 아이콘은 Warning이다.
3. BB-FN이 이미 고친 명령줄 쪽과 앱 쪽 글이 함께 읽히는지:
   - 「hbs export」의 꼬리 없는 기록 알림
   - 「hbs engine」의 종료 코드
4. 저장 교체 중 프로세스가 끝났을 때 남을 수 있는 곁 파일. 판정이 허용한 결과다.
   - `.hbs-save-<pid>-<n>.old`: 옛 바이트
   - 임시 파일: 새 바이트
   - 사용자가 그것을 보면 무엇인지 알 수 있게 쓴다. 계약 `docs/interfaces/hbs_files.md`의 「프로세스가 끝나도」 하위 절을 따른다.

5. BB-FG 별도 검토의 F1과 「계약의 문제」(`packages/BB-FG/review.md`). 글만 고친다.
   - `docs/interfaces/hbs_station.md`의 「기록부의 읽기」, `hbs_view_bench.md`의 「한 읽기」, `hbstudio.md`의 「읽기」: 윗 항목이 아래의 「읽기의 차례」(배경 읽기는 `note_ledger_read`, `note_ledger`는 곧바로 끝나는 읽기뿐)와 같은 규칙을 말하게 한다
   - `hbs_workspace.md`의 예제 시험 수, `hbs_view_review.md`의 새 항목 자리
   - 설명서 575행의 옛 꼴 「· 남은 폴더 {경로 · 원인}」, 5528행 근처의 표

## 목표

위 다섯을 설명서와 계약 문서 `docs/manual/README.md`의 해당 장에 맞춘다.

- 해당 장: 「예제 열기」, 「새 프로젝트」, 결과 화면의 내보내기(2008행 근처), 화면 글 대조표(5977행 근처), 「hbs export」, 「hbs engine」, 저장을 다루는 장.
- 대조표에는 영어·한국어 짝을 둔다.

## 판단 (주도 세션)

- 글만 고친다. 동작, 계약의 뜻, 기준 바이트를 바꾸지 않는다.
- 설명서의 화면 글은 코드의 글과 같아야 한다. 코드를 읽어 맞추고, 대조한 표본을 보고에 적는다.
- 설명서의 판 줄은 병합된 main이다.
- private 값을 쓰지 않는다. 예시는 `D:\example` 같은 가짜 경로다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\BB-FN\report.md`, `D:\hbstudio-wt\coord\packages\BB-FG\report.md`
- `packages/FR/judgment.md`의 「BB-X」, 「BB-FN」, 「BB-FG」 절
- 바뀐 코드의 글이 있는 곳(보고가 적은 파일)과 계약 문서: `hbs_files.md`, `hbs_workspace.md`, `hbs_view_results.md`, `hbs_cli.md`

## 범위

`scope.txt`의 경로다.

## 수용 기준

1. 위 1~5마다 고친 자리가 보고의 대조표에 있다.
2. 설명서의 화면 글이 코드의 글과 같다. 대조한 표본을 보고에 적는다.
3. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\BB-DOC\report.md`

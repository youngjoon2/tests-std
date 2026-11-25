# FX-UI3 화면의 남은 것 (물결 2·3)

## 문제

여러 꾸러미가 화면 쪽에 남긴 것이다. 판정은 `packages/FR/judgment.md`의 「FX-UI2e·FX-AI·FX-END·FX-GEN-W2의 요청에 대한 판정」에서 FX-UI3로 보낸 행들이다.

| 지적 | 지금의 실패 방식 |
|---|---|
| FX-END 요청 2 | 결과 보기와 실행 패널이 `run_end` 줄이 끊은 테스트를 이유 없이 `중단`으로 보인다. `RunResult::ends`(끝 자체의 줄)는 보이지 않는다. 명령줄은 `중단(<끝>)`과 끝의 줄을 보인다(`hbs_cli.md` 7.7) |
| FX-MRG2 요청 1의 읽는 쪽 | 기록 머리의 뿌리 표시(FX-CLI5가 쓰는 쪽을 한다)를 결과 보기가 읽지 않는다. 그래서 뿌리 밖 입력의 기록과 문서를 대어 보지 못하는 경우가 남는다 |
| FX-UI2e 요청 2 | 결과 보기의 판정 증거 행이 위치 낱말을 영어 `Measured`로 쓴다. ux 3절 위치 축의 고정 어휘는 `Measurement`다 |
| FX-UI2e 요청 3 | FX-RES의 [이전 실패] 단추의 영어가 `Previous failure`다. 이것은 판정 이유 `앞의 실패`의 영어와 같은 글이다 |
| FX-AI 요청 1 | 대화와 변경 검토가 같은 보조 영역의 탭이라 함께 볼 수 없다 |
| FX-AI 요청 2 | 대화 패널의 기록 높이가 고정 320px다. 보조 영역의 기본 높이(12rem)에서 다 보이지 않는다 |
| FX-GEN-W2 요청 1 (FX-BRK 요청 2) | 팔레트의 중단점 명령 넷이 늘 켜진 모양이다. 쓸 수 없을 때는 돌린 뒤에야 알림이 선다. ux 2.1.2는 이유와 함께 꺼 둔다고 정한다 |
| FX-CLI5 요청 4 | 결과 화면이 사전 점검 거부의 철자 가운데 ux 3 고정 어휘에 대응이 없는 것(예: `image-missing`)을 `이 버전이 모르는 값 <철자>`로 보인다. 이 판이 아는 철자이므로 그 문구는 사실이 아니다. 명령줄은 철자만 보인다 |
| FX-MON 요청 2 | 모니터의 효과 등급 줄이 선언 등급만 보인다. 벤치에서 가드는 제품 팩이 아닌 타입의 동작을 무장 시 `energize`로 다룬다(설계 3장). 그래서 화면의 `setpoint`가 실제로는 `energize`로 다뤄진다 |
| FX-PRJ 요청 1 | 팔레트의 `문제: 프로젝트 검사`가 늘 켜진 모양이다 |
| FX-PRJ 요청 3 | 프로젝트 검사가 DUT 프로필의 절차 파일과 팩의 그룹 명령 파일(`.hbt`)도 테스트 파일로 따로 검사한다 |
| FX-GEN-W2 요청 4 | 프로필 문서가 잎일 때 먼 층을 읽지 못하거나 사슬이 돌면, 그 문서에 아무 진단도 서지 않는다 |

## 판단 (주도 세션)

1. **끝의 표시.** 결과 보기와 실행 패널은 `TestResult::cut_by`가 있으면 `중단(<끝>)`을 보인다. `RunResult::ends`는 첫 끝과 뒤의 끝(FX-ENG5) 모두 정지 행처럼 보인다(원인 행 다음, Warning). 끝이 끊은 판정 줄은 `미평가(<끝>)`다(FX-ENG5, `hbs_cli.md` 7.8). `hbs_runs::verdict_text_in`의 `NotEvaluated` 갈래에 그 낱말을 더한다. 낱말은 `hbs_runs/src/words.rs`의 표를 쓴다. 명령줄 7.7·7.8과 같은 사실이다.
2. **뿌리 표시.** 기록 머리의 입력이 뿌리에서 쓴 상대 경로이면 결과 보기가 프로젝트 뿌리와 이어 문서를 찾는다. 받은 글 그대로이면 지금처럼 그 글로 찾는다. 표시가 없는 기록(판 1·2와 표시 전의 판 3)은 지금 규칙(FX-MRG2) 그대로다.
3. **`Measurement`.** 판정 증거 행의 영어 위치 낱말을 `Measurement`로 바꾼다. 영어 기대를 박은 시험을 함께 바꾼다.
4. **[이전 실패]·[다음 실패]의 영어.** `Previous failure row` / `Next failure row`로 바꾼다. 팔레트 제목도 같다. 한국어는 그대로다.
5. **검토의 자리.** 변경 검토는 가운데 영역의 탭으로 연다. 대화는 보조 영역에 남는다. 그래서 둘을 함께 본다. 앞 판이 저장한 배치의 옛 자리 규칙(FX-AI)은 그대로다.
6. **대화 기록의 높이.** 대화 패널의 기록은 고정 높이가 아니라 영역의 남은 높이를 채운다. 가상화한 목록이다.
7. **팔레트 가용성.** `assembly_register.rs`의 `availability`가 중단점 명령 넷에 `BreakpointList::reason`을 묻는다.
8. **풀 수 없는 사슬.** 프로필 문서가 잎이고 그 사슬을 풀 수 없으면 진단이 선다. 진단의 자리는 그 `extends` 값이고, 원인을 단다. 원인은 먼 층을 읽지 못함, 복호 실패, 사슬이 돎, 길이 한도다. 진단 종류의 철자와 두 언어 글은 네가 짓고 보고에 적는다.
9. **프로젝트 검사(FX-PRJ 요청 1·3).** `문제: 프로젝트 검사`가 폴더 없음, 훑는 중, 팩 자리 없음이면 그 이유로 꺼진다. 프로필의 `procedures`가 가리키는 파일과 팩이 그룹 명령 파일로 선언한 파일은 따로 검사하지 않는다. 선언으로 가르고 이름에서 짓지 않는다. 뺀 파일의 수와 까닭을 범위 머리에 보인다.
10. **아는 철자(FX-CLI5 요청 4).** `이 버전이 모르는 값`은 이 판이 모르는 철자에만 쓴다. 이 판이 아는 사전 점검 거부인데 고정 어휘에 대응이 없는 것은 명령줄처럼 철자를 그대로 보인다.
11. **가드의 등급(FX-MON 요청 2).** 벤치에서 가드가 등급을 올려 다루면, 모니터의 효과 등급 줄이 선언 등급 곁에 가드의 등급을 보인다(예: `효과 등급 · setpoint · 가드 energize`). 판단의 근거는 레지스트리의 팩 상태와 설계 3장의 규칙이다. 엔진의 `bench_effect`와 같은 규칙인지 시험이 본다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 위 판정들
- 보고: `packages/FX-END/report.md`, `FX-ENG5/report.md`, `FX-CLI5/report.md`(뿌리 표시의 멤버), `FX-UI2e/report.md`, `FX-AI/report.md`, `FX-GEN-W2/report.md`, `FX-BRK/report.md`
- `docs/spec/ux.md`(1절 영역, 2.1.2, 3절 고정 어휘), `docs/spec/zed-reference.md`(agent panel과 변경 보기)
- `docs/interfaces/hbs_cli.md` 7.6·7.7, `hbs_record.md`(기록 판 3, 끝 자체를 적는 줄), `hbs_runs.md`, `hbs_view_results.md`, `hbs_view_run.md`, `hbs_view_conversation.md`, `hbs_view_review.md`, `hbs_shell.md`, `hbs_workspace.md`, `hbstudio.md`

## 범위

- 범위 파일의 경로다.
- 이 꾸러미는 FX-CLI5 뒤에 그 결과 위에서 시작한다(뿌리 표시의 멤버가 있어야 한다).
- `hbstudio`의 새 시험은 `tests/fx_ui3/` 아래에 두고, `mod fx_ui3;` 줄을 `tests/hbstudio.rs`의 `mod fx_ui2e;` 줄 바로 뒤에 둔다.

## 수용 기준

공통 규칙 4절. 더해서:

1. FX-END·FX-ENG5의 손 기준 기록(`fixtures/s7/ends/make-safe.run.jsonl`, `cut-lines.run.jsonl`, `stop-then-make-safe.run.jsonl`)을 실행 폴더에서 연다. 결과 보기와 실행 패널이 `중단(안전 상태로)`, `미평가(안전 상태로)`, 끝의 줄(뒤의 끝 포함)을 두 언어로 보인다.
2. 뿌리 표시가 있는 판 3 기록과 없는 판 2 기록이 각각 맞는 문서로 이어진다.
3. 첫 띄우기에서 대화와 검토를 함께 볼 수 있다(검토가 가운데 탭).
4. 중단점 명령이 쓸 수 없을 때 팔레트에서 이유와 함께 꺼진다.
5. 풀 수 없는 사슬의 잎 문서에 원인 있는 진단이 선다.
6. 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-UI3\report.md`

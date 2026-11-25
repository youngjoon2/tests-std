# FX-UI2e 실행·결과 화면의 남은 것

## 문제

물결 2의 엔진·기록 꾸러미가 새 사실을 기록에 실었다. 화면은 아직 그것을 낱말로 보이지 못한다. 그 밖에 화면 쪽에 남은 결함과 계약 몫이 있다. 판정은 `packages/FR/judgment.md`의 다음 행들이다.
- 「FX-UI2e(G, FX-ENG2 뒤)」
- 「FX-ENG4의 요청에 대한 판정」 3
- 「FX-RES의 요청에 대한 판정」 2·3
- 「FX-DOC1의 요청에 대한 판정」 5·6e
- 「FX-LANE의 요청에 대한 판정」 3

| 지적 | 지금의 실패 방식 |
|---|---|
| FX-UI2d 요청 1 | 판정 줄의 미평가 이유 `stopped`(FX-ENG2)를 결과 보기가 `미평가(이 버전이 모르는 값 stopped)`로 보인다(`hbs_view_results/src/words.rs`의 `verdict_reason`) |
| FX-UI2d 요청 2, FX-ENG4 요청 3 | `not_run`의 새 이유(FX-ENG4)를 실행 패널과 결과 보기가 `이 버전이 모르는 값 <철자>`로 보인다. 새 이유는 `safety_requested`, `control_lost`, `port_lost`, `idle_expired`, `pause_expired`, `safe_plan_unstored`, `suspended`, `identity_mismatch`, `run_error`이고, 낱말 표는 `hbs_cli.md` 7.6절이다 |
| FX-ENG4 요청 3 | 기록의 `let` 줄의 원천(`LetSource`: 읽기, 코드 명령 출력, 이름 복사)이 화면에 보이지 않는다 |
| FX-RES 요청 2 | 판정 낱말 표가 둘이다. 결과 보기(`words.rs`)와 실행 패널(`hbs_runs::verdict_text_in`)이 따로 갖는다. 한쪽에만 더한 이유는 다른 쪽에서 `이 버전이 모르는 값`이 된다 |
| FX-RES 요청 3 | 여러 기록 지우기에서 결과 보기가 연 기록은 표시해도 늘 빠진다. 한 기록 삭제는 연 기록도 지우고 닫는다 |
| FX-DOC1 6e | 결과 화면이 사전 점검 거부를 철자(`cannot-simulate`)로만 보인다. ux 3절의 고정 어휘(`시뮬레이션할 수 없음`, `DUT 모델 없음` 등)가 그 자리에 나오지 않는다 |
| FX-DOC1 요청 5 | `docs/interfaces/hbstudio.md`의 문서 몫이 남았다.<br>- FX-UI2 요청 2: 수락 기록 파일의 자리, `RevealReview`, 안전 상태로·남은 통전·남은 제안의 알림, 사본 이름, 테스트 묶음 제안<br>- FX-UI2b 요청 3: `LoopRounds`, 첨부 후보의 가린 필드<br>- FX-UI1b 절의 낡은 문장: 「기록 삭제와 기록 걷기는 넣지 않았다」, `LEFT_TO_OTHERS` |
| FX-LANE 요청 3 | 단계 보기의 [n줄로 가기]는 공유 선택만 옮긴다. 단계 하위 보기에서 원문 하위 보기로 바뀌지 않는다 |

## 목표

위 실패 방식이 나오지 않는다. 기록에 있는 사실이 화면에 낱말로 보인다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 위 행들
- 보고:
  - `packages/FX-UI2d/report.md`, `FX-ENG2/report.md`, `FX-ENG4/report-r1.md`, `FX-RES/report.md`
  - `FX-DOC1/report.md`, `FX-LANE/report.md`
  - `FX-UI2/report.md`(요청 2), `FX-UI2b/report.md`(요청 3)
- `docs/spec/ux.md` 3절(고정 어휘), `docs/interfaces/hbs_cli.md` 7.6절(끝의 낱말 표), `hbs_record.md`(`LetSource`, `NotRunReason`), `hbs_runs.md`, `hbs_view_results.md`, `hbs_view_run.md`, `hbs_view_steps.md`, `hbstudio.md`

## 판단 (주도 세션)

1. **낱말 표 하나.** 화면의 판정·이유 낱말은 `hbs_runs`의 표 하나에서 온다. 결과 보기와 실행 패널이 같은 함수를 쓰고, `words.rs`의 사본 표는 지운다. 명령줄(`hbs_cli`)의 표는 이 꾸러미가 고치지 않는다. 낱말은 `hbs_cli.md` 7.6절과 같게 한다.
2. **`let`의 원천.** 결과 보기와 기록 걷기의 `let` 행이 원천을 보인다. 원천은 읽기(역할.읽기), 코드 명령의 출력(명령 id와 출력 이름), 이름 복사(원래 이름)다. 출처(`origin`)가 없는 복사는 출처를 지어 보이지 않는다.
3. **여러 기록 지우기의 연 기록.** 연 기록도 표시되면 함께 지운다. 결과 보기는 그 기록을 닫는다. 확인 창이 "결과 보기가 연 기록도 지우고 닫음"을 말한다.
4. **사전 점검 거부.** 결과 화면의 거부 행은 ux 3절의 고정 어휘와 철자를 함께 보인다. 고정 어휘에 대응이 없는 철자는 `이 버전이 모르는 값 <철자>`다.
5. **줄로 가기.** 단계 뷰가 줄로 가기 사건을 낸다. 조립이 그 사건을 받아 원문 하위 보기로 바꾸고 그 줄을 보인다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-BRK(g2)가 중단점 목록을 위해 `hbs_view_run`, `hbs_view_source`, `hbstudio`의 `assembly_run.rs`·`assembly_commands.rs`를 고친다. 이 꾸러미는 `hbs_view_run`에서 낱말과 끝 사실만 고친다.
- `assembly_commands.rs`, `assembly_run.rs`는 고치지 않는다. 줄로 가기의 조립은 `assembly_tabs.rs`에 둔다.
- 계약 문서는 다루는 절 곁에 쓴다.
- 같은 때 N 차선이 `hbs_cli`, `hbs_record`, `hbs_engine`을 고친다. 이 꾸러미는 그것들을 고치지 않는다.
- `hbstudio`의 새 시험은 `tests/fx_ui2e/` 아래에 두고, `mod fx_ui2e;` 줄을 `tests/hbstudio.rs`의 `mod fx_ui2d;` 줄 바로 뒤에 둔다.

## 수용 기준

공통 규칙 4절. 더해서:

1. FX-STOP·FX-ENG4의 기준 기록을 실행 폴더에서 연다. 그것은 정지, 안전 상태로, 포트 상실 따위의 끝과 `let`의 세 원천이다. 결과 보기와 실행 패널이 모든 이유와 원천을 두 언어의 낱말로 보이는지 창 없는 gpui 시험으로 본다. 기록은 손 기록이다.
2. 두 화면의 판정 낱말이 같은 함수에서 오는지 시험이 본다. 사본 표가 없다.
3. 연 기록을 포함한 여러 기록 지우기가 그 기록을 지우고 결과 보기를 닫는다.
4. 사전 점검 거부 행이 고정 어휘와 철자를 보인다.
5. [n줄로 가기]가 원문 하위 보기로 바꾸고 그 줄을 보인다.
6. 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-UI2e\report.md`

# FX-PRJ 프로젝트 단위 검사 (물결 3)

## 문제

설계에 있으나 미룬 채 닫히지 않은 기능이다(`packages/FR/judgment.md` 3절 물결 3의 「프로젝트 단위 검사」).

- **FR-UXA-45, FR-GAP-19.** 문제 패널이 열린 문서만 본다(`hbs_view_problems/src/view.rs`). DUT 프로필을 바꾸거나 팩을 올린 뒤 프로젝트의 어느 테스트가 깨졌는지 보려면, 파일을 모두 탭으로 열거나 명령줄 `hbs check`를 써야 한다.
- **미룬 결정.** ADR 0032의 Q가 프로젝트 범위 분석을 4단계를 다시 정할 때 보자고 미뤘고, 닫히지 않았다.
- **근거.** UC-3.4 흐름 1, CHK-4, ux 2.1절 문제 행(Zed project diagnostics 본보기).

## 판단 (주도 세션, ADR 0032 Q를 닫음)

1. **요청으로 돈다.** 프로젝트 검사는 사람이 부를 때 돈다(팔레트 명령과 문제 패널의 단추). 늘 도는 배경 분석이 아니다. 유휴 폴링이 없다.
2. **같은 검사.** 프로젝트 폴더 아래의 테스트 파일(`.hbt`)마다, 지금 문맥(DUT 프로필, 벤치)으로 `hbs check`와 같은 검사를 한다.
   - 같은 순수 함수와 같은 입력 조립(`hbs_plan::assemble`)을 쓴다.
   - 열린 문서는 편집기의 글로, 열지 않은 파일은 디스크의 바이트로 본다. 어느 쪽인지 결과에 보인다.
3. **범위와 시점.** 문제 패널 머리가 범위(`프로젝트 · 파일 n개`)와 검사한 때의 입력 세대를 말한다.
   - 그 뒤 파일, 프로필, 팩이 바뀌면 결과는 「낡음」으로 보인다(고정 어휘). 지우거나 몰래 다시 돌리지 않는다.
   - 열린 문서의 실시간 발견은 지금처럼 그 문서 행에 보이고, 프로젝트 검사 결과와 섞이지 않는다.
4. **상한.**
   - 파일 수와 파일 크기의 상한은 코드 상수다.
   - 상한을 넘으면 넘은 사실과 검사하지 않은 파일의 수를 보인다. 조용히 자르지 않는다.
   - 검사는 백그라운드에서 돌고, 다시 부르거나 폴더를 바꾸면 앞 검사를 끝낸다.
5. **ADR.** 이 판단으로 ADR 0032 Q를 닫는다. 결정 기록은 문서 꾸러미가 쓴다. 이 꾸러미는 보고에 결정과 이유를 적는다.

## 목표

위 판단대로 문제 패널이 프로젝트 전체의 발견을 보인다. 발견에서 그 파일의 그 줄로 간다(열지 않은 파일은 연다).

## 필독

- `AGENTS.md`(11절: 1 ms를 넘는 일은 백그라운드, 유휴 폴링 없음, 가상화한 목록)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- 지적 원문: `FR-C\review-UXA.md`(FR-UXA-45), `FR-C\review-GAP.md`(FR-GAP-19)
- `docs/adr/0032-*.md`의 Q, 설계 16장 UC-3.4, `docs/spec/requirements.md`(CHK-4, CHK-5), `docs/spec/ux.md`(2.1 문제 행, 3절), `docs/spec/zed-reference.md` §19
- `docs/interfaces/hbs_workspace.md`(분석, 27.40.2), `hbs_view_problems.md`, `hbs_plan.md`(4.10.1 `assemble`), `hbs_cli.md`(20절 `hbs check`)

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-AI(g2)가 대화와 검토(`hbs_view_conversation`, `hbs_view_review`, `hbs_assist`, `hbs_shell`, `assembly_register.rs`의 영역 등록)를 고친다. 이 꾸러미는 그것들을 고치지 않는다.
- 새 팔레트 명령은 새 표 파일(`commands_prj.rs`)에 둔다. `assembly_commands.rs`의 명령 사슬에 한 줄을 더하되, 다른 표의 줄과 붙지 않게 한다.
- `hbstudio`의 새 시험은 `tests/fx_prj/` 아래에 두고, `mod fx_prj;` 줄을 `tests/hbstudio.rs`의 `mod lang;` 줄 바로 뒤에 둔다.

## 수용 기준

공통 규칙 4절. 더해서:

1. `fixtures/s8/multi_profile/`의 사본으로 프로젝트 검사를 돌린다. 열지 않은 파일의 발견이 `hbs check`(같은 파일, 같은 프로필)의 진단과 같은지 손 기대로 본다. 기대는 `crates/hbs_cli/tests/fx_gen`이 적은 것이다.
2. 검사 뒤 프로필 파일을 바꾸면 결과가 낡음으로 보인다.
3. 상한을 넘는 프로젝트(시험이 만든 많은 파일)에서 넘은 사실과 남은 수가 보인다.
4. 발견에서 열지 않은 파일의 그 줄로 간다.
5. 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-PRJ\report.md`

# FX-CLEAN 정리와 화면의 남은 낱말

## 문제

여러 꾸러미가 남긴 정리와 작은 화면 몫이다. 판정은 `packages/FR/judgment.md`의 「FX-CLI5의 요청에 대한 판정」 2·3, 「FX-UI3의 요청에 대한 판정」 1·2다.

| 지적 | 지금의 실패 방식 |
|---|---|
| FX-UI3 요청 1 | 끝이 끊은 판정 줄의 미평가 이유(FX-ENG5: `safety_requested` 따위)를 결과 보기와 실행 패널이 `미평가(이 버전이 모르는 값 <철자>)`로 보인다. 명령줄은 `미평가(안전 상태로)`다(`hbs_cli.md` 7.8). |
| FX-UI3 요청 2 | 프로젝트 검사의 명령 id가 `assembly_register.rs`에 상수로 한 번 더 적혀 있다(`assembly_commands.rs`의 `prj` 모듈이 비공개라서) |
| FX-CLI5 요청 2 | `hbs_plan::Listed::NotLoaded.reason`이 영어 한 글이다. 두 언어 이유는 `assemble` 길에만 있다. 손으로 `PlanInput`을 짓는 곳(`hbs_workspace/src/form.rs`, `hbs_knowledge_mcp/src/calculate.rs`)은 한 글이다 |
| FX-CLI5 요청 3 | `hbs_files/src/lib.rs`가 `ProcedureFiles`라는 이름을 다시 내보낸다. 지금은 목록 타입의 별칭일 뿐이다 |

## 목표

1. 화면이 끝이 끊은 판정 줄을 `미평가(<끝>)`로 보인다. 낱말은 `hbs_runs/src/words.rs`의 한 표(`not_run_text_in`과 같은 끝 낱말)다.
2. 명령 id가 한 자리에만 있다.
3. `Listed::NotLoaded.reason`이 두 언어 글(`LocalizedText`)이다.
   - 이것을 쓰는 곳이 모두 그 꼴로 바뀐다: `assemble.rs`의 `words`, `head.rs`의 `listed_words`, `bind.rs`·`build.rs`의 `listed_words`와 `build_run_worded`, 작업공간, `hbs_knowledge_mcp`.
   - 호환 분기를 남기지 않는다.
4. `ProcedureFiles` 별칭은 쓰는 곳이 없으면 지운다.

## 필독

- `AGENTS.md`(10절: 호환 분기, 중복 구현, 쓰지 않는 코드를 남기지 않는다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `packages/FX-CLI5/report.md`(요청 2·3), `packages/FX-UI3/report.md`(요청 1·2), `packages/FX-ENG5/report.md`
- `docs/interfaces/hbs_plan.md`(4.10, 4.10.1), `hbs_files.md`(39절), `hbs_runs.md`, `hbs_cli.md` 7.8, `hbstudio.md`, `hbs_knowledge_mcp.md`, `hbs_workspace.md`

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-WIZ(g1)가 벤치 화면을, FX-PORT(n2)가 엔진과 기록을 고친다. 이 꾸러미는 그것들을 고치지 않는다.
- `hbstudio`의 새 시험이 필요하면 `tests/fx_ui3/` 아래 새 하위 모듈로 둔다. `tests/hbstudio.rs`는 고치지 않는다.

## 수용 기준

공통 규칙 4절. 더해서:

1. FX-ENG5의 손 기준 `fixtures/s7/ends/cut-lines.run.jsonl`, `stop-then-make-safe.run.jsonl`을 실행 폴더에서 연다. 결과 보기와 실행 패널이 `미평가(<끝>)`를 두 언어로 보인다.
2. 목록 프로필을 읽지 못한 이유가 작업공간과 `hbs_knowledge_mcp`에서도 두 언어로 나온다.
3. 워크스페이스 전체 `.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`가 통과한다. 출력의 마지막 줄을 보고에 붙인다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-CLEAN\report.md`

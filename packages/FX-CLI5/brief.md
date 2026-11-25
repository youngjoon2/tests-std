# FX-CLI5 명령줄과 기록 머리의 남은 것

## 문제

판정 `packages/FR/judgment.md`의 다음 행에서 이 꾸러미에 모은 것이다.
- 「FX-GEN2의 요청에 대한 판정」 1·2
- 「FX-SIMCMD의 요청에 대한 판정」 2

| 지적 | 지금의 실패 방식 |
|---|---|
| FX-MRG2 요청 1 (뿌리 표시, 쓰는 쪽) | 기록 머리의 입력 경로만 보고는 그것이 프로젝트 뿌리에서 쓴 상대 경로인지, 받은 글 그대로인지 알 수 없다. 그래서 결과 화면이 기록과 문서를 대어 보지 못하는 경우가 남는다. 머리의 경로는 FX-STOP이 정했다. 뿌리 안이면 상대 경로이고, 밖이면 받은 글이다 |
| FX-CLI3 요청 4, FX-GEN2 요청 2 | `CliError::ExpectedChain.detail`이 콘솔 언어 하나로 지은 글이라, 두 언어 거부 글 안에 한 언어 세부가 섞인다. 관련 자리는 `run.rs`의 `verify_expected`, `bench/selection.rs`의 `pin`, `engine_control.rs`의 `error_message_in`, `text.rs`의 `bench_error_in`이다 |
| FX-GEN-W2 요청 2·3 (정리) | 지난 꼴이 남아 있다. `RunInputFiles`의 `Option` 꼴(`hbs_files`의 형식 매개변수와 `impl ProcedureFiles for Option<&InputFile>`)과 `Listed::NotLoaded`의 한 글 꼴(`hbs_knowledge_mcp/src/calculate.rs`가 짓는다)이다. `hbs_plan/src/bind.rs`의 `Binder::new`와 `build.rs`의 그 갈래도 `with_layers`와 겹친다 |
| FX-END 요청 1 (FX-DOC1 6e의 명령줄 몫) | 명령줄이 사전 점검 거부를 철자(`cannot-simulate`)로만 보인다(`load_text.rs`의 `refusal_spelling_in`). ux 3절의 고정 어휘(`시뮬레이션할 수 없음`, `DUT 모델 없음`, `허용 안 됨`)가 그 자리에 나오지 않는다. 화면은 FX-UI2e가 이미 고쳤다(`hbs_runs::preflight_refusal_text_in`) |
| FX-SIMCMD 요청 2 | 코드 명령 호스트가 둘이다: 벤치의 `bench/drive/commands.rs`의 `Host`와 시뮬레이션의 `sim_commands.rs`의 `Host`. 프로그램 찾기, 연결 다시 쓰기, 콜백 답, 증거 상한을 두 번 구현한다. 벤치는 출력 시계를 늘 `Engine`으로 찍는 `finished`를 쓴다 |

## 목표

1. 기록 판 3 머리의 입력마다 선택 멤버 하나가 경로의 종류를 말한다. 종류는 뿌리에서 쓴 상대 경로, 받은 글 그대로 둘이다. 판 3은 아직 내보낸 적이 없는 판이라 판을 올리지 않는다. 멤버가 없으면 지금처럼 받은 글 그대로의 뜻이다.
2. 사슬 거부의 세부가 두 언어다.
3. 코드 명령 호스트가 하나다. 벤치와 시뮬레이션이 같은 호스트를 쓰고, 출력 시계는 실행 시계(`finished_on`)다. `finished`는 지운다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 위 판정들
- 보고:
  - `packages/FX-MRG2/report.md`(요청 1)
  - `packages/FX-STOP/report.md`(입력 경로)
  - `packages/FX-GEN2/report-r1.md`(기록 판 3, 요청 1·2)
  - `packages/FX-SIMCMD/report.md`(호스트, `finished_on`)
  - `packages/FX-BENCH/report.md`(벤치 호스트의 대기)
- `docs/interfaces/hbs_record.md`(기록 판 3), `hbs_wire.md`(머리), `hbs_cli.md`(22절, 계약 39 코드 명령, 「시뮬레이션 실행의 `host_only` 코드 명령」)

## 판단 (주도 세션)

1. **뿌리 표시.**
   - 멤버의 이름과 철자는 네가 정하고 `tools/policy/wire-fields.txt`·`wire-keys.txt`에 더한다.
   - 쓰는 쪽(명령줄, 엔진 모드)이 모든 입력에 싣는다.
   - 접기는 판 3에서 그 멤버를 읽고, 판 1·2에서는 받지 않는다(`Misplaced`).
   - 읽는 쪽 화면은 뒤의 FX-UI3가 한다. `hbs_runs`가 컴파일되게만 넓힌다.
2. **사슬 거부.** `ExpectedChain.detail`을 두 언어 글로 바꾼다.
3. **호스트 하나.**
   - 호스트의 자리는 네가 정한다.
   - 벤치의 동작은 바뀌지 않는다. 같은 대화록과 같은 기록이 나와야 한다. 다만 출력 시계 이름은 바뀔 수 있다. 실행 시계가 벤치에서는 `engine`이라 같다.
   - 시뮬레이션의 동작도 바뀌지 않는다.
4. **공개 표면을 바꿀 때.** `InputRef` 같은 공개 구조체에 필드를 더하면 다른 크레이트의 리터럴이 깨질 수 있다. 그 크레이트들을 범위 파일의 `crate` 줄로 골라 핵심 gate가 보게 했다. 깨지는 자리는 이 꾸러미가 함께 고친다.
5. **정리(FX-GEN-W2 요청 2·3).** `RunInputFiles`의 `procedure`를 절차 파일 목록 하나의 꼴로 두고, `hbs_cli/tests/run_digests`의 `procedure: None`을 빈 목록으로 바꾼다. `Listed::NotLoaded.reason`을 두 언어 글로 바꾸고 `hbs_knowledge_mcp`를 함께 고친다. `Binder::new`를 지우고 `with_layers` 하나로 둔다. 호환 분기를 남기지 않는다.
6. **사전 점검 거부의 고정 어휘(FX-END 요청 1).** 명령줄의 거부 줄이 ux 3절 낱말과 철자를 함께 보인다. 대응 표는 화면의 `hbs_runs::preflight_refusal_text_in`과 같은 사실이다(`hbs_cli`는 `hbs_runs`에 의존할 수 없으니 표는 명령줄 쪽에 두고, 두 표가 같다는 것을 시험이 본다). `run.rs`의 `refusal_line`, `load_text.rs`, `tests/headers/refusals.rs`, `tests/fx_simcmd`의 단정, `hbs_cli.md` 20.9를 함께 고친다.

## 범위

- 범위 파일의 경로다.
- 이 꾸러미는 FX-END 뒤에 그 결과 위에서 시작한다. `hbs_runs`와 `hbstudio`까지 짓고 시험하므로 G 차선(gpui) worktree에서 한다.
- 화면(`hbs_runs`의 읽기 표시, `hbs_view_*`)은 고치지 않는다. 컴파일만 지킨다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 뿌리 안과 밖의 입력이 섞인 실행의 기록 머리가 두 종류를 싣는다. 판 1·2 기록을 지금처럼 접는 시험이 남는다. 새 판 3 손 기준 기록은 새 파일로 둔다.
2. 사슬 거부의 글이 `--lang en`과 `ko`에서 각각 한 언어다.
3. 벤치 코드 명령 시험(기존)과 시뮬레이션 코드 명령 시험(`fx_simcmd`)이 하나의 호스트로 통과한다. 두 번째 호스트 구현이 남지 않는다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-CLI5\report.md`

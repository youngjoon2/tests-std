# FX-MRG 보고
- rev: 16 | package: FX-MRG | status: done
- branch: pkg/FX-MRG | commit: f8de1ccc4e2a4f3f904881f01d167895644991a0 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

1. **`fixtures/s7/export/torn-tail.csv`를 판 2로 손으로 다시 썼다.** 바이트는 `printf '%s\r\n'`로 명시해 CRLF로 썼다. 값은 기록 `fixtures/s1/runs/no_verdict.run.jsonl`의 머리와 `hbs_record.md`의 "내보내기 판 2" 절에서 손으로 옮겼다. 시험 대상 코드의 출력은 쓰지 않았다.
   - 머리 줄은 판 2의 19열이다(`… verification,dut,dut_digest,dut_model,evidence_line,expected,observed,origin`).
   - 두 행 모두 `export_version`이 `2`이고, 머리의 `dut`(`board_a`, `sha256:3173ba07…`)와 `sim_model`(`sha256:1446f334…`)을 싣는다.
   - test 행은 `no_verdict`다. 근거는 실패, 판정 불가, 오류에만 있어서 근거 네 열은 비어 있다.
   - run 행은 판 1과 같은 `error,incomplete`이고, 파일·줄·제목·판정 줄 수는 비어 있다. 찢긴 기록을 미완으로 접는 동작은 그대로다. 마지막 온전한 줄이 `end_state … confirmed`라서 다른 이유는 붙지 않는다.
   - 시험 `export::a_record_with_a_torn_last_line_exports_its_whole_lines_as_incomplete`는 문서 주석만 고쳤다(판 2라는 것과 그 열들).

2. **`fx_cli::a_simulator_that_refuses_to_serve_leaves_its_words_in_the_fault`의 입력을 바꿨다.**
   - 옛 입력은 모델의 `role = "main"`을 `role = "nope"`로 바꾼 것이었다. 이제는 FX-PLAN의 사전 점검이 이것을 `model-role-unknown`으로 거르고, 시뮬레이터가 뜨지 않는다.
   - 새 입력은 역할을 그대로 두고 규칙의 draw만 바꾼다: `draw = { role = "main", current = "250 mA" }` → `draw = { role = "main", nope = "250 mA" }`.
   - 사전 점검이 이 입력을 거르지 못하는 까닭은 셋이다.
     - `hbs_bench::decode_sim_model`은 입력 이름을 타입에 대어 보지 않는다(그 문서 주석: "the twin world checks them").
     - `hbs_plan::model_refusals`는 역할만 프로필에 대어 본다.
     - `model_events`는 조건의 사건 읽기만 본다.
   - 그래서 `hbs-sim`이 뜬다. `hbs_sim::setup::draw`가 `UnknownName { role: main, name: nope }`로 세계를 거부한다. 시뮬레이터는 stderr 한 줄(`hbs-sim: Unavailable (not serving) · 쓸 수 없음(서빙하지 않음): the world cannot be built: role main has no nope where it is used`)을 쓰고 2로 끝난다.
   - 시험은 바꿀 줄이 모델에 있는지 먼저 확인한다(`assert!(text.contains(drawn))`). 바꾸기가 조용히 아무것도 안 하는 일을 막는다.
   - 단언은 그대로다: 결함 하나, `handshake_failed`, `detail.text`가 `hbs-sim: `로 시작하고 `nope`를 담는다. 이 입력을 고른 까닭은 문서 주석에 적었다.

## 수용 기준별 근거

1. **두 시험이 통과한다.** 핵심 gate 로그 `D:\hbstudio-wt\n1\target\fx-mrg-gate1.log`에 다음 줄이 있다.
   - `test export::a_record_with_a_torn_last_line_exports_its_whole_lines_as_incomplete ... ok`
   - `test fx_cli::a_simulator_that_refuses_to_serve_leaves_its_words_in_the_fault ... ok`
   - `hbs_cli` 통합 시험 `344 passed; 0 failed`

   각 시험이 잡는 변이는 아래와 같다.
   - **export 시험.** 내보내기가 찢긴 기록을 옛 엄격한 접기(`fold_run_with`의 `MissingLf`)로 읽는 변이를 잡는다. 그러면 종료 2이고 stdout이 비어 손 기준과 다르다. 기준이 판 2라서 run 행이 머리의 `dut`·`dut_digest`·`dut_model`을 잃는 변이도 바이트 대조에 걸린다(판 1 기준이었다면 잡지 못했다).
   - **fx_cli 시험.** `crates/hbs_cli/src/session.rs`의 `end_early`가 stderr를 결함에 싣지 않는 변이를 잡는다(794~796행의 `detail.text = …stderr…`가 빠지는 경우). 그러면 `detail.text`가 없어 `words`가 빈 글이 되고 `contains("nope")`가 실패한다. 링크를 끝내기 전에 결함을 쓰는 변이도 같다. stderr를 다 받기 전이라 글이 비거나 모자란다. 이 변이는 범위 밖 파일이라 직접 되돌려 돌리지 않았고, 코드를 읽고 판단했다.
2. **기준 바이트는 손으로 썼다.** 변경 요약 1과 같다. 시험 대상 `hbs.exe`의 출력을 기준으로 쓰지 않았다.
3. **핵심 gate PASS.** 아래 gate 출력.

## 설계 결정과 이유

- **찢긴 기록의 test 행을 `no-verdict.csv`의 판 2 행과 같게 두었다.** 찢긴 줄은 `tail`(n=12)이다. 그 앞 열두 줄에 테스트의 `enter`와 `leave`가 다 있어서 테스트 행은 온전한 기록의 것과 같다. 다른 것은 run 행 하나다.
- **이 시험을 `model-role-unknown` 시험으로 바꾸지 않았다.** 지시의 첫째 길, 곧 사전 점검이 거르지 못하는 입력이 있기 때문이다. 사전 점검은 역할만 보고 역할의 쌍둥이 이름(입력, 상태 변수, 읽기, 표)은 보지 않는다. 그래서 그런 이름이 틀린 모델은 모두 시뮬레이터까지 간다. 그 가운데 지금 fixture의 draw 하나만 바꾸면 되는 입력 이름을 골랐다.
- 상태 낱말, 화면 글, 새 설정은 없다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_cli]; readers of changed files [hbs_cli (fixtures/s7/export/torn-tail.csv)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 1 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1273 file(s) from 24 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 497 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

새 worktree였지만 gate가 `testBins.map.hbs_cli`(지금은 `hbs_driver_t32`, `hbs_adapter` 포함)를 먼저 지었다. 미리 지은 것 없이 한 번에 통과했다.

## 계약과 다른 점, 남은 것

- 계약 문서는 범위 밖이라 바꾸지 않았다.
  - `docs/interfaces/hbs_record.md` 1181행은 "손 기준 … xml과 csv 여덟 파일을 판 2로 손으로 고쳤다"고 한다. 이제 `torn-tail.csv`도 판 2라서 아홉이다.
  - `hbs_cli.md` 1922행은 `torn-tail.csv`의 판을 적지 않아 그대로 맞다.
- **`model-role-unknown`의 CLI 프로세스 시험은 없다.** 이 거절이 시뮬레이터를 띄우지 않는다는 것을 CLI 수준에서 보는 시험이다. 사전 점검 몫은 FX-PLAN의 `hbs_plan` 시험 `preflight::a_model_role_the_profile_does_not_have_is_refused_with_the_role`이 본다. 지시는 첫째 길이 없을 때만 그 시험을 요구해서 더하지 않았다.
- **모델의 쌍둥이 이름이 틀린 것은 실행 단계에서만 드러난다.** 사전 점검이 그 이름을 보지 않기 때문에 정적 검사나 사전 점검의 거절이 아니라, 실행의 `handshake_failed`와 시뮬레이터의 글로만 보인다. FX-PLAN 요청 2·3(`hbs check`의 모델 검사, 위치)과 같은 줄기다. 이 꾸러미는 그 동작을 바꾸지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 다음 계약 문서 꾸러미에서 `docs/interfaces/hbs_record.md` 1181행의 "여덟 파일"을 "아홉 파일(찢긴 기록의 `torn-tail.csv` 포함)"로 고친다.
2. (선택) 사전 점검이나 `hbs check`가 모델의 쌍둥이 이름(draw의 입력, `initial`의 상태 변수, 조건의 읽기·필드, `put`의 표)까지 타입의 쌍둥이에 대어 볼지 판단을 바란다. 그렇게 하면 이 시험의 입력도 사전 점검에 걸린다. 그때 이 시험을 다시 바꿔야 한다(시뮬레이터가 스스로 거부하는 다른 입력, 또는 지시의 둘째 길).

REPORT FX-MRG f8de1ccc4e2a4f3f904881f01d167895644991a0 gate=PASS

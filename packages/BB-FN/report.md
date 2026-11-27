# BB-FN 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 17 | package: BB-FN | status: done
- branch: pkg/BB-FN | commit: 456518e38f99f1498293db70b6438a7af8a6b8a3 | gate: PASS

## 변경 요약

- **BB-X-3 고침.** 시험 `save::tests::a_process_ended_at_any_moment_of_a_replacement_keeps_the_last_saved_bytes`(`crates/hbs_files/src/save.rs`).
- **BB-X-1 고침.** 시험 `bb_fn::a_control_line_the_engine_cannot_take_ends_it_with_2_and_a_shutdown_with_0`(`crates/hbs_cli/tests/bb_fn/mod.rs`). `fx_stop::a_wrong_control_line_is_recorded_as_a_protocol_fault`의 기대 종료 코드를 0에서 2로 바꿨다.
- **BB-X-2 고침(명령줄 몫).** 시험 `bb_fn::a_record_without_its_tail_is_exported_with_a_note_that_it_is_incomplete`.
- **BB-X-10 고침(설명서).** 「탐색과 파일 찾기」의 문장을 계약(`hbs_cli.md` 3.3, 19.1)과 실제 출력에 맞췄다. 동작은 바꾸지 않았다.
- **BB-X-8 고침(설명서).** 「hbs run」의 「표준 오류의 줄」에 `unresolved` 진단 줄의 예외를 적었다(`hbs_cli.md` 7.3). 동작은 바꾸지 않았다.

### 코드

1. `hbs_files::save`
   - `swap`의 차례를 바꿨다.
     - 앞: 옆 이름으로 옮김, 지움 표지, 게시.
     - 지금: 옆 이름으로 옮김, 게시, 지움 표지, 핸들 닫기.
     - 그래서 끝난 프로세스는 셋 가운데 하나를 남긴다: 대상에 옛 바이트, 대상에 새 바이트, 옆 이름에 옛 바이트.
   - 읽기 전용 대상은 표지가 게시 뒤에 거부된다. 그때 새 파일에 지움 표지를 달고 닫아 이름에서 거두고, 붙잡은 파일을 되돌린다. 결과(`Step(Replace)`, `leftover: None`, 옛 바이트, 임시 파일 없음)는 앞과 같다.
   - 게시가 `AlreadyExists`(그 틈에 다른 작성자가 만듦)일 때 옛 바이트는 앞처럼 지운다. 이제 그 자리에서 표지를 단다. 표지가 거부되면 `Step(Replace)`이고 `leftover`가 옆 이름이다.
   - 비공개 시험 고리 `save_between`의 인자를 `FnMut()`에서 `FnMut(Moment)`로 바꿨다. `Moment`는 Written, SetAside, Published, Marked, Withdrawn이다. 제품 경로 `save_file`은 아무것도 하지 않는 고리를 준다. 기존 D-18 시험 넷은 `Moment::Written`에서 앞과 똑같이 움직인다.
   - 공개 표면은 바뀌지 않았다.
2. `hbs_cli::engine_control::serve`
   - 제어 상실 `ProtocolFault`도 `EngineCode::Errored`(2)로 끝낸다. 앞에는 `OutputFailed`만이었다. 판단은 함수 `errs` 하나다.
   - EOF와 심장박동 만료는 그대로 0이다(리드에게 요청 1).
   - stderr의 원인 글은 바꾸지 않았다.
3. `hbs_cli::export`
   - `export_record`가 `io::Result<Option<Incomplete>>`를 돌려준다(앞에는 `Option<TornLine>`).
   - `pub enum Incomplete { Torn(TornLine), NoTail { last: u64 } }`이다. 꼬리 없음은 `!result.complete && torn.is_none()`이고, `last`는 접은 온전한 줄의 수(마지막 줄 번호)다.
   - 새 `no_tail_note(folder, last)`가 `torn_note`와 같은 꼴로 두 언어 글을 짓는다.
   - `main.rs`가 세 형식 모두 그 줄을 stderr에 쓴다. 종료 코드와 stdout 바이트는 그대로다.
   - `lib.rs`에서 다시 내보낸다.

### 계약과 설명서

- `docs/interfaces/hbs_files.md`
  - 36절 보장에 한 문장을 더했다.
  - 「FR 수정 FX-CLI」의 교체 순서 글을 고쳤다.
  - 그 아래에 「프로세스가 끝나도」 하위 절(끝난 자리마다 남는 것의 표, 시험)을 더했다.
- `docs/interfaces/hbs_cli.md`
  - 22.4절 engine 행.
  - 22.5절 「엔진 모드의 종료 코드」 표: shutdown 0, protocol_mismatch 2, 통로 오류 2, output_failed 2. EOF와 심장박동은 계약에 없다고 적었다.
  - 「FR 수정 FX-CLI」의 `hbs export` 문단 아래에 「꼬리 줄이 없는 기록」, 「표면」, 「시험」을 더했다.
  - FX-MEAS 절의 문장 하나와 FX-MEAS2의 `pub use` 주석을 고쳤다.
- `docs/interfaces/hbs_record.md`: 「줄 단위 내보내기 판 1」에 「미완 기록」 항목을 더했다. 바이트와 판은 그대로이고, 미완은 진입점의 stderr가 말한다.
- `docs/manual/README.md`
  - 「탐색과 파일 찾기」(BB-X-10).
  - 「hbs run」의 진단 줄(BB-X-8).
  - 「종료 코드」의 export 행.
  - 「hbs export」의 꼬리 줄 없는 기록 문단과 줄 단위 CSV 항목.
  - 「hbs engine」의 종료 코드 항목.
  - 결과 화면의 내보내기 절은 고치지 않았다(BB-FG의 몫).

## 수용 기준별 근거

1. **지적마다 재현하는 자동 시험이 있고, 고친 뒤 통과한다.** 모두 고치기 전 코드에서 먼저 돌려 실패를 보았다.
   - BB-X-3
     - 고치기 전 차례에 고리만 넣고 돌렸다. `Published, read-only false`에서 옆 이름의 옛 바이트가 없어 실패했다.
     - 고친 뒤, 변이 「게시 전에 지움 표지」(앞의 차례)를 넣어 돌렸다. 아래처럼 잡혔다:
       `SetAside, read-only false: left [("temporary", "new bytes")], expected [("set aside", "old bytes"), ("temporary", "new bytes")]`
       `Published, read-only false: left [("target", "new bytes")], expected [...]`
       첫 줄이 지적의 실패 방식 그대로다. 대상 이름은 비고, 옛 바이트는 없고, 새 바이트는 임시 이름에만 있다.
     - 변이는 되돌렸다.
   - BB-X-1: 고치기 전 `hbs.exe`가 `no JSON before initialize, None`에서 종료 0이라 실패했다(`left: Some(0) right: Some(2)`).
   - BB-X-2: 고치기 전 `no-tail csv None`에서 stderr가 `""`라 실패했다. stdout 단언은 그때도 통과했다. 바이트가 앞과 같다는 근거다.
   - 시험마다 잡는 변이:
     - BB-X-3 시험
       - 지움 표지를 게시 전에 다는 것(돌려 봄).
       - 표지 뒤 게시 전에 끝난 프로세스의 옛 바이트 잃음.
       - 끝난 뒤 남는 모르는 파일(`left_in`이 패닉).
       - 읽기 전용 대상에서 새 파일을 거두지 않거나 되돌리지 않음. Withdrawn 자리에 닿지 못하면 부모의 `end_root_after`가 실패한다. 기존 `saves::exclusive_lock_delete_lock_and_read_only_fail_at_their_steps_without_temp_files`도 `leftover: None`으로 잡는다.
     - BB-X-1 시험
       - 통로 오류 뒤 0(돌려 봄).
       - 정상 shutdown 뒤 2.
       - 오류 뒤에도 shutdown에 답함(`answers`의 기대).
       - 원인 줄이 없거나 다른 언어.
       - 반대 방향의 변이 「EOF도 2」는 기존 `control::eof_*`, `control::a_missing_heartbeat_*`(종료 0 단언)가 잡는다.
     - BB-X-2 시험
       - 알림 없음(돌려 봄).
       - 한 형식에만 알림.
       - 다른 언어, 다른 줄 번호, 다른 종료 코드.
       - 알림과 함께 바뀐 바이트.
       - 찢긴 기록에 알림 둘은 기존 `export::a_record_with_a_torn_last_line_exports_its_whole_lines_as_incomplete`(stderr 전체 일치)가 잡는다.
2. **BB-X-3: 교체의 걸음 사이마다 셋 가운데 하나가 남는다.**
   - 같은 시험 실행 파일을 `start_bounded`로 자식으로 띄운다(`--exact` 이 시험, `--skip "hbs-files save child <자리>"`).
   - 자식은 그 자리에서 표지 줄을 쓰고 입력을 기다린다. 부모가 `end_root_after`로 끝낸다(TerminateProcess, 종료 99). 여덟 경우가 남긴 파일을 모두 바이트와 함께 본다.
     - 쓰기 가능한 대상의 넷
       - Written: 대상=옛, 임시=새.
       - SetAside: 옆=옛, 임시=새.
       - Published: 옆=옛, 대상=새.
       - Marked: 대상=새.
     - 읽기 전용 대상의 넷: Written, SetAside, Published는 같고, Withdrawn: 옆=옛.
   - D-18의 기존 시험(`save::tests`의 넷, `saves::*`)은 통과한다(gate의 tests 단계).
3. **BB-X-1: 실제 `hbs.exe engine`, 잘못된 JSON과 요청하지 않은 응답 둘 다 2, 정상 shutdown 0.**
   - `--lang` 없음·`en`·`ko`에서 셋 모두 2와 원인 한 줄을 본다: 악수 앞 JSON 아님, 악수 뒤 JSON 아님, 엔진 자신의 shutdown 답을 되돌려 준 묻지 않은 응답.
   - 손 대화록 `c_handshake`의 initialize와 shutdown은 0, 답 둘, stderr 빈 것을 본다.
4. **BB-X-2: 실제 `hbs.exe export`로 꼬리 없는 기록을 세 형식으로.**
   - 꼬리 줄만 뺀 `no_verdict`를 쓴다. 각 형식의 stdout을 손 기준과 견준다.
     - csv는 `fixtures/s7/export/torn-tail.csv`.
     - junit은 손으로 쓴 `crates/hbs_cli/tests/bb_fn/no-tail.xml`.
     - csv-lines는 `LINES_NONE`.
   - 꼬리 줄만 뺀 `rails`의 csv-lines는 `LINES_RAILS`와 견준다. 완성 기록과 같은 행이다.
   - 각각 `--lang` 없음·`en`·`ko`에서 종료 0과 stderr 알림 한 줄 그대로를 본다.
   - 자른 줄이 꼬리인 것은 `fold_run`(온전한 것은 complete, 자른 것은 아님)으로 확인한다.
5. **설명서의 고친 글이 계약과 실제 출력과 같다.** 아래 표본. `target\` 아래에 지은 설치(지금 커밋의 `hbs.exe`, `hbs-sim.exe`, 저장소 `packs`)와 `fixtures/s1/project`의 사본에서 돌렸다.
   - BB-X-10 (`tests/CaseOnly.HBT`는 `pass.hbt`의 사본)
     - `hbs --lang en check tests/CaseOnly.HBT --dut duts/board_a.dut.toml`은 경고 두 줄(`tests/CaseOnly.HBT:9:7 warning[needs-hold] …`, `…:10:7 warning[window-from-send] …`)에 `exit=0`이다.
     - `hbs plan tests/CaseOnly.HBT …`는 같은 경고와 `hbs-plan 1`, `file 0 sha256:c47131d3…`에 `exit=0`이다.
     - `hbs run tests/CaseOnly.HBT --dut duts/board_a.dut.toml --simulated --out <폴더>`는 `[Simulation run] DUT profile: board_a`, `[Simulation run] Passed: Power on draws nominal current`, `Record: D:\example\runs\…`에 `exit=0`이다.
     - `hbs --lang en fmt tests/CaseOnly.HBT`는 `hbs: expected an .hbt file: tests/CaseOnly.HBT`, `Usage: hbs fmt <file.hbt>... [--check]`에 `exit=2`다.
     - `--lang ko`는 `hbs: .hbt 파일이 아니다: tests/CaseOnly.HBT`, `사용법: hbs fmt <file.hbt>... [--check]`에 `exit=2`다.
     - `hbs check tests/tc.csv …`는 `tests/tc.csv:1:1 error[unknown-keyword] Expected a keyword or role.action at the start of the line.`(두 줄)에 `exit=1`이다. 확장자와 상관없이 `.hbt` 글로 읽는다.
     - 엔진 쪽 문장의 근거:
       - 앱은 `Analysis::run_inputs`가 낸 실행 입력을 엔진에 보낸다(`hbstudio.md` 834, `hbs_workspace.md` 27.46).
       - 그 입력은 세 층이 현재일 때만 나오고, 층은 `FileKind::Test`(정확한 소문자 `.hbt`, `hbs_files.md` 24절)에만 돈다(`hbs_workspace.md` 27.32의 1·3, FX-UI1b의 대문자 확장자).
       - 엔진 자신은 `run.start`의 경로를 명령줄 적재기로 읽는다.
   - BB-X-8 (`tests/broken.hbt`, 선언되지 않은 `main.spin`)
     - `en`: `tests/broken.hbt:5:8 unresolved Unresolved. The registry or type does not declare this name. Execution is unavailable.`
     - `ko`: `tests/broken.hbt:5:8 unresolved 풀리지 않음: 레지스트리나 타입에 이 이름이 없다. 줄은 그대로 두고 실행은 거부한다`
     - 같은 파일의 다른 줄은 `warning[energize-unset]`처럼 종류가 붙는다. `exit=1`.
   - 「hbs engine」 표본(고친 `hbs.exe`)
     - initialize 뒤 `this line is not JSON`: `hbs: Engine control: Unavailable (Transport message: decode JSON-RPC · expected ident at line 1 column 2)`, `exit=2`.
     - `--lang ko`의 묻지 않은 응답: `hbs: 엔진 제어: 쓸 수 없음(통신 원문: match response · response has no outstanding request)`, `exit=2`.
     - initialize, shutdown: 답 둘, `exit=0`.
     - `protocol: 99`: `protocol_mismatch` 답, stderr 없음, `exit=2`.
     - initialize 뒤 EOF: `exit=0`(바꾸지 않음).
   - 「hbs export」 표본(실제 실행 기록에서 꼬리 줄만 뺀 사본 `cut`)
     - junit, csv, csv-lines 모두 `exit=0`과 `hbs export · cut · cut\run.jsonl:31: incomplete record: the record ends with this line, without its tail line; all its lines are exported`.
     - `--lang ko`는 `hbs export · cut · cut\run.jsonl:31: 기록 미완: 기록이 꼬리 줄 없이 이 줄에서 끝났다. 모든 줄을 내보냈다`.
     - 완성 기록의 csv-lines와 바이트가 같다(`cmp`). 완성 기록의 stderr는 0바이트다.
6. **핵심 gate PASS.** 아래.

## 설계 결정과 이유

- **BB-X-3: 차례만 바꿨다.**
  - 대상을 붙잡은 핸들(D-18)은 지움을 공유하지 않는다. 그래서 그 핸들을 쥔 채로 덮어쓰는 이름 바꾸기를 할 수 없다. 핸들을 먼저 놓으면 D-18의 틈이 다시 열린다.
  - 그래서 「옮김 → 게시 → 표지」로 두었다. 옛 바이트에 지움 표지가 달리는 순간에는 새 바이트가 이미 대상 이름에 있다.
  - hard link(둘째 이름)는 쓰지 않았다. FAT/exFAT에서 저장 자체가 실패한다.
- **읽기 전용 대상: 게시 뒤에 거둔다.**
  - 표지 거부는 게시 뒤에야 알 수 있다. 미리 표지를 달았다 지워 보는 방법은 그 사이에 끝나면 옛 바이트를 잃는다.
  - 읽기 전용 속성을 먼저 읽는 방법은 표지가 거부되는 다른 까닭을 못 다룬다.
  - 거두는 동안 대상 이름에 새 파일이 잠깐 있다. 다른 누구도 그 파일을 열 수 없다(공유 0). 이름만 보인다.
- **시험은 진짜 프로세스 종료다.** 핸들을 떨어뜨리는 흉내 대신 자식을 밖에서 TerminateProcess로 끝낸다. 시스템이 핸들을 닫고 지움 표지를 적용하는 실제 동작을 본다. 자식 모드 판별은 `hbs_machine_store`의 기존 시험(`--skip` 표지 인자)과 같은 꼴이다.
- **BB-X-1: 상실의 종류로 코드를 정한다.** 출력 실패와 통로 오류는 2다. EOF와 심장박동은 계약이 정하지 않아 고르지 않았다(지금 0, 리드에게 요청 1). 통로 오류 뒤 실행이 있으면 지금처럼 중단 길로 기록을 끝낸 뒤 2로 끝난다(`fx_stop` 시험).
- **BB-X-2: 알림의 꼴.**
  - `torn_note`와 같은 `hbs export · <폴더> · <기록>:<줄>: <미완 낱말>: …`이다. `<줄>`은 기록의 마지막 줄이다(찢긴 알림이 찢긴 줄을 이름 짓듯).
  - 상태 낱말은 ux 3절의 `기록 미완`/`Incomplete record`다.
  - 나머지 글(라벨)
    - EN: `the record ends with this line, without its tail line; all its lines are exported`
    - KO: `기록이 꼬리 줄 없이 이 줄에서 끝났다. 모든 줄을 내보냈다`
  - 찢긴 기록에는 찢긴 알림 하나만 쓴다.
- **BB-X-2: 반환형을 바꿨다.**
  - `export_record`의 반환형을 바꾸지 않고 미완을 알릴 길이 없었다. 같은 일을 하는 둘째 함수는 남기지 않았다(AGENTS 10).
  - 이 크레이트 밖의 호출자가 없음을 확인했다(`hbs_runs`는 자기 `RunResults::export_record`를 쓴다).

## gate 출력

```
[gate] Selection: owners of changed files [hbs_cli, hbs_files]; crate entries [hbs_workspace]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1742 file(s) from 29 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 582 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약을 함께 고쳤다(위 「계약과 설명서」). 고친 행위 둘:
  - 엔진의 통로 오류 종료 코드가 0에서 2가 되었다.
  - 저장 교체의 차례가 바뀌었다.
- 새로 생긴 갈래(드문 이중 실패): 비교 뒤 게시 전에 다른 작성자가 대상을 만들고, 옛 파일의 지움 표지도 거부된 경우다. 앞에는 그 전에 거부되어 되돌렸다. 지금은 `Step(Replace)`(게시의 `AlreadyExists`)이고 `leftover`가 옆 이름이다. `ChangedOnDisk`에는 남은 경로를 실을 칸이 없다. 계약에 적었다.
- 끝난 프로세스가 남긴 `.hbs-save-<pid>-<n>.old`(옛 바이트)와 `.tmp`(새 바이트)는 아무도 알리거나 지우지 않는다. 계약에 적었다. 리드에게 요청 2.
- 새 fixture(`fixtures/README.md`는 고치지 않았다): `crates/hbs_cli/tests/bb_fn/no-tail.xml`.
  - 손으로 쓴 JUnit 판 2다. 꼬리 줄만 뺀 `fixtures/s1/runs/no_verdict.run.jsonl`의 내보내기로, 테스트 행 하나(skipped `no_verdict`)와 `[run]` error `incomplete`가 든다.
  - 읽는 시험은 `bb_fn::a_record_without_its_tail_is_exported_with_a_note_that_it_is_incomplete`다.
  - 루트 `fixtures/`가 범위 밖이라 크레이트 시험 폴더에 두었다.
- 시험용 표본 폴더 `target\bb-fn\`(무시되는 생성물)이 남아 있다.
- `%LOCALAPPDATA%\hbstudio` 아래에는 아무것도 쓰지 않았다.
- 소유자 확인 필요: 없음(화면 변경 없음).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **제어 EOF와 심장박동 만료로 끝난 엔진의 종료 코드.**
   - 계약이 정하지 않았다. `hbs_cli.md` 22.4절은 「0 정상 제어 종료」만 말한다.
   - `hbs_wire.md` 25.3절은 「정상 shutdown 답 뒤 종료와 제어 유실은 구분한다」고 적고, 설계 7장 표는 제어 쪽 EOF를 GUI 충돌·닫힘으로 둔다.
   - 지금 구현과 시험(`control::lost_control`의 셋)은 0이다. 고르지 않고 그대로 두었다. 22.5절 표에 「정하지 않음, 지금 0」으로 적었다. 0(닫힘)인지 2(제어 유실)인지 정해 주면 따른다.
2. **끝난 저장이 남긴 파일을 앱이 알릴지.**
   - 옆으로 옮긴 뒤 게시 전에 프로세스가 끝나면 대상 이름이 비고 옛 바이트는 `.hbs-save-<pid>-<n>.old`에 있다. 판정이 허용한 셋 가운데 하나다.
   - 문서를 다시 열 때 이 파일을 찾아 알리는 일은 `hbs_files`의 몫이 아니라 앱(작업공간)의 설계 판단이다.
3. **결과 화면 내보내기(BB-FG)와 글을 맞출지.** 같은 기록의 미완을 화면에서도 말할 때, 위의 상태 낱말과 라벨 짝을 쓰면 명령줄과 같다.
4. **`hbs_cli::export_record`의 반환형 변경.** `Option<TornLine>`에서 `Option<Incomplete>`로 바뀌었다. 지시의 「공개 표면은 넓히기만 한다」와 다르다. 이 크레이트 밖에 호출자는 없다.

REPORT BB-FN 456518e38f99f1498293db70b6438a7af8a6b8a3 gate=PASS

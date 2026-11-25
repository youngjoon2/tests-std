# FX-SAFE 보고 (수정 회차 2)
- rev: 16 | package: FX-SAFE | status: done
- branch: pkg/FX-SAFE | commit: 3ea41b92790e4214666fb6628a9200e5def74a74 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

결함마다 한 일(`fix-r2.md`):

- **F5 고침.** `git merge 22c9a7d99b176b513ab0a5e5bb879dda01b4f717`로 main을 합쳤다. 병합 커밋은 `c54c7077`(부모 `93faf1b1`, `22c9a7d9`)이다. 충돌 셋은 두 쪽을 모두 남겨 풀었다.
  - `crates/hbs_wire/src/control.rs`:
    - 메서드 표는 28개다. `bench.recover`와 `run.monitor`, `run.monitor_credit`가 모두 있다.
    - 칸: `Recover`는 Urgent, `RunMonitorCredit`는 Flow다.
  - `crates/hbs_wire/src/mask.rs`: `bench.recover`의 `bench.path` 가림과, `run`을 가리는 넷(`Stop`, `Credit`, `DebugControl`, `DebugChanged`)에 `RunMonitorChanged`, `RunMonitorCredit`를 더한 갈래가 둘 다 있다.
  - `fixtures/README.md`: `s9/safe`와 `s9/register` 두 절을 모두 남겼다.
  - 정책 `tools/policy/wire-fields.txt`(`bench.recover`, `run.monitor`, `run.monitor_credit`)와 `wire-keys.txt`(`all_confirmed`, `settled`, `buses`, `faults`, `monitor`)는 저절로 합쳐졌다. 두 쪽이 모두 남은 것을 확인했다.
  - 지금 `git merge-tree --write-tree 22c9a7d9… 3ea41b92…`는 충돌 없이 트리 하나(`f47925de…`)를 낸다.
- **F6 고침.**
  - 명령줄 `hbs safe --bench`: 기록부가 파일의 벤치 이름으로 적은 통전 항목 가운데 파일의 어느 장비 주소·unit에도 맞지 않은 것이나 계획 없는 것마다 줄 하나를 쓰고 종료 4다. 버스 열기 의도와 같다.
    - 줄: `<장비> <끝점> <채널> · Safety unconfirmed · <까닭>` / `<장비> <끝점> <채널> · 안전 미확인 · <까닭>`(이름은 기록부의 것).
    - 까닭은 `no device matches the stored address and unit` / `저장한 주소와 unit에 해당하는 장비 없음`, 계획이 없으면 `No safety plan` / `안전 계획 없음`이다.
    - 「이 벤치에 주소가 일치하는 통전 기록부 항목 없음」과 종료 0은 맞는 것도 맞지 않은 이 벤치의 항목도 없을 때만이다.
  - 엔진의 `bench.recover` 답은 그 줄을 쓰는 자리에서 같은 사실을 적는다.
    - 회차 1의 따로 둔 `left` 목록은 없앴다. 그래서 그 항목은 줄의 차례대로, 곧 맞은 장비의 결과보다 앞에 온다.
    - `all_confirmed`는 다시 명령줄의 종료 0 그대로다.
    - 화면 쪽(Station, 패널, 조립)은 바꾸지 않았다. 답의 채널을 차례 그대로 보이고, 판정은 `all_confirmed`와 물은 채널을 모두 불렀는지다.
  - 계약을 같은 커밋에서 고쳤다.
    - `hbs_cli.md`: `safe --bench` 절, 종료 코드 표의 `safe` 행, 「한 길」, 시험 목록.
    - `hbs_wire.md`: 29.1의 답과 「맞지 않은 이 벤치의 항목」.

## 수용 기준별 근거

- **F5**
  - 합친 트리에서 핵심 gate가 PASS다(아래).
  - 묶음 C의 두 꾸러미 시험이 함께 통과한다: `hbs_wire`의 `control::control_methods_and_targets_are_fixed_and_independent`(표의 `bench.recover`와 `run.monitor`·`run.monitor_credit` 행), `control::recover::*`, `control::monitor::*`, `control::masks::*`.
  - 명령 `git merge-tree`가 충돌 없음을 보인다.
- **F6**
  - 지금 동작을 박았던 시험을 새 기대로 바꿨다: `hbs_cli` `bench_run::interactive::recovery::an_entry_of_the_bench_its_file_does_not_match_is_named_and_nothing_reads_as_confirmed`. 보는 것:
    - 같은 파일의 명령줄 `hbs safe`가 `SafeCode::Unconfirmed`(종료 4)이다.
    - 출력에 `original_2 ep1 ep1 · 안전 미확인 · 저장한 주소와 unit에 해당하는 장비 없음`이 있다.
    - 「이 벤치에 주소가 일치하는 통전 기록부 항목 없음」은 없다.
    - 엔진 답은 아무것도 맞지 않을 때 `{false, [맞지 않은 항목]}`이다.
    - 일부만 맞으면 `{false, [맞지 않은 항목, 확인·정산]}`(줄의 차례)이다.
    - 남은 항목은 기록부에 남고, 장비 바이트는 `ID? STOP STATE?`다.
  - 일부만 맞는 경우의 종료 4는 같은 함수의 답 `all_confirmed`(= 종료 0)가 거짓이라는 것으로 본다.
  - 기존 명령줄 시험은 그대로 통과한다: `standalone_safe_*`, `gate::orphans::standalone_safe_reaps_only_the_recorded_orphan_and_reports_both_intents_before_locks`, `two_units_on_one_port_are_refused_by_name_before_opening`, `bench_run::interactive::opening`의 버스 열기 복구. 이들의 기록부 벤치 이름은 파일의 이름과 다르거나, 맞는 주소에 있다.

## 설계 결정과 이유

- **답은 줄을 쓰는 자리에서 적는다.** 회차 1에서는 명령줄이 그 항목을 말하지 않아서 답에만 따로(`left`) 두고 맞은 채널 뒤에 붙였다. 이제 줄이 있으므로 첫 회차의 원칙(줄을 쓰는 자리에서 같은 사실을 답에)으로 되돌렸다. 그래서 답의 차례가 바뀌었고 시험과 29.1을 그에 맞췄다. 꼴은 그대로다.
- **줄의 꼴.** 같은 함수의 다른 채널 줄처럼 `<장비> <끝점> <채널>`(기록부의 이름)로 쓰고, 버스 열기 의도의 줄처럼 ` · 안전 미확인 · <까닭>`을 붙였다. 고정 어휘는 벤치 축의 `안전 미확인`이다.
- **조기 반환은 그대로다.** 맞은 것도 버스 열기 의도도 없을 때의 반환에서, 맞지 않은 항목이 있으면 `confirmed`가 거짓이다. 그래서 「항목 없음」 줄 없이 종료 4로 끝난다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\FX-SAFE\scope.txt base=22c9a7d99b176b513ab0a5e5bb879dda01b4f717; 48 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 48 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 796 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1312 include_str!/include_bytes! call(s) in 42 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3052 files (3040 text, 12 binary and not read, 0 unreadable); 14 banned terms; 133 wire field names and 286 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 814 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 41 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine_client, hbs_station, hbs_view_bench, hbs_wire, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_engine_client (fixtures/s9/safe/recover-lost.script, fixtures/s9/safe/recover.transcript), hbs_view_bench (fixtures/s9/safe/energize.json), hbs_wire (fixtures/s9/safe/recover.transcript, fixtures/s9/safe/recovery.lines), hbstudio (docs/interfaces/hbstudio.md, fixtures/s9/safe/energize-after.json, fixtures/s9/safe/energize.json, fixtures/s9/safe/recover-after-discover.transcript, fixtures/s9/safe/recover-lost.script, fixtures/s9/safe/recover.transcript)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 15 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2290 file(s) from 62 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 722 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 없음(이 회차의 범위). 회차 1의 남은 것은 그대로다.
  - 화면에서 실제 엔진까지 한 시험으로 도는 것은 없다.
  - 열린 벤치 동안의 `busy / bench_connected` 끝에서 끝 시험도 없다.
  - 행 활성화는 Enter만 시험한다.
  - 소유자 화면 확인이 필요하다.
  - 실장비 미검증이다.
- 참고: 병합 직후 `cargo test -p hbs_cli`만 돌리면 bench 시험들이 "installed product pack digest differs"로 실패했다. 다른 크레이트의 실행 파일(`hbs-driver-std.exe`)이 다시 빌드되지 않아서였고, `build --workspace --bins` 뒤에는 통과했다. gate는 처음부터 그렇게 빌드한다.
- 절차: 파일은 편집 도구(Edit/Write)로만 고쳤다. 커밋 메시지는 worktree `target\`의 파일로 `git commit -F`에 넘겼다.

## 의존성과 lock 변경

없음(병합으로 들어온 main의 것 밖에 이 가지가 바꾼 것은 없다).

## 리드에게 요청

1. 회차 1의 요청 2가 그대로 남았다. `docs/manual/README.md`(범위 밖)의 시작 알림 글 다섯 곳이 옛 글이다.
2. 같은 매뉴얼에 `hbs safe`의 줄과 종료 코드를 적은 곳이 있다면 F6의 새 줄(`… · 안전 미확인 · <까닭>`, 종료 4)도 맞춰야 한다. 매뉴얼은 범위 밖이라 보지 않았다.

REPORT FX-SAFE 3ea41b92790e4214666fb6628a9200e5def74a74 gate=PASS

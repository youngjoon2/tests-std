# FX-SAFE 보고 (수정 회차 1)
- rev: 16 | package: FX-SAFE | status: done
- branch: pkg/FX-SAFE | commit: 93faf1b17044147184196bb0e3105ad89d591903 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

결함과 요청마다 한 일(`fix.md`):

- **F1 고침.** 엔진과 화면 두 쪽을 고쳤다.
  - 엔진(`hbs_cli/src/bench/recovery.rs`): 기록부가 파일의 벤치 이름으로 적은 통전 항목 가운데 파일의 어느 장비 주소·unit에도 맞지 않은 것을 답에 싣는다. 계획 없는 항목도 같다.
    - 그 항목은 맞은 채널의 결과 뒤에 `outcome` 없이, `settled: false`로 온다.
    - `reason`은 `no device matches the stored address and unit` / `저장한 주소와 unit에 해당하는 장비 없음`, 계획이 없으면 `No safety plan` / `안전 계획 없음`이다.
    - 그런 항목이 있으면 `all_confirmed`는 거짓이다.
    - 명령줄 `hbs safe`의 줄과 종료 코드는 바뀌지 않았다. 그 항목은 `Report`에만 적는다.
  - 화면: `LedgerRecovery::unanswered()`와 `confirmed()`를 더했다.
    - 물었으나 답이 부르지 않은 채널마다 `알 수 없음 · <이름> · 쓸 수 없음(엔진의 답에 이 채널의 결과 없음)`이다.
    - `안전(확인됨)`은 `all_confirmed`이고 물은 채널을 모두 불렀을 때만이다. 패널의 행, 조립의 알림과 그 수준이 같은 판정을 쓴다.
  - 계약 29.1의 글을 바꿨다. 꼴(필드)은 그대로다.
- **F2 고침.**
  - Station이 기록부의 마지막 읽기를 지닌다: `BenchSnapshot::ledger: Option<LedgerReading>`, `Station::note_ledger`. 누가 읽었든 같다(조립의 시작·프로젝트·답 뒤, 패널의 처음과 [통전 기록부 다시 읽기]).
  - 패널의 행과 줄, 연결 없는 "안전 상태로"의 가용성, 묻는 채널이 모두 그 한 값에서 온다. 조립의 따로 읽은 사본(`left.channels`)은 없앴다.
  - 까닭은 `BenchSnapshot::recovery_unavailable(bench)`의 지금 사실이다. 차례대로: 살아 있는 세션에 연결됨, 엔진 응답 대기, 읽지 않음, 읽지 못함, 마지막 조회에 채널 없음, 그 벤치의 채널 없음.
  - (a) 다시 읽은 행이 거부되지 않는다.
  - (b) 엔진이 끝난 연결은 `벤치가 연결되어 있음`을 내지 않는다.
  - (c) 마지막 읽기에 없는 벤치의 누르기는 까닭을 알린다. 말없이 사라지지 않는다.
- **F3 고침.**
  - `fixtures/s9/safe/energize-after.json`이 이제 채널 2와, 그 사이 다른 세션이 남긴 벤치 `lab2`의 채널 1을 담는다. 답으로 센 기록부(채널 2만)와 다르다.
  - `hbstudio` 시험은 다시 읽은 뒤의 기록부를 `["desk3 2", "lab2 1"]`로 본다.
  - 패널 시험은 두 가지를 본다. 답 뒤에도 행이 마지막 읽기 그대로인가(센 것이면 채널 1 행이 사라진다). 다른 읽기가 오면 행이 정확히 그 읽기인가.
- **F4 고침.** 곧 보내지 못한 누르기는 그 자리에서 경고 알림을 낸다.
  - 앞선 요청을 기다릴 때: `연결 없이 안전 상태로 · 벤치 파일 <경로> · 요청됨 · 엔진 응답 대기 · 앞선 벤치 요청의 답 뒤에 보냄`
  - 세션이 준비되지 않았을 때: `… · 엔진 세션이 준비되면 보냄`
  - 이미 줄 서 있는 파일을 다시 눌러도 같은 알림이다.
- **R1 고침.** 시작 알림의 끝이 `[안전 상태로]로 벤치를 연결하지 않고 저장된 안전 계획을 보내거나 장비를 직접 확인하세요` / `Make safe sends their saved safety plan without connecting the bench, or check the devices directly`다. `tests/fx_ui2`의 기대(영어)를 고쳤고, 한국어 글은 `fx_safe`의 첫 시험이 본다.

그 밖:
- `hbs_view_bench::ledger`에 `reading`(읽기 결과를 `LedgerReading`으로)과 `names`를 두어 패널과 조립이 같이 쓴다.
- `BenchPanel::read_ledger`는 공개했다(패널의 단추 동작이고 `hbstudio` 시험이 부른다).
- 계약 문서 다섯(`hbs_wire.md`, `hbs_cli.md`, `hbs_station.md`, `hbs_view_bench.md`, `hbstudio.md`)과 `fixtures/README.md`를 고쳤다.
- 새 손 대화록 `fixtures/s9/safe/recover-after-discover.transcript`를 더했다.

## 수용 기준별 근거

- **F1**
  - 엔진: `hbs_cli` `bench_run::interactive::recovery::an_entry_of_the_bench_its_file_does_not_match_is_named_and_nothing_reads_as_confirmed`. 실제 엔진, 루프백 가짜. 보는 것:
    - 아무것도 맞지 않은 파일의 답이 `{false, [맞지 않은 항목]}`이다.
    - 일부만 맞으면 `{false, [확인·정산, 맞지 않은 항목]}`이다.
    - 남은 항목은 기록부에 남는다.
    - 같은 파일의 명령줄 `hbs safe`는 `항목 없음` 줄과 종료 0 그대로다.
  - Station: `an_answer_that_leaves_a_channel_asked_for_unnamed_is_not_confirmed`. 빈 답, 일부 답, 모두 부른 답을 본다.
  - 패널: `channels_asked_for_that_the_answer_does_not_name_are_unknown_and_nothing_is_confirmed`.
- **F2**
  - (a)와 (c): `hbstudio` `fx_safe::the_bench_panels_ledger_read_is_what_make_safe_goes_by`. 빈 기록부로 시작한다. 패널이 다시 읽기 전의 행 누르기는 `쓸 수 없음(마지막 조회의 통전 기록부에 벤치 desk3의 채널 없음)`이다. 다시 읽은 뒤 없는 벤치는 `…벤치 ghost의 채널 없음`이다. 상태 표시줄 Ctrl+Shift+F12는 패널이 읽은 채널을 묻고, 손 대화록과 같은 요청이다.
  - (b): Station `a_connection_whose_engine_is_gone_does_not_hold_back_a_recovery`.
  - 패널: `a_ledger_row_asks_for_its_bench_and_the_rows_are_the_stations_last_read`. 패널의 읽기가 Station에 가는가, 다른 읽기의 `lab2` 행이 `lab2`를 묻는가를 본다.
  - 까닭: Station `a_recovery_goes_without_a_connection_once_and_keeps_the_engines_answer`. 읽지 않음, 읽지 못함(두 언어), 채널 없음, 그 벤치의 채널 없음을 본다.
- **F3**: `fx_safe::the_ledger_is_named_with_its_bench_file_and_the_prompt_makes_it_safe_without_a_connection`(`["desk3 2", "lab2 1"]`), 패널 시험의 답 뒤 행.
- **F4**
  - `fx_safe::a_press_behind_another_bench_request_says_it_waits_and_goes_after_it`. 탐색이 걸린 같은 갱신에서 누른다. 바로 그 알림이 서는가, `pending == Discover`이고 복구는 아직 없는가, 탐색의 답 뒤에 복구가 가는가를 본다. 대화록 차례도 본다.
  - `an_engine_that_does_not_start_is_said_once_and_nothing_waits`는 `엔진 세션이 준비되면 보냄` 알림이 한 번 나오는지 본다.
- **R1**: `fx_ui2::channels_left_energized_by_an_earlier_session_are_named_at_start`(영어), `fx_safe`의 첫 시험(한국어 시작 알림).
- 첫 회차의 기준(`hbs safe` 시험, 잃은 답, 두 언어 라벨, 고정 어휘)은 gate의 시험으로 그대로 통과한다.

## 설계 결정과 이유

- **맞지 않은 항목을 고르는 기준은 벤치 이름이다.**
  - 앱은 기록부의 벤치 이름으로 `<이름>.bench.toml`을 찾아 묻는다. 그래서 엔진이 "이 벤치(파일 이름)로 기록된 항목 가운데 닿지 못한 것"을 말하면 물은 채널이 모두 답에 나온다.
  - 엔진의 대조 자체(주소·unit)는 바꾸지 않았다.
  - 요청에 물은 채널을 싣는 방법은 쓰지 않았다. 와이어 키와 정책을 늘리기 때문이다.
  - 화면 쪽 "물었으나 답에 없음"은 그 사이 기록부가 바뀐 경우에 대한 두 번째 방어다.
- **답 뒤의 다시 읽기는 조립 하나가 한다.**
  - 패널은 열 때에야 만들어지므로, 패널이 없는 앱에서도 Station의 읽기가 낡지 않으려면 조립이 읽어야 한다.
  - 패널은 답 뒤에 따로 읽지 않는다. 두 번 읽는 중복을 없앴다.
  - 그래서 패널 시험의 "답 뒤 다시 읽기"는 "답 뒤에도 행은 마지막 읽기, 읽기가 오면 그 읽기"로 바꿨다. 조립의 다시 읽기는 `hbstudio` 시험이 본다.
- **까닭은 Station 하나가 짓는다**(`recovery_unavailable`). 조립은 그 글을 그대로 쓴다. 할당 없는 판정(`recovery_blocked`)과 글을 나눠, 자주 불리는 `recovery_available()`이 글을 만들지 않는다.
- **패널의 `Some(Err)` 저장소 위치.** 그 오류 자체의 글(`message_in`)로 줄을 짓는다. 읽기 결과(`Failed`)는 Station에도 준다.
  - 이유: `hbstudio`의 `surface::one_language` 시험(범위 밖)이 이 줄을 표본으로 쓴다.
  - 또 `{error}`를 `lang.select`로 고른 글에 쓰면 셋째 규칙에 걸려서, 그 변수 이름을 `why`로 했다(첫 gate가 이 둘로 FAIL, 고친 뒤 PASS).
- **F4는 알림으로 했다.** 줄은 조립의 것이어서 Station의 `pending`과 패널은 알지 못한다. 낱말은 ux 3절의 벤치 요청 낱말(`요청됨 · 엔진 응답 대기`)이고 뒤의 글이 무엇을 기다리는지 말한다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\FX-SAFE\scope.txt base=7f231b866ece1c0a6b1242eefcc56c06786a0344; 48 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 48 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 792 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1300 include_str!/include_bytes! call(s) in 42 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 2995 files (2983 text, 12 binary and not read, 0 unreadable); 14 banned terms; 131 wire field names and 285 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 810 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 41 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine_client, hbs_station, hbs_view_bench, hbs_wire, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_engine_client (fixtures/s9/safe/recover-lost.script, fixtures/s9/safe/recover.transcript), hbs_view_bench (fixtures/s9/safe/energize.json), hbs_wire (fixtures/s9/safe/recover.transcript, fixtures/s9/safe/recovery.lines), hbstudio (docs/interfaces/hbstudio.md, fixtures/s9/safe/energize-after.json, fixtures/s9/safe/energize.json, fixtures/s9/safe/recover-after-discover.transcript, fixtures/s9/safe/recover-lost.script, fixtures/s9/safe/recover.transcript)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 15 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2269 file(s) from 62 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 719 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **명령줄도 같은 사실을 빠뜨린다**(F1의 판단; 고치지 않았다).
  - 줄 「이 벤치에 주소가 일치하는 통전 기록부 항목 없음」 자체는 참이다. 계약(`hbs_cli.md`)도 종료 0을 「해당 주소의 빈 기록부」로 정한다.
  - 그러나 같은 벤치 이름으로 남은 통전 항목을 말하지 않고 종료 0이다. 그래서 "이 벤치가 안전"으로 읽힐 수 있다.
  - 같은 경우의 버스 열기 의도는 `안전 미확인` 줄과 종료 4다. 이와 어긋난다.
  - 시험이 지금의 동작(줄과 종료 0)을 적어 둔다.
- 첫 회차의 「확인하지 못한 것」은 그대로다.
  - 화면에서 실제 엔진까지 한 시험으로 도는 것은 없다.
  - 열린 벤치가 있는 동안의 `busy / bench_connected` 끝에서 끝 시험도 없다.
  - 행 활성화는 Enter만 시험한다.
- 소유자 확인 필요: 새 알림 글(F4, R1)과 패널의 `알 수 없음 … 결과 없음` 행이 화면에 보이는 모양.
- 실장비에서의 안전 도달은 실장비 미검증이다(루프백 가짜와 재생 상대뿐).
- 절차: 이번 회차는 파일을 편집 도구(Edit/Write)로만 고쳤다. 커밋 메시지 파일은 worktree의 `target\`에 Write로 두고 `git commit -F`로 썼다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 명령줄 `hbs safe --bench`가 파일이 맞히지 못한 이 벤치의 통전 항목을 말하지 않고 종료 0인 것(위)을 고칠지 판정해 주기 바란다. 고친다면 줄 하나(예: 그 항목과 `안전 미확인`)와 종료 4다. 버스 열기 의도와 같아지고 계약 변경이다.
2. `docs/manual/README.md`(범위 밖)의 시작 알림 글 다섯 곳(125, 2184, 4273, 4482, 4945행)이 옛 글 `벤치를 연결해 안전 상태로 보내거나 장비를 직접 확인하세요`다. R1의 새 글로 맞춰야 한다.

REPORT FX-SAFE 93faf1b17044147184196bb0e3105ad89d591903 gate=PASS

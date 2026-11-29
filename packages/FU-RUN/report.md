# FU-RUN 보고
- rev: 19 | package: FU-RUN | status: blocked
- branch: pkg/FU-RUN | commit: 3c1692c222028ad0ee05de2afcd911ffb00a2746 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

핵심 gate는 이 커밋의 트리에서 통과했다(아래 「gate 출력」). 막힌 것은 목표 2 하나다: 실행 패널이 벤치 값의 검증 수준을 보이려면 레지스트리가 있어야 하는데, 그것을 패널에 주려면 조립의 배선이 바뀌어야 한다(판단 3). 그래서 8절대로 마지막 줄은 `gate=FAIL`이다. 목표 1, 3, 4는 끝났다.

## 변경 요약

- **값의 글을 한 곳에서(목표 1).** `hbs_station::monitor::reading_text_in(lang, reading, verification) -> String`(새 파일 `crates/hbs_station/src/monitor/words.rs`)이 `<값> · <출처> · <원천>`을 짓는다. 원천이 벤치 드라이버이면 검증 수준을 붙인다. 모니터의 행(`crates/hbs_view_monitor/src/series.rs`)과 실행 패널의 역할 읽기와 읽은 타깃(`crates/hbs_view_run/src/inspection.rs`)이 이 함수를 부른다. 두 뷰에 따로 있던 값·출처·원천 함수(`value`, `origin`, 원천 조립, `value_text`, `origin_text`, `source_text`)는 지웠다. 화면 글은 두 언어 모두 앞과 같다.
- **모니터의 검증 수준.** `ReadingInfo::verification`에 낱말 대신 엔진의 증거 값(`Option<EvidenceValue>`)을 담는다. 낱말은 station 함수만 고른다(`reading_levels`는 언어를 받지 않는다).
- **닫힌 벤치 연결의 머리(목표 3).** 모니터가 보이는 값이 벤치 연결 `<n>`의 것인데 station의 열린 연결(`BenchSnapshot::connection`)이 `<n>`이 아니면, 머리는 `벤치 연결 <n> · 연결 안 됨` / `Bench connection <n> · Disconnected`이다(`crates/hbs_view_monitor/src/lib.rs`의 `head`). 아이콘은 그대로 `Info`다.
- **목표 2(실행 패널의 벤치 값 검증 수준): 막힘.** 실행 패널은 지금처럼 `검증 수준 알 수 없음`을 보인다(`reading_text_in(…, None)`). 까닭과 필요한 것은 「리드에게 요청」 1에 있다.
- **목표 4(검증 낱말 넷): 계약에 길이 없다.** 고치지 않았다. 근거는 「수용 기준별 근거」 3에 있다.
- **계약 문서.** `docs/interfaces/hbs_station.md`(새 절 「FU-RUN · 값의 글」), `docs/interfaces/hbs_view_monitor.md`(머리와 화면 라벨 줄에 「뒤에 바뀜(FU-RUN)」, 새 절 「FU-RUN · 값의 글과 닫힌 연결의 머리」), `docs/interfaces/hbs_view_run.md`(FX-LIVE 역할 읽기 줄에 「바로잡음(FU-RUN)」과 「뒤에 바뀜(FU-RUN)」, 시험 줄). 절 제목은 바꾸지 않았다. 「뒤에 바뀜」의 main 커밋은 아직 모르므로 꾸러미 id로 적었다.

## 수용 기준별 근거

1. **값의 글을 짓는 곳이 하나이고, 두 뷰가 같은 길을 지나는지 보는 시험이 있다.**
   - 짓는 곳: `crates/hbs_station/src/monitor/words.rs`의 `reading_text_in` 하나. 두 뷰가 모두 의존하는 크레이트(모델 층)라 계층 규칙에 맞고, `Cargo.toml`은 바꾸지 않았다.
   - station: `crates/hbs_station/tests/monitor/words.rs`의 `a_values_words_are_its_value_origin_and_source_with_the_level_of_its_capability`. 두 뷰가 공유 전에 보이던 글을 손으로 적어 두 언어로 견준다(값 종류마다, 출처 여섯과 모르는 출처, 원천 둘과 모르는 원천, 수준 `declared`/`self_simulated`/모르는 철자/증거 없음/글이 아닌 증거, 시뮬레이션 값은 수준을 받아도 쓰지 않음). 잡는 변이: `self_simulated`를 `선언됨`으로 보이는 것.
   - 모니터: `crates/hbs_view_monitor/src/series.rs`의 `a_rows_words_are_the_run_panels_words_with_its_own_capabilitys_level`. 행의 글이 두 언어에서 `reading_text_in`의 글로 시작하는지 보고, 한국어 손 글 다섯 줄과 견준다. 잡는 변이: 한 읽기에 다른 읽기의 능력 수준을 주는 것(같은 역할 `fan`의 `speed`는 `declared`, `watchdog_state`는 `self_simulated`).
   - 실행 패널: `crates/hbs_view_run/tests/run/fx_live.rs`의 `a_values_words_are_the_monitors_words`. 역할 읽기 넷과 읽은 타깃 하나가 두 언어에서 `reading_text_in`의 글 그대로인지 보고, 한국어 손 글 다섯 줄과 견준다. 잡는 변이: 패널이 낱말을 따로 짓는 것(예: 참거짓을 `true`로).
   - 앞의 시험들(`fx_live.rs`의 손 글 시험 넷, 모니터의 `session`과 `series` 시험)은 고치지 않았고 그대로 통과한다. 글이 바뀌지 않았다는 근거다.
2. **벤치 값의 검증 수준과 닫힌 연결의 머리를 보는 시험(두 언어).**
   - 닫힌 연결의 머리: `crates/hbs_view_monitor/tests/session/mod.rs`의 `a_closed_bench_connections_head_says_it_is_disconnected`. 열린 연결은 `벤치 연결 8`이고, station의 연결이 없어지면 `벤치 연결 8 · 연결 안 됨`(Info)이 되며 값 줄은 남는다. 영어는 `Bench connection 8 · Disconnected`다. 잡는 변이: 머리가 연결 상태를 보지 않는 것(지금까지의 코드).
   - 모니터에서 벤치 값의 검증 수준(지금 동작): 위 1의 모니터 시험과 station 시험이 두 언어로 본다. `crates/hbs_view_monitor/tests/levels/verification.rs`의 `each_reading_uses_its_bound_device_and_its_own_capability`(낱말 대신 증거 값을 견주도록 고침)는 읽기마다 받는 증거를 본다. 잡는 변이: 배선된 장비가 아닌 장비나 다른 능력의 증거를 쓰는 것.
   - **실행 패널에서 벤치 값의 검증 수준: 충족하지 못했다(막힘).** 실행 패널의 벤치 값은 지금도 `검증 수준 알 수 없음`이다(위 1의 실행 패널 시험이 그 글을 본다).
3. **4의 결과: 계약에 길이 없다.**
   - 설계 4장(`docs/design/04-packs.md` 117행)과 1장에서 수준은 팩이 선언하는 것이 아니라 이 PC에서 돌린 일로 오른다. `hbs pack test` 통과는 `자기 시뮬레이션과 일치`, 실장비의 읽기 전용 탐침(`hbs probe`)은 `이 장비에서 읽기 검증`, DUT를 뗀 동작 탐침은 `이 장비에서 동작·안전 검증`이다.
   - 계약에 있는 철자는 둘뿐이다.
     - `docs/interfaces/hbs_record.md`의 철자 표(`VerificationLevel | declared, self_simulated`)와 같은 문서 1083행("`VerificationLevel`은 Declared(선언됨), SelfSimulated(자기 시뮬레이션과 일치) **둘뿐**이다").
     - 같은 문서 1116행 「이름 붙은 한계 · 실장비 검증 수준(판정 83.1)」: "`이 장비에서 읽기 검증`과 `이 장비에서 동작·안전 검증`을 기록하는 생산자가 생기는 단계에서 각 수준의 계약 철자, 실제 기록, 화면 대응을 같은 커밋으로 추가한다".
     - `docs/interfaces/hbs_wire.md` 1235행(level은 declared/self_simulated 둘), `docs/interfaces/hbs_engine.md` 1359행("검증은 Declared/SelfSimulated 둘뿐이다").
   - 팩이 수준을 말할 꼴이 없다. `docs/interfaces/hbs_catalog.md`에는 매니페스트나 타입에 검증 수준을 적는 키가 없다(팩 상태 `Product`/`ProductUnverified`는 팩의 신뢰다). `docs/interfaces/hbs_bench.md`의 유일한 미검증 표시는 기술 파일의 `template_status = "unverified"`(템플릿(미검증))이고, 1513행이 "팩 허용과 능력별 검증은 별도다"라고 적는다.
   - 설계 16장은 그 둘을 3단계에 두지 않는다(ADR 0030 결정 4, 16장 3.2절과 UC-3.11의 "3단계 탐침은 검증 수준을 올리거나 저장하지 않는다", 올리는 일은 UC-7.4와 F7.8, 소유자 실장비).
   - 코드도 계약과 같다.
     - `hbs_record::VerificationLevel`(`crates/hbs_record/src/stage_three.rs`)과 `hbs_machine_store`의 `ConformanceLevel`은 갈래가 둘이다.
     - `crates/hbs_cli/src/machine.rs`의 `session_evidence`는 이 PC의 적합성 기록에서 현재 적합성 키로 능력마다 `SelfSimulated`/`Declared`를 고른다.
     - `crates/hbs_cli/src/bench/observation.rs`는 그 철자(`level.as_str()`)를 장비의 `verification` 증거로 쓴다.
     - 탐침은 수준을 바꾸지 않는다(`crates/hbs_cli/src/bench/mod.rs`: "3단계 탐침은 검증 수준을 바꾸지 않음").
   - 수준이 실제로 무엇으로 정해지는지(판단 2): 장비마다 현재 적합성 키(팩 다이제스트 같은 것)의 `hbs pack test` 기록이 그 능력을 `self_simulation`으로 적었으면 `자기 시뮬레이션과 일치`, 아니면 `선언됨`이다. 장비 신원이나 팩의 선언은 수준을 정하지 않는다. 팩의 선언(레지스트리의 타입)은 읽기가 어느 능력(그룹, 없으면 `base`)에 드는지만 정한다.
   - 「이 버전이 모르는 값 {값}」이 보이는 경우: 화면이 위 두 철자가 아닌 수준 철자를 받을 때다. 이 판의 생산자는 다른 철자를 쓰지 않으므로, 다른(새) 판의 엔진이 보낸 것일 때만이다.
     - 모니터의 벤치 값 행(`reading_text_in`, 장비의 `verification` 증거 글이 다른 철자).
     - 벤치 패널의 능력별 검증 행(`crates/hbs_view_bench/src/evidence.rs`의 `verification`).
     - 팩 관리자의 검증 줄(`crates/hbs_view_packs/src/manager.rs`, `PackVerification.level`의 `Known::Unrecognized`).
     - 기록은 다르다(「계약과 다른 점, 남은 것」 1).
4. **핵심 gate PASS.** 아래 출력. 커밋 전의 작업 트리에서 돌렸고, 그 뒤에 고친 것 없이 같은 내용을 커밋했다.

## 설계 결정과 이유

- **자리를 `hbs_station`으로.** 두 뷰가 이미 의존하는 크레이트 가운데 값의 타입(`MonitorReading`, `EvidenceValue`, `Known`)이 있는 곳이다. `hbs_schema`에는 값의 타입이 없고, `hbs_ui`는 다른 `hbs_*`를 모른다. station은 이미 화면 글을 두 언어로 짓는다(`message_in`, `status_text_in`). 그래서 언어는 `hbs_schema::language::Language`로 받는다. `Cargo.toml`은 바꾸지 않았다.
- **공개 표면은 하나.** `reading_text_in`만 공개하고 값·출처·원천·수준 함수는 비공개로 두었다. 두 뷰는 셋을 늘 ` · `로 이어 썼다. 그래서 묶음 하나가 "같은 길"을 가장 좁게 강제한다.
- **수준의 입력은 증거 값.** 뷰는 엔진 증거의 관찰 값(`Option<&EvidenceValue>`)을 넘기고 낱말은 station이 고른다. 모니터의 `Levels`가 언어에 매인 글을 쥐지 않게 되었다.
  - 작은 동작 차이가 하나 있다. 시뮬레이션 실행의 모니터에 원천이 벤치 드라이버인 값이 오면, 앞에는 `벤치 드라이버 · `(수준 자리가 빈 글)였고 지금은 `벤치 드라이버 · 검증 수준 알 수 없음`이다. 빈 글은 정직성 규칙 6에 어긋난다.
- **닫힌 연결의 판정.** "보이는 벤치 모니터의 세션 `<n>` ≠ station의 열린 연결"로 판정한다.
  - station은 연결을 닫은 관찰(`closed`)에서만 `connection`을 지운다(`BenchSnapshot::publish`). 새 엔진 세션은 모니터도 함께 비운다(`start_generation`). 그래서 이 조건은 "엔진이 그 연결을 닫았다"와 같다. 닫힌 뒤 새 연결을 기다리는 동안에도 그 값은 닫힌 연결의 것이다.
  - 제어를 잃었지만 연결이 station에 남은 동안에는 닫힘을 관찰하지 않았으므로 낱말을 붙이지 않는다.
- **낱말은 장비 축의 `연결 안 됨` / `Disconnected`.** 벤치 패널의 상태 줄(`BenchSnapshot::status_in`)이 닫힌 연결에 쓰는 낱말이고, `status_severity`가 닫힌 관찰에 주는 `Info`와 아이콘도 같다. ux 3절 고정 어휘에 `닫힘` 같은 벤치 연결용 낱말은 없다.
- **목표 2에서 하지 않은 것.**
  - 실행 패널에 레지스트리 입력을 새로 만들지 않았다. 조립이 부르지 않으면 쓰지 않는 코드다(10절). 부르게 하려면 조립의 배선이 바뀐다(판단 3).
  - "장비의 모든 능력이 같은 수준이면 그 수준"처럼 레지스트리 없이 짐작하는 길도 쓰지 않았다(정직성 규칙 1).
  - 역할→배선된 장비→능력의 증거를 찾는 일은 쓰는 곳이 모니터 하나라 모니터에 두었다. 길이 생기면 station으로 옮길 것이다(「리드에게 요청」 1).

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FU-RUN\scope.txt base=2dbda471b9a747f98494a409b3b2eb8a015fbc72; 12 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 12 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 846 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1542 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3322 files (3310 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 865 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_station, hbs_view_monitor, hbs_view_run]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 3 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1156 file(s) from 28 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 364 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

1. **기록의 모르는 수준 철자(계약과 코드가 다름, 고치지 않음).** `hbs_record.md` 1116행은 "다른 철자를 받은 화면은 … `이 버전이 모르는 값 {철자}`를 표시한다"고 적는다. 그런데 기록 머리의 검증 수준을 읽는 `crates/hbs_wire/src/line_read/stage_three.rs`의 `verification`은 `fields.parsed("level", VerificationLevel::parse)`이고, 모르는 철자에서 `WireError::WrongType { field: "level" }`을 낸다. 그래서 그런 기록은 머리 줄이 읽히지 않고, 결과 보기가 그 낱말을 보일 자리가 없다. `hbs_wire`는 범위 밖이다.
2. **세 번째 사본.** 벤치 패널의 능력별 검증 행 `crates/hbs_view_bench/src/evidence.rs`의 `verification`이 같은 철자→낱말 대응을 따로 쥔다(범위 밖). 목표 1의 두 뷰에는 들지 않는다.
3. **손으로 만들지 못한 갈래.** 모르는 종류의 값(`EvidenceValue::Unrecognized`)은 원문 JSON(`RawJson`)을 통신의 읽기만 짓는다. 이 크레이트들에는 `serde_json`이 dev 의존으로도 없어 손 값으로 시험하지 않았다. 코드는 두 뷰가 쓰던 꼴(`이 버전이 모르는 값 <종류> · <원문>`) 그대로다.
4. **머리의 다른 경우.** 제어를 잃어 연결이 station에 남은 동안의 모니터 머리에는 `낡음`을 붙이지 않았다. 요구 밖이다.
5. **범위 밖 문서의 낡을 자리**(고치지 않음).
   - `docs/spec/ux.md` 3절 「라벨의 아이콘」의 「모니터의 머리」 행: 닫힌 연결의 꼴 `벤치 연결 <n> · 연결 안 됨`(Info)이 없다.
   - `docs/architecture/code-map/app.md`: `hbs_view_monitor`의 `series.rs` 줄 "값, 출처, 원천"은 이제 station이 짓는다. `hbs_station` 지도에 `src/monitor/words.rs`가 없다.
   - `docs/manual/README.md` 2560행: "실행 패널은 팩의 검증 수준을 모르므로". 수준은 팩의 것이 아니고, 패널이 모르는 것은 읽기의 능력이다.
   - `docs/process/handover.md` 3.4절의 「닫힌 벤치 연결의 머리 끝 낱말」, 「값의 글이 두 뷰에 있음」 줄의 상태. 「실행 패널의 벤치 값 검증 수준」은 그대로 열림이다. 같은 줄의 "모니터는 팩의 검증 수준을 보인다"도 위와 같은 까닭으로 정확하지 않다.
   - `docs/spec/functional-spec.md` 2절 D2: 내용은 맞다. 근거로 `hbs_record.md` 1116행을 더할 수 있다.
6. **Markdown 링크.** 고친 세 문서에 새 링크를 넣지 않았다. `git diff -U0 -- docs`의 더한 줄에 `](`가 없음을 확인했다. 앞의 링크는 건드리지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **목표 2를 이을 길을 정해 주세요.**
   - 모니터는 벤치 읽기의 수준을 두 가지로 정한다. 하나는 레지스트리다: 관찰의 `role_type` 증거 → `Registry::lookup` → 그 읽기의 `group`, 없으면 `base`. 다른 하나는 관찰이다: 그 역할에 배선된 장비의 `verification` 증거 가운데 그 능력의 것.
   - 실행 패널은 관찰(station 스냅숏)은 있지만 레지스트리가 없다.
     - `RunServices`(station, runs, documents, analysis, navigator, context, project)의 어느 것도 `RegistrySnapshot`을 공개하지 않는다. `Analysis`는 `Arc<RegistryState>`를 비공개로 쥐고, `ReviewContext`의 `ready`도 비공개다.
     - `Plan`의 역할은 `TypeId`만 지닌다.
     - 엔진의 관찰에도 읽기→능력의 대응이 없다(`groups` 증거는 끝점마다 장비가 선언한 그룹이다).
   - 길은 둘이다.
     - (a) 조립이 모니터에 `set_inputs`로 주는 레지스트리를 실행 패널에도 준다(`crates/hbstudio/src/assembly_stage5.rs`). 실행 패널에 입력 하나가 생긴다. 타입은 `hbs_workspace::scenario_file::RegistrySnapshot`으로 이름 붙일 수 있어 `Cargo.toml`은 바뀌지 않는다. 조립의 배선이므로 FU-GB 몫이다.
     - (b) `hbs_workspace`의 `Analysis`가 레지스트리 스냅숏을 공개한다. 조립은 그대로이지만 이 꾸러미의 범위 밖이다.
   - 어느 쪽이든, 역할→장비→능력 증거 찾기를 `hbs_view_monitor::reading_levels`에서 `hbs_station`으로 옮겨 두 뷰가 한 찾기를 쓰게 하고, 실행 패널은 그 증거를 `reading_text_in`에 넘기면 된다(함수는 이미 받는다).
   - 어느 길로, 어느 꾸러미가 할지 정해 주세요.
2. 「계약과 다른 점, 남은 것」 1(기록의 모르는 수준 철자가 화면이 아니라 읽기 오류가 됨)을 계약 변경 후보로 볼지 판정해 주세요.
3. 「계약과 다른 점, 남은 것」 5의 범위 밖 문서(ux 3절의 아이콘 행, 코드 지도, 설명서, 이어받기 안내, 기능 사양서)를 문서 꾸러미에서 맞춰 주세요. 「뒤에 바뀜(FU-RUN)」에는 병합할 때 main 커밋을 붙여 주세요.

REPORT FU-RUN 3c1692c222028ad0ee05de2afcd911ffb00a2746 gate=FAIL

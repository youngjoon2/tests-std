# DOC-FIN 보고
- rev: 18 | package: DOC-FIN | status: done
- branch: pkg/DOC-FIN | commit: 5e630e0c7e80b9db489772485e307ee02e27395b | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

글만 고쳤다. 6개 파일, 커밋 하나(`5e630e0`, base `e95adb8`)다. 범위 파일만 고쳤다(gate Paths: `6 changed path(s) authorized`). 작업 트리는 깨끗하다.

- `crates/hbs_ui/NOTICE.md` 94행: 창 없는 시험 행에 `corners`를 더했다(목표 1).
- `docs/spec/zed-reference.md` 301행: [출발점]에서 "모서리 4px"를 빼고, 모서리는 [요구]로 각지다고 적었다(목표 2).
- `docs/manual/README.md` 3행, 81행: 판 줄의 main을 `f2c5b15`에서 `e95adb8`로 바꿨다(목표 3).
- `docs/adr/README.md` 92행: O1을 DOC-TIDY의 O1 글로 맞췄다. 45행의 `legacy\`는 base에서 이미 고쳐져 있어 그대로 두었다(목표 4).
- `docs/process/lead.md` 288, 299, 300행: 11·12절의 "때"를 읽기 전용 탐침 행의 꼴로 맞췄다(목표 5).
- `docs/architecture/quality-rules.md` 190행(HB-11): 마지막 문장을 계약 34c대로 고치고, 확인 칸에서 없는 훑기를 사실대로 적었다(목표 6).

## 수용 기준별 근거

### 기준 1: 목표 1~6을 고친 자리와 근거

| # | 자리 | 전 → 후 | 근거 |
|---|---|---|---|
| 1 | `crates/hbs_ui/NOTICE.md` 94행 | `tests/{picker,table,tree,modal,tabs,toggle}/mod.rs` → `tests/{picker,table,tree,modal,tabs,toggle,corners}/mod.rs`. 괄호 끝에 "`corners` is package UI-CORNER, ADR 0046: the square corners of the boxes the kit parts paint"를 더했다. 행 괄호가 "contract 46"이라 출처를 구분했다 | `crates/hbs_ui/tests/corners/mod.rs` 10~12행의 머리 주석은 `toggle/mod.rs` 6~8행과 같다: gpui `e8bc16ac…`, `crates/gpui/src/{app/test_context.rs,window.rs}`(Apache-2.0), "See ../../NOTICE.md". 행의 오른쪽 칸과 같다. UI-CORNER 보고 「리드에게 요청」 1 |
| 2 | `docs/spec/zed-reference.md` 301행(2.7절 끝) | "[출발점]은 4px의 배수, 모서리 4px, 테두리 1px다" → "[출발점]은 4px의 배수, 테두리 1px다. 모서리는 [요구]다: 상자의 모서리는 각지고 반경 치수가 없다(소유자 지시 2026-11-28, ux.md 9절, ADR 0046 링크)". 앞 문장과 글꼴 비례 문장은 그대로다 | ADR 0046 결정 1·4, 대체하는 기록 둘째 줄("[출발점] '모서리 4px'는 이 결정의 [요구]로 바뀌었다"). `ux.md` 1227행([요구]), 1229행([출발점] "간격은 4px의 배수, 테두리 1px"). 24행("모서리 반경은 공개 자료에 없다 … hbstudio가 정한다")은 지금도 맞아 두었다 |
| 3 | `docs/manual/README.md` 3행, 81행 | main `f2c5b15` → main `e95adb8`. 날짜 2026-11-28과 판 이름은 그대로다 | base `e95adb88…`(`scope.txt` 2행)이고 커밋 날짜는 2026-11-28이다. `f2c5b15..e95adb8`에는 UI-CORNER(토글 글이 적는 병합 뒤의 모양)와 DOC-TIDY·DOC-TIDY2(글만)가 든다. UI-CORNER 요청 4 |
| 4-a | `docs/adr/README.md` 92행(용어의 O1) | "…4단계의 꾸러미를 자르기 전까지 받는다(ADR 0030: … 처음에는 3단계 물결 4 전이었다, ADR 0024)" → DOC-TIDY의 O1 글 그대로(링크만 이 폴더에서 풀리게 `0030-…`, `0035-…`, `../spec/requirements.md#4-수용-체크리스트`). 옛 글의 처음 기한은 과거형으로 남겼다: "처음의 기한은 3단계 물결 4의 꾸러미를 자르기 전이었다(ADR 0024)" | 같은 O1 글이 설계 목차 46행, 설계 0장 7행, 요구 10행, 12장 36행, 15장 7행, lead.md 70행, setup.md 204행에 있다. 처음 기한: ADR 0023 20행과 ADR 0024 37행. 옮긴 기한: ADR 0030 결정 7(24행). 결정 기록 본문은 고치지 않았다 |
| 4-b | `docs/adr/README.md` 44행 둘레의 `legacy\` | **고칠 것이 없었다.** base의 45행은 이미 "…7단계 전에 두었던 `legacy\docs\adr\`는 `legacy\`와 함께 지웠다(ACC-7.1)"다 | DOC-TIDY2는 base `7da3cf4`에서 보았다. 그 뒤 base에 병합된 UI-CORNER(`6731a34`)가 5·44·71행을 고쳤다. `git show 7da3cf4f:docs/adr/README.md`에는 "`legacy\`는 7단계에서 지운다"가 있고 base에는 없다. 이 파일의 `legacy`는 5행과 45행뿐이고 둘 다 과거형이다 |
| 5-a | `docs/process/lead.md` 288행(11절) | "공개 안정 선언은 소유자의 실장비 검증 뒤다(7단계)" → "…검증 뒤다: 장비가 생긴 뒤, 실장비 확인표(ACC-7.3)와 탐침 보고 뒤에 한다(ACC-7.4. 처음에는 7단계였다. 7단계는 장비 없이 끝났고 선언은 아직 하지 않았다, ADR 0035의 결정 8)" | 요구 454행 ACC-7.3 "소유자 확인 필요(실장비 없음)", 455행 ACC-7.4 "소유자 확인 필요(탐침 보고와 실장비 확인 뒤)", QLT-10(282행). ADR 0035 26행(결정 8). 0016~0046에 공개 안정 선언(S7-PS)의 기록이 없다 |
| 5-b | lead.md 299행(동작 탐침의 때) | "첫 무장 전(4단계)" → "장비가 생긴 뒤, 실장비의 첫 무장 실행 전(처음에는 4단계였다. 4단계는 장비 없이 끝났고 ACC-4.4가 남았다)" | 요구 438행 ACC-4.4 "소유자 확인 필요(장비 없음)". HB-27. 꼴은 298행(DOC-TIDY2 7-5) |
| 5-c | lead.md 300행(실장비 확인표의 때) | "7단계" → "장비가 생긴 뒤(처음에는 7단계였다. 7단계는 장비 없이 끝났고 ACC-7.3이 남았다)" | 요구 454행 ACC-7.3. ADR 0035 결정 8 |
| 6-a | `quality-rules.md` 190행, HB-11의 마지막 문장 | "…코드 어댑터 팩은 3단계 `hbs pack test`가 받지 않는다(ADR 0032의 N)" → (a) "코드 어댑터(실행 드라이버)는 3단계 `hbs pack test`가 받지 않았다(ADR 0032의 N). 5단계 계약 34c(conformance.md의 「5단계 계약 34c · 허용한 실행 드라이버와 독립 메모리 상대」)가 그것을 들였다: `[[driver]]`에 `test_peer`를 선언하고 현재 팩의 허용 기록(`hbs pack enable`)이 있는 실행 드라이버를, 그 기록대로(인터프리터는 그 기록의 절대 경로) 띄워 같은 적합성 세션에서 시험한다". (c) "`test_peer`가 없는 실행 드라이버가 하나라도 있으면 아무것도 띄우지 않는다". (b) "그 코드가 적합성 세션에서 실제 포트에 닿지 않게 하는 것은 터널의 구조가 아니라 사람의 허용 기록이다. 팩은 사용자 권한으로 도는 임의의 코드이고 샌드박스가 없다(설계 4장, HB-26)". 앞의 읽기는 그대로다 | 기준 2 |
| 6-b | 같은 행의 확인 칸 | "…둘째 타입의 표면 시험(…). invoke 길을 `hbs_link`에 가두는 훑기(주도 세션, 호스팅 구현의 병합 때)" → "gate(계층): DR-4. 관문. gate(시험): `hbs_link` `src/conformance.rs` 머리의 `compile_fail` 문서 시험 둘(`TunnelCall`은 비공개라 `hbs_link` 밖에서 이름을 부를 수 없고, `ConformanceSession::open`은 전송 주소를 받지 않는다). `hbs_cli`의 `pack_commands` 시험(`test_peer`가 없는 실행 드라이버는 띄우지 않는다. 허용 기록이 없으면 띄우지 않고, 있으면 그 기록의 인터프리터로 띄운다). `device.invoke`를 짓는 길을 `hbs_link`에 가두는 훑기는 gate에 없다: `tools/policy/layers.json`의 규칙에도 `tools/`의 스크립트에도 그 훑기가 없다. 그 길을 지키는 것은 타입의 비공개와 위의 문서 시험이다" | 기준 2 |

HB-11 밖의 HB 규칙은 고치지 않았다.

### 기준 2: 목표 6의 새 글이 코드와 계약 34c에 맞는 근거

**(a) 3단계에는 받지 않았고 5단계 계약 34c가 들였다.**
- ADR 0032 114행(N): "코드 어댑터는 터널을 무시할 수 있으므로 3단계 `hbs pack test`가 받지 않는다(N OD-55)."
- `conformance.md` 9행: "코드 팩은 별도의 허용 없이는 실행하지 않는다(코드 팩은 5단계)."
- `conformance.md` 107~111행(34c)
  - 109행: `test_peer`가 상대·프레이밍·채널·기대값을 준다.
  - 111행: "선택한 팩 id·판·자리·현재 다이제스트의 허용 기록이 있어야 한다. 인터프리터는 그 기록의 절대 경로와 고정 인자를 사용한다. … 기준은 기술 파일 드라이버와 같다."
- `hbs_cli.md` 2006행: `CodePackUnsupported`는 "3단계의 갈래였다 … 지금 판에는 이 갈래가 없다". 2067행 「지금 판」 문단도 같다.
- 코드 `crates/hbs_cli/src/packs/testing.rs`
  - 176~177행: `DriverBody::Run`이면 `command_test::pinned_for_test`.
  - 178~243행: `test_peer`를 해석·검사하고, settings·target 스키마가 같아야 한다.
  - 244~251행: `command::launch(&files, Some(&entry), run)` → `c::DriverProgram::Executable(launch.args)`.
  - 545~547행: 기술 파일 드라이버와 같은 `ConformanceSession::open(..).and_then(run)`.
- `command_test.rs` 89~139행: 기록이 없으면 "실행 드라이버·코드 명령 적합성에는 현재 팩의 허용 기록이 필요함"(123~124행)이다.
- `command.rs`
  - 150~176행: `launch`가 `entry.interpreter`를 쓴다(155행). `Interpreter::pin`(164행).
  - 186~199행: 프로그램 길은 목록에 든 네이티브 exe만 띄운다.
  - 200~229행: Python 길의 argv는 `-X utf8 -u -B <목록의 .py>`다.

**(b) 실제 포트를 막는 것은 사람의 허용 기록이고, 샌드박스는 없다.**
- 세션이 주는 것은 터널뿐이다.
  - `crates/hbs_link/src/conformance.rs` 176~182행: `DriverProgram`의 갈래는 `Descriptor`와 `Executable(argv)`다. 주석: "No variant accepts a conformance transport address".
  - 183~194행: `ConformanceRequest`에도 주소가 없다.
- 실행 드라이버는 팩의 임의 코드라서, 터널을 쓰지 않고 스스로 포트를 여는 것은 세션의 구조로 막히지 않는다(ADR 0032 N의 전제). 남는 문은 `pinned_for_test`가 요구하는 허용 기록뿐이다.
- 설계 4장 `04-packs.md` 81행("팩은 사용자 권한으로 도는 임의의 코드다"), 16장 1465행("샌드박스 없이 사용자 권한으로 돈다"), HB-26(205행).
- 시험: `crates/hbs_cli/tests/pack_commands/external.rs`
  - 133행 `the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector`: 허용 전에는 `pack_test`가 오류이고 인터프리터 대역의 일지가 없다(198~199행). `pack_enable`로 허용한 뒤에는 그 대역이 `-X utf8 -u -B`와 팩 안 `adapter.py`의 절대 경로로 띄워진다(200행부터).
  - 20행의 시험은 코드 명령에서 같은 것을 본다(55~60행: 오류 "허용 기록", 일지 없음).

**(c) `test_peer`가 없는 실행 드라이버는 띄우지 않는다.**
- `testing.rs` 82~95행: 파일, 레지스트리, 저장소를 열기 전에 `Pack` 오류 "<드라이버>: 실행 드라이버의 독립 적합성 상대 선언 없음"을 낸다.
- 계약 `conformance.md` 109행, `hbs_cli.md` 2006, 2067행.
- 시험 `pack_commands/mod.rs` 175행 `bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`(`fixtures/s3/conformance/code_adapter`)
  - 두 언어의 `Pack` 오류(242~245행).
  - 저장소 없음(246행).
  - 실제 `hbs.exe`의 종료 2(260행).

**확인 칸.**
- `conformance.rs` 1~9행: `compile_fail` 둘(`use …::TunnelCall;`, `ConformanceSession::open(TransportAddress)`).
- 196~198행: `struct TunnelCall`은 비공개다. 짓는 곳은 `conformance/runner/calls.rs` 58~71행뿐이다. `grep TunnelCall crates/ --include=*.rs`는 `hbs_link/src/conformance*` 밖에서 아무것도 찾지 않는다.
- `tools/policy/layers.json`의 API 규칙(118~375행)은 pure, spawn, ffi, device, knowledge-files-digest, knowledge, control-mcp, machine-store-app, no-window-control, twins-no-descriptor-parsing, end-recorded-cli-only다. `device`는 통신 API를 `hbs_transport`에 가두는 규칙이다.
- `grep -rln "device::Invoke\|device\.invoke\|TunnelCall\|CheckedCall" tools/`: 없음.
- DR-4(`overview.md` 52행, `layers.json` 103행)는 그대로 두었다.

### 기준 3: 핵심 gate PASS

아래 「gate 출력」이다.

## 설계 결정과 이유

- **O1.** DOC-TIDY의 글을 그대로 써서 grep 하나로 같이 찾게 했다. 옛 글에만 있던 처음 기한은 과거형 한 문장으로 남겼고, 링크는 `docs/adr/`에서 풀리게 고쳤다.
- **lead.md의 "때".** 298행의 꼴을 따랐다. 이 셋을 옮긴 결정 기록은 없어서 남은 수용 항목(ACC-4.4, 7.3, 7.4)을 적고, 11절에 ADR 0035 결정 8을 붙였다.
- **"선언은 아직 하지 않았다".** ACC-7.4의 상태 칸과, 0016~0046에 선언 기록이 없는 것으로 확인했다.
- **HB-11의 허용 기록.** 필드를 늘어놓지 않고 "현재 팩의 허용 기록(`hbs pack enable`)"이라고만 적었다. 코드에 개발 중 허용 갈래가 있어서다(요청 2).
- **"그 기록대로(인터프리터는 그 기록의 절대 경로)".** 네이티브 exe 길(`RunSpec::Program`)에는 인터프리터가 없다. "그 기록의 인터프리터로"만 쓰면 그 길이 빠진다.
- **확인 칸.** 지금 있는 시험만 적었다. 훑기를 누구에게 맡기는 글은 쓰지 않았다(요청 1).
- **설명서.** 판 이름은 그대로 두고 해시만 바꿨다.

## gate 출력

커밋 `5e630e0`의 내용 그대로인 작업 트리에서 돌렸고, gate 뒤에는 커밋만 했다. 로그는 `D:\hbstudio-wt\n2\target\doc-fin-gate1.log`에 있다.

```text
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\DOC-FIN\scope.txt base=e95adb88d8749daabd88c74fe2a879da3e5a6a81; 6 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 6 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 842 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1539 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3301 files (3289 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 862 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_ui]; crate entries []; readers of changed files [hbs_shell (docs/spec/zed-reference.md), hbs_ui (docs/spec/zed-reference.md), hbs_view_settings (docs/architecture/quality-rules.md, docs/spec/zed-reference.md), hbs_workspace (docs/architecture/quality-rules.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1381 file(s) from 28 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 336 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gpui 크레이트 넷이 읽는 쪽으로 골라져서, N worktree `n2`에서 차가운 빌드로 돌았다.
- `hbs_link`는 골라지지 않아, 확인 칸이 적는 `compile_fail` 문서 시험은 이 gate가 돌리지 않았다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점: 없다.
- 범위 밖에서 찾은 것(고치지 않음):
  1. `docs/architecture/interfaces.md` 283행: "공개 안정 선언은 … 실장비 검증 뒤다(7단계)." lead.md의 옛 글과 같은 꼴이다.
  2. 설계 16장 463행과 `hbs_cli.md` 656행: 그 훑기가 아직 주도 세션의 할 일로 적혀 있다.
  3. `docs/adr/README.md` 18행(0023): 상태 칸에 기한을 0024·0030이 옮겼다는 대체 관계가 없다.
  4. `conformance.md` 111행은 "현재 다이제스트의 허용 기록"이라고 한다. 그런데 `command_test.rs` 107~117행은 개발 중 허용(`development_folder`, 프로젝트 자리이고 같은 폴더)이면 기록의 다이제스트를 견주지 않는다(`hbs_machine_store.md` 190행). 계약의 글이 이 갈래를 말하지 않는다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **그 훑기.** 도구 일(`tools/`)로 남길지, 16장 463행과 `hbs_cli.md` 656행을 닫을지 정해 달라.
2. **계약 34c의 허용 기록 글.** 개발 중 허용을 34c에 적을지, 코드가 그 갈래를 받지 않게 할지 정해 달라. HB-11은 어느 쪽이든 맞게 썼다.
3. **`interfaces.md` 283행**을 lead.md 288행처럼 맞출지 정해 달라.
4. **ADR 색인 0023 행의 상태 칸**에 기한을 옮긴 기록을 붙일지 정해 달라.
5. 이 보고를 `D:\hbstudio-wt\coord\packages\DOC-FIN\report.md`로 옮겨 달라. 하위 에이전트는 보고 파일 쓰기가 막혀 있다.

REPORT DOC-FIN 5e630e0c7e80b9db489772485e307ee02e27395b gate=PASS

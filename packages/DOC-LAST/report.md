# DOC-LAST 보고
- rev: 19 | package: DOC-LAST | status: done
- branch: pkg/DOC-LAST | commit: 9c2ff61651f1d846dfe83e5fbd7cd6d2ef50fea5 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

커밋 하나에 파일 20개를 고쳤다. 새 파일은 없다. 기준은 `scope.txt`의 `base` `7e4c32eb`이고, 커밋한 뒤 작업 트리는 깨끗하다. 코드와 시험은 고치지 않았다. 바꾼 주석은 목록 11의 둘뿐이다.

- **A. DOC-ALIGN으로 낡은 지도의 글(1~3).**
  - 기능 사양서 2절의 D1·D4에 "맞춤(main `7e4c32e`)"을 적었다. 절 머리에 그 꼴을 알리는 한 문장을 더했다. FS-DUT-9의 옛 설계 7장 글은 ADR 0047의 지금 글로 고쳤다.
  - `pure.md`의 `hbs_record` 주의 칸에서 "계약과 다르다"는 메모를 사실 한 줄로 바꿨다.
  - `app.md`의 `hbs_ui` 책임 칸을 설계 11장의 지금 줄로 바꿨다.
  - 이어받기 안내를 고쳤다.
    - 기준을 main `7e4c32e`로 올렸다(머리, 2절의 `git log`, 4.1의 명령).
    - 2.1 표에 물결 2의 줄을 더하고 "같은 때 도는 것"의 문장을 지웠다.
    - 3.4절에 「닫힘: DOC-LAST」의 뜻을 적었다. 「문서 정리 물결 2가 찾은 것」 표를 새로 넣었다: 열넷 가운데 닫힘 열, 열림 넷.
    - 「범용성 검토 뒤」 첫 줄의 ACC-7.5 메모와 「물결 1」 머리의 기준 문장을 고쳤다.
- **B. DOC-ALIGN이 남긴 글(4~10).**
  - 설계 16장의 「엔진과 안전」 행(장비 소유)과 UC-3.10에 「뒤에 바뀜」을 붙였다.
  - `hbs_rpc.md`의 부르는 자리를 제자리에서 고쳤다.
  - 설계 7장의 차례를 고쳤다.
  - `dependencies.md`의 `futures` 행에서 `hbs_driver_std`를 뺐다.
  - `hbs_view_bench.md`와 `hbstudio.md` 49.11.1에 「뒤에 바뀜」을 붙였다.
  - 뷰 계약 넷의 2절 골격에 빠진 공개 항목을 더했다.
  - `ux.md` 11절의 Tab 차례에 모르는 키의 목록을 더했다.
- **C. DOC-HAND가 남긴 것(11~13).**
  - `tools/cargo.ps1` 4·5행과 `tools/cargo.cmd` 5·6행의 주석에 `--all-features`를 붙였다.
  - 뿌리 README 두 파일의 256행에도 붙였다.
  - ACC-7.5 상태 칸의 "남은 경미"를 "닫힘(main `a124294`)"으로 적었다.

## 수용 기준별 근거

### 1. 항목마다 고친 자리와 확인한 코드

행 번호는 고친 뒤의 파일이다. 코드는 모두 기준 트리 `7e4c32eb`에서 다시 읽었다. 기준 트리는 `20eff48`에서 코드가 바뀌지 않았다(`git diff --stat 20eff48 7e4c32eb`에서 문서 밖은 `tools/README.md`와 `layers.json`의 `about` 한 줄뿐이다). 그래서 두 보고가 적은 코드의 사실이 그대로인지 함께 보았다.

| # | 고친 자리 | 확인한 코드의 자리 | 한 일 |
|---|---|---|---|
| 1 | `docs/spec/functional-spec.md`: 1410행(2절 머리의 한 문장), 1414행 D1, 1417행 D4, 403행 FS-DUT-9 | D1: `docs/spec/requirements.md` 139행 ENG-1이 열한 명령을 적는다. 그 명령은 `crates/hbs_cli/src/main.rs`의 `help`와 `command.rs`의 `parse_args`에 있다. D4: 260행 UI-9. `crates/hbs_view_welcome/src/lib.rs`의 `WelcomeAction::ALL`이 넷이다. FS-DUT-9: `crates/hbs_cli/src/bench/mod.rs`의 `before_lock`(112~181행)을 부르는 넷은 `execute.rs` 114행 `execute`, `interactive.rs` 179행 `connect`, `mod.rs` 327행 `probe`, `recovery.rs` 357행 `recover`다 | D1·D4는 행을 두고 "맞춤(main `7e4c32e`)"을 붙였다. 403행은 ADR 0047과 설계 7장의 지금 글로 고쳤다 |
| 2 | `docs/architecture/code-map/pure.md` 629행. `docs/architecture/code-map/app.md` 406행 | pure: `crates/hbs_record/Cargo.toml` 11행 `hbs_script.workspace = true`([dependencies]). `src/export.rs` 7행과 `src/lines.rs` 11행이 `hbs_script::parse`를 쓴다. 계약 `hbs_record.md` 5행의 머리가 같은 글이다. app: 설계 11장 35행. 키트의 타입은 DOC-ALIGN의 S2와 같다 | 메모를 사실로 바꿨다. 책임 칸은 11장의 줄을 그대로 옮겼다 |
| 3 | `docs/process/handover.md`: 3, 30~32, 53행(새 줄), 옛 52행(지움), 113, 150, 154, 163~181행(새 표), 191행 | 표의 닫힘 열은 이 표의 1~2, 4~13행과 같은 확인이다. 열림 넷: (a) `crates/hbs_view_steps/tests/`와 `crates/hbstudio/tests/`에서 `StepsFrame`의 `layer`를 읽는 시험이 없다. `crates/hbstudio/tests/stage3/views.rs` 235행이 읽는 것은 `CommandFrame`의 `layer`다. (b) `crates/hbs_shell/src/keymap.rs` 59~65행의 주석은 3+7+2+4=16을 세고 표는 `[..; 18]`이다. 나머지 주석의 자리는 `context.rs` 머리, `analysis.rs` 1054행, `documents.rs` 144행, `registry.rs` 426행, `hbs_link/src/session.rs` 323~327행이다. (c) `overview.md` 51행 DR-2, `layers.json` 67행 `hbstudio`(`layer: exe`, `gpui: all`). (d) 기존 표의 남은 것과 같다 | 기준을 올렸다. 물결 2 줄을 더하고 "같은 때 도는 것"을 지웠다. 표의 출처는 판정 파일 「DOC-SET 물결 2」의 행이다 |
| 4 | `docs/design/16-stages-3-to-7.md` 146행과 319행(UC-3.10의 새 줄). `docs/interfaces/hbs_rpc.md` 518행 | `hbs_rpc::end_recorded`를 부르는 제품 코드는 `crates/hbs_cli/src/machine.rs` 149행(`SystemProcesses::end`) 하나다. `OrphanRecovery::at_start`(433행)가 `inspect`로 그것을 부르고, `before_lock` 169행이 `at_start`를 부른다. 커밋: `before_lock`과 부르는 셋(`execute`, `probe`, `recover`)은 main `5e0d66c`가 들였다(`git show 5e0d66ce:crates/hbs_cli/src/bench/mod.rs`). `interactive.rs`의 `connect`가 부르게 된 것은 main `a216431`이다(`git log --first-parent -S`) | 16장은 이력의 글을 두고 「뒤에 바뀜」을 붙였다. `hbs_rpc.md`는 계약이라 제자리에서 고치고 ADR 0047을 링크했다 |
| 5 | `docs/design/07-engine.md` 106행 | `before_lock`의 차례: 123~134행 `bus_opens` 알림, 135~159행 `survivors` 알림, 160~168행 `suggest_safe`일 때 `hbs safe --bench <파일>` 제안, 169행 `OrphanRecovery::at_start`. `suggest_safe`는 `bus_opens`가 있거나 `Energize` 의도가 남으면 참이다 | 그 차례로 고쳤다. 제안은 코드의 글대로 `hbs safe --bench <파일>`이고 조건을 붙였다 |
| 6 | `docs/architecture/dependencies.md` 15행 | `crates/hbs_driver_std/Cargo.toml`에 `futures`가 없다. 드라이버 세 크레이트의 `.rs`와 매니페스트에도 없다. `futures`를 쓰는 열한 크레이트의 절을 매니페스트마다 보았다. `executor`를 켠 일반 의존은 `hbs_simhost`, `hbs_link`, `hbs_adapter` 셋이다. 이력: 그 의존은 `25df6b5`(S3-C0)가 넣고 `df6221c`(S3-CLN)가 뺐다. `hbs_simhost`의 `executor`는 `7b75130`(S1-C)부터다 | `hbs_driver_std`를 빼고 "뒤의 셋"을 "뒤의 둘"로 고쳤다. 뺀 커밋을 적었다 |
| 7 | `docs/interfaces/hbs_view_bench.md` 14행 | `crates/hbstudio/src/assembly_operate.rs` 652~660행 `impl Assembly`의 비공개 `fn bench_reason`. 부르는 곳은 같은 파일 619~623행과 `assembly_operate_run.rs` 154행이다. 그 함수가 다시 생긴 병합은 main `15fa57c`다(`-S"fn bench_reason"`) | 「뒤에 바뀜」. `hbstudio.md` 1151행과 같은 사실을 적었다 |
| 8 | `docs/interfaces/hbstudio.md` 302행 | `crates/hbstudio/src/commands_part4.rs` 64행 `COMMANDS_WAVE2: [(&str, hbs_ui::UiPhrase); 29]`. `0f3cc0bf^1`에서는 28이다. 29개는 앞 아홉, `COMMAND_FORMAT_DOCUMENT`, `COMMAND_NEW_TEST`, 벤치 아홉, 대화 둘, 결과 일곱이다 | 「뒤에 바뀜」(main `0f3cc0b`, 49.11.2) |
| 9 | `hbs_view_steps.md` 39~40행. `hbs_view_problems.md` 33행. `hbs_view_source.md` 77~79행(골격). `hbs_view_settings.md` 43~46행(골격) | steps: `src/view.rs` 71행 `pub rows: Arc<[hbs_ui::tree::TreeRowFrame]>`, 304행 `frame.rows = painted.rows.into()`, `hbs_ui/src/tree.rs` 151행 `TreeRowFrame`과 167행 `TreeFrame`. problems: `src/view.rs` 72행 `pub line_id: hbs_text::LineId`, `src/rows.rs` 120~134행(발견 범위의 시작 줄), 296~306행(행 id). source: `src/gutter.rs` 50행 `set_plan_position(&mut self, line: Option<LineId>, words: Option<hbs_schema::language::LocalizedText>, cx: &mut Context<Self>)`, 65행 `plan_position(&self) -> (Option<LineId>, Option<gpui::SharedString>)`(`impl SourceView`). settings: `src/items.rs` 46~60행, `#[derive(Clone, Copy, ..)]`, 필드 차례는 `key`, `category`, `control`, `label`, `english_label`, `english_note`, `note` | 코드의 시그니처와 필드 차례대로 적었다. settings는 비공개 필드 때문에 크레이트 밖에서 구조체 식으로 짓지 못한다는 사실을 주석에 적었다 |
| 10 | `docs/spec/ux.md` 1311행 | `crates/hbs_view_settings/src/view.rs` 90~101행의 차례 주석과 `TAB_UNKNOWN = 60`(가장 큰 값), 424행. 664행: 모르는 키가 있을 때만 목록을 그린다. 계약 `hbs_view_settings.md` 49.3의 4 | 차례의 끝에 "모르는 키의 목록(모르는 키가 있을 때)"을 더했다. 절 제목은 그대로다 |
| 11 | `tools/cargo.ps1` 4·5행. `tools/cargo.cmd` 5·6행 | 고치기 전의 두 꼴이 멈추는 것은 DOC-HAND가 돌려 확인했다(`crates/hbs_text/tests/hbs_text.rs`의 `compile_error!`). `cargo.ps1` 6행(`powershell ... -File tools\cargo.ps1 clippy -p hbs_text -- -D warnings`)은 `--all-targets`가 없어 시험 대상을 짓지 않는다. 돌려 보니 종료 0이다. 그래서 고치지 않았다 | 주석만 고쳤다. `.ps1`: ASCII, CR 0. `.cmd`: ASCII, CRLF 106/106, 홀로 LF 0(Python으로 바이트를 셌다) |
| 12 | `README.md` 256행, `README.ko.md` 256행 | 11과 같다 | 그 줄의 명령에만 `--all-features`를 붙였다. 두 파일이 같은 명령이다 |
| 13 | `docs/spec/requirements.md` 456행 ACC-7.5 | `crates/hbs_view_packs/src/lib.rs` 127행 `trust_shown`, 197~202행(언어가 바뀌면 그 줄을 다시 짓는다), 324행. 시험: `src/manager/tests.rs` 189행 `the_unreadable_trust_record_line_follows_the_language_at_once`. 둘 다 main `a124294`가 들였다(`-S`) | 그 몫만 "닫힘(main `a124294`)"으로 바꿨다. 상태 값 "자동 시험으로 확인(2026-11-25)"은 그대로다 |

고치지 않은 항목은 없다. 목록 안에서 고치지 않은 줄은 `cargo.ps1` 6행 하나다. 이유는 11에 있다.

### 2. 절 제목

- **방법.** 스크립트 `<세션 scratchpad>\DOC-LAST\check.py`(커밋하지 않음)를 썼다. 바뀐 Markdown 18개마다 `git show 7e4c32eb:<파일>`과 작업 트리의 `#`~`######` 머리 목록을 견준다. 코드 울타리 안의 줄은 뺀다.
- **결과.** 18개 파일 모두 목록이 같다. 바뀐 머리도 더한 머리도 0이다.
- **두고 간 것.** `handover.md`의 `## 2. 지금 상태 (main `72ad54d`)`는 제목에 옛 기준이 들어 있다. 판단 3에 따라 두었고, 그 절 첫 줄에 지금 기준과 그 까닭을 적었다. 이 앵커로 링크하는 문서는 없다(`grep -rn "handover.md#"`로 찾은 것은 `#34-경미한-후속-후보` 하나뿐이다).

### 3. 링크와 식별자

**링크.**
- 방법: 같은 스크립트로 바뀐 Markdown 18개의 링크를 모두 보았다.
  - 코드 울타리와 backtick 안의 것은 뺀다. 인라인 링크와 참조 정의를 모은다.
  - 대상 파일이 저장소 안에 있는지 본다.
  - `#` 앵커는 GitHub 규칙으로 대상 파일의 머리에서 지은 목록과 견준다. 규칙: 소문자로 바꾸고, 글자·숫자·결합 표시·공백·`-`·`_` 밖의 문자를 지우고, 공백을 `-`로 바꾸고, 겹치면 `-1`을 붙인다.
- 결과: 링크 1578개, 바깥 URL 28개(검사하지 않음), 깨진 것 0.

**식별자.**
- 더한 줄의 backtick 조각 173종을 보았다.
  - 경로꼴은 추적 파일이나 폴더인지, 또는 그런 경로의 끝인지 본다.
  - 7자리 이상의 16진은 `git rev-list --first-parent HEAD`에 있는지 본다.
  - 그 밖은 낱말마다 `crates/`, `tools/`, `fixtures/`, 뿌리 `Cargo.toml`의 낱말 집합에서 찾는다.
- 못 찾은 것은 셋이고 모두 뜻한 것이다:
  - 커밋 해시가 든 명령 둘: `git diff --stat 20eff48 7e4c32e`, `git log --first-parent 7e4c32eb`. 두 해시는 first-parent에 있다.
  - `hbstudio\station`: 고친 줄에 원래 있던 PC 저장 자리의 이름이다.
- 쓴 커밋 `5e0d66c`, `a216431`, `15fa57c`, `0f3cc0b`, `a124294`, `df6221c`, `65182af`, `7e4c32e`가 모두 `git log --first-parent 7e4c32eb`에 있다.
- 옛 어휘: gate의 `scans`가 통과했다.

### 4. 고친 명령을 돌린 출력

`.\ops\env.ps1` 뒤에 `.\tools\cargo.ps1 clippy -p hbs_text --all-targets --all-features '--' -D warnings`를 돌렸다. 출력의 끝:

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\n2
[tokens] slot-1 of 2 taken; free space 575.6 GB
> cargo clippy -j 2 -p hbs_text --all-targets --all-features -- -D warnings
    Checking hbs_text v0.1.0 (D:\hbstudio-wt\n2\crates\hbs_text)
    Checking proptest v1.12.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.22s
exit=0
```

고치지 않은 `cargo.ps1` 6행의 꼴(`powershell -NoProfile -ExecutionPolicy Bypass -File tools\cargo.ps1 clippy -p hbs_text -- -D warnings`)도 돌렸다. 끝은 `Finished ... in 1.03s`, `exit=0`이다.

### 5. 핵심 gate

PASS. 아래 "gate 출력"을 본다. gate는 커밋 전의 작업 트리에서 돌렸고, 그 뒤 아무것도 고치지 않고 그대로 커밋했다. gate는 바뀐 문서를 읽는 크레이트 열(`ux.md` 등)과 `hbs_bench`를 골라 시험했다.

## 설계 결정과 이유

1. **16장은 「뒤에 바뀜」이다.**
   - 그 계획은 2단계 끝(`27628b4`)에 3단계 코드보다 먼저 쓴 것이다. 쓴 때의 코드와 다르지 않았으므로 「바로잡음」이 아니다.
   - 코드가 장비를 잠그기 전으로 들인 것은 그 뒤(`5e0d66c`)이고, 설계가 좁혀진 것은 ADR 0047이다.
   - 표의 칸과 UC의 끝에 붙였다. 원래 글은 두었다.
2. **`hbs_rpc.md`는 제자리에서 고쳤다.** 지시대로 계약의 지금 글을 고쳤다. "OD-88 (c)"와 "하나다"(`end_recorded`를 부르는 제품 자리는 `machine.rs` 149행 하나)는 남겼다.
3. **설계 7장의 제안 글.** 코드가 제안하는 것은 `hbs safe --bench <파일>`이다. 그래서 「"안전 상태로"를 제안한다」를 그 명령으로 바꿨다. 둘이 같다는 말은 이름에서 추론하는 것이라 쓰지 않았다. 조건 "통전 가능성이 남았으면"은 코드의 `suggest_safe`와 ADR 0047의 글이다.
4. **기능 사양서 2절.** 행을 지우지 않고 「코드의 사실」 칸 끝에 「맞춤(main `7e4c32e`)」을 붙였다. 절 머리의 "어느 쪽도 고치지 않았다"는 그 문서를 쓴 때의 사실이라 두고, 「맞춤」의 꼴만 한 문장으로 알렸다.
5. **이어받기 안내의 새 표.** 원천은 판정 파일 「DOC-SET 물결 2」의 행이다. 판정이 "DOC-LAST"로 보낸 것은 닫힘 열로, "뒤"로 둔 것은 열림 넷으로 적었다. DOC-HAND 요청 5는 기존 표의 남은 것과 같아서 그 줄을 가리키게 했다. 판정에 없는 것은 표에 넣지 않고 아래 "남은 것"에 적었다.
6. **`cargo.cmd`의 바이트.** 처음에는 Git Bash의 `sed -i`로 고쳤는데, 그것이 CRLF를 LF로 바꿨다. 그래서 그 파일을 `git checkout -- tools/cargo.cmd`로 되돌렸다. 그다음 PowerShell에서 정확한 두 줄(`\r\n` 포함)을 바이트 그대로 바꿔 썼다. 결과는 위 11에 있다.
7. **settings 골격.** 비공개 필드를 코드의 차례대로 골격에 넣었다. 크레이트 밖에서 짓지 못한다는 사실과 항목을 얻는 길(`SETTINGS_ITEMS`, `settings_item`)은 주석에 적었다.

## gate 출력

```text
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 20 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2178 file(s) from 70 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 446 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

앞 단계의 요약: `Paths: 20 changed path(s) authorized`. `Scans: 3310 files (3298 text, 12 binary and not read, 0 unreadable); 14 banned terms; ...; stage-stub marker NotInThisStage found 0 time(s)`. 시험 결과 줄 37개 가운데 실패는 0이다. 전체 로그는 worktree의 `target\doc-last-gate.log`에 있다.

## 계약과 다른 점, 남은 것

목록 밖이라 고치지 않았다(판단 4).

1. **같은 뜻의 "다음 시작"과 "시작할 때"가 남은 곳.** ADR 0047의 결과가 이름 붙이지 않은 자리다. 모두 장비를 잠그기 전의 길(`before_lock`)을 말한다.
   - `docs/design/16-stages-3-to-7.md` 139행 「엔진과 안전 | 엔진의 job 확인」: "엔진은 시작할 때 … 확인한다". ADR 0047의 결정 1(Job 확인)과 같은 문장이다. DOC-ALIGN 보고가 가리킨 것은 146행이라 139행은 두었다.
   - `docs/interfaces/hbs_rpc.md`
     - 429행(계약 31 절 머리): "엔진은 시작할 때 … Job … 적고, 다음 시작은 자기가 남긴 고아 어댑터를 끝낸다"
     - 431행: "고아를 끝내는 자리는 `hbs_cli`의 다음 시작(계약 52)"
     - 492행: "부르는 자리(`hbs_cli`의 다음 시작)"
     - 572행: "다음 시작의 `end_recorded`도"
   - `docs/architecture/interfaces.md` 267행: "다음 시작(`hbs_cli`)이 기록된 고아의 …"
   - `docs/architecture/code-map/io.md` 46행: "`hbs_cli`의 다음 시작만"
   - `docs/interfaces/hbs_engine.md` 1381행: "다음 시작의 잔존 의도"
   - `docs/interfaces/hbs_machine_store.md` 94행: "다음 시작의 고아 종료는 …"
   - `docs/interfaces/hbs_testkit.md` 369행과 431행: "호스트의 다음 시작이 … `end_recorded`"
   - `docs/spec/requirements.md`
     - 111행 DUT-8: "비정상 종료 뒤의 다음 시작은 …"
     - 312행: "통전 기록부와 다음 시작의 알림, 고아 어댑터 정리"
   - `docs/adr/0021-engine-protects-the-dut.md` 54행에도 있다. 결정 기록이라 이력으로 본다.
2. **기능 사양서 3.1 표에 입구 파일이 빠짐.** `engine`, `pack enable`, `probe`, `safe` 행의 "구현 파일" 칸에 입구 `crates/hbs_cli/src/stage_three.rs`가 없다. DOC-HAND 보고의 "고치지 않은 것"에 있던 것이다. 판정 파일 「DOC-SET 물결 2」에 행이 없어서 이어받기 안내의 표에 넣지 않았다.
3. **이어받기 안내 2절의 제목.** `## 2. 지금 상태 (main `72ad54d`)`에 옛 기준이 남았다(수용 기준 2를 본다).
4. **「닫힘: DOC-LAST」.** 이어받기 안내의 표에 열한 곳이 있다: 새 표의 열 줄과 「범용성 검토 뒤」 첫 줄. 3.4절 머리에 그 꼴을 설명하는 문장도 하나 있다. 병합 커밋으로 바꾸는 것은 주도 세션의 몫이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. "남은 것" 1의 자리를 후속 후보로 둘지, 다음 문서 꾸러미에서 ADR 0047대로 맞출지 정해 달라. `hbs_rpc.md`와 `requirements.md`는 이 꾸러미의 `path` 안에 있었지만, 목록 밖이라 고치지 않았다.
2. 이어받기 안내 2절의 제목을 바꿀지 정해 달라. 링크하는 문서는 없다.
3. 병합한 뒤 이어받기 안내의 「닫힘: DOC-LAST」 열한 곳에 main 커밋을 적어 달라(`grep -n "닫힘: DOC-LAST" docs/process/handover.md`는 설명 문장까지 열두 줄을 보인다).
4. "남은 것" 2(기능 사양서 3.1 표의 `stage_three.rs`)를 후속 후보로 둘지 정해 달라.

REPORT DOC-LAST 9c2ff61651f1d846dfe83e5fbd7cd6d2ef50fea5 gate=PASS

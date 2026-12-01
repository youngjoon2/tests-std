# FU3-FIX-C 보고
- rev: 21 | package: FU3-FIX-C | status: done
- branch: pkg/FU3-FIX-C | commit: e5fe4473b659df80daaf008e971865c997466876 | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지 본문이다. 아래 사고는 주도 세션이 main의 `git status`와 `git diff HEAD`로 깨끗함을 확인했다(J90).

## 변경 요약

**먼저 사고 하나.** 시험 호출부를 고치는 중에 PowerShell에서 `[IO.File]::ReadAllText/WriteAllText`에 상대 경로를 줬다. .NET의 현재 폴더가 `D:\hbstudio`였다. 그래서 main 작업 트리의 파일 9개를 잠시 고쳐 썼다.
- 고쳐 쓴 파일: `crates/hbs_cli/tests/bench_run/interactive/*.rs` 8개, `crates/hbs_engine_client/tests/real/mod.rs`
- 바로 알아챘다. 차이가 전부 내 편집인 것을 확인하고 `git -C D:\hbstudio checkout -- <그 9개>`로 되돌렸다.
- 그 뒤 `git -C D:\hbstudio status --short`는 비어 있다. 같은 편집을 내 worktree에 절대 경로로 다시 했다.

결함마다:

- **A-F6 고침(코드를 글에 맞춤).**
  - 판단: 내부 실패로 끊긴 실행에도 「끊긴 실행의 4」가 맞다(J73·J76).
  - 까닭: 엔진은 그 실행의 `run.finished`를 기다리지 않고 끝난다. 그래서 끝 상태와 기록을 엔진이 확인하지 않았다. 시뮬레이션 실행이면 프로세스가 끝나면서 기록이 미완으로 남는다. 미완 기록은 4이고, 4는 다른 코드보다 먼저다(설계 7장). 그러니 2는 그 사실을 가린다.
  - 코드(`crates/hbs_cli/src/engine_control.rs`):
    - `Ending`에 `running`과 `turn()`을 더했다. `serving`은 루프의 차례마다 처음에 `ending.turn(active.is_some())`를 부른다.
    - `failed()`는 `running`이면 4다.
    - 제어 상실이 끊은 실행은 앞처럼 접힌 코드를 읽는다. 열린 벤치만 쥔 내부 실패는 2다(J75 그대로).
  - 글(`hbs_cli.md`): 22.4 표의 engine 4 칸, 22.5 머리 문장(두 경계를 나눠 적음), 표의 「엔진 내부의 실패」 줄, 「바뀜」 뒤의 「뒤에 바뀜」과 시험 목록.
  - 시험:
    - `ending_tests::an_internal_failure_ends_by_the_same_judgment_and_4_comes_first`에 차례의 경우를 더했다.
    - 새 프로세스 시험 `src/engine_control/serve_tests.rs`의 `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`
  - 변이: 차례 표시를 빼면(고치기 전 코드) `left: Some(2) / right: Some(4)`로 실패.
- **A-F7 고침.** `packs/command_test.rs`의 `arguments_refused`: 엔진의 글이 없으면 `callback arguments refused (<kind>)` / `콜백 인자를 거부했다(<kind>)`다. 콜론 뒤가 비지 않는다.
  - 시험: `a_refusal_of_callback_arguments_shows_its_text_only_when_it_has_one`
  - 변이(앞의 `unwrap_or_default`)에서 실패.
- **C-F1 고침.** `tests/stage_options`의 `image_override_hash_is_recorded_and_a_profile_pin_still_refuses_it`가 이제 `support::supervised`로 감독된 작업자에서, 그 사례 폴더 안에서 돈다.
  - 같은 꼴을 찾아 같이 고쳤다: `tests/bench_run`의 `a_simulation_run_records_the_trusted_state_of_its_packs`(감독 없이 실제 `hbs-sim.exe`를 띄우고 있었다).
  - 나머지 미감독 시험을 훑었다. 모두 띄우기 전에 거부되거나 도우미였다.
- **C-F3 고침(자체 시험).** `tools/test-gate.ps1`에 `Test-ThirdPartyTreeCases`를 더했다.
  - 바탕: app 폴더 배치에 문제가 없는 gate fixture다. 구성원 `hbstudio`·`hbs_cli`가 실행 파일 여섯을 짓고, 배치가 읽는 소스 줄과 두 스크립트, 고지문이 있다.
  - `third-party-in-the-core-gate`: 실제 gate core가 PASS하고, `[gate] App folder:` 줄과 `[gate] Third-party licenses: … [hbs_cli, hbstudio] …` 줄을 낸다.
  - `third-party-file-more-in-the-core-gate`: 폴더에 파일 하나를 더하면 `FAIL [layers]`이고 그 파일을 말한다.
  - 변이: 2641행(`$errors += … "third-party: $_"`)과 줄 출력을 빼면 두 사례가 실패한다(`[test-gate] FAIL (4 passed, 2 failed)`).
- **C-F4 고침(자체 시험).** 같은 fixture 트리에서 `tools\third-party.ps1`를 통째로 돌린다.
  - `third-party-script-writes-the-folder`: 낡은 글 위에 `README.md` 하나만 쓴다. 그 README가 뿌리 `hbs_cli, hbstudio`를 말하고, 끝 줄은 `OK: 1 file(s) written, 1 removed`다.
  - `third-party-script-stops-on-a-problem`: 연결되지 않은 패키지를 부르는 `borrowed`가 있으면 `FAILED: 2 problem(s) …; third-party\ was not changed.`이고 목록이 그대로다.
  - `third-party-script-stops-on-the-layout`: 배치에 문제가 있으면 `FAILED: the app folder's layout has N problem(s) …`이고 목록이 그대로다.
  - `third-party-script-takes-the-roots-and-the-members`: 작업공간 밖의 경로 패키지가 `hbs` 빈을 짓고, 실행 파일이 없는 구성원만 그것을 쓴다. 이때 0 written / 0 removed다.
  - 변이 넷(154행 멈춤 빼기, 배치 멈춤 빼기, 뿌리를 모든 구성원으로, 구성원을 모든 패키지로)에서 각 사례가 실패한다.
- **C-F5 고침.** `tests/control`의 `lost_control`에서 heartbeat 사례도 시뮬레이터의 준비 줄까지 임대를 지킨다(`keeps = !immediate`). 그 뒤에는 보내지 않는다.
- **C-F6 고침.** `hbs_engine_client` `tests/real`의 `begin_cycle_debug`가 DebugStart의 답을 `Lease::answered`로 기다리고, 그 임대를 세 시험에 넘긴다.
- **C-F7 고침(입력을 다시 설계).**
  - 처음에는 요청마다 심장박동을 끼웠다. 그러자 엔진의 받기 큐(16개, `hbs_rpc::EVENT_CAPACITY`)가 먼저 넘쳤다(`protocol_fault`).
  - 새 입력: 첫 요청은 모르는 메서드(엔진이 요청 바이트를 그대로 답해 쓰는 쪽이 파이프에서 멈춤), 그 뒤 요청은 `engine.shutdown`(실행을 쥔 동안 `busy`로 거부, 작은 답이 보내기 큐를 채워 `output_failed`), 요청마다 심장박동.
  - 결과: 6회 연속 통과, 동시 4개 실행 모두 통과.
- **C-F8 고침.** `Client::journal_line(path, awaited, matches)`가 기다리는 줄의 이름을 받는다. 한도는 `JOURNAL_WAIT = support::PROGRAM.case`(60 s)로 감독기의 120 s보다 먼저 이름을 붙여 실패한다. 호출부 13곳에 이름을 줬다.
- **C-F9 고침.** `serve`를 지나는 시험 둘을 더했다: 위 `serve_tests`(내부 실패면 4), `tests/bb_fn`의 `a_protocol_mismatch_ends_the_engine_with_2_and_answers_nothing_more`(실제 `hbs.exe engine`). 변이(725행·887행을 빼면) 각각 `Some(0)`으로 실패.
- **C-F10 고침.** `completion_failed`가 두 언어를 각자 짓는다. `tests/pack_commands/external.rs`의 두 언어 시험이 `… failed · command completion: …` / `… failed · 명령의 끝: …`을 본다. 변이(앞의 `{e:?}`)에서 실패.
- **C-F23 고침.** `hbs_driver_std` `load.rs`의 시험 값을 모두 손으로 만든다. 파서는 부르지 않는다. 나열 파일의 글은 새 도우미 `syntax`가 짓는다. 변이(자리 생략)에서 실패.

## 수용 기준별 근거
1. **고침과 시험.** 결정적 결함(A-F6, A-F7, C-F3, C-F4, C-F8, C-F9, C-F10, C-F23)은 고치기 전 꼴이나 리뷰가 든 변이로 시험이 실패하는 출력을 붙였다. 부하 경합(C-F5, C-F6, C-F7)은 사건이 판정을 정하도록 바꿨고, C-F7은 측정이 근거다.
2. **제품 기한과 상수는 그대로다(J78).** `HEARTBEAT_LIMIT`, 적합성 `LIMIT`, `EVENT_CAPACITY`는 안 바꿨다. 바꾼 제품 코드는 `Ending`의 판단, 콜백 거부와 명령 끝의 글, 드라이버의 글 도우미뿐이다. `JOURNAL_WAIT`는 시험 상수다.
3. **핵심 gate PASS.** `tools\test-gate.ps1`의 첫 실행은 440/441이었다(실패는 흔들리는 `tokens-vanishing-slot-file-is-busy`, 이 꾸러미가 고치지 않은 토큰 스크립트). 두 번째 전체 실행은 `[test-gate] PASS (441 passed, 0 failed)`. 새 사례 6개는 두 실행 모두 통과했다.

## 설계 결정과 이유
- **차례 표시를 루프 머리에 둠.** `serving`의 `?` 실패는 모두 한 차례 안에서 난다. 차례가 시작될 때 실행을 쥐었는지가 「그 실패가 실행을 끊었는가」다.
- **serve 시험의 방식.** lib 시험 실행 파일이 자신을 엔진 프로세스로 띄운다(`rehearsal`의 `control_entry`와 같은 방식). `engine_with`에 순서를 어기는 작업자를 준다.
- **C-F7의 새 입력.** 판정을 정하는 것을 「보내기 큐가 참」 하나로 남겼다.
- **C-F23의 도우미.** `hbs_text::ByteRange`는 `hbs_driver_std`의 의존성에 없어 자리를 숫자 쌍으로 받는 `syntax`를 두었다.
- **C-F3/C-F4의 fixture.** 배치가 읽는 소스 줄은 구성원이 아닌 폴더에 둔 글이다. gate는 그 줄을 읽기만 한다.
- 새 프로세스 시험의 손 JSON은 wire 코덱과 손 견본에서 만든다(scans 단계가 wire 키 리터럴을 거부한다).

## gate 출력
```
[gate] Selection: owners of changed files [hbs_cli, hbs_driver_std, hbs_engine_client]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1576 file(s) from 32 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 594 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```
`hbs_cli` 통합 시험은 `458 passed; 0 failed`(198 s). `tools\test-gate.ps1`의 마지막 줄은 `[test-gate] PASS (441 passed, 0 failed)`.

## 계약과 다른 점, 남은 것
- **C-F7.** 받기 큐 16개와 엔진 속도의 관계는 원리상 남는다. 끝까지 사건으로만 정하려면 stdout을 읽지 않은 채 입력을 나눠 쓰는 testkit API가 필요하다(`hbs_testkit`은 범위 밖).
- **C-F4의 `--all-features`.** 기능이 없는 fixture에서는 그 효과를 관찰할 수 없다.
- **C-F23.** `unlisted`가 자리를 `syntax`에 넘기는 한 줄은 시험이 직접 보지 않는다(`hbs_driver_std.md`에 적음).
- `tokens-vanishing-slot-file-is-busy`가 흔들린다. 이 꾸러미 밖이다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/manual/README.md` 「hbs engine」 종료 코드 4 항목(약 4920행): 엔진 안의 실패가 실행을 끊으면 그 끝을 읽지 않으므로 4다.
- `docs/spec/functional-spec.md`: engine 행(약 1436행)의 4 칸에 「내부 실패가 끊은 실행(A-F6)」, 641행 「규칙과 한계」에 같은 사실.
- `docs/architecture/runtime.md` 74행: 4의 조건을 「제어 상실이 끊은 실행의 접힌 코드 4, 내부 실패가 끊은 실행(끝을 읽지 않음), 내부 실패의 오류 코드 4」로.
- `docs/architecture/code-map/io.md`: 756행 `engine_control.rs`(`Ending::turn`, 새 파일 `src/engine_control/serve_tests.rs`), 817행 심장박동 시험 목록(control의 heartbeat 사례, unread pipe 시험의 busy shutdown 입력, `Client::journal_line`의 이름과 `JOURNAL_WAIT`).
- `docs/architecture/code-map/README.md` 174행: 끝 코드 판단에 「차례의 실행」.
- `docs/process/handover.md` 3.4절 엔진 끝 코드 줄: 닫힘에 FU3-FIX-C(A-F6). C-F7의 남은 원리(받기 큐 16과 testkit API)는 알려진 한계로.

## 리드에게 요청
- 위의 main 작업 트리 사고를 확인해 주기 바란다(주도 세션이 확인했다).
- 선택 사항: `hbs_driver_std`에 dev 의존 `hbs_text`를 허락하면 자리 있는 `NotToml`도 손으로 시험할 수 있다(`Cargo.toml`, 계약 변경).
- 흔들리는 자체 시험 `tokens-vanishing-slot-file-is-busy`를 후속 후보로 올린다.

REPORT FU3-FIX-C e5fe4473b659df80daaf008e971865c997466876 gate=PASS

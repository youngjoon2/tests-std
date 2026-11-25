# FX-NEWPRJ 보고
- rev: 16 | package: FX-NEWPRJ | status: done
- branch: pkg/FX-NEWPRJ | commit: 1c8d91b5910f1b176eb52a29e9f0b6ca68990772 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**F1 고침.** 팔레트에 `프로젝트: 새 프로젝트` / `Project: New project`(id `hbstudio.project.new_project`)를 더했다.

- **같은 길.** 이 명령은 환영 쪽 단추와 같은 `welcome_action(WelcomeAction::NewProject)`를 부른다. 같은 확인, 같은 시스템 폴더 창, 같은 대화상자 `hbstudio.new_project`다. 그래서 환영 쪽을 닫았거나 프로젝트를 연 뒤에도 마법사에 닿는다.
- **꺼지는 때.** 벤치가 연결되었거나 끝나지 않은 실행이 있으면 `쓸 수 없음(벤치 연결 또는 실행 중)`으로 꺼진다. 같은 상태에서 환영 쪽 단추가 꺼진 모양으로 그려지는 이유와 같다.
- **id는 한 자리.** 표는 조립 자신의 것으로 `assembly_commands.rs`의 `pub(super) mod newprj`에 있다(FX-RES·FX-PRJ의 표처럼 `lib.rs`에서 내보내지 않는다). 등록 차례는 FX-PRJ의 명령 다음이다. 팔레트 가용성 검사(`assembly_register.rs`의 `new_project_availability`)는 표의 상수를 부른다.
- **줄 수 시험.** `tests/scenario/commands.rs`가 이 명령을 센다(`+ 1`). 이번에 범위에 더해진 파일이다.
- **새 시험.**
  - `hbstudio`의 `fx_newprj::palette::the_palettes_new_project_opens_the_wizard_and_is_off_while_a_bench_is_connected`: 팔레트로 돌리면 폴더 창이 뜨고, 폴더를 고르기 전에는 마법사가 없다. 고르면 그 폴더가 칸에 든 대화상자가 열리고, Escape로 닫힌다. 벤치를 연결하면 `run_command`가 `Unavailable(벤치 연결 또는 실행 중)`을 돌려주고, 환영 쪽 단추도 같은 이유로 꺼진 모양이다.
  - `fx_newprj::palette::the_new_project_commands_id_is_written_once`: id 글자가 제품 소스에서 `assembly_commands.rs`에만 한 번 있고, 가용성 검사가 표의 상수를 부르는지 본다.
- **변이.** 가용성 검사를 끄면 첫 시험이 실패한다(`left: Ok(())`). 직접 돌려 확인했다.
- **고치기 전 코드.** 명령이 없어서 팔레트의 제목을 돌려도 폴더 창이 뜨지 않고(`did_prompt_for_paths`가 거짓), id 시험도 실패한다(소스에 그 글자가 없다).

바꾼 파일:
- `crates/hbstudio/src/assembly_commands.rs`: `newprj` 표, `command_titles`에 이음, `run_command_id`의 처리
- `crates/hbstudio/src/assembly_register.rs`: `new_project_availability`
- `crates/hbstudio/tests/scenario/commands.rs`: `+ 1`
- 새 파일 `crates/hbstudio/tests/fx_newprj/palette.rs`
- `tests/fx_newprj/mod.rs`(`mod palette;`, 모듈 설명), `tests/fx_newprj/steps.rs`(`launch`, `connect`를 `pub(super)`로)
- 계약 문서:
  - `docs/interfaces/hbstudio.md` 49.22.1의 「팔레트」 항목(요청이라 적던 것을 동작으로 바꿈)과 시험 목록
  - `hbs_view_welcome.md` 38.4.1에 팔레트 한 줄
  - `hbs_view_dut.md` 38.3.1의 "환영 쪽과 팔레트"

첫 회차의 나머지(마법사, 짓기와 쓰기, 손 기준, 환영 쪽 단추)는 그대로다. 판정에서 받은 결정 2·4·7과 `.editorconfig`도 그대로 두었다.

## 수용 기준별 근거
- **지시 목표 1 「환영 쪽과 팔레트의 새 프로젝트」.** 환영 쪽은 첫 회차의 `fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation`, 팔레트는 이번의 `fx_newprj::palette::the_palettes_new_project_opens_the_wizard_and_is_off_while_a_bench_is_connected`가 본다.
- **수용 기준 1~3.** 첫 회차의 시험이 그대로 통과한다: `fx_newprj`의 세 시험, `hbs_workspace`의 `tests/new_project` 다섯과 `place.rs` 단위 시험 둘.
- **수용 기준 4.** 새 라벨 `Project: New project` / `프로젝트: 새 프로젝트`는 두 언어의 짝이다. 이유 `bench connected or run in progress` / `벤치 연결 또는 실행 중`은 환영 쪽의 기존 짝을 그대로 썼다. 새 상태 낱말은 없다. `surface::one_language`가 통과했다.
- **핵심 gate.** 아래 출력의 PASS다.

## 설계 결정과 이유
1. **명령이 부르는 것.** 환영 쪽의 `welcome_action`을 그대로 부르게 했다. 확인, 폴더 창, 대화상자, 만든 뒤 열기가 한 길이라 팔레트와 단추가 어긋날 자리가 없다.
2. **가용성.** `Assembly::welcome_busy`와 같은 두 사실(벤치 연결, 끝나지 않은 실행)을 모델 스냅샷에서 읽는다. 가용성 검사는 조립을 빌리지 않고 모델만 읽는 꼴이라 함수를 따로 두었다. 이유 글은 환영 쪽 단추의 짝과 같다.
3. **표의 자리.** 범위에 새 소스 파일이 없어서 `assembly_commands.rs` 안의 모듈로 두었다. FX-CLEAN의 규칙대로 id는 이 한 곳에 있다.

## gate 출력
```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\FX-NEWPRJ\scope.txt base=e8c02317580f2ed29689d1cba09301dc64a8a903; 28 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 28 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 789 file(s) outside tests/ and src/fixtures/
[gate] Selection: owners of changed files [hbs_view_dut, hbs_view_welcome, hbs_workspace, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_workspace (fixtures/s9/new_project/.editorconfig, fixtures/s9/new_project/.gitignore, fixtures/s9/new_project/board.dut.toml, fixtures/s9/new_project/board.sim.toml, fixtures/s9/new_project/hbstudio.toml, fixtures/s9/new_project/start.hbt), hbstudio (docs/interfaces/hbstudio.md, fixtures/s9/new_project/.editorconfig, fixtures/s9/new_project/.gitignore, fixtures/s9/new_project/board.dut.toml, fixtures/s9/new_project/board.sim.toml, fixtures/s9/new_project/hbstudio.toml, fixtures/s9/new_project/start.hbt)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
gate는 커밋 `1c8d91b5`와 같은 트리에서 돌렸고, 그 뒤에 바뀐 것은 없다. 전체 출력은 `D:\hbstudio-wt\g1\target\fxnewprj\gate-r2.txt`에 있다.

## 계약과 다른 점, 남은 것
- 계약과 다른 점은 없다. 첫 회차의 남은 것 가운데 팔레트 명령은 이번에 닫았다.
- 설명서와 `ux.md` 2.1의 환영 쪽 행은 판정대로 문서 2차의 몫이다.
- **소유자 확인 필요:** 첫 회차의 목록(마법사 대화상자의 크기와 칸 배치, 콤보박스 목록, 확인 단계 줄의 잘림, 환영 쪽 넷째 단추, 실제 한글 입력기)에 팔레트의 `프로젝트: 새 프로젝트` 줄 하나를 더한다. 꺼진 때의 모양과 이유 글을 봐 달라.

## 의존성과 lock 변경
없음.

## 리드에게 요청
없음.

REPORT FX-NEWPRJ 1c8d91b5910f1b176eb52a29e9f0b6ca68990772 gate=PASS

# FX-NEWPRJ 보고
- rev: 16 | package: FX-NEWPRJ | status: done
- branch: pkg/FX-NEWPRJ | commit: 6da8ca03d459141c8c6e0e475e29fe0c364128b8 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일:

- **FR-GAP-3 고침. 팔레트 명령만 요청으로 남김.**
  - 환영 쪽에 넷째 동작 「새 프로젝트」를 더했다. 시스템 폴더 창 뒤에 새 프로젝트 마법사(대화상자 `hbstudio.new_project`)가 열린다.
  - 마법사는 다섯 단계다: 폴더와 프로젝트 이름 → DUT 프로필 → 역할 → 한계 → 확인과 만들기.
  - [만들기]는 `<폴더>\<이름>`(없거나 빈 폴더)에 여섯 파일을 쓴다:
    - `hbstudio.toml`
    - `<dut>.dut.toml`
    - `<dut>.sim.toml`(규칙 없는 모델)
    - `start.hbt`(시작 테스트)
    - `.gitignore`, `.editorconfig`
  - 벤치 파일은 쓰지 않는다.
  - 만든 프로젝트는 곧바로 열린다: 폴더, 그 DUT 프로필과 대상 시뮬레이션, 시작 테스트 탭.
  - 시험:
    - `hbstudio`: `fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation`, `fx_newprj::steps::each_step_refuses_what_the_declarations_do_not_hold_and_writes_nothing`, `fx_newprj::steps::under_a_bench_connection_the_new_project_is_not_opened`
    - `hbs_workspace`의 `tests/new_project`: `the_new_project_is_the_hand_reference`, `the_types_offered_are_the_registrys_with_why_one_cannot_be_chosen`, `the_start_test_sends_each_role_to_its_declared_safe_state`, `the_writer_refuses_what_the_declarations_do_not_hold`, `the_place_is_an_absent_or_empty_folder`
    - `hbs_workspace`의 `src/new_project/place.rs` 단위 시험 둘: `a_failed_write_leaves_nothing_and_the_same_place_works_again`, `a_failed_write_into_an_empty_folder_keeps_the_folder`
  - 고치기 전 코드: 새 프로젝트의 길과 그 표면(`NewProjectWizard`, `NewProject`, `WelcomeAction::NewProject`)이 없어 이 시험들이 컴파일되지 않는다.
  - 변이(직접 돌려서 실패를 확인함):
    - 짓기가 한계 종류를 타입 선언에 대지 않음 → `the_writer_refuses_…`가 실패한다. `torque` 초안이 그 한계를 말없이 뺀 채 지어진다.
    - 자리가 비지 않은 폴더를 받음 → `the_place_is_an_absent_or_empty_folder`가 실패한다(`held`를 받음).
    - 마법사 [역할 추가]가 기본 위치 없는 타입의 안전 위치를 묻지 않음 → `each_step_refuses_…`가 실패한다(`역할 ign 추가함`).
  - **팔레트의 「새 프로젝트」는 넣지 않았다(요청 1).**
    - 명령을 하나 더하면 범위 밖의 `crates/hbstudio/tests/scenario/commands.rs`가 깨진다. 그 시험(`the_part2_commands_and_part1_are_every_registered_command`)이 팔레트의 줄 수를 센다.
    - 실제로 더해서 돌려 확인했다: `left: Some(80)`, `right: Some(79)`.
    - 그 코드는 뺐다.

바꾼 파일:
- `crates/hbs_workspace/src/new_project.rs`, `src/new_project/place.rs`, `src/new_project/start_test.rs`(새 파일), `src/lib.rs`(모듈과 내보내기)
- `crates/hbs_workspace/tests/new_project/mod.rs`(새 파일), `tests/hbs_workspace.rs`(`mod new_project;`)
- `crates/hbs_view_dut/src/new_project.rs`(새 파일), `src/lib.rs`
- `crates/hbs_view_welcome/src/lib.rs`(`WelcomeAction::NewProject`, `ALL`은 넷)
- `crates/hbstudio/src/assembly_welcome.rs`(폴더 창, 대화상자, 만든 뒤 열기)
- `crates/hbstudio/tests/fx_newprj/mod.rs`, `steps.rs`(새 파일)
- `crates/hbstudio/tests/hbstudio.rs`: `mod fx_newprj;`를 `mod fx_auth;` 바로 앞에 두었다. rustfmt가 차례를 바꾸지 않게 빈 줄로 묶음을 나눴다.
- 새 손 기준 `fixtures/s9/new_project/` 여섯 파일
- `fixtures/README.md`: 그 행을 더했다. 기존 행은 바꾸지 않았다.
- 계약 문서. 모두 걸린 절의 하위 절이고 파일 끝이 아니다.
  - `hbs_workspace.md`: 27.3.1 뒤에 「27.3.2 장비 없이 시작하는 새 프로젝트」
  - `hbs_view_dut.md`: 「38.3.1 새 프로젝트 마법사」
  - `hbs_view_welcome.md`: 「38.4.1 새 프로젝트」
  - `hbstudio.md`: 「49.22.1 새 프로젝트」

## 수용 기준별 근거

1. **창 없는 gpui 시험이 흐름을 끝까지 돈다.** 시험은 `fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation`이다.
   - 환영 쪽 `NewProject` → 폴더 창에 빈 스크래치 폴더를 답한다 → `dialog hbstudio.new_project`가 열리고 폴더 칸에 그 경로가 있다.
   - 프로젝트 `newboard`, 프로필 `board`.
   - 역할 `main`·`aux`는 레지스트리의 `supply@1` 하나로 고른다. `main`의 타입은 `supply`를 쳐서 열린 목록에서 Down·Enter로 고른다.
   - 한계 하나: `main`의 `voltage`, `9 V` .. `16 V`.
   - 단추는 모두 선택자 `new-project-*-label`로 클릭한다.
   - [만들기] 전에는 폴더가 비어 있다.
   - [만들기] 뒤에는 여섯 파일이 손 기준과 바이트로 같고, 폴더에는 `newboard`만 있다.
   - 대화상자가 닫히고 프로젝트가 열린다: 프로젝트 뿌리, 문맥의 DUT `board.dut.toml`과 `Target::Simulation`, `start.hbt` 문서.
   - `hbs_workspace`의 `the_new_project_is_the_hand_reference`가 짓기의 차례와 쓰기를 같은 손 기준에 댄다.
2. **실제 `hbs.exe check`와 앱의 시뮬레이션 실행.** 같은 시험이 감독기 아래에서 본다.
   - `hbs.exe check start.hbt --dut board.dut.toml`(`run_bounded`): 종료 0, stdout 빔, stderr에 `error[` 없음.
   - 앱 실행(F4 → 범위 「파일」 → [실행]):
     - 끝 원인 `Finished`, 기록 대상 `simulated`
     - `Safe state`가 `pass`
     - 판정 줄 둘(역할마다 하나), 원천은 모두 `simulated`
     - 세션 종료 코드 0
   - 손으로도 돌렸다: worktree의 `target\`에 임시 설치를 두고 돌린 뒤 지웠다. `check` 종료 0, `run --simulated` 종료 0, `Passed: Safe state`.
3. **비어 있지 않은 폴더, 선언 밖 타입, 선언 밖 한계 종류, 이름 형식이 그 단계에서 이유와 함께 거부된다.** 시험은 `steps::each_step_refuses_what_the_declarations_do_not_hold_and_writes_nothing`이다. 거부마다 단계가 그대로이고, 폴더에는 처음의 `held\notes.txt`만 있다.
   - 폴더와 이름:
     - `폴더 · 쓸 수 없음(폴더가 비어 있지 않음 · …\held)`
     - `프로젝트 이름 · 쓸 수 없음(이름 형식: 글자, 숫자, _이고 숫자로 시작하지 않음)`
     - `폴더 · 쓸 수 없음(절대 폴더 경로 필요)`
     - `DUT 프로필 이름 · 쓸 수 없음(이름 형식: …)`
   - 타입:
     - `장비 타입 · 쓸 수 없음(레지스트리가 선언한 타입이 아님)`
     - `raw@1`은 목록에서 이유와 함께 꺼져 있고, 적으면 `장비 타입 · 쓸 수 없음(시뮬레이션 쌍둥이 없음(타입이 twin = "none"을 선언함))`이다.
   - 안전 위치:
     - `안전 위치 · 쓸 수 없음(안전 위치 필요: 타입에 기본 위치가 없음)`
     - `… 타입이 선언하지 않은 안전 위치 half`
   - debugger 기본 `leave`만 있는 초안: `시작 테스트가 확인할 안전 상태가 있는 역할이 없음`
   - 한계:
     - `한계 종류 · 쓸 수 없음(타입이 선언하지 않은 한계 종류 torque)`
     - `한계의 역할 · 쓸 수 없음(추가한 역할이 아님)`
     - `최대값과 단위 · 쓸 수 없음(값과 단위 필요)`
     - `16 Q`는 `board.dut.toml · <복호기의 글>`
   - 목록:
     - 타입 여섯
     - relay `open`·`closed`
     - debugger `leave`(세부 `기본`)·`halt`·`disconnect`
     - 한계의 역할 `probe`·`main`
     - `main`의 종류 `voltage`·`current`
   - 뒤 단계 단추는 `쓸 수 없음(앞 단계를 먼저 마쳐야 함)`이다. 앞으로 돌아가도 글과 역할이 남는다. Escape는 닫고 아무것도 쓰지 않는다.
   - 모델 쪽 거부 열 가지와 자리의 거부는 `the_writer_refuses_…`와 `the_place_is_an_absent_or_empty_folder`가 본다.
     - 자리의 거부: 상대 경로, 이름 넷, 없는 폴더, 파일이 있는 자리.
     - 비지 않은 폴더는 확인과 쓰기 둘 다에서 거부된다.
     - 빈 폴더와 없는 폴더는 받는다.
4. **새 화면 라벨은 두 언어이고 새 상태 낱말은 없다.**
   - 새 글은 모두 `label`, `ui_format!`, `human_text!`, `LocalizedText{english,korean}`의 짝이다. `surface::one_language`가 통과했다.
   - 상태 낱말은 고정 어휘만 쓴다: `쓸 수 없음(이유)`, `StatusWord`의 `저장 중`·`저장됨`, `레지스트리 준비 중`.
   - 쓰기 실패는 벤치 설정 마법사와 같은 `저장 실패 · {원인}`이다.
   - 파일 바이트는 화면 언어를 따르지 않는다. 제목 `Safe state`는 고정이다.

새 화면 라벨(영어 / 한국어):
- 환영: `New project` / `새 프로젝트`
- 폴더 창: `Choose the folder to make the new project in` / `새 프로젝트를 만들 폴더 선택`
- 단계:
  - `Folder and project name` / `폴더와 프로젝트 이름`
  - `DUT profile` / `DUT 프로필`
  - `Roles` / `역할`
  - `Limits` / `한계`
  - `Check and create` / `확인과 만들기`
- 칸:
  - `Folder` / `폴더`
  - `Project name` / `프로젝트 이름`
  - `DUT profile name` / `DUT 프로필 이름`
  - `Role name` / `역할 이름`
  - `Device type` / `장비 타입`
  - `Safe position` / `안전 위치`
  - `Role of the limit` / `한계의 역할`
  - `Limit kind` / `한계 종류`
  - `Minimum value and unit (optional)` / `최소값과 단위 · 선택`
  - `Maximum value and unit` / `최대값과 단위`
- 단추:
  - `Back` / `이전`, `Next` / `다음`
  - `Add role` / `역할 추가`, `Remove role` / `역할 빼기`
  - `Apply limit` / `한계 적용`, `Remove limit` / `한계 빼기`
  - `Create` / `만들기`, `Close` / `닫기`
- 이유:
  - `Folder required` / `폴더 필요`
  - `Invalid name: letters, digits and _, not starting with a digit` / `이름 형식: 글자, 숫자, _이고 숫자로 시작하지 않음`
  - `Not a type the registry declares` / `레지스트리가 선언한 타입이 아님`
  - `A safe position is required: the type has no default` / `안전 위치 필요: 타입에 기본 위치가 없음`
  - `Safe position {s} is not declared by the type` / `타입이 선언하지 않은 안전 위치 {s}`
  - `Not a role added` / `추가한 역할이 아님`
  - `Not a limit applied` / `적용한 한계가 아님`
  - `Limit kind {k} is not declared by the type` / `타입이 선언하지 않은 한계 종류 {k}`
  - `A value and unit is required` / `값과 단위 필요`
  - `Create the project or close` / `프로젝트를 만들거나 닫으세요`
  - `Stale registry` / `레지스트리가 낡음`
  - `No step before` / `앞 단계 없음`, `No step after` / `다음 단계 없음`
  - `Finish the steps before it first` / `앞 단계를 먼저 마쳐야 함`
- 줄:
  - `Default` / `기본`
  - `Limit kind · {t}` / `한계 종류 · {t}`
  - `Role {r} added` / `역할 {r} 추가함`
  - `Limit applied` / `한계 적용함`
  - `Role {r} · {t}` / `역할 {r} · {t}`
  - ` · Safe position {s}` / ` · 안전 위치 {s}`
  - `Limit {n} · {r}.{k} · Minimum {m} · Maximum {M}` / `한계 {n} · {r}.{k} · 최소 {m} · 최대 {M}`
  - `Project folder · {p}` / `프로젝트 폴더 · {p}`
  - `File · {f}` / `파일 · {f}`
- 모델의 이유:
  - `A role is required` / `역할 필요`
  - `Role {r} twice` / `역할 {r} 중복`
  - `{id} · Not a type the registry declares` / `{id} · 레지스트리가 선언한 타입이 아님`
  - `No simulation twin (the type declares twin = "none")` / `시뮬레이션 쌍둥이 없음(타입이 twin = "none"을 선언함)`
  - `Not a product pack: {p} · a new project finds the product packs only` / `제품 팩이 아님: {p} · 새 프로젝트는 제품 팩만 찾음`
  - `The pack of the type is not known` / `타입의 팩을 알 수 없음`
  - `Role {r} · A safe position is required: the type {id} has no default` / `역할 {r} · 안전 위치 필요: 타입 {id}에 기본 위치가 없음`
  - `Role {r} · Safe position {s} is not declared by the type` / `역할 {r} · 타입이 선언하지 않은 안전 위치 {s}`
  - `Role {r} · Limit kind {k} is not declared by the type` / `역할 {r} · 타입이 선언하지 않은 한계 종류 {k}`
  - `Two versions of one type name: {a} and {b}` / `같은 타입 이름의 두 판: {a}와 {b}`
  - `Limit of {r} · No such role` / `{r}의 한계 · 그런 역할이 없음`
  - `Limit {r}.{k} twice` / `한계 {r}.{k} 중복`
  - `Limit {r}.{k} · A maximum value and unit is required` / `한계 {r}.{k} · 최대값과 단위 필요`
  - `Two limits named {n}` / `같은 이름의 한계 둘: {n}`
  - `No role has a safe state the start test can confirm` / `시작 테스트가 확인할 안전 상태가 있는 역할이 없음`
  - `Invalid project name {n}: letters, digits and _, not starting with a digit` / `프로젝트 이름 형식이 아님 {n}: 글자, 숫자, _이고 숫자로 시작하지 않음`
  - `Folder not found · {p}` / `폴더 없음 · {p}`
  - `Not a folder · {p}` / `폴더가 아님 · {p}`
  - `The folder is not empty · {p}` / `폴더가 비어 있지 않음 · {p}`
  - `{c} · Remaining folder {p}` / `{c} · 남은 폴더 {p}`
- 조립 알림: `Project created at {p} and not opened: Unavailable (bench connected or run in progress)` / `프로젝트를 {p}에 만들었고 열지 않음: 쓸 수 없음(벤치 연결 또는 실행 중)`

## 설계 결정과 이유

1. **마법사를 둔 자리.**
   - 마법사는 `hbs_view_dut`에 두었다. `hbs_view_welcome`은 `gpui`·`hbs_ui`에만 의존하고 `Cargo.toml`은 보호 경로다.
   - 선언 읽기, 짓기, 쓰기는 모델 `hbs_workspace::new_project`에 두었다. 이 크레이트가 `hbs_catalog`(`SafeDecl`, `SafeLookup`)와 `hbs_bench`의 복호기에 닿는다.
   - 뷰는 모델 함수를 배경 실행기에서 부른다(예제 만들기와 같은 길).
   - render에는 IO도 짓기도 없다. 목록은 칸의 글이 바뀔 때 짓는다.
2. **프로젝트 이름.**
   - `hbstudio.toml`에는 이름 필드가 없다. 새 필드를 만들지 않으려고, 이름을 고른 폴더 아래 프로젝트 폴더의 이름으로 썼다. 예제의 `hbstudio-example`과 같은 자리다.
   - 이름의 꼴은 설계 6.2의 이름이다. `-`가 든 이름은 받지 않는다.
   - "빈 폴더"는 `<폴더>\<이름>`이다: 없으면 만들고, 있으면 비어 있어야 한다. 링크나 파일이 그 자리에 있으면 폴더가 아니라고 거부한다.
3. **시작 테스트.**
   - 역할마다 타입이 선언한 안전 상태로 보내고 그 `confirm`을 본다: `main.off`, `expect main.output == off`. 동사와 조건이 타입 파일의 `safe` 선언 그대로라 지어낸 값이 없다.
   - 모든 동작이 `de_energize`이고, 판정 줄이 역할마다 하나다.
   - 위치가 아무것도 보내지 않는 역할(debugger 기본 `leave`)은 부르지 않는다. 판정 줄이 하나도 없으면 거부한다.
   - 조건의 글은 catalog의 `Condition`에서 다시 쓴다.
4. **안전 위치 칸.**
   - 기본 위치가 없는 타입(std `relay@1`)의 역할에 `safe`가 없으면 계획이 거부한다. 그래서 역할 단계에 FX-WIZ2 꼴의 고르는 칸을 더했다.
   - 지시의 "이름과 장비 타입"보다 칸이 하나 많다.
5. **고를 수 있는 타입.**
   - 쌍둥이 없는 타입과 제품 자리에 없는 팩의 타입은 이유와 함께 꺼 둔다.
   - 새 폴더에는 프로젝트 팩이 없고, 사용자 팩을 고정하지 않는다. 그래서 그런 타입으로는 그 폴더에서 풀리는 프로젝트를 지을 수 없다.
   - 다른 프로젝트를 연 채 마법사를 열면 그 프로젝트 팩의 타입이 목록에 나온다. 데모 프로젝트 시험이 이 경우를 본다.
6. **한계.**
   - 한계 이름은 `[limit.<역할>_<종류>]`로 짓는다. 사람이 적는 것은 값과 단위뿐이고, 한계 이름은 DUT 값이 아니다. 이름이 겹치면 거부한다.
   - 값의 차원은 따로 보지 않는다. DUT 복호기가 보는 것(단위, 최소 ≤ 최대)만 본다. 종류와 차원을 잇는 새 규칙을 짓지 않으려는 것이고, 묶인 인자의 검사는 계획이 지금처럼 한다(판단 1).
7. **`.gitignore`와 `.editorconfig`.** 지시의 넷에 둘을 더했다.
   - `.gitignore`: 설계 7장 "프로젝트를 만들 때 `.hbstudio\runs\`를 git에서 빼는 줄을 넣는다"와 예제(FR-FNB-26)의 같은 바이트다.
   - `.editorconfig`: 설계 6.10 "새 프로젝트에는 `.editorconfig`가 들어가고"이고, FR-GAP-3이 이것도 빠졌다고 적었다.
   - `.editorconfig`의 내용은 설계 6.2의 규칙 둘뿐이다: `[*.hbt]`에 `indent_style = space`, `indent_size = 2`.
   - `charset`은 넣지 않았다. BOM 보존 규칙과 부딪칠 수 있다.
   - 빼려면 상수 둘과 손 기준 두 파일만 지우면 된다(요청 2).
8. **만든 뒤 열기.** 예제와 같은 길이다: `open_folder`, `context.set(프로필, None, Simulation)`, `open_document`. 쓰는 사이에 벤치가 연결되었거나 실행이 시작되었으면 열지 않고 알린다.
9. **쓰기.**
   - 파일마다 `create_new`로 새로 쓴다.
   - 실패하면 이 호출이 쓴 파일과 이 호출이 만든 폴더만 지운다. 원래 있던 빈 폴더는 남긴다.
   - `example.rs`는 범위 밖이라 같은 꼴을 `place.rs`에 따로 두었다.
   - OS 오류의 글은 `document_words::io_text_in`으로 짓는다.
10. **환영 쪽의 차례.** 새 동작은 셋 뒤(`welcome-action-3`)다. 계약 38.4의 세 동작 차례와, 그 자리를 박아 둔 범위 밖 시험(`fx_ui1b::welcome`)이 그대로다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\FX-NEWPRJ\scope.txt base=e8c02317580f2ed29689d1cba09301dc64a8a903; 24 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 24 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 789 file(s) outside tests/ and src/fixtures/
[gate] Selection: owners of changed files [hbs_view_dut, hbs_view_welcome, hbs_workspace, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_workspace (fixtures/s9/new_project/.editorconfig, fixtures/s9/new_project/.gitignore, fixtures/s9/new_project/board.dut.toml, fixtures/s9/new_project/board.sim.toml, fixtures/s9/new_project/hbstudio.toml, fixtures/s9/new_project/start.hbt), hbstudio (docs/interfaces/hbstudio.md, fixtures/s9/new_project/.editorconfig, fixtures/s9/new_project/.gitignore, fixtures/s9/new_project/board.dut.toml, fixtures/s9/new_project/board.sim.toml, fixtures/s9/new_project/hbstudio.toml, fixtures/s9/new_project/start.hbt)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 커밋 `6da8ca03`와 같은 트리에서 돌렸다. gate 뒤에 바뀐 것은 없다.
- 전체 출력은 `D:\hbstudio-wt\g1\target\fxnewprj\gate.txt`에 있다.

## 계약과 다른 점, 남은 것

- 팔레트의 「새 프로젝트」는 없다(요청 1). 환영 쪽 단추만 있다.
- 지시의 "들어가는 파일" 넷에 `.gitignore`와 `.editorconfig`를 더했다(결정 7).
- 역할 단계에 안전 위치 칸을 더했다(결정 4).
- 설명서는 범위 밖이라 고치지 않았다(요청 3).
- **소유자 확인 필요:**
  - 마법사 대화상자의 크기와 칸 배치
  - 콤보박스 목록의 자리와 겹침
  - 확인 단계의 파일 목록, 역할·한계 줄의 길이와 잘림
  - 환영 쪽 넷째 단추의 모양
  - 실제 한글 입력기로 칠 때의 목록

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **팔레트의 `프로젝트: 새 프로젝트`.**
   - 범위에 `crates/hbstudio/tests/scenario/commands.rs`를 더해 주면, 그 줄 수에 `+ 1 // FX-NEWPRJ`를 넣는다.
   - 할 일:
     - `assembly_commands.rs`에 조립 자신의 표(`hbstudio.project.new_project`, `Project: New project` / `프로젝트: 새 프로젝트`)를 두고 `command_titles`에 잇는다.
     - `run_command_id`가 `welcome_action(WelcomeAction::NewProject)`를 부르게 한다.
     - `assembly_register.rs`의 가용성은 벤치 연결이나 실행 중이면 `벤치 연결 또는 실행 중`으로 끈다.
   - 한 번 짜서 돌려 보았다. 깨진 것은 그 줄 수 시험뿐이었다.
2. **`.editorconfig`의 내용 확인.** 설계 6.10에 내용이 없다. 다른 내용(`root = true`, `charset` 등)을 넣거나 아예 빼기를 원하면 알려 달라.
3. **설명서 `docs/manual/README.md`.**
   - 「새 프로젝트」 흐름을 적는다: 단계, 고르는 칸, 그 단계의 거부, 여섯 파일, 시작 테스트의 뜻.
   - 「DUT 프로필을 고르지 않았다고 나올 때」(2757행)의 안내를 장비 없는 사용자에게 이 흐름으로 바꾼다.
4. **`ux.md` 2.1 표.** 환영 쪽 행에 넷째 동작과 마법사를 넣는다(범위 밖).

REPORT FX-NEWPRJ 6da8ca03d459141c8c6e0e475e29fe0c364128b8 gate=PASS

# PKG-HINT-G 보고
- rev: 24 | package: PKG-HINT-G | status: done
- branch: pkg/PKG-HINT-G | commit: 4e65bf5e4c3b65706b2664f7702083fbbd292768 | gate: PASS

## 변경 요약
- **원천을 순수 크레이트로 옮김.** 새 모듈 `crates/hbs_schema/src/next_step.rs`(`pub mod next_step`)를 만들었다. REV-HINT의 다음 할 일 글을 바이트까지 그대로 옮겼다.
  - 담은 것: `then`, `Verb`, `Pack { folder, id, interpreters }`, `Project { Folder(String), Unknown }`, `outside_places`, `not_permitted`, `development_needs_project`, `interpreter`, `confirmation`, `installed`, `PROJECT_PACKS`, `INTERPRETER`.
  - 순수 계층이라 `std::path`를 쓰지 않는다. 경로는 부르는 쪽이 지은 글로 받는다. 모르는 프로젝트는 꼴 `<project folder>\.hbstudio\packs\<id>`로 적는다.
- **hbs_cli.** `src/packs/next_step.rs`는 얇은 연결층이 되었다. `Subject`와 `Project`의 경로를 `display()` 글로 바꾸고, 매니페스트의 인터프리터를 넘긴다. 함수 이름, 시그니처, 부르는 곳은 그대로다.
  - `command.rs`의 `"python"` 검사는 `hbs_schema::next_step::INTERPRETER`를 쓴다.
- **hbs_files.** `project.rs`의 `PROJECT_PACKS`는 `hbs_schema::next_step::PROJECT_PACKS`에서 읽는다. 프로젝트 팩 자리의 철자가 한 곳에만 있다.
- **hbs_view_packs.** `manager.rs`의 `action`에서 고칠 수 있는 꺼진 이유 넷 뒤에 같은 원천의 다음 할 일을 붙인다(두 언어).
  - 넷: 두 자리 밖, 사용자 자리의 팩에 개발 중, 인터프리터 불일치, 확인 id.
  - 꼴: `쓸 수 없음(<이유> · 다음 할 일: …)`.
  - 돕는 함수: `hint_pack`, `PacksPanel::user_folder`, `PacksPanel::project_folder`.
  - 새 필드 `user_packs`와 `pub fn set_user_pack_place`, 시험 진입점 `fixtures::user_pack_place`를 더했다.
  - 다음 할 일을 붙이지 않는 경우는 엔진과 같다: [허용 해제], zip, 제품 팩, 검사 답이 없는 경우.
- **hbstudio.** 입력의 사용자 팩 자리(`PackPlaceInputs::user`)를 `Models::user_packs()`로 쥔다. `assembly_register.rs`가 팩 관리자를 지을 때 그 자리를 넘긴다.
- **문서.** 다음 문서를 고쳤다:
  - 계약: `hbs_schema.md`, `hbs_view_packs.md`, `hbs_cli.md`, `hbs_files.md`, `hbstudio.md`의 새 절 「꾸러미 PKG-HINT-G」.
  - 설명서의 팩 관리자 꺼진 이유 절과 영어 표.
  - 기능 사양서 FS-PCK-3, FS-PCK-4.
  - 코드 지도 `pure.md`, `io.md`, `app.md`.

## 수용 기준별 근거
1. **꺼진 이유마다 다음 할 일, 명령줄과 같음.** 손으로 쓴 표 `crates/hbs_schema/src/next_step/cases.txt`(사례 아홉, 두 언어)를 시험 셋이 함께 읽는다. 각 시험이 같은 상황을 자기 쪽의 꼴로 만든다.
   - `hbs_cli` `src/packs/next_step/tests.rs`의 `the_command_line_names_the_steps_of_the_table_the_pack_manager_shows`: 명령줄과 엔진이 넘기는 꼴(Path, `project_pack_place`, 사용자 자리의 `<id>\<판>`)로 넣는다.
   - `hbs_view_packs` `src/manager/tests.rs`의 `each_off_reason_a_person_can_fix_names_the_command_line_s_next_step`: 검사 답, 친 칸, 프로젝트, 사용자 자리로 패널의 `action` 거부 글을 만든다. 이유 부분은 패널의 낱말 그대로이고 할 일 부분은 표와 같다. 단추의 `쓸 수 없음(…)`도 확인한다.
   - `hbs_schema`의 `each_case_of_the_shared_table_is_the_step_after_the_reason`.
   - 같은 거부에 대해 두 쪽 글이 한 표와 같으므로 서로 같다.
   - 다음 할 일이 없는 경우는 `an_off_reason_with_nothing_to_do_next_has_no_step`이 본다.
   - 조립이 사용자 자리를 넘기는 것은 `hbstudio` `tests/run/stage_five.rs`의 `pack_modal_cancel_escape_and_stale_approval_send_only_the_current_confirmed_grant` 앞머리 단언이 본다.
2. **경로 꼴.**
   - 프로젝트가 있을 때: `<프로젝트>\.hbstudio\packs\<id>`. 사례 `outside-enable`, `develop-user`.
   - 없을 때: 꼴 `<프로젝트 폴더>\.hbstudio\packs\<id>`, 따옴표 없음. 사례 `outside-enable-unknown-project`, `outside-develop`, `develop-user-unknown-project`.
   - 사용자 자리가 없을 때: 복사의 길만. 사례 `outside-enable-no-user-place`.
   - 빈칸 경로는 따옴표로 감싼다.
   - REV-HINT 시험 모두(next_step 넷, `refusals_a_person_can_fix_name_the_next_step` 등)가 고치지 않은 채 통과한다. 명령줄 글의 바이트는 바뀌지 않았다.
3. **낱말, 문서, gate.** 새 상태 낱말은 없다. `쓸 수 없음(…)`의 고정 꼴을 그대로 쓴다. 문서는 위와 같다. 핵심 gate PASS.

## 설계 결정과 이유
- **원천을 hbs_schema에 두었다.** 뷰는 IO 크레이트(hbs_cli, hbs_files)에 의존할 수 없다. hbs_cli와 hbs_view_packs가 함께 의존하는 가장 낮은 크레이트가 hbs_schema다. `Cargo.toml`은 범위 밖이라 의존을 더하지 않았다. 순수 계층 API 규칙 때문에 경로는 글로 받는다.
- **hbs_cli에 연결층을 남겼다.** REV-HINT 시험을 바꾸지 않고 통과시키려고 함수 모양을 그대로 두었다. 글의 구현은 schema 한 곳에만 있다.
- **패널의 인터프리터 이름은 상수에서 읽는다.** 패널은 검사 답의 `needs_interpreter`만 안다. 엔진은 `python` 말고 다른 인터프리터를 선언한 팩의 검사를 거부한다(`declared_argv`). 그래서 이름을 `INTERPRETER` 상수에서 읽고, 엔진 검사도 같은 상수를 쓰게 묶었다.
- **사용자 자리는 조립이 넘긴다.** 레지스트리에는 사용자 자리를 읽는 접근자가 없고, hbs_workspace는 범위 밖이다. 앱 곁의 엔진은 같은 known-folder 호출의 같은 자리를 쓴다.
- **패널의 프로젝트 자리.** 요청이 싣는 프로젝트(UTF-8 경로일 때)에 `PROJECT_PACKS`를 붙여 짓는다. 엔진의 `configured_project` 뒤 `project_pack_place`와 같은 경로다.
- **공유 표는 텍스트 파일로 두었다.** 세 크레이트의 시험이 `include_str!`로 읽는다. 어느 크레이트도 다른 쪽을 dev 의존으로 볼 수 없어서(`Cargo.toml` 범위 밖) 이 방식을 택했다.
- **이유 줄이 둘이 될 수 있다.** 두 자리 밖 폴더에서는 [허용]의 이유에만 다음 할 일이 붙는다. [허용]과 [허용 해제]의 이유가 달라지므로 그 아래 이유 줄이 둘이다. FU3-UI의 규칙 그대로다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2567 file(s) from 64 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 718 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **소유자 확인 필요.** 이유 줄과 툴팁의 길이와 잘림, 그리고 두 자리 밖에서 이유 줄이 둘이 되는 모양.
- **인터프리터 이름의 전제.** 엔진이 다른 인터프리터를 받게 되면 검사 답(`hbs_wire`의 `PackInspection`)에 선언한 이름이 실려야 한다. 그 전에는 패널이 `INTERPRETER` 상수로 안다. `hbs_cli.md`와 `hbs_view_packs.md`에 적었다.
- **두 쪽 거부 차례의 차이(그대로 둠).** 패널과 엔진은 꺼지는 차례가 다르다. 패널은 개발 중 검사가 id 검사보다 앞이고, 엔진은 확인 id 검사가 앞이다. 그래서 같은 상태에서 고르는 이유가 다를 수 있다. 차례는 바꾸지 않았다.

## 의존성과 lock 변경
없음

## 리드에게 요청
없음

REPORT PKG-HINT-G 4e65bf5e4c3b65706b2664f7702083fbbd292768 gate=PASS

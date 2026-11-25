# FX-AI 보고
- rev: 16 | package: FX-AI | status: done
- branch: pkg/FX-AI | commit: 9187d4ef1df4d3b0c9d887b78df8cd3794ef5241 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일:

- **FR-UXB-24: 고침.** 대화와 검토를 보조 영역에 등록했다. 앞 판이 저장한 배치가 오른쪽에 둔 패널은 그 자리에 연다.
  - 시험
    - `hbs_shell`: `shell::tests::a_panel_opens_where_the_saved_layout_shows_it_in_its_former_region`
    - `hbstudio`: `fx_ai::place::the_conversation_and_the_review_open_in_the_auxiliary_region_beside_the_command_panel`, `fx_ai::place::a_layout_saved_with_the_conversation_on_the_right_opens_it_there`
  - 고치기 전 코드(기준 6f23141c)에서의 실패. 그 코드는 둘을 `Region::Right`에 등록한다.
    - 첫 hbstudio 시험: 대화가 오른쪽 영역에 보이고 명령 패널이 가려진다. 기대는 대화가 보조 영역에, 명령 패널이 오른쪽 영역에 있는 것이다.
    - 둘째 hbstudio 시험: 검토가 오른쪽 영역에 열린다. 기대는 검토가 보조 영역에, 오른쪽 영역에는 저장된 대화가 있는 것이다.
    - 셸 시험: `Panel::placed`가 늘 패널의 제 영역을 돌려주게 바꾸면 오른쪽 영역이 `패널 없음`이 되어 실패한다.
- **FR-GAP-18: 고침.** 붙일 수 있게 된 것은 둘이다. 원문 보기나 단계 보기의 공유 선택에서 고른 step 범위, 그리고 연 폴더 안에서 탭으로 열지 않은 파일이다. 한도를 넘는 파일은 이유와 함께 거부한다. 원천이 바뀐 칩은 `낡음`을 보인다.
  - 시험
    - `hbs_assist` `step_attachment::tests`: `the_step_of_a_selected_line_is_its_innermost_step_with_its_test_lines_and_bytes`, `the_copy_is_one_first_line_and_the_step_bytes_and_the_edit_goes_back_in_place`, `a_crlf_step_keeps_its_line_endings`, `the_copy_name_holds_the_lines`
    - `hbs_view_conversation`: `tests::a_step_range_chip_shows_its_range_and_base_and_a_stale_one_says_so`
    - `hbstudio`: `fx_ai::attach::a_step_range_and_an_unopened_file_go_to_the_agent_as_copies`(대역 에이전트 `hbs-peer` + `fixtures/s6/scenario/review.script`), `fx_ai::attach::an_unopened_file_has_the_limits_of_an_open_document`
  - 고치기 전 코드에서의 실패: 첨부 후보는 열린 탭의 문서 전체뿐이다.
    - 선택한 step의 후보가 없다(`offered[0].step`이 `None`).
    - `other.hbt`와 `big.sim.toml`이 후보에 없다(`… is not offered as unopened`).

바꾼 것:

- **`hbs_shell`**: `Panel::formerly_in(region)`을 더했다. `Shell::new`가 패널의 자리를 한 번 정한다(`Panel::placed`). 옛 영역에 놓는 경우는 하나다. 저장된 배치가 그 패널을 옛 영역의 활성 패널로 가리키고, 제 영역의 활성 패널로는 가리키지 않을 때다. 패널을 옮기는 API는 여전히 없다.
- **`hbstudio/src/assembly_register.rs`**: 대화와 검토를 `Region::Auxiliary`에 `.formerly_in(Region::Right)`로 등록한다. 명령 가용성 부분은 건드리지 않았다.
- **`hbs_assist`**
  - `step_attachment`: `step_at`, `StepRange`, `StepAttachment::{new, merge, whole}`, `copy_name`
  - `unopened`: `ATTACHMENT_LIMITS`, `read_unopened`, `UnopenedFile`
  - `ReviewedDocument::measured_in`
- **`hbs_view_conversation`**: `AttachmentChoice`에 `step`(`StepLabel`), `unopened`, `stale`을 더했다. 칩과 고르기 목록의 글을 바꿨고 `ConversationPanel::attached()`를 더했다.
- **`hbstudio/src/assembly_assist.rs`, `assembly_assist_review.rs`**
  - 첨부 후보: 선택한 step, 열린 문서, 프로젝트 스냅샷에 있으나 탭으로 열지 않은 파일
  - 열지 않은 파일: 배경에서 읽기, 한도를 넘으면 거부
  - 칩: 기준 판과 낡음
  - 보내기: 낡은 첨부는 보내지 않고 거부
  - step 범위: 사본의 이름, 회수할 때 문서로 되돌려 놓기
  - 열지 않은 파일의 수락 조건, 그리고 탭이 그 파일을 열 때 첨부를 문서에 묶기
- **계약 문서.** 어느 절도 파일 끝에 붙이지 않았다. 모두 관련 절의 하위 절로 두었다.
  - `hbs_shell.md`: "옛 자리에 등록된 패널"(창 배치 상태 값 절의 하위 절)
  - `hbs_assist.md`: "FX-AI · step 범위의 사본, 열지 않은 파일"(확인 순서 절의 하위 절)
  - `hbs_view_conversation.md`: "FX-AI · step 범위와 열지 않은 파일의 칩"(FX-UI2b 절의 하위 절)
  - `hbstudio.md`: "대화와 검토의 자리, step 범위와 열지 않은 파일의 첨부"(6단계 조립 절의 하위 절)
  - `ux.md`: 1절의 그림과 [출발점] 줄, 8.1절의 "붙인 것" 행

## 수용 기준별 근거

공통 규칙 4절:

1. 지적 둘을 다 고쳤다. 시험 이름과 고치기 전의 실패(변이)는 위에 적었다.
2. 4절의 계약 판단(D-1~D-18)이 걸린 지적은 없다. 계약 문서는 지시의 판단 1~3대로 고쳤다.
3. 눈으로 봐야 하는 것은 아래 "소유자 확인 필요"에 적었다.
4. 핵심 gate가 통과했다(아래).

지시의 수용 기준:

1. **창 없는 gpui 시험: `fx_ai::place`의 두 시험.**
   - 첫 띄우기: `activate_panel` 뒤 셸 프레임에서 대화와 검토는 보조 영역의 활성 패널로 그려진다. 오른쪽 영역의 활성 패널은 `hbstudio.panel.command`다.
   - 저장된 배치(오른쪽의 활성 패널이 대화): 시작하자마자 오른쪽 영역이 대화다. 검토는 보조 영역에, 명령 패널은 오른쪽 영역에 있다.
2. **step 범위 칩.**
   - 칩의 값과 글: test `Review`, step `Delay`, 줄 4–5, 기준 판(고른 때의 판). 그려진 글은 `step 범위 · test Review · step Delay · 줄 4–5`와 `기준 판 <판>`이다(`fx_ai::attach`, 뷰 시험).
   - 사본: 대역 에이전트의 사본 폴더에서 `example.lines-4-5.hbt`를 읽는다. 내용은 첫 줄(파일, 줄, test, step, 원본 다이제스트)과 `  step Delay\n    wait 1 ms\n` 그대로다.
   - 검토: 대역이 고친 사본은 문서 전체의 검토가 된다(기준은 원본 전체). 수락하면 그 step만 바뀌고 디스크의 파일은 그대로다.
   - 낡음: 수락으로 문서가 바뀌면 칩이 `stale`이 되고 Refresh 아이콘과 `낡음`이 그려진다. 그 칩으로 다시 보내면 `example.hbt · 낡음 · 다시 첨부하세요`로 거부되고 턴이 시작되지 않는다.
3. **열지 않은 파일.**
   - 탭으로 열지 않은 `other.hbt`가 후보에 있다(폴더는 `""`). 고르면 읽기가 끝난 뒤 칩이 나온다(기준 판 `sha256:<12자>…`). 사본은 그 파일의 바이트 그대로다.
   - 그 파일의 조각은 탭이 열기 전에는 `쓸 수 없음(파일을 열어야 수락할 수 있음) · other.hbt`다. 같은 글로 열면 수락되어 문서가 바뀐다. 디스크의 파일은 그대로다.
   - 2 097 153바이트의 `big.sim.toml`은 칩 없이 거부된다.
     - 한국어: `첨부하지 않음 · big.sim.toml · 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트`
     - 영어: `Not attached · big.sim.toml · Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes`
   - 한도가 탭이 여는 문서의 한도와 같다는 것은 `an_unopened_file_has_the_limits_of_an_open_document`가 본다.
4. **새 화면 라벨(영어 / 한국어).** 새 상태 낱말은 없다. `낡음`/`Stale`과 `쓸 수 없음(이유)`는 ux 3절에 있는 낱말이다.
   - `Step range · test <T> · step <S> · lines <a>–<b>` / `step 범위 · test <T> · step <S> · 줄 <a>–<b>`
   - `line <a>` / `줄 <a>`
   - `step (untitled)` / `step (제목 없음)`
   - `Unopened file` / `열지 않은 파일`
   - `Not attached` / `첨부하지 않음`
   - `attach it again` / `다시 첨부하세요`
   - `The file is still being read` / `파일을 읽는 중`
   - `Unavailable (open the file to accept)` / `쓸 수 없음(파일을 열어야 수락할 수 있음)`
   - `The first line of the step range copy changed` / `사본의 step 범위 첫 줄이 바뀜`
   - `Could not read the file` / `파일을 읽지 못함`
   - `Invalid UTF-8 at byte <n>` / `UTF-8이 아님: <n>바이트째`(파일을 열지 못했을 때의 글과 같은 꼴)
   - 사본의 첫 줄(`# hbstudio: lines …`)은 에이전트에게 쓰는 영어 글이고 화면 글이 아니다.

## 설계 결정과 이유

1. **옛 자리.**
   - 셸의 배치 상태에는 영역마다 활성 패널의 id만 있다. 그래서 "옛 자리"를 알 수 있는 경우는 하나다. 저장된 배치가 그 패널을 옛 영역의 활성 패널로 가리킬 때다.
   - `Panel::formerly_in`으로 패널에 옛 영역을 적고, `Shell::new`가 자리를 한 번 정한다.
   - 일반 규칙("어느 영역이든 그 영역이 가리키는 id면 그 영역에 놓는다")으로 하지 않았다. 손으로 고친 배치 파일이 패널을 아무 곳으로나 옮기지 못하게 하려는 것이다.
   - 패널을 옮기는 API는 만들지 않았다(ux 1절 [요구]).
2. **step 범위의 사본.**
   - 판정 2의 "그 범위의 원문 바이트와 판(다이제스트)이 사본에 함께 실린다"를 이렇게 읽었다. 사본 파일은 첫 줄 하나와 범위의 바이트 그대로를 담는다. 첫 줄은 파일, 줄, test, step, 원본 다이제스트를 적고, 그 아래 줄들이 원본의 그 줄들을 대신한다고 적는다.
   - 회수할 때 첫 줄 아래를 범위 자리로 되돌려 문서 전체의 제안으로 바꾼다. 그래서 검토는 지금처럼 문서 전체를 step 단위로 보고, 계획 비교, 위험 표시, 미확정 거부가 그대로 적용된다.
   - 첫 줄이 바뀐 사본은 거부한다. 어디에 넣을지 알 수 없기 때문이다.
3. **줄 끝.** 범위가 줄 끝으로 끝났는데 사본의 마지막 줄에 줄 끝이 없으면, 범위의 줄 끝으로 닫는다. 닫지 않으면 범위 다음 줄이 사본의 마지막 줄에 붙어 깨진 줄이 된다. 닫은 결과는 검토의 줄 비교에 그대로 보인다.
4. **step 범위의 낡음.**
   - 고른 때의 판과 문서의 지금 판이 다르면 낡음이다(판정 2). 범위를 몰래 다시 잡지 않는다.
   - 낡은 칩은 보내지 않고 이유를 남긴다. [첨부]를 다시 열면 지금 선택의 step이 새 후보로 나온다.
   - 고른 칩은 목록을 다시 지어도 남는다. 칩이 말없이 사라지지 않게 하려는 것이다.
5. **열지 않은 파일의 읽기.**
   - 파일을 고를 때 배경에서 읽는다. 목록을 열 때마다 프로젝트의 모든 파일을 읽지 않으려는 것이다. 벤치 파일만은 장비를 나열해야 하므로 목록을 지을 때 읽는다.
   - 읽기는 `hbs_assist::unopened`가 IO 계층(`hbs_files::read_limited_exact`)으로 한다.
   - 한도는 탭이 여는 문서의 한도와 같은 두 수다. 지금까지의 첨부는 모두 열린 문서였으므로 그 한도를 받았다.
   - `hbs_assist`는 `hbs_testkit`을 dev 의존으로 갖지 않고 Cargo.toml은 범위 밖이다. 그래서 디스크를 쓰는 시험은 `hbstudio`의 시험에 두었다.
6. **열지 않은 파일의 수락.**
   - 수락은 되돌릴 수 있는 문서 편집이어야 하므로(ux 8 [출발점], 숨은 저장 없음) 열린 문서가 있어야 한다.
   - 탭이 같은 바이트로 그 파일을 열면 첨부를 그 문서에 묶고, 검토를 그 문서의 판으로 잰다(`measured_in`). 버퍼의 판은 다른 버퍼에서 뜻이 없으므로 판이 아니라 바이트로 묶는다.
   - 탭을 대신 열지 않는다. 수락이 탭을 여는 숨은 동작이 되지 않게 하려는 것이다.
   - 탭이 다른 글로 열면 낡음이다.
7. **열지 않은 파일의 기준 판.**
   - 판 번호가 없으므로, 읽은 바이트의 다이제스트를 `sha256:<12자>…`로 보인다. 사본은 그 바이트 그대로이고, 보내는 것은 칩이 말하는 바이트다.
   - 디스크의 파일을 지켜보지 않는다(유휴 폴링 없음).
8. **칩 갱신.** 문서가 바뀌거나 닫히면 칩을 다시 짓는다. step 범위와 열지 않은 파일이 낡을 수 있기 때문이다. 목록이 같으면 패널에 알리지 않는다.
9. **`mod fx_ai;`의 자리.** rustfmt는 한 묶음 안의 `mod` 줄을 이름 차례로 다시 놓는다(`fx_ai`는 `fixture` 뒤로 간다). 그래서 지시대로 `mod finder;` 바로 앞에 두고 빈 줄로 묶음을 나눴다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_assist, hbs_shell, hbs_view_conversation, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2023 file(s) from 71 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 412 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
...
test result: ok. 251 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 40.13s
...
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **"대화와 검토를 함께 볼 수 있다"(목표 1)는 첫 띄우기에서는 이루지 못했다.**
  - 판정 1대로 둘 다 보조 영역의 패널이라 같은 영역의 탭이다. 한 번에 하나만 보인다.
  - [변경 검토 열기]는 보조 영역에서 대화를 검토로 바꾼다. 명령 패널은 오른쪽에 남아 함께 보인다.
  - 둘이 함께 보이는 것은 앞 판의 배치 때문에 대화가 오른쪽에 열린 경우뿐이다.
  - 둘을 동시에 보려면 둘 중 하나가 다른 영역에 있어야 한다. 예를 들어 Zed처럼 검토를 가운데 탭으로 연다. 판정을 넘는 일이라 하지 않았다.
- **열지 않은 파일의 조각**은 그 파일을 탭으로 열어야 수락된다(설계 결정 6).
- **step 범위 사본은 홀로 해석되지 않는다.** 사본은 test 머리 줄 없이 들여쓴 step이라, 에이전트의 `check(text)`가 그 사본만으로는 오류를 낸다. 첫 줄이 그것이 파일의 몇 줄인지 알린다.
- **소유자 확인 필요.**
  - 보조 영역의 기본 높이는 12rem이다(`hbs_shell.md`의 치수 표). 이 높이에서 대화 패널(기록 320px, 단추, 칩, 네 줄 입력란)이 다 보이지 않을 수 있다. 분할 막대로 영역을 높일 수 있다. 실제 화면에서 쓸 만한지 봐야 한다.
  - 칩 한 줄(이름, step 범위, 기준 판, 낡음 아이콘)이 오른쪽 열의 폭에서 잘리는지.
  - 앞 판이 저장한 배치에서 대화가 오른쪽에 열리는 모습.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **검토의 자리.** 목표 1의 "대화와 검토를 함께 볼 수 있다"와 판정 1의 "대화와 검토는 보조 영역의 패널이다"는 함께 설 수 없다(위). 둘이 함께 보여야 하면 검토의 자리를 정해 주세요. 예: 가운데 탭, 또는 오른쪽 영역.
2. **보조 영역의 높이.** 이제 대화가 보조 영역에 있다. 둘 중 하나를 정해 주세요. 셸의 치수 표(`hbs_shell.md`)와 대화 패널의 기존 시험이 이 결정에 걸린다.
   - 보조 영역의 기본 높이(12rem)를 대화에 맞게 높인다.
   - 대화 패널의 기록 높이(고정 320px)를 영역 높이에 맞춘다.

REPORT FX-AI 9187d4ef1df4d3b0c9d887b78df8cd3794ef5241 gate=PASS

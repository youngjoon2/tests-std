# T110 키트의 여러 줄 입력(AI-1b): 대화 입력란의 부품 (`hbs_ui`)
- task: T110-multiline-input | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T110-multiline-input | base: main@5562b1b8c19177fc0a29dc1a58292e905a034089 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체

기준은 main 5562b1b다. 나눔은 조율 폴더 `notes\drafts\ai-panel-brief.md`와 결정 기록 56이다: AI-1a(T109, 모델) → 이 작업 → AI-1c(대화 패널 뷰).

이 초안은 main 5562b1b의 코드와 접점 문서로 대조했다(`reviewer.md` 2절).
- **표면**: 키트의 입력은 한 줄 `TextInput` 하나이고 줄바꿈을 거절한다(문제 1). 이 작업은 새 부품 하나를 더한다.
- **의존**: 매니페스트와 lock은 그대로다. `hbs_ui`는 일반 의존 gpui, dev 의존 gpui `test-support`·`gpui_platform`이다. 견본 `gallery`(`test = true`)가 있다.
- **경로 밖 시험**: `TextInput`을 쓰는 뷰 넷(탐색·설정·슬롯·원문)과 `hbstudio`의 키 보호 시험이 지금 꼴에 기댄다(문제 3). 그래서 한 줄 입력의 표면·사건·오류·키 보호를 바꾸지 않는다(결정 2).
- **겹침**
  - T108(`hbstudio`)과 경로가 겹치지 않는다.
  - 새 키 보호는 키트의 `install_text_input_keymap` 안에서 등록한다(결정 6). 실행 파일은 이미 그 함수를 부르므로 바꿀 것이 없다.
  - T109(`hbs_agent`·`hbs_project`)와도 겹치지 않는다.

## 문제

1. **대화 입력란을 만들 부품이 없다**
   - 키트의 `TextInput`은 한 줄이다. CR·LF가 든 값·조합·붙여넣기 전체를 `InputError::Multiline`("줄바꿈은 넣을 수 없음")으로 거절한다(접점 3 문서 "T058 추가: 한 줄 입력창").
   - `ux.md` 8절은 "대화용 여러 줄 입력은 M5에서 처음 만든다(계획 10장)"고 적었다. 8.1절 입력란의 요구는 다음과 같다.
     - Enter로 보내고 Shift+Enter로 줄을 바꾼다. 최소 높이 4줄(Zed 기본)이다.
     - 한글을 조합하는 중의 Enter는 조합을 확정할 뿐 보내지 않는다(WU-6).
   - Zed는 최소 4줄이다(`message_editor_min_lines`, 참고서 4.1절). 최대 높이와 그 뒤의 스크롤은 참고서에 없다.
2. **IME 규칙은 T058이 정했다**(접점 3 문서 T058 절)
   - 조합 범위는 UTF-16이다(WU-5). 조합 문자열은 값이 아니다(WU-6).
   - 조합 중 Enter·Escape·방향키·Backspace는 native로 넘긴다. `stop_propagation`을 IME 처리로 쓰지 않는다.
   - 앱 키 보호는 `install_text_input_keymap`이 맨 나중에 `HbsTextInput && composing` 문맥의 `NoAction`으로 건다. 편집 키 24개는 `HbsTextInput` 문맥의 `NoAction`이다.
   - 포커스 이전(Tab, 다른 입력창 클릭)은 한 paint 동안 handler를 유지하고 다음 프레임에 남은 조합을 로컬 확정한다. 창마다 현재 입력의 약한 참조를 둔다.
   - 알려진 한계(결정 6): 조합 중 창 비활성화 뒤 늦은 RESULTSTR의 중복 가능성
   - 근거 G1~G11·K1~K2(gpui의 줄 번호)는 접점 문서에 있다.
3. **한 줄 입력에 기대는 것**(경로 밖. 바꾸면 깨진다)
   - 뷰 넷이 `TextInput::new`, `TextInputEvent`, `Rejected(error).to_string()`을 쓴다: `hbs_view_explorer`(view.rs), `hbs_view_settings`(panel.rs), `hbs_view_slot`(panel/editing.rs), `hbs_view_source`(view.rs).
   - `ComboBox`는 `TextInputEvent`의 다섯 갈래를 모두 가른다(키트 안).
   - `hbstudio\src\tests.rs`의 `startup_protects_shell_bindings_only_while_input_is_composing`
     - 셸 키(`ctrl-alt-→`·`ctrl-alt-←`·`ctrl-alt-m`)가 `Shell`+`HbsTextInput`(조합 아님)에서 action 하나로 잡힌다.
     - `HbsTextInput composing`에서는 비어 있어야 한다.
   - 키트 시험 `text_input_tests.rs`: 문맥 없는 등록의 거절과 바인딩 수 불변, 늦은 등록이 보호를 깨는 진단 등

## 목표

1. 키트에 여러 줄 입력 부품이 있고, 대화 패널(AI-1c)이 그것으로 입력란을 만든다.
2. Enter·Shift+Enter·조합 중 Enter가 `ux.md` 8.1절대로 동작하고, T058의 IME 규칙이 여러 줄에서도 지켜진다.
3. 한 줄 입력과 그것을 쓰는 화면의 동작·시험이 그대로다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbs_ui`의 새 부품, 그 시험과 견본, 접점 3 문서의 새 절
   - 대화 패널 뷰(AI-1c)와 실행 파일은 바꾸지 않는다. 다른 뷰도 바꾸지 않는다.
2. **한 줄 입력은 그대로다**
   - `TextInput`, `TextInputEvent`, `InputError`의 지금 갈래와 뜻, `install_text_input_keymap`의 지금 보호(편집 키 24개, 조합 문맥 보호, 문맥 없는 등록의 거절)를 바꾸지 않는다.
   - 새 부품은 자기 타입과 사건을 가진다. 이름은 네가 정한다(예: `TextArea`, `TextAreaEvent`).
   - `InputBuffer`의 UTF-16·조합 변환을 함께 쓰는 것은 권한다(변환은 한 곳, 접점 3 문서). 한 줄 입력의 줄바꿈 거절이 그대로인 한에서다.
   - `InputError`에 갈래를 더해야 하면 더해도 된다. 경로 밖에서 그 갈래를 모두 가르는 곳이 없음을 확인하고 보고서에 적는다(지금 뷰들은 `to_string()`만 쓴다).
3. **키**
   - **Enter**(조합 아님): 보내기 사건만 낸다. 값을 비우거나 지우지 않는다. 비우기는 호출자가 한다.
   - **Shift+Enter**(조합 아님): 커서 자리에 줄바꿈 하나를 넣는다.
   - **조합 중 Enter·Shift+Enter**: native로 넘긴다. 조합 확정만 일어나고 보내기 사건과 줄바꿈 삽입이 없다(WU-6, T058 규칙).
   - **Escape**(조합 아님): 취소 사건만 낸다. 값을 되돌리지 않는다.
   - **편집**: 한 줄 입력의 편집(Left/Right/Home/End, Shift 선택, Backspace/Delete, Ctrl+A/C/X/V, 클릭·Shift 클릭·끌기 선택)에 더해 Up/Down과 Shift+Up/Down의 줄 사이 이동을 한다.
     - Ctrl+Home/Ctrl+End, PageUp/PageDown을 둘지와 Up/Down이 그리는 줄(감싼 줄)과 논리 줄 가운데 무엇을 따르는지는 네가 정해 표에 적는다.
     - 커서·선택·삭제 단위는 지금처럼 Unicode scalar다.
   - **Tab/Shift+Tab**: 탭 글자를 넣지 않고 영역 안 포커스를 옮긴다(키보드만으로 나갈 수 있어야 한다). 조합 중이면 T058의 포커스 이전 길을 그대로 쓴다.
   - 부품이 쓰지 않는 키(예: Ctrl+Enter)는 앱 바인딩으로 간다.
4. **줄바꿈과 붙여넣기**
   - 값의 줄바꿈은 LF 하나로 둔다. 붙여넣기와 `set_value`의 CRLF와 홀로 있는 CR은 LF로 바꾼다.
     - 이 바꿈을 접점 문서에 적는다.
     - 대화 글은 TC 파일이 아니라서 원문 바이트 보존(I1, WU-7)의 대상이 아니다.
     - 줄바꿈 밖의 글자(탭·제어 문자 포함)는 고치지 않는다.
   - **크기 상한**(ST-3)
     - 값의 상한(바이트)을 네가 제안해 보고서와 접점 문서에 적는다.
     - 넘는 붙여넣기·`set_value`는 전체를 거절하고 이유를 사건으로 낸다. 앞부분만 넣거나 기존 값을 지우지 않는다(한 줄 입력의 `Multiline` 거절과 같은 꼴).
   - 조합 중 플랫폼 붙여넣기 callback은 한 줄 입력처럼 조합을 유지하고 거절한다.
5. **높이와 스크롤**
   - 최소 4줄 높이다. 줄이 늘면 높이가 늘고, 최대 줄 수를 넘으면 세로 스크롤이다.
     - 최대 줄 수는 키트의 설계값으로 네가 제안한다(Zed의 값은 참고서에 없다. [출발점]으로 적는다).
     - 호출자가 최소·최대를 바꿀 수 있게 할지는 네가 정한다.
   - 폭을 넘는 줄은 부품 폭에서 감싼다(가로 스크롤 없음). 감싼 줄의 커서·선택·조합 밑줄이 바른 자리에 그려진다.
   - 커서와 조합은 늘 보이는 범위로 들어온다(입력·이동·붙여넣기 뒤).
   - 휠과 키트 스크롤 막대(T071)로 스크롤한다. 막대를 쓸지는 네가 정해 적는다.
   - 후보 창 경계(`bounds_for_range`)는 감싼 줄과 스크롤을 반영하고 내용 영역 안으로 제한한다. 마지막 paint 전에는 `None`이다(T058과 같음).
6. **키 보호**
   - 새 부품은 지금 `HbsTextInput` 문맥(과 조합 중 `composing`)을 함께 가진다. 그래서 앱 키의 조합 중 보호가 그대로 적용된다.
   - 여러 줄에만 필요한 편집 키(Shift+Enter, 결정 3에서 더한 키)의 `NoAction` 보호는 새 부품만의 더 좁은 문맥에 둔다. 등록은 `install_text_input_keymap` 안에서 한다. **한 줄 입력의 문맥에는 새 보호를 더하지 않는다.**
   - 새 부품에 포커스가 있고 조합 중이 아닐 때 셸 키(`hbs_shell::KEYMAP`)는 지금처럼 action 하나로 잡혀야 한다. 조합 중이면 비어야 한다.
   - 실행 파일이 새 함수를 부를 필요가 없어야 한다.
7. **포커스와 접근성**
   - 포커스 테두리(`border.focused`), 비활성(`set_disabled`의 지금 규칙: 조합 로컬 확정 뒤 입력 거절), 자리표시 글자, 커서·선택 토큰은 한 줄 입력과 같다.
   - 포커스 이전과 조합 확정은 T058의 창별 현재 입력 길에 함께 든다. 한 줄 입력과 여러 줄 입력 사이를 오가도 남은 조합이 한 번만 확정된다.
   - 키보드만으로 들어가고, 쓰고, 보내고, 나갈 수 있다.
   - 화면 낭독기(UIA) 지원은 이번 범위가 아니다. 지원한다고 쓰지 않는다.
   - 시험이 볼 수 있게 마지막 그리기의 상태를 낸다(한 줄 입력의 `frame()` 꼴): 외곽, 줄 수, 보이는 줄 범위, 스크롤 자리, 커서·조합 경계, 포커스·비활성
8. **비용**(PF-1, R2)
   - 입력·조합·모양·폭이 바뀔 때만 다시 배치한다. 바뀐 줄만 다시 배치하기를 권한다. render는 보관한 배치를 쓴다.
   - 보이는 범위 밖의 줄은 그리지 않는다.
   - 상한 크기의 값에서 한 글자 입력·그리기 시간을 T058처럼 재서 보고서에 적는다(시험 플랫폼, 목표 단정 없음. 실제 R2는 사용자 확인).
9. **견본**: `examples\gallery.rs`에 새 부품을 더한다.
   - 보내기·취소 사건과 확정 값(줄바꿈을 보이는 꼴로)을 견본 안에 적어 사용자가 비교할 수 있게 한다.
   - 기존 견본의 부품과 시험(`test = true`)은 그대로 돈다.
10. **접점 문서**: `docs\interfaces\hbs_ui.md`에 새 절을 둔다.
    - 표면, 사건, 키 표, 줄바꿈·크기 규칙, 높이·스크롤, 키 보호 문맥
    - 포커스 이전, 비용, 알려진 한계(T058 결정 6의 한계가 여기에도 있는지), 견본과 시험 자리
    - T058 절은 고치지 않는다. 바뀐 사실이 있으면 한 줄 참조만 단다.
11. **담당과 리뷰.** 담당은 dev-b(UI)다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 3절(창·입력·화면 읽기 금지), 4절 규칙 4, 8절, 9절
- `docs\spec\ux.md` 8절·8.1절(입력란, 입력란과 IME, 진행 중 추가 입력)
- `docs\spec\zed-reference.md` 4.1절(입력란)
- `docs\architecture\quality-rules.md` WU-5·WU-6·WU-7, PF-1, R2·R6, ST-3, TS-1
- `docs\interfaces\hbs_ui.md` "T058 추가: 한 줄 입력창" 전부(키와 등록 의무, 포커스 이전과 native 완료 한계, 그리기와 비용, gpui 근거), 콤보박스 절, 스크롤 막대 절(T071)
- 조율 폴더 `tasks\T058-text-input\report-r1.md`·`report-r2.md`(IME 점검표와 근거), `notes\drafts\ai-panel-brief.md`
- `crates\hbs_ui\src\text_input.rs`, `input_buffer.rs`, `input_keymap.rs`, `text_input_tests.rs`, `focus.rs`, `scrollbar.rs`, `examples\gallery.rs`

## 제약

### 수정 가능 경로
- crates/hbs_ui/**
- docs/interfaces/hbs_ui.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_ui.md (새 절 하나와 T058 절의 한 줄 참조. 다른 절은 그대로)

### 접점
- 쓰는 접점: 위젯 키트(접점 3)의 한 줄 입력·포커스·스크롤 막대·모양 객체
- 제안할 접점: 접점 3에 여러 줄 입력 부품(새 절). AI-1c가 쓴다

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main): `hbs_ui`의 일반 의존 gpui, dev 의존 gpui `test-support`·`gpui_platform`(견본 `gallery`의 실제 창)으로 충분하다. 시험은 지금 `text_input_tests.rs`처럼 시험 플랫폼의 IME 사건을 쓴다.

### 범위 밖
- 대화 패널 뷰(AI-1c), 실행 파일, 다른 뷰
- 한 줄 입력의 동작·사건·오류·키 보호의 변경
- 맞춤법 검사, 자동완성·@-mention, 서식 있는 글, undo 이력(한 줄 입력에도 없다)
- 화면 낭독기(UIA)

### 그 밖의 제약
- **경로 밖의 기대를 지킨다**(문제 3)
  - 뷰 넷과 `ComboBox`가 쓰는 한 줄 입력의 표면이 그대로다.
  - `hbstudio`의 키 보호 시험 둘(`tests.rs`의 bindings·composing 시험)과 assembly 시험의 한글 조합 시험이 그대로 통과한다.
  - T108이 먼저 병합되면 gate가 그 시험을 함께 돈다.
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·클릭·IME 사건은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다(`AGENTS.md` 3절). 견본을 띄우지 않는다.
- **시험 글자**: 개인 정보 대신 "한글", "한", "글", "abc", "A😀한Z" 같은 가짜 글자만 쓴다(T058과 같음).
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 구조, 타입, 배치 자료, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 변경은 `crates/hbs_ui/**`와 접점 3 문서의 새 절(과 한 줄 참조)뿐이다. 매니페스트·lock이 그대로다.
2. **한 줄 입력 그대로**(결정 2): `text_input_tests.rs`, `combobox_tests.rs`, 키트의 다른 시험, 뷰 넷의 시험, `hbstudio`의 시험이 뜻을 바꾸지 않고 통과한다. 한 줄 입력의 `HbsTextInput` 문맥에 새 바인딩이 없다.
3. **키**(결정 3)
   - 비조합 Enter는 보내기 사건 하나이고 값은 그대로다.
   - Shift+Enter는 커서 자리에 LF 하나다.
   - 조합 중 Enter·Shift+Enter는 사건도 줄바꿈도 없고, native 확정만 반영된다(시험 플랫폼의 IME 사건 순서로).
   - Escape는 취소 사건이다.
   - Up/Down이 정한 규칙대로 줄을 오간다.
   - Tab은 탭 글자 없이 포커스를 옮긴다.
4. **IME**(T058 규칙)
   - 여러 줄 값의 둘째 줄 이후에서 조합·확정·취소의 UTF-16 범위가 맞다.
   - 한글 음절과 BMP 밖 문자를 쪼개지 않는다.
   - 조합 중 Tab·다른 입력 클릭으로 남은 조합이 한 번만 확정된다(한 줄 입력과 오가는 경우 포함).
   - 조합 중 앱 바인딩이 반응하지 않는다.
5. **줄바꿈·크기**(결정 4)
   - CRLF·CR이 든 붙여넣기가 LF로 들어간다.
   - 상한을 넘는 붙여넣기는 전체 거절이고 값이 그대로다.
   - 조합 중 붙여넣기 callback은 거절되고 조합이 남는다.
6. **높이·스크롤**(결정 5)
   - 빈 값은 4줄 높이다. 줄이 늘면 높이가 늘고, 최대를 넘으면 스크롤하며 커서가 보이는 범위에 있다.
   - 긴 줄이 감기고, 감싼 줄의 커서·조합 경계가 맞다.
   - 후보 경계가 스크롤을 반영한다.
7. **키 보호**(결정 6)
   - 새 부품(조합 아님)에서 셸 키가 action 하나로 잡히고, 조합 중에는 비어 있다.
   - 새 편집 키의 보호는 새 문맥에만 있다.
   - `install_text_input_keymap`의 문맥 없는 등록 거절과 바인딩 수 불변 시험이 그대로다.
8. **포커스·비활성**(결정 7): 키보드만으로 들어가고, 쓰고, 보내고, 나간다. 비활성이면 입력을 거절한다. `frame()`류의 상태가 그 결과를 보인다.
9. **비용**(결정 8): 상한 크기 값에서의 한 글자 입력·그리기 시간이 보고서에 있다. 보이는 줄만 그린다.
10. **견본**(결정 9): `gallery`가 새 부품과 사건 기록으로 컴파일·시험된다.
11. **사용자 확인 필요 점검표**(15분, 견본 `gallery`의 release와 메모장을 나란히 둔다)
    - 시험 글자: "한글", "한", "글", "abc", "A😀한Z"
    - 메모장과 같은 순서로 조작하고 "같음/다름/확인 못함"을 적는다. 메모장의 Enter는 줄바꿈이므로 보내기는 견본의 사건 기록으로 본다.
    - 볼 것
      1. ㅎ→하→한, ㄱ→그→글, Space. 표시와 확정 값의 분리
      2. "한" 조합 중 Enter: 조합만 확정되고 보내기 기록이 없다. 다음 Enter에 보내기 기록
      3. "한" 조합 중 Shift+Enter, 조합이 끝난 뒤 Shift+Enter: 글자 중복 없음, 줄바꿈은 조합 밖에서만
      4. "한" 조합 중 Tab·Shift+Tab, 한 줄 입력 클릭, 같은 입력의 다른 줄 클릭
      5. "한" 조합 중 다른 창으로 갔다가 돌아와 "글" 입력(T058의 알려진 한계와 비교)
      6. 메모장에서 여러 줄을 복사해 붙여넣기: 줄 수가 같고 기록의 값에 CR이 없다
      7. 4줄을 넘게 써서 높이가 늘고 최대에서 스크롤로 바뀜. 휠·막대, 끝에서 입력할 때 커서가 보임
      8. 마지막 줄과 스크롤한 뒤의 첫 줄에서 조합할 때 후보 창 자리, 한자 변환
      9. Up/Down/Home/End와 정한 키, Shift 선택의 여러 줄, Ctrl+A/C/X/V
      10. 높은 DPI(배율 150%)와 두 글자 역할, 긴 줄의 감기
12. **보고**: 보고서에 다음을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.
    - 키 표, 줄바꿈·크기 상한과 근거, 최소·최대 줄 수와 근거
    - 새 문맥과 보호 키, `InputError`에 더한 갈래와 그 확인
    - 측정, 시험의 수와 시간, gate의 시간

## 추측 금지

- 시험 플랫폼의 IME 사건 순서가 실제 Microsoft 한국어 입력기의 순서와 같다고 쓰지 않는다. 실제 동작은 사용자 확인이다.
- Zed의 최대 높이·스크롤 동작을 확인된 사실처럼 쓰지 않는다(참고서에 없다).
- 화면 낭독기 지원을 주장하지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T110-multiline-input\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T110-multiline-input\brief.md`
- 창의 마지막 줄: `REPORT T110 r1 <커밋> gate=PASS|FAIL`

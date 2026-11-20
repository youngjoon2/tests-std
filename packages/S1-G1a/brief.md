# S1-G1a hbs_ui 편집기 위젯과 찾기 막대 구현
- package: S1-G1a | 단계: 1 | 물결: 1(G) | 차선: G

## 문제

계약 46의 골격이 main에 있다. `hbs_ui::editor`의 `DocumentEditor`와 찾기 막대는 본문이 필요한 자리에서 `EditorError::NotInThisStage`를 돌려주고, 골격의 render는 그 오류의 글만 그린다. 2단계의 원문 뷰와 1단계의 셸 문서 탭이 이 위젯을 기다린다.

## 목표

- 편집기 위젯과 찾기 막대가 계약 46(`docs\interfaces\hbs_ui.md`의 편집기 절과 두 입력 절)대로 동작한다. `EditorError::NotInThisStage`가 없어진다.
- 계획 1.3절의 S1-G1a 칸(편집기 frame 기록, 편집기 사례, 한 입력 핵심의 표 시험, 키 표, gallery의 편집기 항목)이 시험으로 닫힌다.

## 필독

- `D:\hbstudio-wt\coord\packages\S1-CG\plan.md`: G 차선의 계약 계획. 1.3절(수용 칸과 시험 묶음), 1.4절(gallery), 6.2절의 이 꾸러미 행, 그리고 아래 문서가 가리키는 계획의 절.
- `D:\hbstudio-wt\coord\packages\S1-CG\decisions.md` 전체(주도 세션의 결정. 계약 문서와 다르면 결정이 맞다. 5~7절은 계약 46의 편집 규칙과 읽기의 확인이다).
- `docs\interfaces\hbs_ui.md`: 계약 46의 편집기 절(46.3~46.13과 46.21~46.23), 입력 핵심과 IME 절, 계약 3의 보장
- `docs\spec\zed-reference.md` 8절과 11절, `docs\spec\ux.md` 4절과 9절
- `crates\hbs_ui\src\input_buffer.rs`, `input_focus.rs`, `input_keymap.rs`, `scrollbar.rs`, `list.rs`와 그 시험(한 입력 핵심을 어떻게 쓰는지)
- `crates\hbs_ui\src\fixtures\`(`text`, `cases`, `keys`)와 `tests\support\`의 하네스
- `AGENTS.md` 11절과 12절(Rust 방식, 시험 규칙), `tools\README.md`의 금지 API와 fixture 경로 규칙.

## 계약과 접점

- 공개 표면(시그니처, 파생 trait, 오류 갈래, 상수, 키 표)은 계약 그대로다. `NotInThisStage` 갈래만 없앤다. 표면을 바꿔야 한다면 멈추고 보고한다.
- `src\fixtures\`, `tests\support\`, `tests\surface\`, `tests\fixture\`, `tests\<크레이트>.rs`, `examples\gallery\main.rs`, `docs\`, 매니페스트는 고칠 수 없다(범위 밖). fixture나 사례가 규칙과 맞지 않아 보이면 고치지 말고 보고한다.
- 의존성 변경은 없다.
- 창은 띄우지 않는다. 시험은 gpui의 창 없는 시험 플랫폼에서 돈다. gallery는 빌드와 창 없는 시험만 한다.

## 범위 밖

- picker, 표, 트리, 모달, 탭(S1-G1b). 셸(S1-G2). 문서 서비스(S1-G3).
- 언어 도움(완성, 진단, outline, 토큰 색은 계약 28과 2단계), 여러 캐럿.

## 수용 기준

1. `editor_cases()`의 모든 사례를 기록하는 주인과 함께 위젯에 재생하면 요청, 결과 바이트, 선택, `Rejected`가 손으로 적은 기대와 같다(계획 1.3절의 IME 묶음과 포인터 묶음 포함).
2. 편집기 frame 기록 시험이 계획 1.3절 첫 칸의 항목을 모두 본다: 5만 줄 원본에서 보이는 줄만 그리고 만드는 것, 캐럿·선택·조합·일치 사각형이 보기 영역 안, 여백의 줄 번호, 캐럿 드러내기, 탭과 홀로 선 CR의 자리, 가로 폭, 마지막 줄을 맨 위로, 그려진 일치만, 글꼴 12·16·24와 두 테마.
3. `utf16_reject_cases()`를 `TextInput`과 `DocumentEditor`에 돌리면 둘이 같은 범위를 같은 `InputError`로 거부하고 아무것도 바꾸지 않는다.
4. `EDITOR_KEYMAP`과 `FIND_BAR_KEYMAP`의 줄마다 그 동작을 한다. G-3의 두 시험이 통과한다. 표에 없는 키는 소비하지 않고 앱의 바인딩에 닿는다. 찾기 입력에 포커스가 있는 동안 `EDITOR_KEYMAP`의 줄은 동작하지 않는다.
5. gallery의 편집기 항목이 계획 1.4절대로 그려지고, 그 파일의 `#[cfg(test)]` 모듈이 항목의 사건을 본다.
6. `input_buffer.rs`와 `input_focus.rs`에는 더한 것만 있고, 기존 입력 시험이 고치지 않은 채 통과한다. 계획 5장의 확인할 문장 5(편집기가 `scrollbar.rs`와 `list.rs`를 고치지 않고 두 축의 스크롤 막대를 쓴다)를 처음에 확인해 보고한다. 맞지 않으면 멈추고 보고한다.
7. `hbs_ui`에 `EditorError::NotInThisStage`가 없다. `tests\editor\`의 골격 시험은 동작의 시험으로 바뀌었다.
8. gpui 예제(Apache-2.0)를 옮긴 파일이 있으면 `crates\hbs_ui\NOTICE.md`에 그 줄이 있다. S1-G1b가 보고한 NOTICE 줄이 있으면 주도 세션이 따로 넣는다.
9. 핵심 gate가 통과한다(범위 파일의 `crate` 항목인 `hbs_shell`의 시험도 함께 돈다).

## 추측 금지

- 계획, 결정, 계약 문서, `ux.md`, 참고서가 정하지 않은 보이는 동작이나 키를 만나면 지어내지 않고 보고한다.
- 실제 창에서의 모양(글꼴, 색, 위치)은 확인할 수 없다. 확인했다고 적지 않는다. 화면을 띄우거나 읽지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-G1a\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --all-features --all-targets -p <크레이트>`(링크 없음)로 확인하고, 끝에 시험 빌드와 핵심 gate를 돌린다. worktree 안에서 cargo는 한 번에 하나만 돈다.

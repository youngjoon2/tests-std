# S1-G1b hbs_ui picker, 표, 트리, 모달, 탭 넓힘 구현
- package: S1-G1b | 단계: 1 | 물결: 1(G) | 차선: G

## 문제

계약 46의 골격이 main에 있다. `hbs_ui`의 `Picker`, `Table`, `Tree`, `Modal`과 넓어진 `TabBar`는 본문이 필요한 자리에서 `NotInThisStage` 갈래를 돌려준다(대조기 `match_label`처럼 계획이 real로 적은 것은 이미 동작한다). 셸의 명령 팔레트와 문서 탭(S1-G2)이 이 부품들을 기다린다.

## 목표

- 다섯 부품이 계약 46(`docs\interfaces\hbs_ui.md`의 해당 절)대로 동작한다. 이 부품들의 `NotInThisStage` 갈래가 없어진다.
- 계획 1.3절의 S1-G1b 칸(다섯 부품의 frame 기록, picker·트리·표·모달의 키와 대조기 표, gallery의 다섯 항목)이 시험으로 닫힌다.

## 필독

- `D:\hbstudio-wt\coord\packages\S1-CG\plan.md`: G 차선의 계약 계획. 1.3절(수용 칸과 시험 묶음), 1.4절(gallery), 6.2절의 이 꾸러미 행, 그리고 아래 문서가 가리키는 계획의 절.
- `D:\hbstudio-wt\coord\packages\S1-CG\decisions.md` 전체(주도 세션의 결정. 계약 문서와 다르면 결정이 맞다. 5~7절은 계약 46의 편집 규칙과 읽기의 확인이다).
- `docs\interfaces\hbs_ui.md`: 계약 46의 picker, 표, 트리, 모달, 탭 절(46.14~46.20)과 목록·콤보 상자 절, 계약 3의 보장과 기존 탭 표면
- `docs\spec\zed-reference.md` 9.2절과 10절, `docs\spec\ux.md`의 해당 절(2.1, 7.1, 9)
- `crates\hbs_ui\src\list.rs`, `combo_box.rs`, `tabs.rs`, `scrollbar.rs`와 그 시험
- `crates\hbs_ui\src\fixtures\`(`picker`, `rows`)와 `tests\support\`의 하네스
- `AGENTS.md` 11절과 12절(Rust 방식, 시험 규칙), `tools\README.md`의 금지 API와 fixture 경로 규칙.

## 계약과 접점

- 공개 표면(시그니처, 파생 trait, 오류 갈래, 상수, 키 표)은 계약 그대로다. `NotInThisStage` 갈래만 없앤다. 표면을 바꿔야 한다면 멈추고 보고한다.
- `src\fixtures\`, `tests\support\`, `tests\surface\`, `tests\fixture\`, `tests\<크레이트>.rs`, `examples\gallery\main.rs`, `docs\`, 매니페스트는 고칠 수 없다(범위 밖). fixture나 사례가 규칙과 맞지 않아 보이면 고치지 말고 보고한다.
- 의존성 변경은 없다.
- 창은 띄우지 않는다. 시험은 gpui의 창 없는 시험 플랫폼에서 돈다. gallery는 빌드와 창 없는 시험만 한다.

## 범위 밖

- 편집기 위젯과 찾기 막대(S1-G1a). `input_*.rs`(S1-G1a). 셸(S1-G2).
- `crates\hbs_ui\NOTICE.md`는 S1-G1a의 범위다. gpui 예제를 옮긴 파일이 있으면 그 줄을 보고서의 "리드에게 요청"에 적는다.

## 수용 기준

1. 다섯 부품의 frame 기록 시험이 계획 1.3절의 S1-G1b 칸을 모두 본다: 5만 항목에서 만드는 행이 보기 영역으로 묶임, 활성·사용 불가·선택·펼침·저장 안 됨·닫기 표시의 기록, 포인터가 올라간 저장 안 된 탭이 표시를 지킴, 보이지 않는 쪽의 저장 안 된 탭이 넘김 컨트롤에 표시됨, 모달이 포커스를 가둠.
2. picker, 트리, 표, 모달의 키 시험과 `PICKER_KEYMAP`의 G-3 두 시험이 통과한다. picker 안의 `tab`을 조합이 있을 때와 없을 때 본다. `match_cases()`와 `order_cases()`의 대조기 표 시험이 통과한다.
3. gallery의 다섯 항목(`picker.rs`, `table.rs`, `tree.rs`, `modal.rs`, `tabs.rs`)이 계획 1.4절대로 그려지고, 항목 파일마다 `#[cfg(test)]` 모듈이 항목의 사건을 본다.
4. 기존 탭 시험이 고치지 않은 채 통과한다. 계약 46이 일부러 바꾼 동작(넘김 뒤 포커스, 결정 5절 B1)은 계약 문서대로다.
5. 다섯 부품에 `NotInThisStage`가 없다. `tests\picker\`, `tests\table\`, `tests\tree\`, `tests\modal\`, `tests\tabs\`의 골격 시험은 동작의 시험으로 바뀌었다.
6. 핵심 gate가 통과한다(범위 파일의 `crate` 항목인 `hbs_shell`의 시험도 함께 돈다).

## 추측 금지

- 계획, 결정, 계약 문서, `ux.md`, 참고서가 정하지 않은 보이는 동작이나 키를 만나면 지어내지 않고 보고한다.
- 실제 창에서의 모양(글꼴, 색, 위치)은 확인할 수 없다. 확인했다고 적지 않는다. 화면을 띄우거나 읽지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-G1b\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --all-features --all-targets -p <크레이트>`(링크 없음)로 확인하고, 끝에 시험 빌드와 핵심 gate를 돌린다. worktree 안에서 cargo는 한 번에 하나만 돈다.

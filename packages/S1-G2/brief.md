# S1-G2 hbs_shell 문서 탭, 명령 팔레트, 저장 안 됨 확인 구현
- package: S1-G2 | 단계: 1 | 물결: 2(G) | 차선: G

## 문제

계약 46의 셸 골격이 main에 있다. `hbs_shell`의 문서 탭, 명령 팔레트, 저장 안 됨 확인은 본문이 필요한 자리에서 `TabError`와 `ShellError`의 `NotInThisStage`를 돌려준다. 키트의 picker, 모달, 넓어진 탭(S1-G1b)은 main에 있다. 2단계의 조립이 이 셸을 기다린다.

## 목표

- 문서 탭, 명령 팔레트, 저장 안 됨 확인이 계약 46(`docs\interfaces\hbs_shell.md`)대로 동작한다. `TabError`와 `ShellError`의 `NotInThisStage`가 없어진다.
- 계획 1.3절의 S1-G2 칸(탭, 팔레트)이 시험으로 닫힌다.

## 필독

- `D:\hbstudio-wt\coord\packages\S1-CG\plan.md`: G 차선의 계약 계획. 1.3절(수용 칸과 시험 묶음), 1.4절(gallery), 6.2절의 이 꾸러미 행, 그리고 아래 문서가 가리키는 계획의 절.
- `D:\hbstudio-wt\coord\packages\S1-CG\decisions.md` 전체(주도 세션의 결정. 계약 문서와 다르면 결정이 맞다. 5~7절은 계약 46의 편집 규칙과 읽기의 확인이다).
- `docs\interfaces\hbs_shell.md` 전체(계약 4와 계약 46), `docs\interfaces\hbs_ui.md`의 picker, 모달, 탭 절
- `docs\spec\zed-reference.md` 9절과 10절, `docs\spec\ux.md` 2.1절과 7.1절
- `crates\hbs_shell\src\fixtures\`와 `tests\support\`의 하네스, 기존 셸 시험
- `AGENTS.md` 11절과 12절(Rust 방식, 시험 규칙), `tools\README.md`의 금지 API와 fixture 경로 규칙.

## 계약과 접점

- 공개 표면(시그니처, 파생 trait, 오류 갈래, 상수, 키 표)은 계약 그대로다. `NotInThisStage` 갈래만 없앤다. 표면을 바꿔야 한다면 멈추고 보고한다.
- `src\fixtures\`, `tests\support\`, `tests\surface\`, `tests\fixture\`, `tests\<크레이트>.rs`, `examples\gallery\main.rs`, `docs\`, 매니페스트는 고칠 수 없다(범위 밖). fixture나 사례가 규칙과 맞지 않아 보이면 고치지 말고 보고한다.
- 의존성 변경은 없다.
- 창은 띄우지 않는다. 시험은 gpui의 창 없는 시험 플랫폼에서 돈다. gallery는 빌드와 창 없는 시험만 한다.

## 범위 밖

- 키트 부품(`hbs_ui`). 문서 서비스(`hbs_workspace`). 조립과 실행 파일(2단계).
- 배치에 탭을 저장하는 일, 창을 닫을 때의 확인(2단계).

## 수용 기준

1. 탭 시험이 계획 1.3절 물결 2의 탭 칸을 모두 본다: 열기·활성·제목과 저장 안 됨의 바뀜이 `Shell::frame()`과 `Shell::tabs()`에 나타남, 탭을 누르면 그 뷰에 포커스, 띠 안의 화살표와 넘김의 포커스, 뷰 안에서 `ctrl-pagedown`과 `ctrl-pageup`, 깨끗한 탭 닫기, 저장 안 된 탭 닫기의 확인과 세 답의 결과, `저장` 뒤의 두 번째 닫기 요청, `ctrl-w`·`ctrl-f4`·`ctrl-s` 키 사건, 닫은 뒤 앞의 활성 탭, 지운 뷰에 포커스가 남지 않음, 등록한 가운데 패널이 문서 탭 곁에서 동작, 배치 상태 판 1의 왕복에 문서 탭 id가 없음.
2. 팔레트 시험이 계획 1.3절 물결 2의 팔레트 칸을 모두 본다: `ctrl-shift-p`와 `f1`로 열고 닫기, 입력 처리기로 친 글이 거름, `enter`는 팔레트가 닫히고 포커스가 돌아온 뒤 실행, `Shell` 메서드를 부르는 명령이 panic 없이 실행, 쓸 수 없는 명령은 이유와 함께 보이고 실행되지 않음, 쓸 수 있는지의 검사가 활성 탭을 받음, 검색어의 한글 조합이 키를 막음, `KEYMAP`의 G-3 두 시험, `palette_cases()`의 차례.
3. 탭 제목과 툴팁 첫 줄의 한 줄 규칙(결정 6절 f, 7절)과 `add_command`의 검사 차례(결정 7절)를 시험이 본다.
4. 기존 셸 시험이 고치지 않은 채 통과한다.
5. `hbs_shell`에 `NotInThisStage`가 없다. `tests\tabs\`와 `tests\palette\`의 골격 시험은 동작의 시험으로 바뀌었다.
6. 핵심 gate가 통과한다.

## 추측 금지

- 계획, 결정, 계약 문서, `ux.md`, 참고서가 정하지 않은 보이는 동작이나 키를 만나면 지어내지 않고 보고한다.
- 실제 창에서의 모양(글꼴, 색, 위치)은 확인할 수 없다. 확인했다고 적지 않는다. 화면을 띄우거나 읽지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-G2\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --all-features --all-targets -p <크레이트>`(링크 없음)로 확인하고, 끝에 시험 빌드와 핵심 gate를 돌린다. worktree 안에서 cargo는 한 번에 하나만 돈다.

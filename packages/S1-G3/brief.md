# S1-G3 hbs_workspace 문서 서비스 구현
- package: S1-G3 | 단계: 1 | 물결: 3(G) | 차선: G

## 문제

계약 45의 골격이 main에 있다. `hbs_workspace::Documents`의 열기, 편집, 되돌리기, 다시 하기, 저장, 닫기는 `NotInThisStage` 갈래를 돌려준다(`ids`와 `snapshot`은 동작한다). 2단계의 원문 뷰와 조립이 이 서비스를 기다린다.

## 목표

- 문서 서비스가 계약 45(`docs\interfaces\hbs_workspace.md`)대로 동작한다. 오류 넷의 `NotInThisStage` 갈래가 없어진다.
- 계획 1.3절의 S1-G3 칸(열기, 편집, 되돌리기, 저장의 바이트 시험)이 시험으로 닫힌다.

## 필독

- `D:\hbstudio-wt\coord\packages\S1-CG\plan.md`: G 차선의 계약 계획. 1.3절(수용 칸과 시험 묶음), 1.4절(gallery), 6.2절의 이 꾸러미 행, 그리고 아래 문서가 가리키는 계획의 절.
- `D:\hbstudio-wt\coord\packages\S1-CG\decisions.md` 전체(주도 세션의 결정. 계약 문서와 다르면 결정이 맞다. 5~7절은 계약 46의 편집 규칙과 읽기의 확인이다).
- `docs\interfaces\hbs_workspace.md` 전체, `docs\interfaces\hbs_text.md`(계약 13: `TextBuffer`의 `apply`, `apply_merged`, `undo`, `redo`)
- `docs\spec\ux.md` 4절, `docs\architecture\quality-rules.md`의 ER-6~ER-8, WU-4, WU-10, TS-3, TS-8, TS-12, RS-1
- `crates\hbs_workspace\src\fixtures\`와 `tests\support\`(빈 폴더, 사건 기록기, 저장 실패 도우미 둘)
- `AGENTS.md` 11절과 12절(Rust 방식, 시험 규칙), `tools\README.md`의 금지 API와 fixture 경로 규칙.

## 계약과 접점

- 공개 표면(시그니처, 파생 trait, 오류 갈래, 상수, 키 표)은 계약 그대로다. `NotInThisStage` 갈래만 없앤다. 표면을 바꿔야 한다면 멈추고 보고한다.
- `src\fixtures\`, `tests\support\`, `tests\surface\`, `tests\fixture\`, `tests\<크레이트>.rs`, `examples\gallery\main.rs`, `docs\`, 매니페스트는 고칠 수 없다(범위 밖). fixture나 사례가 규칙과 맞지 않아 보이면 고치지 말고 보고한다.
- 의존성 변경은 없다.
- 창은 띄우지 않는다. 시험은 gpui의 창 없는 시험 플랫폼에서 돈다. gallery는 빌드와 창 없는 시험만 한다.

## 범위 밖

- 계약 27의 것(파생된 스크립트·계획·검사, 레지스트리, 선택, 작업공간 상태, 설정, 폴더 훑기, 새 문서, 다른 이름으로 저장, 다시 읽기, 파일 감시).
- `hbs_ui`, `hbs_shell`.

## 수용 기준

1. `edit_cases()`의 사례마다: 처음 바이트를 빈 폴더에 쓰고, 열고, 스냅샷 바이트를 견주고, 패치를 적용해 바이트와 바뀐 범위를 견주고, 되돌려 처음 바이트, 다시 하고, 저장하고, 파일을 다시 읽어 기대 바이트와 견준다.
2. 한글과 공백이 든 경로, BOM, CRLF, 섞인 줄바꿈, 끝 줄바꿈 없음이 열기와 저장에서 살아남는다. UTF-8이 아닌 바이트는 자리가 든 열기 오류이고, 한도를 넘는 파일은 `TooLarge`다(결정 4절 5).
3. 임시 파일이 생기기 전에 실패한 저장과 바꾸기 걸음에서 실패한 저장이 모두 대상 바이트(바꾸기의 경우)와 저장 안 됨 표시를 지키고 임시 파일을 남기지 않는다. 오류는 그 걸음을 적는다.
4. 늦게 끝난 저장의 결과가 그 뒤의 편집을 지우지 않는다. 다른 대소문자와 다른 철자의 경로가 한 문서가 된다.
5. `WithPrevious` 합치기, 사건의 차례, 스냅샷의 불변과 같은 `Arc`, 숨은 저장 없음을 시험이 본다(계약 문서의 보장 절). 한 파일에 열기 오류가 둘일 때의 차례를 정하고 보고서에 적는다(결정 8절 2).
6. `hbs_workspace`에 `NotInThisStage`가 없다. `tests\documents\`의 골격 시험은 동작의 시험으로 바뀌었다.
7. 핵심 gate가 통과한다.

## 추측 금지

- 계획, 결정, 계약 문서, `ux.md`, 참고서가 정하지 않은 보이는 동작이나 키를 만나면 지어내지 않고 보고한다.
- 실제 창에서의 모양(글꼴, 색, 위치)은 확인할 수 없다. 확인했다고 적지 않는다. 화면을 띄우거나 읽지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-G3\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --all-features --all-targets -p <크레이트>`(링크 없음)로 확인하고, 끝에 시험 빌드와 핵심 gate를 돌린다. worktree 안에서 cargo는 한 번에 하나만 돈다.

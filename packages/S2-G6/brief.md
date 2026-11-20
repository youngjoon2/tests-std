# S2-G6 2단계 G 물결 2: `hbs_view_settings` (설정 창)
- package: S2-G6 | 단계: 2 | 물결: G 2 | 차선: G

## 문제

설정 창(`hbs_view_settings`)은 계약 49의 표면과 골격만 있다(S2-CGc1). 작업공간 서비스의 설정 읽기(S2-G3)와 쓰기(S2-G3b: `set`, `reset`, 둘째 원인, 앱 폴더 만들기)가 본문을 가졌다. 이 꾸러미가 설정 창의 본문을 채운다. 첫 실행 가능한 앱(S2-G7)이 이것을 기다린다.

## 목표

- `hbs_view_settings.md`가 정한 동작이 진짜 본문이다: 범주와 항목, 검색, 항목마다의 컨트롤, 바뀜이 곧바로 `Settings::set`으로 가는 것, 저장 상태의 낱말, 경로 항목의 쓸 수 있음, 쓸 수 없는 파일의 띠와 꺼진 컨트롤, 디스크에서 바뀐 파일의 띠.
- 크레이트의 `NotInThisStage`가 사라진다.

## 필독

- `docs\interfaces\hbs_view_settings.md` 전체(49.5, 49.6, 사례 목록), `hbs_workspace.md`(설정 읽기와 쓰기, `BrokenFile`의 발췌, 설정 쓰기의 둘째 원인), `docs\spec\ux.md` 11절과 3절, `docs\architecture\quality-rules.md` 2장(설정 표, ST 규칙), `docs\spec\zed-reference.md` 3.2, 3.5.
- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 7.3절, 10.2절의 S2-G6 행. `S2-CG\decisions.md` 13절(모르는 값의 한 꼴, `hbs_view_settings.md` 표의 근거 시험), 21절의 4.
- `D:\hbstudio-wt\coord\packages\S2-G3b\report.md`, `S2-CGb2\report.md`.

## 계약과 접점

- 표면과 동작은 계약 문서와 `ux.md` 11절이 정한다. 계약 문서와 fixture를 고치지 않는다. 다르게 해야 하면 멈추고 보고한다. 결정 17절(G 차선에도): 이 꾸러미가 없앤 골격과 정한 읽기를 `hbs_view_settings.md`에 적는다.
- 화면은 모양을 스스로 적용하지 않는다. 받은 스냅샷으로 그린다. 모델이 거절한 값은 그 칸에 이유와 함께 남고 아무것도 저장되지 않는다.
- 설정 쓰기의 둘째 원인(실패한 걸음, 남은 임시 파일)을 `저장하지 못함: {원인}`과 함께 보인다(결정 21절의 4. 꼴은 `hbs_workspace.md`의 접근자). `BrokenFile`의 발췌는 `Option<&Excerpt>`이고 줄과 칸을 이 화면의 꼴로 옮긴다.
- 앱 폴더를 얻지 못함(`FolderError`, `S2-CG\decisions.md` 22절): `Unavailable`은 어느 폴더인지와 시스템의 글을 보이고, `NoCall`의 글은 `이 시스템에서 앱 폴더를 물을 수 없음`이다(`no_folder_text`).
- 쓸 수 없는 파일에서는 어떤 값도 사용자의 값처럼 보이지 않는다(값은 `Unknown`, 기본값을 보이지 않는다).
- `hbs_view_settings.md`의 표(항목, 낱말, 키)를 그 문서에서 `include_str!`로 읽어 코드의 상수와 견주는 근거 시험을 둔다(결정 13절).
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래 scratch에서만 쓴다. 실제 사용자 폴더를 쓰지 않는다.
- 시험은 범위의 폴더(`tests\settings`)에 쓴다. 단계 표지 시험은 새 동작의 시험으로 다시 쓴다(결정 9절).
- 같은 main에서 S2-G5(`hbs_view_explorer`)가 다른 worktree(g1)에서 돈다. 범위가 겹치지 않는다.

## 범위 밖

- 작업공간 서비스, 키트, 셸, 조립(S2-G7, 둘째 창을 여는 것과 `설정 파일 열기`의 문서 열기), 탐색 화면.

## 수용 기준

1. `hbs_view_settings.md`의 사례 목록이 시험이다: 계약 27 fixture의 스냅샷마다의 프레임(해석기의 글은 비어 있지 않은지만 견준다), 키 사례, 실제 `Settings`가 scratch 폴더 위에서 `set`을 받아 파일 바이트가 `set_cases()`의 "뒤" 글과 같음, 쓸 수 없는 파일마다의 프레임, 디스크에서 바뀐 파일의 띠, `No(..)` 항목과 그 둘째 원인, 검색.
2. 문서 표의 근거 시험이 있다.
3. 크레이트에 `NotInThisStage`가 없다. 범위의 `crate` 줄로 조립(`hbstudio`)의 시험도 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서, `ux.md`, 참고서, `quality-rules.md`가 정하지 않은 동작, 키, 보이는 낱말을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-G6\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check`로 확인하고 끝에 시험과 핵심 gate를 돌린다.

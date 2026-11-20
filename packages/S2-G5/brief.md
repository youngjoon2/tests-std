# S2-G5 2단계 G 물결 2: `hbs_view_explorer` (탐색 화면)
- package: S2-G5 | 단계: 2 | 물결: G 2 | 차선: G

## 문제

탐색 화면(`hbs_view_explorer`)은 계약 49의 표면과 골격만 있다(S2-CGc1). 작업공간 서비스의 프로젝트 훑기, 파일 종류, 테스트 색인, `unsaved`가 본문을 가졌다(S2-G3, S2-G3b). 이 꾸러미가 탐색 화면의 본문을 채운다. 첫 실행 가능한 앱(S2-G7)이 이것을 기다린다.

## 목표

- `hbs_view_explorer.md`가 정한 동작이 진짜 본문이다: 행(폴더, 링크, 파일, 테스트, 문제), 프로젝트 상태마다의 화면, 키와 포인터(키트 `Tree` 규칙), 활성화가 `Navigator`로 가는 것, 태그 거르기, 비용(백그라운드에서 짓고 낡은 결과를 버림).
- 크레이트의 `NotInThisStage`가 사라진다.

## 필독

- `docs\interfaces\hbs_view_explorer.md` 전체(49.3, 49.4.1, 사례 목록), `hbs_workspace.md`(프로젝트, 내비게이터, 파일 종류, 색인, `unsaved`, 27.26의 읽기), `hbs_ui.md` 46.18(트리의 행 원천), `docs\spec\ux.md` 2.1절과 2.1.3절, 3절, `docs\spec\zed-reference.md`의 프로젝트 패널 절.
- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 7.2절, 10.2절의 S2-G5 행. `S2-CG\decisions.md` 10절(OD-46 (b): 행 원천), 13절(모르는 값의 한 꼴), 21절의 5(열기 실패의 글).
- `D:\hbstudio-wt\coord\packages\S2-G3b\report.md`, `S2-CGb2\report.md`.

## 계약과 접점

- 표면과 동작은 계약 문서가 정한다. 계약 문서와 fixture를 고치지 않는다. 다르게 해야 하면 멈추고 보고한다. 결정 17절(G 차선에도): 이 꾸러미가 없앤 골격과 정한 읽기를 `hbs_view_explorer.md`에 적는다.
- 행과 표는 백그라운드 executor에서 짓고, 낡은 스냅샷 세대, 펼침, 거르기의 결과는 버린다. 완성된 묶음만 전경에서 키트 트리에 준다. `render` 안에서 짓지 않는다(PF-1, PF-3). 행 id는 경로 글이 아니라 항목 번호, 테스트 번호, 스냅샷 세대로 짓는다.
- 모르는 것은 숨기지 않는다: 거르는 중에도 `NotIndexed`, `Unreadable` 테스트 파일과 `Tags::Unknown`인 테스트는 남고 메모를 단다.
- 모르는 값은 `ux.md` 3절의 한 꼴(`이 버전이 모르는 값 {값의 철자}`, 쌍점 없음)로 보인다(결정 13절).
- 열기 실패의 원인 글(결정 21절의 5): `OpenError::LineTooLong`은 `줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트`, `OpenError::Buffer(EditError::Exhausted)`는 `버퍼에 남은 번호가 없음`, 그 밖의 `EditError`는 FB-2의 꼴이다. 이 화면의 `open_error_note`가 그것을 쓴다.
- 시험은 범위의 폴더(`tests\explorer`)에 쓴다. 단계 표지 시험은 새 동작의 시험으로 다시 쓴다(결정 9절). 디스크 없이 `ProjectSnapshot::new`로 짓는다.
- 같은 main에서 S2-G6(`hbs_view_settings`)이 다른 worktree(g2)에서 돈다. 범위가 겹치지 않는다.

## 범위 밖

- 작업공간 서비스, 키트, 셸, 조립(S2-G7), 설정 창.

## 수용 기준

1. `hbs_view_explorer.md`의 사례 목록이 시험이다: `PROJECT_FILES`의 행을 펼침 셋과 거르기 둘로; 기록하는 `Navigator`에 가는 활성화 사건; 프로젝트 상태마다; 잘림, 읽지 못함, 링크, 태그를 모름, 저장 안 됨 행; 열기 실패의 메모(줄 길이와 버퍼 포함).
2. `ProjectSnapshot::new`로 지은 5만 항목의 스냅샷에서 프레임의 빌드 수가 바뀜마다 하나이고 프레임마다는 없으며, 낡은 빌드는 버려진다.
3. 크레이트에 `NotInThisStage`가 없다. 범위의 `crate` 줄로 조립(`hbstudio`)의 시험도 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서, `ux.md`, 참고서가 정하지 않은 동작, 키, 보이는 낱말을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-G5\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check`로 확인하고 끝에 시험과 핵심 gate를 돌린다.

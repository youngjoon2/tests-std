# S2-G2 2단계 G 물결 1: `hbs_view_source` 1부 (원문 뷰)
- package: S2-G2 | 단계: 2 | 물결: G 1 | 차선: G

## 문제

계약 28의 뷰 몫 1부(`docs\interfaces\hbs_view_source.md`, 꾸러미 S2-CGc1 행 2)가 원문 뷰의 표면을 병합했다: 작업공간의 문서를 키트 편집기로 보이고 고치는 뷰. 일부 자리는 단계 표지(`NotInThisStage`)로 답한다. 이 꾸러미가 1부의 본문을 채운다. 사용자가 `.hbt`와 프로젝트 파일을 열어 고치고 저장하는 길이 이것이다(ACC-2.10).

## 목표

- `hbs_view_source.md`가 1부의 몫으로 적은 표지 자리가 본문을 갖는다. 2부(S2-G9)의 몫인 표지는 남는다(문서 7절).
- 문서의 사례 목록(5.4절)이 바이트 시험으로 닫힌다: 실제 `Documents`로 열고, 키 순서를 재생하고, 저장하고, 파일을 다시 읽어 손으로 쓴 바이트와 견준다.

## 필독

- `docs\interfaces\hbs_view_source.md` 전체(특히 1부의 절, 5.4절의 사례 목록, 7절의 단계 표지와 S2-G9의 몫).
- `docs\interfaces\hbs_workspace.md`(문서 서비스), `docs\interfaces\hbs_ui.md` 46.3~46.13(편집기)과 28절(키트 몫), `docs\spec\ux.md` 4.2~4.7절.
- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 1.2절의 "wave 1: 여러 줄 선택과 들여쓰기 …" 행, 5.3~5.5절, 10.2절의 S2-G2 행과 G-16 표(S2-G2 → S2-G9). `S2-CG\decisions.md` 9, 12, 13절.
- `D:\hbstudio-wt\coord\packages\S2-CGc1\report.md`(부록 B의 `hbs_view_source` 소절).

## 계약과 접점

- 표면과 동작은 `hbs_view_source.md`가 정한다. fixture(`src\fixtures\**`), `tests\surface\**`, `tests\fixture\**`, `tests\support\**`, `tests\hbs_view_source.rs`는 고치지 않는다. 계약과 다르게 해야 하면 멈추고 보고한다.
- 시험은 `tests\part1\**`에 쓴다. 행 c1이 그 폴더에 둔 단계 표지 시험은 새 동작의 시험으로 다시 쓴다(S2-CG 결정 9절). S2-G9가 바꿀 것(장식이 없다는 것, `TargetNotInThisStage` 알림, 옮긴 뒤의 줄 id, 두 칸이 아닌 들여쓰기 너비)을 단언하지 않는다(G-16 표).
- 바이트 시험의 경우: 여러 줄 선택, `tab`, `shift-tab`, 잘라내기, 복사, CRLF와 LF가 든 여러 줄 붙여넣기, 주석 토글, 줄 옮기기, 줄 복제, 되돌리기, 다시 하기. 같은 것을 BOM, CRLF, 섞인 줄 끝, 끝 줄바꿈 없음, 한글, 한글과 빈칸이 든 경로로. `.hbt`는 두 칸으로 들여 쓴다. 줄 옮기기는 바이트로 단언한다. 밖에서 `Documents::edit`로 한 변경이 위젯에 `SourceChange::Replaced`로 닿고 캐럿을 지킨다. 친 글자는 어떤 백그라운드 결과보다 먼저 위젯의 원천에 있다.
- 뷰는 스냅샷으로 그리고 render 안에서 계산하지 않는다(AGENTS 11절).
- 시험이 디스크를 쓰면 `hbs_testkit::scratch_dir`로 이 worktree의 `target\` 아래에서만 쓴다.
- `docs\interfaces\hbs_view_source.md`는 이 꾸러미가 끝내는 표지와 단계의 문장, 그리고 계약이 고를 자리를 남긴 곳에서 네가 정한 읽기만 고친다(`S2-C\decisions.md` 17절의 규칙).

## 범위 밖

- 2부(장식, 완성, 빠른 수정, outline: S2-G9), 키트, 작업공간, 다른 뷰, 앱. 매니페스트, lock, 정책, `ux.md`.
- 창을 띄우는 일.

## 수용 기준

1. 문서가 1부의 몫으로 적은 표지 자리가 모두 본문을 갖는다.
2. 5.4절의 사례마다 창 없는 바이트 시험이 있다(위 "계약과 접점"의 목록).
3. 앞 계약과 1단계의 시험이 고치지 않은 채 통과한다.
4. 핵심 gate가 통과한다.

## 추측 금지

- 문서, `ux.md`, 참고서가 정하지 않은 보이는 동작이나 키를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-G2\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check`로 확인하고 끝에 시험과 핵심 gate를 돌린다.

# S2-G4 2단계 G 물결 2: `hbs_shell` 파일 찾기, 창 닫기, 물음, 알림
- package: S2-G4 | 단계: 2 | 물결: G 2 | 차선: G

## 문제

계약 48(`docs\interfaces\hbs_shell.md` 48절, 꾸러미 S2-CGa 행 2)이 셸의 2단계 표면을 병합했다: 파일 찾기 겹창, 창 닫기 확인과 걸린 닫기, 등록자의 물음, 알림, 키 둘, 배치의 글. 배치의 글, 두 키, 알림, 다시 누름은 본문이 있고, 찾기, 창 닫기, 물음은 단계 표지(`NotInThisStage`)로 답한다(48.16). 이 꾸러미가 그 본문을 채운다. 앱 조립(S2-G7)이 이것에 기댄다.

## 목표

- 48.16이 적은 표지 자리(`open_finder`, `set_finder_items`, `finder`, `open_prompt`, `request_close_window`와 그 겹창)가 본문을 갖고, `ShellError::NotInThisStage`가 크레이트에서 사라진다.
- `hbs_shell.md`의 S2-G4 사례 목록(48.15)이 시험으로 닫힌다.

## 필독

- `docs\interfaces\hbs_shell.md` 48절 전체(특히 48.3~48.9, 48.12~48.19), 46절의 겹창·팔레트·탭 규칙, `docs\interfaces\hbs_ui.md`의 고르기 목록(46.16), 모달, 탭.
- `docs\spec\ux.md` 2.1.1~2.1.2절, 3절, 7.1절, `docs\spec\zed-reference.md` 9절, 10절, 16절(파일 찾기).
- `D:\hbstudio-wt\coord\packages\S2-CG\plan.md` 6.3~6.4절, 10.2절의 S2-G4 행. `S2-CG\decisions.md` 1~2절(OD-22, OD-27), 8~12절.
- `D:\hbstudio-wt\coord\packages\S2-CGa\report.md`의 행 2 소절(읽기 아홉, 확인할 것 8).

## 계약과 접점

- 표면과 동작은 `hbs_shell.md` 48절이 정한다. fixture(`src\fixtures\**`), `tests\surface\**`, `tests\fixture\**`, `tests\support\**`, `tests\hbs_shell.rs`는 고치지 않는다. 계약과 다르게 해야 하면 멈추고 보고한다.
- 시험은 범위의 세 폴더(`tests\finder`, `tests\window`, `tests\prompt`)와 소스 안 시험에 쓴다. 행 2가 그 폴더에 둔 단계 표지 시험은 새 동작의 시험으로 다시 쓴다(S2-CG 결정 9절).
- 순위, 상한, 백그라운드 거르기(48.4, 계획 6.3의 2와 3), 걸린 닫기가 언제나 끝남(계획 6.3의 6), 층이 닫힐 때의 포커스(`ux.md` 2.1.1)를 따른다. render 안에서 거르거나 정렬하지 않는다.
- 셸은 파일을 열거나 저장하거나 창을 스스로 닫지 않는다(계획 6.3의 "Must not assume").
- 계획 6.3의 13(복원한 상태가 없는 패널 id를 가리킬 때 `탭: 다음 탭`, `탭: 이전 탭`이 쓸 수 있어 보이고 아무 일도 하지 않음)은 기존 표면 안에서 고친다: 쓸 수 있는지를 활성화할 수 있는 항목으로 센다.
- `docs\interfaces\hbs_shell.md`는 이 꾸러미가 끝내는 표지와 단계의 문장, 그리고 계약이 고를 자리를 남긴 곳에서 네가 정한 읽기만 고친다(`S2-C\decisions.md` 17절의 규칙을 G 차선에도 쓴다).

## 범위 밖

- 키트(`hbs_ui`), 작업공간, 뷰, 앱. 매니페스트, lock, 정책, `ux.md`와 참고서.
- 창을 띄우는 일. 실제 창의 닫기 단추와 시스템 닫기는 소유자 화면 확인표로 간다.

## 수용 기준

1. 48.16이 적은 표지 자리가 모두 본문을 갖고 `ShellError::NotInThisStage`가 없다.
2. 48.15의 S2-G4 사례마다 창 없는 시험이 있다.
   - 찾기: 항목과 질의의 순위와 활성 항목, 빈 질의, `FINDER_RESULTS_MAX`보다 많은 일치와 마지막 줄, `FINDER_FOREGROUND_MAX` 위에서 늦게 온 묶음을 버림, `pending` 다음 항목.
   - 창 닫기: 답마다. `모두 저장`은 그 묶음의 모든 탭에 `report_saved`가 오고 더러운 탭이 없을 때만 확정되고, 그 밖의 결과는 `CloseCancelled`로 끝난다. 걸린 닫기 동안의 둘째 요청.
   - 물음: 답, 창이 먼저 닫힘, 겹창 하나 규칙.
3. 1단계와 계약 48의 기존 시험이 고치지 않은 채 통과한다.
4. 핵심 gate가 통과한다.

## 추측 금지

- 48절, `ux.md`, 참고서가 정하지 않은 보이는 동작, 키, 낱말을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-G4\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check`로 확인하고 끝에 시험과 핵심 gate를 돌린다.

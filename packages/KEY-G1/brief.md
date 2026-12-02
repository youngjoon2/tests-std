# KEY-G1 키 등록, 적용 함수, chord, 대기 표시, 키 표시, 벤치 다시 실행 확인 (구현 에이전트, g1)

- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/KEY-G1`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. 이 PC는 공용이다(J122). GUI는 띄우지 않고 창 없는 시험만 쓴다.
- **계약은 정해져 있다.**
  - ADR 0064·0065
  - 계약의 「계약 변경 KEY-C」 절: `hbs_keymap.md`, `hbs_ui.md`, `hbs_shell.md`, `hbs_workspace.md`, `hbs_view_settings.md`, `hbstudio.md`, `hbs_view_run.md`, `hbs_view_review.md`, `hbs_view_conversation.md`
  - `ux.md` 7.1
  - `hbs_keymap` 구현(KEY-N1, main에 있음). `hbs_files` 행 패치(KEY-N2)는 KEY-G2의 몫이고 이 꾸러미는 쓰지 않는다.
  - 판정: J126, J133, J136, J140, J141, J144(`packages\IMP\plan.md`)
  - 검토 메모: `packages\KEY-C\review.md`, `packages\KEY-N1\review.md`

## 이 꾸러미가 하는 일
1. **`hbs_workspace::Keymap` 엔티티.**
   - 로밍 앱 폴더의 `keymap.toml`을 읽는다. 바이트 → `parse_toml` → `decode_keymap` → `effective`다. 한도 `KEYMAP_MAX_BYTES`를 지킨다.
   - 스냅샷과 사건을 낸다. 스냅샷의 표는 「지은 표」다.
   - 읽는 때는 계약대로다. 쓰기는 KEY-G2의 몫이다.
2. **셸의 등록.**
   - 동작 id와 gpui 동작을 잇고, 유효 표를 문맥과 함께 등록한다.
   - 메뉴, 팔레트, 툴팁, Help의 키 목록이 유효 표를 읽는다. `Command::key`를 없앤다.
   - `shown_key`는 스냅샷을 만들 때 한 번 계산하고, render에서 계산하지 않는다(J144 C4).
3. **키트 보호 다시 만들기.** `hbs_ui`의 `replace_key_bindings`(계약 KEY-C 1). 원자적으로 바꾼다.
4. **조립의 적용 함수 하나.**
   - 한 차례로 바꾼다.
   - 사후 확인: 어느 문맥에서든 `ctrl-shift-f12`를 쓰는 묶음은 두 문맥의 `MakeSafe`뿐이어야 한다. 키트의 `NoAction`도 확인에 든다(J133). 확인이 실패하면 앞의 표를 다시 등록한다.
   - 처음 적용이 실패하면 `StartError::Keymap`으로 멈춘다. 다시 등록도 실패하면 앱을 끝낸다.
   - 거절된 표는 배너로만 보인다.
5. **기본 chord.** `ctrl-k ctrl-s`(키 편집기 열기, 편집기 화면은 KEY-G2가 짓는다. 이 꾸러미에서는 명령의 자리만 만든다), `ctrl-k ctrl-o`, `ctrl-k ctrl-c`.
6. **대기 표시.** 상태 표시줄에 `다음 키 대기: {키}`와 `묶인 동작 없음: {키}`를 보인다. 툴팁에는 이어질 묶음을 보인다(계약대로).
7. **벤치 다시 실행 확인(J133).**
   - 벤치 대상의 다시 실행은 키, 단추, 팔레트 어느 길이든 「벤치 다시 실행 확인」 창을 연다(`hbs_view_run.md` KEY-C 5).
   - 지금 벤치 다시 실행을 곧바로 시작하는 시험은 창에 답하도록 고친다.
   - 시뮬레이션은 지금처럼 곧바로 돈다.

## 수용 기준
1. 계약 시험 절의 모든 항목을 덮는다: `hbstudio.md` KEY-C의 8, `hbs_shell.md`, `hbs_ui.md`, `hbs_workspace.md`.
   - 사용자 파일이 없으면 지금의 39줄에 새 chord를 더한 것과 같다.
   - `bind`와 `unbind`의 효과가 보인다.
   - chord가 대기, 맞음, 맞지 않음, 시계 1초(`advance_clock`)에서 계약대로 움직인다.
   - 깨진 파일은 배너로 보이고 바이트가 그대로다.
   - 적용 거절과 앞 표의 유지, 처음 적용 실패를 본다.
2. **잠긴 키의 네 경우(ACC-7.20의 가~라).** chord 대기 중(접두부에 묶음이 있을 때 포함), 한글 조합 중, 모달, 설정 창에서 `ctrl-shift-f12`가 안전 동작을 정확히 한 번 돌린다. 경우마다 따로 시험하고, fixture의 모든 사용자 파일(거절되는 것 포함)로 돌린다.
3. **바이트부터 잇는 시험(J140).**
   - 바이트 → `parse_toml` → `decode_keymap`의 속성 시험(임의의 바이트에서 panic 없음)
   - `syntax.keymap.toml` 사례
   - `literal` 줄
4. **`hbs_keymap` 시험 보강(J144 F1·F2).**
   - 임의의 후보에서 `check_candidate`가 `bind` 행 판정과 같은지 보는 속성 시험
   - 생성기에 `FindBar` 문맥과, 부품 키가 아닌 고정 묶음이 든 카탈로그
5. **정책 표의 손 사본 시험(J144 F5).** 계약 12.2의 정책과 12.3의 기본·고정 묶음을 조립의 카탈로그와 손 사본으로 견준다. `no-key` 동작의 고정 `escape`는 계약이 이름으로 적은 동작에만 있어야 한다.
6. **적합성.** `hbs_keymap`의 키 이름 목록 전체가 `gpui::Keystroke::parse`를 지나고 정규형이 같다. 다른 정규형 둘이 gpui에서 한 키로 겹치지 않는다.
7. **벤치 다시 실행 확인.** 창이 뜨는지, 첫 포커스와 Escape가 [취소]인지, [시작] 전에는 `start_with`를 부르지 않는지, 시뮬레이션은 창 없이 도는지를 창 없는 시험으로 본다.
8. 문서를 고친다: 설명서 「단축키」 머리, 기능 사양서 4.7(「지금 판에서」 칸), 코드 지도, `ux.md`.
9. 핵심 gate PASS.

## 하지 않는 것
- 키 편집기 화면과 녹화, 잠긴 키 (마): KEY-G2
- 편집기·찾기 막대·완성의 키를 유효 표로 옮기는 일: KEY-G3

## 별도 검토
병합 전에 Fable 5.2가 안전 렌즈로 본다(J136). 볼 것은 적용 함수, 사후 확인, 잠긴 키 네 경우, 벤치 다시 실행 확인이다. 보고에 그 검토가 볼 곳을 적는다.

## 보고
마지막 줄은 `REPORT KEY-G1 <커밋> gate=PASS|FAIL`.
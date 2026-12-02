# KEY-C 보고 (수정 회차 2)
- rev: 24 | package: KEY-C | status: done
- branch: pkg/KEY-C | commit: ccd6627b8bf77f36568123de4a06e32c5a7c62e2 | gate: PASS

> 주도 세션이 옮김(요약). 앞 회차는 `report-1.md`, `report-2.md`.

## 변경 요약
- **F1.** `shell.run.rerun`을 `확인이 뒤따름`으로 바꿨다.
  - 대상이 벤치인 다시 실행은 키, 단추, 팔레트 어느 길이든 「벤치 다시 실행 확인」 창을 연다.
    - 첫 포커스와 Escape는 [취소]다.
    - [시작]에는 키가 없고, 무장된 동안에만 켜진다.
    - [시작] 전에는 `Runs::start_with`를 부르지 않는다.
  - 시뮬레이션은 지금처럼 곧바로 돈다.
  - 고친 문서: `hbs_view_run.md`, `hbstudio.md` 9, `ux.md`, ADR 0065 결정 2·3·6, UI-20, ACC-7.20, 기능 사양서.
  - 정책 수는 확인이 뒤따름 7, 키 없음 3, 자유 97이다. 계속과 한 걸음의 근거는 그 줄에 적었다.
- **F2.** 사후 확인은 `cx.key_bindings()`의 모든 묶음을 본다. 키트 보호도 포함한다. `ctrl-shift-f12`를 쓰는 묶음은 두 문맥의 `MakeSafe`뿐이어야 하고, 아니면 앞의 표를 다시 등록한다.
- **F3.**
  - 녹화 창은 설정 창의 대화 상자 층에 뜬다. 그동안 포커스 경로에 `HbsSettings`가 있다.
  - `intercept_keystrokes`는 잠긴 키를 막지 않는다.
  - ACC-7.20을 다섯 경우로 넓혔다. (가)~(라)는 KEY-G1, (마)는 KEY-G2의 몫이다. KEY-G2에도 안전 검토가 붙는다.
- **F4.** `locked.keymap.toml`에 행 여섯을 더했다. 시험 둘(`added`가 잠긴 키를 쓰면 실패, `the_locked_file_applies_no_row`)도 더했다.
- **F5.**
  - 처음 적용이 실패하면 `StartError::Keymap`으로 멈춘다(`키를 등록하지 못함: {원인}`).
  - 다시 등록이 실패하면 앱을 끝낸다. 그때 엔진은 EOF 안전 순서를 탄다.
  - 거절된 표는 배너 `키를 적용하지 못함: {원인}`으로만 보인다.
- **F6.** 네 id의 근거를 줄마다 적었다.
- **J133 7.**
  - `key-missing`의 낱말은 `키 항목 없음`, `action-missing`의 낱말은 `동작 항목 없음`이다.
  - 6절에 「어느 문맥이든」을 적었다.
  - 접두부 차례를 6절과 ADR 0065에 적었다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
읽는 크레이트 열둘의 시험이 2404개 통과했다.

## 리드에게 요청
- KEY-G1 지시에 넣을 것: 벤치 다시 실행 확인, (가)~(라), 사후 확인과 적용 실패의 시험, 지금의 다시 실행 시험을 창에 답하게 고치는 것.
- KEY-G2 지시에 넣을 것: 안전 검토, (마).

REPORT KEY-C ccd6627b8bf77f36568123de4a06e32c5a7c62e2 gate=PASS
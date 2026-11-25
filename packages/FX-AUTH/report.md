# FX-AUTH 보고 (수정 회차 1)
- rev: 16 | package: FX-AUTH | status: done
- branch: pkg/FX-AUTH | commit: 8e0d9ab999f264cfe18efc148a5d0779a6b6dce4 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약
- F1: 고침. main 커밋 `1903d2fb`를 `pkg/FX-AUTH`에 `git merge`로 합쳤다. 병합 커밋은 `8e0d9ab9`이고, 보고한 `3b115650`은 다시 쓰지 않았다.
- 충돌은 `docs/interfaces/hbstudio.md` 한 곳뿐이었다. 두 꾸러미의 절을 모두 살려 이 차례로 두었다.
  1. 49.11.1 (FX-UI2d)
  2. 그 하위 절인 「49.11.1.1 꾸러미 FX-RES」 (main의 글 그대로)
  3. 「49.11.2 `파일: 새 테스트`」 (FX-AUTH의 글 그대로)
- 다른 파일은 자동으로 합쳐졌고 따로 고친 것은 없다: `assembly_commands.rs`, `tests/hbstudio.rs`, `hbs_plan.md`, `hbs_ui.md`.
  - FX-RES의 `COMMANDS_WAVE3`(`#[path]` 모듈 `wave3`)는 `command_titles`에서 FX-AUTH의 `COMMANDS_WAVE2`(29개) 뒤에 이어진다.
  - FX-AUTH의 `파일: 새 테스트` 분기는 `wave2_command`에 그대로 있다.
- 첫 보고의 내용은 `report-r1.md`에 있고 바뀌지 않았다.

## 수용 기준별 근거
fix.md의 기대("두 절이 모두 살아 있는 하나의 트리, 합친 뒤 `scenario::commands`의 명령 수와 `surface` 시험이 함께 맞음")에 대한 근거다. 병합 커밋의 핵심 gate에서 아래 시험이 모두 통과했다.
- `scenario::commands::the_part2_commands_and_part1_are_every_registered_command`: 셈은 `COMMANDS_WAVE2.len()`(FX-AUTH의 29) + FX-RES의 7이다.
- `scenario::commands`의 나머지
- `surface::one_language::*`
- `fx_res::*`
- `fx_auth::*`: `hbstudio`의 8개와 `hbs_workspace`의 8개

## 설계 결정과 이유
- FX-RES의 절은 49.11.1을 넓히는 하위 절이라서 49.11.1 바로 뒤에 둔다. FX-AUTH의 절은 49.11의 새 하위 절이라서 그 뒤에 둔다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2108 file(s) from 65 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 407 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
첫 보고(`report-r1.md`)와 같다. 새로 남은 것은 없다.
- `파일: 새 문서`는 아직 빈 문서다. 골격은 `파일: 새 테스트`로만 나온다.
- 연 폴더 없이 끝내면 선택 기억을 쓰지 않는다.
- 눈으로 확인할 것: 문맥 메뉴의 모양, `menu` 키, ` · 되살림` 라벨, 키워드 폼 행.

## 의존성과 lock 변경
없음.

## 리드에게 요청
첫 보고의 요청 1~3이 그대로 남아 있다.
1. `stage6::author`의 시험을 바꾸고 `파일: 새 문서`를 골격으로 시작하게 할지 정해 달라.
2. 설명서를 갱신해 달라.
3. `ux.md` 7.1에 `shift-f10`·메뉴 키를 적어 달라.

첫 보고의 요청 4(`COMMANDS_WAVE2`와 FX-RES 명령의 행 수 간섭)는 이 병합으로 풀렸다.

REPORT FX-AUTH 8e0d9ab999f264cfe18efc148a5d0779a6b6dce4 gate=PASS

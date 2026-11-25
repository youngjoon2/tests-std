# FX-ENG5 수정 회차 1
- reviewed_commit: 5dfd7d45af2095c13f2cb2da8603ccfae9d56f77 | base: e72b5022421037d49fc8b53b52175fad75f4aae3

보고는 받았다(첫 보고는 `report-r1.md`). 내용의 결함은 없다. 이 회차는 병합 충돌만 다룬다.

## 결함

F1 [주요] `crates/hbs_wire/tests/hbs_wire.rs`, `docs/interfaces/hbs_wire.md`. 같은 때 돈 FX-CLI5(main `28ed0dad`에 병합됨)와 내용 충돌이 난다.
   - FX-CLI5가 더한 것:
     - 시험 모듈 `path_kinds`
     - `hbs_wire.md`의 새 8.4절(입력 경로의 종류)
     - `MASKED_HEADER_FIELDS`의 `inputs[].path_kind`
   - 이 꾸러미도 시험 모듈 `cut_lines`와 `hbs_wire.md`의 새 8.4를 더했다.
   실패 방식: `git merge-tree --write-tree 28ed0dad 5dfd7d45`가 두 파일에서 CONFLICT로 끝난다. 기대는 두 꾸러미의 시험 모듈과 절이 모두 살아 있는 하나의 트리다. 절 번호는 겹치지 않게 다시 매긴다. 합친 뒤 두 꾸러미의 시험(`path_kinds`, `cut_lines`, `pin`, `fx_end`, `headers`)이 함께 통과해야 한다.
   - FX-CLI5가 코드 명령 호스트를 `packs/command/host.rs`로 옮기고 `sim_commands.rs`를 지웠다. 이 꾸러미의 시험이 그 자리에 기대면 함께 맞춘다.

## 이 회차에 허락하는 것

- main의 커밋 `28ed0dad`를 이 가지(`pkg/FX-ENG5`)에 `git merge`로 합치고, 충돌을 네 worktree(`D:\hbstudio-wt\n2`)에서 푸는 것.
- `scope.txt`의 `base`를 `28ed0dad`로 바꿔 두었다.

## 범위의 주의

- 보고한 커밋은 다시 쓰지 않는다. 커밋을 더한다.
- N 차선이다. gpui 크레이트를 짓지 않는다.
- 합친 뒤 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다.

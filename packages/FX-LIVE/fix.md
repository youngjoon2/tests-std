# FX-LIVE 수정 회차 2
- reviewed_commit: 1b7cbb586b199fb8b8a29205e20581a450be3fe4 | base(새): ba225d82fa13f7ba9471ca2958b026b763a1e3d2

회차 1(`report-r2.md`)은 받았다. 주도 세션이 main에 병합한 뒤 전체 시험에서 아래가 나와 병합을 되돌렸다(push하지 않았다).

## 결함

F6 [주요] main과의 의미 충돌.
- 그사이 main에 FX-PAUSE, FX-HALTCLK, FX-SAFE2가 들어갔다. FX-PAUSE의 새 시험은 `c::DebugStart`를 `inspect` 없이 짓는다.
- 실패 방식: `1b7cbb58`을 main `ba225d82`에 병합하면 `cargo test --workspace --all-features`가 `hbs_cli`의 시험 대상 `hbs_cli`를 짓지 못한다.
  - 오류는 `error[E0063]: missing field 'inspect' in initializer of 'hbs_wire::control::DebugStart'`이고, 자리는 `let mut debug = c::DebugStart {`(276행)다.
  - 기대는 병합한 트리의 모든 시험이 지어지고 통과하는 것이다.
- 하는 일:
  - 범위 파일의 base가 `ba225d82fa13f7ba9471ca2958b026b763a1e3d2`로 바뀌었다. 이 회차에서는 그 커밋을 가지에 `git merge`하는 것을 허용한다. fetch, rebase, 보고한 커밋 다시 쓰기는 하지 않는다.
  - 병합에 글자 충돌이 나면 두 쪽을 모두 지키도록 편집 도구로 푼다.
  - FX-PAUSE의 시험(`crates/hbs_cli/tests/fx_pause/`, 범위 안)과 그 밖에 병합으로 들어온 짓기 자리를 새 필드에 맞춘다. 기대는 바꾸지 않는다.
  - FX-HALTCLK(시뮬레이션의 멈춤 동안 가상 시계가 섬)이 FX-LIVE의 들여다보기 시험에 닿는지도 본다.
  - 핵심 gate에 더해, 병합한 트리에서 `.\tools\cargo.ps1 test -p hbs_cli --all-features '--' --skip nothing`처럼 `hbs_cli` 시험 대상 전부가 지어지고 통과하는지 확인한다. gate가 고르지 않는 대상도 포함한다. 결과를 보고에 적는다.

## 하는 법

- 같은 worktree와 가지(`pkg/FX-LIVE`)에 커밋을 더한다.
- 핵심 gate를 새 범위 파일로 다시 통과시킨다.
- `report.md`를 새로 쓴다. 「변경 요약」의 맨 앞에 F6에 한 일을 적는다.

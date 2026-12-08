# 주도 세션의 절차

`D:\hbstudio`에서 연 Claude 세션이 일하는 방법이다. 소유자가 2026-12-08에 절차를 줄이게 했다(「과정자체가 문제」, 「효율화좀하자」). 지금 상태는 보드 `D:\hbstudio-wt\coord\BOARD.md`에 있다. 앞의 절차(꾸러미의 지시서, 보고서, 되풀이하는 gate와 검토)는 이 파일의 git 이력에 있고 쓰지 않는다.

## 1. 일하는 순서

1. **기능 하나를 고른다.** 단위는 사람이 써 볼 수 있는 기능이다. 문서만, gate만, 시험만의 일을 따로 만들지 않는다.
2. **에이전트 하나가 끝까지 만든다.** 작은 것은 주도 세션이 직접 고친다. 띄우는 글은 열 줄 안쪽이다: 목표, 지킬 것, 끝의 기준. 큰 설계가 걸리면 소유자에게 묻는다.
3. **만드는 동안에는 고친 것에 닿는 시험만 돌린다.** 새 시험은 사람이 쓰는 동작을 보는 것 몇 개다.
4. **병합하고 전체 gate를 한 번 돌린다.** PASS면 push한다. 실패하면 원인을 고치고 다시 돌린다. 전체 gate가 도는 동안 `D:\hbstudio`에 병합하거나 커밋하지 않고, 다른 worktree의 시험을 겹쳐 돌리지 않는다.
5. **소유자에게 보이고 멈춘다.** 다음 일은 소유자가 고른다.

**검토.** 벤치(실장비)에서 켜기 직전에 그 기능 전체를 다른 에이전트가 한 번 본다. 차단과 주요 결함만 고친다. 정직성 규칙과 장비 안전(`AGENTS.md` 2~4절)은 절차를 줄여도 그대로다.

## 2. 명령

```powershell
Set-Location D:\hbstudio; .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Switch -Lane g1 -Package <id> -Base <40-hex>
.\tools\cargo.ps1 test -p <크레이트> --all-features <시험 이름>
git merge --no-ff -m "Merge <id>: <summary>" <커밋>
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full *> D:\hbstudio\target\lead\<이름>.txt
git push origin main
```

- worktree는 `D:\hbstudio-wt\` 아래이고 `ops\worktree.ps1`로만 만들고 지운다. gpui를 짓는 것은 `g1`, `g2` 둘까지다. 빌드 자리는 모든 worktree에 둘, 작업 수는 4다([setup.md](setup.md)).
- 자체 시험 `tools\test-gate.ps1`은 gate의 코드를 고쳤을 때만 돌린다.
- 의존성을 바꾸면 `tools\vendor.ps1`과 `tools\third-party.ps1`을 돌린다([tools/README.md](../../tools/README.md)).
- 충돌은 병합을 물리고 그 가지에 main을 합쳐 고친다. main의 강제 push, `git stash`, gc, prune은 하지 않는다.

## 3. 소유자에게 묻는 것

제품의 방향과 범위, 안전과 데이터 손실에 걸린 규칙의 면제, 되돌릴 수 없는 일(병합되지 않은 가지와 커밋되지 않은 작업의 삭제), 허용 목록 밖의 라이선스, 시스템에 설치하거나 지우는 일, 실장비와 실제 AI 에이전트의 실행. 그 밖은 정하고 짧게 알린다. 알리는 것은 push, 막힘, 결정이 있을 때다.

말할 때는 한국어로, 결론부터, 확인한 것과 아닌 것을 나눈다. 커밋은 영어로 핵심만 쓰고 귀속 줄을 넣지 않는다.

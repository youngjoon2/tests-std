# FX-TWIN 수정 회차 1 (main과의 병합 충돌)

- reviewed_commit: 04604f18a65d2286f8ae42ed1f1bc44e80db4ee4 | base: 1546903473eeb79b7e9e9da7f105c4ed67a88b8a
- 별도 검토가 없는 꾸러미다. 주도 세션이 보고(`report-r1.md`)를 읽고 판정했다(`packages/FR/judgment.md` 「FX-TWIN의 요청에 대한 판정」).
- 같은 worktree(`D:\hbstudio-wt\n1`)와 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다.

## 고칠 것

F1 [주요] main과 병합하면 충돌한다.
   실패 방식: `git merge-tree --write-tree 4efc37c2c7285b744f55c3b9b3994882f5d08ce4 04604f18a65d2286f8ae42ed1f1bc44e80db4ee4`가 `fixtures/README.md`에서 `CONFLICT (content)`를 낸다. main에는 그 사이 FX-NEWPRJ의 `s9/new_project` 행과 FX-PROF 등이 들어왔다. 기대: 이 가지가 main과 충돌 없이 합쳐진다.
   허용: 이 회차에 한해 `git merge 4efc37c2c7285b744f55c3b9b3994882f5d08ce4`로 main을 이 가지에 합치고 충돌을 푼다. 두 꾸러미의 행을 모두 남긴다. 범위 파일의 `base`를 그 커밋으로 바꿨다. 합친 트리에서 핵심 gate를 다시 통과시킨다.

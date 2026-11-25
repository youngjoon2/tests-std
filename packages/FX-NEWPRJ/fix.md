# FX-NEWPRJ 수정 회차 1

- reviewed_commit: 6da8ca03d459141c8c6e0e475e29fe0c364128b8 | base: e8c02317580f2ed29689d1cba09301dc64a8a903
- 별도 검토가 없는 꾸러미다. 주도 세션이 보고(`report-r1.md`)를 읽고 판정했다(`packages/FR/judgment.md` 「FX-NEWPRJ의 요청에 대한 판정」).
- 같은 worktree(`D:\hbstudio-wt\g1`)와 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다. 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다.
- 범위 파일에 `path crates/hbstudio/tests/scenario/commands.rs`를 더했다.

## 고칠 것

F1 [주요] 지시 목표 1의 팔레트 몫이 없다(요청 1).
   실패 방식: 팔레트에 「새 프로젝트」 명령이 없다. 환영 쪽을 닫았거나 프로젝트를 연 사람은 마법사를 열 길이 없다. 기대:
   - 팔레트의 명령이 환영 쪽 동작과 같은 길로 마법사를 연다.
   - 벤치 연결이나 실행 중에는 그 명령이 이유와 함께 꺼진다.
   - 명령 수를 센 시험(`tests/scenario/commands.rs`)이 새 명령을 센다.
   - 명령 id는 한 자리에만 있다(FX-CLEAN이 정리한 규칙).

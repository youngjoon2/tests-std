# FX-SAFE 수정 회차 2

- 앞 회차: `fix.md`(수정 회차 1), 보고 `report-r2.md`(회차 1의 보고, 커밋 93faf1b17044147184196bb0e3105ad89d591903). 첫 보고는 `report-r1.md`다.
- 같은 worktree(`D:\hbstudio-wt\g1`)와 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다. 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다.
- 범위 파일의 `base`를 `22c9a7d99b176b513ab0a5e5bb879dda01b4f717`으로 바꿨다.

## 고칠 것

F5 [주요] main과 병합하면 충돌한다.
   실패 방식: `git merge-tree --write-tree 22c9a7d99b176b513ab0a5e5bb879dda01b4f717 93faf1b1…`이 충돌한다. main에 그 사이 FX-SIMMON(묶음 C의 `run.monitor`, `run.monitor_credit`, 시작 본문의 `monitor`)과 FX-FMT, FX-STD7 등이 들어왔다. 겹치는 곳은 `crates/hbs_wire/src/control.rs`, `mask.rs`, `fixtures/README.md` 등이다. 기대: 이 가지가 main과 충돌 없이 합쳐진다. 이 회차에 한해 `git merge 22c9a7d99b176b513ab0a5e5bb879dda01b4f717`으로 main을 합치고 충돌을 푼다. 두 꾸러미의 방법과 키를 모두 남긴다. `tools/policy/wire-fields.txt`, `wire-keys.txt`도 두 쪽을 모두 남긴다. 합친 트리에서 핵심 gate를 다시 통과시킨다.

F6 [주요] 명령줄 `hbs safe --bench`가 파일이 맞히지 못한 그 벤치의 통전 항목을 말하지 않고 종료 0이다(회차 1 보고의 요청 1, 판정 받아들임).
   실패 방식: 기록부에 같은 벤치 이름의 통전 항목이 남았는데 벤치 파일의 어느 장비 주소·unit에도 맞지 않으면, 명령줄은 「이 벤치에 주소가 일치하는 통전 기록부 항목 없음」 한 줄과 종료 0이다. "이 벤치가 안전"으로 읽힐 수 있다. 같은 경우의 버스 열기 의도는 `안전 미확인` 줄과 종료 4다.
   기대: 그 항목마다 `안전 미확인` 줄(그 항목과 까닭)을 내고 종료 4다. 엔진의 `bench.recover` 답(`left`)과 같은 사실이다. 계약(`hbs_cli.md`의 `hbs safe` 절과 종료 코드)을 같은 커밋에서 고친다. 지금 동작을 박은 시험은 새 기대로 바꾼다.

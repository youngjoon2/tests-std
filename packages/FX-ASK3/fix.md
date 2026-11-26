# FX-ASK3 수정 회차 1
- reviewed_commit: dfdbf0d3a7b7ece22a0c7a39b1c082e4122dc4aa | base(새): a5e720f24604a8e3703d52dde634176d75817a19

주도 세션이 보고(`report-r1.md`)와 `hbs_wire` 차이의 요점을 읽었다. 내용은 받는다. 결함은 아래 하나다.

## 결함

F1 [주요] main과의 충돌.
- 그사이 FX-DOC4(문서)가 main에 들어갔다.
- 실패 방식: `dfdbf0d3`을 main `a5e720f2`에 병합하면 `docs/interfaces/hbs_engine.md`가 충돌한다. 자리는 17.8.1이다. FX-DOC4가 「명령줄 호스트」 줄을, 이 꾸러미가 바로 윗줄 「제어」를 고쳤다.
- 기대: 두 쪽의 새 글이 모두 남는다.
- 범위 파일의 base가 `a5e720f24604a8e3703d52dde634176d75817a19`로 바뀌었다. 이 회차에서는 그 커밋을 가지에 `git merge`하는 것을 허용한다. fetch, rebase, 보고한 커밋 다시 쓰기는 하지 않는다.
- 다른 충돌이 나오면 두 쪽을 지키도록 편집 도구로 푼다.
- 병합한 트리에서 작업공간 전체 짓기(`.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`)도 확인한다.

## 요청에 대한 판단

- 요청 1(시계 이름): `엔진 시계`를 받는다. 남은 시간은 이 PC의 단조 카운터로 잰다. 그것은 벤치·연습의 엔진 시계와 같은 카운터이고, 시뮬레이션의 가상 시계는 묻는 동안 선다. 이 사실을 ux 3절에 적는 일은 FX-DOC5가 한다.
- 요청 2(설명서): FX-DOC5가 한다.

## 하는 법

- 같은 worktree와 가지(`pkg/FX-ASK3`)에 커밋을 더한다.
- 핵심 gate를 새 범위 파일로 다시 통과시킨다.
- `report.md`를 새로 쓴다. 「변경 요약」의 맨 앞에 F1에 한 일을 적는다.

# UXR-W3L 수정 전달
- package: UXR-W3L | reviewed_commit: a4eefba08275bed29bafa1b3fb6d8dcfa6d5488a

## 고칠 결함

F1 [주요] `crates/hbs_view_run/src/console.rs:71`(`Console::show`의 `follow`). `ux.md` 7.2 「콘솔」: "새 줄이 올 때 끝을 보고 있었으면 따라간다".
   실패 방식: Windows 화면 배율 150 %, 기본 글꼴(행 24 DIP), 출력 탭의 안쪽 높이가 152 장치 픽셀(101.333… DIP)이고 보관한 줄이 60개인 상태. 목록을 끝까지 내려도 오프셋은 1338.6667이고 gpui가 적는 `max_offset`은 소수 둘째 자리로 반올림한 1338.67이라 `is_scrolled_to_end`가 `Some(false)`다. 관찰: 끝을 보고 있는데 새 줄이 와도 목록이 움직이지 않고 새 줄이 화면 아래에 숨는다. 패널 높이를 바꾸기 전에는 낫지 않는다. 기대: 끝을 따라간다. 범위: 150 %에서 탭 높이의 1/3쯤, 175 %에서 3/7쯤, 125 %에서 드물게. 시험 창의 배율이 2.0이라 지금 시험은 못 잡는다.

F2 [경미] `crates/hbs_view_run/src/console.rs`의 `keep_in_view`·`row_height`. `hbs_view_run.md` 「꾸러미 UXR-W3L」: 위를 읽는 중이면 "같은 줄이 같은 자리에 남는다".
   실패 방식: `row_height`는 배치 전의 DIP 높이인데 목록의 실제 행 높이는 장치 픽셀로 맞춘 값이다. UI 글꼴 16, 배율 125 %면 27과 27.2 DIP로 다르다. 위를 읽는 동안 줄 128개짜리 배치가 밀려나면 읽던 줄이 25.6 DIP(한 행쯤) 어긋난다. 기대: 제자리.

자세한 근거는 같은 폴더의 `review.md`다. 결함마다 그것이 되살아나면 실패하는 시험이 있어야 한다.

## 기각하거나 보류한 것과 이유

보고의 요청 넷은 모두 받아들였다(`packages/UXR-W/judgment.md`의 「UXR-W3L」). 고칠 것은 없다.

## 범위

위 결함만 고친다. `scope.txt`는 그대로다.

## 확인 (새 규칙, main의 ADR 0073 결정 4. 이 worktree의 AGENTS.md는 아직 옛 판이다)

핵심 gate를 돌리지 않는다. 바꾼 크레이트와 범위 파일의 `crate` 크레이트의 시험과 clippy, 그리고 `fmt --check`를 토큰 스크립트로 통과시킨다. 다른 크레이트의 실행 파일을 쓰는 시험은 그것을 먼저 짓는다(`tools/policy/layers.json`의 `testBins.map`). 보고의 gate 칸은 `NOT-RUN`, 마지막 줄은 `REPORT UXR-W3L <커밋> gate=NOT-RUN`이다. "gate 출력"에는 돌린 명령과 그 결과 줄을 적는다. 흔들린 시험이 있으면 그대로 적는다.
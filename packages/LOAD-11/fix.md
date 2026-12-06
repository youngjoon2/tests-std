# LOAD-11 수정 회차 1

- reviewed_commit: caaf0c287a34b9239936807ca9bf1cd4368dde26 (검토 `packages/LOAD-11/review.md`, 판정 수정 필요). 두 결함을 받아들인다.

F1 [주요] `crates/hbs_assist/src/operate/link/tests.rs`의 `answers_taken_are_written_without_the_tasks_next_turn`. 같은 원인(시험 스레드가 `run_until_parked` 뒤 동기 읽기에서 막히는 동안 채널 스레드의 깨움과 시험의 깨움이 겹침)이 남았다.
   실패 방식: 채널 스레드가 `Order::NextEvent`의 `give.send`로 일을 깨우는 사이에 시험이 명령을 보내면 시험의 깨움이 흡수되고, 시험이 `guest.line()`에서 영원히 기다려 감독기의 사례 한도 60초에서 실패한다. 기대: 그 차례에서도 통과하고, 같은 꼴의 동기 읽기가 범위 안의 다른 시험에 남아 있지 않다. 그 바이너리도 부하 아래에서 돌려 결과를 보고한다.

F2 [경미] 계약 문서의 새 문장 "닫기 뒤에 시작하는 쓰기는 없다"를 지키는 코드(`write_line`의 `begin`에서 상태 잠금 아래 끝을 다시 봄, 잠금 아래의 `cancel_calls`)를 지키는 시험이 없다.
   실패 방식: `begin`에서 끝 검사를 빼거나 취소를 잠금 밖으로 옮겨도 어느 시험도 실패하지 않는다. 기대: 그 변이를 잡는 시험이 있다.

수정 뒤: 핵심 gate를 다시 통과시키고 보고를 새로 낸다(「변경 요약」 맨 앞에 F1, F2에 한 일).

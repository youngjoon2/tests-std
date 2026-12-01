# BB3-FIX-OP AI 조작과 글의 자리 (구현 에이전트, g2)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`를 끝까지 읽는다.
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/BB3-FIX-OP`, base는 `scope.txt`의 `base`다.
- **원천.** 결함의 실패 방식은 `D:\hbstudio-wt\coord\packages\BB3-FN\review.md`와 `D:\hbstudio-wt\coord\packages\BB3-UI\review.md`의 그 번호에 있다. 판정은 `D:\hbstudio-wt\coord\packages\BB3\judgment.md`다. 먼저 그 셋을 읽는다.
- **배경.** AI 조작의 「글의 자리」 규칙은 계약 59(`docs/interfaces/hbs_control_mcp.md`) 7절에 있다. 판정은 J84, J85, J91이다.

## 고칠 것

1. **FN-F3 = UI-F2 (주요).** `export_test`·`export_record`의 성공 사실이 대상 자리를 규칙대로 말한다. 계약에 없는 `export destination`을 쓰지 않는다. 시험은 아래 셋을 본다:
   - 프로젝트 밖의 절대 경로
   - 안이지만 뿌리와 철자 꼴이 다른 경로
   - 안의 경로
2. **FN-F5 = UI-F3 (주요).**
   - `new_test`처럼 인자 자체로 쓸 수 없는 조작은 승인을 묻기 전에 `unavailable`로 답한다(계약 59 §3, §4.1). 부모 폴더가 없는 경로가 그 예다.
   - 같은 꼴의 다른 조작도 찾는다.
   - 이유 글은 모두 `ux.md` 3절의 고정 어휘에 두 언어로 있어야 한다(J96의 11). `열린 프로젝트가 바뀜`도 그렇고, 이것은 시험도 있어야 한다.
   - 시험 `tests/aic_f/places.rs`의 `p-new-nodir`처럼 지금 꼴을 고정한 시험은 새 동작으로 바꾼다.
3. **FN-F4 (주요).** 조작 카드가 어떻게 끝나든 `proposal_targets`가 쥔 핸들을 놓는다. 끝나는 길은 거부, 철회, 턴의 끝, 수행 실패다. 놓은 것을 확인하는 시험이 있다.
4. **UI-F4 (주요).** 실행 시작 실패의 「글의 자리」 배선(`hbs_view_run/src/launch.rs`의 `fail_engine`과 부르는 세 곳)을 시험이 지킨다. 시험은 조작에 알리는 글에 호스트의 절대 경로가 없고, 화면의 글은 그대로인지 본다.
5. **FN-F11 (경미).**
   - `hbs_files/src/held_path.rs`의 `file reader interrupted`처럼 Rust가 지은 영어 글이 「시스템의 글」 자리에 실리지 않는다(J85).
   - `assembly_operate_paths.rs`의 `system_text`가 싣는 것은 운영체제의 글뿐이다.
6. **FN-F14 (경미).** `hbs_runs/src/load.rs`의 `record`처럼 두 언어에서 영어 한 낱말인 곳을 그 언어의 낱말로 짓는다.
7. **UI-F9의 조작 몫 (경미).**
   - `Runs::read_record`(`hbs_runs/src/load.rs`)는 제품에서 부르는 곳이 없다. 지우고, 그 이름을 든 계약 글과 주석도 고친다.
   - `assembly_operate_act.rs:12`, `assembly_operate_paths.rs:45`에서 다른 함수 위에 남은 주석을 바로잡는다.
8. **UI-F11의 조작 몫 (경미).** `assembly_operate_act.rs`의 `symlink_metadata`처럼 UI 스레드에서 하는 파일 시스템 호출을 백그라운드로 보낸다(`AGENTS.md` 11절). 하지 않으면 왜 1 ms를 넘지 않는지 근거를 적는다.
9. **FN-F16의 `hbstudio` 몫 (경미).** 기대 글을 시험 대상의 글 함수로 짓는 시험은 손으로 적은 기대 글로 바꾼다. 대상은 `tests/aic_f/same.rs:186-214`, `pickers.rs:59-66`, `views.rs:185-187`이다.
10. **J96의 6.** `open_example`의 실패 글이 호스트가 이은 절대 경로를 싣지 않는다.
11. **J96의 7.** `engine_place`가 `엔진 폴더`라고 부르는 자리가 정말 작업 폴더뿐인지 확인한다. 다른 자리가 나올 수 있으면 그 역할 이름으로 말한다.
12. **J96의 12.** 계약 59 §7의 한계 글에 FN-F12(두 경로 사이의 낱말이 자리 이름에 묻힘)를 사실대로 더한다. 코드는 고치지 않는다.

## 다른 꾸러미의 몫 (고치지 않는다)

- `hbstudio`의 `assembly_register.rs`, `examples/uix/`: BB3-FIX-UI
- `hbs_cli`, `hbs_rpc`, `hbs_link`, `hbs_control_mcp`, `hbs_plan`: BB3-FIX-FN
- `hbs_engine_client`는 범위에 없다. FN-F12는 문서만 고친다.

## 수용 기준

1. 위 항목마다 고침과 그것을 잡는 시험이 보고에 있다. 문서만 고치는 12는 예외다.
2. 사람의 화면 글과 기록의 바이트는 바뀌지 않는다. 예외는 사람의 화면에도 보이던 이유 글이 고정 어휘로 바뀌는 곳이고, 그 목록이 보고에 있다.
3. 핵심 gate PASS.

## 보고

공통의 「보고」대로 한다. 마지막 줄은 `REPORT BB3-FIX-OP <커밋> gate=PASS|FAIL`이다.

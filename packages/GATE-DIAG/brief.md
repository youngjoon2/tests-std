# GATE-DIAG 느리고 흔들리는 시험의 진단 (고치지 않음, G 차선, Opus)

## 문제

소유자: 「gate 너무 오래걸려」, 제안 셋에 「셋다 진행」(2026-12-07). 이 꾸러미는 셋째(느리고 흔들리는 시험)의 진단이다. 고침은 지금 도는 UXR-W3L과 같은 파일을 건드리므로 그것을 병합한 뒤 다른 꾸러미가 한다.

- **느림.** main 6c3e99fc의 전체 gate에서 시험 실행이 536초이고 그 가운데 `hbs_cli` 205초, `hbstudio` 142초다. 다음은 18.5초(`hbs_view_settings`), 16초(`hbs_testkit`)다. 로그: `D:\hbstudio\target\lead\uxr-w3j-full2.txt`(읽기만).
- **흔들림.** `hbs_cli`의 `fx_live::a_halt_carries_the_hand_transcripts_inspection_and_reads_nothing_for_it`가 `crates\hbs_cli\tests\support\lease.rs:38`의 `notify(...).unwrap()`에서 `Closed`, `transport ended`로 두 번 실패했다(UXR-FIN의 gate, main 6c3e99fc의 첫 전체 gate). 혼자 돌리면 통과한다. 로그: `D:\hbstudio\target\lead\uxr-w3j-full.txt`. 그 밖의 흔들린 시험: `hbs_testkit`의 `a_program_whose_stdout_is_full…`, `fx_simmon…`.

## 목표

1. 두 시험 바이너리의 시간이 어디로 가는가: 오래 걸리는 시험과 그 까닭(실제 시간의 기다림, 프로세스 띄움, 혼자 도는 차례 `supervise_alone`의 줄 서기, 준비의 되풀이 등)을 잰 값으로.
2. 세 흔들림의 원인. 특히 첫째는 시험의 결함인가 제품(엔진, 링크, rpc)의 결함인가.

## 필독

`AGENTS.md` 3·4·6·12절, `docs/interfaces/hbs_testkit.md`, `crates/hbs_testkit/src/turns.rs`와 `supervisor.rs`, `docs/interfaces/hbs_cli.md`의 22.5절. 앞의 판단(읽기만): `D:\hbstudio-wt\coord\packages\`의 FU3-CONF, LOAD-2~LOAD-11. 혼자 도는 차례와 긴 한도는 까닭이 있어서 생겼다.

## 수용 기준

1. 바이너리마다 시간의 대부분(8할 이상)을 잰 값으로 설명하는 표가 있다. 잰 조건(다른 worktree의 빌드와 gate가 도는지)이 함께 있다.
2. 줄일 수 있는 것마다 얼마나 줄 것인지의 근거와, 그것이 지금 지키는 무엇을 잃게 하는지가 있다.
3. 흔들림마다 원인과 근거(재현의 조건과 횟수, 또는 코드의 경로)가 있다. 확인하지 못했으면 그렇게 적고 무엇까지 배제했는지 적는다.
4. 고칠 때 건드릴 파일의 목록.

## 범위 밖

- 파일을 고쳐 커밋하지 않는다. 재려고 자기 worktree를 잠깐 바꾼 것은 되돌리고 깨끗하게 끝낸다.
- 시험을 빼거나, 재시도하거나, 한도를 늘려 넘기는 것은 답이 아니다.
- 부하를 일부러 거는 것은 빌드 자리의 규칙 안에서만 한다. 다른 worktree와 `D:\hbstudio`에서 돌리지 않는다.

## 보고

본문을 worktree의 `target\gate\diag.md`에 쓰고(조율 폴더에는 쓰지 않는다) 마지막 메시지에도 낸다. gate는 돌리지 않는다. 마지막 줄 `REPORT GATE-DIAG <커밋> gate=NOT-RUN`.

# S1-F1 hbs_testkit: run_bounded가 남은 프로세스의 핸들이 풀리기 전에 돌아온다
- package: S1-F1 | 단계: 1 | 물결: 수정 | 차선: N

## 문제

계약 47(`docs\interfaces\hbs_testkit.md`)은 `run_bounded`가 프로그램이 남긴 프로세스를 끝낸 뒤에 돌아온다고 보장한다. main(`7b75130`)의 전체 gate에서 시험 `cases::run_bounded::processes_the_program_leaves_running_are_ended_before_it_returns`가 실패했다. `run_bounded`가 돌아온 직후 시험이 남은 프로세스가 쥐고 있던 파일을 열자 "다른 프로세스가 파일을 사용 중"(os error 32)이 났다. 같은 시험을 따로 세 번 돌리면 통과한다. 전체 gate처럼 다른 시험이 함께 돌아 부하가 있을 때만 드러난다. 실패 출력의 발췌는 이 폴더의 `gate-excerpt.txt`다.

## 목표

- `run_bounded`가 돌아올 때, 프로그램이 남긴 프로세스는 끝났을 뿐 아니라 그 프로세스들이 쥐고 있던 핸들도 풀려 있다. 부하와 상관없이 그렇다.
- 같은 보장이 감독기(`supervise`)의 거두기에도 필요한지 확인하고, 필요하면 같게 한다.

## 필독

- `docs\interfaces\hbs_testkit.md`, `crates\hbs_testkit\src\`(특히 `bounded.rs`, `job.rs`, `supervisor.rs`), `crates\hbs_testkit\tests\`.
- `AGENTS.md` 12절(시험 규칙: sleep으로 맞추지 않는다, 사건으로 촉발한다).

## 계약과 접점

- 공개 표면은 바꾸지 않는다. 보장 문장이 부족했다면 `hbs_testkit.md`의 문장을 실제 보장에 맞게 고친다(약하게 고치는 것은 안 된다: 시험이 돌아온 뒤 파일을 쓸 수 있어야 한다).
- 기다림에는 한도가 있어야 한다(지금의 거두기 한도 안에서). 한도를 넘으면 지금처럼 이유를 적고 실패한다.

## 범위 밖

- `hbs_testkit`의 다른 동작.

## 수용 기준

1. 위 시험이 부하 아래에서도 통과한다. 이것을 보이는 방법을 정해 보고한다: 예를 들어 같은 시험을 다른 시험들과 함께 여러 번 돌린 결과, 또는 끝남을 기다리는 방식이 핸들의 해제를 보장한다는 근거(Windows의 동작과 그 출처).
2. sleep이나 재시도 반복으로 맞추지 않는다. 기다림은 프로세스나 job의 사건을 기다린다.
3. 핵심 gate가 통과한다. 이 꾸러미의 worktree에서 `.\tools\cargo.ps1 test -p hbs_testkit --all-features --locked`를 다섯 번 이어 돌린 결과가 모두 통과다.

## 추측 금지

- Windows가 언제 핸들을 푸는지에 대한 주장은 출처(Microsoft 문서)나 실험으로 보인다. 기억으로 단정하지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-F1\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

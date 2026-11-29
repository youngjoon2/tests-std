# FU-LIM 한도 있는 읽기가 넘은 한도를 값으로: DUT 프로필 사슬과 절차 파일의 한도 글 (계약 변경, G)

## 문제

공통 `D:\hbstudio-wt\coord\packages\FU\common.md`를 본다. 꾸러미 FU-LANG(main `80c44b1`)이 프로젝트 파일의 입력 한도 글을 고쳤고, 그 보고(`D:\hbstudio-wt\coord\packages\FU-LANG\report.md`의 「계약과 다른 점, 남은 것」 2)가 같은 증상이 남은 길을 적었다.

- `hbs_files`의 한도 있는 읽기(`read_input_limited`, `read_profile_chain` 등)는 넘은 한도의 영어 글(`InputLimitExceeded`의 `Display`)을 `InputError::Read`의 `detail`에 싣는다(`docs/interfaces/hbs_files.md` 35절의 지금 계약 동작). 그 글은 `InputError::message_in`에서 "운영체제 원문"이라는 이름으로 보인다.
- 그래서 2 MiB가 넘거나 64 KiB가 넘는 줄이 든 `.dut.toml`이나 절차 파일을 작업공간이 읽으면(`crates/hbs_workspace/src/beside.rs`의 `Reader::chain`, `Reader::file`) 한국어 창에 `DUT 프로필을 읽지 못함 · {경로} · 운영체제 원문: Unavailable (input limit): …`이 나온다. 같은 글이 `run_inputs.rs`의 실행 입력 거부와 `derived.rs`의 `extends` 발견에도 들어간다. 운영체제의 글이 아닌 것을 운영체제의 글이라 부르는 것은 정직성 규칙(AGENTS.md 2절의 5: 값에는 출처가 있다)에 어긋난다.
- `InputError`와 `ChainError`는 `#[non_exhaustive]`가 아니고, `hbs_cli`와 `hbs_simhost`가 빠짐없이 `match`한다(그래서 FU-LANG이 이 몫을 하지 않았다).

## 목표

1. 한도 있는 읽기가 넘은 한도를 값(`InputLimitExceeded`)으로 돌려준다. 그 값이 사슬(`ChainError`)을 지나 작업공간의 문제와 층 이유까지 가고, 글은 보일 때 그 언어로 짓는다(`InputLimitExceeded::message_in`). "운영체제 원문"이라는 이름은 운영체제의 I/O 오류에만 남는다.
2. 그 값을 빠짐없이 `match`하는 쪽(`hbs_cli`, `hbs_simhost` 등)을 맞춘다. 명령줄의 글(`hbs check`, `hbs run`의 로드 실패 같은 것)이 바뀌면 지금 두 언어 규칙(`--lang`)대로 짓는다.
3. 계약 문서를 맞춘다: `hbs_files.md`(35절과 공개 표면), `hbs_workspace.md`, `hbs_cli.md`가 이 길을 적은 곳. 절 제목은 바꾸지 않는다.

## 판단 (주도 세션)

1. 이것은 `hbs_files`의 계약 변경이다. 바뀌는 것은 오류 값의 꼴과 사람이 읽는 글뿐이다. 기록(`run.jsonl`)이나 파일의 바이트에 그 글이 들어가는 자리가 있으면, 그 바이트가 바뀌는지 보고 바뀌면 멈추고 보고한다.
2. 명령줄과 화면의 바뀐 글은 손으로 쓴 기대 글과 견주는 시험으로 본다(두 언어). 영어를 기대하던 시험은 새 꼴대로 고친다.
3. 조립 `crates/hbstudio`와 실행 패널·모니터·벤치 패널, `hbs_station`은 같은 때 꾸러미 FU-RUN2가 고친다. 그쪽을 고쳐야 하면 멈추고 보고한다.

## 범위

`scope.txt`의 경로다.

## 수용 기준

1. 한국어 창에서 한도를 넘은 `.dut.toml`(사슬)과 절차 파일의 층 이유가 한국어이고 "운영체제 원문"이라 부르지 않는 시험, 영어 창의 같은 시험.
2. 명령줄의 같은 경우가 `--lang`의 언어로 나오는 시험.
3. 운영체제의 I/O 오류는 지금처럼 "운영체제 원문"으로 남는 시험.
4. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FU-LIM\report.md`

# GATE-SPAWN 프로세스를 띄울 때 PC 전체의 스레드 목록을 훑지 않기 (계약 변경, G 차선 worktree, Opus, 별도 검토: 안전)

## 문제

소유자: 「gate 너무 오래걸려」, 제안 셋에 「셋다 진행」(2026-12-07). 진단 `packages\GATE-DIAG\report.md`의 S3이다. `hbs_rpc`와 `hbs_testkit`은 멈춘 채 띄운 자식의 첫 스레드를 PC 전체의 스레드 목록(진단 때 약 8,800개)에서 찾는다. 한 번에 63~66 ms이고 여럿이 함께 하면 수백 ms다. `hbs_cli`의 시험은 한 번에 프로세스를 수천 개 띄우고, 제품도 엔진, 시뮬레이터, 드라이버, AI 에이전트를 띄울 때마다 같은 값을 치른다.

## 목표

두 크레이트가 자식을 띄우는 값이 그 PC에 도는 다른 스레드의 수에 따라 늘지 않는다. 소유와 정리의 약속은 그대로다.

이 꾸러미는 **계약 변경**이다: `docs/interfaces/hbs_rpc.md`의 첫 스레드를 찾는 글(91줄의 문단과 그 앞의 표)과 `hbs_testkit.md`의 해당 글을 새 방법에 맞게 고칠 수 있다. 그 밖의 계약은 고정이다.

## 필독

`AGENTS.md` 3·4·5·8·12절, `docs/interfaces/hbs_rpc.md`의 수명 정책과 정리(70~110줄), `docs/interfaces/hbs_testkit.md` 4·14·18절과 그 근거 표, `crates/hbs_rpc/src/windows.rs`, `crates/hbs_testkit/src/{job,bounded,supervisor}.rs`, `docs/architecture/quality-rules.md`의 프로세스 규칙과 `unsafe` 규칙, `docs/architecture/dependencies.md`.

## 지켜야 할 것

1. `OwnedTree`와 `SafeOnEof`의 자식은 그 Job의 구성원이 되기 전에 한 명령도 돌지 않는다. 그래서 자식이 띄우는 모든 것이 처음부터 Job 안이다.
2. `SafeOnEof`의 Job에는 kill-on-close가 없다. 엔진이 죽어도 안전 계획을 끝내는 프로세스가 죽지 않는다(3단계 안전 관문). 감싼 Job의 breakaway 규칙도 그대로다.
3. `Cooperative`의 길은 바뀌지 않는다.
4. Job 등록이나 시작이 실패하면 아직 돌지 않은 그 자식만 거둔다. 다른 프로세스는 건드리지 않는다.
5. 핸들의 상속, 콘솔 창 없음, 파이프, 인자와 환경과 작업 폴더를 넘기는 방식이 관찰되게 바뀌지 않는다. 셸 문자열을 짓지 않는다(`AGENTS.md` 4절).
6. 문서에 없는 운영체제 함수(예: 진단이 재려고 쓴 `NtResumeProcess`)와 nightly 기능을 쓰지 않는다. `hbs_testkit`은 지금처럼 외부 크레이트를 늘리지 않는다.

## 범위 밖

시험의 격리와 나눔(S2, S4~S7), 정리(drain)의 알고리즘, 기한과 한도의 값, `Cargo.lock`. `windows` 크레이트의 feature를 바꾸는 것은 된다. lock이 바뀌어야 하면 멈추고 보고한다.

## 수용 기준

1. 두 크레이트의 띄우는 길이 시스템 전체의 스레드나 프로세스 목록을 읽지 않는다.
2. 「지켜야 할 것」 1·2·4를 보는 시험이 있고, 그것을 깨는 변이(Job에 넣기 전에 돌림, `SafeOnEof`에 kill-on-close, 실패 때 거두지 않음)마다 실패하는 시험의 이름을 보고에 적는다. 이미 있는 시험이면 그렇게 적는다.
3. 「지켜야 할 것」 5: 빈칸, 따옴표, 역슬래시, 한글이 든 인자와 경로, 환경과 작업 폴더가 앞과 같이 닿는다.
4. 띄우기 한 번의 값과 `hbs_cli` 시험의 시간을 같은 조건에서 앞뒤로 재어 보고에 적는다. 재지 못한 것은 재지 못했다고 적는다.
5. 계약 문서가 코드와 같다. 이 방법으로 생긴 한계가 있으면 이름 붙여 적는다.
6. 핵심 gate PASS.

## 별도 검토의 초점

장비 안전과 프로세스의 소유: 엔진이 강제로 끝났을 때 시뮬레이터와 드라이버가 안전 계획을 끝내는가, Job 밖에서 도는 틈이 있는가, 실패한 띄우기가 프로세스나 핸들을 남기는가, 엉뚱한 프로세스를 끝내거나 깨우는 길이 있는가, `unsafe`의 전제가 맞는가.

## 보고

본문을 worktree의 `target\gate\report.md`에 쓰고(앞 꾸러미의 파일은 덮는다. 조율 폴더에는 쓰지 않는다) 마지막 메시지에도 낸다. 형식은 `AGENTS.md` 8절이다. 마지막 줄 `REPORT GATE-SPAWN <커밋> gate=PASS|FAIL`.

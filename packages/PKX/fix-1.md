# PKX 수정 회차 1 (주도 세션, 판정 J118)
- reviewed_commit: 58664a77a63ef931ecc6aaa27853a2d4772e3823

구현을 받아들인다.
- 크레이트 `miniz_oxide` 0.9.1(기본 기능 없음, 새 패키지 0)
- 역슬래시를 `/`로 읽기(PowerShell `Compress-Archive` 출력)
- 엄격한 읽기, 두 벌 풀기
- CLI `--expect` 필수

범위 파일 7행은 주도 세션의 잘못이다.

## 할 것
- **N1. 범위 파일을 고쳤다.** 7행을 `path docs/architecture/dependencies.md`로 바꿨다. 요청 2·3의 파일도 범위에 더했다: `protected tools/policy/wire-fields.txt`, `protected tools/policy/wire-keys.txt`, `protected tools/README.md`, `path docs/architecture/runtime.md`.
- **N2. 요청 2·3.**
  - 정책 이름 목록에 `expected_digest`, `digest_match`, `subject`를 올린다.
  - `tools/README.md`의 Forbidden APIs에 `inflate-in-files`를 적는다.
  - `runtime.md` 4.9에 zip 설치와 새 명령을 적는다.
- **N3. 다시 돌리기.** 공식 범위로 핵심 gate를 끝까지 통과시킨다. 정책 파일을 고쳤으므로 자체 시험도 돌린다(TOK 뒤로는 흔들리는 시험이 없다).
- **main 합침은 이 회차에 하지 않는다.** ONB-2와 P2-C가 병합된 뒤 주도 세션이 따로 말한다(요청 5의 `StatusWord` 차례는 그때 맞춘다).

## 다른 요청의 판정
- **요청 4(앱 [적합성 시험]).** 개선 명세의 후보로 적는다. 이번 꾸러미에서는 하지 않는다.

## 보고
- 같은 가지에 커밋을 더한다.
- 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N1~N3).
- 마지막 줄은 `REPORT PKX <커밋> gate=PASS|FAIL`이다.
# VENDOR-DOC 수정 회차 1 (주도 세션, 판정 J109)
- reviewed_commit: 216ceaea6838ddd3d185631a4527c9f1c009dc3a

1회차 보고(`report-1.md`)를 받아들인다. 요청 1~5를 아래처럼 판정하고, 이 회차에서 한다. 범위를 넓혔다.

## 할 것
- **N1(요청 1).** 설계 문서의 이력 글이 `vendor\` 예외와 부딪히는 자리에 「뒤에 바뀜(ADR 0055)」을 단다. 이력 글 자체는 지우지 않는다.
  - `docs/design/12-migration.md`: 「예외는 `legacy\`뿐이다」, 「이름 훑기의 예외 목록이 빈다」
  - `docs/design/16-stages-3-to-7.md`: F7.2, UC-7.7의 2, 그 밖의 「예외 없는 훑기」
- **N2(요청 2).** `docs/process/workflow.md`의 세 곳:
  - 보호 집합에 `vendor/`(폴더 단위, `path vendor/**`)
  - gate 단계 표에 `vendor` 단계(`links` 다음, `layers` 앞)와 바뀐 순서
  - 작업공간 전체 파일에 `vendor/`
- **N3(요청 3).** 뿌리 `README.md`와 `README.ko.md`:
  - 트리 목록에 `vendor/`
  - 빌드 절에 「외부 소스는 `vendor\`에 있어 네트워크가 필요 없다」는 사실
  - 두 언어의 짝을 맞춘다.
- **N4(요청 4, 주도 세션의 결정).** `docs/process/lead.md` 4절 J79 문단에 한 줄을 더한다.
  - `Cargo.lock`을 바꾸는 꾸러미는 그 `brief.md`가 받기 단계를 명시해 허락할 때만 네트워크를 쓴다.
  - 받는 곳은 `deny.toml`이 허락한 출처뿐이다(crates.io와 고정된 git 출처).
  - 받는 동안만 `.cargo\config.toml`의 `[net]`·`[source…]`를 빼고, 끝나면 `tools\vendor.ps1`이 다시 쓴다(`tools\README.md` "Vendored sources").
  - 시험이 바깥 네트워크를 쓰지 않는다는 `AGENTS.md` 3절은 그대로다.
- **N5(요청 5).** `docs/process/handover.md` 3.1절 소유자 확인에 `setup.md` 12절의 「해 보지 않음」 줄들을 올린다. cmd만 있는 PC의 `setup.cmd apply` 줄과 같은 꼴로 한다.

## 보고
- 같은 worktree와 가지에 커밋을 더한다.
- 핵심 gate를 다시 통과시킨다.
- 보고 본문을 새로 써서 마지막 메시지로 낸다. 맨 앞에 N1~N5를 적는다.
- 마지막 줄은 `REPORT VENDOR-DOC <커밋> gate=PASS|FAIL`이다.
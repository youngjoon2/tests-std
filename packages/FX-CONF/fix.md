# FX-CONF 수정 회차 1

- reviewed_commit: 90ae4ce7c9d41eb4a767ca79af75ca45be7d9c91 | base: 3e3a75c75d5d1540dea9d736bfe91ea0f725c975
- 검토: `review.md`(verdict PASS, 경미 셋). 경미한 것은 병합을 막지 않지만, 요청 3과 함께 이 회차에서 고친다. 판정은 `packages/FR/judgment.md` 「FX-CONF의 검토와 요청에 대한 판정」이다.
- 같은 worktree(`D:\hbstudio-wt\n2`)와 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다. 첫 회차 보고는 `report-r1.md`로 옮겼다. 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다.
- 범위 파일에 `path fixtures/s4/transport/templates.digests`를 더했다(R3).

## 고칠 것

F1 [경미] 러너의 Modbus TCP 잘못된 답 둘(`another_transaction`, `exception`)을 잡는 커밋된 시험이 없다.
   실패 방식: 두 사례를 `failure_cases`에서 빼거나 그 검사가 늘 통과하게 해도 모든 커밋된 시험이 통과한다. 통과 시험은 바른 드라이버만 쓰고 두 사례가 돌았는지 보지 않는다. 기대: 두 사례가 돌았고, 각 규칙(다른 트랜잭션의 답은 대응 상실, 예외는 거부와 대응 유지)을 어기는 드라이버에서 그 사례가 원인과 함께 실패한다는 것을 커밋된 시험이 본다.

F2 [경미] `docs/interfaces/hbs_plan.md`의 새 19.3.1이 19.3의 표와 닫는 문단("S3-N9d의 시험은 위 표와…") 사이에 들어가, 그 문단이 19.3.1 아래에 놓인다. 기대: 그 문단은 19.3 아래에 있고 19.3.1은 그 뒤다.

F3 [경미] `crates/hbs_cli/tests/fx_conf/mod.rs`의 모듈 주석이 `hbs_cli.md` 22.9.1을 부른다. 이 꾸러미가 더한 절은 22.6.1이다.

R3 (요청 3) 새 템플릿 `modbus_tcp_supply`를 `fixtures/s4/transport/templates.digests`(판을 올린다)와 `hbs_cli`의 `conformance_data` 템플릿 목록에 넣는다. 따로 둔 `fixtures/s9/conformance/template.digests`가 같은 사실을 두 번 적게 되면 하나로 모은다. 다이제스트는 손으로 센다.

## 수정 회차 1의 덧붙임 (2026-11-26, 주도 세션)

F4 [주요] 커밋 7c70cfef 뒤 main에 FX-MEAS(1c676ae7)가 들어와 `crates/hbs_cli/tests/hbs_cli.rs`에서 충돌한다.
   실패 방식: `git merge-tree --write-tree 1c676ae7908142962e0edc43da9bee45065571cb 7c70cfef…`가 그 파일에서 `CONFLICT (content)`를 낸다. 기대: 충돌 없이 합쳐진다. 이 회차에 한해 main 커밋 `1c676ae7908142962e0edc43da9bee45065571cb`을 `git merge`로 합쳐 두 쪽의 `mod` 줄을 모두 남긴다(rustfmt의 차례). 범위 파일의 `base`를 그 커밋으로 바꿨다. 합친 트리에서 핵심 gate를 다시 통과시킨다. 다른 것은 바꾸지 않는다.

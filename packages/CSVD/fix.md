# CSVD 수정 회차 1 (주도 세션, 판정 J114)
- reviewed_commit: 2fc97627289402ead9894fcf635a9b6522df9f68

보고를 받아들인다. 초안과 다른 결정(이유 여덟, 슬롯 통째로, `hbs convert`, 대응 충돌)도 받아들인다.

## 할 것

**N1. main을 합친다.** main에 ONB-1(`7cdbb496`)이 들어왔다. ONB-1은 gate가 기대하는 `.cargo\config.toml`의 글(`jobs`를 뺌)을 바꿨다. 그래서 이 가지는 main 사본 gate의 `vendor` 단계에서 실패한다.

1. 이 가지에 main을 합친다: `git merge 7cdbb496`.
2. 충돌이 나면 푼다.
3. `scope.txt`의 base는 주도 세션이 `7cdbb496`으로 옮겼다.
4. 합친 트리에서 핵심 gate를 다시 통과시킨다.

**N2. 고정 어휘 넷(요청, 받아들임).** 아래 넷을 `ux.md` 3절의 행으로 올리고, `hbs_schema::StatusWord`(와 `ALL`)에 더한다. 두 언어로 적는다.
- `변환 안 된 줄` / `Unconverted line`
- `초안(변환 안 된 줄 <n>)` / `Draft (<n> unconverted lines)`
- `슬롯의 다른 행` / `Another row of the slot`
- `놓지 않은 보유` / `Holding not released`

함께 할 것:
- 그 낱말을 쓰는 자리(`unconverted_label` 같은 것)가 `StatusWord`에서 짓게 한다.
- 범위에 `crates/hbs_schema/**`를 더했다.
- 기존 견줌 시험이 새 행과 맞는다.

## 보고
- 같은 가지에 커밋을 더한다(합침 커밋 포함).
- 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N1, N2).
- 마지막 줄은 `REPORT CSVD <커밋> gate=PASS|FAIL`이다.
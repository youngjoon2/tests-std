# FU3-FIX-E 보고 (2회차: 문서)
- rev: 21 | package: FU3-FIX-E | status: done
- branch: pkg/FU3-FIX-E | commit: 38407a63b6ba8cadec4a8966795c023ca12030d3 | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고의 요지다. 1회차는 `report.md`(=`report-1.md`).

## 변경 요약
`7b591a3e` 위에 문서 커밋 하나(`38407a63`). 코드는 고치지 않았다.
- 이 가지의 base `899fadf5`에는 FU3-FIX-D의 문서가 없다. 그래서 FU3-FIX-D가 고친 여섯 문서는 main `811cd59f`의 바이트를 먼저 가져오고 그 위에 편집했다. 여섯은 ux, 기능 사양서, 설명서, 코드 지도 둘, 이어받기 안내다. `811cd59f`와의 차이는 이번 편집뿐이다(33줄 더함, 27줄 뺌).
1. **문서 몫.**
   - `ux.md` 3절: 새 역할 `PC 저장소` / `PC store`. 엔진이 쓴 글의 자리가 가는 역할. 「전원 장부」를 고정 낱말 「통전 기록부」로.
   - 기능 사양서 AI 조작 절: 역할 열, J91의 길(찾는 꼴, 역할, 다이제스트 불일치, 사람의 화면은 그대로), 시험과 크레이트.
   - 설명서 「에이전트에게 가는 글」: 「PC 저장소」, 「엔진이 쓴 글」 항목, 용어 짝.
   - 코드 지도 io.md(`places.rs`, `detail_with`, `src` 8 파일 1808줄), app.md(새 표면과 「글의 자리」, 시험·대본).
2. **이어받기 안내 3.4절.**
   - R-F1·R-F2 「닫힘(꾸러미 FU3-FIX-E)」과 근거.
   - 「닫힘(꾸러미 FU3-FIX-D)」은 main `811cd59`(J92): 2절 머리, 3.4절 머리, 설명서 행, 렌즈 D 행.
   - J93 줄(장비 주소는 「하지 않기로 함」).
   - 판정 범위 J84~J94.
3. **J94.**
   - E-F1: 계약 59 7절과 `hbs_engine_client.md`가 「찾는 꼴」, 「끝」, 「찾지 않는 꼴」을 나눠 적고, 지금 엔진이 그 꼴을 짓지 않는 근거를 적는다. 이어받기 안내에 「하지 않기로 함(J94)」.
   - E-F2: 계약 59 7절의 「거부의 사실은 남긴다. 다만 「묻히는 낱말」의 한계가 있다」와 그 항목. `hbs_engine_client.md`, 기능 사양서, 설명서에 한 줄씩. 이어받기 안내에 「열림(J94)」.
4. 핵심 gate PASS.

## gate 출력
```
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3102 file(s) from 88 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 738 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- E-F2는 열린 채로 남는다(J94).
- 렌즈 A 재검토의 장비 신원 물음은 J94가 판정했다(상태 낱말이고 신원 값이 아님).

## 리드에게 요청
1. 병합 때 여섯 문서는 이 가지의 판을 받아 달라. → 주도 세션의 시험 병합에서 다섯이 충돌했다. 주도 세션은 손으로 풀지 않고, 에이전트가 main `811cd59f`를 가지에 합쳐 풀게 했다(scope base를 옮김).
2. 이어받기 안내의 R-F1·R-F2 줄에 병합 뒤 main 커밋.

REPORT FU3-FIX-E 38407a63b6ba8cadec4a8966795c023ca12030d3 gate=PASS
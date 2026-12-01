# BB3-FIX-PROP 보고 (1회차)
- rev: 21 | package: BB3-FIX-PROP | status: done
- branch: pkg/BB3-FIX-PROP | commit: da63d1f4f75e344a02289e1e63913b50740b182b | gate: PASS

> 주도 세션이 옮김(요약): 에이전트의 마지막 메시지.

## 변경 요약
- **1.** 속성 시험의 `KINDS`를 68 → 75. 빠졌던 일곱: `test-name-ambiguous`, `window-reversed`, `record-lines-exceeded`, `source-not-sampled`, `pattern-invalid`, `ask-while-watching`, `operator-while-watching`.
- **2.** `hbs_plan/src/kind.rs`: `PlanKind`를 `kinds!` 매크로 선언 하나로 짓고 그 선언에서 `PlanKind::ALL`과 `as_str`이 생긴다(`hbs_debug`의 `spelled!` 꼴, 75쌍이 전과 같음을 확인). 시험 `the_list_of_kinds_holds_every_kind_of_the_crate`(손 목록을 `ALL`에 대어 빠짐을 철자로, 겹침을 길이로), `kind::every_kind_of_the_crate_has_its_own_fixed_name`. 계약 `hbs_plan.md` 2절에 `ALL`.
- **3.** VENDOR 전체 gate 기록의 최소 실패 입력을 `SMALLEST_FAILED`로 고정, 시험 `the_smallest_file_the_vendor_gate_failed_on_keeps_the_properties`(13행 `source-not-sampled`를 냄과 모든 속성).

## 근거
고치기 전(`KINDS` 68)에 새 두 시험이 실패(원문 보고에 있음). 고친 뒤 통과. 생성 파일 100,000개 임시 확인 통과(커밋 안 함).

## gate 출력
```n[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```n
## 남은 것
- `hbs_plan.md`에 없어진 `PlanKind::NotSupportedYet` / `not-supported-yet`이 남음(2절 글머리, 4.12 표, 13.3).

## 문서에 고칠 것
- `code-map/pure.md`의 `kind.rs` 행: `PlanKind::ALL`, `kinds!`.
- `handover.md`: J108 요청 6의 결함 닫힘.

## 리드에게 요청
1. `hbs_plan.md`의 `NotSupportedYet`을 지울지.

REPORT BB3-FIX-PROP da63d1f4f75e344a02289e1e63913b50740b182b gate=PASS

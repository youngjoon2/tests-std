# S1-4 수정 전달
- package: S1-4 | reviewed_commit: 74ff984d7018e23e658ab1e08ac8744641be7ff2

검토는 없었다(ADR 0026). 구현 에이전트가 막힌 곳 하나와 확인 요청을 보고했고, 주도 세션이 답한다.

## 고칠 결함

1. **막힘.** `crates/hbs_bench/tests/kind/mod.rs`의 `the_subset_boundary_is_spelled_as_in_the_script_crate`(76~79번 줄)가 `BenchKind::NotInThisStage.as_str() == hbs_script::ScriptKind::NotInThisStage.as_str()`를 단언한다. 그래서 `ScriptKind::NotInThisStage`를 없애면 `hbs_bench`의 시험이 컴파일되지 않고, 핵심 gate가 실패한다.
   결정: 보고의 (a). `scope.txt`에 그 파일 하나를 더했다. 그 둘째 `assert_eq!` 넉 줄만 지운다. `NotSupportedYet` 철자를 견주는 첫 단언은 남긴다. 그 파일의 다른 곳은 고치지 않는다.

## 기각하거나 보류한 것과 이유

- 확인 요청 R1~R4: 보고한 읽기를 모두 받아들인다. 규칙의 글자대로다.
  - R1: 깊이를 모르는 줄은 가장 깊은 열린 줄의 자식이다. 그 줄이 `Unsupported`여도 그렇다.
  - R2: 깊이를 아는 줄의 부모가 `Unsupported`이면 `child-not-allowed`다.
  - R3: 닫히지 않은 따옴표는 줄 끝 공백까지 간다(3.2절).
  - R4: `Broken`과 `Unsupported` 줄도 노드 줄로 센다. 그래서 그 뒤의 `hbt`는 `section-order`다.
  - 주도 세션이 계약 22(2단계의 문법 전체)를 쓸 때 `hbs_script.md`의 어긋나는 문장을 이 읽기에 맞춘다.
- 쓰기 범위 사고(주 체크아웃의 파일을 같은 바이트로 다시 씀): main은 깨끗하다(`git status`로 확인). 그 밖에 할 일은 없다.

## 범위

위 1만 고치고 핵심 gate를 다시 통과시킨다. `scope.txt`에 `path crates/hbs_bench/tests/kind/mod.rs`를 더했다(이유: 위 1).

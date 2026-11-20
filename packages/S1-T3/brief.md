# S1-T3 도구: 핵심 gate가 바뀐 파일을 읽는 크레이트도 고른다
- package: S1-T3 | 단계: 1 | 물결: 도구 | 차선: N

## 문제

핵심 gate는 바뀐 파일을 가진 크레이트(가장 긴 크레이트 폴더 접두어)와 범위 파일의 `crate` 항목만 clippy와 시험에 고른다(`tools\README.md`의 "Selection (core)"). 그런데 크레이트의 소스와 시험이 크레이트 밖의 파일을 컴파일 때 읽는다: `crates\hbs_ui`, `crates\hbs_shell`의 시험과 `crates\hbs_ui\src\theme.rs`는 `include_str!`로 `docs\spec\ux.md`와 `docs\spec\zed-reference.md`를 읽는다. 문서 꾸러미 S1-D2는 `ux.md`의 표를 바꾸고도 핵심 gate에서 "no crate selected"로 통과했고, 그 표를 견주는 `hbs_ui`의 시험은 병합 뒤 전체 gate에서야 실패했다(main `9977f9f`, 시험 `fixture::kit::the_fixed_strings_are_the_words_of_ux_md`).

## 목표

- 핵심 gate의 고르기에, 바뀐 파일을 컴파일 때 읽는 크레이트가 든다. 그래서 문서만 바꾼 꾸러미도 그 문서를 읽는 시험을 돌린다.
- 무엇을 "컴파일 때 읽는다"로 셀지와 그것을 찾는 방법은 이 꾸러미가 정하고 `tools\README.md`에 적는다. 이미 gate가 아는 사실(크레이트의 Rust 소스, dep-info의 컴파일된 소스 목록)을 쓸 수 있다.

## 필독

- `tools\README.md` 전체(특히 Selection, scans, "Compiled sources"), `tools\gate.ps1`, `tools\test-gate.ps1`(gate의 자체 시험).
- `AGENTS.md` 4절(새 설정과 fallback 금지), 6절.

## 계약과 접점

- 고르기는 더 넓어지기만 한다. 지금 고르는 크레이트는 그대로 고른다.
- 새 설정, 환경 변수, 정책 파일의 새 키는 두지 않는다. 찾을 수 없는 경우(예: 경로를 글자 그대로 쓰지 않은 `include_str!`)를 만나면 그 사실을 gate 출력에 보이고, 조용히 건너뛰지 않는다. 그 경우의 규칙은 이 꾸러미가 정하고 README에 적는다.
- gate의 출력 꼴(`[gate] Selection: …` 줄)은 지금 꼴을 지키고, 더한 크레이트를 무엇 때문에 골랐는지 보이는 것을 더한다.

## 범위 밖

- 크레이트의 코드, 문서, 다른 도구 스크립트(`ops\`).

## 수용 기준

1. `docs\spec\ux.md`만 바뀐 꾸러미의 핵심 gate가 `hbs_ui`와 `hbs_shell`을 고르고 그 시험을 돌린다. 이를 보는 자체 시험이 `tools\test-gate.ps1`에 있다.
2. 크레이트 밖의 파일을 읽지 않는 크레이트는 그 파일이 바뀌어도 고르지 않는다(자체 시험).
3. 찾을 수 없는 경우의 규칙(위)이 자체 시험으로 고정된다.
4. 기존 자체 시험이 모두 통과한다. 이 worktree에서 `tools\test-gate.ps1`과 핵심 gate가 통과한다.

## 추측 금지

- 크레이트가 컴파일 때 읽는 파일을 이름이나 폴더로 추측하지 않는다(예: "docs는 언제나 hbs_ui"). 소스나 컴파일러가 준 사실로 정한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-T3\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

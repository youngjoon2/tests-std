# S2-C2f 2단계 수정: S2-C2 병합 뒤 `hbs_workspace`가 컴파일되지 않는다
- package: S2-C2f | 단계: 2 | 물결: 수정(S2-C2 병합 뒤) | 차선: G

## 문제

S2-C2(계약 23)가 `hbs_files::TomlError::Syntax`에 멤버 `excerpt`를 더했다. main `78149aa`의 전체 gate가 clippy 단계에서 실패한다.

```
error[E0027]: pattern does not mention field `excerpt`
   --> crates\hbs_workspace\src\settings.rs:527:13
error: could not compile `hbs_workspace` (lib) due to 1 previous error
```

`hbs_workspace`는 G 차선 크레이트라 S2-C2의 핵심 gate(N 크레이트)가 보지 않았다(`D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 26절).

## 목표

- `hbs_workspace`와 그것을 읽는 G 크레이트가 지금의 `hbs_files` 표면으로 컴파일되고 시험을 통과한다. 설정 파일의 문법 오류에 대한 `hbs_workspace`의 답(줄, 칸, 글, 계약 27의 시험이 보는 것)은 그대로다.

## 필독

- `docs\interfaces\hbs_files.md`의 `TomlError`(14절, 16.1절), `docs\interfaces\hbs_workspace.md`의 설정 읽기(27절).

## 계약과 접점

- 고치는 것은 컴파일에 필요한 가장 작은 변경뿐이다. 계약 문서, fixture, 시험의 기대를 바꾸지 않는다. 새 `excerpt`를 쓸지는 계약 27이 정한 답을 바꾸지 않는 한에서만 네가 정한다(바꿔야 쓸 수 있으면 쓰지 않고 보고한다).

## 범위 밖

- 그 밖의 `hbs_workspace` 변경(S2-CGb2의 몫).

## 수용 기준

1. 핵심 gate가 통과한다(범위의 `crate` 줄로 `hbs_view_settings`, `hbs_view_explorer`, `hbs_view_source`, `hbstudio`의 시험도 돈다).
2. 계약 27의 시험이 고치지 않은 채 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-C2f\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

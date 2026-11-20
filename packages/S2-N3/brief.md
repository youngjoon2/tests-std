# S2-N3 2단계 물결 1a: `hbs_text` 줄 옮기기
- package: S2-N3 | 단계: 2 | 물결: 1a | 차선: N

## 문제

계약 13의 넓힘(`docs\interfaces\hbs_text.md` 4.8절)이 id를 지키는 줄 옮기기(`TextBuffer::move_lines`)의 표면과 규칙을 병합했다. 본문은 단계 골격이다. 편집기의 줄 옮기기가 이것을 쓴다.

## 목표

- `move_lines`가 4.8절대로 동작하고 `NotInThisStage`가 크레이트에서 사라진다.

## 필독

- `docs\interfaces\hbs_text.md` 전체(특히 4.8절).
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md`의 계약 13 넓힘(4절 끝), 0절, 7.2절의 S2-N3 행.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 9절 행 a의 8과 10절.

## 계약과 접점

- 4.8절의 규칙을 따른다: 자리와 거리, 줄 끝과 BOM은 제자리, id를 지킴, 빈 줄 하나와 그 id가 사라지는 경우, 같은 내용의 맞바꿈도 바뀜, 아무것도 옮기지 않는 호출, 범위 거절.
- `InvalidLines`와 `Exhausted`가 함께 맞을 때 어느 쪽이 나는지를 정하고 시험한다(결정 9절 행 a의 8). 그것을 적으려고 이 꾸러미는 `docs\interfaces\hbs_text.md`의 4.8절만 고친다(결정 10절과 11절).
- 계약 13의 바이트 성질과 이력 성질(되돌림, 다시 함)이 줄 옮기기에도 성립한다.
- `hbs_workspace`(G 차선)가 `hbs_text`를 읽는다. 그 빌드는 주도 세션의 전체 gate가 본다.

## 범위 밖

- 다른 크레이트, fixture, 문서의 위 자리 밖.

## 수용 기준

1. 옮긴 줄의 id가 남는다. 4.8절의 사례마다 시험이 있다(빈 줄이 사라지는 경우, 맞바꿈, 아무것도 옮기지 않음, 거절, 두 거절이 함께 맞는 경우).
2. 속성 시험: 임의 문서와 임의 옮기기에서 바이트 성질과 이력(되돌리면 원래 바이트와 id)이 성립한다.
3. `NotInThisStage`가 크레이트에서 사라졌다.
4. 핵심 gate가 통과한다.

## 추측 금지

- 4.8절이 정하지 않은 경우를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N3\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.

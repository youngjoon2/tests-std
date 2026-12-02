# KEY-N1 수정 회차 1 (주도 세션, 판정 J140)
- reviewed_commit: c3df05397895b0ec7cebaf8ddb879bf6c7f8e3d2

## 판정 (J140)
- **11.3의 읽기 셋은 받아들인다.** 인라인 배열은 행이 아니다(KEY-N2의 `NotATable`과 같은 결). 수식키 자리의 모르는 낱말은 `unknown-key`다. 트리와 글이 어긋나면 raw는 빈 글이다.
- **카탈로그의 빈 곳 셋을 이 회차에 닫는다.** 계약 `hbs_keymap.md`(5.3, 8.1)에 적고 시험한다.
  1. 고정이든 기본이든 `no-key` 동작에 붙은 묶음은 `Catalog::new`가 거절한다. `shell.safety.make_safe`에 잠긴 묶음 밖의 묶음이 붙어도 거절한다. J126의 4(안전 키는 하나)를 지킨다.
  2. 한 `ActionDecl`의 `contexts`에 같은 문맥이 둘이면 거절한다.
  3. 고정 묶음과 같은 키·같은 문맥의 사용자 `bind`는 거절한다. 이유는 기존 낱말에서 맞는 것을 고르고, 없으면 새 이유를 계약에 더한다.
- **바이트에서 이어지는 시험.** 바이트 → `parse_toml` → `decode_keymap`의 속성 시험, `syntax` 사례, `literal` 줄은 KEY-G1의 `hbs_workspace::Keymap` 시험에 둔다. 두 크레이트를 다 아는 자리다. 이 꾸러미에서는 하지 않는다.
- **`proptest`.** 들이지 않는다. 시드를 정한 생성기로 충분하다.
- **`EditorMenu`의 깊이.** KEY-G3의 지시에 넣는다.

## 할 것
- 위 「빈 곳 셋」을 구현하고 계약과 시험에 싣는다.
- 핵심 gate를 통과시킨다.
- 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 판정마다 한 일).
- 마지막 줄은 `REPORT KEY-N1 <커밋> gate=PASS|FAIL`.
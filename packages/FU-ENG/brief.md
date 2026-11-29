# FU-ENG 엔진 쪽 정리: 적합성 실패 글의 두 언어, 쓰지 않는 공개 함수, 주석, 디버거 벡터의 손 다이제스트 (N)

## 문제

공통 `D:\hbstudio-wt\coord\packages\FU\common.md`를 본다. 이어받기 안내 3.4절에 남은 엔진 쪽의 넷이다.

1. **적합성 실패 글이 영어만이다.** `crates/hbs_link/src/conformance/runner.rs`, `observations.rs`, `peer.rs`의 실패 글이 영어 리터럴이다. 설명서의 한계 장도 "아직 영어만"이라 적는다. 화면과 명령줄의 다른 글은 두 언어다(ADR 0037, 설계 10장, `docs/spec/ux.md` 3절).
2. **`hbs_driver_t32::state_result`를 시험만 부른다.** `crates/hbs_driver_t32/src/lib.rs`의 `pub fn state_result`를 부르는 것은 `tests/states.rs`뿐이다(AGENTS.md 10절: 쓰지 않는 코드를 남기지 않는다).
3. **`Link::launch`의 문서 주석.** `crates/hbs_link/src/session.rs`의 주석이 "cooperative termination"이라 적지만 코드는 `Termination::SafeOnEof`로 띄운다(`docs/interfaces/hbs_link.md` 2절과 같다).
4. **`conformance/debugger@1.vectors`의 손 다이제스트가 없다.** `fixtures/README.md`와 `docs/interfaces/conformance.md`가 `fixtures/s4/transport/templates.digests`(판 3)이 "`conformance/`의 벡터 여섯"을 담는다고 적는다. 그런데 `conformance/`의 벡터 파일은 일곱이고, `hbs_link`의 `builtin_vectors`(`crates/hbs_link/src/conformance/vectors.rs`)가 일곱 모두를 싣는다. 다이제스트 파일에 `debugger@1.vectors`의 줄이 없다.

## 목표

1. 적합성 실패 글을 화면 언어의 두 언어로 낸다. 두 언어의 글을 짓는 방식은 이 저장소가 이미 쓰는 길(`hbs_schema`의 언어 글 같은 것)을 따르고 새 길을 만들지 않는다. 명령줄(`hbs pack test`)과 앱(팩 관리자, 결과)이 같은 글을 같은 언어 규칙으로 보인다. 설명서의 한계 장 그 줄과 계약 문서(`docs/interfaces/conformance.md`, `hbs_link.md`)를 맞춘다.
2. `state_result`를 쓰는 제품 코드가 없으면 공개 표면에서 거두고 시험이 보는 것을 제품 코드가 실제로 쓰는 길로 옮긴다. 쓰는 제품 코드가 있어야 한다면(계약 `docs/interfaces/hbs_driver_t32.md`가 요구하면) 그 근거를 보고한다.
3. `Link::launch`의 주석을 코드대로 고친다.
4. `templates.digests`에 `debugger@1.vectors`를 더한다. 이것은 손 기준의 개정이다: 판을 올리고(규칙은 `fixtures/README.md`), 다이제스트는 시험 대상 코드가 아닌 길로 두 번 계산하고, 그 파일을 보는 시험과 문서의 "여섯"을 고친다.

## 판단 (주도 세션)

1. 이 꾸러미는 4의 몫이 계약(손 기준)의 변경이다. 1의 글은 전송 필드가 아니다(필드 이름과 기록의 꼴을 바꾸지 않는다). 적합성 판정이 기록이나 파일에 영어 글을 쓴다면, 그 바이트를 바꾸는 것이 판을 바꾸는지 보고 판을 바꿔야 하면 멈추고 보고한다.
2. 화면 문구의 고정 어휘(`ux.md` 3절)에 없는 상태 낱말을 새로 만들지 않는다. 실패 글은 원인을 말하는 글이다.

## 범위

`scope.txt`의 경로다.

## 수용 기준

1. 적합성 실패마다 두 언어의 글이 있고, 영어와 한국어 화면 언어에서 각각 그 언어의 글이 나오는 시험이 있다(명령줄과 앱의 길 각각 하나 이상).
2. `state_result`를 거뒀거나 거두지 않은 근거가 있다. 시험이 통과한다.
3. `templates.digests`의 새 판과 두 번의 계산 방법, 결과를 보고에 적는다.
4. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FU-ENG\report.md`

## 범위의 덧말 (주도 세션)

같은 물결의 다른 꾸러미와 범위가 겹치지 않게 나눴다. 시험 하네스 파일(`crates/hbs_cli/tests/hbs_cli.rs`, `crates/hbstudio/tests/hbstudio.rs` 같은 것)은 범위에 든 꾸러미만 고친다. 범위 밖의 파일을 고쳐야 하면 멈추고 보고한다(뒤의 문서 꾸러미 FU-DOC가 문서 몫을 모은다).

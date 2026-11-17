# T085 r1 보고
- Instruction-Rev: 13
- task: T085-kb-card-cache | round: 1 | status: done
- branch: task/T085-kb-card-cache | commit: 29080e8479e574efd3bae16b59a0b29ecda6bf3a | gate: PASS

## 변경 요약

- 명령 카드 보관 한도 8에서 새 명령을 거절하던 정책을 완료 결과의 LRU 축출로 교체했다. 같은 명령의 alias를 통한 캐시 적중도 최근 사용으로 갱신한다.
- 현재 선택한 실패 카드만 명시적으로 다시 조회하는 `KnowledgeSupply::retry_card(cx) -> bool`을 추가했다. 일반 선택은 보관된 실패를 재사용하며, 시간 경과·관찰로 조회하지 않는다.
- 진행 중 조회는 축출하지 않는다. 대기 재시도는 마지막 선택 하나 규칙을 따르며, 실제 실행 전에 취소되면 기존 실패를 보존한다.
- 폐기된 `CardUnavailable::CacheLimit`을 제거하고 접점 2 문서 13.6절을 새 동작으로 갱신했다.
- 카드 시험은 기존 15개 중 옛 한도 거절 시험을 교체하고 6개를 추가해 21개다. 변경은 허용된 4개 파일뿐이다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `full_cache_evicts_least_recently_used_and_alias_hit_refreshes_use`: A~H로 한도를 채운 뒤 A의 alias를 선택하고 I를 조회한다. A와 나머지 최근 항목은 같은 결과를 재사용하고, 밀려난 B만 새 조회를 한다. reload 불필요 |
| 2 | `failed_card_retries_once_per_explicit_request_and_replaces_cached_failure`: 시간 경과·일반 선택은 실패 재사용. 명시적 재시도 한 번에 호출 한 번. 실행 중 중복 호출은 거절. 다시 실패하면 다음 명시 요청까지 추가 호출 없음. 성공 후에는 재시도 거절 및 새 결과 재사용 |
| 3 | `eviction_keeps_active_query_and_caches_completion_before_latest_waiter`: 가득 찬 캐시에서 I 진행 중 캐시 적중과 대기 선택을 바꿔도 I는 끝까지 수행한다. 선택을 벗어난 I 완료도 보관하고 마지막 대기 A를 시작한다. B의 최근 사용은 보존하고 C만 축출한다. fixture 공통 장벽은 중첩 실행을 거부 |
| 4 | 아래 변이 9개 모두 컴파일 성공 후 해당 시험 실패(exit 101)로 검출. 각 실행 뒤 소스를 원래 바이트로 복원 |
| 5 | `docs/interfaces/hbs_project.md` 13.6절에 LRU 갱신·축출 시점, 진행 중 조회의 별도 수명, 재시도 접수/거절·취소·중복 방지·비용을 기록 |
| 6 | 최종 gate 결과와 시간은 아래 기록 |

추가 경계 시험:

- `retry_rejects_absent_unavailable_success_partial_and_stale_results`: 없음·사용 불가·완료/부분 성공·낡은 실패 모두 재시도 거절. 새 지식의 카드는 새 선택으로만 요청한다.
- `queued_retry_waits_once_and_superseded_retry_preserves_cached_failure`: 다른 조회 뒤에서 재시도가 한 번만 기다린다. 대기 취소 뒤 일반 선택은 기존 실패를 재사용한다.
- `retry_at_capacity_replaces_failure_without_evicting_another_card`: 가득 찬 캐시에서 재시도는 자신의 실패만 교체한다. 다른 일곱 카드는 그대로 재사용한다.
- `reload_discards_queued_retry_without_rebinding_it_to_new_knowledge`: reload는 대기 재시도를 폐기하며 새 지식에 자동 재결합하지 않는다.
- 기존 공급 우선·진행 중 동일 이름 재선택·경로 ABA·원문 보존·이어 읽기 금지·서비스 해제 시험도 유지했다.

변이 실행은 `cargo test -p hbs_project knowledge::cards_tests::<시험 이름> -j 2 --locked -- --exact`를 한 번에 하나씩 사용했다. 새 시험은 실제 hilbench·네트워크·sleep·창을 사용하지 않는다.

| 변이 | 의도적으로 깨뜨린 규칙 | 검출 시험 |
|---|---|---|
| M1 | LRU 대신 가장 최근 항목 축출 | `full_cache_evicts_least_recently_used_and_alias_hit_refreshes_use` |
| M2 | 캐시 적중을 가장 오래된 위치에 넣음 | `full_cache_evicts_least_recently_used_and_alias_hit_refreshes_use` |
| M3 | 명시적 재시도를 접수만 하고 실행하지 않음 | `failed_card_retries_once_per_explicit_request_and_replaces_cached_failure` |
| M4 | 성공 카드의 재시도를 허용 | `retry_rejects_absent_unavailable_success_partial_and_stale_results` |
| M5 | 대기 접수 시 실패를 미리 캐시에서 제거 | `queued_retry_waits_once_and_superseded_retry_preserves_cached_failure` |
| M6 | 현재 선택을 벗어난 완료 결과는 보관하지 않음 | `eviction_keeps_active_query_and_caches_completion_before_latest_waiter` |
| M7 | 재시도 시작 시 자신의 실패를 제거하지 않음 | `retry_at_capacity_replaces_failure_without_evicting_another_card` |
| M8 | 일반 선택에서도 캐시의 실패를 무시하고 재조회 | `failed_card_retries_once_per_explicit_request_and_replaces_cached_failure` |
| M9 | 낡은 실패도 재시도 허용 | `retry_rejects_absent_unavailable_success_partial_and_stale_results` |

검증 수·시간:

- 카드 시험: 21 passed / 0 failed / 0 ignored, 시험 본체 0.04초(빌드 17.45초).
- 최종 gate: 108개 test result 합계 982 passed / 0 failed / 0 ignored(문서 시험 포함). hbs_project 156 passed, 시험 본체 2.69초. gate 전체 369.0765242초.

## 설계 결정과 이유

1. 기존 작은 Vec을 오래된 사용부터 정렬해 두었다. 캐시 적중과 완료를 최근 사용으로 세며, 최대 8개의 Arc만 이동한다. 별도 시계·타이머·설정·의존성은 필요 없다. 조회 관찰은 순서를 바꾸지 않는다.
2. 새 조회를 실제 시작할 때만 완료 결과에서 한 자리를 비운다. 진행 중 조회는 완료 캐시 밖에 있고 단 하나이므로 축출 후보가 될 수 없다. 같은 지식의 완료는 선택을 벗어나도 보관한다. 지식이 바뀐 경우에는 T084의 stale/캐시 폐기 규칙을 그대로 따른다.
3. 재시도는 현재 관측된 실패에 대한 동기 접수 메서드다. 호출 직후 Querying으로 바꾸므로 중복 접수가 되지 않는다. 성공(부분 포함), 없음, 사용 불가, 낡음, 이미 진행/대기 중인 상태는 false다.
4. 대기 재시도의 실패는 실제 실행 시에만 제거한다. 먼저 제거하면 대기가 취소된 뒤 일반 선택이 암묵적 재시도가 되는 문제가 있어 이를 막았다. 재시도는 기존 한 실행 자리·마지막 대기 하나·공급 우선 규칙을 사용한다.
5. 실패 교체 시에는 그 항목만 제거해 한도가 찬 상태에서도 다른 카드를 불필요하게 밀어내지 않는다. 축출/교체된 결과의 해제는 백그라운드로 보낸다.
6. 더 이상 도달할 수 없는 CacheLimit 상태는 남기지 않았다. 현재 저장소의 소비자에는 해당 variant를 사용하는 곳이 없고, 접점 문서와 기존 시험도 함께 정리했다.

## gate 출력

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-1b83414ba1194c5e990639d00fd346ca.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 4 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

접점 2 변경: `KnowledgeSupply::retry_card(cx) -> bool` 추가, `CardUnavailable::CacheLimit` 제거, 기존 `request_card`의 보관 정책을 LRU로 변경했다. `request_card`와 `card_snapshot` 서명은 그대로다.

설명은 `docs/interfaces/hbs_project.md` 13.6절이다. 상대 트랙은 기존 `crates/hbs_project/fixtures/cards.rs`의 `Queries`, `CATALOG`, `COMPLETE`, `ERROR`를 그대로 사용해 재시도와 축출을 시험할 수 있다. 공급 표면·backend 서명·fixture 형식은 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

없음. 화면의 재시도 버튼 연결은 이 지시서의 수정 범위 밖이다. 데스크톱 입력·창 상태·스크린샷을 사용하지 않았으며 실제 화면을 확인했다고 주장하지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·매니페스트·Cargo.lock 변경 없음. 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

새 가정 없음. T084의 HC-162(명령 이름으로 ID 준비), HC-203(카드/이어 읽기 계약)과 접점 7의 근거는 그대로 연동 미검증이다. 실제 hilbench·장비를 찾거나 실행하지 않았다.

## 매니저에게 요청

없음. M2-D에서 실패 카드의 사용자 재시도를 연결할 때 이번 접점과 기존 공유 fixture를 사용할 수 있다.

## 사용자 지시

> [dev-a] T085 r1: D:\hbstudio-wt\coord\tasks\T085-kb-card-cache\brief.md를 읽고 수행

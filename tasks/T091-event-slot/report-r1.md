# T091 r1 보고
- Instruction-Rev: 13
- task: T091-event-slot | round: 1 | status: done
- branch: task/T091-event-slot | commit: b665cdd53ae91ea96cb7485bc5da5ff92e35d730 | gate: PASS

## 변경 요약

- `DebugEvent::slot()`이 TC·Sequence의 `DebugNumber` 둘 또는 슬롯 없음의 구체적 이유를 반환한다. 키 검색과 숫자 판정은 `hbs_hilbench::wire`에만 있다.
- 모델은 이 표면을 사용하며 fields의 이름·원문은 순회해 그대로 전달한다. `TranslationError`의 공개 구조는 유지하고 field를 도메인 표시 문구로 바꿨다. `KnowledgeQuery::label()`은 `Query::label()`을 호출한다.
- 접점 7 §13.4, 접점 2 §13.2·16.3과 공용 fixture를 맞췄다. 라이브 제어·조회·저장 형식은 바꾸지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 허용된 두 crate와 두 접점 문서만 변경. 매니페스트·lock 변경 없음. 최종 gate 전체 통과 |
| 2 | `event_slot_preserves_zero_and_large_integer_tokens`, `event_slot_absence_identifies_the_missing_component_before_value_validation`, `event_slot_invalid_numbers_keep_component_and_exact_raw_value`: 손으로 쓴 18개 입력. 0·큰 정수, 둘 다 없음, 각각 하나만 있음, 양쪽의 문자열·음수·소수, 지수·-0·참/거짓·배열·객체·겹친 문제의 우선순위와 원문을 확인 |
| 3 | 기존 T090 시험 전체 통과. 새 `typed_event_slot_keeps_large_tokens_and_missing_fields_unlocated`는 공용 wire 응답을 decode한 뒤 모델로 옮겨 큰 정수 둘·원문·미제공을 확인 |
| 4 | `invalid_number_rejects_whole_snapshot_and_preserves_cause`의 기존 토큰·관측 미반영 검증을 유지하고 `field == "슬롯 TC 번호"`도 검증 |
| 5 | `KnowledgeQuery::label` → `Query::label` → wire의 `query_label` 한 경로. 표시값 capabilities·catalog·KB status는 그대로이며 모델에 그 리터럴이 없음 |
| 6 | 아래 재현 명령과 전체 출력. hilbench 원문 객체의 이름 검색 0건. 단, “남은 겹침은 모두 Studio 자기 형식의 키”라는 문구에는 기존 로컬 경로 검사·오류 이름표도 해당하지 않는다는 차이가 있어 별도 판정·요청으로 기록 |
| 7 | 접점 7 §13.4에 슬롯 성공/부재/원문·판정 우선순위와 조회 이름. 접점 2 §16.3에 모델의 이동·부재 이유 비추가 결정·오류 표시 이름 표. §13.2에 이름의 공급원 |
| 8 | 아래 시험 수·시간 및 gate 원출력. 변경 파일 범위와 LF·format·clippy·의존 검사 통과 |

- 최종 gate: 총 1123개 통과, 0개 실패, 0개 ignored. 시험 실행기별 보고 시간 합계 184.77초(반올림된 각 harness 시간의 합; 빌드 제외).
- 신규 시험 4개: 경계의 슬롯 시험 3개, 모델의 공용 fixture 소비 시험 1개.
- gate 전체 시간(도구의 Stopwatch): GATE_EXIT=0 GATE_SECONDS=242.051
- 최초 실패 gate 시간: GATE_EXIT=1 GATE_SECONDS=166.811
- 관련 시험 실행기 출력:

```text
Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-874eb6918b1408ae.exe)
test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.71s
Running tests\debug_decode.rs (target\debug\deps\debug_decode-fb56a6f2cde80e39.exe)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Running unittests src\lib.rs (target\debug\deps\hbs_project-6a5b84971cd28cd9.exe)
test result: ok. 214 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.66s
```

## 설계 결정과 이유

1. `DebugEvent`에 accessor를 더했다. 원문 fields와 슬롯을 따로 저장하면 서로 달라질 수 있으므로 파생 슬롯을 저장하지 않는다. `Result<DebugEventSlot, DebugEventSlotUnavailable>`의 성공은 `DebugNumber` 둘이다.
2. 부재는 `BothAbsent`, `Missing(Tc/Sequence)`, `InvalidNumber { component, raw }`다. 미제공을 먼저 보고, 둘 다 있으면 TC 다음 Sequence 순으로 검증한다. 다른 문제도 fields에 남는다. 소수·지수·음수·문자열을 보정하지 않는다.
3. T088의 `LiveEvent`와 접점 2의 공개 구조를 유지한다. 모델은 없음의 이유를 새 칸에 더하지 않고 기존대로 slot=None으로 옮긴다. 성공한 두 토큰도 `Number::from_token`으로 각각 확인하며 실패 시 slot=None이다.
4. `TranslationError.field: &'static str`을 유지했다. 오류의 글자는 모델의 표시 용어이며 wire 키가 아니다. 원래 token과 관측 전체 미반영 동작은 유지한다. 접점 2 §16.3 표에 모든 문구를 적었다.
5. 조회 표시 문구는 wire가 소유한다. Capabilities·Catalog는 이미 있는 CLI 상수를 재사용하고 나머지 조회도 `Query::label()` 한 표면에서 준다.
6. null의 기존 처리도 유지했다. decode는 이벤트 부가 값의 null을 페이지 형태 오류로 거절한다. 이를 슬롯 부재로 바꾸지 않았다. 새 시험 작성 중 잘못 기대했던 null 사례를 기존 형태 오류 시험에 옮겼으며 제품 디코더는 고치지 않았다.

### 기계적인 확인 명령과 출력

검사할 worktree 루트의 PowerShell 5.1에서 아래 블록을 그대로 실행한다. Python 3 표준 라이브러리만 사용한다. 저장소에 검사 스크립트를 추가하지 않았다. 문자열·주석을 먼저 토큰화하고 괄호를 맞춰 시험 파일, `cfg(test)` 항목/블록, `mod tests`를 제외한다. 일반·raw 문자열을 비교한다. byte 문자열은 Rust str이 아니므로 제외한다. Windows 등 시험 외 cfg의 양쪽은 모두 검사한다.

이름 조회는 리터럴 인수의 get/get_mut/contains_key/remove/entry/pointer와 문자열 인덱싱, fields 접근을 열거한다. 변수 인수·인수 없는 accessor도 별도 위치 목록으로 출력해 원천을 확인했다. 이 검사는 Rust 타입 추론기가 아니므로 아래 위치 판정을 함께 읽는다.

```powershell
. .\ops\env.ps1
@'
from pathlib import Path
import collections
import json
import re

# Lex comments/strings before punctuation so braces inside JSON cannot end a module.
lex = re.compile(r'//[^\n]*|/\*|(?:br|cr|r)(?P<h>\#*)"[\s\S]*?"(?P=h)|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"|(?:b)?\'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^\'\\\n])\'|[A-Za-z_][A-Za-z_0-9]*|[^\s]')

def tokens(source):
    result, pos = [], 0
    while (m := lex.search(source, pos)):
        value, pos = m.group(), m.end()
        if value == '/*':
            depth = 1
            while depth:
                end = re.search(r'/\*|\*/', source[pos:])
                assert end, 'unterminated block comment'
                depth += 1 if end.group() == '/*' else -1
                pos += end.end()
            continue
        if not value.startswith('//'):
            result.append((value, m.start(), pos))
    return result

def close(ts, i):
    pairs, stack = {'(': ')', '[': ']', '{': '}'}, []
    for j in range(i, len(ts)):
        v = ts[j][0]
        if v in pairs:
            stack.append(pairs[v])
        elif v in pairs.values():
            assert stack and stack.pop() == v
            if not stack:
                return j + 1
    raise AssertionError('unclosed delimiter')

def production(ts):
    kept, i = [], 0
    while i < len(ts):
        v = ts[i][0]
        end = close(ts, i + 1) if v == '#' and ts[i + 1][0] == '[' else i
        attr = [t[0] for t in ts[i:end]]
        test = 'cfg' in attr and 'test' in attr
        test |= v == 'mod' and ts[i + 1][0] == 'tests'
        if not test:
            kept.append(ts[i]); i += 1; continue
        i = max(i, end)
        while i < len(ts):
            v = ts[i][0]
            if v in ('(', '['):
                i = close(ts, i); continue
            if v == '{':
                i = close(ts, i); break
            i += 1
            if v in (';', ','):
                break
    return kept

def literal(v):
    raw = re.fullmatch(r'r(\#*)"([\s\S]*)"\1', v)
    if raw:
        return raw[2]
    if not v.startswith('"'):
        return None
    v = re.sub(r'\\\r?\n\s*', '', v)
    v = re.sub(r'\\u\{([0-9a-fA-F_]+)\}', lambda m: chr(int(m[1].replace('_', ''), 16)), v)
    v = re.sub(r'\\x([0-9a-fA-F]{2})', lambda m: chr(int(m[1], 16)), v)
    return json.loads(v.replace(r'\0', r'\u0000').replace(r"\'", "'"))

wire = {literal(t[0]) for t in tokens(Path('crates/hbs_hilbench/src/wire.rs').read_text(encoding='utf-8'))}
wire.discard(None)
overlaps, lookups, fields = collections.defaultdict(list), [], []
dynamic = collections.defaultdict(list)
files = 0
for path in sorted(Path('crates/hbs_project/src').rglob('*.rs')):
    if 'tests' in path.parts or path.stem == 'tests' or path.stem.endswith('_tests'):
        continue
    files += 1
    source = path.read_text(encoding='utf-8')
    ts = production(tokens(source))
    def location(i):
        return f'{path.as_posix()}:{source.count(chr(10), 0, ts[i][1]) + 1}'
    for i, (v, start, end) in enumerate(ts):
        s = literal(v)
        if s is not None and s in wire:
            overlaps[s].append(location(i))
        before = [t[0] for t in ts[max(0, i - 3):i]]
        index = len(before) >= 2 and before[-1] == '[' and (re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]*', before[-2]) or before[-2] in (')', ']'))
        if s is not None and (index or
                (len(before) == 3 and before[0] == '.' and before[2] == '(' and
                 before[1] in ('get', 'get_mut', 'contains_key', 'remove', 'entry', 'pointer'))):
            lookups.append((location(i), ' '.join(before + [v])))
        if v == 'fields' and before[-1:] == ['.']:
            fields.append((location(i), ' '.join(t[0] for t in ts[i:i + 6])))
        if v in ('get', 'get_mut', 'contains_key', 'remove', 'entry', 'pointer') and before[-1:] == ['.'] and ts[i + 1][0] == '(' and literal(ts[i + 2][0]) is None:
            dynamic[path.as_posix()].append(str(source.count(chr(10), 0, start) + 1))

print(f'PRODUCTION_FILES {files}')
print(f'OVERLAPPING_LITERALS {len(overlaps)}')
for value, locations in sorted(overlaps.items()):
    print(json.dumps(value, ensure_ascii=False) + ' => ' + ', '.join(locations))
print(f'NAMED_LOOKUP_CANDIDATES {len(lookups)}')
for location, code in lookups:
    print(location + ' ' + code)
print(f'FIELDS_ACCESS_CANDIDATES {len(fields)}')
for location, code in fields:
    print(location + ' ' + code)
print('DYNAMIC_LOOKUP_OR_ACCESSOR_SITES')
for path, lines in sorted(dynamic.items()):
    print(path + ':' + ','.join(lines))
# These are the reviewed Studio state decoder and settings document, not IO maps.
assert all('/run/codec.rs:' in location for location, code in lookups), lookups
assert all('/settings/document.rs:' in location or
           ('/run/debug_bridge.rs:' in location and code.startswith('fields . iter ( )'))
           for location, code in fields), fields
print('HILBENCH_NAMED_LOOKUPS 0 (all candidates classified above)')
'@ | python -
```

```text
PRODUCTION_FILES 37
OVERLAPPING_LITERALS 8
"1" => crates/hbs_project/src/settings/document.rs:234, crates/hbs_project/src/windows.rs:150
"evidence" => crates/hbs_project/src/run/codec.rs:489
"input" => crates/hbs_project/src/run/codec.rs:75, crates/hbs_project/src/run/codec.rs:155, crates/hbs_project/src/run/codec.rs:207, crates/hbs_project/src/run/codec.rs:210
"path" => crates/hbs_project/src/run/codec.rs:70, crates/hbs_project/src/run/codec.rs:88, crates/hbs_project/src/run/codec.rs:172, crates/hbs_project/src/run/codec.rs:176, crates/hbs_project/src/run/codec.rs:191, crates/hbs_project/src/run/codec.rs:192, crates/hbs_project/src/windows.rs:84, crates/hbs_project/src/windows.rs:92, crates/hbs_project/src/windows.rs:96, crates/hbs_project/src/windows.rs:119
"phase" => crates/hbs_project/src/run/codec.rs:66, crates/hbs_project/src/run/codec.rs:153, crates/hbs_project/src/run/codec.rs:229
"run" => crates/hbs_project/src/run/codec.rs:168
"state" => crates/hbs_project/src/run/codec.rs:119
"text" => crates/hbs_project/src/run/codec.rs:71, crates/hbs_project/src/run/codec.rs:88, crates/hbs_project/src/run/codec.rs:172, crates/hbs_project/src/run/codec.rs:180, crates/hbs_project/src/run/codec.rs:191, crates/hbs_project/src/run/codec.rs:196
NAMED_LOOKUP_CANDIDATES 6
crates/hbs_project/src/run/codec.rs:85 . get_mut ( "source"
crates/hbs_project/src/run/codec.rs:133 . get ( "runs"
crates/hbs_project/src/run/codec.rs:189 . get ( "authoring"
crates/hbs_project/src/run/codec.rs:266 . get ( "observed"
crates/hbs_project/src/run/codec.rs:270 . contains_key ( "observed"
crates/hbs_project/src/run/codec.rs:326 . get ( "debug_start"
FIELDS_ACCESS_CANDIDATES 8
crates/hbs_project/src/run/debug_bridge.rs:104 fields . iter ( ) .
crates/hbs_project/src/settings/document.rs:76 fields { let raw = &
crates/hbs_project/src/settings/document.rs:100 fields . iter ( ) .
crates/hbs_project/src/settings/document.rs:103 fields [ i ] . value
crates/hbs_project/src/settings/document.rs:105 fields [ i ] ; let
crates/hbs_project/src/settings/document.rs:106 fields . get ( i +
crates/hbs_project/src/settings/document.rs:109 fields [ i - 1 ]
crates/hbs_project/src/settings/document.rs:116 fields . last ( ) {
DYNAMIC_LOOKUP_OR_ACCESSOR_SITES
crates/hbs_project/src/authoring.rs:220,243,244
crates/hbs_project/src/authoring/locations.rs:46,111,115
crates/hbs_project/src/authoring/slot_edits.rs:80,127,128,201,480,586,641,710,761,776,782,876
crates/hbs_project/src/authoring/warnings.rs:91,97
crates/hbs_project/src/knowledge/cards.rs:239,362,364
crates/hbs_project/src/run/authoring.rs:131
crates/hbs_project/src/run/codec.rs:426,439,453
crates/hbs_project/src/run/events.rs:257
crates/hbs_project/src/run/mod.rs:751,895
crates/hbs_project/src/run/store.rs:466,473
crates/hbs_project/src/settings.rs:219
crates/hbs_project/src/settings/document.rs:43,106,267,276,292,316,328,336,339,356
crates/hbs_project/src/slots.rs:350,351
HILBENCH_NAMED_LOOKUPS 0 (all candidates classified above)
```

### 남은 겹침의 위치와 판정

| 리터럴·위치 | 실제 용도와 판정 |
|---|---|
| `input`, `path`, `phase`, `text` — 출력의 `run/codec.rs` 위치 | 접점 2 §9.3·16.5의 Studio 실행 상태 판 1/2/3. input은 보관 실행 입력, phase는 intent/unknown/job 분기, path/text는 실행 복사본·저작 원천의 경로/바이트. hilbench 응답 키가 아니므로 유지 |
| `state` — `run/codec.rs:119` | 같은 Studio 상태 루트의 `object` 검사에 주는 오류 문맥 이름. JSON 키 자체는 아님. hilbench state를 검색하지 않음 |
| `run` — `run/codec.rs:168` | 같은 Studio 저장 행 검사의 오류 문맥 이름. JSON 키 자체는 아님 |
| `evidence` — `run/codec.rs:489` | 같은 Studio 증거 객체(arguments/response/detail)의 검사 문맥 이름. JSON 키 자체는 아님. response 안은 Message와 hbs_hilbench decode에 위임 |
| `path` — `windows.rs:84,92,96,119` | Studio 파일 IO의 `FileError.operation` 이름. 경로의 빈 값·NUL·상대 드라이브·구성요소 거절. hilbench JSON/CLI와 관계없음 |
| `1` — `settings/document.rs:234`, `windows.rs:150` | 설정 경로와 파일 경로에서 Windows 예약 장치 이름의 숫자 접미사를 거절하는 목록. schema 판도 JSON 키도 아님 |

이름 검색 후보 6개는 모두 Studio 상태 codec의 source/runs/authoring/observed/debug_start다. `settings/document.rs`의 fields는 로컬 설정 원문의 필드 범위 벡터이며 숫자 인덱스로 접근한다. `debug_bridge.rs`의 fields 접근은 이름을 보존하는 iter 하나뿐이다.

동적 후보도 모두 확인했다: authoring·slots는 문서 줄/슬롯/대응표, knowledge/cards는 카드 캐시 벡터 제거, run/events는 사건 벡터 제거, run/mod는 `backend.get(JobId)`와 실행 기록 벡터 제거, run/codec는 Studio 상태의 key helper, run/store는 저장 JSON의 `RawValue::get()` 원문 accessor, settings는 자체 설정/문자열 바이트 접근이다. hilbench 원문 맵의 문자열 키 조회는 없다.

## gate 출력

PowerShell 도구에서 `. .\ops\env.ps1` 뒤 직접 실행했다. cargo는 gate 안에서만, 한 번에 하나씩 `-j 2`로 실행했다. 첫 gate는 새 null 시험의 기대가 기존 decode 규칙과 달라 실패했다. 아래 실패 부분은 원출력이다. 수정 뒤 전체 gate를 다시 실행했다.

```text
failures:

---- event_slot_invalid_numbers_keep_component_and_exact_raw_value stdout ----

thread 'event_slot_invalid_numbers_keep_component_and_exact_raw_value' (42552) panicked at crates\hbs_hilbench\tests\debug_decode.rs:469:13:
{"events":[{"seq":1,"t_ms":0,"kind":"slot_started","tc":null,"sequence":1,"source_line":{"raw":true}}],"last_seq":1,"more":false}
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    event_slot_invalid_numbers_keep_component_and_exact_raw_value

test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p hbs_hilbench --test debug_decode`
[gate] FAIL [tests]: cargo failed (exit 101)
```

최종 gate의 마지막 부분 원출력:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-445dde9d7cb543269f032a45b90c4dbb.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 접점 7 추가 제안: `DebugEvent::slot`, `DebugEventSlot`, `DebugSlotComponent`, `DebugEventSlotUnavailable`, `Query::label`. 컴파일되는 공개 타입·문서·바이트 fixture를 함께 제공한다.
- 상대 트랙의 fixture: `crates/hbs_hilbench/fixtures/debug-event-slot.json`과 같은 폴더의 `debug-README.md`. 미제공/잘못된 값의 추가 바이트는 `tests/debug_decode.rs`의 `event_slot_*`에 있다. 모델 시험도 같은 공용 fixture를 사용한다.
- 접점 2의 공개 구조와 접점 8은 그대로다. 오류 field의 표시 문구와 슬롯을 받는 경로를 문서에 반영했다.

## 지시서와 다른 점, 남은 것

- 수용 기준 6의 “겹침은 Studio 자기 형식의 키뿐”을 글자 그대로 만족했다고 주장하지 않는다. 전체 검색 결과에는 기존 Windows 경로 검사의 `1`·`path`와 Studio 상태 검사 문맥 이름도 있다. 이들은 hilbench 글자가 아니다. 검출을 피하려고 분할 문자열이나 무관한 경로 검사 변경을 넣지 않았다. 위 표에 위치와 용도를 모두 남겼다. 실제 hilbench 문자열 분산과 원문 키 검색은 해소했다.
- 기존 시험의 기대 글자를 바꾸지 않았다. T090 오류 시험에는 새 표시 이름 검증을 더했고, 기존 형태 오류 시험에는 null 회귀 사례를 더했다. 첫 실패는 신규 시험의 기대 오류였으며 기존 동작 변경으로 통과시키지 않았다.
- 시험의 가짜 hilbench 응답은 지시대로 남겼다. 후속으로 `run/codec.rs`의 시험 모듈 및 모델 시험의 반복 응답 바이트를 `hbs_hilbench/fixtures`의 공용 fixture로 옮길 것을 제안한다.
- 실제 hilbench·장비·AI 에이전트 실행, 화면 읽기·입력 합성은 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 새 의존성·환경 변수·설정·fallback 없음. 매니페스트와 lock 그대로. 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

- HC-004는 문서 04 §1의 조회 예에 근거하지만 실제 설치본의 검증은 하지 않았다. label은 성공·지원·확인됨을 뜻하지 않는다.
- HC-234·HC-235/P1은 기존대로 제안·연동 미검증이다. 이벤트의 두 값이 늘 정수라는 사실을 추가하지 않았다.
- 매니저 문서 커밋 제안: HC-235에 “Studio는 tc·sequence가 모두 음 아닌 JSON 정수 토큰일 때만 이벤트 슬롯으로 읽는다. 그 밖에는 이유와 원문을 보존하며 슬롯으로 잇지 않는다. 실제 타입 보장은 미확정”을 추가해 소비 규칙과 hilbench의 미확정을 구분한다. 기존 decode의 null 형태 오류 규칙도 이 소비 규칙과 구분해 적는다. 가정 대장은 이번 범위 밖이라 고치지 않았다.

## 매니저에게 요청

- 기준 6의 잔여 리터럴 조건을 “모든 겹침의 위치·실제 용도를 판정하고 hilbench 연동 문자열이 남지 않음”으로 정리해 달라. 이 보고서는 경로 검사·오류 문맥 문자열을 Studio JSON 키라고 잘못 분류하지 않았다.
- 위 HC-235의 Studio 슬롯 해석 문장 추가와 시험 응답 fixture 정리를 후속 문서/작업으로 검토해 달라. 새 의존성이나 다른 접점 변경 요청은 없다.

## 사용자 지시

> [dev-a] T091 r1: D:\hbstudio-wt\coord\tasks\T091-event-slot\brief.md를 읽고 수행

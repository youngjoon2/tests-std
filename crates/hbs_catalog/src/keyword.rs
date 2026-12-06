//! The engine keywords as catalogue entries (contract 27 row b, package S2-CGb3; S2-C plan
//! annex B OD-D-39 (a), S2-C decisions 23 item 14 and 37): one Korean title and one line of
//! help for each of the 34 line-head keywords of `hbs_script` (design 6.2; the two of the person
//! lines since FX-ASK2, `slot` and `then` since SLOT-N1, `update` since P3-N1), keyed by the
//! keyword.
//!
//! The words are written from what design 6.2, 6.4, 6.6, 6.7 and 6.8 say each keyword does;
//! no meaning is made up. The table is written again in `hbs_catalog.md` 25, and a test
//! compares the two. Keywords take no parameters here: their grammar is contract 22's.

use hbs_script::Keyword;

/// One engine keyword with its title and its help (design 5: a command of the kind keyword).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeywordEntry {
    pub keyword: Keyword,
    /// A short Korean name of what the keyword does.
    pub title: &'static str,
    /// One line of Korean help.
    pub help: &'static str,
}

impl KeywordEntry {
    /// Product-authored keyword title and help. Pack help remains author-supplied text.
    pub fn words_in(
        &self,
        language: hbs_schema::language::Language,
    ) -> (&'static str, &'static str) {
        if language == hbs_schema::language::Language::Korean {
            return (self.title, self.help);
        }
        match self.keyword {
            Keyword::Hbt => (
                "Format version",
                "Specify the HBT version on the first line. The default is 1.",
            ),
            Keyword::Uses => (
                "Role declaration",
                "Declare the type and name of a role used in this file.",
            ),
            Keyword::Import => (
                "Import groups",
                "Import groups from another file. Its tests stay in that file.",
            ),
            Keyword::Group => (
                "Group",
                "Define a parameterized group of lines to expand at a call.",
            ),
            Keyword::Param => (
                "Group parameter",
                "Declare the name and type of a group parameter.",
            ),
            Keyword::Test => ("Test", "Start a test. The rest of the line is its title."),
            Keyword::About => (
                "Description",
                "The rest of the line is description text. Repeat for multiple lines.",
            ),
            Keyword::Id => (
                "Test ID",
                "Give the test a stable ID so its history survives title changes.",
            ),
            Keyword::Tags => ("Tags", "Name tags for run selection and explorer filters."),
            Keyword::Duts => (
                "DUT profiles",
                "List applicable DUT profiles. Other profiles skip the test.",
            ),
            Keyword::Needs => (
                "Required features",
                "List the DUT features required by the test.",
            ),
            Keyword::On => (
                "Failure policy",
                "Use on fail continue to run the next step after a failure.",
            ),
            Keyword::Watch => (
                "Watch",
                "Observe a condition in the background between setup and teardown.",
            ),
            Keyword::Setup => (
                "Setup",
                "Run the preparation lines. A failure produces a setup error.",
            ),
            Keyword::Teardown => ("Teardown", "Run cleanup even if an earlier line failed."),
            Keyword::Step => (
                "Step",
                "Group lines in the test body. A step cannot contain another step.",
            ),
            Keyword::Slot => (
                "Slot",
                "Write it as the first line of a step. The judging lines under it are judged in the slot and the step lasts to the slot's end.",
            ),
            Keyword::Within => (
                "Window",
                "Open an observation interval relative to the attached line.",
            ),
            Keyword::Expect => (
                "Expectation",
                "Check a condition. Inside a window it must be true at least once.",
            ),
            Keyword::Then => (
                "Ordered expectation",
                "Write it under an event expect in a window. The next event of the same key must meet the condition.",
            ),
            Keyword::Always => (
                "Always",
                "Require a condition to remain true throughout the window.",
            ),
            Keyword::Never => (
                "Never",
                "Require a condition to remain false throughout the window.",
            ),
            Keyword::Wait => (
                "Wait",
                "Wait for a duration, or use wait until to read until a condition is true.",
            ),
            Keyword::Let => (
                "Bind a value",
                "Give a reading a name and record its value.",
            ),
            Keyword::Call => ("Call", "Expand a group here or execute a code command."),
            Keyword::Start => (
                "Start resource",
                "Acquire a resource and name its handle after as.",
            ),
            Keyword::Update => (
                "Update",
                "Change the declared arguments of a running session. It is not stopped and started again.",
            ),
            Keyword::Stop => (
                "Release resource",
                "Release the resource acquired by start.",
            ),
            Keyword::Attach => (
                "Attach artifact",
                "Attach a handle's artifact to the result.",
            ),
            Keyword::Repeat => ("Repeat", "Repeat the body a specified number of times."),
            Keyword::For => ("For each", "Repeat the body for each listed value."),
            Keyword::In => ("Values", "Continue the value list of a for each loop."),
            Keyword::Ask => (
                "Ask a person",
                "Ask a person and wait for the answer. Yes passes, no fails.",
            ),
            Keyword::Operator => (
                "Person's step",
                "Show a person the instruction and wait for the confirmation before the next line.",
            ),
        }
    }
}

/// The 34 line-head keywords in the order of design 6.2 (the order of `hbs_script::Keyword`),
/// each once: the 29, the two of the person lines (FX-ASK2), the two of the slot forms
/// (ADR 0067) and `update` (ADR 0061).
pub const KEYWORD_ENTRIES: [KeywordEntry; 34] = [
    entry(
        Keyword::Hbt,
        "형식 판",
        "파일의 첫 줄에 HBT 형식의 판을 적는다. 없으면 1이다",
    ),
    entry(
        Keyword::Uses,
        "역할 선언",
        "이 파일이 쓰는 역할의 타입과 이름을 적는다",
    ),
    entry(
        Keyword::Import,
        "그룹 들여오기",
        "다른 파일의 그룹만 들여온다. 테스트는 들여오지 않는다",
    ),
    entry(
        Keyword::Group,
        "그룹",
        "인자를 받는 줄 묶음을 정의한다. call로 부르면 그 자리에 펼친다",
    ),
    entry(
        Keyword::Param,
        "그룹 인자",
        "그룹이 받는 인자의 이름과 타입을 적는다",
    ),
    entry(
        Keyword::Test,
        "테스트",
        "테스트 하나를 시작한다. 뒤는 줄 끝까지 그대로 제목이다",
    ),
    entry(
        Keyword::About,
        "설명",
        "뒤는 줄 끝까지 그대로 설명이다. 여러 줄로 반복해 쓸 수 있다",
    ),
    entry(
        Keyword::Id,
        "테스트 id",
        "제목을 바꿔도 이력을 잇는 테스트의 이름이다",
    ),
    entry(
        Keyword::Tags,
        "태그",
        "실행 선택과 탐색기 거르기에 쓰는 이름들이다",
    ),
    entry(
        Keyword::Duts,
        "해당 DUT 프로필",
        "이 테스트가 해당하는 DUT 프로필의 목록이다. 실행의 프로필이 목록에 없으면 건너뛴다",
    ),
    entry(
        Keyword::Needs,
        "필요한 기능",
        "이 테스트에 필요한 기능 표지다. 없으면 건너뛴다",
    ),
    entry(
        Keyword::On,
        "실패 뒤",
        "on fail stop이나 on fail continue로 실패 뒤에 다음 step을 돌지 정한다",
    ),
    entry(
        Keyword::Watch,
        "감시",
        "setup 뒤부터 teardown 전까지 배경에서 조건을 본다",
    ),
    entry(
        Keyword::Setup,
        "준비",
        "준비 줄들이다. 여기서 실패하면 오류(준비 실패)다",
    ),
    entry(
        Keyword::Teardown,
        "정리",
        "정리 줄들이다. 앞이 실패해도 돈다",
    ),
    entry(
        Keyword::Step,
        "단계",
        "본문의 줄을 묶는다. step 안에 step은 쓰지 않는다",
    ),
    entry(
        Keyword::Slot,
        "슬롯",
        "step의 첫 줄에 쓴다. 아래 판정 줄은 슬롯 안에서 판정하고 step은 슬롯의 끝까지 간다",
    ),
    entry(Keyword::Within, "창", "붙은 줄에서 세는 판정 구간을 연다"),
    entry(
        Keyword::Expect,
        "기대",
        "조건을 판정한다. 창 안에서는 구간 안에 한 번이라도 참이어야 한다",
    ),
    entry(
        Keyword::Then,
        "순서 기대",
        "창 안 사건 expect 아래에 쓴다. 같은 열쇠의 다음 차례 사건이 조건에 맞아야 한다",
    ),
    entry(
        Keyword::Always,
        "늘 참",
        "창의 구간 내내 조건이 참이어야 한다",
    ),
    entry(
        Keyword::Never,
        "한 번도 아님",
        "창의 구간에서 조건이 한 번도 참이 아니어야 한다",
    ),
    entry(
        Keyword::Wait,
        "기다림",
        "정한 시간 이상 기다린다. wait until은 조건이 참이 될 때까지 읽는다",
    ),
    entry(Keyword::Let, "값 이름", "읽은 값에 이름을 붙이고 기록한다"),
    entry(
        Keyword::Call,
        "부르기",
        "그룹을 그 자리에 펼친다. 코드 명령이면 실행한다",
    ),
    entry(
        Keyword::Start,
        "자원 시작",
        "자원을 잡고 as 뒤의 핸들 이름을 붙인다",
    ),
    entry(
        Keyword::Update,
        "갱신",
        "도는 세션의 선언된 인자를 바꾼다. 멈췄다 다시 시작하지 않는다",
    ),
    entry(Keyword::Stop, "자원 놓기", "start로 잡은 자원을 놓는다"),
    entry(
        Keyword::Attach,
        "산출물 붙이기",
        "핸들의 산출물을 결과에 붙인다",
    ),
    entry(Keyword::Repeat, "반복", "본문을 정한 횟수만큼 반복한다"),
    entry(
        Keyword::For,
        "값마다 반복",
        "for each로 나열한 값마다 본문을 반복한다",
    ),
    entry(Keyword::In, "값 줄", "for each의 값을 나눠 쓰는 줄이다"),
    entry(
        Keyword::Ask,
        "사람에게 묻기",
        "사람에게 묻고 답을 기다린다. 예이면 통과, 아니요이면 실패다",
    ),
    entry(
        Keyword::Operator,
        "사람의 단계",
        "사람에게 지시를 보이고 확인할 때까지 기다린 뒤 다음 줄로 간다",
    ),
];

const fn entry(keyword: Keyword, title: &'static str, help: &'static str) -> KeywordEntry {
    KeywordEntry {
        keyword,
        title,
        help,
    }
}

/// The entry of `keyword` in [`KEYWORD_ENTRIES`].
pub fn keyword_entry(keyword: Keyword) -> &'static KeywordEntry {
    &KEYWORD_ENTRIES[index(keyword)]
}

/// The place of `keyword` in [`KEYWORD_ENTRIES`]: the order of design 6.2. Every keyword has
/// one (the `match` has no other arm), so the lookup cannot miss.
const fn index(keyword: Keyword) -> usize {
    match keyword {
        Keyword::Hbt => 0,
        Keyword::Uses => 1,
        Keyword::Import => 2,
        Keyword::Group => 3,
        Keyword::Param => 4,
        Keyword::Test => 5,
        Keyword::About => 6,
        Keyword::Id => 7,
        Keyword::Tags => 8,
        Keyword::Duts => 9,
        Keyword::Needs => 10,
        Keyword::On => 11,
        Keyword::Watch => 12,
        Keyword::Setup => 13,
        Keyword::Teardown => 14,
        Keyword::Step => 15,
        Keyword::Slot => 16,
        Keyword::Within => 17,
        Keyword::Expect => 18,
        Keyword::Then => 19,
        Keyword::Always => 20,
        Keyword::Never => 21,
        Keyword::Wait => 22,
        Keyword::Let => 23,
        Keyword::Call => 24,
        Keyword::Start => 25,
        Keyword::Update => 26,
        Keyword::Stop => 27,
        Keyword::Attach => 28,
        Keyword::Repeat => 29,
        Keyword::For => 30,
        Keyword::In => 31,
        Keyword::Ask => 32,
        Keyword::Operator => 33,
    }
}

#[cfg(test)]
mod tests {
    use super::{KEYWORD_ENTRIES, index, keyword_entry};

    /// Every entry stands at the place of its keyword, so `keyword_entry` gives each keyword
    /// its own row.
    #[test]
    fn every_entry_is_at_the_place_of_its_keyword() {
        for (at, entry) in KEYWORD_ENTRIES.iter().enumerate() {
            assert_eq!(index(entry.keyword), at, "{}", entry.keyword.as_str());
            assert_eq!(keyword_entry(entry.keyword), entry);
        }
    }
}

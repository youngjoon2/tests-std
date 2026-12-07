//! UXR-L1: the words of this crate's failures in both languages. Every failure here is made by
//! the crate's own code on a memory peer or by pure validation; no port, device or network is
//! opened.
use super::*;
use crate::{
    Channel, ChannelSettings, FlowControl, MAX_TRANSFER_BYTES, Parity, SerialSettings, hid, memory,
    validate_open,
};
use hbs_bench::TransportAddress;
use std::{
    num::NonZeroU16,
    time::{Duration, Instant},
};

/// Two ASCII words of two or more letters side by side, outside backticks, quotes and the
/// part after a raw marker: the English prose a Korean text must not hold.
fn english_prose(text: &str) -> Option<String> {
    let text = text.split("원문:").next().unwrap_or_default();
    let mut kept = String::new();
    let mut quote = None;
    for c in text.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => {}
            None if matches!(c, '`' | '"' | '\'') => quote = Some(c),
            None => kept.push(c),
        }
    }
    let words: Vec<&str> = kept
        .split_whitespace()
        .map(|word| word.trim_matches(|c: char| c.is_ascii_punctuation()))
        .collect();
    words
        .windows(2)
        .find(|pair| {
            pair.iter()
                .all(|word| word.len() >= 2 && word.chars().all(|c| c.is_ascii_alphabetic()))
        })
        .map(|pair| pair.join(" "))
}

fn later() -> Instant {
    Instant::now() + Duration::from_secs(20)
}

fn layout(id: u8, length: u16) -> hid::ReportLayout {
    hid::ReportLayout {
        id,
        length: NonZeroU16::new(length).unwrap(),
    }
}

#[test]
fn every_table_entry_has_its_own_korean_words_and_one_english_key() {
    // Mutation: a Korean entry reverted to the English name (or left equal to it), or one
    // English key listed twice so that a lookup finds the wrong words.
    for table in [OPERATIONS, DETAILS] {
        for (index, words) in table.iter().enumerate() {
            assert_ne!(words.english, words.korean, "{words:?}");
            assert_eq!(english_prose(words.korean), None, "{words:?}");
            assert!(
                table[..index]
                    .iter()
                    .all(|prior| prior.english != words.english),
                "{words:?}"
            );
        }
    }
}

#[test]
fn failures_the_crate_makes_are_said_in_both_languages() {
    // Mutation: an operation name the crate writes is missing from the table (its Korean
    // description falls back to the backticked spelling), a kind's Korean description is
    // reverted to the English sentence, or the English description loses the operation.
    let (mut near, far) = memory::pair();
    let mut failures = vec![
        near.read(&mut [0; 1], Instant::now()).unwrap_err(),
        near.read_until(&mut [0; 4], b"", later()).unwrap_err(),
        near.read_exact(&mut vec![0; MAX_TRANSFER_BYTES + 1], later())
            .unwrap_err(),
        near.write_all(&vec![0; MAX_TRANSFER_BYTES + 1], later())
            .unwrap_err(),
        near.control_lines(later()).unwrap_err(),
    ];
    drop(far);
    failures.push(near.read(&mut [0; 1], later()).unwrap_err());
    failures.push(
        validate_open(
            TransportAddress::Tcp {
                ip: [0, 0, 0, 0],
                port: 1,
            },
            ChannelSettings::Tcp,
        )
        .unwrap_err(),
    );
    failures.push(
        validate_open(
            TransportAddress::Serial { com: 3 },
            ChannelSettings::Serial(SerialSettings {
                baud: 0,
                data_bits: 8,
                parity: Parity::None,
                stop_bits: StopBits::One,
                flow: FlowControl::None,
                dtr: false,
                rts: false,
            }),
        )
        .unwrap_err(),
    );
    // A payload of the wrong length is refused before the report is written.
    let (mut reports, peer) = hid::pair(layout(7, 3), layout(7, 3));
    failures.push(reports.write_all(&[1], later()).unwrap_err());
    // One byte of a three-byte report read as a byte stream, then a whole report asked for.
    peer.input(&[7, 1, 2], later()).unwrap();
    assert_eq!(reports.read(&mut [0; 1], later()).unwrap(), 1);
    failures.push(reports.read_report(later(), false).unwrap_err());
    // A report with another ID.
    let (mut reports, peer) = hid::pair(layout(7, 3), layout(7, 3));
    peer.input(&[9, 1, 2], later()).unwrap();
    failures.push(reports.read_report(later(), false).unwrap_err());
    // An input layout that carries only the ID cannot be read as bytes.
    let (mut reports, _peer) = hid::pair(layout(7, 1), layout(7, 3));
    failures.push(reports.read(&mut [0; 1], later()).unwrap_err());

    for failure in &failures {
        let words = failure
            .operation_words()
            .unwrap_or_else(|| panic!("no words for the operation of {failure:?}"));
        let korean = failure.description_in(true);
        let english = failure.description_in(false);
        assert_eq!(english_prose(&korean), None, "{korean}");
        assert!(korean.starts_with(words.korean), "{korean}");
        assert!(english.starts_with(words.english), "{english}");
        assert_ne!(korean, english);
    }
    let detail = failures
        .iter()
        .map(|failure| failure.description_in(true))
        .find(|text| text.contains("보고서의 일부"));
    assert!(
        detail.is_some(),
        "the product detail was not said in Korean"
    );
}

/// UXR-T3 (ACC-7.27): a count of 1 is singular. The public value can say combinations that
/// `to_dcb` never refuses. Mutation: `{stop} stop bits` or `{data_bits} data bits` for every
/// count again (`1 stop bits`), the singular for 1.5, the English words in the Korean text.
#[test]
fn the_refused_bits_are_singular_at_one() {
    for (data_bits, stop_bits, english, korean) in [
        (
            7,
            StopBits::One,
            "7 data bits cannot take 1 stop bit",
            "7, 1",
        ),
        (
            8,
            StopBits::OneAndHalf,
            "8 data bits cannot take 1.5 stop bits",
            "8, 1.5",
        ),
        (
            5,
            StopBits::Two,
            "5 data bits cannot take 2 stop bits",
            "5, 2",
        ),
        (
            1,
            StopBits::Two,
            "1 data bit cannot take 2 stop bits",
            "1, 2",
        ),
    ] {
        let problem = SettingsProblem::StopCombination {
            data_bits,
            stop_bits,
        };
        assert_eq!(problem.description_in(false), english);
        assert_eq!(
            problem.description_in(true),
            format!("함께 쓸 수 없는 데이터 비트와 정지 비트: {korean}")
        );
    }
}

#[test]
fn os_text_keeps_the_raw_marker_and_a_foreign_operation_stays_a_spelling() {
    // Mutation: OS text shown without its marker, a product detail shown as raw text, text of
    // an unnamed source marked as the system's, or `1 bytes`.
    let os = TransportError::new(
        TransportErrorKind::Io {
            code: Some(5),
            detail: "EXAMPLE system words".into(),
        },
        "read",
    );
    assert_eq!(
        os.description_in(true),
        "읽기: 입출력 실패 · 코드 5 · 운영체제 원문: EXAMPLE system words"
    );
    assert_eq!(
        os.description_in(false),
        "read: input/output failure · code 5 · OS raw text: EXAMPLE system words"
    );
    let product = TransportError::new(
        TransportErrorKind::AddressUnavailable {
            code: None,
            detail: "no present interface has the selected identity or location".into(),
        },
        "resolve USB address",
    );
    assert_eq!(
        product.description_in(true),
        "USB 주소 풀기: 주소에 닿지 못함 · 고른 신원이나 위치를 가진 인터페이스가 지금 없음"
    );
    let mut foreign = TransportError::new(
        TransportErrorKind::Io {
            code: None,
            detail: "EXAMPLE tunnel words".into(),
        },
        "EXAMPLE tunnel write",
    );
    foreign.transferred = 1;
    assert_eq!(
        foreign.description_in(true),
        "`EXAMPLE tunnel write`: 입출력 실패 · 원문: EXAMPLE tunnel words · 이미 옮긴 바이트 1바이트"
    );
    assert_eq!(
        foreign.description_in(false),
        "`EXAMPLE tunnel write`: input/output failure · Raw text: EXAMPLE tunnel words · 1 byte already transferred"
    );
    foreign.transferred = 2;
    assert!(
        foreign
            .description_in(false)
            .ends_with("2 bytes already transferred")
    );
}

// Test-only assertions and deterministic generators; no new dependency or IO.
#![allow(clippy::unwrap_used)]

use hbs_hilbench::{KbId, Query};
use hbs_rpc::{Exit, Output};

fn queries() -> [Query; 5] {
    [
        Query::Capabilities,
        Query::Catalog,
        Query::KbStatus,
        Query::KbSearch {
            query: String::new(),
            kind: String::new(),
            top_k: String::new(),
        },
        Query::KbGet {
            id: KbId::supplied(""),
        },
    ]
}

fn step(state: &mut u64) -> u64 {
    // Fixed deterministic LCG; coverage sampling, not cryptography.
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

#[test]
fn arbitrary_small_outputs_are_total_and_deterministic() {
    // ER-5 / HC-196 / T022 AC18–19. Any panic fails the property.
    let mut seed = 22_u64;
    for case in 0..1024 {
        let count = (step(&mut seed) % 257) as usize;
        let stdout = (0..count)
            .map(|_| {
                let byte = (step(&mut seed) >> 32) as u8;
                if case % 3 == 0 { byte & 0x7f } else { byte }
            })
            .collect::<Vec<_>>();
        let stderr = (0..(step(&mut seed) % 65))
            .map(|_| (step(&mut seed) >> 32) as u8)
            .collect();
        let code = match case % 4 {
            0 => None,
            1 => Some(0),
            _ => Some(step(&mut seed) as i64),
        };
        let output = Output {
            stdout,
            stderr,
            exit: Exit { code },
        };
        for query in queries() {
            let first = query.decode(&output);
            assert_eq!(first, query.decode(&output));
            if let Err(error) = first {
                assert_eq!(error.diagnostics.exit, Some(output.exit));
                assert!(error.diagnostics.stdout.unwrap().bytes.len() <= 512);
                assert!(error.diagnostics.stderr.unwrap().bytes.len() <= 512);
            }
        }
    }
}

#[test]
fn every_fixture_prefix_and_single_byte_corruption_is_total_and_deterministic() {
    // HC-156/196: valid-shaped neighborhoods include UTF-8 splits, incomplete
    // JSON and malformed nested values, unlike random noise alone.
    let fixtures: [&[u8]; 5] = [
        include_bytes!("../fixtures/capabilities.json"),
        include_bytes!("../fixtures/catalog.json"),
        include_bytes!("../fixtures/kb-status.json"),
        include_bytes!("../fixtures/kb-search.json"),
        include_bytes!("../fixtures/kb-get-partial.json"),
    ];
    for (query, bytes) in queries().into_iter().zip(fixtures) {
        // TS-8: explicitly LF, UTF-8 without BOM; text CRLF is escaped in JSON.
        assert!(std::str::from_utf8(bytes).is_ok());
        assert!(!bytes.starts_with(&[0xef, 0xbb, 0xbf]));
        assert!(bytes.ends_with(b"\n"));
        assert!(!bytes.contains(&b'\r'));
        for length in 0..=bytes.len() {
            let output = Output {
                stdout: bytes[..length].to_vec(),
                stderr: vec![0xff],
                exit: Exit { code: Some(0) },
            };
            assert_eq!(query.decode(&output), query.decode(&output));
        }
        for index in 0..bytes.len() {
            let mut stdout = bytes.to_vec();
            stdout[index] = b'!';
            let output = Output {
                stdout,
                stderr: Vec::new(),
                exit: Exit { code: Some(0) },
            };
            assert_eq!(query.decode(&output), query.decode(&output));
        }
    }
}

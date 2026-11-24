use super::{HEADER, Reason, Refusal};

pub(super) struct Row<'a> {
    pub line: usize,
    pub original: &'a str,
    pub tc: u32,
    pub slot: u32,
    pub command: String,
    pub params: Vec<(String, String)>,
    pub window: u64,
    pub description: String,
}

/// Scan one record, including quoted physical line breaks. On a malformed
/// quote outside a quoted cell resume at the next physical record.
fn record(text: &str) -> (usize, Result<Vec<String>, &'static str>) {
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut quote = false;
    let mut closed = false;
    let mut iter = text.char_indices().peekable();
    while let Some((i, c)) = iter.next() {
        if quote {
            if c == '"' {
                if iter.next_if(|(_, c)| *c == '"').is_some() {
                    cell.push('"')
                } else {
                    quote = false;
                    closed = true
                }
            } else {
                cell.push(c)
            }
            continue;
        }
        match c {
            '\n' => {
                cells.push(cell);
                return (i + 1, Ok(cells));
            }
            '\r' if iter.peek().is_some_and(|(_, c)| *c == '\n') => {
                cells.push(cell);
                return (i + 2, Ok(cells));
            }
            ',' => {
                cells.push(std::mem::take(&mut cell));
                closed = false;
                if cells.len() > 6 {
                    return bad_record(text, i, "number of columns");
                }
            }
            '"' if cell.is_empty() && !closed => quote = true,
            '"' => return bad_record(text, i, "unexpected quote"),
            _ if closed => return bad_record(text, i, "trailing quoted field data"),
            _ => cell.push(c),
        }
    }
    cells.push(cell);
    (
        text.len(),
        if quote {
            Err("unterminated quote")
        } else {
            Ok(cells)
        },
    )
}
fn bad_record(
    text: &str,
    i: usize,
    why: &'static str,
) -> (usize, Result<Vec<String>, &'static str>) {
    (
        text[i..].find('\n').map_or(text.len(), |n| i + n + 1),
        Err(why),
    )
}

pub(super) fn read(text: &str) -> (Vec<Row<'_>>, Vec<Refusal>) {
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut line = 1;
    let mut header = false;
    let mut rows = Vec::new();
    let mut errors = vec![];
    while !rest.is_empty() {
        let first = rest.split_inclusive('\n').next().unwrap_or(rest);
        if first.trim().is_empty() || first.trim_start().starts_with('#') {
            rest = &rest[first.len()..];
            line += 1;
            continue;
        }
        let (n, cells) = record(rest);
        let raw = &rest[..n];
        let original = raw
            .strip_suffix('\n')
            .unwrap_or(raw)
            .strip_suffix('\r')
            .unwrap_or(raw.trim_end_matches('\n'));
        let here = line;
        line += raw.bytes().filter(|b| *b == b'\n').count();
        rest = &rest[n..];
        let first = !header;
        header = true;
        match cells {
            Err(s) => errors.push(Refusal::new(here, original, Reason::Syntax, s)),
            Ok(c) if first => {
                if c.iter().map(String::as_str).ne(HEADER.split(','))
                    && c.iter().map(String::as_str).ne([
                        "TC#",
                        "Sequence",
                        "Command",
                        "Params",
                        "Timeout",
                        "Description",
                    ])
                {
                    errors.push(Refusal::new(here, original, Reason::Syntax, HEADER))
                }
            }
            Ok(c) => match row(here, original, &c) {
                Ok(r) => rows.push(r),
                Err((why, s)) => errors.push(Refusal::new(here, original, why, s)),
            },
        }
    }
    if !header {
        errors.push(Refusal::new(1, "", Reason::Syntax, HEADER))
    }
    (rows, errors)
}
fn row<'a>(
    line: usize,
    original: &'a str,
    c: &[String],
) -> Result<Row<'a>, (Reason, &'static str)> {
    let [tc, slot, command, params, window, description] = c else {
        return Err((Reason::Syntax, "six columns"));
    };
    let number = |s: &str| {
        let s = s.trim();
        if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
            s.parse::<u32>().ok()
        } else {
            None
        }
    };
    let missing = |s: &str| s.trim().is_empty() || s.trim() == "-";
    let tc = number(tc).ok_or((Reason::Syntax, "TC#"))?;
    let slot = number(slot).ok_or((Reason::Syntax, "Sequence"))?;
    if missing(command) {
        return Err((Reason::Syntax, "Command"));
    }
    let window = if missing(window) {
        0
    } else {
        let s = window.trim();
        s.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| s.parse::<u64>().ok())
            .flatten()
            .filter(|w| w.checked_mul(1_000_000).is_some())
            .ok_or((Reason::Syntax, "WindowTime"))?
    };
    let params = if missing(params) {
        Vec::new()
    } else {
        parameters(params).map_err(|e| (Reason::Params, e))?
    };
    Ok(Row {
        line,
        original,
        tc,
        slot,
        command: command.trim().into(),
        params,
        window,
        description: if description == "-" {
            String::new()
        } else {
            description.clone()
        },
    })
}
fn parameters(s: &str) -> Result<Vec<(String, String)>, &'static str> {
    let mut values = Vec::new();
    let mut keys = std::collections::BTreeSet::new();
    let mut start = 0;
    let mut quoted = false;
    for (i, c) in s.char_indices().chain(std::iter::once((s.len(), ';'))) {
        if c == '"' {
            quoted = !quoted
        }
        if c != ';' || quoted {
            continue;
        }
        let (key, value) = s[start..i].split_once('=').ok_or("missing equals")?;
        let key = key.trim();
        if key.is_empty() || key.contains('"') || !keys.insert(key) {
            return Err("missing or duplicate key");
        }
        let v = value.trim();
        let v = if v.starts_with('"') {
            let mut result = String::new();
            let mut chars = v.chars().skip(1).peekable();
            loop {
                match chars.next() {
                    Some('"') if chars.peek() == Some(&'"') => {
                        chars.next();
                        result.push('"')
                    }
                    Some('"') if chars.peek().is_none() => break,
                    Some('"') | None => return Err("invalid quoted parameter"),
                    Some(c) => result.push(c),
                }
            }
            result
        } else {
            if v.contains('"') {
                return Err("unexpected parameter quote");
            }
            v.into()
        };
        values.push((key.to_owned(), v));
        start = i + 1;
    }
    if quoted {
        return Err("unterminated parameter quote");
    }
    Ok(values)
}
pub(super) fn parameter(v: &str) -> String {
    if v.trim() != v || v.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_owned()
    }
}
pub(super) fn emit(cells: &[String; 6]) -> String {
    cells
        .iter()
        .map(|s| {
            if s.contains([',', '"', '\r', '\n']) {
                format!("\"{}\"", s.replace('"', "\"\""))
            } else {
                s.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quoted_csv_and_parameter_values_cross_both_quoting_layers() {
        let s = include_str!("../../../../fixtures/s7/csv/quoted.csv");
        let (rows, errors) = read(s);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.line, 4);
        assert_eq!(row.window, 0);
        assert_eq!(row.description, "곁글");
        assert_eq!(
            row.params,
            [
                ("a".into(), "v;z=1".into()),
                ("b".into(), "".into()),
                ("c".into(), "0".into()),
                ("d".into(), "false".into())
            ]
        );
        assert!(row.original.contains("-,곁글"));
    }
    #[test]
    fn quoted_newlines_are_data_and_malformed_records_keep_their_positions() {
        let s = format!(
            "{HEADER}\n1,1,Wait,,1,\"one\n# two\"\n1,2,Wait,,1,\"ok\"invalid\n1,3,Wait,,1,done\n"
        );
        let (rows, errors) = read(&s);
        assert_eq!(rows.iter().map(|r| r.line).collect::<Vec<_>>(), [2, 5]);
        assert_eq!(rows[0].description, "one\n# two");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].line, 4);
    }
    #[test]
    fn old_time_header_is_accepted_alone_and_invalid_rows_keep_their_source_numbers() {
        let old = HEADER.replace("WindowTime", "Timeout");
        let input = format!("\u{feff}# source\r\n\r\n{old}\r\n1,1,Wait,-,-,-\r\n");
        let (rows, errors) = read(&input);
        assert!(errors.is_empty());
        assert_eq!(rows[0].line, 4);
        assert_eq!(rows[0].window, 0);
        assert!(rows[0].description.is_empty());
        for head in [
            format!("{HEADER},Timeout"),
            HEADER.replace("Sequence", "TC#"),
        ] {
            let (_, errors) = read(&format!("{head}\n"));
            assert_eq!(errors[0].line, 1);
            assert_eq!(errors[0].original, head);
        }
        let bad = format!(
            "{HEADER}\n-,1,Wait,,0,\n1,-,Wait,,2,\n1,2,-,,2,\n1,3,Wait,,-2,\n1,4,Wait,,20000000000000,\n"
        );
        let (rows, errors) = read(&bad);
        assert!(rows.is_empty());
        assert_eq!(
            errors.iter().map(|e| e.line).collect::<Vec<_>>(),
            [2, 3, 4, 5, 6]
        );
    }

    proptest::proptest! {
        #[test]
        fn quoting_params_inside_csv_recovers_each_character(
            value in proptest::collection::vec(proptest::sample::select(vec!['가','a','0',' ',';', '=', ',', '\n','\r','"','#']),0..60)
        ) {
            let value:String=value.into_iter().collect();
            let fields=["1".into(),"2".into(),"Read".into(),format!("key={}",parameter(&value)),"3".into(),String::new()];
            let encoded=format!("{HEADER}\n{}\n",emit(&fields));
            let (rows,errors)=read(&encoded);
            proptest::prop_assert!(errors.is_empty(),"{:?}",errors);
            proptest::prop_assert_eq!(rows[0].params.as_slice(), &[("key".to_string(), value)]);
        }
    }
}

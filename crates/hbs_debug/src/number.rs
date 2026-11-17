use std::cmp::Ordering;

/// An unsigned decimal token, without a machine-integer ceiling or rounding.
/// Parsing validates spelling only; the original token is returned on requests.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Number(String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidNumber(pub String);

impl Number {
    pub fn new(value: u64) -> Self {
        Self(value.to_string())
    }

    pub fn from_token(token: &str) -> Result<Self, InvalidNumber> {
        if token.is_empty()
            || !token.bytes().all(|byte| byte.is_ascii_digit())
            || (token.len() > 1 && token.starts_with('0'))
        {
            return Err(InvalidNumber(token.to_owned()));
        }
        Ok(Self(token.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn to_u64(&self) -> Option<u64> {
        self.0.parse().ok()
    }

    // Only event cursors use arithmetic. Pause sequence tokens are only compared/copied.
    pub(crate) fn successor(&self) -> Self {
        let mut digits: Vec<_> = self.0.chars().collect();
        for digit in digits.iter_mut().rev() {
            if *digit != '9' {
                *digit = char::from(*digit as u8 + 1);
                return Self(digits.into_iter().collect());
            }
            *digit = '0';
        }
        digits.insert(0, '1');
        Self(digits.into_iter().collect())
    }
}

impl Ord for Number {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.cmp(&other.0))
    }
}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Display for InvalidNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid unsigned decimal token: {:?}", self.0)
    }
}

impl std::error::Error for InvalidNumber {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_cursor_carry_crosses_decimal_and_machine_integer_boundaries() {
        // HC-235: consecutive event tokens remain exact even past u64.
        for (before, after) in [
            ("0", "1"),
            ("9", "10"),
            ("99", "100"),
            ("18446744073709551615", "18446744073709551616"),
            ("99999999999999999999", "100000000000000000000"),
        ] {
            assert_eq!(
                Number::from_token(before).unwrap().successor().as_str(),
                after
            );
        }
    }
}

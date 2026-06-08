//! Exact wei-to-ether conversion.

pub(crate) const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParseError {
    Empty,
    InvalidDigit(char),
    Overflow,
}

impl ParseError {
    pub(crate) fn message(self) -> String {
        match self {
            ParseError::Empty => "expected a decimal wei amount".to_string(),
            ParseError::InvalidDigit(ch) => format!("invalid digit: {ch}"),
            ParseError::Overflow => "amount does not fit in u128".to_string(),
        }
    }
}

pub(crate) fn parse_wei(input: &str) -> Result<u128, ParseError> {
    if input.is_empty() {
        return Err(ParseError::Empty);
    }
    let mut value = 0u128;
    for ch in input.chars() {
        if !ch.is_ascii_digit() {
            return Err(ParseError::InvalidDigit(ch));
        }
        let digit = ch as u8 - b'0';
        value = value.checked_mul(10).ok_or(ParseError::Overflow)?;
        value = value.checked_add(digit as u128).ok_or(ParseError::Overflow)?;
    }
    Ok(value)
}

fn split_wei(wei: u128) -> (u128, u128) {
    (wei / WEI_PER_ETHER, wei % WEI_PER_ETHER)
}

fn fraction_digits(fraction: u128) -> String {
    let mut digits = format!("{:018}", fraction);
    while digits.ends_with('0') {
        digits.pop();
    }
    digits
}

pub(crate) fn format_wei(wei: u128) -> String {
    let (whole, fraction) = split_wei(wei);
    if fraction == 0 {
        return whole.to_string();
    }
    format!("{whole}.{}", fraction_digits(fraction))
}

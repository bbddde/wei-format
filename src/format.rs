//! Exact conversion from wei to an ether-denominated decimal string.
//!
//! The formatter works entirely with `u128` values. It separates the whole
//! ether part from the fractional remainder and trims only trailing zeroes,
//! so no floating-point rounding is possible.

pub(crate) const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;
const FRACTION_DIGITS: usize = 18;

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

/// Parses an unsigned decimal wei amount.
///
/// Only ASCII digits are accepted. Leading zeroes are allowed, while signs,
/// separators, and whitespace are rejected.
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

/// Splits a wei amount into whole ether and fractional wei.
fn split_wei(wei: u128) -> (u128, u128) {
    (wei / WEI_PER_ETHER, wei % WEI_PER_ETHER)
}

/// Renders the fractional remainder with trailing zeroes removed.
fn fraction_digits(fraction: u128) -> String {
    let mut digits = format!("{:018}", fraction);
    while digits.ends_with('0') {
        digits.pop();
    }
    digits
}

/// Formats a wei amount as an ether decimal string.
///
/// Whole amounts omit the decimal point. Fractional amounts keep exactly the
/// significant digits needed to represent the remainder at 18 decimal places.
pub(crate) fn format_wei(wei: u128) -> String {
    let (whole, fraction) = split_wei(wei);
    if fraction == 0 {
        return whole.to_string();
    }
    format!("{whole}.{}", fraction_digits(fraction))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_formats_without_fraction() {
        assert_eq!(format_wei(0), "0");
    }

    #[test]
    fn whole_ether_omits_decimal_point() {
        assert_eq!(format_wei(WEI_PER_ETHER), "1");
        assert_eq!(format_wei(42 * WEI_PER_ETHER), "42");
    }

    #[test]
    fn common_amount_trims_trailing_zeroes() {
        assert_eq!(format_wei(1_234_500_000_000_000_000), "1.2345");
    }

    #[test]
    fn one_wei_uses_eighteen_fraction_digits() {
        assert_eq!(format_wei(1), "0.000000000000000001");
    }

    #[test]
    fn leading_fraction_zeroes_are_preserved() {
        assert_eq!(format_wei(1_000_000_000_000_000_010), "1.00000000000000001");
    }

    #[test]
    fn largest_sub_ether_is_just_under_one() {
        assert_eq!(format_wei(WEI_PER_ETHER - 1), "0.999999999999999999");
    }

    #[test]
    fn max_u128_formats_without_overflow() {
        assert_eq!(
            format_wei(u128::MAX),
            "340282366920938463463.374607431768211455"
        );
    }

    #[test]
    fn split_wei_separates_whole_and_fraction() {
        assert_eq!(split_wei(1_500_000_000_000_000_000), (1, 500_000_000_000_000_000));
    }

    #[test]
    fn fraction_digits_trims_trailing_zeroes() {
        assert_eq!(fraction_digits(123_000_000_000_000_000), "123");
    }

    #[test]
    fn fraction_digits_preserves_internal_zeroes() {
        assert_eq!(fraction_digits(100_000_000_000_000_001), "100000000000000001");
    }

    #[test]
    fn parse_accepts_leading_zeroes() {
        assert_eq!(parse_wei("000123"), Ok(123));
    }

    #[test]
    fn parse_accepts_zero() {
        assert_eq!(parse_wei("0"), Ok(0));
    }

    #[test]
    fn parse_accepts_u128_max() {
        assert_eq!(
            parse_wei("340282366920938463463374607431768211455"),
            Ok(u128::MAX)
        );
    }

    #[test]
    fn parse_rejects_empty_input() {
        assert_eq!(parse_wei(""), Err(ParseError::Empty));
    }

    #[test]
    fn parse_rejects_non_digit() {
        assert_eq!(parse_wei("12x"), Err(ParseError::InvalidDigit('x')));
    }

    #[test]
    fn parse_rejects_sign_prefix() {
        assert_eq!(parse_wei("+12"), Err(ParseError::InvalidDigit('+')));
    }

    #[test]
    fn parse_rejects_overflow() {
        assert_eq!(
            parse_wei("340282366920938463463374607431768211456"),
            Err(ParseError::Overflow)
        );
    }
}

use std::num::NonZeroUsize;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, space1, usize},
    combinator::{all_consuming, map, map_res, value},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

use crate::custom_error::AocError;

/// A machine's button
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Button {
    Constant(usize),
    Mul(usize),
    Div(NonZeroUsize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    /// Apply the button to a number. Fails with `AocError::Overflow` if the
    /// result doesn't fit in a `usize`.
    pub(crate) fn apply(&self, input: usize) -> Result<usize, AocError> {
        match *self {
            Self::Constant(n) => append_digits(input, n).ok_or(AocError::Overflow),
            Self::Mul(n) => input.checked_mul(n).ok_or(AocError::Overflow),
            Self::Div(n) => Ok(input / n),
            Self::Replace(s, r) => replace_digits(input, s, r).ok_or(AocError::Overflow),
            Self::Backspace => Ok(input / 10),
            Self::Octal => as_octal(input).ok_or(AocError::Overflow),
        }
    }

    /// Apply the button, but do nothing if the result would be greater than `L`
    pub(crate) fn apply_limited<const L: usize>(&self, input: usize) -> usize {
        match self.apply(input) {
            Ok(result) if result <= L => result,
            // an overflow is greater than any limit
            _ => input,
        }
    }
}

/// Parse one button, brackets included, e.g. `[1->9]`
fn parse_button(input: &str) -> IResult<&str, Button> {
    let label = alt((
        value(Button::Octal, tag("oct")),
        value(Button::Backspace, tag("bksp")),
        map(preceded(char('*'), usize), Button::Mul),
        map(
            preceded(
                char('/'),
                map_res(usize, NonZeroUsize::try_from),
            ),
            Button::Div,
        ),
        // before `Constant`, which would accept the `A` of `A->B`
        map(
            separated_pair(usize, tag("->"), usize),
            |(s, r)| Button::Replace(s, r),
        ),
        map(usize, Button::Constant),
    ));
    delimited(char('['), label, char(']')).parse(input)
}

pub(crate) fn parse_input(input: &str) -> IResult<&str, Vec<Button>> {
    all_consuming(parse_buttons).parse(input.trim_end())
}

/// Parse a line of space separated buttons
fn parse_buttons(input: &str) -> IResult<&str, Vec<Button>> {
    separated_list1(space1, parse_button).parse(input)
}

fn digits(n: usize) -> u32 {
    n.checked_ilog10().unwrap_or(0) + 1
}

fn append_digits(input: usize, n: usize) -> Option<usize> {
    let digits = digits(n);
    10usize
        .checked_pow(digits)?
        .checked_mul(input)?
        .checked_add(n)
}

fn replace_digits(input: usize, s: usize, r: usize) -> Option<usize> {
    let as_str = input.to_string();
    let new_str = as_str.replace(&s.to_string(), &r.to_string());
    new_str.parse().ok()
}

fn as_octal(input: usize) -> Option<usize> {
    format!("{input:o}").parse().ok()
}

#[cfg(test)]
mod tests {
    // Tests for what lives above go here, so they run once, not once per part.
    use rstest::rstest;

    use super::*;

    fn div(n: usize) -> Button {
        Button::Div(NonZeroUsize::new(n).expect("non-zero divisor"))
    }

    #[rstest]
    #[case::constant("[7]", Button::Constant(7))]
    #[case::multi_digit_constant("[120]", Button::Constant(120))]
    #[case::mul("[*11]", Button::Mul(11))]
    #[case::div("[/7]", div(7))]
    #[case::replace("[1->9]", Button::Replace(1, 9))]
    #[case::replace_zero("[0->8]", Button::Replace(0, 8))]
    #[case::octal("[oct]", Button::Octal)]
    #[case::backspace("[bksp]", Button::Backspace)]
    fn test_parse_button(#[case] input: &str, #[case] expected: Button) {
        assert_eq!(Ok(("", expected)), parse_button(input));
    }

    #[rstest]
    #[case::empty("")]
    #[case::empty_label("[]")]
    #[case::unknown_label("[hex]")]
    #[case::unclosed("[7")]
    #[case::unopened("7]")]
    #[case::division_by_zero("[/0]")]
    #[case::missing_operand("[*]")]
    #[case::missing_replacement("[1->]")]
    fn test_parse_button_rejects(#[case] input: &str) {
        assert!(parse_button(input).is_err());
    }

    #[test]
    fn test_parse_buttons_stops_at_newline() {
        let expected = vec![
            Button::Constant(9),
            Button::Mul(9),
            div(2),
            Button::Replace(1, 9),
            Button::Octal,
            Button::Backspace,
        ];

        assert_eq!(
            Ok(("\n", expected)),
            parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]\n")
        );
    }

    #[rstest]
    #[case::single_digit(Button::Constant(3), 12, 123)]
    #[case::multi_digit(Button::Constant(12), 3, 312)]
    #[case::constant_with_zero_inside(Button::Constant(10), 5, 510)]
    #[case::append_zero(Button::Constant(0), 7, 70)]
    #[case::append_to_zero(Button::Constant(7), 0, 7)]
    #[case::zero_to_zero(Button::Constant(0), 0, 0)]
    fn test_constant(#[case] button: Button, #[case] input: usize, #[case] expected: usize) {
        assert_eq!(expected, button.apply(input).unwrap());
    }

    #[rstest]
    #[case::plain(Button::Mul(3), 14, 42)]
    #[case::by_one(Button::Mul(1), 14, 14)]
    #[case::by_zero(Button::Mul(0), 14, 0)]
    #[case::of_zero(Button::Mul(14), 0, 0)]
    fn test_mul(#[case] button: Button, #[case] input: usize, #[case] expected: usize) {
        assert_eq!(expected, button.apply(input).unwrap());
    }

    #[rstest]
    #[case::exact(div(2), 10, 5)]
    #[case::truncates(div(3), 10, 3)]
    #[case::divisor_larger(div(11), 10, 0)]
    #[case::by_one(div(1), usize::MAX, usize::MAX)]
    #[case::of_zero(div(5), 0, 0)]
    fn test_div(#[case] button: Button, #[case] input: usize, #[case] expected: usize) {
        assert_eq!(expected, button.apply(input).unwrap());
    }

    #[rstest]
    #[case::every_occurrence(Button::Replace(1, 2), 1213, 2223)]
    #[case::multi_digit_match(Button::Replace(12, 7), 12312, 737)]
    #[case::longer_replacement(Button::Replace(3, 45), 313, 45145)]
    #[case::no_match(Button::Replace(9, 1), 1234, 1234)]
    #[case::leading_zero_dropped(Button::Replace(1, 0), 105, 5)]
    #[case::becomes_zero(Button::Replace(1, 0), 1, 0)]
    #[case::replace_zeros(Button::Replace(0, 8), 1002, 1882)]
    #[case::replace_zero_value(Button::Replace(0, 8), 0, 8)]
    fn test_replace(#[case] button: Button, #[case] input: usize, #[case] expected: usize) {
        assert_eq!(expected, button.apply(input).unwrap());
    }

    #[rstest]
    #[case::several_digits(1234, 123)]
    #[case::trailing_zero(100, 10)]
    #[case::single_digit(7, 0)]
    #[case::zero(0, 0)]
    fn test_backspace(#[case] input: usize, #[case] expected: usize) {
        assert_eq!(
            expected,
            Button::Backspace.apply(input).unwrap()
        );
    }

    #[rstest]
    #[case::zero(0, 0)]
    #[case::below_base(7, 7)]
    #[case::base(8, 10)]
    #[case::two_digits(15, 17)]
    #[case::base_squared(64, 100)]
    fn test_octal(#[case] input: usize, #[case] expected: usize) {
        assert_eq!(
            expected,
            Button::Octal.apply(input).unwrap()
        );
    }

    #[rstest]
    #[case::constant_shift(Button::Constant(1), usize::MAX)]
    #[case::constant_add(Button::Constant(9), usize::MAX / 10)]
    #[case::mul(Button::Mul(2), usize::MAX)]
    fn test_overflow(#[case] button: Button, #[case] input: usize) {
        assert!(matches!(
            button.apply(input),
            Err(AocError::Overflow)
        ));
    }

    #[rstest]
    #[case::within(Button::Mul(2), 4096, 8192)]
    #[case::too_big(Button::Mul(2), 8192, 8192)]
    #[case::exactly_the_limit(Button::Mul(3), 3333, 9999)]
    #[case::append_up_to_the_limit(Button::Constant(9), 999, 9999)]
    #[case::five_octal_digits(Button::Octal, 9999, 9999)]
    #[case::overflowing_mul(Button::Mul(9_223_372_036_854_775_807), 2, 2)]
    #[case::overflowing_constant(Button::Constant(usize::MAX), 2, 2)]
    #[case::overflowing_replace(Button::Replace(1, 1_000_000), 1111, 1111)]
    fn test_apply_limited(#[case] button: Button, #[case] input: usize, #[case] expected: usize) {
        assert_eq!(
            expected,
            button.apply_limited::<9999>(input)
        );
    }
}

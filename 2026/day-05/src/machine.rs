use std::{collections::HashSet, num::NonZeroUsize};

use crate::custom_error::AocError;

/// A machine's button
pub(crate) enum Button {
    Constant(usize),
    Mul(usize),
    Div(NonZeroUsize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, input: usize) -> Result<usize, AocError> {
        match *self {
            Self::Constant(n) => append_digits(input, n).ok_or(AocError::Overflow),
            Self::Mul(n) => input.checked_mul(n).ok_or(AocError::Overflow),
            Self::Div(n) => Ok(input / n),
            Self::Replace(s, r) => Ok(replace_digits(input, s, r)),
            Self::Backspace => Ok(input / 10),
            Self::Octal => Ok(as_octal(input)),
        }
    }
}

fn append_digits(input: usize, n: usize) -> Option<usize> {
    let digits = n.checked_ilog10().unwrap_or(0) + 1;
    10usize
        .checked_pow(digits)?
        .checked_mul(input)?
        .checked_add(n)
}

fn replace_digits(input: usize, s: usize, r: usize) -> usize {
    let as_str = input.to_string();
    let new_str = as_str.replace(&s.to_string(), &r.to_string());
    new_str.parse::<usize>().expect("should be a number")
}

fn as_octal(input: usize) -> usize {
    format!("{input:o}")
        .parse()
        .expect("octal digits are all in decimal digits")
}

/// Return all distinct values obtained by pushing up to k buttons
fn distinct_values(buttons: &[Button], k: usize) -> Result<impl Iterator<Item = usize>, AocError> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..k {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let new = button.apply(value)?;
                if seen.insert(new) {
                    next.push(new);
                }
            }
        }
        frontier = next;
    }
    Ok(seen.into_iter())
}

#[cfg(test)]
mod tests {
    use std::iter::repeat_n;

    use itertools::Itertools;
    // Tests for what lives above go here, so they run once, not once per part.
    use rstest::rstest;

    use super::*;

    fn div(n: usize) -> Button {
        Button::Div(NonZeroUsize::new(n).expect("non-zero divisor"))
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

    fn sorted_distinct_values(buttons: &[Button], k: usize) -> Vec<usize> {
        let values = distinct_values(buttons, k).expect("no press should fail");
        let mut v = values.collect_vec();
        v.sort_unstable();
        v
    }

    #[rstest]
    #[case::single_button(&[Button::Constant(3)], 1, &[0, 3])]
    #[case::one_press_each(&[Button::Constant(1), Button::Constant(2)], 1, &[0, 1, 2])]
    #[case::keeps_intermediate_values(
        &[Button::Constant(1), Button::Constant(2)],
        2,
        &[0, 1, 2, 11, 12, 21, 22]
    )]
    #[case::duplicates_are_merged(&[Button::Constant(1), Button::Constant(1)], 2, &[0, 1, 11])]
    #[case::leading_no_op(&[Button::Mul(3), Button::Constant(2)], 2, &[0, 2, 6, 22])]
    #[case::back_to_zero(&[Button::Constant(7), Button::Backspace], 2, &[0, 7, 77])]
    #[case::only_no_ops(&[Button::Mul(3), Button::Backspace], 2, &[0])]
    #[case::zero_presses(&[Button::Constant(3)], 0, &[0])]
    #[case::one_button_repeated(&[Button::Constant(3)], 2, &[0, 3, 33])]
    #[case::no_buttons(&[], 1, &[0])]
    fn test_distinct_values(
        #[case] buttons: &[Button],
        #[case] k: usize,
        #[case] expected: &[usize],
    ) {
        assert_eq!(
            expected,
            sorted_distinct_values(buttons, k)
        );
    }

    #[rstest]
    fn test_distinct_values_check_against_brute_force(#[values(1, 2, 3, 4, 5, 6)] k: usize) {
        let buttons = [
            Button::Constant(12),
            Button::Mul(3),
            div(2),
            Button::Replace(1, 4),
            Button::Octal,
            Button::Backspace,
        ];

        // Same walk, but every press of every sequence is applied.
        let mut exhaustive = HashSet::from([0]);
        for sequence in repeat_n(buttons.iter(), k).multi_cartesian_product() {
            let mut state = 0;
            for button in sequence {
                let new_state = button.apply(state).expect("no press should fail");
                exhaustive.insert(new_state);
                state = new_state;
            }
        }
        let mut expected: Vec<usize> = exhaustive.into_iter().collect();
        expected.sort_unstable();

        assert_eq!(
            expected,
            sorted_distinct_values(&buttons, k)
        );
    }

    #[test]
    fn test_distinct_values_matches_the_puzzle_example() {
        let buttons = [
            Button::Constant(9),
            Button::Mul(9),
            div(2),
            Button::Replace(1, 9),
            Button::Octal,
            Button::Backspace,
        ];

        assert_eq!(
            4268,
            sorted_distinct_values(&buttons, 3).iter().sum::<usize>()
        );
    }

    #[test]
    fn test_distinct_values_reports_overflow() {
        let buttons = [Button::Constant(usize::MAX), Button::Mul(2)];

        assert!(matches!(
            distinct_values(&buttons, 2),
            Err(AocError::Overflow)
        ));
    }
}

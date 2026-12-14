use std::collections::HashSet;

use crate::{custom_error::AocError, machine::*};

#[tracing::instrument(skip_all)]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, buttons) =
        parse_input(input).map_err(|e| miette::miette!("failed to parse input: {e:?}"))?;
    let result = distinct_values(&buttons, 3)?.sum::<usize>();
    Ok(result.to_string())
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
    use std::{iter::repeat_n, num::NonZeroUsize};

    use itertools::Itertools;
    use rstest::rstest;

    use super::*;

    fn div(n: usize) -> Button {
        Button::Div(NonZeroUsize::new(n).expect("non-zero divisor"))
    }

    #[test]
    fn test_process() -> miette::Result<()> {
        // Placeholder: matches the stub above. Replace it with the puzzle's example.
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("4268", process(input)?);
        Ok(())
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

use crate::machine::{Button, parse_input};

#[tracing::instrument(skip_all)]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, buttons) =
        parse_input(input).map_err(|e| miette::miette!("failed to parse input: {e:?}"))?;
    let result = distinct_values(&buttons).sum::<usize>();
    Ok(result.to_string())
}

/// Return all distinct values obtained by pushing any number of buttons,
/// on a screen that shows at most four digits
fn distinct_values(buttons: &[Button]) -> impl Iterator<Item = usize> {
    let mut seen = [false; 10_000];
    seen[0] = true;
    let mut frontier = vec![0];

    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let new = button.apply_limited::<9999>(value);
                if !seen[new] {
                    seen[new] = true;
                    next.push(new);
                }
            }
        }
        frontier = next;
    }
    seen.into_iter()
        .enumerate()
        .filter_map(|(value, seen)| seen.then_some(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        // The puzzle's example.
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("35332647", process(input)?);
        Ok(())
    }
}

use crate::machine::*;

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    Ok("part1".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        // Placeholder: matches the stub above. Replace it with the puzzle's example.
        let input = "";
        assert_eq!("part1", process(input)?);
        Ok(())
    }
}

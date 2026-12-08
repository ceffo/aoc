use std::cmp::Reverse;

use nom::{
    IResult,
    Parser, 
    character::complete::{line_ending, u32}, 
    multi::separated_list1,
    combinator::all_consuming
};

#[tracing::instrument(skip_all)]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, values) = parse_input(input.trim_end())
    .map_err(|e| miette::miette!("Failed to parse input: {}", e))?;
    let sorted = ids_by_frequency(&values);
    // multiply the top three values together
    let result = sorted.iter().rev().take(3).product::<u32>();
    Ok(result.to_string())
}

#[tracing::instrument(skip_all)]
pub fn parse_input(input: &str) -> IResult<&str, Vec<u32>> {
    all_consuming(separated_list1(line_ending, u32)).parse(input)
}

#[tracing::instrument(skip_all)]
fn ids_by_frequency(values: &[u32]) -> Vec<u32> {
    let mut counts = std::collections::HashMap::new();
    for &value in values {
        *counts.entry(value).or_insert(0) += 1;
    }
    let mut sorted: Vec<(u32, u32)> = counts.into_iter().collect();
    sorted.sort_by_key(|p| Reverse(p.1));
    sorted.into_iter().map(|(value, _)| value).collect()   
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    static INPUT : &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]

    fn test_parse_input() {
        let expected = vec![57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76];
        let actual = parse_input(INPUT).unwrap().1;
        assert_eq!(expected, actual);
    }

    #[rstest]
    #[case(&[1,2,2, 3, 3, 3, 4, 4, 4, 4], vec![4, 3, 2, 1])]
    fn test_sort_by_count(#[case] input : &[u32], #[case] expected: Vec<u32>) {
        let actual = ids_by_frequency(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_process() -> miette::Result<()> {
        assert_eq!("193050", process(INPUT)?);
        Ok(())
    }
}

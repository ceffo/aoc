use crate::common::*;
use miette::miette;

#[tracing::instrument(skip_all)]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, barcodes) = parse_input(input).map_err(|e| miette!("failed to parse input: {}", e))?;
    let result = barcodes.iter().map(least_instructions).sum::<usize>();
    Ok(result.to_string())
}

#[tracing::instrument(skip_all)]
fn least_instructions(barcode: &BarCode) -> usize {
    (1..=barcode.colors.len())
        .find(|&l| has_instruction_of_length(barcode, l))
        .expect("a period equal to the barcode length should always work")
}

#[tracing::instrument(skip_all)]
fn has_instruction_of_length(barcode: &BarCode, l: usize) -> bool {
    let mut slots = vec![None; l];
    for (i, &bc) in barcode.colors.iter().enumerate() {
        let Some(c) = bc else { continue };
        if *slots[i % l].get_or_insert(c) != c {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use std::time::Duration;

    #[rstest]
    #[case::single_colour("r", 1)]
    #[case::repeated_colour("rrr", 1)]
    #[case::single_unknown("?", 1)]
    #[case::all_unknown("???", 1)]
    #[case::unknown_between_same("r?r", 1)]
    #[case::two_colours("rg", 2)]
    #[case::alternating("rgrg", 2)]
    #[case::period_three("rgbrgb", 3)]
    #[case::repeat_in_period("rgg", 3)]
    #[case::unknown_skips_odd_distance("r??g", 2)]
    #[case::leading_unknown("?r?g", 3)]
    #[case::max_of_pairs_is_not_enough("r?gg", 4)]
    #[timeout(Duration::from_secs(1))]
    fn test_least_instructions(#[case] input: &str, #[case] expected: usize) {
        let (_, barcodes) = parse_input(input).unwrap();
        assert_eq!(
            expected,
            least_instructions(&barcodes[0])
        );
    }

    #[rstest]
    #[case::rgb("rgbrgbrgbr", "3")]
    #[case::vr("?rv", "2")]
    #[case::ovyvo("o??v???y", "5")]
    #[case::bvbg("??bg?v??", "4")]
    #[case::only_b("??b?????", "1")]
    #[case::illegible("???", "1")]
    #[case::whole_example(
        "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
        "16"
    )]
    #[timeout(Duration::from_secs(1))]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}

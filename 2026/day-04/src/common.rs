// Code and tests shared by part 1 and part 2: the domain types, the parser,
// helpers both parts call. Start a part with `use crate::common::*;`.
//
// Anything only one part needs stays in that part's file. `mod common` is
// private on purpose: in a release build (`just solve`) an item nobody uses
// warns, which is the cleanup check.

use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{anychar, char},
    combinator::{map, map_res, value},
    multi::many1,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(value),
        }
    }
}

fn parse_color(input: &str) -> IResult<&str, Color> {
    map_res(anychar, Color::try_from).parse(input)
}

#[tracing::instrument(skip_all)]
pub(crate) fn parse_barcode(input: &str) -> IResult<&str, BarCode> {
    let maybe_color = alt((
        map(parse_color, Some),
        value(None, char('?')),
    ));
    many1(maybe_color).map(BarCode::new).parse(input)
}

#[derive(Debug, PartialEq)]
pub struct BarCode {
    pub(crate) colors: Vec<Option<Color>>,
}

impl BarCode {
    pub fn new(colors: Vec<Option<Color>>) -> Self {
        Self { colors }
    }
}

#[tracing::instrument(skip_all)]
pub(crate) fn least_instructions(barcode: &BarCode) -> usize {
    (1..=barcode.colors.len())
        .find(|&l| has_instruction_of_length(barcode, l))
        .expect("a period equal to the barcode length should always work")
}

#[tracing::instrument(skip_all)]
pub(crate) fn has_instruction_of_length(barcode: &BarCode, l: usize) -> bool {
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
    // Tests for what lives above go here, so they run once, not once per part.
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("r", Color::Red, "")]
    #[case("o", Color::Orange, "")]
    #[case("y", Color::Yellow, "")]
    #[case("g", Color::Green, "")]
    #[case("b", Color::Blue, "")]
    #[case("v", Color::Violet, "")]
    #[case("rg", Color::Red, "g")]
    fn test_parse_color(#[case] input: &str, #[case] color: Color, #[case] rest: &str) {
        assert_eq!(Ok((rest, color)), parse_color(input));
    }

    #[rstest]
    #[case::empty("")]
    #[case::unknown_marker("?")]
    #[case::unknown_letter("x")]
    #[case::uppercase("R")]
    fn test_parse_color_rejects(#[case] input: &str) {
        assert!(parse_color(input).is_err());
    }

    #[rstest]
    #[case::single("r", vec![Some(Color::Red)], "")]
    #[case::all_colors(
        "roygbv",
        vec![
            Some(Color::Red),
            Some(Color::Orange),
            Some(Color::Yellow),
            Some(Color::Green),
            Some(Color::Blue),
            Some(Color::Violet),
        ],
        ""
    )]
    #[case::with_unknowns("?b?", vec![None, Some(Color::Blue), None], "")]
    #[case::stops_at_newline("rg\nbv", vec![Some(Color::Red), Some(Color::Green)], "\nbv")]
    #[case::stops_at_invalid("r?xg", vec![Some(Color::Red), None], "xg")]
    fn test_parse_barcode(
        #[case] input: &str,
        #[case] colors: Vec<Option<Color>>,
        #[case] rest: &str,
    ) {
        assert_eq!(
            Ok((rest, BarCode::new(colors))),
            parse_barcode(input)
        );
    }

    #[rstest]
    #[case::empty("")]
    #[case::leading_invalid("xr")]
    #[case::leading_newline("\nr")]
    fn test_parse_barcode_rejects(#[case] input: &str) {
        assert!(parse_barcode(input).is_err());
    }
}

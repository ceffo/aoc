// Code and tests shared by part 1 and part 2: the domain types, the parser,
// helpers both parts call. Start a part with `use crate::common::*;`.
//
// Anything only one part needs stays in that part's file. `mod common` is
// private on purpose: in a release build (`just solve`) an item nobody uses
// warns, which is the cleanup check.

use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{anychar, char, line_ending},
    combinator::{all_consuming, map, map_res, value},
    multi::{many1, separated_list1},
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

fn parse_barcode(input: &str) -> IResult<&str, BarCode> {
    let maybe_color = alt((
        map(parse_color, Some),
        value(None, char('?')),
    ));
    many1(maybe_color).map(BarCode::new).parse(input)
}

pub(crate) fn parse_input(input: &str) -> IResult<&str, Vec<BarCode>> {
    all_consuming(separated_list1(
        line_ending,
        parse_barcode,
    ))
    .parse(input.trim_end())
}

#[derive(Debug, PartialEq)]
pub struct BarCode {
    colors: Vec<Option<Color>>,
}

impl BarCode {
    pub fn new(colors: Vec<Option<Color>>) -> Self {
        Self { colors }
    }
}

pub type Instruction = Vec<Color>;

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

    #[rstest]
    #[case::single_line("r?")]
    #[case::trailing_newline("r?\n")]
    #[case::trailing_blank_lines("r?\n\n")]
    fn test_parse_input_single(#[case] input: &str) {
        let expected = vec![BarCode::new(vec![Some(Color::Red), None])];
        assert_eq!(Ok(("", expected)), parse_input(input));
    }

    #[rstest]
    #[case::lf("r?\n??\nv\n")]
    #[case::crlf("r?\r\n??\r\nv\r\n")]
    fn test_parse_input_lines(#[case] input: &str) {
        let expected = vec![
            BarCode::new(vec![Some(Color::Red), None]),
            BarCode::new(vec![None, None]),
            BarCode::new(vec![Some(Color::Violet)]),
        ];
        assert_eq!(Ok(("", expected)), parse_input(input));
    }

    #[rstest]
    #[case::empty("")]
    #[case::only_newline("\n")]
    #[case::leading_newline("\nr")]
    #[case::blank_line_between("r\n\ng")]
    #[case::invalid_first_line("x\nr")]
    #[case::invalid_mid_line("rxg")]
    #[case::invalid_last_line("r\nx")]
    fn test_parse_input_rejects(#[case] input: &str) {
        assert!(parse_input(input).is_err());
    }
}

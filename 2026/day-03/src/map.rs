use crate::grid::Grid;
use miette::miette;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::line_ending,
    combinator::{all_consuming, value},
    multi::{many1, separated_list1},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Ground,
    Tree,
}

// print the puzzle's own symbols, so a `Map` reads like the input
impl std::fmt::Debug for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Cell::Ground => ".",
            Cell::Tree => "#",
        })
    }
}

pub type Map = Grid<Cell>;

// . is ground and # is tree
fn parse_cell(input: &str) -> IResult<&str, Cell> {
    alt((
        value(Cell::Ground, tag(".")),
        value(Cell::Tree, tag("#")),
    ))
    .parse(input)
}

fn parse_rows(input: &str) -> IResult<&str, Vec<Vec<Cell>>> {
    separated_list1(line_ending, many1(parse_cell)).parse(input)
}

pub fn parse_input(input: &str) -> miette::Result<Map> {
    let (_, rows) = all_consuming(parse_rows)
        .parse(input.trim_end())
        .map_err(|e| miette!("failed to parse input: {e}"))?;
    Grid::from_rows(rows)
}

// test-only helpers to write a `Map` as a picture
#[cfg(test)]
macro_rules! cell {
    (.) => {
        $crate::map::Cell::Ground
    };
    (#) => {
        $crate::map::Cell::Tree
    };
}

// One `[...]` per row. Keep a space between dots: `..` is a single token.
#[cfg(test)]
macro_rules! map {
    ($([$($cell:tt)*])+) => {{
        let rows = vec![$(vec![$($crate::map::cell!($cell)),*]),+];
        $crate::grid::Grid::from_rows(rows).expect("rows of equal width")
    }};
}

// `macro_rules!` is only visible further down its own file; this makes both
// importable by path
#[cfg(test)]
pub(crate) use {cell, map};

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::square(
        "\
#.
.#",
        map![
            [# .]
            [. #]
        ]
    )]
    // not square, so mixing up width and height fails
    #[case::wide(
        "\
#...#
..#..",
        map![
            [# . . . #]
            [. . # . .]
        ]
    )]
    #[case::tall(
        "\
#.
..
.#",
        map![
            [# .]
            [. .]
            [. #]
        ]
    )]
    fn test_parse_input(#[case] input: &str, #[case] expected: Map) -> miette::Result<()> {
        assert_eq!(parse_input(input)?, expected);
        Ok(())
    }

    // 9 cells and a first row of 3, so the total alone looks like a 3x3 map
    #[test]
    fn test_parse_input_uneven_rows() {
        let error = parse_input("###\n##\n####").expect_err("uneven rows");
        assert_eq!(
            error.to_string(),
            "row 2 has 2 cells, expected 3"
        );
    }
}

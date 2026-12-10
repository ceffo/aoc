use crate::common::*;
use nom::{
    Err, IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::line_ending,
    combinator::value,
    error::{self, FromExternalError},
    multi::{many1, separated_list1},
};

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    Ok("part1".to_string())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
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

type Map = Grid<Cell>;

// fn count_tree_squares(map: &Map, from: Point) -> u32 {
//     match map.get(p) {
//         Some(Cell::Tree) => {
//             (p.0+1..map.width()).filter(|l|)

//         }
//         _ => 0
//     }
// }

// fn has_square_tree(map: &Map, origin: Point, length: usize) -> bool {
//     // we know top left and top right are trees
//     let points =
//     map.get(offset_point(origin, (0, length))) == Some(&Cell::Tree) &&
//     map.get(offset_point(origin, (length, length))) == Some(&Cell::Tree)
// }

fn parse_map(input: &str) -> IResult<&str, Map> {
    // parse all cells, concatenating lines
    let (rest, cells) = separated_list1(line_ending, many1(parse_cell)).parse(input)?;
    let flat_cells = cells.concat();
    let width = cells[0].len();
    let grid = Grid::new(flat_cells, width).map_err(|e| {
        Err::Error(error::Error::from_external_error(
            input,
            error::ErrorKind::Fail,
            e,
        ))
    })?;
    Ok((rest, grid))
}

// . is ground and # is tree
fn parse_cell(input: &str) -> IResult<&str, Cell> {
    alt((
        value(Cell::Ground, tag(".")),
        value(Cell::Tree, tag("#")),
    ))
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    macro_rules! cell {
        (.) => {
            Cell::Ground
        };
        (#) => {
            Cell::Tree
        };
    }

    // One `[...]` per row. Keep a space between dots: `..` is a single token.
    macro_rules! map {
        ($([$($cell:tt)*])+) => {{
            let rows = [$(vec![$(cell!($cell)),*]),+];
            let width = rows[0].len();
            assert!(rows.iter().all(|row| row.len() == width), "ragged map");
            Grid::new(rows.concat(), width).expect("rows of equal width")
        }};
    }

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
    fn test_parse_map(#[case] input: &str, #[case] expected: Map) {
        let (rest, actual) = parse_map(input).expect("valid map");
        assert_eq!(actual, expected);
        assert_eq!(rest, "");
    }

    #[test]
    fn test_process() -> miette::Result<()> {
        // Placeholder: matches the stub above. Replace it with the puzzle's example.
        let input = "";
        assert_eq!("part1", process(input)?);
        Ok(())
    }
}

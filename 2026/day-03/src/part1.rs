use crate::{
    grid::{Point, Vec2},
    map::{Cell, Map, parse_input},
};
use itertools::Itertools;

#[tracing::instrument(skip_all)]
pub fn process(input: &str) -> miette::Result<String> {
    let map = parse_input(input)?;
    let count = count_trees_squares(&map);
    Ok(count.to_string())
}

fn has_a_square_tree(map: &Map, origin: Point, side: usize) -> bool {
    let side = side as isize;
    [(0, 0), (0, side), (side, 0), (side, side)]
        .into_iter()
        .map(|(x, y)| origin.translate(Vec2 { x, y }))
        .all(|p| p.and_then(|p| map.get(p)) == Some(&Cell::Tree))
}

fn count_trees_squares(map: &Map) -> usize {
    let is_tree = |cell: &Cell| *cell == Cell::Tree;

    // build indices of trees per row and per column
    let trees_per_row: Vec<_> = map
        .rows()
        .map(|row| row.iter().positions(is_tree).collect::<Vec<_>>())
        .collect();
    let trees_per_column: Vec<_> = map
        .columns()
        .map(|column| column.positions(is_tree).collect::<Vec<_>>())
        .collect();

    // take each tree in turn as the top left corner of a square
    let mut count = 0;
    for (y, xs) in trees_per_row.iter().enumerate() {
        for (i, &x) in xs.iter().enumerate() {
            let right = &xs[i + 1..];
            let ys = &trees_per_column[x];
            let below = &ys[ys.partition_point(|&other| other <= y)..];

            // a second corner fixes the side length, so try the shorter list
            let (others, start) = if right.len() <= below.len() {
                (right, x)
            } else {
                (below, y)
            };
            count += others
                .iter()
                .filter(|&&other| has_a_square_tree(map, Point { x, y }, other - start))
                .count();
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::map;
    use rstest::*;

    // only the four corners matter, not the sides or the inside
    #[rstest]
    #[case::smallest(
        map![
            [# #]
            [# #]
        ],
        Point { x: 0, y: 0 }, 1, true
    )]
    #[case::hollow(
        map![
            [# . #]
            [. . .]
            [# . #]
        ],
        Point { x: 0, y: 0 }, 2, true
    )]
    // x != y and width != height, so swapping them fails
    #[case::away_from_the_corner(
        map![
            [. . . . .]
            [. . # . #]
            [. . . . .]
            [. . # . #]
        ],
        Point { x: 2, y: 1 }, 2, true
    )]
    #[case::no_top_right(
        map![
            [# .]
            [# #]
        ],
        Point { x: 0, y: 0 }, 1, false
    )]
    #[case::no_bottom_left(
        map![
            [# #]
            [. #]
        ],
        Point { x: 0, y: 0 }, 1, false
    )]
    #[case::no_bottom_right(
        map![
            [# #]
            [# .]
        ],
        Point { x: 0, y: 0 }, 1, false
    )]
    // must not wrap around to the next row of the flat `Vec`
    #[case::past_the_right_edge(
        map![
            [# # #]
            [# # #]
            [# # #]
        ],
        Point { x: 2, y: 0 }, 1, false
    )]
    #[case::past_the_bottom_edge(
        map![
            [# # #]
            [# # #]
        ],
        Point { x: 0, y: 1 }, 1, false
    )]
    fn test_has_a_square_tree(
        #[case] map: Map,
        #[case] origin: Point,
        #[case] length: usize,
        #[case] expected: bool,
    ) {
        assert_eq!(
            has_a_square_tree(&map, origin, length),
            expected
        );
    }

    #[rstest]
    #[case::no_trees(
        map![
            [. .]
            [. .]
        ],
        0
    )]
    // 4 small squares and 1 large one
    #[case::full(
        map![
            [# # #]
            [# # #]
            [# # #]
        ],
        5
    )]
    // the top left tree has fewer trees below it than to its right
    #[case::wide(
        map![
            [# # # #]
            [# # . .]
        ],
        1
    )]
    // and here fewer to its right than below it
    #[case::tall(
        map![
            [# #]
            [# #]
            [# .]
            [# .]
        ],
        1
    )]
    fn test_count_trees_squares(#[case] map: Map, #[case] expected: usize) {
        assert_eq!(count_trees_squares(&map), expected);
    }

    #[rstest]
    #[case(&"\
#...#
.....
.....
.....
#...#", 1)]
    #[case(&"\
.#..#
.....
.....
.#..#
.....", 1)]
    #[case(&"\
.....
.....
.##..
.##..
.....", 1)]
    #[case(&"\
#.###
.##.#
##.##
.#.#.
.##.#", 1)]
    #[case(&"\
#..#
.##.
.##.
#..#", 2)]
    #[case(&"\
#...#
.....
..#.#
.....
#.#.#", 2)]
    #[case(&"\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#", 2)]
    #[case(&"\
.##..
.##.#
.....
#.##.
..##.", 2)]
    #[case(&"\
#.#.#
.....
#.#.#
.....
#.#.#", 5)]
    #[case(&"\
#####
#####
#####
#####
#####", 30)]
    fn test_process(#[case] input: &str, #[case] expected: usize) -> miette::Result<()> {
        assert_eq!(expected.to_string(), process(input)?);
        Ok(())
    }
}

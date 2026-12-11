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

fn count_trees_squares(map: &Map) -> usize {
    // get all coordinates of trees ordered in the map
    // then for all pair of trees for which the second
    // is after the first in the map
    // count it if it forms a tilted square of trees
    //
    // Each square is counted once: going around it, exactly one of its four
    // sides points right (d.x > 0) and level or down (d.y >= 0). The latter
    // needs no check, as `b` comes after `a` row by row so is never above it.
    map.cells()
        .filter(|&(_, &cell)| cell == Cell::Tree)
        .map(|(p, _)| p)
        .array_combinations()
        .filter(|&[a, b]| {
            let d = b - a;
            d.x > 0 && has_tilted_tree_square(map, a, d)
        })
        .count()
}

fn has_tilted_tree_square(map: &Map, origin: Point, d: Vec2) -> bool {
    // O(3,0) d(2,1) => A(5,1), B(2,2), C(4,3)
    // ...O....
    // .....A..
    // ..B.....
    // ....C...
    let perpendicular = Vec2 { x: -d.y, y: d.x };
    let offsets = [d, perpendicular, d + perpendicular];
    offsets
        .iter()
        .all(|&offset| origin.translate(offset).and_then(|p| map.get(p)) == Some(&Cell::Tree))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::map;
    use rstest::*;

    // `origin` is the tree the side starts from; the other three corners are
    // what gets checked
    #[rstest]
    #[case::upright(
        map![
            [# . #]
            [. . .]
            [# . #]
        ],
        Point { x: 0, y: 0 }, Vec2 { x: 2, y: 0 }, true
    )]
    #[case::diamond(
        map![
            [. # .]
            [# . #]
            [. # .]
        ],
        Point { x: 1, y: 0 }, Vec2 { x: 1, y: 1 }, true
    )]
    // dx != dy, so swapping them fails
    #[case::tilted(
        map![
            [. # . .]
            [. . . #]
            [# . . .]
            [. . # .]
        ],
        Point { x: 1, y: 0 }, Vec2 { x: 2, y: 1 }, true
    )]
    #[case::no_end_of_side(
        map![
            [. # . .]
            [. . . .]
            [# . . .]
            [. . # .]
        ],
        Point { x: 1, y: 0 }, Vec2 { x: 2, y: 1 }, false
    )]
    #[case::no_corner_across_from_origin(
        map![
            [. # . .]
            [. . . #]
            [. . . .]
            [. . # .]
        ],
        Point { x: 1, y: 0 }, Vec2 { x: 2, y: 1 }, false
    )]
    #[case::no_opposite_corner(
        map![
            [. # . .]
            [. . . #]
            [# . . .]
            [. . . .]
        ],
        Point { x: 1, y: 0 }, Vec2 { x: 2, y: 1 }, false
    )]
    // the fourth corner would be at x = -1
    #[case::past_the_left_edge(
        map![
            [# . .]
            [. # .]
            [# . .]
        ],
        Point { x: 0, y: 0 }, Vec2 { x: 1, y: 1 }, false
    )]
    // must not wrap around to the next row of the flat `Vec`
    #[case::past_the_right_edge(
        map![
            [# # #]
            [# # #]
            [# # #]
        ],
        Point { x: 2, y: 0 }, Vec2 { x: 1, y: 1 }, false
    )]
    #[case::past_the_bottom_edge(
        map![
            [# # #]
            [# # #]
        ],
        Point { x: 1, y: 0 }, Vec2 { x: 1, y: 1 }, false
    )]
    fn test_has_tilted_tree(
        #[case] map: Map,
        #[case] origin: Point,
        #[case] side: Vec2,
        #[case] expected: bool,
    ) {
        assert_eq!(
            has_tilted_tree_square(&map, origin, side),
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
    // 4 small squares, 1 large one and 1 diamond
    #[case::full(
        map![
            [# # #]
            [# # #]
            [# # #]
        ],
        6
    )]
    // a diamond whose fourth corner is off the left edge
    #[case::cut_off(
        map![
            [# . .]
            [. # .]
            [# . .]
        ],
        0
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
.#...
....#
.....
#....
...#.", 1)]
    #[case(&"\
..#..
.....
#...#
.....
..#..", 1)]
    #[case(&"\
....#..
.......
#......
.......
......#
.......
..#....", 1)]
    #[case(&"\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#", 6)]
    #[case(&"\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..", 6)]
    #[case(&"\
#.###
.##.#
##.##
.#.#.
.##.#", 5)]
    #[case(&"\
#######
#######
#######
#######
#######
#######
#######", 196)]
    fn test_process(#[case] input: &str, #[case] expected: usize) -> miette::Result<()> {
        assert_eq!(expected.to_string(), process(input)?);
        Ok(())
    }
}

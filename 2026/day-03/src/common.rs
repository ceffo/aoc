use miette::miette;
use std::fmt;

// Code and tests shared by part 1 and part 2: the domain types, the parser,
// helpers both parts call. Start a part with `use crate::common::*;`.
//
// Anything only one part needs stays in that part's file. `mod common` is
// private on purpose: in a release build (`just solve`) an item nobody uses
// warns, which is the cleanup check.

#[derive(PartialEq, Eq)]
pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize,
}

// Point is a tuple of two `usize`s.
pub type Point = (usize, usize);

pub fn offset_point(p: Point, offset: Point) -> Point {
    (p.0 + offset.0, p.1 + offset.1)
}

impl<T: Clone> Grid<T> {
    pub fn new(cells: Vec<T>, width: usize) -> miette::Result<Self> {
        if !cells.len().is_multiple_of(width) {
            return Err(miette!(
                "data length is not a multiple of width"
            ));
        }
        let height = match width {
            0 => 0,
            w => cells.len() / w,
        };
        Ok(Self {
            cells,
            width,
            height,
        })
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        self.at(p)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.cells.chunks(self.width)
    }

    pub fn columns(&self) -> impl Iterator<Item = impl Iterator<Item = &T>> {
        (0..self.width).map(move |x| self.column(x))
    }

    fn column(&self, x: usize) -> impl Iterator<Item = &T> {
        self.cells.iter().skip(x).step_by(self.width)
    }

    fn at(&self, p: Point) -> Option<&T> {
        if p.0 < self.width && p.1 < self.height {
            Some(&self.cells[p.1 * self.width + p.0])
        } else {
            None
        }
    }
}

// One line per row, each cell printed with its own `Debug`.
impl<T: fmt::Debug> fmt::Debug for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Grid {}x{}", self.width, self.height)?;
        // `chunks` panics on 0, which is the width of an empty grid
        for row in self.cells.chunks(self.width.max(1)) {
            for cell in row {
                write!(f, "{cell:?}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(vec![1,2,3,4], 2, 2)]
    #[case(vec![], 0, 0)]
    fn test_new(
        #[case] cells: Vec<u32>,
        #[case] width: usize,
        #[case] height: usize,
    ) -> miette::Result<()> {
        let grid = Grid::new(cells.clone(), width)?;
        assert_eq!(grid.cells, cells);
        assert_eq!(grid.width, width);
        assert_eq!(grid.height, height);
        Ok(())
    }

    #[rstest]
    #[case(vec![1,2,3,4,5,6], 3, "Grid 3x2\n123\n456\n")]
    #[case(vec![], 0, "Grid 0x0\n")]
    fn test_debug(
        #[case] cells: Vec<u32>,
        #[case] width: usize,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        let grid = Grid::new(cells, width)?;
        assert_eq!(format!("{grid:?}"), expected);
        Ok(())
    }

    #[test]
    fn test_get() -> miette::Result<()> {
        let grid = Grid::new(vec![1, 2, 3, 4], 2)?;
        assert_eq!(grid.get((0, 0)), Some(&1));
        assert_eq!(grid.get((1, 0)), Some(&2));
        assert_eq!(grid.get((0, 1)), Some(&3));
        assert_eq!(grid.get((1, 1)), Some(&4));
        assert_eq!(grid.get((2, 0)), None);
        assert_eq!(grid.get((0, 2)), None);
        Ok(())
    }

    #[test]
    fn test_rows() -> miette::Result<()> {
        let grid = Grid::new(vec![1, 2, 3, 4], 2)?;
        let rows: Vec<_> = grid.rows().map(|row| row.to_vec()).collect();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows, vec![vec![1, 2], vec![3, 4]]);
        Ok(())
    }

    #[test]
    fn test_columns() -> miette::Result<()> {
        let grid = Grid::new((1..=6).collect(), 3)?;
        let columns = grid
            .columns()
            .map(|column| column.copied().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        assert_eq!(columns.len(), 3);
        assert_eq!(
            columns,
            vec![vec![1, 4], vec![2, 5], vec![3, 6]]
        );
        Ok(())
    }
}

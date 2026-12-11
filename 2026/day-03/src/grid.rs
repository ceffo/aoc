use miette::miette;
use std::{
    fmt,
    ops::{Add, Sub},
};

#[derive(PartialEq, Eq)]
pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize,
}

/// A position in a grid: `x` is the column, `y` the row.
#[derive(Clone, Copy, PartialEq)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

impl fmt::Debug for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Point {
    pub fn translate(&self, v: Vec2) -> Option<Point> {
        Some(Point {
            x: self.x.checked_add_signed(v.x)?,
            y: self.y.checked_add_signed(v.y)?,
        })
    }
}

/// The vector going from `other` to `self`.
impl Sub for Point {
    type Output = Vec2;

    fn sub(self, other: Self) -> Vec2 {
        Vec2 {
            x: self.x as isize - other.x as isize,
            y: self.y as isize - other.y as isize,
        }
    }
}

// a vector in two dimensions
#[derive(Clone, Copy)]
pub struct Vec2 {
    pub x: isize,
    pub y: isize,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl<T> Grid<T> {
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

    pub fn from_rows(rows: Vec<Vec<T>>) -> miette::Result<Self> {
        let width = rows.first().map_or(0, Vec::len);
        if let Some(y) = rows.iter().position(|row| row.len() != width) {
            return Err(miette!(
                "row {} has {} cells, expected {width}",
                y + 1,
                rows[y].len()
            ));
        }
        Self::new(
            rows.into_iter().flatten().collect(),
            width,
        )
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        (p.x < self.width && p.y < self.height).then(|| &self.cells[p.y * self.width + p.x])
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        // `chunks` panics on 0, which is the width of an empty grid
        self.cells.chunks(self.width.max(1))
    }

    pub fn columns(&self) -> impl Iterator<Item = impl Iterator<Item = &T>> {
        (0..self.width).map(move |x| self.column(x))
    }

    fn column(&self, x: usize) -> impl Iterator<Item = &T> {
        self.cells.iter().skip(x).step_by(self.width)
    }

    /// Every cell with its position, row by row.
    pub fn cells(&self) -> impl Iterator<Item = (Point, &T)> {
        self.cells.iter().enumerate().map(|(i, cell)| {
            let p = Point {
                x: i % self.width,
                y: i / self.width,
            };
            (p, cell)
        })
    }
}

// One line per row, each cell printed with its own `Debug`.
impl<T: fmt::Debug> fmt::Debug for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Grid {}x{}", self.width, self.height)?;
        for row in self.rows() {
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
        assert_eq!(grid.get(Point { x: 0, y: 0 }), Some(&1));
        assert_eq!(grid.get(Point { x: 1, y: 0 }), Some(&2));
        assert_eq!(grid.get(Point { x: 0, y: 1 }), Some(&3));
        assert_eq!(grid.get(Point { x: 1, y: 1 }), Some(&4));
        assert_eq!(grid.get(Point { x: 2, y: 0 }), None);
        assert_eq!(grid.get(Point { x: 0, y: 2 }), None);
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
    fn test_rows_of_empty_grid() -> miette::Result<()> {
        let grid = Grid::<u32>::new(vec![], 0)?;
        assert_eq!(grid.rows().count(), 0);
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

    #[rstest]
    #[case(vec![1,2,3,4,5,6], 3, vec![(0,0,1), (1,0,2), (2,0,3), (0,1,4), (1,1,5), (2,1,6)])]
    #[case(vec![], 0, vec![])]
    fn test_cells(
        #[case] cells: Vec<u32>,
        #[case] width: usize,
        #[case] expected: Vec<(usize, usize, u32)>,
    ) -> miette::Result<()> {
        let grid = Grid::new(cells, width)?;
        let visited: Vec<_> = grid.cells().map(|(p, &cell)| (p.x, p.y, cell)).collect();
        assert_eq!(visited, expected);
        Ok(())
    }
}

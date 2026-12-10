use miette::miette;

// Code and tests shared by part 1 and part 2: the domain types, the parser,
// helpers both parts call. Start a part with `use crate::common::*;`.
//
// Anything only one part needs stays in that part's file. `mod common` is
// private on purpose: in a release build (`just solve`) an item nobody uses
// warns, which is the cleanup check.

pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize,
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

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        self.at(x, y)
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

    fn at(&self, x: usize, y: usize) -> Option<&T> {
        if x < self.width && y < self.height {
            Some(&self.cells[y * self.width + x])
        } else {
            None
        }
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

    #[test]
    fn test_get() -> miette::Result<()> {
        let grid = Grid::new(vec![1, 2, 3, 4], 2)?;
        assert_eq!(grid.get(0, 0), Some(&1));
        assert_eq!(grid.get(1, 0), Some(&2));
        assert_eq!(grid.get(0, 1), Some(&3));
        assert_eq!(grid.get(1, 1), Some(&4));
        assert_eq!(grid.get(2, 0), None);
        assert_eq!(grid.get(0, 2), None);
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

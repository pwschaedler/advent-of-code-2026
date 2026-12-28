//! Day 3: Foggy Forest

use std::cmp;

struct Grid {
    data: Vec<u8>,
    rows: usize,
    cols: usize,
}

impl Grid {
    const BLANK: u8 = b'.';
    const MARK: u8 = b'#';

    /// Check if a square starting at the top-left corner indicated by `row` and `col` with
    /// side-length `len` is marked on the Grid.
    fn check_square_from(&self, row: usize, col: usize, len: usize) -> bool {
        let corners = [
            self.get(row, col).unwrap_or(&Self::BLANK),
            self.get(row, col + len).unwrap_or(&Self::BLANK),
            self.get(row + len, col).unwrap_or(&Self::BLANK),
            self.get(row + len, col + len).unwrap_or(&Self::BLANK),
        ];
        corners.iter().all(|&elem| *elem == Self::MARK)
    }

    /// Create a Grid from a string separating the rows by newlines and elements in each row by
    /// whitespace.
    fn from_str(input: &str) -> Self {
        let lines: Vec<&str> = input.lines().collect();
        let rows = lines.len();
        let cols = lines.first().unwrap_or(&"").len();
        let data: Vec<u8> = input
            .split_ascii_whitespace()
            .collect::<String>()
            .bytes()
            .collect();
        assert_eq!(data.len(), rows * cols);
        Self { data, rows, cols }
    }

    /// Get an item from the Grid by row and column.
    fn get(&self, row: usize, col: usize) -> Option<&u8> {
        if row >= self.rows {
            return None;
        }
        if col >= self.cols {
            return None;
        }
        self.data.get(self.cols * row + col)
    }
}

fn main() {
    let input = advent_of_code_2026::read_clipboard();
    eprintln!("Clipboard input:\n{input}");
    println!("{}", find_squares_in_grid(&input));
}

/// Find number of squares in a grid.
fn find_squares_in_grid(input: &str) -> u32 {
    let grid = Grid::from_str(input);
    let mut count = 0;
    let height = grid.rows;
    let width = grid.cols;
    for row in 0..height - 1 {
        for col in 0..width - 1 {
            let remaining = cmp::min(height - row, width - col);
            for len in 1..remaining {
                if grid.check_square_from(row, col, len) {
                    count += 1;
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_samples() {
        // One square each
        let grid1 = "#...#
.....
.....
.....
#...#";
        let grid2 = ".#..#
.....
.....
.#..#
.....";
        let grid3 = ".....
.....
.##..
.##..
.....";
        let grid4 = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(find_squares_in_grid(grid1), 1);
        assert_eq!(find_squares_in_grid(grid2), 1);
        assert_eq!(find_squares_in_grid(grid3), 1);
        assert_eq!(find_squares_in_grid(grid4), 1);

        // Two squares
        let grid5 = "#..#
.##.
.##.
#..#";
        let grid6 = "#...#
.....
..#.#
.....
#.#.#";
        let grid7 = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let grid8 = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(find_squares_in_grid(grid5), 2);
        assert_eq!(find_squares_in_grid(grid6), 2);
        assert_eq!(find_squares_in_grid(grid7), 2);
        assert_eq!(find_squares_in_grid(grid8), 2);

        // Five squares
        let grid9 = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(find_squares_in_grid(grid9), 5);

        // 30 squares
        let grid10 = "#####
#####
#####
#####
#####";
        assert_eq!(find_squares_in_grid(grid10), 30);
    }

    #[test]
    fn test_part2_samples() {}
}

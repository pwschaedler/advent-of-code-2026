//! Day 3: Foggy Forest

use std::{
    cmp,
    collections::{BTreeSet, HashSet},
};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Point(usize, usize);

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
            self.get_by_point(row, col).unwrap_or(&Self::BLANK),
            self.get_by_point(row, col + len).unwrap_or(&Self::BLANK),
            self.get_by_point(row + len, col).unwrap_or(&Self::BLANK),
            self.get_by_point(row + len, col + len)
                .unwrap_or(&Self::BLANK),
        ];
        corners.iter().all(|&elem| *elem == Self::MARK)
    }

    /// Determine if Point `p` is valid in the Grid.
    #[allow(clippy::as_conversions)]
    fn contains_point(&self, Point(row, col): Point) -> bool {
        row < self.rows && col < self.cols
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
    fn get_by_point(&self, row: usize, col: usize) -> Option<&u8> {
        if row >= self.rows {
            return None;
        }
        if col >= self.cols {
            return None;
        }
        self.data.get(self.cols * row + col)
    }

    fn iter_fourth_quadrant_pairs(&self) -> FourthQuadrantIterator<'_> {
        FourthQuadrantIterator {
            grid: self,
            start: Point(0, 0),
            end: Point(0, 0),
        }
    }

    /// Move a Point to the next row, all the way to the left.
    fn move_crlf(&self, Point(row, _): Point) -> Option<Point> {
        let new = Point(row + 1, 0);
        self.contains_point(new).then_some(new)
    }

    /// Move a Point down.
    fn move_down(&self, Point(row, col): Point) -> Option<Point> {
        let new = Point(row + 1, col);
        self.contains_point(new).then_some(new)
    }

    /// Move a Point right.
    fn move_right(&self, Point(row, col): Point) -> Option<Point> {
        let new = Point(row, col + 1);
        self.contains_point(new).then_some(new)
    }
}

impl IntoIterator for Grid {
    type Item = u8;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

struct FourthQuadrantIterator<'a> {
    grid: &'a Grid,
    start: Point,
    end: Point,
}

impl Iterator for FourthQuadrantIterator<'_> {
    type Item = (Point, Point);

    fn next(&mut self) -> Option<Self::Item> {
        // Assume the iterator starts with `start` == `end`, so upon first call of `next()` we're
        // given a unique point.

        // First we try to move the end point to the right.
        if let Some(new_end) = self.grid.move_right(self.end) {
            self.end = new_end;
            return Some((self.start, self.end));
        }

        // If that point didn't exist, we should drop down a row below the start. That means
        // incrementing the row and setting the column to whatever the start point's is.
        let new_end = Point(self.end.0 + 1, self.start.1);
        if self.grid.contains_point(new_end) {
            self.end = new_end;
            return Some((self.start, self.end));
        }

        // If that didn't work, we need to advance the start point to the right. Then the end point
        // goes next to it.
        if let Some(new_start) = self.grid.move_right(self.start) {
            if let Some(new_end) = self.grid.move_right(new_start) {
                self.start = new_start;
                self.end = new_end;
                return Some((self.start, self.end));
            }
            if let Some(new_end) = self.grid.move_down(new_start) {
                self.start = new_start;
                self.end = new_end;
                return Some((self.start, self.end));
            }
        }

        // Finally if we couldn't move the start right, we move start down all the way to the left.
        if let Some(new_start) = self.grid.move_crlf(self.start) {
            if let Some(new_end) = self.grid.move_right(new_start) {
                self.start = new_start;
                self.end = new_end;
                return Some((self.start, self.end));
            }
            if let Some(new_end) = self.grid.move_down(new_start) {
                self.start = new_start;
                self.end = new_end;
                return Some((self.start, self.end));
            }
        }

        // If nothing worked, I think we're done.
        None
    }
}

fn main() {
    let input = advent_of_code_2026::read_clipboard();
    eprintln!("Clipboard input:\n{input}");
    println!("{}", find_squares_in_grid(&input));
    println!("{}", find_rotated_squares_in_grind(&input));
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

/// Find number of potentially rotated squares in a grid.
///
/// We initially defined a square on the grid using a corner point and a side length. We could check
/// every starting point and every length that fit in the grid to determine if the other points sat
/// in the right place on the grid. That won't work in this case because we need to take somewhat
/// discrete angles into account.
///
/// One way we can define a rotated square is by two of its points and reflection. We find two
/// points in the grid, and then from there check if their reflected counterparts on the other side
/// of the grid are present. In this case, a reflection can happen in either of two directions, but
/// we only need to check one.
///
/// Our algorithm will look like:
/// 1. Find all pairs of points on the grid where the second point is strictly down and right from
///    the start point.
/// 2. For each pair, calculate its reflected edge.
/// 3. Check all the points to make sure it's a valid square.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::as_conversions
)]
fn find_rotated_squares_in_grind(input: &str) -> u32 {
    let grid = Grid::from_str(input);
    let mut found: HashSet<BTreeSet<Point>> = HashSet::new();

    // For reflections, think of a vector from the start point to the end point. That
    // vector will have a left-side reflection and a right-side one. If you think about
    // a cartesian coordinate system, we should never see vectors with angles pointing
    // 0 < angle <= 180. Those would indicate us looking backwards in the grid, which we
    // should have already accounted for those pairs. If 180 < angle <= 270, you need
    // only look at the left reflection. For 270 < angle <= 360, you only have to look
    // at the right. This is great and all, but I don't want to measure the angle of
    // these pair vectors so we're just going to check both sides.

    // Here's an insight, though. Any time you look backwards at the second point (angle
    // between 180 and 270), there MUST be a point somewhere in the fourth quadrant,
    // it's just farther down. So really you only need to look in one quadrant and you
    // should find all of the corresponding corners. Which means we only need to check
    // one reflection each time.

    for (start, end) in grid.iter_fourth_quadrant_pairs() {
        // Check values at start and end. If they're both marks, then we do the interesting part.
        let start_value = grid.get_by_point(start.0, start.1).unwrap_or(&Grid::BLANK);
        let end_value = grid.get_by_point(end.0, end.1).unwrap_or(&Grid::BLANK);
        if start_value == &Grid::MARK && end_value == &Grid::MARK {
            // These are guaranteed to be non-negative because they're always in a positive
            // direction from start. The compiler doesn't know that but I do.
            let drow = end.0 - start.0;
            let dcol = end.1 - start.1;

            // For corner 3's column value (90 degrees to the right from start), we subtract `drow`,
            // which might be negative.
            let corner3_col = start.1.checked_sub(drow);
            let Some(corner3_col) = corner3_col else {
                continue;
            };
            let corner3 = Point(start.0 + dcol, corner3_col);
            if !grid.contains_point(corner3) {
                continue;
            }

            let corner4 = Point(corner3.0 + drow, corner3.1 + dcol);
            if !grid.contains_point(corner4) {
                continue;
            }

            let value3 = grid
                .get_by_point(corner3.0, corner3.1)
                .unwrap_or(&Grid::BLANK);
            let value4 = grid
                .get_by_point(corner4.0, corner4.1)
                .unwrap_or(&Grid::BLANK);
            if value3 == &Grid::MARK && value4 == &Grid::MARK {
                // We found a square!
                // This probably seems like overkill, but the point is that I want to track our
                // found squares in a set, and the way I collect those points is in a BTreeSet,
                // which will sort the points and be hashable for the larger HashSet.
                found.insert(BTreeSet::from_iter(vec![start, end, corner3, corner4]));
            }
        }
    }

    found.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iter() {
        let g = Grid::from_str("#.#\n.#.");
        let mut iter = g.into_iter();
        assert_eq!(iter.next(), Some(b'#'));
        assert_eq!(iter.next(), Some(b'.'));
        assert_eq!(iter.next(), Some(b'#'));
        assert_eq!(iter.next(), Some(b'.'));
        assert_eq!(iter.next(), Some(b'#'));
        assert_eq!(iter.next(), Some(b'.'));
        assert_eq!(iter.next(), None);
    }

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
    fn test_part2_samples() {
        // For counting rotated squares
        let grid1 = "#...#
.....
.....
.....
#...#";
        let grid2 = ".#...
....#
.....
#....
...#.";
        let grid3 = "..#..
.....
#...#
.....
..#..";
        let grid4 = "....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(find_rotated_squares_in_grind(grid1), 1);
        assert_eq!(find_rotated_squares_in_grind(grid2), 1);
        assert_eq!(find_rotated_squares_in_grind(grid3), 1);
        assert_eq!(find_rotated_squares_in_grind(grid4), 1);

        let grid5 = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let grid6 = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(find_rotated_squares_in_grind(grid5), 6);
        assert_eq!(find_rotated_squares_in_grind(grid6), 6);

        let grid7 = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(find_rotated_squares_in_grind(grid7), 5);

        let grid8 = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(find_rotated_squares_in_grind(grid8), 196);
    }
}

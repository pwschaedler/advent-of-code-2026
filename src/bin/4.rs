//! Day 4: Perilous Pier

use std::{collections::HashSet, iter::zip};

const UNKNOWN: u8 = b'?';

struct Barcode<'a>(&'a str);

impl Barcode<'_> {
    /// Count the minimum number of instructions to print the given barcode.
    ///
    /// We want to find the smallest repeating substring within the barcode to print. '?' spots can
    /// be anything, so they should be replaced with whatever color would lead to the most efficient
    /// set of instructions.
    ///
    /// There's a really inefficient way to do this, which would be to take all substrings at each
    /// length and see if you can make it work that with as few different colors as possible.
    ///
    /// One insight is that the number of instructions is always greater than or equal than the
    /// number of unique colors in the barcode (or at least one if no colors are known).
    ///
    /// An idea: We know the lower bound of instructions based on the unique colors. An upper bound
    /// might be related to the largest unknown gap between colors that can be filled in by other
    /// colors. For example, with the Barcode "o??v???y", the largest gap of unknowns is 3 and that
    /// 'o' at the beginning would fit in that gap, so the number of instructions ends up being 5.
    /// The hard part here would be making sure the other colors would fit in those gaps, which
    /// seems hard.
    ///
    /// A second idea: Maybe we try looking at the smallest gaps first and essentially create a mask
    /// that we can overlay over the whole thing and see if things fit. For the same example above,
    /// the smallest gap would be "o??v". We can compare it as follows:
    ///
    ///     Original:  o??v???y
    ///     Mask:      o??vo??v
    ///     Conflicts:        ^
    ///
    /// With the other group, it would work as follows:
    ///
    ///     Original:  o??v???y
    ///     Mask:      ??yv???y
    ///     Conflicts: (none)
    ///
    /// A third idea: Similar to the second idea, maybe we start with the smallest range and just
    /// one-by-one try expanding the range and checking if it works until we find something good.
    fn count_instructions(&self) -> usize {
        // Simple base case: if everything is unknown or there's only one unique color, we only need
        // one instruction.
        let unique_colors = self.count_unique_colors();
        if unique_colors < 2 {
            return 1;
        }

        // Trying idea #3 above.
        // The trimmed parts of the string don't actually matter, because all we care about is the
        // pattern length, not the length of the entire barcode. And because the starting section
        // just makes us offset where the pattern begins, the length is unaffected.
        //
        // We also need to take cases where two letters are separated by a large gap but the pattern
        // is relatively small. Initially I tried started by looking at patterns the size of the
        // smallest gap, but that ended up being too big. For the most part, the pattern can start
        // at the minimum of the number of unique colors.
        //
        // To prevent false positives, we also have to fill in knowledge that we learn along the
        // way. The trimmed version below needs to be filled in as we know colors that need to be
        // there. Since I'm already masking, what if these were actually bits that I could `or`
        // together?
        //
        // Maybe instead of creating a repeated string and comparing, we assign each character a
        // number based on its index in the repeat (e.g. match each character with 123123123...).
        // Then we can check if all characters of the same number are the same.
        let trimmed = self.trim();
        let mut pattern_len = unique_colors;
        while pattern_len <= trimmed.len() {
            let range = trimmed.get(..pattern_len).unwrap_or("");

            // Each color in the repeat pattern gets assigned an index. The original string then
            // needs to backtrack and update that index map for any extra characters. Only then can
            // we make a good comparison if the repeat pattern works.
            let mut range_index: Vec<u8> = range.bytes().collect();
            let safe = Self::check_repeats(trimmed, pattern_len, &mut range_index);
            if safe {
                return pattern_len;
            }

            pattern_len += 1;
        }
        pattern_len
    }

    /// Check if colors in a code conflict with other colors when a pattern is repeated.
    ///
    /// Maintain a mapping of where in a repeated pattern a certain color appears and check
    /// individual colors to ensure a repeated pattern works over multiple repetitions.
    #[allow(clippy::indexing_slicing)]
    fn check_repeats(s: &str, len: usize, index: &mut [u8]) -> bool {
        for (byte, position) in zip(s.bytes(), (0..len).cycle()) {
            if index[position] == byte {
                // Good, no issue.
                continue;
            } else if index[position] == UNKNOWN {
                // We know the index value isn't UNKNOWN or it would've been caught by the first
                // branch above.
                index[position] = byte;
            } else if byte == UNKNOWN {
                // If current byte is UNKNOWN, doesn't matter what the index has.
                continue;
            } else {
                // Index is already set and it's not this byte. Bad! Bail out now.
                return false;
            }
        }
        true
    }

    /// Count the unique colors in the Barcode. Ignore '?' characters to just get the number of
    /// known colors.
    fn count_unique_colors(&self) -> usize {
        self.0
            .replace(char::from(UNKNOWN), "")
            .bytes()
            .collect::<HashSet<_>>()
            .len()
    }

    /// Trim unknown characters from the barcode.
    fn trim(&self) -> &str {
        self.0.trim_matches(char::from(UNKNOWN))
    }
}

fn main() {
    let input = advent_of_code_2026::read_clipboard();
    eprintln!("Clipboard input:\n{input}");
    println!("{}", count_printer_instructions(&input));
    println!("{}", count_long_barcode_instructions(&input));
}

/// Count the total number of instructions to send to the printer for all barcodes.
fn count_printer_instructions(input: &str) -> usize {
    input
        .lines()
        .map(Barcode)
        .map(|b| b.count_instructions())
        .sum()
}

/// Count the number of instructions if we consider the input as one long barcode.
fn count_long_barcode_instructions(input: &str) -> usize {
    let joined = input.replace(|c: char| c.is_ascii_whitespace(), "");
    Barcode(&joined).count_instructions()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn individual_barcode_instructions() {
        assert_eq!(Barcode("rgbrgbrgbr").count_instructions(), 3);
        assert_eq!(Barcode("?rv").count_instructions(), 2);
        assert_eq!(Barcode("o??v???y").count_instructions(), 5);
        assert_eq!(Barcode("??bg?v??").count_instructions(), 4);
        assert_eq!(Barcode("??b?????").count_instructions(), 1);
        assert_eq!(Barcode("???").count_instructions(), 1);
    }

    #[test]
    fn small_pattern_large_gap() {
        assert_eq!(Barcode("??r??b").count_instructions(), 2);
    }

    #[test]
    fn spread_pattern() {
        assert_eq!(Barcode("r???g???b???r").count_instructions(), 3);
    }

    #[test]
    fn spread_pattern2() {
        assert_eq!(Barcode("r?g?r?b").count_instructions(), 5);
    }

    #[test]
    fn spread_pattern3() {
        assert_eq!(Barcode("r?????g?????r?????b").count_instructions(), 5);
    }

    #[test]
    fn part1_sample_printer_instructions() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(count_printer_instructions(input), 16);
    }
}

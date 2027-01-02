//! Day 4: Perilous Pier

use std::{collections::HashSet, iter::zip, ops::Add};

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
        let trimmed = self.trim();
        // This needs to be at least 2 so that the starting range is the first two characters.
        let mut pattern_len = trimmed
            .get(1..)
            .unwrap_or("")
            .find(|c| u8::try_from(c).unwrap_or(UNKNOWN) != UNKNOWN)
            .unwrap_or(0)
            .add(2);
        while pattern_len <= trimmed.len() {
            let range = trimmed.get(..pattern_len).unwrap_or("");
            let repeated_range = Self::repeat_with_remainder(range, trimmed.len());
            if Barcode(trimmed) == Barcode(&repeated_range) {
                return pattern_len;
            }
            pattern_len += 1;
        }
        pattern_len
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

    /// Repeat characters up to a certain length, possibly ending with a partial repeat at the end.
    fn repeat_with_remainder(s: &str, len: usize) -> String {
        let s_len = s.len();
        let repeats = len / s_len + 1;
        s.repeat(repeats).get(0..len).unwrap_or("").to_string()
    }

    /// Trim unknown characters from the barcode.
    fn trim(&self) -> &str {
        self.0.trim_matches(char::from(UNKNOWN))
    }
}

impl PartialEq for Barcode<'_> {
    fn eq(&self, other: &Self) -> bool {
        if self.0.len() != other.0.len() {
            return false;
        }
        for (self_c, other_c) in zip(self.0.bytes(), other.0.bytes()) {
            if self_c == UNKNOWN || other_c == UNKNOWN {
                continue;
            }
            if self_c != other_c {
                return false;
            }
        }
        true
    }
}

impl Eq for Barcode<'_> {}

fn main() {
    let input = advent_of_code_2026::read_clipboard();
    eprintln!("Clipboard input:\n{input}");
    println!("{}", count_printer_instructions(&input));
    // println!("{}", count_printer_instructions(&input));
}

/// Count the total number of instructions to send to the printer for all barcodes.
fn count_printer_instructions(input: &str) -> usize {
    input
        .lines()
        .map(Barcode)
        .map(|b| b.count_instructions())
        .sum()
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

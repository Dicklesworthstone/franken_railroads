//! Alpha: ten production lines at a ten-line cap.

/* A block comment
   over two lines. */
pub fn one() -> u32 {
    1
}

// A comment-only line.
pub fn two() -> u32 {
    let s = "// not a comment";
    s.len() as u32
}
pub const THREE: u32 = 3;
pub const FOUR: u32 = 4;
pub const FIVE: u32 = 5;

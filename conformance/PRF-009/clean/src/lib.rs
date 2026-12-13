// SPDX-License-Identifier: MIT OR Apache-2.0
pub fn count(lines: &[&str]) -> usize {
    let re = regex::Regex::new("a+");
    let mut n = 0;
    for line in lines {
        n += line.len();
    }
    n
}

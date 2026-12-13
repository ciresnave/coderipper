// SPDX-License-Identifier: MIT OR Apache-2.0
pub fn count(lines: &[&str]) -> usize {
    let mut n = 0;
    for line in lines {
        let re = regex::Regex::new("a+");
        n += line.len();
    }
    n
}

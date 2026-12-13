// SPDX-License-Identifier: MIT OR Apache-2.0
use std::fmt::Write;

pub fn labels(rows: &[u32]) -> u32 {
    let mut total = 0;
    let mut label = String::new();
    // PERF-HOT: one label per row
    for row in rows {
        label.clear();
        let _ = write!(label, "row {row}");
        total += label.len() as u32;
    }
    total
}

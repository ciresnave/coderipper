// SPDX-License-Identifier: MIT OR Apache-2.0
pub fn labels(rows: &[u32]) -> u32 {
    let mut total = 0;
    // PERF-HOT: one label per row
    for row in rows {
        total += format!("row {row}").len() as u32;
    }
    total
}

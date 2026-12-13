// SPDX-License-Identifier: MIT OR Apache-2.0
#[inline(always)]
pub fn twice(x: u32) -> u32 {
    x.wrapping_mul(2)
}

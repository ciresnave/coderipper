// SPDX-License-Identifier: MIT OR Apache-2.0
#[repr(C)]
pub struct Header {
    pub tag: u8,
    pub len: u64,
    pub flag: u8,
}

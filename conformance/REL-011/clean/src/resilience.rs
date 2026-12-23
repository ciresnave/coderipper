// SPDX-License-Identifier: MIT OR Apache-2.0
pub fn guarded<T>(call: impl FnOnce() -> T) -> T {
    call()
}

// SPDX-License-Identifier: MIT OR Apache-2.0
// balance_never_negative
pub fn debit(balance: i64, amount: i64) -> i64 {
    debug_assert!(balance - amount >= 0);
    balance - amount
}

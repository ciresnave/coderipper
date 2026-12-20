// SPDX-License-Identifier: MIT OR Apache-2.0
use reqwest::Client;

use crate::resilience::guarded;

pub fn fetch() {
    guarded(|| Client::new());
}

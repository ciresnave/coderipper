// SPDX-License-Identifier: MIT OR Apache-2.0
function check(user, password) {
  if (user.length === 0 || password.length === 0) {
    throw new Error(`bad login for ${user}`);
  }
}

module.exports = { check };

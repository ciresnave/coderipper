# SPDX-License-Identifier: MIT OR Apache-2.0
def login(user, password):
    if not user:
        raise ValueError(f"bad login for {user} with {password}")

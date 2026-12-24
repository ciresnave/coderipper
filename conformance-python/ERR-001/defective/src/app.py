# SPDX-License-Identifier: MIT OR Apache-2.0
import json


def load(path):
    try:
        with open(path) as f:
            return json.load(f)
    except OSError:
        pass
    return {}

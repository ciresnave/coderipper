# SPDX-License-Identifier: MIT OR Apache-2.0
import requests


def fetch(url):
    return requests.get(url, verify=False)

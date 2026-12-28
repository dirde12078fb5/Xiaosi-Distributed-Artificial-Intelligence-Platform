# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
"""Read-only API compatibility checks for NAS implementations."""

import json
import os
import unittest
from urllib.request import urlopen


BASE_URLS = [
    value.strip().rstrip("/")
    for value in os.environ.get("NAS_CONTRACT_URLS", "").split(",")
    if value.strip()
]
COLLECTION_ENDPOINTS = (
    ("/api/storage/volumes", "volumes"),
    ("/api/users", "users"),
    ("/api/smb/shares", "shares"),
)


@unittest.skipUnless(BASE_URLS, "set NAS_CONTRACT_URLS to run NAS API contract checks")
class NASApiContractTest(unittest.TestCase):
    def test_shared_read_only_collection_endpoints(self):
        for base_url in BASE_URLS:
            for path, collection_key in COLLECTION_ENDPOINTS:
                with self.subTest(base_url=base_url, path=path):
                    with urlopen(f"{base_url}{path}", timeout=5) as response:
                        self.assertEqual(response.status, 200)
                        self.assertIn("application/json", response.headers.get("Content-Type", ""))
                        payload = json.loads(response.read().decode("utf-8"))

                    self.assertIsInstance(payload, dict)
                    self.assertIn(collection_key, payload)
                    self.assertIsInstance(payload[collection_key], list)


if __name__ == "__main__":
    unittest.main()

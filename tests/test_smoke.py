# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class RepositorySmokeTest(unittest.TestCase):
    def test_root_python_sources_compile(self):
        sources = sorted(ROOT.glob("*.py"))
        self.assertTrue(sources, "根目录应包含 Python 源文件")
        for path in sources:
            with self.subTest(path=path.name):
                compile(path.read_text(encoding="utf-8"), str(path), "exec")

    def test_json_files_parse(self):
        for name in ("activation.json", "config_cache.json"):
            path = ROOT / name
            if path.exists():
                with self.subTest(name=name):
                    json.loads(path.read_text(encoding="utf-8"))

    def test_readme_anchor_links_resolve(self):
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        anchors = set(re.findall(r'<a id="([^"]+)"', readme))
        for target in re.findall(r'href="#([^"]+)"', readme):
            with self.subTest(target=target):
                self.assertIn(target, anchors)

    def test_community_files_exist(self):
        for name in (
            "LICENSE",
            "README.md",
            "CONTRIBUTING.md",
            "SECURITY.md",
            "CODE_OF_CONDUCT.md",
            "CHANGELOG.md",
            "LIFECYCLE.md",
            "MAINTAINERS.md",
            "README.OpenSource",
            "sbom.cdx.json",
            "docs/BUILD.md",
            "docs/API.md",
        ):
            with self.subTest(name=name):
                self.assertTrue((ROOT / name).is_file(), f"缺少 {name}")


if __name__ == "__main__":
    unittest.main()

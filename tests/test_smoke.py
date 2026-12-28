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

    def test_license_and_release_metadata_are_consistent(self):
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        license_text = (ROOT / "LICENSE").read_text(encoding="utf-8")
        lifecycle = (ROOT / "LIFECYCLE.md").read_text(encoding="utf-8")
        changelog = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        open_source = json.loads((ROOT / "README.OpenSource").read_text(encoding="utf-8"))
        sbom = json.loads((ROOT / "sbom.cdx.json").read_text(encoding="utf-8"))

        badge = re.search(r"badge/许可证-([A-Z0-9.]+)-[0-9A-Fa-f]{6}", readme)
        self.assertIsNotNone(badge, "README 应提供可识别的许可证徽章")
        self.assertTrue(license_text.startswith("MIT License"))
        self.assertEqual(badge.group(1), "MIT")
        self.assertEqual(open_source[0]["License"], "MIT")

        release = re.search(r"^\|\s*最新发行版\s*\|\s*v?([^|]+?)\s*\|$", lifecycle, re.M)
        self.assertIsNotNone(release, "LIFECYCLE.md 应声明最新发行版")
        version = release.group(1)
        self.assertRegex(
            changelog,
            rf"(?m)^## \[v{re.escape(version)}\]",
            "CHANGELOG.md 应记录当前发行版",
        )
        self.assertEqual(open_source[0]["Version Number"], version)

        component = sbom["metadata"]["component"]
        self.assertEqual(component["version"], version)
        self.assertEqual(
            component["bom-ref"],
            f"xiaosi-distributed-artificial-intelligence-platform@{version}",
        )
        self.assertEqual(
            component["purl"],
            f"pkg:generic/xiaosi-distributed-artificial-intelligence-platform@{version}",
        )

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
            "docs/PERFORMANCE.md",
            "tools/benchmark_nas_api.py",
            "tools/run_nas_contract_ci.py",
        ):
            with self.subTest(name=name):
                self.assertTrue((ROOT / name).is_file(), f"缺少 {name}")


if __name__ == "__main__":
    unittest.main()

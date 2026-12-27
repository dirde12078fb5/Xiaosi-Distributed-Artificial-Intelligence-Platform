# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
import importlib.util
import sys
import types
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def _install_tkinter_stub():
    if "tkinter" in sys.modules:
        return
    tk = types.ModuleType("tkinter")
    tk.ttk = types.ModuleType("tkinter.ttk")
    tk.scrolledtext = types.ModuleType("tkinter.scrolledtext")
    tk.filedialog = types.ModuleType("tkinter.filedialog")
    tk.messagebox = types.ModuleType("tkinter.messagebox")
    sys.modules["tkinter"] = tk
    sys.modules["tkinter.ttk"] = tk.ttk
    sys.modules["tkinter.scrolledtext"] = tk.scrolledtext
    sys.modules["tkinter.filedialog"] = tk.filedialog
    sys.modules["tkinter.messagebox"] = tk.messagebox


def _load_module(filename):
    path = ROOT / filename
    spec = importlib.util.spec_from_file_location(path.stem, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class NetworkLayerTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        _install_tkinter_stub()
        cls.mod = _load_module("内网通服.py")

    def test_get_local_ips_returns_non_loopback_strings(self):
        ips = self.mod.NetworkLayer.get_local_ips()
        self.assertIsInstance(ips, list)
        for ip in ips:
            self.assertIsInstance(ip, str)
            self.assertFalse(ip.startswith("127."))

    def test_vpn_engine_defaults(self):
        engine = self.mod.VPNEngine()
        self.assertEqual(engine.web_port, 8080)
        self.assertEqual(engine.ftp_port, 2121)
        self.assertEqual(engine.ftp_user, "user")
        self.assertEqual(engine.logs, [])
        self.assertIsInstance(engine.local_ips, list)

    def test_log_is_formatted_and_capped(self):
        engine = self.mod.VPNEngine()
        for i in range(250):
            engine.log(f"line-{i}")
        self.assertEqual(len(engine.logs), 200)
        self.assertTrue(engine.logs[0].endswith("line-50"))
        self.assertTrue(engine.logs[-1].endswith("line-249"))
        self.assertRegex(engine.logs[-1], r"^\[\d{2}:\d{2}:\d{2}\] ")


if __name__ == "__main__":
    unittest.main()

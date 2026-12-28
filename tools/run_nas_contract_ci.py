# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
"""Start the Python and Go NAS variants in temporary directories and run their shared API checks."""

import json
import os
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from urllib.error import URLError
from urllib.request import urlopen


ROOT = Path(__file__).resolve().parents[1]
NAS_ROOT = ROOT / "小思超级服务" / "小思超级多版本NAS 2"
PYTHON_SERVER = NAS_ROOT / "python" / "nas_server.py"
GO_ROOT = NAS_ROOT / "go"


def free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as listener:
        listener.bind(("127.0.0.1", 0))
        return listener.getsockname()[1]


def wait_until_ready(process, base_url, log_path):
    deadline = time.monotonic() + 30
    last_error = "not ready"
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"NAS server exited early; log: {log_path.read_text(encoding='utf-8', errors='replace')}")
        try:
            with urlopen(f"{base_url}/api/storage/volumes", timeout=1) as response:
                if response.status == 200:
                    return
        except (OSError, URLError, TimeoutError) as error:
            last_error = str(error)
        time.sleep(0.2)
    raise TimeoutError(f"NAS server did not become ready ({last_error}); log: {log_path.read_text(encoding='utf-8', errors='replace')}")


def stop_process(process):
    if process.poll() is not None:
        return
    process.terminate()
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait(timeout=5)


def main():
    py_port = free_port()
    go_port = free_port()
    while go_port == py_port:
        go_port = free_port()

    processes = []
    log_handles = []
    temporary = tempfile.TemporaryDirectory(prefix="xiaosi-nas-contract-")
    try:
        work = Path(temporary.name)
        python_runtime = work / "python"
        go_runtime = work / "go-runtime"
        python_runtime.mkdir()
        go_runtime.mkdir()

        go_binary = work / ("nas-go.exe" if os.name == "nt" else "nas-go")
        subprocess.run(["go", "build", "-o", str(go_binary), "."], cwd=GO_ROOT, check=True)

        go_config = {
            "server": {"host": "127.0.0.1", "port": go_port, "language": "zh_CN"},
            "storage": {"volumes": []},
            "smb": {"enabled": False, "port": 445, "workgroup": "WORKGROUP"},
            "i18n": {"default": "zh_CN", "supported": ["zh_CN"]},
            "push": {"enabled": False},
        }
        (go_runtime / "config.json").write_text(
            json.dumps(go_config, ensure_ascii=False), encoding="utf-8"
        )

        python_log = work / "python.log"
        go_log = work / "go.log"
        python_handle = python_log.open("wb")
        go_handle = go_log.open("wb")
        log_handles.extend((python_handle, go_handle))

        python_process = subprocess.Popen(
            [sys.executable, str(PYTHON_SERVER), str(py_port)],
            cwd=python_runtime,
            stdout=python_handle,
            stderr=subprocess.STDOUT,
        )
        processes.append(python_process)
        go_process = subprocess.Popen(
            [str(go_binary)],
            cwd=go_runtime,
            stdout=go_handle,
            stderr=subprocess.STDOUT,
        )
        processes.append(go_process)

        python_url = f"http://127.0.0.1:{py_port}"
        go_url = f"http://127.0.0.1:{go_port}"
        wait_until_ready(python_process, python_url, python_log)
        wait_until_ready(go_process, go_url, go_log)

        environment = os.environ.copy()
        environment["NAS_CONTRACT_URLS"] = f"{python_url},{go_url}"
        subprocess.run(
            [
                sys.executable,
                "-m",
                "unittest",
                "discover",
                "-s",
                "tests",
                "-p",
                "test_nas_api_contract.py",
                "-v",
            ],
            cwd=ROOT,
            env=environment,
            check=True,
        )
    finally:
        for process in reversed(processes):
            stop_process(process)
        for handle in log_handles:
            handle.close()
        temporary.cleanup()


if __name__ == "__main__":
    main()

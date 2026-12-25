#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""小思超级多版本NAS 3（第三代NAS）独立服务端。

第三代能力：
- HTTP / HTTPS / FTP 三类文件服务
- 多账号 + 四档权限：rw 读写 / ro 只读取 / wo 只写入 / vo 只查看
- HTTPS 自动生成 10 年有效期自签名证书
- 登录用户与来源 IP 访问记录（按 IP + 用户聚合）
- 外网组网（P2P）监听与连接
- 全量服务日志与状态查询接口
"""

import argparse
import base64
import functools
import http.server
import json
import os
import secrets
import shutil
import socket
import socketserver
import ssl
import subprocess
import sys
import threading
import time
from urllib.parse import quote, unquote, urlparse

VERSION = "3.0.0"
PRODUCT = "小思超级多版本NAS 3（第三代NAS）"

# 四档权限：rw=读写  ro=只读取  wo=只写入  vo=只查看
PERM_LABELS = {"rw": "读写", "ro": "只读取", "wo": "只写入", "vo": "只查看"}
# FTP 权限字母：e=切换目录 l=列目录 r=下载 a=追加 w=写入 m=建目录 f=改名 d=删除
FTP_PERMS = {"rw": "elradfmw", "ro": "elr", "wo": "efamw", "vo": "el"}

DEFAULT_CONFIG = {
    "server": {
        "host": "0.0.0.0",
        "http_port": 8080,
        "https_port": 4433,
        "ftp_port": 2121,
        "p2p_port": 20250,
    },
    "storage": {
        "web_dir": "./nas_data",
        "ftp_dir": "./nas_data",
    },
    "accounts": [
        {"user": "admin", "pwd": "admin", "perm": "rw"},
    ],
    "tls": {
        "cert_dir": "./tls",
        "days": 3650,
    },
    "features": {
        "http": True,
        "https": True,
        "ftp": True,
        "p2p": False,
    },
}


# ====================== 自签名证书 ======================

def _cert_with_cryptography(cert_file, key_file, host_ip="", days=3650):
    """用 cryptography 生成自签名证书，成功返回 True。"""
    try:
        import datetime
        import ipaddress

        from cryptography import x509
        from cryptography.hazmat.primitives import hashes, serialization
        from cryptography.hazmat.primitives.asymmetric import rsa
        from cryptography.x509.oid import NameOID
    except Exception:
        return False
    try:
        key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
        name = x509.Name([
            x509.NameAttribute(NameOID.COUNTRY_NAME, "CN"),
            x509.NameAttribute(NameOID.ORGANIZATION_NAME, "XiaoSi NAS 3"),
            x509.NameAttribute(NameOID.COMMON_NAME, "xiaosi-nas.local"),
        ])
        san_items = [
            x509.DNSName("localhost"),
            x509.DNSName("xiaosi-nas.local"),
            x509.IPAddress(ipaddress.ip_address("127.0.0.1")),
        ]
        if host_ip and host_ip not in ("0.0.0.0", "::"):
            try:
                san_items.append(x509.IPAddress(ipaddress.ip_address(host_ip)))
            except ValueError:
                pass
        now = datetime.datetime.now(datetime.timezone.utc)
        cert = (
            x509.CertificateBuilder()
            .subject_name(name)
            .issuer_name(name)
            .public_key(key.public_key())
            .serial_number(x509.random_serial_number())
            .not_valid_before(now - datetime.timedelta(days=1))
            .not_valid_after(now + datetime.timedelta(days=days))
            .add_extension(x509.SubjectAlternativeName(san_items),
                           critical=False)
            .add_extension(x509.BasicConstraints(ca=True, path_length=None),
                           critical=True)
            .sign(key, hashes.SHA256())
        )
        with open(key_file, "wb") as handle:
            _ = handle.write(key.private_bytes(
                encoding=serialization.Encoding.PEM,
                format=serialization.PrivateFormat.TraditionalOpenSSL,
                encryption_algorithm=serialization.NoEncryption()))
        with open(cert_file, "wb") as handle:
            _ = handle.write(cert.public_bytes(serialization.Encoding.PEM))
        return True
    except Exception:
        return False


def _cert_with_openssl(cert_file, key_file, host_ip="", days=3650):
    """用系统 openssl 命令生成自签名证书，成功返回 True。"""
    exe = shutil.which("openssl")
    if not exe:
        return False
    san = "DNS:localhost,DNS:xiaosi-nas.local,IP:127.0.0.1"
    if host_ip and host_ip not in ("127.0.0.1", "0.0.0.0", "::"):
        san += ",IP:" + host_ip
    base_cmd = [exe, "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                "-keyout", key_file, "-out", cert_file, "-days", str(days),
                "-subj", "/C=CN/O=XiaoSi NAS 3/CN=xiaosi-nas.local"]
    for extra in (["-addext", "subjectAltName=" + san], []):
        try:
            _ = subprocess.run(base_cmd + extra, stdout=subprocess.DEVNULL,
                               stderr=subprocess.DEVNULL, timeout=90)
            if os.path.exists(cert_file) and os.path.exists(key_file):
                return True
        except Exception:
            continue
    return False


def ensure_certificate(cert_dir, host_ip="", days=3650):
    """确保存在可用的自签名证书，返回 (证书路径, 私钥路径)。"""
    cert_file = os.path.join(cert_dir, "nas3_cert.pem")
    key_file = os.path.join(cert_dir, "nas3_key.pem")
    if os.path.exists(cert_file) and os.path.exists(key_file):
        return cert_file, key_file
    os.makedirs(cert_dir, exist_ok=True)
    if _cert_with_cryptography(cert_file, key_file, host_ip, days):
        return cert_file, key_file
    if _cert_with_openssl(cert_file, key_file, host_ip, days):
        return cert_file, key_file
    raise RuntimeError(
        "无法生成自签名证书，请安装 cryptography（pip install cryptography）"
        + " 或确保系统存在 openssl 命令")


# ====================== 服务引擎 ======================

class NAS3Engine:
    """NAS 3 引擎：账号、权限、访问记录、日志与各服务生命周期管理。"""

    def __init__(self, config_path=None):
        if config_path is None:
            here = os.path.dirname(os.path.abspath(__file__))
            config_path = os.path.join(here, "..", "config.json")
        self.config_path = os.path.abspath(config_path)
        self.config_dir = os.path.dirname(self.config_path)
        self.config = self.load_config()
        self.logs = []
        self.logs_lock = threading.Lock()
        self.access_lock = threading.Lock()
        self.access_records = {}
        self.accounts_lock = threading.Lock()
        self.accounts = self._load_accounts()
        self.http_server = None
        self.https_server = None
        self.ftp_server = None
        self.p2p_server = None
        self.http_bind = ("", 0)
        self.https_bind = ("", 0)
        self.ftp_bind = ("", 0)
        self.p2p_bind = ("", 0)
        self.cert_file = ""
        self.key_file = ""

    # ---------- 配置 ----------

    def load_config(self):
        config = json.loads(json.dumps(DEFAULT_CONFIG))
        try:
            if os.path.exists(self.config_path):
                with open(self.config_path, "r", encoding="utf-8") as handle:
                    data = json.load(handle)
                if isinstance(data, dict):
                    for section in ("server", "storage", "tls", "features"):
                        if isinstance(data.get(section), dict):
                            config[section].update(data[section])
                    if isinstance(data.get("accounts"), list):
                        config["accounts"] = data["accounts"]
        except Exception as exc:
            print(f"[警告] 读取配置失败，使用默认配置: {exc}")
        return config

    def save_config(self):
        try:
            with open(self.config_path, "w", encoding="utf-8") as handle:
                json.dump(self.config, handle, ensure_ascii=False, indent=2)
            return True
        except Exception as exc:
            self.log(f"🔴 保存配置失败: {exc}")
            return False

    def resolve_path(self, value):
        """把配置里的相对路径解析为相对配置文件所在目录的绝对路径。"""
        if not value:
            return self.config_dir
        if os.path.isabs(value):
            return value
        return os.path.abspath(os.path.join(self.config_dir, value))

    def server_config(self):
        return self.config["server"]

    def storage_config(self):
        return self.config["storage"]

    def tls_config(self):
        return self.config["tls"]

    def features(self):
        return self.config["features"]

    # ---------- 账号 ----------

    def _load_accounts(self):
        accounts = []
        for item in self.config.get("accounts") or []:
            if not isinstance(item, dict):
                continue
            user = str(item.get("user") or "").strip()
            pwd = str(item.get("pwd") or "")
            perm = str(item.get("perm") or "rw")
            if user and perm in PERM_LABELS:
                accounts.append({"user": user, "pwd": pwd, "perm": perm})
        if accounts:
            return accounts
        return [{"user": "admin", "pwd": "admin", "perm": "rw"}]

    def accounts_map(self):
        """返回 {用户: (密码, 权限)}，供 HTTP/HTTPS 鉴权使用。"""
        with self.accounts_lock:
            return {item["user"]: (item["pwd"], item["perm"])
                    for item in self.accounts}

    def save_accounts(self, accounts):
        with self.accounts_lock:
            self.accounts = list(accounts)
        self.config["accounts"] = list(accounts)
        return self.save_config()

    def add_account(self, user, pwd, perm):
        user = (user or "").strip()
        if not user or perm not in PERM_LABELS:
            return False, "用户名不能为空，权限必须是 rw / ro / wo / vo"
        with self.accounts_lock:
            accounts = list(self.accounts)
        for item in accounts:
            if item["user"] == user:
                item["pwd"] = pwd
                item["perm"] = perm
                break
        else:
            accounts.append({"user": user, "pwd": pwd, "perm": perm})
        if not self.save_accounts(accounts):
            return False, "写入配置失败"
        return True, f"已保存账号 {user}（{PERM_LABELS[perm]}）"

    def delete_account(self, user):
        with self.accounts_lock:
            accounts = [item for item in self.accounts if item["user"] != user]
        if not accounts:
            return False, "至少保留一个有效账号"
        if len(accounts) == len(self.accounts):
            return False, f"账号不存在: {user}"
        if not self.save_accounts(accounts):
            return False, "写入配置失败"
        return True, f"已删除账号 {user}"

    # ---------- 访问记录 ----------

    def record_access(self, ip, user, method, path, status):
        """记录一次访问，返回该 IP+用户 是否是首次出现。"""
        key = (ip or "-", user or "-")
        now = time.time()
        with self.access_lock:
            record = self.access_records.get(key)
            is_new = record is None
            if record is None:
                record = {"ip": key[0], "user": key[1], "requests": 0,
                          "first": now, "last": now, "last_action": ""}
                self.access_records[key] = record
            record["requests"] += 1
            record["last"] = now
            record["last_action"] = f"{method} {path} [{status}]"
            return is_new

    def access_snapshot(self):
        with self.access_lock:
            records = [dict(item) for item in self.access_records.values()]
        records.sort(key=lambda item: item["last"], reverse=True)
        return records

    def clear_access(self):
        with self.access_lock:
            self.access_records.clear()

    # ---------- 日志 ----------

    def log(self, msg):
        entry = f"[{time.strftime('%H:%M:%S')}] {msg}"
        with self.logs_lock:
            self.logs.append(entry)
            if len(self.logs) > 500:
                self.logs.pop(0)
        try:
            print(entry, flush=True)
        except Exception:
            pass
        return entry

    def on_access(self, ip, user, method, path, status):
        is_new = self.record_access(ip, user, method, path, status)
        if is_new:
            self.log(f"👤 新访问来源 {ip}（用户 {user}）")

    # ---------- HTTP / HTTPS ----------

    def start_http(self, host=None, port=None, web_dir=None):
        server_cfg = self.server_config()
        host = host or server_cfg.get("host", "0.0.0.0")
        port = int(port or server_cfg.get("http_port", 8080))
        web_dir = os.path.abspath(web_dir or self.resolve_path(
            self.storage_config().get("web_dir")))
        os.makedirs(web_dir, exist_ok=True)
        self.stop_http()
        handler = functools.partial(NAS3HTTPHandler, engine=self,
                                    directory=web_dir)
        try:
            httpd = _ReusableTCPServer((host, port), handler)
        except Exception as exc:
            self.log(f"🔴 HTTP 启动失败 {host}:{port} - {exc}")
            return False
        self.http_server = httpd
        self.http_bind = (host, port)
        threading.Thread(target=httpd.serve_forever, name="nas3-http",
                         daemon=True).start()
        accounts = self.accounts_map()
        self.log(f"🟢 HTTP 服务已启动 {host}:{port}")
        self.log(f"🔗 → http://{host}:{port}")
        self.log(f"📂 共享目录: {web_dir}")
        if accounts:
            self.log(f"🔐 已启用多账号认证，账号数：{len(accounts)}")
        else:
            self.log("⚠️ 未配置账号，任何人可读写")
        return True

    def stop_http(self):
        server = self.http_server
        if server is None:
            return
        self.http_server = None
        try:
            server.shutdown()
        except Exception:
            pass
        try:
            server.server_close()
        except Exception:
            pass
        self.log("🛑 HTTP 服务已停止")

    def start_https(self, host=None, port=None, web_dir=None):
        server_cfg = self.server_config()
        host = host or server_cfg.get("host", "0.0.0.0")
        port = int(port or server_cfg.get("https_port", 4433))
        web_dir = os.path.abspath(web_dir or self.resolve_path(
            self.storage_config().get("web_dir")))
        os.makedirs(web_dir, exist_ok=True)
        tls_cfg = self.tls_config()
        cert_dir = self.resolve_path(tls_cfg.get("cert_dir") or "./tls")
        days = int(tls_cfg.get("days") or 3650)
        self.stop_https()
        try:
            cert_file, key_file = ensure_certificate(cert_dir, host, days)
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(cert_file, key_file)
        except Exception as exc:
            self.log(f"🔴 HTTPS 证书准备失败: {exc}")
            return False
        handler = functools.partial(NAS3HTTPHandler, engine=self,
                                    directory=web_dir)
        try:
            httpd = _ReusableTCPServer((host, port), handler)
            httpd.socket = context.wrap_socket(httpd.socket, server_side=True)
        except Exception as exc:
            self.log(f"🔴 HTTPS 启动失败 {host}:{port} - {exc}")
            return False
        self.https_server = httpd
        self.https_bind = (host, port)
        self.cert_file = cert_file
        self.key_file = key_file
        threading.Thread(target=httpd.serve_forever, name="nas3-https",
                         daemon=True).start()
        accounts = self.accounts_map()
        self.log(f"🟢 HTTPS 服务已启动 {host}:{port}")
        self.log(f"🔒 → https://{host}:{port}")
        self.log(f"📜 自签名证书: {cert_file}")
        if accounts:
            self.log(f"🔐 已启用多账号认证，账号数：{len(accounts)}")
        return True

    def stop_https(self):
        server = self.https_server
        if server is None:
            return
        self.https_server = None
        try:
            server.shutdown()
        except Exception:
            pass
        try:
            server.server_close()
        except Exception:
            pass
        self.log("🛑 HTTPS 服务已停止")

    # ---------- FTP ----------

    def start_ftp(self, host=None, port=None, ftp_dir=None):
        try:
            from pyftpdlib.authorizers import DummyAuthorizer
            from pyftpdlib.handlers import FTPHandler
            from pyftpdlib.servers import FTPServer
        except Exception:
            self.log("⚠️ 未安装 pyftpdlib，FTP 服务不可用（pip install pyftpdlib）")
            return False
        server_cfg = self.server_config()
        host = host or server_cfg.get("host", "0.0.0.0")
        port = int(port or server_cfg.get("ftp_port", 2121))
        ftp_dir = os.path.abspath(ftp_dir or self.resolve_path(
            self.storage_config().get("ftp_dir")))
        os.makedirs(ftp_dir, exist_ok=True)
        self.stop_ftp()
        engine = self

        try:
            authorizer = DummyAuthorizer()
            accounts = list(engine.accounts)
            if not accounts:
                accounts = [{"user": "admin", "pwd": "admin", "perm": "rw"}]
            for item in accounts:
                perm = FTP_PERMS.get(item.get("perm") or "", "elr")
                try:
                    authorizer.add_user(item["user"], item["pwd"], ftp_dir,
                                        perm=perm)
                except Exception:
                    continue

            class LoggedFTPHandler(FTPHandler):
                """在登录成功/失败时上报来源 IP 与用户名。"""

                def on_login(self, username):
                    try:
                        engine.on_access(self.remote_ip, username, "FTP",
                                         "-", 200)
                    except Exception:
                        pass

                def on_login_failed(self, username, password):
                    try:
                        engine.on_access(self.remote_ip, username, "FTP",
                                         "-", 401)
                    except Exception:
                        pass

            LoggedFTPHandler.authorizer = authorizer
            server = FTPServer((host, port), LoggedFTPHandler)
        except Exception as exc:
            self.log(f"🔴 FTP 启动失败 {host}:{port} - {exc}")
            return False
        self.ftp_server = server
        self.ftp_bind = (host, port)
        threading.Thread(target=server.serve_forever, name="nas3-ftp",
                         daemon=True).start()
        self.log(f"🟢 FTP 服务已启动 {host}:{port}")
        self.log(f"📂 共享目录: {ftp_dir}")
        self.log(f"🔐 账号数：{len(engine.accounts)}")
        return True

    def stop_ftp(self):
        server = self.ftp_server
        if server is None:
            return
        self.ftp_server = None
        try:
            server.close_all()
        except Exception:
            pass
        self.log("🛑 FTP 服务已停止")

    # ---------- P2P 组网 ----------

    def start_p2p(self, host=None, port=None):
        server_cfg = self.server_config()
        host = host or server_cfg.get("host", "0.0.0.0")
        port = int(port or server_cfg.get("p2p_port", 20250))
        self.stop_p2p()
        try:
            listener = socket.socket()
            listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            listener.bind((host, port))
            listener.listen(5)
            listener.settimeout(1.0)
        except Exception as exc:
            self.log(f"🔴 外网组网启动失败 {host}:{port} - {exc}")
            return False
        self.p2p_server = listener
        self.p2p_bind = (host, port)

        def accept_loop():
            while True:
                sock = self.p2p_server
                if sock is None:
                    break
                try:
                    conn, addr = sock.accept()
                except socket.timeout:
                    continue
                except OSError:
                    break
                self.log(f"📡 客户端接入 {addr}")
                try:
                    conn.close()
                except Exception:
                    pass

        threading.Thread(target=accept_loop, name="nas3-p2p",
                         daemon=True).start()
        self.log(f"🟢 外网组网服务已启动 {host}:{port}")
        return True

    def stop_p2p(self):
        sock = self.p2p_server
        if sock is None:
            return
        self.p2p_server = None
        try:
            sock.close()
        except Exception:
            pass
        self.log("🛑 外网组网服务已停止")

    def connect_p2p(self, target_ip, port, timeout=5.0):
        """连接对端组网监听端口，返回是否连通。"""
        if not target_ip or not port:
            self.log("⚠️ 连接目标无效，请输入目标 IP 与端口")
            return False
        try:
            sock = socket.create_connection((target_ip, int(port)),
                                            timeout=timeout)
            sock.close()
            self.log(f"✅ 已连接 {target_ip}:{port}")
            return True
        except Exception as exc:
            self.log(f"❌ 连接失败 {target_ip}:{port} - {exc}")
            return False

    # ---------- 状态与停止 ----------

    def service_status(self):
        return {
            "http": {"running": self.http_server is not None,
                     "host": self.http_bind[0], "port": self.http_bind[1]},
            "https": {"running": self.https_server is not None,
                      "host": self.https_bind[0], "port": self.https_bind[1]},
            "ftp": {"running": self.ftp_server is not None,
                    "host": self.ftp_bind[0], "port": self.ftp_bind[1]},
            "p2p": {"running": self.p2p_server is not None,
                    "host": self.p2p_bind[0], "port": self.p2p_bind[1]},
        }

    def stop_all(self):
        self.stop_http()
        self.stop_https()
        self.stop_ftp()
        self.stop_p2p()


# ====================== HTTP 处理器 ======================

class QuietHTTPHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format, *args):
        pass


class _ReusableTCPServer(socketserver.ThreadingTCPServer):
    """可重复绑定、可并发处理请求的 TCP 服务。"""

    allow_reuse_address = True
    daemon_threads = True


class NAS3HTTPHandler(QuietHTTPHandler):
    """小思 NAS 3（第三代NAS）文件服务处理器：在浏览/下载之上，开放读写权限。

    GET / HEAD : 目录浏览与文件下载（继承父类行为）
    PUT        : 上传或覆盖文件，请求体即文件内容
    DELETE     : 删除文件或空目录
    MKCOL      : 新建目录

    所有写操作都会把目标路径解析到服务目录内，禁止通过 ../ 跳出目录。
    支持多账号与四档权限：读写 / 只读取 / 只写入 / 只查看。
    """

    def __init__(self, *args, engine=None, directory=None, **kwargs):
        # accounts_provider：每次请求回调读取最新账号表，
        # 修改密码/权限后立即生效，无需重启服务。
        self.engine = engine
        self.accounts = {}
        self.perm = "rw"
        if directory is not None:
            kwargs["directory"] = directory
        super().__init__(*args, **kwargs)

    def _parse_user(self):
        header = self.headers.get("Authorization", "") or ""
        if not header.startswith("Basic "):
            return "-"
        try:
            raw = base64.b64decode(header[6:].strip()).decode("utf-8")
            return raw.partition(":")[0] or "-"
        except Exception:
            return "-"

    def _report(self, method, status):
        """把本次访问上报给 NAS 3 引擎，用于统计登录用户与来源 IP。"""
        if self.engine is None:
            return
        try:
            ip = self.client_address[0] if self.client_address else "-"
            self.engine.on_access(ip, self._parse_user(), method,
                                  self.path, status)
        except Exception:
            pass

    def _auth_ok(self):
        """校验 Basic Auth，成功时记录该账号的权限档位。"""
        # 每次请求都取最新账号表：改权限/密码后立刻生效
        if self.engine is not None:
            try:
                self.accounts = dict(self.engine.accounts_map() or {})
            except Exception:
                pass
        if not self.accounts:
            self.perm = "rw"
            return True
        header = self.headers.get("Authorization", "") or ""
        if not header.startswith("Basic "):
            return False
        try:
            raw = base64.b64decode(header[6:].strip()).decode("utf-8")
        except Exception:
            return False
        user, _, pwd = raw.partition(":")
        entry = self.accounts.get(user)
        if not entry:
            return False
        stored_pwd, perm = entry
        if not secrets.compare_digest(pwd, stored_pwd or ""):
            return False
        self.perm = perm if perm in ("rw", "ro", "wo", "vo") else "rw"
        return True

    def _can(self, action):
        """按当前账号权限判断动作是否允许。"""
        perm = self.perm or "rw"
        if action == "list":
            return perm in ("rw", "ro", "vo")
        if action == "download":
            return perm in ("rw", "ro")
        if action == "write":
            return perm in ("rw", "wo")
        if action == "delete":
            return perm == "rw"
        return False

    def _require_auth(self):
        if self._auth_ok():
            return True
        body = "401 Unauthorized".encode("utf-8")
        self.send_response(401)
        self.send_header("WWW-Authenticate",
                         'Basic realm="XiaoSi NAS 3", charset="UTF-8"')
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        _ = self.wfile.write(body)
        self._report(self.command, 401)
        return False

    def _get_allowed(self):
        """只查看只能浏览目录；只写入只能进入目录页面上传。"""
        try:
            is_dir = os.path.isdir(self.translate_path(self.path))
        except Exception:
            is_dir = False
        if not is_dir and not self._can("download"):
            return False
        return True

    def _status_payload(self):
        engine = self.engine
        if engine is None:
            return {"product": PRODUCT, "version": VERSION}
        return {
            "product": PRODUCT,
            "version": VERSION,
            "services": engine.service_status(),
            "accounts": [{"user": item["user"], "perm": item["perm"]}
                         for item in engine.accounts],
            "access": engine.access_snapshot(),
            "logs": list(engine.logs[-50:]),
        }

    def _send_status_json(self):
        if self.perm != "rw":
            self._reply(403, "403 forbidden")
            self._report("GET", 403)
            return
        body = json.dumps(self._status_payload(), ensure_ascii=False,
                          indent=2).encode("utf-8")
        try:
            self.send_response(200)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            _ = self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError,
                ConnectionAbortedError, OSError):
            pass
        self._report("GET", 200)

    def do_GET(self):
        if not self._require_auth():
            return
        if urlparse(self.path).path == "/_nas3/status":
            self._send_status_json()
            return
        if self._resolve(self.path) is None:
            self._reply(403, "403 forbidden")
            self._report("GET", 403)
            return
        if not self._get_allowed():
            self._reply(403, "403 forbidden")
            self._report("GET", 403)
            return
        self._report("GET", 200)
        super().do_GET()

    def do_HEAD(self):
        if not self._require_auth():
            return
        if self._resolve(self.path) is None:
            self._reply(403, "403 forbidden")
            self._report("HEAD", 403)
            return
        if not self._get_allowed():
            self._reply(403, "403 forbidden")
            self._report("HEAD", 403)
            return
        self._report("HEAD", 200)
        super().do_HEAD()

    def _resolve(self, url_path):
        """把 URL 路径解析为服务目录内的绝对路径，越界返回 None。"""
        rel = unquote(urlparse(url_path).path).lstrip("/\\")
        if "\x00" in rel:
            return None
        # 以 handler 自身的服务目录为基准，避免依赖进程级 os.chdir
        base = os.path.realpath(getattr(self, "directory", None) or os.getcwd())
        target = os.path.realpath(os.path.join(base, rel))
        try:
            common = os.path.commonpath((base, target))
        except ValueError:
            return None
        if os.path.normcase(common) != os.path.normcase(base):
            return None
        return target

    def _reply(self, code, text):
        body = text.encode("utf-8", "replace")
        # 客户端提前断开时写响应会失败，这属于正常情况，不能把异常抛给 socketserver
        try:
            self.send_response(code)
            self.send_header("Content-Type", "text/plain; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            _ = self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError,
                ConnectionAbortedError, OSError):
            pass

    def _save_body(self, target):
        """把请求体写入目标文件；先写临时文件，收齐后再原子替换。

        客户端中途断开时不能留下半截文件覆盖原文件，因此未收满
        Content-Length 时删除临时文件并抛出 ConnectionError。
        """
        raw = self.headers.get("Content-Length")
        if raw is None:
            return False
        try:
            length = int(raw)
        except (TypeError, ValueError):
            raise ValueError("invalid Content-Length")
        if length < 0:
            raise ValueError("negative Content-Length")
        parent = os.path.dirname(target)
        if parent:
            os.makedirs(parent, exist_ok=True)
        temp = f"{target}.{threading.get_ident()}.uploading"
        remaining = length
        try:
            with open(temp, "wb") as handle:
                while remaining > 0:
                    chunk = self.rfile.read(min(262144, remaining))
                    if not chunk:
                        break
                    _ = handle.write(chunk)
                    remaining -= len(chunk)
            if remaining > 0:
                raise ConnectionError(
                    f"请求体提前结束，缺少 {remaining} 字节")
            os.replace(temp, target)
        except Exception:
            try:
                os.remove(temp)
            except OSError:
                pass
            raise
        return True

    def do_PUT(self):
        if not self._require_auth():
            return
        if not self._can("write"):
            self._reply(403, "403 forbidden")
            self._report("PUT", 403)
            return
        target = self._resolve(self.path)
        if target is None:
            self._reply(403, "403 forbidden")
            self._report("PUT", 403)
            return
        try:
            saved = self._save_body(target)
        except ValueError as exc:
            self._reply(400, f"400 invalid Content-Length: {exc}")
            self._report("PUT", 400)
            return
        except ConnectionError as exc:
            # 请求体没收全：临时文件已删除，原文件保持不变
            self._reply(400, f"400 incomplete body: {exc}")
            self._report("PUT", 400)
            return
        except Exception as exc:
            self._reply(500, f"500 write failed: {exc}")
            self._report("PUT", 500)
            return
        if not saved:
            self._reply(411, "411 length required")
            self._report("PUT", 411)
            return
        self._reply(201, "201 created")
        self._report("PUT", 201)

    def do_DELETE(self):
        if not self._require_auth():
            return
        if not self._can("delete"):
            self._reply(403, "403 forbidden")
            self._report("DELETE", 403)
            return
        target = self._resolve(self.path)
        if target is None:
            self._reply(403, "403 forbidden")
            self._report("DELETE", 403)
            return
        try:
            if os.path.isdir(target):
                os.rmdir(target)
            elif os.path.exists(target):
                os.remove(target)
            else:
                self._reply(404, "404 not found")
                self._report("DELETE", 404)
                return
            self._reply(200, "200 deleted")
            self._report("DELETE", 200)
        except Exception as exc:
            self._reply(500, f"500 delete failed: {exc}")
            self._report("DELETE", 500)

    def do_MKCOL(self):
        if not self._require_auth():
            return
        if not self._can("write"):
            self._reply(403, "403 forbidden")
            self._report("MKCOL", 403)
            return
        target = self._resolve(self.path)
        if target is None:
            self._reply(403, "403 forbidden")
            self._report("MKCOL", 403)
            return
        try:
            os.makedirs(target, exist_ok=True)
            self._reply(201, "201 created")
            self._report("MKCOL", 201)
        except Exception as exc:
            self._reply(500, f"500 mkdir failed: {exc}")
            self._report("MKCOL", 500)

    def list_directory(self, path):
        try:
            names = os.listdir(path)
        except OSError:
            self.send_error(404, "No permission to list directory")
            return None

        entries = []
        for name in names:
            full = os.path.join(path, name)
            entries.append((0 if os.path.isdir(full) else 1, name, full))
        entries.sort(key=lambda item: (item[0], item[1].lower()))

        rows = []
        url_path = unquote(urlparse(self.path).path)
        perm = self.perm or "rw"
        can_delete = self._can("delete")
        can_open = self._can("download")

        if perm == "wo":
            # 只写入：不暴露目录内容，只给上传入口
            self._render_listing(url_path, [], True,
                                 "只写入模式：仅支持上传，不显示目录内容")
            return None

        if url_path.rstrip("/") not in ("", "/"):
            rows.append('<tr><td><a href="../">⬅ 返回上级</a></td><td>-</td><td>-</td></tr>')

        for kind, name, full in entries:
            display = self._esc(name)
            if can_delete:
                action = ('<button class="danger" data-name="{0}" '
                          + 'onclick="del(this)">删除</button>').format(display)
            else:
                action = "-"
            if kind == 0:
                rows.append(
                    '<tr><td><a href="{0}/">📁 {1}/</a></td><td>-</td><td>{2}</td></tr>'.format(
                        quote(name), display, action))
            else:
                try:
                    size = os.path.getsize(full)
                except OSError:
                    size = 0
                if can_open:
                    name_html = '<a href="{0}">📄 {1}</a>'.format(
                        quote(name), display)
                else:
                    # 只查看：能看到文件条目，但不能下载
                    name_html = '<span>📄 {0}</span>'.format(display)
                rows.append(
                    '<tr><td>{0}</td><td>{1}</td><td>{2}</td></tr>'.format(
                        name_html, self._human(size), action))

        self._render_listing(url_path, rows, self._can("write"))
        return None

    def _render_listing(self, url_path, rows, show_upload, note=""):
        bar_style = "" if show_upload else "display:none"
        body = (self._PAGE
                .replace("__PATH__", self._esc(url_path))
                .replace("__NOTE__", self._esc(note))
                .replace("__BAR__", bar_style)
                .replace("__ROWS__", "\n".join(rows))).encode("utf-8")
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        _ = self.wfile.write(body)

    _PAGE = """<!DOCTYPE html>
<html lang="zh-CN"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>小思 NAS 3（第三代NAS）· 文件服务</title>
<style>
 :root{color-scheme:light;--bg:#f3f3f3;--panel:#ffffff;--line:#e5e5e5;
       --text:#1b1b1b;--muted:#5d5d5d;--primary:#0067c0;--primary-hover:#005a9e;
       --danger:#c42b1c;--danger-hover:#a42618;--success:#107c10}
 body{font-family:"Microsoft YaHei UI","Microsoft YaHei",system-ui,sans-serif;
      background:var(--bg);
      color:var(--text);margin:0;padding:clamp(16px,4vw,32px)}
 h2{margin:0 0 4px;font-size:20px}
 .hint{color:var(--muted);font-size:13px;margin-bottom:18px;word-break:break-all}
 .bar{display:flex;flex-wrap:wrap;gap:10px;align-items:center;
      margin-bottom:18px;padding:14px;border:1px solid var(--line);
      border-radius:12px;background:var(--panel);box-shadow:0 4px 16px rgba(0,0,0,.06)}
 .file-picker,button{display:inline-flex;align-items:center;justify-content:center;gap:6px;
        min-height:36px;box-sizing:border-box;cursor:pointer;border:1px solid transparent;border-radius:8px;
        padding:8px 16px;font:inherit;font-size:13px;line-height:1;background:var(--primary);
        color:#fff;transition:background .18s ease,transform .18s ease,box-shadow .18s ease,
        opacity .18s ease}
 .file-picker:hover,button:hover{background:var(--primary-hover)}
 .file-picker:active,button:active{transform:translateY(1px)}
 .file-picker:focus-visible,button:focus-visible{outline:2px solid #0067c0;outline-offset:2px}
 button.danger{background:var(--danger)}
 button.danger:hover{background:var(--danger-hover)}
 button:disabled{cursor:not-allowed;opacity:.55;transform:none;box-shadow:none}
 #picker{position:absolute;width:1px;height:1px;opacity:0;pointer-events:none}
 #selected{max-width:min(42vw,320px);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
 .progress{flex:1 1 180px;min-width:180px;height:8px;overflow:hidden;border-radius:999px;
        background:#e5e5e5}
 .progress[hidden]{display:none}
 .progress>span{display:block;width:0;height:100%;border-radius:inherit;background:var(--success);
        transition:width .15s ease}
 table{width:100%;border-collapse:collapse;font-size:14px;background:var(--panel);
       border:1px solid var(--line);border-radius:12px;overflow:hidden}
 th,td{text-align:left;padding:10px 12px;border-bottom:1px solid var(--line)}
 th{color:var(--muted);font-weight:600;font-size:12px;background:#f8f8f8}
 a{color:var(--primary);text-decoration:none}
 a:hover{text-decoration:underline}
 .msg{color:var(--success);font-size:13px;min-height:18px}
 @media (max-width:560px){.bar{align-items:stretch}.file-picker,button{flex:1 1 auto}
        #selected{max-width:45vw}.progress{flex-basis:100%}}
</style></head><body>
<h2>小思 NAS 3（第三代NAS）· 文件服务</h2>
<div class="hint">当前目录：__PATH__</div>
<div class="hint">__NOTE__</div>
<div class="bar" style="__BAR__">
  <label class="file-picker" for="picker">选择文件 <span id="selected">未选择文件</span></label>
  <input type="file" id="picker" multiple>
  <button id="upload-btn" onclick="upload()">上传到当前目录</button>
  <button id="mkdir-btn" onclick="mkdir()">新建目录</button>
  <div class="progress" id="progress-wrap" hidden aria-label="上传进度">
    <span id="progress-value"></span>
  </div>
  <span class="msg" id="msg"></span>
</div>
<table>
<thead><tr><th>名称</th><th>大小</th><th>操作</th></tr></thead>
<tbody>__ROWS__</tbody>
</table>
<script>
const base = location.pathname.endsWith('/') ? location.pathname : location.pathname + '/';
const picker = document.getElementById('picker');
const selected = document.getElementById('selected');
const msg = document.getElementById('msg');
const uploadButton = document.getElementById('upload-btn');
const mkdirButton = document.getElementById('mkdir-btn');
const progressWrap = document.getElementById('progress-wrap');
const progressValue = document.getElementById('progress-value');

picker.addEventListener('change', () => {
  const files = [...picker.files];
  selected.textContent = files.length
    ? `${files.length} 个文件${files.length === 1 ? '：' + files[0].name : ''}`
    : '未选择文件';
  selected.title = files.length === 1 ? files[0].name : '';
});

function setProgress(value){
  progressValue.style.width = `${Math.max(0, Math.min(100, value))}%`;
}

function uploadFile(file, onProgress){
  return new Promise((resolve, reject) => {
    const request = new XMLHttpRequest();
    request.open('PUT', base + encodeURIComponent(file.name));
    request.upload.onprogress = event => {
      if(event.lengthComputable) onProgress(event.loaded, event.total);
    };
    request.onload = () => request.status >= 200 && request.status < 300
      ? resolve() : reject(new Error(String(request.status)));
    request.onerror = () => reject(new Error('network'));
    request.send(file);
  });
}

async function upload(){
  const files = [...picker.files];
  if(!files.length){ msg.textContent = '请先选择文件'; return; }
  const totalBytes = files.reduce((sum, file) => sum + file.size, 0);
  let completedBytes = 0;
  uploadButton.disabled = true;
  mkdirButton.disabled = true;
  progressWrap.hidden = false;
  setProgress(0);
  for(const file of files){
    msg.textContent = '上传中：' + file.name;
    try{
      await uploadFile(file, (loaded) => {
        const percent = totalBytes ? (completedBytes + loaded) / totalBytes * 100 : 100;
        setProgress(percent);
      });
      completedBytes += file.size;
    }catch(err){
      msg.textContent = '失败：' + file.name;
      uploadButton.disabled = false;
      mkdirButton.disabled = false;
      return;
    }
  }
  setProgress(100);
  msg.textContent = files.length === 1 ? '上传完成' : `已上传 ${files.length} 个文件`;
  uploadButton.disabled = false;
  mkdirButton.disabled = false;
  setTimeout(()=>location.reload(), 400);
}
async function mkdir(){
  const name = prompt('请输入新建目录名称');
  if(!name) return;
  try{
    const res = await fetch(base + encodeURIComponent(name), {method:'MKCOL'});
    if(res.ok){ location.reload(); }
    else{ alert('新建目录失败（' + res.status + '）'); }
  }catch(err){ alert('新建目录失败'); }
}
async function del(el){
  const name = el.dataset.name;
  if(!confirm('确定删除 ' + name + ' ？')) return;
  try{
    const res = await fetch(base + encodeURIComponent(name), {method:'DELETE'});
    if(!res.ok) alert('删除失败（' + res.status + '）');
  }catch(err){ alert('删除失败'); }
  location.reload();
}
</script>
</body></html>"""

    @staticmethod
    def _esc(text):
        return (text.replace("&", "&amp;").replace("<", "&lt;")
                    .replace(">", "&gt;").replace('"', "&quot;"))

    @staticmethod
    def _human(size):
        value = float(size)
        for unit in ("B", "KB", "MB", "GB"):
            if value < 1024:
                return f"{int(value)} B" if unit == "B" else f"{value:.1f} {unit}"
            value /= 1024.0
        return f"{value:.1f} TB"


# ====================== 命令行入口 ======================

def _print_banner():
    print("=" * 50)
    print(f"  {PRODUCT}")
    print(f"  Version {VERSION} · 第三代 NAS 独立服务端")
    print("=" * 50)


def _run_forever(engine):
    try:
        while True:
            time.sleep(1.0)
    except KeyboardInterrupt:
        print()
        engine.log("收到退出信号，正在停止全部服务…")
    finally:
        engine.stop_all()


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="小思超级多版本NAS 3（第三代NAS）独立服务端")
    parser.add_argument("--config", default=None, help="配置文件路径")
    parser.add_argument("--host", default=None, help="监听地址")
    parser.add_argument("--http-port", type=int, default=None, help="HTTP 端口")
    parser.add_argument("--https-port", type=int, default=None, help="HTTPS 端口")
    parser.add_argument("--ftp-port", type=int, default=None, help="FTP 端口")
    parser.add_argument("--p2p-port", type=int, default=None, help="P2P 组网端口")
    parser.add_argument("--dir", dest="root_dir", default=None,
                        help="HTTP/HTTPS/FTP 共享目录")
    parser.add_argument("--no-http", action="store_true", help="不启动 HTTP")
    parser.add_argument("--no-https", action="store_true", help="不启动 HTTPS")
    parser.add_argument("--no-ftp", action="store_true", help="不启动 FTP")
    parser.add_argument("--no-p2p", action="store_true", help="不启动 P2P 组网")
    parser.add_argument("--p2p-connect", default=None,
                        help="连接对端组网，格式 IP:端口，完成后退出")
    parser.add_argument("--list-users", action="store_true",
                        help="列出账号后退出")
    parser.add_argument("--add-user", nargs=3, metavar=("USER", "PWD", "PERM"),
                        help="添加或更新账号后退出，PERM 为 rw/ro/wo/vo")
    parser.add_argument("--del-user", metavar="USER", default=None,
                        help="删除账号后退出")
    args = parser.parse_args(argv)

    engine = NAS3Engine(args.config)

    if args.list_users:
        for item in engine.accounts:
            print(f"{item['user']}  {PERM_LABELS.get(item['perm'], item['perm'])}")
        return 0
    if args.add_user:
        ok, message = engine.add_account(*args.add_user)
        print(message)
        return 0 if ok else 1
    if args.del_user:
        ok, message = engine.delete_account(args.del_user)
        print(message)
        return 0 if ok else 1

    if args.host:
        engine.config["server"]["host"] = args.host
    if args.http_port:
        engine.config["server"]["http_port"] = args.http_port
    if args.https_port:
        engine.config["server"]["https_port"] = args.https_port
    if args.ftp_port:
        engine.config["server"]["ftp_port"] = args.ftp_port
    if args.p2p_port:
        engine.config["server"]["p2p_port"] = args.p2p_port
    if args.root_dir:
        root = os.path.abspath(args.root_dir)
        engine.config["storage"]["web_dir"] = root
        engine.config["storage"]["ftp_dir"] = root

    if args.p2p_connect:
        target, _, port_text = args.p2p_connect.partition(":")
        if not target or not port_text.isdigit():
            print("格式应为 IP:端口，例如 192.168.1.10:20250")
            return 2
        return 0 if engine.connect_p2p(target, int(port_text)) else 1

    _print_banner()
    server_cfg = engine.server_config()
    features = engine.features()
    host = server_cfg.get("host", "0.0.0.0")
    engine.log(f"配置文件: {engine.config_path}")
    engine.log(f"监听地址: {host} · 账号数: {len(engine.accounts)}")

    if features.get("http", True) and not args.no_http:
        engine.start_http(host, server_cfg.get("http_port", 8080))
    if features.get("https", True) and not args.no_https:
        engine.start_https(host, server_cfg.get("https_port", 4433))
    if features.get("ftp", True) and not args.no_ftp:
        engine.start_ftp(host, server_cfg.get("ftp_port", 2121))
    if features.get("p2p", False) and not args.no_p2p:
        engine.start_p2p(host, server_cfg.get("p2p_port", 20250))

    engine.log("服务已就绪，按 Ctrl+C 停止")
    _run_forever(engine)
    return 0


if __name__ == "__main__":
    sys.exit(main())

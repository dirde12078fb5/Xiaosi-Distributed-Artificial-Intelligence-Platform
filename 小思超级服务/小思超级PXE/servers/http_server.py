#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
HTTP服务器模块
"""

import socket
import threading
import os
import logging
import html as html_module
from pathlib import Path
import mimetypes
import urllib.parse

logger = logging.getLogger('SuperPXE.HTTP')

class HTTPRequest:
    def __init__(self, raw_data):
        self.raw_data = raw_data
        self.method = None
        self.path = None
        self.protocol = None
        self.headers = {}
        self.body = b''
        self.parse()
    
    def parse(self):
        try:
            text = self.raw_data.decode('utf-8', errors='ignore')
            lines = text.split('\r\n')
            
            if len(lines) > 0 and lines[0]:
                parts = lines[0].split(' ')
                if len(parts) >= 3:
                    self.method = parts[0]
                    self.path = urllib.parse.unquote(parts[1])
                    self.protocol = parts[2]
            
            i = 1
            while i < len(lines) and lines[i]:
                line = lines[i]
                if ':' in line:
                    key, value = line.split(':', 1)
                    self.headers[key.strip()] = value.strip()
                i += 1
        except Exception as e:
            logger.error(f"解析HTTP请求时出错: {e}")

class HTTPResponse:
    def __init__(self):
        self.status_code = 200
        self.status_text = 'OK'
        self.headers = {}
        self.body = b''
        self.file_handle = None
    
    def set_content_type(self, filename):
        mime_type, _ = mimetypes.guess_type(filename)
        if mime_type:
            self.headers['Content-Type'] = mime_type
        else:
            self.headers['Content-Type'] = 'application/octet-stream'
    
    def to_bytes(self):
        if not any(key.lower() == 'connection' for key in self.headers):
            self.headers['Connection'] = 'close'
        self.headers.setdefault('X-Content-Type-Options', 'nosniff')
        response = f'HTTP/1.1 {self.status_code} {self.status_text}\r\n'
        for key, value in self.headers.items():
            response += f'{key}: {value}\r\n'
        response += '\r\n'
        return response.encode('utf-8') + self.body

class HTTPSession:
    def __init__(self, server, client_socket, addr, root_dir):
        self.server = server
        self.client_socket = client_socket
        self.addr = addr
        self.root_dir = Path(root_dir).resolve()
    
    def handle_request(self):
        try:
            self.client_socket.settimeout(10.0)
            raw_data = bytearray()
            header_end = b'\r\n\r\n'
            while header_end not in raw_data and len(raw_data) <= 65536:
                chunk = self.client_socket.recv(min(4096, 65537 - len(raw_data)))
                if not chunk:
                    break
                raw_data.extend(chunk)

            if len(raw_data) > 65536:
                response = HTTPResponse()
                response.status_code = 431
                response.status_text = 'Request Header Fields Too Large'
                response.headers['Content-Type'] = 'text/plain; charset=utf-8'
                response.body = b'Request headers too large'
                self.client_socket.sendall(response.to_bytes())
                return
            if not raw_data:
                return
            
            request = HTTPRequest(raw_data)
            if not request.method or not request.path:
                response = HTTPResponse()
                response.status_code = 400
                response.status_text = 'Bad Request'
                response.headers['Content-Type'] = 'text/plain; charset=utf-8'
                response.body = b'Bad Request'
                self.client_socket.sendall(response.to_bytes())
                return
            response = self.process_request(request)
            self.client_socket.sendall(response.to_bytes())
            if response.file_handle is not None:
                with response.file_handle as source:
                    while True:
                        chunk = source.read(1024 * 1024)
                        if not chunk:
                            break
                        self.client_socket.sendall(chunk)
        except socket.timeout:
            logger.warning(f"客户端连接超时: {self.addr}")
        except Exception as e:
            logger.error(f"处理HTTP请求时出错: {e}")
        finally:
            if 'response' in locals() and response.file_handle is not None:
                try:
                    response.file_handle.close()
                except OSError:
                    pass
            try:
                self.client_socket.close()
            except:
                pass
    
    def process_request(self, request):
        response = HTTPResponse()
        
        if request.method == 'GET':
            self.handle_get(request, response)
        else:
            response.status_code = 405
            response.status_text = 'Method Not Allowed'
            response.headers['Content-Type'] = 'text/plain'
            response.body = b'Method Not Allowed'
        
        return response
    
    def handle_get(self, request, response):
        file_path = self._resolve_file(request.path)
        if file_path is None:
            response.status_code = 403
            response.status_text = 'Forbidden'
            response.headers['Content-Type'] = 'text/plain; charset=utf-8'
            response.body = b'403 Forbidden'
            return
        
        if not file_path.exists():
            response.status_code = 404
            response.status_text = 'Not Found'
            response.headers['Content-Type'] = 'text/plain'
            response.body = b'404 Not Found'
            logger.warning(f"文件不存在: {request.path}")
            return
        
        if file_path.is_dir():
            index_path = file_path / 'index.html'
            if index_path.exists():
                file_path = index_path
            else:
                self.generate_directory_listing(file_path, request.path, response)
                return
        
        try:
            response.file_handle = open(file_path, 'rb')
            response.set_content_type(str(file_path))
            response.headers['Content-Length'] = str(
                os.fstat(response.file_handle.fileno()).st_size
            )
            logger.info(f"发送文件: {request.path}")
        except Exception as e:
            if response.file_handle is not None:
                response.file_handle.close()
                response.file_handle = None
            response.status_code = 500
            response.status_text = 'Internal Server Error'
            response.headers['Content-Type'] = 'text/plain'
            response.body = b'Internal Server Error'
            logger.error(f"读取文件时出错: {e}")
    
    def generate_directory_listing(self, dir_path, request_path, response):
        display_path = html_module.escape(request_path, quote=True)
        document = '''<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>目录列表 - {path}</title>
    <style>
        body {{ font-family: "Microsoft YaHei UI", "Microsoft YaHei", sans-serif;
               color: #1b1b1b; background: #f3f3f3; margin: 0; padding: 32px; }}
        h1 {{ font-size: 22px; font-weight: 600; margin: 0 0 18px; }}
        table {{ border-collapse: separate; border-spacing: 0; width: 100%;
                background: #fff; border: 1px solid #e5e5e5; border-radius: 12px;
                overflow: hidden; }}
        th, td {{ border-bottom: 1px solid #e5e5e5; padding: 12px 14px; text-align: left; }}
        th {{ background-color: #f8f8f8; color: #5d5d5d; font-weight: 600; }}
        a {{ color: #0067c0; text-decoration: none; }}
        a:hover {{ text-decoration: underline; }}
    </style>
</head>
<body>
    <h1>目录列表: {path}</h1>
    <table>
        <tr>
            <th>名称</th>
            <th>类型</th>
            <th>大小</th>
        </tr>
'''.format(path=display_path)
        
        current_path = urllib.parse.urlsplit(request_path).path
        if current_path != '/':
            parent_path = os.path.dirname(current_path.rstrip('/')) or '/'
            parent_href = html_module.escape(urllib.parse.quote(parent_path, safe='/'), quote=True)
            document += f'''
        <tr>
            <td><a href="{parent_href}">..</a></td>
            <td>目录</td>
            <td>-</td>
        </tr>
'''
        
        try:
            items = sorted(dir_path.iterdir(), key=lambda x: (not x.is_dir(), x.name))
            
            for item in items:
                try:
                    item.resolve().relative_to(self.root_dir)
                except ValueError:
                    continue
                item_path = current_path.rstrip('/') + '/' + urllib.parse.quote(item.name, safe='')
                if item.is_dir():
                    size = '-'
                    item_type = '目录'
                    link = item_path + '/'
                else:
                    size = str(item.stat().st_size)
                    item_type = '文件'
                    link = item_path
                safe_link = html_module.escape(link, quote=True)
                safe_name = html_module.escape(item.name, quote=True)
                
                document += f'''
        <tr>
            <td><a href="{safe_link}">{safe_name}</a></td>
            <td>{item_type}</td>
            <td>{size}</td>
        </tr>
'''
        except Exception as e:
            logger.error(f"生成目录列表时出错: {e}")
        
        document += '''
    </table>
</body>
</html>
'''
        
        response.body = document.encode('utf-8')
        response.headers['Content-Type'] = 'text/html; charset=utf-8'
        response.headers['Content-Length'] = str(len(response.body))

    def _resolve_file(self, request_path):
        """Resolve a URL within the configured root, including symlinks."""
        decoded = urllib.parse.unquote(urllib.parse.urlsplit(request_path).path)
        if '\x00' in decoded:
            return None
        candidate = (self.root_dir / decoded.lstrip('/\\')).resolve()
        try:
            candidate.relative_to(self.root_dir)
        except ValueError:
            return None
        return candidate

class HTTPServer:
    def __init__(self, config):
        self.config = config
        self.interface = config['interface']
        self.port = config['port']
        self.root_dir = Path(config['root_dir']).resolve()
        self.running = False
        self.socket = None
        self.thread = None
    
    def _server_loop(self, server_socket):
        while self.running:
            try:
                server_socket.settimeout(1.0)
                try:
                    client_socket, addr = server_socket.accept()
                    logger.info(f"接受连接: {addr}")
                    
                    session = HTTPSession(self, client_socket, addr, self.root_dir)
                    client_thread = threading.Thread(
                        target=session.handle_request,
                        daemon=True
                    )
                    client_thread.start()
                except socket.timeout:
                    pass
            except Exception as e:
                if self.running:
                    logger.error(f"HTTP服务器错误: {e}")
    
    def start(self):
        if self.running:
            logger.warning("HTTP服务器已在运行")
            return
        server_socket = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        try:
            server_socket.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            server_socket.bind((self.interface, self.port))
            server_socket.listen(128)
        except Exception:
            server_socket.close()
            raise

        self.socket = server_socket
        self.running = True
        self.thread = threading.Thread(
            target=self._server_loop, args=(server_socket,),
            daemon=True, name="PXE-HTTP-Server",
        )
        try:
            self.thread.start()
        except Exception:
            self.running = False
            self.socket = None
            server_socket.close()
            raise
        logger.info(f"HTTP服务器监听 {self.interface}:{self.port}, 根目录: {self.root_dir}")
    
    def stop(self):
        self.running = False
        server_socket = self.socket
        self.socket = None
        if server_socket:
            server_socket.close()
        if self.thread and self.thread is not threading.current_thread():
            self.thread.join(timeout=2)
        self.thread = None
        logger.info("HTTP服务器已停止")

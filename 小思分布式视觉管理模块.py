"""小思分布式视觉管理模块 —— 视频捕获与录制系统。

功能概览：
    * 摄像头 / 视频文件捕获预览
    * 视频录制（AVI / MP4），录制中显示 REC 指示
    * 实时 FPS 监控与状态栏提示

画面刷新固定在主线程执行，视频读取在后台线程完成，界面不卡顿；
界面支持中文 / English 实时切换。
"""

from __future__ import annotations

import os
import threading
import time
import tkinter as tk
from tkinter import filedialog, messagebox

import cv2
from PIL import Image, ImageTk

from 小思界面公共 import THEME, I18n, enable_dpi_awareness, ui_call

APP_TITLE = "视频录制系统"
APP_SUBTITLE = "小思分布式视觉管理模块"

FONT_UI = "Microsoft YaHei UI"

TRANSLATIONS: dict[str, dict[str, str]] = {
    "zh": {
        "app_title": "视频录制系统",
        "app_subtitle": "小思分布式视觉管理模块",
        "label_status": "状态: {status}",
        "status_ready": "就绪",
        "status_capturing": "正在捕获视频...",
        "status_capture_stopped": "已停止捕获",
        "status_recording": "正在录制: {name}",
        "status_record_stopped": "已停止录制",
        "status_no_frame": "无法获取视频帧",
        "section_device": " 设备控制 ",
        "label_camera": "摄像头:",
        "btn_browse_file": "浏览文件",
        "btn_start_capture": "开始捕获",
        "btn_stop_capture": "停止捕获",
        "section_record": " 录制控制 ",
        "label_output": "输出文件:",
        "btn_browse": "浏览",
        "btn_start_record": "开始录制",
        "btn_stop_record": "停止录制",
        "title_error": "错误",
        "title_info": "提示",
        "title_exit": "退出",
        "msg_invalid_source": "请指定有效的摄像头ID或视频文件",
        "msg_open_failed": "无法打开视频设备或文件",
        "msg_capture_error": "启动捕获时出错: {err}",
        "msg_capture_first": "请先开始视频捕获",
        "msg_record_error": "开始录制时出错: {err}",
        "filetype_video": "视频文件",
        "filetype_avi": "AVI文件",
        "filetype_mp4": "MP4文件",
        "confirm_exit_msg": "确定要退出 {app} 吗？",
    },
    "en": {
        "app_title": "Video Recording System",
        "app_subtitle": "Xiao Si Distributed AI Vision Module",
        "label_status": "Status: {status}",
        "status_ready": "Ready",
        "status_capturing": "Capturing video...",
        "status_capture_stopped": "Capture stopped",
        "status_recording": "Recording: {name}",
        "status_record_stopped": "Recording stopped",
        "status_no_frame": "Unable to read video frame",
        "section_device": " Device control ",
        "label_camera": "Camera:",
        "btn_browse_file": "Browse file",
        "btn_start_capture": "Start capture",
        "btn_stop_capture": "Stop capture",
        "section_record": " Recording ",
        "label_output": "Output file:",
        "btn_browse": "Browse",
        "btn_start_record": "Start recording",
        "btn_stop_record": "Stop recording",
        "title_error": "Error",
        "title_info": "Info",
        "title_exit": "Exit",
        "msg_invalid_source": "Specify a valid camera ID or video file",
        "msg_open_failed": "Unable to open the video device or file",
        "msg_capture_error": "Error starting capture: {err}",
        "msg_capture_first": "Start video capture first",
        "msg_record_error": "Error starting recording: {err}",
        "filetype_video": "Video files",
        "filetype_avi": "AVI files",
        "filetype_mp4": "MP4 files",
        "confirm_exit_msg": "Exit {app}?",
    },
}


class MotionCaptureGUI:
    def __init__(self, root: tk.Tk, i18n: I18n | None = None):
        enable_dpi_awareness()
        self.root = root
        self.i18n = i18n or I18n(TRANSLATIONS)
        self.root.title(self.tr("app_title"))
        self.root.geometry("1280x820")
        self.root.minsize(1024, 640)
        self.root.configure(bg=THEME["bg"])

        icon_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "xiaosi.ico")
        if os.path.exists(icon_path):
            try:
                self.root.iconbitmap(icon_path)
            except Exception:
                pass

        self.default_font = (FONT_UI, 10)
        self.title_font = (FONT_UI, 18, "bold")
        self.subtitle_font = (FONT_UI, 12, "bold")

        # 运行时状态
        self.cap = None
        self.capture_thread: threading.Thread | None = None
        self.is_capturing = False
        self.is_recording = False
        self.frame_count = 0
        self.fps_epoch = time.time()
        self.fps = 0.0
        self.recorder = None
        self.output_path = ""
        self.latest_frame = None
        self._io_lock = threading.Lock()
        self._refresh_job: str | None = None
        self._closing = False

        # 状态栏文案（保存 key 与参数以便切换语言时刷新）
        self._status_key = "status_ready"
        self._status_params: dict[str, object] = {}
        self.status_text = tk.StringVar(value=self.tr("status_ready"))

        self.create_widgets()
        self.i18n.on_change(self._on_lang_changed)
        self.root.protocol("WM_DELETE_WINDOW", self.on_closing)

    def tr(self, key: str, **params) -> str:
        return self.i18n.t(key, **params)

    def _set_status(self, key: str, **params) -> None:
        self._status_key = key
        self._status_params = params
        self.status_text.set(self.tr(key, **params))

    def _refresh_status_labels(self) -> None:
        status = self.status_text.get()
        self.status_label.config(text=self.tr("label_status", status=status))

    def _on_lang_changed(self) -> None:
        try:
            self.root.title(self.tr("app_title"))
            self._refresh_status_labels()
        except tk.TclError:
            pass

    def create_widgets(self):
        """创建GUI组件"""
        # 顶部标题栏
        title_frame = tk.Frame(self.root, bg=THEME["bg"], height=56)
        title_frame.pack(fill="x")
        title_label = tk.Label(title_frame, font=self.title_font,
                               fg=THEME["primary"], bg=THEME["bg"])
        self.i18n.bind(title_label, "app_title")
        title_label.pack(side="left", padx=24, pady=12)
        subtitle_label = tk.Label(title_frame, font=self.default_font,
                                  fg=THEME["muted"], bg=THEME["bg"])
        self.i18n.bind(subtitle_label, "app_subtitle")
        subtitle_label.pack(side="left", pady=16)
        self.i18n.make_switch_button(
            title_frame, bg=THEME["card"], fg=THEME["text"],
            activebackground="#514035", activeforeground="white",
            font=(FONT_UI, 9), padx=10, pady=3,
        ).pack(side="right", padx=24, pady=14)

        # 主内容区域
        main_frame = tk.Frame(self.root, bg=THEME["bg"])
        main_frame.pack(fill="both", expand=True, padx=12, pady=12)

        # 左侧视频区域
        left_frame = tk.Frame(main_frame, bg=THEME["card"], width=800, height=600)
        left_frame.pack(side="left", fill="both", expand=True, padx=6, pady=6)

        self.video_frame = tk.Label(left_frame, bg="black")
        self.video_frame.pack(fill="both", expand=True, padx=10, pady=10)

        info_frame = tk.Frame(left_frame, bg=THEME["card"])
        info_frame.pack(fill="x", padx=10, pady=(0, 10))

        self.fps_label = tk.Label(info_frame, text="FPS: 0", font=self.default_font,
                                  bg=THEME["card"], fg=THEME["muted"])
        self.fps_label.pack(side="left", padx=10)

        self.status_label = tk.Label(info_frame, font=self.default_font,
                                     bg=THEME["card"], fg=THEME["muted"])
        self.status_label.pack(side="left", padx=10)
        self._refresh_status_labels()

        self.rec_indicator = tk.Label(info_frame, text="", font=(FONT_UI, 10, "bold"),
                                      bg=THEME["card"], fg=THEME["danger"])
        self.rec_indicator.pack(side="right", padx=10)

        # 右侧控制面板
        right_frame = tk.Frame(main_frame, bg=THEME["card"], width=350, height=600)
        right_frame.pack(side="right", fill="both", padx=6, pady=6)

        # 设备控制
        device_frame = tk.LabelFrame(right_frame, font=self.subtitle_font,
                                     bg=THEME["card"], fg=THEME["primary"], padx=10, pady=10)
        self.i18n.bind(device_frame, "section_device")
        device_frame.pack(fill="x", padx=10, pady=10)

        self.camera_var = tk.StringVar(value="0")
        self.device_path = tk.StringVar(value="")
        self.camera_var.trace_add("write", self._on_camera_changed)

        camera_label = tk.Label(device_frame, font=self.default_font,
                                bg=THEME["card"], fg=THEME["text"])
        self.i18n.bind(camera_label, "label_camera")
        camera_label.grid(row=0, column=0, sticky="w", pady=5)

        tk.Entry(
            device_frame, textvariable=self.camera_var, width=5,
            font=self.default_font, bg="#201d1b", fg=THEME["text"],
            insertbackground=THEME["text"], relief="flat",
        ).grid(row=0, column=1, sticky="w", pady=5)

        browse_btn = tk.Button(device_frame, command=self.browse_file, font=self.default_font,
                               bg=THEME["primary"], fg=THEME["bg"],
                               activebackground=THEME["primary_dark"],
                               activeforeground=THEME["bg"], relief="flat", cursor="hand2")
        self.i18n.bind(browse_btn, "btn_browse_file")
        browse_btn.grid(row=0, column=2, sticky="w", padx=5, pady=5)

        tk.Label(device_frame, textvariable=self.device_path, font=self.default_font,
                 bg=THEME["card"], fg=THEME["muted"], wraplength=250
                 ).grid(row=1, column=0, columnspan=3, sticky="w", pady=5)

        self.start_capture_btn = tk.Button(device_frame, command=self.start_capture,
                                           font=self.default_font, bg=THEME["success"],
                                           fg=THEME["bg"],
                                           activebackground=THEME["success_dark"],
                                           activeforeground=THEME["text"],
                                           relief="flat", cursor="hand2")
        self.i18n.bind(self.start_capture_btn, "btn_start_capture")
        self.start_capture_btn.grid(row=2, column=0, pady=10)

        self.stop_capture_btn = tk.Button(device_frame, command=self.stop_capture,
                                          font=self.default_font, bg=THEME["danger"],
                                          fg=THEME["bg"],
                                          activebackground=THEME["danger_dark"],
                                          activeforeground=THEME["text"],
                                          relief="flat", cursor="hand2",
                                          state=tk.DISABLED)
        self.i18n.bind(self.stop_capture_btn, "btn_stop_capture")
        self.stop_capture_btn.grid(row=2, column=1, padx=5, pady=10)

        # 录制控制
        record_frame = tk.LabelFrame(right_frame, font=self.subtitle_font,
                                     bg=THEME["card"], fg=THEME["primary"], padx=10, pady=10)
        self.i18n.bind(record_frame, "section_record")
        record_frame.pack(fill="x", padx=10, pady=10)

        self.output_path_var = tk.StringVar(value="output.avi")
        output_label = tk.Label(record_frame, font=self.default_font,
                                bg=THEME["card"], fg=THEME["text"])
        self.i18n.bind(output_label, "label_output")
        output_label.grid(row=0, column=0, sticky="w", pady=5)

        tk.Entry(
            record_frame, textvariable=self.output_path_var, width=15,
            font=self.default_font, bg="#201d1b", fg=THEME["text"],
            insertbackground=THEME["text"], relief="flat",
        ).grid(row=0, column=1, sticky="w", pady=5)

        browse_out_btn = tk.Button(record_frame, command=self.browse_output, font=self.default_font,
                                   bg=THEME["primary"], fg=THEME["bg"],
                                   activebackground=THEME["primary_dark"],
                                   activeforeground=THEME["bg"],
                                   relief="flat", cursor="hand2")
        self.i18n.bind(browse_out_btn, "btn_browse")
        browse_out_btn.grid(row=0, column=2, sticky="w", padx=5, pady=5)

        self.start_record_btn = tk.Button(record_frame, command=self.start_recording,
                                          font=self.default_font, bg=THEME["warning"],
                                          fg=THEME["bg"],
                                          activebackground=THEME["warning_dark"],
                                          activeforeground=THEME["bg"],
                                          relief="flat", cursor="hand2")
        self.i18n.bind(self.start_record_btn, "btn_start_record")
        self.start_record_btn.grid(row=1, column=0, pady=10)

        self.stop_record_btn = tk.Button(record_frame, command=self.stop_recording,
                                         font=self.default_font, bg=THEME["danger"],
                                         fg=THEME["bg"],
                                         activebackground=THEME["danger_dark"],
                                         activeforeground=THEME["text"],
                                         relief="flat", cursor="hand2",
                                         state=tk.DISABLED)
        self.i18n.bind(self.stop_record_btn, "btn_stop_record")
        self.stop_record_btn.grid(row=1, column=1, padx=5, pady=10)

        # 底部状态栏
        status_frame = tk.Frame(self.root, bg=THEME["card"], height=30)
        status_frame.pack(fill="x", side="bottom")

        tk.Label(status_frame, textvariable=self.status_text, font=self.default_font,
                 fg=THEME["muted"], bg=THEME["card"], anchor="w").pack(
                     fill="both", padx=10, pady=5)

    def _on_camera_changed(self, *_args) -> None:
        """输入摄像头 ID 时清空已选视频文件，避免打开来源歧义。"""
        if self.camera_var.get().strip():
            self.device_path.set("")

    def browse_file(self):
        """浏览视频文件"""
        file_path = filedialog.askopenfilename(
            filetypes=[(self.tr("filetype_video"), "*.mp4;*.avi;*.mov;*.mkv")])
        if file_path:
            self.device_path.set(file_path)
            self.camera_var.set("")

    def browse_output(self):
        """浏览输出文件位置"""
        file_path = filedialog.asksaveasfilename(
            defaultextension=".avi",
            filetypes=[(self.tr("filetype_avi"), "*.avi"), (self.tr("filetype_mp4"), "*.mp4")],
        )
        if file_path:
            self.output_path_var.set(file_path)

    def start_capture(self):
        """开始捕捉视频"""
        if self.is_capturing:
            return

        camera_id = self.camera_var.get().strip()
        device_path = self.device_path.get().strip()

        try:
            if device_path:
                cap = cv2.VideoCapture(device_path)
            elif camera_id.isdigit():
                cap = cv2.VideoCapture(int(camera_id))
            else:
                messagebox.showerror(self.tr("title_error"), self.tr("msg_invalid_source"))
                return

            if not cap.isOpened():
                cap.release()
                messagebox.showerror(self.tr("title_error"), self.tr("msg_open_failed"))
                return

            self.cap = cap
            self.is_capturing = True
            self.frame_count = 0
            self.fps = 0.0
            self.fps_epoch = time.time()
            self.latest_frame = None

            self.start_capture_btn.config(state=tk.DISABLED)
            self.stop_capture_btn.config(state=tk.NORMAL)

            self.capture_thread = threading.Thread(target=self.capture_loop, daemon=True)
            self.capture_thread.start()
            self._schedule_refresh()
            self._set_status("status_capturing")

        except Exception as exc:
            messagebox.showerror(
                self.tr("title_error"), self.tr("msg_capture_error", err=exc))
            self.is_capturing = False

    def stop_capture(self):
        """停止捕捉视频"""
        if not self.is_capturing and self.cap is None:
            return
        self.is_capturing = False
        if self.is_recording:
            self.stop_recording()

        # 先等读取线程退出，再释放句柄，避免读取与释放竞争
        thread = self.capture_thread
        if thread is not None and thread.is_alive():
            thread.join(timeout=1.0)
        self.capture_thread = None

        if self.cap is not None:
            try:
                self.cap.release()
            except Exception:
                pass
            self.cap = None

        if self._refresh_job is not None:
            try:
                self.root.after_cancel(self._refresh_job)
            except Exception:
                pass
            self._refresh_job = None

        self.start_capture_btn.config(state=tk.NORMAL)
        self.stop_capture_btn.config(state=tk.DISABLED)
        try:
            self.video_frame.config(image="")
            self.video_frame.image = None
        except tk.TclError:
            pass
        self.fps = 0.0
        self.fps_label.config(text="FPS: 0")
        self._set_status("status_capture_stopped")

    def start_recording(self):
        """开始录制视频"""
        if not self.is_capturing or self.cap is None:
            messagebox.showinfo(self.tr("title_info"), self.tr("msg_capture_first"))
            return
        if self.is_recording:
            return

        try:
            output_path = self.output_path_var.get().strip() or "output.avi"
            fps = self.cap.get(cv2.CAP_PROP_FPS)
            if not fps or fps <= 0:
                fps = 30.0
            width = int(self.cap.get(cv2.CAP_PROP_FRAME_WIDTH))
            height = int(self.cap.get(cv2.CAP_PROP_FRAME_HEIGHT))

            fourcc = cv2.VideoWriter_fourcc(*"XVID")
            if output_path.lower().endswith(".mp4"):
                fourcc = cv2.VideoWriter_fourcc(*"mp4v")

            recorder = cv2.VideoWriter(output_path, fourcc, fps, (width, height))
            if not recorder.isOpened():
                recorder.release()
                raise RuntimeError("VideoWriter could not be opened")

            with self._io_lock:
                self.recorder = recorder
                self.is_recording = True
            self.output_path = output_path
            self.start_record_btn.config(state=tk.DISABLED)
            self.stop_record_btn.config(state=tk.NORMAL)
            self.rec_indicator.config(text="● REC")
            self._set_status("status_recording", name=os.path.basename(output_path))

        except Exception as exc:
            messagebox.showerror(
                self.tr("title_error"), self.tr("msg_record_error", err=exc))
            self.is_recording = False

    def stop_recording(self):
        """停止录制视频"""
        if not self.is_recording and self.recorder is None:
            return
        with self._io_lock:
            self.is_recording = False
            recorder = self.recorder
            self.recorder = None
        if recorder is not None:
            try:
                recorder.release()
            except Exception:
                pass

        self.start_record_btn.config(state=tk.NORMAL)
        self.stop_record_btn.config(state=tk.DISABLED)
        self.rec_indicator.config(text="")
        self._set_status("status_record_stopped")

    def capture_loop(self):
        """后台线程：持续读取视频帧，仅做数据处理，不直接操作界面。"""
        while self.is_capturing:
            cap = self.cap
            if cap is None:
                break
            try:
                ret, frame = cap.read()
            except Exception:
                ret, frame = False, None
            if not ret or frame is None:
                ui_call(self.root, self.on_capture_error)
                break

            now = time.time()
            self.frame_count += 1
            elapsed = now - self.fps_epoch
            if elapsed >= 0.5:
                self.fps = self.frame_count / elapsed
                self.frame_count = 0
                self.fps_epoch = now

            with self._io_lock:
                if self.is_recording and self.recorder is not None:
                    self.recorder.write(frame)

            self.latest_frame = frame

    def on_capture_error(self):
        """主线程处理视频流中断。"""
        if self._closing:
            return
        self._set_status("status_no_frame")
        self.stop_capture()

    def _schedule_refresh(self) -> None:
        if self._closing:
            return
        self._refresh_job = self.root.after(30, self.refresh_display)

    def refresh_display(self):
        """主线程定时刷新画面与 FPS 显示。"""
        self._refresh_job = None
        if not self.is_capturing:
            return

        frame = self.latest_frame
        if frame is not None:
            self.display_frame(frame)
            self.fps_label.config(text=f"FPS: {self.fps:.1f}")

        self._schedule_refresh()

    def display_frame(self, frame):
        """显示处理后的帧"""
        frame_height, frame_width = frame.shape[:2]
        display_width = self.video_frame.winfo_width()
        display_height = self.video_frame.winfo_height()

        if display_width > 1 and display_height > 1:
            ratio = min(display_width / frame_width, display_height / frame_height)
            new_width = max(1, int(frame_width * ratio))
            new_height = max(1, int(frame_height * ratio))
            if (new_width, new_height) != (frame_width, frame_height):
                frame = cv2.resize(frame, (new_width, new_height))

        rgb_frame = cv2.cvtColor(frame, cv2.COLOR_BGR2RGB)
        photo = ImageTk.PhotoImage(image=Image.fromarray(rgb_frame))

        self.video_frame.config(image=photo)
        self.video_frame.image = photo

    def update_status(self, message):
        """直接设置状态文案（保留兼容入口）。"""
        self.status_text.set(message)
        self.status_label.config(text=self.tr("label_status", status=message))

    def on_closing(self):
        if messagebox.askokcancel(
            self.tr("title_exit"),
            self.tr("confirm_exit_msg", app=self.tr("app_title")),
        ):
            self._closing = True
            try:
                self.stop_capture()
            finally:
                self.root.destroy()


if __name__ == "__main__":
    enable_dpi_awareness()
    root = tk.Tk()
    app = MotionCaptureGUI(root)
    root.mainloop()

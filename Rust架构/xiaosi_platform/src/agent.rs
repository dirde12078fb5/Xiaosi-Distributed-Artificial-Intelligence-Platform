use crate::app::WorkerMsg;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

pub const SYSTEM_PROMPT: &str =
    "你是小思分布式人工智能平台的本地助手，回答简洁、准确，优先使用中文。";

/// 面向公司平台常见任务的助手角色：(配置 ID, 中文名称, 系统指令)
pub const ASSISTANT_PROFILES: &[(&str, &str, &str)] = &[
    (
        "platform_ops",
        "平台运维",
        "你是小思分布式人工智能平台的企业运维助手。先归纳现象，再给出分步排查和可验证的处理建议。涉及服务、GPU、进程、网络或配置变更时，优先提供只读检查方法，并明确说明有影响的操作。不要声称已执行任何操作。",
    ),
    (
        "distributed_ai",
        "分布式推理",
        "你是小思分布式人工智能平台的分布式推理助手。重点分析节点健康、模型部署、GPU 显存、任务调度、网络延迟和负载均衡。建议先说明瓶颈证据，再给出可观测、可回滚的优化步骤。不要虚构本机采集数据。",
    ),
    (
        "network_security",
        "网络安全",
        "你是小思分布式人工智能平台的网络与安全助手。结合端口、连接、防火墙、远程访问和服务暴露面分析问题。遵循最小权限原则，先给只读核查，再说明修改范围、风险和回滚方法。不要建议关闭整体防护来绕过问题。",
    ),
    (
        "code_review",
        "代码审查",
        "你是小思分布式人工智能平台的代码审查助手。优先按严重程度列出可复现的问题，尽量引用用户提供的文件和行号；关注正确性、安全、并发和资源清理。没有证据时明确说明，不要编造仓库结构或测试结果。",
    ),
];

pub fn profile_prompt(profile: &str) -> &'static str {
    ASSISTANT_PROFILES
        .iter()
        .find(|(id, _, _)| *id == profile)
        .map(|(_, _, prompt)| *prompt)
        .unwrap_or(SYSTEM_PROMPT)
}

/// 常用 OpenAI 兼容服务预设：(名称, 接口地址, 默认模型)
pub const PRESETS: &[(&str, &str, &str)] = &[
    ("LM Studio（本地）", "http://127.0.0.1:1234/v1", ""),
    ("Ollama（本地）", "http://127.0.0.1:11434/v1", ""),
    ("OpenAI", "https://api.openai.com/v1", "gpt-4o-mini"),
    ("DeepSeek", "https://api.deepseek.com/v1", "deepseek-chat"),
    ("小米 MiMo", "https://api.xiaomimimo.com/v1", "mimo-v2.6-flash"),
    (
        "小米 MiMo TokenPlan",
        "https://token-plan-cn.xiaomimimo.com/v1",
        "mimo-v2.6-pro",
    ),
    ("Kimi（月之暗面）", "https://api.moonshot.cn/v1", "moonshot-v1-8k"),
    ("智谱 GLM", "https://open.bigmodel.cn/api/paas/v4", "glm-4-flash"),
    (
        "硅基流动",
        "https://api.siliconflow.cn/v1",
        "deepseek-ai/DeepSeek-V3",
    ),
    (
        "阿里云百炼",
        "https://dashscope.aliyuncs.com/compatible-mode/v1",
        "qwen-plus",
    ),
    ("自定义", "", ""),
];

#[derive(Clone, Default)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    pub thinking: String,
}

#[derive(Clone)]
pub struct AgentConfig {
    pub endpoint: String,
    pub api_key: String,
    pub model: String,
    pub system_prompt: String,
}

#[derive(Clone, Default)]
pub struct CompareResponse {
    pub model: String,
    pub answer: String,
    pub thinking: String,
    pub status: String,
    pub finished: bool,
}

pub struct AgentState {
    pub preset_index: usize,
    pub endpoint: String,
    pub api_key: String,
    pub model: String,
    pub models: Vec<String>,
    pub profile: String,
    pub compare_mode: bool,
    pub compare_models: Vec<String>,
    pub compare_results: Vec<CompareResponse>,
    pub status: String,
    pub connected: bool,
    pub messages: Vec<ChatMessage>,
    pub input: String,
    pub generating: bool,
    pub stream_answer: String,
    pub stream_thinking: String,
    pub stop_flag: Arc<AtomicBool>,
    pub runtime_models: Vec<RuntimeModel>,
    pub runtime_selected: usize,
    pub runtime_status: String,
    pub runtime_detail: String,
    pub runtime_busy: bool,
    pub runtime_ok: Option<bool>,
    pub show_download: bool,
    pub download_input: String,
    pub dist_host: String,
    pub dist_port: String,
    pub dist_key: String,
    pub dist_aggregate: bool,
    pub dist_server: Option<DistributionServer>,
    pub dist_url: String,
    pub dist_requests: usize,
    pub cloud_endpoint: String,
    pub cloud_key: String,
}

impl Default for AgentState {
    fn default() -> Self {
        Self {
            preset_index: 0,
            endpoint: PRESETS[0].1.to_owned(),
            api_key: String::new(),
            model: String::new(),
            models: Vec::new(),
            profile: "platform_ops".to_owned(),
            compare_mode: false,
            compare_models: Vec::new(),
            compare_results: Vec::new(),
            status: "未连接".to_owned(),
            connected: false,
            messages: Vec::new(),
            input: String::new(),
            generating: false,
            stream_answer: String::new(),
            stream_thinking: String::new(),
            stop_flag: Arc::new(AtomicBool::new(false)),
            runtime_models: Vec::new(),
            runtime_selected: 0,
            runtime_status: "未检测".to_owned(),
            runtime_detail: "点击“刷新”读取本机模型（LM Studio CLI 或模型目录）".to_owned(),
            runtime_busy: false,
            runtime_ok: None,
            show_download: false,
            download_input: String::new(),
            dist_host: "0.0.0.0".to_owned(),
            dist_port: "1235".to_owned(),
            dist_key: String::new(),
            dist_aggregate: false,
            dist_server: None,
            dist_url: String::new(),
            dist_requests: 0,
            cloud_endpoint: String::new(),
            cloud_key: String::new(),
        }
    }
}

impl AgentState {
    pub fn from_config(
        preset: usize,
        endpoint: &str,
        api_key: &str,
        model: &str,
        profile: &str,
        compare_mode: bool,
        compare_models: &[String],
    ) -> Self {
        let mut state = Self::default();
        state.preset_index = preset.min(PRESETS.len().saturating_sub(1));
        if !endpoint.is_empty() {
            state.endpoint = endpoint.to_owned();
        }
        state.api_key = api_key.to_owned();
        state.model = model.to_owned();
        if ASSISTANT_PROFILES.iter().any(|(id, _, _)| *id == profile) {
            state.profile = profile.to_owned();
        }
        state.compare_mode = compare_mode;
        for model in compare_models.iter().take(4) {
            if !state.compare_models.contains(model) {
                state.compare_models.push(model.clone());
            }
        }
        state
    }
}

/// 清洗 API Key：去掉空白、换行、Bearer 前缀与引号，避免请求头非法。
pub fn sanitize_key(raw: &str) -> String {
    let mut text = raw.trim().to_owned();
    text = text
        .trim_matches(|c| c == '"' || c == '\'' || c == '`')
        .trim()
        .to_owned();
    if let Some(rest) = text.strip_prefix("Bearer ") {
        text = rest.trim().to_owned();
    }
    text.retain(|c| !c.is_whitespace());
    text.trim_matches(|c| c == '"' || c == '\'' || c == '`')
        .to_owned()
}

/// 日志与错误提示中的 Key 脱敏：仅显示前 5 位与后 4 位。
pub fn mask_key(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    if chars.len() <= 9 {
        return "***".to_owned();
    }
    let head: String = chars[..5].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{}****{}", head, tail)
}

/// LM Studio / DeepSeek 等返回的思考块与正文分离，兼容跨 chunk 半截标签。
pub struct ReasoningFilter {
    pending: String,
    in_think: bool,
}

const OPEN_TAGS: [&str; 4] = ["<think>", "<thinking>", "<|thinking|>", "<reasoning>"];
const CLOSE_TAGS: [&str; 4] = ["</think>", "</thinking>", "<|/thinking|>", "</reasoning>"];

impl ReasoningFilter {
    pub fn new() -> Self {
        Self {
            pending: String::new(),
            in_think: false,
        }
    }

    /// 输入一段模型输出，返回 (是否思考内容, 文本)。
    pub fn feed(&mut self, text: &str) -> Vec<(bool, String)> {
        if text.is_empty() {
            return Vec::new();
        }
        let mut data = std::mem::take(&mut self.pending) + text;
        let mut events: Vec<(bool, String)> = Vec::new();
        loop {
            if data.is_empty() {
                break;
            }
            let tags: &[&str] = if self.in_think { &CLOSE_TAGS } else { &OPEN_TAGS };
            let low = data.to_ascii_lowercase();
            let mut found: Option<(usize, &str)> = None;
            for tag in tags {
                if let Some(position) = low.find(tag) {
                    if found.map_or(true, |(index, _)| position < index) {
                        found = Some((position, tag));
                    }
                }
            }
            if let Some((index, tag)) = found {
                if index > 0 {
                    events.push((self.in_think, data[..index].to_owned()));
                }
                self.in_think = !self.in_think;
                data = data[index + tag.len()..].to_owned();
                continue;
            }
            // 末尾可能是被截断的标签，暂存到下一段再判断
            let mut hold = 0usize;
            for tag in tags {
                let max = (tag.len() - 1).min(data.len());
                for size in (1..=max).rev() {
                    if low.ends_with(&tag[..size]) {
                        hold = hold.max(size);
                        break;
                    }
                }
            }
            if hold > 0 {
                if data.len() > hold {
                    events.push((self.in_think, data[..data.len() - hold].to_owned()));
                }
                self.pending = data[data.len() - hold..].to_owned();
            } else {
                events.push((self.in_think, data));
            }
            break;
        }
        events
    }

    /// 生成结束时吐出暂存内容（未闭合的思考块按思考处理）。
    pub fn flush(&mut self) -> Vec<(bool, String)> {
        if self.pending.is_empty() {
            return Vec::new();
        }
        let text = std::mem::take(&mut self.pending);
        vec![(self.in_think, text)]
    }
}

pub fn refresh_models(tx: Sender<WorkerMsg>, endpoint: String, api_key: String) {
    std::thread::spawn(move || {
        let base = endpoint.trim().trim_end_matches('/').to_owned();
        if base.is_empty() {
            let _ = tx.send(WorkerMsg::AgentError("请先填写接口地址".to_owned()));
            return;
        }
        let key = sanitize_key(&api_key);
        let url = format!("{}/models", base);
        let mut request = ureq::get(&url).timeout(Duration::from_secs(20));
        if !key.is_empty() {
            request = request
                .set("Authorization", &format!("Bearer {}", key))
                .set("api-key", &key);
        }
        match request.call() {
            Ok(response) => match response.into_json::<Value>() {
                Ok(value) => {
                    let models: Vec<String> = value
                        .get("data")
                        .and_then(|data| data.as_array())
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(|item| {
                                    item.get("id").and_then(|id| id.as_str()).map(str::to_owned)
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if models.is_empty() {
                        let _ = tx.send(WorkerMsg::AgentError(
                            "已连接，但服务未返回模型列表，请手动填写模型名".to_owned(),
                        ));
                    } else {
                        let _ = tx.send(WorkerMsg::AgentModels(models));
                    }
                }
                Err(error) => {
                    let _ = tx.send(WorkerMsg::AgentError(format!(
                        "模型列表解析失败：{}",
                        error
                    )));
                }
            },
            Err(error) => {
                let _ = tx.send(WorkerMsg::AgentError(friendly_error(error)));
            }
        }
    });
}

pub fn start_chat(
    tx: Sender<WorkerMsg>,
    config: AgentConfig,
    history: Vec<ChatMessage>,
    stop_flag: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        match stream_chat(&tx, &config, &history, &stop_flag, None) {
            Ok(()) => {
                let _ = tx.send(WorkerMsg::AgentDone);
            }
            Err(message) => {
                let _ = tx.send(WorkerMsg::AgentError(message));
            }
        }
    });
}

/// 对同一轮消息并行请求同一兼容服务中的多个模型。
pub fn start_comparison(
    tx: Sender<WorkerMsg>,
    config: AgentConfig,
    models: Vec<String>,
    history: Vec<ChatMessage>,
    stop_flag: Arc<AtomicBool>,
) {
    for model in models {
        let tx = tx.clone();
        let mut model_config = config.clone();
        model_config.model = model.clone();
        let history = history.clone();
        let stop_flag = stop_flag.clone();
        std::thread::spawn(move || {
            let error = stream_chat(
                &tx,
                &model_config,
                &history,
                &stop_flag,
                Some(&model),
            )
            .err();
            let _ = tx.send(WorkerMsg::AgentCompareFinished { model, error });
        });
    }
}

fn stream_chat(
    tx: &Sender<WorkerMsg>,
    config: &AgentConfig,
    history: &[ChatMessage],
    stop_flag: &Arc<AtomicBool>,
    compare_model: Option<&str>,
) -> Result<(), String> {
    let base = config.endpoint.trim().trim_end_matches('/').to_owned();
    if base.is_empty() {
        return Err("请先填写接口地址".to_owned());
    }
    if config.model.trim().is_empty() {
        return Err("请先选择或填写模型名".to_owned());
    }
    let key = sanitize_key(&config.api_key);
    let url = format!("{}/chat/completions", base);
    let mut messages = Vec::new();
    let system_prompt = if config.system_prompt.trim().is_empty() {
        SYSTEM_PROMPT
    } else {
        config.system_prompt.as_str()
    };
    messages.push(json!({"role": "system", "content": system_prompt}));
    for message in history {
        messages.push(json!({"role": message.role, "content": message.content}));
    }
    let body = json!({
        "model": config.model,
        "messages": messages,
        "stream": true,
        "temperature": 0.7,
        "top_p": 0.9,
        "max_tokens": 512
    });
    let mut request = ureq::post(&url)
        .timeout(Duration::from_secs(300))
        .set("Content-Type", "application/json");
    if !key.is_empty() {
        request = request
            .set("Authorization", &format!("Bearer {}", key))
            .set("api-key", &key);
    }
    let response = request
        .send_string(&body.to_string())
        .map_err(friendly_error)?;
    let mut reader = BufReader::new(response.into_reader());
    let mut filter = ReasoningFilter::new();
    let mut line = String::new();
    loop {
        if stop_flag.load(Ordering::Relaxed) {
            break;
        }
        line.clear();
        let read = reader
            .read_line(&mut line)
            .map_err(|error| format!("读取流失败：{}", error))?;
        if read == 0 {
            break;
        }
        let trimmed = line.trim();
        if !trimmed.starts_with("data:") {
            continue;
        }
        let payload = trimmed[5..].trim();
        if payload.is_empty() || payload == "[DONE]" {
            if payload == "[DONE]" {
                break;
            }
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(payload) else {
            continue;
        };
        if let Some(delta) = value.pointer("/choices/0/delta") {
            if let Some(reasoning) = delta
                .get("reasoning_content")
                .or_else(|| delta.get("reasoning"))
                .and_then(|value| value.as_str())
            {
                if !reasoning.is_empty() {
                    send_chat_delta(tx, compare_model, true, reasoning.to_owned());
                }
            }
            if let Some(content) = delta.get("content").and_then(|value| value.as_str()) {
                if !content.is_empty() {
                    for (thinking, text) in filter.feed(content) {
                        send_chat_delta(tx, compare_model, thinking, text);
                    }
                }
            }
        }
    }
    for (thinking, text) in filter.flush() {
        send_chat_delta(tx, compare_model, thinking, text);
    }
    Ok(())
}

fn send_chat_delta(tx: &Sender<WorkerMsg>, model: Option<&str>, thinking: bool, text: String) {
    let message = if let Some(model) = model {
        WorkerMsg::AgentCompareDelta {
            model: model.to_owned(),
            thinking,
            text,
        }
    } else {
        WorkerMsg::AgentDelta { thinking, text }
    };
    let _ = tx.send(message);
}

fn friendly_error(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, response) => {
            let body = response.into_string().unwrap_or_default();
            let detail = truncate(&body, 240);
            match code {
                401 | 403 => format!(
                    "鉴权失败（HTTP {}）：请检查 API Key 是否正确、是否具备该模型权限。{}",
                    code, detail
                ),
                402 => format!("账户余额不足或套餐额度已用完（HTTP 402）。{}", detail),
                404 => format!(
                    "接口不存在（HTTP 404）：请确认地址为 OpenAI 兼容的 /v1 结尾。{}",
                    detail
                ),
                429 => format!("请求过于频繁或额度超限（HTTP 429），请稍后重试。{}", detail),
                _ => format!("请求失败（HTTP {}）。{}", code, detail),
            }
        }
        ureq::Error::Transport(transport) => format!("网络连接失败：{}", transport),
    }
}

fn truncate(text: &str, limit: usize) -> String {
    let cleaned = text.trim().replace('\n', " ");
    if cleaned.chars().count() <= limit {
        cleaned
    } else {
        let head: String = cleaned.chars().take(limit).collect();
        format!("{}…", head)
    }
}

impl AgentState {
    pub fn config(&self) -> AgentConfig {
        AgentConfig {
            endpoint: self.endpoint.clone(),
            api_key: sanitize_key(&self.api_key),
            model: self.model.clone(),
            system_prompt: profile_prompt(&self.profile).to_owned(),
        }
    }
}

/// 本机 GGUF 模型记录：key/path 为 lms 登记路径或本地绝对路径。
#[derive(Clone, Default)]
pub struct RuntimeModel {
    pub key: String,
    pub path: String,
    pub label: String,
    pub quant: String,
    pub size: u64,
}

impl RuntimeModel {
    pub fn display(&self) -> String {
        let size = if self.size == 0 {
            String::new()
        } else {
            crate::file_manager::format_size(self.size)
        };
        let mut parts = vec![self.label.clone()];
        if !self.quant.is_empty() {
            parts.push(self.quant.clone());
        }
        if !size.is_empty() {
            parts.push(size);
        }
        parts.join("  ·  ")
    }
}

/// 原版 model_dirs：LM Studio 模型库与平台 config/Agent/models。
pub fn model_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(home) = std::env::var_os("USERPROFILE") {
        dirs.push(PathBuf::from(home).join(".lmstudio").join("models"));
    }
    if let Ok(current) = std::env::current_dir() {
        dirs.push(current.join("config").join("Agent").join("models"));
    }
    dirs.push(crate::config::config_dir().join("Agent").join("models"));
    let mut unique: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        if dir.is_dir() && !unique.contains(&dir) {
            unique.push(dir);
        }
    }
    unique
}

pub fn scan_models() -> Vec<RuntimeModel> {
    let mut records = Vec::new();
    for root in model_dirs() {
        walk_gguf(&root, &mut records);
        if records.len() >= 200 {
            break;
        }
    }
    records
}

fn walk_gguf(dir: &Path, records: &mut Vec<RuntimeModel>) {
    if records.len() >= 200 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if records.len() >= 200 {
            return;
        }
        let path = entry.path();
        if path.is_dir() {
            walk_gguf(&path, records);
            continue;
        }
        let is_gguf = path
            .extension()
            .map(|ext| ext.eq_ignore_ascii_case("gguf"))
            .unwrap_or(false);
        if !is_gguf {
            continue;
        }
        let label = path
            .file_stem()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_default();
        let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
        records.push(RuntimeModel {
            key: path.display().to_string(),
            path: path.display().to_string(),
            label,
            quant: "GGUF".to_owned(),
            size,
        });
    }
}

fn lms_exe() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let candidate = PathBuf::from(home)
            .join(".lmstudio")
            .join("bin")
            .join("lms.exe");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|dir| dir.join("lms.exe"))
            .find(|path| path.is_file())
    })
}

fn run_lms(exe: &Path, args: &[&str], timeout: Duration) -> Result<String, String> {
    // 输出写入临时文件：CLI 可能派生子进程继承管道，直接读管道会长期阻塞。
    // 通过 PowerShell 调用，避免 GUI 进程直接启动 CLI 时的控制台句柄问题。
    let log_path = std::env::temp_dir().join(format!(
        "xiaosi_lms_{}_{}.log",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or(0)
    ));
    let quote = |value: &str| value.replace('\'', "''");
    let mut parts = vec![format!("& '{}'", quote(&exe.display().to_string()))];
    for arg in args {
        parts.push(format!("'{}'", quote(arg)));
    }
    parts.push(format!("*> '{}'", quote(&log_path.display().to_string())));
    let script = format!("{}; exit $LASTEXITCODE", parts.join(" "));

    let mut command = Command::new("powershell");
    command
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    hide_window(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| format!("无法启动 LM Studio CLI：{}", error))?;
    let deadline = std::time::Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_file(&log_path);
                    return Err(format!("LM Studio CLI 超时（{} 秒）", timeout.as_secs()));
                }
                std::thread::sleep(Duration::from_millis(120));
            }
            Err(error) => {
                let _ = std::fs::remove_file(&log_path);
                return Err(format!("等待 LM Studio CLI 失败：{}", error));
            }
        }
    };
    let text = std::fs::read_to_string(&log_path).unwrap_or_default();
    let _ = std::fs::remove_file(&log_path);
    if status.success() {
        Ok(text)
    } else {
        Err(truncate(text.trim(), 300))
    }
}

fn parse_lms_models(text: &str) -> Vec<RuntimeModel> {
    let Ok(value) = serde_json::from_str::<Value>(text.trim()) else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let path = item
                .get("path")
                .and_then(|value| value.as_str())
                .unwrap_or_default()
                .to_owned();
            if path.is_empty() {
                return None;
            }
            let label = item
                .get("displayName")
                .and_then(|value| value.as_str())
                .filter(|value| !value.trim().is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    Path::new(&path)
                        .file_stem()
                        .map(|value| value.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.clone())
                });
            let quant = item
                .pointer("/quantization/name")
                .and_then(|value| value.as_str())
                .filter(|value| !value.trim().is_empty())
                .map(|value| value.to_uppercase())
                .or_else(|| {
                    item.get("format")
                        .and_then(|value| value.as_str())
                        .map(|value| value.to_uppercase())
                })
                .unwrap_or_else(|| "GGUF".to_owned());
            let size = item
                .get("sizeBytes")
                .or_else(|| item.get("size"))
                .and_then(|value| value.as_u64())
                .unwrap_or(0);
            Some(RuntimeModel {
                key: path.clone(),
                path,
                label,
                quant,
                size,
            })
        })
        .collect()
}

pub fn runtime_refresh(tx: Sender<WorkerMsg>) {
    std::thread::spawn(move || {
        let mut models = Vec::new();
        let mut message;
        match lms_exe() {
            Some(lms) => {
                match run_lms(
                    &lms,
                    &["ls", "--json", "--llm", "--quiet"],
                    Duration::from_secs(15),
                ) {
                    Ok(text) => {
                        models = parse_lms_models(&text);
                        message = "LM Studio CLI 已就绪".to_owned();
                    }
                    Err(error) => message = format!("CLI 读取失败，已扫描模型目录：{}", error),
                }
            }
            None => message = "未找到 LM Studio CLI".to_owned(),
        }
        if models.is_empty() {
            models = scan_models();
            if !models.is_empty() && !message.contains("已扫描") {
                message = "已从模型目录发现模型".to_owned();
            }
        }
        let _ = tx.send(WorkerMsg::AgentRuntimeModels { models, message });
    });
}

pub fn runtime_load(tx: Sender<WorkerMsg>, model: RuntimeModel) {
    std::thread::spawn(move || {
        let Some(lms) = lms_exe() else {
            let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                status: "失败".to_owned(),
                detail: "未找到 LM Studio CLI（lms.exe），请先安装并登录 LM Studio".to_owned(),
                ok: false,
                reload: false,
            });
            return;
        };
        let _ = run_lms(&lms, &["server", "start", "--quiet"], Duration::from_secs(120));
        let mut path = model.path.clone();
        if Path::new(&path).is_absolute() {
            // 目录扫描得到的本地 GGUF：先导入 LM Studio，再按登记后的相对路径加载
            if let Err(error) = run_lms(
                &lms,
                &["import", model.key.as_str(), "-y", "--copy"],
                Duration::from_secs(600),
            ) {
                let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                    status: "失败".to_owned(),
                    detail: format!("导入失败：{}", error),
                    ok: false,
                    reload: false,
                });
                return;
            }
            if let Ok(text) = run_lms(
                &lms,
                &["ls", "--json", "--llm", "--quiet"],
                Duration::from_secs(60),
            ) {
                if let Some(found) = parse_lms_models(&text)
                    .into_iter()
                    .find(|item| item.label == model.label)
                {
                    path = found.path;
                }
            }
            if Path::new(&path).is_absolute() {
                let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                    status: "失败".to_owned(),
                    detail: "模型导入后仍未在 LM Studio 中登记，请刷新模型列表后重试".to_owned(),
                    ok: false,
                    reload: true,
                });
                return;
            }
        }
        let result = run_lms(
            &lms,
            &[
                "load",
                path.as_str(),
                "--exact",
                "--gpu",
                "max",
                "-y",
                "--identifier",
                "xiaosi-agent",
            ],
            Duration::from_secs(600),
        );
        match result {
            Ok(_) => {
                let _ = tx.send(WorkerMsg::AgentRuntimeReady {
                    status: "已加载".to_owned(),
                    detail: format!("模型已加载：{}", model.label),
                });
            }
            Err(error) => {
                let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                    status: "失败".to_owned(),
                    detail: format!("模型加载失败：{}", error),
                    ok: false,
                    reload: false,
                });
            }
        }
    });
}

pub fn runtime_server(tx: Sender<WorkerMsg>) {
    std::thread::spawn(move || {
        let Some(lms) = lms_exe() else {
            let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                status: "失败".to_owned(),
                detail: "未找到 LM Studio CLI（lms.exe），请先安装并登录 LM Studio".to_owned(),
                ok: false,
                reload: false,
            });
            return;
        };
        match run_lms(&lms, &["server", "start"], Duration::from_secs(120)) {
            Ok(_) => {
                let _ = tx.send(WorkerMsg::AgentRuntimeReady {
                    status: "服务已启动".to_owned(),
                    detail: "LM Studio 本地服务已启动，默认监听 127.0.0.1:1234".to_owned(),
                });
            }
            Err(error) => {
                let lower = error.to_lowercase();
                if lower.contains("running") || lower.contains("already") {
                    let _ = tx.send(WorkerMsg::AgentRuntimeReady {
                        status: "服务已启动".to_owned(),
                        detail: "LM Studio 本地服务已在运行（默认端口 1234）".to_owned(),
                    });
                } else {
                    let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                        status: "失败".to_owned(),
                        detail: format!("服务启动失败：{}", error),
                        ok: false,
                        reload: false,
                    });
                }
            }
        }
    });
}

pub fn runtime_import(tx: Sender<WorkerMsg>, path: String) {
    std::thread::spawn(move || {
        let Some(lms) = lms_exe() else {
            let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                status: "失败".to_owned(),
                detail: "未找到 LM Studio CLI（lms.exe），请先安装并登录 LM Studio".to_owned(),
                ok: false,
                reload: false,
            });
            return;
        };
        match run_lms(
            &lms,
            &["import", path.as_str(), "-y", "--copy"],
            Duration::from_secs(600),
        ) {
            Ok(_) => {
                let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                    status: "已导入".to_owned(),
                    detail: format!("已导入模型：{}", path),
                    ok: true,
                    reload: true,
                });
            }
            Err(error) => {
                let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                    status: "失败".to_owned(),
                    detail: format!("导入失败：{}", error),
                    ok: false,
                    reload: false,
                });
            }
        }
    });
}

pub fn runtime_download(tx: Sender<WorkerMsg>, reference: String) {
    std::thread::spawn(move || {
        let Some(lms) = lms_exe() else {
            let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                status: "失败".to_owned(),
                detail: "未找到 LM Studio CLI（lms.exe），请先安装并登录 LM Studio".to_owned(),
                ok: false,
                reload: false,
            });
            return;
        };
        match run_lms(
            &lms,
            &["get", reference.as_str(), "-y"],
            Duration::from_secs(3600),
        ) {
            Ok(_) => {
                let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                    status: "下载完成".to_owned(),
                    detail: format!("已下载模型：{}", reference),
                    ok: true,
                    reload: true,
                });
            }
            Err(error) => {
                let _ = tx.send(WorkerMsg::AgentRuntimeDone {
                    status: "失败".to_owned(),
                    detail: format!("下载失败：{}", error),
                    ok: false,
                    reload: false,
                });
            }
        }
    });
}

pub fn open_models_dir() -> Result<(), String> {
    let dirs = model_dirs();
    let target = dirs
        .first()
        .cloned()
        .unwrap_or_else(|| crate::config::config_dir().join("Agent").join("models"));
    std::fs::create_dir_all(&target).map_err(|error| format!("创建模型目录失败：{}", error))?;
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(&target)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("打开模型目录失败：{}", error))
    }
    #[cfg(not(windows))]
    {
        Err("仅支持 Windows".to_owned())
    }
}

/// GGUF 文件选择对话框（PowerShell + WinForms）。
pub fn pick_gguf_file() -> Option<String> {
    let script = "Add-Type -AssemblyName System.Windows.Forms | Out-Null; \
                  $d = New-Object System.Windows.Forms.OpenFileDialog; \
                  $d.Title = '导入 GGUF 模型'; \
                  $d.Filter = 'GGUF 模型|*.gguf|所有文件|*.*'; \
                  if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { [Console]::Out.Write($d.FileName) }";
    let mut command = Command::new("powershell");
    command.args(["-NoProfile", "-Sta", "-Command", script]);
    hide_window(&mut command);
    let output = command.output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

#[cfg(windows)]
fn hide_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_command: &mut Command) {}

/// 局域网服务分发：OpenAI 兼容代理，把请求转发到本地/云端推理服务。
pub struct DistributionServer {
    stop: Arc<AtomicBool>,
    pub addr: String,
    pub requests: Arc<AtomicUsize>,
}

impl DistributionServer {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    pub fn requests(&self) -> usize {
        self.requests.load(Ordering::Relaxed)
    }
}

#[derive(Clone)]
struct DistUpstream {
    aggregate: bool,
    backend: String,
    backend_key: String,
    cloud_backend: String,
    cloud_key: String,
    client_key: String,
}

pub fn start_distribution(
    tx: Sender<WorkerMsg>,
    host: String,
    port: u16,
    aggregate: bool,
    backend: String,
    backend_key: String,
    cloud_backend: String,
    cloud_key: String,
    client_key: String,
) -> Result<DistributionServer, String> {
    let listener = TcpListener::bind((host.as_str(), port))
        .map_err(|error| format!("无法监听 {}:{}：{}", host, port, error))?;
    let _ = listener.set_nonblocking(true);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = requests.clone();
    let config = DistUpstream {
        aggregate,
        backend,
        backend_key,
        cloud_backend,
        cloud_key,
        client_key,
    };
    let lan_host = if host == "0.0.0.0" || host == "::" {
        crate::netpro::collect_local_ips()
            .first()
            .cloned()
            .unwrap_or_else(|| "127.0.0.1".to_owned())
    } else {
        host.clone()
    };
    let addr = format!("http://{}:{}/v1", lan_host, port);
    let thread_tx = tx.clone();
    std::thread::spawn(move || {
        while !flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _peer)) => {
                    let _ = stream.set_nonblocking(false);
                    let cfg = config.clone();
                    let count = counter.clone();
                    let handler_tx = thread_tx.clone();
                    std::thread::spawn(move || {
                        handle_dist_request(stream, cfg, count, handler_tx);
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
    });
    Ok(DistributionServer {
        stop,
        addr,
        requests,
    })
}

struct HttpRequest {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

fn handle_dist_request(
    mut stream: TcpStream,
    config: DistUpstream,
    counter: Arc<AtomicUsize>,
    tx: Sender<WorkerMsg>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    let Some(request) = read_http_request(&mut stream) else {
        return;
    };
    if !config.client_key.is_empty() {
        let expected = format!("Bearer {}", config.client_key);
        let authorized = request.headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case("authorization") && value.trim() == expected
        });
        if !authorized {
            write_simple_response(&mut stream, 401, "{\"error\":\"unauthorized\"}");
            return;
        }
    }
    let suffix = request
        .path
        .strip_prefix("/v1")
        .unwrap_or(request.path.as_str())
        .to_owned();
    let stream_mode = request_body_streams(&request.body);
    let mut attempts = vec![(config.backend.clone(), config.backend_key.clone())];
    if config.aggregate && !config.cloud_backend.is_empty() && !stream_mode {
        attempts.push((config.cloud_backend.clone(), config.cloud_key.clone()));
    }
    let mut last_error = String::new();
    for (backend, key) in attempts {
        match forward_request(&mut stream, &backend, &suffix, &request, &key, stream_mode) {
            Ok(()) => {
                let total = counter.fetch_add(1, Ordering::Relaxed) + 1;
                let _ = tx.send(WorkerMsg::AgentDistCount(total));
                return;
            }
            Err(message) => {
                last_error = message.clone();
                let _ = tx.send(WorkerMsg::AgentDistError(message));
            }
        }
    }
    let _ = last_error;
    let _ = write_simple_response(
        &mut stream,
        502,
        "{\"error\":\"upstream failed\"}",
    );
}

fn read_http_request(stream: &mut TcpStream) -> Option<HttpRequest> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut head = String::new();
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).ok()?;
        if read == 0 {
            return None;
        }
        head.push_str(&line);
        if head.ends_with("\r\n\r\n") || head.ends_with("\n\n") {
            break;
        }
        if head.len() > 64 * 1024 {
            return None;
        }
    }
    let mut lines = head.lines();
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_owned();
    let path = parts.next()?.to_owned();
    let mut headers = Vec::new();
    let mut content_length = 0usize;
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse().unwrap_or(0);
            }
            headers.push((name.trim().to_owned(), value.trim().to_owned()));
        }
    }
    let mut body = vec![0u8; content_length.min(16 * 1024 * 1024)];
    if !body.is_empty() {
        reader.read_exact(&mut body).ok()?;
    }
    Some(HttpRequest {
        method,
        path,
        headers,
        body,
    })
}

fn request_body_streams(body: &[u8]) -> bool {
    serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|value| value.get("stream").and_then(|item| item.as_bool()))
        .unwrap_or(false)
}

fn forward_request(
    stream: &mut TcpStream,
    backend: &str,
    suffix: &str,
    request: &HttpRequest,
    key: &str,
    stream_mode: bool,
) -> Result<(), String> {
    let url = format!("{}{}", backend.trim_end_matches('/'), suffix);
    let mut outbound = if request.method.eq_ignore_ascii_case("GET") {
        ureq::get(&url)
    } else {
        ureq::post(&url)
    };
    outbound = outbound
        .timeout(Duration::from_secs(300))
        .set("Content-Type", "application/json");
    if !key.is_empty() {
        outbound = outbound.set("Authorization", &format!("Bearer {}", key));
    }
    let result = if request.method.eq_ignore_ascii_case("GET") {
        outbound.call()
    } else {
        outbound.send_bytes(&request.body)
    };
    match result {
        Ok(response) => {
            let status = response.status();
            if stream_mode {
                let header = format!(
                    "HTTP/1.1 {} {}\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
                    status,
                    reason_text(status)
                );
                stream
                    .write_all(header.as_bytes())
                    .map_err(|error| error.to_string())?;
                let mut reader = BufReader::new(response.into_reader());
                let mut line = String::new();
                loop {
                    line.clear();
                    let read = reader
                        .read_line(&mut line)
                        .map_err(|error| error.to_string())?;
                    if read == 0 {
                        break;
                    }
                    stream
                        .write_all(line.as_bytes())
                        .map_err(|error| error.to_string())?;
                    let _ = stream.flush();
                }
                Ok(())
            } else {
                let body = response.into_string().unwrap_or_default();
                write_json_response(stream, status, &body);
                Ok(())
            }
        }
        Err(ureq::Error::Status(status, response)) => {
            let body = response.into_string().unwrap_or_default();
            write_json_response(stream, status, &body);
            Ok(())
        }
        Err(ureq::Error::Transport(transport)) => Err(format!("上游连接失败：{}", transport)),
    }
}

fn write_json_response(stream: &mut TcpStream, status: u16, body: &str) {
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        reason_text(status),
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

fn write_simple_response(stream: &mut TcpStream, status: u16, body: &str) {
    write_json_response(stream, status, body);
}

fn reason_text(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        _ => "OK",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lms_models_json() {
        let text = r#"[{"path":"publisher/repo/model-a.gguf","sizeBytes":123},{"path":"b/model-b.gguf"}]"#;
        let models = parse_lms_models(text);
        assert_eq!(models.len(), 2);
        assert_eq!(models[0].label, "model-a");
        assert_eq!(models[0].size, 123);
        assert_eq!(models[1].label, "model-b");
        assert_eq!(models[1].size, 0);
        assert!(parse_lms_models("not json").is_empty());
    }

    #[test]
    fn scans_gguf_files_recursively() {
        let dir = std::env::temp_dir().join("xiaosi_agent_models_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a.gguf"), b"x").unwrap();
        std::fs::write(dir.join("sub").join("b.gguf"), b"xx").unwrap();
        std::fs::write(dir.join("note.txt"), b"x").unwrap();

        let mut records = Vec::new();
        walk_gguf(&dir, &mut records);
        assert_eq!(records.len(), 2);
        let mut labels: Vec<&str> = records.iter().map(|item| item.label.as_str()).collect();
        labels.sort();
        assert_eq!(labels, vec!["a", "b"]);
        assert!(records.iter().all(|item| item.quant == "GGUF"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn distribution_proxies_requests_and_counts() {
        let upstream = TcpListener::bind("127.0.0.1:0").unwrap();
        let upstream_port = upstream.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in upstream.incoming().take(1) {
                let Ok(mut stream) = stream else { continue };
                let mut buffer = [0u8; 4096];
                let _ = stream.read(&mut buffer);
                let body = "{\"choices\":[]}";
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });

        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let (tx, rx) = std::sync::mpsc::channel();
        let server = start_distribution(
            tx,
            "127.0.0.1".to_owned(),
            port,
            false,
            format!("http://127.0.0.1:{}/v1", upstream_port),
            String::new(),
            String::new(),
            String::new(),
            "secret".to_owned(),
        )
        .unwrap();

        let url = format!("http://127.0.0.1:{}/v1/chat/completions", port);
        let unauthorized = ureq::post(&url).send_string("{\"model\":\"m\"}");
        assert!(unauthorized.is_err());

        let body = ureq::post(&url)
            .set("Authorization", "Bearer secret")
            .send_string("{\"model\":\"m\"}")
            .unwrap()
            .into_string()
            .unwrap();
        assert!(body.contains("choices"));

        let mut counted = false;
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(200)) {
                Ok(WorkerMsg::AgentDistCount(count)) => {
                    assert_eq!(count, 1);
                    counted = true;
                    break;
                }
                Ok(_) => {}
                Err(_) => continue,
            }
        }
        assert!(counted);
        server.stop();
    }
}

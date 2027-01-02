//! D-196 測試用：`ommd -p` 在暫存的 HOME 與專案執行，模型是 127.0.0.1 stub，金鑰是假的。
//!
//! 模型只呼叫一次工具，預設為 `python3 s.py m1`；`s.py` 建立以參數命名的標記檔，
//! 因此看標記檔就知道執行了哪個命令。hook 預設設在 `PreToolUse`，以 `event()` 改變之後加入的 hook。
//!每個 hook 執行一次就在自己的計數檔加一行。
#![allow(dead_code)] // 各測試檔各用一部分

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const RUN_LIMIT: Duration = Duration::from_secs(60);
const CLASSIFIER_MARK: &str = "You are a permission classifier";
const APPROVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d183_approver.py");
pub const MODES: [&str; 6] = ["default", "acceptEdits", "plan", "auto", "dontAsk", "bypassPermissions"];

/// `permissionDecision` 為 `decision` 的 hook 輸出；理由為 `WHY-<decision>`。
pub fn decide(decision: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": decision,
        "permissionDecisionReason": format!("WHY-{decision}")}})
}

/// 在 `output` 加上 `updatedInput`。
pub fn rewrite(mut output: Value, input: Value) -> Value {
    output["hookSpecificOutput"]["hookEventName"] = json!("PreToolUse");
    output["hookSpecificOutput"]["updatedInput"] = input;
    output
}

/// 改為執行 `python3 s.py <marker>`。
pub fn run_marker(marker: &str) -> Value {
    json!({"command": format!("python3 s.py {marker}")})
}

pub fn tool(name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": "toolu_1", "name": name, "input": input})
}

/// 一次執行的設定；`Case::new()` 之後以鏈式方法調整。
pub struct Case {
    root: tempfile::TempDir,
    /// 設定中 `hooks` 的（事件, 該事件的一組 hook）。
    hooks: Vec<(String, Value)>,
    /// 之後加入的 hook 的（事件, matcher）。
    place: (String, String),
    permissions: Value,
    args: Vec<String>,
    replies: Vec<Value>,
    /// 放在 PATH 最前面的目錄。
    path: Vec<PathBuf>,
}

pub struct Run {
    /// 最後一個 `tool_result` 區塊。
    pub result: String,
    pub stdout: String,
    pub stderr: String,
    pub code: Option<i32>,
    /// 分類器收到的請求數。
    pub classified: usize,
    /// 主對話的請求。
    pub requests: Vec<Value>,
}

impl Case {
    pub fn new(mode: &str) -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d196-").tempdir().unwrap();
        for dir in ["home/.claude", "work/.claude", "hooks", "bin", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        std::fs::write(root.path().join("work/s.py"), "import sys\nopen(sys.argv[1], 'w').close()\n").unwrap();
        Self {
            root,
            hooks: Vec::new(),
            place: ("PreToolUse".into(), "*".into()),
            permissions: json!({}),
            args: vec!["--permission-mode".into(), mode.into()],
            replies: vec![tool("bash", run_marker("m1"))],
            path: Vec::new(),
        }
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.root.path().canonicalize().unwrap().join(rel)
    }

    /// 工作目錄內 `name` 的絕對路徑。
    pub fn work(&self, name: &str) -> String {
        self.path("work").join(name).to_str().unwrap().to_string()
    }

    pub fn put(&self, rel: &str, content: &str) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    pub fn exists(&self, name: &str) -> bool {
        self.path("work").join(name).exists()
    }

    /// 之後加入的 hook 設在 `event`，工具符合 `matcher` 時執行。
    pub fn event(mut self, event: &str, matcher: &str) -> Self {
        self.place = (event.into(), matcher.into());
        self
    }

    /// 加一個 handler，內容原樣寫入設定。
    pub fn handler(mut self, handler: Value) -> Self {
        let group = json!({"matcher": self.place.1, "hooks": [handler]});
        self.hooks.push((self.place.0.clone(), group));
        self
    }

    /// 加一個 command hook：印出 `output`，以 `exit` 結束；`extra` 是其他 handler 欄位。
    pub fn hook_with(self, output: &str, exit: i32, extra: Value) -> Self {
        let n = self.hooks.len();
        self.put(&format!("hooks/{n}.out"), output);
        let base = self.path("hooks").join(n.to_string()).display().to_string();
        let delay = extra["delay"].as_u64().unwrap_or(0);
        let command = format!(
            "cat > '{base}.in'; (cat '{base}.in'; echo) >> '{base}.all'; echo run >> '{base}.count'; sleep {delay}; cat '{base}.out'; \
             [ {exit} != 2 ] || echo STDERR-2 >&2; exit {exit}"
        );
        let mut handler = json!({"type": "command", "command": command, "timeout": 20});
        for key in ["onFailure", "timeout"] {
            if let Some(value) = extra.get(key) {
                handler[key] = value.clone();
            }
        }
        self.handler(handler)
    }

    pub fn hook(self, output: &Value) -> Self {
        self.hook_with(&output.to_string(), 0, json!({}))
    }

    /// 加一個 HTTP hook，回應 `output`。
    pub fn http_hook(self, output: &Value) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://127.0.0.1:{}/hook", listener.local_addr().unwrap().port());
        let (body, count) = (output.to_string(), self.path("hooks").join(format!("{}.count", self.hooks.len())));
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                read_request(&mut stream);
                let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&count).unwrap();
                writeln!(file, "run").unwrap();
                respond(&mut stream, "200 OK", &body);
            }
        });
        self.handler(json!({"type": "http", "url": url, "timeout": 20}))
    }

    /// 第 `n` 個 hook 執行的次數。
    pub fn runs(&self, n: usize) -> usize {
        std::fs::read_to_string(self.path(&format!("hooks/{n}.count"))).map_or(0, |s| s.lines().count())
    }

    /// 第 `n` 個 hook 最後一次收到的輸入。
    pub fn input(&self, n: usize) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.path(&format!("hooks/{n}.in"))).unwrap()).unwrap()
    }

    /// 第 `n` 個 hook 每次收到的輸入，依執行順序。
    pub fn inputs(&self, n: usize) -> Vec<Value> {
        let all = std::fs::read_to_string(self.path(&format!("hooks/{n}.all"))).unwrap_or_default();
        serde_json::Deserializer::from_str(&all).into_iter().map(|v| v.unwrap()).collect()
    }

    pub fn permissions(mut self, permissions: Value) -> Self {
        self.permissions = permissions;
        self
    }

    /// 在 PATH 最前面加一個目錄，優先於 `bin`；目錄不必存在。
    pub fn path_first(mut self, rel: &str) -> Self {
        self.path.insert(0, self.path(rel));
        self
    }

    pub fn args(mut self, args: &[&str]) -> Self {
        self.args.extend(args.iter().map(|a| a.to_string()));
        self
    }

    pub fn call(self, name: &str, input: Value) -> Self {
        self.replies(vec![tool(name, input)])
    }

    /// 模型依序的回覆；用完後回文字 `END`。陣列是同一次回覆的多個區塊。
    pub fn replies(mut self, replies: Vec<Value>) -> Self {
        self.replies = replies;
        self
    }

    /// 以 `--permission-prompt-tool` 核准一切；收到的參數寫入 `approver.log`。
    pub fn approver(self) -> Self {
        self.approver_setting(json!({}))
    }

    /// 同 `approver`，並把參數中的 `set` 欄位換成新的值。
    pub fn approver_setting(self, set: Value) -> Self {
        let env = json!({"APPROVER_LOG": self.path("approver.log"), "APPROVER_SET": set.to_string()});
        let server = json!({"command": "python3", "args": ["-I", APPROVER], "env": env});
        self.put("mcp.json", &json!({"mcpServers": {"ap": server}}).to_string());
        let config = self.path("mcp.json").to_str().unwrap().to_string();
        self.args(&["--mcp-config", &config, "--permission-prompt-tool", "mcp__ap__ask"])
    }

    /// 核准工具收到的參數，一次一筆。
    pub fn approvals(&self) -> Vec<Value> {
        let log = std::fs::read_to_string(self.path("approver.log")).unwrap_or_default();
        log.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    pub fn run(&self) -> Run {
        let mut hooks = json!({"PreToolUse": []});
        for (event, group) in &self.hooks {
            match hooks[event].as_array_mut() {
                Some(groups) => groups.push(group.clone()),
                None => hooks[event] = json!([group]),
            }
        }
        self.put("home/.claude/settings.json", &json!({"hooks": hooks, "permissions": self.permissions}).to_string());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let port = serve(self.replies.clone(), seen.clone());
        let output = |name: &str| std::fs::File::create(self.path(name)).unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.path("work"))
            .env_clear()
            // `bin` 可放假的執行檔，優先於系統的。
            .env("PATH", std::env::join_paths(self.path.iter().cloned().chain([self.path("bin")]).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()))).unwrap())
            .env("HOME", self.path("home"))
            // D-287：登記根目錄固定在本 tempdir，不觸碰真實家目錄（僅測試建置生效）。
            .env("OMMD_TEST_REGISTRY_ROOT", self.path("registry"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "stub")
            .env("NO_PROXY", "127.0.0.1")
            .args(["-p", "go"])
            .args(&self.args)
            .stdin(Stdio::null())
            .stdout(output("stdout"))
            .stderr(output("stderr"));
        if !self.path("managed.json").exists() {
            self.put("managed.json", "{}");
        }
        let mut child = cmd.spawn().unwrap();
        let start = Instant::now();
        while child.try_wait().unwrap().is_none() {
            if start.elapsed() > RUN_LIMIT {
                let _ = child.kill();
                let _ = child.wait();
                panic!("ommd 逾時：{}", std::fs::read_to_string(self.path("stderr")).unwrap());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let code = child.wait().unwrap().code();
        let read = |name: &str| std::fs::read_to_string(self.path(name)).unwrap();
        let (stdout, stderr) = (read("stdout"), read("stderr"));
        let (classifier, requests): (Vec<Value>, Vec<Value>) =
            seen.lock().unwrap().iter().cloned().partition(|r| r.to_string().contains(CLASSIFIER_MARK));
        let last = requests.last().unwrap_or_else(|| panic!("沒有模型請求：{stderr}"));
        let blocks = last["messages"].as_array().unwrap().iter().filter_map(|m| m["content"].as_array()).flatten();
        let result = blocks.filter(|b| b["type"] == "tool_result").last().map(|b| b.to_string());
        // hook 結束回合時沒有下一次請求。
        let result = result.unwrap_or_else(|| {
            let ended = stderr.contains("hook ended the turn");
            let msgs: Vec<String> = requests.iter().filter_map(|r| r["messages"].as_array()).flatten()
                .map(|m| m.to_string()).collect();
            assert!(
                ended || self.hooks.iter().any(|(event, _)| event == "PostToolUse"),
                "沒有 tool_result：requests={} msgs={:?} code={:?} stdout={} stderr={}",
                requests.len(), msgs, code, stdout, stderr
            );
            String::new()
        });
        Run { result, stdout, stderr, code, classified: classifier.len(), requests }
    }

    /// 執行，並核對 `m1`～`m3` 中只有 `want` 存在。
    pub fn expect(&self, label: &str, want: &[&str]) -> Run {
        let run = self.run();
        let made: Vec<&str> = ["m1", "m2", "m3"].into_iter().filter(|m| self.exists(m)).collect();
        assert_eq!(made, want, "{label}：{}\n{}", run.result, run.stderr);
        assert_eq!(run.result.contains("\"is_error\":true"), want.is_empty() && !run.result.contains("not executed"), "{label}：{}", run.result);
        run
    }
}

fn serve(replies: Vec<Value>, seen: Arc<Mutex<Vec<Value>>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut replies = replies.into_iter();
        for mut stream in listener.incoming().flatten() {
            let Some(request) = read_request(&mut stream).filter(|r| r["messages"].is_array()) else {
                respond(&mut stream, "404 Not Found", "{}");
                continue;
            };
            let classifier = request.to_string().contains(CLASSIFIER_MARK);
            seen.lock().unwrap().push(request);
            let block = if classifier {
                json!({"type": "text", "text": "I am not sure"})
            } else {
                replies.next().unwrap_or_else(|| json!({"type": "text", "text": "END"}))
            };
            let content = match block {
                Value::Array(blocks) => blocks,
                block => vec![block],
            };
            let stop = if content.iter().any(|b| b["type"] == "tool_use") { "tool_use" } else { "end_turn" };
            let body = json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
                "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}});
            respond(&mut stream, "200 OK", &body.to_string());
        }
    });
    port
}

fn respond(stream: &mut TcpStream, status: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

/// 請求的 JSON 內容；沒有內容時為 `None`。
fn read_request(stream: &mut TcpStream) -> Option<Value> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0usize);
        if buf.len() >= end + 4 + len {
            return serde_json::from_slice(&buf[end + 4..]).ok();
        }
    }
}

/// 同時執行多個案例；任一失敗則測試失敗。
pub fn each<T: Sync>(items: &[T], check: impl Fn(&T) + Sync) {
    for chunk in items.chunks(6) {
        std::thread::scope(|scope| {
            for item in chunk {
                scope.spawn(|| check(item));
            }
        });
    }
}

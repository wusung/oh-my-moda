//! 本機模型 stub：每個連線一個執行緒，可延後回應以保持背景行程執行中。

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 提示含此字串時，stub 要求執行一次 `mkdir`。
pub const RUN_MKDIR: &str = "D114-RUN-MKDIR";
/// 提示含「此字串＋命令＋`;`」時，stub 要求以 `bash` 執行該命令。
pub const RUN_BASH: &str = "D382-RUN-BASH=";
/// 提示含此字串時，stub 要求以 `EnterWorktreeTool` 建立名為 `x` 的 worktree。
pub const ENTER_WORKTREE: &str = "D114-ENTER-WORKTREE";
/// 提示含「此字串＋名稱＋`;`」時，stub 要求以 `EnterWorktreeTool` 建立該名稱的 worktree。
pub const ENTER_NAME: &str = "D228-ENTER-NAME=";
/// 提示含「此字串＋路徑＋`;`」時，stub 要求以 `EnterWorktreeTool` 進入該路徑。
pub const ENTER_PATH: &str = "D228-ENTER-PATH=";
/// 提示另含「此字串＋路徑＋`;`」時，第一個工具結果送回後，stub 再要求寫入該檔案。
pub const THEN_WRITE: &str = "D228-THEN-WRITE=";
/// 提示另含此字串時，第二個工具結果送回後，stub 再要求 `ExitWorktreeTool`（`keep`）。
pub const THEN_EXIT: &str = "D235-THEN-EXIT";
/// 提示含此字串時，stub 等到 `release` 才回應。
pub const SLOW: &str = "D114-SLOW";

const FIRST_ID: &str = "toolu_d114";
const SECOND_ID: &str = "toolu_d228";
const THIRD_ID: &str = "toolu_d235";

pub struct Stub {
    pub port: u16,
    hits: Arc<AtomicUsize>,
    released: Arc<AtomicBool>,
    requests: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    pub fn start(made: PathBuf) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
        let port = listener.local_addr().unwrap().port();
        let (hits, released) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (h, r, q) = (Arc::clone(&hits), Arc::clone(&released), Arc::clone(&requests));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (h, r, q, made) = (Arc::clone(&h), Arc::clone(&r), Arc::clone(&q), made.clone());
                std::thread::spawn(move || serve(stream, &h, &r, &q, &made.display().to_string()));
            }
        });
        Self { port, hits, released, requests }
    }

    pub fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    /// 收到的請求全文。
    pub fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }

    pub fn release(&self) {
        self.released.store(true, Ordering::SeqCst);
    }
}

fn serve(mut stream: TcpStream, hits: &AtomicUsize, released: &AtomicBool, requests: &Mutex<Vec<String>>, made: &str) {
    let request = read_request(&mut stream);
    if request.is_empty() {
        return;
    }
    requests.lock().unwrap().push(request.clone());
    hits.fetch_add(1, Ordering::SeqCst);
    if request.starts_with("GET ") {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
        return;
    }
    if request.contains(SLOW) {
        for _ in 0..1200 {
            if released.load(Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    // 對話中已有這個呼叫的識別碼，表示工具結果已送回。
    let call = if request.contains(THIRD_ID) {
        None
    } else if request.contains(SECOND_ID) {
        request.contains(THEN_EXIT).then(|| ("ExitWorktreeTool", serde_json::json!({"action": "keep"})))
    } else if request.contains(FIRST_ID) {
        field(&request, THEN_WRITE).map(|path| ("write", serde_json::json!({"path": path, "content": "x"})))
    } else if request.contains(RUN_MKDIR) {
        Some(("bash", serde_json::json!({"command": format!("mkdir {made}")})))
    } else if let Some(command) = field(&request, RUN_BASH) {
        Some(("bash", serde_json::json!({"command": command})))
    } else if request.contains(ENTER_WORKTREE) {
        Some(("EnterWorktreeTool", serde_json::json!({"name": "x"})))
    } else if let Some(name) = field(&request, ENTER_NAME) {
        Some(("EnterWorktreeTool", serde_json::json!({"name": name})))
    } else {
        field(&request, ENTER_PATH).map(|path| ("EnterWorktreeTool", serde_json::json!({"path": path})))
    };
    let id = if request.contains(SECOND_ID) {
        THIRD_ID
    } else if request.contains(FIRST_ID) {
        SECOND_ID
    } else {
        FIRST_ID
    };
    let openai = request.lines().next().is_some_and(|l| l.contains("/chat/completions"));
    let body = if openai { openai_body(id, call) } else { anthropic_body(id, call) }.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

/// 提示中 `marker` 之後、`;` 之前的文字。
fn field<'a>(request: &'a str, marker: &str) -> Option<&'a str> {
    Some(request.split_once(marker)?.1.split_once(';')?.0)
}

fn anthropic_body(id: &str, call: Option<(&str, serde_json::Value)>) -> serde_json::Value {
    let (block, stop) = if let Some((name, input)) = call {
        (serde_json::json!({"type": "tool_use", "id": id, "name": name, "input": input}), "tool_use")
    } else {
        (serde_json::json!({"type": "text", "text": "pong"}), "end_turn")
    };
    serde_json::json!({
        "id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [block],
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}
    })
}

/// `agent-prompt` 使用的 `/chat/completions` 格式。
fn openai_body(id: &str, call: Option<(&str, serde_json::Value)>) -> serde_json::Value {
    let message = if let Some((name, arguments)) = call {
        let function = serde_json::json!({"name": name, "arguments": arguments});
        serde_json::json!({"role": "assistant", "tool_calls": [{"id": id, "type": "function", "function": function}]})
    } else {
        serde_json::json!({"role": "assistant", "content": "pong"})
    };
    serde_json::json!({"choices": [{"message": message}]})
}

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf);
        let Some((head, _)) = text.split_once("\r\n\r\n") else { continue };
        let head_lower = head.to_lowercase();
        let len: usize = head_lower
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0);
        if buf.len() >= head.len() + 4 + len {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

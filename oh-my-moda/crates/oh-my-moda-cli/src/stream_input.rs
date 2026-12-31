//! `-p --input-format stream-json` 的輸入（REQ-031 FR-031-04、05）：stdin 每行一個 JSON 物件。
//!
//! 讀取在另一個執行緒進行，不等 EOF；回合執行期間到達的訊息先排隊。行為依 Claude Code 2.1.358 實測：
//! - 回合結束時，排隊中相鄰的一般訊息合併成下一個回合；`/` 開頭的訊息自成一個回合。
//! - 工具執行期間到達的一般訊息，在該批工具結束後併入同一個回合。
//! - 無法解析的輸入立即結束整次執行，不等進行中的回合，也不處理排隊中的訊息。

use regex::Regex;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read};
use std::sync::{Arc, LazyLock};
use tokio::sync::watch;

/// 沒有內容的訊息送給模型的文字，與 Claude Code 相同。
const NO_CONTENT: &str = "(no content)";

#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// 要送給模型的文字，每個文字區塊一則。
    Text(Vec<String>),
    /// 只有空白，不送給模型。
    Blank,
    /// 含有 ommd 無法送出的區塊；內容為區塊種類。
    Unsupported(String),
}

/// 一則 `type: "user"` 訊息。
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub content: Content,
    /// 收到的 `message` 與 `uuid`，供 `--replay-user-messages` 使用。
    raw: Value,
    uuid: Option<String>,
}

impl Message {
    /// `/` 開頭的單一文字；其他訊息不得與它合併。
    pub fn command(&self) -> Option<&str> {
        match &self.content {
            Content::Text(texts) if texts.len() == 1 && texts[0].starts_with('/') => Some(&texts[0]),
            _ => None,
        }
    }

    /// 可與相鄰訊息合併的一般文字。
    fn plain(&self) -> Option<&[String]> {
        match &self.content {
            Content::Text(texts) if self.command().is_none() => Some(texts),
            _ => None,
        }
    }

    /// `--replay-user-messages` 的事件，欄位與 Claude Code 相同。
    pub fn replay_event(&self, session_id: &str) -> Value {
        let uuid = self.uuid.clone().unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        json!({"type": "user", "message": self.raw, "session_id": session_id, "parent_tool_use_id": null, "uuid": uuid, "isReplay": true})
    }
}

/// 一行輸入。
#[derive(Debug, PartialEq)]
enum Line {
    User(Message),
    /// ommd 不支援的控制請求；內容為要回覆的事件。
    Control(Value),
    Ignored,
    Invalid(String),
}

/// 下一步。
#[derive(Debug, PartialEq)]
pub enum Next {
    /// 一個回合的訊息，至少一則。
    Turn(Vec<Message>),
    /// stdin 已結束，訊息都已取出。
    End,
    /// 輸入有誤；內容為要印在 stderr 的訊息。
    Invalid(String),
}

#[derive(Default)]
struct State {
    queue: Vec<Message>,
    ended: bool,
    invalid: Option<String>,
}

/// 讀取中的輸入。
pub struct StreamInput(watch::Sender<State>);

impl StreamInput {
    /// 開始讀取 `source`。`reply` 印出控制請求的回覆，在讀取的執行緒上呼叫。
    pub fn start(source: impl Read + Send + 'static, reply: impl Fn(Value) + Send + 'static) -> Arc<Self> {
        let input = Arc::new(Self(watch::Sender::new(State::default())));
        let shared = Arc::clone(&input);
        std::thread::spawn(move || {
            let invalid = read_lines(source, |line| match line {
                Line::User(message) => shared.0.send_modify(|s| s.queue.push(message)),
                Line::Control(event) => reply(event),
                Line::Ignored | Line::Invalid(_) => {}
            });
            shared.0.send_modify(|s| (s.invalid, s.ended) = (invalid, true));
        });
        input
    }

    /// 等下一個回合。`after_turn`：剛結束一個回合，此時已在排隊的一般訊息合併成一個回合；
    /// 其他情況只取一則，因此同時送達的訊息不論讀取快慢，第一則都自成一個回合。
    pub async fn next(&self, after_turn: bool) -> Next {
        let merge = after_turn && !self.0.borrow().queue.is_empty();
        self.wait(|s| s.ended || !s.queue.is_empty()).await;
        let mut next = Next::End;
        self.0.send_modify(|s| {
            if let Some(reason) = s.invalid.clone() {
                next = Next::Invalid(reason);
            } else if !s.queue.is_empty() {
                let plain = s.queue.iter().take_while(|m| m.plain().is_some()).count();
                let count = if merge { plain.max(1) } else { 1 };
                next = Next::Turn(s.queue.drain(..count).collect());
            }
        });
        next
    }

    /// 等到輸入有誤，回傳原因；輸入正常時永遠不返回。
    pub async fn invalid(&self) -> String {
        self.wait(|s| s.invalid.is_some()).await;
        self.0.borrow().invalid.clone().unwrap_or_default()
    }

    /// 取出排隊中的一般訊息，併入進行中的回合；命令留在佇列。
    pub fn take_plain(&self) -> Vec<Message> {
        let mut taken = Vec::new();
        self.0.send_modify(|s| taken = s.queue.extract_if(.., |m| m.plain().is_some()).collect());
        taken
    }

    async fn wait(&self, ready: impl FnMut(&State) -> bool) {
        // 傳送端是 `self`，不會先關閉。
        let _ = self.0.subscribe().wait_for(ready).await;
    }
}

/// 訊息的文字，依序。
pub fn texts(messages: &[Message]) -> Vec<String> {
    messages.iter().filter_map(|m| if let Content::Text(texts) = &m.content { Some(texts.clone()) } else { None }).flatten().collect()
}

/// 逐行讀到結束；遇到錯誤即停止並回傳原因。
fn read_lines(source: impl Read, mut each: impl FnMut(Line)) -> Option<String> {
    let mut source = BufReader::new(source);
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        match source.read_until(b'\n', &mut bytes) {
            Ok(0) => return None,
            Ok(_) => {}
            Err(e) => return Some(format!("Error: failed to read stdin: {e}")),
        }
        match parse(&String::from_utf8_lossy(&bytes)) {
            Line::Invalid(reason) => return Some(reason),
            line => each(line),
        }
    }
}

fn parse(line: &str) -> Line {
    let line = line.strip_prefix('\u{feff}').unwrap_or(line).trim_end_matches(['\n', '\r']);
    if line.trim().is_empty() {
        return Line::Ignored;
    }
    match serde_json::from_str::<Value>(line) {
        Err(_) => malformed(line, "SyntaxError"),
        Ok(Value::Null) => malformed(line, "TypeError"),
        Ok(value) => match value["type"].as_str() {
            Some("user") => user(&value),
            Some("control_request") => control(&value),
            _ => Line::Ignored,
        },
    }
}

/// 與 Claude Code 逐字相同；字數以 UTF-16 計，不印出內容。
fn malformed(line: &str, kind: &str) -> Line {
    static TYPE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""type"\s*:\s*"([A-Za-z0-9_-]{1,64})""#).expect("固定的樣式"));
    let named = TYPE.captures(line).map_or("unknown", |c| c.get(1).map_or("unknown", |m| m.as_str()));
    Line::Invalid(format!("Error parsing streaming input line (type={named}, {} chars): {kind}", line.encode_utf16().count()))
}

fn user(value: &Value) -> Line {
    let message = &value["message"];
    if message["role"] != "user" {
        let role = message["role"].as_str().unwrap_or("undefined");
        return Line::Invalid(format!("Error: Expected message role 'user', got '{role}'"));
    }
    let content = match &message["content"] {
        Value::Null => Content::Text(vec![NO_CONTENT.to_string()]),
        Value::String(text) => text_content(vec![text.clone()]),
        Value::Array(blocks) => block_content(blocks),
        _ => return Line::Invalid("Error: Expected message content to be a string or an array of content blocks".to_string()),
    };
    let uuid = value["uuid"].as_str().map(str::to_string);
    Line::User(Message { content, raw: message.clone(), uuid })
}

fn block_content(blocks: &[Value]) -> Content {
    let mut texts = Vec::new();
    for block in blocks {
        match (block["type"].as_str(), block["text"].as_str()) {
            (Some("text"), Some(text)) => texts.push(text.to_string()),
            (kind, _) => return Content::Unsupported(kind.unwrap_or("unknown").to_string()),
        }
    }
    text_content(texts)
}

fn text_content(mut texts: Vec<String>) -> Content {
    texts.retain(|t| !t.is_empty());
    if texts.is_empty() {
        Content::Text(vec![NO_CONTENT.to_string()])
    } else if texts.iter().all(|t| t.trim().is_empty()) {
        Content::Blank
    } else {
        Content::Text(texts)
    }
}

/// 明確回覆不支援，否則主控端會一直等待；格式與 Claude Code 收到不認得的請求時相同。
fn control(value: &Value) -> Line {
    let Some(id) = value["request_id"].as_str() else { return Line::Ignored };
    let subtype = value["request"]["subtype"].as_str().unwrap_or("undefined");
    Line::Control(json!({"type": "control_response", "response": {
        "subtype": "error",
        "request_id": id,
        "error": format!("Unsupported control request subtype: {subtype}"),
        "error_code": "unsupported_request",
    }}))
}

#[cfg(test)]
mod tests;

//! 提示的內容：參數、工具說明，以及過長時省略中間的部分。

use crate::prompt_text::{fold_rows, Row, INDENT};
use serde_json::Value;

/// 值與說明的續行縮排；比 [`INDENT`] 深，續行才不會被看成另一個參數。
pub(super) const CONTINUATION: &str = "      ";
/// 單一值最多顯示的行數；超過時只留前後各一半（FR-307-07）。
const VALUE_LINES: usize = 1000;

/// 依終端寬度排好的內容。
pub(super) struct Body {
    pub lines: Vec<String>,
    /// 有內容被省略。
    pub omitted: bool,
    pub width: usize,
}

impl Body {
    pub fn new(width: usize) -> Self {
        Self { lines: Vec::new(), omitted: false, width }
    }

    /// 加入完整的內容。
    pub fn push(&mut self, rows: Vec<Row>) {
        self.lines.extend(rows.into_iter().map(|row| row.text));
    }

    /// 加入一個值、一份檔案內容或一份差異：超過 [`VALUE_LINES`] 行時省略中間。
    pub fn push_limited(&mut self, mut rows: Vec<Row>) {
        if rows.len() <= VALUE_LINES {
            return self.push(rows);
        }
        let tail = rows.split_off(rows.len() - VALUE_LINES / 2);
        let hidden = rows.split_off(VALUE_LINES / 2);
        let chars: usize = hidden.iter().map(|row| row.chars).sum();
        self.push(rows);
        // 縮排少於任何內容，內容中的相同文字不會出現在這一欄。
        self.lines.push(format!("  … {} lines ({chars} characters) not shown …", hidden.len()));
        self.push(tail);
        self.omitted = true;
    }

    /// 程式自己的一行說明。
    pub fn note(&mut self, text: &str) {
        self.lines.push(format!("{INDENT}{text}"));
    }

    /// 所有參數，一個一行。
    pub fn parameters(&mut self, tool: &str, args: &Value) {
        match args {
            Value::Null => self.note("(no parameters)"),
            Value::Object(map) if map.is_empty() => self.note("(no parameters)"),
            Value::Object(map) => {
                let mut fields: Vec<_> = map.iter().collect();
                if tool == "webfetch" {
                    fields.sort_by_key(|(key, _)| ["url", "prompt"].iter().position(|k| k == key).unwrap_or(2));
                }
                for (key, value) in fields {
                    match requested_url(tool, key, value) {
                        Some(url) => self.push(fold_rows(&format!("{INDENT}url: "), &url, CONTINUATION, self.width)),
                        None => self.parameter(key, value),
                    }
                }
            }
            other => self.field("(arguments)", &shown_value(other)),
        }
    }

    /// 一個參數。
    pub fn parameter(&mut self, key: &str, value: &Value) {
        self.field(&shown_key(key), &shown_value(value));
    }

    /// MCP server 提供的工具說明。
    pub fn about(&mut self, text: &str) {
        self.field("About", text);
    }

    /// `鍵: 值`；鍵一律完整，只有值會省略。
    fn field(&mut self, key: &str, value: &str) {
        let mut key = fold_rows(INDENT, &format!("{key}: "), CONTINUATION, self.width);
        let last = key.pop().unwrap_or_default().text;
        self.push(key);
        self.push_limited(fold_rows(&last, value, CONTINUATION, self.width));
    }
}

/// `webfetch` 實際請求的網址：解析時會去掉換行、化簡 `..`、轉換網域名稱。解析失敗時是原文。
fn requested_url(tool: &str, key: &str, value: &Value) -> Option<String> {
    let url = value.as_str().filter(|_| tool == "webfetch" && key == "url")?;
    Some(reqwest::Url::parse(url).map_or_else(|_| url.to_string(), String::from))
}

/// 可能被看成別的東西的鍵加上引號：含一般識別字以外的字元，或與程式的 `About:` 同名。
fn shown_key(key: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_-.$".contains(c);
    if !key.is_empty() && key != "About" && key.chars().all(plain) {
        key.to_string()
    } else {
        Value::from(key).to_string()
    }
}

fn shown_value(value: &Value) -> String {
    match value {
        Value::String(text) if text.is_empty() => "(empty)".to_string(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

# SA-315（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-315（High）：MCP 工具結果的輸出上限（REQ-294 FR-294-04、05）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd`（分支 `SA-315-swe-ommd`，已建好）。

## 需求
- 成功結果的文字超過 50,000 字元，或估計超過 `MAX_MCP_OUTPUT_TOKENS`（預設 25,000）時存檔，模型只收到大小、路徑與開頭預覽。
- 工具宣告 `anthropic/maxResultSizeChars` 時改用該值，最高 500,000。
- 錯誤結果超過 11,000 字元時，保留頭尾各 5,000 字元。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 7 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp/result_limit.rs`
```
//! MCP 工具結果的輸出上限（SA-315；REQ-294 FR-294-04、05）。

use crate::history::tokens_for_chars;
use crate::tool::output_limit::excerpt::{head_and_tail, saved_message, unsaved_message, PREVIEW_CHARS};
use crate::tool::output_limit::store::{Saved, ToolResults};
use crate::tool::output_limit::{self, OutputContext};
use serde_json::{json, Value};
use std::io::{self, Write};

const MAX_TOKENS_ENV: &str = "MAX_MCP_OUTPUT_TOKENS";
const DEFAULT_MAX_TOKENS: u64 = 25_000;
const DEFAULT_MAX_CHARS: usize = 50_000;
/// 工具宣告的上限最多採用這個值。
const MAX_DECLARED_CHARS: u64 = 500_000;
/// 每份存檔保留的量，與 Bash 相同。
const MAX_STORED_BYTES: usize = 64 * 1024 * 1024;

/// 多個文字區塊之間空一行。
const BLOCK_SEPARATOR: &str = "

";

/// 成功結果的上限。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    chars: usize,
    /// 工具宣告 `anthropic/maxResultSizeChars` 時不看 token 數。
    tokens: Option<u64>,
}

impl Limits {
    fn new(definition: &Value, env: Option<&str>) -> Self {
        let declared = definition["_meta"]["anthropic/maxResultSizeChars"].as_u64().filter(|n| *n > 0);
        if let Some(chars) = declared {
            return Self { chars: chars.min(MAX_DECLARED_CHARS) as usize, tokens: None };
        }
        let env = env.and_then(|v| v.trim().parse().ok()).filter(|n| *n > 0);
        Self { chars: DEFAULT_MAX_CHARS, tokens: Some(env.unwrap_or(DEFAULT_MAX_TOKENS)) }
    }

    /// 含圖片的結果只看字元數。
    fn exceeded(&self, chars: usize, has_image: bool) -> bool {
        let tokens = self.tokens.filter(|_| !has_image);
        chars > self.chars || tokens.is_some_and(|max| tokens_for_chars(chars as u64) > max)
    }

    /// 無法存檔時摘錄的長度上限；token 上限以每 token 4 字元換算。
    fn excerpt_chars(&self) -> usize {
        let tokens = self.tokens.and_then(|n| usize::try_from(n).ok()).unwrap_or(usize::MAX);
        self.chars.min(tokens.saturating_mul(4))
    }
}

/// 錯誤結果的文字：過長時只留頭尾。
pub(super) fn error_text(text: String) -> String {
    head_and_tail(&text).unwrap_or(text)
}

/// 成功結果的文字超過上限時存檔，並以大小、路徑與預覽取代；圖片等其他內容保留。
/// `name` 是工具的完整名稱。沒有 agent 環境時不處理。
pub(super) fn limit_success(name: &str, definition: &Value, result: Value) -> Value {
    let Some(context) = output_limit::current() else { return result };
    let env = std::env::var(MAX_TOKENS_ENV).ok();
    apply(&context, name, Limits::new(definition, env.as_deref()), result)
}

fn is_text(block: &Value) -> bool {
    block["type"] == "text"
}

fn apply(context: &OutputContext, name: &str, limits: Limits, mut result: Value) -> Value {
    let Some(blocks) = result["content"].as_array() else { return result };
    let texts: Vec<&str> = blocks.iter().filter(|b| is_text(b)).filter_map(|b| b["text"].as_str()).collect();
    let text = texts.join(BLOCK_SEPARATOR);
    let chars = text.chars().count();
    if !limits.exceeded(chars, blocks.iter().any(|b| b["type"] == "image")) {
        return result;
    }
    let message = match save(&context.results, name, &text) {
        Ok(saved) => saved_message(&saved, &text, PREVIEW_CHARS.min(limits.excerpt_chars())),
        Err(e) => unsaved_message(text.len() as u64, chars as u64, &e, &text, &text, limits.excerpt_chars()),
    };
    let mut content = vec![json!({"type": "text", "text": message})];
    content.extend(blocks.iter().filter(|b| !is_text(b)).cloned());
    result["content"] = Value::Array(content);
    // 結構化內容與文字重複；保留會把完整內容送給模型。
    if let Some(result) = result.as_object_mut() {
        result.remove("structuredContent");
    }
    result
}

fn save(results: &ToolResults, name: &str, text: &str) -> io::Result<Saved> {
    let stored = &text.as_bytes()[..text.len().min(MAX_STORED_BYTES)];
    let path = results.save(name, |file| file.write_all(stored))?;
    Ok(Saved { path, total_bytes: text.len() as u64, stored_bytes: stored.len() as u64 })
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp/result_limit/tests.rs`
```
use super::*;

#[test]
fn declared_size_replaces_the_defaults() {
    let tool = |n: u64| json!({"_meta": {"anthropic/maxResultSizeChars": n}});
    for (definition, env, chars, tokens) in [
        (json!({}), None, 50_000, Some(25_000)),
        (json!({}), Some("100"), 50_000, Some(100)),
        (json!({}), Some("0"), 50_000, Some(25_000)),
        (json!({}), Some("many"), 50_000, Some(25_000)),
        (tool(200_000), Some("100"), 200_000, None),
        (tool(900_000), None, 500_000, None),
        (tool(0), None, 50_000, Some(25_000)),
    ] {
        assert_eq!(Limits::new(&definition, env), Limits { chars, tokens }, "{definition} {env:?}");
    }
}

#[test]
fn images_are_exempt_from_the_token_limit_only() {
    let limits = Limits { chars: 50_000, tokens: Some(10) };
    assert!(limits.exceeded(1_000, false) && !limits.exceeded(1_000, true));
    assert!(limits.exceeded(50_001, true));
    assert_eq!(limits.excerpt_chars(), 40);
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa315_mcp_output_limit.rs`
```
//! SA-315（REQ-294 AC-294-07）：MCP 工具結果過長時存檔或只留頭尾。
#![cfg(target_os = "linux")]

mod d196_support;

use d196_support::Case;
use serde_json::json;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

/// 模型呼叫 `t` 伺服器的 `tool`，回傳它收到的結果。
fn call(tool: &str, text: &str, declared: Option<&str>) -> String {
    let mut server = json!({"type": "stdio", "command": "python3", "args": ["-I", FAKE]});
    if let Some(chars) = declared {
        server["env"] = json!({"FAKE_MCP_MAX_RESULT_CHARS": chars});
    }
    let case = Case::new("bypassPermissions").call(&format!("mcp__t__{tool}"), json!({"text": text}));
    case.put("home/.claude.json", &json!({"mcpServers": {"t": server}}).to_string());
    case.run().result
}

#[test]
fn long_result_is_saved() {
    let result = call("echo", &"中".repeat(60_000), None);
    assert!(result.contains("Output too large") && result.contains("/tool-results/mcp__t__echo-"), "{result}");
    assert_eq!(result.matches('中').count(), 2_000);
    assert!(!result.contains(char::REPLACEMENT_CHARACTER));
}

#[test]
fn result_at_the_limit_is_sent_in_full() {
    assert_eq!(call("echo", &"z".repeat(50_000), None).matches('z').count(), 50_000);
}

#[test]
fn declared_size_raises_the_limit() {
    assert_eq!(call("echo", &"z".repeat(60_000), Some("200000")).matches('z').count(), 60_000);
}

#[test]
fn long_error_keeps_both_ends() {
    let result = call("fail", &"中".repeat(60_000), None);
    assert!(result.contains("[50000 characters truncated]"), "{result}");
    assert_eq!(result.matches('中').count(), 10_000);
    assert!(!result.contains("tool-results"));
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp/mod.rs`（2 處，用 Edit）

1. 舊：
```
//! - `server_tool`: one tool of one server
```
新：
```
//! - `server_tool`: one tool of one server
//! - `result_limit`: size limits for tool results (REQ-294)
```

2. 舊：
```
mod resources;
mod server_tool;
```
新：
```
mod resources;
mod result_limit;
mod server_tool;
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp/server_tool.rs`（3 處，用 Edit）

1. 舊：
```
        self.session.call(&self.tool.server, self.tool.original(), args).await
```
新：
```
        let result = self.session.call(&self.tool.server, self.tool.original(), args).await?;
        Ok(limit_success(&self.tool.name, &self.tool.definition, result))
```

2. 舊：
```
use super::naming::NamedTool;
```
新：
```
use super::naming::NamedTool;
use super::result_limit::{error_text, limit_success};
```

3. 舊：
```
        return Err(anyhow!("MCP tool '{tool}' on server '{server}' returned an error: {}", content_text(&result)));
```
新：
```
        let text = error_text(content_text(&result));
        return Err(anyhow!("MCP tool '{tool}' on server '{server}' returned an error: {text}"));
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd/oh-my-moda/crates/oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py`（3 處，用 Edit）

1. 舊：
```
        return text("boom", True)
```
新：
```
        return text(args.get("text", "boom"), True)
```

2. 舊：
```
for n in ("echo", "fail", "sleep", "die")]
```
新：
```
for n in ("echo", "fail", "sleep", "die")]
        max_chars = os.environ.get("FAKE_MCP_MAX_RESULT_CHARS")
        if max_chars:
            tools[0]["_meta"] = {"anthropic/maxResultSizeChars": int(max_chars)}
```

3. 舊：
```
Tools: echo (returns text), fail (isError),
```
新：
```
FAKE_MCP_MAX_RESULT_CHARS env: if set, echo declares it as anthropic/maxResultSizeChars.
Tools: echo (returns text), fail (isError; text, default "boom"),
```

## 步驟 7：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^### MCP 伺服器的使用說明（SA-351 / REQ-314）}{### MCP 工具的輸出上限（SA-315）$n$n適用於 v0.11.0 起（尚未出版）。更早的版本把 MCP 工具的全部輸出送給模型。$n$n- **成功**：文字超過 50,000 字元，或估計超過 25,000 tokens 時，完整內容存成檔案，模型收到大小、路徑與開頭 2,000 字元。存檔位置、保留期與讀取權限同「Bash 輸出上限與存檔（SA-314）」。$n- **錯誤**：超過 11,000 字元時只留頭尾各 5,000 字元，不存檔。$n- 環境變數 `MAX_MCP_OUTPUT_TOKENS` 調整 token 上限；含圖片的結果不受它限制。$n- 工具可在 `_meta` 宣告 `anthropic/maxResultSizeChars`，以該字元數取代上述兩個上限，最多 500,000。$n$n（對應 REQ-294）$n${n}### MCP 伺服器的使用說明（SA-351 / REQ-314）}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd diff --stat docs/usage.md`，應為 11 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 8：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd commit -m 'SA-315: MCP 工具結果的輸出上限（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-ommd show --stat HEAD`（應為 7 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-315-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
c504228f3e87db35061e1ae7e995ccdd7ec02774；第 4 項原始輸出：

status --short：（無輸出）

show --stat HEAD：
```
commit c504228f3e87db35061e1ae7e995ccdd7ec02774
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 07:32:05 2026 +0800

    SA-315: MCP 工具結果的輸出上限（試跑）

 docs/usage.md                                      | 11 +++
 .../crates/oh-my-moda-agent/src/tool/mcp/mod.rs    |  2 +
 .../oh-my-moda-agent/src/tool/mcp/result_limit.rs  | 98 ++++++++++++++++++++++
 .../src/tool/mcp/result_limit/tests.rs             | 25 ++++++
 .../oh-my-moda-agent/src/tool/mcp/server_tool.rs   | 7 +-
 .../oh-my-moda-cli/tests/sa315_mcp_output_limit.rs | 46 ++++++++++
 .../tests/fixtures/fake_mcp_server.py              |  8 +-
 7 files changed, 193 insertions(+), 4 deletions(-)
```

未跑測試。

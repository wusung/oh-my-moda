//! D-138（REQ-276 FR-276-11）：`-p "/code-review"`（別名 `/review`，含 `ultra`）前景執行審查。
//!
//! 等審查完成才輸出 findings 並結束行程，不呼叫主模型。成功 exit 0；參數錯誤或
//! 審查失敗 exit 1，原因寫到 stderr，stdout 不出現審查結果文字。

use std::io::Write;

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::code_review::command::{self, Context};
use oh_my_moda_agent::code_review::git::ReviewEnv;
use oh_my_moda_agent::code_review::session;
use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use serde_json::{json, Value};
use uuid::Uuid;

/// `-p` 的輸出設定。
pub(super) struct Output<'a> {
    /// `text`、`json` 或 `stream-json`。
    pub format: &'a str,
    pub session_id: &'a str,
    /// 參數依序為 `is_error`、`subtype`、`result`。
    pub make_result: &'a dyn Fn(bool, &str, &str) -> Value,
}

/// prompt 是審查指令時執行審查並結束行程；否則（或 `disabled`：`--disable-slash-commands`）直接返回。
pub(super) async fn handle(prompt: &str, disabled: bool, agent: &Agent, out: Output<'_>) {
    if disabled {
        return;
    }
    match run(prompt, agent, &out).await {
        Some(Ok(findings)) => out.succeed(&findings),
        Some(Err(reason)) => out.fail(&reason),
        None => {}
    }
}

/// prompt 是審查指令時執行審查，回傳 findings 或失敗原因；否則回傳 `None`。
pub(super) async fn run(prompt: &str, agent: &Agent, out: &Output<'_>) -> Option<Result<String, String>> {
    registry::from_prompt(prompt).filter(|c| c.print == PrintKind::ForegroundReview)?;
    let mut words = prompt.split_whitespace();
    let name = words.next().unwrap_or_default();
    let tokens: Vec<&str> = words.collect();
    // 參數錯誤時審查沒有開始，不輸出 task 事件。
    if let Err(e) = command::validate(&tokens) {
        return Some(Err(e.to_string()));
    }

    let task_id = Uuid::new_v4().to_string();
    out.event(json!({
        "type": "system",
        "subtype": "task_started",
        "task_id": task_id,
        "description": name,
        "subagent_type": "general-purpose",
        "is_backgrounded": false,
        "task_type": "local_agent",
        "prompt": prompt,
        "session_id": out.session_id,
    }));
    let env = ReviewEnv::from_cwd();
    let claude_md = command::load_claude_md(&env);
    let ctx = Context { model: agent.model.clone(), env, state: session::global(), claude_md };
    let outcome = command::run(&ctx, &tokens).await;
    let (status, verb) = if outcome.is_ok() { ("completed", "finished") } else { ("failed", "failed") };
    out.event(json!({
        "type": "system",
        "subtype": "task_notification",
        "task_id": task_id,
        "status": status,
        "summary": format!("Agent \"{name}\" {verb}"),
        "session_id": out.session_id,
    }));
    let result = outcome.map(|(o, _)| o).map_err(|e| e.to_string());
    Some(result)
}

impl Output<'_> {
    /// 只有 `stream-json` 輸出過程事件；立即刷新，讓讀端在審查期間就看得到。
    fn event(&self, event: Value) {
        if self.format == "stream-json" {
            println!("{event}");
            let _ = std::io::stdout().flush();
        }
    }

    fn succeed(&self, findings: &str) -> ! {
        match self.format {
            "json" | "stream-json" => println!("{}", (self.make_result)(false, "success", findings)),
            _ => println!("{}", oh_my_moda_agent::terminal_text::for_stdout(findings)),
        }
        exit(0)
    }

    fn fail(&self, reason: &str) -> ! {
        if matches!(self.format, "json" | "stream-json") {
            println!("{}", (self.make_result)(true, "error_during_execution", reason));
        }
        eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(reason));
        exit(1)
    }
}

fn exit(code: i32) -> ! {
    let _ = std::io::stdout().flush();
    std::process::exit(code)
}

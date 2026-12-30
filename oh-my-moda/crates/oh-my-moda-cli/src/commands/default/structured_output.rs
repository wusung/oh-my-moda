//! `-p --json-schema` 的流程（SA-310／REQ-019）：登記 `StructuredOutput`、未呼叫時提醒一次、
//! 在 result 加上 `structured_output`。沒有 `--json-schema` 時每個函式都不改變行為。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_agent::tool::structured_output::{AttemptsExhausted, StructuredOutputTool, StructuredResult};
use oh_my_moda_cli::prompt_hook::{check, Checked, Notice};
use oh_my_moda_cli::turn_interrupt::{run_print_turn, session_key, TurnInterruptConfig, TurnInterrupted};
use serde_json::{json, Value};
use uuid::Uuid;

/// 與 Claude Code 逐字相同。
const ENFORCE: &str = "[structured-output-enforce] You MUST call the StructuredOutput tool to complete this request. Call this tool now.";

pub(super) struct StructuredOutput(Option<Request>);

struct Request {
    schema: Value,
    validator: jsonschema::Validator,
    result: StructuredResult,
}

impl StructuredOutput {
    /// schema 有問題時印出原因並以 1 結束；呼叫時還沒建立會話，也沒有任何請求。
    pub(super) fn load(value: Option<&str>) -> Self {
        let Some(value) = value else { return Self(None) };
        match oh_my_moda_cli::json_schema::parse_schema(value) {
            Ok((schema, validator)) => Self(Some(Request { schema, validator, result: StructuredResult::default() })),
            Err(reason) => {
                eprintln!("Error: {}", oh_my_moda_agent::terminal_text::for_stderr(&reason));
                std::process::exit(1);
            }
        }
    }

    /// 在所有工具過濾之後呼叫：`--tools` 與代理的工具清單不影響這個工具（FR-019-03）。
    pub(super) fn register(&self, agent: &mut Agent) {
        if let Some(r) = &self.0 {
            agent.register_tool(StructuredOutputTool::new(r.schema.clone(), r.validator.clone(), r.result.clone()));
        }
    }

    /// 開始新的回合（stream-json 多輪輸入）。
    pub(super) fn reset(&self) {
        if let Some(r) = &self.0 {
            r.result.reset();
        }
    }

    /// 回合正常結束但還沒有結果，需要再提醒模型一次（FR-019-05）。
    fn needs_reminder(&self, turn: &anyhow::Result<String>) -> bool {
        turn.is_ok() && self.0.as_ref().is_some_and(|r| r.result.get().is_none())
    }

    /// 要印出的回答：有結構化結果時是它的 JSON 字串，否則是模型的文字。
    pub(super) fn answer(&self, text: String) -> String {
        self.0.as_ref().and_then(|r| r.result.get()).map_or(text, |output| output.to_string())
    }

    /// 在 `--output-format json`／`stream-json` 的 result 加上 `structured_output`。
    pub(super) fn decorate(&self, mut result: Value) -> Value {
        if let Some(r) = &self.0 {
            let failed = result["is_error"] == true;
            result["structured_output"] = r.result.get().filter(|_| !failed).unwrap_or(Value::Null);
        }
        result
    }
}

/// 執行 `-p` 的回合；沒有交出結果時再提醒一次。事件輸出每回合被取走，`reset_sink` 為第二個回合重新設定。
pub(super) async fn run_turns(
    agent: &mut Agent,
    prompts: Vec<String>,
    session: Option<uuid::Uuid>,
    structured: &StructuredOutput,
    reset_sink: impl Fn(&mut Agent),
) -> anyhow::Result<String> {
    let session_id = session_key(session);
    if let Some(hooks) = agent.prompt_hooks(session_id.clone(), None) {
        let mut cfg = TurnInterruptConfig::for_session(session_id.clone(), false);
        cfg.print = true;
        let mut remaining: Vec<String> = Vec::new();
        let mut last_full = String::new();
        for prompt in prompts {
            match check(&hooks, &prompt, &cfg, &|notice| {
                match notice {
                    Notice::Warning(w) => {
                        eprintln!("{}", strip_terminal_controls(&w));
                    }
                    Notice::Failure(_) => {
                        // -p 模式（cfg.print = true）：不於 stderr 顯示失敗訊息
                    }
                    Notice::System(s) => {
                        let s = strip_terminal_controls(&s);
                        let event = serde_json::json!({
                            "type": "system",
                            "subtype": "informational",
                            "content": format!("UserPromptSubmit says: {}", s),
                            "level": "warning",
                            "uuid": Uuid::new_v4(),
                            "session_id": session_id.clone(),
                        });
                        agent.emit_event(event);
                    }
                }
            }).await {
                Checked::Send(um) => {
                    remaining.push(um.text);
                    agent.hold_prompt_contexts(um.contexts);
                }
                Checked::Refused { message, restore: _ } => {
                    last_full = message;
                    // 被擋下的提示移除：不加入 remaining
                }
                Checked::Interrupted(source) => {
                    return Err(TurnInterrupted(source).into());
                }
            }
        }
        if remaining.is_empty() {
            // 全部被擋下：既有流程會印到 stdout、結束碼 0、is_error: false
            return Ok(last_full);
        }
        // 第二回合的 ENFORCE 不檢查 hook
        let turn = run_print_turn(agent, remaining, session_id.clone()).await;
        if !structured.needs_reminder(&turn) {
            return turn;
        }
        reset_sink(agent);
        run_print_turn(agent, vec![ENFORCE.to_string()], session_id).await
    } else {
        let turn = run_print_turn(agent, prompts, session_key(session)).await;
        if !structured.needs_reminder(&turn) {
            return turn;
        }
        reset_sink(agent);
        run_print_turn(agent, vec![ENFORCE.to_string()], session_key(session)).await
    }
}

/// 不符 schema 的次數用完：印出 result 或錯誤（FR-019-06）。其他錯誤回傳 `false`，由呼叫端處理。
pub(super) fn print_exhausted(error: &anyhow::Error, format: &str, make_result: &dyn Fn(bool, &str, &str) -> Value) -> bool {
    let Some(exhausted) = error.downcast_ref::<AttemptsExhausted>() else { return false };
    let message = exhausted.to_string();
    if matches!(format, "json" | "stream-json") {
        let mut result = make_result(true, "error_max_structured_output_retries", &message);
        result["errors"] = json!([message]);
        println!("{result}");
    } else {
        eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&message));
    }
    let _ = std::io::Write::flush(&mut std::io::stdout());
    true
}

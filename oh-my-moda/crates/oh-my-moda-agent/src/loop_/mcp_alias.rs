use oh_my_moda_model::traits::{Generation, ToolCall};

/// 把助手訊息的工具呼叫陣列寫入訊息清單（messages）與歷史紀錄（run 與 run_streaming 共用）。
/// MCP 工具在歷史檔中記為 `mcp__{server}__{tool_name}`（Claude Code 命名），
/// 以便用量 breakdown 能依伺服器歸因（REQ-081 FR-081-05 / AC-081-04）。
/// 名稱與個別工具同樣正規化（REQ-287）；個別工具本身已是此格式，原樣記錄。
/// 傳送到模型端的訊息（`messages`）維持原始工具名，不影響工具呼叫路由。
pub(super) fn rename_mcp_history_calls(
    messages: &mut Vec<Generation>,
    generation: &Generation,
) -> Generation {
    messages.push(Generation {
        thinking: generation.thinking.clone(),
        usage: None,
        text: generation.text.clone(),
        tool_calls: generation.tool_calls.clone(),
    });
    if !generation.tool_calls.iter().any(|tc| tc.name == "mcp") {
        return generation.clone();
    }
    let mut g = generation.clone();
    g.tool_calls = g.tool_calls.into_iter().map(|tc| {
        if tc.name == "mcp" {
            ToolCall {
                name: oh_my_moda_config::mcp_names::full_name(
                    tc.args.get("server_name").and_then(|v| v.as_str()).unwrap_or("mcp"),
                    tc.args.get("tool_name").and_then(|v| v.as_str()).unwrap_or("tool"),
                ),
                ..tc
            }
        } else {
            tc
        }
    }).collect();
    g
}

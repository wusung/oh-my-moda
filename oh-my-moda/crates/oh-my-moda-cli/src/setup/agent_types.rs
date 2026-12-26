/// SA-035：--agent 與 --agents 占位處理。
///
/// 在 `run` 之前根據 CLI 設定建立 AgentType：
/// - 未提供 `--agent` 時顯示 `Agent type: default`；
/// - `--agents` 為壞 JSON 或無效定義時，於 stderr 回報
///   `Error loading agent definitions: …` 並以非零退出碼結束（fail-fast，
///   先於 tokio 執行階段與模型存取，避免被模型守門遮蓋錯誤原因）。
///
/// 僅在頂層 `ommd` 執行時顯示；帶子命令（`ommd mcp list`…）不印，免污染
/// 子命令的機器可讀 stdout。
pub(crate) fn apply_agent_cli(args: &crate::Args) {
    use oh_my_moda_agent::subagent::SubagentManager;
    use std::io::Write;

    if args.command.is_some() {
        return;
    }

    let agent_type_name = args.agent.clone().unwrap_or_else(|| "default".to_string());
    if let Some(agents_input) = &args.agents {
        let settings = crate::setup::load_cli_settings(args, args.permission_prompts);
        let manager = SubagentManager::new(settings);
        if let Err(e) = manager.load_agent_types_from_json(agents_input, args.agents_file) {
            eprintln!("Error loading agent definitions: {e}");
            std::process::exit(1);
        }
    }
    println!("Agent type: {agent_type_name}");
    let _ = std::io::stdout().flush();
}

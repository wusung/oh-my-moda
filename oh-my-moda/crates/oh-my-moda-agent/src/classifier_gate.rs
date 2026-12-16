use crate::classifier::{Classifier, ClassifierError, ClassifierVerdict, summarize_args};
use crate::loop_::{AgenticLoop, LoopGuard, ToolPermission, should_show_permission_notification};
use crate::scratchpad::exempts_permission;
use oh_my_moda_config::permission::{classify_tool, decide, deny_read_hit, Decision};
use oh_my_moda_config::permission_gate::apply_gate;
use oh_my_moda_config::permission_rules::evaluate_rules;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::ToolCall;
use serde_json::Value;
use std::env;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

pub(crate) async fn classifier_gate(
    settings: &Settings,
    session_id: &str,
    tool_name: &str,
    tool_args: &Value,
    arg: &Option<String>,
    interactive: bool,
) -> ToolPermission {
    let classifier_model = settings
        .classifier_model()
        .unwrap_or_else(|| settings.model_name());
    let shown = match arg {
        Some(a) => format!("{tool_name}({a})"),
        None => tool_name.to_string(),
    };

    let classifier = match Classifier::new(settings) {
        Some(c) => c,
        None => {
            // 無法建構分類器（例如無端點/憑證）：fail-closed。
            return classifier_failed(
                tool_name,
                &classifier_model,
                interactive,
                &shown,
                Some(ClassifierError::Other("classifier client could not be constructed".to_string())),
            );
        }
    };

    let args_summary = summarize_args(tool_args);
    let outcome = classifier.classify(tool_name, &args_summary, session_id).await;

    match outcome.verdict {
        Some(ClassifierVerdict::Allow) => ToolPermission::Allow,
        Some(ClassifierVerdict::Deny) => ToolPermission::Deny(format!(
            "permission denied by classifier (model {classifier_model}): {shown}"
        )),
        None => {
            classifier_failed(tool_name, &classifier_model, interactive, &shown, outcome.error)
        }
    }
}

/// 組裝分類器失敗的 fail-closed 結果（FR-180-05 / FR-180-06）。
///
/// 互動：回傳 `ClassifierFailed`，由 `process_tool_call`/`run_streaming` 強制詢問
///（絕不自動核准，即使用戶設 `prompts=auto`）；非互動：直接 `Deny`，
/// 對應 `-p`/SDK 的 `is_error: true` + exit 1（REQ-124）。
fn classifier_failed(
    tool_name: &str,
    classifier_model: &str,
    interactive: bool,
    shown: &str,
    error: Option<ClassifierError>,
) -> ToolPermission {
    let category = match error {
        Some(ClassifierError::ModelNotFound) => "模型不存在",
        Some(ClassifierError::ServiceUnavailable) => "服務不可用",
        Some(ClassifierError::Timeout) => "逾時",
        Some(ClassifierError::ParseError) => "回應無法解析",
        Some(ClassifierError::Other(_)) | None => "其他失敗",
    };
    let guidance = "請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。";
    let detail = error.map(|e| e.to_string()).unwrap_or_else(|| "unknown".to_string());
    let msg = format!(
        "無法判定此動作的安全性（分類器模型：{classifier_model}）。失敗類別：{category}。{guidance} 動作：{shown}。錯誤：{detail}"
    );
    if interactive {
        ToolPermission::ClassifierFailed(msg)
    } else {
        ToolPermission::Deny(msg)
    }
}

/// REQ-180 FR-180-05(a)：分類器失敗時的強制互動詢問（模組級，供 `loop_` 呼叫）。
/// 與 `prompt_permission` 相同，但不檢查 `permissions.prompts`（不會因
/// `prompts=auto` 自動核准，也不會因 `prompts=deny` 自動拒絕），確保
/// 分類器失敗時 fail-closed、不靜默放行。非 TTY 時拒絕。
pub(crate) async fn prompt_permission_force(description: &str) -> anyhow::Result<bool> {
    if !std::io::stdin().is_terminal() {
        eprintln!(
            "classifier failed and stdin is not an interactive terminal; denying the tool call: {}",
            description
        );
        return Ok(false);
    }

    loop {
        println!("\nClassifier could not determine safety. Permission required for: {}", description);
        print!("Allow this action? [y/n]: ");
        let _ = std::io::stdout().flush();

        let read_result = tokio::task::spawn_blocking(move || -> std::io::Result<(usize, String)> {
            let mut input = String::new();
            let n = std::io::stdin().read_line(&mut input)?;
            Ok((n, input))
        }).await?;

        let input = match read_result {
            Ok((0, _)) => {
                eprintln!("stdin closed; denying permission by default");
                return Ok(false);
            }
            Ok((_, input)) => {
                if stdin_echo_suspended() {
                    print!("{input}");
                    let _ = std::io::stdout().flush();
                }
                input.trim().to_lowercase()
            }
            Err(_) => return Ok(false),
        };

        match input.as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => {
                println!("Please enter 'y' for yes or 'n' for no.");
            }
        }
    }
}

/// `stdin_echo_suspended` 複本：classifier_gate 模組獨立於 loop_，需自行判斷 ECHO 狀態。
fn stdin_echo_suspended() -> bool {
    if !std::io::stdin().is_terminal() {
        return false;
    }
    #[cfg(unix)]
    {
        let mut t: libc::termios = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut t) };
        rc == 0 && (t.c_lflag & libc::ECHO) == 0
    }
    #[cfg(not(unix))]
    {
        false
    }
}

/// 處理 `permission_gate` 回傳的 `ToolPermission`：Deny/NeedsPrompt/ClassifierFailed 時
/// 組裝訊息、紀錄、渲染；Allow 則放行。回傳 `Some(msg)` 表示已拒絕、呼叫端應 `return Ok(msg)`；
/// `None` 表示繼續執行工具。
pub(crate) async fn handle_permission_result(
    loop_: &mut AgenticLoop,
    tool_call: &ToolCall,
    permission: ToolPermission,
    render_tool_events: bool,
    guard: &mut LoopGuard,
    tool_results: &mut Vec<String>,
) -> anyhow::Result<Option<String>> {
    match permission {
        ToolPermission::Deny(msg) => {
            guard.record(&tool_call.name, &tool_call.args, &format!("denied: {msg}"));
            if render_tool_events && !(loop_.settings.permissions.prompts == PermissionPrompts::Auto) {
                crate::tool_render::render_tool_result(&msg, true);
            }
            tool_results.push(msg.clone());
            return Ok(Some(msg));
        }
        ToolPermission::NeedsPrompt(reason) => {
            let description = format!(
                "{}: {}",
                loop_.get_tool_description(&tool_call.name, &tool_call.args),
                reason
            );
            match loop_.prompt_permission(&description).await? {
                true => {}
                false => {
                    let denied_msg = format!("Permission denied (deny) for tool {}: {}", tool_call.name, description);
                    guard.record(&tool_call.name, &tool_call.args, &denied_msg);
                    if render_tool_events && !(loop_.settings.permissions.prompts == PermissionPrompts::Auto) {
                        crate::tool_render::render_tool_result(&denied_msg, true);
                    }
                    tool_results.push(denied_msg.clone());
                    return Ok(Some(denied_msg));
                }
            }
        }
        ToolPermission::ClassifierFailed(msg) => {
            // REQ-180 FR-180-05(c)：分類器失敗不可自動核准，不得放寬為放行。
            let description = format!(
                "{}: {}",
                loop_.get_tool_description(&tool_call.name, &tool_call.args),
                msg
            );
            match crate::classifier_gate::prompt_permission_force(&description).await? {
                true => {}
                false => {
                    let denied_msg = format!("Permission denied (deny) for tool {}: {}", tool_call.name, description);
                    guard.record(&tool_call.name, &tool_call.args, &denied_msg);
                    if render_tool_events {
                        crate::tool_render::render_tool_result(&denied_msg, true);
                    }
                    tool_results.push(denied_msg.clone());
                    return Ok(Some(denied_msg));
                }
            }
        }
        ToolPermission::Allow => {}
    }
    Ok(None)
}

/// REQ-180：評估分類器失敗後的 fail-closed 動作。
/// 回傳 `Ok(None)` 表示繼續執行；`Ok(Some(denied_msg))` 表示拒絕，呼叫端應
/// 紀錄、渲染、回調並 `continue`。
pub(crate) async fn resolve_classifier_failed(
    loop_: &mut AgenticLoop,
    tool_call: &ToolCall,
    msg: &str,
) -> anyhow::Result<Option<String>> {
    let description = format!(
        "{}: {}",
        loop_.get_tool_description(&tool_call.name, &tool_call.args),
        msg
    );
    let granted = if should_show_permission_notification(
        &loop_.settings.permissions.mode,
        &loop_.settings.permissions.prompts,
    ) {
        crate::classifier_gate::prompt_permission_force(&description).await?
    } else {
        false
    };
    if granted {
        Ok(None)
    } else {
        Ok(Some(format!(
            "Permission denied (deny) for tool {}: {}",
            tool_call.name, description
        )))
    }
}

/// 權限閘門（SA-153）：評估規則 + 模式矩陣，回傳 Allow / Deny / NeedsPrompt / ClassifierFailed。
/// 從 `loop_::permission_gate` 遷出（模組化，REQ-180 Auto mode 經分類器）。
pub(crate) async fn permission_gate(
    settings: &Settings,
    session_id: &str,
    scratchpad_dir: Option<&Path>,
    tool_name: &str,
    tool_args: &Value,
) -> ToolPermission {
    let mapped = oh_my_moda_hooks::claude_tool_name(tool_name);
    let arg = main_tool_arg(tool_name, tool_args);
    let shown = match &arg {
        Some(a) => format!("{mapped}({a})"),
        None => mapped.clone(),
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let home = std::env::var_os("HOME").map(PathBuf::from);

    // denyRead 軟檢查（FR-153-18 Phase 1）：僅 Bash、僅在 settings 可解析時生效。
    if tool_name == "bash" && !settings.permissions_fail_closed {
        if let Some(cmd) = tool_args.get("command").and_then(Value::as_str) {
            if let Some(hit) = deny_read_hit(
                cmd,
                &settings.sandbox.filesystem.deny_read,
                &cwd,
                home.as_deref(),
            ) {
                return ToolPermission::Deny(format!(
                    "permission denied by settings: {shown} matched sandbox.filesystem.denyRead (soft boundary, not OS-enforced): {hit}"
                ));
            }
        }
    }

    let (mode, prompts) = apply_gate(
        settings.permissions.mode,
        settings.permissions.prompts,
        &settings.disable_bypass_gate,
        &settings.disable_auto_gate,
    ); // REQ-173: gate before decide()
    let rule = evaluate_rules(
        &settings.permissions.allow,
        &settings.permissions.ask,
        &settings.permissions.deny,
        &mapped,
        arg.as_deref(),
    );
    let class = classify_tool(tool_name, tool_args, &cwd, home.as_deref());
    let interactive = std::io::stdin().is_terminal();
    // REQ-197-02：scratchpad 內路徑免權限提示（deny 規則仍優先）。
    let scratchpad_allow = exempts_permission(scratchpad_dir, &rule, arg.as_deref());
    match decide(
        mode,
        prompts,
        interactive,
        class,
        &rule,
        settings.permissions_fail_closed,
        settings.fail_closed_source.as_deref(),
        &shown,
    ) {
        Decision::Deny { reason } => ToolPermission::Deny(reason),
        _ if scratchpad_allow => ToolPermission::Allow,
        Decision::Allow => {
            // Auto mode：放行前必須經過權限分類器（REQ-180）。
            if matches!(mode, PermissionMode::Auto) {
                return classifier_gate(settings, session_id, tool_name, tool_args, &arg, interactive).await;
            }
            ToolPermission::Allow
        }
        Decision::Prompt { reason } => ToolPermission::NeedsPrompt(reason),
    }
}

/// Main argument of a tool used for deny-rule pattern matching
/// (Bash→command, Write/Edit/Read→path). Other tools have no main argument.
fn main_tool_arg(tool_name: &str, args: &Value) -> Option<String> {
    let key = match tool_name {
        "bash" => "command",
        "write" | "edit" | "read" => "path",
        _ => return None,
    };
    args.get(key).and_then(Value::as_str).map(str::to_string)
}

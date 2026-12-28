use std::env;
use std::process::Command;
use serde_json::{json, Value};
use regex::Regex;

/// 解析測試用 herdr 執行檔路徑。優先讀環境變數 `OMMD_HERDR_CMD`；
/// 未設定則回傳預設 `"herdr"`，讓測試能直接指定假 herdr 絕對路徑，
/// 不靠 PATH 注入，避免呼叫到真實 herdr 開出測試 tab。
fn herdr_cmd() -> Command {
    match env::var("OMMD_HERDR_CMD") {
        Ok(cmd) if !cmd.is_empty() => oh_my_moda_config::env::subprocess::sensitive_command(cmd),
        _ => oh_my_moda_config::env::subprocess::sensitive_command("herdr"),
    }
}

pub fn list_instances() -> Value {
    let output = herdr_cmd()
        .args(&["pane", "list", "--workspace", "wD", "--json"])
        .output()
        .expect("Failed to execute herdr pane list");

    if !output.status.success() {
        return json!({
            "error": format!("herdr pane list failed: {}", String::from_utf8_lossy(&output.stderr))
        });
    }

    let response: Value = serde_json::from_slice(&output.stdout).unwrap_or(json!({}));
    let root_pane = response.get("result").and_then(|v| v.get("root_pane"));

    // pane_id 從 .result.root_pane 下的各 pane 物件取得（與 start_instance 的 tab create 輸出一致）
    let panes: &[Value] = match root_pane {
        Some(Value::Array(items)) => items,
        Some(root @ Value::Object(_)) => std::slice::from_ref(root),
        _ => response
            .get("result")
            .and_then(|v| v.get("panes"))
            .and_then(|v| v.as_array())
            .map(|v| v as &[Value])
            .unwrap_or(&[] as &[Value]),
    };

    let mut instances = Vec::new();
    for pane in panes {
        if let Value::Object(pane) = pane {
            let pane_id = pane.get("pane_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let tab_label = pane.get("tab_label").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let agent_name = pane.get("agent_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let status = pane.get("status").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();

            instances.push(json!({
                "pane_id": pane_id,
                "tab_label": tab_label,
                "agent_name": agent_name,
                "status": status,
            }));
        }
    }

    json!(instances)
}

pub fn start_instance(label: &str) -> Value {
    // Validate label format
    let swe_re = Regex::new(r"^swe-\d+$").unwrap();
    let valid_labels = ["lead", "pm", "platform", "sa", "coordinator", "patrol", "watchdog"];

    if !swe_re.is_match(label) && !valid_labels.contains(&label) {
        return json!({
            "error": format!("Invalid label: {}. Supported labels: swe-<N>, lead, pm, platform, sa, coordinator, patrol, watchdog", label)
        });
    }

    // Fixed pane IDs for non-swe labels
    let fixed_pane_id = match label {
        "lead" => "wD:pT",
        "pm" => "wD:pW",
        "sa" => "wD:p18",
        "platform" => "wD:pZ",
        "coordinator" => "wD:p12",
        "patrol" => "wD:p1A",
        "watchdog" => "wD:p2H",
        _ => "", // swe-<N> will create new tab
    };

    if !fixed_pane_id.is_empty() {
        // Check if pane exists
        let output = herdr_cmd()
            .args(&["pane", "get", fixed_pane_id])
            .output()
            .expect("Failed to execute herdr pane get");

        if !output.status.success() {
            return json!({
                "error": format!("Pane {} not found or herdr error: {}", fixed_pane_id, String::from_utf8_lossy(&output.stderr))
            });
        }

        // Restart moda in the pane
        let output = herdr_cmd()
            .args(&["pane", "run", fixed_pane_id, "moda"])
            .output()
            .expect("Failed to execute herdr pane run");

        if !output.status.success() {
            return json!({
                "error": format!("Failed to start moda in pane {}: {}", fixed_pane_id, String::from_utf8_lossy(&output.stderr))
            });
        }

        return json!({
            "pane_id": fixed_pane_id,
            "status": "started"
        });
    }

    // Handle swe-<N> case: create new tab
    let output = herdr_cmd()
        .args(&["tab", "create", "--workspace", "wD", "--label", label, "--cwd", "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda"])
        .output()
        .expect("Failed to execute herdr tab create");

    if !output.status.success() {
        return json!({
            "error": format!("Failed to create tab for label {}: {}", label, String::from_utf8_lossy(&output.stderr))
        });
    }

    // Extract pane_id from JSON output (herdr 回傳於 .result.root_pane.pane_id)
    let tab_info: Value = serde_json::from_slice(&output.stdout).unwrap_or(json!({}));
    let pane_id = tab_info
        .get("result")
        .and_then(|v| v.get("root_pane"))
        .and_then(|v| v.get("pane_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    if pane_id.is_empty() {
        return json!({
            "error": format!("Failed to extract pane_id from tab creation output for label {}", label)
        });
    }

    // Start moda in the new pane
    let output = herdr_cmd()
        .args(&["pane", "run", &pane_id, "moda"])
        .output()
        .expect("Failed to execute herdr pane run");

    if !output.status.success() {
        return json!({
            "error": format!("Failed to start moda in pane {}: {}", pane_id, String::from_utf8_lossy(&output.stderr))
        });
    }

    json!({
        "pane_id": pane_id,
        "status": "started"
    })
}

pub fn stop_instance(pane_id: &str) -> Value {
    // Validate pane_id format
    let pane_re = Regex::new(r"^wD:p[A-Z0-9]+$").unwrap();
    if !pane_re.is_match(pane_id) {
        return json!({
            "error": format!("Invalid pane_id format: {}. Expected format: wD:p[A-Z0-9]+", pane_id)
        });
    }

    // Check if pane exists
    let output = herdr_cmd()
        .args(&["pane", "get", pane_id])
        .output()
        .expect("Failed to execute herdr pane get");

    if !output.status.success() {
        return json!({
            "error": format!("Pane {} not found or herdr error: {}", pane_id, String::from_utf8_lossy(&output.stderr))
        });
    }

    // Stop the agent (send ESC to interrupt)
    let output = herdr_cmd()
        .args(&["agent", "send-keys", pane_id, "esc"])
        .output()
        .expect("Failed to execute herdr agent send-keys");

    if !output.status.success() {
        return json!({
            "error": format!("Failed to stop agent in pane {}: {}", pane_id, String::from_utf8_lossy(&output.stderr))
        });
    }

    json!({
        "pane_id": pane_id,
        "status": "stopped"
    })
}

pub fn restart_instance(pane_id: &str) -> Value {
    // First stop the instance
    let stop_result = stop_instance(pane_id);
    if stop_result.get("error").is_some() {
        return stop_result;
    }

    // Then start moda in the pane
    let output = herdr_cmd()
        .args(&["pane", "run", pane_id, "moda"])
        .output()
        .expect("Failed to execute herdr pane run");

    if !output.status.success() {
        return json!({
            "error": format!("Failed to restart moda in pane {}: {}", pane_id, String::from_utf8_lossy(&output.stderr))
        });
    }

    json!({
        "pane_id": pane_id,
        "status": "restarted"
    })
}

#[cfg(test)]
mod tests;

pub fn logs_instance(pane_id: &str) -> Value {
    // Validate pane_id format
    let pane_re = Regex::new(r"^wD:p[A-Z0-9]+$").unwrap();
    if !pane_re.is_match(pane_id) {
        return json!({
            "error": format!("Invalid pane_id format: {}. Expected format: wD:p[A-Z0-9]+", pane_id)
        });
    }

    // Get agent logs (recent 50 lines)
    let output = herdr_cmd()
        .args(&["agent", "read", pane_id, "--source", "recent-unwrapped", "--lines", "50"])
        .output()
        .expect("Failed to execute herdr agent read");

    if !output.status.success() {
        return json!({
            "error": format!("Failed to read logs for pane {}: {}", pane_id, String::from_utf8_lossy(&output.stderr))
        });
    }

    let logs = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = logs.lines().collect();

    json!({
        "pane_id": pane_id,
        "lines": lines
    })
}
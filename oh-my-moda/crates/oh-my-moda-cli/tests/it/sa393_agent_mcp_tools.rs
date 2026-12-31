//! SA-393 第 1 個 commit：子代理 `disallowedTools` 生效，工具清單支援 `mcp__<伺服器>`。
//! 主會話以 `--mcp-config` 設定 `ses`；檢查子代理請求的工具清單。

use crate::sa305_support::stub;
use crate::sa381_agent_files::{agent_call, dirs, is_sub, project_agent, run, sub_count, text, tool_names};
use serde_json::json;

const SES: &str = "ses";

/// 寫 `--mcp-config` 檔案（伺服器 `ses` 提供單一工具 `ping`），回傳路徑。
/// `STUB_LOG` 指向 work 目錄，讓假伺服器能把收到的請求寫入 log（不設會在 initialize 時結束）。
fn mcp_config(work: &std::path::Path) -> std::path::PathBuf {
    let config = work.join("mcp.json");
    let mut env = json!({"STUB_PAGES": "[[\"ping\"]]"});
    env["STUB_LOG"] = json!(work.join("mcp.log").to_string_lossy());
    std::fs::write(
        &config,
        json!({"mcpServers": {SES: stub(env)}}).to_string(),
    )
    .unwrap();
    config
}

/// 建立專案代理 `zt`（`extra` 為 frontmatter 的 `tools`／`disallowedTools` 行），
/// 主會話以 `--mcp-config` 啟動 `ses`，腳本委派一次子代理後結束。
fn run_zt(extra: &str) -> crate::sa381_agent_files::Run {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", extra);
    let config = mcp_config(work.path());
    run(
        &["--mcp-config", config.to_str().unwrap()],
        home.path(),
        work.path(),
        &json!({}),
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
    )
}

fn sub_has_ping(req: &serde_json::Value) -> bool {
    tool_names(req).iter().any(|n| n == "mcp__ses__ping")
}

fn sub_request(run: &crate::sa381_agent_files::Run) -> &serde_json::Value {
    run.requests
        .iter()
        .find(|q| is_sub(q))
        .unwrap_or_else(|| panic!("應有子代理請求；stderr={}", run.stderr))
}

/// 主會話第一個請求必須含 `mcp__ses__ping`，否則主會話根本沒拿到 MCP 工具，子代理檢查等於沒意義。
fn main_has_ping(run: &crate::sa381_agent_files::Run) -> bool {
    run.requests
        .first()
        .map_or(false, |r| tool_names(r).contains(&"mcp__ses__ping".to_string()))
}

/// 建立專案代理 `zt`（`extra` 為 frontmatter 的 `tools`／`disallowedTools` 行），
/// 主會話以 `--mcp-config` 啟動 `ses`，腳本委派一次子代理後結束。
/// 回傳前斷言主會話第一個請求已提供 `mcp__ses__ping`（對照：否則伺服器未啟動，子代理結果不可解讀）。
fn run_zt(extra: &str) -> crate::sa381_agent_files::Run {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", extra);
    let config = mcp_config(work.path());
    let r = run(
        &["--mcp-config", config.to_str().unwrap()],
        home.path(),
        work.path(),
        &json!({}),
        vec![agent_call("zt"), text("SUB-OK"), text("end")],
    );
    assert!(
        main_has_ping(&r),
        "主會話第一個請求應提供 mcp__ses__ping（伺服器未啟動）；stderr={}",
        r.stderr
    );
    r
}

/// 沒寫 `tools`（空＝全部工具）：子代理請求含 `mcp__ses__ping`。
#[test]
fn empty_tools_offers_all_of_ses() {
    let r = run_zt("");
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1);
    assert!(
        sub_has_ping(sub_request(&r)),
        "未列 tools 時應提供 mcp__ses__ping；stderr={}",
        r.stderr
    );
}

/// `tools: Read`：子代理請求不含 `mcp__ses__ping`。
#[test]
fn read_only_tools_hides_ses() {
    let r = run_zt("tools: Read\n");
    assert!(r.success, "stderr={}", r.stderr);
    assert!(!sub_has_ping(sub_request(&r)), "tools: Read 時不應提供 mcp__ses__ping；stderr={}", r.stderr);
}

/// `tools: Read, mcp__ses`：伺服器前綴涵蓋該伺服器全部工具。
#[test]
fn mcp_server_prefix_in_tools_allows_all_of_ses() {
    let r = run_zt("tools: Read, mcp__ses\n");
    assert!(r.success, "stderr={}", r.stderr);
    assert!(
        sub_has_ping(sub_request(&r)),
        "mcp__ses 應涵蓋 mcp__ses__ping；stderr={}",
        r.stderr
    );
}

/// `tools: Read, mcp__ses__ping`：只剩這兩個工具。
#[test]
fn exact_mcp_tool_in_tools_keeps_only_those() {
    let r = run_zt("tools: Read, mcp__ses__ping\n");
    assert!(r.success, "stderr={}", r.stderr);
    let names = tool_names(sub_request(&r));
    assert_eq!(
        names,
        vec!["mcp__ses__ping".to_string(), "read".to_string()]
    );
}

/// `disallowedTools: mcp__ses`：該伺服器工具全移除。
#[test]
fn disallowed_mcp_server_removes_ses_tools() {
    let r = run_zt("disallowedTools: mcp__ses\n");
    assert!(r.success, "stderr={}", r.stderr);
    assert!(
        !sub_has_ping(sub_request(&r)),
        "disallowedTools: mcp__ses 時不應提供 mcp__ses__ping；stderr={}",
        r.stderr
    );
}

/// 未寫 `tools` ＋ `disallowedTools: Bash`：child 沒有 bash，仍有 read 與 mcp__ses__ping。
#[test]
fn empty_tools_with_disallowed_bash_keeps_read_and_ses() {
    let r = run_zt("disallowedTools: Bash\n");
    assert!(r.success, "stderr={}", r.stderr);
    let names = tool_names(sub_request(&r));
    assert!(!names.iter().any(|n| n == "bash"), "disallowedTools: Bash 時不應提供 bash；stderr={}", r.stderr);
    assert!(names.iter().any(|n| n == "read"), "未寫 tools 時仍應提供 read；stderr={}", r.stderr);
    assert!(sub_has_ping(sub_request(&r)), "未寫 tools 時仍應提供 mcp__ses__ping；stderr={}", r.stderr);
}

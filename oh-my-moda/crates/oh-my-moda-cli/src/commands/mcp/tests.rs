use super::*;
use std::env;
use std::path::{Path, PathBuf};
use std::sync::MutexGuard;
use tempfile::TempDir;

/// 在臨時工作目錄中執行測試本體，避免污染使用者的實際 ~/.claude/mcp.json 與 .mcp.json。
/// D-053：local scope 寫 ~/.ommd.json，本檔一律用 project scope；local 的測試在 crate tests/（HOME 為 tempdir）。
/// 閉包內可自行建立 tokio Runtime 並 `block_on` 需要非同步的子命令（add/list/get 均為 async）。
/// `TEST_CWD_MUTEX`（定義於 mod.rs）序列化行程全域 `env::current_dir()` 的變更，
/// 與 `add_json` 測試共用，避免 bin 目標內並行測試賽跑。
fn with_tmp_cwd<F>(f: F)
where
    F: FnOnce(&Path),
{
    // 宣告順序不可對調：區域變數反向 drop，須先還原目錄再刪暫存目錄。
    let tmp = TempDir::new().expect("建立臨時目錄失敗");
    let _cwd = CwdGuard::enter(tmp.path());
    f(tmp.path());
}

/// 持有 `TEST_CWD_MUTEX` 並切換目前目錄；離開範圍（含 panic）時先還原目錄，再釋放鎖。
pub(super) struct CwdGuard {
    prev: PathBuf,
    _lock: MutexGuard<'static, ()>,
}

impl CwdGuard {
    pub(super) fn enter(dir: &Path) -> Self {
        // 先取鎖再讀目前目錄，否則可能讀到別的測試的暫存目錄。
        let lock = super::TEST_CWD_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let prev = env::current_dir().expect("讀取目前目錄失敗");
        env::set_current_dir(dir).expect("切換目前目錄失敗");
        Self { prev, _lock: lock }
    }
}

impl Drop for CwdGuard {
    fn drop(&mut self) {
        let _ = env::set_current_dir(&self.prev);
    }
}

/// AC-066-01：`ommd mcp add test-stdio -- node -v` 註冊 stdio 伺服器後，
/// `ommd mcp list` 的輸出中包含 `test-stdio`；list 本身不得崩潰。
#[test]
fn add_then_list_shows_server() {
    with_tmp_cwd(|cwd| {
        let rt = tokio::runtime::Runtime::new().expect("建立 tokio 執行緒池失敗");
        rt.block_on(async {
            super::add::run(
                "test-stdio".to_string(),
                "node".to_string(),
                vec!["-v".to_string()],
                "stdio".to_string(),
                "project".to_string(),
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .await
            .expect("mcp add 應成功註冊 stdio 伺服器");
            let servers = super::config::list_all(cwd).expect("讀取設定檔").servers;
            assert!(
                servers.iter().any(|(_, name, _)| name == "test-stdio"),
                "mcp list 應顯示 test-stdio：{servers:?}"
            );
            super::list::run().await.expect("mcp list 不得崩潰");
        });
    });
}

/// AC-066-02：移除後 `ommd mcp get` 必須回傳非零並包含「找不到」。
#[test]
fn remove_then_get_not_found() {
    with_tmp_cwd(|cwd| {
        let rt = tokio::runtime::Runtime::new().expect("建立 tokio 執行緒池失敗");
        rt.block_on(async {
            super::add::run(
                "sentry".to_string(),
                "https://mcp.sentry.dev/mcp".to_string(),
                vec![],
                "http".to_string(),
                "project".to_string(),
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .await
            .expect("mcp add http 應成功");
            super::remove::run("sentry".to_string(), None).expect("mcp remove 應成功");
            let err = super::get::run("sentry".to_string())
                .await
                .expect_err("mcp get 已移除伺服器應失敗");
            assert!(
                err.to_string().contains("找不到"),
                "錯誤應包含『找不到』，實際：{err}"
            );
        });
    });
}

/// AC-066-03：.mcp.json 中未核准伺服器列出時應為 ⏸ Pending approval，
/// 且 `mcp list` 不對其建立連線（fail-closed，僅對已核准者健檢）。
#[test]
fn unapproved_server_shows_pending_approval() {
    with_tmp_cwd(|cwd| {
        std::fs::write(
            cwd.join(".mcp.json"),
            r#"{"mcpServers":{"pending-test":{"command":"http://example.invalid/mcp"}}}"#,
        )
        .expect("寫入 .mcp.json");
        let servers = super::config::list_all(cwd).expect("讀取設定檔").servers;
        let entry = servers
            .iter()
            .find(|(_, name, _)| name == "pending-test")
            .expect("pending-test 應被列出");
        assert!(!entry.2.cfg.approved, "未核准伺服器 approved 應為 false");
        let rt = tokio::runtime::Runtime::new().expect("建立 tokio 執行緒池失敗");
        rt.block_on(async { super::list::run().await.expect("mcp list 不得崩潰") });
    });
}

/// AC-066-06：`ommd mcp reset-project-choices` 清除本專案所有 .mcp.json
/// 伺服器的核准/拒絕狀態（D-086 AC-5：清 `.claude/settings.local.json` 的對應名稱）。
#[test]
fn reset_project_choices_clears_approval() {
    with_tmp_cwd(|cwd| {
        let settings = cwd.join(".claude/settings.local.json");
        std::fs::create_dir_all(cwd.join(".claude")).unwrap();
        std::fs::write(
            &settings,
            r#"{"enabledMcpjsonServers":["legacy","other"],"disabledMcpjsonServers":["legacy"],"model":"m"}"#,
        )
        .unwrap();
        let rt = tokio::runtime::Runtime::new().expect("建立 tokio 執行緒池失敗");
        rt.block_on(async {
            super::add::run(
                "legacy".to_string(),
                "node".to_string(),
                vec![],
                "stdio".to_string(),
                "project".to_string(),
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .await
            .expect("mcp add 應成功");
            super::reset_project_choices::run().expect("reset-project-choices 應成功");
        });
        let servers = super::config::load_config(&cwd.join(".mcp.json")).expect("讀取設定檔");
        assert!(servers.contains_key("legacy"), "legacy 伺服器應仍在檔中");
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&settings).unwrap()).unwrap();
        assert_eq!(v["enabledMcpjsonServers"], serde_json::json!(["other"]), "只清 .mcp.json 列出的名稱");
        assert_eq!(v["disabledMcpjsonServers"], serde_json::json!([]));
        assert_eq!(v["model"], "m", "其他鍵保留");
    });
}

/// 批次 1b：改寫設定檔（mcp add／remove 會整份寫回）時，`timeout` 原樣保留，包含無效值。
#[test]
fn timeout_survives_a_rewrite_of_the_config_entries() {
    use super::config::McpServerConfig;
    use std::collections::BTreeMap;
    let entries: BTreeMap<String, McpServerConfig> = serde_json::from_str(
        r#"{"a":{"type":"http","url":"http://x.invalid/mcp","timeout":2000},"b":{"type":"http","url":"http://y.invalid/mcp","timeout":"soon"}}"#,
    )
    .unwrap();
    let text = serde_json::to_string(&entries).unwrap();
    assert!(text.contains("\"timeout\":2000") && text.contains("\"timeout\":\"soon\""), "{text}");
    let back: BTreeMap<String, McpServerConfig> = serde_json::from_str(&text).unwrap();
    assert_eq!(back, entries);
}

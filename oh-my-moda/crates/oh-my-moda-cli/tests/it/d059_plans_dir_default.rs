//! D-059：plansDirectory 未設定時 ExitPlanMode 寫到 `<HOME>/.moda/plans`（`~` 展開），
//! 不在 cwd 底下建 `~` 目錄；retention 清理與寫入解析成同一目錄。
//! HOME 與 cwd 皆為 tempdir；改動行程層級的 env／cwd，所以全部步驟放在單一測試依序執行。

use oh_my_moda_agent::plan_mode::{PlanModeState, PlanSeq};
use oh_my_moda_agent::tool::{ExitPlanMode, Tool};
use oh_my_moda_cli::session::retention;
use oh_my_moda_config::plans_dir::resolve_plans_dir;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use crate::session;

async fn write_plan(plans_directory: &str, session: &str) -> PathBuf {
    let mut settings = Settings::default();
    settings.permissions.plans_directory = plans_directory.to_string();
    let tool = ExitPlanMode::new(
        Arc::new(settings),
        PlanModeState::new(PermissionMode::Plan),
        session.to_string(),
        PlanSeq::default(),
    );
    let out = tool.invoke(json!({ "plan": "step 1" })).await.expect("ExitPlanMode invoke");
    PathBuf::from(out["plan_file"].as_str().expect("plan_file"))
}

fn canon(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|e| panic!("canonicalize {}: {e}", p.display()))
}

#[tokio::test]
async fn d059_plans_dir_default_expands_home_and_matches_retention() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let cwd = tempfile::tempdir().unwrap();
    // SAFETY: 本測試檔只有這一個測試，env／cwd 不會被同行程其他測試並行讀寫。
    unsafe { std::env::set_var("HOME", home.path()) };
    std::env::set_current_dir(cwd.path()).unwrap();

    // (a) 未設 plansDirectory：寫到 <HOME>/.moda/plans，cwd 底下沒有 `~`。
    let written = write_plan("", "d059-a").await;
    let expected = home.path().join(".moda/plans");
    assert!(written.is_file(), "plan file missing: {}", written.display());
    assert_eq!(canon(written.parent().unwrap()), canon(&expected));
    assert!(!cwd.path().join("~").exists(), "cwd 底下不得出現 `~` 目錄");

    // (b) `~/x` 展開成 <HOME>/x；`~` 單獨＝HOME。
    let written = write_plan("~/x", "d059-b").await;
    assert_eq!(canon(written.parent().unwrap()), canon(&home.path().join("x")));
    assert!(!cwd.path().join("~").exists());
    assert_eq!(resolve_plans_dir("~").unwrap(), home.path());

    // (c) retention 清理解析的目錄＝寫入目錄（預設與 `~/x` 皆同）。
    assert_eq!(retention::plans_dir(""), Some(expected.clone()));
    assert_eq!(retention::plans_dir("").unwrap(), resolve_plans_dir("").unwrap());
    assert_eq!(retention::plans_dir("~/x"), Some(home.path().join("x")));

    // 相對路徑維持 cwd 相對（既有語意）。
    assert_eq!(resolve_plans_dir("rel/plans").unwrap(), PathBuf::from("rel/plans"));

    // HOME 取不到：明確報錯，不退回 cwd 相對路徑。
    unsafe { std::env::set_var("HOME", "") };
    if dirs::home_dir().map_or(true, |h| h.as_os_str().is_empty()) {
        let err = resolve_plans_dir("").unwrap_err().to_string();
        assert!(err.contains("HOME"), "{err}");
        assert_eq!(retention::plans_dir(""), None);
    }
    unsafe { std::env::set_var("HOME", home.path()) };
}

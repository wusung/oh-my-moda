use super::*;

#[test]
fn replaced_links_are_restored_and_the_replacement_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("link");
    std::os::unix::fs::symlink("target", &link).unwrap();
    assert_eq!(restore_link(&link, Path::new("target")), None);
    std::fs::remove_file(&link).unwrap();
    std::fs::write(&link, "new").unwrap();
    let aside = restore_link(&link, Path::new("target")).unwrap();
    assert_eq!(std::fs::read_to_string(aside).unwrap(), "new");
    assert_eq!(std::fs::read_link(&link).unwrap(), Path::new("target"));
}

#[test]
fn read_only_messages() {
    for text in ["touch: cannot touch 'x': Read-only file system", "touch: 無法 touch 'x': 唯讀檔案系統", "mv: Device or resource busy"] {
        assert!(is_write_denied(text), "{text}");
    }
    assert!(!is_write_denied("Permission denied"));
}

/// NFR-073-01 的量測：`cargo test -p oh-my-moda-agent --lib sandbox_overhead -- --ignored --nocapture`。
#[tokio::test]
#[ignore = "量測用"]
async fn sandbox_overhead() {
    use crate::tool::{sandbox, BashTool, Tool};
    use std::sync::Arc;
    let tool = BashTool::new();
    for command in ["true", "git --version", "sleep 0.1"] {
        let settings = [false, true].map(|enabled| {
            let mut settings = oh_my_moda_config::settings::Settings::default();
            settings.sandbox.enabled = enabled;
            Arc::new(settings)
        });
        let mut times = [Vec::new(), Vec::new()];
        // 兩種設定交錯執行，機器負載的變化才不會只算在其中一邊。
        for i in 0..100 {
            let start = std::time::Instant::now();
            let call = tool.invoke(serde_json::json!({"command": command}));
            let out = sandbox::scope(Arc::clone(&settings[i % 2]), call).await.unwrap();
            times[i % 2].push(start.elapsed().as_secs_f64() * 1000.0);
            assert_eq!(out["status"], 0, "{out}");
        }
        times.iter_mut().for_each(|t| t.sort_by(f64::total_cmp));
        let [off, on] = times;
        println!("{command}: 中位數 {:.1} → {:.1} ms（+{:.0}%），最小值 {:.1} → {:.1} ms", off[25], on[25], (on[25] / off[25] - 1.0) * 100.0, off[0], on[0]);
    }
}

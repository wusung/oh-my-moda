//! 以真的命令驗證結果的組成；門檻以注入的小值測試，不輸出大量資料。
use crate::tool::bash::capture::Limits;
use crate::tool::bash::proc_group::run_limited;
use crate::tool::output_limit::store::ToolResults;
use crate::tool::output_limit::{scope, OutputContext};
use oh_my_moda_config::settings::Settings;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

async fn finish(command: &str, limits: Limits) -> anyhow::Result<Value> {
    let mut cmd = tokio::process::Command::new("sh");
    cmd.arg("-c").arg(command);
    Ok(run_limited(cmd, Duration::from_secs(20), limits).await?.into_result(command)?)
}

/// `bashOutputMaxChars` 為 4,000（測試不受環境變數影響），存檔在 `dir`。
async fn run(dir: &Path, command: &str, limits: Limits) -> anyhow::Result<Value> {
    let mut settings = Settings::default();
    settings.bash_output_max_chars = serde_json::from_value(json!(4_000)).unwrap();
    let context = OutputContext { settings: Arc::new(settings), results: Arc::new(ToolResults::for_session(dir, "s1")) };
    scope(context, finish(command, limits)).await
}

fn saved(result: &Value) -> Vec<u8> {
    let text = result["stdout"].as_str().unwrap();
    let path = text.split_once("saved to: ").unwrap_or_else(|| panic!("{text}")).1.lines().next().unwrap();
    std::fs::read(path).unwrap()
}

fn fill(n: usize, c: &str) -> String {
    format!("head -c {n} /dev/zero | tr '\\0' '{c}'")
}

/// K3：不是 UTF-8 的輸出，存檔逐位元組相同；沒超過時顯示與原本相同。
#[tokio::test]
async fn non_utf8_output_is_saved_verbatim() {
    let tmp = tempfile::tempdir().unwrap();
    let small = run(tmp.path(), "printf 'a\\377b'", Limits::default()).await.unwrap();
    assert_eq!(small, json!({"stdout": "a\u{FFFD}b", "stderr": "", "status": 0}));
    for memory in [Limits::default().memory, 1_000] {
        let result = run(tmp.path(), &fill(5_000, "\\377"), Limits { memory, ..Limits::default() }).await.unwrap();
        assert_eq!(saved(&result), vec![0xFF; 5_000]);
    }
}

#[tokio::test]
async fn stored_part_is_capped_and_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let limits = Limits { memory: 5_000, stored: 10_240, ..Limits::default() };
    let result = run(tmp.path(), &format!("{}; {} >&2", fill(10_000, "a"), fill(6_000, "b").replace(" | ", " | (") + ")"), limits).await.unwrap();
    let text = result["stdout"].as_str().unwrap();
    assert!(text.starts_with("Output too large (15.6KB). Only the first 10.0KB was saved to: "), "{text}");
    let file = saved(&result);
    assert_eq!(file.len(), 10_240);
    assert!(file[10_000..].starts_with(b"\n--- stderr ---\nbbb"));
}

/// 存檔失敗：頭尾摘錄、結束碼不變、不送出完整內容。
#[tokio::test]
async fn failed_save_gives_both_ends() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("s1")).unwrap();
    std::fs::write(tmp.path().join("s1/tool-results"), "").unwrap();
    for memory in [Limits::default().memory, 2_100] {
        let command = format!("echo START; {}; echo END >&2", fill(5_000, "a"));
        let result = run(tmp.path(), &command, Limits { memory, ..Limits::default() }).await.unwrap();
        let text = result["stdout"].as_str().unwrap();
        assert!(text.contains("could not be saved") && text.contains("START\na") && text.contains("a\n--- stderr ---\nEND\n"), "{text}");
        assert!(text.contains("[1010 characters truncated]"), "{text}");
        assert_eq!((result["status"].as_i64(), result["stderr"].as_str()), (Some(0), Some("")));
    }
}

/// 失敗結果的讀回範圍低於門檻：保留範圍內的開頭並註明截斷。
#[tokio::test]
async fn failure_with_a_low_limit_is_marked() {
    let tmp = tempfile::tempdir().unwrap();
    let result = run(tmp.path(), &format!("{}; exit 3", fill(4_001, "a")), Limits::default()).await.unwrap();
    assert_eq!(result["stdout"], format!("{}\n\n... [output truncated after 4000 characters] ...", "a".repeat(4_000)));
    let result = run(tmp.path(), &format!("{}; exit 3", fill(4_000, "a")), Limits::default()).await.unwrap();
    assert_eq!(result["stdout"], "a".repeat(4_000));
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 0);
}

/// 沒有 agent 環境時不截斷，也不存檔。
#[tokio::test]
async fn direct_call_is_not_truncated() {
    let limits = Limits { memory: 1_000, ..Limits::default() };
    let result = finish(&fill(50_000, "a"), limits).await.unwrap();
    assert_eq!(result["stdout"], "a".repeat(50_000));
}

/// 總輸出超過上限：終止整個行程群組並報錯。
#[tokio::test]
async fn too_much_output_kills_the_process_group() {
    let tmp = tempfile::tempdir().unwrap();
    let pid_file = tmp.path().join("pid");
    let command = format!("sleep 30 & echo $! > {}; exec yes", pid_file.display());
    let start = Instant::now();
    let err = run(tmp.path(), &command, Limits { total: 1 << 20, ..Limits::default() }).await.unwrap_err();
    assert!(err.to_string().contains("exceeded 1048576 bytes"), "{err}");
    assert!(start.elapsed() < Duration::from_secs(10));
    let pid: i32 = std::fs::read_to_string(pid_file).unwrap().trim().parse().unwrap();
    // 孫程序由 init 回收，可能短暫仍是殭屍。
    while unsafe { libc::kill(pid, 0) } == 0 {
        assert!(start.elapsed() < Duration::from_secs(15), "孫程序仍在");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

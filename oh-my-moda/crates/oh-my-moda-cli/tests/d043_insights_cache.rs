//! D-043：`ommd insights` 連續執行兩次，報告都要涵蓋全部會話
//! （230 個會話 → 兩次標頭都是「200 sessions (230 total)」）。
use std::path::Path;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn write_sessions(dir: &Path, n: usize) {
    std::fs::create_dir_all(dir).unwrap();
    let body = "please explain how this function works ".repeat(20);
    for i in 0..n {
        let id = uuid::Uuid::new_v4().to_string();
        let ts = 1_700_000_000u64 + i as u64;
        let rec = serde_json::json!({
            "id": id, "created_unix": ts, "last_used_unix": ts, "runs": 1
        });
        std::fs::write(dir.join(format!("{id}.json")), rec.to_string()).unwrap();
        let lines = [
            serde_json::json!({"type": "user", "text": body}),
            serde_json::json!({"type": "assistant", "text": body}),
        ];
        let jsonl: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(dir.join(format!("{id}.messages.jsonl")), jsonl).unwrap();
    }
}

fn run_insights(root: &Path) -> String {
    let out = Command::new(BIN)
        .current_dir(root)
        .env("HOME", root.join("home"))
        .env("OMMD_SETTINGS_FILE", root.join("settings.json"))
        .env("OMMD_MANAGED_SETTINGS_FILE", root.join("no-managed.json"))
        .env("OMMD_SESSIONS_DIR", root.join("sessions"))
        .env("OMMD_USAGE_DATA_DIR", root.join("usage-data"))
        .arg("insights")
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn second_run_still_covers_all_sessions() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir_all(root.join("home")).unwrap();
    std::fs::write(root.join("settings.json"), "{}").unwrap();
    write_sessions(&root.join("sessions"), 230);
    for run in 1..=2 {
        let stdout = run_insights(root);
        assert!(
            stdout.contains("200 sessions (230 total)"),
            "第 {run} 次執行標頭應為 200 sessions (230 total)，實得：{stdout}"
        );
        let html = std::fs::read_to_string(root.join("usage-data/report.html")).unwrap();
        assert!(html.contains("200 sessions (230 total)"), "第 {run} 次 report.html 標頭不符");
    }
}

//! REQ-076 statusLine 執行端單元測試（SA-096）。

use super::exec::{run_command, ExecLimits, ExecOutcome};
use super::payload::{build_payload, SessionInfo, Snapshot};
use super::sanitize::{fit_rows, sanitize};
use super::worker::{self, Msg, Timing};
use oh_my_moda_agent::history::HistoryEntry;
use oh_my_moda_config::settings::statusline::StatusLineSettings;
use serde_json::json;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn never() -> impl FnMut() -> bool {
    || false
}

fn info() -> SessionInfo {
    SessionInfo {
        session_id: Some("sid-1".into()),
        session_name: None,
        transcript_path: None,
        version: "9.9.9".into(),
        project_dir: "/p".into(),
        started: Instant::now(),
    }
}

#[test]
fn sanitize_keeps_text_sgr_and_osc8() {
    let input = "\x1b[1;32mok\x1b[0m \x1b]8;;https://x.test\x07link\x1b]8;;\x07\n";
    let out = sanitize(input);
    assert_eq!(out, "\x1b[1;32mok\x1b[0m \x1b]8;;https://x.test\x1b\\link\x1b]8;;\x1b\\\n");
}

#[test]
fn sanitize_strips_osc52_and_other_controls() {
    // AC-076-05：OSC 52 剪貼簿寫入、游標移動、清畫面、BEL、C1 CSI、DEL 全部移除。
    let input = "a\x1b]52;c;ZXZpbA==\x07b\x1b[2J\x1b[Hc\x07d\u{9b}31me\x7ff\x1bcg\r\n";
    let out = sanitize(input);
    assert_eq!(out, "abcd31mefg\n");
    assert!(!out.contains('\x1b'));
    assert!(!out.chars().any(|c| c.is_control() && c != '\n'));
}

#[test]
fn sanitize_drops_unterminated_osc_to_end_of_line() {
    assert_eq!(sanitize("x\x1b]52;c;AAAA\ny"), "x\ny");
}

#[test]
fn fit_rows_pads_truncates_and_drops_trailing_blank() {
    assert!(fit_rows("\n\n", 0, 80).is_empty());
    assert_eq!(fit_rows("a\nb\n", 2, 80), vec!["  a", "  b"]);
    let rows = fit_rows(&"x".repeat(50), 0, 11);
    assert_eq!(console::measure_text_width(&rows[0]), 10);
    assert!(rows[0].ends_with('…'));
}

#[test]
fn payload_has_claude_code_fields() {
    // AC-076-02：model.display_name、context_window.used_percentage、
    // workspace.current_dir、session_id、version。
    let mut snap = Snapshot { model_id: "moda".into(), output_style: "default".into(), context_window_size: 1000, ..Default::default() };
    snap.count_history(&[HistoryEntry::User { text: "x".repeat(400) }]);
    let v = build_payload(&info(), &snap);
    assert_eq!(v["model"]["display_name"], "moda");
    assert_eq!(v["session_id"], "sid-1");
    assert_eq!(v["version"], "9.9.9");
    assert!(v["workspace"]["current_dir"].is_string());
    let pct = v["context_window"]["used_percentage"].as_u64().unwrap();
    assert!(pct > 0 && pct <= 100, "{pct}");
    assert_eq!(v["context_window"]["remaining_percentage"].as_u64().unwrap(), 100 - pct);
}

#[test]
fn payload_empty_session_has_zero_usage_and_null_current() {
    let snap = Snapshot { context_window_size: 1000, ..Default::default() };
    let v = build_payload(&info(), &snap);
    assert_eq!(v["context_window"]["used_percentage"], 0);
    assert!(v["context_window"]["current_usage"].is_null());
}

#[test]
fn exec_passes_stdin_and_terminal_size() {
    let out = run_command("cat; echo \" $COLUMNS $LINES\"", "{\"a\":1}", (91, 33), ExecLimits::default(), &mut never());
    assert_eq!(out, ExecOutcome::Output("{\"a\":1} 91 33\n".into()));
}

#[test]
fn exec_times_out_and_kills_process_group() {
    // AC-076-04：腳本 sleep 不阻塞，逾時後連同子行程一起終止。
    let dir = tempfile::tempdir().unwrap();
    let pidfile = dir.path().join("pid");
    let cmd = format!("sleep 30 & echo $! > {}; wait", pidfile.display());
    let limits = ExecLimits { timeout: Duration::from_millis(400), ..Default::default() };
    let t = Instant::now();
    assert_eq!(run_command(&cmd, "{}", (80, 24), limits, &mut never()), ExecOutcome::TimedOut);
    assert!(t.elapsed() < Duration::from_secs(3));
    let pid: i32 = std::fs::read_to_string(&pidfile).unwrap().trim().parse().unwrap();
    std::thread::sleep(Duration::from_millis(100));
    assert_ne!(unsafe { libc::kill(pid, 0) }, 0, "sleep child must be killed");
}

#[test]
fn exec_caps_output_and_reports_failure() {
    let limits = ExecLimits { max_bytes: 10, ..Default::default() };
    assert_eq!(run_command("yes | head -c 100000", "", (80, 24), limits, &mut never()), ExecOutcome::Output("y\ny\ny\ny\ny\n".into()));
    assert!(matches!(run_command("exit 3", "", (80, 24), limits, &mut never()), ExecOutcome::Failed(_)));
}

fn counting_worker(cmd: &str, refresh: u64) -> (std::sync::mpsc::Sender<Msg>, Arc<Mutex<Vec<String>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink_seen = seen.clone();
    let cfg = StatusLineSettings { r#type: "command".into(), command: cmd.into(), refresh_interval: refresh, ..Default::default() };
    let timing = Timing { debounce: Duration::from_millis(300), limits: ExecLimits::default() };
    let tx = worker::spawn(cfg, timing, Arc::new(|| (80, 24)), Arc::new(move |s: String| sink_seen.lock().unwrap().push(s)));
    (tx, seen)
}

#[test]
fn worker_debounces_burst_into_one_run() {
    // AC-076-03：300ms 內多次事件合併為一次執行。
    let (tx, seen) = counting_worker("echo run", 0);
    for _ in 0..5 {
        tx.send(Msg::Trigger { payload: json!({}), immediate: false }).unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn worker_refresh_interval_reruns_every_second() {
    // AC-076-03：refreshInterval 1 每秒至少執行一次。
    let (tx, seen) = counting_worker("echo tick", 1);
    tx.send(Msg::Trigger { payload: json!({}), immediate: true }).unwrap();
    std::thread::sleep(Duration::from_millis(3300));
    assert!(seen.lock().unwrap().len() >= 3, "runs: {}", seen.lock().unwrap().len());
}

#[test]
fn worker_new_event_cancels_running_script() {
    let (tx, seen) = counting_worker("sleep 2; echo slow", 0);
    tx.send(Msg::Trigger { payload: json!({}), immediate: true }).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let changed = StatusLineSettings { command: "echo fast".into(), ..Default::default() };
    tx.send(Msg::Config(changed)).unwrap();
    std::thread::sleep(Duration::from_millis(700));
    assert_eq!(*seen.lock().unwrap(), vec!["fast\n".to_string()]);
}

#[test]
fn default_line_shows_dir_branch_model_and_context() {
    use super::default_line::{format_line, short_dir};
    let home = std::path::Path::new("/home/u");
    assert_eq!(short_dir("/home/u/a/b", Some(home)), "~/a/b");
    assert_eq!(short_dir("/home/u", Some(home)), "~");
    assert_eq!(short_dir("/srv", Some(home)), "/srv");
    let payload = json!({ "model": { "display_name": "moda" }, "context_window": { "used_percentage": 7 } });
    assert_eq!(format_line("~/a", Some("main"), &payload), "~/a  main  moda  ctx 7%");
    assert_eq!(format_line("~/a\x1b[2J", None, &payload), "~/a  moda  ctx 7%");
}

//! REQ-076 statusLine 執行端單元測試（SA-096）。

use super::exec::{run_command, ExecLimits, ExecOutcome};
use super::payload::{build_payload, SessionInfo, Snapshot};
use super::sanitize::{fit_rows, sanitize};
use super::snapshot_payload;
use super::worker::{self, Msg, Timing};
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::Agent;
use oh_my_moda_agent::history::HistoryEntry;
use oh_my_moda_config::model_pricing::ModelPricing;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::settings::statusline::StatusLineSettings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, Usage};
use oh_my_moda_config::autocompact_window::ASSUMED_CONTEXT_WINDOW;
use serde_json::{json, Value};
use std::pin::Pin;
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
        agent: None,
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
    let reply = HistoryEntry::Assistant { text: "ok".into(), usage: None, tool_calls: Vec::new(), thinking: Vec::new() };
    snap.count_history(&[HistoryEntry::User { text: "x".repeat(400) }, reply]);
    let v = build_payload(&info(), &snap, &ModelPricing::default());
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
    let v = build_payload(&info(), &snap, &ModelPricing::default());
    assert_eq!(v["context_window"]["total_input_tokens"], 0);
    assert!(v["context_window"]["used_percentage"].is_null(), "{v}");
    assert!(v["context_window"]["current_usage"].is_null());
}

/// SA-377（FR-076-09）：沒有值的欄位省略；有值時才出現。
#[test]
fn payload_omits_fields_without_a_value() {
    let keys = ["session_id", "session_name", "transcript_path", "agent"];
    let empty = SessionInfo { session_id: None, ..info() };
    let v = build_payload(&empty, &Snapshot::default(), &ModelPricing::default());
    assert!(keys.iter().all(|k| v.get(k).is_none()), "{v}");
    let full = SessionInfo { session_name: Some("n".into()), transcript_path: Some("/t".into()), ..info() };
    let v = build_payload(&full.with_agent(Some("rev".into())), &Snapshot::default(), &ModelPricing::default());
    assert!(keys.iter().all(|k| !v[k].is_null()), "{v}");
    assert_eq!(v["agent"], json!({"name": "rev"}));
}

/// D-081：有 API usage 時 `count_history` 累加 `total_api_duration_ms`，且輸入只採端點
/// 數字（不重疊使用者輸入估算）。
#[test]
fn count_history_accumulates_api_duration_ms() {
    let mut snap = Snapshot { ..Default::default() };
    let entries = vec![
        HistoryEntry::User { text: "hello".into() },
        HistoryEntry::Assistant {
            thinking: Vec::new(), text: "ok".into(),
            usage: Some(Usage { input_tokens: 100, output_tokens: 50, api_duration_ms: 1234, ..Default::default() }),
            tool_calls: Vec::new(),
        },
    ];
    snap.count_history(&entries);
    assert_eq!(snap.total_api_duration_ms, 1234);
    assert_eq!(snap.usage.input_tokens, 100); // 只採端點，不加 "hello" estimate
    assert_eq!(snap.usage.output_tokens, 50);
    assert!(!snap.estimated);
}

/// D-324：端點沒有回報用量時以文字估算，耗時照常累加。
#[test]
fn count_history_estimates_replies_without_tokens() {
    let usage = Some(Usage { api_duration_ms: 1234, ..Default::default() });
    let reply = HistoryEntry::Assistant { thinking: Vec::new(), text: "ok".into(), usage, tool_calls: Vec::new() };
    let mut snap = Snapshot::default();
    snap.count_history(&[HistoryEntry::User { text: "hello".into() }, reply]);
    assert_eq!((snap.usage.input_tokens, snap.usage.output_tokens, snap.total_api_duration_ms), (2, 1, 1234));
    assert!(snap.estimated);
}

#[test]
fn exec_passes_stdin_and_terminal_size() {
    let out = run_command("cat; echo \" $COLUMNS $LINES\"", "{\"a\":1}", (91, 33), ExecLimits::default(), &mut never());
    assert_eq!(out, ExecOutcome::Output("{\"a\":1} 91 33\n".into()));
}

/// D-225（AC-320-07）：`statusLine` 維持 `sh`，不用 Bash 工具選用的 bash。
#[cfg(target_os = "linux")]
#[test]
fn exec_keeps_using_sh() {
    const EXE: &str = "readlink /proc/$$/exe; :";
    let sh = std::process::Command::new("sh").args(["-c", EXE]).output().unwrap();
    let out = run_command(EXE, "", (80, 24), ExecLimits::default(), &mut never());
    assert_eq!(out, ExecOutcome::Output(String::from_utf8(sh.stdout).unwrap()));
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

/// 僅供快取查閱用的測試模型：不發任何網路請求，endpoint/model 由測試指定。
struct MockModel {
    name: String,
    endpoint: Option<String>,
}

#[async_trait]
impl Model for MockModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        Err(anyhow::anyhow!("mock model not used"))
    }

    async fn stream<'a>(
        &'a self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<
        Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        Err(anyhow::anyhow!("mock model not used"))
    }

    fn model_name(&self) -> Option<String> {
        Some(self.name.clone())
    }

    fn endpoint(&self) -> Option<&str> {
        self.endpoint.as_deref()
    }
}

/// snapshot_payload 未快取模型上限時，context_window_size 退回 ASSUMED_CONTEXT_WINDOW；
/// 有 endpoint 但快取沒有該模型時亦退回（不發阻塞 HTTP 請求）。
#[test]
fn snapshot_payload_context_window_falls_back_to_assumed() {
    // 有 endpoint 但快取無該模型：退回預設。
    let agent = Agent::new(
        Arc::new(MockModel {
            name: "mock-model".into(),
            endpoint: Some("http://127.0.0.1:4000/v1".into()),
        }),
        Arc::new(Settings::default()),
    );
    let value = snapshot_payload(&agent, &info());
    assert_eq!(
        value["context_window"]["context_window_size"],
        json!(ASSUMED_CONTEXT_WINDOW)
    );

    // 無 endpoint 時亦退回預設。
    let agent_no_endpoint = Agent::new(
        Arc::new(MockModel {
            name: "mock-model".into(),
            endpoint: None,
        }),
        Arc::new(Settings::default()),
    );
    let value = snapshot_payload(&agent_no_endpoint, &info());
    assert_eq!(
        value["context_window"]["context_window_size"],
        json!(ASSUMED_CONTEXT_WINDOW)
    );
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

/// D-284：statusLine 命令在執行單元目錄執行，不依行程目錄（EnterWorktree 不改行程目錄）。
#[test]
fn exec_runs_in_the_execution_unit_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let want = std::fs::canonicalize(tmp.path()).unwrap();
    let rt = tokio::runtime::Runtime::new().unwrap();
    let out = rt.block_on(oh_my_moda_agent::exec_cwd::scope(async {
        oh_my_moda_agent::exec_cwd::set(&want);
        run_command("pwd -P", "{}", (80, 24), ExecLimits::default(), &mut never())
    }));
    assert_eq!(out, ExecOutcome::Output(format!("{}\n", want.display())));
}


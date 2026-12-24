//! Plan usage bars 與 Last-known 快照（REQ-081 FR-081-04、AC-081-03）。
//!
//! 用量端點由 `OMMD_USAGE_ENDPOINT` 指定（GET，回應格式同 Claude Code：
//! `{"five_hour": {"utilization": 12.5, "resets_at": "..."}, "seven_day": {...}}`）。
//! 未設定時不發任何請求。成功時寫本機快照；端點失敗（含 429 rate limit）時
//! 顯示 60 分鐘內的快照並標註 `Showing last-known usage`，無快照則明確報錯。
//! 僅讀 rate-limit／用量端點，不發計費 API 請求（NFR-081-01）。

use serde::{Deserialize, Serialize};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// 快照有效期（FR-081-04：限 60 分鐘內）。
pub(crate) const SNAPSHOT_MAX_AGE_SECS: u64 = 60 * 60;
/// 用量端點逾時（避免拖慢 `/usage` 開啟）。
const FETCH_TIMEOUT: Duration = Duration::from_secs(3);

/// 單一用量視窗。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct LimitWindow {
    pub(crate) utilization: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) resets_at: Option<String>,
}

/// 用量端點回應（5 小時／7 天視窗）。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub(crate) struct PlanUsage {
    #[serde(default)]
    pub(crate) five_hour: Option<LimitWindow>,
    #[serde(default)]
    pub(crate) seven_day: Option<LimitWindow>,
}

/// 本機快照（取得時間＋內容）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Snapshot {
    pub(crate) fetched_unix: u64,
    pub(crate) usage: PlanUsage,
}

/// 一次查詢的結果。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FetchOutcome {
    Ok(PlanUsage),
    /// 端點失敗；`reason` 供顯示（例：`HTTP 429（rate limited）`）。
    Failed {
        reason: String,
    },
}

/// 快照檔位置：session 目錄下的 `usage-snapshot.json`（依 `OMMD_SESSIONS_DIR`）。
pub(crate) fn snapshot_path() -> PathBuf {
    oh_my_moda_agent::cli_session_store::SessionStore::default_dir().join("usage-snapshot.json")
}

/// 設定的用量端點（`OMMD_USAGE_ENDPOINT`；空字串視同未設）。
pub(crate) fn configured_endpoint() -> Option<String> {
    oh_my_moda_config::env::lookup_env("OMMD_USAGE_ENDPOINT")
}

/// GET 用量端點。
pub(crate) async fn fetch(url: &str) -> FetchOutcome {
    let client = match oh_my_moda_model::tls::client_builder().timeout(FETCH_TIMEOUT).build() {
        Ok(c) => c,
        Err(e) => {
            return FetchOutcome::Failed {
                reason: format!("無法建立 HTTP client：{e}"),
            }
        }
    };
    let resp = match client.get(url).send().await {
        Ok(r) => r,
        Err(e) => {
            return FetchOutcome::Failed {
                reason: format!("連線失敗：{}", oh_my_moda_model::tls::describe_error(&e)),
            }
        }
    };
    let status = resp.status();
    if status.as_u16() == 429 {
        return FetchOutcome::Failed {
            reason: "HTTP 429（rate limited）".to_string(),
        };
    }
    if !status.is_success() {
        return FetchOutcome::Failed {
            reason: format!("HTTP {}", status.as_u16()),
        };
    }
    match resp.json::<PlanUsage>().await {
        Ok(u) => FetchOutcome::Ok(u),
        Err(e) => FetchOutcome::Failed {
            reason: format!("回應格式錯誤：{e}"),
        },
    }
}

/// 寫入快照（失敗不阻塞顯示）。
pub(crate) fn save_snapshot(path: &Path, usage: &PlanUsage, now_unix: u64) {
    let snap = Snapshot {
        fetched_unix: now_unix,
        usage: usage.clone(),
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(&snap) {
        let _ = std::fs::write(path, json);
    }
}

/// 讀取 60 分鐘內的快照；過期、不存在或格式錯誤回傳 `None`。
pub(crate) fn load_recent_snapshot(path: &Path, now_unix: u64) -> Option<Snapshot> {
    let text = std::fs::read_to_string(path).ok()?;
    let snap: Snapshot = serde_json::from_str(&text).ok()?;
    let age = now_unix.saturating_sub(snap.fetched_unix);
    (age <= SNAPSHOT_MAX_AGE_SECS).then_some(snap)
}

fn bar(utilization: f64) -> String {
    let pct = utilization.clamp(0.0, 100.0);
    let filled = (pct / 10.0).round() as usize;
    format!(
        "[{}{}] {:.0}%",
        "#".repeat(filled),
        ".".repeat(10 - filled),
        pct
    )
}

fn write_bars(out: &mut String, usage: &PlanUsage) {
    for (label, w) in [
        ("5 小時視窗", &usage.five_hour),
        ("7 天視窗", &usage.seven_day),
    ] {
        match w {
            Some(w) => {
                let reset = w
                    .resets_at
                    .as_deref()
                    .map(|r| format!("（重置：{r}）"))
                    .unwrap_or_default();
                writeln!(out, "  {label}：{}{reset}", bar(w.utilization)).unwrap();
            }
            None => writeln!(out, "  {label}：端點未回報").unwrap(),
        }
    }
}

/// 依查詢結果與快照建構 Plan usage 區塊（純函式，供測試）。
pub(crate) fn render(outcome: &FetchOutcome, snapshot: Option<&Snapshot>, now_unix: u64) -> String {
    let mut out = String::new();
    match (outcome, snapshot) {
        (FetchOutcome::Ok(usage), _) => {
            writeln!(out, "Plan usage：").unwrap();
            write_bars(&mut out, usage);
        }
        (FetchOutcome::Failed { reason }, Some(snap)) => {
            let age_min = now_unix.saturating_sub(snap.fetched_unix) / 60;
            writeln!(
                out,
                "Plan usage：Showing last-known usage（Last-known 快照年齡 {age_min} 分鐘；用量端點失敗：{reason}）"
            )
            .unwrap();
            write_bars(&mut out, &snap.usage);
            writeln!(out, "  重試：再次執行 `ommd usage`（互動模式按 r）").unwrap();
        }
        (FetchOutcome::Failed { reason }, None) => {
            writeln!(
                out,
                "Plan usage：錯誤：用量端點失敗（{reason}），且無 60 分鐘內的已知用量快照可顯示。"
            )
            .unwrap();
            writeln!(out, "  重試：再次執行 `ommd usage`（互動模式按 r）").unwrap();
        }
    }
    out
}

/// 查詢設定的端點並建構區塊；未設端點時不發請求。
pub(crate) async fn section(now_unix: u64) -> String {
    let Some(url) = configured_endpoint() else {
        return "Plan usage：未設定用量端點（OMMD_USAGE_ENDPOINT），僅顯示本機 Session 統計。\n"
            .to_string();
    };
    let path = snapshot_path();
    let outcome = fetch(&url).await;
    if let FetchOutcome::Ok(usage) = &outcome {
        save_snapshot(&path, usage, now_unix);
    }
    let snapshot = match outcome {
        FetchOutcome::Ok(_) => None,
        FetchOutcome::Failed { .. } => load_recent_snapshot(&path, now_unix),
    };
    render(&outcome, snapshot.as_ref(), now_unix)
}

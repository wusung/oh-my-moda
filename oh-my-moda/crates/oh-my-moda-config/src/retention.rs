//! `cleanupPeriodDays`（REQ-176）：session 逐字稿與 plan 檔的保留天數。
//!
//! 頂層鍵，Any file（FR-176-10）；整數、最小 1、預設 30（FR-176-01/02）。
//! 型別錯誤或值 < 1 → 載入期驗證失敗（fail-closed，OQ-1），錯誤訊息含鍵名與實際值。
//!
//! 讀取來源＝`SettingsReport::sources` 已成功載入的各層（managed 在前），
//! 第一個設了此鍵的層勝出；任一層的值不合法即整體失敗。
use crate::settings::SettingsSource;
use std::path::Path;

/// settings 鍵名。
pub const KEY: &str = "cleanupPeriodDays";
/// 未設定時的保留天數（FR-176-02，對齊 CC 預設）。
pub const DEFAULT_CLEANUP_PERIOD_DAYS: u64 = 30;

/// 保留期解析結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Retention {
    /// 可安全判定的保留天數（≥1）。
    Days(u64),
    /// 無法安全判定（例：來源檔在驗證後變成不可讀）；sweep 應略過。
    Undetermined,
}

/// 驗證單一 `cleanupPeriodDays` 值（FR-176-01）。錯誤訊息含鍵名與實際值。
pub fn parse_value(v: &serde_json::Value) -> Result<u64, String> {
    match v.as_u64() {
        Some(n) if n >= 1 => Ok(n),
        _ => {
            let mut shown = v.to_string();
            if shown.chars().count() > 64 {
                shown = shown.chars().take(64).collect::<String>() + "…";
            }
            Err(format!(
                "settings 驗證失敗：{KEY} 必須是 ≥ 1 的整數天數，實際值為 {shown}"
            ))
        }
    }
}

/// 讀取單一 settings 檔中的 `cleanupPeriodDays`。
/// `Ok(None)`＝未設鍵；`Err(Some(msg))`＝值不合法；`Err(None)`＝檔案不可讀／不可解析。
pub fn read_layer(path: &Path) -> Result<Option<u64>, Option<String>> {
    let content = crate::link_registry::read_to_string(path).map_err(|_| None)?;
    let is_yaml = matches!(
        path.extension().and_then(|s| s.to_str()),
        Some("yaml") | Some("yml")
    );
    let value: serde_json::Value = if is_yaml {
        let y: serde_yaml::Value = serde_yaml::from_str(&content).map_err(|_| None)?;
        serde_json::to_value(&y).map_err(|_| None)?
    } else {
        serde_json::from_str(&content).map_err(|_| None)?
    };
    match value.get(KEY) {
        None => Ok(None),
        Some(v) => parse_value(v)
            .map(Some)
            .map_err(|e| Some(format!("{e}（{}）", path.display()))),
    }
}

/// 依已載入的 settings 來源解析保留期。`Err(msg)`＝fail-closed，呼叫端應拒絕啟動。
pub fn resolve(sources: &[SettingsSource]) -> Result<Retention, String> {
    let mut chosen: Option<u64> = None;
    let mut undetermined = false;
    for src in sources {
        match read_layer(&src.path) {
            Ok(Some(n)) => {
                chosen.get_or_insert(n);
            }
            Ok(None) => {}
            Err(Some(msg)) => return Err(msg),
            // 較高優先層不可讀 → 無法確知其值；後續層仍照常驗證。
            Err(None) => undetermined |= chosen.is_none(),
        }
    }
    if undetermined {
        return Ok(Retention::Undetermined);
    }
    Ok(Retention::Days(chosen.unwrap_or(DEFAULT_CLEANUP_PERIOD_DAYS)))
}

#[cfg(test)]
mod tests;

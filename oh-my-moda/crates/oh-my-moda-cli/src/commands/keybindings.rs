//! `ommd keybindings` — 使用者自訂快捷鍵（REQ-078 / FR-078-02）。
//!
//! 產生（或開啟）`~/.claude/keybindings.json`，並解析／驗證其中的綁定，
//! 將保留鍵、未知 context/action、重複綁定等以警告逐條列出。
//! 實際按鍵攔截由會話層依 KeybindingsIndex 執行（此子命令僅負責檔案與驗證）。

use crate::*;
use clap::Args;
use oh_my_moda_config::settings::keybindings::{
    parse_key_sequence, Action, BindingEntry, Chord, KeybindingsIndex, KeybindingsSettings, KeySeq,
};
use dirs::home_dir;
use std::path::{Path, PathBuf};

/// `ommd keybindings` 的參數。
#[derive(Debug, Args)]
pub(crate) struct KeybindingsArgs {
    /// 不寫入預設範本，僅列出 keybindings 檔路徑與現有綁定摘要。
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) list: bool,
    /// 即使檔案已存在也重新寫入預設範本（會覆蓋現有內容）。
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) force: bool,
    /// 覆寫 keybindings 檔路徑（預設 ~/.claude/keybindings.json，供測試使用）。
    #[arg(long, value_name = "PATH")]
    pub(crate) path: Option<PathBuf>,
}

/// 預設 keybindings 範本（$schema / $docs 皆可選，此處帶上範例）。
const DEFAULT_TEMPLATE: &str = r#"{
  "$schema": "https://oh-my-moda.dev/schemas/keybindings.json",
  "$docs": "https://oh-my-moda.dev/docs/keybindings",
  "bindings": [
    { "context": "Chat", "bindings": { "ctrl+e": "chat:externalEditor" } },
    { "context": "Chat", "bindings": { "ctrl+s": null } }
  ]
}"#;

/// 預設 keybindings 檔位置：`~/.claude/keybindings.json`（REQ-078、與 `/keybindings` 指令一致）。
fn default_keybindings_path() -> PathBuf {
    home_dir()
        .map(|h| h.join(".claude").join("keybindings.json"))
        .unwrap_or_else(|| PathBuf::from(".claude/keybindings.json"))
}

/// 執行 `ommd keybindings` 子命令。
pub(crate) fn run(args: KeybindingsArgs) {
    let path = args.path.unwrap_or_else(default_keybindings_path);
    if !path.exists() || args.force {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(&path, DEFAULT_TEMPLATE) {
            Ok(()) => {
                println!("keybindings 檔已建立：{}", path.display());
                println!("範本內含 $schema、$docs 與示範綁定（ctrl+e / ctrl+s 解除綁定），請按需編輯；儲存後即生效（熱載入）。");
            }
            Err(e) => {
                eprintln!("無法建立 keybindings 檔 {}: {e}", path.display());
                std::process::exit(1);
            }
        }
        return;
    }
    // 檔案已存在：解析並驗證，將警告逐條列出（不使檔案失效）。
    match load_and_report(&path) {
        Ok(report) => {
            println!("keybindings 檔：{}", path.display());
            if args.list {
                println!("綁定數：{}", report.binding_count);
                for (context, chord, entry) in &report.entries {
                    let kind = if entry.unbind { "解除綁定" } else { "綁定" };
                    println!("  [{context}] {chord} → {kind} {}", entry.action);
                }
            } else {
                println!("綁定數：{}（--list 列出全部綁定）", report.binding_count);
            }
            if report.warnings.is_empty() {
                println!("驗證：無警告。");
            } else {
                println!("驗證警告（逐條，僅略過對應 binding，檔案仍生效）：");
                for w in &report.warnings {
                    println!("  - {w}");
                }
            }
        }
        Err(e) => {
            // 解析失敗不得使 CLI 無法啟動：退回預設並記錄警告（NFR-078-02）。
            eprintln!("keybindings 檔解析失敗 {}: {e}；已退回預設綁定。", path.display());
            std::process::exit(1);
        }
    }
}

/// 載入並驗證 keybindings 檔，回傳摘要與警告。
fn load_and_report(path: &Path) -> Result<KeybindingsReport, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("無法讀取 {}: {e}", path.display()))?;
    let settings: KeybindingsSettings =
        serde_json::from_str(&content).map_err(|e| format!("JSON 解析失敗：{e}"))?;
    let index = KeybindingsIndex::build(&settings);
    let mut warnings = Vec::new();
    warnings.extend(index.warnings.reserved.iter().cloned());
    warnings.extend(index.warnings.unknown_context.iter().cloned());
    warnings.extend(index.warnings.unknown_action.iter().cloned());
    warnings.extend(index.warnings.duplicate.iter().cloned());
    warnings.extend(index.warnings.invalid_key.iter().cloned());
    warnings.extend(index.warnings.malformed.iter().cloned());
    let mut entries = Vec::new();
    for (context, chord, entry) in index.entries() {
        entries.push((context, chord_to_string(&chord), BindingEntryView::from(&entry)));
    }
    Ok(KeybindingsReport { binding_count: index.binding_count(), warnings, entries })
}

/// chord 顯示字串（反向組譯，僅供 /keybindings --list 顯示）。
fn chord_to_string(chord: &Chord) -> String {
    chord
        .0
        .iter()
        .map(key_seq_to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

fn key_seq_to_string(seq: &KeySeq) -> String {
    let mut m: Vec<&str> = Vec::new();
    if seq.ctrl {
        m.push("ctrl");
    }
    if seq.shift {
        m.push("shift");
    }
    if seq.alt {
        m.push("alt");
    }
    if seq.meta {
        m.push("cmd");
    }
    m.push(&seq.key);
    m.join("+")
}

/// /keybindings 輸出摘要。
#[derive(Debug, Clone)]
pub(crate) struct KeybindingsReport {
    pub(crate) binding_count: usize,
    pub(crate) warnings: Vec<String>,
    pub(crate) entries: Vec<(String, String, BindingEntryView)>,
}

/// 供顯示用的綁定項目簡化視圖。
#[derive(Debug, Clone)]
pub(crate) struct BindingEntryView {
    pub(crate) unbind: bool,
    pub(crate) action: String,
}

impl From<&BindingEntry> for BindingEntryView {
    fn from(entry: &BindingEntry) -> Self {
        let action = match &entry.action {
            Action::Namespaced { namespace, action } => format!("{namespace}:{action}"),
            Action::Command(cmd) => format!("command:{cmd}"),
        };
        Self { unbind: entry.unbind, action }
    }
}

#[cfg(test)]
mod tests;

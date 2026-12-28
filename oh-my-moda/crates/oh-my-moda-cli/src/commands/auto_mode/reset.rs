//! `ommd auto-mode reset`：從使用者設定檔移除 `autoMode` 區段（FR-067-12 / AC-067-16）。
//! 只動使用者層（`~/.ommd/settings.*` 優先、`~/.claude/settings.*` 後援；json/yaml/yml），
//! managed 與 `--settings` 永不作為重置目標，重置後這些規則仍繼續生效。
use anyhow::{bail, Context, Result};
use oh_my_moda_config::auto_mode::CATEGORIES;
use oh_my_moda_config::managed_path::managed_settings_path;
use oh_my_moda_ui::stdin_gate::ask_line;
use serde_json::Value;
use std::fs;
use std::io::{self, Write};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};

/// `ommd auto-mode reset` 引數。
#[derive(Debug, clap::Args)]
pub(crate) struct ResetArgs {
    /// 跳過確認提示，直接執行重置。
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
}

/// 使用者設定檔中 `autoMode` 鍵的名稱。
const AUTOMODE_KEY: &str = "autoMode";

/// 執行 `auto-mode reset`。
///
/// 無 `-y` 且非互動環境時拒絕執行（AC-067-04）。所有使用者設定檔皆無 `autoMode` 區段時為無害 no-op（AC-067-05）。
/// 重置只操作使用者設定檔；managed 與 `--settings` 的 autoMode 規則不動，並在重置時說明仍有效（FR-067-12 / AC-067-16）。
/// 寫入使用暫存檔＋rename 的原子操作（NFR-067-02）。
pub(crate) fn run(args: ResetArgs) -> Result<()> {
    let files = user_settings_files();
    if files.is_empty() {
        println!("使用者設定檔不存在（~/.ommd/settings.*、~/.claude/settings.*），無 autoMode 區段可移除。");
        return Ok(());
    }

    // 先讀取所有使用者檔，找出要移除 autoMode 的目標與各類別項目數（`$defaults` 亦算一項）。
    let mut payloads: Vec<(PathBuf, Value, bool)> = Vec::new(); // (路徑, 內容, 是否 YAML)
    let mut counts: Vec<(PathBuf, String, usize)> = Vec::new(); // (路徑, 類別, 項目數)
    let mut any_auto_mode = false;
    for path in files {
        let (value, is_yaml) = read_settings_file(&path)?;
        if value.get(AUTOMODE_KEY).is_some() {
            any_auto_mode = true;
            if let Some(auto_mode) = value.get(AUTOMODE_KEY).and_then(Value::as_object) {
                for key in CATEGORIES {
                    let n = auto_mode
                        .get(key)
                        .and_then(|v| v.as_array())
                        .map_or(0, |a| a.len());
                    if n > 0 {
                        counts.push((path.clone(), key.to_string(), n));
                    }
                }
            }
        }
        payloads.push((path, value, is_yaml));
    }

    if !counts.is_empty() {
        println!("要從使用者設定檔移除 autoMode 區段：");
        for (path, category, n) in &counts {
            println!("  {}：{}（{} 項目）", path.display(), category, n);
        }
    }
    // managed 與 --settings 從不作為重置目標，其規則重置後仍然有效。
    if other_auto_mode_sources_apply() {
        println!("managed 設定或 --settings 的 autoMode 規則仍然有效，重置只變更使用者設定檔。");
    }
    if !any_auto_mode {
        println!("使用者設定檔中無 autoMode 區段，無需變更（no-op）。");
        return Ok(());
    }

    if !args.yes {
        if !is_interactive() {
            bail!(
                "拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。"
            );
        }
        // 互動環境：提示確認。詢問出現前輸入的內容不算回答（D-155）；EOF 或讀取失敗時視為取消。
        let show = || {
            print!("即將從使用者設定檔移除 autoMode 區段並重置為預設。繼續嗎？[y/N] ");
            io::stdout().flush()
        };
        let mut input = String::new();
        let _ = ask_line(show, &mut input);
        if !input.trim().to_ascii_lowercase().starts_with('y') {
            println!("已取消。");
            return Ok(());
        }
    }

    // 原子寫入：先寫暫存檔再 rename，只寫確實有 autoMode 區段的檔。
    for (path, mut value, is_yaml) in payloads {
        if value
            .as_object_mut()
            .and_then(|m| m.remove(AUTOMODE_KEY))
            .is_none()
        {
            continue;
        }
        write_settings_file(&path, &value, is_yaml)?;
    }

    println!("已從使用者設定檔移除 autoMode 區段，auto mode 重置為預設。");
    Ok(())
}

/// 使用者層設定檔候選（與 `config` 讀取的使用者層相同）：`~/.ommd/settings.*` 優先，
/// `~/.claude/settings.*` 後援；json/yaml/yml 皆處理，只回傳實際存在的檔。
fn user_settings_files() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(home) = dirs::home_dir() {
        for base in [".ommd/settings", ".claude/settings"] {
            for ext in ["json", "yaml", "yml"] {
                let p = home.join(format!("{base}.{ext}"));
                if p.exists() {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// 讀取一個使用者設定檔為 JSON/YAML 值；頂層非物件也視為可讀（無 autoMode 可移除）。
fn read_settings_file(path: &Path) -> Result<(Value, bool)> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("無法讀取設定檔：{}", path.display()))?;
    let is_yaml = matches!(
        path.extension().and_then(|s| s.to_str()),
        Some("yaml") | Some("yml")
    );
    let value: Value = if is_yaml {
        serde_yaml::from_str(&content)
            .with_context(|| format!("設定檔不是合法 YAML：{}", path.display()))?
    } else {
        serde_json::from_str(&content)
            .with_context(|| format!("設定檔不是合法 JSON：{}", path.display()))?
    };
    Ok((value, is_yaml))
}

/// managed（系統檔優先，環境變數僅在系統檔不存在時採用）或 `--settings` 是否仍有 autoMode 規則。
fn other_auto_mode_sources_apply() -> bool {
    if let Some(path) = managed_settings_path() {
        if layer_has_auto_mode(&path) {
            return true;
        }
    }
    // --settings 永遠不是重置目標，其規則重置後仍然有效。
    if let Ok(f) = std::env::var("OMMD_SETTINGS_FILE") {
        if !f.is_empty() && layer_has_auto_mode(Path::new(&f)) {
            return true;
        }
    }
    false
}

/// 該設定檔的 autoMode 是否含任何非空類別。
fn layer_has_auto_mode(path: &Path) -> bool {
    let Ok(content) = fs::read_to_string(path) else {
        return false;
    };
    let parsed: Result<Value, anyhow::Error> = if matches!(
        path.extension().and_then(|s| s.to_str()),
        Some("yaml") | Some("yml")
    ) {
        serde_yaml::from_str(&content).map_err(|e| {
            anyhow::anyhow!("設定檔不是合法 YAML：{}：{e}", path.display())
        })
    } else {
        serde_json::from_str(&content).map_err(|e| {
            anyhow::anyhow!("設定檔不是合法 JSON：{}：{e}", path.display())
        })
    };
    let Ok(value) = parsed else {
        return false;
    };
    let Some(auto_mode) = value.get(AUTOMODE_KEY).and_then(Value::as_object) else {
        return false;
    };
    auto_mode.values().any(|v| v.as_array().map_or(false, |a| !a.is_empty()))
}

/// 判斷目前是否為互動環境（stdin 是終端機）。
fn is_interactive() -> bool {
    std::io::stdin().is_terminal()
}

/// 產生與目標檔案同目錄的暫存檔路徑。
fn atomic_tmp_path(path: &Path) -> Result<PathBuf> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let tmp = parent.join(format!(
        ".{}.tmp.{}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    Ok(tmp)
}

/// 原子寫入設定檔：先寫同目錄暫存檔再 rename；副檔名決定輸出格式。
fn write_settings_file(path: &Path, value: &Value, is_yaml: bool) -> Result<()> {
    let tmp_path = atomic_tmp_path(path)?;
    let content: String = if is_yaml {
        serde_yaml::to_string(value)
            .with_context(|| format!("無法序列化設定檔：{}", path.display()))?
    } else {
        serde_json::to_string_pretty(value)
            .with_context(|| format!("無法序列化設定檔：{}", path.display()))?
    };
    fs::write(&tmp_path, content)
        .with_context(|| format!("無法建立暫存檔：{}", tmp_path.display()))?;
    fs::rename(&tmp_path, path)
        .with_context(|| format!("無法將暫存檔重命名為設定檔：{}", path.display()))?;
    Ok(())
}

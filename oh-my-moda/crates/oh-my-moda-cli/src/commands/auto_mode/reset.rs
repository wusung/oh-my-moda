use anyhow::{bail, Context, Result};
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
/// 無 `-y` 且非互動環境時拒絕執行（AC-067-04）。設定檔無 `autoMode` 區段時為無害 no-op（AC-067-05）。
/// 重置只操作使用者設定檔；managed 與 `--settings` 的 autoMode 規則不動，並在重置時說明仍有效（FR-067-12 / AC-067-16）。
/// 寫入使用暫存檔＋rename 的原子操作（NFR-067-02）。
pub(crate) fn run(args: ResetArgs) -> Result<()> {
    let path = user_settings_path();

    // 先列出使用者檔要移除的類別與項目數（`$defaults` 亦算一項）。
    let counts = auto_mode_entry_counts(&path);
    if !counts.is_empty() {
        println!("要從使用者設定檔移除 autoMode 區段：");
        for (category, n) in &counts {
            println!("  {} ({} entries)", category, n);
        }
    }
    // managed 與 --settings 不是重置目標，重置後這些規則仍繼續生效。
    if other_auto_mode_sources_apply(&path) {
        println!("managed 設定或 --settings 的 autoMode 規則仍然有效，重置只變更使用者設定檔。");
    }

    // 設定檔不存在：無 autoMode 區段，no-op，退出碼 0。
    if !path.exists() {
        println!("設定檔不存在，無 autoMode 區段可移除：{}", path.display());
        return Ok(());
    }

    let content = fs::read_to_string(&path)
        .with_context(|| format!("無法讀取設定檔：{}", path.display()))?;
    let mut value: serde_json::Value = serde_json::from_str(&content)
        .with_context(|| format!("設定檔不是合法 JSON：{}", path.display()))?;

    // 檢查是否有 autoMode 區段。
    let has_automode = value
        .as_object_mut()
        .map(|m| m.remove(AUTOMODE_KEY).is_some())
        .unwrap_or(false);

    if !has_automode {
        println!(
            "設定檔中無 autoMode 區段，無需變更（no-op）：{}",
            path.display()
        );
        return Ok(());
    }

    // 有 autoMode 區段：需要確認。
    if !args.yes {
        if !is_interactive() {
            bail!(
                "拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。\
                 檔案：{}",
                path.display()
            );
        }
        // 互動環境：提示確認。
        let show = || {
            print!("即將從設定檔移除 autoMode 區段並重置為預設。繼續嗎？[y/N] ");
            io::stdout().flush()
        };
        // 詢問出現前輸入的內容不算回答（D-155）；EOF 或讀取失敗時 input 為空，視為取消。
        let mut input = String::new();
        let _ = ask_line(show, &mut input);
        if !input.trim().to_ascii_lowercase().starts_with('y') {
            println!("已取消。");
            return Ok(());
        }
    }

    // 原子寫入：先寫暫存檔再 rename。
    let tmp_path = atomic_tmp_path(&path)?;
    let new_content = serde_json::to_string_pretty(&value)?;
    {
        let mut tmp = fs::File::create(&tmp_path)
            .with_context(|| format!("無法建立暫存檔：{}", tmp_path.display()))?;
        tmp.write_all(new_content.as_bytes())?;
        tmp.flush()?;
    }
    fs::rename(&tmp_path, &path)
        .with_context(|| format!("無法將暫存檔重命名為設定檔：{}", path.display()))?;

    println!(
        "已從設定檔移除 autoMode 區段，auto mode 重置為預設：{}",
        path.display()
    );
    Ok(())
}

/// 應讀寫的使用者設定檔路徑（與 `config` 讀取的使用者層相同）。
///
/// `~/.ommd/settings.json` 優先，`~/.claude/settings.json` 後援；皆不存在時回
/// `~/.ommd/settings.json`。`--settings`（`OMMD_SETTINGS_FILE`）指定的檔案亦可重置。
fn user_settings_path() -> PathBuf {
    if let Some(home) = dirs::home_dir() {
        for f in [".ommd/settings.json", ".claude/settings.json"] {
            let p = home.join(f);
            if p.exists() {
                return p;
            }
        }
    }
    if let Ok(f) = std::env::var("OMMD_SETTINGS_FILE")
        && !f.is_empty()
    {
        return PathBuf::from(f);
    }
    if let Some(home) = dirs::home_dir() {
        return home.join(".ommd/settings.json");
    }
    PathBuf::from(".ommd/settings.json")
}

/// 回傳使用者檔各類別的 autoMode 項目數（`$defaults` 亦算一項），僅列非空類別。
fn auto_mode_entry_counts(path: &Path) -> Vec<(String, usize)> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&content) else {
        return Vec::new();
    };
    let Some(obj) = value.as_object() else {
        return Vec::new();
    };
    let Some(auto_mode) = obj.get(AUTOMODE_KEY).and_then(|v| v.as_object()) else {
        return Vec::new();
    };
    oh_my_moda_config::auto_mode::CATEGORIES
        .iter()
        .filter_map(|category| {
            auto_mode.get(*category).and_then(|v| v.as_array()).map(|a| (category.to_string(), a.len()))
        })
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// managed 或 `--settings` 是否仍有 autoMode 規則（重置後繼續生效）。
/// `path` 為重置目標時，不把自身當成「其他來源」。
fn other_auto_mode_sources_apply(target: &Path) -> bool {
    if let Ok(f) = std::env::var("OMMD_MANAGED_SETTINGS_FILE")
        && !f.is_empty()
        && layer_has_auto_mode(Path::new(&f))
    {
        return true;
    }
    if let Ok(f) = std::env::var("OMMD_SETTINGS_FILE")
        && !f.is_empty()
        && Path::new(&f) != target
        && layer_has_auto_mode(Path::new(&f))
    {
        return true;
    }
    false
}

/// 該設定檔的 autoMode 是否含任何非空類別。
fn layer_has_auto_mode(path: &Path) -> bool {
    let Ok(content) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<Value>(&content) else {
        return false;
    };
    let Some(obj) = value.as_object() else {
        return false;
    };
    let Some(auto_mode) = obj.get(AUTOMODE_KEY).and_then(|v| v.as_object()) else {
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

use anyhow::{bail, Context, Result};
use oh_my_moda_ui::stdin_gate::ask_line;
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
/// 寫入使用暫存檔＋rename 的原子操作（NFR-067-02）。
pub(crate) fn run(args: ResetArgs) -> Result<()> {
    let path = settings_file_path();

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

/// 尋找應讀寫的使用者設定檔路徑（與 `config` 載入的同一個檔）。
fn settings_file_path() -> PathBuf {
    oh_my_moda_config::permission_rules::writable_settings_path()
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

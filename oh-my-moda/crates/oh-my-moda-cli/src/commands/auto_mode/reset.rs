//! `ommd auto-mode reset`：從使用者設定檔移除 `autoMode` 區段（FR-067-12 / AC-067-16）。
//! 只動使用者層（`~/.ommd/settings.*` 優先、`~/.claude/settings.*` 後援；json/yaml/yml，沿用
//! `settings::inspect::candidate_settings_paths` 的使用者層清單），其中 `--settings` 指向
//! 使用者層檔案時也視為使用者檔；managed 與其他 `--settings` 永不作為重置目標。
use anyhow::{bail, Context, Result};
use oh_my_moda_config::auto_mode::CATEGORIES;
use oh_my_moda_config::managed_path::managed_settings_path;
use oh_my_moda_config::settings::candidate_settings_paths;
use oh_my_moda_ui::stdin_gate::ask_line;
use serde_json::Value;
use std::fs;
use std::io::{self, Write};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};

/// 使用者設定檔中 `autoMode` 鍵的名稱。
const AUTOMODE_KEY: &str = "autoMode";

/// 執行 `auto-mode reset`。
///
/// 無 `-y` 且非互動環境時拒絕執行（AC-067-04）。所有使用者設定檔皆無 `autoMode` 區段時為無害 no-op（AC-067-05）。
/// 重置只操作使用者設定檔；managed 與非使用者層的 `--settings` 的 autoMode 規則不動，並在重置時說明仍有效（FR-067-12 / AC-067-16）。
/// 順序：先讀取並檢查所有檔案（任何一檔不能處理時，全部不改），再原子寫入。
/// 寫入：暫存檔放在實際檔案的同一目錄，建立時即鎖定與原檔相同權限（不先寫入再改權限）；
/// 符號連結寫到連結指向的檔，連結本身保留。
pub(crate) fn run(args: ResetArgs) -> Result<()> {
    // REQ-050 FR-050-06：受限模式不讀也不改寫使用者設定檔。
    if oh_my_moda_config::restricted::active() {
        bail!("受限模式（--restricted）不改寫使用者設定檔（未改任何檔案）");
    }
    let files = user_settings_files();
    if files.is_empty() {
        println!("使用者設定檔不存在（~/.ommd/settings.*、~/.claude/settings.*），無 autoMode 區段可移除。");
        return Ok(());
    }

    // Phase 1：先讀取並檢查所有檔案。任何一檔不能處理時，全部不改（不寫任何檔）。
    let mut payloads: Vec<(PathBuf, Value, bool)> = Vec::new(); // (路徑, 內容, 是否 YAML)
    let mut counts: Vec<(PathBuf, String, usize)> = Vec::new(); // (路徑, 類別, 項目數)
    let mut any_auto_mode = false;
    for path in &files {
        let (value, is_yaml, content) = read_settings_file(path)?;
        if is_yaml && value.get(AUTOMODE_KEY).is_some() && yaml_has_comment(&content) {
            bail!(
                "{} 含 YAML 註解，請先手動移除註解後再重設 autoMode（未改任何檔案）",
                path.display()
            );
        }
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
        payloads.push((path.clone(), value, is_yaml));
    }

    if !counts.is_empty() {
        println!("要從使用者設定檔移除 autoMode 區段：");
        for (path, category, n) in &counts {
            println!("  {}：{}（{} 項目）", path.display(), category, n);
        }
    }
    // managed 與非使用者層的 --settings 重置後仍然有效（--settings 指向使用者層檔案時已是重置目標，不在此訊息）。
    if other_auto_mode_sources_apply(&files) {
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

    // Phase 2：寫入。暫存檔在實際檔案的目錄，權限與原檔相同；符號連結本身保留。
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

/// `ommd auto-mode reset` 引數。
#[derive(Debug, clap::Args)]
pub(crate) struct ResetArgs {
    /// 跳過確認提示，直接執行重置。
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
}

/// 使用者層設定檔候選（沿用 `settings::inspect` 的候選清單，不在此另寫一份）：
/// `~/.ommd/settings.*` 優先、`~/.claude/settings.*` 後援；json/yaml/yml，只回傳實際存在的檔。
/// `--settings` 指向使用者層檔案時，也視為使用者檔（重置目標；比對時解析符號連結與相對路徑）。
fn user_settings_files() -> Vec<PathBuf> {
    let user_candidates: Vec<PathBuf> = candidate_settings_paths()
        .into_iter()
        .filter(|(layer, _)| layer == "user")
        .map(|(_, path)| path)
        .collect();
    let mut out: Vec<PathBuf> = user_candidates
        .iter()
        .filter(|path| path.exists())
        .cloned()
        .collect();
    // --settings 指向使用者層檔案時，也視為使用者檔（重置目標；比對時解析符號連結與相對路徑）。
    // 指向非使用者層路徑（例如自訂路徑）時不列入重置目標，其規則仍視為「仍然有效」。
    if let Ok(f) = std::env::var("OMMD_SETTINGS_FILE") {
        if !f.is_empty() {
            let p = if Path::new(&f).is_relative() {
                std::env::current_dir().unwrap_or_default().join(&f)
            } else {
                PathBuf::from(&f)
            };
            if p.exists()
                && user_candidates.iter().any(|c| same_file(c, &p))
                && out.iter().all(|c| !same_file(c, &p))
            {
                out.push(p);
            }
        }
    }
    out
}

/// 讀取一個使用者設定檔為 JSON/YAML 值；頂層非物件也視為可讀（無 autoMode 可移除）。
/// 回傳 (解析值，是否 YAML，原始內容)。
fn read_settings_file(path: &Path) -> Result<(Value, bool, String)> {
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
    Ok((value, is_yaml, content))
}

/// managed（系統檔優先，環境變數僅在系統檔不存在時採用）或非使用者層 `--settings` 是否仍有 autoMode 規則。
fn other_auto_mode_sources_apply(user_files: &[PathBuf]) -> bool {
    if let Some(path) = managed_settings_path() {
        if layer_has_auto_mode(&path) {
            return true;
        }
    }
    // --settings 指向非使用者層檔案時，其 autoMode 規則重置後仍然有效。
    if let Ok(f) = std::env::var("OMMD_SETTINGS_FILE") {
        if !f.is_empty() {
            let p = if Path::new(&f).is_relative() {
                std::env::current_dir().unwrap_or_default().join(&f)
            } else {
                PathBuf::from(&f)
            };
            if !user_files.iter().any(|c| same_file(c, &p)) && layer_has_auto_mode(&p) {
                return true;
            }
        }
    }
    false
}

/// 兩路徑是否指向同一檔案（先解析符號連結與相對路徑；失敗時回退字串比較）。
fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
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

/// YAML 文字是否在字串值之外含 `#` 註解。YAML 的 `#` 須在行首或空白之後才算註解，
/// 字串值裡的 `#`（`"a # b"`、`[x#y]`）不視為註解。
fn yaml_has_comment(text: &str) -> bool {
    let mut in_single = false;
    let mut in_double = false;
    let mut prev: Option<char> = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if in_double {
            if c == '\\' {
                let _ = chars.next(); // 轉義字元跳過
            } else if c == '"' {
                in_double = false;
            }
        } else if in_single {
            if c == '\'' {
                if chars.peek() == Some(&'\'') {
                    let _ = chars.next(); // '' = 逸單引號，繼續字串
                } else {
                    in_single = false;
                }
            }
        } else if c == '"' {
            in_double = true;
        } else if c == '\'' {
            // 單引號只在純量起始位置（行首、空白後、：、-、,、[, { 後，或文字開頭）才
            // 開啟單引號模式。字內的撇號（don't）不視為分隔符，否則 `don't # 註解`
            // 會因撇號開啟單引號模式而不閉合，導致後續 `#` 註解被漏判而誤寫檔案。
            let is_scalar_start = prev.map_or(true, |p| {
                p.is_whitespace() || matches!(p, ':' | '-' | ',' | '[' | '{')
            });
            if is_scalar_start {
                in_single = true;
            }
        } else if c == '#' {
            let at_line_start = prev.map_or(true, |p| p == '\n' || p == '\r');
            if at_line_start || prev.map_or(false, |p| p.is_whitespace()) {
                return true;
            }
        }
        prev = Some(c);
    }
    false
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

/// 原子寫入設定檔：在實際檔案的同目錄建立暫存檔再 rename。
/// 符號連結：寫到連結指向的檔，連結本身保留。
/// 權限：暫存檔建立時即與原檔相同，不先寫入再改權限。
fn write_settings_file(path: &Path, value: &Value, is_yaml: bool) -> Result<()> {
    // 解析符號連結與相對路徑，寫入實際檔案；連結本身不動。
    let real = path
        .canonicalize()
        .with_context(|| format!("無法解析設定檔：{}", path.display()))?;
    let content: String = if is_yaml {
        serde_yaml::to_string(value)
            .with_context(|| format!("無法序列化設定檔：{}", path.display()))?
    } else {
        serde_json::to_string_pretty(value)
            .with_context(|| format!("無法序列化設定檔：{}", path.display()))?
    };
    let tmp_path = atomic_tmp_path(&real)?;
    #[cfg(unix)]
    {
        use std::fs::OpenOptions;
        use std::os::unix::fs::{PermissionsExt, OpenOptionsExt};
        // 暫存檔建立時即鎖定與原檔相同權限（OpenOptions::mode 於 open 時就指定 mode，
        // 不會先以 umask 預設權限建檔再補改權限，消除權限變寬的空窗）。
        let mode = fs::metadata(&real)?.permissions().mode();
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(mode)
            .open(&tmp_path)
            .with_context(|| format!("無法建立暫存檔：{}", tmp_path.display()))?;
        file
            .write_all(content.as_bytes())
            .with_context(|| format!("無法寫入暫存檔：{}", tmp_path.display()))?;
    }
    #[cfg(not(unix))]
    {
        fs::write(&tmp_path, &content)
            .with_context(|| format!("無法建立暫存檔：{}", tmp_path.display()))?;
    }
    fs::rename(&tmp_path, &real)
        .with_context(|| format!("無法將暫存檔重命名為設定檔：{}", path.display()))?;
    Ok(())
}

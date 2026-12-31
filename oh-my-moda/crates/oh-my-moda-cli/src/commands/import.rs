//! `ommd import` — 從 codex／gemini／cursor 匯入設定到 Claude Code（REQ-068）。
//!
//! `claude import [source]`：`source` 為 `codex`、`gemini`、`cursor`；未提供時
//! 啟動互動式選擇（列出偵測到的來源工具）。`--dry-run` 僅預覽不寫入；
//! `-y/--yes` 跳過互動確認；非互動模式下須以 `--yes=<digest>` 提供 digest。

use dirs::home_dir;
use oh_my_moda_config::json_object;
use oh_my_moda_config::permission_rules::writable_settings_path;
use oh_my_moda_ui::stdin_gate::ask_line;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write as IoWrite};
use std::path::{Path, PathBuf};

/// 合法來源代理（REQ-068 FR-068-01 / AC-068-05）。
const VALID_SOURCES: &[&str] = &["codex", "gemini", "cursor"];
/// 單一值長度上限，防止將過大或惡形內容寫入設定（NFR-068-02）。
const MAX_VALUE_LEN: usize = 4096;

/// 來源代理。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Source {
    Codex,
    Gemini,
    Cursor,
}

impl Source {
    pub(crate) const ALL: [Self; 3] = [Self::Codex, Self::Gemini, Self::Cursor];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Source::Codex => "codex",
            Source::Gemini => "gemini",
            Source::Cursor => "cursor",
        }
    }

    pub(crate) fn parse(s: &str) -> Option<Self> {
        match s {
            "codex" => Some(Source::Codex),
            "gemini" => Some(Source::Gemini),
            "cursor" => Some(Source::Cursor),
            _ => None,
        }
    }

    /// 偵測來源工具是否存在（設定目錄或執行檔，FR-068-04）。
    pub(crate) fn detected(self) -> bool {
        home_dir()
            .map(|h| self.detected_at(&h))
            .unwrap_or(false) || find_executable(self.name())
    }

    pub(crate) fn detected_at(self, home: &Path) -> bool {
        self.config_dir_detected(home) || find_executable(self.name())
    }

    /// 僅判斷設定目錄是否存在（不碰 PATH，供測試使用）。
    pub(crate) fn config_dir_detected(self, home: &Path) -> bool {
        source_home(home, self).is_dir()
    }

    /// 來源設定檔路徑。
    pub(crate) fn config_file(self, home: &Path) -> PathBuf {
        match self {
            Source::Codex => home.join(".codex").join("config.toml"),
            Source::Gemini | Source::Cursor => home.join(format!(".{}", self.name())).join("settings.json"),
        }
    }
}

/// 一筆待匯入項目。
pub(crate) struct ImportItem {
    pub(crate) source: Source,
    pub(crate) kind: &'static str,        // "model" / "keybindings" / "theme"
    pub(crate) target_key: &'static str,  // settings.json 頂層鍵
    pub(crate) value: Value,
    pub(crate) source_path: PathBuf,   // 讀取自
    pub(crate) target_path: PathBuf,   // 寫入目標（writable_settings_path）
}

/// 來源規格：可匯入的 (kind, target_key, source_key)。
struct Spec {
    source: Source,
    items: &'static [(&'static str, &'static str, &'static str)],
}

const SPECS: &[Spec] = &[
    Spec {
        source: Source::Codex,
        items: &[("model", "model", "model")],
    },
    Spec {
        source: Source::Gemini,
        items: &[
            ("model", "model", "model"),
            ("keybindings", "keybindings", "keybindings"),
            ("theme", "theme", "theme"),
        ],
    },
    Spec {
        source: Source::Cursor,
        items: &[
            ("model", "model", "model"),
            ("keybindings", "keybindings", "keybindings"),
            ("theme", "theme", "theme"),
        ],
    },
];

/// 惡形/敏感鍵名：一律不匯入（REQ-064：不得匯入 token／憑證）。
fn is_sensitive_key(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    k.contains("token")
        || k.contains("secret")
        || k.contains("password")
        || k.contains("credential")
        || k == "api_key"
        || k.contains("apikey")
}

/// 值是否合法可寫入（NFR-068-02：結構與長度驗證，不執行任何內容）。
fn is_valid_value(value: &Value) -> bool {
    match value {
        Value::String(s) => !s.is_empty() && s.len() <= MAX_VALUE_LEN,
        Value::Number(n) => n.is_i64() || n.is_u64() || n.is_f64(),
        Value::Bool(_) => true,
        Value::Null => false,
        Value::Object(m) => {
            m.len() <= 64
                && m.values().all(is_valid_value)
                && serde_json::to_string(value).map(|s| s.len() <= MAX_VALUE_LEN * 4).unwrap_or(false)
        }
        Value::Array(a) => a.len() <= 64 && a.iter().all(is_valid_value),
    }
}

fn source_home(home: &Path, source: Source) -> PathBuf {
    home.join(format!(".{}", source.name()))
}

/// 讀取來源工具的設定檔（僅讀，不執行來源內容）。
fn read_source_config_at(source: Source, home: &Path) -> Option<Map<String, Value>> {
    let path = source.config_file(home);
    let content = fs::read_to_string(&path).ok()?;
    let parsed: Map<String, Value> = match path.extension().and_then(|e| e.to_str()) {
        Some("toml") => parse_flat_toml(&content),
        _ => serde_json::from_str(&content).ok()?,
    };
    Some(parsed)
}

fn read_source_config(source: Source) -> Option<Map<String, Value>> {
    let Some(home) = home_dir() else { return None };
    read_source_config_at(source, &home)
}

/// 極小型 TOML 單鍵掃描（codex config.toml 僅用於擷取 model 等純量欄位）。
fn parse_flat_toml(content: &str) -> Map<String, Value> {
    let mut out = Map::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        let s = v.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(v);
        out.insert(k.to_string(), Value::String(s.to_string()));
    }
    out
}

/// 在 PATH 中尋找可執行檔（linux 檢查執行位）。
fn find_executable(name: &str) -> bool {
    let Some(paths) = env::var_os("PATH") else {
        return false;
    };
    for dir in env::split_paths(&paths) {
        let p = dir.join(name);
        if let Ok(meta) = p.metadata() {
            if meta.is_file() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if meta.permissions().mode() & 0o111 != 0 {
                        return true;
                    }
                }
                #[cfg(not(unix))]
                {
                    return true;
                }
            }
        }
    }
    false
}

/// 建立匯入計畫：偵測來源後，列出可從來源設定檔讀取的非敏感項目。
pub(crate) fn build_plan(source: Source) -> Vec<ImportItem> {
    let home = home_dir().unwrap_or(PathBuf::new());
    build_plan_at(source, &home, &writable_settings_path())
}

/// 在指定的 home 下建立匯入計畫（供測試使用，避免汙染程序 HOME）。
/// `target_path` 由呼叫者傳入，不再讀取程序全域環境變數，避免測試間競態。
pub(crate) fn build_plan_at(source: Source, home: &Path, target_path: &Path) -> Vec<ImportItem> {
    let mut items: Vec<ImportItem> = Vec::new();
    let Some(spec) = SPECS.iter().find(|s| s.source == source) else {
        return items;
    };
    let config_file = source.config_file(home);
    let config = read_source_config_at(source, home);
    for (kind, target_key, source_key) in spec.items {
        if is_sensitive_key(target_key) {
            continue;
        }
        let Some(value) = config.as_ref().and_then(|m| m.get(*source_key)).cloned() else {
            continue;
        };
        if !is_valid_value(&value) {
            // 輕度惡形值不寫入，保留為需手動處理（NFR-068-02）。
            continue;
        }
        items.push(ImportItem {
            source,
            kind,
            target_key,
            value,
            source_path: config_file.clone(),
            target_path: target_path.to_path_buf(),
        });
    }
    items
}

/// 計畫的防竄改 digest（sha256 hex，機器可解析；--yes=<digest> 需與之比對）。
pub(crate) fn plan_digest(items: &[ImportItem]) -> String {
    let mut lines: Vec<String> = items
        .iter()
        .map(|i| format!("{}:{}:{}:{}", i.source.name(), i.kind, i.target_key, i.value))
        .collect();
    lines.sort();
    let mut hasher = Sha256::new();
    hasher.update(lines.join("\n"));
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
}

/// 匯入結果摘要。
pub(crate) struct Summary {
    pub(crate) imported: usize,
    /// (target_key, 原因)
    pub(crate) skipped: Vec<(&'static str, &'static str)>,
    pub(crate) manual: usize,
}

fn plan_target(items: &[ImportItem]) -> PathBuf {
    items.first().map(|i| i.target_path.clone()).unwrap_or_else(writable_settings_path)
}

/// 目標是符號連結、或不是可解讀的 JSON 物件時回錯，整批不寫（D-410）。
fn read_target(target: &Path) -> io::Result<Map<String, Value>> {
    json_object::reject_links(target, target).map_err(io::Error::other)?;
    json_object::read_object_or_empty(target).map_err(io::Error::other)
}

/// 將計畫合併到目標設定檔；dry_run 時僅計算不寫入（NFR-068-01）。
/// 目標限於 writable_settings_path 回傳的使用者／專案層設定（NFR-068-03）。
pub(crate) fn apply_plan(items: &[ImportItem], dry_run: bool) -> io::Result<Summary> {
    let target = plan_target(items);
    let dir = target.parent().unwrap_or(Path::new(""));
    let mut existing = read_target(&target)?;
    let mut imported = 0usize;
    let mut skipped: Vec<(&'static str, &'static str)> = Vec::new();
    let mut manual = 0usize;
    for item in items {
        if existing.contains_key(item.target_key) {
            skipped.push((item.target_key, "已存在"));
            continue;
        }
        if !is_valid_value(&item.value) {
            manual += 1;
            continue;
        }
        existing.insert(item.target_key.to_string(), item.value.clone());
        imported += 1;
    }
    if !dry_run && imported > 0 {
        json_object::write_atomic(dir, &target, &existing).map_err(io::Error::other)?;
    }
    Ok(Summary { imported, skipped, manual })
}

/// 列印 dry-run 計畫（不寫入任何檔案）。
fn print_dry_run(source: Source, items: &[ImportItem], digest: &str) {
    println!("=== Import plan (source: {}) ===", source.name());
    println!("Target: {}", writable_settings_path().display());
    if items.is_empty() {
        println!("(no importable items detected)");
    } else {
        println!("Items:");
        for item in items {
            println!(
                "  - {}: {} -> {} ({})",
                item.kind,
                item.source_path.display(),
                item.target_path.display(),
                item.target_key
            );
        }
        println!("Would import {} item(s), write 0 file(s) (--dry-run).", items.len());
    }
    println!("Digest (--yes=<digest> requires): {digest}");
}

/// 列印匯入摘要（FR-068-06）。
fn print_summary(source: Source, summary: &Summary) {
    println!(
        "=== Import summary (source: {}) ===",
        source.name()
    );
    println!(
        "Imported: {}, skipped: {}, manual review: {}",
        summary.imported,
        summary.skipped.len(),
        summary.manual
    );
    for (key, reason) in &summary.skipped {
        println!("  - {key}: 略過（{reason}）");
    }
    if summary.imported > 0 {
        println!("Target: {}", writable_settings_path().display());
    }
}

/// 互動式選擇來源（未提供 source 時使用）。
fn pick_source_interactively() -> Source {
    let detected: Vec<Source> = Source::ALL.iter().copied().filter(|s| s.detected()).collect();
    if detected.is_empty() {
        eprintln!("Error: 未偵測到任何來源工具（~/.codex／~/.gemini／~/.cursor 設定目錄，或 codex／gemini／cursor 執行檔）。");
        std::process::exit(1);
    }
    println!("偵測到的來源工具：");
    for (i, s) in detected.iter().enumerate() {
        println!("  {}. {}", i + 1, s.name());
    }
    let show = || {
        print!("請選擇來源 [1-{}] 或輸入名稱: ", detected.len());
        io::stdout().flush()
    };
    // 詢問出現前輸入的內容不算回答（D-155）；EOF 或讀取失敗視為取消。
    let mut input = String::new();
    if ask_line(show, &mut input).is_err() || input.trim().is_empty() {
        println!("已取消");
        std::process::exit(0);
    }
    let input = input.trim();
    if let Ok(n) = input.parse::<usize>() {
        if n >= 1 && n <= detected.len() {
            return detected[n - 1];
        }
    }
    if let Some(s) = Source::parse(input) {
        if detected.contains(&s) {
            return s;
        }
    }
    eprintln!("Error: 無效的選擇。");
    std::process::exit(1);
}

/// 互動式確認。
fn confirm_interactive(_source: Source, items: &[ImportItem]) -> bool {
    if items.is_empty() {
        println!("（無可匯入項目）");
    } else {
        println!("將匯入以下項目：");
        for item in items {
            println!(
                "  - {}: {} -> {} ({})",
                item.kind,
                item.source_path.display(),
                item.target_path.display(),
                item.target_key
            );
        }
    }
    let show = || {
        print!("確定要匯入嗎？[y/N]: ");
        io::stdout().flush()
    };
    let mut input = String::new();
    match ask_line(show, &mut input) {
        Ok(_) => matches!(
            input.trim().to_ascii_lowercase().as_str(),
            "y" | "yes"
        ),
        Err(_) => false,
    }
}

/// 進入點：`ommd import [source] [--dry-run] [-y|--yes[=<digest>]]`。
pub(crate) fn run(source: Option<String>, dry_run: bool, yes: Option<Option<String>>) {
    let source = match source {
        Some(s) => match Source::parse(&s) {
            Some(src) => src,
            None => {
                eprintln!(
                    "Error: 不明的來源 '{s}'；合法來源：{}",
                    VALID_SOURCES.join(", ")
                );
                std::process::exit(1);
            }
        },
        None => {
            if !io::stdin().is_terminal() {
                eprintln!(
                    "Error: 未提供 source，非互動模式必須指定 source（{}）",
                    VALID_SOURCES.join(", ")
                );
                std::process::exit(2);
            }
            pick_source_interactively()
        }
    };
    if !source.detected() {
        eprintln!(
            "Error: 偵測不到 {source:?}（未找到 ~/.{} 設定目錄或 {} 執行檔）。請先安裝該工具或確認設定目錄存在。",
            source.name(),
            source.name()
        );
        std::process::exit(1);
    }

    let items = build_plan(source);
    let digest = plan_digest(&items);

    if dry_run {
        if let Err(e) = read_target(&plan_target(&items)) {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        print_dry_run(source, &items, &digest);
        std::process::exit(0);
    }

    let confirmed = match (io::stdin().is_terminal(), &yes) {
        (true, _) => matches!(yes, Some(_)) || confirm_interactive(source, &items),
        (false, None) => {
            eprintln!(
                "Error: 非互動模式必須以 --yes=<digest> 確認（先執行 `import {} --dry-run` 取得 Digest）",
                source.name()
            );
            std::process::exit(2);
        }
        (false, Some(None)) => {
            eprintln!("Error: --yes 需要 <digest>，格式：--yes=<digest>");
            std::process::exit(2);
        }
        (false, Some(Some(d))) if d.is_empty() => {
            eprintln!("Error: --yes 需要 <digest>，格式：--yes=<digest>");
            std::process::exit(2);
        }
        (false, Some(Some(d))) => {
            if d.as_str() == digest.as_str() {
                true
            } else {
                eprintln!(
                    "Error: digest 不符（拒絕執行，未寫入任何檔案）。先執行 `import {} --dry-run` 取得最新 Digest。",
            source.name()
                );
                std::process::exit(1);
            }
        }
    };

    if !confirmed {
        println!("已取消");
        std::process::exit(0);
    }

    match apply_plan(&items, false) {
        Ok(summary) => {
            print_summary(source, &summary);
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("Error: 寫入設定失敗：{e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests;

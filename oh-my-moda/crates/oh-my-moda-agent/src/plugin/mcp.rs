//! 外掛附的 MCP 伺服器設定（REQ-333 FR-333-03、04）：只解析，不啟動行程、不建立目錄。
//!
//! 來源順序：先 `.mcp.json`，後 manifest 的 `mcpServers`（路徑、行內物件，或兩者的陣列）；同名時後讀的取代先讀的。
//! 無效項目寫在檔案中只略過該項；寫在 manifest 行內時整個外掛不載入（REQ-333 M7、M7b）。

use super::layout;
use crate::agent::Agent;
use oh_my_moda_config::mcp::McpServerEntry;
use oh_my_moda_config::mcp_transport::McpTransport;
use oh_my_moda_config::printable::printable;
use serde_json::{Map, Value};
use std::path::{Component, Path, PathBuf};

const DEFAULT_FILE: &str = ".mcp.json";
/// manifest 行內物件的來源名稱（與 hook 相同）。
const MANIFEST: &str = "plugin.json";

/// 外掛宣告的一個伺服器。
#[derive(Debug, Clone, PartialEq)]
pub struct PluginServer {
    pub key: String,
    /// 設定原文（尚未代換變數）。
    pub entry: McpServerEntry,
    /// `.mcp.json`、manifest 中的路徑，或 `plugin.json`。
    pub source: String,
}

/// 沒有啟動的項目。`reason` 只描述位置與型別，不含設定值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub file: String,
    pub server: Option<String>,
    pub reason: String,
    /// 設定本身有效，但 ommd 還不支援（.mcpb、.dxt、`${user_config.*}`）。
    pub unsupported: bool,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Loaded {
    pub servers: Vec<PluginServer>,
    pub problems: Vec<Problem>,
}

/// 會話中一個已載入外掛的伺服器與代換用的路徑。
#[derive(Debug, Clone)]
pub struct PluginMcp {
    pub plugin: String,
    /// 已安裝外掛的登記名稱；命令列指定者為 `None`。
    pub registered: Option<String>,
    pub root: PathBuf,
    pub data_dir: Option<PathBuf>,
    pub servers: Vec<PluginServer>,
}

impl Agent {
    /// 目前會話各外掛宣告的 MCP 伺服器（依載入順序；沒有伺服器的外掛不列）。
    pub fn plugin_mcp(&self) -> Vec<PluginMcp> {
        let with_servers = self.loaded_plugins.iter().filter(|p| !p.mcp.is_empty());
        with_servers
            .map(|p| PluginMcp {
                plugin: p.name.clone(),
                registered: p.registered.clone(),
                root: p.root.clone(),
                data_dir: p.data_dir.clone(),
                servers: p.mcp.clone(),
            })
            .collect()
    }
}

/// `.mcp.json` 存在或 manifest 有 `mcpServers` 鍵；內容損壞也算（FR-333-02）。
pub(super) fn present(root: &Path) -> bool {
    std::fs::symlink_metadata(root.join(DEFAULT_FILE)).is_ok()
        || layout::manifests(root).any(|m| m.get("mcpServers").is_some())
}

/// 載入外掛目錄 `root` 的伺服器設定。`Err` 表示整個外掛不載入。
pub fn load(root: &Path) -> Result<Loaded, Problem> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut out = Loaded::default();
    // `.mcp.json` 是指向外掛外的符號連結時照常載入。
    if std::fs::symlink_metadata(root.join(DEFAULT_FILE)).is_ok() {
        out.file(DEFAULT_FILE, &root.join(DEFAULT_FILE));
    }
    let declared = layout::manifests(&root).find_map(|m| m.get("mcpServers").filter(|v| !v.is_null()).cloned());
    let items = match declared {
        Some(Value::Array(items)) => items,
        single => single.into_iter().collect(),
    };
    for item in items {
        match item {
            Value::String(path) => out.manifest_path(&root, &path)?,
            Value::Object(table) => out.inline(&table)?,
            _ => return Err(problem(MANIFEST, None, "mcpServers 型別錯誤（必須是路徑、物件，或兩者的陣列）")),
        }
    }
    Ok(out)
}

/// 整個外掛不載入時的錯誤訊息（格式同 hook）。
pub(super) fn fatal_message(name: &str, p: &Problem) -> String {
    format!("{}，整個外掛不載入", describe(name, p))
}

/// 單一項目的一行警告。
pub(super) fn warning(name: &str, p: &Problem) -> String {
    format!("{}，沒有啟動", describe(name, p))
}

fn describe(name: &str, p: &Problem) -> String {
    let server = p.server.as_deref().map(|s| format!("伺服器 '{}'：", printable(s))).unwrap_or_default();
    format!("plugin \"{}\": {}：{server}{}", printable(name), printable(&p.file), p.reason)
}

fn problem(file: &str, server: Option<&str>, reason: &str) -> Problem {
    Problem { file: file.to_string(), server: server.map(str::to_string), reason: reason.to_string(), unsupported: false }
}

fn unsupported(file: &str, server: Option<&str>, reason: &str) -> Problem {
    Problem { unsupported: true, ..problem(file, server, reason) }
}

impl Loaded {
    /// manifest 指定的路徑：寫法不合法或解析後離開外掛時整個外掛不載入；不存在只略過。
    fn manifest_path(&mut self, root: &Path, path: &str) -> Result<(), Problem> {
        let lower = path.to_ascii_lowercase();
        if lower.ends_with(".mcpb") || lower.ends_with(".dxt") {
            self.problems.push(unsupported(path, None, "ommd 目前不支援 .mcpb、.dxt"));
            return Ok(());
        }
        if !path.starts_with("./") || Path::new(path).components().any(|c| c == Component::ParentDir) {
            return Err(problem(MANIFEST, None, "mcpServers 路徑必須以 ./ 開頭且不含 .."));
        }
        let Ok(file) = root.join(path).canonicalize() else {
            self.problems.push(problem(path, None, "路徑不存在"));
            return Ok(());
        };
        if !file.starts_with(root) {
            return Err(problem(MANIFEST, None, "mcpServers 路徑解析後在外掛目錄外"));
        }
        self.file(path, &file);
        Ok(())
    }

    /// 讀取一個檔案：有 `mcpServers` 鍵就取它，否則整個物件是伺服器表。任何錯誤只略過該檔或該項。
    fn file(&mut self, source: &str, file: &Path) {
        let value = file
            .is_file()
            .then(|| std::fs::read_to_string(file).ok())
            .flatten()
            .ok_or("無法讀取")
            .and_then(|text| serde_json::from_str::<Value>(&text).map_err(|_| "不是有效的 JSON"));
        let value = match value {
            Ok(value) => value,
            Err(reason) => return self.problems.push(problem(source, None, reason)),
        };
        let Some(table) = value.get("mcpServers").unwrap_or(&value).as_object() else {
            return self.problems.push(problem(source, None, "伺服器表必須是物件"));
        };
        for (key, server) in table {
            match parse(server) {
                Ok(entry) => self.put(source, key, entry),
                Err((reason, true)) => self.problems.push(unsupported(source, Some(key), reason)),
                Err((reason, false)) => self.problems.push(problem(source, Some(key), reason)),
            }
        }
    }

    /// manifest 行內的伺服器表：無效項目使整個外掛不載入。
    fn inline(&mut self, table: &Map<String, Value>) -> Result<(), Problem> {
        for (key, server) in table {
            match parse(server) {
                Ok(entry) => self.put(MANIFEST, key, entry),
                Err((reason, true)) => self.problems.push(unsupported(MANIFEST, Some(key), reason)),
                Err((reason, false)) => return Err(problem(MANIFEST, Some(key), reason)),
            }
        }
        Ok(())
    }

    fn put(&mut self, source: &str, key: &str, entry: McpServerEntry) {
        let server = PluginServer { key: key.to_string(), entry, source: source.to_string() };
        match self.servers.iter_mut().find(|s| s.key == key) {
            Some(earlier) => *earlier = server,
            None => self.servers.push(server),
        }
    }
}

/// 解析一個伺服器。`Err` 為（原因，是否只是尚未支援）。
fn parse(server: &Value) -> Result<McpServerEntry, (&'static str, bool)> {
    if uses_user_config(server) {
        return Err(("ommd 目前不支援 ${user_config.*}", true));
    }
    // serde 也接受以陣列表示結構，先要求物件。
    let entry = server.is_object().then(|| serde_json::from_value::<McpServerEntry>(server.clone()).ok()).flatten();
    let Some(entry) = entry else {
        return Err(("格式錯誤（必須是物件，欄位型別須正確）", false));
    };
    let filled = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.trim().is_empty());
    if !filled(&entry.command) && !filled(&entry.url) {
        return Err(("缺少 command 或 url", false));
    }
    let kind = entry.kind.as_deref().or(entry.legacy_kind.as_deref()).unwrap_or_default();
    match McpTransport::resolve(kind, entry.command.is_some()) {
        McpTransport::Unsupported(_) => Err(("type 不支援", false)),
        McpTransport::Stdio if !filled(&entry.command) => Err(("本機類型缺少 command", false)),
        transport if transport.is_remote() && !filled(&entry.url) => Err(("遠端類型缺少 url", false)),
        _ => Ok(entry),
    }
}

fn uses_user_config(value: &Value) -> bool {
    match value {
        Value::String(s) => s.contains("${user_config."),
        Value::Array(items) => items.iter().any(uses_user_config),
        Value::Object(map) => map.values().any(uses_user_config),
        _ => false,
    }
}

#[cfg(test)]
mod tests;

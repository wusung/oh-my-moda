//! 外掛 hook 的載入（REQ-311 批次 1a；FR-311-01、02、22、24）：只解析，不執行、不啟動行程、不建立目錄（NFR-311-01）。
//!
//! 來源順序：先 `hooks/hooks.json`，後 manifest 的 `hooks`（第一個有該鍵的清單，與 [`super::check`] 相同）。
//! 失敗範圍照 REQ-311「失敗」表：`PreToolUse`／`PermissionRequest` 的錯誤使整個外掛不載入（回 `Err`），
//! 其餘錯誤只略過該筆並記入 [`Loaded::problems`]。單一 hook 的規則與 `plugin validate` 共用 `oh_my_moda_config`。

use super::{manifest_file, DEFAULT_FILE};
use crate::plugin::layout;
use oh_my_moda_config::printable::printable;
use oh_my_moda_config::settings::{hook_events, hook_on_failure, hook_types, tool_matcher, HookArgs, HookCommand, HookMatcher, HookOnFailure, HookTimeout};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// manifest 行內物件的來源名稱（與 [`super::check`] 相同）。
const MANIFEST: &str = "plugin.json";
/// 失敗時整個外掛不載入的事件（REQ-311「失敗」表）。
const GUARD_EVENTS: &[&str] = &["PreToolUse", "PermissionRequest"];
/// 尚未支援、會照常執行的欄位（FR-311-13）：執行時忽略，載入時警告。
const UNSUPPORTED_FIELDS: &[&str] = &["if", "async"];

/// 尚未支援的欄位對該 hook 的影響。
fn effect_of(field: &str) -> &'static str {
    match field {
        "if" => "hook 照常執行，但不能核准", // D-405
        _ => "hook 照常執行",
    }
}

/// 一個事件下的一組 matcher 群組，附來源（`hooks/hooks.json`、manifest 中的路徑，或 `plugin.json`）。
#[derive(Debug, Clone, PartialEq)]
pub struct PluginHook {
    /// 來源檔路徑，供 1b 顯示。
    pub source: String,
    /// 事件名稱（檔案中的原始鍵）。
    pub event: String,
    /// matcher 與其下的 hook（`HookMatcher`／`HookCommand`，與設定檔相同結構）。
    pub group: HookMatcher,
}

/// 被略過或降級的項目。`reason` 只描述位置與型別，不含 hook 內容（NFR-153-06）。
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    /// 來源檔或 manifest 路徑。
    pub file: String,
    pub reason: String,
    /// `true`：該筆不會載入（或整個外掛不載入）；`false`：仍載入，只改用預設值。
    pub skipped: bool,
}

/// 外掛 hook 的載入結果。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Loaded {
    /// 依來源順序排列的 hook 組；同外掛內同事件、同 matcher、內容完全相同的 hook 只留第一個。
    pub hooks: Vec<PluginHook>,
    /// 略過或降級的項目。
    pub problems: Vec<Problem>,
}

/// 解析一份行內的事件表（代理定義的 `hooks`）。`Err` 表示整份不可用。
pub fn load_table(source: &str, table: &Map<String, Value>) -> Result<Loaded, Problem> {
    let mut loader = Loader { root: PathBuf::new(), files: Vec::new(), seen: Vec::new(), out: Loaded::default() };
    loader.table(source, table)?;
    Ok(loader.out)
}

/// 載入外掛目錄 `root` 的 hook。`Err` 表示整個外掛不載入。
pub fn load(root: &Path) -> Result<Loaded, Problem> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut loader = Loader { root, files: Vec::new(), seen: Vec::new(), out: Loaded::default() };
    loader.default_file()?;
    loader.manifest()?;
    Ok(loader.out)
}

struct Loader {
    /// 已解析符號連結的外掛根目錄。
    root: PathBuf,
    /// 已讀過的檔案（已解析）；同一檔只讀一次。
    files: Vec<PathBuf>,
    /// 已登記的（事件、matcher、hook）；同一外掛內完全相同者只留第一個。
    seen: Vec<(String, String, HookCommand)>,
    out: Loaded,
}

impl Loader {
    /// `hooks/hooks.json`：存在即讀；符號連結指向外部時照常載入（FR-311「失敗」）。
    fn default_file(&mut self) -> Result<(), Problem> {
        if std::fs::symlink_metadata(self.root.join(DEFAULT_FILE)).is_err() {
            return Ok(());
        }
        match self.root.join(DEFAULT_FILE).canonicalize() {
            Ok(file) => self.file(DEFAULT_FILE, &file),
            Err(_) => {
                self.skip(DEFAULT_FILE, "無法讀取（符號連結失效）".into());
                Ok(())
            }
        }
    }

    /// manifest 的 `hooks`：路徑、行內物件，或兩者的陣列。型別錯誤整個外掛不載入。
    fn manifest(&mut self) -> Result<(), Problem> {
        let Some(declared) = layout::manifests(&self.root).find_map(|m| m.get("hooks").cloned()) else {
            return Ok(());
        };
        let items = match declared {
            Value::Array(items) => items,
            single => vec![single],
        };
        for item in items {
            match item {
                Value::String(path) => self.manifest_path(&path)?,
                Value::Object(table) => self.table(MANIFEST, &table)?,
                _ => return Err(problem(MANIFEST, "hooks 型別錯誤（必須是路徑、物件，或兩者的陣列）".into())),
            }
        }
        Ok(())
    }

    /// manifest 路徑：沒有 `./` 開頭整個外掛不載入；不存在或離開外掛目錄只略過該筆。
    fn manifest_path(&mut self, path: &str) -> Result<(), Problem> {
        if !path.starts_with("./") {
            return Err(problem(MANIFEST, format!("hooks 路徑必須以 ./ 開頭：{path}")));
        }
        match manifest_file(&self.root, path) {
            Ok(file) => self.file(path, &file),
            Err(reason) => {
                self.skip(path, format!("hooks {reason}"));
                Ok(())
            }
        }
    }

    /// 讀取一個檔案（`file` 已解析符號連結）。檔案損壞只略過該檔。
    fn file(&mut self, source: &str, file: &Path) -> Result<(), Problem> {
        if self.files.iter().any(|f| f == file) {
            return Ok(());
        }
        self.files.push(file.to_path_buf());
        if !file.is_file() {
            self.skip(source, "不是一般檔案".into());
            return Ok(());
        }
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(_) => {
                self.skip(source, "無法讀取".into());
                return Ok(());
            }
        };
        match serde_json::from_str::<Value>(&text) {
            Ok(value) => self.wrapped(source, &value),
            Err(e) => {
                self.skip(source, format!("JSON 語法錯誤（line {}, column {}）", e.line(), e.column()));
                Ok(())
            }
        }
    }

    /// 獨立檔案的最外層：須是物件，事件寫在 `hooks` 鍵之下。
    fn wrapped(&mut self, source: &str, value: &Value) -> Result<(), Problem> {
        let Some(root) = value.as_object() else {
            self.skip(source, "最外層必須是物件".into());
            return Ok(());
        };
        if let Some(event) = GUARD_EVENTS.iter().find(|e| root.contains_key(**e)) {
            return Err(problem(source, format!("{event} 寫在 hooks 鍵之外")));
        }
        match root.get("hooks") {
            None => self.skip(source, "缺少 hooks 鍵，事件必須寫在 hooks 之下".into()),
            Some(Value::Object(table)) => return self.table(source, table),
            Some(_) => return Err(problem(source, "hooks 必須是物件".into())),
        }
        Ok(())
    }

    /// 事件表：鍵為事件名稱，值為項目陣列。不明事件只略過該筆。
    fn table(&mut self, source: &str, table: &Map<String, Value>) -> Result<(), Problem> {
        for (event, groups) in table {
            let name = hook_events::display_name(event);
            if !hook_events::is_known(event) {
                self.skip(source, format!("hooks.{name} 不是 Claude Code 的事件名稱"));
                continue;
            }
            // FR-311-13：不支援的事件只警告，不執行。PermissionRequest 現在已由執行端觸發；
            // 格式錯誤的守門事件（PreToolUse、PermissionRequest）使整個外掛不載入。
            let unsupported = !hook_events::is_supported(event);
            if unsupported && !GUARD_EVENTS.contains(&event.as_str()) {
                self.skip(source, format!("hooks.{name} 目前不支援，不執行"));
                continue;
            }
            let Some(groups) = groups.as_array() else {
                self.reject(source, event, format!("hooks.{name} 必須是陣列"))?;
                continue;
            };
            for (g, group) in groups.iter().enumerate() {
                self.group(source, event, g + 1, group)?;
            }
            if unsupported {
                // 驗證通過的不支援事件不保留（執行端不會觸發），只警告。
                self.out.hooks.retain(|h| h.event != *event);
                self.skip(source, format!("hooks.{name} 目前不支援，不執行"));
            }
        }
        Ok(())
    }

    /// 項目：物件，`hooks` 陣列，`matcher` 缺省為 `*`。
    fn group(&mut self, source: &str, event: &str, n: usize, group: &Value) -> Result<(), Problem> {
        let loc = format!("hooks.{} 第 {n} 項", hook_events::display_name(event));
        let (matcher, hooks) = match split_group(group) {
            Ok(parts) => parts,
            Err(reason) => return self.reject(source, event, format!("{loc}{reason}")),
        };
        let mut kept = Vec::new();
        for (h, hook) in hooks.iter().enumerate() {
            // 不明類型（不在 KNOWN）與格式錯誤由 parse_hook 回報，守門事件整個外掛不載入（reject），其他事件只略過該筆。
            let cmd = match parse_hook(hook) {
                Ok(cmd) => cmd,
                Err(reason) => {
                    self.reject(source, event, format!("{loc} 的第 {} 個 hook：{reason}", h + 1))?;
                    continue;
                }
            };
            // 已知但 ommd 尚未支援的類型（prompt、agent、mcp_tool）：FR-311-13、AC-311-18。
            // PreToolUse 且 onFailure 為 block 時保留：執行端會回報失敗並擋下（不可因此放行）；其他只略過該筆。
            if !hook_types::is_supported(&cmd.kind) {
                if event == "PreToolUse" && matches!(cmd.on_failure, HookOnFailure::Block) {
                    self.out.problems.push(Problem {
                        file: source.to_string(),
                        reason: format!(
                            "{loc} 的第 {} 個 hook：類型 {} 目前不支援，不會執行；onFailure 為 block，符合的動作會被擋下",
                            h + 1,
                            printable(&cmd.kind)
                        ),
                        skipped: false,
                    });
                } else {
                    self.skip(source, format!("{loc} 的第 {} 個 hook：類型 {} 目前不支援，不執行", h + 1, printable(&cmd.kind)));
                    continue;
                }
            }
            // FR-311-13：尚未支援的欄位只警告，hook 照常執行（欄位名稱不含內容）。
            for field in UNSUPPORTED_FIELDS {
                if hook.get(*field).is_some() {
                    self.out.problems.push(Problem {
                        file: source.to_string(),
                        reason: format!("{loc} 的第 {} 個 hook：欄位 {field} 目前不支援，{}", h + 1, effect_of(field)),
                        skipped: false,
                    });
                }
            }
            // timeout 不合法：hook 仍載入，執行時改用預設值（REQ-004 FR-004-06）。
            if let HookTimeout::Invalid(_) = cmd.timeout {
                let reason = format!("{loc} 的第 {} 個 hook：timeout 不合法，改用預設值", h + 1);
                self.out.problems.push(Problem { file: source.to_string(), reason, skipped: false });
            }
            if !self.is_duplicate(event, &matcher, &cmd) {
                kept.push(cmd);
            }
        }
        if !kept.is_empty() {
            self.unknown_tools(source, event, &loc, &matcher);
            self.out.hooks.push(PluginHook {
                source: source.to_string(),
                event: event.to_string(),
                group: HookMatcher { matcher, hooks: kept },
            });
        }
        Ok(())
    }

    /// matcher 中永遠不會相符的工具名稱只警告（SA-346；同設定檔的 `tool_matcher`）。
    fn unknown_tools(&mut self, source: &str, event: &str, loc: &str, matcher: &str) {
        for unknown in tool_matcher::unknown_tools(matcher).into_iter().filter(|_| tool_matcher::is_tool_event(event)) {
            let hint = unknown.suggestion.map(|s| format!("，是否為 \"{s}\"？")).unwrap_or_default();
            let reason = format!("{loc}的 matcher \"{}\" 不是工具名稱，不會相符；請寫完整名稱或正規表示式{hint}", unknown.name);
            self.out.problems.push(Problem { file: source.to_string(), reason, skipped: false });
        }
    }

    /// 同外掛內（事件、matcher、內容）已登記者回傳 `true`；否則登記並回傳 `false`。
    fn is_duplicate(&mut self, event: &str, matcher: &str, cmd: &HookCommand) -> bool {
        if self.seen.iter().any(|(e, m, c)| e == event && m == matcher && c == cmd) {
            return true;
        }
        self.seen.push((event.to_string(), matcher.to_string(), cmd.clone()));
        false
    }

    /// 格式或類型錯誤：`PreToolUse`／`PermissionRequest` 回 `Err`（整個外掛不載入），其餘只略過該筆。
    fn reject(&mut self, source: &str, event: &str, reason: String) -> Result<(), Problem> {
        if GUARD_EVENTS.contains(&event) {
            return Err(problem(source, reason));
        }
        self.skip(source, reason);
        Ok(())
    }

    fn skip(&mut self, file: &str, reason: String) {
        self.out.problems.push(problem(file, reason));
    }
}

fn problem(file: &str, reason: String) -> Problem {
    Problem { file: file.to_string(), reason, skipped: true }
}

/// 項目的 matcher 與 hook 陣列；原因只描述位置與型別。
fn split_group(group: &Value) -> Result<(String, &Vec<Value>), &'static str> {
    let obj = group.as_object().ok_or("必須是物件")?;
    let matcher = match obj.get("matcher") {
        None => "*".to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err("的 matcher 必須是字串"),
    };
    let hooks = obj.get("hooks").and_then(Value::as_array).ok_or("缺少 hooks 陣列")?;
    Ok((matcher, hooks))
}

/// 單一 hook。`type`、`onFailure`、HTTP 欄位與 `args` 的錯誤不退回只執行 `command`（REQ-311 批次 1a 裁決 5）。
fn parse_hook(hook: &Value) -> Result<HookCommand, String> {
    if !hook.is_object() {
        return Err("必須是物件".into());
    }
    let errors = hook_on_failure::hook_errors(hook);
    if !errors.is_empty() {
        let list: Vec<String> = errors.iter().map(|(field, reason)| format!("{field}：{reason}")).collect();
        return Err(list.join("；"));
    }
    let kind = hook.get("type").and_then(Value::as_str).unwrap_or("command");
    if kind == "command" {
        if !hook.get("command").and_then(Value::as_str).is_some_and(|c| !c.trim().is_empty()) {
            return Err("command 類型缺少非空白的 command".into());
        }
        if let Some(args) = hook.get("args") {
            if let HookArgs::Invalid(got) = HookArgs::from(args.clone()) {
                return Err(format!("args 必須是字串陣列（得到 {got}）"));
            }
        }
    }
    serde_json::from_value::<HookCommand>(hook.clone()).map_err(|_| "格式錯誤".to_string())
}

#[cfg(test)]
mod tests;

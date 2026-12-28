//! `plugin validate` 的外掛 hook 檢查（REQ-311 FR-311-24、FR-311-26）。
//!
//! 只讀一般檔案，不執行 hook。訊息只含檔案、事件名稱、第幾項與原因，
//! 不含 `command`、`url`、`args`、`headers` 的內容（可能含金鑰）。
//! 事件與類型清單取自 `oh_my_moda_config`，不在這裡複製。

use super::DEFAULT_FILE;
use crate::plugin::{layout, manifest::ManifestProblems};
use oh_my_moda_config::settings::hook_on_failure;
use oh_my_moda_config::settings::{HookArgs, HookTimeout, hook_events, hook_types};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

const MANIFEST: &str = "plugin.json";

/// 外掛目錄是否有 `hooks/hooks.json`（存在即算，不看內容；AC-311-03）。
pub fn has_hook_file(root: &Path) -> bool {
    std::fs::symlink_metadata(root.join(DEFAULT_FILE)).is_ok()
}

/// 整個外掛目錄的 hook：`hooks/hooks.json`，加上清單中第一個有 `hooks` 鍵的清單（與載入時相同）。
pub fn check_dir(root: &Path) -> ManifestProblems {
    let mut checker = Checker::new(root.canonicalize().ok());
    if has_hook_file(root) {
        checker.default_file(&root.join(DEFAULT_FILE));
    }
    if let Some(declared) = layout::manifests(root).find_map(|m| m.get("hooks").cloned()) {
        checker.declared(MANIFEST, &declared);
    }
    checker.out
}

/// 直接指定的清單檔（FR-063-06）：只檢查行內事件表，路徑只看是否以 `./` 開頭，不開啟任何檔案。
pub fn check_manifest(manifest: &Value, shown: &str) -> ManifestProblems {
    let mut checker = Checker::new(None);
    if let Some(declared) = manifest.get("hooks") {
        checker.declared(shown, declared);
    }
    checker.out
}

#[derive(Default)]
struct Checker {
    /// 已解析符號連結的外掛根目錄；`None` 表示不讀檔（直接指定清單時）。
    root: Option<PathBuf>,
    /// 已處理過的檔案（已解析）；同一檔案只檢查一次。
    loaded: Vec<PathBuf>,
    out: ManifestProblems,
}

impl Checker {
    fn new(root: Option<PathBuf>) -> Self {
        Self { root, ..Self::default() }
    }

    fn error(&mut self, msg: String) {
        self.out.errors.push(msg);
    }

    fn warn(&mut self, msg: String) {
        self.out.warnings.push(msg);
    }

    /// `hooks/hooks.json`：符號連結指向外部時照常檢查內容（FR-311「失敗」）。
    fn default_file(&mut self, file: &Path) {
        let Ok(file) = file.canonicalize() else {
            return self.error(format!("{DEFAULT_FILE}：無法讀取（符號連結失效）"));
        };
        if let Some(value) = self.load(DEFAULT_FILE, &file) {
            self.wrapped(DEFAULT_FILE, &value);
        }
    }

    /// `hooks` 鍵的值：路徑、行內事件表，或兩者的陣列。型別錯誤已由 manifest.rs 回報，這裡略過。
    fn declared(&mut self, shown: &str, value: &Value) {
        let items = match value {
            Value::Array(items) => items.as_slice(),
            single => std::slice::from_ref(single),
        };
        for item in items {
            match item {
                Value::String(path) => self.path(shown, path),
                Value::Object(table) => self.table(shown, table),
                _ => {}
            }
        }
    }

    /// manifest 路徑：須以 `./` 開頭，解析符號連結後仍在外掛目錄內（FR-311-24）。
    fn path(&mut self, shown: &str, path: &str) {
        if !path.starts_with("./") {
            return self.error(format!("{shown}：hooks 路徑必須以 ./ 開頭：{path}"));
        }
        let Some(root) = self.root.clone() else { return };
        let Ok(file) = root.join(path).canonicalize() else {
            return self.error(format!("{shown}：hooks 路徑不存在：{path}"));
        };
        if !file.starts_with(&root) {
            return self.error(format!("{shown}：hooks 路徑解析後在外掛目錄外：{path}"));
        }
        if let Some(value) = self.load(path, &file) {
            self.wrapped(path, &value);
        }
    }

    /// 讀取並解析一般檔案。`file` 須已解析符號連結；先看是否為一般檔案，不開啟具名管道等特殊檔案。
    fn load(&mut self, shown: &str, file: &Path) -> Option<Value> {
        if self.loaded.iter().any(|f| f == file) {
            return None;
        }
        self.loaded.push(file.to_path_buf());
        if !file.is_file() {
            self.error(format!("{shown}：不是一般檔案"));
            return None;
        }
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(_) => {
                self.error(format!("{shown}：無法讀取"));
                return None;
            }
        };
        match serde_json::from_str::<Value>(&text) {
            Ok(value) => Some(value),
            Err(e) => {
                self.error(format!("{shown}：JSON 語法錯誤（line {}, column {}）", e.line(), e.column()));
                None
            }
        }
    }

    /// 獨立檔案的最外層：須是物件，且 `hooks` 鍵的值是事件表。
    fn wrapped(&mut self, shown: &str, value: &Value) {
        let Some(root) = value.as_object() else {
            return self.error(format!("{shown}：最外層必須是物件"));
        };
        match root.get("hooks") {
            None => self.error(format!("{shown}：缺少 hooks 鍵，事件必須寫在 hooks 之下")),
            Some(Value::Object(table)) => self.table(shown, table),
            Some(_) => self.error(format!("{shown}：hooks 必須是物件")),
        }
    }

    /// 事件表：鍵為事件名稱，值為項目陣列。
    fn table(&mut self, shown: &str, table: &Map<String, Value>) {
        for (event, groups) in table {
            let name = hook_events::display_name(event);
            if !hook_events::is_known(event) {
                let hint = hook_events::similar(event).map(|n| format!("，正確名稱為 {n}")).unwrap_or_default();
                self.error(format!("{shown}：hooks.{name} 不是 Claude Code 的事件名稱{hint}"));
                continue;
            }
            if !hook_events::is_supported(event) {
                self.warn(format!("{shown}：hooks.{name} 是 ommd 不支援的事件，這些 hook 不會執行"));
            }
            let Some(groups) = groups.as_array() else {
                self.error(format!("{shown}：hooks.{name} 必須是陣列"));
                continue;
            };
            for (g, group) in groups.iter().enumerate() {
                self.group(&format!("{shown}：hooks.{name} 第 {} 項", g + 1), group);
            }
        }
    }

    /// 項目：須是物件，且有 `hooks` 陣列。
    fn group(&mut self, loc: &str, group: &Value) {
        let Some(group) = group.as_object() else {
            return self.error(format!("{loc} 必須是物件"));
        };
        let Some(hooks) = group.get("hooks").and_then(Value::as_array) else {
            return self.error(format!("{loc} 缺少 hooks 陣列"));
        };
        for (h, hook) in hooks.iter().enumerate() {
            self.hook(&format!("{loc} 的第 {} 個 hook", h + 1), hook);
        }
    }

    /// 單一 hook。`type`、`onFailure`、HTTP 欄位的錯誤與載入時共用 `hook_errors`，不在這裡重寫一份。
    fn hook(&mut self, loc: &str, hook: &Value) {
        let Some(obj) = hook.as_object() else {
            return self.error(format!("{loc}：必須是物件"));
        };
        for (field, reason) in hook_on_failure::hook_errors(hook) {
            self.error(format!("{loc}：{field}：{reason}，此 hook 不載入"));
        }
        // timeout 不合法：載入時忽略、改用預設值（REQ-004 FR-004-06）。
        if let HookTimeout::Invalid(_) = HookTimeout::from(obj.get("timeout").unwrap_or(&Value::Null)) {
            self.warn(format!("{loc}：timeout 不合法，載入時改用預設值"));
        }
        let kind = match obj.get("type") {
            None => "command",
            Some(Value::String(kind)) => kind.as_str(),
            Some(_) => return,
        };
        if !hook_types::is_known(kind) {
            return; // 已由 hook_errors 回報
        }
        if !hook_types::is_supported(kind) {
            self.warn(format!("{loc}：ommd 不支援 \"{kind}\" 類型，這個 hook 不會執行"));
        }
        if kind == "command" {
            self.command(loc, obj);
        }
    }

    /// `command` 類型：須有非空白的命令；`args` 須是字串陣列（含 `null` 不合法）；
    /// 沒有 `args` 時，未加引號的 `${CLAUDE_PLUGIN_ROOT}` 警告。
    fn command(&mut self, loc: &str, hook: &Map<String, Value>) {
        if !has_text(hook, "command") {
            return self.error(format!("{loc}：command 類型缺少非空白的 command"));
        }
        if let Some(args) = hook.get("args") {
            if let HookArgs::Invalid(got) = HookArgs::from(args.clone()) {
                // 只描述型別與位置，不回顯內容（NFR-153-06）。
                self.error(format!("{loc}：args 必須是字串陣列（得到 {got}），此 hook 不執行"));
            }
        }
        // 有 args 時不經 shell，不檢查引號（FR-311「執行」）。
        let command = hook.get("command").and_then(Value::as_str).unwrap_or_default();
        if !hook.contains_key("args") && has_unquoted_root(command) {
            self.warn(format!(
                "{loc}：command 中的 ${{CLAUDE_PLUGIN_ROOT}} 沒有加引號，外掛路徑含空白時會被切斷（有 args 時不檢查）"
            ));
        }
    }
}

/// 鍵的值是非空白字串。
fn has_text(hook: &Map<String, Value>, key: &str) -> bool {
    hook.get(key).and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty())
}

/// `${CLAUDE_PLUGIN_ROOT}` 或 `$CLAUDE_PLUGIN_ROOT` 出現在任何引號外。
/// 單引號內不展開、雙引號內不會被切開，兩者都不算；`\` 跳脫下一個字元。
fn has_unquoted_root(command: &str) -> bool {
    #[derive(Clone, Copy)]
    enum Quote {
        Plain,
        Single,
        Double,
    }
    let mut quote = Quote::Plain;
    let mut chars = command.char_indices();
    while let Some((i, c)) = chars.next() {
        match (quote, c) {
            (Quote::Single, '\'') => quote = Quote::Plain,
            (Quote::Single, _) => {}
            (_, '\\') => {
                chars.next();
            }
            (Quote::Double, '"') => quote = Quote::Plain,
            (Quote::Double, _) => {}
            (Quote::Plain, '\'') => quote = Quote::Single,
            (Quote::Plain, '"') => quote = Quote::Double,
            (Quote::Plain, '$') if starts_with_root_var(&command[i + 1..]) => return true,
            (Quote::Plain, _) => {}
        }
    }
    false
}

/// `rest` 開頭是 `{CLAUDE_PLUGIN_ROOT}`，或不接識別字元的 `CLAUDE_PLUGIN_ROOT`。
fn starts_with_root_var(rest: &str) -> bool {
    if rest.starts_with("{CLAUDE_PLUGIN_ROOT}") {
        return true;
    }
    rest.strip_prefix("CLAUDE_PLUGIN_ROOT")
        .is_some_and(|after| !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
}

#[cfg(test)]
mod tests;

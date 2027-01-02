//! 權限規則驗證（SA-125 / REQ-116；D-007 對齊 Claude Code 語法）。
//!
//! `permissions.allow` / `permissions.deny` / `permissions.ask` 規則採 `Tool(pattern)` 語法
//! （亦接受裸工具名 `Bash`）。括號採平衡比對：pattern 內可巢狀括號，
//! 引號（`'`／`"`）內的括號不計深度；`\` 跳脫下一個字元。
//! 會被啟動流程略過的規則會在此被拒絕，讓使用者得到可操作的錯誤訊息，
//! 而不是「以為設了 deny 規則、實際上永遠不生效」。
//!
//! 驗證範圍（FR-116-03）：缺工具名、未知工具、空 pattern、無法解析的語法。
//! 「工具存在但 pattern 永不成立」（例如永遠為假的正則）不在本次驗證範圍——
//! 記錄於 docs/qa/SA-125.md。
//!
//! 未通過驗證的規則不會被套用，但也絕不靜默失效：啟動時會逐條以
//! stderr 明確警告（引述原文＋標示「不生效」），每規則每次啟動至多一條（D-007 (c)(ii)）。

use std::fmt;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

use crate::sandbox_placeholder::settings_exists;
use crate::tool_names;

pub mod bash;
#[cfg(all(test, unix))]
pub mod d230_write_location;
pub mod destination;
pub mod web_fetch;
mod mcp;
pub use mcp::*;
pub mod param;

/// 規則所屬的清單。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleList {
    Allow,
    Deny,
    Ask,
}

impl RuleList {
    pub fn as_str(&self) -> &'static str {
        match self {
            RuleList::Allow => "allow",
            RuleList::Deny => "deny",
            RuleList::Ask => "ask",
        }
    }
}

impl fmt::Display for RuleList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 一條無效規則（將被略過）的完整資訊。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionRuleIssue {
    pub rule: String,
    pub list: RuleList,
    /// "managed" | "user" | "project" | "custom"
    pub layer: String,
    pub source: String,
    pub reason: String,
}

/// `/permissions` 顯示用的單條規則（有效或無效皆含）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectedRule {
    pub rule: String,
    pub list: RuleList,
    pub layer: String,
    pub source: String,
    pub error: Option<String>,
}

/// `/permissions` 顯示所需的完整檢視結果。
#[derive(Debug)]
pub struct PermissionInspection {
    pub rules: Vec<InspectedRule>,
    /// 讀取 settings 檔案時的非規則性警告（例如 managed 檔無法解析）。
    pub warnings: Vec<String>,
    /// `/permissions add` 將寫入的目標檔案。
    pub writable_target: PathBuf,
}

/// 工具名稱的寫法。`mcp__<server>__<tool>` 可含 `*`（如 `mcp__server__*`、`mcp__*__tool`），
/// 見 FR-153-25 / OQ-9；比對語意見 [`mcp`]。其他名稱也可含 `*`（D-144），比對語意見 [`tool_names`]。
fn is_tool_name(s: &str) -> bool {
    if s.starts_with("mcp__") {
        return mcp::is_rule_name(s);
    }
    s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '*')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '*'))
}

pub fn is_known_tool(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("mcp__") {
        return is_tool_name(&lower);
    }
    tool_names::is_known(name)
}

/// 檢查 glob-ish pattern 的語法（僅語法層，不做語意可滿足性分析）。
/// 引號內的 `[`／`]` 視為字面字元，不計入深度；`\` 跳脫下一個字元。
fn check_glob_syntax(pattern: &str) -> Result<(), String> {
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    for &b in pattern.as_bytes() {
        if escaped {
            escaped = false;
            continue;
        }
        if b == b'\\' {
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
            continue;
        }
        match b {
            b'"' | b'\'' => quote = Some(b),
            b'[' => depth += 1,
            b']' => {
                if depth == 0 {
                    return Err("pattern 含有未配對的 ']'".to_string());
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    if escaped {
        return Err("pattern 結尾不得為未完成的跳脫字元 '\\'".to_string());
    }
    if quote.is_some() {
        return Err("pattern 含有未閉合的引號".to_string());
    }
    if depth != 0 {
        return Err("pattern 中的字元類別 '[' 未閉合（缺少 ']'）".to_string());
    }
    Ok(())
}

/// 平衡括號掃描的結果：工具名與 pattern（內層原文，未 trim）。
struct ParsedRule {
    tool: String,
    pattern: Option<String>,
}

/// 以 Claude Code rule 語法解析規則：
/// - 裸工具名（無括號）→ `pattern: None`；
/// - `Tool(pattern)`：括號平衡比對，pattern 內可巢狀括號；
///   引號（`'`／`"`）內的括號不計深度；`\` 跳脫下一個字元（含括號與引號）；
///   結尾 `')'` 之後不得有任何非空白字元。
fn parse_rule(rule: &str) -> Result<ParsedRule, String> {
    let t = rule.trim();
    if t.is_empty() {
        return Err("規則為空".to_string());
    }
    if t.chars().any(|c| c.is_control()) {
        return Err("規則含有控制字元，無法解析".to_string());
    }

    let open = match t.find('(') {
        None => {
            if t.contains(')') {
                return Err(format!("語法無法解析：'{t}' 含有 ')' 但沒有對應的 '('"));
            }
            return Ok(ParsedRule {
                tool: t.to_string(),
                pattern: None,
            });
        }
        Some(i) => i,
    };

    let tool = &t[..open];
    if tool != tool.trim() {
        return Err("語法無法解析：工具名稱與 '(' 之間不可有空白".to_string());
    }
    if tool.is_empty() {
        return Err("規則缺少工具名稱；請改為 'Bash(<pattern>)' 之類含工具前綴的形式".to_string());
    }

    // 平衡掃描：自第一個 '(' 起，引號內不計深度。
    let bytes = t.as_bytes();
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    let mut close: Option<usize> = None;
    for i in open..bytes.len() {
        let b = bytes[i];
        if escaped {
            escaped = false;
            continue;
        }
        if b == b'\\' {
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
            continue;
        }
        match b {
            b'"' | b'\'' => quote = Some(b),
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    if quote.is_some() {
        return Err(format!("語法無法解析：'{t}' 含有未閉合的引號"));
    }
    let close = close.ok_or_else(|| format!("語法無法解析：'{t}' 的括號未閉合（缺少 ')'）"))?;
    let rest = t[close + 1..].trim();
    if !rest.is_empty() {
        return Err(format!(
            "語法無法解析：'{t}' 的括號不平衡（')' 之後仍有多餘內容 '{rest}'）"
        ));
    }

    Ok(ParsedRule {
        tool: tool.to_string(),
        pattern: Some(t[open + 1..close].to_string()),
    })
}

/// `SandboxNetworkAccess(domain:…)` 規則的內容檢查：必須以 `domain:` 開頭，
/// 且不得含空白、`/`、`@`、`?`、`#`（連接埠與 IPv6 方括號寫法允許）。
fn invalid_sandbox_network_text(pattern: &str) -> Option<&'static str> {
    let domain = match pattern.strip_prefix("domain:") {
        Some(d) => d,
        None => return Some(" 必須以 domain: 開頭"),
    };
    if domain.chars().any(|c| c.is_whitespace() || matches!(c, '/' | '@' | '?' | '#')) {
        return Some(" 含空白、/、@、? 或 #");
    }
    None
}

/// 驗證單條規則。回傳 `Err(原因)` 表示該規則不會被套用。
pub fn check_rule(rule: &str) -> Result<(), String> {
    let trimmed = rule.trim();
    let parsed = parse_rule(trimmed)?;
    let tool = parsed.tool;
    if !is_tool_name(&tool) {
        if parsed.pattern.is_none() {
            if tool.contains(' ') {
                return Err(format!(
                    "規則缺少工具名前綴（'{tool}' 不是單一工具名）；請改為 'Bash({tool} *)' 之類含工具前綴的形式"
                ));
            }
            return Err(format!(
                "規則缺少工具名稱（'{tool}' 不是已知工具）；請改為 'Bash({tool} *)' 之類含工具前綴的形式"
            ));
        }
        return Err(format!(
            "工具名稱 '{tool}' 無法解析（僅允許字母、數字、'_'、'-'、'*'，須以字母或 '*' 開頭）"
        ));
    }
    // WebFetch(domain:…) 只能是主機本身（SA-355 c-2a 審查）：路徑、連接埠、使用者資訊都會讓 allow 比字面更寬。
    if let Some(pattern) = parsed.pattern.as_deref().filter(|_| tool_names::matches(&tool, "WebFetch")) {
        if let Some(reason) = web_fetch::invalid_domain_text(pattern) {
            return Err(format!("WebFetch 網域規則{reason}；請只寫主機，例如 'WebFetch(domain:example.com)'"));
        }
    }
    // SandboxNetworkAccess(domain:…)：樣式與 allowedDomains 相同（可帶 :port、*.example.com、[::1]），
    // 但不得含空白、/、@、?、#，且必須以 domain: 開頭（SA-336 B-2）。
    if let Some(pattern) = parsed.pattern.as_deref().filter(|_| tool_names::matches(&tool, "SandboxNetworkAccess")) {
        if let Some(reason) = invalid_sandbox_network_text(pattern) {
            return Err(format!(
                "SandboxNetworkAccess 網域規則{reason}；請只寫主機，例如 'SandboxNetworkAccess(domain:example.com:443)'"
            ));
        }
    }
    if tool_names::is_open_glob(&tool) {
        // 可以指還沒提供的工具，不檢查是否已知
        return match parsed.pattern {
            None => Ok(()),
            Some(_) => Err(format!("工具名稱 '{tool}' 含 '*' 時不可帶括號；請寫出完整的工具名稱，或去掉括號")),
        };
    }
    if !is_known_tool(&tool) {
        return Err(format!(
            "未知工具 '{tool}'；已知工具：{}；MCP 工具請用 mcp__<server>__<tool>",
            tool_names::hint()
        ));
    }
    match parsed.pattern {
        None => Ok(()),
        Some(inner) => {
            let pattern = inner.trim();
            if pattern.is_empty() {
                return Err(format!(
                    "pattern 為空；請在括號內填入比對樣式，例如 'Bash(rm -rf *)'"
                ));
            }
            check_glob_syntax(pattern)
        }
    }
}

/// allow 規則的工具名稱以 `*` 涵蓋不特定的工具；不放行任何呼叫（D-144）。
pub(crate) fn is_open_allow(rule: &str, list: RuleList) -> bool {
    list == RuleList::Allow && parse_rule_parts(rule).is_some_and(|(tool, _)| tool_names::is_open_glob(&tool))
}

/// 驗證規則在所屬清單中是否會生效；另查 allow 的 `*`（D-144、FR-287-09）與路徑規則寫法（REQ-298）。
pub fn check_rule_in(rule: &str, list: RuleList) -> Result<(), String> {
    check_rule(rule)?;
    if is_open_allow(rule, list) {
        return Err("allow 規則的工具名稱只能在 mcp__<server>__ 之後使用 '*'；請逐一寫出工具名稱".to_string());
    }
    // 參數規則（REQ-401）要在路徑規則的檢查之前判定。
    if let Some(verdict) = (list != RuleList::Allow).then(|| param::validate(rule)).flatten() {
        return verdict;
    }
    let mcp = if list == RuleList::Allow { mcp_allow_rule_problem(rule) } else { None };
    mcp.or_else(|| crate::path_rules::advice::inert_reason(rule, list)).map_or(Ok(()), Err)
}

/// 檢查一串規則，回傳 (有效規則, 問題清單)。
pub fn partition_rules(
    rules: &[String],
    list: RuleList,
    layer: &str,
    source: &str,
) -> (Vec<String>, Vec<PermissionRuleIssue>) {
    let mut valid = Vec::new();
    let mut issues = Vec::new();
    for rule in rules {
        match check_rule_in(rule, list) {
            Ok(()) => valid.push(rule.clone()),
            Err(reason) => issues.push(PermissionRuleIssue {
                rule: rule.clone(),
                list,
                layer: layer.to_string(),
                source: source.to_string(),
                reason,
            }),
        }
    }
    (valid, issues)
}

/// 渲染 `/permissions` 清單輸出（純函式，方便測試）。
pub fn render_inspection(inspection: &PermissionInspection) -> String {
    let mut out = String::new();
    out.push_str("權限規則（直接讀取磁碟上的 settings 檔案；變更於下次啟動生效）\n");
    for w in &inspection.warnings {
        out.push_str(&format!("警告：{w}\n"));
    }
    if inspection.rules.is_empty() {
        out.push_str("（無權限規則）\n");
    } else {
        let mut valid = 0usize;
        let mut invalid = 0usize;
        for r in &inspection.rules {
            match &r.error {
                None => {
                    valid += 1;
                    out.push_str(&format!(
                        "  {:<5} {:<40} ✓  （{}，{}）\n",
                        r.list.as_str(),
                        r.rule,
                        r.layer,
                        r.source
                    ));
                }
                Some(reason) => {
                    invalid += 1;
                    out.push_str(&format!(
                        "  {:<5} {:<40} ✗ 將被略過 — {}（{}，{}）\n",
                        r.list.as_str(),
                        r.rule,
                        reason,
                        r.layer,
                        r.source
                    ));
                }
            }
        }
        out.push_str(&format!("合計：{valid} 條有效、{invalid} 條將被略過\n"));
    }
    out.push_str(&format!(
        "可寫入目標：{}（/permissions add/remove 會寫入此檔）\n",
        inspection.writable_target.display()
    ));
    out
}

/// 決定 `/permissions add` 要寫入哪個檔案（不建立檔案）。
///
/// 順序：$OMMD_SETTINGS_FILE → ./ommd.json → ./.claude/settings.json →
/// ./ommd.yaml|yml → ./.claude/settings.yaml|yml → ~/.ommd/settings.json。
/// （`$OMMD_SETTINGS_FILE` 的舊名 `OMD_SETTINGS_FILE` 後備，命中時警告一次。）
/// 回傳的路徑可能尚不存在（此時代表將新建 ~/.ommd/settings.json）。
pub fn writable_settings_path() -> PathBuf {
    if let Some(f) = crate::env::lookup_env("OMMD_SETTINGS_FILE") {
        return PathBuf::from(f);
    }
    for f in ["ommd.json", ".claude/settings.json"] {
        let p = PathBuf::from(f);
        if settings_exists(&p) {
            return p;
        }
    }
    for f in [
        "ommd.yaml",
        "ommd.yml",
        ".claude/settings.yaml",
        ".claude/settings.yml",
    ] {
        let p = PathBuf::from(f);
        if settings_exists(&p) {
            return p;
        }
    }
    if let Some(home) = dirs::home_dir() {
        return home.join(".ommd").join("settings.json");
    }
    PathBuf::from(".claude/settings.json")
}

/// add 的結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddOutcome {
    Added,
    AlreadyPresent,
}

fn is_yaml_path(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("yaml") | Some("yml")
    )
}

fn read_json_object(path: &Path) -> Result<serde_json::Map<String, serde_json::Value>, String> {
    let content =
        crate::link_registry::read_to_string(path).map_err(|e| format!("無法讀取 {}：{e}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&content).map_err(|e| {
        format!(
            "{} 不是合法的 JSON（{}）；為避免破壞手寫設定，未自動修改",
            path.display(),
            e
        )
    })?;
    match value {
        serde_json::Value::Object(map) => Ok(map),
        _ => Err(format!("{} 的頂層必須是 JSON 物件", path.display())),
    }
}

/// 將規則加入 settings 檔的 permissions.<list>。會先以 check_rule 驗證，
/// 拒絕無效規則（FR-116-04：無效規則不得寫入任何 settings 層）。
/// 其他鍵值原樣保留（JSON 物件 round-trip；鍵順序可能依字典序重排）。
pub fn add_rule_to_file(path: &Path, list: RuleList, rule: &str) -> Result<AddOutcome, String> {
    check_rule_in(rule, list).map_err(|reason| format!("拒絕：{reason}"))?;
    if is_yaml_path(path) {
        return Err(format!(
            "{} 是 YAML 設定檔，為避免破壞手寫註解，請手動將規則加入 permissions.{}",
            path.display(),
            list.as_str()
        ));
    }
    // 拒絕符號連結：避免寫進連結指向的其他位置（REQ-322 / D-230）
    if path.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(format!(
            "{} 是符號連結，不寫入設定檔",
            path.display()
        ));
    }
    let existed = crate::link_registry::exists(path);
    let mut root = if existed {
        read_json_object(path)?
    } else {
        serde_json::Map::new()
    };
    let permissions = root
        .entry("permissions")
        .or_insert_with(|| serde_json::json!({}));
    let permissions = permissions
        .as_object_mut()
        .ok_or_else(|| "settings 的 'permissions' 必須是 JSON 物件".to_string())?;
    let arr = permissions
        .entry(list.as_str())
        .or_insert_with(|| serde_json::json!([]));
    let arr = arr
        .as_array_mut()
        .ok_or_else(|| format!("permissions.{} 必須是字串陣列", list.as_str()))?;
    if arr.iter().any(|v| v.as_str() == Some(rule)) {
        return Ok(AddOutcome::AlreadyPresent);
    }
    arr.push(serde_json::Value::String(rule.to_string()));
    let content = serde_json::to_string_pretty(&serde_json::Value::Object(root))
        .map_err(|e| format!("無法序列化 settings：{e}"))?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            // 拒絕 .claude/ 目錄為符號連結，避免寫入連結指向的其他位置（比照 local_rules::reject_links）
            #[cfg(unix)]
            if parent.file_name().and_then(|n| n.to_str()) == Some(".claude") {
                if parent.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
                    return Err(format!(
                        "{} 是符號連結，不寫入設定檔",
                        parent.display()
                    ));
                }
            }
            let newly_created = !parent.exists();
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("無法建立目錄 {}：{e}", parent.display()))?;
            // .claude/ 目錄新建時設為 0700（cfg(unix)；既有目錄不改權限）
            #[cfg(unix)]
            if newly_created
                && parent.file_name().and_then(|n| n.to_str()) == Some(".claude")
            {
                let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
            }
        }
    }
    // 新建檔案：建立時即指定 0600（cfg(unix)）；after_create 僅在寫入本機層 settings_path 時呼叫（REQ-322 FR-322-03、OQ-2）
    let is_local_layer = path == crate::local_rules::settings_path(
        &std::env::current_dir().unwrap_or_default()
    );
    if !existed {
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(path)
                .and_then(|mut f| std::io::Write::write_all(&mut f, content.as_bytes()))
                .map_err(|e| format!("無法寫入 {}：{e}", path.display()))?;
        }
        #[cfg(not(unix))]
        {
            std::fs::write(path, content.as_bytes())
                .map_err(|e| format!("無法寫入 {}：{e}", path.display()))?;
        }
        if is_local_layer {
            if let Some(root) = path.parent().and_then(|p| p.parent()) {
                let _ = crate::local_rules::after_create(root);
            }
        }
    } else {
        std::fs::write(path, content.as_bytes())
            .map_err(|e| format!("無法寫入 {}：{e}", path.display()))?;
    }
    Ok(AddOutcome::Added)
}

/// 自 settings 檔移除完全符合的規則（允許移除無效規則）。回傳是否有移除。
pub fn remove_rule_from_file(path: &Path, list: RuleList, rule: &str) -> Result<bool, String> {
    if !crate::link_registry::exists(path) {
        return Ok(false);
    }
    // 拒絕 .claude/ 目錄為符號連結（比照 local_rules::reject_links）
    #[cfg(unix)]
    if let Some(parent) = path.parent() {
        if parent.file_name().and_then(|n| n.to_str()) == Some(".claude") {
            if parent.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(format!(
                    "{} 是符號連結，不寫入設定檔",
                    parent.display()
                ));
            }
        }
    }
    // 拒絕符號連結：避免寫進連結指向的其他位置（REQ-322 / D-230）
    if path.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(format!(
            "{} 是符號連結，不寫入設定檔",
            path.display()
        ));
    }
    if is_yaml_path(path) {
        return Err(format!(
            "{} 是 YAML 設定檔，請手動從 permissions.{} 移除該規則",
            path.display(),
            list.as_str()
        ));
    }
    let mut root = read_json_object(path)?;
    let permissions = match root.get_mut("permissions").and_then(|v| v.as_object_mut()) {
        Some(p) => p,
        None => return Ok(false),
    };
    let arr = match permissions
        .get_mut(list.as_str())
        .and_then(|v| v.as_array_mut())
    {
        Some(a) => a,
        None => return Ok(false),
    };
    let before = arr.len();
    arr.retain(|v| v.as_str() != Some(rule));
    let removed = arr.len() != before;
    if removed {
        let content = serde_json::to_string_pretty(&serde_json::Value::Object(root))
            .map_err(|e| format!("無法序列化 settings：{e}"))?;
        std::fs::write(path, content).map_err(|e| format!("無法寫入 {}：{e}", path.display()))?;
    }
    Ok(removed)
}

/// `/permissions add|remove <list> <rule>` 的本機處理（`-p` 與斜線指令共用，不送模型）。
/// 寫入目標為 `destination::permission_destination()`（專案本機層 `.claude/settings.local.json`；
/// `$OMMD_SETTINGS_FILE` 為 opt-out）；錯誤時不寫入任何 settings 檔。
pub fn permission_add_remove(adding: bool, list: RuleList, rule: &str) -> Result<String, String> {
    let target = destination::permission_destination();
    if adding {
        match add_rule_to_file(&target, list, rule) {
            Ok(AddOutcome::Added) => Ok(format!("已新增 {list} 規則 '{rule}' 至 {}（下次啟動生效）", target.display())),
            Ok(AddOutcome::AlreadyPresent) => Ok(format!("規則 '{rule}' 已存在於 {}，未重複新增", target.display())),
            Err(e) => Err(format!("拒絕：{e}\n未寫入任何 settings 檔案。")),
        }
    } else {
        match remove_rule_from_file(&target, list, rule) {
            Ok(true) => Ok(format!("已從 {} 移除 {list} 規則 '{rule}'", target.display())),
            Ok(false) => Ok(format!("{} 的 {list} 清單中找不到規則 '{rule}'，可用 /permissions list 查看規則所在的檔案。", target.display())),
            Err(e) => Err(format!("移除失敗：{e}")),
        }
    }
}

// ---------- Deny 規則執行（BOOT-3 / A7） ----------

/// 解析規則為（工具名, pattern）。裸工具名（無括號）回傳 `None` pattern（視為 `Tool(**)`）。
/// 解析規則與 [`check_rule`] 相同（平衡括號、引號內括號不計深度）。
pub fn parse_rule_parts(rule: &str) -> Option<(String, Option<String>)> {
    parse_rule(rule)
        .ok()
        .map(|p| (p.tool, p.pattern.map(|p| p.trim().to_string())))
}

/// 規則比對的 pattern 語意（FR-153-05 / FR-153-07）：
/// - 結尾 `:*` 視為 ` *`（`Bash(git:*)` ≡ `Bash(git *)`）。
/// - 結尾 ` *` 且該 `*` 為 pattern 中唯一萬用字元時，同時比對去掉 ` *` 後的裸前綴
///   （`Bash(git *)` 也命中 `git`）。
pub(crate) fn pattern_matches(pattern: &str, value: &str) -> bool {
    let owned;
    let p = match pattern.strip_suffix(":*") {
        Some(base) => {
            owned = format!("{base} *");
            owned.as_str()
        }
        None => pattern,
    };
    if glob_match(p, value) {
        return true;
    }
    if let Some(base) = p.strip_suffix(" *") {
        if !base.contains('*') && value == base {
            return true;
        }
    }
    false
}

/// glob 比對：`*` 匹配任意（含空）字元序列；`**` 行為相同。無 `*` 時為精確比對。
/// pattern 區分大小寫（命令與路徑本身區分大小寫）。
pub(crate) fn glob_match(pattern: &str, value: &str) -> bool {
    // `*` 是 ASCII，逐位元組比對與逐字元比對的結果相同
    let (p, v) = (pattern.as_bytes(), value.as_bytes());
    let (mut pi, mut vi) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while vi < v.len() {
        if pi < p.len() && p[pi] == v[vi] {
            pi += 1;
            vi += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star = Some(pi);
            mark = vi;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            vi = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

/// 判斷單一規則是否匹配；名稱對照見 [`tool_names`]。
/// 無法解析的規則一律不命中（由 [`invalid_deny_rules`] 回報）。
pub fn rule_matches(rule: &str, tool_name: &str, main_arg: Option<&str>) -> bool {
    applies(rule, RuleList::Ask, tool_name, main_arg)
}

/// 同 [`rule_matches`]，依規則所屬的清單判斷：不帶內容的 deny `Agent` 也涵蓋 subagent 工具（D-095）。
fn applies(rule: &str, list: RuleList, tool_name: &str, main_arg: Option<&str>) -> bool {
    if check_rule(rule).is_err() || is_open_allow(rule, list) {
        return false;
    }
    let Some((tool, pattern)) = parse_rule_parts(rule) else {
        return false;
    };
    // 裸工具名 == Tool(**)
    let Some(p) = pattern.filter(|p| p != "**" && p != "*") else {
        return tool_names::matches(&tool, tool_name) || (list == RuleList::Deny && tool_names::bare_deny_covers(&tool, tool_name));
    };
    // WebFetch(domain:…) 以網址的主機比對（FR-316-10、12），不作為萬用字元樣式。
    if let Some(domain) = web_fetch::domain_pattern(&p) {
        return tool_names::matches(&tool, tool_name)
            && main_arg.and_then(web_fetch::host_of).is_some_and(|host| web_fetch::matches(&domain, &host));
    }
    // 此工具沒有可比對的主參數時，只有全匹配規則能命中
    tool_names::matches(&tool, tool_name) && main_arg.is_some_and(|arg| pattern_matches(&p, arg))
}

/// 網址無法解析時（沒有主機），存在任何 `WebFetch(domain:…)` 的 deny 或 ask 規則就要詢問，不得放行（SA-355 c-2a）。
fn unresolved_webfetch_rule(deny: &[String], ask: &[String], tool_name: &str, main_arg: Option<&str>) -> Option<String> {
    if !tool_names::matches("WebFetch", tool_name) || main_arg.and_then(web_fetch::host_of).is_some() {
        return None;
    }
    deny.iter()
        .chain(ask)
        .find(|rule| is_webfetch_domain_rule(rule, tool_name))
        .cloned()
}

/// 規則是 `WebFetch(domain:…)`，且適用於 `tool_name`。
fn is_webfetch_domain_rule(rule: &str, tool_name: &str) -> bool {
    parse_rule_parts(rule).is_some_and(|(tool, pattern)| {
        tool_names::matches(&tool, tool_name) && pattern.is_some_and(|p| web_fetch::domain_pattern(&p).is_some())
    })
}

/// 回傳第一條命中的規則（原文）；無命中回傳 `None`。
fn first_matching_rule(rules: &[String], list: RuleList, tool_name: &str, main_arg: Option<&str>) -> Option<String> {
    rules.iter().find(|r| applies(r, list, tool_name, main_arg)).cloned()
}

/// 回傳第一條命中的 deny 規則（原文）；無命中回傳 `None`。
pub fn deny_rule_violation(
    rules: &[String],
    tool_name: &str,
    main_arg: Option<&str>,
) -> Option<String> {
    first_matching_rule(rules, RuleList::Deny, tool_name, main_arg)
}

/// 規則評估結果（deny > ask > allow 的優先序見 [`evaluate_rules`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleDecision {
    /// 未命中任何規則。
    Unmatched,
    /// 命中 allow 規則（附規則原文）。
    Allow(String),
    /// 命中 ask 規則（附規則原文）。
    Ask(String),
    /// 命中 deny 規則（附規則原文）。
    Deny(String),
}

/// 依 deny > ask > allow 的優先序評估三層規則（FR-153-04/07）。
/// 回傳命中的第一個（依優先序）決策；無命中回傳 `Unmatched`。
/// Bash 命令逐段比對（D-219），並以最嚴的 `ShellKind::Sh` 解讀；實際執行前的判定以 [`bash::judge`]
/// 傳入選用的 shell 與環境。
pub fn evaluate_rules(
    allow: &[String],
    ask: &[String],
    deny: &[String],
    tool_name: &str,
    main_arg: Option<&str>,
) -> RuleDecision {
    if let Some(command) = main_arg.filter(|_| tool_name.eq_ignore_ascii_case("bash")) {
        return bash::judge(Default::default(), allow, ask, deny, command, None).decision;
    }
    if let Some(r) = first_matching_rule(deny, RuleList::Deny, tool_name, main_arg) {
        return RuleDecision::Deny(r);
    }
    // 無法解析的網址不得因此放行，也不得降為詢問而蓋過 deny（SA-355 c-2a 審查）。
    if let Some(r) = unresolved_webfetch_rule(deny, ask, tool_name, main_arg) {
        return RuleDecision::Ask(r);
    }
    if let Some(r) = first_matching_rule(ask, RuleList::Ask, tool_name, main_arg) {
        return RuleDecision::Ask(r);
    }
    if let Some(r) = first_matching_rule(allow, RuleList::Allow, tool_name, main_arg) {
        return RuleDecision::Allow(r);
    }
    RuleDecision::Unmatched
}

/// 列出無法解析、將被略過的規則及原因（供啟動時 stderr 警告；不得靜默略過）。
pub fn invalid_deny_rules(rules: &[String]) -> Vec<(String, String)> {
    rules
        .iter()
        .filter_map(|r| check_rule(r).err().map(|e| (r.clone(), e)))
        .collect()
}

#[cfg(test)]
mod tests;

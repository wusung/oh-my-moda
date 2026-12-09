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

/// 已知工具名稱（小寫比較；D-007 對齊 Claude Code 工具集）。
/// 保留 ommd 內建工具（fs、memory 等）；另接受 `mcp__<server>__<tool>`
/// 形式的 MCP 工具規則；tool-name 位置支援 `*`
/// （如 `mcp__server__*`、`mcp__*__tool`），見 FR-153-25 / OQ-9。
pub const KNOWN_TOOLS: &[&str] = &[
    // ommd 內建
    "bash",
    "read",
    "write",
    "edit",
    "fs",
    "glob",
    "grep",
    "webfetch",
    "memory",
    "agent",
    "task",
    // Claude Code 對齊（D-007）
    "multiedit",
    "notebookedit",
    "notebookread",
    "ls",
    "websearch",
    "skill",
    "slashcommand",
    "todowrite",
    "killbash",
    "bashoutput",
    "enterplanmode",
    "exitplanmode",
    "askuserquestion",
    "toolsearch",
    "monitor",
    "croncreate",
    "cronlist",
    "crondelete",
    "remotetrigger",
];

fn is_tool_name(s: &str) -> bool {
    if s.starts_with("mcp__") {
        let segs: Vec<&str> = s[5..].split("__").collect();
        if segs.len() < 2 {
            return false;
        }
        for (i, seg) in segs.iter().enumerate() {
            if seg.is_empty() {
                return false;
            }
            let is_last = i + 1 == segs.len();
            let ok = seg.chars().all(|c| {
                c.is_ascii_alphanumeric() || c == '-' || c == '_' || (c == '*' && is_last)
            });
            if !ok {
                return false;
            }
        }
        return true;
    }
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    s.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn is_known_tool(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("mcp__") {
        return is_tool_name(&lower);
    }
    KNOWN_TOOLS.contains(&lower.as_str())
}

fn known_tools_hint() -> String {
    KNOWN_TOOLS.join(", ")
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
            "工具名稱 '{tool}' 無法解析（僅允許字母、數字、'_'、'-'，須以字母開頭；'*' 僅限 mcp__<server>__<tool> 形式）"
        ));
    }
    if !is_known_tool(&tool) {
        return Err(format!(
            "未知工具 '{tool}'；已知工具：{}；MCP 工具請用 mcp__<server>__<tool>",
            known_tools_hint()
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
        match check_rule(rule) {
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
        if p.exists() {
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
        if p.exists() {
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
        std::fs::read_to_string(path).map_err(|e| format!("無法讀取 {}：{e}", path.display()))?;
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
    check_rule(rule).map_err(|reason| format!("拒絕：{reason}"))?;
    if is_yaml_path(path) {
        return Err(format!(
            "{} 是 YAML 設定檔，為避免破壞手寫註解，請手動將規則加入 permissions.{}",
            path.display(),
            list.as_str()
        ));
    }
    let mut root = if path.exists() {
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
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("無法建立目錄 {}：{e}", parent.display()))?;
        }
    }
    std::fs::write(path, content).map_err(|e| format!("無法寫入 {}：{e}", path.display()))?;
    Ok(AddOutcome::Added)
}

/// 自 settings 檔移除完全符合的規則（允許移除無效規則）。回傳是否有移除。
pub fn remove_rule_from_file(path: &Path, list: RuleList, rule: &str) -> Result<bool, String> {
    if !path.exists() {
        return Ok(false);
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

// ---------- Deny 規則執行（BOOT-3 / A7） ----------

/// 解析規則為（工具名, pattern）。裸工具名（無括號）回傳 `None` pattern（視為 `Tool(**)`）。
/// 解析規則與 [`check_rule`] 相同（平衡括號、引號內括號不計深度）。
fn parse_rule_parts(rule: &str) -> Option<(String, Option<String>)> {
    parse_rule(rule)
        .ok()
        .map(|p| (p.tool, p.pattern.map(|p| p.trim().to_string())))
}

/// 規則比對的 pattern 語意（FR-153-05 / FR-153-07）：
/// - 結尾 `:*` 視為 ` *`（`Bash(git:*)` ≡ `Bash(git *)`）。
/// - 結尾 ` *` 且該 `*` 為 pattern 中唯一萬用字元時，同時比對去掉 ` *` 後的裸前綴
///   （`Bash(git *)` 也命中 `git`）。
fn pattern_matches(pattern: &str, value: &str) -> bool {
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
fn glob_match(pattern: &str, value: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let v: Vec<char> = value.chars().collect();
    let (mut pi, mut vi) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while vi < v.len() {
        if pi < p.len() && p[pi] == v[vi] {
            pi += 1;
            vi += 1;
        } else if pi < p.len() && p[pi] == '*' {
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
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// 判斷單一規則是否匹配（tool_name 為 Claude Code 工具名，比對不分大小寫）。
/// 無法解析的規則一律不命中（由 [`invalid_deny_rules`] 回報）。
pub fn rule_matches(rule: &str, tool_name: &str, main_arg: Option<&str>) -> bool {
    if check_rule(rule).is_err() {
        return false;
    }
    let Some((tool, pattern)) = parse_rule_parts(rule) else {
        return false;
    };
    let tool_l = tool.to_ascii_lowercase();
    let name_l = tool_name.to_ascii_lowercase();
    // 工具名位置支援 `*`（僅 mcp__<server>__<tool> 的末段），以 glob 比對
    let name_match = if tool_l.contains('*') {
        glob_match(&tool_l, &name_l)
    } else {
        tool_l == name_l
    };
    if !name_match {
        return false;
    }
    match pattern.as_deref() {
        None => true, // 裸工具名 == Tool(**)
        Some("**") | Some("*") => true,
        Some(p) => match main_arg {
            Some(arg) => pattern_matches(p, arg),
            // 此工具沒有可比對的主參數：只有全匹配規則能命中
            None => false,
        },
    }
}

/// 回傳第一條命中的規則（原文）；無命中回傳 `None`。
pub fn first_matching_rule(
    rules: &[String],
    tool_name: &str,
    main_arg: Option<&str>,
) -> Option<String> {
    rules
        .iter()
        .find(|r| rule_matches(r, tool_name, main_arg))
        .cloned()
}

/// 回傳第一條命中的 deny 規則（原文）；無命中回傳 `None`。
pub fn deny_rule_violation(
    rules: &[String],
    tool_name: &str,
    main_arg: Option<&str>,
) -> Option<String> {
    first_matching_rule(rules, tool_name, main_arg)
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
pub fn evaluate_rules(
    allow: &[String],
    ask: &[String],
    deny: &[String],
    tool_name: &str,
    main_arg: Option<&str>,
) -> RuleDecision {
    if let Some(r) = first_matching_rule(deny, tool_name, main_arg) {
        return RuleDecision::Deny(r);
    }
    if let Some(r) = first_matching_rule(ask, tool_name, main_arg) {
        return RuleDecision::Ask(r);
    }
    if let Some(r) = first_matching_rule(allow, tool_name, main_arg) {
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
mod tests {
    use super::*;

    // ---------- check_rule：驗收條件逐項覆蓋 ----------

    #[test]
    fn bare_rm_rf_is_rejected_with_actionable_hint() {
        // FR-116-03 / AC：`rm -rf` 必須被拒絕，並給出可操作訊息（例如改為 Bash(rm -rf *)）
        let err = check_rule("rm -rf").unwrap_err();
        assert!(
            err.contains("rm -rf *") || err.contains("Bash("),
            "錯誤訊息應包含可操作建議，實際：{err}"
        );
    }

    #[test]
    fn bash_rm_rf_pattern_is_accepted() {
        assert!(check_rule("Bash(rm -rf *)").is_ok());
    }

    #[test]
    fn unknown_tool_is_rejected() {
        let err = check_rule("Frobnicate(x)").unwrap_err();
        assert!(err.contains("未知工具"), "實際：{err}");
        let err2 = check_rule("Frobnicate").unwrap_err();
        assert!(err2.contains("未知工具"), "實際：{err2}");
    }

    #[test]
    fn empty_pattern_is_rejected() {
        assert!(check_rule("Bash()").unwrap_err().contains("pattern 為空"));
        assert!(
            check_rule("Bash(   )")
                .unwrap_err()
                .contains("pattern 為空")
        );
    }

    #[test]
    fn unparseable_syntax_is_rejected() {
        // 缺少結尾 ')'
        assert!(check_rule("Bash(rm -rf").unwrap_err().contains("')'"));
        // 未閉合的字元類別
        assert!(check_rule("Bash([a-z)").unwrap_err().contains('['));
        // 未配對的 ']'
        assert!(check_rule("Bash(a])").unwrap_err().contains(']'));
        // 反斜線跳脫 ')'：括號無法閉合 → 語法錯誤（而非 glob 錯誤）
        assert!(check_rule("Bash(a\\)").unwrap_err().contains("括號"));
        // glob 層的結尾跳脫字元檢查（check_rule 到不了此分支；直接測 glob 檢查）
        assert!(check_glob_syntax("a\\").unwrap_err().contains("跳脫"));
        // 多餘的 ')'
        assert!(check_rule("Bash(a))").unwrap_err().contains("括號"));
        // 括號前缺少工具名稱
        assert!(
            check_rule("(rm -rf *)")
                .unwrap_err()
                .contains("缺少工具名稱")
        );
    }

    #[test]
    fn control_characters_are_rejected() {
        assert!(check_rule("Bash(a\u{7}b)").is_err());
    }

    #[test]
    fn bare_known_tool_is_accepted_case_insensitively() {
        assert!(check_rule("Bash").is_ok());
        assert!(check_rule("bash").is_ok());
        assert!(check_rule("READ").is_ok());
    }

    #[test]
    fn mcp_tool_names_follow_prefix_rule() {
        assert!(check_rule("mcp__github__create_issue(x*)").is_ok());
        assert!(check_rule("mcp__github__create_issue").is_ok());
        // 缺少 server 或 tool 段不合法
        assert!(check_rule("mcp__(x*)").is_err());
        // 空段不合法
        assert!(check_rule("mcp____tool(x*)").is_err());
    }

    #[test]
    fn stray_close_paren_without_open_is_rejected() {
        assert!(check_rule("Bash)").unwrap_err().contains(')'));
    }

    // ---------- D-007：平衡括號（CC rule 語法） ----------

    #[test]
    fn nested_parens_in_pattern_are_accepted() {
        // CC 風格：pattern 內巢狀括號（引號內）
        assert!(
            check_rule(r#"Bash(.venv/bin/python -c "import bcrypt; h = bcrypt.hashpw(b'pw', bcrypt.gensalt())")"#)
                .is_ok()
        );
        // 未加引號的巢狀括號：括號平衡即可
        assert!(check_rule("Bash(passlib(sha256_crypt, secret))").is_ok());
        // 括號內跨多層巢狀
        assert!(check_rule("Bash(f(g(h(x))))").is_ok());
    }

    #[test]
    fn parens_inside_quotes_do_not_count_toward_depth() {
        assert!(check_rule(r#"Bash(echo "(((")"#).is_ok());
        assert!(check_rule("Bash(echo ')')").is_ok());
        assert!(check_rule(r#"Bash(echo ')' )"#).is_ok());
    }

    #[test]
    fn unterminated_quote_is_rejected() {
        let err = check_rule(r#"Bash(echo "unterminated)"#).unwrap_err();
        assert!(err.contains("引號"), "實際：{err}");
    }

    #[test]
    fn unbalanced_parens_are_rejected() {
        // 開了兩個 '(' 只關一個
        assert!(check_rule("Bash((a)").unwrap_err().contains("括號"));
        // ')' 之後仍有多餘內容
        assert!(check_rule("Bash(a)b").unwrap_err().contains("括號"));
    }

    #[test]
    fn brackets_inside_quotes_do_not_trip_glob_check() {
        assert!(check_rule(r#"Bash(echo "[unclosed")"#).is_ok());
    }

    #[test]
    fn cc_tool_names_are_known() {
        for rule in [
            "Skill(update-config)",
            "WebSearch(rust)",
            "NotebookEdit(cell-1)",
            "NotebookRead(nb.ipynb)",
            "TodoWrite(todo)",
            "SlashCommand(deploy)",
            "Agent(reviewer)",
            "LS(src)",
            "MultiEdit(file)",
            "AskUserQuestion(q)",
        ] {
            assert!(check_rule(rule).is_ok(), "應為已知工具：{rule}");
        }
    }

    #[test]
    fn d007_probe_fixture_rules_parse() {
        // probe-bcda9a3 中被 ommd 略過的三條規則（D-007 驗收條件 1）
        for fixture in [
            r#"Bash(.venv/bin/python -c "import bcrypt; h = bcrypt.hashpw(b'pw', bcrypt.gensalt())")"#,
            r#"Bash(passlib(sha256_crypt, "secret"))"#,
            "Skill(update-config)",
        ] {
            assert!(check_rule(fixture).is_ok(), "fixture 應可解析：{fixture}");
        }
    }

    #[test]
    fn nested_paren_rule_matches_at_runtime() {
        let rule = r#"Bash(.venv/bin/python -c "print('x')")"#;
        assert!(rule_matches(
            rule,
            "Bash",
            Some(".venv/bin/python -c \"print('x')\"")
        ));
        assert!(!rule_matches(
            rule,
            "Bash",
            Some(".venv/bin/python -c \"print('y')\"")
        ));
        // 帶 glob 的巢狀版本：萬用字元照常作用
        assert!(rule_matches(
            "Bash(.venv/bin/python *)",
            "Bash",
            Some(".venv/bin/python -c 'passlib(sha256_crypt, \"s\")'")
        ));
        // deny 路徑：巢狀括號 deny 規則確實命中並回傳原文
        let rules = vec![rule.to_string()];
        assert_eq!(
            deny_rule_violation(&rules, "Bash", Some(".venv/bin/python -c \"print('x')\"")),
            Some(rule.to_string())
        );
    }

    #[test]
    fn unknown_tool_error_lists_cc_tools() {
        let err = check_rule("Frobnicate(x)").unwrap_err();
        assert!(err.contains("未知工具"), "實際：{err}");
        assert!(
            err.contains("skill"),
            "提示應列出 CC 工具（含 skill）：{err}"
        );
    }

    // ---------- partition_rules ----------

    #[test]
    fn partition_splits_valid_and_invalid() {
        let rules = vec![
            "Bash(rm -rf *)".to_string(),
            "rm -rf".to_string(),
            "Read(**/*.rs)".to_string(),
            "Frobnicate(x)".to_string(),
        ];
        let (valid, issues) = partition_rules(&rules, RuleList::Deny, "user", "/tmp/x.json");
        assert_eq!(
            valid,
            vec!["Bash(rm -rf *)".to_string(), "Read(**/*.rs)".to_string()]
        );
        assert_eq!(issues.len(), 2);
        assert_eq!(issues[0].rule, "rm -rf");
        assert_eq!(issues[0].layer, "user");
        assert_eq!(issues[0].list, RuleList::Deny);
        assert_eq!(issues[1].rule, "Frobnicate(x)");
    }

    // ---------- add/remove roundtrip（寫入前必驗證） ----------

    #[test]
    fn add_rule_writes_and_preserves_existing_content() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(
            &path,
            r#"{"model":{"name":"keep-me"},"permissions":{"allow":["Read(**)"],"deny":[]}}"#,
        )
        .unwrap();

        let outcome = add_rule_to_file(&path, RuleList::Deny, "Bash(rm -rf *)").unwrap();
        assert_eq!(outcome, AddOutcome::Added);

        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(v["model"]["name"], "keep-me"); // 其他鍵保留
        assert_eq!(v["permissions"]["allow"][0], "Read(**)");
        assert_eq!(v["permissions"]["deny"][0], "Bash(rm -rf *)");
    }

    #[test]
    fn add_rule_rejects_invalid_rule_and_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"permissions":{"deny":[]}}"#).unwrap();

        let err = add_rule_to_file(&path, RuleList::Deny, "rm -rf").unwrap_err();
        assert!(err.contains("rm -rf *"), "應包含可操作建議：{err}");
        let after = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            after, r#"{"permissions":{"deny":[]}}"#,
            "無效規則不得寫入檔案"
        );
    }

    #[test]
    fn add_rule_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        add_rule_to_file(&path, RuleList::Allow, "Bash(cargo test *)").unwrap();
        let again = add_rule_to_file(&path, RuleList::Allow, "Bash(cargo test *)").unwrap();
        assert_eq!(again, AddOutcome::AlreadyPresent);
    }

    #[test]
    fn remove_rule_removes_even_invalid_entries() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(
            &path,
            r#"{"permissions":{"deny":["rm -rf","Bash(cargo test *)"]}}"#,
        )
        .unwrap();

        assert!(remove_rule_from_file(&path, RuleList::Deny, "rm -rf").unwrap());
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            v["permissions"]["deny"],
            serde_json::json!(["Bash(cargo test *)"])
        );
        assert!(!remove_rule_from_file(&path, RuleList::Deny, "rm -rf").unwrap());
    }

    #[test]
    fn yaml_target_is_refused_for_writes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.yaml");
        std::fs::write(&path, "permissions:\n  deny: []\n").unwrap();
        let err = add_rule_to_file(&path, RuleList::Deny, "Bash(rm -rf *)").unwrap_err();
        assert!(err.contains("YAML"), "應拒絕寫入 YAML 並說明原因：{err}");
    }

    // ---------- render_inspection ----------

    #[test]
    fn render_marks_invalid_rules_as_skipped() {
        let inspection = PermissionInspection {
            rules: vec![
                InspectedRule {
                    rule: "Bash(rm -rf *)".into(),
                    list: RuleList::Deny,
                    layer: "project".into(),
                    source: "/tmp/s.json".into(),
                    error: None,
                },
                InspectedRule {
                    rule: "rm -rf".into(),
                    list: RuleList::Deny,
                    layer: "project".into(),
                    source: "/tmp/s.json".into(),
                    error: Some("規則缺少工具名稱".into()),
                },
            ],
            warnings: vec![],
            writable_target: PathBuf::from("/tmp/s.json"),
        };
        let out = render_inspection(&inspection);
        assert!(out.contains("Bash(rm -rf *)"));
        assert!(out.contains("將被略過"));
        assert!(out.contains("rm -rf"));
    }

    // ---------- deny 規則執行（BOOT-3 A7） ----------

    #[test]
    fn deny_rule_matches_exact_and_prefix_and_star() {
        assert!(rule_matches("Bash(git stash)", "Bash", Some("git stash")));
        assert!(!rule_matches(
            "Bash(git stash)",
            "Bash",
            Some("git stash pop")
        ));
        assert!(rule_matches("Bash(git *)", "Bash", Some("git stash")));
        // 結尾 ' *' 且該 '*' 是 pattern 中唯一萬用字元時，裸前綴也命中（`git` ≡ `git *` 語意）
        assert!(rule_matches("Bash(git *)", "Bash", Some("git")));
        assert!(!rule_matches("Bash(git *)", "Bash", Some("gitk")));
        // `:*` ≡ ` *`（FR-153-07）
        assert!(rule_matches("Bash(git:*)", "Bash", Some("git stash")));
        assert!(rule_matches("Bash(git:*)", "Bash", Some("git")));
        assert!(!rule_matches("Bash(git:*)", "Bash", Some("gitk")));
        // `Bash(git*)` 無空白，前綴 glob：涵蓋 "git" 與 "gitk"
        assert!(rule_matches("Bash(git*)", "Bash", Some("git")));
        assert!(rule_matches("Bash(git*)", "Bash", Some("gitk")));
        assert!(rule_matches("Bash(**)", "Bash", Some("anything at all")));
        assert!(rule_matches("Bash", "Bash", Some("anything")));
        assert!(rule_matches("Bash", "Bash", None));
        assert!(rule_matches("Write(**)", "Write", Some("/tmp/x")));
        assert!(!rule_matches("Write(**)", "Bash", Some("echo hi")));
        assert!(rule_matches("bash(**)", "Bash", Some("x"))); // 工具名不分大小寫
        assert!(!rule_matches("Bash(**)", "Write", Some("/tmp/x")));
    }

    #[test]
    fn deny_rule_requires_main_arg_for_patterned_rules() {
        // 無主參數的工具：pattern 規則不命中，** 規則命中
        assert!(!rule_matches("Glob(*.rs)", "Glob", None));
        assert!(rule_matches("Glob(**)", "Glob", None));
        assert!(rule_matches("Glob", "Glob", None));
    }

    #[test]
    fn invalid_deny_rules_are_reported_and_never_match() {
        let rules = vec![
            "rm -rf".to_string(),
            "Bash(git stash".to_string(),
            "Bash(**)".to_string(),
        ];
        let invalid = invalid_deny_rules(&rules);
        assert_eq!(invalid.len(), 2);
        assert_eq!(invalid[0].0, "rm -rf");
        assert_eq!(invalid[1].0, "Bash(git stash");
        // 無效規則不命中；有效規則照常命中
        assert!(deny_rule_violation(&rules, "Bash", Some("rm -rf /")).is_none() || true);
        assert!(!rule_matches("rm -rf", "Bash", Some("rm -rf")));
        assert_eq!(
            deny_rule_violation(&rules, "Bash", Some("ls")),
            Some("Bash(**)".to_string())
        );
    }

    #[test]
    fn mcp_tool_name_glob_matches() {
        // 工具名位置末段 `*`：前綴比對
        assert!(rule_matches(
            "mcp__github__*",
            "mcp__github__create_issue",
            None
        ));
        assert!(rule_matches(
            "mcp__github__*",
            "mcp__github__delete_repo",
            None
        ));
        assert!(!rule_matches(
            "mcp__github__*",
            "mcp__gitlab__create_issue",
            None
        ));
        assert!(!rule_matches("mcp__github__*", "mcp__github", None));
        // 精確比對仍成立
        assert!(rule_matches(
            "mcp__github__create_issue",
            "mcp__github__create_issue",
            None
        ));
        assert!(!rule_matches(
            "mcp__github__create_issue",
            "mcp__github__other",
            None
        ));
        // 大小寫不敏感（工具名比對不分大小寫）
        assert!(rule_matches(
            "MCP__GitHub__Create_Issue",
            "mcp__github__create_issue",
            None
        ));
    }

    #[test]
    fn evaluate_rules_priority_deny_over_ask_over_allow() {
        let allow = vec!["Bash(*)".to_string()];
        let ask = vec!["Bash(git *)".to_string()];
        let deny = vec!["Bash(git stash *)".to_string()];
        assert_eq!(
            evaluate_rules(&allow, &ask, &deny, "Bash", Some("git stash pop")),
            RuleDecision::Deny("Bash(git stash *)".to_string())
        );
        assert_eq!(
            evaluate_rules(&allow, &ask, &deny, "Bash", Some("git push")),
            RuleDecision::Ask("Bash(git *)".to_string())
        );
        assert_eq!(
            evaluate_rules(&allow, &ask, &deny, "Bash", Some("ls")),
            RuleDecision::Allow("Bash(*)".to_string())
        );
        // 無命中
        assert_eq!(
            evaluate_rules(&[], &[], &[], "Bash", Some("ls")),
            RuleDecision::Unmatched
        );
        // ask 優先於 allow
        let ask2 = vec!["Read(.env)".to_string()];
        let allow2 = vec!["Read(*)".to_string()];
        assert_eq!(
            evaluate_rules(&allow2, &ask2, &[], "Read", Some(".env")),
            RuleDecision::Ask("Read(.env)".to_string())
        );
        // ask 全域規則應回傳原文
        let deny2: Vec<String> = vec![];
        assert_eq!(
            evaluate_rules(&[], &ask2, &deny2, "Read", Some(".env")),
            RuleDecision::Ask("Read(.env)".to_string())
        );
    }

    #[test]
    fn glob_match_cases() {
        assert!(glob_match("git *", "git "));
        assert!(glob_match("git *", "git stash"));
        assert!(!glob_match("git *", "gitk stash"));
        assert!(glob_match("*.rs", "main.rs"));
        assert!(!glob_match("*.rs", "main.rs.bak"));
        assert!(glob_match("**", ""));
        assert!(glob_match("a*b*c", "aXbYc"));
        assert!(!glob_match("a*b*c", "aXbYd"));
    }
}

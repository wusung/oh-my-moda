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

use serde_json::Value;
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
    "enterworktree",
    "exitplanmode",
    "exitreeworktree",
    "askuserquestion",
    "toolsearch",
    "monitor",
    "croncreate",
    "cronlist",
    "crondelete",
    "remotetrigger",
    "listmcpresourcestool", "readmcpresourcetool", // SA-305（Lead OQ-2）
];

/// `mcp__<server>`（整個 server，SA-305 FR-287-09）、`mcp__*` 與 `mcp__<server>__<tool>`。
fn is_tool_name(s: &str) -> bool {
    if s.starts_with("mcp__") {
        let segs: Vec<&str> = s[5..].split("__").collect();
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
pub(crate) fn parse_rule_parts(rule: &str) -> Option<(String, Option<String>)> {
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

// MCP 參數級規則：`mcp__<server>__<tool>(<param>:<pattern>)`（FR-266-01～03）。
// 整層工具規則 `mcp__<server>__<tool>(**)` 亦受支援；不影響既有工具層級規則（NFR-266-01）。
pub fn mcp_full_tool_name(server: &str, tool: &str) -> String {
    format!("mcp__{server}__{tool}")
}

/// 從 `mcp` 工具參數擷取 (server, tool, tool_args)；僅 call_tool 且欄位齊全時回傳 Some。
pub fn mcp_call_info(args: &Value) -> Option<(&str, &str, &Value)> {
    if args.get("operation").and_then(Value::as_str) != Some("call_tool") {
        return None;
    }
    let server = args.get("server_name").and_then(Value::as_str)?;
    let tool = args.get("tool_name").and_then(Value::as_str)?;
    let tool_args = args.get("tool_args")?;
    Some((server, tool, tool_args))
}

/// 判斷單一規則是否命中 MCP 呼叫（整層或參數級 `param:pattern`）。
pub fn mcp_rule_matches(rule: &str, server: &str, tool: &str, tool_args: &Value) -> bool {
    if check_rule(rule).is_err() {
        return false;
    }
    let Some((rule_tool, pattern)) = parse_rule_parts(rule) else {
        return false;
    };
    let full = mcp_full_tool_name(server, tool);
    let rule_tool_l = rule_tool.to_ascii_lowercase();
    let full_l = full.to_ascii_lowercase();
    let name_match = if rule_tool_l.contains('*') {
        glob_match(&rule_tool_l, &full_l)
    } else {
        rule_tool_l == full_l
    };
    if !name_match {
        return false;
    }
    match pattern.as_deref() {
        None | Some("**") | Some("*") => true,
        Some(p) => match p.split_once(':') {
            Some((param, sub)) => match tool_args.get(param.trim()) {
                Some(v) => v.as_str().map_or(false, |s| pattern_matches(sub.trim(), s)),
                None => false,
            },
            None => false, // 非參數級模式，MCP 無主參數可比對
        },
    }
}

/// 找出第一條命中的 MCP 規則（原文）。
pub fn first_matching_mcp_rule(
    rules: &[String],
    server: &str,
    tool: &str,
    tool_args: &Value,
) -> Option<String> {
    rules
        .iter()
        .find(|r| mcp_rule_matches(r, server, tool, tool_args))
        .cloned()
}

/// 依 deny > ask > allow 優先序評估 MCP 規則（FR-266-01～03）。
pub fn evaluate_mcp_rules(
    allow: &[String],
    ask: &[String],
    deny: &[String],
    server: &str,
    tool: &str,
    tool_args: &Value,
) -> RuleDecision {
    first_matching_mcp_rule(deny, server, tool, tool_args)
        .map(RuleDecision::Deny)
        .or_else(|| first_matching_mcp_rule(ask, server, tool, tool_args).map(RuleDecision::Ask))
        .or_else(|| first_matching_mcp_rule(allow, server, tool, tool_args).map(RuleDecision::Allow))
        .unwrap_or(RuleDecision::Unmatched)
}

/// 從 `mcp` 工具呼叫參數評估參數級/整層工具 deny/ask/allow 規則。
/// 非 call_tool 或欄位缺失時回傳 `Unmatched`（交由一般規則路徑）。
pub fn evaluate_mcp_for_tool_args(
    allow: &[String],
    ask: &[String],
    deny: &[String],
    tool_args: &Value,
) -> RuleDecision {
    let Some((server, tool, mcp_args)) = mcp_call_info(tool_args) else {
        return RuleDecision::Unmatched;
    };
    evaluate_mcp_rules(allow, ask, deny, server, tool, mcp_args)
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

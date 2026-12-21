//! 權限決策核心（SA-153 / REQ-153）。
//!
//! 全部函式為純函式（NFR-153-05）：輸入 mode × rules × tool call（+ cwd 等參數），
//! 輸出決策，不做 I/O、不讀環境變數、不碰 stdin。測試可直接單元測試完整矩陣。
//!
//! 規則優先序（FR-153-04/07）：deny > ask > allow；未命中任何規則時依 mode 決定
//! （`decide` 的 `RuleDecision::Unmatched` 分支）。
//!
//! `fail_closed`（FR-153-12/15）：settings 解析失敗時設為 true。此時任何
//! 「放行／詢問效果」都被鉗制——非互動（或 prompts≠user）環境拒絕；互動且 `prompts == user`
//! 改為逐次詢問。

use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use crate::permission_rules::RuleDecision;
use crate::settings::{PermissionMode, PermissionPrompts};

pub mod scope;

/// 工具呼叫的分類（供 acceptEdits 矩陣判斷）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolClass {
    /// Read/Glob/Grep 等唯讀工具（Manual 模式免提示；FR-153-05/OQ-3）
    ReadOnly,
    /// write/edit（檔案編輯），目標在工作目錄內或未帶路徑
    FileEdit,
    /// write/edit 目標在工作目錄外（D-066）；內含正規化後的絕對路徑
    FileEditOutsideWorkingDirs(PathBuf),
    /// Bash 中被辨識為「僅操作工作目錄內路徑」的 fs 指令（acceptEdits 放行範圍）
    FsCommandInCwd,
    /// Read/glob/grep 目標在工作目錄外（D-067）；內含正規化後的顯示路徑
    ReadOnlyOutsideWorkingDirs(PathBuf),
    /// 其他（需完整權限流程）
    Other,
}

/// 逐次決策結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// 直接放行。
    Allow,
    /// 需要使用者互動確認；字串為提示內容（含命中原因）。
    Prompt { reason: String },
    /// 拒絕；字串為完整錯誤訊息（含原因，供 tool_result 回饋模型）。
    Deny { reason: String },
}

/// 將 Bash 命令字串斷詞。遇到管線／重導向／鏈接／命令替換等 shell 元字元時回傳 `None`
/// （呼叫端應視為「無法安全分類」，不得放行）。
///
/// 引號：單引號內原樣保留；雙引號內處理 `\"` 與 `\\`；未加引號的 `\x` 視為 `x`。
pub fn tokenize_bash(cmd: &str) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut has_cur = false;
    let mut quote: Option<char> = None;
    let mut chars = cmd.chars();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                } else if c == '\\' && q == '"' {
                    match chars.next() {
                        Some(n) => {
                            cur.push(n);
                        }
                        None => return None,
                    }
                } else {
                    cur.push(c);
                }
            }
            None => match c {
                '\'' | '"' => {
                    quote = Some(c);
                    has_cur = true;
                }
                '\\' => match chars.next() {
                    Some(n) => {
                        cur.push(n);
                        has_cur = true;
                    }
                    None => return None,
                },
                // shell 元字元：無法以單一 argv 安全分類 → 放棄自動放行
                '|' | '&' | ';' | '<' | '>' | '`' | '$' | '(' | ')' | '{' | '}' | '\n' | '\r' => {
                    return None;
                }
                c if c.is_whitespace() => {
                    if has_cur {
                        tokens.push(std::mem::take(&mut cur));
                        has_cur = false;
                    }
                }
                _ => {
                    cur.push(c);
                    has_cur = true;
                }
            },
        }
    }
    if quote.is_some() {
        return None; // 未閉合引號
    }
    if has_cur {
        tokens.push(cur);
    }
    Some(tokens)
}

/// 詞法正規化（不碰檔案系統）：`.` 丟棄、`..` 彈出上一層、`~` 展開到 home。
pub(crate) fn lexical_normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(s) => out.push(s),
            Component::RootDir => out.push(Path::new("/")),
            Component::Prefix(p) => out.push(p.as_os_str()),
        }
    }
    out
}

/// 把命令列中的路徑字元（相對/絕對/家目錄）正規化為絕對路徑（詞法層次）。
pub fn normalize_path(arg: &str, cwd: &Path, home: Option<&Path>) -> PathBuf {
    let expanded: PathBuf = if arg == "~" {
        home.map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(arg))
    } else if let Some(rest) = arg.strip_prefix("~/") {
        match home {
            Some(h) => h.join(rest),
            None => PathBuf::from(arg),
        }
    } else {
        PathBuf::from(arg)
    };
    let abs = if expanded.is_absolute() {
        expanded
    } else {
        cwd.join(expanded)
    };
    lexical_normalize(&abs)
}

/// 路徑是否位於 root 之內（含 root 本身）；以元件為界，`/a/b2` 不屬於 `/a/b`。
pub fn path_within(path: &Path, root: &Path) -> bool {
    let root = lexical_normalize(root);
    path.starts_with(&root)
}

/// acceptEdits 自動放行的 fs 指令集（FR-153-05，PM 裁決 6）。
const FS_COMMANDS: &[&str] = &["mkdir", "touch", "mv", "cp", "rm", "rmdir", "sed", "ln"];

/// 消耗下一個參數作為路徑的旗標。
const PATH_TAKING_FLAGS: &[&str] = &["-t", "--target-directory"];

fn arg_within_cwd(arg: &str, cwd: &Path, home: Option<&Path>) -> bool {
    let p = normalize_path(arg, cwd, home);
    path_within(&p, cwd)
}

/// sed 腳本內若含 `w` 旗標指向外部檔案（如 `s/a/b/w /abs/path`、`s/a/b/w/abs/path`、
/// `w ~/x`），視為不安全——即使 sed 本身的路徑參數都在工作目錄內，`w` 仍可能
/// 把匹配內容寫到別處。命中則該命令不適用自動放行。
fn sed_script_risky(script: &str) -> bool {
    for needle in ["w /", "W /", "w ~", "W ~", "w/", "W/"] {
        if script.contains(needle) {
            return true;
        }
    }
    false
}

/// 判斷一個已斷詞的 Bash 命令是否屬於「工作目錄內 fs 指令」。
/// 所有路徑引數（含旗標跟隨的路徑）正規化後必須位於 cwd 之內，否則不算。
pub fn fs_command_in_cwd(tokens: &[String], cwd: &Path, home: Option<&Path>) -> bool {
    let Some((cmd, args)) = tokens.split_first() else {
        return false;
    };
    let base = Path::new(cmd)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(cmd);
    if !FS_COMMANDS.contains(&base) {
        return false;
    }
    let is_sed = base == "sed";
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if PATH_TAKING_FLAGS.contains(&a.as_str()) {
            i += 1;
            let Some(p) = args.get(i) else { return false };
            if !arg_within_cwd(p, cwd, home) {
                return false;
            }
            i += 1;
            continue;
        }
        if let Some(p) = a.strip_prefix("--target-directory=") {
            if !arg_within_cwd(p, cwd, home) {
                return false;
            }
            i += 1;
            continue;
        }
        if let Some(p) = a.strip_prefix("-t") {
            // -t<dir> 無空白形式
            if !p.is_empty() {
                if !arg_within_cwd(p, cwd, home) {
                    return false;
                }
                i += 1;
                continue;
            }
        }
        if a.starts_with('-') {
            // 其他旗標（如 -p、-r、-i、-f 皆不取下一個參數；-f 的腳本檔案若有，
            // 會被當成一般參數檢查其路徑）
            i += 1;
            continue;
        }
        if is_sed && sed_script_risky(a) {
            return false;
        }
        if !arg_within_cwd(a, cwd, home) {
            return false;
        }
        i += 1;
    }
    true
}

/// EnterPlanMode／ExitPlanMode（含 snake_case 登記名）：只切換 session 模式、不改檔案。
pub fn is_plan_mode_tool(tool_name: &str) -> bool {
    matches!(
        tool_name.to_ascii_lowercase().replace('_', "").as_str(),
        "enterplanmode" | "exitplanmode"
    )
}

/// 分類一次工具呼叫。`cwd`／`home` 由呼叫端提供；`requires_permission` 來自
/// 工具註冊實作的 `Tool::requires_permission`（預設 `true`，fail-safe）。
/// 免權限工具歸為 ReadOnly（Manual 模式不逐次詢問）；其餘依既有名稱／引數邏輯分類。
/// write/edit 會以檔案系統 canonicalize 目標路徑判斷是否在工作目錄內（D-066，`scope`）。
pub fn classify_tool(
    tool_name: &str,
    args: &Value,
    cwd: &Path,
    home: Option<&Path>,
    requires_permission: bool,
) -> ToolClass {
    // D-095：依工具屬性判斷是否需要權限。免權限工具（todowrite、read、subagent 家族…）
    // 在 Manual 模式下不逐次詢問；settings 的 deny／ask 規則由 decide() 優先評估，
    // 與此屬性無關（deny 一律擋）。
    if !requires_permission {
        return ToolClass::ReadOnly;
    }
    match tool_name {
        "read" | "glob" | "grep" => {
            let raw = match tool_name {
                "glob" => args.get("pattern").and_then(Value::as_str),
                _ => args.get("path").and_then(Value::as_str),
            };
            match raw {
                Some(p) if !scope::within_working_directories(Path::new(p), cwd) => {
                    let shown = scope::resolve(Path::new(p), cwd)
                        .unwrap_or_else(|| lexical_normalize(&cwd.join(p)));
                    ToolClass::ReadOnlyOutsideWorkingDirs(shown)
                }
                _ => ToolClass::ReadOnly,
            }
        }
        // FR-203-03／PM 2026-12-20：ExitPlanMode 本身即審批 UI，不走寫入權限閘（CC 不跳 y/n）。
        name if is_plan_mode_tool(name) => ToolClass::ReadOnly,
        "write" | "edit" => scope::classify_file_edit(args, cwd),
        "bash" => match args.get("command").and_then(Value::as_str) {
            Some(cmd) => match tokenize_bash(cmd) {
                Some(tokens) if fs_command_in_cwd(&tokens, cwd, home) => ToolClass::FsCommandInCwd,
                _ => ToolClass::Other,
            },
            None => ToolClass::Other,
        },
        _ => ToolClass::Other,
    }
}

/// FR-153-18(c)：從命令字串中抽出疑似路徑的片段（絕對路徑或 `~` 開頭）。
/// 直接以空白與常見分隔符切開（不需完整 shell 解析），供 denyRead 軟檢查使用。
fn path_candidates(cmd: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut flush = |cur: &mut String| {
        let t = cur.trim_matches(|c| c == '\'' || c == '"');
        if !t.is_empty() && (t.starts_with('/') || t == "~" || t.starts_with("~/")) {
            out.push(t.to_string());
        }
        cur.clear();
    };
    for c in cmd.chars() {
        match c {
            ' ' | '\t' | '\n' | '|' | '&' | ';' | '<' | '>' | '(' | ')' | '{' | '}' | '`'
            | '\'' | '"' => flush(&mut cur),
            _ => cur.push(c),
        }
    }
    flush(&mut cur);
    out
}

/// FR-153-18(c)：denyRead 軟檢查。回傳命中的 denyRead 條目（原文）；未命中回傳 None。
/// 命中即應拒絕該呼叫（軟邊界，非 OS 強制）。deny_read 條目先正規化為絕對路徑前綴。
pub fn deny_read_hit(
    command: &str,
    deny_read: &[String],
    cwd: &Path,
    home: Option<&Path>,
) -> Option<String> {
    if deny_read.is_empty() {
        return None;
    }
    let prefixes: Vec<PathBuf> = deny_read
        .iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| normalize_path(s.trim(), cwd, home))
        .collect();
    if prefixes.is_empty() {
        return None;
    }
    for cand in path_candidates(command) {
        let p = normalize_path(&cand, cwd, home);
        for (i, prefix) in prefixes.iter().enumerate() {
            if path_within(&p, prefix) {
                return Some(deny_read[i].clone());
            }
        }
    }
    None
}

/// 逐次決策主函式（FR-153-05 矩陣；純函式）。
///
/// 優先序：deny 規則 > ask 規則 > allow 規則 > mode 預設行為；
/// `fail_closed` 會把任何放行／詢問效果鉗制為拒絕（非互動或 `prompts != User`）
/// 或逐次詢問（互動且 `prompts == User`）。
#[allow(clippy::too_many_arguments)]
pub fn decide(
    mode: PermissionMode,
    prompts: PermissionPrompts,
    interactive: bool,
    class: ToolClass,
    rules: &RuleDecision,
    fail_closed: bool,
    fail_closed_source: Option<&str>,
    display: &str,
) -> Decision {
    let fail_closed_deny = || {
        Decision::Deny {
        reason: match fail_closed_source {
            Some(src) => format!(
                "permission denied by settings (fail-closed): failed to parse settings ({src}), treating as unknown deny; rejecting tool call requiring permission"
            ),
            None => {
                "permission denied by settings (fail-closed): failed to parse settings; rejecting tool call requiring permission".to_string()
            }
        },
    }
    };
    // fail-closed：任何放行／詢問效果都不得生效（FR-153-12/15）。
    // 唯一保留的互動出口：互動且 prompts==User → 逐次詢問（FR-153-16）。
    // 注意：Prompt 也必須鉗制——Manual 矩陣在 fail-closed 下會產生
    // 「per-call approval required」(Manual-mode Prompt); if not clamped, prompts=auto would auto-approve it.
    let prompt_fail_closed = || Decision::Prompt {
        reason: format!(
            "settings failed to parse (fail-closed){}: switching to per-call confirmation",
            fail_closed_source
                .map(|s| format!("（{s}）"))
                .unwrap_or_default()
        ),
    };
    let clamp = |d: Decision| -> Decision {
        match d {
            Decision::Allow | Decision::Prompt { .. } => {
                if fail_closed {
                    if prompts == PermissionPrompts::User && interactive {
                        prompt_fail_closed()
                    } else {
                        fail_closed_deny()
                    }
                } else {
                    d
                }
            }
            other => other,
        }
    };

    match rules {
        RuleDecision::Deny(rule) => Decision::Deny {
            reason: format!("permission denied by settings: {display} 命中 deny 規則 \"{rule}\""),
        },
        RuleDecision::Ask(rule) => {
            if matches!(mode, PermissionMode::DontAsk) {
                return Decision::Deny {
                    reason: format!(
                        "permission denied: 命中 ask 規則 \"{rule}\"（DontAsk 模式視為拒絕）"
                    ),
                };
            }
            if prompts == PermissionPrompts::User && interactive && !fail_closed {
                return Decision::Prompt {
                    reason: format!("命中 ask 規則 \"{rule}\""),
                };
            }
            if fail_closed && prompts == PermissionPrompts::User && interactive {
                // ask 也是一次「互動詢問」：fail-closed 下允許互動詢問本身
                return Decision::Prompt {
                    reason: format!(
                        "matched ask rule \"{rule}\" (settings parse failed, switching to confirmation)"
                    ),
                };
            }
            Decision::Deny {
                reason: format!(
                    "permission denied: matched ask rule \"{rule}\", non-interactive environment does not prompt, defaulting to denial"
                ),
            }
        }
        RuleDecision::Allow(_) => clamp(Decision::Allow),
        RuleDecision::Unmatched => {
            let d = match mode {
                PermissionMode::Manual => match class {
                    ToolClass::ReadOnly => Decision::Allow,
                    ToolClass::ReadOnlyOutsideWorkingDirs(path) => Decision::Prompt {
                        reason: format!(
                            "ommd requested permissions to read {}, but you haven't granted it yet.",
                            path.display()
                        ),
                    },
                    _ => Decision::Prompt {
                        reason: "Manual mode: per-call approval required".to_string(),
                    },
                },
                PermissionMode::Accept | PermissionMode::AcceptEdits => scope::accept_edits_decision(class),
                PermissionMode::Plan => match class {
                    ToolClass::ReadOnly => Decision::Allow,
                    ToolClass::ReadOnlyOutsideWorkingDirs(path) => Decision::Prompt {
                        reason: format!(
                            "Plan mode: read of {} outside working directory requires approval",
                            path.display()
                        ),
                    },
                    _ => Decision::Prompt {
                        reason: "Plan mode: write operations require approval before execution".to_string(),
                    },
                },
                PermissionMode::Auto => Decision::Allow,
                PermissionMode::DontAsk => Decision::Deny {
                    reason: "permission denied: DontAsk 模式未命中 allow 規則，預設拒絕".to_string(),
                },
                PermissionMode::BypassPermissions => Decision::Allow,
            };
            clamp(d)
        }
    }
}

#[cfg(test)]
mod tests;

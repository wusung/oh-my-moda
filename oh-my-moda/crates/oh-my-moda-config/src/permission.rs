//! 權限決策核心（SA-153 / REQ-153）。
//!
//! 除路徑分類（`classify_tool`：`scope`、`fs_command` 會讀檔案系統解析連結，後者另讀 PATH）外皆為純函式（NFR-153-05）：輸入 mode × rules × tool call（+ cwd 等參數），
//! 輸出決策，不做 I/O、不讀環境變數、不碰 stdin。測試可直接單元測試完整矩陣。
//!
//! 規則優先序（FR-153-04/07）：deny > ask > 唯讀的 Bash 命令（FR-304-15） > allow；未命中任何規則時依 mode 決定
//! （`decide` 的 `RuleDecision::Unmatched` 分支）。
//!
//! `fail_closed`（FR-153-12/15）：settings 解析失敗時設為 true。此時任何
//! 「放行／詢問效果」都被鉗制——非互動（或 prompts≠user）環境拒絕；互動且 `prompts == user`
//! 改為逐次詢問。

use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use crate::bash_words::split_words;
use crate::permission_rules::RuleDecision;
use crate::settings::{PermissionMode, PermissionPrompts};

pub mod auto_rules;
pub mod auto_scope;
pub mod bash_files;
pub mod fs_command;
mod hook_vote;
pub mod protected;
pub mod read_block;
pub mod readonly;
pub mod resolve;
pub mod scope;
mod sed;

pub use fs_command::fs_command_in_cwd;
pub use hook_vote::HookVote;

/// 工具呼叫的分類（供 acceptEdits 矩陣判斷）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolClass {
    /// Read/Glob/Grep 等唯讀工具（Manual 模式免提示；FR-153-05/OQ-3）
    ReadOnly,
    /// 確定只讀取工作目錄的 Bash 命令（D-172，見 `readonly`）；各模式都不詢問，也不送分類器
    ReadOnlyCommand,
    /// write/edit（檔案編輯），目標在工作目錄內或未帶路徑
    FileEdit,
    /// write/edit 目標在工作目錄外（D-066）；內含正規化後的絕對路徑
    FileEditOutsideWorkingDirs(PathBuf),
    /// Bash 中被辨識為「僅操作工作目錄內路徑」的 fs 指令（acceptEdits 放行範圍）
    FsCommandInCwd,
    /// Read/glob/grep 目標在工作目錄外（D-067）；內含正規化後的顯示路徑
    ReadOnlyOutsideWorkingDirs(PathBuf),
    /// write/edit/Bash fs 指令的目標無法解析（連結迴圈、無法讀取；D-134）；acceptEdits 直接拒絕
    UnresolvablePath(PathBuf),
    /// 寫入受保護路徑或刪除關鍵路徑（D-135）；allow 規則不能核准。`unresolvable` 同上一項
    Guarded { hit: protected::Hit, unresolvable: bool },
    /// 每次都要由使用者核准（D-095）；allow 規則、hook 與 bypassPermissions 都不能核准。內容是給人看的說明
    AlwaysAsk(String),
    /// 經符號連結寫到工作目錄外或受保護路徑；內含要求的路徑。只有 auto 模式使用（D-133，見 `auto_scope`）
    LinkEscape(PathBuf),
    /// 不能確定都在工作目錄內的檔案指令；allow 規則不能核准。只有 auto 模式使用（D-133）
    FsCommandOutside,
    /// 其他（需完整權限流程）
    Other,
}

/// 逐次決策結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// 直接放行。
    Allow,
    /// 唯讀的 Bash 命令：不詢問，auto 模式也不送分類器（D-172）。
    ReadOnlyAllow,
    /// PreToolUse hook 的 `allow` 放行：不詢問，auto 模式也不送分類器（D-196）。
    HookAllow,
    /// PreToolUse hook 的 `ask`：每個模式都要有人回答，沒有人能回答時由呼叫端拒絕（D-196）。
    HookAsk,
    /// 送權限分類器判定；只有 auto 模式會出現（D-133）。
    Classifier,
    /// 需要使用者互動確認；字串為提示內容（含命中原因）。
    Prompt { reason: String },
    /// 拒絕；字串為完整錯誤訊息（含原因，供 tool_result 回饋模型）。
    Deny { reason: String },
}

/// 將 Bash 命令字串斷詞。遇到管線／重導向／鏈接／命令替換等 shell 元字元時回傳 `None`
/// （呼叫端應視為「無法安全分類」，不得放行）。
///
/// 引號：單引號內原樣保留；雙引號內處理 `\"` 與 `\\`；未加引號的 `\x` 視為 `x`。
/// 只供 `safety_refusal` 比對拒絕清單；判斷能否放行一律用 `bash_words::split_words`（D-140）。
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

/// EnterPlanMode／ExitPlanMode（含 snake_case 登記名）：只切換 session 模式、不改檔案。
pub fn is_plan_mode_tool(tool_name: &str) -> bool {
    matches!(
        tool_name.to_ascii_lowercase().replace('_', "").as_str(),
        "enterplanmode" | "exitplanmode"
    )
}

/// 分類一次工具呼叫。`cwd`／`home` 由呼叫端提供；`requires_permission` 來自
/// 工具註冊實作的 `Tool::requires_permission`（預設 `true`，fail-safe）。
/// read/glob/grep 不論此屬性一律檢查目標路徑（D-067）；其他免權限工具歸為 ReadOnly
/// （Manual 模式不逐次詢問）；其餘依既有名稱／引數邏輯分類。
/// write/edit 與 Bash fs 指令依檔案系統解析符號連結後判斷是否在工作目錄內（D-066、D-134）。
pub fn classify_tool(
    tool_name: &str,
    args: &Value,
    cwd: &Path,
    home: Option<&Path>,
    requires_permission: bool,
) -> ToolClass {
    classify_tool_in(tool_name, args, cwd, home, requires_permission, &protected::Session::default())
}

/// 同上；`session` 提供受保護路徑的例外與額外保護的路徑（D-135）。
pub fn classify_tool_in(
    tool_name: &str,
    args: &Value,
    cwd: &Path,
    home: Option<&Path>,
    requires_permission: bool,
    session: &protected::Session,
) -> ToolClass {
    let class = classify_by_scope(tool_name, args, cwd, home, requires_permission);
    if class == ToolClass::ReadOnly {
        return class;
    }
    match protected::check(tool_name, args, cwd, home, session) {
        Some(hit) => ToolClass::Guarded { hit, unresolvable: matches!(class, ToolClass::UnresolvablePath(_)) },
        None => class,
    }
}

fn classify_by_scope(
    tool_name: &str,
    args: &Value,
    cwd: &Path,
    home: Option<&Path>,
    requires_permission: bool,
) -> ToolClass {
    // D-095：依工具屬性判斷是否需要權限。免權限工具（todowrite、read、subagent 家族…）
    // 在 Manual 模式下不逐次詢問；settings 的 deny／ask 規則由 decide() 優先評估，
    // 與此屬性無關（deny 一律擋）。
    // D-067：read／glob／grep 也是免權限工具，但仍受工作目錄範圍限制，須先判斷路徑。
    match tool_name {
        "read" | "glob" | "grep" => scope::classify_read(tool_name, args, cwd),
        _ if !requires_permission => ToolClass::ReadOnly,
        // FR-203-03／PM 2026-12-20：ExitPlanMode 本身即審批 UI，不走寫入權限閘（CC 不跳 y/n）。
        name if is_plan_mode_tool(name) => ToolClass::ReadOnly,
        "write" | "edit" | "NotebookEdit" => scope::classify_file_edit(tool_name, args, cwd),
        "bash" => match args.get("command").and_then(Value::as_str) {
            // D-140：以保留引號資訊的斷詞分類；看不懂的語法不自動放行
            Some(cmd) => match split_words(cmd) {
                Ok(words) => fs_command::classify_fs_command(&words, cwd, home),
                Err(_) => ToolClass::Other,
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
    deny_read_hit_allowing(command, deny_read, &[], cwd, home)
}

/// 同 [`deny_read_hit`]，但 `allow_read` 可重新開放（SA-340 裁決 6、8）。
/// 路徑命中的 denyRead 取最深者；`allow_read` 只有在比該 denyRead 更深（嚴格）且涵蓋路徑時才放行，
/// 同層或較淺的 allowRead 不蓋過 denyRead。
pub fn deny_read_hit_allowing(
    command: &str,
    deny_read: &[String],
    allow_read: &[String],
    cwd: &Path,
    home: Option<&Path>,
) -> Option<String> {
    let normalized = |list: &[String]| -> Vec<(String, PathBuf)> {
        list.iter()
            .filter(|s| !s.trim().is_empty())
            .map(|s| (s.trim().to_string(), normalize_path(s.trim(), cwd, home)))
            .collect()
    };
    let denies = normalized(deny_read);
    if denies.is_empty() {
        return None;
    }
    let allows: Vec<PathBuf> = normalized(allow_read).into_iter().map(|(_, p)| p).collect();
    for cand in path_candidates(command) {
        let p = normalize_path(&cand, cwd, home);
        let deepest = denies
            .iter()
            .filter(|(_, prefix)| path_within(&p, prefix))
            .max_by_key(|(_, prefix)| prefix.components().count());
        let Some((text, prefix)) = deepest else { continue };
        let depth = prefix.components().count();
        let reopened = allows.iter().any(|a| path_within(&p, a) && a.components().count() > depth);
        if !reopened {
            return Some(text.clone());
        }
    }
    None
}

/// 逐次決策主函式（FR-153-05 矩陣；純函式）。
///
/// 優先序：deny 規則 > ask 規則 > 受保護與關鍵路徑（D-135） > allow 規則 > mode 預設行為；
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
    decide_with_hook(mode, prompts, interactive, class, rules, HookVote::None, fail_closed, fail_closed_source, display)
}

/// 同 [`decide`]，另計入 PreToolUse hook 的決策（D-196；REQ-004 FR-004-07）。
///
/// 優先序：deny 規則 > ask 規則 > hook `ask` > 唯讀的 Bash 命令 > 受保護與關鍵路徑 > hook `allow` > allow 規則 > mode 預設行為。
#[allow(clippy::too_many_arguments)]
pub fn decide_with_hook(
    mode: PermissionMode,
    prompts: PermissionPrompts,
    interactive: bool,
    class: ToolClass,
    rules: &RuleDecision,
    hook: HookVote,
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
            Decision::Allow | Decision::ReadOnlyAllow | Decision::HookAllow | Decision::HookAsk | Decision::Classifier | Decision::Prompt { .. } => {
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
        // `dontAsk` 不詢問：hook 的 ask 不能讓「必須由人核准」的呼叫變成詢問（REQ-402 FR-402-05）。
        _ if hook == HookVote::Ask && !(mode == PermissionMode::DontAsk && matches!(class, ToolClass::AlwaysAsk(_))) => match clamp(Decision::HookAsk) {
            // fail-closed 也要詢問：同一次詢問，保留 hook 的理由
            Decision::Prompt { .. } => Decision::HookAsk,
            decision => decision,
        },
        _ if class == ToolClass::ReadOnlyCommand => clamp(Decision::ReadOnlyAllow),
        rule => clamp(match (protected::decision(mode, &class), rule) {
            (Some(guarded), _) => guarded,
            _ if hook.approves(mode, &class) => Decision::HookAllow,
            (None, RuleDecision::Allow(_)) if class == ToolClass::FsCommandOutside => Decision::Classifier,
            (None, RuleDecision::Allow(_)) => Decision::Allow,
            (None, _) => decide_unmatched(mode, class),
        }),
    }
}

/// `decide` 的 `RuleDecision::Unmatched` 分支：規則未命中時依 mode × class 決定。
/// 純函式，供 `decide` 呼叫；fail-closed 鉗制由呼叫端的 `clamp` 處理。
fn decide_unmatched(mode: PermissionMode, class: ToolClass) -> Decision {
    match mode {
        PermissionMode::Manual => match class {
            ToolClass::ReadOnly => Decision::Allow,
            ToolClass::ReadOnlyOutsideWorkingDirs(path) => Decision::Prompt {
                reason: format!(
                    "ommd requested permissions to read from {}, but you haven't granted it yet.",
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
        PermissionMode::Auto => auto_scope::unmatched(&class),
        // 只拒絕其他模式會詢問的呼叫；免權限的照常執行（D-095，對標 Claude Code）
        PermissionMode::DontAsk if class == ToolClass::ReadOnly => Decision::Allow,
        PermissionMode::DontAsk => Decision::Deny {
            reason: "permission denied: DontAsk 模式未命中 allow 規則，預設拒絕".to_string(),
        },
        PermissionMode::BypassPermissions => Decision::Allow,
    }
}

#[cfg(all(test, unix))]
mod symlink_tests;
#[cfg(test)]
mod allow_read_tests;
#[cfg(test)]
mod tests;

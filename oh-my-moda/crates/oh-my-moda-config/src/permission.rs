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

/// 工具呼叫的分類（供 acceptEdits 矩陣判斷）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolClass {
    /// Read/Glob/Grep 等唯讀工具（Manual 模式免提示；FR-153-05/OQ-3）
    ReadOnly,
    /// write/edit（檔案編輯）
    FileEdit,
    /// Bash 中被辨識為「僅操作工作目錄內路徑」的 fs 指令（acceptEdits 放行範圍）
    FsCommandInCwd,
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
fn lexical_normalize(path: &Path) -> PathBuf {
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

/// 分類一次工具呼叫。`cwd`／`home` 由呼叫端提供（保持純函式）。
pub fn classify_tool(tool_name: &str, args: &Value, cwd: &Path, home: Option<&Path>) -> ToolClass {
    match tool_name {
        "read" | "glob" | "grep" => ToolClass::ReadOnly,
        "write" | "edit" => ToolClass::FileEdit,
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
                    _ => Decision::Prompt {
                        reason: "Manual mode: per-call approval required".to_string(),
                    },
                },
                PermissionMode::Accept | PermissionMode::AcceptEdits => match class {
                    ToolClass::ReadOnly | ToolClass::FileEdit | ToolClass::FsCommandInCwd => {
                        Decision::Allow
                    }
                    ToolClass::Other => Decision::Prompt {
                        reason: "AcceptEdits mode only automatically allows read-only tools, file editing, and fs commands within working directory".to_string(),
                    },
                },
                PermissionMode::Plan => match class {
                    ToolClass::ReadOnly => Decision::Allow,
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
mod tests {
    use super::*;
    use crate::permission_rules::RuleDecision;
    use serde_json::json;

    fn cwd() -> PathBuf {
        PathBuf::from("/work/proj")
    }
    fn home() -> PathBuf {
        PathBuf::from("/home/tester")
    }

    // ---- tokenize_bash ----

    #[test]
    fn tokenize_simple_command() {
        assert_eq!(
            tokenize_bash("git stash").as_deref(),
            Some(&["git".to_string(), "stash".to_string()][..])
        );
    }

    #[test]
    fn tokenize_quoted_argument_with_spaces() {
        assert_eq!(
            tokenize_bash("git commit -m \"fix: a b\"").as_deref(),
            Some(
                &[
                    "git".to_string(),
                    "commit".to_string(),
                    "-m".to_string(),
                    "fix: a b".to_string()
                ][..]
            )
        );
    }

    #[test]
    fn tokenize_rejects_shell_metacharacters() {
        for cmd in [
            "cd x && git stash",
            "git stash; rm -rf /",
            "git stash | tee out",
            "cat < in > out",
            "echo `id`",
            "echo $(id)",
            "echo ${HOME}",
            "(subshell)",
            "line1\nline2",
        ] {
            assert!(tokenize_bash(cmd).is_none(), "should reject: {cmd}");
        }
    }

    #[test]
    fn tokenize_rejects_unclosed_quote() {
        assert!(tokenize_bash("echo \"unterminated").is_none());
    }

    // ---- fs_command_in_cwd ----

    fn toks(cmd: &str) -> Vec<String> {
        tokenize_bash(cmd).expect("test command must tokenize")
    }

    #[test]
    fn fs_command_accepts_simple_in_cwd() {
        assert!(fs_command_in_cwd(
            &toks("mkdir -p newdir"),
            &cwd(),
            Some(&home())
        ));
        assert!(fs_command_in_cwd(
            &toks("touch a b c"),
            &cwd(),
            Some(&home())
        ));
        assert!(fs_command_in_cwd(
            &toks("rm -rf build"),
            &cwd(),
            Some(&home())
        ));
        assert!(fs_command_in_cwd(
            &toks("mv old new"),
            &cwd(),
            Some(&home())
        ));
        assert!(fs_command_in_cwd(&toks("cp a b"), &cwd(), Some(&home())));
        assert!(fs_command_in_cwd(
            &toks("ln -s target link"),
            &cwd(),
            Some(&home())
        ));
        assert!(fs_command_in_cwd(
            &toks("rmdir emptydir"),
            &cwd(),
            Some(&home())
        ));
        assert!(fs_command_in_cwd(
            &toks("sed -i s/a/b/ file.txt"),
            &cwd(),
            Some(&home())
        ));
    }

    #[test]
    fn fs_command_rejects_paths_outside_cwd() {
        assert!(!fs_command_in_cwd(
            &toks("rm /etc/passwd"),
            &cwd(),
            Some(&home())
        ));
        assert!(!fs_command_in_cwd(
            &toks("touch /tmp/evil"),
            &cwd(),
            Some(&home())
        ));
        assert!(!fs_command_in_cwd(
            &toks("mkdir ~/outside"),
            &cwd(),
            Some(&home())
        ));
        assert!(!fs_command_in_cwd(
            &toks("rm ../escape"),
            &cwd(),
            Some(&home())
        ));
        assert!(!fs_command_in_cwd(
            &toks("cp /etc/passwd ./copy"),
            &cwd(),
            Some(&home())
        ));
        // cp 目的地逃逸
        assert!(!fs_command_in_cwd(
            &toks("cp a ../../outside"),
            &cwd(),
            Some(&home())
        ));
    }

    #[test]
    fn fs_command_accepts_absolute_paths_inside_cwd() {
        assert!(fs_command_in_cwd(
            &toks("touch /work/proj/sub/file.txt"),
            &cwd(),
            Some(&home())
        ));
        assert!(fs_command_in_cwd(
            &toks("rm /work/proj/./a"),
            &cwd(),
            Some(&home())
        ));
    }

    #[test]
    fn fs_command_rejects_sed_write_out_of_tree() {
        assert!(!fs_command_in_cwd(
            &toks("sed -i s/a/b/w /etc/cron.d/x file.txt"),
            &cwd(),
            Some(&home())
        ));
        assert!(!fs_command_in_cwd(
            &toks("sed -i 's/a/b/w/abs/path' file.txt"),
            &cwd(),
            Some(&home())
        ));
    }

    #[test]
    fn fs_command_respects_target_directory_flag() {
        assert!(fs_command_in_cwd(
            &toks("mv -t /work/proj/dest a b"),
            &cwd(),
            Some(&home())
        ));
        assert!(!fs_command_in_cwd(
            &toks("mv -t /etc a"),
            &cwd(),
            Some(&home())
        ));
        assert!(!fs_command_in_cwd(
            &toks("cp --target-directory=/etc a"),
            &cwd(),
            Some(&home())
        ));
        assert!(!fs_command_in_cwd(
            &toks("cp -t/etc a"),
            &cwd(),
            Some(&home())
        ));
    }

    #[test]
    fn fs_command_rejects_non_fs_commands() {
        assert!(!fs_command_in_cwd(
            &toks("git stash"),
            &cwd(),
            Some(&home())
        ));
        assert!(!fs_command_in_cwd(
            &toks("curl http://127.0.0.1"),
            &cwd(),
            Some(&home())
        ));
        // 環境變數前綴不是 FS 指令
        assert!(!fs_command_in_cwd(
            &toks("FOO=bar mkdir x"),
            &cwd(),
            Some(&home())
        ));
    }

    #[test]
    fn classify_bash_complex_command_is_other() {
        let args = json!({"command": "cd x && mkdir y"});
        assert_eq!(
            classify_tool("bash", &args, &cwd(), Some(&home())),
            ToolClass::Other
        );
        let args = json!({"command": "mkdir -p y"});
        assert_eq!(
            classify_tool("bash", &args, &cwd(), Some(&home())),
            ToolClass::FsCommandInCwd
        );
        let args = json!({"command": "ls"});
        assert_eq!(
            classify_tool("bash", &args, &cwd(), Some(&home())),
            ToolClass::Other
        );
    }

    #[test]
    fn classify_tool_mapping() {
        let args = json!({});
        assert_eq!(
            classify_tool("read", &args, &cwd(), Some(&home())),
            ToolClass::ReadOnly
        );
        assert_eq!(
            classify_tool("glob", &args, &cwd(), Some(&home())),
            ToolClass::ReadOnly
        );
        assert_eq!(
            classify_tool("grep", &args, &cwd(), Some(&home())),
            ToolClass::ReadOnly
        );
        assert_eq!(
            classify_tool("write", &args, &cwd(), Some(&home())),
            ToolClass::FileEdit
        );
        assert_eq!(
            classify_tool("edit", &args, &cwd(), Some(&home())),
            ToolClass::FileEdit
        );
        assert_eq!(
            classify_tool("unknown_tool", &args, &cwd(), Some(&home())),
            ToolClass::Other
        );
        // 缺少 command 參數 → 無法分類為 fs 指令
        assert_eq!(
            classify_tool("bash", &args, &cwd(), Some(&home())),
            ToolClass::Other
        );
    }

    // ---- deny_read_hit ----

    #[test]
    fn deny_read_hit_matches_absolute_and_home_prefix() {
        let deny = vec!["~/.ssh".to_string(), "/etc/secrets".to_string()];
        assert_eq!(
            deny_read_hit("cat /home/tester/.ssh/id_rsa", &deny, &cwd(), Some(&home())),
            Some("~/.ssh".to_string())
        );
        assert_eq!(
            deny_read_hit("cat /etc/secrets/prod.env", &deny, &cwd(), Some(&home())),
            Some("/etc/secrets".to_string())
        );
    }

    #[test]
    fn deny_read_hit_miss_and_empty() {
        let deny = vec!["~/.ssh".to_string()];
        assert_eq!(deny_read_hit("ls /tmp", &deny, &cwd(), Some(&home())), None);
        assert_eq!(
            deny_read_hit("cat relative/path.txt", &deny, &cwd(), Some(&home())),
            None
        );
        assert_eq!(
            deny_read_hit("cat /home/tester/.ssh/id_rsa", &[], &cwd(), Some(&home())),
            None
        );
        // 前綴比對須以元件為界：/home/tester/.ssh2 不命中 ~/.ssh
        assert_eq!(
            deny_read_hit(
                "cat /home/tester/.ssh2/known_hosts",
                &deny,
                &cwd(),
                Some(&home())
            ),
            None
        );
    }

    #[test]
    fn deny_read_hit_normalizes_dotdot() {
        let deny = vec!["/etc/secrets".to_string()];
        assert_eq!(
            deny_read_hit(
                "cat /etc/secrets/../secrets/key",
                &deny,
                &cwd(),
                Some(&home())
            ),
            Some("/etc/secrets".to_string())
        );
    }

    // ---- decide()：矩陣（NFR-153-05 純函式） ----

    fn unmatched() -> RuleDecision {
        RuleDecision::Unmatched
    }

    fn allow() -> RuleDecision {
        RuleDecision::Allow("Bash(cargo *)".to_string())
    }

    fn ask() -> RuleDecision {
        RuleDecision::Ask("Bash(git push *)".to_string())
    }

    fn deny() -> RuleDecision {
        RuleDecision::Deny("Bash(rm -rf *)".to_string())
    }

    #[test]
    fn decide_manual_mode() {
        use PermissionMode::Manual;
        let p = PermissionPrompts::User;
        // 唯讀免提示
        assert_eq!(
            decide(
                Manual,
                p,
                true,
                ToolClass::ReadOnly,
                &unmatched(),
                false,
                None,
                "Read(x)"
            ),
            Decision::Allow
        );
        // 寫入類 → 提示
        assert!(matches!(
            decide(
                Manual,
                p,
                true,
                ToolClass::FileEdit,
                &unmatched(),
                false,
                None,
                "Write(x)"
            ),
            Decision::Prompt { .. }
        ));
        assert!(matches!(
            decide(
                Manual,
                p,
                true,
                ToolClass::Other,
                &unmatched(),
                false,
                None,
                "Bash(ls)"
            ),
            Decision::Prompt { .. }
        ));
    }

    #[test]
    fn decide_accept_edits_mode() {
        use PermissionMode::AcceptEdits;
        let p = PermissionPrompts::User;
        assert_eq!(
            decide(
                AcceptEdits,
                p,
                true,
                ToolClass::ReadOnly,
                &unmatched(),
                false,
                None,
                "Read(x)"
            ),
            Decision::Allow
        );
        assert_eq!(
            decide(
                AcceptEdits,
                p,
                true,
                ToolClass::FileEdit,
                &unmatched(),
                false,
                None,
                "Write(x)"
            ),
            Decision::Allow
        );
        assert_eq!(
            decide(
                AcceptEdits,
                p,
                true,
                ToolClass::FsCommandInCwd,
                &unmatched(),
                false,
                None,
                "Bash(mkdir x)"
            ),
            Decision::Allow
        );
        assert!(matches!(
            decide(
                AcceptEdits,
                p,
                true,
                ToolClass::Other,
                &unmatched(),
                false,
                None,
                "Bash(curl x)"
            ),
            Decision::Prompt { .. }
        ));
    }

    #[test]
    fn decide_plan_mode() {
        use PermissionMode::Plan;
        let p = PermissionPrompts::User;
        assert_eq!(
            decide(
                Plan,
                p,
                true,
                ToolClass::ReadOnly,
                &unmatched(),
                false,
                None,
                "Read(x)"
            ),
            Decision::Allow
        );
        assert!(matches!(
            decide(
                Plan,
                p,
                true,
                ToolClass::FileEdit,
                &unmatched(),
                false,
                None,
                "Write(x)"
            ),
            Decision::Prompt { .. }
        ));
    }

    #[test]
    fn decide_auto_mode_allows_everything_without_classifier() {
        use PermissionMode::Auto;
        let p = PermissionPrompts::User;
        assert_eq!(
            decide(
                Auto,
                p,
                true,
                ToolClass::Other,
                &unmatched(),
                false,
                None,
                "Bash(curl x)"
            ),
            Decision::Allow
        );
        assert_eq!(
            decide(
                Auto,
                p,
                true,
                ToolClass::FileEdit,
                &unmatched(),
                false,
                None,
                "Write(x)"
            ),
            Decision::Allow
        );
    }

    #[test]
    fn decide_bypass_permissions_allows_but_deny_still_wins() {
        use PermissionMode::BypassPermissions;
        let p = PermissionPrompts::User;
        assert_eq!(
            decide(
                BypassPermissions,
                p,
                true,
                ToolClass::Other,
                &unmatched(),
                false,
                None,
                "Bash(rm -rf /)"
            ),
            Decision::Allow
        );
        // FR-153-05：deny 在 BypassPermissions 下仍生效
        match decide(
            BypassPermissions,
            p,
            true,
            ToolClass::Other,
            &deny(),
            false,
            None,
            "Bash(rm -rf /)",
        ) {
            Decision::Deny { reason } => {
                assert!(reason.contains("denied by settings"));
                assert!(reason.contains("Bash(rm -rf *)"));
            }
            other => panic!("BypassPermissions + deny 規則必須拒絕，實際: {other:?}"),
        }
    }

    #[test]
    fn decide_dont_ask_mode() {
        use PermissionMode::DontAsk;
        let p = PermissionPrompts::User;
        // 未命中 allow → 拒絕
        assert!(matches!(
            decide(
                DontAsk,
                p,
                true,
                ToolClass::ReadOnly,
                &unmatched(),
                false,
                None,
                "Read(x)"
            ),
            Decision::Deny { .. }
        ));
        // allow 命中 → 放行
        assert_eq!(
            decide(
                DontAsk,
                p,
                true,
                ToolClass::Other,
                &allow(),
                false,
                None,
                "Bash(cargo build)"
            ),
            Decision::Allow
        );
        // ask 命中 → 拒絕
        assert!(matches!(
            decide(
                DontAsk,
                p,
                true,
                ToolClass::Other,
                &ask(),
                false,
                None,
                "Bash(git push origin main)"
            ),
            Decision::Deny { .. }
        ));
        // deny 命中 → 拒絕
        assert!(matches!(
            decide(
                DontAsk,
                p,
                true,
                ToolClass::Other,
                &deny(),
                false,
                None,
                "Bash(rm -rf /)"
            ),
            Decision::Deny { .. }
        ));
    }

    #[test]
    fn decide_ask_rule_hits_interactive_prompts_otherwise_denies() {
        use PermissionMode::Manual;
        // 互動 + User → Prompt
        assert!(matches!(
            decide(
                Manual,
                PermissionPrompts::User,
                true,
                ToolClass::Other,
                &ask(),
                false,
                None,
                "Bash(git push *)"
            ),
            Decision::Prompt { .. }
        ));
        // 非互動 → 拒絕
        assert!(matches!(
            decide(
                Manual,
                PermissionPrompts::User,
                false,
                ToolClass::Other,
                &ask(),
                false,
                None,
                "Bash(git push *)"
            ),
            Decision::Deny { .. }
        ));
        // prompts=auto（非互動語意）→ 拒絕（ask 不自動放行）
        assert!(matches!(
            decide(
                Manual,
                PermissionPrompts::Auto,
                false,
                ToolClass::Other,
                &ask(),
                false,
                None,
                "Bash(git push *)"
            ),
            Decision::Deny { .. }
        ));
    }

    #[test]
    fn decide_deny_beats_allow_and_ask() {
        use PermissionMode::Auto;
        // deny 命中時無論 mode 為何都拒絕（此測的是 decide 收到 Deny 決策時的行為）
        match decide(
            Auto,
            PermissionPrompts::User,
            true,
            ToolClass::FileEdit,
            &deny(),
            false,
            None,
            "Write(x)",
        ) {
            Decision::Deny { reason } => assert!(reason.contains("denied by settings")),
            other => panic!("deny 必須優先，實際: {other:?}"),
        }
    }

    #[test]
    fn decide_fail_closed_clamps_allow_to_deny_noninteractive() {
        use PermissionMode::BypassPermissions;
        // 非互動 + fail_closed：即使 allow 命中也不得放行
        match decide(
            BypassPermissions,
            PermissionPrompts::User,
            false,
            ToolClass::Other,
            &allow(),
            true,
            Some("/x/settings.json"),
            "Bash(cargo build)",
        ) {
            Decision::Deny { reason } => assert!(reason.contains("fail-closed")),
            other => panic!("fail-closed 非互動必須拒絕，實際: {other:?}"),
        }
        // fail_closed + Auto 未命中 → 拒絕（原本會 Allow）
        assert!(matches!(
            decide(
                PermissionMode::Auto,
                PermissionPrompts::User,
                false,
                ToolClass::Other,
                &unmatched(),
                true,
                Some("/x"),
                "Bash(ls)"
            ),
            Decision::Deny { .. }
        ));
    }

    #[test]
    fn decide_fail_closed_prompt_from_manual_matrix_is_clamped() {
        // SA-153 迴歸：fail-closed 下 Manual 矩陣產生的 Prompt 不得穿透到
        // prompt_permission 的 auto 路徑（否則 --permission-prompts auto 會被自動放行）。
        use PermissionMode::Manual;
        // 非互動 + Auto 提示：必須拒絕，不得放行
        match decide(
            Manual,
            PermissionPrompts::Auto,
            false,
            ToolClass::Other,
            &unmatched(),
            true,
            Some("/x"),
            "Bash(touch x)",
        ) {
            Decision::Deny { reason } => assert!(reason.contains("fail-closed")),
            other => panic!("fail-closed + prompts=auto 非互動必須拒絕，實際: {other:?}"),
        }
        // 非互動 + Deny 提示：拒絕
        assert!(matches!(
            decide(
                Manual,
                PermissionPrompts::Deny,
                false,
                ToolClass::Other,
                &unmatched(),
                true,
                Some("/x"),
                "Bash(touch x)"
            ),
            Decision::Deny { .. }
        ));
        // 互動 + prompts=User：仍可逐次詢問（FR-153-16）
        assert!(matches!(
            decide(
                Manual,
                PermissionPrompts::User,
                true,
                ToolClass::Other,
                &unmatched(),
                true,
                Some("/x"),
                "Bash(touch x)"
            ),
            Decision::Prompt { .. }
        ));
        // 互動 + prompts=Auto：無人工確認，必須拒絕
        assert!(matches!(
            decide(
                Manual,
                PermissionPrompts::Auto,
                true,
                ToolClass::Other,
                &unmatched(),
                true,
                Some("/x"),
                "Bash(touch x)"
            ),
            Decision::Deny { .. }
        ));
        // Plan 矩陣的 Prompt 同樣受鉗制
        use PermissionMode::Plan;
        assert!(matches!(
            decide(
                Plan,
                PermissionPrompts::Auto,
                false,
                ToolClass::FileEdit,
                &unmatched(),
                true,
                Some("/x"),
                "Write(x)"
            ),
            Decision::Deny { .. }
        ));
    }

    #[test]
    fn decide_manual_mode_allow_rule_allows_without_prompt() {
        // AC-153-09：allow 命中且無 deny/ask → 不提示直接放行（互動模式亦然）
        use PermissionMode::Manual;
        assert_eq!(
            decide(
                Manual,
                PermissionPrompts::User,
                true,
                ToolClass::Other,
                &allow(),
                false,
                None,
                "Bash(cargo *)"
            ),
            Decision::Allow
        );
        // DontAsk + allow → 放行
        assert_eq!(
            decide(
                PermissionMode::DontAsk,
                PermissionPrompts::User,
                true,
                ToolClass::Other,
                &allow(),
                false,
                None,
                "Bash(cargo *)"
            ),
            Decision::Allow
        );
        // allow 不得覆蓋 ask（deny > ask > allow）
        // （此處 allow 與 ask 不同時命中時由 evaluate_rules 保證；此測驗證 decide 對 allow 的放行不搶 ask 的位置）
        assert!(matches!(
            decide(
                Manual,
                PermissionPrompts::User,
                true,
                ToolClass::Other,
                &ask(),
                false,
                None,
                "Bash(git push *)"
            ),
            Decision::Prompt { .. }
        ));
    }

    #[test]
    fn decide_fail_closed_interactive_falls_back_to_prompt() {
        use PermissionMode::Auto;
        // 互動 + prompts=User + fail_closed：Allow 被鉗制為逐次詢問（而非直接放行）
        match decide(
            Auto,
            PermissionPrompts::User,
            true,
            ToolClass::Other,
            &unmatched(),
            true,
            Some("/x"),
            "Bash(ls)",
        ) {
            Decision::Prompt { reason } => assert!(reason.contains("fail-closed")),
            other => panic!("fail-closed 互動應退回逐次詢問，實際: {other:?}"),
        }
        // allow 命中同樣被鉗制
        match decide(
            Auto,
            PermissionPrompts::User,
            true,
            ToolClass::Other,
            &allow(),
            true,
            Some("/x"),
            "Bash(cargo build)",
        ) {
            Decision::Prompt { .. } => {}
            other => panic!("fail-closed 互動 + allow 命中應改為逐次詢問，實際: {other:?}"),
        }
    }

    #[test]
    fn decide_deny_message_contains_rule_and_phrase() {
        // AC-153-10：拒絕訊息須含「denied by settings」與規則原文
        match decide(
            PermissionMode::Manual,
            PermissionPrompts::User,
            true,
            ToolClass::Other,
            &deny(),
            false,
            None,
            "Bash(rm -rf /)",
        ) {
            Decision::Deny { reason } => {
                assert!(reason.contains("denied by settings"));
                assert!(reason.contains("Bash(rm -rf *)"));
            }
            other => panic!("expected Deny, got {other:?}"),
        }
    }

    #[test]
    fn path_within_component_boundary() {
        let cwd = cwd();
        assert!(path_within(Path::new("/work/proj/sub/file"), &cwd));
        assert!(path_within(&cwd, &cwd));
        assert!(!path_within(Path::new("/work/project2/file"), &cwd));
        assert!(!path_within(Path::new("/work"), &cwd));
    }

    #[test]
    fn normalize_path_expands_home_and_dotdot() {
        let home = home();
        assert_eq!(
            normalize_path("~/x", &cwd(), Some(&home)),
            PathBuf::from("/home/tester/x")
        );
        assert_eq!(
            normalize_path("a/../b", &cwd(), Some(&home)),
            PathBuf::from("/work/proj/b")
        );
        assert_eq!(
            normalize_path("/abs/./path", &cwd(), Some(&home)),
            PathBuf::from("/abs/path")
        );
    }
}

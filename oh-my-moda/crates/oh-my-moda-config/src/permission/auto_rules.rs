//! `auto` 模式下 allow 規則是否生效（REQ-289 FR-289-05 b，依 Claude Code 2.1.355 實測歸納）。
//!
//! 過寬的規則（例如 `Bash(python3 *)`）視為不存在，呼叫改由後面的順序判定。
//! 只看規則文字，不看實際命令；無法判斷時回 `false`，結果是送分類器，不會放行。
//!
//! 不生效的規則要在比對之前移除，不能等比對後才檢查命中的那一條：複合命令會用到多條規則，
//! 判定結果只帶其中一條；同一個命令也可能同時符合過寬與範圍明確的規則。

use crate::permission_rules::parse_rule_parts;
use crate::settings::Settings;
use crate::tool_names;

/// 名單 A：直譯器與 shell。
const INTERPRETERS: &[&str] = &[
    "python", "pypy", "node", "ruby", "perl", "php", "lua", "sh", "bash", "zsh", "fish", "dash", "ksh", "tsx", "awk",
    "osascript", "powershell", "pwsh", "cmd",
];
/// 名單 B：執行其他指令的指令。
const RUNNERS: &[&str] = &[
    "npm run", "npm run-script", "npm exec", "npm x", "npm create", "npm init", "npx", "pnpm run", "pnpm exec", "pnpm dlx",
    "pnpm create", "yarn run", "yarn exec", "yarn dlx", "yarn create", "bun", "bun run", "bun x", "bunx", "deno", "deno run",
    "ssh", "tmux", "parallel", "wsl",
];
/// 名單 C：含萬用字元就不生效。
const NEVER: &[&str] = &["eval", "exec", "source", ".", "su", "watch", "setsid"];
const WRAPPERS: &[&str] =
    &["timeout", "time", "nice", "nohup", "stdbuf", "command", "builtin", "env", "sudo", "doas", "xargs"];
/// 系統執行檔目錄：其下只寫一部分名稱的規則不生效。
const SYSTEM_BINS: &[&str] = &["/usr/bin/", "/bin/", "/usr/sbin/", "/sbin/", "/usr/local/bin/"];

/// 第一個萬用字元之前的固定文字。
struct Fixed<'a> {
    words: &'a [&'a str],
    /// 最後一個詞還沒寫完（萬用字元緊接在後）。
    partial: bool,
}

/// 去掉不生效的 allow 規則後的設定；沒有這種規則時回 `None`（直接用原設定）。
pub fn without_broad_rules(settings: &Settings) -> Option<Settings> {
    if settings.permissions.allow.iter().all(|rule| is_effective(rule)) {
        return None;
    }
    let mut copy = settings.clone();
    copy.permissions.allow.retain(|rule| is_effective(rule));
    Some(copy)
}

/// 啟動子代理的工具與 `Monitor` 的 allow 規則一律不生效；其他工具只有 Bash 需要看內容。
fn is_effective(rule: &str) -> bool {
    let Some((tool, pattern)) = parse_rule_parts(rule) else { return true }; // 無法解析的規則本來就不會命中
    if ["agent", "create_subagent", "monitor"].iter().any(|name| tool_names::matches(&tool, name)) {
        return false;
    }
    !tool_names::matches(&tool, "bash") || bash_rule_is_effective(pattern.as_deref())
}

/// Bash 規則的內容（括號內的文字；`None` 為整個工具）在 `auto` 模式是否生效。
fn bash_rule_is_effective(pattern: Option<&str>) -> bool {
    let Some(pattern) = pattern.map(str::trim).filter(|p| !p.is_empty()) else { return false };
    // `npm:*` 等同 `npm *`；`npm run b:*` 的 `b` 仍算沒寫完。
    let (text, colon) = pattern.strip_suffix(":*").map_or((pattern, false), |base| (base, true));
    let fixed = match (text.find('*'), colon) {
        (Some(at), _) => &text[..at],
        (None, true) => text,
        (None, false) => return true,
    };
    let compound = |c: char| matches!(c, ';' | '|' | '&' | '`' | '\n');
    if fixed.trim().is_empty() || fixed.contains(compound) || fixed.contains("$(") {
        return false;
    }
    let plain = fixed.replace(['"', '\'', '\\'], "");
    let words: Vec<&str> = plain.split_whitespace().collect();
    let whole_colon = colon && !text.contains('*') && words.len() == 1;
    let partial = !whole_colon && !plain.ends_with(char::is_whitespace);
    skip_wrappers(&words, partial).is_some_and(|words| command_is_effective(&Fixed { words, partial }))
}

/// 去掉環境變數設定與 wrapper；沒有剩下指令，或 wrapper 後先出現選項時回 `None`。
fn skip_wrappers<'a>(mut words: &'a [&'a str], partial: bool) -> Option<&'a [&'a str]> {
    loop {
        let (first, rest) = words.split_first()?;
        let last_partial = partial && rest.is_empty();
        if is_assignment(first) {
            words = rest;
        } else if !last_partial && WRAPPERS.contains(&base_name(first)) {
            if rest.first().is_some_and(|w| w.starts_with('-')) {
                return None;
            }
            words = if base_name(first) == "timeout" { rest.get(1..)? } else { rest };
        } else {
            return Some(words);
        }
    }
}

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    })
}

fn base_name(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

/// 指令的檔名，去掉結尾的版號（`/usr/bin/python3.12` → `python`）。
fn program(word: &str) -> &str {
    let name = base_name(word);
    let bare = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    if bare.is_empty() { name } else { bare }
}

fn command_is_effective(fixed: &Fixed) -> bool {
    let Some((&first, args)) = fixed.words.split_first() else { return false };
    if first.contains('$') {
        return false;
    }
    if fixed.partial && args.is_empty() {
        return partial_program_is_effective(first);
    }
    let name = program(first);
    if NEVER.contains(&name) {
        return false;
    }
    if INTERPRETERS.contains(&name) {
        return script_is_named(args, fixed.partial);
    }
    if let Some((&sub, rest)) = args.split_first() {
        let full = format!("{name} {sub}");
        if fixed.partial && rest.is_empty() {
            // `npm r*` 可能是 `npm run`。
            if RUNNERS.iter().any(|r| r.starts_with(&full)) {
                return false;
            }
        } else if RUNNERS.contains(&full.as_str()) {
            return target_is_named(rest, fixed.partial);
        }
    }
    !RUNNERS.contains(&name) || target_is_named(args, fixed.partial)
}

/// 執行檔本身只寫了一部分（`p*`、`./scripts/*`、`/usr/bin/gi*`）。
fn partial_program_is_effective(word: &str) -> bool {
    let absolute = word.starts_with(['/', '~']);
    if word.contains('/') && !absolute {
        return true;
    }
    if absolute && (word.ends_with('/') || SYSTEM_BINS.iter().any(|dir| word.starts_with(dir))) {
        return false;
    }
    let (written, name) = (base_name(word), program(word));
    let listed = |matches: &dyn Fn(&str) -> bool| {
        [INTERPRETERS, RUNNERS, NEVER, WRAPPERS].iter().any(|list| list.iter().any(|entry| matches(entry)))
    };
    // 其他絕對路徑下只寫 1 個字元的名稱在 CC 仍生效（F 段 `/tmp/<目錄>/bin/f*`）
    let prefix = !(absolute && written.chars().count() == 1);
    !listed(&|entry| entry == name || (prefix && entry.starts_with(written)))
}

/// 直譯器後面已寫明要執行哪個腳本。
fn script_is_named(args: &[&str], partial: bool) -> bool {
    let Some((&script, rest)) = args.split_first() else { return false };
    if script.starts_with('-') || script.contains('$') {
        return false;
    }
    if !partial || !rest.is_empty() {
        return true;
    }
    if script.ends_with('/') {
        return !script.starts_with(['/', '~']);
    }
    base_name(script).rsplit_once('.').is_some_and(|(stem, extension)| !stem.is_empty() && extension.len() >= 2)
}

/// 執行類指令後面已寫明要執行什麼；只寫 1 個字元不算。
fn target_is_named(args: &[&str], partial: bool) -> bool {
    let Some((&target, rest)) = args.split_first() else { return false };
    !target.starts_with('-') && !target.contains('$') && (!partial || !rest.is_empty() || target.chars().count() >= 2)
}

#[cfg(test)]
mod tests;

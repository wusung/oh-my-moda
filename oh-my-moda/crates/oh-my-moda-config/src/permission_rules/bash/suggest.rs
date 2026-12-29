//! 「不再詢問」的 Bash 規則產生（REQ-316 FR-316-13，SA-355 B2b）。
//!
//! 命令用本模組的解析器切段（[`super::segment::readings`]），每段產生一條候選規則；
//! 再由呼叫端提供的效果檢查（同一份同步判定）逐條拿掉不需要的規則（唯讀子命令、工作目錄內的 `cd`）。
//! 看不懂、會寫入檔案、含變數或命令替換、無法確定的寫法一律不提供（回 `None`）。

use std::path::{Path, PathBuf};

use super::segment::{assignment, base_name, readings, text_from};
use crate::bash_script::{Item, Reading, ShellKind, Simple, Token};
use crate::path_rules::normalize;

#[cfg(test)]
mod tests;

/// 一次最多存的規則數（含 Read 規則）；超過就不提供（FR-316-13）。
pub const MAX_RULES: usize = 5;

/// 候選規則超過這個數量時不做效果檢查（成本上限；正常命令遠低於此）。
const MAX_CANDIDATES: usize = 20;

/// 依 shell 規則的程式：不能存 `程式 *`（會放行任意參數或任意程式），只能存完整命令（FR-316-13 表）。
const FULL: [&str; 18] = [
    "bash", "builtin", "chroot", "command", "dash", "doas", "env", "ionice", "nice", "nohup", "sh", "stdbuf", "strace", "su", "sudo", "time", "timeout", "xargs",
];

/// 不提供任何規則的程式：會執行或改變 shell 本身的命令。
const REFUSED: [&str; 6] = [".", "eval", "exec", "source", "trap", "watch"];

/// 第一個引數之後還要多取一個子命令的程式（`docker compose up`、`kubectl get pods`）。
const TWO_WORDS: [&str; 2] = ["docker", "kubectl"];

/// 會寫入檔案的程式（不提供）。`sed` 只有帶 `-i` 才寫入，另行判斷；`FS_COMMANDS` 來自 fs 指令判定。
const WRITERS: [&str; 7] = ["chmod", "chown", "dd", "install", "tee", "truncate", "ln"];

/// 命令的規則，經效果檢查後只留必要的一條：`allows` 回 `true` 表示這組規則加入後放行原命令。
///
/// 回 `None`：不提供「不再詢問」（無法解析、會寫入、含變數或替換、超過 5 條、規則不放行原命令）。
pub fn suggest(command: &str, shell: ShellKind, cwd: &Path, allows: &dyn Fn(&[String]) -> bool) -> Option<Vec<String>> {
    let all = candidates(command, shell, cwd)?;
    if all.len() > MAX_CANDIDATES || !allows(&all) {
        return None;
    }
    let mut keep = all.clone();
    for rule in &all {
        let trial: Vec<String> = keep.iter().filter(|r| *r != rule).cloned().collect();
        if trial.len() < keep.len() && allows(&trial) {
            keep = trial;
        }
    }
    (!keep.is_empty() && keep.len() <= MAX_RULES).then_some(keep)
}

/// 命令每一段的候選規則（未做效果檢查，已去除重複）；所有解讀都必須得到相同的結果。
pub fn candidates(command: &str, shell: ShellKind, cwd: &Path) -> Option<Vec<String>> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut first: Option<Vec<String>> = None;
    for reading in readings(command, shell) {
        let rules = reading_rules(&reading, cwd, home.as_deref())?;
        match first.take() {
            Some(seen) if seen != rules => return None,
            Some(seen) => first = Some(seen),
            None => first = Some(rules),
        }
    }
    first.filter(|rules| !rules.is_empty())
}

/// 讀取目錄的規則（`Read(//<目錄>/**)`，絕對路徑）。
pub fn read_rule(dir: &Path) -> String {
    format!("Read(/{}/**)", dir.display())
}

/// 允許「讀取目錄」的條件（FR-316-10、審查條件）：工作目錄內、家目錄與它的任何上層、規則語法特殊字元與控制字元都不提供；空白允許。
pub fn readable_dir_ok(dir: &Path, cwd: &Path, home: Option<&Path>) -> bool {
    let Some(text) = dir.to_str() else { return false };
    let home_or_above = home.is_some_and(|home| home.starts_with(dir));
    let special = text.chars().any(|c| c.is_control() || "()*?[]{},!$\\".contains(c));
    !(dir.starts_with(cwd) || home_or_above || special)
}

fn reading_rules(reading: &Reading, cwd: &Path, home: Option<&Path>) -> Option<Vec<String>> {
    if reading.parsed.is_err() {
        return None;
    }
    let mut commands = Vec::new();
    collect(&reading.items, &mut commands)?;
    let mut rules: Vec<String> = Vec::new();
    for cmd in commands {
        for rule in command_rules(cmd, cwd, home)? {
            if !rules.contains(&rule) {
                rules.push(rule);
            }
        }
    }
    Some(rules)
}

/// 只接受簡單命令與 `&&`、`||`、`|`、`;`、`&`；群組、`if`、`for`、函式等不提供。
fn collect<'a>(items: &'a [Item], out: &mut Vec<&'a Simple>) -> Option<()> {
    for item in items {
        match item {
            Item::Command(cmd) => out.push(cmd),
            Item::Op(_) => {}
            _ => return None,
        }
    }
    Some(())
}

fn command_rules(cmd: &Simple, cwd: &Path, home: Option<&Path>) -> Option<Vec<String>> {
    let words = &cmd.written.words;
    let writes_file = cmd.writes.iter().any(|w| w.text() != "/dev/null");
    if !cmd.subs.is_empty() || cmd.written.heading.is_some() || writes_file || words.iter().any(|w| !expansions_ok(w)) {
        return None;
    }
    let first = words.iter().position(|w| assignment(&w.raw).is_none());
    let Some(at) = first else { return Some(Vec::new()) };
    let program = &words[at].raw;
    if !plain(program) {
        return None;
    }
    let name = base_name(program);
    if REFUSED.contains(&name) || WRITERS.contains(&name) || crate::permission::fs_command::FS_COMMANDS.contains(&name) && !is_read_sed(name, words) {
        return None;
    }
    if name == "find" && super::targets::find_action(&words[at..]).is_some() {
        return None;
    }
    if name == "cd" {
        return cd_rules(&words[at..], cwd, home);
    }
    if FULL.contains(&name) {
        let text = text_from(cmd, 0);
        return (!unsafe_text(&text)).then(|| vec![format!("Bash({text})")]);
    }
    // 前綴的環境變數保留；程式與子命令只取一般單字，遇到選項、路徑或特殊字元就停止（FR-316-13）。
    let mut parts: Vec<&str> = words[..at].iter().map(|w| w.raw.as_str()).collect();
    parts.push(program.as_str());
    let depth = if TWO_WORDS.contains(&name) { 2 } else { 1 };
    for word in words[at + 1..].iter().take(depth) {
        if !plain(&word.raw) {
            break;
        }
        parts.push(&word.raw);
    }
    let text = parts.join(" ");
    (!unsafe_text(&text)).then(|| vec![format!("Bash({text} *)")])
}

/// `cd`：工作目錄內不需要規則；外部目錄只提供 `Read` 規則（`readable_dir_ok` 不通過時整個選項不提供）。
fn cd_rules(words: &[Token], cwd: &Path, home: Option<&Path>) -> Option<Vec<String>> {
    let target = match words.get(1) {
        None => home?.to_string_lossy().into_owned(),
        Some(_) if words.len() > 2 => return None,
        Some(word) => match word.raw.strip_prefix("$HOME") {
            Some(rest) if word.expansions.iter().all(|e| e == "$HOME") => format!("{}{rest}", home?.display()),
            _ if word.expansions.is_empty() && !word.raw.starts_with('-') => word.raw.clone(),
            _ => return None,
        },
    };
    let dir = normalize::absolute(&cwd.join(&target).to_string_lossy(), cwd, home);
    if dir.starts_with(cwd) {
        return Some(Vec::new());
    }
    readable_dir_ok(&dir, cwd, home).then(|| vec![read_rule(&dir)])
}

/// 變數只允許 `$HOME`（視為一般路徑）；其他替換與展開都不提供。
fn expansions_ok(word: &Token) -> bool {
    word.expansions.iter().all(|e| e == "$HOME")
}

/// `sed` 不帶 `-i` 只讀取，可以提供。
fn is_read_sed(name: &str, words: &[Token]) -> bool {
    name == "sed" && !words.iter().any(|w| w.raw == "-i" || w.raw.starts_with("-i") || w.raw.starts_with("--in-place"))
}

/// 只含一般單字的字元：英數、`.`、`_`、`-`、`/`，且不以 `-` 開頭。
fn plain(text: &str) -> bool {
    !text.is_empty() && !text.starts_with('-') && text.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
}

/// 規則文字含 `*`、`(`、`)`、反斜線、換行或控制字元時不提供：存檔後 `*` 會變成萬用字元（FR-316-13）。
fn unsafe_text(text: &str) -> bool {
    text.chars().any(|c| c.is_control() || matches!(c, '*' | '(' | ')' | '\\'))
}

//! 「不再詢問」的 Bash 規則產生（REQ-316 FR-316-13，SA-355 B2b）。
//!
//! 命令用本模組的解析器切段（[`super::segment::readings`]），每段產生一條候選規則；
//! 再由呼叫端提供的效果檢查（同一份同步判定）逐條拿掉不需要的規則（唯讀子命令、工作目錄內的 `cd`）。
//! 看不懂、會寫入檔案、含變數或命令替換、無法確定的寫法一律不提供（回 `None`）。

use std::path::{Path, PathBuf};

use super::prefix::find_wrapper;
use super::segment::{assignment, base_name, readings, text_from};
use crate::bash_script::{is_shell, Item, Reading, ShellKind, Simple, Token};
use crate::permission::bash_files::{read_only, writes_operands};
use crate::path_rules::normalize;

#[cfg(test)]
mod tests;

/// 一次最多存的規則數（含 Read 規則）；超過就不提供（FR-316-13）。
pub const MAX_RULES: usize = 5;

/// 候選規則超過這個數量時不做效果檢查（成本上限；正常命令遠低於此）。
const MAX_CANDIDATES: usize = 20;

/// 完整命令才能存的程式（不能存 `程式 *`，否則放行任意參數或任意程式）。shell 與 `find_wrapper` 的前綴程式已涵蓋；
/// 這裡只留它們沒有的：`busybox`、`fish`（內含命令）、`chroot`、`doas`、`ionice`、`strace`、`su`、`time`、`watch`。
const FULL_EXTRA: [&str; 8] = ["busybox", "chroot", "doas", "fish", "ionice", "strace", "su", "watch"];

/// 不提供任何規則的程式：會改變 shell 本身，或執行任意來源的程式碼。
const REFUSED: [&str; 4] = [".", "eval", "source", "trap"];

/// 只存程式、不看第一個引數的程式（REQ-316 規則表：`python3 …`→`python3 *`、`node …`→`node *`、`curl …`→`curl *`）。
const PROGRAM_ONLY: [&str; 3] = ["curl", "node", "python3"];

/// 第一個引數之後還要多取一個子命令的程式（`docker compose up`、`kubectl get pods`）。
const TWO_WORDS: [&str; 2] = ["docker", "kubectl"];

/// 會寫入檔案、但不在 `bash_files` 命令表的程式（表內沒有時另列，理由見各項）：
/// `chmod`、`chown` 改檔案屬性；`dd` 以 `of=` 寫入；`install` 複製寫入；`truncate` 改檔案大小。
const EXTRA_WRITERS: [&str; 5] = ["chmod", "chown", "dd", "install", "truncate"];

/// 命令的規則，經效果檢查後只留必要的一條：`allows` 回 `true` 表示這組規則加入後放行原命令。
///
/// 回 `None`：不提供「不再詢問」（無法解析、會寫入、含變數或替換、超過 5 條、規則不放行原命令）。
pub fn suggest(command: &str, shell: ShellKind, cwd: &Path, home: Option<&Path>, allows: &dyn Fn(&[String]) -> bool) -> Option<Vec<String>> {
    let all = candidates(command, shell, cwd, home)?;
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
pub fn candidates(command: &str, shell: ShellKind, cwd: &Path, home: Option<&Path>) -> Option<Vec<String>> {
    let mut first: Option<Vec<String>> = None;
    for reading in readings(command, shell) {
        let rules = reading_rules(&reading, cwd, home)?;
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
    let Some(at) = words.iter().position(|w| assignment(&w.raw).is_none()) else { return Some(Vec::new()) };
    // 前綴的環境變數值只能是一般字元；含引號、空白、`$` 的不提供（FR-316-13）。
    let prefix_ok = words[..at].iter().all(|w| assignment(&w.raw).is_some_and(|(_, value)| value.chars().all(plain_char)));
    let program = &words[at].raw;
    if !prefix_ok || !plain(program) {
        return None;
    }
    let name = base_name(program);
    if REFUSED.contains(&name) || writes_operands(name) || EXTRA_WRITERS.contains(&name) {
        return None;
    }
    // 唯讀命令（ls、cat 等）原本就不詢問，不產生「不再詢問」規則。
    if read_only(name) {
        return Some(Vec::new());
    }
    if name == "find" && super::targets::find_action(&words[at..]).is_some() {
        return None;
    }
    if name == "cd" {
        return cd_rules(&words[at..], cwd, home);
    }
    let mut parts: Vec<&str> = words[..at].iter().map(|w| w.raw.as_str()).collect();
    if is_full(name) {
        let text = text_from(cmd, 0);
        return (!unsafe_text(&text)).then(|| vec![format!("Bash({text})")]);
    }
    parts.push(program.as_str());
    // 程式與子命令只取一般單字（引數不含 `/`），遇到選項、路徑或特殊字元就停止（FR-316-13）。
    let depth = if PROGRAM_ONLY.contains(&name) { 0 } else if TWO_WORDS.contains(&name) { 2 } else { 1 };
    for word in words[at + 1..].iter().take(depth) {
        if !plain_arg(&word.raw) {
            break;
        }
        parts.push(&word.raw);
    }
    let text = parts.join(" ");
    (!unsafe_text(&text)).then(|| vec![format!("Bash({text} *)")])
}

/// 完整命令才能存的程式：shell、`find_wrapper` 的前綴程式（`env`、`sudo`、`setsid`…），加上 [`FULL_EXTRA`]。
fn is_full(name: &str) -> bool {
    is_shell(name) || find_wrapper(name).is_some() || FULL_EXTRA.contains(&name)
}

/// `cd`：工作目錄內不需要規則。工作目錄外的絕對路徑或 `$HOME/…` 存精確規則 `Bash(cd <原文>)`（不加 `*`）；
/// `Read` 規則不會讓 `cd` 放行，不存（SA-355 裁決）。相對路徑指到外部時不提供：同一條規則從其他目錄啟動會指到別處。
fn cd_rules(words: &[Token], cwd: &Path, home: Option<&Path>) -> Option<Vec<String>> {
    let (target, raw) = match words.get(1) {
        None => return None,
        Some(_) if words.len() > 2 => return None,
        Some(word) => match word.raw.strip_prefix("$HOME") {
            // `$HOME` 之後的部分含引號或反斜線時不提供：取原文路徑會與 shell 的解讀不同（例：`$HOME/".."`）
            Some(rest) if word.expansions.iter().all(|e| e == "$HOME") && !rest.contains(['"', '\'', '\\']) => (format!("{}{rest}", home?.display()), word.raw.as_str()),
            _ if word.expansions.is_empty() && !word.raw.starts_with('-') => (word.plain.clone(), word.raw.as_str()),
            _ => return None,
        },
    };
    let absolute = Path::new(&target).is_absolute() || word_is_home(raw);
    let dir = normalize::absolute(&cwd.join(&target).to_string_lossy(), cwd, home);
    if dir.starts_with(cwd) {
        return Some(Vec::new());
    }
    if !absolute || !readable_dir_ok(&dir, cwd, home) || unsafe_text(raw) {
        return None;
    }
    Some(vec![format!("Bash(cd {raw})")])
}

/// `$HOME/…` 寫法（原文以 `$HOME` 開頭）。
fn word_is_home(raw: &str) -> bool {
    raw.starts_with("$HOME")
}

/// 變數只允許 `$HOME`（視為一般路徑）；其他替換與展開都不提供。
fn expansions_ok(word: &Token) -> bool {
    word.expansions.iter().all(|e| e == "$HOME")
}

/// 程式名稱：一般字元（含 `/`，例如 `./s.sh`），不以 `-` 開頭。
fn plain(text: &str) -> bool {
    !text.is_empty() && !text.starts_with('-') && text.chars().all(plain_char_or_slash)
}

/// 引數：一般單字，不含 `/`（FR-316-13：只允許英數、`.`、`_`、`-`，且不以 `-` 開頭）。
fn plain_arg(text: &str) -> bool {
    !text.is_empty() && !text.starts_with('-') && text.chars().all(plain_char)
}

fn plain_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')
}

fn plain_char_or_slash(c: char) -> bool {
    plain_char(c) || c == '/'
}

/// 規則文字含 `*`、`(`、`)`、反斜線、換行或控制字元時不提供：存檔後 `*` 會變成萬用字元（FR-316-13）。
fn unsafe_text(text: &str) -> bool {
    text.chars().any(|c| c.is_control() || matches!(c, '*' | '(' | ')' | '\\'))
}


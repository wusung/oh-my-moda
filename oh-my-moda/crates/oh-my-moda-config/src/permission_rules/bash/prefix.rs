//! 命令前綴（FR-153-30）。allow 與 deny、ask 各一份清單、各一個函式，不得由其中一份推導：
//! allow 多去除一個就多放行一類命令，deny、ask 少去除一個就漏擋。沙箱的 `excludedCommands`
//! （REQ-073 FR-073-04）是第三份，在 `settings/sandbox`。

use super::segment::{assignment, base_name, unquoted};
use crate::bash_script::Token;

// ---------- allow ----------

/// 不影響執行哪個程式的環境變數。
const SAFE_VARS: [&str; 12] = [
    "CI", "FORCE_COLOR", "GOOS", "LANG", "LC_ALL", "NODE_ENV", "NO_COLOR", "PYTHONUNBUFFERED", "RUST_BACKTRACE", "RUST_LOG", "TERM", "TZ",
];

/// allow 可以比對的命令位置：開頭，以及去除每一層前綴之後。看不懂的選項不去除。
pub(super) fn allow_positions(words: &[Token]) -> Vec<usize> {
    const MAX_LAYERS: usize = 16;
    let vars = words.iter().take_while(|w| is_safe_assignment(w)).count();
    let mut positions = vec![0];
    let mut at = vars;
    while at < words.len() && positions.len() <= MAX_LAYERS {
        if at > 0 {
            positions.push(at);
        }
        match allow_prefix(&words[at..]) {
            Some(len) if at + len < words.len() => at += len,
            _ => break,
        }
    }
    positions
}

fn is_safe_assignment(word: &Token) -> bool {
    let plain = |value: &str| !value.is_empty() && value.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    assignment(&word.raw).is_some_and(|(name, value)| SAFE_VARS.contains(&name) && plain(value))
}

/// 開頭的前綴與它自己的參數共幾個字詞；不是可去除的前綴時回 `None`。
fn allow_prefix(words: &[Token]) -> Option<usize> {
    let args: Vec<&str> = words.iter().take(8).map(|w| if w.raw == w.plain && w.expansions.is_empty() { w.raw.as_str() } else { "" }).collect();
    let (name, args) = args.split_first()?;
    let value = |o: &str, names: &[&str], ok: fn(&str) -> bool| names.iter().any(|n| o.strip_prefix(n).is_some_and(ok));
    // 逐一略過認得的選項；`takes` 是值在下一個字詞的選項
    let options = |takes: &[&str], ok: fn(&str) -> bool, single: &dyn Fn(&str) -> bool| {
        let mut n = 0;
        while let Some(arg) = args.get(n) {
            n += match args.get(n + 1) {
                Some(next) if takes.contains(arg) && ok(next) => 2,
                _ if single(arg) => 1,
                _ => break,
            };
        }
        n
    };
    let own = match *name {
        "timeout" => {
            let flag = |o: &str| {
                matches!(o, "--foreground" | "--preserve-status" | "-v" | "--verbose")
                    || value(o, &["-k", "--kill-after="], is_duration)
                    || value(o, &["-s", "--signal="], is_signal)
            };
            let n = options(&["-k", "-s"], |v| is_duration(v) || is_signal(v), &flag);
            args.get(n).filter(|d| is_duration(d))?;
            n + 1
        }
        "nice" => options(&["-n"], is_number, &|o| value(o, &["-n", "--adjustment=", "-"], is_number)),
        "stdbuf" => options(&["-i", "-o", "-e"], is_buffer_mode, &|o| {
            value(o, &["-i", "-o", "-e", "--input=", "--output=", "--error="], is_buffer_mode)
        }),
        // `time -o` 會寫檔，不去除
        "time" | "command" => options(&[], is_number, &|o| o == "-p"),
        "nohup" | "builtin" | "xargs" => 0,
        _ => return None,
    };
    // 剩下的若是選項，就是看不懂的寫法
    args.get(own).filter(|next| !next.starts_with('-')).map(|_| own + 1)
}

fn is_duration(text: &str) -> bool {
    let number = text.strip_suffix(['s', 'm', 'h', 'd']).unwrap_or(text);
    number.starts_with(|c: char| c.is_ascii_digit()) && number.chars().all(|c| c.is_ascii_digit() || c == '.')
}

fn is_signal(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

fn is_number(text: &str) -> bool {
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

fn is_buffer_mode(text: &str) -> bool {
    text == "L" || (!text.is_empty() && text.chars().all(|c| c.is_ascii_digit()))
}

// ---------- deny、ask ----------

/// 包裝指令與它需要取值的選項。
pub(super) struct Wrapper {
    name: &'static str,
    /// 取值的短選項。
    short: &'static str,
    /// 取值的長選項；命令列可用縮寫。
    long: &'static [&'static str],
    /// 命令之前固定的引數個數。
    fixed: usize,
}

const fn wrapper(name: &'static str, short: &'static str, long: &'static [&'static str], fixed: usize) -> Wrapper {
    Wrapper { name, short, long, fixed }
}

static WRAPPERS: [Wrapper; 12] = [
    wrapper("builtin", "", &[], 0),
    wrapper("command", "", &[], 0),
    wrapper("env", "uCSa", &["unset", "chdir", "split-string", "argv0"], 0),
    wrapper("exec", "a", &[], 0),
    wrapper("nice", "n", &["adjustment"], 0),
    wrapper("nohup", "", &[], 0),
    wrapper("setsid", "", &[], 0),
    wrapper("stdbuf", "ioe", &["input", "output", "error"], 0),
    wrapper(
        "sudo",
        "CDghpRrTtUu",
        &["chdir", "chroot", "close-from", "command-timeout", "group", "host", "other-user", "prompt", "role", "type", "user"],
        0,
    ),
    wrapper("time", "fo", &["format", "output"], 0),
    wrapper("timeout", "ks", &["kill-after", "signal"], 1),
    wrapper("xargs", "adEILnPs", &["arg-file", "delimiter", "max-args", "max-chars", "max-procs", "process-slot-var"], 0),
];

/// `name` 為去掉目錄的名稱。
pub(super) fn find_wrapper(name: &str) -> Option<&'static Wrapper> {
    WRAPPERS.iter().find(|w| w.name == name)
}

#[derive(Default)]
pub(super) struct Positions {
    /// 可能的命令位置，包含開頭。
    pub at: Vec<usize>,
    /// `env -S '…'` 拆開後的命令。
    pub split: Option<Vec<Token>>,
    /// 層數過多，沒有全部去除。
    pub gave_up: bool,
}

/// deny、ask 要比對的命令位置：開頭，以及去除每一層變數指定與前綴之後。
pub(super) fn restrict_positions(words: &[Token]) -> Positions {
    const MAX_LAYERS: usize = 16;
    let mut found = Positions { at: vec![0], ..Positions::default() };
    let mut at = 0;
    loop {
        let vars = words[at..].iter().take_while(|w| assignment(&w.raw).is_some()).count();
        if vars > 0 {
            at += vars;
            found.at.push(at);
        }
        let Some(first) = words.get(at) else { break };
        let Some(wrapper) = find_wrapper(base_name(&first.plain)) else { break };
        if found.at.len() > MAX_LAYERS {
            found.gave_up = true;
            break;
        }
        match skip_options(wrapper, &words[at + 1..]) {
            Skipped::Query => break,
            Skipped::Split(command) => {
                found.split = Some(command);
                break;
            }
            Skipped::Words(n) => at += 1 + n,
        }
        if at >= words.len() {
            break;
        }
        found.at.push(at);
    }
    found.at.retain(|at| *at < words.len());
    found.at.dedup();
    found
}

pub(super) enum Skipped {
    Words(usize),
    /// `command -v`：只查詢，不執行。
    Query,
    Split(Vec<Token>),
}

/// 略過包裝指令自己的選項、固定引數與變數指定。
pub(super) fn skip_options(wrapper: &Wrapper, args: &[Token]) -> Skipped {
    let mut n = 0;
    while let Some(arg) = args.get(n).map(|w| w.plain.as_str()) {
        if arg == "--" {
            n += 1;
            break;
        }
        if !arg.starts_with('-') || (arg == "-" && wrapper.name != "env") {
            break;
        }
        n += 1;
        if wrapper.name == "command" && !arg.starts_with("--") && arg.contains(['v', 'V']) {
            return Skipped::Query;
        }
        // （選項, 緊接在後的值）；沒有緊接時值是下一個字詞
        let taken = match arg.strip_prefix("--") {
            Some(long) => {
                let (name, value) = long.split_once('=').map_or((long, None), |(n, v)| (n, Some(v)));
                wrapper.long.iter().find(|full| full.starts_with(name)).map(|full| (*full, value))
            }
            None => {
                let at = arg.char_indices().skip(1).find(|(_, c)| wrapper.short.contains(*c));
                at.map(|(i, c)| (if c == 'S' { "split-string" } else { "" }, Some(&arg[i + c.len_utf8()..]).filter(|v| !v.is_empty())))
            }
        };
        let Some((name, value)) = taken else { continue };
        let value = match value {
            Some(value) => value.to_string(),
            None => {
                n += 1;
                args.get(n - 1).map(|w| w.plain.clone()).unwrap_or_default()
            }
        };
        if wrapper.name == "env" && name == "split-string" {
            // `\_` 等跳脫在 `env -S` 中也是分隔
            let spaced = ["\\_", "\\t", "\\n", "\\v", "\\f", "\\r"].iter().fold(value, |v, escape| v.replace(escape, " "));
            let words = spaced.split_whitespace().map(|w| Token { raw: w.to_string(), plain: unquoted(w), expansions: Vec::new() });
            return Skipped::Split(words.chain(args[n.min(args.len())..].iter().cloned()).collect());
        }
    }
    n += wrapper.fixed;
    if matches!(wrapper.name, "env" | "sudo") {
        // 引號內的 `NAME=value` 也算
        let vars = args.iter().skip(n).take_while(|w| w.plain.find('=').is_some_and(|i| i > 0));
        n += vars.count();
    }
    Skipped::Words(n)
}

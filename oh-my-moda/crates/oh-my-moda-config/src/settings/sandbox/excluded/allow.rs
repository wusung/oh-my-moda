//! 去除前綴，並排除一律留在沙箱的程式與參數（FR-073-04）。

use super::scan::{Segment, Word};

/// 不影響執行哪個程式的環境變數；清單外的指定一律留在沙箱。
const SAFE_VARS: [&str; 8] = ["LANG", "LC_ALL", "TZ", "TERM", "NO_COLOR", "NODE_ENV", "RUST_LOG", "RUST_BACKTRACE"];

const PREFIXES: [&str; 6] = ["env", "nice", "nohup", "stdbuf", "time", "timeout"];

/// 一律留在沙箱：會執行參數中的其他命令，或改變 shell 狀態而影響後面的命令。
const NEVER: [&str; 32] = [
    ".", "alias", "builtin", "busybox", "cd", "chroot", "command", "declare", "doas", "eval", "exec", "export", "ionice",
    "local", "nsenter", "popd", "pushd", "readonly", "runuser", "set", "setsid", "source", "su", "sudo", "trap",
    "typeset", "unalias", "unset", "unshare", "xargs", "!", "function",
];

/// 直譯器與其行內程式碼的短選項字母。
const INTERPRETERS: [(&str, &str); 20] = [
    ("ash", "cs"),
    ("bash", "cs"),
    ("bun", "ep"),
    ("csh", "cs"),
    ("dash", "cs"),
    ("fish", "cC"),
    ("ksh", "cs"),
    ("lua", "e"),
    ("mksh", "cs"),
    ("node", "ep"),
    ("nodejs", "ep"),
    ("perl", "eE"),
    ("php", "rBRE"),
    ("pypy", "c"),
    ("python", "c"),
    ("rbash", "cs"),
    ("ruby", "e"),
    ("sh", "cs"),
    ("tcsh", "cs"),
    ("zsh", "cs"),
];

/// 可用來比對模式的文字：去除每一層前綴前後的原文。`None` 代表一律留在沙箱。
///
/// `env` 與變數指定開頭的文字不列入，所以 `env *`、`LANG=C docker *` 這類模式沒有作用。
pub(super) fn candidates<'a>(segment: &Segment<'a>) -> Option<Vec<&'a str>> {
    let words = &segment.words;
    let mut at = usize::from(words[0].bare && words[0].value == "!");
    let mut texts = Vec::new();
    let mut assignable = true; // 變數指定只在開頭與 `env` 之後有效
    loop {
        let word = words.get(at).filter(|w| w.bare && w.literal)?;
        if let Some((name, _)) = word.value.split_once('=') {
            if !(assignable && SAFE_VARS.contains(&name)) {
                return None;
            }
            at += 1;
            continue;
        }
        assignable = word.value == "env";
        if !assignable {
            texts.push(segment.text_from(at));
        }
        if !PREFIXES.contains(&word.value.as_str()) {
            return runs_only_itself(&word.value, &words[at + 1..], segment.piped).then_some(texts);
        }
        at += 1 + prefix_arguments(&word.value, &words[at + 1..])?;
    }
}

/// 前綴自己的參數個數。只認得已實測或必要的寫法，其他選項會被當成命令名稱而留在沙箱。
fn prefix_arguments(prefix: &str, args: &[Word]) -> Option<usize> {
    let is = |i: usize, ok: fn(&str) -> bool| args.get(i).is_some_and(|w: &Word| w.literal && ok(&w.value));
    match prefix {
        "timeout" if is(0, |a| a == "-k") => (is(1, duration) && is(2, duration)).then_some(3),
        "timeout" => is(0, duration).then_some(1),
        "stdbuf" => match args.iter().take_while(|w| w.literal && buffer_mode(&w.value)).count() {
            0 => None,
            count => Some(count),
        },
        _ => Some(0),
    }
}

fn duration(text: &str) -> bool {
    let number = text.strip_suffix(['s', 'm', 'h', 'd']).unwrap_or(text);
    number.starts_with(|c: char| c.is_ascii_digit()) && number.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// `-oL`、`-e0`、`-i4096`。
fn buffer_mode(text: &str) -> bool {
    let mode = ["-i", "-o", "-e"].iter().find_map(|o| text.strip_prefix(o));
    mode.is_some_and(|m| m == "L" || (!m.is_empty() && m.chars().all(|c| c.is_ascii_digit())))
}

fn runs_only_itself(name: &str, args: &[Word], piped: bool) -> bool {
    let base = name.rsplit('/').next().unwrap_or(name);
    // 前綴寫成完整路徑時不會去除，看不到裡面的命令
    if name.starts_with('-') || NEVER.contains(&base) || PREFIXES.contains(&base) {
        return false;
    }
    let family = base.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    if let Some((_, letters)) = INTERPRETERS.iter().find(|(name, _)| *name == family) {
        // 管線右側即使指定檔案也可能是 `/dev/stdin`，一律留在沙箱
        return !piped && runs_a_file(letters, args);
    }
    base != "git" || git_stays_in_place(args)
}

/// 直譯器執行的是檔案，不是行內程式碼或標準輸入。
fn runs_a_file(inline: &str, args: &[Word]) -> bool {
    let Some(first) = args.first().filter(|w| w.literal) else { return false };
    if !first.value.starts_with(['-', '+']) {
        return true; // 之後都是腳本的參數
    }
    if args.len() == 1 {
        return matches!(first.value.as_str(), "--version" | "-V" | "--help");
    }
    // 分不出選項的值與腳本名稱，所以檢查所有參數
    args.iter().any(|w| !w.value.starts_with('-'))
        && args.iter().all(|w| {
            let long = ["--eval", "--print", "--command", "--run"].iter().any(|o| w.value.starts_with(o));
            let short = w.value.starts_with('-') && !w.value.starts_with("--") && w.value.contains(|c| inline.contains(c));
            w.literal && w.value != "-" && !long && !short
        })
}

/// git 不改用其他目錄或設定檔，也不在工作目錄外建立 repo。
fn git_stays_in_place(args: &[Word]) -> bool {
    let harmless = |w: &&Word| matches!(w.value.as_str(), "--no-pager" | "-P" | "--paginate" | "-p" | "--no-optional-locks");
    let args = &args[args.iter().take_while(harmless).count()..];
    let Some((sub, rest)) = args.split_first() else { return true };
    if !sub.literal {
        return false;
    }
    let inside = |args: &[Word]| args.iter().all(|w| w.literal && !leaves_directory(&w.value));
    match sub.value.as_str() {
        "clone" | "init" | "init-db" => inside(rest),
        "worktree" | "bundle" => match rest.split_first() {
            Some((action, _)) if !action.literal || action.value.starts_with('-') => false,
            Some((action, rest)) if matches!(action.value.as_str(), "add" | "move" | "create") => inside(rest),
            _ => true,
        },
        // `--file` 可縮寫成 `--fi`，`-f` 可併成 `-lf`
        "config" => rest.iter().all(|w| {
            let short = w.value.starts_with('-') && !w.value.starts_with("--") && w.value.contains('f');
            w.literal && !short && !w.value.starts_with("--f")
        }),
        "--version" | "--help" => true,
        other => !other.starts_with('-'),
    }
}

fn leaves_directory(arg: &str) -> bool {
    let value = arg.split_once('=').filter(|_| arg.starts_with('-')).map_or(arg, |(_, v)| v);
    arg.contains("..") || value.starts_with(['/', '~'])
}

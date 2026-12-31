//! `bash_files` 命令表以外的讀檔命令、直譯器，以及「哪些引數算路徑」。
//!
//! 不併入 `bash_files` 的表：那張表決定 `Read()` 規則的適用範圍。

use crate::permission::protected::options::Spec;

pub(super) struct Row {
    names: &'static [&'static str],
    pub spec: Spec,
    /// 值是讀取的檔案的選項。
    pub reads: &'static [&'static str],
    /// 第一個引數是腳本或樣式；有這些選項時全部都是檔案。空的表示每個引數都是檔案。
    pub script_given_by: &'static [&'static str],
}

type Names = &'static [&'static str];

const fn row(names: Names, short: &'static str, long: Names) -> Row {
    Row { names, spec: Spec { short, attached: "", long }, reads: &[], script_given_by: &[] }
}

#[rustfmt::skip]
const COMMANDS: &[Row] = &[
    row(&["b2sum", "md5sum", "sha1sum", "sha224sum", "sha256sum", "sha384sum", "sha512sum"], "l", &["length"]),
    row(&["cksum"], "al", &["algorithm", "length"]),
    row(&["cmp"], "in", &["ignore-initial", "bytes"]),
    row(&["column"], "cos", &["output-width", "output-separator", "separator"]),
    row(&["comm"], "", &["output-delimiter"]),
    row(&["expand", "unexpand"], "t", &["tabs"]),
    Row { reads: &["m", "f", "magic-file", "files-from"], ..row(&["file"], "Fefm", &["separator", "exclude", "files-from", "magic-file"]) },
    row(&["fold"], "w", &["width"]),
    row(&["hexdump", "hd"], "efns", &["format", "length", "skip"]),
    Row { reads: &["f", "from-file"], script_given_by: &["f", "from-file"], ..row(&["jq"], "fL", &["from-file", "indent"]) },
    row(&["paste"], "d", &["delimiters"]),
    row(&["rev"], "", &[]),
    row(&["zcat"], "S", &["suffix"]),
];

pub(super) fn find(name: &str) -> Option<&'static Row> {
    COMMANDS.iter().find(|row| row.names.contains(&name))
}

/// `bash_files` 表中的程式另外會讀檔的選項。
pub(super) fn extra_reads(name: &str) -> &'static [&'static str] {
    match name {
        "diff" => &["X", "exclude-from"],
        "egrep" | "fgrep" | "grep" => &["exclude-from"],
        _ => &[],
    }
}

/// 不讀取引數所指檔案的命令；寫入另由寫入的限制管理。
pub(super) fn reads_nothing(name: &str) -> bool {
    matches!(
        name,
        ":" | "[" | "[[" | "basename" | "dirname" | "echo" | "export" | "false" | "mkdir" | "printf" | "pwd" | "rm" | "rmdir" | "tee"
            | "test" | "touch" | "tr" | "true" | "type" | "unset" | "which"
    )
}

pub(super) fn is_shell(name: &str) -> bool {
    matches!(name, "bash" | "dash" | "sh" | "zsh")
}

/// 引數要求直譯器執行寫在命令列上的程式。`node`、`perl`、`ruby` 尚未實測，比照辦理。
pub(super) fn runs_inline_code<'a>(name: &str, mut args: impl Iterator<Item = &'a str>) -> bool {
    let base = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    // （執行程式的短選項, 之後的部分是值的短選項, 整個引數是值的選項）
    let (run, valued, long): (&[char], &str, &[&str]) = match base {
        _ if is_shell(name) => (&['c'], "oO", &[]),
        "python" => (&['c'], "mWX", &[]),
        "node" | "nodejs" => (&['e', 'p'], "r", &["--eval", "--print"]),
        "perl" => (&['e', 'E'], "IMm", &[]),
        "ruby" => (&['e'], "Ir", &[]),
        _ => return false,
    };
    while let Some(arg) = args.next() {
        if long.iter().any(|l| arg == *l || arg.strip_prefix(l).is_some_and(|rest| rest.starts_with('='))) {
            return true;
        }
        let Some(flags) = arg.strip_prefix('-').filter(|f| !f.is_empty() && !f.starts_with('-')) else {
            if arg.starts_with("--") && arg.len() > 2 {
                continue;
            }
            return false; // 第一個引數是腳本；之後的選項交給腳本
        };
        for (i, c) in flags.char_indices() {
            if run.contains(&c) {
                return true;
            }
            if valued.contains(c) {
                if i + 1 == flags.len() {
                    if base == "python" && c == 'm' {
                        return false; // 之後的引數交給模組
                    }
                    args.next();
                }
                break;
            }
        }
    }
    false
}

/// 不認得的程式：引數中哪一段是路徑。選項只看 `=` 之後；`@檔案` 去掉 `@`；網址不算。
pub(super) fn path_argument(arg: &str) -> Option<&str> {
    let value = match arg.split_once('=') {
        Some((key, value)) if !key.contains('/') => value,
        _ if arg.starts_with('-') => return None,
        _ => arg,
    };
    let value = value.strip_prefix('@').unwrap_or(value);
    (!value.is_empty() && !value.contains("://")).then_some(value)
}

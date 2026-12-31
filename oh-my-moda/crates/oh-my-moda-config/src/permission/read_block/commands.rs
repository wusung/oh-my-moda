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

/// 不讀取引數所指檔案內容的命令；寫入另由寫入的限制管理。
/// `echo`、`test`、`[`、`mkdir` 有 Claude Code 實測，其餘依內容不外洩認定。
pub(super) fn reads_nothing(name: &str) -> bool {
    matches!(
        name,
        ":" | "[" | "[[" | "basename" | "dirname" | "echo" | "export" | "false" | "mkdir" | "printf" | "pwd" | "rm" | "rmdir" | "tee"
            | "test" | "touch" | "tr" | "true" | "type" | "unset" | "which"
    )
}

pub(super) fn is_shell(name: &str) -> bool {
    matches!(name, "ash" | "bash" | "dash" | "fish" | "ksh" | "mksh" | "sh" | "zsh")
}

struct Interpreter {
    /// 表示程式寫在命令列或由標準輸入讀入的短選項。
    run: &'static str,
    /// 之後的部分是值的短選項。
    valued: &'static str,
    /// 指定腳本檔或模組的短選項：之後的引數交給它。
    script: &'static str,
    long: &'static [&'static str],
    /// 只印出資訊、不執行任何程式的引數。
    info: &'static [&'static str],
}

fn interpreter(name: &str) -> Option<Interpreter> {
    let new = |run, valued, script, long, info| Some(Interpreter { run, valued, script, long, info });
    match name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.') {
        _ if is_shell(name) => new("cs", "oO", "", &[], &["--version", "--help"]),
        "python" => new("c", "WX", "m", &[], &["--version", "-V", "-VV", "--help", "-h"]),
        "node" | "nodejs" => new("ep", "r", "", &["--eval", "--print"], &["--version", "-v", "--help", "-h"]),
        "perl" => new("eE", "IMm", "", &[], &["--version", "-v", "--help", "-h"]),
        "ruby" => new("e", "CEIr", "", &[], &["--version", "-v", "--help", "-h"]),
        "php" => new("rBRE", "cdz", "f", &["--run"], &["--version", "-v", "--help", "-h"]),
        "lua" => new("e", "l", "", &[], &["-v"]),
        _ => None,
    }
}

pub(super) fn is_interpreter(name: &str) -> bool {
    interpreter(name).is_some()
}

/// 直譯器執行的不是腳本檔：程式寫在命令列上，或沒有腳本引數而由標準輸入讀入。
/// `node`、`perl`、`ruby` 尚未實測，比照辦理。
pub(super) fn runs_inline_code<'a>(name: &str, args: impl Iterator<Item = &'a str>) -> bool {
    let Some(spec) = interpreter(name) else { return false };
    let args: Vec<_> = args.collect();
    if !args.is_empty() && args.iter().all(|a| spec.info.contains(a)) {
        return false;
    }
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if spec.long.iter().any(|l| arg == *l || arg.strip_prefix(l).is_some_and(|rest| rest.starts_with('='))) || arg == "-" {
            return true;
        }
        if arg == "--" {
            return args.next().is_none_or(|script| script == "-");
        }
        if arg.starts_with("--") {
            // 不認得的長選項可能取下一個引數當值，之後的引數是否為腳本無法確定
            if !arg.contains('=') && args.as_slice().iter().any(|a| is_run_flag(&spec, a)) {
                return true;
            }
            continue;
        }
        let Some(flags) = arg.strip_prefix('-') else {
            return false; // 第一個引數是腳本；之後的選項交給腳本
        };
        for (i, c) in flags.char_indices() {
            if spec.run.contains(c) {
                return true;
            }
            if spec.script.contains(c) {
                return false;
            }
            if spec.valued.contains(c) {
                if i + 1 == flags.len() {
                    args.next();
                }
                break;
            }
        }
    }
    true
}

fn is_run_flag(spec: &Interpreter, arg: &str) -> bool {
    spec.long.contains(&arg)
        || arg.strip_prefix('-').is_some_and(|flags| !flags.starts_with('-') && flags.chars().any(|c| spec.run.contains(c)))
}

/// 把引數或標準輸入當成命令執行的程式。
pub(super) fn runs_command_string<'a>(name: &str, mut args: impl Iterator<Item = &'a str>) -> bool {
    match name {
        "at" | "batch" | "parallel" | "script" | "su" | "watch" => true,
        "flock" => {
            args.any(|a| a.starts_with("--command") || (a.starts_with('-') && !a.starts_with("--") && a.contains('c')))
        }
        _ => false,
    }
}

/// 不認得的程式：引數中哪幾段是路徑。長選項看 `=` 之後，短選項看緊接的值（`-I/usr/include`）以及
/// 選項群組中第一個 `/` 之後（`-xzf/tmp/a`）；`@檔案` 去掉 `@`；網址不算。
pub(super) fn path_arguments(arg: &str) -> impl Iterator<Item = &str> {
    let (value, clustered) = match arg.split_once('=') {
        Some((key, value)) if !key.contains('/') => (Some(value), None),
        _ if arg.starts_with("--") => (None, None),
        _ if arg.starts_with('-') => (arg.get(2..), arg.find('/').filter(|at| *at > 2).map(|at| &arg[at..])),
        _ => (Some(arg), None),
    };
    let values = value.into_iter().chain(clustered);
    values.map(|v| v.strip_prefix('@').unwrap_or(v)).filter(|v| !v.is_empty() && !v.contains("://"))
}

//! 有自己語法的命令，以及清單以外的附加條件。

use super::files::{Dir, Scope};
use super::options::{self, Parsed, Spec};
use super::Checked;
use crate::bash_script::ShellWord;
use crate::command_path::is_searchable;
use crate::permission::lexical_normalize;

pub(super) fn anything(_: &Parsed, _: &Scope) -> Checked {
    Ok(())
}

fn texts(args: &[ShellWord]) -> Vec<String> {
    args.iter().map(ShellWord::text).collect()
}

fn refuse<T>(what: &str) -> Checked<T> {
    Err(what.to_string())
}

/// `cd 目錄`：目標必須是工作目錄內、現在就能進入的目錄。
pub(super) fn cd(args: &[ShellWord], scope: &Scope) -> Checked<Dir> {
    let [to] = args else { return refuse("cd without exactly one directory") };
    let text = to.text();
    if text.is_empty() || text.starts_with('-') || to.is_wild() {
        return refuse("cd with an option or a wildcard");
    }
    if scope.place.vars.contains_key("CDPATH") {
        return refuse("CDPATH is set");
    }
    let path = scope.path(&text)?;
    if !path.is_dir() || !is_searchable(&path) {
        return Err(format!("{text} is not an accessible directory"));
    }
    // shell 依記住的路徑計算 `..`，不是依實際位置
    let logical = lexical_normalize(&scope.dir.path.join(&text));
    let climbs = text.split('/').any(|part| part == "..");
    if climbs && (scope.dir.linked || logical != path) {
        return refuse("cd .. through a symbolic link");
    }
    let from_here = scope.dir.linked && !text.starts_with('/');
    Ok(Dir { linked: from_here || logical != path, path })
}

/// `date`：不接受設定時間的引數。
pub(super) fn date(args: &[ShellWord], _: &Scope) -> Checked {
    let args = texts(args);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "-u" => {}
            "-d" if rest.next().is_some() => {}
            format if format.starts_with('+') => {}
            _ => return Err(format!("date {arg}")),
        }
    }
    Ok(())
}

/// `diff` 會跟隨目錄中的符號連結；兩個引數只有一個是目錄時，開啟其中的同名檔。
pub(super) fn diff(parsed: &Parsed, scope: &Scope) -> Checked {
    let recursive = parsed.has(&["r", "recursive"]);
    for word in &parsed.operands {
        let paths = if word.is_wild() { scope.expand(word)? } else { vec![word.text()] };
        for path in paths {
            if scope.path(&path)?.is_dir() {
                scope.followed_tree(&path, recursive)?;
            }
        }
    }
    Ok(())
}

/// `find`：起點之後只接受列出的條件。
pub(super) fn find(args: &[ShellWord], scope: &Scope) -> Checked {
    const ALONE: [&str; 9] = ["!", "(", ")", "-a", "-empty", "-not", "-o", "-print", "-print0"];
    const WITH_VALUE: [&str; 11] =
        ["-iname", "-ipath", "-maxdepth", "-mindepth", "-mmin", "-mtime", "-name", "-path", "-printf", "-regex", "-size"];
    let args = texts(args);
    let starts = args.iter().take_while(|a| !a.starts_with('-') && !matches!(a.as_str(), "!" | "(" | ")" | ",")).count();
    args[..starts].iter().try_for_each(|a| scope.path(a).map(drop))?;
    let mut rest = args[starts..].iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            a if ALONE.contains(&a) || a == "-prune" => {}
            a if WITH_VALUE.contains(&a) || a == "-type" => {
                rest.next().ok_or("find without a value")?;
            }
            "-newer" => scope.path(rest.next().ok_or("find without a value")?).map(drop)?,
            _ => return Err(format!("find {arg}")),
        }
    }
    Ok(())
}

/// `jq`：過濾器不得讀取環境變數或載入模組。
pub(super) fn jq(args: &[ShellWord], scope: &Scope) -> Checked {
    let parsed = options::parse(args, &Spec { flags: "cenrsS", ..Spec::NONE })?;
    let Some((filter, files)) = parsed.operands.split_first() else { return refuse("jq without a filter") };
    let filter = filter.text().to_lowercase();
    if let Some(word) = ["env", "input_filename", "import", "include", "modulemeta"].iter().find(|w| filter.contains(**w)) {
        return Err(format!("jq filter with {word}"));
    }
    files.iter().try_for_each(|w| scope.content(&w.text()))
}

pub(super) fn ls(parsed: &Parsed, _: &Scope) -> Checked {
    let follows = parsed.has(&["L", "dereference"]) && parsed.has(&["R", "recursive"]);
    if follows { refuse("ls -R -L follows links") } else { Ok(()) }
}

pub(super) fn no_args(args: &[ShellWord], _: &Scope) -> Checked {
    if args.is_empty() { Ok(()) } else { refuse("arguments are not accepted") }
}

pub(super) fn no_operands(parsed: &Parsed, _: &Scope) -> Checked {
    if parsed.operands.is_empty() { Ok(()) } else { refuse("file arguments are not accepted") }
}

/// `printf -v` 會設定變數。
pub(super) fn printf(args: &[ShellWord], _: &Scope) -> Checked {
    let first = args.first().map(ShellWord::text).unwrap_or_default();
    if first.starts_with('-') && first != "--" { refuse("printf with an option") } else { Ok(()) }
}

/// `ps`：`e` 會列出其他行程的環境變數。
pub(super) fn ps(args: &[ShellWord], _: &Scope) -> Checked {
    let args = texts(args);
    let bsd = args.iter().any(|a| !a.starts_with('-'));
    let shows = |a: &String| a.contains('E') || a.to_lowercase().contains("env") || (bsd && a.contains('e'));
    if args.iter().any(shows) { refuse("ps may show environment variables") } else { Ok(()) }
}

/// `sed`：`-n` 加行號與 `p`，或沒有檔名時的單一 `s/…/…/`。
pub(super) fn sed(args: &[ShellWord], scope: &Scope) -> Checked {
    let args = texts(args);
    let quiet = args.first().is_some_and(|a| a == "-n");
    let Some((script, files)) = args[usize::from(quiet)..].split_first() else { return refuse("sed without a script") };
    if files.is_empty() && is_substitution(script) {
        return Ok(());
    }
    if !quiet || !script.split(';').all(prints_lines) || files.iter().any(|f| f.starts_with('-')) {
        return refuse("sed script is not limited to printing lines");
    }
    files.iter().try_for_each(|f| scope.content(f))
}

/// `3p`、`1,5p`、`p`。
fn prints_lines(command: &str) -> bool {
    let Some(address) = command.strip_suffix('p') else { return false };
    let number = |n: &str| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
    address.is_empty() || address.split_once(',').map_or(number(address), |(from, to)| number(from) && number(to))
}

/// 恰有三個未跳脫的 `/`，之後只有 `g`、`p`、`i` 與數字。各版本對 `[/]` 的讀法不同，但分隔的
/// `/` 只會更少，結果是語法錯誤。
fn is_substitution(script: &str) -> bool {
    let Some(body) = script.strip_prefix("s/").filter(|b| !b.contains('\n')) else { return false };
    let mut parts = 0;
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.next().is_none() => return false,
            '/' => {
                parts += 1;
                if parts == 2 {
                    break;
                }
            }
            _ => {}
        }
    }
    parts == 2 && chars.as_str().chars().all(|c| matches!(c, 'g' | 'p' | 'i') || c.is_ascii_digit())
}

/// `test`、`[`：bash 的 `-v` 會執行陣列索引中的命令，只接受列出的運算子。
pub(super) fn test(args: &[ShellWord], scope: &Scope) -> Checked {
    const OPERATORS: [&str; 32] = [
        "-a", "-b", "-c", "-d", "-e", "-ef", "-eq", "-f", "-g", "-ge", "-gt", "-h", "-k", "-L", "-le", "-lt", "-n", "-ne", "-nt", "-o", "-O",
        "-G", "-ot", "-p", "-r", "-s", "-S", "-t", "-u", "-w", "-x", "-z",
    ];
    for arg in texts(args) {
        let odd = arg == "==" || (arg.starts_with('-') && arg.contains(|c: char| c.is_alphabetic()) && !OPERATORS.contains(&arg.as_str()));
        if odd {
            return Err(format!("test {arg}"));
        }
        // 分不出字串與檔案時一律當成檔案
        scope.path(&arg)?;
    }
    Ok(())
}

/// `[ … ]`：結尾必須是 `]`。
pub(super) fn bracket(args: &[ShellWord], scope: &Scope) -> Checked {
    match args.split_last() {
        Some((last, rest)) if last.text() == "]" => test(rest, scope),
        _ => refuse("[ without ]"),
    }
}

/// `node`、`python3`：唯一的引數是 `--version`。
pub(super) fn version(args: &[ShellWord], _: &Scope) -> Checked {
    if texts(args) == ["--version"] { Ok(()) } else { refuse("only --version is accepted") }
}

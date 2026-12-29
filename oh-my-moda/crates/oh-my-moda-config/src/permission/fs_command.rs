//! acceptEdits 自動放行的 Bash fs 指令判斷（FR-153-05；D-134 依符號連結實際指向判斷）。
//!
//! 所有路徑引數以 `resolve_path` 解析後都在工作目錄內才放行；無法確定實際寫到哪裡的
//! 寫法（萬用字元、遞迴複製到既有項目…）走核准流程。
//!
//! D-140：指令不得夾帶其他命令，所以雙引號內有展開、指令不是來自工作目錄外的 PATH、
//! sed 選項或腳本看不懂時也走核准流程。

use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::resolve::resolve_path;
use super::{path_within, sed, ToolClass};
use crate::bash_words::{Quote, Word};
use crate::command_path::runs_outside_dirs;

/// acceptEdits 自動放行的 fs 指令集（FR-153-05，PM 裁決 6）。
const FS_COMMANDS: &[&str] = &["mkdir", "touch", "mv", "cp", "rm", "rmdir", "sed", "ln"];

/// `name`（去掉目錄的小寫名稱）是否為清單中的檔案指令。
pub(super) fn is_listed(name: &str) -> bool {
    FS_COMMANDS.contains(&name)
}

/// 判斷結果；依嚴格程度排序，多個引數取最嚴格者。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Verdict {
    Within,
    NeedsApproval,
    Unresolvable(PathBuf),
}

/// 一個引數的內容；`bare[i]` 表示第 i 個位元組未加引號。
pub(super) struct Arg {
    text: String,
    bare: Vec<bool>,
}

impl Arg {
    pub(super) fn new(word: &Word) -> Self {
        let bare = word.segments.iter().flat_map(|s| std::iter::repeat_n(s.quote == Quote::None, s.text.len()));
        Arg { text: word.text(), bare: bare.collect() }
    }

    pub(super) fn piece(&self) -> Piece<'_> {
        Piece { text: &self.text, bare: &self.bare }
    }
}

/// 引數的一部分（例如 `-tDIR` 的 `DIR`），保留引號資訊。
#[derive(Clone, Copy)]
pub(super) struct Piece<'a> {
    pub(super) text: &'a str,
    bare: &'a [bool],
}

impl<'a> Piece<'a> {
    fn split_at(self, i: usize) -> (Self, Self) {
        let (text, bare) = (self.text.split_at(i), self.bare.split_at(i));
        (Piece { text: text.0, bare: bare.0 }, Piece { text: text.1, bare: bare.1 })
    }

    /// 從第 `i` 個位元組開始的部分。
    pub(super) fn from(self, i: usize) -> Self {
        self.split_at(i).1
    }

    /// 是否含未加引號的萬用字元。
    fn wild(self) -> bool {
        self.text.bytes().zip(self.bare).any(|(b, bare)| *bare && matches!(b, b'*' | b'?' | b'['))
    }

    /// 開頭是否為未加引號的 `~`。
    pub(super) fn tilde(self) -> bool {
        self.text.starts_with('~') && self.bare[0]
    }
}

/// 引數可能代表的路徑。未加引號的 `~`／`~/` 展開成家目錄，並保留字面路徑（例如 `-t~/x`
/// 的 `~` 不展開），兩者都要在範圍內；`~user` 等其他寫法無法確定指向，回空清單。
fn candidates(arg: Piece, home: Option<&Path>) -> Vec<PathBuf> {
    let literal = PathBuf::from(arg.text);
    if !arg.tilde() {
        return vec![literal];
    }
    let rest = &arg.text[1..];
    match home {
        Some(h) if rest.is_empty() => vec![h.to_path_buf(), literal],
        Some(h) if rest.starts_with('/') => vec![h.join(rest.trim_start_matches('/')), literal],
        _ => Vec::new(),
    }
}

/// cp／mv／ln 的命令列（其他指令只用到 `operands`）。
#[derive(Default)]
struct Parsed<'a> {
    operands: Vec<Piece<'a>>,
    /// `-t`／`--target-directory` 的值。
    targets: Vec<Piece<'a>>,
    recursive: bool,
    /// `-T`／`--no-target-directory`。
    no_target_dir: bool,
    /// cp `--parents`：目的地下會重建來源的整段路徑。
    parents: bool,
    wildcard_flag: bool,
}

/// GNU 長選項可縮寫：`name` 是否為 `full` 的前綴。
fn abbreviates(name: &str, full: &str) -> bool {
    !name.is_empty() && full.starts_with(name)
}

fn parse<'a>(base: &str, args: &[Piece<'a>]) -> Parsed<'a> {
    let mut p = Parsed::default();
    let copies = matches!(base, "cp" | "mv" | "ln");
    let mut it = args.iter().copied();
    while let Some(arg) = it.next() {
        let a = arg.text;
        if a == "--" {
            p.operands.extend(it);
            break;
        }
        if !a.starts_with('-') || a == "-" {
            p.operands.push(arg);
            continue;
        }
        p.wildcard_flag |= arg.wild();
        if !copies {
            // 其他指令的旗標：分開寫的值會被當成一般參數檢查路徑
            continue;
        }
        if let Some(long) = a.strip_prefix("--") {
            let (name, value) = match long.find('=') {
                Some(i) => (&long[..i], Some(arg.from(2 + i + 1))),
                None => (long, None),
            };
            if abbreviates(name, "target-directory") {
                p.targets.extend(value.or_else(|| it.next()));
            } else if value.is_none() && ["suffix", "sparse", "no-preserve"].iter().any(|f| abbreviates(name, f)) {
                // `--no` 開頭有歧義的縮寫 cp 會拒絕執行，不必區分
                it.next();
            }
            p.recursive |= abbreviates(name, "recursive") || abbreviates(name, "archive");
            p.no_target_dir |= abbreviates(name, "no-target-directory");
            p.parents |= abbreviates(name, "parents");
            continue;
        }
        for (i, c) in a.char_indices().skip(1) {
            match c {
                'r' | 'R' | 'a' => p.recursive = true,
                'T' => p.no_target_dir = true,
                't' | 'S' => {
                    // 取值旗標：其餘字元或下一個引數是它的值
                    let rest = arg.from(i + 1);
                    let value = if rest.text.is_empty() { it.next() } else { Some(rest) };
                    if c == 't' {
                        p.targets.extend(value);
                    }
                    break;
                }
                _ => {}
            }
        }
    }
    p
}

struct Checker<'a> {
    cwd: &'a Path,
    home: Option<&'a Path>,
    dirs: &'a [PathBuf],
}

impl Checker<'_> {
    fn path(&self, path: &Path) -> Verdict {
        match resolve_path(path, self.cwd) {
            None => Verdict::Unresolvable(self.cwd.join(path)),
            Some(r) if self.dirs.iter().any(|d| path_within(&r, d)) => Verdict::Within,
            Some(_) => Verdict::NeedsApproval,
        }
    }

    fn arg(&self, arg: Piece) -> Verdict {
        if arg.wild() {
            return Verdict::NeedsApproval;
        }
        let paths = candidates(arg, self.home);
        paths.iter().map(|p| self.path(p)).max().unwrap_or(Verdict::NeedsApproval)
    }

    /// `rm` 的引數：萬用字元只在最後一個元件時，刪的是上層目錄裡的項目，檢查上層目錄即可。
    fn rm_arg(&self, arg: Piece) -> Verdict {
        let (parent, last) = arg.split_at(arg.text.rfind('/').map_or(0, |i| i + 1));
        if last.wild() { self.arg(parent) } else { self.arg(arg) }
    }

    /// cp 目的地是既存目錄時，實際寫入「目的地／來源名稱」。
    fn cp_into(&self, dest: Piece, sources: &[Piece], p: &Parsed) -> Verdict {
        let mut worst = Verdict::Within;
        for dest in candidates(dest, self.home) {
            let Some(dir) = resolve_path(&dest, self.cwd).filter(|d| d.is_dir()) else { continue };
            if p.recursive && p.no_target_dir {
                return Verdict::NeedsApproval; // 直接併入既存目錄
            }
            for source in sources.iter().flat_map(|s| candidates(*s, self.home)) {
                let source = source.to_string_lossy();
                let name = source.trim_end_matches('/').rsplit('/').next().unwrap_or("");
                let target = dir.join(name);
                let missing = matches!(std::fs::symlink_metadata(&target), Err(e) if e.kind() == ErrorKind::NotFound);
                if p.recursive && !missing {
                    worst = worst.max(Verdict::NeedsApproval);
                }
                worst = worst.max(self.path(&target));
            }
        }
        worst
    }
}

fn verdict(base: &str, args: &[Piece], ck: &Checker) -> Verdict {
    let p = parse(base, args);
    let mut worst = Verdict::Within;
    let sed_risky = base == "sed" && !sed::is_safe(args);
    if p.wildcard_flag || p.parents || sed_risky {
        worst = Verdict::NeedsApproval;
    }
    for a in p.operands.iter().chain(&p.targets) {
        worst = worst.max(if base == "rm" { ck.rm_arg(*a) } else { ck.arg(*a) });
    }
    if base == "cp" {
        if p.targets.is_empty() {
            if let Some((dest, sources)) = p.operands.split_last() {
                worst = worst.max(ck.cp_into(*dest, sources, &p));
            }
        }
        for dest in &p.targets {
            worst = worst.max(ck.cp_into(*dest, &p.operands, &p));
        }
    }
    worst
}

/// 分類一個已斷詞的 Bash 命令：指令依 PATH 找到的執行檔在工作目錄外，且所有路徑引數都在
/// 工作目錄（cwd、`--add-dir`、`additionalDirectories`）內 → `FsCommandInCwd`；有路徑無法
/// 解析 → `UnresolvablePath`；其餘（含非 fs 指令）→ `Other`。
pub fn classify_fs_command(words: &[Word], cwd: &Path, home: Option<&Path>) -> ToolClass {
    let posix = std::env::var_os("POSIXLY_CORRECT").is_some();
    classify_with_env(words, cwd, home, std::env::var_os("PATH").as_deref(), posix)
}

/// `posix`：環境有 `POSIXLY_CORRECT` 時，GNU 工具遇到第一個非選項引數就停止解析選項，這裡的
/// 解析不再適用（例如 `sed '<腳本>' -e p` 的第一個引數會成為腳本），一律走核准流程（D-135）。
fn classify_with_env(words: &[Word], cwd: &Path, home: Option<&Path>, path: Option<&OsStr>, posix: bool) -> ToolClass {
    if posix {
        return ToolClass::Other;
    }
    let Some((cmd, args)) = words.split_first() else { return ToolClass::Other };
    let name = cmd.text();
    if !FS_COMMANDS.contains(&name.as_str()) {
        return ToolClass::Other;
    }
    // 雙引號內的 `$`、反引號即使已跳脫也走核准流程（D-140 驗收）
    let mut segments = words.iter().flat_map(|w| &w.segments);
    if segments.any(|s| s.quote == Quote::Double && s.text.contains(['$', '`'])) {
        return ToolClass::Other;
    }
    let dirs = crate::block::working_directories(cwd);
    // 沒有 bash 時命令由 `sh -c` 執行，`sh` 本身也依 PATH 尋找（D-225）；選用 bash 時照樣檢查，較嚴
    if ["sh", name.as_str()].iter().any(|n| !runs_outside_dirs(n, path, cwd, &dirs)) {
        return ToolClass::Other;
    }
    let args: Vec<Arg> = args.iter().map(Arg::new).collect();
    let args: Vec<Piece> = args.iter().map(Arg::piece).collect();
    // 上面的程式位置檢查涵蓋所有工作目錄；寫入的目標只能在可寫的工作目錄內（D-237）
    let dirs = crate::block::writable_directories(cwd);
    match verdict(&name, &args, &Checker { cwd, home, dirs: &dirs }) {
        Verdict::Within => ToolClass::FsCommandInCwd,
        Verdict::NeedsApproval => ToolClass::Other,
        Verdict::Unresolvable(path) => ToolClass::UnresolvablePath(path),
    }
}

/// 命令是否屬於「工作目錄內 fs 指令」。
pub fn fs_command_in_cwd(words: &[Word], cwd: &Path, home: Option<&Path>) -> bool {
    classify_fs_command(words, cwd, home) == ToolClass::FsCommandInCwd
}

#[cfg(all(test, unix))]
mod tests;

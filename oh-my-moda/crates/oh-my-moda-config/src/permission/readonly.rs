//! 唯讀的 Bash 命令（D-172；REQ-304 A 階段，不含 `git`）。
//!
//! 白名單：命令、選項、語法與路徑都確定只讀取工作目錄才算唯讀，其餘一律回原因，由呼叫端照原流程
//! 詢問。判定只減少詢問，不是安全邊界；判定之後檔案才被換掉的情況不處理，與其他路徑判定相同。
//!
//! - `syntax`：接受的語法；`commands`：命令清單；`options`：選項；`special`：有自己語法的命令。
//! - `builtins`：引數沒有副作用的內建命令，與 allow 規則共用。
//! - `files`：路徑、萬用字元與 `Read(路徑)` 規則；`locate`：環境變數與命令的實際位置。

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::bash_script::{ShellKind, ShellWord};
use crate::path_rules::{has_unclear_read_rule, Restrictions, Roots};
use crate::settings::PermissionsSettings;
use crate::shell::{self, bashrc_snapshot};
use crate::terminal_chars::is_hidden;

pub(crate) mod builtins;
mod commands;
mod files;
mod git;
mod locate;
mod options;
mod ps;
mod special;
mod syntax;

use commands::{Args, Row};
use files::Scope;
use syntax::{Join, Stage};

/// 不是唯讀的原因；供除錯記錄。
pub type Refusal = String;
type Checked<T = ()> = Result<T, Refusal>;

/// 較長的命令不判定。
const MAX_CHARS: usize = 10_000;

/// 判定需要的環境。
pub struct Place<'a> {
    pub cwd: &'a Path,
    /// 工作目錄（已解析連結）。
    pub dirs: &'a [PathBuf],
    /// 執行命令時的環境變數。
    pub vars: &'a HashMap<String, OsString>,
    /// deny、ask 的檔案規則。
    pub rules: Option<&'a Restrictions>,
    /// 有看不懂的 `Read(…)` 規則。
    pub unclear_rules: bool,
    /// 前面的命令可能已改動檔案：路徑引數無法判定，只接受沒有路徑的命令。
    pub changed: bool,
    /// `blockReadsOutsideWorkingDirectories` 生效（REQ-172）：repo 根目錄不在工作目錄內時，整個 repo 的範圍不唯讀。
    pub block_reads: bool,
    /// 在 macOS 上執行：同名程式的選項不同，用另一份命令清單（D-272）。
    pub macos: bool,
}

/// `command` 是否確定只讀取工作目錄內的檔案；不執行任何命令。
pub fn judge(command: &str, place: &Place) -> Checked {
    if command.chars().count() > MAX_CHARS {
        return Err(format!("longer than {MAX_CHARS} characters"));
    }
    // 畫面與實際內容不同，須由使用者看過
    if command.contains(is_hidden) {
        return Err("control or invisible character".to_string());
    }
    // FR-320-12：使用者寫的別名或函式名稱不得被判定為唯讀（展開後才是實際命令）。
    if shell::current().kind() == ShellKind::Bash {
        if let Some(name) = first_command_name(command) {
            if let Some(snapshot) = bashrc_snapshot(shell::current()).as_ref() {
                let is_alias_or_func = snapshot.aliases.iter().any(|(n, _)| n == &name)
                    || snapshot.functions.iter().any(|n| n == &name);
                if is_alias_or_func {
                    return Err(format!("{name} 是別名或函式，不判定為唯讀"));
                }
            }
        }
    }
    let home = locate::home(place.vars);
    let pipelines = syntax::pipelines(command, home.as_deref())?;
    locate::check_shell(place)?;
    let mut scope = Scope::new(place);
    let stages = || pipelines.iter().flat_map(|p| &p.stages);
    // `git` 與改到其他目錄的 `cd` 併用時不是唯讀，不論先後（FR-304-12）
    let git_here = stages().any(|s| locate::unwrap(&s.words, &scope).is_ok_and(|(words, _)| git::is_git(words)));
    if git_here && stages().any(|s| s.name() == "cd" && !git::cd_here(&s.words[1..], place.cwd)) {
        return Err("cd to another directory together with git".to_string());
    }
    if stages().any(|s| s.name() == "cd") && stages().any(|s| !s.inputs.is_empty()) {
        return Err("cd together with a redirection".to_string());
    }
    // `cd` 不一定執行時，之後的命令可能在任一個目錄
    let mut places = vec![scope.dir.clone()];
    for pipeline in &pipelines {
        let mut moved = None;
        for dir in &places {
            scope.dir.clone_from(dir);
            for (i, stage) in pipeline.stages.iter().enumerate() {
                if let Some(to) = check_stage(stage, i > 0, &scope)? {
                    if pipeline.stages.len() > 1 {
                        return Err("cd in a pipeline".to_string());
                    }
                    moved = Some(to);
                }
            }
        }
        if let Some(to) = moved {
            if places.len() > 1 {
                return Err("cd from an uncertain directory".to_string());
            }
            if pipeline.join == Join::Always {
                places.clear();
            }
            places.push(to);
        }
    }
    Ok(())
}

/// 以目前行程的環境判定；Bash 工具的子行程沿用同一份環境變數，只有 `HOME` 可能由設定檔另外指定（D-145）。
pub fn check(command: &str, permissions: &PermissionsSettings, cwd: &Path, changed: bool, roots: impl FnOnce() -> Roots) -> Checked {
    let home = crate::settings_env::settings_home().map(|home| ("HOME".to_string(), home.into()));
    let vars = std::env::vars_os().map(|(k, v)| (k.to_string_lossy().into_owned(), v)).chain(home).collect();
    let rules = Restrictions::new(permissions, roots);
    let place = Place {
        cwd,
        dirs: &crate::block::working_directories(cwd),
        vars: &vars,
        rules: rules.as_ref(),
        unclear_rules: has_unclear_read_rule(permissions),
        changed,
        block_reads: crate::block::reads_blocked(),
        macos: cfg!(target_os = "macos"),
    };
    judge(command, &place)
}

/// 環境中有匯出的同名函式；`sh` 是 bash 時會在目前的 shell 執行它。
pub fn is_exported_function(name: &str) -> bool {
    locate::is_function(name, &std::env::vars_os().map(|(k, v)| (k.to_string_lossy().into_owned(), v)).collect())
}

/// 判定一個簡單命令；`cd` 時回傳新的目錄。`piped` 表示標準輸入來自前一個命令。
fn check_stage(stage: &Stage, piped: bool, scope: &Scope) -> Checked<Option<files::Dir>> {
    stage.inputs.iter().try_for_each(|path| scope.content(&path.text()))?;
    let (words, builtin) = locate::unwrap(&stage.words, scope)?;
    let (name, args) = (words[0].text(), &words[1..]);
    if name == "cd" && builtin {
        return special::cd(args, scope).map(Some);
    }
    let row = commands::find(&name, scope.place.macos).ok_or_else(|| format!("{name} is not a known read-only command"))?;
    if !(builtin && row.builtin) {
        scope.outside(&name)?;
    }
    if let Some(var) = row.env.iter().find(|v| scope.place.vars.contains_key(**v)) {
        return Err(format!("{var} changes what {name} does"));
    }
    // 會從 `@檔案` 讀入選項，選項的值與 `--` 之後也一樣（FR-304-18）
    if name == "strings" && args.iter().any(|w| w.text().starts_with('@')) {
        return Err("strings @file reads options from a file".to_string());
    }
    if row.builtin {
        builtins::check(&name, args)?;
    }
    check_wild(row, args, scope)?;
    if let (true, Args::Files(spec) | Args::Search(spec)) = (scope.place.macos, &row.args) {
        commands::macos::check_order(&name, args, spec)?;
    }
    match &row.args {
        Args::Free => Ok(()),
        Args::Files(spec) => {
            let parsed = options::parse(args, spec)?;
            (row.check)(&parsed, scope)?;
            let read = |w: &ShellWord| if row.reads { scope.content(&w.text()) } else { scope.path(&w.text()).map(drop) };
            parsed.paths.iter().try_for_each(|w| scope.content(&w.text()))?;
            parsed.operands.iter().try_for_each(read)
        }
        Args::Search(spec) => search(row, &options::parse(args, spec)?, piped && !stage.stdin_redirected, scope),
        Args::Own(check) => check(args, scope),
    }
    .map(|()| None)
}

/// 未加引號的萬用字元：只有清單標示的命令接受，而且每個展開結果都要在範圍內，也不能被當成選項。
/// 只能是檔案引數，由 `options::parse` 檢查；`grep --include=*.rs` 這類選項例外，展開結果仍是同一個選項，但路徑照樣檢查。
fn check_wild(row: &Row, args: &[ShellWord], scope: &Scope) -> Checked {
    let keeps = |text: &str| matches!(&row.args, Args::Files(spec) | Args::Search(spec) if spec.keeps_option(text));
    for word in args.iter().filter(|w| w.is_wild()) {
        if !row.glob {
            return Err(format!("{} with an unquoted wildcard", row.name));
        }
        if row.reads && scope.place.unclear_rules {
            return Err("wildcard with a Read rule that cannot be understood".to_string());
        }
        let keeps = keeps(&word.text());
        for path in scope.expand(word)? {
            if (path.starts_with('-') && !keeps) || (row.name == "strings" && path.starts_with('@')) {
                return Err(format!("wildcard matches {path}, which would be an option"));
            }
            if row.reads { scope.content(&path)? } else { scope.path(&path).map(drop)? }
        }
    }
    Ok(())
}

/// 命令的第一個字詞，去掉包圍引號（別名／函式名稱的比對用）。
fn first_command_name(command: &str) -> Option<String> {
    command.split_whitespace().next().map(|w| w.trim_matches(|c| c == '\'' || c == '"').to_string())
}

/// `grep`、`rg`：樣式已由 `options` 分開；遞迴時讀取目錄下的所有檔案。`reads_pipe` 表示標準輸入確定是管線。
fn search(row: &Row, parsed: &options::Parsed, reads_pipe: bool, scope: &Scope) -> Checked {
    parsed.paths.iter().try_for_each(|w| scope.content(&w.text()))?;
    let files = &parsed.operands;
    files.iter().try_for_each(|w| scope.content(&w.text()))?;
    let always = row.name == "rg";
    if !always && !parsed.has(&["r", "recursive"]) {
        return Ok(());
    }
    // `rg` 沒有路徑時，標準輸入是管線就讀它；`grep -r` 一律讀目前目錄
    if files.is_empty() && !(always && reads_pipe) {
        return scope.tree(".");
    }
    for word in files {
        // 萬用字元可能展開成目錄
        let paths = if word.is_wild() { scope.expand(word)? } else { vec![word.text()] };
        for path in paths {
            if scope.path(&path)?.is_dir() {
                scope.tree(&path)?;
            }
        }
    }
    Ok(())
}

#[cfg(all(test, unix))]
pub(crate) mod tests;

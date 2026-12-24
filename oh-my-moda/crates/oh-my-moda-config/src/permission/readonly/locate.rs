//! 環境變數與命令的實際位置（FR-304-06）。每次重新尋找，不快取：前一個工具呼叫可能剛寫入同名檔。

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::path::{Component, Path};

use super::files::Scope;
use super::{Checked, Place};
use crate::bash_script::ShellWord;
use crate::command_path::find_command;
use crate::permission::path_within;
use crate::permission::resolve::walk;

/// 會改變 shell 展開或各命令選項讀法的環境變數。
const SHELL_VARS: [&str; 4] = ["BASHOPTS", "GLOBIGNORE", "POSIXLY_CORRECT", "SHELLOPTS"];

/// `$HOME`、`~` 的值；含空白、萬用字元等會再被 shell 處理的字元時不使用。
pub(super) fn home(vars: &HashMap<String, OsString>) -> Option<String> {
    let home = vars.get("HOME")?.to_str()?;
    let plain = home.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+@".contains(c));
    (plain && home.starts_with('/')).then(|| home.to_string())
}

/// 執行命令的 `sh` 本身，以及會改變所有命令的環境變數。
pub(super) fn check_shell(place: &Place) -> Checked {
    if let Some(var) = SHELL_VARS.iter().find(|v| place.vars.contains_key(**v)) {
        return Err(format!("{var} is set"));
    }
    outside("sh", place)
}

/// 去掉 `command` 與 `timeout <數字>`；回傳其餘字詞，以及名稱能否是 shell 內建命令。
pub(super) fn unwrap<'w>(mut words: &'w [ShellWord], scope: &Scope) -> Checked<(&'w [ShellWord], bool)> {
    let (mut builtin, place) = (true, scope.place);
    if name(words, place)? == "command" {
        words = &words[1..];
    }
    if name(words, place)? == "timeout" {
        scope.outside("timeout")?;
        let seconds = words.get(1).map(ShellWord::text).unwrap_or_default();
        if seconds.is_empty() || !seconds.chars().all(|c| c.is_ascii_digit()) {
            return Err("timeout with options".to_string());
        }
        (words, builtin) = (&words[2..], false);
        name(words, place)?;
    }
    Ok((words, builtin))
}

/// 命令名稱；不接受展開後才知道的名稱與被匯出函式取代的命令。
fn name(words: &[ShellWord], place: &Place) -> Checked<String> {
    let word = words.first().ok_or("no command name")?;
    let name = word.text();
    if word.is_wild() && name != "[" {
        return Err("command name with a wildcard".to_string());
    }
    if is_function(&name, place.vars) {
        return Err(format!("{name} is an exported shell function"));
    }
    Ok(name)
}

/// 環境中是否有匯出的同名函式。`sh` 是 bash 時會執行它，內建命令也會被取代；舊版直接以名稱匯出。
pub(super) fn is_function(name: &str, vars: &HashMap<String, OsString>) -> bool {
    let exported = ["%%", "()"].iter().any(|end| vars.contains_key(&format!("BASH_FUNC_{name}{end}")));
    exported || vars.get(name).is_some_and(|v| v.to_string_lossy().starts_with("()"))
}

/// `name` 依 PATH 執行的檔案必須在工作目錄外，經過的符號連結也是。
pub(super) fn outside(name: &str, place: &Place) -> Checked {
    let inside = || format!("{name} may run a file from the working directory");
    if name.is_empty() || name.contains('/') {
        return Err("command name with a path".to_string());
    }
    let path = place.vars.get("PATH").ok_or("PATH is not set")?;
    // 前面的命令可能剛把同名檔寫進 PATH 中的目錄（目錄也可能剛建立），現在找到的檔案不算數
    let writable = |dir: &Path| !dir.is_absolute() || dir.components().any(|c| c == Component::ParentDir) || touches(dir, place);
    if place.changed && std::env::split_paths(path).any(|dir| writable(&dir)) {
        return Err(format!("an earlier command may have replaced {name}"));
    }
    for dir in std::env::split_paths(path) {
        if !dir.is_absolute() {
            return Err(inside());
        }
        let Some(file) = find_command(name, dir.as_os_str(), place.cwd) else { continue };
        return if touches(&file, place) { Err(inside()) } else { Ok(()) };
    }
    Err(format!("{name} was not found"))
}

/// `path` 本身、途中的每個連結或實際位置在工作目錄內；無法解析時也算。
fn touches(path: &Path, place: &Place) -> bool {
    let Ok(walk) = walk(path, place.cwd, &BTreeMap::new()) else { return true };
    let within = |p: &Path| place.dirs.iter().any(|d| path_within(p, d));
    within(path) || within(&walk.path) || walk.links.iter().any(|(link, _)| within(link))
}

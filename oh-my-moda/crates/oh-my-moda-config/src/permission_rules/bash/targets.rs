//! 命令存取的檔案（FR-153-35、36）：`tee` 的目標、`<` 的來源，以及 acceptEdits 免詢問的檔案命令。

use super::segment::{assignment, base_name};
use super::writes::{self, Place};
use super::{short, variants::contents};
use crate::bash_script::{ShellWord, Token};
use crate::bash_words::split_words;
use crate::path_rules::{self, AccessKind, FileAccess};
use crate::permission::fs_command_in_cwd;
use crate::permission::scope::within_working_directories;
use crate::permission_rules::RuleDecision;

/// `find` 會執行命令、刪除或寫檔的動作；帶 `*` 的規則不放行。
pub(super) fn find_action(words: &[Token]) -> Option<&str> {
    let acts = |arg: &str| {
        matches!(arg, "-exec" | "-execdir" | "-ok" | "-okdir" | "-delete" | "-fls") || arg.starts_with("-fprint") || arg.starts_with("-files0-from")
    };
    words[1..].iter().map(|w| w.plain.as_str()).find(|arg| acts(arg))
}

/// `tee` 寫入的每個檔案都要在工作目錄內且不受保護，或有 `Edit` 規則核准；`linked` 時只看規則。`words` 從 `tee` 開始。
pub(super) fn approve_tee(words: &[Token], parsed: &[ShellWord], (moved, linked): (bool, bool), place: Option<&Place>) -> Result<(), String> {
    let place = place.map(|p| Place { accept_edits: !linked, ..*p });
    let mut options = true;
    for (token, word) in words.iter().zip(parsed).skip(1) {
        if options && token.plain == "--" {
            options = false;
        } else if !options || !token.plain.starts_with('-') || token.plain == "-" {
            writes::approve(word, moved, place.as_ref())?;
        }
    }
    Ok(())
}

/// `<` 的來源在工作目錄內，或有 `Read` 規則核准；`linked` 表示路徑可能經由剛建立的連結指到外面，此時只看規則。`place` 須保留 `Read(路徑)` 規則。
pub(super) fn approve_read(source: &ShellWord, moved: bool, linked: bool, place: Option<&Place>) -> Result<(), String> {
    let text = source.text();
    if text == "/dev/null" {
        return Ok(());
    }
    if writes::is_uncertain(source) {
        return Err("`<` 讀取的檔案含變數、萬用字元或 `~`，無法事先判定，allow 規則不放行".to_string());
    }
    if moved {
        return Err(format!("同一個命令先執行了 `cd`，讀取「{}」不能由 allow 規則放行", short(&text)));
    }
    let needed = || format!("讀取工作目錄外的「{}」另需核准；可加上 Read 的 allow 規則", short(&text));
    let place = place.ok_or_else(needed)?;
    let path = writes::resolved(&text, place).ok_or_else(needed)?;
    let access = FileAccess { kind: AccessKind::Read, raw: &text, path: &path };
    match path_rules::evaluate(place.permissions, "Read", &access, place.roots) {
        RuleDecision::Allow(_) => Ok(()),
        RuleDecision::Unmatched if !linked && within_working_directories(&path, place.cwd) => Ok(()),
        RuleDecision::Unmatched if linked => Err(format!("前面的命令可能建立了連結，讀取「{}」另需核准；可加上 Read 的 allow 規則", short(&text))),
        RuleDecision::Unmatched | RuleDecision::Ask(_) | RuleDecision::Deny(_) => Err(needed()),
    }
}

/// acceptEdits 免詢問的檔案命令；`segment` 是這一段的原文。
pub(super) fn is_file_command(segment: &str, place: Option<&Place>) -> bool {
    let Some(place) = place.filter(|p| p.accept_edits) else { return false };
    let home = crate::settings_env::command_home();
    split_words(segment).is_ok_and(|words| fs_command_in_cwd(&words, place.cwd, home.as_deref()))
}

/// 執行後，原本在工作目錄內的路徑可能經由連結指到外面：搬移、建立連結，或複製整個目錄。
/// `words` 是去掉前綴的命令。
pub(super) fn may_add_links(words: &[Token]) -> bool {
    let plain = |w: &Token| contents(w).0;
    let Some(name) = words.iter().position(|w| assignment(&w.raw).is_none()) else { return false };
    let words = &words[name..];
    match base_name(&words[0].plain) {
        "mv" | "ln" => true,
        "cp" => words[1..].iter().any(|w| plain(w).starts_with('-')),
        _ => false,
    }
}

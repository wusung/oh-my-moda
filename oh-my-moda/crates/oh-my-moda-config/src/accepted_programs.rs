//! `ommd accept-program` 允許清單（REQ-108 / AC-108-01）。
//!
//! 資料模型與讀取由 CLI（寫入）與 agent 權限閘門（讀取）共用：
//! - 檔案：`OMMD_ACCEPT_PROGRAM_DATA_FILE` > `~/.moda/accepted-programs.json`。
//! - Bash 呼叫時 [`check_command`] 解析命令中每一段的程式，解析成絕對路徑後比對清單，
//!   並核對檔案大小與 SHA-256：全部受理且相符 → [`Verdict::Accepted`]（閘門視同 allow 規則）；
//!   任一已受理程式自受理後變更 → [`Verdict::Changed`]（閘門拒絕，請使用者重新受理）；
//!   其餘 → [`Verdict::NotAccepted`]（照一般權限流程）。
//!
//! 命令切段為保守詞法切分（不理會引號），只以 shell 的詞分隔字元（空白、tab）分詞。
//! 閘門以字面路徑核對程式，但 shell 執行前會做變數、`~`、glob、引號、反斜線等展開，
//! 核對的檔案與實際執行的檔案可能不同；所以程式 token 必須是純字面（[`is_literal_program`]：
//! 只含英數與 `/._+,:@%-`），否則不自動放行（例：`$PWD/git`、`~/bin/git`、`'evil'/git`、`g*t`）。
//! 相對路徑程式（`./x`、`dir/x`）只在第一段放行：前面的段（如 `cd`）可能改變目錄。
//! 含命令替換（`$(`、反引號、`${ …; }`、`<(`、`>(`）的命令不自動放行。
//! 任一段以環境變數設定（`VAR=value`）開頭的命令也不自動放行：shell 執行時會套用
//! `PATH=`、`LD_PRELOAD=`、`DYLD_*` 等設定，實際執行的程式／載入的程式碼可能不是核對過的檔案。

use crate::json_object::{self, JsonError};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// 預設檔名（位於 `~/.moda/`）。
pub const DATA_FILE_NAME: &str = "accepted-programs.json";
/// 覆寫允許清單路徑的環境變數（測試用）。
pub const DATA_FILE_ENV: &str = "OMMD_ACCEPT_PROGRAM_DATA_FILE";

/// 允許清單單一筆記錄。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcceptedProgram {
    /// 使用者給定的路徑。
    pub path: String,
    /// 正規化後的絕對路徑（主鍵）。
    pub canonical_path: String,
    /// 程式檔案的 SHA-256 雜湊（十六進位）。
    pub hash: String,
    /// 檔案大小（位元組）。
    pub size: u64,
    /// 受理時間（UTC ISO-8601）。
    pub accepted_at: String,
}

/// 允許清單容器。
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AcceptedPrograms {
    pub programs: Vec<AcceptedProgram>,
}

/// Bash 命令對允許清單的判定結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// 未受理（或無法判定）：照一般權限流程。
    NotAccepted,
    /// 命令中每個程式都已受理且雜湊／大小相符；附受理程式的正規化路徑。
    Accepted(Vec<String>),
    /// 已受理的程式自受理後變更（大小或 SHA-256 不符）；附正規化路徑。
    Changed(String),
}

/// 允許清單檔路徑：`OMMD_ACCEPT_PROGRAM_DATA_FILE` > `~/.moda/accepted-programs.json`。
pub fn data_file() -> PathBuf {
    std::env::var(DATA_FILE_ENV)
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_default()
                .join(".moda")
                .join(DATA_FILE_NAME)
        })
}

/// 載入允許清單；檔案不存在或損壞時回傳空清單（不放行任何程式）。
pub fn load(path: &Path) -> AcceptedPrograms {
    match crate::link_registry::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => AcceptedPrograms::default(),
    }
}

/// 寫入端用的讀法（D-410）：不存在或全空白為空清單，其他讀不出清單的情況回錯，避免覆寫原內容。
pub fn load_for_update(path: &Path) -> Result<AcceptedPrograms, JsonError> {
    let root = json_object::read_object_or_empty(path)?;
    if root.is_empty() {
        return Ok(AcceptedPrograms::default());
    }
    serde_json::from_value(root.into())
        .map_err(|_| JsonError::Invalid(format!("{} 不是允許清單的格式", path.display())))
}

/// SHA-256 雜湊檔案內容（十六進位）。
pub fn hash_file(path: &Path) -> Result<String, String> {
    let bytes =
        std::fs::read(path).map_err(|e| format!("無法讀取檔案 '{}': {}", path.display(), e))?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

/// 命令切段字元（`&&`、`||`、`;`、`|`、`&`、換行）。
const SEGMENT_SEPARATORS: [char; 4] = ['\n', ';', '|', '&'];

/// `sh` 的詞分隔字元。不用 `split_whitespace`：U+00A0 等 Unicode 空白在 `sh` 是詞的一部分，
/// 若當成分隔，`evil/git<U+00A0>x` 會被核對成 `evil/git`，實際卻執行 `evil/git<U+00A0>x`。
const SHELL_BLANKS: [char; 2] = [' ', '\t'];

/// 一段命令依 `sh` 詞分隔字元切出的詞。
fn shell_words(segment: &str) -> impl Iterator<Item = &str> {
    segment.split(SHELL_BLANKS).filter(|w| !w.is_empty())
}

/// 命令中各段（以 `&&`、`||`、`;`、`|`、`&`、換行切分）的程式名稱；略過開頭的 `VAR=value`。
pub fn command_programs(command: &str) -> Vec<String> {
    command
        .split(SEGMENT_SEPARATORS)
        .filter_map(|seg| shell_words(seg).find(|tok| !is_env_assignment(tok)).map(str::to_string))
        .collect()
}

/// 是否有任一段以環境變數設定（`VAR=value`）開頭（含只有設定、沒有程式的段，如 `PATH=./x; git`）。
pub fn has_env_assignment_prefix(command: &str) -> bool {
    command
        .split(SEGMENT_SEPARATORS)
        .filter_map(|seg| shell_words(seg).next())
        .any(is_env_assignment)
}

/// 程式 token 是否為純字面（`sh` 不會改寫）：非空且只含 ASCII 英數與 `/._+,:@%-`。
/// 排除 `$`（變數展開）、`~`（家目錄展開）、`*?[]`（glob）、`{}`（brace 展開）、
/// 引號與反斜線（去引號／跳脫）、括號與重導向等 shell 語法，以及非 ASCII 字元。
pub fn is_literal_program(tok: &str) -> bool {
    !tok.is_empty() && tok.chars().all(|c| c.is_ascii_alphanumeric() || "/._+,:@%-".contains(c))
}

/// 相對路徑程式（含 `/` 但非絕對路徑）：解析結果取決於執行當下的目錄。
fn is_relative_path(tok: &str) -> bool {
    tok.contains('/') && !tok.starts_with('/')
}

/// `tok` 是否為 `VAR=value`。
pub fn is_env_assignment(tok: &str) -> bool {
    match tok.split_once('=') {
        Some((name, _)) => {
            !name.is_empty()
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && !name.starts_with(|c: char| c.is_ascii_digit())
        }
        None => false,
    }
}

/// 將程式名稱解析為正規化絕對路徑：含 `/` 時相對 `cwd`，否則依 `path_env`（PATH）搜尋。
pub fn resolve_program(name: &str, cwd: &Path, path_env: Option<&OsStr>) -> Option<PathBuf> {
    if name.contains('/') {
        return cwd.join(name).canonicalize().ok().filter(|p| p.is_file());
    }
    std::env::split_paths(path_env?)
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
        .and_then(|p| p.canonicalize().ok())
}

/// 依允許清單判定一個 Bash 命令（見模組說明）。
pub fn check_command(
    command: &str,
    cwd: &Path,
    path_env: Option<&OsStr>,
    list: &AcceptedPrograms,
) -> Verdict {
    if list.programs.is_empty() {
        return Verdict::NotAccepted;
    }
    let programs = command_programs(command);
    let mut accepted = Vec::new();
    let mut all_accepted = !programs.is_empty()
        && !["$(", "`", "<(", ">("].iter().any(|s| command.contains(s))
        && !command.match_indices("${").any(|(i, _)| crate::bash_script::is_brace_substitution(&command[i..]))
        // `{PATH}>f` 會改寫變數
        && !["}<", "}>"].iter().any(|s| command.contains(s))
        && !has_env_assignment_prefix(command);
    for (i, name) in programs.iter().enumerate() {
        // 非字面 token 以字面核對沒有意義（`sh` 實際執行的是展開後的檔案），也不解析。
        if !is_literal_program(name) || (i > 0 && is_relative_path(name)) {
            all_accepted = false;
            continue;
        }
        let resolved = resolve_program(name, cwd, path_env);
        let entry = resolved.as_ref().and_then(|p| {
            let key = p.to_string_lossy();
            list.programs.iter().find(|e| e.canonical_path == key)
        });
        match (resolved.as_ref(), entry) {
            (Some(path), Some(entry)) => {
                if !matches_entry(path, entry) {
                    return Verdict::Changed(entry.canonical_path.clone());
                }
                accepted.push(entry.canonical_path.clone());
            }
            _ => all_accepted = false,
        }
    }
    if all_accepted {
        accepted.dedup();
        Verdict::Accepted(accepted)
    } else {
        Verdict::NotAccepted
    }
}

/// 檔案目前的大小與 SHA-256 是否與受理紀錄相符（先比大小，避免不必要的雜湊）。
fn matches_entry(path: &Path, entry: &AcceptedProgram) -> bool {
    let size_ok = std::fs::metadata(path).map(|m| m.len() == entry.size).unwrap_or(false);
    size_ok && hash_file(path).map(|h| h == entry.hash).unwrap_or(false)
}

#[cfg(test)]
mod tests;

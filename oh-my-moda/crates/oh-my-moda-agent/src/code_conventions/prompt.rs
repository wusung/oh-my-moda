//! 產生程式碼慣例系統提示片段（REQ-242）。
//!
//! 對 cwd 採樣 git 管理的原始碼檔（前 N 個，受時限與數量限制，NFR-242-01），
//! 偵測專案慣例並產生寫入系統提示的段落：遵循既有縮排／命名（FR-242-01）、
//! 不自動格式化（FR-242-02）、不確定時先詢問使用者（FR-242-03）。

use std::fs;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::io::AsyncBufReadExt;

use super::indentation::indentation_votes;
use super::naming::naming_votes as naming_votes_in;
use super::votes::Votes;
use super::{CodeConventions, IndentationStyle, NamingConvention};

/// cwd 取樣的原始碼檔上限（NFR-242-01：避免偵測造成顯著延遲）。
const SAMPLE_FILE_LIMIT: usize = 20;
/// `git ls-files` 子行程的等待上限（秒）。
const GIT_WAIT_SECS: u64 = 5;
/// 視為原始碼的副檔名。
const SOURCE_EXTENSIONS: &[&str] = &[
    "rs", "py", "js", "ts", "jsx", "tsx", "go", "java", "c", "cc", "cpp", "cxx",
    "h", "hpp", "cs", "rb", "php", "swift", "kt",
];

/// 取 cwd 下 git 管理的原始碼檔路徑（最多 `limit` 個）。
///
/// 採用 `git ls-files`；讀到 `limit` 個或超過 `GIT_WAIT_SECS` 時停止。
/// 非 git 目錄或 `git` 不可用時回傳空向量。
pub fn sampled_source_files(cwd: &Path, limit: usize) -> Vec<PathBuf> {
    let Ok(mut command) = crate::repo_git::command(cwd, &["ls-files"]) else { return Vec::new() };
    let mut child = match command
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => return Vec::new(),
    };
    let stdout = match child.stdout.take() {
        Some(stdout) => stdout,
        None => return Vec::new(),
    };
    let deadline = Instant::now() + Duration::from_secs(GIT_WAIT_SECS);
    let mut files: Vec<PathBuf> = Vec::new();
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    while files.len() < limit {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let name = line.trim();
                if name.is_empty() {
                    continue;
                }
                let path = cwd.join(name);
                if is_source_file(&path) {
                    files.push(path);
                }
            }
            Err(_) => break,
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            break;
        }
    }
    let _ = child.kill();
    files
}

/// 從取樣檔彙總專案慣例：每個檔案一票，沒有證據的檔案不投票，檔案內部
/// 分歧者投 `Unknown`；沒有足夠多數時回傳 `Unknown`，由呼叫端在提示中註明
/// 需先詢問使用者。
pub fn detect_project(cwd: &Path) -> CodeConventions {
    conventions_of(sampled_source_files(cwd, SAMPLE_FILE_LIMIT))
}

/// [`sampled_source_files`] 的非同步版本（D-422）：回合中斷時停止 git 的行程群組。
async fn sample_async(cwd: &Path, limit: usize) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    let Ok(command) = crate::repo_git::command(cwd, &["ls-files"]) else { return files };
    let Ok((mut child, _guard)) = crate::environment_injection::probe::spawn(command) else { return files };
    let Some(stdout) = child.stdout.take() else { return files };
    let mut lines = tokio::io::BufReader::new(stdout).lines();
    let read = async {
        while files.len() < limit {
            let Ok(Some(line)) = lines.next_line().await else { break };
            let path = cwd.join(line.trim());
            if !line.trim().is_empty() && is_source_file(&path) {
                files.push(path);
            }
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(GIT_WAIT_SECS), read).await;
    files
}

fn conventions_of(files: Vec<PathBuf>) -> CodeConventions {
    let mut indent_votes = Votes::default();
    let mut naming_votes = Votes::default();
    for path in files {
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(_) => continue,
        };
        if let Some(style) = indentation_votes(&content).verdict(IndentationStyle::Unknown) {
            indent_votes.add(style);
        }
        if let Some(convention) = naming_votes_in(&content).verdict(NamingConvention::Unknown) {
            naming_votes.add(convention);
        }
    }
    CodeConventions {
        indentation: indent_votes
            .verdict(IndentationStyle::Unknown)
            .unwrap_or(IndentationStyle::Unknown),
        naming: naming_votes
            .verdict(NamingConvention::Unknown)
            .unwrap_or(NamingConvention::Unknown),
    }
}

fn is_source_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| SOURCE_EXTENSIONS.contains(&ext))
}

/// 產生系統提示片段（REQ-242）：固定指示＋cwd 取樣偵測結果。
///
/// 偵測結果不明確時僅出固定指示並註明先詢問，不臆測具體慣例（FR-242-03）。
pub fn system_prompt_segment_for_dir(cwd: &Path) -> Option<String> {
    segment(detect_project(cwd))
}

fn segment(cc: CodeConventions) -> Option<String> {
    let indent_text = match cc.indentation {
        IndentationStyle::Spaces(width) => format!("{width} spaces"),
        IndentationStyle::Tabs => "tabs".to_string(),
        IndentationStyle::Unknown => "unclear".to_string(),
    };
    let naming_text = match cc.naming {
        NamingConvention::SnakeCase => "snake_case".to_string(),
        NamingConvention::CamelCase => "camelCase".to_string(),
        NamingConvention::PascalCase => "PascalCase".to_string(),
        NamingConvention::Unknown => "unclear".to_string(),
    };
    let mut parts: Vec<String> = Vec::new();
    parts.push("Code conventions:".to_string());
    parts.push(format!(
        "Detected project conventions: indent = {indent_text}, naming = {naming_text}"
    ));
    parts.push(String::from(
        "When you suggest code changes:\n\
         - Follow the project's existing indentation and naming conventions.\n\
         - Do not automatically reformat existing files; formatting is done by hooks or explicit user commands only.\n\
         - If the conventions are unclear, follow the style of the surrounding code.",
    ));
    Some(parts.join("\n\n"))
}

/// 以 `std::env::current_dir()` 產生系統提示片段（供 `system_prompt_parts` 呼叫）。
pub fn system_prompt_segment() -> Option<String> {
    system_prompt_segment_for_dir(&std::env::current_dir().unwrap_or_default())
}

/// [`system_prompt_segment`] 的非同步版本。
pub(crate) async fn system_prompt_segment_async() -> Option<String> {
    let cwd = std::env::current_dir().unwrap_or_default();
    segment(conventions_of(sample_async(&cwd, SAMPLE_FILE_LIMIT).await))
}

#[cfg(test)]
mod tests;

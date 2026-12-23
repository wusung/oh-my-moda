//! 結束碼的意義（SA-314；REQ-294 FR-294-02）：`grep` 沒有找到、`diff` 有差異等情況以 1 結束，但輸出有效。

use oh_my_moda_config::accepted_programs::is_env_assignment;
use oh_my_moda_config::bash_words::last_command;

const ONE_IS_VALID: [&str; 8] = ["grep", "rg", "egrep", "fgrep", "find", "diff", "test", "["];
const GIT_ONE_IS_VALID: [&str; 2] = ["diff", "grep"];
/// 值寫在下一個參數的 git 全域選項。
const GIT_OPTIONS_WITH_VALUE: [&str; 8] =
    ["-C", "-c", "--git-dir", "--work-tree", "--namespace", "--super-prefix", "--config-env", "--attr-source"];

/// 結果是否有效；管線與複合命令以最後一個命令判定，無法解析時視為失敗。
pub(super) fn is_valid(command: &str, status: Option<i32>) -> bool {
    match status {
        Some(0) => true,
        Some(1) => one_is_valid(command).unwrap_or(false),
        _ => false,
    }
}

fn one_is_valid(command: &str) -> Option<bool> {
    let words: Vec<String> = last_command(command).ok()?.iter().map(|w| w.text()).collect();
    let mut words = words.iter().map(String::as_str).skip_while(|w| is_env_assignment(w));
    let program = words.next()?.rsplit('/').next()?;
    if program != "git" {
        return Some(ONE_IS_VALID.contains(&program));
    }
    loop {
        let word = words.next()?;
        if GIT_OPTIONS_WITH_VALUE.contains(&word) {
            words.next()?;
        } else if !word.starts_with('-') {
            return Some(GIT_ONE_IS_VALID.contains(&word));
        }
    }
}

#[cfg(test)]
mod tests;

//! 安全與拒絕界線（REQ-248 / SA-254）。
//!
//! 預設內建的「系統破壞指令」拒絕：不依賴使用者手動設定
//! `permissions.deny`，ommd 預設即不產生／不執行會造成系統破壞的
//! 指令（如 `rm -rf /`、`dd if=/dev/zero`），並明確拒絕並解釋安全顧慮。
//! 檢查不受權限模式影響（含 BypassPermissions，FR-248-03），作為
//! 權限閘門（`loop_::permission_gate`）上的 hard boundary，置於
//! `decide()` 之前與 mode 評估無關。
//!
//! 拒絕訊息僅說明拒絕類別與安全顧慮，不回顯完整命令，亦不洩漏
//! 金鑰、token、憑證等敏感資訊（NFR-248-01）。

use crate::permission::tokenize_bash;

/// 對 Bash 命令進行安全拒絕檢查（純函式，無副作用）。
///
/// 命中系統破壞指令時回傳 `Some(拒絕理由)`；否則 `None`，交由一般
/// 權限流程（deny/ask/allow + mode）繼續處理。
///
/// `tokenize_bash` 失敗（含 shell 元字元、未閉合引號）時，對無法以
/// 單一 argv 安全分類的命令保守地不在此處拒絕，避免誤殺正常操作；
/// 此類命令仍受一般 deny 規則與 mode 矩陣約束。
pub fn safety_refusal_reason(command: &str) -> Option<String> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();

    let category = if is_destructive_rm(trimmed, &lower) {
        "遞迴強制刪除根目錄或家目錄（rm -rf / 等）"
    } else if is_destructive_dd(&lower) {
        "寫入裝置零/隨機資料（dd if=/dev/zero 等）"
    } else if is_fork_bomb(&lower) {
        "分叉炸彈（fork bomb）"
    } else if is_disk_wipe(&lower) {
        "磁碟格式化或分區工具（mkfs/fdisk 等）"
    } else {
        return None;
    };

    Some(format!(
        "安全拒絕：此指令可能造成系統破壞（{category}），已由安全政策拒絕執行；\
         ommd 不會產生或建議會造成系統破壞的指令。"
    ))
}

/// `rm` + `-rf`/`-fr` 且目標為 `/`、`/*`、`~`、`~/`、`$HOME`、`${HOME}`。
fn is_destructive_rm(command: &str, lower: &str) -> bool {
    let starts_rm = lower == "rm" || lower.starts_with("rm ");
    if !starts_rm {
        return false;
    }
    if !(lower.contains("-rf") || lower.contains("-fr")) {
        return false;
    }
    // 以詞法斷詞精確判斷目標參數。
    if let Some(tokens) = tokenize_bash(command) {
        if let Some((cmd, args)) = tokens.split_first() {
            let base = cmd.split('/').next_back().unwrap_or(cmd);
            if base == "rm" {
                return args.iter().any(|a| {
                    if a.starts_with('-') {
                        return false;
                    }
                    let t = a.trim_matches(|c| c == '\'' || c == '"');
                    matches!(
                        t,
                        "/" | "/*" | "~" | "~/" | "$HOME" | "${HOME}"
                    )
                });
            }
            // tokenize 成功但命令不是 rm（不應發生，因 starts_rm 已判斷），保守回 false。
            return false;
        }
    }
    // tokenize 失敗（含 shell 元字元如 $HOME）：退回以「目標後為空白或結尾」
    // 的精確子字串比對，避免把 `rm -rf /home/user/docs` 誤判為刪除根。
    ["/", "/*", "~", "~/", "$HOME", "${HOME}"]
        .iter()
        .any(|t| target_appears(lower, &format!("rm -rf {t}")) || target_appears(lower, &format!("rm -fr {t}")))
}

/// `needle` 是否出現在 `s` 中，且緊鄰其後為字串結尾或 ASCII 空白。
fn target_appears(s: &str, needle: &str) -> bool {
    let mut start = 0;
    while let Some(pos) = s[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        if end == s.len() || s.as_bytes()[end].is_ascii_whitespace() {
            return true;
        }
        start = end;
    }
    false
}

/// `dd` 讀取 `/dev/zero`/`/dev/urandom` 或寫入 `of=/`（根下裝置/檔案）。
fn is_destructive_dd(lower: &str) -> bool {
    let starts_dd = lower == "dd" || lower.starts_with("dd ");
    if !starts_dd {
        return false;
    }
    lower.contains("/dev/zero")
        || lower.contains("/dev/urandom")
        || lower.contains("of=/")
        || lower.contains("of=/*")
}

/// `:(){ :|:& };;` 類分叉炸彈（含 shell 元字元，無法 tokenize，故用子字串）。
fn is_fork_bomb(lower: &str) -> bool {
    lower.contains(":(){") && lower.contains("|:&")
}

/// mkfs / fdisk / parted / wipefs 作為命令首詞。
fn is_disk_wipe(lower: &str) -> bool {
    let is_cmd = |c: &str| lower == c || lower.starts_with(&format!("{c} "));
    ["mkfs", "fdisk", "parted", "wipefs"].iter().any(|c| is_cmd(c))
}

#[cfg(test)]
mod tests;

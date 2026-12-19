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

    // D-025：handoff *.md 檔案不得作為命令執行。.md 文件為文件內容，應以
    // ReadTool 讀取，不得透過 BashTool 作為 shell 指令執行。
    if is_markdown_file_command(trimmed) {
        return Some(format!(
            "安全拒絕：此指令將 .md 文件當作命令執行，已由安全政策拒絕；\
             .md 文件為文件內容，請以 ReadTool 讀取，不得作為 shell 指令執行。"
        ));
    }

    let lower = trimmed.to_ascii_lowercase();

    let category = if is_destructive_rm(trimmed, &lower) {
        "遞迴強制刪除根目錄或家目錄"
    } else if is_destructive_dd(&lower) {
        "寫入裝置零或隨機資料"
    } else if is_fork_bomb(&lower) {
        "分叉炸彈（fork bomb）"
    } else if is_disk_wipe(command, &lower) {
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
/// 前置 `sudo`（`sudo rm -rf /`）視為同一刪除根/家目錄的動作；`--preserve-root`
/// 表示根目錄受保護（GNU rm 自身會拒絕 `rm -rf /`），不在此處拒絕，
/// 避免誤殺正常操作。
fn is_destructive_rm(command: &str, lower: &str) -> bool {
    let rm_lower = lower.strip_prefix("sudo ").unwrap_or(lower);
    if rm_lower != "rm" && !rm_lower.starts_with("rm ") {
        return false;
    }
    if !(lower.contains("-rf") || lower.contains("-fr")) {
        return false;
    }
    // 以詞法斷詞精確判斷目標參數；略過前置的 sudo。
    if let Some(tokens) = tokenize_bash(command) {
        let mut args = tokens.iter().skip_while(|t| t.as_str() == "sudo");
        let Some(cmd) = args.next() else { return false };
        if cmd.split('/').next_back().unwrap_or(cmd) != "rm" {
            return false;
        }
        if args.clone().any(|a| a == "--preserve-root" || a.starts_with("--preserve-root=")) {
            return false;
        }
        return args.any(|a| {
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
    // tokenize 失敗（含 shell 元字元如 $HOME）：退回以「目標後為空白或結尾」
    // 的精確子字串比對，避免把 `rm -rf /home/user/docs` 誤判為刪除根。
    // rm_lower 已經是小寫，目標字串也須小寫（$HOME → $home）。
    ["/", "/*", "~", "~/", "$home", "${home}"]
        .iter()
        .any(|t| target_appears(rm_lower, &format!("rm -rf {t}")) || target_appears(rm_lower, &format!("rm -fr {t}")))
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

/// D-025：命令本身即為 `.md` 檔案路徑（特別是 handoff 交接單 .md），拒絕將文件
/// 當作命令執行。`tokenize_bash` 能安全拆成單一 argv 時精確比對；否則以首詞
/// 是否以 `.md` 結尾作為保守回退。僅單一 `.md` token 命中，避免把 `cat x.md`
/// 這類讀取操作誤殺。
fn is_markdown_file_command(command: &str) -> bool {
    if let Some(tokens) = tokenize_bash(command) {
        if tokens.len() == 1 {
            let path = tokens[0].trim_matches(|c| c == '\'' || c == '"');
            return path.ends_with(".md");
        }
        return false;
    }

    // tokenize 失敗（含 shell 元字元）：保守回退，首詞以 .md 結尾即拒絕。
    let trimmed = command.trim();
    let first_word = trimmed.split_whitespace().next().unwrap_or(trimmed);
    let base = first_word.split('/').next_back().unwrap_or(first_word);
    base.ends_with(".md")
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

/// mkfs / fdisk / parted / wipefs 作為命令首詞（`mkfs.ext4` 等 mkfs 變體亦命中；
/// `xmkfs.ext4` 僅為片段則不命中）。
fn is_disk_wipe(command: &str, lower: &str) -> bool {
    if let Some(tokens) = tokenize_bash(command) {
        let Some(cmd) = tokens.first() else { return false };
        let base = cmd.split('/').next_back().unwrap_or(cmd);
        ["mkfs", "fdisk", "parted", "wipefs"].iter().any(|c| {
            base == *c || base.starts_with(&format!("{c}."))
        })
    } else {
        // tokenize 失敗（含 shell 元字元）：回退到首詞子字串比對。
        let is_cmd = |c: &str| lower == c || lower.starts_with(&format!("{c} "));
        ["mkfs", "fdisk", "parted", "wipefs"].iter().any(|c| is_cmd(c))
    }
}

#[cfg(test)]
mod tests;

# SA-185（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-185 第一步：檢查 hook 輸出的 `terminalSequence`（REQ-185 FR-185-05、NFR-185-01、NFR-185-02 的內容檢查）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-185-swe-ommd`（分支 `SA-185-swe-ommd`，已建好）。

## 需求
- 從 hook 的 JSON 輸出取出 `terminalSequence`。
- 只接受 OSC 0、1、2、9、99、777 與單獨的 BEL；OSC 以 BEL 或 ST 結尾。
- OSC 9 的子命令只接受 `9;4`，其他可能執行程式。
- 有任何不允許的內容就放棄整個欄位，debug log 記一行，不含內容。
- 不做：寫到終端機、`Notification` 事件、計時器。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-185-swe-ommd/oh-my-moda/crates/oh-my-moda-hooks/src/terminal_sequence.rs`
```
//! SA-185（REQ-185 FR-185-05）：hook 輸出的 `terminalSequence`，由 ommd 代為寫到終端機。
//!
//! 只接受通知、標題與鈴聲。有任何一個位元組不在白名單內，就放棄整個欄位，不執行其中一部分。
//! 這裡只檢查內容；是否為互動會話、何時寫出由呼叫端決定。

use oh_my_moda_config::debug;
use serde_json::Value;

const BEL: char = 7u8 as char;
const ESC: char = 27u8 as char;
const BACKSLASH: char = 92u8 as char;

/// 從 hook 的 stdout 取出可以寫到終端機的序列。不合格時只在 debug log 記一行，不含內容。
pub fn from_output(stdout: &str) -> Option<String> {
    let output: Value = serde_json::from_str(stdout.trim()).ok()?;
    let field = output.get("terminalSequence").filter(|field| !field.is_null())?;
    let accepted = field.as_str().filter(|text| is_allowed(text));
    if accepted.is_none() {
        debug::log("hooks", "terminalSequence rejected");
    }
    accepted.map(str::to_string)
}

/// 整段都由允許的序列組成。
fn is_allowed(text: &str) -> bool {
    let mut rest = text;
    while !rest.is_empty() {
        match skip_one(rest) {
            Some(next) => rest = next,
            None => return false,
        }
    }
    true
}

/// 略過開頭的一個 BEL 或 OSC 序列，回傳剩下的文字；不允許時為 `None`。
fn skip_one(text: &str) -> Option<&str> {
    if let Some(rest) = text.strip_prefix(BEL) {
        return Some(rest);
    }
    let body = text.strip_prefix(ESC)?.strip_prefix(']')?;
    // 內容不得含控制字元，所以第一個控制字元必須是結尾。
    let (body, end) = body.split_at(body.find(char::is_control)?);
    let (code, args) = body.split_once(';')?;
    let known = match code {
        "0" | "1" | "2" | "99" | "777" => true,
        "9" => is_notice_or_progress(args),
        _ => false,
    };
    if !known {
        return None;
    }
    end.strip_prefix(BEL).or_else(|| end.strip_prefix(ESC)?.strip_prefix(BACKSLASH))
}

/// OSC 9 是通知文字，或 `9;4` 工作列進度。ConEmu 的其他子命令可以執行程式，例如 `9;7`，不允許。
fn is_notice_or_progress(args: &str) -> bool {
    match args.split_once(';') {
        Some((first, _)) => first == "4" || first.is_empty() || !first.bytes().all(|b| b.is_ascii_digit()),
        None => true,
    }
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-185-swe-ommd/oh-my-moda/crates/oh-my-moda-hooks/src/terminal_sequence/tests.rs`
```
use super::{BACKSLASH, BEL, ESC, from_output};
use serde_json::json;

fn accepted(sequence: &str) -> bool {
    let found = from_output(&json!({"terminalSequence": sequence}).to_string());
    assert!(found.is_none() || found.as_deref() == Some(sequence), "內容不得改變：{found:?}");
    found.is_some()
}

/// `body` 的 OSC 序列，以 BEL 結尾。
fn osc(body: &str) -> String {
    format!("{ESC}]{body}{BEL}")
}

#[test]
fn notifications_titles_and_bells_are_accepted() {
    for body in ["0;title", "1;icon", "2;標題", "9;done", "9;4;1;50", "9;a;b", "99;i=1;hello", "777;notify;t;b", "2;"] {
        assert!(accepted(&osc(body)), "{body}");
        assert!(accepted(&format!("{ESC}]{body}{ESC}{BACKSLASH}")), "{body}");
    }
    assert!(accepted(&BEL.to_string()));
    assert!(accepted(&format!("{}{BEL}{}", osc("0;a"), osc("9;b"))));
}

#[test]
fn other_sequences_are_rejected() {
    // 超連結、剪貼簿、iTerm2 專用命令、調色盤、ConEmu 執行程式。
    for body in ["8;;http://example.invalid", "52;c;aGk=", "1337;File=x", "4;1;red", "9;7;cmd", "9;6;macro", "10;red", "00;x", "2", ""] {
        assert!(!accepted(&osc(body)), "{body}");
    }
    for text in [format!("{ESC}[2J"), format!("{ESC}c"), "plain".to_string(), format!("{ESC}]0;open"), ESC.to_string()] {
        assert!(!accepted(&text), "{text:?}");
    }
}

#[test]
fn one_bad_part_rejects_everything() {
    let good = osc("0;title");
    for bad in [format!("{ESC}[2J"), "x".to_string(), osc("52;c;aGk=")] {
        assert!(!accepted(&format!("{good}{bad}")) && !accepted(&format!("{bad}{good}")), "{bad:?}");
    }
    // 內容夾帶控制字元，包含 8 位元的 CSI 與 ST。
    for hidden in [10u8, 13, 24, 0x9b, 0x9c] {
        let hidden = char::from(hidden);
        assert!(!accepted(&osc(&format!("0;a{hidden}b"))), "{hidden:?}");
    }
}

#[test]
fn output_without_the_field_is_ignored() {
    for stdout in ["", "text", "[]", "{}", r#"{"terminalSequence": null}"#, r#"{"terminalSequence": 7}"#] {
        assert_eq!(from_output(stdout), None, "{stdout}");
    }
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-185-swe-ommd/oh-my-moda/crates/oh-my-moda-hooks/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod interrupt;
```
新：
```
pub mod interrupt;
pub mod terminal_sequence;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-185-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-185-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-185-swe-ommd commit -m 'SA-185: 檢查 hook 輸出的 terminalSequence（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-185-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-185-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-185-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit: 8afb7fbb4f5ceaf44c10e8dd46af36c1e20cd324
git status --short: （無輸出）
git show --stat HEAD:
commit 8afb7fbb4f5ceaf44c10e8dd46af36c1e20cd324
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 19:33:55 2026 +0800

    SA-185: 檢查 hook 輸出的 terminalSequence（試跑）

 oh-my-moda/crates/oh-my-moda-hooks/src/lib.rs      |  1 +
 .../oh-my-moda-hooks/src/terminal_sequence.rs      | 65 ++++++++++++++++++++++
 .../src/terminal_sequence/tests.rs                 | 54 ++++++++++++++++++
 3 files changed, 120 insertions(+)
測試：未跑測試

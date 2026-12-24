# SA-329-4（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-329 第四步：把 `@路徑` 引用接到使用者訊息（REQ-301 FR-301-05、09、10）。接續 SA-329-3-swe-ommd 的 95d9c2197。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd`（分支 `SA-329-4-swe-ommd`，已建好）。

## 需求
- `-p` 與互動模式的使用者訊息展開引用；子代理的提示由模型產生，不展開。
- 原訊息不變；附上的內容排在訊息之後，並寫入會話紀錄。
- 沒有附上的引用：互動模式顯示一行，`-p` 只寫入 debug log。
- 超過 100 個引用時，stderr 警告一行。
- 使用文件新增一節。
- 不做：總量上限、記憶檔。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 7 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/mention_files.rs`
```
//! SA-329（REQ-301 FR-301-05、09、10）：把使用者訊息引用的檔案附在訊息之後。

use super::AgenticLoop;
use super::file_gate::cwd_and_home;
use crate::history::HistoryEntry;
use crate::mentions::access::Access;
use crate::mentions::collect::collect;
use crate::mentions::{MAX_MENTIONS, Places};
use crate::tool::read::page::{MAX_TOKENS_ENV, parse_max_tokens};
use oh_my_moda_config::debug;
use oh_my_moda_model::traits::Generation;

impl AgenticLoop {
    /// 附上的內容寫入會話紀錄，恢復後不重新讀檔。原訊息已由呼叫端加入，不修改。
    pub(super) fn attach_mentions(&self, messages: &mut Vec<Generation>, texts: &[String]) {
        if !self.expand_mentions || !texts.iter().any(|text| text.contains('@')) {
            return;
        }
        let (cwd, home) = cwd_and_home();
        let places = Places { cwd: &cwd, home: home.as_deref() };
        let access = Access::new(&self.settings.permissions, &places, self.read_fence());
        let max_tokens = parse_max_tokens(std::env::var(MAX_TOKENS_ENV).ok().as_deref());
        for text in texts {
            let found = collect(text, &places, &access, max_tokens);
            for text in found.attached {
                let entry = HistoryEntry::Injected { text };
                messages.push(entry.to_generation());
                self.record_history(entry);
            }
            for (path, reason) in found.skipped {
                self.report_skipped(&format!("@{} was not attached: {reason}", path.display()));
            }
            if found.total > MAX_MENTIONS {
                eprintln!("warning: only the first {MAX_MENTIONS} of {} @ references were processed", found.total);
            }
        }
    }

    /// 互動模式顯示一行；`-p` 只寫入 debug log。路徑來自訊息，控制字元不得送到終端機。
    fn report_skipped(&self, line: &str) {
        let line = line.replace(char::is_control, "?");
        if self.render_tool_events {
            eprintln!("{line}");
        } else {
            debug::log("mentions", line);
        }
    }
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa329_mentions.rs`
```
//! SA-329（REQ-301）：`-p` 訊息中的 `@路徑`，檢查送給模型的請求。
#![cfg(unix)]

mod d114_support;

use d114_support::Sandbox;

/// 執行一次 `-p`，回傳這次送出的請求與 stderr。
#[track_caller]
fn ask(sb: &Sandbox, args: &[&str]) -> (String, String) {
    let before = sb.requests().len();
    let run = sb.run(args);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    (sb.requests()[before..].concat(), run.stderr)
}

#[test]
fn a_file_is_sent_with_the_message() {
    let sb = Sandbox::new();
    sb.write("proj/a.txt", "alpha body");
    let (sent, _) = ask(&sb, &["-p", "see @a.txt end"]);
    assert!(sent.contains("see @a.txt end") && sent.contains("alpha body"), "{sent}");
    assert!(sent.contains(&sb.path("proj/a.txt").display().to_string()), "{sent}");
}

#[test]
fn denied_and_missing_files_are_left_out_silently() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"deny":["Read(./sec.txt)"]}}"#);
    sb.write("proj/sec.txt", "hidden body");
    let (sent, stderr) = ask(&sb, &["-p", "@sec.txt @./sec.txt @nofile.txt"]);
    assert!(sent.contains("@nofile.txt") && !sent.contains("hidden body"), "{sent}");
    assert!(!stderr.contains("not attached"), "{stderr}");
}

#[test]
fn the_read_fence_applies() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"blockReadsOutsideWorkingDirectories":true}}"#);
    sb.write("out/o.txt", "outside body");
    sb.write("proj/a.txt", "alpha body");
    let (sent, _) = ask(&sb, &["-p", "@../out/o.txt @a.txt"]);
    assert!(sent.contains("alpha body") && !sent.contains("outside body"), "{sent}");
}

#[test]
fn a_continued_session_keeps_the_original_content() {
    let sb = Sandbox::new();
    sb.write("proj/a.txt", "alpha body");
    ask(&sb, &["-p", "@a.txt"]);
    sb.write("proj/a.txt", "changed body");
    let (sent, _) = ask(&sb, &["--continue", "-p", "next"]);
    assert!(sent.contains("alpha body") && !sent.contains("changed body"), "{sent}");
}

#[test]
fn only_the_first_hundred_are_sent() {
    let sb = Sandbox::new();
    let mut prompt = String::new();
    for n in 0..120 {
        sb.write(&format!("proj/f{n}"), &format!("body-{n};"));
        prompt.push_str(&format!("@f{n} "));
    }
    let (sent, stderr) = ask(&sb, &["-p", &prompt]);
    assert!(sent.contains("body-99;") && !sent.contains("body-100;"), "{stderr}");
    assert_eq!(stderr.lines().filter(|line| line.contains("first 100 of 120 @ references")).count(), 1, "{stderr}");
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/user_messages.rs`（1 處，用 Edit）

1. 舊：
```
        for text in std::mem::take(&mut self.earlier_prompts) {
            self.push_user_message(messages, text);
        }
        self.push_user_message(messages, prompt);
```
新：
```
        let mut texts = std::mem::take(&mut self.earlier_prompts);
        texts.push(prompt);
        for text in &texts {
            self.push_user_message(messages, text.clone());
        }
        self.attach_mentions(messages, &texts);
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/block_gate.rs`（1 處，用 Edit）

1. 舊：
```
    /// 圍欄拒絕時回傳訊息；與權限模式、allow 規則無關。
```
新：
```
    /// 讀取的圍欄；沒有限制時為 `None`。
    pub(super) fn read_fence(&self) -> Option<block::Fence> {
        self.with_block_context("read", block::read_fence)
    }

    /// 圍欄拒絕時回傳訊息；與權限模式、allow 規則無關。
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（3 處，用 Edit）

1. 舊：
```
mod mcp_refresh;
```
新：
```
mod mcp_refresh;
mod mention_files;
```

2. 舊：
```
    pub earlier_prompts: Vec<String>,
```
新：
```
    pub earlier_prompts: Vec<String>,
    /// 附上訊息以 `@路徑` 引用的檔案。只用於使用者的訊息；子代理的提示由模型產生，不展開。
    pub expand_mentions: bool,
```

3. 舊：
```
            earlier_prompts: Vec::new(),
```
新：
```
            earlier_prompts: Vec::new(),
            expand_mentions: false,
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`（3 處，用 Edit）

1. 舊：
```
        self.run_messages(vec![prompt], arguments).await
```
新：
```
        self.run_prompts(vec![prompt], arguments, false).await
```

2. 舊：
```
    /// 請求中為同一則 user 訊息的獨立文字區塊。
    pub async fn run_messages(&self, prompts: Vec<String>, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
```
新：
```
    /// 請求中為同一則 user 訊息的獨立文字區塊。訊息中的 `@路徑` 會附上檔案（REQ-301）。
    pub async fn run_messages(&self, prompts: Vec<String>, arguments: Option<serde_json::Value>) -> Result<String, anyhow::Error> {
        self.run_prompts(prompts, arguments, true).await
    }

    async fn run_prompts(
        &self,
        prompts: Vec<String>,
        arguments: Option<serde_json::Value>,
        expand_mentions: bool,
    ) -> Result<String, anyhow::Error> {
```

3. 舊：
```
        loop_.earlier_prompts = prompts;
```
新：
```
        loop_.earlier_prompts = prompts;
        loop_.expand_mentions = expand_mentions;
```

## 步驟 7：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e '$_ = q{### 在訊息中引用檔案：`@路徑`（SA-329 / REQ-301）} . $/ x 2 . q{訊息中寫 `@src/main.rs`，檔案內容會隨訊息送給模型；`@src/main.rs#L10-20` 只附第 10 到 20 行，`@src/` 附上該層的名稱清單。`@` 要在開頭或空白之後；路徑含空白時用雙引號包住。一則訊息最多處理 100 個引用。} . $/ x 2 . q{不存在、二進位、超過 256 KB 或超過 Read 上限的檔案不附，訊息照常送出。`Read` 的 deny、ask 規則與 `blockReadsOutsideWorkingDirectories` 都適用，其他檔案不會詢問就附上。`-p` 的管線輸入也會展開：分析不可信的內容前，先設定 `Read` 的 deny 規則，或開啟 `blockReadsOutsideWorkingDirectories`。} . $/ x 2 . $_ if index($_, q{### Bash 輸出上限與存檔})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd diff --stat docs/usage.md`，應為 6 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 8：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd status --short`（應為 5 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd commit -m 'SA-329: 使用者訊息中的 @路徑 附上檔案內容（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd show --stat HEAD`（應為 7 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-329-4-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
c554fa6e818121a2564ae44cc238d0bcdae8ade0
第4項原始輸出：
===STATUS===
===SHOW STAT===
commit c554fa6e818121a2564ae44cc238d0bcdae8ade0
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 18:01:32 2026 +0800

    SA-329: 使用者訊息中的 @路徑 附上檔案內容（試跑）

 docs/usage.md                                      |  6 ++
 oh-my-moda/crates/oh-my-moda-agent/src/agent.rs    | 14 ++++-
 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs    |  4 ++
 .../oh-my-moda-agent/src/loop_/block_gate.rs       |  5 ++
 .../oh-my-moda-agent/src/loop_/mention_files.rs    | 48 ++++++++++++++++
 .../oh-my-moda-agent/src/loop_/user_messages.rs    |  8 ++-
 .../crates/oh-my-moda-cli/tests/sa329_mentions.rs  | 67 ++++++++++++++++++++++
 7 files changed, 147 insertions(+), 5 deletions(-)

未跑測試

## 退回修正 1
測試檔 `sa329_mentions.rs` 的 deny 規則少了一個雙引號：`sec.txt)` 後面、`]` 前面。依序完成 M1 到 M4，指令逐字照抄。

M1 修正，用 Bash 執行：
```
perl -pi -e 's/(?<=sec[.]txt[)])(?=[]][}])/"/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa329_mentions.rs
```
M2 核對，用 Bash 執行 `sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa329_mentions.rs`，必須是：
```
c27486408e3b68798ac2e030c22d3387b6b8683f505e6323ca20247657c3bb0e
```
不同就停下來回報，不要自行改檔，不要提交。

M3 提交，用 Bash 執行：
```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd commit -m 'SA-329: 補回測試設定漏掉的引號（試跑）' -- oh-my-moda/crates/oh-my-moda-cli/tests/sa329_mentions.rs
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd status --short
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-4-swe-ommd log -1 --format=%H
```
M4 用 Edit tool 把本檔最後一行 `FIX1-PENDING` 換成 M3 的 commit hash 與「未跑測試」。
e09a91b613c9ca0478c2911f637f6fb16768739c
未跑測試

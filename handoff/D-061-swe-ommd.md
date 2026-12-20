# D-061 → swe-ommd（試跑）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-061-swe-ommd（分支 D-061-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 D-061-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 問題（backlog D-061）

Bash 工具逾時時，tool_result 只有 tokio 原文 `{"error":"deadline has elapsed"}`：沒有說明是 Bash 指令逾時、上限幾秒、如何調整，也不含逾時前已產生的 stdout／stderr。Claude Code 回「Command timed out after …」類訊息。

（你自己在之前的試跑裡就一直看到這個 `deadline has elapsed`——這張單就是把它改成看得懂的訊息。）

位置（本 worktree 實測）：
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/proc_group.rs`（148 行）：:11 `output_with_timeout(mut cmd: Command, limit: Duration)`，:27 `tokio::time::timeout(limit, run)`，:39-41 `Err(elapsed) => … Err(elapsed.into())`。
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs`（170 行）：呼叫端與 `OMMD_BASH_TIMEOUT_SECS` 解析。

## 要做

1. 讀上述兩檔，貼出 `rg -n 'output_with_timeout|Elapsed|elapsed|OMMD_BASH_TIMEOUT_SECS' oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/proc_group.rs` 的輸出。
2. 逾時錯誤改為類似：`Command timed out after {N}s (limit set by OMMD_BASH_TIMEOUT_SECS)`；N 取 `limit.as_secs()`。is_error 維持 true（不要改變錯誤路徑，只改訊息文字）。
3. 選做：若能在逾時時取得已讀到的部分 stdout／stderr，附在訊息後面（各自截斷，例如最多 2000 字元）；做不到就在 Reply 說明原因，不要勉強。
4. 測試放 `oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/proc_group/tests.rs`（proc_group.rs 只加 `#[cfg(test)] mod tests;`；若檔內已有 inline 測試，依模組化規則搬出並在 commit 訊息註明「搬移」）：用 `sh -c 'sleep 5'` 配 1 秒上限，斷言錯誤訊息含 `timed out after 1s`。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p oh-my-moda-agent --tests`，**最多 2 次**；逾時就直接 commit，訊息註明「未驗證」。回報「通過」時必須貼出含 `Finished` 的原始輸出。
- 每次 Edit／Write 只寫一個檔；不要用 `git commit --amend`，修正一律新增 commit。
- `scripts/module-baseline.json` 只能下修、不可調高。
- module_lint 腳本的**絕對路徑**：`/home/ubuntu/Workspace/oh-my-moda-wt/D-061-swe-ommd/scripts/py/module_lint.py`（在 worktree 根，不在 oh-my-moda/ 底下；用這個路徑執行，不要用 Glob 找）。commit 前執行並貼結果。

## AC（本次試跑）

- AC-1：逾時訊息含「timed out after N s」與 `OMMD_BASH_TIMEOUT_SECS`（貼 diff）。
- AC-2：新增測試（貼測試函式名）。
- AC-3：module_lint OK，基準未調高（貼輸出與 `git diff main -- scripts/module-baseline.json`）。
- AC-4：commit 訊息以 `D-061:` 開頭，註明 cargo check 結果或「未驗證」，且註明「未跑 cargo test」。

## Reply

（swe-ommd 填寫）

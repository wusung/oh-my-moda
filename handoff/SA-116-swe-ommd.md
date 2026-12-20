# SA-116 → swe-ommd（試跑，第 2 次；第 1 次 2026-12-17 零 commit，舊版見 git 757f7fd77）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-116-swe-ommd（分支 SA-116-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 SA-116-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 需求（backlog SA-116：Status command `/status`）

規格：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-116-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-097-status-command.md`（36 行，先讀完）。

**本次試跑範圍縮小為文字輸出版**（不做 Settings 分頁 UI、不做回合中立即執行 FR-097-03）：
`/status` 回傳多行文字，至少包含：
- 版本（與 `ommd --version` 相同來源，`env!("CARGO_PKG_VERSION")` 或既有的版本函式）
- 目前生效的模型（從 agent 取得）
- 帳號／登入身分（找不到可靠來源就顯示 `unknown`，並在 Reply 說明）
- 連線狀態：對模型端點做一次逾時 ≤ 5 秒的檢查；失敗或逾時顯示 `unreachable`／`timeout`，不可顯示成功（FR-097-04、NFR-097-02）
- `Session kind`：本次一律 `interactive`；若程式裡找得到背景會話判斷，再依 FR-097-02 顯示

## 現況（本 worktree 實測）

- `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs`：斜線命令分派 match 在約 :148-166，目前沒有 `/status`；`"/statusline" => self.handle_statusline(parts, agent).await,`（:164）。
- `oh-my-moda/crates/oh-my-moda-cli/src/main.rs:67` 使用 `env!("CARGO_PKG_VERSION")`。

## 要做

1. 讀 REQ-097、slash_commands.rs :140-170、`copy_command.rs` 或 `rename_command.rs` 的寫法（一個命令一個檔）；貼出 rg 輸出。
2. 新增 `oh-my-moda/crates/oh-my-moda-agent/src/status_command.rs`：組出上述文字。把「組文字」寫成純函式（輸入版本、模型、帳號、連線結果、session kind，輸出 String），方便測試；連線檢查另寫一個 async 函式。
3. slash_commands.rs 的 match 加一行 `"/status" => crate::status_command::handle_status_command(parts, agent).await,`（依字母序插在 `/statusline` 之前）；lib.rs 加 `pub mod status_command;`（依字母序）。
4. 單元測試：status_command.rs 只寫 `#[cfg(test)] mod tests;`，內容放 `status_command/tests.rs`：純函式在連線成功／失敗／逾時三種輸入下的輸出（失敗時不得含成功字樣）。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p oh-my-moda-agent --tests`，**最多 2 次**（不要用 timeout 包裝再試第 3 次）；逾時就直接 commit，訊息註明「未驗證」。**回報「通過」時必須貼出含 `Finished` 的那一行原始輸出**，否則一律寫「未驗證」。
- 每次 Edit／Write 只寫一個檔。
- `serde_json::json!` 的值位置不能放 `{ let …; … }` 區塊。
- commit 前執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-116-swe-ommd/scripts/py/module_lint.py` 並貼結果（不是 cargo，可以跑）。

## AC（本次試跑）

- AC-1：新增 status_command.rs 與 tests.rs，slash_commands.rs 與 lib.rs 各只多一行（貼 `git diff --stat`）。
- AC-2：輸出含版本、模型、帳號、連線、Session kind 五項（貼純函式在連線成功時的範例輸出，可寫在測試的期望值裡）。
- AC-3：連線失敗／逾時時輸出不含成功字樣（貼對應測試函式名）。
- AC-4：module_lint OK（貼輸出）。
- AC-5：commit 訊息以 `SA-116:` 開頭，註明 cargo check 結果（附 Finished 行）或「未驗證」，且註明「未跑 cargo test」。

## Reply

（swe-ommd 填寫：改動檔案、rg 輸出、module_lint 輸出、cargo check 原始輸出、commit hash）

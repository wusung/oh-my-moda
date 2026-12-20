# SA-115 → swe-ommd（試跑）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-115-swe-ommd（分支 SA-115-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 SA-115-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 需求（backlog SA-115：Rename session `/rename`）

規格：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-115-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-096-rename-command.md`（39 行，先讀完）。重點 AC：
- AC-096-01：`/rename my task` 把目前會話名稱設為 `my task`，`--resume` 的會話清單看得到同名。
- AC-096-02：`/rename`（無參數）產生非空的自動名稱。
- AC-096-03：零寬字元換成空格，不留不可見字元。
- AC-096-04：只有控制字元 → 拒絕並顯示錯誤。
- AC-096-05：超過 200 字元截斷為 200。

## 現況（本 worktree 實測）

- `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs`（647 行）:150-166 是斜線命令分派 match，目前沒有 `/rename`；範例：`"/copy" => crate::copy_command::handle_copy_command(parts, agent).await,`（copy_command.rs 186 行，可當寫法參考）。
- `oh-my-moda/crates/oh-my-moda-agent/src/cli_session_store.rs`：`SessionRecord` 有 `pub name: Option<String>`（:27）、`find_by_name`（:240），寫檔用原子 rename（:272-286）。

## 要做

1. 讀 REQ-096、slash_commands.rs :140-170、copy_command.rs 開頭、cli_session_store.rs 的 SessionRecord 與存檔函式；貼出 rg 輸出。
2. 新增檔案 `oh-my-moda/crates/oh-my-moda-agent/src/rename_command.rs`：名稱正規化（零寬→空格、去控制字元、全空則錯誤、截斷 200 字元）＋把名稱寫進目前會話的 SessionRecord。目前會話 ID 如何取得請從既有程式找（例如環境變數 OMMD_SESSION_ID 或 agent 欄位），找不到就先只做正規化與回覆訊息，並在 Reply 寫明。
3. 在 slash_commands.rs 的 match 加一行 `"/rename" => crate::rename_command::handle_rename_command(parts, agent).await,`（依字母序插在 `/review` 之前）；在 lib.rs 加 `mod rename_command;`（或 `pub mod`，依既有寫法、字母序）。
4. 單元測試：rename_command.rs 只寫 `#[cfg(test)] mod tests;`，內容放 `rename_command/tests.rs`，涵蓋 AC-03／04／05 的正規化規則。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p oh-my-moda-agent --tests`，**最多 2 次**（不要用 timeout 包裝再試第 3 次）；逾時就直接 commit，訊息註明「未驗證」。
- 每次 Edit／Write 只寫一個檔；不要一次輸出整個大檔。
- `serde_json::json!` 的值位置不能放 `{ let …; … }` 區塊。
- commit 前執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-115-swe-ommd/scripts/py/module_lint.py` 並貼結果（不是 cargo，可以跑）。

## AC（本次試跑）

- AC-1：新增 rename_command.rs 與 tests.rs，slash_commands.rs 只多一行分派（貼 `git diff --stat`）。
- AC-2：正規化規則符合 AC-096-03／04／05（貼測試函式清單）。
- AC-3：說明名稱如何寫入目前會話（或寫明未做與原因）。
- AC-4：module_lint OK（貼輸出）。
- AC-5：commit 訊息以 `SA-115:` 開頭，註明 cargo check 結果或「未驗證」，且註明「未跑 cargo test」。

## Reply

（swe-ommd 填寫：改動檔案、rg 輸出、module_lint 輸出、cargo check 結果、commit hash）

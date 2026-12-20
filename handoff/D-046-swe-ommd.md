# D-046 → swe-ommd（試跑）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-ommd（分支 D-046-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 D-046-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 問題（backlog D-046）

`--session-id` 取用 task 不符的會話被拒絕（exit 2）前，`load_or_create` 已先寫入會話檔（runs 加 1、last_used_unix 更新），`require_task_match` 檢查在後。被拒絕的會話因此被當成「最近使用過」，影響 `--continue` 的排序。

位置（本 worktree 實測行號）：`oh-my-moda/crates/oh-my-moda-cli/src/app.rs`
- :129 `fn require_task_match`
- :371 `store.load_or_create(id)`，:377 才 `require_task_match`
- :435、:478、:507 其他取用路徑也有 `require_task_match`

## 要做

1. 讀 app.rs 上述各段與 `oh-my-moda/crates/oh-my-moda-agent/src/cli_session_store.rs` 的 `load_or_create`，貼出 rg 輸出。
2. 改成：先唯讀載入會話、檢查 task，通過後才更新 runs／last_used 並寫檔；371／435／478／507 各取用路徑都要處理。若需要新增唯讀載入函式，放在 cli_session_store.rs。
3. 回歸測試放 crate 的 `tests/`（不放實作檔）：被拒絕後會話檔內容不變。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：Bash 逾時後 cargo 孫程序不會被終止（D-051），會佔滿全機 cargo 名額。
- 只允許 `cargo check -p oh-my-moda-cli --tests`，最多試 2 次；逾時就直接 commit，訊息註明「未驗證」。
- 每次 Edit 只改一小段，不要一次輸出整個檔案。
- `serde_json::json!` 的值位置不能放 `{ let …; … }` 區塊（會被當成 JSON 物件），要先在外面算好變數。
- 檔案上限：非 main/lib 的 .rs ≤ 800 行，函式 ≤ 100 行。

## AC

- AC-1：task 不符時，會話檔的 runs 與 last_used_unix 不變（說明程式路徑並貼 diff）。
- AC-2：四個取用路徑都已處理（貼 `rg -n 'load_or_create|require_task_match' oh-my-moda/crates/oh-my-moda-cli/src/app.rs` 輸出）。
- AC-3：新增回歸測試。
- AC-4：commit 訊息以 `D-046:` 開頭，註明 cargo check 結果或「未驗證」，且註明「未跑 cargo test」。

## Reply

（swe-ommd 填寫：改動檔案、rg 輸出、cargo check 結果、commit hash）

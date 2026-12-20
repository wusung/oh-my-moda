# SA-127 → swe-ommd（試跑，第 2 次；第 1 次的舊單見 git 歷史）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-127-swe-ommd（分支 SA-127-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 SA-127-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 需求（backlog SA-127：managed settings hooks 載入失敗警告）

規格：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-127-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-118-managed-hooks-load-failure-warning.md`（先讀完）。重點：
- FR-118-01：managed settings 中的 hook 無法載入時要警告，不可靜默略過。
- FR-118-03：`-p`／headless 以 stderr 呈現同一警告。
- FR-118-04：警告含來源檔案路徑、事件類型、失敗原因類別。
- FR-118-05：**不得**印出 hook 命令全文或環境變數值。
- FR-118-06：載入失敗不中止啟動，其餘 hooks 照常生效。
- NFR-118-02：警告有固定前綴（供 CI 擷取）。

**本次試跑範圍**：只做 managed 層、只做「設定解析時能判定的失敗」（例如 hooks 區塊 JSON 結構錯誤、command 為空、type 不是 `command`），以 stderr 輸出警告。互動模式對話內顯示（FR-118-02）與 user／project 層（FR-118-08）不做。

## 已知線索（本監看實測）

- `oh-my-moda/crates/oh-my-moda-config/src/settings.rs`：:386 `pub hooks: HashMap<String, Vec<HookMatcher>>`、:405 `pub hooks: Vec<HookCommand>`、:415-424 `HookCommand { kind, command }`（註解：only `command` is supported）；:698-726 設定層載入，managed 層在 :725 起。
- `oh-my-moda/crates/oh-my-moda-config/src/hooks_gate.rs`（65 行）：`from_layers`／`load()`，:36 `resolve_managed_settings()`。

## 要做

1. 讀上述各段與 REQ-118，貼出 rg 輸出；說明 managed 層 hooks 目前遇到壞資料時是怎麼處理的（靜默丟棄？整檔失敗？）。
2. 新增檔案 `oh-my-moda/crates/oh-my-moda-config/src/managed_hooks_warning.rs`：純函式，輸入 managed 設定檔路徑與其 JSON 值，回傳警告字串清單（固定前綴例如 `ommd: warning: managed hook not loaded:`，含路徑、事件名、原因類別，不含 command 內容）。
3. 在 managed 層載入處加一行呼叫並把警告 `eprintln!` 出來（既有檔只加呼叫，不搬移既有程式）；lib.rs 加 `pub mod managed_hooks_warning;`（字母序）。
4. 單元測試：新檔只寫 `#[cfg(test)] mod tests;`，內容放 `managed_hooks_warning/tests.rs`：空 command、非 command type、事件值不是陣列三種情況各產生一條警告，且警告字串不含 command 原文。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p oh-my-moda-config --tests`，**最多 2 次**（不要用 timeout 包裝再試第 3 次）；逾時就直接 commit，訊息註明「未驗證」。回報「通過」時必須貼出含 `Finished` 的原始輸出，否則寫「未驗證」。
- 每次 Edit／Write 只寫一個檔。
- commit 前執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-127-swe-ommd/scripts/py/module_lint.py` 並貼結果。

## AC（本次試跑）

- AC-1：Reply 說明現行 managed hooks 壞資料的處理方式（附 rg／程式碼行號）。
- AC-2：新增 managed_hooks_warning.rs 與 tests.rs，既有檔只多呼叫與 mod 宣告（貼 `git diff --stat`）。
- AC-3：警告不含 command 原文（貼對應測試函式名）。
- AC-4：module_lint OK（貼輸出）。
- AC-5：commit 訊息以 `SA-127:` 開頭，註明 cargo check 結果或「未驗證」，且註明「未跑 cargo test」。

## Reply

（swe-ommd 填寫）

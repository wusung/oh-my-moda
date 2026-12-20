# D-049 → swe-ommd（試跑）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-049-swe-ommd（分支 D-049-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 D-049-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 問題（backlog D-049）

非串流路徑在模型生成超過 read_timeout（120 秒）時失敗：`-p` 文字模式與 auto-mode critique 都走 `AnthropicModel::generate()`（非串流）。read_timeout 把「等回應標頭」的時間也算進去，模型生成超過 120 秒就在收到標頭前被切斷（實測 `ommd -p --max-tokens 16000` 長輸出：121 秒後 read timeout，stdout 0 bytes）。Claude Code 一律以串流呼叫 API。

位置（本 worktree 實測行號）：`oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs`（591 行）
- :390 `async fn generate(`（非串流，payload 無 `"stream": true`）
- :419 `async fn generate_with_events(`（串流，payload 有 `"stream": true`，以 sink 回報事件）

## 要做

1. 讀 anthropic.rs 的 :390～:470，貼出 `rg -n 'fn generate|"stream"' oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs` 輸出。
2. 改法（建議）：讓 `generate()` 內部改呼叫 `self.generate_with_events(prompt, tools, &mut |_| {})`（丟棄事件、只回最後的 Generation），刪掉重複的非串流 payload 組裝。這樣所有呼叫 `generate()` 的地方（-p 文字模式、critique 等）都改走串流，不必逐一改呼叫點。
3. 若 `request_once`（非串流請求）因此不再被使用，一併刪除；若還有別處使用則保留。
4. 測試放 crate 的 `tests/`（新檔 `tests/d049_generate_streams.rs`，不放實作檔）：用 stub HTTP 端點確認 `generate()` 送出的 payload 含 `"stream": true`，且能把串流事件組成完整文字。可參考既有 `tests/d048_stream_errors.rs` 的 stub 寫法。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：Bash 逾時後 cargo 孫程序不會被終止（D-051），會佔滿全機 cargo 名額。
- 只允許 `cargo check -p oh-my-moda-model --tests`，**最多 2 次**（不要用 timeout 包裝再試第 3 次）；逾時就直接 commit，訊息註明「未驗證」。
- 每次 Edit 只改一小段，不要一次輸出整個檔案。
- `serde_json::json!` 的值位置不能放 `{ let …; … }` 區塊。
- 檔案上限：非 main/lib 的 .rs ≤ 800 行，函式 ≤ 100 行。commit 前執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-049-swe-ommd/scripts/py/module_lint.py` 並貼結果（這不是 cargo，可以跑）。

## AC

- AC-1：`generate()` 送出的請求含 `"stream": true`（貼 diff）。
- AC-2：不再有重複的非串流 payload 組裝（貼步驟 1 的 rg 輸出，改前與改後）。
- AC-3：新增測試 `tests/d049_generate_streams.rs`。
- AC-4：module_lint 結果為 PASS（貼輸出）。
- AC-5：commit 訊息以 `D-049:` 開頭，註明 cargo check 結果或「未驗證」，且註明「未跑 cargo test」。

## Reply

（swe-ommd 填寫：改動檔案、rg 輸出、module_lint 輸出、cargo check 結果、commit hash）

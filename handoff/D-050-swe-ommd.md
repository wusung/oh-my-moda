# D-050 → swe-ommd（試跑）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-050-swe-ommd（分支 D-050-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 D-050-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 問題（backlog D-050）

Agent 工具宣告了不能用的 subagent_type：
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs` 約第 127 行（schema enum）與約第 162 行（valid_types）寫死 fork、claude、claude-code-guide、explore、general-purpose、plan、statusline-setup。
- `oh-my-moda/crates/oh-my-moda-agent/src/subagent.rs` 約第 186／398 行的實際登記沒有其中多數類型，呼叫時回 `Unknown agent type: …`。

## 要做

1. 讀上述兩檔，列出 subagent.rs 實際登記的類型（貼 rg 輸出）。
2. subagent 登記補上 general-purpose，並作為未指定 subagent_type 時的預設。
3. schema 的 enum 與 valid_types 改由同一份登記清單產生（一個函式回傳可用類型），只列實際可用的類型，不寫死。
4. 測試寫在 `subagent/tests.rs` 或 crate 的 `tests/`（不放實作檔）：schema 列出的每個類型都能建立 subagent；不在清單內的類型回明確錯誤。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：Bash 逾時後 cargo 孫程序不會被終止（D-051），會佔滿全機 cargo 名額。
- 只允許 `cargo check -p oh-my-moda-agent --tests`，最多試 2 次；逾時就直接 commit，訊息註明「未驗證」。
- 檔案上限：非 main/lib 的 .rs ≤ 800 行，函式 ≤ 100 行。

## AC

- AC-1：agent.rs 不再出現寫死的 subagent_type 字串陣列（貼 `rg -n '"general-purpose"' oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs` 輸出）。
- AC-2：general-purpose 在 subagent 登記中存在，且為預設。
- AC-3：新增測試涵蓋「清單內類型可建立」與「清單外類型錯誤」。
- AC-4：commit 訊息以 `D-050:` 開頭，註明 cargo check 結果或「未驗證」，且註明「未跑 cargo test」。

## Reply

（swe-ommd 填寫：改動檔案、rg 輸出、cargo check 結果、commit hash）

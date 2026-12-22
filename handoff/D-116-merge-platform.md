**Task ID:** D-116
**PR:** #636 https://github.com/wusung/oh-my-moda/pull/636
**分支：** D-116-swe-20262242
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242
**Head：** 2b89c04ea3a6ba9243b72735ac633fbd1bda6b92
**標題：** D-116: 子程序不再繼承使用者的金鑰環境變數
**開立：** task_pr.py 2026-12-23 03:43:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
ommd 啟動的第三方子程序不再繼承使用者的金鑰環境變數。

原本只有 Bash 與 hook 會移除金鑰變數，且清單漏了 `MODA_API_KEY`；`statusLine`、stdio MCP、MCP 健康檢查與外掛安裝命令完全沒有移除，第三方命令因此讀得到金鑰。

## 改動

- `SENSITIVE_ENV_VARS` 加入 `MODA_API_KEY`。
- 移除邏輯收成 `oh_my_moda_config::env::subprocess::remove_inherited_credentials`，上述六種子程序共用。
- stdio MCP 先移除繼承的金鑰，再套用伺服器設定的 `env`，明確給的值照常傳入。
- MCP 健康檢查一併套用伺服器的 `env`，避免靠 `env` 取得金鑰的伺服器被誤判為不可達。
- ommd 自己的背景子行程不變，仍保留金鑰。

## 行為變更

依賴繼承金鑰的下列命令會拿不到金鑰：

- **stdio MCP 伺服器**：在該伺服器的 `env` 明寫金鑰。值會原樣傳入，目前不展開 `${VAR}`；請放在 user 或 local scope，不要寫進會提交的 `.mcp.json`。
- **`statusLine` 命令與外掛安裝命令**：改從憑證檔或其他來源取得金鑰。
- **Bash 命令與 hook**：現在也讀不到 `MODA_API_KEY`（其他金鑰變數原本就已移除）。

`PATH`、`HOME`、`HTTPS_PROXY` 與自訂變數照常傳入。

## 測試

- 新增 `d116_subprocess_env.rs`：以假金鑰與本機 stub 逐一驗證六種子程序、MCP `env` 明確值，以及主行程仍用環境變數的金鑰送出模型請求。修正前 9 個失敗，修正後 10 個全過。
- 併入 main 後的結果見下節。

## 本次更新：併入 main 解衝突

- **原因**：PR 與 main 衝突。衝突只有 `oh-my-moda-hooks/src/hook.rs` 的 `use` 區塊：main 新增 `use failure::…`，本 PR 改了相鄰的 `SENSITIVE_ENV_VARS` 那行。兩邊都保留，沒有其他產品碼改動。
- main 新增的 `Command::new` 都在測試檔，沒有新的第三方子程序需要處理。

**main 目前無法編譯測試，本 PR 的 CI 預期會一起失敗。** `classifier/tests.rs:360` 有 E0308（#609 與 #611 合併後造成），`loop_.rs` 也超過 lint 基準；兩者都由 #649 修正，本 PR 不夾帶。#649 合入後，本分支需再併一次 main。

本機驗證時暫時套用 #649 的那一行測試修正，commit 前已還原，**提交的內容本身在 #649 合入前編譯不過測試**：

- `cargo check --workspace --tests`：通過。
- 完整 `cargo test --workspace --no-fail-fast`（分兩組並行，doc test 另跑）：2278 passed、1 failed、2 ignored。`d116_subprocess_env` 10 個全過。
- 失敗的是 `sa118_interrupt` 的 `second_sigint_ends_process_and_kills_interrupt_hook`（`left: None, right: Some(2)`），為已登記的高負載偶發（D-156）。單獨重跑該檔 12 次，每次 7 passed、0 failed；整組沒有再重跑。

## 任務資訊

- Task ID：D-116
- 分支：D-116-swe-20262242
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242

```
2b89c04ea D-116: 併入 main，解 hook.rs 的 use 區塊衝突
5c3858069 D-116: 子程序不再繼承使用者的金鑰環境變數
```

## 驗收條件

- 六種第三方子程序（Bash、hook、`statusLine`、stdio MCP、MCP 健康檢查、外掛安裝命令）都看不到清單內的金鑰變數，一般變數照常傳入。
- MCP 伺服器 `env` 明確給的金鑰仍會傳入。
- 主行程仍能用環境變數的金鑰送出模型請求。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
